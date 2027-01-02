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

/// The processor time this thread has used, in its system's own unit: another program that takes
/// the processor meanwhile doesn't count (ISSUES #939).
fn thread_work() -> u64 {
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
        }
        let mut n = 0;
        // SAFETY: the calling thread's own handle, and a number to write to
        let ok = unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut n) };
        assert_ne!(ok, 0);
        n
    }
    #[cfg(not(windows))]
    {
        unsafe extern "C" {
            fn clock_gettime(clock: i32, time: *mut [i64; 2]) -> i32;
        }
        let mut t = [0i64; 2];
        // SAFETY: seconds and nanoseconds, as 64-bit systems lay them out
        let ok = unsafe { clock_gettime(if cfg!(target_os = "macos") { 16 } else { 3 }, &mut t) };
        assert_eq!(ok, 0);
        t[0] as u64 * 1_000_000_000 + t[1] as u64
    }
}

/// The work `p` puts into the next 256 frames.
fn block_work(p: &mut dyn Processor) -> u64 {
    let mut b = sine(300.0, -12.0, 256);
    let t = thread_work();
    p.process(&mut b);
    thread_work() - t
}

/// What a block of the room `e` may take: many times what one of its blocks does take here, and
/// many times less than working its impulse out.
fn most_work(e: &Effect) -> u64 {
    let mut p = e.make(RATE);
    let mut blocks: Vec<u64> = (0..41).map(|_| block_work(p.as_mut())).collect();
    blocks.sort_unstable();
    let steady = blocks[20];
    let t = thread_work();
    drop(e.make(RATE));
    let build = thread_work() - t;
    assert!(build > steady * 4, "(working a room out is no block's work: {build}, {steady})");
    (steady + build) / 2
}

/// ISSUES #911, #939: no room of the Convolution Reverb is worked out by the block that plays: not
/// the first one of a new processor, nor the one after the room changed while it plays.
#[test]
fn issue911_a_room_is_ready_before_it_plays() {
    for kind in 0..5u8 {
        let e = Effect::ConvolutionReverb { kind, mix: 0.5 };
        let most = most_work(&e);
        let new = block_work(e.make(RATE).as_mut());
        let mut p = Effect::ConvolutionReverb { kind: (kind + 1) % 5, mix: 0.5 }.make(RATE);
        play(p.as_mut(), &sine(300.0, -12.0, 4096), 256);
        assert!(!p.update(&e), "another room is not taken in place");
        let mut fresh = e.make(RATE);
        assert!(p.retune_mut(fresh.as_mut()), "it is faded in");
        let changed = (0..24).map(|_| block_work(p.as_mut())).max().unwrap();
        assert!(new < most && changed < most, "room {kind}: a new one's first block {new}, after a change {changed}, at most {most}");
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
    let r = crate::fxcraft::response(&faded, RATE, false).unwrap();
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
    assert_eq!(set, [("bits".to_string(), 6.0), ("rate_divide".to_string(), 2.0)], "one setting, in its place");
    assert_eq!((shown(&set), divide(&set, 48_000.0)), (Some(2.0), 2.0));
    // saved by 1.5.0 to 1.7.0, both in the list: the divide the person set
    let both = [old, vec![("rate_divide".to_string(), 2.0)]].concat();
    assert_eq!((shown(&both), divide(&both, 48_000.0), divide(&both, 96_000.0)), (Some(2.0), 2.0, 2.0));
}

/// Notes for each processor built on this thread whether `engine`'s lock was held meanwhile.
fn watch_lock(engine: &crate::engine::Engine) -> std::rc::Rc<std::cell::RefCell<Vec<(String, bool)>>> {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let (shared, note) = (engine.shared_for_test(), seen.clone());
    crate::dsp::ON_MAKE.with(|m| {
        *m.borrow_mut() = Some(Box::new(move |e: &Effect| {
            note.borrow_mut().push((e.name().to_string(), shared.try_lock().is_err()));
        }));
    });
    seen
}

/// ISSUES #930: a room, a curve or a whole new effect is built while the engine's lock is free,
/// everywhere one changes while it plays: the file's rack, an effect's dialog, and the tracks',
/// clips' and Master's racks (the audio callback gives up on a lock it doesn't get in time and
/// plays silence).
#[test]
fn issue930_nothing_is_built_under_the_engines_lock() {
    use crate::tests_app::Harness;
    let room = |kind| Effect::ConvolutionReverb { kind, mix: 0.5 };
    let curve = |db: f32| Effect::FftFilter { points: vec![(20.0, 0.0), (1000.0, db), (20_000.0, 0.0)] };
    let checked = |seen: &std::rc::Rc<std::cell::RefCell<Vec<(String, bool)>>>, want: usize, when: &str| {
        let got = std::mem::take(&mut *seen.borrow_mut());
        assert!(got.len() >= want, "{when}: built {got:?}");
        assert!(got.iter().all(|g| !g.1), "{when}: built under the lock: {got:?}");
    };
    // the file's rack
    let mut h = Harness::new(false, false);
    h.tone_file(48_000, 2, 5.0);
    h.app.cur_mut().unwrap().rack = vec![EffectSlot::new(room(0)), EffectSlot::new(curve(0.0))];
    let seen = watch_lock(&h.app.engine);
    h.app.play();
    checked(&seen, 2, "Play");
    let rack = |h: &mut Harness, k: usize, e: Effect| h.app.cur_mut().unwrap().rack[k].effect = e;
    rack(&mut h, 0, room(4));
    rack(&mut h, 1, curve(-20.0));
    h.app.sync_engine();
    checked(&seen, 2, "the file's rack changed");
    h.app.cur_mut().unwrap().rack.push(EffectSlot::new(effect_named("Reverb")));
    h.app.sync_engine();
    checked(&seen, 1, "an effect added");
    // (a device at another rate: every chain is made again)
    h.app.engine.lock().reset_chains();
    h.app.sync_engine();
    checked(&seen, 3, "every chain made again");
    // an effect's dialog
    h.app.cur_mut().unwrap().rack.clear();
    h.app.sync_engine();
    for e in [room(1), room(3), curve(-10.0)] {
        h.app.dialog = Some(crate::app::Dialog::Effect { effect: e, preview: false });
        h.frames(2);
        assert!(h.app.engine.lock().preview.is_some(), "(the dialog's effect plays)");
        checked(&seen, 1, "an effect's dialog");
    }
    h.app.dialog = None;
    h.app.stop();
    // the session's racks
    let mut h = Harness::new(true, true);
    let seen = watch_lock(&h.app.engine);
    h.app.play();
    let s = h.app.session.as_mut().unwrap();
    let (t, c) = s.tracks.iter().enumerate().find_map(|(i, t)| (!t.clips.is_empty()).then_some((i, 0))).unwrap();
    s.tracks[t].rack = vec![EffectSlot::new(room(0))];
    s.tracks[t].clips[c].rack = vec![EffectSlot::new(curve(0.0))];
    s.master.rack = vec![EffectSlot::new(room(1))];
    s.touch();
    h.app.refresh_mix(false);
    checked(&seen, 3, "effects added to the session");
    let s = h.app.session.as_mut().unwrap();
    s.tracks[t].rack[0].effect = room(3);
    s.tracks[t].clips[c].rack[0].effect = curve(-12.0);
    s.master.rack[0].effect = room(4);
    s.touch();
    h.app.refresh_mix(false);
    checked(&seen, 3, "and changed");
    h.app.stop();
    crate::dsp::ON_MAKE.with(|m| *m.borrow_mut() = None);
}

/// ISSUES #930: what is built before the lock is what `update` won't take: for every effect, at its
/// own settings and at moved ones, `takes` says what `update` then does.
#[test]
fn issue930_takes_says_what_update_does() {
    let mut all = Effect::all_defaults();
    all.extend(crate::craftfx::list().map(|i| {
        let params = i.params.iter().map(|p| (p.id.to_string(), p.default)).collect();
        Effect::Plugin { id: i.id.into(), name: i.name.into(), params, state: None }
    }));
    for e in all {
        let mut others = vec![e.clone()];
        for (path, _, now, lo, hi) in e.auto_params() {
            for v in [lo + (hi - lo) * 0.3, lo + (hi - lo) * 0.7] {
                let mut o = e.clone();
                if v != now && o.set_auto_param(&path, v) {
                    others.push(o);
                }
            }
        }
        others.truncate(24);
        let mut p = e.make(RATE);
        for o in others {
            let says = p.takes(&o);
            assert_eq!(says, p.update(&o), "{}: {o:?}", e.name());
        }
    }
}

/// ISSUES #927: craft's Convolution Reverb and FFT Filter as rack plug-ins never work a room or a
/// curve out in the block that plays, whichever of their settings moves; the new one is faded in.
#[test]
fn issue927_a_plugins_room_is_built_elsewhere() {
    let e = |set: &[(&str, f32)]| Effect::Plugin {
        id: "craft:convolution_reverb".into(),
        name: "Convolution Reverb".into(),
        params: [("impulse", 1.0f32), ("mix", 100.0), ("room_size", 100.0), ("damping_lf", 10.0), ("damping_hf", 20_000.0)]
            .iter()
            .map(|(k, v)| (k.to_string(), set.iter().find(|s| s.0 == *k).map_or(*v, |s| s.1)))
            .collect(),
        state: None,
    };
    let base = e(&[]);
    let most = most_work(&base);
    let mut p = base.make(RATE);
    let mut heard = vec![block_work(p.as_mut())];
    for set in [&[("room_size", 40.0)][..], &[("damping_hf", 3000.0)], &[("damping_lf", 300.0)], &[("impulse", 3.0)]] {
        let new = e(set);
        assert!(!p.update(&new), "{set:?}: not in place");
        heard.extend((0..3).map(|_| block_work(p.as_mut())));
        assert!(p.retune_mut(new.make(RATE).as_mut()), "{set:?}: faded in");
        heard.extend((0..12).map(|_| block_work(p.as_mut())));
    }
    assert!(p.update(&e(&[("impulse", 3.0), ("mix", 50.0)])), "the mix is set in place");
    let worst = heard.into_iter().max().unwrap();
    assert!(worst < most, "a room was worked out in a block: {worst}, at most {most}");
    // the last room is the one heard
    let (src, silence) = (sine(300.0, -12.0, 48_000), vec![vec![0.0; 48_000]; 2]);
    let tail = |p: &mut dyn Processor| {
        play(p, &src, 256);
        rms_db(&play(p, &silence, 256)[0][24_000..])
    };
    let (got, want) = (tail(p.as_mut()), tail(e(&[("impulse", 3.0), ("mix", 50.0)]).make(RATE).as_mut()));
    assert!((got - want).abs() < 1.5, "the new room's tail: {got} dB, {want} dB from a fresh one");
    // a file of more channels: the others wait for the two it plays
    let mut six = base.make(RATE);
    six.prepare(6);
    let lat = six.latency();
    let mut b = vec![vec![0.0f32; 4096]; 6];
    b.iter_mut().for_each(|c| c[0] = 0.5);
    let out = play(six.as_mut(), &b, 512);
    assert!(lat > 0 && out[5][lat] == 0.5 && out[2].iter().filter(|v| **v != 0.0).count() == 1, "in step, {lat} frames late");
}

/// ISSUES #929, #955: a Rate Divide turned on an old session's Bit Crusher is that divide at every
/// device rate, whatever rate the dialog had, and leaves every setting in its place, so the slot's
/// lanes (which name them by place) go on moving their own: the old rate's lane in Hz and those on
/// the settings after it.
#[test]
fn issue929_955_a_rate_divide_is_kept_and_leaves_the_lanes_alone() {
    let slot = |params: &[(String, f32)]| Effect::Plugin { id: "lofi".into(), name: "Bit Crusher".into(), params: params.to_vec(), state: None };
    let old = [("bits", 6.0f32), ("sample_rate", 8000.0), ("noise", 30.0), ("mix", 100.0)].map(|(k, v)| (k.to_string(), v)).to_vec();
    let plays = |e: &Effect, rate: f32| {
        let p = e.make(rate);
        let p = p.as_any().downcast_ref::<crate::plugins::PluginProc>().unwrap();
        (p.param("rate_divide").unwrap(), p.param("mix").unwrap())
    };
    for d in 1..=50 {
        let mut p = old.clone();
        crate::craftfx::save_value(&mut p, "rate_divide", d as f32);
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            assert_eq!(crate::craftfx::saved_value("lofi", &p, "rate_divide", rate), Some(d as f32), "shown at {rate}");
            assert_eq!(plays(&slot(&p), rate).0, d as f32, "played at {rate}");
        }
    }
    let mut set = old.clone();
    crate::craftfx::save_value(&mut set, "rate_divide", 2.0);
    let places = |p: &[(String, f32)]| p.iter().map(|p| p.0.clone()).collect::<Vec<_>>();
    assert_eq!(places(&set), ["bits", "rate_divide", "noise", "mix"]);
    let mut e = slot(&set);
    assert!(e.set_auto_param("p.3", 40.0));
    assert_eq!(plays(&e, 44_100.0), (2.0, 40.0), "the lane after it moves its own setting");
    assert!(e.set_auto_param("p.1", 7.0));
    assert_eq!(plays(&e, 48_000.0).0, 7.0, "one made since, a divide");
    // both lanes while it plays, at a device rate that is not the session's
    let (mut s, data) = lane_session(&slot(&set), "p.1", &[(0.0, 8000.0), (0.5, 8000.0), (0.501, 24_000.0)]);
    s.tracks[0].auto.params[0].label = "Bit Crusher: sample_rate".into();
    let i = s.tracks[0].auto.param_mut("fx.0.p.3", "mix", "Bit Crusher", 0.0, 100.0);
    s.tracks[0].auto.params[i].env = vec![(0.0, 25.0)];
    let mut l = LiveLane::new(&s, &data);
    let now = |l: &mut LiveLane| {
        let c = &mut l.cache.chains[0].1;
        let p = c.processors().next().unwrap().as_any().downcast_ref::<crate::plugins::PluginProc>().unwrap();
        (p.param("rate_divide").unwrap(), p.param("mix").unwrap())
    };
    for _ in 0..20 {
        assert!(l.block().1 == 0 || l.at < 10);
    }
    assert_eq!(now(&mut l), (6.0, 25.0));
    for _ in 0..60 {
        assert_eq!(l.block().1, 0, "nothing allocated");
    }
    assert_eq!(now(&mut l), (2.0, 25.0));
}

/// ISSUES #931: a ceiling or limit moving below craft's lowest, up or down, never makes quiet sound
/// louder on the way: the gain in and the gain out take each other back at every frame.
#[test]
fn issue931_a_lowered_limit_bursts_nowhere() {
    for (name, path, from, to) in [("Hard Limiter", "ceiling_db", -24.0, -60.0), ("Hard Limiter", "ceiling_db", -10.0, -45.0), ("Dynamics", "limit_db", -30.0, -50.0), ("Dynamics Processing", "ceiling_db", -30.0, -50.0)] {
        // (nothing else of the effect at work: gate and expander far below, the ratio 1)
        let set = |lim: f32| with(&effect_named(name), &[(path, lim), ("gate_db", -80.0), ("ratio", 1.0)].iter().copied().filter(|(p, _)| *p == path || name != "Hard Limiter").collect::<Vec<_>>());
        for block in [64usize, 480] {
            let mut p = set(from).make(RATE);
            let src = |n| sine(1000.0, -66.0, n);
            play(p.as_mut(), &src(48_000), block);
            let steady = peak(&play(p.as_mut(), &src(4800), block));
            // there and back at once, then in steps, as a lane gives them
            let mut asked = vec![to, from];
            asked.extend((1..=20).map(|k| from + (to - from) * k as f32 / 20.0));
            asked.push(from);
            let mut last = vec![];
            for (k, lim) in asked.iter().enumerate() {
                assert!(p.update(&set(*lim)), "taken in place");
                let n = if (2..22).contains(&k) { block } else { 4800 };
                last = play(p.as_mut(), &src(n), block);
                let most = crate::audio::db(peak(&last) / steady);
                assert!(most < 0.6, "{name} to {lim} dB in {block}s: {most:.1} dB louder on the way");
            }
            let end = crate::audio::db(peak(&[last[0][2400..].to_vec()]) / steady);
            assert!(end.abs() < 0.1, "{name}: back where it was ({end:.2} dB)");
        }
    }
}

/// ISSUES #932: a lane that leaves a value and is back at it before the builder has answered stays
/// on it: the answer for the value in between is not taken.
#[test]
fn issue932_a_late_curve_is_not_taken_back() {
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let curve = |db: f32| Effect::FftFilter { points: vec![(20.0, 0.0), (1000.0, db), (20_000.0, 0.0)] };
    let slot = EffectSlot::new(curve(0.0));
    let mut c = Chain::new(std::slice::from_ref(&slot), RATE);
    let lane = |c: &mut Chain, db: f32| match c.automate(slot.uid, &curve(db), "points.1.1", db) {
        Some(false) => c.request_rebuild(slot.uid, &curve(db), RATE),
        got => got == Some(true),
    };
    crate::dsp::hold_builder(true);
    assert!(lane(&mut c, -30.0), "asked for");
    assert!(lane(&mut c, 0.0), "back in place");
    crate::dsp::hold_builder(false);
    let mut answers = 0;
    for _ in 0..500 {
        crate::dsp::take_built_for(slot.uid, |tag, e, p| {
            answers += usize::from(tag.uid == slot.uid);
            let _ = c.take_built(tag, e, p);
        });
        if answers > 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(answers > 0, "(the builder answered)");
    c.process(&mut sine(1000.0, -6.0, 24_000));
    let mut b = sine(1000.0, -6.0, 24_000);
    c.process(&mut b);
    let got = rms_db(&b[0]) + 9.01;
    assert!(got.abs() < 0.5, "the lane's 0 dB is heard: {got:.1} dB");
}

/// ISSUES #933: a new room not faded in yet is the one an effect made again for more channels plays.
#[test]
fn issue933_more_channels_keep_the_newest_room() {
    let room = |kind| Effect::ConvolutionReverb { kind, mix: 0.5 };
    let craft = |e: &Effect| crate::fxcraft::CraftFx::new(e, RATE).unwrap();
    for changes in [&[3u8][..], &[1, 2, 4]] {
        let mut c = craft(&room(0));
        for k in changes {
            assert!(c.retune_mut(&mut craft(&room(*k))));
        }
        c.prepare(6);
        let last = craft(&room(*changes.last().unwrap()));
        assert_eq!(c.param("impulse"), last.param("impulse"), "after {changes:?}");
    }
}

/// ISSUES #934: what was set while nothing played is what the next Play starts with, whole, in the
/// file's rack and in the session's.
#[test]
fn issue934_play_starts_with_what_was_set() {
    let curve = |db: f32| Effect::FftFilter { points: vec![(20.0, 0.0), (1000.0, db), (20_000.0, 0.0)] };
    let first = |s: &mut crate::engine::Shared| {
        s.playing = true;
        (0..12)
            .flat_map(|_| {
                s.render(512);
                s.scratch[0].clone()
            })
            .collect::<Vec<f32>>()
    };
    let shared = |slots: &[EffectSlot]| {
        let mut s = crate::engine::Shared::new();
        s.out_rate = 48_000;
        let d = crate::dsp::gen_tone(48_000, 2, 2.0, 1000.0, crate::dsp::Wave::Sine, -6.0);
        s.end = 2.0;
        s.source = crate::engine::Source::File(std::sync::Arc::new(d));
        s.set_rack(slots, 0.0, 0.0, 1.0, true);
        s
    };
    let slot = EffectSlot::new(curve(0.0));
    let at = |db: f32| [EffectSlot { effect: curve(db), ..slot.clone() }];
    let mut s = shared(&at(0.0));
    for db in [-5.0, -15.0, -30.0] {
        s.set_rack(&at(db), 0.0, 0.0, 1.0, true);
    }
    assert_eq!(first(&mut s), first(&mut shared(&at(-30.0))), "the file's rack");
    // the session's
    let data = std::sync::Arc::new(crate::dsp::gen_tone(48_000, 2, 2.0, 1000.0, crate::dsp::Wave::Sine, -6.0));
    let mix = |db: f32| {
        let mut s = crate::session::Session::new("s", 48_000, 1);
        s.tracks[0].clips.push(crate::session::Clip::new(77, 1, "c".into(), 0.0, 2.0));
        s.tracks[0].rack = at(db).to_vec();
        crate::engine::Source::Mix(std::sync::Arc::new(s.snapshot(&|_| Some(data.clone()))))
    };
    let shared = |edits: &[f32]| {
        let mut s = crate::engine::Shared::new();
        (s.out_rate, s.end) = (48_000, 2.0);
        for db in edits {
            s.source = mix(*db);
            s.sync_mix_chains();
        }
        s
    };
    assert_eq!(first(&mut shared(&[0.0, -5.0, -30.0])), first(&mut shared(&[-30.0])), "the session's");
}

/// ISSUES #935: a lane back at 50 Hz after a while elsewhere starts craft's notches empty: over
/// silence nothing of the hum they last heard is left.
#[test]
fn issue935_no_old_hum_rings_out() {
    let hum = |freq: f32| Effect::DeHum { freq, harmonics: 1, q: 30.0 };
    let mut p = hum(50.0).make(RATE);
    play(p.as_mut(), &sine(50.0, -3.0, 48_000), 512);
    assert!(p.update(&hum(100.0)));
    play(p.as_mut(), &vec![vec![0.0; 96_000]; 2], 512);
    let (e, mut b) = (hum(50.0), vec![vec![0.0f32; 512]; 2]);
    let ((), n) = crate::alloc_count::count(|| {
        assert!(p.update(&e));
        p.process(&mut b);
    });
    assert_eq!(n, 0, "nothing allocated");
    let out = play(p.as_mut(), &vec![vec![0.0; 24_000]; 2], 512);
    let left = crate::audio::db(peak(&out).max(peak(&b)));
    assert!(left < -90.0, "{left:.1} dB of old hum");
}

/// The lines (paths) one frame of `draw` paints.
fn lines(draw: impl FnMut(&mut egui::Ui)) -> Vec<Vec<egui::Pos2>> {
    let mut draw = draw;
    let ctx = egui::Context::default();
    let mut out = vec![];
    for _ in 0..2 {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), ..Default::default() };
        let mut o = ctx.run_ui(raw, |ui| draw(ui));
        o.textures_delta.clear();
        out = o.shapes;
    }
    let mut stack: Vec<egui::Shape> = out.into_iter().map(|c| c.shape).collect();
    let mut found = vec![];
    while let Some(s) = stack.pop() {
        match s {
            egui::Shape::Vec(v) => stack.extend(v),
            egui::Shape::Path(p) => found.push(p.points),
            _ => {}
        }
    }
    found
}

