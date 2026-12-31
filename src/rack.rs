//! Effects Rack panel (file, Track Effects and Clip Effects) and the floating Rack Effect windows.

use crate::app::{App, Mode};
use crate::audio;
use crate::dsp::{self, Effect, EffectSlot, FilterKind};
use crate::plugins::{self, PluginEntry};
use crate::theme::{self, Icon, icon_button};
use egui::{Color32, Sense, Stroke, pos2, vec2};

/// Which rack is being edited.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RackTarget {
    File(u64),
    Track(usize),
    Clip(u64),
}

/// Slots the rack always shows (like the original's sixteen); it grows past them as effects are
/// added, always keeping one empty slot to add another, up to `MAX_SLOTS`.
pub const SLOTS: usize = 16;
/// The most effects one rack holds.
pub const MAX_SLOTS: usize = 64;

/// How many slot rows a rack holding `n` effects shows.
pub fn rows_for(n: usize) -> usize {
    (n + 1).clamp(SLOTS, MAX_SLOTS)
}

/// The effect menu is a large, separate click target: dragging starts only outside this area.
const EFFECT_ARROW_WIDTH: f32 = 32.0;
/// Height of an effect slot row (compact, like the original's rack list).
const RACK_ROW_H: f32 = 22.0;
const EFFECT_ARROW_GAP: f32 = 6.0;

/// The part of an effect row that selects or drags it. The arrow's area is deliberately excluded
/// so hovering or pressing the arrow never starts a drag or shows the drag cursor.
pub(crate) fn effect_row_drag_rect(row: egui::Rect) -> egui::Rect {
    let right = (row.right() - EFFECT_ARROW_WIDTH - EFFECT_ARROW_GAP).max(row.left());
    egui::Rect::from_min_max(row.min, egui::pos2(right, row.bottom()))
}

/// Where a dragged effect lands: the gap before the first filled row whose middle is below
/// `y` (`rows.len()` = after the last one).
pub fn drop_index(rows: &[egui::Rect], y: f32) -> usize {
    rows.iter()
        .position(|r| y < r.center().y)
        .unwrap_or(rows.len())
}

/// Move the effect at `from` into the gap `to` (0..=len). Returns its new slot, or `None` when
/// nothing moves (dropped back where it was, or out of range).
pub fn move_slot<T>(slots: &mut Vec<T>, from: usize, to: usize) -> Option<usize> {
    if from >= slots.len() || to > slots.len() {
        return None;
    }
    let dest = if to > from { to - 1 } else { to };
    if dest == from {
        return None;
    }
    let s = slots.remove(from);
    slots.insert(dest, s);
    Some(dest)
}

/// What an effect's lanes need of the effect that takes them over by place: the same effect, a
/// plug-in by its id (a VST3 and a CLAP build share a display name, ISSUES #610).
pub fn lane_kind(e: &Effect) -> String {
    match e {
        Effect::Plugin { id, .. } => format!("plugin {id}"),
        _ => e.name().to_string(),
    }
}

/// What the Rack Effect window offers `effect` under Presets: its default (`default_of`) and the
/// person's saved presets of the same kind (`lane_kind`: a plug-in by its id), never another
/// effect's of the same name (ISSUES #703, #729).
pub fn presets_for(effect: &Effect, saved: &[(String, String, Effect)]) -> (Option<Effect>, Vec<(String, Effect)>) {
    let kind = lane_kind(effect);
    let mine = saved.iter().filter(|(_, _, fx)| lane_kind(fx) == kind).map(|(_, n, fx)| (n.clone(), fx.clone())).collect();
    (default_of(effect), mine)
}

/// The defaults of the effect `e` is: a built-in effect's, or a built-in or CraftLibs plug-in's
/// (its parameters at their defaults). None for a hosted plug-in (CLAP, VST3).
pub fn default_of(e: &Effect) -> Option<Effect> {
    match e {
        Effect::Plugin { id, name, .. } => crate::plugins::info(id).map(|i| Effect::Plugin {
            id: id.clone(),
            name: name.clone(),
            params: i.params.iter().map(|p| (p.id.to_string(), p.default)).collect(),
            state: None,
        }),
        _ => Effect::all_defaults().into_iter().find(|d| lane_kind(d) == lane_kind(e)),
    }
}

/// Where the lanes of old slot `k` go when a rack's effects change (`old`/`new`: the slots'
/// instance ids, `*_kinds`: their `lane_kind`): to the same instance wherever it moved; failing
/// that, by place, only when the rack kept its length, the old effect is gone, the effect now in
/// slot `k` is a new one and of the same kind. Without the "new one" check, [A, B] set to
/// [B, C] gave A's lanes to B as well (ISSUES #610; the kind check is #419's).
pub fn lane_target(old: &[u64], new: &[u64], old_kinds: &[String], new_kinds: &[String], k: usize) -> Option<usize> {
    let u = old.get(k)?;
    new.iter().position(|n| n == u).or_else(|| {
        let fresh = new.get(k).is_some_and(|n| !old.contains(n));
        (old.len() == new.len() && !new.contains(u) && fresh && old_kinds.get(k) == new_kinds.get(k)).then_some(k)
    })
}

/// The picked slots after the effect at `from` moved to `dest` (as `move_slot` does): each pick
/// follows its effect, so Delete after a reorder removes what was picked (ISSUES #532).
pub fn picks_after_move(picked: &mut [usize], from: usize, dest: usize) {
    for p in picked.iter_mut() {
        *p = if *p == from {
            dest
        } else if from < dest && *p > from && *p <= dest {
            *p - 1
        } else if dest < from && *p >= dest && *p < from {
            *p + 1
        } else {
            *p
        };
    }
}

/// A Rack Effect window (target, slot) after the effect at `from` of `t` moved to `dest`: it
/// follows its effect. It kept its slot number and edited whatever moved into it (ISSUES #707).
pub fn window_after_move<T: PartialEq + Copy>(w: Option<(T, usize)>, t: T, from: usize, dest: usize) -> Option<(T, usize)> {
    w.map(|(wt, i)| {
        if wt != t {
            return (wt, i);
        }
        let mut at = [i];
        picks_after_move(&mut at, from, dest);
        (wt, at[0])
    })
}

/// The picked slots after the effect at `gone` was removed: it leaves the pick and the ones
/// after it move up one (ISSUES #532).
pub fn picks_after_remove(picked: &mut Vec<usize>, gone: usize) {
    picked.retain(|p| *p != gone);
    for p in picked.iter_mut() {
        if *p > gone {
            *p -= 1;
        }
    }
}

/// A new preset's name: `base` and the lowest number from 1 that no existing name uses. Counting
/// the presets instead gave a deleted one's successor an existing name, and picking or deleting
/// it then hit both (ISSUES #533).
pub fn free_preset_name<'a>(base: &str, taken: impl Iterator<Item = &'a str>) -> String {
    let taken: std::collections::HashSet<&str> = taken.collect();
    (1..=taken.len() + 1)
        .map(|k| format!("{base} {k}"))
        .find(|n| !taken.contains(n.as_str()))
        .unwrap_or_else(|| format!("{base} {}", taken.len() + 1))
}

