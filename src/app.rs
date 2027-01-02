//! Application state and commands (file handling, editing, transport, sessions).

use crate::audio::{self, AudioData, Peaks};
use crate::dsp::{self, Effect, EffectSlot, FadeCurve, NoiseColor, NoiseProfile, Wave};
use crate::engine::{Engine, Source};
use crate::session::{Marker, Session, Track};
use crate::sysui::Ask;
use crate::theme;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// A recording longer than this many samples (all channels: a minute of stereo at 48 kHz) is
/// saved from the File menu in the background.
const SAVE_IN_BACKGROUND_SAMPLES: f64 = 48_000.0 * 60.0 * 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Waveform,
    Multitrack,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Move,
    /// Direct Selection (the white arrow): keyframes with their Bezier handles.
    Direct,
    Razor,
    Slip,
    TimeSel,
    /// Rectangular spectral selection (time x frequency).
    Marquee,
    /// Free-form spectral selection.
    Lasso,
    /// Painted spectral selection.
    Brush,
    /// Paint over a sound in the spectral display to heal it away.
    SpotHeal,
}

impl Tool {
    /// The spectral tools need the Spectral Frequency Display in the Waveform Editor.
    pub fn is_spectral(self) -> bool {
        matches!(
            self,
            Tool::Marquee | Tool::Lasso | Tool::Brush | Tool::SpotHeal
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilesTab {
    Files,
    Favorites,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CenterTab {
    Editor,
    Mixer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeFormat {
    Decimal,
    Samples,
    Seconds,
    /// hh:mm:ss:ff at Preferences > Time Display > frames per second (non-drop).
    Smpte,
    /// mm:ss:ff with 75 frames a second (audio CD sectors).
    CompactDisc,
}

impl TimeFormat {
    /// Every format with its menu name, in menu order.
    pub const ALL: [(TimeFormat, &'static str); 5] = [
        (TimeFormat::Decimal, "Decimal (mm:ss.ddd)"),
        (TimeFormat::Samples, "Samples"),
        (TimeFormat::Seconds, "Seconds"),
        (TimeFormat::Smpte, "SMPTE Timecode (hh:mm:ss:ff)"),
        (TimeFormat::CompactDisc, "Compact Disc (mm:ss:ff, 75 fps)"),
    ];

    pub fn from_index(i: u8) -> TimeFormat {
        TimeFormat::ALL
            .get(i as usize)
            .map(|f| f.0)
            .unwrap_or(TimeFormat::Decimal)
    }

    /// The next format (clicking the big time display steps through them).
    pub fn next(self) -> TimeFormat {
        let i = TimeFormat::ALL
            .iter()
            .position(|f| f.0 == self)
            .unwrap_or(0);
        TimeFormat::ALL[(i + 1) % TimeFormat::ALL.len()].0
    }

    fn frames_text(t: f64, fps: f64, hours: bool) -> String {
        let fps = fps.max(1.0);
        let whole = fps.round().max(1.0) as i64;
        let total = (t.max(0.0) * fps + 1e-6).floor() as i64;
        let (f, secs) = (total % whole, total / whole);
        if hours {
            format!(
                "{:02}:{:02}:{:02}:{:02}",
                secs / 3600,
                secs / 60 % 60,
                secs % 60,
                f
            )
        } else {
            format!("{:02}:{:02}:{:02}", secs / 60, secs % 60, f)
        }
    }

    fn parse_frames(s: &str, fps: f64) -> Option<f64> {
        let p: Vec<f64> = s
            .trim()
            .split([':', ';'])
            .map(|x| x.trim().parse::<f64>().ok())
            .collect::<Option<_>>()?;
        let fps = fps.max(1.0);
        let (h, m, sec, f) = match p.as_slice() {
            [h, m, s, f] => (*h, *m, *s, *f),
            [m, s, f] => (0.0, *m, *s, *f),
            [s, f] => (0.0, 0.0, *s, *f),
            _ => return None,
        };
        let t = h * 3600.0 + m * 60.0 + sec + f / fps.round().max(1.0);
        (t.is_finite() && t >= 0.0).then_some(t)
    }

    /// `t` seconds as text in this format.
    pub fn format(self, t: f64, rate: u32) -> String {
        match self {
            TimeFormat::Decimal => audio::fmt_time(t),
            TimeFormat::Samples => format!("{}", (t * rate as f64).round() as i64),
            TimeFormat::Seconds => format!("{t:.3}"),
            TimeFormat::Smpte => TimeFormat::frames_text(t, crate::prefs::fps(), true),
            TimeFormat::CompactDisc => TimeFormat::frames_text(t, 75.0, false),
        }
    }

    /// Text typed in this format, back to seconds (other formats are understood too).
    pub fn parse(self, s: &str, rate: u32) -> Option<f64> {
        match self {
            TimeFormat::Samples => s.trim().parse::<f64>().ok().map(|v| v / rate.max(1) as f64),
            TimeFormat::Smpte => {
                TimeFormat::parse_frames(s, crate::prefs::fps()).or_else(|| audio::parse_time(s))
            }
            TimeFormat::CompactDisc => {
                TimeFormat::parse_frames(s, 75.0).or_else(|| audio::parse_time(s))
            }
            _ => audio::parse_time(s),
        }
    }
}

/// Floating analysis windows that are open.
pub struct Panels {
    pub stats: bool,
    pub freq: bool,
    /// Window > Console.
    pub console: bool,
}

/// `std::fs::rename`, retried while another program holds the file for a moment (on
/// Windows a virus scanner looking at a new WAV), as the session file's own write is.
fn rename_retrying(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    craft_atomic::retry_rename(craft_atomic::RenameRetry::platform(), || std::fs::rename(from, to))
}

/// Whether every part of a native session file that is there reads as this build knows it: its
/// tracks, files, markers, master track, metronome and clip groups. The error names the parts
/// left out, with serde's reason.
/// Ok with the settings this build doesn't know (opened with a warning: an older field removed
/// since reads the same way), Err when a part can't be read or has the wrong type.
pub fn check_session_parts(v: &serde_json::Value) -> Result<Vec<String>, String> {
    /// Settings in `orig` that did not come back when the part was read and written again: a
    /// field this build doesn't know (REVIEW item 222). Nulls are left out (an unset option).
    fn lost(orig: &serde_json::Value, back: &serde_json::Value, at: &str, out: &mut Vec<String>) {
        match (orig, back) {
            (serde_json::Value::Object(o), serde_json::Value::Object(b)) => {
                for (k, x) in o {
                    if x.is_null() {
                        continue;
                    }
                    match b.get(k) {
                        Some(y) => lost(x, y, &format!("{at}.{k}"), out),
                        None => out.push(format!("{at}.{k}")),
                    }
                }
            }
            (serde_json::Value::Array(o), serde_json::Value::Array(b)) => {
                for (i, (x, y)) in o.iter().zip(b).enumerate() {
                    lost(x, y, &format!("{at}[{i}]"), out);
                }
            }
            _ => {}
        }
    }
    fn part<T: serde::de::DeserializeOwned + serde::Serialize>(
        v: &serde_json::Value,
        key: &str,
        bad: &mut Vec<String>,
        unknown_all: &mut Vec<String>,
    ) {
        let x = &v[key];
        if x.is_null() {
            return;
        }
        match serde_json::from_value::<T>(x.clone()) {
            Err(e) => bad.push(format!("{key} ({e})")),
            Ok(t) => {
                let mut unknown = vec![];
                if let Ok(back) = serde_json::to_value(&t) {
                    lost(x, &back, key, &mut unknown);
                }
                unknown_all.append(&mut unknown);
            }
        }
    }
    let mut bad = vec![];
    let mut unknown = vec![];
    // the session's own settings: a wrong type (a rate of 44100.0, bits of "24") was read as the
    // default and written back over the real one (REVIEW item 222)
    for key in ["rate", "bits", "mix"] {
        let x = &v[key];
        if !x.is_null() && x.as_u64().is_none() {
            bad.push(format!("{key} (not a whole number: {x})"));
        }
    }
    if !v["master_db"].is_null() && v["master_db"].as_f64().is_none() {
        bad.push(format!("master_db (not a number: {})", v["master_db"]));
    }
    if !v["name"].is_null() && v["name"].as_str().is_none() {
        bad.push("name (not text)".into());
    }
    const KNOWN: [&str; 15] = [
        "format", "name", "rate", "master_db", "markers", "files", "relative_files", "library_folder",
        "tracks", "master", "metronome", "groups", "mix", "bits", "track_groups",
    ];
    if let Some(o) = v.as_object() {
        unknown.extend(o.keys().filter(|k| !KNOWN.contains(&k.as_str())).cloned());
    }
    part::<Vec<Track>>(v, "tracks", &mut bad, &mut unknown);
    part::<Vec<String>>(v, "files", &mut bad, &mut unknown);
    part::<Vec<Option<String>>>(v, "relative_files", &mut bad, &mut unknown);
    part::<Vec<crate::session::Marker>>(v, "markers", &mut bad, &mut unknown);
    part::<crate::session::MasterTrack>(v, "master", &mut bad, &mut unknown);
    part::<crate::session::Metronome>(v, "metronome", &mut bad, &mut unknown);
    part::<std::collections::BTreeMap<u64, u64>>(v, "groups", &mut bad, &mut unknown);
    part::<Vec<crate::tgroups::TrackGroup>>(v, "track_groups", &mut bad, &mut unknown);
    // ids past 2^53 (a damaged or crafted file): the next id would overflow (REVIEW item 93)
    const MAX_ID: u64 = crate::session::MAX_ID;
    if let Ok(tracks) = serde_json::from_value::<Vec<Track>>(v["tracks"].clone()) {
        let big = tracks
            .iter()
            .any(|t| t.id > MAX_ID || t.clips.iter().any(|c| c.id > MAX_ID));
        if big {
            bad.push("tracks (ids out of range)".into());
        }
    }
    if bad.is_empty() {
        Ok(unknown)
    } else {
        Err(format!(
            "This session holds parts this version of AudioCraft cannot read, so it was not opened (saving it would lose them): {}",
            bad.join("; ")
        ))
    }
}

/// A changed source a session save writes to a WAV. Its audio and history position are taken
/// when the save is planned (an edit made while the .sesx question waits is not in this save,
/// and is not marked saved). It is staged beside its target, moved into place only once the
/// session file was written, and only then adopted (the file's path and saved state): a
/// cancelled or failed save leaves the files on disk and the open files as they were.
#[derive(Clone, Debug)]
pub struct SourceWrite {
    pub id: u64,
    pub path: PathBuf,
    /// This save's own mark (`next_save_token`: the process, the time and a count, so it is
    /// unique across runs too): its staging and backup files carry it, so a save never takes
    /// another save's backup (one a failed save left the audio in) for its own.
    pub token: String,
    /// The file's own path when the save was planned (writing over it is expected).
    pub own: Option<PathBuf>,
    pub data: Arc<AudioData>,
    pub bits: u16,
    pub float: bool,
    pub bwf: bool,
    pub meta: std::collections::BTreeMap<String, String>,
}

impl SourceWrite {
    /// The staging file beside the target (same folder, so the move into place is a rename).
    pub fn staged(&self) -> PathBuf {
        let stem = crate::library::stem_or(&self.path, "");
        self.path.with_file_name(format!("{stem}.saving-{}.wav", self.token))
    }
    /// Where the file being replaced waits until the session file is written (put back if it
    /// is not).
    pub fn backup(&self) -> PathBuf {
        let stem = crate::library::stem_or(&self.path, "");
        self.path.with_file_name(format!("{stem}.replaced-{}.wav", self.token))
    }
}

/// A fresh mark for one session save's staging and backup files, unique across runs (a later
/// run may get the same process id, so the time is in it too).
pub fn next_save_token() -> String {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{:x}-{t:x}-{n}", std::process::id())
}

/// (length s, curve) of the fade in and of the fade out made with the fade handles.
pub type HandleFades = [(f64, f32); 2];

pub struct AudioFile {
    pub id: u64,
    pub name: String,
    pub path: Option<PathBuf>,
    pub data: Arc<AudioData>,
    pub bits: u16,
    /// Write Broadcast Wave (bext) metadata when saving as WAV.
    pub bwf: bool,
    pub float: bool,
    pub history: Vec<(String, Arc<AudioData>)>,
    pub hist_pos: usize,
    pub saved_pos: Option<usize>,
    pub markers: Vec<Marker>,
    pub rack: Vec<EffectSlot>,
    pub rack_in_db: f32,
    pub rack_out_db: f32,
    pub rack_mix: f32,
    pub rack_power: bool,
    /// Which channels edits and effects apply to (Edit > Enable Channels).
    pub enabled_ch: Vec<bool>,
    pub view: (f64, f64),
    pub selection: Option<(f64, f64)>,
    /// Metadata fields (Metadata panel): RIFF INFO keys, "bext.*", "ixml.*", "cart.*", "xmp.*".
    pub meta: std::collections::BTreeMap<String, String>,
    /// Spectral selection (marquee, lasso or paintbrush) over the spectral display.
    pub spec_sel: Option<crate::spectral::SpecShape>,
    pub cursor: f64,
    pub peaks: Peaks,
    pub peaks_ptr: usize,
    pub version: u64,
    /// Peak pyramids of recent history states, so Undo/Redo never rebuilds them.
    pub peaks_cache: Vec<(usize, Peaks)>,
    /// The fades made with the fade handles: the history step they made (known by its audio,
    /// not by its place or label) and (length s, curve) of the fade in and the fade out. They
    /// stay adjustable while that step is the current one (ISSUES #625:
    /// a later "Fade" step at the same place was taken for them and cut away).
    pub fades: Option<(std::sync::Weak<AudioData>, HandleFades)>,
    /// The disk identity of `path` (`library::file_id`), kept from when the file was opened or
    /// saved, so a write guard never asks the disk about every open file (REVIEW item 280).
    pub disk_id: std::sync::Mutex<Option<(PathBuf, Option<crate::library::FileId>)>>,
    /// The markers each history step had (beside `history`), so Undo and Redo bring the
    /// markers back with the audio (REVIEW item 138).
    pub marker_hist: Vec<Vec<Marker>>,
    /// The effects rack each history step had (beside `history`), so Undo and Redo take back a
    /// setting changed in the Rack Effect window, an effect added or removed (ISSUES #803).
    pub rack_hist: Vec<Vec<EffectSlot>>,
    /// The bit depth and float flag each history step had (beside `history`), so Undo after
    /// Convert Sample Type saves at the old depth again (ISSUES.md #426). Steps not listed keep
    /// the file's.
    pub fmt_hist: Vec<(u16, bool)>,
    /// The step at `hist_pos` was just made: marker changes made with it (an edit that moved
    /// the markers) belong to it, not to a step of their own.
    pub fresh_step: bool,
    /// Its audio is still being decoded: the history is replaced when it arrives, so edits are
    /// refused until then (ISSUES #633: an edit made meanwhile vanished with its undo step).
    pub importing: bool,
    /// An edit was refused while importing; the app says so once (`tick_imports`).
    pub refused_edit: bool,
    /// Only part of the file on disk could be read when it opened: Save does not write over
    /// the original (the rest of it would be lost); Save As can, after asking (ISSUES #371).
    pub partial_read: bool,
}

#[cfg(test)]
thread_local! {
    /// For tests: every `AudioFile::push` on this thread is refused (as for a file still loading).
    pub(crate) static REFUSE_PUSH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl AudioFile {
    /// Its rack's gains, mix and power, as the engine takes them.
    pub fn rack_opts(&self) -> crate::engine::FileRackOpts {
        (self.rack_in_db, self.rack_out_db, self.rack_mix, self.rack_power)
    }

    /// Keep the markers in the undo history: a change since the current step (a marker added,
    /// moved, renamed or removed) becomes a step of its own once no mouse button is held, or
    /// part of an edit made in the same frame (REVIEW item 138).
    pub fn marker_catch_up(&mut self, pointer_down: bool) {
        if self.importing || self.hist_pos >= self.history.len() {
            return;
        }
        if self.marker_hist.len() != self.history.len() {
            self.marker_hist = vec![self.markers.clone(); self.history.len()];
            return;
        }
        if self.marker_hist.get(self.hist_pos) == Some(&self.markers) {
            self.fresh_step = false;
            return;
        }
        if std::mem::take(&mut self.fresh_step) {
            if let Some(m) = self.marker_hist.get_mut(self.hist_pos) {
                *m = self.markers.clone();
            }
            return;
        }
        if pointer_down {
            return;
        }
        // a step with the same audio (shared, not copied) and the new markers
        let data = self.data.clone();
        self.drop_saved_past_pos();
        self.history.truncate(self.hist_pos + 1);
        self.marker_hist.truncate(self.hist_pos + 1);
        self.history.push(("Edit Markers".to_string(), data));
        self.marker_hist.push(self.markers.clone());
        self.rack_hist.truncate(self.hist_pos + 1);
        self.rack_hist.resize(self.history.len(), self.rack.clone());
        self.note_fmt();
        self.hist_pos += 1;
        // the markers are kept in the file's metadata: the file differs from what is saved
        if self.saved_pos == Some(self.hist_pos - 1) {
            self.saved_pos = None;
        }
    }

    /// A step of its own for the markers as they are now (the audio shared, not copied), named
    /// `label`, as an edit of the markers made through the editor gets.
    pub fn push_marker_step(&mut self, label: &str) {
        if self.importing || self.hist_pos >= self.history.len() {
            return;
        }
        let data = self.data.clone();
        self.drop_saved_past_pos();
        self.rack_hist.truncate(self.hist_pos + 1);
        self.history.truncate(self.hist_pos + 1);
        self.marker_hist.truncate(self.hist_pos + 1);
        self.history.push((label.to_string(), data));
        self.marker_hist.push(self.markers.clone());
        self.rack_hist.resize(self.history.len(), self.rack.clone());
        self.note_fmt();
        self.hist_pos += 1;
        self.fresh_step = false;
        if self.saved_pos == Some(self.hist_pos - 1) {
            self.saved_pos = None;
        }
    }

    /// The disk identity kept for this file's path: `None` when none was kept for it yet (never
    /// looked up, or the path changed since), `Some(None)` when it could not be found. No disk.
    pub fn kept_identity(&self) -> Option<Option<crate::library::FileId>> {
        let p = self.path.as_deref()?;
        let kept = crate::console::lock(&self.disk_id);
        kept.as_ref().filter(|(q, _)| q == p).map(|(_, v)| *v)
    }

    /// Keep `v` as this file's disk identity (looked up elsewhere: an import worker).
    pub fn keep_identity(&self, v: Option<crate::library::FileId>) {
        if let Some(p) = self.path.as_deref() {
            *crate::console::lock(&self.disk_id) = Some((p.to_path_buf(), v));
        }
    }

    /// Keep the identity an import's worker looked up. A failed lookup there (a slow share, a
    /// locked file) is not kept: the file counts as never looked up, so the write guards ask
    /// once more (docs/PATHS-AND-RECENT.md, P2 write guards; REVIEW item 299).
    pub fn keep_import_identity(&self, v: Option<crate::library::FileId>) {
        if v.is_some() {
            self.keep_identity(v);
        }
    }

    /// Look this file's disk identity up now (with `id`) and keep it.
    pub fn lookup_identity(
        &self,
        id: &dyn Fn(&std::path::Path) -> Option<crate::library::FileId>,
    ) -> Option<crate::library::FileId> {
        let v = id(self.path.as_deref()?);
        self.keep_identity(v);
        v
    }

    /// Look this file's disk identity up again (it was just written).
    pub fn refresh_disk_identity(&self) {
        self.lookup_identity(&crate::library::file_id);
    }

    pub fn new(
        id: u64,
        name: String,
        path: Option<PathBuf>,
        data: AudioData,
        bits: u16,
        float: bool,
        label: &str,
    ) -> Self {
        Self::new_inner(id, name, path, data, bits, float, label, None)
    }

    /// Take peaks that were built on a worker thread. A long clip must never pay for a second
    /// peak pyramid on the interface thread just because it finished importing.
    #[allow(clippy::too_many_arguments)] // a file's parts, as every importer hands them over
    pub fn new_with_peaks(
        id: u64,
        name: String,
        path: Option<PathBuf>,
        data: AudioData,
        bits: u16,
        float: bool,
        label: &str,
        peaks: Peaks,
    ) -> Self {
        Self::new_inner(id, name, path, data, bits, float, label, Some(peaks))
    }

    #[allow(clippy::too_many_arguments)] // a file's parts, as every importer hands them over
    fn new_inner(
        id: u64,
        name: String,
        path: Option<PathBuf>,
        data: AudioData,
        bits: u16,
        float: bool,
        label: &str,
        peaks: Option<Peaks>,
    ) -> Self {
        let data = Arc::new(data);
        let ptr = Arc::as_ptr(&data) as usize;
        let dur = data.duration().max(0.001);
        let nch = data.channels();
        let ready = peaks.is_some();
        let mut f = AudioFile {
            id,
            name,
            path: path.clone(),
            data: data.clone(),
            bits,
            bwf: false,
            float,
            history: vec![(label.to_string(), data)],
            hist_pos: 0,
            saved_pos: if path.is_some() { Some(0) } else { None },
            markers: vec![],
            rack: vec![],
            rack_in_db: 0.0,
            rack_out_db: 0.0,
            rack_mix: 1.0,
            rack_power: true,
            enabled_ch: vec![true; nch],
            view: (0.0, dur),
            selection: None,
            meta: Default::default(),
            spec_sel: None,
            cursor: 0.0,
            peaks: peaks.unwrap_or_default(),
            peaks_ptr: if ready { ptr } else { 0 },
            version: 1,
            peaks_cache: vec![],
            fades: None,
            disk_id: Default::default(),
            marker_hist: vec![vec![]],
            rack_hist: vec![vec![]],
            fmt_hist: vec![],
            // the markers it opens with (cue points, set just after) belong to its first step
            fresh_step: true,
            importing: false,
            refused_edit: false,
            partial_read: false,
        };
        if !ready {
            f.refresh_peaks();
        }
        f
    }
    pub fn dirty(&self) -> bool {
        let Some(s) = self.saved_pos else { return true };
        if s == self.hist_pos {
            return false;
        }
        // a step that changed only what the file doesn't keep (the effects rack): the same audio,
        // markers and format as the saved step leave it saved (ISSUES #803)
        let fmt = |i: usize| self.fmt_hist.get(i).copied().unwrap_or((self.bits, self.float));
        let same_audio = self.history.get(s).zip(self.history.get(self.hist_pos)).is_some_and(|(a, b)| Arc::ptr_eq(&a.1, &b.1));
        !(same_audio && self.marker_hist.get(s) == self.marker_hist.get(self.hist_pos) && fmt(s) == fmt(self.hist_pos))
    }

    /// Keep the effects rack in the undo history: a change since the current step (a setting in
    /// the Rack Effect window, an effect added, removed or moved) becomes a step of its own once
    /// no mouse button is held, so a slider's drag is one step (ISSUES #803).
    pub fn rack_catch_up(&mut self, pointer_down: bool) {
        if self.importing || self.hist_pos >= self.history.len() {
            return;
        }
        if self.rack_hist.len() != self.history.len() {
            self.rack_hist = vec![self.rack.clone(); self.history.len()];
            return;
        }
        if self.rack_hist.get(self.hist_pos) == Some(&self.rack) || pointer_down {
            return;
        }
        // a step with the same audio (shared, not copied), markers and format, and the new rack
        let data = self.data.clone();
        self.drop_saved_past_pos();
        self.history.truncate(self.hist_pos + 1);
        self.marker_hist.truncate(self.hist_pos + 1);
        self.rack_hist.truncate(self.hist_pos + 1);
        self.history.push(("Effects Rack".to_string(), data));
        self.marker_hist.push(self.markers.clone());
        self.rack_hist.push(self.rack.clone());
        self.note_fmt();
        self.hist_pos += 1;
    }
    pub fn refresh_peaks(&mut self) {
        let p = Arc::as_ptr(&self.data) as usize;
        if p == self.peaks_ptr {
            return;
        }
        // keep the outgoing pyramid for Undo/Redo (only states still in the history)
        if self.peaks_ptr != 0 && !self.peaks.is_empty() {
            let old = std::mem::take(&mut self.peaks);
            self.peaks_cache.retain(|(q, _)| *q != self.peaks_ptr);
            self.peaks_cache.push((self.peaks_ptr, old));
        }
        let live: Vec<usize> = self
            .history
            .iter()
            .map(|(_, d)| Arc::as_ptr(d) as usize)
            .collect();
        self.peaks_cache.retain(|(q, _)| live.contains(q));
        while self.peaks_cache.len() > 6 {
            self.peaks_cache.remove(0);
        }
        self.peaks = match self.peaks_cache.iter().position(|(q, _)| *q == p) {
            Some(i) => self.peaks_cache.remove(i).1,
            None => Peaks::build(&self.data),
        };
        self.peaks_ptr = p;
    }

    /// The handle fades when they are still the latest edit: (base history state, fades).
    pub fn live_fades(&self) -> Option<(usize, [(f64, f32); 2])> {
        let (step, f) = self.fades.as_ref()?;
        // the weak pointer keeps its allocation, so no later step can share its address
        let ok = self.hist_pos > 0
            && self
                .history
                .get(self.hist_pos)
                .is_some_and(|h| std::ptr::eq(step.as_ptr(), Arc::as_ptr(&h.1)));
        ok.then(|| (self.hist_pos.saturating_sub(1), *f))
    }

    /// Set the handle fades: re-applied from the state before them, as one undoable step.
    pub fn set_fades(&mut self, fades: [(f64, f32); 2], label: &str) {
        if self.importing {
            self.refused_edit = true;
            return;
        }
        let base = self.live_fades().map(|(b, _)| b).unwrap_or(self.hist_pos);
        let Some(src) = self.history.get(base).map(|h| h.1.clone()) else {
            return;
        };
        let mut d = (*src).clone();
        let n = d.frames();
        let r = d.rate as f64;
        let [(lin, pin), (lout, pout)] = fades;
        let kin = ((lin.max(0.0) * r) as usize).min(n);
        let kout = ((lout.max(0.0) * r) as usize).min(n);
        if kin > 0 {
            crate::dsp::fade_pow(&mut d, 0, kin, true, pin);
        }
        if kout > 0 {
            crate::dsp::fade_pow(&mut d, n - kout, n, false, pout);
        }
        self.hist_pos = base;
        if kin == 0 && kout == 0 {
            // both handles back at the edges: the fades are gone (a saved state among the
            // states cut away is gone with them)
            self.drop_saved_past_pos();
            self.history.truncate(base + 1);
            self.marker_hist.truncate(base + 1);
            self.fades = None;
            self.set_data(src);
            return;
        }
        self.push(label, d);
        // the step just made, known by its audio (push may have dropped old states)
        self.fades = self.history.get(self.hist_pos).map(|h| (Arc::downgrade(&h.1), fades));
    }
    /// The saved state is one of the redo steps about to be cut away: no state of the history
    /// is on disk any more. Without this a new edit after Undo took the saved state's place, and
    /// the file looked saved (no Save prompt on close) while its newest edit was not on disk.
    fn drop_saved_past_pos(&mut self) {
        if self.saved_pos.is_some_and(|s| s > self.hist_pos) {
            self.saved_pos = None;
        }
    }
    /// A new history step `label` holding `data`; false when it was refused (the file is still
    /// loading), with nothing changed.
    pub fn push(&mut self, label: &str, data: AudioData) -> bool {
        #[cfg(test)]
        if REFUSE_PUSH.with(std::cell::Cell::get) {
            return false;
        }
        if self.importing {
            self.refused_edit = true;
            return false;
        }
        // a rack change not in the history yet (the Rack Effect window's edit) is a step of its
        // own first: the audio edit took it into its step, and Undo of the edit undid both
        // (ISSUES #811)
        self.rack_catch_up(false);
        let data = Arc::new(data);
        self.drop_saved_past_pos();
        self.history.truncate(self.hist_pos + 1);
        self.history.push((label.to_string(), data.clone()));
        self.marker_hist.resize(self.history.len() - 1, self.markers.clone());
        self.marker_hist.push(self.markers.clone());
        self.rack_hist.resize(self.history.len() - 1, self.rack.clone());
        self.rack_hist.push(self.rack.clone());
        self.note_fmt();
        self.hist_pos += 1;
        self.fresh_step = true;
        // the history keeps the steps Preferences > Memory asks for, within a memory budget
        let bytes = |h: &[(String, Arc<AudioData>)]| {
            h.iter()
                .map(|(_, d)| d.ch.iter().map(|c| c.len() * 4).sum::<usize>())
                .sum::<usize>()
        };
        while self.history.len() > 2
            && (self.history.len() > crate::prefs::undo_limit() + 1
                || bytes(&self.history) > crate::prefs::UNDO_MEMORY_BUDGET)
        {
            self.history.remove(0);
            if !self.marker_hist.is_empty() {
                self.marker_hist.remove(0);
            }
            if !self.rack_hist.is_empty() {
                self.rack_hist.remove(0);
            }
            if !self.fmt_hist.is_empty() {
                self.fmt_hist.remove(0);
            }
            self.hist_pos -= 1;
            self.saved_pos = self.saved_pos.and_then(|s| s.checked_sub(1));
        }
        self.set_data(data);
        true
    }
    /// The format of the step just pushed (the last in `history`), the steps before it kept.
    fn note_fmt(&mut self) {
        let n = self.history.len().saturating_sub(1);
        self.fmt_hist.resize(n, (self.bits, self.float));
        self.fmt_hist.push((self.bits, self.float));
    }

    /// Its sample rate and bit depth (32 for float), as a session has them.
    pub fn format(&self) -> (u32, u16) {
        (self.data.rate, if self.float { 32 } else { self.bits })
    }

    /// A save format chosen without an edit step of its own (Properties' Save Format, a file
    /// taken into a session's format): it holds for the steps since the last Convert Sample
    /// Type, so Undo and Redo keep it (they brought back the format before the choice and Save
    /// wrote that, ISSUES.md #611). Steps before a conversion keep theirs.
    pub fn choose_format(&mut self, bits: u16, float: bool) {
        if (self.bits, self.float) == (bits, float) {
            return;
        }
        self.keep_fmt();
        (self.bits, self.float) = (bits, float);
        let from = self.history.iter().rposition(|(l, _)| l.starts_with("Convert Sample Type")).unwrap_or(0);
        for e in self.fmt_hist.iter_mut().skip(from) {
            *e = (bits, float);
        }
    }

    /// Record the format of the steps so far before it changes (Convert Sample Type).
    pub fn keep_fmt(&mut self) {
        let n = self.history.len();
        self.fmt_hist.resize(n, (self.bits, self.float));
    }

    pub fn set_data(&mut self, data: Arc<AudioData>) {
        self.data = data;
        self.version += 1;
        let dur = self.data.duration();
        self.cursor = self.cursor.min(dur);
        if let Some((a, b)) = self.selection {
            if a >= dur {
                self.selection = None;
            } else {
                self.selection = Some((a, b.min(dur)));
            }
        }
        if self.view.1 - self.view.0 > dur.max(0.001) * 1.0001 || self.view.0 > dur {
            self.view = (0.0, dur.max(0.001));
        }
        self.refresh_peaks();
    }
    pub fn goto_history(&mut self, pos: usize) {
        if pos < self.history.len() {
            self.hist_pos = pos;
            let d = self.history[pos].1.clone();
            self.set_data(d);
            // the markers as they were at that step
            if let Some(m) = self.marker_hist.get(pos) {
                self.markers = m.clone();
            }
            // and the effects rack (ISSUES #803)
            if self.rack_hist.len() == self.history.len()
                && let Some(r) = self.rack_hist.get(pos)
            {
                self.rack = r.clone();
            }
            if let Some(&(bits, float)) = self.fmt_hist.get(pos) {
                (self.bits, self.float) = (bits, float);
            }
            self.fresh_step = false;
        }
    }
    /// Frame range of the selection or the whole file. A selection of no length (made any way)
    /// is the empty range at its place, never the whole file (ISSUES.md #542).
    /// A selection with at least one frame in it. A zero-length one (Select to Start at 0,
    /// Select to End at the end, an empty paste) selects nothing: Crop, Cut, Copy and the
    /// processes leave the file and the clipboard alone (ISSUES.md #614).
    pub fn selects_nothing(&self) -> bool {
        self.selection.is_some() && {
            let (a, b) = self.range();
            b <= a
        }
    }

    pub fn range(&self) -> (usize, usize) {
        let r = self.data.rate as f64;
        let n = self.data.frames();
        match self.selection {
            Some((a, b)) if b > a => {
                let s = ((a * r).round() as usize).min(n);
                (s, ((b * r).round() as usize).min(n).max(s))
            }
            Some((a, _)) => {
                let s = ((a * r).round() as usize).min(n);
                (s, s)
            }
            None => (0, n),
        }
    }
    pub fn size_bytes(&self) -> u64 {
        let bps = if self.float {
            4
        } else {
            (self.bits as u64 / 8).max(1)
        };
        self.data.frames() as u64 * self.data.channels() as u64 * bps
    }
}

pub enum Dialog {
    /// Name a new workspace (saved from the current layout).
    NewWorkspace {
        name: String,
    },
    /// Rename order / delete the person's workspaces.
    EditWorkspaces,
    /// Rename the marker nearest the playhead (index in the marker list), known again on OK by
    /// its file (None: the session's) and time (ISSUES #428).
    RenameMarker {
        index: usize,
        name: String,
        file: Option<u64>,
        time: f64,
    },
    /// Rename a track from the Multitrack menu, known again on OK by its id (None: by place).
    RenameTrack {
        index: usize,
        name: String,
        id: Option<u64>,
    },
    /// Multiply the selection's level by a dB amount.
    Gain {
        db: f32,
    },
    /// Batch Processor: many files, one preset, one output folder.
    Batch {
        inputs: Vec<String>,
        preset: usize,
        out_dir: String,
        suffix: String,
        result: String,
    },
    /// Pick a track's colour (track id, colour being edited); a track group's colour when the
    /// id is a group's (ids come from one counter).
    TrackColor {
        track: u64,
        color: [u8; 3],
    },
    /// Delete a track group: its tracks stay unless `tracks` is ticked.
    DeleteGroup {
        group: u64,
        tracks: bool,
    },
    /// Name a script to save it (or rename the saved script `rename`).
    ScriptName {
        name: String,
        rename: Option<PathBuf>,
    },
    /// Delete a saved script (asked first).
    ScriptDelete {
        path: PathBuf,
    },
    /// The Script window's text is not saved: discard it for `then`?
    ScriptDiscard {
        then: crate::script_panel::ScriptAfter,
    },
    /// A file going into the session has another sample rate or bit depth than the session.
    /// `waiting`: that file's entry in the waiting list. `choice`: 1 convert the file, 2 change the
    /// session, 3 keep it as it is (plays at the wrong speed).
    RateMismatch {
        waiting: Waiting,
        choice: u8,
    },
    NewFile {
        name: String,
        rate: u32,
        channels: usize,
        bits: u16,
        make_default: bool,
    },
    /// Writing a file over a path that already exists: "Replace" saves, "Don't Replace" cancels.
    ConfirmReplace {
        id: u64,
        path: PathBuf,
    },
    /// Open Recent > Clear Missing found these entries missing (their folders answered, the
    /// files aren't in them): Remove them, or Cancel. `list_version` is the list's change count then.
    ClearMissing {
        paths: Vec<PathBuf>,
        list_version: u64,
    },
    /// An Open Recent session that could not be opened (rule R2 kept its entry): OK, or
    /// Remove from List.
    RecentUnopened {
        path: PathBuf,
        why: String,
    },
    /// Saving the session (`uid`) over a session file that already exists.
    ConfirmReplaceSession {
        path: PathBuf,
        uid: u64,
    },
    NewSession {
        name: String,
        rate: u32,
        tracks: usize,
        folder: String,
        bits: u16,
        mix: u8,
        make_default: bool,
    },
    Effect {
        effect: Effect,
        preview: bool,
    },
    Normalize {
        db: f32,
    },
    Fade {
        fade_in: bool,
        curve: FadeCurve,
    },
    Speed {
        ratio: f32,
        semis: f32,
        mode: u8,
    },
    /// Export Video with Mix: the sound from `a0` to `a1` (session or file seconds) under the
    /// picture from `v0` to `v1` (seconds into the video). `follow`: the picture takes the
    /// sound's times.
    /// A video export finished: where it went ("Show in Folder" reveals it).
    VideoExported(PathBuf),
    ExportVideo {
        a0: f64,
        a1: f64,
        v0: f64,
        v1: f64,
        follow: bool,
        sound_len: f64,
        video_len: f64,
    },
    Loudness {
        target: f32,
    },
    NoiseReduction {
        amount: f32,
        reduce_db: f32,
    },
    Tone {
        freq: f32,
        wave: Wave,
        db: f32,
        secs: f32,
    },
    Noise {
        color: NoiseColor,
        db: f32,
        secs: f32,
    },
    InsertSilence {
        secs: f32,
    },
    Convert {
        rate: u32,
        channels: usize,
        bits: u16,
    },
    /// Declare a different sample rate without moving any samples.
    InterpretSampleRate {
        rate: u32,
    },
    /// Split the file into low / mid / high band files. `cross[..bands-1]` are the crossovers.
    FrequencySplit {
        bands: usize,
        cross: [f32; 3],
    },
    /// Text to speech into a new file. Empty voice uses the system default. `tab` 0 is the
    /// system voice, 1 the vocal-tract synthesizer.
    Speech {
        text: String,
        voice: String,
        rate: i32,
        /// Pitch shift of the system voice in semitones.
        pitch: f32,
        tab: u8,
        tract: crate::tract::TractParams,
    },
    /// The imported video is not standard Rec.709 8-bit colour: offer to convert the preview.
    ColorSpace {
        path: PathBuf,
        why: String,
    },
    Preferences,
    /// Fade Envelope (amplitude 0..1) or Gain Envelope (dB) over the selection.
    Envelope {
        gain: bool,
        points: Vec<(f32, f32)>,
    },
    DeleteSilence {
        thr_db: f32,
        min_s: f32,
        keep_s: f32,
    },
    MarkAudio {
        thr_db: f32,
        min_s: f32,
    },
    PitchBender {
        start_st: f32,
        end_st: f32,
    },
    Dtmf {
        digits: String,
        tone_ms: f32,
        pause_ms: f32,
        db: f32,
    },
    ClickPop {
        sensitivity: f32,
    },
    PluginManager,
    About,
    Shortcuts,
    Message(String, String),
    /// Export Audio File / Export Multitrack Mixdown.
    Export(crate::export::ExportOpts),
    /// Effects > Special > Doppler Shifter (process).
    Doppler(crate::export::Doppler),
    /// Effects > Noise Reduction / Restoration > Sound Remover (process).
    SoundRemover {
        reduce_db: f32,
        strength: f32,
    },
}

pub struct Essential {
    /// Opened from a clip in the Multitrack editor: Back returns to the session.
    pub from_session: bool,
    pub kind: usize,
    pub loudness: bool,
    pub loudness_target: f32,
    pub reduce_noise: bool,
    pub noise_amount: f32,
    pub rumble: bool,
    pub dehum: bool,
    pub hum_freq: f32,
    pub dynamics: bool,
    pub dyn_amount: f32,
    pub eq: bool,
    pub eq_preset: usize,
    pub reverb: bool,
    pub reverb_amount: f32,
    pub width: bool,
    pub width_amount: f32,
}

impl Default for Essential {
    fn default() -> Self {
        Essential {
            from_session: false,
            kind: 0,
            loudness: true,
            loudness_target: -23.0,
            reduce_noise: false,
            noise_amount: 5.0,
            rumble: false,
            dehum: false,
            hum_freq: 50.0,
            dynamics: false,
            dyn_amount: 5.0,
            eq: false,
            eq_preset: 0,
            reverb: false,
            reverb_amount: 3.0,
            width: false,
            width_amount: 5.0,
        }
    }
}

/// Amplitude Statistics worked out: (file version, history position, selection key), the rows
/// (title, values), and the channel count.
pub type StatsCache = ((usize, usize, usize), Vec<(String, Vec<String>)>, usize);
/// Pre-rendered tracks: what they were worked out for, and each track's content key.
pub type PrerenderKeys = ((u64, u64, usize), std::collections::HashMap<u64, u64>);

pub struct App {
    pub engine: Engine,
    pub mode: Mode,
    pub tool: Tool,
    /// The editor surface's widget id, declared to craft-ui's runtime as the window's document
    /// canvas (`host_canvas`) while it shows: the keys a focused editor takes stay in egui.
    pub editor_canvas: Option<egui::Id>,
    pub files: Vec<AudioFile>,
    pub current: Option<u64>,
    pub selected_file: Option<u64>,
    /// Folder of the first file opened/imported: the default-save mode "Where the first imported file is".
    pub first_import_dir: Option<PathBuf>,
    /// Folder the last file was saved into: the default-save mode "Where the last file was saved".
    pub last_saved_dir: Option<PathBuf>,
    /// The Files panel's multi-selection: a plain click selects one, Shift+click selects the
    /// range from the last selection to the clicked file, Ctrl+click toggles the file.
    pub files_sel: Vec<u64>,
    pub next_id: u64,
    pub session: Option<Session>,
    pub session_hist: Vec<(String, crate::session::HistState)>,
    /// The session revision last compared with the undo history (see `session_hist_catch_up`).
    pub session_hist_seen: u64,
    /// Steps the session history really took (one added, or the current one renamed): the
    /// assistant's change list watches it. `session_hist_seen` also moves when the session is
    /// only touched, which listed an edit that never happened (ISSUES #750).
    pub session_steps: u64,
    pub session_hist_pos: usize,
    pub clipboard: Option<AudioData>,
    /// Edit > Set Current Clipboard: the four clipboards not in use.
    pub clipboards: crate::menus_more::Clipboards,
    /// A copied multitrack clip (Ctrl+C / Ctrl+V in Multitrack).
    pub clip_clipboard: Option<crate::session::Clip>,
    /// A rendered preview playing instead of the file (Stretch and Pitch).
    pub preview_audio: Option<Arc<AudioData>>,
    pub files_tab: FilesTab,
    pub center_tab: CenterTab,
    pub panels: Panels,
    pub ws: crate::workspace::Workspaces,
    pub spectral: bool,
    /// Spectral Pitch Display in the Waveform Editor.
    pub pitch_display: bool,
    pub time_format: TimeFormat,
    pub dialog: Option<Dialog>,
    pub status: String,
    pub play_origin: f64,
    pub return_on_stop: bool,
    pub auto_scroll: bool,
    pub was_playing: bool,
    pub recording_at: Option<(f64, Option<usize>)>,
    /// The file a Waveform recording goes into: the one current when it began (ISSUES #630:
    /// a file switched to meanwhile got the take, at the old file's time).
    pub recording_file: Option<u64>,
    pub noise_profile: Option<NoiseProfile>,
    /// Sound Remover: the sound model learned from a selection.
    pub sound_model: Option<NoiseProfile>,
    pub essential: Essential,
    pub media_dir: Option<PathBuf>,
    pub media_entries: Vec<(PathBuf, bool)>,
    pub media_filter: String,
    pub mix_key: (u64, u64, usize),
    pub meter_hold: [f32; 2],
    pub meter_hold_time: [f64; 2],
    /// Clip lights of the Levels meter (latched until clicked).
    pub meter_clip: [bool; 2],
    pub drag_state: crate::ui_wave::DragState,
    pub multi_drag: crate::ui_multi::MultiDrag,
    /// Edit > Preferences.
    pub prefs: crate::prefs::Prefs,
    /// The preferences being edited (OK applies them) and the category shown.
    pub prefs_edit: Option<(crate::prefs::Prefs, usize, String)>,
    /// The preferences as they were when the Preferences window opened: changes apply at once,
    /// Cancel puts these back.
    pub prefs_before: Option<crate::prefs::Prefs>,
    /// A .sesx save waiting on the compatibility check: (path, files, preview the conversion).
    pub sesx_pending: Option<crate::compat::Pending>,
    pub spec_cache: crate::ui_wave::SpecCache,
    pub screenshot: Option<PathBuf>,
    pub frame_count: u64,
    pub shot_requested: bool,
    pub shot_done: Arc<AtomicBool>,
    pub pending_cmd: Option<&'static str>,
    pub media_loaded: Option<PathBuf>,
    pub stats_cache: Option<StatsCache>,
    pub freq_cache: ((usize, usize, usize), Vec<Vec<f32>>),
    pub freq_size: usize,
    pub device_lists: Option<(Vec<String>, Vec<String>)>,
    pub show_env: bool,
    pub show_pan_env: bool,
    pub rack_clip_tab: bool,
    pub rack_window: Option<(crate::rack::RackTarget, usize)>,
    pub rack_entire: bool,
    /// Pre-render caches: track id -> the rendered stretch and the render that extends it.
    /// A cache follows the playhead (Preferences > Multitrack > Pre-render) or holds the whole
    /// track when it fits its share of the cap; outside it the track plays live.
    pub prerender: std::collections::HashMap<u64, PreCache>,
    /// Media the session uses that could not be found: file id -> where it was expected.
    pub offline: std::collections::HashMap<u64, crate::relink::Offline>,
    /// MCP: the server for AI assistants, its activity log and waiting requests.
    pub mcp: crate::mcp::McpState,
    /// The Relink Media window, while open.
    pub relink: Option<crate::relink::RelinkState>,
    /// When the playing mix last picked up newly rendered audio.
    pub prerender_pushed: Option<std::time::Instant>,
    /// Pre-render content hashes per track, and the (revision, file versions, file count) they
    /// were worked out for.
    pub prerender_keys: Option<PrerenderKeys>,
    /// Auto Save: when the last backup check ran, and the content fingerprint last backed up.
    pub autosave_at: Option<std::time::Instant>,
    /// The time selection a punch-in recording keeps (Preferences > Playback and Recording).
    pub punch: Option<(f64, f64)>,
    pub autosave_fp: Option<u64>,
    /// Effects Rack presets saved by the person (name, slots).
    pub user_presets: Vec<(String, Vec<EffectSlot>)>,
    pub rack_preset_name: String,
    pub rack_selected: Option<usize>,
    /// An effect being dragged to another slot of this rack (like a track by its colour strip).
    pub rack_drag: Option<(crate::rack::RackTarget, usize)>,
    /// The last repeatable command (Edit > Repeat Last Command).
    pub last_cmd: Option<String>,
    /// What Close All / Close Unused Media / Close Session and Its Media closes once the
    /// save prompt has been answered.
    pub close_after: Option<crate::filecmds::CloseAfter>,
    pub file_rack_io: bool,
    pub hosted: Option<Vec<crate::plugins::PluginEntry>>,
    /// Open plug-in editors (docked in the Plug-ins panel, or floating).
    pub plug_dock: crate::plugdock::PlugDock,
    /// A hosted plug-in slot whose generic sliders were asked for (instead of its own editor).
    pub rack_generic: Option<(crate::rack::RackTarget, usize)>,
    pub recent: Vec<PathBuf>,
    pub palette: Option<String>,
    /// Effect presets saved by the person: (effect name, preset name, settings).
    pub effect_presets: Vec<(String, String, crate::dsp::Effect)>,
    /// The Effects Rack was the last thing clicked (Delete removes its selected effect).
    pub rack_focus: bool,
    /// A slot menu's Copy / Cut / Paste Effects to run with the shortcuts' code (next frame).
    pub rack_clipboard_cmd: Option<&'static str>,
    /// The Files/Favorites browser was the last place clicked (Backspace clears its selection).
    pub files_focus: bool,
    /// Last frame's browser areas (the drop handler and clicks use them).
    pub files_drop_rects_last: Vec<egui::Rect>,
    /// What the track headers show below volume/pan: 0 inputs/outputs, 1 effects, 2 sends, 3 EQ.
    pub header_view: u8,
    /// The Multitrack Tools in the multitrack view's corner (snapping and the other modifiers)
    /// are shown.
    pub show_multitrack_tools: bool,
    /// The snapping-target checkboxes inside that window are unfolded.
    pub snap_menu_open: bool,
    /// Global clip stretching: stretch handles on every clip's top corners.
    pub stretch_mode: bool,
    /// Snapping of clips, drops and the playhead to the targets picked in the Multitrack
    /// Tools window (clip edges, markers, ruler marks, the playhead, the session start).
    pub snapping: bool,
    /// The Track EQ window open for this track id.
    pub track_eq_window: Option<u64>,
    /// Where the Effects Rack panel was drawn last frame.
    pub rack_rect: egui::Rect,
    /// Where the Effects Rack was drawn last frame (`rack_rect` is drawn afresh each frame).
    pub rack_rect_shown: egui::Rect,
    /// The layer the Effects Rack is drawn on (a floating rack's window), this frame and last.
    pub rack_layer: Option<egui::LayerId>,
    pub rack_layer_shown: Option<egui::LayerId>,
    /// Where visible, active Files/Favorites browsers were drawn last frame. Audio dropped
    /// here is only added to the browser; audio dropped on the timeline still becomes a clip.
    pub files_drop_rects: Vec<egui::Rect>,
    /// Free disk space, memory and CPU readings for the status bar.
    pub sysmon: crate::sysinfo::Monitor,
    /// Status bar items: sample type, size, duration, free space, RAM, CPU, output device.
    pub status_items: [bool; 7],
    /// Unsaved things still to ask about on closing, and whether the app quits afterwards.
    pub close_queue: Option<(Vec<crate::dock::CloseItem>, bool)>,
    /// The person answered Don't Save for the session (so the session above may replace it).
    pub session_let_go: bool,
    /// Files panel playback: loop, auto-play on selection, and the file playing.
    pub files_loop: bool,
    pub files_autoplay: bool,
    pub files_preview: Option<u64>,
    /// The person chose to close (after saving or not): let the window go.
    pub closing: bool,
    /// Audio decoding and peak building for ordinary files, off the interface thread.
    pub imports: crate::imports::ImportQueue,
    /// Files on their way into the session being edited, in the order they were given
    /// (`place_next`).
    pub pending_placements: Vec<Waiting>,
    /// The imported video's frames and import state (empty until a video is opened).
    pub video: crate::video::VideoState,
    pub video_queue: crate::video::VideoQueue,
    /// The one frame currently uploaded to the GPU, cached by index.
    pub video_tex: Option<(usize, egui::TextureHandle)>,
    /// Recording workflow, help search, background jobs and other newer features.
    pub extra: crate::extras::Extras,
}

/// A session created just by opening the Mixer: ready with tracks, so the mixer shows
/// real channel strips instead of an empty panel.
pub fn mixer_session() -> Session {
    let mut s = Session::new("Untitled Session 1", 48000, 6);
    s.bits = 24;
    s
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        screenshot: Option<PathBuf>,
        demo: bool,
        start_multi: bool,
        files: Vec<PathBuf>,
    ) -> Self {
        let timing = std::env::var_os("AUDIOCRAFT_STARTUP_TIME").is_some();
        let since = || {
            crate::STARTED
                .get()
                .map(|t| t.elapsed().as_millis())
                .unwrap_or(0)
        };
        if timing {
            eprintln!("window and renderer ready after {} ms", since());
        }
        let prefs = crate::prefs::load();
        // the person's own keyboard shortcuts
        crate::shortcuts::configure(crate::shortcuts::KeyConfig {
            overrides: prefs.shortcut_overrides.clone(),
            removed: prefs.shortcut_removed.clone(),
        });
        crate::theme::set_theme(prefs.color_theme);
        crate::theme::set_adjust(prefs.brightness, prefs.saturation);
        crate::theme::set_snap_override(prefs.snap_line_color);
        crate::par::set_limit(prefs.fx_parallel, prefs.cpu_threads);
        theme::setup(&cc.egui_ctx);
        // craft-ui's interface faces for every script (the guidelines' fonts): installed once,
        // so the craft widgets and the rest of the app measure and draw text the same way
        crate::theme::app_fonts().install(&cc.egui_ctx);
        // craft-ui's runtime on this context: the guidelines' pass hooks, command registry and
        // root env. `NoWindows` gives the window host nothing to read (AudioCraft's own shell
        // owns the window), and the root env of every pass is fed from raw_input_hook below.
        let spec = craft_ui::InstallSpec::new(
            craft_host::target::ShellInfo::current(),
            std::sync::Arc::new(craft_window::system::NoWindows),
        )
        .system(craft_ui::runtime::env::SystemReader::unwatched())
        .app_id("audiocraft");
        if let Err(e) = craft_ui::install(&cc.egui_ctx, spec) {
            eprintln!("warning: craft-ui runtime not installed: {e}");
        }
        if timing {
            eprintln!("theme ready after {} ms", since());
        }
        let mut engine = Engine::new();
        engine.start_waker(cc.egui_ctx.clone());
        // automation's processors are built off the audio thread (REVIEW item 22)
        crate::dsp::start_effect_builder();
        // the devices chosen last time (Preferences > Audio Hardware)
        engine.out_choice = Some(prefs.audio_output.clone()).filter(|s| !s.is_empty());
        engine.in_choice = Some(prefs.audio_input.clone()).filter(|s| !s.is_empty());
        engine.extra_outs = prefs.extra_outputs.clone();
        engine.extra_ins = prefs.extra_inputs.clone();
        let mut app = App {
            engine,
            mode: Mode::Waveform,
            tool: Tool::TimeSel,
            editor_canvas: None,
            files: vec![],
            current: None,
            selected_file: None,
            first_import_dir: None,
            last_saved_dir: None,
            files_sel: vec![],
            next_id: 1,
            session: None,
            session_hist: vec![],
            session_hist_pos: 0,
            session_hist_seen: 0,
            session_steps: 0,
            clipboard: None,
            clipboards: Default::default(),
            clip_clipboard: None,
            preview_audio: None,
            files_tab: FilesTab::Files,
            center_tab: CenterTab::Editor,
            panels: Panels {
                stats: false,
                freq: false,
                console: false,
            },
            ws: crate::workspace::Workspaces::load(),
            spectral: false,
            pitch_display: false,
            time_format: TimeFormat::Decimal,
            dialog: None,
            status: "Ready".into(),
            play_origin: 0.0,
            // stopping leaves the playhead where playback stopped (Preferences can change it)
            return_on_stop: false,
            auto_scroll: true,
            was_playing: false,
            recording_at: None,
            recording_file: None,
            noise_profile: None,
            sound_model: None,
            essential: Essential::default(),
            media_dir: None,
            media_entries: vec![],
            media_filter: String::new(),
            mix_key: (0, 0, 0),
            meter_hold: [0.0; 2],
            meter_hold_time: [0.0; 2],
            meter_clip: [false; 2],
            drag_state: Default::default(),
            multi_drag: Default::default(),
            spec_cache: Default::default(),
            screenshot,
            frame_count: 0,
            shot_requested: false,
            shot_done: Arc::new(AtomicBool::new(false)),
            pending_cmd: None,
            media_loaded: None,
            stats_cache: None,
            freq_cache: ((0, 0, 0), vec![]),
            freq_size: 4096,
            device_lists: None,
            show_env: true,
            show_pan_env: true,
            prefs,
            prefs_edit: None,
            prefs_before: None,
            sesx_pending: None,
            rack_clip_tab: false,
            rack_window: None,
            rack_entire: false,
            prerender: Default::default(),
            offline: Default::default(),
            relink: None,
            mcp: Default::default(),
            prerender_pushed: None,
            prerender_keys: None,
            autosave_at: None,
            punch: None,
            autosave_fp: None,
            user_presets: vec![],
            effect_presets: vec![],
            rack_focus: false,
            rack_clipboard_cmd: None,
            files_focus: false,
            files_drop_rects_last: vec![],
            header_view: 0,
            show_multitrack_tools: true,
            snap_menu_open: false,
            stretch_mode: false,
            snapping: true,
            track_eq_window: None,
            rack_rect: egui::Rect::NOTHING,
            rack_rect_shown: egui::Rect::NOTHING,
            rack_layer: None,
            rack_layer_shown: None,
            files_drop_rects: vec![],
            sysmon: Default::default(),
            status_items: [true, true, true, true, true, true, false],
            close_queue: None,
            files_loop: false,
            files_autoplay: false,
            files_preview: None,
            closing: false,
            imports: crate::imports::ImportQueue::default(),
            pending_placements: vec![],
            video: crate::video::VideoState::Empty,
            video_queue: crate::video::VideoQueue::default(),
            video_tex: None,
            extra: Default::default(),
            rack_preset_name: "(Default)".into(),
            rack_selected: None,
            rack_drag: None,
            last_cmd: None,
            close_after: None,
            session_let_go: false,
            file_rack_io: true,
            hosted: None,
            plug_dock: Default::default(),
            rack_generic: None,
            recent: load_recent(),
            palette: None,
        };
        crate::prefs::set_live(&app.prefs);
        crate::theme::set_theme(app.prefs.color_theme);
        // the Master plays on the outputs chosen in Preferences > Audio Channel Mapping
        app.apply_out_map();
        // the MIDI devices chosen in Audio Hardware (none unless chosen)
        app.engine.ctx.get_or_insert_with(|| cc.egui_ctx.clone());
        app.open_midi();
        // Preferences > Effects > plug-ins at start-up: the list from the last scan, read from
        // disk without loading any plug-in (loading them all made opening and closing slow);
        // each plug-in loads when it is first used, and Rescan looks for new ones
        if app.prefs.plugin_scan_start && app.screenshot.is_none() && !cfg!(test) {
            app.hosted = crate::plugins::saved_list();
        }
        crate::video::set_preview_res(app.prefs.video_resolution);
        app.time_format = TimeFormat::from_index(app.prefs.time_format);
        // the files AudioCraft was started with, all at once (a session first, its audio into it)
        let (files, no_files) = start_files(files);
        app.open_paths_asking(files);
        // double-clicking a session opens it in this AudioCraft, wherever it now lives, and
        // files opened from outside while it runs come to this window
        // (not the --demo window: a demonstration never takes the person's files)
        if app.screenshot.is_none() && !demo {
            crate::assoc::register_current();
            app.extra.open_requests = crate::instance::listen(cc.egui_ctx.clone());
            crate::instance::wake_for_system_opened(cc.egui_ctx.clone());
        }
        // Preferences > General > Open the last session on start-up (not when files were given)
        if no_files && !demo && app.prefs.open_last_session && app.screenshot.is_none() {
            // the newest entry only (looking through every entry on disk could hang on an
            // offline network drive); loading it says so when it is not there
            if let Some(p) = app.recent.first().cloned() {
                app.load_session(&p);
            }
        }
        if demo {
            app.load_demo();
        }
        let args: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
        if let Some(i) = args.iter().position(|a| a == "--workspace") {
            if let Some(n) = args.get(i + 1) {
                app.ws.current = n.clone();
                app.ws.layout = crate::workspace::preset(n);
            }
        } else if app.screenshot.is_some() {
            // screenshots always show the built-in Default layout
            app.ws.current = "Default".into();
            app.ws.layout = crate::workspace::preset("Default");
        }
        if args.iter().any(|a| a == "--pitch") {
            app.pitch_display = true;
        }
        if args.iter().any(|a| a == "--rms") {
            // View > Show RMS in Waveform for this run (a screenshot), not saved
            app.prefs.show_rms = true;
        }
        if std::env::args_os().any(|a| a == "--spectral") {
            // show the spectral display with a marquee selection (for screenshots)
            app.spectral = true;
            app.tool = Tool::Marquee;
            if let Some(f) = app.cur_mut() {
                f.spec_sel = Some(crate::spectral::SpecShape::Rect {
                    t0: 2.0,
                    t1: 3.2,
                    f0: 300.0,
                    f1: 2500.0,
                });
            }
        }
        // Diagnostic: open one effect editor with its default settings so the panel can be
        // rendered (and checked for crashes) without any audio file loaded.
        if let Some(i) = args.iter().position(|a| a == "--fxshot")
            && let Some(name) = args.get(i + 1) {
                let key = name
                    .to_lowercase()
                    .replace(|c: char| !c.is_alphanumeric(), "_");
                let effect = crate::dsp::Effect::all_defaults().into_iter().find(|e| {
                    e.name()
                        .to_lowercase()
                        .replace(|c: char| !c.is_alphanumeric(), "_")
                        == key
                });
                match effect {
                    Some(effect) => {
                        app.dialog = Some(Dialog::Effect {
                            effect,
                            preview: false,
                        })
                    }
                    None => eprintln!("warning: no built-in effect named '{name}'"),
                }
            }
        // Diagnostic: draw one of the creation dialogs for a screenshot check.
        if let Some(i) = args.iter().position(|a| a == "--shot-dialog") {
            match args.get(i + 1).map(String::as_str) {
                Some(page) if page.starts_with("prefs:") => {
                    app.open_prefs(page.trim_start_matches("prefs:"));
                }
                Some("file") => {
                    app.dialog = Some(Dialog::NewFile {
                        name: "Untitled 1".into(),
                        rate: 48000,
                        channels: 2,
                        bits: 32,
                        make_default: false,
                    });
                }
                Some("noise") => {
                    app.dialog = Some(Dialog::Noise {
                        color: crate::dsp::NoiseColor::Pink,
                        db: -12.0,
                        secs: 5.0,
                    });
                }
                Some("session") => {
                    let d = app.new_session_dialog();
                    app.dialog = Some(d);
                }
                // the simple form dialogs on craft-ui (docs/CRAFT-UI-TODO.md section 1)
                Some("gain") => app.dialog = Some(Dialog::Gain { db: 3.0 }),
                // section 2 of docs/CRAFT-UI-TODO.md
                Some("tone") => {
                    app.dialog = Some(Dialog::Tone { freq: 440.0, wave: crate::dsp::Wave::Sine, db: -12.0, secs: 5.0 })
                }
                Some("stretch") => app.dialog = Some(Dialog::Speed { ratio: 1.0, semis: 0.0, mode: 1 }),
                Some("noisered") => app.dialog = Some(Dialog::NoiseReduction { amount: 1.0, reduce_db: 20.0 }),
                Some("split") => {
                    app.dialog = Some(Dialog::FrequencySplit { bands: 3, cross: [300.0, 3000.0, 8000.0] })
                }
                Some("envelope") => {
                    app.dialog = Some(Dialog::Envelope { gain: false, points: vec![(0.0, 0.2), (0.5, 1.0), (1.0, 0.2)] })
                }
                Some("workspaces") => app.dialog = Some(Dialog::EditWorkspaces),
                Some("about") => app.dialog = Some(Dialog::About),
                Some("compat") => {
                    if app.session.is_none() {
                        app.session = Some(crate::app::mixer_session());
                    }
                    if let Some(sess) = app.session.clone() {
                        app.sesx_pending = Some(crate::compat::Pending {
                            path: std::path::PathBuf::from("Podcast.sesx"),
                            files: vec![],
                            copy: sess,
                            issues: vec![
                                "Track 1 volume: curved keyframes (Bezier handles)".into(),
                                "Clip \"Intro\": a shaped fade-in".into(),
                            ],
                            convert: true,
                            writes: vec![],
                            fp: 0,
                        });
                    }
                }
                Some("doppler") => app.dialog = Some(Dialog::Doppler(Default::default())),
                Some("plugins") => app.dialog = Some(Dialog::PluginManager),
                Some("export") => {
                    if app.files.is_empty() {
                        app.load_demo();
                    }
                    if let Some(id) = app.files.first().map(|f| f.id) {
                        let _ = app.open_export(crate::export::ExportSource::File(id));
                    }
                }
                Some("shortcuts") => app.dialog = Some(Dialog::Shortcuts),
                Some("fade") => {
                    app.dialog = Some(Dialog::Fade { fade_in: true, curve: crate::dsp::FadeCurve::Cosine })
                }
                Some("convert") => {
                    app.dialog = Some(Dialog::Convert { rate: 44100, channels: 2, bits: 16 })
                }
                Some("silence") => {
                    app.dialog = Some(Dialog::DeleteSilence { thr_db: -50.0, min_s: 0.5, keep_s: 0.2 })
                }
                Some("interpret") => app.dialog = Some(Dialog::InterpretSampleRate { rate: 44100 }),
                // the tool windows on craft-ui's window (docs/CRAFT-LIBS.md task 2's list)
                Some("console") => app.panels.console = true,
                Some("stats") | Some("freq") => {
                    if app.files.is_empty() {
                        app.load_demo();
                    }
                    if args.get(i + 1).map(String::as_str) == Some("stats") {
                        app.panels.stats = true;
                    } else {
                        app.panels.freq = true;
                    }
                }
                Some("rename") => {
                    app.dialog = Some(Dialog::RenameTrack { index: 0, name: "Track 1".into(), id: None })
                }
                Some("message") => {
                    app.dialog = Some(Dialog::Message(
                        "Could not open".into(),
                        "The file is not an audio file AudioCraft can read.".into(),
                    ))
                }
                Some("color") => {
                    let t = app
                        .session
                        .as_ref()
                        .and_then(|s| s.tracks.first())
                        .map(|t| (t.id, t.color));
                    if let Some((track, color)) = t {
                        app.dialog = Some(Dialog::TrackColor { track, color });
                    }
                }
                Some("close") => {
                    if app.files.is_empty() {
                        app.load_demo();
                    }
                    let items = app
                        .files
                        .iter()
                        .map(|f| crate::dock::CloseItem::File(f.id))
                        .take(2)
                        .collect();
                    app.close_queue = Some((items, false));
                }
                Some("prefs") => {
                    let cat = args
                        .get(i + 2)
                        .cloned()
                        .unwrap_or_else(|| "Multitrack".into());
                    app.open_prefs(&cat.replace('_', " "));
                }
                Some("speech") => {
                    app.dialog = Some(Dialog::Speech {
                        pitch: 0.0,
                        text: String::new(),
                        voice: String::new(),
                        rate: 0,
                        tab: 1,
                        tract: Default::default(),
                    })
                }
                Some("batch") => {
                    let _ = app.exec("file.batch_process", &cc.egui_ctx);
                }
                Some("help") => {
                    app.extra.help_query = "fade".into();
                    app.extra.help_topic = Some("help.search");
                }
                // the Command Palette with a search typed, and the AudioCraft Help window
                // (ISSUES.md #326)
                Some("palette") => app.palette = Some(String::new()),
                // the converter, with a file it would convert and FFmpeg not set up yet
                Some("converter") => {
                    app.offer_conversion(std::path::Path::new("Interview.wma"), "WMA sound");
                }
                Some("manual") => {
                    let _ = app.exec("help.manual", &cc.egui_ctx);
                }
                Some("window") => {
                    app.ws.layout.undock(crate::workspace::PanelId::Markers);
                }
                _ => {}
            }
        }
        if start_multi {
            app.switch_mode(Mode::Multitrack);
            if std::env::args_os().any(|a| a == "--mixer") {
                app.center_tab = CenterTab::Mixer;
            }
        }
        // Diagnostic: show the automation lanes and a few points so a screenshot can verify
        // the chevron's reworked purpose without changing the normal demo or saved sessions.
        if args.iter().any(|a| a == "--autoshot") {
            app.ensure_mixer_session();
            app.switch_mode(Mode::Multitrack);
            if let Some(s) = app.session.as_mut() {
                if let Some(t) = s.tracks.first_mut() {
                    t.show_vol_env = true;
                    t.height = t.height.max(120.0);
                    t.io.automation = 1;
                    t.vol_env = vec![(0.0, 0.0), (2.0, -6.0), (4.0, -12.0), (6.0, 0.0)];
                    // one curved keyframe, shown with its handles by the Direct Selection tool
                    t.auto.vol_h = vec![
                        Default::default(),
                        crate::curves::auto_handles(&t.vol_env, 1),
                        Default::default(),
                        Default::default(),
                    ];
                    let id = t.id;
                    if let Some(c) = t.clips.first_mut() {
                        c.fade_in = c.fade_in.max(0.8);
                        c.auto_in = false;
                        c.curves.fin_pts = vec![(0.35, 0.8)];
                    }
                    app.tool = Tool::Direct;
                    app.multi_drag
                        .key_sel
                        .only(crate::keys::EnvTarget::TrackVol(id), 1);
                }

                s.selected_clip = s.tracks.first().and_then(|t| t.clips.first().map(|c| c.id));
                s.selected_clips = s.selected_clip.into_iter().collect();
                s.master.show_vol_env = true;
                s.master.vol_env = vec![(0.0, 0.0), (3.0, -3.0), (6.0, 0.0)];
            }
        }
        // Diagnostic: a track group of the second and third tracks, for screenshots of how a group
        // looks (`--groupshot open|folded|selected|narrow`), without changing the normal demo
        if let Some(i) = args.iter().position(|a| a == "--groupshot") {
            let mode = args.get(i + 1).map(|s| s.as_str()).unwrap_or("open").to_string();
            if app.session.is_none() {
                app.ensure_mixer_session();
            }
            app.switch_mode(Mode::Multitrack);
            if let Some(s) = app.session.as_mut()
                && s.tracks.len() >= 3
            {
                let ids: Vec<u64> = s.tracks.iter().skip(1).take(2).map(|t| t.id).collect();
                if let Some(g) = s.group_tracks(&ids) {
                    if let Some(gm) = s.track_group_mut(g) {
                        gm.name = "Effects".into();
                    }
                    match mode.as_str() {
                        "folded" => {
                            s.set_group_folded(g, true);
                        }
                        "selected" => {
                            s.selected_track = 2;
                            s.picked_tracks = vec![s.tracks[2].id];
                        }
                        _ => {}
                    }
                }
            }
            if mode == "narrow" {
                app.prefs.track_header_w = crate::ui_multi::TRACK_HEADER_MIN_W;
            }
        }
        // the Script window's unsaved text from the last run (it survives restarting)
        app.extra.script_doc = crate::script_panel::ScriptDoc::load_draft();
        // Diagnostic: the Script window for screenshots (`--scriptshot narrow|wide|floating|error|
        // trial|assistant`), with an example in it, without changing the normal start
        if let Some(i) = args.iter().position(|a| a == "--scriptshot") {
            let mode = args.get(i + 1).map(|s| s.as_str()).unwrap_or("wide").to_string();
            if app.session.is_none() {
                app.ensure_mixer_session();
            }
            app.switch_mode(Mode::Multitrack);
            let ex = crate::script_panel::examples();
            let pick = |k: usize| ex.get(k).cloned().unwrap_or_default();
            let (desc, code) = pick(if mode == "assistant" { 1 } else { 2 });
            let d = &mut app.extra.script_doc;
            *d = crate::script_panel::ScriptDoc::new();
            d.text = code.clone();
            d.name = desc;
            d.version = 1;
            match mode.as_str() {
                "floating" => {
                    app.ws.layout.float(crate::workspace::PanelId::Script, [380.0, 140.0]);
                }
                "narrow" => {
                    app.show_panel(crate::workspace::PanelId::Script);
                    app.ws.layout.right_w = 300.0;
                }
                _ => {
                    app.show_panel(crate::workspace::PanelId::Script);
                    app.ws.layout.right_w = 640.0;
                }
            }
            match mode.as_str() {
                "error" => {
                    let bad = format!("{}session.track(\"Drms\").volume = -3\n", code);
                    app.extra.script_doc.text = bad.clone();
                    app.run_script_now(&bad, crate::script::RunOpts { name: "With an error".into(), trial: false, seed: 0 }, "With an error");
                }
                "trial" => {
                    let _ = app.run_script_now(&code, crate::script::RunOpts { name: "Trial".into(), trial: true, seed: 0 }, "Trial");
                }
                "assistant" => {
                    let d = &mut app.extra.script_doc;
                    d.own_unsaved = true;
                    d.saved_text = String::new();
                    let (adesc, acode) = pick(3);
                    d.pending = Some(crate::script_panel::AssistantVersion { text: acode, name: adesc });
                    d.note = Some("The assistant's version waits beside yours: Take It or Keep Mine".into());
                }
                _ => {}
            }
        }
        // Diagnostic: pick one whole row of clips and one row's empty spans — exactly what
        // Shift+click picks with the Move tool — so a screenshot can verify how the whole
        // selection is drawn, without changing the normal demo or saved sessions.
        if args.iter().any(|a| a == "--selshot") {
            app.switch_mode(Mode::Multitrack);
            app.tool = Tool::Move;
            if let Some(s) = app.session.as_mut() {
                if let Some(id) = s.tracks.get(1).and_then(|t| t.clips.first().map(|c| c.id)) {
                    s.select_row_clips(id);
                }
                // a point inside the row's first empty span (Shift+click picks from there)
                let t = s
                    .gaps_on(0)
                    .first()
                    .map(|(a, b)| a + (b - a).min(0.05) * 0.5)
                    .unwrap_or(0.0);
                s.select_row_gaps(0, t);
            }
        }
        app
    }

    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn load_demo(&mut self) {
        let rate = 48000;
        let mut d = AudioData::new(rate, 2, 0);
        let notes = [
            220.0, 277.18, 329.63, 440.0, 329.63, 277.18, 246.94, 293.66, 349.23, 415.30, 493.88,
            392.00,
        ];
        for (i, f) in notes.iter().enumerate() {
            let mut t = dsp::gen_tone(
                rate,
                2,
                0.75,
                *f,
                if i % 2 == 0 {
                    Wave::Sine
                } else {
                    Wave::Triangle
                },
                -6.0,
            );
            dsp::fade(&mut t, 0, 2000, true, FadeCurve::Linear);
            let n = t.frames();
            dsp::fade(&mut t, n / 3, n, false, FadeCurve::Logarithmic);
            d = d.inserted(d.frames(), &t);
        }
        let noise = dsp::gen_noise(rate, 2, d.duration() as f32, NoiseColor::Pink, -34.0);
        d = d.mixed(0, &noise, 1.0);
        let n = d.frames();
        dsp::apply_chain(
            &mut d,
            0,
            n,
            &[EffectSlot::new(Effect::Reverb { width: None,
                room: 0.5,
                damping: 0.5,
                mix: 0.2,
            })],
        );
        let id = self.add_file("Demo Melody.wav".into(), None, d, 32, true, "New File");
        if let Some(f) = self.file_mut(id) {
            f.selection = Some((1.5, 3.0));
            f.cursor = 1.5;
            f.markers.push(Marker {
                name: "Marker 01".into(),
                time: 0.75,
                duration: 0.0,
            });
            f.markers.push(Marker {
                name: "Marker 02".into(),
                time: 4.5,
                duration: 0.0,
            });
        }
        let mut beat = AudioData::new(rate, 1, 0);
        for _ in 0..8 {
            let mut k = dsp::gen_tone(rate, 1, 0.5, 60.0, Wave::Sine, -3.0);
            let n = k.frames();
            dsp::fade(&mut k, 0, n, false, FadeCurve::Logarithmic);
            beat = beat.inserted(beat.frames(), &k);
        }
        let bid = self.add_file("Demo Beat.wav".into(), None, beat, 32, true, "New File");
        let mut s = Session::new("Untitled Session 1", rate, 4);
        let len = self.file(id).map(|f| f.data.duration()).unwrap_or(1.0);
        let blen = self.file(bid).map(|f| f.data.duration()).unwrap_or(1.0);
        let c1 = s.id();
        s.tracks[0].clips.push(crate::session::Clip {
            env: vec![(0.0, 0.0), (2.5, -8.0), (4.5, 0.0)],
            pan_env: vec![(0.0, 0.0), (2.0, -0.6), (4.0, 0.6)],
            fade_in: 0.3,
            fade_out: 0.8,
            ..crate::session::Clip::new(c1, id, "Demo Melody".into(), 0.5, len)
        });
        let c2 = s.id();
        s.tracks[1].clips.push(crate::session::Clip { gain_db: -2.0, ..crate::session::Clip::new(c2, bid, "Demo Beat".into(), 0.0, blen) });
        let c3 = s.id();
        s.tracks[1].clips.push(crate::session::Clip { gain_db: -2.0, ..crate::session::Clip::new(c3, bid, "Demo Beat".into(), blen + 0.5, blen) });
        // Fit the timeline to the sample clips so the waveform fills the editor, as in
        // a session that has been opened and zoomed to the project.
        s.view = (0.0, 10.0);
        s.dirty = false;
        self.set_session(s, "New Session");
        self.current = Some(id);
    }

    // ------------------------------------------------------------ files

    /// The open file at `p` (compared as the file system does: letter case and slashes don't
    /// matter on Windows), so a source is never loaded twice under two spellings.
    pub fn file_at(&self, p: &std::path::Path) -> Option<u64> {
        // identity (rule P2): on a case-sensitive folder "kick.WAV" and "kick.wav" are two files
        self.files
            .iter()
            .find(|f| f.path.as_deref().is_some_and(|q| crate::library::same_file(q, p)))
            .map(|f| f.id)
    }
    /// The open file that writing `p` would replace (REVIEW items 106, 107, 221, 234): found by
    /// disk identity, whatever the spelling (a mapped drive or its network path, a link).
    pub fn open_file_at_write(&self, p: &std::path::Path) -> Option<u64> {
        self.open_file_at_write_except(p, None)
    }

    /// `open_file_at_write`, leaving out file `except` (the one being saved).
    pub fn open_file_at_write_except(&self, p: &std::path::Path, except: Option<u64>) -> Option<u64> {
        self.open_file_at_write_with(p, except, &crate::library::file_id)
    }

    /// The write guards' rule (docs/PATHS-AND-RECENT.md, P2 "Write guards"): rule P2 first; when
    /// it says different, the target's disk identity (looked up with `id`) against the open
    /// files': a kept one that matches, then the open files on the target's own volume (asked
    /// again, so one another program replaced since is still found) and those never looked up.
    /// Files on other volumes are never asked, so a share that went offline holds nothing up
    /// (REVIEW items 221, 280, 289). Nothing found: not open.
    pub fn open_file_at_write_with(
        &self,
        p: &std::path::Path,
        except: Option<u64>,
        id: &dyn Fn(&std::path::Path) -> Option<crate::library::FileId>,
    ) -> Option<u64> {
        let others = || self.files.iter().filter(move |f| Some(f.id) != except && f.path.is_some());
        if let Some(f) = others().find(|f| f.path.as_deref().is_some_and(|q| crate::library::same_file(q, p))) {
            return Some(f.id);
        }
        let target = id(p)?;
        if let Some(f) = others().find(|f| f.kept_identity() == Some(Some(target))) {
            return Some(f.id);
        }
        others()
            .find(|f| match f.kept_identity() {
                Some(Some(k)) => k.0 == target.0 && f.lookup_identity(id) == Some(target),
                // looked up before and not found: can't tell, never asked again
                Some(None) => false,
                None => f.lookup_identity(id) == Some(target),
            })
            .map(|f| f.id)
    }
    pub fn file(&self, id: u64) -> Option<&AudioFile> {
        self.files.iter().find(|f| f.id == id)
    }
    pub fn file_mut(&mut self, id: u64) -> Option<&mut AudioFile> {
        self.files.iter_mut().find(|f| f.id == id)
    }
    pub fn cur(&self) -> Option<&AudioFile> {
        self.current.and_then(|id| self.file(id))
    }
    pub fn cur_mut(&mut self) -> Option<&mut AudioFile> {
        let id = self.current?;
        self.file_mut(id)
    }

    pub fn add_file(
        &mut self,
        name: String,
        path: Option<PathBuf>,
        data: AudioData,
        bits: u16,
        float: bool,
        label: &str,
    ) -> u64 {
        let id = self.new_id();
        let f = AudioFile::new(id, name, path, data, bits, float, label);
        self.push_file(f)
    }

    /// Add a file whose audio and peaks were already prepared on a worker thread.
    pub fn add_prepared_file(
        &mut self,
        name: String,
        path: Option<PathBuf>,
        prepared: crate::imports::PreparedImport,
        label: &str,
    ) -> u64 {
        let id = self.new_id();
        let f = AudioFile::new_with_peaks(
            id,
            name,
            path,
            prepared.data,
            prepared.bits,
            prepared.float,
            label,
            prepared.peaks,
        );
        self.push_file(f)
    }

    fn push_file(&mut self, f: AudioFile) -> u64 {
        // no disk here: an import's identity comes from its worker, others' when a write guard
        // first needs it (REVIEW item 283)
        let id = f.id;
        self.files.push(f);
        self.current = Some(id);
        self.selected_file = Some(id);
        self.files_sel = vec![id];
        id
    }

    /// Files panel selection: plain click selects one file; Shift+click selects the range
    /// from the last selected file to this one; Ctrl+click toggles this file in the set.
    pub fn files_select(&mut self, id: u64, shift: bool, ctrl: bool) {
        let Some(pos) = self.files.iter().position(|f| f.id == id) else {
            return;
        };
        let anchor = self
            .selected_file
            .and_then(|a| self.files.iter().position(|f| f.id == a));
        if shift {
            match anchor {
                Some(a) => {
                    let (lo, hi) = (a.min(pos), a.max(pos));
                    self.files_sel = self.files[lo..=hi].iter().map(|f| f.id).collect();
                }
                None => self.files_sel = vec![id],
            }
        } else if ctrl {
            if self.files_sel.contains(&id) {
                self.files_sel.retain(|f| *f != id);
            } else {
                self.files_sel.push(id);
            }
        } else {
            self.files_sel = vec![id];
        }
        self.selected_file = if self.files_sel.is_empty() {
            None
        } else {
            Some(id)
        };
    }

    pub fn open_dialog(&mut self) {
        let mut dlg = rfd::FileDialog::new();
        for (name, exts) in App::media_dialog_filters() {
            dlg = dlg.add_filter(name, exts);
        }
        if let Some(files) = dlg.ask_files() {
            self.open_paths_asking(files);
        }
    }

    /// What AudioCraft is busy with that opening files must not interrupt (recording, an
    /// export or a background save), in words.
    pub fn busy_with(&self) -> Option<&'static str> {
        if self.is_recording() {
            Some("recording")
        } else if self.extra.export_job.is_some() {
            Some("exporting or saving")
        } else if self.extra.video_export.is_some() {
            Some("exporting a video")
        } else {
            None
        }
    }

    /// Open files the way the person asked for them (File > Open, or a double-click handed
    /// over from Explorer): never while recording or exporting, and a session that would
    /// replace one with unsaved changes asks to save them first (Save, Don't Save, Cancel).
    pub fn open_paths_asking(&mut self, paths: Vec<PathBuf>) {
        self.open_paths_with(paths, false);
    }

    /// An Open Recent entry: a session by its name, opened as File > Open opens one, without
    /// looking at the disk first (an entry on an offline share would hold the window); a load
    /// that fails says so, and its message offers Remove from List (rule R2: the entry goes by
    /// itself only when the file was read and is no session).
    pub fn open_recent(&mut self, p: PathBuf) {
        self.open_paths_with(vec![p], true);
    }

    fn open_paths_with(&mut self, paths: Vec<PathBuf>, known_session: bool) {
        if paths.is_empty() {
            return;
        }
        if let Some(what) = self.busy_with() {
            let names: Vec<String> = paths
                .iter()
                .map(|p| crate::library::file_name_of(p))
                .collect();
            self.message(
                "Not opened",
                &format!("AudioCraft is {what}, so {} was not opened. Open it again when it has finished.", names.join(", ")),
            );
            return;
        }
        let names = |ps: &[PathBuf]| -> String {
            ps.iter()
                .map(|p| crate::library::file_name_of(p))
                .collect::<Vec<_>>()
                .join(", ")
        };
        // a Save Changes question is up (closing, Close All, quitting), or an action already
        // waits for one: opening now would cut across it, so the person answers it first
        if self.close_queue.is_some() || self.close_after.is_some() || self.closing {
            self.message(
                "Not opened",
                &format!("Answer the Save Changes question first, then open {} again.", names(&paths)),
            );
            return;
        }
        let (sessions, others): (Vec<PathBuf>, Vec<PathBuf>) = if known_session {
            (paths, vec![])
        } else {
            // folders become the media inside them (a folder named like a session is a folder)
            let paths = App::expand_folders(paths);
            if paths.is_empty() {
                self.status = "There is no audio, video or session to open there.".into();
                return;
            }
            paths.into_iter().partition(|p| crate::library::is_session_file(p))
        };
        let Some(p) = sessions.first().cloned() else {
            // files only: each opens, and the editor shows the last sound asked for
            let any_audio = others.iter().any(|p| !crate::video::is_video_path(p));
            for p in &others {
                self.open_path(p);
            }
            if any_audio {
                self.switch_mode(Mode::Waveform);
            }
            return;
        };
        // every session asked for opens (the one being edited stays open, put aside; one
        // already open comes forward instead of being read again over its edits, whatever the
        // letter case or slashes, by text only: rule R3); the first one asked for is shown, and
        // the files that came with them go into it
        for q in sessions.iter().skip(1) {
            self.open_one_session(q, vec![]);
        }
        self.open_one_session(&p, others);
    }

    /// Open session `p` (its checks done) and put `files` into it, each on a track of its own
    /// after the session's tracks, from the start. If the session does not open, the files
    /// open on their own (never into the session that stays).
    pub fn open_session_with(&mut self, p: &std::path::Path, files: Vec<PathBuf>) {
        // its checks are done: straight to the loader (rule R3), never through the file
        // sorting (a disk look on the main thread, and a deleted .xml imported as audio), and
        // nothing checked on disk before it (an offline share is the load's to report)
        let e = match self.try_load_session(p) {
            Ok(()) => {
                self.add_into_session(files);
                self.switch_mode(Mode::Multitrack);
                return;
            }
            Err(e) => e,
        };
        if files.is_empty() {
            self.say_session_unopened(p, e);
            return;
        }
        // the session did not open: the files that came with it open on their own, counted
        // by what really opened (a file already open counts, one not there does not, a video
        // counts once its import has started) and shown in the Waveform Editor
        let mut opened = 0;
        for f in &files {
            let video = crate::video::is_video_path(f);
            if !video && !f.exists() {
                continue;
            }
            self.open_path(f);
            let started = if video {
                self.video.path().is_some_and(|q| crate::library::same_path(q, f))
            } else {
                self.file_at(f).is_some()
            };
            if started {
                opened += 1;
            }
        }
        if opened > 0 && files.iter().any(|f| !crate::video::is_video_path(f)) {
            self.switch_mode(Mode::Waveform);
        }
        let n = files.len();
        let more = match (opened, n) {
            (o, n) if o == n => format!(" The {n} file(s) that came with it were opened on their own."),
            (0, n) => format!(" None of the {n} file(s) that came with it could be opened."),
            (o, n) => format!(" {o} of the {n} file(s) that came with it were opened on their own."),
        };
        self.message("Not opened", &format!("{} could not be opened: {e}.{more}", p.display()));
    }

    /// Audio that came with a session goes into it: each file on a new track after the
    /// session's tracks, from the start (videos go to the Video panel).
    pub(crate) fn add_into_session(&mut self, files: Vec<PathBuf>) {
        // the files the session already uses (a project folder holds the session and its own
        // audio): they are in it already, and never added twice
        let mut used: std::collections::HashSet<u64> = self
            .session
            .iter()
            .flat_map(|s| crate::session::clip_file_ids(&s.tracks))
            .collect();
        let mut new = vec![];
        for p in files {
            if crate::video::is_video_path(&p) {
                self.open_path(&p);
                continue;
            }
            let Some(id) = self.file_to_place(&p, false) else { continue };
            if !used.insert(id) {
                // already in the session, or met earlier in this same open
                continue;
            }
            if self.imports.is_pending(id) || self.file(id).is_some_and(|f| f.data.frames() > 0) {
                new.push(id);
            }
        }
        self.place_files(&new, NEW_TRACK, 0.0, false);
    }

    /// Folders become the media inside them (sub-folders too, sorted by path); files stay as
    /// they are. Other files in a folder (images, documents...) are skipped.
    pub fn expand_folders(paths: Vec<PathBuf>) -> Vec<PathBuf> {
        fn walk(dir: &std::path::Path, depth: usize, out: &mut Vec<PathBuf>) {
            let Ok(rd) = std::fs::read_dir(dir) else {
                return;
            };
            let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
            entries.sort();
            for p in entries {
                if out.len() >= 2000 {
                    return;
                }
                if p.is_dir() {
                    if depth < 8 {
                        walk(&p, depth + 1, out);
                    }
                } else {
                    let ext = crate::library::ext_lower(&p);
                    if audio::is_audio_path(&p)
                        || crate::video::is_video_path(&p)
                        || matches!(ext.as_str(), "sesx" | "acsession" | "audiocraft")
                    {
                        out.push(p);
                    }
                }
            }
        }
        let mut out = Vec::new();
        for p in paths {
            if p.is_dir() {
                walk(&p, 0, &mut out);
            } else {
                out.push(p);
            }
        }
        out
    }

    pub fn open_path(&mut self, p: &std::path::Path) {
        self.open_path_impl(p, true);
    }

    /// Import through the Files/Favorites browser without activating the sound in an editor.
    /// Sessions and videos keep their normal special handling; audio never changes the current
    /// editor, view or transport, including when the same sound is dropped again.
    pub fn import_path_into_browser(&mut self, p: &std::path::Path) {
        self.open_path_impl(p, false);
    }

    fn open_path_impl(&mut self, p: &std::path::Path, activate_audio: bool) {
        if p.is_dir() {
            let found = App::expand_folders(vec![p.to_path_buf()]);
            if found.is_empty() {
                self.status = format!("No audio or video files in {}", p.display());
                return;
            }
            let n = found.len();
            for f in found {
                self.open_path_impl(&f, activate_audio);
            }
            self.status = format!(
                "Importing {n} files from {}",
                p.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| p.display().to_string())
            );
            return;
        }
        let ext = crate::library::ext_lower(p);
        if matches!(ext.as_str(), "acsession" | "sesx" | "audiocraft")
            || (ext == "xml" && crate::library::is_session_file(p))
        {
            // every way a session opens (a drop, Open Recent, a double-click, File > Open) goes
            // through the same checks: no question cut across, the open session never reloaded
            // over its edits, unsaved work asked about first; they end in `open_session_with`
            self.open_paths_asking(vec![p.to_path_buf()]);
            return;
        }
        // a format CraftLibs can't read (WMA, WMV, FLV, AMR...): the converter offers to
        // convert it, instead of an import that would only fail
        if let Some(what) = crate::converter::unreadable_quick(p) {
            self.offer_conversion(p, &what);
            return;
        }
        // A video always goes back to the Video panel, even if its audio was imported before.
        if crate::video::is_video_path(p) {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Video".into());
            self.start_video_import(p.to_path_buf(), &name);
            return;
        }
        let known = self.file_at(p);
        // an Offline placeholder for this file (its session opened while it was missing): the
        // audio is read into it, so its clips sound again (as Relink Media would)
        if let Some(id) = known.filter(|id| self.offline.contains_key(id)) {
            self.status = format!("Importing {} — decoding runs in the background", p.display());
            if let Some(f) = self.file_mut(id) {
                f.importing = true;
            }
            self.imports.start(id, p.to_path_buf(), None);
            return;
        }
        if let Some(id) = known {
            if activate_audio {
                self.current = Some(id);
                self.switch_mode(Mode::Waveform);
            } else {
                self.files_select(id, false, false);
            }
            return;
        }
        if activate_audio && self.video.path() != Some(p) {
            self.video = crate::video::VideoState::Empty;
            self.video_tex = None;
        }
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".into());
        // The file appears at once so the panel and a multitrack drop have something to point at.
        // Its audio and peaks arrive from the worker in tick_imports; nothing heavy runs here.
        let previous_current = self.current;
        let id = self.add_file(
            name.clone(),
            Some(p.to_path_buf()),
            AudioData::new(48000, 1, 0),
            32,
            true,
            "Importing...",
        );
        if !activate_audio {
            self.current = previous_current;
        }
        if self.first_import_dir.is_none()
            && let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
                self.first_import_dir = Some(d.to_path_buf());
            }
        self.status = format!("Importing {name} — decoding runs in the background");
        if let Some(f) = self.file_mut(id) {
            f.importing = true;
        }
        self.imports.start(id, p.to_path_buf(), None);
        if activate_audio && self.mode == Mode::Multitrack && self.session.is_none() {
            self.mode = Mode::Waveform;
        }
    }

    /// A session's media file, opened at once as a placeholder (silence, its clips in place)
    /// and decoded on a worker; its clips sound once it arrives (`tick_imports`). Returns its id.
    fn load_session_media(&mut self, p: &std::path::Path, rate: u32) -> u64 {
        let name = crate::library::file_name_of(p);
        // the file on screen in the Waveform editor stays the current one: taken by the new
        // media, the old session's file was closed with it (REVIEW item 307)
        let shown = self.current;
        let id = self.add_file(name, Some(p.to_path_buf()), AudioData::new(rate.max(1), 1, 0), 32, true, "Importing...");
        if shown.is_some_and(|c| self.file(c).is_some()) {
            self.current = shown;
        }
        self.extra.session_media.insert(id);
        self.extra.session_brought.insert(id);
        if let Some(f) = self.file_mut(id) {
            f.importing = true;
        }
        self.imports.start(id, p.to_path_buf(), self.engine.ctx.clone());
        id
    }

    /// Finish background audio imports. Decoding and the peak pyramid were built on a worker,
    /// so this only swaps in ready data and updates the status bar.
    pub fn tick_imports(&mut self, ctx: &egui::Context) {
        if !self.imports.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
        for mut event in self.imports.drain() {
            // whatever came (audio, an error, a relink), the file is not loading any more
            if !self.imports.is_pending(event.id)
                && let Some(f) = self.file_mut(event.id)
            {
                f.importing = false;
            }
            // a relink's audio (or an older import for a file a relink now points elsewhere)
            if self.extra.relinks.contains_key(&event.id) {
                self.finish_relink(event);
                continue;
            }
            // the file was pointed at another path since this import began: its audio is not
            // this file's any more
            if self
                .file(event.id)
                .and_then(|f| f.path.as_deref())
                .is_some_and(|q| !crate::library::same_path(q, &event.path))
            {
                continue;
            }
            // closed before its audio came (a replaced session's media): nothing to do, and
            // never Relink Media over another session (REVIEW item 306)
            if self.file(event.id).is_none() {
                self.extra.session_media.remove(&event.id);
                continue;
            }
            let name = self
                .file(event.id)
                .map(|f| f.name.clone())
                .unwrap_or_default();
            match event.result {
                Ok(prepared) => {
                    if let Some(f) = self.file_mut(event.id) {
                        let data = Arc::new(prepared.data);
                        let ptr = Arc::as_ptr(&data) as usize;
                        let dur = data.duration();
                        let nch = data.channels();
                        f.data = data.clone();
                        f.peaks = prepared.peaks;
                        f.peaks_ptr = ptr;
                        f.version += 1;
                        f.bits = prepared.bits;
                        f.float = prepared.float;
                        f.enabled_ch = vec![true; nch];
                        f.view = (0.0, dur.max(0.001));
                        f.cursor = 0.0;
                        f.history = vec![("Open".to_string(), data)];
                        f.marker_hist = vec![f.markers.clone()];
                        f.fmt_hist = vec![(f.bits, f.float)];
                        f.fresh_step = true;
                        f.hist_pos = 0;
                        f.saved_pos = Some(0);
                        f.partial_read = prepared.partial.is_some();
                        f.keep_import_identity(event.disk_id);
                        // read on the worker (REVIEW item 14)
                        if let Some((bwf, meta)) = event.wav_meta.take() {
                            f.bwf = bwf;
                            f.meta = meta;
                        }
                    }
                    self.status = format!("Opened {name}");
                    if let Some(why) = &prepared.partial {
                        let read = self.file(event.id).map(|f| f.data.duration()).unwrap_or(0.0);
                        self.status = format!("Opened only part of {name}");
                        self.message(
                            "Only part of the file was read",
                            &format!(
                                "{}\n\nOnly part of this file could be read: {why}. It opened with what was read ({} of audio). Save will not write over the original, so the rest of it is not lost; use File > Save As to keep what was read.",
                                event.path.display(),
                                crate::audio::fmt_time(read)
                            ),
                        );
                    }
                    // a session's media arrived: its clips sound now
                    if self.extra.session_media.remove(&event.id) {
                        self.mix_key.0 = u64::MAX;
                        self.refresh_mix(true);
                    }
                    // an Offline placeholder filled: its clips sound again
                    if self.offline.remove(&event.id).is_some() {
                        if let Some(s) = self.session.as_mut() {
                            s.touch();
                        }
                        self.mix_key.0 = u64::MAX;
                        self.refresh_mix(true);
                    }
                }
                // a session's media that can't be read: an offline placeholder keeps its clips
                Err(e) if self.extra.session_media.remove(&event.id) => {
                    if let Some(f) = self.file_mut(event.id) {
                        f.data = Arc::new(AudioData::new(f.data.rate.max(1), 1, 16));
                        f.keep_identity(None);
                    }
                    self.offline.insert(event.id, crate::relink::Offline { expected: event.path.clone() });
                    self.mix_key.0 = u64::MAX;
                    self.refresh_mix(true);
                    self.status = format!("Could not open {name}");
                    // as a load that read it at once said it: Relink Media, with the reason
                    self.media_offline_notice(1, &[format!("{}: {e}", event.path.display())]);
                }
                // an Offline placeholder that could not be filled stays (its clips are kept)
                Err(e) if self.offline.contains_key(&event.id) => {
                    self.status = format!("Could not open {name}");
                    self.message("Could not open file", &format!("{}\n\n{e}", event.path.display()));
                }
                Err(e) => {
                    self.files.retain(|f| f.id != event.id);
                    if self.current == Some(event.id) {
                        self.current = self.files.last().map(|f| f.id);
                    }
                    if self.selected_file == Some(event.id) {
                        self.selected_file = self.current;
                    }
                    self.files_sel.retain(|id| *id != event.id);
                    self.status = format!("Could not open {name}");
                    self.message(
                        "Could not open file",
                        &format!("{}\n\n{e}", event.path.display()),
                    );
                }
            }
        }
        while self.place_next().is_some() {}
        // an edit tried on a file still loading was not made: say so (once per try; after the
        // imports, so an "Opened" in the same frame does not hide it)
        let mut refused = None;
        for f in self.files.iter_mut() {
            if std::mem::take(&mut f.refused_edit) {
                refused = Some(f.name.clone());
            }
        }
        if let Some(name) = refused {
            self.status = format!("{name} is still loading: the edit was not made");
        }
    }

    /// Pick video files and import them in the background.
    pub fn import_video_dialog(&mut self) {
        let files = rfd::FileDialog::new()
            .add_filter("Video files", crate::video::VIDEO_EXTS)
            .add_filter("All files", &["*"])
            .ask_files();
        if let Some(files) = files {
            for p in files {
                self.open_path(&p);
            }
        }
    }

    /// Start a streaming video import (through CraftLibs, on its own threads): the panel shows
    /// the clip as soon as its size is known, and nothing heavy runs here.
    pub fn start_video_import(&mut self, path: PathBuf, name: &str) {
        self.video = crate::video::VideoState::Loading(path.clone());
        self.video_tex = None;
        // its sound is still to come (ISSUES #782)
        self.extra.video_sound = None;
        // the paused frame is decoded again from the file as it is now (ISSUES #784)
        if let Some(s) = &mut self.extra.seeker {
            s.forget(&path);
        }
        self.status = format!("Importing video {name}...");
        let opts = crate::video::ImportOpts {
            quality: self.prefs.video_quality,
            ..Default::default()
        };
        self.video_queue
            .start(path, opts, self.engine.ctx.clone());
        // shown for this video; it goes again at the next start unless the person keeps it
        self.ws.show_for_media(crate::workspace::PanelId::Video);
    }

    /// Take what the video workers produced since last frame: the clip's size first, then its
    /// sound (already decoded with peaks) and thumbnails in small batches.
    pub fn tick_video_import(&mut self, ctx: &egui::Context) {
        use crate::video::{VideoMsg, VideoState};
        if self.video.is_loading() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        for event in self.video_queue.drain() {
            if self.video.path() != Some(event.path.as_path()) {
                continue;
            }
            let name = event
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Video".into());
            match event.msg {
                VideoMsg::Info(info, color) => {
                    let keep_frames = matches!(&self.video, VideoState::Ready(m) if m.converted);
                    if !keep_frames {
                        let mut m = crate::video::VideoMedia::new(event.path.clone(), info);
                        m.complete = false;
                        if let Some(why) = color.problem()
                            && self.extra.color_asked.as_deref() != Some(event.path.as_path()) {
                                self.extra.color_asked = Some(event.path.clone());
                                self.show_dialog(Dialog::ColorSpace {
                                    path: event.path.clone(),
                                    why,
                                });
                            }
                        m.color = color;
                        self.video = VideoState::Ready(Box::new(m));
                        self.video_tex = None;
                        self.status =
                            format!("Importing video {name}: decoding sound and preview...");
                    }
                }
                VideoMsg::Audio(prepared, has) => {
                    let label = if has { "Video" } else { "Video (no audio)" };
                    self.extra.video_sound = Some(event.path.clone());
                    // the video imported again: its sound is already open (with any edits,
                    // and the session's clips pointing at it), so that file stays as it is
                    match self.file_at(&event.path) {
                        // an Offline placeholder for this video (its session opened while it
                        // was missing): filled with the sound, as Relink Media would
                        Some(id) if self.offline.contains_key(&id) => {
                            if let Some(idx) = self.files.iter().position(|f| f.id == id) {
                                self.files[idx] = AudioFile::new_with_peaks(
                                    id,
                                    name.clone(),
                                    Some(event.path.clone()),
                                    prepared.data,
                                    prepared.bits,
                                    prepared.float,
                                    label,
                                    prepared.peaks,
                                );
                            }
                            self.offline.remove(&id);
                            if let Some(s) = self.session.as_mut() {
                                s.touch();
                            }
                            self.mix_key.0 = u64::MAX;
                            self.refresh_mix(true);
                            self.files_select(id, false, false);
                        }
                        Some(id) => self.files_select(id, false, false),
                        None => {
                            self.add_prepared_file(name.clone(), Some(event.path.clone()), prepared, label);
                        }
                    }
                    if self.first_import_dir.is_none()
                        && let Some(d) = event.path.parent().filter(|d| !d.as_os_str().is_empty()) {
                            self.first_import_dir = Some(d.to_path_buf());
                        }
                    if self.mode == Mode::Multitrack && self.session.is_none() {
                        self.mode = Mode::Waveform;
                    }
                }
                VideoMsg::Frames(frames) => {
                    if let VideoState::Ready(m) = &mut self.video {
                        m.frames.extend(frames);
                    }
                }
                VideoMsg::Done(result) => {
                    let has_frames =
                        matches!(&self.video, VideoState::Ready(m) if !m.frames.is_empty());
                    if let VideoState::Ready(m) = &mut self.video {
                        m.complete = true;
                    }
                    match result {
                        Ok(()) => {
                            let ext = event
                                .path
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("video")
                                .to_ascii_uppercase();
                            self.status = format!("Opened video {name} ({ext})");
                        }
                        Err(e)
                            if has_frames
                                || self
                                    .files
                                    .iter()
                                    .any(|f| f.path.as_deref().is_some_and(|q| crate::library::same_path(q, &event.path))) =>
                        {
                            self.status = e
                        }
                        Err(e) => {
                            self.video = VideoState::Error(crate::video::VideoError {
                                path: event.path.clone(),
                                message: e.clone(),
                            });
                            self.video_tex = None;
                            self.status = format!("Video import failed: {e}");
                        }
                    }
                }
            }
        }
    }

    /// Show a message. A question on screen (a Sample Rate Mismatch, another message, the
    /// Save Changes prompt) is never replaced: the message waits and comes after it.
    pub fn message(&mut self, title: &str, body: &str) {
        crate::console::log(crate::console::Level::Warn, "message", &format!("{title}: {body}"));
        self.show_dialog(Dialog::Message(title.into(), body.into()));
    }

    /// The dialog on screen was raised by AudioCraft (a message, a finished export's window,
    /// the video colour question, a file-exists question during a save, a Sample Rate
    /// Mismatch question), not opened by the person. When the Save Changes question starts,
    /// such a dialog stays on top and the question waits; a dialog the person opened (Gain,
    /// an effect, Preferences) is cancelled instead, so it never acts later on a file the
    /// answer closed.
    pub fn dialog_came_on_its_own(&self) -> bool {
        matches!(
            self.dialog,
            Some(Dialog::Message(..) | Dialog::VideoExported(_) | Dialog::ColorSpace { .. } | Dialog::ConfirmReplace { .. } | Dialog::ConfirmReplaceSession { .. } | Dialog::RecentUnopened { .. } | Dialog::ClearMissing { .. } | Dialog::RateMismatch { .. })
        )
        // a Batch Processor still running keeps its progress in view: it finishes, and the
        // question comes once that window is closed
        || (matches!(self.dialog, Some(Dialog::Batch { .. })) && self.extra.batch.is_some())
    }

    /// Cancel the dialog on screen as its Cancel button would (an effect's or a generator's
    /// preview stops with it).
    pub fn cancel_dialog(&mut self) {
        let Some(d) = self.dialog.take() else { return };
        // a key being recorded for a command ends with its dialog: left set, every shortcut
        // stayed off for the rest of the run (ISSUES.md #626)
        self.extra.key_recording = None;
        self.extra.key_conflict = None;
        if matches!(d, Dialog::Effect { .. }) {
            self.end_effect_preview();
        }
        if matches!(d, Dialog::Speed { .. } | Dialog::Tone { .. } | Dialog::Noise { .. } | Dialog::Dtmf { .. }) {
            self.stop_preview();
        }
        if matches!(d, Dialog::Speech { .. }) {
            self.speech_preview_stop();
        }
        self.closed_unanswered(&d);
    }

    /// The Save Changes question is up or being answered (or AudioCraft
    /// is quitting): the one gate that keeps everything else still meanwhile. The menu bar and
    /// toolbar are disabled, shortcuts and commands (the palette, Preferences, assistants'
    /// edits) are refused, and nothing is inserted into the session the answer is about.
    pub fn question_up(&self) -> bool {
        self.close_queue.is_some() || self.extra.answering_close || self.closing
    }

    /// Say that an action waits for the Save Changes question.
    pub fn refuse_while_question(&mut self) {
        self.status = "Answer the Save Changes question first".into();
    }

    /// Whether something is on screen that a question adding to the session (a Sample Rate
    /// Mismatch) must wait for: a dialog, the Save Changes prompt (also while its answer is being
    /// carried out), or the Relink Media window. The one check message(), place_file and the
    /// frame loop share.
    pub fn screen_busy(&self) -> bool {
        self.dialog.is_some() || self.close_queue.is_some() || self.extra.answering_close || self.relink.is_some()
    }

    /// Show a dialog that comes on its own (a message, a finished export): never over another
    /// dialog, which it waits behind; the same message is never queued twice. The Save Changes
    /// prompt steps aside while it is shown (see `close_guard`), so a message about that very
    /// prompt ("answer it first", "could not save") is read at once.
    pub fn show_dialog(&mut self, d: Dialog) {
        // shown at once only when nothing is on screen and nothing waits before it
        if self.dialog.is_none() && self.extra.dialog_queue.is_empty() {
            self.dialog = Some(d);
            return;
        }
        if let Dialog::Message(t, b) = &d {
            let same = |x: &Dialog| matches!(x, Dialog::Message(t2, b2) if t2 == t && b2 == b);
            if self.dialog.as_ref().is_some_and(same) || self.extra.dialog_queue.iter().any(same) {
                return;
            }
        }
        self.extra.dialog_queue.push_back(d);
    }

    /// Where new files and sessions are saved by default (Preferences > General).
    pub fn default_save_dir(&self) -> Option<PathBuf> {
        match self.prefs.default_save_mode {
            1 => self.first_import_dir.clone(),
            2 => self.last_saved_dir.clone(),
            _ => Some(if self.prefs.default_save_folder.is_empty() {
                crate::dialogs::default_session_folder().into()
            } else {
                PathBuf::from(&self.prefs.default_save_folder)
            }),
        }
    }

    /// Remember where a file was saved (the "Where the last file was saved" default).
    pub fn note_saved(&mut self, p: &std::path::Path) {
        if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
            self.last_saved_dir = Some(d.to_path_buf());
        }
    }

    pub fn save_file(&mut self, id: u64, save_as: bool) -> bool {
        let Some(f) = self.file(id) else { return false };
        // "Save" keeps the file's own format when it can be written losslessly; otherwise ask.
        let keep = f
            .path
            .as_ref()
            .filter(|p| {
                audio::SaveFormat::from_path(p)
                    .map(|s| !s.lossy())
                    .unwrap_or(false)
            })
            .cloned();
        let path = match (save_as, keep) {
            (false, Some(p)) => p,
            _ => {
                let stem = crate::library::bare_name(&f.name);
                let stem = if stem.is_empty() {
                    "Untitled".to_string()
                } else {
                    stem
                };
                let ext = f
                    .path
                    .as_ref()
                    .and_then(|p| {
                        audio::SaveFormat::from_path(p).map(|_| {
                            p.extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("wav")
                                .to_string()
                        })
                    })
                    .unwrap_or("wav".into());
                let mut dlg = rfd::FileDialog::new().set_file_name(format!("{stem}.{ext}"));
                if let Some(d) = self.default_save_dir() {
                    dlg = dlg.set_directory(d);
                }
                for (n, e) in audio::SAVE_FILTERS {
                    dlg = dlg.add_filter(*n, e);
                }
                let allowed: Vec<&str> = audio::SAVE_FILTERS
                    .iter()
                    .flat_map(|(_, e)| e.iter().copied())
                    .collect();
                match dlg.ask_save() {
                    // "rain.wav" saved as MP3 is "rain.mp3", never "rain.wav.mp3"
                    Some(p) => {
                        let p = crate::library::clean_save_path(&p, &allowed, &ext);
                        if audio::SaveFormat::from_path(&p).is_some() {
                            p
                        } else {
                            p.with_extension("wav")
                        }
                    }
                    None => return false,
                }
            }
        };
        self.save_file_at(id, path, save_as)
    }

    /// The rest of `save_file` once the path is known (the File dialog answered, or the file's
    /// own path): the guards, then the write.
    pub fn save_file_at(&mut self, id: u64, path: PathBuf, save_as: bool) -> bool {
        // never over another open file: it would keep its saved mark while the disk holds this
        // one's audio (REVIEW item 234). A file's own path is never refused, even when the file
        // is open a second time under another spelling (item 277).
        let own = self.file(id).and_then(|f| f.path.as_deref()).is_some_and(|q| crate::library::same_file(q, &path));
        let twin = self.open_file_at_write_except(&path, Some(id));
        if let Some(other) = twin.filter(|_| !own) {
            let name = self.file(other).map(|f| f.name.clone()).unwrap_or_default();
            self.message(
                "Save As",
                &format!("{} is open in AudioCraft ({name}). Save under another name, or close that file first.", path.display()),
            );
            return false;
        }
        let Some(f) = self.file(id) else { return false };
        // only part of the original was read: Save never writes that part over the whole file
        if f.partial_read && !save_as && own {
            let name = f.name.clone();
            self.message(
                "Save",
                &format!("Only part of {name} could be read when it opened, so Save does not write over the original (the rest of it would be lost). Use File > Save As to keep what was read."),
            );
            return false;
        }
        // like Audition: writing over a path that already exists asks first
        if (save_as || f.path.as_deref() != Some(path.as_path())) && path.exists() {
            self.dialog = Some(Dialog::ConfirmReplace { id, path });
            return false;
        }
        let written = self.write_saved(id, path.clone(), false);
        // the same disk file open a second time (another spelling): that entry no longer
        // matches the disk, so it is marked changed and the person is told (REVIEW item 285)
        if written && let Some(other) = twin {
            let name = self.file(other).map(|f| f.name.clone()).unwrap_or_default();
            if let Some(f) = self.file_mut(other) {
                f.saved_pos = None;
            }
            self.message(
                "Save",
                &format!(
                    "{} is also open as {name}. That copy no longer matches the file on disk: close it without saving, or open the file again.",
                    path.display()
                ),
            );
        }
        written
    }

    /// Save, as the File menu's Save and Save As do: like [`App::save_file`], and a long
    /// recording (over a minute) is written in the background with a progress window, so the
    /// window never freezes on it. True when the file was written or is being written.
    pub fn save_file_menu(&mut self, id: u64, save_as: bool) -> bool {
        self.extra.save_background = true;
        let r = self.save_file(id, save_as);
        self.extra.save_background = false;
        r
    }

    /// Write file `id` to `path` in its own sample type, with its metadata, and note it saved.
    /// `background` (or a Save from the File menu): a long recording is written on a worker
    /// (the file counts as saved at the edit it had when the save began). True when written or
    /// writing.
    pub fn write_saved(&mut self, id: u64, path: PathBuf, background: bool) -> bool {
        let Some(f) = self.file(id) else { return false };
        let (bits, float, bwf, meta, data, at) = (f.bits, f.float, f.bwf, f.meta.clone(), f.data.clone(), f.hist_pos);
        let long = data.frames() as f64 * data.channels().max(1) as f64 > SAVE_IN_BACKGROUND_SAMPLES;
        if (background || self.extra.save_background) && long && self.extra.export_job.is_none() {
            let target = crate::export::JobTarget::Save { id, path, bits, float, bwf, meta, at };
            self.start_render_job(crate::export::JobSource::Audio(data), target);
            return true;
        }
        self.status = format!("Saving {}...", path.display());
        match audio::save_with_meta(&path, &data, bits, float, bwf, &meta) {
            Ok(()) => {
                self.mark_saved(id, &path, at);
                true
            }
            Err(e) => {
                self.message("Could not save", &e);
                false
            }
        }
    }

    /// File `id` was written to `path` holding history position `at`: it takes that path and
    /// name, and counts as saved there.
    pub fn mark_saved(&mut self, id: u64, path: &std::path::Path, at: usize) {
        if let Some(f) = self.file_mut(id) {
            f.path = Some(path.to_path_buf());
            f.name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            f.saved_pos = Some(at);
            // what is on disk there now is what the file holds
            f.partial_read = false;
            f.refresh_disk_identity();
        }
        self.note_saved(path);
        self.status = format!("Saved {}", path.display());
    }

    /// Play a file from the Files panel (from its start; loops when Loop is on). This is a
    /// separate preview player: it never sets the editor's source, position or playhead.
    pub fn start_file_preview(&mut self, id: u64) {
        let Some(data) = self.file(id).map(|f| f.data.clone()) else {
            return;
        };
        if data.frames() == 0 {
            return;
        }
        self.engine.ensure_output();
        {
            let mut s = self.engine.lock();
            s.files_preview = Some(crate::engine::FilePreview::new(data, self.files_loop));
        }
        self.files_preview = Some(id);
    }

    /// The file Play Selected File plays: the selected one, or else the current one. None: there is
    /// none, or one is playing and it stops that.
    pub fn preview_next(&self) -> Option<u64> {
        self.selected_file.or(self.current).filter(|_| self.files_preview.is_none())
    }

    /// Play Selected File: play it, or stop the file that plays.
    pub fn toggle_file_preview(&mut self) {
        match self.preview_next() {
            Some(id) => self.start_file_preview(id),
            None => self.stop_file_preview(),
        }
    }

    pub fn stop_file_preview(&mut self) {
        self.files_preview = None;
        self.engine.lock().files_preview = None;
    }

    pub fn close_file(&mut self, id: u64) {
        if self.files_preview == Some(id) {
            self.stop_file_preview();
        }

        if self.session.as_ref().is_some_and(|s| crate::session::plays_file(&s.tracks, id)) {
            self.message("File in use", "This file is used by clips in the multitrack session. Remove those clips first.");
            return;
        }
        // another open session plays it (or an undo step of one does), or waits for it
        if self.parked_uses(id) {
            self.message(
                "File in use",
                "Another open session uses this file (listed in the Files panel). Close that session first, or keep the file open.",
            );
            return;
        }
        // an undo step's clips play it too: closed, Undo brought back clips that played silence
        // and Relink could not find (ISSUES.md #601)
        if self.session.is_some()
            && self.session_hist.iter().any(|(_, h)| crate::session::plays_file(&h.tracks, id))
        {
            self.message(
                "File in use",
                "An earlier step of the multitrack session's history uses this file: Undo would bring back clips that play it. Close the session first, or keep the file open.",
            );
            return;
        }
        self.stop();
        self.files.retain(|f| f.id != id);
        self.files_sel.retain(|f| *f != id);
        if self.current == Some(id) {
            self.current = self.files.last().map(|f| f.id);
        }
        if self.selected_file == Some(id) {
            self.selected_file = self.current;
        }
    }

    // ------------------------------------------------------------ editing

    /// Apply an in-place process to the selection (or entire file) of the current file.
    pub fn process(&mut self, label: &str, f: impl FnOnce(&mut AudioData, usize, usize)) {
        let Some(file) = self.cur_mut() else { return };
        if file.selects_nothing() {
            self.status = format!("{label}: the selection is empty");
            return;
        }
        let (a, b) = file.range();
        let mut d = (*file.data).clone();
        f(&mut d, a, b);
        // only the enabled channels change (Edit > Enable Channels)
        if d.frames() == file.data.frames() && d.channels() == file.data.channels() {
            for (ci, on) in file.enabled_ch.iter().enumerate() {
                if !*on
                    && let (Some(dst), Some(src)) = (d.ch.get_mut(ci), file.data.ch.get(ci)) {
                        dst.copy_from_slice(src);
                    }
            }
        }
        file.push(label, d);
        self.status = format!("{label} applied");
    }

    /// Replace the current file's data through a function that returns new data.
    pub fn transform(
        &mut self,
        label: &str,
        f: impl FnOnce(&AudioData, usize, usize) -> AudioData,
    ) {
        let Some(file) = self.cur_mut() else { return };
        if file.selects_nothing() {
            self.status = format!("{label}: the selection is empty");
            return;
        }
        let (a, b) = file.range();
        let d = f(&file.data, a, b);
        file.push(label, d);
        self.status = format!("{label} applied");
    }

    pub fn undo(&mut self) {
        if self.mode == Mode::Multitrack && self.session.is_some() {
            // a drag still in progress must not move things again after the undo
            self.end_session_drags();
            // an edit not yet recorded (a drag released this very frame) gets its step first,
            // so this Ctrl+Z takes back exactly that edit
            self.session_hist_catch_up(false);
            // step back to the first state that really differs from what is shown: steps that
            // changed nothing visible never make a Ctrl+Z look like it did nothing
            let now = self.session.as_ref().map(|s| s.hist_state());
            let mut p = self.session_hist_pos;
            while p > 0 {
                p -= 1;
                if self.session_hist.get(p).map(|h| &h.1) != now.as_ref() {
                    break;
                }
            }
            if p != self.session_hist_pos {
                let label = self
                    .session_hist
                    .get(self.session_hist_pos)
                    .map(|h| h.0.clone())
                    .unwrap_or_default();
                self.session_hist_pos = p;
                self.restore_session_hist();
                self.status = format!("Undo {label}");
            }
            return;
        }
        if let Some(f) = self.cur_mut() {
            // a rack change not yet recorded (a slider released this very frame) gets its step
            // first, so this Undo takes back exactly that change (ISSUES #803)
            f.rack_catch_up(false);
        }
        if let Some(f) = self.cur_mut()
            && f.hist_pos > 0 {
                let p = f.hist_pos - 1;
                let label = f.history[f.hist_pos].0.clone();
                f.goto_history(p);
                self.status = format!("Undo {label}");
            }
    }
    pub fn redo(&mut self) {
        if self.mode == Mode::Multitrack && self.session.is_some() {
            self.end_session_drags();
            let now = self.session.as_ref().map(|s| s.hist_state());
            let mut p = self.session_hist_pos;
            while p + 1 < self.session_hist.len() {
                p += 1;
                if self.session_hist.get(p).map(|h| &h.1) != now.as_ref() {
                    break;
                }
            }
            if p != self.session_hist_pos {
                self.session_hist_pos = p;
                self.restore_session_hist();
                let label = self.session_hist[p].0.clone();
                self.status = format!("Redo {label}");
            }
            return;
        }
        if let Some(f) = self.cur_mut()
            && f.hist_pos + 1 < f.history.len() {
                let p = f.hist_pos + 1;
                f.goto_history(p);
                let l = f.history[p].0.clone();
                self.status = format!("Redo {l}");
            }
    }

    /// Forget any clip, keyframe or handle drag in progress (an undo or redo replaced what it
    /// was moving).
    pub fn end_session_drags(&mut self) {
        self.multi_drag.key_drag = None;
        self.multi_drag.end();
    }

    /// The device channels the Master plays on (Preferences > Audio Channel Mapping).
    pub fn apply_out_map(&mut self) {
        let m = [
            self.prefs.map_left.max(1) as usize - 1,
            self.prefs.map_right.max(1) as usize - 1,
        ];
        self.engine.lock().out_map = m;
    }

    /// Track heights changed by scrolling (the wheel over the headers, Alt+wheel, the vertical
    /// navigator) are a view change, not an edit: every undo step takes the new heights, so
    /// nothing is logged and Undo/Redo never resize the tracks back.
    pub fn keep_heights_out_of_undo(&mut self) {
        let Some(s) = self.session.as_ref() else {
            return;
        };
        let heights: std::collections::HashMap<u64, f32> =
            s.tracks.iter().map(|t| (t.id, t.height)).collect();
        for (_, h) in self.session_hist.iter_mut() {
            for t in h.tracks.iter_mut() {
                if let Some(v) = heights.get(&t.id) {
                    t.height = *v;
                }
            }
        }
    }

    pub fn session_push(&mut self, label: &str) {
        if let Some(s) = &mut self.session {
            // an assistant's edit that changed nothing records nothing: naming the current step
            // after it took the person's own step (Ctrl+Z on "Assistant: Track" undid their
            // clip move; REVIEW item 81)
            if label.starts_with("Assistant")
                && self.session_hist.get(self.session_hist_pos).is_some_and(|(_, h)| *h == s.hist_state())
            {
                return;
            }
            s.touch();
            // the same content as the current step (the safety net already recorded this
            // edit as "Edit"): name that step instead of adding an identical one, which would
            // make the next Ctrl+Z appear to do nothing
            let state = s.hist_state();
            if self.session_hist_pos + 1 == self.session_hist.len()
                && self
                    .session_hist
                    .get(self.session_hist_pos)
                    .is_some_and(|(_, h)| *h == state)
                && self.session_hist_pos > 0
            {
                if let Some(e) = self.session_hist.get_mut(self.session_hist_pos)
                    && e.0 != label
                {
                    e.0 = label.to_string();
                    self.session_steps += 1;
                }
                self.session_hist_seen = s.revision;
                return;
            }
            self.session_hist.truncate(self.session_hist_pos + 1);
            self.session_hist.push((label.to_string(), s.hist_state()));
            self.session_hist_pos = self.session_hist.len() - 1;
            // the state is recorded: the safety net has nothing to catch up, and the assistant's
            // change list sees a new step even at a full history (ISSUES #391, #750)
            self.session_hist_seen = s.revision;
            self.session_steps += 1;
            // Preferences > Memory > History limit
            while self.session_hist.len() > crate::prefs::history_limit() && self.session_hist_pos > 0 {
                self.session_hist.remove(0);
                self.session_hist_pos -= 1;
            }
        }
    }
    pub fn restore_session_hist(&mut self) {
        if let (Some(s), Some((_, t))) = (
            &mut self.session,
            self.session_hist.get(self.session_hist_pos),
        ) {
            let order = s.track_ids();
            s.set_hist_state(t);
            self.session_hist_seen = s.revision;
            if s.track_ids() != order {
                self.forget_track_picks();
            }
        }
        self.forget_picked_keys();
    }

    /// The envelopes were replaced (an undo, a script): keyframes are picked by place, and those
    /// places now hold other keyframes, which Delete would remove (REVIEW item 142, ISSUES #906).
    pub fn forget_picked_keys(&mut self) {
        self.multi_drag.key_sel = Default::default();
        self.multi_drag.key_sel_seen = Default::default();
    }

    /// Keep the Rack Effect window on the track it was opened for: a track removed or moved
    /// above it takes the window along, the track itself gone closes it (REVIEW item 141).
    pub fn follow_rack_window(&mut self) {
        use crate::rack::RackTarget;
        let Some((RackTarget::Track(i), slot)) = self.rack_window.filter(|(t, _)| matches!(t, RackTarget::Track(i) if *i != crate::session::MASTER_INDEX)) else {
            self.extra.rack_window_track = None;
            return;
        };
        let id_at = |i: usize| self.session.as_ref().and_then(|s| s.tracks.get(i)).map(|t| t.id);
        match self.extra.rack_window_track {
            // opened on this place: what is there now is the window's track
            Some((at, tid)) if at == i => {
                if id_at(i) != Some(tid) {
                    match self.follow_target(RackTarget::Track(i), Some(tid)) {
                        Some(RackTarget::Track(j)) => {
                            self.rack_window = Some((RackTarget::Track(j), slot));
                            self.extra.rack_window_track = Some((j, tid));
                        }
                        _ => {
                            self.rack_window = None;
                            self.extra.rack_window_track = None;
                        }
                    }
                    self.extra.rack_picked = (None, Vec::new());
                }
            }
            // a window just opened (or on another track): remember its track
            _ => self.extra.rack_window_track = id_at(i).map(|tid| (i, tid)),
        }
    }

    /// The undo safety net: once no mouse button is held, a session that differs from its
    /// current undo step gets a step of its own. An edit that forgot to record itself (adding
    /// an effect automation lane, a master keyframe...) used to fold into the next step, so one
    /// Ctrl+Z undid two things, or the edit could not be undone at all.
    pub fn session_hist_catch_up(&mut self, pointer_down: bool) {
        let Some(s) = &self.session else { return };
        if pointer_down || s.revision == self.session_hist_seen {
            return;
        }
        self.session_hist_seen = s.revision;
        let same = self
            .session_hist
            .get(self.session_hist_pos)
            .is_some_and(|(_, h)| *h == s.hist_state());
        if !same && !self.session_hist.is_empty() {
            self.session_push("Edit");
            if let Some(s) = &self.session {
                self.session_hist_seen = s.revision;
            }
        }
    }

    /// Copy, leaving a note on the system clipboard (the person's own Copy or Cut, from the
    /// keyboard or a menu, so their next Paste elsewhere doesn't paste something old).
    pub fn copy(&mut self) {
        self.copy_with_note(true);
    }

    /// Copy into AudioCraft's own clipboard only: a step of another command (Copy to New, Save
    /// Selection As) leaves the system clipboard as it was (ISSUES #617).
    pub fn copy_quietly(&mut self) {
        self.copy_with_note(false);
    }

    fn copy_with_note(&mut self, note: bool) {
        if self.mode == Mode::Multitrack {
            // the selected clip, with its fades, envelopes and effects
            if let Some(s) = &self.session
                && let Some((t, c)) = s.selected_clip.and_then(|id| s.find_clip(id)) {
                    self.clip_clipboard = Some(s.tracks[t].clips[c].clone());
                    self.status = "Clip copied".into();
                    if note {
                        self.extra.copied_note = Some("AudioCraft: a clip copied".into());
                    }
                }
            return;
        }
        if let Some(f) = self.cur()
            && f.selection.is_some() && !f.selects_nothing() {
                let (a, b) = f.range();
                self.clipboard = Some(f.data.slice(a, b));
                self.status = "Copied".into();
                if note {
                    self.extra.copied_note = Some("AudioCraft: audio copied".into());
                }
            }
    }
    pub fn cut(&mut self) {
        if self.mode == Mode::Multitrack {
            self.copy();
            self.delete_active_clip();
            return;
        }
        if self.cur().map(|f| f.selection.is_some() && !f.selects_nothing()).unwrap_or(false) {
            self.copy();
            self.delete_selection("Cut");
        }
    }
    pub fn delete_selection(&mut self, label: &str) {
        if self.mode == Mode::Multitrack {
            self.delete_selected_clip();
            return;
        }
        let Some(f) = self.cur_mut() else { return };
        if f.selection.is_none() {
            return;
        }
        let (a, b) = f.range();
        // nothing selected in a zero-length selection: nothing to delete (#542)
        if b <= a {
            f.selection = None;
            return;
        }
        // Preferences > Data: a short crossfade at the seam, so a delete never clicks
        let fade = crate::prefs::smooth_delete_frames(f.data.rate);
        let d = f.data.without_smooth(a, b, fade);
        let t = a as f64 / f.data.rate as f64;
        f.selection = None;
        f.cursor = t;
        f.push(label, d);
    }
    pub fn paste(&mut self, mix: bool) {
        if self.mode == Mode::Multitrack {
            // the copied clip goes onto the selected track at the playhead
            let Some(mut c) = self.clip_clipboard.clone() else {
                return;
            };
            // a clip of a file no longer open pasted silent (ISSUES #602)
            if self.file(c.file_id).is_none() {
                self.status = format!("The copied clip's file ({}) is no longer open: open it again, then copy the clip again", c.name);
                return;
            }
            let Some(s) = self.session.as_mut() else {
                return;
            };
            if s.tracks.is_empty() {
                s.add_track(true);
            }
            let t = s.selected_track.min(s.tracks.len() - 1);
            if let Err(e) = s.refuse_off_screen(t) {
                self.status = format!("Not pasted: {e}");
                return;
            }
            c.id = s.id();
            c.start = s.cursor.max(0.0);
            let end = c.end();
            s.tracks[t].clips.push(c.clone());
            s.selected_clip = Some(c.id);
            // the playhead moves to the end of the pasted clip, so pasting again lines them up
            s.cursor = end;
            s.touch();
            self.session_push("Paste Clip");
            return;
        }
        let Some(clip) = self.clipboard.clone() else {
            return;
        };
        if self.cur().is_none() {
            self.add_file(
                "Untitled Paste.wav".into(),
                None,
                clip,
                32,
                true,
                "Paste to New",
            );
            return;
        }
        let f = self.cur_mut().unwrap();
        let r = f.data.rate as f64;
        let at = match f.selection {
            Some((a, _)) if !mix => (a * r) as usize,
            _ => (f.cursor * r) as usize,
        };
        let d = if mix {
            f.data.mixed(at, &clip, 1.0)
        } else {
            let base = match f.selection {
                Some(_) => {
                    let (a, b) = f.range();
                    f.data.without(a, b)
                }
                None => (*f.data).clone(),
            };
            base.inserted(at, &clip)
        };
        let len = clip.duration();
        let start = at as f64 / r;
        f.selection = Some((start, start + len));
        f.push(if mix { "Mix Paste" } else { "Paste" }, d);
    }
    pub fn paste_new(&mut self) {
        if let Some(c) = self.clipboard.clone() {
            let n = self.files.len() + 1;
            self.add_file(
                format!("Untitled {n}.wav"),
                None,
                c,
                32,
                true,
                "Paste to New",
            );
        }
    }
    pub fn crop(&mut self) {
        let Some(f) = self.cur_mut() else { return };
        if f.selection.is_none() || f.selects_nothing() {
            return;
        }
        let (a, b) = f.range();
        let d = f.data.slice(a, b);
        f.selection = None;
        f.cursor = 0.0;
        f.view = (0.0, d.duration().max(0.001));
        f.push("Crop", d);
    }
    pub fn select_all(&mut self) {
        match self.mode {
            Mode::Waveform => {
                if let Some(f) = self.cur_mut() {
                    f.selection = Some((0.0, f.data.duration()));
                }
            }
            Mode::Multitrack => {
                if let Some(s) = &mut self.session {
                    let l = s.length();
                    s.selection = Some((0.0, l));
                }
            }
        }
    }
    pub fn select_none(&mut self) {
        if let Some(f) = self.cur_mut() {
            f.selection = None;
        }
        if let Some(s) = &mut self.session {
            s.selection = None;
            s.selected_clip = None;
            s.selected_clips.clear();
            s.selected_gaps.clear();
        }
    }

    pub fn add_marker(&mut self) {
        match self.mode {
            Mode::Waveform => {
                let name = self
                    .cur()
                    .map(|f| self.prefs.marker_name(f.markers.len() + 1))
                    .unwrap_or_default();
                if let Some(f) = self.cur_mut() {
                    let (t, dur) = match f.selection {
                        Some((a, b)) if b > a => (a, b - a),
                        _ => (f.cursor, 0.0),
                    };
                    f.markers.push(Marker {
                        name,
                        time: t,
                        duration: dur,
                    });
                    f.markers.sort_by(|a, b| a.time.total_cmp(&b.time));
                }
            }
            Mode::Multitrack => {
                let name = self
                    .session
                    .as_ref()
                    .map(|s| self.prefs.marker_name(s.markers.len() + 1))
                    .unwrap_or_default();
                if let Some(s) = &mut self.session {
                    s.markers.push(Marker {
                        name,
                        time: s.cursor,
                        duration: 0.0,
                    });
                    s.markers.sort_by(|a, b| a.time.total_cmp(&b.time));
                    s.touch();
                }
                // a step of its own, as Delete Marker makes: Undo removes only the marker
                // (REVIEW item 290)
                self.session_push("Add Marker");
            }
        }
    }

    pub fn delete_selected_clip(&mut self) {
        self.delete_picked(crate::filecmds::delete_clips_plain, "Delete Clip", "Delete Clips");
    }

    /// The picked empty spans closed, then the picked clips (or the active one) deleted with
    /// `del`; one Undo step, `one` or `many` after the clips' count.
    fn delete_picked(&mut self, del: fn(&mut Session, &[u64]) -> usize, one: &str, many: &str) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let ids = s.picked_clip_ids();
        let gaps = std::mem::take(&mut s.selected_gaps);
        let mut n = 0;
        if !gaps.is_empty() {
            n += crate::filecmds::ripple_delete_gaps(s, &gaps);
        }
        if !ids.is_empty() {
            n += del(s, &ids);
        }
        if n > 0 {
            self.session_push(if ids.len() > 1 { many } else { one });
        }
    }

    /// Cut's other half: the clip picked last goes — the one that was copied (the clip
    /// clipboard holds a single clip).
    pub fn delete_active_clip(&mut self) {
        let Some(s) = &mut self.session else { return };
        let Some(id) = s.selected_clip else { return };
        if let Some((t, c)) = s.find_clip(id) {
            s.tracks[t].clips.remove(c);
            s.selected_clip = None;
            self.session_push("Delete Clip");
        }
    }

    /// Shift+Delete / Shift+Backspace in the Multitrack editor: ripple delete. Every
    /// picked clip goes and the gap it leaves closes — the later clips of its track pull
    /// left — and every picked empty span closes the same way.
    pub fn ripple_delete_selection(&mut self) {
        self.delete_picked(crate::filecmds::ripple_delete_clips, "Ripple Delete", "Ripple Delete Clips");
    }

    pub fn split_at_playhead(&mut self) {
        let Some(s) = &mut self.session else { return };
        let t = s.cursor;
        let ids: Vec<u64> = match s.selected_clip {
            Some(id) => vec![id],
            None => s
                .tracks
                .iter()
                .flat_map(|tr| tr.clips.iter())
                .filter(|c| c.start < t && c.end() > t)
                .map(|c| c.id)
                .collect(),
        };
        let mut any = false;
        for id in ids {
            any |= s.split_clip(id, t).is_some();
        }
        if any {
            self.session_push("Split");
        }
    }

    // ------------------------------------------------------------ zoom

    pub fn view_mut(&mut self) -> Option<(&mut (f64, f64), f64)> {
        match self.mode {
            Mode::Waveform => {
                let f = self.cur_mut()?;
                let d = f.data.duration();
                Some((&mut f.view, d))
            }
            Mode::Multitrack => {
                let s = self.session.as_mut()?;
                let d = (s.length() + 10.0).max(30.0);
                Some((&mut s.view, d))
            }
        }
    }
    pub fn zoom(&mut self, factor: f64, center: Option<f64>) {
        if let Some((v, dur)) = self.view_mut() {
            let c = center.unwrap_or((v.0 + v.1) * 0.5);
            let old = (v.1 - v.0).max(1e-9);
            let w = (old * factor).clamp(0.0005, dur.max(0.001));
            let mut a = c - (c - v.0) * (w / old);
            a = a.clamp(0.0, (dur - w).max(0.0));
            *v = (a, a + w);
        }
    }
    pub fn zoom_full(&mut self) {
        if let Some((v, dur)) = self.view_mut() {
            *v = (0.0, dur.max(0.001));
        }
    }
    /// The time selection of the editor shown: the current file's (Waveform) or the session's
    /// (Multitrack).
    pub fn active_selection(&self) -> Option<(f64, f64)> {
        match self.mode {
            Mode::Waveform => self.cur().and_then(|f| f.selection),
            Mode::Multitrack => self.session.as_ref().and_then(|s| s.selection),
        }
    }

    pub fn zoom_selection(&mut self) {
        let sel = self.active_selection();
        if let (Some((a, b)), Some((v, _))) = (sel, self.view_mut())
            && b > a {
                *v = (a, b);
            }
    }

    // ------------------------------------------------------------ transport

    pub fn is_playing(&self) -> bool {
        self.engine.lock().playing
    }
    pub fn is_recording(&self) -> bool {
        self.engine.lock().recording
    }

    pub fn cursor(&self) -> f64 {
        match self.mode {
            Mode::Waveform => self.cur().map(|f| f.cursor).unwrap_or(0.0),
            Mode::Multitrack => self.session.as_ref().map(|s| s.cursor).unwrap_or(0.0),
        }
    }
    pub fn set_cursor(&mut self, t: f64) {
        let playing = self.is_playing();
        match self.mode {
            Mode::Waveform => {
                if let Some(f) = self.cur_mut() {
                    f.cursor = t.clamp(0.0, f.data.duration());
                }
            }
            Mode::Multitrack => {
                if let Some(s) = &mut self.session {
                    s.cursor = t.max(0.0);
                }
            }
        }
        if playing {
            let c = self.cursor();
            if self.stretch_src_time().is_some() {
                // Stretch and Pitch's sound plays: it jumps to the same point of the file
                self.stretch_seek(c);
                return;
            }
            self.engine.lock().pos = c;
            self.play_origin = c;
        }
    }

    /// Apply a spectral edit to the current file's spectral selection (undoable). False when
    /// there is no spectral selection.
    pub fn spectral_apply(&mut self, op: crate::spectral::SpecOp, label: &str) -> bool {
        let Some(f) = self.cur_mut() else {
            return false;
        };
        let Some(shape) = f.spec_sel.clone() else {
            return false;
        };
        if shape.is_empty() {
            return false;
        }
        // the memory first: an hour's spectrum is several GB, and a failed allocation ended
        // the program with unsaved edits (REVIEW item 126)
        if let Err(e) = crate::audio::ensure_room(crate::spectral::memory_needed(&f.data, &shape)) {
            self.message(label, &format!("{e}\n\nSelect a shorter stretch for the spectral edit."));
            return false;
        }
        let Some(f) = self.cur_mut() else {
            return false;
        };
        let mut d = (*f.data).clone();
        let chans = f.enabled_ch.clone();
        crate::spectral::apply(&mut d, &shape, &chans, op);
        f.push(label, d);
        self.status = label.to_string();
        true
    }

    /// Scrub: while stopped, dragging the playhead plays the audio under it. `None` ends it.
    pub fn scrub_to(&mut self, t: Option<f64>) {
        if self.is_playing() {
            return;
        }
        if t.is_some() {
            self.engine.ensure_output();
        }
        let fresh = self.engine.lock().scrub.is_none();
        if let (true, Some(t)) = (fresh, t) {
            // a new spot: nothing from before (effect tails) may sound here (flushed outside
            // the engine's lock, REVIEW item 2)
            self.engine.start_effects(t, true, |s| s.pos = t);
        }
        self.engine.lock().scrub = t;
    }

    /// Start from clean level readings: a new take must not inherit a previous file's peak.
    pub fn reset_level_meters(&mut self) {
        self.engine.reset_meters();
        self.meter_hold = [0.0; 2];
        self.meter_hold_time = [0.0; 2];
        self.meter_clip = [false; 2];
        crate::fx3::reset_loudness();
    }

    /// An effect dialog's preview ends: playback it started stops, and its loop with it.
    pub(crate) fn end_effect_preview(&mut self) {
        let was = self.engine.lock().preview.is_some();
        self.engine.set_preview(None);
        if was {
            self.stop();
            self.engine.lock().looping = false;
        }
    }

    pub fn play(&mut self) {
        // a new playback starts with no dropouts counted (the CPU readout stayed amber for the
        // rest of the session after one; ISSUES #823)
        {
            let mut sh = self.engine.lock();
            sh.late_blocks = 0;
            sh.failed_tracks = 0;
        }
        self.extra.late_seen = 0;
        self.extra.failed_seen = 0;
        // Record was pressed first: Play starts the recording (see extras::toggle_record)
        if self.extra.record_ready && !self.is_recording() {
            self.extra.record_ready = false;
            if !self.begin_recording() || self.mode == Mode::Waveform || self.is_playing() {
                return;
            }
        }
        self.engine.lock().scrub = None;
        self.reset_level_meters();
        self.engine.ensure_output();
        let looping = self.engine.lock().looping;
        let recording = self.is_recording();
        match self.mode {
            Mode::Waveform => {
                let Some(f) = self.cur() else { return };
                let dur = f.data.duration();
                let (start, end, ls) = match f.selection {
                    Some((a, b)) if b - a > 0.0005 && f.cursor >= a - 1e-6 && f.cursor < b => {
                        (f.cursor, b, a)
                    }
                    _ => {
                        let st = if f.cursor >= dur - 0.001 {
                            0.0
                        } else {
                            f.cursor
                        };
                        (st, dur, if looping { 0.0 } else { st })
                    }
                };
                let data = f.data.clone();
                let mut ready = self.engine.ready_rack(&f.rack, data.channels());
                let far = {
                    let mut s = self.engine.lock();
                    s.source = Source::File(data);
                    s.set_rack_with(&f.rack, f.rack_opts(), &mut ready);
                    (s.pos - start).abs() > 0.01
                };
                // the new start set under the lock that puts the flushed chains back (#341)
                let set = move |s: &mut crate::engine::Shared| {
                    s.pos = start;
                    s.end = end;
                    s.hold_end = false;
                    s.loop_start = ls;
                    s.playing = true;
                };
                if far {
                    self.engine.flush_effects_then(set);
                } else {
                    set(&mut self.engine.lock());
                }
                self.play_origin = start;
            }
            Mode::Multitrack => {
                self.refresh_mix(true);
                let Some(sess) = &self.session else { return };
                let len = sess.length().max(0.1);
                let (start, end, ls) = match sess.selection {
                    Some((a, b))
                        if b - a > 0.001
                            && sess.cursor >= a - 1e-6
                            && sess.cursor < b
                            && !recording =>
                    {
                        (sess.cursor, b, a)
                    }
                    _ => {
                        let st = if sess.cursor >= len && !recording {
                            0.0
                        } else {
                            sess.cursor
                        };
                        // like the original, Multitrack playback runs on past the last clip
                        // (effect tails ring out) until stopped; a loop covers the session
                        (
                            st,
                            if looping && !recording { len } else { 1e9 },
                            if looping { 0.0 } else { st },
                        )
                    }
                };
                let stop_after = (self.prefs.stop_at_end && !looping && !recording && end > 1e8)
                    .then_some(len);
                let set = move |s: &mut crate::engine::Shared| {
                    s.pos = start;
                    s.end = end;
                    s.hold_end = false;
                    s.loop_start = ls;
                    s.stop_after = stop_after;
                    s.playing = true;
                };
                let far = (self.engine.lock().pos - start).abs() > 0.01;
                self.engine.start_effects(start, far, set);
                self.play_origin = start;
                self.say_lane_problems();
            }
        }
        self.was_playing = true;
    }

    /// At play start (Multitrack): the lanes that can't be applied are named in the status line
    /// (ISSUES #802: they were skipped without a word), and a refused rebuild is watched for anew.
    fn say_lane_problems(&mut self) {
        self.extra.build_refusal_said = false;
        crate::dsp::forget_build_refusals();
        let Some(sess) = &self.session else { return };
        let bad = crate::lanes::session_lane_problems(sess);
        if let Some(first) = bad.first() {
            let more = if bad.len() > 1 { format!(" and {} more", bad.len() - 1) } else { String::new() };
            self.status = format!("Automation not applied: {first}{more}. Draw the lane again on the effect's setting, or delete it.");
        }
    }

    /// Blocks the track workers made silent this playback: said in the console once a
    /// playback (under steady overload it was a line every frame); the CPU readout's tip keeps
    /// the count (ISSUES #807, #823).
    fn watch_late_blocks(&mut self) {
        let late = self.engine.lock().late_blocks;
        if first_this_playback(late, &mut self.extra.late_seen) {
            crate::console::log(
                crate::console::Level::Warn,
                "playback",
                &format!("{late} late block(s): the tracks' work took longer than the audio buffer (a dropout; the CPU readout's tip keeps the count)"),
            );
        }
    }

    /// Tracks whose render failed on the track workers this playback (each plays silent until
    /// the mix changes): said in the console once a playback, here on the interface thread (the
    /// audio thread logged it itself; ISSUES #820, #833).
    fn watch_failed_tracks(&mut self) {
        let failed = self.engine.lock().failed_tracks;
        if first_this_playback(failed, &mut self.extra.failed_seen) {
            crate::console::log(
                crate::console::Level::Error,
                "playback",
                "A track failed to render (an error in its effects or clips): it plays silent until the session changes.",
            );
        }
    }

    /// While playing: a lane's effect whose rebuilds the effect builder has refused for
    /// `REFUSALS_SAID_AFTER` (its queue full) is held at its last setting; the person is told once
    /// a playback (ISSUES #802).
    fn watch_build_refusals(&mut self) {
        if self.extra.build_refusal_said || !crate::dsp::builds_refused_for().is_some_and(|d| d >= REFUSALS_SAID_AFTER) {
            return;
        }
        self.extra.build_refusal_said = true;
        self.status = "Automation held: the computer is too busy to rebuild an automated effect, so it stays at its last setting.".into();
    }

    /// Play with pre-roll and post-roll (Preferences > Playback and Recording): the selection
    /// (or from the playhead) with that much before and after it. The playhead comes back to
    /// where it was when Stop is pressed with "return to start" on.
    pub fn play_with_roll(&mut self) {
        let pre = self.prefs.preroll_s.clamp(0.0, 60.0) as f64;
        let post = self.prefs.postroll_s.clamp(0.0, 60.0) as f64;
        let (sel, cursor, len) = match self.mode {
            Mode::Waveform => match self.cur() {
                Some(f) => (f.selection, f.cursor, f.data.duration()),
                None => return,
            },
            Mode::Multitrack => match &self.session {
                Some(s) => (s.selection, s.cursor, s.length()),
                None => return,
            },
        };
        let (start, end) = match sel {
            Some((a, b)) if b - a > 0.0005 => ((a - pre).max(0.0), b + post),
            _ => ((cursor - pre).max(0.0), if self.mode == Mode::Waveform { len } else { 1e9 }),
        };
        let end = if self.mode == Mode::Waveform { end.min(len) } else { end };
        self.play();
        let set = move |s: &mut crate::engine::Shared| {
            if s.playing {
                s.pos = start;
                s.end = end;
                // the post-roll's end stays where it is, whatever the mix does meanwhile
                s.hold_end = true;
                s.loop_start = start;
                s.stop_after = None;
            }
        };
        if self.engine.lock().playing {
            self.engine.start_effects(start, true, set);
        } else {
            set(&mut self.engine.lock());
        }
    }

    pub fn stop(&mut self) {
        self.extra.record_ready = false;
        if self.is_recording() {
            self.finish_recording();
        }
        self.extra.live = Default::default();

        let was = {
            let mut s = self.engine.lock();
            let was = s.playing;
            s.playing = false;
            s.preview = None;
            s.scrub = None;
            was
        };
        // the effects' tails belong to the audio that was playing: drop them (outside the
        // engine's lock, REVIEW item 2)
        self.engine.flush_effects();
        self.reset_level_meters();
        if was && self.return_on_stop {
            let o = self.play_origin;
            self.set_mode_cursor(o);
        }
        self.was_playing = false;
    }

    fn set_mode_cursor(&mut self, t: f64) {
        match self.mode {
            Mode::Waveform => {
                if let Some(f) = self.cur_mut() {
                    f.cursor = t.min(f.data.duration());
                }
            }
            Mode::Multitrack => {
                if let Some(s) = &mut self.session {
                    s.cursor = t;
                }
            }
        }
    }

    pub fn pause(&mut self) {
        // Stretch and Pitch's sound: paused at the point of the file it plays
        let stretched = self.stretch_src_time();
        let paused_at = {
            let mut s = self.engine.lock();
            if s.playing {
                s.playing = false;
                Some(stretched.unwrap_or(s.pos))
            } else {
                None
            }
        };
        match paused_at {
            Some(p) => {
                self.set_mode_cursor(p);
                self.was_playing = false;
            }
            None => self.play(),
        }
    }

    pub fn toggle_play(&mut self) {
        if self.is_playing() {
            self.stop()
        } else {
            self.play()
        }
    }

    /// Write a recorded take into the recordings folder (Preferences > Playback and Recording)
    /// as 32-bit float WAV under a name that doesn't overwrite an earlier take. Returns where it
    /// went; a failure is reported but the take stays open in AudioCraft.
    pub fn save_take(&mut self, take: &AudioData, stem: &str) -> Option<PathBuf> {
        let dir = self.prefs.recordings_dir();
        let path = match unique_take_path(&dir, stem) {
            Ok(p) => p,
            Err(e) => {
                self.message(
                    "Could not save the recording",
                    &format!(
                        "The recordings folder {} can't be used: {e}
The take is still open; save it with File > Save As.",
                        dir.display()
                    ),
                );
                return None;
            }
        };
        match audio::save_any(&path, take, 32, true, false) {
            Ok(()) => {
                self.status = format!("Recording saved to {}", path.display());
                Some(path)
            }
            Err(e) => {
                self.message(
                    "Could not save the recording",
                    &format!(
                        "{e}
The take is still open; save it with File > Save As."
                    ),
                );
                None
            }
        }
    }

    /// Follow the sound devices: a device that went away (unplugged, the system's audio
    /// restarted) is opened again, a recording through it is kept and the person told (REVIEW
    /// item 42); an output that opened at another rate re-syncs the mix (item 43).
    pub(crate) fn follow_audio_devices(&mut self) {
        // each side on its own: a lost microphone never stops playback or reopens the output
        // (REVIEW item 297)
        if self.engine.take_device_lost() {
            let recording = self.engine.lock().recording;
            if recording {
                self.finish_recording();
            }
            self.engine.lock().playing = false;
            self.engine.restart_output();
            let what = if recording { " The recording stopped there; what was recorded is kept." } else { "" };
            self.message(
                "Audio device",
                &format!("The sound output device was disconnected or stopped working. AudioCraft opened it again.{what}"),
            );
        }
        if self.engine.take_input_lost() {
            let recording = self.engine.lock().recording;
            if recording {
                self.finish_recording();
            }
            // opened again when it is next needed (an armed or monitored track)
            self.engine.drop_input();
            let what = if recording { " The recording stopped there; what was recorded is kept." } else { "" };
            self.message(
                "Audio device",
                &format!("An input device (microphone or audio interface) was disconnected or stopped working.{what}"),
            );
        }
        if std::mem::take(&mut self.engine.rate_changed) {
            self.mix_key = (u64::MAX, 0, 0);
        }
    }

    /// Follow the memory a recording uses (ISSUES #798; each frame while recording): the minutes
    /// of recording the free memory still holds show in the status bar; below
    /// `REC_WARN_MINUTES` the person is told once; below `REC_STOP_MINUTES`, or when the take's
    /// chunks can't be had at all (`refilled` false), the take is stopped and kept before it
    /// turns into silence. Free memory is asked at most once a second.
    fn watch_recording_memory(&mut self, refilled: bool) {
        let now = std::time::Instant::now();
        let due = self.extra.rec_mem.asked.is_none_or(|t| now.duration_since(t).as_secs_f64() >= 1.0);
        if due {
            self.extra.rec_mem.asked = Some(now);
            self.extra.rec_mem.minutes_left = self.recording_minutes_left();
        }
        let left = self.extra.rec_mem.minutes_left;
        if !refilled || left.is_some_and(|m| m < REC_STOP_MINUTES) {
            self.stop();
            self.message(
                "Recording stopped",
                "The computer's memory is nearly full, so recording stopped before the take turned into silence. What was recorded is kept.\nClose other programs or files to record longer.",
            );
            return;
        }
        if let Some(m) = left
            && m < REC_WARN_MINUTES
            && !self.extra.rec_mem.warned
        {
            self.extra.rec_mem.warned = true;
            self.message(
                "Memory running low",
                &format!(
                    "The computer's memory holds only about {} more of this recording. Recording stops by itself before it runs out, and what was recorded is kept.\nClose other programs or files to record longer.",
                    minutes_text(m)
                ),
            );
        }
    }

    /// The minutes of recording the free memory still holds at this take's channels and rate
    /// (32-bit float samples, less `REC_MEMORY_SPARE` for the rest of the program and the one
    /// channel the join at Stop copies at a time). None when it can't be told.
    pub(crate) fn recording_minutes_left(&self) -> Option<f64> {
        let (chans, rate, frames) = {
            let s = self.engine.lock();
            (s.rec.channels(), s.rec_rate, s.rec.frames())
        };
        let per_min = chans as f64 * rate as f64 * 4.0 * 60.0;
        if per_min <= 0.0 {
            return None;
        }
        let free = crate::sysinfo::available_memory()? as f64;
        let join = frames as f64 * 4.0;
        Some(((free - REC_MEMORY_SPARE - join) / per_min).max(0.0))
    }

    fn finish_recording(&mut self) {
        let rec = match self.engine.stop_recording_checked() {
            None => return,
            Some(Ok(rec)) => rec,
            Some(Err(kept)) => {
                self.keep_unjoined_take(&kept);
                return;
            }
        };
        if self.engine.lock().rec_overrun {
            self.message(
                "Recording",
                "Some input was lost from this take: AudioCraft was too busy to keep up. The take is kept as recorded.",
            );
        }
        self.place_take(rec);
    }

    /// A take too large to join in the memory left (ISSUES #798) is written straight to the
    /// recordings folder from its chunks, and the person told where; it is not opened (there is
    /// no memory for it).
    fn keep_unjoined_take(&mut self, kept: &crate::engine::Unjoined) {
        self.recording_file = None;
        self.recording_at = None;
        self.punch = None;
        let dir = self.prefs.recordings_dir();
        let saved = unique_take_path(&dir, "Recording").and_then(|p| kept.write_wav(&p).map(|n| (p, n)));
        match saved {
            Ok((path, frames)) => {
                let mins = frames as f64 / kept.rate.max(1) as f64 / 60.0;
                self.status = format!("Recording saved to {}", path.display());
                self.message(
                    "Recording saved to a file",
                    &format!(
                        "The take ({}, {} channels) is too large to open with the memory left, so it was saved as it is to\n{}\nOpen it once more memory is free (close other programs or files).",
                        minutes_text(mins),
                        kept.channels(),
                        path.display()
                    ),
                );
            }
            Err(e) => self.message(
                "Could not keep the recording",
                &format!("The take is too large to open with the memory left, and it could not be saved to {}: {e}", dir.display()),
            ),
        }
    }

    /// A finished take goes where it was recorded: the armed tracks' clips (Multitrack), or
    /// into the file recorded into at the time recording began (Waveform).
    pub(crate) fn place_take(&mut self, rec: AudioData) {
        let into = self.recording_file.take();
        let Some((mut at, track)) = self.recording_at.take() else {
            return;
        };
        // punch-in: only the part inside the time selection is kept
        let mut rec = rec;
        if let Some((a, b)) = self.punch.take() {
            let rate = rec.rate.max(1) as f64;
            let (keep_a, keep_b) = (a.max(at), b.min(at + rec.duration()));
            if keep_b <= keep_a {
                self.status = "Nothing was recorded inside the time selection".into();
                return;
            }
            rec = rec.slice(
                ((keep_a - at) * rate).round() as usize,
                ((keep_b - at) * rate).round() as usize,
            );
            at = keep_a;
        }
        match (self.mode, track) {
            (Mode::Multitrack, Some(t)) => {
                let rate = self.session.as_ref().map(|s| s.rate).unwrap_or(48000);
                // every armed track gets a take of its own input: a mono input makes a mono
                // take, a stereo pair a stereo one (tracks on the same input share one file)
                let targets: Vec<(usize, String, [usize; 2])> = self
                    .session
                    .as_ref()
                    .map(|s| {
                        let mut v: Vec<(usize, String, [usize; 2])> = s
                            .tracks
                            .iter()
                            .enumerate()
                            .filter(|(_, t)| t.arm && t.can_record())
                            .map(|(i, t)| (i, t.name.clone(), crate::extras::input_channels(&t.io.input)))
                            .collect();
                        if v.is_empty()
                            && let Some(tr) = s.tracks.get(t) {
                                v.push((t, tr.name.clone(), crate::extras::input_channels(&tr.io.input)));
                            }
                        v
                    })
                    .unwrap_or_default();
                let mut made: Vec<([usize; 2], u64, String, f64)> = vec![];
                let mut placed: Vec<(usize, u64, String, f64)> = vec![];
                for (ti, tname, chans) in targets {
                    let last = rec.channels().saturating_sub(1);
                    let chans = [chans[0].min(last), chans[1].min(last)];
                    if let Some(m) = made.iter().find(|m| m.0 == chans) {
                        placed.push((ti, m.1, m.2.clone(), m.3));
                        continue;
                    }
                    let take = input_take(&rec, chans);
                    let d = take.conform(rate, take.channels());
                    let len = d.duration();
                    let n = self.files.len() + 1;
                    let wanted = format!("{tname}_Recorded {n:03}");
                    // the take goes to the recordings folder right away, so it is never lost
                    let saved = self.save_take(&d, &wanted);
                    let name = saved
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or(format!("{wanted}.wav"));
                    let cur = self.current;
                    let fid = self.add_file(name.clone(), saved, d, 32, true, "Record");
                    self.current = cur.or(Some(fid));
                    made.push((chans, fid, name.clone(), len));
                    placed.push((ti, fid, name, len));
                }
                if let Some(s) = &mut self.session {
                    for (ti, fid, name, len) in placed {
                        let cid = s.id();
                        if let Some(tr) = s.tracks.get_mut(ti) {
                            tr.clips.push(crate::session::Clip::new(cid, fid, name.trim_end_matches(".wav").into(), at, len));
                            // a take on a track off screen is not selected (Delete would remove it unseen)
                            if s.on_screen(ti) {
                                s.selected_clip = Some(cid);
                            }
                        }
                    }
                }
                self.session_push("Record");
            }
            _ => {
                // the file recorded into, even when another one is current now; a take begun
                // with no file open (or whose file was closed) becomes a file of its own
                let target = into.filter(|id| self.file(*id).is_some());
                let stem = target
                    .and_then(|id| self.file(id))
                    .map(|f| {
                        format!(
                            "{} take",
                            crate::library::stem_or(std::path::Path::new(&f.name), "")
                        )
                    })
                    .unwrap_or_else(|| "Untitled Recording".into());
                let take = rec.conform(rec.rate, rec.channels().min(2));
                let saved = self.save_take(&take, &stem);
                if let Some(f) = target.and_then(|id| self.file_mut(id)) {
                    let r = f.data.rate as f64;
                    let d = f.data.inserted((at * r) as usize, &rec);
                    let len = rec.duration();
                    f.selection = Some((at, at + len));
                    f.push("Record", d);
                } else {
                    let name = saved
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or("Untitled Recording.wav".into());
                    self.add_file(name, saved, take, 32, true, "Record");
                }
            }
        }
        if !self.status.starts_with("Recording saved") {
            self.status = "Recording finished".into();
        }
    }

    pub fn refresh_mix(&mut self, force: bool) {
        if !force && self.engine.lock().files_preview.is_some() {
            // the Files panel has its own preview player: don't disturb the session mix
            return;
        }
        let Some(s) = &self.session else { return };
        // the crossfade and overlap preferences change what plays too
        let fv: u64 = self.files.iter().map(|f| f.version).sum::<u64>().wrapping_add(crate::prefs::mix_prefs_stamp() << 56);
        let key = (s.revision, fv, self.files.len());
        let is_mix = matches!(self.engine.lock().source, Source::Mix(_));
        if !force && key == self.mix_key && is_mix {
            return;
        }
        self.mix_key = key;
        self.update_prerenders();
        let Some(s) = &self.session else { return };
        let files = &self.files;
        let pre = &self.prerender;
        let mix = s.snapshot_with(
            &|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()),
            &|tid| pre.get(&tid).map(|p| p.range()).filter(|r| !r.chunks.is_empty()),
        );
        // (dropped after the lock: what the chains let go of is freed then)
        let mut ready = self.engine.ready_mix(&mix);
        let mut sh = self.engine.lock();
        if sh.playing && sh.end < 1e8 && !sh.looping && !sh.hold_end {
            sh.end = sh.end.max(mix.length);
        }
        sh.source = Source::Mix(Arc::new(mix));
        sh.sync_mix_chains_with(&mut ready);
    }