/// ISSUES #928: the DeEsser's graph goes down to its own Max Reduction.
#[test]
fn issue928_the_deessers_graph_follows_max_reduction() {
    let deep = |db: f32| {
        let mut e = with(&effect_named("DeEsser"), &[("reduction", db)]);
        // (the curve: the line of the most points)
        let curve = lines(|ui| { e.ui(ui, RATE); }).into_iter().max_by_key(|p| p.len()).unwrap();
        let ys = curve.iter().map(|p| p.y);
        ys.clone().fold(f32::MIN, f32::max) - ys.fold(f32::MAX, f32::min)
    };
    let (six, twelve, all) = (deep(6.0), deep(12.0), deep(24.0));
    assert!(six > 1.0 && (twelve / six - 2.0).abs() < 0.1 && (all / six - 4.0).abs() < 0.2, "{six} {twelve} {all}");
}

/// ISSUES #949: a Track EQ craft's equalizer has no place for (two low shelves) shows its curve in
/// the track's header too, as it plays.
#[test]
fn issue949_the_small_equalizer_draws_every_curve() {
    let band = |kind, freq| crate::dsp::EqBand { kind, freq, gain_db: 9.0, q: 0.7, on: true };
    for bands in [vec![band(FilterKind::LowShelf, 100.0)], vec![band(FilterKind::LowShelf, 100.0), band(FilterKind::LowShelf, 400.0)]] {
        let r = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(200.0, 40.0));
        let drawn = lines(|ui| crate::ui_multi::mini_eq(ui.painter(), r, &bands, 0.0, true, RATE));
        let curve = drawn.iter().find(|l| l.len() > 100).unwrap_or_else(|| panic!("no curve for {} shelves", bands.len()));
        assert!(curve[0].y < curve[curve.len() - 1].y - 5.0, "raised in the lows");
    }
}

/// The settings craft's rack plug-in `id` starts with, `set` changed.
pub(crate) fn rack_plugin(id: &str, set: &[(&str, f32)]) -> Effect {
    let info = crate::craftfx::info(id).expect("one of craft's");
    let of = |p: &soundcraft_dsp::ParamInfo| set.iter().find(|s| s.0 == p.id).map_or(p.default, |s| s.1);
    Effect::Plugin { id: id.into(), name: info.name.into(), params: info.params.iter().map(|p| (p.id.to_string(), of(p))).collect(), state: None }
}

/// The automation path of `e`'s setting `name`.
fn path_of(e: &Effect, name: &str) -> String {
    e.auto_params().into_iter().find(|p| p.0 == name || p.1 == name).unwrap_or_else(|| panic!("{name}")).0
}

/// One track playing 4 s of a 1 kHz sine at -6 dB through `e`, a lane on its setting `path`: the
/// session, and the audio of its clip.
fn lane_session(e: &Effect, path: &str, lane: &[(f64, f32)]) -> (crate::session::Session, std::sync::Arc<crate::audio::AudioData>) {
    let data = std::sync::Arc::new(crate::dsp::gen_tone(48_000, 2, 4.0, 1000.0, crate::dsp::Wave::Sine, -6.0));
    let mut s = crate::session::Session::new("lane", 48_000, 1);
    s.tracks[0].clips.push(crate::session::Clip::test(1, 1, 0.0, 4.0));
    s.tracks[0].rack = vec![EffectSlot::new(e.clone())];
    let (lo, hi) = lane.iter().fold((f32::MAX, f32::MIN), |m, k| (m.0.min(k.1), m.1.max(k.1)));
    let i = s.tracks[0].auto.param_mut(&format!("fx.0.{path}"), path, e.name(), lo, hi);
    s.tracks[0].auto.params[i].env = lane.to_vec();
    (s, data)
}

/// The live path's blocks, as the audio callback plays them.
struct LiveLane {
    mix: crate::session::Mix,
    cache: crate::session::ChainCache,
    at: usize,
    out: Vec<Vec<f32>>,
    tmp: Vec<Vec<f32>>,
    peaks: Vec<[f32; 2]>,
}

impl LiveLane {
    const BLOCK: usize = 512;

    fn new(s: &crate::session::Session, data: &std::sync::Arc<crate::audio::AudioData>) -> Self {
        crate::dsp::start_effect_builder();
        crate::dsp::use_own_builder();
        let mix = s.snapshot(&|_| Some(data.clone()));
        let cache = crate::session::ChainCache::live_synced(&mix, RATE);
        LiveLane { mix, cache, at: 0, out: vec![], tmp: vec![], peaks: vec![] }
    }

    /// The next block: its level (a full sine's peak in dB) and the allocations made in it.
    fn block(&mut self) -> (f32, usize) {
        let t = (self.at * Self::BLOCK) as f64 / f64::from(RATE);
        self.at += 1;
        let ((), n) = crate::alloc_count::count(|| crate::session::render_mix(&self.mix, &mut self.cache, RATE, t, Self::BLOCK, &mut self.out, &mut self.tmp, &mut self.peaks));
        (rms_db(&self.out[0]) + 3.01, n)
    }

    /// The value the chain plays setting `path` with now.
    fn plays(&self, path: &str) -> f32 {
        let e = self.cache.chains[0].1.playing_effects().next().expect("the slot").clone();
        *e.clone().num_mut(path).expect("a number")
    }
}

/// The settings built off the audio thread, whoever holds them: the FFT Filter's curve at 1 kHz
/// and the Convolution Reverb's room, as Effects menu effects and as rack plug-ins (the name of the
/// setting, and the values a lane takes it between).
fn slow_settings() -> Vec<(Effect, &'static str, f32, f32)> {
    vec![
        (Effect::FftFilter { points: vec![(20.0, 0.0), (1000.0, 0.0), (20_000.0, 0.0)] }, "points.1.1", 0.0, -30.0),
        (rack_plugin("craft:fft_filter", &[("p4_freq", 1000.0)]), "p4_gain", 0.0, -30.0),
        (rack_plugin("craft:convolution_reverb", &[("mix", 100.0)]), "room_size", 100.0, 20.0),
    ]
}

