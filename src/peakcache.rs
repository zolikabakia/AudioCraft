//! The media cache (Preferences > Media & Disk Cache): waveform peaks of opened files are saved
//! in the temporary folder, so opening the same file again skips working them out. A cache file
//! is a craft-audio peak file (`craft_audio::peak_file`): it holds the identity of the file it
//! came from (size, modification time, a fingerprint of its ends, and the rate, channels and
//! frames it decodes to) and checksums, and is used only while they all still match. The oldest
//! cache files go first when the cache passes its size limit.

use crate::audio::{AudioData, Peaks};
use craft_audio::peak_file::{PeakFile, SourceIdentity};
use std::path::{Path, PathBuf};

/// The cache files' extension. AudioCraft's own format before craft's (`.acpk`, up to 0.34) is
/// never read: `prune` deletes those files, so the cache is rebuilt once.
const EXT: &str = "crftpeak";
const OLD_EXT: &str = "acpk";

/// Where the peak files live.
pub fn cache_dir() -> PathBuf {
    // the tests' own folder: they pruned the person's real media cache (ISSUES #655)
    if cfg!(test) {
        return std::env::temp_dir().join(format!("ac-test-media-cache-{}", std::process::id()));
    }
    crate::prefs::temp_dir().join("AudioCraft Media Cache")
}

/// The cache file for `path` as it is now (`None` when the file can't be read).
fn cache_file(path: &Path) -> Option<PathBuf> {
    cache_file_with(path, crate::prefs::clip_float_on_open())
}

/// `cache_file` for the given "clip float files on open" setting: the audio, and so its
/// peaks, differ with it (ISSUES #373: a float file's unclipped peaks showed after the setting
/// was turned on).
fn cache_file_with(path: &Path, clipped: bool) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let full = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut h = std::collections::hash_map::DefaultHasher::new();
    full.to_string_lossy().hash(&mut h);
    meta.len().hash(&mut h);
    mtime.hash(&mut h);
    clipped.hash(&mut h);
    Some(cache_dir().join(format!("{:016x}.{EXT}", h.finish())))
}

/// The identity of `path` as it is now, decoded to `data`.
fn identity(path: &Path, data: &AudioData) -> Option<SourceIdentity> {
    let mut f = std::fs::File::open(path).ok()?;
    let modified = f.metadata().ok()?.modified().ok();
    let chans = u16::try_from(data.channels()).ok()?;
    SourceIdentity::of_file(&mut f, modified, data.rate, chans, data.frames() as u64).ok()
}

/// The saved peaks of `path`, if they exist and still fit its audio.
pub fn load(path: &Path, data: &AudioData) -> Option<Peaks> {
    let file = cache_file(path)?;
    // read through the file: craft's reader takes only what the header and its checks need
    let reader = std::io::BufReader::new(std::fs::File::open(&file).ok()?);
    let mut peaks = decode(reader, &identity(path, data)?)?;
    // the cache keeps the buckets only (ISSUES #663)
    peaks.mark_non_finite(data);
    // touched: the least recently used files go first when the cache is full
    let _ = std::fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .and_then(|f| f.set_modified(std::time::SystemTime::now()));
    Some(peaks)
}

/// The peaks a cache file's bytes hold, if they belong to `source` and are whole (craft's reader
/// checks the identity, the layout the header implies, the sizes and every checksum before
/// anything is kept; REVIEW item 56).
fn decode<R: std::io::Read + std::io::Seek>(reader: R, source: &SourceIdentity) -> Option<Peaks> {
    let levels = PeakFile::open(reader, source).ok()?.read_all().ok()?;
    Some(Peaks::from_whole(Some(levels)))
}

/// A cache file's bytes for `peaks` of `source`.
fn encode(source: &SourceIdentity, peaks: &Peaks) -> Option<Vec<u8>> {
    let mut b = Vec::new();
    peaks.whole()?.write_to(source, &mut b).ok()?;
    Some(b)
}

/// For tests: the bytes of a cache file, and reading them back.
#[cfg(test)]
pub fn encode_for_test(source: &SourceIdentity, peaks: &Peaks) -> Option<Vec<u8>> {
    encode(source, peaks)
}
#[cfg(test)]
pub fn decode_for_test(bytes: &[u8], source: &SourceIdentity) -> Option<Peaks> {
    decode(std::io::Cursor::new(bytes), source)
}

