//! Craft widgets in the shape of egui's quick calls (`ui.label`, `ui.button`, `ui.checkbox`,
//! `ui.radio_value`, `ui.heading`): the last places that drew egui's own widgets call these, so
//! every label, button, check box and radio button is a craft-ui component in AudioCraft's theme.
//! Each returns the component's egui response; a check box or radio marks it changed when the
//! value changed, as egui's do.

use craft_theme::variant::Tone;
use craft_ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft_ui::display::{Shade, Text};
use craft_ui::style::TypeRole;

/// How a piece of text reads: its type role, muted or not, and a tone's colour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    pub role: Option<TypeRole>,
    pub muted: bool,
    pub tone: Option<Tone>,
}

impl Look {
    pub const fn new() -> Look {
        Look { role: None, muted: false, tone: None }
    }
    pub const fn muted(mut self) -> Look {
        self.muted = true;
        self
    }
    pub const fn caption(mut self) -> Look {
        self.role = Some(TypeRole::Caption);
        self
    }
    pub const fn strong(mut self) -> Look {
        self.role = Some(TypeRole::BodyStrong);
        self
    }
    pub const fn heading(mut self) -> Look {
        self.role = Some(TypeRole::Heading);
        self
    }
    pub const fn mono(mut self) -> Look {
        self.role = Some(TypeRole::Mono);
        self
    }
    pub const fn tone(mut self, tone: Tone) -> Look {
        self.tone = Some(tone);
        self
    }
}

/// Text in the body look (`ui.label`).
pub fn label(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    text_as(ui, text, Look::new())
}

/// Text in `look`.
pub fn text_as(ui: &mut egui::Ui, text: impl Into<String>, look: Look) -> egui::Response {
    let t: String = text.into();
    let mut w = Text::new(t.clone());
    if let Some(r) = look.role {
        w = w.role(r);
    }
    if look.muted {
        w = w.shade(Shade::Muted);
    }
    if let Some(tone) = look.tone {
        w = w.tone(tone);
    }
    // a short line keeps its width (a grid column is never narrowed to wrap it)
    if !t.contains('\n') && t.chars().count() <= 40 {
        w = w.sample(t);
    }
    w.show(ui)
}

/// A heading (`ui.heading`).
pub fn heading(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    text_as(ui, text, Look::new().heading())
}

/// A push button (`ui.button`).
pub fn button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    button_if(ui, true, text)
}

/// A push button that is greyed out unless `enabled` (`ui.add_enabled(.., Button::new(..))`).
pub fn button_if(ui: &mut egui::Ui, enabled: bool, text: impl Into<String>) -> egui::Response {
    let t: String = text.into();
    craft_ui::buttons::Button::new(t).enabled(enabled && ui.is_enabled()).show(ui).response
}

/// A compact push button (`ui.small_button`).
pub fn small_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let t: String = text.into();
    craft_ui::buttons::Button::new(t)
        .size(craft_theme::ControlSize::Sm)
        .enabled(ui.is_enabled())
        .show(ui)
        .response
}

/// A small craft icon button showing the craft icon `icon`, named and explained by `name`.
pub fn icon(ui: &mut egui::Ui, icon: &'static str, name: &str) -> egui::Response {
    craft_ui::buttons::IconButton::new(craft_behavior::IconId::new(icon))
        .label(name.to_string())
        .tooltip(name.to_string())
        .size(craft_theme::ControlSize::Sm)
        .enabled(ui.is_enabled())
        .show(ui)
        .response
}

/// A check box (`ui.checkbox`).
pub fn checkbox(ui: &mut egui::Ui, v: &mut bool, text: impl Into<String>) -> egui::Response {
    let t: String = text.into();
    let before = *v;
    let mut c = craft_ui::choice::Checkbox::new(Bind::bound(v));
    if !t.is_empty() {
        c = c.label(t);
    }
    let mut r = c.enabled(ui.is_enabled()).show(ui).response;
    if *v != before {
        r.mark_changed();
    }
    r
}