/// The rack still has a visible slot strip and input/output/mix section before a file or
/// track exists. It is read-only here: the same controls become live as soon as a target
/// is chosen. This mirrors the panel's shape in the supplied stills.
fn draw_empty_rack(ui: &mut egui::Ui) {
    // Drawn with exactly the live rack's sizes and shapes (row height, rounded number and power
    // boxes, the large painted arrow, the same scroll bar and bottom buttons), only greyed out,
    // so the panel never changes look when the first file or track arrives.
    craft_ui::display::Text::new("Track: Track 1")
        .role(craft_ui::style::TypeRole::BodyStrong)
        .shade(craft_ui::display::Shade::Muted)
        .show(ui);
    let below = 132.0 + 40.0;
    let rows_h = (ui.available_height() - below).clamp(3.0 * RACK_ROW_H, 16.0 * RACK_ROW_H + 2.0);
    egui::ScrollArea::vertical()
        .id_salt("rack_empty")
        .max_height(rows_h)
        .auto_shrink([false, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
        .show(ui, |ui| {
            for i in 0..SLOTS {
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), RACK_ROW_H), Sense::hover());
                let p = ui.painter().clone();
                p.rect_filled(
                    r,
                    0.0,
                    if i % 2 == 0 {
                        theme::own_or(crate::theme::gray(30), theme::track_lane_a())
                    } else {
                        theme::own_or(crate::theme::gray(34), theme::track_lane_b())
                    },
                );
                p.rect_filled(
                    egui::Rect::from_min_size(r.min, vec2(20.0, r.height()))
                        .shrink2(vec2(0.0, 1.0)),
                    crate::theme::ROUND as f32 - 2.0,
                    theme::own_or(crate::theme::gray(40), theme::control()),
                );
                p.text(
                    pos2(r.left() + 10.0, r.center().y),
                    egui::Align2::CENTER_CENTER,
                    format!("{}", i + 1),
                    egui::FontId::proportional(11.5),
                    theme::text_dim(),
                );
                let mut row = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(egui::Rect::from_min_max(
                            pos2(r.left() + 22.0, r.top()),
                            r.max,
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                row.add_enabled_ui(false, |row| {
                    power_toggle(row, false, "Open a file or add a track to use the rack")
                });
                // the same large triangle as the live rack's effect-menu arrow, dimmed
                let ar = egui::Rect::from_min_size(
                    pos2(r.right() - 2.0 - EFFECT_ARROW_WIDTH, r.top() + 1.0),
                    vec2(EFFECT_ARROW_WIDTH, RACK_ROW_H - 2.0),
                );
                paint_slot_arrow(&p, ar, SlotArrow::Disabled, false, false, false);
            }
        });
    ui.add_space(4.0);
    ui.add_enabled_ui(false, |ui| {
        for name in ["Input:", "Output:"] {
            ui.horizontal(|ui| {
                rack_label(ui, name);
                let mut v = 0.0f32;
                theme::knob(ui, &mut v, -24.0, 24.0, 20.0, "Gain");
                rack_value(ui, "+0".into(), 34.0);
                let (r, _) = ui.allocate_exact_size(
                    vec2((ui.available_width() - 6.0).max(20.0), 14.0),
                    Sense::hover(),
                );
                mini_meter(ui.painter(), r, [0.0, 0.0]);
            });
        }
        ui.horizontal(|ui| {
            ui.add_space(92.0);
            let (r, _) = ui.allocate_exact_size(
                vec2((ui.available_width() - 6.0).max(20.0), 12.0),
                Sense::hover(),
            );
            db_scale(ui.painter(), r);
        });
        let _ = mix_row(ui, 100.0, false);
        ui.separator();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            power_toggle(ui, true, "Open a file or add a track to use the rack");
            icon_toggle(
                ui,
                Icon::List,
                true,
                "Show or hide the Input, Output and Mix controls",
            );
            icon_toggle(ui, Icon::PostFader, true, "Pre- or post-fader");
            icon_toggle(ui, Icon::Lightning, false, "Pre-render the track's effects");
        });
    })
    .response
    .on_disabled_hover_text("Open a file or add a track to use the rack.");
}

const PRESETS: &[&str] = &[
    "(Default)",
    "Vocal Clean-Up",
    "Podcast Voice",
    "Telephone",
    "Warm Room",
    "Wide Echo",
    "Loudness Maximizer",
];

pub(crate) fn preset(name: &str) -> Vec<EffectSlot> {
    let s = EffectSlot::new;
    match name {
        "Vocal Clean-Up" => vec![
            s(Effect::Filter {
                kind: FilterKind::HighPass,
                freq: 90.0,
                q: 0.707,
                gain_db: 0.0,
            }),
            s(Effect::NoiseGate {
                threshold: -50.0,
                attack_ms: 2.0,
                release_ms: 150.0,
                floor_db: -30.0,
            }),
            s(Effect::Compressor {
                threshold: -20.0,
                ratio: 3.0,
                attack_ms: 8.0,
                release_ms: 120.0,
                makeup: 3.0,
            }),
        ],
        "Podcast Voice" => vec![
            s(Effect::ParametricEq {
                bands: crate::panels::eq_preset(0).unwrap_or_default(),
                master_db: 0.0,
            }),
            s(Effect::Compressor {
                threshold: -22.0,
                ratio: 3.0,
                attack_ms: 5.0,
                release_ms: 120.0,
                makeup: 4.0,
            }),
            s(Effect::HardLimiter {
                ceiling_db: -1.0,
                input_boost: 0.0,
                release_ms: 50.0,
            }),
        ],
        "Telephone" => vec![s(Effect::ParametricEq {
            bands: crate::panels::eq_preset(3).unwrap_or_default(),
            master_db: 0.0,
        })],
        "Warm Room" => vec![
            s(Effect::ParametricEq {
                bands: crate::panels::eq_preset(1).unwrap_or_default(),
                master_db: 0.0,
            }),
            s(Effect::Reverb { width: None,
                room: 0.45,
                damping: 0.6,
                mix: 0.2,
            }),
        ],
        "Wide Echo" => vec![
            s(Effect::Delay {
                time_ms: 380.0,
                feedback: 0.4,
                mix: 0.35,
            }),
            s(Effect::StereoExpander { width: 1.6 }),
        ],
        "Loudness Maximizer" => vec![
            s(Effect::Compressor {
                threshold: -18.0,
                ratio: 2.5,
                attack_ms: 10.0,
                release_ms: 150.0,
                makeup: 4.0,
            }),
            s(Effect::HardLimiter {
                ceiling_db: -0.3,
                input_boost: 6.0,
                release_ms: 60.0,
            }),
        ],
        _ => vec![],
    }
}

/// Small horizontal level meter (input/output of the rack).
fn mini_meter(p: &egui::Painter, r: egui::Rect, lv: [f32; 2]) {
    p.rect_filled(r, 0.0, crate::theme::gray(18));
    let h = r.height() / 2.0;
    for (i, l) in lv.iter().enumerate() {
        let d = audio::db(*l).max(-60.0);
        let w = ((d + 60.0) / 60.0).clamp(0.0, 1.0) * r.width();
        let rr = egui::Rect::from_min_size(
            pos2(r.left(), r.top() + i as f32 * h + 0.5),
            vec2(w, h - 1.0),
        );
        p.rect_filled(rr, 0.0, theme::meter_color(d));
    }
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0, crate::theme::gray(60)),
        egui::StrokeKind::Inside,
    );
}

impl App {
    /// The rack the panel is showing.
    /// A click on slot `i` of rack `t`: pick it alone, add or take it away (Ctrl), or pick the
    /// run from the slot picked before (Shift). Only filled slots are picked.
    pub fn pick_rack_slot(&mut self, t: RackTarget, i: usize, shift: bool, ctrl: bool, filled: usize) {
        let (rt, picked) = &mut self.extra.rack_picked;
        if *rt != Some(t) {
            *rt = Some(t);
            picked.clear();
        }
        if shift {
            let from = self.rack_selected.unwrap_or(i);
            let (a, b) = (from.min(i), from.max(i));
            if !ctrl {
                picked.clear();
            }
            for k in a..=b.min(filled.saturating_sub(1)) {
                if !picked.contains(&k) {
                    picked.push(k);
                }
            }
        } else if ctrl {
            if picked.is_empty()
                && let Some(cur) = self.rack_selected.filter(|c| *c != i && *c < filled) {
                    picked.push(cur);
                }
            match picked.iter().position(|p| *p == i) {
                Some(k) => {
                    picked.remove(k);
                }
                None if i < filled => picked.push(i),
                None => {}
            }
        } else {
            picked.clear();
            if i < filled {
                picked.push(i);
            }
        }
        picked.sort_unstable();
    }

    /// The effects picked in the shown rack (in rack order), or the selected one.
    fn picked_effects(&self, t: RackTarget) -> Vec<usize> {
        let mut v = match &self.extra.rack_picked {
            (Some(rt), p) if *rt == t && !p.is_empty() => p.clone(),
            _ => self.rack_selected.into_iter().collect(),
        };
        v.sort_unstable();
        v.dedup();
        v
    }

    /// How many effects are picked in the rack shown.
    pub fn picked_effects_count(&self, t: RackTarget) -> usize {
        self.picked_effects(t).len()
    }

    /// Ctrl+C in the Effects Rack: the picked effects, with all their settings, go to the effects
    /// clipboard. False when nothing is picked.
    pub fn copy_effects(&mut self) -> bool {
        let Some(t) = self.rack_target() else { return false };
        let Some((_, slots, _)) = self.rack_get(t) else { return false };
        let mut picked: Vec<crate::dsp::EffectSlot> = self.picked_effects(t).into_iter().filter_map(|i| slots.get(i).cloned()).collect();
        // what an open plug-in window holds goes with the copy (REVIEW item 244); the rack
        // itself is left as it is, so a Copy never marks the session changed (item 278)
        for s in picked.iter_mut() {
            if let Some(st) = self.editor_state(t, s.uid)
                && let crate::dsp::Effect::Plugin { state, .. } = &mut s.effect {
                    *state = Some(st);
                }
        }
        if picked.is_empty() {
            return false;
        }
        let n = picked.len();
        self.extra.fx_clipboard = picked;
        self.status = format!("Copied {n} effect{}", if n == 1 { "" } else { "s" });
        self.extra.copied_note = Some(format!("AudioCraft: {n} effect{} copied", if n == 1 { "" } else { "s" }));
        true
    }

