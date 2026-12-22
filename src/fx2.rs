//! More effects: modulation, delays, dynamics, filters, reverbs, special, stereo imagery and
//! restoration. All are original textbook DSP; every processor is realtime-safe (no allocation in
//! steady state beyond first use) and never panics on odd parameter values.

use crate::audio::undb;
use crate::dsp::{Biquad, BqState, FilterKind, Freeverb, Processor};
use std::f32::consts::PI;

/// At least `n` entries in `v`, new ones made by `init`. `init` runs only when entries are
/// missing: given a value, a `vec![...]` was built and freed on every block, on the audio
/// thread (REVIEW item 38).
fn ensure<T>(v: &mut Vec<T>, n: usize, init: impl Fn() -> T) {
    while v.len() < n {
        v.push(init());
    }
}

fn frames(buf: &[Vec<f32>]) -> usize {
    buf.first().map(|c| c.len()).unwrap_or(0)
}

fn coef(ms: f32, rate: f32) -> f32 {
    (-1.0 / ((ms.max(0.01) / 1000.0) * rate)).exp()
}

// ---------------------------------------------------------------- modulation

/// Swept all-pass phaser.
pub struct Phaser {
    rate: f32,
    lfo: f32,
    inc: f32,
    stages: usize,
    depth: f32,
    fb: f32,
    mix: f32,
    lo: f32,
    hi: f32,
    state: Vec<(Vec<f32>, f32)>,
}

impl Phaser {
    pub fn new(rate: f32, stages: u32, lfo_hz: f32, depth: f32, feedback: f32, mix: f32) -> Self {
        // the sweep stays below Nyquist: past it the all-pass coefficient leaves -1..1 and the
        // state blows up (a 6 kHz file went silent after the default Phaser, ISSUES #420)
        let top = 0.45 * rate.max(1.0);
        let hi = 4000.0f32.min(top);
        let lo = 200.0f32.min(hi * 0.5);
        Phaser {
            rate,
            lfo: 0.0,
            inc: 2.0 * PI * lfo_hz.max(0.01) / rate,
            stages: (stages.clamp(2, 12) as usize) & !1,
            depth: depth.clamp(0.0, 1.0),
            fb: feedback.clamp(-0.95, 0.95),
            mix: mix.clamp(0.0, 1.0),
            lo,
            hi,
            state: vec![],
        }
    }
}

impl Processor for Phaser {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.state, channels, || (vec![0.0; 12], 0.0));
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Phaser>() else {
            return false;
        };
        if f.stages != self.stages {
            return false;
        }
        self.inc = f.inc;
        self.depth = f.depth;
        self.fb = f.fb;
        self.mix = f.mix;
        self.lo = f.lo;
        self.hi = f.hi;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        ensure(&mut self.state, buf.len(), || (vec![0.0; 12], 0.0));
        for i in 0..n {
            for (ci, c) in buf.iter_mut().enumerate() {
                let ph = self.lfo + ci as f32 * PI * 0.5;
                let sweep = 0.5 + 0.5 * ph.sin() * self.depth;
                let f = self.lo * (self.hi / self.lo).powf(sweep);
                let t = (PI * f / self.rate).tan();
                let a = (t - 1.0) / (t + 1.0);
                let (z, last) = &mut self.state[ci];
                let x = c[i];
                let mut y = x + *last * self.fb;
                // the all-pass states and the feedback flushed: a fading tail never runs on in
                // denormals (ISSUES #418)
                for s in z.iter_mut().take(self.stages) {
                    let out = a * y + *s;
                    *s = crate::dsp::flush_denormal(y - a * out);
                    y = out;
                }
                *last = crate::dsp::flush_denormal(y);
                c[i] = x * (1.0 - self.mix * 0.5) + y * self.mix * 0.5 * 2.0 * 0.5;
            }
            self.lfo = (self.lfo + self.inc) % (2.0 * PI);
        }
    }
}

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

fn env_follow(env: &mut f32, x: f32, att: f32, rel: f32) {
    let k = if x > *env { att } else { rel };
    *env = x + k * (*env - x);
}

/// De-esser: detects energy in the sibilance band and turns that band down.
pub struct DeEsser {
    det: Biquad,
    split_lo: Biquad,
    thr: f32,
    max_red: f32,
    att: f32,
    rel: f32,
    env: f32,
    st: Vec<(BqState, BqState)>,
}

impl DeEsser {
    pub fn new(rate: f32, freq: f32, threshold_db: f32, reduction_db: f32) -> Self {
        DeEsser {
            det: Biquad::new(
                FilterKind::BandPass,
                rate,
                crate::audio::fit(freq, 2000.0, rate * 0.45),
                1.2,
                0.0,
            ),
            split_lo: Biquad::new(
                FilterKind::LowPass,
                rate,
                crate::audio::fit(freq * 0.75, 1500.0, rate * 0.45),
                0.707,
                0.0,
            ),
            thr: undb(threshold_db),
            max_red: undb(-reduction_db.abs()),
            att: coef(1.0, rate),
            rel: coef(60.0, rate),
            env: 0.0,
            st: vec![],
        }
    }
}

impl Processor for DeEsser {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.st, channels, || (BqState::default(), BqState::default()));
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DeEsser>() else {
            return false;
        };
        self.det = f.det;
        self.split_lo = f.split_lo;
        self.thr = f.thr;
        self.max_red = f.max_red;
        self.att = f.att;
        self.rel = f.rel;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        ensure(&mut self.st, buf.len(), || (BqState::default(), BqState::default()));
        for i in 0..n {
            let mut lvl = 0.0f32;
            for (ci, c) in buf.iter().enumerate() {
                lvl = lvl.max(self.st[ci].0.run(&self.det, c[i]).abs());
            }
            env_follow(&mut self.env, lvl, self.att, self.rel);
            let g = if self.env > self.thr {
                (self.thr / self.env).max(self.max_red)
            } else {
                1.0
            };
            for (ci, c) in buf.iter_mut().enumerate() {
                let low = self.st[ci].1.run(&self.split_lo, c[i]);
                let high = c[i] - low;
                c[i] = low + high * g;
            }
        }
    }
}

/// Feed-forward compressor core shared by several effects (dB domain, peak detector).
#[derive(Clone)]
pub struct Comp {
    thr: f32,
    ratio: f32,
    att: f32,
    rel: f32,
    env: f32,
    gain: f32,
}

impl Comp {
    /// The settings of `o`, keeping this compressor's level and gain.
    fn take_settings(&mut self, o: &Comp) {
        self.thr = o.thr;
        self.ratio = o.ratio;
        self.att = o.att;
        self.rel = o.rel;
    }

    pub fn new(rate: f32, thr_db: f32, ratio: f32, att_ms: f32, rel_ms: f32) -> Self {
        Comp {
            thr: thr_db,
            ratio: ratio.max(1.0),
            att: coef(att_ms, rate),
            rel: coef(rel_ms, rate),
            env: 0.0,
            gain: 1.0,
        }
    }
    #[inline]
    pub fn gain_for(&mut self, level: f32) -> f32 {
        env_follow(&mut self.env, level, self.att, self.rel);
        let d = crate::audio::db(self.env);
        let target = if d > self.thr {
            undb((self.thr + (d - self.thr) / self.ratio) - d)
        } else {
            1.0
        };
        let k = if target < self.gain {
            self.att
        } else {
            self.rel
        };
        self.gain = target + k * (self.gain - target);
        self.gain
    }
}

/// Three-band compressor with 2nd-order crossovers (bands sum back flat when untouched).
pub struct Multiband {
    lp1: Biquad,
    lp2: Biquad,
    st: Vec<[BqState; 2]>,
    /// Each channel's three band values in the sample being worked on: one per channel, sized
    /// with `st` (a fixed 8 left channels 9 and up unprocessed, ISSUES #423).
    bands: Vec<[f32; 3]>,
    comps: [Comp; 3],
    makeup: f32,
}

impl Multiband {
    pub fn new(
        rate: f32,
        x1: f32,
        x2: f32,
        thr: [f32; 3],
        ratio: [f32; 3],
        makeup_db: f32,
    ) -> Self {
        let x1 = crate::audio::fit(x1, 40.0, rate * 0.4);
        let x2 = crate::audio::fit(x2, x1 * 1.5, rate * 0.45);
        Multiband {
            lp1: Biquad::new(FilterKind::LowPass, rate, x1, 0.707, 0.0),
            lp2: Biquad::new(FilterKind::LowPass, rate, x2, 0.707, 0.0),
            st: vec![],
            bands: vec![],
            comps: [
                Comp::new(rate, thr[0], ratio[0], 20.0, 200.0),
                Comp::new(rate, thr[1], ratio[1], 10.0, 150.0),
                Comp::new(rate, thr[2], ratio[2], 5.0, 100.0),
            ],
            makeup: undb(crate::audio::fit(makeup_db, -150.0, 150.0)),
        }
    }
}