/// A radio button that sets `cur` to `value` (`ui.radio_value`): a craft radio, on while `cur`
/// holds `value`.
pub fn radio_value<T: PartialEq>(ui: &mut egui::Ui, cur: &mut T, value: T, text: impl Into<String>) -> egui::Response {
    let t: String = text.into();
    // a group of one radio over "is it this one": picking it sets the value
    let mut pick: u8 = if *cur == value { 1 } else { 0 };
    let before = pick;
    let mut resp: Option<egui::Response> = None;
    craft_ui::choice::RadioGroup::new(t.clone(), Bind::bound(&mut pick)).show(ui, |ui, _| {
        resp = Some(craft_ui::choice::Radio::new(1u8).label(t.clone()).show(ui));
    });
    let mut r = resp.unwrap_or_else(|| ui.label(""));
    if pick == 1 && before != 1 {
        *cur = value;
        r.mark_changed();
    }
    r
}

/// A pick in a row of choices that shows whether it is the current one (`ui.selectable_label`):
/// a craft ghost button, in the on look while `on`.
pub fn selectable(ui: &mut egui::Ui, on: bool, text: impl Into<String>) -> egui::Response {
    let t: String = text.into();
    craft_ui::buttons::Button::new(t)
        .variant(craft_theme::variant::Variant::GHOST)
        .selected(on)
        .enabled(ui.is_enabled())
        .show(ui)
        .response
}

/// A row of a list of choices: `selectable` across the list's width with its text at the left
/// (the Help window's command list stood centred in its column, ISSUES.md #337).
pub fn list_row(ui: &mut egui::Ui, on: bool, text: impl Into<String>) -> egui::Response {
    let t: String = text.into();
    craft_ui::buttons::Button::new(t)
        .variant(craft_theme::variant::Variant::GHOST)
        .selected(on)
        .enabled(ui.is_enabled())
        .sizing(craft_ui::contract::Sizing::FillWidth)
        .align(craft_ui::primitives::HAlign::Start)
        .show(ui)
        .response
}

/// The value a vertical slider over `range` means at height `y` in a track from `top` to
/// `bottom` (the top is the range's end); never outside the range.
pub fn vslider_value(range: std::ops::RangeInclusive<f32>, top: f32, bottom: f32, y: f32) -> f32 {
    let (lo, hi) = (*range.start(), *range.end());
    let span = bottom - top;
    // (a NaN span or range fails these too)
    if span.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || !y.is_finite() || hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) {
        return lo;
    }
    let t = ((bottom - y) / span).clamp(0.0, 1.0);
    lo + (hi - lo) * t
}

