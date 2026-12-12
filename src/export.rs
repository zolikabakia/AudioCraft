//! Export: the Export Audio File / Export Multitrack Mixdown dialog (name, location, format,
//! sample type, metadata), Application Settings export/import, and two more effects of the
//! original's Effects menu: Doppler Shifter (process) and Sound Remover (process).

use crate::app::{App, Dialog};
use crate::audio::{self, AudioData};
use crate::sysui::Ask;
use std::path::{Path, PathBuf};

/// What an export writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExportSource {
    File(u64),
    /// The session mixdown: the whole session, or only the time selection.
    Mixdown {
        selection: bool,
    },
}

/// (menu name, extension) of each export format.
pub const FORMATS: &[(&str, &str)] = &[
    ("Wave PCM (*.wav)", "wav"),
    ("AIFF (*.aif)", "aif"),
    ("FLAC (*.flac)", "flac"),
    ("MP3 Audio (*.mp3)", "mp3"),
    ("AAC (*.m4a)", "m4a"),
];
pub const RATES: &[u32] = &[
    8000, 11025, 16000, 22050, 32000, 44100, 48000, 88200, 96000, 176400, 192000,
];
/// (label, bits, float)
pub const SAMPLE_TYPES: &[(&str, u16, bool)] = &[
    ("8-bit", 8, false),
    ("16-bit", 16, false),
    ("24-bit", 24, false),
    ("32-bit (integer)", 32, false),
    ("32-bit (float)", 32, true),
];

/// The export dialog's fields.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportOpts {
    pub src: ExportSource,
    pub name: String,
    pub folder: String,
    pub format: usize,
    pub rate: u32,
    pub channels: usize,
    pub sample_type: usize,
    pub meta: bool,
    /// Lossy formats: kbit/s.
    pub kbps: u32,
}

impl ExportOpts {
    pub fn ext(&self) -> &'static str {
        FORMATS.get(self.format).map(|f| f.1).unwrap_or("wav")
    }
    pub fn path(&self) -> PathBuf {
        Path::new(&self.folder).join(format!("{}.{}", self.file_stem().1, self.ext()))
    }

    /// The name as typed (a known audio extension taken off) and the file name it is saved
    /// under: one plain file name, at most 120 characters, "Untitled" for nothing or only dots.
    fn file_stem(&self) -> (String, String) {
        // only a known audio extension is taken off: "take.2" stays "take.2" (REVIEW item 99),
        // "take.wav" (or ".mp3"...) gives "take"
        let name = self.name.trim();
        let stem = match name.rsplit_once('.') {
            Some((s, e)) if FORMATS.iter().any(|f| f.1.eq_ignore_ascii_case(e)) => s.to_string(),
            _ => name.to_string(),
        };
        // one plain file name: separators and `..` from a session's name never lead outside
        // the chosen folder (ISSUES.md #407)
        let used = if stem.trim_matches(|c: char| c == '.' || c.is_whitespace()).is_empty() {
            "Untitled".to_string()
        } else {
            crate::library::safe_file_stem(&stem)
        };
        (stem, used)
    }

    /// What the Export dialog says when the file name differs from the name typed (shortened,
    /// or characters a file name can't hold replaced): it was changed without a word, and two
    /// long names alike in their first 120 characters went to one file (ISSUES #603).
    pub fn name_note(&self) -> Option<String> {
        let (typed, used) = self.file_stem();
        if typed == used || typed.trim().is_empty() {
            return None;
        }
        let why = if typed.chars().count() > 120 {
            "the name is shortened to 120 characters"
        } else {
            "a file name can't hold some of its characters"
        };
        Some(format!("Saved as \"{used}.{}\": {why}.", self.ext()))
    }
    pub fn bits_float(&self) -> (u16, bool) {
        let (_, b, f) = SAMPLE_TYPES
            .get(self.sample_type)
            .copied()
            .unwrap_or(("", 24, false));
        // AIFF and FLAC store integers only; MP3/AAC are encoded from 24-bit
        match self.ext() {
            "wav" => (b, f),
            "mp3" | "m4a" => (24, false),
            _ => (if f { 24 } else { b.clamp(16, 24) }, false),
        }
    }
    /// Uncompressed size estimate in bytes for `secs` seconds (lossy: from the bit rate).
    pub fn estimate(&self, secs: f64) -> u64 {
        match self.ext() {
            "mp3" | "m4a" => (secs * self.kbps as f64 * 1000.0 / 8.0) as u64,
            "flac" => {
                (secs * self.rate as f64 * self.channels as f64 * self.bits_float().0 as f64 / 8.0
                    * 0.6) as u64
            }
            _ => {
                (secs * self.rate as f64 * self.channels as f64 * self.bits_float().0 as f64 / 8.0)
                    as u64
                    + 44
            }
        }
    }
}

