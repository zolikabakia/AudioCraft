//! The Preferences window (Edit > Preferences > ...): a search field and the category list on the
//! left, the chosen category's settings on the right, Reset / Cancel / OK at the bottom. Changes
//! are made on a copy and applied by OK (Cancel drops them), except the audio devices, which
//! switch at once.

use crate::app::{App, Dialog};
use crate::prefs::{self, CATEGORIES, Prefs};
use crate::sysui::Ask;
use crate::theme;
use craft_ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use egui::vec2;

/// Every setting by category, for the search field: (category, label).
const SEARCH: &[(&str, &str)] = &[
    ("General", "Show tool tips"),
    ("General", "Mouse wheel zoom factor"),
    ("General", "Auto-scroll"),
    ("General", "Return playhead to start position on stop"),
    ("Appearance", "Brightness"),
    ("Appearance", "Interface size"),
    ("Appearance", "Saturation"),
    ("Appearance", "Colour theme"),
    ("Audio Channel Mapping", "Left channel"),
    ("Audio Channel Mapping", "Right channel"),
    ("Audio Hardware", "Default Output"),
    ("Audio Hardware", "Default Input"),
    ("Audio Hardware", "MIDI In"),
    ("Audio Hardware", "MIDI Out"),
    ("Auto Save", "Automatically save backup copies"),
    ("Control Surface", "Device class"),
    ("Data", "Dither"),
    ("Data", "Smooth delete and cut boundaries"),
    ("Effects", "Default mix"),
    ("Effects", "Use several processor cores"),
    ("Effects", "Most cores to use"),
    ("Effects", "Graphics card (GPU) drawing"),
    ("Effects", "Scan for plug-ins on start-up"),
    ("Markers & Metadata", "Snap to markers"),
    ("Media & Disk Cache", "Save peak files"),
    ("Media & Disk Cache", "Temporary folder"),
    ("Memory", "History limit"),
    ("Memory", "Undo steps"),
    ("General", "Default save location"),
    ("Multitrack", "Keyframe size"),
    ("Multitrack", "Keyframe hover size"),
    ("Multitrack", "Handle size"),
    ("Multitrack", "Handle line width"),
    ("Multitrack", "Selected keyframe colour"),
    ("Multitrack", "Snapping line colour"),
    ("Control Surface", "MCP (AI assistants)"),
    ("Control Surface", "Access token"),
    ("Control Surface", "Ask me before each change"),
    ("Multitrack", "Keyframe grab distance"),
    ("Multitrack", "Default track height"),
    ("Multitrack", "Track Input/Output button height"),
    ("Multitrack", "Automation lane height"),
    ("Multitrack", "Warn when a .sesx save cannot hold curves"),
    ("Multitrack", "Conversion accuracy"),
    ("Multitrack Clips", "Automatic crossfades"),
    ("Multitrack Clips", "Default crossfade curve"),
    ("Playback and Recording", "Pre-roll"),
    ("Playback and Recording", "Post-roll"),
    ("Playback and Recording", "Recordings folder"),
    ("Spectral Displays", "Windowing function"),
    ("Spectral Displays", "Resolution"),
    ("Spectral Displays", "Decibel range"),
    ("Spectral Displays", "Logarithmic frequency scale"),
    ("Spectral Displays", "Keep selection height when moving"),
    ("Spectral Displays", "Pitch display range"),
    ("Time Display", "Frames per second"),
    ("Video", "Video preview"),
    ("Video", "Preview quality"),
    ("Video", "Video decoder"),
    ("Video", "Download a free decoder"),
    ("Video", "Decoder executable"),
    ("Video", "Decoder folder"),
    ("Video", "Decoder folders"),
    ("Video", "Detect decoder"),
    ("Video", "Free decoder repositories"),
];

/// Settings shown on a page that nothing reads yet (kept so a later version can pick them up).
const NOT_CONNECTED: &[(&str, &str)] = &[
    ("Control Surface", "Device class (MIDI devices open in Audio Hardware, but no control surface protocol is supported yet)"),
    ("Effects", "parallel effects"),
];

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    craft_ui::display::Text::new(title.to_owned()).role(craft_ui::style::TypeRole::BodyStrong).show(ui);
    ui.add_space(2.0);
}

fn note(ui: &mut egui::Ui, t: &str) {
    craft_ui::display::Text::new(t.to_owned())
        .role(craft_ui::style::TypeRole::Caption)
        .shade(craft_ui::display::Shade::Muted)
        .show(ui);
}

/// The name column of a preference row (190 points, as the classic rows were).
fn pref_label(ui: &mut egui::Ui, t: impl Into<String>) {
    let t: String = t.into();
    ui.allocate_ui_with_layout(vec2(190.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        craft_ui::display::Text::new(t.clone()).sample(t).show(ui);
    });
}

/// Plain text in a preference row.
fn pref_text(ui: &mut egui::Ui, t: impl Into<String>) {
    let t: String = t.into();
    craft_ui::display::Text::new(t.clone()).sample(t).show(ui);
}

/// A preference slider with its name at the left; double-clicking the name puts the factory
/// default back. The slider and its number field are craft's.
fn slider(
    ui: &mut egui::Ui,
    v: &mut f32,
    default: f32,
    r: std::ops::RangeInclusive<f32>,
    label: &str,
    suffix: &str,
) {
    slider_step(ui, v, default, r, label, suffix, None);
}

/// [`slider`] moving by `step` (whole numbers: 1), so a drag gives the values the setting keeps.
fn slider_step(
    ui: &mut egui::Ui,
    v: &mut f32,
    default: f32,
    r: std::ops::RangeInclusive<f32>,
    label: &str,
    suffix: &str,
    step: Option<f64>,
) {
    ui.horizontal(|ui| {
        let lr = ui
            .allocate_ui_with_layout(vec2(190.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                craft_ui::display::Text::new(label.to_owned()).show(ui);
            })
            .response
            .rect;
        let name = ui
            .interact(lr, ui.scope_id().with(("pref_slider_name", label)), egui::Sense::click())
            .on_hover_text("Double-click to reset to the default");
        // a drag holds whatever the setting makes of the value (see `cw::held`): the whole
        // numbers of the requests-a-minute slider let go of it after one step
        let key = egui::Id::unique(("ac_pref_slider", label, ui.next_auto_id()));
        let (x, moved, ()) = crate::cw::held(ui, key, *v as f64, |ui, x| {
            let mut f = craft_ui::form::SliderField::new(label.to_owned(), Bind::bound(x), *r.start() as f64..=*r.end() as f64)
                .layout(craft_ui::form::SliderFieldLayout::Inline);
            if let Some(s) = step {
                f = f.step(s);
            }
            let unit = suffix.trim();
            if !unit.is_empty() {
                f = f.unit(unit.to_owned());
            }
            ui.allocate_ui_with_layout(vec2(300.0, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let done = f.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
            });
        });
        if name.double_clicked() {
            *v = default;
        } else if moved {
            *v = x as f32;
        }
    });
}

/// A craft checkbox that answers like the classic one: `.changed()`.
struct Checked {
    changed: bool,
}

impl Checked {
    fn changed(&self) -> bool {
        self.changed
    }
}

fn check(ui: &mut egui::Ui, v: &mut bool, label: impl Into<String>) -> Checked {
    let before = *v;
    craft_ui::choice::Checkbox::new(Bind::bound(&mut *v)).label(label.into()).show(ui);
    Checked { changed: before != *v }
}

/// A number a preference holds, of any width (counts, ports, seconds, hertz).
trait PrefNumber: Copy {
    fn to_f64(self) -> f64;
    fn from_f64(v: f64) -> Self;
}

macro_rules! pref_int {
    ($($t:ty),*) => {$(
        impl PrefNumber for $t {
            fn to_f64(self) -> f64 { self as f64 }
            fn from_f64(v: f64) -> Self { v.round() as $t }
        }
    )*};
}
pref_int!(u8, u16, u32, u64, usize, i32, i64);

impl PrefNumber for f32 {
    fn to_f64(self) -> f64 {
        self as f64
    }
    fn from_f64(v: f64) -> Self {
        v as f32
    }
}

impl PrefNumber for f64 {
    fn to_f64(self) -> f64 {
        self
    }
    fn from_f64(v: f64) -> Self {
        v
    }
}

