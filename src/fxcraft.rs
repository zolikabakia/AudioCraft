//! The Effects menu's own effects, played by craft-libs' effects (craft-audio-dsp) since 1.5.0:
//! the person chose craft's effects over AudioCraft's own (2026-12-25). An `Effect` keeps its
//! settings as before (sessions, presets, automation and undo are unchanged); `settings` turns
//! them into craft's parameters, converting the units. The effects craft has none of the same
//! kind for stay AudioCraft's (docs/CRAFT-LIBS.md lists them and compares the rest), and so do
//! single settings craft's effect has no way to play (`kept_original`).

use crate::craftfx::run;
use crate::dsp::{Effect, FilterKind, Processor};
use craft_audio_dsp::{AudioEffect, ParamSpec};

// What `settings` hands over beside craft's own parameters, all in dB; `CraftFx` plays them.
/// A gain before craft's effect: a cut below what its input gain takes.
const BEFORE: &str = "+before";
/// A gain after it: what its output level can't hold.
const AFTER: &str = "+after";
/// The Dynamics' limit as heard after `AFTER` (craft's limiter works before it).
const LIMIT: &str = "+limit";
/// How much louder the sound goes in and quieter it comes out again (a ceiling below craft's
/// lowest): the two always cancel, also while it changes (`Rest`).
const LIFT: &str = "+lift";

/// The highest level a knob or a lane of an effect gives.
const LEVEL_TOP: f32 = 24.0;

/// A stored level: a number, at most `top` dB.
fn level(db: f32, top: f32) -> f32 {
    if db.is_finite() { db.clamp(-150.0, top) } else { 0.0 }
}