impl Processor for Multiband {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.st, channels, || [BqState::default(); 2]);
        ensure(&mut self.bands, channels, || [0.0; 3]);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Multiband>() else {
            return false;
        };
        self.lp1 = f.lp1;
        self.lp2 = f.lp2;
        for (c, o) in self.comps.iter_mut().zip(f.comps.iter()) {
            c.take_settings(o);
        }
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        ensure(&mut self.st, buf.len(), || [BqState::default(); 2]);
        ensure(&mut self.bands, buf.len(), || [0.0; 3]);
        let bands = &mut self.bands;
        for i in 0..n {
            let mut lv = [0.0f32; 3];
            for (ci, (ch, band)) in buf.iter().zip(bands.iter_mut()).enumerate() {
                let x = ch[i];
                let low = self.st[ci][0].run(&self.lp1, x);
                let lowmid = self.st[ci][1].run(&self.lp2, x);
                let b = [low, lowmid - low, x - lowmid];
                for (l, v) in lv.iter_mut().zip(b) {
                    *l = l.max(v.abs());
                }
                *band = b;
            }
            let g = [
                self.comps[0].gain_for(lv[0]),
                self.comps[1].gain_for(lv[1]),
                self.comps[2].gain_for(lv[2]),
            ];
            for (ch, b) in buf.iter_mut().zip(bands.iter()) {
                ch[i] = (b[0] * g[0] + b[1] * g[1] + b[2] * g[2]) * self.makeup;
            }
        }
    }
}

/// Dynamics processing: an expander/gate below one threshold, compression above another, then a
/// brick-wall ceiling.
pub struct DynamicsProc {
    gate_thr: f32,
    comp: Comp,
    ceiling: f32,
    env: f32,
    gg: f32,
    att: f32,
    rel: f32,
    makeup: f32,
}

impl DynamicsProc {
    pub fn new(
        rate: f32,
        gate_db: f32,
        comp_db: f32,
        ratio: f32,
        ceiling_db: f32,
        makeup_db: f32,
    ) -> Self {
        DynamicsProc {
            gate_thr: gate_db,
            comp: Comp::new(rate, comp_db, ratio, 8.0, 150.0),
            ceiling: undb(ceiling_db),
            env: 0.0,
            gg: 1.0,
            att: coef(2.0, rate),
            rel: coef(120.0, rate),
            makeup: undb(crate::audio::fit(makeup_db, -150.0, 150.0)),
        }
    }
}

impl Processor for DynamicsProc {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DynamicsProc>() else {
            return false;
        };
        self.gate_thr = f.gate_thr;
        self.comp.take_settings(&f.comp);
        self.ceiling = f.ceiling;
        self.att = f.att;
        self.rel = f.rel;
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        for i in 0..n {
            let lvl = buf.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max);
            env_follow(&mut self.env, lvl, self.att, self.rel);
            // 1:3 downward expansion below the gate threshold
            let d = crate::audio::db(self.env);
            let target = if d < self.gate_thr {
                undb(((d - self.gate_thr) * 2.0).max(-80.0))
            } else {
                1.0
            };
            let k = if target < self.gg { self.att } else { self.rel };
            self.gg = target + k * (self.gg - target);
            let g = self.gg * self.comp.gain_for(lvl) * self.makeup;
            for c in buf.iter_mut() {
                c[i] = (c[i] * g).clamp(-self.ceiling, self.ceiling);
            }
        }
    }
}

/// Compressor followed by gentle tube-style asymmetric saturation.
pub struct TubeComp {
    comp: Comp,
    drive: f32,
    makeup: f32,
}

impl TubeComp {
    pub fn new(
        rate: f32,
        thr: f32,
        ratio: f32,
        att: f32,
        rel: f32,
        drive: f32,
        makeup_db: f32,
    ) -> Self {
        TubeComp {
            comp: Comp::new(rate, thr, ratio, att, rel),
            drive: drive.clamp(0.0, 1.0),
            makeup: undb(crate::audio::fit(makeup_db, -150.0, 150.0)),
        }
    }
}

impl Processor for TubeComp {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<TubeComp>() else {
            return false;
        };
        self.comp.take_settings(&f.comp);
        self.drive = f.drive;
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        let k = 1.0 + self.drive * 3.0;
        for i in 0..n {
            let lvl = buf.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max);
            let g = self.comp.gain_for(lvl) * self.makeup;
            for c in buf.iter_mut() {
                let x = c[i] * g;
                let y = if self.drive > 0.0 {
                    let s = x * k;
                    // asymmetric soft clip: positive side slightly harder (even harmonics)
                    let t = if s >= 0.0 {
                        s.tanh()
                    } else {
                        (s * 0.9).tanh() / 0.9
                    };
                    t / k.tanh().max(1e-3) * (1.0 - self.drive * 0.2) + x * self.drive * 0.2
                } else {
                    x
                };
                c[i] = y;
            }
        }
    }
}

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

/// 2x2 channel matrix (percent of each input in each output).
pub struct ChannelMixer {
    m: [[f32; 2]; 2],
}

impl ChannelMixer {
    pub fn new(ll: f32, lr: f32, rl: f32, rr: f32) -> Self {
        ChannelMixer {
            m: [[ll / 100.0, lr / 100.0], [rl / 100.0, rr / 100.0]],
        }
    }
}

impl Processor for ChannelMixer {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() < 2 {
            return;
        }
        let n = frames(buf);
        let (a, b) = buf.split_at_mut(1);
        for i in 0..n {
            let (l, r) = (a[0][i], b[0][i]);
            a[0][i] = l * self.m[0][0] + r * self.m[0][1];
            b[0][i] = l * self.m[1][0] + r * self.m[1][1];
        }
    }
}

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

/// Bank of biquads applied in series (graphic EQ, notch filter, scientific filter).
pub struct Bank {
    f: Vec<Biquad>,
    st: Vec<Vec<BqState>>,
    gain: f32,
}

impl Bank {
    pub fn new(f: Vec<Biquad>, gain_db: f32) -> Self {
        Bank {
            f,
            st: vec![],
            gain: undb(gain_db),
        }
    }
    /// The filters (for drawing a response graph) and the output gain in dB.
    pub fn parts(&self) -> (&[Biquad], f32) {
        (&self.f, crate::audio::db(self.gain))
    }
}

impl Processor for Bank {
    fn prepare(&mut self, channels: usize) {
        let bands = self.f.len();
        ensure(&mut self.st, channels, || vec![BqState::default(); bands]);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Bank>() else {
            return false;
        };
        if f.f.len() != self.f.len() {
            return false;
        }
        self.f.clone_from(&f.f);
        self.gain = f.gain;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let bands = self.f.len();
        ensure(&mut self.st, buf.len(), || vec![BqState::default(); bands]);
        for (ci, c) in buf.iter_mut().enumerate() {
            let st = &mut self.st[ci];
            for s in c.iter_mut() {
                let mut x = *s;
                for (f, z) in self.f.iter().zip(st.iter_mut()) {
                    x = z.run(f, x);
                }
                *s = x * self.gain;
            }
        }
    }
}

/// Graphic EQ centre frequencies for 10, 20 or 30 bands (octave, 1/2 and 1/3 octave).
pub fn graphic_freqs(bands: usize) -> Vec<f32> {
    let (n, step) = match bands {
        30 => (30, 1.0 / 3.0),
        20 => (20, 0.5),
        _ => (10, 1.0),
    };
    (0..n)
        .map(|i| 31.25 * 2f32.powf(i as f32 * step))
        .filter(|f| *f < 20_500.0)
        .collect()
}

pub fn graphic_bank(rate: f32, gains: &[f32], master_db: f32) -> Bank {
    let freqs = graphic_freqs(gains.len());
    let q = match gains.len() {
        30 => 4.3,
        20 => 2.9,
        _ => 1.4,
    };
    let f = freqs
        .iter()
        .zip(gains.iter())
        // every band kept, a flat one too (a 0 dB peak passes the sound): a band dropping out
        // when its lane crossed 0 dB changed the count and rebuilt the bank on the audio thread,
        // with a click (REVIEW item 249)
        .filter(|(fr, _)| **fr < rate * 0.45)
        .map(|(fr, g)| Biquad::new(FilterKind::Peak, rate, *fr, q, *g))
        .collect();
    Bank::new(f, master_db)
}

/// Butterworth Q values for an even order (cascade of 2nd-order sections).
fn butterworth_qs(order: u32) -> Vec<f32> {
    let n = (order.clamp(2, 16) / 2 * 2) as usize;
    (0..n / 2)
        .map(|k| 1.0 / (2.0 * ((2 * k + 1) as f32 * PI / (2 * n) as f32).sin()))
        .collect()
}

/// Scientific filter: Butterworth low/high/band pass or band stop of a given order.
pub fn scientific_bank(rate: f32, kind: u8, order: u32, f1: f32, f2: f32, gain_db: f32) -> Bank {
    let qs = butterworth_qs(order);
    let f1 = crate::audio::fit(f1, 10.0, rate * 0.45);
    let f2 = crate::audio::fit(f2, f1 + 10.0, rate * 0.46);
    let mut f = vec![];
    for q in &qs {
        match kind {
            0 => f.push(Biquad::new(FilterKind::LowPass, rate, f1, *q, 0.0)),
            1 => f.push(Biquad::new(FilterKind::HighPass, rate, f1, *q, 0.0)),
            2 => {
                f.push(Biquad::new(FilterKind::HighPass, rate, f1, *q, 0.0));
                f.push(Biquad::new(FilterKind::LowPass, rate, f2, *q, 0.0));
            }
            _ => {}
        }
    }
    if kind == 3 {
        // band stop: notches spread across the band
        let centre = (f1 * f2).sqrt();
        let q = centre / (f2 - f1).max(1.0);
        for _ in 0..(qs.len().max(1)) {
            f.push(Biquad::new(
                FilterKind::Notch,
                rate,
                centre,
                q.max(0.1),
                0.0,
            ));
        }
    }
    Bank::new(f, gain_db)
}

/// Linear-phase FIR filter designed from a drawn response (frequency-sampling method).
pub struct Fir {
    taps: Vec<f32>,
    /// The taps run as a partitioned convolution: a 1023-tap filter costs a few transforms a
    /// block instead of 1023 multiply-adds a sample.
    conv: Convolver,
}

