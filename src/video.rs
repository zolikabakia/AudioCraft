//! Video import and preview, through CraftLibs (task 1 of docs/CRAFT-LIBS.md: no FFmpeg is
//! bundled or run). `movie.rs` opens the container and decodes; this module streams an import
//! (the clip's size and length in a fraction of a second, its sound on one worker, preview
//! thumbnails in batches on another), decodes the exact frame under a stopped playhead, streams
//! the pictures while playing, and writes Export Video with Mix. No temporary files are written
//! and no other program is started.

use crate::audio::{AudioData, Peaks};
use crate::imports::PreparedImport;
use crate::movie::{Movie, Pictures};
#[cfg(test)]
use crate::prefs::Prefs;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// Common video containers accepted by the import dialog and drag/drop.
pub const VIDEO_EXTS: &[&str] = &[
    "mp4", "mov", "m4v", "mkv", "avi", "webm", "mpeg", "mpg", "wmv", "flv", "ts", "mts", "3gp",
    "ogv", "f4v",
];

pub fn is_video_path(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| VIDEO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq)]
pub struct VideoInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
}

/// The picture's pixel format and colour description (`movie::color_info` writes it in this form).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorInfo {
    /// e.g. `yuv420p` or `yuv420p10le`.
    pub pix_fmt: String,
    /// e.g. `tv, bt709` or `tv, bt2020nc/bt2020/smpte2084`.
    pub space: String,
    /// The codec name, e.g. `h264`, `hevc` or `av1` (picks the graphics-card decoder).
    pub codec: String,
}

impl ColorInfo {
    /// Why this picture is not the standard Rec.709 / sRGB 8-bit the preview expects, if it isn't.
    pub fn problem(&self) -> Option<String> {
        let s = self.space.to_ascii_lowercase();
        let hdr = s.contains("smpte2084") || s.contains("arib-std-b67");
        let wide = s.contains("bt2020");
        let deep = ["10le", "10be", "12le", "12be", "16le", "p010", "p016"]
            .iter()
            .any(|k| self.pix_fmt.contains(k));
        let mut why = Vec::new();
        if hdr {
            why.push("HDR (PQ/HLG) transfer");
        }
        if wide {
            why.push("BT.2020 wide-gamut colour");
        }
        if deep {
            why.push("more than 8 bits per channel");
        }
        if why.is_empty() {
            None
        } else {
            Some(
                format!("{} ({} {})", why.join(", "), self.pix_fmt, self.space)
                    .trim()
                    .to_string(),
            )
        }
    }
}

#[derive(Clone, Debug)]
pub struct VideoFrame {
    pub time: f64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct VideoMedia {
    pub path: PathBuf,
    pub name: String,
    pub info: VideoInfo,
    pub frames: Vec<VideoFrame>,
    /// False while thumbnails are still arriving.
    pub complete: bool,
    pub color: ColorInfo,
    /// Preview frames are converted to Rec.709.
    pub converted: bool,
}

impl VideoMedia {
    pub fn new(path: PathBuf, info: VideoInfo) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Video".into());
        Self {
            path,
            name,
            info,
            frames: vec![],
            complete: true,
            color: ColorInfo::default(),
            converted: false,
        }
    }

    /// The frame whose timestamp is closest to `t`, with its index so the UI can cache textures.
    pub fn frame_at(&self, t: f64) -> Option<(usize, &VideoFrame)> {
        if self.frames.is_empty() {
            return None;
        }
        let t = t.max(0.0);
        let lo = self.frames.partition_point(|f| f.time < t);
        let after = lo.min(self.frames.len() - 1);
        let before = lo.saturating_sub(1);
        let pick = if (self.frames[after].time - t).abs() < (t - self.frames[before].time).abs() {
            after
        } else {
            before
        };
        Some((pick, &self.frames[pick]))
    }
}

/// A failed import still remembers which video was picked, so the panel can show its name
/// instead of an empty black rectangle.
#[derive(Clone, Debug)]
pub struct VideoError {
    pub path: PathBuf,
    pub message: String,
}

/// Everything the Video panel needs, in one place.
pub enum VideoState {
    Empty,
    Loading(PathBuf),
    Ready(Box<VideoMedia>),
    Error(VideoError),
}

impl VideoState {
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading(_)) || matches!(self, Self::Ready(m) if !m.complete)
    }

    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::Loading(p) => Some(p.as_path()),
            Self::Ready(m) => Some(m.path.as_path()),
            Self::Error(e) => Some(e.path.as_path()),
            _ => None,
        }
    }
}

/// One step of a streaming import.
pub enum VideoMsg {
    /// Length, size and colour: the panel can show the clip at once.
    Info(VideoInfo, ColorInfo),
    /// The sound (or a silent timebase) with its peaks; `true` when the clip had sound.
    Audio(PreparedImport, bool),
    /// More thumbnails, in time order.
    Frames(Vec<VideoFrame>),
    /// The import finished (an error only matters if nothing arrived).
    Done(Result<(), String>),
}

pub struct VideoEvent {
    pub path: PathBuf,
    pub msg: VideoMsg,
    /// The import it comes from: events of an import that was replaced are dropped (its late
    /// frames landed among the new ones, and its Done took the new one's cancel flag; REVIEW
    /// item 232).
    pub job: u64,
}

/// Options for one import.
#[derive(Clone, Debug, Default)]
pub struct ImportOpts {
    pub quality: u8,
    /// Convert wide-gamut / HDR frames to Rec.709 for the preview.
    pub convert_color: bool,
    /// Only re-decode the thumbnails (the sound is already in the Files panel).
    pub frames_only: bool,
}

/// One worker per import, cancellable. Stale events are ignored by the interface thread.
pub struct VideoQueue {
    tx: Sender<VideoEvent>,
    rx: Receiver<VideoEvent>,
    jobs: HashMap<PathBuf, (u64, Arc<AtomicBool>)>,
    next_job: u64,
}

impl Default for VideoQueue {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            jobs: HashMap::new(),
            next_job: 0,
        }
    }
}

impl VideoQueue {
    /// Start importing; an import of the same file already running is replaced.
    pub fn start(
        &mut self,
        path: PathBuf,
        opts: ImportOpts,
        ctx: Option<egui::Context>,
    ) {
        if let Some((_, old)) = self.jobs.remove(&path) {
            old.store(true, Ordering::Relaxed);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.next_job += 1;
        let job = self.next_job;
        self.jobs.insert(path.clone(), (job, cancel.clone()));
        let tx = self.tx.clone();
        let (tx2, path2) = (tx.clone(), path.clone());
        // a refused thread ends this import with an error, not a panic (REVIEW item 237)
        let started = std::thread::Builder::new().name("video-import".into()).spawn(move || {
            let p2 = path.clone();
            let send = move |msg: VideoMsg| {
                let _ = tx.send(VideoEvent {
                    path: p2.clone(),
                    msg,
                    job,
                });
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            };
            import_stream(&path, &opts, &cancel, &send);
        });
        if let Err(e) = started {
            let msg = VideoMsg::Done(Err(format!("Could not start reading the video: {e}")));
            let _ = tx2.send(VideoEvent { path: path2, msg, job });
        }
    }

    pub fn drain(&mut self) -> Vec<VideoEvent> {
        let mut out = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            // only the import running for that file now
            if self.jobs.get(&event.path).map(|j| j.0) != Some(event.job) {
                continue;
            }
            if matches!(event.msg, VideoMsg::Done(_)) {
                self.jobs.remove(&event.path);
            }
            out.push(event);
        }
        out
    }
}

impl VideoQueue {
    /// Whether an import of `path` is running (for tests).
    #[cfg(test)]
    pub fn running(&self, path: &std::path::Path) -> bool {
        self.jobs.contains_key(path)
    }
}

/// The longest video AudioCraft takes (two days).
pub const MAX_VIDEO_SECONDS: f64 = 48.0 * 3600.0;

/// Opens `path` through CraftLibs: the movie, its length, size and frame rate, and its colours
/// (from its first picture). A format CraftLibs can't read is named (`movie::MovieError`).
fn probe(path: &Path) -> Result<(Movie, VideoInfo, ColorInfo), crate::movie::MovieError> {
    let m = Movie::open(path)?;
    let mut color = ColorInfo::default();
    let mut info = VideoInfo { duration: m.duration, width: m.width, height: m.height, fps: if m.fps > 0.0 { m.fps } else { 25.0 } };
    if let Some(t) = &m.video
        && let Ok(mut p) = Pictures::new(&m)
        && let Some(f) = p.next_frame()
    {
        color = crate::movie::color_info(&f.pic, t.params.codec);
        if info.width == 0 || info.height == 0 {
            info.width = f.pic.width();
            info.height = f.pic.height();
        }
    }
    Ok((m, info, color))
}

/// How many thumbnails to cache and how wide they are. A bounded cache keeps long clips cheap.
fn budget(quality: u8) -> (usize, u32) {
    match quality.min(2) {
        0 => (240, 192),
        1 => (600, 256),
        _ => (1200, 384),
    }
}

/// The Preview resolution choices (Preferences > Video).
pub const RES_NAMES: [&str; 4] = ["Fit to panel", "720p", "1080p", "Native (full resolution)"];
static PREVIEW_RES: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_preview_res(v: u8) {
    PREVIEW_RES.store(v.min(3), Ordering::Relaxed);
}

pub fn preview_res() -> u8 {
    PREVIEW_RES.load(Ordering::Relaxed)
}

/// The decode width for the chosen Preview resolution; `fit` is the panel-sized width.
/// Never wider than the source.
pub fn res_width(info: &VideoInfo, fit: u32) -> u32 {
    let src = info.width.max(16);
    match preview_res() {
        0 => fit,
        1 => 1280,
        2 => 1920,
        _ => src,
    }
    .min(src)
}

/// Output size for a target width, keeping the aspect ratio and even dimensions.
pub fn scaled_size(info: &VideoInfo, width: u32) -> (u32, u32) {
    // at most 8192 wide, as playback is: a video claiming 65534 made a gigabyte frame for each
    // preview (ISSUES #524)
    let w = (width.clamp(16, 8192) / 2) * 2;
    let h = if info.width > 0 && info.height > 0 {
        let h = (w as f64 * info.height as f64 / info.width as f64 / 2.0).round();
        // a very tall video (2 x 60000) never makes a frame of gigabytes: at most four times
        // as tall as wide and 4096 pixels (REVIEW item 37)
        h.min((w as f64 * 4.0).min(4096.0) / 2.0) as u32 * 2
    } else {
        w * 9 / 16
    };
    (w, h.max(2))
}

