//! Multitrack session model and the mixing renderer shared by playback and export.

use crate::audio::{AudioData, undb};
use crate::curves::{self, Handles};
use crate::dsp::{Chain, EffectSlot, RackOpts, Reach, Ready, Setting, Want};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Marker {
    pub name: String,
    pub time: f64,
    #[serde(default)]
    pub duration: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub id: u64,
    pub file_id: u64,
    pub name: String,
    pub start: f64,
    pub offset: f64,
    pub len: f64,
    pub gain_db: f32,
    pub muted: bool,
    pub fade_in: f64,
    pub fade_out: f64,
    /// Volume envelope: (time relative to clip start in seconds, gain in dB), sorted by time.
    #[serde(default)]
    pub env: Vec<(f64, f32)>,
    /// Pan envelope: (relative time, pan -1 = left .. +1 = right), sorted by time.
    #[serde(default)]
    pub pan_env: Vec<(f64, f32)>,
    /// Clip effects (Effects Rack > Clip Effects), applied before the track effects.
    #[serde(default)]
    pub rack: Vec<EffectSlot>,
    /// Source seconds played per timeline second (1 = normal; stretched clips from .sesx differ).
    #[serde(default = "one")]
    pub speed: f64,
    /// Clip Effects rack controls (power, input/output, mix).
    #[serde(default)]
    pub fx: RackOpts,
    /// While true, an overlap with the neighbouring clip sets this fade to a balanced crossfade
    /// spanning the overlap. Dragging the fade handle turns it off for that side.
    #[serde(default = "yes")]
    pub auto_in: bool,
    #[serde(default = "yes")]
    pub auto_out: bool,
    /// Keyframe handles and fade-curve points (AudioCraft additions; see `curves`).
    #[serde(default)]
    pub curves: ClipCurves,
}

impl Clip {
    /// A plain clip `name` of file `file_id` at `start`, `len` long: no offset, gain, fades,
    /// envelopes or effects, and its automation curves on (`auto_in`, `auto_out`), as a placed
    /// clip starts.
    pub fn new(id: u64, file_id: u64, name: String, start: f64, len: f64) -> Clip {
        Clip {
            id,
            file_id,
            name,
            start,
            offset: 0.0,
            len,
            gain_db: 0.0,
            muted: false,
            fade_in: 0.0,
            fade_out: 0.0,
            env: vec![],
            pan_env: vec![],
            rack: vec![],
            speed: 1.0,
            fx: Default::default(),
            auto_in: true,
            auto_out: true,
            curves: Default::default(),
        }
    }

    /// About how much memory the clip needs: itself, its envelopes with their handles, and its
    /// effects.
    pub fn mem_bytes(&self) -> usize {
        use std::mem::size_of;
        let k = &self.curves;
        let points = self.env.len() + self.pan_env.len() + k.fin_pts.len() + k.fout_pts.len();
        let handles = k.env_h.len() + k.pan_h.len() + k.fin_h.len() + k.fout_h.len();
        let effects: usize = self.rack.iter().map(|e| size_of::<EffectSlot>() + e.effect.heap_bytes()).sum();
        size_of::<Clip>() + self.name.len() + points * size_of::<(f64, f32)>() + handles * size_of::<Handles>() + effects
    }

    /// For tests: a plain clip of file `file_id` at `start`, `len` long, with no name, offset,
    /// gain, fades, envelopes, effects or automation curves (a test names only the fields it
    /// needs otherwise).
    #[cfg(test)]
    pub fn test(id: u64, file_id: u64, start: f64, len: f64) -> Clip {
        Clip { auto_in: false, auto_out: false, ..Clip::new(id, file_id, String::new(), start, len) }
    }
}

/// A clip's curve extras: Bezier handles for its volume / pan keyframes (parallel to `env` /
/// `pan_env`) and points that shape its fade-in / fade-out (fraction from the silent end, gain).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClipCurves {
    pub env_h: Vec<Handles>,
    pub pan_h: Vec<Handles>,
    pub fin_pts: Vec<(f64, f32)>,
    pub fin_h: Vec<Handles>,
    pub fout_pts: Vec<(f64, f32)>,
    pub fout_h: Vec<Handles>,
    /// The fade-in / fade-out curve's shape, set by dragging its handle up or down:
    /// 0 the plain curve, up to +1 bulging up (fast, logarithmic-like), down to -1 sagging
    /// (slow, exponential-like).
    pub fin_shape: f32,
    pub fout_shape: f32,
}

/// A track's automation lane (the chevron left of the Read selector opens it under the track):
/// pan automation and the lane's own settings. Volume automation keeps its older `vol_env`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackAuto {
    pub vol_h: Vec<Handles>,
    pub pan_env: Vec<(f64, f32)>,
    pub pan_h: Vec<Handles>,
    /// Height of the open lane, below the track's clips.
    pub lane_h: f32,
    /// Which envelopes the lane shows (Show Envelopes), and which one it edits (Select).
    pub show_vol: bool,
    pub show_pan: bool,
    /// 0 = Volume, 1 = Pan.
    pub param: u8,
    /// Protect the lane's keyframes from edits.
    pub lock: bool,
    /// Every other automated parameter (Show Envelopes): Mute, the rack's Input/Output/Mix/Power,
    /// Track EQ settings and each effect's settings.
    pub params: Vec<AutoParam>,
    /// The edited envelope when `param` is 2: an `AutoParam` key.
    pub sel: String,
}

impl Default for TrackAuto {
    fn default() -> Self {
        TrackAuto {
            vol_h: vec![],
            pan_env: vec![],
            pan_h: vec![],
            lane_h: 120.0,
            show_vol: true,
            show_pan: false,
            param: 0,
            lock: false,
            params: vec![],
            sel: String::new(),
        }
    }
}

/// One automatable track parameter besides volume and pan. Keys: "mute", "rack.in",
/// "rack.out", "rack.mix", "rack.power", "eq.<path>" (Track EQ) and "fx.<slot>.<path>" (an
/// effect in the track's rack; `fx_name` must still match the effect in that slot).
///
/// How a lane keeps its range, the one rule for it (ISSUES #974 to #1017):
/// - With keyframes a lane has a name, a unit and a range of its own, `min..max`: it is drawn and it
///   plays within that. The range only ever grows, when a keyframe comes (`Track::settle_lane`), to as
///   far as the setting goes. That changes nothing of what the lane played.
/// - Without keyframes it has none: name and range are what its setting has now (`Track::lane_look`).
/// - `reach` is how far the setting goes, as last known. It only counts while nobody knows that, as its
///   plug-in is missing or not scanned yet, and there are no keyframes.
/// - Both are numbers, the lowest first, whatever a file said (`Track::repair_lanes`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoParam {
    pub key: String,
    pub label: String,
    pub fx_name: String,
    pub env: Vec<(f64, f32)>,
    pub hs: Vec<Handles>,
    pub shown: bool,
    pub min: f32,
    pub max: f32,
    /// How far the setting goes, as last known (see above). None: `min..max`. (1.7.9 and 1.8.0 call it
    /// `before` and read it as the range without keyframes.)
    #[serde(rename = "before", skip_serializing_if = "Option::is_none")]
    pub reach: Option<(f32, f32)>,
}

impl AutoParam {
    /// How far the setting goes, as last known.
    fn last_known(&self) -> (f32, f32) {
        self.reach.unwrap_or((self.min, self.max))
    }

    /// The lane as it plays, in straight lines: every value in its range, as a curve may bend out of it
    /// and a file may hold anything (REVIEW item 185). An on/off lane holds its keyframes: curve handles
    /// mean nothing there, so a stray one does not move the switch point.
    pub fn played(&self) -> Vec<(f64, f32)> {
        if self.binary() {
            return hold_steps(&self.env, &self.hs).into_iter().map(|(t, v)| (t, crate::audio::fit(v, 0.0, 1.0))).collect();
        }
        curves::bake_lane(&self.env, &self.hs, self.min, self.max)
    }

    /// On/off parameters (their keyframes hold, and 0.5 is the switch point).
    pub fn binary(&self) -> bool {
        self.key == "mute" || self.key == "rack.power"
    }
}

/// The settings of a track itself that have lanes: (key, name, lowest, highest).
pub const TRACK_LANES: [(&str, &str, f32, f32); 5] = [
    ("mute", "Mute", 0.0, 1.0),
    ("rack.in", "Rack Input", -48.0, 24.0),
    ("rack.out", "Rack Output", -48.0, 24.0),
    ("rack.mix", "Rack Mix", 0.0, 1.0),
    ("rack.power", "Rack Power", 0.0, 1.0),
];

/// What a lane is called, how far it goes, and the value its line stands at without keyframes
/// (`Track::lane_look`).
#[derive(Clone, Debug, PartialEq)]
pub struct LaneLook {
    pub label: String,
    pub min: f32,
    pub max: f32,
    pub value: Option<f32>,
}

/// The rack slot and the setting (its automation path) an effect's lane is for, by its key.
pub fn fx_place(key: &str) -> Option<(usize, &str)> {
    let (slot, path) = key.strip_prefix("fx.")?.split_once('.')?;
    Some((slot.parse().ok()?, path))
}

impl TrackAuto {
    /// The parameter with this key, made (with its range and label) when it isn't there yet.
    pub fn param_mut(
        &mut self,
        key: &str,
        label: &str,
        fx_name: &str,
        min: f32,
        max: f32,
    ) -> usize {
        if let Some(i) = self.params.iter().position(|p| p.key == key) {
            return i;
        }
        let (lo, hi) = if max > min {
            (min, max)
        } else {
            (min, min + 1.0)
        };
        self.params.push(AutoParam {
            key: key.into(),
            label: label.into(),
            fx_name: fx_name.into(),
            min: lo,
            max: hi,
            ..Default::default()
        });
        self.params.len() - 1
    }
}

/// Automation of a track's other parameters, as played (straight-line keyframes).
#[derive(Clone, Debug, Default)]
pub struct MixAuto {
    pub mute: Vec<(f64, f32)>,
    pub rack_in: Vec<(f64, f32)>,
    pub rack_out: Vec<(f64, f32)>,
    pub rack_mix: Vec<(f64, f32)>,
    pub rack_power: Vec<(f64, f32)>,
    pub fx: Vec<FxAuto>,
}

/// One effect parameter's automation: (rack slot, the effect's name, parameter path, envelope).
pub type FxAuto = (usize, String, String, Vec<(f64, f32)>);

/// Which effect settings a list of lanes automates, as a hash (slot, effect and path of each).
pub fn lanes_key(fx: &[FxAuto]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (slot, name, path, _) in fx {
        (slot, name, path).hash(&mut h);
    }
    fx.len().hash(&mut h);
    h.finish()
}

impl MixAuto {
    /// Whether a lane that is followed block by block (an effect's setting, the rack's levels and mix) changes
    /// between `a` and `b`.
    fn steps_within(&self, a: f64, b: f64) -> bool {
        let moves = |env: &[(f64, f32)]| {
            let from = env.partition_point(|k| k.0 < a).saturating_sub(1);
            env[from..].windows(2).take_while(|w| w[0].0 <= b).any(|w| w[0].1 != w[1].1)
        };
        [&self.rack_in, &self.rack_out, &self.rack_mix, &self.rack_power].into_iter().chain(self.fx.iter().map(|l| &l.3)).any(|env| moves(env))
    }

    fn rack_opts(&self, base: &RackOpts, t: f64) -> Option<RackOpts> {
        if self.rack_in.is_empty()
            && self.rack_out.is_empty()
            && self.rack_mix.is_empty()
            && self.rack_power.is_empty()
        {
            return None;
        }
        let mut o = base.clone();
        if !self.rack_in.is_empty() {
            o.in_db = env_db(&self.rack_in, t).clamp(-96.0, 48.0);
        }
        if !self.rack_out.is_empty() {
            o.out_db = env_db(&self.rack_out, t).clamp(-96.0, 48.0);
        }
        if !self.rack_mix.is_empty() {
            o.mix = env_db(&self.rack_mix, t).clamp(0.0, 1.0);
        }
        if !self.rack_power.is_empty() {
            o.power = env_db(&self.rack_power, t) >= 0.5;
        }
        Some(o)
    }
}

fn yes() -> bool {
    true
}

fn one() -> f64 {
    1.0
}

/// Envelope value in dB at relative time `rel` (0 dB when empty; held at the ends).
pub fn env_db(env: &[(f64, f32)], rel: f64) -> f32 {
    match env.len() {
        0 => 0.0,
        1 => env[0].1,
        _ => {
            if rel <= env[0].0 {
                return env[0].1;
            }
            // the first key after `rel`, found by halving (keys are in time order); a walk from
            // the first key on every sample loaded long written lanes heavily (REVIEW item 51).
            // At a step (two keys at one time) the new value holds from its own time.
            let j = env.partition_point(|k| k.0 <= rel).max(1);
            let Some(&(t1, d1)) = env.get(j) else {
                return env[env.len() - 1].1;
            };
            let (t0, d0) = env[j - 1];
            let f = if t1 - t0 > 1e-9 { ((rel - t0) / (t1 - t0)) as f32 } else { 1.0 };
            d0 + (d1 - d0) * f
        }
    }
}

/// Fader gain from a track's automation lane at session time `t`. Off means no automation:
/// the plain fader value is used, so a written lane never changes playback until it is read.
#[inline]
pub fn automation_gain(env: &[(f64, f32)], t: f64, mode: u8) -> f32 {
    if mode == 0 { 1.0 } else { undb(env_db(env, t)) }
}

/// Move envelope points after the clip's left edge moved by `d` seconds, keeping the value at the new edge.
fn shift_points(v: &mut Vec<(f64, f32)>, d: f64) {
    if v.is_empty() || d.abs() < 1e-12 {
        return;
    }
    let edge = env_db(v, d);
    let mut out: Vec<(f64, f32)> = v
        .iter()
        .map(|(t, g)| (t - d, *g))
        .filter(|(t, _)| *t > 0.0)
        .collect();
    // a point at the new edge is only needed where the line is sloping there; a flat stretch
    // (or nothing left) needs no extra handle
    match out.first() {
        Some((_, g)) if (g - edge).abs() < 0.01 => {}
        // every point was before the edge: the value is held, one point keeps it
        None => out.push((0.0, edge)),
        _ => out.insert(0, (0.0, edge)),
    }
    *v = out;
}

/// `shift_points` for an envelope with handles: a curved envelope is first turned into
/// straight-line keyframes that follow the curve, then cut at the new edge.
fn shift_keys(v: &mut Vec<(f64, f32)>, hs: &mut Vec<Handles>, d: f64) {
    if v.is_empty() || d.abs() < 1e-12 {
        return;
    }
    if curves::has_curves(v.len(), hs) {
        *v = curves::bake(v, hs, false, 0.02);
    }
    shift_points(v, d);
    hs.clear();
    hs.resize(v.len(), Handles::default());
}

/// A clip's fade-in and fade-out fitted into its length `len`, the rule the fade drags keep:
/// together no longer than the clip (one fade may be longer than half of it). Fades that fit
/// are kept as they are; fades that don't both shrink in proportion.
pub fn fit_fades(fade_in: f64, fade_out: f64, len: f64) -> (f64, f64) {
    let (a, b, len) = (fade_in.max(0.0), fade_out.max(0.0), len.max(0.0));
    if a + b <= len {
        (a, b)
    } else {
        let k = len / (a + b);
        (a * k, b * k)
    }
}

impl Clip {
    /// Trim the start to timeline time `t`, never before the audio's start nor past the end;
    /// returns how far the start moved.
    pub fn trim_start_to(&mut self, t: f64) -> f64 {
        let end = self.end();
        // the audio's start, in timeline time (offset is in source time)
        let min_start = (self.start - self.offset / self.speed.max(1e-6)).max(0.0);
        let ns = t.min(end - 0.01).max(min_start);
        let d = ns - self.start;
        if !d.is_finite() {
            return 0.0;
        }
        self.start = ns;
        self.offset += d * self.speed;
        self.len -= d;
        self.shift_env(d);
        // the trimmed side's fade gives way first; together they fit the clip
        self.fade_out = self.fade_out.min(self.len);
        self.fade_in = self.fade_in.min(self.len - self.fade_out).max(0.0);
        d
    }

    /// Trim the end to timeline time `t`, never past the audio's end (`file_len`, its source's
    /// length in seconds, when known) nor before the start; returns how far the end moved.
    pub fn trim_end_to(&mut self, t: f64, file_len: Option<f64>) -> f64 {
        let old = self.end();
        let max_end = self.start + (file_len.unwrap_or(self.offset + self.len * self.speed) - self.offset) / self.speed.max(1e-6);
        let ne = t.min(max_end).max(self.start + 0.01);
        if !ne.is_finite() {
            return 0.0;
        }
        self.len = ne - self.start;
        self.fade_in = self.fade_in.min(self.len);
        self.fade_out = self.fade_out.min(self.len - self.fade_in).max(0.0);
        self.end() - old
    }

    pub fn end(&self) -> f64 {
        self.start + self.len
    }
    /// After the clip's length changed: the fades fitted into it with `fit_fades`.
    pub fn keep_fades_apart(&mut self) {
        (self.fade_in, self.fade_out) = fit_fades(self.fade_in, self.fade_out, self.len);
    }
    /// Shift the envelope after the clip's left edge moved by `d` seconds (positive = later).
    pub fn shift_env(&mut self, d: f64) {
        shift_keys(&mut self.env, &mut self.curves.env_h, d);
        shift_keys(&mut self.pan_env, &mut self.curves.pan_h, d);
    }
    /// The volume envelope with its curves as straight-line keyframes (what plays, and what a
    /// .sesx file can hold).
    pub fn baked_env(&self, tol: f32) -> Vec<(f64, f32)> {
        curves::bake_within(&self.env, &self.curves.env_h, tol, -96.0, 48.0)
    }
    pub fn baked_pan(&self, tol: f32) -> Vec<(f64, f32)> {
        curves::bake_within(&self.pan_env, &self.curves.pan_h, tol, -1.0, 1.0)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub id: u64,
    pub name: String,
    pub volume_db: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub arm: bool,
    pub stereo: bool,
    pub clips: Vec<Clip>,
    /// The ids of the clips on their way here, whose files are still being read (`App::place_files`). Undo takes
    /// one back as it would the clip.
    #[serde(skip)]
    pub coming: Vec<u64>,
    pub rack: Vec<EffectSlot>,
    /// Track Effects rack controls (power, input/output, mix, pre/post fader).
    #[serde(default)]
    pub fx: RackOpts,
    /// Pre-render the track's effects (play a rendered copy instead of running them live).
    #[serde(default)]
    pub prerender: bool,
    pub color: [u8; 3],
    #[serde(default = "default_height")]
    pub height: f32,
    /// Input, output, phase, monitoring and automation mode.
    #[serde(default)]
    pub io: TrackIo,
    /// Folded down to a single row (name and M S R I).
    #[serde(default)]
    pub minimized: bool,
    /// Send slot (shown with the Sends header view).
    #[serde(default)]
    pub send: TrackSend,
    /// Track EQ (a parametric EQ after the track effects), switched by its power button.
    #[serde(default)]
    pub eq_on: bool,
    #[serde(default)]
    pub eq: Vec<crate::dsp::EqBand>,
    #[serde(default)]
    pub eq_master: f32,
    /// Hidden from the editor (Tracks panel eye); it still plays.
    #[serde(default)]
    pub hidden: bool,
    /// Track volume automation: (session time in seconds, dB), sorted by time.
    #[serde(default)]
    pub vol_env: Vec<(f64, f32)>,
    /// The chevron beside the automation mode reveals this lane in the timeline.
    #[serde(default)]
    pub show_vol_env: bool,
    /// The automation lane's pan envelope, handles and settings.
    #[serde(default)]
    pub auto: TrackAuto,
    /// A bus track: other tracks' sends and outputs feed it, and it goes on to the Master.
    #[serde(default)]
    pub bus: bool,
    /// The track group it is in (`Session::track_groups`); not written when none, so a session
    /// without groups is saved as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u64>,
}

/// The files the clips of `tracks` play, track by track, clip by clip.
pub fn clip_file_ids(tracks: &[Track]) -> impl Iterator<Item = u64> + '_ {
    tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.file_id))
}

/// Does a clip of `tracks` play file `id`?
pub fn plays_file(tracks: &[Track], id: u64) -> bool {
    clip_file_ids(tracks).any(|f| f == id)
}

/// A track's routing to a bus is kept by the bus's id ("bus:<id>"), so renaming a bus never
/// breaks it. The bus id a routing name points at, if it is one.
pub fn bus_ref(name: &str) -> Option<u64> {
    name.strip_prefix("bus:")?.trim().parse().ok()
}

impl Session {
    /// The routing name of bus track `id`.
    pub fn bus_name_for(id: u64) -> String {
        format!("bus:{id}")
    }

    /// How a track output or send target is shown: a bus by its track's name.
    pub fn route_label(&self, name: &str) -> String {
        match bus_ref(name) {
            Some(id) => self
                .tracks
                .iter()
                .find(|t| t.id == id && t.bus)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "(missing bus)".into()),
            None => name.to_string(),
        }
    }

    /// The bus tracks: (id, name).
    pub fn busses(&self) -> Vec<(u64, String)> {
        self.tracks
            .iter()
            .filter(|t| t.bus)
            .map(|t| (t.id, t.name.clone()))
            .collect()
    }

    /// The bus (its index) track `ti`'s output goes into, if any. A bus may feed another bus,
    /// never itself nor a bus that already leads back to it (such a route plays to the Master).
    pub fn out_bus(&self, ti: usize) -> Option<usize> {
        let t = self.tracks.get(ti)?;
        let id = bus_ref(&t.io.output)?;
        let target = self.tracks.iter().position(|b| b.id == id && b.bus)?;
        if target == ti {
            return None;
        }
        if t.bus && self.raw_bus_path(target).contains(&ti) {
            return None;
        }
        Some(target)
    }

    /// Busses from bus `b` on, following each bus's output as written (stops at a repeat).
    fn raw_bus_path(&self, b: usize) -> Vec<usize> {
        let mut path = vec![b];
        let mut cur = b;
        while let Some(next) = self
            .tracks
            .get(cur)
            .and_then(|t| bus_ref(&t.io.output))
            .and_then(|id| self.tracks.iter().position(|x| x.id == id && x.bus))
        {
            if path.contains(&next) {
                break;
            }
            path.push(next);
            cur = next;
        }
        path
    }

    /// The busses a signal passes through from bus `b` to the Master, `b` first (loop-free).
    pub fn bus_path(&self, b: usize) -> Vec<usize> {
        let mut path = vec![b];
        let mut cur = b;
        while let Some(next) = self.out_bus(cur) {
            if path.contains(&next) {
                break;
            }
            path.push(next);
            cur = next;
        }
        path
    }

    /// Busses routed into each other in a loop (a file can hold that): the first bus of each
    /// loop goes to the Master instead, so what the routing shows is what plays. Returns how
    /// many routes changed.
    pub fn break_bus_loops(&mut self) -> usize {
        let mut fixed = 0;
        for i in 0..self.tracks.len() {
            let names_bus = self.tracks[i].bus
                && bus_ref(&self.tracks[i].io.output)
                    .is_some_and(|id| self.tracks.iter().any(|b| b.id == id && b.bus));
            if names_bus && self.out_bus(i).is_none() {
                self.tracks[i].io.output = "Master".into();
                fixed += 1;
            }
        }
        fixed
    }

    /// Add a stereo bus track (after the other tracks).
    pub fn add_bus(&mut self) -> usize {
        let n = self.tracks.iter().filter(|t| t.bus).count();
        let i = self.add_track(true);
        let t = &mut self.tracks[i];
        t.bus = true;
        t.name = format!("Bus {}", n + 1);
        t.prerender = false;
        t.send.level_db = -96.0;
        i
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackSend {
    pub on: bool,
    /// Bus the send feeds ("None" until a bus exists).
    pub target: String,
    pub level_db: f32,
    pub pre_fader: bool,
}

impl Default for TrackSend {
    fn default() -> Self {
        TrackSend {
            on: false,
            target: "None".into(),
            level_db: -96.0,
            pre_fader: false,
        }
    }
}

/// The Master track: its own effects, mute, output and automation mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MasterTrack {
    pub rack: Vec<EffectSlot>,
    pub fx: RackOpts,
    pub mute: bool,
    pub solo: bool,
    pub automation: u8,
    pub output: String,
    #[serde(default)]
    pub vol_env: Vec<(f64, f32)>,
    #[serde(default)]
    pub show_vol_env: bool,
    #[serde(default)]
    pub vol_h: Vec<Handles>,
}