    /// Ctrl+X in the Effects Rack: copy the picked effects, then take them out.
    pub fn cut_effects(&mut self) -> bool {
        if !self.copy_effects() {
            return false;
        }
        self.remove_picked_effects("Cut Effects")
    }

    /// Delete in the Effects Rack: take the picked effects out (one undoable step).
    pub fn remove_picked_effects(&mut self, label: &str) -> bool {
        let Some(t) = self.rack_target() else { return false };
        let Some((_, mut slots, _)) = self.rack_get(t) else { return false };
        let picked = self.picked_effects(t);
        let before = slots.len();
        for i in picked.iter().rev() {
            if *i < slots.len() {
                slots.remove(*i);
            }
        }
        if slots.len() == before {
            return false;
        }
        self.rack_window = None;
        self.rack_selected = None;
        self.extra.rack_picked = (None, Vec::new());
        self.rack_set(t, slots, Some(label));
        true
    }

    /// Ctrl+V in the Effects Rack: the copied effects go in at the picked slot (the first one
    /// there, the rest after it); the effects already there move down, none is replaced. With
    /// no slot picked they go after the last effect.
    pub fn paste_effects(&mut self) -> bool {
        if self.extra.fx_clipboard.is_empty() {
            return false;
        }
        // nowhere to paste: said, not silent (ISSUES #549)
        let nowhere = "Show a rack to paste the effects into: open a file, or select a track or a clip";
        let Some(t) = self.rack_target() else {
            self.status = nowhere.into();
            return false;
        };
        let Some((_, mut slots, _)) = self.rack_get(t) else {
            self.status = nowhere.into();
            return false;
        };
        let room = MAX_SLOTS.saturating_sub(slots.len());
        if room == 0 {
            self.status = format!("All {MAX_SLOTS} slots are in use. Remove an effect first.");
            return false;
        }
        let at = self.rack_selected.unwrap_or(slots.len()).min(slots.len());
        // pasted effects are new instances (an open editor never takes one for its own)
        let new: Vec<crate::dsp::EffectSlot> =
            self.extra.fx_clipboard.iter().take(room).map(|s| s.fresh_copy()).collect();
        let n = new.len();
        for (k, e) in new.into_iter().enumerate() {
            slots.insert(at + k, e);
        }
        self.rack_selected = Some(at);
        self.extra.rack_picked = (Some(t), (at..at + n).collect());
        self.rack_set(t, slots, Some(if n == 1 { "Paste Effect" } else { "Paste Effects" }));
        self.status = format!("Pasted {n} effect{}", if n == 1 { "" } else { "s" });
        true
    }

    pub fn rack_target(&self) -> Option<RackTarget> {
        match self.mode {
            Mode::Waveform => self.current.map(RackTarget::File),
            Mode::Multitrack => {
                let s = self.session.as_ref()?;
                if self.rack_clip_tab {
                    s.selected_clip.map(RackTarget::Clip)
                } else if s.master_selected {
                    Some(RackTarget::Track(crate::session::MASTER_INDEX))
                } else if s.tracks.is_empty() {
                    None
                } else {
                    Some(RackTarget::Track(s.selected_track.min(s.tracks.len() - 1)))
                }
            }
        }
    }

    /// A rack's slots, borrowed: what reads them every frame (open plug-in editors following
    /// their slot) copies nothing, plug-in states included (REVIEW items 133, 254).
    pub fn rack_slots(&self, t: RackTarget) -> Option<&[EffectSlot]> {
        match t {
            RackTarget::File(id) => self.file(id).map(|f| f.rack.as_slice()),
            RackTarget::Track(i) => {
                let s = self.session.as_ref()?;
                if i == crate::session::MASTER_INDEX {
                    return Some(s.master.rack.as_slice());
                }
                s.tracks.get(i).map(|tr| tr.rack.as_slice())
            }
            RackTarget::Clip(id) => {
                let s = self.session.as_ref()?;
                let (ti, ci) = s.find_clip(id)?;
                Some(s.tracks[ti].clips[ci].rack.as_slice())
            }
        }
    }

    /// A rack's label ("Track: Vocals"), without copying its slots.
    pub fn rack_label(&self, t: RackTarget) -> Option<String> {
        match t {
            RackTarget::File(id) => self.file(id).map(|f| format!("File: {}", f.name)),
            RackTarget::Track(i) => {
                let s = self.session.as_ref()?;
                if i == crate::session::MASTER_INDEX {
                    return Some("Track: Master".to_string());
                }
                s.tracks.get(i).map(|tr| format!("Track: {}", tr.name))
            }
            RackTarget::Clip(id) => {
                let s = self.session.as_ref()?;
                let (ti, ci) = s.find_clip(id)?;
                Some(format!("Clip: {}", s.tracks[ti].clips[ci].name))
            }
        }
    }

    /// (label, slots, sample rate) of a rack.
    pub fn rack_get(&self, t: RackTarget) -> Option<(String, Vec<EffectSlot>, u32)> {
        match t {
            RackTarget::File(id) => self
                .file(id)
                .map(|f| (format!("File: {}", f.name), f.rack.clone(), f.data.rate)),
            RackTarget::Track(i) => {
                let s = self.session.as_ref()?;
                if i == crate::session::MASTER_INDEX {
                    return Some(("Track: Master".to_string(), s.master.rack.clone(), s.rate));
                }
                s.tracks
                    .get(i)
                    .map(|tr| (format!("Track: {}", tr.name), tr.rack.clone(), s.rate))
            }
            RackTarget::Clip(id) => {
                let s = self.session.as_ref()?;
                let (ti, ci) = s.find_clip(id)?;
                let c = &s.tracks[ti].clips[ci];
                Some((format!("Clip: {}", c.name), c.rack.clone(), s.rate))
            }
        }
    }

    /// Store a rack's slots. `history` records an undo step (structure changes, not every drag).
    pub fn rack_set(&mut self, t: RackTarget, slots: Vec<EffectSlot>, history: Option<&str>) {
        match t {
            RackTarget::File(id) => {
                if let Some(f) = self.file_mut(id) {
                    f.rack = slots;
                }
            }
            RackTarget::Track(i) => {
                if let Some(s) = self.session.as_mut() {
                    if i == crate::session::MASTER_INDEX {
                        s.master.rack = slots;
                        s.touch();
                    } else if let Some(tr) = s.tracks.get_mut(i) {
                        // each effect's automation follows its effect (by instance) whatever
                        // moved it: a drag, Remove, Cut, Paste, a preset or an assistant; an
                        // effect gone takes its lanes along (REVIEW item 119)
                        let old: Vec<u64> = tr.rack.iter().map(|x| x.uid).collect();
                        let new: Vec<u64> = slots.iter().map(|x| x.uid).collect();
                        if old != new {
                            let old_kinds: Vec<String> = tr.rack.iter().map(|x| lane_kind(&x.effect)).collect();
                            let new_kinds: Vec<String> = slots.iter().map(|x| lane_kind(&x.effect)).collect();
                            tr.remap_fx_automation(|k| lane_target(&old, &new, &old_kinds, &new_kinds, k));
                        }
                        tr.rack = slots;
                        tr.refit_empty_lanes();
                        s.touch();
                    }
                }
                if let Some(h) = history {
                    self.session_push(h);
                }
            }
            RackTarget::Clip(id) => {
                if let Some(s) = self.session.as_mut() {
                    if let Some(c) = s.clip_mut(id) {
                        c.rack = slots;
                    }
                    s.touch();
                }
                if let Some(h) = history {
                    self.session_push(h);
                }
            }
        }
        // make the change audible right away (chains are rebuilt on this, the UI, thread)
        if self.mode == Mode::Multitrack {
            self.refresh_mix(true);
        }
    }

    /// Put an effect into the first free slot (or the given one) and open its window.
    pub fn rack_insert(&mut self, t: RackTarget, slot: Option<usize>, e: Effect) {
        let Some((_, mut slots, _)) = self.rack_get(t) else {
            return;
        };
        let name = e.name().to_string();
        // Preferences > Effects > Default mix of new effects
        let mut new_slot = EffectSlot::new(e);
        new_slot.mix = crate::prefs::fx_default_mix();
        let idx = match slot {
            Some(i) if i < slots.len() => {
                slots[i] = new_slot;
                i
            }
            _ => {
                if slots.len() >= MAX_SLOTS {
                    self.message(
                        "Effects Rack is full",
                        &format!("All {MAX_SLOTS} slots are in use. Remove an effect first."),
                    );
                    return;
                }
                slots.push(new_slot);
                slots.len() - 1
            }
        };
        self.rack_set(t, slots, Some("Add Effect"));
        self.rack_window = Some((t, idx));
        self.status = format!("{name} added to the Effects Rack");
    }

