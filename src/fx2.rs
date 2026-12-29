//! The Effects menu's own effects that craft-libs has none of the same kind for (the others play
//! on craft's: `fxcraft`): the Echo's delay, the Speech Volume Leveler, the Center Channel
//! Extractor and the Graphic Phase Shifter's fixed shift, with the filter bank the equalizer
//! graphs use and the click repair Auto Heal runs. Original textbook DSP; every processor is
//! realtime-safe (no allocation in steady state beyond first use) and never panics on odd values.

use crate::audio::undb;
use crate::dsp::{Biquad, BqState, FilterKind, Processor};
use std::f32::consts::PI;

/// At least `n` entries in `v`, new ones made by `init`. `init` runs only when entries are
/// missing: given a value, a `vec![...]` was built and freed on every block, on the audio
/// thread (REVIEW item 38).
pub(crate) fn ensure<T>(v: &mut Vec<T>, n: usize, init: impl Fn() -> T) {
    while v.len() < n {
        v.push(init());
    }
}

pub(crate) fn frames(buf: &[Vec<f32>]) -> usize {
    buf.first().map(|c| c.len()).unwrap_or(0)
}

pub(crate) fn coef(ms: f32, rate: f32) -> f32 {
    (-1.0 / ((ms.max(0.01) / 1000.0) * rate)).exp()
}

// ---------------------------------------------------------------- modulation

// ---------------------------------------------------------------- delays

/// Delay with a darkening, saturating feedback path (tape/analog character) and stereo spread.
pub struct AnalogDelay {
    len: [usize; 2],
    /// How long the lines are: the longest time and spread, so a new time glides within them
    /// (ISSUES #416, #801).
    room: usize,
    fb: f32,
    mix: f32,
    drive: f32,
    /// `glide_coef` at its rate.
    k: f32,
    lines: Vec<crate::dsp::GlideLine>,
    lp: Vec<BqState>,
    filt: Biquad,
}

impl AnalogDelay {
    pub fn new(
        rate: f32,
        time_ms: f32,
        feedback: f32,
        drive: f32,
        spread_ms: f32,
        mix: f32,
        tone_hz: f32,
    ) -> Self {
        let l = ((time_ms.max(1.0) / 1000.0) * rate) as usize;
        let r = (((time_ms + spread_ms).max(1.0) / 1000.0) * rate) as usize;
        AnalogDelay {
            len: [l.max(1), r.max(1)],
            // the longest time (5 s) and a long spread (ISSUES.md #607)
            room: crate::dsp::line_room(rate, 6.0),
            fb: feedback.clamp(0.0, 0.97),
            mix: mix.clamp(0.0, 1.0),
            drive: drive.max(0.0),
            k: crate::dsp::glide_coef(rate),
            lines: vec![],
            lp: vec![],
            filt: Biquad::new(FilterKind::LowPass, rate, tone_hz.max(200.0), 0.707, 0.0),
        }
    }
}

impl Processor for AnalogDelay {
    fn prepare(&mut self, channels: usize) {
        for ci in self.lines.len()..channels {
            self.lines.push(crate::dsp::GlideLine::new(self.room, self.len[ci % 2]));
        }
        ensure(&mut self.lp, channels, BqState::default);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<AnalogDelay>() else {
            return false;
        };
        self.fb = f.fb;
        self.mix = f.mix;
        self.drive = f.drive;
        self.filt = f.filt;
        // new times glide there inside the lines' room (held at it, never grown here; ISSUES.md
        // #607, #801)
        self.len = f.len;
        for (ci, l) in self.lines.iter_mut().enumerate() {
            l.set(self.len[ci % 2].max(1));
        }
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        for ci in self.lines.len()..buf.len() {
            self.lines.push(crate::dsp::GlideLine::new(self.room, self.len[ci % 2]));
        }
        ensure(&mut self.lp, buf.len(), BqState::default);
        let k = 1.0 + self.drive * 4.0;
        let norm = 1.0 / k.tanh().max(1e-3);
        for (ci, c) in buf.iter_mut().enumerate() {
            let line = &mut self.lines[ci];
            for s in c.iter_mut().take(n) {
                let d = line.read(self.k);
                let fed = self.lp[ci].run(&self.filt, *s + d * self.fb);
                // the feedback and its filter flushed: a fading tail never runs on in
                // denormals (ISSUES #418)
                self.lp[ci].flush();
                line.write(crate::dsp::flush_denormal(if self.drive > 0.0 {
                    (fed * k).tanh() * norm
                } else {
                    fed
                }));
                *s = *s * (1.0 - self.mix * 0.5) + d * self.mix;
            }
        }
    }
}

// ---------------------------------------------------------------- dynamics