/// ISSUES #951: a lane on a slow setting of craft's rack plug-ins, in the live path (`render_mix`):
/// nothing is allocated on the audio thread, one build is out at a time, and the setting follows
/// the lane while it moves.
#[test]
fn issue951_a_moving_lane_on_a_plugins_slow_setting() {
    for (e, name, from, to) in slow_settings() {
        let path = path_of(&e, name);
        let (s, data) = lane_session(&e, &path, &[(0.0, from), (2.0, to)]);
        let mut l = LiveLane::new(&s, &data);
        let (mut seen, mut levels, mut asked) = (vec![], vec![], crate::dsp::builder_counts().0);
        for k in 0..187 {
            let (level, n) = l.block();
            assert!(k < 20 || n == 0, "{} {name}: block {k}: {n} allocations on the audio thread", e.name());
            levels.push(level);
            let v = l.plays(&path);
            if seen.last() != Some(&v) {
                seen.push(v);
            }
            let sent = crate::dsp::builder_counts().0;
            assert!(sent <= asked + 1, "one build asked for in a block");
            asked = sent;
            // (the builder works while the device plays)
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert!(seen.len() > 5, "{} {name}: the setting follows the lane: {seen:?}", e.name());
        let half = (seen[seen.len() / 2] - from) / (to - from);
        assert!((0.1..0.9).contains(&half), "{} {name}: on its way, not only at the end: {seen:?}", e.name());
        if name != "room_size" {
            let mid = levels[90..100].iter().sum::<f32>() / 10.0 + 6.0;
            assert!(mid < -6.0 && mid > -24.0, "{} {name}: heard on its way: {mid:.1} dB", e.name());
        }
    }
}

/// ISSUES #953: a lane swinging to and fro faster than the builder answers: nothing is allocated
/// on the audio thread, no builds pile up, no value the lane has left is played, and the one it
/// ends on is.
#[test]
fn issue953_fast_swings_while_a_build_is_out() {
    for (e, name, from, to) in slow_settings() {
        let path = path_of(&e, name);
        let at = |k: usize| k as f64 * LiveLane::BLOCK as f64 / f64::from(RATE);
        // out for two blocks and back for two, five times over, then on to a value of its own
        let end = from + (to - from) * 0.6;
        let mut lane = vec![(0.0, from)];
        for swing in 0..5 {
            let k = 30 + swing * 4;
            lane.extend([(at(k) - 1e-6, from), (at(k), to), (at(k + 2) - 1e-6, to), (at(k + 2), from)]);
        }
        lane.extend([(at(60) - 1e-6, from), (at(60), end)]);
        let (s, data) = lane_session(&e, &path, &lane);
        let mut l = LiveLane::new(&s, &data);
        // (held from the start: a lane runs ahead of the sound by the effect's latency)
        crate::dsp::LOST_AFTER_TEST.with(|c| c.set(Some(std::time::Duration::from_secs(60))));
        crate::dsp::hold_builder(true);
        let before = crate::dsp::builder_counts().0;
        for k in 0..80 {
            let (_, n) = l.block();
            assert!(k < 10 || n == 0, "{} {name}: block {k}: {n} allocations on the audio thread", e.name());
        }
        assert_eq!(crate::dsp::builder_counts().0 - before, 1, "{} {name}: one build out, not one a swing", e.name());
        assert_eq!(l.plays(&path), from, "(none has come)");
        crate::dsp::hold_builder(false);
        let mut last = 0.0;
        for _ in 80..230 {
            last = l.block().0;
            let v = l.plays(&path);
            assert!(v == from || (v - end).abs() < 0.01, "{} {name}: {v}, a value the lane had left, is played", e.name());
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        crate::dsp::LOST_AFTER_TEST.with(|c| c.set(None));
        assert!((l.plays(&path) - end).abs() < 0.01, "{} {name}: the lane's last value", e.name());
        if name != "room_size" {
            assert!((last + 6.0 - end).abs() < 1.0, "{} {name}: and it is heard: {:.1} dB for {end}", e.name(), last + 6.0);
        }
    }
}

/// ISSUES #952: an export takes each value of a lane on a slow setting at its own block: worked out
/// there, never built anew and faded in (late, with the values in between left out).
#[test]
fn issue952_an_export_follows_a_plugins_lane() {
    for (e, name, from, to) in slow_settings() {
        let path = path_of(&e, name);
        let (s, data) = lane_session(&e, &path, &[(0.5, from), (2.5, to)]);
        let mix = s.snapshot(&|_| Some(data.clone()));
        crate::dsp::MAKES.with(|c| c.set(0));
        let out = crate::session::mixdown(&mix, 48_000, 0.0, 4.0);
        assert_eq!(crate::dsp::MAKES.with(|c| c.get()), 1, "{} {name}: made once, for the render", e.name());
        if name == "room_size" {
            continue;
        }
        for t in [0.3f64, 1.0, 1.5, 2.0, 3.0] {
            let i = (t * 48_000.0) as usize;
            let got = rms_db(&out.ch[0][i - 480..i + 480]) + 9.01;
            let want = from + (to - from) * ((t - 0.5) / 2.0).clamp(0.0, 1.0) as f32;
            assert!((got - want).abs() < 1.5, "{} {name} at {t} s: {got:.1} dB, the lane is at {want:.1}", e.name());
        }
    }
}

/// ISSUES #954: a fader moved while a lane has moved a slow setting asks for no processor and
/// leaves the setting where the lane has it, also while the value is still on its way.
#[test]
fn issue954_a_fader_builds_nothing_while_a_lane_moves() {
    use crate::tests_app::Harness;
    for (e, name, from, to) in slow_settings() {
        let path = path_of(&e, name);
        let (lane, data) = lane_session(&e, &path, &[(0.0, from), (1.0, to)]);
        crate::dsp::start_effect_builder();
        crate::dsp::use_own_builder();
        let mut h = Harness::new(true, true);
        let (file, clip) = {
            let c = &h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| &t.clips).next().expect("(a clip)").clone();
            (c.file_id, c.id)
        };
        h.app.file_mut(file).unwrap().data = data;
        let s = h.app.session.as_mut().unwrap();
        s.tracks = lane.tracks;
        s.tracks[0].clips = vec![crate::session::Clip::new(clip, file, "tone".into(), 0.0, 4.0)];
        s.touch();
        h.app.play();
        let seen = watch_lock(&h.app.engine);
        for held in [false, true] {
            crate::dsp::hold_builder(held);
            for _ in 0..30 {
                h.app.engine.lock().render(512);
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let plays = |h: &Harness| h.app.engine.with_cache(|c| c.chains[0].1.playing_effects().next().unwrap().clone().num_mut(&path).copied());
            let was = plays(&h);
            assert!(was != Some(from), "{} {name}: (the lane has moved it)", e.name());
            seen.borrow_mut().clear();
            let s = h.app.session.as_mut().unwrap();
            s.tracks[0].volume_db -= 1.0;
            s.touch();
            h.app.refresh_mix(false);
            assert!(seen.borrow().is_empty(), "{} {name}: built for a fader (held {held}): {:?}", e.name(), seen.borrow());
            assert_eq!(plays(&h), was, "{} {name}: the lane's value stays", e.name());
        }
        crate::dsp::hold_builder(false);
        h.app.stop();
        crate::dsp::ON_MAKE.with(|m| *m.borrow_mut() = None);
    }
}

/// ISSUES #966: a value a lane left again before it could be asked for is never played: not when
/// another lane of its slot moves later, nor when the rack is changed.
#[test]
fn issue966_a_refused_value_is_not_sent_later() {
    let e = rack_plugin("craft:convolution_reverb", &[("mix", 100.0), ("room_size", 100.0)]);
    let (room, wet) = (path_of(&e, "room_size"), path_of(&e, "mix"));
    let at = |k: usize| k as f64 * LiveLane::BLOCK as f64 / f64::from(RATE);
    // 100, 20 (asked for), 100 (in place), 20 (refused: that build is still out), 100 from there on
    let mut lane = vec![(0.0, 100.0)];
    for k in [30, 34] {
        lane.extend([(at(k) - 1e-6, 100.0), (at(k), 20.0), (at(k + 2) - 1e-6, 20.0), (at(k + 2), 100.0)]);
    }
    for (what, second_lane) in [("another lane", true), ("a change of the rack", false)] {
        let (mut s, data) = lane_session(&e, &room, &lane);
        if second_lane {
            let i = s.tracks[0].auto.param_mut(&format!("fx.0.{wet}"), "mix", e.name(), 0.0, 100.0);
            s.tracks[0].auto.params[i].env = vec![(0.0, 100.0), (at(80) - 1e-6, 100.0), (at(80), 60.0)];
        }
        let mut l = LiveLane::new(&s, &data);
        crate::dsp::LOST_AFTER_TEST.with(|c| c.set(Some(std::time::Duration::from_secs(60))));
        crate::dsp::hold_builder(true);
        let before = crate::dsp::builder_counts().0;
        for k in 0..60 {
            let (_, n) = l.block();
            assert!(k < 10 || n == 0, "{what}: block {k}: {n} allocations on the audio thread");
        }
        assert_eq!(crate::dsp::builder_counts().0 - before, 1, "{what}: (asked for once, then refused)");
        crate::dsp::hold_builder(false);
        std::thread::sleep(std::time::Duration::from_millis(60));
        if !second_lane {
            s.tracks[0].rack.push(EffectSlot::new(Effect::Amplify { gain_db: 0.0 }));
            l.mix = s.snapshot(&|_| Some(data.clone()));
            assert!(l.cache.sync(&l.mix, RATE));
        }
        for k in 60..180 {
            l.block();
            assert_eq!(l.plays(&room), 100.0, "{what}: block {k} plays a room the lane has left");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        crate::dsp::LOST_AFTER_TEST.with(|c| c.set(None));
        assert_eq!(crate::dsp::builder_counts().0 - before, 1, "{what}: no build for it either");
        assert_eq!(l.plays(&wet), if second_lane { 60.0 } else { 100.0 }, "{what}: the other setting moved");
    }
}

/// ISSUES #967: a lane drawn for an old Bit Crusher's rate in Hz sounds the same, to the bit, after
/// a Rate Divide took the setting's place, down to 0 Hz and at any device rate; a lane drawn since
/// is one of divides, as is one that had no keyframes when the setting changed.
#[test]
fn issue967_an_old_rates_lane_stays_in_hz() {
    let old = [("bits", 6.0f32), ("sample_rate", 8000.0), ("mix", 100.0)].map(|(k, v)| (k.to_string(), v)).to_vec();
    let slot = |params: &[(String, f32)]| Effect::Plugin { id: "lofi".into(), name: "Bit Crusher".into(), params: params.to_vec(), state: None };
    let mut set = old.clone();
    crate::craftfx::save_value(&mut set, "rate_divide", 2.0);
    let session = |params: &[(String, f32)], label: &str, lane: &[(f64, f32)]| {
        let (mut s, data) = lane_session(&slot(params), "p.1", lane);
        s.tracks[0].auto.params[0].label = format!("Bit Crusher: {label}");
        (s, data)
    };
    let export = |params: &[(String, f32)], label: &str, lane: &[(f64, f32)], rate: u32| {
        let (s, data) = session(params, label, lane);
        crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), rate, 0.0, 3.0).ch
    };
    for lane in [vec![(0.2, 8000.0), (2.0, 0.0)], vec![(0.0, 0.0), (2.0, 40.0)]] {
        for rate in [44_100, 48_000, 96_000] {
            let was = export(&old, "sample_rate", &lane, rate);
            assert!(was == export(&set, "sample_rate", &lane, rate), "{lane:?} at {rate}: the lane sounds as before");
            assert!(was != export(&set, "rate_divide", &lane, rate), "(the two units differ)");
        }
    }
    // what plays, block by block
    let divide = |l: &mut LiveLane| {
        let p = l.cache.chains[0].1.processors().next().unwrap().as_any().downcast_ref::<crate::plugins::PluginProc>().unwrap();
        p.param("rate_divide").unwrap()
    };
    for (label, lane, want) in [("sample_rate", [(0.0, 8000.0), (0.5, 0.0)], 50.0), ("rate_divide", [(0.0, 20.0), (0.5, 7.0)], 7.0)] {
        let (s, data) = session(&set, label, &lane);
        let mut l = LiveLane::new(&s, &data);
        for k in 0..60 {
            let (_, n) = l.block();
            assert!(k < 10 || n == 0, "{label}: nothing allocated");
        }
        assert_eq!(divide(&mut l), want, "{label}: the lane's last value");
    }
    // switched off, the setting itself plays
    let (mut s, data) = session(&set, "sample_rate", &[(0.0, 8000.0), (0.5, 0.0)]);
    s.tracks[0].io.automation = 0;
    let mut l = LiveLane::new(&s, &data);
    l.block();
    assert_eq!(divide(&mut l), 2.0, "with the automation off");
    // the dialog's change, with a lane shown but not drawn yet and one drawn; and Undo
    for drawn in [false, true] {
        let mut h = crate::tests_app::Harness::new(true, true);
        let t = &mut h.app.session.as_mut().unwrap().tracks[0];
        t.rack = vec![EffectSlot::new(slot(&old))];
        let (_, label, _, lo, hi) = t.rack[0].effect.auto_params()[1].clone();
        let i = t.auto.param_mut("fx.0.p.1", &format!("Bit Crusher: {label}"), "Bit Crusher", lo, hi);
        if drawn {
            t.auto.params[i].env = vec![(0.0, 8000.0), (1.0, 0.0)];
        }
        h.app.session_push("Before");
        let lane = |h: &crate::tests_app::Harness| {
            let p = &h.app.session.as_ref().unwrap().tracks[0].auto.params[i];
            let look = h.app.session.as_ref().unwrap().tracks[0].lane_look(p);
            (look.label, look.min, look.max, p.env.clone())
        };
        let before = lane(&h);
        let mut slots = h.app.session.as_ref().unwrap().tracks[0].rack.clone();
        let Effect::Plugin { params, .. } = &mut slots[0].effect else { unreachable!() };
        crate::craftfx::save_value(params, "rate_divide", 2.0);
        h.app.rack_set(crate::rack::RackTarget::Track(0), slots, Some("Rate Divide"));
        if drawn {
            assert_eq!(lane(&h), before, "a lane with keyframes stays as it is");
        } else {
            assert_eq!(lane(&h), ("Bit Crusher: rate_divide".to_string(), 1.0, 50.0, vec![]), "an empty one is of divides now");
        }
        h.app.undo();
        assert_eq!(lane(&h), before, "drawn {drawn}: Undo puts it back");
        assert_eq!(h.app.session.as_ref().unwrap().tracks[0].rack[0].effect, slot(&old));
    }
}

/// ISSUES #973: two lanes on slow settings of one effect both follow while they move, in the live
/// path: neither waits for the other to stand still, and nothing is allocated.
#[test]
fn issue973_two_slow_lanes_of_one_effect_both_follow() {
    let points = vec![(20.0, 0.0), (200.0, 0.0), (1000.0, 0.0), (20_000.0, 0.0)];
    for (e, names) in [
        (Effect::FftFilter { points }, ["points.1.1", "points.2.1"]),
        (rack_plugin("craft:fft_filter", &[("p3_freq", 200.0), ("p4_freq", 1000.0)]), ["p3_gain", "p4_gain"]),
    ] {
        let paths = names.map(|n| path_of(&e, n));
        let (mut s, data) = lane_session(&e, &paths[0], &[(0.0, 0.0), (2.0, -20.0)]);
        let i = s.tracks[0].auto.param_mut(&format!("fx.0.{}", paths[1]), names[1], e.name(), -30.0, 0.0);
        s.tracks[0].auto.params[i].env = vec![(0.0, 0.0), (2.0, -30.0)];
        let mut l = LiveLane::new(&s, &data);
        let mut seen = [vec![], vec![]];
        for k in 0..187 {
            let (_, n) = l.block();
            assert!(k < 20 || n == 0, "{}: block {k}: {n} allocations on the audio thread", e.name());
            for (seen, path) in seen.iter_mut().zip(&paths) {
                let v = l.plays(path);
                if seen.last() != Some(&v) {
                    seen.push(v);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        for ((seen, name), end) in seen.iter().zip(names).zip([-20.0, -30.0]) {
            assert!(seen.len() > 5, "{} {name}: it follows its lane: {seen:?}", e.name());
            let half = seen[seen.len() / 2] / end;
            assert!((0.1..0.9).contains(&half), "{} {name}: on its way, not only at the end: {seen:?}", e.name());
        }
        // both at the end when the lanes stand still
        for _ in 0..40 {
            l.block();
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert!((l.plays(&paths[0]) + 20.0).abs() < 0.01 && (l.plays(&paths[1]) + 30.0).abs() < 0.01, "{}: the lanes' last values", e.name());
    }
}

/// A Bit Crusher from before 1.7.0 whose rate in Hz was changed to a Rate Divide since, in the
/// first rack of a session with a lane on it named for the rate in Hz.
fn old_rate_session(lane: &[(f64, f32)]) -> crate::session::Session {
    let mut set = [("bits", 6.0f32), ("sample_rate", 8000.0), ("mix", 100.0)].map(|(k, v)| (k.to_string(), v)).to_vec();
    crate::craftfx::save_value(&mut set, "rate_divide", 2.0);
    let e = Effect::Plugin { id: "lofi".into(), name: "Bit Crusher".into(), params: set, state: None };
    let (mut s, _) = lane_session(&e, "p.1", lane);
    s.tracks[0].clips.clear();
    let p = &mut s.tracks[0].auto.params[0];
    (p.label, p.min, p.max, p.shown) = ("Bit Crusher: sample_rate".into(), 0.0, 48_000.0, true);
    s
}

/// The name, range (as they are shown) and values of the first lane of the first track of `s`.
fn first_lane(s: &crate::session::Session) -> (String, f32, f32, Vec<f32>) {
    let p = &s.tracks[0].auto.params[0];
    let look = s.tracks[0].lane_look(p);
    (look.label, look.min, look.max, p.env.iter().map(|k| k.1).collect())
}

/// ISSUES #974: a lane drawn for an old Bit Crusher's rate in Hz is one of Rate Divides as soon as it
/// is drawn anew, whichever way: by the assistant, or with its keyframes cleared (and Undo puts
/// them back in Hz); and one 1.7.3 drew divides on is read as divides, never one in Hz.
#[test]
fn issue974_an_old_rates_lane_drawn_anew_is_one_of_divides() {
    use crate::tests_app::Harness;
    let hz = [(0.0, 8000.0), (1.0, 4000.0)];
    let was = first_lane(&old_rate_session(&hz));
    let open = |s: crate::session::Session| {
        let mut h = Harness::new(false, true);
        h.app.session = Some(s);
        h.app.session_push("Open");
        h.app.prefs.mcp_level = 2;
        h.app.prefs.mcp_confirm = false;
        h
    };
    let lane = |h: &Harness| first_lane(h.app.session.as_ref().unwrap());
    // the assistant reads that the lane is in Hz, and draws it anew in divides
    let mut h = open(old_rate_session(&hz));
    let ctx = h.ctx.clone();
    let read = h.app.mcp_call("get_automation", &serde_json::json!({"track": 0}), &ctx).expect("read").to_string();
    assert!(read.contains("sample_rate (Hz, from an older version") && read.contains("rate_divide"), "{read}");
    h.app.mcp_call("set_automation", &serde_json::json!({"track": 0, "param": "fx.0.p.1", "keyframes": [[0.0, 4.0], [1.0, 20.0]]}), &ctx).expect("drawn");
    let anew = ("Bit Crusher: rate_divide".to_string(), 1.0, 50.0, vec![4.0, 20.0]);
    assert_eq!(lane(&h), anew, "the assistant's lane");
    let read = h.app.mcp_call("get_automation", &serde_json::json!({"track": 0}), &ctx).expect("read").to_string();
    assert!(!read.contains("sample_rate"), "{read}");
    h.app.undo();
    assert_eq!(lane(&h), was, "Undo: in Hz as before");
    // cleared by the person, then a keyframe drawn; and Undo
    h.app.session.as_mut().unwrap().tracks[0].auto.params[0].env.clear();
    h.app.session.as_mut().unwrap().touch();
    h.app.session_push("Clear Automation Keyframes");
    assert_eq!(lane(&h), ("Bit Crusher: rate_divide".to_string(), 1.0, 50.0, vec![]), "cleared: one of divides");
    h.app.undo();
    assert_eq!(lane(&h), was, "Undo of the clearing");
    // a session saved by 1.7.3: divides drawn on the lane with the old name; or still in Hz
    let d = crate::tests_app::test_dir("old-rate974");
    for (keys, want) in [(vec![(0.0, 4.0), (1.0, 20.0)], anew.clone()), (hz.to_vec(), was.clone()), (vec![(0.0, 40.0), (1.0, 0.0)], (was.0.clone(), was.1, was.2, vec![40.0, 0.0]))] {
        let path = d.join("old.acsession");
        let mut h = open(old_rate_session(&keys));
        h.app.session.as_mut().unwrap().path = Some(path.clone());
        h.app.save_session(false);
        let mut h = Harness::new(false, false);
        h.app.try_load_session(&path).expect("opens");
        assert_eq!(lane(&h), want, "opened with {keys:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #987: a lane without keyframes reaches every value of its setting: raised past what it
/// was when the lane was shown (a setting whose range is not known goes by its value), the lane goes
/// as far, and an assistant's keyframe there keeps its value. One with keyframes stays as it is.
#[test]
fn issue987_an_empty_lane_reaches_its_settings_value() {
    use crate::tests_app::Harness;
    let e = |v: f32| Effect::Plugin { id: "not-here".into(), name: "Gone".into(), params: vec![("drive".to_string(), v)], state: None };
    for (keys, max) in [(vec![], 5.0), (vec![(0.0, 0.25)], 1.0)] {
        let (mut s, _) = lane_session(&e(0.5), "p.0", &keys);
        s.tracks[0].clips.clear();
        let mut h = Harness::new(false, true);
        h.app.session = Some(s);
        h.app.session_push("Open");
        h.app.prefs.mcp_level = 2;
        h.app.prefs.mcp_confirm = false;
        let range = |h: &Harness| {
            let (_, lo, hi, _) = first_lane(h.app.session.as_ref().unwrap());
            (lo, hi)
        };
        let p = &mut h.app.session.as_mut().unwrap().tracks[0].auto.params[0];
        (p.min, p.max) = (0.0, 1.0);
        h.app.session_push("Shown");
        assert_eq!(range(&h), (0.0, 1.0), "(as it was shown)");
        let mut slots = h.app.session.as_ref().unwrap().tracks[0].rack.clone();
        slots[0].effect = e(5.0);
        h.app.rack_set(crate::rack::RackTarget::Track(0), slots, Some("Drive"));
        assert_eq!(range(&h), (0.0, max), "{keys:?}");
        let ctx = h.ctx.clone();
        h.app.mcp_call("set_automation", &serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframes": [[0.0, 5.0]]}), &ctx).expect("drawn");
        assert_eq!(first_lane(h.app.session.as_ref().unwrap()).3, [5.0], "{keys:?}: drawn anew, it reaches the value too");
    }
}

/// A session with one track, with a plug-in that is not here: its setting at 0.5, and lanes on it from
/// 0 to 5 with keyframes `keys`.
fn missing_plugin_session(settings: usize, keys: &[(f64, f32)]) -> crate::session::Session {
    let params = (0..settings).map(|i| (format!("knob {i}"), 0.5)).collect();
    let (mut s, _) = lane_session(&Effect::Plugin { id: "not-here".into(), name: "Gone".into(), params, state: None }, "p.0", keys);
    s.tracks[0].clips.clear();
    let p = &mut s.tracks[0].auto.params[0];
    (p.min, p.max) = (0.0, 5.0);
    s
}

/// ISSUES #988: a lane on a setting whose own range is not known keeps the range it has when it is
/// drawn anew: by an assistant, by a script, or by the person after clearing it.
#[test]
fn issue988_a_lane_drawn_anew_keeps_its_values() {
    use crate::tests_app::Harness;
    let keys = [(0.0, 5.0), (1.0, 2.0)];
    for who in ["assistant", "script", "person"] {
        let mut h = Harness::new(false, true);
        h.app.session = Some(missing_plugin_session(1, &keys));
        h.app.session_push("Open");
        h.app.prefs.mcp_level = 2;
        h.app.prefs.mcp_confirm = false;
        match who {
            "person" => {
                h.app.session.as_mut().unwrap().tracks[0].auto.params[0].env.clear();
                h.app.session_push("Clear Automation Keyframes");
            }
            _ => {
                let ctx = h.ctx.clone();
                let args = serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframes": [[0.0, 5.0], [1.0, 3.0]]});
                if who == "assistant" {
                    h.app.mcp_call("set_automation", &args, &ctx).expect("drawn");
                } else {
                    crate::mcp::op_set_automation(h.app.session.as_mut().unwrap(), &args).expect("drawn");
                    h.app.session_push("Script");
                }
            }
        }
        let want = if who == "person" { vec![] } else { vec![5.0, 3.0] };
        assert_eq!(first_lane(h.app.session.as_ref().unwrap()), ("Gone: knob 0".to_string(), 0.0, 5.0, want), "{who}");
    }
    // one keyframe more past the guessed range, on the drawn lane and as the first of an empty one
    for (keys, want) in [(&keys[..], vec![5.0, 2.0, 7.0]), (&[], vec![7.0])] {
        let mut s = missing_plugin_session(1, keys);
        crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframe": [2.0, 7.0]})).expect("added");
        let (_, min, max, held) = first_lane(&s);
        assert_eq!((min, max, held), (0.0, 7.0, want));
        assert_eq!((s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max), (0.0, 7.0), "the lane's own");
    }
}

/// ISSUES #989: dragging a clip looks at no effect's settings, however many lanes without keyframes
/// there are, nor does the undo step at its end; the lanes of an opened session reach their settings.
#[test]
fn issue989_a_clip_drag_looks_at_no_settings() {
    use crate::tests_app::{Harness, primary, test_dir};
    let looks = || crate::dsp::AUTO_PARAMS_CALLS.with(|c| c.get());
    let mut h = crate::tests_app::border_session(&[(false, false, false); 2], |s| {
        let from = missing_plugin_session(2000, &[]).tracks.remove(0);
        s.tracks[0].rack = from.rack;
        for i in 0..10 {
            let k = s.tracks[0].auto.param_mut(&format!("fx.0.p.{i}"), "x", "Gone", 0.0, 1.0);
            s.tracks[0].auto.params[k].shown = true;
        }
        let id = s.id();
        s.tracks[1].clips.push(crate::session::Clip::test(id, 1, 1.0, 5.0));
    });
    h.app.tool = crate::app::Tool::Move;
    h.app.snapping = false;
    h.frames(3);
    let (rect, rows, view) = h.app.multi_drag.geom.clone().unwrap();
    let start = |h: &Harness| h.app.session.as_ref().unwrap().tracks[1].clips[0].start;
    let at = egui::pos2(rect.left() + ((3.0 - view.0) / (view.1 - view.0)) as f32 * rect.width(), rows[1].center().y + 20.0);
    h.frames_with(2, vec![egui::Event::PointerMoved(at)]);
    h.frames_with(1, vec![primary(at, true)]);
    h.frames_with(2, vec![egui::Event::PointerMoved(at + egui::vec2(12.0, 0.0))]);
    let (before, was, rev) = (looks(), start(&h), h.app.session.as_ref().unwrap().revision);
    for k in 2..12 {
        h.frames_with(1, vec![egui::Event::PointerMoved(at + egui::vec2(12.0 * k as f32, 0.0))]);
    }
    assert!(start(&h) > was && h.app.session.as_ref().unwrap().revision > rev + 5, "(the clip is dragged: {was} to {})", start(&h));
    assert_eq!(looks(), before, "no setting is looked at");
    let steps = h.app.session_hist.len();
    h.frames_with(3, vec![primary(at + egui::vec2(132.0, 0.0), false)]);
    assert_eq!((looks(), h.app.session_hist.len()), (before, steps + 1), "let go: one step, and no look");
    // an opened session's lanes reach their settings too
    let d = test_dir("open989");
    let path = d.join("s.acsession");
    let mut s = missing_plugin_session(1, &[]);
    s.tracks[0].auto.params[0].max = 1.0;
    let Effect::Plugin { params, .. } = &mut s.tracks[0].rack[0].effect else { unreachable!() };
    params[0].1 = 5.0;
    let mut h = Harness::new(false, true);
    h.app.session = Some(s);
    h.app.session.as_mut().unwrap().path = Some(path.clone());
    h.app.save_session(false);
    let mut h = Harness::new(false, false);
    h.app.try_load_session(&path).expect("opens");
    assert_eq!(first_lane(h.app.session.as_ref().unwrap()), ("Gone: knob 0".to_string(), 0.0, 5.0, vec![]), "opened");
    let _ = std::fs::remove_dir_all(&d);
}

/// A lane without keyframes on a Bit Crusher's Rate Divide (1 to 50), now at `v`, kept with the range
/// 1 to 50 and shown as the edited one.
fn divide_session(v: f32) -> crate::session::Session {
    let e = Effect::Plugin { id: "lofi".into(), name: "Bit Crusher".into(), params: vec![("rate_divide".to_string(), v)], state: None };
    let (mut s, _) = lane_session(&e, "p.0", &[]);
    s.tracks[0].clips.clear();
    let a = &mut s.tracks[0].auto;
    (a.param, a.sel) = (2, "fx.0.p.0".into());
    (a.params[0].min, a.params[0].max, a.params[0].shown) = (1.0, 50.0, true);
    s
}

/// A plug-in that gives its one setting, `odd`, a range that is no number.
pub(crate) fn plugin_without_a_range() -> Effect {
    let mut info = crate::plugins::info("lofi").expect("a plug-in").clone();
    let mut odd = info.params[0].clone();
    (odd.id, odd.min, odd.max) = ("odd", f32::NAN, f32::NAN);
    info.params = Box::leak(Box::new([odd]));
    crate::plugins::KNOWN.with(|k| k.set(Some(Some(Box::leak(Box::new(info))))));
    Effect::Plugin { id: "odd".into(), name: "Odd".into(), params: vec![("odd".to_string(), 0.5)], state: None }
}

/// The highest and the lowest keyframe the person can click into the edited lane of the first track,
/// at 1 s and 2 s.
fn click_ends(s: &mut crate::session::Session) -> (f32, f32) {
    let area = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(100.0, 100.0));
    let tr = &mut s.tracks[0];
    for (t, y) in [(1.0, area.top()), (2.0, area.bottom())] {
        let v = crate::keys::v_at(crate::lanes::edited(tr).1, area, y);
        crate::lanes::add_key(tr, t, v);
    }
    (tr.auto.params[0].env[0].1, tr.auto.params[0].env[1].1)
}

/// `s` saved, and opened with its plug-ins not found.
fn opened_before_the_scan(s: crate::session::Session, tag: &str) -> crate::tests_app::Harness {
    use crate::tests_app::Harness;
    let d = crate::tests_app::test_dir(tag);
    let path = d.join("s.acsession");
    let mut h = Harness::new(false, true);
    h.app.session = Some(s);
    h.app.session.as_mut().unwrap().path = Some(path.clone());
    h.app.save_session(false);
    crate::plugins::KNOWN.with(|k| k.set(Some(None)));
    let mut h = Harness::new(false, false);
    h.app.try_load_session(&path).expect("opens");
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    let _ = std::fs::remove_dir_all(&d);
    h
}

/// ISSUES #998: a lane without keyframes that was saved with its setting's own range has that range
/// where its plug-in is not found: no keyframe drawn there is out of the plug-in's range.
#[test]
fn issue998_a_lane_keeps_its_range_while_its_plugin_is_not_found() {
    let mut h = opened_before_the_scan(divide_session(20.0), "range998");
    let s = h.app.session.as_mut().unwrap();
    assert_eq!(first_lane(s), ("Bit Crusher: rate_divide".to_string(), 1.0, 50.0, vec![]));
    assert_eq!(click_ends(s), (50.0, 1.0));
    h.app.session_push("Add Automation Keyframe");
    crate::plugins::KNOWN.with(|k| k.set(None));
    assert_eq!(first_lane(h.app.session.as_ref().unwrap()), ("Bit Crusher: rate_divide".to_string(), 1.0, 50.0, vec![50.0, 1.0]), "and once it is found");
}

/// ISSUES #994: a range in a session file that is no number is no range: the lane is drawn, takes the
/// person's keyframes and an assistant's; one with keyframes holds those.
#[test]
fn issue994_a_lane_without_a_usable_range_is_usable() {
    for (lo, hi) in [(0.0, f32::INFINITY), (f32::NEG_INFINITY, 1.0), (f32::NAN, f32::NAN)] {
        for keys in [vec![], vec![(0.0, 4.0f32)]] {
            let mut s = missing_plugin_session(1, &keys);
            (s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max) = (lo, hi);
            s.sanitize_loaded();
            let hold = if keys.is_empty() { 1.0 } else { 4.0 };
            let (_, min, max, held) = first_lane(&s);
            assert_eq!((min, max, held), (0.0, hold, keys.iter().map(|k| k.1).collect()), "{lo}..{hi} {keys:?}");
            let a = &mut s.tracks[0].auto;
            (a.param, a.sel) = (2, "fx.0.p.0".into());
            if keys.is_empty() {
                assert_eq!(click_ends(&mut s), (1.0, 0.0), "{lo}..{hi}");
            } else {
                assert_eq!((s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max), (0.0, 4.0), "as it plays");
            }
            crate::mcp::op_set_automation(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframes": [[0.0, -3.0], [1.0, 7.0]]})).expect("drawn");
            assert_eq!(first_lane(&s).3, [-3.0, 7.0], "{lo}..{hi} {keys:?}");
        }
    }
}

/// ISSUES #999: a lane without keyframes on a setting nobody knows the range of goes as far as the
/// setting's value now, not as far as it ever was.
#[test]
fn issue999_an_empty_lane_shrinks_again() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = missing_plugin_session(1, &[]);
    s.tracks[0].auto.params.clear();
    s.tracks[0].lane_for("fx.0.p.0").expect("the lane");
    h.app.session = Some(s);
    h.app.session_push("Open");
    for (v, max) in [(0.5, 1.0), (5000.0, 5000.0), (0.5, 1.0)] {
        let mut slots = h.app.session.as_ref().unwrap().tracks[0].rack.clone();
        let Effect::Plugin { params, .. } = &mut slots[0].effect else { unreachable!() };
        params[0].1 = v;
        h.app.rack_set(crate::rack::RackTarget::Track(0), slots, Some("Knob"));
        let (_, lo, hi, _) = first_lane(h.app.session.as_ref().unwrap());
        assert_eq!((lo, hi), (0.0, max), "at {v}");
    }
    // a lane made while the value was high is none of it either
    let s = h.app.session.as_mut().unwrap();
    s.tracks[0].auto.params.clear();
    for (v, max) in [(5000.0, 5000.0), (0.5, 1.0)] {
        let Effect::Plugin { params, .. } = &mut s.tracks[0].rack[0].effect else { unreachable!() };
        params[0].1 = v;
        s.tracks[0].lane_for("fx.0.p.0").expect("the lane");
        assert_eq!(first_lane(s).2, max, "made at 5000, now at {v}");
    }
}

/// ISSUES #1000: a step from before the plug-in was found brings no old range back: after Undo and Redo
/// a lane without keyframes has the range its setting has now.
#[test]
fn issue1000_undo_brings_no_old_range_back() {
    let mut s = divide_session(2.0);
    // (a lane shown before the plug-in was found the first time)
    (s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max) = (0.0, 1.0);
    // (nor when it was saved)
    crate::plugins::KNOWN.with(|k| k.set(Some(None)));
    let mut h = opened_before_the_scan(s, "undo1000");
    assert_eq!(first_lane(h.app.session.as_ref().unwrap()).2, 2.0, "(nobody knows its range)");
    crate::plugins::KNOWN.with(|k| k.set(None));
    h.app.session.as_mut().unwrap().master_db = -3.0;
    h.app.session_push("Master");
    for what in ["found", "undone", "redone"] {
        match what {
            "undone" => h.app.undo(),
            "redone" => h.app.redo(),
            _ => {}
        }
        let mut s = h.app.session.clone().unwrap();
        assert_eq!(first_lane(&s), ("Bit Crusher: rate_divide".to_string(), 1.0, 50.0, vec![]), "{what}");
        assert_eq!(click_ends(&mut s), (50.0, 1.0), "{what}");
        // on screen, the lane and its Select box (which shortens it)
        h.app.mode = crate::app::Mode::Multitrack;
        h.app.session.as_mut().unwrap().tracks[0].show_vol_env = true;
        h.frames(3);
        let texts = h.painted_texts();
        let shown = |t: &str| texts.iter().filter(|p| p.0 == t).count();
        assert_eq!((shown("Bit Crusher: rate_divide"), shown("Bit Crusher…"), shown("p.0")), (1, 1, 0), "{what}");
    }
}

/// ISSUES #995: a lane of an effect of AudioCraft's own reaches where its knob does, whatever the
/// setting is now, and goes back to where it went before: drawn anew by an assistant or the person.
#[test]
fn issue995_a_lane_reaches_where_its_knob_does() {
    let multiband = |low: f32| {
        let mut e = crate::tests_app::effect_named("Multiband Compressor");
        assert!(e.set_auto_param("thr_low", low));
        e
    };
    let (mut s, _) = lane_session(&multiband(-40.0), "thr_low", &[(0.0, -40.0)]);
    s.tracks[0].rack[0].effect = multiband(-18.0);
    let redraw = |s: &mut crate::session::Session| {
        crate::mcp::op_set_automation(s, &serde_json::json!({"track": 0, "param": "fx.0.thr_low", "keyframes": [[0.0, -40.0], [1.0, -20.0]]})).expect("drawn");
        first_lane(s).3
    };
    assert_eq!(redraw(&mut s), [-40.0, -20.0], "the assistant");
    let p = &mut s.tracks[0].auto.params[0];
    p.env.clear();
    p.hs.clear();
    let a = &mut s.tracks[0].auto;
    (a.param, a.sel) = (2, "fx.0.thr_low".into());
    assert_eq!(click_ends(&mut s), (0.0, -60.0), "the person");
    // past its knob: only where the lane went before
    let e = Effect::Amplify { gain_db: 0.0 };
    for (before, after) in [(-100.0, -100.0), (0.0, -60.0)] {
        let (mut s, _) = lane_session(&e, "gain_db", &[(0.0, before), (1.0, 10.0)]);
        crate::mcp::op_set_automation(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.gain_db", "keyframes": [[0.0, -100.0]]})).expect("drawn");
        assert_eq!(first_lane(&s).3, [after], "went to {before}");
    }
    // every setting's range is known, by its name or its knob, and holds what the knob does
    for e in Effect::all_defaults() {
        for (path, _, v, lo, hi) in e.auto_params() {
            assert!(e.setting(&path).is_some_and(|s| s.shown_range() == Some((lo, hi)) || matches!(s.range, crate::dsp::Reach::Own(..))), "{} {path}", e.name());
            assert!(crate::dsp::range_is_known(&e, &path), "{} {path} (at {v}) goes by a guess: add its knob's range to knob_range", e.name());
        }
    }
    for (name, path, lo, hi) in [
        ("Multiband Compressor", "thr_mid", -60.0, 0.0),
        ("Multiband Compressor Classic", "thr_high", -60.0, 0.0),
        ("DeEsser", "reduction", 0.0, 24.0),
        ("DeNoise", "amount", 0.0, 2.0),
        ("DeReverb Classic", "reduce_db", -60.0, 60.0),
        ("Phaser", "feedback", -0.9, 0.97),
        ("Simple Filter", "gain_db", -60.0, 30.0),
        ("Noise Gate", "threshold", -90.0, 24.0),
        ("Echo", "left_ms", 0.0, 5000.0),
    ] {
        let e = crate::tests_app::effect_named(name);
        let (_, _, _, a, b) = e.auto_params().into_iter().find(|p| p.0 == path).unwrap_or_else(|| panic!("{name} {path}"));
        assert_eq!((a, b), (lo, hi), "{name} {path}");
    }
}

/// ISSUES #1004: a setting goes as far as its name says and as its knob goes, in what is safe: no
/// value a session, a preset or a script of 1.7.7 could set is out of reach.
#[test]
fn issue1004_no_setting_reaches_less_far_than_its_name_says() {
    for e in Effect::all_defaults() {
        for (path, _, v, lo, hi) in e.auto_params() {
            if matches!(e, Effect::Plugin { .. }) || crate::dsp::usual_range(&path).is_none() || e.point_value_range(&path).is_some() {
                continue;
            }
            let (a, b) = crate::dsp::param_range(&path, v);
            assert!(lo <= a && hi >= b, "{} {path}: {lo}..{hi} is less than {a}..{b}", e.name());
        }
    }
    // as an assistant or a script sets it, and draws it
    let mut h = crate::tests_app::Harness::new(false, true);
    let (s, _) = lane_session(&crate::tests_app::effect_named("DeHummer"), "q", &[]);
    h.app.session = Some(s);
    (h.app.prefs.mcp_level, h.app.prefs.mcp_confirm) = (2, false);
    let ctx = h.ctx.clone();
    h.app.mcp_call("set_effect", &serde_json::json!({"track": 0, "slot": 0, "param": "q", "value": 2.0}), &ctx).expect("set");
    h.app.mcp_call("set_automation", &serde_json::json!({"track": 0, "param": "fx.0.q", "keyframes": [[0.0, 2.0], [1.0, 90.0]]}), &ctx).expect("drawn");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks[0].rack[0].effect.setting("q").map(|q| q.value), Some(2.0));
    assert_eq!(first_lane(s).3, [2.0, 90.0]);
}

/// A lane of `keys` on the low threshold of a Multiband Compressor (at -18), kept with the range -18 to 1
/// that 1.7.7 gave it, open and selected in the Multitrack editor.
fn guessed_lane(keys: &[(f64, f32)]) -> crate::tests_app::Harness {
    let mut e = crate::tests_app::effect_named("Multiband Compressor");
    assert!(e.set_auto_param("thr_low", -18.0));
    let from = lane_session(&e, "thr_low", keys).0.tracks.remove(0);
    crate::tests_app::border_session(&[(false, true, false)], |s| {
        (s.tracks[0].rack, s.tracks[0].auto.params) = (from.rack, from.auto.params);
        let a = &mut s.tracks[0].auto;
        (a.param, a.sel) = (2, "fx.0.thr_low".into());
        let p = &mut a.params[0];
        (p.label, p.min, p.max, p.shown) = ("Low".into(), -18.0, 1.0, true);
    })
}

/// ISSUES #1001: a lane with keyframes reaches as far as its setting when it gets another one, from a
/// script or the person: drawn when nobody said how far that is, it cut the new one to its old range.
#[test]
fn issue1001_a_drawn_lane_grows_to_its_settings_range() {
    let script = |s: &mut crate::session::Session, param: &str, t: f64, v: f32| crate::mcp::op_add_keyframe(s, &serde_json::json!({"track": 0, "param": param, "keyframe": [t, v]})).expect("added");
    let own = |s: &crate::session::Session| (s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max);
    let mut h = guessed_lane(&[(0.0, -18.0)]);
    let s = h.app.session.as_mut().unwrap();
    script(s, "fx.0.thr_low", 2.0, -40.0);
    assert_eq!((first_lane(s).3, own(s)), (vec![-18.0, -40.0], (-60.0, 1.0)), "a script");
    // drawn while its plug-in was not scanned
    let mut s = divide_session(2.0);
    (s.tracks[0].auto.params[0].env, s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max) = (vec![(0.0, 1.0)], 0.0, 1.0);
    script(&mut s, "fx.0.p.0", 1.0, 40.0);
    assert_eq!((first_lane(&s).3, own(&s)), (vec![1.0, 40.0], (0.0, 50.0)), "found since");
    // an old Bit Crusher's lane stays one in Hz
    let mut s = old_rate_session(&[(0.0, 8000.0)]);
    s.tracks[0].auto.params[0].max = 9000.0;
    s.tracks[0].auto.params[0].min = 100.0;
    script(&mut s, "fx.0.p.1", 1.0, 3.0);
    assert_eq!((first_lane(&s).3, own(&s)), (vec![8000.0, 100.0], (100.0, 9000.0)), "in Hz");
    // the person: where the lane's line is on screen now
    let place = |h: &mut crate::tests_app::Harness| {
        let label = h.painted_texts().into_iter().filter(|t| t.0 == "Low").map(|t| t.1).max_by(|a, b| a.left().total_cmp(&b.left())).expect("the lane");
        let area = egui::Rect::from_min_max(egui::pos2(label.left() - 6.0, label.bottom() + 3.0 - 74.0), egui::pos2(label.left() + 900.0, label.bottom() + 3.0));
        let kind = crate::lanes::edited(&h.app.session.as_ref().unwrap().tracks[0]).1;
        (egui::pos2(area.left() + 400.0, crate::keys::y_of(kind, area, -10.0)), area, kind)
    };
    let steps = |h: &crate::tests_app::Harness| h.app.session_hist.len();
    let keys = [(0.0, -10.0), (30.0, -10.0)];
    let mut h = guessed_lane(&keys);
    let ((at, ..), before) = (place(&mut h), steps(&h));
    h.click(at);
    h.frames(3);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!((own(s), s.tracks[0].auto.params[0].env.len(), steps(&h)), ((-60.0, 1.0), 3, before + 1), "a click");
    assert!((s.tracks[0].auto.params[0].env[1].1 + 10.0).abs() < 1.5, "where it was clicked: {:?}", s.tracks[0].auto.params[0].env);
    // a drag: the scale stays under the pointer until the button is let go, and it is one step
    let mut h = guessed_lane(&keys);
    let ((at, area, kind), before) = (place(&mut h), steps(&h));
    let to = at + egui::vec2(6.0, 22.0);
    h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
    for k in 1..=6 {
        h.frames_with(1, vec![egui::Event::PointerMoved(at + (to - at) * (k as f32 / 6.0))]);
        assert_eq!(own(h.app.session.as_ref().unwrap()), (-18.0, 1.0), "while it is dragged");
    }
    h.frames_with(3, vec![crate::tests_app::primary(to, false)]);
    let (s, want) = (h.app.session.as_ref().unwrap(), crate::keys::v_at(kind, area, to.y));
    assert_eq!((own(s), s.tracks[0].auto.params[0].env.len(), steps(&h)), ((-60.0, 1.0), 3, before + 1), "let go");
    assert!((s.tracks[0].auto.params[0].env[1].1 - want).abs() < 1.5, "where it was let go, {want}: {:?}", s.tracks[0].auto.params[0].env);
    h.app.undo();
    assert_eq!((own(h.app.session.as_ref().unwrap()), first_lane(h.app.session.as_ref().unwrap()).3), ((-18.0, 1.0), vec![-10.0, -10.0]), "one Undo");
    // the lane's Add tool
    let mut h = guessed_lane(&keys);
    let tr = &mut h.app.session.as_mut().unwrap().tracks[0];
    let ctx = egui::Context::default();
    let add = egui::pos2(60.0, 8.0);
    for events in [vec![], vec![egui::Event::PointerMoved(add), crate::tests_app::primary(add, true)], vec![crate::tests_app::primary(add, false)]] {
        let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    crate::lanes::lane_tools(ui, tr, &mut 4.0);
                })
            });
        });
        out.textures_delta.clear();
    }
    let s = h.app.session.as_ref().unwrap();
    assert_eq!((own(s), first_lane(s).3), ((-60.0, 1.0), vec![-10.0; 3]), "the Add tool");
}

/// ISSUES #1009: a keyframe drawn on the Master's lane with one drag is one undo step (a track's lane:
/// `issue1001_a_drawn_lane_grows_to_its_settings_range`).
#[test]
fn issue1009_a_drag_on_the_masters_lane_is_one_step() {
    let mut h = crate::tests_app::border_session(&[(false, false, false)], |s| s.master.show_vol_env = true);
    let label = h.painted_texts().into_iter().find(|t| t.0 == "Master Volume").expect("the Master's lane").1;
    let env = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().master.vol_env.clone();
    // the line is where a click makes a keyframe
    let at = (0..60).map(|k| egui::pos2(label.right() + 300.0, label.top() + 3.0 * k as f32)).find(|p| {
        h.click(*p);
        h.frames(20);
        !env(&h).is_empty()
    });
    let at = at.expect("the line");
    h.app.undo();
    h.frames(20);
    let steps = h.app.session_hist_pos;
    assert!(env(&h).is_empty());
    h.drag_in_steps(at, at + egui::vec2(8.0, 12.0), 6);
    h.frames(3);
    assert_eq!((env(&h).len(), h.app.session_hist_pos), (1, steps + 1));
    assert!(env(&h)[0].1 < -0.5, "it was dragged down: {:?}", env(&h));
    h.app.undo();
    assert!(env(&h).is_empty(), "one Undo");
}

/// ISSUES #1003: nothing a lane cut when it played gets through because its range grows: by a redraw,
/// by one more keyframe, or where the range was no number.
#[test]
fn issue1003_a_grown_lane_lets_nothing_through_it_cut_before() {
    let amplify = |lo: f32, hi: f32, hs: Vec<crate::curves::Handles>| {
        let (mut s, _) = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &[(0.0, 0.0), (1.0, 140.0), (2.0, 0.0)]);
        let p = &mut s.tracks[0].auto.params[0];
        (p.min, p.max, p.hs) = (lo, hi, hs);
        s.sanitize_loaded();
        s
    };
    let loudest = |s: &crate::session::Session| {
        let p = &s.tracks[0].auto.params[0];
        crate::curves::bake_within(&p.env, &p.hs, 0.01, p.min, p.max).iter().fold(f32::MIN, |m, k| m.max(k.1))
    };
    // the assistant sends the list back it read
    let mut s = amplify(-40.0, 20.0, vec![]);
    assert_eq!(loudest(&s), 20.0);
    crate::mcp::op_set_automation(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.gain_db", "keyframes": [[0.0, 0.0], [1.0, 140.0], [2.5, 0.0]]})).expect("drawn");
    assert!(loudest(&s) <= 24.0, "drawn anew: {}", loudest(&s));
    // one more keyframe, with a curve that bends past the range too
    let bent = crate::curves::Handles { on: true, in_dt: -0.4, in_dv: 90.0, out_dt: 0.4, out_dv: 90.0, ..Default::default() };
    let mut s = amplify(-40.0, 20.0, vec![bent; 3]);
    assert_eq!(loudest(&s), 20.0);
    crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.gain_db", "keyframe": [3.0, -50.0]})).expect("added");
    let p = &s.tracks[0].auto.params[0];
    // (its curves, which left the range, are kept as they played: more keyframes; #1013)
    assert_eq!((p.min, p.max, p.env.last().map(|k| k.1)), (-60.0, 24.0, Some(-50.0)));
    assert!(loudest(&s) <= 20.001, "one more: {}", loudest(&s));
    // a range that is no number is the setting's, not as far as what the file holds
    for (lo, hi) in [(f32::NAN, f32::NAN), (-40.0, f32::INFINITY)] {
        let s = amplify(lo, hi, vec![]);
        assert_eq!((s.tracks[0].auto.params[0].min, loudest(&s)), (-60.0, 24.0), "{lo}..{hi}");
    }
}

/// ISSUES #1006: a value far too large that an assistant or a script gave a lane on a setting of unknown
/// range is forgotten with its keyframes: drawn anew, or cleared, the lane has the range from before.
#[test]
fn issue1006_a_lane_forgets_the_range_its_keyframes_gave_it() {
    let draw = |s: &mut crate::session::Session, keys: serde_json::Value| crate::mcp::op_set_automation(s, &serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframes": keys})).expect("drawn");
    let range = |s: &crate::session::Session| (first_lane(s).1, first_lane(s).2);
    for (kept, first) in [((0.0, 1.0), vec![]), ((-3.0, 2.0), vec![]), ((-3.0, 2.0), vec![(0.0, 1.0)])] {
        let start = || {
            let mut s = missing_plugin_session(1, &first);
            (s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max) = kept;
            s
        };
        let mut s = start();
        draw(&mut s, serde_json::json!([[0.0, 5000.0]]));
        assert_eq!((range(&s), first_lane(&s).3), ((kept.0, 5000.0), vec![5000.0]), "no value is cut");
        // (also in a session saved meanwhile)
        let mut opened: crate::session::Session = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        opened.sanitize_loaded();
        for mut s in [s, opened] {
            let mut cleared = s.clone();
            draw(&mut s, serde_json::json!([[0.0, 0.25], [1.0, 0.75]]));
            assert_eq!((range(&s), first_lane(&s).3), (kept, vec![0.25, 0.75]), "drawn anew");
            cleared.tracks[0].auto.params[0].env.clear();
            assert_eq!(range(&cleared), kept, "cleared");
            // the same way with one more keyframe
            let mut s = start();
            crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframe": [3.0, 5000.0]})).expect("added");
            s.tracks[0].auto.params[0].env.clear();
            assert_eq!(range(&s), kept, "added, then cleared");
        }
        // an older AudioCraft's file says nothing about it, and nothing is said without a reason
        assert!(!serde_json::to_string(&start()).unwrap().contains("before"));
    }
}

/// ISSUES #1002: a lane first shown before its plug-in was scanned is saved with the range the plug-in
/// gives since it was found: in the session, and in a backup of it.
#[test]
fn issue1002_a_saved_lane_has_its_plugins_range() {
    let shown_early = || {
        let mut s = divide_session(20.0);
        (s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max) = (0.0, 1.0);
        s
    };
    let mut h = opened_before_the_scan(shown_early(), "range1002");
    assert_eq!(crate::plugins::info("lofi").map(|i| i.id), None, "(not found yet)");
    let s = h.app.session.as_mut().unwrap();
    assert_eq!((first_lane(s).1, first_lane(s).2), (1.0, 50.0));
    assert_eq!(click_ends(s), (50.0, 1.0), "drawn there");
    crate::plugins::KNOWN.with(|k| k.set(None));
    // the save and the backup write it; the session itself, its undo steps and its mark stay
    let d = crate::tests_app::test_dir("keep1002");
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(shown_early());
    h.app.session.as_mut().unwrap().path = Some(d.join("s.acsession"));
    h.app.session_push("Show Envelope");
    h.app.save_session(false);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!((s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max), (0.0, 1.0));
    assert!(!s.unsaved(), "saved");
    let backup = h.app.write_backup().expect("a backup");
    for file in [d.join("s.acsession"), backup] {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let p = &v["tracks"][0]["auto"]["params"][0];
        assert_eq!((p["min"].as_f64(), p["max"].as_f64()), (Some(1.0), Some(50.0)), "{file:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #1005: a frame with a lane open looks at the setting of each lane without keyframes once, to
/// draw it, and at no other: neither the picker nor the lane's tools look.
#[test]
fn issue1005_a_frame_looks_once_per_lane() {
    for (keys, looked) in [(vec![], 2), (vec![(0.0, -10.0)], 1)] {
        let mut h = guessed_lane(&keys);
        let t = &mut h.app.session.as_mut().unwrap().tracks[0];
        t.auto.lane_h = 140.0;
        let more = t.lane_for("fx.0.thr_mid").expect("a lane");
        t.auto.params[more].shown = true;
        h.app.session_push("Shown");
        h.frames(3);
        for _ in 0..2 {
            let before = crate::dsp::AUTO_PARAMS_CALLS.with(|c| c.get());
            h.frames(1);
            assert_eq!(crate::dsp::AUTO_PARAMS_CALLS.with(|c| c.get()) - before, looked, "{keys:?}");
        }
    }
}

/// ISSUES #974: the Show Envelopes menu lists a lane drawn in Hz under that name, and one of divides
/// under the setting's name now.
#[test]
fn issue974_the_menu_names_a_lane_for_what_it_holds() {
    for (lane, want) in [(vec![(0.0, 8000.0)], "Bit Crusher: sample_rate  \u{25c6}"), (vec![], "Bit Crusher: rate_divide")] {
        let old = old_rate_session(&[(0.0, 8000.0)]).tracks.remove(0);
        let mut h = crate::tests_app::border_session(&[(false, true, false)], |s| {
            (s.tracks[0].rack, s.tracks[0].auto.params) = (old.rack, old.auto.params);
            s.tracks[0].auto.params[0].env = lane;
        });
        h.app.session_push("Drawn");
        let click = |h: &mut crate::tests_app::Harness, text: &str, but: &[egui::Rect]| {
            let r = h.painted_texts().into_iter().find(|(t, r)| t == text && !but.contains(r)).unwrap_or_else(|| panic!("{text}")).1;
            h.click(r.center());
            h.frames(3);
        };
        // (its name is in the rack too)
        let elsewhere: Vec<egui::Rect> = h.painted_texts().into_iter().filter(|t| t.0 == "Bit Crusher").map(|t| t.1).collect();
        click(&mut h, "Show Envelopes", &[]);
        click(&mut h, "Bit Crusher", &elsewhere);
        let names: Vec<String> = h.painted_texts().into_iter().map(|t| t.0).filter(|t| t.contains("Bit Crusher")).collect();
        assert!(names.iter().any(|n| n == want), "{want}: {names:?}");
    }
}

/// A small random number source, the same each run.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// 0 to 1.
    fn part(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.next().is_multiple_of(n)
    }

    fn within(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.part()
    }
}

/// `s` saved and opened again, as the app does both.
fn saved_and_opened(s: &crate::session::Session) -> crate::session::Session {
    let v = crate::app::session_json(s, &s.tracks, &[], std::path::Path::new("."));
    crate::app::check_session_parts(&v).unwrap_or_else(|e| panic!("{e}: {}", v["tracks"][0]["auto"]));
    let mut back = crate::session::Session::new("back", 48_000, 0);
    back.tracks = serde_json::from_value(v["tracks"].clone()).expect("reads");
    back.sanitize_loaded();
    back
}

/// ISSUES #1013 to #1017, the rule at `AutoParam`: whatever a lane is (its curves and holds, handles and
/// keyframes past its range, an old or a damaged range, a setting of a known or an unknown range, one in
/// another unit), a keyframe more, by every way in, changes nothing of what plays beside it, and the lane
/// holds its keyframes in a range that is a number, also once saved, opened and cleared.
#[test]
fn issue1013_a_keyframe_changes_nothing_beside_it() {
    use crate::curves::{Handles, eval};
    let mut dice = Dice(0x5eed_1013);
    // (how many lanes of each kind the test saw: none of them may be missing)
    let (mut grew, mut curved, mut stored, mut free) = (0, 0, 0, 0);
    for round in 0..1500 {
        let kind = round % 4;
        let way = (round / 4) % 4;
        let (mut s, knob) = match kind {
            0 => (lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &[(0.0, 0.0)]).0, (-60.0, 24.0)),
            1 => (missing_plugin_session(1, &[(0.0, 0.0)]), (0.0, 1.0)),
            2 => (divide_session(2.0), (1.0, 50.0)),
            _ => (old_rate_session(&[(0.0, 8000.0)]), (1000.0, 48_000.0)),
        };
        s.tracks[0].clips.clear();
        let span = knob.1 - knob.0;
        let wide = (knob.0 - span * 0.3, knob.1 + span * 0.3);
        // the lane: an old range, and keyframes and handles that may go past it
        let (a, b) = (dice.within(wide), dice.within(wide));
        let old = (a.min(b), a.max(b).max(a.min(b) + span * 0.05));
        let n = 2 + (dice.next() % 7) as usize;
        let p = &mut s.tracks[0].auto.params[0];
        p.env = (0..n).map(|i| (i as f64 * 2.0 + f64::from(dice.part()), if dice.one_in(3) { dice.within(wide) } else { dice.within(old) })).collect();
        let bent = !dice.one_in(4);
        p.hs = (0..n)
            .map(|_| match dice.next() % 5 {
                _ if !bent => Handles::default(),
                0 => Handles::default(),
                1 => Handles { hold: true, ..Default::default() },
                _ => {
                    let (x, y) = (dice.within((-span, span)) * 0.6, dice.within((-span, span)) * 0.6);
                    Handles { on: true, broken: true, in_dt: -2.0 * f64::from(dice.part()), in_dv: x, out_dt: 2.0 * f64::from(dice.part()), out_dv: y, hold: false }
                }
            })
            .collect();
        (p.min, p.max) = if dice.one_in(6) { [(f32::NAN, 1.0), (old.0, f32::INFINITY), (old.1, old.0)][round % 3] } else { old };
        p.reach = [None, None, Some((knob.0, knob.1)), Some((0.0, f32::INFINITY))][(dice.next() % 4) as usize];
        s.sanitize_loaded();
        // what it is once opened, and what plays
        let a = &mut s.tracks[0].auto;
        (a.param, a.sel) = (2, a.params[0].key.clone());
        let p = a.params[0].clone();
        assert!(p.min.is_finite() && p.max.is_finite() && p.min <= p.max, "{round}: {p:?}");
        let before = p.played();
        let t = f64::from(dice.within((0.0, n as f32 * 2.0)));
        if p.env.iter().any(|k| (k.0 - t).abs() < 0.01) {
            continue;
        }
        let view = crate::lanes::edited(&s.tracks[0]).1;
        let area = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(100.0, 100.0));
        let clicked = crate::keys::v_at(view, area, dice.part() * 100.0);
        let asked = dice.within(wide);
        let tr = &mut s.tracks[0];
        match way {
            // the mouse: a click, and a drag
            0 => _ = crate::lanes::add_key(tr, t, clicked),
            1 => {
                let mut i = crate::lanes::add_dragged_key(tr, t, clicked);
                crate::workflows::move_auto_point(&mut tr.auto.params[0].env, i, t, crate::keys::v_at(view, area, 50.0));
                crate::lanes::settle_edited(tr, Some(&mut i));
                assert!((tr.auto.params[0].env[i].0 - t).abs() < 1e-9, "{round}: the one dragged");
            }
            // the Add tool
            2 => {
                let now = crate::lanes::edited_now(tr, t).unwrap();
                crate::lanes::add_key(tr, t, now);
            }
            _ => _ = crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": p.key, "keyframe": [t, asked]})).expect("added"),
        }
        let q = s.tracks[0].auto.params[0].clone();
        let why = || format!("round {round} (kind {kind}, way {way}) at {t}:\n{p:?}\nbecame\n{q:?}");
        // the range: a number, no narrower, and round every keyframe
        assert!(q.min <= p.min && q.max >= p.max && q.max.is_finite() && q.min.is_finite(), "{}", why());
        // (a click at the very edge: within what its place on screen rounds to)
        let edge = (q.max - q.min) * 1e-5;
        assert!(q.env.iter().all(|k| (q.min - edge..=q.max + edge).contains(&k.1)) && q.hs.len() == q.env.len(), "{}", why());
        assert!(q.env.windows(2).all(|w| w[0].0 <= w[1].0), "{}", why());
        // (never farther than the setting goes, where somebody knows that, or the old range)
        if kind == 0 || kind == 2 {
            assert_eq!((q.min, q.max), (p.min.min(knob.0), p.max.max(knob.1)), "{}", why());
        } else if kind == 3 {
            assert_eq!((q.min, q.max), (p.min, p.max), "{}", why());
        }
        // what plays beside the new keyframe: as before, within what baking allows
        let left = p.env.iter().rev().find(|k| k.0 < t).map(|k| k.0);
        let right = p.env.iter().find(|k| k.0 > t).map(|k| k.0);
        // (what was drawn, so a range that grew lets nothing more by: ISSUES #1013)
        let fine = 3.0 * 0.002 * (p.max - p.min) + span * 1e-4;
        let after = q.played();
        let opened = saved_and_opened(&s);
        let again = opened.tracks[0].auto.params[0].played();
        // the keyframes it came between are its neighbours still, and the curve to it goes no farther than
        // the old range, or the keyframe itself (ISSUES #1029)
        let at = q.env.iter().position(|k| (k.0 - t).abs() < 1e-9).unwrap_or_else(|| panic!("{}", why()));
        assert_eq!((at.checked_sub(1).map(|i| q.env[i].0), q.env.get(at + 1).map(|k| k.0)), (left, right), "{}", why());
        let reach = crate::dsp::reaching((p.min, p.max), [q.env[at].1]);
        // (for the curves to it, which go as far as that)
        let fine_to = 3.0 * 0.002 * (reach.1 - reach.0) + span * 1e-4;
        // (a curve to it that stays there by itself is as it is drawn: ISSUES #1040)
        let (mut drawn, mut hs) = (p.env.clone(), p.hs.clone());
        let new = crate::curves::insert_key(&mut drawn, &mut hs, t, q.env[at].1);
        let as_drawn = |from: Option<usize>| {
            let from = from.filter(|i| i + 1 < drawn.len())?;
            let (a, b) = (drawn[from].0, drawn[from + 1].0);
            // (a neighbour outside the old range is stored at its edge)
            if [from, from + 1].iter().any(|i| *i != new && !(p.min..=p.max).contains(&drawn[*i].1)) {
                return None;
            }
            let plays: Vec<(f64, f32)> = (1..40).map(|k| a + (b - a) * f64::from(k) / 40.0).map(|x| (x, eval(&drawn, &hs, x, 0.0, false))).collect();
            plays.iter().all(|k| (reach.0..=reach.1).contains(&k.1)).then_some((plays, hs[from].on || hs[from + 1].on))
        };
        for (plays, bent) in [as_drawn(new.checked_sub(1)), as_drawn(Some(new))].into_iter().flatten() {
            free += usize::from(bent && (q.min, q.max) != (p.min, p.max));
            for (x, v) in plays {
                let is = eval(&after, &[], x, 0.0, false);
                assert!((is - v).abs() <= fine_to, "{is} at {x}, drawn as {v} (within {fine_to})\n{}", why());
            }
        }
        for k in 0..=(n * 40) {
            let x = k as f64 * 0.05 + 0.0123;
            let is = eval(&after, &[], x, 0.0, false);
            assert!((reach.0 - fine_to..=reach.1 + fine_to).contains(&is), "{is} at {x}, past {reach:?}\n{}", why());
            let beside = left.is_none_or(|l| x < l) && left.is_some() || right.is_none_or(|r| x > r) && right.is_some();
            // (a jump is where it was: not asked about on its very edge)
            if !beside || p.env.iter().any(|e| (e.0 - x).abs() < 1e-3) {
                continue;
            }
            let (was, is, later) = (eval(&before, &[], x, 0.0, false), eval(&after, &[], x, 0.0, false), eval(&again, &[], x, 0.0, false));
            assert!((was - is).abs() <= fine, "{was} at {x} plays as {is} (within {fine})\n{}", why());
            assert!((is - later).abs() <= fine, "{is} at {x} is {later} once opened\n{}", why());
        }
        grew += usize::from((p.min, p.max) != (q.min, q.max));
        curved += usize::from(q.hs.iter().any(|h| h.on));
        stored += usize::from(q.env.len() > p.env.len() + 1);
        // cleared, also in a later session in which nobody knows the plug-in: as far as the setting goes
        if kind == 2 {
            crate::plugins::KNOWN.with(|k| k.set(Some(None)));
        }
        let mut later = opened;
        later.tracks[0].auto.params[0].env.clear();
        let look = later.tracks[0].lane_look(&later.tracks[0].auto.params[0]);
        crate::plugins::KNOWN.with(|k| k.set(None));
        match kind {
            0 | 2 => assert_eq!((look.min, look.max), knob, "cleared, {}", why()),
            3 => assert_eq!((look.min, look.max), (1.0, 50.0), "cleared, {}", why()),
            _ => assert!(look.min.is_finite() && look.max.is_finite() && look.max <= p.reach.map_or(p.max, |r| r.1).max(0.5), "cleared, {look:?} {}", why()),
        }
    }
    assert!(grew > 300 && curved > 300 && stored > 50 && free > 100, "{grew} grew, {curved} kept a curve, {stored} got one stored as it was cut, {free} had one to the new keyframe");
}

/// ISSUES #1013: a curve whose handles point past the old range, but which itself stays inside, is left
/// as it is when the range grows; one that was cut plays on as it was, and a keyframe dropped with the
/// mouse stays the selected one.
#[test]
fn issue1013_a_curve_that_was_never_cut_stays() {
    let bent = |dv: f32| crate::curves::Handles { on: true, broken: true, in_dt: -1.0, in_dv: dv, out_dt: 1.0, out_dv: dv, hold: false };
    let lane = |dv: f32| {
        let mut s = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &[(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (9.0, 0.0)]).0;
        let p = &mut s.tracks[0].auto.params[0];
        (p.min, p.max, p.hs) = (-40.0, 20.0, vec![bent(dv), bent(dv), Default::default(), Default::default()]);
        s
    };
    let peak = |s: &crate::session::Session| s.tracks[0].auto.params[0].played().iter().fold(f32::MIN, |m, k| m.max(k.1));
    for (dv, was) in [(25.0, 18.75), (60.0, 20.0)] {
        let mut s = lane(dv);
        assert!((peak(&s) - was).abs() < 0.2, "{dv}: {}", peak(&s));
        let hs = s.tracks[0].auto.params[0].hs.clone();
        crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.gain_db", "keyframe": [8.0, -50.0]})).expect("added");
        let p = &s.tracks[0].auto.params[0];
        assert_eq!((p.min, p.max), (-60.0, 24.0));
        assert!((peak(&s) - was).abs() < 0.2, "{dv}: {} now", peak(&s));
        assert_eq!(p.hs[..2] == hs[..2], dv < 30.0, "{dv}: the curve itself stays where it was not cut");
    }
}

/// ISSUES #1014: a lane in Hz of an old Bit Crusher whose range in the file is no number plays as it was
/// drawn, not in the range of the Rate Divide that took the setting's place.
#[test]
fn issue1014_a_damaged_lane_in_hz_stays_in_hz() {
    for (lo, hi) in [(0.0, f32::INFINITY), (f32::NAN, f32::NAN)] {
        let mut s = old_rate_session(&[(0.0, 8000.0), (1.0, 4000.0)]);
        let p = &mut s.tracks[0].auto.params[0];
        (p.min, p.max) = (lo, hi);
        s.sanitize_loaded();
        assert_eq!(first_lane(&s), ("Bit Crusher: sample_rate".to_string(), 0.0, 8000.0, vec![8000.0, 4000.0]));
        assert_eq!(s.tracks[0].auto.params[0].played(), [(0.0, 8000.0), (1.0, 4000.0)]);
    }
}

/// ISSUES #1016: how far a plug-in's setting goes is kept up to date with a lane that has keyframes too:
/// cleared in a later session, before the plug-in is found, it is that, not what a wrong value or a guess
/// made of it.
#[test]
fn issue1016_a_lane_remembers_how_far_its_plugin_goes() {
    let key = serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframe": [1.0, 20.0]});
    for (wrong, one_more) in [(true, true), (true, false), (false, true), (false, false)] {
        // while the plug-in is missing: a mistyped value, or just a keyframe on the guessed range
        crate::plugins::KNOWN.with(|k| k.set(Some(None)));
        let mut s = divide_session(2.0);
        (s.tracks[0].auto.params[0].min, s.tracks[0].auto.params[0].max) = (0.0, 1.0);
        let first = if wrong { 5000.0 } else { 0.5 };
        crate::mcp::op_set_automation(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframes": [[0.0, first]]})).expect("drawn");
        assert_eq!(s.tracks[0].auto.params[0].max, f32::max(first, 2.0));
        // it is found, and the session saved, with or without a keyframe more
        crate::plugins::KNOWN.with(|k| k.set(None));
        if one_more {
            crate::mcp::op_add_keyframe(&mut s, &key).expect("added");
        }
        let mut h = opened_before_the_scan(s, "reach1016");
        let s = h.app.session.as_mut().unwrap();
        assert!(!s.tracks[0].auto.params[0].env.is_empty());
        s.tracks[0].auto.params[0].env.clear();
        assert_eq!((first_lane(s).1, first_lane(s).2), (1.0, 50.0), "wrong value {wrong}, one more {one_more}");
        assert_eq!(click_ends(s), (50.0, 1.0));
        crate::plugins::KNOWN.with(|k| k.set(None));
    }
}

/// ISSUES #1017: a lane with keyframes grows as far as its knob goes, not to a value typed past that.
#[test]
fn issue1017_a_typed_value_does_not_stretch_a_drawn_lane() {
    let eq = |db: f32| {
        let mut e = crate::tests_app::effect_named("Parametric Equalizer");
        assert!(e.set_auto_param("bands.1.gain_db", db));
        e
    };
    let (mut s, _) = lane_session(&eq(96.0), "bands.1.gain_db", &[(0.0, -10.0), (1.0, 10.0)]);
    let p = &mut s.tracks[0].auto.params[0];
    (p.min, p.max) = (-60.0, 24.0);
    let a = &mut s.tracks[0].auto;
    (a.param, a.sel) = (2, "fx.0.bands.1.gain_db".into());
    crate::lanes::add_key(&mut s.tracks[0], 2.0, 5.0);
    s.tracks[0].rack[0].effect = eq(0.0);
    assert_eq!(first_lane(&s), ("bands.1.gain_db".to_string(), -60.0, 24.0, vec![-10.0, 10.0, 5.0]));
    // without keyframes, and for its first one, the lane reaches the value
    s.tracks[0].rack[0].effect = eq(96.0);
    s.tracks[0].auto.params[0].env.clear();
    assert_eq!(first_lane(&s).2, 96.0);
    crate::lanes::add_key(&mut s.tracks[0], 0.0, 96.0);
    assert_eq!((first_lane(&s).2, first_lane(&s).3), (96.0, vec![96.0]));
}

/// ISSUES #1015: whatever numbers a session file holds, the session it opens as can be saved and opened
/// again: none in it is infinite or no number. Each number of a full session in turn is one far too large.
#[test]
fn issue1015_a_damaged_session_opens_again_once_saved() {
    use crate::session::{Session, TrackSend};
    let mut s = Session::new("odd", 48_000, 2);
    for e in crate::dsp::Effect::all_defaults().into_iter().step_by(9) {
        s.tracks[0].rack.push(crate::dsp::EffectSlot::new(e));
    }
    s.tracks[1].rack.push(crate::dsp::EffectSlot::new(crate::dsp::Effect::Plugin { id: "not-here".into(), name: "Gone".into(), params: vec![("knob".into(), 0.5)], state: None }));
    // one kept from an imported session (ISSUES #1028)
    s.tracks[1].rack.push(crate::dsp::EffectSlot::new(crate::dsp::Effect::Imported { name: "Other".into(), params: vec![("x".into(), 0.5)] }));
    let id = s.id();
    let handles = vec![crate::curves::Handles::smooth(0.1, 0.1); 2];
    let clip = crate::session::Clip { env: vec![(0.0, -1.0), (1.0, 0.0)], pan_env: vec![(0.0, -0.5), (1.0, 0.5)], fade_in: 0.1, ..crate::session::Clip::test(id, 1, 0.5, 4.0) };
    s.tracks[0].clips.push(clip);
    let c = &mut s.tracks[0].clips[0].curves;
    (c.env_h, c.pan_h, c.fin_pts, c.fin_h) = (handles.clone(), handles.clone(), vec![(0.5, 0.5)], handles[..1].to_vec());
    for t in &mut s.tracks {
        (t.vol_env, t.auto.vol_h) = (vec![(0.0, -3.0), (1.0, 0.0)], handles.clone());
        (t.auto.pan_env, t.auto.pan_h) = (vec![(0.0, -0.3), (1.0, 0.0)], handles.clone());
        t.send = TrackSend { on: true, level_db: -6.0, ..Default::default() };
    }
    for (env, shown) in [(vec![(0.0, 0.25), (1.0, 0.75)], true), (vec![], true)] {
        let i = s.tracks[1].auto.param_mut(if env.is_empty() { "fx.0.p.1" } else { "fx.0.p.0" }, "Gone: knob", "Gone", 0.0, 2.0);
        let p = &mut s.tracks[1].auto.params[i];
        (p.hs, p.env, p.shown, p.reach) = (if env.is_empty() { vec![] } else { handles.clone() }, env, shown, Some((0.0, 1.0)));
    }
    s.master.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 1.0 })];
    s.master.vol_env = vec![(0.0, 0.0), (1.0, -3.0)];
    s.master.vol_h = handles;
    s.markers = vec![crate::session::Marker { name: "M".into(), time: 1.0, duration: 0.5 }];
    s.group_tracks(&[s.tracks[0].id]);
    let json = |s: &Session| crate::app::session_json(s, &s.tracks, &["a.wav".into()], std::path::Path::new("."));
    let good = json(&s);
    fn numbers(v: &serde_json::Value, at: String, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Number(_) => out.push(at),
            serde_json::Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| numbers(x, format!("{at}/{i}"), out)),
            serde_json::Value::Object(o) => o.iter().for_each(|(k, x)| numbers(x, format!("{at}/{k}"), out)),
            _ => {}
        }
    }
    let mut all = vec![];
    numbers(&good, String::new(), &mut all);
    assert!(all.len() > 200 && all.iter().any(|p| p.ends_with("/before/1")), "{all:?}");
    // opened as the app does it: see `try_load_session`
    let open = |v: &serde_json::Value| -> Option<Session> {
        crate::app::check_session_parts(v).ok()?;
        let part = |k: &str| v[k].clone();
        let mut s = Session::new("back", 48_000, 0);
        s.master_db = v["master_db"].as_f64()? as f32;
        (s.markers, s.master, s.metronome) = (serde_json::from_value(part("markers")).ok()?, serde_json::from_value(part("master")).ok()?, serde_json::from_value(part("metronome")).ok()?);
        (s.tracks, s.track_groups) = (serde_json::from_value(part("tracks")).ok()?, serde_json::from_value(part("track_groups")).unwrap_or_default());
        s.sanitize_loaded();
        s.normalize_track_groups();
        Some(s)
    };
    let (mut opened, mut lost) = (0, vec![]);
    for at in &all {
        for odd in [serde_json::json!(1e39), serde_json::json!(-1e39)] {
            let mut v = good.clone();
            *v.pointer_mut(at).unwrap() = odd;
            // (a whole number can't be one: refused at once, as ever)
            let Some(s) = open(&v) else { continue };
            opened += 1;
            if let Err(e) = crate::app::check_session_parts(&json(&s)) {
                lost.push(format!("{at}: {e}"));
            }
        }
    }
    assert!(opened > 200, "{opened}");
    assert!(lost.is_empty(), "{} can't be opened again:\n{}", lost.len(), lost.join("\n"));
}