impl Default for MasterTrack {
    fn default() -> Self {
        MasterTrack {
            rack: vec![],
            fx: RackOpts::default(),
            mute: false,
            solo: false,
            automation: 1,
            output: "Default Output".into(),
            vol_env: vec![],
            show_vol_env: false,
            vol_h: vec![],
        }
    }
}

/// The metronome row: a click on every beat (accented on the first of the bar).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metronome {
    pub on: bool,
    pub bpm: f32,
    pub beats: u32,
    pub volume_db: f32,
    pub pan: f32,
    pub mute: bool,
}

impl Default for Metronome {
    fn default() -> Self {
        Metronome {
            on: false,
            bpm: 120.0,
            beats: 4,
            volume_db: -6.0,
            pan: 0.0,
            mute: false,
        }
    }
}

/// Track index used by the Effects Rack for the Master track.
pub const MASTER_INDEX: usize = usize::MAX;

/// Height of a minimised track.
pub const MIN_TRACK_H: f32 = 30.0;

impl Track {
    /// Effect automation follows its effect when the rack's order changes: `map(old slot)` is
    /// the effect's new slot, or `None` when it is gone (its automation goes with it).
    pub fn remap_fx_automation(&mut self, map: impl Fn(usize) -> Option<usize>) {
        let rekey = |key: &str| -> Option<Option<String>> {
            let (slot, path) = fx_place(key)?;
            Some(map(slot).map(|n| format!("fx.{n}.{path}")))
        };
        let sel = self.auto.sel.clone();
        let mut sel_new = None;
        self.auto.params.retain_mut(|p| match rekey(&p.key) {
            None => true,
            Some(None) => false,
            Some(Some(k)) => {
                if p.key == sel {
                    sel_new = Some(k.clone());
                }
                p.key = k;
                true
            }
        });
        match (rekey(&sel), sel_new) {
            (Some(_), Some(k)) => self.auto.sel = k,
            (Some(None), _) => {
                self.auto.sel.clear();
                if self.auto.param == 2 {
                    self.auto.param = 0;
                }
            }
            _ => {}
        }
    }

    /// The setting the lane `key` moves, as it is now, with the name of its effect (none for the
    /// track's own).
    pub fn setting(&self, key: &str) -> Option<(String, Setting)> {
        if let Some((_, label, lo, hi)) = TRACK_LANES.into_iter().find(|l| l.0 == key) {
            let value = match key {
                "mute" => f32::from(self.mute),
                "rack.in" => self.fx.in_db,
                "rack.out" => self.fx.out_db,
                "rack.mix" => self.fx.mix,
                _ => f32::from(self.fx.power),
            };
            return Some((String::new(), Setting { label: label.into(), value, range: Reach::Knob(lo, hi) }));
        }
        let (name, shown, mut s) = if let Some(path) = key.strip_prefix("eq.") {
            let eq = crate::dsp::Effect::ParametricEq { bands: self.eq.clone(), master_db: self.eq_master };
            (eq.name().to_string(), "Track EQ", eq.setting(path)?)
        } else {
            let (slot, path) = fx_place(key)?;
            let e = &self.rack.get(slot)?.effect;
            (e.name().to_string(), e.name(), e.setting(path)?)
        };
        s.label = format!("{shown}: {}", s.label);
        Some((name, s))
    }

    /// The setting lane `p` moves. None: there is none, it is one of another effect than the lane was
    /// made for, or the lane's keyframes are in another unit: an old Bit Crusher's rate in Hz, which is a
    /// Rate Divide now and has another range (ISSUES #1014).
    fn lane_setting(&self, p: &AutoParam) -> Option<Setting> {
        let old = crate::craftfx::is_old_rate;
        self.setting(&p.key)
            .filter(|(fx, s)| (fx_place(&p.key).is_none() || *fx == p.fx_name) && (p.env.is_empty() || old(&p.label) == old(&s.label)))
            .map(|(_, s)| s)
    }

    /// The name and the range of lane `p`, by the rule at `AutoParam`: with keyframes its own; without,
    /// what its setting has now, as far as its value is now too.
    pub fn lane_look(&self, p: &AutoParam) -> LaneLook {
        if !p.env.is_empty() {
            return LaneLook { label: p.label.clone(), min: p.min, max: p.max, value: None };
        }
        let now = self.lane_setting(p);
        let value = now.as_ref().map(|s| s.value).filter(|v| v.is_finite());
        let (min, max) = now.as_ref().and_then(Setting::shown_range).unwrap_or_else(|| crate::dsp::reaching(p.last_known(), value));
        LaneLook { label: now.map_or_else(|| p.label.clone(), |s| s.label), min, max, value }
    }

    /// The lane for the setting `key`, made when there is none yet. None: the track has no such
    /// setting.
    pub fn lane_for(&mut self, key: &str) -> Option<usize> {
        if let Some(i) = self.auto.params.iter().position(|p| p.key == key) {
            return Some(i);
        }
        let (fx, s) = self.setting(key)?;
        let (lo, hi) = s.range.known().unwrap_or((0.0, 1.0));
        Some(self.auto.param_mut(key, &s.label, &fx, lo, hi))
    }

    /// Lane `i` gets a keyframe, or just got one: its name and range are its own from the first one on,
    /// and the range grows by the rule at `AutoParam`: to as far as the setting goes (not its value now;
    /// ISSUES #1001, #1017), or, while nobody knows that, to the values `asked` for (ISSUES #988). Where
    /// only a knob says it, also to `played`, what the lane played before it was cleared to be drawn
    /// anew (ISSUES #995). What is on the lane plays on as it did (ISSUES #1003, #1013), but for the stretches
    /// beside `new`, the keyframe that came, where the lane had others already (`curves::keep_played`). Returns
    /// the range.
    pub fn settle_lane(&mut self, i: usize, asked: &[f32], played: &[f32], new: Option<&mut usize>) -> (f32, f32) {
        let p = &self.auto.params[i];
        let look = self.lane_look(p);
        let was = (look.min, look.max);
        let range = self.lane_setting(p).map(|s| s.range);
        let known = range.and_then(Reach::known);
        let reach = known.unwrap_or(p.last_known());
        let more = match range {
            Some(Reach::Knob(..)) => played,
            Some(Reach::Unknown) => asked,
            _ => &[],
        };
        let now = crate::dsp::reaching(was, more.iter().copied().chain(known.into_iter().flat_map(|(lo, hi)| [lo, hi])));
        let p = &mut self.auto.params[i];
        if let Some(k) = new.as_ref().and_then(|at| p.env.get_mut(**at)) {
            k.1 = crate::audio::fit(k.1, now.0, now.1);
        }
        let outside = p.env.iter().any(|k| !(was.0..=was.1).contains(&k.1));
        if (now != was || outside) && !p.binary() {
            curves::keep_played(&mut p.env, &mut p.hs, was, |line| curves::lane_tolerance(line, was.0, was.1), new);
        }
        (p.label, p.min, p.max, p.reach) = (look.label, now.0, now.1, (reach != now).then_some(reach));
        now
    }

    /// The track as a session file holds it: every lane on a plug-in's setting says how far the plug-in
    /// lets it go, for when the session is opened before the plug-in is found (ISSUES #1002, #1016). (A
    /// knob always says it itself.)
    pub fn for_file(&self) -> Track {
        let mut t = self.clone();
        for (p, q) in self.auto.params.iter().zip(&mut t.auto.params) {
            match self.lane_setting(p).map(|s| s.range) {
                Some(Reach::Knob(..)) => q.reach = None,
                Some(Reach::Own(lo, hi)) if lo.is_finite() && hi.is_finite() => {
                    if p.env.is_empty() {
                        (q.min, q.max) = (lo, hi);
                    }
                    q.reach = ((q.min, q.max) != (lo, hi)).then_some((lo, hi));
                }
                _ => {}
            }
        }
        t
    }

    /// The lanes of a session just opened, whatever its file held: both ranges are numbers, the lowest
    /// first (ISSUES #994, #1015). Where `min..max` is none, it is as far as the setting goes, or holds
    /// the keyframes when nobody knows that or they are in another unit (ISSUES #1014). A lane still
    /// named for an old Bit Crusher's rate in Hz, on which 1.7.3 drew divides, is one of divides: it never
    /// leaves their range (ISSUES #974). An on/off lane holds 0 to 1, and no curve handles.
    fn repair_lanes(&mut self) {
        let old = crate::craftfx::is_old_rate;
        let number = |(a, b): (f32, f32)| (a.is_finite() && b.is_finite()).then(|| (a.min(b), a.max(b)));
        for i in 0..self.auto.params.len() {
            let p = &self.auto.params[i];
            let drawn = !p.env.is_empty();
            let reach = p.reach.and_then(number);
            let (mut label, mut range) = (None, number((p.min, p.max)).filter(|r| drawn || r.0 < r.1));
            if drawn
                && old(&p.label)
                && let Some((_, s)) = self.setting(&p.key).filter(|(fx, s)| *fx == p.fx_name && !old(&s.label))
                && let Reach::Own(lo, hi) = s.range
                && p.env.iter().all(|k| (lo..=hi).contains(&k.1))
            {
                (label, range) = (Some(s.label), Some((lo, hi)));
            }
            let (min, max) = range
                .or_else(|| self.lane_setting(p).and_then(|s| s.range.known()))
                .unwrap_or_else(|| crate::dsp::reaching(reach.unwrap_or((0.0, 1.0)), p.env.iter().map(|k| k.1)));
            let p = &mut self.auto.params[i];
            (p.min, p.max, p.reach) = (min, max, reach);
            if let Some(l) = label {
                p.label = l;
            }
            if p.binary() {
                p.env.iter_mut().for_each(|k| k.1 = crate::audio::fit(k.1, 0.0, 1.0));
                p.hs.iter_mut().for_each(|h| *h = Handles { hold: h.hold, ..Default::default() });
            }
        }
    }

    /// The height the track takes on screen.
    pub fn shown_height(&self) -> f32 {
        if self.hidden {
            0.0
        } else if self.minimized {
            MIN_TRACK_H
        } else {
            self.height + self.lane_height()
        }
    }
    /// Height of the open automation lane under the clips (0 when closed, and for a minimized
    /// or hidden track: neither shows its lane).
    pub fn lane_height(&self) -> f32 {
        if self.show_vol_env && !self.minimized && !self.hidden {
            self.auto.lane_h.clamp(40.0, 600.0)
        } else {
            0.0
        }
    }
    /// Recording needs an input.
    pub fn can_record(&self) -> bool {
        !self.io.input.is_empty() && self.io.input != "None"
    }
}

fn mix_stereo() -> u8 {
    1
}

fn bits32() -> u16 {
    32
}

fn default_height() -> f32 {
    96.0
}

/// Automation modes, in menu order.
pub const AUTOMATION_MODES: [&str; 5] = ["Off", "Read", "Latch", "Touch", "Write"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackIo {
    /// Recording input ("None", "Default Stereo Input", "Mono: 1"...).
    pub input: String,
    /// Where the track goes: "Master", "None", a bus ("bus:<id>"; a bus may feed another bus)
    /// or a hardware output pair ("Out 3/4").
    pub output: String,
    /// Invert the polarity of the track's output.
    pub invert: bool,
    /// Monitor the input while armed.
    pub monitor: bool,
    /// Index into AUTOMATION_MODES.
    pub automation: u8,
}

impl Default for TrackIo {
    fn default() -> Self {
        // like the original, a new track has no input until one is chosen
        TrackIo {
            input: "None".into(),
            output: "Master".into(),
            invert: false,
            monitor: false,
            automation: 1,
        }
    }
}

pub const TRACK_COLORS: [[u8; 3]; 8] = [
    [46, 160, 120],
    [60, 130, 200],
    [190, 120, 60],
    [150, 90, 190],
    [180, 70, 100],
    [90, 160, 60],
    [200, 170, 60],
    [70, 170, 180],
];

/// One selected empty span of a track's lane: from `a` to `b` seconds, where `b` is
/// infinity for the open end after the last clip. Picked with Shift+click (every span of
/// the row) or Ctrl+click (the one span clicked) on empty lane space. The span is
/// remembered as it was when picked: moving clips afterwards does not move it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GapSel {
    /// The track it belongs to, by id (not row number, so rows can be added or reordered
    /// around it without the span jumping to another track).
    pub trk: u64,
    pub a: f64,
    pub b: f64,
}

/// The most keyframes one envelope keeps from a session file: enough for any edit, while a
/// damaged or hostile file with millions ran the mix refresh out of memory (ISSUES.md #522).
pub const MAX_KEYFRAMES: usize = 20_000;

/// The largest track, clip or group id a session keeps: past 2^53 the next id overflows or
/// stops counting (REVIEW item 93, ISSUES #403).
pub const MAX_ID: u64 = 1 << 53;

/// The most keyframes a whole session keeps from a file, over every envelope of every track
/// and clip: the per-envelope limit alone let 150 clips of 20,000 curved keyframes each bring
/// back #522's 3,000,000 (ISSUES #600). Envelopes over it are thinned in proportion.
pub const MAX_SESSION_KEYFRAMES: usize = 200_000;

/// What `Session::each_envelope` calls for each envelope: its keyframes, its curve handles and the
/// range it plays in.
pub type EnvelopeVisit<'a> = dyn FnMut(&mut Vec<(f64, f32)>, &mut Vec<crate::curves::Handles>, (f32, f32)) + 'a;

/// The most bands a Track EQ keeps from a session file (each runs per sample, #518).
pub const MAX_EQ_BANDS: usize = 32;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub name: String,
    #[serde(skip)]
    pub path: Option<std::path::PathBuf>,
    pub rate: u32,
    /// Bit depth of the session (32 = float).
    #[serde(default = "bits32")]
    pub bits: u16,
    /// Master mix: 0 mono, 1 stereo, 2 5.1 (played as stereo).
    #[serde(default = "mix_stereo")]
    pub mix: u8,
    pub tracks: Vec<Track>,
    pub master_db: f32,
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub master: MasterTrack,
    #[serde(default)]
    pub metronome: Metronome,
    /// Clip groups (Clip > Group): clip id -> group id. Grouped clips select, move and delete
    /// together.
    #[serde(default)]
    pub groups: std::collections::BTreeMap<u64, u64>,
    /// Track groups (a foldable folder of adjacent tracks; not the clip groups above). Their
    /// members are side by side in `tracks` (`normalize_track_groups`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub track_groups: Vec<crate::tgroups::TrackGroup>,
    /// The Master track is the one selected (its effects show in the Effects Rack).
    #[serde(skip)]
    pub master_selected: bool,
    #[serde(skip)]
    pub cursor: f64,
    #[serde(skip)]
    pub view: (f64, f64),
    #[serde(skip)]
    pub selection: Option<(f64, f64)>,
    #[serde(skip)]
    pub selected_track: usize,
    #[serde(skip)]
    pub selected_clip: Option<u64>,
    /// Clips selected in the Multitrack area: a plain click selects one, Ctrl+click toggles
    /// the clicked clip in the set (Shift+click takes the whole row: `select_row_clips`).
    #[serde(skip)]
    pub selected_clips: Vec<u64>,
    /// Tracks picked by clicking their headers (by id): a plain click picks one, Ctrl+click
    /// adds or takes away one, Shift+click picks every track from the current one; Delete
    /// removes them. A click in the clips' area lets them go.
    #[serde(skip)]
    pub picked_tracks: Vec<u64>,
    /// Empty spans selected in the Multitrack area with Shift+click or Ctrl+click on
    /// empty lane space: Shift takes every span of the clicked row, Ctrl toggles the one
    /// clicked. Cleared together with the clips (a plain click resets both).
    #[serde(skip)]
    pub selected_gaps: Vec<GapSel>,
    #[serde(skip)]
    pub dirty: bool,
    /// Fingerprint of the content when it was last saved or opened: a change that is undone,
    /// or a control that only "touches" the session, doesn't leave it asking to be saved.
    #[serde(skip)]
    pub saved_fp: Option<u64>,
    #[serde(skip)]
    pub revision: u64,
    #[serde(skip)]
    pub next_id: u64,
    /// This open session's identity for the running app (a new one for every session made or
    /// opened, kept by its clones): work that waits, such as a .sesx save at the compatibility
    /// question, checks it still has the same session.
    #[serde(skip, default = "next_session_uid")]
    pub uid: u64,
}

/// A fresh `Session::uid`.
pub fn next_session_uid() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// What one undo step of a session holds: the tracks (clips, envelopes, effects, automation
/// lanes), the master track (its effects and automation), the clip groups, the markers and the
/// metronome (REVIEW item 138: Ctrl+Z undid an earlier edit and left a tempo change).
#[derive(Clone, Debug, PartialEq)]
pub struct HistState {
    pub tracks: Vec<Track>,
    pub master: MasterTrack,
    pub master_db: f32,
    pub groups: std::collections::BTreeMap<u64, u64>,
    /// The track groups, never folded here: folding is a view setting (`tgroups::hist_groups`).
    pub track_groups: Vec<crate::tgroups::TrackGroup>,
    pub markers: Vec<Marker>,
    pub metronome: Metronome,
}

/// Every effect of these tracks, their clips and the Master.
pub fn slots_mut<'a>(tracks: &'a mut [Track], master: &'a mut MasterTrack) -> impl Iterator<Item = &'a mut EffectSlot> {
    let on_tracks = tracks.iter_mut().flat_map(|t| t.rack.iter_mut().chain(t.clips.iter_mut().flat_map(|c| &mut c.rack)));
    master.rack.iter_mut().chain(on_tracks)
}

impl Session {
    /// This session's content as an undo step.
    pub fn hist_state(&self) -> HistState {
        HistState {
            tracks: self.tracks.clone(),
            master: self.master.clone(),
            master_db: self.master_db,
            groups: self.groups.clone(),
            track_groups: crate::tgroups::hist_groups(&self.track_groups),
            markers: self.markers.clone(),
            metronome: self.metronome.clone(),
        }
    }

    /// The tracks' ids, in their order.
    pub fn track_ids(&self) -> Vec<u64> {
        self.tracks.iter().map(|t| t.id).collect()
    }

    /// Put an undo step's content back.
    pub fn set_hist_state(&mut self, h: &HistState) {
        self.tracks = h.tracks.clone();
        self.master = h.master.clone();
        self.master_db = h.master_db;
        self.groups = h.groups.clone();
        // a group keeps its folding: undo never folds or unfolds one (like the track heights)
        let folded: std::collections::HashSet<u64> =
            self.track_groups.iter().filter(|g| g.folded).map(|g| g.id).collect();
        self.track_groups = h.track_groups.clone();
        for g in self.track_groups.iter_mut() {
            g.folded = folded.contains(&g.id);
        }
        self.markers = h.markers.clone();
        self.metronome = h.metronome.clone();
        self.touch();
    }

    pub fn new(name: &str, rate: u32, n_tracks: usize) -> Self {
        let mut s = Session {
            name: name.to_string(),
            path: None,
            rate,
            bits: 32,
            mix: 1,
            tracks: vec![],
            master_db: 0.0,
            markers: vec![],
            master: MasterTrack::default(),
            metronome: Metronome::default(),
            groups: Default::default(),
            track_groups: vec![],
            master_selected: false,
            cursor: 0.0,
            view: (0.0, 60.0),
            selection: None,
            selected_track: 0,
            selected_clip: None,
            selected_clips: vec![],
            picked_tracks: vec![],
            selected_gaps: vec![],
            dirty: false,
            saved_fp: None,
            revision: 1,
            next_id: 1,
            uid: next_session_uid(),
        };
        for _ in 0..n_tracks {
            s.add_track(true);
        }
        s.dirty = false;
        s
    }

    /// The clips in `id`'s group (just `id` when it has none), existing clips only.
    pub fn group_of(&self, id: u64) -> Vec<u64> {
        match self.groups.get(&id) {
            Some(g) => self
                .groups
                .iter()
                .filter(|(c, gg)| *gg == g && self.find_clip(**c).is_some())
                .map(|(c, _)| *c)
                .collect(),
            None => vec![id],
        }
    }

    /// Select `id` with the rest of its group.
    pub fn select_group_of(&mut self, id: u64) {
        let g = self.group_of(id);
        if g.len() > 1 {
            self.selected_clips = g;
            self.selected_clip = Some(id);
        }
    }

    pub fn id(&mut self) -> u64 {
        // never an overflow, whatever id a file held (REVIEW item 93)
        self.next_id = self.next_id.saturating_add(1);
        self.next_id
    }

    /// Make a session read from a file safe to play and edit (REVIEW items 34, 104, 143): a
    /// sample rate and bit depth AudioCraft supports, track heights in range, clips with a
    /// finite positive length (others are left out), sane clip times and speeds, and every
    /// effect setting at its safe value. Returns how many envelopes were thinned to
    /// `MAX_KEYFRAMES` keyframes.
    pub fn sanitize_loaded(&mut self) -> usize {
        if !(1000..=768_000).contains(&self.rate) {
            self.rate = 48000;
        }
        if !matches!(self.bits, 8 | 16 | 24 | 32) {
            self.bits = 32;
        }
        // racks no longer than the panel shows, keyframes and EQ bands within reason: a session
        // file could hold effects that played but could not be seen or removed, a band list
        // run per sample, and millions of keyframes baked on every mix refresh (#518, #522)
        // Every number is one: too large for one (1e39), it is infinity, which a save writes as none, and the
        // session did not open again (ISSUES #1015). None gets louder than it played (ISSUES #1027)
        let number = |x: &mut f32, or: f32| {
            if !x.is_finite() {
                *x = or;
            }
        };
        fn fix(slots: &mut Vec<EffectSlot>) {
            slots.truncate(crate::rack::MAX_SLOTS);
            for s in slots.iter_mut() {
                s.effect = s.effect.sanitized();
                s.mix = crate::audio::fit(s.mix, 0.0, 1.0);
            }
        }
        let t_ok = |x: f64, hi: f64| if x.is_finite() { x.max(0.0).min(hi) } else { 0.0 };
        // gains and pans as the controls allow them: a gain of 1e39 dB (infinity as f32) made
        // the whole mix infinite or NaN (REVIEW item 225): it is 0 dB. Minus infinity is silence: the
        // lowest there is
        let db = |x: f32, lo: f32, hi: f32| if x < f32::INFINITY { crate::audio::fit(x, lo, hi) } else { 0.0 };
        let pan = |x: f32| crate::audio::fit(x, -1.0, 1.0);
        let levels = |fx: &mut crate::dsp::RackOpts| {
            fx.in_db = db(fx.in_db, -96.0, 48.0);
            fx.out_db = db(fx.out_db, -96.0, 48.0);
            fx.mix = crate::audio::fit(fx.mix, 0.0, 1.0);
        };
        levels(&mut self.master.fx);
        number(&mut self.metronome.bpm, Metronome::default().bpm);
        self.master_db = db(self.master_db, TRACK_DB_MIN, TRACK_DB_MAX);
        self.metronome.volume_db = db(self.metronome.volume_db, TRACK_DB_MIN, TRACK_DB_MAX);
        self.metronome.pan = pan(self.metronome.pan);
        fix(&mut self.master.rack);
        for t in self.tracks.iter_mut() {
            t.eq.truncate(MAX_EQ_BANDS);
            // lanes of effects past the slots a rack keeps go with them (ISSUES #606)
            t.auto.params.retain(|p| {
                p.key
                    .strip_prefix("fx.")
                    .and_then(|r| r.split('.').next())
                    .and_then(|n| n.parse::<usize>().ok())
                    .is_none_or(|slot| slot < crate::rack::MAX_SLOTS)
            });
            t.volume_db = db(t.volume_db, TRACK_DB_MIN, TRACK_DB_MAX);
            t.pan = pan(t.pan);
            t.send.level_db = db(t.send.level_db, -96.0, 24.0);
            t.eq_master = db(t.eq_master, -48.0, 24.0);
            for b in t.eq.iter_mut() {
                b.gain_db = db(b.gain_db, -48.0, 48.0);
                b.freq = crate::audio::fit_or(b.freq, 10.0, 40_000.0, 1000.0);
                b.q = crate::audio::fit_or(b.q, 0.01, 100.0, 1.0);
            }
            fix(&mut t.rack);
            levels(&mut t.fx);
            t.repair_lanes();
            number(&mut t.auto.lane_h, TrackAuto::default().lane_h);
            t.height = crate::audio::fit(t.height, MIN_TRACK_H, 600.0);
            t.clips.retain(|c| c.len.is_finite() && c.len > 0.0 && c.start.is_finite() && c.offset.is_finite());
            for c in t.clips.iter_mut() {
                c.start = t_ok(c.start, 1e7);
                c.offset = t_ok(c.offset, 1e7);
                c.len = c.len.min(1e7);
                c.speed = if c.speed.is_finite() && c.speed > 0.0 { c.speed.clamp(0.1, 10.0) } else { 1.0 };
                c.fade_in = t_ok(c.fade_in, c.len);
                c.fade_out = t_ok(c.fade_out, c.len);
                c.gain_db = db(c.gain_db, -96.0, 48.0);
                fix(&mut c.rack);
                levels(&mut c.fx);
                number(&mut c.curves.fin_shape, 0.0);
                number(&mut c.curves.fout_shape, 0.0);
            }
        }
        // a long envelope keeps its shape to the end, thinned (cut, everything past the limit
        // was lost; ISSUES.md #599)
        let (mut thinned, mut total) = (0usize, 0usize);
        self.each_envelope(&mut |env, hs, range| {
            // one with a number too large plays on as it did: cut to its range (ISSUES #1027)
            if env.iter().any(|k| !k.1.is_finite()) || hs.iter().any(|h| !h.in_dv.is_finite() || !h.out_dv.is_finite()) {
                crate::curves::keep_played(env, hs, range, |_| (range.1 - range.0) * 1e-4, None);
                hs.iter_mut().flat_map(|h| [&mut h.in_dv, &mut h.out_dv]).for_each(|x| number(x, 0.0));
            }
            if crate::curves::thin(env, hs, MAX_KEYFRAMES) {
                thinned += 1;
            }
            hs.truncate(MAX_KEYFRAMES);
            total = total.saturating_add(env.len());
        });
        for c in self.tracks.iter_mut().flat_map(|t| &mut t.clips) {
            c.env.iter_mut().for_each(|k| k.1 = crate::audio::fit(k.1, -96.0, 48.0));
            c.pan_env.iter_mut().for_each(|k| k.1 = pan(k.1));
        }
        // the whole session within its limit too: every envelope keeps its share (its shape
        // thinned, never cut), at least its two ends
        if total > MAX_SESSION_KEYFRAMES {
            let share = MAX_SESSION_KEYFRAMES as f64 / total as f64;
            self.each_envelope(&mut |e, hs, _| {
                let keep = ((e.len() as f64 * share) as usize).max(2);
                if crate::curves::thin(e, hs, keep) {
                    thinned += 1;
                }
                hs.truncate(keep);
            });
        }
        self.repair_ids();
        thinned
    }

