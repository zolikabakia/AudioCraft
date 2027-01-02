//! Keyframe curves: optional Bezier handles on envelope keyframes, how a curved envelope is
//! evaluated, and how it is turned back into plain straight-line keyframes ("baked") for players
//! and file formats that only know straight lines between keyframes.
//!
//! Envelopes stay `Vec<(time, value)>` everywhere; the handles live in a parallel `Vec<Handles>`
//! (same length, same order). A handles list of another length is ignored (straight lines), so
//! older sessions and code paths that never heard of handles keep working unchanged.

use serde::{Deserialize, Serialize};

/// The two direction handles of one keyframe, as offsets from the keyframe in (seconds, value).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Handles {
    /// The keyframe has handles (a curve); off = a corner with straight lines.
    pub on: bool,
    /// The two handles move independently (a broken / cusp point).
    pub broken: bool,
    /// In handle (towards the previous keyframe): dt <= 0.
    pub in_dt: f64,
    pub in_dv: f32,
    /// Out handle (towards the next keyframe): dt >= 0.
    pub out_dt: f64,
    pub out_dv: f32,
    /// Hold interpolation: the value stays put until the next keyframe, then jumps.
    pub hold: bool,
}

/// How the line leaves a keyframe (the keyframe right-click menu's Interpolation choices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interp {
    Linear,
    Hold,
    /// Bezier handles that stay in line (smooth).
    Bezier,
    /// Bezier handles that move independently.
    BezierBroken,
}

impl Handles {
    pub fn interp(&self) -> Interp {
        if self.hold {
            Interp::Hold
        } else if self.on && self.broken {
            Interp::BezierBroken
        } else if self.on {
            Interp::Bezier
        } else {
            Interp::Linear
        }
    }
}

/// Give keyframe `i` an interpolation (Bezier keeps handles it already has, or makes new ones).
pub fn set_interp(env: &[(f64, f32)], hs: &mut Vec<Handles>, i: usize, m: Interp) {
    fit(hs, env.len());
    let Some(h) = hs.get_mut(i) else { return };
    match m {
        Interp::Linear => *h = Handles::default(),
        Interp::Hold => {
            *h = Handles {
                hold: true,
                ..Handles::default()
            }
        }
        Interp::Bezier | Interp::BezierBroken => {
            let mut n = if h.on { *h } else { auto_handles(env, i) };
            n.hold = false;
            n.broken = m == Interp::BezierBroken;
            *h = n;
        }
    }
}

#[cfg(test)]
impl Handles {
    /// Symmetric handles reaching `dt` seconds and `dv` either side (tests).
    pub fn smooth(dt: f64, dv: f32) -> Handles {
        Handles {
            on: true,
            broken: false,
            in_dt: -dt.abs(),
            in_dv: -dv,
            out_dt: dt.abs(),
            out_dv: dv,
            hold: false,
        }
    }
}

/// Which side of a keyframe a handle is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    In,
    Out,
}

/// The handles of keyframe `i` (none when the list doesn't match the envelope).
#[inline]
pub fn h_at(hs: &[Handles], n: usize, i: usize) -> Handles {
    if hs.len() == n {
        hs.get(i).copied().unwrap_or_default()
    } else {
        Handles::default()
    }
}

/// Whether any keyframe of the envelope has handles or holds its value.
pub fn has_curves(env_len: usize, hs: &[Handles]) -> bool {
    hs.len() == env_len && hs.iter().any(|h| h.on || h.hold)
}

/// Keep the handles list in step with an envelope of `n` keyframes (only when it already is or
/// is empty; a mismatched list is dropped).
pub fn fit(hs: &mut Vec<Handles>, n: usize) {
    if hs.len() != n {
        if hs.iter().any(|h| h.on || h.hold) && hs.len() > n {
            hs.truncate(n);
        } else {
            hs.clear();
            hs.resize(n, Handles::default());
        }
    }
}