/// ISSUES #1027: a number too large for one (infinity) in a session file plays on as it did, never louder:
/// an envelope goes to the end of its range on that side, and a level or a setting of minus infinity is the
/// lowest there is.
#[test]
fn issue1027_a_damaged_number_gets_no_louder() {
    use crate::curves::{Handles, bake_within};
    use crate::session::{Session, env_db};
    const INF: f32 = f32::INFINITY;
    let curved = || vec![Handles::smooth(0.3, 2.0), Handles::default(), Handles::smooth(0.2, -1.0)];
    // (the middle keyframe's value, the handles)
    for (odd, hs) in [(-INF, vec![]), (INF, vec![]), (-INF, curved()), (INF, curved()), (f32::NAN, curved())] {
        let (env, pan) = (vec![(0.0, -3.0), (2.0, odd), (4.0, -6.0)], vec![(0.0, -0.3), (2.0, odd), (4.0, 0.2)]);
        let mut s = Session::new("S", 48_000, 1);
        let id = s.id();
        s.tracks[0].clips.push(crate::session::Clip { env: env.clone(), pan_env: pan.clone(), ..crate::session::Clip::test(id, 0, 0.0, 9.0) });
        let c = &mut s.tracks[0].clips[0].curves;
        (c.env_h, c.pan_h) = (hs.clone(), hs.clone());
        (s.master.vol_env, s.master.vol_h) = (env.clone(), hs.clone());
        let t = &mut s.tracks[0];
        (t.vol_env, t.auto.vol_h, t.auto.pan_env, t.auto.pan_h) = (env.clone(), hs.clone(), pan.clone(), hs.clone());
        for (key, v) in [("mute", 1.0), ("rack.in", -3.0), ("rack.out", -6.0), ("rack.mix", 0.4)] {
            let i = t.lane_for(key).unwrap();
            (t.auto.params[i].env, t.auto.params[i].hs) = (vec![(0.0, v), (2.0, odd), (4.0, v)], hs.clone());
        }
        let played = |s: &Session| -> Vec<(String, Vec<(f64, f32)>)> {
            let (t, c) = (&s.tracks[0], &s.tracks[0].clips[0]);
            let mut v = vec![
                ("master".to_string(), bake_within(&s.master.vol_env, &s.master.vol_h, 0.01, -96.0, 15.0)),
                ("volume".into(), bake_within(&t.vol_env, &t.auto.vol_h, 0.01, -96.0, 15.0)),
                ("pan".into(), bake_within(&t.auto.pan_env, &t.auto.pan_h, 0.001, -1.0, 1.0)),
                ("clip volume".into(), c.baked_env(0.01)),
                ("clip pan".into(), c.baked_pan(0.001)),
            ];
            v.extend(t.auto.params.iter().map(|p| (p.key.clone(), p.played())));
            v
        };
        let before = played(&s);
        s.sanitize_loaded();
        for ((name, was), (_, now)) in before.iter().zip(played(&s)) {
            // (with curves, the stretch to the last keyframe played as no number to its very end, and so did
            // what follows; that keyframe is a number, and plays as one)
            let end = if hs.is_empty() || name == "mute" { 9.0 } else { 4.0 };
            let top = |env: &[(f64, f32)]| env.iter().filter(|k| k.0 < end - 1e-6).fold(f32::MIN, |m, k| m.max(k.1));
            assert!(top(&now) <= top(was) + 1e-3, "{name} with {odd}: {} at most, {} now", top(was), top(&now));
            for at in (0..=500).map(|k| k as f64 * 0.01 + 0.003).filter(|t| *t < end - 0.01) {
                let (a, b) = (env_db(was, at), env_db(&now, at));
                let near = if name.contains("pan") || name == "mute" || name == "rack.mix" { 0.005 } else { 0.15 };
                assert!((a - b).abs() <= near, "{name} with {odd} and {} handles at {at} s: {a} before, {b} now", hs.len());
            }
        }
        s.each_envelope(&mut |e, h, _| assert!(e.iter().all(|k| k.1.is_finite()) && h.iter().all(|h| h.in_dv.is_finite() && h.out_dv.is_finite())));
    }
    // levels, each at minus infinity: as quiet as it gets
    let mut s = Session::new("S", 48_000, 1);
    let id = s.id();
    s.tracks[0].clips.push(crate::session::Clip { gain_db: -INF, ..crate::session::Clip::test(id, 0, 0.0, 9.0) });
    (s.master_db, s.metronome.volume_db, s.master.fx.in_db) = (-INF, -INF, -INF);
    let t = &mut s.tracks[0];
    (t.volume_db, t.send.level_db, t.fx.in_db, t.fx.out_db, t.fx.mix) = (-INF, -INF, -INF, -INF, -INF);
    t.rack.push(crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -INF }));
    s.sanitize_loaded();
    let t = &s.tracks[0];
    for (name, db) in [("master", s.master_db), ("click", s.metronome.volume_db), ("track", t.volume_db)] {
        assert_eq!(db, crate::session::TRACK_DB_MIN, "{name}");
    }
    for (name, db) in [("master rack", s.master.fx.in_db), ("send", t.send.level_db), ("in", t.fx.in_db), ("out", t.fx.out_db), ("clip", t.clips[0].gain_db)] {
        assert_eq!(db, -96.0, "{name}");
    }
    assert_eq!(t.fx.mix, 0.0);
    let gain = |e: &crate::dsp::Effect| if let crate::dsp::Effect::Amplify { gain_db } = e { *gain_db } else { 0.0 };
    assert!(gain(&t.rack[0].effect) <= -60.0);
    // and an infinite one is no level to play
    assert_eq!(gain(&crate::dsp::Effect::Amplify { gain_db: INF }.sanitized()), gain(&crate::dsp::Effect::all_defaults().into_iter().find(|e| e.name() == "Amplify").unwrap()));
}

