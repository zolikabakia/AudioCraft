//! Effects: definitions, parameter UIs, real-time processors and offline processes.

use craft_ui::contract::{Props as _, Show as _};
use crate::audio::{AudioData, db, fit, undb};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

// ---------------------------------------------------------------- filters

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterKind {
    LowPass,
    HighPass,
    BandPass,
    Notch,
    Peak,
    LowShelf,
    HighShelf,
}

impl FilterKind {
    pub const ALL: [FilterKind; 7] = [
        FilterKind::LowPass,
        FilterKind::HighPass,
        FilterKind::BandPass,
        FilterKind::Notch,
        FilterKind::Peak,
        FilterKind::LowShelf,
        FilterKind::HighShelf,
    ];
    pub fn name(self) -> &'static str {
        match self {
            FilterKind::LowPass => "Low Pass",
            FilterKind::HighPass => "High Pass",
            FilterKind::BandPass => "Band Pass",
            FilterKind::Notch => "Notch",
            FilterKind::Peak => "Peak",
            FilterKind::LowShelf => "Low Shelf",
            FilterKind::HighShelf => "High Shelf",
        }
    }
    pub fn uses_gain(self) -> bool {
        matches!(
            self,
            FilterKind::Peak | FilterKind::LowShelf | FilterKind::HighShelf
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Biquad {
    pub fn new(kind: FilterKind, rate: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let freq = fit(freq, 10.0, rate * 0.49);
        // below 1000 a filter's poles stay inside the unit circle in f32 (at Q 1e7 they sat on
        // it and rang for ever; ISSUES #706)
        let q = fit(q, 0.05, 1000.0);
        // a gain far past any knob (-2000 dB from a session or preset) underflowed or overflowed
        // `a` and the band played silence for good (ISSUES #421); ±150 dB is still finite
        let gain_db = if gain_db.is_finite() { gain_db.clamp(-150.0, 150.0) } else { 0.0 };
        let a = 10f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / rate;
        let (sn, cs) = w0.sin_cos();
        let alpha = sn / (2.0 * q);
        let (b0, b1, b2, a0, a1, a2) = match kind {
            FilterKind::LowPass => (
                (1.0 - cs) / 2.0,
                1.0 - cs,
                (1.0 - cs) / 2.0,
                1.0 + alpha,
                -2.0 * cs,
                1.0 - alpha,
            ),
            FilterKind::HighPass => (
                (1.0 + cs) / 2.0,
                -(1.0 + cs),
                (1.0 + cs) / 2.0,
                1.0 + alpha,
                -2.0 * cs,
                1.0 - alpha,
            ),
            FilterKind::BandPass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cs, 1.0 - alpha),
            FilterKind::Notch => (1.0, -2.0 * cs, 1.0, 1.0 + alpha, -2.0 * cs, 1.0 - alpha),
            FilterKind::Peak => (
                1.0 + alpha * a,
                -2.0 * cs,
                1.0 - alpha * a,
                1.0 + alpha / a,
                -2.0 * cs,
                1.0 - alpha / a,
            ),
            FilterKind::LowShelf => {
                let s = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cs + s),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cs),
                    a * ((a + 1.0) - (a - 1.0) * cs - s),
                    (a + 1.0) + (a - 1.0) * cs + s,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cs),
                    (a + 1.0) + (a - 1.0) * cs - s,
                )
            }
            FilterKind::HighShelf => {
                let s = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) + (a - 1.0) * cs + s),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cs),
                    a * ((a + 1.0) + (a - 1.0) * cs - s),
                    (a + 1.0) - (a - 1.0) * cs + s,
                    2.0 * ((a - 1.0) - (a + 1.0) * cs),
                    (a + 1.0) - (a - 1.0) * cs - s,
                )
            }
        };
        Biquad {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    /// Magnitude response at frequency f.
    pub fn response(&self, f: f32, rate: f32) -> f32 {
        let w = 2.0 * PI * f / rate;
        let (s1, c1) = w.sin_cos();
        let (s2, c2) = (2.0 * w).sin_cos();
        let nr = self.b0 + self.b1 * c1 + self.b2 * c2;
        let ni = -(self.b1 * s1 + self.b2 * s2);
        let dr = 1.0 + self.a1 * c1 + self.a2 * c2;
        let di = -(self.a1 * s1 + self.a2 * s2);
        ((nr * nr + ni * ni) / (dr * dr + di * di).max(1e-20)).sqrt()
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct BqState {
    z1: f32,
    z2: f32,
}

impl BqState {
    #[inline]
    pub(crate) fn run(&mut self, f: &Biquad, x: f32) -> f32 {
        let y = f.b0 * x + self.z1;
        self.z1 = f.b1 * x - f.a1 * y + self.z2;
        self.z2 = f.b2 * x - f.a2 * y;
        y
    }

    /// Its state with values too small to hear set to zero, for a filter inside a feedback
    /// path, whose tail would otherwise sink into slow denormals (ISSUES #418).
    #[inline]
    pub(crate) fn flush(&mut self) {
        self.z1 = flush_denormal(self.z1);
        self.z2 = flush_denormal(self.z2);
    }
}

/// Split audio into complementary bands at the given crossover frequencies (Hz). Each crossover
/// uses a fourth-order Linkwitz-Riley pair: two Butterworth low-pass sections and two high-pass
/// sections, so the bands add back up to roughly the original level and phase.
///
/// Frequencies are sorted, de-duplicated and limited to a safe range below Nyquist. A file with
/// no usable crossovers (or no audio) is returned as a single band, so callers always get data.
pub fn split_bands(d: &AudioData, crossovers: &[f32]) -> Vec<AudioData> {
    let frames = d.frames();
    if frames == 0 || d.channels() == 0 || d.rate < 40 {
        return vec![d.clone()];
    }
    let nyquist = d.rate as f32 * 0.45;
    if nyquist <= 20.0 {
        return vec![d.clone()];
    }
    let mut xs: Vec<f32> = crossovers
        .iter()
        .copied()
        .filter(|f| f.is_finite() && *f > 0.0)
        .map(|f| f.clamp(20.0, nyquist))
        .collect();
    xs.sort_by(|a, b| a.total_cmp(b));
    xs.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    if xs.is_empty() {
        return vec![d.clone()];
    }
    let q = std::f32::consts::FRAC_1_SQRT_2;
    let rate = d.rate as f32;
    let mut out = Vec::with_capacity(xs.len() + 1);
    for band in 0..=xs.len() {
        let mut filters: Vec<Biquad> = Vec::new();
        // Middle and top bands get a high-pass at the lower crossover.
        if band > 0 {
            for _ in 0..2 {
                filters.push(Biquad::new(
                    FilterKind::HighPass,
                    rate,
                    xs[band - 1],
                    q,
                    0.0,
                ));
            }
        }
        // Bottom and middle bands get a low-pass at the upper crossover.
        if band < xs.len() {
            for _ in 0..2 {
                filters.push(Biquad::new(FilterKind::LowPass, rate, xs[band], q, 0.0));
            }
        }
        let mut data = AudioData::new(d.rate, d.channels(), frames);
        for (src, dst) in d.ch.iter().zip(data.ch.iter_mut()) {
            let mut state = vec![BqState::default(); filters.len()];
            for (i, sample) in src.iter().enumerate() {
                let mut v = *sample;
                for (s, f) in state.iter_mut().zip(filters.iter()) {
                    v = s.run(f, v);
                }
                dst[i] = v;
            }
        }
        out.push(data);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EqBand {
    pub kind: FilterKind,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
    pub on: bool,
}

/// A readable name for an effect parameter path: "bands.1.gain_db" -> "Band 2 Gain (dB)".
pub fn param_label(path: &str) -> String {
    let mut words: Vec<String> = vec![];
    let parts: Vec<&str> = path.split('.').collect();
    for (i, p) in parts.iter().enumerate() {
        if let Ok(n) = p.parse::<usize>() {
            if let Some(w) = words.last_mut() {
                let singular = w.strip_suffix('s').unwrap_or(w).to_string();
                *w = format!("{singular} {}", n + 1);
            }
            continue;
        }
        let last = i + 1 == parts.len();
        let (base, unit) = if last {
            if let Some(b) = p.strip_suffix("_ms") {
                (b.to_string(), " (ms)")
            } else if let Some(b) = p.strip_suffix("_db") {
                (b.to_string(), " (dB)")
            } else if let Some(b) = p.strip_suffix("_hz") {
                (b.to_string(), " (Hz)")
            } else if let Some(b) = p.strip_suffix("_deg") {
                (b.to_string(), " (\u{b0})")
            } else {
                (p.to_string(), "")
            }
        } else {
            (p.to_string(), "")
        };
        let mut w: String = base
            .split('_')
            .filter(|s| !s.is_empty())
            .map(|s| {
                let mut c = s.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        w.push_str(unit);
        words.push(w);
    }
    words.join(" ")
}

/// A sensible automation range for a parameter, from its name, kept inside the setting's safe
/// limits (`safe_value`) and widened to hold `v`.
pub fn param_range(path: &str, v: f32) -> (f32, f32) {
    let last = path.rsplit('.').next().unwrap_or(path);
    let (lo, hi) = param_range_by_name(path, v);
    let (slo, shi) = (safe_value(last, lo as f64) as f32, safe_value(last, hi as f64) as f32);
    if slo < shi { (slo.min(v), shi.max(v)) } else { (lo, hi) }
}

fn param_range_by_name(path: &str, v: f32) -> (f32, f32) {
    // a list's item (a numbered last part): its range comes from the list it is in (REVIEW
    // item 124): Graphic EQ bands in dB, notch and curve-point frequencies in Hz, curve values
    let parts: Vec<&str> = path.split('.').collect();
    let n = parts.len();
    if n >= 2 && parts[n - 1].parse::<usize>().is_ok() {
        let (lo, hi): (f32, f32) = match (parts[n - 2], n.checked_sub(3).map(|i| parts[i])) {
            ("gains", _) => (-20.0, 20.0),
            ("freqs", _) => (20.0, 20000.0),
            (_, Some("points")) if parts[n - 1] == "0" => (20.0, 20000.0),
            (_, Some("points")) => (-180.0, 180.0),
            _ => (0.0, 1.0),
        };
        return (lo.min(v), hi.max(v));
    }
    let last = path.rsplit('.').next().unwrap_or(path);
    let (lo, hi): (f32, f32) = if last.ends_with("_ms") {
        (0.0, 2000.0)
    } else if last.ends_with("_db")
        || last == "threshold"
        || last == "makeup"
        || last == "input_boost"
    {
        (-60.0, 24.0)
    } else if last.ends_with("_hz")
        || last == "freq"
        || last.starts_with('f') && last.len() <= 2
        || last.starts_with('x') && last.len() == 2
    {
        (20.0, 20000.0)
    } else if last == "q" {
        (0.1, 30.0)
    } else if last == "ratio" {
        (1.0, 30.0)
    } else if last == "rate" {
        (0.01, 20.0)
    } else if last.ends_with("_deg") {
        (-180.0, 180.0)
    } else if last == "width" {
        (0.0, 3.0)
    } else if matches!(last, "ll" | "lr" | "rl" | "rr") {
        (-100.0, 100.0)
    } else if last == "a4" {
        (400.0, 480.0)
    } else if matches!(last, "sensitivity" | "attack") {
        (0.0, 100.0)
    } else {
        (0.0, 1.0)
    };
    (lo.min(v), hi.max(v))
}

/// The safe value of an effect setting by its field name (REVIEW items 34, 120, 122, 123):
/// what sizes a buffer or can make an effect unstable, whatever a session file, a preset, an
/// assistant or an automation lane asks for. Times at most 5 s (the Echo's own maximum; a
/// modulation depth at most 20 ms), feedback below 0.95 (echoes always die away), reverb room
/// and decay 0..1, 1..10 DeHummer harmonics and 1..32 phaser stages, frequencies above 1 Hz.
/// Every other setting is left as it is.
pub fn safe_value(leaf: &str, v: f64) -> f64 {
    let fit = |lo: f64, hi: f64| if v.is_finite() { v.max(lo).min(hi) } else { lo };
    match leaf {
        "depth_ms" => fit(0.0, 20.0),
        l if l.ends_with("_ms") => fit(0.0, 5000.0),
        // any stable feedback, negative too: the Phaser runs -0.95..0.95 and the Analog Delay
        // goes to 0.97 (a fixed 0..0.95 changed them on every load; REVIEW item 184)
        "feedback" => fit(-0.97, 0.97),
        // a damping outside 0..1 made the reverb's combs blow up; a mix or width past its knob is
        // an unlimited gain (REVIEW item 243)
        "room" | "decay" | "damping" | "mix" => fit(0.0, 1.0),
        "width" => fit(0.0, 3.0),
        // every Ratio knob starts at 1:1; below it a compressor became a +90 dB booster (185)
        "ratio" => fit(1.0, 100.0),
        "harmonics" => fit(1.0, 10.0),
        // a gain or makeup of 1000 dB overflowed to infinity and silenced every effect after it
        // (ISSUES #705); a Q in the millions put a filter on the unit circle (#706)
        l if l == "makeup" || l.ends_with("_db") => fit(-150.0, 150.0),
        "q" => fit(0.05, 1000.0),
        "stages" => fit(1.0, 32.0),
        l if l == "freq" || l.ends_with("_hz") => fit(1.0, 100_000.0),
        _ => v,
    }
}

impl Effect {
    /// This effect with every setting kept to its safe value (`safe_value`), for effects that
    /// come from outside: session files, `.sesx`, presets, the clipboard (REVIEW item 34). A
    /// notch filter keeps at most 6 frequencies. Hosted and imported plug-ins keep their own
    /// parameters (the plug-in itself defines them).
    pub fn sanitized(&self) -> Effect {
        if matches!(self, Effect::Plugin { .. } | Effect::Imported { .. }) {
            return self.clone();
        }
        fn walk(key: &str, v: &mut serde_json::Value) {
            match v {
                serde_json::Value::Number(n) => {
                    if let Some(x) = n.as_f64() {
                        let y = safe_value(key, x);
                        if y != x {
                            *v = if n.is_f64() {
                                serde_json::Number::from_f64(y).map(serde_json::Value::Number).unwrap_or(serde_json::Value::from(0))
                            } else {
                                serde_json::Value::from(y.round() as u64)
                            };
                        }
                    }
                }
                serde_json::Value::Array(a) => {
                    if key == "freqs" {
                        a.truncate(6);
                    }
                    for x in a.iter_mut() {
                        walk(key, x);
                    }
                }
                serde_json::Value::Object(m) => {
                    for (k, x) in m.iter_mut() {
                        walk(k, x);
                    }
                }
                _ => {}
            }
        }
        let Ok(mut top) = serde_json::to_value(self) else { return self.clone() };
        walk("", &mut top);
        let mut e: Effect = serde_json::from_value(top).unwrap_or_else(|_| self.clone());
        // a curve point's value in its effect's range (REVIEW item 292)
        e.limit_points();
        e
    }
}

pub fn default_eq_bands() -> Vec<EqBand> {
    crate::equi::standard_bands()
}

// ---------------------------------------------------------------- effect definitions

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    Amplify {
        gain_db: f32,
    },
    ParametricEq {
        bands: Vec<EqBand>,
        master_db: f32,
    },
    Filter {
        kind: FilterKind,
        freq: f32,
        q: f32,
        gain_db: f32,
    },
    Compressor {
        threshold: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup: f32,
    },
    HardLimiter {
        ceiling_db: f32,
        input_boost: f32,
        release_ms: f32,
    },
    NoiseGate {
        threshold: f32,
        attack_ms: f32,
        release_ms: f32,
        floor_db: f32,
    },
    Delay {
        time_ms: f32,
        feedback: f32,
        mix: f32,
    },
    Reverb {
        room: f32,
        damping: f32,
        width: f32,
        mix: f32,
    },
    Chorus {
        rate: f32,
        depth_ms: f32,
        mix: f32,
    },
    Flanger {
        rate: f32,
        depth_ms: f32,
        feedback: f32,
        mix: f32,
    },
    Distortion {
        drive_db: f32,
        mix: f32,
    },
    DeHum {
        freq: f32,
        harmonics: u32,
        q: f32,
    },
    StereoExpander {
        width: f32,
    },
    /// A SoundCraft built-in or a hosted CLAP/VST3 plug-in.
    Plugin {
        id: String,
        name: String,
        params: Vec<(String, f32)>,
        #[serde(default)]
        state: Option<Vec<u8>>,
    },
    /// An effect from an imported session that AudioCraft doesn't have yet: kept by name with
    /// its stored settings; audio passes through unchanged.
    Imported {
        name: String,
        params: Vec<(String, f32)>,
    },
    Phaser {
        stages: u32,
        rate: f32,
        depth: f32,
        feedback: f32,
        mix: f32,
    },
    ChorusFlanger {
        flanger: bool,
        rate: f32,
        depth_ms: f32,
        feedback: f32,
        mix: f32,
    },
    AnalogDelay {
        time_ms: f32,
        feedback: f32,
        drive: f32,
        spread_ms: f32,
        tone_hz: f32,
        mix: f32,
    },
    Echo {
        left_ms: f32,
        right_ms: f32,
        feedback: f32,
        tone_hz: f32,
        mix: f32,
    },
    DeEsser {
        freq: f32,
        threshold: f32,
        reduction: f32,
    },
    Multiband {
        x1: f32,
        x2: f32,
        thr_low: f32,
        thr_mid: f32,
        thr_high: f32,
        ratio: f32,
        makeup: f32,
    },
    DynamicsProcessing {
        gate_db: f32,
        comp_db: f32,
        ratio: f32,
        ceiling_db: f32,
        makeup: f32,
    },
    TubeCompressor {
        threshold: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        drive: f32,
        makeup: f32,
    },
    SpeechLeveler {
        target_db: f32,
        max_gain_db: f32,
        gate_db: f32,
        speed: f32,
    },
    ChannelMixer {
        ll: f32,
        lr: f32,
        rl: f32,
        rr: f32,
    },
    GraphicEq {
        gains: Vec<f32>,
        master_db: f32,
    },
    NotchFilter {
        freqs: Vec<f32>,
        depth_db: f32,
        q: f32,
    },
    ScientificFilter {
        kind: u8,
        order: u32,
        f1: f32,
        f2: f32,
        gain_db: f32,
    },
    FftFilter {
        points: Vec<(f32, f32)>,
    },
    StudioReverb {
        full: bool,
        decay: f32,
        predelay_ms: f32,
        damping: f32,
        width: f32,
        early: f32,
        dry: f32,
        wet: f32,
    },
    ConvolutionReverb {
        kind: u8,
        mix: f32,
    },
    GuitarSuite {
        comp: f32,
        drive: f32,
        tone_hz: f32,
        cab_hz: f32,
        mix: f32,
    },
    Mastering {
        low_db: f32,
        mid_db: f32,
        high_db: f32,
        exciter: f32,
        width: f32,
        maximize_db: f32,
    },
    VocalEnhancer {
        mode: u8,
    },
    CenterChannel {
        extract: bool,
        level_db: f32,
        lo_hz: f32,
        hi_hz: f32,
    },
    /// Graphic Phase Shifter: a phase curve (Hz, degrees) applied per frequency; the older fixed
    /// left/right shift is used when the curve is empty. Channel 0 both, 1 left, 2 right.
    PhaseShifter {
        left_deg: f32,
        right_deg: f32,
        freq: f32,
        #[serde(default)]
        points: Vec<(f32, f32)>,
        #[serde(default = "yes_log")]
        log: bool,
        #[serde(default)]
        range360: bool,
        #[serde(default)]
        channel: u8,
        #[serde(default = "fft_4096")]
        fft: u32,
    },
    /// 0 Adaptive Noise Reduction, 1 DeNoise, 2 Hiss Reduction, 3 DeReverb.
    SpectralRepair {
        mode: u8,
        amount: f32,
        reduce_db: f32,
        cutoff_hz: f32,
    },
    ClickRemover {
        sensitivity: f32,
    },
    /// Gate, compressor and limiter in one (Amplitude and Compression > Dynamics).
    Dynamics {
        gate_db: f32,
        comp_db: f32,
        ratio: f32,
        limit_db: f32,
        makeup: f32,
    },
    /// Measures loudness while audio passes unchanged (radar: the circular display).
    LoudnessMeter {
        radar: bool,
        target: f32,
    },
    SurroundReverb {
        decay: f32,
        predelay_ms: f32,
        damping: f32,
        center: f32,
        dry: f32,
        wet: f32,
    },
    /// Scale 0 major, 1 minor, 2 chromatic; key 0 = C; reference channel 0 left, 1 right, 2 both.
    AutoPitch {
        scale: u8,
        key: u8,
        attack: f32,
        sensitivity: f32,
        ref_channel: u8,
        fft: u32,
        a4: f32,
    },
    /// Lines the channels up in time (rack version of the process).
    PhaseCorrection {
        max_ms: f32,
    },
}

impl Effect {
    pub fn name(&self) -> &str {
        match self {
            Effect::Plugin { name, .. } => name.as_str(),
            Effect::Imported { name, .. } => name.as_str(),
            Effect::Phaser { .. } => "Phaser",
            Effect::ChorusFlanger { .. } => "Chorus/Flanger",
            Effect::AnalogDelay { .. } => "Analog Delay",
            Effect::Echo { .. } => "Echo",
            Effect::DeEsser { .. } => "DeEsser",
            Effect::Multiband { .. } => "Multiband Compressor",
            Effect::DynamicsProcessing { .. } => "Dynamics Processing",
            Effect::TubeCompressor { .. } => "Tube-modeled Compressor",
            Effect::SpeechLeveler { .. } => "Speech Volume Leveler",
            Effect::ChannelMixer { .. } => "Channel Mixer",
            Effect::GraphicEq { .. } => "Graphic Equalizer",
            Effect::NotchFilter { .. } => "Notch Filter",
            Effect::ScientificFilter { .. } => "Scientific Filter",
            Effect::FftFilter { .. } => "FFT Filter",
            Effect::StudioReverb { full, .. } => {
                if *full {
                    "Full Reverb"
                } else {
                    "Studio Reverb"
                }
            }
            Effect::ConvolutionReverb { .. } => "Convolution Reverb",
            Effect::GuitarSuite { .. } => "Guitar Suite",
            Effect::Mastering { .. } => "Mastering",
            Effect::VocalEnhancer { .. } => "Vocal Enhancer",
            Effect::CenterChannel { .. } => "Center Channel Extractor",
            Effect::PhaseShifter { .. } => "Graphic Phase Shifter",
            Effect::SpectralRepair { mode, .. } => match mode {
                1 => "DeNoise",
                2 => "Hiss Reduction",
                3 => "DeReverb",
                _ => "Adaptive Noise Reduction",
            },
            Effect::ClickRemover { .. } => "Automatic Click Remover",
            Effect::Dynamics { .. } => "Dynamics",
            Effect::LoudnessMeter { radar, .. } => {
                if *radar {
                    "Loudness Radar Meter"
                } else {
                    "Loudness Meter"
                }
            }
            Effect::SurroundReverb { .. } => "Surround Reverb",
            Effect::AutoPitch { .. } => "Automatic Pitch Correction",
            Effect::PhaseCorrection { .. } => "Automatic Phase Correction",
            Effect::Amplify { .. } => "Amplify",
            Effect::ParametricEq { .. } => "Parametric Equalizer",
            Effect::Filter { .. } => "Simple Filter",
            Effect::Compressor { .. } => "Single-band Compressor",
            Effect::HardLimiter { .. } => "Hard Limiter",
            Effect::NoiseGate { .. } => "Noise Gate",
            Effect::Delay { .. } => "Delay",
            Effect::Reverb { .. } => "Reverb",
            Effect::Chorus { .. } => "Chorus",
            Effect::Flanger { .. } => "Flanger",
            Effect::Distortion { .. } => "Distortion",
            Effect::DeHum { .. } => "DeHummer",
            Effect::StereoExpander { .. } => "Stereo Expander",
        }
    }

    /// The effect's automatable parameters: (path, label, value, min, max). Every continuous
    /// setting is found from the effect's own stored fields (including nested ones such as EQ
    /// bands, "bands.1.gain_db"); whole-number and on/off settings are left out. Plug-in
    /// parameters are listed by name.
    /// Whether automating this effect's settings keeps its sound (tails, filter memory) while
    /// they move. The few that don't restart on each change; the automation menu says so.
    pub fn glides_when_automated(&self) -> bool {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};
        if matches!(self, Effect::Plugin { .. } | Effect::Imported { .. }) {
            return true;
        }
        static CACHE: OnceLock<Mutex<HashMap<String, bool>>> = OnceLock::new();
        let key = self.name().to_string();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(v) = cache.lock().ok().and_then(|c| c.get(&key).copied()) {
            return v;
        }
        // a changed setting, not only the same one again: every automatable setting at its
        // lowest and at its highest, at 48 kHz and at 8 kHz (a filter count that changed with a
        // value restarted the effect; ISSUES #528)
        let params = self.auto_params();
        let at = |high: bool| {
            let mut e = self.clone();
            for (path, _, _, lo, hi) in &params {
                if let Some(x) = e.num_mut(path) {
                    *x = if high { *hi } else { *lo };
                }
            }
            e
        };
        let variants = [self.clone(), at(false), at(true)];
        let v = [48000.0f32, 8000.0].iter().all(|&rate| {
            let mut a = self.make(rate);
            variants.iter().all(|e| a.retune(e.make(rate).as_ref()))
        });
        if let Ok(mut c) = cache.lock() {
            c.insert(key, v);
        }
        v
    }

    pub fn auto_params(&self) -> Vec<(String, String, f32, f32, f32)> {
        let mut out = vec![];
        if let Effect::Plugin { params, .. } | Effect::Imported { params, .. } = self {
            // a plug-in's own range for each setting where it is known (as set_effect uses), not
            // 0 up to the value it has now (ISSUES #494)
            let info = match self {
                Effect::Plugin { id, .. } => crate::plugins::info(id),
                _ => None,
            };
            for (i, (n, v)) in params.iter().enumerate() {
                let (lo, hi) = info
                    .as_ref()
                    .and_then(|inf| inf.params.iter().find(|p| p.id == n.as_str()))
                    .map_or((v.min(0.0), v.max(1.0)), |p| (p.min, p.max));
                out.push((format!("p.{i}"), n.clone(), *v, lo, hi));
            }
            return out;
        }
        let Ok(serde_json::Value::Object(top)) = serde_json::to_value(self) else {
            return out;
        };
        let Some((_, body)) = top.into_iter().next() else {
            return out;
        };
        fn walk(v: &serde_json::Value, path: &str, out: &mut Vec<(String, String, f32, f32, f32)>) {
            match v {
                serde_json::Value::Object(m) => {
                    for (k, x) in m {
                        let p = if path.is_empty() {
                            k.clone()
                        } else {
                            format!("{path}.{k}")
                        };
                        walk(x, &p, out);
                    }
                }
                serde_json::Value::Array(a) if a.len() <= 32 => {
                    for (i, x) in a.iter().enumerate() {
                        walk(x, &format!("{path}.{i}"), out);
                    }
                }
                serde_json::Value::Number(n) if n.is_f64() => {
                    let val = n.as_f64().unwrap_or(0.0) as f32;
                    let (lo, hi) = param_range(path, val);
                    out.push((path.to_string(), param_label(path), val, lo, hi));
                }
                _ => {}
            }
        }
        walk(&body, "", &mut out);
        for row in out.iter_mut() {
            if let Some((lo, hi)) = self.point_value_range(&row.0) {
                row.3 = lo.min(row.2);
                row.4 = hi.max(row.2);
            }
        }
        out
    }

    /// Set one parameter found by `auto_params` (clamped to its range). False when the path
    /// isn't one of this effect's.
    pub fn set_auto_param(&mut self, path: &str, v: f32) -> bool {
        if !v.is_finite() {
            return false;
        }
        if let Effect::Plugin { params, .. } | Effect::Imported { params, .. } = self {
            let Some(i) = path
                .strip_prefix("p.")
                .and_then(|s| s.parse::<usize>().ok())
            else {
                return false;
            };
            return match params.get_mut(i) {
                Some(p) => {
                    p.1 = v;
                    true
                }
                None => false,
            };
        }
        // straight to the number, nothing copied or allocated: automation runs this on the
        // audio thread every block a lane moves (it went through a JSON copy of the whole
        // effect; REVIEW item 295). The safe value for that setting (REVIEW item 120), and a
        // curve point's value in its effect's own range (item 292).
        let leaf = path.rsplit('.').next().unwrap_or(path);
        let mut val = safe_value(leaf, v as f64) as f32;
        if let Some((lo, hi)) = self.point_value_range(path) {
            val = val.max(lo).min(hi);
        }
        match self.num_mut(path) {
            Some(x) => {
                *x = val;
                true
            }
            None => false,
        }
    }

    /// The range of a curve point's value (`points.N.1`): an FFT Filter's gain in dB as its
    /// editor shows it, a Phase Shifter's degrees (REVIEW item 292). None for anything else.
    pub fn point_value_range(&self, path: &str) -> Option<(f32, f32)> {
        let rest = path.strip_prefix("points.")?;
        if !rest.ends_with(".1") {
            return None;
        }
        match self {
            Effect::FftFilter { .. } => Some((-60.0, 20.0)),
            Effect::PhaseShifter { range360: true, .. } => Some((-360.0, 360.0)),
            Effect::PhaseShifter { .. } => Some((-180.0, 180.0)),
            _ => None,
        }
    }

    /// Every curve point's value kept in its effect's range (`point_value_range`).
    pub fn limit_points(&mut self) {
        let Some((lo, hi)) = self.point_value_range("points.0.1") else {
            return;
        };
        if let Effect::FftFilter { points } | Effect::PhaseShifter { points, .. } = self {
            for p in points.iter_mut() {
                p.1 = if p.1.is_finite() { p.1.max(lo).min(hi) } else { 0.0 };
            }
        }
    }

    /// Whether the settings hold lists (EQ bands, curve points, plug-in parameters): copying
    /// or freeing them allocates.
    pub fn holds_lists(&self) -> bool {
        matches!(
            self,
            Effect::ParametricEq { .. }
                | Effect::GraphicEq { .. }
                | Effect::NotchFilter { .. }
                | Effect::FftFilter { .. }
                | Effect::PhaseShifter { .. }
                | Effect::Plugin { .. }
                | Effect::Imported { .. }
        )
    }

    /// The same effect with lists of the same lengths (`copy_numbers_from` can copy into it).
    pub fn same_shape(&self, o: &Effect) -> bool {
        match (self, o) {
            (Effect::ParametricEq { bands: a, .. }, Effect::ParametricEq { bands: b, .. }) => a.len() == b.len(),
            (Effect::GraphicEq { gains: a, .. }, Effect::GraphicEq { gains: b, .. }) => a.len() == b.len(),
            (Effect::NotchFilter { freqs: a, .. }, Effect::NotchFilter { freqs: b, .. }) => a.len() == b.len(),
            (Effect::FftFilter { points: a }, Effect::FftFilter { points: b }) => a.len() == b.len(),
            (Effect::PhaseShifter { points: a, .. }, Effect::PhaseShifter { points: b, .. }) => a.len() == b.len(),
            (a, b) => !a.holds_lists() && std::mem::discriminant(a) == std::mem::discriminant(b),
        }
    }

    /// Take every setting of `src` without allocating: true when done (the same effect with
    /// lists of the same lengths, or one without lists), false when it would need memory.
    pub fn copy_numbers_from(&mut self, src: &Effect) -> bool {
        if !self.same_shape(src) {
            return false;
        }
        match (self, src) {
            (Effect::ParametricEq { bands, master_db }, Effect::ParametricEq { bands: b, master_db: m }) => {
                bands.copy_from_slice(b);
                *master_db = *m;
            }
            (Effect::GraphicEq { gains, master_db }, Effect::GraphicEq { gains: g, master_db: m }) => {
                gains.copy_from_slice(g);
                *master_db = *m;
            }
            (Effect::NotchFilter { freqs, depth_db, q }, Effect::NotchFilter { freqs: f, depth_db: d, q: qq }) => {
                freqs.copy_from_slice(f);
                *depth_db = *d;
                *q = *qq;
            }
            (Effect::FftFilter { points }, Effect::FftFilter { points: p }) => points.copy_from_slice(p),
            (
                Effect::PhaseShifter { left_deg, right_deg, freq, points, log, range360, channel, fft },
                Effect::PhaseShifter { left_deg: a, right_deg: b, freq: f, points: p, log: l, range360: r, channel: c, fft: n },
            ) => {
                points.copy_from_slice(p);
                (*left_deg, *right_deg, *freq, *log, *range360, *channel, *fft) = (*a, *b, *f, *l, *r, *c, *n);
            }
            // no lists: a copy allocates nothing
            (me, src) => *me = src.clone(),
        }
        true
    }

    /// The number at an automation path (`auto_params`), to set in place.
    pub fn num_mut(&mut self, path: &str) -> Option<&mut f32> {
        macro_rules! pick {
            ($($f:ident),*) => {
                match path {
                    $(stringify!($f) => Some($f),)*
                    _ => None,
                }
            };
        }
        let list = |path: &str, name: &str| -> Option<usize> {
            path.strip_prefix(name)?.strip_prefix('.')?.parse().ok()
        };
        let point = |path: &str| -> Option<(usize, bool)> {
            let (i, k) = path.strip_prefix("points.")?.split_once('.')?;
            Some((i.parse().ok()?, match k {
                "0" => false,
                "1" => true,
                _ => return None,
            }))
        };
        match self {
            Effect::Amplify { gain_db } => pick!(gain_db),
            Effect::ParametricEq { bands, master_db } => {
                if let Some(rest) = path.strip_prefix("bands.") {
                    let (i, f) = rest.split_once('.')?;
                    let b = bands.get_mut(i.parse::<usize>().ok()?)?;
                    match f {
                        "freq" => Some(&mut b.freq),
                        "gain_db" => Some(&mut b.gain_db),
                        "q" => Some(&mut b.q),
                        _ => None,
                    }
                } else {
                    pick!(master_db)
                }
            }
            Effect::Filter { freq, q, gain_db, .. } => pick!(freq, q, gain_db),
            Effect::Compressor { threshold, ratio, attack_ms, release_ms, makeup } => {
                pick!(threshold, ratio, attack_ms, release_ms, makeup)
            }
            Effect::HardLimiter { ceiling_db, input_boost, release_ms } => pick!(ceiling_db, input_boost, release_ms),
            Effect::NoiseGate { threshold, attack_ms, release_ms, floor_db } => {
                pick!(threshold, attack_ms, release_ms, floor_db)
            }
            Effect::Delay { time_ms, feedback, mix } => pick!(time_ms, feedback, mix),
            Effect::Reverb { room, damping, width, mix } => pick!(room, damping, width, mix),
            Effect::Chorus { rate, depth_ms, mix } => pick!(rate, depth_ms, mix),
            Effect::Flanger { rate, depth_ms, feedback, mix } => pick!(rate, depth_ms, feedback, mix),
            Effect::Distortion { drive_db, mix } => pick!(drive_db, mix),
            Effect::DeHum { freq, q, .. } => pick!(freq, q),
            Effect::StereoExpander { width } => pick!(width),
            Effect::Plugin { .. } | Effect::Imported { .. } => None,
            Effect::Phaser { rate, depth, feedback, mix, .. } => pick!(rate, depth, feedback, mix),
            Effect::ChorusFlanger { rate, depth_ms, feedback, mix, .. } => pick!(rate, depth_ms, feedback, mix),
            Effect::AnalogDelay { time_ms, feedback, drive, spread_ms, tone_hz, mix } => {
                pick!(time_ms, feedback, drive, spread_ms, tone_hz, mix)
            }
            Effect::Echo { left_ms, right_ms, feedback, tone_hz, mix } => pick!(left_ms, right_ms, feedback, tone_hz, mix),
            Effect::DeEsser { freq, threshold, reduction } => pick!(freq, threshold, reduction),
            Effect::Multiband { x1, x2, thr_low, thr_mid, thr_high, ratio, makeup } => {
                pick!(x1, x2, thr_low, thr_mid, thr_high, ratio, makeup)
            }
            Effect::DynamicsProcessing { gate_db, comp_db, ratio, ceiling_db, makeup } => {
                pick!(gate_db, comp_db, ratio, ceiling_db, makeup)
            }
            Effect::TubeCompressor { threshold, ratio, attack_ms, release_ms, drive, makeup } => {
                pick!(threshold, ratio, attack_ms, release_ms, drive, makeup)
            }
            Effect::SpeechLeveler { target_db, max_gain_db, gate_db, speed } => pick!(target_db, max_gain_db, gate_db, speed),
            Effect::ChannelMixer { ll, lr, rl, rr } => pick!(ll, lr, rl, rr),
            Effect::GraphicEq { gains, master_db } => match list(path, "gains") {
                Some(i) => gains.get_mut(i),
                None => pick!(master_db),
            },
            Effect::NotchFilter { freqs, depth_db, q } => match list(path, "freqs") {
                Some(i) => freqs.get_mut(i),
                None => pick!(depth_db, q),
            },
            Effect::ScientificFilter { f1, f2, gain_db, .. } => pick!(f1, f2, gain_db),
            Effect::FftFilter { points } => {
                let (i, second) = point(path)?;
                points.get_mut(i).map(|p| if second { &mut p.1 } else { &mut p.0 })
            }
            Effect::StudioReverb { decay, predelay_ms, damping, width, early, dry, wet, .. } => {
                pick!(decay, predelay_ms, damping, width, early, dry, wet)
            }
            Effect::ConvolutionReverb { mix, .. } => pick!(mix),
            Effect::GuitarSuite { comp, drive, tone_hz, cab_hz, mix } => pick!(comp, drive, tone_hz, cab_hz, mix),
            Effect::Mastering { low_db, mid_db, high_db, exciter, width, maximize_db } => {
                pick!(low_db, mid_db, high_db, exciter, width, maximize_db)
            }
            Effect::VocalEnhancer { .. } => None,
            Effect::CenterChannel { level_db, lo_hz, hi_hz, .. } => pick!(level_db, lo_hz, hi_hz),
            Effect::PhaseShifter { left_deg, right_deg, freq, points, .. } => match point(path) {
                Some((i, second)) => points.get_mut(i).map(|p| if second { &mut p.1 } else { &mut p.0 }),
                None => pick!(left_deg, right_deg, freq),
            },
            Effect::SpectralRepair { amount, reduce_db, cutoff_hz, .. } => pick!(amount, reduce_db, cutoff_hz),
            Effect::ClickRemover { sensitivity } => pick!(sensitivity),
            Effect::Dynamics { gate_db, comp_db, ratio, limit_db, makeup } => pick!(gate_db, comp_db, ratio, limit_db, makeup),
            Effect::LoudnessMeter { target, .. } => pick!(target),
            Effect::SurroundReverb { decay, predelay_ms, damping, center, dry, wet } => {
                pick!(decay, predelay_ms, damping, center, dry, wet)
            }
            Effect::AutoPitch { attack, sensitivity, a4, .. } => pick!(attack, sensitivity, a4),
            Effect::PhaseCorrection { max_ms } => pick!(max_ms),
        }
    }

    pub fn all_defaults() -> Vec<Effect> {
        vec![
            Effect::Amplify { gain_db: 0.0 },
            Effect::Compressor {
                threshold: -20.0,
                ratio: 4.0,
                attack_ms: 10.0,
                release_ms: 100.0,
                makeup: 0.0,
            },
            Effect::HardLimiter {
                ceiling_db: -0.3,
                input_boost: 0.0,
                release_ms: 50.0,
            },
            Effect::ParametricEq {
                bands: default_eq_bands(),
                master_db: 0.0,
            },
            Effect::Filter {
                kind: FilterKind::HighPass,
                freq: 100.0,
                q: 0.707,
                gain_db: 0.0,
            },
            Effect::NoiseGate {
                threshold: -45.0,
                attack_ms: 2.0,
                release_ms: 120.0,
                floor_db: -60.0,
            },
            Effect::DeHum {
                freq: 50.0,
                harmonics: 4,
                q: 30.0,
            },
            Effect::Delay {
                time_ms: 350.0,
                feedback: 0.35,
                mix: 0.35,
            },
            Effect::Reverb {
                room: 0.6,
                damping: 0.5,
                width: 1.0,
                mix: 0.25,
            },
            Effect::Chorus {
                rate: 0.8,
                depth_ms: 6.0,
                mix: 0.5,
            },
            Effect::Flanger {
                rate: 0.25,
                depth_ms: 3.0,
                feedback: 0.5,
                mix: 0.5,
            },
            Effect::Distortion {
                drive_db: 12.0,
                mix: 1.0,
            },
            Effect::StereoExpander { width: 1.5 },
            Effect::Phaser {
                stages: 8,
                rate: 0.4,
                depth: 0.8,
                feedback: 0.4,
                mix: 0.5,
            },
            Effect::ChorusFlanger {
                flanger: false,
                rate: 0.6,
                depth_ms: 5.0,
                feedback: 0.2,
                mix: 0.5,
            },
            Effect::AnalogDelay {
                time_ms: 300.0,
                feedback: 0.45,
                drive: 0.4,
                spread_ms: 15.0,
                tone_hz: 3500.0,
                mix: 0.35,
            },
            Effect::Echo {
                left_ms: 250.0,
                right_ms: 375.0,
                feedback: 0.5,
                tone_hz: 6000.0,
                mix: 0.35,
            },
            Effect::DeEsser {
                freq: 6500.0,
                threshold: -30.0,
                reduction: 10.0,
            },
            Effect::Multiband {
                x1: 200.0,
                x2: 3000.0,
                thr_low: -18.0,
                thr_mid: -18.0,
                thr_high: -18.0,
                ratio: 3.0,
                makeup: 2.0,
            },
            Effect::DynamicsProcessing {
                gate_db: -55.0,
                comp_db: -20.0,
                ratio: 3.0,
                ceiling_db: -0.5,
                makeup: 0.0,
            },
            Effect::TubeCompressor {
                threshold: -20.0,
                ratio: 3.0,
                attack_ms: 10.0,
                release_ms: 120.0,
                drive: 0.4,
                makeup: 2.0,
            },
            Effect::SpeechLeveler {
                target_db: -20.0,
                max_gain_db: 12.0,
                gate_db: -50.0,
                speed: 0.4,
            },
            Effect::ChannelMixer {
                ll: 100.0,
                lr: 0.0,
                rl: 0.0,
                rr: 100.0,
            },
            Effect::GraphicEq {
                gains: vec![0.0; 10],
                master_db: 0.0,
            },
            Effect::NotchFilter {
                freqs: vec![1000.0],
                depth_db: -30.0,
                q: 12.0,
            },
            Effect::ScientificFilter {
                kind: 0,
                order: 6,
                f1: 8000.0,
                f2: 12000.0,
                gain_db: 0.0,
            },
            Effect::FftFilter {
                points: vec![(20.0, 0.0), (500.0, 0.0), (5000.0, 0.0), (20000.0, 0.0)],
            },
            Effect::StudioReverb {
                full: false,
                decay: 0.6,
                predelay_ms: 20.0,
                damping: 0.5,
                width: 1.0,
                early: 0.4,
                dry: 0.8,
                wet: 0.3,
            },
            Effect::StudioReverb {
                full: true,
                decay: 0.75,
                predelay_ms: 35.0,
                damping: 0.45,
                width: 1.0,
                early: 0.8,
                dry: 0.75,
                wet: 0.35,
            },
            Effect::ConvolutionReverb { kind: 1, mix: 0.3 },
            Effect::GuitarSuite {
                comp: 0.5,
                drive: 0.6,
                tone_hz: 3500.0,
                cab_hz: 5000.0,
                mix: 1.0,
            },
            Effect::Mastering {
                low_db: 1.5,
                mid_db: 0.0,
                high_db: 1.5,
                exciter: 0.3,
                width: 1.1,
                maximize_db: 4.0,
            },
            Effect::VocalEnhancer { mode: 0 },
            Effect::CenterChannel {
                extract: false,
                level_db: -40.0,
                lo_hz: 120.0,
                hi_hz: 8000.0,
            },
            Effect::PhaseShifter {
                left_deg: 0.0,
                right_deg: 0.0,
                freq: 1000.0,
                points: vec![(20.0, 0.0), (20000.0, 0.0)],
                log: true,
                range360: false,
                channel: 0,
                fft: 4096,
            },
            Effect::SpectralRepair {
                mode: 0,
                amount: 0.8,
                reduce_db: 18.0,
                cutoff_hz: 0.0,
            },
            Effect::SpectralRepair {
                mode: 1,
                amount: 0.6,
                reduce_db: 12.0,
                cutoff_hz: 0.0,
            },
            Effect::SpectralRepair {
                mode: 2,
                amount: 0.8,
                reduce_db: 18.0,
                cutoff_hz: 4000.0,
            },
            Effect::SpectralRepair {
                mode: 3,
                amount: 0.7,
                reduce_db: 12.0,
                cutoff_hz: 0.0,
            },
            Effect::ClickRemover { sensitivity: 0.5 },
            Effect::Dynamics {
                gate_db: -60.0,
                comp_db: -18.0,
                ratio: 3.0,
                limit_db: -0.5,
                makeup: 0.0,
            },
            Effect::LoudnessMeter {
                radar: false,
                target: -23.0,
            },
            Effect::LoudnessMeter {
                radar: true,
                target: -23.0,
            },
            Effect::SurroundReverb {
                decay: 0.6,
                predelay_ms: 25.0,
                damping: 0.5,
                center: 0.5,
                dry: 0.8,
                wet: 0.35,
            },
            Effect::AutoPitch {
                scale: 1,
                key: 3,
                attack: 7.0,
                sensitivity: 66.0,
                ref_channel: 0,
                fft: 4096,
                a4: 440.0,
            },
            Effect::PhaseCorrection { max_ms: 5.0 },
        ]
    }

    /// Draw the parameter controls. Returns true if something changed.
    pub fn ui(&mut self, ui: &mut egui::Ui, rate: f32) -> bool {
        let mut ch = false;
        match self {
            Effect::Amplify { gain_db } => {
                let gain = *gain_db;
                let ticks = crate::fx_ui::db_ticks(-40.0, 24.0, 8.0);
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    -40.0,
                    24.0,
                    -40.0,
                    24.0,
                    |_| gain,
                    &ticks,
                    &ticks,
                    &[],
                    true,
                );
                // the knob, and the precise slider under it (beside it, the slider ran past the
                // window's edge and its value box was cut off)
                ch |= crate::fx_ui::bank(ui, "Gain", |ui| {
                    ui.vertical(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Gain",
                            &mut *gain_db,
                            -40.0,
                            24.0,
                            " dB",
                            false,
                            0.0,
                        );
                        crate::fx_ui::note(ui, "Level change");
                        b |= slider(ui, "Precise", &mut *gain_db, -40.0..=24.0, " dB", false);
                        b
                    })
                });
            }
            Effect::ParametricEq { bands, master_db } => {
                ch |= crate::equi::parametric(ui, bands, master_db, rate);
            }
            Effect::Filter {
                kind,
                freq,
                q,
                gain_db,
            } => {
                let biquad = Biquad::new(*kind, rate, *freq, *q, *gain_db);
                crate::equi::response_view(ui, &[biquad], rate, 24.0, 0.0);
                ui.horizontal(|ui| {
                    crate::fx_ui::label(ui, "Type");
                    let mut __entries = Vec::new();

                        for k in FilterKind::ALL {
                            __entries.push(craft_ui::contract::Entry::new(k, (k.name()).to_string()));
                        }
                    ch |= crate::fx_ui::pick(ui, "Type", kind, __entries);
                });
                let uses_gain = kind.uses_gain();
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Frequency",
                            &mut *freq,
                            20.0,
                            20000.0,
                            " Hz",
                            true,
                            100.0,
                        );
                        b |= crate::fx_ui::knob(ui, "Q", &mut *q, 0.1, 20.0, "", true, 0.707);
                        if uses_gain {
                            b |= crate::fx_ui::knob(
                                ui,
                                "Gain",
                                &mut *gain_db,
                                -30.0,
                                30.0,
                                " dB",
                                false,
                                0.0,
                            );
                        }
                        b
                    })
                });
            }
            Effect::Compressor {
                threshold,
                ratio,
                attack_ms,
                release_ms,
                makeup,
            } => {
                let (th, rt) = (*threshold, (*ratio).max(1.0));
                let ticks = crate::fx_ui::db_ticks(-60.0, 0.0, 12.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -60.0,
                    0.0,
                    -60.0,
                    0.0,
                    |x| if x > th { th + (x - th) / rt } else { x },
                    &ticks,
                    &ticks,
                    &[(
                        th,
                        "Threshold".into(),
                        egui::Color32::from_rgb(230, 180, 70),
                    )],
                    true,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Threshold",
                            &mut *threshold,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -20.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Ratio",
                            &mut *ratio,
                            1.0,
                            30.0,
                            ":1",
                            true,
                            4.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Attack",
                            &mut *attack_ms,
                            0.1,
                            200.0,
                            " ms",
                            true,
                            10.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Release",
                            &mut *release_ms,
                            5.0,
                            2000.0,
                            " ms",
                            true,
                            100.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Output Gain",
                        &mut *makeup,
                        -20.0,
                        30.0,
                        " dB",
                        false,
                        0.0,
                    )
                });
            }
            Effect::HardLimiter {
                ceiling_db,
                input_boost,
                release_ms,
            } => {
                let ceil = *ceiling_db;
                let ticks = crate::fx_ui::db_ticks(-48.0, 0.0, 12.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -48.0,
                    0.0,
                    -48.0,
                    0.0,
                    |x| x.min(ceil),
                    &ticks,
                    &ticks,
                    &[(
                        ceil,
                        "Ceiling".into(),
                        egui::Color32::from_rgb(230, 180, 70),
                    )],
                    true,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Maximum Amplitude",
                            &mut *ceiling_db,
                            -24.0,
                            0.0,
                            " dB",
                            false,
                            -0.3,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Input Boost",
                            &mut *input_boost,
                            0.0,
                            24.0,
                            " dB",
                            false,
                            0.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Release Time",
                            &mut *release_ms,
                            1.0,
                            500.0,
                            " ms",
                            true,
                            50.0,
                        );
                        b
                    })
                });
            }
            Effect::NoiseGate {
                threshold,
                attack_ms,
                release_ms,
                floor_db,
            } => {
                let (th, floor) = (*threshold, *floor_db);
                let ticks = crate::fx_ui::db_ticks(-90.0, 0.0, 15.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -90.0,
                    0.0,
                    -90.0,
                    0.0,
                    |x| {
                        if x < th {
                            floor.max(-90.0)
                        } else if x < th + 6.0 {
                            floor + (x - th) / 6.0 * (th + 6.0 - floor)
                        } else {
                            x
                        }
                    },
                    &ticks,
                    &ticks,
                    &[(
                        th,
                        "Threshold".into(),
                        egui::Color32::from_rgb(230, 180, 70),
                    )],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Threshold",
                            &mut *threshold,
                            -90.0,
                            0.0,
                            " dB",
                            false,
                            -45.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Attack",
                            &mut *attack_ms,
                            0.1,
                            100.0,
                            " ms",
                            true,
                            2.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Release",
                            &mut *release_ms,
                            5.0,
                            2000.0,
                            " ms",
                            true,
                            120.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Floor",
                            &mut *floor_db,
                            -90.0,
                            0.0,
                            " dB",
                            false,
                            -60.0,
                        );
                        b
                    })
                });
            }
            Effect::Delay {
                time_ms,
                feedback,
                mix,
            } => {
                let (tm, fb) = ((*time_ms).max(1.0), *feedback);
                let ticks = vec![
                    (0.0, "0".into()),
                    (250.0, "250".into()),
                    (500.0, "500".into()),
                    (750.0, "750".into()),
                    (1000.0, "1000 ms".into()),
                ];
                let yticks = vec![(0.0, "0".into()), (0.5, "0.5".into()), (1.0, "1".into())];
                let marks = vec![
                    (tm.min(1000.0), "1st".into(), crate::fx_ui::value_col()),
                    (
                        (tm * 2.0).min(1000.0),
                        "2nd".into(),
                        crate::theme::time_blue(),
                    ),
                ];
                crate::fx_ui::graph(
                    ui,
                    128.0,
                    0.0,
                    1000.0,
                    0.0,
                    1.0,
                    |x| {
                        let k = (x / tm).floor();
                        if k < 1.0 {
                            1.0
                        } else {
                            fb.clamp(0.0, 0.97).powf(k - 1.0)
                        }
                    },
                    &ticks,
                    &yticks,
                    &marks,
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Delay", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Delay Time",
                            &mut *time_ms,
                            1.0,
                            2000.0,
                            " ms",
                            true,
                            350.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Feedback",
                            &mut *feedback,
                            0.0,
                            0.95,
                            "",
                            false,
                            0.35,
                        );
                        b |= crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.35);
                        b
                    })
                });
            }
            Effect::Reverb {
                room,
                damping,
                width,
                mix,
            } => {
                let (sz, damp) = (*room, *damping);
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(0.0, "0".into()), (0.5, "0.5".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    128.0,
                    0.0,
                    1.0,
                    0.0,
                    1.0,
                    |x| (-x * (1.0 + sz * 7.0) * (1.0 + damp * 0.5)).exp(),
                    &ticks,
                    &yticks,
                    &[(0.04, "Early".into(), crate::theme::time_blue())],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Room Size",
                            &mut *room,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.6,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Damping",
                            &mut *damping,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.5,
                        );
                        b |= crate::fx_ui::knob(ui, "Width", &mut *width, 0.0, 1.0, "", false, 1.0);
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.25)
                });
            }
            Effect::Chorus {
                rate: r,
                depth_ms,
                mix,
            } => {
                let sp = *r;
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(-1.0, "-1".into()), (0.0, "0".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    0.0,
                    1.0,
                    -1.0,
                    1.0,
                    |x| (x * sp * std::f32::consts::TAU).sin(),
                    &ticks,
                    &yticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Modulation", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Speed", &mut *r, 0.05, 10.0, " Hz", true, 0.8);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Depth",
                            &mut *depth_ms,
                            0.5,
                            20.0,
                            " ms",
                            false,
                            6.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.5)
                });
            }
            Effect::Flanger {
                rate: r,
                depth_ms,
                feedback,
                mix,
            } => {
                let (sp, dep, fb) = (*r, *depth_ms, *feedback);
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(-1.0, "-1".into()), (0.0, "0".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    0.0,
                    1.0,
                    -1.0,
                    1.0,
                    |x| (x * sp * std::f32::consts::TAU).sin(),
                    &ticks,
                    &yticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Modulation", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Speed", &mut *r, 0.05, 10.0, " Hz", true, 0.25);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Depth",
                            &mut *depth_ms,
                            0.1,
                            10.0,
                            " ms",
                            false,
                            3.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Feedback",
                            &mut *feedback,
                            0.0,
                            0.95,
                            "",
                            false,
                            0.5,
                        );
                        let _ = (dep, fb);
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.5)
                });
            }
            Effect::Distortion { drive_db, mix } => {
                let drive = undb(*drive_db).max(0.01);
                let norm = drive.tanh().max(1e-3);
                let ticks = vec![
                    (-1.0, "-1".into()),
                    (-0.5, "-0.5".into()),
                    (0.0, "0".into()),
                    (0.5, "0.5".into()),
                    (1.0, "1".into()),
                ];
                crate::fx_ui::graph(
                    ui,
                    140.0,
                    -1.0,
                    1.0,
                    -1.0,
                    1.0,
                    |x| (drive * x).tanh() / norm,
                    &ticks,
                    &ticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    crate::fx_ui::knob(ui, "Drive", &mut *drive_db, 0.0, 40.0, " dB", false, 12.0)
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 1.0)
                });
            }
            Effect::DeHum { freq, harmonics, q } => {
                let bank = (1..=(*harmonics).clamp(1, DEHUM_MAX_HARMONICS))
                    .filter_map(|h| {
                        let f = *freq * h as f32;
                        (f > 10.0 && f < rate * 0.45)
                            .then(|| Biquad::new(FilterKind::Notch, rate, f, *q, 0.0))
                    })
                    .collect::<Vec<_>>();
                crate::equi::response_view(ui, &bank, rate, 48.0, 0.0);
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::choice(ui, "Mains frequency", freq, &[(50.0f32, "50 Hz"), (60.0, "60 Hz")]);
                        ui.add_space(10.0);
                        b |= crate::fx_ui::count_slider(ui, "Harmonics", harmonics, 1, 10, 1);
                        b |= crate::fx_ui::knob(ui, "Q", &mut *q, 5.0, 100.0, "", true, 30.0);
                        b
                    })
                });
            }
            Effect::StereoExpander { width } => {
                ch |= crate::fx_ui::bank(ui, "Stereo Image", |ui| {
                    crate::fx_ui::knob(ui, "Width", &mut *width, 0.0, 3.0, "x", false, 1.5)
                });
            }
            Effect::Plugin { id, params, .. } => {
                ch |= crate::plugins::params_ui(ui, id, params);
            }
            Effect::Imported { name, params } => {
                ui.colored_label(egui::Color32::from_rgb(235, 180, 80), format!("\u{201c}{name}\u{201d} came from an imported session. AudioCraft doesn't have this effect yet, so audio passes through unchanged. Its stored settings are kept and saved back."));
                egui::Grid::new(ui.next_auto_id())
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        for (k, v) in params.iter() {
                            crate::cw::label(ui, k);
                            crate::cw::label(ui, format!("{v:.4}"));
                            ui.end_row();
                        }
                    });
            }
            Effect::Phaser {
                stages,
                rate: r,
                depth,
                feedback,
                mix,
            } => {
                let sp = *r;
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(-1.0, "-1".into()), (0.0, "0".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    0.0,
                    1.0,
                    -1.0,
                    1.0,
                    |x| (x * sp * std::f32::consts::TAU).sin(),
                    &ticks,
                    &yticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::count_slider(ui, "Stages", stages, 2, 12, 2);
                        b |= crate::fx_ui::knob(ui, "Speed", &mut *r, 0.02, 8.0, " Hz", true, 0.4);
                        b |= crate::fx_ui::knob(ui, "Depth", &mut *depth, 0.0, 1.0, "", false, 0.8);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Feedback",
                            &mut *feedback,
                            -0.9,
                            0.9,
                            "",
                            false,
                            0.4,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.5)
                });
            }
            Effect::ChorusFlanger {
                flanger,
                rate: r,
                depth_ms,
                feedback,
                mix,
            } => {
                let sp = *r;
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(-1.0, "-1".into()), (0.0, "0".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    0.0,
                    1.0,
                    -1.0,
                    1.0,
                    |x| (x * sp * std::f32::consts::TAU).sin(),
                    &ticks,
                    &yticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Type", |ui| {
                    let mut b = crate::cw::radio_value(ui, flanger, false, "Chorus").changed();
                    b |= crate::cw::radio_value(ui, flanger, true, "Flanger").changed();
                    b
                });
                ch |= crate::fx_ui::bank(ui, "Modulation", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Speed", &mut *r, 0.02, 8.0, " Hz", true, 0.6);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Width",
                            &mut *depth_ms,
                            0.2,
                            20.0,
                            " ms",
                            false,
                            5.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Feedback",
                            &mut *feedback,
                            0.0,
                            0.95,
                            "",
                            false,
                            0.2,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.5)
                });
            }
            Effect::AnalogDelay {
                time_ms,
                feedback,
                drive,
                spread_ms,
                tone_hz,
                mix,
            } => {
                let (tm, fb) = ((*time_ms).max(1.0), *feedback);
                let ticks = crate::fx_ui::db_ticks(0.0, 1000.0, 250.0);
                let yticks = vec![(0.0, "0".into()), (0.5, "0.5".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    128.0,
                    0.0,
                    1000.0,
                    0.0,
                    1.0,
                    |x| {
                        let k = (x / tm).floor();
                        if k < 1.0 {
                            1.0
                        } else {
                            fb.clamp(0.0, 0.97).powf(k - 1.0)
                        }
                    },
                    &ticks,
                    &yticks,
                    &[(tm.min(1000.0), "Delay".into(), crate::fx_ui::value_col())],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Delay", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Delay",
                            &mut *time_ms,
                            1.0,
                            4000.0,
                            " ms",
                            true,
                            300.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Feedback",
                            &mut *feedback,
                            0.0,
                            0.97,
                            "",
                            false,
                            0.45,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Spread",
                            &mut *spread_ms,
                            0.0,
                            100.0,
                            " ms",
                            false,
                            15.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Tape Character", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Trash", &mut *drive, 0.0, 1.0, "", false, 0.4);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Tone",
                            &mut *tone_hz,
                            300.0,
                            16000.0,
                            " Hz",
                            true,
                            3500.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.35)
                });
            }
            Effect::Echo {
                left_ms,
                right_ms,
                feedback,
                tone_hz,
                mix,
            } => {
                let (lt, rt) = ((*left_ms).max(1.0), (*right_ms).max(1.0));
                let ticks = crate::fx_ui::db_ticks(0.0, 1000.0, 250.0);
                let yticks = vec![(0.0, "0".into()), (0.5, "0.5".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    128.0,
                    0.0,
                    1000.0,
                    0.0,
                    1.0,
                    |x| {
                        let a: f32 = if x < lt { 1.0 } else { 0.0 };
                        let b: f32 = if x < rt { 0.7 } else { 0.0 };
                        a.max(b * (*feedback).clamp(0.0, 0.95))
                    },
                    &ticks,
                    &yticks,
                    &[
                        (lt.min(1000.0), "L".into(), crate::fx_ui::value_col()),
                        (rt.min(1000.0), "R".into(), crate::theme::time_blue()),
                    ],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Echoes", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Left Delay",
                            &mut *left_ms,
                            1.0,
                            5000.0,
                            " ms",
                            true,
                            250.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Right Delay",
                            &mut *right_ms,
                            1.0,
                            5000.0,
                            " ms",
                            true,
                            375.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Feedback",
                            &mut *feedback,
                            0.0,
                            0.95,
                            "",
                            false,
                            0.5,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Tone", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Echo Tone",
                            &mut *tone_hz,
                            300.0,
                            16000.0,
                            " Hz",
                            true,
                            6000.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Echo Level",
                            &mut *mix,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.35,
                        );
                        b
                    })
                });
            }
            Effect::DeEsser {
                freq,
                threshold,
                reduction,
            } => {
                let fc = *freq;
                let ticks = crate::fx_ui::db_ticks(0.0, 16000.0, 4000.0);
                let yticks = crate::fx_ui::db_ticks(-40.0, 0.0, 10.0);
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    0.0,
                    16000.0,
                    -40.0,
                    0.0,
                    |x| -24.0 * (-(x - fc).powi(2) / (2.0 * 2500.0f32.powi(2))).exp(),
                    &ticks,
                    &yticks,
                    &[(fc, "Sibilance".into(), crate::theme::time_blue())],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Center Frequency",
                            &mut *freq,
                            2000.0,
                            16000.0,
                            " Hz",
                            true,
                            6500.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Threshold",
                            &mut *threshold,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -30.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Max Reduction",
                            &mut *reduction,
                            0.0,
                            40.0,
                            " dB",
                            false,
                            10.0,
                        );
                        b
                    })
                });
            }
            Effect::Multiband {
                x1,
                x2,
                thr_low,
                thr_mid,
                thr_high,
                ratio,
                makeup,
            } => {
                let (t1, t2, t3, rt) = (*thr_low, *thr_mid, *thr_high, (*ratio).max(1.0));
                let ticks = crate::fx_ui::db_ticks(-60.0, 0.0, 12.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -60.0,
                    0.0,
                    -60.0,
                    0.0,
                    |x| {
                        let th = if x < 250.0 {
                            t1
                        } else if x < 4000.0 {
                            t2
                        } else {
                            t3
                        };
                        if x > th { th + (x - th) / rt } else { x }
                    },
                    &ticks,
                    &ticks,
                    &[
                        (t1, "Low".into(), crate::theme::time_blue()),
                        (t2, "Mid".into(), crate::fx_ui::value_col()),
                        (t3, "High".into(), egui::Color32::from_rgb(230, 180, 70)),
                    ],
                    true,
                );
                ch |= crate::fx_ui::bank(ui, "Crossovers", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Low / Mid",
                            &mut *x1,
                            40.0,
                            2000.0,
                            " Hz",
                            true,
                            200.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Mid / High",
                            &mut *x2,
                            500.0,
                            16000.0,
                            " Hz",
                            true,
                            3000.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Thresholds", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Low",
                            &mut *thr_low,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -18.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Mid",
                            &mut *thr_mid,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -18.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "High",
                            &mut *thr_high,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -18.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Ratio",
                            &mut *ratio,
                            1.0,
                            20.0,
                            ":1",
                            true,
                            3.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Output Gain",
                        &mut *makeup,
                        -12.0,
                        24.0,
                        " dB",
                        false,
                        2.0,
                    )
                });
            }
            Effect::DynamicsProcessing {
                gate_db,
                comp_db,
                ratio,
                ceiling_db,
                makeup,
            } => {
                let (g, c, lim, rt) = (*gate_db, *comp_db, *ceiling_db, (*ratio).max(1.0));
                let ticks = crate::fx_ui::db_ticks(-90.0, 0.0, 15.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -90.0,
                    0.0,
                    -90.0,
                    0.0,
                    |x| {
                        let v = if x < g {
                            -90.0
                        } else if x > c {
                            c + (x - c) / rt
                        } else {
                            x
                        };
                        v.min(lim)
                    },
                    &ticks,
                    &ticks,
                    &[
                        (g, "Gate".into(), crate::theme::time_blue()),
                        (c, "Comp".into(), crate::fx_ui::value_col()),
                        (lim, "Limit".into(), egui::Color32::from_rgb(230, 180, 70)),
                    ],
                    true,
                );
                ch |= crate::fx_ui::bank(ui, "Dynamics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Expander Below",
                            &mut *gate_db,
                            -90.0,
                            -10.0,
                            " dB",
                            false,
                            -55.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Compress Above",
                            &mut *comp_db,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -20.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Ratio",
                            &mut *ratio,
                            1.0,
                            20.0,
                            ":1",
                            true,
                            3.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Limit At",
                            &mut *ceiling_db,
                            -24.0,
                            0.0,
                            " dB",
                            false,
                            -0.5,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Make-up Gain",
                        &mut *makeup,
                        -12.0,
                        24.0,
                        " dB",
                        false,
                        0.0,
                    )
                });
            }
            Effect::TubeCompressor {
                threshold,
                ratio,
                attack_ms,
                release_ms,
                drive,
                makeup,
            } => {
                let (th, rt) = (*threshold, (*ratio).max(1.0));
                let ticks = crate::fx_ui::db_ticks(-60.0, 0.0, 12.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -60.0,
                    0.0,
                    -60.0,
                    0.0,
                    |x| if x > th { th + (x - th) / rt } else { x },
                    &ticks,
                    &ticks,
                    &[(
                        th,
                        "Threshold".into(),
                        egui::Color32::from_rgb(230, 180, 70),
                    )],
                    true,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Threshold",
                            &mut *threshold,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -20.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Ratio",
                            &mut *ratio,
                            1.0,
                            30.0,
                            ":1",
                            true,
                            3.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Attack",
                            &mut *attack_ms,
                            0.1,
                            200.0,
                            " ms",
                            true,
                            10.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Release",
                            &mut *release_ms,
                            5.0,
                            2000.0,
                            " ms",
                            true,
                            120.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Tube", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Drive", &mut *drive, 0.0, 1.0, "", false, 0.4);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Output Gain",
                            &mut *makeup,
                            -12.0,
                            24.0,
                            " dB",
                            false,
                            2.0,
                        );
                        b
                    })
                });
            }
            Effect::SpeechLeveler {
                target_db,
                max_gain_db,
                gate_db,
                speed,
            } => {
                let (target, gate) = (*target_db, *gate_db);
                let ticks = crate::fx_ui::db_ticks(-60.0, 0.0, 12.0);
                crate::fx_ui::graph(
                    ui,
                    120.0,
                    -60.0,
                    0.0,
                    -60.0,
                    0.0,
                    |x| {
                        if x < gate {
                            x
                        } else {
                            leveler_curve(x, target, *max_gain_db)
                        }
                    },
                    &ticks,
                    &ticks,
                    &[
                        (gate, "Gate".into(), crate::theme::time_blue()),
                        (target, "Target".into(), crate::fx_ui::value_col()),
                    ],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Leveling", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Target Level",
                            &mut *target_db,
                            -40.0,
                            -6.0,
                            " dB",
                            false,
                            -20.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Max Gain",
                            &mut *max_gain_db,
                            0.0,
                            30.0,
                            " dB",
                            false,
                            12.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Noise Gate",
                            &mut *gate_db,
                            -80.0,
                            -20.0,
                            " dB",
                            false,
                            -50.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Response",
                            &mut *speed,
                            0.05,
                            1.0,
                            "",
                            false,
                            0.4,
                        );
                        b
                    })
                });
            }
            Effect::ChannelMixer { ll, lr, rl, rr } => {
                ch |= crate::fx_ui::bank(ui, "New Left Channel", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "from Left",
                            &mut *ll,
                            -100.0,
                            100.0,
                            " %",
                            false,
                            100.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "from Right",
                            &mut *lr,
                            -100.0,
                            100.0,
                            " %",
                            false,
                            0.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "New Right Channel", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "from Left",
                            &mut *rl,
                            -100.0,
                            100.0,
                            " %",
                            false,
                            0.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "from Right",
                            &mut *rr,
                            -100.0,
                            100.0,
                            " %",
                            false,
                            100.0,
                        );
                        b
                    })
                });
            }
            Effect::GraphicEq { gains, master_db } => {
                {
                    let bank = crate::fx2::graphic_bank(rate, gains, *master_db);
                    let (f, g) = bank.parts();
                    crate::equi::response_view(ui, f, rate, 24.0, g);
                }
                ui.horizontal(|ui| {
                    for n in [10usize, 20, 30] {
                        if crate::cw::selectable(ui, gains.len() == n, format!("{n} Bands"))
                            .clicked()
                            && gains.len() != n
                        {
                            *gains = vec![0.0; n];
                            ch = true;
                        }
                    }
                    if craft_ui::buttons::Button::new("Flat").show(ui).clicked() {
                        gains.iter_mut().for_each(|g| *g = 0.0);
                        ch = true;
                    }
                });
                let freqs = crate::fx2::graphic_freqs(gains.len());
                egui::ScrollArea::horizontal()
                    .id_salt(ui.next_auto_id())
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (g, f) in gains.iter_mut().zip(freqs.iter()) {
                                ui.vertical(|ui| {
                                    // a craft vertical slider (ISSUES.md #325); double-click: flat
                                    ch |= crate::cw::vslider(ui, g, -20.0..=20.0, 0.0, 0.0, ui.spacing().slider_width.max(120.0)).changed();
                                    let l = if *f >= 1000.0 {
                                        format!("{:.0}k", f / 1000.0)
                                    } else {
                                        format!("{f:.0}")
                                    };
                                    crate::cw::text_as(ui, l, crate::cw::Look::new().caption());
                                    crate::cw::text_as(ui, format!("{:+.0}", g), crate::cw::Look::new().caption().tone(craft_theme::variant::Tone::Accent));
                                });
                            }
                        });
                    });
                ch |= slider(ui, "Range Gain", master_db, -20.0..=20.0, " dB", false);
            }
            Effect::NotchFilter { freqs, depth_db, q } => {
                {
                    let f: Vec<Biquad> = freqs
                        .iter()
                        .filter(|f| **f > 10.0 && **f < rate * 0.45)
                        .map(|f| Biquad::new(FilterKind::Peak, rate, *f, *q, depth_db.min(0.0)))
                        .collect();
                    crate::equi::response_view(ui, &f, rate, 48.0, 0.0);
                }
                let mut remove = None;
                for (i, f) in freqs.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let sp = *f * 0.01;
                        let _ = sp;
                        ch |= crate::fx_ui::number(ui, "Notch frequency", f, 20.0, 20000.0, 1.0, "Hz");
                        if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("close"))
                            .label("Remove notch")
                            .tooltip("Remove this notch")
                            .show(ui)
                            .clicked()
                        {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    freqs.remove(i);
                    ch = true;
                }
                if freqs.len() < 6 && craft_ui::buttons::Button::new("Add Notch").show(ui).clicked() {
                    freqs.push(
                        freqs
                            .last()
                            .map(|f| (f * 2.0).min(18000.0))
                            .unwrap_or(1000.0),
                    );
                    ch = true;
                }
                ch |= slider(ui, "Notch Depth", depth_db, -60.0..=0.0, " dB", false);
                ch |= slider(ui, "Narrowness (Q)", q, 1.0..=60.0, "", true);
            }
            Effect::ScientificFilter {
                kind,
                order,
                f1,
                f2,
                gain_db,
            } => {
                {
                    let bank = crate::fx2::scientific_bank(rate, *kind, *order, *f1, *f2, *gain_db);
                    let (f, g) = bank.parts();
                    crate::equi::response_view(ui, f, rate, 48.0, g);
                }
                ch |= crate::fx_ui::choice(ui, "Filter type", kind, &[(0u8, "Low Pass"), (1, "High Pass"), (2, "Band Pass"), (3, "Band Stop")]);
                ch |= crate::fx_ui::count_slider(ui, "Order (Butterworth)", order, 2, 16, 2);
                ch |= slider(
                    ui,
                    if *kind >= 2 { "Low Cutoff" } else { "Cutoff" },
                    f1,
                    20.0..=20000.0,
                    " Hz",
                    true,
                );
                if *kind >= 2 {
                    ch |= slider(ui, "High Cutoff", f2, 20.0..=20000.0, " Hz", true);
                }
                ch |= slider(ui, "Gain", gain_db, -24.0..=24.0, " dB", false);
            }
            Effect::FftFilter { points } => {
                crate::fx_ui::note(ui, "Drag the points; double-click the curve to add one, double-click a point to remove it.");
                ch |= curve_editor(ui, points, (20.0, 20000.0), (-60.0, 20.0), true);
            }
            Effect::Dynamics {
                gate_db,
                comp_db,
                ratio,
                limit_db,
                makeup,
            } => {
                let (g, c, lim, rt) = (*gate_db, *comp_db, *limit_db, (*ratio).max(1.0));
                let ticks = crate::fx_ui::db_ticks(-80.0, 0.0, 10.0);
                crate::fx_ui::graph(
                    ui,
                    132.0,
                    -80.0,
                    0.0,
                    -80.0,
                    0.0,
                    |x| {
                        let v = if x < g {
                            -80.0
                        } else if x > c {
                            c + (x - c) / rt
                        } else {
                            x
                        };
                        v.min(lim)
                    },
                    &ticks,
                    &ticks,
                    &[
                        (g, "Gate".into(), crate::theme::time_blue()),
                        (c, "Comp".into(), crate::fx_ui::value_col()),
                        (lim, "Limit".into(), egui::Color32::from_rgb(230, 180, 70)),
                    ],
                    true,
                );
                ch |= crate::fx_ui::bank(ui, "AutoGate", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Threshold",
                        &mut *gate_db,
                        -80.0,
                        0.0,
                        " dB",
                        false,
                        -60.0,
                    )
                });
                ch |= crate::fx_ui::bank(ui, "Compressor", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Threshold",
                            &mut *comp_db,
                            -60.0,
                            0.0,
                            " dB",
                            false,
                            -18.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Ratio",
                            &mut *ratio,
                            1.0,
                            30.0,
                            ":1",
                            true,
                            3.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Limiter", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Threshold",
                        &mut *limit_db,
                        -30.0,
                        0.0,
                        " dB",
                        false,
                        -0.5,
                    )
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Make-up Gain",
                        &mut *makeup,
                        0.0,
                        24.0,
                        " dB",
                        false,
                        0.0,
                    )
                });
            }
            Effect::LoudnessMeter { radar, target } => {
                let (m, s, i, pk) = crate::fx3::loudness_readings();
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
                ch |= slider(ui, "Target Loudness", target, -36.0..=-6.0, " LUFS", false);
                if *radar {
                    // the radar: short-term loudness as a ring around the target
                    let (r, p) = ui.allocate_painter(
                        egui::vec2(ui.available_width().min(320.0), 220.0),
                        egui::Sense::hover(),
                    );
                    let c = r.rect.center();
                    let rad = r.rect.height().min(r.rect.width()) * 0.45;
                    p.circle_filled(c, rad, egui::Color32::from_rgb(16, 22, 30));
                    for k in 1..=6 {
                        p.circle_stroke(
                            c,
                            rad * k as f32 / 6.0,
                            egui::Stroke::new(1.0, crate::theme::gray(50)),
                        );
                    }
                    let lvl = |v: f32| ((v - (*target - 30.0)) / 40.0).clamp(0.0, 1.0) * rad;
                    p.circle_stroke(
                        c,
                        lvl(*target),
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(80, 200, 120)),
                    );
                    p.circle_filled(
                        c,
                        lvl(s),
                        egui::Color32::from_rgba_unmultiplied(80, 160, 255, 70),
                    );
                    p.circle_stroke(
                        c,
                        lvl(m),
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(230, 200, 80)),
                    );
                    p.text(
                        c,
                        egui::Align2::CENTER_CENTER,
                        format!("{i:.1} LUFS"),
                        egui::FontId::proportional(18.0),
                        egui::Color32::WHITE,
                    );
                } else {
                    for (n, v) in [
                        ("Momentary", m),
                        ("Short-term", s),
                        ("Integrated", i),
                        // the sample peak (not oversampled): named for what it is (REVIEW item 255)
                        ("Sample Peak", pk),
                    ] {
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(110.0, 18.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_width(110.0);
                                    crate::cw::text_as(ui, n, crate::cw::Look::new().muted())
                                },
                            );
                            let (r, _) = ui
                                .allocate_exact_size(egui::vec2(200.0, 12.0), egui::Sense::hover());
                            ui.painter().rect_filled(r, 0.0, crate::theme::gray(25));
                            let f = ((v + 60.0) / 60.0).clamp(0.0, 1.0);
                            let col = if v > *target + 1.0 {
                                egui::Color32::from_rgb(230, 80, 60)
                            } else {
                                egui::Color32::from_rgb(80, 200, 120)
                            };
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    r.min,
                                    egui::vec2(r.width() * f, r.height()),
                                ),
                                0.0,
                                col,
                            );
                            let tx =
                                r.left() + ((*target + 60.0) / 60.0).clamp(0.0, 1.0) * r.width();
                            ui.painter().line_segment(
                                [
                                    egui::pos2(tx, r.top() - 2.0),
                                    egui::pos2(tx, r.bottom() + 2.0),
                                ],
                                egui::Stroke::new(1.0, egui::Color32::WHITE),
                            );
                            crate::cw::text_as(ui, if v <= -99.0 {
                                    "--".to_string()
                                } else {
                                    format!("{v:.1}")
                                }, crate::cw::Look::new().tone(craft_theme::variant::Tone::Accent));
                        });
                    }
                }
                crate::fx_ui::note(ui, 
                        "Readings come from the audio playing through this effect.",
                    );
            }
            Effect::SurroundReverb {
                decay,
                predelay_ms,
                damping,
                center,
                dry,
                wet,
            } => {
                let (dec, damp) = (*decay, *damping);
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(0.0, "0".into()), (0.5, "0.5".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    128.0,
                    0.0,
                    1.0,
                    0.0,
                    1.0,
                    |x| (-x * (1.0 + dec * 7.0) * (1.0 + damp * 0.5)).exp(),
                    &ticks,
                    &yticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Decay", &mut *decay, 0.0, 1.0, "", false, 0.6);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Pre-delay",
                            &mut *predelay_ms,
                            0.0,
                            200.0,
                            " ms",
                            false,
                            25.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "High Frequency Cut",
                            &mut *damping,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.5,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Center",
                            &mut *center,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.5,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Dry", &mut *dry, 0.0, 1.0, "", false, 0.8);
                        b |= crate::fx_ui::knob(ui, "Wet", &mut *wet, 0.0, 1.0, "", false, 0.35);
                        b
                    })
                });
            }
            Effect::AutoPitch {
                scale,
                key,
                attack,
                sensitivity,
                ref_channel,
                fft,
                a4,
            } => {
                const KEYS: [&str; 12] = [
                    "C", "C#/Db", "D", "D#/Eb", "E", "F", "F#/Gb", "G", "G#/Ab", "A", "A#/Bb", "B",
                ];
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        egui::Grid::new("autopitch")
                            .num_columns(2)
                            .spacing([10.0, 8.0])
                            .show(ui, |ui| {
                                let lab = |ui: &mut egui::Ui, t: &str| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            crate::cw::text_as(ui, t, crate::cw::Look::new().muted())
                                        },
                                    );
                                };
                                lab(ui, "Scale:");
                                {
                        let mut __entries = Vec::new();

                                        for (i, n) in
                                            ["Major", "Minor", "Chromatic"].iter().enumerate()
                                        {
                                            __entries.push(craft_ui::contract::Entry::new(i as u8, (*n).to_string()));
                                        }
                        ch |= crate::fx_ui::pick(ui, "ap_scale", scale, __entries);
                    }
                                ui.end_row();
                                lab(ui, "Key:");
                                {
                        let mut __entries = Vec::new();

                                        for (i, n) in KEYS.iter().enumerate() {
                                            __entries.push(craft_ui::contract::Entry::new(i as u8, (*n).to_string()));
                                        }
                        ch |= crate::fx_ui::pick(ui, "ap_key", key, __entries);
                    }
                                ui.end_row();
                                lab(ui, "Attack:");
                                ch |= scale_slider(
                                    ui,
                                    attack,
                                    1.0..=10.0,
                                    &[
                                        (1.0, "Slow"),
                                        (2.0, "2"),
                                        (4.0, "4"),
                                        (6.0, "6"),
                                        (8.0, "8"),
                                        (10.0, "Fast"),
                                    ],
                                    "",
                                    0,
                                );
                                ui.end_row();
                                lab(ui, "Sensitivity:");
                                ch |= scale_slider(
                                    ui,
                                    sensitivity,
                                    0.0..=200.0,
                                    &[(50.0, "50"), (100.0, "100"), (150.0, "150"), (200.0, "200")],
                                    "",
                                    0,
                                );
                                ui.end_row();
                                lab(ui, "Reference Channel:");
                                {
                        let mut __entries = Vec::new();

                                        for (i, n) in ["Left", "Right", "Both"].iter().enumerate() {
                                            __entries.push(craft_ui::contract::Entry::new(i as u8, (*n).to_string()));
                                        }
                        ch |= crate::fx_ui::pick(ui, "ap_ref", ref_channel, __entries);
                    }
                                ui.end_row();
                                lab(ui, "FFT Size:");
                                {
                        let mut __entries = Vec::new();

                                        for n in [1024u32, 2048, 4096, 8192] {
                                            __entries.push(craft_ui::contract::Entry::new(n, (format!("{n}")).to_string()));
                                        }
                        ch |= crate::fx_ui::pick(ui, "ap_fft", fft, __entries);
                    }
                                ui.end_row();
                                lab(ui, "Calibration A4:");
                                ch |= crate::fx_ui::number(ui, "Calibration A4", a4, 410.0, 470.0, 0.1, "Hz");
                                ui.end_row();
                            });
                    });
                    ui.add_space(30.0);
                    // correction meter, -100..+100 cents
                    ui.vertical(|ui| {
                        let cents = crate::fx3::pitch_correction_cents();
                        ui.ctx()
                            .request_repaint_after(std::time::Duration::from_millis(100));
                        crate::cw::text_as(ui, format!("Correction: {cents:.1} cents"), crate::cw::Look::new().muted());
                        let (r, _) =
                            ui.allocate_exact_size(egui::vec2(70.0, 210.0), egui::Sense::hover());
                        let bar = egui::Rect::from_min_max(
                            egui::pos2(r.left() + 40.0, r.top() + 4.0),
                            egui::pos2(r.left() + 62.0, r.bottom() - 4.0),
                        );
                        let p = ui.painter();
                        p.rect_filled(bar, 0.0, crate::theme::gray(40));
                        for k in [-100.0f32, -50.0, 0.0, 50.0, 100.0] {
                            let y = bar.center().y - k / 100.0 * bar.height() * 0.5;
                            p.text(
                                egui::pos2(bar.left() - 6.0, y),
                                egui::Align2::RIGHT_CENTER,
                                format!("{k:.0}"),
                                egui::FontId::proportional(10.0),
                                crate::theme::text_dim(),
                            );
                            p.line_segment(
                                [egui::pos2(bar.right(), y), egui::pos2(bar.right() + 4.0, y)],
                                egui::Stroke::new(1.0, crate::theme::text_dim()),
                            );
                        }
                        let y = bar.center().y
                            - cents.clamp(-100.0, 100.0) / 100.0 * bar.height() * 0.5;
                        p.line_segment(
                            [egui::pos2(bar.left(), y), egui::pos2(bar.right(), y)],
                            egui::Stroke::new(2.0, egui::Color32::from_rgb(230, 50, 40)),
                        );
                    });
                });
            }
            Effect::PhaseCorrection { max_ms } => {
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Maximum Shift",
                        &mut *max_ms,
                        0.1,
                        20.0,
                        " ms",
                        false,
                        5.0,
                    )
                });
                crate::fx_ui::note(ui, 
                        "Finds how far one channel lags the other and lines them up.",
                    );
            }
            Effect::StudioReverb {
                full,
                decay,
                predelay_ms,
                damping,
                width,
                early,
                dry,
                wet,
            } => {
                let _ = full;
                let (dec, pre, damping_v) = (*decay, *predelay_ms, *damping);
                let ticks = vec![
                    (0.0, "0".into()),
                    (0.25, "0.25".into()),
                    (0.5, "0.5".into()),
                    (0.75, "0.75".into()),
                    (1.0, "1 s".into()),
                ];
                let yticks = vec![(0.0, "0".into()), (0.5, "0.5".into()), (1.0, "1".into())];
                crate::fx_ui::graph(
                    ui,
                    128.0,
                    0.0,
                    1.0,
                    0.0,
                    1.0,
                    |x| (-x * (1.0 + dec * 7.0) * (1.0 + damping_v * 0.5)).exp(),
                    &ticks,
                    &yticks,
                    &[(pre / 200.0, "Pre-delay".into(), crate::theme::time_blue())],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Characteristics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Decay", &mut *decay, 0.0, 1.0, "", false, 0.6);
                        b |= crate::fx_ui::knob(
                            ui,
                            "Pre-delay",
                            &mut *predelay_ms,
                            0.0,
                            200.0,
                            " ms",
                            false,
                            20.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Early Reflections",
                            &mut *early,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.4,
                        );
                        b |= crate::fx_ui::knob(ui, "Width", &mut *width, 0.0, 1.0, "", false, 1.0);
                        b |= crate::fx_ui::knob(
                            ui,
                            "High Frequency Cut",
                            &mut *damping,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.5,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    ui.horizontal(|ui| {
                        let mut b =
                            crate::fx_ui::knob(ui, "Dry", &mut *dry, 0.0, 1.0, "", false, 0.8);
                        b |= crate::fx_ui::knob(ui, "Wet", &mut *wet, 0.0, 1.0, "", false, 0.3);
                        b
                    })
                });
            }
            Effect::ConvolutionReverb { kind, mix } => {
                ch |= crate::fx_ui::bank(ui, "Impulse", |ui| {
                    let mut b = {
                        let mut __entries = Vec::new();

                            
                            for (k, n) in [
                                "Small Room",
                                "Medium Hall",
                                "Large Hall",
                                "Plate",
                                "Cathedral",
                            ]
                            .iter()
                            .enumerate()
                            {
                                __entries.push(craft_ui::contract::Entry::new(k as u8, (*n).to_string()));
                            }
                            
                        crate::fx_ui::pick(ui, "conv_ir", kind, __entries)
                    };
                    ui.add_space(12.0);
                    b |= crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 0.3);
                    b
                });
                crate::fx_ui::note(ui, 
                        "Adds about 85 ms of delay while playing live; processing is exact.",
                    );
            }
            Effect::GuitarSuite {
                comp,
                drive,
                tone_hz,
                cab_hz,
                mix,
            } => {
                let d = *drive;
                let ticks = vec![
                    (-1.0, "-1".into()),
                    (-0.5, "-0.5".into()),
                    (0.0, "0".into()),
                    (0.5, "0.5".into()),
                    (1.0, "1".into()),
                ];
                let norm = (d + 0.01).tanh().max(1e-3);
                crate::fx_ui::graph(
                    ui,
                    140.0,
                    -1.0,
                    1.0,
                    -1.0,
                    1.0,
                    |x| ((d + 0.01) * x).tanh() / norm,
                    &ticks,
                    &ticks,
                    &[],
                    false,
                );
                ch |= crate::fx_ui::bank(ui, "Amplifier", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Compressor",
                            &mut *comp,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.5,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Distortion",
                            &mut *drive,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.6,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Tone",
                            &mut *tone_hz,
                            300.0,
                            8000.0,
                            " Hz",
                            true,
                            3500.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Cabinet",
                            &mut *cab_hz,
                            1500.0,
                            12000.0,
                            " Hz",
                            true,
                            5000.0,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Output Level", |ui| {
                    crate::fx_ui::knob(ui, "Mix", &mut *mix, 0.0, 1.0, "", false, 1.0)
                });
            }
            Effect::Mastering {
                low_db,
                mid_db,
                high_db,
                exciter,
                width,
                maximize_db,
            } => {
                ch |= crate::fx_ui::bank(ui, "Equalizer", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Low Shelf",
                            &mut *low_db,
                            -12.0,
                            12.0,
                            " dB",
                            false,
                            1.5,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Peak (1.5 kHz)",
                            &mut *mid_db,
                            -12.0,
                            12.0,
                            " dB",
                            false,
                            0.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "High Shelf",
                            &mut *high_db,
                            -12.0,
                            12.0,
                            " dB",
                            false,
                            1.5,
                        );
                        b
                    })
                });
                ch |= crate::fx_ui::bank(ui, "Stereo and Dynamics", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            "Exciter",
                            &mut *exciter,
                            0.0,
                            1.0,
                            "",
                            false,
                            0.3,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Widener",
                            &mut *width,
                            0.0,
                            2.0,
                            "x",
                            false,
                            1.1,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Loudness Maximizer",
                            &mut *maximize_db,
                            0.0,
                            12.0,
                            " dB",
                            false,
                            4.0,
                        );
                        b
                    })
                });
            }
            Effect::VocalEnhancer { mode } => {
                ch |= crate::fx_ui::bank(ui, "Voice", |ui| {
                    let mut b = crate::cw::radio_value(ui, mode, 0, "Male").changed();
                    b |= crate::cw::radio_value(ui, mode, 1, "Female").changed();
                    b |= crate::cw::radio_value(ui, mode, 2, "Music").changed();
                    b
                });
            }
            Effect::CenterChannel {
                extract,
                level_db,
                lo_hz,
                hi_hz,
            } => {
                ch |= crate::fx_ui::bank(ui, "Mode", |ui| {
                    let mut b = crate::cw::radio_value(ui, extract, true, "Extract Center").changed();
                    b |= crate::cw::radio_value(ui, extract, false, "Remove Center").changed();
                    b
                });
                ch |= crate::fx_ui::bank(ui, "Frequency Range", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            if *extract {
                                "Center Level"
                            } else {
                                "Center Reduction"
                            },
                            &mut *level_db,
                            -60.0,
                            6.0,
                            " dB",
                            false,
                            -40.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Low Frequency",
                            &mut *lo_hz,
                            20.0,
                            2000.0,
                            " Hz",
                            true,
                            120.0,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "High Frequency",
                            &mut *hi_hz,
                            1000.0,
                            20000.0,
                            " Hz",
                            true,
                            8000.0,
                        );
                        b
                    })
                });
            }
            Effect::PhaseShifter {
                left_deg,
                right_deg,
                freq,
                points,
                log,
                range360,
                channel,
                fft,
            } => {
                // an older setting (left and right shifts, no curve) stays as it is until the
                // curve is edited: opening the window never changes its sound (REVIEW item 252)
                let old = points.len() < 2;
                let mut shown = if old {
                    let d = (*right_deg - *left_deg).clamp(-180.0, 180.0);
                    let _ = freq;
                    vec![(20.0, d), (20000.0, d)]
                } else {
                    points.clone()
                };
                if old {
                    crate::cw::text_as(ui, format!(
                        "An older setting: left {left_deg:.0}\u{b0}, right {right_deg:.0}\u{b0}. Editing the curve replaces it."
                    ), crate::cw::Look::new().caption().muted());
                }
                let range = if *range360 { 360.0 } else { 180.0 };
                if crate::equi::phase_curve_editor(ui, &mut shown, *log, range, rate * 0.5) {
                    *points = shown;
                    ch = true;
                }
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 190.0).max(0.0));
                    let mut spline = false;
                    ui.add_enabled_ui(false, |ui| crate::cw::checkbox(ui, &mut spline, "Spline Curves"));
                    if crate::cw::button(ui, "\u{27f2}")
                        .on_hover_text("Reset to a flat curve")
                        .clicked()
                    {
                        *points = vec![(20.0, 0.0), (20000.0, 0.0)];
                        ch = true;
                    }
                });
                egui::Grid::new("phase_opts")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        let lab = |ui: &mut egui::Ui, t: &str| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    crate::cw::text_as(ui, t, crate::cw::Look::new().muted())
                                },
                            );
                        };
                        lab(ui, "Frequency Scale (Horizontal Axis):");
                        ui.horizontal(|ui| {
                            ch |= crate::cw::radio_value(ui, log, false, "Linear").changed();
                            ch |= crate::cw::radio_value(ui, log, true, "Logarithmic").changed();
                        });
                        ui.end_row();
                        lab(ui, "Range (Vertical Axis):");
                        ui.horizontal(|ui| {
                            ch |= crate::fx_ui::choice(ui, "Range", range360, &[(false, "180\u{b0}"), (true, "360\u{b0}")]);
                        });
                        ui.end_row();
                        lab(ui, "Channel:");
                        {
                        let mut __entries = Vec::new();

                                for (i, n) in ["Both", "Left", "Right"].iter().enumerate() {
                                    __entries.push(craft_ui::contract::Entry::new(i as u8, (*n).to_string()));
                                }
                        ch |= crate::fx_ui::pick(ui, "phase_ch", channel, __entries);
                    }
                        ui.end_row();
                        lab(ui, "FFT Size:");
                        {
                        let mut __entries = Vec::new();

                                for n in [1024u32, 2048, 4096, 8192] {
                                    __entries.push(craft_ui::contract::Entry::new(n, (format!("{n}")).to_string()));
                                }
                        ch |= crate::fx_ui::pick(ui, "phase_fft", fft, __entries);
                    }
                        ui.end_row();
                    });
                ch |= fit_phase_points(points, *range360);
            }
            Effect::SpectralRepair {
                mode,
                amount,
                reduce_db,
                cutoff_hz,
            } => {
                ch |= crate::fx_ui::bank(ui, "Noise Reduction", |ui| {
                    ui.horizontal(|ui| {
                        let mut b = crate::fx_ui::knob(
                            ui,
                            if *mode == 3 {
                                "Amount"
                            } else {
                                "Noise Reduction"
                            },
                            &mut *amount,
                            0.0,
                            2.0,
                            "",
                            false,
                            0.8,
                        );
                        b |= crate::fx_ui::knob(
                            ui,
                            "Reduce By (max)",
                            &mut *reduce_db,
                            1.0,
                            60.0,
                            " dB",
                            false,
                            18.0,
                        );
                        if *mode == 2 {
                            b |= crate::fx_ui::knob(
                                ui,
                                "Above",
                                &mut *cutoff_hz,
                                500.0,
                                16000.0,
                                " Hz",
                                true,
                                4000.0,
                            );
                        }
                        b
                    })
                });
                // the delay the processor reports, at this rate (it said 40 ms; REVIEW item 256)
                crate::fx_ui::note(ui, format!("Learns the noise as it plays (no noise print needed). Adds about {} ms of delay while playing live.", denoise_delay_ms(rate)));
            }
            Effect::ClickRemover { sensitivity } => {
                ch |= crate::fx_ui::bank(ui, "Detection", |ui| {
                    crate::fx_ui::knob(
                        ui,
                        "Sensitivity",
                        &mut *sensitivity,
                        0.05,
                        1.0,
                        "",
                        false,
                        0.5,
                    )
                });
            }
        }
        ch
    }

    /// A processor for these settings, its buffers made for two channels (a track's rack, and
    /// most files): see `Processor::prepare`.
    pub fn make(&self, rate: f32) -> Box<dyn Processor> {
        let mut p = self.make_raw(rate);
        p.prepare(2);
        p
    }

    fn make_raw(&self, rate: f32) -> Box<dyn Processor> {
        #[cfg(test)]
        MAKES.with(|m| m.set(m.get() + 1));
        if matches!(self, Effect::Plugin { .. }) {
            // a new plug-in instance: open editors look again for the one that plays
            PLUGIN_ERA.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        match self.clone() {
            Effect::Amplify { gain_db } => Box::new(Gain { g: undb(fit(gain_db, -150.0, 150.0)) }),
            Effect::ParametricEq { bands, master_db } => {
                let filters: Vec<Biquad> = bands
                    .iter()
                    .filter(|b| b.on)
                    .map(|b| Biquad::new(b.kind, rate, b.freq, b.q, b.gain_db))
                    .collect();
                Box::new(FilterChain {
                    filters,
                    state: vec![],
                    gain: undb(master_db),
                })
            }
            Effect::Filter {
                kind,
                freq,
                q,
                gain_db,
            } => Box::new(FilterChain {
                filters: vec![Biquad::new(kind, rate, freq, q, gain_db)],
                state: vec![],
                gain: 1.0,
            }),
            Effect::DeHum { freq, harmonics, q } => {
                // one filter per harmonic, always: one past the top is a 0 dB (neutral) filter,
                // so an automated frequency keeps the filter count and retunes (ISSUES #528)
                // never more than the panel offers: a preset, the effect clipboard or a .sesx can
                // hold any number, and one filter each asked for gigabytes at once (ISSUES #754)
                let filters = (1..=harmonics.clamp(1, DEHUM_MAX_HARMONICS))
                    .map(|h| h as f32 * freq)
                    .map(|f| {
                        if f < rate * 0.45 {
                            Biquad::new(FilterKind::Notch, rate, f, q, 0.0)
                        } else {
                            Biquad::new(FilterKind::Peak, rate, f, q, 0.0)
                        }
                    })
                    .collect();
                Box::new(FilterChain {
                    filters,
                    state: vec![],
                    gain: 1.0,
                })
            }
            Effect::Compressor {
                threshold,
                ratio,
                attack_ms,
                release_ms,
                makeup,
            } => Box::new(Dynamics {
                mode: DynMode::Compress { threshold, ratio },
                att: coef(attack_ms, rate),
                rel: coef(release_ms, rate),
                env: 0.0,
                gain: 1.0,
                makeup: undb(makeup),
            }),
            Effect::NoiseGate {
                threshold,
                attack_ms,
                release_ms,
                floor_db,
            } => Box::new(Dynamics {
                mode: DynMode::Gate {
                    threshold,
                    floor: undb(floor_db),
                },
                att: coef(attack_ms, rate),
                rel: coef(release_ms, rate),
                env: 0.0,
                gain: 1.0,
                makeup: 1.0,
            }),
            Effect::HardLimiter {
                ceiling_db,
                input_boost,
                release_ms,
            } => Box::new(Limiter {
                ceiling: undb(ceiling_db),
                boost: undb(input_boost),
                rel: coef(release_ms, rate),
                gain: 1.0,
            }),
            Effect::Delay {
                time_ms,
                feedback,
                mix,
            } => Box::new(DelayFx {
                len: ((time_ms / 1000.0) * rate).max(1.0) as usize,
                room: line_room(rate, 5.0) + 2,
                fb: feedback,
                mix,
                k: glide_coef(rate),
                lines: vec![],
            }),
            Effect::Reverb {
                room,
                damping,
                width,
                mix,
            } => Box::new(Freeverb::new(rate, room, damping, width, mix)),
            Effect::Chorus {
                rate: r,
                depth_ms,
                mix,
            } => Box::new(ModDelay::new(rate, r, 15.0, depth_ms, 0.0, mix)),
            Effect::Flanger {
                rate: r,
                depth_ms,
                feedback,
                mix,
            } => Box::new(ModDelay::new(rate, r, 0.5, depth_ms, feedback, mix)),
            Effect::Distortion { drive_db, mix } => Box::new(Distort {
                drive: undb(drive_db),
                mix,
            }),
            Effect::StereoExpander { width } => Box::new(Width { w: width }),
            Effect::Plugin {
                id, params, state, ..
            } => Box::new(crate::plugins::PluginProc::new(
                &id,
                &params,
                state.as_deref(),
                rate,
            )),
            Effect::Imported { .. } => Box::new(Gain { g: 1.0 }),
            Effect::Phaser {
                stages,
                rate: r,
                depth,
                feedback,
                mix,
            } => Box::new(crate::fx2::Phaser::new(
                rate, stages, r, depth, feedback, mix,
            )),
            Effect::ChorusFlanger {
                flanger,
                rate: r,
                depth_ms,
                feedback,
                mix,
            } => {
                if flanger {
                    Box::new(ModDelay::new(
                        rate,
                        r,
                        0.5,
                        depth_ms.min(10.0),
                        feedback,
                        mix,
                    ))
                } else {
                    Box::new(ModDelay::new(rate, r, 15.0, depth_ms, feedback * 0.5, mix))
                }
            }
            Effect::AnalogDelay {
                time_ms,
                feedback,
                drive,
                spread_ms,
                tone_hz,
                mix,
            } => Box::new(crate::fx2::AnalogDelay::new(
                rate, time_ms, feedback, drive, spread_ms, mix, tone_hz,
            )),
            Effect::Echo {
                left_ms,
                right_ms,
                feedback,
                tone_hz,
                mix,
            } => Box::new(crate::fx2::AnalogDelay::new(
                rate,
                left_ms,
                feedback,
                0.0,
                right_ms - left_ms,
                mix,
                tone_hz,
            )),
            Effect::DeEsser {
                freq,
                threshold,
                reduction,
            } => Box::new(crate::fx2::DeEsser::new(rate, freq, threshold, reduction)),
            Effect::Multiband {
                x1,
                x2,
                thr_low,
                thr_mid,
                thr_high,
                ratio,
                makeup,
            } => Box::new(crate::fx2::Multiband::new(
                rate,
                x1,
                x2,
                [thr_low, thr_mid, thr_high],
                [ratio; 3],
                makeup,
            )),
            Effect::DynamicsProcessing {
                gate_db,
                comp_db,
                ratio,
                ceiling_db,
                makeup,
            } => Box::new(crate::fx2::DynamicsProc::new(
                rate, gate_db, comp_db, ratio, ceiling_db, makeup,
            )),
            Effect::TubeCompressor {
                threshold,
                ratio,
                attack_ms,
                release_ms,
                drive,
                makeup,
            } => Box::new(crate::fx2::TubeComp::new(
                rate, threshold, ratio, attack_ms, release_ms, drive, makeup,
            )),
            Effect::SpeechLeveler {
                target_db,
                max_gain_db,
                gate_db,
                speed,
            } => Box::new(crate::fx2::Leveler::new(
                rate,
                target_db,
                max_gain_db,
                gate_db,
                speed,
            )),
            Effect::ChannelMixer { ll, lr, rl, rr } => {
                Box::new(crate::fx2::ChannelMixer::new(ll, lr, rl, rr))
            }
            Effect::GraphicEq { gains, master_db } => {
                Box::new(crate::fx2::graphic_bank(rate, &gains, master_db))
            }
            Effect::NotchFilter { freqs, depth_db, q } => {
                // one filter per notch, always: a notch out of range is a 0 dB (neutral) filter,
                // not left out, so a frequency automated across the edge keeps the filter count
                // and the effect retunes instead of restarting (ISSUES #528)
                let f = freqs
                    .iter()
                    .map(|f| {
                        let gain = if *f > 10.0 && *f < rate * 0.45 { depth_db.min(0.0) } else { 0.0 };
                        Biquad::new(FilterKind::Peak, rate, *f, q, gain)
                    })
                    .collect();
                Box::new(crate::fx2::Bank::new(f, 0.0))
            }
            Effect::ScientificFilter {
                kind,
                order,
                f1,
                f2,
                gain_db,
            } => Box::new(crate::fx2::scientific_bank(
                rate, kind, order, f1, f2, gain_db,
            )),
            Effect::FftFilter { points } => Box::new(crate::fx2::Fir::design(rate, &points, 1023)),
            Effect::StudioReverb {
                decay,
                predelay_ms,
                damping,
                width,
                early,
                dry,
                wet,
                ..
            } => Box::new(crate::fx2::StudioReverb::new(
                rate,
                decay,
                predelay_ms,
                damping,
                width,
                early,
                dry,
                wet,
            )),
            Effect::ConvolutionReverb { kind, mix } => Box::new(crate::fx2::Convolver::preset(rate, kind, mix)),
            Effect::GuitarSuite {
                comp,
                drive,
                tone_hz,
                cab_hz,
                mix,
            } => {
                let mut chain: Vec<Box<dyn Processor>> = vec![];
                // the compressor is always in the chain (at 0 its threshold is out of reach, so
                // it passes the sound as it is): left out at 0, automating Compression down to 0
                // changed the chain and restarted the effect (ISSUES #528)
                chain.push(Box::new(crate::fx2::TubeComp::new(
                    rate,
                    if comp > 0.0 { -10.0 - comp * 25.0 } else { f32::INFINITY },
                    1.5 + comp.max(0.0) * 6.0,
                    5.0,
                    100.0,
                    0.0,
                    comp.max(0.0) * 8.0,
                )));
                chain.push(Box::new(crate::fx2::Drive {
                    k: 1.0 + drive * 30.0,
                }));
                chain.push(Box::new(crate::fx2::Bank::new(
                    vec![
                        Biquad::new(
                            FilterKind::Peak,
                            rate,
                            crate::audio::fit(tone_hz, 200.0, rate * 0.4),
                            0.8,
                            4.0,
                        ),
                        Biquad::new(FilterKind::HighPass, rate, 90.0, 0.707, 0.0),
                        Biquad::new(
                            FilterKind::LowPass,
                            rate,
                            crate::audio::fit(cab_hz, 1000.0, rate * 0.45),
                            0.9,
                            0.0,
                        ),
                    ],
                    -drive * 9.0,
                )));
                // Mix blends the dry guitar with the suite (it was thrown away: ISSUES.md #414)
                Box::new(crate::fx2::DryWet::new(Box::new(crate::fx2::Series(chain)), mix))
            }
            Effect::Mastering {
                low_db,
                mid_db,
                high_db,
                exciter,
                width,
                maximize_db,
            } => Box::new(crate::fx2::Series(vec![
                Box::new(crate::fx2::Bank::new(
                    vec![
                        Biquad::new(FilterKind::LowShelf, rate, 120.0, 0.707, low_db),
                        Biquad::new(FilterKind::Peak, rate, 1500.0, 0.8, mid_db),
                        Biquad::new(
                            FilterKind::HighShelf,
                            rate,
                            8000.0_f32.min(rate * 0.4),
                            0.707,
                            high_db,
                        ),
                    ],
                    0.0,
                )),
                Box::new(crate::fx2::Exciter::new(rate, exciter)),
                Box::new(crate::fx2::Widen { w: width }),
                Box::new(crate::fx2::Maximizer {
                    gain: undb(maximize_db),
                    ceiling: undb(-0.3),
                }),
            ])),
            Effect::VocalEnhancer { mode } => {
                // 0 male, 1 female, 2 music: clarity EQ plus de-essing
                let (lo, pres, air) = match mode {
                    1 => (220.0, 3500.0, 3.0),
                    2 => (150.0, 2500.0, 1.5),
                    _ => (160.0, 2800.0, 2.0),
                };
                Box::new(crate::fx2::Series(vec![
                    Box::new(crate::fx2::Bank::new(
                        vec![
                            Biquad::new(FilterKind::HighPass, rate, 70.0, 0.707, 0.0),
                            Biquad::new(FilterKind::Peak, rate, lo, 1.0, -2.0),
                            Biquad::new(FilterKind::Peak, rate, pres, 1.0, air),
                        ],
                        0.0,
                    )),
                    Box::new(crate::fx2::DeEsser::new(rate, 6500.0, -28.0, 8.0)),
                ]))
            }
            Effect::CenterChannel {
                extract,
                level_db,
                lo_hz,
                hi_hz,
            } => Box::new(crate::fx2::CenterChannel::new(
                rate, extract, level_db, lo_hz, hi_hz,
            )),
            Effect::PhaseShifter {
                left_deg,
                right_deg,
                freq,
                points,
                channel,
                fft,
                ..
            } => {
                if points.len() >= 2 {
                    let mut pc = crate::fx3::PhaseCurve::new(points, channel, fft);
                    pc.set_rate(rate);
                    Box::new(pc)
                } else {
                    Box::new(crate::fx2::PhaseShift::new(rate, left_deg, right_deg, freq))
                }
            }
            Effect::SpectralRepair {
                mode,
                amount,
                reduce_db,
                cutoff_hz,
            } => {
                let m = match mode {
                    2 => crate::fx2::SpecMode::Hiss,
                    3 => crate::fx2::SpecMode::DeReverb,
                    _ => crate::fx2::SpecMode::Adaptive,
                };
                Box::new(crate::fx2::Spectral::new(
                    rate, m, amount, reduce_db, cutoff_hz,
                ))
            }
            Effect::ClickRemover { sensitivity } => {
                Box::new(crate::fx2::ClickRemover::new(sensitivity))
            }
            Effect::Dynamics {
                gate_db,
                comp_db,
                ratio,
                limit_db,
                makeup,
            } => Box::new(crate::fx2::DynamicsProc::new(
                rate, gate_db, comp_db, ratio, limit_db, makeup,
            )),
            Effect::LoudnessMeter { .. } => Box::new(crate::fx3::LoudnessMeter::new(rate)),
            Effect::SurroundReverb {
                decay,
                predelay_ms,
                damping,
                center,
                dry,
                wet,
            } => Box::new(crate::fx2::StudioReverb::new(
                rate,
                decay,
                predelay_ms,
                damping,
                1.0 - center * 0.5,
                0.5,
                dry,
                wet,
            )),
            Effect::PhaseCorrection { max_ms } => {
                Box::new(crate::fx3::PhaseCorrection::new(rate, max_ms))
            }
            Effect::AutoPitch {
                scale,
                key,
                attack,
                sensitivity,
                ref_channel,
                fft,
                a4,
            } => Box::new(crate::fx3::AutoPitch::new(
                rate,
                scale,
                key,
                attack,
                sensitivity,
                ref_channel,
                fft,
                a4,
            )),
        }
    }
}