/// `env` thinned to at most `most` keyframes, keeping its shape from start to end (largest
/// triangle three buckets): the first and last keyframes stay, and each stretch between keeps
/// the keyframe that bends the line most. `hs` (curve handles) go with a thinned envelope:
/// they shaped segments that are no longer there. True when keyframes were dropped. Cutting
/// the end instead lost everything after keyframe `most` (ISSUES.md #599).
pub fn thin(env: &mut Vec<(f64, f32)>, hs: &mut Vec<Handles>, most: usize) -> bool {
    let n = env.len();
    if n <= most {
        return false;
    }
    hs.clear();
    if most < 3 {
        env.truncate(most);
        return true;
    }
    let buckets = most - 2;
    let every = (n - 2) as f64 / buckets as f64;
    let edge = |b: usize| ((1.0 + b as f64 * every) as usize).min(n - 1);
    let mut out = Vec::with_capacity(most);
    out.push(env[0]);
    let mut a = 0usize;
    for b in 0..buckets {
        let start = edge(b).max(a + 1).min(n - 2);
        let end = edge(b + 1).max(start + 1).min(n - 1);
        // the next stretch's average (the last keyframe after the last stretch)
        let (ns, ne) = if b + 1 == buckets { (n - 1, n) } else { (end, edge(b + 2).max(end + 1).min(n)) };
        let cnt = (ne - ns).max(1) as f64;
        let (mut ax, mut ay) = (0.0f64, 0.0f64);
        for p in &env[ns..ne] {
            ax += p.0;
            ay += p.1 as f64;
        }
        let (ax, ay) = (ax / cnt, ay / cnt);
        let (px, py) = (env[a].0, env[a].1 as f64);
        let mut best = start;
        let mut area = -1.0f64;
        for (j, p) in env[start..end].iter().enumerate() {
            let ar = ((px - ax) * (p.1 as f64 - py) - (px - p.0) * (ay - py)).abs();
            if ar > area {
                area = ar;
                best = start + j;
            }
        }
        out.push(env[best]);
        a = best;
    }
    out.push(env[n - 1]);
    *env = out;
    true
}

