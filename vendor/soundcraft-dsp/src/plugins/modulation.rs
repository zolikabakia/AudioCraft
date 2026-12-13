//! Ring Modulator (Mod Delay, Chorus, Flanger and Phaser open as craft-libs effects in AudioCraft;
//! their code here is gone).

use crate::params::{Params, choice, lin, log, param_plumbing};
use crate::util::{DelayLine, Lfo, Rng, Smoother, flush, frames_in, ms_to_samples, sane_channels, sane_sr, time_coef};
use crate::{Category, ParamInfo, Plugin, PluginInfo, Unit};

// ---------------------------------------------------------------------------------------------

const RING_EFFECTS: &[&str] = &["Ring", "Frequency Mod", "Resonator +", "Resonator -"];
const RING_SOURCES: &[&str] = &["LFO", "Envelope", "Sample & Hold"];
const RING_MIN_HZ: f32 = 20.0;
/// Octaves the frequency moves at full modulation depth.
const RING_MOD_OCTAVES: f32 = 2.0;
/// Peak delay swing of Frequency Mod.
const RING_FM_SWING_MS: f32 = 1.0;
/// Sample-and-hold noise seed (the same sequence after every reset).
const RING_SEED: u32 = 0x5EED_1234;

static RING_PARAMS: [ParamInfo; 7] = [
    choice("effect", "Effect", RING_EFFECTS, 0),
    log("frequency", "Frequency", RING_MIN_HZ, 5000.0, 440.0, Unit::Hz),
    lin("resonance", "Resonance", 0.0, 95.0, 50.0, Unit::Percent),
    choice("mod_source", "Mod Source", RING_SOURCES, 0),
    log("mod_rate", "Mod Rate", 0.05, 20.0, 1.0, Unit::Hz),
    lin("mod_depth", "Mod Depth", 0.0, 100.0, 0.0, Unit::Percent),
    lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent),
];

pub static RING_INFO: PluginInfo = PluginInfo {
    id: "ring_mod",
    name: "Ring Modulator",
    short_name: "RingMod",
    category: Category::Modulation,
    params: &RING_PARAMS,
    is_instrument: false,
    audiosuite: true,
};

/// Ring modulation, frequency modulation and positive or negative comb resonators, with the
/// frequency moved by an LFO, an envelope follower or a sample-and-hold source.
///
/// - Ring multiplies the input by a sine carrier at the frequency.
/// - Frequency Mod reads the input through a delay that the carrier swings by ±1 ms.
/// - Resonator + and Resonator - feed the output back after one period of the frequency, with
///   a positive or a negative sign. The output is scaled by `1 - resonance`, so the peak gain at
///   resonance is unity.
///
/// At 100 % depth the modulation moves the frequency by up to two octaves either way. The
/// envelope follower moves it up only.
pub struct RingMod {
    p: Params,
    sr: f32,
    lines: Vec<DelayLine>,
    lfo: Lfo,
    rng: Rng,
    carrier: f32,
    env: f32,
    env_attack: f32,
    env_release: f32,
    held: f32,
    hold_left: usize,
    last_effect: usize,
    freq: Smoother,
    res: Smoother,
    depth: Smoother,
    mix: Smoother,
}

impl Default for RingMod {
    fn default() -> Self {
        Self::new()
    }
}

impl RingMod {
    pub fn new() -> Self {
        let mut r = Self {
            p: Params::new(&RING_PARAMS),
            sr: 48_000.0,
            lines: Vec::new(),
            lfo: Lfo::new(),
            rng: Rng::new(RING_SEED),
            carrier: 0.0,
            env: 0.0,
            env_attack: 0.0,
            env_release: 0.0,
            held: 0.0,
            hold_left: 0,
            last_effect: 0,
            freq: Smoother::new(440.0),
            res: Smoother::new(0.0),
            depth: Smoother::new(0.0),
            mix: Smoother::new(1.0),
        };
        r.update();
        r
    }

    fn update(&mut self) {
        self.freq.set(self.p.v(1));
        self.res.set(self.p.v(2) / 100.0);
        self.depth.set(self.p.v(5) / 100.0);
        self.mix.set(self.p.v(6) / 100.0);
    }

    /// Samples in one period of the lowest frequency the modulation can reach.
    fn longest_period(&self) -> f32 {
        self.sr / (self.p.v(1) * 2f32.powf(-RING_MOD_OCTAVES * self.p.v(5) / 100.0)).max(1.0)
    }
}

impl Plugin for RingMod {
    param_plumbing!(RING_INFO);