fn yes_log() -> bool {
    true
}

/// The Graphic Phase Shifter's points brought into its range (±180° unless the 360° range is
/// on); true when one moved, so switching 360° to 180° with a point at +300° counts as a change
/// and the preview and Apply use the new curve (ISSUES #536).
pub fn fit_phase_points(points: &mut [(f32, f32)], range360: bool) -> bool {
    if range360 {
        return false;
    }
    let mut moved = false;
    for p in points.iter_mut() {
        let v = p.1.clamp(-180.0, 180.0);
        // NaN stays as it was: it is not moved, and clamp passes it through
        if v != p.1 && !p.1.is_nan() {
            p.1 = v;
            moved = true;
        }
    }
    moved
}

fn fft_4096() -> u32 {
    4096
}

fn coef(ms: f32, rate: f32) -> f32 {
    (-1.0 / ((ms.max(0.01) / 1000.0) * rate)).exp()
}

/// An effect parameter row: the label right-aligned, then craft's slider field (its track with
/// the scale written under it as labelled marks, and the value field with its unit).
pub fn slider(
    ui: &mut egui::Ui,
    label: &str,
    v: &mut f32,
    r: std::ops::RangeInclusive<f32>,
    suffix: &str,
    log: bool,
) -> bool {
    let (lo, hi) = (*r.start(), *r.end());
    let labels = scale_labels(lo, hi, log);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(150.0, 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::fx_ui::label(ui, format!("{label}:"));
        });
        craft_track(ui, label, v, lo, hi, log && lo > 0.0, &labels, suffix)
    })
    .inner
}