    /// The content hash a pre-render belongs to: the track as played (minus fader, pan, mute
    /// and solo, which act after the render) and the files it plays.
    pub(crate) fn prerender_key(&self, t: &crate::session::Track) -> u64 {
        // only what the render holds: a change to anything else (the fader, a send's level, a
        // post-fader rack's knob, the look of the track) never renders it again
        let mut tr = Self::prerender_copy(t);
        tr.name = String::new();
        tr.color = [0, 0, 0];
        tr.height = 0.0;
        tr.minimized = false;
        tr.hidden = false;
        tr.show_vol_env = false;
        tr.arm = false;
        tr.io.input = String::new();
        tr.io.monitor = false;
        // automation Off or on (Read, Latch...) decides whether the effect automation in the
        // render plays: a switch between them renders again
        tr.io.automation = (t.io.automation != 0) as u8;
        tr.send = Default::default();
        let fv: u64 = self.files.iter().map(|f| f.version).sum();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(&serde_json::to_string(&tr).unwrap_or_default(), &mut h);
        std::hash::Hash::hash(&fv, &mut h);
        std::hash::Hash::hash(&crate::prefs::mix_prefs_stamp(), &mut h);
        std::hash::Hasher::finish(&h)
    }

    /// Forget pre-renders that no longer match their track (an edit), or whose track has
    /// Pre-render off, so nothing ever plays stale audio. New renders start in
    /// [`App::prerender_tick`].
    pub fn update_prerenders(&mut self) {
        let Some(s) = &self.session else {
            self.prerender.clear();
            self.prerender_keys = None;
            return;
        };
        // the content hashes only change with the session or its files: worked out once per
        // change, not every frame (hashing means writing out every pre-rendered track)
        // ... and with which tracks have Pre-render on (cheap to check every frame)
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for t in s.tracks.iter().filter(|t| t.prerender) {
            std::hash::Hash::hash(&t.id, &mut h);
        }
        std::hash::Hash::hash(&self.files.iter().map(|f| f.version).sum::<u64>(), &mut h);
        // a crossfade or overlap preference changed: every pre-render is made again
        std::hash::Hash::hash(&crate::prefs::mix_prefs_stamp(), &mut h);
        let fv = std::hash::Hasher::finish(&h);
        let stamp = (s.revision, fv, self.files.len());
        if self.prerender_keys.as_ref().map(|k| k.0) != Some(stamp) {
            let want: std::collections::HashMap<u64, u64> = s
                .tracks
                .iter()
                .filter(|t| t.prerender)
                .map(|t| (t.id, self.prerender_key(t)))
                .collect();
            self.prerender_keys = Some((stamp, want));
        }
        let want = self
            .prerender_keys
            .as_ref()
            .map(|k| k.1.clone())
            .unwrap_or_default();
        self.prerender
            .retain(|id, c| want.get(id).is_some_and(|k| *k == c.key));
    }