    /// Replace craft's effect in slot `i` with its Extra (1.6.0, `fxextra`): every setting
    /// carried over (the Extra-only ones the session kept, the rest at their 1.4.0 defaults), the
    /// same instance, so its automation lanes stay with it; one undo step. Err: why not.
    pub fn use_extra_version(&mut self, t: RackTarget, i: usize) -> Result<(), String> {
        let Some((_, mut slots, _)) = self.rack_get(t) else {
            return Err("Show a rack first.".into());
        };
        let slot = slots.get_mut(i).ok_or("That rack slot is empty.")?;
        let x = crate::fxextra::to_extra(&slot.effect).ok_or_else(|| format!("{} has no Classic version.", slot.effect.name()))?;
        let name = x.name().to_string();
        slot.effect = x;
        // its lanes follow it: a lane plays only while it names its slot's effect
        if let RackTarget::Track(ti) = t
            && let Some(tr) = self.session.as_mut().and_then(|s| s.tracks.get_mut(ti))
        {
            crate::fxextra::rename_slot_lanes(tr, i, &name);
        }
        self.rack_set(t, slots, Some(crate::fxextra::SWITCH));
        self.status = format!("Slot {} now plays {name}", i + 1);
        Ok(())
    }

    fn effect_menu(&mut self, ui: &mut egui::Ui, t: RackTarget, slot: Option<usize>) {
        // the rack's effect list, category by category, in the original's order
        const RACK_MENU: &[(&str, &[&str])] = &[
            (
                "Amplitude and Compression",
                &[
                    "Amplify",
                    "Channel Mixer",
                    "DeEsser",
                    "Dynamics",
                    "Dynamics Processing",
                    "Hard Limiter",
                    "Multiband Compressor",
                    "Single-band Compressor",
                    "Speech Volume Leveler",
                    "Tube-modeled Compressor",
                ],
            ),
            ("Delay and Echo", &["Analog Delay", "Delay", "Echo"]),
            (
                "Filter and EQ",
                &[
                    "FFT Filter",
                    "Graphic Equalizer (10 Bands)",
                    "Graphic Equalizer (20 Bands)",
                    "Graphic Equalizer (30 Bands)",
                    "Notch Filter",
                    "Parametric Equalizer",
                    "Scientific Filter",
                ],
            ),
            (
                "Modulation",
                &["Chorus", "Chorus/Flanger", "Flanger", "Phaser"],
            ),
            (
                "Noise Reduction / Restoration",
                &[
                    "DeNoise",
                    "Adaptive Noise Reduction",
                    "Automatic Click Remover",
                    "Automatic Phase Correction",
                    "DeHummer",
                    "DeReverb",
                ],
            ),
            (
                "Reverb",
                &[
                    "Convolution Reverb",
                    "Full Reverb",
                    "Reverb",
                    "Studio Reverb",
                    "Surround Reverb",
                ],
            ),
            (
                "Special",
                &[
                    "Distortion",
                    "Guitar Suite",
                    "Mastering",
                    "Loudness Meter",
                    "Loudness Radar Meter",
                    "Vocal Enhancer",
                ],
            ),
            (
                "Stereo Imagery",
                &[
                    "Center Channel Extractor",
                    "Graphic Phase Shifter",
                    "Stereo Expander",
                ],
            ),
            (
                "Time and Pitch",
                &["Automatic Pitch Correction", "Pitch Shifter"],
            ),
        ];
        for (cat, names) in RACK_MENU {
            crate::cmenu::submenu(ui, *cat, |ui| {
                // craft's effect, then its Extra right under it (1.6.0), with their notes
                for n in names.iter().flat_map(|n| std::iter::once(n.to_string()).chain(crate::fxextra::menu_extra(n))) {
                    match crate::menus::effect_named(&n) {
                        Some(e) => {
                            let tip = crate::fxextra::menu_note(&n).unwrap_or("");
                            if crate::cmenu::item(ui, true, &format!("{n}..."), "", tip).clicked() {
                                self.rack_insert(t, slot, e);
                                ui.close();
                            }
                        }
                        None => {
                            crate::cmenu::item(ui, false, &format!("{n}..."), "", "");
                        }
                    }
                }
            });
        }
        crate::cmenu::sep(ui);
        crate::cmenu::submenu(ui, "VST", |ui| {
            crate::cw::text_as(ui, "VST 2 plug-ins aren't hosted; use VST3 or CLAP.", crate::cw::Look::new().muted());
        });
        crate::cmenu::submenu(ui, "SoundCraft", |ui| {
            let list = plugins::builtin_list();
            let mut cats: Vec<&'static str> = list.iter().map(|e| e.category).collect();
            cats.dedup();
            cats.sort();
            cats.dedup();
            for cat in cats {
                crate::cmenu::submenu(ui, cat, |ui| {
                    for e in list.iter().filter(|e| e.category == cat) {
                        if crate::cmenu::item(ui, true, &e.name, "", "").clicked() {
                            self.rack_insert(t, slot, plugins::effect_for(e));
                            ui.close();
                        }
                    }
                });
            }
        });
        for fmt in ["VST3", "CLAP"] {
            crate::cmenu::submenu(ui, fmt, |ui| {
                if plugins::hosting_disabled() {
                    crate::cw::text_as(ui, "Plug-in scanning is turned off.", crate::cw::Look::new().muted());
                    return;
                }
                match &self.hosted {
                    None => {
                        if crate::cmenu::item(ui, true, "Scan for Plug-ins", "", "").clicked() {
                            self.hosted = Some(plugins::scan_hosted(false));
                        }
                    }
                    Some(list) => {
                        let list: Vec<PluginEntry> =
                            list.iter().filter(|e| e.format == fmt).cloned().collect();
                        if list.is_empty() {
                            crate::cw::text_as(ui, format!("No {fmt} effects found."), crate::cw::Look::new().muted());
                        }
                        for e in list {
                            let label = if e.vendor.is_empty() {
                                e.name.clone()
                            } else {
                                format!("{}  ({})", e.name, e.vendor)
                            };
                            if crate::cmenu::item(ui, true, &(label), "", "").clicked() {
                                let eff = plugins::effect_for(&e);
                                self.rack_insert(t, slot, eff);
                                ui.close();
                            }
                        }
                        crate::cmenu::sep(ui);
                        if crate::cmenu::item(ui, true, "Rescan", "", "").clicked() {
                            self.hosted = Some(plugins::scan_hosted(true));
                        }
                    }
                }
            });
        }
    }

    /// Apply the file's rack (with its input/output gain and mix) to the selection or entire file.
    /// Bake the file's rack into its audio. True when it did (then the rack is cleared by the
    /// caller); false when there was nothing to apply, and the rack must stay as it is (REVIEW
    /// item 238).
    pub fn apply_rack(&mut self, id: u64) -> bool {
        // what open plug-in windows hold is applied too (REVIEW item 279), read into the slots
        // applied, never written into any rack (item 286)
        let states = self.editor_states();
        let entire = self.rack_entire;
        let Some(f) = self.file(id) else { return false };
        // a rack switched off is heard as nothing: Apply bakes nothing in either (REVIEW item
        // 125); and only the slots that are on, as playback runs them
        if !f.rack_power {
            self.status = "The Effects Rack is switched off: nothing to apply".into();
            return false;
        }
        // a file still loading takes no edit: Apply made none but emptied the rack, with no
        // Undo to bring its effects back (ISSUES #835)
        if f.importing {
            self.status = "Wait until the file has loaded".into();
            return false;
        }
        let mut slots: Vec<EffectSlot> = f.rack.iter().filter(|s| s.enabled).cloned().collect();
        crate::plugdock::with_states(&mut slots, &states);
        let (gi, go, mix) = (
            audio::undb(f.rack_in_db),
            audio::undb(f.rack_out_db),
            f.rack_mix.clamp(0.0, 1.0),
        );
        let (a, b) = if entire {
            (0, f.data.frames())
        } else {
            f.range()
        };
        let enabled = f.enabled_ch.clone();
        let mut d = (*f.data).clone();
        // a selection starting past the end (a marker range) is empty, never a reversed slice
        // (REVIEW item 253)
        let (a, b) = d.span(a, b);
        let dry = d.slice(a, b);
        for c in d.ch.iter_mut() {
            for s in c[a..b].iter_mut() {
                *s *= gi;
            }
        }
        dsp::apply_chain(&mut d, a, b, &slots);
        for (ci, c) in d.ch.iter_mut().enumerate() {
            let on = enabled.get(ci).copied().unwrap_or(true);
            for (k, s) in c[a..b].iter_mut().enumerate() {
                let wet = *s * go;
                let dv = dry.ch[ci][k];
                *s = if on { dv * (1.0 - mix) + wet * mix } else { dv };
            }
        }
        if let Some(f) = self.file_mut(id) {
            // the rack changes only with the step that applied it: an edit refused for any
            // reason leaves the rack and its history as they were (ISSUES #835)
            if !f.push("Effects Rack", d) {
                self.status = "The file can't take an edit now: nothing was applied".into();
                return false;
            }
            // only what was applied leaves the rack: a bypassed slot was never applied (REVIEW 239)
            f.rack.retain(|s| !s.enabled);
            // the applied step holds the rack as Apply leaves it: the frame's catch-up saw the
            // rack differ from the step and made a second one, whose Undo brought the effect
            // back on audio it had already processed (ISSUES #829)
            if let Some(r) = f.rack_hist.get_mut(f.hist_pos) {
                *r = f.rack.clone();
            }
        }
        self.rack_window = None;
        self.status = "Effects Rack applied".into();
        true
    }

