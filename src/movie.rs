//! Videos read through CraftLibs (task 1 of docs/CRAFT-LIBS.md, replacing the bundled FFmpeg):
//! craft-media's demuxers (MP4/MOV/3GP, Matroska/WebM, AVI, MPEG-TS/PS, Ogg) give each track a
//! table of samples, craft-video's decoders turn the picture packets into frames, and
//! craft-audio decodes the sound. A format CraftLibs can't read (ASF/WMV/WMA, FLV, AMR; DivX,
//! WMV or H.263 pictures; DTS, WMA or AMR sound) is named, so the person can be offered the
//! converter (`converter.rs`).

use crate::audio::AudioData;
use craft_media::{ByteSource, CodecId, CodecParams, FileReader};
use std::collections::VecDeque;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Why a file could not be opened: a format CraftLibs has no reader for (the converter can
/// help), or something wrong with the file itself.
#[derive(Clone, Debug, PartialEq)]
pub enum MovieError {
    /// The container, picture or sound format, named for the person ("WMV", "DTS sound").
    Unsupported(String),
    /// The file could not be read (damaged, cut short, not a video).
    Failed(String),
}

impl std::fmt::Display for MovieError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MovieError::Unsupported(what) => write!(f, "AudioCraft can't read {what}"),
            MovieError::Failed(why) => write!(f, "{why}"),
        }
    }
}

/// One stored sample (a picture or a sound packet), in the file's decode order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// When it is shown, in seconds from the start of the file.
    pub pts: f64,
    /// Decoding can start here.
    pub key: bool,
}

/// One track: what its decoder needs, its samples, and its index in the container.
#[derive(Clone, Debug)]
pub struct Track {
    pub index: usize,
    pub params: CodecParams,
    pub samples: Vec<Sample>,
}

enum Store {
    Mp4(Box<craft_media::isobmff::Mp4File>),
    Mkv(Box<craft_media::matroska::MkvFile>),
    Avi(Box<craft_media::avi::AviFile>),
    Ts(Box<craft_media::mpegts::File>),
    Ogg(Box<craft_media::ogg::OggFile>),
}

/// An open video: its tracks, length, picture size and frame rate.
pub struct Movie {
    src: Arc<FileReader>,
    store: Store,
    /// The first picture track AudioCraft can decode.
    pub video: Option<Track>,
    /// The first sound track AudioCraft can decode.
    pub audio: Option<Track>,
    /// A picture track it can't decode, by codec name, when there is no other.
    pub unreadable_video: Option<String>,
    /// A sound track it can't decode, by codec name, when there is no other.
    pub unreadable_audio: Option<String>,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
}

/// The longest video kept (as `video::MAX_VIDEO_SECONDS`).
const MAX_SECONDS: f64 = 48.0 * 3600.0;

/// The container in the first bytes of a file, or the name of one CraftLibs can't read.
fn sniff(head: &[u8]) -> Result<&'static str, MovieError> {
    let at = |i: usize, s: &[u8]| head.get(i..i + s.len()) == Some(s);
    if [b"ftyp", b"moov", b"mdat", b"wide", b"free", b"skip", b"pnot"].iter().any(|b| at(4, *b)) {
        return Ok(if at(8, b"qt  ") { "QuickTime" } else { "MP4" });
    }
    if at(0, &[0x1A, 0x45, 0xDF, 0xA3]) {
        // WebM says so in its DocType, near the start
        let webm = head.windows(4).take(64).any(|w| w == b"webm");
        return Ok(if webm { "WebM" } else { "Matroska" });
    }
    if craft_media::avi::sniff(head) {
        return Ok("AVI");
    }
    if craft_media::ogg::sniff(head) {
        return Ok("Ogg");
    }
    if let Some(f) = craft_media::mpegts::sniff(head) {
        return Ok(match f {
            craft_media::mpegts::Format::Ps { .. } => "MPEG-PS",
            craft_media::mpegts::Format::Ts { .. } => "MPEG-TS",
        });
    }
    if at(0, &[0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11]) {
        return Err(MovieError::Unsupported("WMV / WMA (ASF) files".into()));
    }
    if at(0, b"FLV") {
        return Err(MovieError::Unsupported("FLV (Flash Video) files".into()));
    }
    if at(0, b"#!AMR") {
        return Err(MovieError::Unsupported("AMR sound files".into()));
    }
    if at(0, b"RIFF") && at(8, b"WAVE") || at(0, b"FORM") || at(0, b"fLaC") || at(0, b"ID3") {
        return Err(MovieError::Failed("This is a sound file, not a video: open it as audio.".into()));
    }
    Err(MovieError::Failed("This file is not a video AudioCraft knows (no MP4, MOV, MKV, WebM, AVI, MPEG or Ogg header).".into()))
}

/// A codec's name for messages ("DTS sound", "MPEG-4 Part 2 (DivX / Xvid) pictures"), from the
/// codec, its four-character code or the container's own name for it (`raw`: Matroska's
/// `A_DTS`, an MPEG stream's codec).
pub fn codec_name(p: &CodecParams, video: bool, raw: &str) -> String {
    let what = if video { "pictures" } else { "sound" };
    let tag = p.tag.map(|t| String::from_utf8_lossy(&t).to_ascii_lowercase()).unwrap_or_default();
    let raw = raw.to_ascii_uppercase();
    let has = |s: &str| raw.contains(s);
    if p.codec == CodecId::Mpeg4Video || ["xvid", "divx", "dx50", "fmp4", "mp4v"].contains(&tag.as_str()) || has("MPEG4/ISO/ASP") || has("MPEG-4 PART 2") {
        return "MPEG-4 Part 2 (DivX / Xvid) pictures".into();
    }
    if tag.starts_with("dts") || has("DTS") {
        return "DTS sound".into();
    }
    if tag == "samr" || tag == "sawb" || has("AMR") {
        return "AMR sound".into();
    }
    if tag.starts_with("wmv") || tag == "wvc1" || has("VC1") || has("WMV") {
        return "WMV / VC-1 pictures".into();
    }
    if tag.starts_with("wma") || has("WMA") {
        return "WMA sound".into();
    }
    if tag.contains("263") || has("H263") || has("H.263") {
        return "H.263 pictures".into();
    }
    if has("TRUEHD") || tag == "mlpa" {
        return "Dolby TrueHD sound".into();
    }
    if p.codec != CodecId::Unknown {
        return format!("{} {what}", p.codec.name());
    }
    if !tag.trim().is_empty() {
        return format!("{what} in the '{}' format", tag.trim());
    }
    if !raw.is_empty() {
        return format!("{what} in the {raw} format");
    }
    format!("{what} in a format it doesn't know")
}

/// Seconds `v` of `scale` per second, or 0 for a broken scale.
fn secs(v: i64, scale: f64) -> f64 {
    if scale > 0.0 { v as f64 / scale } else { 0.0 }
}

/// The order an MP4's tracks are looked at: the enabled ones first (a disabled track, such as
/// chapter pictures before the main one, was shown and exported instead; ISSUES #701).
fn mp4_track_order(file: &craft_media::isobmff::Mp4File) -> Vec<usize> {
    let mut order: Vec<usize> = (0..file.tracks.len()).collect();
    order.sort_by_key(|i| !file.tracks[*i].enabled);
    order
}

/// An MP4 track's codec parameters, with the picture size from its header when they lack one.
fn mp4_params(t: &craft_media::isobmff::Track) -> CodecParams {
    let params = t.codec_params();
    if t.kind == craft_media::isobmff::TrackKind::Video && params.width.is_none() {
        params.with_size(t.width, t.height)
    } else {
        params
    }
}

