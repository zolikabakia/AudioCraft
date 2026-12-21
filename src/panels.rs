//! Side and bottom panels: Files, History, Media Browser, Effects Rack, Markers,
//! Properties, Essential Sound, Levels and Selection/View.

use crate::app::*;
use craft_ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use crate::audio;
use crate::dsp::{self, Effect, EffectSlot, FadeCurve, FilterKind};
use crate::theme::{self, Icon};
use egui::{Color32, FontId, Rect, Sense, pos2, vec2};
use std::path::PathBuf;

pub const FAVORITES: &[&str] = &[
    "Fade In",
    "Fade Out",
    "Normalize to -0.1 dB",
    "Normalize to -3 dB",
    "Remove DC Offset",
    "Reduce Rumble",
    "Telephone Voice",
    "Podcast Voice",
    "Light Reverb",
    "Invert",
    "Reverse",
    "Silence",
];

/// A command from the registry, drawn with the same plain menu item style as the menu bar.
/// The Files panel's right-click menu used to use a dialog button here, which looked foreign.
fn file_menu_cmd(ui: &mut egui::Ui, id: &str, label: &str) -> crate::cmenu::Row {
    let cmd = crate::commands::find(id);
    let shortcut = crate::shortcuts::for_command(id);
    let doc = cmd.map(|c| c.doc).unwrap_or("");
    crate::cmenu::item(ui, true, label, &shortcut, doc)
}

/// The Files panel's Auto-play icon: a play triangle with a mouse pointer at its corner, for
/// "picking a file plays it" (a generic sparkle read as an AI feature). Drawn as a craft glyph,
/// so the toggle button colours it like any icon: muted, hovered, on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, craft_ui::contract::MemoProps)]
pub struct AutoPlayGlyph;

pub static AUTO_PLAY_GLYPH: AutoPlayGlyph = AutoPlayGlyph;

impl craft_ui::primitives::Glyph for AutoPlayGlyph {
    fn paint(&self, painter: &egui::Painter, tokens: &craft_ui::style::UiTokens, rect: Rect, color: Color32, _: bool) {
        let side = rect.width().min(rect.height());
        let o = rect.center() - vec2(side, side) * 0.5;
        let at = |x: f32, y: f32| o + vec2(x * side, y * side);
        let stroke = egui::Stroke::new(tokens.stroke.medium.max(1.2), color);
        // the play triangle, up and to the left
        painter.add(egui::Shape::closed_line(vec![at(0.08, 0.06), at(0.54, 0.30), at(0.08, 0.54)], stroke));
        // the pointer that picks the file, at the lower right, clear of the triangle
        let cursor = vec![
            at(0.56, 0.48),
            at(0.56, 0.92),
            at(0.66, 0.82),
            at(0.74, 0.97),
            at(0.80, 0.94),
            at(0.72, 0.79),
            at(0.87, 0.79),
        ];
        painter.add(egui::Shape::closed_line(cursor, stroke));
    }
}

/// A table cell's text on one line: craft text wraps at the room it is given, and an egui grid
/// then narrows its column to the wrapped width; sampling its own text keeps the cell as wide as
/// the text.
pub fn cell_text(text: impl Into<String>) -> craft_ui::display::Text {
    let t: String = text.into();
    craft_ui::display::Text::new(t.clone()).sample(t)
}

/// A muted caption (column heads, counts, notes) in a panel.
fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    craft_ui::display::Text::new(text.into()).shade(craft_ui::display::Shade::Muted).show(ui);
}

/// A column head (Start, End, Duration): caption-sized and muted.
fn head(ui: &mut egui::Ui, text: &str) {
    craft_ui::display::Text::new(text.to_owned())
        .role(craft_ui::style::TypeRole::Caption)
        .shade(craft_ui::display::Shade::Muted)
        .show(ui);
}

/// A labelled slider with its number field on one row, over an f32 setting, greyed out when
/// `enabled` is false.
fn panel_slider(ui: &mut egui::Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f64>, unit: &str, enabled: bool) {
    // a drag holds whatever the setting makes of the value (see `cw::held`)
    let key = egui::Id::unique(("ac_panel_slider", label, ui.next_auto_id()));
    let (x, moved, ()) = crate::cw::held(ui, key, *v as f64, |ui, x| {
        craft_ui::form::Field::new(label.to_owned()).enabled(enabled).show(ui, |ui, _| {
            let mut s = craft_ui::form::SliderField::new(label.to_owned(), Bind::bound(&mut *x), range.clone())
                .layout(craft_ui::form::SliderFieldLayout::Inline)
                .enabled(enabled);
            if !unit.is_empty() {
                s = s.unit(unit.to_owned());
            }
            let done = s.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
        });
    });
    if moved {
        *v = x as f32;
    }
}

/// An inspector row of the Properties panel showing a value.
fn prop_text(ui: &mut egui::Ui, label: &str, value: impl Into<String>) {
    let v: String = value.into();
    craft_ui::form::Field::new(label.to_owned()).value(v.clone()).show(ui, |ui, _| {
        craft_ui::display::Text::new(v.clone()).show(ui);
    });
}

/// An inspector row with a number field (`unit` after it) over `v`; true when it changed.
fn prop_number(ui: &mut egui::Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, unit: &str) -> bool {
    let before = *v;
    // a scrub holds whatever the caller makes of the value (see `cw::held`)
    let key = egui::Id::unique(("ac_prop_number", label, ui.next_auto_id()));
    let (n, ()) = crate::cw::held_opt(ui, key, *v, |ui, n| {
        craft_ui::form::Field::new(label.to_owned()).show(ui, |ui, _| {
            let mut f = craft_ui::text::NumberField::new(label.to_owned(), Bind::bound(n)).range(range.clone());
            if !unit.is_empty() {
                f = f.unit(unit.to_owned());
            }
            let done = f.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
        });
    });
    // only what was typed is written back (and kept in range): showing a value outside the
    // field's range never changes it (REVIEW item 139)
    if let Some(x) = n {
        *v = x.max(*range.start()).min(*range.end());
    }
    *v != before
}

/// An inspector row holding AudioCraft's own time readout (drag or type, in the time format).
fn prop_time(ui: &mut egui::Ui, label: &str, v: &mut f64, fmt: TimeFormat, rate: u32) -> bool {
    let mut changed = false;
    craft_ui::form::Field::new(label.to_owned()).show(ui, |ui, _| {
        changed |= time_field(ui, label, v, fmt, rate, true);
    });
    changed
}

/// AudioCraft's time formats as a craft text-field codec: the field shows a time in the chosen
/// format (Decimal, Compact, Samples, Bars and Beats, timecode) and reads any time typed in it
/// (the format's own spelling, or plain seconds such as "1.5" or "0:01.5").
#[derive(Clone)]
pub struct TimeCodec {
    pub fmt: TimeFormat,
    pub rate: u32,
}

impl craft_behavior::Codec for TimeCodec {
    type Value = f64;

    fn format(&self, v: &f64) -> String {
        self.fmt.format(*v, self.rate)
    }

    fn parse(&self, text: &str, _start: &f64) -> Result<f64, craft_behavior::NotAValue> {
        let t = text.trim();
        self.fmt
            .parse(t, self.rate)
            .or_else(|| audio::parse_time(t))
            .filter(|v| v.is_finite())
            .map(|v| v.clamp(0.0, TIME_MAX))
            .ok_or(craft_behavior::NotAValue)
    }
}

/// The longest time a time field takes (about 115 days).
/// The largest time a time field takes, and an assistant too (REVIEW item 33).
pub(crate) const TIME_MAX: f64 = 1.0e7;

/// Seconds a time field moves per point of horizontal drag (a tenth with Shift).
const TIME_SCRUB: f64 = 0.01;

/// A time field: a craft text field showing `v` in AudioCraft's time format `fmt` (click to type
/// any time), which a horizontal drag scrubs while it is not being typed in, as the classic time
/// readouts did. The drag layer senses drags only, so a click still reaches the field and starts
/// typing. Returns whether the time changed.
pub fn time_field(ui: &mut egui::Ui, label: &str, v: &mut f64, fmt: TimeFormat, rate: u32, enabled: bool) -> bool {
    let before = *v;
    // a box of steady width: the field follows its text, and a time that changes as it plays
    // (0:01.111 to 0:04.888) would otherwise move the fields beside it
    let key = egui::Id::unique(("ac_time_field_w", label, std::mem::discriminant(&fmt)));
    let font = egui::TextStyle::Body.resolve(ui.style());
    let w = crate::cw::steady_width(ui, key, &fmt.format(*v, rate), font, 20.0);
    let h = ui.spacing().interact_size.y;
    let cell = ui.allocate_ui_with_layout(egui::vec2(w, h), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(w);
        craft_ui::text::TextField::with_codec(label.to_owned(), Bind::bound(&mut *v), TimeCodec { fmt, rate })
            .width_chars(8)
            .sizing(craft_ui::contract::Sizing::Content)
            .enabled(enabled)
            .show(ui)
    });
    crate::cw::keep_width(ui, key, cell.response.rect.width());
    let out = cell.inner;
    crate::cw::leave_on_enter(ui, &out.response);
    let field = out.response.clone();
    if enabled && !field.has_focus() && !ui.is_sizing_pass() && ui.is_visible() {
        let drag = ui.interact(field.rect, field.id.with("time_scrub"), Sense::drag());
        if drag.hovered() || drag.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if drag.dragged() {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            *v = (*v + drag.drag_delta().x as f64 * TIME_SCRUB * fine).clamp(0.0, TIME_MAX);
        }
    }
    *v != before
}