    /// Does the track have anything that rings on (track, EQ or clip effects)?
    fn prerender_has_fx(t: &crate::session::Track) -> bool {
        t.rack.iter().any(|e| e.enabled)
            || (t.eq_on && !t.eq.is_empty())
            || t.clips.iter().any(|c| c.rack.iter().any(|e| e.enabled))
    }

    /// The track as its pre-render renders it: clips, clip effects and (for a pre-fader rack)
    /// the track's effects; the fader, pan, their automation, mute and solo (its own and its
    /// group's) and routing act on it afterwards, live.
    fn prerender_copy(t: &crate::session::Track) -> crate::session::Track {
        let mut tr = t.clone();
        tr.volume_db = 0.0;
        tr.pan = 0.0;
        tr.mute = false;
        tr.solo = false;
        // out of its group: a muted one made the kept render silence (ISSUES #913)
        tr.group = None;
        tr.prerender = false;
        // the polarity is applied live with the fader: in the render too, it would cancel out
        tr.io.invert = false;
        // a post-fader rack runs live after the fader (the fader and its automation come
        // first): the render then holds only the clips and their effects, so the mix (and a
        // pre-fader send's dry sound) is the same with Pre-render on or off
        // a bus's rack also takes what the other tracks send it, live: its render holds only
        // its own clips (and their effects), as with a post-fader rack
        if !tr.fx.pre_fader || t.bus {
            tr.rack.clear();
            tr.eq_on = false;
            tr.fx = crate::dsp::RackOpts::default();
            tr.auto.params.retain(|p| !p.key.starts_with("fx.") && !p.key.starts_with("eq.") && !p.key.starts_with("rack."));
        }
        tr.fx.pre_fader = true;
        tr.vol_env.clear();
        tr.auto.pan_env.clear();
        tr.auto.params.retain(|p| p.key != "mute");
        // rendered on its own, straight out (its routing applies when it plays), as a plain
        // track (a bus's inputs are not in the render)
        tr.io.output = "Master".into();
        tr.bus = false;
        tr.send.on = false;
        tr
    }