    /// The ids of a damaged or crafted file repaired, and the id counter past them all: clip group
    /// ids past `MAX_ID` get fresh small ones (clips that shared one keep sharing), as with a group
    /// id of u64::MAX every new track and clip got that same id, and deleting one removed both
    /// (ISSUES #403); so do the later ones of tracks or clips with the same id, which shared their
    /// controls (ISSUES #984). A bus keeps its id before other tracks, as outputs and sends name it
    /// by that (ISSUES #992); a repeated clip stays in its group. What is left of a deleted clip in
    /// the groups goes: a new clip given its id was in the group (ISSUES #991).
    fn repair_ids(&mut self) {
        let clips: std::collections::HashSet<u64> = self.tracks.iter().flat_map(|t| &t.clips).map(|c| c.id).collect();
        self.groups.retain(|c, _| clips.contains(c));
        let fine = |x: u64| x <= MAX_ID;
        let mut top = self
            .tracks
            .iter()
            .flat_map(|t| std::iter::once(t.id).chain(t.clips.iter().map(|c| c.id)))
            .chain(self.groups.values().copied())
            .chain(self.track_groups.iter().map(|g| g.id))
            .filter(|x| fine(*x))
            .max()
            .unwrap_or(0);
        let mut fresh: std::collections::BTreeMap<u64, u64> = Default::default();
        for g in self.groups.values_mut().filter(|g| !fine(**g)) {
            *g = *fresh.entry(*g).or_insert_with(|| {
                top += 1;
                top
            });
        }
        let mut seen = std::collections::HashSet::new();
        for bus in [true, false] {
            for t in self.tracks.iter_mut().filter(|t| t.bus == bus && !seen.insert(t.id)) {
                top += 1;
                t.id = top;
            }
        }
        seen.clear();
        for c in self.tracks.iter_mut().flat_map(|t| &mut t.clips).filter(|c| !seen.insert(c.id)) {
            top += 1;
            if let Some(g) = self.groups.get(&c.id).copied() {
                self.groups.insert(top, g);
            }
            c.id = top;
        }
        if !fine(self.next_id) || self.next_id <= top {
            self.next_id = top;
        }
    }

    /// Every keyframe envelope of the session with its curve handles: the master's volume,
    /// each track's volume, pan and parameter lanes, and each clip's volume, pan and fade curves.
    pub fn each_envelope(&mut self, f: &mut EnvelopeVisit<'_>) {
        f(&mut self.master.vol_env, &mut self.master.vol_h, (-96.0, TRACK_DB_MAX));
        for t in self.tracks.iter_mut() {
            f(&mut t.vol_env, &mut t.auto.vol_h, (-96.0, TRACK_DB_MAX));
            f(&mut t.auto.pan_env, &mut t.auto.pan_h, (-1.0, 1.0));
            for p in t.auto.params.iter_mut() {
                f(&mut p.env, &mut p.hs, (p.min, p.max));
            }
            for c in t.clips.iter_mut() {
                f(&mut c.env, &mut c.curves.env_h, (-96.0, 48.0));
                f(&mut c.pan_env, &mut c.curves.pan_h, (-1.0, 1.0));
                f(&mut c.curves.fin_pts, &mut c.curves.fin_h, (0.0, 1.0));
                f(&mut c.curves.fout_pts, &mut c.curves.fout_h, (0.0, 1.0));
            }
        }
    }

    /// A fingerprint of everything a save writes (selection, view and other UI state left out).
    pub fn content_fp(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        serde_json::to_string(self).unwrap_or_default().hash(&mut h);
        h.finish()
    }

    /// The session was just saved or opened: what it holds now is what's on disk.
    pub fn mark_saved(&mut self) {
        self.dirty = false;
        self.saved_fp = Some(self.content_fp());
    }

    /// Whether closing should ask to save: something changed and the content really differs
    /// from what was saved (or it was never saved).
    pub fn unsaved(&self) -> bool {
        self.dirty
            && self
                .saved_fp
                .map(|f| f != self.content_fp())
                .unwrap_or(true)
    }

    /// Whether closing asks about this session: unsaved, and holding something worth keeping:
    /// clips, or a mixing template (effects, a bus), or a session saved before (REVIEW item 115).
    pub fn worth_asking(&self) -> bool {
        self.unsaved()
            && (self.tracks.iter().any(|t| !t.clips.is_empty() || !t.rack.is_empty() || t.bus)
                || !self.master.rack.is_empty()
                || self.path.is_some())
    }

    pub fn touch(&mut self) {
        self.revision += 1;
        self.dirty = true;
        // every edit leaves the track groups whole (a group's members side by side, no empty
        // group); free for a session without groups
        self.normalize_track_groups();
    }

    /// Is there no clip on any track?
    pub fn is_empty(&self) -> bool {
        self.tracks.iter().all(|t| t.clips.is_empty())
    }