/// The envelope made one that plays in any wider range as it does in `lo..=hi` (ISSUES #1013): a stretch
/// between two keyframes that stays inside keeps its curve, one that leaves it is stored as it is
/// played (`bake_lane`).
///
/// `new` is a keyframe that just came, which plays as it is asked to. Its neighbours stay the two it came
/// between, so the stretches beside it are never stored: where their curve would go farther than the range
/// and the new keyframe, their handles are shortened (ISSUES #1029, `pull_in`). Keyframes may come before it:
/// `new` follows. `tol`: how far from its curve a stretch may be stored.
pub fn keep_played(env: &mut Vec<(f64, f32)>, hs: &mut Vec<Handles>, (lo, hi): (f32, f32), tol: impl Fn(&[(f64, f32)]) -> f32, new: Option<&mut usize>) {
    let n = env.len();
    let within = |v| crate::audio::fit(v, lo, hi);
    let is_new = |i: usize| new.as_ref().is_some_and(|at| **at == i);
    if !has_curves(n, hs) {
        env.iter_mut().enumerate().filter(|(i, _)| !is_new(*i)).for_each(|(_, k)| k.1 = within(k.1));
        return;
    }
    // (each new keyframe, its handles, and whether a stored stretch follows it)
    let mut out: Vec<((f64, f32), Handles, bool)> = Vec::with_capacity(n);
    let mut came = None;
    // (what the stored stretch before plays at its end: not its keyframe's value where that, or the one it
    // starts with, is no number)
    let mut end: Option<(f32, f32)> = None;
    for i in 0..n {
        let mut key = if is_new(i) { env[i] } else { (env[i].0, within(env[i].1)) };
        if let Some((v, _)) = end.take().filter(|(v, tol)| (v - key.1).abs() > *tol) {
            if env[i].1.is_finite() {
                out.push(((key.0, v), Handles::default(), true));
            } else {
                key.1 = v;
            }
        }
        came = came.or(is_new(i).then_some(out.len()));
        let beside = is_new(i) || is_new(i + 1);
        let curve = if i + 1 < n && !hs[i].hold && !beside { polyline(&env[i..i + 2], &hs[i..i + 2], false, BAKE_STEPS) } else { vec![] };
        let leaves = curve.iter().any(|k| within(k.1) != k.1);
        out.push((key, hs[i], leaves));
        if leaves {
            let cut: Vec<(f64, f32)> = curve.iter().map(|k| (k.0, within(k.1))).collect();
            let tol = tol(&cut).max(1e-4);
            let played = simplify(&cut, tol);
            end = cut.last().map(|k| (k.1, tol));
            out.extend(played[1..played.len() - 1].iter().map(|k| (*k, Handles::default(), true)));
        }
    }
    // a curve that ends at a stored stretch has a straight handle on that side
    for i in 0..out.len() {
        let (k, before) = (out[i].0, i > 0 && out[i - 1].2);
        let third = |to: (f64, f32)| ((to.0 - k.0) / 3.0, (to.1 - k.1) / 3.0);
        let (back, on) = (before.then(|| third(out[i - 1].0)), out.get(i + 1).filter(|_| out[i].2).map(|o| third(o.0)));
        let last = i + 1 == out.len();
        let h = &mut out[i].1;
        if !h.on || (before || i == 0) && (on.is_some() || last) {
            *h = Handles { hold: h.hold, ..Default::default() };
            continue;
        }
        if let Some((dt, dv)) = back {
            (h.in_dt, h.in_dv, h.broken) = (dt, dv, true);
        }
        if let Some((dt, dv)) = on {
            (h.out_dt, h.out_dv, h.broken) = (dt, dv, true);
        }
    }
    *env = out.iter().map(|o| o.0).collect();
    *hs = out.into_iter().map(|o| o.1).collect();
    if let (Some(at), Some(new)) = (came, new) {
        *new = at;
        let range = (lo.min(env[at].1), hi.max(env[at].1));
        for i in [at.checked_sub(1), (at + 1 < env.len()).then_some(at)].into_iter().flatten() {
            pull_in(env, hs, i, range);
        }
    }
}

/// The handles of the stretch from keyframe `i` to the next, both in `lo..=hi`, shortened as far as its
/// curve needs to stay there: not at all where it does (ISSUES #1040).
fn pull_in(env: &[(f64, f32)], hs: &mut [Handles], i: usize, (lo, hi): (f32, f32)) {
    if hs[i].hold || !hs[i].on && !hs[i + 1].on {
        return;
    }
    // what the curve is without its handles, and what they add
    let mut flat = [hs[i], hs[i + 1]];
    (flat[0].out_dv, flat[1].in_dv) = (0.0, 0.0);
    let (with, without) = (controls(env, hs, i, None), controls(&env[i..i + 2], &flat, 0, None));
    let keep = (1..BAKE_STEPS).fold(1.0f64, |keep, k| {
        let u = k as f64 / BAKE_STEPS as f64;
        let (base, v) = (bez(&without, u).1, bez(&with, u).1);
        let edge = f64::from(if v > base { hi } else { lo });
        // (a hair less: between two of these points the curve is a little farther out)
        if (v - base).abs() > (edge - base).abs() { keep.min((edge - base) / (v - base) * 0.999) } else { keep }
    }) as f32;
    if keep < 1.0 {
        (hs[i].out_dv, hs[i + 1].in_dv) = (hs[i].out_dv * keep, hs[i + 1].in_dv * keep);
        (hs[i].broken, hs[i + 1].broken) = (true, true);
    }
}

/// Insert a keyframe at its place in time; returns its index. The handles list follows.
pub fn insert_key(env: &mut Vec<(f64, f32)>, hs: &mut Vec<Handles>, t: f64, v: f32) -> usize {
    fit(hs, env.len());
    let idx = env.iter().position(|e| e.0 > t).unwrap_or(env.len());
    env.insert(idx, (t, v));
    hs.insert(idx, Handles::default());
    idx
}

