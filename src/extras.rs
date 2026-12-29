//! Recording workflow, live take drawing, input metering/monitoring, Search Help, the
//! background Batch Processor and speech jobs, decoder downloads and their commands.

use crate::app::{App, Dialog, Mode};
use crate::audio::AudioData;
use crate::commands::Cmd;
use egui::{Color32, FontId, Rect, Stroke, pos2, vec2};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

pub const EXTRA_COMMANDS: &[Cmd] = &[
    Cmd {
        id: "window.new_window",
        title: "New Window",
        shortcut: "",
        doc: "Open a new, empty window for panels; add panels to it with its Add Panel menu. Closing it docks its panels back.",
    },
    Cmd {
        id: "window.dock_all",
        title: "Dock All Windows",
        shortcut: "",
        doc: "Put the panels of every separate window back into the main window.",
    },
    Cmd {
        id: "help.search",
        title: "Search Help",
        shortcut: "",
        doc: "Search every command by name and description; pick one to run it or read its help.",
    },
    Cmd {
        id: "transport.record_ready",
        title: "Record (Ready)",
        shortcut: "Shift+Space",
        doc: "Get recording ready on the armed tracks (or the open file); recording starts when you press Play. Pressing it while playing punches in at once.",
    },
    Cmd {
        id: "midi.test_note",
        title: "Send Test Note to MIDI Out",
        shortcut: "",
        doc: "Play a short middle C on the MIDI output chosen in Preferences > Audio Hardware, to check it is connected (the MIDI Out light flashes).",
    },
    Cmd {
        id: "midi.rescan",
        title: "Rescan MIDI Devices",
        shortcut: "",
        doc: "Close the MIDI input and output and open them again: for a MIDI device plugged in after AudioCraft started.",
    },
    Cmd {
        id: "edit.export_shortcut_set",
        title: "Export Shortcut Set...",
        shortcut: "",
        doc: "Write the shortcuts in use now to a file, as a named set, to use on another computer or share.",
    },
    Cmd {
        id: "edit.import_shortcut_set",
        title: "Import Shortcut Set...",
        shortcut: "",
        doc: "Read a shortcut set exported from AudioCraft and switch to it; it is kept with your other sets.",
    },
    Cmd {
        id: "video.convert_color",
        title: "Convert Video Preview to Rec.709",
        shortcut: "",
        doc: "Re-decode the video's preview frames converted from wide-gamut / HDR colour to standard Rec.709.",
    },
];

/// Block size of the live-take overview.
const LIVE_BLOCK: usize = 32;

/// The take being recorded, as min/max blocks so it can be drawn while it grows.
#[derive(Default)]
pub struct LiveTake {
    pub frames: usize,
    pub rate: u32,
    pub peaks: Vec<Vec<(f32, f32)>>,
}

impl LiveTake {
    pub fn duration(&self) -> f64 {
        if self.rate == 0 {
            0.0
        } else {
            self.frames as f64 / self.rate as f64
        }
    }
}

/// A batch run on a worker: one status line per file.
pub struct BatchRun {
    pub status: Arc<Mutex<Vec<String>>>,
    pub done: Receiver<String>,
}

/// A recording's memory watch (ISSUES #798).
#[derive(Default, Clone, Copy)]
pub struct RecMemory {
    pub asked: Option<std::time::Instant>,
    pub minutes_left: Option<f64>,
    pub warned: bool,
}

/// What Stretch and Pitch's preview pieces were made from: (file id, audio version, selection).
pub type StretchSource = (u64, u64, Option<(f64, f64)>);