/// ISSUES #1041: an EQ's band past those a new one has is repaired as the others: cut as far as it goes
/// where it was at minus infinity, and never at an infinite gain.
#[test]
fn issue1041_every_band_is_repaired() {
    use crate::dsp::Effect;
    let new = |name: &str| Effect::all_defaults().into_iter().find(|e| e.name() == name).unwrap();
    for (name, list, field) in [("Graphic Equalizer", "gains", ""), ("Parametric Equalizer", "bands", ".gain_db")] {
        for n in [20, 30] {
            let mut e = new(name);
            match &mut e {
                Effect::GraphicEq { gains, .. } => gains.resize(n, 0.0),
                Effect::ParametricEq { bands, .. } => bands.resize(n, bands[0]),
                _ => unreachable!(),
            }
            let path = |i: usize| format!("{list}.{i}{field}");
            let (lo, usual) = new(name).auto_params().into_iter().find(|p| p.0 == path(0)).map(|p| (p.3, p.2)).unwrap();
            for (odd, want) in [(f32::NEG_INFINITY, lo), (f32::INFINITY, usual), (f32::NAN, usual)] {
                for i in [0, n - 1] {
                    let mut e = e.clone();
                    *e.num_mut(&path(i)).unwrap() = odd;
                    let mut safe = e.sanitized();
                    assert_eq!(*safe.num_mut(&path(i)).unwrap(), want, "{name}, {n} bands, {} at {odd}", path(i));
                }
            }
            assert!(lo < usual && usual <= 0.0, "{name}: {lo} and {usual}");
        }
    }
}