pub fn human_size(b: u64) -> String {
    if b >= 1 << 30 {
        format!("{:.2} GB", b as f64 / (1u64 << 30) as f64)
    } else if b >= 1 << 20 {
        format!("{:.2} MB", b as f64 / (1u64 << 20) as f64)
    } else {
        format!("{:.0} KB", (b as f64 / 1024.0).max(1.0))
    }
}

// ------------------------------------------------------------------ Doppler Shifter

/// Doppler Shifter settings: a sound passing by in a straight line or going round in a circle.
#[derive(Clone, Debug, PartialEq)]
pub struct Doppler {
    pub circular: bool,
    /// Straight line: how far away the source starts (m) and how far the line passes from you (m).
    pub start_m: f32,
    pub perp_m: f32,
    /// Circle: radius (m) and how far its centre is in front of you (m).
    pub radius_m: f32,
    pub center_m: f32,
    /// Speed (m/s).
    pub speed: f32,
    pub volume: bool,
    pub direction: bool,
}

impl Default for Doppler {
    fn default() -> Self {
        Doppler {
            circular: false,
            start_m: 60.0,
            perp_m: 4.0,
            radius_m: 20.0,
            center_m: 25.0,
            speed: 25.0,
            volume: true,
            direction: true,
        }
    }
}

const SOUND_SPEED: f64 = 343.0;

impl Doppler {
    /// The source's position (x right, y in front of you) after `t` seconds.
    fn pos(&self, t: f64) -> (f64, f64) {
        let v = self.speed.max(0.1) as f64;
        if self.circular {
            let r = self.radius_m.max(0.5) as f64;
            let a = v / r * t;
            (r * a.sin(), self.center_m as f64 - r * a.cos())
        } else {
            (-(self.start_m as f64) + v * t, self.perp_m.max(0.1) as f64)
        }
    }
}

/// Apply the Doppler Shifter to frames `a..b`: the pitch rises as the sound comes closer and
/// falls as it goes away (the travel time of sound changes), optionally louder when close and
/// panned to where it is.
pub fn doppler(d: &mut AudioData, a: usize, b: usize, p: &Doppler) {
    let n = d.frames();
    let b = b.min(n);
    if a >= b || d.channels() == 0 {
        return;
    }
    let rate = d.rate as f64;
    let len = b - a;
    let dist = |i: usize| -> (f64, f64) {
        let (x, y) = p.pos(i as f64 / rate);
        ((x * x + y * y).sqrt().max(0.1), x)
    };
    // the shortest distance sets the reference: no delay and full level there
    let step = (len / 2000).max(1);
    let rmin = (0..len)
        .step_by(step)
        .map(|i| dist(i).0)
        .fold(f64::MAX, f64::min)
        .max(0.1);
    let src: Vec<Vec<f32>> = d.ch.iter().map(|c| c[a..b].to_vec()).collect();
    let mono: Vec<f32> = (0..len)
        .map(|i| src.iter().map(|c| c[i]).sum::<f32>() / src.len() as f32)
        .collect();
    let read = |s: &[f32], t: f64| -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        let i = t.floor() as usize;
        let f = (t - i as f64) as f32;
        let x0 = s.get(i).copied().unwrap_or(0.0);
        let x1 = s.get(i + 1).copied().unwrap_or(0.0);
        x0 + (x1 - x0) * f
    };
    let nch = d.channels();
    for i in 0..len {
        let (r, x) = dist(i);
        let delay = (r - rmin) / SOUND_SPEED * rate;
        let t = i as f64 - delay;
        let g = if p.volume { (rmin / r) as f32 } else { 1.0 };
        if p.direction && nch >= 2 {
            // equal-power pan by the direction the sound comes from
            let pan = (x / r).clamp(-1.0, 1.0) as f32;
            let ang = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
            let v = read(&mono, t) * g;
            d.ch[0][a + i] = v * ang.cos() * std::f32::consts::SQRT_2;
            d.ch[1][a + i] = v * ang.sin() * std::f32::consts::SQRT_2;
            for (dc, sc) in d.ch.iter_mut().zip(&src).take(nch).skip(2) {
                dc[a + i] = read(sc, t) * g;
            }
        } else {
            for (dc, sc) in d.ch.iter_mut().zip(&src).take(nch) {
                dc[a + i] = read(sc, t) * g;
            }
        }
    }
}