/// The picture track of an MP4 that the preview shows and Export Video with Mix copies: the
/// first one CraftLibs decodes, enabled tracks first, or else the first picture track in that
/// order (a picture copied needs no decoding). The export took the first picture track there
/// was (ISSUES #701).
pub fn mp4_picture_track(file: &craft_media::isobmff::Mp4File) -> Option<usize> {
    let pictures: Vec<usize> =
        mp4_track_order(file).into_iter().filter(|i| file.tracks[*i].kind == craft_media::isobmff::TrackKind::Video).collect();
    pictures.iter().copied().find(|i| picture_decodable(&mp4_params(&file.tracks[*i]))).or(pictures.first().copied())
}

/// Whether CraftLibs can decode these pictures: Theora through its own decoder, the rest
/// through craft-video's `TrackDecoder`.
fn picture_decodable(p: &CodecParams) -> bool {
    p.codec == CodecId::Theora || craft_video::TrackDecoder::new(p).is_ok()
}

/// Whether CraftLibs can decode this sound (`first`: its first packets).
fn sound_decodable(p: &CodecParams, first: &[Vec<u8>]) -> bool {
    let look: Vec<&[u8]> = first.iter().map(Vec::as_slice).collect();
    craft_audio::TrackDecoder::new(p, &look).is_ok()
}

impl Movie {
    /// Open `path` and index its tracks.
    pub fn open(path: &Path) -> Result<Movie, MovieError> {
        let fail = |e: String| MovieError::Failed(e);
        let src = Arc::new(FileReader::open(path).map_err(|e| fail(format!("Could not open the file: {e}")))?);
        let mut head = vec![0u8; (src.len() as usize).min(4096)];
        src.read_at(0, &mut head).map_err(|e| fail(format!("Could not read the file: {e}")))?;
        let container = sniff(&head)?;
        let mut m = match container {
            "MP4" | "QuickTime" => Self::open_mp4(src, container)?,
            "Matroska" | "WebM" => Self::open_mkv(src, container)?,
            "AVI" => Self::open_avi(src)?,
            "Ogg" => Self::open_ogg(src)?,
            _ => Self::open_ts(src, container)?,
        };
        m.finish();
        if m.video.is_none() && m.audio.is_none() {
            return Err(match (&m.unreadable_video, &m.unreadable_audio) {
                (Some(v), _) => MovieError::Unsupported(v.clone()),
                (None, Some(a)) => MovieError::Unsupported(a.clone()),
                _ => fail("The file has no picture or sound AudioCraft can read.".into()),
            });
        }
        Ok(m)
    }

    fn empty(src: Arc<FileReader>, store: Store) -> Movie {
        Movie {
            src,
            store,
            video: None,
            audio: None,
            unreadable_video: None,
            unreadable_audio: None,
            duration: 0.0,
            width: 0,
            height: 0,
            fps: 0.0,
        }
    }

    /// Keeps `t` as the picture or sound track when it is the first one CraftLibs decodes; else
    /// notes the codec it can't.
    fn offer(&mut self, video: bool, t: Track, raw: &str) {
        if video {
            if self.video.is_some() {
                return;
            }
            if picture_decodable(&t.params) {
                self.video = Some(t);
            } else if self.unreadable_video.is_none() {
                self.unreadable_video = Some(codec_name(&t.params, true, raw));
            }
        } else {
            if self.audio.is_some() {
                return;
            }
            let first: Vec<Vec<u8>> = (0..t.samples.len().min(8)).filter_map(|i| self.read_raw(false, t.index, i).ok()).collect();
            if sound_decodable(&t.params, &first) {
                self.audio = Some(t);
            } else if self.unreadable_audio.is_none() {
                self.unreadable_audio = Some(codec_name(&t.params, false, raw));
            }
        }
    }

    fn open_mp4(src: Arc<FileReader>, container: &'static str) -> Result<Movie, MovieError> {
        use craft_media::isobmff::{self, TrackKind};
        let file = isobmff::open(&*src).map_err(|e| MovieError::Failed(format!("The {container} file could not be read: {e}")))?;
        room_for_samples(file.tracks.iter().map(|t| t.samples.len()).sum())?;
        let duration = secs(file.duration as i64, file.timescale as f64);
        // enabled tracks first, as `mp4_picture_track` (the export) takes them (ISSUES #701)
        let tracks: Vec<(bool, Track, String)> = mp4_track_order(&file)
            .into_iter()
            .map(|i| (i, &file.tracks[i]))
            .filter(|(_, t)| matches!(t.kind, TrackKind::Video | TrackKind::Audio))
            .map(|(i, t)| {
                // a leading media edit (the encoder's delay) moves the pictures back to 0
                let shift = edit_shift(t.edits.iter().map(|e| e.media_time), t.samples.iter().map(|s| s.pts));
                let scale = t.timescale as f64;
                let samples = t.samples.iter().map(|s| Sample { pts: secs(s.pts.saturating_sub(shift), scale), key: s.is_sync }).collect();
                (t.kind == TrackKind::Video, Track { index: i, params: mp4_params(t), samples }, String::new())
            })
            .collect();
        let mut m = Self::empty(src, Store::Mp4(Box::new(file)));
        m.duration = duration;
        for (v, t, raw) in tracks {
            m.offer(v, t, &raw);
        }
        Ok(m)
    }