/// An output level of `db`: craft's parameter `id` as far as its range (`-most`..`most` dB) goes,
/// and the rest as a gain after the effect. Clamped alone, a lane fading a track to -60 dB stopped
/// at craft's -24 (ISSUES #912).
fn output(set: &mut dyn FnMut(&'static str, f32), id: &'static str, db: f32, most: f32) {
    output_to(set, id, db, most, LEVEL_TOP.max(most));
}

/// `output` for a level that goes up to `top` dB.
fn output_to(set: &mut dyn FnMut(&'static str, f32), id: &'static str, db: f32, most: f32, top: f32) {
    let db = level(db, top);
    let own = db.clamp(-most, most);
    set(id, own);
    set(AFTER, db - own);
}

/// Knob ends where craft's effect stops short of 1.4.0's (which the Classic versions keep): the
/// dialogs' ranges, and what `notes` tells about a stored value past them (ISSUES #921).
pub mod top {
    pub const LOW_MID_HZ: f32 = 1000.0;
    pub const MID_HIGH_HZ: f32 = 8000.0;
    pub const DEESS_HZ: f32 = 12_000.0;
    pub const DEESS_DB: f32 = 24.0;
    /// The De-Esser's threshold range (craft's -40..0 dB against the whole signal).
    pub const DEESS_THRESHOLD: (f32, f32) = (-58.0, -18.0);
    pub const FLANGER_MS: f32 = 4.7;
    pub const SCIENTIFIC_ORDER: u32 = 12;
    pub const NOISE_DB: f32 = 40.0;
    pub const DELAY_MS: f32 = 2000.0;
    pub const CABINET_HZ: f32 = 10_000.0;
    pub const ATTACK_MS: f32 = 300.0;
    /// The Parametric Equalizer's gain bar.
    pub const EQ_GAIN_DB: f32 = 40.0;
}

/// Knob ends where craft's effect starts higher than 1.4.0's did.
pub mod least {
    pub const CHORUS_HZ: f32 = 0.05;
    pub const ANALOG_DELAY_MS: f32 = 5.0;
}

/// The craft effect that plays these settings, each of its parameters handed to `set` (craft
/// clamps every value to its range and reads NaN as the default, so no stored value can upset
/// it). None for an effect that stays AudioCraft's. Nothing is allocated: automation calls it on
/// the audio thread.
pub fn settings(e: &Effect, set: &mut dyn FnMut(&'static str, f32)) -> Option<&'static str> {
    let pc = |x: f32| x * 100.0;
    Some(match e {
        Effect::Amplify { gain_db } => {
            set("gain", *gain_db);
            "amplify"
        }
        Effect::ParametricEq { bands, master_db } => {
            // the bands by kind onto the full equalizer's slots, in order: high-pass, low shelf,
            // five peaks, high shelf, low-pass (AudioCraft's own nine-band layout)
            const PEAKS: [(&str, &str, &str, &str); 5] = [
                ("b1_on", "b1_freq", "b1_gain", "b1_q"),
                ("b2_on", "b2_freq", "b2_gain", "b2_q"),
                ("mid_on", "mid_freq", "mid_gain", "mid_q"),
                ("b4_on", "b4_freq", "b4_gain", "b4_q"),
                ("b5_on", "b5_freq", "b5_gain", "b5_q"),
            ];
            let on = |b: bool| if b { 1.0 } else { 0.0 };
            let (mut hp, mut low, mut peaks, mut high, mut lp) = (false, false, 0, false, false);
            for b in bands {
                match b.kind {
                    FilterKind::HighPass if !hp => {
                        hp = true;
                        set("hp_on", on(b.on));
                        set("hp_freq", b.freq);
                    }
                    FilterKind::LowShelf if !low => {
                        low = true;
                        set("low_on", on(b.on));
                        set("low_freq", b.freq);
                        set("low_gain", b.gain_db);
                        set("low_q", b.q);
                    }
                    FilterKind::Peak if peaks < PEAKS.len() => {
                        let (o, f, g, q) = PEAKS[peaks];
                        peaks += 1;
                        set(o, on(b.on));
                        set(f, b.freq);
                        set(g, b.gain_db);
                        set(q, b.q);
                    }
                    FilterKind::HighShelf if !high => {
                        high = true;
                        set("high_on", on(b.on));
                        set("high_freq", b.freq);
                        set("high_gain", b.gain_db);
                        set("high_q", b.q);
                    }
                    FilterKind::LowPass if !lp => {
                        lp = true;
                        set("lp_on", on(b.on));
                        set("lp_freq", b.freq);
                    }
                    // (one that is on and finds no slot: `kept_original` took the effect before)
                    _ => {}
                }
            }
            // a slot no band filled is off
            for (filled, id) in [(hp, "hp_on"), (low, "low_on"), (high, "high_on"), (lp, "lp_on")] {
                if !filled {
                    set(id, 0.0);
                }
            }
            for (o, ..) in &PEAKS[peaks..] {
                set(o, 0.0);
            }
            set("hp_slope", 0.0);
            set("lp_slope", 0.0);
            output_to(set, "master_gain", *master_db, 30.0, top::EQ_GAIN_DB);
            "parametric_eq_full"
        }
        Effect::Filter { kind, freq, q, gain_db } => {
            set("b1.on", 1.0);
            set("b1.type", eq_type(*kind));
            set("b1.freq", *freq);
            set("b1.gain", *gain_db);
            set("b1.q", *q);
            for id in ["b2.on", "b3.on", "b4.on", "b5.on", "b6.on", "b7.on", "b8.on"] {
                set(id, 0.0);
            }
            set("output", 0.0);
            "parametric_eq"
        }
        Effect::Compressor { threshold, ratio, attack_ms, release_ms, makeup } => {
            set("threshold", *threshold);
            set("ratio", *ratio);
            set("attack", *attack_ms);
            set("release", *release_ms);
            output(set, "makeup", *makeup, 40.0);
            // AudioCraft's compressor had a hard knee and a peak detector
            set("knee", 0.0);
            set("detector", 0.0);
            "compressor"
        }
        Effect::HardLimiter { ceiling_db, input_boost, release_ms } => {
            set("ceiling", *ceiling_db);
            set("input_gain", *input_boost);
            set("release", *release_ms);
            // craft's ceiling goes down to -24 dB and its input gain to 0: below them the sound
            // goes in that much louder and comes out that much quieter, or goes in quieter
            set(LIFT, (-24.0 - level(*ceiling_db, 0.0)).max(0.0));
            set(BEFORE, level(*input_boost, LEVEL_TOP).min(0.0));
            "limiter"
        }
        Effect::NoiseGate { threshold, attack_ms, release_ms, floor_db } => {
            set("threshold", *threshold);
            set("attack", *attack_ms);
            set("release", *release_ms);
            // closed, the gate lets through the floor: that many dB below the input
            set("range", -*floor_db);
            set("ratio", 100.0);
            set("hold", 0.0);
            "gate"
        }
        Effect::Delay { time_ms, feedback, mix } => {
            set("mode", 0.0);
            set("time", *time_ms);
            set("feedback", pc(*feedback));
            set("mix", pc(*mix));
            "delay"
        }
        Effect::Reverb { room, damping, mix, .. } => {
            set("size", pc(*room));
            set("decay", tank_rt60(*room));
            set("damping", pc(*damping));
            set("mix", pc(*mix));
            set("predelay", 0.0);
            "reverb"
        }
        Effect::Chorus { rate, depth_ms, mix } => {
            chorus_flanger(set, false, *rate, *depth_ms, 0.0, *mix);
            "chorus_flanger"
        }
        Effect::ChorusFlanger { flanger, rate, depth_ms, feedback, mix } => {
            chorus_flanger(set, *flanger, *rate, *depth_ms, *feedback, *mix);
            "chorus_flanger"
        }
        Effect::Flanger { rate, depth_ms, feedback, mix } => {
            // AudioCraft's flanger swept from half a millisecond, `depth_ms` further
            set("initial_delay", 0.5);
            set("final_delay", 0.5 + depth_ms);
            set("feedback", pc(*feedback));
            set("rate", *rate);
            set("mix", pc(*mix));
            "flanger"
        }
        Effect::Distortion { drive_db, mix } => {
            set("drive", *drive_db);
            set("curve", 0.0);
            // AudioCraft's soft clip was scaled so a full-scale peak stayed at full scale
            let d = crate::audio::undb(drive_db.clamp(0.0, 48.0)).tanh().max(1e-6);
            set("output", -crate::audio::db(d));
            set("mix", pc(*mix));
            "distortion"
        }
        Effect::DeHum { freq, harmonics, q } => {
            // (any other frequency: `HumFilter`)
            set("frequency", if *freq >= 55.0 { 1.0 } else { 0.0 });
            set("harmonics", *harmonics as f32);
            set("q", *q);
            set("amount", 100.0);
            "dehum"
        }
        Effect::StereoExpander { width } => {
            set("expand", pc(*width));
            set("center_pan", 0.0);
            "stereo_expander"
        }
        Effect::Phaser { stages, rate, depth, feedback, mix } => {
            set("stages", *stages as f32);
            set("rate", *rate);
            set("depth", pc(*depth));
            set("feedback", pc(*feedback));
            set("mix", pc(*mix));
            set("intensity", 100.0);
            "phaser"
        }
        Effect::AnalogDelay { time_ms, feedback, drive, spread_ms, tone_hz, mix } => {
            // craft's delay sits between the two sides, each a quarter of `spread` away: the
            // right side `spread_ms` later than the left, around the delay time (so moving the
            // spread moves only the sides)
            let time = time_ms.max(1.0);
            set("delay", time);
            set("spread", pc(2.0 * spread_ms.max(0.0) / time));
            set("feedback", pc(*feedback));
            set("trash", pc(*drive));
            // the echoes' tone: craft's modes darken them at 6.5, 5 and 3.2 kHz
            set("mode", if *tone_hz >= 5750.0 { 0.0 } else if *tone_hz >= 4100.0 { 1.0 } else { 2.0 });
            // AudioCraft kept the dry sound at 1 - mix/2 under the echoes
            set("dry", pc(1.0 - mix * 0.5));
            set("wet", pc(*mix));
            "analog_delay"
        }
        Effect::DeEsser { freq, threshold, reduction } => {
            set("frequency", *freq);
            // AudioCraft's threshold was a level of the sibilance itself, craft's is how far it may
            // lie below the whole sound: the same for a signal at the usual -18 dBFS, which puts
            // the default (-30) on craft's own (-12). Handed over as it was, -30 counted most
            // speech and music as sibilance (ISSUES #915)
            set("threshold", *threshold + 18.0);
            set("reduction", *reduction);
            "deesser"
        }
        Effect::Multiband { x1, x2, thr_low, thr_mid, thr_high, ratio, makeup } => {
            // three bands: craft's fourth starts at its top crossover, at the top of the range
            set("xo1", *x1);
            set("xo2", *x2);
            set("xo3", 20_000.0);
            let bands = [("b1_threshold", "b1_ratio"), ("b2_threshold", "b2_ratio"), ("b3_threshold", "b3_ratio"), ("b4_threshold", "b4_ratio")];
            for ((t, r), thr) in bands.into_iter().zip([thr_low, thr_mid, thr_high, thr_high]) {
                set(t, *thr);
                set(r, *ratio);
            }
            output(set, "output", *makeup, 18.0);
            "multiband_compressor"
        }
        Effect::DynamicsProcessing { gate_db, comp_db, ratio, ceiling_db, makeup } => {
            // a 1:3 expander below `gate_db`, the compressor (8 ms / 150 ms), a limiter
            set("gate_on", 0.0);
            set("exp_on", 1.0);
            set("exp_threshold", *gate_db);
            set("exp_ratio", 3.0);
            dynamics_rack(set, *comp_db, *ratio);
            makeup_before_limit(set, *makeup, *ceiling_db);
            "dynamics_rack"
        }
        Effect::Dynamics { gate_db, comp_db, ratio, limit_db, makeup } => {
            set("gate_on", 1.0);
            set("gate_threshold", *gate_db);
            set("exp_on", 0.0);
            dynamics_rack(set, *comp_db, *ratio);
            makeup_before_limit(set, *makeup, *limit_db);
            "dynamics_rack"
        }
        Effect::TubeCompressor { threshold, ratio, attack_ms, release_ms, makeup, .. } => {
            set("threshold", *threshold);
            set("ratio", *ratio);
            set("attack", *attack_ms);
            set("release", *release_ms);
            output(set, "output", *makeup, 30.0);
            "tube_compressor"
        }
        Effect::ChannelMixer { ll, lr, rl, rr } => {
            set("l_from_l", *ll);
            set("l_from_r", *lr);
            set("r_from_l", *rl);
            set("r_from_r", *rr);
            set("invert_l", 0.0);
            set("invert_r", 0.0);
            "channel_mixer"
        }
        Effect::GraphicEq { gains, master_db } => {
            const IDS: [&str; 30] = [
                "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "b9", "b10", "b11", "b12", "b13", "b14", "b15", "b16", "b17", "b18", "b19",
                "b20", "b21", "b22", "b23", "b24", "b25", "b26", "b27", "b28", "b29", "b30",
            ];
            let (id, n) = match gains.len() {
                30 => ("graphic_eq_30", 30),
                20 => ("graphic_eq_20", 20),
                _ => ("graphic_eq_10", 10),
            };
            for (i, b) in IDS[..n].iter().enumerate() {
                set(b, gains.get(i).copied().unwrap_or(0.0));
            }
            output(set, "gain", *master_db, 24.0);
            id
        }
        Effect::NotchFilter { freqs, depth_db, q } => {
            const IDS: [(&str, &str, &str); 6] = [
                ("n1_on", "n1_freq", "n1_gain"),
                ("n2_on", "n2_freq", "n2_gain"),
                ("n3_on", "n3_freq", "n3_gain"),
                ("n4_on", "n4_freq", "n4_gain"),
                ("n5_on", "n5_freq", "n5_gain"),
                ("n6_on", "n6_freq", "n6_gain"),
            ];
            for (i, (o, f, g)) in IDS.iter().enumerate() {
                match freqs.get(i) {
                    Some(fr) => {
                        set(o, 1.0);
                        set(f, *fr);
                        set(g, *depth_db);
                    }
                    None => set(o, 0.0),
                }
            }
            // craft's widths are Q 8, 20 and 50: the nearest
            set("width", if *q < 14.0 { 0.0 } else if *q < 35.0 { 1.0 } else { 2.0 });
            "notch_filter"
        }
        Effect::ScientificFilter { kind, order, f1, f2, gain_db } => {
            // AudioCraft's were Butterworth; the kinds are craft's modes in the same order
            set("type", 1.0);
            set("mode", f32::from(*kind));
            set("order", *order as f32);
            set("cutoff", *f1);
            set("high_cutoff", *f2);
            output(set, "gain", *gain_db, 30.0);
            "scientific_filter"
        }
        Effect::FftFilter { points } => {
            fft_points(points, set);
            "fft_filter"
        }
        Effect::StudioReverb { decay, predelay_ms, damping, width, early, dry, wet, .. } => {
            surround_reverb(set, *decay, *predelay_ms, *damping, 1.0, *dry, *wet);
            set("early", pc(*early));
            set("width", pc(*width));
            "surround_reverb"
        }
        Effect::SurroundReverb { decay, predelay_ms, damping, center, dry, wet } => {
            surround_reverb(set, *decay, *predelay_ms, *damping, *center, *dry, *wet);
            set("early", 50.0);
            set("width", 100.0);
            "surround_reverb"
        }
        Effect::ConvolutionReverb { kind, mix } => {
            // AudioCraft's small room, medium hall, large hall, plate, cathedral
            set("impulse", [0.0, 1.0, 2.0, 4.0, 3.0][usize::from(*kind).min(4)]);
            set("mix", pc(*mix));
            "convolution_reverb"
        }
        Effect::GuitarSuite { comp, drive, cab_hz, mix, .. } => {
            set("compressor", pc(*comp));
            set("distortion", pc(*drive));
            // the cabinet: a low-pass at its frequency
            set("filter", 1.0);
            set("filter_freq", *cab_hz);
            set("mix", pc(*mix));
            "guitar_suite"
        }
        Effect::Mastering { low_db, mid_db, high_db, exciter, width, maximize_db } => {
            set("eq_low", *low_db);
            set("eq_mid_freq", 1500.0);
            set("eq_mid", *mid_db);
            set("eq_high", *high_db);
            set("exciter", pc(*exciter));
            set("widener", pc(*width));
            // craft's maximizer drives up to 12 dB at 100 %, and never down
            set("loudness", maximize_db / 12.0 * 100.0);
            set(AFTER, level(*maximize_db, 0.0).min(0.0));
            set("reverb", 0.0);
            "mastering"
        }
        Effect::VocalEnhancer { mode } => {
            set("mode", f32::from(*mode));
            "vocal_enhancer"
        }
        // Amount (0..2) is how hard the noise is pushed down, Reduce By the most it is: craft's
        // DeNoise threshold (0..20 dB above the noise, 6 at AudioCraft's default 0.8) and floor
        Effect::SpectralRepair { mode: 3, amount, .. } => {
            set("amount", amount * 50.0);
            "dereverb"
        }
        Effect::SpectralRepair { mode: 0, reduce_db, .. } => {
            set("reduction", *reduce_db);
            "noise_suppression"
        }
        Effect::SpectralRepair { amount, reduce_db, .. } => {
            set("threshold", amount * 7.5);
            set("reduction", *reduce_db);
            "denoise"
        }
        Effect::ClickRemover { sensitivity } => {
            // more sensitive is a lower threshold: 1 at the most sensitive
            set("threshold", 100.0 - 99.0 * sensitivity);
            "click_remover"
        }
        // a rack plug-in of craft's with `heavy` settings (`heavy_plugin`): its own parameters
        Effect::Plugin { id, params, .. } => {
            let info = heavy_plugin(id)?;
            for p in info.params {
                let stored = crate::plugins::given(params).find(|(k, _)| *k == p.id);
                set(p.id, stored.map_or(p.default, |(_, v)| p.sanitize(v)));
            }
            info.id
        }
        _ => return None,
    })
}

/// Craft's effect behind the rack plug-in `id`, when some of its settings are `heavy`: it plays as
/// a `CraftFx`, which never works them out on the audio thread (ISSUES #927).
pub fn heavy_plugin(id: &str) -> Option<&'static craft_audio_dsp::EffectInfo> {
    let id = id.strip_prefix(crate::craftfx::PREFIX)?;
    craft_audio_dsp::effect_info(id).filter(|i| has_heavy(i.id))
}

/// Why AudioCraft's original effect plays these settings and not craft's of the same kind: craft's
/// has no way to play them, and would leave part of them out without a word (ISSUES #920, #923,
/// #924). None for settings craft's effect plays.
pub fn kept_original(e: &Effect) -> Option<&'static str> {
    match e {
        Effect::ParametricEq { bands, .. } => {
            let of = |k: FilterKind| bands.iter().filter(|b| b.on && b.kind == k).count();
            // the slots go to the bands in their order, on or off
            let first = |k: FilterKind, n: usize| bands.iter().filter(|b| b.kind == k).take(n).filter(|b| b.on).count();
            let fits = |k: FilterKind, n: usize| first(k, n) == of(k);
            let all = fits(FilterKind::Peak, 5)
                && [FilterKind::HighPass, FilterKind::LowShelf, FilterKind::HighShelf, FilterKind::LowPass].into_iter().all(|k| fits(k, 1))
                && of(FilterKind::Notch) + of(FilterKind::BandPass) == 0;
            (!all).then_some("These bands (a notch or band-pass, a second pass filter or shelf, or more than five peaks) play on AudioCraft's original equalizer: the newer one has no place for them.")
        }
        Effect::DeHum { freq, .. } if !on_mains(*freq) => {
            Some("This frequency plays on AudioCraft's original DeHummer: the newer one removes 50 and 60 Hz hum only.")
        }
        Effect::FftFilter { points } if points.iter().filter(usable).count() > FFT_POINTS => {
            Some("A curve of more than eight points plays on AudioCraft's original FFT Filter, so none of its detail is lost.")
        }
        _ => None,
    }
}

/// A mains frequency, whose hum craft's DeHummer removes.
fn on_mains(hz: f32) -> bool {
    (hz - 50.0).abs() < 0.01 || (hz - 60.0).abs() < 0.01
}

/// What the dialog says about these settings: which engine plays them when it is not craft's, and
/// each stored value past what craft's effect plays, or below it (an older session, or a script).
pub fn notes(e: &Effect) -> Vec<String> {
    let mut out: Vec<String> = kept_original(e).map(str::to_string).into_iter().collect();
    let mut say = |what: &str, stored: f32, plays: f32, unit: &str, end: &str| {
        let n = |v: f32| if v.abs() < 10.0 && v.fract() != 0.0 { format!("{v:.2}") } else { format!("{v:.0}") };
        out.push(format!("{what} is stored as {}{unit} and plays as {}{unit}, the {end} this effect does.", n(stored), n(plays)));
    };
    match e {
        Effect::ChorusFlanger { rate, .. } if *rate < least::CHORUS_HZ * 0.999 => say("Speed", *rate, least::CHORUS_HZ, " Hz", "least"),
        Effect::AnalogDelay { time_ms, .. } if *time_ms < least::ANALOG_DELAY_MS * 0.999 => say("Delay", *time_ms, least::ANALOG_DELAY_MS, " ms", "least"),
        _ => {}
    }
    let mut cut = |what: &str, stored: f32, most: f32, unit: &str| {
        if stored > most * 1.001 {
            say(what, stored, most, unit, "most");
        }
    };
    match e {
        Effect::Multiband { x1, x2, .. } => {
            cut("Low / Mid", *x1, top::LOW_MID_HZ, " Hz");
            cut("Mid / High", *x2, top::MID_HIGH_HZ, " Hz");
        }
        Effect::DeEsser { freq, reduction, .. } => {
            cut("Center Frequency", *freq, top::DEESS_HZ, " Hz");
            cut("Max Reduction", *reduction, top::DEESS_DB, " dB");
        }
        Effect::ChorusFlanger { flanger: true, depth_ms, .. } => cut("Width", *depth_ms, top::FLANGER_MS, " ms"),
        Effect::ScientificFilter { order, .. } => cut("Order", *order as f32, top::SCIENTIFIC_ORDER as f32, ""),
        Effect::SpectralRepair { mode: 0..=2, reduce_db, .. } => cut("Reduce By", *reduce_db, top::NOISE_DB, " dB"),
        Effect::Delay { time_ms, .. } => cut("Delay Time", *time_ms, top::DELAY_MS, " ms"),
        Effect::GuitarSuite { cab_hz, .. } => cut("Cabinet", *cab_hz, top::CABINET_HZ, " Hz"),
        Effect::Compressor { attack_ms, .. } => cut("Attack", *attack_ms, top::ATTACK_MS, " ms"),
        _ => {}
    }
    out
}

/// craft's parametric-equalizer band type for an AudioCraft filter kind.
fn eq_type(k: FilterKind) -> f32 {
    match k {
        FilterKind::Peak => 0.0,
        FilterKind::LowShelf => 1.0,
        FilterKind::HighShelf => 2.0,
        FilterKind::LowPass => 3.0,
        FilterKind::HighPass => 4.0,
        FilterKind::Notch => 5.0,
        FilterKind::BandPass => 6.0,
    }
}

/// The reverb time AudioCraft's reverbs had at a room (or decay) of `x` (0..1): their comb tank
/// fed back `0.7 + 0.28 x` over about 31 ms, so it fell 60 dB in `3 · 0.0312 / -log10(fb)` s.
fn tank_rt60(x: f32) -> f32 {
    let x = if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.5 };
    let fb = 0.7 + 0.28 * x;
    (3.0 * 0.0312 / -fb.log10()).clamp(0.1, 20.0)
}

/// craft's chorus delays 15 + 20·width ms (feedback 0.6·intensity), its flanger 0.3 + 4.7·width
/// ms (0.95·intensity): AudioCraft's depth and feedback in those terms.
fn chorus_flanger(set: &mut dyn FnMut(&'static str, f32), flanger: bool, rate: f32, depth_ms: f32, feedback: f32, mix: f32) {
    set("mode", if flanger { 1.0 } else { 0.0 });
    set("speed", rate);
    if flanger {
        set("width", depth_ms / top::FLANGER_MS * 100.0);
        set("intensity", feedback / 0.95 * 100.0);
    } else {
        // the chorus fed back half its feedback
        set("width", depth_ms / 20.0 * 100.0);
        set("intensity", feedback * 0.5 / 0.6 * 100.0);
    }
    set("transience", 0.0);
    set("mix", mix * 100.0);
}

/// The compressor and limiter of craft's Dynamics, as AudioCraft's two dynamics effects had them.
fn dynamics_rack(set: &mut dyn FnMut(&'static str, f32), comp_db: f32, ratio: f32) {
    set("comp_on", 1.0);
    set("comp_threshold", comp_db);
    set("comp_ratio", ratio);
    set("comp_attack", 8.0);
    set("comp_release", 150.0);
    set("comp_auto", 0.0);
    set("lim_on", 1.0);
}

/// AudioCraft's Dynamics and Dynamics Processing apply their make-up before their limit, so the
/// limit holds whatever the make-up (1.4.0: `clamp(x * gain * makeup, ceiling)`). craft's rack
/// takes a make-up of 0 to 30 dB before a limiter that goes down to -30 dB: below either, it
/// works `up` dB louder than asked and `AFTER` takes that back, which comes to the same. Its
/// limiter's threshold follows that gain while it glides (`CraftFx::process`): raised at once, the
/// limit was passed until the gain had caught up (ISSUES #919).
fn makeup_before_limit(set: &mut dyn FnMut(&'static str, f32), makeup_db: f32, limit_db: f32) {
    let (makeup, limit) = (level(makeup_db, 30.0), level(limit_db, 0.0));
    let up = (-makeup).max(-30.0 - limit).max(0.0);
    set("comp_makeup", makeup + up);
    set("output", 0.0);
    set(LIMIT, limit);
    set(AFTER, -up);
}

/// craft's Surround Reverb as AudioCraft's studio and surround reverbs: `decay` (0..1) as their
/// comb tank's reverb time, `damping` (their high-frequency cut, 0..1) as craft's damping.
fn surround_reverb(set: &mut dyn FnMut(&'static str, f32), decay: f32, predelay_ms: f32, damping: f32, center: f32, dry: f32, wet: f32) {
    set("decay", tank_rt60(decay));
    set("predelay", predelay_ms);
    set("damping", damping * 100.0);
    set("center_input", center * 100.0);
    set("dry", dry * 100.0);
    set("wet", wet * 100.0);
}

/// The points craft's FFT Filter takes.
const FFT_POINTS: usize = 8;

/// A curve point that means something (a frequency and a level).
fn usable(p: &&(f32, f32)) -> bool {
    p.0 > 0.0 && p.0.is_finite() && p.1.is_finite()
}

/// AudioCraft's drawn curve onto craft's eight points (linear between them, as AudioCraft drew
/// it, in dB over the logarithm of the frequency). A curve of two to eight points keeps them all,
/// and the free points split the widest gaps on the line, so the curve stays the same; one of none
/// or a single point, or not in the order of its frequencies, is read at eight points spread over
/// its range. (A longer one stays AudioCraft's: `kept_original`.)
fn fft_points(points: &[(f32, f32)], set: &mut dyn FnMut(&'static str, f32)) {
    const IDS: [(&str, &str); FFT_POINTS] = [
        ("p1_freq", "p1_gain"),
        ("p2_freq", "p2_gain"),
        ("p3_freq", "p3_gain"),
        ("p4_freq", "p4_gain"),
        ("p5_freq", "p5_gain"),
        ("p6_freq", "p6_gain"),
        ("p7_freq", "p7_gain"),
        ("p8_freq", "p8_gain"),
    ];
    let hz = |f: f32| f.clamp(20.0, 20_000.0);
    let count = points.iter().filter(usable).count();
    let rising = points.iter().filter(usable).zip(points.iter().filter(usable).skip(1)).all(|(a, b)| hz(a.0) < hz(b.0));
    let mut pts = [(0.0f32, 0.0f32); FFT_POINTS];
    let mut n = FFT_POINTS;
    if (2..=FFT_POINTS).contains(&count) && rising {
        for (slot, p) in pts.iter_mut().zip(points.iter().filter(usable)) {
            *slot = (hz(p.0), p.1);
        }
        n = count;
    } else {
        let (lo, hi) = points.iter().filter(usable).fold((f32::INFINITY, 0.0f32), |(a, b), p| (a.min(hz(p.0)), b.max(hz(p.0))));
        let (lo, hi) = if hi > lo * 1.01 { (lo.log2(), hi.log2()) } else { (20f32.log2(), 20_000f32.log2()) };
        for (i, p) in pts.iter_mut().enumerate() {
            let f = (lo + (hi - lo) * i as f32 / 7.0).exp2();
            *p = (f, curve_db(points, f));
        }
    }
    while n < FFT_POINTS {
        // the widest gap (in log frequency) gets a point on the line halfway across
        let at = (1..n).max_by(|a, b| (pts[*a].0 / pts[*a - 1].0).total_cmp(&(pts[*b].0 / pts[*b - 1].0))).unwrap_or(1);
        let (a, b) = (pts[at - 1], pts[at]);
        pts.copy_within(at..n, at + 1);
        pts[at] = ((a.0 * b.0).sqrt(), (a.1 + b.1) * 0.5);
        n += 1;
    }
    for ((f, g), (fid, gid)) in pts.iter().zip(IDS) {
        set(fid, *f);
        set(gid, *g);
    }
    set("interp", 0.0);
}

/// AudioCraft's FFT Filter curve at `f`: straight in dB over the logarithm of the frequency
/// between its points, flat past the ends.
fn curve_db(points: &[(f32, f32)], f: f32) -> f32 {
    let mut below: Option<(f32, f32)> = None;
    for p in points.iter().filter(usable) {
        if p.0 >= f {
            return match below {
                Some(b) if p.0 > b.0 => b.1 + (p.1 - b.1) * (f / b.0).log2() / (p.0 / b.0).log2(),
                _ => p.1,
            };
        }
        below = Some(*p);
    }
    below.map_or(0.0, |b| b.1)
}

/// A value moving to a new one in a straight line over `GLIDE_MS`.
#[derive(Clone, Copy)]
struct Glide {
    now: f32,
    to: f32,
    step: f32,
}

const GLIDE_MS: f32 = 20.0;

impl Glide {
    /// At `to`, without a glide.
    fn at(to: f32) -> Glide {
        Glide { now: to, to, step: 0.0 }
    }

    /// Glide to `to` from where it is.
    fn toward(&mut self, to: f32, rate: f32) {
        if to != self.to {
            self.to = to;
            self.step = (to - self.now) / (rate * GLIDE_MS * 0.001).max(1.0);
        }
    }

    /// One frame on.
    fn next(&mut self) -> f32 {
        self.now += self.step;
        if (self.step >= 0.0) == (self.now >= self.to) {
            self.now = self.to;
        }
        self.now
    }

    fn moving(&self) -> bool {
        self.now != self.to
    }

    /// The highest it is within the next `n` frames.
    fn most(&self, n: usize) -> f32 {
        if self.step > 0.0 { (self.now + self.step * n as f32).min(self.to) } else { self.now }
    }
}

/// Every channel's `frames` of `buf` times `gain` (in dB) at each frame.
fn times(buf: &mut [Vec<f32>], frames: std::ops::Range<usize>, mut gain: impl FnMut() -> f32) {
    for i in frames {
        let g = crate::audio::undb(gain());
        for c in buf.iter_mut() {
            c[i] *= g;
        }
    }
}

/// `times` with a gain that holds still.
fn times_steady(buf: &mut [Vec<f32>], frames: std::ops::Range<usize>, db: f32) {
    let g = crate::audio::undb(db);
    if g != 1.0 {
        for c in buf.iter_mut() {
            c[frames.clone()].iter_mut().for_each(|x| *x *= g);
        }
    }
}

/// What craft's ranges can't hold (`BEFORE`, `AFTER`, `LIFT`), in dB. They glide in dB, as craft's
/// make-up does, so gains that take each other back do at every moment of a glide too; `lift`
/// comes off again as late as the effect's own delay (its look-ahead) brings the sound out.
/// Gliding apart in a straight line, a ceiling jumping from -24 to -60 dB burst about 24 dB louder
/// for 20 ms (ISSUES #931).
struct Rest {
    before: Glide,
    after: Glide,
    lift: Glide,
    /// `lift` as it was on the way in for the last frames, the oldest first (as many as the effect
    /// is late; nothing for an effect without a lift).
    behind: std::collections::VecDeque<f32>,
    /// Frames until all of `behind` is what `lift` is now.
    lag: usize,
}

impl Rest {
    fn new() -> Rest {
        let still = Glide::at(0.0);
        Rest { before: still, after: still, lift: still, behind: Default::default(), lag: 0 }
    }

    fn toward(&mut self, before: f32, after: f32, lift: f32, rate: f32) {
        self.before.toward(before, rate);
        self.after.toward(after, rate);
        self.lift.toward(lift, rate);
    }

    /// Where it is heading at once, for an effect `latency` frames late.
    fn settle(&mut self, latency: usize) {
        for g in [&mut self.before, &mut self.after, &mut self.lift] {
            *g = Glide::at(g.to);
        }
        self.behind = std::collections::VecDeque::with_capacity(latency + LIMIT_STEP);
        self.behind.resize(latency, self.lift.to);
        self.lag = 0;
    }

    /// Something moves: `LIMIT_STEP` frames at once then (the room `behind` has).
    fn moving(&self) -> bool {
        self.before.moving() || self.after.moving() || self.lift.moving() || self.lag > 0
    }

    /// `effect` on `frames` of `buf`, the gains around it.
    fn around(&mut self, buf: &mut [Vec<f32>], frames: std::ops::Range<usize>, effect: impl FnOnce(&mut [Vec<f32>])) {
        if !self.moving() {
            times_steady(buf, frames.clone(), self.before.to + self.lift.to);
            effect(buf);
            times_steady(buf, frames, self.after.to - self.lift.to);
            return;
        }
        self.lag = if self.lift.moving() { self.behind.len() } else { self.lag.saturating_sub(frames.len()) };
        times(buf, frames.clone(), || {
            let lift = self.lift.next();
            self.behind.push_back(lift);
            self.before.next() + lift
        });
        effect(buf);
        times(buf, frames, || self.after.next() - self.behind.pop_front().unwrap_or(0.0));
    }
}

/// Fade `buf` from its frame `at` on to `other`'s first `n` frames: `share` gives how much of
/// `other` is heard at each.
fn fade_to(buf: &mut [Vec<f32>], at: usize, other: &[Vec<f32>], n: usize, mut share: impl FnMut(usize) -> f32) {
    for i in 0..n {
        let w = share(i);
        for (s, c) in other.iter().zip(buf.iter_mut()) {
            let x = &mut c[at + i];
            *x += (s[i] - *x) * w;
        }
    }
}

/// The effects a `CraftFx` holds, the one playing first: a setting goes to each.
fn each<'a>(
    fx: &'a mut Box<dyn AudioEffect>,
    next: &'a mut Option<(Box<dyn AudioEffect>, usize)>,
    waiting: &'a mut Option<Box<dyn AudioEffect>>,
) -> impl Iterator<Item = &'a mut Box<dyn AudioEffect>> {
    std::iter::once(fx).chain(next.as_mut().map(|n| &mut n.0)).chain(waiting)
}

/// Stands in for an effect handed on (a type without data: nothing is allocated for it).
struct Gone;

impl AudioEffect for Gone {
    fn id(&self) -> &'static str {
        ""
    }
    fn params(&self) -> &'static [ParamSpec] {
        &[]
    }
    fn set_param(&mut self, _: &str, _: f32) -> bool {
        false
    }
    fn param(&self, _: &str) -> Option<f32> {
        None
    }
    fn reset(&mut self) {}
    fn process(&mut self, _: &mut [&mut [f32]]) {}
}

/// Parameters craft works out so much for that they are never set on the audio thread: the FFT
/// Filter's curve (every point for each of thousands of bins, for each point moved) and the
/// Convolution Reverb's room (its whole impulse, in the next block played). A processor with the
/// new value is built off the audio thread and faded in (ISSUES #911, #916, #927).
fn heavy(id: &str, param: &str) -> bool {
    match id {
        "fft_filter" => true,
        "convolution_reverb" => matches!(param, "impulse" | "room_size" | "damping_lf" | "damping_hf"),
        _ => false,
    }
}

/// Whether craft's effect `id` has a `heavy` setting.
fn has_heavy(id: &str) -> bool {
    heavy(id, "impulse")
}

/// The frames handled at once while two effects play, and while a limit follows a gain.
const PIECE: usize = 512;
const LIMIT_STEP: usize = 32;
/// The fade from one effect to the next, in frames.
const FADE: usize = 1024;

/// A craft effect playing an AudioCraft effect's settings (`settings`).
pub struct CraftFx {
    id: &'static str,
    fx: Box<dyn AudioEffect>,
    rate: f32,
    /// The channels `fx` was made for: a block with more makes it again.
    channels: usize,
    /// What `settings` handed over last, in its order: only a value that changed is set again
    /// (automation hands every setting over each block; a lookup by name each cost time).
    sent: Vec<(&'static str, f32)>,
    rest: Rest,
    /// The Dynamics' limit as heard, and craft's threshold set for it last.
    limit: Option<f32>,
    threshold: f32,
    /// The effect taking over (a new curve or room), with the frames it has heard: silent until
    /// its sound is whole, then faded in.
    next: Option<(Box<dyn AudioEffect>, usize)>,
    /// The newest one built since; it follows when `next` has taken over.
    waiting: Option<Box<dyn AudioEffect>>,
    /// Effects done with, handed back to be freed off the audio thread.
    spent: Vec<Box<dyn AudioEffect>>,
    /// `next`'s sound (room for `PIECE` frames a channel; only an effect with `heavy` settings).
    scratch: Vec<Vec<f32>>,
}

impl CraftFx {
    /// The craft effect for `e` at `rate`, or None for an effect that stays AudioCraft's.
    pub fn new(e: &Effect, rate: f32) -> Option<CraftFx> {
        if kept_original(e).is_some() {
            return None;
        }
        let id = settings(e, &mut |_, _| {})?;
        let fx = craft_audio_dsp::create_effect(id, rate, 2)?;
        let mut c = CraftFx {
            id,
            fx,
            rate,
            channels: 2,
            sent: Vec::with_capacity(64),
            rest: Rest::new(),
            limit: None,
            threshold: f32::NAN,
            next: None,
            waiting: None,
            spent: Vec::with_capacity(4),
            scratch: vec![],
        };
        c.take(e, true);
        c.settle();
        Some(c)
    }

    /// Start afresh with the settings as they are, everything they need worked out here.
    fn settle(&mut self) {
        self.rest.settle(if self.id == "limiter" { self.fx.latency() } else { 0 });
        self.follow_limit(0);
        crate::craftfx::settle(self.fx.as_mut(), self.channels);
        (self.next, self.waiting) = (None, None);
        if has_heavy(self.id) {
            self.scratch = vec![vec![0.0; PIECE]; self.channels];
        }
    }

    /// Hand `e`'s settings to the effect; false when they need another effect, or one worked out
    /// off the audio thread (`here`: this is not the audio thread, so all of them are set here).
    fn take(&mut self, e: &Effect, here: bool) -> bool {
        if kept_original(e).is_some() {
            return false;
        }
        let CraftFx { id, fx, rate, sent, rest, limit, next, waiting, .. } = self;
        let (mut i, mut refused) = (0, false);
        let (mut before, mut after, mut lift) = (0.0, 0.0, 0.0);
        let now = settings(e, &mut |k, v| {
            match k {
                BEFORE => return before = v,
                AFTER => return after = v,
                LIFT => return lift = v,
                LIMIT => return *limit = Some(v),
                _ => {}
            }
            let known = sent.get(i).is_some_and(|s| s.0 == k && s.1 == v);
            if !known && !here && heavy(id, k) {
                refused = true;
            } else if !known {
                for f in each(fx, next, waiting) {
                    f.set_param(k, v);
                }
                match sent.get_mut(i) {
                    Some(s) => *s = (k, v),
                    None => sent.push((k, v)),
                }
            }
            i += 1;
        });
        // a shorter list sends less: what is past it is no longer what the effect holds, and the
        // next longer one sends it again (ISSUES #917)
        sent.truncate(i);
        rest.toward(before, after, lift, *rate);
        now == Some(*id) && !refused
    }

    /// Whether `update` takes `e`'s settings in place (nothing is set).
    fn takes_settings(&self, e: &Effect) -> bool {
        let (mut sent, mut light) = (self.sent.iter(), true);
        let id = settings(e, &mut |k, v| {
            if !k.starts_with('+') {
                let known = sent.next().is_some_and(|s| s.0 == k && s.1 == v);
                light &= known || !heavy(self.id, k);
            }
        });
        id == Some(self.id) && light && kept_original(e).is_none()
    }

    /// Make the effect again for `channels` channels, with the settings it has: those of the
    /// newest one built, which may not play yet (ISSUES #933).
    fn remake(&mut self, channels: usize) {
        let Some(mut fx) = craft_audio_dsp::create_effect(self.id, self.rate, channels) else {
            return;
        };
        let newest = self.waiting.as_ref().or(self.next.as_ref().map(|n| &n.0)).unwrap_or(&self.fx);
        copy_params(newest.as_ref(), fx.as_mut());
        self.fx = fx;
        self.channels = channels;
        self.settle();
    }

    /// Craft's limiter follows the gain after it, so what is heard never passes the limit: its
    /// threshold for the next `frames` frames.
    fn follow_limit(&mut self, frames: usize) {
        if let Some(limit) = self.limit {
            let t = (limit - self.rest.after.most(frames)).min(0.0);
            if t != self.threshold {
                self.threshold = t;
                self.fx.set_param("lim_threshold", t);
            }
        }
    }

    /// The value craft's effect plays parameter `id` with (after its own clamping).
    #[cfg(test)]
    pub fn param(&self, id: &str) -> Option<f32> {
        self.fx.param(id)
    }

    /// Whether what `other` holds in heavy settings is what this one holds.
    fn same_heavy(&self, other: &CraftFx) -> bool {
        let id = self.id;
        self.sent.iter().filter(|s| heavy(id, s.0)).eq(other.sent.iter().filter(|s| heavy(id, s.0)))
    }

    /// The light settings of `other` (the same craft effect), so this one keeps its sound.
    fn copy_from(&mut self, other: &CraftFx) {
        for f in each(&mut self.fx, &mut self.next, &mut self.waiting) {
            for (k, v) in other.sent.iter().filter(|s| !heavy(other.id, s.0)) {
                f.set_param(k, *v);
            }
        }
        let to = &other.rest;
        self.rest.toward(to.before.to, to.after.to, to.lift.to, self.rate);
        self.limit = other.limit;
        // what it was handed is what this one holds now
        self.sent.clone_from(&other.sent);
    }

    /// `frames` of `buf` through the effect playing and the one taking over, which fades in once
    /// it has heard enough to sound whole.
    fn hand_over(&mut self, buf: &mut [Vec<f32>], frames: std::ops::Range<usize>) {
        let n = frames.len();
        let Some((next, heard)) = self.next.as_mut() else { return };
        for (s, c) in self.scratch.iter_mut().zip(buf.iter()) {
            s[..n].copy_from_slice(&c[frames.clone()]);
        }
        run(self.fx.as_mut(), buf, frames.clone());
        let k = buf.len().min(self.scratch.len());
        run(next.as_mut(), &mut self.scratch[..k], 0..n);
        let whole = next.latency();
        let from = *heard as f32 - whole as f32;
        fade_to(buf, frames.start, &self.scratch, n, |i| ((from + i as f32) / FADE as f32).clamp(0.0, 1.0));
        *heard += n;
        if *heard >= whole + FADE
            && let Some((next, _)) = self.next.take()
        {
            let old = std::mem::replace(&mut self.fx, next);
            hand_back(&mut self.spent, old);
            self.next = self.waiting.take().map(|w| (w, 0));
        }
    }
}

/// Put `old` where it is freed off the audio thread (its room is made beforehand).
fn hand_back(spent: &mut Vec<Box<dyn AudioEffect>>, old: Box<dyn AudioEffect>) {
    if spent.len() < spent.capacity() {
        spent.push(old);
    }
}

/// Every parameter of `from` on `to` (the same craft effect).
fn copy_params(from: &dyn AudioEffect, to: &mut dyn AudioEffect) {
    for p in from.params() {
        if let Some(v) = from.param(p.id) {
            to.set_param(p.id, v);
        }
    }
}

impl Processor for CraftFx {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() > self.channels {
            self.remake(buf.len());
        }
        let frames = buf.iter().map(Vec::len).min().unwrap_or(0);
        let mut at = 0;
        while at < frames {
            let left = frames - at;
            let n = if self.next.is_some() {
                left.min(PIECE)
            } else if self.rest.moving() {
                left.min(LIMIT_STEP)
            } else {
                left
            };
            let piece = at..at + n;
            at += n;
            if self.next.is_some() {
                // (an effect with `heavy` settings has nothing in `rest`)
                self.hand_over(buf, piece);
                continue;
            }
            self.follow_limit(n);
            let fx = self.fx.as_mut();
            self.rest.around(buf, piece.clone(), |buf| run(fx, buf, piece));
        }
    }
    fn latency(&self) -> usize {
        self.fx.latency()
    }
    fn takes(&self, e: &Effect) -> bool {
        self.takes_settings(e)
    }
    fn update(&mut self, e: &Effect) -> bool {
        self.take(e, false)
    }
    fn update_here(&mut self, e: &Effect) -> bool {
        self.take(e, true)
    }
    fn prepare(&mut self, channels: usize) {
        if channels > self.channels {
            self.remake(channels);
        }
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<CraftFx>().filter(|f| f.id == self.id) else { return false };
        // off the audio thread: a new curve is set here; a new room is not, as its impulse would
        // be worked out by the next block played
        if !self.same_heavy(f) {
            if self.id != "fft_filter" {
                return false;
            }
            copy_params(f.fx.as_ref(), self.fx.as_mut());
        }
        self.copy_from(f);
        true
    }
    fn retune_mut(&mut self, fresh: &mut dyn Processor) -> bool {
        let Some(f) = fresh.as_any_mut().downcast_mut::<CraftFx>().filter(|f| f.id == self.id) else { return false };
        if !self.same_heavy(f) {
            if f.channels < self.channels {
                return false;
            }
            // `fresh` is freed off the audio thread: what this one is done with goes along
            let new = std::mem::replace(&mut f.fx, Box::new(Gone));
            for old in self.spent.drain(..) {
                hand_back(&mut f.spent, old);
            }
            if self.next.is_none() {
                self.next = Some((new, 0));
            } else if let Some(old) = self.waiting.replace(new) {
                hand_back(&mut f.spent, old);
            }
        }
        self.copy_from(f);
        true
    }
    fn tail(&self) -> usize {
        self.fx.latency() + self.fx.tail_samples()
    }
}

/// AudioCraft's DeHummer: craft's for 50 and 60 Hz, 1.4.0's own notches for any other frequency (a
/// lane, a script, a session from before 1.5.0; ISSUES #923). It changes between the two with a
/// fade, so a lane sweeping over 50 Hz never restarts it.
pub struct HumFilter {
    craft: CraftFx,
    own: crate::fxextra::HumNotches,
    /// How much of `own` is heard: 0 craft's alone, 1 its own alone.
    share: Glide,
    /// The settings it plays: frequency, harmonics, Q.
    set: (f32, u32, f32),
    scratch: Vec<Vec<f32>>,
}

impl HumFilter {
    /// None for any other effect.
    pub fn new(e: &Effect, rate: f32) -> Option<HumFilter> {
        let Effect::DeHum { freq, harmonics, q } = *e else { return None };
        let mains = Effect::DeHum { freq: if on_mains(freq) { freq } else { 50.0 }, harmonics, q };
        Some(HumFilter {
            craft: CraftFx::new(&mains, rate)?,
            own: crate::fxextra::HumNotches::new(rate, freq, harmonics, q),
            share: Glide::at(if on_mains(freq) { 0.0 } else { 1.0 }),
            set: (freq, harmonics, q),
            scratch: vec![vec![0.0; PIECE]; 2],
        })
    }

    /// The value craft's effect plays parameter `id` with.
    #[cfg(test)]
    pub fn param(&self, id: &str) -> Option<f32> {
        self.craft.param(id)
    }
}

impl Processor for HumFilter {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if !self.share.moving() {
            return if self.share.to == 0.0 { self.craft.process(buf) } else { self.own.process(buf) };
        }
        if self.scratch.len() < buf.len() {
            self.prepare(buf.len());
        }
        let frames = buf.iter().map(Vec::len).min().unwrap_or(0);
        for at in (0..frames).step_by(PIECE) {
            let n = PIECE.min(frames - at);
            let own = &mut self.scratch[..buf.len()];
            for (s, c) in own.iter_mut().zip(buf.iter()) {
                s.clear();
                s.extend_from_slice(&c[at..at + n]);
            }
            self.own.process(own);
            run(self.craft.fx.as_mut(), buf, at..at + n);
            fade_to(buf, at, own, n, |_| self.share.next());
        }
    }
    fn takes(&self, e: &Effect) -> bool {
        matches!(e, Effect::DeHum { freq, .. } if !on_mains(*freq) || self.craft.takes_settings(e))
    }
    fn update(&mut self, e: &Effect) -> bool {
        let Effect::DeHum { freq, harmonics, q } = *e else { return false };
        self.set = (freq, harmonics, q);
        if on_mains(freq) {
            let taken = self.craft.take(e, false);
            if self.share.now == 1.0 && self.share.to == 1.0 {
                // (as below: hum from the last time rang on in its notches; ISSUES #935)
                self.craft.fx.reset();
            }
            self.share.toward(0.0, self.craft.rate);
            return taken;
        }
        if self.share.now == 0.0 {
            // (old sound in its filters from the last time)
            self.own.clear();
        }
        self.own.set(freq, harmonics, q);
        self.share.toward(1.0, self.craft.rate);
        true
    }
    fn prepare(&mut self, channels: usize) {
        self.craft.prepare(channels);
        self.own.prepare(channels);
        if self.scratch.len() < channels {
            self.scratch.resize(channels, vec![0.0; PIECE]);
        }
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        fresh.as_any().downcast_ref::<HumFilter>().is_some_and(|f| {
            let (freq, harmonics, q) = f.set;
            self.update(&Effect::DeHum { freq, harmonics, q })
        })
    }
    fn tail(&self) -> usize {
        self.craft.tail()
    }
}

/// The response (dB at a frequency, output gain included) `e` plays with, for the equalizer and
/// filter graphs: craft's effect's, or AudioCraft's original's for a Classic (`classic`) and for
/// the bands craft's has no place for (`kept_original`). None for an effect without one.
pub fn response(e: &Effect, rate: f32, classic: bool) -> Option<Box<dyn Fn(f32) -> f32>> {
    if classic || kept_original(e).is_some() {
        return crate::fxextra::response(e, rate);
    }
    let c = CraftFx::new(e, rate)?;
    c.fx.response_db(1000.0)?;
    let own = c.rest.before.to + c.rest.after.to;
    Some(Box::new(move |f| c.fx.response_db(f64::from(f)).unwrap_or(0.0) as f32 + own))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Effects menu effects craft-libs has none of the same kind for (the Loudness Meters
    /// measure with craft's meter but pass the sound untouched).
    const OURS: [&str; 8] = [
        "Echo",
        "Speech Volume Leveler",
        "Center Channel Extractor",
        "Graphic Phase Shifter",
        "Automatic Pitch Correction",
        "Automatic Phase Correction",
        "Loudness Meter",
        "Loudness Radar Meter",
    ];

    /// Every menu effect, at its defaults and with each setting moved, and the kinds a setting
    /// switches between (every Spectral Repair mode, the chorus and the flanger, 20 and 30 bands).
    fn variants() -> Vec<Effect> {
        let mut v = vec![];
        for e in Effect::all_defaults() {
            // (the Classics play AudioCraft's 1.4.0 code: `fxextra`'s tests)
            if matches!(e, Effect::Plugin { .. } | Effect::Imported { .. } | Effect::Extra(_)) {
                continue;
            }
            let mut moved = e.clone();
            for (path, _, _, lo, hi) in moved.auto_params() {
                moved.set_auto_param(&path, lo + (hi - lo) * 0.37);
            }
            v.push(e);
            v.push(moved);
        }
        for mode in 0..4 {
            v.push(Effect::SpectralRepair { cutoff_hz: None, mode, amount: 1.2, reduce_db: 20.0 });
        }
        v.push(Effect::ChorusFlanger { flanger: true, rate: 0.5, depth_ms: 3.0, feedback: 0.5, mix: 0.5 });
        v.push(Effect::GraphicEq { gains: vec![3.0; 20], master_db: 0.0 });
        v.push(Effect::GraphicEq { gains: vec![-3.0; 30], master_db: 0.0 });
        v
    }

    fn tone(channels: usize, n: usize) -> Vec<Vec<f32>> {
        (0..channels).map(|c| (0..n).map(|i| (i as f32 * 0.031 * (c + 1) as f32).sin() * 0.4).collect()).collect()
    }

    fn run(p: &mut dyn Processor, mut buf: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
        let n = buf[0].len();
        for k in (0..n).step_by(512) {
            let e = (k + 512).min(n);
            let mut b: Vec<Vec<f32>> = buf.iter().map(|c| c[k..e].to_vec()).collect();
            p.process(&mut b);
            for (c, x) in buf.iter_mut().zip(b) {
                c[k..e].copy_from_slice(&x);
            }
        }
        buf
    }

    /// Whether craft's effect plays (the DeHummer's sits beside AudioCraft's own notches).
    fn on_craft(p: &dyn Processor) -> bool {
        p.as_any().is::<CraftFx>() || p.as_any().is::<HumFilter>()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// Each menu effect plays on craft's, or is one of those craft has none of the same kind for.
    #[test]
    fn every_menu_effect_plays_on_craft_or_stays_ours() {
        for e in variants() {
            let craft = settings(&e, &mut |_, _| {}).is_some();
            assert_eq!(craft, !OURS.contains(&e.name()), "{}", e.name());
            let p = e.make(48_000.0);
            assert_eq!(on_craft(p.as_ref()), craft, "{} plays on what it maps to", e.name());
        }
    }

    /// Every setting handed over is one craft's effect has (craft ignores an unknown id, so a
    /// misspelt one would leave that setting at craft's default).
    #[test]
    fn every_mapped_setting_is_one_craft_has() {
        for e in variants() {
            let mut ids = vec![];
            let Some(id) = settings(&e, &mut |k, _| ids.push(k)) else { continue };
            let info = craft_audio_dsp::effect_info(id).unwrap_or_else(|| panic!("{}: no craft effect {id}", e.name()));
            // (`CraftFx` plays the gains and the limit itself)
            for k in ids.into_iter().filter(|k| ![BEFORE, AFTER, LIMIT, LIFT].contains(k)) {
                assert!(info.params.iter().any(|p| p.id == k), "{}: {id} has no `{k}`", e.name());
            }
        }
    }

    /// 1.7.0: the Dynamics' and the Dynamics Processing's make-up comes before their limit, as
    /// AudioCraft's own did: a cut (an automation lane or a script can give one) plays quieter,
    /// never louder (craft's 0..30 dB make-up turned it into up to 30 dB more), a boost never
    /// passes the limit, and craft's level stays near the Classic's (AudioCraft's original).
    #[test]
    fn dynamics_makeup_comes_before_the_limit() {
        let db = |x: &[Vec<f32>]| {
            let n = x.iter().map(|c| c.len()).sum::<usize>().max(1);
            10.0 * (x.iter().flatten().map(|v| (*v as f64).powi(2)).sum::<f64>() / n as f64).max(1e-20).log10()
        };
        let peak = |x: &[Vec<f32>]| x.iter().flatten().fold(0f32, |m, v| m.max(v.abs()));
        for name in ["Dynamics", "Dynamics Processing"] {
            let base = Effect::all_defaults().into_iter().find(|e| e.name() == name).expect("the effect");
            let limit = if name == "Dynamics" { "limit_db" } else { "ceiling_db" };
            let at = |m: f32, classic: bool| {
                let mut e = base.clone();
                *e.num_mut("makeup").expect("make-up") = m;
                *e.num_mut(limit).expect("limit") = -6.0;
                let e = if classic { crate::fxextra::to_extra(&e).expect("its Classic") } else { e };
                let mut p = e.make(48_000.0);
                // after the first half second, once the dynamics have settled
                run(p.as_mut(), tone(2, 48_000)).iter().map(|c| c[24_000..].to_vec()).collect::<Vec<_>>()
            };
            let zero = db(&at(0.0, false));
            for m in [-24.0f32, -12.0, 12.0] {
                let (craft, classic) = (at(m, false), at(m, true));
                if m < 0.0 {
                    assert!(db(&craft) < zero + f64::from(m) * 0.5, "{name}: a {m} dB make-up plays quieter: {} dB, at 0 dB {zero} dB", db(&craft));
                }
                assert!(peak(&craft) <= 10f32.powf(-6.0 / 20.0) * 1.12, "{name}: the -6 dB limit holds with {m} dB make-up: peak {}", peak(&craft));
                assert!((db(&craft) - db(&classic)).abs() < 3.0, "{name} at {m} dB make-up: craft {} dB, Classic {} dB", db(&craft), db(&classic));
            }
        }
    }

    /// Whatever a session, preset or assistant stored (NaN, huge, tiny, empty lists), each
    /// swapped effect builds and plays finite sound, mono, stereo and in six channels.
    #[test]
    fn stored_values_never_upset_a_swapped_effect() {
        let mut odd = vec![
            Effect::GraphicEq { gains: vec![], master_db: 0.0 },
            Effect::NotchFilter { freqs: vec![60.0; 40], depth_db: -200.0, q: 1e9 },
            Effect::FftFilter { points: vec![] },
            Effect::FftFilter { points: (0..100).map(|i| (20.0 * 1.07f32.powi(i), (i % 7) as f32 * 3.0 - 9.0)).collect() },
            Effect::FftFilter { points: vec![(f32::NAN, 0.0), (1000.0, f32::INFINITY), (500.0, 6.0), (400.0, -6.0)] },
            Effect::ParametricEq { bands: vec![], master_db: 0.0 },
        ];
        for e in Effect::all_defaults().into_iter().filter(|e| settings(e, &mut |_, _| {}).is_some()) {
            for v in [f32::NAN, f32::INFINITY, -1e30, 1e30, 0.0] {
                let mut x = e.clone();
                for (path, ..) in e.auto_params() {
                    if let Some(n) = x.num_mut(&path) {
                        *n = v;
                    }
                }
                odd.push(x);
            }
        }
        for e in odd {
            for ch in [1, 2, 6] {
                let mut p = e.make(48_000.0);
                let out = run(p.as_mut(), tone(ch, 4096));
                assert!(out.iter().flatten().all(|v| v.is_finite()), "{} ({ch} channels): {e:?}", e.name());
            }
        }
    }

    /// Every Effects menu setting 1.0.6 saved (`tests/fixtures/effects-1.0.6.json`: each effect
    /// at its defaults and moved, with the settings since dropped) still loads and plays: on
    /// craft's effect where it maps to one, and finite.
    #[test]
    fn settings_saved_by_1_0_6_still_load() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/effects-1.0.6.json");
        let text = std::fs::read_to_string(path).expect("the fixture");
        let old: Vec<Effect> = serde_json::from_str(&text).expect("1.0.6's settings load");
        assert!(old.len() >= 80, "(every effect, twice: {})", old.len());
        for want in ["\"width\"", "\"drive\"", "\"tone_hz\"", "\"cutoff_hz\""] {
            assert!(text.contains(want), "(the fixture holds the dropped {want})");
        }
        for e in old {
            let mut p = e.make(48_000.0);
            assert_eq!(on_craft(p.as_ref()), !OURS.contains(&e.name()), "{}", e.name());
            let out = run(p.as_mut(), tone(2, 8192));
            assert!(out.iter().flatten().all(|v| v.is_finite()), "{}", e.name());
        }
    }

    /// A session whose tracks hold every effect setting 1.0.6 saved (the form is the same up to
    /// 1.4.0: the effects' saved settings did not change in between) keeps each value when saved
    /// (the Extra-only ones too, since 1.6.0), and opens and plays: the effects run, on craft's
    /// where they map.
    #[test]
    fn sessions_with_old_effect_settings_save_and_open() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/effects-1.0.6.json");
        let text = std::fs::read_to_string(path).expect("the fixture");
        let raw: Vec<serde_json::Value> = serde_json::from_str(&text).expect("json");
        let old: Vec<Effect> = serde_json::from_str(&text).expect("1.0.6's settings load");
        let dir = std::env::temp_dir().join(format!("audiocraft-oldfx-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("old effects.acsession");
        let mut s = crate::session::Session::new("Old effects", 48_000, 0);
        for chunk in old.chunks(crate::rack::MAX_SLOTS) {
            let i = s.add_track(true);
            s.tracks[i].rack = chunk.iter().cloned().map(crate::dsp::EffectSlot::new).collect();
        }
        s.path = Some(file.clone());
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.session = Some(s);
        h.app.save_session(false);
        // every value is kept, the Extra-only ones too (1.6.0: craft's effect keeps them unused,
        // for "Use the Classic Version"; 1.5.0 dropped them)
        let saved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("saved")).expect("json");
        let stored: Vec<serde_json::Value> = saved["tracks"].as_array().unwrap().iter().flat_map(|t| t["rack"].as_array().unwrap().iter().map(|e| e["effect"].clone())).collect();
        assert_eq!(stored.len(), raw.len());
        let keys = |v: &serde_json::Value| -> Vec<String> { v.as_object().and_then(|o| o.values().next()).and_then(|x| x.as_object()).map(|o| o.keys().cloned().collect()).unwrap_or_default() };
        for (now, was) in stored.iter().zip(&raw) {
            let gone: Vec<String> = keys(was).into_iter().filter(|k| !keys(now).contains(k)).collect();
            assert!(gone.is_empty(), "every setting is kept: {gone:?} of {was}");
            let (a, b): (Effect, Effect) = (serde_json::from_value(now.clone()).expect("reads"), serde_json::from_value(was.clone()).expect("reads"));
            assert_eq!(a, b, "the same values: {was}");
        }
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.try_load_session(&file).expect("opens");
        let loaded: Vec<Effect> = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.rack.iter().map(|e| e.effect.clone())).collect();
        assert_eq!(loaded.len(), old.len(), "every effect is there");
        for e in loaded {
            let mut p = e.make(48_000.0);
            let out = run(p.as_mut(), tone(2, 4096));
            assert!(out.iter().flatten().all(|v| v.is_finite()), "{}", e.name());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Applying a swapped effect to a file is undone and redone exactly.
    #[test]
    fn a_swapped_effect_applied_to_a_file_undoes_and_redoes() {
        let mut h = crate::tests_app::Harness::new(true, false);
        h.frames(2);
        let data = |h: &crate::tests_app::Harness| h.app.cur().map(|f| f.data.clone()).expect("a file");
        for e in variants().into_iter().filter(|e| settings(e, &mut |_, _| {}).is_some()).step_by(3) {
            let before = data(&h);
            let slot = crate::dsp::EffectSlot::new(e.clone());
            h.app.process(e.name(), move |d, a, b| crate::dsp::apply_chain(d, a, b, &[slot]));
            let after = data(&h);
            assert!(after.ch.iter().flatten().all(|v| v.is_finite()), "{}", e.name());
            h.app.undo();
            assert_eq!(data(&h).ch, before.ch, "{}: undo restores the audio", e.name());
            h.app.redo();
            assert_eq!(data(&h).ch, after.ch, "{}: redo applies it again", e.name());
        }
    }

    /// The units are converted: what a setting says is what is heard.
    #[test]
    fn the_settings_mean_what_they_say() {
        let quiet = |e: Effect| {
            let mut p = e.make(48_000.0);
            let out = run(p.as_mut(), tone(2, 24_000));
            rms(&out[0][12_000..])
        };
        let flat = rms(&tone(2, 24_000)[0][12_000..]);
        // Amplify: -12 dB is a quarter of the level
        let a = quiet(Effect::Amplify { gain_db: -12.0 }) / flat;
        assert!((a - 0.251).abs() < 0.01, "amplify -12 dB: {a}");
        // a Simple Filter low-pass at 100 Hz takes the 240 Hz tone well down
        let lp = quiet(Effect::Filter { kind: FilterKind::LowPass, freq: 100.0, q: 0.707, gain_db: 0.0 });
        assert!(lp < flat * 0.3, "low-pass: {lp} of {flat}");
        // Distortion keeps a full-scale peak at full scale, as AudioCraft's did (at 0 dB of drive
        // craft's soft clip alone brings it down to 0.76)
        let mut p = Effect::Distortion { drive_db: 0.0, mix: 1.0 }.make(48_000.0);
        let full: Vec<Vec<f32>> = (0..2).map(|_| (0..9600).map(|i| (i as f32 * 0.05).sin()).collect()).collect();
        let peak = run(p.as_mut(), full).iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!((0.9..1.1).contains(&peak), "distortion peak {peak}");
    }

    /// The Delay's time, and the Analog Delay's spread (the right side later by `spread_ms`).
    #[test]
    fn delay_times_land_where_they_are_set() {
        let first_echo = |e: Effect, ch: usize| {
            let mut p = e.make(48_000.0);
            let mut imp = vec![vec![0.0f32; 48_000]; 2];
            imp[0][0] = 1.0;
            imp[1][0] = 1.0;
            let out = run(p.as_mut(), imp);
            out[ch].iter().skip(10).position(|v| v.abs() > 0.05).map(|i| i + 10)
        };
        assert_eq!(first_echo(Effect::Delay { time_ms: 250.0, feedback: 0.0, mix: 0.5 }, 0).map(|i| (i as f32 / 48.0).round()), Some(250.0));
        let ad = Effect::AnalogDelay { time_ms: 200.0, feedback: 0.0, drive: 0.0, spread_ms: 40.0, tone_hz: 8000.0, mix: 0.5 };
        let (l, r) = (first_echo(ad.clone(), 0).expect("left echo"), first_echo(ad, 1).expect("right echo"));
        assert!(((r as f32 - l as f32) / 48.0 - 40.0).abs() < 1.5, "spread: left {l}, right {r}");
        assert!(((l + r) as f32 / 96.0 - 200.0).abs() < 1.5, "the two sides around the delay time: {l}, {r}");
    }

    /// Moving the Analog Delay's spread (automated, every block) moves only its sides, never
    /// the delay time between them: that moved both sides at once and clicked (the stress test's
    /// B3).
    #[test]
    fn the_analog_delay_spread_moves_only_the_sides() {
        let delay = |spread_ms: f32| {
            let mut d = None;
            let e = Effect::AnalogDelay { time_ms: 300.0, feedback: 0.3, drive: 0.2, spread_ms, tone_hz: 5000.0, mix: 0.4 };
            settings(&e, &mut |k, v| {
                if k == "delay" {
                    d = Some(v);
                }
            });
            d
        };
        assert_eq!(delay(0.0), delay(80.0));
        assert_eq!(delay(0.0), Some(300.0));
    }

    /// Only changed settings are handed over again, and never one too few: a setting moved away
    /// and back, and back again after a retune to other settings, is what craft's effect holds.
    #[test]
    fn every_changed_setting_reaches_craft() {
        let gain = |g: f32| Effect::Amplify { gain_db: g };
        let mut p = CraftFx::new(&gain(-6.0), 48_000.0).expect("amplify");
        for g in [-6.0, 3.0, -6.0] {
            assert!(p.update(&gain(g)));
            assert_eq!(p.param("gain"), Some(g));
        }
        let fresh = CraftFx::new(&gain(9.0), 48_000.0).expect("amplify");
        assert!(p.retune(&fresh));
        assert_eq!(p.param("gain"), Some(9.0));
        assert!(p.update(&gain(-6.0)));
        assert_eq!(p.param("gain"), Some(-6.0), "back to a value sent before the retune");
    }

    /// The reverb times AudioCraft's tanks had: rising with the knob, about 0.6, 1.2 and 10.7 s.
    #[test]
    fn reverb_knobs_turn_into_reverb_times() {
        let (lo, mid, hi) = (tank_rt60(0.0), tank_rt60(0.5), tank_rt60(1.0));
        assert!((lo - 0.6).abs() < 0.05 && (mid - 1.23).abs() < 0.05 && (hi - 10.7).abs() < 0.3, "{lo} {mid} {hi}");
        assert!(tank_rt60(f32::NAN).is_finite() && tank_rt60(5.0) <= 20.0);
    }

    /// A drawn FFT Filter curve keeps its shape on craft's eight points: a short curve exactly
    /// (its own points, the rest on the line), a long one read at eight points.
    #[test]
    fn fft_filter_curves_keep_their_shape() {
        let take = |points: &[(f32, f32)]| {
            let mut v = [(0.0f32, 0.0f32); 8];
            fft_points(points, &mut |k, x| {
                let i = (k.as_bytes()[1] - b'1') as usize;
                if k.ends_with("_freq") { v[i].0 = x } else if k.ends_with("_gain") { v[i].1 = x }
            });
            v
        };
        let short = [(100.0, -12.0), (1000.0, 6.0), (10_000.0, -3.0)];
        let got = take(&short);
        for p in short {
            assert!(got.contains(&p), "{p:?} kept in {got:?}");
        }
        for w in got.windows(2) {
            assert!(w[0].0 < w[1].0, "rising frequencies: {got:?}");
        }
        for (f, g) in got {
            assert!((g - curve_db(&short, f)).abs() < 1e-3, "{f} Hz on the line");
        }
        let long: Vec<(f32, f32)> = (0..30).map(|i| (50.0 * 1.2f32.powi(i), if i < 15 { 0.0 } else { -20.0 })).collect();
        for (f, g) in take(&long) {
            assert!((g - curve_db(&long, f)).abs() < 1e-3, "{f} Hz read off the long curve");
        }
    }
}
