//! Modal dialogs and the analysis windows.

use crate::app::*;
use crate::audio::AudioData;
use crate::dsp::{self, EffectSlot, FadeCurve, NoiseColor, Wave};
use crate::session::Session;
use crate::sysui::Ask;
use crate::theme;
use craft_ui::buttons::Button;
use craft_ui::choice::Checkbox;
use craft_ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft_ui::form::{Field, FieldGroup, Help};
use craft_ui::pickers::Select;
use craft_ui::text::{NumberField, TextField};
use craft_ui_panels::dialog::DialogFrame;
use egui::{Color32, FontId, Sense, Stroke, pos2, vec2};

const RATES: [u32; 10] = [
    8000, 11025, 16000, 22050, 32000, 44100, 48000, 88200, 96000, 192000,
];

/// Sample rates offered by the New File / New Session dialogs (highest first).
const NEW_RATES: [u32; 13] = [
    192000, 176400, 96000, 88200, 64000, 48000, 44100, 32000, 22050, 16000, 11025, 8000, 6000,
];

/// The Cancel and OK buttons of a New dialog's footer (`close` and `ok` set when clicked).
fn ok_cancel_footer(ui: &mut egui::Ui, ok: &mut bool, close: &mut bool) {
    if Button::new("Cancel").show(ui).clicked() {
        *close = true;
    }
    if Button::new("OK").variant(craft_theme::variant::Variant::PRIMARY).show(ui).clicked() {
        *ok = true;
    }
}

/// After a New dialog's frame: Enter in a field (`entered`) or anywhere is OK, Escape
/// (`escaped`) closes it.
fn finish_form(ui: &egui::Ui, entered: bool, escaped: bool, ok: &mut bool, close: &mut bool) {
    if entered {
        *ok = true;
    }
    if escaped {
        *close = true;
    }
    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        *ok = true;
    }
}

/// The body of the New Audio File dialog on craft-ui: the guidelines' dialog frame with the
/// form's fields and the footer's Cancel/OK — the first dialog moved (see docs/CRAFT-LIBS.md).
/// `ok`/`close` are the shared dialog flags; Enter accepts, as the classic dialogs' does.
#[allow(clippy::too_many_arguments)] // the dialog's own fields, bound one by one
fn new_file_craft_body(
    ui: &mut egui::Ui,
    title: &str,
    canvas: Option<egui::Id>,
    ok: &mut bool,
    close: &mut bool,
    name: &mut String,
    rate: &mut u32,
    channels: &mut usize,
    bits: &mut u16,
    make_default: &mut bool,
) {
    let mut entered = false;
    let mut escaped = false;
    DialogFrame::new(title.to_owned())
        .footer(|ui, _| ok_cancel_footer(ui, ok, close))
        .show(ui, |ui, _| {
            // one group: the labels share a column, so the fields line up as in the classic dialog
            FieldGroup::new("New file settings").show(ui, |ui, _| {
            Field::new("File Name").show(ui, |ui, _| {
                let out = TextField::new("File Name", Bind::bound(name)).show(ui);
                // the name field takes the focus from the editor canvas too (a dialog opens
                // over it), but never from a field the user moved to
                if ui.memory(|m| m.focused().is_none() || m.focused() == canvas) {
                    out.response.request_focus();
                }
                entered |= out.submitted;
                // the runtime gives the focused field its Escape (it abandons the edit);
                // that escape cancels the dialog, as the classic shell's did
                escaped |= out.escaped;
            });
            let rates: Vec<Entry<u32>> =
                NEW_RATES.iter().map(|r| Entry::new(*r, format!("{r} Hz"))).collect();
            Field::new("Sample Rate").show(ui, |ui, _| {
                Select::new("Sample Rate", Bind::bound(rate), &rates).show(ui);
            });
            let custom = !matches!(*channels, 1 | 2 | 6);
            let mut chans: Vec<Entry<usize>> =
                vec![Entry::new(1, "Mono"), Entry::new(2, "Stereo"), Entry::new(6, "5.1")];
            if custom {
                chans.push(Entry::new(*channels, format!("{channels} channels")));
                if *channels != 4 {
                    chans.push(Entry::new(4, "Custom…"));
                }
            } else {
                chans.push(Entry::new(4, "Custom…"));
            }
            Field::new("Channels").show(ui, |ui, _| {
                Select::new("Channels", Bind::bound(channels), &chans).show(ui);
                if custom {
                    // a scrub holds though the count is whole (see `cw::held`)
                    let key = egui::Id::unique(("ac_custom_channels", ui.next_auto_id()));
                    let (n, ()) = crate::cw::held_opt(ui, key, *channels as f64, |ui, n| {
                        NumberField::new("Custom channels", Bind::bound(n)).show(ui);
                    });
                    if let Some(v) = n {
                        *channels = crate::audio::fit(v.round(), 1.0, 32.0) as usize;
                    }
                }
            });
            let depths = bit_depths();
            Field::new("Bit Depth").show(ui, |ui, _| {
                Select::new("Bit Depth", Bind::bound(bits), &depths).show(ui);
            });
            });
            let _ = Checkbox::new(Bind::bound(make_default))
                .label("Make this the default path")
                .show(ui);
        });
    finish_form(ui, entered, escaped, ok, close);
}

/// The footer of a craft form dialog: the cancel button (when there is one) and the primary
/// action, in the guidelines' order.
pub(crate) struct Footer<'a> {
    cancel: Option<&'a str>,
    action: Option<&'a str>,
    /// Whether the action can be pressed now (Apply needs a noise print first, say).
    enabled: bool,
}

impl<'a> Footer<'a> {
    pub(crate) fn ok_cancel(action: &'a str) -> Self {
        Footer { cancel: Some("Cancel"), action: Some(action), enabled: true }
    }

    /// A cancel button labelled `cancel` and the action `action`.
    pub(crate) fn pair(cancel: &'a str, action: &'a str) -> Self {
        Footer { cancel: Some(cancel), action: Some(action), enabled: true }
    }

    /// One button that only closes (Close, or OK on a message): it reports as the action.
    fn only(action: &'a str) -> Self {
        Footer { cancel: None, action: Some(action), enabled: true }
    }

    /// Only a cancel button: the dialog's choices are buttons in its body.
    fn cancel_only() -> Self {
        Footer { cancel: Some("Cancel"), action: None, enabled: true }
    }

    fn enabled(mut self, on: bool) -> Self {
        self.enabled = on;
        self
    }
}

/// A craft form dialog: the guidelines' dialog frame titled `title`, `body`'s fields in one
/// shared label column, and the footer. The footer's action sets `ok`, its cancel `close`.
/// Every dialog that moved to craft-ui draws through this (see docs/CRAFT-UI-TODO.md).
pub(crate) fn craft_form(
    ui: &mut egui::Ui,
    title: &str,
    footer: Footer<'_>,
    ok: &mut bool,
    close: &mut bool,
    mut body: impl FnMut(&mut egui::Ui),
) {
    // craft containers run their body more than once a pass (measure, then paint)
    DialogFrame::new(title.to_owned())
        .footer(|ui, _| {
            if let Some(c) = footer.cancel
                && Button::new(c.to_owned()).show(ui).clicked() {
                    *close = true;
                }
            if let Some(a) = footer.action {
                let b = Button::new(a.to_owned()).variant(craft_theme::variant::Variant::PRIMARY).enabled(footer.enabled);
                if b.show(ui).clicked() && footer.enabled {
                    *ok = true;
                }
            }
        })
        .show(ui, |ui, _| {
            FieldGroup::new(title.to_owned()).show(ui, |ui, _| body(ui));
        });
}

/// What the Export Video with Mix window says about its ranges: (a warning?, the line).
pub(crate) fn video_export_notes(a0: f64, a1: f64, v0: f64, v1: f64) -> Vec<(bool, String)> {
    let (sound, picture) = (a1 - a0, v1 - v0);
    let mut out = vec![];
    if sound <= 0.001 {
        out.push((true, "The sound's To must come after its From.".to_string()));
    }
    if picture <= 0.001 {
        out.push((true, "The picture's To must come after its From.".to_string()));
    }
    if !out.is_empty() {
        return out;
    }
    out.push((false, format!("The video will be {} long.", crate::audio::fmt_time(picture))));
    if sound < picture - 0.01 {
        out.push((true, format!("The sound is {} shorter than the picture: the end is silent.", crate::audio::fmt_time(picture - sound))));
    } else if sound > picture + 0.01 {
        out.push((true, format!("The sound is {} longer than the picture: its end is cut.", crate::audio::fmt_time(sound - picture))));
    }
    if v0 > 0.0005 {
        out.push((false, "The picture is encoded again so it starts on the exact frame (slower than copying it).".to_string()));
    }
    out
}

/// A line in a tone's colour (a warning, a done state) in a craft form.
pub(crate) fn craft_status(ui: &mut egui::Ui, tone: craft_theme::variant::Tone, text: impl Into<String>) {
    craft_ui::display::Text::new(text.into()).tone(tone).show(ui);
}

/// A segmented choice in a labelled row.
fn craft_choice<T: Clone + PartialEq + Send + Sync + 'static>(ui: &mut egui::Ui, label: &str, value: &mut T, entries: &[Entry<T>]) {
    Field::new(label.to_owned()).show(ui, |ui, _| {
        craft_ui::choice::Segmented::new(label.to_owned(), Bind::bound(&mut *value), entries).show(ui);
    });
}

/// The Preview toggle of the dialogs that play what OK would make: true when it was pressed.
fn craft_preview_button(ui: &mut egui::Ui, previewing: bool) -> bool {
    let label = if previewing { "Stop Preview" } else { "Preview" };
    Button::new(label).show(ui).clicked()
}

/// A muted line of explanation in a craft form.
pub(crate) fn craft_note(ui: &mut egui::Ui, text: impl Into<String>) {
    craft_ui::display::Text::new(text.into()).shade(craft_ui::display::Shade::Muted).show(ui);
}

/// The bit depths a new file or a conversion offers.
fn bit_depths() -> [Entry<u16>; 4] {
    [Entry::new(8u16, "8"), Entry::new(16u16, "16"), Entry::new(24u16, "24"), Entry::new(32u16, "32 (float)")]
}

/// A dialog asking for a name: an optional `note` (what is named), the Name field, OK and
/// Cancel; Enter in the field is OK, Escape Cancel.
fn name_form(ui: &mut egui::Ui, title: &str, note: Option<&str>, name: &mut String, canvas: Option<egui::Id>, ok: &mut bool, close: &mut bool) {
    let mut keys = (false, false);
    craft_form(ui, title, Footer::ok_cancel("OK"), ok, close, |ui| {
        if let Some(note) = note {
            craft_note(ui, note);
        }
        keys = craft_name_field(ui, "Name", name, canvas);
    });
    *ok |= keys.0;
    *close |= keys.1;
}

/// A labelled text field that takes the focus when the dialog opens (from nothing or the editor
/// canvas). Returns (Enter pressed in it, Escape pressed in it).
fn craft_name_field(ui: &mut egui::Ui, label: &str, value: &mut String, canvas: Option<egui::Id>) -> (bool, bool) {
    let mut out = (false, false);
    Field::new(label.to_owned()).show(ui, |ui, _| {
        let r = TextField::new(label.to_owned(), Bind::bound(value)).show(ui);
        if ui.memory(|m| m.focused().is_none() || m.focused() == canvas) {
            r.response.request_focus();
        }
        out = (r.submitted, r.escaped);
    });
    out
}

/// A labelled slider with its number field (and unit) on one row, over an f32 setting.
fn craft_slider(ui: &mut egui::Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f64>, unit: &str, log: bool) {
    // a drag keeps the value the slider set, whatever the dialog makes of it (it rounds the
    // pitch to 0.1 semitone, the speaking rate to whole steps): handed back a rounded value,
    // the slider let go of the drag
    let key = egui::Id::unique(("ac_craft_slider_steady", label, ui.next_auto_id()));
    let fed = crate::cw::steady_value(ui, key, *v as f64);
    // the value at a place of its own (two sliders' locals shared an address, so craft-ui took
    // them for one value and laid each frame of a drag out twice)
    let (x, ()) = crate::cw::in_place(key, fed, |x| {
        Field::new(label.to_owned()).show(ui, |ui, _| {
            let mut s = craft_ui::form::SliderField::new(label.to_owned(), Bind::bound(&mut *x), range.clone())
                .layout(craft_ui::form::SliderFieldLayout::Inline);
            if !unit.is_empty() {
                s = s.unit(unit.to_owned());
            }
            if log {
                s = s.scale(craft_ui::value_drag::SliderScale::Log);
            }
            let done = s.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
        });
    });
    crate::cw::keep_steady(ui, key, fed, x);
    if x.is_finite() && x != fed {
        *v = x as f32;
    }
}

/// The dialogs drawn with craft-ui (in a bare carrier window); the rest keep the classic shell.
fn is_craft_dialog(d: &Dialog) -> bool {
    matches!(
        d,
        Dialog::NewFile { .. }
            | Dialog::NewSession { .. }
            | Dialog::NewWorkspace { .. }
            | Dialog::RenameMarker { .. }
            | Dialog::RenameTrack { .. }
            | Dialog::Gain { .. }
            | Dialog::Normalize { .. }
            | Dialog::Loudness { .. }
            | Dialog::InsertSilence { .. }
            | Dialog::Convert { .. }
            | Dialog::InterpretSampleRate { .. }
            | Dialog::DeleteSilence { .. }
            | Dialog::MarkAudio { .. }
            | Dialog::PitchBender { .. }
            | Dialog::ClickPop { .. }
            | Dialog::ConfirmReplace { .. }
            | Dialog::ConfirmReplaceSession { .. }
            | Dialog::DeleteGroup { .. }
            | Dialog::ScriptName { .. }
            | Dialog::ScriptDelete { .. }
            | Dialog::ScriptDiscard { .. }
            | Dialog::RecentUnopened { .. }
            | Dialog::ClearMissing { .. }
            | Dialog::Message(..)
            | Dialog::Fade { .. }
            | Dialog::Tone { .. }
            | Dialog::Noise { .. }
            | Dialog::Dtmf { .. }
            | Dialog::Speed { .. }
            | Dialog::ExportVideo { .. }
            | Dialog::VideoExported(_)
            | Dialog::NoiseReduction { .. }
            | Dialog::SoundRemover { .. }
            | Dialog::FrequencySplit { .. }
            | Dialog::Envelope { .. }
            | Dialog::RateMismatch { .. }
            | Dialog::TrackColor { .. }
            | Dialog::EditWorkspaces
            | Dialog::ColorSpace { .. }
            | Dialog::About
            | Dialog::Shortcuts
            | Dialog::Effect { .. }
            | Dialog::Doppler(..)
            | Dialog::Export(..)
            | Dialog::PluginManager
            | Dialog::Speech { .. }
            | Dialog::Batch { .. }
    )
}

/// The values the New Multitrack Session dialog edits, bound to the craft form.
pub(crate) struct SessionForm<'a> {
    pub name: &'a mut String,
    pub folder: &'a mut String,
    pub tracks: &'a mut usize,
    pub rate: &'a mut u32,
    pub bits: &'a mut u16,
    pub mix: &'a mut u8,
    pub make_default: &'a mut bool,
}