/// A vertical slider in AudioCraft's craft look (ISSUES.md #325: craft-ui has none, and the
/// Graphic EQ's bands were egui sliders): a thin track in the control colour, the part from
/// `zero` to the value in the accent, a round knob. Drag it or click on the track; Up and Down
/// (Shift: finer) move it once it has the focus; a double-click puts it back to `default`. In a
/// craft container's measuring run it only takes its room. Marked changed when the value moved.
pub fn vslider(ui: &mut egui::Ui, value: &mut f32, range: std::ops::RangeInclusive<f32>, zero: f32, default: f32, height: f32) -> egui::Response {
    let size = egui::vec2(22.0, height.max(40.0));
    if !ui.is_visible() {
        return ui.allocate_exact_size(size, egui::Sense::hover()).1;
    }
    let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let (lo, hi) = (*range.start(), *range.end());
    let before = *value;
    let (top, bottom) = (rect.top() + 7.0, rect.bottom() - 7.0);
    if (r.dragged() || r.drag_started() || r.clicked())
        && let Some(p) = r.interact_pointer_pos()
    {
        *value = vslider_value(range.clone(), top, bottom, p.y);
    }
    if r.double_clicked() {
        *value = default;
    }
    if r.has_focus() {
        let step = (hi - lo) / if ui.input(|i| i.modifiers.shift) { 400.0 } else { 40.0 };
        let (up, down) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
        if up {
            *value += step;
        }
        if down {
            *value -= step;
        }
    }
    if !value.is_finite() {
        *value = default;
    }
    *value = value.clamp(lo.min(hi), hi.max(lo));
    if (*value - before).abs() > f32::EPSILON {
        r.mark_changed();
    }
    let y_of = |v: f32| {
        let t = if hi > lo { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
        bottom - t * (bottom - top)
    };
    let p = ui.painter();
    let x = rect.center().x;
    let track = egui::Rect::from_min_max(egui::pos2(x - 2.0, top), egui::pos2(x + 2.0, bottom));
    p.rect_filled(track, 2.0, crate::theme::control());
    p.rect_stroke(track, 2.0, egui::Stroke::new(1.0, crate::theme::menu_edge()), egui::StrokeKind::Inside);
    let (yz, yv) = (y_of(zero), y_of(*value));
    let fill = egui::Rect::from_min_max(egui::pos2(x - 2.0, yz.min(yv)), egui::pos2(x + 2.0, yz.max(yv)));
    p.rect_filled(fill, 2.0, crate::theme::accent());
    p.line_segment([egui::pos2(x - 5.0, yz), egui::pos2(x + 5.0, yz)], egui::Stroke::new(1.0, crate::theme::text_dim()));
    let hot = r.hovered() || r.dragged() || r.has_focus();
    p.circle_filled(egui::pos2(x, yv), if hot { 7.0 } else { 6.0 }, crate::theme::primary());
    p.circle_stroke(egui::pos2(x, yv), if hot { 7.0 } else { 6.0 }, egui::Stroke::new(1.5, crate::theme::text()));
    r
}

/// A list row that runs a command: its title on a craft ghost button across the row, its
/// shortcut at the end in the accent colour (the command palette and Help's results).
pub fn command_row(ui: &mut egui::Ui, title: &str, shortcut: &str) -> egui::Response {
    // one row's height: `with_layout` gave the first row all the height left in the list, so
    // it stood alone in the middle of it (seen with `--shot-dialog palette`, ISSUES.md #326)
    let h = ui.spacing().interact_size.y.max(24.0);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), h), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if !shortcut.is_empty() {
            ui.add_space(6.0);
            text_as(ui, shortcut, Look::new().tone(Tone::Accent));
        }
        craft_ui::buttons::Button::new(title.to_string())
            .variant(craft_theme::variant::Variant::GHOST)
            .sizing(craft_ui::contract::Sizing::FillWidth)
            .align(craft_ui::primitives::HAlign::Start)
            .show(ui)
            .response
    })
    .inner
}

/// The value to hand a slider this pass: while a drag that edited it is held, the value the
/// slider set itself. Callers round or convert what a slider gives (to 0.1 semitone, through a
/// 0..1 scale and back); handing the slider back a value a hair away from its own made it take
/// that as a change from outside and let go of the drag.
pub fn steady_value(ui: &egui::Ui, key: egui::Id, from_caller: f64) -> f64 {
    let down = ui.input(|i| i.pointer.primary_down());
    let held: Option<f64> = ui.data(|d| d.get_temp(key));
    match held {
        Some(x) if down && x.is_finite() => x,
        Some(_) => {
            ui.data_mut(|d| d.remove::<f64>(key));
            from_caller
        }
        None => from_caller,
    }
}

