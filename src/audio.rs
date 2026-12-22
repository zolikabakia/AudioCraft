//! Audio data container, file loading/saving, resampling and waveform peak pyramids.

use std::path::Path;

/// Planar floating point audio.
#[derive(Clone, Debug, Default)]
pub struct AudioData {
    pub rate: u32,
    pub ch: Vec<Vec<f32>>,
}

impl AudioData {
    pub fn new(rate: u32, channels: usize, frames: usize) -> Self {
        Self {
            rate,
            ch: vec![vec![0.0; frames]; channels.max(1)],
        }
    }
    pub fn frames(&self) -> usize {
        self.ch.first().map(|c| c.len()).unwrap_or(0)
    }
    /// A frame range made safe to slice: the end kept inside the audio and the start never
    /// past the end (a reversed or out-of-range request becomes empty).
    pub fn span(&self, a: usize, b: usize) -> (usize, usize) {
        let b = b.min(self.frames());
        (a.min(b), b)
    }
    pub fn channels(&self) -> usize {
        self.ch.len()
    }
    pub fn duration(&self) -> f64 {
        if self.rate == 0 {
            0.0
        } else {
            self.frames() as f64 / self.rate as f64
        }
    }
    /// The audio without frames `a..b`, the two sides joined with an equal-power crossfade of
    /// `fade` frames so a delete never clicks: right after the cut, the deleted audio fades out
    /// while what follows the selection fades in. Exactly `b - a` frames go, so everything
    /// before the cut and after the seam keeps its timing. `fade` 0 is a plain cut.
    ///
    /// The fade is never longer than what is deleted: the sound fading out is only ever the
    /// deleted audio, never what follows the cut (that would mix the audio after the cut with
    /// a slightly shifted copy of itself: a comb filter).
    pub fn without_smooth(&self, a: usize, b: usize, fade: usize) -> AudioData {
        let (a, b) = self.span(a, b);
        let n = fade.min(b - a).min(self.frames().saturating_sub(b));
        if n == 0 || b == a {
            return self.without(a, b);
        }
        let mut out = AudioData::new(self.rate, self.channels(), 0);
        for (c, ch) in self.ch.iter().enumerate() {
            let mut v = Vec::with_capacity(ch.len() - (b - a));
            v.extend_from_slice(&ch[..a]);
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                // a + i < b: only the deleted audio fades out
                v.push(ch[a + i] * (1.0 - t).sqrt() + ch[b + i] * t.sqrt());
            }
            v.extend_from_slice(&ch[b + n..]);
            out.ch[c] = v;
        }
        out
    }

    /// Copy a range of frames (clamped).
    pub fn slice(&self, a: usize, b: usize) -> AudioData {
        let n = self.frames();
        let a = a.min(n);
        let b = b.clamp(a, n);
        AudioData {
            rate: self.rate,
            ch: self.ch.iter().map(|c| c[a..b].to_vec()).collect(),
        }
    }
    /// This audio without every range in `cuts` (any order; overlaps join), built in one pass:
    /// one copy per channel however many ranges go (cutting them one at a time copied the whole
    /// file once per pause; REVIEW item 144).
    pub fn without_ranges(&self, cuts: &[(usize, usize)]) -> AudioData {
        let n = self.frames();
        let mut cs: Vec<(usize, usize)> = cuts.iter().map(|&(a, b)| (a.min(n), b.min(n))).filter(|(a, b)| b > a).collect();
        cs.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::with_capacity(cs.len());
        for (a, b) in cs {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        let gone: usize = merged.iter().map(|(a, b)| b - a).sum();
        AudioData {
            rate: self.rate,
            ch: self
                .ch
                .iter()
                .map(|c| {
                    let mut v = Vec::with_capacity(c.len().saturating_sub(gone));
                    let mut at = 0;
                    for &(a, b) in &merged {
                        v.extend_from_slice(&c[at.min(c.len())..a.min(c.len())]);
                        at = b;
                    }
                    v.extend_from_slice(&c[at.min(c.len())..]);
                    v
                })
                .collect(),
        }
    }

    /// Remove a range and return the remainder.
    pub fn without(&self, a: usize, b: usize) -> AudioData {
        let n = self.frames();
        let a = a.min(n);
        let b = b.clamp(a, n);
        AudioData {
            rate: self.rate,
            ch: self
                .ch
                .iter()
                .map(|c| {
                    let mut v = Vec::with_capacity(n - (b - a));
                    v.extend_from_slice(&c[..a]);
                    v.extend_from_slice(&c[b..]);
                    v
                })
                .collect(),
        }
    }
    /// Insert other audio (converted to our channel layout / rate) at frame `at`.
    pub fn inserted(&self, at: usize, other: &AudioData) -> AudioData {
        let other = other.conform(self.rate, self.channels());
        let at = at.min(self.frames());
        AudioData {
            rate: self.rate,
            ch: self
                .ch
                .iter()
                .zip(other.ch.iter())
                .map(|(c, o)| {
                    let mut v = Vec::with_capacity(c.len() + o.len());
                    v.extend_from_slice(&c[..at]);
                    v.extend_from_slice(o);
                    v.extend_from_slice(&c[at..]);
                    v
                })
                .collect(),
        }
    }
    /// Mix other audio onto ours starting at `at` (extends if needed).
    pub fn mixed(&self, at: usize, other: &AudioData, other_gain: f32) -> AudioData {
        let other = other.conform(self.rate, self.channels());
        let mut out = self.clone();
        let need = at + other.frames();
        for (c, o) in out.ch.iter_mut().zip(other.ch.iter()) {
            if c.len() < need {
                c.resize(need, 0.0);
            }
            for (i, s) in o.iter().enumerate() {
                c[at + i] += s * other_gain;
            }
        }
        out
    }
    /// Return the same audio at a given rate and channel count.
    pub fn conform(&self, rate: u32, channels: usize) -> AudioData {
        let mut d = if rate != self.rate {
            resample(self, rate)
        } else {
            self.clone()
        };
        d = remap_channels(&d, channels);
        d
    }
    pub fn peak(&self) -> f32 {
        self.ch
            .iter()
            .flat_map(|c| c.iter())
            .fold(0.0f32, |m, s| m.max(s.abs()))
    }
}

pub fn remap_channels(d: &AudioData, channels: usize) -> AudioData {
    let channels = channels.max(1);
    if d.channels() == channels {
        return d.clone();
    }
    // no channels to take from: silence of the asked shape, never a division by zero (61)
    if d.ch.is_empty() {
        return AudioData::new(d.rate, channels, 0);
    }
    let n = d.frames();
    let mut out = AudioData::new(d.rate, channels, n);
    if channels == 1 {
        let k = d.channels() as f32;
        for i in 0..n {
            out.ch[0][i] = d.ch.iter().map(|c| c[i]).sum::<f32>() / k;
        }
    } else if d.channels() == 1 {
        for c in out.ch.iter_mut() {
            c.copy_from_slice(&d.ch[0]);
        }
    } else if channels == 2 && matches!(d.channels(), 6 | 8) {
        // 5.1 or 7.1 (WAV order: L R C LFE, then the surrounds in left/right pairs) to stereo:
        // the centre and every surround at -3 dB into their side, the LFE left out, scaled so
        // the mix can't pass full scale (the matrix FFmpeg uses by default). Taking channels 1
        // and 2 dropped the dialogue and the surrounds (ISSUES #727).
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let pairs = (d.channels() - 4) / 2;
        let norm = 1.0 / (1.0 + h + h * pairs as f32);
        for i in 0..n {
            let at = |c: usize| d.ch.get(c).and_then(|v| v.get(i)).copied().unwrap_or(0.0);
            let (mut l, mut r) = (at(0) + h * at(2), at(1) + h * at(2));
            for k in 0..pairs {
                l += h * at(4 + 2 * k);
                r += h * at(5 + 2 * k);
            }
            out.ch[0][i] = l * norm;
            out.ch[1][i] = r * norm;
        }
    } else {
        for (ci, c) in out.ch.iter_mut().enumerate() {
            c.copy_from_slice(&d.ch[ci % d.channels()]);
        }
    }
    out
}

/// Windowed-sinc resampler (offline quality).
pub fn resample(d: &AudioData, rate: u32) -> AudioData {
    if rate == d.rate || d.frames() == 0 {
        let mut o = d.clone();
        o.rate = rate;
        return o;
    }
    let ratio = rate as f64 / d.rate as f64;
    let n_out = ((d.frames() as f64) * ratio).round() as usize;
    let taps: i64 = 16;
    let cutoff = ratio.min(1.0);
    // the window spans 16 zero crossings of the sinc on each side whatever the ratio: 16 input
    // samples when going up, 16 / cutoff when going down. Kept at 16 input samples, a big step
    // down (192 to 8 kHz) cut the sinc before its first zero and let what lies above the new
    // Nyquist fold back (ISSUES #491).
    let width = ((taps as f64 / cutoff).ceil() as i64).max(taps);
    // the Hann-windowed sinc, tabled finely across its 16 crossings (read at |x| x cutoff, so
    // its size never grows with the ratio) with linear interpolation: computing a sine and a
    // cosine for every tap of every sample made this the slow half of a pitch shift
    const STEPS: usize = 1024;
    let table: Vec<f64> = (0..=(taps as usize * STEPS))
        .map(|j| {
            let u = j as f64 / STEPS as f64;
            let sinc = if u < 1e-9 {
                1.0
            } else {
                let pu = std::f64::consts::PI * u;
                pu.sin() / pu
            };
            sinc * (0.5 + 0.5 * (std::f64::consts::PI * u / taps as f64).cos())
        })
        .chain(std::iter::once(0.0))
        .collect();
    let kernel = |x: f64| {
        let p = x.abs() * cutoff * STEPS as f64;
        let j = p as usize;
        if j >= taps as usize * STEPS {
            return 0.0;
        }
        let f = p - j as f64;
        table[j] * (1.0 - f) + table[j + 1] * f
    };
    // every channel in blocks of output samples, on all cores
    const BLOCK: usize = 65536;
    let blocks = n_out.div_ceil(BLOCK);
    let mut ch: Vec<Vec<f32>> = Vec::with_capacity(d.channels());
    for src in &d.ch {
        let n = src.len() as i64;
        let parts = crate::par::map(blocks, || (), |_, b| {
            let (lo, hi) = (b * BLOCK, ((b + 1) * BLOCK).min(n_out));
            (lo..hi)
                .map(|i| {
                    let t = i as f64 / ratio;
                    let center = t.floor() as i64;
                    let mut acc = 0.0f64;
                    let mut wsum = 0.0f64;
                    for k in (center - width + 1)..=(center + width) {
                        if k < 0 || k >= n {
                            continue;
                        }
                        let wk = kernel(t - k as f64);
                        acc += src[k as usize] as f64 * wk;
                        wsum += wk;
                    }
                    if wsum.abs() > 1e-9 { (acc / wsum) as f32 } else { 0.0 }
                })
                .collect::<Vec<f32>>()
        });
        ch.push(parts.into_iter().flatten().collect());
    }
    AudioData { rate, ch }
}

pub struct LoadedFile {
    pub data: AudioData,
    pub bits: u16,
    pub float: bool,
    /// Only part of the file could be read (why): reading stopped with an error, or parts that
    /// failed to read were skipped. The audio holds what was read (ISSUES #371).
    pub partial: Option<String>,
}

pub const AUDIO_EXTS: &[&str] = &[
    "wav", "mp3", "flac", "ogg", "oga", "m4a", "aac", "aif", "aiff", "mp4", "mka", "webm", "caf",
];

