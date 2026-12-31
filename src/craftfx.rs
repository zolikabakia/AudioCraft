//! The built-in effects from craft-audio-dsp (craft-libs), behind the plug-in interface
//! AudioCraft's effect chain uses (`soundcraft_dsp::Plugin`), so they go in any rack slot,
//! render offline and keep their settings like any plug-in.
//!
//! Their ids are `craft:<id>` (`craft:compressor`). Sessions saved with the SoundCraft built-ins
//! open on the craft-libs effect that does the same job (`migrate`); parameters with the same id
//! carry over, the others start at their defaults. SoundCraft effects with no craft-libs
//! counterpart, and the instruments, stay SoundCraft's.

use craft_audio_dsp::effects::{Category as CraftCategory, EffectInfo};
use craft_audio_dsp::{AudioEffect, Unit as CraftUnit};
use soundcraft_dsp::{Category, ParamInfo, Plugin, PluginInfo, Taper, Unit};
use std::sync::OnceLock;

pub const PREFIX: &str = "craft:";

/// The SoundCraft built-in effects that open as craft-libs effects. Their own code left
/// `vendor/soundcraft-dsp` in 0.35 (CraftLibs task 4); a saved session naming one opens on the
/// craft effect `migrate` gives (the test checks that against this list).
#[cfg(test)]
pub const OLD_IDS: [&str; 21] = [
    "eq_1band", "eq_7band", "compressor", "expander_gate", "de_esser", "maximizer", "room_reverb", "plate_reverb", "mod_delay",
    "chorus", "flanger", "phaser", "pitch_shifter", "gain", "trim", "invert", "dither", "saturator", "signal_generator", "ring_mod",
    "lofi",
];

/// The craft-libs effect that replaces a SoundCraft built-in in a saved session.
pub fn migrate(old: &str) -> Option<&'static str> {
    Some(match old {
        "eq_1band" => "craft:parametric_eq",
        "eq_7band" => "craft:parametric_eq_full",
        "compressor" => "craft:compressor",
        "expander_gate" => "craft:gate",
        "de_esser" => "craft:deesser",
        "maximizer" => "craft:maximizer",
        "room_reverb" | "plate_reverb" => "craft:reverb",
        "mod_delay" => "craft:delay",
        "chorus" => "craft:chorus_flanger",
        "flanger" => "craft:flanger",
        "phaser" => "craft:phaser",
        "pitch_shifter" => "craft:pitch_shifter",
        "gain" | "trim" => "craft:amplify",
        "invert" => "craft:invert",
        "dither" => "craft:dither",
        "saturator" => "craft:distortion",
        "signal_generator" => "craft:signal_generator",
        // 1.5.0: the Ring Modulator (the same settings) and the Bit Crusher
        "ring_mod" => "craft:ring_mod",
        "lofi" => "craft:bitcrusher",
        _ => return None,
    })
}

fn unit(u: CraftUnit) -> Unit {
    match u {
        CraftUnit::Decibels => Unit::Db,
        CraftUnit::Hertz => Unit::Hz,
        CraftUnit::Milliseconds => Unit::Ms,
        CraftUnit::Seconds => Unit::Seconds,
        CraftUnit::Percent => Unit::Percent,
        CraftUnit::Ratio => Unit::Ratio,
        CraftUnit::Semitones => Unit::Semitones,
        CraftUnit::Toggle => Unit::Toggle,
        CraftUnit::Choice => Unit::Choice,
        _ => Unit::None,
    }
}

fn category(c: CraftCategory) -> Category {
    match c {
        CraftCategory::Filter => Category::Eq,
        CraftCategory::Dynamics => Category::Dynamics,
        CraftCategory::Time => Category::Delay,
        CraftCategory::Pitch => Category::PitchShift,
        CraftCategory::Modulation => Category::Modulation,
        CraftCategory::Reverb => Category::Reverb,
        _ => Category::Other,
    }
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Every craft-libs effect with its plug-in description, built once.
fn table() -> &'static [(&'static EffectInfo, &'static PluginInfo)] {
    static T: OnceLock<Vec<(&'static EffectInfo, &'static PluginInfo)>> = OnceLock::new();
    T.get_or_init(|| {
        craft_audio_dsp::effects()
            .iter()
            .map(|e| {
                let params: Vec<ParamInfo> = e
                    .params
                    .iter()
                    .map(|p| ParamInfo {
                        id: p.id,
                        name: p.name,
                        min: p.min,
                        max: p.max,
                        default: p.default,
                        unit: unit(p.unit),
                        taper: if p.log_scale && p.min > 0.0 { Taper::Log } else { Taper::Linear },
                        choices: p.choices,
                    })
                    .collect();
                let info: &'static PluginInfo = Box::leak(Box::new(PluginInfo {
                    id: leak(format!("{PREFIX}{}", e.id)),
                    name: e.name,
                    short_name: leak(e.name.chars().take(8).collect()),
                    category: category(e.category),
                    params: Box::leak(params.into_boxed_slice()),
                    is_instrument: false,
                    audiosuite: true,
                }));
                (e, info)
            })
            .collect()
    })
}