    /// Multitrack selection of clips: a plain click selects one clip on its own, Ctrl+click
    /// toggles the clicked clip in the set so several can be picked one by one (Shift+click
    /// takes every clip of the row instead: `select_row_clips`). The clip picked last
    /// becomes the active one (`selected_clip`), and dropping the active one hands that
    /// role to another clip still in the set. A plain click also drops the selected empty
    /// spans: the selection is then just this clip.
    pub fn select_clips(&mut self, id: u64, toggle: bool) {
        let flat: Vec<u64> = self
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter().map(|c| c.id))
            .collect();
        if !flat.contains(&id) {
            return;
        }
        if toggle {
            if self.selected_clips.contains(&id) {
                self.selected_clips.retain(|c| *c != id);
            } else {
                self.selected_clips.push(id);
            }
        } else {
            self.selected_clips = vec![id];
            self.selected_gaps.clear();
        }
        let active_still = self
            .selected_clip
            .is_some_and(|a| self.selected_clips.contains(&a));
        self.selected_clip = if self.selected_clips.is_empty() {
            None
        } else if self.selected_clips.contains(&id) {
            Some(id)
        } else if active_still {
            self.selected_clip
        } else {
            self.selected_clips.last().copied()
        };
    }

    /// Shift+click on a clip: when the clip is already picked, that one clip leaves the
    /// selection (Shift+click un-picks what is already selected, the person's rule), else
    /// every clip on that clip's track joins the selection (what is already picked stays
    /// picked, so a second row can join the same selection) and the clip clicked becomes
    /// the active one.
    pub fn select_row_clips(&mut self, id: u64) {
        let Some((tk, _)) = self.find_clip(id) else {
            return;
        };
        if self.selected_clips.contains(&id) {
            self.selected_clips.retain(|c| *c != id);
            if self.selected_clip == Some(id) {
                self.selected_clip = self.selected_clips.last().copied();
            }
            if self.selected_clips.is_empty() {
                self.selected_clip = None;
            }
            return;
        }
        for cid in self.tracks[tk].clips.iter().map(|c| c.id) {
            if !self.selected_clips.contains(&cid) {
                self.selected_clips.push(cid);
            }
        }
        self.selected_clip = Some(id);
    }

    /// The empty spans of a track's lane, in time order: before its first clip, between
    /// its clips, and after the last one out to infinity (a track without clips is one
    /// span from 0 on). Overlapping clips leave no span between them.
    pub fn gaps_on(&self, tk: usize) -> Vec<(f64, f64)> {
        let mut out = vec![];
        let Some(tr) = self.tracks.get(tk) else {
            return out;
        };
        let mut spans: Vec<(f64, f64)> = tr.clips.iter().map(|c| (c.start, c.end())).collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut prev = 0.0;
        for (a, b) in spans {
            if a > prev {
                out.push((prev, a));
            }
            prev = prev.max(b);
        }
        out.push((prev, f64::INFINITY));
        out
    }

    /// Shift+click on empty lane space: when the span clicked is already picked, that one
    /// span leaves the selection; else every empty span of that row joins the selection
    /// (the clips already picked stay picked).
    pub fn select_row_gaps(&mut self, tk: usize, t: f64) {
        let Some(trk) = self.tracks.get(tk).map(|t| t.id) else {
            return;
        };
        // the span clicked already picked: it leaves, the rest stay
        if let Some((a, b)) = self
            .gaps_on(tk)
            .into_iter()
            .find(|(a, b)| t >= *a && t < *b)
        {
            let g = GapSel { trk, a, b };
            if self.selected_gaps.contains(&g) {
                self.selected_gaps.retain(|x| *x != g);
                return;
            }
        }
        for (a, b) in self.gaps_on(tk) {
            let g = GapSel { trk, a, b };
            if !self.selected_gaps.contains(&g) {
                self.selected_gaps.push(g);
            }
        }
    }

    /// Ctrl+click on empty lane space: the span clicked joins the selection, or leaves it
    /// when it was already picked.
    pub fn toggle_gap(&mut self, tk: usize, t: f64) {
        let (Some(trk), Some((a, b))) = (
            self.tracks.get(tk).map(|t| t.id),
            self.gaps_on(tk)
                .into_iter()
                .find(|(a, b)| t >= *a && t < *b),
        ) else {
            return;
        };
        let g = GapSel { trk, a, b };
        if let Some(p) = self.selected_gaps.iter().position(|x| *x == g) {
            self.selected_gaps.remove(p);
        } else {
            self.selected_gaps.push(g);
        }
    }

    /// A fresh stereo track right below track `i` (REVIEW item 152); its index.
    pub fn add_track_below(&mut self, i: usize) -> usize {
        // below a group's member: it joins that group
        let group = self.tracks.get(i).and_then(|o| o.group);
        let at = self.add_track(true);
        let mut t = self.tracks.remove(at);
        t.group = group;
        let to = (i + 1).min(at);
        self.tracks.insert(to, t);
        self.touch();
        to
    }

    /// Remove track `i` (None when there is none): what pointed at it as a bus goes back to the
    /// Master, picks and clip selections naming it or its clips are let go, and the selected
    /// track stays the same track, or the one now at its place (REVIEW items 84, 153).
    pub fn delete_track(&mut self, i: usize) -> Option<Track> {
        if i >= self.tracks.len() {
            return None;
        }
        let t = self.tracks.remove(i);
        if t.bus {
            // nothing may point at a bus that is gone
            let key = Session::bus_name_for(t.id);
            for o in self.tracks.iter_mut() {
                if o.io.output == key {
                    o.io.output = "Master".into();
                }
                if o.send.target == key {
                    o.send.target = "None".into();
                    o.send.on = false;
                }
            }
        }
        self.picked_tracks.retain(|id| *id != t.id);
        if i < self.selected_track {
            self.selected_track -= 1;
        }
        self.selected_track = self.selected_track.min(self.tracks.len().saturating_sub(1));
        let gone = |c: &u64| t.clips.iter().any(|x| x.id == *c);
        if self.selected_clip.as_ref().is_some_and(gone) {
            self.selected_clip = None;
        }
        self.selected_clips.retain(|c| !gone(c));
        self.touch();
        Some(t)
    }

    pub fn clear_selected_clips(&mut self) {
        self.selected_clips.clear();
        self.selected_clip = None;
        self.selected_gaps.clear();
    }

    /// The clips a Move drag of `id` takes with it, each with where it sits now: the whole
    /// selection when `id` is one of the picked clips (its group joins too, so grouped
    /// clips still move together), else just `id`'s group. Several picked clips drag as
    /// one unit.
    pub fn drag_crew(&self, id: u64) -> Vec<(u64, f64, usize)> {
        let mut ids: Vec<u64> = if self.selected_clips.contains(&id) {
            self.selected_clips.clone()
        } else {
            vec![]
        };
        if !ids.contains(&id) {
            ids.push(id);
        }
        // every picked clip's group comes along, not only the dragged one's: a group never
        // splits because one of its clips was picked with another group's
        let picked = ids.clone();
        for c in picked {
            for g in self.group_of(c) {
                if !ids.contains(&g) {
                    ids.push(g);
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids.iter()
            .filter_map(|c| {
                self.find_clip(*c)
                    .map(|(tk, ci)| (*c, self.tracks[tk].clips[ci].start, tk))
            })
            .collect()
    }

    /// Drop selected clips that no longer exist (a ripple cut may have taken them); the
    /// active one hands over to another picked clip or clears.
    pub fn prune_selection(&mut self) {
        let live: Vec<u64> = self
            .selected_clips
            .iter()
            .filter(|id| self.find_clip(**id).is_some())
            .copied()
            .collect();
        self.selected_clips = live;
        if self
            .selected_clip
            .is_some_and(|a| self.find_clip(a).is_none())
        {
            self.selected_clip = self.selected_clips.last().copied();
        }
        if self.selected_clips.is_empty() {
            self.selected_clip = None;
        }
    }

    pub fn add_track(&mut self, stereo: bool) -> usize {
        let n = self.tracks.len();
        let id = self.id();
        self.tracks.push(Track {
            id,
            name: format!("Track {}", n + 1),
            volume_db: 0.0,
            pan: 0.0,
            mute: false,
            solo: false,
            arm: false,
            stereo,
            clips: vec![],
            coming: vec![],
            rack: vec![],
            fx: RackOpts::default(),
            // Preferences > Multitrack: new tracks may start pre-rendered
            prerender: crate::prefs::pre_render_default(),
            color: TRACK_COLORS[n % TRACK_COLORS.len()],
            height: crate::prefs::track_height(),
            io: TrackIo::default(),
            minimized: false,
            send: TrackSend::default(),
            eq_on: false,
            eq: crate::equi::standard_bands(),
            eq_master: 0.0,
            hidden: false,
            vol_env: vec![],
            show_vol_env: false,
            auto: TrackAuto {
                lane_h: crate::prefs::lane_height(),
                ..Default::default()
            },
            bus: false,
            group: None,
        });
        self.touch();
        n
    }

    pub fn length(&self) -> f64 {
        self.tracks
            .iter()
            .flat_map(|t| t.clips.iter())
            .map(|c| c.end())
            .fold(0.0, f64::max)
    }

    /// The clips picked: the selection, or the active clip when nothing is selected.
    pub fn picked_clip_ids(&self) -> Vec<u64> {
        if self.selected_clips.is_empty() {
            self.selected_clip.into_iter().collect()
        } else {
            self.selected_clips.clone()
        }
    }

    /// The part a mixdown or an export renders: the time selection when `selection_only` and there
    /// is one, else the whole session.
    pub fn mix_range(&self, selection_only: bool) -> (f64, f64) {
        match (selection_only, self.selection) {
            (true, Some((a, b))) if b > a => (a, b),
            _ => (0.0, self.length()),
        }
    }

    pub fn find_clip(&self, id: u64) -> Option<(usize, usize)> {
        for (ti, t) in self.tracks.iter().enumerate() {
            for (ci, c) in t.clips.iter().enumerate() {
                if c.id == id {
                    return Some((ti, ci));
                }
            }
        }
        None
    }

    pub fn clip_mut(&mut self, id: u64) -> Option<&mut Clip> {
        let (t, c) = self.find_clip(id)?;
        Some(&mut self.tracks[t].clips[c])
    }

    /// The other clips in clip `id`'s group (none when it is in no group).
    pub fn group_peers(&self, id: u64) -> Vec<u64> {
        let Some(g) = self.groups.get(&id) else { return vec![] };
        self.groups.iter().filter(|(c, x)| **c != id && *x == g).map(|(c, _)| *c).collect()
    }

    /// Each clip group's number on screen (1, 2, ... in the order of the group ids).
    pub fn group_numbers(&self) -> std::collections::BTreeMap<u64, usize> {
        let mut ids: Vec<u64> = self.groups.values().copied().collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().enumerate().map(|(i, g)| (g, i + 1)).collect()
    }

    /// Trim clip `id`'s start to `t`, and every other clip of its group by the same amount
    /// (each within its own audio; ISSUES.md #320). `file_len` gives a file's length.
    pub fn trim_group_start(&mut self, id: u64, t: f64) {
        let Some(d) = self.clip_mut(id).map(|c| c.trim_start_to(t)) else { return };
        if d.abs() < 1e-12 {
            return;
        }
        for p in self.group_peers(id) {
            if let Some(c) = self.clip_mut(p) {
                let ns = c.start + d;
                c.trim_start_to(ns);
            }
        }
    }

    /// Put back what a trim changes (start, offset, length, fades, and the envelopes it shifts)
    /// of the clips of `origin`, by id: a trim drag works from where its group was when it
    /// began, so a clip that stopped at its audio's edge doesn't drift when the drag goes back
    /// (ISSUES #344). Only those fields: a whole clip put back undid a gain or a name changed
    /// during the drag (ISSUES #733). The envelopes only when `envelopes` is set: only a left
    /// trim shifts them, so a right trim leaves them as they are (ISSUES #739).
    pub fn restore_clips(&mut self, origin: &[Clip], envelopes: bool) {
        for o in origin {
            if let Some(c) = self.clip_mut(o.id) {
                (c.start, c.offset, c.len, c.fade_in, c.fade_out) = (o.start, o.offset, o.len, o.fade_in, o.fade_out);
                if envelopes {
                    c.env.clone_from(&o.env);
                    c.pan_env.clone_from(&o.pan_env);
                    c.curves.env_h.clone_from(&o.curves.env_h);
                    c.curves.pan_h.clone_from(&o.curves.pan_h);
                }
            }
        }
    }

    /// Whether every clip of `seen` is still there with the same trim fields (start, offset,
    /// length, fades, envelopes): false once something other than the trim drag changed them.
    pub fn trim_fields_match(&self, seen: &[Clip]) -> bool {
        seen.iter().all(|o| {
            self.find_clip(o.id).is_some_and(|(a, b)| {
                let c = &self.tracks[a].clips[b];
                (c.start, c.offset, c.len, c.fade_in, c.fade_out) == (o.start, o.offset, o.len, o.fade_in, o.fade_out)
                    && c.env == o.env
                    && c.pan_env == o.pan_env
                    && c.curves.env_h == o.curves.env_h
                    && c.curves.pan_h == o.curves.pan_h
            })
        })
    }

    /// Clip `id` and the clips of its group as they are now (for `restore_clips`).
    pub fn group_snapshot(&self, id: u64) -> Vec<Clip> {
        std::iter::once(id)
            .chain(self.group_peers(id))
            .filter_map(|c| self.find_clip(c).map(|(a, b)| self.tracks[a].clips[b].clone()))
            .collect()
    }

    /// Trim clip `id`'s end to `t`, and every other clip of its group by the same amount (each
    /// within its own audio, `file_len` by file id).
    pub fn trim_group_end(&mut self, id: u64, t: f64, file_len: impl Fn(u64) -> Option<f64>) {
        let Some(fid) = self.find_clip(id).map(|(a, b)| self.tracks[a].clips[b].file_id) else { return };
        let Some(d) = self.clip_mut(id).map(|c| c.trim_end_to(t, file_len(fid))) else { return };
        if d.abs() < 1e-12 {
            return;
        }
        for p in self.group_peers(id) {
            let Some(pf) = self.find_clip(p).map(|(a, b)| self.tracks[a].clips[b].file_id) else { continue };
            let len = file_len(pf);
            if let Some(c) = self.clip_mut(p) {
                let ne = c.end() + d;
                c.trim_end_to(ne, len);
            }
        }
    }

    /// Split a clip at time t. Returns the id of the new right-hand clip.
    pub fn split_clip(&mut self, id: u64, t: f64) -> Option<u64> {
        let (ti, ci) = self.find_clip(id)?;
        let c = self.tracks[ti].clips[ci].clone();
        if t <= c.start + 0.001 || t >= c.end() - 0.001 {
            return None;
        }
        let nid = self.id();
        let left_len = t - c.start;
        let mut right = c.clone();
        right.id = nid;
        right.start = t;
        right.offset = c.offset + left_len * c.speed;
        right.len = c.len - left_len;
        right.fade_in = 0.0;
        right.curves.fin_pts.clear();
        right.curves.fin_h.clear();
        right.shift_env(left_len);
        // each half's fade within the half (ISSUES #405: a 1 s part kept an 8 s fade-in)
        right.keep_fades_apart();
        let left = &mut self.tracks[ti].clips[ci];
        left.len = left_len;
        left.fade_out = 0.0;
        left.curves.fout_pts.clear();
        left.curves.fout_h.clear();
        left.keep_fades_apart();
        if curves::has_curves(left.env.len(), &left.curves.env_h) {
            left.env = curves::bake(&left.env, &left.curves.env_h, false, 0.02);
            left.curves.env_h = vec![Handles::default(); left.env.len()];
        }
        if curves::has_curves(left.pan_env.len(), &left.curves.pan_h) {
            left.pan_env = curves::bake(&left.pan_env, &left.curves.pan_h, false, 0.002);
            left.curves.pan_h = vec![Handles::default(); left.pan_env.len()];
        }
        self.tracks[ti].clips.insert(ci + 1, right);
        // the right half stays in the left half's group (ISSUES.md #520)
        if let Some(g) = self.groups.get(&id).copied() {
            self.groups.insert(nid, g);
        }
        self.touch();
        Some(nid)
    }

    /// Build a playback snapshot using a lookup from file id to audio data.
    pub fn snapshot(&self, lookup: &dyn Fn(u64) -> Option<Arc<AudioData>>) -> Mix {
        self.snapshot_with(lookup, &|_| None)
    }

    /// Like [`Session::snapshot`]; `pre(track id)` returns the pre-rendered part of a track (its
    /// clips, clip effects and track effects, before the fader): inside that range the track
    /// plays the rendered audio, everywhere else it plays live.
    pub fn snapshot_with(
        &self,
        lookup: &dyn Fn(u64) -> Option<Arc<AudioData>>,
        pre: &dyn Fn(u64) -> Option<PreRange>,
    ) -> Mix {
        // mute and solo as played: a track's own or its group's (`track_mute_solo`); without
        // groups exactly the tracks' own
        let mute_solo = self.track_mute_solo();
        let any_solo = mute_solo.iter().any(|m| m.1);
        // a bus id -> its index in the mix (busses are mixed after the tracks feeding them)
        let bus_at = |name: &str, own: u64| -> Option<usize> {
            let id = bus_ref(name)?;
            (id != own)
                .then(|| self.tracks.iter().position(|b| b.id == id && b.bus))
                .flatten()
        };
        // a soloed bus keeps the tracks that feed it playing (into it): soloing a bus never
        // leaves it with nothing to play
        // (through busses feeding busses: Drums -> Drum Group -> Mix Bus)
        let soloed_downstream = |b: usize| self.bus_path(b).iter().any(|i| mute_solo[*i].1);
        let tracks = self
            .tracks
            .iter()
            .enumerate()
            .map(|(ti, t)| {
                let (t_mute, t_solo) = mute_solo[ti];
                let vol = undb(t.volume_db);
                let pan = t.pan.clamp(-1.0, 1.0);
                let pre_range = if t.prerender { pre(t.id) } else { None };
                let out_bus = self.out_bus(ti);
                let send_bus = if t.bus || !t.send.on { None } else { bus_at(&t.send.target, t.id) };
                let feeds_out = !t.bus && out_bus.is_some_and(soloed_downstream);
                let feeds_send = send_bus.is_some_and(soloed_downstream);
                let (clips, rack, fx): (Vec<MixClip>, Vec<EffectSlot>, RackOpts) = {
                    {
                        let fades = effective_fades(t);
                        let hidden = hidden_ranges(t, &fades);
                        let clips = t
                            .clips
                            .iter()
                            .zip(fades)
                            .zip(hidden)
                            .filter(|((c, _), _)| !c.muted)
                            .filter_map(|((c, (fin, fout, xin, xout)), hidden)| {
                                Some(MixClip {
                                    hidden,
                                    data: lookup(c.file_id)?,
                                    start: c.start,
                                    offset: c.offset,
                                    len: c.len,
                                    gain: undb(c.gain_db),
                                    fade_in: fin,
                                    fade_out: fout,
                                    xin,
                                    xout,
                                    env: c.baked_env(0.01),
                                    id: c.id,
                                    pan_env: c.baked_pan(0.001),
                                    // shaping points win; otherwise the handle's up/down shape
                                    fin_curve: if c.curves.fin_pts.is_empty() {
                                        default_fade_table(xin, c.curves.fin_shape)
                                    } else {
                                        fade_table(&c.curves.fin_pts, &c.curves.fin_h)
                                    },
                                    fout_curve: if c.curves.fout_pts.is_empty() {
                                        default_fade_table(xout, c.curves.fout_shape)
                                    } else {
                                        fade_table(&c.curves.fout_pts, &c.curves.fout_h)
                                    },
                                    speed: if c.speed.is_finite() && c.speed > 0.0 {
                                        c.speed
                                    } else {
                                        1.0
                                    },
                                    rack: c.rack.clone(),
                                    fx: c.fx.clone(),
                                })
                            })
                            .collect();
                        (clips, played_rack(t), t.fx.clone())
                    }
                };
                let polarity = if t.io.invert { -1.0 } else { 1.0 };
                let rack_len_before_eq = rack.len();
                // the Track EQ runs after the track's effects
                let mut rack = rack;
                if t.eq_on && !t.eq.is_empty() {
                    rack.push(EffectSlot::new(crate::dsp::Effect::ParametricEq {
                        bands: t.eq.clone(),
                        master_db: t.eq_master,
                    }));
                }
                MixTrack {
                    id: t.id,
                    clips,
                    gain_l: polarity * vol * (1.0 - pan).min(1.0),
                    gain_r: polarity * vol * (1.0 + pan).min(1.0),
                    // a track sent nowhere ("None") is silent; busses stay audible while
                    // other tracks are soloed (they carry the soloed tracks' sends), and a
                    // track feeding a soloed bus plays into it
                    audible: !t_mute
                        && (t.bus || !any_solo || t_solo || feeds_out || feeds_send)
                        && t.io.output != "None",
                    // only its send is heard: it feeds a soloed bus that way, and is not
                    // soloed itself
                    send_only: any_solo && !t.bus && !t_solo && !feeds_out && feeds_send,
                    rack,
                    fx,
                    mono: !t.stereo,
                    vol_env: curves::bake_within(&t.vol_env, &t.auto.vol_h, 0.01, -96.0, TRACK_DB_MAX),
                    automation: t.io.automation,
                    pan_env: curves::bake_within(&t.auto.pan_env, &t.auto.pan_h, 0.001, -1.0, 1.0),
                    vol,
                    polarity,
                    extra: track_mix_auto(t, rack_len_before_eq),
                    pre: pre_range,
                    direct: output_pair(&t.io.output),
                    bus: t.bus,
                    // a bus may go on into another bus (never in a loop)
                    to_bus: out_bus,
                    send: send_bus.map(|b| (b, undb(t.send.level_db), t.send.pre_fader)),
                }
            })
            .collect();
        let m = &self.metronome;
        let metronome = if m.on && !m.mute {
            let g = undb(m.volume_db);
            let p = m.pan.clamp(-1.0, 1.0);
            Some(Click {
                bpm: m.bpm.clamp(20.0, 400.0),
                beats: m.beats.clamp(1, 16),
                gain_l: g * (1.0 - p).min(1.0),
                gain_r: g * (1.0 + p).min(1.0),
            })
        } else {
            None
        };
        Mix {
            tracks,
            master: if self.master.mute {
                0.0
            } else {
                undb(self.master_db)
            },
            master_env: curves::bake_within(&self.master.vol_env, &self.master.vol_h, 0.01, -96.0, TRACK_DB_MAX),
            master_automation: self.master.automation,
            length: self.length(),
            master_rack: self.master.rack.clone(),
            master_fx: self.master.fx.clone(),
            metronome,
            mono_out: self.mix == 0,
        }
    }
}

/// An on/off lane as played: curve handles mean nothing there, but a keyframe set to Hold
/// keeps its value until the next keyframe's time (a step, not a ramp), as on any other lane.
fn hold_steps(env: &[(f64, f32)], hs: &[curves::Handles]) -> Vec<(f64, f32)> {
    let mut out = Vec::with_capacity(env.len() * 2);
    for (i, &(t, v)) in env.iter().enumerate() {
        if i > 0 && hs.get(i - 1).is_some_and(|h| h.hold) {
            out.push((t, env[i - 1].1));
        }
        out.push((t, v));
    }
    out
}

/// The track's rack as it plays. A lane drawn on an old Bit Crusher's rate in Hz goes on in Hz
/// after a Rate Divide took that setting's place: it drives the old setting (ISSUES #929, #967).
fn played_rack(t: &Track) -> Vec<EffectSlot> {
    let mut rack = t.rack.clone();
    if t.io.automation != 0 {
        for p in t.auto.params.iter().filter(|p| !p.env.is_empty()) {
            if let Some((slot, path)) = fx_place(&p.key)
                && let Some(crate::dsp::Effect::Plugin { params, .. }) = rack.get_mut(slot).map(|s| &mut s.effect).filter(|e| e.name() == p.fx_name)
            {
                crate::craftfx::follow_old_rate(params, path, &p.label, p.env[0].1);
            }
        }
    }
    rack
}

/// The parameter automation a track plays (nothing while its automation mode is Off). `eq_slot`
/// is where the Track EQ sits in the played rack (after the track's own effects).
fn track_mix_auto(t: &Track, eq_slot: usize) -> MixAuto {
    let mut m = MixAuto::default();
    if t.io.automation == 0 {
        return m;
    }
    for p in &t.auto.params {
        if p.env.is_empty() {
            continue;
        }
        let env = p.played();
        match p.key.as_str() {
            "mute" => m.mute = env,
            "rack.in" => m.rack_in = env,
            "rack.out" => m.rack_out = env,
            "rack.mix" => m.rack_mix = env,
            "rack.power" => m.rack_power = env,
            k => {
                if let Some(path) = k.strip_prefix("eq.") {
                    if t.eq_on {
                        m.fx.push((
                            eq_slot,
                            "Parametric Equalizer".into(),
                            path.to_string(),
                            env,
                        ));
                    }
                } else if let Some((slot, path)) = fx_place(k) {
                    m.fx.push((slot, p.fx_name.clone(), path.to_string(), env));
                }
            }
        }
    }
    m
}

/// The fades actually used for each clip of a track: `(fade_in, fade_out, in_is_crossfade,
/// out_is_crossfade)`. Where two clips partly overlap, a side still on automatic gets a balanced
/// (equal-power) crossfade spanning the whole overlap, from the later clip's start to the earlier
/// clip's end. Dragging a fade handle switches that side to the dragged length.
pub fn effective_fades(t: &Track) -> Vec<(f64, f64, bool, bool)> {
    let mut v: Vec<(f64, f64, bool, bool)> = t
        .clips
        .iter()
        .map(|c| (c.fade_in, c.fade_out, false, false))
        .collect();
    // Preferences > Multitrack Clips > Automatic crossfades: off keeps plain fades only
    if !crate::prefs::auto_crossfade() {
        return v;
    }
    // each clip is compared only with those starting inside it, found in start order (every
    // pair was compared: seconds per edit with tens of thousands of clips; REVIEW item 109).
    // Where several pairs touch one fade, the one later in the list wins, as before.
    let (order, starts) = by_start(t);
    let mut out_by: Vec<Option<usize>> = vec![None; t.clips.len()];
    let mut in_by: Vec<Option<usize>> = vec![None; t.clips.len()];
    for (i, a) in t.clips.iter().enumerate() {
        if a.muted {
            continue;
        }
        let from = starts.partition_point(|s| *s <= a.start);
        for &j in order[from..].iter().take_while(|&&j| t.clips[j].start < a.end()) {
            let b = &t.clips[j];
            if i == j || b.muted {
                continue;
            }
            // a starts first and ends inside b: a partial overlap
            if a.start < b.start && a.end() > b.start + 1e-9 && a.end() < b.end() {
                out_by[i] = Some(out_by[i].map_or(j, |k| k.max(j)));
                in_by[j] = Some(in_by[j].map_or(i, |k| k.max(i)));
            }
        }
    }
    for i in 0..t.clips.len() {
        if let Some(j) = out_by[i] {
            let (a, b) = (&t.clips[i], &t.clips[j]);
            if a.auto_out {
                v[i].1 = (a.end() - b.start).min(a.len);
            }
            v[i].3 = true;
        }
        if let Some(k) = in_by[i] {
            let (a, b) = (&t.clips[k], &t.clips[i]);
            if b.auto_in {
                v[i].0 = (a.end() - b.start).min(b.len);
            }
            v[i].2 = true;
        }
    }
    v
}

/// A track's clip indices in start order, and their starts in that order.
fn by_start(t: &Track) -> (Vec<usize>, Vec<f64>) {
    let mut order: Vec<usize> = (0..t.clips.len()).collect();
    order.sort_by(|&x, &y| t.clips[x].start.total_cmp(&t.clips[y].start).then(x.cmp(&y)));
    let starts = order.iter().map(|&i| t.clips[i].start).collect();
    (order, starts)
}

/// A fade shaped by points, as a dense straight-line table (fraction, gain) for playback; empty
/// when the fade has no points (the plain curve is used).
pub fn fade_table(pts: &[(f64, f32)], hs: &[Handles]) -> Vec<(f64, f32)> {
    if pts.is_empty() {
        return vec![];
    }
    let (full, fh) = curves::fade_full(pts, hs);
    // straight segments with the smoothing preference off, as `fade_gain` (ISSUES #530)
    curves::bake(&full, &fh, crate::prefs::smooth_fade_points(), 0.0005)
}

/// Fade gain at `x` through a fade: its point table when it has one, else the plain curve.
#[inline]
pub fn fade_at(table: &[(f64, f32)], x: f64, crossfade: bool) -> f32 {
    if table.is_empty() {
        fade_curve(x, crossfade)
    } else {
        env_db(table, x.clamp(0.0, 1.0)).clamp(0.0, 1.0)
    }
}

/// A fade's gain with its shape (see `ClipCurves::fin_shape`): the plain curve bent up or down.
pub fn shaped_fade(x: f64, crossfade: bool, shape: f32) -> f32 {
    let g = fade_curve(x, crossfade);
    let s = crate::audio::fit_or(shape, -1.0, 1.0, 0.0);
    if s.abs() < 1e-3 {
        return g;
    }
    let k = if s > 0.0 {
        1.0 / (1.0 + 3.0 * s)
    } else {
        1.0 + 3.0 * -s
    };
    g.max(0.0).powf(k)
}

/// A shaped fade as a table for playback (empty when it is the plain curve).
pub fn shape_table(crossfade: bool, shape: f32) -> Vec<(f64, f32)> {
    if !shape.is_finite() || shape.abs() < 1e-3 {
        return vec![];
    }
    (0..=128)
        .map(|k| {
            let x = k as f64 / 128.0;
            (x, shaped_fade(x, crossfade, shape))
        })
        .collect()
}

/// Fade gain at position `x` (0..1 through the fade): balanced for crossfades, linear otherwise.
#[inline]
pub fn fade_curve(x: f64, crossfade: bool) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if crossfade {
        (x * std::f64::consts::FRAC_PI_2).sin() as f32
    } else {
        x as f32
    }
}

pub struct MixClip {
    pub data: Arc<AudioData>,
    pub start: f64,
    pub offset: f64,
    pub len: f64,
    pub gain: f32,
    pub fade_in: f64,
    pub fade_out: f64,
    /// The fades are crossfades (balanced curves).
    pub xin: bool,
    pub xout: bool,
    pub env: Vec<(f64, f32)>,
    pub id: u64,
    pub pan_env: Vec<(f64, f32)>,
    pub rack: Vec<EffectSlot>,
    pub fx: RackOpts,
    pub speed: f64,
    /// Fades shaped by points (empty: the plain curve).
    pub fin_curve: Vec<(f64, f32)>,
    pub fout_curve: Vec<(f64, f32)>,
    /// Stretches of session time where this clip lies under a later one and is not heard
    /// (Preferences > Multitrack Clips > Play overlapped portions of clips, off).
    pub hidden: Vec<(f64, f64)>,
}

/// A fade's table when it has no points: its own shape, or for an unshaped crossfade the
/// default crossfade curve (Preferences > Multitrack Clips): equal power is the built-in
/// curve (empty table), linear and logarithmic are tables.
pub fn default_fade_table(crossfade: bool, shape: f32) -> Vec<(f64, f32)> {
    if crossfade && (!shape.is_finite() || shape.abs() < 1e-3) {
        match crate::prefs::crossfade_curve() {
            1 => return vec![(0.0, 0.0), (1.0, 1.0)],
            2 => {
                // even steps in decibels from -48 dB, then down to silence at the very start
                return (0..=32)
                    .map(|k| {
                        let x = k as f64 / 32.0;
                        let g = if k == 0 {
                            0.0
                        } else {
                            crate::audio::undb((x as f32 - 1.0) * 48.0)
                        };
                        (x, g)
                    })
                    .collect();
            }
            _ => {}
        }
    }
    shape_table(crossfade, shape)
}

/// For each clip of a track, where it is hidden under a later clip that is not crossfaded
/// with it, when overlapped portions are not played (otherwise nothing is hidden). The later
/// start is on top; for the same start, the one later in the list.
pub fn hidden_ranges(t: &Track, fades: &[(f64, f64, bool, bool)]) -> Vec<Vec<(f64, f64)>> {
    let mut out = vec![vec![]; t.clips.len()];
    if crate::prefs::play_overlap() {
        return out;
    }
    // only the clips starting inside each one, found in start order (REVIEW item 109), and
    // taken in list order as before
    let (order, starts) = by_start(t);
    for (i, a) in t.clips.iter().enumerate() {
        if a.muted {
            continue;
        }
        let from = starts.partition_point(|s| *s < a.start - 1e-9);
        let mut near: Vec<usize> = order[from..].iter().copied().take_while(|&j| t.clips[j].start < a.end()).collect();
        near.sort_unstable();
        for j in near {
            let b = &t.clips[j];
            if i == j || b.muted {
                continue;
            }
            let on_top = b.start > a.start + 1e-9 || ((b.start - a.start).abs() <= 1e-9 && j > i);
            if !on_top {
                continue;
            }
            let (s, e) = (b.start.max(a.start), b.end().min(a.end()));
            if e <= s + 1e-9 {
                continue;
            }
            // a crossfade between the two plays both, as it should
            let crossfaded = fades.get(i).map(|f| f.3).unwrap_or(false)
                && fades.get(j).map(|f| f.2).unwrap_or(false)
                && b.start > a.start
                && b.end() > a.end();
            if !crossfaded {
                out[i].push((s, e));
            }
        }
    }
    out
}

pub struct MixTrack {
    /// The session track's id (what keeps per-track state with its track when tracks move).
    pub id: u64,
    pub clips: Vec<MixClip>,
    pub gain_l: f32,
    pub gain_r: f32,
    pub audible: bool,
    pub rack: Vec<EffectSlot>,
    pub fx: RackOpts,
    pub mono: bool,
    /// Fader automation in session seconds; 0 dB when empty.
    pub vol_env: Vec<(f64, f32)>,
    /// Automation mode index; Off ignores the envelope.
    pub automation: u8,
    /// Pan automation (-1 left .. 1 right); empty = the fixed pan in `gain_l` / `gain_r`.
    pub pan_env: Vec<(f64, f32)>,
    pub vol: f32,
    pub polarity: f32,
    /// Mute, rack and effect-setting automation.
    pub extra: MixAuto,
    /// The track's pre-rendered audio (clips and effects before the fader), played instead of
    /// the live clips and rack for every block it covers.
    pub pre: Option<PreRange>,
    /// Played straight out of a hardware output pair (its first channel, 0-based) instead of
    /// through the Master. Only live playback routes it; mixdowns and exports keep every track.
    pub direct: Option<usize>,
    /// A bus track: mixed after the others, with what they feed it added to its own clips.
    pub bus: bool,
    /// The bus (its index in the mix) this track's output goes to instead of the Master.
    pub to_bus: Option<usize>,
    /// The send: (bus index, gain, before the fader).
    pub send: Option<(usize, f32, bool)>,
    /// Only the send is heard (the track feeds a soloed bus through it, and is not soloed).
    pub send_only: bool,
}

/// The hardware output pair a track output name picks ("Out 3/4" -> channel 2), if any.
pub fn output_pair(name: &str) -> Option<usize> {
    let n = name.trim().to_ascii_lowercase();
    let rest = n.strip_prefix("out ")?;
    let first: usize = rest.split('/').next()?.trim().parse().ok()?;
    (first >= 1).then(|| first - 1)
}

/// A track's volume range in dB, the same everywhere it can be set: the track header's knob,
/// the Properties panel, the mixer's fader and the MCP assistants' set_track tool.
pub const TRACK_DB_MIN: f32 = -60.0;
pub const TRACK_DB_MAX: f32 = 15.0;

/// Frames in one shared piece of a pre-render (two render blocks).
pub const PRE_CHUNK: usize = 8192;

/// A contiguous pre-rendered stretch of one track, in shared pieces of [`PRE_CHUNK`] frames
/// (only the last may be shorter), so a growing render reaches playback without copying.
#[derive(Clone, Debug, Default)]
pub struct PreRange {
    /// Session time of the first frame.
    pub start: f64,
    pub rate: u32,
    pub chunks: Vec<Arc<[Vec<f32>; 2]>>,
}

impl PreRange {
    pub fn frames(&self) -> usize {
        match self.chunks.last() {
            Some(l) => (self.chunks.len() - 1) * PRE_CHUNK + l[0].len(),
            None => 0,
        }
    }
    /// Session time just after the last rendered frame.
    pub fn end(&self) -> f64 {
        self.start + self.frames() as f64 / self.rate.max(1) as f64
    }
    /// True when every frame of `[t0, t1)` is rendered.
    pub fn covers(&self, t0: f64, t1: f64) -> bool {
        !self.chunks.is_empty() && t0 >= self.start - 1e-9 && t1 <= self.end() + 1e-9
    }
    /// The rendered frame at session time `t` (left, right); silence outside.
    #[inline]
    pub fn frame_at(&self, t: f64) -> (f32, f32) {
        let x = (t - self.start) * self.rate as f64;
        if x < -0.5 {
            return (0.0, 0.0);
        }
        let i = (x + 0.5) as usize;
        let (c, o) = (i / PRE_CHUNK, i % PRE_CHUNK);
        match self.chunks.get(c) {
            Some(ch) if o < ch[0].len() && o < ch[1].len() => (ch[0][o], ch[1][o]),
            _ => (0.0, 0.0),
        }
    }
}

impl MixTrack {
    /// The track's left/right gain at session time `t` (pan automation when it is read).
    #[inline]
    fn gains(&self, t: f64) -> (f32, f32) {
        if self.pan_env.is_empty() || self.automation == 0 {
            return (self.gain_l, self.gain_r);
        }
        let p = env_db(&self.pan_env, t).clamp(-1.0, 1.0);
        (
            self.polarity * self.vol * (1.0 - p).min(1.0),
            self.polarity * self.vol * (1.0 + p).min(1.0),
        )
    }
}

pub struct Mix {
    pub tracks: Vec<MixTrack>,
    pub master: f32,
    /// Master fader automation and mode.
    pub master_env: Vec<(f64, f32)>,
    pub master_automation: u8,
    pub length: f64,
    pub master_rack: Vec<EffectSlot>,
    pub master_fx: RackOpts,
    pub metronome: Option<Click>,
    /// A mono session: both outputs carry the same (summed) signal.
    pub mono_out: bool,
}

/// Metronome settings as heard.
#[derive(Clone, Copy, Debug)]
pub struct Click {
    pub bpm: f32,
    pub beats: u32,
    pub gain_l: f32,
    pub gain_r: f32,
}

impl Click {
    /// The click's sample at time `t` (seconds): a short decaying tone on every beat, higher
    /// and louder on the first beat of the bar.
    pub fn at(&self, t: f64) -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        let beat_len = 60.0 / self.bpm.max(1.0) as f64;
        let beat = (t / beat_len).floor();
        let since = t - beat * beat_len;
        if since > 0.05 {
            return 0.0;
        }
        let accent = (beat as i64).rem_euclid(self.beats.max(1) as i64) == 0;
        let f = if accent { 1600.0 } else { 1000.0 };
        let a = if accent { 0.9 } else { 0.6 };
        (a * (-since * 90.0).exp() * (2.0 * std::f64::consts::PI * f * since).sin()) as f32
    }
}

#[inline]
pub fn sample_at(d: &AudioData, ch: usize, t: f64) -> f32 {
    // no channels (a damaged file), or a time past the end, infinite or NaN (an offset or
    // speed from a session file, REVIEW item 41): silence, never a cast that saturates
    let Some(c) = d.ch.get(ch.min(d.channels().saturating_sub(1))) else {
        return 0.0;
    };
    let x = t * d.rate as f64;
    if !(x >= 0.0 && x < c.len() as f64) {
        return 0.0;
    }
    let i = x as usize;
    if i + 1 >= c.len() {
        return if i < c.len() { c[i] } else { 0.0 };
    }
    let f = (x - i as f64) as f32;
    c[i] * (1.0 - f) + c[i + 1] * f
}