impl Fir {
    /// `points`: (frequency Hz, gain dB), interpolated on a log-frequency axis.
    pub fn design(rate: f32, points: &[(f32, f32)], len: usize) -> Fir {
        let n = len.clamp(64, 4096) | 1;
        let half = n / 2;
        let gain_at = |f: f32| -> f32 {
            if points.is_empty() {
                return 1.0;
            }
            let mut p = points.to_vec();
            p.sort_by(|a, b| a.0.total_cmp(&b.0));
            if f <= p[0].0 {
                return undb(p[0].1);
            }
            for w in p.windows(2) {
                if f <= w[1].0 {
                    let t = ((f.max(1.0)).ln() - w[0].0.max(1.0).ln())
                        / (w[1].0.max(1.0).ln() - w[0].0.max(1.0).ln()).max(1e-6);
                    return undb(w[0].1 + (w[1].1 - w[0].1) * t.clamp(0.0, 1.0));
                }
            }
            undb(p[p.len() - 1].1)
        };
        let m = 512;
        let mags: Vec<f32> = (0..=m)
            .map(|k| gain_at(k as f32 / m as f32 * rate * 0.5))
            .collect();
        // the impulse of that zero-phase response: (mags[0] + 2·Σ mags[k]·cos(πkx/m) +
        // mags[m]·cos(πx)) / 2m, which is the inverse transform of the response mirrored to 2m
        // bins, read at x mod 2m (one transform instead of n × m cosines)
        let period = 2 * m;
        let mut spec: Vec<num_complex::Complex<f32>> = (0..period)
            .map(|k| num_complex::Complex::new(mags[if k <= m { k } else { period - k }], 0.0))
            .collect();
        crate::fft::inverse(period).process(&mut spec);
        let mut taps = vec![0.0f32; n];
        for (i, t) in taps.iter_mut().enumerate() {
            let x = i as i64 - half as i64;
            let acc = spec[x.rem_euclid(period as i64) as usize].re;
            let w = 0.42 - 0.5 * (2.0 * PI * i as f32 / (n - 1) as f32).cos()
                + 0.08 * (4.0 * PI * i as f32 / (n - 1) as f32).cos();
            *t = acc / period as f32 * w;
        }
        Fir::from_taps(taps)
    }

    /// A filter of these taps, run by the partitioned convolver.
    pub fn from_taps(taps: Vec<f32>) -> Fir {
        let conv = Convolver::with_block(vec![taps.clone()], FIR_BLOCK, 1.0);
        Fir { taps, conv }
    }
}

/// The FFT Filter's block: its added latency (about 11 ms at 48 kHz).
const FIR_BLOCK: usize = 512;

#[cfg(test)]
impl Fir {
    pub fn taps_for_test(&self) -> Vec<f32> {
        self.taps.clone()
    }
}

impl Processor for Fir {
    fn latency(&self) -> usize {
        // the convolver's block and the linear-phase taps' own delay, centred at half their
        // length (REVIEW item 241)
        self.conv.latency() + self.taps.len() / 2
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        // a redrawn curve swaps the filter and keeps what is playing through it
        let Some(f) = fresh.as_any().downcast_ref::<Fir>() else {
            return false;
        };
        if f.taps.len() != self.taps.len() || f.conv.ir.block != self.conv.ir.block {
            return false;
        }
        self.taps.clone_from(&f.taps);
        self.conv.ir = f.conv.ir.clone();
        true
    }
    fn retune_mut(&mut self, fresh: &mut dyn Processor) -> bool {
        // as `retune`, but the old kernel goes into the fresh processor, which is freed off the
        // audio thread: replaced here, its last reference was freed here (ISSUES #800)
        let Some(f) = fresh.as_any_mut().downcast_mut::<Fir>() else {
            return false;
        };
        if f.taps.len() != self.taps.len() || f.conv.ir.block != self.conv.ir.block {
            return false;
        }
        self.taps.clone_from(&f.taps);
        std::mem::swap(&mut self.conv.ir, &mut f.conv.ir);
        true
    }
    fn prepare(&mut self, channels: usize) {
        self.conv.prepare(channels);
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        self.conv.process(buf);
    }
    fn tail(&self) -> usize {
        self.taps.len() + self.conv.latency()
    }
}

// ---------------------------------------------------------------- reverbs

/// Studio reverb: pre-delay, early reflections and a damped diffuse tail.
pub struct StudioReverb {
    pre: Vec<Vec<f32>>,
    pre_len: usize,
    pos: usize,
    taps: Vec<(usize, f32)>,
    /// Each tap's delay playing now (the pre-delay first): they glide to `taps` (a moved
    /// pre-delay jumped where the reverb was fed from, and clicked; ISSUES #801).
    taps_now: [f32; 8],
    k: f32,
    early: f32,
    tail: Freeverb,
    wet: f32,
    dry: f32,
    scratch: Vec<Vec<f32>>,
}

impl StudioReverb {
    #[allow(clippy::too_many_arguments)] // the effect's settings, as stored
    pub fn new(
        rate: f32,
        decay: f32,
        predelay_ms: f32,
        damping: f32,
        width: f32,
        early: f32,
        dry: f32,
        wet: f32,
    ) -> Self {
        let pre_len = ((predelay_ms.clamp(0.0, 500.0) / 1000.0) * rate) as usize + 1;
        let taps = [7.0, 11.0, 17.0, 23.0, 31.0, 41.0]
            .iter()
            .enumerate()
            .map(|(i, ms)| {
                (
                    ((ms * (1.0 + decay * 0.5) / 1000.0) * rate) as usize,
                    0.7f32.powi(i as i32 + 1),
                )
            })
            .collect::<Vec<(usize, f32)>>();
        // the line reaches the farthest early reflection after the pre-delay: at 176.4/192 kHz
        // the late taps ran past it and piled up on one point (REVIEW item 250)
        let farthest = taps.iter().map(|t| t.0).max().unwrap_or(0);
        // the line sized for the longest pre-delay (500 ms) and decay (1.0), whatever they are
        // now: a size that followed them made an automated Decay or Pre-delay rebuild the
        // reverb at every step, cutting its tail (ISSUES.md #528)
        let most = ((500.0 / 1000.0) * rate) as usize + 1 + (((41.0 * 1.5) / 1000.0) * rate) as usize;
        StudioReverb {
            pre: vec![],
            pre_len: most.max(((500.0 / 1000.0) * rate) as usize + 1 + 2400).max(pre_len + farthest),
            pos: 0,
            taps,
            taps_now: [0.0; 8],
            k: crate::dsp::glide_coef(rate),
            early: early.clamp(0.0, 1.0),
            tail: Freeverb::new(
                rate,
                decay.clamp(0.0, 1.0),
                damping.clamp(0.0, 1.0),
                width.clamp(0.0, 1.0),
                1.0,
            ),
            wet: wet.clamp(0.0, 1.0),
            dry: dry.clamp(0.0, 1.0),
            scratch: vec![],
        }
        .with_pre(pre_len)
    }
    fn with_pre(mut self, pre_len: usize) -> Self {
        self.taps.insert(0, (pre_len, 1.0));
        self.taps.truncate(self.taps_now.len());
        for (now, t) in self.taps_now.iter_mut().zip(&self.taps) {
            *now = t.0 as f32;
        }
        self
    }

    /// For tests: whether every reflection is read from inside the line.
    #[cfg(test)]
    pub fn reflections_fit(&self) -> bool {
        let len = self.pre_len + 4000;
        let pre = self.taps[0].0;
        self.taps.iter().skip(1).all(|(d, _)| d + pre < len - 1)
    }
}

impl Processor for StudioReverb {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<StudioReverb>() else {
            return false;
        };
        if f.pre_len != self.pre_len || f.taps.len() != self.taps.len() {
            return false;
        }
        self.taps.clone_from(&f.taps);
        self.early = f.early;
        self.wet = f.wet;
        self.dry = f.dry;
        self.tail.retune(&f.tail)
    }
    fn prepare(&mut self, channels: usize) {
        let len = self.pre_len + 4000;
        ensure(&mut self.pre, channels, || vec![0.0; len]);
        ensure(&mut self.scratch, channels, || Vec::with_capacity(PREPARED_BLOCK));
        self.tail.prepare(channels);
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        let len = self.pre_len + 4000;
        ensure(&mut self.pre, buf.len(), || vec![0.0; len]);
        // never shrunk: fewer channels use the first ones (a shrink freed one here)
        ensure(&mut self.scratch, buf.len(), Vec::new);
        let base = self.pos;
        let taps = self.taps.len().min(self.taps_now.len());
        let mut after = self.taps_now;
        for (ci, c) in buf.iter().enumerate() {
            let line = &mut self.pre[ci];
            let s = &mut self.scratch[ci];
            s.clear();
            let mut p = base;
            // every channel glides the same way from the block's start
            let mut now = self.taps_now;
            let most = (len - 1) as f32;
            for x in c.iter().take(n) {
                line[p] = *x;
                for (t, (d, _)) in now.iter_mut().zip(&self.taps).take(taps) {
                    crate::dsp::glide(t, *d as f32, self.k, 1.0);
                }
                // pre-delayed signal feeds the tail; early reflections are added on top
                let rd = |d: f32| crate::dsp::read_behind(line, p, d.min(most));
                let mut e = 0.0;
                for (t, (_, g)) in now.iter().zip(&self.taps).take(taps).skip(1) {
                    e += rd(t + now[0]) * g;
                }
                s.push(rd(now[0]) + e * self.early * 0.3);
                p = (p + 1) % len;
            }
            after = now;
        }
        self.taps_now = after;
        self.pos = (base + n) % len;
        let mut wet = std::mem::take(&mut self.scratch);
        let nch = buf.len().min(wet.len());
        self.tail.process(&mut wet[..nch]);
        for (c, w) in buf.iter_mut().zip(wet.iter()) {
            for (x, y) in c.iter_mut().zip(w.iter()) {
                *x = *x * self.dry + y * self.wet * 2.0;
            }
        }
        self.scratch = wet;
    }
    fn tail(&self) -> usize {
        96_000
    }
}