    /// Start a track's render at `from` (session seconds), with a little pre-roll so its
    /// effects already ring when the kept audio begins.
    fn prerender_start(&self, t: &crate::session::Track, key: u64, from: f64) -> Option<PreCache> {
        let s = self.session.as_ref()?;
        let tr = Self::prerender_copy(t);
        let has_fx = Self::prerender_has_fx(&tr);
        let content_end = tr.clips.iter().map(|c| c.end()).fold(0.0, f64::max);
        let mut one = s.clone();
        one.tracks = vec![tr];
        one.master_db = 0.0;
        one.master.mute = false;
        one.master.rack.clear();
        one.master.vol_env.clear();
        one.metronome.on = false;
        let files = &self.files;
        let mix = one.snapshot(&|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()));
        let rate = s.rate.max(1);
        let max_tail = if has_fx {
            self.prefs.prerender_max_tail_s.max(0.0) as f64
        } else {
            0.0
        };
        let from = from.max(0.0);
        let preroll_frames = if has_fx {
            (from.min(2.0) * rate as f64).round() as usize
        } else {
            0
        };
        let a = from - preroll_frames as f64 / rate as f64;
        let render = crate::session::MixRender::new(&mix, rate, a, content_end + max_tail);
        Some(PreCache {
            key,
            mix,
            render,
            rate,
            start: a + preroll_frames as f64 / rate as f64,
            skip: preroll_frames,
            chunks: vec![],
            pending: [vec![], vec![]],
            content_end,
            end: content_end + max_tail,
            tail_done: false,
            quiet: 0,
            has_fx,
            window: (from, from),
        })
    }

    /// The stretch each pre-rendered track should hold now: the whole track when it fits its
    /// share of the cache cap, otherwise a window around the playhead (ahead / behind from
    /// Preferences), never longer than the share.
    fn prerender_window(&self, c_end: f64, playhead: f64, tracks: usize) -> (f64, f64, bool) {
        let rate = self.session.as_ref().map(|s| s.rate).unwrap_or(48000).max(1) as f64;
        let share_bytes =
            (self.prefs.prerender_cap_mb.max(1.0) as f64 * 1024.0 * 1024.0) / tracks.max(1) as f64;
        let share_secs = share_bytes / (rate * 8.0);
        if c_end <= share_secs {
            return (0.0, c_end, true);
        }
        let ahead = self.prefs.prerender_ahead_s.max(0.5) as f64;
        let behind = self.prefs.prerender_behind_s.max(0.0) as f64;
        let mut a = (playhead - behind).max(0.0);
        let mut b = (playhead + ahead).min(c_end);
        if b - a > share_secs {
            // the share is smaller than ahead + behind: give each side its part
            let k = share_secs / (ahead + behind).max(1e-9);
            a = (playhead - behind * k).max(0.0);
            b = (a + share_secs).min(c_end);
        }
        (a, b.max(a), false)
    }

    /// Advance the pre-renders for about `budget`: each follows the playhead (or fills the
    /// whole track when it fits the cap), renders past the last clip until its effects fall
    /// silent, and hands new audio to the playing mix. True while any render has work left.
    pub fn prerender_tick(&mut self, budget: std::time::Duration) -> bool {
        self.update_prerenders();
        let Some(s) = self.session.as_ref() else {
            return false;
        };
        let tracks: Vec<crate::session::Track> =
            s.tracks.iter().filter(|t| t.prerender && (!t.bus || !t.clips.is_empty())).cloned().collect();
        if tracks.is_empty() {
            return false;
        }
        let playhead = s.cursor.max(0.0);
        let n = tracks.len();
        // plan: (re)start caches and set each one's window
        for t in &tracks {
            let key = match self.prerender_keys.as_ref().and_then(|k| k.1.get(&t.id)) {
                Some(k) => *k,
                None => self.prerender_key(t),
            };
            let c_end = match self.prerender.get(&t.id) {
                Some(c) => c.end,
                None => {
                    let ce = t.clips.iter().map(|c| c.end()).fold(0.0, f64::max);
                    ce + if Self::prerender_has_fx(t) {
                        self.prefs.prerender_max_tail_s.max(0.0) as f64
                    } else {
                        0.0
                    }
                }
            };
            let (wa, wb, whole) = self.prerender_window(c_end, playhead, n);
            let restart = match self.prerender.get(&t.id) {
                None => true,
                Some(c) => {
                    // the playhead left the rendered stretch (a jump back before it, or
                    // forward past what is rendered): start over where it is now
                    // (a render a little behind a playing playhead keeps going: only a real
                    // jump, more than the "ahead" distance, starts it over)
                    let jump = (self.prefs.prerender_ahead_s as f64).max(1.0);
                    (!whole && (playhead < c.start - 1e-3 || playhead > c.rendered_to() + jump))
                        || (whole && c.start > 1e-6)
                }
            };
            if restart {
                // a following render starts AT the playhead (what plays next comes first); the
                // stretch behind it fills in as playback moves on. Starting "behind" first made
                // a playing playhead outrun the render, so it restarted over and over and never
                // caught up.
                let from = if whole { wa } else { playhead.clamp(wa, wb.max(wa)) };
                if let Some(c) = self.prerender_start(t, key, from) {
                    self.prerender.insert(t.id, c);
                }
            }
            if let Some(c) = self.prerender.get_mut(&t.id) {
                c.window = (wa, wb);
                if !whole {
                    c.trim_before(wa);
                }
            }
        }
        // render, a block at a time per track in turn, until the budget is used
        let t0 = std::time::Instant::now();
        let mut ids: Vec<u64> = tracks.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        let mut grew = false;
        loop {
            let mut any = false;
            for id in &ids {
                let Some(c) = self.prerender.get_mut(id) else {
                    continue;
                };
                if !c.wants_more() {
                    continue;
                }
                any = true;
                grew |= c.step();
                if t0.elapsed() >= budget {
                    break;
                }
            }
            if !any || t0.elapsed() >= budget {
                break;
            }
        }
        let busy = self.prerender.values().any(|c| c.wants_more());
        // hand the new audio to playback (at most ten times a second while rendering)
        let due = self
            .prerender_pushed
            .is_none_or(|t| t.elapsed() >= std::time::Duration::from_millis(100));
        if grew && (due || !busy) {
            self.prerender_pushed = Some(std::time::Instant::now());
            self.mix_key.0 = u64::MAX;
            self.refresh_mix(false);
            if !busy {
                self.status = "Track pre-rendered".into();
            }
        }
        busy
    }

    /// Run the pre-renders until they have nothing left to do at the current playhead (tests).
    #[cfg(test)]
    pub fn finish_prerenders(&mut self) {
        let mut guard = 0;
        while self.prerender_tick(std::time::Duration::from_secs(3600)) && guard < 1000 {
            guard += 1;
        }
        // make sure playback has the last piece
        self.mix_key.0 = u64::MAX;
        self.refresh_mix(false);
    }

    /// What the pre-render gauge shows: `None` when no track has Pre-render on. Pre-render is
    /// per track: `ready` lists the stretches where the pre-rendered tracks have audio and it is
    /// already rendered (from a track's first clip to its last, or a tail being rendered past
    /// it). A finished render shows as a bar the length of those tracks; a render following the
    /// playhead shows its moving stretch.
    pub fn prerender_gauge(&self) -> Option<PrerenderGauge> {
        let s = self.session.as_ref()?;
        // a bus's own clips are pre-rendered too (its input from the other tracks stays live):
        // left out, a bus holding the session's first clips left that stretch never ready
        let pre: Vec<&crate::session::Track> = s.tracks.iter().filter(|t| t.prerender && (!t.bus || !t.clips.is_empty())).collect();
        if pre.is_empty() {
            return None;
        }
        let first = s
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter())
            .map(|c| c.start)
            .fold(f64::INFINITY, f64::min);
        let mut last = s
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter())
            .map(|c| c.end())
            .fold(0.0f64, f64::max);
        let first = if first.is_finite() { first } else { 0.0 };
        let mut missing: Vec<(f64, f64)> = vec![];
        let (mut wa, mut wb) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut done_n, mut total_n) = (0.0f64, 0.0f64);
        let mut bytes = 0usize;
        let mut busy = false;
        let mut edge: Option<f64> = None;
        // where pre-rendered tracks have audio at all: only there can the bar be "ready"
        let mut content: Vec<(f64, f64)> = vec![];
        for t in &pre {
            let cs = t.clips.iter().map(|c| c.start).fold(f64::INFINITY, f64::min);
            let ce = t.clips.iter().map(|c| c.end()).fold(0.0f64, f64::max);
            if !cs.is_finite() {
                continue; // no clips: nothing to render
            }
            let Some(c) = self.prerender.get(&t.id) else {
                // not started yet: all of it is still to do
                content.push((cs, ce));
                missing.push((cs, ce));
                busy = true;
                total_n += (ce - cs).max(1e-3);
                continue;
            };
            // the track's audio runs to its last clip, or on through a tail as it is rendered
            let shown_end = if c.tail_done {
                c.end.max(ce)
            } else {
                ce.max(c.rendered_to().min(c.end))
            };
            last = last.max(shown_end);
            content.push((cs, shown_end));
            let (a, b) = (c.start, c.rendered_to());
            if b <= a + 1e-9 {
                missing.push((cs, shown_end));
            } else {
                if a > cs {
                    missing.push((cs, a.min(shown_end)));
                }
                if b < shown_end {
                    missing.push((b.max(cs), shown_end));
                }
            }
            let w1 = c.window.1.min(c.end);
            wa = wa.min(c.window.0);
            wb = wb.max(w1);
            let want = (w1 - c.window.0).max(0.0);
            total_n += want;
            done_n += (b.min(w1) - a.max(c.window.0)).clamp(0.0, want);
            bytes += c.frames() * 8;
            if c.wants_more() {
                busy = true;
                edge = Some(edge.map_or(b, |e: f64| e.min(b)));
            }
        }
        if !wa.is_finite() || !wb.is_finite() {
            wa = first;
            wb = last;
        }
        let span = (first, last.max(first));
        // Pre-render is per track: the bar is filled only where the pre-rendered tracks have
        // audio (before a track's first clip and after its end it stays empty, not "ready")
        missing.extend(subtract_spans(span, content.clone()));
        // and the aim is drawn only where those tracks have audio
        let c0 = content.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
        let c1 = content.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
        if c0.is_finite() && c1.is_finite() {
            wa = wa.max(c0);
            wb = wb.min(c1);
        }
        Some(PrerenderGauge {
            span,
            ready: subtract_spans(span, missing),
            window: (wa.max(0.0), wb.max(0.0)),
            edge,
            progress: if total_n > 0.0 {
                (done_n / total_n).clamp(0.0, 1.0) as f32
            } else {
                1.0
            },
            busy,
            tracks: pre.len(),
            megabytes: bytes as f32 / (1024.0 * 1024.0),
            cap_megabytes: self.prefs.prerender_cap_mb,
        })
    }

    pub fn switch_mode(&mut self, m: Mode) {
        if m == self.mode {
            return;
        }
        self.stop();
        self.mode = m;
        if m == Mode::Waveform {
            self.center_tab = crate::app::CenterTab::Editor;
        }
    }

    /// A person asked for an editor. With an empty project, ask for the details of a new
    /// file or session first (the "New Audio File" / "New Multitrack Session" dialogs in
    /// the reference); once a real project exists the buttons just switch views.
    pub fn request_mode(&mut self, m: Mode) {
        let rate = self
            .cur()
            .map(|f| f.data.rate)
            .or_else(|| self.session.as_ref().map(|s| s.rate))
            .unwrap_or(48000);
        if let Some(d) = crate::dialogs::dialog_for_mode(
            m,
            rate,
            self.cur().is_some(),
            self.session.is_some(),
            self.files.len(),
        ) {
            self.dialog = Some(d);
            return;
        }
        self.switch_mode(m);
    }

    /// Show the Mixer. With no session yet it asks first, as the Multitrack button does (the
    /// New Session dialog), and the Mixer comes up once the session is made; Cancel stays put.
    pub fn open_mixer(&mut self) {
        if self.session.is_some() {
            self.switch_mode(Mode::Multitrack);
            self.center_tab = CenterTab::Mixer;
            return;
        }
        self.extra.mixer_after_session = true;
        self.request_mode(Mode::Multitrack);
        self.follow_mixer_request();
    }

    /// After the New Session dialog that `open_mixer` opened: the Mixer once the session exists,
    /// nothing more when the dialog was cancelled. Once a frame.
    pub fn follow_mixer_request(&mut self) {
        if !self.extra.mixer_after_session {
            return;
        }
        if self.session.is_some() {
            self.extra.mixer_after_session = false;
            self.switch_mode(Mode::Multitrack);
            self.center_tab = CenterTab::Mixer;
        } else if self.dialog.is_none() {
            self.extra.mixer_after_session = false;
        }
    }

    /// A ready session for diagnostics and tests (`--autoshot`): made at once, without asking.
    pub fn ensure_mixer_session(&mut self) {
        if self.session.is_none() {
            let s = mixer_session();
            self.set_session(s, "New Session");
            self.status = "Created a session for the Mixer".into();
        }
    }

    /// What late track workers kept off (a sync or flush), done once they finish, also after
    /// Stop (ISSUES #838); while playing also the copies lost rebuild answers took are made again,
    /// here and never on the audio thread (ISSUES #781). Each frame, and while the window is hidden,
    /// when only `logic` runs (ISSUES #860).
    pub(crate) fn engine_catch_up(&mut self, playing: bool) {
        if playing {
            self.engine.top_up_copies();
        } else {
            self.engine.catch_up_owed();
        }
    }

    /// Keep the engine's view of the world in sync with the UI.
    pub fn sync_engine(&mut self) {
        let (playing, mut pos, rec) = {
            let s = self.engine.lock();
            (s.playing, s.pos, s.recording)
        };
        // a take's chunks are made here, never in the input callback
        if rec {
            let refilled = self.engine.top_up_recording();
            self.watch_recording_memory(refilled);
            if !self.is_recording() {
                return;
            }
        } else {
            self.extra.rec_mem = Default::default();
        }
        if playing {
            self.watch_build_refusals();
            self.watch_late_blocks();
            self.watch_failed_tracks();
        }
        self.engine_catch_up(playing);
        // With no audio device (or in a frame-by-frame harness) the engine can be "playing" while
        // its position never leaves the point playback started at. Do not let that stale position
        // pull the visible playhead backwards: if the UI cursor has moved, move the engine to it.
        if playing && !rec && self.preview_audio.is_none() && (pos - self.play_origin).abs() < 1e-6 {
            let shown = self.cursor();
            if (shown - self.play_origin).abs() > 1e-3 {
                self.engine.lock().pos = shown;
                self.play_origin = shown;
                pos = shown;
            }
        }
        match self.mode {
            Mode::Waveform => {
                if let (Some(f), None) = (self.cur(), &self.preview_audio) {
                    let data = f.data.clone();
                    // the file's effects are copied and handed over only when they changed
                    // (here or in the engine), never compared under the engine's lock: two
                    // plug-ins with large states were copied every frame (REVIEW item 147)
                    let fid = f.id;
                    let ui_same = self.extra.synced_rack.as_ref().is_some_and(|(id, _, r)| *id == fid && crate::dsp::same_instances(r, &f.rack));
                    let rack_gen = self.engine.lock().rack_gen;
                    let in_step = ui_same && self.extra.synced_rack.as_ref().is_some_and(|(_, g, _)| *g == rack_gen);
                    let fresh = (!in_step).then(|| (f.rack.clone(), self.engine.ready_rack(&f.rack, data.channels())));
                    let opts = f.rack_opts();
                    let mut s = self.engine.lock();
                    let same = matches!(&s.source, Source::File(d) if Arc::ptr_eq(d, &data));
                    if !same {
                        if playing {
                            s.end = s.end.min(data.duration());
                        }
                        s.source = Source::File(data);
                        s.prepare_chains();
                        s.reset_meters();
                        self.meter_hold = [0.0; 2];
                        self.meter_hold_time = [0.0; 2];
                        self.meter_clip = [false; 2];
                        crate::fx3::reset_loudness();
                    }
                    match fresh {
                        None => s.set_rack_opts(opts),
                        Some((slots, mut ready)) => {
                            s.set_rack_with(&slots, opts, &mut ready);
                            let rack_gen = s.rack_gen;
                            drop(s);
                            self.extra.synced_rack = Some((fid, rack_gen, slots));
                        }
                    }
                }
            }
            // a dialog's preview keeps its own sound playing
            Mode::Multitrack if self.preview_audio.is_none() => self.refresh_mix(false),
            Mode::Multitrack => {}
        }
        if let (Some(src), true) = (self.stretch_src_time(), self.mode == Mode::Waveform && playing) {
            // Stretch and Pitch's sound plays: the playhead shows the point of the file heard
            // now, and a playhead the person moved (a click, a scrub) takes the sound there
            let shown = self.cur().map(|f| f.cursor);
            match (self.extra.stretch_shown, shown) {
                (Some(was), Some(now)) if (now - was).abs() > 1e-4 => self.stretch_seek(now),
                _ => {
                    let scroll_mode = crate::prefs::auto_scroll_mode();
                    let follow = self.auto_scroll && scroll_mode != 2 && playing;
                    if let Some(f) = self.cur_mut() {
                        f.cursor = src.clamp(0.0, f.data.duration());
                        if follow {
                            let w = f.view.1 - f.view.0;
                            let max_start = Some(f.data.duration() - w);
                            if let Some(v) = crate::prefs::follow_view(f.view, f.cursor, max_start, scroll_mode) {
                                f.view = v;
                            }
                        }
                        let c = f.cursor;
                        self.extra.stretch_shown = Some(c);
                    }
                }
            }
        } else if self.preview_audio.is_some() {
            // a dialog's preview plays: the playhead stays where OK will insert
        } else if playing || rec {
            // the auto-scroll button, and how the view follows (Preferences > General)
            let scroll_mode = crate::prefs::auto_scroll_mode();
            let follow = self.auto_scroll && scroll_mode != 2;
            match self.mode {
                Mode::Waveform => {
                    if let Some(f) = self.cur_mut() {
                        if playing {
                            f.cursor = pos.min(f.data.duration());
                        }
                        if follow && playing {
                            let w = f.view.1 - f.view.0;
                            let max_start = Some(f.data.duration() - w);
                            if let Some(v) =
                                crate::prefs::follow_view(f.view, f.cursor, max_start, scroll_mode)
                            {
                                f.view = v;
                            }
                        }
                    }
                }
                Mode::Multitrack => {
                    if let Some(s) = &mut self.session {
                        if playing {
                            s.cursor = pos;
                        }
                        if follow && playing
                            && let Some(v) =
                                crate::prefs::follow_view(s.view, s.cursor, None, scroll_mode)
                            {
                                s.view = v;
                            }
                    }
                }
            }
        } else if self.was_playing {
            // playback ended on its own (a punch-in recording ends with it)
            self.was_playing = false;
            if self.is_recording() {
                self.stop();
            }
            if self.return_on_stop {
                let o = self.play_origin;
                self.set_mode_cursor(o);
            }
        }
    }

    // ------------------------------------------------------------ sessions

    /// Write a `.sesx` (after the compatibility check) and mark the session saved.
    /// `fp` is the session's content fingerprint when Save was chosen (what `copy` holds).
    pub fn finish_sesx_save(&mut self, path: &std::path::Path, copy: &Session, files: &[String], writes: &[SourceWrite], fp: u64) {
        let Some(written) = self.commit_session_save(writes, || crate::sesx::export(copy, files, path)) else {
            return;
        };
        match written {
            Ok(()) => {
                self.note_saved(path);
                // only the session the file was written from takes its path
                if let Some(s) = self.session.as_mut().filter(|s| s.uid == copy.uid) {
                    s.path = Some(path.to_path_buf());
                    if let Some(n) = path.file_name() {
                        s.name = crate::library::bare_name(&n.to_string_lossy());
                    }
                    if s.content_fp() == fp {
                        s.mark_saved();
                    } else {
                        // edited while the question waited: the file holds the content from
                        // when Save was chosen, and the edits still ask to be saved
                        s.saved_fp = Some(fp);
                        s.dirty = true;
                    }
                }
                self.status = format!("Saved session {}", path.display());
                if let Some(n) = self.extra.save_note.take() {
                    self.status.push_str(&n);
                }
                self.add_recent(path);
            }
            Err(e) => self.message("Could not save session", &e),
        }
    }

    /// The clips whose source is not an open file, named for a message; such a clip has nowhere
    /// to point in a saved session (it was pointed at the session's first file, and played the
    /// wrong audio when reopened).
    fn clips_without_source(&self) -> Vec<String> {
        let Some(s) = &self.session else { return vec![] };
        s.tracks
            .iter()
            .flat_map(|t| t.clips.iter())
            .filter(|c| self.file(c.file_id).is_none())
            .map(|c| format!("\u{201c}{}\u{201d}", c.name))
            .collect()
    }

    /// Write a session with its planned sources (`writes`): every source still open, each
    /// staged beside its target with its metadata, then the session file (`write_session`),
    /// then the staged sources moved into place and adopted. A source closed meanwhile, or a
    /// staging or session write that fails, says so and changes nothing (the staged files are
    /// taken away). Returns the session write's result, or None when it never ran.
    fn commit_session_save(
        &mut self,
        writes: &[SourceWrite],
        write_session: impl FnOnce() -> Result<(), String>,
    ) -> Option<Result<(), String>> {
        let gone: Vec<String> = writes
            .iter()
            .filter(|w| self.file(w.id).is_none())
            .map(|w| crate::library::file_name_of(&w.path))
            .collect();
        if !gone.is_empty() {
            self.message(
                "Could not save session",
                &format!("{} was closed before the session was written, so the session was not saved.", gone.join(", ")),
            );
            return None;
        }
        let mut staged: Vec<PathBuf> = vec![];
        for w in writes {
            let tmp = w.staged();
            // a name already there is never written over (nor later taken away)
            if tmp.exists() || w.backup().exists() {
                Self::remove_staged(&staged);
                self.message(
                    "Could not save session audio",
                    &format!("{} or {} is already there; nothing was written.", tmp.display(), w.backup().display()),
                );
                return None;
            }
            if let Err(e) = audio::save_with_meta(&tmp, &w.data, w.bits, w.float, w.bwf, &w.meta) {
                let _ = std::fs::remove_file(&tmp);
                Self::remove_staged(&staged);
                self.message("Could not save session audio", &e);
                return None;
            }
            staged.push(tmp);
        }
        // a file that appeared at a target while the save waited is never written over
        // without asking: the save stops, and saying so lets the person choose again
        let appeared: Vec<String> = writes
            .iter()
            .filter(|w| w.path.exists() && !w.own.as_ref().is_some_and(|o| crate::library::same_file(o, &w.path)))
            .map(|w| w.path.display().to_string())
            .collect();
        if !appeared.is_empty() {
            Self::remove_staged(&staged);
            self.message(
                "Could not save session",
                &format!("{} appeared while the save waited, so nothing was written. Save again to pick a free name.", appeared.join(", ")),
            );
            return None;
        }
        // the sources go into place first (a file replaced waits as a backup), then the session
        // file: anything failing puts every file back as it was, and nothing counts as saved
        let mut placed: Vec<&SourceWrite> = vec![];
        // the backups this save made (only these are deleted or put back)
        let mut backed: Vec<PathBuf> = vec![];
        for w in writes {
            let had = w.path.exists();
            let moved = (|| {
                if had {
                    rename_retrying(&w.path, &w.backup())?;
                    backed.push(w.backup());
                }
                rename_retrying(&w.staged(), &w.path)
            })();
            if let Err(e) = moved {
                let mut lost = vec![];
                if had && !w.path.exists()
                    && let Err(e2) = rename_retrying(&w.backup(), &w.path) {
                        lost.push(Self::left_in_backup(w, &e2));
                    }
                lost.extend(Self::roll_back(&placed, &backed));
                Self::remove_staged(&staged);
                let mut msg = format!("{} could not be put in place: {e}", w.path.display());
                for l in lost {
                    msg.push_str("\n\n");
                    msg.push_str(&l);
                }
                return Some(Err(msg));
            }
            placed.push(w);
        }
        let written = write_session();
        if let Err(e) = &written {
            let lost = Self::roll_back(&placed, &backed);
            if !lost.is_empty() {
                return Some(Err(format!("{e}\n\n{}", lost.join("\n\n"))));
            }
            return Some(written);
        }
        for b in &backed {
            let _ = std::fs::remove_file(b);
        }
        for w in writes {
            if let Some(f) = self.file_mut(w.id) {
                f.path = Some(w.path.clone());
                // the tab shows the file it now is ("song (2).wav", not "song.mp3")
                f.name = crate::library::file_name_of(&w.path);
                // saved is the state that was written, wherever the history holds it now (an
                // edit made while the question waited stays unsaved)
                f.saved_pos = f.history.iter().position(|h| Arc::ptr_eq(&h.1, &w.data));
                f.refresh_disk_identity();
            }
        }
        Some(written)
    }

    /// Undo the sources a failed session save put in place: each new file taken away, each
    /// replaced file put back from its backup. Returns, for a file that could not be put back,
    /// where its audio is now (said in the error, never left unsaid under a hidden name).
    /// `backed` are the backups this save made: only those are put back (a file of the same
    /// kind left by another save, or another run, is never touched).
    pub(crate) fn roll_back(placed: &[&SourceWrite], backed: &[PathBuf]) -> Vec<String> {
        let mut lost = vec![];
        for w in placed {
            let _ = std::fs::remove_file(&w.path);
            let backup = w.backup();
            if backed.contains(&backup)
                && let Err(e) = rename_retrying(&backup, &w.path) {
                    lost.push(Self::left_in_backup(w, &e));
                }
        }
        lost
    }

    /// The words for a replaced file that could not be put back from its backup.
    fn left_in_backup(w: &SourceWrite, e: &std::io::Error) -> String {
        format!(
            "{} could not be put back ({e}). Its audio is in {}: rename that file back to {}.",
            w.path.display(),
            w.backup().display(),
            crate::library::file_name_of(&w.path)
        )
    }

    /// `path`, or a free name beside it ("Song (2).sesx") when another file has that name; the
    /// session's own file (`own`, rule P2) may be written over.
    fn free_session_name(&self, path: PathBuf, own: Option<&std::path::Path>) -> PathBuf {
        if !path.exists() || own.is_some_and(|o| crate::library::same_file(o, &path)) {
            return path;
        }
        crate::library::free_name(&path)
    }

    /// Save the session to `path` (Save as AudioCraft Session, a replace answered). The
    /// session keeps its old path when the save does not happen.
    pub fn save_session_to(&mut self, path: PathBuf) {
        self.extra.session_target = Some(path);
        self.save_session(false);
        self.extra.session_target = None;
    }

    /// Take away the staging files of a session save that did not happen.
    fn remove_staged(staged: &[PathBuf]) {
        for p in staged {
            let _ = std::fs::remove_file(p);
        }
    }

    pub fn save_session(&mut self, save_as: bool) {
        // what open plug-in windows hold goes into the session first (REVIEW item 244)
        self.plug_flush_states();
        // a note left by an earlier save that was cancelled or failed is not this one's
        self.extra.save_note = None;
        // said before asking where: a save that cannot happen never asks for a path first
        let lost = self.clips_without_source();
        if !lost.is_empty() {
            let one = lost.len() == 1;
            let body = format!(
                "The source audio of {} {} is no longer open, so the session cannot say which file {} {}. Remove {} or open {} source again, then save.",
                if one { "the clip" } else { "the clips" },
                lost.join(", "),
                if one { "it" } else { "they" },
                if one { "plays" } else { "play" },
                if one { "the clip" } else { "the clips" },
                if one { "its" } else { "their" },
            );
            self.message("Could not save session", &body);
            return;
        }
        let Some(s) = &self.session else { return };
        // a plain Save writes the very file the session came from, when it is a format AudioCraft
        // writes; any other (the older .audiocraft, which is only read) asks where instead of
        // quietly writing a file of another name
        let ext_now = s
            .path
            .as_ref()
            .and_then(|p| p.extension())
            .map(|e| e.to_string_lossy().to_ascii_lowercase());
        let writable = matches!(ext_now.as_deref(), Some("sesx" | "acsession" | "xml"));
        let target = self.extra.session_target.take();
        let path = if let Some(t) = target {
            t
        } else if save_as || !writable {
            // the dialog starts with the bare name (no extension) and the session's current
            // format first, so picking another format never stacks extensions
            let current = match ext_now.as_deref() {
                Some("acsession" | "audiocraft") => "acsession".to_string(),
                _ => "sesx".to_string(),
            };
            let sesx = ("Session XML (*.sesx)", ["sesx"]);
            let acs = ("AudioCraft session (*.acsession)", ["acsession"]);
            let (first, second) = if current == "acsession" {
                (acs, sesx)
            } else {
                (sesx, acs)
            };
            let mut dlg = rfd::FileDialog::new()
                .add_filter(first.0, &first.1)
                .add_filter(second.0, &second.1)
                .set_file_name(crate::library::bare_name(&s.name));
            if let Some(d) = self.default_save_dir() {
                dlg = dlg.set_directory(d);
            }
            match dlg.ask_save() {
                Some(p) => {
                    let clean = crate::library::clean_save_path(&p, &["sesx", "acsession", "xml"], &current);
                    if crate::library::same_path(&clean, &p) {
                        // the name the system dialog confirmed (it asked about replacing it)
                        clean
                    } else {
                        // a name the dialog never saw: never over another session there
                        let own = s.path.clone();
                        let free = self.free_session_name(clean.clone(), own.as_deref());
                        if free != clean {
                            self.extra.save_note = Some(format!(
                                " (as {}: {} already holds another session)",
                                crate::library::file_name_of(&free),
                                crate::library::file_name_of(&clean)
                            ));
                        }
                        free
                    }
                }
                None => return,
            }
        } else {
            let Some(p) = s.path.clone() else { return };
            // the one repair a plain Save makes: a doubled session extension (an older
            // AudioCraft could leave "x.sesx.sesx"); said in the status bar, never quiet
            let clean = crate::library::clean_save_path(&p, &["sesx", "acsession", "xml"], "sesx");
            let same = |a: &std::path::Path, b: &std::path::Path| {
                a.file_name().map(|n| n.to_string_lossy().to_lowercase()) == b.file_name().map(|n| n.to_string_lossy().to_lowercase())
            };
            if same(&clean, &p) {
                p
            } else {
                // never over another session that already has the repaired name
                let clean = self.free_session_name(clean, Some(&p));
                self.extra.save_note = Some(format!(
                    " (as {}: its name had a doubled extension)",
                    crate::library::file_name_of(&clean)
                ));
                clean
            }
        };
        let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let mut used: Vec<u64> = crate::session::clip_file_ids(&s.tracks)
            .collect();
        used.sort();
        used.dedup();
        let mut paths: Vec<(u64, String)> = vec![];
        // names already taken by this save: two sources called the same never share a file
        let mut written: Vec<std::path::PathBuf> = vec![];
        // the changed sources are only planned here: written when the session file is (after
        // the .sesx question, which can be cancelled), and adopted once it was written
        let mut writes: Vec<SourceWrite> = vec![];
        let token = next_save_token();
        for id in used {
            let Some(f) = self.file(id) else { continue };
            let is_wav = f
                .path
                .as_ref()
                .and_then(|p| p.extension())
                .map(|e| e.eq_ignore_ascii_case("wav"))
                .unwrap_or(false);
            let need_write = f.path.is_none() || f.dirty() || (!is_wav && f.hist_pos > 0);
            let p = if need_write {
                let stem = crate::library::stem_or(std::path::Path::new(&f.name), "Audio");
                // a free name: never another file of this save, nor an unrelated file already
                // in the folder (the file's own earlier copy may be replaced)
                let own = f.path.clone();
                let mut p = dir.join(format!("{stem}.wav"));
                let mut n = 2;
                // compared as the file system does: "Song.WAV" is "Song.wav" on Windows, so an
                // edited source replaces itself instead of leaving "Song (2).wav" each save
                let taken = |p: &std::path::Path| {
                    written.iter().any(|w| crate::library::same_path(w, p))
                        || (p.exists() && !own.as_ref().is_some_and(|o| crate::library::same_file(o, p)))
                };
                while taken(&p) {
                    p = dir.join(format!("{stem} ({n}).wav"));
                    n += 1;
                }
                written.push(p.clone());
                writes.push(SourceWrite {
                    id,
                    path: p.clone(),
                    token: token.clone(),
                    own: own.clone(),
                    data: f.data.clone(),
                    bits: f.bits,
                    float: f.float,
                    bwf: f.bwf,
                    meta: f.meta.clone(),
                });
                p
            } else {
                f.path.clone().unwrap_or_default()
            };
            paths.push((id, p.to_string_lossy().to_string()));
        }
        let s = self.session.as_mut().unwrap();
        let mut tracks = s.tracks.clone();
        for t in tracks.iter_mut() {
            for c in t.clips.iter_mut() {
                // every clip's source is in `paths` (checked above)
                c.file_id = paths
                    .iter()
                    .position(|(id, _)| *id == c.file_id)
                    .unwrap_or(0) as u64;
            }
        }
        let is_xml = path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("sesx") || e.eq_ignore_ascii_case("xml"))
            .unwrap_or(false);
        if is_xml {
            // what the file will hold, with the name the session takes from it (the name is
            // part of the fingerprint: a Save As to a new name, or an Audition file whose
            // inner name differs, left the session looking edited for good)
            let fp = {
                let mut named = s.clone();
                if let Some(n) = path.file_name() {
                    named.name = crate::library::bare_name(&n.to_string_lossy());
                }
                named.content_fp()
            };
            let mut copy = s.clone();
            copy.tracks = tracks;
            let files: Vec<String> = paths.iter().map(|(_, p)| p.clone()).collect();
            // curves and shaped fades have no place in a .sesx: ask (or convert quietly)
            let issues = crate::compat::issues(&copy);
            if !issues.is_empty() {
                if self.prefs.warn_sesx_compat && self.screenshot.is_none() {
                    self.sesx_pending = Some(crate::compat::Pending {
                        path,
                        files,
                        copy,
                        issues,
                        convert: true,
                        writes,
                        fp,
                    });
                    return;
                }
                crate::compat::convert(&mut copy, self.prefs.sesx_bake_tolerance_db);
            }
            self.finish_sesx_save(&path, &copy, &files, &writes, fp);
            return;
        }
        let files: Vec<String> = paths.iter().map(|(_, p)| p.clone()).collect();
        let file = session_json(s, &tracks, &files, &dir);
        let bytes = serde_json::to_string_pretty(&file).unwrap_or_default();
        let Some(written) = self.commit_session_save(&writes, || audio::write_atomic(&path, bytes.as_bytes())) else {
            return;
        };
        let Some(s) = self.session.as_mut() else { return };
        match written {
            Ok(()) => {
                s.path = Some(path.clone());
                if let Some(n) = path.file_name() {
                    s.name = crate::library::bare_name(&n.to_string_lossy());
                }
                s.mark_saved();
                self.note_saved(&path);
                self.status = format!("Saved session {}", path.display());
                if let Some(n) = self.extra.save_note.take() {
                    self.status.push_str(&n);
                }
                self.add_recent(&path);
            }
            Err(e) => self.message("Could not save session", &e),
        }
    }

    /// Open a `.sesx` session: load its audio files and map the clips onto them.
    fn load_sesx(&mut self, path: &std::path::Path) -> Result<(), String> {
        let bytes = match crate::library::read_session_bytes(path) {
            Ok(b) => b,
            Err(e) => {
                return Err(self.unopened(path, Some(&e), format!("cannot read {}: {e}", path.display())));
            }
        };
        let (mut s, files) = match crate::sesx::import_bytes(path, &bytes) {
            Ok(v) => v,
            Err(e) => return Err(self.unopened(path, None, e)),
        };
        let rate = s.rate;
        let sesx_dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        // the media clips use: a missing file no clip plays gets no placeholder (REVIEW 224)
        let used: std::collections::HashSet<u64> =
            crate::session::clip_file_ids(&s.tracks).collect();
        let mut ids = vec![];
        let mut missing = vec![];
        let mut unreadable: Vec<String> = vec![];
        for (fi, pb) in files.iter().enumerate() {
            let existing = self.file_at(pb);
            let id = match existing {
                // a placeholder still offline from an earlier session: its clips are silent too
                Some(id) => {
                    if self.offline.contains_key(&id) {
                        missing.push(pb.display().to_string());
                    }
                    id
                }
                // decoded in the background: the window never waits for the media (REVIEW 105)
                None => match if crate::library::foreign_share(&sesx_dir, pb) {
                    Err("on a network share this session did not come from: not opened (use Relink Media)".to_string())
                } else if pb.is_file() {
                    Ok(())
                } else {
                    Err("not found".to_string())
                } {
                    Ok(()) => self.load_session_media(pb, rate),
                    Err(_) if !used.contains(&(fi as u64)) => 0,
                    Err(e) => {
                        // keep its clips: an offline placeholder remembers where it belongs;
                        // a file that is there but can't be read says why
                        if !crate::library::foreign_share(&sesx_dir, pb) && pb.is_file() {
                            unreadable.push(format!("{}: {e}", pb.display()));
                        }
                        missing.push(pb.display().to_string());
                        self.add_offline(pb.clone(), rate)
                    }
                },
            };
            ids.push(id);
        }
        for t in s.tracks.iter_mut() {
            for c in t.clips.iter_mut() {
                c.file_id = ids.get(c.file_id as usize).copied().unwrap_or(0);
            }
            t.clips.retain(|c| c.file_id != 0);
        }
        s.path = s.path.clone().or_else(|| Some(path.to_path_buf()));
        // a name saved earlier with its extension stacked on ("xyz.sesx") loses it
        s.name = crate::library::bare_name(&s.name);
        self.finish_open_session(s, path, missing.len(), &unreadable);
        Ok(())
    }

    /// The rest of opening session `s` from `path` (its path and name already set): shown whole,
    /// saved as it is, made the session being edited (the one before stays open, put aside with
    /// its media; the Files panel lists it and a double-click brings it back), added to Open
    /// Recent and played from; `missing` media files are said and Relink Media opened.
    fn finish_open_session(&mut self, mut s: Session, path: &std::path::Path, missing: usize, unreadable: &[String]) {
        s.view = (0.0, (s.length() * 1.1).max(30.0));
        crate::plugins::settle(crate::session::slots_mut(&mut s.tracks, &mut s.master));
        s.mark_saved();
        self.park_session();
        self.set_session(s, "Open Session");
        self.mode = Mode::Multitrack;
        self.add_recent(path);
        self.refresh_mix(true);
        self.media_offline_notice(missing, unreadable);
    }

    /// Look for the plug-ins on this PC. The settings nobody knew in the open sessions and their undo steps
    /// get their values from those found now, which is no change to a session (ISSUES #1042).
    pub fn scan_plugins(&mut self, rescan: bool) {
        self.hosted = Some(crate::plugins::scan_hosted(rescan));
        let parked = self.extra.parked.iter_mut().map(|p| (&mut p.session, &mut p.hist));
        for (s, hist) in self.session.as_mut().map(|s| (s, &mut self.session_hist)).into_iter().chain(parked) {
            let saved = !s.unsaved();
            let steps = hist.iter_mut().flat_map(|(_, h)| crate::session::slots_mut(&mut h.tracks, &mut h.master));
            if crate::plugins::settle(crate::session::slots_mut(&mut s.tracks, &mut s.master).chain(steps)) && saved {
                s.mark_saved();
            }
        }
    }

    /// After opening a session with missing media: say so and open Relink Media.
    fn media_offline_notice(&mut self, n: usize, unreadable: &[String]) {
        if n == 0 {
            return;
        }
        self.status = format!("{n} media file(s) offline");
        if self.screenshot.is_none() {
            let gone = n - unreadable.len().min(n);
            let mut msg = String::new();
            if gone > 0 {
                msg.push_str(&format!(
                    "{gone} file(s) could not be found where the session expects them. "
                ));
            }
            if !unreadable.is_empty() {
                msg.push_str(&format!(
                    "{} file(s) are there but could not be read:\n{}\n",
                    unreadable.len(),
                    unreadable.join("\n")
                ));
            }
            msg.push_str("Their clips are kept (silent, marked Offline) until you relink them.");
            self.open_relink(&msg);
        }
    }

    /// The files the open session's clips use (its media), each once.
    pub fn session_media(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self
            .session
            .as_ref()
            .map(|s| crate::session::clip_file_ids(&s.tracks).collect())
            .unwrap_or_default();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// Why a mix can't be rendered yet: some of the session's media are still loading (their
    /// clips would render as silence; REVIEW item 291). None when every one has arrived.
    pub fn media_loading(&self) -> Option<String> {
        let media = self.session_media();
        let n = media.iter().filter(|id| self.extra.session_media.contains(id) || self.imports.is_pending(**id)).count();
        (n > 0).then(|| format!("{n} of this session's media file(s) are still loading. Try again when they have arrived."))
    }

    /// The session is being replaced or closed: the files on their way into it and the Sample
    /// Rate Mismatch question on screen go with it, so none lands in the next session. Called only
    /// once the replacement is really made (a session that fails to open leaves the open one's
    /// work as it was).
    pub fn forget_session_work(&mut self) {
        self.pending_placements.clear();
        // what was selected or open in the old session never acts on the new one: its keyframe
        // places and track places mean other things there (REVIEW items 261, 141)
        self.forget_picked_keys();
        self.forget_track_windows();
        // Relink Media belongs to the session it was opened for
        self.relink = None;
        self.extra.relinks.clear();
        if matches!(self.dialog, Some(Dialog::RateMismatch { .. })) {
            self.dialog = None;
        }
    }

    /// A session that could not be opened: rule R2 from the load's own error (`read`, None
    /// when it read the file and it was no session). Returns `why`.
    fn unopened(&mut self, path: &std::path::Path, read: Option<&std::io::Error>, why: String) -> String {
        self.forget_recent(path, crate::library::unopened_from(read));
        why
    }

    /// Rule R2 (docs/PATHS-AND-RECENT.md): after `path` failed to open, its Open Recent entry
    /// goes by itself only when the load read it and it was no session.
    pub fn forget_recent(&mut self, path: &std::path::Path, why: crate::library::Unopened) {
        if !why.leaves_recent() {
            return;
        }
        self.remove_recent(path);
    }

    pub fn load_session(&mut self, path: &std::path::Path) {
        if let Err(e) = self.try_load_session(path) {
            self.say_session_unopened(path, e);
        }
    }

    /// Say that the session at `path` could not be opened (`why`). Still in Open Recent (rule
    /// R2 kept it): its message offers Remove from List.
    pub fn say_session_unopened(&mut self, path: &std::path::Path, why: String) {
        if self.recent.iter().any(|r| crate::library::same_path(r, path)) {
            self.show_dialog(Dialog::RecentUnopened { path: path.to_path_buf(), why });
        } else {
            self.message("Could not open session", &why);
        }
    }

    /// Take `path` out of Open Recent (Remove from List).
    pub fn remove_recent(&mut self, path: &std::path::Path) {
        let before = self.recent.len();
        self.recent.retain(|r| !crate::library::same_path(r, path));
        if self.recent.len() != before {
            self.recent_changed();
            if self.screenshot.is_none() {
                self.save_recent();
            }
        }
    }

    /// Open the session at `path`, or say why not (Open Recent's rule R2 already applied).
    pub fn try_load_session(&mut self, path: &std::path::Path) -> Result<(), String> {
        if path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("sesx") || e.eq_ignore_ascii_case("xml"))
            .unwrap_or(false)
        {
            return self.load_sesx(path);
        }
        let txt = match crate::library::read_session_bytes(path)
            .and_then(|b| String::from_utf8(b).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e)))
        {
            Ok(t) => t,
            Err(e) => return Err(self.unopened(path, Some(&e), e.to_string())),
        };
        let v: serde_json::Value = match serde_json::from_str(&txt) {
            Ok(v) => v,
            Err(e) => return Err(self.unopened(path, None, e.to_string())),
        };
        // every part that is there must read (REVIEW item 92): a session from a newer
        // AudioCraft (an effect this build doesn't know) is refused, never opened empty and
        // marked saved for Ctrl+S to write over. Open Recent keeps the entry (it is a session).
        let unknown = match check_session_parts(&v) {
            Ok(u) => u,
            Err(why) => {
                let keep = std::io::Error::other(why.clone());
                return Err(self.unopened(path, Some(&keep), why));
            }
        };
        // a rate AudioCraft supports (REVIEW item 104): 0 or 4e9 sized every buffer wrong
        let rate = v["rate"].as_u64().filter(|r| (1000..=768_000).contains(r)).unwrap_or(48000) as u32;
        let mut s = Session::new(
            &crate::library::bare_name(v["name"].as_str().unwrap_or("Session")),
            rate,
            0,
        );
        s.master_db = v["master_db"].as_f64().unwrap_or(0.0) as f32;
        s.markers = serde_json::from_value(v["markers"].clone()).unwrap_or_default();
        if let Ok(m) = serde_json::from_value(v["master"].clone()) {
            s.master = m;
        }
        if let Ok(m) = serde_json::from_value(v["metronome"].clone()) {
            s.metronome = m;
        }
        if let Ok(g) = serde_json::from_value(v["groups"].clone()) {
            s.groups = g;
        }
        if let Ok(g) = serde_json::from_value(v["track_groups"].clone()) {
            s.track_groups = g;
        }
        if let Some(m) = v["mix"].as_u64() {
            s.mix = m.min(2) as u8;
        }
        if let Some(b) = v["bits"].as_u64() {
            s.bits = b as u16;
        }
        let paths: Vec<String> = serde_json::from_value(v["files"].clone()).unwrap_or_default();
        let rels: Vec<Option<String>> =
            serde_json::from_value(v["relative_files"].clone()).unwrap_or_default();
        let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        // the media clips use: a missing file no clip plays gets no placeholder (REVIEW 224)
        let used: std::collections::HashSet<u64> = v["tracks"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|t| t["clips"].as_array().into_iter().flatten())
            .filter_map(|c| c["file_id"].as_u64())
            .collect();
        let mut ids = vec![];
        let mut missing = 0usize;
        let mut unreadable: Vec<String> = vec![];
        for (i, p) in paths.iter().enumerate() {
            // relative to the session first (the library may have moved), then the absolute
            // path it was saved with, then the same name beside the session
            let rel = rels.get(i).cloned().flatten();
            let abs = (!p.is_empty()).then(|| PathBuf::from(p));
            let (pb, found) = crate::library::resolve(&dir, rel.as_deref(), abs.as_deref());
            let existing = self.file_at(&pb);
            let id = match existing {
                // a placeholder still offline from an earlier session: its clips are silent too
                Some(id) => {
                    if self.offline.contains_key(&id) {
                        missing += 1;
                    }
                    id
                }
                // decoded in the background: the window never waits for the media (REVIEW 105)
                None => match if crate::library::foreign_share(&dir, &pb) {
                    Err("on a network share this session did not come from: not opened (use Relink Media)".to_string())
                } else if found {
                    Ok(())
                } else {
                    Err("not found".to_string())
                } {
                    Ok(()) => self.load_session_media(&pb, rate),
                    Err(_) if !used.contains(&(i as u64)) => 0,
                    Err(e) => {
                        // a file that is there but can't be read says why
                        if found {
                            unreadable.push(format!("{}: {e}", pb.display()));
                        }
                        missing += 1;
                        self.add_offline(pb.clone(), rate)
                    }
                },
            };
            ids.push(id);
        }
        let mut tracks: Vec<Track> =
            serde_json::from_value(v["tracks"].clone()).unwrap_or_default();
        // lanes 1.6.0 saved for "<Name> Extra" play its Classic (1.7.0's name)
        crate::fxextra::rename_old_lanes(&mut tracks);
        for t in tracks.iter_mut() {
            for c in t.clips.iter_mut() {
                c.file_id = ids.get(c.file_id as usize).copied().unwrap_or(0);
            }
            t.clips.retain(|c| c.file_id != 0);
        }
        s.tracks = tracks;
        // rate, bits, heights, clip times, ids and every effect setting at safe values
        let thinned = s.sanitize_loaded();
        // busses that route into each other in a loop: one goes to the Master, as it plays
        s.break_bus_loops();
        // a damaged file's groups repaired (unknown or repeated ids, members apart, empty groups)
        s.normalize_track_groups();
        s.path = Some(path.to_path_buf());
        self.finish_open_session(s, path, missing, &unreadable);
        if thinned > 0 {
            self.status = format!(
                "{thinned} automation envelope(s) had more than {} keyframes: thinned to that many, keeping their shape (saving keeps the thinned version)",
                crate::session::MAX_KEYFRAMES
            );
        }
        // settings this build doesn't know are said, never dropped without a word (REVIEW 222)
        if !unknown.is_empty() {
            let more = if unknown.len() > 4 { format!(" and {} more", unknown.len() - 4) } else { String::new() };
            let list = unknown.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
            self.message(
                "Open Session",
                &format!(
                    "This session has settings this version of AudioCraft doesn't know ({list}{more}), probably from a newer version. They are not kept: saving the session here leaves them out. Use Save As to keep the original file as it is."
                ),
            );
        }
        Ok(())
    }

    pub fn mixdown(&mut self, selection_only: bool, to_file: bool) {
        let Some(s) = &self.session else { return };
        let (a, b) = s.mix_range(selection_only);
        if b <= a {
            self.message("Nothing to mix", "The session has no clips.");
            return;
        }
        let (name, rate) = (format!("{}_Mixdown.wav", s.name), s.rate);
        // rendered on a worker with a progress window, so a long session never freezes the window
        let target = if to_file {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("WAV audio", &["wav"])
                .set_file_name(&name)
                .ask_save()
            else {
                return;
            };
            crate::export::JobTarget::File { path, rate, channels: 2, bits: 24, float: false, meta: Default::default(), kbps: 256 }
        } else {
            crate::export::JobTarget::Editor { name }
        };
        if let Some(src) = self.mix_job_source(a, b) {
            self.start_render_job(src, target);
        }
    }

    pub fn insert_into_multitrack(&mut self, file_id: u64) {
        // never into a session the Save Changes answer is about
        if self.question_up() {
            self.refuse_while_question();
            return;
        }
        let Some(f) = self.file(file_id) else { return };
        let len = f.data.duration();
        let name = crate::library::stem_or(std::path::Path::new(&f.name), "");
        if self.offline.contains_key(&file_id) && !self.being_read(file_id) {
            self.status = format!("{name}{OFFLINE_NOT_INSERTED}");
            return;
        }
        let own_session = self.session.is_none();
        if own_session {
            self.new_session_for(file_id, "Untitled Session 1");
        }
        // A file that is still decoding has no duration yet. Queue the drop and let the import
        // worker's completion place it, instead of adding a zero-length clip that never plays.
        if self.being_read(file_id) {
            let track = self.session.as_ref().map(|s| s.on_screen_from(s.selected_track)).unwrap_or(0);
            self.place_files(&[file_id], track, 0.0, own_session);
            self.stop();
            self.mode = Mode::Multitrack;
            self.status = format!("Queued {name} for insertion when decoding finishes");
            return;
        }
        let Some(s) = self.session.as_ref() else { return };
        let at = s.cursor;
        // the first track on screen with room there, from the current one round
        let n = s.tracks.len();
        let free = (0..n).map(|i| (s.selected_track + i) % n).find(|&i| {
            s.on_screen(i) && !s.tracks[i].clips.iter().any(|c| c.start < at + len && c.end() > at)
        });
        self.add_clip_at(file_id, free.unwrap_or(NEW_TRACK), at);
        if let Some(s) = self.session.as_mut()
            && s.view.1 < at + len
        {
            s.view.1 = at + len + 5.0;
        }
        self.stop();
        self.mode = Mode::Multitrack;
    }

    /// Put the current file into the multitrack session (a new one when asked, or when there is
    /// none) on the selected track at the session's playhead, and switch to Multitrack.
    pub fn insert_current_into_multitrack(&mut self, new_session: bool) {
        let Some(fid) = self.current else { return };
        // Insert into > Existing Multitrack Session too: never while an answer is pending
        if !new_session && self.question_up() {
            self.message("Not inserted", "Answer the Save Changes question first, then insert again.");
            return;
        }
        // a new session never replaces the one being edited (it stays open, put aside), so
        // nothing needs saving first; only an answer already pending comes first
        if new_session && (self.close_queue.is_some() || self.close_after.is_some() || self.closing) {
            self.message("Not inserted", "Answer the Save Changes question first, then insert again.");
            return;
        }
        self.insert_into_session_now(fid, new_session);
    }

    /// `insert_current_into_multitrack` once any question is answered.
    pub fn insert_into_session_now(&mut self, fid: u64, new_session: bool) {
        // the file may have been closed while the question was up: then nothing happens (the
        // open session stays as it is, never replaced by an empty one)
        if self.file(fid).is_none() {
            self.status = "Not inserted: the file was closed meanwhile".into();
            return;
        }
        self.current = Some(fid);
        let own_session = new_session || self.session.is_none();
        if own_session {
            // the session being edited stays open, put aside
            let name = self.untitled_session_name();
            self.park_session();
            self.new_session_for(fid, &name);
        }
        let (track, at) = self
            .session
            .as_ref()
            .map(|s| (s.on_screen_from(s.selected_track), s.cursor))
            .unwrap_or((0, 0.0));
        if self.offline.contains_key(&fid) || self.being_read(fid) {
            self.place_files(&[fid], track, at, own_session);
        } else {
            self.add_clip_at(fid, track, at);
        }
        self.switch_mode(Mode::Multitrack);
    }

    /// A session of six tracks for file `id`, at its sample rate and bit depth, before any clip is
    /// placed. (Of one still being read they are not known yet: `Waiting::own_session`.)
    fn new_session_for(&mut self, id: u64, name: &str) {
        let (rate, bits) = self.file(id).map_or((48000, 32), |f| f.format());
        let mut s = Session::new(name, rate, 6);
        s.bits = bits;
        self.set_session(s, "New Session");
    }

    /// Make a mono file from each channel of the current file.
    pub fn extract_channels(&mut self) {
        let Some(f) = self.cur() else { return };
        if f.data.channels() < 2 {
            return;
        }
        let stem = crate::library::stem_or(std::path::Path::new(&f.name), "Audio");
        let names = ["L", "R", "C", "LFE", "Ls", "Rs"];
        let parts: Vec<(String, AudioData)> = (0..f.data.channels())
            .map(|c| {
                let mut d = AudioData::new(f.data.rate, 1, 0);
                d.ch[0] = f.data.ch[c].clone();
                (
                    format!("{stem} {}.wav", names.get(c).copied().unwrap_or("Ch")),
                    d,
                )
            })
            .collect();
        let (bits, float) = (f.bits, f.float);
        for (n, d) in parts {
            self.add_file(n, None, d, bits, float, "Extract Channel");
        }
        self.status = "Channels extracted to mono files".into();
    }

    /// Open the audio files `paths` (or take the ones open already) and put them into the session
    /// at `at`: on `track` and the next ones on screen, then on new ones. `own_session`: it was made
    /// for them.
    pub fn insert_paths(&mut self, paths: &[PathBuf], track: usize, at: f64, own_session: bool) {
        if paths.is_empty() {
            return;
        }
        let ids: Vec<u64> = paths.iter().filter_map(|p| self.file_to_place(p, true)).collect();
        // opening must not leave Multitrack
        self.mode = Mode::Multitrack;
        self.place_files(&ids, track, at, own_session);
    }

    /// The file `p` as it goes into the session: the one open already, or opened now (`activate`:
    /// as File > Open does). One held as an Offline placeholder is read again: it may be back
    /// (ISSUES #960).
    fn file_to_place(&mut self, p: &std::path::Path, activate: bool) -> Option<u64> {
        let known = self.file_at(p);
        let before = self.files.len();
        if known.is_none_or(|id| self.offline.contains_key(&id) && !self.being_read(id)) {
            self.open_path_impl(p, activate);
        }
        known.or_else(|| self.files.get(before..)?.last().map(|f| f.id))
    }

    /// File `id`'s audio is on its way: imported, or the sound of the video being opened.
    fn being_read(&self, id: u64) -> bool {
        self.imports.is_pending(id)
            || self.video.is_loading()
                && self.offline.contains_key(&id)
                && self.file(id).and_then(|f| f.path.as_deref()).zip(self.video.path()).is_some_and(|(a, b)| crate::library::same_path(a, b))
    }

    // Files into the session (`place_files`, `place_next`). The rules:
    // 1. A file has its track from the start: the one asked for, the next ones on screen, then new
    //    ones after the last, in the files' order. AudioCraft never removes a track by itself.
    // 2. It goes in once it is read, its track is in the session and its sample rate and bit depth
    //    are the session's; for others the person is asked first, one question at a time.
    // 3. While its place is gone (its track removed, or the insert undone) it waits, with nothing asked,
    //    for as long as an undo step can bring that back.
    // 4. One that cannot be read, is offline or closed, or whose question is closed without an
    //    answer, is not inserted: its track stays and the status says so.
    // 5. The insert is one undo step, the files that come in later too: they have their place in it from the
    //    start (`Track::coming`), and take it in every step that has it. Coming in is no edit of the person's:
    //    it makes no step, cuts off no Redo, splits no drag and selects nothing (ISSUES #1052 to #1054).

    /// Put a file into the session at (track, time), now or as soon as it can be.
    pub fn place_file(&mut self, file: u64, track: usize, at: f64) {
        self.place_files(&[file], track, at, false);
    }

    /// `place_file` for several, from `track` on.
    pub fn place_files(&mut self, files: &[u64], mut track: usize, at: f64, own_session: bool) {
        let waiting = self.pending_placements.len();
        for &file in files {
            let Some(name) = self.file(file).map(|f| f.name.clone()) else { continue };
            if self.offline.contains_key(&file) && !self.being_read(file) {
                self.status = format!("{name}{OFFLINE_NOT_INSERTED}");
                continue;
            }
            let Some(s) = self.session.as_mut() else { return };
            let new_track = track >= s.tracks.len();
            if new_track {
                track = s.add_track(true);
            }
            let clip = s.id();
            s.tracks[track].coming.push(clip);
            self.pending_placements.push(Waiting { file, name, clip, new_track, at, own_session });
            track = s.on_screen_from(track + 1);
        }
        let placed = self.pending_placements.len() > waiting;
        let mut landed = 0;
        while let Some(clip) = self.place_next() {
            self.select_placed(clip);
            landed += 1;
        }
        if placed {
            self.session_push(if files.len() == 1 && landed == 1 { "Insert Clip" } else { "Insert Files" });
        }
    }

    /// Put the first waiting file that can be into the session, leave out those before it that never can
    /// be, and ask about one that must be asked about. The id of the clip it became.
    fn place_next(&mut self) -> Option<u64> {
        // never into the session the Save Changes question is about (ISSUES #962)
        if self.question_up() {
            return None;
        }
        // what the question on screen is about has gone, and the question with it
        if self.asked_about().is_some_and(|w| self.place_of(w).is_none()) {
            self.dialog = None;
        }
        let mut k = 0;
        while let Some(w) = self.pending_placements.get(k) {
            let has = |tracks: &[crate::session::Track]| tracks.iter().any(|t| t.coming.contains(&w.clip));
            if !self.session.as_ref().is_some_and(|s| has(&s.tracks)) {
                if self.session_hist.iter().any(|(_, h)| has(&h.tracks)) {
                    k += 1;
                } else {
                    self.pending_placements.remove(k);
                }
            } else if self.being_read(w.file) || self.asked_about() == Some(w) {
                k += 1;
            } else if !self.can_go_in(w) {
                self.leave_out(k);
            } else if let (Some(format), Some(s)) = (self.file(w.file).map(|f| f.format()), self.session.as_mut()) {
                // a session made for this file that still has nothing in it takes its sample rate
                // and bit depth (ISSUES #972)
                if w.own_session && s.is_empty() {
                    (s.rate, s.bits) = format;
                }
                if format == (s.rate, s.bits) {
                    return self.land(k, |_| ());
                }
                if !self.screen_busy() && self.extra.dialog_queue.is_empty() {
                    self.dialog = Some(Dialog::RateMismatch { waiting: w.clone(), choice: 0 });
                }
                k += 1;
            } else {
                return None;
            }
        }
        None
    }

    /// Is waiting file `w` read, and its place in the session?
    fn can_go_in(&self, w: &Waiting) -> bool {
        self.file(w.file).is_some()
            && !self.offline.contains_key(&w.file)
            && !self.being_read(w.file)
            && self.session.as_ref().is_some_and(|s| s.tracks.iter().any(|t| t.coming.contains(&w.clip)))
    }

    /// The waiting file the question on screen is about.
    fn asked_about(&self) -> Option<&Waiting> {
        match &self.dialog {
            Some(Dialog::RateMismatch { waiting, .. }) => Some(waiting),
            _ => None,
        }
    }

    /// The place of waiting file `w` in the waiting list, while it can go in.
    pub fn place_of(&self, w: &Waiting) -> Option<usize> {
        self.pending_placements.iter().position(|x| x == w && self.can_go_in(x))
    }

    /// Waiting file `k` is not inserted.
    fn leave_out(&mut self, k: usize) {
        let w = self.pending_placements.remove(k);
        self.take_place(w.clip, |_| ());
        let offline = if self.offline.contains_key(&w.file) { " is offline:" } else { " was" };
        self.status = format!("{}{offline} not inserted, its track stays", w.name);
    }

    /// Dialog `d` was closed without an answer: a file it asked about is left out, here and now, so
    /// it never waits as if its question were still up (ISSUES #993).
    pub fn closed_unanswered(&mut self, d: &Dialog) {
        if let Dialog::RateMismatch { waiting, .. } = d
            && let Some(k) = self.place_of(waiting)
        {
            self.leave_out(k);
        }
    }

    /// Waiting file `k` goes into the session, in its place, as a clip with what `change` does to it; its id.
    pub fn land(&mut self, k: usize, change: impl FnOnce(&mut crate::session::Clip)) -> Option<u64> {
        let w = self.pending_placements.remove(k);
        let mono = self.file(w.file)?.data.channels() < 2;
        let mut clip = self.clip_of(w.file, w.clip, w.at)?;
        change(&mut clip);
        self.take_place(w.clip, |t| {
            // how many channels the file has was not known when its track was made
            if w.new_track && mono && t.clips.is_empty() {
                t.stereo = false;
            }
            t.clips.push(clip.clone());
        });
        self.session.as_mut()?.touch();
        Some(w.clip)
    }

    /// Where clip `id` was to come, in the session and in every undo step that has its place: nothing waits
    /// there any more, and `put` does the rest.
    fn take_place(&mut self, id: u64, put: impl Fn(&mut crate::session::Track)) {
        let live = self.session.iter_mut().flat_map(|s| &mut s.tracks);
        for t in live.chain(self.session_hist.iter_mut().flat_map(|(_, h)| &mut h.tracks)) {
            if let Some(i) = t.coming.iter().position(|c| *c == id) {
                t.coming.remove(i);
                put(t);
            }
        }
    }

    /// Select clip `id`, which the person just put into the session, unless its track is off screen: Delete
    /// would take away a clip nobody sees (ISSUES #1052).
    pub fn select_placed(&mut self, id: u64) {
        if let Some(s) = self.session.as_mut()
            && let Some((track, _)) = s.find_clip(id)
            && s.on_screen(track)
        {
            (s.selected_clip, s.selected_track) = (Some(id), track);
        }
    }

    /// Put a clip of file `file_id` on `track` (`NEW_TRACK`: a new one) at `at`, as an undo step.
    pub fn add_clip_at(&mut self, file_id: u64, track: usize, at: f64) {
        let Some(stereo) = self.file(file_id).map(|f| f.data.channels() >= 2) else { return };
        let Some(s) = self.session.as_mut() else { return };
        let track = if track < s.tracks.len() { track } else { s.add_track(stereo) };
        let id = s.id();
        if let Some(clip) = self.clip_of(file_id, id, at)
            && let Some(s) = self.session.as_mut()
        {
            s.tracks[track].clips.push(clip);
            (s.selected_clip, s.selected_track) = (Some(id), track);
            self.session_push("Insert Clip");
        }
    }

    /// A clip of all of file `file_id`, with the id `id`, at `at`.
    fn clip_of(&self, file_id: u64, id: u64, at: f64) -> Option<crate::session::Clip> {
        let f = self.file(file_id)?;
        let name = crate::library::stem_or(std::path::Path::new(&f.name), "");
        Some(crate::session::Clip::new(id, file_id, name, at.max(0.0), f.data.duration()))
    }

    // ------------------------------------------------------------ time display

    pub fn rate(&self) -> u32 {
        match self.mode {
            Mode::Waveform => self.cur().map(|f| f.data.rate).unwrap_or(48000),
            Mode::Multitrack => self.session.as_ref().map(|s| s.rate).unwrap_or(48000),
        }
    }
    /// Choose the time format (index into `TimeFormat::ALL`) and keep it for next time.
    pub fn set_time_format(&mut self, i: usize) {
        self.time_format = TimeFormat::from_index(i as u8);
        self.prefs.time_format = i.min(TimeFormat::ALL.len() - 1) as u8;
        self.save_prefs();
    }

    pub fn fmt(&self, t: f64) -> String {
        self.time_format.format(t, self.rate())
    }

    pub fn view_width(&self) -> f64 {
        match self.mode {
            Mode::Waveform => self.cur().map(|f| f.view.1 - f.view.0).unwrap_or(1.0),
            Mode::Multitrack => self
                .session
                .as_ref()
                .map(|s| s.view.1 - s.view.0)
                .unwrap_or(1.0),
        }
    }

    fn points(&self) -> Vec<f64> {
        let mut v = vec![0.0];
        match self.mode {
            Mode::Waveform => {
                if let Some(f) = self.cur() {
                    v.push(f.data.duration());
                    v.extend(f.markers.iter().map(|m| m.time));
                    if let Some((a, b)) = f.selection {
                        v.push(a);
                        v.push(b);
                    }
                }
            }
            Mode::Multitrack => {
                if let Some(s) = &self.session {
                    v.push(s.length());
                    v.extend(s.markers.iter().map(|m| m.time));
                    for t in &s.tracks {
                        for c in &t.clips {
                            v.push(c.start);
                            v.push(c.end());
                        }
                    }
                }
            }
        }
        v.sort_by(|a, b| a.total_cmp(b));
        v
    }
    pub fn prev_point(&self) -> f64 {
        let c = self.cursor();
        self.points()
            .into_iter()
            .filter(|p| *p < c - 1e-4)
            .fold(0.0, f64::max)
    }
    pub fn next_point(&self) -> f64 {
        let c = self.cursor();
        self.points()
            .into_iter()
            .find(|p| *p > c + 1e-4)
            .unwrap_or(c)
    }

    /// A session command with no session open: said so, and nothing made (a command run from
    /// the palette, a shortcut or an assistant made an "Untitled Session 1" even when it then
    /// failed; REVIEW item 156).
    pub fn need_session(&self) -> Result<(), String> {
        if self.session.is_none() {
            return Err("Open a multitrack session first.".into());
        }
        Ok(())
    }

    /// The current track's group (a group header's click makes its first member current).
    pub fn current_track_group(&self) -> Result<u64, String> {
        let s = self.session.as_ref().ok_or("Open a multitrack session first.")?;
        s.tracks
            .get(s.selected_track)
            .and_then(|t| t.group)
            .ok_or_else(|| "The current track is in no group.".to_string())
    }

    /// A track was removed, or the session closed: windows and picks that named rack places by
    /// track index let go (the indices moved or mean nothing now; REVIEW items 141, 153).
    pub fn forget_track_windows(&mut self) {
        if self.rack_window.is_some_and(|(t, _)| !matches!(t, crate::rack::RackTarget::File(_))) {
            self.rack_window = None;
        }
        self.extra.rack_window_track = None;
        self.extra.rack_picked = (None, Vec::new());
        self.rack_drag = None;
    }

    /// Tracks moved or put in between: the rack's multi-pick and selected slot, kept by track
    /// place, would act on another track's effects (ISSUES #547), so they are let go.
    pub fn forget_track_picks(&mut self) {
        if matches!(self.extra.rack_picked.0, Some(crate::rack::RackTarget::Track(_))) {
            self.extra.rack_picked = (None, Vec::new());
            self.rack_selected = None;
        }
    }

    pub fn ensure_session(&mut self) {
        if self.session.is_none() {
            let s = Session::new("Untitled Session 1", 48000, 0);
            self.set_session(s, "New Session");
        }
    }

    pub fn undo_label(&self) -> Option<String> {
        if self.mode == Mode::Multitrack && self.session.is_some() {
            if self.session_hist_pos > 0 {
                return self
                    .session_hist
                    .get(self.session_hist_pos)
                    .map(|h| h.0.clone());
            }
            return None;
        }
        let f = self.cur()?;
        if f.hist_pos > 0 {
            Some(f.history[f.hist_pos].0.clone())
        } else {
            None
        }
    }

    /// Switch to a workspace (its saved layout).
    pub fn set_workspace(&mut self, name: &str) {
        self.ws.switch(name);
    }

    /// Show a panel in the current workspace (bring it forward, or add it).
    pub fn show_panel(&mut self, p: crate::workspace::PanelId) {
        self.ws.layout.show(p);
    }

    /// The "New Multitrack Session" request. All the fields are editable in the dialog.
    pub fn new_session_dialog(&self) -> Dialog {
        let mut d =
            crate::dialogs::new_session_dialog(self.cur().map(|f| f.data.rate).unwrap_or(48000));
        if let Dialog::NewSession { folder, .. } = &mut d
            && let Some(dir) = self.default_save_dir() {
                *folder = dir.to_string_lossy().to_string();
            }
        d
    }
}