/// A row like [`slider`] with words of your own at the ends of its scale (breathy .. pressed).
pub fn word_slider(
    ui: &mut egui::Ui,
    label: &str,
    v: &mut f32,
    r: std::ops::RangeInclusive<f32>,
    ends: (&str, &str),
    suffix: &str,
) -> bool {
    let (lo, hi) = (*r.start(), *r.end());
    let labels = vec![(lo, ends.0.to_string()), (hi, ends.1.to_string())];
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(150.0, 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::fx_ui::label(ui, format!("{label}:"));
        });
        craft_track(ui, label, v, lo, hi, false, &labels, suffix)
    })
    .inner
}

/// A slider with labels of your own on its scale (Slow .. Fast and so on), for grid rows.
pub fn scale_slider(
    ui: &mut egui::Ui,
    v: &mut f32,
    r: std::ops::RangeInclusive<f32>,
    labels: &[(f32, &str)],
    suffix: &str,
    _decimals: usize,
) -> bool {
    let (lo, hi) = (*r.start(), *r.end());
    let labels: Vec<(f32, String)> = labels.iter().map(|(p, t)| (*p, t.to_string())).collect();
    craft_track(ui, "Value", v, lo, hi, false, &labels, suffix)
}

/// Craft's slider field over `v` with `labels` as its labelled marks; true when it changed.
#[allow(clippy::too_many_arguments)]
fn craft_track(ui: &mut egui::Ui, label: &str, v: &mut f32, lo: f32, hi: f32, log: bool, labels: &[(f32, String)], suffix: &str) -> bool {
    use craft_ui::contract::{Bind, Show as _};
    let before = *v;
    // the next widget id of this ui: its counter starts over in each run of a container (each
    // run is a new ui), so it is the same in every run and every pass, and apart for two rows
    // of one name (an effect with two "Gain" rows)
    let slot = ui.next_auto_id();
    let key = egui::Id::unique(("ac_track_steady", label, slot));
    // a drag keeps the value the slider set, whatever the caller makes of it
    let fed = crate::cw::steady_value(ui, key, *v as f64);
    // at most five labelled marks (the ends and evenly spaced ones), fewer on a short track (its
    // value box takes about 70 points; a mark wants about 36), so its scale never runs together
    let row_w = ui.available_width().clamp(160.0, 420.0);
    let marks = (((row_w - 70.0) / 36.0).floor() as usize).clamp(2, 5);
    let every = labels.len().div_ceil(marks - 1).max(1);
    let picked: Vec<(f64, String)> = labels
        .iter()
        .enumerate()
        .filter(|(i, _)| i % every == 0 || *i + 1 == labels.len())
        .map(|(_, (p, t))| (*p as f64, t.clone()))
        .collect();
    // and none right beside another along the track (on a log scale 10k and 20k sat together
    // at the end): a mark closer than most of an even share to the one before goes, the ends stay
    let along = |v: f64| -> f64 {
        let (a, b) = (lo as f64, hi as f64);
        if log && a > 0.0 && v > 0.0 { (v / a).ln() / (b / a).ln() } else { (v - a) / (b - a) }
    };
    let min_gap = 0.6 / (marks as f64 - 1.0).max(1.0);
    let mut shown: Vec<(f64, String)> = vec![];
    for (i, m) in picked.iter().enumerate() {
        let last = i + 1 == picked.len();
        let near = shown.last().is_some_and(|p: &(f64, String)| (along(m.0) - along(p.0)).abs() < min_gap);
        if near && last && shown.len() > 1 {
            shown.pop();
        } else if near && !last {
            continue;
        }
        shown.push(m.clone());
    }
    // an id of its own: unnamed, craft tells slider fields in egui's anonymous child scopes
    // apart by their count, which a container's measuring run shifts; the run that took a drag
    // then was not the one drawn, and the drag was cancelled (the Generate Speech sliders)
    // the value at a place of its own (see `cw::in_place`)
    let (x, ()) = crate::cw::in_place(key, fed, |x| {
        let mut f = craft_ui::form::SliderField::new(label.to_owned(), Bind::bound(x), lo as f64..=hi as f64)
            .id_salt(("ac_track", label.to_owned(), slot))
            .layout(craft_ui::form::SliderFieldLayout::Inline)
            .marks_labelled(shown);
        if log {
            f = f.scale(craft_ui::value_drag::SliderScale::Log);
        }
        let unit = suffix.trim();
        if !unit.is_empty() {
            f = f.unit(unit.to_owned());
        }
        ui.allocate_ui_with_layout(egui::vec2(row_w, 44.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            // the same height in a dialog's measuring run as when drawn (the labelled marks only
            // count once drawn), so the dialog never cuts off its last row
            ui.set_min_height(44.0);
            let done = f.show(ui);
            crate::cw::leave_on_enter(ui, &done.response);
        });
    });
    crate::cw::keep_steady(ui, key, fed, x);
    if x.is_finite() && x != fed {
        *v = (x as f32).clamp(lo.min(hi), hi.max(lo));
    }
    *v != before
}