    /// What follows an effect of rack `t` dragged from slot `from` to `dest`: the selected slot,
    /// the picked effects (ISSUES #532) and an open Rack Effect window (#707) go with it.
    pub fn rack_slot_moved(&mut self, t: RackTarget, from: usize, dest: usize) {
        self.rack_selected = Some(dest);
        if self.extra.rack_picked.0 == Some(t) {
            picks_after_move(&mut self.extra.rack_picked.1, from, dest);
        }
        self.rack_window = window_after_move(self.rack_window, t, from, dest);
        self.rack_generic = window_after_move(self.rack_generic, t, from, dest);
    }

    /// Floating "Rack Effect" window for one slot.
    pub fn rack_windows(&mut self, ctx: &egui::Context) {
        // a VST3/CLAP effect opens its own editor (in the Plug-ins panel), not the sliders;
        // the sliders stay for plug-ins without an editor or when they are asked for
        if let Some((t, i)) = self.rack_window
            && self.rack_generic != Some((t, i)) && self.slot_is_hosted(t, i) {
                self.rack_window = None;
                if let Err(e) = self.plug_open(t, i) {
                    self.status =
                        format!("Plug-in window unavailable ({e}); showing its parameters");
                    self.rack_generic = Some((t, i));
                    self.rack_window = Some((t, i));
                }
            }
        let Some((t, i)) = self.rack_window else {
            self.rack_generic = None;
            return;
        };
        let Some((label, mut slots, rate)) = self.rack_get(t) else {
            self.rack_window = None;
            return;
        };
        if i >= slots.len() {
            self.rack_window = None;
            return;
        }
        let orig = slots[i].clone();
        let mut open = true;
        let mut want_editor = false;
        let mut want_extra = false;
        let title = format!("Rack Effect - {}", slots[i].effect.name());
        crate::cw::tool_window(ctx, &title, &format!("rack_effect_{i}"), &mut open, egui::vec2(560.0, 520.0), |ui| {
                let s = &mut slots[i];
                // presets of this effect: its defaults, the person's saved ones, or (Custom),
                // matched by kind (a plug-in by its id), not by name: a CraftLibs Phaser offered
                // the built-in Phaser's default and presets, and picking one replaced the effect
                // (ISSUES #703)
                let ename = s.effect.name().to_string();
                let (default, saved) = presets_for(&s.effect, &self.effect_presets);
                let current = if default.as_ref() == Some(&s.effect) {
                    "(Default)".to_string()
                } else {
                    saved
                        .iter()
                        .find(|(_, fx)| *fx == s.effect)
                        .map(|(n, _)| n.clone())
                        .unwrap_or_else(|| "(Custom)".into())
                };
                ui.horizontal(|ui| {
                    crate::cw::text_as(ui, "Presets:", crate::cw::Look::new().muted());
                    crate::cmenu::combo(ui, 260.0, current.to_string(), |ui| {
                            if let Some(d) = &default
                                && crate::cmenu::radio(ui, true, current == "(Default)", "(Default)", "")
                                    .clicked()
                                {
                                    s.effect = d.clone();
                                }
                            for (n, fx) in &saved {
                                if crate::cmenu::radio(ui, true, current == *n, n, "").clicked() {
                                    s.effect = fx.clone();
                                }
                            }
                         });
                    if icon_button(ui, Icon::Insert, false, "Save these settings as a preset")
                        .clicked()
                    {
                        let n = free_preset_name(&ename, saved.iter().map(|(n, _)| n.as_str()));
                        self.effect_presets
                            .push((ename.clone(), n, s.effect.clone()));
                    }
                    let can_delete = saved.iter().any(|(n, _)| *n == current);
                    if ui
                        .add_enabled_ui(can_delete, |ui| {
                            icon_button(ui, Icon::Trash, false, "Delete this saved preset")
                        })
                        .inner
                        .clicked()
                    {
                        self.effect_presets
                            .retain(|(e, n, _)| !(*e == ename && *n == current));
                    }
                });
                ui.separator();
                // craft's effect with an Extra (1.6.0): switch it here too
                if crate::fxextra::has_extra(&s.effect) && crate::cw::button_if(ui, true, crate::fxextra::SWITCH).clicked() {
                    want_extra = true;
                }
                if let Effect::Plugin { id, .. } = &s.effect
                    && plugins::is_hosted(id) {
                        ui.horizontal(|ui| {
                            let running = self.plug_dock.is_open(t, i);
                            if crate::cw::button_if(ui, !running, "Open Plug-in Window")
                                .clicked()
                            {
                                want_editor = true;
                            }
                            crate::cw::text_as(ui, id.as_str(), crate::cw::Look::new().caption().muted());
                        });
                        ui.separator();
                    }
                // a meter's window shows its own playing instance (REVIEW item 130); only an effect
                // with readings looks it up: every window copied its slot (a convolution reverb's
                // impulse response too) and took the engine's lock each frame (ISSUES #364)
                let shown = if crate::fx3::has_readings(&s.effect) {
                    self.with_live_proc(t, i, false, |p| crate::fx3::readings_of(p.as_ref())).flatten()
                } else {
                    None
                };
                crate::fx3::show_readings(shown);
                egui::ScrollArea::vertical()
                    .max_height(520.0)
                    .show(ui, |ui| {
                        s.effect.ui(ui, rate as f32);
                    });
                crate::fx3::show_readings(None);
                // the dry/wet mix on its own row, then the footer like the original:
                // channels, power at the left, where the effect sits at the right
                dsp::slider(ui, "Mix (Dry/Wet)", &mut s.mix, 0.0..=1.0, "", false);
                ui.separator();
                crate::cw::text_as(ui, "In: L, R | Out: L, R", crate::cw::Look::new().muted());
                ui.horizontal(|ui| {
                    if power_toggle(ui, s.enabled, "Effect on/off").clicked() {
                        s.enabled = !s.enabled;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        crate::cw::text_as(ui, format!("Slot {}", i + 1), crate::cw::Look::new().muted());
                        ui.separator();
                        crate::cw::text_as(ui, &label, crate::cw::Look::new().muted());
                    });
                });
            });
        if slots[i] != orig {
            self.rack_set(t, slots.clone(), None);
        }
        if want_extra && let Err(e) = self.use_extra_version(t, i) {
            self.message(crate::fxextra::SWITCH, &e);
        }
        if want_editor
            && let Err(e) = self.plug_open(t, i) {
                self.message("Cannot open the plug-in window", &e);
            }
        if !open {
            self.rack_window = None;
            self.rack_generic = None;
        }
    }
}

// the rack's switches are the shared ones, so they look and react like every other toggle
use theme::{icon_toggle, power_toggle};
use craft_ui::contract::{Bind, Entry, Props as _, Show as _};

/// The look of a slot's effect-menu arrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotArrow {
    /// The placeholder rack (no file or track yet): a dim outline that answers nothing.
    Disabled,
    /// An empty slot: an outline, it holds no effect.
    Empty,
    /// A slot holding an effect: a solid arrow.
    Filled,
}

/// Paints a slot's arrow in `r`: outlined for an empty slot, solid for a filled one; under the
/// pointer a hover plate and a solid, brighter arrow (an empty slot fills to say it takes an
/// effect); pressed a darker plate; while its menu is open the accent colour.
pub fn paint_slot_arrow(p: &egui::Painter, r: egui::Rect, kind: SlotArrow, hovered: bool, pressed: bool, open: bool) {
    let live = kind != SlotArrow::Disabled;
    if live && (open || pressed) {
        p.rect_filled(r.shrink(1.0), crate::theme::ROUND as f32, theme::own_or(crate::theme::gray(56), theme::pressed()));
    } else if live && hovered {
        p.rect_filled(r.shrink(1.0), crate::theme::ROUND as f32, theme::own_or(crate::theme::gray(48), theme::hover()));
    }
    let c = r.center();
    let pts = vec![pos2(c.x - 3.5, c.y - 6.0), pos2(c.x + 5.5, c.y), pos2(c.x - 3.5, c.y + 6.0)];
    let col = if !live {
        theme::text_dim().gamma_multiply(0.6)
    } else if open {
        theme::accent()
    } else if hovered {
        theme::strong()
    } else if kind == SlotArrow::Filled {
        theme::text()
    } else {
        theme::text_dim()
    };
    let solid = live && (kind == SlotArrow::Filled || hovered || open);
    if solid {
        p.add(egui::Shape::convex_polygon(pts, col, egui::Stroke::NONE));
    } else {
        p.add(egui::Shape::convex_polygon(pts, Color32::TRANSPARENT, egui::Stroke::new(1.3, col)));
    }
}

