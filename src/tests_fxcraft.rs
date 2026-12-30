//! Cycle 1 of the 1.7.1 fix run, craft's effects behind AudioCraft's settings (#911, #912,
//! #915-#926): what a lane, an older session or an edit asks for is what is heard, and nothing
//! slow happens on the audio thread.

use crate::audio::undb;
use crate::dsp::{Chain, Effect, EffectSlot, FilterKind, Processor};
use crate::tests_app::effect_named;

const RATE: f32 = 48_000.0;

/// `n` frames of a sine at `hz` and `db`, in two channels.
fn sine(hz: f32, db: f32, n: usize) -> Vec<Vec<f32>> {
    vec![(0..n).map(|i| (std::f32::consts::TAU * hz * i as f32 / RATE).sin() * undb(db)).collect(); 2]
}

/// `p` over `src` in blocks of `block` frames.
fn play(p: &mut dyn Processor, src: &[Vec<f32>], block: usize) -> Vec<Vec<f32>> {
    let mut out = vec![Vec::new(); src.len()];
    for at in (0..src[0].len()).step_by(block) {
        let mut b: Vec<Vec<f32>> = src.iter().map(|c| c[at..(at + block).min(c.len())].to_vec()).collect();
        p.process(&mut b);
        for (o, c) in out.iter_mut().zip(b) {
            o.extend(c);
        }
    }
    out
}