/// Synthetic impulse responses for the convolution reverb (decaying filtered noise).
pub fn synthetic_ir(rate: f32, kind: u8) -> Vec<Vec<f32>> {
    let (secs, bright) = match kind {
        0 => (0.5, 0.6),  // small room
        1 => (1.6, 0.5),  // medium hall
        2 => (3.5, 0.45), // large hall
        3 => (2.2, 0.8),  // plate
        _ => (6.0, 0.35), // cathedral
    };
    let n = (secs * rate) as usize;
    let mut seed = 0x2545F4914F6CDD1Du64.wrapping_add(kind as u64);
    let mut out = vec![vec![0.0f32; n]; 2];
    for ch in out.iter_mut() {
        let mut lp = 0.0f32;
        for (i, s) in ch.iter_mut().enumerate() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let w = ((seed >> 11) as f64 / (1u64 << 53) as f64) as f32 * 2.0 - 1.0;
            let t = i as f32 / rate;
            // darker as it decays
            let a = bright * (-t * 1.5).exp() + 0.05;
            lp += a * (w - lp);
            *s = lp * (-6.9 * t / secs).exp();
        }
    }
    // normalise energy
    let e: f32 = out
        .iter()
        .flat_map(|c| c.iter())
        .map(|v| v * v)
        .sum::<f32>()
        .sqrt()
        .max(1e-6);
    for c in out.iter_mut() {
        for s in c.iter_mut() {
            *s /= e;
        }
    }
    out
}

/// The impulse response cut into blocks, each block's spectrum (`block` + 1 bins, real and
/// imaginary parts apart so the multiply-adds run as plain float loops): `[channel][block]`.
pub struct IrParts {
    block: usize,
    re: Vec<Vec<Vec<f32>>>,
    im: Vec<Vec<Vec<f32>>>,
    /// The response after its first `TAIL_BLOCK` samples, in pieces of `TAIL_BLOCK` (a long
    /// room: the tail costs far fewer multiply-adds in big pieces, and it is heard late enough
    /// for their longer wait).
    tail: Option<std::sync::Arc<IrParts>>,
}

impl IrParts {
    /// Cuts `ir` into `block`-sample pieces and takes each piece's spectrum (zero-padded to
    /// twice the block, for overlap-save).
    pub fn new(ir: &[Vec<f32>], block: usize) -> IrParts {
        use num_complex::Complex;
        let n = 2 * block;
        let bins = block + 1;
        let fwd = crate::fft::forward(n);
        let mut buf = vec![Complex::new(0.0f32, 0.0); n];
        let (mut re, mut im) = (Vec::new(), Vec::new());
        for c in ir {
            let parts = c.len().div_ceil(block).max(1);
            let (mut cr, mut ci) = (Vec::with_capacity(parts), Vec::with_capacity(parts));
            for p in 0..parts {
                buf.iter_mut().for_each(|z| *z = Complex::new(0.0, 0.0));
                for (z, x) in buf.iter_mut().zip(c.iter().skip(p * block).take(block)) {
                    z.re = *x;
                }
                fwd.process(&mut buf);
                cr.push(buf[..bins].iter().map(|z| z.re).collect::<Vec<f32>>());
                ci.push(buf[..bins].iter().map(|z| z.im).collect::<Vec<f32>>());
            }
            re.push(cr);
            im.push(ci);
        }
        IrParts { block, re, im, tail: None }
    }

    /// Like [`IrParts::new`], with a long response's tail cut off into big pieces: the first
    /// `2 × TAIL_BLOCK` samples in `block` pieces (heard after `block`), the rest in `TAIL_BLOCK`
    /// pieces. The same sound, in about half the work for a 6 s room. The tail starts two of its
    /// blocks in, so each of its blocks has a whole block of time to be worked out, a slice at a
    /// time (see `Convolver::slices`).
    pub fn split(ir: &[Vec<f32>], block: usize) -> IrParts {
        let len = ir.iter().map(|c| c.len()).max().unwrap_or(0);
        if block >= TAIL_BLOCK || len < 12 * TAIL_BLOCK {
            return IrParts::new(ir, block);
        }
        let cut = 2 * TAIL_BLOCK;
        let head: Vec<Vec<f32>> = ir.iter().map(|c| c[..c.len().min(cut)].to_vec()).collect();
        let rest: Vec<Vec<f32>> = ir.iter().map(|c| c.get(cut..).map(|t| t.to_vec()).unwrap_or_default()).collect();
        let mut parts = IrParts::new(&head, block);
        parts.tail = Some(std::sync::Arc::new(IrParts::new(&rest, TAIL_BLOCK)));
        parts
    }

    fn parts(&self) -> usize {
        self.re.iter().map(|c| c.len()).max().unwrap_or(0)
    }

    /// How long the whole response is, in samples (its pieces, the tail's too).
    fn length(&self) -> usize {
        self.parts() * self.block + self.tail.as_ref().map(|t| t.length()).unwrap_or(0)
    }
}

/// The piece size of a long response's tail (see [`IrParts::split`]).
const TAIL_BLOCK: usize = 16384;

/// The convolution reverb's rooms, cut and transformed once per room and rate and shared by
/// every instance (a mix change, a new preview, a second track).
pub fn preset_parts(rate: f32, kind: u8) -> std::sync::Arc<IrParts> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    type Rooms = Mutex<HashMap<(u32, u8), Arc<IrParts>>>;
    static CACHE: OnceLock<Rooms> = OnceLock::new();
    // kinds past the last room are the cathedral: one cache entry for them all (REVIEW item 251)
    let kind = kind.min(4);
    let key = (rate.round().max(1.0) as u32, kind);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(p) = cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return p;
    }
    let parts = Arc::new(IrParts::split(&synthetic_ir(rate, kind), CONV_BLOCK));
    if let Ok(mut c) = cache.lock() {
        c.insert(key, parts.clone());
    }
    parts
}

/// The convolution reverb's block: its latency, and the size of each piece of the response.
const CONV_BLOCK: usize = 2048;

/// Convolution reverb by uniformly partitioned overlap-save: the response in `block`-sample
/// pieces, each block of input transformed once and kept in a frequency-domain delay line, and
/// every output block the sum of the last blocks' spectra times the pieces'. A 6 s cathedral
/// no longer transforms 512k points for every 4096 samples. Adds `block` samples latency.
pub struct Convolver {
    ir: std::sync::Arc<IrParts>,
    /// The room it plays (`None` for a response given as samples), so a mix change keeps it.
    kind: Option<u8>,
    fwd: std::sync::Arc<crate::fft::Fft>,
    inv: std::sync::Arc<crate::fft::Fft>,
    ch: Vec<ConvCh>,
    mix: f32,
    work: Vec<num_complex::Complex<f32>>,
    /// A long response's tail, run in big pieces (its own output, the tail alone, comes out on
    /// time: it starts as late as its pieces wait), delayed by `block` to meet the head's.
    tail: Option<Box<Convolver>>,
    tail_q: Vec<std::collections::VecDeque<f32>>,
    tbuf: Vec<Vec<f32>>,
    /// How much of the current block every channel holds.
    fill: usize,
    /// A block's spectrum and the two channels' sums, kept between blocks: made every block,
    /// they allocated on the audio thread (REVIEW item 38).
    spec: Vec<num_complex::Complex<f32>>,
    acc: [(Vec<f32>, Vec<f32>); 2],
    /// A long response's tail (`IrParts::split`): each block's output is worked out over the
    /// block after it, a few pieces at each call, and plays the block after that (two blocks
    /// late, which the tail's start two blocks into the response makes up). Worked out whole when
    /// its block filled, every 32nd 512-frame block took 1.2 ms at 192 kHz, all of a session's
    /// reverbs in the same block (ISSUES #805).
    slices: bool,
    /// The pieces of the block being worked out already summed (`None`: none being worked out).
    job: Option<usize>,
    /// Sliced: the block being worked out waits for its forward transform (made at `phase`).
    fft_due: bool,
    /// Sliced: how far into the block after its own this instance transforms a filled block;
    /// it then sums its pieces over the next half block and transforms back. Each instance has
    /// its own (`next_phase`), so a session's reverbs, which fill their blocks together, do
    /// their transforms on different calls (ISSUES #817). The same work in the same order: the
    /// sound does not change, only the call it is done in.
    phase: usize,
    /// For tests: pieces summed so far, every channel's counted once, and transforms made (a
    /// pair's forward or inverse).
    #[cfg(test)]
    pub summed: usize,
    #[cfg(test)]
    pub ffts: usize,
}