pub fn is_audio_path(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Refuse to hold `bytes` more of audio when the computer cannot give that much memory (with
/// some room to spare): running out would end the program instead of reporting it.
pub fn ensure_room(bytes: u64) -> Result<(), String> {
    let Some(free) = crate::sysinfo::available_memory() else {
        return Ok(());
    };
    if bytes.saturating_add(256 << 20) > free {
        let gb = |b: u64| b as f64 / 1_073_741_824.0;
        return Err(format!(
            "Not enough memory to open this file: it needs about {:.1} GB and {:.1} GB is free. AudioCraft keeps audio in memory as 32-bit samples (about 0.7 GB per hour of stereo at 48 kHz); close other files or programs, or split very long recordings.",
            gb(bytes),
            gb(free)
        ));
    }
    Ok(())
}

/// Read decoded blocks (one `Vec` per channel) into `planar` until the end. A read that fails
/// skips its packet (up to 64 of them); a decode error once some audio is in ends the file
/// there. Returns why only part was read, if so: such a file opened as if complete, and Save
/// wrote the part that was read over the whole (ISSUES #371).
pub(crate) fn take_blocks(
    mut next: impl FnMut() -> Result<Option<Vec<Vec<f32>>>, craft_audio::AudioError>,
    planar: &mut [Vec<f32>],
) -> Result<Option<String>, String> {
    use craft_audio::AudioError;
    let chs = planar.len().max(1);
    let mut failed_reads = 0u32;
    let mut stopped: Option<String> = None;
    loop {
        let have = planar.first().map(|p| (p.len(), p.capacity())).unwrap_or((0, 0));
        let channels = match next() {
            Ok(Some(b)) => b,
            Ok(None) => break,
            // a read that failed skips its packet; a source that keeps failing ends the file
            Err(AudioError::Io(_)) if failed_reads < 64 => {
                failed_reads += 1;
                continue;
            }
            Err(e) if have.0 == 0 => return Err(e.to_string()),
            Err(e) => {
                stopped = Some(e.to_string());
                break;
            }
        };
        let n = channels.first().map(|c| c.len()).unwrap_or(0);
        // before the channels grow again, make sure the memory is there
        let (len, cap) = have;
        if len + n > cap {
            let next = (cap.max(1 << 16) * 2) as u64 * chs as u64 * 4;
            ensure_room(next.saturating_sub(cap as u64 * chs as u64 * 4))?;
        }
        for (c, p) in planar.iter_mut().enumerate() {
            match channels.get(c) {
                Some(src) => p.extend_from_slice(&src[..n.min(src.len())]),
                None => p.resize(p.len() + n, 0.0),
            }
        }
    }
    Ok(match (stopped, failed_reads) {
        (Some(e), _) => Some(format!("reading stopped with an error ({e})")),
        (None, 0) => None,
        (None, 1) => Some("a part of it could not be read and was skipped".into()),
        (None, n) => Some(format!("{n} parts of it could not be read and were skipped")),
    })
}

#[cfg(test)]
thread_local! {
    /// Frames `load_limited` decoded on this thread in its last call (for the tests: a decode
    /// that runs on past its cap returns the same length, so the length proves nothing; #728).
    pub static DECODED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Open any audio file AudioCraft reads (craft-audio: native WAV, AIFF, MP3, AAC, ALAC, Opus
/// decoders, its symphonia fallback for FLAC and Vorbis). Decoding streams block by block, so
/// the memory check happens before the audio grows, never after.
pub fn load(path: &Path) -> Result<LoadedFile, String> {
    load_limited(path, None, None)
}

/// `load`, keeping at most `max_frames` frames (the decode stops there) and returning
/// "cancelled" as soon as `cancel` is set. A video's soundtrack is read this way: its claimed
/// length caps it (ISSUES #689: an MP4 claiming 10 s with 12 hours of AAC decoded all of it),
/// and Cancel stops it (#690).
pub fn load_limited(path: &Path, max_frames: Option<usize>, cancel: Option<&std::sync::atomic::AtomicBool>) -> Result<LoadedFile, String> {
    load_limited_track(path, max_frames, cancel, None)
}

/// `load_limited` of the sound track `track` (counted among the file's sound tracks in file
/// order, as craft-audio counts them; None: its own choice, the first): a video's sound is the
/// track the video's own reading picked (ISSUES #790).
pub fn load_limited_track(
    path: &Path,
    max_frames: Option<usize>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    track: Option<usize>,
) -> Result<LoadedFile, String> {
    use craft_audio::{AudioError, Container, DecodeOptions, Decoder, ReadSeekSource, SampleFormat};
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let file_len = file.metadata().map(|m| m.len()).unwrap_or(u64::MAX);
    let source = ReadSeekSource::new(file).map_err(|e| e.to_string())?;
    let hint = (!ext.is_empty()).then_some(ext.as_str());
    let opts = match track {
        Some(t) => DecodeOptions::default().with_track(t),
        None => DecodeOptions::default(),
    };
    let mut dec = Decoder::open(source, hint, &opts).map_err(|e| match e {
        AudioError::Unsupported(m) => format!("Unsupported format: {m}"),
        e => e.to_string(),
    })?;
    let info = dec.info().clone();
    // a sample rate of 0 sized buffers by infinity and divided by zero (REVIEW item 21)
    if info.sample_rate == 0 {
        return Err("The file states a sample rate of 0 Hz.".into());
    }
    let chs = usize::from(info.channels).max(1);
    // a WAV, AIFF or FLAC file keeps the depth it was stored at (ISSUES #590: AIFF and FLAC
    // opened as 32-bit float, and Save wrote them back at another depth); the lossy formats
    // open as 32-bit float
    let (bits, float) = match (info.container, info.sample_format) {
        (Container::Wav | Container::Aiff | Container::Flac, SampleFormat::Int8) => (8, false),
        (Container::Wav | Container::Aiff | Container::Flac, SampleFormat::Int16) => (16, false),
        (Container::Wav | Container::Aiff | Container::Flac, SampleFormat::Int24) => (24, false),
        (Container::Wav | Container::Aiff | Container::Flac, SampleFormat::Int32) => (32, false),
        _ => (32, true),
    };
    let wav_float = info.container == Container::Wav && info.sample_format == SampleFormat::Float32;
    let mut planar: Vec<Vec<f32>> = vec![Vec::new(); chs];
    // the length is in the header: check the memory first, then fill the channels directly
    if dec.length_known() {
        // never more than the file can hold: a damaged header claiming 2^32 frames of 64
        // channels asked for about 1 TB, and where the free memory is unknown (macOS) nothing
        // stopped it (REVIEW item 55). Uncompressed audio holds at least a byte a sample;
        // compressed audio is allowed far more frames than bytes.
        let per_frame: u64 = match (info.container, info.sample_format) {
            (Container::Wav | Container::Aiff, SampleFormat::Int8) => chs as u64,
            (Container::Wav | Container::Aiff, SampleFormat::Int16) => 2 * chs as u64,
            (Container::Wav | Container::Aiff, SampleFormat::Int24) => 3 * chs as u64,
            (Container::Wav | Container::Aiff, _) => 4 * chs as u64,
            _ => 0,
        };
        let can_hold = file_len.checked_div(per_frame).unwrap_or_else(|| file_len.saturating_mul(64));
        let frames = usize::try_from(info.frames.min(can_hold)).unwrap_or(usize::MAX).min(max_frames.unwrap_or(usize::MAX));
        ensure_room((frames as u64).saturating_mul(chs as u64).saturating_mul(4))?;
        for p in planar.iter_mut() {
            // asked for, never assumed: no room is a message, not an end of the program
            p.try_reserve_exact(frames).map_err(|_| "Not enough memory to open this file.".to_string())?;
        }
    }
    let (mut taken, mut cancelled) = (0usize, false);
    let partial = take_blocks(
        || {
            if cancel.is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed)) {
                cancelled = true;
                return Ok(None);
            }
            if max_frames.is_some_and(|m| taken >= m) {
                return Ok(None);
            }
            let b = dec.next_block().map(|b| b.map(|b| b.channels))?;
            taken += b.as_ref().and_then(|c| c.first()).map_or(0, Vec::len);
            #[cfg(test)]
            DECODED.with(|d| d.set(taken));
            Ok(b)
        },
        &mut planar,
    )?;
    if cancelled {
        return Err("cancelled".into());
    }
    if let Some(m) = max_frames {
        for p in planar.iter_mut() {
            p.truncate(m);
        }
    }
    if planar[0].is_empty() && info.frames > 0 {
        return Err("No audio decoded".into());
    }
    // Preferences > Data: a 32-bit float file above 0 dBFS is clipped on open when asked
    if wav_float && crate::prefs::clip_float_on_open() {
        for p in planar.iter_mut() {
            for v in p.iter_mut() {
                *v = v.clamp(-1.0, 1.0);
            }
        }
    }
    // a cut-off last frame: every channel the same length
    let frames = planar.iter().map(|p| p.len()).min().unwrap_or(0);
    for p in planar.iter_mut() {
        p.truncate(frames);
        // a header that overstated the length leaves no idle memory behind
        if p.capacity() > 2 * p.len().max(1) {
            p.shrink_to_fit();
        }
    }
    Ok(LoadedFile {
        partial,
        data: AudioData {
            rate: info.sample_rate,
            // (a rate of 0 is refused above, REVIEW item 21)
            ch: planar,
        },
        bits,
        float,
    })
}

pub fn save_wav(path: &Path, d: &AudioData, bits: u16, float: bool) -> Result<(), String> {
    write_atomic(path, &wav_bytes(d, bits, float)?)
}

/// Multi-resolution min/max peaks for fast waveform drawing: craft-audio's overview
/// (`peak_file::PeakLevels`, built by its `PeakBuilder`). A long file's overview after an edit is
/// built in parts of [`PEAK_PART`] frames on a few threads (craft's builder is one pass on one
/// thread; one part for a 20-minute take paused the window after every edit); an opened file gets
/// one overview of the whole file, built off the window's thread, which the media cache saves as
/// a craft peak file (`peakcache.rs`). craft's overview holds at most 256 channels, so a file with
/// more gets one part per group of 256 (ISSUES #651: it got none, and every repaint read every
/// sample). No parts (no channels, or no room): the waveform is drawn from the samples themselves.
#[derive(Default, Clone)]
pub struct Peaks {
    /// The parts: each covers frames from `start` and channels from `ch0`. Group by group (in
    /// channel order), and within a group in time order and back to back.
    parts: Vec<PeakPart>,
    /// (frames, channels) the parts cover, worked out once when they are put together: `range`
    /// checked every part on every call (ISSUES #661). None when they don't fit together.
    covers: Option<(usize, usize)>,
    /// Each channel's samples that are no finite number (frame, value), in frame order, at most
    /// `NON_FINITE_KEPT` a channel: craft's buckets leave them out of their min and max, so an
    /// infinite sample vanished once zoomed out though Save refuses the file for it (ISSUES #663).
    odd: Vec<Vec<(usize, f32)>>,
}

/// The non-finite samples a channel's overview remembers.
const NON_FINITE_KEPT: usize = 4096;

#[derive(Clone)]
struct PeakPart {
    start: usize,
    ch0: usize,
    levels: craft_audio::peak_file::PeakLevels,
}

/// Frames per finest bucket, and finer buckets merged into one of the next level: 64, 1024,
/// 16384 ... frames per bucket, the steps AudioCraft's own overview had.
pub const PEAK_BUCKET: u32 = 64;
pub const PEAK_FANOUT: u16 = 16;
/// Frames per part of an overview built on several threads (about 87 s at 48 kHz).
pub const PEAK_PART: usize = 1 << 22;
/// The shortest part a wide file's overview is built in (a whole number of every level's buckets
/// up to 16,384 frames each).
pub const PEAK_MIN_PART: usize = 1 << 18;
/// Channels per part: craft's overview holds no more.
pub const PEAK_CHANNELS: usize = craft_audio::peak_file::MAX_CHANNELS as usize;

impl Peaks {
    fn options() -> craft_audio::peak_file::PeakOptions {
        craft_audio::peak_file::PeakOptions::default().with_frames_per_bucket(PEAK_BUCKET).with_fanout(PEAK_FANOUT)
    }

    /// craft's overview of frames [a, b) of channels `chs` of `d`.
    fn build_part(d: &AudioData, chs: std::ops::Range<usize>, a: usize, b: usize) -> Option<craft_audio::peak_file::PeakLevels> {
        let channels = d.ch.get(chs)?;
        let mut builder = craft_audio::peak_file::PeakBuilder::new(u16::try_from(channels.len()).ok()?, Self::options()).ok()?;
        let mut at = a;
        while at < b {
            let end = (at + (1 << 16)).min(b);
            let parts: Vec<&[f32]> = channels.iter().map(|c| c.get(at..end).unwrap_or_default()).collect();
            builder.push_planar(&parts).ok()?;
            at = end;
        }
        builder.finish().ok()
    }

    /// The overview of `d` in the parts `starts` (first frames) x channel groups, on at most
    /// `par::threads()` threads (ISSUES #369: one thread per part started hundreds and a
    /// refused one panicked). No parts when one can't be built.
    fn build_parts(d: &AudioData, starts: &[usize]) -> Peaks {
        let (n, chans) = (d.frames(), d.channels());
        let jobs: Vec<(usize, usize, usize)> = (0..chans)
            .step_by(PEAK_CHANNELS)
            .flat_map(|ch0| starts.iter().enumerate().map(move |(i, &s)| (ch0, s, starts.get(i + 1).copied().unwrap_or(n))))
            .collect();
        let built = if jobs.len() == 1 {
            vec![Self::build_part(d, 0..chans, 0, n)]
        } else {
            crate::par::map(jobs.len(), || (), |_, i| {
                let (ch0, a, b) = jobs[i];
                Self::build_part(d, ch0..(ch0 + PEAK_CHANNELS).min(chans), a, b)
            })
        };
        let parts: Option<Vec<PeakPart>> = jobs.iter().zip(built).map(|(&(ch0, start, _), l)| Some(PeakPart { start, ch0, levels: l? })).collect();
        let mut p = Peaks::of_parts(parts.unwrap_or_default());
        p.mark_non_finite(d);
        p
    }

    /// Note where `d`'s non-finite samples are (an overview read from the media cache has its
    /// buckets only).
    pub fn mark_non_finite(&mut self, d: &AudioData) {
        self.odd = crate::par::map(d.channels(), || (), |_, c| {
            let mut v = Vec::new();
            for (i, &x) in d.ch[c].iter().enumerate() {
                if !x.is_finite() {
                    v.push((i, x));
                    if v.len() >= NON_FINITE_KEPT {
                        break;
                    }
                }
            }
            v
        });
    }

    /// The overview of `d`; a long or wide one in parts (`PEAK_PART` frames for mono, shorter for
    /// more channels, at least `PEAK_MIN_PART`).
    pub fn build(d: &AudioData) -> Peaks {
        let n = d.frames();
        // by samples (frames x channels), not frames: an 8-channel 2:50 file went through one
        // pass on one thread after every edit, from the window's thread (ISSUES #660). A wider
        // file gets shorter parts, so the parts spread over the cores whatever its channels.
        let chans = d.channels().max(1);
        if n.saturating_mul(chans) < PEAK_PART * 2 {
            return Self::build_whole(d);
        }
        let part = (PEAK_PART >> chans.next_power_of_two().trailing_zeros()).max(PEAK_MIN_PART);
        Self::build_parts(d, &(0..n).step_by(part).collect::<Vec<_>>())
    }

    /// The overview of `d` in one part per channel group, the one the media cache saves (when
    /// there is one group).
    pub fn build_whole(d: &AudioData) -> Peaks {
        Self::build_parts(d, &[0])
    }

    pub fn from_whole(levels: Option<craft_audio::peak_file::PeakLevels>) -> Peaks {
        Peaks::of_parts(levels.map(|levels| vec![PeakPart { start: 0, ch0: 0, levels }]).unwrap_or_default())
    }

    fn of_parts(parts: Vec<PeakPart>) -> Peaks {
        let covers = Self::extent(&parts);
        Peaks { parts, covers, odd: Vec::new() }
    }

    /// The overview when it is one part (built by `build_whole`, 256 channels or fewer).
    pub fn whole(&self) -> Option<&craft_audio::peak_file::PeakLevels> {
        match self.parts.as_slice() {
            [p] if p.start == 0 && p.ch0 == 0 => Some(&p.levels),
            _ => None,
        }
    }

    /// No overview to draw from.
    pub fn is_empty(&self) -> bool {
        self.parts.iter().all(|p| p.levels.levels().is_empty())
    }

    /// Whether the parts cover `d` exactly (worked out once, in `extent`).
    fn fits(&self, d: &AudioData) -> bool {
        self.covers == Some((d.frames(), d.channels()))
    }

    /// (frames, channels) `parts` cover when they fit together: channel groups side by side,
    /// each covering the same frames back to back.
    fn extent(parts: &[PeakPart]) -> Option<(usize, usize)> {
        let (mut ch_next, mut next, mut group, mut n) = (0usize, 0usize, None::<(usize, usize)>, None::<usize>);
        for p in parts {
            let width = usize::from(p.levels.channels());
            match group {
                Some((ch0, w)) if ch0 == p.ch0 && w == width => {}
                _ => {
                    // a new group: the one before ended where the first did; this one starts
                    // where that one's channels ended
                    if group.is_some() {
                        if n.is_some_and(|n| n != next) {
                            return None;
                        }
                        n = Some(next);
                    }
                    if p.ch0 != ch_next {
                        return None;
                    }
                    group = Some((p.ch0, width));
                    ch_next = p.ch0 + width;
                    next = 0;
                }
            }
            if p.start != next {
                return None;
            }
            next = p.start.saturating_add(p.levels.frames() as usize);
        }
        if parts.is_empty() || n.is_some_and(|n| n != next) {
            return None;
        }
        Some((next, ch_next))
    }

    /// Min/max over frame range [a,b) for channel c: in each part it touches, from the coarsest
    /// level whose buckets fit twice in the range there, or from the samples for short ranges
    /// (and when the overview doesn't match the audio).
    pub fn range(&self, d: &AudioData, c: usize, a: usize, b: usize) -> Option<(f32, f32)> {
        let n = d.frames();
        let a = a.min(n);
        let b = b.min(n);
        if b <= a || c >= d.channels() {
            return None;
        }
        let merge = |(lo, hi): (f32, f32), (x, y): (f32, f32)| (lo.min(x), hi.max(y));
        let raw = |a: usize, b: usize| d.ch[c].get(a..b).map(|s| s.iter().fold((f32::MAX, f32::MIN), |m, &v| merge(m, (v, v))));
        if !self.fits(d) {
            return raw(a, b);
        }
        let mut acc: Option<(f32, f32)> = None;
        // from the first part that reaches (channel c, frame a) on until the range ends: the
        // parts are in channel-group order, then time order (ISSUES #661)
        let width = |p: &PeakPart| usize::from(p.levels.channels());
        let first = self.parts.partition_point(|p| p.ch0 + width(p) <= c || (p.ch0 <= c && p.start + p.levels.frames() as usize <= a));
        for p in self.parts.get(first..).unwrap_or_default() {
            let (lv, start) = (&p.levels, p.start);
            let ch = usize::from(lv.channels());
            if p.ch0 > c || start >= b {
                break;
            }
            let lc = c - p.ch0;
            let end = start + lv.frames() as usize;
            let (pa, pb) = (a.max(start), b.min(end));
            if pb <= pa {
                continue;
            }
            let (la, lb) = (pa - start, pb - start);
            let span = (lb - la) as u64;
            // the coarsest level whose buckets fit twice in the range and stay small beside it
            // (at most a sixteenth of it, or 16,384 frames as AudioCraft's own overview had):
            // coarser edge buckets reached half a column past the range, and a transient drew
            // in the column beside its own (ISSUES #662)
            let pick = lv.levels().iter().enumerate().rev().find(|(_, info)| {
                let fb = info.frames_per_bucket;
                span >= fb.saturating_mul(2) && (fb.saturating_mul(16) <= span || fb <= 16_384)
            });
            let got = match pick {
                Some((l, info)) => {
                    let fb = usize::try_from(info.frames_per_bucket).ok()?.max(1);
                    let ia = la / fb;
                    let ib = lb.div_ceil(fb).min(usize::try_from(info.buckets).ok()?);
                    let buckets = lv.level(l)?.get(ia * ch..ib * ch)?;
                    buckets.iter().skip(lc).step_by(ch).map(|k| (k.min, k.max)).reduce(merge)
                }
                None => raw(pa, pb),
            };
            if let Some(g) = got {
                acc = Some(acc.map_or(g, |m| merge(m, g)));
            }
        }
        // the non-finite samples in the range, which the buckets left out: an infinity at its
        // sign's full scale, a NaN both ways (ISSUES #663)
        if let Some(list) = self.odd.get(c) {
            let from = list.partition_point(|p| p.0 < a);
            for &(_, v) in list[from..].iter().take_while(|p| p.0 < b) {
                let g = if v.is_nan() { (-1.0, 1.0) } else { (v, v) };
                acc = Some(acc.map_or(g, |m| merge(m, g)));
            }
        }
        acc
    }

    /// For tests: whether the overview covers `d` (and so `range` reads it, not the samples).
    #[cfg(test)]
    pub fn covers(&self, d: &AudioData) -> bool {
        self.fits(d)
    }
}

pub fn db(v: f32) -> f32 {
    if v <= 1e-9 { -180.0 } else { 20.0 * v.log10() }
}
pub fn undb(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}

/// `v` kept between `lo` and `hi`, like `clamp`, but it never panics: when the bounds cross
/// (a low sample rate pushes a frequency's top below its bottom, a panel too small for a
/// widget's margins) the upper bound wins, and a NaN `v` becomes `lo` (or `hi`).
pub fn fit<T: PartialOrd + Copy>(v: T, lo: T, hi: T) -> T {
    let v = if v >= lo { v } else { lo };
    if v <= hi { v } else { hi }
}

pub fn fmt_time(t: f64) -> String {
    let t = t.max(0.0);
    let total_ms = (t * 1000.0).round() as u64;
    let ms = total_ms % 1000;
    let s = (total_ms / 1000) % 60;
    let m = (total_ms / 60000) % 60;
    let h = total_ms / 3_600_000;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{ms:03}")
    } else {
        format!("{m}:{s:02}.{ms:03}")
    }
}

pub fn parse_time(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split(':').collect();
    let mut total = 0.0;
    for p in parts {
        let v: f64 = p.trim().parse().ok()?;
        total = total * 60.0 + v;
    }
    Some(total)
}

// ---------------------------------------------------------------- safe saving and more formats

/// Write bytes to `path` safely: write a temporary file next to it, flush it to disk, then
/// replace the target in one step. A crash or a full disk never leaves a half-written file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    // craft-atomic (craft-libs): staged beside the file, flushed to disk, then renamed over it,
    // with retries while a virus scanner or indexer holds the new file for a moment
    craft_atomic::atomic_write(path, bytes).map_err(|e| {
        if path.parent().is_some_and(|d| !d.as_os_str().is_empty() && !d.is_dir()) {
            format!("could not write {}: {e}", path.display())
        } else {
            format!("could not replace {}: {e}", path.display())
        }
    })
}