/// Speech volume leveler: slow automatic gain towards a target level, frozen in pauses.
pub struct Leveler {
    target: f32,
    max_gain: f32,
    gate: f32,
    rms: f32,
    gain: f32,
    a_rms: f32,
    a_gain: f32,
}

impl Leveler {
    pub fn new(rate: f32, target_db: f32, max_gain_db: f32, gate_db: f32, speed: f32) -> Self {
        let s = speed.clamp(0.05, 1.0);
        Leveler {
            target: undb(target_db),
            max_gain: undb(max_gain_db.max(0.0)),
            gate: undb(gate_db),
            rms: 0.0,
            gain: 1.0,
            a_rms: coef(300.0, rate),
            a_gain: coef(1500.0 / s, rate),
        }
    }
}

impl Processor for Leveler {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Leveler>() else {
            return false;
        };
        self.target = f.target;
        self.max_gain = f.max_gain;
        self.gate = f.gate;
        self.a_rms = f.a_rms;
        self.a_gain = f.a_gain;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        for i in 0..n {
            let p = buf.iter().map(|c| c[i] * c[i]).sum::<f32>() / buf.len().max(1) as f32;
            self.rms = p + self.a_rms * (self.rms - p);
            let r = self.rms.sqrt();
            if r > self.gate {
                let want = (self.target / r.max(1e-6)).clamp(1.0 / self.max_gain, self.max_gain);
                self.gain = want + self.a_gain * (self.gain - want);
            }
            for c in buf.iter_mut() {
                c[i] = (c[i] * self.gain).clamp(-1.0, 1.0);
            }
        }
    }
}

// ---------------------------------------------------------------- stereo

/// Center channel extractor: keep or remove what is identical in both channels, in a band.
pub struct CenterChannel {
    extract: bool,
    level: f32,
    /// The level playing now: it glides to `level` (ISSUES #801).
    level_now: f32,
    k: f32,
    bp_lo: Biquad,
    bp_hi: Biquad,
    st: [BqState; 2],
}

impl CenterChannel {
    pub fn new(rate: f32, extract: bool, level_db: f32, lo_hz: f32, hi_hz: f32) -> Self {
        CenterChannel {
            extract,
            level: undb(level_db),
            level_now: undb(level_db),
            k: crate::dsp::glide_coef(rate),
            bp_lo: Biquad::new(
                FilterKind::HighPass,
                rate,
                crate::audio::fit(lo_hz, 20.0, rate * 0.4),
                0.707,
                0.0,
            ),
            bp_hi: Biquad::new(
                FilterKind::LowPass,
                rate,
                crate::audio::fit(hi_hz, lo_hz + 50.0, rate * 0.45),
                0.707,
                0.0,
            ),
            st: [BqState::default(); 2],
        }
    }
}

impl Processor for CenterChannel {
    /// New settings taken over in place: the filters' state and the level stay (rebuilt, its
    /// filters started from silence and the band jumped; ISSUES #801).
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<CenterChannel>() else {
            return false;
        };
        if f.extract != self.extract {
            return false;
        }
        self.level = f.level;
        self.bp_lo = f.bp_lo;
        self.bp_hi = f.bp_hi;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() < 2 {
            return;
        }
        let n = frames(buf);
        let (a, b) = buf.split_at_mut(1);
        for i in 0..n {
            crate::dsp::glide(&mut self.level_now, self.level, self.k, f32::MAX);
            let level = self.level_now;
            let (l, r) = (a[0][i], b[0][i]);
            let mid = (l + r) * 0.5;
            let hp = self.st[0].run(&self.bp_lo, mid);
            let band = self.st[1].run(&self.bp_hi, hp);
            if self.extract {
                let side = (l - r) * 0.5;
                // keep the centre band, attenuate everything else
                let keep = band * level;
                a[0][i] = keep + (mid - band + side) * 0.1;
                b[0][i] = keep + (mid - band - side) * 0.1;
            } else {
                // remove (or turn down) the centre band
                let cut = band * (1.0 - level.min(1.0));
                a[0][i] = l - cut;
                b[0][i] = r - cut;
            }
        }
    }
}

/// Phase shifter: a first-order all-pass per channel tuned so the shift at `freq` is `deg`.
pub struct PhaseShift {
    a: [f32; 2],
    z: [(f32, f32); 2],
}

impl PhaseShift {
    pub fn new(rate: f32, left_deg: f32, right_deg: f32, freq: f32) -> Self {
        let coef_for = |deg: f32| {
            let phi = (deg.clamp(-179.0, 179.0)).to_radians();
            let w = 2.0 * PI * crate::audio::fit(freq, 20.0, rate * 0.45) / rate;
            // first-order all-pass phase: -2*atan(((1-a)/(1+a))*tan(w/2)); solve for a
            let t = (w / 2.0).tan();
            let k = (-phi / 2.0).tan() / t.max(1e-6);
            ((1.0 - k) / (1.0 + k)).clamp(-0.999, 0.999)
        };
        PhaseShift {
            a: [coef_for(left_deg), coef_for(right_deg)],
            z: [(0.0, 0.0); 2],
        }
    }
}