/// Per-track chain cache kept by the renderer between blocks.
#[derive(Default)]
pub struct ChainCache {
    /// Live playback: worker threads that render tracks beside the audio thread (made by
    /// `sync` on the interface thread; ISSUES #799). None renders every track here.
    pub(crate) pool: Option<LivePool>,
    pub chains: Vec<(Vec<EffectSlot>, Chain)>,
    /// The Master track's effects.
    pub master: (Vec<EffectSlot>, Chain),
    /// Clip effect chains by clip id.
    pub clips: std::collections::HashMap<u64, (Vec<EffectSlot>, Chain)>,
    pub rate: f32,
    /// The scratch buffers the tracks rendered on this thread use, lent for each render
    /// (`Scratch::lent`) and put back after.
    scratch: Scratch,
    /// Live playback only: tracks with a hardware output pair go into `direct` (one buffer per
    /// device channel) instead of the Master. Offline renders leave this off, so a mixdown or
    /// an export always holds every track.
    pub route_direct: bool,
    pub direct: Vec<Vec<f32>>,
    /// The pre-roll's own direct-output buffers (its sound is not played): kept between blocks,
    /// so a pre-roll never sizes them anew on the audio thread (ISSUES.md #487).
    pre_direct: Vec<Vec<f32>>,
    /// The output channels the device has (live playback sets it); a track sent to a pair
    /// past them plays through the Master.
    pub out_channels: usize,
    /// What each bus receives this block (by its index in the mix).
    pub bus_in: Vec<[Vec<f32>; 2]>,
    /// Per track: the delay that keeps its output and its send in step when the busses on one
    /// way to the Master delay the sound more than those on the other (see `path_offsets`).
    /// Each slot remembers whose track it holds (by id): a track deleted or moved never leaves
    /// its held-back sound to another.
    pub path_delays: Vec<(u64, Delay, Delay)>,
    /// The effects have been fed the audio before the play position (see `preroll`); false
    /// after a flush, so playing from a new place first runs the delayed effects up to it.
    pub primed: bool,
    /// Frames of the read-ahead already fed since the flush (live playback feeds it a block at
    /// a time; REVIEW item 25), and a buffer for it kept between blocks.
    pub pre_done: usize,
    pre_buf: Vec<Vec<f32>>,
    /// Live playback of a loop (start, end): what the tracks read ahead for delay
    /// compensation wraps to the loop's start, so their delayed effects are fed the loop's
    /// beginning, never what follows its end (REVIEW item 46).
    pub loop_range: Option<(f64, f64)>,
    /// Offline renders (export, mixdown): the tracks' own sound renders on several cores.
    /// Live playback leaves this off (the audio thread starts no threads).
    pub parallel: bool,
    /// Each track's block buffer, kept between blocks.
    track_bufs: Vec<Vec<Vec<f32>>>,
    /// The render's per-block lists (read-ahead, delays, order), kept between blocks: made
    /// every block, they allocated on the audio thread (REVIEW item 24).
    rs: RenderLists,
    /// Lists for `max_lead` (asked through `&self`).
    lead_scratch: std::cell::RefCell<Vec<usize>>,
    lead_scratch2: std::cell::RefCell<Vec<usize>>,
    /// The pool's workers were still rendering when a block's time ran out (`LivePool::render`):
    /// that block went out silent, and until they finish every block does, touching nothing of
    /// the cache their tracks use (their chains, buffers and the block's lists; ISSUES #821).
    pending: bool,
    /// The mix those late workers read, kept alive while they do (the interface may swap the
    /// playing mix meanwhile). Let go through the dropper once they finish (`free`).
    pub(crate) held_mix: Option<Arc<Mix>>,
    /// Mixes let go while the dropper's queue was full, sent again on each `free` (never freed
    /// in the callback; ISSUES #848). Never grown by `free`: the interface keeps room for a few
    /// (`top_up_copies`; ISSUES #853).
    retired: Vec<Arc<Mix>>,
    /// `held_mix` is no late block's any more: `free` found neither room in the queue nor in
    /// `retired` for it, so it stays until a later `free` (ISSUES #853).
    held_spent: bool,
    /// Times `hold_mix` grew `retired` on the audio thread since the interface last looked
    /// (`top_up_copies` says so in the console; ISSUES #857).
    retired_grew: u32,
    /// When the audio callback that renders this block began, and its buffer's time in seconds
    /// (live playback sets them; ISSUES #823): the pool's deadline counts from there.
    pub(crate) block_start: Option<Instant>,
    pub(crate) block_time: f64,
    /// Pre-roll chunks in a row the workers made late (two end the pre-roll; ISSUES #840).
    preroll_late: u32,
}

/// Room the interface keeps in `ChainCache::retired` (each playing frame) for mixes the audio
/// thread can't send to the dropper (ISSUES #853, #857).
const RETIRED_ROOM: usize = 32;

/// How long the audio thread waits for the track pool's workers on a block of `frames` at `rate`
/// Hz, in seconds from the callback's start (ISSUES #821, #839): the time the device really has
/// before it plays the block, `lead` (callback to playback) when the driver says, 90% of it and
/// never less than the block itself (a device that queues several blocks absorbs a worker's
/// jitter that a one-block cut turned into silence), but at most `MAX_LEAD_BUDGET` or four
/// blocks (some drivers count seconds of latency in, or their clocks disagree: a stalled worker
/// held the callback and the engine's lock that long; ISSUES #846); without it two blocks, at
/// least `NO_LEAD_FLOOR`. A block not done by then goes out silent.
pub(crate) fn pool_budget(frames: usize, rate: f64, lead: Option<Duration>) -> f64 {
    let block = frames as f64 / rate.max(1.0);
    match lead {
        // the floor last, so the bounds can't cross
        Some(l) => (0.9 * l.as_secs_f64()).min(MAX_LEAD_BUDGET.max(4.0 * block)).max(block),
        None => (2.0 * block).max(NO_LEAD_FLOOR),
    }
}

/// The most a block waits on the device's word, in seconds (four blocks if those are longer).
const MAX_LEAD_BUDGET: f64 = 0.050;

/// The least a block waits for the workers when the device's lead is not known (drivers give it;
/// renders outside a sound card's callback, the tests' among them, don't): a slow machine's
/// short pause no longer silences a tiny block (it did on CI at 2 ms; ISSUES #839).
const NO_LEAD_FLOOR: f64 = 0.020;

/// For tests: pre-roll chunks rendered (each is fed once; ISSUES #840).
#[cfg(test)]
pub static PREROLL_CHUNKS: AtomicUsize = AtomicUsize::new(0);

/// For tests: the cache's chains, buffers or block lists touched while late workers were still
/// rendering into them (each one a race; ISSUES #831).
#[cfg(test)]
pub static TOUCHED_WHILE_BUSY: AtomicUsize = AtomicUsize::new(0);

impl ChainCache {
    /// For tests: a touch of the chains or lists made now is counted when a worker is rendering a
    /// track (see `TOUCHED_WHILE_BUSY`), whatever `pending` says (a guard that cleared it without
    /// waiting went unseen; ISSUES #843). Nothing outside the tests.
    #[cfg(test)]
    pub(crate) fn note_touch(&self) {
        if self.pool.as_ref().is_some_and(LivePool::rendering) {
            TOUCHED_WHILE_BUSY.fetch_add(1, SeqCst);
        }
    }

    #[cfg(not(test))]
    #[inline(always)]
    pub(crate) fn note_touch(&self) {}

    /// The Master's chain, the tracks' and the clips'.
    fn every_chain(&mut self) -> impl Iterator<Item = &mut Chain> {
        let (tracks, clips) = (self.chains.iter_mut(), self.clips.values_mut());
        std::iter::once(&mut self.master).chain(tracks).chain(clips).map(|c| &mut c.1)
    }

    /// Hand the processors the effect builder made to the chains that asked (by instance), and
    /// what they leave over back to be dropped off the audio thread (REVIEW item 22).
    pub fn take_built(&mut self) {
        self.note_touch();
        crate::dsp::take_built(|tag, e, p| {
            let mut job = Err((e, p));
            for c in self.every_chain() {
                job = match job {
                    Err((e, p)) => c.take_built(tag, e, p),
                    done => done,
                };
            }
            // what is left is freed off the audio thread, settings too (REVIEW item 295)
            match job {
                Ok(left) => crate::dsp::drop_later(left),
                Err((e, left)) => {
                    crate::dsp::drop_answer_later(e, left);
                }
            }
        });
    }

    /// The live playback cache: it routes tracks sent to hardware outputs.
    pub fn live() -> Self {
        let mut c = ChainCache::default();
        c.route_direct = true;
        c.out_channels = 2;
        c.retired.reserve(RETIRED_ROOM);
        c
    }

    /// A live playback cache with `mix`'s chains made at `rate` (as `live` then `sync`).
    pub fn live_synced(mix: &Mix, rate: f32) -> Self {
        let mut c = ChainCache::live();
        c.sync(mix, rate);
        c
    }

    /// How far ahead each track's input is read so that what comes out of it is on time (delay
    /// compensation): `(own, after)` frames per track, `own` for its own effects, `after` for
    /// the bus it plays into and the Master.
    pub fn leads(&self, mix: &Mix) -> (Vec<usize>, Vec<usize>) {
        let (mut own, mut after) = (vec![], vec![]);
        self.leads_into(mix, &mut own, &mut after);
        (own, after)
    }

    /// `leads` into kept lists.
    fn leads_into(&self, mix: &Mix, own: &mut Vec<usize>, after: &mut Vec<usize>) {
        // the chains' latencies: read from their processors, which late workers may be in
        self.note_touch();
        own.clear();
        own.extend((0..mix.tracks.len()).map(|i| self.chains.get(i).map(|(_, c)| c.latency()).unwrap_or(0)));
        let master = self.master.1.latency();
        // every bus on the way to the Master delays the sound (busses can feed busses); a
        // track with a send is read ahead by the slower of its two ways, and the faster one is
        // held back to match (`path_offsets`)
        after.clear();
        after.extend(
            mix.tracks
                .iter()
                .map(|t| master + Self::chain_lat(mix, own, t.to_bus).max(t.send.map(|(b, _, _)| Self::chain_lat(mix, own, Some(b))).unwrap_or(0))),
        );
    }

    /// The delay of the busses from `start` on to the Master (each bus's own effects).
    fn chain_lat(mix: &Mix, own: &[usize], start: Option<usize>) -> usize {
        let mut sum = 0;
        let mut next = start;
        let mut hops = 0;
        while let Some(b) = next.filter(|_| hops < mix.tracks.len()) {
            sum += own.get(b).copied().unwrap_or(0);
            next = mix.tracks.get(b).and_then(|x| x.to_bus);
            hops += 1;
        }
        sum
    }

    /// Per track, frames to hold back (its output, its send) so both arrive at the Master in
    /// step: the way with fewer delaying busses waits for the other.
    /// The track's own rack counts on both ways, except for a pre-fader send taken before a
    /// post-fader rack (it skips the rack, so it waits for the rack's latency too).
    pub fn path_offsets(mix: &Mix, own: &[usize]) -> Vec<(usize, usize)> {
        let mut out = vec![];
        Self::path_offsets_into(mix, own, &mut out);
        out
    }

    /// `path_offsets` into a kept list.
    fn path_offsets_into(mix: &Mix, own: &[usize], out: &mut Vec<(usize, usize)>) {
        out.clear();
        out.extend(mix.tracks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let o = own.get(i).copied().unwrap_or(0);
                let co = Self::chain_lat(mix, own, t.to_bus);
                match t.send {
                    Some((b, _, pre_send)) => {
                        let cs = Self::chain_lat(mix, own, Some(b));
                        let tap = pre_send && !t.fx.pre_fader;
                        let most = o + co.max(cs);
                        let out_total = o + co;
                        let send_total = if tap { cs } else { o + cs };
                        (most - out_total, most - send_total)
                    }
                    None => (0, 0),
                }
            }));
    }

    /// The longest read-ahead of any track (asked every block of a pre-roll: worked out in the
    /// kept lists, nothing allocated; REVIEW item 24).
    pub fn max_lead(&self, mix: &Mix) -> usize {
        let mut own = std::mem::take(&mut *self.lead_scratch.borrow_mut());
        let mut after = std::mem::take(&mut *self.lead_scratch2.borrow_mut());
        self.leads_into(mix, &mut own, &mut after);
        let m = own.iter().zip(&after).map(|(o, a)| o + a).max().unwrap_or(0);
        *self.lead_scratch.borrow_mut() = own;
        *self.lead_scratch2.borrow_mut() = after;
        m
    }

    /// Feed the delayed effects the audio just before `t0`, so playback or a render starting
    /// there has every track on time from its first frame. Once per flush.
    pub fn preroll(&mut self, mix: &Mix, rate: f32, t0: f64, tmp: &mut Vec<Vec<f32>>, peaks: &mut Vec<[f32; 2]>) {
        while !self.preroll_step(mix, rate, t0, tmp, peaks, usize::MAX) {}
    }

    /// One part of the pre-roll, at most `most` frames: true once it is all fed (then playback
    /// renders from `t0`). Live playback feeds a block's worth per callback, so a chain with a
    /// long latency delays the start a little instead of rendering it all in the first
    /// callback, which dropped out (REVIEW item 25).
    pub fn preroll_step(
        &mut self,
        mix: &Mix,
        rate: f32,
        t0: f64,
        tmp: &mut Vec<Vec<f32>>,
        peaks: &mut Vec<[f32; 2]>,
        most: usize,
    ) -> bool {
        if self.primed {
            return true;
        }
        // the workers still on an earlier block: nothing of theirs is read (the chains'
        // latencies included) and the read-ahead waits for them (ISSUES #830)
        if !self.free() {
            return false;
        }
        let lead = self.max_lead(mix);
        if self.pre_done >= lead {
            self.primed = true;
            self.pre_done = 0;
            return true;
        }
        let n = (lead - self.pre_done).min(most.max(1));
        let from = t0 - (lead - self.pre_done) as f64 / rate.max(1.0) as f64;
        let mut buf = std::mem::take(&mut self.pre_buf);
        // the pre-roll's own direct buffers stand in for the real ones (with an empty list
        // `render_mix` sized them anew on every block, ISSUES.md #487)
        let pre = std::mem::take(&mut self.pre_direct);
        let direct = std::mem::replace(&mut self.direct, pre);
        // its sound is not played: the workers have the chunk's own time, however short the
        // callback (a 64-frame callback's cut silenced every chunk; ISSUES #840)
        let block_time = self.block_time;
        self.block_time = block_time.max(n as f64 / f64::from(rate.max(1.0)));
        #[cfg(test)]
        PREROLL_CHUNKS.fetch_add(1, SeqCst);
        render_mix(mix, self, rate, from, n, &mut buf, tmp, peaks);
        self.block_time = block_time;
        self.pre_direct = std::mem::replace(&mut self.direct, direct);
        self.pre_buf = buf;
        // a chunk the workers made late is fed once all the same (they finish it; the tracks on
        // this thread skip it), never twice, so the pre-roll always moves on; two late chunks
        // in a row end it and playback starts (ISSUES #840)
        self.pre_done += n;
        self.preroll_late = if self.pending { self.preroll_late + 1 } else { 0 };
        if self.pre_done >= lead || self.preroll_late >= 2 {
            self.primed = true;
            self.pre_done = 0;
            self.preroll_late = 0;
            return true;
        }
        false
    }

    /// Feed the read-ahead again from the start (a jump to another place).
    pub fn reprime(&mut self) {
        self.primed = false;
        self.pre_done = 0;
        self.preroll_late = 0;
    }

    /// Play without the read-ahead (scrubbing).
    pub fn skip_preroll(&mut self) {
        self.primed = true;
        self.pre_done = 0;
        self.preroll_late = 0;
    }

    /// Blocks that went out silent because of the workers, since the last look (see
    /// `PoolInner::late`).
    pub fn take_late(&self) -> usize {
        self.pool.as_ref().map_or(0, LivePool::take_late)
    }

    /// Whether the pool's workers are still late with a block (see `pending`).
    pub fn workers_late(&self) -> bool {
        self.pending
    }

    /// Tracks whose render failed since the last look (see `LivePool::take_failed`).
    pub fn take_failed(&self) -> usize {
        self.pool.as_ref().map_or(0, LivePool::take_failed)
    }

    /// Whether the pool's workers are still rendering a late block, so nothing of theirs (the
    /// chains, buffers, block lists, the mix) may be touched (ISSUES #821, #838). The one test
    /// of it.
    pub fn workers_busy(&self) -> bool {
        self.pending && self.pool.as_ref().is_some_and(LivePool::busy)
    }

    /// Whether the cache may be changed now: false while the workers are busy (see
    /// `workers_busy`); else a late block is over, and the mix held for it goes to the dropper
    /// (never freed on the audio thread; ISSUES #841), or waits in `retired` or as a spent hold
    /// while its queue is full (#848, #853). Never waits: the interface does what it can't do
    /// now on a later frame, and the audio thread plays a silent block.
    pub(crate) fn free(&mut self) -> bool {
        if self.workers_busy() {
            return false;
        }
        self.pending = false;
        // (put back where it was taken from: no room is made here)
        while let Some(m) = self.retired.pop() {
            if let Err(m) = crate::dsp::drop_mix_later(m) {
                self.retired.push(m);
                break;
            }
        }
        if let Some(m) = self.held_mix.take() {
            match crate::dsp::drop_mix_later(m) {
                Ok(()) => {}
                Err(m) if self.retired.len() < self.retired.capacity() => self.retired.push(m),
                Err(m) => self.held_mix = Some(m),
            }
        }
        self.held_spent = self.held_mix.is_some();
        self.note_touch();
        true
    }

    /// For tests: room left in `retired` before it would grow.
    #[cfg(test)]
    pub fn retired_room(&self) -> usize {
        self.retired.capacity() - self.retired.len()
    }

    /// For tests: `retired` filled with `m` (as a full dropper's queue leaves it) to `left` short
    /// of its capacity.
    #[cfg(test)]
    pub fn fill_retired(&mut self, m: &Arc<Mix>, left: usize) {
        while self.retired.len() + left < self.retired.capacity() {
            self.retired.push(m.clone());
        }
    }

    /// For tests: see `retired_grew`.
    #[cfg(test)]
    pub fn retired_grew(&self) -> u32 {
        self.retired_grew
    }

    /// Keep `m` alive for the workers late with a block of it (they read it through a plain
    /// pointer; ISSUES #821, #830). Only ever a new hold: one already held is the mix the late
    /// workers read (a later mix, set while they were still busy, played no block of its own),
    /// and it goes once they finish (`free`, before any new block; ISSUES #841, #845). Only a
    /// spent hold (`held_spent`) gives way to `m`, into `retired`: that grows here only when the
    /// dropper's queue stayed full and the interface made no room over many late blocks (#853).
    pub(crate) fn hold_mix(&mut self, m: &Arc<Mix>) {
        if self.held_spent {
            self.held_spent = false;
            if let Some(spent) = self.held_mix.take_if(|h| !Arc::ptr_eq(h, m)) {
                if self.retired.len() == self.retired.capacity() {
                    self.retired_grew += 1;
                }
                self.retired.push(spent);
            }
        }
        if self.held_mix.is_none() {
            self.held_mix = Some(m.clone());
        }
    }

    /// Wait until no worker is rendering, `LivePool::SETTLE_LIMIT` at most, then `free`: false
    /// when one still is. Only where the cache goes away (its `Drop`, the exit) and in the
    /// tests: everything else uses `free` and never waits (ISSUES #832, #838).
    #[must_use]
    pub fn settle(&mut self) -> bool {
        if self.pool.as_ref().is_some_and(|p| !p.settle()) {
            return false;
        }
        self.free()
    }

    /// At exit: late workers are waited for however long they take (the plug-in chains must end
    /// before their modules' exits; a cache left for a worker kept them), and the console says
    /// so past the first second (ISSUES #843).
    pub fn settle_at_exit(&mut self) {
        if self.settle() {
            return;
        }
        crate::console::log(crate::console::Level::Warn, "playback", "Waiting for the track workers to finish before closing.");
        while !self.settle() {}
    }

    /// Every chain's missing copies made (interface thread, every playing frame; see
    /// `Chain::top_up_copies`). Workers still on a late block: nothing now; the next frame
    /// after they finish fills them (ISSUES #832).
    pub fn top_up_copies(&mut self) {
        if !self.free() {
            return;
        }
        // room for mixes the audio thread's `free` can't send, and a word when it had to grow
        // (ISSUES #853, #857)
        self.retired.reserve(RETIRED_ROOM);
        let grew = std::mem::take(&mut self.retired_grew);
        if grew > 0 {
            crate::console::log(crate::console::Level::Warn, "playback", &format!("The audio thread made room {grew} time(s) for mixes the effect dropper couldn't take (its queue was full)."));
        }
        for c in self.every_chain() {
            c.top_up_copies();
        }
    }

    /// Playback of `mix` is to start at `t`: each effect whose lanes stand elsewhere there than it was made with
    /// takes their values and starts afresh, so it doesn't glide to them in the first moments heard (a fade-in's
    /// start was loud; ISSUES #1051). UI thread; nothing while the workers are busy (see `free`).
    pub fn start_lanes(&mut self, mix: &Mix, t: f64) {
        for (track, slot, effect) in self.lanes_to_start(mix, t) {
            let (rack, chain) = &mut self.chains[track];
            chain.restart(rack[slot].uid, &effect);
            chain.auto_last.clear();
            rack[slot].effect = effect;
        }
    }

    /// What `start_lanes` would set: the track, the slot and its effect at `t`.
    pub fn lanes_to_start(&mut self, mix: &Mix, t: f64) -> Vec<(usize, usize, crate::dsp::Effect)> {
        if !self.free() {
            return vec![];
        }
        let mut out = vec![];
        for (track, (lanes, (rack, _))) in mix.tracks.iter().map(|t| &t.extra.fx).zip(&self.chains).enumerate() {
            for (slot, s) in rack.iter().enumerate().filter(|(i, _)| lanes.iter().any(|l| l.0 == *i)) {
                let mut effect = s.effect.clone();
                for (_, name, path, env) in lanes.iter().filter(|l| l.0 == slot) {
                    if effect.name() == name {
                        effect.set_auto_param(path, env_db(env, t));
                    }
                }
                if effect != s.effect {
                    out.push((track, slot, effect));
                }
            }
        }
        out
    }

    /// Clear every track, clip and master effect's held sound (see `Chain::flush`).
    /// Nothing while the workers are busy (see `free`; the engine flushes on a later frame).
    pub fn flush(&mut self) {
        if !self.free() {
            return;
        }
        self.primed = false;
        self.pre_done = 0;
        self.preroll_late = 0;
        for (_, a, b) in self.path_delays.iter_mut() {
            a.clear();
            b.clear();
        }
        self.every_chain().for_each(Chain::flush);
    }

    /// The rack a chain is to hold for `rack` and its `lanes`; None when it (`held`) holds it
    /// already. The lanes set the chain's own copy of the rack, and what they set stays as they
    /// left it: compared with the rack as given, every edit elsewhere (a fader) looked like a
    /// change of the rack, which put the automated settings back (ISSUES #486) and built the
    /// processors of the slow ones again (ISSUES #954).
    /// `start`: the chain is to play from there, so the lanes stand at their values there (ISSUES #1051).
    fn due(held: &(Vec<EffectSlot>, Chain), rack: &[EffectSlot], lanes: &[FxAuto], start: Option<f64>) -> Option<Vec<EffectSlot>> {
        let (had, chain) = held;
        if (start.is_none() || lanes.is_empty()) && crate::dsp::same_instances(had, rack) {
            return None;
        }
        let mut want = rack.to_vec();
        if let Some(t) = start {
            for (slot, name, path, env) in lanes {
                want.get_mut(*slot).filter(|s| s.effect.name() == name).map(|s| s.effect.set_auto_param(path, env_db(env, t)));
            }
            return Some(want);
        }
        // (another list of lanes: its values belong to other slots)
        if !lanes.is_empty() && chain.auto_key == lanes_key(lanes) {
            let mut had = had.clone();
            for (slot, name, path, _) in lanes {
                if let (Some(w), Some(h)) = (want.get_mut(*slot), had.get_mut(*slot))
                    && w.uid == h.uid
                    && w.effect.name() == name.as_str()
                    && w.effect.same_kind(&h.effect)
                    && let (Some(to), Some(from)) = (w.effect.num_mut(path), h.effect.num_mut(path))
                {
                    *to = *from;
                }
            }
        }
        (!crate::dsp::same_instances(had, &want)).then_some(want)
    }

    /// The processors `sync_with` will need for `mix` at `rate`; None while late workers are busy
    /// (`Ready::unknown`).
    pub fn wants(&mut self, mix: &Mix, rate: f32) -> Option<Vec<Want>> {
        if !self.free() {
            return None;
        }
        let same_rate = (self.rate - rate).abs() <= 0.5;
        let none = (vec![], Chain::default());
        let mut out = vec![];
        let mut ask = |held: Option<&(Vec<EffectSlot>, Chain)>, rack: &[EffectSlot], lanes: &[FxAuto]| {
            let held = held.filter(|_| same_rate).unwrap_or(&none);
            if let Some(want) = Self::due(held, rack, lanes, None) {
                out.extend(held.1.wants(&want, rate, 2));
            }
        };
        ask(Some(&self.master), &mix.master_rack, &[]);
        for (i, t) in mix.tracks.iter().enumerate() {
            ask(self.chains.get(i), &t.rack, &t.extra.fx);
            for c in t.clips.iter().filter(|c| c.rack.iter().any(|s| s.enabled)) {
                ask(self.clips.get(&c.id), &c.rack, &[]);
            }
        }
        Some(out)
    }

    /// `sync_with`, every processor made here: a cache that isn't playing.
    pub fn sync(&mut self, mix: &Mix, rate: f32) -> bool {
        self.sync_with(mix, rate, &mut Ready::default())
    }

    /// Bring the chains in line with `mix` (interface thread), with the processors of `ready`.
    /// False while late workers are busy (see `free`): the caller asks again on a later frame
    /// (ISSUES #832, #838). A cache that is not playing never is.
    pub fn sync_with(&mut self, mix: &Mix, rate: f32, ready: &mut Ready) -> bool {
        self.sync_from(mix, rate, ready, None)
    }

    /// `sync_with` for a cache that is to play from `start`.
    fn sync_from(&mut self, mix: &Mix, rate: f32, ready: &mut Ready, start: Option<f64>) -> bool {
        if !self.free() {
            return false;
        }
        // a track that failed is tried again with the new mix (ISSUES #833)
        if let Some(p) = self.pool.as_ref() {
            p.clear_failed();
        }
        // live playback of more than one track: the workers that render tracks beside the audio
        // thread, made here on the interface thread, once (ISSUES #799)
        if self.route_direct && self.pool.is_none() && mix.tracks.len() > 1 {
            self.pool = LivePool::new(crate::par::threads().saturating_sub(1).min(LivePool::MAX_WORKERS));
        }
        if (self.rate - rate).abs() > 0.5 {
            // clip chains too: one kept with an unchanged rack played at the old rate (REVIEW 44)
            let master = std::mem::take(&mut self.master);
            self.chains.drain(..).chain(self.clips.drain().map(|c| c.1)).chain([master]).for_each(|c| ready.free(c.1));
            self.rate = rate;
        }
        let mut bring = |held: &mut (Vec<EffectSlot>, Chain), rack: &[EffectSlot], lanes: &[FxAuto]| {
            if let Some(want) = Self::due(held, rack, lanes, start) {
                held.1.update_with(&want, rate, ready);
                held.0 = want;
            }
        };
        bring(&mut self.master, &mix.master_rack, &[]);
        self.chains.resize_with(self.chains.len().max(mix.tracks.len()), || (vec![], Chain::new(&[], rate)));
        for (i, t) in mix.tracks.iter().enumerate() {
            bring(&mut self.chains[i], &t.rack, &t.extra.fx);
            // another list of lanes: every lane is applied again (REVIEW item 298)
            let key = lanes_key(&t.extra.fx);
            let c = &mut self.chains[i].1;
            if c.auto_key != key {
                c.auto_last.clear();
                c.auto_key = key;
            }
        }
        // clip chains: create/update the ones in use, drop the rest
        let mut live = std::collections::HashSet::new();
        for t in &mix.tracks {
            for c in t.clips.iter().filter(|c| c.rack.iter().any(|s| s.enabled)) {
                live.insert(c.id);
                bring(self.clips.entry(c.id).or_default(), &c.rack, &[]);
            }
        }
        self.chains.drain(mix.tracks.len()..).for_each(|c| ready.free(c.1));
        self.clips.extract_if(|id, _| !live.contains(id)).for_each(|c| ready.free(c.1.1));
        // the delay lines a send needs, made here (never in the audio thread): room for the
        // delay now and half a second more, so a latency that grows while playing still fits
        let (own, _) = self.leads(mix);
        let offs = Self::path_offsets(mix, &own);
        if self.path_delays.len() < mix.tracks.len() {
            self.path_delays.resize_with(mix.tracks.len(), Default::default);
        }
        let spare = (rate as usize / 2).max(1);
        for (i, t) in mix.tracks.iter().enumerate() {
            if t.send.is_some() {
                let (a, b) = offs.get(i).copied().unwrap_or((0, 0));
                let slot = &mut self.path_delays[i];
                slot.1.reserve(a + spare);
                slot.2.reserve(b + spare);
            }
        }
        true
    }
}