/// The body of the New Multitrack Session dialog on craft-ui, the pair of the New Audio File
/// dialog: the same frame, side labels and footer, with the classic dialog's rows in its order
/// (name, folder with Browse, template, tracks, rate, bit depth, mix, default path).
fn new_session_craft_body(
    ui: &mut egui::Ui,
    title: &str,
    canvas: Option<egui::Id>,
    ok: &mut bool,
    close: &mut bool,
    f: SessionForm<'_>,
) {
    let mut entered = false;
    let mut escaped = false;
    DialogFrame::new(title.to_owned())
        .footer(|ui, _| ok_cancel_footer(ui, ok, close))
        .show(ui, |ui, _| {
            FieldGroup::new("New session settings").show(ui, |ui, _| {
            Field::new("Session Name").show(ui, |ui, _| {
                let out = TextField::new("Session Name", Bind::bound(f.name)).show(ui);
                if ui.memory(|m| m.focused().is_none() || m.focused() == canvas) {
                    out.response.request_focus();
                }
                entered |= out.submitted;
                escaped |= out.escaped;
            });
            Field::new("Folder Location").show(ui, |ui, _| {
                ui.horizontal(|ui| {
                    let out = TextField::new("Folder Location", Bind::bound(f.folder))
                        .width_chars(21)
                        .show(ui);
                    entered |= out.submitted;
                    escaped |= out.escaped;
                    if Button::new("Browse…").show(ui).clicked()
                        && let Some(p) = rfd::FileDialog::new().set_directory(f.folder.as_str()).ask_folder() {
                            *f.folder = p.display().to_string();
                        }
                });
            });
            // templates are not stored yet: the one choice is None, as in the classic dialog
            let mut template = 0u8;
            let templates = [Entry::new(0u8, "None")];
            Field::new("Template").show(ui, |ui, _| {
                Select::new("Template", Bind::bound(&mut template), &templates).show(ui);
            });
            Field::new("Number of Tracks")
                .help(Help::Text("You can add more later".into()))
                .show(ui, |ui, _| {
                    let key = egui::Id::unique(("ac_new_session_tracks", ui.next_auto_id()));
                    let (n, out) = crate::cw::held_opt(ui, key, *f.tracks as f64, |ui, n| {
                        NumberField::new("Number of Tracks", Bind::bound(n))
                            .range(1.0..=64.0)
                            .show(ui)
                    });
                    escaped |= out.escaped;
                    if let Some(v) = n {
                        *f.tracks = crate::audio::fit(v.round(), 1.0, 64.0) as usize;
                    }
                });
            let rates: Vec<Entry<u32>> =
                NEW_RATES.iter().map(|r| Entry::new(*r, format!("{r} Hz"))).collect();
            Field::new("Sample Rate").show(ui, |ui, _| {
                Select::new("Sample Rate", Bind::bound(f.rate), &rates).show(ui);
            });
            let depths = [
                Entry::new(32u16, "32 (float)"),
                Entry::new(24u16, "24"),
                Entry::new(16u16, "16"),
            ];
            Field::new("Bit Depth").show(ui, |ui, _| {
                Select::new("Bit Depth", Bind::bound(f.bits), &depths).show(ui);
            });
            let mixes = [Entry::new(0u8, "Mono"), Entry::new(1u8, "Stereo"), Entry::new(2u8, "5.1")];
            Field::new("Mix").show(ui, |ui, _| {
                Select::new("Mix", Bind::bound(f.mix), &mixes).show(ui);
            });
            });
            let _ = Checkbox::new(Bind::bound(f.make_default))
                .label("Make this the default path")
                .show(ui);
        });
    finish_form(ui, entered, escaped, ok, close);
}

/// Where new sessions go unless the person picks another folder.
pub fn default_session_folder() -> String {
    if cfg!(test) {
        return std::env::temp_dir()
            .join(format!("audiocraft-test-docs-{}", std::process::id()))
            .join("AudioCraft")
            .display()
            .to_string();
    }
    let base = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Documents")
        .join("AudioCraft")
        .display()
        .to_string()
}

/// Turn a typed session name into a safe folder and file name. Windows forbids these characters
/// in paths; replacing them keeps a typo from turning into a confusing file error.
pub fn session_name_stem(name: &str) -> Option<String> {
    let stem: String = name
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let stem = stem.trim().trim_matches('.').trim();
    if stem.is_empty() {
        None
    } else {
        Some(stem.to_string())
    }
}

/// The starting values of the New Multitrack Session dialog (a pure function so it can be tested).
/// The reference dialog opens with 48 kHz / 24-bit / Stereo / six tracks.
pub fn new_session_dialog(rate: u32) -> Dialog {
    Dialog::NewSession {
        name: "Untitled Session 1".to_string(),
        rate,
        tracks: 6,
        folder: default_session_folder(),
        bits: 24,
        mix: 1,
        make_default: false,
    }
}

/// The dialog a click on the Waveform / Multitrack button should show. An empty project
/// asks for the details of the new file or session; a real (new or opened) project just
/// switches views. Kept pure so the rule can be regression-tested without a window.
pub fn dialog_for_mode(
    mode: crate::app::Mode,
    rate: u32,
    has_current_file: bool,
    has_session: bool,
    file_count: usize,
) -> Option<Dialog> {
    match mode {
        crate::app::Mode::Multitrack if !has_session => Some(new_session_dialog(rate)),
        crate::app::Mode::Waveform if !has_current_file && !has_session => Some(Dialog::NewFile {
            name: format!("Untitled {}", file_count + 1),
            rate,
            channels: 2,
            bits: 32,
            make_default: false,
        }),
        _ => None,
    }
}

/// Folder a new session is saved in, and the .sesx file inside it.
pub fn session_paths(folder: &str, name: &str) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let stem = session_name_stem(name)?;
    let base = folder.trim();
    let dir = if base.is_empty() {
        std::path::PathBuf::from(&stem)
    } else {
        std::path::Path::new(base).join(&stem)
    };
    Some((dir.clone(), dir.join(format!("{stem}.sesx"))))
}

/// Stretch and Pitch on frames a..b: `ratio` is the tempo (1/stretch), `semis` the pitch shift.
/// Mode 0 resamples (length and pitch change together); otherwise each is done on its own.
pub fn stretch_and_pitch(
    d: &AudioData,
    a: usize,
    b: usize,
    ratio: f64,
    semis: f64,
    mode: u8,
) -> AudioData {
    if mode == 0 {
        if (ratio - 1.0).abs() < 1e-6 {
            d.clone()
        } else {
            dsp::change_speed(d, a, b, ratio)
        }
    } else {
        let mut out = if (ratio - 1.0).abs() > 1e-6 {
            dsp::stretch_range(d, a, b, 1.0 / ratio)
        } else {
            d.clone()
        };
        if semis.abs() > 1e-3 {
            let nb = (a + ((b - a) as f64 / ratio).round() as usize).min(out.frames());
            out = dsp::pitch_range(&out, a, nb, semis);
        }
        out
    }
}

/// A rendered piece of Stretch and Pitch's preview: the stretched sound of the file from
/// `start` (seconds), a second of it holding `tempo` seconds of the file.
#[derive(Clone)]
pub struct StretchPart {
    /// Which piece (`n` covers `n·PIECE .. (n+1)·PIECE` of the file, with `OVERLAP` either side;
    /// -1 the selection).
    pub piece: i64,
    pub start: f64,
    pub tempo: f64,
    pub data: std::sync::Arc<AudioData>,
    /// The settings it was rendered with (`StretchPart`s of older settings are let go).
    pub version: u64,
}

impl StretchPart {
    /// The stretch of the file it holds (seconds).
    pub fn span(&self) -> (f64, f64) {
        (self.start, self.start + self.data.duration() * self.tempo)
    }
}

/// The length of a preview piece (seconds of the file), and how far each piece reaches into
/// its neighbours, so playback moves from one to the next while both hold the sound.
const PIECE: f64 = 20.0;
const OVERLAP: f64 = 2.0;
/// Pieces kept around the playhead: this many behind it and ahead of it.
const KEEP_BEHIND: i64 = 4;
const KEEP_AHEAD: i64 = 5;

/// Whether the export's file exists, asked of the disk only when the path changes or every
/// two seconds: asked twice each frame, a folder on a share that doesn't answer froze the
/// window (ISSUES #634).
fn export_path_exists(path: &std::path::Path) -> bool {
    use std::cell::RefCell;
    thread_local! {
        static SEEN: RefCell<Option<(std::path::PathBuf, std::time::Instant, bool)>> = const { RefCell::new(None) };
    }
    SEEN.with(|s| {
        let mut s = s.borrow_mut();
        if let Some((p, at, e)) = s.as_ref()
            && p == path
            && at.elapsed() < std::time::Duration::from_secs(2)
        {
            return *e;
        }
        let e = path.exists();
        *s = Some((path.to_path_buf(), std::time::Instant::now(), e));
        e
    })
}

impl App {
    /// Stretch and Pitch's preview follows the dialog live: each change (also while a slider is
    /// still moving) renders again in the background, first the piece playing, then the
    /// pieces around it both ways; the pieces already made are kept until the settings change,
    /// so going back or forward through the file plays at once.
    pub fn request_stretch_preview(&mut self, ratio: f32, semis: f32, mode: u8) {
        if self.extra.stretch_settings != Some((ratio, semis, mode)) {
            // new settings: the pieces made so far no longer hold this sound (the playing one
            // plays on until its new version is ready)
            self.extra.stretch_settings = Some((ratio, semis, mode));
            self.extra.stretch_gen += 1;
            self.extra.stretch_parts.clear();
        }
        self.extra.stretch_previewing = true;
        self.stretch_schedule();
    }

    /// The file time the preview is about now: what the stretched sound plays, else where the
    /// file plays, else the playhead.
    fn stretch_target(&self) -> f64 {
        if let Some(t) = self.stretch_src_time() {
            return t;
        }
        if self.is_playing() && self.preview_audio.is_none() {
            return self.engine.lock().pos;
        }
        self.cur().map(|f| f.cursor).unwrap_or(0.0)
    }

    /// The selection the preview loops, if there is one.
    fn stretch_selection(&self) -> Option<(f64, f64)> {
        self.cur().and_then(|f| f.selection).filter(|(a, b)| b > a)
    }

    /// The stretch of the file piece `n` renders (seconds): the selection for -1.
    fn stretch_piece_range(&self, n: i64) -> Option<(f64, f64)> {
        let dur = self.cur()?.data.duration();
        let (a, b) = if n < 0 {
            self.stretch_selection()?
        } else {
            ((n as f64 * PIECE - OVERLAP).max(0.0), ((n + 1) as f64 * PIECE + OVERLAP).min(dur))
        };
        (b > a).then_some((a, b))
    }

    /// The pieces wanted now, most needed first: the selection; or the piece playing, the next,
    /// the one before, and further out both ways.
    fn stretch_wanted(&self) -> Vec<i64> {
        if self.stretch_selection().is_some() {
            return vec![-1];
        }
        let Some(f) = self.cur() else { return vec![] };
        let last = (f.data.duration() / PIECE).floor() as i64;
        let here = ((self.stretch_target() / PIECE).floor() as i64).clamp(0, last.max(0));
        let mut v = vec![here];
        for k in 1..=KEEP_AHEAD.max(KEEP_BEHIND) {
            if k <= KEEP_AHEAD && here + k <= last {
                v.push(here + k);
            }
            if k <= KEEP_BEHIND && here - k >= 0 {
                v.push(here - k);
            }
        }
        v
    }

    /// Start rendering the most needed piece not made yet (one at a time), and let go of the
    /// pieces far from the playhead.
    fn stretch_schedule(&mut self) {
        if !self.extra.stretch_previewing {
            return;
        }
        // the sound the pieces hold changed (another file, an edit, a new selection): they
        // are let go, as for new settings
        let source = self.cur().map(|f| (f.id, f.version, self.stretch_selection()));
        if self.extra.stretch_source != source {
            if self.extra.stretch_source.is_some() {
                self.extra.stretch_gen += 1;
                self.extra.stretch_parts.clear();
            }
            self.extra.stretch_source = source;
        }
        let wanted = self.stretch_wanted();
        let version = self.extra.stretch_gen;
        self.extra.stretch_parts.retain(|p| p.version == version && wanted.contains(&p.piece));
        if self.extra.stretch_job.is_some() {
            return;
        }
        let Some((ratio, semis, mode)) = self.extra.stretch_settings else { return };
        let Some(n) = wanted.into_iter().find(|n| !self.extra.stretch_parts.iter().any(|p| p.piece == *n)) else { return };
        let Some((a, b)) = self.stretch_piece_range(n) else { return };
        let Some(f) = self.cur() else { return };
        let r = f.data.rate as f64;
        let (i0, i1) = ((a * r) as usize, ((b * r) as usize).min(f.data.frames()));
        if i1 <= i0 {
            return;
        }
        let seg = f.data.slice(i0, i1);
        let start = i0 as f64 / r;
        let tempo = ratio.max(0.01) as f64;
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = std::thread::Builder::new().name("stretch-preview".into()).spawn(move || {
            let len = seg.frames();
            let data = std::sync::Arc::new(stretch_and_pitch(&seg, 0, len, ratio as f64, semis as f64, mode));
            let _ = tx.send(StretchPart { piece: n, start, tempo, data, version });
        });
        self.extra.stretch_job = Some(rx);
        self.extra.stretch_job_piece = Some(n);
    }