/// `write_atomic` for a file only this account may read (the preferences and the hand-over
/// file hold access tokens): on Unix the file is `0600` and its folder `0700`, an existing file
/// tightened before it is replaced (the replacement keeps the old file's mode). REVIEW item 27.
pub fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
        if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(d);
            let _ = std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o700));
        }
        if path.is_file() {
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
    }
    craft_atomic::WriteOptions::default()
        .with_new_file_permissions(craft_atomic::NewFilePermissions::Private)
        .atomic_write(path, bytes)
        .map_err(|e| format!("could not write {}: {e}", path.display()))
}

/// The container a path's extension asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaveFormat {
    Wav,
    Aiff,
    Flac,
    Mp3,
    Aac,
}

impl SaveFormat {
    pub fn from_path(p: &Path) -> Option<SaveFormat> {
        match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "wav" | "bwf" => Some(SaveFormat::Wav),
            "aif" | "aiff" => Some(SaveFormat::Aiff),
            "flac" => Some(SaveFormat::Flac),
            "mp3" => Some(SaveFormat::Mp3),
            "m4a" | "aac" | "mp4" => Some(SaveFormat::Aac),
            _ => None,
        }
    }
    pub fn lossy(self) -> bool {
        matches!(self, SaveFormat::Mp3 | SaveFormat::Aac)
    }
}

pub const SAVE_FILTERS: &[(&str, &[&str])] = &[
    ("Wave PCM / Broadcast Wave (*.wav)", &["wav"]),
    ("AIFF (*.aif, *.aiff)", &["aif", "aiff"]),
    ("FLAC (*.flac)", &["flac"]),
    ("MP3 (*.mp3)", &["mp3"]),
    ("AAC (*.m4a)", &["m4a"]),
];

/// Triangular (TPDF) dither noise in least-significant bits, from a small fixed-seed
/// generator, so a 16-bit or 24-bit file carries noise instead of distortion at low levels
/// (Preferences > Data). Off when the depth is 0.
struct Dither {
    s: u32,
    lsb: f32,
}

impl Dither {
    fn new(lsb: f32) -> Self {
        Dither {
            s: 0x9E37_79B9,
            lsb: if lsb.is_finite() { lsb.max(0.0) } else { 0.0 },
        }
    }

    fn unit(&mut self) -> f32 {
        self.s ^= self.s << 13;
        self.s ^= self.s >> 17;
        self.s ^= self.s << 5;
        self.s as f32 / u32::MAX as f32
    }

    fn noise(&mut self) -> f32 {
        if self.lsb <= 0.0 {
            0.0
        } else {
            (self.unit() - self.unit()) * self.lsb
        }
    }
}

/// A sample as an integer of `maxv` full scale, dithered when asked.
fn quantize(v: f32, maxv: f32, d: &mut Dither) -> i32 {
    (v.clamp(-1.0, 1.0) * maxv + d.noise())
        .round()
        .clamp(-maxv - 1.0, maxv) as i32
}

/// A WAV file of `d`: integer PCM (8, 16, 24 or 32 bits, dithered as Preferences > Data asks)
/// or 32-bit float. The samples are quantized here; craft-audio writes the header around them.
fn wav_bytes(d: &AudioData, bits: u16, float: bool) -> Result<Vec<u8>, String> {
    let (bits, float) = match (bits, float) {
        (32, true) => (32, true),
        (8, _) => (8, false),
        (16, _) => (16, false),
        (24, _) => (24, false),
        (32, false) => (32, false),
        _ => (32, true),
    };
    let chs = u16::try_from(d.channels()).map_err(|_| "too many channels for a WAV file")?;
    let n = d.frames();
    let bytes_per = usize::from(bits / 8);
    let data_len = n
        .checked_mul(d.channels())
        .and_then(|v| v.checked_mul(bytes_per))
        .ok_or("the audio is too long for a WAV file")?;
    if float {
        let mut out = craft_audio::wav_float_header(d.rate, chs, n as u64).map_err(|e| e.to_string())?;
        out.reserve(data_len);
        for i in 0..n {
            for c in &d.ch {
                // a channel shorter than the first is silence there, never a panic (ISSUES #654)
                out.extend_from_slice(&c.get(i).copied().unwrap_or(0.0).to_le_bytes());
            }
        }
        return Ok(out);
    }
    if data_len > (u32::MAX - 64) as usize {
        return Err("the audio is too long for a WAV file (4 GB); save it as 32-bit float or split it".into());
    }
    Ok(craft_audio::pcm_wav_file(&pcm_le(d, bits), chs, d.rate, bits))
}