// ------------------------------------------------------------ recent files

fn recent_path() -> Option<PathBuf> {
    Some(crate::prefs::config_dir()?.join("recent.json"))
}

/// The files a start opens: those it was given, then those the system handed over before the
/// window existed (a start from Finder on macOS: they count as files given, so the last session
/// isn't opened first; ISSUES #875, #877), each once (AppKit may also hand over a path given on
/// the command line, absolute where the given one may be relative; ISSUES #878, #881). Whether
/// there are none.
pub(crate) fn start_files(given: Vec<PathBuf>) -> (Vec<PathBuf>, bool) {
    // compared as the file system names them, without reading the disk (rule P1)
    let full = |p: &std::path::Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut files: Vec<PathBuf> = Vec::new();
    for f in given.into_iter().chain(crate::instance::take_system_opened()) {
        if !files.iter().any(|g| crate::library::same_path(&full(g), &full(&f))) {
            files.push(f);
        }
    }
    let none = files.is_empty();
    (files, none)
}

/// A session's extension (.sesx, .acsession, .xml, .audiocraft): what the saved list keeps on
/// loading, without reading any file (a drive unplugged or a slow network share never drops
/// an entry or slows the start).
pub fn has_session_ext(p: &std::path::Path) -> bool {
    matches!(crate::library::ext_lower(p).as_str(), "sesx" | "acsession" | "xml" | "audiocraft")
}