/// A craft number field over a preference, held to `lo..=hi`, with its unit after it.
fn num_field<T: PrefNumber>(ui: &mut egui::Ui, label: &str, v: &mut T, lo: f64, hi: f64, unit: &str) {
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    // a scrub holds whatever the setting makes of the value (see `cw::held`)
    let key = egui::Id::unique(("ac_pref_number", label, ui.next_auto_id()));
    let (n, ()) = crate::cw::held_opt(ui, key, v.to_f64(), |ui, n| {
        let mut f = craft_ui::text::NumberField::new(label.to_owned(), Bind::bound(n))
            .range(lo..=hi)
            .sizing(craft_ui::contract::Sizing::Content);
        let unit = unit.trim();
        if !unit.is_empty() {
            f = f.unit(unit.to_owned());
        }
        let done = f.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
    });
    if let Some(x) = n {
        *v = T::from_f64(crate::audio::fit(x, lo, hi));
    }
}

/// A craft select over a preference's choices.
fn pick<T: Clone + PartialEq + Send + Sync + 'static>(ui: &mut egui::Ui, label: &str, v: &mut T, entries: Vec<Entry<T>>) {
    craft_ui::pickers::Select::new(label.to_owned(), Bind::bound(&mut *v), &entries)
        .sizing(craft_ui::contract::Sizing::Content)
        .show(ui);
}

/// Which Video decoder choice shows: "other" while the person chose it (`other`), else worked
/// out from the path ("auto" when empty, a found decoder's path, or "other").
pub(crate) fn decoder_choice(path: &str, list: &[std::path::PathBuf], other: bool) -> String {
    let path = path.trim();
    if other {
        "other".into()
    } else if path.is_empty() {
        "auto".into()
    } else if list.iter().any(|d| std::path::Path::new(path) == d) {
        path.to_string()
    } else {
        "other".into()
    }
}

/// A Video decoder choice made: the path it sets, and (whether "Other" is now chosen, whether
/// the path box takes the cursor). "Other" keeps the path and puts the cursor there: it
/// snapped back to the old choice and did nothing (ISSUES.md #336).
pub(crate) fn decoder_pick(choice: &str, path: &mut String) -> (bool, bool) {
    match choice {
        "auto" => {
            path.clear();
            (false, false)
        }
        "other" => (true, true),
        p => {
            *path = p.to_string();
            (false, false)
        }
    }
}

/// A craft text field over a preference; `hint` shows while it is empty, `rows` > 1 makes it
/// several lines tall. Returns the field's response.
fn text_field(ui: &mut egui::Ui, v: &mut String, hint: &str, width: f32, rows: usize) -> egui::Response {
    let mut f = craft_ui::text::TextField::new("Text", Bind::bound(&mut *v));
    if !hint.is_empty() {
        f = f.placeholder(hint.to_owned());
    }
    if width > 0.0 {
        f = f.width_chars((width / 8.0).round().clamp(6.0, 80.0) as u16);
    }
    if rows > 1 {
        f = f.lines(rows);
    }
    f.show(ui).response.clone()
}

/// A row of the category list: a full-width craft button, the current category in the accent's
/// soft fill.
fn category_button(ui: &mut egui::Ui, label: &str, current: bool) -> egui::Response {
    use craft_theme::variant::{Emphasis, Tone, Variant};
    let variant = if current { Variant::look(Emphasis::Soft, Tone::Accent) } else { Variant::GHOST };
    craft_ui::buttons::Button::new(label.to_owned())
        .variant(variant)
        .sizing(craft_ui::contract::Sizing::FillWidth)
        .align(craft_ui::primitives::HAlign::Start)
        .show(ui)
        .response
        .clone()
}

/// The factory settings, for the sliders' double-click reset.
fn defaults() -> &'static Prefs {
    static D: std::sync::LazyLock<Prefs> = std::sync::LazyLock::new(Prefs::default);
    &D
}

impl App {
    /// Open the Preferences window at a category.
    pub fn open_prefs(&mut self, category: &str) {
        let i = CATEGORIES
            .iter()
            .position(|c| c.eq_ignore_ascii_case(category))
            .unwrap_or(0);
        self.prefs_before = Some(self.prefs.clone());
        self.prefs_edit = Some((self.prefs.clone(), i, String::new()));
        // "Other:" picked in a window cancelled before shows only while it is the setting
        // (ISSUES #347)
        self.extra.video_other = false;
    }

