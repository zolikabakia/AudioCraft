//! Workspace layout: menu bar, toolbar, panels, transport, status bar, keyboard.

use crate::app::*;
use crate::audio;
use crate::theme::{self, Icon, icon_button};
use egui::{Frame, Margin, RichText};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

/// What the status bar can show (View > Status Bar, or right-click the status bar).
pub const STATUS_ITEMS: [&str; 7] = [
    "Sample Type",
    "Uncompressed Audio Size",
    "Duration",
    "Free Space",
    "Memory (RAM) Use",
    "CPU Use",
    "Output Device",
];

pub fn mi(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    let r = crate::cmenu::item(ui, true, label, shortcut, "").clicked();
    if r {
        ui.close();
    }
    r
}

/// How far (points) the pointer may stray from the menu bar and its open menus before it
/// counts as having left them: a diagonal move toward a submenu never closes anything.
const MENU_SLACK: f32 = 40.0;
/// How long the pointer must stay away before a menu opened from the menu bar closes (the
/// classic desktop hover delay is about 0.4 s; a little longer, so it is never in the way).
const MENU_AWAY_SECS: f64 = 0.6;

/// Close the menu bar's open menus once the pointer has been away from them for a moment
/// (never while it is over the bar, a menu or a submenu, or just beside them).
fn menu_autoclose(ctx: &egui::Context, bar: egui::Rect) {
    let key = egui::Id::unique("ac_menu_away_since");
    let craft_open = craft_ui::runtime::overlay::any_open(ctx, craft_ui::runtime::overlay::OpenFilter::Any);
    if !egui::Popup::is_any_open(ctx) && !craft_open {
        ctx.data_mut(|d| d.remove::<f64>(key));
        return;
    }
    // the open menus and submenus (foreground areas); only menus hanging from the bar count,
    // so drop-down lists and right-click menus elsewhere behave as before
    let menus: Vec<egui::Rect> = ctx.memory(|m| {
        m.areas()
            .visible_layer_ids()
            .into_iter()
            .filter(|l| l.order == egui::Order::Foreground)
            .filter_map(|l| m.area_rect(l.id))
            .collect()
    });
    let from_bar = menus
        .iter()
        .any(|r| (r.top() - bar.bottom()).abs() < 8.0 && r.left() < bar.right());
    if !from_bar {
        ctx.data_mut(|d| d.remove::<f64>(key));
        return;
    }
    let now = ctx.input(|i| i.time);
    let near = ctx
        .pointer_latest_pos()
        .filter(|_| ctx.input(|i| i.pointer.has_pointer()))
        .is_some_and(|p| {
            bar.expand(4.0).contains(p) || menus.iter().any(|r| r.expand(MENU_SLACK).contains(p))
        });
    if near {
        ctx.data_mut(|d| d.remove::<f64>(key));
        return;
    }
    let since: f64 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(key, || now));
    if now - since >= MENU_AWAY_SECS {
        egui::Popup::close_all(ctx);
        craft_ui::runtime::overlay::close_popups(ctx);
        ctx.data_mut(|d| d.remove::<f64>(key));
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

fn sep(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(9.0, 22.0), egui::Sense::hover());
    ui.painter().line_segment(
        [
            egui::pos2(r.center().x, r.top() + 3.0),
            egui::pos2(r.center().x, r.bottom() - 3.0),
        ],
        egui::Stroke::new(1.0, crate::theme::gray(64)),
    );
}

/// The Waveform / Multitrack switch: a craft toggle button with AudioCraft's icon and its name,
/// in the on look while its editor is showing; the response reports the click.
fn seg_button(ui: &mut egui::Ui, icon: Icon, label: &str, on: bool) -> egui::Response {
    use craft_ui::contract::{Bind, Show as _};
    let glyph = theme::AcGlyph(icon, 1.0);
    let mut v = on;
    craft_ui::buttons::ToggleButton::new(label.to_owned(), Bind::bound(&mut v))
        .icon(craft_ui::primitives::IconSpec::glyph(&glyph))
        .show(ui)
        .edit
        .response
}

/// A small number field in a bar (the brush size and opacity): `label` before it, `unit` after.
fn bar_number(ui: &mut egui::Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f64>, unit: &str, tip: &str) {
    use craft_ui::contract::{Bind, Props as _, Show as _};
    craft_ui::display::Text::new(label.to_owned()).show(ui);
    // a scrub holds though the value is kept as f32 (see `cw::held`)
    let key = egui::Id::unique(("ac_bar_number", label, ui.next_auto_id()));
    let (n, ()) = crate::cw::held_opt(ui, key, *v as f64, |ui, n| {
        ui.allocate_ui(egui::vec2(74.0, ui.available_height()), |ui| {
            let r = craft_ui::text::NumberField::new(label.to_owned(), Bind::bound(n))
                .range(range.clone())
                .unit(unit.to_owned())
                .size(craft_theme::ControlSize::Sm)
                .tooltip(tip.to_owned())
                .show(ui);
            crate::cw::leave_on_enter(ui, &r.response);
        });
    });
    if let Some(x) = n {
        *v = crate::audio::fit(x, *range.start(), *range.end()) as f32;
    }
}

/// One reading in the status bar: craft text on one line, muted or in a tone's colour.
fn status_text(ui: &mut egui::Ui, text: &str, tone: Option<craft_theme::variant::Tone>, muted: bool) -> egui::Response {
    use craft_ui::contract::Show as _;
    let mut t = craft_ui::display::Text::new(text.to_owned()).sample(text.to_owned());
    if muted {
        t = t.shade(craft_ui::display::Shade::Muted);
    }
    if let Some(tone) = tone {
        t = t.tone(tone);
    }
    t.show(ui)
}

/// The MIDI lights in the status bar: "MIDI", then an In and an Out light (None: that device is
/// not open, the light is left out), lit in the theme's green while a message passes.
fn midi_lights(ui: &mut egui::Ui, inp: Option<bool>, out: Option<bool>) -> egui::Response {
    // (the bar runs right to left: Out first, so it shows at the right)
    let resp = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for (label, on) in [("Out", out), ("In", inp)] {
            let Some(on) = on else { continue };
            let (r, _) = ui.allocate_exact_size(egui::vec2(9.0, 16.0), egui::Sense::hover());
            let c = r.center();
            let col = if on { crate::theme::success() } else { crate::theme::gray(60) };
            ui.painter().circle_filled(c, 3.5, col);
            ui.painter().circle_stroke(c, 3.5, egui::Stroke::new(1.0, crate::theme::gray(90)));
            status_text(ui, label, None, true);
        }
        status_text(ui, "MIDI", None, true);
    });
    resp.response.interact(egui::Sense::hover())
}

/// The window sends Ctrl+C, Ctrl+X and Ctrl+V as clipboard events, not key presses, and craft-ui
/// routes those to its own command system, which AudioCraft does not use: Copy, Cut and Paste
/// never ran from the keyboard (audio, clips or the Effects Rack's effects). While no text field
/// takes the keys, they go on as the key presses they were, which the keymap runs like any other
/// shortcut; a text field (the focus last frame) keeps its own clipboard.
pub(crate) fn clipboard_events_as_keys(ctx: &egui::Context, raw: &mut egui::RawInput, canvas: Option<egui::Id>) {
    let typing = ctx.text_edit_focused() || (ctx.egui_wants_keyboard_input() && ctx.memory(|m| m.focused()) != canvas);
    if typing {
        return;
    }
    let key = |key: egui::Key, modifiers: egui::Modifiers, pressed: bool| egui::Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers };
    // which keys made the event: Windows also sends Shift+Delete as Cut (it is Ripple Delete
    // here, ISSUES.md #538), Shift+Insert as Paste and Ctrl+Insert as Copy. The modifiers held
    // at each event, followed through the frame's events in order: from egui's last frame, then
    // every ModifiersChanged (which egui-winit sends for Shift; ISSUES.md #613), key and button
    let mut held = ctx.input(|i| i.modifiers);
    let mut out = Vec::with_capacity(raw.events.len());
    for e in raw.events.drain(..) {
        match &e {
            egui::Event::ModifiersChanged(m) => held = *m,
            egui::Event::Key { modifiers, .. } | egui::Event::PointerButton { modifiers, .. } => held = *modifiers,
            _ => {}
        }
        // egui-winit makes a Cut of Ctrl+X only with no other key held, but of Shift+Delete
        // with any other keys held too (Copy and Paste the same for Ctrl+Insert and Shift+Insert):
        // with more held than Ctrl+X/C/V allow, the key was Delete or Insert, rebuilt with every
        // key held (Alt+Shift+Delete ran Ripple Delete and Ctrl+Shift+Delete Cut; ISSUES #618)
        let held_keys = held;
        let k = match &e {
            egui::Event::Copy if held.shift || held.alt => Some((egui::Key::Insert, held_keys)),
            egui::Event::Copy => Some((egui::Key::C, egui::Modifiers::COMMAND)),
            egui::Event::Cut if held.shift => Some((egui::Key::Delete, held_keys)),
            egui::Event::Cut => Some((egui::Key::X, egui::Modifiers::COMMAND)),
            // Shift+Insert alone is Paste (Ctrl+V), with more keys held the Insert key
            egui::Event::Paste(_) if held.shift && (held.alt || held.ctrl || held.command) => Some((egui::Key::Insert, held_keys)),
            // an image on the system clipboard is still Ctrl+V for AudioCraft's own clipboard (#539)
            egui::Event::Paste(_) | egui::Event::PasteImage(_) => Some((egui::Key::V, egui::Modifiers::COMMAND)),
            _ => None,
        };
        match k {
            Some((k, m)) => {
                out.push(key(k, m, true));
                out.push(key(k, m, false));
            }
            None => out.push(e),
        }
    }
    raw.events = out;
}

pub fn sub_panel<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .fill(theme::panel())
        .corner_radius(theme::ROUND)
        .outer_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            add(ui)
        })
        .inner
}

