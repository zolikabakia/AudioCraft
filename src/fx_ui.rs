//! The shared visual language of the effect windows: instrument knobs, framed control banks and
//! the small response/transfer graphs drawn by the effect editors. This module only maps values
//! and paints them; all audio state stays in `Effect` and `EffectSlot`.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, pos2, vec2};

/// A graph panel's background, its plot area and its grid lines (the effect windows and the
/// Vocal Tract tab).
#[allow(non_snake_case)]
pub(crate) fn PANEL() -> Color32 {
    crate::theme::gray(29)
}
#[allow(non_snake_case)]
pub(crate) fn PLOT() -> Color32 {
    crate::theme::gray(16)
}
#[allow(non_snake_case)]
pub(crate) fn GRID() -> Color32 {
    crate::theme::gray(48)
}
#[allow(non_snake_case)]
fn GRID_MAJOR() -> Color32 {
    crate::theme::gray(72)
}
/// Scale labels and captions beside an effect's controls.
#[allow(non_snake_case)]
pub(crate) fn LABEL() -> Color32 {
    crate::theme::gray(150)
}
#[allow(non_snake_case)]
fn KNOB() -> Color32 {
    crate::theme::gray(70)
}
/// A knob's arc: the theme's value blue, softer (ISSUES.md #318).
fn arc_col() -> Color32 {
    crate::theme::lerp_color(crate::theme::info(), crate::theme::gray(160), 0.25)
}
/// Values: the theme's value blue (ISSUES.md #318).
pub fn value_col() -> Color32 {
    crate::theme::info()
}
/// The curve colour: the theme's value blue, a little deeper (ISSUES.md #318).
pub(crate) fn curve_col() -> Color32 {
    crate::theme::lerp_color(crate::theme::info(), Color32::from_rgb(70, 40, 255), 0.35)
}

/// Map a value onto 0..1, optionally on a logarithmic scale. Degenerate ranges return 0 instead
/// of panicking, so a bad saved preset can never take the window down.
pub fn normalize(v: f32, lo: f32, hi: f32, log: bool) -> f32 {
    if !v.is_finite() || !lo.is_finite() || !hi.is_finite() || hi <= lo {
        return 0.0;
    }
    let t = if log && lo > 0.0 && hi > 0.0 {
        (v.max(lo).min(hi).ln() - lo.ln()) / (hi.ln() - lo.ln()).max(1e-9)
    } else {
        (v - lo) / (hi - lo)
    };
    t.clamp(0.0, 1.0)
}

/// The inverse of `normalize`, with the same guard against crossed bounds.
pub fn denormalize(t: f32, lo: f32, hi: f32, log: bool) -> f32 {
    if !lo.is_finite() || !hi.is_finite() || hi <= lo {
        return lo;
    }
    let t = t.clamp(0.0, 1.0);
    if log && lo > 0.0 && hi > 0.0 {
        (lo.ln() + t * (hi.ln() - lo.ln())).exp()
    } else {
        lo + t * (hi - lo)
    }
}

/// The blue numeric readout used under knobs and beside sliders.
pub fn format_value(v: f32, suffix: &str) -> String {
    if !v.is_finite() {
        return format!("--{suffix}");
    }
    if v.abs() >= 1000.0 {
        format!("{:.2}k{suffix}", v / 1000.0)
    } else if v.fract().abs() < 0.01 {
        format!("{v:.0}{suffix}")
    } else if v.abs() < 10.0 {
        format!("{v:.2}{suffix}")
    } else {
        format!("{v:.1}{suffix}")
    }
}

/// Evenly spaced dB axis labels ("-60", "-48" ... "0") for response graphs.
pub fn db_ticks(lo: f32, hi: f32, step: f32) -> Vec<(f32, String)> {
    let mut out = Vec::new();
    if !lo.is_finite() || !hi.is_finite() || hi <= lo || !step.is_finite() || step <= 0.0 {
        return out;
    }
    let mut v = lo;
    while v <= hi + step * 1e-3 {
        out.push((v, format!("{v:.0}")));
        v += step;
    }
    out
}

