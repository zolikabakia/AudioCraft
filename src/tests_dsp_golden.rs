//! Golden outputs of every built-in effect and instrument, so that a change in their sound is
//! always a decision.
//!
//! - `tests/golden/builtin-effects.json`: the SoundCraft built-ins and instruments, recorded
//!   from the code AudioCraft shipped before the craft-libs refactor. The 21 that open as
//!   craft-libs effects (`craftfx::migrate`) left the file with their code (19 in 0.35, the Ring
//!   Modulator and Bit Crusher in 1.5.0).
//! - `tests/golden/menu-effects.json`: the Effects menu's own effects, at their defaults and with
//!   every setting moved, recorded from 1.5.0, when most of them moved onto craft-libs' effects
//!   (`fxcraft`).
//!
//! - `tests/golden/extra-effects.json`: the Classic versions (1.6.0's Extras, `fxextra`), rendered by 1.4.0
//!   (b4899030) itself: each case's settings as 1.4.0 stored them, and its sound (the same
//!   signal and fingerprint as here; defaults, settings at 37 % and 81 % of their ranges, and the
//!   cases a setting outside those does: the equalizers' pass filters and band counts, the
//!   flanger mode, the rooms, the vocal modes). It is never rewritten from this code.
//!
//! What each move changed in the sound is in docs/CRAFT-LIBS.md. `AUDIOCRAFT_WRITE_GOLDEN=dsp
//! cargo test ... _match_their_golden_output` rewrites both files; do that only from code whose
//! sound is the reference.

use serde_json::{Value, json};

/// Whether `AUDIOCRAFT_WRITE_GOLDEN` names this golden file (`dsp`, `sesx`, or both with a
/// comma): one variable left in the shell never rewrites every reference (REVIEW item 181).
pub(crate) fn writes_golden(name: &str) -> bool {
    writes_golden_with(std::env::var("AUDIOCRAFT_WRITE_GOLDEN").ok().as_deref(), name)
}

/// `writes_golden` for the variable's value `v` (None: not set). The test of the switch gives
/// the value here and changes no environment: set, it made the golden tests on other threads
/// rewrite their files instead of comparing (ISSUES #779).
pub(crate) fn writes_golden_with(v: Option<&str>, name: &str) -> bool {
    v.is_some_and(|v| v.split(',').any(|x| x.trim().eq_ignore_ascii_case(name)))
}
use std::path::PathBuf;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;
/// 0.75 s of sound, then 0.5 s of silence for tails.
const SOUND: usize = 36_000;
const TOTAL: usize = 60_000;
/// Every this many frames, one sample is recorded.
const STRIDE: usize = 997;

fn golden_path(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(file)
}

/// A deterministic test signal: two tones, a decaying click train and a noise burst.
fn input(c: usize) -> Vec<f32> {
    let mut seed = 0x1234_5678u32 ^ (c as u32 * 0x9E37_79B9);
    (0..TOTAL)
        .map(|i| {
            if i >= SOUND {
                return 0.0;
            }
            let t = i as f32 / RATE;
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let noise = (seed as f32 / u32::MAX as f32 - 0.5) * if (12_000..18_000).contains(&i) { 0.6 } else { 0.0 };
            let click = if i % 6_000 < 40 { 0.8 * (1.0 - (i % 6_000) as f32 / 40.0) } else { 0.0 };
            0.3 * (std::f32::consts::TAU * (220.0 + 110.0 * c as f32) * t).sin()
                + 0.15 * (std::f32::consts::TAU * 3_100.0 * t).sin()
                + click
                + noise
        })
        .collect()
}

/// Run effect `id` with every parameter at its default (`tweak` false) or moved off it, over the
/// test signal in 512-frame blocks; instruments get a note at the start.
fn render(id: &str, tweak: bool) -> Option<Vec<Vec<f32>>> {
    Some(run(soundcraft_dsp::create(id)?, tweak))
}

/// The test signal through `fx` (see [`render`]).
fn run(mut fx: Box<dyn soundcraft_dsp::Plugin>, tweak: bool) -> Vec<Vec<f32>> {
    let info = fx.info();
    fx.set_offline(true);
    fx.prepare(RATE, BLOCK, 2);
    if tweak {
        for p in info.params {
            let v = match p.unit {
                soundcraft_dsp::Unit::Toggle => p.max,
                soundcraft_dsp::Unit::Choice => p.max,
                _ => p.min + (p.max - p.min) * 0.37,
            };
            fx.set_param(p.id, v);
        }
    }
    if info.is_instrument {
        let s: Vec<f32> = (0..24_000).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
        let _ = fx.set_sample(Some(std::sync::Arc::new(soundcraft_dsp::SampleBuffer { sample_rate: RATE, channels: vec![s.clone(), s] })));
        // a kick, snare, hat and a middle C: every instrument has something to play
        for n in [36u8, 38, 42, 60] {
            fx.note_on(0, n, 100);
        }
    }
    let src = [input(0), input(1)];
    let mut out = vec![Vec::with_capacity(TOTAL), Vec::with_capacity(TOTAL)];
    let mut pos = 0;
    while pos < TOTAL {
        let n = BLOCK.min(TOTAL - pos);
        let mut io: Vec<Vec<f32>> = src.iter().map(|c| c[pos..pos + n].to_vec()).collect();
        if info.is_instrument && pos == SOUND {
            for n in [36u8, 38, 42, 60] {
                fx.note_off(0, n);
            }
        }
        fx.process(&mut io, n);
        for (o, b) in out.iter_mut().zip(io) {
            o.extend_from_slice(&b);
        }
        pos += n;
    }
    out
}

