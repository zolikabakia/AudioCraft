//! AudioCraft's Effects Rack recreated on craft-ui, as close to the original as craft allows: the
//! standard controls are craft components (tab strip, segmented switch, preset box, icon
//! buttons, slider, text), coloured by an "AudioCraft Dark" craft theme with AudioCraft's
//! colours and corners; the parts craft has no component for (power symbols, knobs, level
//! meters, the dB scale) are app components painted with egui, as craft's customisation ladder
//! allows (step 5).

use craft_behavior::{IconId, keyed};
use craft_ui::buttons::IconButton;
use craft_ui::choice::Segmented;
use craft_ui::contract::{Bind, Entry, Show as _, ShowCollection as _};
use craft_ui::display::Text;
use craft_ui::pickers::Select;
use craft_ui::tabs::{Tab, TabKind, TabStrip};
use craft_ui::value_drag::Slider;
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use std::borrow::Cow;

const DIM: Color32 = Color32::from_rgb(145, 145, 145);
const TEXT: Color32 = Color32::from_rgb(232, 232, 232);
const BLUE: Color32 = Color32::from_rgb(78, 168, 255);
const ROW: Color32 = Color32::from_rgb(27, 27, 27);
const NUM_BG: Color32 = Color32::from_rgb(36, 36, 36);
const POWER_ON: Color32 = Color32::from_rgb(43, 145, 112);

pub struct RackState {
    pub preset: u32,
    pub scope: u32,
    pub mix: f64,
}

const TABS: [(u32, &str); 4] = [(0, "Media Browser"), (1, "Effects Rack"), (2, "Markers"), (3, "Properties")];

/// The power symbol AudioCraft draws: a ring open at the top with a bar through the gap.
fn power(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    let st = Stroke::new(1.4, col);
    let n = 24;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + 0.75 + (std::f32::consts::TAU - 1.5) * i as f32 / n as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(egui::Shape::line(pts, st));
    p.line_segment([c - vec2(0.0, r + 1.0), c - vec2(0.0, 1.0)], st);
}

/// A knob: a dark disc with a light ring and a pointer at `v` (0..1 of its travel).
fn knob(p: &egui::Painter, c: Pos2, r: f32, v: f32) {
    p.circle_filled(c, r, Color32::from_rgb(40, 40, 40));
    p.circle_stroke(c, r, Stroke::new(1.5, Color32::from_rgb(200, 200, 200)));
    let a = (-225.0 + 270.0 * v.clamp(0.0, 1.0)).to_radians();
    p.line_segment([c, c + vec2(a.cos(), a.sin()) * (r - 2.0)], Stroke::new(2.0, TEXT));
}

/// A row of fixed height drawn by `paint` in the panel's width.
fn painted_row(ui: &mut Ui, h: f32, paint: impl FnOnce(&egui::Painter, Rect)) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    paint(ui.painter(), rect);
    rect
}

pub fn effects_rack(ui: &mut Ui, st: &mut RackState) {
    ui.spacing_mut().item_spacing.y = 4.0;
    egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| body(ui, st));
}