thread_local! {
    /// The places of [`in_place`]: one lasting box per control.
    static PLACES: std::cell::RefCell<std::collections::HashMap<egui::Id, Box<dyn std::any::Any>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Runs `f` on `value` kept at a place in memory of its own for the control `key`, and gives
/// back what `f` left there. craft-ui knows a bound value by its address: two helpers' locals at
/// the same stack address (one slider after another) looked like one value, so an edit of the
/// second changed "a value the first had read" and egui laid every frame of the drag out twice
/// (with a red "request_discard" warning over the window).
pub fn in_place<T: 'static + Clone, R>(key: egui::Id, value: T, f: impl FnOnce(&mut T) -> R) -> (T, R) {
    let taken = PLACES.with(|p| p.borrow_mut().remove(&key)).and_then(|b| b.downcast::<T>().ok());
    let mut place = match taken {
        Some(mut b) => {
            *b = value;
            b
        }
        None => Box::new(value),
    };
    let r = f(&mut place);
    let out = (*place).clone();
    PLACES.with(|p| {
        let mut p = p.borrow_mut();
        // controls come and go (dialogs close): the places of a few hundred are kept
        if p.len() > 512 {
            p.clear();
        }
        p.insert(key, place);
    });
    (out, r)
}

/// A width for a changing number shown as `text` in `font` that does not move what stands
/// beside it: the text with every digit as wide as the widest, plus `pad`, and never narrower
/// than what the same `key` took before (a running time, a field that follows the playhead).
pub fn steady_width(ui: &egui::Ui, key: egui::Id, text: &str, font: egui::FontId, pad: f32) -> f32 {
    let widest = ["0", "2", "4", "5", "8"]
        .iter()
        .map(|d| {
            let sample: String = text.chars().map(|c| if c.is_ascii_digit() { d.chars().next().unwrap_or('0') } else { c }).collect();
            ui.painter().layout_no_wrap(sample, font.clone(), egui::Color32::WHITE).size().x
        })
        .fold(0.0f32, f32::max);
    let kept: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
    let w = (widest + pad).max(kept);
    if w > kept {
        ui.data_mut(|d| d.insert_temp(key, w));
    }
    w
}

/// Remember that the steady-width box `key` took `used` (a field wider than measured): the
/// next frames keep at least that.
pub fn keep_width(ui: &egui::Ui, key: egui::Id, used: f32) {
    let kept: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
    if used > kept + 0.5 {
        ui.data_mut(|d| d.insert_temp(key, used.ceil()));
    }
}

/// After the slider ran: remember the value it set while the pointer is held (for
/// [`steady_value`]).
pub fn keep_steady(ui: &egui::Ui, key: egui::Id, fed: f64, now: f64) {
    let down = ui.input(|i| i.pointer.primary_down());
    let held = ui.data(|d| d.get_temp::<f64>(key)).is_some();
    if down && (held || now != fed) && now.is_finite() {
        ui.data_mut(|d| d.insert_temp(key, now));
    }
}

/// A number or time field confirmed with Enter is done editing: the keys go back to the window.
/// The number was taken, but the field kept its caret, so nothing seemed to happen until a click
/// elsewhere (the person's report). `field`: the field's response.
pub fn leave_on_enter(ui: &egui::Ui, field: &egui::Response) {
    if !ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.is_none()) {
        return;
    }
    // the widget with the keys is this field's text (craft keeps it as a part inside the field)
    let Some(id) = ui.memory(|m| m.focused()) else {
        return;
    };
    if ui.ctx().read_response(id).is_some_and(|r| field.rect.expand(1.0).contains_rect(r.rect)) {
        // the keys go where a click elsewhere puts them, at the next frame's start (focus only
        // dropped was given back to the field by its window): see `take_leave_field`
        ui.data_mut(|d| d.insert_temp(leave_field_key(), true));
    }
}

fn leave_field_key() -> egui::Id {
    egui::Id::unique("ac_leave_field_on_enter")
}

/// Whether a field asked to be left this frame (`leave_on_enter`); cleared by reading.
pub fn take_leave_field(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.remove_temp::<bool>(leave_field_key())).unwrap_or(false)
}

