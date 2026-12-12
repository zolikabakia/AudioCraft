//! The media cache (Preferences > Media & Disk Cache): waveform peaks of opened files are saved
//! in the temporary folder, so opening the same file again skips working them out. A cache
//! file belongs to one file as it was (path, size and modification time); the oldest cache
//! files go first when the cache passes its size limit.

use crate::audio::{AudioData, BLOCKS, Peaks};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 6] = b"ACPK01";

/// Where the peak files live.
pub fn cache_dir() -> PathBuf {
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
    Some(cache_dir().join(format!("{:016x}.acpk", h.finish())))
}

/// The saved peaks of `path`, if they exist and still fit its audio.
pub fn load(path: &Path, data: &AudioData) -> Option<Peaks> {
    let bytes = std::fs::read(cache_file(path)?).ok()?;
    let peaks = decode(&bytes, data)?;
    // touched: the least recently used files go first when the cache is full
    if let Some(f) = cache_file(path) {
        let _ = std::fs::OpenOptions::new()
            .append(true)
            .open(&f)
            .and_then(|file| file.set_modified(std::time::SystemTime::now()));
    }
    Some(peaks)
}

/// The peaks a cache file's bytes hold, if they fit `data`.
fn decode(bytes: &[u8], data: &AudioData) -> Option<Peaks> {
    let mut r = Reader { b: bytes, at: 0 };
    if r.take(MAGIC.len())? != MAGIC {
        return None;
    }
    let frames = r.u64()? as usize;
    let chans = r.u32()? as usize;
    let nlev = r.u32()? as usize;
    if frames != data.frames() || chans != data.channels() || nlev != BLOCKS.len() {
        return None;
    }
    let mut levels = Vec::with_capacity(nlev);
    for (l, block) in BLOCKS.iter().enumerate() {
        let mut chs = Vec::with_capacity(chans);
        for ci in 0..chans {
            let n = r.u64()? as usize;
            // the size a level of this file must have, from the level before it (a damaged file
            // asked for gigabytes before a byte was read; REVIEW item 56), and the bytes for it
            // must be there
            let want = if l == 0 {
                frames.div_ceil(*block)
            } else {
                let prev: &Vec<Vec<(f32, f32)>> = levels.get(l - 1)?;
                prev.get(ci)?.len().div_ceil(*block / BLOCKS[l - 1])
            };
            if n != want || n > frames + 1 || n.checked_mul(8)? > r.b.len().saturating_sub(r.at) {
                return None;
            }
            let mut v = Vec::with_capacity(n);
            for _ in 0..n {
                v.push((r.f32()?, r.f32()?));
            }
            chs.push(v);
        }
        levels.push(chs);
    }
    Some(Peaks { levels })
}

/// A cache file's bytes for `peaks` of `data`.
fn encode(data: &AudioData, peaks: &Peaks) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(MAGIC);
    b.extend_from_slice(&(data.frames() as u64).to_le_bytes());
    b.extend_from_slice(&(data.channels() as u32).to_le_bytes());
    b.extend_from_slice(&(peaks.levels.len() as u32).to_le_bytes());
    for level in &peaks.levels {
        for ch in level {
            b.extend_from_slice(&(ch.len() as u64).to_le_bytes());
            for (lo, hi) in ch {
                b.extend_from_slice(&lo.to_le_bytes());
                b.extend_from_slice(&hi.to_le_bytes());
            }
        }
    }
    b
}

/// For tests: the bytes of a cache file, the header's length, and reading them back.
#[cfg(test)]
pub fn encode_for_test(data: &AudioData, peaks: &Peaks) -> Vec<u8> {
    encode(data, peaks)
}
#[cfg(test)]
pub const HEADER_FOR_TEST: usize = 6 + 8 + 4 + 4;
#[cfg(test)]
pub fn decode_for_test(bytes: &[u8], data: &AudioData) -> Option<Peaks> {
    decode(bytes, data)
}

/// ISSUES #373: the same file under both "clip float files on open" settings has two cache
/// files, so the peaks shown always come from the audio as opened.
#[test]
fn issue373_the_clip_setting_is_part_of_the_cache_key() {
    let dir = std::env::temp_dir().join(format!("ac-issue373-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let f = dir.join("loud.wav");
    std::fs::write(&f, b"RIFF").unwrap();
    let (a, b) = (cache_file_with(&f, false), cache_file_with(&f, true));
    assert!(a.is_some() && b.is_some());
    assert_ne!(a, b, "two entries, one per setting");
    assert_eq!(cache_file_with(&f, true), b, "and the same one again for the same setting");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Save the peaks of `path`, then keep the cache under its size limit.
pub fn store(path: &Path, data: &AudioData, peaks: &Peaks) {
    let Some(file) = cache_file(path) else {
        return;
    };
    if peaks.levels.len() != BLOCKS.len() {
        return;
    }
    let b = encode(data, peaks);
    if std::fs::create_dir_all(cache_dir()).is_err() {
        return;
    }
    if crate::audio::write_atomic(&file, &b).is_ok() {
        prune(crate::prefs::cache_limit_bytes());
    }
}

/// Delete the least recently used cache files until the cache fits `limit` bytes.
pub fn prune(limit: u64) {
    let Ok(rd) = std::fs::read_dir(cache_dir()) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "acpk").unwrap_or(false))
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
    if !crate::prefs::save_peak_files() {
        return Peaks::build(data);
    }
    if let Some(p) = load(path, data) {
        return p;
    }
    let p = Peaks::build(data);
    store(path, data, &p);
    p
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
}