/// recent.json could not be read this run (a moment of locking): it is never written over
/// with a shorter list (REVIEW item 233).
pub static RECENT_UNREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn load_recent() -> Vec<PathBuf> {
    recent_path()
        .and_then(|p| crate::prefs::read_settings_file(&p, &RECENT_UNREAD))
        .map(|t| recent_from_text(&t))
        .unwrap_or_default()
}

/// Open Recent from recent.json's text: every string entry that names a session, once each;
/// an entry of another kind is passed over, never the whole list (REVIEW item 233).
pub fn recent_from_text(t: &str) -> Vec<PathBuf> {
    let Ok(serde_json::Value::Array(v)) = serde_json::from_str::<serde_json::Value>(t) else {
        return vec![];
    };
    // one entry per session (a list from an older version may hold two spellings)
    let mut out: Vec<PathBuf> = vec![];
    for p in v.iter().filter_map(|x| x.as_str()).map(PathBuf::from).filter(|p| has_session_ext(p)) {
        if !out.iter().any(|q| crate::library::same_path(q, &p)) {
            out.push(p);
        }
    }
    out
}

impl App {
    pub fn add_recent(&mut self, p: &std::path::Path) {
        // by its name: a session just saved or opened (no read on the main thread)
        if self.screenshot.is_some() || !has_session_ext(p) {
            return;
        }
        // the same session however its path is written ("F:\Music\Song.sesx", "f:/music/song.sesx")
        let before = self.recent.clone();
        self.recent.retain(|r| !crate::library::same_path(r, p));
        self.recent.insert(0, p.to_path_buf());
        self.recent.truncate(12);
        // a change only when the list's entries or their order changed (saving the session
        // already at the top changes nothing, and never voids a Clear Missing in progress)
        if self.recent != before {
            self.recent_changed();
        }
        self.save_recent();
    }
    /// Open Recent changed (an entry added or moved to the top, taken out, the list cleared):
    /// its change count goes up. A Clear Missing check still running then reports that the
    /// list changed meanwhile, and no answer about the old list is offered or applied.
    pub fn recent_changed(&mut self) {
        // a check still running finishes and reports "changed meanwhile" (never dropped
        // silently, leaving "Looking for missing sessions..." up)
        self.extra.recent_gen += 1;
    }