/// A craft value control (slider, number field) over `from_caller`, run so a drag or a scrub
/// holds whatever the caller makes of the value it sets (rounds it to whole numbers, keeps it
/// as f32, limits it): the control works on a place of its own ([`in_place`]) and, while the
/// pointer is held, is handed back its own value ([`steady_value`]). Handed the caller's
/// version, craft-ui took it for a change from outside and let go of the drag after its first
/// step. Returns the control's value and whether it moved this pass.
pub fn held<R>(ui: &mut egui::Ui, key: egui::Id, from_caller: f64, f: impl FnOnce(&mut egui::Ui, &mut f64) -> R) -> (f64, bool, R) {
    let fed = steady_value(ui, key, from_caller);
    let (x, r) = in_place(key, fed, |x| f(ui, x));
    keep_steady(ui, key, fed, x);
    (x, x.is_finite() && x != fed, r)
}

/// [`held`] for a number field, whose value may be empty: the new value when it changed.
pub fn held_opt<R>(
    ui: &mut egui::Ui,
    key: egui::Id,
    from_caller: f64,
    f: impl FnOnce(&mut egui::Ui, &mut Option<f64>) -> R,
) -> (Option<f64>, R) {
    let fed = steady_value(ui, key, from_caller);
    let (n, r) = in_place(key, Some(fed), |n| f(ui, n));
    match n.filter(|x| x.is_finite()) {
        Some(x) => {
            keep_steady(ui, key, fed, x);
            (Some(x).filter(|x| *x != fed), r)
        }
        None => (None, r),
    }
}

/// The value a drag control of AudioCraft's own (a knob, a hot number) moves from this pass:
/// while its drag runs, the value it set itself the pass before, so a caller that rounds or
/// limits the value can't swallow the small steps of a slow drag (each rounded back, the knob
/// stood still). Call it while `resp` is dragged.
pub fn drag_from(ui: &egui::Ui, resp: &egui::Response, value: f32) -> f32 {
    let key = resp.id.with("ac_drag_from");
    if resp.drag_started() {
        ui.data_mut(|d| d.remove::<f32>(key));
        return value;
    }
    ui.data(|d| d.get_temp::<f32>(key)).filter(|x| x.is_finite()).unwrap_or(value)
}

/// After a drag control moved: the value it set, for [`drag_from`] next pass.
pub fn drag_set(ui: &egui::Ui, resp: &egui::Response, now: f32) {
    if resp.dragged() && now.is_finite() {
        ui.data_mut(|d| d.insert_temp(resp.id.with("ac_drag_from"), now));
    }
}

/// A bare slider over `v` in `range` (`egui::Slider` without its value): a craft slider named
/// `name` for assistive technology.
pub fn slider(ui: &mut egui::Ui, name: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>) -> egui::Response {
    // a stable id of its own (see `dsp::craft_track`): the same in every run of a container
    let slot = ui.next_auto_id();
    let key = egui::Id::unique(("ac_cw_slider_steady", name, slot));
    // a drag keeps the value the slider set, whatever the caller makes of it (a plug-in's
    // setting goes through a 0..1 scale and back)
    let before = steady_value(ui, key, *v as f64);
    let (x, mut r) = in_place(key, before, |x| {
        craft_ui::value_drag::Slider::new(Bind::bound(x), *range.start() as f64..=*range.end() as f64)
            .id_salt(("ac_cw_slider", name.to_string(), slot))
            .label(name.to_string())
            .show(ui)
            .response
    });
    keep_steady(ui, key, before, x);
    if (x as f32 != *v || x != before) && x.is_finite() {
        *v = x as f32;
        r.mark_changed();
    }
    r
}

/// One of AudioCraft's tool windows on craft-ui's own window, `craft_ui_panels::dialog::Dialog`
/// (CraftLibs task 2, ISSUES #334): modeless, moved by its title band, resized by its edges, its
/// place and size kept under `key` across runs, with craft's title row and close action. `open`
/// goes false when it is closed. `size` is the size it first opens at. The body may run twice
/// in a pass (craft's measuring run, then the real one): a click acts only in the real run, but
/// any other effect belongs after this returns, set as a flag in the body.
pub fn tool_window<R>(ctx: &egui::Context, title: &str, key: &str, open: &mut bool, size: egui::Vec2, body: impl FnMut(&mut egui::Ui) -> R) -> Option<R> {
    tool_window_with(ctx, title, key, open, size, None::<fn(&mut egui::Ui)>, body)
}