/// Time `x` in a loop `wrap` (start, end) played over and over: past the end it comes round from
/// the start again (a track's read-ahead and a send's delayed part, REVIEW item 46).
#[inline]
fn loop_time(wrap: Option<(f64, f64)>, x: f64) -> f64 {
    match wrap {
        Some((ls, le)) if le > ls && x >= le => ls + (x - le).rem_euclid(le - ls),
        _ => x,
    }
}

/// Render `n` stereo frames starting at time `t0` at `rate` into `out` (2 channels).
#[allow(clippy::too_many_arguments)] // the audio thread's buffers, passed in so it never allocates
pub fn render_mix(
    mix: &Mix,
    cache: &mut ChainCache,
    rate: f32,
    t0: f64,
    n: usize,
    out: &mut Vec<Vec<f32>>,
    tmp: &mut Vec<Vec<f32>>,
    track_peaks: &mut Vec<[f32; 2]>,
) {
    out.resize(2, vec![]);
    for c in out.iter_mut() {
        c.clear();
        c.resize(n, 0.0);
    }
    // the pool's workers are still on an earlier block: this one is silent and leaves the
    // cache alone (their chains, buffers and lists) until they finish (ISSUES #821)
    if !cache.free() {
        if let Some(p) = cache.pool.as_ref() {
            p.count_late();
        }
        for b in cache.direct.iter_mut() {
            b.fill(0.0);
        }
        return;
    }
    if cache.route_direct {
        cache.take_built();
    }
    tmp.resize(2, vec![]);
    track_peaks.resize(mix.tracks.len(), [0.0; 2]);
    if cache.route_direct {
        let need = mix
            .tracks
            .iter()
            .filter_map(|t| t.direct)
            .map(|c| c + 2)
            .max()
            .unwrap_or(0);
        cache.direct.resize(need, vec![]);
        for b in cache.direct.iter_mut() {
            b.clear();
            b.resize(n, 0.0);
        }
    }
    let dt = 1.0 / rate as f64;
    let _t1 = t0 + n as f64 * dt;
    let mut rs = std::mem::take(&mut cache.rs);
    cache.leads_into(mix, &mut rs.lead_own, &mut rs.lead_after);
    ChainCache::path_offsets_into(mix, &rs.lead_own, &mut rs.offsets);
    let (lead_own, lead_after, offsets) = (&rs.lead_own, &rs.lead_after, &rs.offsets);
    if cache.path_delays.len() < mix.tracks.len() {
        cache.path_delays.resize_with(mix.tracks.len(), Default::default);
    }
    // busses last, so everything sent to them this block is in
    let any_bus = mix.tracks.iter().any(|t| t.bus);
    if any_bus {
        cache.bus_in.resize(mix.tracks.len(), [vec![], vec![]]);
        for b in cache.bus_in.iter_mut() {
            for c in b.iter_mut() {
                c.clear();
                c.resize(n, 0.0);
            }
        }
    }
    let mut order = std::mem::take(&mut rs.order);
    order.clear();
    if any_bus {
        // a bus feeding another renders before it: the more busses still ahead of it on the
        // way to the Master, the earlier
        let depth = |i: usize| {
            let mut d = 0;
            let mut next = mix.tracks[i].to_bus;
            while let Some(b) = next.filter(|_| d < mix.tracks.len()) {
                d += 1;
                next = mix.tracks.get(b).and_then(|x| x.to_bus);
            }
            d
        };
        let mut busses = std::mem::take(&mut rs.busses);
        busses.clear();
        busses.extend((0..mix.tracks.len()).filter(|i| mix.tracks[*i].bus));
        busses.sort_by_key(|i| std::cmp::Reverse(depth(*i)));
        order.extend((0..mix.tracks.len()).filter(|i| !mix.tracks[*i].bus));
        order.extend_from_slice(&busses);
        rs.busses = busses;
    } else {
        order.extend(0..mix.tracks.len());
    }
    let mut plain = std::mem::take(&mut rs.plain);
    plain.clear();
    plain.extend(order.iter().copied().filter(|i| !mix.tracks[*i].bus));
    let mut bufs = std::mem::take(&mut cache.track_bufs);
    bufs.resize_with(order.len(), Vec::new);
    let mut slot_of = std::mem::take(&mut rs.slot_of);
    slot_of.clear();
    slot_of.resize(mix.tracks.len(), 0);
    for (slot, ti) in order.iter().enumerate() {
        slot_of[*ti] = slot;
    }
    let mut sigs = std::mem::take(&mut rs.sigs);
    sigs.clear();
    sigs.resize_with(mix.tracks.len(), || None);
    let parallel = cache.parallel && crate::par::threads() > 1 && plain.len() > 1;
    if !parallel {
        // live playback: the tracks the pool may render (no plug-ins, no clip effects) on its
        // workers and this thread together (ISSUES #799); the rest one after another here, with
        // the cache's own chains and buffers, nothing gathered into lists (REVIEW item 24)
        let mut par = std::mem::take(&mut rs.par);
        par.clear();
        if cache.pool.is_some() {
            par.extend(plain.iter().copied().filter(|&ti| {
                let plugins = cache.chains.get(ti).is_some_and(|(r, _)| r.iter().any(|s| matches!(s.effect, crate::dsp::Effect::Plugin { .. } | crate::dsp::Effect::Imported { .. })));
                let clip_fx = mix.tracks[ti].clips.iter().any(|c| cache.clips.contains_key(&c.id));
                !plugins && !clip_fx
            }));
        }
        let pooled = par.len() >= 2;
        if pooled && let Some(pool) = cache.pool.as_ref() {
            let ctx = BlockCtx {
                mix,
                rate,
                t0,
                n,
                lead_own: (lead_own.as_ptr(), lead_own.len()),
                lead_after: (lead_after.as_ptr(), lead_after.len()),
                tracks: (par.as_ptr(), par.len()),
                chains: (cache.chains.as_mut_ptr(), cache.chains.len()),
                bufs: (bufs.as_mut_ptr(), bufs.len()),
                slot_of: (slot_of.as_ptr(), slot_of.len()),
                sigs: (sigs.as_mut_ptr(), sigs.len()),
                live: cache.route_direct,
                wrap: cache.loop_range,
                #[cfg(test)]
                tests: crate::dsp::test_switches(),
            };
            let mut scratch = cache.scratch.lent(cache.route_direct, cache.loop_range);
            // from the callback's start, for the time the device has (`Shared::render_from`); a
            // render outside a callback from now, for the block's own budget
            let deadline = match cache.block_start {
                Some(start) => start + Duration::from_secs_f64(cache.block_time),
                None => Instant::now() + Duration::from_secs_f64(pool_budget(n, f64::from(rate), None)),
            };
            let done = pool.render(ctx, &mut scratch, deadline);
            cache.scratch = scratch;
            if !done {
                // past the deadline with workers still rendering: the block goes out silent and
                // every list goes back untouched (the workers still write into them); the next
                // blocks wait for them (ISSUES #821)
                cache.pending = true;
                rs.par = par;
                cache.track_bufs = bufs;
                (rs.order, rs.plain, rs.slot_of, rs.sigs) = (order, plain, slot_of, sigs);
                cache.rs = rs;
                for c in out.iter_mut() {
                    c.fill(0.0);
                }
                for b in cache.direct.iter_mut() {
                    b.fill(0.0);
                }
                return;
            }
        }
        let mut scratch = cache.scratch.lent(cache.route_direct, cache.loop_range);
        for &ti in plain.iter() {
            if pooled && par.contains(&ti) {
                continue;
            }
            let slot = slot_of[ti];
            let chain = cache.chains.get_mut(ti);
            let sig = track_signal(mix, ti, rate, t0, n, lead_own, lead_after, chain, &mut cache.clips, &mut scratch, &mut bufs[slot], None);
            sigs[ti] = Some(sig);
        }
        cache.scratch = scratch;
        rs.par = par;
    } else {
        // each plain track's chains, apart from every other track's
        let mut chains: Vec<Option<&mut (Vec<EffectSlot>, Chain)>> = cache.chains.iter_mut().map(Some).collect();
        let mut slots: Vec<Option<&mut Vec<Vec<f32>>>> = bufs.iter_mut().map(Some).collect();
        let mut work: Vec<(usize, TrackChains, &mut Vec<Vec<f32>>)> = Vec::new();
        for &ti in &plain {
            let own: std::collections::HashMap<u64, (Vec<EffectSlot>, Chain)> =
                mix.tracks[ti].clips.iter().filter_map(|c| cache.clips.remove(&c.id).map(|e| (c.id, e))).collect();
            let chain = chains.get_mut(ti).and_then(|c| c.take());
            if let Some(buf) = slots.get_mut(slot_of[ti]).and_then(|b| b.take()) {
                work.push((ti, (chain, own), buf));
            }
        }
        let jobs = work.len();
        let threads = if cache.parallel { crate::par::threads().min(jobs) } else { 1 };
        let (lo, la): (&[usize], &[usize]) = (lead_own, lead_after);
        let run = |part: Vec<(usize, TrackChains, &mut Vec<Vec<f32>>)>, scratch: &mut Scratch| {
            part.into_iter()
                .map(|(ti, (chain, mut clips), buf)| {
                    let sig = track_signal(mix, ti, rate, t0, n, lo, la, chain, &mut clips, scratch, buf, None);
                    (ti, sig, clips)
                })
                .collect::<Vec<_>>()
        };
        let results = if threads > 1 {
            let per = jobs.div_ceil(threads);
            let run = &run;
            // each part waits in a slot its thread takes it from: a part whose thread the system
            // refuses is still there, and is rendered here (ISSUES #594's rule for the export)
            let mut rest = work;
            let mut slots = Vec::new();
            while !rest.is_empty() {
                slots.push(std::sync::Mutex::new(Some(rest.drain(..per.min(rest.len())).collect::<Vec<_>>())));
            }
            let take = |m: &std::sync::Mutex<Option<Vec<_>>>| crate::console::lock(m).take();
            std::thread::scope(|sc| {
                let handles: Vec<_> = slots
                    .iter()
                    .map(|slot| crate::par::spawn_scoped(sc, move || take(slot).map(|part| run(part, &mut Scratch::default())).unwrap_or_default()).ok())
                    .collect();
                let mut out = Vec::new();
                let mut failed = None;
                for (slot, h) in slots.iter().zip(handles) {
                    match h.map(|h| h.join()) {
                        Some(Ok(r)) => out.extend(r),
                        // a worker that panicked: its panic reaches the caller (the export
                        // fails and says so), never a silent gap and clips left without their
                        // effects for the rest of the export (ISSUES #488)
                        Some(Err(e)) => failed = failed.or(Some(e)),
                        None => out.extend(take(slot).map(|part| run(part, &mut Scratch::default())).unwrap_or_default()),
                    }
                }
                if let Some(e) = failed {
                    std::panic::resume_unwind(e);
                }
                out
            })
        } else {
            let mut scratch = cache.scratch.lent(cache.route_direct, cache.loop_range);
            let out = run(work, &mut scratch);
            cache.scratch = scratch;
            out
        };
        for (ti, sig, clips) in results {
            cache.clips.extend(clips);
            sigs[ti] = Some(sig);
        }
    }
    for (slot, ti) in order.iter().copied().enumerate() {
        let t = &mix.tracks[ti];
        let sig = match sigs[ti].take() {
            Some(sig) => sig,
            None if t.bus => {
                // a bus renders in its turn: everything sent to it is in by now (its input lent,
                // not copied; REVIEW item 24)
                let input = cache.bus_in.get_mut(ti).map(std::mem::take);
                let mut scratch = cache.scratch.lent(cache.route_direct, cache.loop_range);
                let chain = cache.chains.get_mut(ti);
                let sig = track_signal(mix, ti, rate, t0, n, lead_own, lead_after, chain, &mut cache.clips, &mut scratch, &mut bufs[slot], input.as_ref());
                cache.scratch = scratch;
                if let (Some(i), Some(b)) = (input, cache.bus_in.get_mut(ti)) {
                    *b = i;
                }
                sig
            }
            None => {
                // a track whose render went missing (a worker failed): silent this block
                track_peaks[ti] = [0.0; 2];
                continue;
            }
        };
        let TrackSignal { any, pre, t0, tap } = sig;
        let tmp = &bufs[slot];
        // the held-back sound belongs to this track (a slot that held another track's is
        // emptied first)
        {
            let d = &mut cache.path_delays[ti];
            if d.0 != t.id {
                d.0 = t.id;
                d.1.clear();
                d.2.clear();
            }
        }
        if !t.audible {
            // muted: nothing held back is left to come out after unmuting
            cache.path_delays[ti].1.clear();
            cache.path_delays[ti].2.clear();
            track_peaks[ti] = [0.0; 2];
            continue;
        }
        // the clip ended: what is still held back comes out (the end of the clip), so the
        // track keeps running with silence until it has
        // a way not used this block holds nothing (it would come back as a burst): the send
        // switched off, or the output of a track heard only through its send
        if t.send.is_none() {
            cache.path_delays[ti].2.clear();
        }
        if t.send_only {
            cache.path_delays[ti].1.clear();
        }
        let holding = cache.path_delays[ti].1.holds_sound(offsets[ti].0) || cache.path_delays[ti].2.holds_sound(offsets[ti].1);
        if !any && !holding {
            track_peaks[ti] = [0.0; 2];
            continue;
        }
        // on a loop, the read-ahead past its end takes the fader, pan and Mute automation at
        // its start, as the audio and the effect lanes do (ISSUES #483)
        let wrap = cache.loop_range;
        let at = |x: f64| loop_time(wrap, x);
        let mut pk = [0.0f32; 2];
        for i in 0..n {
            let tt = at(t0 + i as f64 * dt);
            let (gl, gr) = if pre { t.gains(tt) } else { (1.0, 1.0) };
            let ag = if pre {
                automation_gain(&t.vol_env, tt, t.automation)
            } else {
                1.0
            };
            // automated Mute (it silences the sends too)
            let muted = !t.extra.mute.is_empty() && env_db(&t.extra.mute, tt) >= 0.5;
            let ag = if muted { 0.0 } else { ag };
            let l = tmp[0][i] * gl * ag;
            let r = tmp[1][i] * gr * ag;
            // the send: before the fader (the track's sound as its effects leave it) or after
            // (muted, it carries silence on, so what it held from before the mute still comes
            // out on time and nothing is left behind)
            if let Some((b, g, pre_send)) = t.send
                && let Some(bus) = cache.bus_in.get_mut(b) {
                    let (sl, sr) = match (tap, pre_send) {
                        _ if muted => (0.0, 0.0),
                        // before the fader: what the track sounds before its volume and pan
                        (true, true) => (tmp[2][i], tmp[3][i]),
                        (false, true) => (tmp[0][i], tmp[1][i]),
                        _ => (l, r),
                    };
                    let (sl, sr) = cache.path_delays[ti].2.step(sl, sr, offsets[ti].1);
                    bus[0][i] += sl * g;
                    bus[1][i] += sr * g;
                }

            pk[0] = pk[0].max(l.abs());
            pk[1] = pk[1].max(r.abs());
            if t.send_only {
                continue;
            }
            // held back to arrive with its send (a send through slower busses)
            let (l, r) = cache.path_delays[ti].1.step(l, r, offsets[ti].0);
            // a track sent straight to a hardware pair skips the Master (live playback only)
            if let Some(bus) = t.to_bus.and_then(|b| cache.bus_in.get_mut(b)) {
                // the whole track goes into a bus
                bus[0][i] += l;
                bus[1][i] += r;
                continue;
            }
            // an output pair the device does not have plays through the Master instead of
            // into nothing
            match t.direct.filter(|c| cache.route_direct && c + 1 < cache.direct.len() && c + 1 < cache.out_channels) {
                Some(c0) => {
                    cache.direct[c0][i] += l;
                    cache.direct[c0 + 1][i] += r;
                }
                None => {
                    out[0][i] += l;
                    out[1][i] += r;
                }
            }
        }
        track_peaks[ti] = pk;
    }
    cache.track_bufs = bufs;
    (rs.order, rs.plain, rs.slot_of, rs.sigs) = (order, plain, slot_of, sigs);
    cache.rs = rs;
    if let Some(click) = &mix.metronome
        && let [l, r, ..] = &mut out[..]
    {
        // made ahead by the Master's latency, as every track is read: it goes through the
        // same Master rack (made at `t0`, it came late by that latency; ISSUES.md #484). On a
        // loop, the read-ahead past its end takes the clicks at its start, as the tracks do.
        let ahead = cache.master.1.latency() as f64 * dt;
        let wrap = cache.loop_range;
        let at = |x: f64| loop_time(wrap, x);
        for (i, (a, b)) in l.iter_mut().zip(r.iter_mut()).enumerate().take(n) {
            let v = click.at(at(t0 + ahead + i as f64 * dt));
            *a += v * click.gain_l;
            *b += v * click.gain_r;
        }
    }
    // the Master track's effects, then its fader
    if !mix.master_fx.is_neutral(cache.master.1.is_empty()) {
        let mut chain = std::mem::take(&mut cache.master.1);
        crate::dsp::run_rack(&mut chain, &mix.master_fx, out, &mut cache.scratch.dry);
        cache.master.1 = chain;
    }
    if mix.mono_out
        && let [l, r, ..] = &mut out[..]
    {
        for (a, b) in l.iter_mut().zip(r.iter_mut()).take(n) {
            let m = 0.5 * (*a + *b);
            *a = m;
            *b = m;
        }
    }
    // master automation follows every frame of the block (or a quiet passage can be rendered
    // at a loud gain), worked out once a frame for all channels (REVIEW item 51)
    let frames = out.iter().map(|c| c.len()).min().unwrap_or(0);
    for i in 0..frames {
        let g = mix.master * automation_gain(&mix.master_env, t0 + i as f64 * dt, mix.master_automation);
        for c in out.iter_mut() {
            c[i] *= g;
        }
    }
}

/// The lists `render_mix` works out each block, kept so they are refilled, not made.
#[derive(Default)]
struct RenderLists {
    lead_own: Vec<usize>,
    lead_after: Vec<usize>,
    offsets: Vec<(usize, usize)>,
    order: Vec<usize>,
    plain: Vec<usize>,
    busses: Vec<usize>,
    slot_of: Vec<usize>,
    sigs: Vec<Option<TrackSignal>>,
    /// The tracks of this block the live pool may render (no plug-ins, no clip effects).
    par: Vec<usize>,
}

/// A short stereo delay line (delay compensation between a track's output and its send). Its
/// ring is made beforehand (`reserve`) and only grows, keeping what it holds.
pub struct Delay {
    /// A ring of the last frames written; the delay reads `d` frames back in it, so a delay
    /// that changes only moves where it reads (no gap, nothing thrown away).
    buf: Vec<(f32, f32)>,
    w: usize,
    /// Nothing but silence written since the last clear.
    quiet: bool,
    /// The delay the last frame was read with.
    d_now: usize,
}

impl Default for Delay {
    fn default() -> Self {
        Delay { buf: vec![], w: 0, quiet: true, d_now: 0 }
    }
}

impl Delay {
    /// The frame `d` frames ago (`d` 0: this one). Within the room made by [`Delay::reserve`]
    /// nothing is allocated; a longer delay makes the ring bigger, keeping what it holds.
    pub fn step(&mut self, l: f32, r: f32, d: usize) -> (f32, f32) {
        if d == 0 && self.buf.is_empty() {
            return (l, r);
        }
        if self.buf.len() <= d {
            self.grow(d + 1);
        }
        let n = self.buf.len();
        if d > self.d_now {
            // a longer delay reads further back, over frames that have already played: they
            // are silenced, so the change leaves a gap and never plays audio twice
            for k in self.d_now + 1..=d {
                self.buf[(self.w + n - k) % n] = (0.0, 0.0);
            }
        }
        self.d_now = d;
        self.buf[self.w] = (l, r);
        let out = self.buf[(self.w + n - d) % n];
        self.w = (self.w + 1) % n;
        if l != 0.0 || r != 0.0 {
            self.quiet = false;
        }
        out
    }

    /// A ring of `m` frames, the frames held so far kept in order (oldest first).
    fn grow(&mut self, m: usize) {
        let n = self.buf.len();
        let mut v: Vec<(f32, f32)> = Vec::with_capacity(m);
        v.extend_from_slice(&self.buf[self.w.min(n)..]);
        v.extend_from_slice(&self.buf[..self.w.min(n)]);
        v.resize(m, (0.0, 0.0));
        // the oldest frames sit at the start, the newest at n - 1: writing goes on after it,
        // and reading `d` back finds the same frames as before
        v.rotate_right(m - n);
        self.buf = v;
        self.w = 0;
    }

    pub fn clear(&mut self) {
        self.d_now = 0;
        if self.quiet {
            return;
        }
        for v in self.buf.iter_mut() {
            *v = (0.0, 0.0);
        }
        self.quiet = true;
    }

    /// Make room for a delay of up to `n` frames (off the audio thread).
    pub fn reserve(&mut self, n: usize) {
        if self.buf.len() <= n {
            self.grow(n + 1);
        }
    }

    /// Whether sound is still held back for a delay of `d` frames (what is still to come out).
    pub fn holds_sound(&self, d: usize) -> bool {
        if self.quiet || d == 0 || self.buf.is_empty() {
            return false;
        }
        let n = self.buf.len();
        // the last `d` frames written are still to come out (the oldest of them next)
        (1..=d.min(n - 1)).any(|k| {
            let v = self.buf[(self.w + n - k) % n];
            v.0 != 0.0 || v.1 != 0.0
        })
    }
}