#[derive(Clone)]
struct ConvCh {
    /// The last two blocks of input (overlap-save); the first is also the dry sound, one
    /// block late as the wet sound is.
    input: Vec<f32>,
    /// The spectra of the last blocks of input, newest at `head`.
    fdl_re: Vec<Vec<f32>>,
    fdl_im: Vec<Vec<f32>>,
    head: usize,
    /// The wet sound of the block now playing (worked out when the block before it filled).
    out: Vec<f32>,
    /// Sliced (`Convolver::slices`): the sums of the block being worked out (real and imaginary
    /// parts), and its result, which plays after the block now playing.
    acc_re: Vec<f32>,
    acc_im: Vec<f32>,
    next: Vec<f32>,
    /// Sliced: the two blocks of input as they were when the block filled, for the forward
    /// transform made later (`Convolver::phase`).
    snap: Vec<f32>,
}

impl Convolver {
    /// A response in the reverb's own block size (the tests' way in; the app uses rooms and
    /// the FFT Filter's own block).
    #[cfg(test)]
    pub fn new(ir: Vec<Vec<f32>>, mix: f32) -> Self {
        Self::with_block(ir, CONV_BLOCK, mix)
    }

    /// A response cut into `block`-sample pieces (the latency); a power of two.
    pub fn with_block(ir: Vec<Vec<f32>>, block: usize, mix: f32) -> Self {
        let block = block.clamp(16, 1 << 16).next_power_of_two();
        Self::with_parts(std::sync::Arc::new(IrParts::split(&ir, block)), None, mix)
    }

    /// One of the built-in rooms (shared, see [`preset_parts`]).
    pub fn preset(rate: f32, kind: u8, mix: f32) -> Self {
        Self::with_parts(preset_parts(rate, kind), Some(kind), mix)
    }

    fn with_parts(ir: std::sync::Arc<IrParts>, kind: Option<u8>, mix: f32) -> Self {
        let n = 2 * ir.block;
        let tail = ir.tail.clone().map(|t| {
            let mut c = Convolver::with_parts(t, None, 1.0);
            c.slices = true;
            c.phase = next_phase(c.ir.block);
            Box::new(c)
        });
        Convolver {
            fwd: crate::fft::forward(n),
            inv: crate::fft::inverse(n),
            ir,
            kind,
            ch: vec![],
            mix: mix.clamp(0.0, 1.0),
            work: vec![],
            tail,
            tail_q: vec![],
            tbuf: vec![],
            fill: 0,
            spec: vec![],
            acc: [(vec![], vec![]), (vec![], vec![])],
            slices: false,
            job: None,
            fft_due: false,
            phase: 0,
            #[cfg(test)]
            summed: 0,
            #[cfg(test)]
            ffts: 0,
        }
    }

    /// The spectrum of channel `ci`'s newest block into its delay line, and the sum of its
    /// recent blocks times the response's pieces (`bins` values, real and imaginary apart),
    /// into `ar` and `ai` (kept, so nothing is allocated).
    fn accumulate(ir: &IrParts, ch: &mut ConvCh, ci: usize, x: impl Fn(usize) -> num_complex::Complex<f32>, ar: &mut Vec<f32>, ai: &mut Vec<f32>) {
        let bins = ir.block + 1;
        Self::push_spectrum(ir, ch, x);
        ar.clear();
        ar.resize(bins, 0.0);
        ai.clear();
        ai.resize(bins, 0.0);
        Self::sum_parts(ir, ch, ci, ar, ai, 0, usize::MAX);
    }

    /// Channel `ch`'s newest block's spectrum into its delay line.
    fn push_spectrum(ir: &IrParts, ch: &mut ConvCh, x: impl Fn(usize) -> num_complex::Complex<f32>) {
        let parts = ir.parts();
        ch.head = (ch.head + 1) % parts;
        for k in 0..=ir.block {
            let v = x(k);
            ch.fdl_re[ch.head][k] = v.re;
            ch.fdl_im[ch.head][k] = v.im;
        }
    }

    /// Add pieces `from..to` of the response times the matching blocks of the delay line into
    /// `ar` and `ai`.
    fn sum_parts(ir: &IrParts, ch: &ConvCh, ci: usize, ar: &mut [f32], ai: &mut [f32], from: usize, to: usize) {
        let bins = ir.block + 1;
        let parts = ir.parts();
        let irc = ci % ir.re.len().max(1);
        let (hre, him) = (&ir.re[irc], &ir.im[irc]);
        for p in from..to.min(hre.len()) {
            let slot = (ch.head + parts - p) % parts;
            let (xr, xi) = (&ch.fdl_re[slot][..bins], &ch.fdl_im[slot][..bins]);
            let (hr, hi) = (&hre[p][..bins], &him[p][..bins]);
            for k in 0..bins {
                ar[k] += xr[k] * hr[k] - xi[k] * hi[k];
                ai[k] += xr[k] * hi[k] + xi[k] * hr[k];
            }
        }
    }

    /// For tests: the tail's convolver (a long room's).
    #[cfg(test)]
    pub fn tail_conv(&self) -> Option<&Convolver> {
        self.tail.as_deref()
    }

    /// For tests: the transforms (a pair's forward or inverse) the tail made so far.
    #[cfg(test)]
    pub fn tail_ffts(&self) -> usize {
        self.tail.as_ref().map_or(0, |t| t.ffts)
    }

    /// For tests: the pieces of the response one block sums.
    #[cfg(test)]
    pub fn piece_count(&self) -> usize {
        self.ir.parts()
    }

    /// A block of channels `c0` and `c1` (when there is one) is in: one transform carries both
    /// (the first in the real part, the second in the imaginary part) there and back.
    fn block_out_pair(&mut self, c0: usize, c1: Option<usize>) {
        let b = self.ir.block;
        let n = 2 * b;
        let mut work = std::mem::take(&mut self.work);
        forward_pair(&self.fwd, &mut work, &self.ch[c0].input, c1.map(|c| self.ch[c].input.as_slice()));
        let mut spec = std::mem::take(&mut self.spec);
        spec.clear();
        spec.extend_from_slice(&work);
        let [mut a0, mut a1] = std::mem::take(&mut self.acc);
        Self::accumulate(&self.ir, &mut self.ch[c0], c0, |k| crate::fft::unpack_pair(&spec, k).0, &mut a0.0, &mut a0.1);
        if let Some(c) = c1 {
            Self::accumulate(&self.ir, &mut self.ch[c], c, |k| crate::fft::unpack_pair(&spec, k).1, &mut a1.0, &mut a1.1);
        }
        inverse_pair(&self.inv, &mut work, b, (&a0.0, &a0.1), c1.map(|_| (a1.0.as_slice(), a1.1.as_slice())));
        // overlap-save: the second half is the clean result; the current block becomes the
        // previous one
        for (slot, c) in [Some(c0), c1].into_iter().enumerate() {
            let Some(c) = c else { continue };
            let ch = &mut self.ch[c];
            write_half(&work, b, slot, &mut ch.out);
            ch.input.copy_within(b..n, 0);
        }
        self.work = work;
        self.spec = spec;
        self.acc = [a0, a1];
    }
}

/// `a` (and `b`, in the imaginary part, when given) into `work` and transformed forward: one
/// transform carries two channels.
fn forward_pair(fwd: &crate::fft::Fft, work: &mut Vec<num_complex::Complex<f32>>, a: &[f32], b: Option<&[f32]>) {
    use num_complex::Complex;
    work.clear();
    match b {
        Some(bb) => work.extend(a.iter().zip(bb.iter()).map(|(x, y)| Complex::new(*x, *y))),
        None => work.extend(a.iter().map(|x| Complex::new(*x, 0.0))),
    }
    fwd.process(work);
}

/// Two channels' summed spectra (`y0`, and `y1` when given; real and imaginary parts apart, `b
/// + 1` bins each) into `work` as one conjugate-symmetric pair, transformed back.
fn inverse_pair(inv: &crate::fft::Fft, work: &mut [num_complex::Complex<f32>], b: usize, y0: (&[f32], &[f32]), y1: Option<(&[f32], &[f32])>) {
    use num_complex::Complex;
    let n = 2 * b;
    let iu = Complex::new(0.0f32, 1.0);
    for k in 0..=b {
        let a = Complex::new(y0.0[k], y0.1[k]);
        let c = y1.map(|(re, im)| Complex::new(re[k], im[k])).unwrap_or_default();
        work[k] = a + iu * c;
        if k > 0 && k < b {
            work[n - k] = a.conj() + iu * c.conj();
        }
    }
    inv.process(work);
}

/// The clean half of an inverse pair (`slot` 0: the real part's channel, 1: the imaginary
/// part's) into `out`, scaled.
fn write_half(work: &[num_complex::Complex<f32>], b: usize, slot: usize, out: &mut [f32]) {
    let scale = 1.0 / (2 * b) as f32;
    for (o, z) in out.iter_mut().zip(work[b..2 * b].iter()) {
        *o = if slot == 0 { z.re } else { z.im } * scale;
    }
}

/// A new sliced tail's `phase` (see `Convolver::phase`): spread over the first half of the
/// block after its own by the golden ratio, so any number of instances fall apart evenly.
fn next_phase(block: usize) -> usize {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let k = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let frac = (k.wrapping_mul(2_654_435_761) % 4096) as usize;
    frac * (block / 2) / 4096
}

impl Convolver {
    /// Sliced: a block filled. The one being worked out is finished (what is left of it) and
    /// plays from now on; the new block is kept as it is, to be transformed at `phase`, and its
    /// pieces summed after it.
    fn slice_start(&mut self) {
        self.slice_finish();
        let (b, n) = (self.ir.block, 2 * self.ir.block);
        for ch in self.ch.iter_mut() {
            std::mem::swap(&mut ch.out, &mut ch.next);
            ch.snap.copy_from_slice(&ch.input);
            ch.input.copy_within(b..n, 0);
        }
        self.fft_due = true;
        self.job = Some(0);
    }