fn rms_db(x: &[f32]) -> f32 {
    crate::audio::db((x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt())
}

fn peak(x: &[Vec<f32>]) -> f32 {
    x.iter().flatten().fold(0.0, |m, v| m.max(v.abs()))
}

fn with(e: &Effect, set: &[(&str, f32)]) -> Effect {
    let mut e = e.clone();
    for (path, v) in set {
        assert!(e.set_auto_param(path, *v), "{} {path}", e.name());
    }
    e
}

/// The level of a settled 1 kHz sine at `db` after `e`.
fn level_after(e: &Effect, db: f32) -> f32 {
    let out = play(e.make(RATE).as_mut(), &sine(1000.0, db, 48_000), 512);
    rms_db(&out[0][24_000..]) + 3.01
}

/// ISSUES #911: no room of the Convolution Reverb is worked out by the block that plays: not the
/// first one of a new processor, nor the one after the room changed while it plays.
#[test]
fn issue911_a_room_is_ready_before_it_plays() {
    let block = || sine(300.0, -12.0, 256);
    let first = |p: &mut dyn Processor| {
        let mut b = block();
        let t = std::time::Instant::now();
        p.process(&mut b);
        t.elapsed()
    };
    for kind in 0..5u8 {
        let e = Effect::ConvolutionReverb { kind, mix: 0.5 };
        // (the best of three: another program may take the processor for a moment)
        let new = (0..3).map(|_| first(e.make(RATE).as_mut())).min().unwrap();
        let changed = (0..3)
            .map(|_| {
                let mut p = Effect::ConvolutionReverb { kind: (kind + 1) % 5, mix: 0.5 }.make(RATE);
                play(p.as_mut(), &sine(300.0, -12.0, 4096), 256);
                assert!(!p.update(&e), "another room is not taken in place");
                let mut fresh = e.make(RATE);
                assert!(p.retune_mut(fresh.as_mut()), "it is faded in");
                (0..24).map(|_| first(p.as_mut())).max().unwrap()
            })
            .min()
            .unwrap();
        // (against what a block of this room takes here; working a room out takes many times that)
        let mut p = e.make(RATE);
        let steady = (0..40).map(|_| first(p.as_mut())).min().unwrap();
        let most = steady * 12 + std::time::Duration::from_micros(500);
        assert!(new < most && changed < most, "room {kind}: a new one's first block {new:?}, after a change {changed:?}");
    }
    // the new room is the one heard, without a jump, and the mix still follows
    let room = |kind| Effect::ConvolutionReverb { kind, mix: 1.0 };
    let mut p = room(0).make(RATE);
    play(p.as_mut(), &sine(300.0, -12.0, 48_000), 256);
    assert!(p.retune_mut(room(3).make(RATE).as_mut()));
    let silence = vec![vec![0.0; 96_000]; 2];
    let src = sine(300.0, -12.0, 48_000);
    let out = play(p.as_mut(), &src, 256);
    let jump = out[0].windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
    assert!(jump < 0.08, "no click: {jump}");
    let tail = play(p.as_mut(), &silence, 256);
    let want = {
        let mut q = room(3).make(RATE);
        play(q.as_mut(), &src, 256);
        play(q.as_mut(), &silence, 256)
    };
    let (a, b) = (rms_db(&tail[0][24_000..48_000]), rms_db(&want[0][24_000..48_000]));
    assert!((a - b).abs() < 1.5, "the new room's tail: {a} dB, {b} dB from a fresh one");
}

/// ISSUES #912: a level lane goes as far down as it says, past the lowest value craft's own
/// parameter takes, in every effect with one; and as far up as its knob.
#[test]
fn issue912_a_level_cut_is_as_deep_as_asked() {
    for (name, path) in [
        ("Graphic Equalizer", "master_db"),
        ("Parametric Equalizer", "master_db"),
        ("Scientific Filter", "gain_db"),
        ("Hard Limiter", "input_boost"),
        ("Single-band Compressor", "makeup"),
        ("Tube-modeled Compressor", "makeup"),
        ("Multiband Compressor", "makeup"),
        ("Mastering", "maximize_db"),
        ("Dynamics", "makeup"),
        ("Dynamics Processing", "makeup"),
    ] {
        let e = effect_named(name);
        // far below every threshold, so the level is all that moves
        let at = |db: f32| level_after(&with(&e, &[(path, db)]), -45.0);
        let zero = at(0.0);
        for cut in [-10.0, -20.0, -35.0, -60.0] {
            let got = at(cut) - zero;
            assert!((got - cut).abs() < 0.5, "{name}: {cut} dB asked, {got:.1} dB heard");
        }
    }
    let mb = effect_named("Multiband Compressor");
    let at = |db: f32| level_after(&with(&mb, &[("makeup", db)]), -45.0);
    assert!((at(24.0) - at(12.0) - 12.0).abs() < 0.5, "the whole of the Output Gain knob counts");
    // ceilings below craft's lowest
    for (name, path, lim) in [("Hard Limiter", "ceiling_db", -40.0), ("Dynamics", "limit_db", -45.0), ("Dynamics Processing", "ceiling_db", -45.0)] {
        let e = with(&effect_named(name), &[(path, lim)]);
        let out = play(e.make(RATE).as_mut(), &sine(1000.0, -3.0, 48_000), 512);
        let p = crate::audio::db(peak(&[out[0][24_000..].to_vec()]));
        assert!((p - lim).abs() < 1.0, "{name}: a limit of {lim} dB holds at {p:.1} dB");
    }
    // the equalizer's graph shows it too
    let faded = with(&effect_named("Graphic Equalizer"), &[("master_db", -50.0)]);
    let r = crate::fxcraft::response(&faded, RATE).unwrap();
    assert!((r(1000.0) + 50.0).abs() < 0.1, "{}", r(1000.0));
}

/// ISSUES #919: the Dynamics' limit is never passed, also while the make-up or the limit itself
/// jumps (a preset, a stepped lane) on loud material.
#[test]
fn issue919_the_limit_holds_while_settings_jump() {
    for (name, path) in [("Dynamics", "limit_db"), ("Dynamics Processing", "ceiling_db")] {
        let set = |makeup: f32, limit: f32| with(&effect_named(name), &[("makeup", makeup), (path, limit), ("comp_db", 0.0)]);
        for (from, to) in [((0.0, -20.0), (-24.0, -20.0)), ((-24.0, -20.0), (0.0, -20.0)), ((12.0, -10.0), (-40.0, -10.0)), ((0.0, -20.0), (0.0, -45.0)), ((0.0, -45.0), (6.0, -20.0))] {
            // loud already, and (the worst case: the limiter is at rest) loud from the jump on
            for before in [-1.0, -90.0] {
                let mut p = set(from.0, from.1).make(RATE);
                play(p.as_mut(), &sine(500.0, before, 24_000), 512);
                assert!(p.update(&set(to.0, to.1)), "taken in place");
                let out = play(p.as_mut(), &sine(500.0, -1.0, 4800), 512);
                let most = from.1.max(to.1);
                let got = crate::audio::db(peak(&out));
                assert!(got <= most + 0.3, "{name} {from:?} -> {to:?}, {before} dB before: {got:.1} dB heard, the limit is {most} dB");
            }
        }
    }
}

/// ISSUES #915: at its default settings the DeEsser leaves the treble of ordinary sound alone and
/// takes sibilance down; its whole threshold knob counts.
#[test]
fn issue915_the_deesser_takes_sibilance_only() {
    let mut seed = 1u32;
    // noise falling 6 dB an octave from 200 Hz up: 17 dB less above 6.5 kHz than in all, a bright
    // voice or mix; at -20 dBFS
    let mut low = 0.0f32;
    let broad: Vec<f32> = (0..96_000)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            low += 0.026 * (seed as f32 / u32::MAX as f32 - 0.5 - low);
            low
        })
        .collect();
    let gain = undb(-20.0 - rms_db(&broad));
    let music = vec![broad.iter().map(|v| v * gain).collect::<Vec<f32>>(); 2];
    let hiss: Vec<Vec<f32>> = sine(8000.0, -20.0, 96_000);
    let treble = |x: &[Vec<f32>]| {
        let hp = crate::dsp::Biquad::new(FilterKind::HighPass, RATE, 6500.0, 0.707, 0.0);
        let mut z = crate::dsp::BqState::default();
        rms_db(&x[0][48_000..].iter().map(|v| z.run(&hp, *v)).collect::<Vec<f32>>())
    };
    let de = effect_named("DeEsser");
    let loss = |e: &Effect, x: &[Vec<f32>]| treble(x) - treble(&play(e.make(RATE).as_mut(), x, 512));
    assert!(loss(&de, &music) < 1.0, "ordinary sound loses {:.1} dB of treble", loss(&de, &music));
    assert!(loss(&de, &hiss) > 6.0, "sibilance is taken down: {:.1} dB", loss(&de, &hiss));
    let (lo, hi) = crate::fxcraft::top::DEESS_THRESHOLD;
    let sent = |t: f32| crate::fxcraft::CraftFx::new(&with(&de, &[("threshold", t)]), RATE).unwrap().param("threshold").unwrap();
    assert_eq!((sent(lo), sent(-30.0), sent(hi)), (-40.0, -12.0, 0.0));
}