/// ISSUES #1026: a plug-in's setting that is no number keeps its place, which is what lanes name it by. It
/// is the plug-in's default, or never sent while nobody knows that.
#[test]
fn issue1026_a_damaged_setting_keeps_its_place() {
    use crate::dsp::{Effect, EffectSlot};
    let of = |id: &str, params: &[(&str, f32)], state: Option<Vec<u8>>| Effect::Plugin { id: id.into(), name: "Synth".into(), params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(), state };
    let params = |e: &Effect| if let Effect::Plugin { params, .. } | Effect::Imported { params, .. } = e { params.clone() } else { vec![] };
    let mut s = crate::session::Session::new("S", 48_000, 1);
    let t = &mut s.tracks[0];
    t.rack.push(EffectSlot::new(of("gone:synth", &[("cutoff", f32::INFINITY), ("resonance", 0.3), ("level", 0.5)], None)));
    let i = t.auto.param_mut("fx.0.p.1", "Synth: resonance", "Synth", 0.0, 1.0);
    t.auto.params[i].env = vec![(0.0, 0.1), (1.0, 0.2)];
    s.sanitize_loaded();
    let t = &s.tracks[0];
    let e = &t.rack[0].effect;
    assert_eq!(params(e).iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["cutoff", "resonance", "level"]);
    assert_eq!(t.setting("fx.0.p.1").unwrap().1.label, "Synth: resonance");
    // not the person's own, so it is not sent, and nobody knows it
    assert_eq!(crate::plugins::given(&params(e)).collect::<Vec<_>>(), [("resonance", 0.3), ("level", 0.5)]);
    assert!(e.auto_params()[0].2.is_nan());
    // saved and opened, it still is none
    let back: Effect = serde_json::from_str(&serde_json::to_string(e).unwrap()).unwrap();
    assert_eq!(params(&back), params(e));
    // a plug-in that is there: its default; with a saved state, what that says
    let known = crate::plugins::builtin_list().into_iter().find(|p| crate::plugins::info(&p.id).is_some_and(|i| !i.params.is_empty())).unwrap();
    let info = crate::plugins::info(&known.id).unwrap();
    let first = &info.params[0];
    let odd = of(&known.id, &[(first.id, f32::NEG_INFINITY)], None).sanitized();
    assert_eq!(params(&odd)[0].1, first.default);
    let odd = of(&known.id, &[(first.id, f32::NEG_INFINITY)], Some(vec![1])).sanitized();
    assert_eq!(params(&odd)[0].1, crate::plugins::NOT_SET);
    assert!(odd.auto_params()[0].2.is_nan(), "not shown as the default (ISSUES #1042)");
    assert_eq!(crate::craftfx::saved_value(&known.id, &params(&odd), first.id, 48_000.0), None);
    let played = crate::plugins::PluginProc::new(&known.id, &params(&odd), None, 48_000.0);
    assert_eq!(played.param(first.id), Some(first.default), "{}", known.id);
    // one kept from an imported session too (ISSUES #1028)
    let kept = Effect::Imported { name: "Other".into(), params: vec![("x".into(), f32::INFINITY), ("y".into(), 0.5)] }.sanitized();
    assert_eq!(params(&kept), [("x".to_string(), 0.0), ("y".to_string(), 0.5)]);
}

/// A stand-in plug-in with one setting, cutoff (0 to 1, usually 1), which its saved state holds in tenths.
struct Synth(f32);

impl Synth {
    /// A damaged session's effect of it: cutoff is no number, and `state` is its saved state.
    fn damaged(state: Option<Vec<u8>>) -> Effect {
        Effect::Plugin { id: "clap:synth".into(), name: "Synth".into(), params: vec![("cutoff".to_string(), 1e39f64 as f32)], state }
    }

    /// From now on it is there, or is missing.
    fn there(yes: bool) {
        let about = Synth::about();
        crate::plugins::KNOWN.with(|k| k.set(Some(yes.then_some(about))));
        crate::plugins::MAKE.with(|m| m.set(yes.then_some(|| Box::new(Synth(1.0)) as Box<dyn soundcraft_dsp::Plugin>)));
    }

    fn about() -> &'static soundcraft_dsp::PluginInfo {
        static INFO: std::sync::OnceLock<soundcraft_dsp::PluginInfo> = std::sync::OnceLock::new();
        INFO.get_or_init(|| {
            let of = crate::plugins::info("lofi").expect("a plug-in");
            let cutoff = soundcraft_dsp::ParamInfo { id: "cutoff", name: "Cutoff", min: 0.0, max: 1.0, default: 1.0, ..of.params[0].clone() };
            soundcraft_dsp::PluginInfo { id: "clap:synth", name: "Synth", params: Box::leak(Box::new([cutoff])), ..of.clone() }
        })
    }
}

impl soundcraft_dsp::Plugin for Synth {
    fn info(&self) -> &'static soundcraft_dsp::PluginInfo {
        Synth::about()
    }
    fn prepare(&mut self, _: f32, _: usize, _: usize) {}
    fn reset(&mut self) {}
    fn set_param(&mut self, id: &str, v: f32) -> bool {
        self.0 = v;
        id == "cutoff"
    }
    fn param(&self, id: &str) -> Option<f32> {
        (id == "cutoff").then_some(self.0)
    }
    fn process(&mut self, _: &mut [Vec<f32>], _: usize) {}
    fn load_state(&mut self, data: &[u8]) -> bool {
        self.0 = f32::from(data[0]) / 10.0;
        true
    }
}

/// ISSUES #1039: a playing plug-in whose setting goes back to not set (an undo) plays what a fresh one plays,
/// as the export does: its saved state's value, or its default.
#[test]
fn issue1039_a_setting_not_set_again_plays_as_in_a_fresh_one() {
    use crate::dsp::Processor;
    let _real = crate::tests::OnDrop(|| {
        crate::plugins::KNOWN.with(|k| k.set(None));
        crate::plugins::MAKE.with(|m| m.set(None));
    });
    Synth::there(false);
    for (state, plays) in [(Some(vec![2]), 0.2), (None, 1.0)] {
        let e = Synth::damaged(state.clone()).sanitized();
        let Effect::Plugin { id, params, .. } = &e else { unreachable!() };
        assert_eq!(params[0].1, crate::plugins::NOT_SET);
        Synth::there(true);
        let fresh = || crate::plugins::PluginProc::new(id, params, state.as_deref(), 48_000.0);
        let mut live = fresh();
        assert_eq!(live.param("cutoff"), Some(plays));
        let mut moved = e.clone();
        assert!(moved.set_auto_param("p.0", 0.9) && live.update(&moved));
        assert_eq!(live.param("cutoff"), Some(0.9));
        assert!(live.update(&e));
        assert_eq!(live.param("cutoff"), fresh().param("cutoff"), "with the state {state:?}");
        Synth::there(false);
    }
}

/// ISSUES #1042: a plug-in's damaged setting is shown, and kept by a new keyframe, at what it plays. While the
/// plug-in is missing nobody knows that, so no keyframe is made of it; a scan that finds it says it, which
/// is no change to the session.
#[test]
fn issue1042_a_damaged_setting_is_what_its_plugin_plays() {
    let _real = crate::tests::OnDrop(|| {
        crate::plugins::KNOWN.with(|k| k.set(None));
        crate::plugins::MAKE.with(|m| m.set(None));
    });
    let value = |h: &crate::tests_app::Harness| {
        let t = &h.app.session.as_ref().unwrap().tracks[0];
        let (now, can) = (crate::lanes::edited_now(t, 1.0), crate::lanes::lane_tool_states(t, &1.0).add_enabled());
        assert_eq!(now.is_some(), can);
        now
    };
    for (state, plays) in [(Some(vec![2]), 0.2), (None, 1.0)] {
        for there in [true, false] {
            let mut e = Synth::damaged(state.clone());
            assert!(e.set_auto_param("p.0", 0.625));
            let mut s = lane_session(&e, "p.0", &[]).0;
            let a = &mut s.tracks[0].auto;
            (a.param, a.sel, a.params[0].shown) = (2, "fx.0.p.0".into(), true);
            (a.params[0].min, a.params[0].max) = (0.0, 1.0);
            s.tracks[0].clips.clear();
            let d = crate::tests_app::test_dir("unset1042");
            let path = d.join("s.acsession");
            let mut h = crate::tests_app::Harness::new(false, true);
            s.path = Some(path.clone());
            h.app.session = Some(s);
            h.app.save_session(false);
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(text.matches("0.625").count(), 1);
            std::fs::write(&path, text.replace("0.625", "1e39")).unwrap();
            Synth::there(there);
            let mut h = crate::tests_app::Harness::new(false, false);
            h.app.try_load_session(&path).expect("opens");
            let _ = std::fs::remove_dir_all(&d);
            if !there {
                let steps = h.app.session_hist.len();
                assert_eq!(value(&h), None);
                // (nor of a lane whose slot holds another effect now)
                let mut t = h.app.session.as_ref().unwrap().tracks[0].clone();
                t.rack[0] = EffectSlot::new(Effect::Amplify { gain_db: 3.0 });
                assert!(crate::lanes::edited_now(&t, 1.0).is_none() && !crate::lanes::lane_tool_states(&t, &1.0).add_enabled());
                h.app.mode = crate::app::Mode::Multitrack;
                h.frames(3);
                h.app.session.as_mut().unwrap().tracks[0].mute = true;
                h.app.session_push("Mute");
                h.app.undo();
                h.app.session.as_mut().unwrap().mark_saved();
                // found now: shown, in the undo steps too, and the session is as saved
                Synth::there(true);
                h.app.scan_plugins(true);
                assert!(!h.app.session.as_ref().unwrap().unsaved());
                assert_eq!(h.app.session_hist.len(), steps + 1);
                h.app.redo();
                assert!(h.app.session.as_ref().unwrap().tracks[0].mute);
                assert_eq!(value(&h), Some(plays));
                h.app.undo();
            }
            h.frames(2);
            assert!(!h.app.session.as_ref().unwrap().unsaved());
            assert_eq!(value(&h), Some(plays), "there {there}, state {state:?}");
            crate::plugins::KNOWN.with(|k| k.set(None));
            crate::plugins::MAKE.with(|m| m.set(None));
        }
    }
}

/// ISSUES #1029: a script's keyframe on a curve that leaves the lane's old range is a move to its value and
/// back, between the two keyframes there were, not a dip of a few milliseconds.
#[test]
fn issue1029_a_keyframe_on_a_cut_curve_is_no_spike() {
    let bent = |dv: f32| crate::curves::Handles { on: true, broken: false, in_dt: -1.0, in_dv: -dv, out_dt: 1.0, out_dv: dv, hold: false };
    for asked in [-30.0f32, 22.0] {
        let mut s = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &[(0.0, 0.0), (4.0, 0.0)]).0;
        let p = &mut s.tracks[0].auto.params[0];
        (p.min, p.max, p.hs) = (-40.0, 20.0, vec![bent(60.0), bent(-60.0)]);
        crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.gain_db", "keyframe": [2.0, asked]})).expect("added");
        let p = &s.tracks[0].auto.params[0];
        assert_eq!(p.env, [(0.0, 0.0), (2.0, asked), (4.0, 0.0)]);
        let played = p.played();
        let at = |t: f64| crate::session::env_db(&played, t);
        assert!((at(1.8) - asked).abs() < 12.0 && (at(2.2) - asked).abs() < 12.0, "{asked}: {} and {}", at(1.8), at(2.2));
        assert!(played.iter().all(|k| k.1 <= asked.max(20.0) + 0.01), "{asked}: {played:?}");
        // one already there takes the new value, and its curves stay in reach too
        crate::mcp::op_add_keyframe(&mut s, &serde_json::json!({"track": 0, "param": "fx.0.gain_db", "keyframe": [0.0, 10.0]})).expect("changed");
        assert_eq!(s.tracks[0].auto.params[0].env, [(0.0, 10.0), (2.0, asked), (4.0, 0.0)]);
    }
}

/// ISSUES #1040: a keyframe put on the line leaves the curves beside it as they are where they stay in the
/// old range, however far their handles reach; also a handle longer than its stretch.
#[test]
fn issue1040_a_keyframe_leaves_the_curves_beside_it() {
    let bent = |dt: f64, dv: f32| crate::curves::Handles { on: true, broken: true, in_dt: -dt, in_dv: dv, out_dt: dt, out_dv: dv, hold: false };
    for (env, hs, t, top) in [
        (vec![(0.0, 0.0), (10.0, 0.0)], vec![bent(3.0, 25.0), bent(3.0, 25.0)], 5.0, 25.0),
        (vec![(0.0, 0.0), (1.5, 0.0), (9.0, 0.0)], vec![bent(3.0, 50.0), Default::default(), Default::default()], 1.0, 50.0),
    ] {
        let mut s = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &env).0;
        let p = &mut s.tracks[0].auto.params[0];
        (p.min, p.max, p.hs) = (-40.0, 20.0, hs.clone());
        let a = &mut s.tracks[0].auto;
        (a.param, a.sel) = (2, a.params[0].key.clone());
        let v = crate::lanes::edited_now(&s.tracks[0], t).unwrap();
        crate::lanes::add_key(&mut s.tracks[0], t, v);
        let p = &s.tracks[0].auto.params[0];
        assert_eq!(p.env.len(), env.len() + 1);
        assert!(p.min < -40.0, "the range grew");
        assert_eq!(p.hs[0].out_dv, top, "the handle is the person's");
    }
}

/// ISSUES #1030: the keyframe the lane's Add tool puts in is the one selected, so Delete takes that one
/// whatever came before it: here the first stretch of an older session's lane is stored as it was cut.
#[test]
fn issue1030_the_add_tool_selects_its_keyframe() {
    let mut h = guessed_lane(&[(0.0, -18.0), (4.0, 0.0), (10.0, -9.0)]);
    let bent = crate::curves::Handles { on: true, broken: false, in_dt: -1.0, in_dv: 30.0, out_dt: 1.0, out_dv: -30.0, hold: false };
    let s = h.app.session.as_mut().unwrap();
    s.tracks[0].auto.params[0].hs = vec![bent, Default::default(), Default::default()];
    (s.tracks[0].auto.lane_h, s.cursor) = (140.0, 12.0);
    h.app.session_push("Ready");
    h.frames(3);
    let env = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].auto.params[0].env.clone();
    let target = crate::lanes::edited_target(&h.app.session.as_ref().unwrap().tracks[0]);
    h.app.multi_drag.key_sel.only(target, 2);
    // the tool, from the right: the one after it can do nothing here
    let lane = h.app.multi_drag.lane_places[0].expect("open");
    let header = h.app.prefs.track_header_w;
    for k in 0..40 {
        if env(&h).len() > 3 {
            break;
        }
        h.click(egui::pos2(lane.left() - header + 190.0 - 5.0 * k as f32, lane.bottom() - 14.0));
        h.frames(1);
    }
    let e = env(&h);
    assert!(e.len() > 4, "the first stretch is stored as it was cut: {e:?}");
    assert_eq!((e.last().unwrap().0, h.app.multi_drag.key_sel.idx.clone()), (12.0, vec![e.len() - 1]));
    let ctx = h.ctx.clone();
    h.app.exec("edit.delete", &ctx).expect("Delete");
    assert_eq!(env(&h), e[..e.len() - 1], "the one added went, and no other");
}

/// Blocks of `h`'s engine as the device plays them: the most allocations in one of them.
fn allocations_played(h: &crate::tests_app::Harness, blocks: usize) -> usize {
    let mut s = h.app.engine.lock();
    (0..blocks).map(|_| crate::alloc_count::count(|| s.render(512)).1).max().unwrap_or(0)
}

/// ISSUES #911, #927: no block the device plays works a room out, in the effect or in craft's rack
/// plug-in: not the first ones after Play or after a Stop, nor those after the room changed while it
/// plays. (By the thread's own work, as craft's reverb takes no memory for its impulse: a count of
/// allocations doesn't see it.)
#[test]
fn issue911_no_block_played_works_a_room_out() {
    let menu = |kind| Effect::ConvolutionReverb { kind, mix: 0.5 };
    let plug = |size| rack_plugin("craft:convolution_reverb", &[("impulse", 3.0), ("room_size", size)]);
    for (name, rooms) in [("the effect", [menu(4), menu(3), menu(2)]), ("the plug-in", [plug(100.0), plug(80.0), plug(90.0)])] {
        let mut h = crate::tests_app::Harness::new(false, false);
        h.tone_file(48_000, 2, 60.0);
        h.app.cur_mut().unwrap().rack = vec![EffectSlot::new(rooms[0].clone())];
        let blocks = |h: &crate::tests_app::Harness, n: usize| {
            let mut s = h.app.engine.lock();
            let mut work: Vec<u64> = (0..n)
                .map(|_| {
                    let t = thread_work();
                    s.render(256);
                    thread_work() - t
                })
                .collect();
            work.sort_unstable();
            work
        };
        h.app.play();
        let steady = blocks(&h, 41)[20];
        h.app.stop();
        // (what the quickest of the rooms takes to work out)
        let build = rooms.iter().map(|e| { let t = thread_work(); drop(e.make(RATE)); thread_work() - t }).min().unwrap();
        assert!(build > steady * 6, "(working a room out is no block's work: {build}, {steady})");
        let most = |h: &crate::tests_app::Harness, n: usize, when: &str| {
            let worst = *blocks(h, n).last().unwrap();
            assert!(worst < (steady + build) / 6, "{name}, {when}: a block took {worst}, a usual one {steady}, a room {build}");
        };
        for when in ["Play", "Play after a Stop"] {
            h.app.play();
            most(&h, 8, when);
            h.app.stop();
        }
        h.app.play();
        for e in &rooms[1..] {
            h.app.cur_mut().unwrap().rack[0].effect = e.clone();
            h.app.sync_engine();
            most(&h, 24, "the room changed while it plays");
        }
        h.app.stop();
    }
}

/// ISSUES #922: a file of one or six channels played from another place than it stopped at (the
/// effects are emptied then): its first block makes no effect anew.
#[test]
fn issue922_play_from_another_place_makes_nothing_anew() {
    for channels in [1usize, 6] {
        let mut h = crate::tests_app::Harness::new(false, false);
        h.tone_file(48_000, channels, 30.0);
        h.app.cur_mut().unwrap().rack = ["Reverb", "Loudness Meter", "Hard Limiter"].map(|n| EffectSlot::new(effect_named(n))).to_vec();
        h.app.play();
        allocations_played(&h, 4);
        h.app.stop();
        h.app.cur_mut().unwrap().cursor = 9.0;
        h.app.play();
        assert_eq!(allocations_played(&h, 4), 0, "{channels} channels");
        h.app.stop();
    }
}

/// The effect of the open dialog.
fn in_dialog(h: &crate::tests_app::Harness) -> Effect {
    match &h.app.dialog {
        Some(crate::app::Dialog::Effect { effect, .. }) => effect.clone(),
        _ => panic!("the effect's dialog is open"),
    }
}

/// ISSUES #920, #921, #923, #924: in the effects' own dialogs: a knob turned all the way up (or
/// down) stops where craft's effect does, and what does not play as stored is said there.
#[test]
fn issue921_the_dialogs_knobs_stop_where_craft_does() {
    use crate::fxcraft::{least, top};
    let mut h = crate::tests_app::Harness::new(false, false);
    h.tone_file(48_000, 2, 1.0);
    let flanger = Effect::ChorusFlanger { flanger: true, rate: 0.5, depth_ms: 3.0, feedback: 0.5, mix: 0.5 };
    for (e, label, path, end, up) in [
        (effect_named("Multiband Compressor"), "Low / Mid", "x1", top::LOW_MID_HZ, true),
        (effect_named("Multiband Compressor"), "Mid / High", "x2", top::MID_HIGH_HZ, true),
        (effect_named("DeEsser"), "Center Frequency", "freq", top::DEESS_HZ, true),
        (effect_named("DeEsser"), "Max Reduction", "reduction", top::DEESS_DB, true),
        (effect_named("DeEsser"), "Threshold", "threshold", top::DEESS_THRESHOLD.1, true),
        (effect_named("DeEsser"), "Threshold", "threshold", top::DEESS_THRESHOLD.0, false),
        (flanger, "Width", "depth_ms", top::FLANGER_MS, true),
        (Effect::ChorusFlanger { flanger: true, rate: 0.5, depth_ms: 3.0, feedback: 0.5, mix: 0.5 }, "Speed", "rate", least::CHORUS_HZ, false),
        (effect_named("Analog Delay"), "Delay", "time_ms", least::ANALOG_DELAY_MS, false),
        (effect_named("Guitar Suite"), "Cabinet", "cab_hz", top::CABINET_HZ, true),
        (Effect::SpectralRepair { cutoff_hz: None, mode: 1, amount: 0.8, reduce_db: 18.0 }, "Reduce By (max)", "reduce_db", top::NOISE_DB, true),
    ] {
        let name = e.name().to_string();
        h.app.dialog = Some(crate::app::Dialog::Effect { effect: e, preview: false });
        h.frames(3);
        // (the knob's own name is the last of them: a graph or a group of knobs may have it too)
        let at = h.painted_texts().into_iter().rfind(|t| t.0 == label).unwrap_or_else(|| panic!("{name}: the knob {label}")).1.center();
        let dial = at - egui::vec2(0.0, 45.0);
        h.drag_in_steps(dial, dial + egui::vec2(0.0, if up { -400.0 } else { 400.0 }), 20);
        let got = *in_dialog(&h).num_mut(path).unwrap();
        assert!((got - end).abs() < end.abs() * 0.002, "{name}: {label} turned all the way is {got}, craft's effect ends at {end}");
        h.app.dialog = None;
        h.frames(1);
    }
    h.app.dialog = Some(crate::app::Dialog::Effect { effect: effect_named("Scientific Filter"), preview: false });
    h.frames(3);
    let r = crate::tests_app::find_role(&mut h, egui::accesskit::Role::Slider, "Order (Butterworth)").expect("the order");
    h.drag_in_steps(r.left_center() + egui::vec2(8.0, 0.0), r.right_center() + egui::vec2(40.0, 0.0), 10);
    assert!(matches!(in_dialog(&h), Effect::ScientificFilter { order: top::SCIENTIFIC_ORDER, .. }), "{:?}", in_dialog(&h));
    // what is said
    let band = crate::dsp::EqBand { kind: FilterKind::Notch, freq: 50.0, gain_db: 0.0, q: 2.0, on: true };
    let curve = (0..9).map(|i| (50.0 * 2f32.powi(i), 0.0)).collect();
    for (e, said) in [
        (with(&effect_named("Multiband Compressor"), &[("x1", 1500.0)]), "stored as 1500 Hz and plays as 1000 Hz"),
        (Effect::ChorusFlanger { flanger: false, rate: 0.02, depth_ms: 3.0, feedback: 0.0, mix: 0.5 }, "stored as 0.02 Hz and plays as 0.05 Hz"),
        (with(&effect_named("Analog Delay"), &[("time_ms", 1.0)]), "stored as 1 ms and plays as 5 ms"),
        (Effect::ParametricEq { bands: vec![band], master_db: 0.0 }, "original equalizer"),
        (Effect::DeHum { freq: 100.0, harmonics: 3, q: 30.0 }, "original DeHummer"),
        (Effect::FftFilter { points: curve }, "original FFT Filter"),
    ] {
        h.app.dialog = Some(crate::app::Dialog::Effect { effect: e, preview: false });
        h.frames(3);
        // (a long note is painted over several lines)
        let texts = h.painted_texts().into_iter().map(|t| t.0.replace('\n', " ")).collect::<Vec<_>>();
        assert!(texts.iter().any(|t| t.contains(said)), "{said}: {texts:?}");
    }
}