fn nice_step(span: f32) -> f32 {
    let raw = (span / 5.0).max(1e-6);
    let mag = 10f32.powf(raw.log10().floor());
    let n = raw / mag;
    let k = if n < 1.5 {
        1.0
    } else if n < 3.0 {
        2.0
    } else if n < 7.0 {
        5.0
    } else {
        10.0
    };
    k * mag
}

fn fmt_scale(v: f32) -> String {
    if v.abs() >= 1000.0 && (v / 1000.0).fract().abs() < 1e-3 {
        format!("{}k", v / 1000.0)
    } else if v.fract().abs() < 1e-4 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// Round values to write over a slider's scale.
fn scale_labels(lo: f32, hi: f32, log: bool) -> Vec<(f32, String)> {
    if hi <= lo {
        return vec![];
    }
    if log && lo > 0.0 {
        let mut out = vec![];
        let mut dec = 10f32.powf(lo.log10().floor());
        while dec <= hi * 1.0001 {
            for m in [1.0f32, 2.0, 5.0] {
                let v = dec * m;
                if v >= lo * 0.9999 && v <= hi * 1.0001 {
                    out.push((v, fmt_scale(v)));
                }
            }
            dec *= 10.0;
        }
        return out;
    }
    let step = nice_step(hi - lo);
    let mut v = (lo / step).ceil() * step;
    let mut out = vec![];
    while v <= hi + step * 1e-3 {
        out.push((v, fmt_scale(if v.abs() < step * 1e-3 { 0.0 } else { v })));
        v += step;
    }
    out
}

// ---------------------------------------------------------------- slots

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EffectSlot {
    pub effect: Effect,
    pub enabled: bool,
    pub mix: f32,
    /// This slot's instance, unique in the running app (never saved; a pasted copy gets its
    /// own): what an open plug-in editor follows, so two copies of one plug-in are never
    /// confused (REVIEW item 240).
    #[serde(skip, default = "next_slot_uid")]
    pub uid: u64,
}

/// Two slots are equal when their settings are: the instance id is left out (a rack saved and
/// read back, an undo step, a settings check all compare settings).
impl PartialEq for EffectSlot {
    fn eq(&self, o: &Self) -> bool {
        self.effect == o.effect && self.enabled == o.enabled && self.mix == o.mix
    }
}

/// Whether two racks hold the same instances with the same settings: what decides whether a
/// running chain must follow (two copies of one plug-in with equal settings swapped are a
/// change: each running instance must move with its slot, REVIEW item 274).
pub fn same_instances(a: &[EffectSlot], b: &[EffectSlot]) -> bool {
    a == b && a.iter().zip(b).all(|(x, y)| x.uid == y.uid)
}

/// A stand-in effect for tests: delays every channel by `lat` frames.
#[cfg(test)]
struct DelayAll {
    lat: usize,
    lines: Vec<std::collections::VecDeque<f32>>,
}

#[cfg(test)]
impl Processor for DelayAll {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        while self.lines.len() < buf.len() {
            self.lines.push(std::iter::repeat_n(0.0, self.lat).collect());
        }
        for (c, q) in buf.iter_mut().zip(self.lines.iter_mut()) {
            for x in c.iter_mut() {
                q.push_back(*x);
                *x = q.pop_front().unwrap_or(0.0);
            }
        }
    }
    fn latency(&self) -> usize {
        self.lat
    }
    fn update(&mut self, _e: &Effect) -> bool {
        true
    }
}