/// A round control like the ones in Audition's effect windows. Drag up/down to change, hold Shift
/// for fine steps, double-click to go back to `default`. Returns true if the value changed.
#[allow(clippy::too_many_arguments)] // a knob's range, unit, scale and default
pub fn knob(
    ui: &mut egui::Ui,
    label: &str,
    v: &mut f32,
    lo: f32,
    hi: f32,
    suffix: &str,
    log: bool,
    default: f32,
) -> bool {
    // as wide as its label needs (a long one ran into the next knob's), at least 66
    let label_w = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(10.0), LABEL()).size().x;
    // tall enough that the value and the name under the dial never touch
    let size = vec2((label_w + 8.0).max(66.0), 82.0);
    // a craft group box's measuring run only takes the room: registering the knob there too
    // (at another place when the row measured differently) made egui warn of a widget used twice
    if !ui.is_visible() {
        ui.allocate_space(size);
        return false;
    }
    let (r, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let mut changed = false;
    if resp.dragged() {
        let dy = ui.input(|i| i.pointer.delta().y);
        let fine = ui.input(|i| i.modifiers.shift);
        let span = if fine { 900.0 } else { 180.0 };
        // from the value the knob set itself: a setting kept in whole steps swallowed each
        // small step of a slow drag (see `cw::drag_from`)
        let base = crate::cw::drag_from(ui, &resp, *v);
        let nv = denormalize(normalize(base, lo, hi, log) - dy / span, lo, hi, log);
        if nv.is_finite() {
            crate::cw::drag_set(ui, &resp, nv);
            if (nv - *v).abs() > 1e-6 {
                *v = nv;
                changed = true;
            }
        }
    }
    if resp.double_clicked() {
        let d = default.max(lo).min(hi);
        if d.is_finite() && (d - *v).abs() > 1e-6 {
            *v = d;
            changed = true;
        }
    }
    let p = ui.painter();
    let c = pos2(r.center().x, r.top() + 27.0);
    let radius = 21.0;
    let t = normalize(*v, lo, hi, log);
    let arc = |upto: f32, rad: f32| -> Vec<Pos2> {
        (0..=28)
            .map(|i| {
                let a = (135.0 + upto * 270.0 * i as f32 / 28.0).to_radians();
                c + vec2(a.cos() * rad, a.sin() * rad)
            })
            .collect()
    };
    p.add(egui::Shape::line(
        arc(1.0, radius),
        Stroke::new(3.0, crate::theme::gray(46)),
    ));
    if t > 0.0 {
        p.add(egui::Shape::line(arc(t, radius), Stroke::new(3.0, arc_col())));
    }
    p.circle_filled(c, radius - 5.0, KNOB());
    p.circle_stroke(c, radius - 5.0, Stroke::new(1.0, crate::theme::gray(104)));
    let a = (135.0 + t * 270.0).to_radians();
    let dir = vec2(a.cos(), a.sin());
    p.line_segment(
        [c + dir * 6.0, c + dir * (radius - 7.0)],
        Stroke::new(2.0, crate::theme::gray(235)),
    );
    p.text(
        pos2(c.x, r.bottom() - 21.0),
        Align2::CENTER_CENTER,
        format_value(*v, suffix),
        FontId::proportional(11.0),
        value_col(),
    );
    p.text(
        pos2(c.x, r.bottom() - 3.0),
        Align2::CENTER_BOTTOM,
        label,
        FontId::proportional(10.0),
        LABEL(),
    );
    resp.on_hover_text(format!(
        "{label}: {}   drag to adjust, Shift for fine, double-click to reset",
        format_value(*v, suffix)
    ));
    changed
}

/// Lets a bank end in a bool, a widget response, or a nested layout that returns either.
pub trait FxChanged {
    fn fx_changed(self) -> bool;
}
impl FxChanged for bool {
    fn fx_changed(self) -> bool {
        self
    }
}
impl FxChanged for egui::Response {
    fn fx_changed(self) -> bool {
        self.changed()
    }
}
impl<R: FxChanged> FxChanged for egui::InnerResponse<R> {
    fn fx_changed(self) -> bool {
        self.inner.fx_changed()
    }
}
impl FxChanged for () {
    fn fx_changed(self) -> bool {
        false
    }
}

/// A framed group of knobs (or other controls), with the small caption Audition puts at the top
/// of each section. Returns whether any control inside changed.
pub fn bank<R: FxChanged>(
    ui: &mut egui::Ui,
    title: &str,
    mut add: impl FnMut(&mut egui::Ui) -> R,
) -> bool {
    use craft_ui::contract::ShowContainer as _;
    ui.add_space(4.0);
    // the guidelines' group box; it runs its body twice a pass (a measuring run, then the real
    // one), and the measuring run's controls are inert, so the changes add up once
    let mut changed = false;
    craft_ui::sections::GroupBox::new(title.to_owned(), None).show(ui, |ui, _| {
        changed |= add(ui).fx_changed();
    });
    changed
}