/// `d` quantized (and dithered, Preferences > Data) to WAV-style integer PCM of `bits` (8, 16, 24
/// or 32): interleaved, little-endian, 8-bit unsigned. The WAV and AIFF writers both store this.
fn pcm_le(d: &AudioData, bits: u16) -> Vec<u8> {
    let bytes_per = usize::from(bits / 8);
    let maxv = ((1i64 << (bits - 1)) - 1) as f32;
    let mut dz = Dither::new(crate::prefs::dither_lsb());
    let mut pcm = Vec::with_capacity(d.frames().saturating_mul(d.channels()).saturating_mul(bytes_per));
    for i in 0..d.frames() {
        for c in &d.ch {
            let q = quantize(c.get(i).copied().unwrap_or(0.0), maxv, &mut dz);
            if bits == 8 {
                // 8-bit WAV samples are unsigned
                pcm.push((q + 128).clamp(0, 255) as u8);
            } else {
                pcm.extend_from_slice(&q.to_le_bytes()[..bytes_per]);
            }
        }
    }
    pcm
}

/// Civil date and time (UTC) for BWF metadata, without extra dependencies.
fn utc_now() -> (String, String) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (
        format!("{y:04}-{m:02}-{d:02}"),
        format!("{:02}:{:02}:{:02}", rem / 3600, rem % 3600 / 60, rem % 60),
    )
}

/// The metadata key an export puts its markers under (JSON: `[[seconds, length, name], ...]`).
pub const MARKERS_KEY: &str = "markers";

/// Markers as an export carries them in its metadata (see `MARKERS_KEY`).
pub fn markers_to_meta(meta: &mut std::collections::BTreeMap<String, String>, markers: &[crate::session::Marker], from: f64, to: f64) {
    let v: Vec<serde_json::Value> = markers
        .iter()
        .filter(|m| m.time >= from && m.time <= to)
        .map(|m| serde_json::json!([m.time - from, m.duration, m.name]))
        .collect();
    if !v.is_empty() {
        meta.insert(MARKERS_KEY.into(), serde_json::Value::Array(v).to_string());
    }
}

fn markers_from_meta(s: &str) -> Vec<(f64, f64, String)> {
    serde_json::from_str::<Vec<(f64, f64, String)>>(s).unwrap_or_default()
}

/// Append a `cue ` chunk and a `LIST adtl` with each marker's name (`labl`) and, for a region,
/// its length (`ltxt`), positions in samples at `rate`. A plain RIFF file only.
fn add_cue(mut wav: Vec<u8>, markers: &[(f64, f64, String)], rate: u32) -> Vec<u8> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || markers.is_empty() {
        return wav;
    }
    let at = |t: f64| (t.max(0.0) * rate as f64).round().min(u32::MAX as f64) as u32;
    let mut cue = Vec::new();
    cue.extend_from_slice(&(markers.len() as u32).to_le_bytes());
    for (i, (t, _, _)) in markers.iter().enumerate() {
        let id = i as u32 + 1;
        cue.extend_from_slice(&id.to_le_bytes());
        cue.extend_from_slice(&at(*t).to_le_bytes());
        cue.extend_from_slice(b"data");
        cue.extend_from_slice(&0u32.to_le_bytes());
        cue.extend_from_slice(&0u32.to_le_bytes());
        cue.extend_from_slice(&at(*t).to_le_bytes());
    }
    let mut adtl = b"adtl".to_vec();
    for (i, (_, len, name)) in markers.iter().enumerate() {
        let id = i as u32 + 1;
        let mut text: Vec<u8> = name.bytes().filter(|c| *c != 0).take(1024).collect();
        text.push(0);
        adtl.extend_from_slice(b"labl");
        adtl.extend_from_slice(&(4 + text.len() as u32).to_le_bytes());
        adtl.extend_from_slice(&id.to_le_bytes());
        adtl.extend_from_slice(&text);
        if text.len() % 2 == 1 {
            adtl.push(0);
        }
        if *len > 0.0 && len.is_finite() {
            adtl.extend_from_slice(b"ltxt");
            adtl.extend_from_slice(&20u32.to_le_bytes());
            adtl.extend_from_slice(&id.to_le_bytes());
            adtl.extend_from_slice(&at(*len).to_le_bytes());
            adtl.extend_from_slice(b"rgn ");
            adtl.extend_from_slice(&[0u8; 8]);
        }
    }
    wav.extend_from_slice(b"cue ");
    wav.extend_from_slice(&(cue.len() as u32).to_le_bytes());
    wav.extend_from_slice(&cue);
    wav.extend_from_slice(b"LIST");
    wav.extend_from_slice(&(adtl.len() as u32).to_le_bytes());
    wav.extend_from_slice(&adtl);
    let riff = riff_size(wav.len()).unwrap_or(u32::MAX);
    wav[4..8].copy_from_slice(&riff.to_le_bytes());
    wav
}

/// The RIFF size field for a WAV of `len` bytes; an error past 4 GB, where the field can't hold
/// it (metadata added after the size check pushed a file over and wrapped it; REVIEW item 54).
pub fn riff_size(len: usize) -> Result<u32, String> {
    u32::try_from(len.saturating_sub(8))
        .map_err(|_| "the file with its metadata would be larger than a WAV can hold (4 GB): save as RF64 by choosing 32-bit float, or untick the metadata".to_string())
}

/// Insert a Broadcast Wave `bext` chunk into WAV bytes.
fn add_bext(mut wav: Vec<u8>, description: &str, time_reference: u64) -> Vec<u8> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return wav;
    }
    let mut b = Vec::with_capacity(610);
    let fixed = |s: &str, n: usize, b: &mut Vec<u8>| {
        let mut bytes: Vec<u8> = s.bytes().filter(|c| c.is_ascii()).take(n).collect();
        bytes.resize(n, 0);
        b.extend_from_slice(&bytes);
    };
    let (date, time) = utc_now();
    fixed(description, 256, &mut b);
    fixed("AudioCraft", 32, &mut b);
    fixed("", 32, &mut b);
    fixed(&date, 10, &mut b);
    fixed(&time, 8, &mut b);
    b.extend_from_slice(&(time_reference as u32).to_le_bytes());
    b.extend_from_slice(&((time_reference >> 32) as u32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&[0u8; 64]);
    b.extend_from_slice(&[0u8; 10]);
    b.extend_from_slice(&[0u8; 180]);
    b.extend_from_slice(b"A=PCM,T=AudioCraft\r\n");
    if b.len() % 2 == 1 {
        b.push(0);
    }
    let mut chunk = b"bext".to_vec();
    chunk.extend_from_slice(&(b.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&b);
    let tail = wav.split_off(12);
    wav.extend_from_slice(&chunk);
    wav.extend_from_slice(&tail);
    let riff = riff_size(wav.len()).unwrap_or(u32::MAX);
    wav[4..8].copy_from_slice(&riff.to_le_bytes());
    wav
}

/// True when WAV bytes carry a Broadcast Wave `bext` chunk.
pub fn has_bext(path: &Path) -> bool {
    use std::io::Read;
    let mut buf = vec![0u8; 4096];
    let n = std::fs::File::open(path)
        .and_then(|mut f| f.read(&mut buf))
        .unwrap_or(0);
    wav_has_chunk(&buf[..n], b"bext")
}

/// Whether the RIFF chunks in `head` (the start of a WAV) include `id`, walking chunk headers:
/// the bytes "bext" in samples or a comment are no chunk (REVIEW item 62).
pub fn wav_has_chunk(head: &[u8], id: &[u8; 4]) -> bool {
    if head.len() < 12 || !(head.starts_with(b"RIFF") || head.starts_with(b"RF64")) || &head[8..12] != b"WAVE" {
        return false;
    }
    let mut at = 12usize;
    while at + 8 <= head.len() {
        if &head[at..at + 4] == id {
            return true;
        }
        let size = u32::from_le_bytes([head[at + 4], head[at + 5], head[at + 6], head[at + 7]]) as usize;
        let Some(next) = at.checked_add(8).and_then(|x| x.checked_add(size + (size & 1))) else {
            return false;
        };
        at = next;
    }
    false
}

/// An AIFF file of `d` at 8, 16 or 24 bits: the samples quantized (and dithered) as for WAV, then
/// laid out by craft-audio's AIFF writer (`pcm_aiff_file`: big-endian, 8-bit signed, the sample
/// rate as an exact 80-bit float, the odd byte padded).
fn aiff_bytes(d: &AudioData, bits: u16) -> Result<Vec<u8>, String> {
    // 24 or more (32-bit integer and float files too) as 24: they fell to 16 bits without a
    // word (ISSUES.md #370)
    let bits = if bits >= 24 {
        24u16
    } else if bits == 8 {
        8
    } else {
        16
    };
    let chs = u16::try_from(d.channels()).map_err(|_| "too many channels for an AIFF file")?;
    // AIFF's sizes are 32-bit: past 4 GB they wrapped and the file was broken without a word
    // (REVIEW item 16); craft's writer would cap them instead, so this check stays
    let bps = usize::from(bits / 8);
    aiff_fits(d.frames(), d.channels(), bps)?;
    // craft's header, then the samples quantized (and dithered) as for WAV and laid out
    // big-endian (8-bit signed) straight into one buffer asked for once: building the PCM and
    // then craft's copy of it needed two to four times the file in memory, and a failed growth
    // ended AudioCraft (ISSUES #648)
    let data_len = d.frames() * d.channels() * bps;
    let head = craft_audio::pcm_aiff_header(d.frames() as u32, chs, d.rate, bits);
    let mut out: Vec<u8> = Vec::new();
    out.try_reserve_exact(head.len() + data_len + (data_len & 1)).map_err(|_| "Not enough memory to save this AIFF file.".to_string())?;
    out.extend_from_slice(&head);
    let maxv = ((1i64 << (bits - 1)) - 1) as f32;
    let mut dz = Dither::new(crate::prefs::dither_lsb());
    for i in 0..d.frames() {
        for c in &d.ch {
            let q = quantize(c.get(i).copied().unwrap_or(0.0), maxv, &mut dz);
            if bits == 8 {
                out.push(q.clamp(-128, 127) as i8 as u8);
            } else {
                out.extend_from_slice(&q.to_be_bytes()[4 - bps..]);
            }
        }
    }
    if data_len & 1 == 1 {
        out.push(0);
    }
    Ok(out)
}

/// Whether an AIFF of `frames` x `channels` x `bytes` per sample fits its 32-bit sizes.
pub fn aiff_fits(frames: usize, channels: usize, bytes: usize) -> Result<(), String> {
    let data = frames.checked_mul(channels).and_then(|x| x.checked_mul(bytes));
    match data.and_then(|d| d.checked_add(4 + 26 + 16)) {
        Some(total) if total <= u32::MAX as usize && frames <= u32::MAX as usize => Ok(()),
        _ => Err("the audio is too long for an AIFF file (4 GB): save as WAV with 32-bit float (RF64), or split it".into()),
    }
}

/// A FLAC file of `d` at 16 or 24 bits. The samples are quantized (and dithered) here, exactly
/// as for WAV; craft-audio's FLAC encoder stores those integers losslessly.
fn flac_bytes(d: &AudioData, bits: u16) -> Result<Vec<u8>, String> {
    use craft_audio::{AudioBuffer, BitDepth, EncodeFormat, EncodeOptions};
    let mut dz = Dither::new(crate::prefs::dither_lsb());
    // 24 or more as 24, the most FLAC is written with here (ISSUES.md #370)
    let bits = if bits >= 24 { 24u32 } else { 16 };
    let maxv = ((1i64 << (bits - 1)) - 1) as f32;
    // each integer as a float the encoder turns back into the same integer: q / 2^(bits-1)
    // is exact in f32 at these depths
    let scale = 1.0 / (1i64 << (bits - 1)) as f32;
    let mut planar = vec![Vec::with_capacity(d.frames()); d.channels()];
    for i in 0..d.frames() {
        for (c, ch) in d.ch.iter().enumerate() {
            planar[c].push(quantize(ch.get(i).copied().unwrap_or(0.0), maxv, &mut dz) as f32 * scale);
        }
    }
    let buf = AudioBuffer {
        sample_rate: d.rate,
        channels: planar,
    };
    let depth = if bits == 24 { BitDepth::Int24 } else { BitDepth::Int16 };
    craft_audio::encode(&buf, &EncodeOptions::new(EncodeFormat::Flac).with_bit_depth(depth))
        .map_err(|e| format!("FLAC encoding failed: {e}"))
}

/// RIFF INFO fields: (key in the metadata map, chunk id).
pub const RIFF_INFO: [(&str, &[u8; 4]); 8] = [
    ("Title", b"INAM"),
    ("Artist", b"IART"),
    ("Album", b"IPRD"),
    ("Genre", b"IGNR"),
    ("Comment", b"ICMT"),
    ("Copyright", b"ICOP"),
    ("Date", b"ICRD"),
    ("Engineer", b"IENG"),
];

/// Append a LIST/INFO chunk with the file's metadata (skipped when there is none).
fn add_info(mut wav: Vec<u8>, meta: &std::collections::BTreeMap<String, String>) -> Vec<u8> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" {
        return wav;
    }
    let mut body = b"INFO".to_vec();
    for (key, id) in RIFF_INFO {
        if let Some(v) = meta.get(key).filter(|v| !v.trim().is_empty()) {
            let mut text: Vec<u8> = v.bytes().filter(|c| *c != 0).collect();
            text.push(0);
            if text.len() % 2 == 1 {
                text.push(0);
            }
            body.extend_from_slice(id.as_slice());
            body.extend_from_slice(&((text.len()) as u32).to_le_bytes());
            body.extend_from_slice(&text);
        }
    }
    if body.len() == 4 {
        return wav;
    }
    wav.extend_from_slice(b"LIST");
    wav.extend_from_slice(&(body.len() as u32).to_le_bytes());
    wav.extend_from_slice(&body);
    let riff = riff_size(wav.len()).unwrap_or(u32::MAX);
    wav[4..8].copy_from_slice(&riff.to_le_bytes());
    wav
}