/// ISSUES #925, #929, #955: in the dialog of an old session's Bit Crusher: the Rate Divide shown is
/// the one its rate in Hz plays, and moving it puts the divide in that setting's place.
#[test]
fn issue925_the_dialog_of_an_old_bit_crusher() {
    let params = [("bits", 6.0f32), ("sample_rate", 8000.0), ("noise", 30.0), ("mix", 100.0)].map(|(k, v)| (k.to_string(), v)).to_vec();
    let pi = crate::craftfx::info("craft:bitcrusher").unwrap().params.iter().find(|p| p.id == "rate_divide").unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.tone_file(48_000, 2, 1.0);
    h.app.dialog = Some(crate::app::Dialog::Effect { effect: Effect::Plugin { id: "lofi".into(), name: "Bit Crusher".into(), params, state: None }, preview: false });
    h.frames(3);
    let r = crate::tests_app::find_role(&mut h, egui::accesskit::Role::Slider, pi.name).expect("the Rate Divide");
    // (the value sits beside its slider, in the same row)
    let shown = |h: &mut crate::tests_app::Harness| h.painted_texts().into_iter().any(|t| t.0 == pi.format(6.0) && (t.1.center().y - r.center().y).abs() < 12.0 && t.1.left() > r.left());
    assert!(shown(&mut h), "8 kHz at 48 kHz is shown as {}: {:?}", pi.format(6.0), h.painted_texts());
    h.drag_in_steps(r.center(), r.right_center() + egui::vec2(40.0, 0.0), 10);
    let Effect::Plugin { params, .. } = in_dialog(&h) else { unreachable!() };
    assert_eq!(params.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["bits", "rate_divide", "noise", "mix"], "in its place");
    assert!((params[1].1 - pi.max).abs() < 0.01, "the divide itself: {params:?}");
}

/// ISSUES #930: the Plug-ins panel's look at a slot that plays (a just-inserted effect) builds
/// nothing under the engine's lock either.
#[test]
fn issue930_the_plugins_panel_builds_outside_the_lock() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(48_000, 2, 5.0);
    h.app.play();
    let seen = watch_lock(&h.app.engine);
    h.app.cur_mut().unwrap().rack = vec![EffectSlot::new(rack_plugin("craft:convolution_reverb", &[]))];
    assert!(h.app.with_live_proc(crate::rack::RackTarget::File(id), 0, true, |_| ()).is_some(), "(it plays)");
    crate::dsp::ON_MAKE.with(|m| *m.borrow_mut() = None);
    assert_eq!(*seen.borrow(), [("Convolution Reverb".to_string(), false)], "built once, the lock free");
    h.app.stop();
}

/// ISSUES #918: a second effect of the same kind put in front of a ringing one is the new one: the
/// running processor stays with its own slot.
#[test]
fn issue918_another_of_the_same_kind_in_front_takes_no_tail() {
    for name in ["Reverb Classic", "Reverb"] {
        let verb = |room: f32, mix: f32| EffectSlot::new(with(&effect_named(name), &[("room", room), ("mix", mix)]));
        let (ringing, dry) = (verb(0.9, 1.0), verb(0.1, 0.0));
        let ring = |slots: Option<&[EffectSlot]>| {
            let mut c = Chain::new(std::slice::from_ref(&ringing), RATE);
            c.process(&mut sine(400.0, -6.0, 24_000));
            if let Some(slots) = slots {
                c.update(slots, RATE);
            }
            let mut b = vec![vec![0.0f32; 9600]; 2];
            c.process(&mut b);
            rms_db(&b[0])
        };
        let (alone, both) = (ring(None), ring(Some(&[dry.clone(), ringing.clone()])));
        assert!(alone > -40.0 && (alone - both).abs() < 0.5, "{name}: {alone:.1} dB rings on, {both:.1} dB with another in front");
    }
}

/// ISSUES #916: a lane on a point of the Effects menu's FFT Filter, as the device plays it: every
/// curve comes from the effect builder (one asked for at a time), and it is the one heard.
#[test]
fn issue916_a_lanes_curves_come_from_the_builder() {
    let (e, path, from, to) = slow_settings().remove(0);
    let (s, data) = lane_session(&e, path, &[(0.0, from), (1.0, to)]);
    let mut l = LiveLane::new(&s, &data);
    let before = crate::dsp::builder_counts().0;
    let mut last = 0.0;
    for k in 0..180 {
        let (level, n) = l.block();
        assert!(k < 20 || n == 0, "block {k}: {n} allocations");
        last = level;
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    let asked = crate::dsp::builder_counts().0 - before;
    assert!((5..=100).contains(&asked), "{asked} curves asked of the builder while the lane moved over 94 blocks");
    assert!((last + 6.0 - to).abs() < 1.5, "the lane's end is heard: {:.1} dB", last + 6.0);
}

/// ISSUES #921, what is left of it: no knob's end plays as another setting without a word. The
/// Parametric Equalizer's gain goes to +40 dB and plays at most +30, the flanger's Rate goes down
/// to 0.02 Hz and plays at 0.05, the Analog Delay's time goes down to 1 ms and plays 5.
#[test]
fn issue921_no_knobs_end_is_left_out_without_a_word() {
    let level = |e: &Effect| rms_db(&play(e.make(RATE).as_mut(), &sine(1000.0, -60.0, 24_000), 512)[0][12_000..]);
    let gain = |db: f32| Effect::ParametricEq { bands: vec![], master_db: db };
    let heard = level(&gain(40.0)) - level(&gain(0.0));
    let classic = level(&Effect::Extra(Box::new(gain(40.0)))) - level(&Effect::Extra(Box::new(gain(0.0))));
    let mut silent = vec![];
    if (heard - 40.0).abs() > 0.5 && crate::fxcraft::notes(&gain(40.0)).is_empty() {
        silent.push(format!("EQ gain +40 dB plays as {heard:.1} dB (the Classic one: {classic:.1} dB)"));
    }
    let flanger = |rate| Effect::ChorusFlanger { flanger: true, rate, depth_ms: 3.0, feedback: 0.5, mix: 0.5 };
    let delay = |ms| with(&effect_named("Analog Delay"), &[("time_ms", ms), ("spread_ms", 0.0)]);
    let noise = sine(700.0, -12.0, 48_000);
    for (what, least, near) in [("Rate 0.02 Hz", flanger(0.02), flanger(0.05)), ("Analog Delay 1 ms", delay(1.0), delay(5.0))] {
        let out = |e: &Effect| play(e.make(RATE).as_mut(), &noise, 512);
        if out(&least) == out(&near) && crate::fxcraft::notes(&least).is_empty() {
            silent.push(format!("{what} plays as the next one up"));
        }
    }
    assert!(silent.is_empty(), "left out without a word: {silent:#?}");
}

/// A plug-in's one setting, cutoff, known to go from 20 to 20,000 until `_known` goes.
fn cutoff_known() -> crate::tests::OnDrop<fn()> {
    static INFO: std::sync::OnceLock<soundcraft_dsp::PluginInfo> = std::sync::OnceLock::new();
    let info = INFO.get_or_init(|| {
        let cutoff = soundcraft_dsp::ParamInfo { min: 20.0, max: 20_000.0, default: 1000.0, ..Synth::about().params[0].clone() };
        soundcraft_dsp::PluginInfo { params: Box::leak(Box::new([cutoff])), ..Synth::about().clone() }
    });
    crate::plugins::KNOWN.with(|k| k.set(Some(Some(info))));
    crate::tests::OnDrop(|| crate::plugins::KNOWN.with(|k| k.set(None)))
}

/// ISSUES #1013: a lane drawn while nobody knew how far its plug-in goes plays as before after one more
/// keyframe, also where its curve is small next to the range it has from then on.
#[test]
fn issue1013_a_wider_range_keeps_a_small_curve() {
    let e = Effect::Plugin { id: "clap:synth".into(), name: "Synth".into(), params: vec![("cutoff".to_string(), 200.0)], state: None };
    let mut s = lane_session(&e, "p.0", &[(0.0, 200.0), (4.0, 200.0), (8.0, 200.0)]).0;
    let a = &mut s.tracks[0].auto;
    (a.param, a.sel) = (2, a.params[0].key.clone());
    let bent = crate::curves::Handles { on: true, broken: true, in_dt: -1.3, in_dv: 50.0, out_dt: 1.3, out_dv: 50.0, hold: false };
    (a.params[0].min, a.params[0].max, a.params[0].hs) = (0.0, 500.0, vec![bent, bent, Default::default()]);
    let at = |s: &crate::session::Session| crate::session::env_db(&s.tracks[0].auto.params[0].played(), 2.0);
    let was = at(&s);
    assert!((was - 237.5).abs() < 1.0, "{was}");
    let _known = cutoff_known();
    crate::lanes::add_key(&mut s.tracks[0], 7.0, 200.0);
    assert_eq!(s.tracks[0].auto.params[0].max, 20_000.0, "(the range grew)");
    assert!((at(&s) - was).abs() < 2.0, "{was} Hz at 2 s before, {} after a keyframe at 7 s", at(&s));
    // (and a keyframe at the far end of the new range)
    crate::lanes::add_key(&mut s.tracks[0], 7.5, 20_000.0);
    assert!((at(&s) - was).abs() < 2.0, "{was} Hz at 2 s before, {} after a far keyframe", at(&s));
    let opened = saved_and_opened(&s);
    assert!((at(&opened) - was).abs() < 2.0, "{was} Hz at 2 s before, {} once opened", at(&opened));
}

thread_local! {
    static LOADS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A stand-in plug-in that counts how often its state is loaded, and has no setting `gone` any more.
struct Counted(Synth);

impl soundcraft_dsp::Plugin for Counted {
    fn info(&self) -> &'static soundcraft_dsp::PluginInfo {
        Synth::about()
    }
    fn prepare(&mut self, _: f32, _: usize, _: usize) {}
    fn reset(&mut self) {}
    fn set_param(&mut self, id: &str, v: f32) -> bool {
        id == "cutoff" && self.0.set_param(id, v)
    }
    fn param(&self, id: &str) -> Option<f32> {
        self.0.param(id)
    }
    fn process(&mut self, _: &mut [Vec<f32>], _: usize) {}
    fn load_state(&mut self, data: &[u8]) -> bool {
        LOADS.with(|l| l.set(l.get() + 1));
        self.0.load_state(data)
    }
}

/// A playing `Counted` whose setting `gone` no scan can find a value for.
fn counted() -> (Effect, crate::tests::OnDrop<fn()>) {
    let real: fn() = || {
        crate::plugins::KNOWN.with(|k| k.set(None));
        crate::plugins::MAKE.with(|m| m.set(None));
    };
    Synth::there(true);
    crate::plugins::MAKE.with(|m| m.set(Some(|| Box::new(Counted(Synth(1.0))) as Box<dyn soundcraft_dsp::Plugin>)));
    let params = vec![("gone".to_string(), f32::INFINITY), ("cutoff".to_string(), 0.5)];
    let mut slot = EffectSlot::new(Effect::Plugin { id: "clap:synth".into(), name: "Synth".into(), params, state: Some(vec![2]) }.sanitized());
    crate::plugins::settle(std::iter::once(&mut slot));
    (slot.effect, crate::tests::OnDrop(real))
}

/// ISSUES #1039: a setting that stays unknown does not make a playing plug-in load its saved state again with
/// every change of another one: it is as the state has it already.
#[test]
fn issue1039_an_unknown_setting_loads_the_state_once() {
    use crate::dsp::Processor;
    let (mut e, _real) = counted();
    let Effect::Plugin { id, params, state, .. } = &e else { unreachable!() };
    assert_eq!(params[0].1, crate::plugins::NOT_SET, "(nobody can say it)");
    let mut live = crate::plugins::PluginProc::new(id, params, state.as_deref(), 48_000.0);
    LOADS.with(|l| l.set(0));
    for k in 0..10 {
        assert!(e.set_auto_param("p.1", 0.5 + k as f32 * 0.01) && live.update(&e));
    }
    assert!((live.param("cutoff").unwrap() - 0.59).abs() < 1e-6);
    assert!(LOADS.with(|l| l.get()) <= 1, "loaded {} times", LOADS.with(|l| l.get()));
}

/// ISSUES #1039: a lane of a plug-in with an unknown setting loads no state on the audio thread.
#[test]
fn issue1039_a_moving_lane_loads_no_state() {
    let (e, _real) = counted();
    let (s, data) = lane_session(&e, "p.1", &[(0.0, 0.1), (1.0, 0.9)]);
    let mut l = LiveLane::new(&s, &data);
    l.block();
    LOADS.with(|l| l.set(0));
    for k in 0..110 {
        let (_, n) = l.block();
        assert!(k < 10 || n == 0, "block {k}: {n} allocations on the audio thread");
    }
    assert_eq!(l.plays("p.1"), 0.9);
    assert_eq!(LOADS.with(|l| l.get()), 0);
}

/// ISSUES #1042: a scan settles the damaged settings of every rack (the Master's, a clip's) of the session open
/// and of one put aside, in their undo steps too.
#[test]
fn issue1042_a_scan_settles_every_rack_and_session() {
    let _real = crate::tests::OnDrop(|| {
        crate::plugins::KNOWN.with(|k| k.set(None));
        crate::plugins::MAKE.with(|m| m.set(None));
    });
    Synth::there(false);
    let damaged = || EffectSlot::new(Synth::damaged(Some(vec![3])).sanitized());
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = None;
    for name in ["aside", "open"] {
        let mut s = crate::session::Session::new(name, 48_000, 1);
        s.master.rack = vec![damaged()];
        let id = s.id();
        s.tracks[0].clips.push(crate::session::Clip { rack: vec![damaged()], ..crate::session::Clip::test(id, 1, 0.0, 2.0) });
        s.tracks[0].rack = vec![damaged()];
        if h.app.session.is_some() {
            h.app.park_session();
        }
        h.app.set_session(s, "Open Session");
        h.app.session.as_mut().unwrap().mark_saved();
    }
    assert_eq!(h.app.extra.parked.len(), 1);
    Synth::there(true);
    h.app.scan_plugins(true);
    let values = |s: &crate::session::Session| -> Vec<f32> {
        let mut s = s.clone();
        crate::session::slots_mut(&mut s.tracks, &mut s.master).map(|x| *x.effect.num_mut("p.0").unwrap()).collect()
    };
    let parked = &h.app.extra.parked[0];
    for (s, hist) in [(h.app.session.as_ref().unwrap(), &h.app.session_hist), (&parked.session, &parked.hist)] {
        assert_eq!(values(s), [0.3; 3], "{}", s.name);
        assert!(!s.unsaved(), "{}", s.name);
        for (_, step) in hist {
            let (mut tracks, mut master) = (step.tracks.clone(), step.master.clone());
            assert!(crate::session::slots_mut(&mut tracks, &mut master).all(|x| *x.effect.num_mut("p.0").unwrap() == 0.3), "{}: an undo step", s.name);
        }
    }
}

/// ISSUES #1006, #1016: what a file of 1.7.9 or 1.8.0 (a range before beside a lane's own) and one of 1.7.7 (none)
/// say of a lane on a plug-in's setting: cleared before the plug-in is found it has the range from before, and
/// since it was found once, the plug-in's.
#[test]
fn issue1016_older_files_lanes_get_their_plugins_range() {
    for before in [Some((0.0, 1.0)), None] {
        let mut s = divide_session(2.0);
        let p = &mut s.tracks[0].auto.params[0];
        (p.env, p.min, p.max, p.reach) = (vec![(0.0, 5000.0), (1.0, 20.0)], 0.0, 5000.0, before);
        // (written as the older version did)
        let file = serde_json::to_string(&s.tracks).unwrap();
        assert_eq!(file.contains("\"before\""), before.is_some());
        let open = |file: &str| {
            let mut s = crate::session::Session::new("old", 48_000, 0);
            s.tracks = serde_json::from_str(file).expect("reads");
            s.sanitize_loaded();
            s
        };
        let cleared = |mut s: crate::session::Session| {
            s.tracks[0].auto.params[0].env.clear();
            (first_lane(&s).1, first_lane(&s).2)
        };
        crate::plugins::KNOWN.with(|k| k.set(Some(None)));
        let missing = open(&file);
        assert_eq!(missing.tracks[0].auto.params[0].played(), [(0.0, 5000.0), (1.0, 20.0)], "it plays as drawn");
        assert_eq!(cleared(missing), (0.0, if before.is_some() { 2.0 } else { 5000.0 }), "{before:?}: not found");
        // found, saved, and opened before the next scan
        crate::plugins::KNOWN.with(|k| k.set(None));
        let found = open(&file);
        assert_eq!(cleared(found.clone()), (1.0, 50.0), "{before:?}: found");
        let again = saved_and_opened(&found);
        crate::plugins::KNOWN.with(|k| k.set(Some(None)));
        assert_eq!(again.tracks[0].auto.params[0].played(), [(0.0, 5000.0), (1.0, 20.0)]);
        assert_eq!(cleared(again), (1.0, 50.0), "{before:?}: in a later session");
        crate::plugins::KNOWN.with(|k| k.set(None));
    }
}

/// ISSUES #1013: one more keyframe on lanes of older sessions (curves past their old range) changes nothing of
/// what is heard beside it, in an export and as it plays; and Undo and Redo put the lane back as it was.
#[test]
fn issue1013_a_keyframe_changes_nothing_heard_beside_it() {
    let mut dice = Dice(0x5eed_2013);
    let mut grew = 0;
    for round in 0..12 {
        let keys: Vec<(f64, f32)> = (0..5).map(|i| (f64::from(i) * 0.9, dice.within((-30.0, 6.0)))).collect();
        let (mut s, data) = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &keys);
        let hs = (0..5).map(|_| crate::curves::Handles { on: !dice.one_in(3), broken: true, in_dt: -0.3, in_dv: dice.within((-30.0, 30.0)), out_dt: 0.3, out_dv: dice.within((-30.0, 30.0)), hold: false }).collect();
        let a = &mut s.tracks[0].auto;
        (a.param, a.sel) = (2, a.params[0].key.clone());
        (a.params[0].min, a.params[0].max, a.params[0].hs) = (-28.0, 5.0, hs);
        // each 50 ms of the export and of what plays live
        let levels = |s: &crate::session::Session| {
            let out = crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), 48_000, 0.0, 3.6).ch;
            let mut l = LiveLane::new(s, &data);
            let mut live = vec![];
            while live.len() < out[0].len() {
                l.block();
                live.extend_from_slice(&l.out[0][..LiveLane::BLOCK]);
            }
            [out[0].clone(), live].map(|x| x.as_chunks::<2400>().0.iter().take(70).map(|c| rms_db(c)).collect::<Vec<f32>>())
        };
        let [export, live] = levels(&s);
        // (each takes the lane's value at the start of a block, the export's longer ones: as it was up to 0.12 s ago. The
        // first tenth of a second comes from the knob's own value)
        let lane = s.tracks[0].auto.params[0].played();
        for (what, got) in [("exported", &export), ("played", &live)] {
            for (k, level) in got.iter().enumerate().skip(2) {
                let near = (-24..=10).map(|i| crate::session::env_db(&lane, (k as f64 * 0.05 + f64::from(i) * 0.005).max(0.0)));
                let (lo, hi) = near.fold((f32::MAX, f32::MIN), |m, v| (m.0.min(v), m.1.max(v)));
                assert!((lo - 0.3..=hi + 0.3).contains(&(level + 9.01)), "round {round}, {} s: {what} at {}, the lane goes {lo} to {hi}", k as f32 * 0.05, level + 9.01);
            }
        }
        let t = 0.1 + f64::from(dice.part()) * 3.4;
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.session = Some(s.clone());
        h.app.session_push("Open");
        let v = crate::lanes::edited_now(&s.tracks[0], t).unwrap();
        crate::lanes::add_key(&mut h.app.session.as_mut().unwrap().tracks[0], t, v);
        h.app.session_push("Add Automation Keyframe");
        let lane = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].auto.params[0].clone();
        let after = lane(&h);
        grew += usize::from(after.env.len() > 6);
        assert_eq!((after.min, after.max), (-60.0, 24.0));
        let now = levels(h.app.session.as_ref().unwrap());
        let i = (t / 0.9) as usize;
        let (from, to) = (i as f64 * 0.9, (i + 1) as f64 * 0.9);
        for (what, was, is) in [("exported", &export, &now[0]), ("played", &live, &now[1])] {
            for (k, (a, b)) in was.iter().zip(is).enumerate() {
                let at = k as f64 * 0.05;
                if at + 0.07 < from || at > to + 0.02 {
                    assert!((a - b).abs() < 0.6, "round {round}, a keyframe at {t}: {what} at {at} s {a} before, {b} now");
                }
            }
        }
        h.app.undo();
        assert_eq!(lane(&h), s.tracks[0].auto.params[0], "round {round}: undone");
        h.app.redo();
        assert_eq!(lane(&h), after, "round {round}: redone");
    }
    assert!(grew > 3, "{grew} got a stretch stored as it was cut");
}