/// Remove keyframe `i` (and its handles).
pub fn remove_key(env: &mut Vec<(f64, f32)>, hs: &mut Vec<Handles>, i: usize) {
    fit(hs, env.len());
    if i < env.len() {
        env.remove(i);
        hs.remove(i);
    }
}

/// Straight-line value of an envelope (held at both ends; `empty` when it has no keyframes).
fn linear(env: &[(f64, f32)], t: f64, empty: f32) -> f32 {
    match env.len() {
        0 => empty,
        1 => env[0].1,
        _ => {
            if t <= env[0].0 {
                return env[0].1;
            }
            for w in env.windows(2) {
                let (t0, d0) = w[0];
                let (t1, d1) = w[1];
                if t <= t1 {
                    let f = if t1 - t0 > 1e-12 {
                        ((t - t0) / (t1 - t0)) as f32
                    } else {
                        1.0
                    };
                    return d0 + (d1 - d0) * f;
                }
            }
            env[env.len() - 1].1
        }
    }
}

/// Monotone (Fritsch-Carlson) tangents for a smooth curve through the points that never overshoots.
fn monotone_tangents(p: &[(f64, f32)]) -> Vec<f64> {
    let n = p.len();
    if n < 2 {
        return vec![0.0; n];
    }
    let d: Vec<f64> = p
        .windows(2)
        .map(|w| {
            if w[1].0 - w[0].0 > 1e-12 {
                (w[1].1 - w[0].1) as f64 / (w[1].0 - w[0].0)
            } else {
                0.0
            }
        })
        .collect();
    let mut m = vec![0.0; n];
    m[0] = d[0];
    m[n - 1] = d[n - 2];
    for i in 1..n - 1 {
        m[i] = if d[i - 1] * d[i] <= 0.0 {
            0.0
        } else {
            (d[i - 1] + d[i]) * 0.5
        };
    }
    for i in 0..n - 1 {
        if d[i].abs() < 1e-12 {
            m[i] = 0.0;
            m[i + 1] = 0.0;
            continue;
        }
        let a = m[i] / d[i];
        let b = m[i + 1] / d[i];
        let s = a * a + b * b;
        if s > 9.0 {
            let k = 3.0 / s.sqrt();
            m[i] = k * a * d[i];
            m[i + 1] = k * b * d[i];
        }
    }
    m
}

/// The cubic Bezier control points of the segment from keyframe `i` to `i + 1`, in (t, v).
/// A side without handles uses the straight line's third point (or, when `smooth`, the
/// monotone spline's tangent), so a curve meets a corner cleanly.
fn controls(
    env: &[(f64, f32)],
    hs: &[Handles],
    i: usize,
    smooth_m: Option<&[f64]>,
) -> [(f64, f64); 4] {
    let (t0, v0) = (env[i].0, env[i].1 as f64);
    let (t1, v1) = (env[i + 1].0, env[i + 1].1 as f64);
    let seg = (t1 - t0).max(1e-12);
    let a = h_at(hs, env.len(), i);
    let b = h_at(hs, env.len(), i + 1);
    let p1 = if a.on {
        let dt = a.out_dt.clamp(0.0, seg);
        // a handle pulled past the next keyframe keeps its direction, shortened to fit
        let k = if a.out_dt > seg && a.out_dt > 0.0 {
            seg / a.out_dt
        } else {
            1.0
        };
        (t0 + dt, v0 + a.out_dv as f64 * k)
    } else if let Some(m) = smooth_m {
        (t0 + seg / 3.0, v0 + m[i] * seg / 3.0)
    } else {
        (t0 + seg / 3.0, v0 + (v1 - v0) / 3.0)
    };
    let p2 = if b.on {
        let dt = b.in_dt.clamp(-seg, 0.0);
        let k = if -b.in_dt > seg && b.in_dt < 0.0 {
            seg / -b.in_dt
        } else {
            1.0
        };
        (t1 + dt, v1 + b.in_dv as f64 * k)
    } else if let Some(m) = smooth_m {
        (t1 - seg / 3.0, v1 - m[i + 1] * seg / 3.0)
    } else {
        (t1 - seg / 3.0, v1 - (v1 - v0) / 3.0)
    };
    [(t0, v0), p1, p2, (t1, v1)]
}