    /// Sliced: the kept block transformed, its spectrum into each channel's delay line, the
    /// sums started.
    fn slice_forward(&mut self) {
        let nc = self.ch.len();
        let mut work = std::mem::take(&mut self.work);
        let mut c = 0;
        while c < nc {
            let pair = (c + 1 < nc).then_some(c + 1);
            forward_pair(&self.fwd, &mut work, &self.ch[c].snap, pair.map(|d| self.ch[d].snap.as_slice()));
            #[cfg(test)]
            {
                self.ffts += 1;
            }
            Self::push_spectrum(&self.ir, &mut self.ch[c], |k| crate::fft::unpack_pair(&work, k).0);
            if let Some(d) = pair {
                Self::push_spectrum(&self.ir, &mut self.ch[d], |k| crate::fft::unpack_pair(&work, k).1);
            }
            c += 2;
        }
        for ch in self.ch.iter_mut() {
            ch.acc_re.iter_mut().for_each(|v| *v = 0.0);
            ch.acc_im.iter_mut().for_each(|v| *v = 0.0);
        }
        self.work = work;
        self.fft_due = false;
    }

    /// Sliced: `fill` frames into the block after the one being worked out: its transform once
    /// `phase` is reached, then its pieces summed up to the share of the half block after
    /// `phase` that `fill` stands for, and the transform back once all are in.
    fn slice_advance(&mut self, fill: usize) {
        let Some(done) = self.job else { return };
        if self.fft_due {
            if fill < self.phase {
                return;
            }
            self.slice_forward();
        }
        let parts = self.ir.parts();
        let span = (self.ir.block / 2).max(1);
        let want = (parts * fill.saturating_sub(self.phase)).div_ceil(span).min(parts);
        self.sum_to(done, want);
    }

    /// Sliced: pieces `done..want` of the block being worked out summed (the transform back
    /// once all are in).
    fn sum_to(&mut self, done: usize, want: usize) {
        let parts = self.ir.parts();
        if want > done {
            #[cfg(test)]
            {
                self.summed += want - done;
            }
            for (ci, ch) in self.ch.iter_mut().enumerate() {
                let (mut ar, mut ai) = (std::mem::take(&mut ch.acc_re), std::mem::take(&mut ch.acc_im));
                Self::sum_parts(&self.ir, ch, ci, &mut ar, &mut ai, done, want);
                ch.acc_re = ar;
                ch.acc_im = ai;
            }
            self.job = Some(want);
        }
        if want >= parts {
            self.slice_back();
        }
    }

    /// Sliced: whatever is left of the block being worked out, now.
    fn slice_finish(&mut self) {
        let Some(done) = self.job else { return };
        if self.fft_due {
            self.slice_forward();
        }
        self.sum_to(done, self.ir.parts());
    }

    /// Sliced: the summed spectra back to sound, into each channel's `next`.
    fn slice_back(&mut self) {
        let b = self.ir.block;
        let nc = self.ch.len();
        let mut work = std::mem::take(&mut self.work);
        work.resize(2 * b, num_complex::Complex::default());
        let mut c = 0;
        while c < nc {
            let pair = (c + 1 < nc).then_some(c + 1);
            {
                let (y0, y1) = (&self.ch[c], pair.map(|d| &self.ch[d]));
                inverse_pair(&self.inv, &mut work, b, (&y0.acc_re, &y0.acc_im), y1.map(|y| (y.acc_re.as_slice(), y.acc_im.as_slice())));
            }
            #[cfg(test)]
            {
                self.ffts += 1;
            }
            for (slot, ch) in [Some(c), pair].into_iter().enumerate() {
                let Some(ch) = ch else { continue };
                write_half(&work, b, slot, &mut self.ch[ch].next);
            }
            c += 2;
        }
        self.work = work;
        self.job = None;
    }

    /// The frequency delay lines for `nc` channels (several MB for a long room). Every channel
    /// starts together, so they fill their blocks together (in pairs).
    fn fit_channels(&mut self, nc: usize) {
        let (parts, b) = (self.ir.parts(), self.ir.block);
        let bins = b + 1;
        self.ch = (0..nc)
            .map(|_| ConvCh {
                input: vec![0.0; 2 * b],
                fdl_re: vec![vec![0.0; bins]; parts],
                fdl_im: vec![vec![0.0; bins]; parts],
                head: 0,
                out: vec![0.0; b],
                acc_re: vec![0.0; bins],
                acc_im: vec![0.0; bins],
                next: vec![0.0; b],
                snap: vec![0.0; 2 * b],
            })
            .collect();
        self.fill = 0;
        self.job = None;
        self.fft_due = false;
    }
}

/// The most frames a block is expected to hold: what the late tail's buffers are made for.
const PREPARED_BLOCK: usize = 8192;

impl Processor for Convolver {
    fn latency(&self) -> usize {
        // sliced, a block's output plays one block later (see `slices`)
        if self.slices { 2 * self.ir.block } else { self.ir.block }
    }
    fn prepare(&mut self, channels: usize) {
        if self.ir.parts() == 0 || self.ir.re.is_empty() {
            return;
        }
        if self.ch.len() != channels {
            self.fit_channels(channels);
        }
        let (n, bins) = (2 * self.ir.block, self.ir.block + 1);
        self.work.reserve(n);
        self.spec.reserve(n);
        for (r, i) in self.acc.iter_mut() {
            r.reserve(bins);
            i.reserve(bins);
        }
        if let Some(tail) = self.tail.as_mut() {
            tail.prepare(channels);
            let b = self.ir.block;
            while self.tbuf.len() < channels {
                self.tbuf.push(Vec::with_capacity(PREPARED_BLOCK));
            }
            while self.tail_q.len() < channels {
                let mut q = std::collections::VecDeque::with_capacity(b + PREPARED_BLOCK);
                q.extend(std::iter::repeat_n(0.0, b));
                self.tail_q.push(q);
            }
        }
    }
    fn update(&mut self, e: &crate::dsp::Effect) -> bool {
        // a new mix keeps the room and its tail; another room is built anew
        match e {
            crate::dsp::Effect::ConvolutionReverb { kind, mix } if Some(*kind) == self.kind => {
                self.mix = mix.clamp(0.0, 1.0);
                true
            }
            _ => false,
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let parts = self.ir.parts();
        if parts == 0 || self.ir.re.is_empty() {
            return;
        }
        let b = self.ir.block;
        let nc = buf.len();
        if let Some(tail) = self.tail.as_mut() {
            self.tbuf.resize(nc, vec![]);
            for (t, c) in self.tbuf.iter_mut().zip(buf.iter()) {
                t.clear();
                t.extend_from_slice(c);
            }
            tail.process(&mut self.tbuf);
            while self.tail_q.len() < nc {
                self.tail_q.push(std::iter::repeat_n(0.0, b).collect());
            }
            for (q, t) in self.tail_q.iter_mut().zip(self.tbuf.iter()) {
                q.extend(t.iter().copied());
            }
        }
        if self.ch.len() != nc {
            self.fit_channels(nc);
        }
        let (wet_g, dry_g) = (self.mix, 1.0 - self.mix);
        let len = buf.iter().map(|c| c.len()).min().unwrap_or(0);
        let mut i = 0;
        while i < len {
            // as much as fits in the current block
            let f = self.fill;
            let take = (b - f).min(len - i);
            for (ci, bc) in buf.iter_mut().enumerate().take(nc) {
                let ch = &mut self.ch[ci];
                ch.input[b + f..b + f + take].copy_from_slice(&bc[i..i + take]);
                let late = self.tail_q.get_mut(ci);
                let mut late = late.map(|q| q.drain(..take.min(q.len())));
                for k in 0..take {
                    // the dry sound and the wet one, both a block late
                    let dry = ch.input[f + k];
                    let wet = ch.out[f + k] + late.as_mut().and_then(|d| d.next()).unwrap_or(0.0);
                    bc[i + k] = dry * dry_g + wet * wet_g;
                }
            }
            self.fill += take;
            if self.fill == b {
                self.fill = 0;
                if self.slices {
                    self.slice_start();
                } else {
                    #[cfg(test)]
                    {
                        self.summed += self.ir.parts();
                    }
                    let mut c = 0;
                    while c < nc {
                        self.block_out_pair(c, (c + 1 < nc).then_some(c + 1));
                        c += 2;
                    }
                }
            } else if self.slices {
                self.slice_advance(self.fill);
            }
            i += take;
        }
    }
    fn tail(&self) -> usize {
        self.ir.length() + self.ir.block
    }
}

// ---------------------------------------------------------------- restoration (STFT)

/// Spectral processor modes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpecMode {
    /// Tracks the noise floor continuously and subtracts it.
    Adaptive,
    /// Like Adaptive but only above `cutoff` (hiss).
    Hiss,
    /// Estimates the late reverberation from earlier frames and subtracts it.
    DeReverb,
}

/// Overlap-add STFT engine with per-bin gain rules (latency: one frame).
pub struct Spectral {
    mode: SpecMode,
    n: usize,
    hop: usize,
    win: Vec<f32>,
    fwd: std::sync::Arc<crate::fft::Fft>,
    inv: std::sync::Arc<crate::fft::Fft>,
    amount: f32,
    floor: f32,
    cut_bin: usize,
    ch: Vec<SpecCh>,
    work: Vec<num_complex::Complex<f32>>,
    /// The two channels' new spectra, kept between frames (made every hop, they allocated on
    /// the audio thread; REVIEW item 38).
    ys: (Vec<num_complex::Complex<f32>>, Vec<num_complex::Complex<f32>>),
}