fn body(ui: &mut Ui, st: &mut RackState) {
    // the panel group's tabs, Effects Rack shown
    let source = keyed(&TABS, |t| t.0).with_text(|t| Cow::Borrowed(t.1));
    let _ = TabStrip::new("Panels").kind(TabKind::Ribbon).shown(1u32).show_items(ui, &source, &mut |key, _| {
        Tab::new(TABS.iter().find(|t| t.0 == *key).map(|t| t.1).unwrap_or(""))
    });
    // Clip Effects / Track Effects
    let scopes = [Entry::new(0u32, "Clip Effects"), Entry::new(1, "Track Effects")];
    ui.vertical_centered(|ui| {
        Segmented::new("Effects of", Bind::bound(&mut st.scope), &scopes).show(ui);
    });
    // Presets: [(Default)] [save] [trash]
    let presets = [Entry::new(0u32, "(Default)"), Entry::new(1, "Vocal Chain"), Entry::new(2, "Master Polish")];
    ui.horizontal(|ui| {
        ui.colored_label(DIM, "Presets:");
        ui.add_space(4.0);
        Select::new("Presets", Bind::bound(&mut st.preset), &presets).show(ui);
        IconButton::new(IconId::new("save")).show(ui);
        IconButton::new(IconId::new("trash")).show(ui);
    });
    Text::new("Track: Track 1").show(ui);
    // the slots: number, power, the effect's name, the arrow that opens the effect list
    for i in 1..=7 {
        let row = painted_row(ui, 30.0, |p, r| {
            p.rect_filled(r.shrink2(vec2(0.0, 1.0)), 0.0, ROW);
            let num = Rect::from_min_size(r.min + vec2(4.0, 4.0), vec2(22.0, 22.0));
            p.rect_filled(num, 2.0, NUM_BG);
            p.text(num.center(), Align2::CENTER_CENTER, i.to_string(), FontId::proportional(13.0), TEXT);
            let pw = Rect::from_min_size(r.min + vec2(30.0, 4.0), vec2(22.0, 22.0));
            p.rect_filled(pw, 2.0, NUM_BG);
            power(p, pw.center(), 6.0, Color32::from_rgb(200, 200, 200));
        });
        let arrow = Rect::from_min_size(pos2(row.max.x - 30.0, row.min.y + 3.0), vec2(26.0, 24.0));
        ui.put(arrow, |ui: &mut Ui| IconButton::new(IconId::new("play")).show(ui).response);
    }
    ui.add_space(6.0);
    // Input / Output: label, knob, value, meter
    for label in ["Input:", "Output:"] {
        painted_row(ui, 30.0, |p, r| {
            p.text(pos2(r.min.x + 62.0, r.center().y), Align2::RIGHT_CENTER, label, FontId::proportional(14.0), DIM);
            knob(p, pos2(r.min.x + 84.0, r.center().y), 11.0, 0.5);
            p.text(pos2(r.min.x + 108.0, r.center().y), Align2::LEFT_CENTER, "+0", FontId::proportional(14.0), BLUE);
            let m = Rect::from_min_max(pos2(r.min.x + 145.0, r.center().y - 8.0), pos2(r.max.x - 6.0, r.center().y + 8.0));
            p.rect_filled(m, 0.0, Color32::from_rgb(12, 12, 12));
            p.rect_stroke(m, 0.0, Stroke::new(1.0, Color32::from_rgb(48, 48, 48)), egui::StrokeKind::Inside);
        });
    }
    // the dB scale under the meters
    painted_row(ui, 18.0, |p, r| {
        let (x0, x1) = (r.min.x + 145.0, r.max.x - 6.0);
        p.text(pos2(x0 - 18.0, r.center().y), Align2::LEFT_CENTER, "dB", FontId::proportional(9.5), DIM);
        for (k, db) in [-54, -48, -42, -36, -30, -24, -18, -12, -6, 0].iter().enumerate() {
            let x = x0 + 8.0 + (x1 - x0 - 12.0) * k as f32 / 9.0;
            p.text(pos2(x, r.center().y), Align2::CENTER_CENTER, db.to_string(), FontId::proportional(9.5), DIM);
        }
    });
    // Mix: Dry [slider] Wet 100 %
    ui.horizontal(|ui| {
        ui.add_space(20.0);
        ui.colored_label(DIM, "Mix:");
        ui.add_space(8.0);
        ui.colored_label(DIM, "Dry");
        ui.add_sized(vec2(140.0, 22.0), |ui: &mut Ui| Slider::new(Bind::bound(&mut st.mix), 0.0..=100.0).show(ui).response);
        ui.colored_label(DIM, "Wet");
        ui.colored_label(BLUE, format!("{:.0} %", st.mix));
    });
    // the rack's footer: power (on), list, routing, the pre-render bolt
    painted_row(ui, 30.0, |p, r| {
        let at = |k: f32| Rect::from_min_size(pos2(r.min.x + 8.0 + k * 31.0, r.min.y + 4.0), vec2(24.0, 22.0));
        p.rect_filled(at(0.0), 4.0, POWER_ON);
        power(p, at(0.0).center(), 6.0, Color32::WHITE);
        p.rect_filled(at(1.0), 4.0, Color32::from_rgb(32, 78, 130));
        for y in [-4.0, 0.0, 4.0] {
            let c = at(1.0).center() + vec2(0.0, y);
            p.circle_filled(c - vec2(5.0, 0.0), 1.2, TEXT);
            p.line_segment([c - vec2(2.5, 0.0), c + vec2(6.0, 0.0)], Stroke::new(1.4, TEXT));
        }
        p.rect_filled(at(2.0), 4.0, Color32::from_rgb(40, 40, 40));
        let c = at(2.0).center();
        p.line_segment([c - vec2(6.0, 0.0), c + vec2(4.0, 0.0)], Stroke::new(1.4, DIM));
        p.line_segment([c + vec2(5.0, -5.0), c + vec2(5.0, 5.0)], Stroke::new(1.4, DIM));
        p.rect_filled(at(3.0), 4.0, Color32::from_rgb(32, 78, 130));
        let c = at(3.0).center();
        let bolt = vec![c + vec2(2.0, -7.0), c + vec2(-3.0, 1.0), c + vec2(1.0, 1.0), c + vec2(-2.0, 7.0), c + vec2(3.0, -1.0), c + vec2(-1.0, -1.0)];
        p.add(egui::Shape::convex_polygon(bolt, TEXT, Stroke::NONE));
    });
}

/// The rack is drawn at the width AudioCraft gives its panel column.
pub const ROOM: Vec2 = Vec2::new(330.0, 520.0);