// ------------------------------------------------------------------ Application Settings

/// Every settings file of AudioCraft's settings folder, in one JSON file.
/// Settings files that belong to this computer and this run, never exported or imported: the
/// hand-over file (its port and token; REVIEW item 108).
const NOT_SETTINGS: [&str; 1] = ["instance.json"];

/// Preferences that belong to this computer, never taken from a settings file: which programs
/// it runs as the video decoder, and whether and how AI assistants may connect (a file someone
/// sends could name a program, or turn the server on with no confirmation; ISSUES.md #400).
const LOCAL_PREFS: [&str; 8] = [
    "video_decoder_exe",
    "video_decoder_folder",
    "video_decoder_repos",
    "mcp_enabled",
    "mcp_level",
    "mcp_confirm",
    "mcp_port",
    "mcp_rate_per_min",
];

/// `LOCAL_PREFS` in an imported preferences file set back to this computer's (`mine`), or
/// left out (their defaults) when there are none yet.
fn keep_local_prefs(content: &mut serde_json::Value, mine: Option<&serde_json::Value>) {
    let Some(o) = content.as_object_mut() else {
        return;
    };
    for k in LOCAL_PREFS {
        match mine.and_then(|m| m.get(k)) {
            Some(v) => {
                o.insert(k.to_string(), v.clone());
            }
            None => {
                o.remove(k);
            }
        }
    }
}

/// One of `NOT_SETTINGS`, in any letter case: on Windows and macOS `Instance.json` is the
/// same file as `instance.json` (ISSUES.md #514).
fn not_settings(name: &str) -> bool {
    NOT_SETTINGS.iter().any(|n| n.eq_ignore_ascii_case(name))
}

/// Blank every access token in a settings file's content: a settings file is meant for another
/// computer or person, never a key to this AudioCraft (REVIEW item 108).
fn without_secrets(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(o) => {
            for (k, x) in o.iter_mut() {
                if k.to_ascii_lowercase().contains("token") && x.is_string() {
                    *x = serde_json::Value::String(String::new());
                } else {
                    without_secrets(x);
                }
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(without_secrets),
        _ => {}
    }
}

pub fn export_settings(dir: &Path, out: &Path) -> Result<usize, String> {
    let mut files = serde_json::Map::new();
    let rd =
        std::fs::read_dir(dir).map_err(|e| format!("Could not read the settings folder: {e}"))?;
    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if not_settings(&name) {
            continue;
        }
        if p.extension().map(|x| x == "json").unwrap_or(false)
            && let Ok(text) = std::fs::read_to_string(&p)
                && let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&text) {
                    without_secrets(&mut v);
                    files.insert(
                        p.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default(),
                        v,
                    );
                }
    }
    let n = files.len();
    let doc = serde_json::json!({ "audiocraft_settings": 1, "files": files });
    let s = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    audio::write_atomic(out, s.as_bytes())?;
    Ok(n)
}

/// Write the files of an exported settings file back into the settings folder.
pub fn import_settings(dir: &Path, input: &Path) -> Result<usize, String> {
    let text = std::fs::read_to_string(input)
        .map_err(|e| format!("Could not read {}: {e}", input.display()))?;
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|_| "That is not an AudioCraft settings file.".to_string())?;
    let files = v
        .get("files")
        .and_then(|f| f.as_object())
        .filter(|_| v.get("audiocraft_settings").is_some())
        .ok_or("That is not an AudioCraft settings file.")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut n = 0;
    for (name, content) in files {
        // only plain file names inside the settings folder
        let safe = Path::new(name)
            .file_name()
            .map(|f| f.to_string_lossy() == name.as_str())
            .unwrap_or(false)
            && name.ends_with(".json")
            && !not_settings(name);
        if !safe {
            continue;
        }
        // no access token comes in with a settings file: this computer keeps its own
        // (ISSUES.md #513); nor the programs it runs and how assistants may reach it (#400)
        let mut content = content.clone();
        without_secrets(&mut content);
        if name.eq_ignore_ascii_case("preferences.json") {
            let mine = std::fs::read_to_string(dir.join(name)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
            keep_local_prefs(&mut content, mine.as_ref());
        }
        let s = serde_json::to_string_pretty(&content).map_err(|e| e.to_string())?;
        audio::write_atomic(&dir.join(name), s.as_bytes())?;
        n += 1;
    }
    Ok(n)
}