    fn open_mkv(src: Arc<FileReader>, container: &'static str) -> Result<Movie, MovieError> {
        use craft_media::matroska::{self, TrackKind};
        let file = matroska::open(&*src).map_err(|e| MovieError::Failed(format!("The {container} file could not be read: {e}")))?;
        room_for_samples(file.tracks.iter().map(|t| t.samples.len()).sum())?;
        let duration = file.duration_ns().map(|ns| ns as f64 / 1e9).unwrap_or(0.0);
        let tracks: Vec<(bool, Track, String)> = file
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| matches!(t.kind, TrackKind::Video | TrackKind::Audio))
            .map(|(i, t)| {
                let samples = t.samples.iter().map(|s| Sample { pts: t.ticks_to_ns(s.pts) as f64 / 1e9, key: s.keyframe }).collect();
                let mut params = t.codec_params();
                // MPEG-1/2 video in Matroska: its sequence header is the codec private data
                if params.codec == CodecId::Unknown && (t.codec_id.starts_with("V_MPEG2") || t.codec_id.starts_with("V_MPEG1")) {
                    params = CodecParams::new(CodecId::Mpeg2Video).with_extradata(t.codec_private.clone());
                }
                if let Some(v) = &t.video
                    && params.width.is_none()
                {
                    params = params.with_size(v.pixel_width, v.pixel_height);
                }
                (t.kind == TrackKind::Video, Track { index: i, params, samples }, t.codec_id.clone())
            })
            .collect();
        let mut m = Self::empty(src, Store::Mkv(Box::new(file)));
        m.duration = duration;
        for (v, t, raw) in tracks {
            m.offer(v, t, &raw);
        }
        Ok(m)
    }

    fn open_avi(src: Arc<FileReader>) -> Result<Movie, MovieError> {
        use craft_media::avi::{self, StreamKind};
        let file = avi::open(&*src).map_err(|e| MovieError::Failed(format!("The AVI file could not be read: {e}")))?;
        let tracks: Vec<(bool, Track, f64)> = file
            .streams
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s.kind, StreamKind::Video | StreamKind::Audio))
            .map(|(i, s)| {
                let video = s.kind == StreamKind::Video;
                let step = if s.rate > 0 { s.scale as f64 / s.rate as f64 } else { 0.04 };
                let start = s.start as f64 * step;
                let samples: Vec<Sample> = if video {
                    s.chunks.iter().enumerate().map(|(k, c)| Sample { pts: start + k as f64 * step, key: c.key || !s.keyframes_known }).collect()
                } else {
                    s.chunks.iter().map(|_| Sample { pts: 0.0, key: true }).collect()
                };
                let mut params = s.codec_params();
                if let Some(b) = &s.video
                    && params.width.is_none()
                {
                    params = params.with_size(b.width.unsigned_abs(), b.height.unsigned_abs());
                }
                let length = if video { s.length as f64 * step } else { 0.0 };
                (video, Track { index: i, params, samples }, length)
            })
            .collect();
        let mut m = Self::empty(src, Store::Avi(Box::new(file)));
        for (v, t, len) in tracks {
            m.duration = m.duration.max(len);
            let raw = String::from_utf8_lossy(&t.params.tag.unwrap_or_default()).to_string();
            m.offer(v, t, &raw);
        }
        Ok(m)
    }

    fn open_ts(src: Arc<FileReader>, container: &'static str) -> Result<Movie, MovieError> {
        use craft_media::mpegts::{self, Kind};
        let file = mpegts::open(&*src).map_err(|e| MovieError::Failed(format!("The {container} file could not be read: {e}")))?;
        // the file's first timestamp is 0
        let first = file.streams.iter().filter_map(|s| s.pts_range()).map(|r| r.0).min().unwrap_or(0);
        let last = file.streams.iter().filter_map(|s| s.pts_range()).map(|r| r.1).max().unwrap_or(first);
        let tracks: Vec<(bool, Track, String)> = file
            .streams
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s.kind(), Kind::Video | Kind::Audio))
            .map(|(i, s)| {
                let mut at = 0.0;
                let samples = s
                    .units
                    .iter()
                    .map(|u| {
                        // a unit with no timestamp follows the one before
                        if let Some(p) = u.pts.or(u.dts) {
                            at = secs(p - first, 90_000.0);
                        }
                        Sample { pts: at, key: u.key }
                    })
                    .collect();
                (s.kind() == Kind::Video, Track { index: i, params: s.codec_params(), samples }, s.codec.name())
            })
            .collect();
        let mut m = Self::empty(src, Store::Ts(Box::new(file)));
        m.duration = secs(last - first, 90_000.0);
        for (v, t, raw) in tracks {
            m.offer(v, t, &raw);
        }
        Ok(m)
    }

    fn open_ogg(src: Arc<FileReader>) -> Result<Movie, MovieError> {
        use craft_media::ogg::{self, Codec};
        let file = ogg::open(&*src).map_err(|e| MovieError::Failed(format!("The Ogg file could not be read: {e}")))?;
        let tracks: Vec<(bool, Track)> = file
            .streams
            .iter()
            .enumerate()
            .filter(|(_, s)| s.codec == Codec::Theora || s.codec.codec_id().is_audio())
            .map(|(i, s)| {
                let video = s.codec == Codec::Theora;
                let fps = s.headers.first().map(|h| theora_fps(h)).unwrap_or(25.0);
                let samples = s
                    .packets
                    .iter()
                    .enumerate()
                    // a Theora packet with the top data bit clear is an intra frame; an empty one (a
                    // repeated frame) is none (ISSUES #693: its [0, 0] prefix made it one)
                    .map(|(k, p)| Sample { pts: if video { k as f64 / fps } else { 0.0 }, key: !video || theora_key(p.size, p.prefix[0]) })
                    .collect();
                let mut params = s.codec_params();
                if video
                    && let Some(h) = s.headers.first()
                {
                    let (w, h) = theora_size(h);
                    params = params.with_size(w, h);
                }
                (video, Track { index: i, params, samples })
            })
            .collect();
        let mut m = Self::empty(src, Store::Ogg(Box::new(file)));
        for (v, t) in tracks {
            m.offer(v, t, "");
        }
        Ok(m)
    }

    /// Length, picture size and frame rate from what was read.
    fn finish(&mut self) {
        // the picture times sorted, and the steps between them: asked for first (a file stating
        // tens of millions of pictures; ISSUES #691); without the room the rate stays 25
        let n = self.video.as_ref().map_or(0, |v| v.samples.len());
        let room = crate::audio::ensure_room((n as u64).saturating_mul(16)).is_ok();
        if let Some(v) = &self.video {
            self.width = v.params.width.unwrap_or(0);
            self.height = v.params.height.unwrap_or(0);
        }
        if let Some(v) = self.video.as_ref().filter(|_| room) {
            #[cfg(test)]
            RATE_ESTIMATES.with(|c| c.set(c.get() + 1));
            let mut pts: Vec<f64> = v.samples.iter().map(|s| s.pts).filter(|p| p.is_finite()).collect();
            pts.sort_by(f64::total_cmp);
            let mut steps: Vec<f64> = pts.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 1e-4).collect();
            steps.sort_by(f64::total_cmp);
            let step = steps.get(steps.len() / 2).copied().unwrap_or(0.04);
            self.fps = (1.0 / step).clamp(1.0, 240.0);
            let end = pts.last().copied().unwrap_or(0.0) + step;
            if self.duration.is_nan() || self.duration <= 0.0 || (self.duration - end).abs() > 2.0 && end > 0.0 {
                self.duration = self.duration.max(end);
            }
        }
        if !self.duration.is_finite() || self.duration < 0.0 {
            self.duration = 0.0;
        }
        self.duration = self.duration.min(MAX_SECONDS);
    }

    fn read_raw(&self, video: bool, index: usize, i: usize) -> Result<Vec<u8>, String> {
        let _ = video;
        let src = &*self.src;
        match &self.store {
            Store::Mp4(f) => f.read_sample(src, index, i).map_err(|e| e.to_string()),
            Store::Mkv(f) => f.read_sample(src, index, i).map_err(|e| e.to_string()),
            Store::Avi(f) => f.read_chunk(src, index, i).map_err(|e| e.to_string()),
            Store::Ts(f) => f.read_unit(src, index, i).map_err(|e| e.to_string()),
            Store::Ogg(f) => f.read_packet(src, index, i).map_err(|e| e.to_string()),
        }
    }

    /// Sample `i` of the picture track.
    pub fn read_picture(&self, i: usize) -> Result<Vec<u8>, String> {
        let t = self.video.as_ref().ok_or("no picture track")?;
        self.read_raw(true, t.index, i)
    }

    /// The header packets of an Ogg Theora track (its decoder starts from them).
    fn theora_headers(&self) -> Option<Vec<Vec<u8>>> {
        match (&self.store, &self.video) {
            (Store::Ogg(f), Some(t)) => f.streams.get(t.index).map(|s| s.headers.clone()),
            _ => None,
        }
    }

    /// The chosen sound track as craft-audio counts tracks: the sound tracks before it in the file
    /// (MP4, MOV, Matroska, WebM and Ogg); None for the other containers.
    fn sound_ordinal(&self) -> Option<usize> {
        let t = self.audio.as_ref()?;
        match &self.store {
            Store::Mp4(f) => Some(f.tracks.iter().take(t.index).filter(|x| x.kind == craft_media::isobmff::TrackKind::Audio).count()),
            Store::Mkv(f) => Some(f.tracks.iter().take(t.index).filter(|x| x.kind == craft_media::matroska::TrackKind::Audio).count()),
            Store::Ogg(f) => Some(f.streams.iter().take(t.index).filter(|s| s.codec.codec_id().is_audio()).count()),
            _ => None,
        }
    }

    /// The sound, decoded whole: craft-audio's own readers for MP4, MOV, Matroska, WebM and Ogg
    /// (they apply the encoder delay and the end trim), packet by packet for AVI and MPEG.
    /// `None` when the video has no sound CraftLibs reads.
    pub fn decode_sound(&self, path: &Path, cancel: &AtomicBool) -> Result<Option<crate::audio::LoadedFile>, String> {
        let Some(t) = &self.audio else { return Ok(None) };
        // one of the few decodes that run at once (REVIEW 103), like a file being opened
        let _slot = crate::imports::DecodeSlot::take();
        // never more than the claimed length and a margin, nor past the longest video (#689)
        let most_secs = crate::video::audio_cap(self.duration, 0.0);
        if matches!(self.store, Store::Mp4(_) | Store::Mkv(_) | Store::Ogg(_)) {
            let rate = t.params.sample_rate.unwrap_or(48_000).max(1) as f64;
            // the track chosen here (enabled tracks first, #701), not craft-audio's own first
            // one: the sound came from another track, cut at this one's rate (ISSUES #790)
            match crate::audio::load_limited_track(path, Some((most_secs * rate) as usize), Some(cancel), self.sound_ordinal()) {
                Ok(l) => return sound_rate_checked(l).map(Some),
                Err(e) if e == "cancelled" => return Err(e),
                Err(_) => {}
            }
        }
        let packets = self.sound_packets(t)?;
        let first: Vec<Vec<u8>> = (0..packets.len().min(8)).filter_map(|i| self.read_sound(&packets, i).ok()).collect();
        let look: Vec<&[u8]> = first.iter().map(Vec::as_slice).collect();
        let mut dec = craft_audio::TrackDecoder::new(&t.params, &look).map_err(|e| e.to_string())?;
        let rate = dec.sample_rate();
        if !SOUND_RATES.contains(&rate) {
            return Err(format!("The sound states a sample rate of {rate} Hz, which AudioCraft can't use."));
        }
        let chs = usize::from(dec.channels()).max(1);
        let mut ch: Vec<Vec<f32>> = vec![Vec::new(); chs];
        let cap = most_secs.min(MAX_SECONDS) * rate as f64;
        crate::audio::ensure_room((cap * chs as f64 * 4.0) as u64)?;
        // each channel asked for at its most at once: grown by doubling, a long sound needed two
        // to three times the room checked (FIXED #317's rule; ISSUES #711)
        for v in ch.iter_mut() {
            v.try_reserve_exact(cap as usize + 8192).map_err(|_| "Not enough memory to read this video's sound.".to_string())?;
        }
        let mut failed = 0usize;
        for i in 0..packets.len() {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let Ok(p) = self.read_sound(&packets, i) else {
                failed += 1;
                continue;
            };
            let block = match dec.decode(&p) {
                Ok(b) => b,
                Err(_) => match dec.conceal(Some(&p)) {
                    Ok(b) => b,
                    Err(_) => {
                        failed += 1;
                        continue;
                    }
                },
            };
            for (c, v) in ch.iter_mut().enumerate() {
                match block.channels.get(c) {
                    Some(s) => v.extend_from_slice(s),
                    None => v.resize(v.len() + block.channels.first().map_or(0, Vec::len), 0.0),
                }
            }
            if ch[0].len() as f64 > cap {
                break;
            }
        }
        let frames = ch.iter().map(Vec::len).min().unwrap_or(0);
        if frames == 0 {
            return Err(format!("No sound could be decoded ({failed} packets failed)."));
        }
        for v in ch.iter_mut() {
            v.truncate(frames);
        }
        let partial = (failed > 0).then(|| format!("{failed} parts of the sound could not be read and were skipped"));
        Ok(Some(crate::audio::LoadedFile { data: AudioData { rate, ch }, bits: 32, float: true, partial }))
    }
}