/// ISSUES #916: a moved point of the FFT Filter's curve is never worked out on the audio thread:
/// the processor asks for a fresh one, which fades in and is what is heard then; the newest wins.
#[test]
fn issue916_a_moving_curve_is_built_elsewhere() {
    let curve = |db: f32| Effect::FftFilter { points: vec![(20.0, 0.0), (1000.0, db), (20_000.0, 0.0)] };
    let mut p = curve(0.0).make(RATE);
    play(p.as_mut(), &sine(1000.0, -6.0, 24_000), 128);
    for db in [-10.0, -20.0, -30.0] {
        assert!(!p.update(&curve(db)), "not in place");
        let mut fresh = curve(db).make(RATE);
        let ((), n) = crate::alloc_count::count(|| assert!(p.retune_mut(fresh.as_mut())));
        assert_eq!(n, 0, "taken without allocating");
        let mut b = sine(1000.0, -6.0, 128);
        let ((), n) = crate::alloc_count::count(|| p.process(&mut b));
        assert_eq!(n, 0, "and played without");
    }
    let (out, n) = {
        let src = sine(1000.0, -6.0, 48_000);
        let mut blocks: Vec<Vec<Vec<f32>>> = (0..375).map(|k| src.iter().map(|c| c[k * 128..(k + 1) * 128].to_vec()).collect()).collect();
        let ((), n) = crate::alloc_count::count(|| blocks.iter_mut().for_each(|b| p.process(b)));
        (blocks.iter().flat_map(|b| b[0].clone()).collect::<Vec<f32>>(), n)
    };
    assert_eq!(n, 0, "one fades into the next without allocating or freeing");
    let end = rms_db(&out[36_000..]) + 3.01 + 6.0;
    assert!((end + 30.0).abs() < 2.0, "the last curve is heard: {end:.1} dB");
    // an offline render sets it at once
    let mut q = curve(0.0).make(RATE);
    assert!(q.update_here(&curve(-30.0)));
}