    pub fn prefs_window(&mut self, ctx: &egui::Context) {
        // the older single Preferences dialog (opened by "Audio Hardware..." buttons) is now the
        // Audio Hardware page of this window
        if matches!(self.dialog, Some(Dialog::Preferences)) {
            self.dialog = None;
            self.open_prefs("Audio Hardware");
        }
        let Some((mut p, mut cat, mut query)) = self.prefs_edit.take() else {
            return;
        };
        let (mut ok, mut cancel, mut reset) = (false, false, false);
        let mut open = true;
        let mut __shut = false;
        // a field being typed in or an open list takes this frame's Escape for itself: it never
        // cancels the whole window (ISSUES.md #451)
        // (the search field has the keys from the start: with nothing typed in it, Esc still
        // closes the window)
        let typing = ctx.text_edit_focused() || ctx.egui_wants_keyboard_input();
        let list_open = egui::Popup::is_any_open(ctx) || craft_ui::runtime::overlay::any_open(ctx, craft_ui::runtime::overlay::OpenFilter::Keys);
        // which field has the keys: the search, or another one (a folder, the port). Esc in
        // another field never cancels the window (it reverted every change), and only Esc in
        // the search clears the search (ISSUES.md #616)
        let focused = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).map(|r| r.rect);
        let inside = |area: Option<egui::Rect>| focused.zip(area).is_some_and(|(f, a)| a.expand(2.0).contains_rect(f));
        let other_field = typing && inside(self.extra.prefs_window_rect) && !inside(self.extra.prefs_search_rect);
        let esc_held = list_open || other_field || !query.is_empty();
        let mut search_rect: Option<egui::Rect> = None;
        let query_before = query.clone();
        let win = egui::Window::new("Preferences")
            .id(egui::Id::unique("preferences_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .title_bar(false).frame(crate::cw::window_frame(ctx)).show(ctx, |ui| {
            if crate::cw::window_header(ui, "Preferences", true) { __shut = true; }
                ui.set_width(740.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(196.0);
                        let sr = ui.allocate_ui_with_layout(vec2(196.0, 26.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            craft_ui::text::TextField::search("Search Preferences", Bind::bound(&mut query)).show(ui);
                        });
                        search_rect = Some(sr.response.rect);
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(theme::panel_header())
                            .corner_radius(crate::theme::ROUND)
                            .inner_margin(4)
                            .show(ui, |ui| {
                                ui.set_width(186.0);
                                ui.set_min_height(420.0);
                                ui.spacing_mut().item_spacing.y = 1.0;
                                let q = query.trim().to_lowercase();
                                if q.is_empty() {
                                    for (i, c) in CATEGORIES.iter().enumerate() {
                                        if category_button(ui, c, i == cat).clicked() {
                                            cat = i;
                                        }
                                    }
                                } else {
                                    let found: Vec<&(&str, &str)> = SEARCH
                                        .iter()
                                        .filter(|(c, l)| {
                                            l.to_lowercase().contains(&q)
                                                || c.to_lowercase().contains(&q)
                                        })
                                        .collect();
                                    if found.is_empty() {
                                        note(ui, "No settings found");
                                    }
                                    for (c, l) in found {
                                        if category_button(ui, l, false).clicked() {
                                            cat =
                                                CATEGORIES.iter().position(|x| x == c).unwrap_or(0);
                                            query.clear();
                                        }
                                        note(ui, c);
                                    }
                                }
                            });
                    });
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.set_width(520.0);
                        craft_ui::display::Text::new(CATEGORIES[cat.min(CATEGORIES.len() - 1)])
                            .role(craft_ui::style::TypeRole::Title)
                            .show(ui);
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .id_salt(("prefs_page", cat))
                            .max_height(420.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                self.prefs_page(ui, &mut p, cat);
                            });
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if craft_ui::buttons::Button::new("Reset Preferences")
                        .tooltip("Every preference back to its default (Cancel undoes it)")
                        .show(ui)
                        .clicked()
                    {
                        reset = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if craft_ui::buttons::Button::new("OK").variant(craft_theme::variant::Variant::PRIMARY).show(ui).clicked() {
                            ok = true;
                        }
                        if craft_ui::buttons::Button::new("Cancel").show(ui).clicked() {
                            cancel = true;
                        }
                        ui.add_space(12.0);
                        let can_next = cat + 1 < CATEGORIES.len();
                        if craft_ui::buttons::Button::new("Next").enabled(can_next).show(ui).clicked() && can_next {
                            cat += 1;
                        }
                        let can_prev = cat > 0;
                        if craft_ui::buttons::Button::new("Previous").enabled(can_prev).show(ui).clicked() && can_prev {
                            cat -= 1;
                        }
                    });
                });
            });
        self.extra.prefs_window_rect = win.map(|w| w.response.rect);
        if __shut { open = false; }
        if reset {
            p = Prefs::default();
        }
        if ok {
            self.prefs_before = None;
            self.apply_prefs(p);
            return;
        }
        self.extra.prefs_search_rect = search_rect;
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape)) || craft_ui::runtime::keys::escape_mods(ctx).is_some();
        // Esc in the search field clears the search (if the field left it), and keeps the window
        // (an Esc that closed a list, or left another field, leaves the search as it is)
        if esc && !other_field && !list_open && query == query_before && !query.is_empty() {
            query.clear();
        }
        let escaped = esc && !esc_held && query == query_before;
        if cancel || !open || escaped {
            // Cancel: undo the changes that were already showing
            if let Some(before) = self.prefs_before.take()
                && before != self.prefs {
                    self.apply_prefs_live(before);
                }
            self.device_lists = None;
            return;
        }
        // Every change shows at once. The interface size waits until the mouse button is let go,
        // so the window doesn't rescale under a slider that is still being dragged.
        let mut live = p.clone();
        if ctx.input(|i| i.pointer.any_down()) {
            live.ui_scale = self.prefs.ui_scale;
        }
        if live != self.prefs {
            self.apply_prefs_live(live);
        }
        self.prefs_edit = Some((p, cat, query));
    }

    /// Preferences the interface itself follows (interface size, tool tips); applied when they
    /// change, so Ctrl+wheel/keyboard zoom in between is not fought every frame.
    pub fn apply_ui_prefs(&self, ctx: &egui::Context) {
        let key = egui::Id::unique("ac_applied_ui_prefs");
        let want = (
            self.prefs.ui_scale.clamp(0.75, 2.0),
            self.prefs.show_tooltips,
        );
        if ctx.data(|d| d.get_temp::<(f32, bool)>(key)) == Some(want) {
            return;
        }
        ctx.data_mut(|d| d.insert_temp(key, want));
        if (ctx.zoom_factor() - want.0).abs() > 0.001 {
            ctx.set_zoom_factor(want.0);
        }
        ctx.all_styles_mut(|s| s.interaction.tooltip_delay = if want.1 { 0.5 } else { f32::MAX });
    }

    /// OK: keep the new preferences, use them and save them.
    pub fn apply_prefs(&mut self, p: Prefs) {
        self.apply_prefs_live(p);
        prefs::save(&self.prefs);
        self.device_lists = None;
        self.status = "Preferences saved".into();
    }

    /// Use preferences right away (while the Preferences window is open), without saving them.
    pub fn apply_prefs_live(&mut self, mut p: Prefs) {
        // the devices switch at once in Audio Hardware, not on OK: keep what is open now
        p.audio_output = self.engine.out_choice.clone().unwrap_or_default();
        p.audio_input = self.engine.in_choice.clone().unwrap_or_default();
        p.extra_outputs = self.engine.extra_outs.clone();
        p.extra_inputs = self.engine.extra_ins.clone();
        // so do the MIDI devices
        p.midi_input = self.prefs.midi_input.clone();
        p.midi_output = self.prefs.midi_output.clone();
        let theme_changed = p.color_theme != theme::theme_kind()
            || p.brightness != self.prefs.brightness
            || p.saturation != self.prefs.saturation;
        theme::set_adjust(p.brightness, p.saturation);
        theme::set_snap_override(p.snap_line_color);
        crate::par::set_limit(p.fx_parallel, p.cpu_threads);
        self.engine.lock().out_map = [
            p.map_left.max(1) as usize - 1,
            p.map_right.max(1) as usize - 1,
        ];
        if p.video_resolution != crate::video::preview_res() {
            crate::video::set_preview_res(p.video_resolution);
            // the playing picture and the paused frame are decoded again at the new size
            self.extra.play_stream = None;
            if let Some(s) = &mut self.extra.seeker {
                s.asked = None;
            }
        }
        self.return_on_stop = p.return_on_stop;
        prefs::set_live(&p);
        theme::set_theme(p.color_theme);
        if theme_changed {
            if let Some(ctx) = self.engine.ctx.as_ref() {
                theme::setup(ctx);
            }
            self.status = format!("Theme: {}", theme::theme_name(p.color_theme as usize));
        }
        if p.video_decoder_exe != self.prefs.video_decoder_exe {
            crate::ffmpeg::set_selected(Some(std::path::PathBuf::from(&p.video_decoder_exe)));
        }
        self.time_format = crate::app::TimeFormat::from_index(p.time_format);
        self.prefs = p;
    }

    fn prefs_page(&mut self, ui: &mut egui::Ui, p: &mut Prefs, cat: usize) {
        let name = CATEGORIES.get(cat).copied().unwrap_or("General");
        // settings on this page that are saved but that nothing in this version reads yet
        if let Some((_, list)) = NOT_CONNECTED.iter().find(|(c, _)| *c == name) {
            note(ui, &format!("Not connected yet in this version: {list}."));
            ui.add_space(4.0);
        }
        match name {
            "General" => {
                check(ui, &mut p.show_tooltips, "Show tool tips");
                slider(
                    ui,
                    &mut p.zoom_factor,
                    defaults().zoom_factor,
                    0.25..=4.0,
                    "Mouse wheel zoom factor",
                    "x",
                );
                ui.horizontal(|ui| {
                    pref_label(ui, "Auto-scroll during playback");
                    {
                        let mut __entries = Vec::new();

                            for (i, n) in ["Page by page", "Centered", "Off"].iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_scroll", &mut p.auto_scroll_mode, __entries);
                    }
                });
                check(ui, &mut p.return_on_stop, "Return playhead to start position on stop");
                check(ui, &mut p.open_last_session, "Open the last session on start-up");
                // Where new files and sessions are saved by default: a default location,
                // or the folder of the first imported file / the last file saved.
                ui.horizontal(|ui| {
                    pref_label(ui, "Default save location");
                    let names = [
                        "A default location",
                        "Where the first imported file is",
                        "Where the last file was saved",
                    ];
                    {
                        let mut __entries = Vec::new();

                            for (i, n) in names.iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_dsv", &mut p.default_save_mode, __entries);
                    }
                });
                if p.default_save_mode == 0 {
                    ui.horizontal(|ui| {
                        pref_label(ui, "Location");
                        text_field(ui, &mut p.default_save_folder, "(Documents/AudioCraft)", 220.0, 1);
                        if craft_ui::buttons::Button::new("Browse...").show(ui).clicked()
                            && let Some(d) = rfd::FileDialog::new().ask_folder() {
                                p.default_save_folder = d.to_string_lossy().to_string();
                            }
                    });
                }
                note(ui, "Where new files and sessions are saved by default.");
            }
            "Appearance" => {
                slider(
                    ui,
                    &mut p.brightness,
                    defaults().brightness,
                    -1.0..=1.0,
                    "Brightness",
                    "",
                );
                slider(
                    ui,
                    &mut p.ui_scale,
                    defaults().ui_scale,
                    0.75..=2.0,
                    "Interface size",
                    "x",
                );
                slider(
                    ui,
                    &mut p.saturation,
                    defaults().saturation,
                    0.0..=1.5,
                    "Saturation",
                    "",
                );
                // PhotoCraft-style theme picker: a small preview card per theme, the dark ones
                // and the light ones in their own rows; a click switches at once
                section(ui, "Theme");
                for (title, dark) in [("Dark themes", true), ("Light themes", false)] {
                    note(ui, title);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for i in 0..theme::theme_count() {
                            if theme::theme_is_dark(i) != dark {
                                continue;
                            }
                            if theme::theme_card(ui, i, p.color_theme as usize == i).clicked() {
                                p.color_theme = i as u8;
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
                if theme::theme_low_contrast(p.color_theme as usize) {
                    let (body, _) = theme::theme_contrast(p.color_theme as usize);
                    craft_ui::display::Text::new(format!(
                        "\u{25cf} This theme has lower contrast text ({body:.1}:1). It stays readable; pick another theme if text looks faint."
                    ))
                    .role(craft_ui::style::TypeRole::Caption)
                    .tone(craft_theme::variant::Tone::Warn)
                    .show(ui);
                }
                note(
                    ui,
                    "AudioCraft is our usual look and Audition Dark a deeper charcoal; the others come from PhotoCraft and VectorCraft. Every change shows at once; Cancel puts the old look back. Ctrl+= and Ctrl+- zoom too.",
                );
            }
            "Audio Channel Mapping" => {
                let outs = self.engine.lock().out_channels.max(1);
                let ins = self.engine.input_channel_count();
                note(
                    ui,
                    &format!(
                        "Your output device has {outs} channel{}, your input device {ins}.",
                        if outs == 1 { "" } else { "s" }
                    ),
                );
                section(ui, "Master output");
                note(ui, "The outputs the Master's Left and Right play on.");
                let top = outs.clamp(2, 64) as u8;
                for (lbl, v) in [
                    ("Left channel", &mut p.map_left),
                    ("Right channel", &mut p.map_right),
                ] {
                    ui.horizontal(|ui| {
                        pref_label(ui, lbl);
                        num_field(ui, "Output", v, (1) as f64, (top) as f64, "");
                    });
                }
                section(ui, "Tracks");
                note(
                    ui,
                    "Each track records from the input in its input menu (a stereo pair or one mono input) and plays through the Master, or straight to an output pair of its own (its output menu > Hardware output: live playback only, mixdowns and exports keep every track).",
                );
            }
            "Audio Hardware" => self.prefs_audio_hardware(ui, p),
            "Auto Save" => {
                note(
                    ui,
                    "Backups go to a Backups folder beside the session (or into AudioCraft's own folder for a session never saved), as name_backup_time.acsession, whenever the session has changed. Audio never saved is left out of a backup.",
                );
                check(ui, &mut p.autosave_on, "Automatically save backup copies every");
                ui.add_enabled_ui(p.autosave_on, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(24.0);
                        num_field(ui, "Value", &mut p.autosave_minutes, (1) as f64, (120) as f64, " minutes");
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(24.0);
                        pref_text(ui, "Keep at most");
                        num_field(ui, "Value", &mut p.autosave_keep, (1) as f64, (100) as f64, " backups");
                    });
                });
            }
            "Control Surface" => {
                ui.horizontal(|ui| {
                    pref_label(ui, "Device class");
                    {
                        let mut __entries = Vec::new();

                            for n in ["None", "Mackie Control", "Generic MIDI"] {
                                __entries.push(Entry::new(n.to_string(), (n).to_string()));
                            }
                        
                        pick(ui, "pf_cs", &mut p.control_surface, __entries);
                    }
                });
                note(ui, "No control surface is connected.");
                self.mcp_prefs(ui, p);
            }
            "Data" => {
                check(ui, &mut p.dither_on, "Dither when converting to a lower bit depth");
                note(ui, "Triangular dither added when WAV, AIFF or FLAC is written at 8, 16 or 24 bits.");
                slider(
                    ui,
                    &mut p.dither_depth,
                    defaults().dither_depth,
                    0.5..=2.0,
                    "Dither depth",
                    " bits",
                );
                check(ui, &mut p.interpret_float_clip, "Clip 32-bit float values above 0 dBFS on open");
                check(ui, &mut p.smooth_edit_crossfade, "Smooth delete and cut boundaries");
                slider(
                    ui,
                    &mut p.smooth_delete_ms,
                    defaults().smooth_delete_ms,
                    0.0..=50.0,
                    "Crossfade length",
                    " ms",
                );
            }
            "Effects" => {
                check(ui, &mut p.fx_parallel, "Use several processor cores");
                note(
                    ui,
                    &format!(
                        "An export or mixdown renders its tracks side by side, and stretching, pitch shifting and resampling share the work out. Live playback stays on one core, so it never waits on the others. This computer has {} cores.",
                        crate::par::cores()
                    ),
                );
                let mut cores = p.cpu_threads as f32;
                slider_step(ui, &mut cores, 0.0, 0.0..=crate::par::cores().min(32) as f32, "Most cores to use (0: all)", "", Some(1.0));
                p.cpu_threads = cores.round().max(0.0) as u32;
                check(ui, &mut p.gpu_renderer, "Draw through the graphics card's own interface (Direct3D 12, Vulkan or Metal)");
                note(
                    ui,
                    "Off: OpenGL, which starts fastest and is accelerated by the graphics card as well. On: wgpu, which may draw large waveforms and spectra more smoothly on some cards. Takes effect when AudioCraft starts again. The effects themselves run on the processor (as vector instructions); a graphics card would add delay to live sound.",
                );
                slider(
                    ui,
                    &mut p.fx_default_mix,
                    defaults().fx_default_mix,
                    0.0..=100.0,
                    "Default mix of new effects",
                    " %",
                );
                check(ui, &mut p.plugin_scan_start, "Scan for plug-ins on start-up");
                note(
                    ui,
                    "Shows the plug-ins found by the last scan as soon as AudioCraft opens, without loading them (that kept opening and closing fast); a plug-in loads when it is first used. Rescan in the effects menus looks for new ones.",
                );
                check(ui, &mut p.dock_plugin_editors, "Open VST3 and CLAP plug-in windows in the Plug-ins panel");
            }
            "Markers & Metadata" => {
                check(ui, &mut p.marker_snap, "Snap to markers");
                ui.horizontal(|ui| {
                    pref_label(ui, "New marker name");
                    text_field(ui, &mut p.marker_name_prefix, "", 0.0, 1);
                });
            }
            "Media & Disk Cache" => {
                check(ui, &mut p.save_peak_files, "Save peak files");
                note(
                    ui,
                    "Waveform peaks of opened files are kept in a media cache in the temporary folder, so a file opens faster the next time; the oldest go first when the cache passes its limit. The temporary folder also holds exports in progress and speech takes.",
                );
                ui.horizontal(|ui| {
                    pref_label(ui, "Temporary folder");
                    text_field(ui, &mut p.temp_folder, "(system default)", 220.0, 1);
                    if craft_ui::buttons::Button::new("Browse...").show(ui).clicked()
                        && let Some(d) = rfd::FileDialog::new().ask_folder() {
                            p.temp_folder = d.to_string_lossy().to_string();
                        }
                });
                slider(
                    ui,
                    &mut p.cache_limit_gb,
                    defaults().cache_limit_gb,
                    1.0..=200.0,
                    "Cache limit",
                    " GB",
                );
            }
            "Memory" => {
                section(ui, "Undo and history");
                ui.horizontal(|ui| {
                    pref_label(ui, "History limit");
                    num_field(ui, "Value", &mut p.history_limit, (10) as f64, (100000) as f64, " steps");
                });
                ui.horizontal(|ui| {
                    pref_label(ui, "Undo steps");
                    num_field(ui, "Value", &mut p.undo_steps, (1) as f64, (100000) as f64, "");
                });
            }
            "Multitrack" => {
                section(ui, "Keyframes and handles");
                note(
                    ui,
                    "Sizes of the keyframes on clip envelopes, automation lanes and fades, and of the curve handles the Direct Selection tool (A) shows.",
                );
                slider(
                    ui,
                    &mut p.keyframe_size,
                    defaults().keyframe_size,
                    2.0..=16.0,
                    "Keyframe size",
                    " px",
                );
                slider(
                    ui,
                    &mut p.keyframe_hover_scale,
                    defaults().keyframe_hover_scale,
                    1.0..=3.0,
                    "Keyframe hover size",
                    "x",
                );
                slider(
                    ui,
                    &mut p.keyframe_hit_radius,
                    defaults().keyframe_hit_radius,
                    3.0..=16.0,
                    "Keyframe grab distance",
                    " px",
                );
                slider(
                    ui,
                    &mut p.handle_size,
                    defaults().handle_size,
                    2.0..=14.0,
                    "Handle size",
                    " px",
                );
                slider(
                    ui,
                    &mut p.handle_line,
                    defaults().handle_line,
                    0.5..=4.0,
                    "Handle line width",
                    " px",
                );
                ui.horizontal(|ui| {
                    pref_label(ui, "Selected keyframe colour");
                    let mut c = p.keyframe_selected_color;
                    if theme::colour_button(ui, "keyframe_selected_colour", &mut c) {
                        p.keyframe_selected_color = c;
                    }
                });
                // a live preview of the sizes
                let (r, _) = ui.allocate_exact_size(vec2(300.0, 46.0), egui::Sense::hover());
                let pnt = ui.painter();
                pnt.rect_filled(r, 0.0, theme::auto_lane());
                let y = r.center().y;
                let pts = [
                    egui::pos2(r.left() + 30.0, y + 10.0),
                    egui::pos2(r.left() + 110.0, y - 8.0),
                    egui::pos2(r.left() + 190.0, y + 6.0),
                    egui::pos2(r.left() + 270.0, y - 4.0),
                ];
                pnt.add(egui::Shape::line(
                    pts.to_vec(),
                    egui::Stroke::new(1.2, crate::ui_multi::VOL_COL),
                ));
                let sel = egui::Color32::from_rgb(
                    p.keyframe_selected_color[0],
                    p.keyframe_selected_color[1],
                    p.keyframe_selected_color[2],
                );
                let hs = p.handle_size.clamp(2.0, 14.0);
                pnt.line_segment(
                    [pts[2] - vec2(26.0, -6.0), pts[2] + vec2(26.0, -6.0)],
                    egui::Stroke::new(p.handle_line.clamp(0.5, 4.0), crate::ui_multi::VOL_COL),
                );
                for h in [pts[2] - vec2(26.0, -6.0), pts[2] + vec2(26.0, -6.0)] {
                    pnt.circle(
                        h,
                        hs * 0.5,
                        crate::theme::gray(20),
                        egui::Stroke::new(1.0, crate::ui_multi::VOL_COL),
                    );
                }
                for (i, q) in pts.iter().enumerate() {
                    let ks = p.keyframe_size.clamp(2.0, 16.0);
                    crate::keys::paint_key(
                        pnt,
                        *q,
                        crate::ui_multi::VOL_COL,
                        if i == 1 {
                            ks * p.keyframe_hover_scale.clamp(1.0, 3.0)
                        } else {
                            ks
                        },
                        i == 1,
                        i == 2,
                        i == 2,
                        sel,
                        true,
                    );
                }
                note(
                    ui,
                    "Normal \u{2022} under the pointer \u{2022} selected with handles \u{2022} normal",
                );
                section(ui, "Tracks");
                slider(
                    ui,
                    &mut p.default_track_height,
                    defaults().default_track_height,
                    40.0..=300.0,
                    "Default track height",
                    " px",
                );
                slider(
                    ui,
                    &mut p.track_io_button_height,
                    defaults().track_io_button_height,
                    14.0..=40.0,
                    "Track Input/Output button height",
                    " px",
                );
                slider(
                    ui,
                    &mut p.default_lane_height,
                    defaults().default_lane_height,
                    40.0..=400.0,
                    "Automation lane height",
                    " px",
                );
                slider(
                    ui,
                    &mut p.snapping_distance_px,
                    defaults().snapping_distance_px,
                    0.0..=100.0,
                    "Snapping distance",
                    " px",
                );
                note(
                    ui,
                    "How far apart two clips have to be before a drag with Snapping on snaps them together.",
                );
                // the snapping line's colour: the theme's contrast colour until picked
                ui.horizontal(|ui| {
                    pref_label(ui, "Snapping line colour");
                    let t = theme::theme_snap_line();
                    let mut c = p.snap_line_color.unwrap_or([t.r(), t.g(), t.b()]);
                    if theme::colour_button(ui, "snap_line_colour", &mut c) {
                        p.snap_line_color = Some(c);
                    }
                    if p.snap_line_color.is_some() {
                        if craft_ui::buttons::Button::new("Theme colour").tooltip("Go back to the theme's contrast colour").show(ui)
                            .clicked()
                        {
                            p.snap_line_color = None;
                        }
                    } else {
                        note(ui, "theme");
                    }
                });
                section(ui, "Snapping targets");
                check(ui, &mut p.snap_time_display, "Time display (the ruler's labelled marks)");
                check(ui, &mut p.snap_clip_starts, "Clip starts");
                check(ui, &mut p.snap_clip_ends, "Clip ends");
                check(ui, &mut p.marker_snap, "Markers");
                check(ui, &mut p.snap_playhead, "Playhead");
                check(ui, &mut p.snap_session_start, "Session start (0:00)");
                section(ui, "Pre-render");
                check(ui, &mut p.pre_render_tracks, "Pre-render track effects by default");
                slider(
                    ui,
                    &mut p.prerender_cap_mb,
                    defaults().prerender_cap_mb,
                    16.0..=16384.0,
                    "Pre-render cache cap",
                    " MB",
                );
                slider(
                    ui,
                    &mut p.prerender_ahead_s,
                    defaults().prerender_ahead_s,
                    1.0..=600.0,
                    "Render ahead of the playhead",
                    " s",
                );
                slider(
                    ui,
                    &mut p.prerender_behind_s,
                    defaults().prerender_behind_s,
                    0.0..=600.0,
                    "Keep behind the playhead",
                    " s",
                );
                slider(
                    ui,
                    &mut p.prerender_max_tail_s,
                    defaults().prerender_max_tail_s,
                    0.0..=120.0,
                    "Longest effect tail",
                    " s",
                );
                note(
                    ui,
                    "Pre-rendered tracks share the cache cap. When a track's whole render fits its share, the whole session is rendered; otherwise the render follows the playhead, this far ahead and behind. Each render continues past the last clip until its effects (a reverb tail) have died away, up to the longest tail.",
                );
                section(ui, "Audition compatibility (.sesx)");
                check(ui, &mut p.warn_sesx_compat, "Warn when a .sesx save cannot hold curves or shaped fades");
                slider(
                    ui,
                    &mut p.sesx_bake_tolerance_db,
                    defaults().sesx_bake_tolerance_db,
                    0.05..=2.0,
                    "Conversion accuracy",
                    " dB",
                );
                note(
                    ui,
                    "When curves are converted for Audition, the keyframes written stay within this many dB of the curve (smaller = more keyframes).",
                );
            }
            "Multitrack Clips" => {
                check(ui, &mut p.auto_crossfade, "Create crossfades automatically where clips overlap");
                ui.horizontal(|ui| {
                    pref_label(ui, "Default crossfade curve");
                    {
                        let mut __entries = Vec::new();

                            for (i, n) in prefs::CROSSFADE_CURVES.iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_xf", &mut p.default_crossfade_curve, __entries);
                    }
                });
                check(ui, &mut p.clip_fade_points_smooth, "Smooth curves through fade points");
                check(ui, &mut p.play_overlap, "Play overlapped portions of clips");
                note(
                    ui,
                    "Click a fade or crossfade line to add a point; drag points to shape it, double-click one to remove it.",
                );
            }
            "Playback and Recording" => {
                slider(
                    ui,
                    &mut p.preroll_s,
                    defaults().preroll_s,
                    0.0..=10.0,
                    "Pre-roll",
                    " s",
                );
                slider(
                    ui,
                    &mut p.postroll_s,
                    defaults().postroll_s,
                    0.0..=10.0,
                    "Post-roll",
                    " s",
                );
                check(ui, &mut p.record_punch, "Punch in on the time selection when recording");
                check(ui, &mut p.stop_at_end, "Stop playback at the end (Multitrack: after the last clip, once effect tails have died away)");
                note(
                    ui,
                    "Pre-roll and post-roll: Play with Pre-roll and Post-roll (Ctrl+Shift+Space, or from the Command Palette), and around a punch-in. Punch in: with a time selection, Record starts the pre-roll before it, keeps only the selection, and stops after the post-roll.",
                );
                section(ui, "Recordings Folder");
                ui.horizontal(|ui| {
                    let shown = p.recordings_dir().display().to_string();
                    craft_ui::display::Text::new(shown.clone()).sample(shown).role(craft_ui::style::TypeRole::Mono).show(ui);
                    if craft_ui::buttons::Button::new("Browse...").show(ui).clicked()
                        && let Some(d) = rfd::FileDialog::new()
                            .set_directory(p.recordings_dir())
                            .ask_folder()
                        {
                            p.recordings_folder = d.display().to_string();
                        }
                    let custom_dir = !p.recordings_folder.is_empty();
                    if craft_ui::buttons::Button::new("Default").enabled(custom_dir).show(ui).clicked() && custom_dir {
                        p.recordings_folder.clear();
                    }
                });
                note(
                    ui,
                    "Every take is saved here as a WAV file as soon as recording stops, so nothing recorded is lost even if it is never saved again.",
                );
            }
            "Spectral Displays" => {
                section(ui, "Spectral Frequency Display");
                ui.horizontal(|ui| {
                    pref_label(ui, "Windowing function");
                    {
                        let mut __entries = Vec::new();

                            for (i, n) in prefs::SPEC_WINDOWS.iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_win", &mut p.spec_window, __entries);
                    }
                });
                ui.horizontal(|ui| {
                    pref_label(ui, "Resolution");
                    {
                        let mut __entries = Vec::new();

                            for r in prefs::SPEC_RESOLUTIONS {
                                __entries.push(Entry::new(r, (format!("{} bands", r / 2)).to_string()));
                            }
                        
                        pick(ui, "pf_res", &mut p.spec_resolution, __entries);
                    }
                });
                slider(
                    ui,
                    &mut p.spec_db_range,
                    defaults().spec_db_range,
                    40.0..=200.0,
                    "Decibel range",
                    " dB",
                );
                check(ui, &mut p.spec_log_scale, "Logarithmic frequency scale");
                check(ui, &mut p.spec_move_keep_octaves, "Keep octaves when moving a selection");
                note(
                    ui,
                    "Off (default): a moved spectral selection keeps the frequency range it covers (60-1000 Hz is 940 Hz wide wherever it goes), so on the logarithmic scale it gets thinner as it goes up and taller as it comes down. On: it keeps its octaves instead (the Hz range grows as it goes up).",
                );
                section(ui, "Spectral Pitch Display");
                ui.horizontal(|ui| {
                    pref_label(ui, "Resolution");
                    {
                        let mut __entries = Vec::new();

                            for r in prefs::PITCH_RESOLUTIONS {
                                __entries.push(Entry::new(r, (format!("{} bands", r / 2)).to_string()));
                            }
                        
                        pick(ui, "pf_pres", &mut p.pitch_resolution, __entries);
                    }
                });
                slider(
                    ui,
                    &mut p.pitch_db_range,
                    defaults().pitch_db_range,
                    30.0..=160.0,
                    "Decibel range",
                    " dB",
                );
                ui.horizontal(|ui| {
                    pref_label(ui, "Pitch display range");
                    num_field(ui, "Value", &mut p.pitch_min_hz, 20.0_f64, 2000.0_f64, " Hz");
                    pref_text(ui, "to");
                    num_field(ui, "Value", &mut p.pitch_max_hz, 60.0_f64, 8000.0_f64, " Hz");
                });
                if p.pitch_max_hz < p.pitch_min_hz * 2.0 {
                    p.pitch_max_hz = p.pitch_min_hz * 2.0;
                }
            }
            "Time Display" => {
                slider(
                    ui,
                    &mut p.frames_per_second,
                    defaults().frames_per_second,
                    1.0..=120.0,
                    "Frames per second (SMPTE)",
                    " fps",
                );
                ui.horizontal(|ui| {
                    pref_label(ui, "Time format");
                    let all = crate::app::TimeFormat::ALL;
                    {
                        let mut __entries = Vec::new();

                            for (i, (_, n)) in all.iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_tf", &mut p.time_format, __entries);
                    }
                });
                note(
                    ui,
                    "Also in View > Time Display; clicking the big time display steps through the formats.",
                );
            }
            "Video" => {
                check(ui, &mut p.video_preview, "Show video preview");
                ui.horizontal(|ui| {
                    pref_label(ui, "Preview quality");
                    {
                        let mut __entries = Vec::new();

                            for (i, n) in ["Low", "Medium", "High"].iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_vq", &mut p.video_quality, __entries);
                    }
                });
                note(
                    ui,
                    "Quality sets how many frames are cached; Low is the lightest on long clips.",
                );
                ui.horizontal(|ui| {
                    pref_label(ui, "Preview resolution");
                    {
                        let mut __entries = Vec::new();

                            for (i, n) in crate::video::RES_NAMES.iter().enumerate() {
                                __entries.push(Entry::new(i as u8, (*n).to_string()));
                            }
                        
                        pick(ui, "pf_vres", &mut p.video_resolution, __entries);
                    }
                });
                note(
                    ui,
                    "Fit to panel decodes only as many pixels as the panel shows; Native shows every pixel of the source (heaviest on 4K).",
                );
                section(ui, "Video decoder");
                note(
                    ui,
                    "The decoder reads the picture and sound of imported videos. Pick which one AudioCraft uses; Automatic takes the first one found.",
                );
                if self.extra.decoder_list.is_none() {
                    self.extra.decoder_list = Some(crate::ffmpeg::installed());
                }
                let list = self.extra.decoder_list.clone().unwrap_or_default();
                let paths: Vec<std::path::PathBuf> = list.iter().map(|d| d.path.clone()).collect();
                let current = decoder_choice(&p.video_decoder_exe, &paths, self.extra.video_other);
                let mut choice = current.clone();
                let mut browse = false;
                let mut field = None;
                craft_ui::choice::RadioGroup::new("Video decoder", Bind::bound(&mut choice)).show(ui, |ui, _| {
                    ui.vertical(|ui| {
                        craft_ui::choice::Radio::new("auto".to_string())
                            .label("Automatic (bundled first, then downloaded, then the system's)")
                            .show(ui);
                        for d in &list {
                            craft_ui::choice::Radio::new(d.path.to_string_lossy().to_string())
                                .label(d.label.clone())
                                .tooltip(d.path.display().to_string())
                                .show(ui);
                        }
                        ui.horizontal(|ui| {
                            craft_ui::choice::Radio::new("other".to_string()).label("Other:").show(ui);
                            field = Some(text_field(ui, &mut p.video_decoder_exe, "path to ffmpeg", 250.0, 1).id);
                            browse |= craft_ui::buttons::Button::new("Browse…").show(ui).clicked();
                        });
                    });
                });
                if choice != current {
                    let (other, focus) = decoder_pick(&choice, &mut p.video_decoder_exe);
                    self.extra.video_other = other;
                    if let (true, Some(id)) = (focus, field) {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                }
                if browse
                    && let Some(f) = rfd::FileDialog::new().add_filter("FFmpeg", &["exe", ""]).ask_file() {
                        p.video_decoder_exe = f.to_string_lossy().to_string();
                        self.extra.video_other = false;
                    }
                ui.horizontal(|ui| {
                    if craft_ui::buttons::Button::new("Test Selected").tooltip("Run the chosen decoder once and show its version").show(ui).clicked() {
                        let exe = crate::video::ensure_decoder(p);
                        self.video_detector_status = match exe {
                            Ok(e) => format!("{} — {}", e.display(), crate::ffmpeg::version(&e)),
                            Err(e) => e,
                        };
                    }
                    if craft_ui::buttons::Button::new("Refresh List").show(ui).clicked() {
                        self.extra.decoder_list = None;
                    }
                    if craft_ui::buttons::Button::new("Detect").tooltip("Search the folders below, the bundled copy, downloaded builds and PATH").show(ui).clicked() {
                        self.video_detector_status = match crate::video::configure_decoder(p) {
                            Ok(s) => s,
                            Err(e) => e,
                        };
                    }
                });
                if !self.video_detector_status.is_empty() {
                    note(ui, &self.video_detector_status.clone());
                }
                section(ui, "Download a free decoder");
                note(
                    ui,
                    "Free FFmpeg builds from their maintainers. Each one is installed into AudioCraft's own decoders folder and selected when it finishes.",
                );
                let busy = self.extra.download.is_some();
                if crate::ffmpeg::catalogue().is_empty() {
                    note(
                        ui,
                        "No download is offered on this system. Install FFmpeg with Homebrew (brew install ffmpeg), then pick it in the list above.",
                    );
                }
                for d in crate::ffmpeg::catalogue() {
                    ui.horizontal(|ui| {
                        let installed = list.iter().any(|i| i.label.starts_with(d.name));
                        let label = if installed { "Reinstall" } else { "Download" };
                        if craft_ui::buttons::Button::new(label).enabled(!busy).tooltip(d.url).show(ui).clicked() && !busy {
                            self.decoder_download_start(d.id);
                        }
                        pref_text(ui, d.name);
                        note(ui, d.licence);
                    });
                }
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        note(ui, &self.extra.download_status.clone());
                        if craft_ui::buttons::Button::new("Cancel").show(ui).clicked() {
                            self.extra.download_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    });
                } else if !self.extra.download_status.is_empty() {
                    note(ui, &self.extra.download_status.clone());
                    // taken as the choice once: the person can pick another one afterwards,
                    // and the folders are not scanned again every frame (REVIEW item 64)
                    if std::mem::take(&mut self.extra.download_fresh) {
                        self.extra.decoder_list = None;
                        p.video_decoder_exe = self.prefs.video_decoder_exe.clone();
                    }
                }
                note(
                    ui,
                    &format!(
                        "Decoders folder: {}",
                        crate::ffmpeg::install_root()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "none (no private data folder)".into())
                    ),
                );
                section(ui, "More places to look");
                ui.horizontal(|ui| {
                    pref_label(ui, "Decoder folder");
                    text_field(ui, &mut p.video_decoder_folder, "", 230.0, 1);
                    if craft_ui::buttons::Button::new("Browse...").show(ui).clicked()
                        && let Some(f) = rfd::FileDialog::new().ask_folder() {
                            p.video_decoder_folder = f.to_string_lossy().to_string();
                        }
                });
                pref_text(ui, "More decoder folders (one per line)");
                text_field(ui, &mut p.video_decoder_repos, "C:\\Tools\\ffmpeg\\bin\n/usr/local/bin", 430.0, 2);
            }
            _ => {}
        }
    }

    /// Output and input device choosers (they switch at once), the device and rate in use.
    /// Shared by Preferences > Audio Hardware and the Audio Hardware dialog.
    pub fn audio_device_grid(&mut self, ui: &mut egui::Ui) {
        if self.device_lists.is_none() {
            self.device_lists = Some((
                crate::engine::list_devices(false),
                crate::engine::list_devices(true),
            ));
        }
        let (outs, ins) = self.device_lists.clone().unwrap_or_default();
        let def = "(System Default)".to_string();
        let mut out_choice = self
            .engine
            .out_choice
            .clone()
            .unwrap_or_else(|| def.clone());
        let mut in_choice = self.engine.in_choice.clone().unwrap_or_else(|| def.clone());
        egui::Grid::new("prefs_hw")
            .num_columns(2)
            .spacing(vec2(12.0, 6.0))
            .show(ui, |ui| {
                pref_text(ui, "Default Output");
                {
                        let mut __entries = Vec::new();

                        __entries.push(Entry::new(def.clone(), (def.as_str()).to_string()));
                        for d in &outs {
                            __entries.push(Entry::new(d.clone(), (d).to_string()));
                        }
                    
                        pick(ui, "outdev", &mut out_choice, __entries);
                    }
                ui.end_row();
                pref_text(ui, "Default Input");
                {
                        let mut __entries = Vec::new();

                        __entries.push(Entry::new(def.clone(), (def.as_str()).to_string()));
                        for d in &ins {
                            __entries.push(Entry::new(d.clone(), (d).to_string()));
                        }
                    
                        pick(ui, "indev", &mut in_choice, __entries);
                    }
                ui.end_row();
                pref_text(ui, "Current Output");
                crate::cw::label(ui, &self.engine.out_device_name);
                ui.end_row();
                pref_text(ui, "Output Rate");
                let r = self.engine.lock().out_rate;
                crate::cw::label(ui, format!("{r} Hz"));
                ui.end_row();
            });
        let oc = if out_choice == def {
            None
        } else {
            Some(out_choice)
        };
        let mut changed = false;
        if oc != self.engine.out_choice {
            self.engine.out_choice = oc;
            self.engine.restart_output();
            changed = true;
        }
        let ic = if in_choice == def {
            None
        } else {
            Some(in_choice)
        };
        if ic != self.engine.in_choice {
            self.engine.in_choice = ic;
            self.engine.restart_input();
            changed = true;
        }
        changed |= self.extra_devices(ui, &outs, &ins);
        if changed {
            // device choices switch at once and are kept for next time
            self.prefs.audio_output = self.engine.out_choice.clone().unwrap_or_default();
            self.prefs.audio_input = self.engine.in_choice.clone().unwrap_or_default();
            self.prefs.extra_outputs = self.engine.extra_outs.clone();
            self.prefs.extra_inputs = self.engine.extra_ins.clone();
            self.save_device_choices();
        }
    }

    /// The MIDI input and output (ISSUES.md #324): they switch at once, like the audio devices,
    /// and are kept for next time. None is chosen until the person picks one (on Windows a port
    /// opened here is closed to other programs).
    fn midi_devices(&mut self, ui: &mut egui::Ui, p: &mut Prefs) {
        section(ui, "MIDI");
        if self.extra.midi_lists.is_none() {
            self.extra.midi_lists = Some((crate::midi::input_names(), crate::midi::output_names()));
        }
        let (ins, outs) = self.extra.midi_lists.clone().unwrap_or_default();
        let (mut inp, mut out) = (self.prefs.midi_input.clone(), self.prefs.midi_output.clone());
        let mut rescan = false;
        egui::Grid::new("midi_devices").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            pref_text(ui, "MIDI In");
            let mut e = vec![Entry::new(String::new(), "None".to_string()), Entry::new(crate::midi::ALL_INPUTS.to_string(), "Every input".to_string())];
            e.extend(ins.iter().map(|n| Entry::new(n.clone(), n.clone())));
            // a device chosen before that is not plugged in now still shows
            if !inp.is_empty() && inp != crate::midi::ALL_INPUTS && !ins.contains(&inp) {
                e.push(Entry::new(inp.clone(), format!("{inp} (not found)")));
            }
            pick(ui, "midi_in", &mut inp, e);
            ui.end_row();
            pref_text(ui, "MIDI Out");
            let mut e = vec![Entry::new(String::new(), "None".to_string())];
            e.extend(outs.iter().map(|n| Entry::new(n.clone(), n.clone())));
            if !out.is_empty() && !outs.contains(&out) {
                e.push(Entry::new(out.clone(), format!("{out} (not found)")));
            }
            pick(ui, "midi_out", &mut out, e);
            ui.end_row();
        });
        ui.horizontal(|ui| {
            rescan = craft_ui::buttons::Button::new("Rescan MIDI Devices").tooltip("For a MIDI device plugged in after AudioCraft started").show(ui).clicked();
            let test = craft_ui::buttons::Button::new("Send Test Note").enabled(self.extra.midi_out.is_some()).tooltip("A short middle C on the MIDI output").show(ui).clicked();
            if test {
                let ctx = ui.ctx().clone();
                if let Err(e) = self.exec("midi.test_note", &ctx) {
                    self.status = e;
                }
            }
        });
        crate::cw::text_as(ui, "The MIDI In and Out lights in the status bar flash when a message comes in or goes out.", crate::cw::Look::new().caption().muted());
        if !self.prefs.midi_input.is_empty() || !self.prefs.midi_output.is_empty() {
            crate::cw::text_as(ui, self.midi_status(), crate::cw::Look::new().caption().muted());
        }
        if rescan {
            self.extra.midi_lists = None;
        }
        if rescan || inp != self.prefs.midi_input || out != self.prefs.midi_output {
            (self.prefs.midi_input, self.prefs.midi_output) = (inp.clone(), out.clone());
            (p.midi_input, p.midi_output) = (inp, out);
            self.open_midi();
            self.save_device_choices();
        }
    }

    /// Save the device and MIDI choices (they switch at once) into the preferences as they were
    /// when the window opened, never the window's other changes still waiting for OK: a theme
    /// tried and Cancelled came back at the next start (ISSUES.md #447).
    pub(crate) fn save_device_choices(&mut self) {
        let copy = |from: &Prefs, to: &mut Prefs| {
            to.audio_output = from.audio_output.clone();
            to.audio_input = from.audio_input.clone();
            to.extra_outputs = from.extra_outputs.clone();
            to.extra_inputs = from.extra_inputs.clone();
            to.midi_input = from.midi_input.clone();
            to.midi_output = from.midi_output.clone();
        };
        let mut base = self.prefs_before.clone().unwrap_or_else(|| self.prefs.clone());
        copy(&self.prefs, &mut base);
        if let Some(b) = self.prefs_before.as_mut() {
            copy(&self.prefs, b);
        }
        crate::prefs::save(&base);
    }

    /// More devices for more inputs and outputs: an interface that shows up as several stereo
    /// devices (Out 1-2, Out 3-4...) or a second interface joins the main device, its channels
    /// numbered after the main device's. True when the choice changed.
    fn extra_devices(&mut self, ui: &mut egui::Ui, outs: &[String], ins: &[String]) -> bool {
        // one lock at a time: the engine's lock is not re-entrant (holding it across the
        // second call hung the window)
        let o = self.engine.lock().out_channels;
        let i = self.engine.input_channel_count();
        ui.add_space(6.0);
        crate::cw::text_as(ui, "Inputs and outputs", crate::cw::Look::new().strong());
        crate::cw::text_as(
            ui,
            format!("{o} outputs and {i} inputs: tracks can play on any output pair and record from any input. Each device opens with every channel it offers."),
            crate::cw::Look::new().caption().muted(),
        );
        let mut changed = false;
        let row = |ui: &mut egui::Ui, title: &str, list: &[String], main: &str, chosen: &mut Vec<String>| {
            let others: Vec<&String> = list.iter().filter(|d| d.as_str() != main).collect();
            if others.is_empty() {
                return false;
            }
            crate::cw::text_as(ui, title, crate::cw::Look::new().caption().muted());
            let mut any = false;
            for d in others {
                let mut on = chosen.contains(d);
                if crate::cw::checkbox(ui, &mut on, d.as_str()).changed() {
                    if on {
                        chosen.push(d.clone());
                    } else {
                        chosen.retain(|x| x != d);
                    }
                    any = true;
                }
            }
            any
        };
        let main_out = self.engine.out_device_name.clone();
        let mut extra_outs = self.engine.extra_outs.clone();
        if row(ui, "More output devices (their outputs follow the main device's)", outs, &main_out, &mut extra_outs) {
            self.engine.extra_outs = extra_outs;
            self.engine.restart_output();
            changed = true;
        }
        let main_in = self.engine.in_device_name.clone();
        let mut extra_ins = self.engine.extra_ins.clone();
        if row(ui, "More input devices (their inputs follow the main device's)", ins, &main_in, &mut extra_ins) {
            self.engine.extra_ins = extra_ins;
            self.engine.restart_input();
            changed = true;
        }
        if !self.engine.extra_outs.is_empty() || !self.engine.extra_ins.is_empty() {
            crate::cw::text_as(
                ui,
                "Devices joined this way run on clocks of their own: AudioCraft keeps them in step with a short buffer, so an extra device plays a few milliseconds later than the main one. Input monitoring hears the main input device.",
                crate::cw::Look::new().caption().muted(),
            );
        }
        for n in self.engine.extra_note() {
            crate::cw::text_as(ui, n, crate::cw::Look::new().caption().tone(craft_theme::variant::Tone::Warn));
        }
        changed
    }

    /// Audio devices: these switch at once (not on OK), like the original's Audio Hardware page.
    fn prefs_audio_hardware(&mut self, ui: &mut egui::Ui, p: &mut Prefs) {
        self.audio_device_grid(ui);
        self.midi_devices(ui, p);
        section(ui, "Playback");
        check(ui, &mut p.return_on_stop, "Return playhead to start position on stop");
        // (auto-scroll is View > Auto-scroll During Playback, and how it scrolls is on the
        // General page: a box here changed the app at once, ignored Cancel and was never saved;
        // ISSUES #459)
    }
}