pub fn eq_preset(i: usize) -> Option<Vec<dsp::EqBand>> {
    use dsp::EqBand as B;
    let b = |kind, freq, gain_db, q| B {
        kind,
        freq,
        gain_db,
        q,
        on: true,
    };
    Some(match i {
        0 => vec![
            b(FilterKind::HighPass, 80.0, 0.0, 0.707),
            b(FilterKind::Peak, 250.0, -2.0, 1.0),
            b(FilterKind::Peak, 3500.0, 3.0, 0.9),
            b(FilterKind::HighShelf, 10000.0, 2.0, 0.707),
        ],
        1 => vec![
            b(FilterKind::LowShelf, 180.0, 3.0, 0.707),
            b(FilterKind::HighShelf, 7000.0, -2.5, 0.707),
        ],
        2 => vec![
            b(FilterKind::Peak, 300.0, -2.0, 1.0),
            b(FilterKind::HighShelf, 6000.0, 4.0, 0.707),
        ],
        3 => vec![
            b(FilterKind::HighPass, 400.0, 0.0, 0.9),
            b(FilterKind::LowPass, 3200.0, 0.0, 0.9),
            b(FilterKind::Peak, 1500.0, 4.0, 1.0),
        ],
        4 => vec![
            b(FilterKind::HighPass, 120.0, 0.0, 0.8),
            b(FilterKind::Peak, 2500.0, 5.0, 0.8),
            b(FilterKind::LowPass, 9000.0, 0.0, 0.7),
        ],
        _ => return None,
    })
}
pub const EQ_PRESETS: [&str; 5] = ["Podcast Voice", "Warm", "Bright", "Telephone", "Radio"];

impl App {
    // ------------------------------------------------------------ Files

