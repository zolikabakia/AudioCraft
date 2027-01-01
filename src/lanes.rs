//! The open automation lane under a track: its header (Show Envelopes, Select, the keyframe
//! tools) and which envelope it edits. Besides Volume and Pan a lane can show and automate Mute,
//! the effects rack's Input, Output, Mix and Power, the Track EQ's settings and every setting of
//! every effect in the track's rack (each effect has its own submenu, like the original).

use crate::curves::{self, Handles, Interp};
use crate::dsp::Effect;
use crate::keys::{EnvTarget, VKind};
use crate::session::{AutoParam, LaneLook, TRACK_LANES, Track};
use crate::theme;
use egui::{Color32, Rect, Sense, Stroke, pos2, vec2};

/// Envelope colours of the extra parameters (volume is yellow, pan blue).
pub fn param_color(i: usize) -> Color32 {
    const C: [Color32; 6] = [
        Color32::from_rgb(120, 220, 130),
        Color32::from_rgb(230, 130, 230),
        Color32::from_rgb(110, 215, 230),
        Color32::from_rgb(245, 150, 80),
        Color32::from_rgb(200, 200, 255),
        Color32::from_rgb(255, 120, 120),
    ];
    C[i % C.len()]
}

pub fn kind_of(p: &AutoParam, look: &LaneLook) -> VKind {
    VKind::Lin {
        min: look.min,
        max: look.max.max(look.min + 1e-3),
        binary: p.binary(),
    }
}

/// Why a lane can't be applied to the track's sound (ISSUES #802: such a lane was skipped
/// without a word): its effect slot is empty, holds another effect than the lane was drawn for,
/// or the effect has no such setting. None for a lane that applies.
pub fn lane_problem(tr: &Track, p: &AutoParam) -> Option<&'static str> {
    match p.key.as_str() {
        "mute" | "rack.in" | "rack.out" | "rack.mix" | "rack.power" => None,
        k => {
            if k.starts_with("eq.") {
                return tr.setting(k).is_none().then_some("the Track EQ has no such setting");
            }
            let Some((slot, path)) = crate::session::fx_place(k) else {
                return Some("unknown setting");
            };
            let Some(s) = tr.rack.get(slot) else {
                return Some("its effect was removed");
            };
            if s.effect.name() != p.fx_name {
                return Some("its slot holds another effect");
            }
            if s.effect.setting(path).is_none() {
                return Some("setting not found");
            }
            None
        }
    }
}

/// What the lane picker says about a lane, its `lane_problem` and its name, kept between frames:
/// worked out again only when the session changed (its `revision`) or what the answer depends on did
/// (the lane, its effect's name, the rack's instances). The picker asked every frame for each lane,
/// walking the effect's settings each time (ISSUES #813, #1005). Interface thread only.
fn lane_said(tr: &Track, p: &AutoParam, revision: u64) -> (Option<&'static str>, String) {
    use std::hash::{Hash, Hasher};
    type Said = (Option<&'static str>, String);
    thread_local! {
        static KEPT: std::cell::RefCell<std::collections::HashMap<u64, Said>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (revision, tr.id, &p.key, &p.fx_name, &p.label, p.env.is_empty()).hash(&mut h);
    for s in &tr.rack {
        (s.uid, s.effect.name()).hash(&mut h);
    }
    let key = h.finish();
    if let Some(v) = KEPT.with(|k| k.borrow().get(&key).cloned()) {
        return v;
    }
    let v = (lane_problem(tr, p), tr.lane_look(p).label);
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        // old sessions' answers go now and then (a handful of lanes per track at a time)
        if k.len() > 4096 {
            k.clear();
        }
        k.insert(key, v.clone());
    });
    v
}

/// Every lane with keyframes in the session that can't be applied, as "Track: Lane (why)"
/// (ISSUES #802; tracks whose automation is off are left out: none of their lanes play).
pub fn session_lane_problems(s: &crate::session::Session) -> Vec<String> {
    let mut out = vec![];
    for t in s.tracks.iter().filter(|t| t.io.automation != 0) {
        for p in t.auto.params.iter().filter(|p| !p.env.is_empty()) {
            if let Some(why) = lane_problem(t, p) {
                out.push(format!("{}: {} ({why})", t.name, p.label));
            }
        }
    }
    out
}