/// A muted note in an effect editor.
pub fn note(ui: &mut egui::Ui, t: impl Into<String>) {
    use craft_ui::contract::{Show as _};
    let t: String = t.into();
    craft_ui::display::Text::new(t.clone())
        .sample(t)
        .role(craft_ui::style::TypeRole::Caption)
        .shade(craft_ui::display::Shade::Muted)
        .show(ui);
}

/// A row label in an effect editor's grid (Scale:, Key: ...).
pub fn label(ui: &mut egui::Ui, t: impl Into<String>) {
    use craft_ui::contract::{Show as _};
    let t: String = t.into();
    craft_ui::display::Text::new(t.clone()).sample(t).shade(craft_ui::display::Shade::Muted).show(ui);
}

/// A craft select over an effect parameter; true when the choice changed.
pub fn pick<T: Clone + PartialEq + Send + Sync + 'static>(
    ui: &mut egui::Ui,
    label: &str,
    v: &mut T,
    entries: Vec<craft_ui::contract::Entry<T>>,
) -> bool {
    use craft_ui::contract::{Bind, Props as _, Show as _};
    let before = v.clone();
    craft_ui::pickers::Select::new(label.to_owned(), Bind::bound(&mut *v), &entries)
        .sizing(craft_ui::contract::Sizing::Content)
        .show(ui);
    *v != before
}

/// `pick` over `names`, the choice being its index (`v`); true when it changed.
pub fn pick_index(ui: &mut egui::Ui, label: &str, v: &mut u8, names: &[&str]) -> bool {
    pick(ui, label, v, names.iter().enumerate().map(|(i, n)| craft_ui::contract::Entry::new(i as u8, n.to_string())).collect())
}

/// A craft segmented choice over an effect parameter; true when the choice changed.
pub fn choice<T: Clone + PartialEq + Send + Sync + 'static>(ui: &mut egui::Ui, label: &str, v: &mut T, options: &[(T, &str)]) -> bool {
    use craft_ui::contract::{Bind, Entry, Show as _};
    let before = v.clone();
    let entries: Vec<Entry<T>> = options.iter().map(|(k, n)| Entry::new(k.clone(), n.to_string())).collect();
    craft_ui::choice::Segmented::new(label.to_owned(), Bind::bound(&mut *v), &entries).show(ui);
    *v != before
}

/// A number an effect parameter holds (counts, orders, hertz).
pub trait FxNumber: Copy + PartialEq {
    fn to_f64(self) -> f64;
    fn from_f64(v: f64) -> Self;
}

impl FxNumber for u32 {
    fn to_f64(self) -> f64 {
        self as f64
    }
    fn from_f64(v: f64) -> Self {
        v.round().max(0.0) as u32
    }
}

impl FxNumber for f32 {
    fn to_f64(self) -> f64 {
        self as f64
    }
    fn from_f64(v: f64) -> Self {
        v as f32
    }
}

/// A craft number field over a parameter, held to `lo..=hi` and stepped by `step`; true when it
/// changed.
pub fn number<T: FxNumber>(ui: &mut egui::Ui, label: &str, v: &mut T, lo: f64, hi: f64, step: f64, unit: &str) -> bool {
    use craft_ui::contract::{Bind, Props as _, Show as _};
    let before = *v;
    // a scrub holds whatever the setting makes of the value (see `cw::held`)
    let key = egui::Id::unique(("ac_fx_number", label, ui.next_auto_id()));
    let (n, ()) = crate::cw::held_opt(ui, key, v.to_f64(), |ui, n| {
        let mut f = craft_ui::text::NumberField::new(label.to_owned(), Bind::bound(n))
            .range(lo..=hi)
            .step(step)
            .sizing(craft_ui::contract::Sizing::Content);
        let unit = unit.trim();
        if !unit.is_empty() {
            f = f.unit(unit.to_owned());
        }
        let done = f.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
    });
    if let Some(x) = n {
        *v = T::from_f64(snap_number(x, lo, hi, step));
    }
    *v != before
}

/// A typed number kept in `lo..=hi`, on its steps when `step` is above 1 (an order of 2, 4, 6
/// ...). Snapped first and limited after: limited first, it could round past `hi` (lo 2, hi 9,
/// step 2 and 9 typed stored 10; REVIEW item 266).
pub(crate) fn snap_number(x: f64, lo: f64, hi: f64, step: f64) -> f64 {
    let x = if step > 1.0 { lo + ((x - lo) / step).round() * step } else { x };
    crate::audio::fit(x, lo, hi)
}