/// One block's work for the live pool: what `track_signal` needs, as pointers into the audio
/// thread's own lists (each track touches only its own chain, buffer and signal).
#[derive(Clone, Copy)]
pub(crate) struct BlockCtx {
    mix: *const Mix,
    rate: f32,
    t0: f64,
    n: usize,
    lead_own: (*const usize, usize),
    lead_after: (*const usize, usize),
    tracks: (*const usize, usize),
    chains: (*mut (Vec<EffectSlot>, Chain), usize),
    bufs: (*mut Vec<Vec<f32>>, usize),
    slot_of: (*const usize, usize),
    sigs: (*mut Option<TrackSignal>, usize),
    live: bool,
    wrap: Option<(f64, f64)>,
    /// For tests: the audio thread's builder switches, set on a worker before it renders.
    #[cfg(test)]
    tests: crate::dsp::TestSwitches,
}

impl BlockCtx {
    const EMPTY: BlockCtx = BlockCtx {
        mix: std::ptr::null(),
        rate: 0.0,
        t0: 0.0,
        n: 0,
        lead_own: (std::ptr::null(), 0),
        lead_after: (std::ptr::null(), 0),
        tracks: (std::ptr::null(), 0),
        chains: (std::ptr::null_mut(), 0),
        bufs: (std::ptr::null_mut(), 0),
        slot_of: (std::ptr::null(), 0),
        sigs: (std::ptr::null_mut(), 0),
        live: true,
        wrap: None,
        #[cfg(test)]
        tests: crate::dsp::TestSwitches::NONE,
    };

    /// The mix index of the block's `k`th pooled track.
    ///
    /// # Safety
    /// As `render_one`: only while this context's block is open.
    unsafe fn track_of(&self, k: usize) -> Option<usize> {
        // SAFETY: see the function's contract; the index is checked against the list's length
        unsafe { std::slice::from_raw_parts(self.tracks.0, self.tracks.1).get(k).copied() }
    }

    /// Render the block's `k`th pooled track.
    ///
    /// # Safety
    /// Only while the audio thread is inside `LivePool::render` for this context (its lists
    /// alive and not touched elsewhere), and for a `k` no other thread claimed (the claim in
    /// `LivePool::claim`): each track's chain, buffer and signal are its own.
    unsafe fn render_one(&self, k: usize, scratch: &mut Scratch, clips: &mut std::collections::HashMap<u64, (Vec<EffectSlot>, Chain)>) {
        // SAFETY: see the function's contract; every index is checked against its list's length
        unsafe {
            let tracks = std::slice::from_raw_parts(self.tracks.0, self.tracks.1);
            let slot_of = std::slice::from_raw_parts(self.slot_of.0, self.slot_of.1);
            let (Some(&ti), mix) = (tracks.get(k), &*self.mix) else { return };
            let Some(&slot) = slot_of.get(ti) else { return };
            if slot >= self.bufs.1 || ti >= self.sigs.1 {
                return;
            }
            let chain = if ti < self.chains.1 { Some(&mut *self.chains.0.add(ti)) } else { None };
            let buf = &mut *self.bufs.0.add(slot);
            scratch.live = self.live;
            scratch.wrap = self.wrap;
            let lo = std::slice::from_raw_parts(self.lead_own.0, self.lead_own.1);
            let la = std::slice::from_raw_parts(self.lead_after.0, self.lead_after.1);
            let sig = track_signal(mix, ti, self.rate, self.t0, self.n, lo, la, chain, clips, scratch, buf, None);
            *self.sigs.0.add(ti) = Some(sig);
        }
    }
}

/// The live pool's shared state: the block being rendered and who works on it.
struct PoolInner {
    /// Generation (24 bits), track count (20 bits) and the next track to claim (20 bits): one
    /// word, so a claim never mixes up two blocks.
    job: AtomicU64,
    /// Workers between "may claim" and "done with this block's claims".
    busy: AtomicUsize,
    quit: AtomicBool,
    ctx: std::cell::UnsafeCell<BlockCtx>,
    /// Tracks the workers rendered (the tests look).
    #[cfg(test)]
    by_workers: AtomicUsize,
    /// Blocks that went out silent because of the workers (a dropout; ISSUES #807, #821).
    late: AtomicUsize,
    /// Per track (by its index in the mix): its render failed (a panic), so it plays silent and
    /// is not tried again until the next `sync` (a track failing every block ran the panic
    /// machinery each time; ISSUES #820, #833). Tracks past the list are tried each block.
    failed: Box<[AtomicBool]>,
    /// Tracks that failed, not yet told: the interface says so (never the audio thread).
    new_failures: AtomicUsize,
    /// For tests: each worker holds every track it claimed this long first (a worker put aside
    /// mid-track by the system).
    #[cfg(test)]
    hold_ms: AtomicU64,
    /// For tests: the next track a worker renders fails (a panic).
    #[cfg(test)]
    fail_next: AtomicBool,
    /// For tests: the next claim a worker makes panics outside the track's guard (the worker
    /// ends).
    #[cfg(test)]
    fail_outside: AtomicBool,
    /// For tests: the track (its mix index + 1; 0 none) that fails each time it renders, and how
    /// often its render was tried.
    #[cfg(test)]
    fail_track: AtomicUsize,
    #[cfg(test)]
    tries: AtomicUsize,
    /// For tests: workers rendering a track this moment (see `ChainCache::note_touch`).
    #[cfg(test)]
    rendering: AtomicUsize,
    /// For tests: the audio thread claims tracks too (off: the workers render them all).
    #[cfg(test)]
    audio_claims: AtomicBool,
    /// For tests: parks through `Rest::park` (this pool's own: ISSUES #858, #869).
    #[cfg(test)]
    parks: Arc<AtomicUsize>,
    /// Workers of this pool that asked rtkit for real-time priority (at most
    /// `RTKIT_PER_POOL`; ISSUES #844).
    rt_asked: AtomicUsize,
}

/// A worker counted in `busy` until it leaves its block's claims, however it leaves: a panic
/// that skipped the decrement left the audio callback waiting for ever (ISSUES #820).
struct BusyGuard<'a>(&'a AtomicUsize);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, SeqCst);
    }
}

/// For tests: each new pool worker waits this long before it makes its buffers (ISSUES #822).
#[cfg(test)]
pub static WORKER_START_DELAY_MS: AtomicU64 = AtomicU64::new(0);

// SAFETY: `ctx` is written only by the audio thread before it publishes a generation in `job`,
// and only once `busy` is 0; a worker reads it only after claiming a track of that generation.
// What it points to (the mix, the chains, the block's lists) stays alive and untouched until
// `busy` is 0 again: either the audio thread waits for that within the block, or, past the
// deadline, the cache is `pending` and nothing touches those until the workers finish (the
// callback outputs silence, the interface's changes `settle` first, the mix is held).
unsafe impl Sync for PoolInner {}
// SAFETY: as above; the raw pointers in `ctx` are only followed under that protocol.
unsafe impl Send for PoolInner {}

/// Worker threads that render tracks beside the audio thread during live playback, made once on
/// the interface thread: a 64-track session with effects took four times its time on one thread
/// (ISSUES #799). Per block nothing is allocated and no thread started: the audio thread
/// publishes the block, wakes the workers, claims tracks with them, and waits only for tracks
/// a worker already claimed, until the block's deadline (ISSUES #821).
pub(crate) struct LivePool {
    inner: Arc<PoolInner>,
    workers: Vec<std::thread::Thread>,
}

impl LivePool {
    pub const MAX_WORKERS: usize = 15;
    /// How long a cache going away waits for late workers before it gives up (ISSUES #832;
    /// shorter in the tests, which wait it out, #849).
    pub const SETTLE_LIMIT: Duration = Duration::from_millis(if cfg!(test) { 150 } else { 1000 });
    /// Tracks whose failure is remembered (see `PoolInner::failed`).
    const FAILED_SLOTS: usize = 1024;

    /// A pool of `workers` threads; None for none (or when the system gives none).
    pub fn new(workers: usize) -> Option<LivePool> {
        if workers == 0 {
            return None;
        }
        let inner = Arc::new(PoolInner {
            job: AtomicU64::new(0),
            busy: AtomicUsize::new(0),
            quit: AtomicBool::new(false),
            ctx: std::cell::UnsafeCell::new(BlockCtx::EMPTY),
            #[cfg(test)]
            by_workers: AtomicUsize::new(0),
            late: AtomicUsize::new(0),
            failed: (0..LivePool::FAILED_SLOTS).map(|_| AtomicBool::new(false)).collect(),
            new_failures: AtomicUsize::new(0),
            #[cfg(test)]
            hold_ms: AtomicU64::new(0),
            #[cfg(test)]
            fail_next: AtomicBool::new(false),
            #[cfg(test)]
            fail_outside: AtomicBool::new(false),
            #[cfg(test)]
            fail_track: AtomicUsize::new(0),
            #[cfg(test)]
            tries: AtomicUsize::new(0),
            #[cfg(test)]
            rendering: AtomicUsize::new(0),
            #[cfg(test)]
            audio_claims: AtomicBool::new(true),
            #[cfg(test)]
            parks: Arc::new(AtomicUsize::new(0)),
            rt_asked: AtomicUsize::new(0),
        });
        quiet_worker_panics();
        let mut threads = Vec::new();
        for i in 0..workers {
            let inner = inner.clone();
            let spawned = std::thread::Builder::new().name(format!("audiocraft-track-{i}")).spawn(move || LivePool::work(&inner));
            if let Ok(h) = spawned {
                threads.push(h.thread().clone());
            }
        }
        // no wait for the workers to start: one still making its buffers claims nothing, and the
        // audio thread renders those tracks itself (the wait shut the callback out, made under
        // the engine's lock; ISSUES #822)
        (!threads.is_empty()).then_some(LivePool { inner, workers: threads })
    }

    fn unpack(v: u64) -> (u64, usize, usize) {
        (v >> 40, ((v >> 20) & 0xF_FFFF) as usize, (v & 0xF_FFFF) as usize)
    }

    /// Claim the next track of generation `g`: its index, or None when none is left (or another
    /// block began).
    fn claim(inner: &PoolInner, g: u64) -> Option<usize> {
        loop {
            let v = inner.job.load(SeqCst);
            let (era, count, next) = LivePool::unpack(v);
            if era != g || next >= count {
                return None;
            }
            if inner.job.compare_exchange(v, v + 1, SeqCst, SeqCst).is_ok() {
                return Some(next);
            }
        }
    }

    fn work(inner: &PoolInner) {
        crate::engine::flush_denormals_to_zero();
        let priority = raise_priority(&inner.rt_asked);
        #[cfg(test)]
        {
            let ms = WORKER_START_DELAY_MS.load(SeqCst);
            if ms > 0 {
                std::thread::sleep(Duration::from_millis(ms));
            }
        }
        // its buffers made before it claims anything, not in the middle of playback; from then
        // on it does the audio thread's work, and its allocations count with it (ISSUES #806)
        let mut scratch = Scratch::with_room(POOL_FRAMES);
        let mut clips = std::collections::HashMap::new();
        let mut seen = 0u64;
        let mut idle = 0u32;
        #[cfg_attr(not(test), allow(unused_mut))]
        let mut rest = Rest::new(Instant::now());
        #[cfg(test)]
        {
            rest.parks = Some(inner.parks.clone());
        }
        // made last, so it goes first as the worker ends, also when it fails: what it frees from
        // then on (its buffers) is no audio work (a dropped pool's frees showed up in another's
        // count; ISSUES #824, #833)
        let mark = crate::alloc_count::AudioWorkerMark::new();
        loop {
            if inner.quit.load(SeqCst) {
                drop(mark);
                return;
            }
            let g = inner.job.load(SeqCst) >> 40;
            if g == seen {
                // a short spin, then sleep until the next block wakes it
                idle += 1;
                if idle < 2000 {
                    std::hint::spin_loop();
                } else {
                    rest.park(|| std::thread::park_timeout(Duration::from_millis(50)));
                }
                continue;
            }
            idle = 0;
            inner.busy.fetch_add(1, SeqCst);
            let busy = BusyGuard(&inner.busy);
            while let Some(k) = LivePool::claim(inner, g) {
                // SAFETY: claimed for generation `g`, whose block stays open (its lists alive and
                // untouched) until `busy` is 0 again (see `PoolInner`)
                let ctx = unsafe { *inner.ctx.get() };
                #[cfg(test)]
                {
                    crate::dsp::set_test_switches(ctx.tests);
                    if inner.fail_outside.swap(false, SeqCst) {
                        panic!("a test's failing worker");
                    }
                    inner.rendering.fetch_add(1, SeqCst);
                    let ms = inner.hold_ms.load(SeqCst);
                    if ms > 0 {
                        std::thread::sleep(Duration::from_millis(ms));
                    }
                }
                LivePool::render_guarded(inner, &ctx, k, &mut scratch, &mut clips);
                #[cfg(test)]
                inner.rendering.fetch_sub(1, SeqCst);
                #[cfg(test)]
                inner.by_workers.fetch_add(1, SeqCst);
                // under rtkit's limit: a real sleep now and then, also inside a long block
                if priority.limited && rest.due(Instant::now()) {
                    #[cfg(test)]
                    let asleep = Instant::now();
                    std::thread::sleep(Rest::FOR);
                    rest.slept(Instant::now());
                    #[cfg(test)]
                    {
                        RESTS.fetch_add(1, SeqCst);
                        RESTED_US.fetch_add(asleep.elapsed().as_micros() as u64, SeqCst);
                    }
                }
            }
            drop(busy);
            seen = g;
        }
    }

    /// Render track `k` of the block, a panic in it caught: the track stays silent (its signal is
    /// left empty) and is not tried again until the next `sync`, the failure is counted for the
    /// interface to tell, and the block goes on (a panic on a worker left the callback waiting
    /// for ever; ISSUES #820, #833).
    fn render_guarded(inner: &PoolInner, ctx: &BlockCtx, k: usize, scratch: &mut Scratch, clips: &mut std::collections::HashMap<u64, (Vec<EffectSlot>, Chain)>) {
        // SAFETY: the caller claimed track `k` of the block `ctx` describes (see `PoolInner`)
        let ti = unsafe { ctx.track_of(k) };
        let failed = ti.and_then(|t| inner.failed.get(t));
        if failed.is_some_and(|f| f.load(SeqCst)) {
            return;
        }
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            #[cfg(test)]
            {
                if inner.fail_next.swap(false, SeqCst) {
                    panic!("a test's failing track");
                }
                if ti.is_some_and(|t| inner.fail_track.load(SeqCst) == t + 1) {
                    inner.tries.fetch_add(1, SeqCst);
                    panic!("a test's track failing every block");
                }
            }
            // SAFETY: as above
            unsafe { ctx.render_one(k, scratch, clips) }
        }))
        .is_ok();
        if !ok {
            if let Some(f) = failed {
                f.store(true, SeqCst);
            }
            inner.new_failures.fetch_add(1, SeqCst);
        }
    }

    /// Render the block's pooled tracks (`ctx.tracks`) with the workers. True when every one is
    /// done; false when `deadline` passed with workers still rendering: the caller then leaves
    /// the block's lists alone until they finish (see `ChainCache::pending`; ISSUES #821).
    fn render(&self, ctx: BlockCtx, scratch: &mut Scratch, deadline: Instant) -> bool {
        let count = ctx.tracks.1.min(0xF_FFFF);
        // SAFETY: no worker reads `ctx` now: the last block ended with `busy` at 0 (the caller
        // checks it after a late block), and a worker reads it only after claiming a track of
        // the generation published below
        unsafe {
            *self.inner.ctx.get() = ctx;
        }
        let g = ((self.inner.job.load(SeqCst) >> 40) + 1) & 0xFF_FFFF;
        let g = if g == 0 { 1 } else { g };
        self.inner.job.store((g << 40) | ((count as u64) << 20), SeqCst);
        for w in &self.workers {
            w.unpark();
        }
        let mut clips = std::collections::HashMap::new();
        #[cfg(test)]
        let claims = self.inner.audio_claims.load(SeqCst);
        #[cfg(not(test))]
        let claims = true;
        while claims && let Some(k) = LivePool::claim(&self.inner, g) {
            LivePool::render_guarded(&self.inner, &ctx, k, scratch, &mut clips);
        }
        // (a test's pool whose workers render every track: they claim them all first)
        #[cfg(test)]
        while !claims && LivePool::unpack(self.inner.job.load(SeqCst)).2 < count && Instant::now() < deadline {
            std::thread::yield_now();
        }
        // the tracks the workers claimed: a short spin, then the processor is offered to them
        // (on a busy machine a worker put aside may be waiting for this very core), and no
        // longer than the deadline (ISSUES #821)
        let mut spins = 0u32;
        while self.inner.busy.load(SeqCst) != 0 {
            if Instant::now() >= deadline {
                self.count_late();
                return false;
            }
            if spins < 256 {
                spins += 1;
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
        }
        true
    }

    /// Whether a worker is still rendering.
    pub fn busy(&self) -> bool {
        self.inner.busy.load(SeqCst) != 0
    }

    /// Wait until no worker is rendering (interface thread), for `SETTLE_LIMIT` at most: false
    /// when one still is (a worker that never returns froze the interface; ISSUES #832).
    pub fn settle(&self) -> bool {
        let until = Instant::now() + LivePool::SETTLE_LIMIT;
        while self.busy() {
            if Instant::now() >= until {
                return false;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        true
    }

    /// Tracks whose render failed since the last look (taken: the count starts again).
    pub fn take_failed(&self) -> usize {
        self.inner.new_failures.swap(0, SeqCst)
    }

    /// Every failed track is tried again (a new mix; no worker is rendering).
    fn clear_failed(&self) {
        for f in self.inner.failed.iter() {
            f.store(false, SeqCst);
        }
    }

    /// For tests: track `ti` (its mix index) fails each time it renders; None: none does.
    #[cfg(test)]
    pub fn fail_track(&self, ti: Option<usize>) {
        self.inner.fail_track.store(ti.map_or(0, |t| t + 1), SeqCst);
    }

    /// For tests: this pool's workers' parks through `Rest::park` so far.
    #[cfg(test)]
    pub fn parks(&self) -> usize {
        self.inner.parks.load(SeqCst)
    }

    /// For tests: whether the audio thread claims tracks too (off: the workers render them all).
    #[cfg(test)]
    pub fn audio_claims(&self, on: bool) {
        self.inner.audio_claims.store(on, SeqCst);
    }

    /// For tests: whether a worker is rendering a track this moment.
    #[cfg(test)]
    pub fn rendering(&self) -> bool {
        self.inner.rendering.load(SeqCst) != 0
    }

    /// For tests: how often the failing track's render was tried.
    #[cfg(test)]
    pub fn failing_tries(&self) -> usize {
        self.inner.tries.load(SeqCst)
    }

    /// One more block silent because of the workers.
    fn count_late(&self) {
        self.inner.late.fetch_add(1, SeqCst);
    }

    /// For tests: the next claim a worker makes panics outside the track's guard.
    #[cfg(test)]
    pub fn fail_next_worker(&self) {
        self.inner.fail_outside.store(true, SeqCst);
    }

    /// For tests: the next track a worker renders fails (a panic).
    #[cfg(test)]
    pub fn fail_next_track(&self) {
        self.inner.fail_next.store(true, SeqCst);
    }

    /// Blocks that went out silent because of the workers (see `PoolInner::late`; taken: the
    /// count starts again).
    pub fn take_late(&self) -> usize {
        self.inner.late.swap(0, SeqCst)
    }

    /// For tests: every worker holds each track it claims `ms` milliseconds first.
    #[cfg(test)]
    pub fn hold_workers(&self, ms: u64) {
        self.inner.hold_ms.store(ms, SeqCst);
    }

    /// Tracks the workers rendered so far (the tests look).
    #[cfg(test)]
    pub fn by_workers(&self) -> usize {
        self.inner.by_workers.load(SeqCst)
    }
}

impl Drop for LivePool {
    fn drop(&mut self) {
        // its owner waited for a late worker first (`ChainCache`'s `Drop`; ISSUES #821, #832)
        self.inner.quit.store(true, SeqCst);
        for w in &self.workers {
            w.unpark();
        }
    }
}

/// A panic caught on a pool worker prints nothing: the default message is formatted and written
/// on that thread (allocations and the error output's lock) and the interface tells the person
/// instead (ISSUES #833). Other threads keep the hook they had. Set once, by the first pool.
pub(crate) fn quiet_worker_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let before = std::panic::take_hook();
        // (the tests count what reaches the hook before, inside it)
        #[cfg(test)]
        let before: Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Send + Sync> = Box::new(move |info| {
            PASSED_ON.fetch_add(1, SeqCst);
            before(info);
        });
        std::panic::set_hook(Box::new(move |info| {
            if !crate::alloc_count::is_audio_worker() {
                before(info);
            } else {
                #[cfg(test)]
                QUIET_PANICS.fetch_add(1, SeqCst);
            }
        }));
    });
}

/// For tests: panics elsewhere, passed on to the hook that was there before (see
/// `quiet_worker_panics`).
#[cfg(test)]
pub static PASSED_ON: AtomicUsize = AtomicUsize::new(0);

/// For tests: panics on audio workers that printed nothing (see `quiet_worker_panics`).
#[cfg(test)]
pub static QUIET_PANICS: AtomicUsize = AtomicUsize::new(0);

/// For tests: caches dropped while their workers were still rendering, whose chains and lists
/// were left (not freed) under them (see `ChainCache`'s `Drop`).
#[cfg(test)]
pub static CACHES_LEFT: AtomicUsize = AtomicUsize::new(0);

impl Drop for ChainCache {
    fn drop(&mut self) {
        // a late worker still renders into the chains, buffers and block lists and reads the held
        // mix: wait for it, and past the limit leave them (never freed) rather than free them
        // under it; it ends as soon as it is done (ISSUES #821, #832)
        if !self.settle() {
            std::mem::forget(std::mem::take(&mut self.chains));
            std::mem::forget(std::mem::take(&mut self.track_bufs));
            std::mem::forget(std::mem::take(&mut self.rs));
            std::mem::forget(self.held_mix.take());
            #[cfg(test)]
            CACHES_LEFT.fetch_add(1, SeqCst);
            return;
        }
        self.note_touch();
    }
}

/// What a pool worker keeps of its raised priority for the thread's life (see `raise_priority`).
#[derive(Default)]
struct Priority {
    /// Linux: the real-time class granted through rtkit (ISSUES #831, #837), kept while the
    /// worker runs.
    #[cfg(all(target_os = "linux", not(test)))]
    _granted: Option<crate::rtkit::Granted>,
    /// rtkit grants it only with a limit on the time a real-time thread runs without sleeping:
    /// the worker sleeps briefly now and then (`Rest`).
    limited: bool,
}

/// Workers of one pool that ask rtkit for real-time priority; the rest stay as they are (rtkit
/// allows a few requests a burst, and a pool has up to 15 workers; ISSUES #844).
#[cfg(all(target_os = "linux", not(test)))]
const RTKIT_PER_POOL: usize = 4;

/// For tests: workers count as under rtkit's limit (`Priority::limited`) without asking it; how
/// often a worker rested inside the claim loop, and for how long in all (µs).
#[cfg(test)]
pub static FORCE_LIMITED: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
pub static RESTS: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
pub static RESTED_US: AtomicU64 = AtomicU64::new(0);

/// When a worker under rtkit's limit sleeps (ISSUES #837): after a track, once `EVERY` has
/// passed since it last slept (parked between blocks or rested), it sleeps `FOR`, a real sleep,
/// which starts the system's count again. Checked after every track, so a long block can't run
/// past the limit either (the limit's soft half is rtkit's maximum, 200 ms by default, halved).
pub(crate) struct Rest {
    since: Instant,
    /// For tests: the pool's count of parks, counted by `park` itself (a worker that parked
    /// around it passed; ISSUES #858, #869, #876).
    #[cfg(test)]
    parks: Option<Arc<AtomicUsize>>,
}

impl Rest {
    pub(crate) const EVERY: Duration = Duration::from_millis(40);
    const FOR: Duration = Duration::from_micros(100);
    /// A park this long counts as a rest (a shorter one may not have slept; ISSUES #844).
    const PARK_RESTS: Duration = Duration::from_micros(50);

    pub(crate) fn new(now: Instant) -> Rest {
        Rest {
            since: now,
            #[cfg(test)]
            parks: None,
        }
    }

    /// After a track, at `now`: whether to sleep now.
    pub(crate) fn due(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.since) >= Rest::EVERY
    }

    /// The worker slept (rested or parked) until `now`.
    pub(crate) fn slept(&mut self, now: Instant) {
        self.since = now;
    }

    /// The worker parks between blocks (`park`), timed: a rest only when it really slept (a
    /// park may return at once; ISSUES #844, #857).
    pub(crate) fn park(&mut self, park: impl FnOnce()) {
        #[cfg(test)]
        if let Some(n) = &self.parks {
            n.fetch_add(1, SeqCst);
        }
        let start = Instant::now();
        park();
        if start.elapsed() >= Rest::PARK_RESTS {
            self.slept(Instant::now());
        }
    }
}