#[derive(Clone, Default)]
struct SpecCh {
    input: Vec<f32>,
    fill: usize,
    acc: Vec<f32>,
    outq: std::collections::VecDeque<f32>,
    noise: Vec<f32>,
    hist: Vec<f32>,
    prev_gain: Vec<f32>,
    frames: u64,
}

impl Spectral {
    pub fn new(rate: f32, mode: SpecMode, amount: f32, reduce_db: f32, cutoff_hz: f32) -> Self {
        let n = 2048;
        Spectral {
            mode,
            n,
            hop: n / 4,
            win: crate::dsp::hann(n),
            fwd: crate::fft::forward(n),
            inv: crate::fft::inverse(n),
            amount: amount.clamp(0.0, 2.0),
            floor: undb(-reduce_db.abs()),
            cut_bin: ((cutoff_hz / (rate * 0.5)) * (n / 2) as f32).clamp(0.0, (n / 2) as f32)
                as usize,
            ch: vec![],
            work: vec![],
            ys: (vec![], vec![]),
        }
    }

    /// The gain of bin `k` of channel `c` at magnitude `mag` (the mode's rule, smoothed with
    /// the bin's last gain).
    fn gain(&self, c: &mut SpecCh, k: usize, mag: f32, warm: bool) -> f32 {
        let g = match self.mode {
            SpecMode::Adaptive | SpecMode::Hiss => {
                // minimum-tracking noise estimate: falls fast, rises slowly
                let nz = &mut c.noise[k];
                if warm || mag < *nz {
                    *nz = if warm { mag } else { 0.7 * *nz + 0.3 * mag };
                } else {
                    *nz *= 1.0035;
                }
                if self.mode == SpecMode::Hiss && k < self.cut_bin {
                    1.0
                } else if mag > 1e-12 {
                    ((mag - *nz * self.amount * 2.0) / mag).max(self.floor)
                } else {
                    self.floor
                }
            }
            SpecMode::DeReverb => {
                // late reverb ~ smoothed past energy; keep what rises above it
                let h = &mut c.hist[k];
                let late = *h * 0.85;
                *h = 0.92 * *h + 0.08 * mag;
                if mag > 1e-12 {
                    ((mag - late * self.amount) / mag).max(self.floor)
                } else {
                    1.0
                }
            }
        };
        let g = 0.5 * g + 0.5 * c.prev_gain[k];
        c.prev_gain[k] = g;
        g
    }

    /// One frame of channels `c0` and `c1` (when there is one) through a single transform: the
    /// first in the real part, the second in the imaginary part. Both are real, so each one's
    /// spectrum comes apart from the other's by symmetry, takes its own gains, and the two go
    /// back together through one inverse transform (half the transforms of one per channel).
    fn frame_pair(&mut self, c0: usize, c1: Option<usize>) {
        use num_complex::Complex;
        let n = self.n;
        let half = n / 2;
        self.work.clear();
        {
            let a = &self.ch[c0].input;
            let zero = vec![0.0f32; 0];
            let b = c1.map(|c| &self.ch[c].input).unwrap_or(&zero);
            for (i, (&x, &w)) in a.iter().zip(&self.win).enumerate().take(n) {
                self.work.push(Complex::new(x * w, b.get(i).copied().unwrap_or(0.0) * w));
            }
        }
        self.fwd.process(&mut self.work);
        let mut chs = [std::mem::take(&mut self.ch[c0]), c1.map(|c| std::mem::take(&mut self.ch[c])).unwrap_or_default()];
        for c in chs.iter_mut() {
            c.frames += 1;
        }
        let warm = [chs[0].frames < 8, chs[1].frames < 8];
        let i_unit = Complex::new(0.0f32, 1.0);
        let (mut y0, mut y1) = std::mem::take(&mut self.ys);
        y0.clear();
        y0.resize(half + 1, Complex::new(0.0, 0.0));
        y1.clear();
        y1.resize(half + 1, Complex::new(0.0, 0.0));
        for k in 0..=half {
            let (x0, x1) = crate::fft::unpack_pair(&self.work, k);
            let g0 = self.gain(&mut chs[0], k, x0.norm(), warm[0]);
            y0[k] = x0 * g0;
            if c1.is_some() {
                let g1 = self.gain(&mut chs[1], k, x1.norm(), warm[1]);
                y1[k] = x1 * g1;
            }
        }
        for k in 0..=half {
            self.work[k] = y0[k] + i_unit * y1[k];
            if k > 0 && k < half {
                self.work[n - k] = y0[k].conj() + i_unit * y1[k].conj();
            }
        }
        self.inv.process(&mut self.work);
        let norm = 1.0 / (n as f32 * 1.5);
        for (slot, c) in chs.iter_mut().enumerate() {
            if slot == 1 && c1.is_none() {
                break;
            }
            for i in 0..n {
                let v = if slot == 0 { self.work[i].re } else { self.work[i].im };
                c.acc[i] += v * self.win[i] * norm;
            }
            let SpecCh { acc, outq, .. } = c;
            outq.extend(acc.drain(0..self.hop));
            acc.resize(n, 0.0);
        }
        self.ys = (y0, y1);
        let [a, b] = chs;
        self.ch[c0] = a;
        if let Some(c) = c1 {
            self.ch[c] = b;
        }
    }

    fn new_ch(&self) -> SpecCh {
        let n = self.n;
        let half = n / 2;
        let mut q = std::collections::VecDeque::new();
        q.extend(std::iter::repeat_n(0.0, n));
        SpecCh {
            input: vec![0.0; n],
            fill: 0,
            acc: vec![0.0; n],
            outq: q,
            noise: vec![0.0; half + 1],
            hist: vec![0.0; half + 1],
            prev_gain: vec![1.0; half + 1],
            frames: 0,
        }
    }
}

impl Processor for Spectral {
    fn prepare(&mut self, channels: usize) {
        if self.ch.len() != channels {
            // every channel starts together, so they reach each frame together (in pairs)
            self.ch = (0..channels).map(|_| self.new_ch()).collect();
        }
        // the frame's transform, the two spectra and the output queues at their full size
        let (n, half) = (self.n, self.n / 2);
        self.work.reserve(n);
        self.ys.0.reserve(half + 1);
        self.ys.1.reserve(half + 1);
        for c in self.ch.iter_mut() {
            c.outq.reserve(n + PREPARED_BLOCK);
        }
    }
    fn latency(&self) -> usize {
        // a frame to fill, then the overlap-add queue holds one frame less a hop (measured:
        // `delayed_effects_are_compensated_when_applied`)
        2 * self.n - self.hop
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = self.n;
        let hop = self.hop;
        let nch = buf.len();
        if self.ch.len() != nch {
            self.prepare(nch);
        }
        let len = buf.iter().map(|c| c.len()).min().unwrap_or(0);
        let mut i = 0;
        while i < len {
            // the samples up to the next frame go in at once: the window moves on by a whole
            // hop per frame (it moved by one sample per sample, shifting all 2048)
            let take = (hop - self.ch[0].fill).min(len - i);
            for (ci, c) in self.ch.iter_mut().enumerate() {
                c.input.copy_within(take.., 0);
                c.input[n - take..].copy_from_slice(&buf[ci][i..i + take]);
                c.fill += take;
            }
            if self.ch[0].fill >= hop {
                for c in self.ch.iter_mut() {
                    c.fill = 0;
                }
                let mut c = 0;
                while c < nch {
                    self.frame_pair(c, (c + 1 < nch).then_some(c + 1));
                    c += 2;
                }
            }
            for (ci, c) in self.ch.iter_mut().enumerate() {
                for s in buf[ci][i..i + take].iter_mut() {
                    *s = c.outq.pop_front().unwrap_or(0.0);
                }
            }
            i += take;
        }
    }
    fn tail(&self) -> usize {
        self.n * 2
    }
}

// ---------------------------------------------------------------- clicks

/// Click/pop remover: finds samples far off a local prediction and redraws them smoothly.
pub struct ClickRemover {
    sens: f32,
    /// Per channel, the input as it came (never repaired): the last `CLICK_CTX` samples already
    /// played, then the `CLICK_LOOK` held back.
    line: Vec<Vec<f32>>,
    /// Working buffers, kept between blocks.
    work: Vec<f32>,
    res: Vec<f32>,
    total: Vec<f64>,
}

/// Samples of the past the Click Remover looks at, and samples it holds back to look ahead:
/// a click is repaired before it is played, whatever the block size (a click in the last
/// samples of a playback block was heard unrepaired; REVIEW item 248).
const CLICK_CTX: usize = 192;
const CLICK_LOOK: usize = 256;

impl ClickRemover {
    pub fn new(sensitivity: f32) -> Self {
        ClickRemover {
            sens: sensitivity.clamp(0.05, 1.0),
            line: vec![],
            work: vec![],
            res: vec![],
            total: vec![],
        }
    }
}

/// Repair clicks in one channel in place. Returns how many samples were fixed.
pub fn declick(x: &mut [f32], sensitivity: f32) -> usize {
    declick_with(x, sensitivity, &mut vec![], &mut vec![])
}