fn find(id: &str) -> Option<&'static (&'static EffectInfo, &'static PluginInfo)> {
    table().iter().find(|(_, i)| i.id == id)
}

/// The description of a craft-libs effect (`craft:<id>`).
pub fn info(id: &str) -> Option<&'static PluginInfo> {
    find(id).map(|(_, i)| *i)
}

/// The craft-libs effects for the effect menus (the signal generator, which replaces its input,
/// is left out as the SoundCraft one was).
pub fn list() -> impl Iterator<Item = &'static PluginInfo> {
    table().iter().map(|(_, i)| *i).filter(|i| i.id != "craft:signal_generator")
}

/// A new instance of a craft-libs effect, prepared for 48 kHz stereo (hosts prepare it again).
pub fn create(id: &str) -> Option<Box<dyn Plugin>> {
    let (entry, info) = find(id)?;
    let mut p = CraftPlugin {
        info,
        entry,
        fx: None,
        values: vec![],
        offline: false,
        rate: 48_000.0,
        crush_to_hz: None,
    };
    p.prepare(48_000.0, 1024, 2);
    Some(Box::new(p))
}

/// The `frames` of each channel of `io` (as far as the shortest goes) through `fx`: up to 64
/// channels in a list on the stack (a list made per block allocated on the audio thread, REVIEW
/// item 38); more take a short Vec.
pub fn run(fx: &mut dyn AudioEffect, io: &mut [Vec<f32>], frames: std::ops::Range<usize>) {
    const STACK: usize = 64;
    let end = io.iter().map(Vec::len).min().unwrap_or(0).min(frames.end);
    let part = frames.start.min(end)..end;
    let channels = io.len();
    if let [a, b] = io {
        fx.process(&mut [&mut a[part.clone()], &mut b[part]]);
    } else if channels <= STACK {
        let mut chans: [&mut [f32]; STACK] = std::array::from_fn(|_| <&mut [f32]>::default());
        for (slot, c) in chans.iter_mut().zip(io.iter_mut()) {
            *slot = &mut c[part.clone()];
        }
        fx.process(&mut chans[..channels]);
    } else {
        let mut chans: Vec<&mut [f32]> = io.iter_mut().map(|c| &mut c[part.clone()]).collect();
        fx.process(&mut chans);
    }
}

/// Start `fx` (made for `channels` channels) afresh with its settings as they are. The Convolution
/// Reverb works its impulse out in the first block it plays: it plays one silent frame here, so
/// that never happens on the audio thread (ISSUES #911).
pub fn settle(fx: &mut dyn AudioEffect, channels: usize) {
    if fx.id() == "convolution_reverb" {
        run(fx, &mut vec![vec![0.0]; channels.max(1)], 0..1);
    }
    fx.reset();
}

struct CraftPlugin {
    info: &'static PluginInfo,
    entry: &'static EffectInfo,
    fx: Option<Box<dyn AudioEffect>>,
    /// The values set so far, kept so a new `prepare` (another rate or channel count) keeps them.
    values: Vec<(&'static str, f32)>,
    offline: bool,
    /// The rate `prepare` gave.
    rate: f32,
    /// A Bit Crusher's target rate in Hz from a session saved before 1.5.0, played as the rate
    /// divide it is at `rate`; a Rate Divide set after it takes its place.
    crush_to_hz: Option<f32>,
}

/// The Bit Crusher's setting that says how many samples each one is held, and the SoundCraft Bit
/// Crusher's it took the place of: a rate in Hz.
const RATE_DIVIDE: &str = "rate_divide";
const OLD_CRUSH_RATE: &str = "sample_rate";

/// The Bit Crusher's rate divide for a target of `hz` at `rate`. A hair off a whole divide is that
/// divide: craft holds the next whole number of samples.
fn rate_divide(rate: f32, hz: f32, divide: &craft_audio_dsp::ParamSpec) -> f32 {
    let d = rate / hz.max(1.0);
    divide.sanitize(if (d - d.round()).abs() < 1e-3 { d.round() } else { d })
}

/// The value the saved settings `params` of plug-in `id` play its parameter `param` with, for its
/// dialog: a Bit Crusher from before 1.5.0 holds its rate in Hz until its Rate Divide is moved
/// (ISSUES #925). None: its default.
pub fn saved_value(id: &str, params: &[(String, f32)], param: &str, rate: f32) -> Option<f32> {
    let of = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| *v);
    if param != RATE_DIVIDE {
        return of(param);
    }
    let spec = find(migrate(id).unwrap_or(id))?.0.params.iter().find(|p| p.id == param)?;
    let of = |k: &str| of(k).filter(|v| v.is_finite());
    of(param).or_else(|| of(OLD_CRUSH_RATE).map(|hz| rate_divide(rate, hz, spec)))
}