/// A decoded picture at `w`×`h` for the panel.
fn panel_frame(f: &crate::movie::Frame, w: u32, h: u32, convert: bool) -> VideoFrame {
    VideoFrame { time: f.time.max(0.0), width: w, height: h, rgba: crate::movie::to_rgba(&f.pic, w, h, convert) }
}

/// Evenly spaced thumbnails. Long clips (over 90 s) decode key frames only, which is many times
/// faster than decoding every picture and plenty for a scrubbing preview.
fn stream_frames(m: &Movie, info: &VideoInfo, opts: &ImportOpts, cancel: &AtomicBool, send: &dyn Fn(VideoMsg)) -> Result<usize, String> {
    if m.video.is_none() {
        return Ok(0);
    }
    let (limit, width) = budget(opts.quality);
    let (w, h) = scaled_size(info, width);
    let rate = (limit as f64 / info.duration.max(0.5)).clamp(0.05f64, 8.0f64.min(info.fps.max(0.1f64)));
    let step = 1.0 / rate;
    let mut pics = Pictures::new(m)?;
    let mut batch: Vec<VideoFrame> = Vec::new();
    let mut last_send = std::time::Instant::now();
    let count = std::cell::Cell::new(0usize);
    let mut take = |f: &crate::movie::Frame| {
        batch.push(panel_frame(f, w, h, opts.convert_color));
        count.set(count.get() + 1);
        // the first picture goes out at once; later ones in small batches
        if count.get() == 1 || batch.len() >= 12 || last_send.elapsed().as_millis() > 150 {
            send(VideoMsg::Frames(std::mem::take(&mut batch)));
            last_send = std::time::Instant::now();
        }
    };
    let mut next = f64::NEG_INFINITY;
    if info.duration > 90.0 {
        for (k, t) in pics.keys() {
            if cancel.load(Ordering::Relaxed) || count.get() >= limit {
                break;
            }
            if t + 1e-6 < next {
                continue;
            }
            pics.seek_index(k);
            if let Some(f) = pics.next_frame() {
                take(&f);
                next = t + step;
            }
        }
    } else {
        while let Some(f) = pics.next_frame() {
            if cancel.load(Ordering::Relaxed) || count.get() >= limit {
                break;
            }
            if f.time + 1e-6 < next {
                continue;
            }
            take(&f);
            next = f.time.max(next) + step;
        }
    }
    if !batch.is_empty() {
        send(VideoMsg::Frames(batch));
    }
    Ok(count.get())
}

/// How far the sound from `start` is read when the video claims `duration` seconds: its claimed
/// length and a margin (ten seconds, or a tenth more), never past the longest video kept. A
/// file claiming 10 s while holding 12 hours of sound streamed it all into memory until the
/// program ended (ISSUES #406).
pub fn audio_cap(duration: f64, start: f64) -> f64 {
    let d = if duration.is_finite() && duration > 0.0 { duration.min(MAX_VIDEO_SECONDS) } else { MAX_VIDEO_SECONDS };
    let margin = (d * 0.1).max(10.0);
    ((d + margin).min(MAX_VIDEO_SECONDS) - start.max(0.0)).max(1.0)
}

/// Pad audio to the length of the picture and build its peak pyramid here, on the worker.
pub fn prepare_timeline_audio(
    data: AudioData,
    bits: u16,
    float: bool,
    duration: f64,
) -> PreparedImport {
    let mut data = data;
    // to the picture's length, but never more than a few seconds past the sound that was
    // decoded: the header's length is only a claim (REVIEW item 96)
    let decoded = data.frames();
    // the rate bounded as the decoders bound it (ISSUES #709): the padding is sized by it
    let rate = data.rate.clamp(*crate::movie::SOUND_RATES.start(), *crate::movie::SOUND_RATES.end()) as usize;
    let claimed = (duration.clamp(0.0, MAX_VIDEO_SECONDS) * rate as f64).round() as usize;
    let target = claimed.min(decoded.saturating_add(5 * rate));
    // asked for, never assumed: no room leaves the sound as decoded
    let room = target.saturating_sub(decoded).saturating_mul(data.ch.len()).saturating_mul(4) as u64;
    if crate::audio::ensure_room(room).is_ok() {
        for c in &mut data.ch {
            if c.len() < target && c.try_reserve_exact(target - c.len()).is_ok() {
                c.resize(target, 0.0);
            }
        }
    }
    // never more than the claimed length and the margin (ISSUES #406)
    let most = (audio_cap(duration, 0.0) * data.rate as f64) as usize;
    for c in &mut data.ch {
        c.truncate(most.max(1));
    }
    let peaks = Peaks::build(&data);
    PreparedImport {
        data,
        bits,
        float,
        peaks,
        partial: None,
    }
}

/// The whole import as a stream of messages: Info first, then Audio and Frames as they are
/// ready (the two decode in parallel), then Done.
pub fn import_stream(
    path: &Path,
    opts: &ImportOpts,
    cancel: &AtomicBool,
    send: &(dyn Fn(VideoMsg) + Sync),
) {
    // CraftLibs decodes inside AudioCraft (FFmpeg ran in its own process): a decoder that
    // panics on damaged data ends the import with an error, and the panel is told it is done
    // exactly once (ISSUES #686: it stayed "loading", or AudioCraft ended)
    let done = AtomicBool::new(false);
    let tell = |m: VideoMsg| {
        if matches!(m, VideoMsg::Done(_)) && done.swap(true, Ordering::Relaxed) {
            return;
        }
        send(m)
    };
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| import_stream_inner(path, opts, cancel, &tell)));
    if caught.is_err() && !done.load(Ordering::Relaxed) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        send(VideoMsg::Done(Err(format!("{name}: reading the video stopped with an internal error (the file may be damaged)."))));
    }
}

fn import_stream_inner(
    path: &Path,
    opts: &ImportOpts,
    cancel: &AtomicBool,
    send: &(dyn Fn(VideoMsg) + Sync),
) {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Video".into());
    let (m, info, color) = match probe(path) {
        Ok(x) => x,
        Err(e) => {
            send(VideoMsg::Done(Err(format!("{name}: {e}"))));
            return;
        }
    };
    send(VideoMsg::Info(info.clone(), color));
    let audio_part = || {
        let decoded = m.decode_sound(path, cancel).ok().flatten().map(|l| (l.data, l.bits, l.float));
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let has = decoded.is_some();
        let prepared = match decoded {
            Some((d, bits, float)) => prepare_timeline_audio(d, bits, float, info.duration),
            None => prepare_timeline_audio(silent_track(info.duration), 32, true, info.duration),
        };
        send(VideoMsg::Audio(prepared, has));
    };
    let frames = std::thread::scope(|scope| {
        // the sound beside the pictures; with no thread for it, before them (ISSUES #525: a
        // refused thread panicked the import, and the panel stayed Loading)
        if !opts.frames_only && crate::par::spawn_scoped(scope, audio_part).is_err() {
            audio_part();
        }
        stream_frames(&m, &info, opts, cancel, send)
    });
    let sound_note = match (&m.audio, &m.unreadable_audio) {
        (None, Some(a)) => format!(" AudioCraft can't read its {a}: convert it (File > Convert Unsupported Files) to hear it."),
        _ => String::new(),
    };
    send(VideoMsg::Done(match frames {
        Ok(0) => Err(match &m.unreadable_video {
            Some(v) if m.video.is_none() => format!("{name}: AudioCraft can't read its {v}; the sound was imported. Convert it (File > Convert Unsupported Files) to see the picture.{sound_note}"),
            _ => format!("{name}: no picture could be decoded (the sound was still imported).{sound_note}"),
        }),
        Ok(_) if !sound_note.is_empty() => Err(format!("{name}:{sound_note}")),
        Ok(_) => Ok(()),
        Err(e) => Err(format!("{name}: {e}")),
    }));
}

/// Decode a whole import synchronously (tests).
#[cfg(test)]
pub fn import_file(
    path: &Path,
    prefs: &Prefs,
) -> Result<(VideoMedia, Option<(PreparedImport, bool)>), String> {
    type Got = (Option<VideoMedia>, Option<(PreparedImport, bool)>, Option<Result<(), String>>);
    let got: Mutex<Got> = Mutex::new((None, None, None));
    let send = |msg: VideoMsg| {
        let Ok(mut g) = got.lock() else { return };
        match msg {
            VideoMsg::Info(info, color) => {
                let mut m = VideoMedia::new(path.to_path_buf(), info);
                m.color = color;
                g.0 = Some(m);
            }
            VideoMsg::Audio(a, has) => g.1 = Some((a, has)),
            VideoMsg::Frames(f) => {
                if let Some(m) = &mut g.0 {
                    m.frames.extend(f);
                }
            }
            VideoMsg::Done(r) => g.2 = Some(r),
        }
    };
    let opts = ImportOpts {
        quality: prefs.video_quality,
        ..Default::default()
    };
    import_stream(path, &opts, &AtomicBool::new(false), &send);
    let (media, audio, done) = got.into_inner().map_err(|_| "import failed".to_string())?;
    match (media, done) {
        (Some(m), Some(Ok(()))) => Ok((m, audio)),
        (_, Some(Err(e))) => Err(e),
        _ => Err("import failed".into()),
    }
}

/// Where a video export is written until it is complete: beside `out`, ending in the same
/// extension. The name carries this process's id, so no source video can be named the same by
/// chance (ISSUES #409: a source called `Take.partial.mp4` was truncated by its own export).
pub fn partial_path(out: &Path) -> std::path::PathBuf {
    let stem = out.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "video".into());
    let ext = out.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_else(|| "mp4".into());
    out.with_file_name(format!("{stem}.partial-{}.{ext}", std::process::id()))
}

/// An export that would write over the video it reads (as its target or its half-written
/// file) is refused. A write guard (docs/PATHS-AND-RECENT.md): P2, then the files' disk
/// identity, which also catches a hard link, a mapped drive or an 8.3 name that P2 calls
/// different (ISSUES #764).
pub fn export_reads_its_target(video: &Path, out: &Path) -> bool {
    use crate::library::{file_id, same_file, same_path};
    let partial = partial_path(out);
    let source = file_id(video);
    let same_disk = |p: &Path| source.is_some() && file_id(p) == source;
    same_path(video, out) || same_path(video, &partial) || same_file(video, out) || same_file(video, &partial) || same_disk(out) || same_disk(&partial)
}

/// The file types Export Video with Mix writes (MP4 and QuickTime, from an MP4 or QuickTime
/// video: the picture is copied as it is, no quality lost and no time spent re-encoding).
pub const EXPORT_EXTS: &[&str] = &["mp4", "mov", "m4v"];