    pub fn files_panel(&mut self, ui: &mut egui::Ui) {
        // the column header, the bottom button row and the gaps around it
        const FILES_BOTTOM_RESERVE: f32 = 56.0;
        const FILE_ROW_H: f32 = 17.0;
        let mut tab = self.files_tab;
        theme::tab_header(
            ui,
            &[
                (FilesTab::Files, "Files"),
                (FilesTab::Favorites, "Favorites"),
            ],
            &mut tab,
        );
        self.files_tab = tab;
        if self.files_tab == FilesTab::Favorites {
            egui::Frame::new().inner_margin(6).show(ui, |ui| {
                let wave = self.mode == Mode::Waveform && self.cur().is_some();
                if !wave {
                    muted(ui, "Open a file in the Waveform editor to apply favorites.");
                }
                let mut pick: Option<&str> = None;
                egui::ScrollArea::vertical()
                    .id_salt("favs")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for f in FAVORITES {
                            if craft_ui::buttons::Button::new(*f)
                                .sizing(craft_ui::contract::Sizing::FillWidth)
                                .align(craft_ui::primitives::HAlign::Start)
                                .enabled(wave)
                                .show(ui)
                                .clicked()
                                && wave
                            {
                                pick = Some(f);
                            }
                        }
                    });
                if let Some(f) = pick {
                    self.apply_favorite(f);
                }
            });
            return;
        }
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.spacing_mut().item_spacing.x = 1.0;
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("folder_open")).label("Open File (Ctrl+O)").tooltip("Open File (Ctrl+O)").show(ui).clicked() {
                self.open_dialog();
            }
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("file")).label("New Audio File (Ctrl+N)").tooltip("New Audio File (Ctrl+N)").show(ui).clicked() {
                self.pending_cmd = Some("new");
            }
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("insert_clip")).label("Insert into Multitrack").tooltip("Insert into Multitrack").show(ui).clicked()
                && let Some(id) = self.selected_file {
                    self.insert_into_multitrack(id);
                }
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("trash")).label("Close Selected File").tooltip("Close Selected File").show(ui).clicked()
                && let Some(id) = self.selected_file {
                    self.request_close_file(id);
                }
            // a closed file is no longer offline media
            if !self.offline.is_empty() {
                let open: std::collections::HashSet<u64> = self.files.iter().map(|f| f.id).collect();
                self.offline.retain(|id, _| open.contains(id));
            }
            let tip = if self.offline.is_empty() {
                "Relink Media...".to_string()
            } else {
                format!("Relink Media... ({} offline)", self.offline.len())
            };
            // with offline media the relink button turns into a warning, so it is noticed
            let icon = if self.offline.is_empty() { "link" } else { "warning" };
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new(icon))
                .label("Relink Media")
                .tooltip(tip.clone())
                .show(ui)
                .clicked()
            {
                self.pending_cmd = Some("cmd:file.relink");
            }
        });
        // columns: drag a divider in the header to resize, double-click it to fit the names;
        // wider than the panel, the list scrolls sideways
        const NAMES: [&str; 6] = ["Name", "Status", "Duration", "Sample Rate", "Ch", "Bits"];
        let widths = self.extra.files_cols;
        let total: f32 = widths.iter().sum::<f32>() + 8.0;
        let col_x = |i: usize| -> f32 { 6.0 + widths[..i].iter().sum::<f32>() };
        let mut open_id = None;
        let mut select_id = None;
        let mut select_mods: Option<(u64, bool, bool)> = None;
        let mut insert_id = None;
        let mut close_id = None;
        let mut new_widths = widths;
        let mut fit_name = false;
        // The list shares this panel with the column header (18px) and the Play/Loop/AutoPlay
        // row: craft's icon buttons (about 28px at compact density) with a gap above and below.
        // Reserving less pushes that bottom row past the panel's clip rect, under the panel below.
        let list_h = (ui.available_height() - FILES_BOTTOM_RESERVE).max(20.0);
        egui::ScrollArea::horizontal().id_salt("files_h").max_height(list_h + 18.0).auto_shrink([false, true]).show(ui, |ui| {
        let row_w = ui.available_width().max(total);
        let (hr, _) = ui.allocate_exact_size(vec2(row_w, 18.0), Sense::hover());
        ui.painter().rect_filled(hr, 0.0, theme::own_or(crate::theme::gray(30), theme::panel_header()));
        for (i, n) in NAMES.iter().enumerate() {
            let x = hr.left() + col_x(i);
            let w = widths[i];
            ui.painter().with_clip_rect(Rect::from_min_max(pos2(x, hr.top()), pos2(x + w - 4.0, hr.bottom()))).text(pos2(x, hr.center().y), egui::Align2::LEFT_CENTER, *n, FontId::proportional(10.5), theme::text_dim());
            // the divider after this column
            let dx = x + w - 3.0;
            let dr = Rect::from_min_max(pos2(dx - 3.0, hr.top()), pos2(dx + 3.0, hr.bottom()));
            let d = ui.interact(dr, ui.scope_id().with(("files_col", i)), Sense::click_and_drag());
            let hot = d.hovered() || d.dragged();
            ui.painter().line_segment([pos2(dx, hr.top() + 3.0), pos2(dx, hr.bottom() - 3.0)], egui::Stroke::new(1.0, if hot { theme::accent() } else { crate::theme::gray(58) }));
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
            }
            if d.dragged() {
                new_widths[i] = (new_widths[i] + d.drag_delta().x).clamp(24.0, 1200.0);
            }
            if d.double_clicked() && i == 0 {
                fit_name = true;
            }
            let _ = d.on_hover_text("Drag to resize the column; double-click the Name divider to fit the names");
        }
        egui::ScrollArea::vertical().id_salt("files_list").auto_shrink([false, false]).max_height(list_h).show(ui, |ui| {
            ui.set_min_width(row_w);
            // every open session, in the order they were opened: the one being edited in blue
            // (a click shows it), the others waiting (a double-click makes one the session edited)
            self.keep_session_order();
            let mut switch_to: Option<u64> = None;
            for s in self.session_rows() {
                let (r, resp) = ui.allocate_exact_size(vec2(row_w, FILE_ROW_H), Sense::click());
                let on = s.current && self.mode == Mode::Multitrack;
                if on {
                    ui.painter().rect_filled(r, 0.0, theme::own_or(crate::theme::gray(44), theme::hover()));
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, 0.0, theme::own_or(crate::theme::gray(45), theme::hover()));
                }
                let name_col = if on { theme::time_blue() } else if s.current { theme::text() } else { theme::text_dim() };
                theme::paint_icon(ui.painter(), Rect::from_min_size(r.min + vec2(4.0, (FILE_ROW_H - 12.0) / 2.0), vec2(12.0, 12.0)), Icon::Multitrack, if s.current { theme::text() } else { theme::text_dim() });
                let name = format!("{}{}", s.name, if s.dirty { " *" } else { "" });
                let name_w = (widths[0] - 20.0).max(10.0);
                let shown = middle_ellipsis(ui.painter(), &name, FontId::proportional(12.0), name_w);
                ui.painter().with_clip_rect(Rect::from_min_max(pos2(r.left() + 22.0, r.top()), pos2(r.left() + 22.0 + name_w, r.bottom()))).text(pos2(r.left() + 22.0, r.center().y), egui::Align2::LEFT_CENTER, shown, FontId::proportional(12.0), name_col);
                ui.painter().text(pos2(r.left() + col_x(3), r.center().y), egui::Align2::LEFT_CENTER, format!("{} Hz", s.rate), FontId::proportional(11.0), theme::text_dim());
                let bits = if s.bits == 32 { "32f".to_string() } else { format!("{}", s.bits) };
                ui.painter().text(pos2(r.left() + col_x(5), r.center().y), egui::Align2::LEFT_CENTER, bits, FontId::proportional(11.0), theme::text_dim());
                let place = s.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "Not saved yet".into());
                let tip = if s.current { place } else { format!("{place}\nDouble-click to edit this session") };
                let resp = resp.on_hover_text(tip);
                if s.current {
                    if resp.clicked() {
                        self.pending_cmd = Some("multi");
                    }
                } else if resp.double_clicked() {
                    switch_to = Some(s.uid);
                }
            }
            if let Some(uid) = switch_to {
                self.switch_session(uid);
            }
            for f in &self.files {
                let (r, resp) = ui.allocate_exact_size(vec2(row_w, FILE_ROW_H), Sense::click_and_drag());
                let is_cur = self.current == Some(f.id) && self.mode == Mode::Waveform;
                let is_sel = self.files_sel.contains(&f.id);
                if is_cur {
                    // the open file: blue name on a quiet row, as in the original's Files panel
                    ui.painter().rect_filled(r, 0.0, theme::own_or(crate::theme::gray(44), theme::hover()));
                } else if is_sel {
                    ui.painter().rect_filled(r, 0.0, theme::own_or(crate::theme::gray(52), theme::pressed()));
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, 0.0, theme::own_or(crate::theme::gray(42), theme::hover()));
                }
                theme::paint_icon(ui.painter(), Rect::from_min_size(r.min + vec2(4.0, (FILE_ROW_H - 12.0) / 2.0), vec2(12.0, 12.0)), Icon::Waveform, theme::wave());
                let vals = [
                    // unsaved changes show as " *" after the name; Status is for file states
                    if f.dirty() { format!("{} *", f.name) } else { f.name.clone() },
                    if self.offline.contains_key(&f.id) { "Offline".into() } else { String::new() },
                    audio::fmt_time(f.data.duration()),
                    format!("{} Hz", f.data.rate),
                    format!("{}", f.data.channels()),
                    if f.float { "32f".into() } else { format!("{}", f.bits) },
                ];
                for (i, v) in vals.iter().enumerate() {
                    let x = r.left() + col_x(i);
                    let tx = if i == 0 { x + 16.0 } else { x };
                    let maxw = widths[i] - if i == 0 { 20.0 } else { 4.0 };
                    let clip = Rect::from_min_max(pos2(tx, r.top()), pos2(tx + maxw, r.bottom()));
                    let shown = if i == 0 { middle_ellipsis(ui.painter(), v, FontId::proportional(12.0), maxw) } else { v.clone() };
                    ui.painter().with_clip_rect(clip).text(
                        pos2(tx, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        shown,
                        FontId::proportional(if i == 0 { 12.0 } else { 11.0 }),
                        if is_cur { theme::time_blue() } else if i == 0 { theme::text() } else { theme::text_dim() },
                    );
                }
                let resp = resp.on_hover_text(f.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| f.name.clone()));
                if resp.clicked() {
                    let mods = ui.input(|i| (i.modifiers.shift, i.modifiers.ctrl || i.modifiers.command));
                    select_mods = Some((f.id, mods.0, mods.1));
                    select_id = Some(f.id);
                }
                if resp.double_clicked() {
                    open_id = Some(f.id);
                }
                if resp.drag_started() {
                    egui::DragAndDrop::set_payload(ui.ctx(), f.id);
                }
                if resp.dragged()
                    && let Some(pp) = ui.ctx().pointer_hover_pos() {
                        let lp = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("dragfile")));
                        let tr = Rect::from_min_size(pp + vec2(12.0, 4.0), vec2(190.0, 20.0));
                        lp.rect_filled(tr, 0.0, Color32::from_rgba_unmultiplied(40, 110, 190, 220));
                        lp.text(tr.left_center() + vec2(6.0, 0.0), egui::Align2::LEFT_CENTER, &f.name, FontId::proportional(11.5), theme::strong());
                    }
                crate::cmenu::context(ui, "File", &resp, |ui| {
                    if file_menu_cmd(ui, "file.open_selected", "Open in Waveform Editor").clicked() {
                        open_id = Some(f.id);
                        ui.close();
                    }
                    if file_menu_cmd(ui, "file.insert_selected", "Insert into Multitrack").clicked() {
                        insert_id = Some(f.id);
                        ui.close();
                    }
                    crate::cmenu::sep(ui);
                    if file_menu_cmd(ui, "file.close_selected", "Close Selected File").clicked() {
                        close_id = Some(f.id);
                        ui.close();
                    }
                });
            }
            if self.files.is_empty() && self.session.is_none() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    muted(ui, "No files open. Drop audio files onto the window,\nor use File \u{203a} Open.");
                });
            }
        });
        });
        if fit_name {
            let font = FontId::proportional(12.0);
            let widest = self
                .files
                .iter()
                .map(|f| {
                    ui.painter()
                        .layout_no_wrap(format!("{} *", f.name), font.clone(), Color32::WHITE)
                        .size()
                        .x
                })
                .fold(60.0f32, f32::max);
            new_widths[0] = (widest + 28.0).min(1200.0);
        }
        self.extra.files_cols = new_widths;

        // under the list: play the selected file, loop it, and auto-play files as they are picked
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_space(((ui.available_width() - 3.0 * 30.0) / 2.0).max(0.0));
            let playing = self.files_preview.is_some();
            let sel = self.selected_file.or(self.current);
            let can = sel.is_some() || playing;
            let (icon, tip) = if playing { ("square", "Stop") } else { ("play", "Play the selected file") };
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new(icon))
                .label(tip)
                .tooltip(tip)
                .enabled(can)
                .show(ui)
                .clicked()
                && can
            {
                if playing {
                    self.stop_file_preview();
                } else if let Some(id) = sel {
                    self.start_file_preview(id);
                }
            }
            let before = self.files_loop;
            craft_ui::buttons::ToggleButton::new("Loop playback", Bind::bound(&mut self.files_loop))
                .icon(craft_behavior::IconId::new("rotate_cw"))
                .icon_only()
                .tooltip("Loop playback")
                .show(ui);
            if before != self.files_loop
                && let Some(p) = self.engine.lock().files_preview.as_mut() {
                    p.looping = self.files_loop;
                }
            craft_ui::buttons::ToggleButton::new("Auto-play", Bind::bound(&mut self.files_autoplay))
                .icon(craft_ui::primitives::IconSpec::glyph(&AUTO_PLAY_GLYPH))
                .icon_only()
                .tooltip("Auto-play: a file plays when you select it")
                .show(ui);
        });
        if let Some((id, s, c)) = select_mods {
            self.files_select(id, s, c);
        }
        if let Some(id) = select_id
            && self.files_autoplay {
                self.start_file_preview(id);
            }
        if let Some(id) = open_id {
            self.switch_mode(Mode::Waveform);
            self.current = Some(id);
            self.selected_file = Some(id);
        }
        if let Some(id) = insert_id {
            self.insert_into_multitrack(id);
        }
        if let Some(id) = close_id {
            self.request_close_file(id);
        }
        if let Some(c) = self.pending_cmd.take() {
            let ctx = ui.ctx().clone();
            self.run(c, &ctx);
        }
    }

    // ------------------------------------------------------------ History

    pub fn history_panel(&mut self, ui: &mut egui::Ui) {
        theme::title_header(ui, "History");
        egui::Frame::new().inner_margin(4).show(ui, |ui| {
            let mut goto: Option<usize> = None;
            let multi = self.mode == Mode::Multitrack && self.session.is_some();
            let (entries, pos): (Vec<String>, usize) = if multi {
                (
                    self.session_hist.iter().map(|h| h.0.clone()).collect(),
                    self.session_hist_pos,
                )
            } else {
                match self.cur() {
                    Some(f) => (f.history.iter().map(|h| h.0.clone()).collect(), f.hist_pos),
                    None => (vec![], 0),
                }
            };
            ui.horizontal(|ui| {
                let can_undo = pos > 0;
                if craft_ui::buttons::Button::new("Undo").enabled(can_undo).show(ui).clicked() && can_undo {
                    self.undo();
                }
                let can_redo = pos + 1 < entries.len();
                if craft_ui::buttons::Button::new("Redo").enabled(can_redo).show(ui).clicked() && can_redo {
                    self.redo();
                }
                muted(ui, format!("{} states", entries.len()));
            });
            // The reference workspace keeps a New Session button under Undo/Redo.
            if craft_ui::buttons::Button::new("New Session").show(ui).clicked() {
                let _ = self.exec("file.new_session", ui.ctx());
            }
            egui::ScrollArea::vertical()
                .id_salt("hist")
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, e) in entries.iter().enumerate() {
                        let col = if i > pos {
                            theme::text_dim().gamma_multiply(0.7)
                        } else {
                            theme::text()
                        };
                        let (r, resp) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 17.0), Sense::click());
                        if i == pos {
                            ui.painter().rect_filled(
                                r,
                                0.0,
                                theme::own_or(crate::theme::gray(58), theme::pressed()),
                            );
                        } else if resp.hovered() {
                            ui.painter().rect_filled(
                                r,
                                0.0,
                                theme::own_or(crate::theme::gray(44), theme::hover()),
                            );
                        }
                        ui.painter().with_clip_rect(r).text(
                            pos2(r.left() + 8.0, r.center().y),
                            egui::Align2::LEFT_CENTER,
                            e,
                            FontId::proportional(12.0),
                            col,
                        );
                        if resp.clicked() {
                            goto = Some(i);
                        }
                    }
                });
            if let Some(i) = goto {
                if multi {
                    self.session_hist_pos = i;
                    self.restore_session_hist();
                } else if let Some(f) = self.cur_mut() {
                    f.goto_history(i);
                }
            }
        });
    }

    // ------------------------------------------------------------ Media Browser

    pub fn media_browser(&mut self, ui: &mut egui::Ui) {
        if self.media_dir.is_none() {
            self.media_dir = std::env::var_os("USERPROFILE")
                .or(std::env::var_os("HOME"))
                .map(PathBuf::from)
                .or_else(|| std::env::current_dir().ok());
        }
        let dir = self.media_dir.clone().unwrap_or_default();
        // listed on a worker, the answer taken when it comes: an offline share never freezes the
        // window, and a folder that can't be read says so with Retry instead of being kept as an
        // empty folder (ISSUES #431)
        if let Some((d, rx)) = &self.extra.media_listing {
            match rx.try_recv() {
                Ok(answer) => {
                    let d = d.clone();
                    self.extra.media_listing = None;
                    if d == dir {
                        match answer {
                            Ok(v) => {
                                self.media_entries = v;
                                self.media_loaded = Some(d);
                                self.extra.media_error = None;
                            }
                            Err(e) => {
                                self.media_entries.clear();
                                // the list no longer holds the folder listed before (ISSUES #774)
                                self.media_loaded = None;
                                self.extra.media_error = Some((d, e));
                            }
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.extra.media_listing = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(50)),
            }
        }
        let failed_here = self.extra.media_error.as_ref().is_some_and(|(d, _)| *d == dir);
        let listing_here = self.extra.media_listing.as_ref().is_some_and(|(d, _)| *d == dir);
        if self.media_loaded.as_ref() != Some(&dir) && !failed_here && !listing_here {
            self.media_entries.clear();
            // emptied: the folder listed before is listed again when it is opened again (it
            // showed as empty; ISSUES #774)
            self.media_loaded = None;
            let (tx, rx) = std::sync::mpsc::channel();
            let d = dir.clone();
            let started = std::thread::Builder::new().name("media-browser".into()).spawn(move || {
                let _ = tx.send(list_media_folder(&d));
            });
            if started.is_ok() {
                self.extra.media_listing = Some((dir.clone(), rx));
            } else {
                self.extra.media_error = Some((dir.clone(), "no thread to read the folder".into()));
            }
        }
        let mut go: Option<PathBuf> = None;
        let mut open: Option<PathBuf> = None;
        let mut retry = false;
        ui.horizontal(|ui| {
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("arrow_up"))
                .label("Up one folder")
                .tooltip("Up one folder")
                .show(ui)
                .clicked()
                && let Some(p) = dir.parent() {
                    go = Some(p.to_path_buf());
                }
            #[cfg(windows)]
            {
                // the drives that exist, looked up once (a missing floppy drive answers slowly)
                static DRIVES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
                let drives = DRIVES.get_or_init(|| {
                    (b'A'..=b'Z')
                        .map(|l| format!("{}:\\", l as char))
                        .filter(|d| std::path::Path::new(d).exists())
                        .collect()
                });
                // one entry per drive, the current one too (REVIEW item 155)
                let (values, drive) = drive_values(drives, &dir);
                let entries: Vec<Entry<String>> =
                    values.iter().map(|d| Entry::new(d.trim_end_matches('\\').to_string(), d.clone())).collect();
                let mut chosen = drive.clone();
                craft_ui::pickers::Select::new("Drive", Bind::bound(&mut chosen), &entries)
                    .sizing(craft_ui::contract::Sizing::Content)
                    .show(ui);
                if chosen != drive {
                    go = Some(PathBuf::from(&chosen));
                }
            }
            craft_ui::text::TextField::search("Filter", Bind::bound(&mut self.media_filter)).show(ui);
        });
        craft_ui::display::Text::new(dir.display().to_string())
            .role(craft_ui::style::TypeRole::Caption)
            .shade(craft_ui::display::Shade::Muted)
            .show(ui);
        let filter = self.media_filter.to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt("media")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (p, is_dir) in &self.media_entries {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if !filter.is_empty() && !name.to_lowercase().contains(&filter) {
                        continue;
                    }
                    let (r, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 19.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 0.0, crate::theme::gray(45));
                    }
                    let (ic, col) = if *is_dir {
                        (Icon::Folder, Color32::from_rgb(200, 170, 90))
                    } else {
                        (Icon::Waveform, theme::wave())
                    };
                    theme::paint_icon(
                        ui.painter(),
                        Rect::from_min_size(r.min + vec2(2.0, 3.0), vec2(13.0, 13.0)),
                        ic,
                        col,
                    );
                    ui.painter().text(
                        pos2(r.left() + 20.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        &name,
                        FontId::proportional(12.0),
                        theme::text(),
                    );
                    if resp.double_clicked() {
                        if *is_dir {
                            go = Some(p.clone());
                        } else {
                            open = Some(p.clone());
                        }
                    }
                }
                if let Some((_, e)) = self.extra.media_error.as_ref().filter(|(d, _)| *d == dir) {
                    muted(ui, format!("This folder could not be read: {e}"));
                    if craft_ui::buttons::Button::new("Retry").show(ui).clicked() {
                        retry = true;
                    }
                } else if self.extra.media_listing.is_some() {
                    muted(ui, "Loading...");
                } else if self.media_entries.is_empty() {
                    muted(ui, "No folders or audio files here.");
                }
            });
        if retry {
            self.extra.media_error = None;
        }
        if let Some(g) = go {
            self.media_dir = Some(g);
        }
        if let Some(o) = open {
            // a session opens in the Multitrack editor (open_path switches to it); only audio
            // goes to the Waveform editor first
            if !crate::library::is_session_file(&o) {
                self.switch_mode(Mode::Waveform);
            }
            self.open_path(&o);
        }
    }

    // ------------------------------------------------------------ Markers

    pub fn markers_panel(&mut self, ui: &mut egui::Ui) {
        let multi = self.mode == Mode::Multitrack;
        let fmt = self.time_format;
        let rate = self.rate();
        let mut goto: Option<(f64, f64)> = None;
        let mut remove: Option<usize> = None;
        let mut add = false;
        let cur = self.current;
        let markers: Option<&mut Vec<crate::session::Marker>> = if multi {
            self.session.as_mut().map(|s| &mut s.markers)
        } else {
            cur.and_then(|id| self.files.iter_mut().find(|f| f.id == id))
                .map(|f| &mut f.markers)
        };
        let Some(markers) = markers else {
            muted(ui, "Nothing open.");
            return;
        };
        let before = markers.clone();
        ui.horizontal(|ui| {
            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("flag"))
                .label("Add Marker")
                .tooltip("Add Marker (M)")
                .show(ui)
                .clicked()
            {
                add = true;
            }
            muted(ui, format!("{} markers", markers.len()));
        });
        egui::ScrollArea::vertical()
            .id_salt("markers")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("markers_grid")
                    .striped(true)
                    .num_columns(4)
                    .spacing([6.0, 3.0])
                    .show(ui, |ui| {
                        head(ui, "Name");
                        head(ui, "Start");
                        head(ui, "Duration");
                        crate::cw::label(ui, "");
                        ui.end_row();
                        for (i, m) in markers.iter_mut().enumerate() {
                            craft_ui::text::TextField::new(format!("Marker {} name", i + 1), Bind::bound(&mut m.name))
                                .width_chars(9)
                                .show(ui);
                            time_field(ui, &format!("Marker {} start", i + 1), &mut m.time, fmt, rate, true);
                            time_field(ui, &format!("Marker {} duration", i + 1), &mut m.duration, fmt, rate, true);
                            ui.horizontal(|ui| {
                                if craft_ui::buttons::Button::new("Go").tooltip("Move the playhead to the marker").show(ui).clicked() {
                                    goto = Some((m.time, m.duration));
                                }
                                if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("close"))
                                    .label("Remove marker")
                                    .tooltip("Remove the marker")
                                    .show(ui)
                                    .clicked()
                                {
                                    remove = Some(i);
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
        if let Some(i) = remove {
            markers.remove(i);
        }
        // a marker renamed, moved or removed here changes the session: it is marked changed
        // (Save Changes asks) and the undo safety net records the step (REVIEW items 137, 138)
        let changed = *markers != before;
        if changed && multi
            && let Some(s) = &mut self.session
        {
            s.touch();
        }
        if add {
            self.add_marker();
        }
        if let Some((t, d)) = goto {
            self.set_cursor(t);
            if d > 0.0 {
                if multi {
                    if let Some(s) = &mut self.session {
                        s.selection = Some((t, t + d));
                    }
                } else if let Some(f) = self.cur_mut() {
                    f.selection = Some((t, t + d));
                }
            }
        }
    }

    // ------------------------------------------------------------ Properties

    pub fn properties_panel(&mut self, ui: &mut egui::Ui) {
        let fmt = self.time_format;
        let rate = self.rate();
        let multi = self.mode == Mode::Multitrack;
        // craft sections of inspector rows (labels at the row's start, the value filling the rest)
        let rows = |ui: &mut egui::Ui, name: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
            craft_ui::form::FieldGroup::new(name.to_owned())
                .labels(craft_ui::contract::LabelScheme::Inspector)
                .show(ui, |ui, _| body(ui));
        };
        // each file's length, for the clip fields' limits (read beside the session's borrow)
        // (only files whose audio is there: a session's media still importing, or offline, is a
        // placeholder with no frames, which cut a typed Duration to 10 ms; ISSUES #758)
        let lens: Vec<(u64, f64)> = self
            .files
            .iter()
            .filter(|f| f.data.frames() > 0 && !self.offline.contains_key(&f.id))
            .map(|f| (f.id, f.data.duration()))
            .collect();
        let file_len = |id: u64| lens.iter().find(|f| f.0 == id).map(|f| f.1);
        egui::ScrollArea::vertical()
            .id_salt("props")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if multi {
                    let Some(s) = &mut self.session else { return };
                    let mut changed = false;
                    craft_ui::sections::Section::new("Session").show(ui, |ui, _| {
                        rows(ui, "Session", &mut |ui| {
                            craft_ui::form::Field::new("Name").show(ui, |ui, _| {
                                let before = s.name.clone(); craft_ui::text::TextField::new("Name", Bind::bound(&mut s.name)).show(ui); changed |= before != s.name;
                            });
                            prop_text(ui, "Sample Rate", format!("{} Hz", s.rate));
                            prop_text(ui, "Bit Depth", if s.bits == 32 { "32 (float)".to_string() } else { format!("{}-bit", s.bits) });
                            prop_text(ui, "Mix", ["Mono", "Stereo", "5.1"][(s.mix as usize).min(2)]);
                            prop_text(ui, "Tracks", format!("{}", s.tracks.len()));
                            prop_text(ui, "Duration", audio::fmt_time(s.length()));
                        });
                    });
                    if let Some(id) = s.selected_clip
                        && let Some(c) = s.clip_mut(id) {
                            let (start0, off0, len0) = (c.start, c.offset, c.len);
                            craft_ui::sections::Section::new("Clip").show(ui, |ui, _| {
                                rows(ui, "Clip", &mut |ui| {
                                    craft_ui::form::Field::new("Name").show(ui, |ui, _| {
                                        let before = c.name.clone(); craft_ui::text::TextField::new("Name", Bind::bound(&mut c.name)).show(ui); changed |= before != c.name;
                                    });
                                    changed |= prop_time(ui, "Start", &mut c.start, fmt, rate);
                                    changed |= prop_time(ui, "Source Offset", &mut c.offset, fmt, rate);
                                    changed |= prop_time(ui, "Duration", &mut c.len, fmt, rate);
                                    let mut g = c.gain_db as f64;
                                    // the range the gain drag and Clip Gain Up allow
                                    if prop_number(ui, "Clip Gain", &mut g, -96.0..=48.0, "dB") {
                                        c.gain_db = g as f32;
                                        changed = true;
                                    }
                                    let l = c.len.max(0.0);
                                    changed |= prop_number(ui, "Fade In", &mut c.fade_in, 0.0..=l, "s");
                                    changed |= prop_number(ui, "Fade Out", &mut c.fade_out, 0.0..=l, "s");
                                    let before = c.muted;
                                    craft_ui::form::Field::new("Mute").show(ui, |ui, _| {
                                        let _ = craft_ui::choice::Checkbox::new(Bind::bound(&mut c.muted)).label("Mute").show(ui);
                                    });
                                    changed |= before != c.muted;
                                });
                            });
                            // Offset and Duration within what the source holds at the clip's
                            // speed (a 600 s clip of a 5 s file was silent after 5 s; ISSUES #635)
                            if (c.offset != off0 || c.len != len0)
                                && let Some(total) = file_len(c.file_id)
                            {
                                let speed = c.speed.max(1e-6);
                                c.offset = audio::fit(c.offset, 0.0, (total - 0.01 * speed).max(0.0));
                                c.len = audio::fit(c.len, 0.01, ((total - c.offset) / speed).max(0.01));
                                c.keep_fades_apart();
                            }
                            // a typed Start moves the clip's whole group, as a drag does, never
                            // past the session's start (it moved the clip alone; ISSUES #635)
                            let mut d = c.start - start0;
                            if d != 0.0 {
                                c.start = start0;
                                let peers = s.group_peers(id);
                                let lowest = peers
                                    .iter()
                                    .filter_map(|p| s.find_clip(*p).map(|(a, b)| s.tracks[a].clips[b].start))
                                    .fold(start0, f64::min);
                                d = d.max(-lowest);
                                for p in std::iter::once(id).chain(peers) {
                                    if let Some(pc) = s.clip_mut(p) {
                                        pc.start += d;
                                    }
                                }
                            }
                        }
                    if !s.tracks.is_empty() {
                        let i = s.selected_track.min(s.tracks.len() - 1);
                        let t = &mut s.tracks[i];
                        craft_ui::sections::Section::new("Track").show(ui, |ui, _| {
                            rows(ui, "Track", &mut |ui| {
                                craft_ui::form::Field::new("Name").show(ui, |ui, _| {
                                    let before = t.name.clone(); craft_ui::text::TextField::new("Name", Bind::bound(&mut t.name)).show(ui); changed |= before != t.name;
                                });
                                // the one track volume range: showing a louder track never turns it down
                                let mut v = t.volume_db as f64;
                                if prop_number(ui, "Volume", &mut v, crate::session::TRACK_DB_MIN as f64..=crate::session::TRACK_DB_MAX as f64, "dB") {
                                    t.volume_db = v as f32;
                                    changed = true;
                                }
                                // a drag holds though the pan is kept as f32 (see `cw::held`)
                                let key = egui::Id::unique(("ac_prop_pan", t.id));
                                let (pan, moved, ()) = crate::cw::held(ui, key, t.pan as f64, |ui, pan| {
                                    craft_ui::form::Field::new("Pan").show(ui, |ui, _| {
                                        craft_ui::value_drag::Slider::new(Bind::bound(pan), -1.0..=1.0).label("Pan").show(ui);
                                    });
                                });
                                if moved {
                                    t.pan = crate::audio::fit(pan, -1.0, 1.0) as f32;
                                    changed = true;
                                }
                                let before = t.stereo;
                                let chans = [Entry::new(false, "Mono"), Entry::new(true, "Stereo")];
                                craft_ui::form::Field::new("Channels").show(ui, |ui, _| {
                                    craft_ui::choice::Segmented::new("Channels", Bind::bound(&mut t.stereo), &chans).show(ui);
                                });
                                changed |= before != t.stereo;
                                craft_ui::form::Field::new("Color").show(ui, |ui, _| {
                                    let before = t.color;
                                    crate::theme::colour_button(ui, "track_prop_color", &mut t.color);
                                    changed |= before != t.color;
                                });
                                // the heights resizing a track allows; written back only when moved
                                // (a 400 px track snapped to 220 px on showing; REVIEW item 139)
                                let lo = crate::session::MIN_TRACK_H as f64;
                                let key = egui::Id::unique(("ac_prop_height", t.id));
                                let (h, moved, ()) = crate::cw::held(ui, key, t.height as f64, |ui, h| {
                                    craft_ui::form::Field::new("Height").show(ui, |ui, _| {
                                        craft_ui::value_drag::Slider::new(Bind::bound(h), lo..=600.0).label("Height").show(ui);
                                    });
                                });
                                if moved {
                                    t.height = h.max(lo).min(600.0) as f32;
                                }
                            });
                        });
                    }
                    if changed {
                        s.touch();
                    }
                } else {
                    let Some(f) = self.cur_mut() else {
                        muted(ui, "No file open.");
                        return;
                    };
                    craft_ui::sections::Section::new("File").show(ui, |ui, _| {
                        rows(ui, "File", &mut |ui| {
                            prop_text(ui, "Name", f.name.clone());
                            prop_text(ui, "Path", f.path.as_ref().map(|p| p.display().to_string()).unwrap_or("(not saved)".into()));
                            prop_text(ui, "Duration", audio::fmt_time(f.data.duration()));
                            prop_text(ui, "Sample Rate", format!("{} Hz", f.data.rate));
                            prop_text(ui, "Channels", format!("{}", f.data.channels()));
                            prop_text(ui, "Samples", format!("{}", f.data.frames()));
                            let mut fmtsel: i32 = if f.float { 0 } else { f.bits as i32 };
                            let formats = [
                                Entry::new(0i32, "32-bit float"),
                                Entry::new(32i32, "32-bit integer"),
                                Entry::new(24i32, "24-bit"),
                                Entry::new(16i32, "16-bit"),
                                Entry::new(8i32, "8-bit"),
                            ];
                            craft_ui::form::Field::new("Save Format").show(ui, |ui, _| {
                                craft_ui::pickers::Select::new("Save Format", Bind::bound(&mut fmtsel), &formats).show(ui);
                            });
                            // chosen here, it holds across Undo and Redo (ISSUES.md #611)
                            if fmtsel == 0 {
                                f.choose_format(32, true);
                            } else {
                                f.choose_format(fmtsel as u16, false);
                            }
                            prop_text(ui, "Size (approx.)", format!("{:.2} MB", f.size_bytes() as f64 / 1_048_576.0));
                            prop_text(ui, "Peak", format!("{:.2} dBFS", audio::db(peak_of(&f.data))));
                            prop_text(ui, "Markers", format!("{}", f.markers.len()));
                        });
                    });
                }
            });
    }

    // ------------------------------------------------------------ Essential Sound

    pub fn essential_panel(&mut self, ui: &mut egui::Ui) {
        theme::title_header(ui, "Essential Sound");
        egui::Frame::new().inner_margin(8).show(ui, |ui| {
            let target = self.cur().map(|f| f.name.clone());
            let wave = self.mode == Mode::Waveform;
            if !wave {
                self.essential.from_session = false;
            }
            let back = wave && self.essential.from_session && self.session.is_some();
            if back {
                if craft_ui::buttons::Button::new("\u{2190} Back to Session")
                    .tooltip("Return to the multitrack session without applying anything (Esc)")
                    .show(ui)
                    .clicked()
                {
                    self.essential_back();
                }
                ui.add_space(4.0);
                if self.mode != Mode::Waveform {
                    return;
                }
            }
            match (&target, wave) {
                (Some(n), true) => {
                    craft_ui::display::Text::new(format!("Target: {n}")).show(ui);
                    let sel = self.cur().and_then(|f| f.selection).is_some();
                    craft_ui::display::Text::new(if sel { "Applies to the selection" } else { "Applies to the whole file" })
                        .role(craft_ui::style::TypeRole::Caption)
                        .shade(craft_ui::display::Shade::Muted)
                        .show(ui);
                }
                _ => {
                    muted(ui, "Open a file in the Waveform editor, then choose what kind of audio it is to get one-click repair, loudness and polish.");
                    let has_clip = self.mode == Mode::Multitrack && self.session.as_ref().and_then(|s| s.selected_clip).is_some();
                    if has_clip && craft_ui::buttons::Button::new("Edit selected clip's file").show(ui).clicked() {
                        self.edit_selected_clip_source();
                    }
                    return;
                }
            }
            ui.add_space(6.0);
            let kinds = [Entry::new(0usize, "Dialogue"), Entry::new(1usize, "Music"), Entry::new(2usize, "SFX"), Entry::new(3usize, "Ambience")];
            craft_ui::choice::Segmented::new("Audio type", Bind::bound(&mut self.essential.kind), &kinds).show(ui);
            ui.add_space(6.0);
            let es = &mut self.essential;
            let inspector = craft_ui::contract::LabelScheme::Inspector;
            let h = (ui.available_height() - 40.0).max(60.0);
            egui::ScrollArea::vertical().id_salt("ess").auto_shrink([false, false]).max_height(h).show(ui, |ui| {
                let check = |ui: &mut egui::Ui, v: &mut bool, label: &str| {
                    let _ = craft_ui::choice::Checkbox::new(Bind::bound(v)).label(label.to_owned()).show(ui);
                };
                craft_ui::sections::Section::new("Loudness").show(ui, |ui, _| {
                    craft_ui::form::FieldGroup::new("Loudness").labels(inspector).show(ui, |ui, _| {
                        check(ui, &mut es.loudness, "Auto-Match");
                        panel_slider(ui, "Target", &mut es.loudness_target, -36.0..=-10.0, "LUFS", es.loudness);
                    });
                });
                if es.kind == 0 {
                    craft_ui::sections::Section::new("Repair").show(ui, |ui, _| {
                        craft_ui::form::FieldGroup::new("Repair").labels(inspector).show(ui, |ui, _| {
                            check(ui, &mut es.reduce_noise, "Reduce Noise");
                            panel_slider(ui, "Amount", &mut es.noise_amount, 0.0..=10.0, "", es.reduce_noise);
                            check(ui, &mut es.rumble, "Reduce Rumble");
                            check(ui, &mut es.dehum, "DeHum");
                            let hums = [Entry::new(50.0f32, "50 Hz"), Entry::new(60.0f32, "60 Hz")];
                            let on = es.dehum;
                            craft_ui::form::Field::new("Hum").enabled(on).show(ui, |ui, _| {
                                craft_ui::choice::Segmented::new("Hum", Bind::bound(&mut es.hum_freq), &hums).enabled(on).show(ui);
                            });
                        });
                    });
                    craft_ui::sections::Section::new("Clarity").show(ui, |ui, _| {
                        craft_ui::form::FieldGroup::new("Clarity").labels(inspector).show(ui, |ui, _| {
                            check(ui, &mut es.dynamics, "Dynamics");
                            panel_slider(ui, "Amount", &mut es.dyn_amount, 0.0..=10.0, "", es.dynamics);
                            check(ui, &mut es.eq, "EQ");
                            let presets: Vec<Entry<usize>> = EQ_PRESETS.iter().enumerate().map(|(i, n)| Entry::new(i, *n)).collect();
                            let on = es.eq;
                            craft_ui::form::Field::new("Preset").enabled(on).show(ui, |ui, _| {
                                craft_ui::pickers::Select::new("EQ preset", Bind::bound(&mut es.eq_preset), &presets).enabled(on).show(ui);
                            });
                        });
                    });
                }
                if es.kind == 1 || es.kind == 3 {
                    craft_ui::sections::Section::new("Stereo Width").show(ui, |ui, _| {
                        craft_ui::form::FieldGroup::new("Stereo Width").labels(inspector).show(ui, |ui, _| {
                            check(ui, &mut es.width, "Enable");
                            panel_slider(ui, "Width", &mut es.width_amount, 0.0..=10.0, "", es.width);
                        });
                    });
                }
                craft_ui::sections::Section::new("Creative").show(ui, |ui, _| {
                    craft_ui::form::FieldGroup::new("Creative").labels(inspector).show(ui, |ui, _| {
                        check(ui, &mut es.reverb, "Reverb");
                        panel_slider(ui, "Amount", &mut es.reverb_amount, 0.0..=10.0, "", es.reverb);
                    });
                });
            });
            ui.horizontal(|ui| {
                if craft_ui::buttons::Button::new("Clear")
                    .tooltip("Put every setting here back to its default (nothing is applied)")
                    .show(ui)
                    .clicked()
                {
                    let k = self.essential.kind;
                    let from = self.essential.from_session;
                    self.essential = Essential::default();
                    self.essential.kind = k;
                    self.essential.from_session = from;
                }
                if back
                    && craft_ui::buttons::Button::new("Cancel")
                        .tooltip("Back to the session without applying (Esc)")
                        .show(ui)
                        .clicked()
                {
                    self.essential_back();
                }
                if craft_ui::buttons::Button::new("Apply")
                    .variant(craft_theme::variant::Variant::PRIMARY)
                    .tooltip("Process the file with these settings (one Undo takes it back)")
                    .show(ui)
                    .clicked()
                {
                    self.apply_essential();
                }
            });
        });
    }

    pub(crate) fn apply_essential(&mut self) {
        let es = &self.essential;
        let mut chain: Vec<EffectSlot> = vec![];
        if es.kind == 0 && es.rumble {
            chain.push(EffectSlot::new(Effect::Filter {
                kind: FilterKind::HighPass,
                freq: 80.0,
                q: 0.707,
                gain_db: 0.0,
            }));
        }
        if es.kind == 0 && es.dehum {
            chain.push(EffectSlot::new(Effect::DeHum {
                freq: es.hum_freq,
                harmonics: 5,
                q: 30.0,
            }));
        }
        let nr = if es.kind == 0 && es.reduce_noise {
            Some(es.noise_amount / 10.0)
        } else {
            None
        };
        let mut post: Vec<EffectSlot> = vec![];
        if es.kind == 0 && es.eq
            && let Some(b) = eq_preset(es.eq_preset) {
                post.push(EffectSlot::new(Effect::ParametricEq {
                    bands: b,
                    master_db: 0.0,
                }));
            }
        if es.kind == 0 && es.dynamics {
            let a = es.dyn_amount / 10.0;
            post.push(EffectSlot::new(Effect::Compressor {
                threshold: -12.0 - 20.0 * a,
                ratio: 1.5 + 4.5 * a,
                attack_ms: 5.0,
                release_ms: 120.0,
                makeup: 6.0 * a,
            }));
        }
        if (es.kind == 1 || es.kind == 3) && es.width {
            post.push(EffectSlot::new(Effect::StereoExpander {
                width: 1.0 + es.width_amount / 10.0 * 1.5,
            }));
        }
        if es.reverb {
            let a = es.reverb_amount / 10.0;
            post.push(EffectSlot::new(Effect::Reverb {
                room: 0.4 + 0.5 * a,
                damping: 0.5,
                width: 1.0,
                mix: 0.08 + 0.4 * a,
            }));
        }
        let loud = if es.loudness {
            Some(es.loudness_target)
        } else {
            None
        };
        self.process("Essential Sound", move |d, a, b| {
            dsp::apply_chain(d, a, b, &chain);
            if let Some(amount) = nr {
                // estimate a noise print from the quietest 300 ms of the range
                let win = (d.rate as usize * 3 / 10).max(1);
                let mut best = (f64::MAX, a);
                let mut pos = a;
                while pos + win <= b {
                    let e: f64 =
                        d.ch.iter()
                            .map(|c| {
                                c[pos..pos + win]
                                    .iter()
                                    .map(|v| (*v as f64).powi(2))
                                    .sum::<f64>()
                            })
                            .sum();
                    if e < best.0 {
                        best = (e, pos);
                    }
                    // at least one frame on: at 6 Hz or less the window is one frame and
                    // half of it is none, and Apply never finished (ISSUES #627)
                    pos += (win / 2).max(1);
                }
                let prof = dsp::capture_noise(d, best.1, (best.1 + win).min(b));
                dsp::noise_reduce(d, a, b, &prof, 0.3 + amount * 0.9, 6.0 + amount * 24.0);
            }
            dsp::apply_chain(d, a, b, &post);
            if let Some(t) = loud {
                dsp::match_loudness(d, a, b, t);
            }
        });
    }

    pub fn apply_favorite(&mut self, name: &str) {
        let one = |e: Effect| vec![EffectSlot::new(e)];
        match name {
            "Fade In" => self.process("Fade In", |d, a, b| {
                dsp::fade(d, a, b, true, FadeCurve::Cosine)
            }),
            "Fade Out" => self.process("Fade Out", |d, a, b| {
                dsp::fade(d, a, b, false, FadeCurve::Cosine)
            }),
            "Normalize to -0.1 dB" => {
                self.process("Normalize", |d, a, b| dsp::normalize(d, a, b, -0.1))
            }
            "Normalize to -3 dB" => {
                self.process("Normalize", |d, a, b| dsp::normalize(d, a, b, -3.0))
            }
            "Remove DC Offset" => self.process("DC Offset", dsp::remove_dc),
            "Reduce Rumble" => {
                let c = one(Effect::Filter {
                    kind: FilterKind::HighPass,
                    freq: 80.0,
                    q: 0.707,
                    gain_db: 0.0,
                });
                self.process("Reduce Rumble", move |d, a, b| {
                    dsp::apply_chain(d, a, b, &c)
                })
            }
            "Telephone Voice" => {
                let c = one(Effect::ParametricEq {
                    bands: eq_preset(3).unwrap(),
                    master_db: 0.0,
                });
                self.process("Telephone Voice", move |d, a, b| {
                    dsp::apply_chain(d, a, b, &c)
                })
            }
            "Podcast Voice" => {
                let c = vec![
                    EffectSlot::new(Effect::ParametricEq {
                        bands: eq_preset(0).unwrap(),
                        master_db: 0.0,
                    }),
                    EffectSlot::new(Effect::Compressor {
                        threshold: -22.0,
                        ratio: 3.0,
                        attack_ms: 5.0,
                        release_ms: 120.0,
                        makeup: 4.0,
                    }),
                    EffectSlot::new(Effect::HardLimiter {
                        ceiling_db: -1.0,
                        input_boost: 0.0,
                        release_ms: 50.0,
                    }),
                ];
                self.process("Podcast Voice", move |d, a, b| {
                    dsp::apply_chain(d, a, b, &c)
                })
            }
            "Light Reverb" => {
                let c = one(Effect::Reverb {
                    room: 0.45,
                    damping: 0.5,
                    width: 1.0,
                    mix: 0.18,
                });
                self.process("Light Reverb", move |d, a, b| dsp::apply_chain(d, a, b, &c))
            }
            "Invert" => self.process("Invert", dsp::invert),
            "Reverse" => self.process("Reverse", dsp::reverse),
            "Silence" => self.process("Silence", dsp::silence),
            _ => {}
        }
    }

    // ------------------------------------------------------------ Levels & Selection/View

    pub fn levels_panel(&mut self, ui: &mut egui::Ui) {
        theme::title_header(ui, "Levels");
        let r = ui.available_rect_before_wrap().shrink2(vec2(6.0, 4.0));
        // the input shows while recording, and while an armed track listens with transport stopped
        let (rec, inm, m) = {
            let s = self.engine.lock();
            (
                s.recording || (s.in_channels > 0 && !s.playing),
                s.in_meter,
                s.meter,
            )
        };
        let levels = if rec { inm } else { m };
        let holds = if rec { inm } else { self.meter_hold };
        // a tall, narrow Levels panel stands the meter up (dB scale on the right)
        if r.height() > r.width() * 1.6 && r.height() > 60.0 {
            let bars = Rect::from_min_max(
                pos2(r.left() + 2.0, r.top() + 14.0),
                pos2(r.right() - 26.0, r.bottom() - 2.0),
            );
            let p = ui.painter();
            let leds = Rect::from_min_max(
                pos2(bars.left(), r.top()),
                pos2(bars.right(), r.top() + 10.0),
            );
            for (i, on) in self.meter_clip.iter().enumerate() {
                let w = leds.width() / 2.0;
                let lr = Rect::from_min_size(
                    pos2(leds.left() + i as f32 * w + 1.0, leds.top()),
                    vec2(w - 2.0, leds.height()),
                );
                p.rect_filled(
                    lr,
                    0.0,
                    if *on {
                        Color32::from_rgb(235, 40, 30)
                    } else {
                        theme::clip_off()
                    },
                );
            }
            theme::vmeter(p, bars, &levels);
            for d in [
                0, -3, -6, -9, -12, -15, -18, -21, -24, -27, -30, -33, -36, -39, -42, -45, -48,
                -51, -54, -57,
            ] {
                let y = bars.bottom() - ((d as f32 + 60.0) / 60.0) * bars.height();
                if y > bars.top() - 1.0 {
                    p.line_segment(
                        [pos2(bars.right() + 1.0, y), pos2(bars.right() + 4.0, y)],
                        egui::Stroke::new(1.0, theme::text_dim()),
                    );
                    p.text(
                        pos2(r.right() - 2.0, y),
                        egui::Align2::RIGHT_CENTER,
                        format!("{d}"),
                        FontId::proportional(9.0),
                        theme::text_dim(),
                    );
                }
            }
            if ui
                .interact(leds, ui.scope_id().with("cliplights_v"), Sense::click())
                .on_hover_text("Clip indicators: click to reset")
                .clicked()
            {
                self.meter_clip = [false; 2];
            }
            ui.allocate_rect(r, Sense::hover());
            return;
        }
        if r.height() > 10.0 {
            let leds = theme::hmeter(ui.painter(), r, &levels, &holds, &self.meter_clip);
            if rec {
                ui.painter().text(
                    r.right_bottom() + vec2(-4.0, -2.0),
                    egui::Align2::RIGHT_BOTTOM,
                    "INPUT",
                    FontId::proportional(9.0),
                    Color32::from_rgb(235, 90, 90),
                );
            }
            if ui
                .interact(leds, ui.scope_id().with("cliplights"), Sense::click())
                .on_hover_text("Clip indicators: click to reset")
                .clicked()
            {
                self.meter_clip = [false; 2];
            }
        }
        ui.allocate_rect(r, Sense::hover());
    }

    pub fn selection_view(&mut self, ui: &mut egui::Ui) {
        theme::title_header(ui, "Selection/View");
        // the panel's fixed height holds three rows and the format dropdown: compact controls
        ui.spacing_mut().interact_size.y = 16.0;
        let fmt = self.time_format;
        let rate = self.rate();
        let (mut sel, mut view) = match self.mode {
            Mode::Waveform => match self.cur() {
                Some(f) => (f.selection.unwrap_or((f.cursor, f.cursor)), f.view),
                None => ((0.0, 0.0), (0.0, 0.0)),
            },
            Mode::Multitrack => match &self.session {
                Some(s) => (s.selection.unwrap_or((s.cursor, s.cursor)), s.view),
                None => ((0.0, 0.0), (0.0, 0.0)),
            },
        };
        let enabled = self.cur().is_some() || self.mode == Mode::Multitrack;
        let (osel, oview) = (sel, view);
        let mut sel_dur = sel.1 - sel.0;
        let mut view_dur = view.1 - view.0;
        // the time-format selector for every time readout, at the top of the panel above the
        // Selection/View rows, so shrinking the panel never hides it (View > Time Display has
        // the same list)
        let idx = TimeFormat::ALL
            .iter()
            .position(|(f, _)| *f == fmt)
            .unwrap_or(0);
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: 10,
                right: 6,
                top: 1,
                bottom: 0,
            })
            .show(ui, |ui| {
                let formats: Vec<Entry<usize>> =
                    TimeFormat::ALL.iter().enumerate().map(|(i, (_, name))| Entry::new(i, *name)).collect();
                let mut chosen = idx;
                craft_ui::pickers::Select::new("Time Format", Bind::bound(&mut chosen), &formats).show(ui);
                if chosen != idx {
                    self.set_time_format(chosen);
                }
            });
        egui::Frame::new()
            .inner_margin(egui::Margin { left: 10, right: 6, top: 0, bottom: 0 })
            .show(ui, |ui| {
                egui::Grid::new("selview")
                    .num_columns(4)
                    .spacing([8.0, 0.0])
                    .show(ui, |ui| {
                        crate::cw::label(ui, "");
                        head(ui, "Start");
                        head(ui, "End");
                        head(ui, "Duration");
                        ui.end_row();
                        craft_ui::display::Text::new("Selection").show(ui);
                        time_field(ui, "Selection start", &mut sel.0, fmt, rate, enabled);
                        time_field(ui, "Selection end", &mut sel.1, fmt, rate, enabled);
                        if time_field(ui, "Selection duration", &mut sel_dur, fmt, rate, enabled) {
                            sel.1 = sel.0 + sel_dur;
                        }
                        ui.end_row();
                        craft_ui::display::Text::new("View").show(ui);
                        time_field(ui, "View start", &mut view.0, fmt, rate, enabled);
                        time_field(ui, "View end", &mut view.1, fmt, rate, enabled);
                        if time_field(ui, "View duration", &mut view_dur, fmt, rate, enabled) {
                            view.1 = view.0 + view_dur.max(0.001);
                        }
                        ui.end_row();
                    });
            });
        if sel != osel || view != oview {
            // the playhead goes to the selection's start only when the selection changed: a
            // new View Start moved it too (ISSUES #637)
            let sel_changed = sel != osel;
            let sel = (sel.0.min(sel.1), sel.0.max(sel.1));
            let view = if view.1 > view.0 + 1e-4 { view } else { oview };
            match self.mode {
                Mode::Waveform => {
                    if let Some(f) = self.cur_mut() {
                        let d = f.data.duration();
                        f.selection = if sel.1 > sel.0 {
                            Some((sel.0.min(d), sel.1.min(d)))
                        } else {
                            None
                        };
                        if sel_changed {
                            f.cursor = sel.0.min(d);
                        }
                        f.view = (view.0.clamp(0.0, d), view.1.clamp(0.0, d.max(0.001)));
                    }
                }
                Mode::Multitrack => {
                    if let Some(s) = &mut self.session {
                        s.selection = if sel.1 > sel.0 { Some(sel) } else { None };
                        if sel_changed {
                            s.cursor = sel.0;
                        }
                        s.view = view;
                    }
                }
            }
        }
    }
}

