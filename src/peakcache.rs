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
pub fn peaks_for(path: &Path, data: &AudioData) -> Peaks {
    if !crate::prefs::save_peak_files() || !cacheable(data.frames(), data.channels()) {
        return Peaks::build(data);
    }
    if let Some(p) = load(path, data) {
        return p;
    }
    let p = Peaks::build_whole(data);
    store(path, data, &p);
    p
}