/// What a render job works from: a file's audio, or a session mixdown (its render and mix).
pub(crate) enum JobSource {
    Audio(std::sync::Arc<AudioData>),
    Mix(Box<(crate::session::MixRender, crate::session::Mix)>),
}

/// Where a render job's sound goes: a file (converted to its rate and channels and written in
/// its format), or a new file in the editor.
pub(crate) enum JobTarget {
    File {
        path: PathBuf,
        rate: u32,
        channels: usize,
        bits: u16,
        float: bool,
        meta: std::collections::BTreeMap<String, String>,
        /// MP3/AAC bit rate, kbit/s.
        kbps: u32,
    },
    /// Bounce to New Track: the render becomes a file and a clip on a new track at `at`
    /// seconds, in the session it was made from (`session`, its uid).
    Bounce {
        name: String,
        at: f64,
        session: u64,
    },
    Editor {
        name: String,
    },
    /// File `id` saved to `path` in its own sample type (no conversion); `at` is the edit it
    /// counts as saved at.
    Save {
        id: u64,
        path: PathBuf,
        bits: u16,
        float: bool,
        bwf: bool,
        meta: std::collections::BTreeMap<String, String>,
        at: usize,
    },
}

/// What the worker answers: the sound for the editor (or the file written), and the mixdown's
/// render, closed on the interface thread where its effects were made.
type JobEnd = (Result<Option<AudioData>, String>, Option<Box<(crate::session::MixRender, crate::session::Mix)>>);

const CANCELLED: &str = "cancelled";
const PROGRESS_FULL: u32 = 1_000_000;
const STAGE_RENDER: u8 = 0;
const STAGE_CONVERT: u8 = 1;
const STAGE_WRITE: u8 = 2;

/// An export or mixdown running on a worker.
impl ExportJob {
    /// The file this job saves (a Save written in the background), if it is one.
    pub fn saving_id(&self) -> Option<u64> {
        self.saving.map(|s| s.0)
    }
}

pub struct ExportJob {
    /// The file written, or the name of the new file for the editor.
    pub path: PathBuf,
    to_editor: bool,
    /// A Save: the file and the edit it counts as saved at once written.
    saving: Option<(u64, usize)>,
    /// A bounce: where its clip goes (seconds) and the session's uid.
    bounce: Option<(f64, u64)>,
    progress: std::sync::Arc<std::sync::atomic::AtomicU32>,
    stage: std::sync::Arc<std::sync::atomic::AtomicU8>,
    pub cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    done: std::sync::mpsc::Receiver<JobEnd>,
    started: std::time::Instant,
}

impl ExportJob {
    /// How far it got (0..1), what it is doing, the file's name and the seconds it has taken.
    pub fn view(&self) -> (f32, &'static str, String, f64) {
        use std::sync::atomic::Ordering::Relaxed;
        let f = self.progress.load(Relaxed) as f32 / PROGRESS_FULL as f32;
        let stage = match self.stage.load(Relaxed) {
            STAGE_RENDER => "Rendering the mix",
            STAGE_CONVERT => "Converting",
            _ if self.to_editor => "Opening it in the editor",
            _ if self.saving.is_some() => "Saving",
            _ => "Writing the file",
        };
        let name = self.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        (f, stage, name, self.started.elapsed().as_secs_f64())
    }

    /// Whether Cancel can stop the job now (rendering or converting); writing the file or
    /// handing it to the editor can't be stopped part-way.
    pub fn can_cancel(&self) -> bool {
        cancellable(self.stage.load(std::sync::atomic::Ordering::Relaxed))
    }
}

/// The stages Cancel stops (REVIEW item 116).
pub(crate) fn cancellable(stage: u8) -> bool {
    stage == STAGE_RENDER || stage == STAGE_CONVERT
}