impl eframe::App for App {
    /// Before each frame, and alone while the window is hidden (minimized or covered: no frame
    /// runs then, for hours maybe): what late track workers kept off is still caught up once they
    /// finish, so a seek made during a stall doesn't leave playback silent and frozen until the
    /// window shows again (ISSUES #860). A shown window's frame does it in `sync_engine`.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // unless the window is known to be shown: on native Wayland a hidden one never says it is
        // (its `visible` stays unknown; ISSUES #874)
        if ctx.input(|i| i.viewport().visible() != Some(true)) {
            let playing = self.engine.lock().playing;
            self.engine_catch_up(playing);
        }
    }

    /// Orderly plug-in teardown while the process is fully alive: streams stop, instances are
    /// dropped (each terminates its component/controller), then the VST3 factories are released
    /// and each module's ExitDll runs on this, the main, thread. Libraries are never unloaded.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        crate::instance::forget();
        // files handed over after the last frame looked, before the flag: told "ok", so their
        // start did not open them; a new start does (ISSUES #767)
        let left = crate::instance::taken_after_close(self.extra.open_requests.as_ref());
        crate::instance::open_in_new_start(&left);
        self.script_draft_tick(true);
        self.plug_close_all();
        self.engine.shutdown();
        crate::plugins::shutdown_hosting();
        if crate::plugins::hosted_loaded() {
            crate::plugins::finish_without_teardown();
        }
    }

    /// Screenshot diagnostic: `AUDIOCRAFT_SHOT_CLICKS="frame:x,y;frame:x,y:h"` clicks (or with
    /// `:h` only moves the pointer to) those points at those frames, so a shot can show an open
    /// menu or a hovered item.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        // an Escape pressed this frame, seen before craft-ui's fields and windows take it: the
        // Preferences window decides with it what Escape does there (ISSUES.md #451, #616)
        self.extra.escape_pressed = raw.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Escape, pressed: true, .. }));
        self.claim_button_keys(ctx, raw);
        clipboard_events_as_keys(ctx, raw, self.editor_canvas);
        // craft-ui's root values before every pass: the guidelines' look pinned to AudioCraft's
        // own light or dark choice (the OS's setting says nothing about the app's theme), at
        // the compact density the reference picture's panels keep. The pass's begin hook
        // installs this, so craft widgets and dialogs follow AudioCraft's theme.
        let mode = if theme::is_dark() {
            craft_theme::Mode::Dark
        } else {
            craft_theme::Mode::Light
        };
        let mut root = craft_ui::runtime::env::RootEnv::default()
            .mode(mode)
            .density(craft_theme::Size::Compact);
        // AudioCraft's own colours for craft widgets (the theme shown, with Brightness and
        // Saturation), so craft dialogs and panels sit with the classic ones
        if let Some(t) = theme::craft_theme() {
            root = root.library_theme(t);
        }
        // the menu bar's titles as rounded buttons (a menu row's square block looked harsh)
        root.values.set(craft_ui::menu::MenuTitleLook::Button);
        // the quiet command highlight: the hover tint with the row's own text colour, in the menu
        // bar and the menus (the solid accent block read too loud)
        root.values.set(craft_ui::list::CommandHighlight::Hover);
        craft_ui::runtime::frame::set_input(ctx, craft_ui::runtime::frame::FrameInput::new(root));
        if self.screenshot.is_none() {
            return;
        }
        let Ok(spec) = std::env::var("AUDIOCRAFT_SHOT_CLICKS") else {
            return;
        };
        let now = self.frame_count + 1;
        for item in spec.split(';') {
            let parts: Vec<&str> = item.trim().split(':').collect();
            let (Some(f), Some(xy)) = (
                parts.first().and_then(|f| f.parse::<u64>().ok()),
                parts.get(1),
            ) else {
                continue;
            };
            let mut it = xy.split(',').filter_map(|v| v.trim().parse::<f32>().ok());
            let (Some(x), Some(y)) = (it.next(), it.next()) else {
                continue;
            };
            let pos = egui::pos2(x, y);
            let hover = parts.get(2) == Some(&"h");
            // `:r` clicks with the right button (a right-click menu)
            let which = if parts.get(2) == Some(&"r") { egui::PointerButton::Secondary } else { egui::PointerButton::Primary };
            // `:d` presses without letting go (then `:h` points drag), for drag shots
            let hold = parts.get(2) == Some(&"d");
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: which,
                pressed,
                modifiers: Default::default(),
            };
            if now == f {
                raw.events.push(egui::Event::PointerMoved(pos));
                if !hover {
                    raw.events.push(button(true));
                }
            } else if now == f + 1 && !hover && !hold {
                raw.events.push(button(false));
            } else if now > f && hover {
                raw.events.push(egui::Event::PointerMoved(pos));
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frame_count += 1;
        // a frame after the first began, so the first was presented: the window is open
        // (counted in frames, not passes: one frame can run this twice; ISSUES #815)
        if ctx.cumulative_frame_nr() >= 1 {
            crate::note_window_shown();
        }
        // a number field confirmed with Enter last frame is left: the keys go to the editor, as
        // a click elsewhere gives them (or nowhere, without an editor)
        if crate::cw::take_leave_field(&ctx) {
            match self.editor_canvas {
                Some(c) => ctx.memory_mut(|m| m.request_focus(c)),
                None => ctx.memory_mut(|m| m.stop_text_input()),
            }
        }
        self.plug_note_window(frame);
        if self.screenshot.is_none() {
            let _ = theme::sync_title_bar(self.plug_dock.main);
        }
        self.apply_ui_prefs(&ctx);
        self.follow_audio_devices();
        self.follow_rack_window();
        if self.frame_count == 1 && std::env::var_os("AUDIOCRAFT_STARTUP_TIME").is_some()
            && let Some(t) = crate::STARTED.get() {
                eprintln!("first frame after {} ms", t.elapsed().as_millis());
            }
        // open the audio device once the window is up, so it never holds up the first frame
        if self.frame_count == 2 && self.screenshot.is_none() {
            self.engine.ensure_output();
            if std::env::var_os("AUDIOCRAFT_STARTUP_TIME").is_some()
                && let Some(t) = crate::STARTED.get() {
                    eprintln!("audio ready after {} ms", t.elapsed().as_millis());
                }
        }
        // AUDIOCRAFT_IDLE_TEST=seconds: print frames drawn per second, then close (diagnostics)
        if let Some(secs) = std::env::var("AUDIOCRAFT_IDLE_TEST")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
        {
            let now = ctx.input(|i| i.time);
            let id = egui::Id::unique("idle_test");
            let (mut last, mut frames): (f64, u32) =
                ctx.data(|d| d.get_temp(id)).unwrap_or((now, 0));
            frames += 1;
            if now - last >= 1.0 {
                let cpu = self.sysmon.tick(None).cpu.unwrap_or(-1.0);
                eprintln!("{:.0}s: {frames} frames, cpu {cpu:.1}%", now);
                last = now;
                frames = 0;
            }
            ctx.data_mut(|d| d.insert_temp(id, (last, frames)));
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
            if now > secs {
                // a diagnostic run closes without asking about unsaved changes
                self.closing = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        self.screenshot_tick(&ctx);
        self.tick_imports(&ctx);
        self.poll_revert(&ctx);
        self.tick_append(&ctx);
        self.tick_video_import(&ctx);
        self.tick_live_take();
        self.sync_input();
        // a non-looping Files preview that reached its end clears itself in the engine;
        // reflect that state in the button. The preview never uses the main transport.
        if self.files_preview.is_some() && self.engine.lock().files_preview.is_none() {
            self.files_preview = None;
        }
        self.sync_engine();
        // the rack's place as last frame drew it, before the keys ask about it (they read it
        // from two frames back; ISSUES #548); it draws its place again below, a hidden rack none
        self.rack_rect_shown = std::mem::replace(&mut self.rack_rect, egui::Rect::NOTHING);
        self.rack_layer_shown = self.rack_layer.take();
        self.handle_keys(&ctx);
        self.handle_dropped(&ctx);
        // The drop handler used last frame's hit areas. Rebuild them below from visible,
        // active browser tabs so a hidden or removed Files panel cannot capture a drop.
        self.files_drop_rects_last = std::mem::take(&mut self.files_drop_rects);
        let t = ctx.input(|i| i.time);
        self.update_meter_hold(t);
        // a press anywhere but the Effects Rack hands Delete back to the editor
        if ctx.input(|i| i.pointer.primary_pressed())
            && let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
                let on_panels = ctx
                    .layer_id_at(p)
                    .map(|l| l.order == egui::Order::Background)
                    .unwrap_or(true);
                if self.rack_focus && on_panels && !self.rack_rect_shown.contains(p) {
                    self.rack_focus = false;
                }
                // Backspace clears the Files selection only while the Files panel was the last
                // place clicked
                self.files_focus =
                    on_panels && self.files_drop_rects_last.iter().any(|r| r.contains(p));
            }
        if self.is_playing() || self.is_recording() || self.engine.lock().files_preview.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        let err = self.engine.lock().error.take();
        if let Some(e) = err {
            self.status = e;
        }
        ui.painter().rect_filled(ui.max_rect(), 0.0, theme::bg());

        let bar = egui::Panel::top("menubar")
            .frame(
                Frame::new()
                    .fill(theme::panel_header())
                    .inner_margin(Margin::symmetric(4, 1)),
            )
            .show(ui, |ui| {
                // nothing from the menus while the Save Changes question is up
                let open = !self.question_up();
                ui.add_enabled_ui(open, |ui| self.menu_bar(ui));
            });
        menu_autoclose(&ctx, bar.response.rect);
        egui::Panel::top("toolbar")
            .exact_size(30.0)
            .frame(
                Frame::new()
                    .fill(theme::bg())
                    .inner_margin(Margin::symmetric(6, 2)),
            )
            .show(ui, |ui| {
                let open = !self.question_up();
                ui.add_enabled_ui(open, |ui| self.toolbar(ui));
            });
        egui::Panel::bottom("status")
            .exact_size(22.0)
            .frame(
                Frame::new()
                    .fill(theme::own_or(crate::theme::gray(24), theme::bg()))
                    .inner_margin(Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| self.status_bar(ui));
        // the workspace's panels around the editor
        self.dock(ui);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::bg()).inner_margin(Margin::same(1)))
            .show(ui, |ui| sub_panel(ui, |ui| self.center(ui)));

        self.handle_panel_request(&ctx);
        // a name being typed (a marker's, a clip's) becomes one undo step once the field is
        // left, not one per character, each clearing Redo (ISSUES #638)
        let typing = ctx.text_edit_focused();
        // the pointer is down, the release frame counted too: a window drawn after this (a Rack
        // Effect window, Track EQ) may write the value it was let go at, and a step cut here split
        // the drag in two (ISSUES #859, #863)
        let pointer = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
        let down = pointer || typing;
        // the Waveform editor is not shown: its pitch analysis stops (ISSUES #621)
        if self.mode != Mode::Waveform {
            self.drag_state.pitch_job = None;
        }
        // no button is down and none was let go in this frame: no drag of the tracks is on, whatever
        // became of what it held (its track removed meanwhile; ISSUES #983)
        if !pointer {
            self.end_session_drags();
        }
        self.session_hist_catch_up(down);
        // the Waveform editor's markers in its file's undo history (REVIEW item 138)
        // the rack's step: a change made by typing into a focused field (a number typed key by
        // key) waits until the focus leaves that field, so "12" is one step, not "1" then "12"
        // (ISSUES #828); any other change waits for the pointer only (the Rack Effect window
        // holds the keyboard focus while open, and its slider edits waited for Undo; #811)
        let focused = ctx.memory(|m| m.focused());
        let keys = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. })));
        let waiting = self.extra.rack_typed;
        // a press outside the field (a graph handle, which takes no focus) ends the wait too: a
        // key in a field made every later graph drag wait for the field to lose focus (#842)
        let press = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.press_origin() } else { None });
        let pressed_elsewhere = press.is_some_and(|p| waiting.and_then(|w| ctx.read_response(w)).is_none_or(|r| !r.rect.contains(p)));
        let left_field = waiting.is_some_and(|f| Some(f) != focused || !typing || pressed_elsewhere);
        let mut next = None;
        if self.mode == Mode::Waveform
            && let Some(f) = self.cur_mut()
        {
            f.marker_catch_up(down);
            // the number typed into the field just left is a step of its own, even with the
            // pointer down (a drag that followed took it into its own step; ISSUES #836)
            if left_field {
                f.rack_catch_up(false);
            }
            // (keys typed into a focused field: the field may write the rack later in the frame,
            // as the Rack Effect window draws after this)
            let typed = typing && keys;
            let by_keys = (typed || waiting.is_some()) && !left_field;
            f.rack_catch_up(pointer || by_keys);
            // the field keeps waiting whatever the pointer does (a click inside it ended the
            // wait; ISSUES #836), and a field the focus moved to with a key takes over
            if by_keys || typed {
                next = focused;
            }
        }
        self.extra.rack_typed = next;
        self.close_guard(&ctx);
        self.dialogs(&ctx);
        self.continue_save_all();
        self.poll_clear_missing();
        self.compat_dialog(&ctx);
        self.prefs_window(&ctx);
        self.analysis_windows(&ctx);
        // the status bar's messages go to the console too; a log file follows Preferences
        crate::console::note_status(&self.status);
        crate::console::set_log_to_file(self.prefs.log_to_file);
        self.console_window(&ctx);
        self.command_palette(&ctx);
        self.rack_windows(&ctx);
        self.track_eq_windows(&ctx);
        self.help_window(&ctx);
        self.relink_window(&ctx);
        // an export running on its worker: its progress window, and its end
        self.export_service(&ctx);
        // the Effects Rack slot menu's Copy / Cut / Paste Effects
        if let Some(note) = self.extra.copied_note.take() {
            ctx.copy_text(note);
        }
        if let Some(c) = self.rack_clipboard_cmd.take() {
            // the rack's own menu: always its effects (the menu in front hid the rack, so
            // following the mouse cut the audio, ISSUES.md #540)
            self.run_at(c, &ctx, true);
        }
        // AI assistants over MCP (Preferences > Control Surface): requests and Allow / Deny
        if self.screenshot.is_none() || cfg!(test) {
            self.mcp_service(&ctx);
        }
        // a running script: one slice a frame (it never holds up the window or the audio)
        if self.extra.script.is_some() {
            self.script_tick(Some(&ctx));
        }
        // the Script window's unsaved text kept on disk (it survives closing and restarting)
        self.script_draft_tick(false);
        // panels in windows of their own (New Window, Undock Panel, dual monitor)
        self.float_windows(&ctx);
        // panels floating over the main window
        self.float_panels(&ctx);
        // the Mixer asked for before a session existed
        self.follow_mixer_request();
        // a video being written with the mix
        self.poll_video_export(&ctx);
        self.converter_window(&ctx);
        // the next message waiting (a Sample Rate Mismatch question comes after them:
        // `place_next`)
        if self.dialog.is_none() {
            self.dialog = self.extra.dialog_queue.pop_front();
        }
        // files double-clicked while AudioCraft runs, and those the system hands over (Finder on
        // macOS): opened here, and the window comes forward
        let mut handed: Vec<std::path::PathBuf> = match &self.extra.open_requests {
            Some(rx) => rx.try_iter().flatten().collect(),
            None => vec![],
        };
        handed.extend(crate::instance::take_system_opened());
        self.poll_midi_closing(&ctx);
        if !handed.is_empty() {
            // as File > Open: never while recording or exporting, and unsaved work is asked
            // about before a session replaces it
            self.open_paths_asking(handed);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        // a panel tab dropped on a group, beside one, or out of every group
        self.apply_tab_drop();
        // pre-renders run a few milliseconds a frame (the gauge on the ruler fills as they go)
        self.autosave_tick();
        if self.prerender_tick(std::time::Duration::from_millis(8)) {
            ctx.request_repaint();
        }
        // last: docked plug-in editors follow the Plug-ins panel and step aside for menus
        self.plug_service(&ctx);
    }
}

impl App {
    // ------------------------------------------------------------ keyboard