impl App {
    /// Preferences > Control Surface > MCP: let AI assistants connect, with the guardrails.
    fn mcp_prefs(&mut self, ui: &mut egui::Ui, p: &mut Prefs) {
        section(ui, "MCP (AI assistants)");
        note(
            ui,
            "AI assistants that speak the Model Context Protocol can look at your session and, if you allow it, play, navigate and edit. Only programs on this computer that know the access token can connect.",
        );
        if check(ui, &mut p.mcp_enabled, "Allow AI assistants to connect (MCP server)")
            .changed()
            && p.mcp_enabled
            && p.mcp_token.len() < 16
        {
            p.mcp_token = crate::mcp::new_token();
        }
        ui.add_enabled_ui(p.mcp_enabled, |ui| {
            ui.horizontal(|ui| {
                pref_label(ui, "Port (this computer only)");
                num_field(ui, "Value", &mut p.mcp_port, (1024) as f64, (65535) as f64, "");
            });
            ui.horizontal(|ui| {
                pref_label(ui, "Access token");
                let shown = if p.mcp_token.chars().count() > 8 {
                    // by characters: a token edited by hand may hold any text, and a byte cut
                    // inside a character panics
                    format!("{}\u{2026}", p.mcp_token.chars().take(8).collect::<String>())
                } else {
                    "(none yet)".to_string()
                };
                craft_ui::display::Text::new(shown.clone()).sample(shown).role(craft_ui::style::TypeRole::Mono).shade(craft_ui::display::Shade::Muted).show(ui);
                if craft_ui::buttons::Button::new("Copy").tooltip("Copy the whole token").show(ui).clicked() {
                    ui.ctx().copy_text(p.mcp_token.clone());
                }
                if craft_ui::buttons::Button::new("New token").tooltip("Make a new token: assistants using the old one are locked out").show(ui)
                    .clicked()
                {
                    p.mcp_token = crate::mcp::new_token();
                }
            });
            ui.horizontal(|ui| {
                pref_label(ui, "Assistants may");
                {
                        let mut __entries = Vec::new();

                        for (i, (name, tip)) in crate::mcp::LEVELS.iter().enumerate() {
                            let _ = tip; // the chosen level's description shows under the picker
                            __entries.push(Entry::new(i as u8, (*name).to_string()));
                        }
                    
                        pick(ui, "pf_mcp_level", &mut p.mcp_level, __entries);
                    }
            });
            note(ui, crate::mcp::LEVELS[p.mcp_level.min(3) as usize].1);
            check(ui, &mut p.mcp_confirm, "Ask me before each change");
            let mut rate = p.mcp_rate_per_min as f32;
            slider_step(ui, &mut rate, defaults().mcp_rate_per_min as f32, 5.0..=600.0, "Most requests a minute", "", Some(1.0));
            p.mcp_rate_per_min = rate.round().max(1.0) as u32;
            note(
                ui,
                "Never available to assistants: quitting, anything that opens a dialog or another program, plug-in scans, choosing where files are saved. Every edit can be undone with Ctrl+Z.",
            );
            ui.horizontal(|ui| {
                pref_label(ui, "Status");
                let st = if self.mcp.status.is_empty() { "Off" } else { self.mcp.status.as_str() };
                note(ui, st);
            });
            ui.horizontal(|ui| {
                if craft_ui::buttons::Button::new("Copy assistant setup").tooltip("Settings for an assistant that starts a program (e.g. a desktop chat app): it runs AudioCraft's --mcp-stdio bridge").show(ui)
                    .clicked()
                {
                    ui.ctx().copy_text(self.mcp_client_config());
                }
                if craft_ui::buttons::Button::new("Copy address").tooltip("For assistants that connect over HTTP: send the token as \"Authorization: Bearer <token>\"").show(ui)
                    .clicked()
                {
                    ui.ctx().copy_text(format!("http://127.0.0.1:{}/mcp", p.mcp_port));
                }
            });
            if !self.mcp.log.is_empty() {
                note(ui, "Recent activity");
                egui::ScrollArea::vertical()
                    .id_salt("mcp_log")
                    .max_height(110.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for l in self.mcp.log.iter().rev().take(40).collect::<Vec<_>>().into_iter().rev() {
                            craft_ui::display::Text::new(l.clone()).role(craft_ui::style::TypeRole::Mono).show(ui);
                        }
                    });
            }
        });
    }
}