/// Write `value` for `param` into the saved settings `params`. A Rate Divide takes the place of an
/// old Bit Crusher's rate in Hz: a lane names its setting by its place in the list, so none may
/// leave it (ISSUES #929), and the divide itself is kept, as in Hz it was another one on a device at
/// another rate (ISSUES #955).
pub fn save_value(params: &mut Vec<(String, f32)>, param: &str, value: f32) {
    let has = |k: &str| params.iter().position(|(n, _)| n == k);
    match has(param).or_else(|| has(OLD_CRUSH_RATE).filter(|_| param == RATE_DIVIDE)) {
        Some(i) => params[i] = (param.to_string(), value),
        None => params.push((param.to_string(), value)),
    }
}

/// Is `label` the name of a lane drawn for the old rate in Hz?
pub fn is_old_rate(label: &str) -> bool {
    label.ends_with(OLD_CRUSH_RATE)
}

/// In the settings `params` as they play: where a lane named `label`, on the setting at `path`, was
/// drawn for the old rate in Hz and a Rate Divide has taken that setting's place since
/// (`save_value`), the old one is back, at `hz`. What the lane says stays what it was, down to 0 Hz
/// (ISSUES #967).
pub fn follow_old_rate(params: &mut [(String, f32)], path: &str, label: &str, hz: f32) {
    let place = path.strip_prefix("p.").and_then(|i| i.parse::<usize>().ok());
    if is_old_rate(label)
        && let Some(p) = place.and_then(|i| params.get_mut(i)).filter(|p| p.0 == RATE_DIVIDE)
    {
        *p = (OLD_CRUSH_RATE.to_string(), hz);
    }
}