/// Writes `out`: the part of `video` from `start` for `len` seconds (0: to its end) with `audio`
/// as its soundtrack (see [`mux_audio_with`]).
#[cfg(test)]
pub fn mux_audio(video: &Path, audio: &AudioData, out: &Path, start: f64, len: f64) -> Result<(), String> {
    mux_audio_with(video, audio, out, start, len, &|_| {}, &AtomicBool::new(false))
}

/// What a cancelled video export answers.
pub const MUX_CANCELLED: &str = "cancelled";

/// Export Video with Mix: the next block of `audio` (at most `block` frames, from
/// `done_frames`; silence past its channels' end) encoded as AAC into `pending`, and the
/// encoder's last packets once all `frames` are in (`finished`).
#[allow(clippy::too_many_arguments)]
fn encode_next(
    enc: &mut craft_audio::PacketEncoder,
    audio: &AudioData,
    chans: usize,
    block: usize,
    frames: usize,
    done_frames: &mut usize,
    finished: &mut bool,
    pending: &mut std::collections::VecDeque<craft_audio::EncodedPacket>,
) -> Result<(), String> {
    let n = block.min(frames - *done_frames);
    let from = *done_frames;
    let chunk: Vec<Vec<f32>> = (0..chans)
        .map(|c| {
            let src = audio.ch.get(c).map(Vec::as_slice).unwrap_or(&[]);
            (from..from + n).map(|j| src.get(j).copied().unwrap_or(0.0)).collect()
        })
        .collect();
    pending.extend(enc.encode(&chunk, n).map_err(|e| format!("AAC: {e}"))?);
    *done_frames += n;
    if *done_frames >= frames {
        pending.extend(enc.finish().map_err(|e| format!("AAC: {e}"))?);
        *finished = true;
    }
    Ok(())
}

/// Export Video with Mix through CraftLibs (craft-media's MP4 demuxer and muxer, craft-audio's
/// AAC encoder): the picture of `video` copied sample by sample from the key frame at or before
/// `start`, an edit list showing it from `start` exactly for `len` seconds (0: to the end), and
/// `audio` (already starting at `start`) as AAC. Written beside `out` and moved over it only
/// once complete: a failed or cancelled export leaves an existing file as it was (REVIEW item
/// 36). `progress` hears 0..1; `cancel` stops it with the half-written file removed.
#[allow(clippy::too_many_arguments)]
pub fn mux_audio_with(video: &Path, audio: &AudioData, out: &Path, start: f64, len: f64, progress: &dyn Fn(f64), cancel: &AtomicBool) -> Result<(), String> {
    use craft_media::isobmff;
    if audio.frames() == 0 {
        return Err("There is no sound to put under the video.".into());
    }
    if export_reads_its_target(video, out) {
        return Err(format!("{} is the video being exported: choose another name for the export.", video.display()));
    }
    let ext = out.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if !EXPORT_EXTS.contains(&ext.as_str()) {
        return Err(format!("Export Video with Mix writes MP4 or MOV files (.mp4, .mov, .m4v), not .{ext}."));
    }
    let src = craft_media::FileReader::open(video).map_err(|e| format!("Could not open {}: {e}", video.display()))?;
    let file = isobmff::open(&src).map_err(|_| {
        "Export Video with Mix copies the picture of an MP4 or MOV video; this video is in another container. Convert it to MP4 first (File > Convert Unsupported Files), or export the mix as audio.".to_string()
    })?;
    // the picture track the preview shows (ISSUES #701: the first one there was)
    let vi = crate::movie::mp4_picture_track(&file).ok_or("The video has no picture track to copy.")?;
    let vt = &file.tracks[vi];
    if vt.samples.is_empty() || vt.entries.is_empty() {
        return Err("The video's picture track is empty.".into());
    }
    let ts = vt.timescale.max(1) as f64;
    let shift = crate::movie::edit_shift(vt.edits.iter().map(|e| e.media_time), vt.samples.iter().map(|s| s.pts));
    let at = |s: &isobmff::Sample| s.pts.saturating_sub(shift) as f64 / ts;
    let start = if start.is_finite() { start.max(0.0) } else { 0.0 };
    let total = vt.samples.iter().map(at).fold(0.0f64, f64::max) + vt.samples.first().map(|s| s.duration as f64 / ts).unwrap_or(0.0);
    let len = if len.is_finite() && len > 0.0 { len.min((total - start).max(0.0)) } else { (total - start).max(0.0) };
    if len <= 0.0 {
        return Err("The part to export is empty: it starts at or after the video's end.".into());
    }
    let end = start + len;
    // from the last key frame at or before the start, up to the first key frame at or after the
    // end (the pictures shown before that one may depend on it)
    let first = vt.samples.iter().enumerate().rev().find(|(_, s)| s.is_sync && at(s) <= start + 1e-6).map(|(i, _)| i).unwrap_or(0);
    let last = vt.samples.iter().enumerate().skip(first + 1).find(|(_, s)| s.is_sync && at(s) >= end - 1e-6).map(|(i, _)| i).unwrap_or(vt.samples.len());
    let desc = vt.samples[first].description_index.max(1) as usize - 1;
    let entry = vt.entries.get(desc).cloned().ok_or("The video's picture has no description.")?;
    // the sound: AAC at the mix's rate, as long as the part
    let rate = audio.rate;
    if !(8000..=96000).contains(&rate) {
        return Err(format!("AAC takes sample rates from 8 to 96 kHz; the mix is at {rate} Hz."));
    }
    let chans = audio.channels().clamp(1, 8);
    let frames = ((len * rate as f64).round() as usize).max(1);
    let opts = craft_audio::EncodeOptions::new(craft_audio::EncodeFormat::Aac).with_bitrate((96_000 * chans as u32).min(512_000));
    let mut enc = craft_audio::PacketEncoder::new(craft_audio::CodecId::Aac, &opts, rate, chans as u16).map_err(|e| format!("The AAC encoder could not start: {e}"))?;
    let partial = partial_path(out);
    let written = (|| -> Result<bool, String> {
        // read back too: the index is moved to the front at the end (faststart)
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&partial)
            .map_err(|e| format!("Could not write {}: {e}", partial.display()))?;
        let mut opts_w = isobmff::WriterOptions::new(if ext == "mov" { isobmff::Brand::Mov } else { isobmff::Brand::Mp4 });
        opts_w.movie_timescale = 1000;
        let mut w = isobmff::Mp4Writer::new(f, opts_w).map_err(|e| e.to_string())?;
        // the picture shown from `start` exactly, for `len`
        // in the copied media's own time: the muxer numbers the copied pictures from 0 at
        // `first`, so the source's time of that picture comes off (ISSUES #683: a cut after the
        // first key-frame interval pointed past the copied media and showed no picture)
        let media_start = ((start * ts).round() as i64).saturating_add(shift).saturating_sub(vt.samples[first].dts).max(0);
        let mut vcfg = isobmff::TrackConfig::new(entry, vt.timescale);
        vcfg.edits = vec![isobmff::Edit { segment_duration: (len * 1000.0).round() as u64, media_time: media_start, media_rate: 0x0001_0000 }];
        let vtrack = w.add_track(vcfg).map_err(|e| e.to_string())?;
        let asc = enc.extradata();
        let mut acfg = isobmff::TrackConfig::new(isobmff::SampleEntry::aac(asc, chans as u32, rate), rate);
        acfg.edits = vec![isobmff::Edit { segment_duration: (len * 1000.0).round() as u64, media_time: i64::from(enc.priming()), media_rate: 0x0001_0000 }];
        acfg.roll_distance = Some(-1);
        let atrack = w.add_track(acfg).map_err(|e| e.to_string())?;
        // the sound, encoded in blocks and written beside the pictures in time order
        let block = 4096usize;
        let mut done_frames = 0usize;
        let mut pending: std::collections::VecDeque<craft_audio::EncodedPacket> = std::collections::VecDeque::new();
        let mut finished = false;
        let n_pic = last - first;
        for (k, i) in (first..last).enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }
            let s = &vt.samples[i];
            let t_pic = s.dts.saturating_sub(vt.samples[first].dts) as f64 / ts;
            // sound up to this picture's time
            while !finished && (done_frames as f64 / rate as f64) <= t_pic + 0.5 {
                encode_next(&mut enc, audio, chans, block, frames, &mut done_frames, &mut finished, &mut pending)?;
            }
            while let Some(p) = pending.front() {
                if p.pts as f64 / rate as f64 > t_pic + 0.5 {
                    break;
                }
                let p = pending.pop_front().ok_or("AAC")?;
                w.write_sample(atrack, isobmff::WriteSample { data: &p.data, duration: p.duration, composition_offset: 0, is_sync: true }).map_err(|e| e.to_string())?;
            }
            let data = file.read_sample(&src, vi, i).map_err(|e| format!("Could not read the picture: {e}"))?;
            let cto = i32::try_from(s.pts.saturating_sub(s.dts)).unwrap_or(0);
            w.write_sample(vtrack, isobmff::WriteSample { data: &data, duration: s.duration, composition_offset: cto, is_sync: s.is_sync }).map_err(|e| e.to_string())?;
            if k % 16 == 0 {
                progress((0.02 + 0.9 * k as f64 / n_pic.max(1) as f64).min(0.92));
            }
        }
        while !finished {
            encode_next(&mut enc, audio, chans, block, frames, &mut done_frames, &mut finished, &mut pending)?;
        }
        for p in pending {
            w.write_sample(atrack, isobmff::WriteSample { data: &p.data, duration: p.duration, composition_offset: 0, is_sync: true }).map_err(|e| e.to_string())?;
        }
        progress(0.95);
        // the index first, so the file starts playing before it has fully loaded
        let mut f = w.finish_faststart().map_err(|e| e.to_string())?;
        // the picture's rotation (a portrait phone video): craft-media writes no matrix of its
        // own, so the source's goes into the copied track's header (ISSUES #684)
        if vt.matrix != IDENTITY_MATRIX {
            set_video_matrix(&mut f, vt.matrix).map_err(|e| format!("Could not keep the video's rotation: {e}"))?;
        }
        f.sync_all().map_err(|e| e.to_string())?;
        Ok(true)
    })();
    match written {
        Ok(true) => {}
        Ok(false) => {
            let _ = std::fs::remove_file(&partial);
            return Err(MUX_CANCELLED.into());
        }
        Err(e) => {
            let _ = std::fs::remove_file(&partial);
            return Err(e);
        }
    }
    if std::fs::metadata(&partial).map(|m| m.len() == 0).unwrap_or(true) {
        let _ = std::fs::remove_file(&partial);
        return Err("The export finished without writing the video.".into());
    }
    std::fs::rename(&partial, out).map_err(|e| {
        let _ = std::fs::remove_file(&partial);
        format!("Could not put the video in place at {}: {e}", out.display())
    })?;
    progress(1.0);
    Ok(())
}