fn fingerprint(out: &[Vec<f32>]) -> Value {
    let chans: Vec<Value> = out
        .iter()
        .map(|c| {
            let rms = (c.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / c.len() as f64).sqrt();
            let peak = c.iter().fold(0f32, |m, v| m.max(v.abs()));
            let picks: Vec<f32> = c.iter().step_by(STRIDE).copied().collect();
            json!({"rms": rms, "peak": peak, "samples": picks})
        })
        .collect();
    Value::Array(chans)
}

fn all() -> Value {
    let mut m = serde_json::Map::new();
    for info in soundcraft_dsp::plugins() {
        for tweak in [false, true] {
            if let Some(out) = render(info.id, tweak) {
                m.insert(format!("{}{}", info.id, if tweak { "/tweaked" } else { "" }), fingerprint(&out));
            }
        }
    }
    Value::Object(m)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 2e-4 + 2e-4 * a.abs().max(b.abs())
}

/// Within `rel` of each other (plus a floor for near-silence).
fn near(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= 1e-4 + rel * a.abs().max(b.abs())
}

/// An Effects menu effect over the test signal in 512-frame blocks, through the processor the
/// app plays it with.
fn render_effect(e: &crate::dsp::Effect) -> Vec<Vec<f32>> {
    let mut p = e.make(RATE);
    let src = [input(0), input(1)];
    let mut out = vec![Vec::with_capacity(TOTAL), Vec::with_capacity(TOTAL)];
    for pos in (0..TOTAL).step_by(BLOCK) {
        let n = BLOCK.min(TOTAL - pos);
        let mut io: Vec<Vec<f32>> = src.iter().map(|c| c[pos..pos + n].to_vec()).collect();
        p.process(&mut io);
        for (o, b) in out.iter_mut().zip(io) {
            o.extend_from_slice(&b);
        }
    }
    out
}

/// Every Effects menu effect at its defaults and with each setting moved off them, by name.
fn menu_all() -> Value {
    let mut m = serde_json::Map::new();
    for e in crate::dsp::Effect::all_defaults() {
        // the Extras have their own file (1.4.0's sound, see `extra_effects_sound_as_1_4_0_did`)
        if matches!(e, crate::dsp::Effect::Plugin { .. } | crate::dsp::Effect::Imported { .. } | crate::dsp::Effect::Extra(_)) {
            continue;
        }
        for tweak in [false, true] {
            let mut e = e.clone();
            if tweak {
                for (path, _, v, ..) in e.auto_params() {
                    // (in the ranges the file was recorded with; some are the knobs' own since 1.7.8)
                    let (lo, hi) = e.point_value_range(&path).map_or_else(|| crate::dsp::param_range(&path, v), |(lo, hi)| (lo.min(v), hi.max(v)));
                    e.set_auto_param(&path, lo + (hi - lo) * 0.37);
                }
            }
            let key = format!("{}{}", e.name(), if tweak { "/tweaked" } else { "" });
            m.insert(key, fingerprint(&render_effect(&e)));
        }
    }
    Value::Object(m)
}