pub struct Extras {
    /// The script running now, a slice each frame (`src/script.rs`), and how the last one ended.
    pub script: Option<crate::script::ScriptJob>,
    pub script_last: Option<crate::script::ScriptReport>,
    /// The Script window's document (its draft is read at start: `App::new`).
    pub script_doc: crate::script_panel::ScriptDoc,
    /// Window > Console: its filter text, "warnings and errors only", and the lines seen.
    pub console_filter: String,
    pub console_errors_only: bool,
    pub console_seen: u64,
    /// Where Preferences' search field was last drawn: tells Esc in it from Esc in another
    /// field (ISSUES.md #616).
    pub prefs_search_rect: Option<egui::Rect>,
    /// Where the Preferences window was last drawn (see `prefs_search_rect`).
    pub prefs_window_rect: Option<egui::Rect>,
    /// The settings as Preferences left them last frame: a difference is a change made
    /// elsewhere while it is open (ISSUES #732).
    pub prefs_shown: Option<crate::prefs::Prefs>,
    /// The open sessions that are not the one being edited (see `sessions.rs`).
    pub parked: Vec<crate::sessions::ParkedSession>,
    /// Every open session's `uid`, in the order they were opened (the Files panel's order).
    pub session_order: Vec<u64>,
    pub seeker: Option<crate::video::FrameSeeker>,
    /// Full-frame-rate frames while playing.
    pub play_stream: Option<crate::video::PlayStream>,
    /// Seconds the last playback decoder took to its first picture (it starts this far ahead).
    pub video_lead: f64,
    /// Files panel column widths in points (Name, Status, Duration, Sample Rate, Ch, Bits).
    pub files_cols: [f32; 6],
    /// Record was pressed: recording starts with Play.
    pub record_ready: bool,
    pub live: LiveTake,
    /// The take's memory watch (ISSUES #798): when free memory was last asked, the minutes of
    /// recording it still holds, and whether the person was warned this take.
    pub rec_mem: RecMemory,
    /// The video whose import's sound has arrived (as a new file or one already open): Convert
    /// Preview then decodes only the pictures, wherever that file went since (saved under
    /// another name, closed; ISSUES #782).
    pub video_sound: Option<PathBuf>,
    /// The late blocks (dropouts) of this playback already looked at (ISSUES #807, #823).
    pub late_seen: u64,
    /// `Shared::failed_tracks` as last seen (see `App::watch_failed_tracks`).
    pub failed_seen: u64,
    /// The field being typed into whose changes to the rack wait for their step until the focus
    /// leaves it (ISSUES #828, #836).
    pub rack_typed: Option<egui::Id>,
    /// This playback was told that an automated effect's rebuilds are refused (ISSUES #802).
    pub build_refusal_said: bool,
    pub speech_job: Option<(u64, Receiver<Result<AudioData, String>>)>,
    pub speech_result: Option<(u64, Arc<AudioData>)>,
    /// What to do when the running speech job finishes: 1 preview, 2 insert.
    pub speech_then: u8,
    /// Requests made while a job ran (text, voice, rate, pitch, then), each with its own action,
    /// started in turn: a new one only replaced the running job's action, so its text was used
    /// for the newest press and an Add could be lost (ISSUES #629).
    pub speech_queue: std::collections::VecDeque<(String, String, i32, f32, u8)>,
    pub speech_status: String,
    pub batch: Option<BatchRun>,
    pub batch_lines: Vec<String>,
    pub help_query: String,
    /// How the toolbar's right end fitted last frame (tests).
    pub toolbar_plan: Option<crate::dock::ToolbarPlan>,
    /// A panel tab dropped this frame (`App::apply_tab_drop`).
    pub tab_drop: Option<crate::dock::TabDrop>,
    /// Where the editor was drawn last frame (its edges take panel tabs).
    pub editor_rect: egui::Rect,
    /// A piece of Stretch and Pitch's preview being rendered in the background.
    pub stretch_job: Option<std::sync::mpsc::Receiver<crate::dialogs::StretchPart>>,
    /// The piece the running render makes (its number; -1: the selection).
    pub stretch_job_piece: Option<i64>,
    /// The pieces rendered with the current settings, kept so that going back (or forward
    /// again) plays at once: the file in 20 s pieces around the playhead, or the selection.
    pub stretch_parts: Vec<crate::dialogs::StretchPart>,
    /// Counts the settings changes: a piece rendered with older settings is let go.
    pub stretch_gen: u64,
    /// The Stretch and Pitch sound playing: where its source starts in the file (seconds) and its
    /// tempo (a second of it holds `tempo` seconds of the source).
    pub stretch_playing: Option<(f64, f64)>,
    /// An export rendering and writing on a worker (its progress window shows while it runs).
    pub export_job: Option<crate::export::ExportJob>,
    /// A Save from the File menu is running: a long recording is written in the background.
    pub save_background: bool,
    /// Effects picked in the Effects Rack (Ctrl+click adds one, Shift+click a run), with the
    /// rack they are in: what Ctrl+C copies and Delete removes.
    pub rack_picked: (Option<crate::rack::RackTarget>, Vec<usize>),
    /// Where the Effects Rack drew each slot row last frame (for tests and hit checks).
    pub rack_rows: Vec<egui::Rect>,
    /// The track the Rack Effect window was opened on: (its place then, its `Track::id`), so
    /// the window follows the track, not the place (REVIEW item 141).
    pub rack_window_track: Option<(usize, u64)>,
    /// A session's media files still decoding in the background (REVIEW item 105).
    pub session_media: std::collections::HashSet<u64>,
    /// Files a session brought in when it opened (not ones the person opened themselves):
    /// only these close with it (REVIEW item 259).
    pub session_brought: std::collections::HashSet<u64>,
    /// Open Append reading its files (REVIEW item 231).
    pub append_job: Option<crate::filecmds::AppendJob>,
    /// Effects copied from a rack (Ctrl+C there), with every setting: Ctrl+V in a rack inserts
    /// them at the picked slot.
    pub fx_clipboard: Vec<crate::dsp::EffectSlot>,
    /// The settings the Stretch and Pitch preview renders with (tempo, semitones, mode).
    pub stretch_settings: Option<(f32, f32, u8)>,
    /// What the preview's pieces were rendered from: the file, its audio version and the
    /// selection. Another file, an edit, Undo or a new selection lets them go (ISSUES #628: the
    /// old selection's, edit's or file's stretched sound played on).
    pub stretch_source: Option<StretchSource>,
    /// The file time the playhead was last shown at while the stretched sound played: a
    /// playhead somewhere else was moved by the person (a click, a scrub), and the preview seeks.
    pub stretch_shown: Option<f64>,
    pub stretch_previewing: bool,
    /// Space or Enter taken from a focused button for its shortcut (`App::claim_button_keys`).
    pub held_keys: Vec<egui::Event>,
    /// Keyboard Shortcuts: the command whose new keys are being recorded.
    pub key_recording: Option<String>,
    /// A recorded chord another command has: (command, chord, its owner's id, its title).
    pub key_conflict: Option<(String, String, String, String)>,
    /// The Keyboard Shortcuts dialog's search.
    pub key_filter: String,
    /// Keyboard Shortcuts: the name typed for a new shortcut set.
    pub key_set_name: String,
    /// The MIDI devices open now (Preferences > Audio Hardware; ISSUES.md #324).
    pub midi_in: Option<crate::midi::MidiIn>,
    pub midi_out: Option<crate::midi::MidiOut>,
    /// An output Rescan closed whose driver still hangs in a send: says when it lets go of the
    /// port, and the output opens again then (`poll_midi_closing`; ISSUES #879).
    pub midi_out_closing: Option<std::sync::mpsc::Receiver<()>>,
    /// The MIDI ports found (inputs, outputs), listed when Audio Hardware first shows.
    pub midi_lists: Option<(Vec<String>, Vec<String>)>,
    /// AudioCraft copied something this frame: a note goes on the system clipboard, so the next
    /// Ctrl+V reaches AudioCraft whatever was there before (the window sends Paste only for
    /// text: ISSUES.md #539).
    pub copied_note: Option<String>,
    /// The Media Browser's folder being listed on a worker (the folder, its answer), and the
    /// folder that could not be read with why (shown with Retry). Read in the draw, an offline
    /// share froze the window, and a failed read was kept as an empty folder (ISSUES #431).
    pub media_listing: Option<(std::path::PathBuf, MediaListing)>,
    pub media_error: Option<(std::path::PathBuf, String)>,
    /// Revert to Saved reading the file on a worker: the file, its audio version when it began
    /// (an edit since then drops the result), the saved state's markers, and the answer. Read
    /// in the command, a long file froze the window (ISSUES #412).
    pub revert_job: Option<RevertJob>,
    /// The open Track EQ changed something since it opened (an undo step when it closes).
    pub track_eq_changed: bool,
    /// Match Loudness's measurements, by file: (its audio's address, (LUFS, RMS, peak)).
    pub loudness_cache: std::collections::HashMap<u64, (usize, (f32, f32, f32))>,
    /// The Mixer was asked for with no session: show it once the New Session dialog made one.
    pub mixer_after_session: bool,
    /// A video being written with the mix (File > Export > Video with Mix): its answer.
    pub video_export: Option<VideoExportJob>,
    /// Tests: where the next save dialog "chooses" (the real dialog never opens in tests).
    pub test_save_path: Option<std::path::PathBuf>,
    /// Said after "Saved session …" when a plain Save repaired the session's file name.
    pub save_note: Option<String>,
    /// Files whose close was asked for while Close Unused / Close Session was asking: they
    /// close once answered, whatever that command closes.
    pub close_also: Vec<u64>,
    /// The Save Changes question has begun: a dialog the person had open, Preferences and the
    /// command palette were closed then (see `close_guard`).
    pub prompt_up: bool,
    /// Sample Rate Mismatch questions waiting for the one on screen: (file, track, time).
    pub mismatch_queue: std::collections::VecDeque<(u64, usize, f64)>,
    /// Messages waiting for the question on screen to be answered: (title, text).
    pub dialog_queue: std::collections::VecDeque<crate::app::Dialog>,
    /// The Save Changes prompt's answer is being carried out (its queue is taken meanwhile).
    pub answering_close: bool,
    /// Files another start of AudioCraft handed over (a double-click while this one runs).
    pub open_requests: Option<std::sync::mpsc::Receiver<Vec<std::path::PathBuf>>>,
    /// The panel the panel commands act on: the one last clicked in, or whose menu was used
    /// (ISSUES #461). None: the editor.
    pub current_panel: Option<crate::workspace::PanelId>,
    /// The file rack last handed to the engine: (file id, the engine's rack generation then,
    /// the slots), so an unchanged rack is not copied every frame (REVIEW item 147).
    pub synced_rack: Option<(u64, u64, Vec<crate::dsp::EffectSlot>)>,
    /// The Diagnostics panel: the problem looked for (0 clicks, 1 clipping, 2 silence, 3 audio),
    /// what the last scan found, and the file and audio it was found in.
    pub diag_kind: usize,
    pub diag_found: Vec<(usize, usize, usize)>,
    pub diag_for: Option<(u64, usize)>,
    /// The dividers between docked groups drawn this frame: (region key, the group above or
    /// left of it, its rect).
    pub splitters: Vec<(usize, usize, egui::Rect)>,
    /// The command whose help is showing (Help window).
    pub help_topic: Option<&'static str>,
    /// The Convert Unsupported Files window, while it is open.
    pub converter: Option<crate::converter::Converter>,
    /// Escape was pressed this frame (read from the raw input, before craft-ui takes it).
    pub escape_pressed: bool,
    /// A colour-space warning already shown for this video.
    pub color_asked: Option<PathBuf>,
    /// Space and Enter presses `claim_button_keys` took: only their releases are taken too.
    pub claimed_keys: Vec<egui::Key>,
    /// The Generate Speech preview is playing (on the separate preview player).
    pub speech_previewing: bool,
    /// A Save All under way: it waits while a save's question or message is on screen.
    pub save_all: Option<crate::filecmds::SaveAllRun>,
    /// The next session save writes here (Save as AudioCraft Session, a replace answered):
    /// the session takes the path only once the save succeeded.
    pub session_target: Option<PathBuf>,
    /// Open Recent > Clear Missing, running on a worker: the list's change count when it
    /// started, and the entries it found not there.
    pub clear_missing: Option<(u64, Receiver<Vec<PathBuf>>)>,
    /// That answer is the second look, made when the person confirmed: it is applied at once.
    pub clear_missing_confirming: bool,
    /// A Clear Missing worker is still running (maybe stuck on a network share): no second
    /// one starts until it is done.
    pub clear_missing_busy: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Relinks waiting for their audio (read on a worker through the import queue): for each
    /// file, the path asked for last, the session it was asked in and the file's audio version
    /// then. A result for another path, for a session no longer open, or for a file edited
    /// meanwhile (ISSUES #404) is dropped.
    pub relinks: std::collections::HashMap<u64, (PathBuf, u64, u64)>,
    /// How often Open Recent was added to: Clear Missing applies only to the list it checked.
    pub recent_gen: u64,
}