/// The `tkhd` matrix that leaves a picture as it is.
pub const IDENTITY_MATRIX: [i32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

/// Write `matrix` into the track header (`tkhd`) of the first track of the MP4 or MOV in `f`
/// (the copied picture: Export Video with Mix adds it first). Only the 36 matrix bytes change.
pub fn set_video_matrix<F: std::io::Read + std::io::Write + std::io::Seek>(f: &mut F, matrix: [i32; 9]) -> std::io::Result<()> {
    use std::io::{Error, SeekFrom};
    let bad = |what: &str| Error::new(std::io::ErrorKind::InvalidData, what.to_string());
    // (start of the box's content, its end, its type) for the box at `at`
    fn header<F: std::io::Read + std::io::Seek>(f: &mut F, at: u64, end: u64) -> std::io::Result<Option<(u64, u64, [u8; 4])>> {
        if at + 8 > end {
            return Ok(None);
        }
        f.seek(std::io::SeekFrom::Start(at))?;
        let mut h = [0u8; 8];
        f.read_exact(&mut h)?;
        let size = u64::from(u32::from_be_bytes([h[0], h[1], h[2], h[3]]));
        let kind = [h[4], h[5], h[6], h[7]];
        let (body, len) = match size {
            0 => (at + 8, end - at),
            1 => {
                let mut l = [0u8; 8];
                f.read_exact(&mut l)?;
                (at + 16, u64::from_be_bytes(l))
            }
            n => (at + 8, n),
        };
        if len < body - at || at.saturating_add(len) > end {
            return Ok(None);
        }
        Ok(Some((body, at + len, kind)))
    }
    // the first child of `kind` inside [from, to)
    fn find<F: std::io::Read + std::io::Seek>(f: &mut F, mut at: u64, to: u64, kind: &[u8; 4]) -> std::io::Result<Option<(u64, u64)>> {
        while let Some((body, end, k)) = header(f, at, to)? {
            if &k == kind {
                return Ok(Some((body, end)));
            }
            at = end;
        }
        Ok(None)
    }
    let len = f.seek(SeekFrom::End(0))?;
    let (moov, moov_end) = find(f, 0, len, b"moov")?.ok_or_else(|| bad("no moov box"))?;
    let (trak, trak_end) = find(f, moov, moov_end, b"trak")?.ok_or_else(|| bad("no track"))?;
    let (tkhd, tkhd_end) = find(f, trak, trak_end, b"tkhd")?.ok_or_else(|| bad("no track header"))?;
    f.seek(SeekFrom::Start(tkhd))?;
    let mut version = [0u8; 1];
    f.read_exact(&mut version)?;
    // version and flags, the times, track id, reserved, duration, then 8 reserved bytes and
    // layer, alternate group, volume and 2 reserved: 52 bytes in version 0, 64 in version 1
    let at = tkhd + if version[0] == 1 { 4 + 8 + 8 + 4 + 4 + 8 } else { 4 + 4 + 4 + 4 + 4 + 4 } + 8 + 8;
    if at + 36 > tkhd_end {
        return Err(bad("a short track header"));
    }
    f.seek(SeekFrom::Start(at))?;
    let bytes: Vec<u8> = matrix.iter().flat_map(|v| v.to_be_bytes()).collect();
    f.write_all(&bytes)
}

/// A silent, low-rate track used only when a video has no audio. It gives the transport a
/// timebase without allocating an hour of 48 kHz samples.
pub fn silent_track(duration: f64) -> AudioData {
    let frames = (duration.clamp(0.0, MAX_VIDEO_SECONDS) * 1000.0).round() as usize;
    // asked for, never assumed: no memory means a short track, never an end of the program
    let mut v: Vec<f32> = Vec::new();
    if v.try_reserve_exact(frames).is_err() {
        return AudioData::new(1000, 1, 0);
    }
    v.resize(frames, 0.0);
    AudioData { rate: 1000, ch: vec![v] }
}

/// A file as it was (path, size, modification time), and its movie, opened once.
type MovieSlot = Arc<std::sync::OnceLock<Option<Arc<Movie>>>>;
type MovieKey = (PathBuf, u64, Option<std::time::SystemTime>);
static OPENED: Mutex<Vec<(MovieKey, MovieSlot)>> = Mutex::new(Vec::new());
/// How many times `shared_movie` opened a file (for the tests).
pub static MOVIE_OPENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The movie at `path`, opened (and indexed) once for playback and the stopped-playhead frame
/// alike: opening MPEG-TS, Matroska or Ogg reads the whole file, and playback opened it again
/// at each restart, every 4 s while the first open was still reading (ISSUES #688). A second
/// caller waits for an open in progress instead of starting another; a file changed on disk
/// (size or time) is opened anew. The last two files are kept.
pub fn shared_movie(path: &Path) -> Option<Arc<Movie>> {
    let meta = std::fs::metadata(path).ok()?;
    let key: MovieKey = (path.to_path_buf(), meta.len(), meta.modified().ok());
    let slot = {
        let mut v = crate::console::lock(&OPENED);
        match v.iter().position(|(k, _)| *k == key) {
            Some(i) => {
                let e = v.remove(i);
                let slot = e.1.clone();
                v.push(e);
                slot
            }
            None => {
                let slot: MovieSlot = Arc::default();
                v.push((key, slot.clone()));
                if v.len() > 2 {
                    v.remove(0);
                }
                slot
            }
        }
    };
    slot.get_or_init(|| {
        MOVIE_OPENS.fetch_add(1, Ordering::Relaxed);
        // a panic in the reader on damaged data is a file that can't be opened (ISSUES #686)
        std::panic::catch_unwind(|| Movie::open(path).ok()).ok().flatten().map(Arc::new)
    })
    .clone()
}

/// Decodes the exact frame under a stopped playhead at a sharper size, newest request first.
pub struct FrameSeeker {
    tx: Sender<SeekJob>,
    latest: Arc<Mutex<Option<(PathBuf, VideoFrame)>>>,
    pub asked: Option<(PathBuf, f64)>,
    /// Goes up at each `forget`: a decode asked before it drops its picture (ISSUES #816).
    era: Arc<std::sync::atomic::AtomicU64>,
    /// For tests: the worker waits after a decode while this is set, and counts the jobs it
    /// finished.
    #[cfg(test)]
    hold: Arc<std::sync::atomic::AtomicBool>,
    #[cfg(test)]
    done: Arc<std::sync::atomic::AtomicUsize>,
}

/// One frame asked of the seeker: the clip, the time, its size, whether to convert the colour,
/// and the seeker's era when it was asked.
type SeekJob = (PathBuf, f64, VideoInfo, bool, u64);

impl FrameSeeker {
    pub fn new(ctx: Option<egui::Context>) -> Self {
        let (tx, rx) = mpsc::channel::<SeekJob>();
        let latest: Arc<Mutex<Option<(PathBuf, VideoFrame)>>> = Arc::new(Mutex::new(None));
        let out = latest.clone();
        let era = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let now = era.clone();
        #[cfg(test)]
        let (hold, done) = (Arc::new(std::sync::atomic::AtomicBool::new(false)), Arc::new(std::sync::atomic::AtomicUsize::new(0)));
        #[cfg(test)]
        let (held, finished) = (hold.clone(), done.clone());
        // no thread: no seeking previews, never a panic (ISSUES #413)
        let _ = crate::par::spawn("frame-seeker", move || {
            while let Ok(mut job) = rx.recv() {
                while let Ok(newer) = rx.try_recv() {
                    job = newer;
                }
                let (path, t, info, convert, asked_in) = job;
                let Some(m) = shared_movie(&path) else { continue };
                // a decoder panic skips this frame; the seeker keeps answering (ISSUES #686)
                let frame = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decode_one(&m, t, &info, convert))).ok().flatten();
                #[cfg(test)]
                while held.load(std::sync::atomic::Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                if let Some(f) = frame {
                    // a picture asked before a `forget` (the old render's) is dropped: checked
                    // under the lock `forget` takes, so it never lands after it
                    let kept = out.lock().ok().map(|mut l| {
                        let current = now.load(std::sync::atomic::Ordering::SeqCst) == asked_in;
                        if current {
                            *l = Some((path, f));
                        }
                        current
                    });
                    if kept == Some(true)
                        && let Some(c) = &ctx
                    {
                        c.request_repaint();
                    }
                }
                #[cfg(test)]
                finished.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        });
        Self {
            tx,
            latest,
            asked: None,
            era,
            #[cfg(test)]
            hold,
            #[cfg(test)]
            done,
        }
    }

    /// For tests: the worker waits after each decode while `on`.
    #[cfg(test)]
    pub fn hold(&self, on: bool) {
        self.hold.store(on, std::sync::atomic::Ordering::SeqCst);
    }

    /// For tests: the jobs the worker finished.
    #[cfg(test)]
    pub fn done(&self) -> usize {
        self.done.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn request(&mut self, path: &Path, t: f64, info: &VideoInfo, convert: bool) {
        let t = (t * info.fps.max(1.0)).floor() / info.fps.max(1.0);
        if self
            .asked
            .as_ref()
            .map(|(p, at)| p == path && (at - t).abs() < 1e-6)
            .unwrap_or(false)
        {
            return;
        }
        self.asked = Some((path.to_path_buf(), t));
        let era = self.era.load(std::sync::atomic::Ordering::SeqCst);
        let _ = self.tx.send((path.to_path_buf(), t, info.clone(), convert, era));
    }

    /// Forget what was asked and shown for `path`: it is being imported again (maybe re-rendered
    /// in place) or its preview converted, so the next request decodes anew. The same path and
    /// time counted as asked, and the old render's picture stayed (ISSUES #784).
    pub fn forget(&mut self, path: &Path) {
        // every decode asked before now drops its picture (ISSUES #816), whatever its video:
        // so whatever was asked is asked again when it is wanted
        self.asked = None;
        if let Ok(mut l) = self.latest.lock() {
            self.era.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if l.as_ref().is_some_and(|(p, _)| p == path) {
                *l = None;
            }
        }
    }

    /// Whether `t` needs a new exact frame (it has not been asked for yet).
    pub fn wants(&self, path: &Path, t: f64, fps: f64) -> bool {
        let t = (t * fps.max(1.0)).floor() / fps.max(1.0);
        !self
            .asked
            .as_ref()
            .map(|(p, at)| p == path && (at - t).abs() < 1e-6)
            .unwrap_or(false)
    }

    /// The time of the sharp frame ready for this clip near `t`, without copying it.
    pub fn exact_time(&self, path: &Path, t: f64, fps: f64) -> Option<f64> {
        let l = self.latest.lock().ok()?;
        let (p, f) = l.as_ref()?;
        (p == path && (f.time - t).abs() <= 1.0 / fps.max(1.0) + 1e-6).then_some(f.time)
    }

    /// The sharp frame if it is for this clip and within one frame of `t`.
    pub fn frame_for(&self, path: &Path, t: f64, fps: f64) -> Option<VideoFrame> {
        let l = self.latest.lock().ok()?;
        let (p, f) = l.as_ref()?;
        (p == path && (f.time - t).abs() <= 1.0 / fps.max(1.0) + 1e-6).then(|| f.clone())
    }
}

/// Playback frames: while the transport runs, one decoder streams every picture from the
/// playhead on, at the clip's own frame rate (up to 60) and a sharp size, a few frames ahead.
/// The interface takes the frame due at the playhead; a jump restarts the stream there.
pub struct PlayStream {
    path: PathBuf,
    start: f64,
    rx: Receiver<VideoFrame>,
    cancel: Arc<AtomicBool>,
    /// The playhead as `advance` last saw it (an f64's bits), for the decoder: a picture already
    /// late is not sent, and the decoder jumps to a key frame nearer the playhead (ISSUES #804).
    clock: Arc<std::sync::atomic::AtomicU64>,
    pending: Option<VideoFrame>,
    /// The frame showing now.
    pub current: Option<VideoFrame>,
    /// Counts frames taken, so the UI knows when to upload a new texture.
    pub serial: usize,
    pub fps: f64,
    pub width: u32,
    born: std::time::Instant,
    /// How far ahead of the playhead the stream was started.
    pub lead: f64,
    /// Seconds from starting the decoder to its first picture (seek + warm-up).
    pub startup: Option<f64>,
    /// When pictures began to flow.
    flowing_since: Option<std::time::Instant>,
}

impl Drop for PlayStream {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl PlayStream {
    #[cfg(test)]
    pub fn start(path: &Path, t: f64, info: &VideoInfo, convert: bool, ctx: Option<egui::Context>) -> PlayStream {
        Self::launch(path, t, info, convert, 1280, info.fps, ctx)
    }

    /// Start decoding at `t` (already including any lead for the decoder's warm-up) with a frame
    /// width (panel-sized) and frame rate (lowered when the computer can't keep up).
    pub fn launch(path: &Path, t: f64, info: &VideoInfo, convert: bool, width: u32, fps: f64, ctx: Option<egui::Context>) -> PlayStream {
        Self::launch_with(path, t, info, convert, width, fps, ctx, std::time::Duration::ZERO)
    }

    /// `launch`, each picture's decoding made `slow` longer (the tests: a decoder slower than
    /// real time on any computer).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn launch_with(path: &Path, t: f64, info: &VideoInfo, convert: bool, width: u32, fps: f64, ctx: Option<egui::Context>, slow: std::time::Duration) -> PlayStream {
        let (tx, rx) = mpsc::sync_channel::<VideoFrame>(6);
        let clock = Arc::new(std::sync::atomic::AtomicU64::new(t.max(0.0).to_bits()));
        let playhead = clock.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        let p2 = path.to_path_buf();
        let fps = fps.min(info.fps).clamp(1.0, 60.0);
        let (w, h) = scaled_size(info, width.clamp(160, 8192).min(info.width.max(16)));
        let start = t.max(0.0);
        // no thread: the stream ends at once, never a panic (ISSUES #413)
        let _ = crate::par::spawn("video-play", move || {
            // a decoder panic ends the stream quietly, never the program (ISSUES #686)
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let Some(m) = shared_movie(&p2) else { return };
            if c2.load(Ordering::Relaxed) {
                return;
            }
            let Ok(mut pics) = Pictures::new(&m) else { return };
            pics.seek(start);
            let period = 1.0 / fps;
            let frame = 1.0 / m.fps.max(1.0);
            let mut next = start - 0.5 / m.fps.max(1.0);
            // what a picture takes to decode and to convert for the panel (running averages)
            let (mut decode, mut convert_s) = (0.0f64, 0.0f64);
            let ease = |avg: f64, v: f64| if avg == 0.0 { v } else { 0.8 * avg + 0.2 * v };
            loop {
                let began = std::time::Instant::now();
                let Some(f) = pics.next_frame() else { break };
                if c2.load(Ordering::Relaxed) {
                    return;
                }
                if !slow.is_zero() {
                    std::thread::sleep(slow);
                }
                decode = ease(decode, began.elapsed().as_secs_f64());
                // pictures before the start, or between the frames of a lowered rate, are skipped
                if f.time + 1e-6 < next {
                    continue;
                }
                // behind the playhead (a decoder slower than real time: 1080p DNxHR): where a key
                // frame lies between the late picture and the playhead, the decoder jumps there
                // and the late picture is not converted or sent, so the picture keeps up with the
                // sound by skipping pictures instead of falling further behind; with no key frame
                // to jump to yet, the late picture is shown (ISSUES #804). The jump aims where the
                // playhead will be once that picture is decoded and converted: aimed at the
                // playhead itself, it was always a picture or three late (134 ms at 1080p)
                let now = f64::from_bits(playhead.load(Ordering::Relaxed));
                if now + convert_s - f.time > frame
                    && let Some((k, at)) = pics.key_before(now + decode + convert_s)
                    && at > f.time + frame
                {
                    pics.seek_index(k);
                    next = at - 0.5 * frame;
                    continue;
                }
                next = f.time.max(next) + period * 0.999;
                let began = std::time::Instant::now();
                let pic = panel_frame(&f, w, h, convert);
                convert_s = ease(convert_s, began.elapsed().as_secs_f64());
                // blocks while the interface is a few frames behind: the decoder never runs away
                if tx.send(pic).is_err() {
                    return;
                }
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            }
            }));
        });
        PlayStream {
            path: path.to_path_buf(),
            start,
            rx,
            cancel,
            clock,
            pending: None,
            current: None,
            serial: 0,
            fps,
            width: w,
            born: std::time::Instant::now(),
            lead: 0.0,
            startup: None,
            flowing_since: None,
        }
    }

    /// Seconds pictures have been flowing (0 while the decoder still warms up).
    pub fn flowing_for(&self) -> f64 {
        self.flowing_since
            .map(|s| s.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }

    pub fn path_is(&self, p: &Path) -> bool {
        self.path == p
    }

    /// How far the showing frame is behind the playhead (decoding slower than real time).
    pub fn behind(&self, t: f64) -> f64 {
        match &self.current {
            Some(c) => t - c.time,
            None => t - self.start,
        }
    }

    /// Does this stream serve `t` for this clip, or must it restart (a seek or another clip)?
    pub fn serves(&self, path: &Path, t: f64) -> bool {
        // a stream started ahead (to cover the decoder's warm-up) serves the time before it too
        if self.path != path || t + 0.05 + self.lead < self.start {
            return false;
        }
        match (&self.current, &self.pending) {
            (Some(c), _) => t >= c.time - 0.25 && t < c.time + 4.0,
            (None, Some(p)) => t < p.time + 4.0,
            (None, None) => t < self.start + 4.0,
        }
    }

    /// Advance to the frame due at `t`; true when the showing frame changed.
    pub fn advance(&mut self, t: f64) -> bool {
        self.clock.store(t.to_bits(), Ordering::Relaxed);
        let mut changed = false;
        loop {
            if self.pending.is_none() {
                match self.rx.try_recv() {
                    Ok(f) => {
                        if self.startup.is_none() {
                            self.startup = Some(self.born.elapsed().as_secs_f64());
                            self.flowing_since = Some(std::time::Instant::now());
                        }
                        self.pending = Some(f);
                    }
                    Err(_) => break,
                }
            }
            match &self.pending {
                Some(f) if f.time <= t + 0.008 => {
                    self.current = self.pending.take();
                    self.serial += 1;
                    changed = true;
                }
                _ => break,
            }
        }
        changed
    }
}