impl Plugin for CraftPlugin {
    fn info(&self) -> &'static PluginInfo {
        self.info
    }

    fn prepare(&mut self, sample_rate: f32, _max_block: usize, channels: usize) {
        self.rate = sample_rate;
        // the same rate in Hz at another device rate
        if let Some(hz) = self.crush_to_hz {
            self.set_param(OLD_CRUSH_RATE, hz);
        }
        let mut fx = (self.entry.create)(sample_rate, channels.max(1));
        fx.set_offline(self.offline);
        for (k, v) in &self.values {
            fx.set_param(k, *v);
        }
        settle(fx.as_mut(), channels);
        self.fx = Some(fx);
    }

    fn set_offline(&mut self, offline: bool) {
        self.offline = offline;
        if let Some(fx) = &mut self.fx {
            fx.set_offline(offline);
        }
    }

    fn reset(&mut self) {
        if let Some(fx) = &mut self.fx {
            fx.reset();
        }
    }

    fn set_param(&mut self, id: &str, value: f32) -> bool {
        // a rate in Hz, heard at once: a lane may move it (ISSUES #926)
        if id == OLD_CRUSH_RATE
            && value.is_finite()
            && let Some(divide) = self.entry.params.iter().find(|p| p.id == RATE_DIVIDE)
        {
            self.set_param(RATE_DIVIDE, rate_divide(self.rate, value, divide));
            self.crush_to_hz = Some(value);
            return true;
        }
        let Some(spec) = self.entry.params.iter().find(|p| p.id == id) else {
            return false;
        };
        if spec.id == RATE_DIVIDE {
            self.crush_to_hz = None;
        }
        let v = spec.sanitize(value);
        match self.values.iter_mut().find(|(k, _)| *k == spec.id) {
            Some(slot) => slot.1 = v,
            None => self.values.push((spec.id, v)),
        }
        if let Some(fx) = &mut self.fx {
            fx.set_param(spec.id, v);
        }
        true
    }

    fn param(&self, id: &str) -> Option<f32> {
        let spec = self.entry.params.iter().find(|p| p.id == id)?;
        Some(self.values.iter().find(|(k, _)| *k == spec.id).map(|(_, v)| *v).unwrap_or(spec.default))
    }

    fn process(&mut self, io: &mut [Vec<f32>], frames: usize) {
        if let Some(fx) = &mut self.fx {
            run(fx.as_mut(), io, 0..frames);
        }
    }

    fn latency(&self) -> usize {
        self.fx.as_ref().map(|f| f.latency()).unwrap_or(0)
    }

    fn tail_samples(&self) -> usize {
        self.fx.as_ref().map(|f| f.tail_samples()).unwrap_or(0)
    }

    fn gain_reduction_db(&self) -> f32 {
        self.fx.as_ref().map(|f| f.gain_reduction_db()).unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(n: usize) -> Vec<Vec<f32>> {
        (0..2)
            .map(|c| (0..n).map(|i| (i as f32 * 0.031 * (c + 1) as f32).sin() * 0.4).collect())
            .collect()
    }

    /// Every craft-libs effect works as a rack plug-in: it is listed, keeps its parameter
    /// values, processes a block without leaving it non-finite, and survives a new prepare.
    #[test]
    fn every_craft_effect_works_as_a_plugin() {
        assert!(list().count() > 40);
        for info in table().iter().map(|(_, i)| *i) {
            let mut p = create(info.id).expect(info.id);
            for par in info.params {
                let v = par.min + (par.max - par.min) * 0.37;
                assert!(p.set_param(par.id, v), "{} {}", info.id, par.id);
            }
            assert!(!p.set_param("no such parameter", 1.0));
            p.prepare(44_100.0, 512, 2);
            for par in info.params {
                let want = match par.unit {
                    Unit::Toggle | Unit::Choice => (par.min + (par.max - par.min) * 0.37).round(),
                    _ => par.min + (par.max - par.min) * 0.37,
                };
                assert_eq!(p.param(par.id), Some(want), "{} {} kept over prepare", info.id, par.id);
            }
            let mut io = tone(4096);
            for b in 0..8 {
                let mut block: Vec<Vec<f32>> = io.iter().map(|c| c[b * 512..(b + 1) * 512].to_vec()).collect();
                p.process(&mut block, 512);
                for (c, v) in block.into_iter().enumerate() {
                    io[c][b * 512..(b + 1) * 512].copy_from_slice(&v);
                }
            }
            assert!(io.iter().flatten().all(|v| v.is_finite()), "{} finite", info.id);
        }
    }

    /// A session saved with the SoundCraft built-ins opens on the craft-libs effects: each old
    /// id points at a craft effect that exists, and an effect at its defaults passes sound.
    #[test]
    fn old_builtin_ids_open_on_craft_effects() {
        for old in OLD_IDS {
            let new = migrate(old).unwrap_or_else(|| panic!("{old} has a craft effect"));
            assert!(info(new).is_some(), "{old} -> {new}");
            assert!(soundcraft_dsp::create(old).is_none(), "{old}'s own code is gone");
        }
        for kept in soundcraft_dsp::plugins() {
            assert!(migrate(kept.id).is_none(), "{} has no craft effect, so it stays", kept.id);
        }
        let mut p = create(migrate("compressor").unwrap_or_default()).expect("compressor");
        let mut io = tone(1024);
        p.process(&mut io, 1024);
        assert!(io[0].iter().any(|v| v.abs() > 0.01), "sound passes");
    }

    /// A Ring Modulator and a Bit Crusher saved before 1.5.0 open on craft's with their settings:
    /// the ring modulator's are craft's own, the Bit Crusher's target rate becomes the rate
    /// divide at the rate it plays at (8 kHz at 48 kHz: every 6th sample held; craft's default
    /// is 4).
    #[test]
    fn a_saved_ring_modulator_and_bit_crusher_keep_their_settings() {
        let ring = crate::plugins::PluginProc::new("ring_mod", &[("frequency".into(), 880.0), ("effect".into(), 2.0)], None, 48_000.0);
        let crush = crate::plugins::PluginProc::new("lofi", &[("bits".into(), 6.0), ("sample_rate".into(), 8_000.0), ("noise".into(), 30.0)], None, 48_000.0);
        assert_eq!(ring.param("frequency"), Some(880.0));
        assert_eq!(ring.param("effect"), Some(2.0));
        assert_eq!(crush.param("bits"), Some(6.0));
        assert_eq!(crush.param("rate_divide"), Some(6.0));
    }
}