/// ISSUES #917: after a list grew back to its length every setting is what the dialog shows.
#[test]
fn issue917_no_setting_stays_behind_when_a_list_changes() {
    let notch = |freqs: &[f32], q: f32| Effect::NotchFilter { freqs: freqs.to_vec(), depth_db: -30.0, q };
    let mut c = crate::fxcraft::CraftFx::new(&notch(&[400.0, 900.0], 12.0), RATE).unwrap();
    for (e, width) in [(notch(&[400.0], 60.0), 2.0), (notch(&[400.0, 900.0], 12.0), 0.0), (notch(&[1.0; 6], 20.0), 1.0), (notch(&[], 12.0), 0.0), (notch(&[400.0, 900.0], 20.0), 1.0)] {
        assert!(c.update(&e));
        assert_eq!(c.param("width"), Some(width), "{e:?}");
    }
}

/// ISSUES #918: a Classic effect put in front of another Classic, or taken away again, leaves the
/// other one's tail alone.
#[test]
fn issue918_a_classic_in_front_keeps_the_next_ones_tail() {
    let slot = |n: &str, set: &[(&str, f32)]| EffectSlot::new(with(&effect_named(n), set));
    let verb = slot("Reverb Classic", &[("room", 0.9), ("mix", 1.0)]);
    let delay = slot("Delay Classic", &[("mix", 0.0)]);
    let ring = |edits: &[&[EffectSlot]]| {
        let mut c = Chain::new(std::slice::from_ref(&verb), RATE);
        c.process(&mut sine(400.0, -6.0, 24_000));
        for slots in edits {
            c.update(slots, RATE);
        }
        let mut b = vec![vec![0.0f32; 9600]; 2];
        c.process(&mut b);
        b
    };
    let alone = ring(&[]);
    assert!(peak(&alone) > 0.01, "(it rings)");
    let both = [delay.clone(), verb.clone()];
    assert_eq!(ring(&[&both]), alone, "with a Delay Classic in front");
    assert_eq!(ring(&[&both, std::slice::from_ref(&verb)]), alone, "and with it gone again");
}

/// ISSUES #920, #923, #924: what craft's effect has no place for plays on AudioCraft's original
/// one, with nothing left out: a notch band, a sixth peak, a hum of 100 Hz, a dip between the
/// points craft's curve would be read at. The dialog says so.
#[test]
fn issue920_923_924_nothing_is_left_out_without_a_word() {
    use crate::dsp::EqBand;
    let band = |kind, freq: f32, gain_db: f32, q: f32| EqBand { kind, freq, gain_db, q, on: true };
    let eq = |bands: Vec<EqBand>| Effect::ParametricEq { bands, master_db: 0.0 };
    let peaks = |n: usize| eq((0..n).map(|i| band(FilterKind::Peak, if i == 5 { 1000.0 } else { 6000.0 + 500.0 * i as f32 }, if i == 5 { 12.0 } else { 0.0 }, 1.0)).collect());
    let gain = |e: &Effect| level_after(e, -30.0) + 30.0;
    assert!(gain(&eq(vec![band(FilterKind::Notch, 1000.0, 0.0, 2.0)])) < -30.0, "a notch band");
    assert!((gain(&peaks(6)) - 12.0).abs() < 0.5, "the sixth peak: {}", gain(&peaks(6)));
    let hum = Effect::DeHum { freq: 1000.0, harmonics: 1, q: 5.0 };
    assert!(gain(&hum) < -30.0, "another hum");
    let mut dip = vec![(20.0, 0.0), (100.0, 0.0), (300.0, 0.0), (900.0, 0.0), (1000.0, -40.0), (1100.0, 0.0), (5000.0, 0.0), (9000.0, 0.0), (20_000.0, 0.0)];
    let fft = Effect::FftFilter { points: dip.clone() };
    assert!(gain(&fft) < -15.0, "a narrow dip: {}", gain(&fft));
    let own = [eq(vec![band(FilterKind::Notch, 1000.0, 0.0, 2.0)]), peaks(6), hum, fft];
    for e in &own {
        assert!(crate::fxcraft::notes(e).iter().any(|n| n.contains("AudioCraft's original")), "{e:?}: said");
    }
    // craft's plays what it can: a band that is off, five peaks, mains hum, eight points
    let mut off = band(FilterKind::Notch, 1000.0, 0.0, 2.0);
    off.on = false;
    dip.truncate(8);
    for e in [eq(vec![off]), peaks(5), Effect::DeHum { freq: 60.0, harmonics: 3, q: 30.0 }, Effect::FftFilter { points: dip }] {
        assert_eq!(crate::fxcraft::kept_original(&e), None, "{e:?}");
        assert!(crate::fxcraft::notes(&e).is_empty());
    }
}