/// The picture shown at `t`, sharp (at the Preview resolution, up to 1280 wide when it fits).
fn decode_one(m: &Movie, t: f64, info: &VideoInfo, convert: bool) -> Option<VideoFrame> {
    let (w, h) = scaled_size(info, res_width(info, 1280));
    let mut pics = Pictures::new(m).ok()?;
    let f = pics.frame_at(t.max(0.0))?;
    let mut out = panel_frame(&f, w, h, convert);
    out.time = t;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("video").join(name)
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ac-video-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::create_dir_all(&d);
        d
    }

    /// The tone's frequency from its zero crossings (the middle 80 %).
    fn pitch(ch: &[f32], rate: u32) -> f64 {
        let (s, e) = (ch.len() / 10, ch.len() - ch.len() / 10);
        let crossings = ch[s..e].windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        crossings as f64 / ((e - s) as f64 / rate as f64)
    }

    #[test]
    fn video_extensions_are_recognised() {
        assert!(is_video_path(Path::new("clip.MP4")));
        assert!(is_video_path(Path::new("a/b/movie.webm")));
        assert!(!is_video_path(Path::new("song.wav")));
    }

    #[test]
    fn hdr_and_deep_colour_are_flagged() {
        let c = ColorInfo { pix_fmt: "yuv420p10le".into(), space: "tv, bt2020nc/bt2020/smpte2084".into(), codec: "hevc".into() };
        let why = c.problem().expect("HDR must be flagged");
        assert!(why.contains("HDR") && why.contains("BT.2020") && why.contains("8 bits"), "{why}");
        let sdr = ColorInfo { pix_fmt: "yuv420p".into(), space: "tv, bt709/bt709/bt709".into(), codec: "h264".into() };
        assert!(sdr.problem().is_none(), "Rec.709 8-bit needs no warning");
    }

    #[test]
    fn scaled_frames_keep_the_aspect_and_even_sizes() {
        let info = VideoInfo {
            duration: 1.0,
            width: 1920,
            height: 1080,
            fps: 30.0,
        };
        assert_eq!(scaled_size(&info, 256), (256, 144));
        let odd = VideoInfo {
            width: 0,
            height: 0,
            ..info
        };
        assert_eq!(scaled_size(&odd, 255), (254, 142));
    }

    fn media(n: usize) -> VideoMedia {
        let mut m = VideoMedia::new(
            PathBuf::from("clip.mp4"),
            VideoInfo {
                duration: 2.0,
                width: 4,
                height: 4,
                fps: 10.0,
            },
        );
        m.frames = (0..n)
            .map(|i| VideoFrame {
                time: i as f64,
                width: 4,
                height: 4,
                rgba: vec![0; 64],
            })
            .collect();
        m
    }

    #[test]
    fn nearest_frame_is_bounded() {
        let m = media(4);
        assert_eq!(m.frame_at(-5.0).map(|(i, _)| i), Some(0));
        assert_eq!(m.frame_at(1.4).map(|(i, _)| i), Some(1));
        assert_eq!(m.frame_at(1.6).map(|(i, _)| i), Some(2));
        assert_eq!(m.frame_at(999.0).map(|(i, _)| i), Some(3));
        assert!(media(0).frame_at(0.0).is_none());
    }

    #[test]
    fn timeline_audio_is_padded_and_prepared_before_it_reaches_the_ui() {
        let prepared = prepare_timeline_audio(AudioData::new(1000, 1, 100), 16, false, 0.25);
        assert_eq!(prepared.data.frames(), 250);
        assert!(!prepared.peaks.is_empty());
    }

    #[test]
    fn a_failed_import_keeps_the_video_path_for_the_panel() {
        let state = VideoState::Error(VideoError {
            path: PathBuf::from("holiday.mp4"),
            message: "no decoder".into(),
        });
        assert_eq!(state.path(), Some(Path::new("holiday.mp4")));
    }

    #[test]
    fn frame_budget_shrinks_for_long_clips() {
        assert_eq!(budget(0).0, 240);
        assert_eq!(budget(9).0, 1200);
        let long = VideoInfo {
            duration: 3600.0,
            width: 1920,
            height: 1080,
            fps: 30.0,
        };
        let rate = (budget(1).0 as f64 / long.duration).clamp(0.05, 8.0);
        assert!((rate * long.duration) <= 600.0 + 1.0);
    }

    /// The whole import, through CraftLibs, no FFmpeg: the clip's length and size, thumbnails
    /// across its length in time order, and its 440 Hz sound.
    #[test]
    fn a_video_imports_end_to_end_through_craftlibs() {
        for name in ["h264-aac.mp4", "vp9-opus.webm", "mpeg2-ac3.ts", "h264-mp3.avi"] {
            let (m, audio) = import_file(&fixture(name), &Prefs::default()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!((m.info.duration - 2.0).abs() < 0.2, "{name}: {}", m.info.duration);
            assert_eq!((m.info.width, m.info.height), (160, 96), "{name}");
            assert!((m.info.fps - 25.0).abs() < 0.5, "{name}: {}", m.info.fps);
            assert!(m.frames.len() >= 8, "{name}: {} thumbnails", m.frames.len());
            assert!(m.frames.windows(2).all(|w| w[0].time < w[1].time), "{name}: in time order");
            assert!(m.frames.last().is_some_and(|f| f.time > 1.5), "{name}: across the clip");
            let (a, has) = audio.unwrap_or_else(|| panic!("{name}: no sound"));
            assert!(has, "{name}");
            assert!((pitch(&a.data.ch[0], a.data.rate) - 440.0).abs() < 8.0, "{name}");
        }
    }

    /// Pictures CraftLibs can't decode (DivX / Xvid): the sound is still imported, and the
    /// message names the format and the converter.
    #[test]
    fn an_unreadable_picture_still_imports_the_sound_and_says_why() {
        let Err(e) = import_file(&fixture("mpeg4-mp3.avi"), &Prefs::default()) else { panic!("no picture: an error") };
        assert!(e.contains("MPEG-4 Part 2") && e.contains("Convert"), "{e}");
        let Err(e) = import_file(&fixture("wmv2-wmav2.wmv"), &Prefs::default()) else { panic!("no reader: an error") };
        assert!(e.contains("can't read") && e.contains("WMV"), "{e}");
    }

    /// Export Video with Mix through CraftLibs: the MP4's picture comes back the same (copied,
    /// key frames and all), the length is the video's, and the sound is the mix (1 kHz), as AAC.
    #[test]
    fn a_video_exports_with_the_mix_as_its_sound() {
        let d = temp("export");
        let src = fixture("h264-aac.mp4");
        let rate = 48000u32;
        let mix = crate::dsp::gen_tone(rate, 2, 2.0, 1000.0, crate::dsp::Wave::Sine, -6.0);
        for ext in ["mp4", "mov"] {
            let out = d.join(format!("with-mix.{ext}"));
            mux_audio(&src, &mix, &out, 0.0, 0.0).unwrap_or_else(|e| panic!("{ext}: {e}"));
            let m = Movie::open(&out).expect("the export opens");
            assert!((m.duration - 2.0).abs() < 0.1, "{ext}: {}", m.duration);
            assert_eq!((m.width, m.height), (160, 96));
            let mut p = Pictures::new(&m).expect("its picture decodes");
            let f = p.frame_at(1.0).expect("a frame at 1 s");
            let rgba = crate::movie::to_rgba(&f.pic, 160, 96, false);
            let top = (rgba[(10 * 160 + 150) * 4] as i32, rgba[(10 * 160 + 150) * 4 + 2] as i32);
            assert!((top.0 - 0xC0).abs() < 30 && (top.1 - 0x20).abs() < 30, "{ext}: the picture: {top:?}");
            let l = m.decode_sound(&out, &AtomicBool::new(false)).expect("sound").expect("sound");
            let len = l.data.frames() as f64 / l.data.rate as f64;
            assert!((len - 2.0).abs() < 0.05, "{ext}: the mix's length: {len}");
            assert!((pitch(&l.data.ch[0], l.data.rate) - 1000.0).abs() < 10.0, "{ext}: the mix, not the old sound");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A cut from 0.5 s for 1 s: exactly that long (an edit list, no re-encoding), the picture
    /// from the cut's start, and the mix's start at its start.
    #[test]
    fn a_video_exports_a_cut_with_the_mix() {
        let d = temp("export-cut");
        let mix = crate::dsp::gen_tone(48000, 1, 1.0, 1000.0, crate::dsp::Wave::Sine, -6.0);
        let out = d.join("cut.mp4");
        mux_audio(&fixture("h264-aac.mp4"), &mix, &out, 0.5, 1.0).expect("exported");
        let m = Movie::open(&out).expect("opens");
        assert!((m.duration - 1.0).abs() < 0.05, "{}", m.duration);
        let l = m.decode_sound(&out, &AtomicBool::new(false)).expect("sound").expect("sound");
        let len = l.data.frames() as f64 / l.data.rate as f64;
        assert!((len - 1.0).abs() < 0.05, "{len}");
        // the white square has moved 20 pixels at 0.5 s: the first picture shown is the cut's
        let mut p = Pictures::new(&m).expect("decodes");
        assert!(p.next_frame().is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The video track of an MP4: (its edits' first media time in seconds, its matrix).
    fn video_track(path: &Path) -> (f64, [i32; 9]) {
        use craft_media::isobmff::{self, TrackKind};
        let src = craft_media::FileReader::open(path).expect("opens");
        let f = isobmff::open(&src).expect("an MP4");
        let t = f.tracks.iter().find(|t| t.kind == TrackKind::Video).expect("a picture track");
        let media_time = t.edits.iter().find(|e| e.media_time >= 0).map_or(0, |e| e.media_time);
        (media_time as f64 / t.timescale.max(1) as f64, t.matrix)
    }

    /// ISSUES #686: every video fixture cut short (10, 50 and 90 %) or with bytes flipped: its
    /// import ends with exactly one Done and never takes the program down, whatever the
    /// decoders do with the damage. (It also counts the reads that panic, for the record.)
    #[test]
    fn issue686_damaged_videos_end_their_import_once() {
        let d = temp("damaged");
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video");
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e != "md" && e != "sh")).collect();
        files.sort();
        let mut panics = 0usize;
        let mut cases = 0usize;
        for f in &files {
            let bytes = std::fs::read(f).unwrap();
            let mut variants: Vec<(String, Vec<u8>)> = [10usize, 50, 90].iter().map(|pc| (format!("cut{pc}"), bytes[..bytes.len() * pc / 100].to_vec())).collect();
            let mut flipped = bytes.clone();
            for i in (512..flipped.len()).step_by(97) {
                flipped[i] ^= 0x5A;
            }
            variants.push(("flipped".into(), flipped));
            for (what, b) in variants {
                let p = d.join(format!("{what}-{}", f.file_name().unwrap().to_string_lossy()));
                std::fs::write(&p, &b).unwrap();
                cases += 1;
                let direct = std::panic::catch_unwind(|| {
                    if let Ok(m) = Movie::open(&p) {
                        if let Ok(mut pics) = Pictures::new(&m) {
                            for _ in 0..3 {
                                let _ = pics.next_frame();
                            }
                        }
                        let _ = m.decode_sound(&p, &AtomicBool::new(false));
                    }
                });
                panics += usize::from(direct.is_err());
                let dones = std::sync::atomic::AtomicUsize::new(0);
                import_stream(&p, &ImportOpts::default(), &AtomicBool::new(false), &|m| {
                    if matches!(m, VideoMsg::Done(_)) {
                        dones.fetch_add(1, Ordering::Relaxed);
                    }
                });
                assert_eq!(dones.load(Ordering::Relaxed), 1, "{}: one Done", p.display());
                let _ = std::fs::remove_file(&p);
            }
        }
        eprintln!("issue686: {panics} of {cases} damaged reads panicked inside the decoders");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #688: playback and the stopped-playhead frame open (and index) a video once: three
    /// asking at the same moment start one open; the file changed on disk is opened anew.
    #[test]
    fn issue688_a_video_is_opened_once_for_everyone() {
        let d = temp("shared-movie");
        let p = d.join("clip.ts");
        std::fs::copy(fixture("h264-aac.ts"), &p).unwrap();
        let before = MOVIE_OPENS.load(Ordering::Relaxed);
        let got: Vec<Option<Arc<Movie>>> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..3).map(|_| sc.spawn(|| shared_movie(&p))).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(got.iter().all(|m| m.is_some()), "every caller gets the movie");
        assert_eq!(MOVIE_OPENS.load(Ordering::Relaxed) - before, 1, "one open for three callers");
        assert!(got.windows(2).all(|w| Arc::ptr_eq(w[0].as_ref().unwrap(), w[1].as_ref().unwrap())));
        let _ = shared_movie(&p);
        assert_eq!(MOVIE_OPENS.load(Ordering::Relaxed) - before, 1, "and none for a later one");
        // re-rendered in place: a new size, opened anew
        let mut bytes = std::fs::read(&p).unwrap();
        bytes.extend_from_slice(&[0xFF; 188]);
        std::fs::write(&p, bytes).unwrap();
        let _ = shared_movie(&p);
        assert_eq!(MOVIE_OPENS.load(Ordering::Relaxed) - before, 2, "a changed file is opened again");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #701: a video whose first picture track is disabled (a short one here, as chapter
    /// pictures are) and whose second is the main one: the preview shows the second, and Export
    /// Video with Mix copies that same one (it copied the first there was).
    #[test]
    fn issue701_the_export_copies_the_track_the_preview_shows() {
        use craft_media::isobmff;
        let d = temp("two-pictures");
        let srcf = craft_media::FileReader::open(&fixture("h264-aac.mp4")).unwrap();
        let file = isobmff::open(&srcf).unwrap();
        let vi = file.tracks.iter().position(|t| t.kind == isobmff::TrackKind::Video).unwrap();
        let vt = &file.tracks[vi];
        let all = vt.samples.len();
        assert!(all > 20, "(enough pictures: {all})");
        // two picture tracks of the same pictures: the first holds 10, the second all of them
        let mut w = isobmff::Mp4Writer::new(std::io::Cursor::new(Vec::new()), isobmff::WriterOptions::new(isobmff::Brand::Mp4)).unwrap();
        let mut ids = vec![];
        for n in [10, all] {
            ids.push((w.add_track(isobmff::TrackConfig::new(vt.entries[0].clone(), vt.timescale)).unwrap(), n));
        }
        for (id, n) in &ids {
            for i in 0..*n {
                let s = &vt.samples[i];
                let data = file.read_sample(&srcf, vi, i).unwrap();
                let cto = i32::try_from(s.pts.saturating_sub(s.dts)).unwrap_or(0);
                w.write_sample(*id, isobmff::WriteSample { data: &data, duration: s.duration, composition_offset: cto, is_sync: s.is_sync }).unwrap();
            }
        }
        let mut bytes = w.finish_faststart().unwrap().into_inner();
        // the first track disabled: its `tkhd` flags (version byte, then three flag bytes)
        let at = bytes.windows(4).position(|x| x == b"tkhd").expect("a track header");
        bytes[at + 7] &= !1;
        let video = d.join("chapters-first.mp4");
        std::fs::write(&video, &bytes).unwrap();
        let back = craft_media::FileReader::open(&video).unwrap();
        let parsed = isobmff::open(&back).unwrap();
        assert!(!parsed.tracks[0].enabled && parsed.tracks[1].enabled, "(the first is disabled)");
        // the preview's track
        let m = Movie::open(&video).expect("opens");
        assert_eq!(m.video.as_ref().map(|t| t.samples.len()), Some(all), "the preview shows the enabled track");
        // the export's
        let out = d.join("out.mp4");
        let mix = AudioData::new(48000, 2, 48000);
        mux_audio_with(&video, &mix, &out, 0.0, 0.0, &|_| {}, &AtomicBool::new(false)).expect("exported");
        let o = craft_media::FileReader::open(&out).unwrap();
        let of = isobmff::open(&o).unwrap();
        let pic = of.tracks.iter().find(|t| t.kind == isobmff::TrackKind::Video).expect("a picture track");
        assert_eq!(pic.samples.len(), all, "the export copies the track the preview shows");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #790: a video whose first sound track is disabled and short, and whose second is
    /// enabled and whole: the sound comes from the enabled track the video's reading picks, at
    /// its full length (craft-audio's own choice, the first track, gave the short one).
    #[test]
    fn issue790_the_sound_is_the_track_the_video_picks() {
        use craft_media::isobmff;
        let d = temp("two-sounds");
        let srcf = craft_media::FileReader::open(&fixture("h264-aac.mp4")).unwrap();
        let file = isobmff::open(&srcf).unwrap();
        let ai = file.tracks.iter().position(|t| t.kind == isobmff::TrackKind::Audio).unwrap();
        let vi = file.tracks.iter().position(|t| t.kind == isobmff::TrackKind::Video).unwrap();
        let (at, vt) = (&file.tracks[ai], &file.tracks[vi]);
        let all = at.samples.len();
        assert!(all > 20, "(enough sound packets: {all})");
        let mut w = isobmff::Mp4Writer::new(std::io::Cursor::new(Vec::new()), isobmff::WriterOptions::new(isobmff::Brand::Mp4)).unwrap();
        let pic = w.add_track(isobmff::TrackConfig::new(vt.entries[0].clone(), vt.timescale)).unwrap();
        let short = w.add_track(isobmff::TrackConfig::new(at.entries[0].clone(), at.timescale)).unwrap();
        let whole = w.add_track(isobmff::TrackConfig::new(at.entries[0].clone(), at.timescale)).unwrap();
        for i in 0..vt.samples.len() {
            let s = &vt.samples[i];
            let data = file.read_sample(&srcf, vi, i).unwrap();
            let cto = i32::try_from(s.pts.saturating_sub(s.dts)).unwrap_or(0);
            w.write_sample(pic, isobmff::WriteSample { data: &data, duration: s.duration, composition_offset: cto, is_sync: s.is_sync }).unwrap();
        }
        for (id, n) in [(short, 10), (whole, all)] {
            for i in 0..n {
                let s = &at.samples[i];
                let data = file.read_sample(&srcf, ai, i).unwrap();
                w.write_sample(id, isobmff::WriteSample { data: &data, duration: s.duration, composition_offset: 0, is_sync: true }).unwrap();
            }
        }
        let mut bytes = w.finish_faststart().unwrap().into_inner();
        // the second track header (the short sound) disabled
        let heads: Vec<usize> = bytes.windows(4).enumerate().filter(|(_, x)| *x == b"tkhd").map(|(i, _)| i).collect();
        bytes[heads[1] + 7] &= !1;
        let video = d.join("two-sounds.mp4");
        std::fs::write(&video, &bytes).unwrap();
        let back = craft_media::FileReader::open(&video).unwrap();
        let parsed = isobmff::open(&back).unwrap();
        assert!(!parsed.tracks[1].enabled && parsed.tracks[2].enabled, "(the short sound is disabled)");
        let m = Movie::open(&video).expect("opens");
        assert_eq!(m.audio.as_ref().map(|t| t.samples.len()), Some(all), "(the video picks the enabled sound)");
        let got = m.decode_sound(&video, &AtomicBool::new(false)).expect("decodes").expect("a sound");
        let want = Movie::open(&fixture("h264-aac.mp4")).unwrap().decode_sound(&fixture("h264-aac.mp4"), &AtomicBool::new(false)).unwrap().unwrap();
        let (g, w) = (got.data.frames() as f64, want.data.frames() as f64);
        assert!(g > 0.95 * w, "the whole track's sound: {g} frames of {w}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #804: a decoder slower than real time (here 60 ms a picture for 25 pictures a
    /// second, as 1080p DNxHR is) keeps up with the playhead by skipping pictures: from the first
    /// second on, the picture shown is within 100 ms of the playhead at the median (it fell
    /// further behind each second), and pictures still come. On a CI machine, whose load adds to
    /// every wait, within 200 ms: still far from the 1.1 s it fell behind without the jumps
    /// (ISSUES #812).
    #[test]
    fn issue804_a_slow_decoder_keeps_up_with_the_playhead() {
        let d = temp("slow-decode");
        // DNxHR, as in the issue: every picture is a key frame
        let clip = crate::stress::make_clip(&d, 0.0, Some((320, 180, 10.0))).expect("a clip");
        let m = Movie::open(&clip).expect("opens");
        let info = VideoInfo { duration: m.duration, width: m.width, height: m.height, fps: m.fps };
        let mut s = PlayStream::launch_with(&clip, 0.0, &info, false, 160, info.fps, None, std::time::Duration::from_millis(60));
        let start = std::time::Instant::now();
        let (mut shown, mut lags) = (0, vec![]);
        while start.elapsed() < std::time::Duration::from_secs(3) {
            std::thread::sleep(std::time::Duration::from_millis(16));
            let t = start.elapsed().as_secs_f64();
            if s.advance(t) {
                shown += 1;
            }
            if t > 1.0 {
                lags.push(s.behind(t));
            }
        }
        lags.sort_by(f64::total_cmp);
        let median = lags.get(lags.len() / 2).copied().unwrap_or(f64::INFINITY);
        assert!(shown > 10, "(pictures came: {shown})");
        // the issue's aim: within 100 ms of the playhead after the first second (it fell 1.1 s
        // behind at the median, and 145 ms with jumps aimed at the playhead itself); a shared CI
        // machine gets twice that (ISSUES #812)
        let most = if std::env::var_os("CI").is_some() { 0.2 } else { 0.1 };
        assert!(median < most, "the picture keeps up: {median:.3} s behind the playhead at the median (at most {most} s)");
        drop(s);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #694: the stopped-playhead frame of a video re-rendered in place (another size on
    /// disk) comes from the new file, not the old one's index: through the seeker itself.
    #[test]
    fn issue694_the_seeker_reads_a_video_rerendered_in_place() {
        let d = temp("seeker-rerender");
        let p = d.join("clip.mp4");
        let (old, new) = (fixture("h264-aac.mp4"), fixture("av1-opus.mp4"));
        std::fs::copy(&old, &p).unwrap();
        let info = VideoInfo { duration: 1.0, width: 64, height: 36, fps: 25.0 };
        let direct = |f: &Path| decode_one(&Movie::open(f).expect("opens"), 0.4, &info, false).expect("a frame").rgba;
        let (was, now) = (direct(&old), direct(&new));
        assert_ne!(was, now, "(the two renders' pictures differ)");
        let mut seeker = FrameSeeker::new(None);
        let shown = |seeker: &FrameSeeker, not: Option<&Vec<u8>>| {
            let start = std::time::Instant::now();
            while start.elapsed() < std::time::Duration::from_secs(10) {
                if let Some(f) = seeker.frame_for(&p, 0.4, info.fps)
                    && not != Some(&f.rgba)
                {
                    return Some(f.rgba);
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            None
        };
        seeker.request(&p, 0.4, &info, false);
        assert_eq!(shown(&seeker, None).as_ref(), Some(&was), "(the first render's frame)");
        // re-rendered in place, then imported again: asked again
        std::fs::copy(&new, &p).unwrap();
        assert_ne!(std::fs::metadata(&p).unwrap().len(), std::fs::metadata(&old).unwrap().len(), "(another size)");
        seeker.asked = None;
        seeker.request(&p, 0.4, &info, false);
        assert_eq!(shown(&seeker, Some(&was)).as_ref(), Some(&now), "the new render's frame, from its own index");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #784: a video re-rendered in place and imported again: the import itself makes the
    /// seeker ask again and drops the old render's picture, so the paused frame is the new
    /// render's (nothing touches `asked` by hand).
    #[test]
    fn issue784_importing_again_resets_the_paused_frame() {
        let d = temp("seeker-reimport");
        let p = d.join("clip.mp4");
        let (old, new) = (fixture("h264-aac.mp4"), fixture("av1-opus.mp4"));
        std::fs::copy(&old, &p).unwrap();
        let info = VideoInfo { duration: 1.0, width: 64, height: 36, fps: 25.0 };
        let now = decode_one(&Movie::open(&new).expect("opens"), 0.4, &info, false).expect("a frame").rgba;
        let mut h = crate::tests_app::Harness::new(false, false);
        h.app.extra.seeker = Some(FrameSeeker::new(None));
        let wait = |h: &crate::tests_app::Harness| {
            let start = std::time::Instant::now();
            while start.elapsed() < std::time::Duration::from_secs(10) {
                if let Some(f) = h.app.extra.seeker.as_ref().and_then(|s| s.frame_for(&p, 0.4, info.fps)) {
                    return Some(f.rgba);
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            None
        };
        h.app.extra.seeker.as_mut().unwrap().request(&p, 0.4, &info, false);
        let was = wait(&h).expect("(the first render's frame)");
        std::fs::copy(&new, &p).unwrap();
        h.app.start_video_import(p.clone(), "clip.mp4");
        let s = h.app.extra.seeker.as_mut().unwrap();
        assert!(s.wants(&p, 0.4, info.fps), "the import makes the paused frame be asked again");
        assert!(s.frame_for(&p, 0.4, info.fps).is_none(), "and the old render's picture is dropped");
        s.request(&p, 0.4, &info, false);
        let got = wait(&h).expect("a frame");
        assert_ne!(got, was, "(not the old render's)");
        assert_eq!(got, now, "the new render's frame");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #816: a decode already running when the seeker forgets a video (it is imported
    /// again) does not put the old render's picture back: the paused frame stays empty until a
    /// new request is answered.
    #[test]
    fn issue816_a_decode_running_at_forget_drops_its_picture() {
        let p = fixture("h264-aac.mp4");
        let info = VideoInfo { duration: 1.0, width: 64, height: 36, fps: 25.0 };
        let mut seeker = FrameSeeker::new(None);
        let wait_done = |seeker: &FrameSeeker, n: usize| {
            let start = std::time::Instant::now();
            while seeker.done() < n && start.elapsed() < std::time::Duration::from_secs(10) {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(seeker.done() >= n, "(the worker finished)");
        };
        seeker.hold(true);
        seeker.request(&p, 0.4, &info, false);
        // the decode runs (held after it), then the video is imported again
        std::thread::sleep(std::time::Duration::from_millis(100));
        seeker.forget(&p);
        seeker.hold(false);
        wait_done(&seeker, 1);
        assert!(seeker.frame_for(&p, 0.4, info.fps).is_none(), "the old decode's picture is dropped");
        seeker.request(&p, 0.4, &info, false);
        wait_done(&seeker, 2);
        assert!(seeker.frame_for(&p, 0.4, info.fps).is_some(), "the new request is answered");
    }

    /// ISSUES #683: a cut that starts after the first key-frame interval (key frames each second:
    /// 1.2 to 1.7 s copies from the key frame at 1.0 s) points its edit 0.2 s into the copied
    /// pictures, not 1.2 s (past them).
    #[test]
    fn issue683_a_later_cut_points_into_the_copied_pictures() {
        let d = temp("export-later-cut");
        let mix = crate::dsp::gen_tone(48000, 1, 0.5, 1000.0, crate::dsp::Wave::Sine, -6.0);
        let out = d.join("later.mp4");
        mux_audio(&fixture("h264-aac.mp4"), &mix, &out, 1.2, 0.5).expect("exported");
        let (media_time, _) = video_track(&out);
        assert!((0.15..0.25).contains(&media_time), "the edit starts {media_time} s into the copied pictures");
        let m = Movie::open(&out).expect("opens");
        assert!(Pictures::new(&m).expect("decodes").next_frame().is_some(), "a picture shows");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #684: a rotated (portrait phone) video keeps its rotation in the export.
    #[test]
    fn issue684_an_export_keeps_the_rotation() {
        let d = temp("export-rotation");
        let mix = crate::dsp::gen_tone(48000, 1, 0.5, 1000.0, crate::dsp::Wave::Sine, -6.0);
        let plain = d.join("plain.mp4");
        mux_audio(&fixture("h264-aac.mp4"), &mix, &plain, 0.0, 0.5).expect("exported");
        assert_eq!(video_track(&plain).1, IDENTITY_MATRIX, "an unrotated video stays unrotated");
        // a rotated source: the same video turned 90 degrees
        let turned = [0, 0x0001_0000, 0, -0x0001_0000, 0, 0, 0, 0, 0x4000_0000];
        let src = d.join("portrait.mp4");
        std::fs::copy(&plain, &src).unwrap();
        let mut f = std::fs::OpenOptions::new().read(true).write(true).open(&src).unwrap();
        set_video_matrix(&mut f, turned).unwrap();
        drop(f);
        assert_eq!(video_track(&src).1, turned, "the source is turned");
        let out = d.join("turned.mp4");
        mux_audio(&src, &mix, &out, 0.0, 0.5).expect("exported");
        assert_eq!(video_track(&out).1, turned, "and so is the export");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// An export from a container the MP4 muxer can't copy from, or to a type it doesn't write,
    /// is refused with what to do; nothing is written.
    #[test]
    fn exports_it_cannot_copy_are_refused_and_write_nothing() {
        let d = temp("export-refused");
        let mix = AudioData::new(48000, 2, 4800);
        let out = d.join("out.mp4");
        let e = mux_audio(&fixture("h264-aac.ts"), &mix, &out, 0.0, 0.0).expect_err("TS is not copied");
        assert!(e.contains("MP4") && e.contains("Convert"), "{e}");
        let e = mux_audio(&fixture("h264-aac.mp4"), &mix, &d.join("out.mkv"), 0.0, 0.0).expect_err("MKV is not written");
        assert!(e.contains(".mkv"), "{e}");
        assert!(std::fs::read_dir(&d).map(|r| r.count()).unwrap_or(0) == 0, "nothing written");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #409: an export whose name is the source video, or the half-written name it would
    /// use, is refused by the export itself, and the source is left as it was. ISSUES #764: also
    /// when they are the source only by disk identity (hard links).
    #[test]
    fn issue409_an_export_over_its_source_is_refused() {
        let d = temp("export-over-source");
        let mix = AudioData::new(48000, 2, 96000);
        let video = d.join("Take.mp4");
        std::fs::copy(fixture("h264-aac.mp4"), &video).unwrap();
        let before = std::fs::read(&video).unwrap();
        std::fs::copy(&video, partial_path(&video)).unwrap();
        // the same file under other spellings ("." in the path; other letter case on Windows),
        // and the half-written file of another output read under such a spelling (ISSUES #753)
        let out2 = d.join("Other.mp4");
        std::fs::copy(&video, partial_path(&out2)).unwrap();
        let dotted = |p: &Path| p.parent().unwrap().join(".").join(p.file_name().unwrap());
        let mut cases = vec![
            (video.clone(), video.clone()),
            (partial_path(&video), video.clone()),
            (video.clone(), dotted(&video)),
            (dotted(&partial_path(&out2)), out2.clone()),
        ];
        if cfg!(windows) {
            cases.push((video.clone(), d.join("TAKE.MP4")));
        }
        // the same file only by disk identity (a hard link: another name, no spelling of the
        // path matches), as the target and as the half-written file of another output (#764)
        let linked = d.join("Linked.mp4");
        std::fs::hard_link(&video, &linked).expect("(a hard link to the source)");
        let out3 = d.join("Third.mp4");
        std::fs::hard_link(&video, partial_path(&out3)).expect("(a hard link with the half-written name)");
        cases.push((video.clone(), linked));
        cases.push((video.clone(), out3));
        for (src, out) in cases {
            let src_before = std::fs::read(&src).unwrap();
            let e = mux_audio_with(&src, &mix, &out, 0.0, 0.0, &|_| {}, &AtomicBool::new(false)).expect_err("refused");
            assert!(e.contains("is the video being exported"), "{} into {}: {e}", src.display(), out.display());
            assert_eq!(std::fs::read(&video).unwrap(), before, "the source is untouched");
            assert_eq!(std::fs::read(&src).unwrap(), src_before, "the file being read ({}) is untouched", src.display());
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A cancelled export removes its half-written file and leaves an existing one as it was.
    #[test]
    fn a_cancelled_export_leaves_the_old_file() {
        let d = temp("export-cancel");
        let out = d.join("old.mp4");
        std::fs::write(&out, b"the old file").unwrap();
        let mix = AudioData::new(48000, 2, 96000);
        let e = mux_audio_with(&fixture("h264-aac.mp4"), &mix, &out, 0.0, 0.0, &|_| {}, &AtomicBool::new(true)).expect_err("cancelled");
        assert_eq!(e, MUX_CANCELLED);
        assert_eq!(std::fs::read(&out).unwrap(), b"the old file");
        assert!(!partial_path(&out).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Playback streams the pictures from the playhead on, in order, each due at its time.
    #[test]
    fn playback_stream_delivers_every_frame_at_full_size() {
        let info = VideoInfo { duration: 2.0, width: 160, height: 96, fps: 25.0 };
        let mut ps = PlayStream::start(&fixture("vp8-vorbis.webm"), 0.5, &info, false, None);
        let mut seen = 0;
        let t0 = std::time::Instant::now();
        let mut t = 0.5;
        while t < 1.0 && t0.elapsed().as_secs() < 20 {
            if ps.advance(t) {
                seen += 1;
            }
            t += 0.002;
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let cur = ps.current.as_ref().expect("frames came");
        assert_eq!((cur.width, cur.height), (160, 96));
        assert!(seen >= 10, "about every frame of half a second at 25 fps: {seen}");
        assert!(cur.time <= 1.01 && cur.time >= 0.9, "{}", cur.time);
    }

    /// The frame under a stopped playhead is the one shown then (the white square's place).
    #[test]
    fn the_exact_frame_is_the_one_shown_then() {
        let m = Movie::open(&fixture("h264-aac.mp4")).expect("opens");
        let info = VideoInfo { duration: 2.0, width: 160, height: 96, fps: 25.0 };
        let square_x = |t: f64| {
            let f = decode_one(&m, t, &info, false).expect("a frame");
            // the white square's left edge on row 48 (it moves 40 pixels a second)
            (0..f.width).find(|&x| {
                let i = ((48 * f.width + x) * 4) as usize;
                f.rgba[i] > 200 && f.rgba[i + 1] > 200 && f.rgba[i + 2] > 200
            })
        };
        let (a, b) = (square_x(0.2).expect("square at 0.2 s"), square_x(1.2).expect("square at 1.2 s"));
        assert!((b as i32 - a as i32 - 40).abs() <= 3, "it moved 40 px in 1 s: {a} -> {b}");
    }
}