/// `now` against the golden file `file` (or written to it, see the module notes): the same
/// effects, each with the same levels and samples. With `exact_everywhere` false the samples are
/// compared only on Windows x86_64, where the file was recorded; elsewhere each effect's levels
/// (RMS within 3 %, peak within 10 %), as `sin`, `powf` and fused multiply-adds round their last
/// bit differently on other systems and a reverb's or delay's feedback carries that on (an exact
/// comparison broke 1.2.0's Linux tests).
fn check(file: &str, now: Value, exact_everywhere: bool) {
    let exact = exact_everywhere || cfg!(all(windows, target_arch = "x86_64"));
    if writes_golden("dsp") {
        let p = golden_path(file);
        eprintln!("wrote the golden file {}", p.display());
        let _ = std::fs::create_dir_all(p.parent().unwrap_or(&p));
        std::fs::write(&p, serde_json::to_string_pretty(&now).unwrap_or_default()).expect("write golden");
        return;
    }
    let text = std::fs::read_to_string(golden_path(file)).unwrap_or_else(|e| panic!("tests/golden/{file}: {e}"));
    let want: Value = serde_json::from_str(&text).expect("golden json");
    let (Some(want), Some(now)) = (want.as_object(), now.as_object()) else {
        panic!("golden file is not an object");
    };
    assert_eq!(
        want.keys().collect::<Vec<_>>(),
        now.keys().collect::<Vec<_>>(),
        "the same effects as recorded"
    );
    let mut bad = vec![];
    for (k, w) in want {
        let n = &now[k];
        for c in 0..2 {
            let (wc, nc) = (&w[c], &n[c]);
            let num = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
            if !exact {
                if !near(num(&wc["rms"]), num(&nc["rms"]), 0.03) || !near(num(&wc["peak"]), num(&nc["peak"]), 0.10) {
                    bad.push(format!("{k} ch {c}: rms {} -> {}, peak {} -> {}", wc["rms"], nc["rms"], wc["peak"], nc["peak"]));
                }
                continue;
            }
            if !close(num(&wc["rms"]), num(&nc["rms"])) || !close(num(&wc["peak"]), num(&nc["peak"])) {
                bad.push(format!("{k} ch {c}: rms {} -> {}, peak {} -> {}", wc["rms"], nc["rms"], wc["peak"], nc["peak"]));
                continue;
            }
            let ws = wc["samples"].as_array().cloned().unwrap_or_default();
            let ns = nc["samples"].as_array().cloned().unwrap_or_default();
            if let Some(i) = (0..ws.len().max(ns.len())).find(|i| {
                !close(ws.get(*i).map(num).unwrap_or(f64::NAN), ns.get(*i).map(num).unwrap_or(f64::NAN))
            }) {
                bad.push(format!("{k} ch {c}: sample {} {} -> {}", i * STRIDE, ws[i.min(ws.len().saturating_sub(1))], ns.get(i).cloned().unwrap_or_default()));
            }
        }
    }
    assert!(bad.is_empty(), "effects that sound different:\n{}", bad.join("\n"));
}

#[test]
fn builtin_effects_match_their_golden_output() {
    // the SoundCraft built-ins: exact on every system (they passed Linux CI that way)
    check("builtin-effects.json", all(), true);
}

#[test]
fn menu_effects_match_their_golden_output() {
    // craft's effects: exact on Windows x86_64, by level elsewhere
    check("menu-effects.json", menu_all(), false);
}

/// The Extras sound as 1.4.0 did: each case of `tests/golden/extra-effects.json` (settings as
/// 1.4.0 stored them, rendered by 1.4.0's own code) played as its Extra gives the very same
/// fingerprint on Windows x86_64, where it was recorded: every level and sample to the bit. On
/// other systems the levels (RMS within 3 %, peak within 10 %), as `check` does: their maths
/// rounds the last bit differently.
#[test]
fn extra_effects_sound_as_1_4_0_did() {
    let text = std::fs::read_to_string(golden_path("extra-effects.json")).expect("tests/golden/extra-effects.json");
    let want: Value = serde_json::from_str(&text).expect("golden json");
    let want = want.as_object().expect("an object");
    let exact = cfg!(all(windows, target_arch = "x86_64"));
    // every Extra has its cases
    for x in crate::fxextra::EXTRAS {
        assert!(want.contains_key(x.extra) && want.contains_key(&format!("{}/tweaked", x.extra)), "{} is in the file", x.extra);
    }
    let mut bad = vec![];
    for (k, case) in want {
        let inner: crate::dsp::Effect = serde_json::from_value(case["settings"].clone()).unwrap_or_else(|e| panic!("{k}: {e}"));
        let e = crate::dsp::Effect::Extra(Box::new(inner));
        assert!(k == e.name() || k.starts_with(&format!("{}/", e.name())), "{k} is {}", e.name());
        let now = fingerprint(&render_effect(&e));
        let w = &case["out"];
        let num = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
        if exact {
            // samples and peaks are f32: equal to the bit (serde_json reads a float back to within
            // its last f64 bit, which the f32 cannot hold); the RMS is summed in f64
            let f32s = |v: &Value| v.as_array().map(|a| a.iter().map(|x| num(x) as f32).map(f32::to_bits).collect::<Vec<_>>()).unwrap_or_default();
            for c in 0..2 {
                let (wc, nc) = (&w[c], &now[c]);
                if f32s(&wc["samples"]) != f32s(&nc["samples"])
                    || (num(&wc["peak"]) as f32).to_bits() != (num(&nc["peak"]) as f32).to_bits()
                    || (num(&wc["rms"]) - num(&nc["rms"])).abs() > 1e-12 * num(&wc["rms"]).abs().max(1e-12)
                {
                    bad.push(format!("{k} ch {c}: rms {} -> {}, peak {} -> {}", wc["rms"], nc["rms"], wc["peak"], nc["peak"]));
                }
            }
            continue;
        }
        for c in 0..2 {
            if !near(num(&w[c]["rms"]), num(&now[c]["rms"]), 0.03) || !near(num(&w[c]["peak"]), num(&now[c]["peak"]), 0.10) {
                bad.push(format!("{k} ch {c}: rms {} -> {}, peak {} -> {}", w[c]["rms"], now[c]["rms"], w[c]["peak"], now[c]["peak"]));
            }
        }
    }
    assert!(bad.is_empty(), "Classic versions that do not sound as 1.4.0 did:\n{}", bad.join("\n"));
}