    fn prepare(&mut self, sample_rate: f32, _max_block: usize, channels: usize) {
        self.sr = sane_sr(sample_rate);
        let comb = self.sr / (RING_MIN_HZ * 2f32.powf(-RING_MOD_OCTAVES));
        let max = comb.max(ms_to_samples(2.0 * RING_FM_SWING_MS, self.sr)) as usize + 8;
        self.lines = (0..sane_channels(channels))
            .map(|_| {
                let mut d = DelayLine::default();
                d.allocate(max);
                d
            })
            .collect();
        self.env_attack = time_coef(5.0, self.sr);
        self.env_release = time_coef(100.0, self.sr);
        for s in [&mut self.freq, &mut self.res, &mut self.depth, &mut self.mix] {
            s.set_time(20.0, self.sr);
        }
        self.update();
        self.reset();
    }

    fn reset(&mut self) {
        self.lines.iter_mut().for_each(DelayLine::clear);
        self.lfo.reset();
        self.rng = Rng::new(RING_SEED);
        self.carrier = 0.0;
        self.env = 0.0;
        self.held = 0.0;
        self.hold_left = 0;
        self.last_effect = self.p.choice(0);
        for s in [&mut self.freq, &mut self.res, &mut self.depth, &mut self.mix] {
            s.snap();
        }
    }

    fn process(&mut self, io: &mut [Vec<f32>], frames: usize) {
        let ch = self.lines.len().min(io.len());
        let frames = frames_in(io, frames, ch);
        let effect = self.p.choice(0);
        if effect != self.last_effect {
            // The lines hold the previous effect's state.
            self.lines.iter_mut().for_each(DelayLine::clear);
            self.last_effect = effect;
        }
        let source = self.p.choice(3);
        let rate = self.p.v(4);
        let inc = rate / self.sr;
        let hold = ((self.sr / rate.max(0.05)) as usize).max(1);
        let nyq = self.sr * 0.45;
        let swing = ms_to_samples(RING_FM_SWING_MS, self.sr);
        for n in 0..frames {
            let level = io.iter().take(ch).filter_map(|b| b.get(n)).filter(|x| x.is_finite()).fold(0.0f32, |m, x| m.max(x.abs()));
            let k = if level > self.env { self.env_attack } else { self.env_release };
            self.env = flush(level + (self.env - level) * k);
            let lfo = Lfo::sin_at(self.lfo.tick(inc));
            let m = match source {
                1 => self.env.min(1.0),
                2 => {
                    if self.hold_left == 0 {
                        self.held = self.rng.bipolar();
                        self.hold_left = hold;
                    }
                    self.hold_left -= 1;
                    self.held
                }
                _ => lfo,
            };
            let f = (self.freq.next() * 2f32.powf(RING_MOD_OCTAVES * self.depth.next() * m)).clamp(1.0, nyq);
            let fb = self.res.next();
            let mix = self.mix.next();
            self.carrier += f / self.sr;
            if self.carrier >= 1.0 {
                self.carrier -= 1.0;
            }
            let carrier = Lfo::sin_at(self.carrier);
            for c in 0..ch {
                let (Some(buf), Some(line)) = (io.get_mut(c), self.lines.get_mut(c)) else { continue };
                let Some(x) = buf.get_mut(n) else { continue };
                let dry = if x.is_finite() { *x } else { 0.0 };
                let wet = match effect {
                    1 => {
                        line.push(dry);
                        line.read_cubic(2.0 + swing * (1.0 + carrier))
                    }
                    2 | 3 => {
                        let sign = if effect == 2 { 1.0 } else { -1.0 };
                        let y = flush(dry + sign * fb * line.read_cubic(self.sr / f));
                        line.push(y);
                        y * (1.0 - fb)
                    }
                    _ => dry * carrier,
                };
                *x = dry * (1.0 - mix) + wet * mix;
            }
        }
    }

    fn tail_samples(&self) -> usize {
        match self.p.choice(0) {
            1 => ms_to_samples(2.0 * RING_FM_SWING_MS, self.sr) as usize + 4,
            2 | 3 => {
                // Time for the feedback to fall by 60 dB at the longest period the modulation reaches.
                let fb = (self.p.v(2) / 100.0).clamp(0.0, 0.99);
                let repeats = if fb < 1e-3 { 1.0 } else { (-60.0 / (20.0 * fb.log10())).min(500.0) + 1.0 };
                (self.longest_period() * repeats) as usize
            }
            _ => 0,
        }
    }
}