/// [`tool_window`] with a footer across its foot (a window's own buttons: Previous, Next,
/// Cancel, OK): Escape then closes it, as craft's windows with a footer do (one Escape in a field
/// first cancels the typing).
pub fn tool_window_footed<R>(ctx: &egui::Context, title: &str, key: &str, open: &mut bool, size: egui::Vec2, footer: impl FnMut(&mut egui::Ui), body: impl FnMut(&mut egui::Ui) -> R) -> Option<R> {
    tool_window_with(ctx, title, key, open, size, Some(footer), body)
}

fn tool_window_with<R>(ctx: &egui::Context, title: &str, key: &str, open: &mut bool, size: egui::Vec2, footer: Option<impl FnMut(&mut egui::Ui)>, mut body: impl FnMut(&mut egui::Ui) -> R) -> Option<R> {
    use craft_ui::contract::{Bind, ShowContainer as _};
    if !*open {
        return None;
    }
    let mut out = None;
    // a parent for the window's own layer: an empty area that takes no input
    egui::Area::new(egui::Id::unique(("audiocraft_tool_window", key)))
        .interactable(false)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| {
            let mut dialog = craft_ui_panels::dialog::Dialog::new(title.to_owned())
                .modeless()
                .resizable(true)
                .overlay(|o| o.size(size).min_size(egui::vec2(280.0, 160.0)))
                .remember(craft_ui::runtime::memory::SaveKey::named(format!("audiocraft.{key}")))
                .opened(Bind::bound(&mut *open));
            if let Some(mut f) = footer {
                dialog = dialog.footer(move |ui, _| f(ui));
            }
            let size_key = egui::Id::unique(("audiocraft_tool_window_size", key));
            let shown = dialog.show(ui, |ui, _| {
                let measuring = craft_ui::runtime::measure::active(ui.ctx());
                // a measuring run only asks how much room the contents take: the last real run's
                // size answers it, so a window's contents are laid out once a frame, not up to
                // three times (Help laid out its whole page three times, 9 ms a frame; ISSUES
                // #645). Only a window's first frame measures them for real.
                if measuring && let Some(size) = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(size_key)) {
                    ui.allocate_space(size);
                    return None;
                }
                // craft's measuring runs (two in some passes) each get ids of their own, so the
                // real run's scroll areas and grids never clash with them (egui's "Double use"
                // marks); the real run keeps the same ids pass after pass
                let salt = if measuring {
                    let nr = ui.ctx().cumulative_pass_nr();
                    let counter = egui::Id::unique(("audiocraft_tool_window_runs", key));
                    ui.ctx().data_mut(|d| {
                        let e = d.get_temp_mut_or_default::<(u64, u32)>(counter);
                        if e.0 != nr {
                            *e = (nr, 0);
                        }
                        e.1 += 1;
                        e.1
                    })
                } else {
                    0
                };
                let run = ui.push_id(("audiocraft_tool_window_pass", salt), |ui| body(ui));
                if !measuring {
                    let size = run.response.rect.size();
                    ui.ctx().data_mut(|d| d.insert_temp(size_key, size));
                }
                Some(run.inner)
            });
            out = shown.inner.flatten();
            // which layer this window is, so it can ask whether it is the one keys go to
            let me = shown.output.response.id;
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("audiocraft_tool_window_layer", key)), me));
        });
    out
}

/// The height a widget that fills the rest of its place may take: `ui.available_height()`, or,
/// in a tool window's body (which scrolls, so the room below is far taller than the screen), what is still visible
/// of it (never more than the screen). A graph sized by the unlimited room was drawn far below
/// the window's edge.
pub fn fill_height(ui: &egui::Ui) -> f32 {
    let room = ui.available_height();
    let screen = ui.ctx().content_rect().height().max(0.0);
    // a scrolling body offers a huge but finite room (32740 pt in egui)
    if room <= screen {
        return room;
    }
    let visible = ui.clip_rect().bottom() - ui.cursor().top();
    if visible.is_finite() { visible.clamp(0.0, screen) } else { screen }
}