/// The parameter's value at time `t` (its automation as it plays, or its fixed value). None: nobody knows
/// it, as its plug-in is missing.
pub fn param_now(tr: &Track, p: &AutoParam, t: f64) -> Option<f32> {
    if !p.env.is_empty() {
        return Some(crate::audio::fit(curves::eval(&p.env, &p.hs, t, p.min, false), p.min, p.max));
    }
    tr.lane_look(p).value
}

/// The envelope the lane edits (Select): its keyframe target.
pub fn edited_target(tr: &Track) -> EnvTarget {
    match tr.auto.param {
        1 => EnvTarget::TrackPan(tr.id),
        2 => match tr.auto.params.iter().position(|p| p.key == tr.auto.sel) {
            Some(i) => EnvTarget::TrackParam(tr.id, i as u32),
            None => EnvTarget::TrackVol(tr.id),
        },
        _ => EnvTarget::TrackVol(tr.id),
    }
}

/// The edited envelope's target and its value scale, which for a lane without keyframes takes a look
/// at its effect's settings.
pub fn edited(tr: &Track) -> (EnvTarget, VKind) {
    let target = edited_target(tr);
    let kind = match target {
        EnvTarget::TrackPan(_) => VKind::Pan,
        EnvTarget::TrackParam(_, i) => {
            let p = &tr.auto.params[i as usize];
            kind_of(p, &tr.lane_look(p))
        }
        _ => VKind::Vol,
    };
    (target, kind)
}

fn edited_env(tr: &Track) -> (&Vec<(f64, f32)>, &Vec<Handles>) {
    match edited_target(tr) {
        EnvTarget::TrackPan(_) => (&tr.auto.pan_env, &tr.auto.pan_h),
        EnvTarget::TrackParam(_, i) => {
            let p = &tr.auto.params[i as usize];
            (&p.env, &p.hs)
        }
        _ => (&tr.vol_env, &tr.auto.vol_h),
    }
}

fn edited_env_mut(tr: &mut Track) -> (&mut Vec<(f64, f32)>, &mut Vec<Handles>) {
    match edited_target(tr) {
        EnvTarget::TrackPan(_) => (&mut tr.auto.pan_env, &mut tr.auto.pan_h),
        EnvTarget::TrackParam(_, i) => {
            let p = &mut tr.auto.params[i as usize];
            (&mut p.env, &mut p.hs)
        }
        _ => (&mut tr.vol_env, &mut tr.auto.vol_h),
    }
}

/// The edited envelope's value at `t`, without keyframes that of its setting (`param_now`).
pub fn edited_now(tr: &Track, t: f64) -> Option<f32> {
    Some(match edited_target(tr) {
        EnvTarget::TrackPan(_) => {
            if tr.auto.pan_env.is_empty() {
                tr.pan
            } else {
                curves::eval(&tr.auto.pan_env, &tr.auto.pan_h, t, 0.0, false)
            }
        }
        EnvTarget::TrackParam(_, i) => return param_now(tr, &tr.auto.params[i as usize], t),
        _ => curves::eval(&tr.vol_env, &tr.auto.vol_h, t, 0.0, false),
    })
}

/// Whether `edited_now` has a value, without a look at all of the effect's settings: asked every frame.
fn edited_known(tr: &Track) -> bool {
    let EnvTarget::TrackParam(_, i) = edited_target(tr) else { return true };
    let p = &tr.auto.params[i as usize];
    p.env.is_empty().then(|| crate::session::fx_place(&p.key)).flatten().is_none_or(|(slot, path)| tr.rack.get(slot).is_some_and(|s| s.effect.name() == p.fx_name && s.effect.knows(path)))
}

/// Add a keyframe to the edited envelope (on/off parameters hold their value), whose lane reaches as
/// far as its setting from then on. Returns its index: others may have come before it, so the keyframe to
/// select is this one (ISSUES #1030).
pub fn add_key(tr: &mut Track, t: f64, v: f32) -> usize {
    let mut i = add_dragged_key(tr, t, v);
    settle_edited(tr, Some(&mut i));
    i
}

/// `add_key` for a keyframe still held by the mouse: on a lane with keyframes the scale would change
/// under the pointer, so `settle_edited` follows once it is let go.
pub fn add_dragged_key(tr: &mut Track, t: f64, v: f32) -> usize {
    if edited_env(tr).0.is_empty() {
        settle_edited(tr, None);
    }
    let binary = matches!(edited_target(tr), EnvTarget::TrackParam(_, i) if tr.auto.params[i as usize].binary());
    let (e, h) = edited_env_mut(tr);
    let i = curves::insert_key(e, h, t, v);
    if binary {
        curves::set_interp(e, h, i, Interp::Hold);
    }
    i
}