/// The sample rates a video's sound may have (as the parser before CraftLibs bounded them,
/// FIXED #230): a rate of 2,000,000,000 Hz sized its padding at 16 GB and AudioCraft aborted
/// (ISSUES #709).
pub const SOUND_RATES: std::ops::RangeInclusive<u32> = 1000..=768_000;

/// `l`, if its rate is one of `SOUND_RATES`.
fn sound_rate_checked(l: crate::audio::LoadedFile) -> Result<crate::audio::LoadedFile, String> {
    if SOUND_RATES.contains(&l.data.rate) {
        Ok(l)
    } else {
        Err(format!("The sound states a sample rate of {} Hz, which AudioCraft can't use.", l.data.rate))
    }
}

impl Movie {

    /// The sound packets of `t`: AVI MPEG audio and AC-3 framed across its chunks (a chunk need
    /// not hold whole frames), everything else sample by sample, read by number
    /// (`read_sound`). One boxed reader a packet took gigabytes for a file stating tens of
    /// millions of samples (ISSUES #691).
    fn sound_packets(&self, t: &Track) -> Result<SoundPackets, String> {
        if let Store::Avi(f) = &self.store
            && let Some(s) = f.streams.get(t.index)
        {
            use craft_media::mpegts::Codec;
            let codec = match t.params.codec {
                CodecId::Mp3 | CodecId::Mp2 | CodecId::Mp1 => Some(Codec::MpegAudio),
                CodecId::Ac3 => Some(Codec::Ac3),
                CodecId::Eac3 => Some(Codec::Eac3),
                _ => None,
            };
            if let Some(codec) = codec {
                let found: Vec<craft_media::avi::FramedAudioPacket> = craft_media::avi::framed_audio_packets(&*self.src, &s.chunks, &codec)
                    .map_err(|e| e.to_string())?
                    .filter_map(Result::ok)
                    .collect();
                return Ok(SoundPackets::Framed(t.index, found));
            }
        }
        Ok(SoundPackets::Samples(t.index, t.samples.len()))
    }

    /// Sound packet `i` of `p`.
    fn read_sound(&self, p: &SoundPackets, i: usize) -> Result<Vec<u8>, String> {
        match p {
            SoundPackets::Framed(stream, found) => {
                let Store::Avi(f) = &self.store else { return Err("no AVI stream".into()) };
                let chunks = &f.streams.get(*stream).ok_or("no AVI stream")?.chunks;
                found.get(i).ok_or("no such packet")?.read(&*self.src, chunks).map_err(|e| e.to_string())
            }
            SoundPackets::Samples(index, _) => self.read_raw(false, *index, i),
        }
    }
}

/// A sound track's packets, read by number: AVI frames found across its chunks (stream, frames),
/// or the track's own samples (track, how many).
enum SoundPackets {
    Framed(usize, Vec<craft_media::avi::FramedAudioPacket>),
    Samples(usize, usize),
}

impl SoundPackets {
    fn len(&self) -> usize {
        match self {
            SoundPackets::Framed(_, f) => f.len(),
            SoundPackets::Samples(_, n) => *n,
        }
    }
}