/// Append an iXML chunk with the production fields (skipped when there are none).
fn add_ixml(mut wav: Vec<u8>, meta: &std::collections::BTreeMap<String, String>) -> Vec<u8> {
    // a plain RIFF file only: an RF64 file (a float WAV over 4 GB) keeps 0xFFFFFFFF there and
    // its sizes in `ds64` (REVIEW item 17), as `add_bext` and `add_info` already do
    if wav.len() < 12 || &wav[0..4] != b"RIFF" {
        return wav;
    }
    let fields = [
        ("Project", "PROJECT"),
        ("Scene", "SCENE"),
        ("Take", "TAKE"),
        ("Tape", "TAPE"),
        ("Note", "NOTE"),
    ];
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let inner: String = fields
        .iter()
        .filter_map(|(k, tag)| {
            meta.get(&format!("ixml.{k}"))
                .filter(|v| !v.is_empty())
                .map(|v| format!("<{tag}>{}</{tag}>", esc(v)))
        })
        .collect();
    if inner.is_empty() || wav.len() < 12 {
        return wav;
    }
    let mut x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><BWFXML><IXML_VERSION>1.5</IXML_VERSION>{inner}</BWFXML>").into_bytes();
    if x.len() % 2 == 1 {
        x.push(0);
    }
    wav.extend_from_slice(b"iXML");
    wav.extend_from_slice(&(x.len() as u32).to_le_bytes());
    wav.extend_from_slice(&x);
    let riff = riff_size(wav.len()).unwrap_or(u32::MAX);
    wav[4..8].copy_from_slice(&riff.to_le_bytes());
    wav
}

/// Read the RIFF INFO fields of a WAV file into a metadata map (empty when there are none).
pub fn read_wav_meta(path: &Path) -> std::collections::BTreeMap<String, String> {
    match std::fs::File::open(path) {
        Ok(f) => read_wav_meta_from(&mut std::io::BufReader::new(f)),
        Err(_) => Default::default(),
    }
}

/// `read_wav_meta` from a reader: the chunk headers are walked with seeks and only the
/// LIST/INFO body is read (reading the whole file, a 2 GB WAV cost seconds and 2 GB more
/// memory; REVIEW item 14).
pub fn read_wav_meta_from<R: std::io::Read + std::io::Seek>(r: &mut R) -> std::collections::BTreeMap<String, String> {
    use std::io::SeekFrom;
    let mut m = std::collections::BTreeMap::new();
    let mut head = [0u8; 12];
    if r.read_exact(&mut head).is_err() || &head[0..4] != b"RIFF" {
        return m;
    }
    let mut ch = [0u8; 8];
    // a bounded walk: a damaged file never loops for ever
    for _ in 0..10_000 {
        if r.read_exact(&mut ch).is_err() {
            break;
        }
        let len = u32::from_le_bytes([ch[4], ch[5], ch[6], ch[7]]) as u64;
        let padded = len + (len & 1);
        if &ch[0..4] == b"LIST" && (4..=(1 << 20)).contains(&len) {
            let mut body = vec![0u8; len as usize];
            if r.read_exact(&mut body).is_err() {
                break;
            }
            if len & 1 == 1 && r.seek(SeekFrom::Current(1)).is_err() {
                break;
            }
            if &body[0..4] == b"INFO" {
                let mut j = 4;
                while j + 8 <= body.len() {
                    let sid = &body[j..j + 4];
                    let sl = u32::from_le_bytes([body[j + 4], body[j + 5], body[j + 6], body[j + 7]]) as usize;
                    let s0 = j + 8;
                    if s0 + sl > body.len() {
                        break;
                    }
                    if let Some((k, _)) = RIFF_INFO.iter().find(|(_, c)| c.as_slice() == sid) {
                        let v = String::from_utf8_lossy(&body[s0..s0 + sl]).trim_end_matches('\0').to_string();
                        m.insert(k.to_string(), v);
                    }
                    j = s0 + sl + (sl & 1);
                }
            }
        } else if r.seek(SeekFrom::Current(padded as i64)).is_err() {
            break;
        }
    }
    m
}

/// Save audio in the format the path's extension names. Writes are atomic.
pub fn save_any(
    path: &Path,
    d: &AudioData,
    bits: u16,
    float: bool,
    bwf: bool,
) -> Result<(), String> {
    save_with_meta(path, d, bits, float, bwf, &Default::default())
}

/// `save_with_meta` at a bit rate (kbit/s) for MP3/AAC (REVIEW item 98: the Export dialog's
/// choice was ignored and every file was 256 kbit/s).
pub fn save_with_meta_kbps(
    path: &Path,
    d: &AudioData,
    bits: u16,
    float: bool,
    bwf: bool,
    meta: &std::collections::BTreeMap<String, String>,
    kbps: u32,
) -> Result<(), String> {
    save_encoded(path, d, bits, float, bwf, meta, kbps)
}

/// Like [`save_any`], writing the file's metadata too (WAV: bext, LIST/INFO and iXML; MP3/AAC:
/// title, artist, album, genre, comment, date).
pub fn save_with_meta(
    path: &Path,
    d: &AudioData,
    bits: u16,
    float: bool,
    bwf: bool,
    meta: &std::collections::BTreeMap<String, String>,
) -> Result<(), String> {
    save_encoded(path, d, bits, float, bwf, meta, 256)
}

fn save_encoded(
    path: &Path,
    d: &AudioData,
    bits: u16,
    float: bool,
    bwf: bool,
    meta: &std::collections::BTreeMap<String, String>,
    kbps: u32,
) -> Result<(), String> {
    if d.ch.iter().flat_map(|c| c.iter()).any(|v| !v.is_finite()) {
        return Err("the audio contains invalid samples (NaN); nothing was written".into());
    }
    let fmt = SaveFormat::from_path(path)
        .ok_or("unknown file type: use .wav, .aif, .flac, .mp3 or .m4a")?;
    match fmt {
        SaveFormat::Wav => {
            let mut bytes = wav_bytes(d, bits, float)?;
            if bwf {
                let desc = meta
                    .get("bext.Description")
                    .filter(|s| !s.is_empty())
                    .cloned()
                    .unwrap_or_else(|| {
                        path.file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default()
                    });
                bytes = add_bext(bytes, &desc, 0);
            }
            bytes = add_info(bytes, meta);
            bytes = add_ixml(bytes, meta);
            // markers as cue points with their names (and lengths for regions), when the
            // export asked for them (REVIEW item 114)
            if let Some(m) = meta.get(MARKERS_KEY) {
                bytes = add_cue(bytes, &markers_from_meta(m), d.rate);
            }
            if bytes.starts_with(b"RIFF") {
                riff_size(bytes.len())?;
            }
            write_atomic(path, &bytes)
        }
        SaveFormat::Aiff => write_atomic(path, &aiff_bytes(d, if float { 24 } else { bits })?),
        SaveFormat::Flac => write_atomic(path, &flac_bytes(d, if float { 24 } else { bits })?),
        SaveFormat::Mp3 => write_atomic(path, &mp3_bytes(d, kbps, meta)?),
        SaveFormat::Aac if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("aac")) => write_atomic(path, &adts_bytes(d, kbps)?),
        SaveFormat::Aac => write_atomic(path, &m4a_bytes(d, kbps, meta)?),
    }
}

/// The tags MP3 and AAC exports carry: (metadata key, ID3v2 frame, MP4 key).
const LOSSY_TAGS: [(&str, &str, &str); 7] = [
    ("Title", "TIT2", "\u{a9}nam"),
    ("Artist", "TPE1", "\u{a9}ART"),
    ("Album", "TALB", "\u{a9}alb"),
    ("Genre", "TCON", "\u{a9}gen"),
    ("Comment", "COMM", "\u{a9}cmt"),
    ("Date", "TYER", "\u{a9}day"),
    ("Track", "TRCK", "trkn"),
];

/// An ID3v2.3 tag of the metadata (UTF-16 text frames, a comment frame for Comment), or nothing
/// when there is none.
pub fn id3_tag(meta: &std::collections::BTreeMap<String, String>) -> Vec<u8> {
    let mut frames = Vec::new();
    // ID3v2.3's TYER holds a year only: a full date gives its year there and its day and month
    // in TDAT (DDMM); strict readers dropped a TYER of "2026-12-13" (ISSUES #657)
    let mut tags: Vec<(&str, String)> = Vec::new();
    for (key, id, _) in LOSSY_TAGS {
        let Some(v) = meta.get(key).map(|v| v.trim()).filter(|v| !v.is_empty()) else { continue };
        if id == "TYER" {
            let digits: Vec<&str> = v.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).collect();
            match digits.as_slice() {
                [y, m, d, ..] if y.len() == 4 && m.len() <= 2 && d.len() <= 2 => {
                    tags.push(("TYER", y.to_string()));
                    tags.push(("TDAT", format!("{d:0>2}{m:0>2}")));
                }
                [y, ..] if y.len() == 4 => tags.push(("TYER", y.to_string())),
                _ => {}
            }
            continue;
        }
        tags.push((id, v.to_string()));
    }
    for (id, v) in &tags {
        let (id, v) = (*id, v.as_str());
        // UTF-16 with a byte-order mark (encoding 1): any language survives
        let mut text: Vec<u8> = vec![0xFF, 0xFE];
        text.extend(v.encode_utf16().flat_map(u16::to_le_bytes));
        let mut body = vec![1u8];
        if id == "COMM" {
            // language, then an empty description
            body.extend_from_slice(b"und");
            body.extend_from_slice(&[0xFF, 0xFE, 0, 0]);
        }
        body.extend(text);
        frames.extend_from_slice(id.as_bytes());
        frames.extend_from_slice(&(body.len() as u32).to_be_bytes());
        frames.extend_from_slice(&[0, 0]);
        frames.extend(body);
    }
    if frames.is_empty() {
        return Vec::new();
    }
    // the tag size in four 7-bit bytes ("synchsafe")
    let n = frames.len() as u32;
    let size = [(n >> 21) as u8 & 0x7F, (n >> 14) as u8 & 0x7F, (n >> 7) as u8 & 0x7F, n as u8 & 0x7F];
    let mut out = b"ID3\x03\x00\x00".to_vec();
    out.extend_from_slice(&size);
    out.extend(frames);
    out
}

/// Of `rates`, the one nearest `rate` (by ratio: 96 kHz goes to 48, not to 88.2 when 88.2 is
/// missing and 48 is nearer in octaves).
fn nearest_rate(rate: u32, rates: &[u32]) -> u32 {
    let dist = |r: u32| (f64::from(r.max(1)) / f64::from(rate.max(1))).ln().abs();
    rates.iter().copied().min_by(|a, b| dist(*a).total_cmp(&dist(*b))).unwrap_or(rate)
}

/// Every channel of `d` for a lossy encoder whose format holds `holds` channels (said as
/// `holds_text`), at the one of `rates` nearest `d`'s rate (resampled when it isn't one of
/// them, as FFmpeg did). A channel count the format can't hold is refused before anything is
/// written: MP3 and AAC exports kept channels 1 and 2 of a 5.1 file and the file counted as
/// saved (ISSUES #646); a rate the encoder refused failed only after the whole render (#650).
fn lossy_buffer(d: &AudioData, what: &str, rates: &[u32], holds: fn(usize) -> bool, holds_text: &str) -> Result<craft_audio::AudioBuffer, String> {
    if d.frames() == 0 {
        return Err("There is no audio to export.".into());
    }
    if !holds(d.channels()) {
        return Err(format!("{what} holds {holds_text}; this audio has {} channels. Save it as WAV or FLAC, which keep every channel, or mix it down first (Edit > Convert Sample Type).", d.channels()));
    }
    let rate = nearest_rate(d.rate, rates);
    let channels = if rate == d.rate { d.ch.clone() } else { resample(d, rate).ch };
    Ok(craft_audio::AudioBuffer { sample_rate: rate, channels })
}

/// The rates craft-audio's MP3 encoder takes.
fn mp3_rates() -> Vec<u32> {
    craft_audio::mp3::SAMPLE_RATES.to_vec()
}

/// The rates AAC exports use (AAC's own table from 8 kHz up).
fn aac_rates() -> Vec<u32> {
    craft_audio::aac::SAMPLE_RATES.iter().copied().filter(|r| *r >= 8000).collect()
}

/// The channel counts AAC has a standard layout for: 1 to 6 (5.1), and 8 (7.1).
fn aac_holds(n: usize) -> bool {
    matches!(n, 1..=6 | 8)
}