/// The edited envelope gets its first keyframe, or just got the one at `new`: `Track::settle_lane`, for a
/// parameter's lane. It may put keyframes before that one: `new` follows.
pub fn settle_edited(tr: &mut Track, new: Option<&mut usize>) {
    if let EnvTarget::TrackParam(_, i) = edited_target(tr) {
        tr.settle_lane(i as usize, &[], &[], new);
    }
}

/// One Show Envelopes entry for an extra parameter: tick to show (and edit) it.
fn param_item(
    ui: &mut egui::Ui,
    tr: &mut Track,
    key: &str,
    label: &str,
) -> bool {
    let cur = tr.auto.params.iter().find(|p| p.key == key);
    let shown = cur.map(|p| p.shown).unwrap_or(false);
    let automated = cur.map(|p| !p.env.is_empty()).unwrap_or(false);
    let mut v = shown;
    let text = match cur.filter(|p| !p.env.is_empty()) {
        // (under its own name: a Bit Crusher's may be of the old rate in Hz; ISSUES #974)
        Some(p) => format!("{}  \u{25c6}", p.label),
        None => label.to_string(),
    };
    let r = crate::cw::checkbox(ui, &mut v, text);
    let r = if automated {
        r.on_hover_text("Has automation keyframes")
    } else {
        r
    };
    if r.changed()
        && let Some(i) = tr.lane_for(key)
    {
        tr.auto.params[i].shown = v;
        if v {
            tr.auto.param = 2;
            tr.auto.sel = key.to_string();
        } else if tr.auto.param == 2 && tr.auto.sel == key {
            tr.auto.param = 0;
            tr.auto.show_vol = true;
        }
        return true;
    }
    false
}

/// The Show Envelopes menu: Volume, Mute, Pan, Track EQ, the rack's Input / Output / Mix /
/// Power, then one submenu per effect in the track's rack with its settings.
pub fn show_envelopes_menu(ui: &mut egui::Ui, tr: &mut Track) -> bool {
    let mut touched = false;
    let toggle_main =
        |ui: &mut egui::Ui, on: &mut bool, label: &str| crate::cmenu::toggle(ui, on, label).changed();
    if toggle_main(ui, &mut tr.auto.show_vol, "Volume") {
        if !tr.auto.show_vol && tr.auto.param == 0 {
            tr.auto.param = if tr.auto.show_pan { 1 } else { 0 };
        } else if tr.auto.show_vol {
            tr.auto.param = 0;
        }
        touched = true;
    }
    touched |= param_item(ui, tr, "mute", "Mute");
    if toggle_main(ui, &mut tr.auto.show_pan, "Pan") {
        if tr.auto.show_pan {
            tr.auto.param = 1;
        } else if tr.auto.param == 1 {
            tr.auto.param = 0;
        }
        touched = true;
    }
    let eq = Effect::ParametricEq {
        bands: tr.eq.clone(),
        master_db: tr.eq_master,
    };
    crate::cmenu::submenu(ui, "Track EQ", |ui| {
        if !tr.eq_on {
            crate::cw::text_as(ui, "The Track EQ is off: its automation plays once it is on.", crate::cw::Look::new().caption().muted());
        }
        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| {
                for (path, label, ..) in eq.auto_params() {
                    touched |= param_item(ui, tr, &format!("eq.{path}"), &format!("Track EQ: {label}"));
                }
            });
    });
    crate::cmenu::sep(ui);
    for (key, label, ..) in TRACK_LANES.iter().filter(|l| l.0 != "mute") {
        touched |= param_item(ui, tr, key, label);
    }
    // (parameter path, name, value, low, high)
    type Params = Vec<(String, String, f32, f32, f32)>;
    let effects: Vec<(usize, String, Params, bool)> = tr
        .rack
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                i,
                s.effect.name().to_string(),
                s.effect.auto_params(),
                s.effect.glides_when_automated(),
            )
        })
        .collect();
    if !effects.is_empty() {
        crate::cmenu::sep(ui);
    }
    for (slot, name, params, glides) in effects {
        crate::cmenu::submenu(ui, &name, |ui| {
            if !glides && !params.is_empty() {
                crate::cw::text_as(
                    ui,
                    "\u{26a0} This effect restarts on every automated change: its sound (tails, smoothing) resets while the value moves. Fine for steps, not for slow sweeps.",
                    crate::cw::Look::new().caption().tone(craft_theme::variant::Tone::Warn),
                );
                crate::cmenu::sep(ui);
            }
            if params.is_empty() {
                crate::cw::text_as(ui, "No settings to automate", crate::cw::Look::new().caption().muted());
            }
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .show(ui, |ui| {
                    for (path, label, ..) in params.iter() {
                        touched |= param_item(ui, tr, &format!("fx.{slot}.{path}"), &format!("{name}: {label}"));
                    }
                });
        });
    }
    touched
}