/// Whether the tool window `key` (`tool_window`) is the window keys go to: craft-ui's top
/// layer that takes them (Escape closes that one, ISSUES #731), or no layer takes them yet (the
/// window's first frame).
pub fn tool_window_on_top(ctx: &egui::Context, key: &str) -> bool {
    let me: Option<egui::Id> = ctx.data(|d| d.get_temp(egui::Id::unique(("audiocraft_tool_window_layer", key))));
    match craft_ui::runtime::overlay::top(ctx) {
        None => true,
        top => me.is_some() && top == me,
    }
}

/// Whether a list, menu or dropdown (craft's or egui's) or a modal window is open: they take
/// Escape, Space and Enter for themselves. A tool window (`tool_window`) is not one of them: a
/// key pressed while one merely stands open is the app's, as it was in an egui window.
pub fn popup_or_modal_open(ctx: &egui::Context) -> bool {
    use craft_ui::runtime::overlay;
    egui::Popup::is_any_open(ctx) || !overlay::open_popups(ctx).is_empty() || overlay::any_open(ctx, overlay::OpenFilter::Modal)
}

/// A running job's progress window on craft-ui's own (`craft_ui_panels::dialog::JobProgress`):
/// modal, `title`, the current `step`, the bar (`None`: one with no measure), a muted `counts`
/// line, and Cancel (Escape and the close action give it too). True the pass Cancel is chosen.
pub fn job_progress(ctx: &egui::Context, key: &str, title: &str, step: &str, fraction: Option<f32>, counts: &str) -> bool {
    let mut cancel = false;
    egui::Area::new(egui::Id::unique(("audiocraft_job_progress", key)))
        .interactable(false)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| {
            let out = craft_ui_panels::dialog::JobProgress::new(title.to_owned(), step.to_owned())
                .fraction(fraction)
                .counts(counts.to_owned())
                .show(ui);
            cancel = matches!(out.answer, Some(craft_ui_panels::dialog::JobAnswer::Cancel));
        });
    cancel
}

/// The frame of AudioCraft's own windows (Preferences, Help, Relink Media, an effect's window):
/// the panel surface with a thin edge, round corners and the popup shadow, in the theme's colours.
pub fn window_frame(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::new()
        .fill(crate::theme::panel())
        .stroke(egui::Stroke::new(1.0, crate::theme::gray(60)))
        .corner_radius(crate::theme::ROUND)
        .shadow(ctx.global_style().visuals.popup_shadow)
        .inner_margin(egui::Margin::same(8))
}

/// A window's title row in place of egui's title bar: the title as craft text and, when
/// `closable`, a craft close button (true when it was pressed). Dragging the row (or any empty
/// part of the window) moves the window.
pub fn window_header(ui: &mut egui::Ui, title: &str, closable: bool) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        text_as(ui, title, Look::new().strong());
        if closable {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close = icon(ui, "close", &format!("Close {title}")).clicked();
            });
        }
    });
    ui.add_space(4.0);
    close
}

/// A one-line text field, `width` points wide (`TextEdit::singleline`), with `hint` while empty.
pub fn text_field(ui: &mut egui::Ui, v: &mut String, hint: &str, width: f32) -> egui::Response {
    let name = if hint.is_empty() { "Text".to_string() } else { hint.to_string() };
    let before = v.clone();
    let mut r = ui
        .allocate_ui(egui::vec2(width, 0.0), |ui| {
            let mut f = craft_ui::text::TextField::new(name, Bind::bound(v));
            if !hint.is_empty() {
                f = f.placeholder(hint.to_string());
            }
            f.show(ui).response
        })
        .inner;
    if *v != before {
        r.mark_changed();
    }
    r
}