impl Default for Extras {
    fn default() -> Self {
        Extras {
            script: None,
            script_last: None,
            script_doc: crate::script_panel::ScriptDoc::new(),
            console_filter: String::new(),
            console_errors_only: false,
            console_seen: 0,
            prefs_search_rect: None,
            prefs_window_rect: None,
            prefs_shown: None,
            parked: Vec::new(),
            session_order: Vec::new(),
            seeker: None,
            play_stream: None,
            video_lead: 0.0,
            files_cols: [190.0, 60.0, 78.0, 84.0, 30.0, 40.0],
            record_ready: false,
            rec_mem: RecMemory::default(),
            video_sound: None,
            late_seen: 0,
            failed_seen: 0,
            rack_typed: None,
            build_refusal_said: false,
            live: LiveTake::default(),
            speech_job: None,
            speech_result: None,
            speech_then: 0,
            speech_queue: Default::default(),
            speech_status: String::new(),
            batch: None,
            batch_lines: vec![],
            help_query: String::new(),
            toolbar_plan: None,
            tab_drop: None,
            editor_rect: egui::Rect::NOTHING,
            video_export: None,
            test_save_path: None,
            save_note: None,
            close_also: vec![],
            prompt_up: false,
            mismatch_queue: Default::default(),
            dialog_queue: Default::default(),
            answering_close: false,

            open_requests: None,
            current_panel: None,
            synced_rack: None,
            diag_kind: 0,
            diag_found: vec![],
            diag_for: None,
            mixer_after_session: false,
            stretch_job: None,
            stretch_job_piece: None,
            stretch_parts: Vec::new(),
            stretch_gen: 0,
            stretch_playing: None,
            export_job: None,
            save_background: false,
            rack_picked: (None, Vec::new()),
            rack_rows: Vec::new(),
            rack_window_track: None,
            session_media: Default::default(),
            session_brought: Default::default(),
            append_job: None,
            fx_clipboard: Vec::new(),
            stretch_settings: None,
            stretch_source: None,
            stretch_shown: None,
            stretch_previewing: false,
            held_keys: Vec::new(),
            key_recording: None,
            key_conflict: None,
            key_filter: String::new(),
            key_set_name: String::new(),
            midi_in: None,
            midi_out: None,
            midi_out_closing: None,
            midi_lists: None,
            copied_note: None,
            media_listing: None,
            media_error: None,
            revert_job: None,
            track_eq_changed: false,
            loudness_cache: Default::default(),
            splitters: Vec::new(),
            help_topic: None,
            converter: None,
            escape_pressed: false,
            color_asked: None,
            claimed_keys: Vec::new(),
            speech_previewing: false,
            save_all: None,
            session_target: None,
            clear_missing: None,
            clear_missing_confirming: false,
            clear_missing_busy: Default::default(),
            relinks: Default::default(),
            recent_gen: 0,
        }
    }
}

/// Which input channels a track's input name means (left, right).
pub fn input_channels(name: &str) -> [usize; 2] {
    let n = name.to_ascii_lowercase();
    let nums: Vec<usize> = n
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|x| x.parse().ok())
        .filter(|v| *v >= 1)
        .collect();
    if n.starts_with("mono") {
        // "Mono In 3" (and the older "Mono: Left" / "Mono: Right")
        if n.contains("right") {
            return [1, 1];
        }
        if n.contains("left") {
            return [0, 0];
        }
        let c = nums.first().map(|v| v - 1).unwrap_or(0);
        [c, c]
    } else if n.starts_with("stereo in") {
        // "Stereo In 3/4"
        let a = nums.first().map(|v| v - 1).unwrap_or(0);
        let b = nums.get(1).map(|v| v - 1).unwrap_or(a + 1);
        [a, b]
    } else {
        [0, 1]
    }
}

/// The sound of an export: ready (a file's audio), or a session snapshot still to be mixed from
/// `a` to `b` seconds at its rate (on the export's worker; ISSUES #631).
pub enum ExportSound {
    Ready(crate::audio::AudioData),
    Mix(Box<crate::session::Mix>, u32, f64, f64),
}

impl ExportSound {
    /// The sound itself (a session's is mixed now).
    pub fn render(self) -> crate::audio::AudioData {
        match self {
            ExportSound::Ready(d) => d,
            ExportSound::Mix(mix, rate, a, b) => crate::session::mixdown(&mix, rate, a, b),
        }
    }
}

/// A Revert to Saved on its way: what it remembered when it began, and its answer.
pub struct RevertJob {
    pub start: RevertJobStart,
    pub answer: std::sync::mpsc::Receiver<Result<crate::audio::LoadedFile, String>>,
}

/// What a revert remembers when it begins (its answer comes later): the file's id, and more.
pub struct RevertJobStart {
    pub id: u64,
    /// The audio version, saved place, path, markers and save format when the revert began: if
    /// any changed while the file was read (an edit, a Save or Save As, a marker, Convert Sample
    /// Type), the result is dropped, never laid over them (ISSUES #412, #770, #771).
    pub version: u64,
    pub saved_pos: Option<usize>,
    pub path: Option<std::path::PathBuf>,
    pub markers: Vec<crate::session::Marker>,
    pub format: (u16, bool),
    /// The saved state's markers, put back with its audio.
    pub saved_markers: Option<Vec<crate::session::Marker>>,
}

/// The answer to a Media Browser folder listing: its entries (path, is a folder), or why not.
pub type MediaListing = std::sync::mpsc::Receiver<Result<Vec<(std::path::PathBuf, bool)>, String>>;

/// Speech requests that may wait while one is spoken.
const SPEECH_QUEUE_MAX: usize = 8;

pub fn hash_of(parts: &[&str]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut h);
    h.finish()
}