impl Processor for PhaseShift {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        for (ci, c) in buf.iter_mut().enumerate().take(2) {
            let a = self.a[ci];
            if a.abs() < 1e-6 && ci < 2 {
                continue;
            }
            let (mut x1, mut y1) = self.z[ci];
            for s in c.iter_mut() {
                let y = a * *s + x1 - a * y1;
                x1 = *s;
                y1 = y;
                *s = y;
            }
            self.z[ci] = (x1, y1);
        }
    }
}

// ---------------------------------------------------------------- filters

// ---------------------------------------------------------------- reverbs

// ---------------------------------------------------------------- restoration (STFT)

// ---------------------------------------------------------------- clicks

/// Repair clicks in one channel in place. Returns how many samples were fixed.
pub fn declick(x: &mut [f32], sensitivity: f32) -> usize {
    declick_with(x, sensitivity, &mut vec![], &mut vec![])
}

/// `declick` with its working buffers given (kept by the playing Click Remover, so nothing is
/// allocated on the audio thread; REVIEW item 38).
pub(crate) fn declick_with(x: &mut [f32], sensitivity: f32, res: &mut Vec<f32>, total: &mut Vec<f64>) -> usize {
    let n = x.len();
    if n < 16 {
        return 0;
    }
    // residual of a 2nd-order linear prediction
    res.clear();
    res.resize(n, 0.0);
    for i in 2..n {
        res[i] = x[i] - (2.0 * x[i - 1] - x[i - 2]);
    }
    let win = 256usize;
    let mut fixed = 0;
    let k = 4.0 + (1.0 - sensitivity) * 16.0;
    // running totals of the residual's size, so each sample's local average is one
    // subtraction (it summed 256 values for every sample)
    total.clear();
    total.resize(n + 1, 0.0);
    for (j, r) in res.iter().enumerate() {
        total[j + 1] = total[j] + r.abs() as f64;
    }
    let mut i = 2;
    while i < n - 2 {
        let a = i.saturating_sub(win / 2);
        let b = (i + win / 2).min(n);
        let mut s = ((total[b] - total[a]) / (b - a) as f64) as f32;
        s = s.max(1e-4);
        if res[i].abs() > k * s {
            // extent of the click
            let mut j = i;
            while j < n - 2 && j - i < 48 && res[j].abs() > k * s * 0.3 {
                j += 1;
            }
            let l = i.saturating_sub(2);
            let r = (j + 2).min(n - 1);
            let (y0, y1) = (x[l], x[r]);
            for (t, v) in x.iter_mut().enumerate().take(r).skip(l + 1) {
                let f = (t - l) as f32 / (r - l) as f32;
                let f = f * f * (3.0 - 2.0 * f);
                *v = y0 + (y1 - y0) * f;
            }
            fixed += r - l - 1;
            i = r + 1;
        } else {
            i += 1;
        }
    }
    fixed
}

// ---------------------------------------------------------------- chains of the above

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn tone(n: usize, hz: f32) -> Vec<Vec<f32>> {
        vec![
            (0..n)
                .map(|i| (2.0 * PI * hz * i as f32 / 48000.0).sin() * 0.5)
                .collect();
            2
        ]
    }

    fn finite(b: &[Vec<f32>]) -> bool {
        b.iter().flat_map(|c| c.iter()).all(|v| v.is_finite())
    }

    #[test]
    fn processors_are_finite_and_bounded() {
        let r = 48000.0;
        let mut ps: Vec<Box<dyn Processor>> = vec![
            Box::new(AnalogDelay::new(r, 200.0, 0.6, 0.5, 20.0, 0.4, 3000.0)),
            Box::new(Leveler::new(r, -20.0, 12.0, -50.0, 0.5)),
            Box::new(CenterChannel::new(r, true, 0.0, 100.0, 8000.0)),
            Box::new(PhaseShift::new(r, 90.0, -90.0, 1000.0)),
        ];
        for p in ps.iter_mut() {
            let mut b = tone(9000, 440.0);
            p.process(&mut b);
            assert!(finite(&b));
            assert!(b.iter().flat_map(|c| c.iter()).all(|v| v.abs() < 8.0));
        }
    }

    #[test]
    fn declick_repairs_a_spike() {
        let mut x: Vec<f32> = (0..4000).map(|i| (i as f32 * 0.01).sin() * 0.3).collect();
        x[2000] = 0.95;
        x[2001] = -0.9;
        let fixed = declick(&mut x, 0.6);
        assert!(fixed > 0);
        assert!(x[2000].abs() < 0.4 && x[2001].abs() < 0.4);
    }
}