/// A stand-in effect for tests: panics on its block number `at` (counting from 0).
#[cfg(test)]
struct PanicAt {
    at: usize,
    seen: usize,
}

#[cfg(test)]
impl Processor for PanicAt {
    fn process(&mut self, _buf: &mut [Vec<f32>]) {
        let n = self.seen;
        self.seen += 1;
        assert!(n != self.at, "a stand-in effect failing on purpose");
    }
    fn update(&mut self, _e: &Effect) -> bool {
        true
    }
}

/// For tests: a chain for `slot` whose processor panics on its block number `at`.
#[cfg(test)]
pub(crate) fn panicking_chain(slot: EffectSlot, at: usize, rate: f32) -> Chain {
    Chain {
        procs: vec![(Box::new(PanicAt { at, seen: 0 }), 1.0)],
        slots: vec![slot],
        rate,
        spares: vec![None],
        asked: vec![0],
        ..Chain::default()
    }
}

/// For tests: a chain for `slot` whose processor only delays the sound by `lat` frames.
#[cfg(test)]
pub(crate) fn delaying_chain(slot: EffectSlot, lat: usize, rate: f32) -> Chain {
    Chain {
        procs: vec![(Box::new(DelayAll { lat, lines: vec![] }), 1.0)],
        dry: vec![],
        dry_delay: vec![],
        slots: vec![slot],
        rate,
        auto_last: vec![],
        auto_key: 0,
        rack_dry: vec![],
        rack_dry_lat: 0,
        rack_dry_stale: false,
        spares: vec![None],
        asked: vec![0],
        asked_at: vec![None],
        replaced: vec![0],
        reserves: vec![None],
    }
}

/// A playing plug-in's own editor, and the reader of its state (`Processor::live_editor`).
pub type LiveEditor = (Box<dyn soundcraft_dsp::PluginEditor>, Option<Box<dyn soundcraft_dsp::PluginStateReader>>);

/// Builds effect processors for automation off the audio thread (REVIEW item 22): when an
/// automated setting changes and the running processor can't take it in place, the audio
/// thread asks for a processor with the new settings; this thread makes it (allocating its
/// buffers), the audio thread takes its settings over (`retune`) and hands the leftovers back to
/// be dropped here. The audio thread never builds or frees a processor.
pub struct EffectBuilder {
    jobs: std::sync::mpsc::SyncSender<BuildJob>,
    done: std::sync::Mutex<std::sync::mpsc::Receiver<Built>>,
    /// Since when (ms on `clock_ms`, 0 for none) every rebuild asked of it was refused (its
    /// queue full): an automated effect is held meanwhile (ISSUES #802).
    refused_since: std::sync::atomic::AtomicU64,
    /// To the dropper: a thread of its own that frees what the audio thread hands over, so a
    /// free never waits behind builds.
    drops: std::sync::mpsc::SyncSender<Dropped>,
    /// For tests: the builder waits while this is set (its queue then fills).
    #[cfg(test)]
    hold: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// A processor the builder made: the instance it is for, its settings, and the processor.
type Built = (BuildTag, Effect, Box<dyn Processor>);

/// Which request a built processor answers: the slot instance, the rate it was built for and
/// the request's number. A chain takes only the answer to its latest request at its own rate
/// (REVIEW item 310).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuildTag {
    pub uid: u64,
    pub rate: f32,
    pub seq: u64,
    /// On a request: also send back a copy of the settings for the slot's empty reserve, made
    /// on the builder's thread. On an answer: this is that copy (its processor a stand-in), for
    /// the reserve only. Without it the reserve, once a lost answer's request took it, stayed
    /// empty and the next loss froze the lane (ISSUES #765).
    pub refill: bool,
}

/// A fresh request number (never 0: 0 is "nothing asked").
fn next_build_seq() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

enum BuildJob {
    Build(BuildTag, Effect),
}