#[inline]
fn bez(c: &[(f64, f64); 4], u: f64) -> (f64, f64) {
    let w = 1.0 - u;
    let a = w * w * w;
    let b = 3.0 * w * w * u;
    let cc = 3.0 * w * u * u;
    let d = u * u * u;
    (
        a * c[0].0 + b * c[1].0 + cc * c[2].0 + d * c[3].0,
        a * c[0].1 + b * c[1].1 + cc * c[2].1 + d * c[3].1,
    )
}

/// Value of the segment's curve at time `t` (the time control points are kept inside the
/// segment, so time only goes forward and bisection finds the one matching point).
fn seg_value(c: &[(f64, f64); 4], t: f64) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..40 {
        let m = 0.5 * (lo + hi);
        if bez(c, m).0 < t {
            lo = m;
        } else {
            hi = m;
        }
    }
    bez(c, 0.5 * (lo + hi)).1
}

/// Value of a (possibly curved) envelope at `t`, held at both ends; `empty` without keyframes.
/// `smooth`: segments without handles follow a monotone spline instead of straight lines (fades).
pub fn eval(env: &[(f64, f32)], hs: &[Handles], t: f64, empty: f32, smooth: bool) -> f32 {
    let curved = has_curves(env.len(), hs);
    if (!curved && !smooth) || env.len() < 2 {
        return linear(env, t, empty);
    }
    if t <= env[0].0 {
        return env[0].1;
    }
    let n = env.len();
    if t >= env[n - 1].0 {
        return env[n - 1].1;
    }
    let i = env
        .partition_point(|e| e.0 <= t)
        .saturating_sub(1)
        .min(n - 2);
    let a = h_at(hs, n, i);
    let b = h_at(hs, n, i + 1);
    if a.hold {
        return env[i].1;
    }
    if !smooth && !a.on && !b.on {
        let (t0, d0) = env[i];
        let (t1, d1) = env[i + 1];
        let f = if t1 - t0 > 1e-12 {
            ((t - t0) / (t1 - t0)) as f32
        } else {
            1.0
        };
        return d0 + (d1 - d0) * f;
    }
    let m = if smooth {
        Some(monotone_tangents(env))
    } else {
        None
    };
    let c = controls(env, hs, i, m.as_deref());
    seg_value(&c, t) as f32
}

/// How many points of a curve between two keyframes `bake` looks at.
const BAKE_STEPS: usize = 64;

/// Points along the curve for drawing: (t, v), dense where it bends.
pub fn polyline(
    env: &[(f64, f32)],
    hs: &[Handles],
    smooth: bool,
    per_seg: usize,
) -> Vec<(f64, f32)> {
    if env.len() < 2 || (!smooth && !has_curves(env.len(), hs)) {
        return env.to_vec();
    }
    let m = if smooth {
        Some(monotone_tangents(env))
    } else {
        None
    };
    let n = env.len();
    let mut out = vec![env[0]];
    for i in 0..n - 1 {
        let a = h_at(hs, n, i);
        let b = h_at(hs, n, i + 1);
        if a.hold {
            // a step: flat to the next keyframe's time, then straight up or down
            out.push((env[i + 1].0, env[i].1));
            out.push(env[i + 1]);
            continue;
        }
        if !smooth && !a.on && !b.on {
            out.push(env[i + 1]);
            continue;
        }

        let c = controls(env, hs, i, m.as_deref());
        for k in 1..=per_seg.max(2) {
            let u = k as f64 / per_seg.max(2) as f64;
            let (t, v) = bez(&c, u);
            out.push((t, v as f32));
        }
    }
    out
}