/// A dimmed row label of the rack (Input:, Output:, Mix:) at the rack's label width.
fn rack_label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(vec2(52.0, 18.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        crate::dialogs::craft_note(ui, text);
    });
}

/// A value in the accent colour (the gain and mix readouts).
fn rack_value(ui: &mut egui::Ui, text: String, w: f32) {
    ui.allocate_ui_with_layout(vec2(w, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        craft_ui::display::Text::new(text).tone(craft_theme::variant::Tone::Accent).show(ui);
    });
}

/// The Mix row: Dry, the craft slider (percent), Wet and the value. Returns the new percent.
fn mix_row(ui: &mut egui::Ui, pct: f32, enabled: bool) -> f32 {
    let mut out = pct;
    ui.horizontal(|ui| {
        rack_label(ui, "Mix:");
        crate::dialogs::craft_note(ui, "Dry");
        let w = (ui.available_width() - 90.0).max(40.0);
        // a drag holds though the mix is kept as f32 (see `cw::held`)
        let key = egui::Id::unique(("ac_rack_mix", ui.next_auto_id()));
        let (v, moved, ()) = crate::cw::held(ui, key, pct as f64, |ui, v| {
            ui.add_sized(vec2(w, 22.0), |ui: &mut egui::Ui| {
                craft_ui::value_drag::Slider::new(Bind::bound(v), 0.0..=100.0)
                    .label("Mix")
                    .enabled(enabled)
                    .show(ui)
                    .response
            });
        });
        if moved {
            out = crate::audio::fit(v, 0.0, 100.0) as f32;
        }
        crate::dialogs::craft_note(ui, "Wet");
        rack_value(ui, format!("{:.0} %", if v.is_finite() { v } else { pct as f64 }), 40.0);
    });
    out
}

/// dB scale under the Input/Output meters.
fn db_scale(p: &egui::Painter, r: egui::Rect) {
    for d in [-54, -48, -42, -36, -30, -24, -18, -12, -6, 0] {
        let x = r.left() + ((d as f32 + 60.0) / 60.0) * r.width();
        p.text(
            pos2(x, r.center().y),
            egui::Align2::CENTER_CENTER,
            format!("{d}"),
            egui::FontId::proportional(9.0),
            theme::text_dim(),
        );
    }
    p.text(
        pos2(r.left() + 6.0, r.center().y),
        egui::Align2::CENTER_CENTER,
        "dB",
        egui::FontId::proportional(9.0),
        theme::text_dim(),
    );
}

impl App {
    /// Rack controls (power, input/output, mix, pre/post fader, controls shown) of a rack.
    pub fn rack_opts(&self, t: RackTarget) -> crate::dsp::RackOpts {
        match t {
            RackTarget::File(id) => self
                .file(id)
                .map(|f| crate::dsp::RackOpts {
                    power: f.rack_power,
                    in_db: f.rack_in_db,
                    out_db: f.rack_out_db,
                    mix: f.rack_mix,
                    pre_fader: true,
                    show_io: self.file_rack_io,
                })
                .unwrap_or_default(),
            RackTarget::Track(i) => self
                .session
                .as_ref()
                .and_then(|s| {
                    if i == crate::session::MASTER_INDEX {
                        Some(s.master.fx.clone())
                    } else {
                        s.tracks.get(i).map(|t| t.fx.clone())
                    }
                })
                .unwrap_or_default(),
            RackTarget::Clip(id) => self
                .session
                .as_ref()
                .and_then(|s| {
                    s.find_clip(id)
                        .map(|(ti, ci)| s.tracks[ti].clips[ci].fx.clone())
                })
                .unwrap_or_default(),
        }
    }

    pub fn set_rack_opts(&mut self, t: RackTarget, o: crate::dsp::RackOpts) {
        match t {
            RackTarget::File(id) => {
                self.file_rack_io = o.show_io;
                if let Some(f) = self.file_mut(id) {
                    f.rack_power = o.power;
                    f.rack_in_db = o.in_db;
                    f.rack_out_db = o.out_db;
                    f.rack_mix = o.mix;
                }
            }
            RackTarget::Track(i) => {
                if let Some(s) = self.session.as_mut() {
                    if i == crate::session::MASTER_INDEX {
                        s.master.fx = o;
                    } else if let Some(tr) = s.tracks.get_mut(i) {
                        tr.fx = o;
                    }
                    s.touch();
                }
                self.refresh_mix(true);
            }
            RackTarget::Clip(id) => {
                if let Some(s) = self.session.as_mut() {
                    if let Some(c) = s.clip_mut(id) {
                        c.fx = o;
                    }
                    s.touch();
                }
                self.refresh_mix(true);
            }
        }
    }