impl App {
    /// Run one of `EXTRA_COMMANDS`. `Ok(false)` = not one of these.
    pub fn exec_extra(&mut self, id: &str) -> Result<bool, String> {
        match id {
            "window.new_window" => {
                self.ws.layout.new_window(vec![]);
                self.status = "New window: add panels to it with its Add Panel menu".into();
            }
            "window.dock_all" => {
                let ids: Vec<u64> = self.ws.layout.windows.iter().map(|w| w.id).collect();
                for id in ids {
                    self.ws.layout.dock_window(id);
                }
            }
            "help.search" => {
                self.help_topic_open(None);
            }
            "transport.record_ready" => self.toggle_record(),
            "video.convert_color" => self.convert_video_color()?,
            "midi.test_note" => {
                let out = self.extra.midi_out.as_ref().ok_or("Choose a MIDI output first (Edit > Preferences > Audio Hardware).")?;
                if !out.send(crate::midi::note_msg(0, true, 60, 100)) {
                    return Err(format!("{} is busy: the note was not sent.", out.port));
                }
                out.send_later(crate::midi::note_msg(0, false, 60, 0), std::time::Duration::from_millis(400));
                self.status = format!("Middle C sent to {}", out.port);
            }
            "midi.rescan" => {
                // both closed and opened again: a device plugged out and back in is found again
                // (the output's port closed first; ISSUES #345, #872). A driver still hanging in
                // a send holds the port: the output opens once it lets go (ISSUES #879); a second
                // Rescan meanwhile has no output to close and keeps that wait (#880)
                if let Some(out) = self.extra.midi_out.take() {
                    self.extra.midi_out_closing = out.close();
                }
                self.open_midi();
                self.status = match self.extra.midi_out_closing {
                    Some(_) => "MIDI Out is still closing: it opens again once the device lets go.".into(),
                    None => self.midi_status(),
                };
            }
            "edit.export_shortcut_set" => {
                use crate::sysui::Ask as _;
                let name = self.current_set_name();
                let Some(p) = rfd::FileDialog::new().add_filter("AudioCraft shortcuts", &["json"]).set_file_name(format!("{name}.json")).ask_save() else {
                    return Ok(true);
                };
                self.export_shortcut_set_to(&p, &name)?;
            }
            "edit.import_shortcut_set" => {
                use crate::sysui::Ask as _;
                let Some(p) = rfd::FileDialog::new().add_filter("AudioCraft shortcuts", &["json"]).ask_file() else {
                    return Ok(true);
                };
                self.import_shortcut_set_from(&p)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    // ------------------------------------------------------------ recording

    /// The Record button: arm the transport (recording starts with Play), or punch in while
    /// playing, or stop a recording. Nothing records without a target.
    pub fn toggle_record(&mut self) {
        if self.is_recording() {
            self.stop();
            return;
        }
        if self.extra.record_ready {
            self.extra.record_ready = false;
            self.status = "Record cancelled".into();
            return;
        }
        if !self.record_target_ok() {
            return;
        }
        if self.is_playing() {
            // punch in where the playhead is
            self.begin_recording();
            return;
        }
        self.extra.record_ready = true;
        self.status = "Record ready: press Play (Space) to start recording".into();
    }

    /// The Record button blinks while recording is ready and waiting for Play.
    pub fn record_lit(&self, ctx: &egui::Context) -> bool {
        if !self.extra.record_ready {
            return false;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        (ctx.input(|i| i.time) * 2.0) as i64 % 2 == 0
    }

    /// Is there something to record onto? Explains what is missing when not.
    fn record_target_ok(&mut self) -> bool {
        match self.mode {
            Mode::Multitrack => match &self.session {
                None => {
                    self.message("No session", "Create a multitrack session first (File > New > Multitrack Session), pick an input on a track and arm it with R.");
                    false
                }
                Some(s) if !s.tracks.iter().any(|t| t.arm && t.can_record()) => {
                    self.status = "Choose an input on a track and arm it (R) to record".into();
                    self.message("Nothing to record on", "Pick an input for a track (the \u{2192} row of the track) and arm it with its R button, then press Record and Play.");
                    false
                }
                Some(_) => true,
            },
            Mode::Waveform => {
                if self.cur().is_none() {
                    self.status = "Create or open a file to record into".into();
                    self.dialog = Some(Dialog::NewFile {
                        name: "Untitled Recording".into(),
                        rate: 48000,
                        channels: 2,
                        bits: 32,
                        make_default: false,
                    });
                    false
                } else {
                    true
                }
            }
        }
    }

    /// Start capturing now at the playhead. Multitrack plays along; Waveform records in place.
    pub fn begin_recording(&mut self) -> bool {
        // punch-in (Preferences > Playback and Recording): with a time selection, recording
        // starts the pre-roll before it, keeps only the selection and stops after the post-roll
        self.punch = None;
        if self.mode == Mode::Multitrack && self.prefs.record_punch && !self.is_playing()
            && let Some((a, b)) = self
                .session
                .as_ref()
                .and_then(|s| s.selection)
                .filter(|(a, b)| b - a > 0.01)
            {
                self.punch = Some((a, b));
                let pre = self.prefs.preroll_s.clamp(0.0, 60.0) as f64;
                if let Some(s) = self.session.as_mut() {
                    s.cursor = (a - pre).max(0.0);
                }
            }
        let at = self.cursor();
        let track = if self.mode == Mode::Multitrack {
            self.session
                .as_ref()
                .and_then(|s| s.tracks.iter().position(|t| t.arm && t.can_record()))
        } else {
            None
        };
        self.reset_level_meters();
        self.extra.live = LiveTake::default();
        match self.engine.start_recording() {
            Ok(()) => {
                self.extra.live.rate = self.engine.lock().rec_rate;
                self.recording_at = Some((at, track));
                self.recording_file = if track.is_none() { self.current } else { None };
                self.status = format!("Recording from {}", self.engine.in_device_name);
                if self.mode == Mode::Multitrack && !self.is_playing() {
                    self.play();
                }
                if let Some((_, b)) = self.punch {
                    let post = self.prefs.postroll_s.clamp(0.0, 60.0) as f64;
                    let mut e = self.engine.lock();
                    e.end = b + post;
                    // a punch-in stops at the end of its post-roll, whatever the mix does
                    e.hold_end = true;
                    e.stop_after = None;
                }
                true
            }
            Err(e) => {
                self.message("Recording unavailable", &e);
                false
            }
        }
    }

    /// Copy what the input captured since last frame into the live overview (cheap: only the
    /// new samples, as min/max blocks).
    pub fn tick_live_take(&mut self) {
        let s = self.engine.lock();
        if !s.recording {
            return;
        }
        let chans = s.rec.channels();
        let avail = s.rec.frames();
        let live = &mut self.extra.live;
        live.rate = s.rec_rate;
        if live.peaks.len() != chans {
            live.peaks = vec![vec![]; chans];
        }
        while live.frames + LIVE_BLOCK <= avail {
            for c in 0..chans {
                let mm = s.rec.min_max(c, live.frames, live.frames + LIVE_BLOCK);
                live.peaks[c].push(mm);
            }
            live.frames += LIVE_BLOCK;
        }
    }

    /// Draw the growing take: a red-tinted clip from where recording began to now, with its
    /// waveform. `lane` is the clip area; channels share it top to bottom.
    pub fn draw_live_take(
        &self,
        p: &egui::Painter,
        lane: Rect,
        at: f64,
        x_of: &dyn Fn(f64) -> f32,
    ) {
        let live = &self.extra.live;
        let dur = live.duration();
        if live.peaks.is_empty() || dur <= 0.0 {
            return;
        }
        let x0 = x_of(at).max(lane.left());
        let x1 = x_of(at + dur).min(lane.right());
        if x1 <= x0 {
            return;
        }
        let r = Rect::from_min_max(pos2(x0, lane.top() + 1.0), pos2(x1, lane.bottom() - 1.0));
        p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(120, 30, 34, 150));
        p.rect_stroke(
            r,
            0.0,
            Stroke::new(1.0, Color32::from_rgb(230, 70, 70)),
            egui::StrokeKind::Inside,
        );
        let nch = live.peaks.len().max(1);
        let h = r.height() / nch as f32;
        let span_x = (x_of(at + 1.0) - x_of(at)).max(1e-6); // points per second
        // one column per screen pixel, like a recorded clip's waveform
        let ppp = p.pixels_per_point().max(0.5);
        let colw = 1.0 / ppp;
        let ax = x_of(at);
        let col = Color32::from_rgb(255, 150, 140);
        for (c, peaks) in live.peaks.iter().enumerate() {
            let mid = r.top() + h * (c as f32 + 0.5);
            let amp = h * 0.45;
            let mut shapes = Vec::new();
            let mut x = (x0 * ppp).floor() / ppp;
            while x < x1 {
                let t0 = (x - ax) as f64 / span_x as f64;
                let t1 = t0 + colw as f64 / span_x as f64;
                let b0 = ((t0.max(0.0) * live.rate as f64) as usize / LIVE_BLOCK).min(peaks.len());
                let b1 = ((t1.max(0.0) * live.rate as f64).ceil() as usize / LIVE_BLOCK + 1)
                    .min(peaks.len());
                if b0 < b1 {
                    let (lo, hi) = peaks[b0..b1]
                        .iter()
                        .fold((f32::MAX, f32::MIN), |(a, b), &(l, h)| (a.min(l), b.max(h)));
                    let y0 = mid - hi.clamp(-1.0, 1.0) * amp;
                    let y1 = (mid - lo.clamp(-1.0, 1.0) * amp).max(y0 + colw);
                    shapes.push(egui::Shape::rect_filled(
                        Rect::from_min_max(pos2(x, y0), pos2(x + colw, y1)),
                        0.0,
                        col,
                    ));
                }
                x += colw;
            }
            p.extend(shapes);
        }
        p.text(
            r.left_top() + vec2(4.0, 2.0),
            egui::Align2::LEFT_TOP,
            format!("\u{25cf} Recording  {:.1} s", dur),
            FontId::proportional(11.0),
            Color32::WHITE,
        );
    }

    /// Keep the input open while a track is armed, monitored or recording, and route the
    /// monitored tracks to the output. Runs once per frame; cheap when nothing changes.
    pub fn sync_input(&mut self) {
        if self.screenshot.is_some() {
            return;
        }
        // how many inputs the interface has (asked once), for the tracks' input menus
        self.engine.probe_input_channels();
        let recording = self.is_recording();
        let mut monitors = Vec::new();
        let mut armed = false;
        if self.mode == Mode::Multitrack
            && let Some(s) = &self.session {
                // a track muted by its group is muted for monitoring too
                let mute_solo = s.track_mute_solo();
                for (ti, t) in s.tracks.iter().enumerate() {
                    if !t.can_record() {
                        continue;
                    }
                    armed |= t.arm || t.io.monitor;
                    if t.io.monitor && !mute_solo.get(ti).is_some_and(|m| m.0) {
                        monitors.push(crate::engine::Monitor {
                            chans: input_channels(&t.io.input),
                            gain: crate::audio::undb(t.volume_db),
                            pan: t.pan,
                        });
                    }
                }
            }
        let need = recording || self.extra.record_ready || armed;
        {
            let mut s = self.engine.lock();
            if s.monitors != monitors {
                s.set_monitors(monitors);
            }
        }
        if !need || !self.engine.input_failed() {
            self.engine.set_listening(need);
        }
        if need && !recording {
            // keep the meters moving while the input is listened to
            if let Some(c) = &self.engine.ctx {
                c.request_repaint_after(std::time::Duration::from_millis(33));
            }
        }
    }

    /// The level an armed or monitored track shows: its input channels.
    pub fn track_input_level(&self, ti: usize, in_peaks: &[f32]) -> Option<[f32; 2]> {
        let t = self.session.as_ref()?.tracks.get(ti)?;
        if !(t.arm || t.io.monitor) || !t.can_record() || in_peaks.is_empty() {
            return None;
        }
        let [a, b] = input_channels(&t.io.input);
        let get = |c: usize| in_peaks.get(c).or(in_peaks.first()).copied().unwrap_or(0.0);
        Some([get(a), get(b)])
    }

    // ------------------------------------------------------------ Search Help

    /// Commands matching a query, best first (title matches before description matches).
    pub fn help_matches(q: &str) -> Vec<&'static Cmd> {
        let q = q.trim().to_lowercase();
        if q.is_empty() {
            return vec![];
        }
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut v: Vec<(u8, &'static Cmd)> = crate::commands::all()
            .filter_map(|c| {
                let title = c.title.to_lowercase();
                let doc = c.doc.to_lowercase();
                if !words
                    .iter()
                    .all(|w| title.contains(w) || doc.contains(w) || c.id.contains(w))
                {
                    return None;
                }
                let rank = if title.starts_with(&q) {
                    0
                } else if title.contains(&q) {
                    1
                } else if words.iter().all(|w| title.contains(w)) {
                    2
                } else {
                    3
                };
                Some((rank, c))
            })
            .collect();
        v.sort_by_key(|(r, c)| (*r, c.title));
        v.into_iter().map(|(_, c)| c).collect()
    }

    pub fn help_topic_open(&mut self, id: Option<&'static str>) {
        self.extra.help_topic = Some(id.unwrap_or(""));
    }

    /// The results list under the Search Help box (drawn while it has text).
    pub fn help_results_popup(&mut self, ctx: &egui::Context, anchor: Rect, focused: bool) {
        let q = self.extra.help_query.clone();
        if q.trim().is_empty() {
            return;
        }
        let id = egui::Id::unique("help_results");
        let hovering = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        if !focused && !hovering {
            return;
        }
        let hits = App::help_matches(&q);
        let mut run: Option<&'static str> = None;
        let mut topic: Option<&'static str> = None;
        let area = egui::Area::new(id)
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(
                (anchor.right() - 380.0).max(0.0),
                anchor.bottom() + 2.0,
            ))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(372.0);
                    if hits.is_empty() {
                        crate::cw::text_as(ui, format!("No help found for \u{201c}{q}\u{201d}"), crate::cw::Look::new().muted());
                    }
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            for c in hits.iter().take(40) {
                                ui.horizontal(|ui| {
                                    use craft_ui::contract::{Props as _, Show as _};
                                    let help = craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("info"))
                                        .label(format!("Help for {}", c.title))
                                        .tooltip("Read the help for this command")
                                        .size(craft_theme::ControlSize::Sm);
                                    let mut asked = false;
                                    let b = ui
                                        .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            asked = help.show(ui).clicked();
                                            crate::cw::command_row(ui, c.title, &crate::shortcuts::for_command(c.id))
                                        })
                                        .inner;
                                    if b.on_hover_text(c.doc).clicked() {
                                        run = Some(c.id);
                                    }
                                    if asked
                                    {
                                        topic = Some(c.id);
                                    }
                                });
                            }
                        });
                    ui.separator();
                    if crate::cw::small_button(ui, "Open Help window").clicked() {
                        topic = Some("");
                    }
                });
            });
        ctx.data_mut(|d| d.insert_temp(id, area.response.contains_pointer()));
        if let Some(c) = run {
            self.extra.help_query.clear();
            ctx.data_mut(|d| d.insert_temp(id, false));
            if let Err(e) = self.exec(c, ctx) {
                self.message("Cannot run command", &e);
            }
        }
        if let Some(t) = topic {
            ctx.data_mut(|d| d.insert_temp(id, false));
            self.extra.help_topic = Some(t);
        }
    }

    /// The Help window: search every command and read what it does, where it is and its shortcut.
    pub fn help_window(&mut self, ctx: &egui::Context) {
        /// The height the last drawn list row had (24 pt before one is drawn).
        fn ui_row_height(ctx: &egui::Context, key: egui::Id) -> f32 {
            ctx.data(|d| d.get_temp::<f32>(key)).filter(|h| h.is_finite() && *h > 0.0).unwrap_or(24.0)
        }
        let Some(topic) = self.extra.help_topic else {
            return;
        };
        let mut open = true;
        let mut run: Option<&'static str> = None;
        let mut pick: Option<&'static str> = None;
        crate::cw::tool_window(ctx, "AudioCraft Help", "help", &mut open, egui::vec2(640.0, 460.0), |ui| {
            ui.horizontal(|ui| {
                crate::cw::label(ui, "Search:");
                crate::cw::text_field(ui, &mut self.extra.help_query, "e.g. fade, noise, record", 300.0);
            });
            ui.separator();
            ui.columns(2, |cols| {
                let hits = if self.extra.help_query.trim().is_empty() { crate::commands::all().collect::<Vec<_>>() } else { App::help_matches(&self.extra.help_query) };
                // only the rows in view are laid out (all of them, about 400 craft buttons, took
                // most of a frame while Help was open; ISSUES #645); their height is the one the
                // last row drawn had
                let row_key = egui::Id::unique("audiocraft_help_row_height");
                let row_h = ui_row_height(cols[0].ctx(), row_key);
                egui::ScrollArea::vertical().id_salt("help_list").max_height(380.0).show_rows(&mut cols[0], row_h, hits.len(), |ui, rows| {
                    for c in hits.get(rows).unwrap_or_default() {
                        let row = crate::cw::list_row(ui, c.id == topic, c.title);
                        let h = row.rect.height();
                        if h > 0.0 {
                            ui.ctx().data_mut(|d| d.insert_temp(row_key, h));
                        }
                        if row.clicked() {
                            pick = Some(c.id);
                        }
                    }
                });
                let ui = &mut cols[1];
                match crate::commands::all().find(|c| c.id == topic) {
                    Some(c) => {
                        crate::cw::text_as(ui, c.title, crate::cw::Look::new().heading().strong().tone(craft_theme::variant::Tone::Accent));
                        if !c.shortcut.is_empty() {
                            crate::cw::text_as(ui, format!("Shortcut: {}", crate::shortcuts::for_command(c.id)), crate::cw::Look::new().tone(craft_theme::variant::Tone::Accent));
                        }
                        crate::cw::text_as(ui, format!("Command ID: {}", c.id), crate::cw::Look::new().caption().muted());
                        ui.add_space(6.0);
                        crate::cw::label(ui, c.doc);
                        ui.add_space(10.0);
                        if crate::theme::dialog_button(ui, "Run it now", true).clicked() {
                            run = Some(c.id);
                        }
                    }
                    None => {
                        crate::cw::text_as(ui, "AudioCraft Help", crate::cw::Look::new().heading().strong().tone(craft_theme::variant::Tone::Accent));
                        crate::cw::label(ui, "Pick a command on the left to read what it does. Every menu item, shortcut and panel button is a command; the Command Palette (Ctrl+Shift+P) runs them by name.");
                    }
                }
            });
        });
        if let Some(p) = pick {
            self.extra.help_topic = Some(p);
        }
        if !open {
            self.extra.help_topic = None;
        }
        if let Some(c) = run
            && let Err(e) = self.exec(c, ctx) {
                self.message("Cannot run command", &e);
            }
    }

    // ------------------------------------------------------------ Batch Processor

    pub fn batch_start(
        &mut self,
        inputs: Vec<PathBuf>,
        steps: Vec<String>,
        out_dir: PathBuf,
        suffix: String,
    ) {
        if self.extra.batch.is_some() {
            return;
        }
        let status = Arc::new(Mutex::new(
            inputs
                .iter()
                .map(|_| "Waiting".to_string())
                .collect::<Vec<_>>(),
        ));
        let (tx, rx) = mpsc::channel();
        let st = status.clone();
        let ctx = self.engine.ctx.clone();
        let refused = tx.clone();
        let started = crate::par::spawn("batch", move || {
            let msg =
                crate::commands::run_files_with(&inputs, &steps, &out_dir, &suffix, &|i, s| {
                    if let Ok(mut v) = st.lock()
                        && let Some(x) = v.get_mut(i) {
                            *x = s;
                        }
                    if let Some(c) = &ctx {
                        c.request_repaint();
                    }
                });
            let _ = tx.send(msg.unwrap_or_else(|e| format!("Cannot run the batch: {e}")));
            if let Some(c) = &ctx {
                c.request_repaint();
            }
        });
        if let Err(e) = started {
            let _ = refused.send(format!("Cannot run the batch: {e}"));
        }
        self.extra.batch = Some(BatchRun { status, done: rx });
    }

    /// Per-file status of the running (or last) batch, and the finished message.
    pub fn batch_poll(&mut self) -> Option<String> {
        let run = self.extra.batch.as_ref()?;
        if let Ok(v) = run.status.lock() {
            self.extra.batch_lines = v.clone();
        }
        match run.done.try_recv() {
            Ok(msg) => {
                if let Ok(v) = run.status.lock() {
                    self.extra.batch_lines = v.clone();
                }
                self.extra.batch = None;
                self.status = msg.lines().next().unwrap_or("").to_string();
                Some(msg)
            }
            Err(_) => None,
        }
    }

    // ------------------------------------------------------------ speech

    /// Start speaking `text` on a worker; `then` 1 = preview it, 2 = insert it as a file.
    pub fn speech_start(&mut self, text: &str, voice: &str, rate: i32, pitch: f32, then: u8) {
        let key = hash_of(&[text, voice, &rate.to_string(), &format!("{pitch:.2}")]);
        if let Some((k, d)) = &self.extra.speech_result
            && *k == key {
                let d = d.clone();
                self.speech_finish(d, then);
                return;
            }
        if let Some((running, _)) = &self.extra.speech_job {
            // the same press again changes nothing; anything else waits its turn (the same text
            // with another action then comes from the finished result at once)
            // (a press already waiting changes nothing either: a second Add of the same text
            // inserted it twice; ISSUES #756)
            let waiting = self.extra.speech_queue.iter().any(|q| q.0 == text && q.1 == voice && q.2 == rate && q.3 == pitch && q.4 == then);
            if !(*running == key && self.extra.speech_then == then) && !waiting {
                if self.extra.speech_queue.len() >= SPEECH_QUEUE_MAX {
                    self.extra.speech_queue.pop_back();
                }
                self.extra.speech_queue.push_back((text.to_string(), voice.to_string(), rate, pitch, then));
                self.extra.speech_status = "Speaking... (the next one waits)".into();
            }
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (t, v) = (text.to_string(), voice.to_string());
        let ctx = self.engine.ctx.clone();
        let refused = tx.clone();
        let started = crate::par::spawn("speech", move || {
            let _ = tx.send(crate::speech::synthesize_pitched(&t, &v, rate, pitch));
            if let Some(c) = ctx {
                c.request_repaint();
            }
        });
        if let Err(e) = started {
            let _ = refused.send(Err(format!("Could not start speaking: {e}")));
        }
        self.extra.speech_job = Some((key, rx));
        self.extra.speech_then = then;
        self.extra.speech_status = "Speaking...".into();
    }

    pub fn speech_poll(&mut self) {
        let Some((key, rx)) = &self.extra.speech_job else {
            return;
        };
        let key = *key;
        match rx.try_recv() {
            Ok(Ok(d)) => {
                self.extra.speech_job = None;
                let d = Arc::new(d);
                self.extra.speech_result = Some((key, d.clone()));
                let then = self.extra.speech_then;
                self.speech_finish(d, then);
            }
            Ok(Err(e)) => {
                self.extra.speech_job = None;
                self.extra.speech_status = e;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.extra.speech_job = None;
                self.extra.speech_status = "The speech engine stopped unexpectedly.".into();
            }
            Err(mpsc::TryRecvError::Empty) => return,
        }
        // the requests that waited, in turn (one that finishes at once lets the next go)
        while self.extra.speech_job.is_none()
            && let Some((text, voice, rate, pitch, then)) = self.extra.speech_queue.pop_front()
        {
            self.speech_start(&text, &voice, rate, pitch, then);
        }
    }

    /// Preview (1) or insert (2) generated speech. Inserting adds a new file and keeps the
    /// dialog open so more can be made.
    /// Hear generated speech on the separate preview player (like the Files panel): the
    /// transport, the playhead and the tracks are not touched.
    pub fn speech_preview_start(&mut self, d: Arc<AudioData>) {
        self.stop_preview();
        self.stop_file_preview();
        if d.frames() == 0 {
            return;
        }
        self.engine.ensure_output();
        self.engine.lock().files_preview = Some(crate::engine::FilePreview::new(d.clone(), false));
        self.extra.speech_previewing = true;
    }

    /// Whether the speech preview is still sounding (it ends by itself).
    pub fn speech_previewing(&mut self) -> bool {
        if self.extra.speech_previewing && self.engine.lock().files_preview.is_none() {
            self.extra.speech_previewing = false;
        }
        self.extra.speech_previewing
    }

    pub fn speech_preview_stop(&mut self) {
        // Stop (and closing the window) stops the previews still waiting too: they played one
        // after another afterwards (ISSUES #755); a waiting Add still adds, as it was asked
        self.extra.speech_queue.retain(|q| q.4 != 1);
        // and the preview being spoken now is kept, not played, when it is ready (ISSUES #772:
        // it played after Stop); a running Add still adds
        if self.extra.speech_job.is_some() && self.extra.speech_then == 1 {
            self.extra.speech_then = 0;
        }
        if self.extra.speech_previewing {
            self.extra.speech_previewing = false;
            self.engine.lock().files_preview = None;
        }
    }

    pub fn speech_finish(&mut self, d: Arc<AudioData>, then: u8) {
        self.extra.speech_status = format!("{:.1} s of speech ready", d.duration());
        match then {
            1 => self.speech_preview_start(d),
            2 => {
                self.stop_preview();
                let n = self.files.len() + 1;
                let keep = self.dialog.take();
                self.new_generated_file(format!("Speech {n:02}.wav"), "Generate Speech", (*d).clone());
                self.dialog = keep;
                self.extra.speech_status = format!("Added Speech {n:02}.wav to the Files panel");
            }
            _ => {}
        }
    }

    /// Decode the preview frames again, converted to Rec.709.
    pub fn convert_video_color(&mut self) -> Result<(), String> {
        let (path, quality) = match &self.video {
            crate::video::VideoState::Ready(m) => (m.path.clone(), self.prefs.video_quality),
            _ => return Err("Import a video first.".into()),
        };
        if let crate::video::VideoState::Ready(m) = &mut self.video {
            m.frames.clear();
            m.complete = false;
            m.converted = true;
        }
        self.video_tex = None;
        // the paused frame is decoded again, converted (ISSUES #784)
        if let Some(s) = &mut self.extra.seeker {
            s.forget(&path);
        }
        // only the pictures when the video's sound is open; before it has arrived (the dialog
        // opens with the clip's size) the whole import again: restarted pictures-only, its
        // sound was dropped with the replaced import and never decoded (ISSUES #695)
        // the import's sound came (by the import's own word, not by a file at the video's path:
        // after Save As or Close the sound was imported a second time; ISSUES #782), or a file
        // at its path holds it
        let sound_here = self.extra.video_sound.as_deref() == Some(path.as_path())
            || self.file_at(&path).is_some_and(|id| !self.offline.contains_key(&id));
        let opts = crate::video::ImportOpts {
            quality,
            convert_color: true,
            frames_only: sound_here,
        };
        self.video_queue
            .start(path, opts, self.engine.ctx.clone());
        self.status = "Converting the video preview to Rec.709...".into();
        Ok(())
    }
}