/// What the audio thread hands over to be freed (`drop_later`, `drop_effect_later`).
enum Dropped {
    Proc(#[allow(dead_code)] Box<dyn Processor>),
    Effect(#[allow(dead_code)] Effect),
}

/// Room in the dropper's queue: frees went into the build queue, which a session of 64 tracks
/// with lanes moving kept full of build requests, so every processor an answer replaced was
/// freed on the audio thread (ISSUES #799/#800: 13,131 allocations in 750 blocks).
const DROP_QUEUE: usize = 4096;

static BUILDER: std::sync::OnceLock<Option<EffectBuilder>> = std::sync::OnceLock::new();

/// Start the effect builder (once; from the interface thread, before playing).
pub fn start_effect_builder() {
    BUILDER.get_or_init(spawn_builder);
}

/// An effect builder: its thread, and the queues to it and back.
fn spawn_builder() -> Option<EffectBuilder> {
    let (jobs, rx) = std::sync::mpsc::sync_channel::<BuildJob>(256);
    // bounded: its slots are made here, so taking a built processor on the audio thread
    // never frees a block of the channel (REVIEW item 295); the builder waits when full
    let (done_tx, done) = std::sync::mpsc::sync_channel(256);
    let (drops, dropped) = std::sync::mpsc::sync_channel::<Dropped>(DROP_QUEUE);
    std::thread::Builder::new()
        .name("audiocraft-effect-dropper".into())
        .spawn(move || {
            for d in dropped {
                drop(d);
            }
        })
        .ok()?;
    #[cfg(test)]
    let hold = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    #[cfg(test)]
    let held = hold.clone();
    std::thread::Builder::new()
        .name("audiocraft-effect-builder".into())
        .spawn(move || {
            for job in rx {
                #[cfg(test)]
                while held.load(std::sync::atomic::Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                match job {
                    BuildJob::Build(tag, e) => {
                        // the reserve's copy, made here: never on the audio thread (#765)
                        let copy = tag.refill.then(|| e.clone());
                        let p = e.make(tag.rate);
                        if done_tx.send((BuildTag { refill: false, ..tag }, e, p)).is_err() {
                            return;
                        }
                        if let Some(c) = copy
                            && done_tx.send((BuildTag { seq: 0, ..tag }, c, Box::new(Gain { g: 1.0 }))).is_err()
                        {
                            return;
                        }
                    }
                }
            }
        })
        .ok()
        .map(|_| EffectBuilder {
            jobs,
            done: std::sync::Mutex::new(done),
            refused_since: std::sync::atomic::AtomicU64::new(0),
            drops,
            #[cfg(test)]
            hold,
        })
}

#[cfg(test)]
thread_local! {
    /// For tests: this thread's own effect builder (see `use_own_builder`).
    static OWN_BUILDER: std::cell::Cell<Option<&'static EffectBuilder>> = const { std::cell::Cell::new(None) };
    /// For tests: the time a rebuild's answer is waited for on this thread (see `LOST_AFTER`).
    pub static LOST_AFTER_TEST: std::cell::Cell<Option<std::time::Duration>> = const { std::cell::Cell::new(None) };
    /// For tests: rebuilds asked on this thread find the builder's queue full (ISSUES #802).
    pub static BUILD_REFUSED_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For tests: requests made on this thread go to a builder of its own, and only this thread
/// takes its answers: a Harness frame on another thread took them off the shared queue and
/// dropped them, and the test waited for nothing (ISSUES #778).
#[cfg(test)]
pub fn use_own_builder() {
    OWN_BUILDER.with(|c| {
        if c.get().is_none() {
            c.set(spawn_builder().map(|b| &*Box::leak(Box::new(b))));
        }
    });
}

fn effect_builder() -> Option<&'static EffectBuilder> {
    #[cfg(test)]
    if let Some(b) = OWN_BUILDER.with(|c| c.get()) {
        return Some(b);
    }
    BUILDER.get().and_then(|b| b.as_ref())
}

/// Ask for a processor of `e` (sent as it is, not copied); the effect comes back when the
/// builder isn't running or is full.
fn send_build(tag: BuildTag, e: Effect) -> Result<(), Effect> {
    use std::sync::atomic::Ordering::Relaxed;
    let Some(b) = effect_builder() else { return Err(e) };
    let job = BuildJob::Build(tag, e);
    #[cfg(test)]
    let sent = if BUILD_REFUSED_TEST.with(|c| c.get()) { Err(std::sync::mpsc::TrySendError::Full(job)) } else { b.jobs.try_send(job) };
    #[cfg(not(test))]
    let sent = b.jobs.try_send(job);
    match sent {
        Ok(()) => {
            b.refused_since.store(0, Relaxed);
            Ok(())
        }
        Err(std::sync::mpsc::TrySendError::Full(j) | std::sync::mpsc::TrySendError::Disconnected(j)) => {
            // the first refusal of a run is noted (the interface says so after a second)
            let _ = b.refused_since.compare_exchange(0, clock_ms().max(1), Relaxed, Relaxed);
            let BuildJob::Build(_, e) = j;
            Err(e)
        }
    }
}

/// Milliseconds since the program's first look at this clock (no allocation: the audio thread
/// calls it).
fn clock_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// A new playback watches for refused rebuilds anew (the last one's are no news).
pub fn forget_build_refusals() {
    if let Some(b) = effect_builder() {
        b.refused_since.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

/// How long every rebuild asked of the effect builder has been refused (its queue full): an
/// automated effect's lane is held that long (ISSUES #802). None while it takes them.
pub fn builds_refused_for() -> Option<std::time::Duration> {
    let since = effect_builder()?.refused_since.load(std::sync::atomic::Ordering::Relaxed);
    (since != 0).then(|| std::time::Duration::from_millis(clock_ms().saturating_sub(since)))
}

/// Hand an effect's settings over to be freed off the audio thread, by the dropper (freed here
/// if the builder is not running or the dropper's queue is full).
pub fn drop_effect_later(e: Effect) {
    if let Some(b) = effect_builder()
        && let Err(std::sync::mpsc::TrySendError::Full(j) | std::sync::mpsc::TrySendError::Disconnected(j)) = b.drops.try_send(Dropped::Effect(e))
    {
        drop(j);
    }
}

/// Hand a processor over to be dropped off the audio thread, by the dropper (dropped here if the
/// builder is not running or the dropper's queue is full).
pub fn drop_later(p: Box<dyn Processor>) {
    if let Some(b) = effect_builder()
        && let Err(std::sync::mpsc::TrySendError::Full(j) | std::sync::mpsc::TrySendError::Disconnected(j)) = b.drops.try_send(Dropped::Proc(p))
    {
        drop(j);
    }
}

/// For tests: this thread's builder waits (`on`) or goes on, so its queue can be filled.
#[cfg(test)]
pub fn hold_builder(on: bool) {
    if let Some(b) = effect_builder() {
        b.hold.store(on, std::sync::atomic::Ordering::Relaxed);
    }
}

/// For tests: fill this thread's builder's queue with requests (true once it refuses one).
#[cfg(test)]
pub fn fill_build_queue() -> bool {
    for _ in 0..10_000 {
        let tag = BuildTag { uid: u64::MAX, rate: 48000.0, seq: next_build_seq(), refill: false };
        if send_build(tag, Effect::Amplify { gain_db: 0.0 }).is_err() {
            return true;
        }
    }
    false
}

/// Every processor built since the last call, with its instance and settings.
pub fn take_built(mut f: impl FnMut(BuildTag, Effect, Box<dyn Processor>)) {
    if let Some(b) = effect_builder()
        && let Ok(rx) = b.done.try_lock()
    {
        while let Ok((tag, e, p)) = rx.try_recv() {
            f(tag, e, p);
        }
    }
}

/// For tests: `take_built`, handing over only the answers for instance `uid`; any other is freed
/// off this thread, allocating nothing. The tests that take answers each use a builder of their
/// own (`use_own_builder`), so no other test's answer is in their queue: the answers kept for
/// others (ISSUES #623) were stored and drained with allocations, also inside the real
/// `take_built` and the zero-allocation tests' counted calls (ISSUES #777).
#[cfg(test)]
pub fn take_built_for(uid: u64, mut f: impl FnMut(BuildTag, Effect, Box<dyn Processor>)) {
    take_built(|tag, e, p| {
        if tag.uid == uid {
            f(tag, e, p)
        } else {
            drop_later(p);
            drop_effect_later(e);
        }
    });
}

#[cfg(test)]
thread_local! {
    /// Processors built on this thread (the tests check the audio thread builds none).
    pub static MAKES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A fresh `EffectSlot::uid`.
pub fn next_slot_uid() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl EffectSlot {
    pub fn new(effect: Effect) -> Self {
        Self {
            effect,
            enabled: true,
            mix: 1.0,
            uid: next_slot_uid(),
        }
    }

    /// The same slot as a new instance (a paste, a copy into another rack).
    pub fn fresh_copy(&self) -> Self {
        Self { uid: next_slot_uid(), ..self.clone() }
    }
}

/// Counts the plug-in instances built for playing chains (`Effect::make`): while it holds
/// still, no open editor's playing instance can have been replaced, so the editors need not
/// take the engine's lock to look (REVIEW item 133).
static PLUGIN_ERA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// See `PLUGIN_ERA`.
pub fn plugin_era() -> u64 {
    PLUGIN_ERA.load(std::sync::atomic::Ordering::Relaxed)
}

/// A chain of processors built from slots.
pub struct Chain {
    procs: Vec<(Box<dyn Processor>, f32)>,
    dry: Vec<Vec<f32>>,
    /// Per slot and channel: the dry signal held back by the slot's latency, so a part-wet
    /// mix blends the dry and the processed sound in step.
    dry_delay: Vec<Vec<std::collections::VecDeque<f32>>>,
    slots: Vec<EffectSlot>,
    rate: f32,
    /// The last value each automation lane set on this chain (by lane), so a lane that holds
    /// still costs nothing; cleared when the interface brings the chain in line.
    pub auto_last: Vec<f32>,
    /// Which lanes `auto_last` belongs to (a hash of their slots, effects and paths): another
    /// list of lanes starts afresh, or a lane put in another's place at the same value was
    /// never applied (REVIEW item 298).
    pub auto_key: u64,
    /// The rack Mix's dry sound held back by the chain's latency (per channel), and the
    /// latency it was made for (REVIEW item 47).
    rack_dry: Vec<std::collections::VecDeque<f32>>,
    rack_dry_lat: usize,
    /// The rack's dry line was not fed (Mix at 100 %): what it holds is old sound, silenced
    /// before it is used again (REVIEW item 304).
    rack_dry_stale: bool,
    /// Per slot: a spare copy of an effect that holds lists (EQ bands, curve points), made on
    /// the interface thread. When automation needs that effect's processor built again, the
    /// spare takes the new numbers and goes to the effect builder, and the copy it replaces
    /// becomes the next spare: no effect is copied or freed on the audio thread (REVIEW 295).
    spares: Vec<Option<Effect>>,
    /// Per slot: the number of the build last asked for (0: none). An answer to another
    /// request (older, or from before a change made on the interface) is not taken.
    asked: Vec<u64>,
    /// Per slot: when the request in `asked` went out. An answer lost from the queue (a scrub's
    /// temporary cache can take it) held the lane still until the next edit; past `LOST_AFTER`
    /// the request is made again (ISSUES #593). Time, not calls: two lanes on a slot, or small
    /// buffers, counted out a busy builder's queue in a few milliseconds (ISSUES #749).
    asked_at: Vec<Option<std::time::Instant>>,
    /// Per slot: the request a newer one replaced while it was out. Its answer is still taken
    /// (unless the newer one's came first): thrown away as outdated, every later answer was
    /// outdated too and a moving lane froze the effect (ISSUES #749).
    replaced: Vec<u64>,
    /// Per slot with lists: a second copy made on the interface thread, which a request made
    /// again after a lost answer carries (no copy made on the audio thread; ISSUES #749). Once
    /// taken, the builder sends a copy back to refill it (`BuildTag::refill`, ISSUES #765).
    reserves: Vec<Option<Effect>>,
}

/// How long a list effect's rebuild waits for its answer before it is asked again.
const LOST_AFTER: std::time::Duration = std::time::Duration::from_millis(500);

/// `LOST_AFTER`, or a test's own limit for its thread.
fn lost_after() -> std::time::Duration {
    #[cfg(test)]
    if let Some(d) = LOST_AFTER_TEST.with(|c| c.get()) {
        return d;
    }
    LOST_AFTER
}

impl Default for Chain {
    fn default() -> Self {
        Chain {
            procs: vec![],
            dry: vec![],
            dry_delay: vec![],
            slots: vec![],
            rate: 48000.0,
            auto_last: vec![],
            auto_key: 0,
            rack_dry: vec![],
            rack_dry_lat: 0,
            rack_dry_stale: false,
            spares: vec![],
            asked: vec![],
            asked_at: vec![],
            replaced: vec![],
            reserves: vec![],
        }
    }
}

impl Chain {
    /// Build a chain. Call on the UI thread: hosted plug-ins must be created there.
    pub fn new(slots: &[EffectSlot], rate: f32) -> Self {
        let mut c = Self::build(slots, rate);
        c.fill_spares();
        c.prepare_dry();
        c
    }

    fn build(slots: &[EffectSlot], rate: f32) -> Self {
        let en: Vec<EffectSlot> = slots.iter().filter(|s| s.enabled).cloned().collect();
        Chain {
            procs: en
                .iter()
                .map(|s| (s.effect.make(rate), s.mix.clamp(0.0, 1.0)))
                .collect(),
            dry: vec![],
            dry_delay: vec![],
            slots: en,
            rate,
            auto_last: vec![],
            auto_key: 0,
            rack_dry: vec![],
            rack_dry_lat: 0,
            rack_dry_stale: false,
            spares: vec![],
            asked: vec![],
            asked_at: vec![],
            replaced: vec![],
            reserves: vec![],
        }
    }

    /// The sample rate the chain was built for.
    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// The settings each enabled slot's processor plays with now (the stress test compares
    /// them with what the automation asked for).
    pub(crate) fn playing_effects(&self) -> impl Iterator<Item = &Effect> {
        self.slots.iter().map(|s| &s.effect)
    }

    /// Apply an automated setting of instance `uid` in place, with the processor's own
    /// `update` (never building a processor). Some(true) done, Some(false) the processor can't
    /// (the effect builder makes one off the audio thread), None not in this chain.
    /// `path` and `v`: the setting that moved, set on the chain's own copy of the effect the
    /// same way (a clone of the effect every block allocated on the audio thread; REVIEW 295).
    pub fn automate(&mut self, uid: u64, e: &Effect, path: &str, v: f32) -> Option<bool> {
        let i = self.slots.iter().position(|s| s.uid == uid)?;
        if self.procs[i].0.set_auto(e, path, v) || self.procs[i].0.update(e) {
            if !self.slots[i].effect.set_auto_param(path, v) {
                self.slots[i].effect.clone_from(e);
            }
            Some(true)
        } else {
            Some(false)
        }
    }

    /// Take a processor the effect builder made for instance `uid` with settings `e`: the
    /// running one copies its settings (keeping its sound) or, if it can't, is replaced.
    /// Returns what is left over, to be dropped off the audio thread.
    pub fn take_built(&mut self, tag: BuildTag, e: Effect, fresh: Box<dyn Processor>) -> Result<Box<dyn Processor>, (Effect, Box<dyn Processor>)> {
        let Some(i) = self.slots.iter().position(|s| s.uid == tag.uid) else {
            return Err((e, fresh));
        };
        // a copy for the reserve (asked for when it was empty; ISSUES #765): kept when it still
        // fits and the reserve is still empty, never taken as an answer
        if tag.refill {
            let fits = e.holds_lists() && e.same_shape(&self.slots[i].effect);
            if let Some(r) = self.reserves.get_mut(i)
                && fits
                && r.is_none()
            {
                *r = Some(e);
                return Err((Effect::Amplify { gain_db: 0.0 }, fresh));
            }
            return Err((e, fresh));
        }
        // only the answer to the latest request, at this chain's rate (REVIEW item 310); an
        // older answer's effect becomes the spare, so the next request needs no copy (#352)
        // the answer to the latest request, or to the one it replaced (still out when the latest
        // went: taken, unless the latest's came first; ISSUES #749)
        let latest = self.asked.get(i) == Some(&tag.seq);
        let earlier = !latest && tag.seq != 0 && self.replaced.get(i) == Some(&tag.seq);
        if (tag.rate - self.rate).abs() > 0.5 || !(latest || earlier) {
            // only one of the slot's shape: one from before a band was added fails the next
            // request's copy and was cloned on every block (ISSUES.md #592); a second one goes
            // to the reserve a lost answer's request takes (ISSUES #749)
            let fits = e.holds_lists() && e.same_shape(&self.slots[i].effect);
            for x in [self.spares.get_mut(i), self.reserves.get_mut(i)].into_iter().flatten() {
                if fits && x.is_none() {
                    *x = Some(e);
                    return Err((Effect::Amplify { gain_db: 0.0 }, fresh));
                }
            }
            return Err((e, fresh));
        }
        if latest {
            self.asked[i] = 0;
        }
        // either way the replaced request's answer can't come after this one (it would bring
        // older settings back)
        if let Some(r) = self.replaced.get_mut(i) {
            *r = 0;
        }
        let old = std::mem::replace(&mut self.slots[i].effect, e);
        // the copy replaced is the next spare, or the reserve (never freed here, REVIEW item 295)
        if old.holds_lists() && self.spares.get(i).is_some_and(|x| x.is_none()) {
            self.spares[i] = Some(old);
        } else if old.holds_lists() && self.reserves.get(i).is_some_and(|x| x.is_none()) {
            self.reserves[i] = Some(old);
        } else {
            drop_effect_later(old);
        }
        let mut fresh = fresh;
        if self.procs[i].0.retune_mut(fresh.as_mut()) {
            Ok(fresh)
        } else {
            // a new plug-in instance plays from here: open editors look again. Raised only in
            // `make` (on the builder's thread, before this swap), an editor that looked in
            // between kept the old instance and never looked again (ISSUES.md #342)
            if matches!(self.slots[i].effect, Effect::Plugin { .. }) {
                PLUGIN_ERA.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            Ok(std::mem::replace(&mut self.procs[i].0, fresh))
        }
    }

    /// Hold `dry` back by the chain's latency, so a rack Mix below 100 % blends the dry sound
    /// with the effects' output in step (blended undelayed, a 512-frame plug-in at 50 % made a
    /// comb filter; REVIEW item 47).
    pub fn delay_dry(&mut self, dry: &mut [Vec<f32>]) {
        let lat = self.latency();
        if lat == 0 {
            return;
        }
        // more channels than prepared (a many-channel file): made here, once
        if self.rack_dry.len() < dry.len() {
            self.rack_dry.resize_with(dry.len(), || std::iter::repeat_n(0.0, lat).collect());
        }
        // old sound from before a Stop or a stretch at 100 % never comes back (REVIEW 304)
        if std::mem::take(&mut self.rack_dry_stale) {
            for q in self.rack_dry.iter_mut() {
                q.iter_mut().for_each(|v| *v = 0.0);
            }
        }
        // a latency changed in a plug-in's own window: the line takes the new length (shorter
        // drops the oldest; longer adds silence first)
        if self.rack_dry_lat != lat {
            for q in self.rack_dry.iter_mut() {
                while q.len() > lat {
                    q.pop_front();
                }
                while q.len() < lat {
                    q.push_front(0.0);
                }
            }
            self.rack_dry_lat = lat;
        }
        // out first, then in: the line never holds more than its length (REVIEW item 294)
        for (d, q) in dry.iter_mut().zip(self.rack_dry.iter_mut()) {
            for x in d.iter_mut() {
                let out = q.pop_front().unwrap_or(0.0);
                q.push_back(*x);
                *x = out;
            }
        }
    }

    /// How many frames late the chain's output comes: the sum of its effects' latencies.
    pub fn latency(&self) -> usize {
        self.procs.iter().map(|(p, _)| p.latency()).sum()
    }
    /// Bring the chain in line with slots, keeping unchanged processors (and their state).
    pub fn update(&mut self, slots: &[EffectSlot], rate: f32) {
        self.update_keeping(slots, rate);
        self.fill_spares();
        self.prepare_dry();
    }

    /// The dry lines sized here, on the interface thread, with room for one more frame than
    /// the latency: the audio callback only rotates them (REVIEW item 294). The rack's line for
    /// two channels, each part-wet latent slot's too; what a line holds stays when its length
    /// is unchanged (REVIEW item 23).
    fn prepare_dry(&mut self) {
        let fit = |q: &mut std::collections::VecDeque<f32>, lat: usize| {
            if q.len() != lat {
                q.clear();
                q.resize(lat, 0.0);
            }
            q.reserve(1);
        };
        let lat = self.latency();
        if lat > 0 {
            let n = self.rack_dry.len().max(2);
            self.rack_dry.resize_with(n, std::collections::VecDeque::new);
            for q in self.rack_dry.iter_mut() {
                fit(q, lat);
            }
            self.rack_dry_lat = lat;
        }
        for (i, (p, mix)) in self.procs.iter().enumerate() {
            let l = p.latency();
            if *mix >= 0.999 || l == 0 {
                continue;
            }
            if self.dry_delay.len() <= i {
                self.dry_delay.resize_with(i + 1, Vec::new);
            }
            let held = &mut self.dry_delay[i];
            if held.is_empty() {
                held.resize_with(2, std::collections::VecDeque::new);
            }
            for q in held.iter_mut() {
                fit(q, l);
            }
        }
    }

    /// Every processor's buffers made for `channels` channels, here (the interface thread):
    /// a file with other than two channels then sizes nothing on its first block played
    /// (see `Processor::prepare`, ISSUES.md #641).
    pub fn prepare(&mut self, channels: usize) {
        for (p, _) in self.procs.iter_mut() {
            p.prepare(channels);
        }
    }

    /// The rack's dry line was not fed this block (see `rack_dry_stale`).
    pub fn dry_unfed(&mut self) {
        self.rack_dry_stale = true;
    }

    /// A spare copy for each slot whose effect holds lists (see `spares`; interface thread).
    fn fill_spares(&mut self) {
        // a change made here outdates every build asked for before it (REVIEW item 310)
        self.asked.clear();
        self.asked.resize(self.slots.len(), 0);
        self.asked_at.clear();
        self.asked_at.resize(self.slots.len(), None);
        self.replaced.clear();
        self.replaced.resize(self.slots.len(), 0);
        self.spares.resize_with(self.slots.len(), || None);
        self.reserves.resize_with(self.slots.len(), || None);
        for (sp, s) in self.spares.iter_mut().chain(self.reserves.iter_mut()).zip(self.slots.iter().chain(self.slots.iter())) {
            let fits = sp.as_ref().is_some_and(|x| x.same_shape(&s.effect));
            if s.effect.holds_lists() && !fits {
                *sp = Some(s.effect.clone());
            } else if !s.effect.holds_lists() {
                *sp = None;
            }
        }
    }

    /// Refill every empty reserve of a slot with lists from the slot's own settings (interface
    /// thread only: it copies). A lost answer's request takes the reserve and the builder sends a
    /// copy back with its answer, but whatever takes that answer off the queue (a scrub's
    /// temporary cache) takes the copy too, and the lane froze with neither spare nor reserve
    /// (ISSUES #781). True when one was made.
    pub fn top_up_reserves(&mut self) -> bool {
        let mut made = false;
        for (r, s) in self.reserves.iter_mut().zip(&self.slots) {
            if r.is_none() && s.effect.holds_lists() {
                *r = Some(s.effect.clone());
                made = true;
            }
        }
        made
    }

    /// For tests: the slot's reserve emptied, as a lost answer and its lost refill copy leave it.
    #[cfg(test)]
    pub fn lose_reserve(&mut self, uid: u64) {
        if let Some(i) = self.slots.iter().position(|s| s.uid == uid) {
            self.reserves[i] = None;
        }
    }

    /// For tests: whether the slot holds a reserve copy.
    #[cfg(test)]
    pub fn has_reserve(&self, uid: u64) -> bool {
        self.slots.iter().position(|s| s.uid == uid).is_some_and(|i| self.reserves.get(i).is_some_and(|r| r.is_some()))
    }

    /// Ask the effect builder for a processor of slot `uid` with settings `e` (its processor
    /// can't take them in place). The slot's spare carries the settings when it can, so
    /// nothing is copied on the audio thread. False when the builder is not running or full.
    pub fn request_rebuild(&mut self, uid: u64, e: &Effect, rate: f32) -> bool {
        let Some(i) = self.slots.iter().position(|s| s.uid == uid) else {
            return false;
        };
        // one build out at a time for any effect, not one a block: a lane moving each block asked
        // for a processor a block, the builder fell behind (a reverb takes a while to make), its
        // queue filled, and what it could not take was freed here, on the audio thread (ISSUES
        // #800). Refused, the lane asks again next block, so the newest settings follow the answer
        if !e.holds_lists()
            && self.asked.get(i).is_some_and(|a| *a != 0)
            && !self.asked_at.get(i).copied().flatten().is_some_and(|t| t.elapsed() >= lost_after())
        {
            return false;
        }
        let mut spare = self.spares.get_mut(i).and_then(|x| x.take());
        // no spare while a build is out: wait for its answer (it brings the copy back) rather
        // than copying the effect here on every block (ISSUES.md #352); asked again next block.
        // Waited past `LOST_AFTER`, the answer is taken as lost: asked again with the reserve
        // copy (never a copy made here), when there is one (ISSUES #593, #749)
        if spare.is_none() && e.holds_lists() && self.asked.get(i).is_some_and(|a| *a != 0) {
            let lost = self.asked_at.get(i).copied().flatten().is_some_and(|t| t.elapsed() >= lost_after());
            if !lost {
                return false;
            }
            match self.reserves.get_mut(i).and_then(|r| r.take()) {
                Some(r) => spare = Some(r),
                None => return false,
            }
        }
        let msg = match spare {
            Some(mut sp) => {
                if sp.copy_numbers_from(e) {
                    sp
                } else {
                    self.spares[i] = Some(sp);
                    e.clone()
                }
            }
            None => e.clone(),
        };
        let Some(asked) = self.asked.get_mut(i) else {
            drop_effect_later(msg);
            return false;
        };
        // an empty reserve (a lost answer's request took it, or its copy was lost) is refilled
        // by the builder, which sends a copy back with the answer (ISSUES #765)
        let refill = self.reserves.get(i).is_some_and(|r| r.is_none()) && e.holds_lists();
        let tag = BuildTag { uid, rate, seq: next_build_seq(), refill };
        match send_build(tag, msg) {
            Ok(()) => {
                // the request still out is replaced, not forgotten: its answer is still taken
                if let Some(r) = self.replaced.get_mut(i) {
                    *r = if *asked != 0 { *asked } else { 0 };
                }
                *asked = tag.seq;
                if let Some(t) = self.asked_at.get_mut(i) {
                    *t = Some(std::time::Instant::now());
                }
                true
            }
            Err(back) => {
                if let Some(x) = self.spares.get_mut(i)
                    && x.is_none()
                    && back.holds_lists()
                {
                    *x = Some(back);
                }
                false
            }
        }
    }

    fn update_keeping(&mut self, slots: &[EffectSlot], rate: f32) {
        // the lanes apply their values again on top of what the interface set
        self.auto_last.clear();
        // what each part-wet slot's dry line holds stays when the same instance with the same
        // latency is still at that place: clearing it gapped the dry sound by the latency on
        // every update (REVIEW item 23)
        let before: Vec<(u64, usize)> = self.slots.iter().zip(&self.procs).map(|(s, p)| (s.uid, p.0.latency())).collect();
        let held = std::mem::take(&mut self.dry_delay);
        let rebuilt = (rate - self.rate).abs() > 0.5;
        self.update_slots(slots, rate);
        if rebuilt {
            return;
        }
        self.dry_delay = held
            .into_iter()
            .enumerate()
            .map(|(i, d)| match (before.get(i), self.slots.get(i), self.procs.get(i)) {
                (Some(&(uid, lat)), Some(s), Some(p)) if s.uid == uid && p.0.latency() == lat => d,
                _ => Vec::new(),
            })
            .collect();
    }

    fn update_slots(&mut self, slots: &[EffectSlot], rate: f32) {
        let en: Vec<&EffectSlot> = slots.iter().filter(|s| s.enabled).collect();
        if (rate - self.rate).abs() > 0.5 {
            *self = Chain::build(slots, rate);
            return;
        }
        let moved = en.iter().zip(&self.slots).any(|(a, b)| a.uid != b.uid);
        if en.len() != self.procs.len() || moved {
            // an effect was added, removed, bypassed or moved: keep the running processors of
            // the others, each with its own slot (a plug-in keeps its instance, sound and
            // settings), build only new ones
            let mut old: Vec<Option<(Box<dyn Processor>, f32)>> = std::mem::take(&mut self.procs)
                .into_iter()
                .map(Some)
                .collect();
            let old_slots = std::mem::take(&mut self.slots);
            let same = |a: &EffectSlot, b: &EffectSlot| match (&a.effect, &b.effect) {
                (Effect::Plugin { id: x, .. }, Effect::Plugin { id: y, .. }) => x == y,
                (x, y) => std::mem::discriminant(x) == std::mem::discriminant(y),
            };
            for s in &en {
                // its own instance first (by uid), then one with the same settings, then the same kind
                let pick = (0..old.len())
                    .find(|&j| old[j].is_some() && old_slots[j].uid == s.uid)
                    .or_else(|| (0..old.len()).find(|&j| old[j].is_some() && old_slots[j] == **s))
                    .or_else(|| {
                        (0..old.len()).find(|&j| old[j].is_some() && same(&old_slots[j], s))
                    });
                let proc = match pick.and_then(|j| old[j].take().map(|p| (j, p))) {
                    Some((j, (mut p, _))) => {
                        if old_slots[j] != **s && !p.update(&s.effect) {
                            let fresh = s.effect.make(rate);
                            if !p.retune(fresh.as_ref()) {
                                p = fresh;
                            }
                        }
                        p
                    }
                    None => s.effect.make(rate),
                };
                self.procs.push((proc, s.mix.clamp(0.0, 1.0)));
                self.slots.push((*s).clone());
            }
            return;
        }
        for (i, s) in en.iter().enumerate() {
            if self.slots[i] == **s {
                continue;
            }
            let same_kind =
                std::mem::discriminant(&self.slots[i].effect) == std::mem::discriminant(&s.effect);
            if !(same_kind && self.procs[i].0.update(&s.effect)) {
                let fresh = s.effect.make(rate);
                if !(same_kind && self.procs[i].0.retune(fresh.as_ref())) {
                    self.procs[i].0 = fresh;
                }
            }
            self.procs[i].1 = s.mix.clamp(0.0, 1.0);
            self.slots[i] = (*s).clone();
        }
    }
    /// Forget what the effects still hold (reverb and delay tails, filter memory), so audio
    /// from before a stop or a jump of the playhead can never be heard again. Built-in effects
    /// start over fresh; plug-ins (whose inner state is their own) are run on silence until
    /// their tail has died away, and that output is thrown away. UI thread.
    pub fn flush(&mut self) {
        // the dry lines hold silence again, keeping their room (REVIEW items 294, 304)
        for q in self.dry_delay.iter_mut().flatten().chain(self.rack_dry.iter_mut()) {
            q.iter_mut().for_each(|v| *v = 0.0);
        }
        self.rack_dry_stale = false;
        let rate = self.rate;
        let mut quiet: Vec<usize> = vec![];
        for (i, s) in self.slots.iter().enumerate() {
            if matches!(s.effect, Effect::Plugin { .. }) {
                quiet.push(i);
            } else if let Some(p) = self.procs.get_mut(i) {
                p.0 = s.effect.make(rate);
            }
        }
        for i in quiet {
            let Some((p, _)) = self.procs.get_mut(i) else {
                continue;
            };
            let total = p.tail().clamp(rate as usize / 2, rate as usize * 4);
            let mut buf = vec![vec![0.0f32; 1024]; 2];
            let mut done = 0;
            while done < total {
                for c in buf.iter_mut() {
                    c.iter_mut().for_each(|v| *v = 0.0);
                }
                p.process(&mut buf);
                done += 1024;
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.procs.is_empty()
    }
    /// Take `slot` as the settings of running effect `nth` without sending anything to its
    /// processor: for edits the processor already has (made in its own plug-in window), so the
    /// next `update` finds nothing to change. Only for the same plug-in.
    pub fn adopt_slot(&mut self, nth: usize, slot: &EffectSlot) -> bool {
        let same = match (self.slots.get(nth).map(|s| &s.effect), &slot.effect) {
            (Some(Effect::Plugin { id: a, .. }), Effect::Plugin { id: b, .. }) => a == b,
            _ => false,
        };
        if same {
            self.slots[nth] = slot.clone();
        }
        same
    }

    /// The readings of the first meter in the chain (a dialog's preview; REVIEW item 130).
    pub fn readings(&self) -> Option<std::sync::Arc<crate::fx3::Readings>> {
        self.procs.iter().find_map(|p| crate::fx3::readings_of(p.0.as_ref()))
    }

    /// The processor running the `nth` enabled slot, when that slot is `slot`.
    pub fn proc_for(&mut self, nth: usize, slot: &EffectSlot) -> Option<&mut Box<dyn Processor>> {
        let same = match (self.slots.get(nth).map(|s| &s.effect), &slot.effect) {
            (Some(Effect::Plugin { id: a, .. }), Effect::Plugin { id: b, .. }) => a == b,
            _ => false,
        };
        if same {
            self.procs.get_mut(nth).map(|p| &mut p.0)
        } else {
            None
        }
    }
    pub fn process(&mut self, buf: &mut [Vec<f32>]) {
        if self.procs.is_empty() {
            return;
        }
        // broken samples (NaN, infinity: a damaged float file, a misbehaving plug-in) would
        // stick in filter and reverb memory and silence everything after them; they go in
        // and come out as silence instead
        let clean = |buf: &mut [Vec<f32>]| {
            for c in buf.iter_mut() {
                for s in c.iter_mut() {
                    if !s.is_finite() {
                        *s = 0.0;
                    }
                }
            }
        };
        clean(buf);
        self.process_inner(buf);
        clean(buf);
    }

    fn process_inner(&mut self, buf: &mut [Vec<f32>]) {
        for (i, (p, mix)) in self.procs.iter_mut().enumerate() {
            if *mix >= 0.999 {
                p.process(buf);
            } else {
                self.dry.resize(buf.len(), vec![]);
                for (d, b) in self.dry.iter_mut().zip(buf.iter()) {
                    d.clear();
                    d.extend_from_slice(b);
                }
                p.process(buf);
                // an effect that delays its sound: the dry part waits as long
                let lat = p.latency();
                if lat > 0 {
                    if self.dry_delay.len() <= i {
                        self.dry_delay.resize_with(i + 1, Vec::new);
                    }
                    let held = &mut self.dry_delay[i];
                    if held.len() < buf.len() {
                        held.resize_with(buf.len(), || std::iter::repeat_n(0.0, lat).collect());
                    }
                    // the latency changed in the plug-in's own window (`adopt_slot` keeps the
                    // line): the line takes the new length, so dry and wet stay in step
                    // (REVIEW item 52). Shorter drops the oldest; longer adds silence first.
                    for q in held.iter_mut() {
                        while q.len() > lat {
                            q.pop_front();
                        }
                        while q.len() < lat {
                            q.push_front(0.0);
                        }
                    }
                    // out first, then in: never past the room made for it (REVIEW item 294)
                    for (d, q) in self.dry.iter_mut().zip(held.iter_mut()) {
                        for x in d.iter_mut() {
                            let out = q.pop_front().unwrap_or(0.0);
                            q.push_back(*x);
                            *x = out;
                        }
                    }
                }
                let m = *mix;
                for (d, b) in self.dry.iter().zip(buf.iter_mut()) {
                    for (x, y) in d.iter().zip(b.iter_mut()) {
                        *y = *x * (1.0 - m) + *y * m;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- processors

/// Lets a processor be recognised by its concrete type (for [`Processor::retune`]).
pub trait AsAny {
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}
impl<T: std::any::Any> AsAny for T {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub trait Processor: Send + AsAny {
    /// Process planar audio in place. Every channel has the same length.
    fn process(&mut self, buf: &mut [Vec<f32>]);
    /// How many frames late the output comes (look-ahead, FFT frames), for delay compensation.
    fn latency(&self) -> usize {
        0
    }
    /// Take new settings without rebuilding (keeps tails and plug-in state). False = rebuild.
    fn update(&mut self, _e: &Effect) -> bool {
        false
    }
    /// Take one automated setting (`path` of `e`, now `v`) alone, if this processor can: a
    /// plug-in then gets that one setting instead of all of them every block (ISSUES.md
    /// #481). False = use `update`.
    fn set_auto(&mut self, _e: &Effect, _path: &str, _v: f32) -> bool {
        false
    }
    /// Size the buffers kept per channel for `channels` channels, here, off the audio thread
    /// (`Effect::make` runs on the effect builder's thread or the interface's): the first
    /// block played then allocates nothing (ISSUES.md #417). `process` still sizes them for
    /// another channel count.
    fn prepare(&mut self, _channels: usize) {}
    /// Take the settings of `fresh` (the same effect just built with new settings) and keep
    /// this one's sound: reverb and delay tails, filter memory, envelope followers. This is
    /// what makes automated effect settings glide: rebuilding on every change emptied a
    /// reverb, so it fell silent for as long as its settings moved. False = rebuild.
    /// `retune` with the fresh processor lent mutably: what the playing one lets go of (an old
    /// filter kernel) can go into it, and is freed with it off the audio thread (ISSUES #800).
    fn retune_mut(&mut self, fresh: &mut dyn Processor) -> bool {
        self.retune(fresh)
    }
    fn retune(&mut self, _fresh: &dyn Processor) -> bool {
        false
    }
    /// A hosted plug-in's own editor and state reader, driving this very (playing) instance.
    /// UI thread. `None` for built-in effects.
    fn live_editor(&mut self) -> Option<LiveEditor> {
        None
    }
    /// The instance already holds this saved state (read from it), so a slot that now stores it
    /// must not load it again.
    fn adopt_state(&mut self, _s: &[u8]) {}
    /// How many samples the effect keeps ringing after the input stops.
    fn tail(&self) -> usize {
        0
    }
}

struct Gain {
    g: f32,
}
impl Processor for Gain {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Gain>() else {
            return false;
        };
        self.g = f.g;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                *s *= self.g;
            }
        }
    }
}

struct FilterChain {
    filters: Vec<Biquad>,
    state: Vec<Vec<BqState>>,
    gain: f32,
}
impl Processor for FilterChain {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<FilterChain>() else {
            return false;
        };
        if f.filters.len() != self.filters.len() {
            return false;
        }
        self.filters.clone_from(&f.filters);
        self.gain = f.gain;
        true
    }
    fn prepare(&mut self, channels: usize) {
        if self.state.len() < channels {
            self.state.resize(channels, vec![BqState::default(); self.filters.len()]);
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if self.state.len() < buf.len() {
            self.state
                .resize(buf.len(), vec![BqState::default(); self.filters.len()]);
        }
        for (ci, c) in buf.iter_mut().enumerate() {
            let st = &mut self.state[ci];
            for s in c.iter_mut() {
                let mut x = *s;
                for (f, z) in self.filters.iter().zip(st.iter_mut()) {
                    x = z.run(f, x);
                }
                *s = x * self.gain;
            }
        }
    }
}

#[derive(Clone, Copy)]
enum DynMode {
    Compress { threshold: f32, ratio: f32 },
    Gate { threshold: f32, floor: f32 },
}

struct Dynamics {
    mode: DynMode,
    att: f32,
    rel: f32,
    env: f32,
    gain: f32,
    makeup: f32,
}
impl Processor for Dynamics {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Dynamics>() else {
            return false;
        };
        self.mode = f.mode;
        self.att = f.att;
        self.rel = f.rel;
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        for i in 0..n {
            let lvl = buf.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max);
            // peak envelope follower
            let k = if lvl > self.env { self.att } else { self.rel };
            self.env = lvl + k * (self.env - lvl);
            let env_db = db(self.env);
            let target = match self.mode {
                DynMode::Compress { threshold, ratio } => {
                    if env_db > threshold {
                        undb((threshold + (env_db - threshold) / ratio) - env_db)
                    } else {
                        1.0
                    }
                }
                DynMode::Gate { threshold, floor } => {
                    if env_db > threshold {
                        1.0
                    } else {
                        floor
                    }
                }
            };
            let k2 = if target < self.gain {
                self.att
            } else {
                self.rel
            };
            self.gain = target + k2 * (self.gain - target);
            let g = self.gain * self.makeup;
            for c in buf.iter_mut() {
                c[i] *= g;
            }
        }
    }
}

struct Limiter {
    ceiling: f32,
    boost: f32,
    rel: f32,
    gain: f32,
}
impl Processor for Limiter {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Limiter>() else {
            return false;
        };
        self.ceiling = f.ceiling;
        self.boost = f.boost;
        self.rel = f.rel;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        for i in 0..n {
            let lvl = buf
                .iter()
                .map(|c| (c[i] * self.boost).abs())
                .fold(0.0f32, f32::max);
            let need = if lvl * self.gain > self.ceiling {
                self.ceiling / lvl.max(1e-9)
            } else {
                1.0
            };
            if need < self.gain {
                self.gain = need;
            } else {
                self.gain = need + self.rel * (self.gain - need);
            }
            for c in buf.iter_mut() {
                c[i] = (c[i] * self.boost * self.gain).clamp(-self.ceiling, self.ceiling);
            }
        }
    }
}

/// A value too small to hear, kept as zero: a decaying feedback tail never sinks into the
/// subnormal range, where x86 maths runs 10-100 times slower (REVIEW item 50).
#[inline]
pub(crate) fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1e-20 { 0.0 } else { x }
}

/// The samples a delay line keeps room for: `secs` at `rate` (an automated delay time then
/// changes the line's length within that room, never allocating on the audio thread:
/// ISSUES.md #416).
pub(crate) fn line_room(rate: f32, secs: f32) -> usize {
    let n = (rate.max(1.0) * secs) as f64;
    if n.is_finite() { (n as usize).clamp(1, 1 << 24) } else { 1 }
}

/// How fast a delay time, a pre-delay or a level follows a new value: about 30 ms. Moved by
/// automation each block, these jumped and clicked (ISSUES #801).
pub(crate) fn glide_coef(rate: f32) -> f32 {
    1.0 - (-1.0 / (0.03 * rate.max(1.0))).exp()
}

/// `now` a step toward `target` (`glide_coef`), never more than `most` (a delay read head moving
/// at most one sample a sample: its pitch between none and an octave up, never a jump).
#[inline]
pub(crate) fn glide(now: &mut f32, target: f32, k: f32, most: f32) {
    *now += ((target - *now) * k).clamp(-most, most);
}

/// `line` read `d` samples (between samples, linearly) behind position `w`. At a whole `d` it
/// reads exactly that sample.
#[inline]
pub(crate) fn read_behind(line: &[f32], w: usize, d: f32) -> f32 {
    let len = line.len();
    if len == 0 {
        return 0.0;
    }
    let p = (w as f64 - d as f64).rem_euclid(len as f64);
    let i0 = (p as usize).min(len - 1);
    let f = (p - i0 as f64) as f32;
    let a = line[i0];
    if f == 0.0 {
        return a;
    }
    a * (1.0 - f) + line[(i0 + 1) % len] * f
}

/// A delay line whose delay glides to a new length instead of jumping (ISSUES #801): the line
/// keeps all its room, and the read head follows the delay asked for (`set`) smoothly, reading
/// between samples. A delay held still reads exactly what a line of that length did.
pub(crate) struct GlideLine {
    buf: Vec<f32>,
    w: usize,
    now: f32,
    target: f32,
}

impl GlideLine {
    /// A line with `room` samples (made here, never in the audio callback), at `delay`.
    pub fn new(room: usize, delay: usize) -> GlideLine {
        let len = room.max(delay + 2).max(4);
        let d = (delay as f32).clamp(1.0, (len - 2) as f32);
        GlideLine { buf: vec![0.0; len], w: 0, now: d, target: d }
    }

    /// Glide to `delay` samples (held inside the line).
    pub fn set(&mut self, delay: usize) {
        self.target = (delay as f32).clamp(1.0, (self.buf.len() - 2) as f32);
    }

    /// This step's delayed sample (read before this step's `write`).
    #[inline]
    pub fn read(&mut self, k: f32) -> f32 {
        if self.now != self.target {
            glide(&mut self.now, self.target, k, 1.0);
            if (self.now - self.target).abs() < 1e-3 {
                self.now = self.target;
            }
        }
        read_behind(&self.buf, self.w, self.now)
    }

    #[inline]
    pub fn write(&mut self, v: f32) {
        self.buf[self.w] = v;
        self.w = (self.w + 1) % self.buf.len();
    }
}

struct DelayFx {
    len: usize,
    /// How long the lines are (see `line_room`): the longest time, so a new time glides within
    /// them (ISSUES #801).
    room: usize,
    fb: f32,
    mix: f32,
    /// `glide_coef` at its rate.
    k: f32,
    lines: Vec<GlideLine>,
}
impl Processor for DelayFx {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DelayFx>() else {
            return false;
        };
        self.fb = f.fb;
        self.mix = f.mix;
        // a new delay time glides there: what the line holds keeps playing, no jump (#801)
        self.len = f.len.max(1);
        for l in self.lines.iter_mut() {
            l.set(self.len);
        }
        true
    }
    fn prepare(&mut self, channels: usize) {
        while self.lines.len() < channels {
            self.lines.push(GlideLine::new(self.room, self.len));
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        while self.lines.len() < buf.len() {
            self.lines.push(GlideLine::new(self.room, self.len));
        }
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        for i in 0..n {
            for (c, line) in buf.iter_mut().zip(self.lines.iter_mut()) {
                let d = line.read(self.k);
                let x = c[i];
                line.write(flush_denormal(x + d * self.fb));
                c[i] = x + d * self.mix;
            }
        }
    }
}

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}
impl Comb {
    fn run(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let y = self.buf[self.idx];
        self.store = flush_denormal(y * (1.0 - damp) + self.store * damp);
        self.buf[self.idx] = flush_denormal(x + self.store * fb);
        self.idx = (self.idx + 1) % self.buf.len();
        y
    }
}
struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}
impl Allpass {
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.idx];
        let y = -x + b;
        self.buf[self.idx] = flush_denormal(x + b * 0.5);
        self.idx = (self.idx + 1) % self.buf.len();
        y
    }
}

pub(crate) struct Freeverb {
    combs: [Vec<Comb>; 2],
    alls: [Vec<Allpass>; 2],
    fb: f32,
    damp: f32,
    width: f32,
    mix: f32,
}
impl Freeverb {
    pub(crate) fn new(rate: f32, room: f32, damping: f32, width: f32, mix: f32) -> Self {
        let sc = rate / 44100.0;
        let ct = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        let at = [556, 441, 341, 225];
        let mk = |spread: usize| {
            (
                ct.iter()
                    .map(|&t| Comb {
                        buf: vec![0.0; (((t + spread) as f32) * sc).max(1.0) as usize],
                        idx: 0,
                        store: 0.0,
                    })
                    .collect::<Vec<_>>(),
                at.iter()
                    .map(|&t| Allpass {
                        buf: vec![0.0; (((t + spread) as f32) * sc).max(1.0) as usize],
                        idx: 0,
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let (c0, a0) = mk(0);
        let (c1, a1) = mk(23);
        Freeverb {
            combs: [c0, c1],
            alls: [a0, a1],
            fb: 0.7 + room * 0.28,
            damp: damping * 0.4,
            width,
            mix,
        }
    }
}
impl Processor for Freeverb {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Freeverb>() else {
            return false;
        };
        self.fb = f.fb;
        self.damp = f.damp;
        self.width = f.width;
        self.mix = f.mix;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        let nch = buf.len();
        let wet1 = self.mix * (self.width / 2.0 + 0.5);
        let wet2 = self.mix * ((1.0 - self.width) / 2.0);
        for i in 0..n {
            let input = buf.iter().map(|c| c[i]).sum::<f32>() * 0.015 / nch as f32 * 2.0;
            let mut outs = [0.0f32; 2];
            for (s, out) in outs.iter_mut().enumerate() {
                let mut acc = 0.0;
                for c in self.combs[s].iter_mut() {
                    acc += c.run(input, self.fb, self.damp);
                }
                for a in self.alls[s].iter_mut() {
                    acc = a.run(acc);
                }
                *out = acc;
            }
            if nch == 1 {
                buf[0][i] =
                    buf[0][i] * (1.0 - self.mix * 0.5) + (outs[0] + outs[1]) * 0.5 * self.mix;
            } else {
                for (ci, c) in buf.iter_mut().enumerate() {
                    let (a, b) = if ci % 2 == 0 {
                        (outs[0], outs[1])
                    } else {
                        (outs[1], outs[0])
                    };
                    c[i] = c[i] * (1.0 - self.mix * 0.5) + a * wet1 + b * wet2;
                }
            }
        }
    }
}

struct ModDelay {
    rate: f32,
    lfo_hz: f32,
    base: f32,
    depth: f32,
    /// The delay and the sweep's depth playing now: they glide to `base` and `depth` (moved,
    /// they jumped and clicked; ISSUES #801).
    base_now: f32,
    depth_now: f32,
    k: f32,
    fb: f32,
    mix: f32,
    phase: f32,
    /// A quarter second each, the longest sweep: the line keeps its length, so a new depth only
    /// moves where it is read.
    lines: Vec<Vec<f32>>,
    pos: usize,
}
impl ModDelay {
    /// The line's length: a quarter second (and the delay asked for, if longer).
    fn room(&self) -> usize {
        line_room(self.rate, 0.25).max((self.base + self.depth + 4.0) as usize + 1)
    }

    fn new(rate: f32, lfo_hz: f32, base_ms: f32, depth_ms: f32, fb: f32, mix: f32) -> Self {
        let (base, depth) = (base_ms / 1000.0 * rate, depth_ms / 1000.0 * rate);
        ModDelay {
            rate,
            lfo_hz,
            base,
            depth,
            base_now: base,
            depth_now: depth,
            k: glide_coef(rate),
            fb,
            mix,
            phase: 0.0,
            lines: vec![],
            pos: 0,
        }
    }
}
impl Processor for ModDelay {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<ModDelay>() else {
            return false;
        };
        if (f.rate - self.rate).abs() > 0.5 {
            return false;
        }
        self.lfo_hz = f.lfo_hz;
        // the delay and the depth glide to their new values (ISSUES #801)
        self.base = f.base;
        self.depth = f.depth;
        self.fb = f.fb;
        self.mix = f.mix;
        true
    }
    fn prepare(&mut self, channels: usize) {
        let room = self.room();
        while self.lines.len() < channels {
            self.lines.push(vec![0.0; room]);
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        // a quarter second: chorus and flanger sweeps move within it (ISSUES.md #416, #801)
        let room = self.room();
        while self.lines.len() < buf.len() {
            self.lines.push(vec![0.0; room]);
        }
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        let inc = 2.0 * PI * self.lfo_hz / self.rate;
        // the lines' own length (made at the room of their day): the position wraps at it
        let len = self.lines.iter().map(|l| l.len()).min().unwrap_or(room).max(1);
        self.pos %= len;
        let most = (len as f32 - 2.0).max(1.0);
        for i in 0..n {
            glide(&mut self.base_now, self.base, self.k, 1.0);
            glide(&mut self.depth_now, self.depth, self.k, 1.0);
            for (ci, (c, line)) in buf.iter_mut().zip(self.lines.iter_mut()).enumerate() {
                let ph = self.phase + ci as f32 * PI * 0.5;
                let d = (self.base_now + self.depth_now * (0.5 + 0.5 * ph.sin())).min(most);
                let delayed = read_behind(line, self.pos, d);
                let x = c[i];
                // flushed, so a fading feedback tail never runs on in denormals (ISSUES #418)
                line[self.pos] = flush_denormal(x + delayed * self.fb);
                c[i] = x * (1.0 - self.mix * 0.5) + delayed * self.mix;
            }
            self.pos = (self.pos + 1) % len;
            self.phase = (self.phase + inc) % (2.0 * PI);
        }
    }
}

struct Distort {
    drive: f32,
    mix: f32,
}
impl Processor for Distort {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Distort>() else {
            return false;
        };
        self.drive = f.drive;
        self.mix = f.mix;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let norm = 1.0 / self.drive.tanh().max(1e-6);
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                let w = (*s * self.drive).tanh() * norm;
                *s = *s * (1.0 - self.mix) + w * self.mix;
            }
        }
    }
}

struct Width {
    w: f32,
}
impl Processor for Width {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Width>() else {
            return false;
        };
        self.w = f.w;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() < 2 {
            return;
        }
        let (l, r) = buf.split_at_mut(1);
        for (a, b) in l[0].iter_mut().zip(r[0].iter_mut()) {
            let m = (*a + *b) * 0.5;
            let s = (*a - *b) * 0.5 * self.w;
            *a = m + s;
            *b = m - s;
        }
    }
}

// ---------------------------------------------------------------- offline processes

/// Run a chain over frames [a,b) of the data.
pub fn apply_chain(d: &mut AudioData, a: usize, b: usize, slots: &[EffectSlot]) {
    let mut chain = Chain::new(slots, d.rate as f32);
    if chain.is_empty() {
        return;
    }
    let (a, b) = d.span(a, b);
    // an effect that delays its sound (look-ahead, FFT frames) runs that much further, over the
    // audio after the range (silence past the end), and its result is taken that much later,
    // so the processed audio stays exactly where it was
    let lat = chain.latency();
    let total = (b - a) + lat;
    let block = 4096;
    let mut tmp: Vec<Vec<f32>> = vec![vec![]; d.channels()];
    let mut out: Vec<Vec<f32>> = vec![Vec::with_capacity(total); d.channels()];
    let mut pos = 0;
    while pos < total {
        let e = (pos + block).min(total);
        for (t, c) in tmp.iter_mut().zip(d.ch.iter()) {
            t.clear();
            let (from, to) = ((a + pos).min(c.len()), (a + e).min(c.len()));
            t.extend_from_slice(&c[from..to]);
            t.resize(e - pos, 0.0);
        }
        chain.process(&mut tmp);
        for (t, o) in tmp.iter().zip(out.iter_mut()) {
            o.extend_from_slice(t);
        }
        pos = e;
    }
    for (o, c) in out.iter().zip(d.ch.iter_mut()) {
        if let Some(src) = o.get(lat..lat + (b - a)) {
            c[a..b].copy_from_slice(src);
        }
    }
}

pub fn normalize(d: &mut AudioData, a: usize, b: usize, target_db: f32) {
    let (a, b) = d.span(a, b);
    let a = a.min(b);
    let peak =
        d.ch.iter()
            .flat_map(|c| c[a..b].iter())
            .fold(0.0f32, |m, s| m.max(s.abs()));
    if peak <= 1e-9 {
        return;
    }
    let g = undb(target_db) / peak;
    for c in d.ch.iter_mut() {
        for s in c[a..b].iter_mut() {
            *s *= g;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FadeCurve {
    Linear,
    Logarithmic,
    Cosine,
}

pub fn fade_gain(x: f32, curve: FadeCurve) -> f32 {
    let x = x.clamp(0.0, 1.0);
    match curve {
        FadeCurve::Linear => x,
        FadeCurve::Logarithmic => x * x,
        FadeCurve::Cosine => 0.5 - 0.5 * (PI * x).cos(),
    }
}

pub fn fade(d: &mut AudioData, a: usize, b: usize, fade_in: bool, curve: FadeCurve) {
    let (a, b) = d.span(a, b);
    let n = (b - a).max(1) as f32;
    for c in d.ch.iter_mut() {
        for (i, s) in c[a..b].iter_mut().enumerate() {
            let x = i as f32 / n;
            *s *= fade_gain(if fade_in { x } else { 1.0 - x }, curve);
        }
    }
}

pub fn invert(d: &mut AudioData, a: usize, b: usize) {
    let (a, b) = d.span(a, b);
    for c in d.ch.iter_mut() {
        for s in c[a..b].iter_mut() {
            *s = -*s;
        }
    }
}

pub fn reverse(d: &mut AudioData, a: usize, b: usize) {
    let (a, b) = d.span(a, b);
    for c in d.ch.iter_mut() {
        c[a..b].reverse();
    }
}

pub fn silence(d: &mut AudioData, a: usize, b: usize) {
    let (a, b) = d.span(a, b);
    for c in d.ch.iter_mut() {
        for s in c[a..b].iter_mut() {
            *s = 0.0;
        }
    }
}

pub fn remove_dc(d: &mut AudioData, a: usize, b: usize) {
    let (a, b) = d.span(a, b);
    if b <= a {
        return;
    }
    for c in d.ch.iter_mut() {
        let mean = c[a..b].iter().map(|v| *v as f64).sum::<f64>() / (b - a) as f64;
        for s in c[a..b].iter_mut() {
            *s -= mean as f32;
        }
    }
}

/// Change speed (and pitch) of [a,b) by `ratio` (>1 faster).
pub fn change_speed(d: &AudioData, a: usize, b: usize, ratio: f64) -> AudioData {
    // as far as Stretch goes, 1 when not a number: a ratio near 0 asked the resampler for
    // billions of samples and the allocation ended the program (ISSUES #422)
    let ratio = if ratio.is_finite() { ratio.clamp(1.0 / STRETCH_MAX, 1.0 / STRETCH_MIN) } else { 1.0 };
    let seg = d.slice(a, b);
    // pretend the segment was recorded at rate*ratio, then convert back to the file rate
    let virt_rate = ((d.rate as f64) * ratio).round().max(1.0) as u32;
    let mut s2 = seg.clone();
    s2.rate = virt_rate;
    let mut r = crate::audio::resample(&s2, d.rate);
    r.rate = d.rate;
    let rest = d.without(a, b);
    rest.inserted(a, &r)
}

pub fn match_loudness(d: &mut AudioData, a: usize, b: usize, target_db: f32) {
    let (a, b) = d.span(a, b);
    if b <= a {
        return;
    }
    let ms: f64 =
        d.ch.iter()
            .flat_map(|c| c[a..b].iter())
            .map(|v| (*v as f64) * (*v as f64))
            .sum::<f64>()
            / ((b - a) * d.channels()) as f64;
    if ms <= 1e-12 {
        return;
    }
    let cur = 10.0 * ms.log10() as f32 - 0.691;
    let g = undb(target_db - cur);
    for c in d.ch.iter_mut() {
        for s in c[a..b].iter_mut() {
            *s = (*s * g).clamp(-1.0, 1.0);
        }
    }
}

// ---------------------------------------------------------------- FFT helpers

pub fn hann(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / n as f32).cos())
        .collect()
}

/// Magnitude spectrum (linear) of one window starting at `start`.
pub struct Spectrum {
    fft: std::sync::Arc<crate::fft::Fft>,
    win: Vec<f32>,
    buf: Vec<num_complex::Complex<f32>>,
    pub n: usize,
}

impl Spectrum {
    pub fn new(n: usize) -> Self {
        Spectrum {
            fft: crate::fft::forward(n),
            win: hann(n),
            buf: vec![Default::default(); n],
            n,
        }
    }
    /// With a chosen window: 0 Blackman-Harris, 1 Hann, 2 Hamming, 3 Blackman, 4 rectangular.
    pub fn with_window(n: usize, window: u8) -> Self {
        let mut s = Spectrum::new(n);
        let m = (n.max(2) - 1) as f32;
        let tau = std::f32::consts::TAU;
        s.win = (0..n)
            .map(|i| {
                let x = i as f32 / m;
                match window {
                    0 => {
                        0.35875 - 0.48829 * (tau * x).cos() + 0.14128 * (2.0 * tau * x).cos()
                            - 0.01168 * (3.0 * tau * x).cos()
                    }
                    2 => 0.54 - 0.46 * (tau * x).cos(),
                    3 => 0.42 - 0.5 * (tau * x).cos() + 0.08 * (2.0 * tau * x).cos(),
                    4 => 1.0,
                    _ => 0.5 - 0.5 * (tau * x).cos(),
                }
            })
            .collect();
        s
    }
    pub fn mags(&mut self, src: &[f32], center: isize, out: &mut Vec<f32>) {
        let n = self.n;
        let start = center - n as isize / 2;
        for i in 0..n {
            let idx = start + i as isize;
            let v = if idx >= 0 && (idx as usize) < src.len() {
                src[idx as usize]
            } else {
                0.0
            };
            self.buf[i] = num_complex::Complex::new(v * self.win[i], 0.0);
        }
        self.fft.process(&mut self.buf);
        out.clear();
        // a full-scale sine reads 1.0 whatever the window (divide by the window's sum)
        let norm = 2.0 / self.win.iter().sum::<f32>().max(1e-6);
        out.extend(self.buf[..n / 2].iter().map(|c| c.norm() * norm));
    }
}

/// Averaged spectrum (dB) over [a,b) of channel samples.
pub fn average_spectrum(src: &[f32], a: usize, b: usize, n: usize) -> Vec<f32> {
    let mut sp = Spectrum::new(n);
    let mut acc = vec![0.0f32; n / 2];
    let mut tmp = Vec::new();
    let mut count = 0;
    let b = b.min(src.len());
    let mut pos = a as isize + n as isize / 2;
    let hop = (n / 2).max(1) as isize;
    loop {
        sp.mags(src, pos, &mut tmp);
        for (x, y) in acc.iter_mut().zip(tmp.iter()) {
            *x += y * y;
        }
        count += 1;
        pos += hop;
        if pos + (n as isize / 2) > b as isize || count > 2000 {
            break;
        }
    }
    acc.iter().map(|v| db((v / count as f32).sqrt())).collect()
}

#[derive(Clone, Debug)]
pub struct NoiseProfile {
    pub n: usize,
    pub mags: Vec<Vec<f32>>,
    pub rate: u32,
}

pub fn capture_noise(d: &AudioData, a: usize, b: usize) -> NoiseProfile {
    let n = 2048;
    let mut sp = Spectrum::new(n);
    let mut tmp = Vec::new();
    let (a, b) = d.span(a, b);
    let mags =
        d.ch.iter()
            .map(|c| {
                let mut acc = vec![0.0f32; n / 2];
                let mut count = 0usize;
                let mut pos = a as isize + n as isize / 2;
                while pos <= b as isize - n as isize / 2 || count == 0 {
                    sp.mags(c, pos, &mut tmp);
                    for (x, y) in acc.iter_mut().zip(tmp.iter()) {
                        *x += *y;
                    }
                    count += 1;
                    pos += (n / 4) as isize;
                    if count > 4000 {
                        break;
                    }
                }
                acc.iter().map(|v| v / count as f32).collect()
            })
            .collect();
    NoiseProfile {
        n,
        mags,
        rate: d.rate,
    }
}

/// Spectral subtraction noise reduction over [a,b).
pub fn noise_reduce(
    d: &mut AudioData,
    a: usize,
    b: usize,
    prof: &NoiseProfile,
    amount: f32,
    reduce_db: f32,
) {
    use num_complex::Complex;
    let n = prof.n;
    let hop = n / 4;
    let fwd = crate::fft::forward(n);
    let inv = crate::fft::inverse(n);
    let win = hann(n);
    let floor = undb(-reduce_db.abs());
    let (a, b) = d.span(a, b);
    if b <= a {
        return;
    }
    let len = b - a;
    let nchan = d.channels();
    if prof.mags.is_empty() {
        return;
    }
    // a profile captured at another sample rate: read it by frequency, not by bin number
    let ratio = if prof.rate > 0 {
        d.rate as f32 / prof.rate as f32
    } else {
        1.0
    };
    for ci in 0..nchan {
        let raw = &prof.mags[ci.min(prof.mags.len() - 1)];
        let rescaled: Vec<f32>;
        let noise: &Vec<f32> = if (ratio - 1.0).abs() > 1e-4 && !raw.is_empty() {
            rescaled = (0..raw.len())
                .map(|k| raw[((k as f32 * ratio).round() as usize).min(raw.len() - 1)])
                .collect();
            &rescaled
        } else {
            raw
        };
        let src: Vec<f32> = d.ch[ci][a..b].to_vec();
        let mut out = vec![0.0f32; len + n];
        let mut wsum = vec![0.0f32; len + n];
        let mut buf = vec![Complex::new(0.0f32, 0.0); n];
        let mut prev_gain = vec![1.0f32; n / 2 + 1];
        let mut pos: isize = -(n as isize) + hop as isize;
        while pos < len as isize {
            for i in 0..n {
                let idx = pos + i as isize;
                let v = if idx >= 0 && (idx as usize) < len {
                    src[idx as usize]
                } else {
                    0.0
                };
                buf[i] = Complex::new(v * win[i], 0.0);
            }
            fwd.process(&mut buf);
            let norm = 2.0 / (n as f32 * 0.5);
            for k in 0..=n / 2 {
                let mag = buf[k].norm() * norm;
                let nm = noise[k.min(noise.len() - 1)] * (1.0 + amount * 1.5);
                let mut g = if mag > 1e-12 {
                    ((mag - nm * amount.max(0.01)) / mag).max(0.0)
                } else {
                    0.0
                };
                g = g.max(floor);
                // temporal smoothing reduces musical noise
                g = 0.6 * g + 0.4 * prev_gain[k];
                prev_gain[k] = g;
                buf[k] *= g;
                if k > 0 && k < n / 2 {
                    buf[n - k] *= g;
                }
            }
            inv.process(&mut buf);
            for i in 0..n {
                let idx = pos + i as isize;
                if idx >= 0 && (idx as usize) < len {
                    out[idx as usize] += buf[i].re / n as f32 * win[i];
                    wsum[idx as usize] += win[i] * win[i];
                }
            }
            pos += hop as isize;
        }
        for i in 0..len {
            d.ch[ci][a + i] = if wsum[i] > 1e-6 {
                out[i] / wsum[i]
            } else {
                src[i]
            };
        }
    }
}

// ---------------------------------------------------------------- generators

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave {
    Sine,
    Square,
    Triangle,
    Sawtooth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoiseColor {
    White,
    Pink,
    Brown,
}

pub fn gen_tone(
    rate: u32,
    channels: usize,
    secs: f32,
    freq: f32,
    wave: Wave,
    amp_db: f32,
) -> AudioData {
    let n = (secs * rate as f32) as usize;
    let amp = undb(amp_db);
    let mut d = AudioData::new(rate, channels, n);
    for i in 0..n {
        // in f64: in f32 the phase lost its fraction after a minute (a buzz, ISSUES.md #415)
        let ph = (i as f64 * freq as f64 / rate.max(1) as f64).fract() as f32;
        let v = match wave {
            Wave::Sine => (2.0 * PI * ph).sin(),
            Wave::Square => {
                if ph < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Triangle => 4.0 * (ph - 0.5).abs() - 1.0,
            Wave::Sawtooth => 2.0 * ph - 1.0,
        } * amp;
        for c in d.ch.iter_mut() {
            c[i] = v;
        }
    }
    d
}

pub fn gen_noise(
    rate: u32,
    channels: usize,
    secs: f32,
    color: NoiseColor,
    amp_db: f32,
) -> AudioData {
    let n = (secs * rate as f32) as usize;
    let amp = undb(amp_db);
    let mut d = AudioData::new(rate, channels, n);
    let mut seed: u64 = 0x9E3779B97F4A7C15;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        ((seed >> 11) as f64 / (1u64 << 53) as f64) as f32 * 2.0 - 1.0
    };
    for c in d.ch.iter_mut() {
        let (mut b0, mut b1, mut b2, mut b3, mut b4, mut b5, mut b6) =
            (0f32, 0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
        let mut brown = 0.0f32;
        for s in c.iter_mut() {
            let w = rnd();
            let v = match color {
                NoiseColor::White => w,
                NoiseColor::Pink => {
                    b0 = 0.99886 * b0 + w * 0.0555179;
                    b1 = 0.99332 * b1 + w * 0.0750759;
                    b2 = 0.96900 * b2 + w * 0.153_852;
                    b3 = 0.86650 * b3 + w * 0.3104856;
                    b4 = 0.55000 * b4 + w * 0.5329522;
                    b5 = -0.7616 * b5 - w * 0.0168980;
                    let p = b0 + b1 + b2 + b3 + b4 + b5 + b6 + w * 0.5362;
                    b6 = w * 0.115926;
                    p * 0.11
                }
                NoiseColor::Brown => {
                    brown = (brown + w * 0.02).clamp(-1.0, 1.0) * 0.998;
                    brown * 3.0
                }
            };
            *s = v.clamp(-1.0, 1.0) * amp;
        }
    }
    d
}

// ---------------------------------------------------------------- statistics

pub fn stats(d: &AudioData, a: usize, b: usize) -> Vec<(String, Vec<String>)> {
    let (a, b) = d.span(a, b);
    let n = b.saturating_sub(a).max(1);
    let win = (d.rate as usize / 20).max(1);
    let mut rows: Vec<(String, Vec<String>)> = vec![
        ("Peak Amplitude".into(), vec![]),
        ("Possibly Clipped Samples".into(), vec![]),
        ("DC Offset".into(), vec![]),
        ("Minimum Sample Value".into(), vec![]),
        ("Maximum Sample Value".into(), vec![]),
        ("Total RMS Amplitude".into(), vec![]),
        ("Maximum RMS Amplitude".into(), vec![]),
        ("Minimum RMS Amplitude".into(), vec![]),
        ("Average RMS Amplitude".into(), vec![]),
        ("Integrated Loudness (approx.)".into(), vec![]),
    ];
    for c in &d.ch {
        let s = &c[a.min(c.len())..b];
        let (mn, mx) = s
            .iter()
            .fold((0.0f32, 0.0f32), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let peak = mn.abs().max(mx.abs());
        let clipped = s.iter().filter(|v| v.abs() >= 0.9999).count();
        let mean = s.iter().map(|v| *v as f64).sum::<f64>() / n as f64;
        let ms = s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / n as f64;
        let mut rmax = 0.0f64;
        let mut rmin = f64::MAX;
        let mut rsum = 0.0f64;
        let mut cnt = 0;
        for w in s.chunks(win) {
            let r = (w.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / w.len() as f64).sqrt();
            rmax = rmax.max(r);
            rmin = rmin.min(r);
            rsum += r;
            cnt += 1;
        }
        if cnt == 0 {
            rmin = 0.0;
        }
        let fdb = |v: f64| {
            if v <= 1e-9 {
                "-inf dB".to_string()
            } else {
                format!("{:.2} dB", 20.0 * v.log10())
            }
        };
        rows[0].1.push(fdb(peak as f64));
        rows[1].1.push(format!("{clipped}"));
        rows[2].1.push(format!("{:.4} %", mean * 100.0));
        rows[3].1.push(format!("{mn:.4}"));
        rows[4].1.push(format!("{mx:.4}"));
        rows[5].1.push(fdb(ms.sqrt()));
        rows[6].1.push(fdb(rmax));
        rows[7].1.push(fdb(rmin));
        rows[8]
            .1
            .push(fdb(if cnt > 0 { rsum / cnt as f64 } else { 0.0 }));
        rows[9].1.push(if ms > 1e-12 {
            format!("{:.1} LUFS", 10.0 * ms.log10() - 0.691)
        } else {
            "-inf".into()
        });
    }
    rows
}

// ---------------------------------------------------------------- curved fades

/// Fade with a power curve: gain = x^p (p < 1 fast start, p > 1 slow start).
pub fn fade_pow(d: &mut AudioData, a: usize, b: usize, fade_in: bool, p: f32) {
    let (a, b) = d.span(a, b);
    if b <= a {
        return;
    }
    let n = (b - a) as f32;
    for c in d.ch.iter_mut() {
        for (i, s) in c[a..b].iter_mut().enumerate() {
            let x = i as f32 / n;
            let x = if fade_in { x } else { 1.0 - x };
            *s *= x.clamp(0.0, 1.0).powf(p);
        }
    }
}

// ---------------------------------------------------------------- time stretch

/// Time stretch for music and voices alike, keeping pitch (output length = input length *
/// `alpha`): a phase vocoder with identity phase locking. Each frame (about 85 ms, 75 % overlap)
/// is analysed; every spectral peak's phase advances by its own measured frequency over the new
/// hop, and the bins around a peak keep their phase relation to it, so partials stay whole and
/// steady (no WSOLA "in and out" from grains that cancel). A sudden rise in the spectrum (a hit)
/// resets the phases to the analysed ones, so attacks stay sharp instead of smearing.
pub fn pv_stretch(src: &AudioData, alpha: f64) -> AudioData {
    use num_complex::Complex;
    let n_in = src.frames();
    let rate = src.rate;
    let chs = src.channels();
    if n_in == 0 || chs == 0 || !alpha.is_finite() || alpha <= 0.0 || (alpha - 1.0).abs() < 1e-6 {
        return src.clone();
    }
    let n = if rate > 64000 { 8192 } else { 4096 };
    let bins = n / 2 + 1;
    let hs = n / 4;
    let ha = hs as f64 / alpha;
    let n_out = (n_in as f64 * alpha).round() as usize;
    let half = n / 2;
    let win = hann(n);
    // the input padded by half a frame each side, so the first and last frames are centred on
    // the ends; the output is written with the same offset and cut back
    let at = |c: usize, i: usize| -> f32 {
        if i < half || i - half >= n_in {
            0.0
        } else {
            src.ch[c][i - half]
        }
    };
    let ipos: Vec<usize> = (0..n_out / hs + 2)
        .map(|m| (m as f64 * ha).round() as usize)
        .take_while(|&p| p < n_in + n)
        .collect();
    let frames = ipos.len();
    // channels go two to an FFT: one real in the real part, the other in the imaginary part
    let pairs = chs.div_ceil(2);
    let two_pi = std::f32::consts::TAU;
    let wrap = |x: f32| x - two_pi * (x / two_pi).round();
    let mut out = vec![vec![0.0f32; n_out + n + hs]; chs];
    let mut wsum = vec![0.0f32; n_out + n + hs];
    let mut prev_ph = vec![vec![0.0f32; bins]; chs];
    let mut syn_ph = vec![vec![0.0f32; bins]; chs];
    let mut prev_mono = vec![0.0f32; bins];
    let mut flux_avg = 0.0f32;
    let mut prev_ipos = 0usize;
    // frames go in blocks: the spectra of a block are worked out on all cores, the phases (each
    // frame's from the one before) in order, then the frames back to sound on all cores again.
    // Big blocks and at least EACH frames per thread: starting a thread (and its transform)
    // for two frames cost more than the frames, most of all on Linux
    const BLOCK: usize = 256;
    const EACH: usize = 8;
    let mut start = 0;
    while start < frames {
        let end = (start + BLOCK).min(frames);
        // 1. analysis: every channel's magnitudes and phases for each frame of the block
        let spectra: Vec<Vec<(Vec<f32>, Vec<f32>)>> = crate::par::map_min(
            end - start,
            EACH,
            || (crate::fft::forward(n), vec![Complex::new(0.0f32, 0.0); n]),
            |(fwd, buf), j| {
                let ip = ipos[start + j];
                let mut per: Vec<(Vec<f32>, Vec<f32>)> = Vec::with_capacity(chs);
                for p in 0..pairs {
                    let (c0, c1) = (2 * p, 2 * p + 1);
                    for i in 0..n {
                        let r = at(c0, ip + i) * win[i];
                        let im = if c1 < chs { at(c1, ip + i) * win[i] } else { 0.0 };
                        buf[i] = Complex::new(r, im);
                    }
                    fwd.process(buf);
                    let (mut m0, mut p0) = (vec![0.0f32; bins], vec![0.0f32; bins]);
                    let (mut m1, mut p1) = (vec![0.0f32; bins], vec![0.0f32; bins]);
                    for k in 0..bins {
                        let (x0, x1) = crate::fft::unpack_pair(buf, k);
                        m0[k] = x0.norm();
                        p0[k] = x0.arg();
                        m1[k] = x1.norm();
                        p1[k] = x1.arg();
                    }
                    per.push((m0, p0));
                    if c1 < chs {
                        per.push((m1, p1));
                    }
                }
                per
            },
        );
        // 2. the new phases, frame after frame
        let mut syn_block: Vec<Vec<Vec<f32>>> = Vec::with_capacity(end - start);
        for (j, spec) in spectra.iter().enumerate() {
            let m = start + j;
            let ipos_m = ipos[m];
            let step = ipos_m.saturating_sub(prev_ipos).max(1) as f32;
            // a hit: the summed spectrum rises well above its recent rise
            let mono: Vec<f32> = (0..bins).map(|k| spec.iter().map(|(mg, _)| mg[k]).sum::<f32>()).collect();
            let flux: f32 = mono.iter().zip(&prev_mono).map(|(a, b)| (a - b).max(0.0)).sum();
            let energy: f32 = mono.iter().sum::<f32>() + 1e-9;
            let hit = m > 0 && flux > 2.0 * flux_avg + 1e-6 && flux > 0.25 * energy;
            flux_avg = 0.9 * flux_avg + 0.1 * flux;
            prev_mono = mono;
            for c in 0..chs {
                let (mg, ph) = (&spec[c].0, &spec[c].1);
                if m == 0 || hit {
                    syn_ph[c].copy_from_slice(ph);
                } else {
                    let floor = mg.iter().cloned().fold(0.0f32, f32::max) * 1e-4;
                    let mut peaks: Vec<usize> = Vec::new();
                    for k in 2..bins - 2 {
                        if mg[k] > floor && mg[k] > mg[k - 1] && mg[k] >= mg[k + 1] && mg[k] > mg[k - 2] && mg[k] >= mg[k + 2] {
                            peaks.push(k);
                        }
                    }
                    if peaks.is_empty() {
                        syn_ph[c].copy_from_slice(ph);
                    } else {
                        let mut new_ph = vec![0.0f32; bins];
                        for (pi, &p) in peaks.iter().enumerate() {
                            let omega = two_pi * p as f32 / n as f32;
                            let dphi = wrap(ph[p] - prev_ph[c][p] - omega * step);
                            let inst = omega + dphi / step;
                            let peak_ph = syn_ph[c][p] + inst * hs as f32;
                            let lo = if pi == 0 { 0 } else { (peaks[pi - 1] + p) / 2 + 1 };
                            let hi = if pi + 1 == peaks.len() { bins - 1 } else { (p + peaks[pi + 1]) / 2 };
                            for k in lo..=hi {
                                new_ph[k] = peak_ph + (ph[k] - ph[p]);
                            }
                        }
                        syn_ph[c] = new_ph;
                    }
                }
                prev_ph[c].copy_from_slice(ph);
            }
            syn_block.push(syn_ph.clone());
            prev_ipos = ipos_m;
        }
        // 3. back to sound: the analysed magnitudes with the new phases, two channels an FFT
        let frames_out: Vec<Vec<Vec<f32>>> = crate::par::map_min(
            end - start,
            EACH,
            || (crate::fft::inverse(n), vec![Complex::new(0.0f32, 0.0); n]),
            |(inv, buf), j| {
                let (spec, syn) = (&spectra[j], &syn_block[j]);
                let mut res: Vec<Vec<f32>> = Vec::with_capacity(chs);
                for p in 0..pairs {
                    let (c0, c1) = (2 * p, 2 * p + 1);
                    let y = |c: usize, k: usize| -> Complex<f32> {
                        if c >= chs {
                            return Complex::new(0.0, 0.0);
                        }
                        let v = Complex::from_polar(spec[c].0[k], syn[c][k]);
                        // the DC and Nyquist bins of a real signal are real
                        if k == 0 || k == n / 2 { Complex::new(v.re, 0.0) } else { v }
                    };
                    let i_unit = Complex::new(0.0f32, 1.0);
                    for (k, v) in buf.iter_mut().enumerate().take(bins) {
                        *v = y(c0, k) + i_unit * y(c1, k);
                    }
                    for k in 1..n / 2 {
                        buf[n - k] = y(c0, k).conj() + i_unit * y(c1, k).conj();
                    }
                    inv.process(buf);
                    let scale = 1.0 / n as f32;
                    res.push((0..n).map(|i| buf[i].re * scale * win[i]).collect());
                    if c1 < chs {
                        res.push((0..n).map(|i| buf[i].im * scale * win[i]).collect());
                    }
                }
                res
            },
        );
        // 4. overlap-add
        for (j, fr) in frames_out.iter().enumerate() {
            let o = (start + j) * hs;
            for (c, samples) in fr.iter().enumerate() {
                for (i, v) in samples.iter().enumerate() {
                    if let Some(d) = out[c].get_mut(o + i) {
                        *d += v;
                    }
                }
            }
            for (i, &wv) in win.iter().enumerate().take(n) {
                if let Some(w) = wsum.get_mut(o + i) {
                    *w += wv * wv;
                }
            }
        }
        start = end;
    }
    for c in out.iter_mut() {
        for (i, s) in c.iter_mut().enumerate() {
            let w = wsum[i];
            if w > 1e-3 {
                *s /= w;
            }
        }
    }
    let ch = out.into_iter().map(|c| c.get(half..half + n_out).map(|s| s.to_vec()).unwrap_or_default()).collect();
    AudioData { rate, ch }
}

/// The delay the DeNoise family adds live, in ms at `rate` (its processor's latency).
pub fn denoise_delay_ms(rate: f32) -> u32 {
    let e = Effect::SpectralRepair { mode: 1, amount: 0.5, reduce_db: 12.0, cutoff_hz: 6000.0 };
    let lat = e.make(rate.max(1.0)).latency();
    (lat as f32 / rate.max(1.0) * 1000.0).round() as u32
}

/// The stretch ratios and pitch shifts the processes take (REVIEW item 127).
pub const STRETCH_MIN: f64 = 0.1;
pub const STRETCH_MAX: f64 = 10.0;
pub const PITCH_MAX_SEMIS: f64 = 48.0;

/// Replace [a,b) with a time-stretched version (`alpha` = new length / old length): the phase
/// vocoder ([`pv_stretch`]), which keeps music steady where WSOLA went in and out.
pub fn stretch_range(d: &AudioData, a: usize, b: usize, alpha: f64) -> AudioData {
    // within 0.1..10 whoever asks: a huge ratio sized the output without a limit (REVIEW 127)
    let alpha = if alpha.is_finite() { alpha.clamp(STRETCH_MIN, STRETCH_MAX) } else { 1.0 };
    let seg = pv_stretch(&d.slice(a, b), alpha);
    d.without(a, b).inserted(a, &seg)
}

/// Shift the pitch of [a,b) by `semis` semitones while keeping its length.
pub fn pitch_range(d: &AudioData, a: usize, b: usize, semis: f64) -> AudioData {
    // within four octaves: -500 semitones resampled 1 Hz to 48 kHz and asked for enormous memory
    // (REVIEW item 127)
    let semis = if semis.is_finite() { semis.clamp(-PITCH_MAX_SEMIS, PITCH_MAX_SEMIS) } else { 0.0 };
    let f = 2f64.powf(semis / 12.0);
    let seg = d.slice(a, b);
    let len = seg.frames();
    let stretched = pv_stretch(&seg, f);
    let mut tmp = stretched;
    tmp.rate = ((d.rate as f64) * f).round().max(1.0) as u32;
    let mut res = crate::audio::resample(&tmp, d.rate);
    res.rate = d.rate;
    for c in res.ch.iter_mut() {
        c.resize(len, 0.0);
    }
    d.without(a, b).inserted(a, &res)
}

// ---------------------------------------------------------------- rack settings shared by file, track and clip racks

/// The controls around a rack's slots: the power switch for all its effects, input/output
/// gain, dry/wet mix and (tracks) whether the rack sits before or after the fader.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RackOpts {
    pub power: bool,
    pub in_db: f32,
    pub out_db: f32,
    /// 0 = dry, 1 = wet.
    pub mix: f32,
    pub pre_fader: bool,
    /// Show the Input/Output/Mix controls in the panel.
    pub show_io: bool,
}

impl Default for RackOpts {
    fn default() -> Self {
        RackOpts {
            power: true,
            in_db: 0.0,
            out_db: 0.0,
            mix: 1.0,
            pre_fader: true,
            show_io: true,
        }
    }
}

impl RackOpts {
    /// True when the rack would not change the audio at all.
    pub fn is_neutral(&self, chain_empty: bool) -> bool {
        !self.power || (chain_empty && self.in_db.abs() < 1e-6 && self.out_db.abs() < 1e-6)
    }
}

/// Run a rack: input gain, the effect chain, output gain, then the dry/wet mix.
pub fn run_rack(chain: &mut Chain, o: &RackOpts, buf: &mut [Vec<f32>], dry: &mut Vec<Vec<f32>>) {
    if o.is_neutral(chain.is_empty()) {
        return;
    }
    let gi = undb(o.in_db);
    let go = undb(o.out_db);
    let mix = o.mix.clamp(0.0, 1.0);
    let blend = mix < 0.999;
    if blend {
        dry.resize(buf.len(), vec![]);
        for (d, b) in dry.iter_mut().zip(buf.iter()) {
            d.clear();
            d.extend_from_slice(b);
        }
    }
    if (gi - 1.0).abs() > 1e-6 {
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                *s *= gi;
            }
        }
    }
    chain.process(buf);
    if blend {
        chain.delay_dry(dry);
    } else {
        chain.dry_unfed();
    }
    for (ci, c) in buf.iter_mut().enumerate() {
        for (i, s) in c.iter_mut().enumerate() {
            let w = *s * go;
            *s = if blend {
                dry[ci][i] * (1.0 - mix) + w * mix
            } else {
                w
            };
        }
    }
}

/// The Leveler graph's output level for input `x` dB above the gate: towards `target`, by at
/// most `max_gain` dB. `fit` on the bound's size: a negative or NaN one from a session file
/// crossed `clamp`'s bounds and panicked the window (REVIEW item 39).
pub(crate) fn leveler_curve(x: f32, target: f32, max_gain: f32) -> f32 {
    let g = max_gain.abs();
    let g = if g.is_finite() { g } else { 0.0 };
    x + crate::audio::fit(target - x, -g, g).min(0.0)
}

/// Point `i` of a sorted curve moved to `to`, its frequency kept between its neighbours': the
/// points are sorted again every frame while a drag keeps its index, so a point dragged past a
/// neighbour made the neighbour jump to the pointer and lose its value (ISSUES #529).
pub fn move_curve_point(points: &mut [(f32, f32)], i: usize, to: (f32, f32)) {
    let Some(lo) = (if i == 0 { Some(f32::NEG_INFINITY) } else { points.get(i - 1).map(|p| p.0) }) else { return };
    let hi = points.get(i + 1).map(|p| p.0).unwrap_or(f32::INFINITY);
    if let Some(p) = points.get_mut(i) {
        *p = (crate::audio::fit(to.0, lo, hi), to.1);
    }
}

/// Editable curve of points in data space (frequency or time on x). Drag a point to move it,
/// double-click empty space to add one, double-click a point to remove it (two always stay).
pub fn curve_editor(
    ui: &mut egui::Ui,
    points: &mut Vec<(f32, f32)>,
    xr: (f32, f32),
    yr: (f32, f32),
    log_x: bool,
) -> bool {
    // fewer than two points (a damaged or hand-made setting) is the flat default: the editor
    // indexes the first and last point (REVIEW item 121)
    if points.len() < 2 {
        let flat = crate::audio::fit(0.0, yr.0.min(yr.1), yr.0.max(yr.1));
        *points = vec![(xr.0, flat), (xr.1, flat)];
    }
    use egui::{Color32, Stroke, pos2};
    let w = ui.available_width().clamp(220.0, 620.0);
    let (resp, painter) = ui.allocate_painter(egui::vec2(w, 170.0), egui::Sense::click_and_drag());
    let r = resp.rect;
    painter.rect_filled(r, 0.0, Color32::from_rgb(18, 22, 26));
    let (x0, x1) = xr;
    let (y0, y1) = yr;
    let lx = |x: f32| if log_x { x.max(1e-3).ln() } else { x };
    let to_px = move |p: (f32, f32)| {
        let tx = (lx(p.0) - lx(x0)) / (lx(x1) - lx(x0)).max(1e-6);
        let ty = (p.1 - y0) / (y1 - y0).max(1e-6);
        pos2(
            r.left() + tx.clamp(0.0, 1.0) * r.width(),
            r.bottom() - ty.clamp(0.0, 1.0) * r.height(),
        )
    };
    let from_px = move |q: egui::Pos2| {
        let tx = ((q.x - r.left()) / r.width()).clamp(0.0, 1.0);
        let ty = ((r.bottom() - q.y) / r.height()).clamp(0.0, 1.0);
        let x = if log_x {
            (lx(x0) + tx * (lx(x1) - lx(x0))).exp()
        } else {
            x0 + tx * (x1 - x0)
        };
        (x, y0 + ty * (y1 - y0))
    };
    let grid = Stroke::new(1.0, crate::theme::gray(45));
    for k in 1..4 {
        let y = r.top() + r.height() * k as f32 / 4.0;
        painter.line_segment([pos2(r.left(), y), pos2(r.right(), y)], grid);
    }
    let zero = to_px((x0, 0.0f32.clamp(y0.min(y1), y0.max(y1))));
    painter.line_segment(
        [pos2(r.left(), zero.y), pos2(r.right(), zero.y)],
        Stroke::new(1.0, crate::theme::gray(80)),
    );
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut changed = false;
    let id = resp.id.with("curve_drag");
    let mut drag: Option<usize> = ui.data(|d| d.get_temp(id)).flatten();
    let near = |q: egui::Pos2, pts: &[(f32, f32)]| {
        pts.iter()
            .enumerate()
            .map(|(i, p)| (i, to_px(*p).distance(q)))
            .filter(|(_, d)| *d < 10.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    };
    if resp.drag_started() {
        drag = ui
            .input(|i| i.pointer.press_origin())
            .and_then(|q| near(q, points));
    }
    if resp.dragged()
        && let (Some(i), Some(q)) = (drag, resp.interact_pointer_pos())
            && i < points.len() {
                move_curve_point(points, i, from_px(q));
                changed = true;
            }
    if resp.drag_stopped() {
        drag = None;
    }
    if resp.double_clicked()
        && let Some(q) = resp.interact_pointer_pos() {
            match near(q, points) {
                Some(i) if points.len() > 2 => {
                    points.remove(i);
                }
                Some(_) => {}
                None => points.push(from_px(q)),
            }
            changed = true;
        }
    ui.data_mut(|d| d.insert_temp(id, drag));
    let mut sorted = points.clone();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut line: Vec<egui::Pos2> = vec![pos2(r.left(), to_px(sorted[0]).y)];
    line.extend(sorted.iter().map(|p| to_px(*p)));
    line.push(pos2(r.right(), to_px(sorted[sorted.len() - 1]).y));
    painter.add(egui::Shape::line(
        line,
        Stroke::new(2.0, Color32::from_rgb(80, 220, 140)),
    ));
    for p in sorted.iter() {
        painter.circle_filled(to_px(*p), 5.0, Color32::from_rgb(45, 140, 235));
    }
    if let Some(h) = resp.hover_pos() {
        let (x, y) = from_px(h);
        painter.text(
            r.right_top() + egui::vec2(-6.0, 4.0),
            egui::Align2::RIGHT_TOP,
            format!("{x:.0}  {y:+.1}"),
            egui::FontId::monospace(10.0),
            crate::theme::gray(180),
        );
    }
    changed
}

/// The most harmonics a DeHummer notches (its panel's range, and what `make` builds).
pub const DEHUM_MAX_HARMONICS: u32 = 10;

#[cfg(test)]
mod dehum_tests {
    use super::*;

    /// ISSUES #754: a DeHummer with any Harmonics value (here the largest a file can hold) builds
    /// at most `DEHUM_MAX_HARMONICS` filters, so it never asks for gigabytes and aborts.
    #[test]
    fn issue754_a_huge_harmonics_value_is_capped() {
        for harmonics in [u32::MAX, 4_000_000_000, 11, 0] {
            let p = Effect::DeHum { freq: 60.0, harmonics, q: 30.0 }.make(48000.0);
            let n = p.as_ref().as_any().downcast_ref::<FilterChain>().map(|c| c.filters.len()).expect("a filter chain");
            assert!((1..=DEHUM_MAX_HARMONICS as usize).contains(&n), "{harmonics} harmonics gave {n} filters");
        }
        let p = Effect::DeHum { freq: 60.0, harmonics: 5, q: 30.0 }.make(48000.0);
        assert_eq!(p.as_ref().as_any().downcast_ref::<FilterChain>().map(|c| c.filters.len()), Some(5), "an ordinary count is kept");
    }
}

#[cfg(test)]
mod denormal_tests {
    use super::*;

    /// REVIEW item 50: a reverb's tail decays to zero, never into subnormal values.
    #[test]
    fn a_reverb_tail_never_goes_subnormal() {
        let mut r = Freeverb::new(48000.0, 0.9, 0.5, 1.0, 1.0);
        let mut first = vec![vec![0.0f32; 1024]; 2];
        first[0][0] = 1.0;
        first[1][0] = 1.0;
        r.process(&mut first);
        for _ in 0..(30 * 48000 / 1024) {
            let mut quiet = vec![vec![0.0f32; 1024]; 2];
            r.process(&mut quiet);
        }
        let sub = |v: &f32| v.is_subnormal();
        for side in r.combs.iter().chain(std::iter::empty()) {
            for c in side {
                assert!(!c.buf.iter().any(sub) && !c.store.is_subnormal());
            }
        }
        for side in r.alls.iter() {
            for a in side {
                assert!(!a.buf.iter().any(sub));
            }
        }
    }

    /// A stand-in effect that delays by `lat` frames and takes any settings change in place.
    struct Latent {
        lat: usize,
        line: std::collections::VecDeque<f32>,
    }
    impl Processor for Latent {
        fn process(&mut self, buf: &mut [Vec<f32>]) {
            for x in buf[0].iter_mut() {
                self.line.push_back(*x);
                *x = if self.line.len() > self.lat { self.line.pop_front().unwrap_or(0.0) } else { 0.0 };
            }
        }
        fn latency(&self) -> usize {
            self.lat
        }
        fn update(&mut self, _e: &Effect) -> bool {
            true
        }
    }

    /// REVIEW item 23: a settings change that keeps an effect's latency keeps what its part-wet
    /// slot's dry line holds (no gap in the dry sound).
    #[test]
    fn a_chain_update_keeps_the_dry_line() {
        let slot = EffectSlot { mix: 0.5, ..EffectSlot::new(Effect::Amplify { gain_db: 0.0 }) };
        let mut c = Chain {
            procs: vec![(Box::new(Latent { lat: 64, line: Default::default() }), 0.5)],
            dry: vec![],
            dry_delay: vec![],
            slots: vec![slot.clone()],
            rate: 48000.0,
            auto_last: vec![],
            auto_key: 0,
            rack_dry: vec![],
            rack_dry_lat: 0,
            rack_dry_stale: false,
            spares: vec![],
            asked: vec![],
            asked_at: vec![],
            replaced: vec![],
            reserves: vec![],
        };
        let mut b = vec![(0..256).map(|i| (i as f32 * 0.1).sin()).collect::<Vec<f32>>()];
        c.process(&mut b);
        let held = c.dry_delay.clone();
        assert!(held.first().is_some_and(|d| d.first().is_some_and(|q| q.len() == 64)), "{:?}", held.len());
        let mut changed = slot.clone();
        changed.effect = Effect::Amplify { gain_db: -3.0 };
        c.update(&[changed], 48000.0);
        assert_eq!(c.dry_delay, held, "the dry line keeps its frames");
        // a rate change rebuilds everything
        c.update(&[slot], 44100.0);
        assert!(c.dry_delay.is_empty());
    }

    /// REVIEW item 52: a slot whose latency changes from 256 to 64 frames keeps its dry sound
    /// in step with the wet one.
    #[test]
    fn a_latency_change_keeps_dry_and_wet_in_step() {
        let slot = EffectSlot { mix: 0.5, ..EffectSlot::new(Effect::Amplify { gain_db: 0.0 }) };
        let mut c = Chain {
            procs: vec![(Box::new(Latent { lat: 256, line: Default::default() }), 0.5)],
            slots: vec![slot],
            ..Chain::default()
        };
        let mut b = vec![vec![0.0f32; 512]];
        c.process(&mut b);
        // the plug-in's window changes its latency: the same slot, a processor with 64
        c.procs[0].0 = Box::new(Latent { lat: 64, line: Default::default() });
        let mut b = vec![vec![0.0f32; 512]];
        b[0][0] = 1.0;
        c.process(&mut b);
        assert!((b[0][64] - 1.0).abs() < 1e-6, "dry and wet meet at 64: {}", b[0][64]);
        assert!(b[0][256].abs() < 1e-6, "no late dry copy: {}", b[0][256]);
    }

    /// REVIEW item 47: a rack Mix below 100 % over a latent effect gives one peak, not two.
    #[test]
    fn a_part_wet_rack_blends_in_step() {
        let slot = EffectSlot::new(Effect::Amplify { gain_db: 0.0 });
        let mut c = Chain {
            procs: vec![(Box::new(Latent { lat: 64, line: Default::default() }), 1.0)],
            slots: vec![slot],
            ..Chain::default()
        };
        let o = RackOpts { mix: 0.5, ..RackOpts::default() };
        let mut b = vec![vec![0.0f32; 256]];
        b[0][0] = 1.0;
        let mut dry = vec![];
        run_rack(&mut c, &o, &mut b, &mut dry);
        assert!(b[0][0].abs() < 1e-6, "no undelayed dry peak: {}", b[0][0]);
        assert!((b[0][64] - 1.0).abs() < 1e-6, "dry and wet together at the latency: {}", b[0][64]);
    }

    /// REVIEW item 48: what reaches a sound card is always a finite, limited sample.
    #[test]
    fn output_samples_are_finite_and_limited() {
        use crate::engine::safe_out;
        assert_eq!(safe_out(f32::NAN), 0.0);
        assert_eq!(safe_out(f32::INFINITY), 0.0);
        assert_eq!(safe_out(f32::NEG_INFINITY), 0.0);
        assert_eq!(safe_out(1e30), 4.0);
        assert_eq!(safe_out(0.25), 0.25);
    }
}