/// Straight-line keyframes that follow the curve to within `tol` (value units). The result has
/// no handles and is what a player or file format without curves needs. Plain envelopes come
/// back unchanged.
pub fn bake(env: &[(f64, f32)], hs: &[Handles], smooth: bool, tol: f32) -> Vec<(f64, f32)> {
    bake_cut(env, hs, smooth, tol, |v| v)
}

/// `bake` with every value kept within `lo..=hi`, as it plays: a file may hold keyframes past the knob's
/// range, and a handle may bend a curve out of it (a volume curve near +200 dB; REVIEW item 203). It is
/// cut before points are left out, so a stretch plays the same whatever the rest of the envelope does
/// (ISSUES #1013).
pub fn bake_within(env: &[(f64, f32)], hs: &[Handles], tol: f32, lo: f32, hi: f32) -> Vec<(f64, f32)> {
    bake_cut(env, hs, false, tol, |v| crate::audio::fit(v, lo, hi))
}

/// An effect's lane as it plays within `lo..=hi`: as `bake_within`, but each stretch between two keyframes as
/// fine as that stretch asks for (`lane_tolerance`), so nothing elsewhere on the lane changes how it plays.
pub fn bake_lane(env: &[(f64, f32)], hs: &[Handles], lo: f32, hi: f32) -> Vec<(f64, f32)> {
    let cut = |mut line: Vec<(f64, f32)>| {
        line.iter_mut().for_each(|k| k.1 = crate::audio::fit(k.1, lo, hi));
        line
    };
    if env.len() < 2 || !has_curves(env.len(), hs) {
        return cut(env.to_vec());
    }
    let mut out = cut(vec![env[0]]);
    for (keys, hs) in env.windows(2).zip(hs.windows(2)) {
        let line = cut(polyline(keys, hs, false, BAKE_STEPS));
        out.extend(&simplify(&line, lane_tolerance(&line, lo, hi))[1..]);
    }
    thin(&mut out, &mut Vec::new(), crate::session::MAX_KEYFRAMES);
    out
}

/// How far a lane may play from the curve `line` drawn on it: two thousandths of what the curve itself spans,
/// never of the lane's range, which a keyframe elsewhere may widen a hundredfold (ISSUES #1013).
pub fn lane_tolerance(line: &[(f64, f32)], lo: f32, hi: f32) -> f32 {
    let (least, most) = line.iter().filter(|k| k.1.is_finite()).fold((f32::MAX, f32::MIN), |(a, b), k| (a.min(k.1), b.max(k.1)));
    ((most - least).min((hi - lo).abs()) * 0.002).max(1e-4)
}

fn bake_cut(env: &[(f64, f32)], hs: &[Handles], smooth: bool, tol: f32, cut: impl Fn(f32) -> f32) -> Vec<(f64, f32)> {
    let mut dense = polyline(env, hs, smooth, BAKE_STEPS);
    dense.iter_mut().for_each(|k| k.1 = cut(k.1));
    if !smooth && !has_curves(env.len(), hs) {
        return dense;
    }
    let mut out = simplify(&dense, tol.max(1e-4));
    // never more keyframes than a session keeps: Convert for Audition (and a split or trim of a
    // curved envelope) made up to 64 per segment, which the next open thinned or cut (ISSUES #599)
    thin(&mut out, &mut Vec::new(), crate::session::MAX_KEYFRAMES);
    out
}