/// The picture range that follows a sound range: the same times in the video (it starts with
/// the session), kept within the video's length.
pub fn video_follow(a0: f64, a1: f64, video_len: f64) -> (f64, f64) {
    let len = video_len.max(0.0);
    let v0 = a0.max(0.0).min(len);
    (v0, a1.max(v0).min(len))
}

impl App {
    /// How long the sound a video export can take is: the session's or the open file's length.
    pub fn export_sound_len(&self) -> f64 {
        match self.mode {
            crate::app::Mode::Multitrack => self.session.as_ref().map(|s| s.length()).unwrap_or(0.0),
            crate::app::Mode::Waveform => self.cur().map(|f| f.data.duration()).unwrap_or(0.0),
        }
    }

    /// The sound from `a` to `b` seconds: the multitrack mixdown of that range, or that part of
    /// the open file.
    #[cfg(test)]
    pub fn export_mix_audio_range(&mut self, a: f64, b: f64) -> Option<crate::audio::AudioData> {
        self.export_sound(a, b).map(ExportSound::render)
    }

    /// What `export_mix_audio_range` would make, without making it: the file's audio there, or a
    /// snapshot of the session to mix (cheap: the clips' audio is shared, not copied), so the
    /// mixdown itself can run on a worker (ISSUES #631). None when there is no sound to export.
    pub fn export_sound(&mut self, a: f64, b: f64) -> Option<ExportSound> {
        let (a, b) = (a.max(0.0), b.max(0.0));
        if (b - a).partial_cmp(&0.0005) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        match self.mode {
            crate::app::Mode::Multitrack => {
                // never silence for clips whose media are still loading (REVIEW item 291)
                if self.media_loading().is_some() {
                    return None;
                }
                // what open plug-in windows hold is in the mix (REVIEW items 279, 286)
                let s = &self.session_for_render()?;
                crate::session::mix_room(s.rate, a, b).ok()?;
                let files = &self.files;
                let mut mix = s.snapshot(&|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()));
                mix.metronome = None;
                Some(ExportSound::Mix(Box::new(mix), s.rate, a, b))
            }
            crate::app::Mode::Waveform => {
                let d = &self.cur()?.data;
                let n = d.frames();
                let i0 = ((a * d.rate as f64).round() as usize).min(n);
                let i1 = ((b * d.rate as f64).round() as usize).min(n).max(i0);
                (i1 > i0).then(|| ExportSound::Ready(crate::audio::AudioData { rate: d.rate, ch: d.ch.iter().map(|c| c[i0..i1].to_vec()).collect() }))
            }
        }
    }

    /// File > Export > Video with Mix: opens the window that sets which part of the sound and
    /// which part of the picture go into the video. It starts on the selection when there is
    /// one, otherwise on the whole sound, with the picture following the sound.
    pub fn open_video_export(&mut self) -> Result<(), String> {
        let crate::video::VideoState::Ready(m) = &self.video else {
            return Err("Open a video first (File > Import > Video): its picture is what gets exported.".into());
        };
        let video_len = m.info.duration.max(0.0);
        // the picture is copied, so only from MP4 or MOV: said before the range is asked and the
        // mix rendered (ISSUES #697)
        let copyable = m.path.extension().is_some_and(|e| ["mp4", "mov", "m4v", "3gp"].contains(&e.to_string_lossy().to_lowercase().as_str()));
        if !copyable {
            return Err("Export Video with Mix copies the picture of an MP4 or MOV video; this video is in another container. Convert it to MP4 first (File > Convert Unsupported Files), or export the mix as audio.".into());
        }
        if self.extra.video_export.is_some() {
            return Err("A video is being exported already.".into());
        }
        let sound_len = self.export_sound_len();
        if sound_len <= 0.0 {
            return Err("There is no sound to export: open a file or add clips to the session.".into());
        }
        let sel = self.active_selection();
        let (a0, a1) = match sel {
            Some((a, b)) if b - a > 0.001 => (a.max(0.0), b.min(sound_len).max(a)),
            _ => (0.0, sound_len),
        };
        let (v0, v1) = video_follow(a0, a1, video_len);
        self.dialog = Some(crate::app::Dialog::ExportVideo { a0, a1, v0, v1, follow: true, sound_len, video_len });
        Ok(())
    }

    /// Asks where, then writes the video: the picture from `v0` to `v1` seconds of the video,
    /// with the sound from `a0` to `a1` under it from its first frame. The video is as long as
    /// its picture: a shorter sound ends in silence, a longer one is cut.
    pub fn export_video_range(&mut self, a0: f64, a1: f64, v0: f64, v1: f64) -> Result<(), String> {
        let crate::video::VideoState::Ready(m) = &self.video else {
            return Err("Open a video first (File > Import > Video): its picture is what gets exported.".into());
        };
        let src = m.path.clone();
        if self.extra.video_export.is_some() {
            return Err("A video is being exported already.".into());
        }
        if (v1 - v0).partial_cmp(&0.001) != Some(std::cmp::Ordering::Greater) {
            return Err("The picture's To must come after its From.".into());
        }
        // the sound is mixed by the export's worker: mixed here, a long session froze the window
        // before the save dialog (ISSUES #631)
        let audio = self
            .export_sound(a0, a1)
            .ok_or("There is no sound in that range: the sound's To must come after its From.")?;
        // MP4 or MOV, as the source when it is one (the picture is copied as it is)
        let ext = src
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .filter(|e| crate::video::EXPORT_EXTS.contains(&e.as_str()))
            .unwrap_or_else(|| "mp4".into());
        let stem = crate::library::stem_or(&src, "Video");
        use crate::sysui::Ask as _;
        let chosen = match self.extra.test_save_path.take() {
            Some(p) => Some(p),
            None => rfd::FileDialog::new()
                .add_filter("Video", crate::video::EXPORT_EXTS)
                .set_file_name(format!("{stem}_AudioCraft.{ext}"))
                .ask_save(),
        };
        let Some(out) = chosen else {
            return Ok(());
        };
        let typed = out.clone();
        let out = with_video_ext(out, &ext);
        // the extension added here makes the name of a file that is there already: the save
        // dialog asked about the name typed, not this one, so nothing is replaced unasked
        // (ISSUES #636)
        if out != typed && out.exists() {
            return Err(format!("{} already exists. Export again and choose it with its extension to replace it, or give another name.", out.display()));
        }
        // the same file however it is spelled (letter case, a link, an 8.3 name): the disk
        // decides (docs/PATHS-AND-RECENT.md; REVIEW item 36)
        let same_disk = matches!((crate::library::file_id(&out), crate::library::file_id(&src)), (Some(a), Some(b)) if a == b);
        if crate::library::same_file(&out, &src) || same_disk {
            return Err("Choose another name: the video being exported is read from this file.".into());
        }
        self.start_video_export(src, audio, out, v0, v1 - v0);
        Ok(())
    }

    /// Writes the video on its own thread, with a progress window and Cancel; a message says
    /// where it went when it is done.
    pub fn start_video_export(&mut self, src: std::path::PathBuf, sound: ExportSound, out: std::path::PathBuf, start: f64, len: f64) {
        use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
        let (tx, rx) = std::sync::mpsc::channel();
        let progress = std::sync::Arc::new(AtomicU32::new(0));
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let (p, c, path) = (progress.clone(), cancel.clone(), out.clone());
        let spawned = std::thread::Builder::new().name("video-export".into()).spawn(move || {
            let set = |f: f64| p.store((f.clamp(0.0, 1.0) * 10_000.0) as u32, Ordering::Relaxed);
            let audio = sound.render();
            if c.load(Ordering::Relaxed) {
                let _ = tx.send(Err(crate::audio::CANCELLED.to_string()));
                return;
            }
            let r = crate::video::mux_audio_with(&src, &audio, &path, start, len, &set, &c).map(|_| path);
            let _ = tx.send(r);
        });
        if let Err(e) = spawned {
            self.message("Video export failed", &format!("Could not start the export: {e}"));
            return;
        }
        self.status = format!("Exporting {}…", out.display());
        self.extra.video_export = Some(VideoExportJob { done: rx, path: out, progress, cancel, started: std::time::Instant::now() });
    }

    /// Each frame: the video export's progress window, and its end (where the video went, or
    /// why it could not be written).
    pub fn poll_video_export(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.extra.video_export else {
            return;
        };
        match job.done.try_recv() {
            Ok(Ok(p)) => {
                self.extra.video_export = None;
                self.status = format!("Exported {}", p.display());
                self.show_dialog(crate::app::Dialog::VideoExported(p));
                return;
            }
            Ok(Err(e)) if e == crate::audio::CANCELLED => {
                self.extra.video_export = None;
                self.status = "Video export cancelled".into();
                return;
            }
            Ok(Err(e)) => {
                self.extra.video_export = None;
                self.message("Video export failed", &e);
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.extra.video_export = None;
                self.message("Video export failed", "The export stopped before it finished.");
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
        let fraction = job.progress.load(std::sync::atomic::Ordering::Relaxed) as f32 / 10_000.0;
        let name = job.path.display().to_string();
        let secs = job.started.elapsed().as_secs_f64();
        let cancel = crate::cw::job_progress(ctx, "video_export", "Exporting Video", &name, Some(fraction), &format!("{secs:.0} s"));
        if cancel {
            job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

/// A video being written with the mix: its answer, where it goes, how far it got (0..10000)
/// and its Cancel.
pub struct VideoExportJob {
    pub done: std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>,
    pub path: std::path::PathBuf,
    pub progress: std::sync::Arc<std::sync::atomic::AtomicU32>,
    pub cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub started: std::time::Instant,
}

/// A save name typed without a video extension gets the source video's (`ext`): the decoder
/// picks the file's format by its extension, and fails without one.
pub fn with_video_ext(out: std::path::PathBuf, ext: &str) -> std::path::PathBuf {
    // only the types Export Video with Mix writes keep their name (ISSUES #697: a .webm name
    // was kept and refused only after the whole mix)
    let has = out.extension().map(|e| crate::video::EXPORT_EXTS.contains(&e.to_string_lossy().to_lowercase().as_str())).unwrap_or(false);
    if has {
        return out;
    }
    let mut s = out.into_os_string();
    s.push(".");
    s.push(ext);
    std::path::PathBuf::from(s)
}

impl App {
    /// Saves the shortcut changes and puts them to use at once.
    fn apply_keys(&mut self, cfg: crate::shortcuts::KeyConfig) {
        self.prefs.shortcut_overrides = cfg.overrides.clone();
        self.prefs.shortcut_removed = cfg.removed.clone();
        // the set in use keeps the changes made to it
        let name = self.prefs.shortcut_set.clone();
        if let Some(s) = self.prefs.shortcut_sets.iter_mut().find(|s| s.name == name) {
            s.overrides = cfg.overrides.clone();
            s.removed = cfg.removed.clone();
        }
        crate::shortcuts::configure(cfg);
        self.save_prefs();
    }

    /// Open the MIDI devices the preferences choose: MIDI In closed and opened again, the output
    /// only when its choice changed (on Windows a port opens only once). ISSUES.md #324.
    pub fn open_midi(&mut self) {
        // the output is opened again only when its choice changed: a new MIDI In choice leaves it
        // as it was (reopening the same port could find it still held; ISSUES #345); Rescan
        // closes it first (#872), and a dropped output closes its port before the new one opens
        // (and never while a closed one still holds its port: `poll_midi_closing` opens it then)
        let keep_out = self.extra.midi_out_closing.is_some() || self.extra.midi_out.as_ref().is_some_and(|o| o.port == self.prefs.midi_output);
        self.extra.midi_in = None;
        if !keep_out {
            self.extra.midi_out = None;
        }
        if crate::midi::disabled() || self.screenshot.is_some() {
            return;
        }
        if !self.prefs.midi_input.is_empty() {
            self.extra.midi_in = Some(crate::midi::MidiIn::open(&self.prefs.midi_input, self.engine.ctx.clone()));
        }
        if !keep_out {
            self.extra.midi_out = crate::midi::MidiOut::open(&self.prefs.midi_output);
        }
    }

    /// Each frame: an output Rescan left closing has let go of its port: opened again now. Until
    /// then the frame comes back every 100 ms, so an idle window reopens it too (ISSUES #880).
    pub fn poll_midi_closing(&mut self, ctx: &egui::Context) {
        let Some(ended) = &self.extra.midi_out_closing else { return };
        if matches!(ended.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        self.extra.midi_out_closing = None;
        self.open_midi();
        self.status = self.midi_status();
    }

    /// What is open, for the status line (and what could not be).
    pub fn midi_status(&self) -> String {
        let inp = match (&self.extra.midi_in, self.prefs.midi_input.as_str()) {
            (_, "") => "none".to_string(),
            (Some(m), _) if !m.ports.is_empty() => format!("{} ({} messages so far)", m.ports.join(", "), m.count.load(std::sync::atomic::Ordering::Relaxed)),
            _ => format!("{} could not be opened (another program may have it)", if self.prefs.midi_input == crate::midi::ALL_INPUTS { "no input" } else { self.prefs.midi_input.as_str() }),
        };
        let out = match (&self.extra.midi_out, self.prefs.midi_output.as_str()) {
            (_, "") => "none".to_string(),
            (Some(o), _) => o.port.clone(),
            (None, n) => format!("{n} could not be opened (another program may have it)"),
        };
        format!("MIDI In: {inp}; MIDI Out: {out}")
    }

    /// The shortcut set in use (AudioCraft's own when none is chosen).
    pub fn current_set_name(&self) -> String {
        let n = &self.prefs.shortcut_set;
        if n.is_empty() || !self.prefs.shortcut_sets.iter().any(|s| &s.name == n) {
            crate::shortcuts::DEFAULT_SET.to_string()
        } else {
            n.clone()
        }
    }

    /// Keep the shortcuts in use as set `name` and use that set from now on (ISSUES.md #323).
    pub fn save_shortcut_set(&mut self, name: &str) -> Result<(), String> {
        let name = crate::shortcuts::store_set(&mut self.prefs.shortcut_sets, name, &crate::shortcuts::config())?;
        self.prefs.shortcut_set = name.clone();
        self.save_prefs();
        self.status = format!("Shortcuts kept as \u{201c}{name}\u{201d}");
        Ok(())
    }

    /// Switch to shortcut set `name` (the default: AudioCraft's own shortcuts).
    pub fn use_shortcut_set(&mut self, name: &str) -> Result<(), String> {
        let cfg = if name == crate::shortcuts::DEFAULT_SET {
            crate::shortcuts::KeyConfig::default()
        } else {
            self.prefs.shortcut_sets.iter().find(|s| s.name == name).map(|s| s.config()).ok_or_else(|| format!("There is no shortcut set \u{201c}{name}\u{201d}."))?
        };
        self.prefs.shortcut_set = if name == crate::shortcuts::DEFAULT_SET { String::new() } else { name.to_string() };
        self.apply_keys(cfg);
        self.status = format!("Using the shortcut set \u{201c}{name}\u{201d}");
        Ok(())
    }

    /// Delete shortcut set `name`; the shortcuts in use stay as they are.
    pub fn delete_shortcut_set(&mut self, name: &str) {
        self.prefs.shortcut_sets.retain(|s| s.name != name);
        if self.prefs.shortcut_set == name {
            self.prefs.shortcut_set.clear();
        }
        self.save_prefs();
    }

    /// Write the shortcuts in use, named `name`, to `p`.
    pub fn export_shortcut_set_to(&mut self, p: &std::path::Path, name: &str) -> Result<(), String> {
        let cfg = crate::shortcuts::config();
        let set = crate::shortcuts::KeySet { name: name.to_string(), overrides: cfg.overrides, removed: cfg.removed };
        crate::audio::write_atomic(p, crate::shortcuts::export_set(&set).as_bytes()).map_err(|e| format!("Could not write {}: {e}", p.display()))?;
        self.status = format!("Shortcut set \u{201c}{name}\u{201d} written to {}", p.display());
        Ok(())
    }

    /// Read the shortcut set in `p`, keep it, and switch to it.
    pub fn import_shortcut_set_from(&mut self, p: &std::path::Path) -> Result<(), String> {
        let meta = std::fs::metadata(p).map_err(|e| format!("Could not read {}: {e}", p.display()))?;
        if meta.len() > 4 << 20 {
            return Err("That file is far too big for a shortcut set.".into());
        }
        let text = std::fs::read_to_string(p).map_err(|e| format!("Could not read {}: {e}", p.display()))?;
        let (name, left) = crate::shortcuts::import_set(&text, &mut self.prefs.shortcut_sets)?;
        self.use_shortcut_set(&name)?;
        if left > 0 {
            self.status = format!("Using the shortcut set \u{201c}{name}\u{201d} ({left} entries this AudioCraft doesn't know were left out)");
        }
        Ok(())
    }

    /// Gives command `id` the shortcut `chord` (none: no shortcut). A chord another command had
    /// is taken from it.
    pub fn set_shortcut(&mut self, id: &str, chord: Option<String>) {
        let mut cfg = crate::shortcuts::config();
        if let Some(k) = chord.as_deref().and_then(crate::shortcuts::canon) {
            if let Some((owner, _)) = crate::shortcuts::owner_of(&k).filter(|(o, _)| o != id) {
                if crate::commands::find(&owner).is_some() {
                    let rest: Vec<String> = crate::shortcuts::chords_of(&owner).into_iter().filter(|c| c != &k).collect();
                    cfg.overrides.retain(|(c, _)| c != &owner);
                    cfg.overrides.push((owner, rest));
                } else if !cfg.removed.contains(&k) {
                    cfg.removed.push(k.clone());
                }
            }
            cfg.removed.retain(|c| c != &k);
        }
        let chords: Vec<String> = chord.and_then(|c| crate::shortcuts::canon(&c)).into_iter().collect();
        cfg.overrides.retain(|(c, _)| c != id);
        cfg.overrides.push((id.to_string(), chords));
        self.apply_keys(cfg);
    }

    /// Puts command `id`'s default shortcut back (taking its chords back from any command that
    /// took them).
    pub fn reset_shortcut(&mut self, id: &str) {
        let mut cfg = crate::shortcuts::config();
        cfg.overrides.retain(|(c, _)| c != id);
        let mine = crate::shortcuts::default_chords(id);
        cfg.removed.retain(|c| !mine.contains(c));
        for (_, chords) in cfg.overrides.iter_mut() {
            chords.retain(|c| crate::shortcuts::canon(c).is_none_or(|k| !mine.contains(&k)));
        }
        self.apply_keys(cfg);
    }

    /// Every shortcut back to AudioCraft's own.
    pub fn reset_all_shortcuts(&mut self) {
        // back to AudioCraft's own set first: a named set in use was saved empty (ISSUES.md #343)
        self.prefs.shortcut_set.clear();
        self.apply_keys(crate::shortcuts::KeyConfig::default());
    }

    /// While new keys are recorded: the next key press becomes the command's shortcut (Escape
    /// stops, Backspace or Delete leaves it without one). A chord another command has waits for
    /// the person to confirm (`key_conflict`). True when a key was taken this frame.
    pub fn record_shortcut(&mut self, ctx: &egui::Context) -> bool {
        let Some(id) = self.extra.key_recording.clone() else {
            return false;
        };
        let presses: Vec<egui::Event> = ctx.input_mut(|i| {
            let mut taken = Vec::new();
            i.events.retain(|e| {
                if matches!(e, egui::Event::Key { pressed: true, .. }) {
                    taken.push(e.clone());
                    false
                } else {
                    true
                }
            });
            taken
        });
        for e in presses {
            let egui::Event::Key { key, modifiers, .. } = &e else { continue };
            let plain = !modifiers.ctrl && !modifiers.alt && !modifiers.shift && !modifiers.command;
            if *key == egui::Key::Escape && plain {
                self.extra.key_recording = None;
                return true;
            }
            if matches!(key, egui::Key::Backspace | egui::Key::Delete) && plain {
                self.extra.key_recording = None;
                self.set_shortcut(&id, None);
                return true;
            }
            let Some(chord) = crate::shortcuts::chord_of_press(&e, ctx) else { continue };
            self.extra.key_recording = None;
            match crate::shortcuts::owner_of(&chord).filter(|(o, _)| *o != id) {
                Some((owner, title)) => self.extra.key_conflict = Some((id.clone(), chord, owner, title)),
                None => self.set_shortcut(&id, Some(chord)),
            }
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_inputs_map_to_device_channels() {
        assert_eq!(input_channels("Default Stereo Input"), [0, 1]);
        assert_eq!(input_channels("Mono: Left"), [0, 0]);
        assert_eq!(input_channels("Mono: Right"), [1, 1]);
        assert_eq!(input_channels("Mono In 3"), [2, 2]);
        assert_eq!(input_channels("Stereo In 3/4"), [2, 3]);
        assert_eq!(input_channels("Stereo In 1/2"), [0, 1]);
        assert_eq!(input_channels("Stereo: USB Mic"), [0, 1]);
    }

    #[test]
    fn help_search_finds_commands_by_title_and_description() {
        let hits = App::help_matches("fade");
        assert!(!hits.is_empty());
        assert!(
            hits[0].title.to_lowercase().contains("fade"),
            "{}",
            hits[0].title
        );
        assert!(App::help_matches("").is_empty());
        assert!(App::help_matches("zzzz-no-such-thing").is_empty());
        assert!(
            App::help_matches("new window")
                .iter()
                .any(|c| c.id == "window.new_window")
        );
    }

    #[test]
    fn extra_commands_are_unique() {
        let mut ids: Vec<&str> = crate::commands::all().map(|c| c.id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(n, ids.len());
    }
}