/// ISSUES #923: a lane sweeping the DeHummer's frequency over 50 Hz is followed in place, without a
/// click or an allocation, and takes out the hum it is at.
#[test]
fn issue923_the_hum_frequency_sweeps() {
    let hum = |freq: f32| Effect::DeHum { freq, harmonics: 1, q: 5.0 };
    let mut p = hum(50.0).make(RATE);
    let heard = |p: &mut Box<dyn Processor>, hz: f32| {
        let out = play(p.as_mut(), &sine(hz, -6.0, 24_000), 512);
        let jump = out[0][512..].windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(jump < 0.02, "no click: {jump}");
        rms_db(&out[0][18_000..]) + 9.01
    };
    assert!(heard(&mut p, 50.0) < -30.0);
    for (f, other) in [(100.0, 50.0), (60.0, 100.0), (100.0, 60.0), (50.0, 100.0)] {
        let (e, mut b) = (hum(f), sine(f, -60.0, 512));
        let (ok, n) = crate::alloc_count::count(|| p.update(&e) && { p.process(&mut b); true });
        assert!(ok && n == 0, "in place ({n} allocations)");
        assert!(heard(&mut p, f) < -30.0, "{f} Hz is out");
        assert!(heard(&mut p, other) > -10.0, "{other} Hz is not");
    }
}

/// ISSUES #921: the dialogs go as far as craft's effects do, and a stored value past that is told.
#[test]
fn issue921_knobs_end_where_crafts_effects_do() {
    use crate::fxcraft::{notes, top};
    let spec = |fx: &str, p: &str| craft_audio_dsp::effect_info(fx).unwrap().params.iter().find(|s| s.id == p).unwrap().max;
    assert_eq!(top::LOW_MID_HZ, spec("multiband_compressor", "xo1"));
    assert_eq!(top::MID_HIGH_HZ, spec("multiband_compressor", "xo2"));
    assert_eq!((top::DEESS_HZ, top::DEESS_DB), (spec("deesser", "frequency"), spec("deesser", "reduction")));
    assert_eq!(top::SCIENTIFIC_ORDER as f32, spec("scientific_filter", "order"));
    assert_eq!((top::NOISE_DB, top::NOISE_DB), (spec("denoise", "reduction"), spec("noise_suppression", "reduction")));
    assert_eq!((top::DELAY_MS, top::CABINET_HZ, top::ATTACK_MS), (spec("delay", "time"), spec("guitar_suite", "filter_freq"), spec("compressor", "attack")));
    for e in Effect::all_defaults() {
        if crate::fxcraft::settings(&e, &mut |_, _| {}).is_some() {
            assert!(notes(&e).is_empty(), "{}: nothing to tell at the defaults", e.name());
        }
    }
    let told = notes(&with(&effect_named("Multiband Compressor"), &[("x1", 1500.0), ("x2", 12_000.0)]));
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[0].contains("1500 Hz") && told[0].contains("1000 Hz"), "{told:?}");
    assert!(notes(&with(&effect_named("Multiband Compressor Classic"), &[("x1", 1500.0)])).is_empty(), "the Classic one plays it");
}