/// `declick` with its working buffers given (kept by the playing Click Remover, so nothing is
/// allocated on the audio thread; REVIEW item 38).
fn declick_with(x: &mut [f32], sensitivity: f32, res: &mut Vec<f32>, total: &mut Vec<f64>) -> usize {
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

impl Processor for ClickRemover {
    fn prepare(&mut self, channels: usize) {
        // each channel's line holds the past, the look-ahead and a block; the working buffers
        // one such stretch
        let most = CLICK_CTX + CLICK_LOOK + PREPARED_BLOCK;
        while self.line.len() < channels {
            let mut l = Vec::with_capacity(most);
            l.resize(CLICK_CTX + CLICK_LOOK, 0.0);
            self.line.push(l);
        }
        self.work.reserve(most);
        self.res.reserve(most);
        self.total.reserve(most + 1);
    }
    fn latency(&self) -> usize {
        CLICK_LOOK
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        ensure(&mut self.line, buf.len(), || vec![0.0; CLICK_CTX + CLICK_LOOK]);
        for (ci, c) in buf.iter_mut().enumerate() {
            let n = c.len();
            // the played past, the held-back samples and this block, all as they came in
            let line = &mut self.line[ci];
            line.extend_from_slice(c);
            self.work.clear();
            self.work.extend_from_slice(line);
            declick_with(&mut self.work, self.sens, &mut self.res, &mut self.total);
            // out: the held-back samples first, `CLICK_LOOK` late
            c.copy_from_slice(&self.work[CLICK_CTX..CLICK_CTX + n]);
            let keep = line.len() - (CLICK_CTX + CLICK_LOOK);
            line.drain(..keep);
        }
    }
}

// ---------------------------------------------------------------- chains of the above

/// Several processors in series (Guitar Suite, Mastering, Vocal Enhancer...).
pub struct Series(pub Vec<Box<dyn Processor>>);

impl Processor for Series {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Series>() else {
            return false;
        };
        // a chain of effects glides when every link does (same chain, new settings)
        if f.0.len() != self.0.len() {
            return false;
        }
        let mut ok = true;
        for (a, b) in self.0.iter_mut().zip(f.0.iter()) {
            ok &= a.retune(b.as_ref());
        }
        ok
    }
    fn prepare(&mut self, channels: usize) {
        for p in self.0.iter_mut() {
            p.prepare(channels);
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        for p in self.0.iter_mut() {
            p.process(buf);
        }
    }
    fn tail(&self) -> usize {
        self.0.iter().map(|p| p.tail()).sum()
    }
}

/// A processor blended with the dry input: `mix` 0 is the input alone, 1 the processor alone.
/// The dry copy is kept between blocks (nothing allocated once playing).
pub struct DryWet {
    pub inner: Box<dyn Processor>,
    pub mix: f32,
    dry: Vec<Vec<f32>>,
}

impl DryWet {
    pub fn new(inner: Box<dyn Processor>, mix: f32) -> DryWet {
        let mix = if mix.is_finite() { mix.clamp(0.0, 1.0) } else { 1.0 };
        DryWet { inner, mix, dry: vec![] }
    }
}

impl Processor for DryWet {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DryWet>() else {
            return false;
        };
        if !self.inner.retune(f.inner.as_ref()) {
            return false;
        }
        self.mix = f.mix;
        true
    }
    fn prepare(&mut self, channels: usize) {
        self.inner.prepare(channels);
        while self.dry.len() < channels {
            self.dry.push(Vec::with_capacity(PREPARED_BLOCK));
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if self.mix >= 1.0 {
            self.inner.process(buf);
            return;
        }
        ensure(&mut self.dry, buf.len(), Vec::new);
        for (d, b) in self.dry.iter_mut().zip(buf.iter()) {
            d.clear();
            d.extend_from_slice(b);
        }
        self.inner.process(buf);
        let (w, k) = (self.mix, 1.0 - self.mix);
        for (b, d) in buf.iter_mut().zip(&self.dry) {
            for (x, y) in b.iter_mut().zip(d) {
                *x = *x * w + *y * k;
            }
        }
    }
    fn latency(&self) -> usize {
        self.inner.latency()
    }
    fn tail(&self) -> usize {
        self.inner.tail()
    }
}

/// Simple drive stage (used in Guitar Suite).
pub struct Drive {
    pub k: f32,
}

impl Processor for Drive {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Drive>() else {
            return false;
        };
        self.k = f.k;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let norm = 1.0 / self.k.tanh().max(1e-3);
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                *s = (*s * self.k).tanh() * norm;
            }
        }
    }
}

/// Harmonic exciter: adds a little saturated high band.
pub struct Exciter {
    hp: Biquad,
    st: Vec<BqState>,
    amount: f32,
}

impl Exciter {
    pub fn new(rate: f32, amount: f32) -> Self {
        Exciter {
            hp: Biquad::new(
                FilterKind::HighPass,
                rate,
                3000.0_f32.min(rate * 0.4),
                0.707,
                0.0,
            ),
            st: vec![],
            amount: amount.clamp(0.0, 1.0),
        }
    }
}

impl Processor for Exciter {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.st, channels, BqState::default);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Exciter>() else {
            return false;
        };
        self.hp = f.hp;
        self.amount = f.amount;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        ensure(&mut self.st, buf.len(), BqState::default);
        for (ci, c) in buf.iter_mut().enumerate() {
            for s in c.iter_mut() {
                let h = self.st[ci].run(&self.hp, *s);
                *s += (h * 4.0).tanh() * 0.25 * self.amount;
            }
        }
    }
}

/// Mid/side width control.
pub struct Widen {
    pub w: f32,
}

impl Processor for Widen {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Widen>() else {
            return false;
        };
        self.w = f.w;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() < 2 {
            return;
        }
        let (a, b) = buf.split_at_mut(1);
        for (l, r) in a[0].iter_mut().zip(b[0].iter_mut()) {
            let m = (*l + *r) * 0.5;
            let s = (*l - *r) * 0.5 * self.w;
            *l = m + s;
            *r = m - s;
        }
    }
}

/// Look-ahead-free loudness maximizer: gain then a soft ceiling.
pub struct Maximizer {
    pub gain: f32,
    pub ceiling: f32,
}

impl Processor for Maximizer {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Maximizer>() else {
            return false;
        };
        self.gain = f.gain;
        self.ceiling = f.ceiling;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                let x = *s * self.gain / self.ceiling;
                *s = (if x.abs() < 0.8 {
                    x
                } else {
                    x.signum() * (0.8 + 0.2 * ((x.abs() - 0.8) / 0.2).tanh())
                }) * self.ceiling;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(n: usize, hz: f32) -> Vec<Vec<f32>> {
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
            Box::new(Phaser::new(r, 8, 0.5, 0.8, 0.5, 0.5)),
            Box::new(AnalogDelay::new(r, 200.0, 0.6, 0.5, 20.0, 0.4, 3000.0)),
            Box::new(DeEsser::new(r, 6000.0, -30.0, 12.0)),
            Box::new(Multiband::new(r, 200.0, 3000.0, [-20.0; 3], [3.0; 3], 0.0)),
            Box::new(DynamicsProc::new(r, -50.0, -20.0, 4.0, -0.5, 0.0)),
            Box::new(TubeComp::new(r, -20.0, 3.0, 10.0, 100.0, 0.6, 2.0)),
            Box::new(Leveler::new(r, -20.0, 12.0, -50.0, 0.5)),
            Box::new(ChannelMixer::new(50.0, 50.0, 50.0, 50.0)),
            Box::new(CenterChannel::new(r, true, 0.0, 100.0, 8000.0)),
            Box::new(PhaseShift::new(r, 90.0, -90.0, 1000.0)),
            Box::new(graphic_bank(r, &[6.0; 10], 0.0)),
            Box::new(scientific_bank(r, 2, 8, 300.0, 3000.0, 0.0)),
            Box::new(Fir::design(
                r,
                &[(100.0, -20.0), (1000.0, 0.0), (8000.0, -20.0)],
                511,
            )),
            Box::new(StudioReverb::new(r, 0.6, 20.0, 0.5, 1.0, 0.5, 0.8, 0.3)),
            Box::new(Convolver::new(synthetic_ir(r, 0), 0.3)),
            Box::new(Spectral::new(r, SpecMode::Adaptive, 1.0, 20.0, 0.0)),
            Box::new(Spectral::new(r, SpecMode::DeReverb, 1.0, 12.0, 0.0)),
            Box::new(ClickRemover::new(0.5)),
        ];
        for p in ps.iter_mut() {
            let mut b = tone(9000, 440.0);
            p.process(&mut b);
            assert!(finite(&b));
            assert!(b.iter().flat_map(|c| c.iter()).all(|v| v.abs() < 8.0));
        }
    }

    #[test]
    fn graphic_eq_cuts_its_band() {
        let mut g = graphic_bank(
            48000.0,
            &[0.0, 0.0, 0.0, 0.0, 0.0, -24.0, 0.0, 0.0, 0.0, 0.0],
            0.0,
        );
        let mut b = tone(48000, 1000.0);
        g.process(&mut b);
        let pk = b[0][24000..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(pk < 0.1, "1 kHz band cut: {pk}");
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

    #[test]
    fn convolver_keeps_length_and_delays_by_one_block() {
        let ir = vec![vec![1.0f32, 0.0, 0.0], vec![1.0, 0.0, 0.0]];
        let mut c = Convolver::new(ir, 1.0);
        let mut b = vec![
            (0..10000)
                .map(|i| if i == 10 { 1.0 } else { 0.0 })
                .collect::<Vec<f32>>();
            2
        ];
        c.process(&mut b);
        assert_eq!(b[0].len(), 10000);
        let at = b[0].iter().position(|v| v.abs() > 0.5).unwrap_or(0);
        assert_eq!(at, 10 + c.latency());
    }
}