/// Ramer-Douglas-Peucker on (t, v), measuring the vertical (value) error at each point.
pub(crate) fn simplify(p: &[(f64, f32)], tol: f32) -> Vec<(f64, f32)> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[p.len() - 1] = true;
    let mut stack = vec![(0usize, p.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (ta, va) = p[a];
        let (tb, vb) = p[b];
        let mut worst = (0.0f32, 0usize);
        for (k, q) in p.iter().enumerate().take(b).skip(a + 1) {
            let f = if tb - ta > 1e-12 {
                ((q.0 - ta) / (tb - ta)) as f32
            } else {
                0.0
            };
            let e = (q.1 - (va + (vb - va) * f)).abs();
            if e > worst.0 {
                worst = (e, k);
            }
        }
        if worst.0 > tol {
            keep[worst.1] = true;
            stack.push((a, worst.1));
            stack.push((worst.1, b));
        }
    }
    p.iter()
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|(q, _)| *q)
        .collect()
}

/// Default handles for keyframe `i`: along the line through its neighbours (Catmull-Rom like),
/// a third of the way to each neighbour, so turning handles on keeps the curve's shape close.
pub fn auto_handles(env: &[(f64, f32)], i: usize) -> Handles {
    let n = env.len();
    if n == 0 || i >= n {
        return Handles::default();
    }
    let prev = if i > 0 { env[i - 1] } else { env[i] };
    let next = if i + 1 < n { env[i + 1] } else { env[i] };
    let span = next.0 - prev.0;
    let slope = if span > 1e-12 {
        (next.1 - prev.1) as f64 / span
    } else {
        0.0
    };
    // ends get a flat handle
    let slope = if i == 0 || i + 1 == n { 0.0 } else { slope };
    let li = if i > 0 {
        (env[i].0 - prev.0) / 3.0
    } else {
        (next.0 - env[i].0) / 3.0
    };
    let lo = if i + 1 < n {
        (next.0 - env[i].0) / 3.0
    } else {
        li
    };
    let li = li.max(1e-4);
    let lo = lo.max(1e-4);
    Handles {
        on: true,
        broken: false,
        in_dt: -li,
        in_dv: (-slope * li) as f32,
        out_dt: lo,
        out_dv: (slope * lo) as f32,
        hold: false,
    }
}

/// Fade points: (fraction through the fade from the silent end, gain 0..1). The implied ends are
/// (0, 0) and (1, 1). Returns the gain at `x` (0..1); without points the plain fade curve is used.
pub fn fade_gain(pts: &[(f64, f32)], hs: &[Handles], x: f64, base: &dyn Fn(f64) -> f32) -> f32 {
    if pts.is_empty() {
        return base(x);
    }
    let (full, fh) = fade_full(pts, hs);
    // smooth only with Preferences > Multitrack Clips > Smooth curves through fade points: with
    // it off, a segment without handles is straight (it followed the spline anyway, ISSUES #530)
    eval(&full, &fh, x.clamp(0.0, 1.0), 1.0, crate::prefs::smooth_fade_points()).clamp(0.0, 1.0)
}

/// Smooth handles for point `i` that never make the curve overshoot or turn back between its
/// neighbours (the slope is the harmonic mean of the two sides, flat at a peak or a dip), so a
/// smoothed fade still only rises (or only falls) where its points do.
fn monotone_handles(pts: &[(f64, f32)], i: usize) -> Handles {
    let (Some(&(x0, y0)), Some(&(x1, y1)), Some(&(x2, y2))) =
        (pts.get(i.wrapping_sub(1)), pts.get(i), pts.get(i + 1))
    else {
        return Handles::default();
    };
    let (w0, w1) = ((x1 - x0).max(1e-9), (x2 - x1).max(1e-9));
    let (dp, dn) = ((y1 - y0) as f64 / w0, (y2 - y1) as f64 / w1);
    let m = if dp * dn <= 0.0 {
        0.0
    } else {
        2.0 * dp * dn / (dp + dn)
    };
    let (li, lo) = (w0 / 3.0, w1 / 3.0);
    Handles {
        on: true,
        broken: false,
        in_dt: -li,
        in_dv: (-m * li) as f32,
        out_dt: lo,
        out_dv: (m * lo) as f32,
        hold: false,
    }
}