/// Select: which shown envelope the lane edits.
pub fn select_combo(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    tr: &mut Track,
    revision: u64,
) -> bool {
    let mut touched = false;
    let cur = match tr.auto.param {
        1 => "Pan".to_string(),
        2 => tr
            .auto
            .params
            .iter()
            .find(|p| p.key == tr.auto.sel)
            .map(|p| lane_said(tr, p, revision))
            .map(|(problem, label)| if problem.is_some() { format!("\u{26a0} {label}") } else { label })
            .unwrap_or_else(|| "Volume".into()),
        _ => "Volume".to_string(),
    };
    // each lane's picker keeps its own identity (two lanes can show the same choice)
    ui.push_id(id, |ui| crate::cmenu::combo(ui, 110.0, (cur).to_string(), |ui| {
            if crate::cmenu::radio(ui, true, tr.auto.param == 0, "Volume", "").clicked() {
                tr.auto.param = 0;
                tr.auto.show_vol = true;
                touched = true;
            }
            if crate::cmenu::radio(ui, true, tr.auto.param == 1, "Pan", "").clicked() {
                tr.auto.param = 1;
                tr.auto.show_pan = true;
                touched = true;
            }
            // a lane that can't be applied says why (ISSUES #802)
            let shown: Vec<(String, String)> = tr
                .auto
                .params
                .iter()
                .filter(|p| p.shown)
                .map(|p| match lane_said(tr, p, revision) {
                    (Some(why), label) => (p.key.clone(), format!("\u{26a0} {label} ({why}: not applied)")),
                    (None, label) => (p.key.clone(), label),
                })
                .collect();
            if !shown.is_empty() {
                crate::cmenu::sep(ui);
            }
            for (k, l) in shown {
                if crate::cmenu::radio(ui, true, tr.auto.param == 2 && tr.auto.sel == k, &l, "")
                    .clicked()
                {
                    tr.auto.param = 2;
                    tr.auto.sel = k;
                    touched = true;
                }
            }
         }));
    touched
}

/// The small tools at the bottom of an open automation lane's header.
#[derive(Clone, Copy, PartialEq)]
pub enum LaneGlyph {
    Lock,
    Eraser,
    Prev,
    Add,
    Next,
}

/// A lane tool button; greyed out (and not clickable) when it can't do anything.
pub fn lane_tool(
    ui: &mut egui::Ui,
    g: LaneGlyph,
    on: bool,
    enabled: bool,
    tip: &str,
) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(
        vec2(16.0, 16.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let col = if !enabled {
        crate::theme::gray(70)
    } else if on {
        theme::accent()
    } else if resp.hovered() {
        Color32::WHITE
    } else {
        theme::text_dim()
    };
    let p = ui.painter();
    let c = r.center();
    let st = Stroke::new(1.3, col);
    match g {
        LaneGlyph::Lock => {
            let body = Rect::from_center_size(c + vec2(0.0, 3.0), vec2(10.0, 7.0));
            p.rect_stroke(body, 0.0, st, egui::StrokeKind::Middle);
            let pts: Vec<egui::Pos2> = (0..=12)
                .map(|k| {
                    let a = std::f32::consts::PI * k as f32 / 12.0;
                    pos2(
                        c.x - 3.0 * a.cos() + if on { 0.0 } else { 2.0 },
                        c.y - 1.0 + if on { 0.0 } else { -2.0 } - 4.0 * a.sin(),
                    )
                })
                .collect();
            p.add(egui::Shape::line(pts, st));
            p.circle_filled(body.center(), 1.0, col);
        }
        LaneGlyph::Eraser => {
            let pts = vec![
                pos2(c.x - 6.0, c.y + 2.0),
                pos2(c.x - 1.0, c.y - 4.0),
                pos2(c.x + 6.0, c.y + 1.0),
                pos2(c.x + 2.0, c.y + 6.0),
                pos2(c.x - 3.0, c.y + 6.0),
            ];
            p.add(egui::Shape::closed_line(pts, st));
            p.line_segment([pos2(c.x - 3.5, c.y - 1.0), pos2(c.x + 3.5, c.y + 4.0)], st);
        }
        LaneGlyph::Prev => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    pos2(c.x + 3.0, c.y - 5.0),
                    pos2(c.x + 3.0, c.y + 5.0),
                    pos2(c.x - 4.0, c.y),
                ],
                col,
                Stroke::NONE,
            ));
        }
        LaneGlyph::Next => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    pos2(c.x - 3.0, c.y - 5.0),
                    pos2(c.x + 4.0, c.y),
                    pos2(c.x - 3.0, c.y + 5.0),
                ],
                col,
                Stroke::NONE,
            ));
        }
        LaneGlyph::Add => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    pos2(c.x, c.y - 4.5),
                    pos2(c.x + 4.5, c.y),
                    pos2(c.x, c.y + 4.5),
                    pos2(c.x - 4.5, c.y),
                ],
                col,
                Stroke::NONE,
            ));
        }
    }
    resp.on_hover_text(tip)
}