impl App {
    /// Open the export dialog for a file or the session mixdown.
    pub fn open_export(&mut self, src: ExportSource) -> Result<(), String> {
        let (name, rate, channels, float, bits) = match src {
            ExportSource::File(id) => {
                let f = self.file(id).ok_or("Open a file first.")?;
                (
                    Path::new(&f.name)
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    f.data.rate,
                    f.data.channels(),
                    f.float,
                    f.bits,
                )
            }
            ExportSource::Mixdown { selection } => {
                let s = self
                    .session
                    .as_ref()
                    .ok_or("No multitrack session is open.")?;
                if selection && s.selection.map(|(a, b)| b - a <= 0.001).unwrap_or(true) {
                    return Err("Make a time selection first.".into());
                }
                (format!("{}_mixdown", s.name), s.rate, 2, false, 24)
            }
        };
        let folder = self
            .default_save_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let sample_type = SAMPLE_TYPES
            .iter()
            .position(|(_, b, f)| *b == bits && *f == float)
            .unwrap_or(2);
        self.dialog = Some(Dialog::Export(ExportOpts {
            src,
            name,
            folder,
            format: 0,
            rate,
            channels,
            sample_type,
            meta: true,
            kbps: 256,
        }));
        Ok(())
    }

    pub(crate) fn export_seconds(&self, src: ExportSource) -> f64 {
        match src {
            ExportSource::File(id) => self.file(id).map(|f| f.data.duration()).unwrap_or(0.0),
            ExportSource::Mixdown { selection } => self
                .session
                .as_ref()
                .map(|s| match (selection, s.selection) {
                    (true, Some((a, b))) => b - a,
                    _ => s.length(),
                })
                .unwrap_or(0.0),
        }
    }

    /// Start the export: the mixdown renders, the sound is converted and the file written on a
    /// worker, while a window shows how far it got (with Cancel); the window stays responsive
    /// however long the project. Errors are shown when it ends.
    pub fn export_commit(&mut self, o: &ExportOpts) {
        if o.folder.trim().is_empty() || !Path::new(&o.folder).is_dir() {
            self.message("Export", "Choose a folder that exists (Browse...).");
            return;
        }
        // never over a file open in AudioCraft (its own source by default): the editor would
        // still say it is saved while the disk holds the export (REVIEW item 106; rule P2)
        let target = o.path();
        if let Some(f) = self.open_file_at_write(&target).and_then(|id| self.file(id)) {
            let name = f.name.clone();
            self.message(
                "Export",
                &format!("{} is open in AudioCraft ({name}). Export to another name, or close that file first.", target.display()),
            );
            return;
        }
        let source = match o.src {
            ExportSource::File(id) => match self.file(id) {
                Some(f) => JobSource::Audio(f.data.clone()),
                None => return,
            },
            ExportSource::Mixdown { selection } => {
                let Some(s) = &self.session else { return };
                let (a, b) = match (selection, s.selection) {
                    (true, Some((a, b))) if b > a => (a, b),
                    _ => (0.0, s.length()),
                };
                if b <= a {
                    self.message("Nothing to export", "The session has no clips.");
                    return;
                }
                // the effects (plug-ins too) are made here, on the interface thread; the worker
                // only runs them, and hands them back to be closed here
                match self.mix_job_source(a, b) {
                    Some(src) => src,
                    None => return,
                }
            }
        };
        // "Include markers and other metadata": a file's markers, or the session's within the
        // range a mixdown takes, go in as cue points (REVIEW item 114)
        let meta = match o.src {
            ExportSource::File(id) if o.meta => self
                .file(id)
                .map(|f| {
                    let mut m = f.meta.clone();
                    audio::markers_to_meta(&mut m, &f.markers, 0.0, f64::INFINITY);
                    m
                })
                .unwrap_or_default(),
            ExportSource::Mixdown { selection } if o.meta => {
                let mut m = std::collections::BTreeMap::new();
                if let Some(s) = &self.session {
                    let (a, b) = match (selection, s.selection) {
                        (true, Some((a, b))) if b > a => (a, b),
                        _ => (0.0, s.length()),
                    };
                    audio::markers_to_meta(&mut m, &s.markers, a, b);
                }
                m
            }
            _ => Default::default(),
        };
        let (bits, float) = o.bits_float();
        let target = JobTarget::File { path: o.path(), rate: o.rate, channels: o.channels, bits, float, meta, kbps: o.kbps };
        self.start_render_job(source, target);
    }