    /// Each frame while the dialog is open: takes a finished piece, plays the piece the
    /// playhead is in (moving to the next one at the seam), and renders the next piece wanted.
    pub fn poll_stretch_preview(&mut self) {
        if let Some(rx) = &self.extra.stretch_job {
            match rx.try_recv() {
                Ok(part) => {
                    self.extra.stretch_job = None;
                    self.extra.stretch_job_piece = None;
                    if part.version == self.extra.stretch_gen && self.extra.stretch_previewing {
                        self.extra.stretch_parts.retain(|p| p.piece != part.piece);
                        self.extra.stretch_parts.push(part);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.extra.stretch_job = None;
                    self.extra.stretch_job_piece = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        self.stretch_follow();
        self.stretch_schedule();
    }

    /// The rendered piece to play at file time `t`: the one whose own stretch holds it (so
    /// playback moves on at the seams), else any piece holding it.
    fn stretch_part_at(&self, t: f64) -> Option<StretchPart> {
        let version = self.extra.stretch_gen;
        let parts = self.extra.stretch_parts.iter().filter(|p| p.version == version);
        let own = |p: &&StretchPart| {
            p.piece < 0 || (t >= p.piece as f64 * PIECE && t < (p.piece + 1) as f64 * PIECE)
        };
        let holds = |p: &&StretchPart| {
            let (a, b) = p.span();
            t >= a && t < b - 0.05
        };
        parts.clone().find(|p| own(p) && holds(p)).or_else(|| parts.clone().find(holds)).cloned()
    }

    /// While the preview plays: the piece for the point heard now plays (a new version after a
    /// settings change, the next piece at a seam); where no piece is ready yet, the original
    /// plays from that point until one is.
    fn stretch_follow(&mut self) {
        if !self.extra.stretch_previewing || !self.is_playing() {
            return;
        }
        let t = self.stretch_target();
        let playing = self.preview_audio.clone();
        match self.stretch_part_at(t) {
            Some(part) => {
                let same = playing.as_ref().is_some_and(|d| std::sync::Arc::ptr_eq(d, &part.data));
                if !same {
                    self.swap_stretch(&part, t);
                }
            }
            None => {
                // nothing rendered here: the stretched sound playing runs out (or holds another
                // version of the sound): the original takes over at this point
                let (a, b) = self.stretch_span().unwrap_or((0.0, 0.0));
                let stale = self.preview_audio.is_some()
                    && (t >= b - 0.1 || t < a || !self.extra.stretch_parts.iter().any(|p| playing.as_ref().is_some_and(|d| std::sync::Arc::ptr_eq(d, &p.data))));
                if stale && self.extra.stretch_parts.is_empty() && t < b - 0.1 && t >= a {
                    // new settings, nothing of them ready: the old version plays on meanwhile
                    return;
                }
                if stale {
                    self.play_original_at(t);
                }
            }
        }
    }

    /// The original file plays from `t` (the preview waits for its stretched sound there).
    fn play_original_at(&mut self, t: f64) {
        self.preview_audio = None;
        self.extra.stretch_playing = None;
        self.extra.stretch_shown = None;
        if let Some(f) = self.cur() {
            let data = f.data.clone();
            {
                let mut s = self.engine.lock();
                s.source = crate::engine::Source::File(data.clone());
                s.prepare_chains();
            }
            let len = data.duration();
            self.engine.flush_effects_then(|s| {
                s.pos = t.clamp(0.0, len);
                s.end = len;
                s.loop_start = 0.0;
                s.looping = false;
                s.playing = true;
            });
        }
    }

    /// The file time (seconds) of what the stretched preview plays now, while it plays.
    pub fn stretch_src_time(&self) -> Option<f64> {
        let (start, tempo) = self.extra.stretch_playing?;
        let data = self.preview_audio.as_ref()?;
        let pos = self.engine.lock().pos.clamp(0.0, data.duration());
        Some(start + pos * tempo)
    }

    /// The stretch of the file the playing preview holds (file seconds).
    fn stretch_span(&self) -> Option<(f64, f64)> {
        let (start, tempo) = self.extra.stretch_playing?;
        let data = self.preview_audio.as_ref()?;
        Some((start, start + data.duration() * tempo))
    }

    /// The person moved the playhead (a click, a scrub) to file time `t` while the stretched
    /// sound plays: a piece already rendered there plays at once, backwards as forwards;
    /// elsewhere the original plays from there until that piece is rendered (it renders first).
    pub fn stretch_seek(&mut self, t: f64) {
        if !self.is_playing() {
            return;
        }
        self.extra.stretch_shown = Some(t);
        self.play_origin = t;
        match self.stretch_part_at(t) {
            Some(part) => {
                self.swap_stretch(&part, t);
                self.engine.flush_effects();
            }
            None => self.play_original_at(t),
        }
        self.extra.stretch_shown = Some(t);
        self.stretch_schedule();
    }

    /// Plays piece `part` from the point of it that holds file time `t`.
    fn swap_stretch(&mut self, part: &StretchPart, t: f64) {
        let at = ((t - part.start).max(0.0) / part.tempo.max(1e-6)).min(part.data.duration());
        // a selection loops as playing it does; otherwise the next piece takes over in time
        let looping = part.piece < 0;
        self.engine.ensure_output();
        {
            let mut s = self.engine.lock();
            s.source = crate::engine::Source::File(part.data.clone());
            s.prepare_chains();
            s.end = part.data.duration();
            s.pos = at;
            s.loop_start = 0.0;
            s.looping = looping;
            s.playing = true;
        }
        self.preview_audio = Some(part.data.clone());
        self.extra.stretch_playing = Some((part.start, part.tempo));
        self.extra.stretch_shown = None;
    }

    /// Plays `data` as the preview; a preview already playing goes on at the same share of
    /// its length.
    fn swap_preview(&mut self, data: std::sync::Arc<AudioData>) {
        if self.preview_audio.is_none() {
            self.play_preview(data, true);
            return;
        }
        {
            let mut s = self.engine.lock();
            let frac = if s.end > 0.0 { (s.pos / s.end).clamp(0.0, 1.0) } else { 0.0 };
            s.source = crate::engine::Source::File(data.clone());
            s.prepare_chains();
            s.end = data.duration();
            s.pos = frac * s.end;
            s.loop_start = 0.0;
            s.looping = true;
            s.playing = true;
        }
        self.preview_audio = Some(data);
    }

    /// Play rendered audio instead of the file (dialog previews); `stop_preview` ends it.
    pub fn play_preview(&mut self, data: std::sync::Arc<AudioData>, looping: bool) {
        if self.preview_audio.is_none() {
            self.stop();
        }
        self.engine.ensure_output();
        self.reset_level_meters();
        {
            let mut s = self.engine.lock();
            s.source = crate::engine::Source::File(data.clone());
            s.prepare_chains();
            s.pos = 0.0;
            s.end = data.duration();
            s.loop_start = 0.0;
            s.looping = looping;
            s.playing = true;
        }
        self.preview_audio = Some(data);
    }

    /// The Export Audio File / Export Multitrack Mixdown dialog on craft-ui. Returns true when
    /// OK was pressed (the caller writes the file).
    fn export_craft(&mut self, ui: &mut egui::Ui, title: &str, o: &mut crate::export::ExportOpts, close: &mut bool) -> bool {
        use crate::export::{FORMATS, RATES, SAMPLE_TYPES};
        let mut go = false;
        let mut browse = false;
        let secs = self.export_seconds(o.src);
        craft_form(ui, title, Footer::ok_cancel("OK"), &mut go, close, |ui| {
            Field::new("File Name").show(ui, |ui, _| {
                TextField::new("File Name", Bind::bound(&mut o.name)).width_chars(30).show(ui);
            });
            Field::new("Location").show(ui, |ui, _| {
                ui.horizontal(|ui| {
                    TextField::new("Location", Bind::bound(&mut o.folder)).width_chars(22).show(ui);
                    browse |= Button::new("Browse…").show(ui).clicked();
                });
            });
            let formats: Vec<Entry<usize>> = FORMATS.iter().enumerate().map(|(i, (n, _))| Entry::new(i, *n)).collect();
            Field::new("Format").show(ui, |ui, _| {
                Select::new("Format", Bind::bound(&mut o.format), &formats).show(ui);
            });
            let rates: Vec<Entry<u32>> = RATES.iter().map(|r| Entry::new(*r, format!("{r} Hz"))).collect();
            Field::new("Sample Rate").show(ui, |ui, _| {
                Select::new("Sample Rate", Bind::bound(&mut o.rate), &rates).show(ui);
            });
            let chans = [Entry::new(1usize, "Mono"), Entry::new(2usize, "Stereo")];
            if !matches!(o.channels, 1 | 2) {
                o.channels = 2;
            }
            Field::new("Channels").show(ui, |ui, _| {
                Select::new("Channels", Bind::bound(&mut o.channels), &chans).show(ui);
            });
            match o.ext() {
                "mp3" | "m4a" => {
                    let rates: Vec<Entry<u32>> =
                        [96u32, 128, 160, 192, 224, 256, 320].iter().map(|k| Entry::new(*k, format!("{k} kbps (constant)"))).collect();
                    Field::new("Format Settings").show(ui, |ui, _| {
                        Select::new("Format Settings", Bind::bound(&mut o.kbps), &rates).show(ui);
                    });
                }
                ext => {
                    let allowed: Vec<Entry<usize>> = (0..SAMPLE_TYPES.len())
                        .filter(|i| ext == "wav" || (SAMPLE_TYPES[*i].1 >= 16 && SAMPLE_TYPES[*i].1 <= 24))
                        .map(|i| Entry::new(i, SAMPLE_TYPES[i].0))
                        .collect();
                    if !allowed.iter().any(|e| e.value() == Some(&o.sample_type)) {
                        o.sample_type = 2;
                    }
                    Field::new("Format Settings").show(ui, |ui, _| {
                        Select::new("Format Settings", Bind::bound(&mut o.sample_type), &allowed).show(ui);
                    });
                }
            }
            let _ = Checkbox::new(Bind::bound(&mut o.meta)).label("Include markers and other metadata").show(ui);
            if matches!(o.ext(), "mp3" | "m4a") {
                craft_note(ui, "MP3 and AAC are written with CraftLibs' own encoders (no other program is needed).");
            }
            craft_note(ui, format!("Estimated File Size: {}", crate::export::human_size(o.estimate(secs))));
            if let Some(note) = o.name_note() {
                craft_status(ui, craft_theme::variant::Tone::Info, note);
            }
            let path = o.path();
            if export_path_exists(&path) {
                craft_status(ui, craft_theme::variant::Tone::Warn, format!("{} exists and will be replaced.", path.display()));
            }
        });
        if browse
            && let Some(d) = rfd::FileDialog::new().set_directory(&o.folder).ask_folder() {
                o.folder = d.display().to_string();
            }
        go
    }

    /// What the generator dialogs' Preview does after their craft form drew (once a pass, never
    /// in the form's measuring run): `pressed` toggles playback of what OK would insert (looping,
    /// at most 10 s); while it plays, every change is heard at once (also while a slider is still
    /// moving), from the same point of the sound.
    fn gen_preview_after(&mut self, pressed: bool, changed: bool, make: impl FnOnce() -> AudioData) {
        let previewing = self.preview_audio.is_some();
        if pressed && previewing {
            self.stop_preview();
            return;
        }
        if pressed || (previewing && changed) {
            let d = make();
            if d.frames() > 0 {
                self.swap_preview(std::sync::Arc::new(d));
            }
        }
    }

    pub fn stop_preview(&mut self) {
        // a Stretch and Pitch render still running is let go (its result is not played)
        self.extra.stretch_previewing = false;
        self.extra.stretch_shown = None;
        self.extra.stretch_playing = None;
        // the pieces are let go too: the file may change before the next preview
        self.extra.stretch_parts.clear();
        self.extra.stretch_gen += 1;
        if self.preview_audio.take().is_some() {
            {
                let mut s = self.engine.lock();
                s.playing = false;
                s.looping = false;
            }
            self.reset_level_meters();
        }
    }

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        let batch_msg = self.batch_poll();
        self.speech_poll();
        if self.extra.batch.is_some() || self.extra.speech_job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let Some(mut dlg) = self.dialog.take() else {
            return;
        };
        if let (Some(msg), Dialog::Batch { result, .. }) = (batch_msg, &mut dlg) {
            *result = msg;
        }
        let mut speech_action: u8 = 0;
        let mut color_convert = false;
        let mut open = true;
        let mut close = false;
        let mut ok = false;
        let mut run_now = false;
        let title = match &dlg {
            Dialog::NewWorkspace { .. } => "New Workspace".to_string(),
            Dialog::EditWorkspaces => "Edit Workspaces".to_string(),
            Dialog::RenameMarker { .. } => "Rename Marker".to_string(),
            Dialog::RenameTrack { .. } => "Rename Track".to_string(),
            Dialog::Gain { .. } => "Gain".to_string(),
            Dialog::Batch { .. } => "Batch Processor".to_string(),
            Dialog::TrackColor { .. } => "Track Color".to_string(),
            Dialog::DeleteGroup { .. } => "Delete Group".to_string(),
            Dialog::ScriptName { rename: None, .. } => "Save Script".to_string(),
            Dialog::ScriptName { rename: Some(_), .. } => "Rename Script".to_string(),
            Dialog::ScriptDelete { .. } => "Delete Script".to_string(),
            Dialog::ScriptDiscard { .. } => "Script Not Saved".to_string(),
            Dialog::RateMismatch { .. } => "Sample Rate Mismatch".to_string(),
            Dialog::NewFile { .. } => "New Audio File".to_string(),
            Dialog::ConfirmReplace { .. } | Dialog::ConfirmReplaceSession { .. } => "File Already Exists".to_string(),
            Dialog::NewSession { .. } => "New Multitrack Session".to_string(),
            Dialog::Effect { effect, .. } => format!("Effect - {}", effect.name()),
            Dialog::Normalize { .. } => "Normalize".into(),
            Dialog::Fade { fade_in, .. } => {
                if *fade_in {
                    "Fade In".into()
                } else {
                    "Fade Out".into()
                }
            }
            Dialog::Speed { .. } => "Stretch and Pitch".into(),
            Dialog::ExportVideo { .. } => "Export Video with Mix".into(),
            Dialog::VideoExported(_) => "Video Exported".into(),
            Dialog::Loudness { .. } => "Match Loudness".into(),
            Dialog::NoiseReduction { .. } => "Noise Reduction".into(),
            Dialog::Tone { .. } => "Generate Tones".into(),
            Dialog::Noise { .. } => "Generate Noise".into(),
            Dialog::InsertSilence { .. } => "Insert Silence".into(),
            Dialog::Convert { .. } => "Convert Sample Type".into(),
            Dialog::InterpretSampleRate { .. } => "Interpret Sample Rate".into(),
            Dialog::FrequencySplit { .. } => "Frequency Band Splitter".into(),
            Dialog::Speech { .. } => "Generate Speech".into(),
            Dialog::ColorSpace { .. } => "Video Color Space".into(),
            Dialog::Preferences => "Preferences".into(),
            Dialog::Envelope { gain, .. } => {
                if *gain {
                    "Gain Envelope".into()
                } else {
                    "Fade Envelope".into()
                }
            }
            Dialog::DeleteSilence { .. } => "Delete Silence".into(),
            Dialog::MarkAudio { .. } => "Mark Audio".into(),
            Dialog::PitchBender { .. } => "Pitch Bender".into(),
            Dialog::Dtmf { .. } => "Generate DTMF Tones".into(),
            Dialog::ClickPop { .. } => "Click/Pop Eliminator".into(),
            Dialog::PluginManager => "Audio Plug-In Manager".into(),
            Dialog::About => "About AudioCraft".into(),
            Dialog::Shortcuts => "Keyboard Shortcuts".into(),
            Dialog::Message(t, _) => t.clone(),
            Dialog::RecentUnopened { .. } => "Could not open session".into(),
            Dialog::ClearMissing { .. } => "Clear Missing".into(),
            Dialog::Export(o) => {
                if matches!(o.src, crate::export::ExportSource::File(_)) {
                    "Export Audio File".into()
                } else {
                    "Export Multitrack Mixdown".into()
                }
            }
            Dialog::Doppler(_) => "Effect - Doppler Shifter (process)".into(),
            Dialog::SoundRemover { .. } => "Effect - Sound Remover (process)".into(),
        };
        let rate = self.cur().map(|f| f.data.rate).unwrap_or(48000) as f32;
        let has_sel = self.cur().and_then(|f| f.selection).is_some();
        let scope = if has_sel {
            "the selection"
        } else {
            "the entire file"
        };
        // each dialog keeps its own size and place: one shared id made every dialog inherit
        // the size of the last big one
        let screen = ctx.content_rect();
        // The New Audio File dialog is the first one on craft-ui (the guidelines' dialog
        // frame, form fields and footer; see docs/CRAFT-LIBS.md): its window is a bare
        // carrier with no chrome of its own, and the craft frame draws the title row, the
        // fields and the footer buttons.
        let craft_shell = is_craft_dialog(&dlg);
        // an Escape pressed while a list or menu is open closes that list, not the dialog
        let popup_open = crate::cw::popup_or_modal_open(ctx);

        let win = egui::Window::new(if craft_shell { "" } else { title.as_str() })
            .id(egui::Id::unique(("dialog", title.as_str())))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .constrain(true);
        let win = if craft_shell {
            win.title_bar(false).frame(egui::Frame::NONE)
        } else {
            win.min_width(320.0)
                .max_width((screen.width() * 0.9).clamp(320.0, 900.0))
                .max_height((screen.height() * 0.9).max(200.0))
        };
        win.show(ctx, |ui| match &mut dlg {
                Dialog::NewWorkspace { name } => name_form(ui, &title, None, name, self.editor_canvas, &mut ok, &mut close),
                Dialog::EditWorkspaces => {
                    let rows: Vec<(String, bool, bool, bool)> = self
                        .ws
                        .names()
                        .into_iter()
                        .map(|n| {
                            let custom = self.ws.custom.contains(&n);
                            let changed = self.ws.saved.iter().any(|(s, _)| *s == n);
                            let current = n == self.ws.current;
                            (n, custom, changed, current)
                        })
                        .collect();
                    let mut delete: Option<String> = None;
                    let mut go: Option<String> = None;
                    let mut done = false;
                    craft_form(ui, &title, Footer::only("Close"), &mut done, &mut close, |ui| {
                        for (n, custom, changed, current) in &rows {
                            let label = if *current { format!("{n} (current)") } else { n.clone() };
                            Field::new(label).show(ui, |ui, _| {
                                ui.horizontal(|ui| {
                                    if Button::new("Switch").enabled(!*current).show(ui).clicked() {
                                        go = Some(n.clone());
                                    }
                                    if *custom {
                                        if Button::new("Delete").show(ui).clicked() {
                                            delete = Some(n.clone());
                                        }
                                    } else if *changed
                                        && Button::new("Reset").tooltip("Forget the saved changes").show(ui).clicked() {
                                            delete = Some(n.clone());
                                        }
                                });
                            });
                        }
                    });
                    close |= done;
                    if let Some(n) = delete {
                        self.ws.delete(&n);
                    }
                    if let Some(n) = go {
                        self.ws.switch(&n);
                    }
                }
                Dialog::RenameMarker { index, name, .. } => {
                    let what = format!("Marker {} at {}", *index + 1, self.fmt(self.marker_snapshot().get(*index).map(|m| m.time).unwrap_or(0.0)));
                    name_form(ui, &title, Some(&what), name, self.editor_canvas, &mut ok, &mut close);
                }
                Dialog::RenameTrack { index, name, .. } => {
                    let what = format!("Track {}", *index + 1);
                    name_form(ui, &title, Some(&what), name, self.editor_canvas, &mut ok, &mut close);
                }
                Dialog::Gain { db } => {
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_slider(ui, "Gain", db, -60.0..=24.0, "dB", false);
                        craft_note(ui, format!("Applies to {scope}."));
                    });
                }
                Dialog::Batch { inputs, preset, out_dir, suffix, result } => {
                    let running = self.extra.batch.is_some();
                    let lines = self.extra.batch_lines.clone();
                    let open_files = self.open_audio_paths();
                    let presets: Vec<Entry<usize>> =
                        crate::commands::BATCH_PRESETS.iter().enumerate().map(|(i, (n, _))| Entry::new(i, *n)).collect();
                    let (mut add, mut add_open, mut clear, mut browse, mut open_out) = (false, false, false, false, false);
                    let mut remove: Option<usize> = None;
                    let mut done = false;
                    craft_form(ui, &title, Footer::only("Close"), &mut done, &mut close, |ui| {
                        craft_ui::display::Text::new("Files to process").role(craft_ui::style::TypeRole::BodyStrong).show(ui);
                        // the dialog frame scrolls its whole body when the list grows
                        if inputs.is_empty() {
                            craft_note(ui, "Drop audio files here, or use Add Files.");
                        }
                        // one row per file (an egui grid measured empty in the form's measuring run
                        // but took a row when drawn, which cut off the dialog's last row)
                        for (i, p) in inputs.iter().enumerate() {
                            let name = std::path::Path::new(p).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.clone());
                            let st = lines.get(i).cloned().unwrap_or_else(|| "Ready".into());
                            let tone = if st.starts_with("Error") {
                                craft_theme::variant::Tone::Bad
                            } else if st.starts_with("Done") {
                                craft_theme::variant::Tone::Good
                            } else {
                                craft_theme::variant::Tone::Neutral
                            };
                            Field::new(name).value(p.clone()).show(ui, |ui, _| {
                                ui.horizontal(|ui| {
                                    craft_status(ui, tone, st.clone());
                                    if Button::new("Remove").enabled(!running).tooltip("Remove from the list").show(ui).clicked() && !running {
                                        remove = Some(i);
                                    }
                                });
                            });
                        }
                        ui.horizontal(|ui| {
                            add |= Button::new("Add Files…").enabled(!running).show(ui).clicked();
                            add_open |= Button::new("Add Open Files").enabled(!running).tooltip("Every saved file open in the Files panel").show(ui).clicked();
                            clear |= Button::new("Clear").enabled(!running).show(ui).clicked();
                        });
                        let steps = crate::commands::BATCH_PRESETS.get(*preset).map(|p| p.1.join(" -> ")).unwrap_or_default();
                        Field::new("Preset").help(Help::Text(steps.into())).show(ui, |ui, _| {
                            Select::new("Preset", Bind::bound(&mut *preset), &presets).show(ui);
                        });
                        Field::new("Output folder").show(ui, |ui, _| {
                            ui.horizontal(|ui| {
                                TextField::new("Output folder", Bind::bound(&mut *out_dir)).width_chars(26).show(ui);
                                browse |= Button::new("Browse…").show(ui).clicked();
                            });
                        });
                        Field::new("Name suffix").show(ui, |ui, _| {
                            TextField::new("Name suffix", Bind::bound(&mut *suffix)).width_chars(14).show(ui);
                        });
                        ui.horizontal(|ui| {
                            let label = if running { "Running…" } else { "Run Batch" };
                            let can = !inputs.is_empty() && !running;
                            if Button::new(label).variant(craft_theme::variant::Variant::PRIMARY).enabled(can).show(ui).clicked() && can {
                                run_now = true;
                            }
                            open_out |= Button::new("Open Output Folder").show(ui).clicked();
                        });
                        if !result.is_empty() {
                            craft_ui::display::Text::new(result.clone()).show(ui);
                        }
                    });
                    close |= done;
                    if let Some(i) = remove.filter(|i| *i < inputs.len()) {
                        inputs.remove(i);
                        self.extra.batch_lines.clear();
                    }
                    if add {
                        let exts: Vec<&str> = crate::audio::AUDIO_EXTS.to_vec();
                        if let Some(files) = rfd::FileDialog::new().add_filter("Audio files", &exts).ask_files() {
                            for p in files {
                                let s = p.to_string_lossy().to_string();
                                if !inputs.contains(&s) {
                                    inputs.push(s);
                                }
                            }
                        }
                    }
                    if add_open {
                        for s in open_files {
                            if !inputs.contains(&s) {
                                inputs.push(s);
                            }
                        }
                    }
                    if clear {
                        inputs.clear();
                        self.extra.batch_lines.clear();
                    }
                    if browse
                        && let Some(p) = rfd::FileDialog::new().set_directory(out_dir.as_str()).ask_folder() {
                            *out_dir = p.to_string_lossy().to_string();
                        }
                    if open_out {
                        let _ = std::fs::create_dir_all(out_dir.as_str());
                        let _ = crate::sysui::open_external(std::path::Path::new(out_dir.as_str()));
                    }
                }
                Dialog::TrackColor { color, .. } => {
                    // predefined colours, a larger custom grid and a free picker for anything else
                    const PRE: [[u8; 3]; 12] = [
                        [128, 128, 128], [240, 150, 40], [226, 192, 20], [140, 210, 70], [70, 196, 100], [46, 170, 140],
                        [40, 180, 190], [80, 160, 240], [130, 130, 240], [170, 120, 230], [220, 90, 230], [230, 90, 170],
                    ];
                    let swatch = |ui: &mut egui::Ui, c: [u8; 3], cur: &mut [u8; 3]| {
                        let (r, resp) = ui.allocate_exact_size(vec2(34.0, 24.0), Sense::click());
                        ui.painter().rect_filled(r.shrink(2.0), 0.0, Color32::from_rgb(c[0], c[1], c[2]));
                        if *cur == c {
                            ui.painter().rect_stroke(r, 0.0, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
                        }
                        if resp.clicked() {
                            *cur = c;
                        }
                    };
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                    craft_note(ui, "Predefined Colors");
                    for row in PRE.chunks(6) {
                        ui.horizontal(|ui| {
                            for c in row {
                                swatch(ui, *c, color);
                            }
                        });
                    }
                    ui.add_space(6.0);
                    craft_note(ui, "Custom Colors");
                    for row in 0..4 {
                        ui.horizontal(|ui| {
                            for k in 0..6 {
                                let h = (row * 6 + k) as f32 / 24.0;
                                let c = egui::ecolor::Hsva::new(h, 0.62, 0.92, 1.0);
                                let c32: Color32 = c.into();
                                swatch(ui, [c32.r(), c32.g(), c32.b()], color);
                            }
                        });
                    }
                    ui.add_space(6.0);
                    Field::new("Any colour").show(ui, |ui, _| {
                        // the swatch opens the picker: its square sets saturation (across) and
                        // brightness (up), the strip under it the hue — no slider needed
                        crate::theme::colour_button(ui, "track_color", color);
                    });
                    });
                }
                Dialog::RateMismatch { file_id, choice, .. } => {
                    let (fname, frate, fbits) = self.file(*file_id).map(|f| (f.name.clone(), f.data.rate, if f.float { 32 } else { f.bits })).unwrap_or_default();
                    let (srate, sbits) = self.session.as_ref().map(|s| (s.rate, s.bits)).unwrap_or((48000, 32));
                    let bt = |b: u16| if b == 32 { "32-bit (float)".to_string() } else { format!("{b}-bit") };
                    let empty = self.session.as_ref().map(|s| s.tracks.iter().all(|t| t.clips.is_empty())).unwrap_or(true);
                    let mut picked: u8 = 0;
                    let mut nothing = false;
                    craft_form(ui, &title, Footer::cancel_only(), &mut nothing, &mut close, |ui| {
                        craft_ui::display::Text::new(format!("\"{fname}\" is {frate} Hz, {}; the session is {srate} Hz, {}.", bt(fbits), bt(sbits))).show(ui);
                        if frate != srate {
                            craft_note(ui, "Played as it is, it would sound faster or slower and at a different pitch.");
                        } else {
                            craft_note(ui, "Only the bit depth differs; it plays at the right speed either way.");
                        }
                        let convert = format!("Convert the file to the session's settings ({srate} Hz, {})", bt(sbits));
                        if Button::new(convert).variant(craft_theme::variant::Variant::PRIMARY).show(ui).clicked() {
                            picked = 1;
                        }
                        let change = format!("Change the session to the file's settings ({frate} Hz, {})", bt(fbits));
                        let tip = if empty { "The session is empty, so nothing else changes" } else { "The other clips are resampled as they play" };
                        if Button::new(change).tooltip(tip).show(ui).clicked() {
                            picked = 2;
                        }
                        let keep = if frate != srate { "Keep it as it is (plays faster / slower)" } else { "Keep it as it is" };
                        if Button::new(keep).show(ui).clicked() {
                            picked = 3;
                        }
                    });
                    if picked != 0 {
                        *choice = picked;
                        ok = true;
                    }
                }
                Dialog::NewFile { name, rate, channels, bits, make_default } => {
                    new_file_craft_body(ui, &title, self.editor_canvas, &mut ok, &mut close, name, rate, channels, bits, make_default);
                }
                Dialog::ScriptName { name, rename } => {
                    let note = if rename.is_some() { "A new name for the saved script." } else { "Saved in the Scripts folder; it then shows under Multitrack > Scripts." };
                    name_form(ui, &title, Some(note), name, self.editor_canvas, &mut ok, &mut close);
                }
                Dialog::ScriptDelete { path } => {
                    let n = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    craft_form(ui, &title, Footer::ok_cancel("Delete"), &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new(format!("Delete the saved script \u{201c}{n}\u{201d}?")).show(ui);
                        craft_note(ui, "It is deleted for good (it does not go to the Recycle Bin).");
                    });
                }
                Dialog::ScriptDiscard { .. } => {
                    craft_form(ui, &title, Footer::pair("Cancel", "Discard"), &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new("The Script window's text is not saved.").show(ui);
                        craft_note(ui, "Discard it? (Cancel, then Save, keeps it.)");
                    });
                }
                Dialog::DeleteGroup { group, tracks } => {
                    let (name, n) = self
                        .session
                        .as_ref()
                        .and_then(|s| s.track_group(*group).map(|g| (g.name.clone(), s.group_members(*group).len())))
                        .unwrap_or_default();
                    craft_form(ui, &title, Footer::ok_cancel("Delete Group"), &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new(format!("Delete the group \u{201c}{name}\u{201d}?")).show(ui);
                        let _ = Checkbox::new(Bind::bound(tracks))
                            .label(format!("Also delete its {n} track{}", if n == 1 { "" } else { "s" }))
                            .show(ui);
                        craft_note(ui, "Unticked, the tracks stay where they are, ungrouped.");
                    });
                }
                Dialog::ConfirmReplace { path, .. } | Dialog::ConfirmReplaceSession { path, .. } => {
                    let what = format!("The file {} already exists.", path.display());
                    let footer = Footer::pair("Don't Replace", "Replace");
                    craft_form(ui, &title, footer, &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new(what.clone()).show(ui);
                        craft_note(ui, "Replace it with the new file?");
                    });
                }
                Dialog::NewSession { name, rate, tracks, folder, bits, mix, make_default } => {
                    let form = SessionForm { name, folder, tracks, rate, bits, mix, make_default };
                    new_session_craft_body(ui, &title, self.editor_canvas, &mut ok, &mut close, form);
                }
                Dialog::Effect { effect, preview } => {
                    let previewing = *preview;
                    // a meter shows the preview playing through it, never another instance
                    // (REVIEW item 130)
                    crate::fx3::show_readings(self.engine.lock().preview_chain.as_ref().and_then(|(_, c)| c.readings()));
                    craft_form(ui, &title, Footer::pair("Close", "Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Applies to {scope}."));
                        // craft's effect with an Extra: switch to it, every setting carried over
                        // (`fxextra`); the window's title follows
                        if crate::fxextra::has_extra(effect)
                            && crate::cw::button_if(ui, true, "Use the Extra Version").clicked()
                            && let Some(x) = crate::fxextra::to_extra(effect)
                        {
                            *effect = x;
                        }
                        // the effect's own editor (its graphs, knobs and sliders: AudioCraft's
                        // drawn controls, inert in the form's measuring run)
                        effect.ui(ui, rate);
                        // no Preview button: playing the file (Play, Space) plays it through the
                        // effect, and every change is heard at once
                        craft_note(ui, if previewing { "Playing through the effect." } else { "Press Play (Space) to hear it." });
                    });
                    // the readings belong to this window only: another effect drawn later shows
                    // none of them (ISSUES #365)
                    crate::fx3::show_readings(None);
                    // the effect is heard whenever the file plays while this dialog is open,
                    // however playback started (the transport, Space)
                    *preview = self.is_playing();
                    // every change is heard at once, also while a slider is still moving
                    if *preview {
                        self.engine.lock().set_preview(Some(vec![EffectSlot::new(effect.clone())]));
                    }
                }
                Dialog::Normalize { db } => {
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Normalize {scope} so its peak reaches:"));
                        craft_slider(ui, "Peak", db, -30.0..=0.0, "dB", false);
                    });
                }
                Dialog::Fade { fade_in, curve } => {
                    let fi = *fade_in;
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Fade {scope}."));
                        let curves = [
                            Entry::new(FadeCurve::Linear, "Linear"),
                            Entry::new(FadeCurve::Logarithmic, "Logarithmic"),
                            Entry::new(FadeCurve::Cosine, "Cosine"),
                        ];
                        Field::new("Curve").show(ui, |ui, _| {
                            craft_ui::choice::Segmented::new("Curve", Bind::bound(&mut *curve), &curves).show(ui);
                        });
                        // the curve's picture stays an app-drawn surface in AudioCraft's colours
                        let c = *curve;
                        let (r, _) = ui.allocate_exact_size(vec2(280.0, 80.0), Sense::hover());
                        ui.painter().rect_filled(r, 3.0, theme::wave_bg());
                        let pts: Vec<_> = (0..=60)
                            .map(|i| {
                                let x = i as f32 / 60.0;
                                let g = dsp::fade_gain(if fi { x } else { 1.0 - x }, c);
                                pos2(r.left() + x * r.width(), r.bottom() - g * r.height())
                            })
                            .collect();
                        ui.painter().add(egui::Shape::line(pts, Stroke::new(2.0, theme::wave())));
                    });
                }
                Dialog::Speed { ratio, semis, mode } => {
                    // mode: 0 = stretch and pitch locked together (resample), 1 = independent
                    let cur_dur = self.cur().map(|f| match f.selection {
                        Some((a, b)) if b > a => b - a,
                        _ => f.data.duration(),
                    });
                    let before = (*ratio, *semis, *mode);
                    let time_fmt = self.time_format;
                    let file_rate = self.cur().map(|f| f.data.rate).unwrap_or(48000);
                    // rendering what is heard now (the pieces around it render quietly): the
                    // original plays, or a version of older settings
                    let current = self.preview_audio.as_ref().is_some_and(|d| {
                        self.extra.stretch_parts.iter().any(|p| std::sync::Arc::ptr_eq(&p.data, d))
                    });
                    let rendering = self.extra.stretch_job.is_some() && !current;
                    let heard = self.preview_audio.is_some();
                    let pid = egui::Id::unique("stretch_precision");
                    let mut prec: usize = ctx.data(|d| d.get_temp(pid)).unwrap_or(2);
                    craft_form(ui, &title, Footer::pair("Close", "Apply"), &mut ok, &mut close, |ui| {
                        let algos = [Entry::new(1u8, "High Quality"), Entry::new(0u8, "Varispeed")];
                        Field::new("Algorithm").show(ui, |ui, _| {
                            Select::new("Algorithm", Bind::bound(&mut *mode), &algos).show(ui);
                        });
                        let precs = [Entry::new(0usize, "Low"), Entry::new(1usize, "Medium"), Entry::new(2usize, "High")];
                        Field::new("Precision").show(ui, |ui, _| {
                            Select::new("Precision", Bind::bound(&mut prec), &precs).show(ui);
                        });
                        let cd = cur_dur.unwrap_or(0.0);
                        let stretch_now = 100.0 / ratio.max(0.01);
                        Field::new("Current Duration").show(ui, |ui, _| {
                            craft_ui::display::Text::new(crate::audio::fmt_time(cd)).show(ui);
                        });
                        // the outcome can be typed (or scrubbed) too: a new length sets the stretch
                        let mut new_dur = cd * stretch_now as f64 / 100.0;
                        let mut typed = false;
                        Field::new("New Duration").show(ui, |ui, _| {
                            typed |= crate::panels::time_field(ui, "New Duration", &mut new_dur, time_fmt, file_rate, cd > 0.0);
                        });
                        let mut locked = *mode == 0;
                        let _ = Checkbox::new(Bind::bound(&mut locked)).label("Lock Stretch and Pitch Shift (Resample)").show(ui);
                        if locked != (*mode == 0) {
                            *mode = if locked { 0 } else { 1 };
                        }
                        let mut stretch = stretch_now;
                        if typed && cd > 0.0 && new_dur.is_finite() {
                            stretch = (new_dur / cd * 100.0).clamp(10.0, 1000.0) as f32;
                        }
                        craft_slider(ui, "Stretch", &mut stretch, 10.0..=1000.0, "%", true);
                        if (stretch - stretch_now).abs() > 1e-4 {
                            *ratio = 100.0 / stretch.max(1.0);
                            if *mode == 0 {
                                *semis = (12.0 * ratio.log2() * 10.0).round() / 10.0;
                            }
                        }
                        let mut st = *semis;
                        craft_slider(ui, "Pitch Shift", &mut st, -36.0..=36.0, "st", false);
                        if (st - *semis).abs() > 1e-4 {
                            *semis = (st * 10.0).round() / 10.0;
                            if *mode == 0 {
                                *ratio = 2f32.powf(*semis / 12.0);
                            }
                        }
                        craft_note(ui, format!("Processes {scope}.  In: L, R | Out: L, R"));
                        // no Preview button: playing the file (Play, Space) plays what this makes,
                        // and the sound is rendered in the background whenever a setting moves
                        if rendering {
                            ui.horizontal(|ui| {
                                use craft_ui::contract::Show as _;
                                craft_ui::display::Spinner::new().show(ui);
                                crate::cw::text_as(
                                    ui,
                                    if heard { "Updating the stretched sound\u{2026}" } else { "Rendering the stretched sound\u{2026} you hear the original until it is ready" },
                                    crate::cw::Look::new().tone(craft_theme::variant::Tone::Info),
                                );
                            });
                        } else if heard {
                            craft_status(ui, craft_theme::variant::Tone::Good, "Playing the stretched sound.");
                        } else {
                            craft_note(ui, "Press Play (Space) to hear it.");
                        }
                    });
                    ctx.data_mut(|d| d.insert_temp(pid, prec));
                    let changed = before != (*ratio, *semis, *mode);
                    let playing = self.is_playing();
                    if playing && !self.extra.stretch_previewing {
                        // playback started (Play, Space): play what this dialog makes
                        self.request_stretch_preview(*ratio, *semis, *mode);
                    } else if playing && changed {
                        // heard at once, also while a slider is still moving
                        self.request_stretch_preview(*ratio, *semis, *mode);
                    } else if !playing && self.extra.stretch_previewing {
                        // playback stopped: the next Play starts from the playhead again
                        self.stop_preview();
                    }
                    self.poll_stretch_preview();
                    if self.extra.stretch_job.is_some() {
                        ctx.request_repaint_after(std::time::Duration::from_millis(30));
                    }
                }
                Dialog::Loudness { target } => {
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Match the loudness of {scope} to:"));
                        craft_slider(ui, "Target", target, -40.0..=-6.0, "LUFS", false);
                        craft_note(ui, "Approximate integrated loudness (ungated).");
                    });
                }
                Dialog::NoiseReduction { amount, reduce_db } => {
                    let have = self.noise_profile.is_some();
                    let mut capture = false;
                    craft_form(ui, &title, Footer::ok_cancel("Apply").enabled(have), &mut ok, &mut close, |ui| {
                        if have {
                            craft_status(ui, craft_theme::variant::Tone::Good, "Noise print captured.");
                        } else {
                            craft_status(ui, craft_theme::variant::Tone::Warn, "No noise print captured yet.");
                            craft_note(ui, "Select a part that contains only noise, then capture a noise print.");
                        }
                        capture |= Button::new("Capture Noise Print from Selection").enabled(has_sel).show(ui).clicked();
                        craft_slider(ui, "Noise Reduction", amount, 0.0..=1.5, "", false);
                        craft_slider(ui, "Reduce by", reduce_db, 1.0..=60.0, "dB", false);
                        craft_note(ui, format!("Processes {scope}. Select all (Ctrl+A) to clean the whole file."));
                    });
                    if capture && has_sel
                        && let Some(f) = self.cur() {
                            let (a, b) = f.range();
                            self.noise_profile = Some(dsp::capture_noise(&f.data, a, b));
                        }
                }
                Dialog::Tone { freq, wave, db, secs } => {
                    let before = (*freq, *wave, *db, *secs);
                    let where_to = self.gen_target_note();
                    let previewing = self.preview_audio.is_some();
                    let mut pressed = false;
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                        let waves = [
                            Entry::new(Wave::Sine, "Sine"),
                            Entry::new(Wave::Square, "Square"),
                            Entry::new(Wave::Triangle, "Triangle"),
                            Entry::new(Wave::Sawtooth, "Sawtooth"),
                        ];
                        craft_choice(ui, "Waveform", wave, &waves);
                        craft_slider(ui, "Frequency", freq, 20.0..=20000.0, "Hz", true);
                        craft_slider(ui, "Volume", db, -60.0..=0.0, "dB", false);
                        craft_slider(ui, "Duration", secs, 0.1..=600.0, "s", true);
                        craft_note(ui, where_to);
                        pressed |= craft_preview_button(ui, previewing);
                    });
                    let (f, w, d, s) = (*freq, *wave, *db, *secs);
                    let (rate, chs) = self.gen_format();
                    self.gen_preview_after(pressed, before != (f, w, d, s), move || {
                        dsp::gen_tone(rate, chs, s.min(10.0), f, w, d)
                    });
                }
                Dialog::Noise { color, db, secs } => {
                    let before = (*color, *db, *secs);
                    let where_to = self.gen_target_note();
                    let previewing = self.preview_audio.is_some();
                    let mut pressed = false;
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                        let colors = [
                            Entry::new(NoiseColor::White, "White"),
                            Entry::new(NoiseColor::Pink, "Pink"),
                            Entry::new(NoiseColor::Brown, "Brown"),
                        ];
                        craft_choice(ui, "Color", color, &colors);
                        craft_slider(ui, "Volume", db, -60.0..=0.0, "dB", false);
                        craft_slider(ui, "Duration", secs, 0.1..=600.0, "s", true);
                        craft_note(ui, where_to);
                        pressed |= craft_preview_button(ui, previewing);
                    });
                    let (c, d, s) = (*color, *db, *secs);
                    let (rate, chs) = self.gen_format();
                    self.gen_preview_after(pressed, before != (c, d, s), move || {
                        dsp::gen_noise(rate, chs, s.min(10.0), c, d)
                    });
                }
                Dialog::ExportVideo { a0, a1, v0, v1, follow, sound_len, video_len } => {
                    let time_fmt = self.time_format;
                    let (rate, sel) = match self.mode {
                        Mode::Multitrack => (
                            self.session.as_ref().map(|s| s.rate).unwrap_or(48000),
                            self.session.as_ref().and_then(|s| s.selection),
                        ),
                        Mode::Waveform => (
                            self.cur().map(|f| f.data.rate).unwrap_or(48000),
                            self.cur().and_then(|f| f.selection),
                        ),
                    };
                    let sel = sel.filter(|(a, b)| b - a > 0.001);
                    let (slen, vlen) = (*sound_len, *video_len);
                    let lines = video_export_notes(*a0, *a1, *v0, *v1);
                    let valid = *a1 - *a0 > 0.001 && *v1 - *v0 > 0.001;
                    let (mut use_sel, mut whole, mut whole_video) = (false, false, false);
                    craft_form(ui, &title, Footer::ok_cancel("Export...").enabled(valid), &mut ok, &mut close, |ui| {
                        craft_note(ui, "The sound plays under the picture from its first frame. The video is as long as its picture.");
                        Field::new("Sound From").show(ui, |ui, _| {
                            crate::panels::time_field(ui, "Sound From", a0, time_fmt, rate, true);
                        });
                        Field::new("Sound To").show(ui, |ui, _| {
                            crate::panels::time_field(ui, "Sound To", a1, time_fmt, rate, true);
                        });
                        Field::new("Sound").show(ui, |ui, _| {
                            ui.horizontal(|ui| {
                                use_sel |= Button::new("Use Selection").enabled(sel.is_some()).tooltip("The sound from the selection's start to its end").show(ui).clicked();
                                whole |= Button::new("Whole Sound").tooltip("From the start to the end of the session or file").show(ui).clicked();
                            });
                        });
                        let _ = Checkbox::new(Bind::bound(&mut *follow))
                            .label("Picture follows the sound (the same times)")
                            .show(ui);
                        Field::new("Picture From").show(ui, |ui, _| {
                            crate::panels::time_field(ui, "Picture From", v0, time_fmt, rate, !*follow);
                        });
                        Field::new("Picture To").show(ui, |ui, _| {
                            crate::panels::time_field(ui, "Picture To", v1, time_fmt, rate, !*follow);
                        });
                        Field::new("Picture").show(ui, |ui, _| {
                            whole_video |= Button::new("Whole Video").enabled(!*follow).tooltip("From the video's first frame to its last").show(ui).clicked();
                        });
                        for (warn, l) in &lines {
                            if *warn {
                                craft_status(ui, craft_theme::variant::Tone::Warn, l.as_str());
                            } else {
                                craft_note(ui, l.as_str());
                            }
                        }
                    });
                    if use_sel
                        && let Some((a, b)) = sel {
                            (*a0, *a1) = (a, b);
                        }
                    if whole {
                        (*a0, *a1) = (0.0, slen);
                    }
                    if whole_video {
                        (*v0, *v1) = (0.0, vlen);
                    }
                    *a0 = a0.max(0.0).min(slen);
                    *a1 = a1.max(0.0).min(slen);
                    if *follow {
                        (*v0, *v1) = crate::extras::video_follow(*a0, *a1, vlen);
                    }
                    *v0 = v0.max(0.0).min(vlen);
                    *v1 = v1.max(0.0).min(vlen);
                    ok &= valid;
                }
                Dialog::InsertSilence { secs } => {
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                        craft_slider(ui, "Duration", secs, 0.01..=600.0, "s", true);
                    });
                }
                Dialog::Convert { rate, channels, bits } => {
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                        let rates: Vec<Entry<u32>> = RATES.iter().map(|r| Entry::new(*r, format!("{r} Hz"))).collect();
                        Field::new("Sample Rate").show(ui, |ui, _| {
                            Select::new("Sample Rate", Bind::bound(rate), &rates).show(ui);
                        });
                        let chans = [Entry::new(1usize, "Mono"), Entry::new(2usize, "Stereo")];
                        Field::new("Channels").show(ui, |ui, _| {
                            Select::new("Channels", Bind::bound(channels), &chans).show(ui);
                        });
                        let depths = bit_depths();
                        Field::new("Bit Depth").show(ui, |ui, _| {
                            Select::new("Bit Depth", Bind::bound(bits), &depths).show(ui);
                        });
                    });
                }
                Dialog::InterpretSampleRate { rate } => {
                    let old = self.cur().map(|f| f.data.rate).unwrap_or(*rate);
                    let cur_len = self.cur().map(|f| f.data.duration()).unwrap_or(0.0);
                    let time_fmt = self.time_format;
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                        craft_note(ui, "Changes the rate written in the file header; no samples are resampled.");
                        let key = egui::Id::unique(("ac_interpret_rate", ui.next_auto_id()));
                        let (n, ()) = crate::cw::held_opt(ui, key, *rate as f64, |ui, n| {
                            Field::new("Sample Rate").show(ui, |ui, _| {
                                NumberField::new("Sample Rate", Bind::bound(n)).range(1000.0..=384000.0).unit("Hz").show(ui);
                            });
                        });
                        if let Some(v) = n {
                            *rate = crate::audio::fit(v.round(), 1000.0, 384000.0) as u32;
                        }
                        craft_note(ui, format!("Current: {old} Hz, {}", crate::audio::fmt_time(cur_len)));
                        // the outcomes can be typed too: a new length or pitch sets the rate
                        let set_rate = |r: f64| r.is_finite().then(|| r.round().clamp(1000.0, 384000.0) as u32);
                        let mut new_len = cur_len * old as f64 / (*rate).max(1) as f64;
                        let mut len_typed = false;
                        Field::new("New Duration").show(ui, |ui, _| {
                            len_typed |= crate::panels::time_field(ui, "New Duration", &mut new_len, time_fmt, old, cur_len > 0.0);
                        });
                        if len_typed && cur_len > 0.0 && new_len > 1e-6
                            && let Some(r) = set_rate(old as f64 * cur_len / new_len) {
                                *rate = r;
                            }
                        let st_now = 12.0 * (*rate as f64 / old.max(1) as f64).log2();
                        // a scrub holds though the rate it sets is whole (see `cw::held`)
                        let key = egui::Id::unique(("ac_interpret_pitch", ui.next_auto_id()));
                        let (st, ()) = crate::cw::held_opt(ui, key, (st_now * 100.0).round() / 100.0, |ui, st| {
                            Field::new("Pitch").show(ui, |ui, _| {
                                NumberField::new("Pitch", Bind::bound(st)).range(-48.0..=48.0).step(0.1).unit("st").show(ui);
                            });
                        });
                        if let Some(s) = st
                            && let Some(r) = set_rate(old as f64 * 2f64.powf(s / 12.0)) {
                                *rate = r;
                            }
                    });
                }
                Dialog::FrequencySplit { bands, cross } => {
                    let top = (rate * 0.45).max(21.0) as f64;
                    craft_form(ui, &title, Footer::ok_cancel("Split"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Splits {scope} into separate files. Crossovers are the boundaries between bands."));
                        let mut b = (*bands).clamp(2, 4);
                        let counts = [Entry::new(2usize, "2"), Entry::new(3usize, "3"), Entry::new(4usize, "4")];
                        craft_choice(ui, "Bands", &mut b, &counts);
                        *bands = b;
                        for i in 0..bands.saturating_sub(1).min(cross.len()) {
                            let label = format!("Crossover {}", i + 1);
                            let key = egui::Id::unique(("ac_split_cross", i, ui.next_auto_id()));
                            let (n, ()) = crate::cw::held_opt(ui, key, cross[i] as f64, |ui, n| {
                                Field::new(label.clone()).show(ui, |ui, _| {
                                    NumberField::new(label.clone(), Bind::bound(n)).range(20.0..=top).unit("Hz").show(ui);
                                });
                            });
                            if let Some(v) = n {
                                cross[i] = crate::audio::fit(v, 20.0, top) as f32;
                            }
                        }
                        let names = ["Low / High", "Low / Mid / High", "Low / Low-Mid / High-Mid / High"];
                        craft_note(ui, names[bands.saturating_sub(2).min(2)]);
                    });
                }
                Dialog::Speech { text, voice, rate, pitch, tab, tract } => {
                    let busy = self.extra.speech_job.is_some();
                    let previewing = self.speech_previewing();
                    if previewing {
                        // keep looking so the button turns back to Preview when the speech ends
                        ctx.request_repaint_after(std::time::Duration::from_millis(50));
                    }
                    let status = self.extra.speech_status.clone();
                    let mut voices: Vec<Entry<String>> = vec![Entry::new(String::new(), "System default")];
                    for p in crate::speech::PRESETS {
                        let label = if p.3 == 0.0 { p.0.to_string() } else { format!("{}  ({:+.0} st)", p.0, p.3) };
                        voices.push(Entry::new(format!("preset:{}", p.0), label));
                    }
                    for n in crate::speech::installed_voices() {
                        voices.push(Entry::new(n.clone(), n));
                    }
                    if !voices.iter().any(|e| e.value() == Some(&*voice)) {
                        voices.push(Entry::new(voice.clone(), voice.clone()));
                    }
                    let mut done = false;
                    craft_form(ui, &title, Footer::only("Close"), &mut done, &mut close, |ui| {
                        let tabs = [Entry::new(0u8, "System Voice"), Entry::new(1u8, "Vocal Tract")];
                        craft_choice(ui, "Speaker", tab, &tabs);
                        if *tab == 0 {
                            Field::new("Text").help(Help::Text("Type what AudioCraft should say.".into())).show(ui, |ui, _| {
                                TextField::new("Text", Bind::bound(&mut *text)).lines(4).placeholder("Hello, this is AudioCraft.").show(ui);
                            });
                            Field::new("Voice").show(ui, |ui, _| {
                                Select::new("Voice", Bind::bound(&mut *voice), &voices).show(ui);
                            });
                            let mut r = *rate as f32;
                            craft_slider(ui, "Speaking rate", &mut r, -10.0..=10.0, "", false);
                            *rate = (r.round() as i32).clamp(-10, 10);
                            craft_slider(ui, "Pitch", pitch, -4.5..=4.5, "st", false);
                            *pitch = (*pitch * 2.0).round() / 2.0;
                            craft_note(ui, "The Windows system voices (ready voices pick the closest installed one); on other systems espeak or flite if installed.");
                        } else {
                            // the vocal tract editor stays AudioCraft's own drawn surface
                            crate::tract_ui::tract_ui(ui, tract);
                        }
                        ui.horizontal(|ui| {
                            let label = if previewing { "Stop Preview" } else { "Preview" };
                            if Button::new(label).tooltip("Hear it without adding a file").show(ui).clicked() {
                                speech_action = if previewing { 3 } else { 1 };
                            }
                            if Button::new("Add as New File")
                                .variant(craft_theme::variant::Variant::PRIMARY)
                                .enabled(!busy)
                                .tooltip("Adds the speech to the Files panel; this window stays open")
                                .show(ui)
                                .clicked()
                                && !busy
                            {
                                speech_action = 2;
                            }
                        });
                        if busy {
                            craft_note(ui, "Speaking…");
                        }
                        if !status.is_empty() {
                            craft_note(ui, status.as_str());
                        }
                    });
                    close |= done;
                }
                Dialog::ColorSpace { path, why } => {
                    let name = crate::library::file_name_of(path);
                    let why = why.clone();
                    let mut convert = false;
                    craft_form(ui, &title, Footer::pair("Keep As Is", "Convert Preview to Rec.709"), &mut convert, &mut close, |ui| {
                        craft_ui::display::Text::new(name.clone()).role(craft_ui::style::TypeRole::BodyStrong).show(ui);
                        craft_ui::display::Text::new("This video is not in the standard Rec.709 colour space the preview shows:").show(ui);
                        craft_status(ui, craft_theme::variant::Tone::Warn, why.as_str());
                        craft_note(ui, "Its picture will look washed out or too dark in the Video panel. The sound is not affected.");
                    });
                    if convert {
                        color_convert = true;
                        close = true;
                    }
                }
                Dialog::Preferences => {
                    crate::cw::heading(ui, "Audio Hardware");
                    self.audio_device_grid(ui);
                    ui.separator();
                    crate::cw::heading(ui, "Playback");
                    crate::cw::checkbox(ui, &mut self.return_on_stop, "Return playhead to start position on stop");
                    crate::cw::checkbox(ui, &mut self.auto_scroll, "Auto-scroll during playback");
                    ui.separator();
                    if crate::theme::dialog_button(ui, "Close", false).clicked() {
                        close = true;
                        self.device_lists = None;
                    }
                }
                Dialog::Envelope { gain, points } => {
                    let g = *gain;
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Shapes the level across {scope}. Drag points; double-click to add or remove."));
                        let yr = if g { (-40.0, 20.0) } else { (0.0, 1.0) };
                        // AudioCraft's own curve editor (a drawn surface; it takes no input in the
                        // form's measuring run, whose area is invisible and disabled)
                        crate::dsp::curve_editor(ui, points, (0.0, 1.0), yr, false);
                        ui.horizontal(|ui| {
                            if Button::new("Reset").show(ui).clicked() {
                                *points = if g { vec![(0.0, 0.0), (1.0, 0.0)] } else { vec![(0.0, 1.0), (1.0, 1.0)] };
                            }
                            if !g {
                                if Button::new("Fade In").show(ui).clicked() {
                                    *points = vec![(0.0, 0.0), (1.0, 1.0)];
                                }
                                if Button::new("Fade Out").show(ui).clicked() {
                                    *points = vec![(0.0, 1.0), (1.0, 0.0)];
                                }
                                if Button::new("Swell").show(ui).clicked() {
                                    *points = vec![(0.0, 0.2), (0.5, 1.0), (1.0, 0.2)];
                                }
                            }
                        });
                    });
                }
                Dialog::DeleteSilence { thr_db, min_s, keep_s } => {
                    craft_form(ui, &title, Footer::ok_cancel("Delete Silence"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Removes quiet passages in {scope}."));
                        craft_slider(ui, "Silence is below", thr_db, -90.0..=-10.0, "dB", false);
                        craft_slider(ui, "For at least", min_s, 0.05..=10.0, "s", true);
                        craft_slider(ui, "Keep of each pause", keep_s, 0.0..=2.0, "s", false);
                    });
                }
                Dialog::MarkAudio { thr_db, min_s } => {
                    craft_form(ui, &title, Footer::ok_cancel("Mark"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Adds a marker where sound starts after a pause, in {scope}."));
                        craft_slider(ui, "Silence is below", thr_db, -90.0..=-10.0, "dB", false);
                        craft_slider(ui, "Pause at least", min_s, 0.05..=10.0, "s", true);
                    });
                }
                Dialog::PitchBender { start_st, end_st } => {
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Bends pitch and speed together across {scope}."));
                        craft_slider(ui, "Start", start_st, -24.0..=24.0, "st", false);
                        craft_slider(ui, "End", end_st, -24.0..=24.0, "st", false);
                    });
                }
                Dialog::Dtmf { digits, tone_ms, pause_ms, db } => {
                    let before = (digits.clone(), *tone_ms, *pause_ms, *db);
                    let previewing = self.preview_audio.is_some();
                    let mut pressed = false;
                    craft_form(ui, &title, Footer::ok_cancel("OK"), &mut ok, &mut close, |ui| {
                        Field::new("Dial string")
                            .help(Help::Text("0-9 * # A-D; a comma is a longer pause.".into()))
                            .show(ui, |ui, _| {
                                TextField::new("Dial string", Bind::bound(&mut *digits)).show(ui);
                            });
                        craft_slider(ui, "Tone length", tone_ms, 20.0..=1000.0, "ms", false);
                        craft_slider(ui, "Pause", pause_ms, 0.0..=1000.0, "ms", false);
                        craft_slider(ui, "Volume", db, -60.0..=0.0, "dB", false);
                        pressed |= craft_preview_button(ui, previewing);
                    });
                    let now = (digits.clone(), *tone_ms, *pause_ms, *db);
                    let (rate, chs) = self.gen_format();
                    let changed = before != now;
                    self.gen_preview_after(pressed, changed, move || {
                        crate::procs::dtmf(rate, chs, &now.0, now.1, now.2, now.3)
                    });
                }
                Dialog::ClickPop { sensitivity } => {
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Finds clicks and pops in {scope} and redraws them smoothly."));
                        craft_slider(ui, "Sensitivity", sensitivity, 0.05..=1.0, "", false);
                    });
                }
                Dialog::PluginManager => {
                    let disabled = crate::plugins::hosting_disabled();
                    let folders: Vec<String> = self.prefs.vst_scan_folders.iter().map(|f| f.to_string_lossy().to_string()).collect();
                    let list: Vec<crate::plugins::PluginEntry> =
                        crate::plugins::builtin_list().into_iter().chain(self.hosted.clone().unwrap_or_default()).collect();
                    let (mut scan, mut add, mut remove, mut done) = (false, false, None::<usize>, false);
                    craft_form(ui, &title, Footer::only("Close"), &mut done, &mut close, |ui| {
                        if disabled {
                            craft_note(ui, "Plug-in scanning is turned off (AUDIOCRAFT_NO_PLUGIN_SCAN).");
                        } else {
                            scan |= Button::new("Scan for Plug-ins").show(ui).clicked();
                            craft_note(ui, "VST3 effects in the standard folders, AUDIOCRAFT_PLUGIN_PATH and the added folders below; CLAP from the standard folders.");
                        }
                        Field::new("Scan folders").show(ui, |ui, _| {
                            add |= Button::new("Add Folder…").show(ui).clicked();
                        });
                        for (i, f) in folders.iter().enumerate() {
                            ui.horizontal(|ui| {
                                craft_ui::display::Text::new(f.clone()).show(ui);
                                if Button::new("Remove").tooltip("Remove this folder from the scan list").show(ui).clicked() {
                                    remove = Some(i);
                                }
                            });
                        }
                        if folders.is_empty() {
                            craft_note(ui, "No extra folders: scanning uses the standard folders.");
                        }
                        craft_note(ui, "VST 2 plug-ins are not supported; use their VST3 or CLAP versions.");
                        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            egui::Grid::new("plugman").striped(true).num_columns(3).spacing([16.0, 4.0]).show(ui, |ui| {
                                for h in ["Name", "Vendor", "Format"] {
                                    crate::panels::cell_text(h).role(craft_ui::style::TypeRole::BodyStrong).show(ui);
                                }
                                ui.end_row();
                                for e in &list {
                                    crate::panels::cell_text(e.name.clone()).show(ui);
                                    crate::panels::muted_cell(ui, e.vendor.clone());
                                    crate::panels::muted_cell(ui, e.format);
                                    ui.end_row();
                                }
                            });
                        });
                    });
                    close |= done;
                    if scan {
                        self.hosted = Some(crate::plugins::scan_hosted(true));
                    }
                    if add
                        && let Some(d) = rfd::FileDialog::new().ask_folder() {
                            let s = d.to_string_lossy().to_string();
                            if !self.prefs.vst_scan_folders.iter().any(|p| p.to_string_lossy() == s) {
                                self.prefs.vst_scan_folders.push(std::path::PathBuf::from(&s));
                                crate::plugins::set_scan_folds(&self.prefs.vst_scan_folders);
                                self.hosted = Some(crate::plugins::scan_hosted(true));
                                self.save_prefs();
                            }
                        }
                    if let Some(i) = remove.filter(|i| *i < self.prefs.vst_scan_folders.len()) {
                        self.prefs.vst_scan_folders.remove(i);
                        crate::plugins::set_scan_folds(&self.prefs.vst_scan_folders);
                        self.hosted = Some(crate::plugins::scan_hosted(true));
                        self.save_prefs();
                    }
                }
                Dialog::About => {
                    let mut done = false;
                    craft_form(ui, &title, Footer::only("Close"), &mut done, &mut close, |ui| {
                        craft_ui::display::Text::new("AudioCraft").role(craft_ui::style::TypeRole::Title).tone(craft_theme::variant::Tone::Accent).show(ui);
                        craft_ui::display::Text::new("Audio editor and multitrack mixer").show(ui);
                        // the one version number: Cargo.toml's (see CHANGELOG.md)
                        craft_note(ui, format!("Version {} \u{2022} Built with Rust, egui and craft-ui", env!("CARGO_PKG_VERSION")));
                        craft_note(ui, "Waveform editing \u{2022} Multitrack \u{2022} Mixer \u{2022} Effects \u{2022} Spectral display \u{2022} Recording");
                    });
                    close |= done;
                }
                Dialog::Shortcuts => {
                    let mut done = false;
                    // a key pressed while recording is the new shortcut (and never closes this)
                    let was_recording = self.extra.key_recording.is_some();
                    let took = self.record_shortcut(ctx);
                    let recording = self.extra.key_recording.clone();
                    let conflict = self.extra.key_conflict.clone();
                    let changed: Vec<String> = crate::shortcuts::config().overrides.into_iter().map(|(c, _)| c).collect();
                    let q = self.extra.key_filter.to_lowercase();
                    // every command, its keys as the keymap runs them now
                    let mut rows: Vec<(&'static str, &'static str, String)> = crate::commands::all()
                        .filter(|c| q.is_empty() || c.title.to_lowercase().contains(&q) || c.id.contains(&q))
                        .map(|c| (c.id, c.title, crate::shortcuts::for_command(c.id)))
                        .collect();
                    rows.sort_by_key(|a| a.1.to_lowercase());
                    rows.dedup_by(|a, b| a.0 == b.0);
                    let mut filter = self.extra.key_filter.clone();
                    let (mut change, mut reset, mut reset_all, mut use_here, mut keep) = (None::<String>, None::<String>, false, false, false);
                    // named shortcut sets (ISSUES.md #323): AudioCraft's own first, then the kept ones
                    let set_names: Vec<String> = std::iter::once(crate::shortcuts::DEFAULT_SET.to_string())
                        .chain(self.prefs.shortcut_sets.iter().map(|s| s.name.clone()))
                        .collect();
                    let set_now = self.current_set_name();
                    let set_at = set_names.iter().position(|n| *n == set_now).unwrap_or(0);
                    let mut set_pick = set_at;
                    let mut set_name = self.extra.key_set_name.clone();
                    let (mut save_set, mut delete_set) = (false, false);
                    craft_form(ui, &title, Footer::only("Close"), &mut done, &mut close, |ui| {
                        ui.horizontal(|ui| {
                            crate::cw::label(ui, "Shortcut set:");
                            let entries: Vec<Entry<usize>> = set_names.iter().enumerate().map(|(i, n)| Entry::new(i, n.clone())).collect();
                            craft_ui::pickers::Select::new("Shortcut set".to_owned(), Bind::bound(&mut set_pick), &entries)
                                .sizing(craft_ui::contract::Sizing::Content)
                                .show(ui);
                            if set_at > 0 && crate::cw::small_button(ui, "Delete Set").on_hover_text("Forget this set; the shortcuts in use stay").clicked() {
                                delete_set = true;
                            }
                            // with the set it acts on (at the list's foot it was cut off)
                            reset_all |= crate::cw::small_button(ui, "Reset All Shortcuts").on_hover_text("Back to AudioCraft's own shortcuts").clicked();
                        });
                        ui.horizontal(|ui| {
                            crate::cw::text_field(ui, &mut set_name, "Name for a new set", 200.0);
                            save_set |= crate::cw::small_button(ui, "Save Set As").on_hover_text("Keep the shortcuts in use now under this name").clicked();
                        });
                        crate::cw::text_field(ui, &mut filter, "Search commands", 320.0);
                        if let Some(id) = &recording {
                            let t = crate::commands::find(id).map(|c| c.title).unwrap_or("");
                            craft_status(ui, craft_theme::variant::Tone::Info, format!("Press the new shortcut for {t}. Escape stops; Backspace leaves it without one."));
                        }
                        if let Some((id, chord, _, owner)) = &conflict {
                            let t = crate::commands::find(id).map(|c| c.title).unwrap_or("");
                            craft_status(ui, craft_theme::variant::Tone::Warn, format!("{} is {owner}'s shortcut. Give it to {t} instead?", crate::shortcuts::display(chord)));
                            ui.horizontal(|ui| {
                                use_here |= crate::cw::button(ui, "Use It Here").clicked();
                                keep |= crate::cw::button(ui, "Keep It There").clicked();
                            });
                        }
                        // wide enough for the name, the keys and both buttons (a narrower list
                        // cut the buttons off)
                        egui::ScrollArea::vertical().max_height(330.0).auto_shrink([false, true]).min_scrolled_width(470.0).show(ui, |ui| {
                            ui.set_min_width(470.0);
                            for (id, t, k) in &rows {
                                ui.horizontal(|ui| {
                                    ui.allocate_ui_with_layout(egui::vec2(215.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(215.0);
                                        crate::cw::label(ui, *t);
                                    });
                                    ui.allocate_ui_with_layout(egui::vec2(105.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(105.0);
                                        let shown = if recording.as_deref() == Some(*id) { "…".to_string() } else if k.is_empty() { "—".to_string() } else { k.clone() };
                                        crate::cw::text_as(ui, shown, crate::cw::Look::new().mono().tone(craft_theme::variant::Tone::Accent));
                                    });
                                    // Reset first (only on a changed shortcut), so the row never
                                    // runs past the dialog's edge
                                    if changed.iter().any(|c| c == id) && crate::cw::small_button(ui, "Reset").on_hover_text("Back to AudioCraft's own shortcut").clicked() {
                                        reset = Some(id.to_string());
                                    }
                                    if crate::cw::small_button(ui, "Change").on_hover_text("Press the new keys next").clicked() {
                                        change = Some(id.to_string());
                                    }
                                });
                            }
                        });
                    });
                    self.extra.key_filter = filter;
                    if set_pick != set_at
                        && let Some(n) = set_names.get(set_pick)
                        && let Err(e) = self.use_shortcut_set(n)
                    {
                        self.status = e;
                    }
                    if delete_set {
                        self.delete_shortcut_set(&set_now);
                    }
                    if save_set {
                        match self.save_shortcut_set(&set_name) {
                            Ok(()) => set_name.clear(),
                            Err(e) => self.status = e,
                        }
                    }
                    self.extra.key_set_name = set_name;
                    if let Some(id) = change {
                        self.extra.key_conflict = None;
                        self.extra.key_recording = Some(id);
                    }
                    if let Some(id) = reset {
                        self.reset_shortcut(&id);
                    }
                    if reset_all {
                        self.reset_all_shortcuts();
                    }
                    if use_here
                        && let Some((id, chord, _, _)) = self.extra.key_conflict.take() {
                            self.set_shortcut(&id, Some(chord));
                        }
                    if keep {
                        self.extra.key_conflict = None;
                    }
                    // Escape while recording stops the recording, not the dialog
                    if was_recording || took {
                        close = false;
                    } else {
                        close |= done;
                    }
                    if close {
                        self.extra.key_recording = None;
                        self.extra.key_conflict = None;
                    }
                }
                Dialog::Export(o) => {
                    if self.export_craft(ui, &title, o, &mut close) {
                        ok = true;
                    }
                }
                Dialog::Doppler(p) => {
                    craft_form(ui, &title, Footer::ok_cancel("Apply"), &mut ok, &mut close, |ui| {
                        craft_note(ui, format!("Makes {scope} sound like it moves past you: the pitch rises as it comes closer and falls as it goes away."));
                        let paths = [Entry::new(false, "Straight Line"), Entry::new(true, "Circular")];
                        craft_choice(ui, "Path Type", &mut p.circular, &paths);
                        if p.circular {
                            craft_slider(ui, "Radius", &mut p.radius_m, 1.0..=200.0, "m", false);
                            craft_slider(ui, "Centre in front of you", &mut p.center_m, 0.0..=200.0, "m", false);
                        } else {
                            craft_slider(ui, "Starting distance away", &mut p.start_m, 0.0..=500.0, "m", false);
                            craft_slider(ui, "Passes in front of you at", &mut p.perp_m, 0.5..=100.0, "m", false);
                        }
                        craft_slider(ui, "Velocity", &mut p.speed, 1.0..=150.0, "m/s", false);
                        let _ = Checkbox::new(Bind::bound(&mut p.volume)).label("Adjust volume based on distance").show(ui);
                        let _ = Checkbox::new(Bind::bound(&mut p.direction)).label("Adjust volume based on direction (pan)").show(ui);
                    });
                }
                Dialog::SoundRemover { reduce_db, strength } => {
                    let have = self.sound_model.is_some();
                    let mut learn = false;
                    craft_form(ui, &title, Footer::ok_cancel("Apply").enabled(have), &mut ok, &mut close, |ui| {
                        if have {
                            craft_status(ui, craft_theme::variant::Tone::Good, "Sound model learned.");
                        } else {
                            craft_status(ui, craft_theme::variant::Tone::Warn, "No sound model learned yet.");
                            craft_note(ui, "Select a part where only the sound to remove plays, then learn it.");
                        }
                        learn |= Button::new("Learn Sound Model from Selection").enabled(has_sel).show(ui).clicked();
                        craft_slider(ui, "Strength", strength, 0.1..=1.0, "", false);
                        craft_slider(ui, "Reduce by", reduce_db, 3.0..=60.0, "dB", false);
                        craft_note(ui, format!("Removes the learned sound from {scope}. Clear the selection first to clean the whole file."));
                    });
                    if learn && has_sel
                        && let Some(f) = self.cur() {
                            let (a, b) = f.range();
                            self.sound_model = Some(dsp::capture_noise(&f.data, a, b));
                        }
                }
                Dialog::ClearMissing { paths, .. } => {
                    let n = paths.len();
                    let action = format!("Remove {n}");
                    let lines: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
                    craft_form(ui, &title, Footer::pair("Cancel", &action), &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new(format!(
                            "{n} session(s) in Open Recent are no longer in their folders:"
                        ))
                        .show(ui);
                        for l in &lines {
                            craft_note(ui, l.clone());
                        }
                        craft_note(ui, "Sessions on a drive or share that isn't there now are not listed: they stay.");
                    });
                }
                Dialog::RecentUnopened { path, why } => {
                    let what = format!("{} could not be opened.", path.display());
                    let why = why.clone();
                    craft_form(ui, &title, Footer::pair("OK", "Remove from List"), &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new(what.clone()).show(ui);
                        craft_note(ui, why.clone());
                        craft_note(ui, "It stays in Open Recent in case its drive or network share is back later.");
                    });
                }
                Dialog::VideoExported(path) => {
                    let name = crate::library::file_name_of(path);
                    let folder = path.parent().map(|d| d.display().to_string()).unwrap_or_default();
                    craft_form(ui, &title, Footer::pair("OK", "Show in Folder"), &mut ok, &mut close, |ui| {
                        craft_ui::display::Text::new(format!("The video was saved as {name}")).show(ui);
                        craft_note(ui, format!("in {folder}"));
                    });
                }
                Dialog::Message(_, body) => {
                    // a message only informs: OK closes it
                    let mut seen = false;
                    let text = body.clone();
                    craft_form(ui, &title, Footer::only("OK"), &mut seen, &mut close, |ui| {
                        craft_ui::display::Text::new(text.clone()).show(ui);
                    });
                    close |= seen;
                }
            });
        if run_now
            && let Dialog::Batch {
                inputs,
                preset,
                out_dir,
                suffix,
                result,
            } = &mut dlg
            {
                let paths: Vec<std::path::PathBuf> =
                    inputs.iter().map(std::path::PathBuf::from).collect();
                let steps = crate::commands::batch_preset_steps(*preset);
                result.clear();
                // runs on a worker: the window keeps drawing and shows each file's progress
                self.batch_start(
                    paths,
                    steps,
                    std::path::PathBuf::from(out_dir.as_str()),
                    suffix.clone(),
                );
            }
        // craft-ui's runtime turns Escape into a Cancel for the focused craft field and takes
        // the key out of egui's input, and a text field keeps the Cancel it does not use:
        // `escape_mods` tells that an Escape became a Cancel in this pass, so the dialog
        // cancels as the classic ones do
        let escaped = ctx.input(|i| i.key_pressed(egui::Key::Escape))
            || craft_ui::runtime::keys::escape_mods(ctx).is_some();
        if !ok && !popup_open && escaped {
            close = true;
        }
        if speech_action != 0
            && let Dialog::Speech {
                text,
                voice,
                rate,
                pitch,
                tab,
                tract,
            } = &dlg
            {
                match (speech_action, *tab) {
                    (3, _) => self.speech_preview_stop(),
                    (a, 0) => {
                        let (t, v, r, pt) = (text.clone(), voice.clone(), *rate, *pitch);
                        self.speech_start(&t, &v, r, pt, a);
                    }
                    (a, _) => match crate::tract::render(tract, 48000) {
                        Ok(d) => self.speech_finish(std::sync::Arc::new(d), a),
                        Err(e) => self.extra.speech_status = e,
                    },
                }
            }
        if matches!(dlg, Dialog::Speech { .. }) && (!open || close) {
            self.speech_preview_stop();
        }
        if color_convert
            && let Err(e) = self.convert_video_color() {
                self.status = e;
            }
        let generator = matches!(dlg, Dialog::Tone { .. } | Dialog::Noise { .. } | Dialog::Dtmf { .. });
        if ok && generator {
            self.stop_preview();
        }
        if ok {
            self.dialog_commit(&dlg);
            close = true;
        }
        if (matches!(dlg, Dialog::Speed { .. }) || generator) && (!open || close || ok) {
            self.stop_preview();
        }
        if matches!(dlg, Dialog::Effect { .. }) && (!open || close) && !ok {
            self.end_effect_preview();
        }
        if open && !close {
            self.dialog = Some(dlg);
        }
    }

    pub(crate) fn dialog_commit(&mut self, dlg: &Dialog) {
        match dlg {
            Dialog::ClearMissing { paths, list_version } => self.clear_missing_confirmed(paths, *list_version),
            Dialog::RecentUnopened { path, .. } => {
                self.remove_recent(path);
                self.status = format!("Took {} out of Open Recent", path.display());
            }
            Dialog::VideoExported(path) => {
                if let Err(e) = crate::sysui::reveal(path) {
                    self.status = format!("Could not show the folder: {e}");
                }
            }
            Dialog::ExportVideo { a0, a1, v0, v1, .. } => {
                if let Err(e) = self.export_video_range(*a0, *a1, *v0, *v1) {
                    self.message("Video export failed", &e);
                }
            }
            Dialog::NewWorkspace { name } => self.ws.save_as(name),
            Dialog::EditWorkspaces => {}
            // the marker and the track are looked up again on OK, by their file and time and by
            // the track's id: an edit meanwhile renamed whatever had taken their place
            // (ISSUES #428)
            Dialog::RenameMarker { index, name, file, time } => {
                let at = |ms: &[crate::session::Marker]| {
                    ms.iter().position(|m| (m.time - *time).abs() < 1e-9).or_else(|| ms.get(*index).filter(|m| (m.time - *time).abs() < 1e-9).map(|_| *index))
                };
                let renamed = match file {
                    None => match self.session.as_mut() {
                        Some(s) => match at(&s.markers) {
                            Some(i) => {
                                s.markers[i].name = name.clone();
                                s.touch();
                                true
                            }
                            None => false,
                        },
                        None => false,
                    },
                    Some(id) => match self.file_mut(*id) {
                        Some(f) => match at(&f.markers) {
                            Some(i) => {
                                f.markers[i].name = name.clone();
                                true
                            }
                            None => false,
                        },
                        None => false,
                    },
                };
                if !renamed {
                    self.status = "That marker is no longer there: nothing was renamed".into();
                } else if file.is_none() {
                    self.session_push("Rename Marker");
                }
            }
            Dialog::RenameTrack { index, name, id } => {
                let mut renamed = false;
                if let Some(s) = self.session.as_mut() {
                    let i = match id {
                        Some(id) => s.tracks.iter().position(|t| t.id == *id),
                        None => Some(*index),
                    };
                    if let Some(t) = i.and_then(|i| s.tracks.get_mut(i)) {
                        t.name = name.clone();
                        s.touch();
                        renamed = true;
                    }
                }
                if renamed {
                    self.session_push("Rename Track");
                } else {
                    self.status = "That track is no longer there: nothing was renamed".into();
                }
            }
            Dialog::Gain { db } => {
                let g = *db;
                self.process("Gain", move |d, a, b| {
                    dsp::apply_chain(
                        d,
                        a,
                        b,
                        &[EffectSlot::new(dsp::Effect::Amplify { gain_db: g })],
                    )
                });
            }
            // Batch runs from its own Run button; OK just leaves the results on screen.
            Dialog::Batch { .. } => {}
            Dialog::TrackColor { track, color } => {
                let mut group = false;
                if let Some(s) = self.session.as_mut() {
                    if let Some(t) = s.tracks.iter_mut().find(|t| t.id == *track) {
                        t.color = *color;
                    } else if let Some(g) = s.track_group_mut(*track) {
                        g.color = *color;
                        group = true;
                    }
                    s.touch();
                }
                self.session_push(if group { "Group Color" } else { "Track Color" });
            }
            Dialog::ScriptName { name, rename } => {
                let r = match rename {
                    Some(p) => self.script_rename(p, name),
                    None => self.script_save(Some(name.clone())),
                };
                if let Err(e) = r {
                    self.message("Script", &e);
                }
            }
            Dialog::ScriptDelete { path } => {
                if let Err(e) = self.script_delete(path) {
                    self.message("Script", &e);
                }
            }
            Dialog::ScriptDiscard { then } => {
                if let Err(e) = self.script_after(then.clone(), None, true) {
                    self.message("Script", &e);
                }
            }
            Dialog::DeleteGroup { group, tracks } => {
                let gone = self.session.as_mut().map(|s| s.delete_group(*group, *tracks)).unwrap_or(0);
                if gone > 0 {
                    self.forget_track_windows();
                }
                self.forget_track_picks();
                self.session_push("Delete Group");
            }
            Dialog::RateMismatch {
                file_id,
                track,
                at,
                choice,
            } => {
                let srate = self.session.as_ref().map(|s| s.rate).unwrap_or(48000);
                match choice {
                    1 => {
                        let sbits = self.session.as_ref().map(|s| s.bits).unwrap_or(32);
                        if let Some(f) = self.file_mut(*file_id) {
                            if f.data.rate != srate {
                                let ch = f.data.channels();
                                let d = f.data.conform(srate, ch);
                                f.push("Convert Sample Rate", d);
                            }
                            f.choose_format(sbits, sbits == 32);
                        }
                        self.add_clip_at(*file_id, *track, *at);
                    }
                    2 => {
                        let (frate, fbits) = self
                            .file(*file_id)
                            .map(|f| (f.data.rate, if f.float { 32 } else { f.bits }))
                            .unwrap_or((srate, 32));
                        if let Some(s) = self.session.as_mut() {
                            s.rate = frate;
                            s.bits = fbits;
                            s.touch();
                        }
                        self.add_clip_at(*file_id, *track, *at);
                        self.status = format!("The session is now {frate} Hz, {fbits}-bit");
                    }
                    3 if self
                        .file(*file_id)
                        .map(|f| f.data.rate == srate)
                        .unwrap_or(true) =>
                    {
                        self.add_clip_at(*file_id, *track, *at);
                    }
                    3 => {
                        let frate =
                            self.file(*file_id).map(|f| f.data.rate).unwrap_or(srate) as f64;
                        self.add_clip_at(*file_id, *track, *at);
                        // the file's samples played at the session's rate: faster or slower
                        if let Some(s) = self.session.as_mut()
                            && let Some(id) = s.selected_clip
                                && let Some(c) = s.clip_mut(id) {
                                    let speed = (srate as f64 / frate.max(1.0)).clamp(0.1, 10.0);
                                    c.len /= speed;
                                    c.speed = speed;
                                }
                        self.session_push("Keep Sample Rate");
                    }
                    _ => {}
                }
            }
            Dialog::NewFile {
                name,
                rate,
                channels,
                bits,
                make_default,
            } => {
                let d = AudioData::new(*rate, (*channels).clamp(1, 32), 0);
                let nm = if name.to_lowercase().ends_with(".wav") {
                    name.clone()
                } else {
                    format!("{name}.wav")
                };
                self.stop();
                // the other open files stay open: closing them here lost their unsaved edits with
                // no question (ISSUES.md #537)
                self.add_file(nm, None, d, *bits, *bits == 32, "New File");
                self.mode = Mode::Waveform;
                self.center_tab = CenterTab::Editor;
                if *make_default {
                    // "Make this the default path": pin the current default save location.
                    let dir = self
                        .default_save_dir()
                        .unwrap_or_else(|| crate::dialogs::default_session_folder().into());
                    self.prefs.default_save_mode = 0;
                    self.prefs.default_save_folder = dir.to_string_lossy().to_string();
                    self.save_prefs();
                }
            }
            Dialog::ConfirmReplaceSession { path, uid } => {
                // only for the session it was asked about
                if self.session.as_ref().map(|s| s.uid) == Some(*uid) {
                    self.save_session_to(path.clone());
                }
            }
            Dialog::ConfirmReplace { id, path } => {
                // a long recording is written in the background (a progress window shows)
                let _ = self.write_saved(*id, path.clone(), true);
            }
            Dialog::NewSession {
                name,
                rate,
                tracks,
                folder,
                bits,
                mix,
                make_default,
            } => {
                let Some((dir, path)) = crate::dialogs::session_paths(folder, name) else {
                    self.status = "Give the session a name first".into();
                    return;
                };
                self.stop();
                let count = (*tracks).clamp(1, 64);
                let stem = crate::dialogs::session_name_stem(name)
                    .unwrap_or_else(|| "Untitled Session".into());
                let mut s = Session::new(&stem, *rate, count);
                s.bits = *bits;
                s.mix = (*mix).min(2);
                if s.mix == 0 {
                    for t in s.tracks.iter_mut() {
                        t.stereo = false;
                    }
                }
                // like the original, the session gets its own folder and is saved there at once
                match std::fs::create_dir_all(&dir) {
                    Ok(()) => {
                        s.path = Some(path.clone());
                        // the session being edited stays open, put aside
                        self.park_session();
                        self.set_session(s, "New Session");
                        self.mode = Mode::Multitrack;
                        self.center_tab = CenterTab::Editor;
                        self.save_session(false);
                        self.status = format!("Created session '{}' with {} tracks", stem, count);
                    }
                    Err(e) => {
                        // keep the session in memory, but tell the person why it was not saved
                        // (the session being edited stays open, put aside)
                        self.park_session();
                        self.set_session(s, "New Session");
                        self.mode = Mode::Multitrack;
                        self.center_tab = CenterTab::Editor;
                        self.status = format!(
                            "Could not create {} ({e}); save the session later with File > Save Session",
                            dir.display()
                        );
                    }
                }
                if *make_default {
                    // "Make this the default path": the folder shown in the popup becomes the default.
                    self.prefs.default_save_mode = 0;
                    self.prefs.default_save_folder = folder.clone();
                    self.save_prefs();
                }
            }
            Dialog::Effect { effect, .. } => {
                let slot = EffectSlot::new(effect.clone());
                self.end_effect_preview();
                self.process(effect.name(), move |d, a, b| {
                    dsp::apply_chain(d, a, b, &[slot])
                });
            }
            Dialog::Normalize { db } => {
                let db = *db;
                self.process("Normalize", move |d, a, b| dsp::normalize(d, a, b, db));
            }
            Dialog::Fade { fade_in, curve } => {
                let (fi, c) = (*fade_in, *curve);
                self.process(if fi { "Fade In" } else { "Fade Out" }, move |d, a, b| {
                    dsp::fade(d, a, b, fi, c)
                });
            }
            Dialog::Speed { ratio, semis, mode } => {
                let r = *ratio as f64;
                let st = *semis as f64;
                let m = *mode;
                let sel = self.cur().and_then(|f| f.selection);
                self.stop_preview();
                self.stop();
                self.transform("Stretch and Pitch", move |d, a, b| {
                    stretch_and_pitch(d, a, b, r, st, m)
                });
                if (r - 1.0).abs() > 1e-6
                    && let (Some((a, b)), Some(f)) = (sel, self.cur_mut()) {
                        f.selection = Some((a, a + (b - a) / r));
                    }
                if let Some(f) = self.cur_mut() {
                    let dur = f.data.duration().max(0.001);
                    if f.view.1 > dur {
                        f.view = (0.0, dur);
                    }
                }
            }
            Dialog::Loudness { target } => {
                let t = *target;
                self.process("Match Loudness", move |d, a, b| {
                    dsp::match_loudness(d, a, b, t)
                });
            }
            Dialog::NoiseReduction { amount, reduce_db } => {
                if let Some(p) = self.noise_profile.clone() {
                    let (am, rd) = (*amount, *reduce_db);
                    self.process("Noise Reduction", move |d, a, b| {
                        dsp::noise_reduce(d, a, b, &p, am, rd)
                    });
                }
            }
            Dialog::Tone {
                freq,
                wave,
                db,
                secs,
            } => {
                let (rate, chs) = self.gen_format();
                let t = dsp::gen_tone(rate, chs, *secs, *freq, *wave, *db);
                self.insert_generated("Generate Tones", t);
            }
            Dialog::Noise { color, db, secs } => {
                let (rate, chs) = self.gen_format();
                let t = dsp::gen_noise(rate, chs, *secs, *color, *db);
                self.insert_generated("Generate Noise", t);
            }
            Dialog::InsertSilence { secs } => {
                let (rate, chs) = self
                    .cur()
                    .map(|f| (f.data.rate, f.data.channels()))
                    .unwrap_or((48000, 2));
                let t = AudioData::new(rate, chs, (*secs * rate as f32) as usize);
                self.insert_generated("Insert Silence", t);
            }
            Dialog::Envelope { gain, points } => {
                let (g, p) = (*gain, points.clone());
                self.process(
                    if g { "Gain Envelope" } else { "Fade Envelope" },
                    move |d, a, b| crate::procs::envelope(d, a, b, &p, g),
                );
            }
            Dialog::DeleteSilence {
                thr_db,
                min_s,
                keep_s,
            } => {
                let (t, m, k) = (*thr_db, *min_s, *keep_s);
                self.stop();
                let mut removed = 0;
                if let Some(f) = self.cur_mut() {
                    let (a, b) = f.range();
                    let (d, r) = crate::procs::delete_silence(&f.data, a, b, t, m, k);
                    removed = r;
                    if r > 0 {
                        f.selection = None;
                        f.push("Delete Silence", d);
                    }
                }
                let secs = removed as f64 / self.rate() as f64;
                self.status = format!("Delete Silence removed {secs:.2} s");
            }
            Dialog::MarkAudio { thr_db, min_s } => {
                let (t, m) = (*thr_db, *min_s);
                if let Some(f) = self.cur_mut() {
                    let (a, b) = f.range();
                    let marks = crate::procs::mark_audio(&f.data, a, b, t, m);
                    let n0 = f.markers.len();
                    for (i, tm) in marks.iter().enumerate() {
                        f.markers.push(crate::session::Marker {
                            name: format!("Audio {:02}", n0 + i + 1),
                            time: *tm,
                            duration: 0.0,
                        });
                    }
                    f.markers.sort_by(|a, b| a.time.total_cmp(&b.time));
                    self.status = format!("Mark Audio added {} markers", marks.len());
                }
            }
            Dialog::Export(o) => self.export_commit(o),
            Dialog::Doppler(p) => {
                let p = p.clone();
                self.stop();
                self.process("Doppler Shifter", move |d, a, b| {
                    crate::export::doppler(d, a, b, &p)
                });
            }
            Dialog::SoundRemover {
                reduce_db,
                strength,
            } => {
                if let Some(m) = self.sound_model.clone() {
                    let (st, rd) = (*strength, *reduce_db);
                    self.process("Sound Remover", move |d, a, b| {
                        dsp::noise_reduce(d, a, b, &m, st, rd)
                    });
                }
            }
            Dialog::PitchBender { start_st, end_st } => {
                let (s, e) = (*start_st, *end_st);
                self.stop();
                self.transform("Pitch Bender", move |d, a, b| {
                    crate::procs::pitch_bend(d, a, b, s, e)
                });
            }
            Dialog::Dtmf {
                digits,
                tone_ms,
                pause_ms,
                db,
            } => {
                let (rate, chs) = self.gen_format();
                let t = crate::procs::dtmf(rate, chs, digits, *tone_ms, *pause_ms, *db);
                self.insert_generated("Generate DTMF Tones", t);
            }
            Dialog::ClickPop { sensitivity } => {
                let s = *sensitivity;
                self.process("Click/Pop Eliminator", move |d, a, b| {
                    for c in d.ch.iter_mut() {
                        let bb = b.min(c.len());
                        if a < bb {
                            crate::fx2::declick(&mut c[a..bb], s);
                        }
                    }
                });
            }
            Dialog::Convert {
                rate,
                channels,
                bits,
            } => {
                let (r, c, b) = (*rate, *channels, *bits);
                self.stop();
                if let Some(f) = self.cur_mut() {
                    let d = f.data.conform(r, c);
                    // the steps so far keep the depth they had (Undo brings it back, #426)
                    f.keep_fmt();
                    f.bits = b;
                    f.float = b == 32;
                    f.selection = None;
                    f.cursor = 0.0;
                    f.push("Convert Sample Type", d);
                    f.view = (0.0, f.data.duration().max(0.001));
                }
            }
            Dialog::InterpretSampleRate { rate } => {
                if let Err(e) = self.interpret_sample_rate(*rate) {
                    self.message("Interpret Sample Rate", &e);
                }
            }
            Dialog::FrequencySplit { bands, cross } => {
                let n = (*bands).clamp(2, 4);
                if let Err(e) = self.split_frequency_bands(n, &cross[..n - 1]) {
                    self.message("Frequency Band Splitter", &e);
                }
            }
            _ => {}
        }
    }

    /// Where a generator's sound goes, as its dialog says.
    fn gen_target_note(&self) -> &'static str {
        if self.cur().is_some() && self.mode == Mode::Waveform { "Inserted at the playhead of the current file." } else { "Creates a new file." }
    }

    /// The sample rate and channels a generator makes: the current file's in the Waveform
    /// Editor, otherwise the session's rate (or 48 kHz) in stereo.
    pub fn gen_format(&self) -> (u32, usize) {
        match (self.mode, self.cur()) {
            (Mode::Waveform, Some(f)) => (f.data.rate, f.data.channels()),
            _ => (self.session.as_ref().map(|s| s.rate).unwrap_or(48000), 2),
        }
    }

    /// A generated sound as a new file whose history starts empty: Ctrl+Z takes the sound
    /// back (leaving the empty file) and Ctrl+Shift+Z brings it again.
    pub fn new_generated_file(&mut self, name: String, label: &str, t: AudioData) {
        self.stop();
        let empty = AudioData::new(t.rate, t.channels(), 0);
        self.add_file(name, None, empty, 32, true, "New File");
        self.switch_mode(Mode::Waveform);
        if let Some(f) = self.cur_mut() {
            f.cursor = 0.0;
            f.push(label, t);
            f.selection = None;
            f.view = (0.0, f.data.duration().max(0.001));
        }
    }

    fn insert_generated(&mut self, label: &str, t: AudioData) {
        if self.cur().is_none() || self.mode != Mode::Waveform {
            self.new_generated_file(format!("{label}.wav"), label, t);
            return;
        }
        self.stop();
        let Some(f) = self.cur_mut() else { return };
        let r = f.data.rate as f64;
        let at = (f.cursor * r) as usize;
        let len = t.duration();
        let d = f.data.inserted(at, &t);
        let st = f.cursor;
        let was_empty = f.data.frames() == 0;
        f.push(label, d);
        f.selection = Some((st, st + len));
        if was_empty || f.view.1 - f.view.0 < 0.01 {
            f.view = (0.0, f.data.duration().max(0.001));
        }
    }

    pub fn analysis_windows(&mut self, ctx: &egui::Context) {
        // craft-ui's own windows (moved by the title, resized by the edges, kept where left)
        if self.panels.stats {
            let mut open = true;
            crate::cw::tool_window(ctx, "Amplitude Statistics", "amplitude_statistics", &mut open, egui::vec2(380.0, 420.0), |ui| self.amp_stats_ui(ui));
            self.panels.stats = open;
        }
        if self.panels.freq {
            let mut open = true;
            crate::cw::tool_window(ctx, "Frequency Analysis", "frequency_analysis", &mut open, egui::vec2(520.0, 300.0), |ui| self.freq_analysis_ui(ui));
            self.panels.freq = open;
        }
    }

    /// Amplitude Statistics of the selection (or whole file), as a window or a docked panel.
    pub fn amp_stats_ui(&mut self, ui: &mut egui::Ui) {
        {
            {
                let Some((data, (a, b), sel)) = self
                    .cur()
                    .map(|f| (f.data.clone(), f.range(), f.selection.is_some()))
                else {
                    craft_note(ui, "Open a file to analyze.");
                    return;
                };
                let key = (std::sync::Arc::as_ptr(&data) as usize, a, b);
                // while a selection is dragged the last numbers stay; worked out again when the
                // mouse is let go (a scan per frame froze the window; REVIEW item 148)
                let dragging = ui.input(|i| i.pointer.primary_down());
                let changed = self.stats_cache.as_ref().is_none_or(|c| c.0 != key);
                if recompute_now(dragging, self.stats_cache.is_some(), changed) {
                    let rows = dsp::stats(&data, a, b);
                    self.stats_cache = Some((key, rows, data.channels()));
                }
                let (_, rows, chs) = self.stats_cache.as_ref().unwrap();
                craft_note(ui, if sel { "Selection" } else { "Entire file" });
                egui::Grid::new("stats")
                    .striped(true)
                    .num_columns(chs + 1)
                    .spacing([14.0, 3.0])
                    .show(ui, |ui| {
                        crate::cw::label(ui, "");
                        for c in 0..*chs {
                            let head = if *chs == 2 { ["Left", "Right"][c].to_string() } else { format!("Channel {}", c + 1) };
                            crate::panels::cell_text(head).role(craft_ui::style::TypeRole::BodyStrong).show(ui);
                        }
                        ui.end_row();
                        for (name, vals) in rows {
                            crate::panels::muted_cell(ui, name.clone());
                            for v in vals {
                                crate::panels::cell_text(v.clone()).role(craft_ui::style::TypeRole::Mono).show(ui);
                            }
                            ui.end_row();
                        }
                    });
            }
        }
    }

    /// Frequency Analysis around the playhead (or of the selection), as a window or a panel.
    pub fn freq_analysis_ui(&mut self, ui: &mut egui::Ui) {
        {
            let playing = self.is_playing();
            {
                let n = self.freq_size;
                let Some((data, (a, b))) = self.cur().map(|f| {
                    let r = match f.selection {
                        Some(_) if !playing => f.range(),
                        _ => {
                            let c = (f.cursor * f.data.rate as f64) as usize;
                            (c.saturating_sub(n / 2), (c + n / 2).min(f.data.frames()))
                        }
                    };
                    (f.data.clone(), r)
                }) else {
                    craft_note(ui, "Open a file to analyze.");
                    return;
                };
                let key = (std::sync::Arc::as_ptr(&data) as usize, a, b + n);
                let dragging = ui.input(|i| i.pointer.primary_down());
                if recompute_now(dragging, !self.freq_cache.1.is_empty(), self.freq_cache.0 != key) {
                    let spec: Vec<Vec<f32>> = data
                        .ch
                        .iter()
                        .take(2)
                        .map(|c| dsp::average_spectrum(c, a, b.max(a + n), n))
                        .collect();
                    self.freq_cache = (key, spec);
                }
                let rate = data.rate as f32;
                ui.horizontal(|ui| {
                    craft_note(ui, "FFT Size");
                    let sizes: Vec<Entry<usize>> =
                        [1024usize, 2048, 4096, 8192, 16384].iter().map(|s| Entry::new(*s, format!("{s}"))).collect();
                    craft_ui::pickers::Select::new("FFT Size", Bind::bound(&mut self.freq_size), &sizes)
                        .sizing(craft_ui::contract::Sizing::Content)
                        .show(ui);
                });
                let (resp, p) = ui.allocate_painter(
                    vec2(ui.available_width(), crate::cw::fill_height(ui).max(180.0)),
                    Sense::hover(),
                );
                let r = resp.rect;
                p.rect_filled(r, 0.0, theme::wave_bg());
                let fx = |hz: f32| {
                    r.left()
                        + ((hz / 20.0).max(1.0).log10() / (rate / 2.0 / 20.0).log10()) * r.width()
                };
                let dy = |d: f32| r.top() + (-d / 120.0).clamp(0.0, 1.0) * r.height();
                for hz in [
                    50.0f32, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0, 20000.0,
                ] {
                    if hz < rate / 2.0 {
                        let x = fx(hz);
                        p.line_segment(
                            [pos2(x, r.top()), pos2(x, r.bottom())],
                            Stroke::new(1.0, crate::theme::gray(40)),
                        );
                        let l = if hz >= 1000.0 {
                            format!("{}k", hz / 1000.0)
                        } else {
                            format!("{hz}")
                        };
                        p.text(
                            pos2(x + 2.0, r.bottom() - 2.0),
                            egui::Align2::LEFT_BOTTOM,
                            l,
                            FontId::proportional(9.0),
                            theme::text_dim(),
                        );
                    }
                }
                for d in [-20.0f32, -40.0, -60.0, -80.0, -100.0] {
                    let y = dy(d);
                    p.line_segment(
                        [pos2(r.left(), y), pos2(r.right(), y)],
                        Stroke::new(1.0, crate::theme::gray(40)),
                    );
                    p.text(
                        pos2(r.left() + 2.0, y),
                        egui::Align2::LEFT_BOTTOM,
                        format!("{d}"),
                        FontId::proportional(9.0),
                        theme::text_dim(),
                    );
                }
                let cols = [theme::wave(), Color32::from_rgb(90, 160, 255)];
                for (ci, spec) in self.freq_cache.1.iter().enumerate() {
                    let bins = spec.len().max(1);
                    let mut pts = vec![];
                    for (k, v) in spec.iter().enumerate().skip(1) {
                        let hz = k as f32 * rate / 2.0 / bins as f32;
                        if hz < 20.0 {
                            continue;
                        }
                        pts.push(pos2(fx(hz), dy(*v)));
                    }
                    p.add(egui::Shape::line(pts, Stroke::new(1.3, cols[ci % 2])));
                }
                if let Some(hp) = resp.hover_pos() {
                    let t = ((hp.x - r.left()) / r.width()).clamp(0.0, 1.0);
                    let hz = 20.0 * (rate / 2.0 / 20.0).powf(t);
                    p.text(
                        pos2(r.right() - 6.0, r.top() + 4.0),
                        egui::Align2::RIGHT_TOP,
                        format!("{hz:.0} Hz"),
                        FontId::monospace(11.0),
                        Color32::WHITE,
                    );
                }
                if playing {
                    ui.ctx().request_repaint();
                }
            }
        }
    }
}

/// Whether an analysis of the selection is worked out again now: when it changed, but not while
/// the selection is being dragged and earlier numbers are on show (REVIEW item 148).
pub(crate) fn recompute_now(dragging: bool, have_result: bool, changed: bool) -> bool {
    changed && (!dragging || !have_result)
}