    /// Start a Clear Missing worker over `list`; false when one is still running (maybe stuck
    /// on a network share): never a second blocked thread.
    fn start_clear_missing(&mut self, list: Vec<PathBuf>, confirming: bool) -> bool {
        use std::sync::atomic::Ordering;
        if self.extra.clear_missing_busy.swap(true, Ordering::SeqCst) {
            self.status = "Still waiting for an earlier Clear Missing check (a network share may not answer). Try again later.".into();
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = self.engine.ctx.clone();
        let busy = self.extra.clear_missing_busy.clone();
        let started = crate::par::spawn("clear-missing", move || {
            // the busy flag is let go however the worker ends (a panic included)
            struct Done(std::sync::Arc<std::sync::atomic::AtomicBool>);
            impl Drop for Done {
                fn drop(&mut self) {
                    self.0.store(false, std::sync::atomic::Ordering::SeqCst);
                }
            }
            let _done = Done(busy);
            let missing: Vec<PathBuf> =
                list.into_iter().filter(|p| crate::library::confirmed_missing(p)).collect();
            drop(_done);
            let _ = tx.send(missing);
            if let Some(c) = ctx {
                c.request_repaint();
            }
        });
        if let Err(e) = started {
            self.extra.clear_missing_busy.store(false, Ordering::SeqCst);
            self.status = format!("Could not start the check for missing files: {e}");
            return false;
        }
        self.extra.clear_missing = Some((self.extra.recent_gen, rx));
        self.extra.clear_missing_confirming = confirming;
        true
    }

    /// Open Recent > Clear Missing: the entries whose files are confirmed missing (their folder
    /// answers and holds something, the file isn't in it: `library::confirmed_missing`) are
    /// listed for the person to confirm before any is taken out. The check runs on a worker (an
    /// offline share never holds the window), one at a time.
    pub fn clear_missing_recent(&mut self) {
        let list = self.recent.clone();
        if self.start_clear_missing(list, false) {
            self.status = "Looking for missing sessions...".into();
        }
    }

    /// Take Clear Missing's answer when it has come (every frame; nothing to do otherwise): the
    /// first look lists the missing entries in a question; the second look (made when the
    /// person confirmed) takes out those still missing. True once an answer came (or was given
    /// up).
    pub fn poll_clear_missing(&mut self) -> bool {
        let Some((started_at, rx)) = &self.extra.clear_missing else { return false };
        let started_at = *started_at;
        let missing = match rx.try_recv() {
            Ok(v) => Some(v),
            Err(std::sync::mpsc::TryRecvError::Empty) => return false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
        };
        let confirming = std::mem::take(&mut self.extra.clear_missing_confirming);
        self.extra.clear_missing = None;
        let Some(missing) = missing else {
            self.status = "Clear Missing could not finish".into();
            return true;
        };
        if started_at != self.extra.recent_gen {
            self.status = "Open Recent changed meanwhile; nothing was taken out. Try again.".into();
            return true;
        }
        if confirming {
            let before = self.recent.len();
            self.recent.retain(|p| !missing.iter().any(|m| crate::library::same_path(m, p)));
            let n = before - self.recent.len();
            if n > 0 {
                self.recent_changed();
                if self.screenshot.is_none() {
                    self.save_recent();
                }
            }
            self.status = format!("Took {n} missing session(s) out of Open Recent");
        } else if missing.is_empty() {
            self.status = "No missing sessions in Open Recent".into();
        } else {
            self.show_dialog(Dialog::ClearMissing { paths: missing, list_version: started_at });
        }
        true
    }

    /// The person confirmed Clear Missing's list: each is looked at again (on a worker, the
    /// answer may be minutes old: a session restored meanwhile stays), and those still missing
    /// go, if the list did not change since.
    pub fn clear_missing_confirmed(&mut self, paths: &[PathBuf], list_version: u64) {
        if list_version != self.extra.recent_gen {
            self.status = "Open Recent changed since the check; nothing was taken out. Try again.".into();
            return;
        }
        if self.start_clear_missing(paths.to_vec(), true) {
            self.status = "Checking the missing sessions again...".into();
        }
    }

    pub fn save_recent(&self) {
        // never over a list this run could not read (REVIEW item 233)
        if RECENT_UNREAD.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        if let Some(path) = recent_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            // a path that is no valid Unicode can't go into the JSON list as it is: it is left
            // out rather than saved changed (it came back with a replacement character and no
            // longer opened; REVIEW item 11)
            let v: Vec<String> = self
                .recent
                .iter()
                .filter_map(|p| p.to_str().map(str::to_string))
                .collect();
            // atomically: a crash mid-write never empties the list (REVIEW item 8)
            let _ = crate::audio::write_atomic(&path, serde_json::to_string_pretty(&v).unwrap_or_default().as_bytes());
        }
    }
}