/// The lane tools' states this frame: which keyframe Prev/Next jump to and whether the others
/// can act. Tools that can't act are greyed out (unpressable): Clear without keyframes,
/// Previous/Next without a keyframe that way, Add with a keyframe at the playhead or while the
/// lane is protected.
#[derive(Clone, Copy, Debug, Default)]
pub struct LaneToolStates {
    /// A keyframe sits at the playhead.
    pub on_key: bool,
    /// The edited envelope has keyframes.
    pub has_keys: bool,
    /// A keyframe before the playhead; Prev can jump there.
    pub prev: Option<f64>,
    /// A keyframe after the playhead; Next can jump there.
    pub next: Option<f64>,
    /// The lane is protected: the editing tools are greyed out.
    pub locked: bool,
    /// The value a new keyframe takes is known.
    pub known: bool,
}

impl LaneToolStates {
    /// Add can act: nothing at the playhead, its value is known and the lane is not protected.
    pub fn add_enabled(&self) -> bool {
        !self.locked && !self.on_key && self.known
    }
    /// Clear can act: there is something to clear and the lane is not protected.
    pub fn clear_enabled(&self) -> bool {
        self.has_keys && !self.locked
    }
}

/// The lane tools' states, as a pure read of the track, so tests can check the greyed ones.
pub fn lane_tool_states(tr: &Track, cursor: &f64) -> LaneToolStates {
    let times: Vec<f64> = edited_env(tr).0.iter().map(|k| k.0).collect();
    LaneToolStates {
        on_key: times.iter().any(|t| (*t - *cursor).abs() < 1e-6),
        has_keys: !times.is_empty(),
        prev: times
            .iter()
            .copied()
            .filter(|t| *t < *cursor - 1e-6)
            .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.max(t)))),
        next: times
            .iter()
            .copied()
            .filter(|t| *t > *cursor + 1e-6)
            .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.min(t)))),
        locked: tr.auto.lock,
        known: edited_known(tr),
    }
}