/// A labelled craft slider (with its number field) over a count, stepped by `step`.
pub fn count_slider(ui: &mut egui::Ui, label: &str, v: &mut u32, lo: u32, hi: u32, step: u32) -> bool {
    use craft_ui::contract::{Bind, Show as _};
    let before = *v;
    // a drag holds whatever the count makes of the value (see `cw::held`)
    let key = egui::Id::unique(("ac_count_slider", label, ui.next_auto_id()));
    let (x, moved, ()) = crate::cw::held(ui, key, *v as f64, |ui, x| {
        ui.horizontal(|ui| {
            crate::fx_ui::label(ui, label);
            ui.allocate_ui_with_layout(vec2(200.0, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let r = craft_ui::form::SliderField::new(label.to_owned(), Bind::bound(&mut *x), lo as f64..=hi as f64)
                    .layout(craft_ui::form::SliderFieldLayout::Inline)
                    .step(step.max(1) as f64)
                    .show(ui);
                crate::cw::leave_on_enter(ui, &r.response);
            });
        });
    });
    if moved {
        let s = step.max(1) as f64;
        let snapped = lo as f64 + ((x - lo as f64) / s).round() * s;
        *v = crate::audio::fit(snapped, lo as f64, hi as f64) as u32;
    }
    *v != before
}

/// A graph axis's ticks (place, label) as `graph` takes them.
pub(crate) fn ticks(pts: &[(f32, &str)]) -> Vec<(f32, String)> {
    pts.iter().map(|(v, l)| (*v, (*l).to_string())).collect()
}

/// Ticks for one second along a graph.
pub(crate) const SECONDS: &[(f32, &str)] = &[(0.0, "0"), (0.25, "0.25"), (0.5, "0.5"), (0.75, "0.75"), (1.0, "1 s")];
/// Ticks for 0 to 1.
pub(crate) const UNIT: &[(f32, &str)] = &[(0.0, "0"), (0.5, "0.5"), (1.0, "1")];
/// Ticks for -1 to 1.
pub(crate) const BIPOLAR: &[(f32, &str)] = &[(-1.0, "-1"), (0.0, "0"), (1.0, "1")];
/// Ticks for -1 to 1 in halves.
pub(crate) const SIGNED_HALVES: &[(f32, &str)] = &[(-1.0, "-1"), (-0.5, "-0.5"), (0.0, "0"), (0.5, "0.5"), (1.0, "1")];

/// A modulation effect's graph: one second of its `hz` sine (Chorus, Flanger, Phaser).
pub(crate) fn lfo_graph(ui: &mut egui::Ui, hz: f32) {
    graph(ui, 120.0, 0.0, 1.0, -1.0, 1.0, |x| (x * hz * std::f32::consts::TAU).sin(), &ticks(SECONDS), &ticks(BIPOLAR), &[], false);
}