/// An MP3 file of `d` at `kbps`, through craft-audio's MP3 encoder, with an ID3v2 tag of the
/// metadata.
fn mp3_bytes(d: &AudioData, kbps: u32, meta: &std::collections::BTreeMap<String, String>) -> Result<Vec<u8>, String> {
    use craft_audio::{EncodeFormat, EncodeOptions};
    let buf = lossy_buffer(d, "MP3", &mp3_rates(), |n| matches!(n, 1 | 2), "one or two channels")?;
    let frames = buf.channels.first().map_or(0, Vec::len) as u64;
    let opts = EncodeOptions::new(EncodeFormat::Mp3).with_bitrate(kbps.clamp(32, 320) * 1000);
    let body = craft_audio::encode(&buf, &opts).map_err(|e| format!("MP3 encoding failed: {e}"))?;
    let mut out = id3_tag(meta);
    // the encoder's delay and padding in an Info frame, so the file plays exactly its length (a
    // raw stream starts with 1057 frames of delay and ends padded to a whole frame)
    out.extend(mp3_info_frame(&body, frames).unwrap_or_default());
    out.extend(body);
    Ok(out)
}

/// The encoder's delay (frames before the audio) of craft-audio's MP3 encoder.
const MP3_PRIMING: u64 = 1057;

/// A Xing "Info" frame with a LAME extension for the MP3 stream `body` holding `frames` frames
/// of audio: the frame count, and the encoder delay and padding, which gapless players (and
/// craft-audio's own reader) use to play exactly the audio written. The frame is silent for
/// players that don't read it. `None` when the stream's first frame can't be read.
pub fn mp3_info_frame(body: &[u8], frames: u64) -> Option<Vec<u8>> {
    use craft_audio::mpa;
    // a free-format frame (no size in its header) has no room for the Info frame (ISSUES #664)
    let h = mpa::parse_header(body).ok().filter(|h| h.layer == 3 && h.frame_bytes >= 4 + 32 + 36)?;
    let per = h.samples() as u64;
    // count the frames of the stream
    let mut n = 0u32;
    let mut at = 0usize;
    while let Some(hh) = body.get(at..).and_then(|b| mpa::parse_header(b).ok()) {
        if hh.frame_bytes == 0 {
            break;
        }
        n += 1;
        at += hh.frame_bytes;
    }
    let decoded = u64::from(n) * per;
    let tail = decoded.saturating_sub(MP3_PRIMING + frames);
    // the decoder's own delay (529) is counted in both, as LAME writes them
    let (delay, padding) = ((MP3_PRIMING - 529).min(4095) as u32, (tail + 529).min(4095) as u32);
    let mut f = vec![0u8; h.frame_bytes];
    f[..4].copy_from_slice(&body[..4]);
    let side = match (h.version == mpa::Version::Mpeg1, h.channels()) {
        (true, 1) => 17,
        (true, _) => 32,
        (false, 1) => 9,
        (false, _) => 17,
    };
    let mut p = 4 + side;
    let put = |f: &mut Vec<u8>, p: &mut usize, b: &[u8]| {
        if let Some(dst) = f.get_mut(*p..*p + b.len()) {
            dst.copy_from_slice(b);
        }
        *p += b.len();
    };
    let at = p;
    // LAME's own layout when the frame holds it: frames, bytes, a 100-entry seek table and a
    // quality, so the LAME tag sits where players that read it at a fixed place look (0x9C for
    // MPEG-1 stereo), with its music and tag CRCs; a frame too small for it (the lowest bit
    // rates) keeps the frame count only (ISSUES #659)
    let full = at + 120 + 36 <= f.len();
    put(&mut f, &mut p, b"Info");
    if full {
        let bytes = u32::try_from(h.frame_bytes + body.len()).unwrap_or(u32::MAX);
        put(&mut f, &mut p, &0x0Fu32.to_be_bytes()); // frames, bytes, seek table, quality
        put(&mut f, &mut p, &n.to_be_bytes());
        put(&mut f, &mut p, &bytes.to_be_bytes());
        // constant bit rate: the seek table is a straight line
        let toc: Vec<u8> = (0..100u32).map(|i| (i * 256 / 100) as u8).collect();
        put(&mut f, &mut p, &toc);
        put(&mut f, &mut p, &0u32.to_be_bytes()); // quality: not given
    } else {
        put(&mut f, &mut p, &1u32.to_be_bytes()); // the frame count is given
        put(&mut f, &mut p, &n.to_be_bytes());
    }
    let lame = p;
    put(&mut f, &mut p, b"LAME3.100");
    // tag revision 0, constant bit rate (1); lowpass and replay gain not given
    put(&mut f, &mut p, &[0x01, 0]);
    p += 8;
    put(&mut f, &mut p, &[0, u8::try_from(h.bitrate_kbps).unwrap_or(255)]); // flags, bit rate
    put(&mut f, &mut p, &[(delay >> 4) as u8, (((delay & 15) << 4) | (padding >> 8)) as u8, padding as u8]);
    if full {
        p += 4; // misc, MP3 gain, preset and surround: not given
        let music = u32::try_from(h.frame_bytes + body.len()).unwrap_or(u32::MAX);
        put(&mut f, &mut p, &music.to_be_bytes());
        put(&mut f, &mut p, &crc16_arc(body).to_be_bytes());
        // the tag's own CRC, over the frame up to it
        let crc = crc16_arc(f.get(..p)?);
        put(&mut f, &mut p, &crc.to_be_bytes());
        debug_assert_eq!(p - lame, 36);
    }
    (p <= f.len()).then_some(f)
}

/// CRC-16 as LAME's Info tag uses it (the ARC variant: polynomial 0x8005, reflected, starting
/// at 0).
pub fn crc16_arc(data: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &b in data {
        crc ^= u16::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xA001 } else { crc >> 1 };
        }
    }
    crc
}

/// An M4A file of `d` at `kbps`: AAC packets from craft-audio's encoder in craft-media's MP4
/// muxer, with the encoder's delay in an edit list (so the file starts on the first sample)
/// and the metadata as iTunes tags (`moov/udta/meta/ilst`, where iTunes, TagLib and FFmpeg look;
/// craft-media writes QuickTime text atoms only, and had no place for the Track number: ISSUES
/// #649).
fn m4a_bytes(d: &AudioData, kbps: u32, meta: &std::collections::BTreeMap<String, String>) -> Result<Vec<u8>, String> {
    let a = aac_encode(d, kbps)?;
    let tags: Vec<(&str, &str)> = LOSSY_TAGS
        .iter()
        .filter_map(|(key, _, mp4)| meta.get(*key).map(|v| v.trim()).filter(|v| !v.is_empty()).map(|v| (*mp4, v)))
        .collect();
    let plain = m4a_mux(&a, &[])?;
    if tags.is_empty() {
        return Ok(plain);
    }
    match with_ilst(plain, &ilst_items(&tags)) {
        Some(f) => Ok(f),
        // the tags would push a chunk offset past 4 GB: craft-media's text atoms instead
        None => m4a_mux(&a, &tags),
    }
}

/// The AAC packets `a` in craft-media's MP4 muxer (index in front), with `text_tags` as its
/// QuickTime text atoms.
fn m4a_mux(a: &AacEncoded, text_tags: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    use craft_media::isobmff;
    let (enc, packets, chans, rate, frames) = (&a.enc, &a.packets, a.chans, a.rate, a.frames);
    let mut wopts = isobmff::WriterOptions::new(isobmff::Brand::Mp4);
    wopts.compatible_brands.push(*b"M4A ");
    // the movie counts in samples, so the edit list holds the exact length (in milliseconds
    // a file read back up to half a millisecond off; ISSUES #656)
    wopts.movie_timescale = rate;
    for (mp4, v) in text_tags.iter().filter(|(k, _)| k.starts_with('\u{a9}')) {
        // craft-media writes a text atom's length in 16 bits: a longer value (a comment up to
        // 1 MiB) got a wrapped length and a broken file; it is cut at 65,535 bytes (ISSUES #658)
        let mut end = v.len().min(u16::MAX as usize);
        while !v.is_char_boundary(end) {
            end -= 1;
        }
        wopts.metadata.push((mp4.to_string(), v[..end].to_string()));
    }
    let mut w = isobmff::Mp4Writer::new(std::io::Cursor::new(Vec::new()), wopts).map_err(|e| e.to_string())?;
    let mut cfg = isobmff::TrackConfig::new(isobmff::SampleEntry::aac(enc.extradata(), u32::from(chans), rate), rate);
    cfg.edits = vec![isobmff::Edit { segment_duration: frames as u64, media_time: i64::from(enc.priming()), media_rate: 0x0001_0000 }];
    cfg.roll_distance = Some(-1);
    let track = w.add_track(cfg).map_err(|e| e.to_string())?;
    for p in packets {
        w.write_sample(track, isobmff::WriteSample { data: &p.data, duration: p.duration, composition_offset: 0, is_sync: true }).map_err(|e| e.to_string())?;
    }
    Ok(w.finish_faststart().map_err(|e| e.to_string())?.into_inner())
}

/// An MP4 box: its size field, type and payload.
fn mp4_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(8 + payload.len());
    b.extend_from_slice(&u32::try_from(8 + payload.len()).unwrap_or(u32::MAX).to_be_bytes());
    b.extend_from_slice(kind);
    b.extend_from_slice(payload);
    b
}