/// ISSUES #922: a file's rack keeps its processors ready for the file's channels: after a Stop, and
/// for an effect added or changed, the first block played makes nothing anew.
#[test]
fn issue922_a_stop_keeps_the_channels_ready() {
    for channels in [1usize, 6] {
        let slots: Vec<EffectSlot> = ["Reverb", "Loudness Meter", "DeHummer", "Delay Classic", "Hard Limiter"].iter().map(|n| EffectSlot::new(effect_named(n))).collect();
        let mut c = Chain::new(&slots[..2], RATE);
        c.prepare(channels);
        let play = |c: &mut Chain, when: &str| {
            let mut b = vec![vec![0.1f32; 512]; channels];
            c.process(&mut b);
            let ((), n) = crate::alloc_count::count(|| c.process(&mut b));
            assert_eq!(n, 0, "(settled, {when})");
        };
        play(&mut c, "first");
        let checked = |c: &mut Chain, when: &str| {
            // (the dry lines size themselves on the first block after an edit; the processors not)
            let mut b = vec![vec![0.1f32; 512]; channels];
            for p in c.processors() {
                let ((), n) = crate::alloc_count::count(|| p.process(&mut b));
                assert_eq!(n, 0, "{channels} channels, {when}: a processor was not ready");
            }
        };
        c.flush();
        checked(&mut c, "after a Stop");
        c.update(&slots, RATE);
        checked(&mut c, "after effects were added");
        c.update(&slots, 44_100.0);
        checked(&mut c, "at another rate");
    }
}

/// ISSUES #925, #926: a Bit Crusher from before 1.5.0 (a rate in Hz) follows a lane on that rate at
/// once and keeps it at another device rate; a Rate Divide set since is what plays, also once built
/// again; the dialog shows what plays, and moving it leaves one setting.
#[test]
fn issue925_926_an_old_bit_crushers_rate() {
    use crate::plugins::PluginProc;
    let id = "lofi";
    let old = vec![("bits".to_string(), 6.0f32), ("sample_rate".to_string(), 8000.0)];
    let e = |p: &[(String, f32)]| Effect::Plugin { id: id.into(), name: "Bit Crusher".into(), params: p.to_vec(), state: None };
    let divide = |p: &[(String, f32)], rate: f32| PluginProc::new(id, p, None, rate).param("rate_divide").unwrap();
    assert_eq!((divide(&old, 48_000.0), divide(&old, 96_000.0)), (6.0, 12.0), "8 kHz at any device rate");
    // a lane on the old setting
    let mut p = PluginProc::new(id, &old, None, 48_000.0);
    let mut moved = old.clone();
    moved[1].1 = 16_000.0;
    assert!(p.update(&e(&moved)));
    assert_eq!(p.param("rate_divide"), Some(3.0), "heard at once");
    // the dialog
    let shown = |p: &[(String, f32)]| crate::craftfx::saved_value(id, p, "rate_divide", 48_000.0);
    assert_eq!(shown(&old), Some(6.0));
    let mut set = old.clone();
    crate::craftfx::save_value(&mut set, "rate_divide", 2.0);
    assert_eq!(set, [("bits".to_string(), 6.0), ("rate_divide".to_string(), 2.0)]);
    assert_eq!((shown(&set), divide(&set, 48_000.0)), (Some(2.0), 2.0));
    // saved by 1.5.0 to 1.7.0, both in the list: the divide the person set
    let both = [old, vec![("rate_divide".to_string(), 2.0)]].concat();
    assert_eq!((shown(&both), divide(&both, 48_000.0), divide(&both, 96_000.0)), (Some(2.0), 2.0, 2.0));
}
