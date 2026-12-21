//! Tests for track parameter automation (Show Envelopes), keyframe interpolation and the
//! generic effect-parameter access the automation uses.

use crate::curves::{self, Handles, Interp};
use crate::dsp::{Effect, EffectSlot};
use crate::session::{Clip, Session, mixdown};

use crate::tests::dc_file as dc;

fn clip(len: f64) -> Clip {
    Clip { id: 3, file_id: 1, name: "c".into(), start: 0.0, offset: 0.0, len, gain_db: 0.0, muted: false, fade_in: 0.0, fade_out: 0.0, env: vec![], pan_env: vec![], rack: vec![], speed: 1.0, fx: Default::default(), auto_in: true, auto_out: true, curves: Default::default() }
}

#[test]
fn every_effect_lists_settable_parameters() {
    for e in Effect::all_defaults() {
        let ps = e.auto_params();
        for (path, label, v, lo, hi) in ps {
            assert!(!label.is_empty() && lo <= v && v <= hi, "{} {path}", e.name());
            let mut e2 = e.clone();
            assert!(e2.set_auto_param(&path, (lo + hi) * 0.5), "{} {path} can be set", e.name());
            let after = e2.auto_params().into_iter().find(|p| p.0 == path).map(|p| p.2).unwrap_or(f32::NAN);
            assert!((after - (lo + hi) * 0.5).abs() <= 1e-3 * (hi - lo).abs().max(1.0), "{} {path}: {after}", e.name());
        }
    }
    let mut d = Effect::Delay { time_ms: 300.0, feedback: 0.3, mix: 0.5 };
    assert!(!d.set_auto_param("nope", 1.0));
    assert!(!d.set_auto_param("mix", f32::NAN));
    assert_eq!(crate::dsp::param_label("bands.1.gain_db"), "Band 2 Gain (dB)");
}

#[test]
fn mute_rack_and_effect_automation_are_heard() {
    let data = dc(2.0);
    let mut s = Session::new("auto", 48000, 1);
    s.tracks[0].clips.push(clip(2.0));
    // Amplify +0 dB in the rack; its gain is automated from 0 dB to -20 dB at 1 s (held)
    s.tracks[0].rack.push(EffectSlot::new(Effect::Amplify { gain_db: 0.0 }));
    let tr = &mut s.tracks[0];
    let i = tr.auto.param_mut("fx.0.gain_db", "Amplify: Gain (dB)", "Amplify", -40.0, 24.0);
    tr.auto.params[i].env = vec![(0.0, 0.0), (1.0, -20.0)];
    tr.auto.params[i].hs = vec![Handles { hold: true, ..Default::default() }, Default::default()];
    let out = mixdown(&s.snapshot(&|_| Some(data.clone())), 48000, 0.0, 2.0);
    let early = out.ch[0][24000].abs();
    let late = out.ch[0][72000].abs();
    assert!(early > 0.3, "{early}");
    assert!(late < early * 0.2, "the automated gain is heard: {early} -> {late}");
    // automation off: the effect's own setting
    s.tracks[0].io.automation = 0;
    let out = mixdown(&s.snapshot(&|_| Some(data.clone())), 48000, 0.0, 2.0);
    assert!(out.ch[0][72000].abs() > 0.3);
    s.tracks[0].io.automation = 1;
    // mute automation: silent after 1.5 s
    let tr = &mut s.tracks[0];
    tr.auto.params.clear();
    let m = tr.auto.param_mut("mute", "Mute", "", 0.0, 1.0);
    tr.auto.params[m].env = vec![(0.0, 0.0), (1.5, 1.0)];
    tr.auto.params[m].hs = vec![Handles { hold: true, ..Default::default() }, Default::default()];
    let out = mixdown(&s.snapshot(&|_| Some(data.clone())), 48000, 0.0, 2.0);
    let (on, off) = (out.ch[0][48000].abs(), out.ch[0][90000].abs());
    assert!(on > 0.3 && off < 1e-6, "mute automation: {on} before, {off} after; extra.mute {:?}", s.snapshot(&|_| Some(data.clone())).tracks[0].extra.mute);
    // rack output automation
    let tr = &mut s.tracks[0];
    tr.auto.params.clear();
    let o = tr.auto.param_mut("rack.out", "Rack Output", "", -48.0, 24.0);
    tr.auto.params[o].env = vec![(0.0, -12.0)];
    let out = mixdown(&s.snapshot(&|_| Some(data.clone())), 48000, 0.0, 1.0);
    let g = out.ch[0][24000].abs();
    assert!((g - 0.5 * crate::audio::undb(-12.0)).abs() < 0.02, "{g}");
}