/// The live pool's workers run at the audio thread's urgency where the system allows: a worker
/// put aside mid-track holds the block up. Windows: time-critical; Linux: the real-time FIFO
/// class at a low priority when the system lets this user have it (an audio group), else through
/// rtkit, the desktop's real-time broker (`crate::rtkit`; ISSUES #831, #837, #844; `asked` counts
/// this pool's requests), else unchanged; macOS: the user-interactive class (ISSUES #807: Windows
/// only before).
fn raise_priority(asked: &AtomicUsize) -> Priority {
    #[allow(unused_mut)] // set on Linux and in the tests only
    let mut priority = Priority::default();
    #[cfg(test)]
    {
        priority.limited = FORCE_LIMITED.load(SeqCst);
    }
    let _ = asked;
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL};
        // SAFETY: plain calls on this thread's own pseudo-handle; failure leaves it as it was
        unsafe {
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        }
    }
    #[cfg(target_os = "linux")]
    {
        // SAFETY: plain calls on this thread's own handle with a filled-in parameter; a refusal
        // (no real-time rights) leaves the thread as it was
        let set = unsafe {
            let lo = libc::sched_get_priority_min(libc::SCHED_FIFO);
            lo >= 0 && {
                let p = libc::sched_param { sched_priority: lo + 1 };
                libc::pthread_setschedparam(libc::pthread_self(), libc::SCHED_FIFO, &p) == 0
            }
        };
        // refused (a desktop user's usual case): ask rtkit over D-Bus. Not in the tests, which
        // reach no D-Bus
        #[cfg(not(test))]
        if !set && asked.fetch_add(1, SeqCst) < RTKIT_PER_POOL && let Some(g) = crate::rtkit::make_realtime() {
            priority._granted = Some(g);
            priority.limited = true;
        }
        #[cfg(test)]
        let _ = set;
    }
    #[cfg(target_os = "macos")]
    {
        // pthread/qos.h: QOS_CLASS_USER_INTERACTIVE
        unsafe extern "C" {
            fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
        }
        // SAFETY: a plain call on this thread with a valid class; a refusal leaves it as it was
        unsafe {
            pthread_set_qos_class_self_np(0x21, 0);
        }
    }
    priority
}

/// The block size each pool worker's buffers are made for when the pool starts (a larger
/// block grows them once).
const POOL_FRAMES: usize = 8192;

impl Scratch {
    /// These buffers lent out (an empty set left in their place) for a render with `live` and
    /// `wrap` (see the fields); put back by assignment after. Nothing allocated.
    fn lent(&mut self, live: bool, wrap: Option<(f64, f64)>) -> Scratch {
        Scratch { live, wrap, ..std::mem::take(self) }
    }

    /// Scratch with room for blocks of `frames` (a clip's two channels and a rack's dry two),
    /// made beforehand: a pool worker's grew on its first tracks, in the middle of playback
    /// (ISSUES #806).
    fn with_room(frames: usize) -> Scratch {
        Scratch {
            cbuf: (0..2).map(|_| Vec::with_capacity(frames)).collect(),
            dry: (0..2).map(|_| Vec::with_capacity(frames)).collect(),
            ..Default::default()
        }
    }
}

/// Scratch buffers of one track's render (one set per worker when tracks render side by side).
#[derive(Default)]
pub struct Scratch {
    cbuf: Vec<Vec<f32>>,
    dry: Vec<Vec<f32>>,
    /// Live playback (the audio thread): automation never builds a processor here, it asks
    /// the effect builder (REVIEW item 22). Offline renders build in place.
    live: bool,
    /// The loop being played (start, end): the tracks' read-ahead wraps to its start too
    /// (REVIEW item 46).
    wrap: Option<(f64, f64)>,
}

/// What a track's own render leaves for the mix: whether it sounds, whether its fader comes
/// after its rack (`pre`), and the time its block was read at (after delay compensation).
struct TrackSignal {
    any: bool,
    pre: bool,
    /// The time the block's first frame belongs to as it leaves the track's rack: read ahead
    /// by the latency of what comes after, but no longer by the rack's own (the rack delayed
    /// it by that). The fader, pan and Mute after the rack are read here; read at the input's
    /// time they acted early by the rack's latency (ISSUES.md #482).
    t0: f64,
    /// A post-fader rack with a pre-fader send: the track's sound before its fader is in the
    /// block buffer's channels 2 and 3 (the rack comes after the fader there, so the send takes
    /// it from before both). Kept in the track's own buffer: nothing is allocated per block.
    tap: bool,
}

/// The chains one track's render runs: its rack's, and its clips' by clip id.
type TrackChains<'a> = (Option<&'a mut (Vec<EffectSlot>, Chain)>, std::collections::HashMap<u64, (Vec<EffectSlot>, Chain)>);

/// One track's own sound for this block into `tmp` (2 channels, `n` frames): a bus's input,
/// its clips (with their effects and fades), the fader before a post-fader rack, and its rack.
/// It touches only this track's chains, so tracks can render side by side.
#[allow(clippy::too_many_arguments)]
fn track_signal(
    mix: &Mix,
    ti: usize,
    rate: f32,
    t0: f64,
    n: usize,
    lead_own: &[usize],
    lead_after: &[usize],
    mut chain: Option<&mut (Vec<EffectSlot>, Chain)>,
    clips: &mut std::collections::HashMap<u64, (Vec<EffectSlot>, Chain)>,
    scratch: &mut Scratch,
    tmp: &mut Vec<Vec<f32>>,
    bus_input: Option<&[Vec<f32>; 2]>,
) -> TrackSignal {
    let t = &mix.tracks[ti];
    let dt = 1.0 / rate as f64;
    let t1 = t0 + n as f64 * dt;
    // channels 2 and 3 hold the pre-fader send's tap when there is one (see `TrackSignal`)
    let want_tap = !t.fx.pre_fader && matches!(t.send, Some((_, _, true)));
    tmp.resize(if want_tap { 4 } else { 2 }, vec![]);
        for c in tmp.iter_mut() {
            c.clear();
            c.resize(n, 0.0);
        }
        let mut any = false;
        // a bus starts with what the other tracks sent it this block
        if t.bus
            && let Some(b) = bus_input {
                for k in 0..2 {
                    for i in 0..n {
                        tmp[k][i] = b[k][i];
                    }
                }
                any = b.iter().any(|c| c.iter().any(|v| *v != 0.0));
            }
        // delay compensation: the track's input is read ahead by the latency of what comes
        // after it (its own rack unless pre-rendered, the bus it plays into, the Master), so
        // its sound comes out on time
        let after = lead_after.get(ti).copied().unwrap_or(0) as f64 * dt;
        // a pre-rendered stretch covering this block replaces the live clips (and the rack, when
        // it comes before the fader: a post-fader rack runs live after the fader, as without
        // the pre-render, so the mix is the same either way)
        // the pre-render is checked at the very times it would be read: with a post-fader
        // rack (which runs live, latency and all) that is ahead by the rack's latency too
        let own = lead_own.get(ti).copied().unwrap_or(0) as f64 * dt;
        // a bus's render holds only its own clips: its rack runs live, on them and on what the
        // other tracks send it (the render is added to that input, never in its place)
        let baked_rack = t.fx.pre_fader && !t.bus;
        let read_at = if baked_rack { after } else { after + own };
        let use_pre = t.pre.as_ref().filter(|p| p.covers(t0 + read_at, t1 + read_at));
        let rack_live = use_pre.is_none() || !baked_rack;
        let lead = after + if rack_live { own } else { 0.0 };
        let heard_t0 = t0 + after;
        let (t0, t1) = (t0 + lead, t1 + lead);
        // a loop: read times past its end come from its start
        let wrap = scratch.wrap;
        let wraps = wrap.is_some_and(|(ls, le)| le > ls && t1 > le);
        let at = |x: f64| loop_time(wrap, x);
        if let Some(pr) = use_pre {
            if let [tl, tr, ..] = &mut tmp[..] {
                for (i, (a, b)) in tl.iter_mut().zip(tr.iter_mut()).enumerate().take(n) {
                    let (l, r) = pr.frame_at(at(t0 + i as f64 * dt));
                    if t.bus {
                        *a += l;
                        *b += r;
                    } else {
                        (*a, *b) = (l, r);
                    }
                }
            }
            any = true;
        }
        for c in &t.clips {
            if use_pre.is_some() {
                break;
            }
            // a clip's own latent effects: the clip is read ahead by their latency, so it comes
            // out in step with the other clips, and its chain runs until its last sample is out
            // (ISSUES #485: it played late and its last samples were cut)
            let ahead = clips
                .get(&c.id)
                .filter(|(_, ch)| !c.fx.is_neutral(ch.is_empty()))
                .map(|(_, ch)| ch.latency() as f64 * dt)
                .unwrap_or(0.0);
            if !wraps && (c.start >= t1 + ahead || c.start + c.len <= t0) {
                continue;
            }
            any = true;
            let chs = c.data.channels();
            // render the clip into its own buffer when it has effects or a pan envelope
            let own =
                clips.contains_key(&c.id) || !c.pan_env.is_empty() || !c.fx.is_neutral(true);
            if own {
                scratch.cbuf.resize(2, vec![]);
                for b in scratch.cbuf.iter_mut() {
                    b.clear();
                    b.resize(n, 0.0);
                }
            }
            // `i` is the sample's time and its place in one of two buffers, picked per clip
            #[allow(clippy::needless_range_loop)]
            for i in 0..n {
                let tt = at(t0 + ahead + i as f64 * dt);
                let rel = tt - c.start;
                if rel < 0.0 || rel >= c.len {
                    continue;
                }
                if !c.hidden.is_empty() && c.hidden.iter().any(|(a, b)| tt >= *a && tt < *b) {
                    continue;
                }
                let mut g = c.gain;
                if c.fade_in > 0.0 && rel < c.fade_in {
                    g *= fade_at(&c.fin_curve, rel / c.fade_in, c.xin);
                }
                let to_end = c.len - rel;
                if c.fade_out > 0.0 && to_end < c.fade_out {
                    g *= fade_at(&c.fout_curve, to_end / c.fade_out, c.xout);
                }
                if !c.env.is_empty() {
                    g *= undb(env_db(&c.env, rel));
                }
                let st = c.offset + rel * c.speed;
                let (mut l, mut r) = if chs == 1 || t.mono {
                    let v = if chs == 1 {
                        sample_at(&c.data, 0, st)
                    } else {
                        (0..chs).map(|ch| sample_at(&c.data, ch, st)).sum::<f32>() / chs as f32
                    } * g;
                    (v, v)
                } else {
                    (sample_at(&c.data, 0, st) * g, sample_at(&c.data, 1, st) * g)
                };
                if !c.pan_env.is_empty() {
                    let p = env_db(&c.pan_env, rel).clamp(-1.0, 1.0);
                    l *= (1.0 - p).min(1.0);
                    r *= (1.0 + p).min(1.0);
                }
                if own {
                    scratch.cbuf[0][i] = l;
                    scratch.cbuf[1][i] = r;
                } else {
                    tmp[0][i] += l;
                    tmp[1][i] += r;
                }
            }
            if own {
                let mut buf = std::mem::take(&mut scratch.cbuf);
                match clips.get_mut(&c.id) {
                    Some((_, chain)) => {
                        crate::dsp::run_rack(chain, &c.fx, &mut buf, &mut scratch.dry)
                    }
                    None => {
                        crate::dsp::run_rack(&mut Chain::default(), &c.fx, &mut buf, &mut scratch.dry)
                    }
                }
                for k in 0..2 {
                    for i in 0..n {
                        tmp[k][i] += buf[k][i];
                    }
                }
                scratch.cbuf = buf;
            }
        }
        // post-fader racks see the track's volume, pan and automation first (a pre-render of a
        // pre-fader rack holds the rack's output already: its fader comes after, once)
        let pre = t.fx.pre_fader;
        let tap = !pre && want_tap && tmp.len() >= 4;
        if tap {
            let (head, tail) = tmp.split_at_mut(2);
            tail[0][..n].copy_from_slice(&head[0][..n]);
            tail[1][..n].copy_from_slice(&head[1][..n]);
        }
        if !pre && let [tl, tr, ..] = &mut tmp[..] {
            for (i, (a, b)) in tl.iter_mut().zip(tr.iter_mut()).enumerate().take(n) {
                let tt = at(t0 + i as f64 * dt);
                let ag = automation_gain(&t.vol_env, tt, t.automation);
                let (gl, gr) = t.gains(tt);
                *a *= gl * ag;
                *b *= gr * ag;
            }
        }
        // automated effect settings: the rack's chain follows them, block by block
        // set in place on the chain's own copy of the rack: no copy of the rack (plug-in states
        // and all) every block, and live, no processor built or freed on the audio thread
        // (REVIEW item 22); never at another rate than the chain's (item 186)
        if !t.extra.fx.is_empty() && rack_live
            && let Some(entry) = chain.as_deref_mut()
            && (entry.1.rate() - rate).abs() <= 0.5
        {
            if entry.1.auto_last.len() != t.extra.fx.len() {
                entry.1.auto_last.resize(t.extra.fx.len(), f32::NAN);
            }
            let mut rebuild = false;
            let (rack, chain) = (&mut entry.0, &mut entry.1);
            for (i, s) in rack.iter_mut().enumerate() {
                // the lanes that move this effect, each with its value now (on a loop, the
                // read-ahead past its end takes the lanes at the loop's start, as the clips'
                // audio does; REVIEW item 309)
                let lanes = || {
                    let on = t.extra.fx.iter().enumerate().filter(move |(_, l)| l.0 == i);
                    on.map(|(k, (_, name, path, env))| (k, name, path, env_db(env, at(t0))))
                };
                // all of them are set before the effect is asked for any: a request carries every
                // lane's newest value (asked one by one, the first lane's request kept the
                // others standing still; ISSUES #973)
                let mut due = false;
                for (k, name, path, v) in lanes() {
                    if chain.auto_last[k] != v && s.effect.name() == name {
                        due |= s.effect.set_auto_param(path, v);
                    }
                }
                if !due {
                    continue;
                }
                let mut ask = false;
                for (k, name, path, v) in lanes() {
                    if chain.auto_last[k] != v && s.effect.name() == name && s.effect.set_auto_param(path, v) {
                        let refused = chain.automate(s.uid, &s.effect, path, v) == Some(false);
                        // (still owed: set again on the next block, wherever the lane is by then,
                        // so a value it has left is never sent; ISSUES #966)
                        chain.auto_last[k] = if refused { f32::NAN } else { v };
                        ask |= refused;
                    }
                }
                if !ask {
                    continue;
                }
                if !scratch.live {
                    rebuild = true;
                } else if chain.request_rebuild(s.uid, &s.effect, rate) {
                    for (k, name, _, v) in lanes() {
                        if s.effect.name() == name {
                            chain.auto_last[k] = v;
                        }
                    }
                }
            }
            // offline renders (export, mixdown) may build in place
            if rebuild {
                entry.1.update_offline(&entry.0, rate);
                entry.1.auto_last.clear();
            }
        }
        let fx_now = t.extra.rack_opts(&t.fx, at(t0));
        let fxo = fx_now.as_ref().unwrap_or(&t.fx);
        // run the track rack even without clips so tails ring out
        if let Some((_, chain)) = chain.filter(|_| rack_live)
            && !fxo.is_neutral(chain.is_empty()) {
                // the rack gets the track's two channels only: the pre-fader send's dry sound
                // waiting in channels 2 and 3 stays as it is (moved aside, nothing allocated)
                let held = if tmp.len() > 2 {
                    let h = (std::mem::take(&mut tmp[2]), std::mem::take(&mut tmp[3]));
                    tmp.truncate(2);
                    Some(h)
                } else {
                    None
                };
                crate::dsp::run_rack(chain, fxo, tmp, &mut scratch.dry);
                if let Some((a, b)) = held {
                    tmp.push(a);
                    tmp.push(b);
                }
                any = true;
            }
    TrackSignal { any, pre, t0: heard_t0, tap }
}

/// Match Clip Loudness: give every clip on the selected track the gain that brings its own
/// audio (the part of its source it plays) to the clips' average RMS level. Silent clips and
/// clips whose source is missing keep their gain; changes stay within ±24 dB. Returns how many
/// clips were matched (0 when there was nothing to match).
pub fn match_clip_loudness(
    s: &mut Session,
    source: impl Fn(u64) -> Option<std::sync::Arc<AudioData>>,
) -> usize {
    let i = s.selected_track.min(s.tracks.len().saturating_sub(1));
    let Some(t) = s.tracks.get_mut(i) else {
        return 0;
    };
    let levels: Vec<Option<f32>> = t
        .clips
        .iter()
        .map(|c| {
            let d = source(c.file_id)?;
            let rate = d.rate.max(1) as f64;
            let a = (c.offset.max(0.0) * rate) as usize;
            let b = ((c.offset.max(0.0) + c.len.max(0.0) * c.speed.max(0.0)) * rate) as usize;
            let (a, b) = d.span(a, b);
            let n = ((b - a) * d.channels()) as f64;
            if n < 1.0 {
                return None;
            }
            let sum: f64 =
                d.ch.iter()
                    .flat_map(|ch| ch[a..b].iter())
                    .filter(|v| v.is_finite())
                    .map(|v| (*v as f64).powi(2))
                    .sum();
            let rms = (sum / n).sqrt();
            // what is heard: the source level plus the clip's own gain
            (rms > 1e-6).then(|| (20.0 * rms.log10()) as f32 + c.gain_db)
        })
        .collect();
    let heard: Vec<f32> = levels.iter().flatten().copied().collect();
    if heard.len() < 2 {
        return 0;
    }
    let target = heard.iter().sum::<f32>() / heard.len() as f32;
    let mut n = 0;
    for (c, l) in t.clips.iter_mut().zip(levels) {
        if let Some(l) = l {
            c.gain_db = (c.gain_db + (target - l)).clamp(-24.0, 24.0);
            n += 1;
        }
    }
    n
}

pub fn mixdown(mix: &Mix, rate: u32, a: f64, b: f64) -> AudioData {
    #[cfg(test)]
    MIXDOWNS.with(|c| c.set(c.get() + 1));
    let mut r = MixRender::new(mix, rate, a, b);
    while !r.step(mix, usize::MAX) {}
    r.finish()
}

/// A mixdown made a few blocks at a time, so a long render (a pre-rendered track) can run a
/// little every frame while the window stays responsive and a gauge shows how far it got. The
/// effect chains keep their state between steps, so the result is the same as one mixdown.
pub struct MixRender {
    cache: ChainCache,
    rate: u32,
    a: f64,
    total: usize,
    done: usize,
    out: Vec<Vec<f32>>,
    tmp: Vec<Vec<f32>>,
    peaks: Vec<[f32; 2]>,
    res: AudioData,
}

/// Whether a stereo mix of `a..b` seconds at `rate` fits in memory (it is held whole, and once
/// more while it is handed over): a session whose last clip sits days out grew until an
/// allocation failed and the program ended (REVIEW item 32).
pub fn mix_room(rate: u32, a: f64, b: f64) -> Result<(), String> {
    let secs = (b - a).max(0.0);
    if !secs.is_finite() {
        return Err("The range to mix has no end.".into());
    }
    let frames = secs * rate.max(1) as f64;
    let bytes = (frames * 2.0 * 4.0 * 2.0).min(u64::MAX as f64) as u64;
    crate::audio::ensure_room(bytes)
}

impl MixRender {
    pub const BLOCK: usize = 4096;
    /// The blocks where a lane moves: about what playback has, which takes its value once a block too. In whole
    /// blocks an export was up to 5 dB off a fast lane (ISSUES #1050).
    pub const LANE_BLOCK: usize = 512;

    pub fn new(mix: &Mix, rate: u32, a: f64, b: f64) -> Self {
        let rate = rate.max(1);
        let mut cache = ChainCache::default();
        cache.sync_from(mix, rate as f32, &mut Ready::default(), Some(a));
        cache.preroll(mix, rate as f32, a, &mut vec![], &mut vec![]);
        let total = ((b - a).max(0.0) * rate as f64) as usize;
        // the result's room, taken once (its callers checked it fits: `mix_room`)
        let mut res = AudioData::new(rate, 2, 0);
        for c in res.ch.iter_mut() {
            let _ = c.try_reserve_exact(total);
        }
        Self {
            cache,
            rate,
            a,
            total,
            done: 0,
            out: vec![],
            tmp: vec![],
            peaks: vec![],
            res,
        }
    }

    /// Render up to `blocks` more blocks of `mix` (the same mix every step); true once the
    /// whole range is rendered.
    pub fn step(&mut self, mix: &Mix, blocks: usize) -> bool {
        let rate = self.rate as f64;
        // (how far ahead of what is heard a track with delayed effects is read)
        let ahead = self.cache.max_lead(mix) as f64 / rate;
        // (the block being rendered ends here, and it goes in pieces of this)
        let (mut end, mut piece) = (self.done, Self::BLOCK);
        let mut left = blocks;
        loop {
            let t0 = self.a + self.done as f64 / rate;
            if self.done == end {
                if self.done >= self.total || left == 0 {
                    break;
                }
                left -= 1;
                end = self.total.min(self.done + Self::BLOCK);
                let to = self.a + end as f64 / rate + ahead;
                piece = if mix.tracks.iter().any(|t| t.extra.steps_within(t0, to)) { Self::LANE_BLOCK } else { Self::BLOCK };
            }
            let n = piece.min(end - self.done);
            render_mix(
                mix,
                &mut self.cache,
                self.rate as f32,
                t0,
                n,
                &mut self.out,
                &mut self.tmp,
                &mut self.peaks,
            );
            if self.out.len() >= 2 {
                self.res.ch[0].extend_from_slice(&self.out[0]);
                self.res.ch[1].extend_from_slice(&self.out[1]);
            }
            self.done += n;
        }
        self.done >= self.total
    }

    /// Let the tracks render side by side on several cores (an export, a mixdown).
    pub fn set_parallel(&mut self, on: bool) {
        self.cache.parallel = on;
    }

    /// How much of the range is rendered (0..1).
    pub fn fraction(&self) -> f64 {
        if self.total == 0 { 1.0 } else { self.done as f64 / self.total as f64 }
    }

    /// The rendered audio, leaving the render (and its effects) behind.
    pub fn take(&mut self) -> AudioData {
        std::mem::replace(&mut self.res, AudioData::new(self.rate, 2, 0))
    }

    /// Session time (seconds) the render has reached.
    pub fn reached(&self) -> f64 {
        self.a + self.done as f64 / self.rate as f64
    }

    pub fn finish(self) -> AudioData {
        self.res
    }

    /// Take the frames rendered since the last call (left, right), so a pre-render can share
    /// them in pieces instead of keeping one growing copy.
    pub fn drain(&mut self) -> [Vec<f32>; 2] {
        let l = std::mem::take(&mut self.res.ch[0]);
        let r = std::mem::take(&mut self.res.ch[1]);
        [l, r]
    }

    /// Move where the render stops (session seconds); it never goes back before what is done.
    pub fn set_end(&mut self, b: f64) {
        let total = ((b - self.a).max(0.0) * self.rate as f64) as usize;
        self.total = total.max(self.done);
    }
}

#[cfg(test)]
mod binary_lane_tests {
    use super::*;

    /// Mute automation holds its keyframes: a curve handle left on a Mute keyframe must not
    /// bend the lane (the switch point stays where the keyframes put it).
    #[test]
    fn mute_lane_keeps_its_keyframes_even_with_handles() {
        let mut t = Session::new("t", 48000, 1).tracks.remove(0);
        t.io.automation = 1;
        let env = vec![(0.0, 0.0), (1.0, 1.0), (2.0, 0.0)];
        let hs = vec![crate::curves::Handles::smooth(0.4, 0.6); 3];
        t.auto.params.push(AutoParam {
            key: "mute".into(),
            label: "Mute".into(),
            fx_name: String::new(),
            env: env.clone(),
            hs: hs.clone(),
            shown: true,
            min: 0.0,
            max: 1.0,
            reach: None,
        });
        let m = track_mix_auto(&t, 0);
        assert_eq!(m.mute, env);
        // a level lane with the same handles is curved (baked into more points)
        t.auto.params[0].key = "rack.in".into();
        let m = track_mix_auto(&t, 0);
        assert!(m.rack_in.len() > env.len());
    }
}

#[cfg(test)]
thread_local! {
    /// Whole mixdowns made on this thread (the tests check the window's thread makes none for an
    /// export that has a worker; ISSUES #631).
    pub static MIXDOWNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