/// Shortens a name in the middle ("How_To_...roy_Angels.wav *") so its start, its end and
/// the unsaved mark stay visible, as the Files panel does in the original.
pub fn middle_ellipsis(p: &egui::Painter, text: &str, font: FontId, max_w: f32) -> String {
    middle_ellipsis_by(text, max_w, |s| {
        p.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
    })
}

/// The shortening itself, with any text-width measure (kept separate so it can be tested).
pub fn middle_ellipsis_by(text: &str, max_w: f32, width: impl Fn(&str) -> f32) -> String {
    if max_w <= 0.0 || width(text) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |keep: usize| -> String {
        let head = keep.div_ceil(2);
        let tail = keep - head;
        chars[..head]
            .iter()
            .copied()
            .chain("...".chars())
            .chain(chars[chars.len() - tail..].iter().copied())
            .collect()
    };
    // the most characters kept that still fit, found by halving: one measure a step, not one a
    // character (fifty long names cost thousands of layouts a frame; REVIEW item 154)
    let (mut lo, mut hi) = (3usize, chars.len().saturating_sub(1));
    let mut best = None;
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let s = cut(mid);
        if width(&s) <= max_w {
            best = Some(s);
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    best.unwrap_or_else(|| "...".to_string())
}

/// The Media Browser's drive list and the current drive, both as `C:\` (the folder's first
/// part is `C:`: compared as it was, the current drive was listed twice and picking one went to
/// `D:\\`; REVIEW item 155).
#[cfg_attr(not(windows), allow(dead_code))] // the drive list is shown on Windows only
pub(crate) fn drive_values(drives: &[String], dir: &std::path::Path) -> (Vec<String>, String) {
    let first = dir
        .components()
        .next()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .unwrap_or_default();
    let current = if first.ends_with(':') { format!("{first}\\") } else { first };
    let mut values = drives.to_vec();
    if !current.is_empty() && !values.iter().any(|v| v.eq_ignore_ascii_case(&current)) {
        values.push(current.clone());
    }
    let current = values.iter().find(|v| v.eq_ignore_ascii_case(&current)).cloned().unwrap_or(current);
    (values, current)
}

/// A file's peak for the Properties panel, worked out once per audio (it scanned every sample
/// every frame; REVIEW item 146).
pub(crate) fn peak_of(d: &std::sync::Arc<crate::audio::AudioData>) -> f32 {
    thread_local! {
        static LAST: std::cell::Cell<(usize, usize, f32)> = const { std::cell::Cell::new((0, 0, 0.0)) };
    }
    let key = (std::sync::Arc::as_ptr(d) as usize, d.frames());
    LAST.with(|c| {
        let (p, n, v) = c.get();
        if (p, n) == key {
            return v;
        }
        let v = d.peak();
        c.set((key.0, key.1, v));
        v
    })
}

/// The Media Browser's entries of `dir` (folders, audio files and sessions, hidden names left out),
/// folders first and by name; the error when the folder can't be read (run on a worker).
fn list_media_folder(dir: &std::path::Path) -> Result<Vec<(PathBuf, bool)>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut v: Vec<(PathBuf, bool)> = rd
        .filter_map(|e| e.ok())
        .map(|e| {
            let p = e.path();
            let is_dir = p.is_dir();
            (p, is_dir)
        })
        // every session kind, in any letter case (only `.acsession` showed; ISSUES #427)
        .filter(|(p, d)| *d || audio::is_audio_path(p) || crate::library::is_session_file(p))
        .filter(|(p, _)| !p.file_name().map(|n| n.to_string_lossy().starts_with('.')).unwrap_or(false))
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.file_name().cmp(&b.0.file_name())));
    Ok(v)
}