/// ISSUES #1029, #1030: a keyframe dragged into a lane whose first stretch is stored as it was cut when the button
/// is let go stays between its two neighbours, and is the one selected.
#[test]
fn issue1030_a_dragged_keyframe_stays_the_selected_one() {
    for on_the_cut_stretch in [false, true] {
        let mut h = guessed_lane(&[(0.0, -10.0), (3.0, -10.0), (9.0, -10.0)]);
        let bent = crate::curves::Handles { on: true, broken: true, in_dt: -1.0, in_dv: -40.0, out_dt: 1.0, out_dv: -40.0, hold: false };
        let end = crate::curves::Handles { out_dt: 1.0, out_dv: 0.0, ..bent };
        h.app.session.as_mut().unwrap().tracks[0].auto.params[0].hs = vec![bent, end, Default::default()];
        h.app.session_push("Ready");
        h.frames(3);
        let label = h.painted_texts().into_iter().filter(|t| t.0 == "Low").map(|t| t.1).max_by(|a, b| a.left().total_cmp(&b.left())).expect("the lane");
        let area = egui::Rect::from_min_max(egui::pos2(label.left() - 6.0, label.bottom() + 3.0 - 74.0), egui::pos2(label.left() + 900.0, label.bottom() + 3.0));
        let kind = crate::lanes::edited(&h.app.session.as_ref().unwrap().tracks[0]).1;
        let (rect, _, view) = h.app.multi_drag.geom.clone().unwrap();
        let x = |t: f64| rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        let (t, v) = if on_the_cut_stretch { (1.5, -18.0) } else { (7.0, -10.0) };
        let at = egui::pos2(x(t), crate::keys::y_of(kind, area, v));
        h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
        for k in 1..=5 {
            h.frames_with(1, vec![egui::Event::PointerMoved(at + egui::vec2(0.8, -2.8) * k as f32)]);
        }
        h.frames_with(3, vec![crate::tests_app::primary(at + egui::vec2(4.0, -14.0), false)]);
        h.frames(3);
        let p = h.app.session.as_ref().unwrap().tracks[0].auto.params[0].clone();
        assert_eq!((p.min, p.max), (-60.0, 1.0), "the range grew: {:?}", p.env);
        let i = p.env.iter().position(|k| (k.0 - t).abs() < 0.5 && k.1 > v + 1.0).unwrap_or_else(|| panic!("the one dragged: {:?}", p.env));
        assert_eq!(h.app.multi_drag.key_sel.idx, [i], "{on_the_cut_stretch}: {:?}", p.env);
        let (before, after) = if on_the_cut_stretch { (0.0, 3.0) } else { (3.0, 9.0) };
        assert_eq!((p.env[i - 1].0, p.env[i + 1].0), (before, after), "{on_the_cut_stretch}: {:?}", p.env);
        assert_eq!(p.env.len() > 4, !on_the_cut_stretch, "{:?}", p.env);
    }
}

/// ISSUES #1030: a script and the assistant that change a lane leave no keyframe selected, as its number can
/// mean another one after it.
#[test]
fn issue1030_others_edits_leave_no_keyframe_selected() {
    for who in ["script", "assistant"] {
        let mut h = guessed_lane(&[(0.0, -18.0), (4.0, 0.0), (10.0, -9.0)]);
        let id = h.app.session.as_ref().unwrap().tracks[0].id;
        h.app.session.as_mut().unwrap().tracks[0].vol_env = vec![(0.0, 0.0), (5.0, -6.0)];
        h.app.session_push("Ready");
        (h.app.prefs.mcp_level, h.app.prefs.mcp_confirm) = (2, false);
        if who == "script" {
            h.app.multi_drag.key_sel.only(crate::keys::EnvTarget::TrackVol(id), 1);
            let r = h.app.run_script_now("session.track(1):add_volume_point(2, -3)", crate::script::RunOpts { name: "T".into(), trial: false, seed: 1 }, "T");
            assert_eq!(h.app.session.as_ref().unwrap().tracks[0].vol_env.len(), 3, "{:?}", r.error);
        } else {
            h.app.multi_drag.key_sel.only(crate::keys::EnvTarget::TrackParam(id, 0), 2);
            let ctx = h.ctx.clone();
            h.app.mcp_call("set_automation", &serde_json::json!({"track": 0, "param": "fx.0.thr_low", "keyframes": [[0.0, -40.0], [1.0, -20.0], [2.0, -10.0]]}), &ctx).expect("drawn");
        }
        assert!(h.app.multi_drag.key_sel.is_empty(), "{who}");
    }
}

/// ISSUES #1015, #1027: a damaged session file opened as the app does it plays as quiet as before, and can be
/// saved and opened again.
#[test]
fn issue1015_a_damaged_file_opens_saves_and_opens() {
    let d = crate::tests_app::test_dir("odd1015");
    let path = d.join("s.acsession");
    let mut s = missing_plugin_session(1, &[(0.0, 0.625), (1.0, 0.5)]);
    s.tracks[0].auto.params[0].reach = Some((0.0, 0.8125));
    s.tracks[0].vol_env = vec![(0.0, -3.0), (5.0, -7.625)];
    s.metronome.bpm = 99.625;
    s.path = Some(path.clone());
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(s);
    h.app.save_session(false);
    let text = std::fs::read_to_string(&path).unwrap();
    let odd = text.replace("-7.625", "-1e39").replace("99.625", "1e39").replace("0.8125", "1e39");
    assert_eq!(odd.matches("1e39").count(), 3);
    std::fs::write(&path, odd).unwrap();
    for _ in 0..2 {
        let mut h = crate::tests_app::Harness::new(false, false);
        h.app.try_load_session(&path).expect("opens");
        let t = &h.app.session.as_ref().unwrap().tracks[0];
        assert_eq!(t.vol_env, [(0.0, -3.0), (5.0, -96.0)], "silence stays silence");
        h.app.save_session(false);
        assert!(!std::fs::read_to_string(&path).unwrap().contains("null,"), "every number is one");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// An export follows a lane as finely as playback does: in steps of no more than a playback block.
#[test]
fn issue1050_an_export_follows_a_lane_as_playback_does() {
    let (s, data) = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &[(0.5, 0.0), (1.0, -30.0)]);
    let lane = s.tracks[0].auto.params[0].played();
    let out = crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), 48_000, 0.0, 1.5).ch.remove(0);
    let mut l = LiveLane::new(&s, &data);
    let mut live = vec![];
    while live.len() < out.len() {
        l.block();
        live.extend_from_slice(&l.out[0][..LiveLane::BLOCK]);
    }
    let worst = |x: &[f32]| (110..190).map(|k| (rms_db(&x[k * 240..(k + 1) * 240]) + 9.01 - crate::session::env_db(&lane, (k as f64 + 0.5) * 0.005)).abs()).fold(0.0f32, f32::max);
    let (export, live) = (worst(&out), worst(&live));
    assert!(export < live + 0.5, "off the lane by up to {export} dB in an export, {live} dB in playback");
}

/// A lane's first value is heard from the first sample: the effect does not glide there from the value its
/// own knob has.
#[test]
fn issue1051_an_export_starts_at_its_lanes_value() {
    let (s, data) = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &[(0.0, -30.0)]);
    for start in [0.0, 1.0] {
        let out = crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), 48_000, start, start + 1.0).ch.remove(0);
        let first = rms_db(&out[..240]) + 9.01;
        assert!(first < -28.0, "the first 5 ms from {start} s are at {first} dB, the lane at -30");
    }
}

/// ISSUES #1051: and so does playback: from the start, after a stop, and from elsewhere in the session.
#[test]
fn issue1051_playback_starts_at_its_lanes_value() {
    let e = Effect::Amplify { gain_db: 0.0 };
    let (lane, data) = lane_session(&e, "gain_db", &[(0.0, -30.0), (1.0, -30.0), (1.2, 0.0), (2.0, 0.0), (2.2, -40.0)]);
    let mut h = crate::tests_app::Harness::new(true, true);
    let (file, clip) = {
        let c = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| &t.clips).next().expect("(a clip)");
        (c.file_id, c.id)
    };
    h.app.file_mut(file).unwrap().data = data;
    let s = h.app.session.as_mut().unwrap();
    s.tracks = lane.tracks;
    s.tracks[0].clips = vec![crate::session::Clip::new(clip, file, "tone".into(), 0.0, 4.0)];
    s.touch();
    let mut whole = 0.0;
    // (from the lane's loud part to its quiet ones, and the same place twice)
    for (start, want) in [(0.0, -30.0), (1.5, 0.0), (0.5, -30.0), (0.5, -30.0), (3.0, -40.0), (1.5, 0.0), (0.0, -30.0)] {
        h.app.session.as_mut().unwrap().cursor = start;
        h.app.play();
        let first = {
            let mut e = h.app.engine.lock();
            e.render(480);
            rms_db(&e.scratch[0][..480])
        };
        for _ in 0..20 {
            h.app.engine.lock().render(512);
        }
        h.app.stop();
        // (the tone's own level in this mix, from the first start)
        if start == 0.0 && whole == 0.0 {
            whole = first + 30.0;
            assert!((whole - crate::audio::db(0.5) + 3.01).abs() < 4.0, "the first 10 ms are at {first} dB");
        }
        assert!((first - whole - want).abs() < 1.5, "the first 10 ms from {start} s are at {:.1} dB, the lane at {want}", first - whole);
    }
}

/// ISSUES #1050: only what has a moving lane is rendered in small pieces, and the pieces change nothing of a
/// session whose lanes stand still.
#[test]
fn issue1050_lanes_that_stand_still_change_no_export() {
    let out = |lane: &[(f64, f32)]| {
        let (s, data) = lane_session(&Effect::Amplify { gain_db: -12.0 }, "gain_db", lane);
        crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), 48_000, 0.0, 3.0).ch
    };
    let (still, none) = (out(&[(0.0, -12.0), (3.0, -12.0)]), out(&[]));
    assert_eq!(still, none);
    // (one that moves at the end only: bit for bit the same up to there)
    let late = out(&[(0.0, -12.0), (2.0, -12.0), (2.5, -40.0)]);
    let same = 48_000 * 2 - 4096;
    assert!(late[0][..same] == none[0][..same] && late[0] != none[0]);
}

/// ISSUES #1016: a keyframe that comes while the plug-in is there notes how far its setting goes, for when a later
/// scan finds it no more (nothing is saved and opened in between).
#[test]
fn issue1016_a_plugin_that_goes_leaves_its_range() {
    let _real = crate::tests::OnDrop(|| crate::plugins::KNOWN.with(|k| k.set(None)));
    let mut s = divide_session(2.0);
    let a = &mut s.tracks[0].auto;
    (a.param, a.sel) = (2, a.params[0].key.clone());
    let p = &mut a.params[0];
    (p.env, p.min, p.max, p.reach) = (vec![(0.0, 5000.0), (1.0, 20.0)], 0.0, 5000.0, None);
    crate::lanes::add_key(&mut s.tracks[0], 2.0, 30.0);
    assert_eq!(s.tracks[0].auto.params[0].env.len(), 3);
    crate::plugins::KNOWN.with(|k| k.set(Some(None)));
    s.tracks[0].auto.params[0].env.clear();
    assert_eq!((first_lane(&s).1, first_lane(&s).2), (1.0, 50.0));
}

/// A session in the app with a tone of 4 s on its one track, and `e` there with a lane on its `path`.
fn lane_app(e: &Effect, path: &str, lane: &[(f64, f32)]) -> crate::tests_app::Harness {
    let (lane, data) = lane_session(e, path, lane);
    let mut h = crate::tests_app::Harness::new(true, true);
    let (file, clip) = {
        let c = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| &t.clips).next().expect("(a clip)");
        (c.file_id, c.id)
    };
    h.app.file_mut(file).unwrap().data = data;
    let s = h.app.session.as_mut().unwrap();
    s.tracks = lane.tracks;
    s.tracks[0].clips = vec![crate::session::Clip::new(clip, file, "tone".into(), 0.0, 4.0)];
    s.master = Default::default();
    (s.master_db, s.rate) = (0.0, 48_000);
    s.touch();
    h
}

/// How far `x` is from `lane` at most between `from` and `to` seconds, in stretches of 5 ms, measured against
/// its own level `at` a place where the lane is at 0 dB.
fn off_lane(x: &[f32], lane: &[(f64, f32)], at: f64, (from, to): (f64, f64)) -> f32 {
    let level = |t: f64| rms_db(&x[(t * 48_000.0) as usize..][..240]);
    let whole = level(at);
    let stretches = (from * 200.0) as usize..(to * 200.0) as usize;
    stretches.map(|k| k as f64 * 0.005).map(|t| (level(t) - whole - crate::session::env_db(lane, t + 0.0025)).abs()).fold(0.0, f32::max)
}

/// ISSUES #1050: a bounce, a pre-rendered track and an export follow the same moving lane as playback does, a
/// lane of the rack's output level too.
#[test]
fn issue1050_every_way_out_follows_a_lane() {
    let lane = [(0.5, 0.0), (1.0, -30.0)];
    for rack in [false, true] {
        let mut h = lane_app(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &lane);
        if rack {
            let p = &mut h.app.session.as_mut().unwrap().tracks[0].auto.params[0];
            (p.key, p.fx_name) = ("rack.out".into(), String::new());
        }
        let mut off = vec![];
        let s = h.app.session.as_ref().unwrap();
        let mix = s.snapshot(&|id| h.app.files.iter().find(|f| f.id == id).map(|f| f.data.clone()));
        off.push(("export", off_lane(&crate::session::mixdown(&mix, 48_000, 0.0, 2.0).ch[0], &lane, 0.2, (0.5, 1.2))));
        // playback
        h.app.session.as_mut().unwrap().cursor = 0.0;
        h.app.play();
        let mut live = vec![];
        while live.len() < 96_000 {
            let mut e = h.app.engine.lock();
            e.render(512);
            live.extend_from_slice(&e.scratch[0][..512]);
        }
        h.app.stop();
        off.push(("playback", off_lane(&live, &lane, 0.2, (0.5, 1.2))));
        // pre-rendered
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].prerender = true;
        let id = s.tracks[0].id;
        s.touch();
        h.app.finish_prerenders();
        let pre: Vec<f32> = h.app.prerender[&id].range().chunks.iter().flat_map(|c| c[0].clone()).collect();
        off.push(("pre-rendered", off_lane(&pre, &lane, 0.2, (0.5, 1.2))));
        // bounced
        h.app.session.as_mut().unwrap().selected_track = 0;
        h.run("multitrack.bounce_track").expect("it starts");
        crate::tests_app::wait_for(&mut h, &|h| h.app.extra.export_job.is_none());
        let clip = h.app.session.as_ref().unwrap().tracks.last().unwrap().clips[0].file_id;
        off.push(("bounced", off_lane(&h.app.file(clip).unwrap().data.ch[0], &lane, 0.2, (0.5, 1.2))));
        println!("rack {rack}: {off:?}");
        assert!(off.iter().all(|o| o.1 < 2.0), "dB off the lane (of the rack: {rack}): {off:?}");
    }
}

/// ISSUES #1050: with an effect behind it that is heard late, the sound read ahead for that follows the lane too:
/// an export's first moments are as playback's.
#[test]
#[ignore = "ISSUES #1050: an export's read-ahead takes a lane's value once for all of it"]
fn issue1050_an_export_with_a_late_effect_follows_its_lane_from_the_start() {
    let lane = [(0.0, 0.0), (0.15, -30.0)];
    let mut bad = vec![];
    for late in Effect::all_defaults() {
        let latency = late.make(RATE).latency();
        if latency < 1000 {
            continue;
        }
        // (with the lane standing still they are the same)
        let [flat, worst] = [&[(0.0, -6.0)][..], &lane[..]].map(|lane| {
            let (mut s, data) = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", lane);
            s.tracks[0].rack.push(EffectSlot::new(late.clone()));
            let out = crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), 48_000, 0.0, 0.5).ch.remove(0);
            // as playback starts: the lanes' values, then the read-ahead in blocks
            let mut l = LiveLane::new(&s, &data);
            l.cache.start_lanes(&l.mix, 0.0);
            while !l.cache.preroll_step(&l.mix, RATE, 0.0, &mut l.tmp, &mut l.peaks, LiveLane::BLOCK) {}
            let mut live = vec![];
            while live.len() < out.len() {
                l.block();
                live.extend_from_slice(&l.out[0][..LiveLane::BLOCK]);
            }
            (0..40).map(|k| (rms_db(&out[k * 240..(k + 1) * 240]) - rms_db(&live[k * 240..(k + 1) * 240])).abs()).fold(0.0f32, f32::max)
        });
        println!("{}: {latency} samples late, {worst} dB from playback, {flat} with a still lane", late.name());
        if worst > 2.0 {
            bad.push((late.name().to_string(), latency, worst));
        }
    }
    assert!(bad.is_empty(), "an export's first 0.2 s, dB from what is played: {bad:?}");
}

/// ISSUES #1051: Play with pre-roll and scrubbing start at the lane's value too, and an export does with a lane
/// of a bus.
#[test]
fn issue1051_every_start_is_at_its_lanes_value() {
    let lane = [(0.0, -30.0), (1.0, -30.0), (1.2, 0.0), (2.0, 0.0)];
    let first = |h: &crate::tests_app::Harness| {
        let mut e = h.app.engine.lock();
        e.render(480);
        rms_db(&e.scratch[0][..480])
    };
    let mut h = lane_app(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &lane);
    h.app.session.as_mut().unwrap().cursor = 1.5;
    h.app.play();
    let whole = first(&h);
    h.app.stop();
    // a scrub: the first spot is where the effects start
    let now = |h: &crate::tests_app::Harness| h.app.engine.with_cache(|c| *c.chains[0].1.playing_effects().next().expect("the slot").clone().num_mut("gain_db").unwrap());
    assert_eq!(now(&h), 0.0);
    h.app.scrub_to(Some(0.5));
    let at = now(&h);
    h.app.scrub_to(None);
    assert_eq!(at, -30.0, "a scrub starts at the lane's value");
    h.app.session.as_mut().unwrap().cursor = 1.5;
    h.app.play();
    first(&h);
    h.app.stop();
    // (played from 1.5 s, heard from 0.5 s)
    h.app.prefs.preroll_s = 1.0;
    h.app.session.as_mut().unwrap().cursor = 1.5;
    h.app.play_with_roll();
    let roll = first(&h) - whole;
    h.app.stop();
    assert!((roll + 30.0).abs() < 1.5, "with pre-roll the first 10 ms are at {roll} dB, the lane at -30");
    // a bus with the lane, an export from the middle
    let (mut s, data) = lane_session(&Effect::Amplify { gain_db: 0.0 }, "gain_db", &lane);
    let b = s.add_bus();
    s.tracks[0].io.output = crate::session::Session::bus_name_for(s.tracks[b].id);
    s.tracks[b].rack = std::mem::take(&mut s.tracks[0].rack);
    s.tracks[b].auto = std::mem::take(&mut s.tracks[0].auto);
    let out = |a: f64| rms_db(&crate::session::mixdown(&s.snapshot(&|_| Some(data.clone())), 48_000, a, a + 0.5).ch[0][..240]);
    let bus = out(0.5) - out(1.5);
    assert!((bus + 30.0).abs() < 1.0, "the bus's first 5 ms are at {bus} dB, its lane at -30");
}

/// ISSUES #1049: a saved state that goes away (an undo) leaves a setting without a value at its default, as in a
/// plug-in made afresh, not at what that state said.
#[test]
#[ignore = "ISSUES #1049: a state that goes away leaves the setting where the state had it"]
fn issue1049_a_state_that_goes_leaves_the_default() {
    use crate::dsp::Processor;
    let _real = crate::tests::OnDrop(|| {
        crate::plugins::KNOWN.with(|k| k.set(None));
        crate::plugins::MAKE.with(|m| m.set(None));
    });
    Synth::there(false);
    let (none, some) = (Synth::damaged(None).sanitized(), Synth::damaged(Some(vec![2])).sanitized());
    Synth::there(true);
    let Effect::Plugin { id, params, .. } = &none else { unreachable!() };
    let mut live = crate::plugins::PluginProc::new(id, params, None, 48_000.0);
    assert_eq!(live.param("cutoff"), Some(1.0));
    assert!(live.update(&some));
    assert_eq!(live.param("cutoff"), Some(0.2), "(its state's)");
    assert!(live.update(&none));
    assert_eq!(live.param("cutoff"), Some(1.0), "no state any more: the default");
}

/// ISSUES #1013: many keyframes far outside a small curve's range, one after another, leave it as it was drawn.
#[test]
fn issue1013_many_keyframes_far_out_keep_small_curves() {
    use crate::curves::{Handles, eval};
    let e = Effect::Plugin { id: "clap:synth".into(), name: "Synth".into(), params: vec![("cutoff".to_string(), 200.0)], state: None };
    let keys: Vec<(f64, f32)> = (0..9).map(|k| (k as f64, 200.0 + (k % 3) as f32 * 20.0)).collect();
    let mut s = lane_session(&e, "p.0", &keys).0;
    let a = &mut s.tracks[0].auto;
    (a.param, a.sel) = (2, a.params[0].key.clone());
    let bent = Handles { on: true, broken: true, in_dt: -0.3, in_dv: 15.0, out_dt: 0.3, out_dv: 15.0, hold: false };
    (a.params[0].min, a.params[0].max, a.params[0].hs) = (0.0, 500.0, vec![bent; 9]);
    let drawn = (a.params[0].env.clone(), a.params[0].hs.clone());
    let _known = cutoff_known();
    for k in 0..30 {
        crate::lanes::add_key(&mut s.tracks[0], 7.1 + k as f64 * 0.025, if k % 2 == 0 { 20_000.0 } else { 30.0 });
    }
    for s in [&s, &saved_and_opened(&s)] {
        let now = s.tracks[0].auto.params[0].played();
        let worst = (0..690).map(|k| k as f64 * 0.01).map(|t| (crate::session::env_db(&now, t) - eval(&drawn.0, &drawn.1, t, 0.0, false)).abs()).fold(0.0f32, f32::max);
        assert!(worst < 1.0, "{worst} Hz from the curves as drawn");
    }
}