    /// The Effects Rack panel. Clip Effects and Track Effects look and work the same; one acts
    /// on the highlighted clip, the other on the whole track.
    pub fn effects_rack(&mut self, ui: &mut egui::Ui) {
        let multi = self.mode == Mode::Multitrack;
        if multi {
            ui.vertical_centered(|ui| {
                let scopes = [Entry::new(true, "Clip Effects"), Entry::new(false, "Track Effects")];
                craft_ui::choice::Segmented::new("Effects of", Bind::bound(&mut self.rack_clip_tab), &scopes).show(ui);
            });
        }
        let target = self.rack_target();
        let info = target.and_then(|t| self.rack_get(t));
        // the preset name always describes what the rack holds now (so undo shows the right one)
        if let Some((_, slots, _)) = &info {
            let strip = |v: &[EffectSlot]| v.iter().map(|s| s.effect.clone()).collect::<Vec<_>>();
            let now = strip(slots);
            self.rack_preset_name = if now.is_empty() {
                "(Default)".into()
            } else if let Some(p) = PRESETS.iter().find(|p| strip(&preset(p)) == now) {
                p.to_string()
            } else if let Some((n, _)) = self.user_presets.iter().find(|(_, s)| strip(s) == now) {
                n.clone()
            } else {
                "(Custom)".into()
            };
        }
        // presets: built-ins plus the person's own (a craft select; the name always shows what the
        // rack holds, "(Custom)" included)
        ui.horizontal(|ui| {
            crate::dialogs::craft_note(ui, "Presets:");
            let current = self.rack_preset_name.clone();
            let mut names: Vec<String> = PRESETS.iter().map(|p| p.to_string()).collect();
            names.extend(self.user_presets.iter().map(|(n, _)| n.clone()));
            if !names.contains(&current) {
                names.push(current.clone());
            }
            let entries: Vec<Entry<String>> = names.iter().map(|n| Entry::new(n.clone(), n.clone())).collect();
            let mut chosen = current.clone();
            let w = (ui.available_width() - 70.0).max(80.0);
            let enabled = info.is_some();
            ui.allocate_ui_with_layout(vec2(w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                craft_ui::pickers::Select::new("Presets", Bind::bound(&mut chosen), &entries).enabled(enabled).show(ui);
            });
            let save = craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("save"))
                .label("Save the rack as a preset")
                .tooltip("Save the rack as a preset")
                .enabled(enabled)
                .show(ui)
                .clicked();
            let trash = craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("trash"))
                .label("Delete the selected saved preset")
                .tooltip("Delete the selected saved preset")
                .enabled(enabled)
                .show(ui)
                .clicked();
            let mut pick: Option<Vec<EffectSlot>> = None;
            if chosen != current {
                if PRESETS.contains(&chosen.as_str()) {
                    pick = Some(preset(&chosen));
                    self.rack_preset_name = chosen.clone();
                } else if let Some((n, sl)) = self.user_presets.iter().find(|(n, _)| *n == chosen) {
                    // a preset's slots are new instances (an open editor never takes one for its own)
                    pick = Some(sl.iter().map(|s| s.fresh_copy()).collect());
                    self.rack_preset_name = n.clone();
                }
            }
            if save && enabled
                && let Some((_, slots, _)) = &info {
                    let n = free_preset_name("My Rack", self.user_presets.iter().map(|(n, _)| n.as_str()));
                    self.user_presets.push((n.clone(), slots.iter().map(|s| s.fresh_copy()).collect()));
                    self.rack_preset_name = n;
                }
            if trash && enabled
                && let Some(i) = self.user_presets.iter().position(|(n, _)| *n == self.rack_preset_name) {
                    self.user_presets.remove(i);
                    self.rack_preset_name = "(Default)".into();
                }
            if let (Some(p), Some(t)) = (pick, target) {
                // a preset replaces the whole rack; any open effect window belonged to the old one
                self.rack_window = None;
                self.rack_selected = None;
                self.rack_set(t, p, Some("Rack Preset"));
            }
        });
        let Some(t) = target else {
            if multi && self.rack_clip_tab {
                craft_ui::display::Text::new("Select a clip to edit its Clip Effects.")
                    .shade(craft_ui::display::Shade::Muted)
                    .show(ui);
            } else {
                draw_empty_rack(ui);
            }
            return;
        };
        let Some((label, mut slots, _rate)) = info else {
            return;
        };
        craft_ui::display::Text::new(label).role(craft_ui::style::TypeRole::BodyStrong).show(ui);
        let orig = slots.clone();
        let mut opts = self.rack_opts(t);
        let orig_opts = opts.clone();
        let mut open_win: Option<usize> = None;
        let mut remove: Option<usize> = None;
        let mut use_extra: Option<usize> = None;
        // a slot menu's Copy / Cut / Paste Effects, run once the rows are drawn
        let mut clip_cmd: Option<(&'static str, usize)> = None;
        // slots
        // the slot list gives way so the input/output/mix block and the bottom buttons always fit
        let below = if opts.show_io { 132.0 } else { 0.0 } + 40.0;
        let rows_h =
            (ui.available_height() - below).clamp(3.0 * RACK_ROW_H, 16.0 * RACK_ROW_H + 2.0);
        // the scroll bar is always there, so the rows never shift sideways when it would come and go
        let mut row_rects: Vec<egui::Rect> = Vec::new();
        let mut reordered = false;
        // an effect being dragged in this rack (dropped or cancelled ones are forgotten)
        if self
            .rack_drag
            .map(|(dt, i)| dt != t || i >= slots.len())
            .unwrap_or(false)
        {
            self.rack_drag = None;
        }
        let dragging_before = self.rack_drag.map(|(_, i)| i);
        let slots_out = egui::ScrollArea::vertical()
            .id_salt("rack_slots2")
            .max_height(rows_h)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
            for i in 0..rows_for(slots.len()) {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), RACK_ROW_H), Sense::hover());
                let has = i < slots.len();
                // Only the body of the row can drag. The larger arrow beside it is exclusively
                // a menu button, so it cannot accidentally pick up or reorder the effect.
                let row_resp = ui.interact(
                    effect_row_drag_rect(r),
                    ui.scope_id().with(("rack_effect_row", i)),
                    if has { Sense::click_and_drag() } else { Sense::click() },
                );
                row_rects.push(r);
                let selected = self.rack_selected == Some(i)
                    || (self.extra.rack_picked.0 == Some(t) && self.extra.rack_picked.1.contains(&i));
                let p = ui.painter();
                p.rect_filled(r, 0.0, if selected { theme::own_or(crate::theme::gray(60), theme::pressed()) } else if i % 2 == 0 { theme::own_or(crate::theme::gray(30), theme::track_lane_a()) } else { theme::own_or(crate::theme::gray(34), theme::track_lane_b()) });
                p.rect_filled(egui::Rect::from_min_size(r.min, vec2(20.0, r.height())).shrink2(vec2(0.0, 1.0)), crate::theme::ROUND as f32 - 2.0, if selected { theme::own_or(crate::theme::gray(70), theme::selected()) } else { theme::own_or(crate::theme::gray(40), theme::control()) });
                let is_dragged = dragging_before == Some(i);
                p.text(pos2(r.left() + 10.0, r.center().y), egui::Align2::CENTER_CENTER, format!("{}", i + 1), egui::FontId::proportional(11.5), theme::text());
                let mut row = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(pos2(r.left() + 22.0, r.top()), r.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
                row.spacing_mut().item_spacing.x = 5.0;
                if let Some(s) = slots.get_mut(i) {
                    let tip = if s.enabled { "Turn this effect off (press and drag across others to switch them the same way)" } else { "Turn this effect on (press and drag across others to switch them the same way)" };
                    if theme::power_drag(&mut row, "rack_power", &mut s.enabled, tip) {
                        self.rack_selected = Some(i);
                        self.rack_focus = true;
                    }
                    // the name is painted, not a text widget: never selectable or highlighted
                    // the dragged effect stays faint in its old place until it is dropped
                    let col = if is_dragged { crate::theme::gray(90) } else if s.enabled && opts.power { theme::text() } else { theme::text_dim() };
                    let name_rect = egui::Rect::from_min_max(pos2(r.left() + 52.0, r.top()), pos2((r.right() - EFFECT_ARROW_WIDTH - 8.0).max(r.left() + 52.0), r.bottom()));
                    let galley = ui.painter().layout_no_wrap(s.effect.name().to_string(), egui::FontId::proportional(12.5), col);
                    ui.painter().with_clip_rect(name_rect).galley(pos2(name_rect.left(), r.center().y - galley.size().y / 2.0), galley, col);
                } else {
                    power_toggle(&mut row, false, "Empty slot: choose an effect with the arrow");
                }
                // click selects the slot, double-click opens the effect (anywhere on the row)
                if row_resp.clicked() {
                    let (shift, ctrl) = crate::keys::shift_and_ctrl(ui);
                    self.pick_rack_slot(t, i, shift, ctrl, slots.len());
                    self.rack_selected = Some(i);
                    // Delete (and Ctrl+C, Ctrl+V) now work on the effects rather than a clip
                    self.rack_focus = true;
                }
                if row_resp.double_clicked() && has {
                    open_win = Some(i);
                }
                if has && row_resp.drag_started_by(egui::PointerButton::Primary) {
                    self.rack_drag = Some((t, i));
                    self.rack_selected = Some(i);
                    self.rack_focus = true;
                }
                if has {
                    // an open hand over a filled slot says it can be dragged (like a track's colour strip)
                    if row_resp.hovered() && self.rack_drag.is_none() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    let _ = row_resp.on_hover_text("Drag to move the effect to another slot, double-click to open its settings");
                }
                row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |row| {
                    row.add_space(2.0);
                    // the triangle is painted, not a font glyph, so it sits exactly in the middle
                    let arrow = egui::Button::new("")
                        .min_size(vec2(EFFECT_ARROW_WIDTH, RACK_ROW_H - 2.0))
                        .fill(Color32::TRANSPARENT)
                        .stroke(egui::Stroke::NONE)
                        .frame_when_inactive(false)
                        .corner_radius(crate::theme::ROUND);
                    let opener = (row).add(arrow);
                    let can_extra = slots.get(i).is_some_and(|s| crate::fxextra::has_extra(&s.effect));
                    let open = crate::cmenu::dropdown(row, "Effect", &opener, |ui| {
                        if crate::cmenu::item(ui, has, "Edit Effect", "", "").clicked() {
                            open_win = Some(i);
                            ui.close();
                        }
                        if crate::cmenu::item(ui, has, "Remove Effect", "", "").clicked() {
                            remove = Some(i);
                            ui.close();
                        }
                        // craft's effect with an Extra (1.6.0): only there, not greyed elsewhere
                        if can_extra
                            && crate::cmenu::item(ui, true, crate::fxextra::SWITCH, "", "Play AudioCraft's original version of this effect (its Classic version), with these settings.")
                                .clicked()
                        {
                            use_extra = Some(i);
                            ui.close();
                        }
                        crate::cmenu::sep(ui);
                        if crate::cmenu::item(ui, has, "Copy Effects", "Ctrl+C", "").clicked() {
                            clip_cmd = Some(("copy", i));
                            ui.close();
                        }
                        if crate::cmenu::item(ui, has, "Cut Effects", "Ctrl+X", "").clicked() {
                            clip_cmd = Some(("cut", i));
                            ui.close();
                        }
                        if crate::cmenu::item(ui, !self.extra.fx_clipboard.is_empty(), "Paste Effects Here", "Ctrl+V", "").clicked() {
                            clip_cmd = Some(("paste", i));
                            ui.close();
                        }
                        crate::cmenu::sep(ui);
                        self.effect_menu(ui, t, if has { Some(i) } else { None });
                    });
                    if opener.clicked() {
                        self.rack_selected = Some(i);
                        self.rack_focus = true;
                    }
                    let kind = if has { SlotArrow::Filled } else { SlotArrow::Empty };
                    paint_slot_arrow(row.painter(), opener.rect, kind, opener.hovered(), opener.is_pointer_button_down_on(), open);
                    let tip = if has { "Change, edit or remove this effect" } else { "Choose an effect for this slot" };
                    let _ = opener.clone().on_hover_text(tip);
                    // This is a menu, not a drag handle. In particular, do not inherit the
                    // filled effect row's open-hand cursor.
                    opener.on_hover_cursor(egui::CursorIcon::Default);
                });
            }
        });
        self.extra.rack_rows.clone_from(&row_rects);
        // drag: like moving a track by its colour strip, the effect's name follows the pointer,
        // a line shows where it will land, and it moves there when the button is let go
        // (Esc cancels)
        if let Some((_, from)) = self
            .rack_drag
            .filter(|(dt, i)| *dt == t && *i < slots.len())
        {
            let n = slots.len();
            let pointer = ui.ctx().pointer_latest_pos();
            let to = pointer
                .map(|pp| drop_index(&row_rects[..n.min(row_rects.len())], pp.y))
                .unwrap_or(from);
            let released = ui.input(|i| i.pointer.any_released() || !i.pointer.primary_down());
            let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            let view = slots_out.inner_rect;
            if let (Some(pp), false) = (pointer, released || cancel) {
                let y = if to < n {
                    row_rects[to].top()
                } else {
                    row_rects[n - 1].bottom()
                };
                let y = crate::audio::fit(y, view.top() + 1.0, view.bottom() - 1.0);
                let lp = ui.painter().with_clip_rect(view.expand(2.0));
                lp.line_segment(
                    [pos2(view.left(), y), pos2(view.right() - 12.0, y)],
                    egui::Stroke::new(2.0, theme::accent()),
                );
                lp.circle_filled(pos2(view.left() + 3.0, y), 3.5, theme::accent());
                // the effect's name rides with the pointer
                let ghost = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::unique("rack_drag_ghost"),
                ));
                let name = slots[from].effect.name().to_string();
                let g = ghost.layout_no_wrap(name, egui::FontId::proportional(12.5), theme::text());
                let gr =
                    egui::Rect::from_min_size(pp + vec2(14.0, -10.0), g.size() + vec2(16.0, 6.0));
                ghost.rect_filled(
                    gr,
                    crate::theme::ROUND as f32,
                    crate::theme::gray_a(60, 230),
                );
                ghost.rect_stroke(
                    gr,
                    crate::theme::ROUND as f32,
                    egui::Stroke::new(1.0, theme::accent()),
                    egui::StrokeKind::Inside,
                );
                ghost.galley(gr.min + vec2(8.0, 3.0), g, theme::text());
                ui.ctx().request_repaint();
            }
            if released || cancel {
                self.rack_drag = None;
                if released && !cancel
                    && let Some(dest) = move_slot(&mut slots, from, to) {
                        self.rack_slot_moved(t, from, dest);
                        reordered = true;
                    }
            }
        }
        if let Some(i) = remove {
            if i < slots.len() {
                slots.remove(i);
                // the picked effects after it move up with them (ISSUES #532)
                if self.extra.rack_picked.0 == Some(t) {
                    picks_after_remove(&mut self.extra.rack_picked.1, i);
                }
                self.rack_selected = self.rack_selected.filter(|s| *s != i).map(|s| if s > i { s - 1 } else { s });
            }
            self.rack_window = None;
        }
        if let Some((what, i)) = clip_cmd {
            // the slot the menu belongs to joins the pick when it is not in it
            let picked = self.extra.rack_picked.0 == Some(t) && self.extra.rack_picked.1.contains(&i);
            if !picked {
                self.extra.rack_picked = (Some(t), vec![i]);
            }
            self.rack_selected = Some(i);
            self.rack_focus = true;
            self.rack_clipboard_cmd = Some(what);
        }
        // Input / Output / Mix
        if opts.show_io {
            let (inm, outm) = match t {
                RackTarget::File(_) => {
                    let e = self.engine.lock();
                    (e.rack_in_meter, e.rack_out_meter)
                }
                RackTarget::Track(i) => {
                    let e = self.engine.lock();
                    let m = if i == crate::session::MASTER_INDEX {
                        e.meter
                    } else {
                        e.track_meters.get(i).copied().unwrap_or([0.0; 2])
                    };
                    ([0.0; 2], m)
                }
                RackTarget::Clip(_) => ([0.0; 2], [0.0; 2]),
            };
            ui.add_space(4.0);
            for (label, which, lv) in [("Input:", 0, inm), ("Output:", 1, outm)] {
                ui.horizontal(|ui| {
                    rack_label(ui, label);
                    let v = if which == 0 {
                        &mut opts.in_db
                    } else {
                        &mut opts.out_db
                    };
                    theme::knob(ui, v, -24.0, 24.0, 20.0, "Gain (drag; double-click resets)");
                    rack_value(ui, format!("{:+.0}", v), 34.0);
                    let (r, _) = ui.allocate_exact_size(
                        vec2((ui.available_width() - 6.0).max(20.0), 14.0),
                        Sense::hover(),
                    );
                    mini_meter(ui.painter(), r, lv);
                });
            }
            ui.horizontal(|ui| {
                ui.add_space(92.0);
                let (r, _) = ui.allocate_exact_size(
                    vec2((ui.available_width() - 6.0).max(20.0), 12.0),
                    Sense::hover(),
                );
                db_scale(ui.painter(), r);
            });
            let pct = opts.mix * 100.0;
            let new = mix_row(ui, pct, true);
            if (new - pct).abs() > 1e-4 {
                opts.mix = new / 100.0;
            }
        }
        // bottom: all effects on/off, show controls, pre/post fader, pre-render, Apply
        ui.separator();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if power_toggle(ui, opts.power, "Turn all effects in this rack on or off").clicked() {
                opts.power = !opts.power;
            }
            if icon_toggle(ui, Icon::List, opts.show_io, "Show or hide the Input, Output and Mix controls").clicked() {
                opts.show_io = !opts.show_io;
            }
            if let RackTarget::Track(ti) = t {
                let (icon, tip) = if opts.pre_fader { (Icon::PreFader, "Effects are pre-fader (before volume and pan). Click for post-fader.") } else { (Icon::PostFader, "Effects are post-fader (after volume and pan). Click for pre-fader.") };
                if icon_toggle(ui, icon, !opts.pre_fader, tip).clicked() {
                    opts.pre_fader = !opts.pre_fader;
                }
                let pre = self.session.as_ref().and_then(|s| s.tracks.get(ti)).map(|tr| tr.prerender).unwrap_or(false);
                if icon_toggle(ui, Icon::Lightning, pre, "Pre-render the track's effects (plays a rendered copy, re-rendered when the track changes)").clicked() {
                    if let Some(s) = self.session.as_mut() {
                        if let Some(tr) = s.tracks.get_mut(ti) {
                            tr.prerender = !pre;
                        }
                        s.touch();
                    }
                    self.refresh_mix(true);
                }
            }
            if let RackTarget::File(id) = t {
                ui.add_space(6.0);
                let power = self.file(id).is_some_and(|f| f.rack_power);
                let loading = self.file(id).is_some_and(|f| f.importing);
                let can = !slots.is_empty() && power && !loading;
                if craft_ui::buttons::Button::new("Apply")
                    .enabled(can)
                    .tooltip(if loading {
                        "The file is still loading: apply the rack once it has loaded"
                    } else if power {
                        "Process the audio with the rack, then clear it"
                    } else {
                        "The rack is switched off: turn it on to apply it"
                    })
                    .show(ui)
                    .clicked()
                    && can
                    && self.apply_rack(id)
                {
                    // what Apply left in the rack (the switched-off effects stay): clearing the
                    // copy here emptied the rack below, with no undo (ISSUES.md #526)
                    slots = self.rack_get(t).map(|r| r.1).unwrap_or_default();
                }
                crate::dialogs::craft_note(ui, "Process:");
                let scopes = [Entry::new(false, "Selection Only"), Entry::new(true, "Entire File")];
                let w = (ui.available_width() - 4.0).clamp(60.0, 150.0);
                ui.allocate_ui_with_layout(vec2(w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    craft_ui::pickers::Select::new("Process", Bind::bound(&mut self.rack_entire), &scopes).sizing(craft_ui::contract::Sizing::Content).show(ui);
                });
            }
        });
        if opts != orig_opts {
            self.set_rack_opts(t, opts);
        }
        if let Some(i) = open_win {
            self.rack_window = Some((t, i));
        }
        // stored at once, as its own undo step (the panel's copy then is not written back)
        if let Some(i) = use_extra
            && let Err(e) = self.use_extra_version(t, i)
        {
            self.message(crate::fxextra::SWITCH, &e);
        }
        let stored_now = self.rack_get(t).map(|r| r.1);
        if stored_now.as_ref() == Some(&orig) && slots != orig {
            let hist = if reordered {
                Some("Move Effect")
            } else if slots.len() != orig.len() {
                Some("Remove Effect")
            } else {
                Some("Effect On/Off")
            };
            self.rack_set(t, slots, hist);
        }
    }
}