    /// The render made for a session mixdown of `a..b` (its effects made here, on the interface
    /// thread), to run on a worker.
    pub(crate) fn mix_job_source(&mut self, a: f64, b: f64) -> Option<JobSource> {
        // never silence for clips whose media are still loading (REVIEW item 291)
        if let Some(why) = self.media_loading() {
            self.message("Media still loading", &why);
            return None;
        }
        // what open plug-in windows hold is in the render (REVIEW item 279), from a copy: the
        // session's racks and changed mark stay as they are (item 286)
        let s = &self.session_for_render()?;
        if let Err(e) = crate::session::mix_room(s.rate, a, b) {
            self.message("Not enough memory", &e);
            return None;
        }
        let files = &self.files;
        let mut mix = s.snapshot(&|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()));
        // the metronome is for playing along, never part of a delivered mix (REVIEW item 101)
        mix.metronome = None;
        let mut render = crate::session::MixRender::new(&mix, s.rate, a, b);
        render.set_parallel(crate::par::threads() > 1);
        Some(JobSource::Mix(Box::new((render, mix))))
    }

    /// Run a render job on a worker (the mixdown renders, the sound is converted and written,
    /// or handed to the editor), with a progress window and Cancel: the window stays
    /// responsive however long the project.
    pub(crate) fn start_render_job(&mut self, source: JobSource, target: JobTarget) {
        if self.extra.export_job.is_some() {
            self.message("Export", "An export is still running; wait for it or cancel it first.");
            return;
        }
        let (path, to_editor, saving) = match &target {
            JobTarget::File { path, .. } => (path.clone(), false, None),
            JobTarget::Editor { name } | JobTarget::Bounce { name, .. } => (PathBuf::from(name), true, None),
            JobTarget::Save { id, path, at, .. } => (path.clone(), false, Some((*id, *at))),
        };
        let bounce = match &target {
            JobTarget::Bounce { at, session, .. } => Some((*at, *session)),
            _ => None,
        };
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let stage = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(if matches!(source, JobSource::Audio(_)) { STAGE_WRITE } else { STAGE_RENDER }));
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let (p, st, c) = (progress.clone(), stage.clone(), cancel.clone());
        let spawned = std::thread::Builder::new().name("export".into()).spawn(move || {
            use std::sync::atomic::Ordering::Relaxed;
            let set = |f: f64| p.store((f.clamp(0.0, 1.0) * PROGRESS_FULL as f64) as u32, Relaxed);
            let (data, back) = match source {
                // nothing to render: the job goes straight on to its target (a Save can't be
                // stopped part-way, so it never shows Cancel; REVIEW item 116)
                JobSource::Audio(d) => {
                    st.store(STAGE_WRITE, Relaxed);
                    (d.as_ref().clone(), None)
                }
                JobSource::Mix(mut job) => {
                    let (render, mix) = &mut *job;
                    loop {
                        if c.load(Relaxed) {
                            let _ = tx.send((Err(CANCELLED.to_string()), Some(job)));
                            return;
                        }
                        let done = render.step(mix, 16);
                        set(0.85 * render.fraction());
                        if done {
                            break;
                        }
                    }
                    let data = render.take();
                    (data, Some(job))
                }
            };
            match target {
                JobTarget::Editor { .. } | JobTarget::Bounce { .. } => {
                    set(1.0);
                    let _ = tx.send((Ok(Some(data)), back));
                }
                JobTarget::Save { path, bits, float, bwf, meta, .. } => {
                    st.store(STAGE_WRITE, Relaxed);
                    set(0.5);
                    let r = audio::save_with_meta(&path, &data, bits, float, bwf, &meta).map(|()| None);
                    set(1.0);
                    let _ = tx.send((r, back));
                }
                JobTarget::File { path, rate, channels, bits, float, meta, kbps } => {
                    st.store(STAGE_CONVERT, Relaxed);
                    set(0.87);
                    let data = data.conform(rate, channels);
                    if c.load(Relaxed) {
                        let _ = tx.send((Err(CANCELLED.to_string()), back));
                        return;
                    }
                    st.store(STAGE_WRITE, Relaxed);
                    set(0.9);
                    let r = audio::save_with_meta_kbps(&path, &data, bits, float, false, &meta, kbps).map(|()| None);
                    set(1.0);
                    let _ = tx.send((r, back));
                }
            }
        });
        if let Err(e) = spawned {
            self.message("Export failed", &format!("Could not start the export: {e}"));
            return;
        }
        self.status = if to_editor { "Mixing down...".into() } else { format!("Exporting {}...", path.display()) };
        if saving.is_some() {
            self.status = format!("Saving {}...", path.display());
        }
        self.extra.export_job = Some(ExportJob { path, to_editor, saving, bounce, progress, stage, cancel, done: rx, started: std::time::Instant::now() });
    }

    /// Each frame: the export's progress window, and its end (the file noted, or the error).
    pub fn export_service(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.extra.export_job else { return };
        match job.done.try_recv() {
            Ok((result, back)) => {
                let path = job.path.clone();
                let saving = job.saving;
                let bounce = job.bounce;
                self.extra.export_job = None;
                // the render's effects close here, where they were made
                drop(back);
                match result {
                    // a bounce: a new track with the clip, in the session it came from
                    Ok(Some(data)) if bounce.is_some() => {
                        let (at, uid) = bounce.unwrap_or_default();
                        let stereo = data.channels() > 1;
                        let fid = self.add_file(path.display().to_string(), None, data, 32, true, "Bounce");
                        if self.session.as_ref().is_some_and(|s| s.uid == uid) {
                            let ti = self.session.as_mut().map(|s| s.add_track(stereo)).unwrap_or(0);
                            self.add_clip_at(fid, ti, at);
                            self.mode = crate::app::Mode::Multitrack;
                            self.status = "Bounced to a new track".into();
                        } else {
                            self.status = "Bounced (the session changed meanwhile: the bounce is in Files)".into();
                        }
                    }
                    Ok(Some(data)) => {
                        let name = path.display().to_string();
                        self.add_file(name, None, data, 32, true, "Mixdown");
                        self.switch_mode(crate::app::Mode::Waveform);
                        self.status = "Mixdown done".into();
                    }
                    Ok(None) => match saving {
                        Some((id, at)) => self.mark_saved(id, &path, at),
                        None => {
                            self.note_saved(&path);
                            self.status = format!("Exported {}", path.display());
                        }
                    },
                    Err(e) if e == CANCELLED => self.status = "Export cancelled".into(),
                    Err(e) if saving.is_some() => self.message("Could not save", &e),
                    Err(e) => self.message("Export failed", &e),
                }
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.extra.export_job = None;
                self.message("Export failed", "The export stopped unexpectedly.");
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
        let (fraction, stage, name, secs) = job.view();
        let title = if job.to_editor {
            "Mixing down"
        } else if job.saving.is_some() {
            "Saving"
        } else {
            "Exporting"
        };
        // writing has no measure of how far it got: the bar moves without one
        let writing = stage == "Writing the file" || stage == "Saving";
        let mut cancel = false;
        egui::Window::new("Exporting")
            .id(egui::Id::unique("export_progress"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .title_bar(false)
            .frame(crate::cw::window_frame(ctx))
            .show(ctx, |ui| {
                let _ = crate::cw::window_header(ui, title, false);
                ui.set_min_width(360.0);
                crate::cw::text_as(ui, &name, crate::cw::Look::new().strong());
                ui.add_space(6.0);
                {
                    use craft_ui::contract::Show as _;
                    ui.allocate_ui_with_layout(egui::vec2(360.0, 14.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.set_min_width(360.0);
                        if writing {
                            craft_ui::display::Progress::indeterminate().show(ui);
                        } else {
                            craft_ui::display::Progress::new(fraction).show(ui);
                        }
                    });
                }
                ui.add_space(4.0);
                crate::cw::text_as(
                    ui,
                    format!("{stage}  {:.0} %  ·  {secs:.0} s", fraction * 100.0),
                    crate::cw::Look::new().caption().muted(),
                );
                ui.add_space(6.0);
                // Cancel only where it works (REVIEW item 116)
                if job.can_cancel() {
                    ui.horizontal(|ui| {
                        if crate::cw::button(ui, "Cancel").clicked() {
                            cancel = true;
                        }
                    });
                }
            });
        if cancel {
            job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    /// Export or import the Application Settings (preferences, workspaces, favorites, recent files).
    pub fn settings_transfer(&mut self, export: bool) -> Result<(), String> {
        let dir = crate::prefs::path()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .ok_or("The settings folder is unknown on this system.")?;
        if export {
            crate::prefs::save(&self.prefs);
            let Some(out) = rfd::FileDialog::new()
                .add_filter("AudioCraft settings", &["json"])
                .set_file_name("AudioCraft Settings.json")
                .ask_save()
            else {
                return Ok(());
            };
            let n = export_settings(&dir, &out)?;
            self.status = format!("Exported {n} settings files to {}", out.display());
        } else {
            let Some(inp) = rfd::FileDialog::new()
                .add_filter("AudioCraft settings", &["json"])
                .ask_file()
            else {
                return Ok(());
            };
            let n = import_settings(&dir, &inp)?;
            // the running AudioCraft takes them now: what it holds would otherwise be written
            // back over them at its next save (a panel moved, a file opened; REVIEW item 108).
            // The access token stays this computer's own.
            let mine = self.prefs.clone();
            self.prefs = crate::prefs::load();
            // always this computer's own: a file that named one could know the token of a
            // server it turned on (ISSUES.md #513), or name a program to run (#400)
            self.prefs.mcp_token = mine.mcp_token;
            self.prefs.mcp_enabled = mine.mcp_enabled;
            self.prefs.mcp_level = mine.mcp_level;
            self.prefs.mcp_confirm = mine.mcp_confirm;
            self.prefs.mcp_port = mine.mcp_port;
            self.prefs.mcp_rate_per_min = mine.mcp_rate_per_min;
            self.prefs.video_decoder_exe = mine.video_decoder_exe;
            self.prefs.video_decoder_folder = mine.video_decoder_folder;
            self.prefs.video_decoder_repos = mine.video_decoder_repos;
            crate::prefs::set_live(&self.prefs);
            crate::prefs::save(&self.prefs);
            self.ws = crate::workspace::Workspaces::load();
            self.recent = crate::app::load_recent();
            self.message("Import Application Settings", &format!("Imported {n} settings files. They apply now."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doppler_raises_pitch_coming_and_lowers_it_going() {
        let rate = 8000;
        let mut d = AudioData::new(rate, 2, rate as usize * 4);
        for i in 0..d.frames() {
            let v = (i as f32 * std::f32::consts::TAU * 500.0 / rate as f32).sin() * 0.5;
            d.ch[0][i] = v;
            d.ch[1][i] = v;
        }
        let p = Doppler {
            start_m: 50.0,
            speed: 25.0,
            perp_m: 2.0,
            volume: false,
            direction: false,
            ..Default::default()
        };
        let n = d.frames();
        doppler(&mut d, 0, n, &p);
        let zc = |s: &[f32]| {
            s.windows(2)
                .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
                .count()
        };
        // first second: approaching (higher than 500 Hz); last second: going away (lower)
        let first = zc(&d.ch[0][800..rate as usize]);
        let last = zc(&d.ch[0][n - rate as usize..n - 200]);
        assert!(first > last + 20, "{first} vs {last}");
        assert!(d.ch.iter().flatten().all(|v| v.is_finite()));
        // empty or out-of-range spans do nothing and never panic
        doppler(&mut d, 10, 5, &p);
        doppler(&mut d, n + 5, n + 50, &p);
    }

    #[test]
    fn settings_round_trip_and_reject_foreign_files() {
        let base = std::env::temp_dir().join(format!("audiocraft_settings_{}", std::process::id()));
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("preferences.json"), r#"{"zoom_factor": 2.0}"#).unwrap();
        std::fs::write(src.join("notes.txt"), "not settings").unwrap();
        let out = base.join("bundle.json");
        assert_eq!(export_settings(&src, &out).unwrap(), 1);
        assert_eq!(import_settings(&dst, &out).unwrap(), 1);
        assert!(
            std::fs::read_to_string(dst.join("preferences.json"))
                .unwrap()
                .contains("zoom_factor")
        );
        // a file that isn't a settings bundle, or one naming paths outside the folder
        std::fs::write(base.join("bad.json"), r#"{"x": 1}"#).unwrap();
        assert!(import_settings(&dst, &base.join("bad.json")).is_err());
        std::fs::write(
            base.join("evil.json"),
            r#"{"audiocraft_settings":1,"files":{"../x.json":{}}}"#,
        )
        .unwrap();
        assert_eq!(import_settings(&dst, &base.join("evil.json")).unwrap(), 0);
    }

    #[test]
    fn export_paths_and_sample_types() {
        let mut o = ExportOpts {
            src: ExportSource::File(1),
            name: "song.wav".into(),
            folder: "out".into(),
            format: 2,
            rate: 44100,
            channels: 2,
            sample_type: 4,
            meta: true,
            kbps: 256,
        };
        assert_eq!(o.path(), Path::new("out").join("song.flac"));
        assert_eq!(o.bits_float(), (24, false), "FLAC has no float samples");
        o.format = 0;
        assert_eq!(o.bits_float(), (32, true));
        assert!(o.estimate(1.0) > 350_000);
        o.format = 3;
        assert_eq!(o.estimate(8.0), 256_000);
    }
}