#[cfg(test)]
thread_local! {
    /// For tests: picture rates worked out from the picture times on this thread (`finish`).
    static RATE_ESTIMATES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Room for `n` sample entries copied from a file's tables, asked for before they are copied:
/// a file can state tens of millions (ISSUES #691).
fn room_for_samples(n: usize) -> Result<(), MovieError> {
    crate::audio::ensure_room((n as u64).saturating_mul(std::mem::size_of::<Sample>() as u64))
        .map_err(|_| MovieError::Failed(format!("The file lists {n} samples, more than there is memory to hold.")))
}

/// A Theora identification header's frame rate.
fn theora_fps(h: &[u8]) -> f64 {
    let be = |at: usize| h.get(at..at + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let (n, d) = (be(22), be(26));
    if n > 0 && d > 0 { n as f64 / d as f64 } else { 25.0 }
}

/// A Theora identification header's picture size.
fn theora_size(h: &[u8]) -> (u32, u32) {
    let be24 = |at: usize| h.get(at..at + 3).map_or(0, |b| u32::from_be_bytes([0, b[0], b[1], b[2]]));
    (be24(14), be24(17))
}

/// A decoded picture, with the time it is shown.
pub struct Frame {
    pub time: f64,
    pub pic: craft_video::frame::VideoFrame,
}

enum Dec {
    Track(Box<craft_video::TrackDecoder>),
    Theora(Box<craft_video::theora::decoder::Decoder>),
    /// For tests: a decoder that takes every packet and never gives a picture.
    #[cfg(test)]
    Never,
}

/// Packets in a row that may decode without giving a picture before the pictures are taken to
/// have ended: a track of frames never shown (VP9 with show_frame=0) was read to its end by the
/// probe and from every key frame by the thumbnails, since a decode that gave nothing still
/// counted as a success (ISSUES #692). Far more than any decoder holds back (frame threads,
/// reordering).
const MAX_DRY: usize = 256;

#[cfg(test)]
thread_local! {
    /// For tests: `MAX_DRY` on this thread.
    static MAX_DRY_TEST: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

fn max_dry() -> usize {
    #[cfg(test)]
    if let Some(n) = MAX_DRY_TEST.with(|c| c.get()) {
        return n;
    }
    MAX_DRY
}

/// The pictures of a movie, decoded in order from a key frame.
pub struct Pictures<'a> {
    m: &'a Movie,
    dec: Dec,
    next: usize,
    flushed: bool,
    ready: VecDeque<Frame>,
    /// Packets in a row that failed to decode.
    errors: usize,
    /// Packets in a row that decoded without giving a picture (see `MAX_DRY`).
    dry: usize,
}

fn new_dec(m: &Movie) -> Result<Dec, String> {
    let t = m.video.as_ref().ok_or("The video has no picture AudioCraft can decode.")?;
    if t.params.codec == CodecId::Theora {
        let h = m.theora_headers().unwrap_or_default();
        let [a, b, c] = [h.first(), h.get(1), h.get(2)];
        let (Some(a), Some(b), Some(c)) = (a, b, c) else { return Err("The Theora headers are missing.".into()) };
        let d = craft_video::theora::decoder::Decoder::from_headers(a, b, c).map_err(|e| e.to_string())?;
        return Ok(Dec::Theora(Box::new(d)));
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).min(8);
    craft_video::TrackDecoder::with_threads(&t.params, threads).map(|d| Dec::Track(Box::new(d))).map_err(|e| e.to_string())
}

impl<'a> Pictures<'a> {
    pub fn new(m: &'a Movie) -> Result<Pictures<'a>, String> {
        Ok(Pictures { m, dec: new_dec(m)?, next: 0, flushed: false, ready: VecDeque::new(), errors: 0, dry: 0 })
    }

    fn samples(&self) -> &'a [Sample] {
        self.m.video.as_ref().map(|t| t.samples.as_slice()).unwrap_or(&[])
    }

    /// The last key frame shown at or before `t`: its sample and time (nothing allocated).
    pub fn key_before(&self, t: f64) -> Option<(usize, f64)> {
        self.samples().iter().enumerate().rev().find(|(_, x)| x.key && x.pts <= t + 1e-6).map(|(i, x)| (i, x.pts))
    }

    /// Start again at the last key frame shown at or before `t`.
    pub fn seek(&mut self, t: f64) {
        let s = self.samples();
        let k = s.iter().enumerate().rev().find(|(_, x)| x.key && x.pts <= t + 1e-6).map(|(i, _)| i).unwrap_or(0);
        self.seek_index(k);
    }

    /// Start again at sample `k` (a key frame).
    pub fn seek_index(&mut self, k: usize) {
        if let Ok(d) = new_dec(self.m) {
            self.dec = d;
        }
        self.next = k;
        self.flushed = false;
        self.ready.clear();
        self.errors = 0;
        self.dry = 0;
    }

    /// The key frames: (sample index, time shown).
    pub fn keys(&self) -> Vec<(usize, f64)> {
        self.samples().iter().enumerate().filter(|(_, s)| s.key).map(|(i, s)| (i, s.pts)).collect()
    }

    /// The next picture in display order, or `None` at the end.
    pub fn next_frame(&mut self) -> Option<Frame> {
        loop {
            if let Some(f) = self.ready.pop_front() {
                return Some(f);
            }
            if self.errors > 64 || self.dry > max_dry() {
                return None;
            }
            let samples = self.samples();
            if self.next >= samples.len() {
                if self.flushed {
                    return None;
                }
                self.flushed = true;
                if let Dec::Track(d) = &mut self.dec
                    && let Ok(frames) = d.flush()
                {
                    for pic in frames {
                        let time = pic.pts.map(|p| p as f64 / 1e6).unwrap_or(0.0);
                        self.ready.push_back(Frame { time, pic });
                    }
                }
                continue;
            }
            let i = self.next;
            self.next += 1;
            let Ok(packet) = self.m.read_picture(i) else {
                self.errors += 1;
                continue;
            };
            let pts = samples[i].pts;
            let had = self.ready.len();
            let decoded = match &mut self.dec {
                Dec::Track(d) => match d.decode(&packet, (pts * 1e6).round() as i64) {
                    Ok(frames) => {
                        for pic in frames {
                            let time = pic.pts.map(|p| p as f64 / 1e6).unwrap_or(pts);
                            self.ready.push_back(Frame { time, pic });
                        }
                        true
                    }
                    Err(_) => false,
                },
                Dec::Theora(d) => match d.decode_packet(&packet).map_err(|e| e.to_string()).and_then(|p| craft_video::frame::VideoFrame::try_from(p).map_err(|e| e.to_string())) {
                    Ok(pic) => {
                        self.ready.push_back(Frame { time: pts, pic });
                        true
                    }
                    Err(_) => false,
                },
                #[cfg(test)]
                Dec::Never => true,
            };
            if !decoded {
                self.errors += 1;
            } else {
                self.errors = 0;
                // a decode that gave no picture is no progress (ISSUES #692)
                self.dry = if self.ready.len() > had { 0 } else { self.dry + 1 };
            }
        }
    }

    /// The picture shown at `t`: from the key frame before it, the last one starting at or
    /// before it.
    pub fn frame_at(&mut self, t: f64) -> Option<Frame> {
        self.seek(t);
        let half = 0.5 / self.m.fps.max(1.0);
        let mut best: Option<Frame> = None;
        while let Some(f) = self.next_frame() {
            if f.time > t + half {
                if best.is_none() {
                    best = Some(f);
                }
                break;
            }
            best = Some(f);
        }
        best
    }
}

/// The ITU-T H.273 matrix coefficients (Kr, Kb) a picture's `matrix` code names; an unknown one
/// follows its size (HD: BT.709, else BT.601).
fn kr_kb(matrix: u8, height: u32) -> (f32, f32) {
    match matrix {
        1 => (0.2126, 0.0722),
        4 => (0.30, 0.11),
        5 | 6 => (0.299, 0.114),
        7 => (0.212, 0.087),
        9 | 10 => (0.2627, 0.0593),
        _ if height >= 720 => (0.2126, 0.0722),
        _ => (0.299, 0.114),
    }
}

/// `pic` as RGBA of `w`×`h`, each output pixel the average of the source pixels under it (a box
/// filter, so a small preview of a big picture stays smooth). `tone_map` brings an HDR picture
/// (PQ or HLG, BT.2020) into the SDR range, roughly (Preferences > Video > Convert wide gamut).
pub fn to_rgba(pic: &craft_video::frame::VideoFrame, w: u32, h: u32, tone_map: bool) -> Vec<u8> {
    use craft_video::frame::{ColorFamily, Samples};
    let (w, h) = (w.max(1), h.max(1));
    let (fw, fh) = (pic.width().max(1), pic.height().max(1));
    let planes = pic.planes();
    let sub = pic.subsampling();
    let (sx, sy) = (u32::from(sub.x), u32::from(sub.y));
    // one value of plane `p` at (x, y) in its own size, scaled to 0..1
    let read = |p: usize, x: u32, y: u32| -> f32 {
        let Some(pl) = planes.get(p) else { return 0.5 };
        let (x, y) = (x.min(pl.width().saturating_sub(1)), y.min(pl.height().saturating_sub(1)));
        let max = ((1u32 << pl.bit_depth()) - 1) as f32;
        let at = y as usize * pl.stride() + x as usize;
        match pl.samples() {
            Samples::U8(v) => v.get(at).copied().unwrap_or(0) as f32 / max,
            Samples::U16(v) => v.get(at).copied().unwrap_or(0) as f32 / max,
        }
    };
    let family = pic.family();
    let full = pic.color.full_range;
    let (kr, kb) = kr_kb(pic.color.matrix, fh);
    let hdr = tone_map && matches!(pic.color.transfer, 16 | 18);
    // up to 4 x 4 source samples per output pixel: smooth, and never slow on a 4K source
    let fx = (fw as f32 / w as f32).max(1.0);
    let fy = (fh as f32 / h as f32).max(1.0);
    let (nx, ny) = ((fx.ceil() as u32).min(4), (fy.ceil() as u32).min(4));
    let mut out = vec![0u8; w as usize * h as usize * 4];
    for oy in 0..h {
        for ox in 0..w {
            let (mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32);
            for jy in 0..ny {
                for jx in 0..nx {
                    let x = ((ox as f32 * fx) + (jx as f32 + 0.5) * fx / nx as f32) as u32;
                    let y = ((oy as f32 * fy) + (jy as f32 + 0.5) * fy / ny as f32) as u32;
                    let (x, y) = (x.min(fw - 1), y.min(fh - 1));
                    let (pr, pg, pb) = match family {
                        ColorFamily::Rgb => (read(0, x, y), read(1, x, y), read(2, x, y)),
                        ColorFamily::Gray => {
                            let v = read(0, x, y);
                            let v = if full { v } else { (v - 16.0 / 255.0) * 255.0 / 219.0 };
                            (v, v, v)
                        }
                        _ => {
                            let yy = read(0, x, y);
                            let (cb, cr) = (read(1, x >> sx, y >> sy), read(2, x >> sx, y >> sy));
                            let (yy, cb, cr) = if full {
                                (yy, cb - 0.5, cr - 0.5)
                            } else {
                                ((yy - 16.0 / 255.0) * 255.0 / 219.0, (cb - 128.0 / 255.0) * 255.0 / 224.0, (cr - 128.0 / 255.0) * 255.0 / 224.0)
                            };
                            let rr = yy + 2.0 * (1.0 - kr) * cr;
                            let bb = yy + 2.0 * (1.0 - kb) * cb;
                            let gg = (yy - kr * rr - kb * bb) / (1.0 - kr - kb);
                            (rr, gg, bb)
                        }
                    };
                    r += pr;
                    g += pg;
                    b += pb;
                }
            }
            let n = (nx * ny) as f32;
            let (mut r, mut g, mut b) = (r / n, g / n, b / n);
            if hdr {
                (r, g, b) = tone_map_hdr(r, g, b, pic.color.transfer);
            }
            let i = (oy as usize * w as usize + ox as usize) * 4;
            out[i] = (r.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            out[i + 1] = (g.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            out[i + 2] = (b.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            out[i + 3] = 255;
        }
    }
    out
}

/// One HDR pixel (PQ or HLG code values, BT.2020) as SDR BT.709 code values: to linear light,
/// BT.2020 to BT.709 primaries, a Hable curve, then the BT.709 transfer.
fn tone_map_hdr(r: f32, g: f32, b: f32, transfer: u8) -> (f32, f32, f32) {
    let lin = |v: f32| -> f32 {
        let v = v.max(0.0);
        if transfer == 16 {
            // SMPTE ST 2084, scaled so 203 nits (graphics white) is 1
            let (m1, m2, c1, c2, c3) = (0.159_301_76, 78.843_75, 0.835_937_5, 18.851_562, 18.6875);
            let p = v.powf(1.0 / m2);
            let l = ((p - c1).max(0.0) / (c2 - c3 * p)).powf(1.0 / m1);
            l * 10000.0 / 203.0
        } else {
            // ARIB STD-B67 (HLG), its inverse OETF
            let (a, b2, c) = (0.178_832_77, 0.284_668_92, 0.559_910_7);
            if v <= 0.5 { v * v / 3.0 } else { (((v - c) / a).exp() + b2) / 12.0 * 4.0 }
        }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let (r, g, b) = (
        1.6605 * r - 0.5876 * g - 0.0728 * b,
        -0.1246 * r + 1.1329 * g - 0.0083 * b,
        -0.0182 * r - 0.1006 * g + 1.1187 * b,
    );
    let hable = |x: f32| -> f32 {
        let f = |x: f32| ((x * (0.15 * x + 0.05) + 0.004) / (x * (0.15 * x + 0.5) + 0.06)) - 0.02 / 0.3;
        f(x.max(0.0) * 2.0) / f(11.2)
    };
    let gamma = |v: f32| if v < 0.018 { 4.5 * v } else { 1.099 * v.powf(0.45) - 0.099 };
    (gamma(hable(r)), gamma(hable(g)), gamma(hable(b)))
}

/// The picture's format as the Video panel's colour note describes it (`video::ColorInfo`):
/// e.g. `yuv420p10le` and `tv, bt2020nc/bt2020/smpte2084`, with the codec's name.
pub fn color_info(pic: &craft_video::frame::VideoFrame, codec: CodecId) -> crate::video::ColorInfo {
    use craft_video::frame::ColorFamily;
    let depth = pic.planes().first().map(|p| p.bit_depth()).unwrap_or(8);
    let sub = pic.subsampling();
    let chroma = match (sub.x, sub.y) {
        (1, 1) => "420",
        (1, 0) => "422",
        (2, 0) => "411",
        _ => "444",
    };
    let deep = if depth > 8 { format!("{depth}le") } else { String::new() };
    let pix_fmt = match pic.family() {
        ColorFamily::Rgb => format!("gbrp{deep}"),
        ColorFamily::Gray => format!("gray{deep}"),
        _ => format!("yuv{chroma}p{deep}"),
    };
    let c = pic.color;
    let matrix = match c.matrix {
        1 => "bt709",
        5 | 6 => "smpte170m",
        9 => "bt2020nc",
        10 => "bt2020c",
        _ => "unknown",
    };
    let prim = match c.primaries {
        1 => "bt709",
        5 | 6 => "smpte170m",
        9 => "bt2020",
        _ => "unknown",
    };
    let transfer = match c.transfer {
        1 => "bt709",
        6 => "smpte170m",
        16 => "smpte2084",
        18 => "arib-std-b67",
        _ => "unknown",
    };
    let range = if c.full_range { "pc" } else { "tv" };
    let codec = match codec {
        CodecId::H264 => "h264",
        CodecId::Hevc => "hevc",
        CodecId::Av1 => "av1",
        CodecId::Vp9 => "vp9",
        CodecId::Vp8 => "vp8",
        CodecId::Mpeg2Video => "mpeg2video",
        _ => "other",
    };
    crate::video::ColorInfo { pix_fmt, space: format!("{range}, {matrix}/{prim}/{transfer}"), codec: codec.into() }
}

/// How far a track's first media edit moves its times back: the edit's media time, or 0 when
/// there is none or it lies outside the media (a crafted `elst` with a media time near `i64::MAX`
/// overflowed the time arithmetic and panicked; ISSUES #685). `pts` are the samples' times.
pub fn edit_shift(mut media_times: impl Iterator<Item = i64>, pts: impl Iterator<Item = i64>) -> i64 {
    let last = pts.max().unwrap_or(0).max(0);
    media_times.find(|t| *t >= 0).filter(|t| *t <= last).unwrap_or(0)
}
/// Whether a Theora packet of `size` bytes starting with `first` is a key (intra) frame.
pub fn theora_key(size: u32, first: u8) -> bool {
    size > 0 && first & 0x40 == 0
}

#[cfg(test)]
mod tests {
    use super::edit_shift;

    /// ISSUES #690: a video's sound decode stops at Cancel (set here before it starts), for the
    /// containers read through `audio::load_limited` (MP4).
    /// ISSUES #691: the sound packets are listed without one allocation each (a boxed reader a
    /// packet took gigabytes for a file stating tens of millions), and still read: MP4 and AVI.
    #[test]
    fn issue691_sound_packets_cost_nothing_a_packet() {
        for name in ["h264-aac.mp4", "mpeg4-mp3.avi"] {
            let m = Movie::open(&fixture(name)).expect("opens");
            let t = m.audio.as_ref().expect("a sound track");
            let (packets, n) = crate::alloc_count::count(|| m.sound_packets(t).expect("listed"));
            assert!(packets.len() > 40, "{name}: (enough packets: {})", packets.len());
            let cap = if matches!(packets, SoundPackets::Framed(..)) { 64 } else { 2 };
            assert!(n <= cap, "{name}: {n} allocations for {} packets", packets.len());
            assert!(m.read_sound(&packets, packets.len() - 1).is_ok_and(|p| !p.is_empty()), "{name}: the last packet reads");
        }
    }

    /// ISSUES #691: on a computer short of memory (the free memory reported as none, for this
    /// thread), an MP4 or Matroska file's sample tables are not copied (the file is refused with
    /// a message), and an AVI's picture times are not sorted for a rate estimate (it opens, its
    /// size known); with room, all three open as before.
    #[test]
    fn issue691_a_file_is_refused_or_kept_small_without_room() {
        struct Restore;
        impl Drop for Restore {
            fn drop(&mut self) {
                crate::sysinfo::FREE_MEMORY_TEST.with(|c| c.set(None));
            }
        }
        let _restore = Restore;
        let estimates = || RATE_ESTIMATES.with(|c| c.get());
        let open = |name: &str, free: Option<u64>| {
            crate::sysinfo::FREE_MEMORY_TEST.with(|c| c.set(free));
            let before = estimates();
            let m = Movie::open(&fixture(name));
            (m, estimates() - before)
        };
        for name in ["h264-aac.mp4", "h264-flac.mkv"] {
            assert!(open(name, None).0.is_ok(), "(with room, {name} opens)");
            let (m, _) = open(name, Some(0));
            assert!(matches!(&m, Err(MovieError::Failed(e)) if e.contains("memory")), "{name}: refused without room");
        }
        let (m, rated) = open("mjpeg-pcm.avi", None);
        assert!(m.is_ok() && rated == 1, "(with room, the AVI's rate is worked out)");
        let (m, rated) = open("mjpeg-pcm.avi", Some(0));
        let m = m.expect("without room the AVI still opens");
        assert_eq!(rated, 0, "its picture times are not sorted without room");
        assert!(m.width > 0 && m.height > 0, "and its size is known");
    }

    /// ISSUES #692: a track whose packets decode without ever giving a picture is given up after
    /// `MAX_DRY` packets in a row (here 8, for this thread), not read to its end; a real track
    /// still gives every picture.
    #[test]
    fn issue692_packets_without_pictures_are_given_up() {
        let m = Movie::open(&fixture("h264-aac.mp4")).expect("opens");
        let total = m.video.as_ref().map(|t| t.samples.len()).unwrap_or(0);
        assert!(total > 20, "(enough packets: {total})");
        MAX_DRY_TEST.with(|c| c.set(Some(8)));
        let mut p = Pictures::new(&m).expect("a decoder");
        p.dec = Dec::Never;
        assert!(p.next_frame().is_none(), "no picture");
        assert!(p.next <= 10, "given up after 8 packets without a picture, not at the end: {} of {total} read", p.next);
        MAX_DRY_TEST.with(|c| c.set(None));
        // a real track: every picture still comes
        let mut p = Pictures::new(&m).expect("a decoder");
        let mut n = 0;
        while p.next_frame().is_some() {
            n += 1;
        }
        assert_eq!(n, total, "every picture of a real track");
    }

    #[test]
    fn issue690_cancel_stops_the_sound_decode() {
        let m = super::Movie::open(&fixture("h264-aac.mp4")).expect("opens");
        let stop = std::sync::atomic::AtomicBool::new(true);
        let r = m.decode_sound(&fixture("h264-aac.mp4"), &stop);
        assert_eq!(r.err().as_deref(), Some("cancelled"));
        let go = std::sync::atomic::AtomicBool::new(false);
        assert!(m.decode_sound(&fixture("h264-aac.mp4"), &go).is_ok_and(|l| l.is_some()), "and decodes without it");
    }

    /// ISSUES #689: `load_limited` keeps at most the frames asked for (a soundtrack running far
    /// past the video's claimed length is cut there while it decodes, not after).
    #[test]
    fn issue689_a_sound_decode_stops_at_its_cap() {
        let d = std::env::temp_dir().join(format!("ac-issue689-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        let p = d.join("long.wav");
        let data = crate::audio::AudioData { rate: 8000, ch: vec![vec![0.25; 8000 * 3]] };
        crate::audio::save_wav(&p, &data, 16, false).unwrap();
        crate::audio::DECODED.with(|d| d.set(0));
        let l = crate::audio::load_limited(&p, Some(8000), None).expect("reads");
        assert_eq!(l.data.frames(), 8000, "one second of three");
        // and the decode itself stopped there (a block past the cap at most), not only the
        // length returned (ISSUES #728)
        let decoded = crate::audio::DECODED.with(|d| d.get());
        assert!((8000..16_000).contains(&decoded), "decoded {decoded} frames for a cap of 8000");
        assert_eq!(crate::audio::load(&p).unwrap().data.frames(), 8000 * 3, "without a cap, all of it");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #689, #745: through `Movie::decode_sound` itself: an MP4 whose header claims 2 s
    /// while its sound runs 40 s decodes only up to the claimed length plus the margin
    /// (`video::audio_cap`), not all of the sound.
    #[test]
    fn issue745_decode_sound_stops_at_the_claimed_length() {
        let d = std::env::temp_dir().join(format!("ac-issue745-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        let out = d.join("long-sound.mp4");
        let rate = 48_000u32;
        let sound = crate::dsp::gen_tone(rate, 1, 40.0, 440.0, crate::dsp::Wave::Sine, -12.0);
        // 40 s of AAC in an MP4 (AudioCraft's own M4A export), whose header then claims 2 s
        let m4a = d.join("long-sound.m4a");
        crate::audio::save_any(&m4a, &sound, 16, false, false).expect("exported");
        std::fs::rename(&m4a, &out).unwrap();
        let picture = 2.0;
        let mut bytes = std::fs::read(&out).unwrap();
        let at = bytes.windows(4).position(|w| w == b"mvhd").expect("an mvhd box") + 4;
        let v1 = bytes[at] == 1;
        let scale_at = at + if v1 { 20 } else { 12 };
        let scale = u32::from_be_bytes(bytes[scale_at..scale_at + 4].try_into().unwrap()) as f64;
        let claim = (picture * scale).round() as u64;
        if v1 {
            bytes[scale_at + 4..scale_at + 12].copy_from_slice(&claim.to_be_bytes());
        } else {
            bytes[scale_at + 4..scale_at + 8].copy_from_slice(&(claim as u32).to_be_bytes());
        }
        std::fs::write(&out, &bytes).unwrap();
        let m = super::Movie::open(&out).expect("opens");
        assert!(m.duration < 10.0, "(the claimed length: {})", m.duration);
        crate::audio::DECODED.with(|c| c.set(0));
        let l = m.decode_sound(&out, &std::sync::atomic::AtomicBool::new(false)).expect("decodes").expect("has sound");
        let decoded = crate::audio::DECODED.with(|c| c.get());
        // (the capped reader ran: the packet fallback counts nothing, so the checks below would
        // pass however much it decoded; ISSUES #752)
        assert!(decoded > 0, "decode_sound read the sound through load_limited");
        let most = (crate::video::audio_cap(m.duration, 0.0) + 1.0) * rate as f64;
        assert!((decoded as f64) < most, "decoded {decoded} frames, the cap is about {most}");
        assert!(l.data.duration() < 30.0, "kept {} s of the 40", l.data.duration());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #709: a video's sound rate is bounded (1 kHz to 768 kHz), so a rate of
    /// 2,000,000,000 Hz can't size the padding to the picture's length at 16 GB.
    #[test]
    fn issue709_a_huge_sound_rate_never_sizes_the_padding() {
        let data = crate::audio::AudioData { rate: 2_000_000_000, ch: vec![vec![0.0; 100]] };
        let p = crate::video::prepare_timeline_audio(data, 32, true, 2.0);
        assert!(p.data.frames() <= 100 + 5 * 768_000, "{} frames", p.data.frames());
        assert!(super::SOUND_RATES.contains(&48_000) && !super::SOUND_RATES.contains(&2_000_000_000) && !super::SOUND_RATES.contains(&0));
    }

    /// ISSUES #685: a media edit past the media (a crafted `elst` with a media time near
    /// `i64::MAX`) moves nothing, and the times it would have moved never overflow.
    #[test]
    fn issue685_a_media_edit_past_the_media_moves_nothing() {
        let pts = [-2i64, 0, 512, 1024];
        assert_eq!(edit_shift([i64::MAX].into_iter(), pts.into_iter()), 0);
        assert_eq!(edit_shift([-1, 512].into_iter(), pts.into_iter()), 512, "an empty edit first");
        assert_eq!(edit_shift([1024].into_iter(), pts.into_iter()), 1024);
        assert_eq!(edit_shift(std::iter::empty(), pts.into_iter()), 0);
        let shift = edit_shift([i64::MAX].into_iter(), pts.into_iter());
        assert!(pts.iter().all(|p| p.saturating_sub(shift) <= 1024));
    }

    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("video").join(name)
    }

    /// The tone's frequency from its zero crossings.
    fn pitch(ch: &[f32], rate: u32) -> f64 {
        let s = ch.len() / 10;
        let e = ch.len() - ch.len() / 10;
        let crossings = ch[s..e].windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        crossings as f64 / ((e - s) as f64 / rate as f64)
    }

    /// Every fixture CraftLibs reads: its picture (red above, blue below, at the right size) and
    /// its 440 Hz tone, the right length.
    #[test]
    fn every_container_and_codec_reads_through_craftlibs() {
        let cases: &[(&str, bool, f64)] = &[
            ("h264-aac.mp4", true, 2.0),
            ("h264-aac.m4v", true, 2.0),
            ("h264-aac.3gp", true, 2.0),
            ("av1-opus.mp4", true, 2.0),
            ("mpeg4-mp3.mp4", false, 2.0),
            ("prores-pcm.mov", true, 0.4),
            ("mjpeg-alac.mov", true, 0.4),
            ("dnxhr-pcm.mov", true, 0.4),
            ("h264-flac.mkv", true, 2.0),
            ("vp9-vorbis.mkv", true, 2.0),
            ("mpeg2-ac3.mkv", true, 2.0),
            ("ffv1-pcm.mkv", true, 0.4),
            ("vp8-vorbis.webm", true, 2.0),
            ("vp9-opus.webm", true, 2.0),
            ("av1-opus.webm", true, 2.0),
            ("mjpeg-pcm.avi", true, 0.4),
            ("h264-mp3.avi", true, 2.0),
            ("mpeg4-mp3.avi", false, 2.0),
            ("mpeg2-mp2.mpg", true, 2.0),
            ("mpeg1-mp2.mpg", true, 2.0),
            ("h264-aac.ts", true, 2.0),
            ("mpeg2-ac3.ts", true, 2.0),
            ("theora-vorbis.ogv", true, 2.0),
        ];
        let mut bad = vec![];
        for &(name, picture, secs) in cases {
            let path = fixture(name);
            let m = match Movie::open(&path) {
                Ok(m) => m,
                Err(e) => {
                    bad.push(format!("{name}: open: {e}"));
                    continue;
                }
            };
            if (m.duration - secs).abs() > 0.25 {
                bad.push(format!("{name}: duration {:.3}, not {secs}", m.duration));
            }
            // the picture
            if picture {
                match m.video.as_ref() {
                    None => bad.push(format!("{name}: no picture track ({:?})", m.unreadable_video)),
                    Some(_) => match Pictures::new(&m).map(|mut p| p.frame_at(0.1)) {
                        Ok(Some(f)) => {
                            let (w, h) = (f.pic.width(), f.pic.height());
                            let rgba = to_rgba(&f.pic, w, h, false);
                            let px = |x: u32, y: u32| {
                                let i = ((y * w + x) * 4) as usize;
                                (rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32)
                            };
                            let near = |a: (i32, i32, i32), b: (i32, i32, i32)| (a.0 - b.0).abs() <= 28 && (a.1 - b.1).abs() <= 28 && (a.2 - b.2).abs() <= 28;
                            let (top, bottom) = (px(w - 8, h / 6), px(w - 8, h - h / 6));
                            if !near(top, (0xC0, 0x30, 0x20)) || !near(bottom, (0x20, 0x60, 0xC0)) {
                                bad.push(format!("{name}: colours top {top:?} bottom {bottom:?} ({w}x{h})"));
                            }
                            if m.width != w && m.width != 0 {
                                bad.push(format!("{name}: stated width {} but the picture is {w}", m.width));
                            }
                        }
                        Ok(None) => bad.push(format!("{name}: no frame decoded")),
                        Err(e) => bad.push(format!("{name}: decoder: {e}")),
                    },
                }
            } else if m.unreadable_video.is_none() {
                bad.push(format!("{name}: its pictures should be named as unreadable"));
            }
            // the sound
            match m.decode_sound(&path, &AtomicBool::new(false)) {
                Ok(Some(l)) => {
                    let len = l.data.frames() as f64 / l.data.rate as f64;
                    let f = pitch(&l.data.ch[0], l.data.rate);
                    if (len - secs).abs() > 0.15 || (f - 440.0).abs() > 8.0 {
                        bad.push(format!("{name}: sound {len:.3} s at {f:.1} Hz"));
                    }
                }
                Ok(None) => bad.push(format!("{name}: no sound ({:?})", m.unreadable_audio)),
                Err(e) => bad.push(format!("{name}: sound: {e}")),
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The formats CraftLibs can't read are named, for the converter.
    #[test]
    fn unreadable_formats_are_named() {
        let named = |name: &str| match Movie::open(&fixture(name)) {
            Err(MovieError::Unsupported(what)) => what,
            Err(e) => format!("failed: {e}"),
            Ok(m) => format!("opened: video {:?} audio {:?}", m.unreadable_video, m.unreadable_audio),
        };
        assert!(named("wmv2-wmav2.wmv").contains("WMV"), "{}", named("wmv2-wmav2.wmv"));
        assert!(named("flv1-mp3.flv").contains("FLV"), "{}", named("flv1-mp3.flv"));
        assert!(named("tone.wma").contains("WMA"), "{}", named("tone.wma"));
        assert!(named("tone.amr").contains("AMR"), "{}", named("tone.amr"));
        let dts = Movie::open(&fixture("h264-dts.mkv")).expect("its pictures read");
        assert!(dts.unreadable_audio.as_deref().is_some_and(|a| a.contains("DTS")), "{:?}", dts.unreadable_audio);
        let amr = Movie::open(&fixture("h264-amr.3gp")).expect("its pictures read");
        assert!(amr.unreadable_audio.as_deref().is_some_and(|a| a.contains("AMR")), "{:?}", amr.unreadable_audio);
    }
}