/// Below this many minutes of recording left in the free memory the person is told (ISSUES #798).
pub const REC_WARN_MINUTES: f64 = 5.0;
/// Below this many the take is stopped and kept.
pub const REC_STOP_MINUTES: f64 = 0.25;
/// Memory left aside for the rest of the program when telling how long a take can go on.
pub const REC_MEMORY_SPARE: f64 = 256.0 * 1024.0 * 1024.0;

/// The status bar's readout while recording: "12 minutes left (memory)" (ISSUES #798).
pub fn recording_left_text(m: f64) -> String {
    format!("{} left (memory)", minutes_text(m))
}

/// "about 12 minutes", "40 seconds", "2 h 5 min": a stretch of recording time for a message.
pub fn minutes_text(m: f64) -> String {
    let m = m.max(0.0);
    if m < 1.0 {
        format!("{} seconds", (m * 60.0).round() as u64)
    } else if m < 120.0 {
        let n = m.floor() as u64;
        format!("{n} minute{}", if n == 1 { "" } else { "s" })
    } else {
        let t = m.floor() as u64;
        format!("{} h {} min", t / 60, t % 60)
    }
}

/// A free `<dir>/<stem>.wav` (or `<stem> 2.wav`, `<stem> 3.wav`...), creating the folder.
/// Characters Windows forbids in names are replaced.
pub fn unique_take_path(dir: &std::path::Path, stem: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let clean: String = stem
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = if clean.trim().is_empty() {
        "Recording".to_string()
    } else {
        clean
    };
    for i in 1..10000u32 {
        let name = if i == 1 {
            format!("{clean}.wav")
        } else {
            format!("{clean} {i}.wav")
        };
        let p = dir.join(name);
        if !p.exists() {
            return Ok(p);
        }
    }
    Err("too many takes with this name".into())
}

/// One track's pre-render: the audio rendered so far (shared pieces, see
/// [`crate::session::PreRange`]) and the render that extends it.
pub struct PreCache {
    pub key: u64,
    pub mix: crate::session::Mix,
    pub render: crate::session::MixRender,
    pub rate: u32,
    /// Session time of the first kept frame.
    pub start: f64,
    /// Pre-roll frames still to throw away (they only warm the effects up).
    pub skip: usize,
    pub chunks: Vec<Arc<[Vec<f32>; 2]>>,
    /// Frames rendered after the last full piece.
    pub pending: [Vec<f32>; 2],
    /// Where the track's last clip ends.
    pub content_end: f64,
    /// Where the render stops: the last clip's end plus the effects' tail. Until the tail is
    /// measured this is the longest tail allowed; once it falls silent it is the real end.
    pub end: f64,
    pub tail_done: bool,
    quiet: usize,
    pub has_fx: bool,
    /// The stretch this cache is asked to hold (session seconds).
    pub window: (f64, f64),
}

impl PreCache {
    pub fn frames(&self) -> usize {
        self.chunks.iter().map(|c| c[0].len()).sum::<usize>() + self.pending[0].len()
    }

    /// Session time just after the last rendered frame.
    pub fn rendered_to(&self) -> f64 {
        self.start + self.frames() as f64 / self.rate.max(1) as f64
    }

    /// The rendered stretch as playback sees it (the unfinished last piece is copied in as a
    /// shorter final piece; the cache's own pieces stay full-sized).
    pub fn range(&self) -> crate::session::PreRange {
        let mut chunks = self.chunks.clone();
        if !self.pending[0].is_empty() && self.pending[0].len() == self.pending[1].len() {
            chunks.push(Arc::new(self.pending.clone()));
        }
        crate::session::PreRange {
            start: self.start,
            rate: self.rate,
            chunks,
        }
    }

    /// More to render for the current window?
    pub fn wants_more(&self) -> bool {
        if self.tail_done && self.rendered_to() >= self.end - 1e-9 {
            return false;
        }
        self.rendered_to() < self.window.1.min(self.end) - 1e-9
    }

    /// Drop whole pieces that ended before `t` (the playhead moved on).
    pub fn trim_before(&mut self, t: f64) {
        let piece = crate::session::PRE_CHUNK as f64 / self.rate.max(1) as f64;
        while self.chunks.len() > 1 && self.start + piece <= t {
            self.chunks.remove(0);
            self.start += piece;
        }
    }

    /// Render one block. True when new audio became available to playback.
    pub fn step(&mut self) -> bool {
        let before = self.render.reached();
        let finished = self.render.step(&self.mix, 1);
        let [mut l, mut r] = self.render.drain();
        if self.skip > 0 {
            let k = self.skip.min(l.len());
            l.drain(..k);
            r.drain(..k.min(r.len()));
            self.skip -= k;
        }
        // the tail: after the last clip, stop once the effects have been silent for half a
        // second (a reverb that rings on keeps the render going)
        if before >= self.content_end - 1e-9 && !l.is_empty() {
            let peak = l
                .iter()
                .chain(r.iter())
                .fold(0.0f32, |m, v| m.max(v.abs()));
            if peak < 1e-5 || !self.has_fx {
                self.quiet += l.len();
            } else {
                self.quiet = 0;
            }
        }
        self.pending[0].extend_from_slice(&l);
        self.pending[1].extend_from_slice(&r);
        let mut grew = false;
        let piece = crate::session::PRE_CHUNK;
        while self.pending[0].len() >= piece && self.pending[1].len() >= piece {
            let l: Vec<f32> = self.pending[0].drain(..piece).collect();
            let r: Vec<f32> = self.pending[1].drain(..piece).collect();
            self.chunks.push(Arc::new([l, r]));
            grew = true;
        }
        let silent_long = self.quiet as f64 >= 0.5 * self.rate as f64
            || (!self.has_fx && self.rendered_to() >= self.content_end - 1e-9);
        if (silent_long || finished) && !self.tail_done {
            self.tail_done = true;
            self.end = self.rendered_to().max(self.content_end);
            self.render.set_end(self.end);
            grew = true;
        }
        grew
    }
}

/// A track number meaning "a new track after the last".
pub const NEW_TRACK: usize = usize::MAX;

/// A file on its way into the session (`App::place_next`).
#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    pub file: u64,
    /// Its name, to say what became of it (it may be closed by then).
    pub name: String,
    /// The id its clip will have: its place is the track that has it in `Track::coming`.
    pub clip: u64,
    /// That track was made for it.
    pub new_track: bool,
    /// Its time in the session.
    pub at: f64,
    /// The session was made for this file, before its sample rate and bit depth were known.
    pub own_session: bool,
}

/// Said after the name of a file that is not there to be put into the session.
const OFFLINE_NOT_INSERTED: &str = " is offline: not inserted (Relink Media finds it again)";

/// The pre-render gauge's state (like a video editor's render bar).
#[derive(Clone, Debug, PartialEq)]
pub struct PrerenderGauge {
    /// The session's stretch: its first clip's start to its last clip's end (or a tail).
    pub span: (f64, f64),
    /// The stretches every pre-rendered track can already play from rendered audio.
    pub ready: Vec<(f64, f64)>,
    /// The stretch the renders aim to hold now (the whole session, or around the playhead).
    pub window: (f64, f64),
    /// Where a running render has got to (the moving edge), if one is running.
    pub edge: Option<f64>,
    /// 0..=1: how much of the window is rendered.
    pub progress: f32,
    /// A render still has work to do.
    pub busy: bool,
    /// How many tracks have Pre-render on.
    pub tracks: usize,
    /// Memory the rendered audio uses, and the cap from Preferences.
    pub megabytes: f32,
    pub cap_megabytes: f32,
}

/// `span` without the `holes` (which may overlap and come in any order): the stretches left.
pub fn subtract_spans(span: (f64, f64), mut holes: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    holes.retain(|h| h.1 > h.0);
    holes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![];
    let mut at = span.0;
    for (a, b) in holes {
        if b <= at {
            continue;
        }
        if a > at {
            out.push((at, a.min(span.1)));
        }
        at = at.max(b);
        if at >= span.1 {
            break;
        }
    }
    if at < span.1 {
        out.push((at, span.1));
    }
    out.retain(|r: &(f64, f64)| r.1 - r.0 > 1e-6);
    out
}

/// The channels of a multichannel recording a track's input picks: one channel for a mono
/// input ([c, c]), two for a stereo pair.
pub fn input_take(rec: &AudioData, chans: [usize; 2]) -> AudioData {
    let last = rec.channels().saturating_sub(1);
    let (a, b) = (chans[0].min(last), chans[1].min(last));
    let get = |c: usize| rec.ch.get(c).cloned().unwrap_or_default();
    let mut d = AudioData::new(rec.rate, if a == b { 1 } else { 2 }, 0);
    d.ch[0] = get(a);
    if a != b {
        d.ch[1] = get(b);
    }
    d
}

/// The content of an AudioCraft session file (`.acsession`): the session with every file it
/// uses written both absolute and relative to `dir` (with `..` steps, plus the library
/// folder), so a moved library still opens.
pub fn session_json(
    s: &Session,
    tracks: &[Track],
    files: &[String],
    dir: &std::path::Path,
) -> serde_json::Value {
    let abs: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    let rel: Vec<Option<String>> = abs
        .iter()
        // media beside the session as `./name`, as the .sesx writer does (rule P3; a bare name
        // was taken for a stand-in and a copied project played the original's media; 95)
        .map(|p| crate::library::relative(dir, p).map(crate::library::dot_slash))
        .collect();
    let lib = crate::library::relative(dir, &crate::library::library_root(dir, &abs));
    let tracks: Vec<Track> = tracks.iter().map(Track::for_file).collect();
    let mut v = serde_json::json!({
        "format": "AudioCraft Session 1",
        "name": s.name,
        "rate": s.rate,
        "master_db": s.master_db,
        "markers": s.markers,
        "files": files,
        "relative_files": rel,
        "library_folder": lib,
        "tracks": tracks,
        "master": s.master,
        "metronome": s.metronome,
        "groups": s.groups,
        "mix": s.mix,
        "bits": s.bits,
    });
    // only a session with track groups says so: one without is written as before
    if !s.track_groups.is_empty()
        && let Some(o) = v.as_object_mut()
    {
        o.insert("track_groups".into(), serde_json::json!(s.track_groups));
    }
    v
}

impl App {
    /// Preferences > Auto Save: every N minutes a changed session gets a backup copy, in a
    /// `Backups` folder beside the session (or in the app's own folder for a session never
    /// saved), keeping only the newest few. Runs every frame; cheap until a backup is due.
    pub fn autosave_tick(&mut self) {
        if !self.prefs.autosave_on || self.screenshot.is_some() {
            return;
        }
        let every =
            std::time::Duration::from_secs(60 * self.prefs.autosave_minutes.clamp(1, 120) as u64);
        let now = std::time::Instant::now();
        let due = match self.autosave_at {
            Some(t) => now.duration_since(t) >= every,
            None => {
                self.autosave_at = Some(now);
                false
            }
        };
        if !due {
            return;
        }
        self.autosave_at = Some(now);
        let Some(s) = self.session.as_ref() else {
            return;
        };
        if s.is_empty() {
            return;
        }
        let fp = s.content_fp();
        if !s.dirty || self.autosave_fp == Some(fp) {
            return;
        }
        match self.write_backup() {
            Ok(p) => {
                self.autosave_fp = Some(fp);
                self.status = format!("Backup saved: {}", p.display());
            }
            Err(e) => self.status = format!("Backup not saved: {e}"),
        }
    }

    /// Write a backup copy of the session now (see [`App::autosave_tick`]); the path written.
    /// Audio that was never saved has no place on disk, so its clips are left out of the copy
    /// (the file lists them under `unsaved_files_left_out`).
    pub fn write_backup(&self) -> Result<PathBuf, String> {
        let s = self.session.as_ref().ok_or("no session is open")?;
        let dir = match s.path.as_ref().and_then(|p| p.parent()) {
            Some(d) => d.join("Backups"),
            None => crate::prefs::config_dir()
                .ok_or("no folder for backups")?
                .join("Backups"),
        };
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut used: Vec<u64> = crate::session::clip_file_ids(&s.tracks)
            .collect();
        used.sort_unstable();
        used.dedup();
        let mut files: Vec<String> = vec![];
        let mut index: std::collections::HashMap<u64, u64> = Default::default();
        let mut unsaved: Vec<String> = vec![];
        for id in used {
            match self.file(id).and_then(|f| f.path.clone()) {
                Some(p) => {
                    index.insert(id, files.len() as u64);
                    files.push(p.to_string_lossy().to_string());
                }
                None => unsaved.push(self.file(id).map(|f| f.name.clone()).unwrap_or_default()),
            }
        }
        let mut tracks = s.tracks.clone();
        for t in tracks.iter_mut() {
            t.clips.retain(|c| index.contains_key(&c.file_id));
            for c in t.clips.iter_mut() {
                c.file_id = index.get(&c.file_id).copied().unwrap_or(0);
            }
        }
        let mut v = session_json(s, &tracks, &files, &dir);
        if !unsaved.is_empty() {
            v["unsaved_files_left_out"] = serde_json::json!(unsaved);
        }
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let (day, t) = (secs / 86_400, secs % 86_400);
        let stamp = format!("{day}-{:02}{:02}{:02}", t / 3600, t / 60 % 60, t % 60);
        // named from the session file's own name, cleaned of anything that leads elsewhere: a
        // session's inner name of `..\..\Desktop\x` wrote outside Backups (REVIEW item 229)
        let own = s.path.as_ref().and_then(|p| p.file_stem()).map(|n| n.to_string_lossy().to_string());
        let stem = crate::library::safe_file_stem(&own.unwrap_or_else(|| crate::library::bare_name(&s.name)));
        let prefix = format!("{stem}_backup_");
        let mut path = dir.join(format!("{prefix}{stamp}.acsession"));
        let mut k = 2;
        while path.exists() {
            path = dir.join(format!("{prefix}{stamp}_{k}.acsession"));
            k += 1;
        }
        audio::write_atomic(
            &path,
            serde_json::to_string_pretty(&v).unwrap_or_default().as_bytes(),
        )?;
        // keep the newest backups only
        let keep = self.prefs.autosave_keep.clamp(1, 100) as usize;
        let mut olds: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name()
                            .map(|n| {
                                let n = n.to_string_lossy();
                                n.starts_with(&prefix) && n.ends_with(".acsession")
                            })
                            .unwrap_or(false)
                    })
                    .map(|p| {
                        let t = std::fs::metadata(&p)
                            .and_then(|m| m.modified())
                            .unwrap_or(std::time::UNIX_EPOCH);
                        (t, p)
                    })
                    .collect()
            })
            .unwrap_or_default();
        olds.sort();
        while olds.len() > keep {
            let (_, p) = olds.remove(0);
            let _ = std::fs::remove_file(p);
        }
        Ok(path)
    }
}

/// Whether a count kept this playback (`count`; `seen`: as last looked at, 0 at Play) has just
/// risen for the first time: then the console says so, once a playback (ISSUES #823, #833).
fn first_this_playback(count: u64, seen: &mut u64) -> bool {
    let first = *seen == 0 && count > 0;
    *seen = count;
    first
}

/// How long the effect builder refuses rebuilds before the person is told that automation is
/// held (shorter in the tests, which wait it out; ISSUES #802, #849).
pub(crate) const REFUSALS_SAID_AFTER: std::time::Duration = std::time::Duration::from_millis(if cfg!(test) { 150 } else { 1000 });