/// The `ilst` items of `tags` (MP4 key, value): each a box named by its key holding a `data`
/// box (UTF-8 text; the Track number as iTunes' binary `trkn`: track and total, 16 bits each).
/// A Track that is no number is left out.
fn ilst_items(tags: &[(&str, &str)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (key, v) in tags {
        // the keys are Latin-1: "\u{a9}nam" is the bytes A9 6E 61 6D
        let k: Vec<u8> = key.chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?')).collect();
        let Ok(kind) = <[u8; 4]>::try_from(k.as_slice()) else { continue };
        let (class, value) = if &kind == b"trkn" {
            let mut nums = v.split('/').map(|n| n.trim().parse::<u16>().ok());
            let (Some(Some(n)), total) = (nums.next(), nums.next().flatten().unwrap_or(0)) else { continue };
            let mut b = vec![0, 0];
            b.extend_from_slice(&n.to_be_bytes());
            b.extend_from_slice(&total.to_be_bytes());
            b.extend_from_slice(&[0, 0]);
            (0u32, b)
        } else {
            (1u32, v.as_bytes().to_vec())
        };
        let mut data = Vec::with_capacity(8 + value.len());
        data.extend_from_slice(&class.to_be_bytes());
        data.extend_from_slice(&0u32.to_be_bytes());
        data.extend_from_slice(&value);
        out.extend(mp4_box(&kind, &mp4_box(b"data", &data)));
    }
    out
}

/// A box found in an MP4: (start, header length, end, type).
type Mp4Box = (usize, usize, usize, [u8; 4]);

/// The boxes in `b[from..to]`. None when a size doesn't fit.
fn mp4_children(b: &[u8], from: usize, to: usize) -> Option<Vec<Mp4Box>> {
    let mut out = Vec::new();
    let mut at = from;
    while at + 8 <= to {
        let size = u32::from_be_bytes(b[at..at + 4].try_into().ok()?) as u64;
        let kind: [u8; 4] = b[at + 4..at + 8].try_into().ok()?;
        let (size, head) = match size {
            0 => ((to - at) as u64, 8),
            1 => (u64::from_be_bytes(b.get(at + 8..at + 16)?.try_into().ok()?), 16),
            n => (n, 8),
        };
        let end = at.checked_add(usize::try_from(size).ok()?)?;
        if size < head as u64 || end > to {
            return None;
        }
        out.push((at, head, end, kind));
        at = end;
    }
    Some(out)
}

/// Add `delta` to every chunk offset (`stco`, `co64`) under the box `b[from..to]`'s children
/// (moov, its tracks and their tables). False when one would pass what its table holds.
fn shift_chunk_offsets(b: &mut [u8], from: usize, to: usize, delta: u64) -> bool {
    let Some(kids) = mp4_children(b, from, to) else { return false };
    for (at, head, end, kind) in kids {
        let body = at + head;
        match &kind {
            b"trak" | b"mdia" | b"minf" | b"stbl" => {
                if !shift_chunk_offsets(b, body, end, delta) {
                    return false;
                }
            }
            b"stco" | b"co64" => {
                let wide = &kind == b"co64";
                let Some(n) = b.get(body + 4..body + 8).and_then(|x| x.try_into().ok()).map(u32::from_be_bytes) else { return false };
                let w = if wide { 8 } else { 4 };
                if body + 8 + n as usize * w > end {
                    return false;
                }
                for i in 0..n as usize {
                    let p = body + 8 + i * w;
                    if wide {
                        let v = u64::from_be_bytes(b[p..p + 8].try_into().unwrap_or_default());
                        let Some(v) = v.checked_add(delta) else { return false };
                        b[p..p + 8].copy_from_slice(&v.to_be_bytes());
                    } else {
                        let v = u32::from_be_bytes(b[p..p + 4].try_into().unwrap_or_default());
                        let Some(v) = u32::try_from(u64::from(v) + delta).ok() else { return false };
                        b[p..p + 4].copy_from_slice(&v.to_be_bytes());
                    }
                }
            }
            _ => {}
        }
    }
    true
}

/// `file` (an MP4 with one `moov`) with `items` as its iTunes tags: `moov/udta/meta` (an `mdir`
/// handler) holding `ilst`. The media after `moov` moves by the bytes added, so the chunk
/// offsets move with it. None when the file can't be read as boxes or an offset would pass
/// what its table holds.
fn with_ilst(mut file: Vec<u8>, items: &[u8]) -> Option<Vec<u8>> {
    let top = mp4_children(&file, 0, file.len())?;
    let &(moov_at, moov_head, moov_end, _) = top.iter().find(|x| &x.3 == b"moov")?;
    let media_after = top.iter().any(|x| &x.3 == b"mdat" && x.0 > moov_at);
    let mut hdlr = vec![0u8; 8];
    hdlr.extend_from_slice(b"mdirappl");
    hdlr.extend_from_slice(&[0u8; 9]);
    let mut meta = 0u32.to_be_bytes().to_vec();
    meta.extend(mp4_box(b"hdlr", &hdlr));
    meta.extend(mp4_box(b"ilst", items));
    let meta = mp4_box(b"meta", &meta);
    let udta = mp4_children(&file, moov_at + moov_head, moov_end)?.into_iter().find(|x| &x.3 == b"udta");
    let (insert_at, added, grow): (usize, Vec<u8>, Vec<(usize, usize)>) = match udta {
        // into the udta there is (its size and moov's grow)
        Some((at, 8, end, _)) => (end, meta, vec![(at, 8), (moov_at, moov_head)]),
        Some(_) => return None,
        None => (moov_end, mp4_box(b"udta", &meta), vec![(moov_at, moov_head)]),
    };
    let delta = added.len() as u64;
    if media_after && !shift_chunk_offsets(&mut file, moov_at + moov_head, moov_end, delta) {
        return None;
    }
    for (at, head) in grow {
        if head == 16 {
            let v = u64::from_be_bytes(file[at + 8..at + 16].try_into().ok()?).checked_add(delta)?;
            file[at + 8..at + 16].copy_from_slice(&v.to_be_bytes());
        } else {
            // a size of 0 ("to the end of the file") is not grown here
            let v = u32::from_be_bytes(file[at..at + 4].try_into().ok()?);
            let v = u32::try_from(u64::from(v) + delta).ok().filter(|_| v != 0)?;
            file[at..at + 4].copy_from_slice(&v.to_be_bytes());
        }
    }
    file.splice(insert_at..insert_at, added);
    Some(file)
}

/// `d` through craft-audio's AAC encoder: the encoder (for its set-up bytes and delay), the
/// packets, and the channels, rate and frames encoded.
struct AacEncoded {
    enc: craft_audio::PacketEncoder,
    packets: Vec<craft_audio::EncodedPacket>,
    chans: u16,
    rate: u32,
    frames: usize,
}

fn aac_encode(d: &AudioData, kbps: u32) -> Result<AacEncoded, String> {
    let buf = lossy_buffer(d, "AAC", &aac_rates(), aac_holds, "1 to 6 or 8 channels")?;
    let chans = u16::try_from(buf.channels.len()).map_err(|_| "too many channels")?;
    let frames = buf.channels.first().map_or(0, Vec::len);
    let opts = craft_audio::EncodeOptions::new(craft_audio::EncodeFormat::Aac).with_bitrate(kbps.clamp(32, 512) * 1000);
    let mut enc = craft_audio::PacketEncoder::new(craft_audio::CodecId::Aac, &opts, buf.sample_rate, chans).map_err(|e| format!("AAC encoding failed: {e}"))?;
    let mut packets = enc.encode(&buf.channels, frames).map_err(|e| format!("AAC encoding failed: {e}"))?;
    packets.extend(enc.finish().map_err(|e| format!("AAC encoding failed: {e}"))?);
    Ok(AacEncoded { enc, packets, chans, rate: buf.sample_rate, frames })
}

/// A raw AAC (ADTS) file of `d`, for a `.aac` path: each packet behind its 7-byte ADTS header.
/// An MP4 under the `.aac` name was refused by players that go by the name (ISSUES #652). ADTS
/// holds no tags and no encoder delay, so the file starts with the encoder's delay of silence,
/// as FFmpeg's did.
fn adts_bytes(d: &AudioData, kbps: u32) -> Result<Vec<u8>, String> {
    let a = aac_encode(d, kbps)?;
    let index = craft_audio::aac::sample_rate_index(a.rate).ok_or_else(|| format!("AAC has no table entry for {} Hz", a.rate))?;
    // the object type from the encoder's AudioSpecificConfig (2 = AAC LC), as profile = type - 1
    let object = a.enc.extradata().first().map_or(2, |b| b >> 3);
    let profile = object.saturating_sub(1).min(3);
    let config: u8 = if a.chans == 8 { 7 } else { a.chans as u8 };
    let mut out = Vec::with_capacity(a.packets.iter().map(|p| p.data.len() + 7).sum());
    for p in &a.packets {
        let len = p.data.len() + 7;
        if len >= 1 << 13 {
            return Err("an AAC packet is too large for an ADTS frame".into());
        }
        out.extend_from_slice(&[
            0xFF,
            0xF1, // MPEG-4, layer 0, no CRC
            (profile << 6) | (index << 2) | (config >> 2),
            ((config & 3) << 6) | ((len >> 11) as u8 & 3),
            (len >> 3) as u8,
            (((len & 7) as u8) << 5) | 0x1F, // buffer fullness 0x7FF: variable
            0xFC,                            // ...and one raw data block
        ]);
        out.extend_from_slice(&p.data);
    }
    Ok(out)
}

#[cfg(test)]
mod codec_tests {
    //! What the WAV, AIFF and FLAC writers store, and what the readers give back: every sample
    //! the writer quantized (with or without dither) must come back exactly.
    use super::*;

    /// REVIEW item 17: an RF64 file keeps its 0xFFFFFFFF size marker (no iXML is added); a
    /// plain RIFF file gets its iXML chunk and a RIFF size that counts it.
    #[test]
    fn ixml_leaves_an_rf64_file_alone() {
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("ixml.Project".to_string(), "Film".to_string());
        let mut rf64 = b"RF64".to_vec();
        rf64.extend_from_slice(&u32::MAX.to_le_bytes());
        rf64.extend_from_slice(b"WAVE");
        rf64.extend_from_slice(&[0u8; 28]);
        assert_eq!(add_ixml(rf64.clone(), &meta), rf64, "RF64 untouched");
        let mut riff = b"RIFF".to_vec();
        riff.extend_from_slice(&4u32.to_le_bytes());
        riff.extend_from_slice(b"WAVE");
        let out = add_ixml(riff, &meta);
        assert_eq!(&out[12..16], b"iXML");
        assert_eq!(u32::from_le_bytes([out[4], out[5], out[6], out[7]]) as usize, out.len() - 8);
    }

    /// A test signal with the hard cases: full scale both ways, just under it, over it (clipped
    /// in integer files, kept in float ones), tiny values and a sweep.
    fn signal(chs: usize, frames: usize) -> AudioData {
        let fixed = [0.0f32, 1.0, -1.0, 0.999_999, -0.999_999, 1.5, -1.5, 1e-6, -1e-6, 0.5, -0.5];
        let ch = (0..chs)
            .map(|c| {
                (0..frames)
                    .map(|i| match fixed.get(i) {
                        Some(v) => *v * if c % 2 == 1 { -1.0 } else { 1.0 },
                        None => (i as f32 * 0.013 * (c + 1) as f32).sin() * 0.9,
                    })
                    .collect()
            })
            .collect();
        AudioData { rate: 44_100, ch }
    }

    /// The samples a writer of `bits` stores for `d`, in file (interleaved) order, read back as
    /// the readers scale them.
    fn expected(d: &AudioData, bits: u16, lsb: f32) -> Vec<Vec<f32>> {
        let maxv = ((1i64 << (bits - 1)) - 1) as f32;
        let scale = 1.0 / (1i64 << (bits - 1)) as f32;
        let mut dz = Dither::new(lsb);
        let mut out = vec![Vec::with_capacity(d.frames()); d.channels()];
        for i in 0..d.frames() {
            for (c, ch) in d.ch.iter().enumerate() {
                out[c].push(quantize(ch[i], maxv, &mut dz) as f32 * scale);
            }
        }
        out
    }

    fn with_dither<T>(lsb: f32, f: impl FnOnce() -> T) -> T {
        let p = crate::prefs::Prefs {
            dither_on: lsb > 0.0,
            dither_depth: lsb,
            interpret_float_clip: false,
            ..Default::default()
        };
        crate::prefs::set_live(&p);
        let r = f();
        crate::prefs::set_live(&crate::prefs::Prefs::default());
        r
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("audiocraft-codec-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d.join(name)
    }

    /// CraftLibs task 6: AIFF is written by craft-audio; an 8-bit mono file of an odd length gets
    /// the pad byte AIFF's chunks need (AudioCraft's own writer left it out), and its FORM size
    /// counts it, so the file reads back whole.
    #[test]
    fn an_odd_length_aiff_is_padded_and_reads_back() {
        let d = signal(1, 601);
        let bytes = with_dither(0.0, || aiff_bytes(&d, 8)).unwrap();
        assert_eq!(bytes.len() % 2, 0, "padded to an even length");
        let form = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        assert_eq!(form + 8, bytes.len(), "FORM counts the pad byte");
        let p = tmp("odd.aif");
        std::fs::write(&p, &bytes).unwrap();
        let back = load(&p).unwrap();
        assert_eq!(back.data.frames(), 601);
        assert_eq!(back.data.ch[0], expected(&d, 8, 0.0)[0]);
        let _ = std::fs::remove_file(&p);
    }

    fn tone(rate: u32, chs: usize, secs: f32) -> AudioData {
        let n = (rate as f32 * secs) as usize;
        let ch = (0..chs).map(|c| (0..n).map(|i| (i as f32 * 0.03 * (c + 1) as f32).sin() * 0.4).collect()).collect();
        AudioData { rate, ch }
    }

    /// ISSUES #654: ragged channels (one shorter than the first) save as silence there, as WAV
    /// float, WAV integer and FLAC, never a panic.
    #[test]
    fn issue654_ragged_channels_save_without_a_panic() {
        let d = AudioData { rate: 48000, ch: vec![vec![0.25; 10], vec![0.25; 5]] };
        assert!(wav_bytes(&d, 32, true).is_ok());
        assert!(wav_bytes(&d, 16, false).is_ok());
        assert!(flac_bytes(&d, 16).is_ok());
    }

    /// ISSUES #657: a date goes into ID3v2.3 as its year (TYER) and its day and month (TDAT).
    #[test]
    fn issue657_the_mp3_year_tag_holds_a_year() {
        let utf16 = |s: &str| -> Vec<u8> { s.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        let frame = |tag: &[u8], id: &[u8; 4]| -> Option<Vec<u8>> {
            let at = tag.windows(4).position(|w| w == id)?;
            let len = u32::from_be_bytes([tag[at + 4], tag[at + 5], tag[at + 6], tag[at + 7]]) as usize;
            Some(tag[at + 10 + 3..at + 10 + len].to_vec()) // encoding byte and BOM skipped
        };
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("Date".to_string(), "2026-12-13".to_string());
        let tag = id3_tag(&meta);
        assert_eq!(frame(&tag, b"TYER"), Some(utf16("2026")));
        assert_eq!(frame(&tag, b"TDAT"), Some(utf16("1312")));
        meta.insert("Date".to_string(), "1999".to_string());
        let tag = id3_tag(&meta);
        assert_eq!(frame(&tag, b"TYER"), Some(utf16("1999")));
        assert_eq!(frame(&tag, b"TDAT"), None);
    }

    /// The boxes along `path` in an MP4's bytes: the payload of the last one (a `meta` box's
    /// version and flags skipped), or None.
    fn mp4_path<'a>(b: &'a [u8], path: &[&[u8]]) -> Option<&'a [u8]> {
        let (mut from, mut to) = (0, b.len());
        for (i, want) in path.iter().enumerate() {
            let (at, head, end, _) = mp4_children(b, from, to)?.into_iter().find(|x| x.3.as_slice() == *want)?;
            (from, to) = (at + head + if *want == b"meta" { 4 } else { 0 }, end);
            if i + 1 == path.len() {
                return b.get(from..to);
            }
        }
        None
    }

    /// ISSUES #658: a long tag value keeps the file whole. In the iTunes item (ISSUES #649) the
    /// value is kept whole: the item's size is its `data` box's, and that one's its text's.
    #[test]
    fn issue658_a_long_m4a_tag_keeps_the_file_whole() {
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("Title".to_string(), "Song".to_string());
        meta.insert("Comment".to_string(), "x".repeat(70_000));
        let d = AudioData { rate: 48000, ch: vec![vec![0.1; 4800]; 2] };
        let p = tmp("long-tag.m4a");
        save_with_meta(&p, &d, 16, false, false, &meta).expect("saved");
        let src = craft_media::FileReader::open(&p).expect("opens");
        assert!(craft_media::isobmff::open(&src).is_ok(), "the MP4 structure is whole");
        // the comment item's sizes agree with each other and with its text: a wrapped length
        // broke that
        let bytes = std::fs::read(&p).unwrap();
        let ilst = mp4_path(&bytes, &[b"moov", b"udta", b"meta", b"ilst"]).expect("an ilst");
        let (at, _, end, _) = mp4_children(ilst, 0, ilst.len()).unwrap().into_iter().find(|x| &x.3 == b"\xa9cmt").expect("a comment item");
        let data = &ilst[at + 8..end];
        let size = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
        assert_eq!(end - at, 8 + size, "the comment's item size is its data box's");
        assert_eq!(size, 16 + 70_000, "the comment's length is its size, kept whole");
        assert!(load(&p).is_ok_and(|l| l.data.frames() > 0), "and it plays");
        let _ = std::fs::remove_file(&p);
    }

    /// ISSUES #649: an M4A export carries its tags as iTunes items (`moov/udta/meta/ilst`, an
    /// `mdir` handler), the Track number as a binary `trkn`; the audio still reads back right
    /// (the media moved behind the larger index, and its chunk offsets with it).
    #[test]
    fn issue649_m4a_tags_are_itunes_items_with_the_track() {
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("Title".to_string(), "Z\u{f6}rg\u{151} tone".to_string());
        meta.insert("Artist".to_string(), "AudioCraft".to_string());
        meta.insert("Track".to_string(), "3/12".to_string());
        let d = crate::dsp::gen_tone(44100, 2, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
        let p = tmp("itunes-tags.m4a");
        save_with_meta(&p, &d, 16, false, false, &meta).expect("saved");
        let bytes = std::fs::read(&p).unwrap();
        let hdlr = mp4_path(&bytes, &[b"moov", b"udta", b"meta", b"hdlr"]).expect("a meta handler");
        assert_eq!(&hdlr[8..12], b"mdir", "an iTunes (mdir) handler");
        let item = |key: &[u8]| mp4_path(&bytes, &[b"moov", b"udta", b"meta", b"ilst", key, b"data"]).map(|d| d[8..].to_vec());
        assert_eq!(item(b"\xa9nam"), Some("Z\u{f6}rg\u{151} tone".as_bytes().to_vec()), "the title");
        assert_eq!(item(b"\xa9ART"), Some(b"AudioCraft".to_vec()), "the artist");
        assert_eq!(item(b"trkn"), Some(vec![0, 0, 0, 3, 0, 12, 0, 0]), "track 3 of 12");
        assert!(mp4_path(&bytes, &[b"moov", b"udta", b"\xa9nam"]).is_none(), "no QuickTime text atom besides");
        // the audio reads back: the same length and pitch
        let src = craft_media::FileReader::open(&p).expect("opens");
        assert!(craft_media::isobmff::open(&src).is_ok(), "the MP4 structure is whole");
        let back = load(&p).expect("reads back");
        let secs = back.data.frames() as f64 / back.data.rate as f64;
        assert!((secs - 1.0).abs() < 0.03, "{secs} s");
        let ch = &back.data.ch[0];
        let (s, e) = (ch.len() / 10, ch.len() * 9 / 10);
        let f = ch[s..e].windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f64 / ((e - s) as f64 / back.data.rate as f64);
        assert!((f - 440.0).abs() < 6.0, "{f} Hz");
        let _ = std::fs::remove_file(&p);
    }

    /// ISSUES #659: an exported MP3's Info frame is in LAME's own layout: the LAME tag at 0x9C
    /// (MPEG-1 stereo), its tag CRC over the frame's first 190 bytes and its music CRC over the
    /// audio frames both check, and the file still plays exactly its length.
    #[test]
    fn issue659_the_mp3_info_frame_has_lames_layout_and_crcs() {
        assert_eq!(crc16_arc(b"123456789"), 0xBB3D, "(CRC-16/ARC's check value)");
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("Title".to_string(), "Loop".to_string());
        let d = crate::dsp::gen_tone(44100, 2, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
        let p = tmp("lame-layout.mp3");
        save_with_meta(&p, &d, 16, false, false, &meta).expect("saved");
        let bytes = std::fs::read(&p).unwrap();
        // past the ID3v2 tag (its size in 7-bit bytes)
        assert_eq!(&bytes[..3], b"ID3", "(a tag first)");
        let tag = 10 + bytes[6..10].iter().fold(0usize, |a, b| (a << 7) | usize::from(*b & 0x7F));
        let h = craft_audio::mpa::parse_header(&bytes[tag..]).expect("a frame");
        let frame = &bytes[tag..tag + h.frame_bytes];
        assert_eq!(&frame[36..40], b"Info", "(the Info frame)");
        assert_eq!(&frame[0x9C..0x9C + 4], b"LAME", "the LAME tag at 0x9C");
        let crc = |at: usize| u16::from_be_bytes([frame[at], frame[at + 1]]);
        assert_eq!(crc(190), crc16_arc(&frame[..190]), "the tag CRC checks");
        assert_eq!(crc(188), crc16_arc(&bytes[tag + h.frame_bytes..]), "the music CRC checks");
        let back = load(&p).expect("reads back");
        assert_eq!(back.data.frames(), d.frames(), "and it plays exactly its length");
        let _ = std::fs::remove_file(&p);
    }

    /// ISSUES #664: a free-format first frame gets no Info frame (it panicked).
    #[test]
    fn issue664_a_free_format_frame_gets_no_info_frame() {
        assert_eq!(mp3_info_frame(&[0xFF, 0xFB, 0x00, 0x00], 0), None);
    }

    /// ISSUES #648: an AIFF is built in one buffer asked for once (its capacity is its length),
    /// and holds exactly what the WAV writer stores, big-endian (the codec test above checks
    /// every sample reads back).
    #[test]
    fn issue648_an_aiff_is_built_in_one_buffer() {
        for bits in [8u16, 16, 24] {
            let d = signal(2, 1001);
            let bytes = with_dither(0.0, || aiff_bytes(&d, bits)).unwrap();
            assert_eq!(bytes.capacity(), bytes.len(), "{bits}-bit: reserved once");
            let pcm = with_dither(0.0, || pcm_le(&d, bits));
            let old = craft_audio::pcm_aiff_file(&pcm, 2, d.rate, bits);
            assert_eq!(bytes, old, "{bits}-bit: the same file as through craft's writer");
        }
    }

    /// ISSUES #646: a 5.1 file saved as M4A keeps its six channels; as MP3, which holds two, it
    /// is refused and nothing is written (the save no longer counts as done).
    #[test]
    fn issue646_lossy_saves_keep_every_channel_or_refuse() {
        let meta = std::collections::BTreeMap::new();
        let d = tone(48000, 6, 0.5);
        let m4a = tmp("six.m4a");
        save_with_meta(&m4a, &d, 16, false, false, &meta).expect("AAC takes six channels");
        assert_eq!(load(&m4a).unwrap().data.channels(), 6, "every channel kept");
        let mp3 = tmp("six.mp3");
        let _ = std::fs::remove_file(&mp3);
        let e = save_with_meta(&mp3, &d, 16, false, false, &meta).expect_err("MP3 holds two channels");
        assert!(e.contains("6 channels"), "{e}");
        assert!(!mp3.exists(), "nothing written");
        let seven = tone(48000, 7, 0.2);
        assert!(save_with_meta(&tmp("seven.m4a"), &seven, 16, false, false, &meta).is_err(), "AAC has no 7-channel layout");
        let _ = std::fs::remove_file(&m4a);
    }

    /// ISSUES #650: MP3 and AAC exports at rates their encoders don't take are resampled to the
    /// nearest rate they do take, keeping the length.
    #[test]
    fn issue650_lossy_saves_at_any_rate() {
        let meta = std::collections::BTreeMap::new();
        for (rate, ext, want) in [(8000u32, "mp3", 16000u32), (96000, "mp3", 48000), (192000, "m4a", 96000), (11025, "m4a", 11025)] {
            let d = tone(rate, 2, 0.5);
            let p = tmp(&format!("r{rate}.{ext}"));
            save_with_meta(&p, &d, 16, false, false, &meta).unwrap_or_else(|e| panic!("{rate} Hz as {ext}: {e}"));
            let back = load(&p).unwrap().data;
            assert_eq!(back.rate, want, "{rate} Hz as {ext}");
            assert!((back.duration() - 0.5).abs() < 0.03, "{rate} Hz as {ext}: {} s", back.duration());
            let _ = std::fs::remove_file(&p);
        }
        assert_eq!(nearest_rate(88200, &aac_rates()), 88200);
        assert_eq!(nearest_rate(50000, &mp3_rates()), 48000);
    }

    /// ISSUES #652: a .aac path gets a raw ADTS stream (sync word 0xFFF), which reads back.
    #[test]
    fn issue652_a_dot_aac_file_is_adts() {
        let meta = std::collections::BTreeMap::new();
        let d = tone(44100, 2, 0.5);
        let p = tmp("raw.aac");
        save_with_meta(&p, &d, 16, false, false, &meta).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        assert!(bytes[0] == 0xFF && bytes[1] & 0xF0 == 0xF0, "ADTS sync word");
        let back = load(&p).unwrap().data;
        assert_eq!((back.rate, back.channels()), (44100, 2));
        assert!(back.duration() >= 0.49, "{} s", back.duration());
        let m4a = tmp("not-raw.m4a");
        save_with_meta(&m4a, &d, 16, false, false, &meta).unwrap();
        assert_eq!(&std::fs::read(&m4a).unwrap()[4..8], b"ftyp", "an .m4a stays MP4");
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(&m4a);
    }

    /// ISSUES #727: 5.1 and 7.1 mixed down to stereo keep the centre and the surrounds (at -3 dB,
    /// LFE left out) instead of only channels 1 and 2, and never pass full scale.
    #[test]
    fn issue727_surround_to_stereo_mixes_every_speaker_down() {
        for chs in [6usize, 8] {
            let mut d = AudioData::new(48000, chs, 4);
            d.ch[2] = vec![1.0; 4]; // centre only
            let st = remap_channels(&d, 2);
            assert!(st.ch[0][0] > 0.1 && (st.ch[0][0] - st.ch[1][0]).abs() < 1e-6, "{chs}: centre in both sides");
            let mut lfe = AudioData::new(48000, chs, 4);
            lfe.ch[3] = vec![1.0; 4];
            assert_eq!(remap_channels(&lfe, 2).ch[0][0], 0.0, "{chs}: LFE left out");
            let mut sur = AudioData::new(48000, chs, 4);
            sur.ch[chs - 2] = vec![1.0; 4]; // the last left surround
            let s2 = remap_channels(&sur, 2);
            assert!(s2.ch[0][0] > 0.1 && s2.ch[1][0] == 0.0, "{chs}: a left surround goes left");
            let full = AudioData { rate: 48000, ch: vec![vec![1.0; 4]; chs] };
            let f2 = remap_channels(&full, 2);
            assert!(f2.ch[0][0] <= 1.0 + 1e-6, "{chs}: never past full scale ({})", f2.ch[0][0]);
        }
    }

    #[test]
    fn integer_files_keep_every_quantized_sample() {
        let cases: &[(&str, &[u16])] = &[("wav", &[8, 16, 24, 32]), ("aif", &[8, 16, 24]), ("flac", &[16, 24])];
        for lsb in [0.0f32, 1.0] {
            for (ext, depths) in cases {
                for &bits in *depths {
                    for chs in [1usize, 2, 3] {
                        let d = signal(chs, 600);
                        let p = tmp(&format!("q{bits}-{chs}-{lsb}.{ext}"));
                        let back = with_dither(lsb, || {
                            save_any(&p, &d, bits, false, false).expect("save");
                            (load(&p).expect("load"), expected(&d, bits, crate::prefs::dither_lsb()))
                        });
                        let (f, want) = back;
                        let what = format!("{ext} {bits}-bit {chs} ch dither {lsb}");
                        assert_eq!(f.data.rate, 44_100, "{what}");
                        // exactly the audio: no padding after it (the FLAC writer used before
                        // craft-audio filled its last 4096-frame block with silence)
                        assert_eq!(f.data.ch, want, "{what}: every sample as quantized");
                        // every one keeps the depth it was stored at (ISSUES #590)
                        assert_eq!((f.bits, f.float), (bits, false), "{what}");
                        let _ = std::fs::remove_file(&p);
                    }
                }
            }
        }
    }

    #[test]
    fn float_wav_keeps_every_sample_even_over_full_scale() {
        for chs in [1usize, 2, 3] {
            let d = signal(chs, 600);
            let p = tmp(&format!("f32-{chs}.wav"));
            let f = with_dither(0.0, || {
                save_any(&p, &d, 32, true, false).expect("save");
                load(&p).expect("load")
            });
            assert_eq!(f.data.ch, d.ch, "{chs} ch: float samples bit for bit, 1.5 kept");
            assert_eq!((f.bits, f.float), (32, true));
            // Preferences > Data: clip float files above 0 dBFS on open
            let p2 = crate::prefs::Prefs {
                interpret_float_clip: true,
                ..Default::default()
            };
            crate::prefs::set_live(&p2);
            let clipped = load(&p).expect("load");
            crate::prefs::set_live(&crate::prefs::Prefs::default());
            assert!(clipped.data.ch.iter().flatten().all(|v| v.abs() <= 1.0));
            assert_eq!(clipped.data.ch[0][5], 1.0, "1.5 clipped to full scale");
            let _ = std::fs::remove_file(&p);
        }
    }

    #[test]
    fn a_wav_with_metadata_still_reads_back_exactly() {
        let d = signal(2, 400);
        let p = tmp("meta.wav");
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("bext.Description".to_string(), "take one".to_string());
        meta.insert("Title".to_string(), "Title".to_string());
        let f = with_dither(0.0, || {
            save_with_meta(&p, &d, 24, false, true, &meta).expect("save");
            load(&p).expect("load")
        });
        assert!(has_bext(&p));
        assert_eq!(f.data.ch, expected(&d, 24, 0.0));
        let _ = std::fs::remove_file(&p);
    }
}