/// The lane's tools: protect, clear, previous / add / next keyframe. Tools that can't act are
/// greyed out: Clear without keyframes, Previous/Next without a keyframe that way, editing tools
/// while the lane is protected. Returns (changed, History label, the keyframe added).
pub fn lane_tools(
    ui: &mut egui::Ui,
    tr: &mut Track,
    cursor: &mut f64,
) -> (bool, Option<&'static str>, Option<(EnvTarget, usize)>) {
    let mut touched = false;
    let (mut hist, mut added) = (None, None);
    let st = lane_tool_states(tr, cursor);
    let tip_lock = if st.locked {
        "Keyframes are protected (click to allow editing)"
    } else {
        "Protect this lane's keyframes from edits"
    };
    if lane_tool(ui, LaneGlyph::Lock, tr.auto.lock, true, tip_lock).clicked() {
        tr.auto.lock = !st.locked;
        touched = true;
    }
    if lane_tool(
        ui,
        LaneGlyph::Eraser,
        false,
        st.clear_enabled(),
        "Clear all keyframes of the selected parameter",
    )
    .clicked()
    {
        let (e, h) = edited_env_mut(tr);
        e.clear();
        h.clear();
        touched = true;
        hist = Some("Clear Automation Keyframes");
    }
    ui.add_space(4.0);
    if lane_tool(
        ui,
        LaneGlyph::Prev,
        false,
        st.prev.is_some(),
        "Previous keyframe",
    )
    .clicked()
        && let Some(t) = st.prev {
            *cursor = t;
        }
    let tip_add = if st.on_key {
        "There is a keyframe at the playhead"
    } else if !st.known {
        "The setting's value is not known: its effect is missing"
    } else {
        "Add a keyframe at the playhead"
    };
    if lane_tool(ui, LaneGlyph::Add, st.on_key, st.add_enabled(), tip_add).clicked()
        && let Some(v) = edited_now(tr, *cursor)
    {
        added = Some((edited_target(tr), add_key(tr, *cursor, v)));
        touched = true;
        hist = Some("Add Automation Keyframe");
    }
    if lane_tool(
        ui,
        LaneGlyph::Next,
        false,
        st.next.is_some(),
        "Next keyframe",
    )
    .clicked()
        && let Some(t) = st.next {
            *cursor = t;
        }
    (touched, hist, added)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;

    #[test]
    fn extra_parameters_are_edited_and_hold_when_binary() {
        let mut s = Session::new("t", 48000, 1);
        let tr = &mut s.tracks[0];
        let i = tr.auto.param_mut("mute", "Mute", "", 0.0, 1.0);
        tr.auto.params[i].shown = true;
        tr.auto.param = 2;
        tr.auto.sel = "mute".into();
        assert!(matches!(edited(tr).0, EnvTarget::TrackParam(_, 0)));
        add_key(tr, 1.0, 1.0);
        add_key(tr, 2.0, 0.0);
        assert!(
            tr.auto.params[0].hs[0].hold,
            "mute keyframes hold their value"
        );
        assert_eq!(edited_now(tr, 1.5), Some(1.0));
        // a missing selection falls back to Volume
        tr.auto.sel = "nope".into();
        assert!(matches!(edited(tr).0, EnvTarget::TrackVol(_)));
    }

    #[test]
    fn lane_tools_are_greyed_when_keyframes_are_present_and_absent() {
        let mut s = Session::new("t", 48000, 1);
        let tr = &mut s.tracks[0];
        // No keyframes anywhere: the greyed tools cannot act.
        let st = lane_tool_states(tr, &0.0);
        assert!(!st.on_key && !st.has_keys && st.prev.is_none() && st.next.is_none());
        assert!(st.add_enabled() && !st.clear_enabled());
        // Keyframes at 0 and 2: at the playhead Add is greyed ("one is present");
        // away from them the neighbours and Clear are enabled.
        let (e, h) = edited_env_mut(tr);
        curves::insert_key(e, h, 0.0, 0.0);
        curves::insert_key(e, h, 2.0, 1.0);
        let st = lane_tool_states(tr, &0.0);
        assert!(st.on_key && st.has_keys && st.clear_enabled() && !st.add_enabled());
        let st = lane_tool_states(tr, &1.0);
        assert!(!st.on_key && st.prev.is_some() && st.next.is_some() && st.add_enabled());
        let st = lane_tool_states(tr, &2.5);
        assert!(st.prev.is_some() && st.next.is_none());
        // A protected lane: every editing tool is greyed.
        tr.auto.lock = true;
        let st = lane_tool_states(tr, &1.0);
        assert!(!st.add_enabled() && !st.clear_enabled());
    }

    #[test]
    fn shown_effect_params_are_edited_and_automatable() {
        use crate::dsp::{Effect, EffectSlot};
        let mut s = Session::new("t", 48000, 1);
        let tr = &mut s.tracks[0];
        tr.rack
            .push(EffectSlot::new(Effect::Amplify { gain_db: 6.0 }));
        // The effect's setting is ticked in Show Envelopes: it becomes the edited envelope.
        let i = tr
            .auto
            .param_mut("fx.0.gain_db", "Amplify: Gain (dB)", "Amplify", -40.0, 24.0);
        tr.auto.params[i].shown = true;
        tr.auto.param = 2;
        tr.auto.sel = "fx.0.gain_db".into();
        assert!(matches!(edited(tr).0, EnvTarget::TrackParam(id, k) if id == tr.id && k == 0));
        // The static setting when nothing is automated.
        assert!((param_now(tr, &tr.auto.params[0], 0.0).unwrap() - 6.0).abs() < 1e-4);
        // With keyframes the automated value is used (the playback carries them; see tests_auto).
        tr.auto.params[0].env = vec![(0.0, 0.0), (1.0, -20.0)];
        tr.auto.params[0].hs = vec![Handles::default(), Handles::default()];
        assert!((param_now(tr, &tr.auto.params[0], 1.0).unwrap() + 20.0).abs() < 1e-3);
    }
}