/// The fade points with their implied ends, and the handles to match.
pub fn fade_full(pts: &[(f64, f32)], hs: &[Handles]) -> (Vec<(f64, f32)>, Vec<Handles>) {
    let mut full = Vec::with_capacity(pts.len() + 2);
    full.push((0.0, 0.0));
    full.extend(
        pts.iter()
            .map(|(x, g)| (x.clamp(1e-4, 1.0 - 1e-4), g.clamp(0.0, 1.0))),
    );
    full.push((1.0, 1.0));
    let mut fh = vec![Handles::default()];
    if hs.len() == pts.len() {
        fh.extend(hs.iter().copied());
    } else {
        fh.extend(std::iter::repeat_n(Handles::default(), pts.len()));
    }
    fh.push(Handles::default());
    // Preferences > Multitrack Clips > Smooth curves through fade points: a point without
    // handles of its own gets smooth ones (the drawing and the sound both follow this)
    if crate::prefs::smooth_fade_points() {
        for (i, h) in fh.iter_mut().enumerate().take(full.len().saturating_sub(1)).skip(1) {
            if !h.on {
                *h = monotone_handles(&full, i);
            }
        }
    }
    (full, fh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_envelope_is_unchanged_by_empty_handles() {
        let env = vec![(0.0, 0.0), (1.0, -12.0)];
        assert!((eval(&env, &[], 0.5, 0.0, false) + 6.0).abs() < 1e-5);
        assert_eq!(bake(&env, &[], false, 0.1), env);
    }

    #[test]
    fn handles_bend_the_curve_and_bake_follows_it() {
        let env = vec![(0.0, 0.0), (1.0, -12.0)];
        // flat handles at both ends: an S-curve that is still 0 near the start
        let hs = vec![Handles::smooth(0.4, 0.0), Handles::smooth(0.4, 0.0)];
        let early = eval(&env, &hs, 0.1, 0.0, false);
        assert!(early > -1.5, "{early}");
        let mid = eval(&env, &hs, 0.5, 0.0, false);
        assert!((mid + 6.0).abs() < 0.3, "{mid}");
        let baked = bake(&env, &hs, false, 0.05);
        assert!(baked.len() > 2);
        for k in 0..=20 {
            let t = k as f64 / 20.0;
            let a = eval(&env, &hs, t, 0.0, false);
            let b = eval(&baked, &[], t, 0.0, false);
            assert!((a - b).abs() < 0.1, "{t} {a} {b}");
        }
    }

    #[test]
    fn mismatched_handles_are_ignored_and_keys_keep_them_in_step() {
        let mut env = vec![(0.0, 0.0), (2.0, -6.0)];
        let mut hs = vec![Handles::default(); 5];
        assert!((eval(&env, &hs, 1.0, 0.0, false) + 3.0).abs() < 1e-5);
        hs.clear();
        let i = insert_key(&mut env, &mut hs, 1.0, -10.0);
        assert_eq!(i, 1);
        assert_eq!(hs.len(), 3);
        hs[1] = auto_handles(&env, 1);
        remove_key(&mut env, &mut hs, 0);
        assert_eq!((env.len(), hs.len()), (2, 2));
        assert!(hs[0].on);
    }

    #[test]
    fn fade_points_shape_the_fade_and_stay_in_range() {
        let base = |x: f64| x as f32;
        assert!((fade_gain(&[], &[], 0.25, &base) - 0.25).abs() < 1e-6);
        let pts = vec![(0.5, 0.9)];
        let g = fade_gain(&pts, &[], 0.5, &base);
        assert!((g - 0.9).abs() < 1e-3);
        for k in 0..=50 {
            let g = fade_gain(&pts, &[], k as f64 / 50.0, &base);
            assert!((0.0..=1.0).contains(&g));
        }
        // rising all the way (monotone: no dip below an earlier value)
        let mut last = -1.0;
        for k in 0..=50 {
            let g = fade_gain(&pts, &[], k as f64 / 50.0, &base);
            assert!(g >= last - 1e-5);
            last = g;
        }
    }
}