    /// A button clicked last keeps the keyboard focus, and Space (or Enter) would press it again
    /// instead of playing. Outside text fields and open menus (dialogs included), a Space or Enter press
    /// the keymap binds is taken out of the input before any control sees it, and runs its
    /// shortcut in `handle_keys` (Space plays and stops, whatever was clicked last). One with AltGr held is
    /// taken whatever it runs: a button takes it for the bare key (ISSUES #1025).
    pub(crate) fn claim_button_keys(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let typing = craft_ui::runtime::windows::WindowHost::of(ctx).typing();
        // dialogs are no exception: a focused slider or button in an effect's dialog took Space
        // while the person previewed (only text fields, open menus and pickers keep it)
        let busy = self.prefs_edit.is_some()
            || self.palette.is_some()
            || self.close_queue.is_some()
            || self.extra.key_recording.is_some()
            || crate::cw::popup_or_modal_open(ctx);
        let claimed = &mut self.extra.claimed_keys;
        let mut taken = Vec::new();
        let mut took_space = false;
        let (mut alt_gr, platform) = (crate::shortcuts::AltGr::of_last_frame(ctx), craft_keymap::egui::platform(ctx));
        // in the order they came: one frame may bring a repeat, the release and a new press
        raw.events.retain(|e| {
            if *e == egui::Event::WindowFocused(false) {
                // (a key let go over another window is never heard of)
                claimed.clear();
            }
            let egui::Event::Key { key, pressed, .. } = e else { return true };
            let mut meant = alt_gr.read(e, platform);
            let runs = || meant.as_ref().is_some_and(|m| crate::shortcuts::action_of_press(m, ctx).is_some());
            if !matches!(key, egui::Key::Space | egui::Key::Enter) {
                return true;
            }
            // the rest of a press taken goes with it, also while the person types meanwhile: its
            // release (a button presses on the release of Space; one whose press passed through
            // stays, ISSUES #454), and its repeats, which egui, never told of the press, would
            // take for new ones (ISSUES #958, #963)
            let held = claimed.contains(key);
            if !*pressed {
                claimed.retain(|k| k != key);
                return !held;
            }
            if typing || busy || !held && !alt_gr.held() && !runs() {
                return !held;
            }
            took_space |= *key == egui::Key::Space;
            if let Some(egui::Event::Key { repeat, .. }) = &mut meant {
                *repeat = held;
            }
            taken.extend(meant);
            if !held {
                claimed.push(*key);
            }
            false
        });
        if took_space {
            raw.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == " "));
        }
        self.extra.held_keys.extend(taken);
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        // no shortcut while the Save Changes question is up (it takes Enter and Esc itself)
        if self.question_up() {
            self.extra.held_keys.clear();
            return;
        }
        // Space / Enter taken from a focused button (claim_button_keys) run their shortcut
        for e in std::mem::take(&mut self.extra.held_keys) {
            if let Some(a) = crate::shortcuts::action_of_press(&e, ctx) {
                self.run_key(&a, matches!(e, egui::Event::Key { repeat: true, .. }), ctx);
            }
        }
        // the Preferences window takes the keys while it is open (Escape cancels it); a text
        // edit's focus keeps the shortcuts off, but the focused editor canvas does not (under
        // craft-ui's runtime the canvas holds the focus and its keys stay in egui's input)
        let typing = ctx.egui_wants_keyboard_input() && ctx.memory(|m| m.focused() != self.editor_canvas);
        if typing || self.prefs_edit.is_some() || self.extra.key_recording.is_some() {
            return;
        }

        // editing a clip's file from Essential Sound: Esc goes back to the session
        if self.essential.from_session
            && self.mode == Mode::Waveform
            && self.dialog.is_none()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.essential_back();
            return;
        }
        use egui::{Key, Modifiers as M};
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            // these take Esc themselves (Cancel, close, cancel the drag); an open menu or list
            // closes on its own
            if self.dialog.is_some()
                || self.sesx_pending.is_some()
                || self.palette.is_some()
                || self.close_queue.is_some()
                || self.rack_drag.is_some()
                || egui::Popup::is_any_open(ctx)
            {
                return;
            }
            if self.close_top_window() {
                ctx.input_mut(|i| i.consume_key(M::NONE, Key::Escape));
                return;
            }
        }
        // the keymap (craft-keymap) says what each press runs: `shortcuts::BINDINGS`
        for (c, held) in crate::shortcuts::take_pressed(ctx) {
            self.run_key(&c, held, ctx);
        }
    }

    /// Whether an edit key acts on the Effects Rack: the mouse is over the rack's panel (not over
    /// a window or menu in front of it); with no mouse over the window, whether the rack was the
    /// last place clicked.
    pub fn pointer_on_rack(&self, ctx: &egui::Context) -> bool {
        match ctx.input(|i| i.pointer.hover_pos()) {
            Some(p) => {
                // the rack's own layer counts (a floating rack is a window: ISSUES.md #541);
                // anything else in front of the docked rack (a menu, a dialog) does not
                let layer = ctx.layer_id_at(p);
                let ours = layer.is_some_and(|l| Some(l) == self.rack_layer_shown || l.order == egui::Order::Background);
                ours && self.rack_rect_shown.contains(p)
            }
            None => self.rack_focus,
        }
    }

    /// A key press's action (`held`: the keyboard's repeat of a key still held): Copy, Cut, Paste
    /// and Delete act where the mouse is.
    pub fn run_key(&mut self, c: &str, held: bool, ctx: &egui::Context) {
        // the Script window's shortcuts work anywhere, but never run a text that is not in
        // sight (a draft kept from last time): they show it first. A press runs a script once, and
        // one held a moment too long is no second press (ISSUES #958)
        if matches!(c, "cmd:script.run" | "cmd:script.trial") && !self.question_up() {
            if held {
                return;
            }
            if !self.ws.layout.shows(crate::workspace::PanelId::Script) {
                self.show_panel(crate::workspace::PanelId::Script);
                self.status = "This is the script the shortcut runs: press it again to run it".into();
                return;
            }
        }
        let on_rack = self.pointer_on_rack(ctx);
        self.run_at(c, ctx, on_rack);
    }

    /// An action from a menu, the palette or an assistant: Copy, Cut, Paste and Delete act on the
    /// editor, wherever the mouse rests (ISSUES.md #545).
    pub fn run(&mut self, c: &str, ctx: &egui::Context) {
        self.run_at(c, ctx, false);
    }

    /// `c` with Copy, Cut, Paste and Delete on the Effects Rack's effects (`on_rack`) or the editor.
    pub fn run_at(&mut self, c: &str, ctx: &egui::Context, on_rack: bool) {
        if self.question_up() {
            self.refuse_while_question();
            return;
        }
        if let Some(id) = c.strip_prefix("cmd:") {
            self.exec_or_status(id, ctx);
            return;
        }
        if self.mode == Mode::Multitrack
            && matches!(c, "delete" | "backspace" | "cut" | "copy" | "rippledelete")
        {
            // settle clip-or-keyframe first, so the edit hits only what was picked last
            self.keys_take_selection();
        }
        // Copy, Cut, Paste and Delete act where the mouse is: over the Effects Rack on its
        // effects, elsewhere on the editor's audio or clips (with no mouse over the window, on
        // the rack while it was the last place clicked)
        let picked = self.rack_target().map(|t| self.picked_effects_count(t)).unwrap_or(0);
        match c {
            "copy" | "cut" if on_rack && picked == 0 => {
                self.status = "Pick an effect in the Effects Rack first (click its name; Ctrl+click adds more).".into();
            }
            "copy" if on_rack => {
                self.copy_effects();
            }
            "cut" if on_rack => {
                self.cut_effects();
            }
            "paste" if on_rack && self.extra.fx_clipboard.is_empty() => {
                self.status = "No effects copied yet: pick effects in the Effects Rack and press Ctrl+C.".into();
            }
            "paste" if on_rack => {
                self.paste_effects();
            }
            "palette" => self.palette = Some(String::new()),
            "prefs" => self.open_prefs("General"),
            "undo" => self.undo(),
            "redo" => self.redo(),
            "cut" => self.cut(),
            "copy" => self.copy(),
            "paste" => self.paste(false),
            "mixpaste" => self.paste(true),
            "pastenew" => self.paste_new(),
            "all" => self.select_all(),
            "none" => {
                self.multi_drag.key_sel.clear();
                if let Some(f) = self.cur_mut() {
                    f.spec_sel = None;
                }
                self.select_none()
            }
            "crop" => self.crop(),
            "autoheal" => {
                if !(self.mode == Mode::Waveform
                    && self.spectral_apply(crate::spectral::SpecOp::Heal, "Auto Heal (spectral)"))
                {
                    self.auto_heal()
                }
            }
            "effectsrack" => {
                self.show_panel(crate::workspace::PanelId::EffectsRack);
            }
            "split" => self.split_at_playhead(),
            "backspace" if self.files_focus && !self.files_sel.is_empty() => {
                // Backspace in the Files panel only clears its selection (it never closes files)
                self.files_sel.clear();
                self.selected_file = None;
                self.status = "File selection cleared".into();
            }
            "delete" | "backspace" if on_rack && picked > 0 => {
                // the effects picked last in the Effects Rack go, not the clip or audio
                let n = self.rack_target().map(|t| self.picked_effects_count(t)).unwrap_or(0);
                self.remove_picked_effects(if n > 1 { "Remove Effects" } else { "Remove Effect" });
                self.rack_selected = None;
            }
            "delete" | "backspace"
                if self.mode == Mode::Multitrack && !self.multi_drag.key_sel.is_empty() =>
            {
                // selected keyframes go first (not the clip they are on)
                self.delete_selected_keys();
            }
            "delete" | "backspace"
                if self.mode == Mode::Multitrack
                    && self.session.as_ref().is_some_and(|s| !s.picked_tracks.is_empty()) =>
            {
                // tracks picked by their headers go (not the clips or time selected before)
                self.delete_picked_tracks();
            }
            // Shift+Delete / Shift+Backspace: ripple delete. Delete alone leaves the space
            // the clips occupied; picked empty space closes up either way, because empty
            // ground has no content — closing the gap is all Delete can do to it.
            "rippledelete"
                if self.mode == Mode::Multitrack && !self.multi_drag.key_sel.is_empty() =>
            {
                // keyframes have no gap to close: they go the usual way
                self.delete_selected_keys();
            }
            "rippledelete" if self.mode == Mode::Multitrack => {
                self.ripple_delete_selection();
            }
            "rippledelete" => {
                // in the Waveform editor, deleting from one stream already closes the gap
                if !(self.mode == Mode::Waveform
                    && self
                        .spectral_apply(crate::spectral::SpecOp::Gain(-200.0), "Delete (spectral)"))
                {
                    self.delete_selection("Delete")
                }
            }
            "delete" | "backspace" => {
                // with a spectral selection, Delete removes just those frequencies
                if !(self.mode == Mode::Waveform
                    && self
                        .spectral_apply(crate::spectral::SpecOp::Gain(-200.0), "Delete (spectral)"))
                {
                    self.delete_selection("Delete")
                }
            }
            "new" => {
                let n = self.files.len() + 1;
                self.dialog = Some(Dialog::NewFile {
                    name: format!("Untitled {n}"),
                    rate: 48000,
                    channels: 2,
                    bits: 32,
                    make_default: false,
                })
            }
            "newsession" => self.dialog = Some(self.new_session_dialog()),
            "open" => self.open_dialog(),
            "quit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "save" | "saveas" => {
                let as_ = c == "saveas";
                match self.mode {
                    Mode::Multitrack => self.save_session(as_),
                    Mode::Waveform => {
                        if let Some(id) = self.current {
                            self.save_file_menu(id, as_);
                        }
                    }
                }
            }
            "close" => {
                if let Some(id) = self.current {
                    self.request_close_file(id)
                }
            }
            "record" => self.toggle_record(),
            "spectral" => self.spectral = !self.spectral,
            "essential" => self.ws.layout.toggle(crate::workspace::PanelId::Essential),
            "play" => self.toggle_play(),
            "home" => self.set_cursor(0.0),
            "end" => {
                let e = match self.mode {
                    Mode::Waveform => self.cur().map(|f| f.data.duration()).unwrap_or(0.0),
                    Mode::Multitrack => self.session.as_ref().map(|s| s.length()).unwrap_or(0.0),
                };
                self.set_cursor(e)
            }
            "left" | "right" => {
                let step = self.view_width() / 50.0;
                let t = self.cursor() + if c == "left" { -step } else { step };
                self.set_cursor(t.max(0.0));
            }
            "marker" => self.add_marker(),
            "autolane" => {
                self.exec_or_status("view.volume_automation", ctx);
            }
            "nextmarker" | "prevmarker" | "gain" | "dupclip" | "duptrack" => {
                let id = match c {
                    "nextmarker" => "marker.next",
                    "prevmarker" => "marker.previous",
                    "gain" => "process.gain",
                    "dupclip" => "clip.duplicate",
                    _ => "track.duplicate",
                };
                self.exec_or_status(id, ctx);
            }
            "zoomin" => self.zoom(0.5, None),
            "zoomout" => self.zoom(2.0, None),
            "zoomfull" => self.zoom_full(),
            "wave" => self.request_mode(Mode::Waveform),
            "multi" => self.request_mode(Mode::Multitrack),
            "tmove" => self.tool = Tool::Move,
            "tdirect" => self.tool = Tool::Direct,
            "trazor" => self.tool = Tool::Razor,
            "tslip" => self.tool = Tool::Slip,
            "tsel" => self.tool = Tool::TimeSel,
            "tmarquee" | "tlasso" | "tbrush" | "theal"
                // the spectral tools work on the spectral display of the Waveform Editor
                if self.mode == Mode::Waveform => {
                    self.tool = match c {
                        "tmarquee" => Tool::Marquee,
                        "tlasso" => Tool::Lasso,
                        "tbrush" => Tool::Brush,
                        _ => Tool::SpotHeal,
                    };
                    self.spectral = true;
                }
            // a command id handed over without its `cmd:` prefix runs as that command instead
            // of doing nothing (ISSUES #553: the clip menu's Edit Original was lost this way)
            other if crate::commands::find(other).is_some() => {
                self.exec_or_status(other, ctx);
            }
            _ => {}
        }
    }

    /// Act on a choice made in a panel's ≡ menu.
    fn handle_panel_request(&mut self, ctx: &egui::Context) {
        let Some(req) = theme::take_panel_request(ctx) else {
            return;
        };
        // the panel whose menu was used is the one the panel commands act on (ISSUES #461)
        if let Some(p) = req.rsplit(':').next().and_then(crate::workspace::PanelId::from_title) {
            self.extra.current_panel = Some(p);
        }
        self.run_panel_request(&req, ctx);
    }

    /// A panel command (`panel.<what>`, ISSUES #461) for the current panel: the request its
    /// menu item sends. None when `id` is no panel command.
    pub(crate) fn panel_command_request(&self, id: &str) -> Result<String, String> {
        // a panel the layout no longer holds (closed, or a workspace switch or Reset took it) is
        // no current panel: the commands brought it back (ISSUES #792)
        let current = self.extra.current_panel.filter(|p| self.ws.layout.contains(*p));
        let key = current.map(|p| p.title()).unwrap_or("Editor");
        let what = match id {
            "panel.undock" => "undock",
            "panel.undock_group" => "undock_group",
            "panel.float" => "float",
            "panel.dock" => "dock",
            "panel.close" => "close",
            "panel.close_others" => "close_others",
            "panel.maximize" => "max",
            "panel.move_next" => {
                // into the next group, in the order the Move To menu lists them; with nothing
                // to move or nowhere to go, said so (it answered "Unknown command"; ISSUES #794)
                let Some(p) = current else {
                    return Err("No panel to move: click in a panel first (the editor stays where it is).".into());
                };
                let Some((rk, gi)) = crate::dock::next_group_for(&self.ws.layout, p) else {
                    return Err(format!("There is no other panel group to move {key} into."));
                };
                return Ok(format!("panel.move:{rk}:{gi}:{key}"));
            }
            _ => return Err(format!("Unknown command '{id}'")),
        };
        Ok(format!("panel.{what}:{key}"))
    }

    /// Carry out a panel request (from a panel menu, or a panel command).
    pub(crate) fn run_panel_request(&mut self, req: &str, ctx: &egui::Context) {
        let req = req.to_string();
        // a panel the person moves, floats or docks is theirs to keep (not one shown for a
        // video only: `Workspaces::shown_for_media`)
        if !req.starts_with("panel.close:")
            && let Some(p) = req.rsplit(':').next().and_then(crate::workspace::PanelId::from_title)
        {
            self.ws.keep_panel(p);
        }
        if let Some(key) = req.strip_prefix("panel.close:") {
            if let Some(p) = crate::workspace::PanelId::from_title(key) {
                self.ws.layout.remove(p);
                // kept for the next start, as float and dock are (ISSUES #460)
                self.ws.persist();
                self.status = format!("{key} panel closed (the Window menu shows it again)");
            }
        } else if let Some(key) = req.strip_prefix("panel.undock:") {
            if let Some(p) = crate::workspace::PanelId::from_title(key) {
                self.ws.layout.undock(p);
                self.ws.persist();
                self.status = format!(
                    "{key} moved to a window of its own (close the window to dock it back)"
                );
            }
        } else if let Some(rest) = req.strip_prefix("panel.move:") {
            // Move Panel To: region key, group index, panel title
            let mut it = rest.splitn(3, ':');
            let rk = it.next().and_then(|x| x.parse::<usize>().ok());
            let gi = it.next().and_then(|x| x.parse::<usize>().ok());
            let p = it.next().and_then(crate::workspace::PanelId::from_title);
            if let (Some(region), Some(gi), Some(panel)) = (rk.and_then(crate::dock::Region::from_key), gi, p) {
                self.extra.tab_drop = Some(crate::dock::TabDrop {
                    panel,
                    region,
                    gi,
                    side: crate::dock::DropSide::Into,
                });
                self.apply_tab_drop();
                self.status = format!("{} moved", panel.title());
            }
        } else if let Some(key) = req.strip_prefix("panel.float:") {
            if let Some(p) = crate::workspace::PanelId::from_title(key) {
                let c = ctx.content_rect().center();
                self.ws.layout.float(p, [c.x - 190.0, c.y - 230.0]);
                self.ws.persist();
                self.status = format!("{key} floats over the window (drag its tab onto a group to dock it)");
            }
        } else if let Some(key) = req.strip_prefix("panel.dock:") {
            if let Some(p) = crate::workspace::PanelId::from_title(key) {
                self.ws.layout.remove(p);
                self.ws.layout.show(p);
                self.ws.persist();
                self.status = format!("{key} is back in the main window");
            }
        } else if let Some(key) = req.strip_prefix("panel.undock_group:") {
            if let Some(p) = crate::workspace::PanelId::from_title(key) {
                self.ws.layout.undock_group(p);
                self.ws.persist();
                self.status = format!("{key}'s group moved to a window of its own");
            }
        } else if let Some(key) = req.strip_prefix("panel.close_others:") {
            if let Some(p) = crate::workspace::PanelId::from_title(key) {
                let n = self.ws.layout.close_others_in_group(p);
                self.ws.persist();
                self.status =
                    format!("{n} other panel(s) closed (the Window menu shows them again)");
            }
        } else if let Some(key) = req.strip_prefix("panel.max:") {
            // maximise the group (the editor alone for the editor), or put everything back
            if let Some(prev) = self.ws.maximized.take() {
                self.ws.layout = prev;
            } else {
                self.ws.maximized = Some(self.ws.layout.clone());
                let mut l = crate::workspace::Layout::default();
                if let Some(p) = crate::workspace::PanelId::from_title(key) {
                    l.left = vec![crate::workspace::Group {
                        tabs: vec![p],
                        active: 0,
                        weight: 1.0,
                    }];
                    l.left_w = 900.0;
                }
                self.ws.layout = l;
            }
        } else {
            match req.as_str() {
                "panel.reset" => self.ws.reset(),
                "panel.levels_reset" => {
                    self.meter_clip = [false; 2];
                    self.meter_hold = [0.0; 2];
                }
                // through `set_time_format`, as View > Time Display does: kept in the
                // preferences, so it sticks (ISSUES #456)
                "panel.time_decimal" | "panel.time_samples" | "panel.time_seconds" => {
                    let want = match req.as_str() {
                        "panel.time_samples" => TimeFormat::Samples,
                        "panel.time_seconds" => TimeFormat::Seconds,
                        _ => TimeFormat::Decimal,
                    };
                    if let Some(i) = TimeFormat::ALL.iter().position(|(f, _)| *f == want) {
                        self.set_time_format(i);
                    }
                }
                id => {
                    self.exec_or_status(id, ctx);
                }
            }
        }
    }

    /// Esc: close the topmost non-critical window (an effect's settings, a track EQ, an
    /// analysis window, Help). True when one was closed.
    pub fn close_top_window(&mut self) -> bool {
        if self.rack_window.take().is_some() {
            return true;
        }
        if self.track_eq_window.take().is_some() {
            return true;
        }
        if self.panels.freq {
            self.panels.freq = false;
            return true;
        }
        if self.panels.stats {
            self.panels.stats = false;
            return true;
        }
        self.extra.help_topic.take().is_some()
    }

    fn handle_dropped(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if dropped.is_empty() {
            return;
        }
        // a dropped folder brings in the media inside it
        let dropped = App::expand_folders(dropped);
        if dropped.is_empty() {
            self.status = "The dropped folder has no audio or video files.".into();
            return;
        }
        // files dropped while the Batch Processor is open go onto its list
        if let Some(Dialog::Batch { inputs, .. }) = &mut self.dialog {
            if self.extra.batch.is_none() {
                for p in dropped {
                    let s = p.to_string_lossy().to_string();
                    if audio::is_audio_path(&p) && !inputs.contains(&s) {
                        inputs.push(s);
                    }
                }
            }
            return;
        }
        // a Save Changes question is up (Close All, closing, a session waiting to open): a drop
        // would cut across it, so it is refused with a word why, as for File > Open
        // a drop with a session in it opens as one: the session first (asked about if the open
        // one has unsaved work), then the audio dropped with it into the new session; a
        // question up refuses it all
        if self.question_up()
            || self.close_after.is_some()
            || dropped.iter().any(|p| crate::library::is_session_file(p))
        {
            self.open_paths_asking(dropped);
            return;
        }

        let drop_pos = if cfg!(test) {
            ctx.input(|i| i.pointer.latest_pos())
        } else {
            self.drop_pointer_pos(ctx)
        };
        // Dropping onto the Files/Favorites browser only adds the sound to the browser. It must
        // never place a clip at the playhead just because a multitrack session happens to be open.
        let browser_drop = drop_pos
            .map(|p| self.files_drop_rects.iter().any(|r| r.contains(p)))
            .unwrap_or(false);
        // in Multitrack, audio dropped from outside goes straight onto a track (the one under
        // the pointer, the next ones for further files); sessions still open as sessions
        // a drop on a panel floating over the window lands on that panel, never on the track
        // under it
        let over_float = drop_pos
            .and_then(|p| ctx.layer_id_at(p))
            .is_some_and(|l| l.order != egui::Order::Background);
        let multi = !browser_drop && !over_float && self.mode == Mode::Multitrack && self.session.is_some();
        let target = self.multitrack_drop_target(drop_pos);
        let mut onto_tracks = vec![];
        for p in dropped {
            let ext = crate::library::ext_lower(&p);
            let is_session = matches!(ext.as_str(), "sesx" | "acsession" | "audiocraft")
                || (ext == "xml" && crate::library::is_session_file(&p));
            if browser_drop {
                self.import_path_into_browser(&p);
                continue;
            }
            // A video always goes to the Video panel, never onto a multitrack audio lane.
            if !multi || is_session || crate::video::is_video_path(&p) {
                self.open_path(&p);
                continue;
            }
            onto_tracks.push(p);
        }
        match target {
            _ if onto_tracks.is_empty() => {}
            Some((track, at)) => self.insert_paths(&onto_tracks, track, at, false),
            None => self.status = crate::ui_multi::FOLDED_DROP.into(),
        }
    }

    // ------------------------------------------------------------ menus

    /// A menu entry that runs a registered command (its shortcut comes from the registry);
    /// greyed out when `enabled` is false. Errors go to the status bar.
    /// The marker commands (Edit > Marker and View > Markers show the same list).
    fn markers_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        for (label, cmd) in [
            ("Add Marker", "marker.add"),
            ("Go to Next Marker", "marker.next"),
            ("Go to Previous Marker", "marker.previous"),
            ("Rename Marker...", "marker.rename"),
            ("Delete Marker", "marker.delete"),
            ("Export Markers...", "marker.export"),
            ("Import Markers...", "marker.import"),
        ] {
            self.menu_cmd(ui, true, label, cmd, ctx);
        }
    }

    /// A command's menu item with a check mark in the gutter when `on`.
    fn menu_cmd_check(
        &mut self,
        ui: &mut egui::Ui,
        enabled: bool,
        on: bool,
        label: &str,
        id: &str,
        ctx: &egui::Context,
    ) {
        let (sc, doc) = cmd_shortcut_doc(id);
        let r = crate::cmenu::check(ui, enabled, on, label, &sc);
        let r = if doc.is_empty() {
            r
        } else {
            r.on_hover_text(doc)
        };
        self.menu_clicked(ui, r.clicked(), id, ctx);
    }

    pub(crate) fn menu_cmd(
        &mut self,
        ui: &mut egui::Ui,
        enabled: bool,
        label: &str,
        id: &str,
        ctx: &egui::Context,
    ) {
        let (sc, doc) = cmd_shortcut_doc(id);
        let r = crate::cmenu::item(ui, enabled, label, &sc, doc);
        self.menu_clicked(ui, r.clicked(), id, ctx);
    }

    /// A menu entry of command `id` `clicked`: the menu closes, then the command runs.
    fn menu_clicked(&mut self, ui: &mut egui::Ui, clicked: bool, id: &str, ctx: &egui::Context) {
        if clicked {
            ui.close();
            self.exec_or_status(id, ctx);
        }
    }

    /// Edit and Clip menus' Ripple Delete submenu (the Multitrack editor only).
    fn ripple_delete_menu(&mut self, ui: &mut egui::Ui, multi_on: bool, clip_sel: bool, multi_sel: bool, ctx: &egui::Context) {
        ui.add_enabled_ui(multi_on, |ui| {
            crate::cmenu::submenu(ui, "Ripple Delete", |ui| {
                self.menu_cmd(ui, clip_sel, "Selected Clips", "edit.ripple_delete_clips", ctx);
                self.menu_cmd(ui, multi_sel, "Time Selection in All Tracks", "edit.ripple_delete_time", ctx);
            });
        });
    }

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // what is open decides which entries are available (greyed out otherwise, like the original)
        let wave_file = self.mode == Mode::Waveform && self.cur().is_some();
        let has_file = self.current.is_some();
        let has_session = self.session.is_some();
        let multi_on = self.mode == Mode::Multitrack && has_session;
        let has_wave_sel = self
            .cur()
            .map(|f| f.selection.map(|(a, b)| b > a).unwrap_or(false))
            .unwrap_or(false);
        let multi_sel = self
            .session
            .as_ref()
            .and_then(|s| s.selection)
            .map(|(a, b)| b - a > 0.001)
            .unwrap_or(false);
        let clip_sel = multi_on
            && self
                .session
                .as_ref()
                .map(|s| s.selected_clip.is_some() || !s.selected_clips.is_empty())
                .unwrap_or(false);
        let can_edit = if self.mode == Mode::Waveform {
            wave_file
        } else {
            clip_sel || multi_sel
        };
        let has_path = match self.mode {
            Mode::Multitrack => self
                .session
                .as_ref()
                .map(|s| s.path.is_some())
                .unwrap_or(false),
            Mode::Waveform => self.cur().map(|f| f.path.is_some()).unwrap_or(false),
        };
        let any_dirty = self.files.iter().any(|f| f.dirty())
            || self.session.as_ref().map(|s| s.dirty).unwrap_or(false);
        let can_revert = wave_file
            && self
                .cur()
                .map(|f| f.path.is_some() && f.dirty())
                .unwrap_or(false);
        let stereo_file = wave_file && self.cur().map(|f| f.data.channels() > 1).unwrap_or(false);
        // the menu bar on craft-ui: one craft menu per title, its rows drawn by the same menu code
        // (through `cmenu`'s craft rows). Only the open menu's body
        // runs, so the bodies share the app through one cell.
        {
            let me = std::cell::RefCell::new(&mut *self);
            let titles = vec![
                craft_ui::menu::MenuTitle::new("File", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    crate::cmenu::submenu(ui, "New", |ui| {
                    if mi(ui, "Multitrack Session...", "Ctrl+Shift+N") {
                        this.run("newsession", &ctx);
                    }
                    if mi(ui, "Audio File...", "Ctrl+N") {
                        this.run("new", &ctx);
                    }
                });
                if mi(ui, "Open...", "Ctrl+O") {
                    this.open_dialog();
                }
                if mi(ui, "Import Video File...", "Ctrl+Shift+I") {
                    this.run("cmd:file.import_video", &ctx);
                }
                this.menu_cmd(ui, true, "Import Folder...", "file.import_folder", &ctx);
                crate::cmenu::submenu(ui, "Open Append", |ui| {
                    this.menu_cmd(ui, true, "To New...", "file.open_append_new", &ctx);
                    this.menu_cmd(
                        ui,
                        has_file,
                        "To Current...",
                        "file.open_append_current",
                        &ctx,
                    );
                });
                crate::cmenu::submenu(ui, "Open Recent", |ui| {
                    if this.recent.is_empty() {
                        crate::cw::text_as(ui, "No recent files", crate::cw::Look::new().muted());
                    }
                    let mut pick: Option<PathBuf> = None;
                    for p in &this.recent {
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        if crate::cmenu::item(ui, true, &(name), "", "")
                            .on_hover_text(p.display().to_string())
                            .clicked()
                        {
                            pick = Some(p.clone());
                            ui.close();
                        }
                    }
                    if !this.recent.is_empty() {
                        crate::cmenu::sep(ui);
                        if crate::cmenu::item(ui, true, "Clear Missing", "", "List the sessions whose files are no longer in their folders, to take them out (checked in the background)").clicked() {
                            this.clear_missing_recent();
                            ui.close();
                        }
                        if crate::cmenu::item(ui, true, "Clear Recent", "", "").clicked() {
                            this.recent.clear();
                            this.recent_changed();
                            // never the person's real list from a screenshot or test run
                            if this.screenshot.is_none() {
                                this.save_recent();
                            }
                            ui.close();
                        }
                    }
                    if let Some(p) = pick {
                        // as File > Open: never across a question, unsaved work asked about, and
                        // the editor it shows decided there. Not looked at on disk first (an
                        // entry on an offline share would hold the window): a load that fails
                        // says so, and its message offers Remove from List (rule R2)
                        this.open_recent(p);
                    }
                });
                this.menu_cmd(ui, has_path, "Reveal in Explorer", "file.reveal", &ctx);
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, has_file, "Close", "Ctrl+W", "")
                    .clicked()
                {
                    this.run("close", &ctx);
                    ui.close();
                }
                this.menu_cmd(
                    ui,
                    has_file || has_session,
                    "Close All",
                    "file.close_all",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    has_session,
                    "Close Unused Media",
                    "file.close_unused",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    has_session,
                    "Close Session and Its Media",
                    "file.close_session_media",
                    &ctx,
                );
                let several = this.extra.parked.len() + usize::from(has_session) > 1;
                this.menu_cmd(ui, several, "Switch to Next Open Session", "file.next_session", &ctx);
                this.menu_cmd(ui, has_session, "Relink Media...", "file.relink", &ctx);
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, has_file || has_session, "Save", "Ctrl+S", "")
                    .clicked()
                {
                    this.run("save", &ctx);
                    ui.close();
                }
                if crate::cmenu::item(ui, has_file || has_session, "Save As...", "Ctrl+Shift+S", "")
                    .clicked()
                {
                    this.run("saveas", &ctx);
                    ui.close();
                }
                this.menu_cmd(
                    ui,
                    has_wave_sel,
                    "Save Selection As...",
                    "file.save_selection_as",
                    &ctx,
                );
                this.menu_cmd(ui, any_dirty, "Save All", "file.save_all", &ctx);
                this.menu_cmd(ui, can_revert, "Revert to Saved", "file.revert", &ctx);
                crate::cmenu::sep(ui);
                crate::cmenu::submenu(ui, "Import", |ui| {
                    if mi(ui, "File...", "Ctrl+I") {
                        this.open_dialog();
                    }
                    this.menu_cmd(
                        ui,
                        true,
                        "Files into Multitrack...",
                        "multitrack.insert_files",
                        &ctx,
                    );
                    this.menu_cmd(ui, true, "Markers from CSV...", "marker.import", &ctx);
                    crate::cmenu::sep(ui);
                    this.menu_cmd(
                        ui,
                        true,
                        "Application Settings...",
                        "file.import_settings",
                        &ctx,
                    );
                });
                crate::cmenu::submenu(ui, "Export", |ui| {
                    this.menu_cmd(ui, has_file, "File...", "file.export_file", &ctx);
                    let has_video = matches!(this.video, crate::video::VideoState::Ready(_));
                    this.menu_cmd(ui, has_video, "Video with Mix...", "file.export_video", &ctx);
                    ui.add_enabled_ui(has_session, |ui| {
                        crate::cmenu::submenu(ui, "Multitrack Mixdown", |ui| {
                            this.menu_cmd(
                                ui,
                                true,
                                "Entire Session...",
                                "file.export_mixdown",
                                &ctx,
                            );
                            this.menu_cmd(
                                ui,
                                multi_sel,
                                "Time Selection...",
                                "file.export_mixdown_selection",
                                &ctx,
                            );
                        });
                    });
                    if crate::cmenu::item(ui, has_session, "Session...", "", "")
                        .clicked()
                    {
                        this.save_session(true);
                        ui.close();
                    }
                    this.menu_cmd(ui, true, "Markers to CSV...", "marker.export", &ctx);
                    this.menu_cmd(
                        ui,
                        has_file,
                        "Analysis Report...",
                        "file.export_report",
                        &ctx,
                    );
                    crate::cmenu::sep(ui);
                    this.menu_cmd(
                        ui,
                        true,
                        "Application Settings...",
                        "file.export_settings",
                        &ctx,
                    );
                });
                crate::cmenu::sep(ui);
                this.menu_cmd(ui, true, "Batch Processor...", "file.batch_process", &ctx);
                crate::cmenu::sep(ui);
                if mi(ui, "Exit", "Ctrl+Q") {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                }),
                craft_ui::menu::MenuTitle::new("Edit", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    let undo_label = this.undo_label();
                let ul = format!("Undo {}", undo_label.clone().unwrap_or_default());
                if crate::cmenu::item(ui, undo_label.is_some(), ul.trim_end(), "Ctrl+Z", "")
                    .clicked()
                {
                    this.undo();
                    ui.close();
                }
                if mi(ui, "Redo", "Ctrl+Shift+Z") {
                    this.redo();
                }
                let last = this
                    .last_cmd
                    .as_deref()
                    .and_then(crate::commands::find)
                    .map(|c| format!("Repeat {}", c.title))
                    .unwrap_or_else(|| "Repeat Last Command".into());
                this.menu_cmd(ui, this.last_cmd.is_some(), &last, "edit.repeat_last", &ctx);
                crate::cmenu::sep(ui);
                crate::cmenu::submenu(ui, "Tools", |ui| {
                    for (label, id, sc, t) in [
                        ("Move", "tool.move", "V", Tool::Move),
                        ("Razor", "tool.razor", "R", Tool::Razor),
                        ("Slip", "tool.slip", "Y", Tool::Slip),
                        ("Time Selection", "tool.time", "T", Tool::TimeSel),
                        (
                            "Direct Selection",
                            "tool.direct_selection",
                            "A",
                            Tool::Direct,
                        ),
                        ("Marquee Selection", "tool.marquee", "E", Tool::Marquee),
                        ("Lasso Selection", "tool.lasso", "D", Tool::Lasso),
                        ("Paintbrush Selection", "tool.brush", "P", Tool::Brush),
                        ("Spot Healing Brush", "tool.spot_heal", "B", Tool::SpotHeal),
                    ] {
                        let on = this.tool == t;
                        if crate::cmenu::radio(ui, true, on, label, sc).clicked() {
                            if let Err(e) = this.exec(id, &ctx) {
                                this.status = e;
                            }
                            ui.close();
                        }
                    }
                });
                crate::cmenu::sep(ui);
                ui.add_enabled_ui(wave_file, |ui| {
                    crate::cmenu::submenu(ui, "Enable Channels", |ui| {
                        let en = this.cur().map(|f| f.enabled_ch.clone()).unwrap_or_default();
                        for (i, (label, id)) in
                            [("Left", "edit.enable_left"), ("Right", "edit.enable_right")]
                                .into_iter()
                                .enumerate()
                        {
                            let on = en.get(i).copied().unwrap_or(false);
                            let exists = i < en.len();
                            if crate::cmenu::check(ui, exists, on, label, "").clicked()
                                && let Err(e) = this.exec(id, &ctx) {
                                    this.status = e;
                                }
                        }
                    });
                });
                this.clipboard_menu(ui, &ctx);
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, can_edit, "Cut", "Ctrl+X", "")
                    .clicked()
                {
                    this.cut();
                    ui.close();
                }
                if crate::cmenu::item(ui, can_edit, "Copy", "Ctrl+C", "")
                    .clicked()
                {
                    this.copy();
                    ui.close();
                }
                this.menu_cmd(
                    ui,
                    wave_file && has_wave_sel,
                    "Copy to New",
                    "edit.copy_to_new",
                    &ctx,
                );
                if mi(ui, "Paste", "Ctrl+V") {
                    this.paste(false);
                }
                if mi(ui, "Paste to New", "Ctrl+Alt+V") {
                    this.paste_new();
                }
                if crate::cmenu::item(ui, wave_file, "Mix Paste...", "Ctrl+Shift+V", "")
                    .clicked()
                {
                    this.paste(true);
                    ui.close();
                }
                if crate::cmenu::item(ui, can_edit, "Delete", "Delete", "")
                    .clicked()
                {
                    this.run("delete", &ctx);
                    ui.close();
                }
                this.ripple_delete_menu(ui, multi_on, clip_sel, multi_sel, &ctx);
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, wave_file && has_wave_sel, "Crop", "Ctrl+T", "")
                    .clicked()
                {
                    this.crop();
                    ui.close();
                }
                crate::cmenu::sep(ui);
                crate::cmenu::submenu(ui, "Select", |ui| {
                    if mi(ui, "Select All", "Ctrl+A") {
                        this.select_all();
                    }
                    if mi(ui, "Deselect All", "Ctrl+Shift+A") {
                        this.run("none", &ctx);
                    }
                    this.menu_cmd(ui, true, "Select Current View", "edit.select_view", &ctx);
                    this.menu_cmd(
                        ui,
                        true,
                        "Select Playhead to Start",
                        "edit.select_to_start",
                        &ctx,
                    );
                    this.menu_cmd(
                        ui,
                        true,
                        "Select Playhead to End",
                        "edit.select_to_end",
                        &ctx,
                    );
                    this.menu_cmd(
                        ui,
                        multi_on,
                        "Select All Clips in Selected Track",
                        "edit.select_track_clips",
                        &ctx,
                    );
                    if wave_file {
                        crate::cmenu::sep(ui);
                        this.menu_cmd(
                            ui,
                            true,
                            "Select All Frequencies",
                            "spectral.select_all",
                            &ctx,
                        );
                        this.menu_cmd(
                            ui,
                            true,
                            "Select Inverse (Spectral)",
                            "spectral.invert",
                            &ctx,
                        );
                    }
                });
                crate::cmenu::submenu(ui, "Insert", |ui| {
                    if crate::cmenu::item(ui, wave_file, "Silence...", "", "")
                        .clicked()
                    {
                        this.dialog = Some(Dialog::InsertSilence { secs: 1.0 });
                        ui.close();
                    }
                    if mi(ui, "Marker", "M") {
                        this.add_marker();
                    }
                    this.menu_cmd(
                        ui,
                        true,
                        "Files into Multitrack...",
                        "multitrack.insert_files",
                        &ctx,
                    );
                    if crate::cmenu::item(ui, wave_file, "Current File into Multitrack", "", "")
                        .clicked()
                    {
                        this.insert_current_into_multitrack(false);
                        ui.close();
                    }
                });
                crate::cmenu::submenu(ui, "Marker", |ui| this.markers_menu(ui, &ctx));
                ui.add_enabled_ui(wave_file && has_wave_sel, |ui| {
                    crate::cmenu::submenu(ui, "Zero Crossings", |ui| {
                        this.menu_cmd(
                            ui,
                            true,
                            "Adjust Selection Inward",
                            "edit.zero_cross_in",
                            &ctx,
                        );
                        this.menu_cmd(
                            ui,
                            true,
                            "Adjust Selection Outward",
                            "edit.zero_cross_out",
                            &ctx,
                        );
                    });
                });
                crate::cmenu::submenu(ui, "Snapping", |ui| {
                    if crate::cmenu::check(ui, true, this.snapping, "Snapping", "S").clicked() {
                        this.snapping = !this.snapping;
                        ui.close();
                    }
                });
                crate::cmenu::sep(ui);
                this.menu_cmd(ui, true, "Batch Process", "file.batch_process", &ctx);
                this.menu_cmd(
                    ui,
                    stereo_file,
                    "Extract Channels to Mono Files",
                    "edit.extract_mono",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    wave_file,
                    "Interpret Sample Rate...",
                    "edit.interpret_sample_rate",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    wave_file,
                    "Frequency Band Splitter...",
                    "edit.frequency_band_splitter",
                    &ctx,
                );
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, wave_file, "Convert Sample Type...", "Shift+T", "")
                    .clicked()
                {
                    if let Err(e) = this.exec("edit.convert", &ctx) {
                        this.status = e;
                    }
                    ui.close();
                }
                this.menu_cmd(ui, wave_file, "Gain...", "process.gain", &ctx);
                this.menu_cmd(
                    ui,
                    wave_file,
                    "Repair Clipped Peaks",
                    "process.declip",
                    &ctx,
                );
                crate::cmenu::sep(ui);
                this.menu_cmd(ui, clip_sel, "Edit Source File", "clip.edit_source", &ctx);
                crate::cmenu::sep(ui);
                this.menu_cmd(
                    ui,
                    true,
                    "Convert Unsupported Files...",
                    "file.convert_unsupported",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    true,
                    "Keyboard Shortcuts...",
                    "edit.keyboard_shortcuts",
                    &ctx,
                );
                this.menu_cmd(ui, true, "Export Shortcut Set...", "edit.export_shortcut_set", &ctx);
                this.menu_cmd(ui, true, "Import Shortcut Set...", "edit.import_shortcut_set", &ctx);
                crate::cmenu::submenu(ui, "MIDI", |ui| {
                    this.menu_cmd(ui, true, "Send Test Note to MIDI Out", "midi.test_note", &ctx);
                    this.menu_cmd(ui, true, "Rescan MIDI Devices", "midi.rescan", &ctx);
                });
                crate::cmenu::submenu(ui, "Preferences", |ui| {
                    for (i, c) in crate::prefs::CATEGORIES.iter().enumerate() {
                        if mi(
                            ui,
                            &format!("{c}..."),
                            if i == 0 { "Ctrl+Shift+K" } else { "" },
                        ) {
                            this.open_prefs(c);
                        }
                        if i == 0 {
                            crate::cmenu::sep(ui);
                        }
                    }
                });
                }),
                craft_ui::menu::MenuTitle::new("Multitrack", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    // only while a script runs: Stop
                    if this.extra.script.is_some() {
                        this.menu_cmd(ui, true, "Stop Script", "script.stop", &ctx);
                        crate::cmenu::sep(ui);
                    }
                    // the saved scripts: a click runs one on the session (one undo step)
                    crate::cmenu::submenu(ui, "Scripts", |ui| {
                        this.menu_cmd(ui, true, "Script Window", "window.script", &ctx);
                        crate::cmenu::sep(ui);
                        let saved = this.extra.script_doc.kept_scripts().to_vec();
                        if saved.is_empty() {
                            let _ = crate::cmenu::item(ui, false, "No saved scripts yet", "", "");
                        }
                        let can = this.extra.script.is_none() && this.session.is_some();
                        for (name, p) in saved {
                            if crate::cmenu::item(ui, can, &name, "", "Run it on the session (one undo step)").clicked() {
                                if let Err(e) = this.run_saved_script(&p) {
                                    this.message("Script", &e);
                                }
                                ui.close();
                            }
                        }
                        crate::cmenu::sep(ui);
                        this.menu_cmd(ui, true, "Open Scripts Folder", "script.open_folder", &ctx);
                    });
                    crate::cmenu::submenu(ui, "Track", |ui| {
                    this.menu_cmd(ui, true, "Add Mono Audio Track", "track.add_mono", &ctx);
                    this.menu_cmd(ui, true, "Add Stereo Audio Track", "track.add_stereo", &ctx);
                    this.menu_cmd(ui, true, "Add Stereo Bus Track", "track.add_bus", &ctx);
                    crate::cmenu::sep(ui);
                    this.menu_cmd(
                        ui,
                        multi_on,
                        "Duplicate Selected Track",
                        "track.duplicate",
                        &ctx,
                    );
                    this.menu_cmd(ui, multi_on, "Delete Selected Track", "track.delete", &ctx);
                    this.menu_cmd(
                        ui,
                        multi_on,
                        "Rename Selected Track...",
                        "track.rename",
                        &ctx,
                    );
                    this.menu_cmd(ui, multi_on, "Move Track Up", "track.move_up", &ctx);
                    this.menu_cmd(ui, multi_on, "Move Track Down", "track.move_down", &ctx);
                    crate::cmenu::sep(ui);
                    // track groups: a folder of tracks that folds into one row
                    this.menu_cmd(ui, multi_on, "Group Tracks", "track.group", &ctx);
                    let in_group = this.current_track_group().is_ok();
                    let any_group = this.session.as_ref().is_some_and(|s| !s.track_groups.is_empty());
                    this.menu_cmd(ui, multi_on && in_group, "Ungroup Tracks", "track.ungroup", &ctx);
                    this.menu_cmd(ui, multi_on && in_group, "Fold or Unfold Group", "track.group_fold", &ctx);
                    this.menu_cmd(ui, multi_on && any_group, "Fold or Unfold All Groups", "track.group_fold_all", &ctx);
                    this.menu_cmd(ui, multi_on && in_group, "Delete Group...", "track.group_delete", &ctx);
                    crate::cmenu::sep(ui);
                    this.menu_cmd(
                        ui,
                        multi_on,
                        "Mute / Unmute All Tracks",
                        "track.mute_all",
                        &ctx,
                    );
                    this.menu_cmd(ui, multi_on, "Clear All Solos", "track.solo_clear", &ctx);
                    crate::cmenu::sep(ui);
                    this.menu_cmd(
                        ui,
                        true,
                        "Show/Hide Volume Automation Lane",
                        "view.volume_automation",
                        &ctx,
                    );
                    this.menu_cmd(
                        ui,
                        multi_on,
                        "Add Volume Automation Point",
                        "track.automation_point",
                        &ctx,
                    );
                    this.menu_cmd(
                        ui,
                        multi_on,
                        "Clear Volume Automation",
                        "track.automation_clear",
                        &ctx,
                    );
                });
                if crate::cmenu::item(ui, this.selected_file.or(this.current).is_some(), "Insert File", "", "")
                    .clicked()
                {
                    if let Some(id) = this.selected_file.or(this.current) {
                        this.insert_into_multitrack(id);
                    }
                    ui.close();
                }
                this.menu_cmd(ui, true, "Insert Files...", "multitrack.insert_files", &ctx);
                crate::cmenu::sep(ui);
                ui.add_enabled_ui(has_session, |ui| {
                    crate::cmenu::submenu(ui, "Mixdown Session to New File", |ui| {
                        if mi(ui, "Entire Session", "") {
                            this.mixdown(false, false);
                        }
                        if crate::cmenu::item(ui, multi_sel, "Time Selection", "", "")
                            .clicked()
                        {
                            this.mixdown(true, false);
                            ui.close();
                        }
                    });
                    crate::cmenu::submenu(ui, "Bounce to New Track", |ui| {
                        this.menu_cmd(ui, true, "Selected Track", "multitrack.bounce_track", &ctx);
                        this.menu_cmd(
                            ui,
                            multi_sel,
                            "Time Selection",
                            "multitrack.bounce_selection",
                            &ctx,
                        );
                    });
                });
                crate::cmenu::sep(ui);
                this.metronome_menu(ui, &ctx);
                this.track_visibility_menu(ui, &ctx);
                theme::check_toggle(ui, &mut this.show_env, "Show Clip Volume Envelopes", "");
                theme::check_toggle(ui, &mut this.show_pan_env, "Show Clip Pan Envelopes", "");
                theme::check_toggle(ui, &mut this.snapping, "Snapping", "");
                crate::cmenu::sep(ui);
                this.menu_cmd(
                    ui,
                    has_session,
                    "Convert Curves for Audition",
                    "session.convert_for_audition",
                    &ctx,
                );
                }),
                craft_ui::menu::MenuTitle::new("Clip", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    this.menu_cmd(ui, clip_sel, "Edit Source File", "clip.edit_source", &ctx);
                this.menu_cmd(ui, clip_sel, "Edit Original", "clip.edit_original", &ctx);
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, has_session, "Split", "Ctrl+K", "")
                    .clicked()
                {
                    this.split_at_playhead();
                    ui.close();
                }
                this.menu_cmd(
                    ui,
                    has_session,
                    "Split at Markers",
                    "clip.split_markers",
                    &ctx,
                );
                if crate::cmenu::item(ui, clip_sel, "Delete", "Delete", "")
                    .clicked()
                {
                    this.delete_selected_clip();
                    ui.close();
                }
                this.ripple_delete_menu(ui, multi_on, clip_sel, multi_sel, &ctx);
                crate::cmenu::sep(ui);
                this.menu_cmd(
                    ui,
                    clip_sel && multi_sel,
                    "Trim to Time Selection",
                    "clip.trim_selection",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    clip_sel,
                    "Trim Start to Playhead",
                    "clip.trim_start",
                    &ctx,
                );
                this.menu_cmd(ui, clip_sel, "Trim End to Playhead", "clip.trim_end", &ctx);
                crate::cmenu::sep(ui);
                let muted = this
                    .session
                    .as_ref()
                    .and_then(|s| {
                        s.selected_clip
                            .and_then(|id| s.find_clip(id))
                            .map(|(t, c)| s.tracks[t].clips[c].muted)
                    })
                    .unwrap_or(false);
                this.menu_cmd_check(ui, clip_sel, muted, "Mute", "clip.mute", &ctx);
                this.menu_cmd(ui, clip_sel, "Duplicate", "clip.duplicate", &ctx);
                this.clip_gain_menu(ui, clip_sel, &ctx);
                this.menus_item(ui, clip_sel, "Bring to Front", "clip.bring_front", &ctx);
                this.clip_group_menu(ui, &ctx);
                this.menu_cmd(
                    ui,
                    this.session.is_some(),
                    "Match Clip Loudness",
                    "clip.match_loudness",
                    &ctx,
                );
                crate::cmenu::sep(ui);
                ui.add_enabled_ui(clip_sel, |ui| {
                    crate::cmenu::submenu(ui, "Fade In", |ui| {
                        this.menu_cmd(ui, true, "Fade In", "clip.fade_in", &ctx);
                        this.menus_item(ui, true, "Remove Fade In", "clip.fade_in_remove", &ctx);
                    });
                    crate::cmenu::submenu(ui, "Fade Out", |ui| {
                        this.menu_cmd(ui, true, "Fade Out", "clip.fade_out", &ctx);
                        this.menus_item(ui, true, "Remove Fade Out", "clip.fade_out_remove", &ctx);
                    });
                });
                this.menu_cmd(
                    ui,
                    clip_sel,
                    "Crossfade with Next Clip",
                    "clip.crossfade",
                    &ctx,
                );
                crate::cmenu::sep(ui);
                let stretch = this.stretch_mode;
                this.menu_cmd_check(
                    ui,
                    true,
                    stretch,
                    "Global Clip Stretching",
                    "view.toggle_clip_stretch",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    clip_sel,
                    "Clip Effects in Effects Rack",
                    "window.clip_effects",
                    &ctx,
                );
                }),
                craft_ui::menu::MenuTitle::new("Effects", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    this.effects_menu(ui);
                }),
                craft_ui::menu::MenuTitle::new("Favorites", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    this.favorites_menu(ui);
                }),
                craft_ui::menu::MenuTitle::new("View", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    if crate::cmenu::radio(
                    ui,
                    true,
                    this.mode == Mode::Waveform,
                    "Waveform Editor",
                    "8",
                )
                .clicked()
                {
                    this.request_mode(Mode::Waveform);
                    ui.close();
                }
                if crate::cmenu::radio(
                    ui,
                    true,
                    this.mode == Mode::Multitrack,
                    "Multitrack Editor",
                    "9",
                )
                .clicked()
                {
                    this.request_mode(Mode::Multitrack);
                    ui.close();
                }
                crate::cmenu::sep(ui);
                theme::check_toggle(
                    ui,
                    &mut this.spectral,
                    "Show Spectral Frequency Display",
                    "Shift+D",
                );
                this.menu_cmd(
                    ui,
                    true,
                    "Show/Hide Spectral Pitch Display",
                    "view.pitch_display",
                    &ctx,
                );
                let rms = this.prefs.show_rms;
                this.menu_cmd_check(ui, true, rms, "Show RMS in Waveform", "view.show_rms", &ctx);
                theme::check_toggle(ui, &mut this.auto_scroll, "Auto-scroll During Playback", "");
                this.menu_cmd(ui, true, "Next Colour Theme", "view.theme_toggle", &ctx);
                theme::check_toggle(ui, &mut this.show_multitrack_tools, "Multitrack Tools", "");
                theme::check_toggle(ui, &mut this.show_env, "Show Clip Volume Envelopes", "");
                theme::check_toggle(ui, &mut this.show_pan_env, "Show Clip Pan Envelopes", "");
                this.menu_cmd(
                    ui,
                    true,
                    "Show/Hide Volume Automation Lane",
                    "view.volume_automation",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    true,
                    "Add Volume Automation Point",
                    "track.automation_point",
                    &ctx,
                );
                this.menu_cmd(
                    ui,
                    true,
                    "Clear Volume Automation",
                    "track.automation_clear",
                    &ctx,
                );
                theme::check_toggle(
                    ui,
                    &mut this.return_on_stop,
                    "Return Playhead to Start on Stop",
                    "",
                );
                crate::cmenu::sep(ui);
                if mi(ui, "Zoom In", "=") {
                    this.zoom(0.5, None);
                }
                if mi(ui, "Zoom Out", "-") {
                    this.zoom(2.0, None);
                }
                if mi(ui, "Zoom Out Full", "\\") {
                    this.zoom_full();
                }
                if mi(ui, "Zoom to Selection", "") {
                    this.zoom_selection();
                }
                this.menu_cmd(ui, true, "Zoom In Amplitude", "view.zoom_in_amp", &ctx);
                this.menu_cmd(ui, true, "Zoom Out Amplitude", "view.zoom_out_amp", &ctx);
                this.menu_cmd(
                    ui,
                    true,
                    "Reset Amplitude Zoom",
                    "view.zoom_reset_amp",
                    &ctx,
                );
                crate::cmenu::sep(ui);
                crate::cmenu::submenu(ui, "Markers", |ui| this.markers_menu(ui, &ctx));
                crate::cmenu::sep(ui);
                crate::cmenu::submenu(ui, "Time Display", |ui| {
                    for (i, (f, name)) in TimeFormat::ALL.iter().enumerate() {
                        if crate::cmenu::radio(ui, true, this.time_format == *f, name, "").clicked() {
                            this.set_time_format(i);
                            ui.close();
                        }
                    }
                });
                crate::cmenu::submenu(ui, "Status Bar", |ui| {
                    for (i, n) in STATUS_ITEMS.iter().enumerate() {
                        theme::check_toggle(ui, &mut this.status_items[i], n, "");
                    }
                });
                }),
                craft_ui::menu::MenuTitle::new("Window", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    this.window_menu(ui);
                }),
                craft_ui::menu::MenuTitle::new("Help", |ui| {
                    let mut guard = me.borrow_mut();
                    let this: &mut App = &mut guard;
                    this.menu_cmd(ui, true, "AudioCraft Help...", "help.manual", &ctx);
                crate::cmenu::sep(ui);
                if mi(ui, "Command Palette...", "Ctrl+Shift+P") {
                    this.palette = Some(String::new());
                }
                if mi(ui, "Keyboard Shortcuts", "") {
                    this.dialog = Some(Dialog::Shortcuts);
                }
                crate::cmenu::sep(ui);
                this.menu_cmd(
                    ui,
                    true,
                    "Open Settings Folder",
                    "help.settings_folder",
                    &ctx,
                );
                crate::cmenu::sep(ui);
                if mi(ui, "About AudioCraft", "") {
                    this.dialog = Some(Dialog::About);
                }
                }),
            ];
            {
                use craft_ui::contract::Show as _;
                craft_ui::menu::MenuBar::new("Main menu", titles).show(ui);
            }
        }
    }

    pub fn edit_selected_clip_source(&mut self) {
        let fid = self.session.as_ref().and_then(|s| {
            let (t, c) = s.selected_clip.and_then(|id| s.find_clip(id))?;
            Some(s.tracks[t].clips[c].file_id)
        });
        if let Some(fid) = fid {
            self.switch_mode(Mode::Waveform);
            self.current = Some(fid);
            self.essential.from_session = true;
        }
    }

    /// Leave the clip's file without applying anything and return to the multitrack session.
    pub fn essential_back(&mut self) {
        self.essential.from_session = false;
        if self.session.is_some() {
            self.switch_mode(Mode::Multitrack);
            self.status = "Back to the session; nothing was applied".into();
        }
    }

    fn favorites_menu(&mut self, ui: &mut egui::Ui) {
        let wave = self.mode == Mode::Waveform && self.cur().is_some();
        ui.add_enabled_ui(wave, |ui| {
            for name in crate::panels::FAVORITES {
                if crate::cmenu::item(ui, true, name, "", "").clicked() {
                    self.apply_favorite(name);
                    ui.close();
                }
            }
        });
    }

    // ------------------------------------------------------------ toolbar

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let w = self.mode == Mode::Waveform;
            if seg_button(ui, Icon::Waveform, "Waveform", w)
                .on_hover_text("Waveform Editor (8)")
                .clicked()
            {
                self.request_mode(Mode::Waveform);
            }
            if seg_button(ui, Icon::Multitrack, "Multitrack", !w)
                .on_hover_text("Multitrack Editor (9)")
                .clicked()
            {
                self.request_mode(Mode::Multitrack);
            }
            ui.add_space(8.0);
            sep(ui);
            // unavailable buttons are greyed out (the spectral display only exists in the
            // Waveform Editor; Move/Razor/Slip only in Multitrack; the spectral tools need the
            // spectral display)
            let r = ui
                .add_enabled_ui(w, |ui| {
                    icon_button(
                        ui,
                        Icon::Spectral,
                        self.spectral && w,
                        "Show Spectral Frequency Display (Shift+D)",
                    )
                })
                .inner;
            if r.clicked() {
                self.spectral = !self.spectral;
            }
            let r = ui
                .add_enabled_ui(w, |ui| {
                    icon_button(
                        ui,
                        Icon::Pitch,
                        self.pitch_display && w,
                        "Show Spectral Pitch Display",
                    )
                })
                .inner;
            if r.clicked() {
                self.pitch_display = !self.pitch_display;
            }
            sep(ui);
            // a spectral tool chosen while it cannot be used falls back to Time Selection
            let spec_ok = w && self.spectral;
            if (self.tool.is_spectral() && !spec_ok)
                || (!w && self.tool.is_spectral())
                || (w
                    && matches!(
                        self.tool,
                        Tool::Move | Tool::Direct | Tool::Razor | Tool::Slip
                    ))
            {
                self.tool = Tool::TimeSel;
            }
            for (t, ic, tip) in [
                (Tool::Move, Icon::Move, "Move Tool (V)"),
                (
                    Tool::Direct,
                    Icon::Direct,
                    "Direct Selection Tool (A): keyframes and their curve handles",
                ),
                (Tool::Razor, Icon::Razor, "Razor Tool (R)"),
                (Tool::Slip, Icon::Slip, "Slip Tool (Y)"),
                (Tool::TimeSel, Icon::TimeSel, "Time Selection Tool (T)"),
                (Tool::Marquee, Icon::Marquee, "Marquee Selection Tool (E)"),
                (Tool::Lasso, Icon::Lasso, "Lasso Selection Tool (D)"),
                (Tool::Brush, Icon::Brush, "Paintbrush Selection Tool (P)"),
                (Tool::SpotHeal, Icon::Heal, "Spot Healing Brush Tool (B)"),
            ] {
                let enabled = match t {
                    Tool::TimeSel => true,
                    Tool::Move | Tool::Direct | Tool::Razor | Tool::Slip => !w,
                    _ => spec_ok,
                };
                let r = ui
                    .add_enabled_ui(enabled, |ui| icon_button(ui, ic, self.tool == t, tip))
                    .inner;
                if r.clicked() {
                    self.tool = t;
                }
            }
            if self.tool == Tool::Brush || self.tool == Tool::SpotHeal {
                ui.add_space(6.0);
                bar_number(ui, "Size", &mut self.drag_state.brush_px, 2.0..=200.0, "px", "Brush size");
                if self.tool == Tool::Brush {
                    ui.add_space(6.0);
                    bar_number(
                        ui,
                        "Opacity",
                        &mut self.drag_state.brush_opacity,
                        1.0..=100.0,
                        "%",
                        "How strongly painted areas are selected",
                    );
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // the app name, workspace tabs and Search Help fit the room the tools leave
                self.workspace_bar_rtl(ui);
            });
        });
    }

    // ------------------------------------------------------------ screenshot

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else {
            return;
        };
        ctx.request_repaint();
        // diagnostic: AUDIOCRAFT_SHOT_PLUGIN=name opens that installed VST3/CLAP effect in the
        // Plug-ins panel, and the shot also saves `<name>-native.png` with the docked editor
        if let Ok(want) = std::env::var("AUDIOCRAFT_SHOT_PLUGIN") {
            if self.frame_count == 10 {
                self.shot_open_plugin(&want);
            }
            // play through the app's own engine (rendered here, no sound device) and report
            // the rack's levels; at frame 70 a live edit turns the first parameter down
            if (40..110).contains(&self.frame_count) {
                if self.frame_count == 40 {
                    let mut e = self.engine.lock();
                    e.playing = true;
                    e.pos = 0.0;
                    e.end = 1e9;
                    e.looping = true;
                }
                if self.frame_count == 70
                    && let Some(id) = self.current {
                        let t = crate::rack::RackTarget::File(id);
                        if let Some((_, mut slots, _)) = self.rack_get(t) {
                            if let Some(crate::dsp::EffectSlot {
                                effect: crate::dsp::Effect::Plugin { params, .. },
                                ..
                            }) = slots.get_mut(0)
                            {
                                for p in params.iter_mut() {
                                    p.1 = 0.0;
                                }
                            }
                            self.rack_set(t, slots, None);
                        }
                    }
                let mut e = self.engine.lock();
                e.render(800);
                if self.frame_count == 69 || self.frame_count == 109 {
                    eprintln!(
                        "frame {}: rack in {:?} out {:?}",
                        self.frame_count, e.rack_in_meter, e.rack_out_meter
                    );
                }
                if self.frame_count == 109 {
                    e.playing = false;
                }
            }
            if self.frame_count == 100 || self.frame_count == 106 {
                let r = self.plug_toggle_pop();
                let open = self
                    .plug_dock
                    .wins
                    .first()
                    .map(|w| (w.ed.is_open(), w.embed.is_some()));
                eprintln!(
                    "frame {}: pop/dock {:?} -> {} (open, docked) {:?}",
                    self.frame_count, r, self.status, open
                );
            }
            if self.frame_count == 118 {
                for w in &self.plug_dock.wins {
                    let d = w
                        .embed
                        .as_ref()
                        .map(|e| e.describe())
                        .unwrap_or_else(|| "floating".into());
                    eprintln!(
                        "plug-in {}: open {} live {} focus-in-plugin {} {d}",
                        w.name,
                        w.ed.is_open(),
                        w.ed.is_live(),
                        crate::plugdock::native::focus_in_plugin()
                    );
                    if let Some((cw, ch, px)) = w
                        .embed
                        .as_ref()
                        .and_then(|e| crate::plugdock::native::capture(e.window()))
                        && let Some(img) = image::RgbaImage::from_raw(cw, ch, px) {
                            let _ = img.save(path.with_file_name("plugin-editor.png"));
                        }
                }
                let np = path.with_file_name(format!(
                    "{}-native.png",
                    path.file_stem().and_then(|s| s.to_str()).unwrap_or("shot")
                ));
                match crate::plugdock::native::capture(self.plug_dock.main) {
                    Some((w, h, px)) => {
                        if let Some(img) = image::RgbaImage::from_raw(w, h, px) {
                            let _ = img.save(&np);
                        }
                    }
                    None => eprintln!("native capture unavailable"),
                }
            }
        }
        // AUDIOCRAFT_SHOT_FRAME picks the frame (default 120), to photograph a moment after the
        // scripted clicks (AUDIOCRAFT_SHOT_CLICKS)
        let shot_frame = std::env::var("AUDIOCRAFT_SHOT_FRAME").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(120);
        if self.frame_count >= shot_frame && !self.shot_requested {
            self.shot_requested = true;
            let done = self.shot_done.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size;
                let mut bytes = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    bytes.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
                }
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes)
                    && let Err(e) = buf.save(&path) {
                        eprintln!("screenshot save failed: {e}");
                    }
                done.store(true, Ordering::SeqCst);
            });
        }
        if self.shot_done.load(Ordering::SeqCst) || self.frame_count > 3000 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Screenshot diagnostic: put the first installed effect whose name contains `want` into
    /// the current file's rack (its editor opens in the Plug-ins panel, as a click would).
    fn shot_open_plugin(&mut self, want: &str) {
        let Some(id) = self.current else {
            eprintln!("no file for the plug-in shot (add --demo)");
            return;
        };
        let list = crate::plugins::scan_hosted(false);
        let want = want.to_lowercase();
        let Some(e) = list.iter().find(|e| e.name.to_lowercase().contains(&want)) else {
            eprintln!(
                "no installed effect matches '{want}': {:?}",
                list.iter().map(|e| &e.name).collect::<Vec<_>>()
            );
            return;
        };
        self.rack_insert(
            crate::rack::RackTarget::File(id),
            None,
            crate::plugins::effect_for(e),
        );
    }

    fn update_meter_hold(&mut self, t: f64) {
        let m = self.engine.lock().meter;
        for (c, &level) in m.iter().enumerate() {
            // Only a level above 0 dBFS lights the clip indicator: a file touching full scale
            // (e.g. a 16-bit -32768 sample) is not clipping, and a quiet file must never
            // inherit a red light from earlier playback.
            if crate::theme::is_over(level) {
                self.meter_clip[c] = true;
            }
            if level >= self.meter_hold[c] || t - self.meter_hold_time[c] > 1.5 {
                self.meter_hold[c] = level;
                self.meter_hold_time[c] = t;
            }
        }
    }

    // ------------------------------------------------------------ layout

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        use craft_theme::variant::Tone;
        // right-click picks what the status bar shows
        let bar = ui.interact(
            ui.max_rect(),
            ui.scope_id().with("status_menu"),
            egui::Sense::click(),
        );
        crate::cmenu::context(ui, "Status bar", &bar, |ui| {
            crate::cmenu::heading(ui, "Show in the status bar");
            for (i, n) in STATUS_ITEMS.iter().enumerate() {
                crate::cmenu::toggle(ui, &mut self.status_items[i], n);
            }
        });
        ui.horizontal_centered(|ui| {
            let (playing, rec) = {
                let s = self.engine.lock();
                (s.playing, s.recording)
            };
            let st = if rec { "Recording" } else if playing { "Playing" } else { "Stopped" };
            let tone = if rec { Some(Tone::Bad) } else if playing { Some(Tone::Good) } else { None };
            status_text(ui, st, tone, false).on_hover_text("Transport state");
            // how long the free memory lets the take go on (ISSUES #798)
            if let (true, Some(m)) = (rec, self.extra.rec_mem.minutes_left) {
                ui.add_space(8.0);
                let low = m < crate::app::REC_WARN_MINUTES;
                status_text(ui, &crate::app::recording_left_text(m), Some(if low { Tone::Bad } else { Tone::Info }), false).on_hover_text(
                    "How much longer this take can go on in the memory the computer has free. Recording stops by itself before it runs out, and what was recorded is kept.",
                );
            }
            // an AI assistant is working in the project beside the person (MCP)
            if self.assistant_active() {
                ui.add_space(12.0);
                status_text(ui, "AI working", Some(Tone::Info), false).on_hover_text(
                    "An AI assistant is working in this project with you (Preferences > Control Surface). Its changes show in History as \"Assistant: ...\"; Ctrl+Z takes them back.",
                );
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
            ui.add_space(12.0);
            status_text(ui, &self.status, None, true);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let info = match self.mode {
                    Mode::Waveform => self.cur().map(|f| {
                        let chs = match f.data.channels() {
                            1 => "Mono".to_string(),
                            2 => "Stereo".to_string(),
                            n => format!("{n} ch"),
                        };
                        let bits = if f.float { "32-bit (float)".to_string() } else { format!("{}-bit", f.bits) };
                        (format!("{} Hz \u{2022} {} \u{2022} {}", f.data.rate, bits, chs), f.size_bytes(), f.data.duration())
                    }),
                    Mode::Multitrack => self.session.as_ref().map(|s| {
                        // the audio the session uses, as it sits in memory
                        let used: std::collections::HashSet<u64> = crate::session::clip_file_ids(&s.tracks).collect();
                        let bytes: u64 = self.files.iter().filter(|f| used.contains(&f.id)).map(|f| f.size_bytes()).sum();
                        (format!("{} Hz \u{2022} {} \u{2022} 32-bit Mixing", s.rate, if s.bits == 32 { "32-bit (float)".to_string() } else { format!("{}-bit", s.bits) }), bytes, s.length())
                    }),
                };
                let path = match self.mode {
                    Mode::Waveform => self.cur().and_then(|f| f.path.clone()),
                    Mode::Multitrack => self.session.as_ref().and_then(|s| s.path.clone()),
                };
                let sys = self.sysmon.tick(path.as_deref());
                let on = self.status_items;
                let sep = |ui: &mut egui::Ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(9.0, 16.0), egui::Sense::hover());
                    ui.painter().line_segment([egui::pos2(r.center().x, r.top()), egui::pos2(r.center().x, r.bottom())], egui::Stroke::new(1.0, crate::theme::gray(55)));
                };
                let item = |ui: &mut egui::Ui, t: String| {
                    status_text(ui, &t, None, false);
                };
                let fmt_bytes = |b: u64| {
                    let gb = b as f64 / 1_073_741_824.0;
                    if gb >= 1.0 { format!("{gb:.2} GB") } else { format!("{:.2} MB", b as f64 / 1_048_576.0) }
                };
                // the MIDI lights, once a MIDI device is open (ISSUES.md #324)
                if self.extra.midi_in.is_some() || self.extra.midi_out.is_some() {
                    let (i, o) = crate::midi::lights();
                    let r = midi_lights(ui, self.extra.midi_in.is_some().then_some(i), self.extra.midi_out.is_some().then_some(o));
                    r.on_hover_text(self.midi_status());
                    if i || o {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(crate::midi::LIT_MS + 10));
                    }
                    sep(ui);
                }
                if on[6] {
                    status_text(ui, &format!("Output: {}", self.engine.out_device_name), None, true);
                    sep(ui);
                }
                if on[5] {
                    // the audio engine's load, like a DAW's CPU meter: how much of each audio
                    // buffer's time goes into working it out
                    let (load, late) = {
                        let s = self.engine.lock();
                        (s.dsp_load, s.late_blocks)
                    };
                    let tone = if load > 80.0 { Some(Tone::Bad) } else if load > 50.0 || late > 0 { Some(Tone::Warn) } else { None };
                    let r = status_text(ui, &format!("CPU {load:.0}%"), tone, false);
                    let whole = sys.cpu.map(|c| format!("{c:.1}%")).unwrap_or_else(|| "-".into());
                    // blocks the track workers made late (ISSUES #807)
                    let late = if late > 0 { format!("\nLate blocks (dropouts): {late}, the tracks' work took longer than the buffer") } else { String::new() };
                    r.on_hover_text(format!("Audio engine load: {load:.1}% of each buffer's time\nWhole program: {whole} of the processor{late}"));
                    sep(ui);
                    // keep the reading fresh while nothing else redraws
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(1000));
                }
                if on[4]
                    && let Some(m) = sys.mem {
                        item(ui, format!("RAM {}", fmt_bytes(m)));
                        sep(ui);
                    }
                if on[3]
                    && let Some(f) = sys.disk_free {
                        item(ui, format!("{} free", fmt_bytes(f)));
                        sep(ui);
                    }
                if let Some((fmt, size, dur)) = info {
                    if on[2] {
                        item(ui, audio::fmt_time(dur));
                        sep(ui);
                    }
                    if on[1] && size > 0 {
                        item(ui, fmt_bytes(size));
                        sep(ui);
                    }
                    if on[0] {
                        item(ui, fmt);
                    }
                }
            });
        });
    }

    fn center(&mut self, ui: &mut egui::Ui) {
        let title = match self.mode {
            Mode::Waveform => self
                .cur()
                .map(|f| format!("Editor: {}{}", f.name, if f.dirty() { " *" } else { "" }))
                .unwrap_or_else(|| "Editor".into()),
            Mode::Multitrack => {
                let s = self.session.as_ref();
                format!(
                    "Editor: {}{}",
                    s.map(|s| s.name.clone()).unwrap_or_default(),
                    if s.map(|s| s.dirty).unwrap_or(false) {
                        " *"
                    } else {
                        ""
                    }
                )
            }
        };
        let mut tab = self.center_tab;
        let tabs: Vec<(CenterTab, &str)> = vec![
            (CenterTab::Editor, title.as_str()),
            (CenterTab::Mixer, "Mixer"),
        ];
        theme::tab_header(ui, &tabs, &mut tab);
        if tab != self.center_tab {
            if tab == CenterTab::Mixer {
                // asks for a session first when there is none (the tab follows once it exists)
                self.open_mixer();
            } else {
                self.center_tab = tab;
            }
        }
        // a workspace with its own Transport panel (Classic) has no transport under the editor
        let transport_h = if self
            .ws
            .layout
            .contains(crate::workspace::PanelId::Transport)
        {
            0.0
        } else {
            46.0
        };
        let avail = ui.available_rect_before_wrap();
        let body = egui::Rect::from_min_max(
            avail.min,
            egui::pos2(avail.right(), avail.bottom() - transport_h),
        );
        let trans = egui::Rect::from_min_max(
            egui::pos2(avail.left(), avail.bottom() - transport_h),
            avail.max,
        );
        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body));
        body_ui.set_clip_rect(body);
        match (self.mode, self.center_tab) {
            (Mode::Multitrack, CenterTab::Mixer) => self.mixer_view(&mut body_ui),
            (Mode::Multitrack, _) => self.multitrack_view(&mut body_ui),
            (Mode::Waveform, _) => self.waveform_view(&mut body_ui),
        }
        if transport_h > 0.0 {
            let mut tui = ui.new_child(egui::UiBuilder::new().max_rect(trans));
            self.transport(&mut tui);
        }
        // a click in the editor makes the editor the "panel" the panel commands act on (Maximize
        // reaches it again; ISSUES #793)
        if ui.input(|i| i.pointer.any_pressed()) && ui.rect_contains_pointer(body) {
            self.extra.current_panel = None;
        }
        // the editor's edges take panel tabs dragged there as new columns or rows
        self.extra.editor_rect = body;
        let target = crate::dock::EditorTarget { body: body.shrink(2.0) };
        let zone = craft_ui::runtime::drag::DropZone::new(ui.layer_id(), body);
        if let Some((title, edge)) =
            craft_ui::runtime::drag::zone_target(ui, egui::Id::unique("ac_editor_drop"), zone, &target)
            && let Some(p) = crate::workspace::PanelId::from_title(&title) {
                self.extra.tab_drop = Some(crate::dock::TabDrop {
                    panel: p,
                    region: crate::dock::Region::Left,
                    gi: 0,
                    side: crate::dock::DropSide::Editor(edge),
                });
            }
        ui.allocate_rect(avail, egui::Sense::hover());
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        let r = ui.max_rect();
        ui.painter().rect_filled(
            r,
            0.0,
            theme::own_or(crate::theme::gray(31), theme::panel()),
        );
        ui.painter().line_segment(
            [r.left_top(), r.right_top()],
            egui::Stroke::new(1.0, crate::theme::gray(20)),
        );
        let (playing, rec, looping) = {
            let s = self.engine.lock();
            (s.playing, s.recording, s.looping)
        };
        ui.horizontal_centered(|ui| {
            ui.add_space(10.0);
            let t = self.cursor();
            let txt = self.fmt(t);
            // a box of steady width: the running time never pushes the transport buttons
            let font = egui::FontId::proportional(19.0);
            let key = egui::Id::unique(("ac_transport_time_w", std::mem::discriminant(&self.time_format)));
            let w = crate::cw::steady_width(ui, key, &txt, font.clone(), 2.0);
            let resp = ui
                .allocate_ui_with_layout(egui::vec2(w, 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(w);
                    ui.add(egui::Label::new(RichText::new(txt).font(font).color(theme::time_blue())).sense(egui::Sense::click()))
                })
                .inner;
            if resp
                .on_hover_text("Click to change the time format (View > Time Display)")
                .clicked()
            {
                let next = self.time_format.next();
                let i = TimeFormat::ALL
                    .iter()
                    .position(|f| f.0 == next)
                    .unwrap_or(0);
                self.set_time_format(i);
            }
            ui.add_space(24.0);
            let sz = egui::vec2(30.0, 28.0);
            if theme::icon_button_sized(ui, Icon::Stop, false, "Stop", sz).clicked() {
                self.stop();
            }
            if theme::icon_button_sized(ui, Icon::Play, playing, "Play (Space)", sz).clicked() {
                if playing { self.stop() } else { self.play() }
            }
            if theme::icon_button_sized(ui, Icon::Pause, false, "Pause", sz).clicked() {
                self.pause();
            }
            if theme::icon_button_sized(ui, Icon::ToStart, false, "Move Playhead to Previous", sz)
                .clicked()
            {
                let t = self.prev_point();
                self.set_cursor(t);
            }
            let rw = theme::icon_button_sized(ui, Icon::Rewind, false, "Rewind (hold)", sz);
            if rw.is_pointer_button_down_on() {
                let step = self.view_width() / 90.0;
                let t = (self.cursor() - step).max(0.0);
                self.set_cursor(t);
                ui.ctx().request_repaint();
            }
            let ff = theme::icon_button_sized(ui, Icon::Forward, false, "Fast Forward (hold)", sz);
            if ff.is_pointer_button_down_on() {
                let step = self.view_width() / 90.0;
                let t = self.cursor() + step;
                self.set_cursor(t);
                ui.ctx().request_repaint();
            }
            if theme::icon_button_sized(ui, Icon::ToEnd, false, "Move Playhead to Next", sz)
                .clicked()
            {
                let t = self.next_point();
                self.set_cursor(t);
            }
            // in Multitrack, recording needs a track armed (R); otherwise the button is greyed
            let can_rec = rec
                || self.mode == Mode::Waveform
                || self
                    .session
                    .as_ref()
                    .map(|s| s.tracks.iter().any(|t| t.arm && t.can_record()))
                    .unwrap_or(false);
            let tip = if self.extra.record_ready {
                "Record is ready: press Play to start (click to cancel)"
            } else if can_rec {
                "Record (Shift+Space): get ready, then Play starts recording"
            } else {
                "Record: choose a track input and arm the track (R) first"
            };
            let lit = rec || self.record_lit(ui.ctx());
            if ui
                .add_enabled_ui(can_rec, |ui| {
                    theme::icon_button_sized(ui, Icon::Record, lit, tip, sz)
                })
                .inner
                .clicked()
            {
                self.toggle_record();
            }
            if theme::icon_button_sized(ui, Icon::Loop, looping, "Loop Playback", sz).clicked() {
                let mut s = self.engine.lock();
                s.looping = !s.looping;
            }
            // the zoom buttons only where there is room for all six beside the transport
            if ui.available_width() < 6.0 * 30.0 + 12.0 {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                let sz = egui::vec2(26.0, 26.0);
                if theme::icon_button_sized(ui, Icon::ZoomSelIn, false, "Zoom to Selection", sz)
                    .clicked()
                {
                    self.zoom_selection();
                }
                if theme::icon_button_sized(ui, Icon::ZoomFull, false, "Zoom Out Full (\\)", sz)
                    .clicked()
                {
                    self.zoom_full();
                }
                if theme::icon_button_sized(ui, Icon::ZoomOut, false, "Zoom Out (Time) (-)", sz)
                    .clicked()
                {
                    self.zoom(2.0, None);
                }
                if theme::icon_button_sized(ui, Icon::ZoomIn, false, "Zoom In (Time) (=)", sz)
                    .clicked()
                {
                    self.zoom(0.5, None);
                }
                if theme::icon_button_sized(ui, Icon::ZoomOutAmp, false, "Zoom Out (Amplitude)", sz)
                    .clicked()
                {
                    // the same floor as the Zoom panel and View > Zoom Out (Amplitude) (ISSUES #457)
                    self.drag_state.amp_zoom = (self.drag_state.amp_zoom / 1.5).max(0.25);
                }
                if theme::icon_button_sized(ui, Icon::ZoomInAmp, false, "Zoom In (Amplitude)", sz)
                    .clicked()
                {
                    self.drag_state.amp_zoom = (self.drag_state.amp_zoom * 1.5).min(64.0);
                }
            });
        });
    }
}

/// A command's shortcut (as shown in menus) and its doc line.
fn cmd_shortcut_doc(id: &str) -> (String, &'static str) {
    (crate::shortcuts::for_command(id), crate::commands::find(id).map(|c| c.doc).unwrap_or(""))
}