#[test]
fn hold_and_interpolation_choices() {
    let env = vec![(0.0, 0.0), (1.0, -12.0), (2.0, 0.0)];
    let mut hs = vec![];
    curves::set_interp(&env, &mut hs, 0, Interp::Hold);
    assert_eq!(curves::eval(&env, &hs, 0.9, 0.0, false), 0.0, "held until the next keyframe");
    assert!((curves::eval(&env, &hs, 1.5, 0.0, false) + 6.0).abs() < 1e-4, "then linear again");
    curves::set_interp(&env, &mut hs, 1, Interp::BezierBroken);
    assert!(hs[1].on && hs[1].broken && !hs[1].hold);
    assert_eq!(hs[1].interp(), Interp::BezierBroken);
    curves::set_interp(&env, &mut hs, 1, Interp::Linear);
    assert_eq!(hs[1], Handles::default());
    // a held keyframe plays as a step once baked
    let baked = curves::bake(&env, &hs, false, 0.01);
    assert!((crate::session::env_db(&baked, 0.99) - 0.0).abs() < 1e-3);
    let at1 = crate::session::env_db(&baked, 1.0);
    assert!((at1 + 12.0).abs() < 1e-3, "{at1}: {:?}", &baked[..baked.len().min(8)]);
}

/// REVIEW item 22: live playback of an automated effect builds no processor on the audio
/// thread; the effect builder makes them and the chain takes their settings over.
#[test]
fn live_automation_builds_nothing_on_the_audio_thread() {
    use crate::session::{ChainCache, render_mix};
    crate::dsp::start_effect_builder();
    // a builder of this test's own: no other test takes its answers (ISSUES #777)
    crate::dsp::use_own_builder();
    let data = dc(4.0);
    let mut s = Session::new("auto", 48000, 1);
    s.tracks[0].clips.push(clip(4.0));
    s.tracks[0].rack.push(EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 }));
    let tr = &mut s.tracks[0];
    let i = tr.auto.param_mut("fx.0.time_ms", "Delay: Time", "Delay", 0.0, 2000.0);
    tr.auto.params[i].env = vec![(0.0, 100.0), (4.0, 900.0)];
    let mix = s.snapshot(&|_| Some(data.clone()));
    let mut cache = ChainCache::live();
    cache.sync(&mix, 48000.0);
    let (mut out, mut tmp, mut peaks) = (vec![], vec![], vec![]);
    let before = crate::dsp::MAKES.with(|m| m.get());
    let mut t0 = 0.0;
    for _ in 0..40 {
        render_mix(&mix, &mut cache, 48000.0, t0, 512, &mut out, &mut tmp, &mut peaks);
        t0 += 512.0 / 48000.0;
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(crate::dsp::MAKES.with(|m| m.get()), before, "no processor was built on the render thread");
    // the automation reached the chain's settings
    let v = serde_json::to_value(&cache.chains[0].0[0].effect).unwrap();
    let ms = v["Delay"]["time_ms"].as_f64().unwrap();
    assert!(ms > 100.0, "the automated time is in place: {ms}");
}

/// REVIEW item 46: a loop over a track with a latent effect: after each wrap, the click at the
/// loop's start is heard at the start again (the read-ahead wraps with the loop).
#[test]
fn a_loop_with_latency_plays_its_start_after_each_wrap() {
    use crate::session::{ChainCache, render_mix};
    let rate = 48000u32;
    let mut d = crate::audio::AudioData::new(rate, 1, rate as usize);
    d.ch[0][0] = 1.0;
    let data = std::sync::Arc::new(d);
    let mut s = Session::new("loop", rate, 1);
    let mut c = clip(1.0);
    c.file_id = 1;
    s.tracks[0].clips.push(c);
    // Automatic Pitch Correction at rest: a pure delay of 1024 samples
    let latent = Effect::all_defaults().into_iter().find(|e| matches!(e, Effect::AutoPitch { .. })).expect("pitch correction");
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mix = s.snapshot(&|_| Some(data.clone()));
    let mut cache = ChainCache::live();
    cache.sync(&mix, rate as f32);
    let (ls, le) = (0.0, 0.25);
    cache.loop_range = Some((ls, le));
    let (mut out, mut tmp, mut peaks) = (vec![], vec![], vec![]);
    cache.preroll(&mix, rate as f32, ls, &mut tmp, &mut peaks);
    // play the loop three times, as the engine does: up to its end, then from its start
    let block = 512usize;
    let len = ((le - ls) * rate as f64) as usize;
    for pass in 0..3 {
        let mut heard = vec![];
        let mut done = 0;
        while done < len {
            let n = block.min(len - done);
            render_mix(&mix, &mut cache, rate as f32, ls + done as f64 / rate as f64, n, &mut out, &mut tmp, &mut peaks);
            heard.extend_from_slice(&out[0][..n]);
            done += n;
        }
        let peak = heard.iter().take(64).fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.3, "pass {pass}: the click at the loop's start is heard ({peak})");
    }
}