/// A graph on a dark grid: `curve(x)` is the plotted line, `ticks` are axis labels and `markers`
/// are named vertical guides (threshold, crossover, delay time ...). `unity` draws y = x when
/// both axes are decibels.
#[allow(clippy::too_many_arguments)]
pub fn graph(
    ui: &mut egui::Ui,
    height: f32,
    x_min: f32,
    x_max: f32,
    y_min: f32,
    y_max: f32,
    curve: impl Fn(f32) -> f32,
    x_ticks: &[(f32, String)],
    y_ticks: &[(f32, String)],
    markers: &[(f32, String, Color32)],
    unity: bool,
) {
    let w = ui.available_width().clamp(240.0, 760.0);
    let (outer, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let r = Rect::from_min_max(outer.min + vec2(8.0, 8.0), outer.max - vec2(40.0, 19.0));
    if r.width() <= 1.0 || r.height() <= 1.0 || x_max <= x_min || y_max <= y_min {
        return;
    }
    let x_of = |x: f32| r.left() + ((x - x_min) / (x_max - x_min)).clamp(0.0, 1.0) * r.width();
    let y_of = |y: f32| r.bottom() - ((y - y_min) / (y_max - y_min)).clamp(0.0, 1.0) * r.height();
    let p = ui.painter_at(outer);
    p.rect_filled(outer, 0.0, PANEL());
    p.rect_filled(r, 0.0, PLOT());
    // the tick numbers: the first and last always, the others where they fit (on a short
    // graph every 8 dB from -40 to +24 they ran into each other)
    let tick_font = FontId::proportional(9.5);
    let xg: Vec<_> = x_ticks.iter().map(|(_, t)| p.layout_no_wrap(t.clone(), tick_font.clone(), LABEL())).collect();
    let xs: Vec<(f32, f32, bool)> = x_ticks.iter().zip(&xg).enumerate().map(|(i, ((x, _), g))| (x_of(*x), g.size().x, i == 0 || i + 1 == x_ticks.len())).collect();
    for (((x, _), g), show) in x_ticks.iter().zip(xg).zip(crate::equi::fit_labels(&xs, 3.0)) {
        let x = x_of(*x);
        p.line_segment(
            [pos2(x, r.top()), pos2(x, r.bottom())],
            Stroke::new(1.0, GRID()),
        );
        if show {
            p.galley(pos2(x - g.size().x / 2.0, r.bottom() + 3.0), g, LABEL());
        }
    }
    let yg: Vec<_> = y_ticks.iter().map(|(_, t)| p.layout_no_wrap(t.clone(), tick_font.clone(), LABEL())).collect();
    let ys: Vec<(f32, f32, bool)> = y_ticks.iter().zip(&yg).enumerate().map(|(i, ((y, _), g))| (y_of(*y), g.size().y, i == 0 || i + 1 == y_ticks.len())).collect();
    for (((y, _), g), show) in y_ticks.iter().zip(yg).zip(crate::equi::fit_labels(&ys, 1.0)) {
        let y = y_of(*y);
        p.line_segment(
            [pos2(r.left(), y), pos2(r.right(), y)],
            Stroke::new(1.0, GRID()),
        );
        p.line_segment(
            [pos2(r.right(), y), pos2(r.right() + 4.0, y)],
            Stroke::new(1.0, GRID_MAJOR()),
        );
        if show {
            p.galley(pos2(r.right() + 7.0, y - g.size().y / 2.0), g, LABEL());
        }
    }
    if unity {
        let line: Vec<Pos2> = (0..=64)
            .map(|i| {
                let x = x_min + (x_max - x_min) * i as f32 / 64.0;
                pos2(x_of(x), y_of(x))
            })
            .collect();
        p.add(egui::Shape::line(
            line,
            Stroke::new(1.0, crate::theme::gray(86)),
        ));
    }
    // the guides' names: right of the line (left of it near the right edge, where the axis
    // numbers are), a line lower when one would meet another (equal thresholds put them all on
    // one spot)
    let mut placed: Vec<Rect> = vec![];
    for (x, text, col) in markers {
        let x = x_of(*x);
        p.line_segment(
            [pos2(x, r.top()), pos2(x, r.bottom())],
            Stroke::new(1.0, *col),
        );
        let g = p.layout_no_wrap(text.clone(), FontId::proportional(9.5), *col);
        let w = g.size().x;
        let left = if x + 3.0 + w > r.right() - 2.0 { x - 3.0 - w } else { x + 3.0 };
        // never past the plot's edges; on a plot narrower than the name the left edge wins
        // (ISSUES #477)
        let left = left.min(r.right() - 2.0 - w).max(r.left() + 2.0);
        let mut at = Rect::from_min_size(pos2(left, r.top() + 2.0), g.size());
        while placed.iter().any(|q| q.expand(1.0).intersects(at)) && at.bottom() + g.size().y < r.bottom() {
            at = at.translate(vec2(0.0, g.size().y + 1.0));
        }
        placed.push(at);
        p.galley(at.min, g, *col);
    }
    let n = (r.width().max(2.0) as usize).min(2048);
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let x = x_min + (x_max - x_min) * i as f32 / n as f32;
        let y = curve(x);
        if y.is_finite() {
            pts.push(pos2(x_of(x), y_of(y)));
        }
    }
    p.add(egui::Shape::line(pts, Stroke::new(2.0, curve_col())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knob_value_mapping_round_trips() {
        for (lo, hi, log) in [
            (-60.0f32, 24.0f32, false),
            (20.0, 20000.0, true),
            (1.0, 20.0, false),
        ] {
            for t in [0.0, 0.25, 0.5, 0.9, 1.0] {
                let v = denormalize(t, lo, hi, log);
                assert!(
                    (normalize(v, lo, hi, log) - t).abs() < 0.002,
                    "{lo}..{hi} log={log} t={t}"
                );
            }
        }
    }

    #[test]
    fn degenerate_ranges_do_not_panic() {
        assert_eq!(normalize(5.0, 10.0, 0.0, true), 0.0);
        assert_eq!(denormalize(0.5, 10.0, 0.0, true), 10.0);
        assert!(db_ticks(10.0, 0.0, 6.0).is_empty());
    }
}