/// ISSUES #373: peaks saved while "clip float files on open" was off are not shown once it is on
/// (the audio differs), and come back when it is off again. Through `store` and `load`, which read
/// the setting themselves (set for this test's thread only).
#[test]
fn issue373_the_clip_setting_is_part_of_the_cache_key() {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            crate::prefs::CLIP_FLOAT_TEST.with(|c| c.set(None));
        }
    }
    let _restore = Restore;
    let setting = |on: bool| crate::prefs::CLIP_FLOAT_TEST.with(|c| c.set(Some(on)));
    let dir = std::env::temp_dir().join(format!("ac-issue373-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let f = dir.join("loud.wav");
    let data = AudioData { rate: 8000, ch: vec![(0..8000).map(|i| (i as f32 * 0.01).sin() * 1.5).collect()] };
    crate::audio::save_wav(&f, &data, 32, true).expect("written");
    setting(false);
    store(&f, &data, &Peaks::build_whole(&data));
    assert!(load(&f, &data).is_some(), "(saved and read back)");
    setting(true);
    assert!(load(&f, &data).is_none(), "the setting turned on: the old peaks are not used");
    setting(false);
    assert!(load(&f, &data).is_some(), "and off again: they are");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #663: a sample that is no finite number shows at the whole-file zoom, in an overview
/// just built and in one read back from the media cache (whose file holds the buckets only).
#[test]
fn issue663_a_non_finite_sample_shows_zoomed_out() {
    let dir = std::env::temp_dir().join(format!("ac-issue663-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let f = dir.join("odd.wav");
    let n = 48_000 * 10;
    let quiet: Vec<f32> = (0..n).map(|i| (i as f32 * 0.05).sin() * 0.25).collect();
    let mut d = AudioData { rate: 48_000, ch: vec![quiet.clone(), quiet.clone(), quiet] };
    crate::audio::save_wav(&f, &d, 32, true).expect("written");
    d.ch[0][123_457] = f32::INFINITY;
    d.ch[1][300_001] = f32::NEG_INFINITY;
    d.ch[2][77_777] = f32::NAN;
    let built = Peaks::build(&d);
    store(&f, &d, &built);
    let cached = load(&f, &d).expect("read back from the cache");
    for (what, p) in [("built", &built), ("cached", &cached)] {
        assert!(p.covers(&d), "({what}: the overview is what range reads)");
        let r = |c: usize| p.range(&d, c, 0, n).expect("a range");
        assert!(r(0).1 >= 1.0, "{what}: +inf reaches the top: {:?}", r(0));
        assert!(r(1).0 <= -1.0, "{what}: -inf reaches the bottom: {:?}", r(1));
        assert!(r(2).0 <= -1.0 && r(2).1 >= 1.0, "{what}: a NaN shows full scale: {:?}", r(2));
        assert!(p.range(&d, 0, 200_000, n).is_some_and(|(_, hi)| hi < 0.5), "{what}: not where it isn't");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #653: audio decoded from a file that was then rewritten (same length) before its
/// overview was saved: nothing is saved for the rewritten file, so it never opens with the old
/// waveform; a file left alone is saved as before. ISSUES #766: also when the rewrite keeps the
/// change time.
#[test]
fn issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview() {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            crate::prefs::SAVE_PEAKS_TEST.with(|c| c.set(None));
        }
    }
    let _restore = Restore;
    crate::prefs::SAVE_PEAKS_TEST.with(|c| c.set(Some(true)));
    let dir = std::env::temp_dir().join(format!("ac-issue653-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let f = dir.join("take.wav");
    let tone = |hz: f32| crate::dsp::gen_tone(8000, 1, 1.0, hz, crate::dsp::Wave::Sine, -6.0);
    let (first, second) = (tone(220.0), tone(880.0));
    crate::audio::save_wav(&f, &first, 16, false).unwrap();
    let before = stamp(&f);
    // rewritten while the first audio was decoded and its overview built
    std::thread::sleep(std::time::Duration::from_millis(20));
    crate::audio::save_wav(&f, &second, 16, false).unwrap();
    assert_eq!(std::fs::metadata(&f).unwrap().len(), before.unwrap().0, "(the same length)");
    let _ = peaks_for_since(&f, &first, before);
    assert!(load(&f, &first).is_none(), "nothing is saved for the rewritten file");
    // a file nobody touched is saved
    let g = dir.join("calm.wav");
    crate::audio::save_wav(&g, &first, 16, false).unwrap();
    let _ = peaks_for_since(&g, &first, stamp(&g));
    assert!(load(&g, &first).is_some(), "a file left alone is saved");
    // ISSUES #766: rewritten at the same length within the same time tick (its change time
    // the same, as on FAT32 or a coarse network share): nothing is saved either
    let h = dir.join("tick.wav");
    crate::audio::save_wav(&h, &first, 16, false).unwrap();
    let before = stamp(&h);
    let then = std::fs::metadata(&h).unwrap().modified().unwrap();
    crate::audio::save_wav(&h, &second, 16, false).unwrap();
    std::fs::OpenOptions::new().append(true).open(&h).unwrap().set_modified(then).unwrap();
    assert_eq!(std::fs::metadata(&h).unwrap().modified().unwrap(), then, "(the same change time)");
    assert_eq!(std::fs::metadata(&h).unwrap().len(), before.unwrap().0, "(the same length)");
    let _ = peaks_for_since(&h, &first, before);
    assert!(load(&h, &first).is_none(), "nothing is saved for the file rewritten within one tick");
    // ISSUES #783: only the middle rewritten (gain on part of a long take), at the same length
    // and change time, both ends unchanged: nothing is saved either
    let m = dir.join("middle.wav");
    let long = crate::dsp::gen_tone(8000, 1, 60.0, 220.0, crate::dsp::Wave::Sine, -6.0);
    crate::audio::save_wav(&m, &long, 16, false).unwrap();
    let before = stamp(&m);
    let then = std::fs::metadata(&m).unwrap().modified().unwrap();
    let mut edited = long.clone();
    edited.ch[0][300_000..340_000].iter_mut().for_each(|v| *v *= 0.5);
    crate::audio::save_wav(&m, &edited, 16, false).unwrap();
    std::fs::OpenOptions::new().append(true).open(&m).unwrap().set_modified(then).unwrap();
    assert_eq!(std::fs::metadata(&m).unwrap().len(), before.unwrap().0, "(the same length)");
    let _ = peaks_for_since(&m, &long, before);
    assert!(load(&m, &long).is_none(), "nothing is saved for the file whose middle was rewritten");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #783: a file past the whole-file limit is fingerprinted from blocks spread through it,
/// so a rewrite of its middle longer than their spacing changes the stamp; the same file read
/// twice gives the same stamp.
#[test]
fn issue783_spread_blocks_see_a_rewrite_of_the_middle() {
    let dir = std::env::temp_dir().join(format!("ac-issue783-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let f = dir.join("long.bin");
    let len = 40 << 20;
    let mut bytes: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
    std::fs::write(&f, &bytes).unwrap();
    let small = 1 << 20;
    let a = stamp_with(&f, small);
    assert!(a.is_some() && a == stamp_with(&f, small), "the same file, the same stamp");
    let then = std::fs::metadata(&f).unwrap().modified().unwrap();
    // 1 MB in the middle changed (the blocks are 160 KB apart here)
    bytes[20 << 20..21 << 20].iter_mut().for_each(|b| *b = b.wrapping_add(1));
    std::fs::write(&f, &bytes).unwrap();
    std::fs::OpenOptions::new().append(true).open(&f).unwrap().set_modified(then).unwrap();
    assert_ne!(stamp_with(&f, small), a, "a rewrite of the middle changes the stamp");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Whether craft's reader can read back the overview of `frames` x `channels`: it reads a
/// level in one go only up to `MAX_READ_BYTES` (64 MiB: stereo past about an hour, 5.1 past 21
/// minutes), and a file holds at most 256 channels. Longer or wider audio is not cached (it was
/// saved on every open and never read back; ISSUES #647).
pub fn cacheable(frames: usize, channels: usize) -> bool {
    use craft_audio::peak_file::{MAX_CHANNELS, MAX_READ_BYTES};
    let buckets = (frames as u64).div_ceil(u64::from(crate::audio::PEAK_BUCKET));
    let level0 = buckets.saturating_mul(channels as u64).saturating_mul(12);
    channels > 0 && channels <= usize::from(MAX_CHANNELS) && level0 <= MAX_READ_BYTES
}

/// Save the peaks of `path`, then keep the cache under its size limit.
pub fn store(path: &Path, data: &AudioData, peaks: &Peaks) {
    let Some(file) = cache_file(path) else {
        return;
    };
    let Some(b) = identity(path, data).and_then(|id| encode(&id, peaks)) else {
        return;
    };
    if std::fs::create_dir_all(cache_dir()).is_err() {
        return;
    }
    if crate::audio::write_atomic(&file, &b).is_ok() {
        prune(crate::prefs::cache_limit_bytes());
    }
}

/// Delete the cache files of the old format, then the least recently used ones until the cache
/// fits `limit` bytes.
pub fn prune(limit: u64) {
    let Ok(rd) = std::fs::read_dir(cache_dir()) else {
        return;
    };
    let paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    for p in paths.iter().filter(|p| p.extension().is_some_and(|e| e == OLD_EXT)) {
        let _ = std::fs::remove_file(p);
    }
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = paths
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == EXT))
        .filter_map(|p| {
            let m = std::fs::metadata(&p).ok()?;
            Some((m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), p))
        })
        .collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    files.sort();
    for (_, len, p) in files {
        if total <= limit {
            break;
        }
        if std::fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

/// Peaks for a freshly read file: from the cache when they are there and wanted, otherwise
/// worked out (and saved when wanted).
#[cfg(test)]
pub fn peaks_for(path: &Path, data: &AudioData) -> Peaks {
    peaks_for_since(path, data, stamp(path))
}

/// A file's size, last change and a fingerprint of its contents, read before it is decoded.
/// None when any of them can't be read (then nothing is saved). The time alone missed a
/// same-length rewrite within one tick of it (2 s on FAT32 and exFAT, coarse on some network
/// shares), and a file whose time can't be read compared equal to itself rewritten (ISSUES
/// #766).
pub type Stamp = Option<(u64, std::time::SystemTime, u64)>;

/// A file up to this size is fingerprinted whole.
const STAMP_WHOLE: u64 = 64 << 20;
/// A larger file: this many blocks of `STAMP_BLOCK` bytes, spread evenly from its first byte to
/// its last. Its two ends alone missed an edit of the middle (gain on 10 s of a long WAV, same
/// header and length; ISSUES #783); spread blocks catch any rewrite longer than their spacing
/// (4 MB in a 1 GB file) for 16 MB read, which the decode has usually just brought into the
/// system's cache.
const STAMP_BLOCKS: u64 = 256;
const STAMP_BLOCK: u64 = 64 * 1024;

/// `path`'s `Stamp` now.
pub fn stamp(path: &Path) -> Stamp {
    stamp_with(path, STAMP_WHOLE)
}

/// `stamp`, fingerprinting files up to `whole` bytes whole (tests take the spread blocks on a
/// small file).
fn stamp_with(path: &Path, whole: u64) -> Stamp {
    use std::hash::Hasher;
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let meta = f.metadata().ok()?;
    let (len, modified) = (meta.len(), meta.modified().ok()?);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut buf = vec![0u8; STAMP_BLOCK as usize];
    let mut read = |f: &mut std::fs::File, at: u64, n: u64, h: &mut std::collections::hash_map::DefaultHasher| -> Option<()> {
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut left = n;
        while left > 0 {
            let k = left.min(STAMP_BLOCK) as usize;
            f.read_exact(&mut buf[..k]).ok()?;
            h.write(&buf[..k]);
            left -= k as u64;
        }
        Some(())
    };
    if len <= whole {
        read(&mut f, 0, len, &mut h)?;
    } else {
        let span = len.saturating_sub(STAMP_BLOCK);
        for k in 0..STAMP_BLOCKS {
            read(&mut f, span * k / (STAMP_BLOCKS - 1), STAMP_BLOCK.min(len), &mut h)?;
        }
    }
    Some((len, modified, h.finish()))
}

/// `peaks_for` for audio decoded from `path` when it had stamp `before`: the overview is saved
/// only if the file is still that one after the decode and the build. A same-length rewrite in
/// between was saved under the new file's identity with the old audio's peaks, and every later
/// open showed the old waveform while the new audio played (ISSUES #653).
pub fn peaks_for_since(path: &Path, data: &AudioData, before: Stamp) -> Peaks {
    if !crate::prefs::save_peak_files() || !cacheable(data.frames(), data.channels()) {
        return Peaks::build(data);
    }
    if let Some(p) = load(path, data) {
        return p;
    }
    let p = Peaks::build_whole(data);
    if before.is_some() && stamp(path) == before {
        store(path, data, &p);
    }
    p
}
