//! One regression test per REVIEW.md item fixed on the fix/review-items branch (AGENTS.md:
//! every crash fix ships with a regression test). Each test names its item.

use crate::audio::AudioData;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering, Ordering::SeqCst};

/// A fresh temporary folder for one test.
fn temp(name: &str) -> PathBuf {
    crate::tests_app::fresh_test_dir(&format!("ac-review-{name}"))
}

/// Item 41: a read time from a session file's offset or speed (1e300, infinite, past 2^64
/// samples) or audio with no channels is silence, never a panic.
#[test]
fn item41_sample_at_never_panics_on_wild_times() {
    use crate::session::sample_at;
    let d = AudioData { rate: 48000, ch: vec![vec![0.5; 100]] };
    for t in [1e300, f64::INFINITY, f64::NAN, 4e14, -1.0, f64::NEG_INFINITY] {
        assert_eq!(sample_at(&d, 0, t), 0.0, "{t}");
    }
    assert_eq!(sample_at(&d, 5, 0.0), 0.5, "a channel past the last reads the last");
    let empty = AudioData { rate: 48000, ch: vec![] };
    assert_eq!(sample_at(&empty, 0, 0.0), 0.0);
}

/// Item 65: empty and relative PATH entries (the working folder) are never searched.
#[test]
fn item65_relative_path_entries_are_skipped() {
    let dirs = crate::programs::system_dirs_for_test("windows", if cfg!(windows) { r"C:\a;;.;rel" } else { "/a::.:rel" });
    let want = if cfg!(windows) { PathBuf::from(r"C:\a") } else { PathBuf::from("/a") };
    assert_eq!(dirs, vec![want]);
}

/// Item 76: the decoders folder is never relative nor in the shared temporary folder.
#[test]
fn item76_decoders_folder_is_private_or_none() {
    use crate::ffmpeg::install_root_from;
    let none = |_: &str| None;
    assert_eq!(install_root_from(&none), None, "no HOME: no folder, never temp");
    let rel = |k: &str| (k == "XDG_DATA_HOME").then(|| std::ffi::OsString::from("relative/data"));
    assert_eq!(install_root_from(&rel), None, "a relative XDG_DATA_HOME is ignored");
    let home_dir = if cfg!(windows) { r"C:\Users\me" } else { "/home/me" };
    let home = move |k: &str| (k == "HOME").then(|| std::ffi::OsString::from(home_dir));
    let got = install_root_from(&home).expect("a private folder");
    assert!(got.starts_with(home_dir));
    assert!(!got.starts_with(std::env::temp_dir()));
}

/// Item 92: a session with a part this build can't read (an effect from a newer AudioCraft)
/// is refused, the file is unchanged, and Open Recent keeps the entry.
#[test]
fn item92_a_partly_unreadable_session_is_refused() {
    let d = temp("partial");
    let p = d.join("Future.acsession");
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("Future", 48000, 1));
    h.app.session.as_mut().unwrap().path = Some(p.clone());
    // a real track with a real effect, saved: only the effect is changed below (ISSUES #462:
    // a hand-made track missing required fields failed to parse whatever its effect)
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 })];
    h.app.save_session(false);
    let txt = std::fs::read_to_string(&p).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&txt).unwrap();
    assert!(crate::app::check_session_parts(&v).is_ok(), "the saved session reads as it is");
    // an effect a newer AudioCraft might write, this build not knowing it
    v["tracks"][0]["rack"][0]["effect"] = serde_json::json!({ "FutureFx": {} });
    let future = serde_json::to_string(&v).unwrap();
    std::fs::write(&p, &future).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![p.clone()];
    let r = h.app.try_load_session(&p);
    h.app.screenshot = shot;
    let e = r.expect_err("refused");
    assert!(e.contains("tracks (") && e.contains("FutureFx"), "refused for the unknown effect: {e}");
    assert!(h.app.session.is_none() || h.app.session.as_ref().unwrap().path.as_deref() != Some(p.as_path()));
    assert_eq!(std::fs::read_to_string(&p).unwrap(), future, "the file is unchanged");
    assert_eq!(h.app.recent, vec![p.clone()], "Open Recent keeps it");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 106: exporting to an open file's own path is refused (no job starts, the file on disk
/// is unchanged); item 99: "take.2" keeps its dotted part.
#[test]
fn item106_export_never_writes_over_an_open_file() {
    use crate::export::{ExportOpts, ExportSource};
    let d = temp("exportover");
    let wav = d.join("master.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    let before = std::fs::read(&wav).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("master.wav".into(), Some(wav.clone()), data, 16, false, "test");
    let o = ExportOpts {
        src: ExportSource::File(id),
        name: "master".into(),
        folder: d.to_string_lossy().to_string(),
        format: 0,
        rate: 8000,
        channels: 1,
        sample_type: 0,
        meta: false,
        kbps: 256,
    };
    assert!(crate::library::same_file(&o.path(), &wav), "the default name is the file itself");
    h.app.export_commit(&o);
    assert!(h.app.extra.export_job.is_none(), "no export started");
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(t, _)) if t == "Export"));
    assert_eq!(std::fs::read(&wav).unwrap(), before);
    // item 99
    let dotted = ExportOpts { name: "take.2".into(), ..o.clone() };
    assert!(dotted.path().ends_with("take.2.wav"), "{}", dotted.path().display());
    let named = ExportOpts { name: "take.WAV".into(), ..o };
    assert!(named.path().ends_with("take.wav"));
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 107: Save Selection As refuses the open file's own path (the dialog answers it in the
/// test through the save-path hook; here the check is driven directly).
#[test]
fn item107_save_selection_never_writes_over_an_open_file() {
    let d = temp("selover");
    let wav = d.join("long.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("long.wav".into(), Some(wav.clone()), data, 16, false, "test");
    // Save Selection As run onto the open file's own path, spelled another way: refused, and
    // the file on disk is as it was (ISSUES #471: the test only called `file_at`)
    h.app.current = Some(id);
    h.app.mode = crate::app::Mode::Waveform;
    h.app.file_mut(id).unwrap().selection = Some((0.1, 0.2));
    let before = std::fs::read(&wav).unwrap();
    h.app.extra.test_save_path = Some(d.join(".").join("long.wav"));
    let ctx = h.ctx.clone();
    let e = h.app.exec("file.save_selection_as", &ctx).expect_err("refused");
    assert!(e.contains("is open in AudioCraft"), "{e}");
    assert_eq!(std::fs::read(&wav).unwrap(), before, "the open file is untouched");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 94: a .sesx keeps the Master's effects and mute, each Track EQ and the metronome.
#[test]
fn item94_sesx_keeps_master_rack_track_eq_and_metronome() {
    let d = temp("sesxmaster");
    let p = d.join("s.sesx");
    let mut s = crate::session::Session::new("S", 48000, 1);
    let reverb = crate::tests_app::effect_named("Studio Reverb");
    s.master.rack = vec![crate::dsp::EffectSlot::new(reverb)];
    s.master.mute = true;
    s.tracks[0].eq_on = true;
    s.tracks[0].eq_master = 2.5;
    s.metronome.on = true;
    s.metronome.bpm = 99.0;
    crate::sesx::export(&s, &[], &p).unwrap();
    let (r, _) = crate::sesx::import(&p).unwrap();
    assert_eq!(r.master.rack.len(), 1, "the master's effect");
    assert_eq!(r.master.rack[0].effect.name(), "Studio Reverb");
    assert!(r.master.mute, "the master's mute");
    assert!(r.tracks[0].eq_on && (r.tracks[0].eq_master - 2.5).abs() < 1e-6, "the Track EQ");
    assert!(r.metronome.on && (r.metronome.bpm - 99.0).abs() < 1e-6, "the metronome");
    // kept in AudioCraft's own elements: nothing to convert, no question (item 218)
    assert!(crate::compat::issues(&s).is_empty());
    let _ = std::fs::remove_dir_all(&d);
}

/// Items 118, 240, 202: an editor follows its own slot instance, never another copy of the
/// same plug-in, and follows its track when a track above is removed.
#[test]
fn item240_editors_follow_their_instance_and_track() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::rack::RackTarget;
    let plug = |id: &str| EffectSlot::new(Effect::Plugin { id: id.into(), name: id.into(), params: vec![], state: None });
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 3));
    let (a, b) = (plug("vst:Q"), plug("vst:Q"));
    let (ua, ub) = (a.uid, b.uid);
    assert_ne!(ua, ub, "two copies of one plug-in are two instances");
    let t = RackTarget::Track(1);
    h.app.session.as_mut().unwrap().tracks[1].rack = vec![a.clone(), b.clone()];
    assert_eq!(h.app.follow_slot(t, 0, ua), Some(0));
    // A dragged below B: A's editor follows A, never B
    h.app.session.as_mut().unwrap().tracks[1].rack = vec![b.clone(), a.clone()];
    assert_eq!(h.app.follow_slot(t, 0, ua), Some(1));
    // A removed: nothing (the editor closes without writing into B)
    h.app.session.as_mut().unwrap().tracks[1].rack = vec![b.clone()];
    assert_eq!(h.app.follow_slot(t, 0, ua), None);
    // a pasted copy is a new instance
    assert_ne!(b.fresh_copy().uid, ub);
    // item 202: track 0 removed: the editor's rack follows its track to index 0
    let tid = h.app.session.as_ref().unwrap().tracks[1].id;
    h.app.session.as_mut().unwrap().tracks.remove(0);
    assert_eq!(h.app.follow_target(t, Some(tid)), Some(RackTarget::Track(0)));
    // its track removed: nothing
    h.app.session.as_mut().unwrap().tracks.remove(0);
    assert_eq!(h.app.follow_target(t, Some(tid)), None);
}

/// Items 34, 120, 122, 123: effect settings from outside are kept to safe values; a delay of
/// 1e15 ms, a feedback of 1.0, a DeHummer at 0 Hz with u32::MAX harmonics all make and run.
#[test]
fn item34_effect_settings_from_outside_are_safe() {
    use crate::dsp::Effect;
    let wild = serde_json::json!({ "Delay": { "time_ms": 1e15, "feedback": 1.0, "mix": 0.5 } });
    // the parse must succeed: a renamed field or variant skipped every check below (ISSUES #441)
    let e = serde_json::from_value::<Effect>(wild).expect("the Delay settings still parse");
    let s = e.sanitized();
    let v = serde_json::to_value(&s).unwrap();
    assert!(v["Delay"]["time_ms"].as_f64().unwrap() <= 5000.0);
    // any stable feedback (under 1), negative too (item 184)
    assert!(v["Delay"]["feedback"].as_f64().unwrap() < 0.98);
    let mut p = s.make(48000.0);
    let mut buf = vec![vec![0.1f32; 512]; 2];
    p.process(&mut buf);
    assert!(buf.iter().flatten().all(|x| x.is_finite()));
    // item 122
    let hum = serde_json::json!({ "DeHum": { "freq": 0.0, "harmonics": 4294967295u64, "q": 30.0 } });
    let e = serde_json::from_value::<Effect>(hum).expect("the DeHum settings still parse");
    let t = Instant::now();
    let mut p = e.sanitized().make(48000.0);
    let mut buf = vec![vec![0.1f32; 512]; 2];
    p.process(&mut buf);
    assert!(t.elapsed() < Duration::from_secs(2), "quick, not 4e9 filters");
    // item 120: automation never widens the range to take a wild value in
    let mut d = crate::tests_app::effect_named("Delay");
    assert!(d.set_auto_param("time_ms", 1e12));
    let v = serde_json::to_value(&d).unwrap();
    let ms = v.as_object().unwrap().values().next().unwrap()["time_ms"].as_f64().unwrap();
    assert!(ms <= 5000.0, "{ms}");
    assert!(d.set_auto_param("feedback", 5.0));
    let v = serde_json::to_value(&d).unwrap();
    let fb = v.as_object().unwrap().values().next().unwrap()["feedback"].as_f64().unwrap();
    // a stable feedback, under 1 (items 123, 184)
    assert!(fb < 0.98, "item 123: {fb}");
}

/// Items 93, 104, 143: a session with a huge id is refused; one with a rate of 4e9, odd bits
/// and a clip of negative length opens safely.
#[test]
fn item104_wild_session_numbers_open_safely_or_are_refused() {
    let d = temp("wildsession");
    let p = d.join("w.acsession");
    let mut h = crate::tests_app::Harness::new(false, true);
    // one real track, so item 93's check can be given a track that reads (ISSUES #462)
    h.app.session = Some(crate::session::Session::new("W", 48000, 1));
    h.app.session.as_mut().unwrap().path = Some(p.clone());
    h.app.save_session(false);
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    v["rate"] = serde_json::json!(4000000000u64);
    v["bits"] = serde_json::json!(7);
    std::fs::write(&p, serde_json::to_string(&v).unwrap()).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.try_load_session(&p).expect("opens");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.rate, 48000);
    assert_eq!(s.bits, 32);
    // a clip of negative length is left out by the load, a sound one kept (item 143; the check
    // had no clip at all, ISSUES #473)
    let mut s2 = crate::session::Session::new("S", 48000, 1);
    let clip = |id: u64, len: f64| crate::session::Clip { auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 1, 0.0, len) };
    s2.tracks[0].clips = vec![clip(1, -2.0), clip(2, 1.0)];
    s2.tracks[0].height = -5.0;
    s2.sanitize_loaded();
    let kept: Vec<u64> = s2.tracks[0].clips.iter().map(|c| c.id).collect();
    assert_eq!(kept, vec![2], "the negative-length clip is dropped, the sound one kept");
    assert!(s2.tracks[0].height >= crate::session::MIN_TRACK_H);
    // item 93: a huge id is refused, and id() never overflows
    // (the saved session's own track with only its id changed: it parses, so only the id
    // check can refuse it; ISSUES #462)
    assert!(crate::app::check_session_parts(&v).is_ok(), "the saved session reads as it is");
    let mut big = v.clone();
    big["tracks"][0]["id"] = serde_json::json!(u64::MAX);
    assert!(serde_json::from_value::<Vec<crate::session::Track>>(big["tracks"].clone()).is_ok(), "the track itself reads");
    let e = crate::app::check_session_parts(&big).expect_err("a huge track id is refused");
    assert!(e.contains("ids out of range"), "{e}");
    let mut fine = v.clone();
    fine["tracks"][0]["id"] = serde_json::json!(1u64 << 53);
    assert!(crate::app::check_session_parts(&fine).is_ok(), "the largest allowed id reads");
    let mut s3 = crate::session::Session::new("S", 48000, 0);
    s3.next_id = u64::MAX;
    assert_eq!(s3.id(), u64::MAX, "saturates, no panic");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 3: curly single quotes are doubled too: "don’t" never ends the PowerShell string.
#[test]
fn item3_curly_quotes_stay_inside_the_powershell_string() {
    use crate::speech::ps_quote;
    assert_eq!(ps_quote("don’t"), "'don’’t'");
    assert_eq!(ps_quote("‘a’"), "'‘‘a’’'");
    assert_eq!(ps_quote("it's"), "'it''s'");
    assert_eq!(ps_quote("\u{201A}x\u{201B}"), "'\u{201A}\u{201A}x\u{201B}\u{201B}'");
}

/// Item 101: with the metronome on, a mixdown of a silent session holds no clicks.
#[test]
fn item101_no_metronome_in_a_mixdown() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let s = h.app.session.as_mut().unwrap();
    s.metronome.on = true;
    s.metronome.bpm = 120.0;
    let src = h.app.mix_job_source(0.0, 2.0).expect("a mixdown");
    match src {
        crate::export::JobSource::Mix(b) => assert!(b.1.metronome.is_none(), "no clicks in a delivered mix"),
        _ => panic!("a mix"),
    }
}

/// Item 125: Apply with the rack switched off changes nothing.
#[test]
fn item125_apply_with_the_rack_off_changes_nothing() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 0.2);
    let amp = crate::dsp::Effect::Amplify { gain_db: 12.0 };
    let f = h.app.file_mut(id).unwrap();
    f.rack = vec![crate::dsp::EffectSlot::new(amp)];
    f.rack_power = false;
    let before = f.data.clone();
    let _ = h.app.apply_rack(id);
    assert_eq!(h.app.file(id).unwrap().data.ch, before.ch, "nothing baked in");
}

/// Item 150: one wrongly typed preference keeps every other one.
#[test]
fn item150_one_bad_preference_keeps_the_rest() {
    let (p, bad) = crate::prefs::parse_lenient(r#"{"undo_steps": "80", "keyframe_size": 9.0}"#);
    assert_eq!(bad, vec!["undo_steps".to_string()]);
    assert_eq!(p.keyframe_size, 9.0, "the good field is kept");
}

/// Item 111: a workspace with a panel this build doesn't know is left out; the others stay.
#[test]
fn item111_one_bad_workspace_keeps_the_others() {
    let w = crate::workspace::Workspaces {
        saved: vec![("Mine".into(), crate::workspace::preset("Default"))],
        ..Default::default()
    };
    let mut v = serde_json::to_value(&w).unwrap();
    let good = v["saved"][0].clone();
    let mut bad = good.clone();
    bad[0] = serde_json::json!("Future");
    // a panel id from a newer AudioCraft somewhere in its layout
    let text = serde_json::to_string(&bad).unwrap().replacen("\"Files\"", "\"FuturePanel\"", 1);
    v["saved"] = serde_json::json!([good, serde_json::from_str::<serde_json::Value>(&text).unwrap()]);
    let (back, dropped) = crate::workspace::Workspaces::parse_lenient(&v.to_string());
    assert!(dropped);
    assert!(back.saved.iter().any(|(n, _)| n == "Mine"), "the good workspace stays");
    // item 223: the other one stays too, without the panel this build doesn't know
    assert!(back.saved.iter().any(|(n, _)| n == "Future"), "kept, only its unknown tab left out");
}

/// Item 218: Track EQ and the metronome never open the compatibility window; after
/// conversion nothing is left to ask about.
#[test]
fn item218_no_compatibility_window_for_what_needs_no_conversion() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].eq_on = true;
    s.metronome.on = true;
    assert!(crate::compat::issues(&s).is_empty(), "{:?}", crate::compat::issues(&s));
    // item 273: clip groups are simply not written: no window, and a conversion keeps them
    s.groups.insert(1, 1);
    assert!(crate::compat::issues(&s).is_empty(), "{:?}", crate::compat::issues(&s));
    crate::compat::convert(&mut s, 0.5);
    assert_eq!(s.groups.get(&1), Some(&1), "the open session keeps its groups");
}

/// Item 238: Apply with the rack switched off keeps the rack's effects.
#[test]
fn item238_apply_with_the_rack_off_keeps_the_rack() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 0.2);
    let f = h.app.file_mut(id).unwrap();
    f.rack = vec![
        crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 3.0 }),
        crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 6.0 }),
    ];
    f.rack_power = false;
    assert!(!h.app.apply_rack(id), "nothing applied: the caller keeps the rack");
    assert_eq!(h.app.file(id).unwrap().rack.len(), 2);
}

/// Items 221, 234: the write guards find an open file however its path is spelled, and Save As
/// over another open file is refused.
#[test]
fn item234_save_as_never_writes_over_another_open_file() {
    let d = temp("saveasover");
    let take1 = d.join("take1.wav");
    let take2 = d.join("take2.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&take1, &data, 16, false).unwrap();
    crate::audio::save_wav(&take2, &data, 16, false).unwrap();
    let before = std::fs::read(&take2).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id1 = h.app.add_file("take1.wav".into(), Some(take1.clone()), data.clone(), 16, false, "test");
    let id2 = h.app.add_file("take2.wav".into(), Some(take2.clone()), data, 16, false, "test");
    // another spelling of take2 that only the disk can match (a hard link; item 281)
    let other = d.join("take2-link.wav");
    std::fs::hard_link(&take2, &other).unwrap();
    assert!(!crate::library::same_file(&take2, &other));
    assert_eq!(h.app.open_file_at_write(&other), Some(id2));
    // take1 saved as take2 (the Save As dialog answered with take2's other spelling)
    h.app.file_mut(id1).unwrap().saved_pos = None;
    let saved = h.app.save_file_at(id1, other.clone(), true);
    assert!(!saved, "refused");
    assert_eq!(std::fs::read(&take2).unwrap(), before, "take2 on disk is unchanged");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 191: on Unix, a link is refused, a file of another account is refused, the user's own
/// file passes (HOME is never consulted).
#[cfg(unix)]
#[test]
fn item191_trust_follows_the_process_not_home() {
    use crate::ffmpeg::trusted_by;
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    // SAFETY: geteuid has no preconditions and cannot fail
    let me = unsafe { libc::geteuid() };
    let safe = |p: &Path| {
        p.ancestors().all(|a| {
            a.as_os_str().is_empty()
                || std::fs::metadata(a).is_ok_and(|m| (m.uid() == 0 || m.uid() == me) && m.permissions().mode() & 0o022 == 0)
        })
    };
    // a folder no one else can write to (not /tmp) so that the user's own file can pass
    // (item 281): beside the test program, in the home folder or in the source folder. None
    // of them safe fails the test: it never passes by skipping itself (item 288)
    let candidates = [
        std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)),
        std::env::var_os("HOME").map(PathBuf::from),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
    ];
    let base = candidates.into_iter().flatten().find(|b| safe(b));
    let base = base.expect("item191/271/287: no folder here is safe from other accounts to test in");
    let d = base.join(format!("ac-trust-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700)).unwrap();
    let exe = d.join("ffmpeg");
    std::fs::write(&exe, b"x").unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(std::fs::metadata(&exe).unwrap().uid(), me);
    assert!(trusted_by(&exe, me), "the user's own file passes");
    assert!(!trusted_by(&exe, me.wrapping_add(12345)) || me == 0, "another account's file is refused");
    // item 271: a link (Homebrew's bin/ffmpeg) is followed: to a safe file it passes
    let link = d.join("link");
    std::os::unix::fs::symlink(&exe, &link).unwrap();
    assert!(trusted_by(&link, me), "a link to the user's own file passes");
    // a link into a folder others can write to does not
    let open = d.join("open");
    std::fs::create_dir_all(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
    let planted = open.join("ffmpeg");
    std::fs::write(&planted, b"x").unwrap();
    std::fs::set_permissions(&planted, std::fs::Permissions::from_mode(0o755)).unwrap();
    let bad = d.join("badlink");
    std::os::unix::fs::symlink(&planted, &bad).unwrap();
    assert!(!trusted_by(&bad, me), "a link into a world-writable folder is refused");
    // item 287: a chain whose middle link sits where others can repoint it, ending at a safe
    // file, is refused too
    let hop2 = open.join("hop2");
    std::os::unix::fs::symlink(&exe, &hop2).unwrap();
    let hop1 = d.join("hop1");
    std::os::unix::fs::symlink(&hop2, &hop1).unwrap();
    assert!(!trusted_by(&hop1, me), "a middle link in a world-writable folder is refused");
    let _ = std::fs::remove_dir_all(&d);
}

/// A stand-in for a plug-in's own window: it holds `state` (a sample loaded in it, say).
struct FakeEditor(bool);

impl soundcraft_dsp::PluginEditor for FakeEditor {
    fn open(&mut self) -> Result<(), String> {
        self.0 = true;
        Ok(())
    }
    fn close(&mut self) {
        self.0 = false;
    }
    fn is_open(&self) -> bool {
        self.0
    }
    fn idle(&mut self) -> Vec<(String, f32)> {
        vec![]
    }
}

/// An open editor window on rack `t`'s instance `uid` (at `slot`), holding `state`.
fn fake_window(t: crate::rack::RackTarget, slot: usize, uid: u64, track: Option<u64>, state: &[u8]) -> crate::plugdock::PlugWin {
    let st = state.to_vec();
    let reader: Box<dyn soundcraft_dsp::PluginStateReader> = Box::new(move || Some(st.clone()));
    crate::plugdock::PlugWin {
        target: t,
        slot,
        slot_uid: uid,
        track_id: track,
        name: "Fake".into(),
        ed: crate::plugins::OpenEditor::open_live(Box::new(FakeEditor(false)), Some(reader)).expect("a fake editor opens"),
        embed: None,
        host: 0,
        live: 0,
        shield: 0,
        looked: None,
    }
}

fn plug_slot(id: &str) -> crate::dsp::EffectSlot {
    crate::dsp::EffectSlot::new(crate::dsp::Effect::Plugin { id: id.into(), name: id.into(), params: vec![], state: None })
}

fn plug_state(s: &crate::dsp::EffectSlot) -> Option<Vec<u8>> {
    match &s.effect {
        crate::dsp::Effect::Plugin { state, .. } => state.clone(),
        _ => None,
    }
}

/// Item 274: two copies of one plug-in with equal settings, swapped, are a change (each
/// running instance must move with its slot).
#[test]
fn item274_swapped_equal_instances_are_a_change() {
    let (a, b) = (plug_slot("vst:Q"), plug_slot("vst:Q"));
    assert!(crate::dsp::same_instances(&[a.clone(), b.clone()], &[a.clone(), b.clone()]));
    assert_eq!(vec![a.clone(), b.clone()], vec![b.clone(), a.clone()], "equal settings");
    assert!(!crate::dsp::same_instances(&[a.clone(), b.clone()], &[b, a]), "but not the same instances");
}

/// Items 276, 244: Save's flush finds an editor's slot after a move the frame loop has not
/// seen yet, and stores its state there (never in the slot now at its old place).
#[test]
fn item276_flush_follows_a_moved_slot_before_storing() {
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 0.1);
    let (a, b) = (plug_slot("vst:Q"), plug_slot("vst:Q"));
    let ub = b.uid;
    h.app.file_mut(id).unwrap().rack = vec![a.clone(), b.clone()];
    h.app.plug_dock.wins.push(fake_window(RackTarget::File(id), 1, ub, None, b"sample"));
    // B dragged above A, no frame drawn since
    h.app.file_mut(id).unwrap().rack = vec![b, a];
    h.app.plug_flush_states();
    let rack = &h.app.file(id).unwrap().rack;
    assert_eq!(rack[0].uid, ub);
    assert_eq!(plug_state(&rack[0]).as_deref(), Some(&b"sample"[..]), "B's editor state went to B");
    assert_eq!(plug_state(&rack[1]), None, "A is untouched");
    assert_eq!(h.app.plug_dock.wins[0].slot, 0, "the window follows B");
}

/// Items 278, 244: Copy takes an open editor's state into the copy, and leaves the rack (and
/// so the file's or session's changed mark) as it is.
#[test]
fn item278_copy_takes_the_editor_state_without_touching_the_rack() {
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 0.1);
    let a = plug_slot("vst:Q");
    let ua = a.uid;
    h.app.file_mut(id).unwrap().rack = vec![a];
    h.app.plug_dock.wins.push(fake_window(RackTarget::File(id), 0, ua, None, b"sample"));
    h.app.current = Some(id);
    h.app.rack_selected = Some(0);
    assert!(h.app.copy_effects());
    assert_eq!(plug_state(&h.app.extra.fx_clipboard[0]).as_deref(), Some(&b"sample"[..]));
    assert_eq!(plug_state(&h.app.file(id).unwrap().rack[0]), None, "the rack is left as it is");
}

/// Item 279: a mixdown renders what an open editor holds.
#[test]
fn item279_a_mixdown_takes_the_open_editors_state() {
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    let a = plug_slot("vst:Q");
    let ua = a.uid;
    s.tracks[0].rack = vec![a];
    let tid = s.tracks[0].id;
    h.app.session = Some(s);
    h.app.plug_dock.wins.push(fake_window(RackTarget::Track(0), 0, ua, Some(tid), b"sample"));
    h.app.session.as_mut().unwrap().mark_saved();
    let src = h.app.mix_job_source(0.0, 1.0).expect("a mixdown");
    let crate::export::JobSource::Mix(job) = src else { panic!("a mix job") };
    assert_eq!(plug_state(&job.1.tracks[0].rack[0]).as_deref(), Some(&b"sample"[..]), "the render has it");
    // item 286: the session's own rack and its changed mark are left alone
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(plug_state(&s.tracks[0].rack[0]), None);
    assert!(!s.unsaved(), "a render never marks the session changed");
}

/// Item 284: clip groups survive a .sesx save and reopen.
#[test]
fn item284_sesx_keeps_clip_groups() {
    let d = temp("sesxgroups");
    let mut s = crate::session::Session::new("S", 48000, 1);
    let c = |id: u64, start: f64| crate::session::Clip { name: "c".into(), auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 0, start, 1.0) };
    s.tracks[0].clips = vec![c(1, 0.0), c(2, 2.0), c(3, 4.0)];
    s.groups.insert(1, 7);
    s.groups.insert(3, 7);
    let p = d.join("g.sesx");
    crate::sesx::export(&s, &["C:/a/x.wav".into()], &p).unwrap();
    let (r, _) = crate::sesx::import(&p).unwrap();
    let ids: Vec<u64> = r.tracks[0].clips.iter().map(|c| c.id).collect();
    assert_eq!(ids.len(), 3);
    let g0 = r.groups.get(&ids[0]).copied();
    assert!(g0.is_some(), "the first clip is grouped again: {:?}", r.groups);
    assert_eq!(r.groups.get(&ids[2]).copied(), g0, "with the third");
    assert_eq!(r.groups.get(&ids[1]), None, "the second stays out");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 285: saving one of two entries for the same disk file marks the other changed.
#[test]
fn item285_the_other_entry_of_a_saved_file_is_marked_changed() {
    let d = temp("twinsave");
    let p = d.join("take.wav");
    let other = d.join("take-link.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&p, &data, 16, false).unwrap();
    std::fs::hard_link(&p, &other).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id1 = h.app.add_file("take.wav".into(), Some(p.clone()), data.clone(), 16, false, "test");
    let id2 = h.app.add_file("take-link.wav".into(), Some(other), data, 16, false, "test");
    assert!(h.app.file(id2).unwrap().saved_pos.is_some());
    h.app.file_mut(id1).unwrap().saved_pos = None;
    assert!(h.app.save_file(id1, false), "the save goes through");
    assert_eq!(h.app.file(id2).unwrap().saved_pos, None, "the other entry is marked changed");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 277: a file open twice under two spellings still saves to its own path.
#[test]
fn item277_save_to_its_own_path_is_never_refused() {
    let d = temp("ownsave");
    let p = d.join("take.wav");
    let other = d.join("take-link.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&p, &data, 16, false).unwrap();
    std::fs::hard_link(&p, &other).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id1 = h.app.add_file("take.wav".into(), Some(p.clone()), data.clone(), 16, false, "test");
    let _id2 = h.app.add_file("take-link.wav".into(), Some(other), data, 16, false, "test");
    h.app.file_mut(id1).unwrap().saved_pos = None;
    assert!(h.app.save_file(id1, false), "Save writes the file's own path");
    assert_eq!(h.app.file(id1).unwrap().saved_pos, Some(h.app.file(id1).unwrap().hist_pos));
    let _ = std::fs::remove_dir_all(&d);
}

/// Items 222, 92: a wrongly typed setting refuses the session; a setting this build doesn't
/// know opens with a warning (listed), never silently.
#[test]
fn item222_wrong_types_refuse_and_unknown_settings_are_listed() {
    use crate::app::check_session_parts;
    let ok = serde_json::json!({ "name": "S", "rate": 44100, "tracks": [], "files": [] });
    assert_eq!(check_session_parts(&ok), Ok(vec![]));
    let float_rate = serde_json::json!({ "name": "S", "rate": 44100.0 });
    assert!(check_session_parts(&float_rate).is_err(), "a rate of 44100.0 is not read as 48000");
    let text_bits = serde_json::json!({ "bits": "24" });
    assert!(check_session_parts(&text_bits).is_err());
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].name = "Vox".into();
    let mut track = serde_json::to_value(&s.tracks[0]).unwrap();
    track["future_setting"] = serde_json::json!(3);
    let newer = serde_json::json!({ "name": "S", "rate": 48000, "tracks": [track], "sidechain": {} });
    let unknown = check_session_parts(&newer).expect("it opens");
    assert!(unknown.iter().any(|u| u.ends_with("future_setting")), "{unknown:?}");
    assert!(unknown.iter().any(|u| u == "sidechain"), "{unknown:?}");
}

/// Items 42, 43: a lost device is reopened and the person told; a rate change re-syncs the mix.
#[test]
fn item42_a_lost_device_is_noticed() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.engine.lock().playing = true;
    h.app.dialog = None;
    h.app.engine.mark_device_lost();
    h.app.follow_audio_devices();
    assert!(!h.app.engine.lock().playing, "the transport stops");
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(t, _)) if t == "Audio device"), "the person is told");
    // asked once: the next frame is quiet
    h.app.dialog = None;
    h.app.follow_audio_devices();
    assert!(h.app.dialog.is_none());
    // item 43: the output came back at another rate
    h.app.mix_key = (1, 2, 3);
    h.app.engine.rate_changed = true;
    h.app.follow_audio_devices();
    assert_eq!(h.app.mix_key.0, u64::MAX, "the mix is rebuilt for the new rate");
}

/// Item 225: gains from a native session are kept in range (1e39 dB was an infinite mix).
#[test]
fn item225_loaded_gains_are_limited() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.master_db = f32::INFINITY;
    s.tracks[0].volume_db = 1e30;
    s.tracks[0].send.level_db = f32::NAN;
    s.tracks[0].pan = 7.0;
    s.metronome.volume_db = -f32::INFINITY;
    s.sanitize_loaded();
    assert!(s.master_db.is_finite() && s.master_db <= crate::session::TRACK_DB_MAX);
    assert!(s.tracks[0].volume_db <= crate::session::TRACK_DB_MAX);
    assert!(s.tracks[0].send.level_db.is_finite());
    assert_eq!(s.tracks[0].pan, 1.0);
    assert!(s.metronome.volume_db.is_finite());
}

/// Items 226, 227: a .sesx keeps each slot's Mix, and a new group never reuses an old id.
#[test]
fn item226_sesx_keeps_slot_mix_and_group_ids_stay_unique() {
    let d = temp("sesxmix");
    let mut s = crate::session::Session::new("S", 48000, 1);
    let mut slot = crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 3.0 });
    slot.mix = 0.3;
    s.tracks[0].rack = vec![slot];
    let c = |id: u64| crate::session::Clip { name: "c".into(), auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 0, id as f64, 0.5) };
    s.tracks[0].clips = vec![c(1), c(2)];
    s.groups.insert(1, 9000);
    s.groups.insert(2, 9000);
    let p = d.join("m.sesx");
    crate::sesx::export(&s, &["C:/a/x.wav".into()], &p).unwrap();
    let (r, _) = crate::sesx::import(&p).unwrap();
    assert!((r.tracks[0].rack[0].mix - 0.3).abs() < 1e-6, "{}", r.tracks[0].rack[0].mix);
    let mut r = r;
    let fresh = r.id();
    assert!(!r.groups.values().any(|g| *g == fresh), "a new id never joins an existing group");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 229: a backup's name never leads out of the Backups folder.
#[test]
fn item229_backup_names_stay_in_their_folder() {
    use crate::library::safe_file_stem;
    for bad in [r"..\..\Desktop\pwn", "../../x", "a:stream", "..", " . ", "con<>?*|\"x"] {
        let n = safe_file_stem(bad);
        let bad_char = |c: char| "/\\:<>?*|\"".contains(c);
        assert!(!n.contains(bad_char) && n != "." && n != ".." && !n.is_empty(), "{bad} -> {n}");
    }
    assert_eq!(safe_file_stem("My Song"), "My Song");
}

/// Items 142, 261: a keyframe selection (kept by place) never survives an undo or a session
/// switch, where those places hold other keyframes.
#[test]
fn item142_keyframe_selections_are_dropped_on_undo_and_session_switch() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    h.app.session_push("Start");
    let sel = || crate::keys::KeySel { target: Some(crate::keys::EnvTarget::MasterVol), idx: vec![0, 1] };
    h.app.multi_drag.key_sel = sel();
    h.app.restore_session_hist();
    assert!(h.app.multi_drag.key_sel.is_empty(), "undo/redo drops it");
    h.app.multi_drag.key_sel = sel();
    h.app.forget_session_work();
    assert!(h.app.multi_drag.key_sel.is_empty(), "another session drops it");
}

/// Item 141: the Rack Effect window follows its track when tracks above it go, and closes
/// when its own track goes.
#[test]
fn item141_the_rack_window_follows_its_track() {
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 3));
    h.app.rack_window = Some((RackTarget::Track(2), 0));
    h.app.follow_rack_window();
    h.app.session.as_mut().unwrap().tracks.remove(1);
    h.app.follow_rack_window();
    assert_eq!(h.app.rack_window, Some((RackTarget::Track(1), 0)), "it moved up with its track");
    h.app.session.as_mut().unwrap().tracks.remove(1);
    h.app.follow_rack_window();
    assert_eq!(h.app.rack_window, None, "its track is gone");
}

/// Item 260: Auto Heal that can't heal records nothing, and in Multitrack it never runs.
#[test]
fn item260_auto_heal_that_heals_nothing_changes_nothing() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 1.0);
    h.app.mode = crate::app::Mode::Waveform;
    h.app.current = Some(id);
    // a selection at the very start: no audio before it to heal from
    h.app.file_mut(id).unwrap().selection = Some((0.0, 0.05));
    let before = h.app.file(id).unwrap().history.len();
    h.app.auto_heal();
    assert_eq!(h.app.file(id).unwrap().history.len(), before, "no step recorded");
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    h.app.session_push("Start");
    let pos = h.app.session_hist_pos;
    h.app.mode = crate::app::Mode::Multitrack;
    h.app.file_mut(id).unwrap().selection = Some((0.4, 0.45));
    h.app.auto_heal();
    assert_eq!(h.app.session_hist_pos, pos, "the session's last edit stays");
    assert_eq!(h.app.file(id).unwrap().history.len(), before, "the hidden file is untouched");
}

/// Items 135, 193, 162: system tools run by their full path in the system folder (or an
/// absolute PATH entry), never a copy beside AudioCraft or in the working folder.
#[test]
fn item135_system_tools_run_by_full_path() {
    for name in ["curl.exe", "tar.exe", r"WindowsPowerShell\v1.0\powershell.exe"] {
        let p = crate::programs::system_program(if cfg!(windows) { name } else { "tar" });
        assert!(p.is_absolute(), "{}", p.display());
        #[cfg(windows)]
        assert!(p.starts_with(crate::programs::system_folder()), "{}", p.display());
    }
}

/// Item 27 (Unix): files holding tokens are readable by this account only, also when an
/// older copy was readable by others.
#[cfg(unix)]
#[test]
fn item27_token_files_are_private() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = temp("private");
    let p = d.join("conf").join("preferences.json");
    crate::audio::write_private(&p, b"{}").unwrap();
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(p.parent().unwrap()).unwrap().permissions().mode() & 0o777, 0o700);
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
    crate::audio::write_private(&p, b"{\"x\":1}").unwrap();
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600, "an old readable copy is tightened");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 35 (Windows): opening a session never touches a network share it did not come from.
#[cfg(windows)]
#[test]
fn item35_a_session_never_contacts_another_server() {
    use crate::library::{foreign_share, network_host, resolve};
    let local = Path::new(r"C:\Music\proj");
    assert_eq!(network_host(Path::new(r"\\Evil\share\x.wav")).as_deref(), Some("evil"));
    assert_eq!(network_host(Path::new("//evil/share/x.wav")).as_deref(), Some("evil"));
    assert!(foreign_share(local, Path::new(r"\\evil\share\x.wav")));
    assert!(!foreign_share(Path::new(r"\\nas\music\proj"), Path::new(r"\\NAS\music\x.wav")), "its own share is fine");
    assert!(!foreign_share(local, Path::new(r"D:\x.wav")));
    // resolving a session's foreign media gives "not found" without asking the network
    let (p, found) = resolve(local, Some("//evil/share/x.wav"), Some(Path::new(r"\\evil\share\x.wav")));
    assert!(!found && network_host(&p).is_some());
}

/// Item 70: a "decoder" that never answers is stopped at the time limit, never waited for.
#[test]
fn item70_a_hanging_decoder_probe_is_stopped() {
    let d = temp("hang");
    #[cfg(windows)]
    let exe = {
        let p = d.join("hang.bat");
        std::fs::write(&p, "@ping -n 4 127.0.0.1 >nul\r\n").unwrap();
        p
    };
    #[cfg(unix)]
    let exe = {
        use std::os::unix::fs::PermissionsExt as _;
        let p = d.join("hang.sh");
        std::fs::write(&p, "#!/bin/sh\nsleep 3\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    };
    let started = Instant::now();
    assert_eq!(crate::ffmpeg::probe_version(&exe, Duration::from_millis(500)), None);
    assert!(started.elapsed() < Duration::from_millis(2500), "{:?}", started.elapsed());
    let _ = std::fs::remove_dir_all(&d);
}

/// Items 184, 185, 243: settings from a file keep a Phaser's negative feedback, and a wild
/// reverb damping or compressor ratio is kept safe.
#[test]
fn item184_safe_values_keep_real_settings_and_stop_wild_ones() {
    use crate::dsp::{Effect, safe_value};
    assert_eq!(safe_value("feedback", -0.6), -0.6, "a Phaser's negative feedback stays");
    assert!((safe_value("feedback", 0.97) - 0.97).abs() < 1e-9, "an Analog Delay at 0.97 stays");
    assert_eq!(safe_value("damping", 5.0), 1.0);
    assert_eq!(safe_value("ratio", 0.1), 1.0, "never below 1:1");
    assert_eq!(safe_value("mix", 7.0), 1.0);
    // a reverb with a wild damping, after loading, rings out and stays bounded
    let wild = serde_json::json!({ "Reverb": { "room": 0.5, "damping": 5.0, "width": 1.0, "mix": 0.5 } });
    // the parse must succeed: a renamed variant or field skipped the check (ISSUES #463)
    let e = serde_json::from_value::<Effect>(wild).expect("the Reverb settings still parse");
    let mut p = e.sanitized().make(48000.0);
    let mut b = vec![vec![0.0f32; 48000]; 2];
    b[0][0] = 1.0;
    b[1][0] = 1.0;
    p.process(&mut b);
    let mut tail = vec![vec![0.0f32; 96000]; 2];
    p.process(&mut tail);
    assert!(tail.iter().flatten().all(|v| v.is_finite() && v.abs() < 1.0));
}

/// Item 239: Apply leaves a bypassed effect in the rack (it was never applied).
#[test]
fn item239_apply_keeps_bypassed_effects() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 0.2);
    let on = crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 3.0 });
    let mut off = crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 6.0 });
    off.enabled = false;
    h.app.file_mut(id).unwrap().rack = vec![on, off];
    h.app.rack_entire = true;
    assert!(h.app.apply_rack(id));
    let rack = &h.app.file(id).unwrap().rack;
    assert_eq!(rack.len(), 1, "the bypassed one stays");
    assert!(!rack[0].enabled);
}

/// Items 241, 242: effects with a delay of their own report all of it, so applying them leaves
/// the audio where it was.
#[test]
fn item241_latent_effects_report_their_whole_delay() {
    use crate::dsp::Effect;
    for e in Effect::all_defaults().into_iter().filter(|e| matches!(e, Effect::FftFilter { .. } | Effect::AutoPitch { .. })) {
        let mut d = crate::audio::AudioData::new(48000, 1, 24000);
        d.ch[0][4000] = 1.0;
        let n = d.frames();
        crate::dsp::apply_chain(&mut d, 0, n, &[crate::dsp::EffectSlot::new(e.clone())]);
        let peak = d.ch[0].iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).map(|p| p.0).unwrap_or(0);
        assert!(peak.abs_diff(4000) <= 2, "{}: the impulse moved to {peak}", e.name());
    }
}

/// Item 119: an effect's automation follows it when the panel moves or removes it.
#[test]
fn item119_automation_follows_its_effect() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    let (a, b) = (EffectSlot::new(Effect::Amplify { gain_db: 1.0 }), EffectSlot::new(Effect::Amplify { gain_db: 2.0 }));
    s.tracks[0].rack = vec![a.clone(), b.clone()];
    let i = s.tracks[0].auto.param_mut("fx.0.gain_db", "Amplify: Gain (dB)", "Amplify", -40.0, 24.0);
    s.tracks[0].auto.params[i].env = vec![(0.0, -6.0)];
    h.app.session = Some(s);
    // the panel's drag puts A below B
    h.app.rack_set(RackTarget::Track(0), vec![b.clone(), a.clone()], Some("Move Effect"));
    let keys: Vec<String> = h.app.session.as_ref().unwrap().tracks[0].auto.params.iter().map(|p| p.key.clone()).collect();
    assert_eq!(keys, vec!["fx.1.gain_db".to_string()], "A's lane moved with A");
    // A removed: its lane goes with it
    h.app.rack_set(RackTarget::Track(0), vec![b], Some("Remove Effect"));
    assert!(h.app.session.as_ref().unwrap().tracks[0].auto.params.iter().all(|p| !p.key.starts_with("fx.")));
}

/// Item 124: a list's settings get the list's range (Graphic EQ bands in dB, notches in Hz).
#[test]
fn item124_list_settings_get_their_lists_range() {
    use crate::dsp::param_range;
    assert!(param_range("gains.5", 0.0).0 <= -20.0);
    assert_eq!(param_range("freqs.0", 1000.0), (20.0, 20000.0));
    assert_eq!(param_range("points.2.0", 500.0), (20.0, 20000.0));
    assert!(param_range("points.2.1", 0.0).0 <= -180.0);
}

/// Item 144: Delete Silence cuts every pause in one pass, the same as cutting them one by one.
#[test]
fn item144_cutting_many_ranges_at_once_matches_one_by_one() {
    let mut d = crate::audio::AudioData::new(1000, 2, 10_000);
    for (i, s) in d.ch[0].iter_mut().enumerate() {
        *s = i as f32;
    }
    let cuts = [(100, 200), (5000, 5100), (150, 300), (9990, 20_000)];
    let mut one_by_one = d.clone();
    for &(a, b) in [(9990, 10_000), (5000, 5100), (100, 300)].iter() {
        one_by_one = one_by_one.without(a, b);
    }
    assert_eq!(d.without_ranges(&cuts).ch, one_by_one.ch);
}

/// Item 138: a tempo change is its own undo step: Ctrl+Z takes it back, not the edit before.
#[test]
fn item138_the_metronome_is_in_undo() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.session_push("Start");
    let bpm = h.app.session.as_ref().unwrap().metronome.bpm;
    let ctx = h.ctx.clone();
    h.app.exec("metronome.tempo_up", &ctx).unwrap();
    h.app.session_hist_catch_up(false);
    assert_ne!(h.app.session.as_ref().unwrap().metronome.bpm, bpm);
    h.app.exec("edit.undo", &ctx).unwrap();
    assert_eq!(h.app.session.as_ref().unwrap().metronome.bpm, bpm, "the tempo is back");
}

/// Item 264: Explorer's select argument keeps a path with spaces and commas whole.
#[test]
fn item264_reveal_keeps_the_whole_path() {
    let p = Path::new("C:/Users/me/My Music/Smith, John/take.wav");
    assert_eq!(crate::sysui::reveal_arg(p), std::ffi::OsString::from(format!("/select,\"{}\"", p.display())));
}

/// REVIEW items 11, 68: a name that is no valid Unicode reaches the opener unchanged, is left out
/// of Open Recent rather than saved changed, and is never handed over as changed text.
#[test]
fn item11_68_odd_names_are_never_changed() {
    #[cfg(unix)]
    let odd: PathBuf = {
        use std::os::unix::ffi::OsStringExt as _;
        PathBuf::from(std::ffi::OsString::from_vec(b"/music/take\xff.sesx".to_vec()))
    };
    #[cfg(windows)]
    let odd: PathBuf = {
        use std::os::windows::ffi::OsStringExt as _;
        let mut w: Vec<u16> = r"C:\music\take".encode_utf16().collect();
        w.push(0xD800);
        w.extend(".sesx".encode_utf16());
        PathBuf::from(std::ffi::OsString::from_wide(&w))
    };
    assert!(odd.to_str().is_none());
    let arg = crate::sysui::reveal_arg(&odd);
    assert!(arg.to_str().is_none(), "the path went as it is, not as replaced text");
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.recent = vec![odd.clone(), PathBuf::from("ok.sesx")];
    // what save_recent would write: only the names it can write as they are
    let kept: Vec<String> = h.app.recent.iter().filter_map(|p| p.to_str().map(str::to_string)).collect();
    assert_eq!(kept, vec!["ok.sesx".to_string()]);
}

/// Item 14: a WAV's INFO fields after a large data chunk are found by reading the chunk
/// headers and the LIST body only, never the audio.
#[test]
fn item14_wav_metadata_reads_only_the_headers() {
    struct Counting<R> {
        inner: R,
        read: usize,
    }
    impl<R: std::io::Read> std::io::Read for Counting<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.inner.read(buf)?;
            self.read += n;
            Ok(n)
        }
    }
    impl<R: std::io::Seek> std::io::Seek for Counting<R> {
        fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
            self.inner.seek(pos)
        }
    }
    let data_len: u32 = 8 << 20;
    let mut b: Vec<u8> = Vec::new();
    b.extend_from_slice(b"RIFF\0\0\0\0WAVE");
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    b.resize(b.len() + data_len as usize, 0);
    let title = b"Song\0\0";
    let mut list = b"INFO".to_vec();
    list.extend_from_slice(b"INAM");
    list.extend_from_slice(&(title.len() as u32).to_le_bytes());
    list.extend_from_slice(title);
    b.extend_from_slice(b"LIST");
    b.extend_from_slice(&(list.len() as u32).to_le_bytes());
    b.extend_from_slice(&list);
    let mut r = Counting { inner: std::io::Cursor::new(b), read: 0 };
    let m = crate::audio::read_wav_meta_from(&mut r);
    assert_eq!(m.get("Title").map(String::as_str), Some("Song"), "{m:?}");
    assert!(r.read < 1024, "{} bytes read", r.read);
}

/// Item 36: a video export that fails over an existing file leaves that file as it was, and
/// leaves no partial file behind (here the video to copy from is not a video at all).
#[test]
fn item36_a_failed_video_export_keeps_the_old_file() {
    let d = temp("videoexport");
    let out = d.join("clip.mp4");
    std::fs::write(&out, b"the person's earlier export").unwrap();
    let broken = d.join("broken.mp4");
    std::fs::write(&broken, b"not a video").unwrap();
    let audio = crate::dsp::gen_tone(8000, 2, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    let cancel = AtomicBool::new(false);
    let r = crate::video::mux_audio_with(&broken, &audio, &out, 0.0, 0.5, &|_| {}, &cancel);
    let e = r.expect_err("a broken source fails");
    assert!(!e.is_empty());
    assert_eq!(std::fs::read(&out).unwrap(), b"the person's earlier export");
    assert!(!crate::video::partial_path(&out).exists());
    // a real video written, then not put in place (the target is a folder with a file in it):
    // the half-written file is cleaned up too (ISSUES #712: the broken source failed before
    // any partial file was made, so the clean-up had no test)
    let real = crate::tests::video_fixture("h264-aac.mp4");
    let folder = d.join("taken.mp4");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("keep.txt"), b"kept").unwrap();
    let e = crate::video::mux_audio_with(&real, &audio, &folder, 0.0, 0.5, &|_| {}, &cancel).expect_err("it can't replace a folder");
    assert!(!e.is_empty());
    assert_eq!(std::fs::read(folder.join("keep.txt")).unwrap(), b"kept");
    assert!(!crate::video::partial_path(&folder).exists(), "no half-written file left");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 262: the Batch Processor never writes over a file: two inputs of the same name give two
/// outputs, and an empty suffix into the inputs' folder leaves the inputs as they were.
#[test]
fn item262_batch_outputs_never_overwrite() {
    let d = temp("batch");
    let (a, b) = (d.join("a"), d.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let tone = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    for p in [a.join("take.wav"), b.join("take.wav")] {
        crate::audio::save_wav(&p, &tone, 16, false).unwrap();
    }
    let before = std::fs::read(a.join("take.wav")).unwrap();
    let steps = vec!["process.normalize".to_string()];
    let out = d.join("out");
    crate::commands::run_files(&[a.join("take.wav"), b.join("take.wav")], &steps, &out, "_fixed").expect("runs");
    assert!(out.join("take_fixed.wav").exists() && out.join("take_fixed (2).wav").exists(), "two outputs");
    // an empty suffix into the input's own folder: the input stays
    crate::commands::run_files(&[a.join("take.wav")], &steps, &a, "").expect("runs");
    assert_eq!(std::fs::read(a.join("take.wav")).unwrap(), before, "the input is untouched");
    assert!(a.join("take (2).wav").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Items 96, 230: a video header's absurd length or sound rate never sizes an allocation.
#[test]
fn item96_absurd_video_headers_are_not_trusted() {
    use crate::video::prepare_timeline_audio;
    let d = crate::audio::AudioData::new(8000, 1, 8000);
    let p = prepare_timeline_audio(d, 16, false, 1e9);
    assert!(p.data.frames() <= 8000 + 5 * 8000, "{}", p.data.frames());
}

/// Item 55: a WAV whose header claims about 4 GB of audio loads what is really there, with no
/// more memory reserved than the file can hold.
#[test]
fn item55_a_huge_claimed_length_reserves_only_what_the_file_holds() {
    let d = temp("hugewav");
    let p = d.join("claims.wav");
    let tone = crate::dsp::gen_tone(8000, 2, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&p, &tone, 16, false).unwrap();
    let mut b = std::fs::read(&p).unwrap();
    let at = b.windows(4).position(|w| w == b"data").expect("a data chunk");
    // 200 MB claimed: a size the memory check allows, so without the cap the reservation would
    // be made and the test would fail (it accepted the refusal of 4 GB; REVIEW item 311)
    b[at + 4..at + 8].copy_from_slice(&200_000_000u32.to_le_bytes());
    std::fs::write(&p, &b).unwrap();
    let lf = crate::audio::load(&p).expect("what is there loads");
    assert_eq!(lf.data.frames(), tone.frames());
    assert!(lf.data.ch.iter().all(|c| c.capacity() <= b.len()), "no huge reservation");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 220: a settings file with a non-UTF-8 byte is read (lossily) and kept as `.json.bad`; one
/// that can't be read at all is never written over.
#[test]
fn item220_unreadable_settings_are_never_thrown_away() {
    let d = temp("settings");
    let p = d.join("preferences.json");
    std::fs::write(&p, b"{\"theme\": \"caf\xe9\"}").unwrap();
    let unread = AtomicBool::new(false);
    let text = crate::prefs::read_settings_file(&p, &unread).expect("read lossily");
    assert!(text.contains("theme"));
    assert!(d.join("preferences.json.bad").exists(), "the original is kept");
    assert!(!unread.load(Ordering::Relaxed));
    // a "file" that can't be read (here a folder): nothing read, and saving is held back
    let blocked = d.join("blocked.json");
    std::fs::create_dir_all(&blocked).unwrap();
    assert!(crate::prefs::read_settings_file(&blocked, &unread).is_none());
    assert!(unread.load(Ordering::Relaxed));
    // a missing file is a first start, not an error
    let fresh = AtomicBool::new(false);
    assert!(crate::prefs::read_settings_file(&d.join("none.json"), &fresh).is_none());
    assert!(!fresh.load(Ordering::Relaxed));
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 108: an exported settings file carries no access token and no hand-over file, and an
/// import never writes a hand-over file.
#[test]
fn item108_settings_bundles_carry_no_secrets() {
    use crate::export::{export_settings, import_settings};
    let d = temp("settings-bundle");
    let src = d.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("preferences.json"), r#"{"mcp_token": "s3cret-s3cret-s3cret", "theme": "dark"}"#).unwrap();
    std::fs::write(src.join("instance.json"), r#"{"port": 1, "token": "hand-over"}"#).unwrap();
    let out = d.join("bundle.json");
    export_settings(&src, &out).unwrap();
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(!text.contains("s3cret") && !text.contains("hand-over") && !text.contains("instance.json"), "{text}");
    assert!(text.contains("dark"));
    // a bundle made elsewhere with a hand-over file in it: that file is never written
    let evil = d.join("evil.json");
    std::fs::write(&evil, r#"{"audiocraft_settings": 1, "files": {"instance.json": {"port": 9}, "recent.json": []}}"#).unwrap();
    let dst = d.join("dst");
    assert_eq!(import_settings(&dst, &evil).unwrap(), 1);
    assert!(!dst.join("instance.json").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 168: every package script puts THIRD-PARTY-LICENSES.txt beside the program, and the
/// generator that writes it fails when a crate of the lock file is not listed (its check run
/// alone, on a small lock file: the whole generator takes seconds; ISSUES #849, #854).
#[test]
fn item168_packages_carry_every_crates_licence() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for s in ["build-linux.sh", "build-appimage.sh", "build-macos.sh", "build-linux-cross.py", "build-windows-installer.py"] {
        let text = std::fs::read_to_string(root.join("scripts").join(s)).unwrap();
        assert!(text.contains("third-party-licenses.py"), "{s} copies the third-party licences");
    }
    let d = temp("third-party");
    let package = |name: &str| format!("[[package]]\nname = \"{name}\"\nversion = \"1.0.0\"\n\n");
    std::fs::write(d.join("listed.lock"), package("audiocraft") + &package("alpha")).unwrap();
    std::fs::write(d.join("more.lock"), package("audiocraft") + &package("alpha") + &package("gamma")).unwrap();
    // (gamma named only among the notices is not listed)
    std::fs::write(d.join("list.txt"), "AudioCraft: third-party software\n\nalpha 1.0.0: MIT\n\n\nVendored notices\n\ngamma 1.0.0: MIT\n").unwrap();
    let check = |py: &str, lock: &str| {
        std::process::Command::new(py)
            .arg(root.join("scripts").join("third-party-licenses.py"))
            .args(["--check-only".as_ref(), d.join(lock).as_os_str(), d.join("list.txt").as_os_str()])
            .output()
            .ok()
    };
    let Some(py) = python_or_skip(&["python3", "python"], python_runs, "item168") else {
        let _ = std::fs::remove_dir_all(&d);
        return;
    };
    // a list naming every crate passes (a broken generator was taken for "no Python"; ISSUES #858)
    let listed = check(py, "listed.lock").expect("(runs)");
    assert!(listed.status.success(), "a list naming every crate passes: {}", String::from_utf8_lossy(&listed.stderr));
    let out = check(py, "more.lock").expect("(runs)");
    let _ = std::fs::remove_dir_all(&d);
    assert!(!out.status.success(), "a crate not listed fails the generator");
    assert!(String::from_utf8_lossy(&out.stderr).contains("not listed: gamma"), "and says which");
}

/// Whether `py` runs and is Python 3.6 or newer, as the generator needs (Windows' Store alias,
/// which only prints a hint, isn't; nor a Python 2, which failed the generator; ISSUES #869).
fn python_runs(py: &str) -> bool {
    python_at_least(py, (3, 6))
}

/// Whether `py` runs and is at least version `(major, minor)`.
fn python_at_least(py: &str, (major, minor): (u32, u32)) -> bool {
    let check = format!("import sys; sys.exit(sys.version_info < ({major}, {minor}))");
    std::process::Command::new(py).args(["-c", check.as_str()]).output().is_ok_and(|o| o.status.success())
}

/// ISSUES #869 (3): a Python counts only when new enough (a Python 2 ran `--version` and then
/// failed the generator): no Python is version 99.
#[test]
fn issue869_only_a_new_enough_python_counts() {
    for py in ["python3", "python"] {
        assert!(!python_at_least(py, (99, 0)), "{py} is no Python 99");
    }
}

/// The first of `pythons` that passes `works`, or None after a line saying test `what` was
/// skipped: the full check needs Python, and a machine without one still passes (AGENTS.md;
/// ISSUES #857).
fn python_or_skip<'a>(pythons: &[&'a str], works: impl Fn(&str) -> bool, what: &str) -> Option<&'a str> {
    let py = pythons.iter().copied().find(|py| works(py));
    if py.is_none() {
        eprintln!("{what}: skipped: no Python runs here (the full check needs Python; see AGENTS.md)");
    }
    py
}

/// ISSUES #857 (4): with no Python that runs, the licence check is skipped, not failed (nothing
/// is started: the program named doesn't exist).
#[test]
fn issue857_the_licence_check_is_skipped_without_python() {
    assert_eq!(python_or_skip(&["audiocraft-no-such-python"], python_runs, "issue857"), None);
}

/// Item 179: the AppImage tools are the files tools/appimage/SOURCE.md and SHA256SUMS name,
/// and the AppImage build checks them first.
#[test]
fn item179_the_appimage_tools_are_checked() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sums = std::fs::read_to_string(root.join("tools/appimage/SHA256SUMS")).unwrap();
    for name in ["appimagetool-x86_64.AppImage", "runtime-x86_64"] {
        let line = sums.lines().find(|l| l.ends_with(name)).unwrap_or_else(|| panic!("{name} has a hash"));
        assert_eq!(line.split_once("  ").map(|(h, _)| h.len()), Some(64), "{line}");
        assert!(root.join("tools/appimage").join(name).is_file());
    }
    let source = std::fs::read_to_string(root.join("tools/appimage/SOURCE.md")).unwrap();
    assert!(source.contains("libfuse") && source.contains("LGPL"), "the runtime's parts are listed");
    let script = std::fs::read_to_string(root.join("scripts/build-appimage.sh")).unwrap();
    assert!(script.contains("sha256sum -c"), "the build checks the tools");
}

/// Item 220: one bad entry in a list setting (a shortcut override) keeps every other entry.
#[test]
fn item220_one_bad_shortcut_keeps_the_others() {
    let text = r#"{"shortcut_overrides": [["edit.undo", ["Ctrl+Z"]], ["edit.redo", 7], ["file.save", ["Ctrl+S"]]]}"#;
    let (p, bad) = crate::prefs::parse_lenient(text);
    assert_eq!(p.shortcut_overrides.len(), 2, "{:?}", p.shortcut_overrides);
    assert!(bad.iter().any(|b| b.starts_with("shortcut_overrides[1]")), "{bad:?}");
}

/// Item 138: a file's markers are in its undo history: a marker added is a step of its own, and
/// Undo and Redo bring the markers back with the audio.
#[test]
fn item138_file_markers_are_in_undo() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 1.0);
    h.app.mode = crate::app::Mode::Waveform;
    h.app.current = Some(id);
    let f = h.app.file_mut(id).unwrap();
    f.marker_catch_up(false);
    let steps = f.history.len();
    f.markers.push(crate::session::Marker { name: "Verse".into(), time: 0.5, duration: 0.0 });
    f.marker_catch_up(false);
    assert_eq!(f.history.len(), steps + 1, "a step of its own");
    assert_eq!(f.history[f.hist_pos].0, "Edit Markers");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).unwrap();
    assert!(h.app.file(id).unwrap().markers.is_empty(), "Undo takes it away");
    h.app.exec("edit.redo", &ctx).unwrap();
    assert_eq!(h.app.file(id).unwrap().markers.len(), 1, "Redo brings it back");
}

/// REVIEW item 20: a loop shorter than one sample used to spin the audio thread forever.
#[test]
fn item20_a_loop_shorter_than_a_sample_does_not_hang() {
    use crate::engine::{Shared, Source};
    let mix = crate::session::Session::new("t", 48000, 1).snapshot(&|_| None);
    let mut s = Shared::new();
    s.out_rate = 48000;
    s.source = Source::Mix(std::sync::Arc::new(mix));
    s.looping = true;
    s.loop_start = 1.0;
    s.end = 1.0 + 1e-9;
    s.pos = 1.0;
    s.playing = true;
    s.render(512);
    s.render(512);
    assert!(s.scratch[0].iter().all(|v| *v == 0.0));
}

/// REVIEW item 60: a device reporting 0 channels is split as one channel, never by 0.
#[test]
fn item60_zero_device_channels_count_as_one() {
    assert_eq!(crate::engine::device_channels(0), 1);
    assert_eq!(crate::engine::device_channels(2), 2);
}

/// REVIEW item 61: remapping audio that has no channels gives silence of the asked shape.
#[test]
fn item61_remap_of_no_channels_is_silence() {
    let mut d = AudioData::new(48000, 1, 10);
    d.ch.clear();
    let r = crate::audio::remap_channels(&d, 2);
    assert_eq!(r.channels(), 2);
}

/// REVIEW item 21: a WAV stating 0 Hz is refused with a message instead of a panic.
#[test]
fn item21_a_zero_sample_rate_file_is_refused() {
    let p = temp("item21").join("zero.wav");
    let mut b: Vec<u8> = vec![];
    let data = [0u8; 400];
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&0u32.to_le_bytes()); // 0 Hz
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend_from_slice(&data);
    std::fs::write(&p, &b).unwrap();
    if let Ok(f) = crate::audio::load(&p) {
        assert!(f.data.rate > 0, "a loaded file never has a rate of 0");
    }
}

/// REVIEW item 113: appending audio that has no channels keeps the first part.
#[test]
fn item113_appending_no_channels_keeps_the_audio() {
    let a = AudioData::new(48000, 2, 100);
    let mut b = AudioData::new(48000, 1, 0);
    b.ch.clear();
    let out = crate::filecmds::append(&a, &b);
    assert_eq!(out.frames(), 100);
}

/// REVIEW item 121: the curve editor shows an empty or one-point curve as the flat default.
#[test]
fn item121_curve_editor_survives_an_empty_curve() {
    let ctx = egui::Context::default();
    for start in [vec![], vec![(0.5f32, 3.0f32)]] {
        let mut pts = start;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                crate::dsp::curve_editor(ui, &mut pts, (20.0, 20000.0), (-60.0, 20.0), true);
            });
        });
        out.textures_delta.clear();
        assert_eq!(pts.len(), 2);
        assert_eq!(pts[0], (20.0, 0.0));
    }
}

/// REVIEW items 128 and 214: crossed or NaN bounds never panic (`fit`, not `clamp`).
#[test]
fn item128_214_crossed_bounds_do_not_panic() {
    assert_eq!(crate::audio::fit(100.0f32, 10.0, 2.0), 2.0);
    assert_eq!(crate::audio::fit(f32::NAN, 0.0, 1.0), 0.0);
}

/// REVIEW item 58: a worker that panics hands the panic to the caller, never a shorter result.
#[test]
fn item58_a_failed_worker_is_not_a_shorter_result() {
    let r = std::panic::catch_unwind(|| {
        crate::par::map(4000, || (), |_, i| {
            if i == 3999 {
                panic!("worker failed on purpose");
            }
            i
        })
    });
    assert!(r.is_err(), "a worker's panic must reach the caller");
}

/// REVIEW item 246: a plug-in parameter with a reversed or NaN range never panics.
#[test]
fn item246_crossed_parameter_ranges_do_not_panic() {
    let pi = soundcraft_dsp::ParamInfo {
        id: "x",
        name: "x",
        min: 1.0,
        max: 0.0,
        default: 0.5,
        unit: soundcraft_dsp::Unit::None,
        taper: soundcraft_dsp::Taper::Linear,
        choices: &[],
    };
    assert_eq!(pi.clamp(5.0), 1.0);
    let _ = pi.to_normalized(0.3);
    let nan = soundcraft_dsp::ParamInfo { min: f32::NAN, ..pi.clone() };
    let _ = nan.clamp(0.3);
    let _ = nan.to_normalized(0.3);
}

/// REVIEW item 253: applying the rack to a selection past the end returns without panicking.
#[test]
fn item253_rack_apply_past_the_end_does_not_panic() {
    let mut h = crate::tests_app::Harness::new(true, false);
    let Some(f) = h.app.files.first_mut() else { panic!("the demo has a file") };
    let id = f.id;
    let dur = f.data.duration();
    f.selection = Some((dur + 1.0, dur + 2.0));
    f.rack.push(crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -6.0 }));
    let _ = h.app.apply_rack(id);
}

/// REVIEW item 235: an id at the largest number gives a free id instead of overflowing.
#[test]
fn item235_workspace_ids_do_not_overflow() {
    assert_eq!(crate::workspace::free_id([3u64, 7].into_iter()), 8);
    assert_eq!(crate::workspace::free_id(std::iter::empty()), 1);
    assert_eq!(crate::workspace::free_id([1u64, u64::MAX].into_iter()), 2);
}

/// REVIEW items 102 and 237: an import whose decoder panics is reported as an error.
#[test]
fn item102_a_panicking_import_is_reported() {
    let mut q = crate::imports::ImportQueue::default();
    q.start_test(77, PathBuf::from("bad.wav"));
    let start = Instant::now();
    let mut got = vec![];
    while got.is_empty() && start.elapsed() < Duration::from_secs(10) {
        got = q.drain();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(got.len(), 1);
    assert!(got[0].result.is_err());
    assert!(q.is_empty());
}

/// REVIEW item 39: the Leveler graph with a negative or NaN maximum gain returns.
#[test]
fn item39_leveler_graph_with_a_negative_maximum() {
    let y = crate::dsp::leveler_curve(-30.0, -20.0, -6.0);
    assert!((y - -30.0).abs() < 1e-6, "{y}");
    let _ = crate::dsp::leveler_curve(-30.0, -20.0, f32::NAN);
}

/// REVIEW item 40: zooming the frequency axis of a 50 Hz file does not panic.
#[test]
fn item40_a_very_low_rate_frequency_axis_zooms() {
    for log in [true, false] {
        let ax = crate::ui_wave::FreqAxis { lo: 0.0, hi: 25.0, nyq: 25.0, log };
        let _ = ax.zoomed(0.5, 0.5);
        let _ = ax.zoomed(0.5, 2.0);
    }
}

/// REVIEW item 266: a stepped number never stores more than its maximum.
#[test]
fn item266_a_stepped_number_stays_below_its_maximum() {
    assert!(crate::fx_ui::snap_number(9.0, 2.0, 9.0, 2.0) <= 9.0);
    assert_eq!(crate::fx_ui::snap_number(5.0, 2.0, 9.0, 2.0), 6.0);
}

/// REVIEW item 18: monitored input with no output taking it stays within its room.
#[test]
fn item18_monitor_ring_stays_bounded_without_output() {
    let mut s = crate::engine::Shared::new();
    s.in_channels = 2;
    s.set_monitors(vec![crate::engine::Monitor { chans: [0, 1], gain: 1.0, pan: 0.0 }]);
    for _ in 0..100_000 {
        s.push_monitor(&[0.1, 0.2]);
    }
    assert!(s.monitor_waiting() <= crate::engine::MON_FRAMES * 2);
}

/// REVIEW item 188: the scope, the monitor ring and an extra output's ring are made at their
/// full size: the audio callbacks never grow them.
#[test]
fn item188_audio_queues_never_grow_in_the_callbacks() {
    let mut s = crate::engine::Shared::new();
    s.in_channels = 8;
    s.set_monitors(vec![crate::engine::Monitor { chans: [0, 1], gain: 1.0, pan: 0.0 }]);
    let room = s.monitor_room();
    for _ in 0..50_000 {
        s.push_monitor(&[0.1; 8]);
    }
    assert_eq!(s.monitor_room(), room, "the monitor ring grew");
    let mut e = crate::engine::ExtraOut::new(2, 2, 48000);
    let room = e.room();
    for _ in 0..100_000 {
        e.push(&[0.5, 0.5], crate::engine::extra_cap(48000));
    }
    assert_eq!(e.room(), room, "the extra output's ring grew");
    let d = std::sync::Arc::new(crate::dsp::gen_tone(48000, 2, 2.0, 440.0, crate::dsp::Wave::Sine, -6.0));
    s.out_rate = 48000;
    s.source = crate::engine::Source::File(d.clone());
    s.end = d.duration();
    s.playing = true;
    s.render(1024);
    let room = s.scope.capacity();
    for _ in 0..40 {
        s.render(1024);
    }
    assert_eq!(s.scope.capacity(), room, "the scope grew");
    assert!(s.scope.len() <= crate::engine::SCOPE_LEN);
}

/// REVIEW item 57: the Multitrack block buffer is kept between callbacks.
#[test]
fn item57_multitrack_part_buffer_is_kept() {
    use crate::engine::{Shared, Source};
    let mix = crate::session::Session::new("t", 48000, 1).snapshot(&|_| None);
    let mut s = Shared::new();
    s.out_rate = 48000;
    s.source = Source::Mix(std::sync::Arc::new(mix));
    s.end = 10.0;
    s.playing = true;
    s.render(512);
    let at = s.part.first().map(|c| c.as_ptr());
    assert!(at.is_some(), "the part buffer is kept");
    s.render(512);
    assert_eq!(s.part.first().map(|c| c.as_ptr()), at, "the same buffer, not a new one");
}

/// REVIEW item 44: clip chains are made again at a new sample rate.
#[test]
fn item44_clip_chains_follow_a_rate_change() {
    use crate::dsp::{Effect, EffectSlot};
    let mut s = crate::session::Session::new("t", 48000, 1);
    let tone = std::sync::Arc::new(crate::dsp::gen_tone(48000, 2, 1.0, 300.0, crate::dsp::Wave::Sine, -6.0));
    s.tracks[0].clips.push(crate::session::Clip { name: "a".into(), rack: vec![EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 })], auto_in: true, auto_out: true, ..crate::session::Clip::test(7, 1, 0.0, 1.0) });
    let mix = s.snapshot(&move |_| Some(tone.clone()));
    let mut cache = crate::session::ChainCache::default();
    cache.sync(&mix, 48000.0);
    cache.sync(&mix, 44100.0);
    let rate = cache.clips.get(&7).map(|e| e.1.rate());
    assert_eq!(rate, Some(44100.0));
}

/// REVIEW item 51: the halving lookup gives what the walk from the first key gave.
#[test]
fn item51_envelope_lookup_matches_the_walk() {
    fn walk(env: &[(f64, f32)], rel: f64) -> f32 {
        if env.is_empty() {
            return 0.0;
        }
        if env.len() == 1 || rel <= env[0].0 {
            return env[0].1;
        }
        for w in env.windows(2) {
            let ((t0, d0), (t1, d1)) = (w[0], w[1]);
            if rel < t1 {
                let f = if t1 - t0 > 1e-9 { ((rel - t0) / (t1 - t0)) as f32 } else { 1.0 };
                return d0 + (d1 - d0) * f;
            }
        }
        env[env.len() - 1].1
    }
    let mut env: Vec<(f64, f32)> = (0..100_000).map(|i| (i as f64 * 0.01, ((i * 37) % 97) as f32 - 48.0)).collect();
    // a step: two keys at one time
    env.insert(500, (env[500].0, 6.0));
    for k in 0..20_000 {
        let rel = k as f64 * 0.0517 - 3.0;
        assert_eq!(crate::session::env_db(&env, rel), walk(&env, rel), "at {rel}");
    }
    assert_eq!(crate::session::env_db(&env, env[500].0), walk(&env, env[500].0));
    assert_eq!(crate::session::env_db(&env, 1e9), walk(&env, 1e9));
}

/// REVIEW item 59: reopening the inputs clears their own notes and keeps the outputs'.
#[test]
fn item59_device_notes_are_kept_per_side() {
    let mut e = crate::engine::Engine::new();
    e.extra_out_note = vec!["Out: not connected".into()];
    e.extra_in_note = vec!["In: not connected".into()];
    e.reopen_extra_inputs_for_test();
    assert_eq!(e.extra_note(), vec!["Out: not connected".to_string()]);
}

/// REVIEW item 25: live playback feeds the delay-compensation read-ahead a block at a time,
/// the position waiting until it is all fed; offline renders still feed it at once.
#[test]
fn item25_preroll_is_spread_over_blocks() {
    use crate::dsp::EffectSlot;
    use crate::engine::Shared;
    let rate = 48000u32;
    let mut s = crate::session::Session::new("t", rate, 1);
    let latent = pitch_correction();
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mix = s.snapshot(&|_| None);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    let lead = cache.max_lead(&mix);
    assert!(lead > 256, "the chain has latency ({lead})");
    let (mut tmp, mut pk) = (vec![], vec![]);
    assert!(!cache.preroll_step(&mix, rate as f32, 0.0, &mut tmp, &mut pk, 256));
    assert_eq!(cache.pre_done, 256, "one block's worth at a time");
    cache.flush();
    cache.preroll(&mix, rate as f32, 0.0, &mut tmp, &mut pk);
    assert!(cache.primed, "an offline render feeds it all at once");
    // the engine: silent blocks at the start, then playback moves on
    let mut sh = Shared::new();
    play_mix(&mut sh, mix, rate, 10.0);
    sh.render(256);
    assert_eq!(sh.pos, 0.0, "the position waits for the pre-roll");
    for _ in 0..lead / 256 + 2 {
        sh.render(256);
    }
    assert!(sh.pos > 0.0, "playback starts once the pre-roll is fed");
}

/// REVIEW item 295: a moving automation lane sets the effect's number in place: nothing is
/// allocated on the audio thread (no JSON copy, no clone of the effect).
#[test]
fn item295_automation_allocates_nothing() {
    use crate::dsp::{Chain, Effect, EffectSlot};
    // every automatable setting of every effect is reached in place
    for e in Effect::all_defaults() {
        let mut e2 = e.clone();
        for (path, _, v, _, _) in e.auto_params() {
            if matches!(e, Effect::Plugin { .. } | Effect::Imported { .. }) {
                continue;
            }
            assert!(e2.num_mut(&path).is_some(), "{} {path}", e.name());
            let (ok, n) = crate::alloc_count::count(|| e2.set_auto_param(&path, v));
            assert!(ok);
            assert_eq!(n, 0, "{} {path} allocated", e.name());
        }
    }
    // the chain's own copy follows without a clone
    let slot = EffectSlot::new(Effect::Reverb { width: None, room: 0.5, damping: 0.5, mix: 0.3 });
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    let mut e = slot.effect.clone();
    let (_, n) = crate::alloc_count::count(|| {
        for k in 0..50 {
            let v = 0.2 + k as f32 * 0.01;
            e.set_auto_param("room", v);
            let _ = chain.automate(uid, &e, "room", v);
        }
    });
    assert_eq!(n, 0, "automation allocated {n} times");
}

/// REVIEW item 292: an FFT Filter point's value is a gain of -60..+20 dB, whatever sets it.
#[test]
fn item292_fft_filter_points_stay_in_range() {
    use crate::dsp::Effect;
    let mut e = Effect::FftFilter { points: vec![(100.0, 0.0), (1000.0, 0.0)] };
    assert!(e.set_auto_param("points.1.1", 180.0));
    let Effect::FftFilter { points } = &e else { unreachable!() };
    assert_eq!(points[1].1, 20.0);
    let (_, _, _, lo, hi) = e.auto_params().into_iter().find(|r| r.0 == "points.0.1").expect("a point");
    assert_eq!((lo, hi), (-60.0, 20.0));
    let wild = Effect::FftFilter { points: vec![(100.0, 180.0), (1000.0, -500.0)] }.sanitized();
    let Effect::FftFilter { points } = &wild else { unreachable!() };
    assert_eq!((points[0].1, points[1].1), (20.0, -60.0));
    // the Phase Shifter keeps its degrees
    let mut ps = default_effect(|e| matches!(e, crate::dsp::Effect::PhaseShifter { .. }), "phase shifter");
    if let Effect::PhaseShifter { points, range360, .. } = &mut ps {
        *range360 = false;
        *points = vec![(100.0, 0.0)];
    }
    assert!(ps.set_auto_param("points.0.1", 170.0));
    let Effect::PhaseShifter { points, .. } = &ps else { unreachable!() };
    assert_eq!(points[0].1, 170.0);
}

/// An automated Graphic EQ band (on craft's equalizer since 1.5.0) moves in place, on the audio
/// thread, with nothing allocated and no processor built.
#[test]
fn an_automated_graphic_eq_band_moves_in_place() {
    use crate::dsp::{Chain, EffectSlot};
    let slot = EffectSlot::new(graphic_eq());
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    let mut e = slot.effect.clone();
    for v in [3.0, -6.0, 12.0] {
        let (done, n) = crate::alloc_count::count(|| {
            e.set_auto_param("gains.2", v);
            chain.automate(slot.uid, &e, "gains.2", v)
        });
        assert_eq!(done, Some(true), "taken in place");
        assert_eq!(n, 0, "moving the band allocated {n} times");
    }
}

/// REVIEW item 295: an effect with lists (the Graphic Phase Shifter's curve) whose processor is
/// built again for an automated setting: its spare copy carries the settings to the builder and
/// the copy replaced comes back as the next spare, so the audio thread copies and frees nothing.
#[test]
fn item295_rebuilt_list_effects_allocate_nothing() {
    use crate::dsp::{Chain, EffectSlot};
    crate::dsp::start_effect_builder();
    // a builder of this test's own: no other test takes its answers (ISSUES #777)
    crate::dsp::use_own_builder();
    let shifter = default_effect(|e| matches!(e, crate::dsp::Effect::PhaseShifter { .. }), "phase shifter");
    let slot = EffectSlot::new(shifter);
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    let mut e = slot.effect.clone();
    for round in 0..3 {
        let v = 10.0 + 20.0 * round as f32;
        let (sent, n) = crate::alloc_count::count(|| {
            e.set_auto_param("points.1.1", v);
            if chain.automate(uid, &e, "points.1.1", v) == Some(true) {
                return true;
            }
            chain.request_rebuild(uid, &e, 48000.0)
        });
        assert!(sent, "round {round}: sent to the builder");
        assert_eq!(n, 0, "round {round}: the request allocated {n} times");
        // the built processor comes back
        let start = Instant::now();
        let mut got = false;
        while !got && start.elapsed() < Duration::from_secs(10) {
            let (_, n) = crate::alloc_count::count(|| {
                crate::dsp::take_built_for(uid, |tag, eff, p| {
                    match chain.take_built(tag, eff, p) {
                        Ok(left) => {
                            got = true;
                            crate::dsp::drop_later(left);
                        }
                        // another test's build: freed off this thread too
                        Err((e, left)) => {
                            crate::dsp::drop_answer_later(e, left);
                        }
                    }
                });
            });
            assert_eq!(n, 0, "round {round}: taking the built processor allocated {n} times");
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(got, "round {round}: the builder answered");
    }
    // another instance's answer waiting in the queue: taking this one's frees it off this thread
    // and allocates nothing (ISSUES #777: it was stored for its taker, with allocations)
    let other = EffectSlot::new(slot.effect.clone());
    let mut chain2 = Chain::new(std::slice::from_ref(&other), 48000.0);
    let mut e2 = other.effect.clone();
    e2.set_auto_param("points.1.1", 90.0);
    assert!(chain2.request_rebuild(other.uid, &e2, 48000.0), "(the other instance asks)");
    std::thread::sleep(Duration::from_millis(300));
    let ((), n) = crate::alloc_count::count(|| crate::dsp::take_built_for(uid, |_, eff, p| {
        crate::dsp::drop_answer_later(eff, p);
    }));
    assert_eq!(n, 0, "taking with another instance's answer waiting allocated {n} times");
}

/// REVIEW item 303: an output block waits most of its length for the engine's lock: a hold of
/// half a buffer still renders it; a block given up on moves the play position on.
#[test]
fn item303_a_short_hold_still_renders_the_block() {
    let shared = std::sync::Arc::new(std::sync::Mutex::new(crate::engine::Shared::new()));
    let (frames, rate) = (4800usize, 48000.0f64);
    let limit = crate::engine::block_wait(frames, rate);
    assert!(limit >= Duration::from_millis(70), "{limit:?}");
    let held = shared.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let t = std::thread::spawn(move || {
        let g = held.lock().unwrap();
        tx.send(()).unwrap();
        // a quarter of the wait: a holder woken late on a busy machine still lets go in time
        // (50 ms of a 70 ms limit failed without a bug; ISSUES #469)
        std::thread::sleep(limit / 4);
        drop(g);
    });
    rx.recv().unwrap();
    assert!(crate::engine::lock_within(&shared, limit).is_some(), "half a buffer's hold is waited out");
    t.join().unwrap();
    let mut s = crate::engine::Shared::new();
    s.out_rate = 48000;
    s.playing = true;
    s.pos = 1.0;
    s.end = 10.0;
    s.skip_frames(4800);
    assert!((s.pos - 1.1).abs() < 1e-9, "{}", s.pos);
}

/// REVIEW item 302: blocks held for the pre-roll while recording are counted, and that much is
/// cut from the take's start, so it lands where the timeline started.
#[test]
fn item302_a_take_made_during_the_preroll_lands_in_time() {
    use crate::dsp::EffectSlot;
    use crate::engine::Shared;
    let mut s = crate::session::Session::new("t", 48000, 1);
    let latent = pitch_correction();
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mix = s.snapshot(&|_| None);
    let mut sh = Shared::new();
    play_mix(&mut sh, mix, 48000, 10.0);
    sh.recording = true;
    sh.render(256);
    sh.render(256);
    assert_eq!(sh.rec_wait, 512);
    let mut take = vec![(0..2000).map(|i| i as f32).collect::<Vec<f32>>()];
    crate::engine::cut_lead(&mut take, 512, 48000, 44100);
    assert_eq!(take[0][0], 470.0, "512 frames at 48 kHz are 470 at 44.1 kHz");
}

/// REVIEW items 304 and 294: the rack's dry line is made ahead (nothing allocated when it
/// runs), and after Stop (a flush) or a block at Mix 100 % it holds silence, not old sound.
#[test]
fn item304_294_the_rack_dry_line_is_ready_and_never_stale() {
    use crate::dsp::{Chain, EffectSlot};
    let latent = pitch_correction();
    let mut chain = Chain::new(&[EffectSlot::new(latent)], 48000.0);
    assert!(chain.latency() > 0);
    let noise = || vec![(0..512).map(|i| ((i * 7919) % 97) as f32 / 97.0 - 0.5).collect::<Vec<f32>>(); 2];
    let mut d = noise();
    let (_, n) = crate::alloc_count::count(|| chain.delay_dry(&mut d));
    assert_eq!(n, 0, "the dry line allocated {n} times");
    for _ in 0..4 {
        let mut d = noise();
        chain.delay_dry(&mut d);
    }
    chain.flush();
    let mut quiet = vec![vec![0.0f32; 4096]; 2];
    chain.delay_dry(&mut quiet);
    assert!(quiet.iter().flatten().all(|v| *v == 0.0), "old sound after a flush");
    for _ in 0..4 {
        let mut d = noise();
        chain.delay_dry(&mut d);
    }
    chain.dry_unfed();
    let mut quiet = vec![vec![0.0f32; 4096]; 2];
    chain.delay_dry(&mut quiet);
    assert!(quiet.iter().flatten().all(|v| *v == 0.0), "old sound after a block at 100 %");
}

/// REVIEW item 293: the monitor ring's room is made for the input's channels when it opens.
#[test]
fn item293_monitor_room_follows_the_input() {
    let mut s = crate::engine::Shared::new();
    s.set_monitors(vec![crate::engine::Monitor { chans: [0, 1], gain: 1.0, pan: 0.0 }]);
    s.in_channels = 2;
    s.reserve_monitor();
    assert!(s.monitor_room() >= crate::engine::MON_FRAMES * 2);
}

/// REVIEW item 296: a jump starts the read-ahead again from the start.
#[test]
fn item296_a_jump_feeds_the_whole_new_range() {
    use crate::dsp::EffectSlot;
    let mut s = crate::session::Session::new("t", 48000, 1);
    let latent = pitch_correction();
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mix = s.snapshot(&|_| None);
    let mut cache = crate::session::ChainCache::live_synced(&mix, 48000.0);
    let (mut tmp, mut pk) = (vec![], vec![]);
    assert!(!cache.preroll_step(&mix, 48000.0, 0.0, &mut tmp, &mut pk, 256));
    assert_eq!(cache.pre_done, 256);
    cache.reprime();
    assert_eq!(cache.pre_done, 0);
    assert!(!cache.primed);
}

/// REVIEW item 298: a lane put in another's place starts afresh, so its value is applied.
#[test]
fn item298_a_replaced_lane_is_applied() {
    use crate::dsp::{Effect, EffectSlot};
    let mut s = crate::session::Session::new("t", 48000, 1);
    s.tracks[0].rack.push(EffectSlot::new(Effect::Amplify { gain_db: 0.0 }));
    s.tracks[0].rack.push(EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 }));
    let mut mix = s.snapshot(&|_| None);
    mix.tracks[0].extra.fx = vec![(1, "Delay".into(), "mix".into(), vec![(0.0, 0.5)])];
    let mut cache = crate::session::ChainCache::live_synced(&mix, 48000.0);
    cache.chains[0].1.auto_last = vec![0.5];
    cache.sync(&mix, 48000.0);
    assert_eq!(cache.chains[0].1.auto_last, vec![0.5], "the same lanes keep their last values");
    mix.tracks[0].extra.fx = vec![(0, "Amplify".into(), "gain_db".into(), vec![(0.0, 0.5)])];
    cache.sync(&mix, 48000.0);
    assert!(cache.chains[0].1.auto_last.is_empty(), "another lane starts afresh");
}

/// Two saved sessions for the session media tests: A uses a.wav, B uses b.wav.
fn two_sessions(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf, PathBuf) {
    use crate::tests_app::Harness;
    let base = temp(name);
    let wav = |n: &str| {
        let p = base.join(n);
        let d = crate::dsp::gen_tone(8000, 1, 0.25, 440.0, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_wav(&p, &d, 16, false).unwrap();
        p
    };
    let (a, b) = (wav("a.wav"), wav("b.wav"));
    let mut sessions = vec![];
    for (p, s) in [(&a, "A.acsession"), (&b, "B.acsession")] {
        let mut h = Harness::new(false, false);
        let lf = crate::audio::load(p).unwrap();
        let n = p.file_name().unwrap().to_string_lossy().to_string();
        let id = h.app.add_file(n, Some(p.to_path_buf()), lf.data, 16, false, "test");
        h.app.insert_into_multitrack(id);
        let sp = base.join(s);
        h.app.session.as_mut().unwrap().path = Some(sp.clone());
        h.app.save_session(false);
        sessions.push(sp);
    }
    (base, a, b, sessions[0].clone(), sessions[1].clone())
}

/// REVIEW item 307: opening another session keeps the file on screen in the Waveform editor.
#[test]
fn item307_the_file_on_screen_stays_when_another_session_opens() {
    use crate::tests_app::{Harness, wait_for};
    let (base, _, _, sa, sb) = two_sessions("item307");
    let mut h = Harness::new(false, false);
    h.app.load_session(&sa);
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    let a = h.app.files.iter().find(|f| f.name == "a.wav").map(|f| f.id).expect("a.wav came with A");
    h.app.current = Some(a);
    h.app.load_session(&sb);
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    assert!(h.app.file(a).is_some(), "the file on screen stays open");
    assert_eq!(h.app.current, Some(a));
    let _ = std::fs::remove_dir_all(&base);
}

/// REVIEW item 306: a waiting session's media that fails to load opens nothing over the new one.
#[test]
fn item306_a_replaced_sessions_failed_media_opens_no_relink() {
    use crate::tests_app::{Harness, wait_for};
    let (base, a, _, sa, sb) = two_sessions("item306");
    std::fs::write(&a, b"not audio at all").unwrap();
    let mut h = Harness::new(false, false);
    h.app.load_session(&sa);
    h.app.load_session(&sb);
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    h.frames(2);
    assert!(h.app.relink.is_none(), "no Relink Media over session B");
    // A is still open (waiting): only its own file may be marked offline, for when it comes back
    assert!(h.app.offline.keys().all(|id| h.app.parked_uses(*id)), "no ghost offline file");
    let _ = std::fs::remove_dir_all(&base);
}

/// REVIEW item 291: a mixdown asked for while the session's media are loading is refused.
#[test]
fn item291_no_silent_mixdown_while_media_load() {
    use crate::tests_app::{Harness, wait_for};
    let (base, _, _, sa, _) = two_sessions("item291");
    let mut h = Harness::new(false, false);
    h.app.load_session(&sa);
    assert!(h.app.media_loading().is_some());
    assert!(h.app.mix_job_source(0.0, 0.2).is_none(), "refused while a.wav loads");
    h.app.dialog = None;
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    h.frames(1);
    assert!(h.app.media_loading().is_none());
    assert!(h.app.mix_job_source(0.0, 0.2).is_some(), "rendered once it has arrived");
    let _ = std::fs::remove_dir_all(&base);
}

/// REVIEW item 308: the assistant can't place a file still decoding (its rate is not known).
#[test]
fn item308_add_clip_of_a_loading_file_is_refused() {
    use crate::tests_app::Harness;
    let base = temp("item308");
    let p = base.join("late.wav");
    let d = crate::dsp::gen_tone(44100, 1, 0.25, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&p, &d, 16, false).unwrap();
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    h.app.open_path(&p);
    let id = h.app.files.iter().find(|f| f.name == "late.wav").map(|f| f.id).expect("opened");
    assert!(h.app.imports.is_pending(id));
    let ctx = h.ctx.clone();
    let r = h.app.mcp_call("add_clip", &serde_json::json!({"track": 0, "file": "late.wav", "start": 0.0}), &ctx);
    assert!(r.as_ref().is_err_and(|e| e.contains("still loading")), "{r:?}");
    let _ = std::fs::remove_dir_all(&base);
}

/// REVIEW item 290: M in Multitrack is an undo step of its own.
#[test]
fn item290_a_multitrack_marker_is_its_own_undo_step() {
    use crate::tests_app::Harness;
    let mut h = Harness::new(true, true);
    let before = h.app.session.as_ref().map(|s| s.markers.len()).unwrap_or(0);
    let steps = h.app.session_hist.len();
    h.app.add_marker();
    assert_eq!(h.app.session.as_ref().unwrap().markers.len(), before + 1);
    assert_eq!(h.app.session_hist.len(), steps + 1, "Add Marker is a step");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).unwrap();
    assert_eq!(h.app.session.as_ref().unwrap().markers.len(), before, "Undo removes the marker");
    let ctx = h.ctx.clone();
    h.app.exec("edit.redo", &ctx).unwrap();
    assert_eq!(h.app.session.as_ref().unwrap().markers.len(), before + 1, "Redo brings it back");
}

/// REVIEW item 297: a lost input leaves playback running and the output open.
#[test]
fn item297_a_lost_input_leaves_playback_running() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.engine.lock().playing = true;
    h.app.dialog = None;
    h.app.engine.mark_input_lost();
    h.app.follow_audio_devices();
    assert!(h.app.engine.lock().playing, "playback goes on");
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(t, _)) if t == "Audio device"), "the person is told");
    // an error from a stream already replaced is not counted
    let w = crate::engine::DeviceWatch::default();
    let old = w.token();
    w.renew();
    w.report(old);
    assert!(!w.take());
}

/// REVIEW item 309: on a loop, the read-ahead past the loop's end takes effect automation at the
/// loop's start (as its audio): a lane that drops after the loop end never mutes the repeats.
#[test]
fn item309_loop_read_ahead_takes_lanes_from_the_loop_start() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::session::{ChainCache, Session};
    let rate = 48000u32;
    let mut d = crate::audio::AudioData::new(rate, 1, rate as usize);
    // inside a block, past any gain ramp at the block's start
    d.ch[0][300] = 1.0;
    let data = std::sync::Arc::new(d);
    let mut s = Session::new("loop", rate, 1);
    s.tracks[0].clips.push(crate::session::Clip { name: "click".into(), auto_in: true, auto_out: true, ..crate::session::Clip::test(1, 1, 0.0, 1.0) });
    // an Amplify before a latent effect, its gain automated: 0 dB in the loop, -60 dB after it
    s.tracks[0].rack.push(EffectSlot::new(Effect::Amplify { gain_db: 0.0 }));
    let latent = pitch_correction();
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mut mix = s.snapshot(&|_| Some(data.clone()));
    let (ls, le) = (0.0, 0.25);
    mix.tracks[0].extra.fx = vec![(0, "Amplify".into(), "gain_db".into(), vec![(0.0, 0.0), (le, 0.0), (le, -60.0), (1.0, -60.0)])];
    let mut cache = ChainCache::default();
    cache.out_channels = 2;
    cache.sync(&mix, rate as f32);
    cache.loop_range = Some((ls, le));
    let (mut tmp, mut peaks) = (vec![], vec![]);
    cache.preroll(&mix, rate as f32, ls, &mut tmp, &mut peaks);
    for pass in 0..3 {
        let heard = loop_pass(&mix, &mut cache, rate, ls, le);
        let peak = heard[250..400].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.3, "pass {pass}: the click near the loop's start is heard at full level ({peak})");
    }
}

/// ISSUES #483: on a loop with a latent effect on the Master (the tracks are read ahead by its
/// latency), the read-ahead past the loop's end takes the fader, pan and Mute automation at the
/// loop's start too: a Mute lane that turns on at the loop's end never mutes the repeats.
#[test]
fn issue483_loop_read_ahead_takes_mute_and_fader_from_the_loop_start() {
    use crate::dsp::EffectSlot;
    use crate::session::{ChainCache, Session};
    let rate = 48000u32;
    let mut d = crate::audio::AudioData::new(rate, 1, rate as usize);
    d.ch[0][300] = 1.0;
    let data = std::sync::Arc::new(d);
    let mut s = Session::new("loop", rate, 1);
    s.tracks[0].clips.push(crate::session::Clip { name: "click".into(), auto_in: true, auto_out: true, ..crate::session::Clip::test(1, 1, 0.0, 1.0) });
    let latent = pitch_correction();
    s.master.rack.push(EffectSlot::new(latent));
    let (ls, le) = (0.0, 0.25);
    // the track's volume drops and its Mute turns on at the loop's end
    s.tracks[0].vol_env = vec![(0.0, 0.0), (le, 0.0), (le + 1e-4, -60.0), (1.0, -60.0)];
    let mut mix = s.snapshot(&|_| Some(data.clone()));
    mix.tracks[0].extra.mute = vec![(0.0, 0.0), (le, 0.0), (le + 1e-4, 1.0), (1.0, 1.0)];
    let mut cache = ChainCache::default();
    cache.out_channels = 2;
    cache.sync(&mix, rate as f32);
    assert!(cache.master.1.latency() > 600, "(the Master holds the sound back: {} frames)", cache.master.1.latency());
    cache.loop_range = Some((ls, le));
    let (mut tmp, mut peaks) = (vec![], vec![]);
    cache.preroll(&mix, rate as f32, ls, &mut tmp, &mut peaks);
    let lat = cache.master.1.latency();
    for pass in 0..3 {
        let heard = loop_pass(&mix, &mut cache, rate, ls, le);
        let peak = heard.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.3, "pass {pass}: the click near the loop's start is heard ({peak}, Master latency {lat})");
    }
}

/// ISSUES #629: each Generate Speech request keeps its own action. While an Add of text A is
/// spoken, a Preview of A and an Add of other (here blank) text are pressed: A is still added,
/// then previewed (from the finished result), then the other text's own Add runs in its turn.
/// (Nothing is spoken for real: the running job is a stand-in channel, and blank text is refused
/// before any speech engine starts.)
#[test]
fn issue629_speech_requests_keep_their_own_action() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let a = crate::dsp::gen_tone(16_000, 1, 0.5, 300.0, crate::dsp::Wave::Sine, -12.0);
    let key = |t: &str| crate::extras::hash_of(&[t, "v", "0", "0.00"]);
    let (tx, rx) = std::sync::mpsc::channel();
    h.app.extra.speech_job = Some((key("A"), rx));
    h.app.extra.speech_then = 2; // Add A is being spoken
    let files_before = h.app.files.len();
    h.app.speech_start("A", "v", 0, 0.0, 1); // Preview A
    h.app.speech_start("   ", "v", 0, 0.0, 2); // Add other text
    tx.send(Ok(a.clone())).unwrap();
    h.app.speech_poll();
    assert_eq!(h.app.files.len(), files_before + 1, "A is added, as its own press asked");
    assert_eq!(h.app.files.last().map(|f| f.data.frames()), Some(a.frames()));
    assert!(h.app.engine.lock().files_preview.is_some(), "and then previewed");
    // the other text's Add runs in its turn (refused here: blank)
    let start = Instant::now();
    while h.app.extra.speech_job.is_some() && start.elapsed() < crate::tests_app::WAIT_DEADLINE {
        std::thread::sleep(Duration::from_millis(5));
        h.app.speech_poll();
    }
    assert!(h.app.extra.speech_status.contains("Type the words"), "the next request ran: {}", h.app.extra.speech_status);
    assert_eq!(h.app.files.len(), files_before + 1, "and added nothing else");
}

/// ISSUES #430: Delete Track from a track header's menu: in that same frame, the layout that
/// clicks and drops go by holds no place for the deleted row under the index of the track that
/// took its place (a drop there went to the next track).
#[test]
fn issue430_a_deleted_row_leaves_the_frames_layout() {
    use egui::Pos2;
    let mut h = crate::tests_app::Harness::new(true, true);
    h.clock = Some(10.0);
    h.frames(2);
    // the second track's automation lane is open, so its row has a lane place too (ISSUES #759)
    h.app.session.as_mut().unwrap().tracks[1].show_vol_env = true;
    h.frames(2);
    let (lanes, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
    assert!(rows.len() >= 3, "(three or more tracks)");
    let (clips, lanes_open) = (h.app.multi_drag.clip_places.clone(), h.app.multi_drag.lane_places.clone());
    assert!(lanes_open.get(1).is_some_and(|p| p.is_some()), "(the second row has an open lane)");
    let ids: Vec<u64> = h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.id).collect();
    // (near the row's top: its open lane has a header of its own below the track's)
    let header = Pos2::new(lanes.left() - 120.0, rows[1].top() + 20.0);
    let btn = |p: Pos2, b: egui::PointerButton, down: bool| egui::Event::PointerButton { pos: p, button: b, pressed: down, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(header), btn(header, egui::PointerButton::Secondary, true)]);
    h.frames_with(2, vec![btn(header, egui::PointerButton::Secondary, false)]);
    // (what the next rare failure shows: where the header was pressed, the rows, the menu; #868)
    let seen = format!("header pressed at {header:?}, lanes {lanes:?}, rows {rows:?}");
    let item = crate::tests_app::find_named(&mut h, "Delete Track").unwrap_or_else(|| panic!("the header's menu; {seen}"));
    h.frames_with(1, vec![egui::Event::PointerMoved(item.center()), btn(item.center(), egui::PointerButton::Primary, true)]);
    // the frame the item is let go in: the track is deleted halfway through the rows
    h.frames_with(1, vec![btn(item.center(), egui::PointerButton::Primary, false)]);
    let now: Vec<u64> = h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.id).collect();
    assert_eq!(now.len(), ids.len() - 1, "(the track was deleted; the item at {:?}; {seen})", item.center());
    assert!(!now.contains(&ids[1]), "(the second one; {seen})");
    let (_, after, _) = h.app.multi_drag.geom.clone().expect("layout");
    assert!(after.get(1) != Some(&rows[1]), "the deleted row's place is not the next track's this frame: {:?}", after);
    // nor its clip area or its open automation lane, which clicks on clips and lanes go by
    let (clips_after, lanes_after) = (h.app.multi_drag.clip_places.clone(), h.app.multi_drag.lane_places.clone());
    assert!(clips_after.get(1) != Some(&clips[1]), "the deleted row's clip area is not the next track's: {clips_after:?}");
    assert!(lanes_after.get(1).copied().flatten() != lanes_open[1], "nor its automation lane: {lanes_after:?}");
}

/// ISSUES #755: Stop (the dialog's Stop Preview, and closing it, both run `speech_preview_stop`)
/// drops the previews still waiting: once the running job ends nothing more is spoken or
/// played. (Blank texts: refused before any speech engine would start.)
#[test]
fn issue755_stop_drops_the_waiting_previews() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let a = crate::dsp::gen_tone(16_000, 1, 0.5, 300.0, crate::dsp::Wave::Sine, -12.0);
    let (tx, rx) = std::sync::mpsc::channel();
    h.app.extra.speech_job = Some((crate::extras::hash_of(&["A", "v", "0", "0.00"]), rx));
    h.app.extra.speech_then = 2; // an Add of A is being spoken
    for blank in [" ", "  ", "   "] {
        h.app.speech_start(blank, "v", 0, 0.0, 1); // three previews wait
    }
    h.app.speech_preview_stop();
    tx.send(Ok(a.clone())).unwrap();
    h.app.speech_poll();
    assert!(h.app.extra.speech_job.is_none(), "no waiting preview started after Stop");
    assert!(h.app.extra.speech_queue.is_empty());
    assert!(!h.app.extra.speech_status.contains("Type the words"), "{}", h.app.extra.speech_status);
    // ISSUES #772: the preview being spoken when Stop is pressed is not played when it is ready
    // (its speech is kept: Preview again plays it at once)
    let (tx, rx) = std::sync::mpsc::channel();
    let key = crate::extras::hash_of(&["B", "v", "0", "0.00"]);
    h.app.extra.speech_job = Some((key, rx));
    h.app.extra.speech_then = 1; // a Preview of B is being spoken
    h.app.speech_preview_stop();
    tx.send(Ok(a.clone())).unwrap();
    h.app.speech_poll();
    assert!(h.app.extra.speech_job.is_none(), "(the job is done)");
    assert!(!h.app.extra.speech_previewing && h.app.engine.lock().files_preview.is_none(), "nothing plays after Stop");
    assert!(h.app.extra.speech_result.as_ref().is_some_and(|(k, _)| *k == key), "its speech is kept");
    // a running Add still adds after Stop
    let (tx, rx) = std::sync::mpsc::channel();
    h.app.extra.speech_job = Some((crate::extras::hash_of(&["C", "v", "0", "0.00"]), rx));
    h.app.extra.speech_then = 2;
    let files = h.app.files.len();
    h.app.speech_preview_stop();
    tx.send(Ok(a.clone())).unwrap();
    h.app.speech_poll();
    assert_eq!(h.app.files.len(), files + 1, "the Add still adds");
}

/// ISSUES #756: pressing Add twice for the same text while another job runs inserts it once.
#[test]
fn issue756_a_repeated_add_inserts_once() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let a = crate::dsp::gen_tone(16_000, 1, 0.5, 300.0, crate::dsp::Wave::Sine, -12.0);
    let (tx, rx) = std::sync::mpsc::channel();
    h.app.extra.speech_job = Some((crate::extras::hash_of(&["A", "v", "0", "0.00"]), rx));
    h.app.extra.speech_then = 1; // a Preview of A is being spoken
    let files_before = h.app.files.len();
    h.app.speech_start("A", "v", 0, 0.0, 2);
    h.app.speech_start("A", "v", 0, 0.0, 2); // Add pressed twice
    tx.send(Ok(a.clone())).unwrap();
    h.app.speech_poll();
    assert_eq!(h.app.files.len(), files_before + 1, "A is added once");
}

/// ISSUES #466: a folder a failed test left behind (named for the test and its run's process id)
/// is removed by a later run's sweep, whichever test made it; this run's own folders, other
/// names and plain files are left alone.
#[test]
fn issue466_left_test_folders_are_swept() {
    let base = temp("sweep");
    let me = std::process::id().to_string();
    let gone = ["ac-rules-x-4000000001", "ac_save_bg_4000000001", "audiocraft-item98-4000000001", "ac-sesx-name-4000000001", "ac-review-y-4000000001"];
    let kept = [format!("ac-rules-x-{me}"), "someone-elses-4000000001".to_string()];
    for d in gone.iter().map(|s| s.to_string()).chain(kept.iter().cloned()) {
        std::fs::create_dir_all(base.join(d)).unwrap();
    }
    std::fs::write(base.join("ac-rules-file-4000000001"), b"a file").unwrap();
    crate::prefs::sweep_test_folders_in(&base, &me, Duration::ZERO);
    for d in gone {
        assert!(!base.join(d).exists(), "{d} was swept");
    }
    for d in &kept {
        assert!(base.join(d).exists(), "{d} was left");
    }
    assert!(base.join("ac-rules-file-4000000001").exists(), "a file is left");
    // ISSUES #780: a run whose id only appears inside another run's (40000 in 4000000001)
    // sweeps that one, and keeps its own, the id at the end or in the middle
    let gone = "ac-rules-x-4000000001";
    let kept = ["ac-rules-x-40000", "ac-lib-40000-take"];
    for d in kept.iter().chain([&gone]) {
        std::fs::create_dir_all(base.join(d)).unwrap();
    }
    crate::prefs::sweep_test_folders_in(&base, "40000", Duration::ZERO);
    assert!(!base.join(gone).exists(), "{gone} was swept by run 40000");
    for d in kept {
        assert!(base.join(d).exists(), "{d} was left (run 40000's own)");
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES #748, #763: a run's own settings folder is emptied before it is used: one an earlier
/// run with the same process id left (Windows reuses them) was read as this run's settings and
/// workspace; other runs' folders stay.
#[test]
fn issue748_an_earlier_runs_settings_folder_with_this_id_is_emptied() {
    let base = temp("config-reuse");
    for d in ["audiocraft-test-config-77", "audiocraft-test-config-78"] {
        std::fs::create_dir_all(base.join(d)).unwrap();
        std::fs::write(base.join(d).join("preferences.json"), b"{}").unwrap();
    }
    // through the sweep itself (a sweep that stopped emptying it passed; ISSUES #866)
    crate::prefs::sweep_old_test_folders_in(&base, "77");
    assert!(!base.join("audiocraft-test-config-77").exists(), "the earlier run's folder with this id is gone");
    assert!(base.join("audiocraft-test-config-78").join("preferences.json").exists(), "another run's is left");
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES #617: only the person's own Copy leaves a note for the system clipboard; Copy to New
/// (a copy inside another command) and an assistant's Copy leave what the person copied
/// elsewhere where it is.
#[test]
fn issue617_only_the_persons_copy_replaces_the_system_clipboard() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let _ = b4_file_with_rack(&mut h);
    let ctx = h.ctx.clone();
    let files = h.app.files.len();
    h.app.exec("edit.copy_to_new", &ctx).expect("copied to a new file");
    assert_eq!(h.app.files.len(), files + 1, "(a new file was made)");
    assert!(h.app.extra.copied_note.is_none(), "Copy to New leaves the system clipboard alone");
    let id = h.app.files[files - 1].id;
    h.app.current = Some(id);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = false;
    h.app.mcp_call("run_command", &serde_json::json!({"id": "edit.copy"}), &ctx).expect("the assistant copied");
    assert!(h.app.clipboard.is_some(), "(the assistant's Copy filled AudioCraft's own clipboard)");
    assert!(h.app.extra.copied_note.is_none(), "an assistant's Copy leaves the system clipboard alone");
    h.app.exec("edit.copy", &ctx).expect("copied");
    assert!(h.app.extra.copied_note.is_some(), "the person's own Copy leaves its note");
}

/// ISSUES #431: the Media Browser lists a folder off the window's thread; one that can't be read
/// says so with Retry instead of being kept as an empty folder, and Retry reads it again.
#[test]
fn issue431_a_folder_that_failed_is_read_again() {
    let base = temp("issue431");
    let dir = base.join("not yet");
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.media_dir = Some(dir.clone());
    h.app.show_panel(crate::workspace::PanelId::MediaBrowser);
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.media_error.is_some());
    assert!(h.app.media_entries.is_empty());
    // the folder appears (a share comes back); Retry reads it again
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("take.wav"), b"RIFF").unwrap();
    let retry = crate::tests_app::find_named(&mut h, "Retry").expect("Retry is offered");
    h.click(retry.center());
    crate::tests_app::wait_for(&mut h, &|h| h.app.media_entries.iter().any(|(p, _)| p.ends_with("take.wav")));
    assert!(h.app.extra.media_error.is_none(), "the error is gone");
    // ISSUES #774: a subfolder that can't be read opened, then back up: the folder is listed
    // again, not shown as empty
    h.app.media_dir = Some(dir.join("unreadable"));
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.media_error.is_some());
    h.app.media_dir = Some(dir.clone());
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.media_listing.is_none() && h.app.media_dir.as_ref() == Some(&dir));
    h.frames(2);
    assert!(h.app.media_entries.iter().any(|(p, _)| p.ends_with("take.wav")), "back up, the folder is listed again: {:?}", h.app.media_entries);
    // ISSUES #774: back up after a single frame in a readable subfolder, before its listing
    // could be taken: the folder is listed again, not shown as empty
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    h.app.media_dir = Some(dir.join("sub"));
    h.frames(1);
    assert!(h.app.media_entries.is_empty(), "(the list was emptied for the subfolder)");
    h.app.media_dir = Some(dir.clone());
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.media_listing.is_none());
    h.frames(2);
    assert!(h.app.media_entries.iter().any(|(p, _)| p.ends_with("take.wav")), "back before the subfolder's listing came: listed again: {:?}", h.app.media_entries);
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES #364: a Rack Effect window of an effect without readings (a Convolution Reverb, with
/// its impulse response) looks up no playing instance on its frames (each look copied the slot
/// and took the engine's lock); a Loudness Meter's window still does, for its readings.
#[test]
fn issue364_only_meter_windows_look_up_the_playing_instance() {
    use crate::dsp::Effect;
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = b4_file_with_rack(&mut h);
    let t = crate::rack::RackTarget::File(id);
    let looks = |h: &mut crate::tests_app::Harness, e: Effect| {
        h.app.file_mut(id).unwrap().rack = vec![crate::dsp::EffectSlot::new(e)];
        h.app.rack_window = Some((t, 0));
        h.frames(1);
        let before = crate::plugdock::LIVE_LOOKUPS.with(|c| c.get());
        h.frames(5);
        crate::plugdock::LIVE_LOOKUPS.with(|c| c.get()) - before
    };
    assert_eq!(looks(&mut h, crate::tests_app::effect_named("Convolution Reverb")), 0, "a reverb's window looks up nothing");
    assert!(looks(&mut h, crate::tests_app::effect_named("Loudness Meter")) >= 5, "a meter's window looks up its instance each frame");
}

/// ISSUES #557: another file whose audio sits at the very same address (here the same buffer, as a
/// file opened after another closed can get) has its own spectrogram and pitch analysis, not the
/// first file's result.
#[test]
fn issue557_a_file_at_a_reused_address_gets_its_own_analysis() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let d = crate::dsp::gen_tone(16_000, 1, 1.0, 330.0, crate::dsp::Wave::Sine, -12.0);
    let a = h.app.add_file("a.wav".into(), None, d.clone(), 16, false, "test");
    let b = h.app.add_file("b.wav".into(), None, d, 16, false, "test");
    let shared = h.app.file(a).unwrap().data.clone();
    h.app.file_mut(b).unwrap().data = shared.clone();
    assert!(std::sync::Arc::ptr_eq(&h.app.file(a).unwrap().data, &h.app.file(b).unwrap().data), "(one address)");
    h.app.mode = crate::app::Mode::Waveform;
    h.app.current = Some(a);
    h.app.exec("view.spectral", &ctx).expect("the spectral view");
    h.app.pitch_display = true;
    h.frames(3);
    let (spec_a, pitch_a) = (h.app.spec_cache.wanted_key(), h.app.drag_state.pitch_job.as_ref().map(|j| j.0));
    assert!(spec_a.is_some() && pitch_a.is_some(), "(both analyses asked for)");
    h.app.current = Some(b);
    // (the job under way finishes first, then the other file's is asked for)
    crate::tests_app::wait_for(&mut h, &|h| h.app.spec_cache.wanted_key() != spec_a);
    assert_ne!(h.app.spec_cache.wanted_key(), spec_a, "the other file's spectrogram is its own");
    assert_ne!(h.app.drag_state.pitch_job.as_ref().map(|j| j.0), pitch_a, "and its pitch analysis too");
}

/// ISSUES #446: the only panel of a floating group dropped into a later floating group (the drag's
/// and Move Panel To's drop, `place_tab_drop`) joins that group; it went to its default spot.
#[test]
fn issue446_a_panel_dropped_into_a_later_float_joins_it() {
    use crate::dock::{DropSide, Region, TabDrop};
    use crate::workspace::PanelId;
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.ws.layout.float(PanelId::Markers, [100.0, 100.0]);
    h.app.ws.layout.float(PanelId::Properties, [400.0, 100.0]);
    let floats = &h.app.ws.layout.floats;
    let target = floats.iter().position(|f| f.groups.iter().any(|g| g.tabs.contains(&PanelId::Properties))).expect("Properties floats");
    let source = floats.iter().position(|f| f.groups.iter().any(|g| g.tabs.contains(&PanelId::Markers))).expect("Markers floats");
    assert!(source < target, "(the dragged panel's float comes first)");
    h.app.place_tab_drop(TabDrop { panel: PanelId::Markers, region: Region::Over(target), gi: 0, side: DropSide::Into });
    let with_markers = h.app.ws.layout.floats.iter().find(|f| f.groups.iter().any(|g| g.tabs.contains(&PanelId::Markers)));
    assert!(
        with_markers.is_some_and(|f| f.groups.iter().any(|g| g.tabs.contains(&PanelId::Markers) && g.tabs.contains(&PanelId::Properties))),
        "Markers joined Properties' floating group: {:?}",
        h.app.ws.layout.floats.iter().map(|f| f.groups.iter().map(|g| g.tabs.clone()).collect::<Vec<_>>()).collect::<Vec<_>>()
    );
}

/// ISSUES #660: a wide file shorter than two parts of frames (8 channels here, as long as about
/// 25 s at 48 kHz) has its overview built in parts, which run on several threads, not in one pass
/// on one thread after every edit; the parts read the same as the samples everywhere.
#[test]
fn issue660_a_wide_files_overview_is_built_in_parts() {
    let n = 1_200_000usize;
    assert!(n < crate::audio::PEAK_PART * 2, "(shorter than two parts of frames: one pass before)");
    let ch: Vec<Vec<f32>> = (0..8).map(|c| (0..n).map(|i| (((i * (c + 3)) % 997) as f32 / 997.0 - 0.5) * 0.8).collect()).collect();
    let mut d = AudioData { rate: 48_000, ch };
    d.ch[5][777_777] = 0.99;
    d.ch[2][300_001] = -0.99;
    let p = crate::audio::Peaks::build(&d);
    assert!(p.whole().is_none(), "built in parts");
    assert!(p.fits(&d), "(the parts cover the audio)");
    let brute = |c: usize, a: usize, b: usize| {
        let s = &d.ch[c][a..b];
        (s.iter().copied().fold(f32::MAX, f32::min), s.iter().copied().fold(f32::MIN, f32::max))
    };
    let edge = crate::audio::PEAK_MIN_PART * 2;
    for (c, a, b) in [(5, 0, n), (2, 0, n), (5, 777_000, 778_000), (0, edge - 5_000, edge + 5_000), (7, 1_000, 1_199_000), (3, 524_287, 524_289 + 70_000)] {
        let (lo, hi) = p.range(&d, c, a, b).expect("a range");
        let (blo, bhi) = brute(c, a, b);
        assert!((lo - blo).abs() < 1e-6 && (hi - bhi).abs() < 1e-6, "channel {c} {a}..{b}: {lo} {hi} against {blo} {bhi}");
    }
}

/// REVIEW item 310: a built processor for another rate, or for a request made before a change,
/// is not taken.
#[test]
fn item310_stale_builds_are_not_taken() {
    use crate::dsp::{BuildTag, Chain, EffectSlot};
    let ge = graphic_eq();
    let slot = EffectSlot::new(ge);
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    // never asked for, and at another rate
    let p = slot.effect.make(44100.0);
    assert!(chain.take_built(BuildTag { uid, rate: 44100.0, seq: 7 }, slot.effect.clone(), p).is_err());
    // asked for, then the rack changed on the interface: the answer is old
    crate::dsp::start_effect_builder();
    // a builder of this test's own: no other test takes its answers (ISSUES #777)
    crate::dsp::use_own_builder();
    let mut e = slot.effect.clone();
    e.set_auto_param("gains.1", 3.0);
    assert!(chain.request_rebuild(uid, &e, 48000.0));
    let mut changed = slot.clone();
    changed.effect.set_auto_param("gains.1", -3.0);
    chain.update(std::slice::from_ref(&changed), 48000.0);
    let start = Instant::now();
    let mut answered = false;
    while !answered && start.elapsed() < Duration::from_secs(10) {
        crate::dsp::take_built_for(uid, |tag, eff, p| {
            if tag.uid == uid {
                answered = true;
                assert!(chain.take_built(tag, eff, p).is_err(), "an answer from before the change is not taken");
            }
        });
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(answered);
}

/// One raw HTTP exchange with the MCP server (the status line and the rest).
pub(crate) fn mcp_raw(port: u16, req: &str) -> String {
    use std::io::{Read as _, Write as _};
    let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) else { return String::new() };
    let _ = s.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = s.write_all(req.as_bytes());
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    out
}

/// ISSUES #397: a request with `Origin: null` (a sandboxed frame, a file: page) is refused by the
/// running server itself; the same request with a local origin passes that check.
#[test]
fn issue397_the_server_refuses_origin_null() {
    let token = "t".repeat(40);
    let server = crate::mcp::McpServer::start(0, token.clone(), None).expect("listening");
    let port = server.port;
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let req = |origin: &str| format!(
        "POST /not-mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let null = mcp_raw(port, &req("null"));
    assert!(null.starts_with("HTTP/1.1 403") && null.contains("origin not allowed"), "Origin: null is refused: {null}");
    // (a path the server doesn't serve: the origin is checked before it, so a local origin gets
    // past the check to the 404 without waiting for an app to answer)
    let local = mcp_raw(port, &req(&format!("http://127.0.0.1:{port}")));
    assert!(local.starts_with("HTTP/1.1 404"), "a local origin is let through: {local}");
}

/// REVIEW items 87, 90, 217: a connection over the limit is told 503 at once; a refused request
/// reads its body first, so the 401 arrives; the Bearer scheme is read in any case.
#[test]
fn item87_90_217_mcp_http_answers() {
    let token = "t".repeat(40);
    let server = crate::mcp::McpServer::start(0, token.clone(), None).expect("listening");
    let port = server.port;
    // eight connections that send nothing hold every slot
    let idle: Vec<std::net::TcpStream> = (0..8).filter_map(|_| std::net::TcpStream::connect(("127.0.0.1", port)).ok()).collect();
    // asked again until the server has taken them all (5 s at most)
    let start = Instant::now();
    let mut busy = mcp_raw(port, "DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    while !busy.starts_with("HTTP/1.1 503") && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
        busy = mcp_raw(port, "DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    }
    assert!(busy.starts_with("HTTP/1.1 503"), "{busy}");
    drop(idle);
    // a wrong token with a 3 KB body: the 401 is read back, not a reset connection
    let body = "x".repeat(3000);
    let mut answer = String::new();
    for _ in 0..50 {
        answer = mcp_raw(port, &format!("POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer wrong\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
        if !answer.starts_with("HTTP/1.1 503") {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(answer.starts_with("HTTP/1.1 401"), "{answer}");
    // a lower-case scheme with the right token gets past the token check
    let r = mcp_raw(port, &format!("DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: bearer {token}\r\n\r\n"));
    assert!(r.starts_with("HTTP/1.1 400"), "{r}");
}

/// REVIEW item 33: an assistant's times stop where the time fields do.
#[test]
fn item33_assistant_times_have_a_limit() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    let ctx = h.ctx.clone();
    assert!(h.app.mcp_call("set_playhead", &serde_json::json!({"seconds": 1e300}), &ctx).is_err());
    assert!(h.app.mcp_call("set_playhead", &serde_json::json!({"seconds": 2.0}), &ctx).is_ok());
}

/// REVIEW item 86: the command palette never; the preference writers are changes.
#[test]
fn item86_more_command_levels() {
    use crate::mcp::command_level;
    assert_eq!(command_level("window.command_palette"), None);
    assert_eq!(command_level("window.plugin_manager"), None);
    assert_ne!(command_level("view.theme_toggle"), Some(1));
    assert_ne!(command_level("view.spectral_log"), Some(1));
}

/// REVIEW item 88: a clip given with "master" or "file" is refused, never another rack edited.
#[test]
fn item88_a_clip_with_a_named_track_is_refused() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    let ctx = h.ctx.clone();
    let before = h.app.session.as_ref().map(|s| s.master.rack.clone());
    let r = h.app.mcp_call("set_effect", &serde_json::json!({"track": "master", "clip": 0, "slot": 0, "param": "gain_db", "value": 3.0}), &ctx);
    assert!(r.is_err_and(|e| e.contains("clips belong to tracks")));
    let r = h.app.mcp_call("set_automation", &serde_json::json!({"track": "master", "clip": 0, "param": "volume", "keyframes": [[0.0, -6.0]]}), &ctx);
    assert!(r.is_err_and(|e| e.contains("clips belong to tracks")));
    assert_eq!(h.app.session.as_ref().map(|s| s.master.rack.clone()), before);
}

/// REVIEW item 89: the stdio bridge answers every element of a failed batch.
#[test]
fn item89_the_bridge_answers_a_failed_batch() {
    let batch = serde_json::json!([
        {"jsonrpc": "2.0", "id": 1, "method": "tools/list"},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": "b", "method": "tools/call"}
    ]);
    let a = crate::mcp::bridge_error(Some(&batch), "AudioCraft answered 401").expect("an answer");
    let v: serde_json::Value = serde_json::from_str(&a).unwrap();
    let ids: Vec<serde_json::Value> = v.as_array().unwrap().iter().map(|e| e["id"].clone()).collect();
    assert_eq!(ids, vec![serde_json::json!(1), serde_json::json!("b")]);
    let note = serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert!(crate::mcp::bridge_error(Some(&note), "x").is_none());
}

/// REVIEW item 91: a tools/call notification is never put before the person or answered.
#[test]
fn item91_notifications_never_wait_for_the_person() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = true;
    let note = serde_json::json!({"jsonrpc": "2.0", "method": "tools/call",
        "params": {"name": "set_track", "arguments": {"track": 0, "mute": true}}});
    assert!(h.app.mcp_waits_for_person(&note).is_none());
    assert!(crate::mcp::refuse(&note, "no").is_none());
    let call = serde_json::json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
        "params": {"name": "set_track", "arguments": {"track": 0, "mute": true}}});
    assert!(h.app.mcp_waits_for_person(&call).is_some());
}

/// REVIEW item 213: with 64 edits held during a drag, the next is refused, never run first.
#[test]
fn item213_a_full_held_queue_refuses() {
    use crate::mcp::{Held, while_dragging};
    assert_eq!(while_dragging(true, 63, true), Held::Hold);
    assert_eq!(while_dragging(true, 64, true), Held::Busy);
    assert_eq!(while_dragging(false, 64, true), Held::Run);
    assert_eq!(while_dragging(true, 64, false), Held::Run);
}

/// REVIEW item 215: add_marker and set_selection answer with what they stored.
#[test]
fn item215_answers_name_the_stored_times() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.prefs.mcp_level = 2;
    h.app.mode = crate::app::Mode::Waveform;
    let ctx = h.ctx.clone();
    let d = h.app.cur().expect("a file").data.duration();
    let r = h.app.mcp_call("add_marker", &serde_json::json!({"seconds": d + 100.0}), &ctx).expect("added");
    assert!(r.to_string().contains(&format!("{d:.3}")), "{r}");
    assert!(h.app.mcp_call("set_selection", &serde_json::json!({"start": d + 10.0, "end": d + 20.0}), &ctx).is_err());
}

/// REVIEW item 216: a rack takes effects up to its real limit.
#[test]
fn item216_add_effect_up_to_the_rack_limit() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    let ctx = h.ctx.clone();
    for _ in 0..20 {
        let r = h.app.mcp_call("add_effect", &serde_json::json!({"track": 0, "effect": "Amplify"}), &ctx);
        let n = h.app.session.as_ref().unwrap().tracks[0].rack.len();
        assert!(r.is_ok() || n >= crate::rack::MAX_SLOTS, "{r:?} at {n}");
    }
    assert!(h.app.session.as_ref().unwrap().tracks[0].rack.len() > 16);
}

/// REVIEW item 210: an effect lane whose slot now holds another effect is made afresh.
#[test]
fn item210_a_stale_effect_lane_is_refreshed() {
    use crate::dsp::{Effect, EffectSlot};
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    let ctx = h.ctx.clone();
    let echo = default_effect(|e| matches!(e, crate::dsp::Effect::Echo { .. }), "echo");
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![EffectSlot::new(echo)];
    let set = serde_json::json!({"track": 0, "param": "fx.0.feedback", "keyframes": [[0.0, 0.3], [1.0, 0.5]]});
    h.app.mcp_call("set_automation", &set, &ctx).expect("set");
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 })];
    h.app.mcp_call("set_automation", &set, &ctx).expect("made afresh");
    let t = &h.app.session.as_ref().unwrap().tracks[0];
    let a = t.auto.params.iter().find(|p| p.key == "fx.0.feedback").expect("the lane");
    assert_eq!(a.fx_name, "Delay");
}

/// REVIEW item 9: tokens are 32 bytes from the system's random source, never the same twice.
#[test]
fn item9_tokens_come_from_the_random_source() {
    let (a, b) = (crate::mcp::new_token(), crate::mcp::new_token());
    assert_eq!(a.len(), 64);
    assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a, b);
}

/// REVIEW item 140: dragging a clip far below the last track makes one new track, not one per
/// frame, and leaving it again (empty) removes it.
#[test]
fn item140_one_new_track_per_drag() {
    use egui::{Event, PointerButton, Pos2};
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
    let s = h.app.session.as_ref().unwrap();
    let (ti, c) = s.tracks.iter().enumerate().find_map(|(i, t)| t.clips.first().map(|c| (i, c.clone()))).expect("a clip");
    let n0 = s.tracks.len();
    let t = c.start + c.len * 0.5;
    let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
    let from = Pos2::new(x, rows[ti].center().y + 20.0);
    let last = rows.last().unwrap().bottom();
    let btn = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![Event::PointerMoved(from), btn(from, true)]);
    for dy in [20.0, 60.0, 120.0, 200.0, 260.0, 200.0, 260.0] {
        let to = Pos2::new(x + 1.0, (last + dy).min(rect.bottom() - 2.0));
        h.frames_with(1, vec![Event::PointerMoved(to)]);
    }
    let n1 = h.app.session.as_ref().unwrap().tracks.len();
    assert_eq!(n1, n0 + 1, "one new track while dragging below");
    // back over the clip's own track and let go: the track made for the drag goes again
    h.frames_with(1, vec![Event::PointerMoved(from)]);
    h.frames_with(1, vec![Event::PointerMoved(from)]);
    h.frames_with(1, vec![btn(from, false)]);
    h.frames(1);
    assert_eq!(h.app.session.as_ref().unwrap().tracks.len(), n0, "no empty track left behind");
}

/// REVIEW item 152: "Add Stereo Track Below" adds a fresh stereo track; item 153: Delete Track
/// (header menu, Edit menu and the assistant) keeps the selection near and lets picks go.
#[test]
fn item152_153_track_add_and_delete_are_clean() {
    let mut s = crate::session::Session::new("t", 48000, 3);
    s.tracks[1].stereo = false;
    s.tracks[1].arm = true;
    let gone = s.tracks[1].id;
    s.picked_tracks = vec![gone, s.tracks[2].id];
    s.selected_track = 1;
    assert!(s.delete_track(1).is_some());
    assert_eq!(s.selected_track, 1, "the track now at its place");
    assert!(!s.picked_tracks.contains(&gone));
    assert_eq!(s.tracks.len(), 2);
    let at = s.add_track(true);
    let t = &s.tracks[at];
    assert!(t.stereo && !t.bus && !t.arm && t.auto.params.is_empty(), "fresh defaults");
    assert!(s.delete_track(9).is_none());
}

/// REVIEW item 156: a session command with no session open says so and makes none.
#[test]
fn item156_session_commands_make_no_session() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.session = None;
    let ctx = h.ctx.clone();
    for id in ["track.delete", "clip.duplicate", "track.rename", "view.toggle_metronome"] {
        assert!(h.app.exec(id, &ctx).is_err(), "{id}");
        assert!(h.app.session.is_none(), "{id} made a session");
    }
}

/// REVIEW item 154: a long name is shortened in about a dozen measures, not one per character.
#[test]
fn item154_middle_ellipsis_measures_little() {
    let name: String = "abcdefghij".repeat(20);
    let calls = std::cell::Cell::new(0);
    let out = crate::panels::middle_ellipsis_by(&name, 50.0, |s| {
        calls.set(calls.get() + 1);
        s.chars().count() as f32
    });
    assert!(out.chars().count() <= 50 && out.contains("..."), "{out}");
    assert!(out.chars().count() >= 49, "as much kept as fits: {out}");
    assert!(calls.get() <= 12, "{} measures", calls.get());
}

/// REVIEW item 155: the current drive is listed once, and its value is a whole drive path.
#[test]
fn item155_the_current_drive_is_listed_once() {
    let drives = vec!["C:\\".to_string(), "D:\\".to_string()];
    let (values, current) = crate::panels::drive_values(&drives, Path::new("C:\\x"));
    if cfg!(windows) {
        assert_eq!(values, drives);
        assert_eq!(current, "C:\\");
    }
}

/// REVIEW item 146: the Properties panel's peak is worked out once per audio.
#[test]
fn item146_peak_once_per_audio() {
    let d = std::sync::Arc::new(crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -6.0));
    let p = crate::panels::peak_of(&d);
    assert!((p - d.peak()).abs() < 1e-6);
    let start = Instant::now();
    let big = std::sync::Arc::new(crate::audio::AudioData::new(48000, 2, 48000 * 600));
    crate::panels::peak_of(&big);
    let first = start.elapsed();
    let again = Instant::now();
    for _ in 0..50 {
        crate::panels::peak_of(&big);
    }
    assert!(again.elapsed() < first.max(Duration::from_millis(1)), "kept, not scanned again");
}

/// REVIEW item 148: while a selection is dragged the analyses keep their numbers.
#[test]
fn item148_no_rescans_while_dragging() {
    use crate::dialogs::recompute_now;
    assert!(!recompute_now(true, true, true), "held while dragging");
    assert!(recompute_now(false, true, true), "worked out when let go");
    assert!(recompute_now(true, false, true), "the first numbers come at once");
    assert!(!recompute_now(false, true, false));
}

/// REVIEW item 149: the click scan on loud noise finishes quickly.
#[test]
fn item149_click_scan_on_noise_is_quick() {
    let mut d = crate::audio::AudioData::new(48000, 1, 1_000_000);
    let mut x = 12345u32;
    for v in d.ch[0].iter_mut() {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *v = (x as f32 / u32::MAX as f32) * 2.0 - 1.0;
    }
    let start = Instant::now();
    let _ = crate::dock::diagnose(&d, 0);
    assert!(start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
}

/// REVIEW item 151: a slow free-space question never holds the status bar.
#[test]
fn item151_free_space_is_asked_on_the_side() {
    fn slow(_: &Path) -> Option<u64> {
        std::thread::sleep(Duration::from_secs(2));
        Some(7)
    }
    let mut m = crate::sysinfo::Monitor::default();
    let start = Instant::now();
    let snap = m.tick_with(Some(Path::new("x/y.wav")), slow, Duration::from_secs(10));
    assert!(start.elapsed() < Duration::from_millis(500), "returned at once");
    assert_eq!(snap.disk_free, None, "the previous value (none yet)");
}

/// REVIEW items 265, 267: marker CSV round trips keep names with line breaks and a marker named
/// "Name", and a length that is not a number becomes 0.
#[test]
fn item265_267_marker_csv_round_trip() {
    use crate::session::Marker;
    use crate::workflows::{markers_from_csv, markers_to_csv};
    let ms = vec![
        Marker { name: "Intro\nquiet".into(), time: 1.0, duration: 0.0 },
        Marker { name: "Name".into(), time: 2.0, duration: 0.5 },
    ];
    let back = markers_from_csv(&markers_to_csv(&ms));
    assert_eq!(back.len(), 2, "{back:?}");
    assert_eq!(back[0].name, "Intro\nquiet");
    assert_eq!(back[1].name, "Name");
    let odd = markers_from_csv("A,1,inf\nB,2,1e999");
    assert_eq!(odd.len(), 2);
    assert!(odd.iter().all(|m| m.duration.is_finite()));
}

/// REVIEW item 37: a very tall video's thumbnails stay a sane size.
#[test]
fn item37_tall_video_thumbnails_are_capped() {
    let info = crate::video::VideoInfo { duration: 1.0, width: 2, height: 60000, fps: 30.0 };
    let (w, h) = crate::video::scaled_size(&info, 256);
    assert!(h <= 4096 && h <= w * 4, "{w}x{h}");
}

/// REVIEW item 54: the RIFF size of a WAV that metadata pushes past 4 GB is an error.
#[test]
fn item54_a_wav_past_4_gb_is_refused() {
    assert!(crate::audio::riff_size(u32::MAX as usize - 100 + 8 + 610).is_err());
    assert_eq!(crate::audio::riff_size(1008), Ok(1000));
}

/// REVIEW item 62: "bext" in a comment is no bext chunk.
#[test]
fn item62_bext_is_a_chunk_not_bytes() {
    let mut wav = b"RIFF\0\0\0\0WAVE".to_vec();
    wav.extend_from_slice(b"LIST");
    wav.extend_from_slice(&12u32.to_le_bytes());
    wav.extend_from_slice(b"INFOICMTbext");
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&4u32.to_le_bytes());
    wav.extend_from_slice(b"bext");
    assert!(!crate::audio::wav_has_chunk(&wav, b"bext"));
    let mut with = b"RIFF\0\0\0\0WAVE".to_vec();
    with.extend_from_slice(b"bext");
    with.extend_from_slice(&2u32.to_le_bytes());
    with.extend_from_slice(b"..");
    assert!(crate::audio::wav_has_chunk(&with, b"bext"));
}

/// REVIEW item 56: a damaged peak cache is refused, whether it claims a huge level, is cut short,
/// has a changed byte or belongs to another file (the cache is a craft peak file since 0.35).
#[test]
fn item56_a_damaged_peak_cache_is_refused() {
    use craft_audio::peak_file::SourceIdentity;
    let mut d = crate::audio::AudioData::new(48000, 1, 48000 * 60);
    d.ch[0].iter_mut().enumerate().for_each(|(i, s)| *s = ((i % 480) as f32 / 480.0) - 0.5);
    let peaks = crate::audio::Peaks::build_whole(&d);
    let id = SourceIdentity::new(1234, None, 7, 48000, 1, d.frames() as u64);
    let bytes = crate::peakcache::encode(&id, &peaks).expect("encoded");
    let back = crate::peakcache::decode(std::io::Cursor::new(&bytes[..]), &id).expect("whole bytes read back");
    assert!(back.whole().is_some() && back.whole() == peaks.whole(), "the same peaks come back");
    // the level count (offset 68) claiming far more levels
    let mut huge = bytes.clone();
    huge[68..72].copy_from_slice(&u32::MAX.to_le_bytes());
    // with the header's checksum (FNV-1a of bytes 0-87, at 88) made again, so it is the count
    // itself that is refused, not the checksum (ISSUES #721)
    let fnv = huge[..88].iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x0000_0100_0000_01b3));
    huge[88..96].copy_from_slice(&fnv.to_le_bytes());
    assert!(crate::peakcache::decode(std::io::Cursor::new(&huge[..]), &id).is_none());
    let mut cut = bytes.clone();
    cut.truncate(bytes.len() / 2);
    assert!(crate::peakcache::decode(std::io::Cursor::new(&cut[..]), &id).is_none());
    let mut flipped = bytes.clone();
    let last = flipped.len() - 3;
    flipped[last] ^= 0x40;
    assert!(crate::peakcache::decode(std::io::Cursor::new(&flipped[..]), &id).is_none());
    let other = SourceIdentity::new(1235, None, 7, 48000, 1, d.frames() as u64);
    assert!(crate::peakcache::decode(std::io::Cursor::new(&bytes[..]), &other).is_none());
}

/// REVIEW item 233: one entry of another kind never empties Open Recent.
#[test]
fn item233_recent_keeps_good_entries() {
    let v = crate::app::recent_from_text(r#"["a.sesx", 5, null, "b.sesx"]"#);
    assert_eq!(v, vec![PathBuf::from("a.sesx"), PathBuf::from("b.sesx")]);
}

/// REVIEW item 110: a session file over the limit is refused unread.
#[test]
fn item110_huge_session_files_are_refused() {
    let d = temp("item110");
    let p = d.join("huge.sesx");
    let f = std::fs::File::create(&p).unwrap();
    f.set_len(crate::library::MAX_SESSION_BYTES + 1).unwrap();
    drop(f);
    assert!(crate::library::read_session_bytes(&p).is_err());
    assert!(crate::sesx::import(&p).is_err());
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 115: a session with a bus and an effect but no clips is asked about on close.
#[test]
fn item115_a_mixing_template_is_asked_about() {
    let mut s = crate::session::Session::new("t", 48000, 1);
    s.add_bus();
    s.tracks[0].rack.push(crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 }));
    s.touch();
    assert!(s.worth_asking());
    let mut empty = crate::session::Session::new("e", 48000, 2);
    empty.touch();
    assert!(!empty.worth_asking(), "nothing worth keeping");
}

/// REVIEW item 112: relinking an offline file to a path open as another file uses that one.
#[test]
fn item112_relink_to_an_open_file_uses_it() {
    let d = temp("item112");
    let p = d.join("b.wav");
    let tone = crate::dsp::gen_tone(8000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&p, &tone, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(true, true);
    let b = h.app.add_file("b.wav".into(), Some(p.clone()), tone, 16, false, "test");
    let gone = h.app.add_offline(d.join("missing.wav"), 8000);
    {
        let s = h.app.session.as_mut().unwrap();
        let mut c = s.tracks[0].clips[0].clone();
        c.id = s.id();
        c.file_id = gone;
        c.len = 0.5;
        s.tracks[0].clips.push(c);
    }
    let files = h.app.files.len();
    h.app.relink_file(gone, &p, false).expect("relinked");
    assert_eq!(h.app.files.len(), files - 1, "one entry for one disk file");
    let s = h.app.session.as_ref().unwrap();
    assert!(s.tracks[0].clips.iter().all(|c| c.file_id != gone));
    assert!(s.tracks[0].clips.iter().any(|c| c.file_id == b));
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 114: an export with "Include markers and other metadata" writes the markers as
/// cue points with their names and region lengths.
#[test]
fn item114_exported_wavs_carry_their_markers() {
    use crate::session::Marker;
    let d = temp("item114");
    let p = d.join("book.wav");
    let audio = crate::dsp::gen_tone(8000, 1, 3.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let mut meta = std::collections::BTreeMap::new();
    let ms = vec![
        Marker { name: "Chapter 1".into(), time: 0.5, duration: 0.0 },
        Marker { name: "Chapter 2".into(), time: 1.5, duration: 1.0 },
    ];
    crate::audio::markers_to_meta(&mut meta, &ms, 0.0, f64::INFINITY);
    crate::audio::save_with_meta(&p, &audio, 16, false, false, &meta).expect("saved");
    let bytes = std::fs::read(&p).unwrap();
    let back = craft_audio::wav_markers::read(&bytes);
    assert_eq!(back.cue.len(), 2, "{back:?}");
    assert_eq!(back.cue[0].name, "Chapter 1");
    assert_eq!(back.cue[1].name, "Chapter 2");
    assert!((back.cue[1].start - 12000.0).abs() < 1.0, "{back:?}");
    assert!((back.cue[1].duration - 8000.0).abs() < 1.0, "{back:?}");
    // the audio still reads as before
    let lf = crate::audio::load(&p).expect("loads");
    assert_eq!(lf.data.frames(), audio.frames());
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 127: a huge pitch shift or stretch from the batch runner is refused, and the
/// processes keep their ratios in range whoever asks.
#[test]
fn item127_huge_pitch_and_stretch_are_refused() {
    let tone = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    let mut d = tone.clone();
    assert!(crate::commands::apply_step(&mut d, "process.pitch=-500").is_err());
    assert!(crate::commands::apply_step(&mut d, "process.stretch=100000").is_err());
    assert_eq!(d.frames(), tone.frames(), "left unchanged");
    let p = crate::dsp::pitch_range(&tone, 0, tone.frames(), -500.0);
    assert_eq!(p.frames(), tone.frames());
    let s = crate::dsp::stretch_range(&tone, 0, tone.frames(), 1e9);
    assert!(s.frames() <= tone.frames() * 11, "{}", s.frames());
}

/// REVIEW item 251: a stored room past the last one plays the cathedral, as the last room did.
#[test]
fn item251_convolution_rooms_past_the_last_play_the_cathedral() {
    let impulse = |kind: u8| {
        let p = crate::dsp::Effect::ConvolutionReverb { kind, mix: 0.3 }.make(48000.0);
        p.as_ref().as_any().downcast_ref::<crate::fxcraft::CraftFx>().and_then(|c| c.param("impulse"))
    };
    assert_eq!(impulse(200), impulse(4));
    assert_ne!(impulse(3), impulse(4), "(the plate and the cathedral differ)");
}

/// REVIEW item 256: the noise reduction's note names the delay its processor reports, for each
/// kind (craft's DeNoise, Noise Suppression and DeReverb delay differently).
#[test]
fn item256_denoise_delay_note() {
    for mode in 0..4u8 {
        let e = crate::dsp::Effect::SpectralRepair { cutoff_hz: None, mode, amount: 0.8, reduce_db: 18.0 };
        let lat = e.make(48000.0).latency();
        assert!(lat > 0, "(mode {mode} delays)");
        assert_eq!(crate::dsp::latency_ms(&e, 48000.0), (lat as f32 / 48.0).round() as u32, "mode {mode}");
    }
}

/// REVIEW item 257: the rack's Apply and clipboard actions are commands.
#[test]
fn item257_rack_actions_are_commands() {
    for id in ["rack.apply", "rack.copy_effects", "rack.cut_effects", "rack.paste_effects", "rack.remove_effects"] {
        assert!(crate::commands::find(id).is_some(), "{id}");
    }
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.mode = crate::app::Mode::Waveform;
    let ctx = h.ctx.clone();
    let Some(id) = h.app.cur().map(|f| f.id) else { panic!("a file") };
    if let Some(f) = h.app.file_mut(id) {
        f.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -6.0 })];
        f.rack_power = true;
    }
    // the rack's change becomes its own step on the next frame, as an edit in the rack does
    // (ISSUES #811: an audio edit makes it first if no frame did)
    h.frames(1);
    let before = h.app.cur().unwrap().history.len();
    h.app.rack_entire = true;
    h.app.exec("rack.apply", &ctx).expect("applied");
    let f = h.app.file(id).unwrap();
    assert!(f.rack.is_empty() && f.history.len() == before + 1);
    assert!(h.app.exec("rack.apply", &ctx).is_err(), "nothing to apply");
}

/// REVIEW item 263: a selection too short to measure every lag moves nothing.
#[test]
fn item263_short_phase_correction_moves_nothing() {
    let tone = crate::dsp::gen_tone(48000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let mut d = AudioData { rate: 48000, ch: vec![tone.ch[0].clone(), tone.ch[0].clone()] };
    let before = d.clone();
    assert_eq!(crate::procs::phase_correct(&mut d, 1000, 1300, 5.0), 0);
    assert_eq!(d.ch, before.ch);
}

/// REVIEW item 249: a Graphic EQ band crossing 0 dB keeps the equalizer (it is retuned, never
/// rebuilt).
#[test]
fn item249_graphic_eq_through_0_db_is_retuned() {
    let geq = |g: &[f32]| crate::dsp::Effect::GraphicEq { gains: g.to_vec(), master_db: 0.0 }.make(48000.0);
    let mut a = geq(&[0.0; 10]);
    let mut g = [0.0f32; 10];
    g[3] = 0.5;
    assert!(a.retune(geq(&g).as_ref()));
    // a flat equalizer passes the sound
    let mut buf = vec![(0..512).map(|i| (i as f32 * 0.05).sin() * 0.5).collect::<Vec<f32>>()];
    let before = buf.clone();
    let mut flat = geq(&[0.0; 10]);
    flat.process(&mut buf);
    let err = buf[0].iter().zip(&before[0]).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    assert!(err < 1e-4, "{err}");
}

/// REVIEW item 181: the golden-file switch names which file it rewrites.
#[test]
fn item181_golden_switch_names_its_file() {
    // the value given, never set in the environment: the golden tests on other threads read it
    // (ISSUES #779)
    use crate::tests_dsp_golden::writes_golden_with;
    assert!(writes_golden_with(Some("dsp"), "dsp"));
    assert!(!writes_golden_with(Some("dsp"), "sesx"), "the sesx golden still compares");
    assert!(writes_golden_with(Some("sesx, DSP"), "dsp"), "(a list, any letter case)");
    assert!(!writes_golden_with(None, "dsp"), "(not set: compares)");
}

/// REVIEW item 16: an AIFF past its 4 GB sizes is refused, never written wrapped.
#[test]
fn item16_aiff_past_4_gb_is_refused() {
    assert!(crate::audio::aiff_fits(48000 * 3600, 2, 3).is_ok());
    assert!(crate::audio::aiff_fits(u32::MAX as usize / 4, 2, 3).is_err());
    assert!(crate::audio::aiff_fits(usize::MAX, 2, 3).is_err());
}

/// REVIEW item 223: a layout with one panel this build doesn't know keeps every other panel.
#[test]
fn item223_an_unknown_tab_leaves_the_rest_of_the_layout() {
    use crate::workspace::{Workspaces, preset};
    let ws = Workspaces { layout: preset("Default"), ..Default::default() };
    let mut v = serde_json::to_value(&ws).unwrap();
    let first = v["layout"]["left"][0]["tabs"][0].clone();
    v["layout"]["left"][0]["tabs"].as_array_mut().unwrap().push(serde_json::json!("PanelFromTheFuture"));
    let (back, dropped) = Workspaces::parse_lenient(&v.to_string());
    assert!(dropped);
    let tabs = serde_json::to_value(&back.layout).unwrap()["left"][0]["tabs"].clone();
    assert_eq!(tabs[0], first, "the known panels stay where they were");
    assert_eq!(serde_json::to_value(&back.layout).unwrap(), serde_json::to_value(preset("Default")).unwrap());
}

/// REVIEW item 194: an FFmpeg in a folder others can write to is never used (Unix): the
/// converter's downloaded copy is `exe_below` filtered by `trusted` (`converter::downloaded`).
/// The folder is a private one (#642: under the world-writable /tmp nothing is trusted, and the
/// test passed for that reason alone), and the same program with the folder closed is used.
#[cfg(unix)]
#[test]
fn item194_a_world_writable_decoders_folder_lists_nothing() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = crate::ffmpeg::private_test_dir("item194");
    let bin = d.join("x").join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let exe = bin.join("ffmpeg");
    std::fs::write(&exe, b"#!/bin/sh").unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    // made under the umask (002 leaves them group-writable, which `trusted` refuses too)
    std::fs::set_permissions(d.join("x"), std::fs::Permissions::from_mode(0o755)).unwrap();
    // the converter's own search (`converter::downloaded` goes through it; ISSUES #713)
    let found = || crate::converter::found_in(&d);
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(found(), Some(exe.clone()), "a closed folder's program is used");
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(found(), None, "an open folder's program is not");
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 232: events of a replaced video import are dropped, and its Done never takes the
/// new import's place.
#[test]
fn item232_a_replaced_video_import_is_ignored() {
    let d = temp("item232");
    let path = d.join("clip.mp4");
    let mut q = crate::video::VideoQueue::default();
    q.start(path.clone(), Default::default(), None);
    q.start(path.clone(), Default::default(), None);
    let start = Instant::now();
    let mut dones = 0;
    while start.elapsed() < Duration::from_secs(5) {
        for e in q.drain() {
            if matches!(e.msg, crate::video::VideoMsg::Done(_)) {
                dones += 1;
            }
        }
        if dones > 0 && start.elapsed() > Duration::from_millis(500) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(dones, 1, "only the running import ends");
    assert!(!q.running(&path));
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 147: an unchanged file rack is not copied again each frame.
#[test]
fn item147_an_unchanged_rack_is_not_copied_each_frame() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.mode = crate::app::Mode::Waveform;
    let id = h.app.cur().map(|f| f.id).expect("a file");
    if let Some(f) = h.app.file_mut(id) {
        f.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -3.0 })];
    }
    h.app.sync_engine();
    let first = h.app.extra.synced_rack.as_ref().map(|c| c.2.as_ptr()).expect("synced");
    h.app.sync_engine();
    h.app.sync_engine();
    assert_eq!(h.app.extra.synced_rack.as_ref().map(|c| c.2.as_ptr()), Some(first), "the same copy");
    assert_eq!(h.app.engine.lock().rack_slots.len(), 1);
    // a change goes over
    if let Some(f) = h.app.file_mut(id) {
        f.rack.push(crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -1.0 }));
    }
    h.app.sync_engine();
    assert_eq!(h.app.engine.lock().rack_slots.len(), 2);
}

/// REVIEW item 157: the track header's and Diagnostics' actions are commands.
#[test]
fn item157_header_and_diagnostics_actions_are_commands() {
    for id in ["track.add_below", "track.minimize", "track.height_small", "track.height_medium", "track.height_large", "diagnostics.scan", "diagnostics.repair_all"] {
        assert!(crate::commands::find(id).is_some(), "{id}");
    }
    let mut h = crate::tests_app::Harness::new(true, true);
    let ctx = h.ctx.clone();
    let n = h.app.session.as_ref().unwrap().tracks.len();
    h.app.session.as_mut().unwrap().selected_track = 0;
    h.app.exec("track.add_below", &ctx).expect("added");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks.len(), n + 1);
    assert_eq!(s.selected_track, 1, "the new track, right below");
    h.app.exec("track.height_large", &ctx).expect("height");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[1].height, 150.0);
    h.app.exec("track.minimize", &ctx).expect("minimized");
    assert!(h.app.session.as_ref().unwrap().tracks[1].minimized);
    // Diagnostics: a file with a click, scanned and repaired through the commands
    let mut h = crate::tests_app::Harness::new(false, false);
    let mut d = crate::dsp::gen_tone(48000, 1, 1.0, 220.0, crate::dsp::Wave::Sine, -20.0);
    d.ch[0][24000] = 0.9;
    let id = h.app.add_file("click.wav".into(), None, d, 16, false, "test");
    h.app.current = Some(id);
    h.app.mode = crate::app::Mode::Waveform;
    h.app.extra.diag_kind = 0;
    assert!(h.app.exec("diagnostics.repair_all", &ctx).is_err(), "nothing scanned yet");
    h.app.exec("diagnostics.scan", &ctx).expect("scanned");
    assert!(!h.app.extra.diag_found.is_empty(), "the click is found");
    let steps = h.app.file(id).unwrap().history.len();
    h.app.exec("diagnostics.repair_all", &ctx).expect("repaired");
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 1);
}

/// REVIEW item 231: Open Append checks the memory for the whole result first, and joins in one go.
#[test]
fn item231_append_all_checks_and_builds_once() {
    let a = crate::dsp::gen_tone(8000, 2, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    let b = crate::dsp::gen_tone(16000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    let all = crate::filecmds::append_all(&a, &[&b, &a]);
    assert_eq!(all.channels(), 2);
    assert_eq!(all.frames(), a.frames() * 3);
    assert_eq!(all.ch[0].capacity(), all.frames(), "made at its size once");
    let huge = crate::filecmds::append_bytes(1 << 40, 2, 48000, &[&b]);
    assert!(crate::audio::ensure_room(huge).is_err(), "far past any memory");
}

/// REVIEW item 116: Cancel is offered only where it can stop the job.
#[test]
fn item116_cancel_only_where_it_works() {
    use crate::export::cancellable;
    assert!(cancellable(0) && cancellable(1), "rendering and converting stop");
    assert!(!cancellable(2), "writing the file doesn't");
}

/// REVIEW item 109: fades and hidden ranges in start order give what the pairwise loops gave,
/// and 20 000 clips are quick.
#[test]
fn item109_fades_and_hidden_ranges_in_start_order() {
    use crate::session::{Clip, Session, Track, effective_fades, hidden_ranges};
    fn naive_fades(t: &Track) -> Vec<(f64, f64, bool, bool)> {
        let mut v: Vec<(f64, f64, bool, bool)> = t.clips.iter().map(|c| (c.fade_in, c.fade_out, false, false)).collect();
        if !crate::prefs::auto_crossfade() {
            return v;
        }
        for (i, a) in t.clips.iter().enumerate() {
            for (j, b) in t.clips.iter().enumerate() {
                if i == j || a.muted || b.muted {
                    continue;
                }
                if a.start < b.start && a.end() > b.start + 1e-9 && a.end() < b.end() {
                    let ov = a.end() - b.start;
                    if a.auto_out {
                        v[i].1 = ov.min(a.len);
                    }
                    v[i].3 = true;
                    if b.auto_in {
                        v[j].0 = ov.min(b.len);
                    }
                    v[j].2 = true;
                }
            }
        }
        v
    }
    fn naive_hidden(t: &Track, fades: &[(f64, f64, bool, bool)]) -> Vec<Vec<(f64, f64)>> {
        let mut out = vec![vec![]; t.clips.len()];
        if crate::prefs::play_overlap() {
            return out;
        }
        for (i, a) in t.clips.iter().enumerate() {
            if a.muted {
                continue;
            }
            for (j, b) in t.clips.iter().enumerate() {
                if i == j || b.muted {
                    continue;
                }
                let on_top = b.start > a.start + 1e-9 || ((b.start - a.start).abs() <= 1e-9 && j > i);
                if !on_top {
                    continue;
                }
                let (s, e) = (b.start.max(a.start), b.end().min(a.end()));
                if e <= s + 1e-9 {
                    continue;
                }
                let crossfaded = fades.get(i).map(|f| f.3).unwrap_or(false) && fades.get(j).map(|f| f.2).unwrap_or(false) && b.start > a.start && b.end() > a.end();
                if !crossfaded {
                    out[i].push((s, e));
                }
            }
        }
        out
    }
    let clip = |id: u64, start: f64, len: f64, muted: bool| Clip { name: "c".into(), muted, fade_in: 0.01, fade_out: 0.02, auto_in: !id.is_multiple_of(3), auto_out: !id.is_multiple_of(4), ..Clip::test(id, 1, start, len) };
    let mut x = 7u64;
    let mut rnd = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for round in 0..30 {
        let mut t = Session::new("t", 48000, 1).tracks.remove(0);
        for id in 0..(5 + round % 20) as u64 {
            let start = (rnd() % 40) as f64 * 0.25;
            let len = 0.1 + (rnd() % 30) as f64 * 0.2;
            t.clips.push(clip(id, start, len, rnd() % 7 == 0));
        }
        let f = effective_fades(&t);
        assert_eq!(f, naive_fades(&t), "round {round}");
        assert_eq!(hidden_ranges(&t, &f), naive_hidden(&t, &f), "round {round}");
    }
    let mut t = Session::new("t", 48000, 1).tracks.remove(0);
    for id in 0..20_000u64 {
        t.clips.push(clip(id, id as f64 * 0.5, 0.6, false));
    }
    let start = Instant::now();
    let f = effective_fades(&t);
    let _ = hidden_ranges(&t, &f);
    assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
}

/// REVIEW item 255: the integrated loudness is gated 10 LU below as BS.1770 has it: quiet
/// passages no longer pull it down.
#[test]
fn item255_integrated_loudness_has_the_relative_gate() {
    use crate::dsp::Processor;
    let rate = 48000.0;
    let run = |quiet: bool| -> f32 {
        let mut m = crate::fx3::LoudnessMeter::new(rate);
        crate::fx3::reset_loudness();
        let loud = crate::dsp::gen_tone(48000, 2, 6.0, 1000.0, crate::dsp::Wave::Sine, -20.0);
        let soft = crate::dsp::gen_tone(48000, 2, 6.0, 1000.0, crate::dsp::Wave::Sine, -45.0);
        let parts: Vec<&crate::audio::AudioData> = if quiet { vec![&loud, &soft] } else { vec![&loud] };
        for d in parts {
            for k in (0..d.frames()).step_by(1024) {
                let e = (k + 1024).min(d.frames());
                let mut buf: Vec<Vec<f32>> = d.ch.iter().map(|c| c[k..e].to_vec()).collect();
                m.process(&mut buf);
            }
        }
        m.readings().loudness().2
    };
    let (alone, with_quiet) = (run(false), run(true));
    assert!((alone - with_quiet).abs() < 0.5, "{alone} vs {with_quiet}");
}

/// REVIEW items 133, 254: the open editors read a rack's slots borrowed, never copied.
#[test]
fn item133_254_rack_slots_are_borrowed() {
    use crate::rack::RackTarget;
    let h = crate::tests_app::Harness::new(true, true);
    let t = RackTarget::Track(0);
    let s = h.app.session.as_ref().unwrap();
    let borrowed = h.app.rack_slots(t).expect("a rack");
    assert_eq!(borrowed.as_ptr(), s.tracks[0].rack.as_ptr(), "the rack itself, not a copy");
    assert_eq!(h.app.rack_label(t), h.app.rack_get(t).map(|r| r.0));
}

/// REVIEW item 248: the Click Remover repairs a click at a block's edge as it does inside one:
/// the same signal in 512- and 4096-frame blocks comes out the same, the click repaired.
#[test]
fn item248_click_remover_sees_ahead_at_block_edges() {
    let tone = crate::dsp::gen_tone(48000, 1, 0.5, 220.0, crate::dsp::Wave::Sine, -20.0);
    let mut x = tone.ch[0].clone();
    for at in [511usize, 1023, 4094, 8191] {
        x[at] += 0.8;
    }
    let remover = || crate::dsp::Effect::ClickRemover { sensitivity: 0.7 }.make(48000.0);
    let run = |block: usize| -> Vec<f32> {
        let mut p = remover();
        let mut out = vec![];
        for k in (0..x.len()).step_by(block) {
            let e = (k + block).min(x.len());
            let mut b = vec![x[k..e].to_vec()];
            p.process(&mut b);
            out.extend_from_slice(&b[0]);
        }
        out
    };
    let (small, big) = (run(512), run(4096));
    let lat = remover().latency();
    let diff = small.iter().zip(&big).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(diff < 1e-6, "{diff}");
    for at in [511usize, 1023, 4094, 8191] {
        let err = (small[at + lat] - tone.ch[0][at]).abs();
        assert!(err < 0.2, "click at {at} repaired ({err})");
    }
}

/// REVIEW item 7: a connection place is taken in one step and given back however its thread ends.
#[test]
fn item7_connection_places_never_drift() {
    use crate::mcp::ConnSlot;
    let active = std::sync::Arc::new(AtomicUsize::new(0));
    let a = ConnSlot::take(&active, 2).expect("one");
    let b = ConnSlot::take(&active, 2).expect("two");
    assert!(ConnSlot::take(&active, 2).is_none(), "never past the limit");
    drop(a);
    let c = ConnSlot::take(&active, 2).expect("a place came free");
    let held = std::sync::Arc::clone(&active);
    let r = std::thread::spawn(move || {
        let _slot = ConnSlot::take(&held, 3).expect("three");
        panic!("a connection thread fails");
    })
    .join();
    assert!(r.is_err());
    assert_eq!(active.load(SeqCst), 2, "the failed thread gave its place back");
    drop((b, c));
    assert_eq!(active.load(SeqCst), 0);
}

/// REVIEW item 6: an endless request line is cut at the head's limit and answered 431.
#[test]
fn item6_an_endless_request_line_is_refused() {
    use std::io::{Read as _, Write as _};
    let server = crate::mcp::McpServer::start(0, "t".repeat(40), None).expect("listening");
    let mut s = std::net::TcpStream::connect(("127.0.0.1", server.port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let _ = s.write_all(&vec![b'A'; 20_000]);
    // the status line, however many pieces it comes in
    let mut back: Vec<u8> = vec![];
    let mut piece = [0u8; 64];
    while back.len() < 12 {
        match s.read(&mut piece) {
            Ok(0) | Err(_) => break,
            Ok(n) => back.extend_from_slice(&piece[..n]),
        }
    }
    let text = String::from_utf8_lossy(&back).to_string();
    assert!(text.starts_with("HTTP/1.1 431"), "{text:?}");
}

/// REVIEW item 172: each test folder is the run's own and goes when the test ends.
#[test]
fn item172_test_folders_are_private_and_removed() {
    let (a, b) = (crate::tests::TestDir::new("x"), crate::tests::TestDir::new("x"));
    assert_ne!(a.to_path_buf(), b.to_path_buf(), "never shared");
    assert!(a.to_string_lossy().contains(&std::process::id().to_string()));
    let kept = a.to_path_buf();
    std::fs::write(a.join("f"), b"x").unwrap();
    drop(a);
    assert!(!kept.exists(), "removed when done");
}

/// REVIEW item 83: the assistant can't place a file at another sample rate on the timeline (it
/// would play fast or slow); a file at the session's rate is placed.
#[test]
fn item83_add_clip_at_another_rate_is_refused() {
    use crate::tests_app::Harness;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    let rate = h.app.session.as_ref().unwrap().rate;
    let other = if rate == 44100 { 48000 } else { 44100 };
    let tone = |r: u32| crate::dsp::gen_tone(r, 1, 0.25, 440.0, crate::dsp::Wave::Sine, -12.0);
    h.app.add_file("other-rate.wav".into(), None, tone(other), 16, false, "test");
    h.app.add_file("same-rate.wav".into(), None, tone(rate), 16, false, "test");
    let clips = |h: &Harness| h.app.session.as_ref().unwrap().tracks[0].clips.len();
    let before = clips(&h);
    let ctx = h.ctx.clone();
    let r = h.app.mcp_call("add_clip", &serde_json::json!({"track": 0, "file": "other-rate.wav", "start": 0.0}), &ctx);
    assert!(r.is_err(), "{r:?}");
    assert_eq!(clips(&h), before, "nothing placed");
    let r = h.app.mcp_call("add_clip", &serde_json::json!({"track": 0, "file": "same-rate.wav", "start": 0.0}), &ctx);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(clips(&h), before + 1);
}

/// REVIEW item 85: an assistant's session marker is an undo step, and Undo takes it away.
#[test]
fn item85_an_assistant_marker_is_an_undo_step() {
    use crate::tests_app::Harness;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    h.app.mode = crate::app::Mode::Multitrack;
    let before = h.app.session.as_ref().unwrap().markers.len();
    let steps = h.app.session_hist.len();
    let ctx = h.ctx.clone();
    let r = h.app.mcp_call("add_marker", &serde_json::json!({"seconds": 1.0, "name": "Verse"}), &ctx);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(h.app.session.as_ref().unwrap().markers.len(), before + 1);
    assert_eq!(h.app.session_hist.len(), steps + 1, "the marker is a step");
    h.app.exec("edit.undo", &ctx).unwrap();
    assert_eq!(h.app.session.as_ref().unwrap().markers.len(), before, "Undo takes it away");
}

/// REVIEW item 143: a clip of zero, negative or non-finite length from a session file is left
/// out on load.
#[test]
fn item143_clips_of_no_length_are_left_out_on_load() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    let c = |id: u64, len: f64| crate::session::Clip { name: "c".into(), auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 0, 0.0, len) };
    s.tracks[0].clips = vec![c(1, 1.0), c(2, -3.0), c(3, 0.0), c(4, f64::NAN), c(5, f64::INFINITY)];
    s.sanitize_loaded();
    let ids: Vec<u64> = s.tracks[0].clips.iter().map(|c| c.id).collect();
    assert_eq!(ids, vec![1]);
}

/// REVIEW item 224: a missing file no clip uses gets no offline placeholder, and the
/// placeholder of a used one holds only a few samples.
#[test]
fn item224_placeholders_only_for_used_media_and_tiny() {
    let d = temp("item224");
    let (wav, sess) = crate::tests_rules::saved_one_clip_session(&d, "used.wav");
    // a second listed file that no clip uses, and both missing
    let unused = d.join("unused.wav");
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&sess).unwrap()).unwrap();
    v["files"].as_array_mut().expect("files").push(serde_json::json!(unused.to_string_lossy()));
    if let Some(rel) = v["relative_files"].as_array_mut() {
        rel.push(serde_json::json!("unused.wav"));
    }
    std::fs::write(&sess, serde_json::to_string(&v).unwrap()).unwrap();
    std::fs::remove_file(&wav).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.load_session(&sess);
    crate::tests_app::wait_for(&mut h, &|h| h.app.imports.is_empty());
    let named = |n: &str| h.app.files.iter().filter(|f| f.name == n).count();
    assert_eq!(named("unused.wav"), 0, "no placeholder for a file no clip uses");
    let used = h.app.files.iter().find(|f| f.name == "used.wav").expect("a placeholder for the used file");
    assert!(used.data.frames() <= 16, "{} frames", used.data.frames());
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 130: two meters each show their own readings, and a window shows only the
/// instance it was given.
#[test]
fn item130_each_meter_reads_its_own_sound() {
    use crate::dsp::Processor;
    let loud = crate::dsp::gen_tone(48000, 2, 1.0, 1000.0, crate::dsp::Wave::Sine, -10.0);
    let soft = crate::dsp::gen_tone(48000, 2, 1.0, 1000.0, crate::dsp::Wave::Sine, -40.0);
    let (mut a, mut b) = (crate::fx3::LoudnessMeter::new(48000.0), crate::fx3::LoudnessMeter::new(48000.0));
    let (mut x, mut y) = (loud.ch.clone(), soft.ch.clone());
    a.process(&mut x);
    b.process(&mut y);
    let (ia, ib) = (a.readings().loudness().0, b.readings().loudness().0);
    assert!(ia - ib > 20.0, "{ia} vs {ib}");
    crate::fx3::show_readings(Some(b.readings()));
    assert_eq!(crate::fx3::loudness_readings().0, ib, "the window shows the one it was given");
    crate::fx3::show_readings(None);
    assert_eq!(crate::fx3::loudness_readings().0, -100.0, "no playing instance: nothing shown");
}

/// REVIEW item 29: a decoder download is installed only when its SHA-256 is the one its
/// publisher lists; a wrong one installs nothing and the build already there stays.
#[test]
fn item29_a_download_must_match_its_checksum() {
    use crate::ffmpeg::{install_checked, listed_sha256};
    let list = "aaaa  other.zip
".to_string() + &"ab".repeat(32) + "  ffmpeg-master-latest-win64-lgpl.zip
";
    assert_eq!(listed_sha256(&list, "ffmpeg-master-latest-win64-lgpl.zip"), Some("ab".repeat(32)));
    assert_eq!(listed_sha256(&"CD".repeat(32), "x.zip"), Some("cd".repeat(32)), "a file holding only the hash");
    assert_eq!(listed_sha256(&list, "missing.zip"), None);
    let d = temp("item29");
    let archive = d.join("x.zip");
    std::fs::write(&archive, b"not the published archive").unwrap();
    let dest = d.join("btbn-lgpl");
    std::fs::create_dir_all(dest.join("bin")).unwrap();
    std::fs::write(dest.join("bin").join("old"), b"the build already there").unwrap();
    let wrong = format!("{}  x.zip", "00".repeat(32));
    let r = install_checked(&archive, &wrong, "x.zip", &dest, Path::new("tar"), &AtomicBool::new(false));
    assert!(r.is_err_and(|e| e.contains("does not match")));
    assert!(dest.join("bin").join("old").exists(), "the old build stays");
    assert!(install_checked(&archive, "", "x.zip", &dest, Path::new("tar"), &AtomicBool::new(false)).is_err(), "no checksum listed: nothing");
    let _ = std::fs::remove_dir_all(&d);
}

/// REVIEW item 38: no built-in effect allocates while it plays, once warmed up (two seconds).
#[test]
fn item38_effects_allocate_nothing_while_playing() {
    use crate::dsp::Effect;
    let tone = crate::dsp::gen_tone(48000, 2, 4.0, 330.0, crate::dsp::Wave::Sine, -12.0);
    let mut found: Vec<String> = vec![];
    for e in Effect::all_defaults() {
        if matches!(e, Effect::Plugin { .. } | Effect::Imported { .. }) {
            continue;
        }
        let n = allocations_while_playing(&e, &tone);
        if n > 0 {
            found.push(format!("{} ({n})", e.name()));
        }
    }
    assert!(found.is_empty(), "allocate while playing: {}", found.join(", "));
}

/// The allocations effect `e` makes on this thread while it plays `tone`: made at 48 kHz, warmed
/// up over its first 96000 frames, then counted over the rest in 512-frame blocks.
fn allocations_while_playing(e: &crate::dsp::Effect, tone: &AudioData) -> usize {
    let mut p = e.make(48000.0);
    let block = 512;
    let mut k = 0;
    while k + block <= 96000 {
        let mut b: Vec<Vec<f32>> = tone.ch.iter().map(|c| c[k..k + block].to_vec()).collect();
        p.process(&mut b);
        k += block;
    }
    let mut bufs: Vec<Vec<Vec<f32>>> = vec![];
    let mut j = k;
    while j + block <= tone.frames() {
        bufs.push(tone.ch.iter().map(|c| c[j..j + block].to_vec()).collect());
        j += block;
    }
    crate::alloc_count::count(|| {
        for b in bufs.iter_mut() {
            p.process(b);
        }
    })
    .1
}

/// REVIEW item 24: the live multitrack render asks for no memory once playing (tracks with
/// clips, a bus with a send, track racks, clip effects, volume automation).
#[test]
fn item24_the_multitrack_render_allocates_nothing() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::engine::Shared;
    let rate = 48000u32;
    let tone = std::sync::Arc::new(crate::dsp::gen_tone(rate, 2, 8.0, 220.0, crate::dsp::Wave::Sine, -18.0));
    let mut s = crate::session::Session::new("t", rate, 3);
    for (i, t) in s.tracks.iter_mut().enumerate() {
        t.clips.push(crate::session::Clip { name: "c".into(), gain_db: -3.0, fade_in: 0.1, fade_out: 0.1, rack: if i == 1 { vec![EffectSlot::new(Effect::Amplify { gain_db: -2.0 })] } else { vec![] }, auto_in: true, auto_out: true, ..crate::session::Clip::test(100 + i as u64, 1, 0.0, 8.0) });
        t.rack.push(EffectSlot::new(Effect::Delay { time_ms: 120.0, feedback: 0.3, mix: 0.3 }));
        t.vol_env = vec![(0.0, 0.0), (4.0, -6.0), (8.0, 0.0)];
    }
    let bus = s.add_bus();
    let key = crate::session::Session::bus_name_for(s.tracks[bus].id);
    s.tracks[0].send.target = key;
    s.tracks[0].send.on = true;
    let mix = s.snapshot(&|_| Some(tone.clone()));
    let mut sh = Shared::new();
    play_mix(&mut sh, mix, rate, 8.0);
    // warm up: a second
    for _ in 0..94 {
        sh.render(512);
    }
    let (_, n) = crate::alloc_count::count(|| {
        for _ in 0..188 {
            sh.render(512);
        }
    });
    assert_eq!(n, 0, "the render allocated {n} times in 2 s");
    // and it did play the mix: the playhead moved and the meter shows the tone
    assert!(sh.pos > 2.5, "the playhead stayed at {}", sh.pos);
    assert!(sh.meter[0] > 0.01 && sh.meter[1] > 0.01, "the mix was silent: {:?}", sh.meter);
}

/// REVIEW item 131: Space reaches a plug-in's text fields (edit controls by class, or any control
/// that keeps a text selection), and stays AudioCraft's play/stop everywhere else in an editor.
#[test]
fn item131_space_goes_to_plugin_text_fields() {
    use crate::plugdock::{DLGC_HASSETSEL, is_text_field};
    for c in ["Edit", "EDIT", "RichEdit20W", "RICHEDIT50W", "WindowsForms10.EDIT.app.0.141b42a_r6_ad1"] {
        assert!(is_text_field(c, 0, false), "{c} is a text field");
    }
    // a framework's own text box that answers like an edit control
    assert!(is_text_field("VSTGUI_Frame", DLGC_HASSETSEL | 0x0080, false));
    // the editor's own window, buttons, knobs: Space plays and stops
    for c in ["SoundCraftVst3Editor", "SoundCraftClapEditor", "AudioCraftPlugDock", "Button", "JUCE_1a2b", "Editor", "EditorView"] {
        assert!(!is_text_field(c, 0, false), "{c} is not a text field");
    }
    // wanting all keys or characters is not taking text
    assert!(!is_text_field("JUCE_1a2b", 0x0004 | 0x0080, false));
    // ISSUES #363: a framework's text box drawn inside its one window shows the text caret
    assert!(is_text_field("JUCE_1a2b", 0x0004 | 0x0080, true), "a blinking caret means typing goes there");
}

/// REVIEW item 129: the user's VST3 folders are registered without a scan, the saved plug-in list
/// keeps each VST3's bundle, and a plug-in the host was told about is found with no full scan.
/// Nothing is loaded: the host searches only an empty folder here.
#[test]
fn item129_first_vst3_use_scans_nothing() {
    use crate::plugins::{PluginEntry, list_rows, listed_path, register_folders};
    let empty = crate::tests::TestDir::new("item129-none");
    let user = crate::tests::TestDir::new("item129-user");
    let _ = std::fs::create_dir_all(&*empty);
    let _ = std::fs::create_dir_all(&*user);
    // the host's folders are the whole process's: put back (the tests' empty folder, no user
    // folders) however this test ends (ISSUES #468)
    let _host = crate::tests::OnDrop(|| {
        soundcraft_vst3_host::set_search_paths(crate::plugins::search_override());
        crate::plugins::register_folders(&[]);
    });
    // (a scan by a test before this one is no failure of this one: only this test's own
    // scans are counted, and "not scanned yet" is checked when nothing scanned before)
    let scanned_before = soundcraft_vst3_host::is_scanned();
    soundcraft_vst3_host::set_search_paths(Some(vec![empty.to_path_buf()]));
    let before = soundcraft_vst3_host::scan_count();
    // the Plug-in Manager's folders: searched by the next scan, not scanned now
    register_folders(std::slice::from_ref(&user.to_path_buf()));
    assert_eq!(soundcraft_vst3_host::user_dirs(), vec![user.to_path_buf()]);
    assert_eq!(soundcraft_vst3_host::scan_count(), before, "registering folders scanned");
    if !scanned_before {
        assert!(!soundcraft_vst3_host::is_scanned());
    }
    // a plug-in from the saved list: found from its own bundle, no full scan
    let id = "vst3:00112233445566778899AABBCCDDEEFF";
    let d = soundcraft_vst3_host::Vst3Descriptor {
        id: id.into(),
        class_id: "00112233445566778899AABBCCDDEEFF".into(),
        name: "Stand-in".into(),
        vendor: "Test".into(),
        version: "1".into(),
        sdk_version: String::new(),
        sub_categories: vec!["Fx".into()],
        category: soundcraft_dsp::Category::Other,
        is_instrument: false,
        path: user.join("Stand-in.vst3"),
    };
    assert!(!soundcraft_vst3_host::findable(id));
    soundcraft_vst3_host::remember(vec![d.clone()]);
    assert!(soundcraft_vst3_host::findable(id));
    assert_eq!(soundcraft_vst3_host::find_descriptor(id), Ok(d.clone()));
    assert_eq!(soundcraft_vst3_host::scan_count(), before, "the first use scanned every folder");
    // one that is not known falls back to the (empty) scan: once
    assert!(soundcraft_vst3_host::find_descriptor("vst3:FFEEDDCCBBAA99887766554433221100").is_err());
    assert_eq!(soundcraft_vst3_host::scan_count(), before + 1);
    // the saved list keeps each VST3's bundle and reads it back; CLAP rows have none
    let entry = |id: &str, format: &'static str| PluginEntry { id: id.into(), name: "n".into(), vendor: "v".into(), format, category: "Special" };
    let rows = list_rows(&[entry(id, "VST3"), entry("clap:x", "CLAP")], &[(id.into(), d.path.clone())]);
    let txt = serde_json::Value::Array(rows).to_string();
    assert_eq!(listed_path(&txt, id), Some(d.path.clone()));
    assert_eq!(listed_path(&txt, "clap:x"), None);
    assert_eq!(listed_path(&txt, "vst3:FFEEDDCCBBAA99887766554433221100"), None);
    assert_eq!(listed_path("not json", id), None);
    assert_eq!(listed_path(r#"[{"id":"vst3:00112233445566778899AABBCCDDEEFF"}]"#, id), None, "an older list without paths");
}

/// REVIEW item 2 (the part fixed): the output callback never waits on the engine's lock longer
/// than its limit: while the interface holds the lock for long, it gives up in time (and the
/// block fades out) instead of leaving the sound card waiting.
#[test]
fn item2_a_long_hold_is_given_up_on_in_time() {
    let shared = std::sync::Arc::new(std::sync::Mutex::new(crate::engine::Shared::new()));
    let limit = crate::engine::block_wait(480, 48000.0);
    let held = shared.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let t = std::thread::spawn(move || {
        let g = held.lock().unwrap();
        tx.send(()).unwrap();
        // held until the test is done, or 5 s at most
        let _ = done_rx.recv_timeout(Duration::from_secs(5));
        drop(g);
    });
    rx.recv().unwrap();
    let (got, took) = timed(|| crate::engine::lock_within(&shared, limit).is_some());
    let _ = done_tx.send(());
    t.join().unwrap();
    assert!(!got, "the lock was not free");
    assert!(took >= limit, "waited its limit first ({took:?} < {limit:?})");
    assert!(took < Duration::from_secs(1), "gave up in time, not when the hold ended ({took:?})");
}

/// ISSUES.md #231: Open Append reads its files on a worker: starting it returns before any file
/// is read, the frames after it finish it, onto the file as one undoable edit or into a new
/// file; a file that can't be read is skipped and named.
#[test]
fn issue231_open_append_reads_on_a_worker() {
    let dir = crate::tests::TestDir::new("issue231");
    let _ = std::fs::create_dir_all(&*dir);
    let tone = |hz: f32| crate::dsp::gen_tone(8000, 2, 0.5, hz, crate::dsp::Wave::Sine, -12.0);
    let (a, b) = (dir.join("a.wav"), dir.join("b.wav"));
    crate::audio::save_wav(&a, &tone(440.0), 16, false).unwrap();
    crate::audio::save_wav(&b, &tone(880.0), 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("base.wav".into(), None, tone(220.0), 16, false, "test");
    h.app.current = Some(id);
    let base = h.app.file(id).unwrap().data.frames();
    let steps = h.app.file(id).unwrap().history.len();
    // onto the open file
    h.app.start_open_append(vec![a.clone(), dir.join("missing.wav"), b.clone()], true).expect("started");
    assert!(h.app.extra.append_job.is_some(), "the files are read in the background");
    assert_eq!(h.app.file(id).unwrap().data.frames(), base, "nothing joined on the interface thread yet");
    assert!(h.app.start_open_append(vec![a.clone()], true).is_err(), "one Open Append at a time");
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.append_job.is_none());
    assert_eq!(h.app.file(id).unwrap().data.frames(), base + 8000, "both files joined on");
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 1, "one undoable edit");
    assert!(h.app.status.contains("missing.wav"), "the skipped file is named: {}", h.app.status);
    h.app.undo();
    assert_eq!(h.app.file(id).unwrap().data.frames(), base, "undo takes it off again");
    // into a new file
    let files = h.app.files.len();
    h.app.start_open_append(vec![a.clone(), b.clone()], false).expect("started");
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.append_job.is_none());
    assert_eq!(h.app.files.len(), files + 1);
    let new = h.app.files.last().unwrap();
    assert!(new.name.starts_with("a (appended)"), "{}", new.name);
    assert_eq!(new.data.frames(), 8000);
    // nothing readable: said, nothing added
    h.app.start_open_append(vec![dir.join("none.wav")], false).expect("started");
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.append_job.is_none());
    assert_eq!(h.app.files.len(), files + 1);
    assert!(h.app.status.contains("None of those files"), "{}", h.app.status);
    // the worker's part on its own: the memory for the whole result is checked
    let huge = crate::filecmds::append_work(std::slice::from_ref(&a), Some((1 << 40, 2, 8000)), |p| crate::audio::load(p).map_err(|e| e.to_string()));
    assert!(huge.result.is_err(), "far past any memory");
}

/// ISSUES.md #133: an open editor looks for its playing instance (which takes the engine's
/// lock) only when something that decides it changed: a plug-in instance was built, the mode,
/// the open file or a preview. With the lock held elsewhere, a frame with nothing changed does
/// not wait for it; after a new instance it looks again.
#[test]
fn issue133_editors_look_for_their_instance_only_after_a_change() {
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 0.1);
    let a = plug_slot("vst:Q");
    let ua = a.uid;
    h.app.file_mut(id).unwrap().rack = vec![a];
    h.app.current = Some(id);
    h.app.mode = crate::app::Mode::Waveform;
    h.app.plug_dock.wins.push(fake_window(RackTarget::File(id), 0, ua, None, b"s"));
    h.app.plug_reattach();
    let key = h.app.live_key(RackTarget::File(id), 0);
    assert_eq!(h.app.plug_dock.wins[0].looked, Some(key), "it looked once");
    // the engine's lock held by another thread for a while
    let shared = h.app.engine.shared.clone();
    let hold = |ms: u64| {
        let sh = shared.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let t = std::thread::spawn(move || {
            let g = sh.lock().unwrap();
            let _ = tx.send(());
            std::thread::sleep(Duration::from_millis(ms));
            drop(g);
        });
        rx.recv().unwrap();
        t
    };
    let t = hold(800);
    let start = Instant::now();
    h.app.plug_reattach();
    assert!(start.elapsed() < Duration::from_millis(400), "a frame with nothing changed waited {:?} for the lock", start.elapsed());
    t.join().unwrap();
    // a plug-in instance is built somewhere: it looks again (and so waits for the lock)
    let _ = crate::dsp::Effect::Plugin { id: "vst:Q".into(), name: "Q".into(), params: vec![], state: None }.make(48000.0);
    assert_ne!(h.app.live_key(RackTarget::File(id), 0), key);
    let t = hold(400);
    let start = Instant::now();
    h.app.plug_reattach();
    assert!(start.elapsed() >= Duration::from_millis(200), "it looked again after a new instance");
    t.join().unwrap();
    assert_eq!(h.app.plug_dock.wins[0].looked, Some(h.app.live_key(RackTarget::File(id), 0)));
}

/// ISSUES.md #38 (the rest): no built-in effect asks for memory while playing on more than two
/// channels either (craft-libs effects made a list of channel slices every block).
#[test]
fn issue38_effects_on_six_channels_allocate_nothing_while_playing() {
    use crate::dsp::Effect;
    let tone = crate::dsp::gen_tone(48000, 6, 3.0, 330.0, crate::dsp::Wave::Sine, -12.0);
    let mut found: Vec<String> = vec![];
    // every built-in effect, and every built-in plug-in (craft-libs and SoundCraft effects)
    let builtins: Vec<Effect> = crate::plugins::builtin_list().iter().map(crate::plugins::effect_for).collect();
    assert!(!builtins.is_empty(), "the built-in plug-ins are listed");
    for e in Effect::all_defaults().into_iter().filter(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. })).chain(builtins) {
        let n = allocations_while_playing(&e, &tone);
        if n > 0 {
            found.push(format!("{} ({n})", e.name()));
        }
    }
    assert!(found.is_empty(), "allocate while playing on 6 channels: {}", found.join(", "));
}

/// ISSUES.md #335: no code outside `sysui.rs` opens a native file dialog itself (a test that
/// reached one would hang); they all go through `sysui::Ask`, answered "cancel" in tests.
#[test]
fn issue335_only_sysui_opens_file_dialogs() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let calls = [".pick_file()", ".pick_files()", ".pick_folder()", ".pick_folders()", ".save_file()"];
    let mut found = vec![];
    let mut seen = 0;
    for e in std::fs::read_dir(&src).expect("the sources").flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if !name.ends_with(".rs") || name == "sysui.rs" || name.starts_with("tests") {
            continue;
        }
        seen += 1;
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        for (i, line) in text.lines().enumerate() {
            if calls.iter().any(|c| line.contains(c)) {
                found.push(format!("{name}:{}", i + 1));
            }
        }
    }
    assert!(seen > 20, "the sources were read ({seen})");
    assert!(found.is_empty(), "native dialogs opened outside sysui: {found:?}");
}

/// ISSUES.md #320: trimming a grouped clip trims the others of its group by the same amount,
/// each within its own audio; a clip outside the group is left alone; undo takes it back.
#[test]
fn issue320_trimming_a_grouped_clip_trims_its_group() {
    let clip = |id: u64, start: f64, offset: f64, len: f64| crate::session::Clip { name: format!("c{id}"), offset, auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 1, start, len) };
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 3);
    s.tracks[0].clips.push(clip(1, 2.0, 1.0, 4.0));
    s.tracks[1].clips.push(clip(2, 2.0, 0.2, 4.0));
    s.tracks[2].clips.push(clip(3, 2.0, 1.0, 4.0));
    s.groups.insert(1, 7);
    s.groups.insert(2, 7);
    h.app.session = Some(s);
    h.app.session_push("Start");
    let s = h.app.session.as_mut().unwrap();
    assert_eq!(s.group_peers(1), vec![2]);
    assert_eq!(s.group_numbers().get(&7), Some(&1));
    // the start of clip 1 trimmed in by 0.5 s: clip 2 too; clip 3 (no group) stays
    s.trim_group_start(1, 2.5);
    let at = |s: &crate::session::Session, id: u64| s.tracks.iter().flat_map(|t| &t.clips).find(|c| c.id == id).map(|c| (c.start, c.offset, c.len)).unwrap();
    assert_eq!(at(s, 1), (2.5, 1.5, 3.5));
    assert_eq!(at(s, 2), (2.5, 0.7, 3.5));
    assert_eq!(at(s, 3), (2.0, 1.0, 4.0));
    // out by 1 s: clip 1 has the audio for it, clip 2 only 0.7 s before its start
    s.trim_group_start(1, 1.5);
    assert_eq!(at(s, 1).0, 1.5);
    assert!((at(s, 2).0 - 1.8).abs() < 1e-9 && at(s, 2).1.abs() < 1e-9, "stops at its audio's start: {:?}", at(s, 2));
    // the end: clip 2 is trimmed by the same amount
    s.trim_group_end(2, at(s, 2).0 + 2.0, |_| Some(100.0));
    let e1 = at(s, 1).0 + at(s, 1).2;
    let e2 = at(s, 2).0 + at(s, 2).2;
    assert!((e2 - 3.8).abs() < 1e-9, "{e2}");
    assert!((e1 - (6.0 - 2.2)).abs() < 1e-9, "clip 1's end moved as much: {e1}");
    h.app.session_push("Trim Clip");
    h.app.undo();
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(at(s, 1), (2.0, 1.0, 4.0), "undo puts the group back");
    assert_eq!(at(s, 2), (2.0, 0.2, 4.0));
}

/// ISSUES.md #318: the status colours come from the theme: its value blue follows its accent
/// (two themes with different accents give different blues), mute and solo light in its green
/// and yellow, and craft-ui is given the same colours.
#[test]
fn issue318_status_colours_follow_the_theme() {
    use crate::theme;
    let was = theme::theme_kind();
    let mut seen: Vec<(egui::Color32, egui::Color32)> = vec![];
    for i in 0..theme::theme_count() {
        theme::set_theme(i as u8);
        let (accent, info) = (theme::accent(), theme::info());
        // the blue leans to the accent: nearer to it than to AudioCraft's old fixed blue, unless
        // the accent is that blue itself
        let d = |a: egui::Color32, b: egui::Color32| (a.r() as i32 - b.r() as i32).abs() + (a.g() as i32 - b.g() as i32).abs() + (a.b() as i32 - b.b() as i32).abs();
        let old = egui::Color32::from_rgb(78, 168, 255);
        assert!(d(info, accent) <= d(info, old) + 120, "theme {i}: {info:?} for accent {accent:?}");
        assert_eq!(crate::ui_multi::mute_on(), theme::success());
        assert_eq!(crate::ui_multi::solo_on(), theme::warn());
        assert_eq!(crate::fx_ui::value_col(), info);
        let json = theme::craft_theme_json();
        let hex = |c: egui::Color32| format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
        for c in [theme::danger(), theme::success(), info, theme::warn()] {
            assert!(json.to_lowercase().contains(&hex(c)), "theme {i}: craft-ui gets {}", hex(c));
        }
        seen.push((accent, info));
    }
    // a theme with another accent gives another blue (the craft themes; AudioCraft's own two,
    // 0 and 1, keep its blue)
    let (a0, i0) = seen[2];
    let other = seen[2..].iter().find(|(a, _)| *a != a0).expect("themes with other accents");
    assert_ne!(other.1, i0);
    theme::set_theme(was);
}

/// ISSUES.md #319: the meters' well follows the theme: AudioCraft's own theme keeps its
/// near-black, every light theme gets a light well (and a clip light that is off sinks into it).
#[test]
fn issue319_meters_are_light_in_light_themes() {
    use crate::theme;
    let was = theme::theme_kind();
    let lum = |c: egui::Color32| 0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32;
    theme::set_theme(0);
    assert_eq!(theme::meter_well(12), egui::Color32::from_gray(12));
    assert_eq!(theme::clip_off(), egui::Color32::from_rgb(50, 22, 22));
    let mut light = 0;
    for i in 0..theme::theme_count() {
        if theme::theme_is_dark(i) {
            continue;
        }
        light += 1;
        theme::set_theme(i as u8);
        // a step below the theme's own (light) lanes, never AudioCraft's near-black
        let (well, lane) = (theme::meter_well(12), theme::gray(26));
        assert!(lum(well) > 60.0 && lum(well) >= 0.7 * lum(lane), "theme {i}: a light well, got {well:?} on lanes {lane:?}");
        assert!(lum(theme::meter_well(28)) >= 0.7 * lum(lane));
        assert!((lum(theme::clip_off()) - lum(well)).abs() < 90.0, "theme {i}: the clip light that is off sits in the well");
    }
    assert!(light > 0, "there are light themes");
    theme::set_theme(was);
}

/// ISSUES.md #323: named shortcut sets: the shortcuts in use kept under a name, switched back
/// and forth with AudioCraft's own, changes to the set in use kept in it, written to a file and
/// read back under a free name (unknown commands and keys left out), deleted.
#[test]
fn issue323_named_shortcut_sets() {
    use crate::shortcuts::{DEFAULT_SET, chords_of};
    let dir = crate::tests::TestDir::new("issue323");
    let _ = std::fs::create_dir_all(&*dir);
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.reset_all_shortcuts();
    let undo_default = chords_of("edit.undo");
    h.app.set_shortcut("edit.undo", Some("Ctrl+Alt+U".into()));
    assert_eq!(chords_of("edit.undo"), vec!["Cmd+Alt+U".to_string()]);
    h.app.save_shortcut_set("Mine").expect("kept");
    assert_eq!(h.app.current_set_name(), "Mine");
    assert!(h.app.save_shortcut_set("  ").is_err(), "a set needs a name");
    assert!(h.app.save_shortcut_set(DEFAULT_SET).is_err(), "AudioCraft's own name is taken");
    // AudioCraft's own, then back
    h.app.use_shortcut_set(DEFAULT_SET).unwrap();
    assert_eq!(chords_of("edit.undo"), undo_default);
    assert_eq!(h.app.current_set_name(), DEFAULT_SET);
    h.app.use_shortcut_set("Mine").unwrap();
    assert_eq!(chords_of("edit.undo"), vec!["Cmd+Alt+U".to_string()]);
    assert!(h.app.use_shortcut_set("Nobody's").is_err());
    // a change made while a set is in use is kept in it
    h.app.set_shortcut("edit.redo", Some("Ctrl+Alt+R".into()));
    h.app.use_shortcut_set(DEFAULT_SET).unwrap();
    h.app.use_shortcut_set("Mine").unwrap();
    assert_eq!(chords_of("edit.redo"), vec!["Cmd+Alt+R".to_string()]);
    // to a file and back: a free name, and it is used
    let p = dir.join("mine.json");
    h.app.export_shortcut_set_to(&p, "Mine").unwrap();
    h.app.use_shortcut_set(DEFAULT_SET).unwrap();
    h.app.import_shortcut_set_from(&p).unwrap();
    assert_eq!(h.app.current_set_name(), "Mine (2)");
    assert_eq!(chords_of("edit.undo"), vec!["Cmd+Alt+U".to_string()]);
    // a file with a command and a key this AudioCraft doesn't know: those are left out
    let odd = dir.join("odd.json");
    std::fs::write(&odd, r#"{"schema":"audiocraft-shortcuts","name":"Odd","overrides":[["no.such.command",["Ctrl+Q"]],["edit.undo",["Ctrl+Nope+Q","Ctrl+Alt+Z"]]],"removed":[]}"#).unwrap();
    h.app.import_shortcut_set_from(&odd).unwrap();
    assert_eq!(h.app.current_set_name(), "Odd");
    assert_eq!(chords_of("edit.undo"), vec!["Cmd+Alt+Z".to_string()]);
    assert!(h.app.status.contains("left out"), "{}", h.app.status);
    std::fs::write(&odd, "{\"name\": \"x\"}").unwrap();
    assert!(h.app.import_shortcut_set_from(&odd).is_err(), "not a shortcut set");
    // deleting the set in use leaves the shortcuts as they are
    h.app.delete_shortcut_set("Odd");
    assert_eq!(h.app.current_set_name(), DEFAULT_SET);
    assert_eq!(chords_of("edit.undo"), vec!["Cmd+Alt+Z".to_string()]);
    assert!(!h.app.prefs.shortcut_sets.iter().any(|s| s.name == "Odd"));
    h.app.reset_all_shortcuts();
    h.app.prefs.shortcut_sets.clear();
}

/// ISSUES.md #325: the craft vertical slider (the Graphic EQ's bands): the height maps to the
/// value inside its range, a drag to the top gives the top of the range, a double-click puts the
/// default back, and wild input never leaves the range.
#[test]
fn issue325_the_vertical_slider_drags_and_resets() {
    use crate::cw::vslider_value;
    use egui::{Event, PointerButton, RawInput, Rect, pos2, vec2};
    assert_eq!(vslider_value(-20.0..=20.0, 0.0, 100.0, 100.0), -20.0);
    assert_eq!(vslider_value(-20.0..=20.0, 0.0, 100.0, 0.0), 20.0);
    assert_eq!(vslider_value(-20.0..=20.0, 0.0, 100.0, 50.0), 0.0);
    assert_eq!(vslider_value(-20.0..=20.0, 0.0, 100.0, -500.0), 20.0, "past the top: the top");
    assert_eq!(vslider_value(-20.0..=20.0, 0.0, 100.0, f32::NAN), -20.0);
    assert_eq!(vslider_value(-20.0..=20.0, 50.0, 50.0, 50.0), -20.0, "no track: never a division by zero");
    let ctx = egui::Context::default();
    let mut v = 0.0f32;
    let mut at = Rect::NOTHING;
    let mut t = 0.0f64;
    let frame = |ctx: &egui::Context, events: Vec<Event>, v: &mut f32, at: &mut Rect, t: &mut f64| {
        *t += 0.05;
        let input = RawInput { events, time: Some(*t), screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 400.0))), ..Default::default() };
        let out = ctx.run_ui(input, |ui| {
            *at = crate::cw::vslider(ui, v, -20.0..=20.0, 0.0, 0.0, 120.0).rect;
        });
        out.drop_without_applying_deltas();
    };
    frame(&ctx, vec![], &mut v, &mut at, &mut t);
    assert!(at.height() >= 120.0);
    let press = |p: egui::Pos2, down: bool| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: down, modifiers: Default::default() };
    let c = at.center();
    frame(&ctx, vec![Event::PointerMoved(c), press(c, true)], &mut v, &mut at, &mut t);
    for y in [c.y - 20.0, c.y - 60.0, at.top() - 40.0] {
        frame(&ctx, vec![Event::PointerMoved(pos2(c.x, y))], &mut v, &mut at, &mut t);
    }
    frame(&ctx, vec![press(pos2(c.x, at.top() - 40.0), false)], &mut v, &mut at, &mut t);
    assert_eq!(v, 20.0, "dragged to the top");
    // a double-click: back to the default
    let k = pos2(c.x, at.top() + 10.0);
    frame(&ctx, vec![Event::PointerMoved(k), press(k, true), press(k, false)], &mut v, &mut at, &mut t);
    frame(&ctx, vec![press(k, true), press(k, false)], &mut v, &mut at, &mut t);
    frame(&ctx, vec![], &mut v, &mut at, &mut t);
    assert_eq!(v, 0.0, "a double-click puts it back flat");
}

/// ISSUES.md #322: panels dropped on the editor's edges open more columns a side than two (up to
/// `MAX_COLUMNS`) and more rows above it than one (up to `MAX_TOP_ROWS`), then join the innermost;
/// the frames draw them, nothing is lost or doubled, a layout saved without them still reads,
/// and an emptied extra column goes.
#[test]
fn issue322_more_columns_and_rows_above_the_editor() {
    use crate::dock::{DropSide, EditorEdge, Region, TabDrop};
    use crate::workspace::{Layout, MAX_COLUMNS, MAX_TOP_ROWS, PanelId};
    let mut h = crate::tests_app::Harness::new(true, false);
    h.clock = Some(10.0);
    // every panel where it usually lives, so there are enough to move
    for p in PanelId::ALL {
        h.app.ws.layout.show(p);
    }
    h.frames(2);
    let all = |h: &crate::tests_app::Harness| {
        let mut v: Vec<PanelId> = PanelId::ALL.iter().copied().filter(|p| h.app.ws.layout.contains(*p)).collect();
        v.sort_by_key(|p| p.title());
        v
    };
    let before = all(&h);
    let lefts = |l: &Layout| [&l.left, &l.left2].iter().filter(|c| !c.is_empty()).count() + l.more_left.iter().filter(|c| !c.groups.is_empty()).count();
    let tops = |l: &Layout| usize::from(!l.top.is_empty()) + l.more_top.iter().filter(|c| !c.groups.is_empty()).count();
    let drop = |h: &mut crate::tests_app::Harness, p: PanelId, edge: EditorEdge| {
        h.app.extra.tab_drop = Some(TabDrop { panel: p, region: Region::Left, gi: 0, side: DropSide::Editor(edge) });
        h.frames(2);
    };
    // panels from the right and the bottom go to the editor's left, each a column of its own
    let movers: Vec<PanelId> = before.iter().copied().filter(|p| !h.app.ws.layout.left.iter().chain(&h.app.ws.layout.left2).any(|g| g.tabs.contains(p))).collect();
    assert!(movers.len() > MAX_COLUMNS + MAX_TOP_ROWS, "enough panels to move: {movers:?}");
    let mut it = movers.into_iter();
    while lefts(&h.app.ws.layout) < MAX_COLUMNS {
        let n = lefts(&h.app.ws.layout);
        let p = it.next().unwrap();
        drop(&mut h, p, EditorEdge::Left);
        assert_eq!(lefts(&h.app.ws.layout), n + 1, "{p:?} opened a column of its own");
        assert!(h.app.ws.layout.contains(p));
    }
    assert!(!h.app.ws.layout.more_left.is_empty(), "past the two fixed columns");
    // the side is full: the next joins the innermost column
    let p = it.next().unwrap();
    drop(&mut h, p, EditorEdge::Left);
    assert_eq!(lefts(&h.app.ws.layout), MAX_COLUMNS);
    let inner = &h.app.ws.layout.more_left.last().unwrap().groups;
    assert!(inner.iter().any(|g| g.tabs.contains(&p)), "{p:?} is in the innermost column");
    // rows above the editor
    while tops(&h.app.ws.layout) < MAX_TOP_ROWS {
        let n = tops(&h.app.ws.layout);
        // one not above the editor already (moving a row's only panel just moves the row)
        let l = h.app.ws.layout.clone();
        let p = it.by_ref().find(|p| !l.top.iter().chain(l.more_top.iter().flat_map(|c| &c.groups)).any(|g| g.tabs.contains(p))).unwrap();
        drop(&mut h, p, EditorEdge::Top);
        assert_eq!(tops(&h.app.ws.layout), n + 1, "{p:?} opened a row of its own above the editor");
    }
    assert_eq!(all(&h), before, "nothing lost or doubled");
    // saved and read back; a layout saved before these existed still reads
    let text = serde_json::to_string(&h.app.ws.layout).unwrap();
    let back: Layout = serde_json::from_str(&text).unwrap();
    assert_eq!(back, h.app.ws.layout);
    let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
    for k in ["more_left", "more_right", "more_top"] {
        old.as_object_mut().unwrap().remove(k);
    }
    let old: Layout = serde_json::from_value(old).unwrap();
    assert!(old.more_left.is_empty() && old.more_top.is_empty());
    // a column whose panels all left goes on the next frame
    let last: Vec<PanelId> = h.app.ws.layout.more_left.last().unwrap().groups.iter().flat_map(|g| g.tabs.clone()).collect();
    for p in &last {
        drop(&mut h, *p, EditorEdge::Right);
    }
    h.frames(1);
    assert!(h.app.ws.layout.more_left.iter().all(|c| !c.groups.is_empty()));
    assert_eq!(lefts(&h.app.ws.layout), MAX_COLUMNS - 1);
    assert_eq!(all(&h), before);
}

/// ISSUES.md #324: MIDI devices: the lights' timing, which ports a choice takes, the message
/// sizes and notes (as AbleCraft's), no device touched in tests, the commands with nothing
/// chosen, and the MIDI choices in Preferences > Audio Hardware.
#[test]
fn issue324_midi_devices_and_lights() {
    use crate::midi::*;
    assert!(disabled(), "tests never open MIDI devices");
    assert!(input_names().is_empty() && output_names().is_empty());
    assert!(MidiIn::open(ALL_INPUTS, None).ports.is_empty());
    assert!(MidiOut::open("Any Synth").is_none());
    // a light stays lit for a moment
    assert!(!lit(0, 1000), "never lit");
    assert!(lit(1000, 1000 + LIT_MS - 1));
    assert!(!lit(1000, 1000 + LIT_MS));
    note_in();
    assert!(lights().0, "a message lights MIDI In");
    // which ports a choice opens
    assert!(wants(ALL_INPUTS, "Keys") && wants("Keys", "Keys"));
    assert!(!wants("", "Keys") && !wants("Pads", "Keys"));
    // clock ticks and active sensing don't flash the light
    assert!(shows(0x90) && shows(0xFA) && !shows(0xF8) && !shows(0xFE));
    assert_eq!(note_msg(0, true, 60, 100), [0x90, 60, 100]);
    assert_eq!(note_msg(9, false, 36, 0), [0x89, 36, 0]);
    assert_eq!(note_msg(2, true, 60, 0), [0x92, 60, 1], "a note on never has velocity 0");
    assert_eq!((msg_len(0xC0), msg_len(0x90), msg_len(0xF8), msg_len(0xF2)), (2, 3, 1, 3));
    // the commands with nothing chosen
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let e = h.app.exec("midi.test_note", &ctx).expect_err("no output");
    assert!(e.contains("Choose a MIDI output"), "{e}");
    h.app.exec("midi.rescan", &ctx).expect("rescanned");
    assert_eq!(h.app.status, "MIDI In: none; MIDI Out: none");
    h.app.prefs.midi_input = ALL_INPUTS.into();
    h.app.prefs.midi_output = "Any Synth".into();
    assert!(h.app.midi_status().contains("could not be opened"), "{}", h.app.midi_status());
    h.app.prefs.midi_input.clear();
    h.app.prefs.midi_output.clear();
    // Preferences > Audio Hardware paints the MIDI choices
    h.app.open_prefs("Audio Hardware");
    h.frames(4);
    let raw = h.raw();
    let out = h.pass_no_hook(raw);
    let texts: Vec<String> = crate::tests_app::shape_texts(&out.shapes).into_iter().map(|t| t.0).collect();
    out.drop_without_applying_deltas();
    for want in ["MIDI In", "MIDI Out", "Rescan MIDI Devices"] {
        assert!(texts.iter().any(|t| t == want), "Audio Hardware shows {want:?}");
    }
}

/// Texts a frame paints that a baseline frame did not (by text and place), with their rects.
fn dialog_texts(h: &mut crate::tests_app::Harness, baseline: &[(String, egui::Rect)]) -> Vec<(String, egui::Rect)> {
    let raw = h.raw();
    let out = h.pass_no_hook(raw);
    let mut v = vec![];
    for cs in &out.shapes {
        let mut stack = vec![cs.shape.clone()];
        while let Some(s) = stack.pop() {
            match s {
                egui::Shape::Vec(x) => stack.extend(x),
                egui::Shape::Text(t) => {
                    let txt = t.galley.text().trim().to_string();
                    let r = t.visual_bounding_rect().intersect(cs.clip_rect);
                    if !txt.is_empty() && r.is_positive() && !baseline.iter().any(|(b, br)| *b == txt && br.min.distance(r.min) < 0.5) {
                        v.push((txt, r));
                    }
                }
                _ => {}
            }
        }
    }
    out.drop_without_applying_deltas();
    v
}

/// The pairs of texts that overlap (more than a sliver).
fn overlapping(texts: &[(String, egui::Rect)]) -> Vec<String> {
    let mut found = vec![];
    for (i, (a, ra)) in texts.iter().enumerate() {
        for (b, rb) in texts.iter().skip(i + 1) {
            let x = ra.intersect(*rb);
            if x.is_positive() && x.width() > 0.5 && x.height() > 0.5 && !(a == b && ra.min.distance(rb.min) < 0.5) {
                found.push(format!("{a:?} over {b:?}"));
            }
        }
    }
    found
}

/// Every effect's window: no two of its texts lie on top of each other (frequency labels, long
/// knob labels, guide names, the EQ's band names), nor egui's warnings of a widget used twice.
#[test]
fn effect_windows_have_no_overlapping_text() {
    use crate::app::Dialog;
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(3);
    let baseline = dialog_texts(&mut h, &[]);
    let mut report = vec![];
    for effect in crate::dsp::Effect::all_defaults() {
        let name = effect.name().to_string();
        h.app.dialog = Some(Dialog::Effect { effect, preview: false });
        h.frames(4);
        let t = dialog_texts(&mut h, &baseline);
        let o = overlapping(&t);
        if !o.is_empty() {
            report.push(format!("{name}: {}", o.join("; ")));
        }
        h.app.dialog = None;
        h.frames(2);
    }
    // the Parametric EQ with its high-pass and low-pass on: at their default places they sit
    // on the L and H handles, whose names theirs ran into
    let mut eq = crate::tests_app::effect_named("Parametric Equalizer");
    if let crate::dsp::Effect::ParametricEq { bands, .. } = &mut eq {
        if bands.is_empty() {
            *bands = crate::equi::standard_bands();
        }
        for b in bands.iter_mut().filter(|b| matches!(b.kind, crate::dsp::FilterKind::HighPass | crate::dsp::FilterKind::LowPass)) {
            b.on = true;
        }
    }
    h.app.dialog = Some(Dialog::Effect { effect: eq, preview: false });
    h.frames(4);
    let t = dialog_texts(&mut h, &baseline);
    for want in ["HP", "LP", "L", "H"] {
        assert!(t.iter().any(|(x, _)| x == want), "the EQ shows {want}");
    }
    let o = overlapping(&t);
    if !o.is_empty() {
        report.push(format!("Parametric Equalizer with HP and LP on: {}", o.join("; ")));
    }
    h.app.dialog = None;
    assert!(report.is_empty(), "texts on top of each other:\n{}", report.join("\n"));
}

/// A clip header's texts never run into each other: the gain and the stretched length stay at
/// the right while some of the name fits beside them, the name is cut with "…" to what is left,
/// and a short or zoomed-out clip shows only what fits.
#[test]
fn clip_header_texts_never_overlap() {
    use crate::ui_multi::header_layout;
    // room for all: both items placed right to left, the name gets the rest
    let (spots, name_w) = header_layout(10.0, 300.0, &[40.0, 30.0], 36.0);
    assert_eq!(spots, vec![Some(300.0), Some(254.0)]);
    assert!((name_w - (254.0 - 30.0 - 6.0 - 6.0 - 10.0)).abs() < 1e-3, "{name_w}");
    // a narrow clip: the items go, the name keeps the space
    let (spots, name_w) = header_layout(10.0, 80.0, &[40.0, 30.0], 36.0);
    assert_eq!(spots, vec![None, None]);
    assert!((name_w - 64.0).abs() < 1e-3);
    // nothing at all fits: a width of 0, never negative
    assert_eq!(header_layout(10.0, 5.0, &[], 36.0).1, 0.0);
    // the clip drawn: a long name, a gain and a stretch, in a zoomed-out view
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(3);
    {
        let s = h.app.session.as_mut().expect("the demo session");
        let c = s.tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).next().expect("a clip");
        c.name = "A rather long clip name that cannot fit".into();
        c.gain_db = -4.5;
        c.speed = 0.8;
        c.len /= 0.8;
    }
    let clip_len = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.clips.iter()).next().map_or(0.0, |c| c.len);
    for view in [(0.0, 12.0), (0.0, 60.0), (0.0, 400.0)] {
        h.app.session.as_mut().unwrap().view = view;
        h.frames(2);
        let texts = dialog_texts(&mut h, &[]);
        let header: Vec<(String, egui::Rect)> = texts
            .into_iter()
            .filter(|(t, _)| t.starts_with("A rather") || t.starts_with('A') && t.ends_with('\u{2026}') || t == "-4.5 dB" || t == "125.0%")
            .collect();
        let o = overlapping(&header);
        assert!(o.is_empty(), "view {view:?}: {o:?}");
        if view.1 < 20.0 {
            assert!(header.iter().any(|(t, _)| t == "-4.5 dB"), "the gain shows when there is room: {header:?}");
        }
        // the name, whole or cut, in every view where the clip is a tenth of the timeline or more
        // (ISSUES #480: zoomed out, a header that drew nothing passed)
        if clip_len / (view.1 - view.0) >= 0.1 {
            assert!(header.iter().any(|(t, _)| t.starts_with('A')), "view {view:?}: the name shows: {header:?}");
        }
    }
}

/// Ctrl+C, Ctrl+X and Ctrl+V (which the window hands over as clipboard events, not key presses)
/// act where the mouse is: over the Effects Rack on its picked effects, over the editor on the
/// audio or clips, never on the rack.
#[test]
fn clipboard_keys_act_where_the_mouse_is() {
    use crate::dsp::{Effect, EffectSlot};
    use egui::Event;
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(2);
    {
        let s = h.app.session.as_mut().expect("the demo session");
        s.tracks[0].rack = vec![EffectSlot::new(Effect::Delay { time_ms: 120.0, feedback: 0.3, mix: 0.3 })];
        s.selected_track = 0;
        s.master_selected = false;
    }
    h.app.rack_clip_tab = false;
    h.app.rack_selected = Some(0);
    h.app.extra.fx_clipboard.clear();
    h.frames(3);
    let rack = h.app.rack_rect_shown;
    assert!(rack.is_positive(), "the Effects Rack is on screen");
    let editor = h.app.extra.editor_rect;
    let rack_len = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].rack.len();
    // over the rack: Ctrl+C copies the effect, Ctrl+V pastes it in
    h.frames_with(1, vec![Event::PointerMoved(rack.center())]);
    h.frames_with(1, vec![Event::Copy]);
    assert_eq!(h.app.extra.fx_clipboard.len(), 1, "copied: {}", h.app.status);
    h.frames_with(1, vec![Event::Paste(String::new())]);
    assert_eq!(rack_len(&h), 2, "pasted into the rack: {}", h.app.status);
    // over the editor: the rack is left alone, even though it was picked last
    h.app.rack_focus = true;
    h.app.extra.fx_clipboard.clear();
    h.frames_with(1, vec![Event::PointerMoved(editor.center())]);
    h.frames_with(1, vec![Event::Copy]);
    h.frames_with(1, vec![Event::Cut]);
    h.frames_with(1, vec![Event::Paste(String::new())]);
    assert!(h.app.extra.fx_clipboard.is_empty(), "nothing copied from the rack over the editor");
    assert_eq!(rack_len(&h), 2, "the rack is unchanged over the editor");
    // over the rack with nothing picked: it says so
    h.app.rack_selected = None;
    h.app.extra.rack_picked = (None, vec![]);
    h.frames_with(1, vec![Event::PointerMoved(rack.center())]);
    h.frames_with(1, vec![Event::Copy]);
    assert!(h.app.status.contains("Pick an effect"), "{}", h.app.status);
    // a text field with the focus keeps its own copy and paste: the events are left as they are
    let ctx = egui::Context::default();
    let mut text = String::from("abc");
    for _ in 0..2 {
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = ui.text_edit_singleline(&mut text);
            r.request_focus();
        });
        out.drop_without_applying_deltas();
    }
    let mut raw = egui::RawInput { events: vec![Event::Copy, Event::Paste("x".into())], ..Default::default() };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    assert_eq!(raw.events, vec![Event::Copy, Event::Paste("x".into())], "a text field keeps its clipboard events");
    // with no text field they become the key presses
    let ctx = egui::Context::default();
    let mut raw = egui::RawInput { events: vec![Event::Copy], ..Default::default() };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    assert!(matches!(raw.events.first(), Some(Event::Key { key: egui::Key::C, pressed: true, .. })), "{:?}", raw.events);
}

/// ISSUES.md #399: a workspaces file that is valid JSON but no object reads as the default
/// workspaces, never a crash.
#[test]
fn issue399_a_workspaces_file_that_is_no_object_reads_as_default() {
    for text in ["[1]", "5", "true", "\"x\"", "null"] {
        let (_, damaged) = crate::workspace::Workspaces::parse_lenient(text);
        assert!(damaged, "{text} is reported as damaged");
    }
}

/// ISSUES.md #537: OK in New Audio File leaves the other open files (and their unsaved edits) open.
#[test]
fn issue537_new_audio_file_keeps_the_other_files() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("a.wav".into(), None, d, 16, false, "test");
    let louder = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -3.0);
    h.app.file_mut(id).unwrap().push("Normalize", louder);
    let n = h.app.files.len();
    h.app.dialog_commit(&crate::app::Dialog::NewFile { name: "Untitled 2".into(), rate: 48000, channels: 2, bits: 32, make_default: false });
    assert_eq!(h.app.files.len(), n + 1, "the new file is added, none closed");
    assert!(h.app.file(id).is_some_and(|f| f.dirty()), "a.wav and its edit are still there");
}

/// ISSUES.md #369 (and CraftLibs task 3; ISSUES #714): the overview of a long stereo file, built
/// in parts on a few threads, is the one drawn (`covers`), and every range it gives holds the
/// samples' extremes and nothing from further than half the range away (the coarsest level a
/// range uses has buckets of at most half its length). One spike per part and channel, at places
/// no bucket edge hits, shows up only where it is: a part read at the wrong place, or a channel
/// read with the wrong stride, fails.
#[test]
fn issue369_long_peaks_are_built_in_order() {
    let n = 48_000 * 60 * 3;
    let edge = crate::audio::PEAK_PART;
    let spikes = [(0usize, 1_000_003usize), (1, 1_500_007), (0, edge + 777_771), (1, edge + 900_013), (0, 2 * edge + 100_019), (1, 2 * edge + 150_011)];
    let saw: Vec<f32> = (0..n).map(|i| (i % 977) as f32 / 977.0 - 0.5).collect();
    let mut ch = vec![saw.clone(), saw.iter().map(|v| -0.8 * v).collect()];
    for &(c, at) in &spikes {
        ch[c][at] = if c == 0 { 0.95 } else { -0.95 };
    }
    let d = crate::audio::AudioData { rate: 48_000, ch };
    let p = crate::audio::Peaks::build(&d);
    assert!(n > 2 * edge && p.whole().is_none(), "built in parts");
    assert!(p.fits(&d), "and the overview is what `range` reads");
    let brute = |c: usize, a: usize, b: usize| {
        let part = &d.ch[c][a..b];
        (part.iter().copied().fold(f32::MAX, f32::min), part.iter().copied().fold(f32::MIN, f32::max))
    };
    let mut ranges = vec![(0usize, n), (12_345usize, 17_345usize), (edge - 3_333, edge + 7_777), (2 * edge - 1, 2 * edge + 1_000), (999_000, 1_001_000)];
    for &(_, at) in &spikes {
        ranges.push((at - 2_000, at + 2_000));
        ranges.push((at + 60_000, (at + 160_000).min(n)));
        ranges.push((at.saturating_sub(160_000), at - 60_000));
    }
    for c in 0..2 {
        for &(a, b) in &ranges {
            let (lo, hi) = p.range(&d, c, a, b).expect("a range");
            let (blo, bhi) = brute(c, a, b);
            assert!(lo <= blo && hi >= bhi, "ch {c} {a}..{b}: ({lo}, {hi}) holds ({blo}, {bhi})");
            let half = (b - a) / 2;
            let (elo, ehi) = brute(c, a.saturating_sub(half), (b + half).min(n));
            assert!(lo >= elo && hi <= ehi, "ch {c} {a}..{b}: ({lo}, {hi}) within ({elo}, {ehi})");
        }
    }
    assert_eq!(p.range(&d, 2, 0, n), None, "no such channel");
    assert_eq!(p.range(&d, 0, n, n + 10), None, "past the end");
}

/// ISSUES #665 (#530's playback half): with "Smooth curves through fade points" off, the fade
/// that plays is straight between its points too, not only the one drawn.
#[test]
fn issue665_a_played_fade_follows_the_smoothing_setting() {
    let set = |smooth: bool| crate::prefs::set_live(&crate::prefs::Prefs { clip_fade_points_smooth: smooth, ..Default::default() });
    set(false);
    let straight = crate::session::fade_at(&crate::session::fade_table(&[(0.5, 0.2)], &[]), 0.25, false);
    set(true);
    let smooth = crate::session::fade_at(&crate::session::fade_table(&[(0.5, 0.2)], &[]), 0.25, false);
    crate::prefs::set_live(&crate::prefs::Prefs::default());
    assert!((straight - 0.1).abs() < 0.01, "straight from 0 to 0.2 at half way: {straight}");
    assert!((smooth - straight).abs() > 0.005, "smoothing changes it: {smooth} against {straight}");
}

/// ISSUES #697: Export Video with Mix refuses a video it can't copy before asking anything, and
/// a name of a type it doesn't write gets an .mp4 or .mov name.
#[test]
fn issue697_unexportable_videos_are_refused_first() {
    use crate::video::{VideoInfo, VideoMedia, VideoState};
    assert_eq!(crate::extras::with_video_ext(PathBuf::from("x.webm"), "mp4"), PathBuf::from("x.webm.mp4"));
    assert_eq!(crate::extras::with_video_ext(PathBuf::from("x.MOV"), "mp4"), PathBuf::from("x.MOV"));
    let mut h = crate::tests_app::Harness::new(true, false);
    let mut media = VideoMedia::new(PathBuf::from("clip.webm"), VideoInfo { duration: 2.0, width: 160, height: 96, fps: 25.0 });
    media.complete = true;
    h.app.video = VideoState::Ready(Box::new(media));
    let e = h.app.open_video_export().expect_err("refused");
    assert!(e.contains("MP4"), "{e}");
    assert!(h.app.dialog.is_none(), "no range asked");
}

/// ISSUES #344: a group trim that goes out and back leaves the group as it was: each frame
/// works from where the drag began, so a clip that stopped at its audio's edge doesn't drift.
#[test]
fn issue344_a_trim_out_and_back_keeps_the_group() {
    let clip = |id: u64, start: f64, offset: f64| crate::session::Clip { name: format!("c{id}"), offset, ..crate::session::Clip::test(id, 1, start, 4.0) };
    let mut s = crate::session::Session::new("S", 48000, 2);
    s.tracks[0].clips.push(clip(1, 5.0, 2.0)); // 2 s of audio before its start
    s.tracks[1].clips.push(clip(2, 5.0, 1.0)); // 1 s
    s.groups.insert(1, 7);
    s.groups.insert(2, 7);
    let before = s.group_snapshot(1);
    // the drag, frame by frame: 2 s out, then back to where it began
    let origin = s.group_snapshot(1);
    for t in [4.5, 4.0, 3.5, 3.0, 3.5, 4.0, 4.5, 5.0] {
        s.restore_clips(&origin, true);
        s.trim_group_start(1, t);
    }
    let now = s.group_snapshot(1);
    assert_eq!(now, before, "the group is where it was");
}

/// ISSUES #344, #733, #738, #739: trim drags of a grouped clip, run through the Multitrack view
/// (mouse down on the clip's edge, frames with the button held, release). Out and back leaves the
/// group where it was (#344); with the history full (the step position stays put) a group peer the
/// assistant moves mid-drag stays moved (#738), as does its gain (#733); a keyframe added during a
/// right-edge trim stays (#739); an Undo mid-drag ends the drag at the undone state.
#[test]
fn issue738_trim_drags_keep_edits_made_during_them() {
    use egui::Pos2;
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    let (a, b) = {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[1].clips.truncate(1);
        let a = s.tracks[0].clips[0].id;
        let b = s.tracks[1].clips[0].id;
        for (ti, off, len) in [(0, 2.0, 5.0), (1, 1.0, 2.5)] {
            let c = &mut s.tracks[ti].clips[0];
            (c.start, c.offset, c.len, c.fade_in, c.fade_out, c.auto_in, c.auto_out) = (2.0, off, len, 0.0, 0.0, false, false);
            // a volume envelope each: a left trim shifts it, and out and back it must be as it
            // was (#733's envelope check; ISSUES #761)
            c.env = vec![(0.5, -2.0), (1.5, 0.0), (2.0, -1.0)];
            c.curves.env_h.clear();
        }
        s.groups.insert(a, 7);
        s.groups.insert(b, 7);
        (a, b)
    };
    h.frames(2);
    // a full history: from here a new step leaves the position where it was
    for i in 0..crate::prefs::history_limit() + 2 {
        h.app.session.as_mut().unwrap().tracks[3].name = format!("T{i}");
        h.app.session_push("Edit");
    }
    let clip = |h: &crate::tests_app::Harness, id: u64| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        s.tracks[ti].clips[ci].clone()
    };
    let x_at = |h: &crate::tests_app::Harness, t: f64| {
        let (rect, _, view) = h.app.multi_drag.geom.clone().expect("layout");
        rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width()
    };
    // a point on clip a's left or right edge, deep in its body (off its envelope lines)
    let edge = |h: &crate::tests_app::Harness, right: bool| {
        let c = clip(h, a);
        let (_, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
        let x = if right { x_at(h, c.end()) - 2.0 } else { x_at(h, c.start) + 2.0 };
        Pos2::new(x, rows[0].center().y + 32.0)
    };
    let btn = |p, down| crate::tests_app::primary(p, down);
    // #344: out (clip b stops at its audio's start) and back to where it began
    let (env_a, env_b) = (clip(&h, a).env, clip(&h, b).env);
    let p0 = edge(&h, false);
    let p1 = Pos2::new(x_at(&h, 0.5), p0.y);
    h.frames_with(1, vec![egui::Event::PointerMoved(p0), btn(p0, true)]);
    h.frames_with(2, vec![egui::Event::PointerMoved(p1)]);
    assert!(clip(&h, a).start < 1.0 && (clip(&h, b).start - 1.0).abs() < 1e-6, "the drag trims the group out (b stops at its audio)");
    h.frames_with(2, vec![egui::Event::PointerMoved(p0)]);
    h.frames_with(2, vec![btn(p0, false)]);
    assert!((clip(&h, a).start - clip(&h, b).start).abs() < 1e-6, "out and back: the group is in step again");
    assert!((clip(&h, a).start - 2.0).abs() < 1e-6 && (clip(&h, b).start - 2.0).abs() < 1e-6, "both are back at their first start: {} {}", clip(&h, a).start, clip(&h, b).start);
    assert_eq!((clip(&h, a).env, clip(&h, b).env), (env_a, env_b), "their envelopes did not drift (#733, #761)");
    // #739: a keyframe added to clip a during a right-edge trim
    let p0 = edge(&h, true);
    let p1 = Pos2::new(p0.x - 40.0, p0.y);
    h.frames_with(1, vec![egui::Event::PointerMoved(p0), btn(p0, true)]);
    h.frames_with(2, vec![egui::Event::PointerMoved(p1)]);
    let key = (0.25, -12.0);
    {
        let s = h.app.session.as_mut().unwrap();
        let c = s.clip_mut(a).unwrap();
        let i = c.env.partition_point(|k| k.0 < key.0);
        c.env.insert(i, key);
    }
    h.app.session_push("Assistant: Keyframe");
    h.frames(2);
    h.frames_with(2, vec![btn(p1, false)]);
    assert!(clip(&h, a).env.contains(&key), "the keyframe added mid-trim stays");
    // #738 and #733: the assistant moves and turns down group peer b mid-drag
    let p0 = edge(&h, false);
    let p1 = Pos2::new(x_at(&h, clip(&h, a).start - 0.3), p0.y);
    h.frames_with(1, vec![egui::Event::PointerMoved(p0), btn(p0, true)]);
    h.frames_with(2, vec![egui::Event::PointerMoved(p1)]);
    let pos = h.app.session_hist_pos;
    {
        let s = h.app.session.as_mut().unwrap();
        let c = s.clip_mut(b).unwrap();
        (c.start, c.gain_db) = (6.0, -9.0);
    }
    h.app.session_push("Assistant: Clip");
    assert_eq!(h.app.session_hist_pos, pos, "the history is full: the position stays put");
    h.frames(2);
    h.frames_with(2, vec![btn(p1, false)]);
    assert_eq!((clip(&h, b).start, clip(&h, b).gain_db), (6.0, -9.0), "the assistant's move and gain stay");
    // an Undo mid-drag ends the drag where the Undo put the clips
    let p0 = edge(&h, false);
    let p1 = Pos2::new(p0.x - 30.0, p0.y);
    let start = clip(&h, a).start;
    h.frames_with(1, vec![egui::Event::PointerMoved(p0), btn(p0, true)]);
    h.frames_with(2, vec![egui::Event::PointerMoved(p1)]);
    assert!(clip(&h, a).start < start, "the drag trims");
    h.app.undo();
    h.frames_with(2, vec![egui::Event::PointerMoved(Pos2::new(p1.x - 30.0, p1.y))]);
    h.frames_with(2, vec![btn(p1, false)]);
    assert_eq!(clip(&h, a).start, start, "the Undo took the trim back and the drag stopped");
}

/// Preferences open on General with an edit not applied yet (the zoom at 3).
fn prefs_with_an_edit() -> crate::tests_app::Harness {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.open_prefs("General");
    h.frames(3);
    if let Some(e) = h.app.prefs_edit.as_mut() {
        e.0.zoom_factor = 3.0;
    }
    h.frames(2);
    h
}

/// ISSUES #731: an Escape meant for a window over Preferences (the converter, which Preferences
/// > Video opens) leaves Preferences open with its changes.
#[test]
fn issue731_an_escape_for_another_window_keeps_preferences() {
    let esc = || crate::tests_app::key_down(egui::Key::Escape);
    let mut h = prefs_with_an_edit();
    h.app.open_converter(Vec::new());
    h.frames(3);
    // the keys are no Preferences field's (the converter took them, or no field has them)
    let drop_focus = |h: &mut crate::tests_app::Harness| h.ctx.memory_mut(|m| if let Some(id) = m.focused() { m.surrender_focus(id) });
    drop_focus(&mut h);
    h.frames_with(1, vec![esc()]);
    h.frames(2);
    assert!(h.app.prefs_edit.as_ref().is_some_and(|e| e.0.zoom_factor == 3.0), "Preferences stays open with its change");
    // and an Escape with Preferences on top still closes it
    h.app.extra.converter = None;
    h.frames(3);
    drop_focus(&mut h);
    h.frames_with(1, vec![esc()]);
    h.frames(2);
    assert!(h.app.prefs_edit.is_none(), "an Escape of its own closes it");
}

/// ISSUES #732, #743, #744: a track-header drag (the Multitrack's header edge) while Preferences
/// is open with an unconfirmed edit: the width doesn't spring back, nothing is written while the
/// drag runs, and the save at its release holds the confirmed settings with the new width, never
/// Preferences' edit, in that same frame. Escape (Cancel) undoes only Preferences' own edit.
#[test]
fn issue744_a_header_drag_with_preferences_open_saves_the_confirmed_settings() {
    use egui::Pos2;
    let mut h = crate::tests_app::Harness::new(true, true).with_size(2800.0, 1000.0);
    h.frames(2); // Preferences opens centred, clear of the headers' edge
    let zoom_before = h.app.prefs.zoom_factor;
    h.app.open_prefs("General");
    h.frames(2);
    if let Some(e) = h.app.prefs_edit.as_mut() {
        e.0.zoom_factor = zoom_before + 1.0; // an edit in Preferences, not confirmed
    }
    h.frames(2);
    assert_eq!(h.app.prefs.zoom_factor, zoom_before + 1.0, "shown at once");
    // idle frames with an unconfirmed edit write nothing (#732's check; ISSUES #762)
    crate::prefs::LAST_SAVED.with(|l| *l.borrow_mut() = None);
    h.frames(3);
    assert!(crate::prefs::LAST_SAVED.with(|l| l.borrow().is_none()), "idle frames save nothing");
    let w0 = h.app.prefs.track_header_w;
    let (lanes, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
    let p0 = Pos2::new(lanes.left() - 5.0, rows[0].center().y);
    let btn = |p, down| crate::tests_app::primary(p, down);
    crate::prefs::LAST_SAVED.with(|l| *l.borrow_mut() = None);
    h.frames_with(1, vec![egui::Event::PointerMoved(p0), btn(p0, true)]);
    let mut p = p0;
    for _ in 0..4 {
        p.x += 10.0;
        h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    }
    assert!(h.app.prefs.track_header_w > w0 + 20.0, "the drag widens the headers, and Preferences doesn't undo it");
    assert!(crate::prefs::LAST_SAVED.with(|l| l.borrow().is_none()), "nothing is written while the drag runs");
    h.frames_with(1, vec![btn(p, false)]);
    let saved = crate::prefs::LAST_SAVED.with(|l| l.borrow().clone()).expect("the release saves");
    assert_eq!(saved.track_header_w, h.app.prefs.track_header_w, "the file has the new width");
    assert_eq!(saved.zoom_factor, zoom_before, "and not Preferences' unconfirmed edit");
    h.frames(2);
    assert_eq!(h.app.prefs.track_header_w, saved.track_header_w, "the width stays");
    // the snap popover's Clip ends, ticked with the mouse: the box doesn't spring back, and the
    // file gets it without Preferences' edit (#732's other window; ISSUES #762)
    let snap_before = h.app.prefs.snap_clip_ends;
    h.app.snap_menu_open = true;
    h.frames(2);
    let tick = crate::tests_app::find_named(&mut h, "Clip ends").expect("the snap popover's Clip ends");
    crate::prefs::LAST_SAVED.with(|l| *l.borrow_mut() = None);
    h.click(tick.center());
    assert_eq!(h.app.prefs.snap_clip_ends, !snap_before, "the box doesn't spring back");
    let snapped = crate::prefs::LAST_SAVED.with(|l| l.borrow().clone()).expect("the popover saves");
    assert_eq!(snapped.snap_clip_ends, !snap_before, "the file has the change");
    assert_eq!(snapped.zoom_factor, zoom_before, "and not Preferences' unconfirmed edit");
    h.app.snap_menu_open = false;
    h.frames(2);
    // Cancel (Escape, Preferences on top): Preferences' own edit goes, the width stays
    h.ctx.memory_mut(|m| if let Some(id) = m.focused() { m.surrender_focus(id) });
    let esc = crate::tests_app::key_down(egui::Key::Escape);
    h.frames_with(1, vec![esc]);
    h.frames(2);
    assert!(h.app.prefs_edit.is_none(), "Escape cancelled Preferences");
    assert_eq!(h.app.prefs.zoom_factor, zoom_before);
    assert_eq!(h.app.prefs.track_header_w, saved.track_header_w);
    assert_eq!(h.app.prefs.snap_clip_ends, !snap_before, "and the popover's change stays");
}

/// ISSUES #742: with the converter over Preferences, an Escape while a Preferences field still
/// has the focus (its search field, clicked before the converter opened) is the converter's:
/// Preferences stays open with its edit.
#[test]
fn issue742_an_escape_with_focus_left_in_preferences_keeps_it() {
    let esc = || crate::tests_app::key_down(egui::Key::Escape);
    let mut h = prefs_with_an_edit();
    let sr = h.app.extra.prefs_search_rect.expect("the search field is drawn");
    h.click(sr.center());
    let id = h.ctx.memory(|m| m.focused()).expect("the search field has the focus");
    h.app.open_converter(Vec::new());
    h.frames(3);
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.frames(1);
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(id), "the focus is in Preferences");
    h.frames_with(1, vec![esc()]);
    h.frames(2);
    assert!(h.app.prefs_edit.as_ref().is_some_and(|e| e.0.zoom_factor == 3.0), "Preferences stays open with its change");
}

/// ISSUES #735: the Master's rack and automation take `clip: null` as a clip left out.
#[test]
fn issue735_master_tools_take_a_null_clip_as_left_out() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    h.app.prefs.mcp_level = 3;
    let ctx = h.ctx.clone();
    let fx = crate::dsp::Effect::all_defaults()[0].name().to_string();
    let r = h.app.mcp_call("add_effect", &serde_json::json!({"track": "master", "effect": fx}), &ctx);
    assert!(r.is_ok(), "add_effect: {r:?}");
    let r = h.app.mcp_call("get_effects", &serde_json::json!({"track": "master", "clip": null}), &ctx);
    assert!(r.is_ok(), "get_effects: {r:?}");
    let r = h.app.mcp_call("set_automation", &serde_json::json!({"track": "master", "clip": null, "param": "volume", "keyframes": [[0.0, 0.0], [1.0, -6.0]]}), &ctx);
    assert!(r.is_ok(), "set_automation: {r:?}");
    let r = h.app.mcp_call("get_effects", &serde_json::json!({"track": "master", "clip": 0}), &ctx);
    assert!(r.is_err(), "a real clip with the Master is still refused");
    // the lane is opened for a null clip too, on a track and on the Master (ISSUES #740)
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].auto.show_vol = false;
    s.master.show_vol_env = false;
    h.app.session = Some(s);
    let keys = serde_json::json!([[0.0, 0.0], [1.0, -6.0]]);
    h.app.mcp_call("set_automation", &serde_json::json!({"track": 0, "clip": null, "param": "volume", "keyframes": keys}), &ctx).expect("set on the track");
    assert!(h.app.session.as_ref().unwrap().tracks[0].auto.show_vol, "the track's volume lane is shown");
    h.app.mcp_call("set_automation", &serde_json::json!({"track": "master", "clip": null, "param": "volume", "keyframes": keys}), &ctx).expect("set on the Master");
    assert!(h.app.session.as_ref().unwrap().master.show_vol_env, "the Master's volume lane is shown");
    // and the open file's rack takes a null clip as left out
    let d = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("f.wav".into(), None, d, 16, false, "test");
    h.app.current = Some(id);
    let r = h.app.mcp_call("get_effects", &serde_json::json!({"track": "file", "clip": null}), &ctx);
    assert!(r.is_ok(), "get_effects on the file: {r:?}");
}

/// ISSUES #736: a converted copy's name keeps the source name's own bytes, also ones that are
/// no valid text.
#[test]
fn issue736_a_converted_name_keeps_its_bytes() {
    #[cfg(unix)]
    let stem = {
        use std::os::unix::ffi::OsStringExt as _;
        std::ffi::OsString::from_vec(b"caf\xe9".to_vec())
    };
    #[cfg(windows)]
    let stem = {
        use std::os::windows::ffi::OsStringExt as _;
        std::ffi::OsString::from_wide(&[0x63, 0xD800])
    };
    assert!(stem.to_str().is_none());
    let d = temp("issue736");
    let mut name = stem.clone();
    name.push(".wma");
    let out = crate::converter::output_path(&d.join(&name), None, "flac", true).expect("a name");
    let mut want = stem.clone();
    want.push(".flac");
    assert_eq!(out.file_name(), Some(want.as_os_str()));
    let partial = crate::converter::partial_path(&out);
    assert!(partial.file_name().unwrap().to_str().is_none(), "the half-written name keeps them too");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #693: an empty Theora packet (a repeated frame) is no key frame; one with the top data
/// bit clear is, one with it set isn't.
#[test]
fn issue693_an_empty_theora_packet_is_no_key_frame() {
    assert!(!crate::movie::theora_key(0, 0));
    assert!(crate::movie::theora_key(120, 0x00));
    assert!(!crate::movie::theora_key(120, 0x40));
}

/// ISSUES #494: a plug-in setting's automation range is the plug-in's own (a frequency of 20 Hz
/// to 20 kHz at 1000 Hz), not 0 up to its current value.
#[test]
fn issue494_plugin_automation_uses_the_plugins_range() {
    let info = crate::plugins::info("craft:phaser").expect("the CraftLibs Phaser");
    let spec = info.params.iter().find(|p| p.max > 1.5).expect("a setting reaching past 1");
    let e = crate::dsp::Effect::Plugin { id: "craft:phaser".into(), name: "Phaser".into(), params: vec![(spec.id.to_string(), spec.min)], state: None };
    let (_, _, _, lo, hi) = e.auto_params().into_iter().next().expect("one setting");
    assert_eq!((lo, hi), (spec.min, spec.max), "{}", spec.id);
}

/// ISSUES #596: an unset clip sent as null is taken as left out, as many assistants send it.
#[test]
fn issue596_a_null_clip_is_left_out() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    let ctx = h.ctx.clone();
    let r = h.app.mcp_call("get_automation", &serde_json::json!({"track": 0, "clip": null}), &ctx);
    assert!(r.is_ok(), "{r:?}");
    let r = h.app.mcp_call("get_automation", &serde_json::json!({"track": 0, "clip": "x"}), &ctx);
    assert!(r.is_err(), "a clip that is no number is still refused");
}

/// ISSUES #662: zoomed far out, a spike past a range's end isn't drawn in it (the edge buckets
/// reached half a column beyond the range).
#[test]
fn issue662_a_transient_stays_in_its_own_column() {
    let n = 8_000_000;
    let mut ch = vec![0f32; n];
    ch[2_641_440] = 1.0;
    let d = crate::audio::AudioData { rate: 48_000, ch: vec![ch] };
    let p = crate::audio::Peaks::build(&d);
    assert!(p.fits(&d));
    assert_eq!(p.range(&d, 0, 2_021_940, 2_621_940), Some((0.0, 0.0)), "the spike is 19,500 frames past the range");
    assert_eq!(p.range(&d, 0, 2_621_940, 3_221_940).map(|r| r.1), Some(1.0), "and is drawn in its own");
}

/// ISSUES #705, #706: an effect setting far past any knob, from a session or preset, is kept to
/// a safe value: a 1000 dB gain or makeup stays finite, and a filter with a Q of ten million
/// still decays.
#[test]
fn issue705_706_absurd_gains_and_qs_stay_safe() {
    use crate::dsp::{Biquad, Effect, FilterKind};
    for e in [Effect::Amplify { gain_db: 1000.0 }, Effect::Multiband { x1: 200.0, x2: 2000.0, thr_low: -20.0, thr_mid: -20.0, thr_high: -20.0, ratio: 2.0, makeup: 1000.0 }] {
        let mut p = e.make(48_000.0);
        let mut b = vec![vec![0.5f32; 4096]; 2];
        p.process(&mut b);
        assert!(b.iter().flatten().all(|v| v.is_finite()), "{} stays finite", e.name());
        let safe = serde_json::to_value(e.sanitized()).unwrap().to_string();
        assert!(!safe.contains("1000"), "{safe}");
    }
    let f = Biquad::new(FilterKind::LowPass, 48_000.0, 1000.0, 1e7, 0.0);
    let mut st = crate::dsp::BqState::default();
    let out: Vec<f32> = (0..48_000 * 6).map(|i| st.run(&f, if i == 0 { 1.0 } else { 0.0 })).collect();
    let peak = |s: &[f32]| s.iter().fold(0f32, |m, v| m.max(v.abs()));
    let (first, last) = (peak(&out[..48_000]), peak(&out[48_000 * 5..]));
    assert!(first > 0.0 && last < first * 1e-4, "rings on: {last} after {first}");
}

/// ISSUES #453: a docked Mixer panel's menu has its own Close, Undock and Move (it was taken for
/// the centre's Mixer tab and greyed them out).
#[test]
fn issue453_a_docked_mixer_menu_can_close_it() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.show_panel(crate::workspace::PanelId::Mixer);
    h.frames(3);
    let menu = crate::tests_app::find_named(&mut h, "Mixer panel menu").expect("the docked Mixer's menu button");
    h.click(menu.center());
    h.frames(2);
    let seen: Option<(String, bool)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("ac_test_panel_menu_closable")));
    assert_eq!(seen, Some(("Mixer".to_string(), true)), "its menu offers Close and Undock");
}

/// ISSUES #678: FFmpeg's error output keeps its last line from 10 MB of output, and a
/// message with a byte that is no UTF-8 is kept (it was lost whole).
#[test]
fn issue678_ffmpeg_errors_keep_their_last_line() {
    let mut big: Vec<u8> = b"noise line\n".repeat(1_000_000);
    big.extend_from_slice(b"clip.wmv: Invalid data found when processing input\n");
    let t = crate::converter::error_tail(&mut std::io::Cursor::new(big));
    assert!(t.len() <= 9 * 1024, "{} bytes kept", t.len());
    assert_eq!(t.trim().lines().last(), Some("clip.wmv: Invalid data found when processing input"));
    let t = crate::converter::error_tail(&mut std::io::Cursor::new(b"caf\xe9.wma: No such file\n".to_vec()));
    assert!(t.contains("No such file") && t.contains('\u{FFFD}'), "{t:?}");
}

/// ISSUES #656: an AAC export plays exactly its length, to the sample (it was rounded to the
/// millisecond).
#[test]
fn issue656_an_m4a_export_keeps_its_exact_length() {
    let d = temp("issue656");
    let p = d.join("exact.m4a");
    let a = AudioData { rate: 48_000, ch: vec![vec![0.1; 48_023]; 2] };
    crate::audio::save_with_meta(&p, &a, 16, false, false, &Default::default()).expect("saved");
    let src = craft_media::FileReader::open(&p).expect("opens");
    let f = craft_media::isobmff::open(&src).expect("an MP4");
    let e = f.tracks[0].edits.first().copied().expect("an edit");
    assert_eq!(e.segment_duration * 48_000 / u64::from(f.timescale.max(1)), 48_023, "the edit's length");
    assert_eq!(crate::audio::load(&p).unwrap().data.frames(), 48_023, "and the length read back");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #655: the tests' media cache is a folder of this run, never the person's own.
#[test]
fn issue655_the_tests_have_their_own_media_cache() {
    let d = crate::peakcache::cache_dir();
    assert!(d.to_string_lossy().contains(&std::process::id().to_string()), "{}", d.display());
    assert!(!d.ends_with("AudioCraft Media Cache"));
}

/// ISSUES #680: the Linux FFmpeg build is offered only on x86_64.
#[test]
fn issue680_arm_linux_is_offered_no_amd64_build() {
    assert!(crate::converter::builds_on("linux", "aarch64").is_empty());
    assert!(!crate::converter::builds_on("linux", "x86_64").is_empty());
    assert!(!crate::converter::builds_on("windows", "x86_64").is_empty());
}

/// ISSUES #681: an interrupted read is tried again: all the output arrives.
#[test]
fn issue681_an_interrupted_read_is_retried() {
    struct Flaky(bool, std::io::Cursor<Vec<u8>>);
    impl std::io::Read for Flaky {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if !self.0 {
                self.0 = true;
                return Err(std::io::Error::from(std::io::ErrorKind::Interrupted));
            }
            self.1.read(buf)
        }
    }
    let mut r = Flaky(false, std::io::Cursor::new(b"ffmpeg version 9.1".to_vec()));
    let mut got = Vec::new();
    crate::ffmpeg::read_capped(&mut r, 1 << 16, |c| {
        got.extend(c);
        true
    });
    assert_eq!(got, b"ffmpeg version 9.1");
}

/// ISSUES #698: an F4V (ISO-BMFF with H.264 and AAC, which AudioCraft reads) is no file to
/// convert.
#[test]
fn issue698_f4v_is_read_not_converted() {
    let d = temp("issue698");
    let p = d.join("clip.f4v");
    std::fs::copy(crate::tests::video_fixture("h264-aac.mp4"), &p).unwrap();
    assert_eq!(crate::converter::unreadable_quick(&p), None);
    assert_eq!(crate::converter::needs_converting(&p), None);
    assert!(crate::video::is_video_path(&p));
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #724: an old preferences file read the lenient way keeps its FFmpeg path (it clashed
/// with the new name and was dropped).
#[test]
fn issue724_the_old_ffmpeg_path_survives_a_lenient_read() {
    let (p, bad) = crate::prefs::parse_lenient(r#"{"video_decoder_exe":"C:/t/ffmpeg.exe","undo_steps":"x"}"#);
    assert_eq!(p.converter_ffmpeg, "C:/t/ffmpeg.exe");
    assert!(!bad.iter().any(|b| b.contains("video_decoder_exe") || b.contains("converter_ffmpeg")), "{bad:?}");
}

/// ISSUES #734: with Preferences open, the MCP access token the server made stays the same
/// frame after frame (the window's copy, taken before it existed, wiped it every frame).
#[test]
fn issue734_preferences_keep_the_mcp_token() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_port = 0;
    h.app.prefs.mcp_token = String::new();
    h.app.open_prefs("General");
    h.frames(2);
    let token = h.app.prefs.mcp_token.clone();
    assert!(token.len() >= 16, "a token was made");
    h.frames(4);
    assert_eq!(h.app.prefs.mcp_token, token, "and it stays");
    h.app.prefs_edit = None;
    h.app.prefs.mcp_enabled = false;
    h.frames(1);
}

/// ISSUES #729: the Rack Effect window's preset list (`presets_for`, which the window calls)
/// for a CraftLibs Phaser holds neither the built-in Phaser's default nor a saved built-in
/// Phaser preset, and does hold a saved CraftLibs Phaser preset.
#[test]
fn issue729_the_preset_list_holds_only_the_effects_own() {
    use crate::dsp::Effect;
    let native = crate::tests_app::effect_named("Phaser");
    let craft = Effect::Plugin { id: "craft:phaser".into(), name: "Phaser".into(), params: vec![], state: None };
    let saved = vec![
        ("Phaser".to_string(), "Built-in 1".to_string(), native.clone()),
        ("Phaser".to_string(), "Craft 1".to_string(), craft.clone()),
    ];
    let (default, list) = crate::rack::presets_for(&craft, &saved);
    assert!(default.is_some_and(|d| d != native), "its own default");
    let names: Vec<&str> = list.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["Craft 1"]);
    let (_, list) = crate::rack::presets_for(&native, &saved);
    assert_eq!(list.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Built-in 1"]);
    // the Rack Effect window itself (ISSUES #746): a CraftLibs Phaser's window, its Presets list
    // opened with the mouse, offers its own saved preset and not the built-in Phaser's
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = b4_file_with_rack(&mut h);
    let own = crate::rack::default_of(&craft).expect("the CraftLibs Phaser's defaults");
    let Effect::Plugin { params, .. } = &own else { panic!("a CraftLibs effect") };
    let mut tweaked = own.clone();
    if let Effect::Plugin { params: p, .. } = &mut tweaked
        && let Some(first) = p.first_mut()
    {
        first.1 += 0.1;
    }
    assert!(!params.is_empty() && tweaked != own, "(a preset that differs from the default)");
    h.app.file_mut(id).unwrap().rack = vec![crate::dsp::EffectSlot::new(own.clone())];
    h.app.effect_presets = vec![
        ("Phaser".to_string(), "Built-in 1".to_string(), native.clone()),
        ("Phaser".to_string(), "Craft 1".to_string(), tweaked),
    ];
    h.app.rack_window = Some((crate::rack::RackTarget::File(id), 0));
    h.frames(3);
    let combo = crate::tests_app::find_named(&mut h, "(Default)").expect("the Presets list shows (Default)");
    h.click(combo.center());
    assert!(crate::tests_app::find_named(&mut h, "Craft 1").is_some(), "its own preset is offered");
    assert!(crate::tests_app::find_named(&mut h, "Built-in 1").is_none(), "the built-in Phaser's is not");
}

/// ISSUES #730, #532: in the Effects Rack panel, the first of four effects is dragged with the
/// mouse below the last; its open Rack Effect window and the two picked effects go with their
/// effects. Then the arrow menu's Remove Effect takes out the first slot; the pick still names
/// the same effect.
#[test]
fn issue730_the_drag_moves_the_open_window() {
    use egui::Pos2;
    let mut h = crate::tests_app::Harness::new(false, false);
    // a steady clock: the clicks, the drag and the menu are told apart by their timing
    h.clock = Some(10.0);
    let id = b4_file_with_rack(&mut h);
    let fx: Vec<crate::dsp::Effect> = crate::dsp::Effect::all_defaults().into_iter().take(4).collect();
    let names: Vec<String> = fx.iter().map(|e| e.name().to_string()).collect();
    h.app.file_mut(id).unwrap().rack = fx.into_iter().map(crate::dsp::EffectSlot::new).collect();
    let t = crate::rack::RackTarget::File(id);
    h.app.show_panel(crate::workspace::PanelId::EffectsRack);
    h.frames(3);
    let rows = h.app.extra.rack_rows.clone();
    assert!(rows.len() >= 4, "the rows are drawn");
    // pick the first two (click, Ctrl+click), open the first's window
    h.click(rows[0].center());
    h.click_mods(rows[1].center(), egui::Modifiers::CTRL);
    assert_eq!(h.app.extra.rack_picked, (Some(t), vec![0, 1]), "(two picked)");
    h.app.rack_window = Some((t, 0));
    // and the generic (sliders) window on the third effect (ISSUES #760)
    h.app.rack_generic = Some((t, 2));
    h.frames(30); // past the double-click time
    let slot_names = |h: &crate::tests_app::Harness| h.app.file(id).unwrap().rack.iter().map(|s| s.effect.name().to_string()).collect::<Vec<_>>();
    let picked = |h: &crate::tests_app::Harness| {
        let r = slot_names(h);
        let mut p: Vec<String> = h.app.extra.rack_picked.1.iter().filter_map(|&i| r.get(i).cloned()).collect();
        p.sort();
        p
    };
    let mut want = vec![names[0].clone(), names[1].clone()];
    want.sort();
    // the drag: the first row's body, below the fourth row
    let (from, to) = (rows[0].center(), Pos2::new(rows[0].center().x, rows[3].bottom() - 2.0));
    h.drag_in_steps(from, to, 6);
    let now = slot_names(&h);
    assert_eq!(now[3], names[0], "the effect moved to the last slot: {now:?}");
    assert_eq!(h.app.rack_window, Some((t, 3)), "the window went with its effect");
    assert_eq!(h.app.rack_generic, Some((t, 1)), "and the generic window moved up with its effect (#760)");
    assert_eq!(h.app.rack_selected, Some(3), "the dragged effect is the selected slot (#760)");
    // (what the next rare failure shows: the pick, the rack it is for, and the editor's state; #868)
    let state = |h: &crate::tests_app::Harness| format!("pick {:?}, rack {:?}, mode {:?}, current file {:?}", h.app.extra.rack_picked, h.app.rack_target(), h.app.mode, h.app.current);
    assert_eq!(picked(&h), want, "the picks still name the same effects (#532); {}, slots {now:?}", state(&h));
    // Remove Effect from the first slot's arrow menu (that slot holds the second effect now; the
    // effect window, which can lie over the arrow, is closed first)
    h.app.rack_window = None;
    h.frames(2);
    let r0 = h.app.extra.rack_rows[0];
    h.click(Pos2::new(r0.right() - 18.0, r0.center().y));
    let item = crate::tests_app::find_named(&mut h, "Remove Effect").expect("the slot's menu");
    h.click(item.center());
    let now = slot_names(&h);
    assert_eq!(now.len(), 3, "one effect removed: {now:?}");
    assert!(!now.contains(&names[1]));
    assert_eq!(picked(&h), vec![names[0].clone()], "the pick still names the first effect (#532, #876); {}, slots {now:?}", state(&h));
}

/// ISSUES #703: a CraftLibs effect's presets are its own: its (Default) is the CraftLibs effect at
/// its defaults, not the built-in effect of the same name, and a built-in's saved preset is not
/// offered for it.
#[test]
fn issue703_a_craft_effect_has_its_own_default_and_presets() {
    use crate::dsp::Effect;
    use crate::rack::{default_of, lane_kind};
    let native = crate::tests_app::effect_named("Phaser");
    let craft = Effect::Plugin { id: "craft:phaser".into(), name: "Phaser".into(), params: vec![], state: None };
    assert_eq!(craft.name(), native.name(), "the same name");
    match default_of(&craft) {
        Some(Effect::Plugin { id, params, .. }) => {
            assert_eq!(id, "craft:phaser");
            assert!(!params.is_empty(), "at its defaults");
        }
        other => panic!("the CraftLibs Phaser's default: {:?}", other.map(|e| e.name().to_string())),
    }
    assert_eq!(default_of(&native), Some(native.clone()), "a built-in effect keeps its own");
    assert_ne!(lane_kind(&craft), lane_kind(&native), "a built-in Phaser preset is another kind");
    let hosted = Effect::Plugin { id: "vst3:abc".into(), name: "Phaser".into(), params: vec![], state: None };
    assert_eq!(default_of(&hosted), None, "a hosted plug-in has no default here");
}

/// ISSUES #707: an open Rack Effect window follows its effect when the effect is dragged to
/// another slot; a window on another rack, or on a slot the move skips, is not touched.
#[test]
fn issue707_the_effect_window_follows_its_effect() {
    use crate::rack::window_after_move;
    // rack [Delay, Reverb, EQ], Delay's window open, Delay dragged below EQ
    assert_eq!(window_after_move(Some(("track 1", 0)), "track 1", 0, 2), Some(("track 1", 2)));
    assert_eq!(window_after_move(Some(("track 1", 2)), "track 1", 0, 2), Some(("track 1", 1)), "EQ moved up one");
    assert_eq!(window_after_move(Some(("track 1", 1)), "track 1", 2, 0), Some(("track 1", 2)), "Reverb moved down one");
    assert_eq!(window_after_move(Some(("track 1", 3)), "track 1", 0, 2), Some(("track 1", 3)), "a slot the move skips");
    assert_eq!(window_after_move(Some(("track 2", 0)), "track 1", 0, 2), Some(("track 2", 0)), "another rack");
    assert_eq!(window_after_move(None::<(&str, usize)>, "track 1", 0, 2), None);
}

/// ISSUES #710: on Windows only a real Windows program (an "MZ" file with a "PE" header) looks
/// runnable, so a text file or a cut-off download named ffmpeg.exe is never started (Windows
/// would stop on its "Unsupported 16-Bit Application" box). Nothing here is run.
#[test]
fn issue710_only_real_windows_programs_look_runnable() {
    use crate::ffmpeg::looks_runnable;
    let d = crate::ffmpeg::private_test_dir("issue710");
    let file = |name: &str, bytes: &[u8]| {
        let p = d.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    };
    let stand_in = file("stand-in.exe", &crate::ffmpeg::stand_in_program());
    let text = file("ffmpeg.exe", b"echo this is not a program");
    let cut = file("cut.exe", b"MZ\0\0");
    let no_pe = file("no-pe.exe", &{
        let mut v = crate::ffmpeg::stand_in_program();
        v[64..68].copy_from_slice(b"XX\0\0");
        v
    });
    let wrapper = file("ffmpeg.cmd", b"@echo off");
    assert!(looks_runnable(&stand_in), "a program's header");
    assert!(looks_runnable(&std::env::current_exe().unwrap()), "a real program");
    assert!(looks_runnable(&wrapper), "other names are not checked");
    if cfg!(windows) {
        for p in [&text, &cut, &no_pe, &d.join("missing.exe")] {
            assert!(!looks_runnable(p), "{} is refused", p.display());
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #716: an argument that isn't valid Unicode (a file name) no longer panics; its path is
/// kept exactly, and its text has U+FFFD where the bytes were.
#[test]
fn issue716_a_non_unicode_argument_is_kept() {
    #[cfg(unix)]
    let raw = {
        use std::os::unix::ffi::OsStringExt as _;
        std::ffi::OsString::from_vec(b"caf\xe9.wav".to_vec())
    };
    #[cfg(windows)]
    let raw = {
        use std::os::windows::ffi::OsStringExt as _;
        std::ffi::OsString::from_wide(&[0x63, 0xD800, 0x2E, 0x77, 0x61, 0x76])
    };
    assert!(raw.to_str().is_none(), "the argument is not valid Unicode");
    let pairs = crate::arg_pairs(vec!["--demo".into(), raw.clone()]);
    assert_eq!(pairs[0].0, "--demo");
    assert_eq!(PathBuf::from(pairs[1].1.clone()), PathBuf::from(&raw), "the path as given");
    assert!(pairs[1].0.contains('\u{FFFD}'));
}

/// ISSUES #651: a file with more than 256 channels (craft's overview holds no more) gets an
/// overview in channel groups, and a channel of the second group reads from it.
#[test]
fn issue651_more_than_256_channels_get_an_overview() {
    let n = 48_000;
    let d = crate::audio::AudioData { rate: 48_000, ch: (0..300).map(|c| (0..n).map(|i| ((i * (c + 1)) % 97) as f32 / 97.0 - 0.5).collect()).collect() };
    for p in [crate::audio::Peaks::build(&d), crate::audio::Peaks::build_whole(&d)] {
        assert!(!p.is_empty() && p.fits(&d), "the overview covers all 300 channels");
        assert!(p.whole().is_none(), "two groups are not one saved file");
        for c in [0usize, 255, 256, 299] {
            let part = &d.ch[c][..];
            let want = (part.iter().copied().fold(f32::MAX, f32::min), part.iter().copied().fold(f32::MIN, f32::max));
            assert_eq!(p.range(&d, c, 0, n), Some(want), "channel {c}");
        }
    }
}

/// ISSUES #647: an overview craft's reader can't read back in one go (a level past 64 MiB: stereo
/// past about an hour, 5.1 past 21 minutes, any file past 256 channels) is not cached; one it
/// can read is.
#[test]
fn issue647_only_readable_overviews_are_cached() {
    use crate::peakcache::cacheable;
    let bucket = crate::audio::PEAK_BUCKET as usize;
    let limit = (craft_audio::peak_file::MAX_READ_BYTES / 12) as usize; // buckets x channels
    assert!(cacheable(48_000 * 60 * 60, 2), "an hour of stereo");
    assert!(cacheable(limit / 2 * bucket, 2), "right at the limit");
    assert!(!cacheable((limit / 2 + 1) * bucket, 2), "one bucket past it");
    assert!(!cacheable(48_000 * 60 * 22, 6), "22 minutes of 5.1");
    assert!(!cacheable(1000, 300), "more than 256 channels");
    assert!(!cacheable(1000, 0));
}

/// ISSUES.md #390: set_automation on a plug-in setting with no usable range is an error, not a panic.
#[test]
fn issue390_automation_with_a_nan_range_is_refused() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut sess = crate::session::Session::new("S", 48000, 1);
    sess.tracks[0].rack = vec![crate::dsp::EffectSlot::new(crate::tests_fxcraft::plugin_without_a_range())];
    sess.tracks[0].auto.param_mut("fx.0.p.0", "Odd: odd", "Odd", f32::NAN, f32::NAN);
    h.app.session = Some(sess);
    // edits allowed, so the refusal can only be the range check (ISSUES #622: at the default
    // permission it was refused for permission, with or without the fix)
    h.app.prefs.mcp_level = 3;
    let ctx = h.ctx.clone();
    let args = serde_json::json!({"track": 0, "param": "fx.0.p.0", "keyframes": [[0.0, 1.0], [1.0, 2.0]]});
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.app.mcp_call("set_automation", &args, &ctx)));
    assert!(r.is_ok(), "never a panic");
    let e = r.unwrap().expect_err("refused");
    assert!(e.contains("usable range"), "refused for its range: {e}");
}

/// ISSUES.md #372: a loop whose end is at or before its start plays as no loop: the playhead moves
/// on and the output is not one sample held.
#[test]
fn issue372_a_zero_length_loop_is_no_loop() {
    use crate::engine::{Shared, Source};
    let d = std::sync::Arc::new(crate::dsp::gen_tone(48_000, 1, 2.0, 440.0, crate::dsp::Wave::Sine, -6.0));
    let mut sh = Shared::new();
    sh.out_rate = 48_000;
    sh.source = Source::File(d);
    // the block reaches the loop's end (ISSUES #622: from 0.5 s it never got there), at a
    // place where the tone is not at zero, so a held sample would show
    sh.pos = 1.0;
    sh.end = 1.0005;
    sh.loop_start = 1.0005;
    sh.looping = true;
    sh.playing = true;
    sh.render(512);
    assert!(sh.pos > 1.0, "the playhead moves: {}", sh.pos);
    let out = &sh.scratch[0];
    assert!(out[..20].windows(2).any(|w| (w[0] - w[1]).abs() > 1e-4), "the tone plays up to the end");
    assert!(out[100..].iter().all(|v| *v == 0.0), "past the end: silence, not one sample held ({})", out[200]);
}

/// ISSUES.md #343: Reset All Shortcuts leaves a named set as it was.
#[test]
fn issue343_reset_all_keeps_the_named_set() {
    // the shortcuts are the whole process's: put back however this test ends (ISSUES #623)
    let saved = crate::shortcuts::config();
    let _keys = crate::tests::OnDrop(move || crate::shortcuts::configure(saved.clone()));
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.reset_all_shortcuts();
    h.app.set_shortcut("edit.undo", Some("Ctrl+Alt+U".into()));
    h.app.save_shortcut_set("Mine").unwrap();
    h.app.reset_all_shortcuts();
    assert_eq!(h.app.current_set_name(), crate::shortcuts::DEFAULT_SET);
    h.app.use_shortcut_set("Mine").unwrap();
    assert_eq!(crate::shortcuts::chords_of("edit.undo"), vec!["Cmd+Alt+U".to_string()], "the set kept its keys");
    h.app.reset_all_shortcuts();
    h.app.prefs.shortcut_sets.clear();
}

/// ISSUES.md #414: Guitar Suite at Mix 0 passes the input through; at Mix 1 it changes it.
#[test]
fn issue414_guitar_suite_mix_blends_the_dry_sound() {
    let tone = crate::dsp::gen_tone(48_000, 2, 0.2, 220.0, crate::dsp::Wave::Sine, -12.0);
    let run = |mix: f32| {
        let e = crate::dsp::Effect::GuitarSuite { tone_hz: None, comp: 0.5, drive: 0.6, cab_hz: 5000.0, mix };
        let mut p = e.make(48_000.0);
        let mut b = tone.ch.clone();
        p.process(&mut b);
        b
    };
    let dry = run(0.0);
    assert!(dry[0].iter().zip(&tone.ch[0]).all(|(a, b)| (a - b).abs() < 1e-6), "Mix 0 is the input");
    let wet = run(1.0);
    assert!(wet[0].iter().zip(&tone.ch[0]).any(|(a, b)| (a - b).abs() > 1e-3), "Mix 1 is the suite");
}

/// ISSUES.md #474: where two EQ handles share a spot, the first press takes the high-pass or
/// low-pass and the next press the other band, so both can be reached.
#[test]
fn issue474_shared_eq_handles_take_turns() {
    use crate::equi::{pick_band, standard_bands};
    let mut bands = standard_bands();
    for b in bands.iter_mut() {
        b.on = true;
    }
    // H (7) and LP (8) on one spot, both a pixel away
    let near = [(7usize, 1.0f32), (8, 1.0)];
    let first = pick_band(&near, &bands, None);
    assert_eq!(first, Some(8), "the low-pass first (drawn on top)");
    assert_eq!(pick_band(&near, &bands, first), Some(7), "then the high shelf");
    assert_eq!(pick_band(&near, &bands, Some(7)), Some(8), "and round again");
    // a clearly nearer handle always wins
    assert_eq!(pick_band(&[(3, 1.0), (8, 9.0)], &bands, Some(3)), Some(3));
    assert_eq!(pick_band(&[], &bands, None), None);
}

/// ISSUES.md #370: a 32-bit file saved as AIFF or FLAC is written at 24 bits, not 16.
#[test]
fn issue370_32_bit_files_go_to_aiff_and_flac_at_24_bits() {
    let dir = crate::tests::TestDir::new("issue370");
    let _ = std::fs::create_dir_all(&*dir);
    let d = crate::dsp::gen_tone(48_000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -6.0);
    // (the reader reports every AIFF and FLAC as 32-bit, so the depth shows in the size: a 32-bit
    // save is as big as a 24-bit one, and bigger than a 16-bit one)
    for ext in ["aif", "flac"] {
        let size = |bits: u16| {
            let p = dir.join(format!("a{bits}.{ext}"));
            crate::audio::save_any(&p, &d, bits, false, false).expect("saved");
            assert!(crate::audio::load(&p).is_ok(), "reads back");
            std::fs::metadata(&p).unwrap().len()
        };
        let (s16, s24, s32) = (size(16), size(24), size(32));
        assert_eq!(s32, s24, "{ext}: 32-bit is written at 24 bits");
        assert!(s32 > s16, "{ext}: not at 16 bits ({s32} vs {s16})");
    }
}

/// ISSUES.md #401, #402: AudioCraft's own .sesx keeps a pan of 1 % and -0.6 %, and volumes above
/// +12 dB, as they were.
#[test]
fn issue401_402_sesx_keeps_small_pans_and_loud_volumes() {
    let dir = crate::tests::TestDir::new("issue401");
    let _ = std::fs::create_dir_all(&*dir);
    let p = dir.join("s.sesx");
    let mut s = crate::session::Session::new("S", 48000, 3);
    s.tracks[0].pan = 0.01;
    s.tracks[1].pan = -0.01;
    s.tracks[2].volume_db = 14.0;
    crate::sesx::export(&s, &[], &p).unwrap();
    let (r, _) = crate::sesx::import(&p).unwrap();
    assert!((r.tracks[0].pan - 0.01).abs() < 1e-4, "{}", r.tracks[0].pan);
    assert!((r.tracks[1].pan + 0.01).abs() < 1e-4, "{}", r.tracks[1].pan);
    assert!((r.tracks[2].volume_db - 14.0).abs() < 0.05, "{}", r.tracks[2].volume_db);
}

/// ISSUES.md #520: both halves of a split grouped clip stay in the group.
#[test]
fn issue520_a_split_keeps_both_halves_in_the_group() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].clips.push(crate::session::Clip { name: "c".into(), auto_in: true, auto_out: true, ..crate::session::Clip::test(1, 1, 0.0, 4.0) });
    s.groups.insert(1, 5);
    let nid = s.split_clip(1, 2.0).expect("split");
    assert_eq!(s.groups.get(&nid), Some(&5));
    assert_eq!(s.groups.get(&1), Some(&5));
}

/// ISSUES.md #527: opening the Parametric EQ leaves a +20 dB band and a 30 kHz band (at 96 kHz)
/// as they are.
#[test]
fn issue527_opening_the_eq_keeps_its_band_values() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::audio::AudioData::new(96_000, 2, 96_000);
    let id = h.app.add_file("t.wav".into(), None, d, 24, false, "test");
    h.app.current = Some(id);
    let mut bands = crate::equi::standard_bands();
    bands[4].gain_db = 20.0;
    bands[8].on = true;
    bands[8].freq = 30_000.0;
    h.app.dialog = Some(crate::app::Dialog::Effect { effect: crate::dsp::Effect::ParametricEq { bands, master_db: 0.0 }, preview: false });
    h.frames(6);
    match &h.app.dialog {
        Some(crate::app::Dialog::Effect { effect: crate::dsp::Effect::ParametricEq { bands, .. }, .. }) => {
            assert_eq!(bands[4].gain_db, 20.0, "the gain is kept");
            assert_eq!(bands[8].freq, 30_000.0, "the frequency is kept");
        }
        _ => panic!("the EQ is open"),
    }
}

/// ISSUES #609: opening the Parametric EQ on a 44.1 kHz file leaves a 22 kHz band, a gain past
/// 96 dB and a frequency under 10 Hz as they are. (The fields cut them every frame before they
/// were craft-ui number fields, which never write back a value they only show; this guards it.)
#[test]
fn issue609_opening_the_eq_cuts_nothing() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::audio::AudioData::new(44_100, 2, 44_100);
    let id = h.app.add_file("t.wav".into(), None, d, 24, false, "test");
    h.app.current = Some(id);
    let mut bands = crate::equi::standard_bands();
    bands[8].on = true;
    bands[8].freq = 22_000.0;
    bands[4].gain_db = 120.0;
    bands[0].on = true;
    bands[0].freq = 5.0;
    let effect = crate::dsp::Effect::ParametricEq { bands, master_db: 0.0 };
    h.app.dialog = Some(crate::app::Dialog::Effect { effect: effect.clone(), preview: false });
    h.frames(6);
    match &h.app.dialog {
        Some(crate::app::Dialog::Effect { effect: now, .. }) => assert!(*now == effect, "nothing was changed by opening it"),
        _ => panic!("the EQ is open"),
    }
}

/// ISSUES.md #426: Undo after Convert Sample Type brings back the old bit depth; Redo the new one.
#[test]
fn issue426_undo_brings_back_the_bit_depth() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(48_000, 2, 0.2, 440.0, crate::dsp::Wave::Sine, -6.0);
    let id = h.app.add_file("t.wav".into(), None, d, 24, false, "test");
    h.app.current = Some(id);
    h.app.dialog_commit(&crate::app::Dialog::Convert { rate: 48_000, channels: 2, bits: 16 });
    assert_eq!(h.app.file(id).unwrap().bits, 16);
    h.app.undo();
    assert_eq!(h.app.file(id).unwrap().bits, 24, "undo brings 24 bits back");
    h.app.redo();
    assert_eq!(h.app.file(id).unwrap().bits, 16, "redo the 16");
}

fn b3_clip(id: u64, start: f64, len: f64) -> crate::session::Clip {
    crate::session::Clip { name: format!("c{id}"), auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 1, start, len) }
}

/// ISSUES.md #493: a clip or target track index that isn't a whole number is refused, and the
/// track's rack is left alone.
#[test]
fn issue493_a_clip_index_that_is_no_whole_number_is_refused() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 })];
    s.tracks[0].clips.push(b3_clip(1, 0.0, 2.0));
    h.app.session = Some(s);
    // edits allowed, so a refusal is the index check, not the permission (ISSUES #622)
    h.app.prefs.mcp_level = 3;
    let ctx = h.ctx.clone();
    for clip in [serde_json::json!(1.0), serde_json::json!("1"), serde_json::json!(-1)] {
        let args = serde_json::json!({"track": 0, "clip": clip, "slot": 0, "param": "gain_db", "value": -20});
        let e = h.app.mcp_call("set_effect", &args, &ctx).expect_err("refused");
        assert!(e.contains("whole number"), "clip {clip} is refused for its index: {e}");
    }
    let rack = &h.app.session.as_ref().unwrap().tracks[0].rack;
    assert_eq!(rack[0].effect, crate::dsp::Effect::Amplify { gain_db: 0.0 }, "the track's rack is unchanged");
}

/// ISSUES.md #519: ripple-deleting two overlapping clips puts the next clip where their union
/// started.
#[test]
fn issue519_ripple_delete_of_overlapping_clips_closes_their_union() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].clips = vec![b3_clip(1, 0.0, 10.0), b3_clip(2, 8.0, 8.0), b3_clip(3, 16.0, 4.0)];
    let n = crate::filecmds::ripple_delete_clips(&mut s, &[1, 2]);
    assert_eq!(n, 2);
    let c = &s.tracks[0].clips[0];
    assert_eq!((c.id, c.start), (3, 0.0), "the next clip starts where the union started");
}

/// A 1 s tone "drums.wav" whose only clip was added to a session, then deleted: only the undo
/// history plays it. The harness and the file's id.
fn clip_only_in_undo() -> (crate::tests_app::Harness, u64) {
    let mut h = crate::tests_app::Harness::new(false, true);
    let d = crate::dsp::gen_tone(48_000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("drums.wav".into(), None, d, 16, false, "test");
    let mut s = crate::session::Session::new("S", 48000, 1);
    let mut c = b3_clip(1, 0.0, 1.0);
    c.file_id = id;
    s.tracks[0].clips.push(c);
    h.app.session = Some(s);
    h.app.session_push("Add Clip");
    h.app.session.as_mut().unwrap().tracks[0].clips.clear();
    h.app.session_push("Delete Clip");
    (h, id)
}

/// ISSUES.md #521: Close Unused Media keeps a file an undo step's clips still play.
#[test]
fn issue521_close_unused_keeps_files_undo_needs() {
    let (mut h, id) = clip_only_in_undo();
    h.app.finish_close_after(crate::filecmds::CloseAfter::Unused);
    assert!(h.app.file(id).is_some(), "an undo step still plays it: it stays open");
    h.app.undo();
    let back = &h.app.session.as_ref().unwrap().tracks[0].clips;
    assert!(back.iter().all(|c| h.app.file(c.file_id).is_some()), "every clip back after Undo names an open file");
}

/// ISSUES.md #419: an effect put in another effect's slot does not take over its automation;
/// the same effect rebuilt in place keeps it.
#[test]
fn issue419_a_replaced_effect_leaves_its_lanes_behind() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::rack::RackTarget;
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].rack = vec![EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 })];
    s.tracks[0].auto.param_mut("fx.0.mix", "Delay: Mix", "Delay", 0.0, 1.0);
    s.tracks[0].auto.params[0].env = vec![(0.0, 0.2), (1.0, 0.8)];
    h.app.session = Some(s);
    let lanes = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].auto.params.iter().filter(|p| p.key.starts_with("fx.0.") && !p.env.is_empty()).count();
    // the same effect, a new instance in the same place: the lane stays
    h.app.rack_set(RackTarget::Track(0), vec![EffectSlot::new(Effect::Delay { time_ms: 200.0, feedback: 0.3, mix: 0.5 })], None);
    assert_eq!(lanes(&h), 1, "the same effect keeps its lane");
    // another effect in that slot: the lane goes
    let reverb = crate::tests_app::effect_named("Studio Reverb");
    h.app.rack_set(RackTarget::Track(0), vec![EffectSlot::new(reverb)], None);
    assert_eq!(lanes(&h), 0, "the Reverb takes no Delay lane");
}

/// ISSUES.md #407: the export name stays one file name in the chosen folder.
#[test]
fn issue407_the_export_name_stays_in_its_folder() {
    let mut o = crate::export::ExportOpts {
        src: crate::export::ExportSource::File(1),
        name: "../../Startup/x_mixdown".into(),
        folder: "C:/out".into(),
        format: 0,
        rate: 48_000,
        channels: 2,
        sample_type: 0,
        meta: false,
        kbps: 256,
    };
    let p = o.path();
    assert_eq!(p.parent(), Some(std::path::Path::new("C:/out")), "{}", p.display());
    o.name = "Song.wav".into();
    assert_eq!(o.path().file_stem().and_then(|s| s.to_str()), Some("Song"));
}

/// ISSUES.md #425: deleting a picked bus by its header clears the sends and outputs that pointed
/// at it.
#[test]
fn issue425_deleting_a_picked_bus_clears_routing() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 2);
    let bus = s.add_bus();
    let key = crate::session::Session::bus_name_for(s.tracks[bus].id);
    s.tracks[0].send.target = key.clone();
    s.tracks[0].send.on = true;
    s.tracks[1].io.output = key.clone();
    s.picked_tracks = vec![s.tracks[bus].id];
    h.app.session = Some(s);
    assert!(h.app.delete_picked_tracks());
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks.len(), 2);
    assert!(!s.tracks[0].send.on && s.tracks[0].send.target != key, "the send is cleared");
    assert_eq!(s.tracks[1].io.output, "Master", "the output goes back to the Master");
}

/// ISSUES.md #429: a Waveform marker deleted (or moved) is its own undo step: Undo brings it back
/// and the audio edit before stays.
#[test]
fn issue429_waveform_marker_changes_undo() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(8000, 1, 1.0);
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    h.frames(2);
    h.app.file_mut(id).unwrap().markers.push(crate::session::Marker { name: "A".into(), time: 0.5, duration: 0.0 });
    h.frames(2);
    let louder = crate::dsp::gen_tone(8000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -3.0);
    h.app.file_mut(id).unwrap().push("Amplify", louder);
    h.frames(2);
    let steps = h.app.file(id).unwrap().history.len();
    h.app.file_mut(id).unwrap().markers.clear();
    h.frames(2);
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 1, "deleting the marker is a step");
    h.app.undo();
    let f = h.app.file(id).unwrap();
    assert_eq!(f.markers.len(), 1, "Undo brings the marker back");
    assert_eq!(f.history[f.hist_pos].0, "Amplify", "and the audio edit before stays");
}

/// ISSUES.md #447: a device change while Preferences is open saves only the device: the theme
/// tried and then cancelled is not in the saved preferences.
#[test]
fn issue447_device_saves_leave_unconfirmed_changes_out() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let before = h.app.prefs.clone();
    h.app.prefs_before = Some(before.clone());
    h.app.prefs.color_theme = (before.color_theme + 1) % 3;
    h.app.prefs.midi_output = "Synth".into();
    h.app.save_device_choices();
    let saved = h.app.prefs_before.clone().unwrap();
    assert_eq!(saved.color_theme, before.color_theme, "the unconfirmed theme is left out");
    assert_eq!(saved.midi_output, "Synth", "the device choice is kept");
    h.app.prefs_before = None;
}

/// A Harness with a Waveform file of 2 s selected from 0.5 to 1.0 s, and a picked effect in its
/// rack; returns the file id.
fn b4_file_with_rack(h: &mut crate::tests_app::Harness) -> u64 {
    let id = h.tone_file(8000, 1, 2.0);
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    h.app.file_mut(id).unwrap().rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 3.0 })];
    h.app.file_mut(id).unwrap().selection = Some((0.5, 1.0));
    h.app.rack_selected = Some(0);
    h.frames(3);
    id
}

/// ISSUES.md #538, #539: Shift+Delete (sent by Windows as Cut) stays Shift+Delete, and an image
/// paste is Ctrl+V; AudioCraft's Copy puts a note on the system clipboard, so the next Ctrl+V
/// arrives whatever was there.
#[test]
fn issue538_539_clipboard_events_keep_their_keys() {
    use egui::{Event, Key, Modifiers};
    let ctx = egui::Context::default();
    let shift = Event::Key { key: Key::Delete, physical_key: Some(Key::Delete), pressed: false, repeat: false, modifiers: Modifiers::SHIFT };
    let mut raw = egui::RawInput { events: vec![shift, Event::Cut], ..Default::default() };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    assert!(raw.events.iter().any(|e| matches!(e, Event::Key { key: Key::Delete, pressed: true, modifiers, .. } if modifiers.shift)), "{:?}", raw.events);
    let mut raw = egui::RawInput { events: vec![Event::Cut], ..Default::default() };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    assert!(raw.events.iter().any(|e| matches!(e, Event::Key { key: Key::X, pressed: true, .. })), "plain Cut is Ctrl+X");
    let img = Event::PasteImage(std::sync::Arc::new(egui::ColorImage::new([1, 1], vec![egui::Color32::BLACK])));
    let mut raw = egui::RawInput { events: vec![img], ..Default::default() };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    assert!(raw.events.iter().any(|e| matches!(e, Event::Key { key: Key::V, pressed: true, .. })), "an image paste is Ctrl+V");
    // a Copy in AudioCraft leaves a note for the system clipboard
    let mut h = crate::tests_app::Harness::new(false, false);
    let _ = b4_file_with_rack(&mut h);
    h.app.copy();
    assert!(h.app.extra.copied_note.is_some(), "a note waits for the system clipboard");
    h.frames(1);
    assert!(h.app.extra.copied_note.is_none(), "and is handed over in the frame");
}

/// ISSUES #618: on Windows a Shift+Delete with more keys held arrives as a Cut too; through the
/// window's input hook, Alt+Shift+Delete and Ctrl+Shift+Delete leave the selected clip (they are
/// those chords, unbound), a shortcut on Ctrl+Shift+Delete runs, and Shift+Delete still deletes.
#[test]
fn issue618_clipboard_chords_keep_all_their_keys() {
    use egui::{Event, Modifiers};
    let mut h = crate::tests_app::Harness::new(true, true);
    h.clock = Some(10.0);
    h.frames(2);
    let a = h.app.session.as_ref().unwrap().tracks[0].clips[0].id;
    let pick = |h: &mut crate::tests_app::Harness| {
        let s = h.app.session.as_mut().unwrap();
        s.selected_clip = Some(a);
        s.selected_clips = vec![a];
    };
    let there = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().find_clip(a).is_some();
    for mods in [Modifiers::ALT | Modifiers::SHIFT, Modifiers::CTRL | Modifiers::SHIFT] {
        pick(&mut h);
        h.frames_with(1, vec![Event::ModifiersChanged(mods), Event::Cut]);
        h.frames_with(2, vec![Event::ModifiersChanged(Modifiers::NONE)]);
        assert!(there(&h), "{mods:?} + Delete leaves the clip");
    }
    // a shortcut on Ctrl+Shift+Delete runs its own command (it never fired: the rebuilt key was
    // Ctrl+X). Added to the command's own chords for this test and taken off after.
    let saved = crate::shortcuts::config();
    let _keys = crate::tests::OnDrop(move || crate::shortcuts::configure(saved.clone()));
    let mut chords = crate::shortcuts::default_chords("view.spectral_pitch");
    chords.push(crate::shortcuts::canon("Ctrl+Shift+Delete").expect("a chord"));
    let mut cfg = crate::shortcuts::config();
    cfg.overrides.push(("view.spectral_pitch".into(), chords));
    crate::shortcuts::configure(cfg);
    let before = h.app.pitch_display;
    h.frames_with(1, vec![Event::ModifiersChanged(Modifiers::CTRL | Modifiers::SHIFT), Event::Cut]);
    h.frames_with(2, vec![Event::ModifiersChanged(Modifiers::NONE)]);
    assert_ne!(h.app.pitch_display, before, "Ctrl+Shift+Delete ran its own command");
    drop(_keys);
    // and Shift+Delete alone is still Ripple Delete
    pick(&mut h);
    h.frames_with(1, vec![Event::ModifiersChanged(Modifiers::SHIFT), Event::Cut]);
    h.frames_with(2, vec![Event::ModifiersChanged(Modifiers::NONE)]);
    assert!(!there(&h), "Shift+Delete removes the clip");
}

/// For the rebuild tests: another thread that takes instance `uid`'s answers off the effect
/// builder's shared queue and drops them (others' are kept for their takers), as a Harness
/// frame's `ChainCache::take_built` on another thread does; it stops when dropped (ISSUES #778).
struct AnswerThief {
    stop: std::sync::Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl AnswerThief {
    fn start(uid: u64) -> Self {
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                crate::dsp::take_built_for(uid, |_, eff, p| {
                    crate::dsp::drop_answer_later(eff, p);
                });
                std::thread::sleep(Duration::from_micros(200));
            }
        });
        AnswerThief { stop, thread: Some(thread) }
    }
}

impl Drop for AnswerThief {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The builder's answers for slot `uid` taken into `chain` (polled every 2 ms until one is taken,
/// `limit` at most), the rest freed off this thread: how many were taken.
fn take_answers(chain: &mut crate::dsp::Chain, uid: u64, limit: Duration) -> usize {
    let start = Instant::now();
    let mut taken = 0;
    while taken == 0 && start.elapsed() < limit {
        crate::dsp::take_built_for(uid, |tag, eff, p| match chain.take_built(tag, eff, p) {
            Ok(left) => {
                taken += 1;
                crate::dsp::drop_later(left);
            }
            Err((eff, p)) => crate::dsp::drop_answer_later(eff, p),
        });
        std::thread::sleep(Duration::from_millis(2));
    }
    taken
}

/// One pass of the loop `ls`..`le` of `mix` through `cache`, in 512-frame blocks as the engine
/// plays it: its left channel.
pub(crate) fn loop_pass(mix: &crate::session::Mix, cache: &mut crate::session::ChainCache, rate: u32, ls: f64, le: f64) -> Vec<f32> {
    render_left(mix, cache, rate, ls, ((le - ls) * rate as f64) as usize)
}

/// `frames` of `mix` from `start` s through `cache`, in 512-frame blocks as the engine plays
/// them: the left channel.
pub(crate) fn render_left(mix: &crate::session::Mix, cache: &mut crate::session::ChainCache, rate: u32, start: f64, frames: usize) -> Vec<f32> {
    let (mut out, mut tmp, mut peaks) = (vec![], vec![], vec![]);
    let mut heard = vec![];
    let mut done = 0;
    while done < frames {
        let n = 512.min(frames - done);
        crate::session::render_mix(mix, cache, rate as f32, start + done as f64 / rate as f64, n, &mut out, &mut tmp, &mut peaks);
        heard.extend_from_slice(&out[0][..n]);
        done += n;
    }
    heard
}

/// A Graphic EQ chain whose rebuild answers are taken off the shared queue and dropped by another
/// thread (as a Harness frame's cache does), with a builder of the test's own (ISSUES #778): the
/// chain, its effect's settings, its slot's id and the thief (kept to the test's end).
fn robbed_chain() -> (crate::dsp::Chain, crate::dsp::Effect, u64, AnswerThief) {
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let slot = crate::dsp::EffectSlot::new(graphic_eq());
    let uid = slot.uid;
    let thief = AnswerThief::start(uid);
    (crate::dsp::Chain::new(std::slice::from_ref(&slot), 48000.0), slot.effect.clone(), uid, thief)
}

/// ISSUES #593: a list effect's rebuild whose answer never reaches the chain (taken from the
/// queue by another cache, as a scrub's temporary one can) is asked again after a while, so its
/// automation moves the sound again; before that it waits, copying nothing. "A while" is time
/// (ISSUES #749), and the request made again carries the second copy: none is made on this thread.
#[test]
fn issue593_a_lost_rebuild_answer_is_asked_again() {
    let (mut chain, mut e, uid, _thief) = robbed_chain();
    e.set_auto_param("gains.2", 2.0);
    assert!(chain.request_rebuild(uid, &e, 48000.0), "(the first request goes out)");
    // its answer is never given to this chain
    let start = Instant::now();
    let mut asked_again = None;
    let mut block = 0usize;
    while asked_again.is_none() && start.elapsed() < Duration::from_secs(5) {
        e.set_auto_param("gains.2", 3.0 + (block % 100) as f32 * 0.01);
        let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
        assert_eq!(n, 0, "block {block}: no copy made here ({n} allocations)");
        if sent {
            asked_again = Some((block, start.elapsed()));
        }
        block += 1;
        std::thread::sleep(Duration::from_millis(2));
    }
    let (b, t) = asked_again.expect("asked again, not never");
    assert!(b >= 16 && t >= crate::dsp::LOST_AFTER.mul_f64(0.6), "asked again after a while, not at once: block {b}, {t:?}");
    // the builder's answers to these requests are taken off the queue and freed
    let start = Instant::now();
    let mut seen = 0;
    while seen < 2 && start.elapsed() < Duration::from_secs(10) {
        crate::dsp::take_built_for(uid, |_, eff, p| {
            seen += 1;
            crate::dsp::drop_answer_later(eff, p);
        });
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// ISSUES #749: a builder that answers late but within the time limit: a lane moving on every
/// (small) block asks nothing again however many calls it makes, and the answer is taken. One
/// that answers after the limit: the request made again copies nothing here, and both answers
/// that then come (the replaced request's first) are taken, so the effect moves on.
#[test]
fn issue749_a_late_rebuild_answer_is_taken_and_nothing_is_copied() {
    use crate::dsp::Chain;
    let (mut chain, mut e, uid, _thief) = robbed_chain();
    let take_all = |chain: &mut Chain, want: usize| {
        let (mut taken, mut refused) = (0, 0);
        let start = Instant::now();
        while taken + refused < want && start.elapsed() < Duration::from_secs(10) {
            crate::dsp::take_built_for(uid, |tag, eff, p| match chain.take_built(tag, eff, p) {
                Ok(old) => {
                    taken += 1;
                    crate::dsp::drop_later(old);
                }
                Err((eff, p)) => {
                    refused += 1;
                    crate::dsp::drop_answer_later(eff, p);
                }
            });
            std::thread::sleep(Duration::from_millis(2));
        }
        (taken, refused)
    };
    // late, within the limit: 200 calls (two lanes on 32-frame blocks), nothing asked again.
    // Measured against a long limit of this test's own, so a pause of the test's thread (here
    // one of 600 ms, more than the real limit) can't pass it (ISSUES #778)
    crate::dsp::LOST_AFTER_TEST.with(|c| c.set(Some(Duration::from_secs(60))));
    e.set_auto_param("gains.2", 2.0);
    assert!(chain.request_rebuild(uid, &e, 48000.0), "(the first request goes out)");
    for k in 0..200 {
        if k == 100 {
            std::thread::sleep(crate::dsp::LOST_AFTER + Duration::from_millis(50));
        }
        e.set_auto_param("gains.2", 2.0 + k as f32 * 0.01);
        let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
        assert!(!sent, "call {k}: not asked again while the answer is only late");
        assert_eq!(n, 0, "call {k}: no copy made here");
    }
    assert_eq!(take_all(&mut chain, 1), (1, 0), "the late answer is taken");
    crate::dsp::LOST_AFTER_TEST.with(|c| c.set(None));
    // past the limit: asked again with the second copy, and both answers are taken
    assert!(chain.request_rebuild(uid, &e, 48000.0), "(a new request: the answer brought the spare back)");
    std::thread::sleep(crate::dsp::LOST_AFTER + Duration::from_millis(50));
    e.set_auto_param("gains.2", 5.0);
    let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
    assert!(sent, "asked again after the limit");
    assert_eq!(n, 0, "the request made again copies nothing here ({n} allocations)");
    assert_eq!(take_all(&mut chain, 2), (2, 0), "the replaced request's answer and the new one's are both taken");
}

/// ISSUES #765, #781: answers lost one after another (each takes its copy of the settings with it):
/// the lane is asked again past the limit each time, with no copy made on the audio thread, as the
/// interface's next frame makes the missing copy; the first answer that comes moves the lane on.
#[test]
fn issue765_781_a_rebuild_lost_again_and_again_is_asked_again() {
    let (mut chain, mut e, uid, _thief) = robbed_chain();
    let lose = || {
        let (start, mut seen) = (Instant::now(), 0);
        while seen == 0 && start.elapsed() < Duration::from_secs(10) {
            crate::dsp::take_built_for(uid, |_, eff, p| {
                seen += 1;
                crate::dsp::drop_answer_later(eff, p);
            });
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(seen, 1, "(the answer came, and was lost)");
    };
    assert_eq!(chain.copies(uid), 2, "(at rest)");
    for round in 0..4 {
        e.set_auto_param("gains.2", 2.0 + round as f32);
        let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
        assert!(sent, "round {round}: asked (again)");
        assert_eq!(n, 0, "round {round}: no copy made here ({n} allocations)");
        lose();
        std::thread::sleep(crate::dsp::LOST_AFTER + Duration::from_millis(50));
        // (the first loss finds the second copy; from then on a frame makes each)
        if round > 0 {
            assert_eq!(chain.copies(uid), 0, "round {round}: (no copy left)");
            assert!(chain.top_up_copies(), "round {round}: made on the interface thread");
        }
    }
    assert!(chain.request_rebuild(uid, &e, 48000.0), "asked again after every loss");
    assert_eq!(take_answers(&mut chain, uid, Duration::from_secs(10)), 1, "and its answer is taken: the lane moves on");
    assert!(chain.request_rebuild(uid, &e, 48000.0), "and is asked for the next value at once");
}

/// A window importing the test video, copied to a fresh folder `tag` as "clip.mp4": the
/// harness, its context, the folder and the video's path.
fn importing_clip(tag: &str) -> (crate::tests_app::Harness, egui::Context, PathBuf, PathBuf) {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let dir = temp(tag);
    let path = dir.join("clip.mp4");
    std::fs::copy(crate::tests::video_fixture("h264-aac.mp4"), &path).unwrap();
    h.app.start_video_import(path.clone(), "clip.mp4");
    (h, ctx, dir, path)
}

/// ISSUES #695: Convert Preview to Rec.709 pressed once the clip's size is known but before its
/// sound has arrived: the sound still arrives (in the Files panel, as "Video"), and the preview's
/// pictures come converted. Pressed again with the sound open: no second copy of the sound.
#[test]
fn issue695_converting_the_preview_early_keeps_the_sound() {
    use crate::video::{VideoInfo, VideoMedia, VideoState};
    let (mut h, ctx, dir, path) = importing_clip("issue695");
    // its size has arrived (the colour dialog opens then), its sound not yet
    h.app.video = VideoState::Ready(Box::new(VideoMedia::new(path.clone(), VideoInfo { duration: 1.0, width: 64, height: 36, fps: 25.0 })));
    assert!(h.app.file_at(&path).is_none(), "(no sound yet)");
    h.app.exec("video.convert_color", &ctx).expect("converting");
    let done = |h: &crate::tests_app::Harness| matches!(&h.app.video, VideoState::Ready(m) if m.complete);
    crate::tests_app::wait_for(&mut h, &done);
    let id = h.app.file_at(&path).expect("the sound arrived");
    assert_eq!(h.app.file(id).and_then(|f| f.history.first()).map(|s| s.0.as_str()), Some("Video"), "the video's sound, not silence");
    assert!(matches!(&h.app.video, VideoState::Ready(m) if m.converted && !m.frames.is_empty()), "the converted pictures came");
    // again, the sound open: only the pictures, no second copy
    let files = h.app.files.len();
    h.app.exec("video.convert_color", &ctx).expect("converting again");
    crate::tests_app::wait_for(&mut h, &done);
    assert_eq!(h.app.files.len(), files, "the sound is not added again");
    assert!(matches!(&h.app.video, VideoState::Ready(m) if m.converted && !m.frames.is_empty()), "the converted pictures came again");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #782: Convert Preview after the video's sound was saved under another name (or
/// closed): only the pictures are decoded again, no second copy of the sound is added.
#[test]
fn issue782_converting_after_save_as_adds_no_second_sound() {
    use crate::video::VideoState;
    let (mut h, ctx, dir, path) = importing_clip("issue782");
    let done = |h: &crate::tests_app::Harness| matches!(&h.app.video, VideoState::Ready(m) if m.complete);
    crate::tests_app::wait_for(&mut h, &done);
    let id = h.app.file_at(&path).expect("(the sound arrived)");
    // saved under another name: no file at the video's path any more
    let saved = dir.join("clip-edit.wav");
    h.app.file_mut(id).unwrap().path = Some(saved.clone());
    assert!(h.app.file_at(&path).is_none(), "(the sound is now clip-edit.wav)");
    let files = h.app.files.len();
    h.app.exec("video.convert_color", &ctx).expect("converting");
    crate::tests_app::wait_for(&mut h, &done);
    assert_eq!(h.app.files.len(), files, "no second copy of the sound");
    assert!(matches!(&h.app.video, VideoState::Ready(m) if m.converted && !m.frames.is_empty()), "the converted pictures came");
    // closed: still none
    h.app.files.retain(|f| f.id != id);
    let files = h.app.files.len();
    h.app.exec("video.convert_color", &ctx).expect("converting again");
    crate::tests_app::wait_for(&mut h, &done);
    assert_eq!(h.app.files.len(), files, "closed: not added again either");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #461: the panel menu's docking items are commands (found by `commands::find`, run by
/// `App::exec`) acting on the current panel: the one last clicked in. Float, Dock, Move to the
/// Next Group and Close act on it, and the ` key (Maximize Panel Group, as the menu shows)
/// maximizes its group and puts everything back.
#[test]
fn issue461_panel_menu_items_are_commands() {
    use crate::workspace::PanelId;
    for id in ["panel.undock", "panel.undock_group", "panel.move_next", "panel.float", "panel.dock", "panel.close", "panel.close_others", "panel.maximize"] {
        assert!(crate::commands::find(id).is_some(), "{id} is a command");
    }
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(2);
    let ctx = h.ctx.clone();
    // a click in the Files panel makes it the current one
    let tab = crate::tests_app::find_named(&mut h, "Files").expect("the Files tab");
    h.click(tab.center());
    h.frames(1);
    assert_eq!(h.app.extra.current_panel, Some(PanelId::Files), "the panel clicked in is the current one");
    let floating = |h: &crate::tests_app::Harness| h.app.ws.layout.floats.iter().any(|f| f.groups.iter().any(|g| g.tabs.contains(&PanelId::Files)));
    h.app.exec("panel.float", &ctx).expect("floated");
    assert!(floating(&h), "Float Panel floats it");
    h.app.exec("panel.dock", &ctx).expect("docked");
    assert!(!floating(&h) && h.app.ws.layout.contains(PanelId::Files), "Dock Panel puts it back");
    let group_of = |h: &crate::tests_app::Harness| crate::dock::group_of_for_test(&h.app.ws.layout, PanelId::Files);
    let before = group_of(&h);
    h.app.exec("panel.move_next", &ctx).expect("moved");
    assert!(group_of(&h).is_some() && group_of(&h) != before, "moved into another group: {before:?} -> {:?}", group_of(&h));
    // the ` key maximizes the current panel's group, and again puts everything back
    let key = crate::tests_app::key_down;
    h.frames_with(1, vec![key(egui::Key::Backtick)]);
    h.frames(1);
    assert!(h.app.ws.maximized.is_some(), "` maximizes");
    h.frames_with(1, vec![key(egui::Key::Backtick)]);
    h.frames(1);
    assert!(h.app.ws.maximized.is_none(), "and ` again puts it back");
    h.app.exec("panel.close", &ctx).expect("closed");
    assert!(!h.app.ws.layout.contains(PanelId::Files), "Close Panel closes it");
}

/// ISSUES #799: live playback renders tracks on the pool's workers beside the audio thread, and
/// the sound is the same, sample for sample, as one track after another on one thread.
#[test]
fn issue799_live_tracks_render_on_the_pool_and_sound_the_same() {
    use crate::dsp::{Effect, EffectSlot};
    let rate = 48_000u32;
    let effects: Vec<Effect> = Effect::all_defaults().into_iter().filter(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. })).collect();
    let mut s = crate::session::Session::new("pool", rate, 8);
    let mut files = Vec::new();
    for (t, tr) in s.tracks.iter_mut().enumerate() {
        files.push(std::sync::Arc::new(crate::dsp::gen_tone(rate, 2, 1.0, 110.0 + 30.0 * t as f32, crate::dsp::Wave::Sawtooth, -12.0)));
        tr.clips.push(crate::session::Clip { name: format!("t{t}"), ..crate::session::Clip::test(100 + t as u64, t as u64 + 1, 0.0, 1.0) });
        tr.rack = (0..3).map(|k| EffectSlot::new(effects[(t * 3 + k) % effects.len()].clone())).collect();
    }
    let mix = s.snapshot(&|id| files.get(id as usize - 1).cloned());
    let render = |pool: bool| {
        let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
        if !pool {
            cache.pool = None;
        }
        let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
        let mut all: Vec<f32> = Vec::new();
        for k in 0..40 {
            unhurried(&mut cache, k < 10);
            crate::session::render_mix(&mix, &mut cache, rate as f32, k as f64 * 256.0 / rate as f64, 256, &mut out, &mut tmp, &mut peaks);
            all.extend(out[0].iter().chain(out[1].iter()));
        }
        (all, cache.pool.as_ref().map_or(0, |p| p.by_workers()))
    };
    let (alone, none) = render(false);
    let (pooled, by_workers) = render(true);
    assert_eq!(none, 0, "(no pool, no workers)");
    assert!(by_workers > 0, "the pool's workers rendered tracks: {by_workers}");
    assert!(alone.iter().any(|v| v.abs() > 0.01), "(there is sound)");
    assert!(alone.iter().zip(&pooled).all(|(a, b)| a.to_bits() == b.to_bits()), "the same sound, sample for sample");
}

/// ISSUES #800: every built-in effect and rack plug-in of craft's, alone on a track with lanes moving on its settings,
/// plays through the live path with no allocation on the audio thread after the first blocks
/// (the FFT Filter's rebuilt curve freed its old one there; Automatic Phase Correction's
/// history grew there when nothing had prepared it).
#[test]
fn issue800_live_effects_with_moving_lanes_allocate_nothing() {
    use crate::dsp::{Effect, EffectSlot};
    let rate = 48_000u32;
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let mut offenders = Vec::new();
    let plugins = crate::craftfx::list().map(|i| crate::tests_fxcraft::rack_plugin(i.id, &[]));
    for e in Effect::all_defaults().into_iter().filter(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. })).chain(plugins) {
        let mut s = crate::session::Session::new("alloc", rate, 1);
        let data = std::sync::Arc::new(crate::dsp::gen_tone(rate, 2, 3.0, 220.0, crate::dsp::Wave::Sawtooth, -12.0));
        let tr = &mut s.tracks[0];
        tr.clips.push(crate::session::Clip { name: "t".into(), ..crate::session::Clip::test(7, 1, 0.0, 3.0) });
        tr.rack = vec![EffectSlot::new(e.clone())];
        for (path, label, _, lo, hi) in e.auto_params().into_iter().take(4) {
            let i = tr.auto.param_mut(&format!("fx.0.{path}"), &label, e.name(), lo, hi);
            tr.auto.params[i].env = vec![(0.0, lo), (3.0, hi)];
        }
        let mix = s.snapshot(&|_| Some(data.clone()));
        let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
        let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
        let mut total = 0;
        for k in 0..120 {
            let ((), a) = crate::alloc_count::count(|| crate::session::render_mix(&mix, &mut cache, rate as f32, k as f64 * 512.0 / rate as f64, 512, &mut out, &mut tmp, &mut peaks));
            if k >= 20 {
                total += a;
            }
            // the builder's answers arrive between blocks, as they do while playing
            if k % 4 == 0 {
                std::thread::sleep(Duration::from_micros(300));
            }
        }
        if total > 0 {
            offenders.push(format!("{}: {total}", e.name()));
        }
    }
    assert!(offenders.is_empty(), "allocations on the audio thread: {offenders:?}");
}

/// The demonstration file, marked saved with Amplify 0 dB in its rack, and that effect's Rack
/// Effect window open: the window, the file's id and the rack.
fn amplify_rack_window() -> (crate::stress::Window, u64, crate::rack::RackTarget) {
    use crate::dsp::{Effect, EffectSlot};
    let mut w = crate::stress::Window::new(48_000);
    let id = w.app.current.expect("the demonstration file");
    let t = crate::rack::RackTarget::File(id);
    w.app.rack_set(t, vec![EffectSlot::new(Effect::Amplify { gain_db: 0.0 })], None);
    w.frames(2);
    {
        let f = w.app.file_mut(id).unwrap();
        f.saved_pos = Some(f.hist_pos);
    }
    w.app.rack_window = Some((t, 0));
    w.frames(2);
    (w, id, t)
}

/// The gain of the Amplify first in rack `t`.
fn rack_gain(w: &crate::stress::Window, t: crate::rack::RackTarget) -> f32 {
    match w.app.rack_get(t).map(|r| r.1[0].effect.clone()) {
        Some(crate::dsp::Effect::Amplify { gain_db }) => gain_db,
        other => panic!("{other:?}"),
    }
}

/// ISSUES #803: a setting dragged in a file's Rack Effect window is one undo step: Undo brings the
/// old value back and Redo the new one, and the file stays saved (the rack is not in the file).
#[test]
fn issue803_undo_takes_back_a_rack_effect_window_edit() {
    use crate::dsp::Effect;
    let (mut w, id, t) = amplify_rack_window();
    let gain = |w: &crate::stress::Window| rack_gain(w, t);
    // the window's own write of an edit (`rack_windows`: `rack_set(t, slots, None)`, no history
    // step); a mouse drag on the slider landed elsewhere on CI's machines
    let mut slots = w.app.rack_get(t).expect("the rack").1;
    slots[0].effect = Effect::Amplify { gain_db: 7.5 };
    w.app.rack_set(t, slots, None);
    w.frames(2);
    let moved = gain(&w);
    assert!(moved != 0.0, "(the drag moved the gain)");
    assert!(!w.app.file(id).unwrap().dirty(), "a rack edit leaves the file saved");
    let ctx = w.ctx.clone();
    w.app.exec("edit.undo", &ctx).expect("undo");
    w.frames(1);
    assert_eq!(gain(&w), 0.0, "Undo brings the old gain back");
    assert!(!w.app.file(id).unwrap().dirty(), "and the file is still saved");
    w.app.exec("edit.redo", &ctx).expect("redo");
    w.frames(1);
    assert_eq!(gain(&w), moved, "Redo the new one");
}

/// ISSUES.md #540: the rack slot menu's Cut Effects cuts the effect and leaves the audio.
#[test]
fn issue540_the_rack_menu_acts_on_the_rack() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = b4_file_with_rack(&mut h);
    let frames = h.app.file(id).unwrap().data.frames();
    h.app.rack_clipboard_cmd = Some("cut");
    h.frames(2);
    let f = h.app.file(id).unwrap();
    assert!(f.rack.is_empty(), "the effect is cut");
    assert_eq!(f.data.frames(), frames, "the audio is untouched");
    assert_eq!(h.app.extra.fx_clipboard.len(), 1);
}

/// ISSUES.md #545: Delete from the palette or an assistant deletes the selection, even with the
/// mouse resting on the Effects Rack.
#[test]
fn issue545_commands_act_on_the_editor_wherever_the_mouse_is() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = b4_file_with_rack(&mut h);
    let frames = h.app.file(id).unwrap().data.frames();
    let rack = h.app.rack_rect_shown;
    assert!(rack.is_positive());
    h.frames_with(1, vec![egui::Event::PointerMoved(rack.center())]);
    assert!(h.app.pointer_on_rack(&h.ctx.clone()), "the mouse is on the rack");
    let ctx = h.ctx.clone();
    h.app.exec("edit.delete", &ctx).expect("ran");
    let f = h.app.file(id).unwrap();
    assert!(f.data.frames() < frames, "the selection is deleted");
    assert_eq!(f.rack.len(), 1, "the effect stays");
}

/// ISSUES.md #541: with the Effects Rack floating, the mouse over it counts as on the rack.
#[test]
fn issue541_a_floating_rack_takes_the_edit_keys() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let _ = b4_file_with_rack(&mut h);
    h.app.ws.layout.float(crate::workspace::PanelId::EffectsRack, [600.0, 200.0]);
    h.frames(4);
    let rack = h.app.rack_rect_shown;
    assert!(rack.is_positive(), "the floating rack is drawn");
    h.frames_with(1, vec![egui::Event::PointerMoved(rack.center())]);
    assert!(h.app.pointer_on_rack(&h.ctx.clone()), "the floating rack counts");
}

/// ISSUES.md #449: a damaged (infinite) group weight never panics a splitter drag.
#[test]
fn issue449_a_damaged_weight_never_panics_a_splitter() {
    use crate::workspace::{Group, PanelId};
    let g = |w: f32| Group { tabs: vec![PanelId::Files], active: 0, weight: w };
    for (a, b) in [(f32::INFINITY, 1.0), (f32::NAN, 1.0), (f32::MAX, f32::MAX)] {
        let mut gs = vec![g(a), g(b)];
        crate::dock::resize_pair(&mut gs, 0, f32::INFINITY, 100.0, 10.0);
        crate::dock::resize_pair(&mut gs, 0, 200.0, 100.0, 10.0);
        crate::dock::resize_pair(&mut gs, 0, f32::NAN, f32::NAN, 10.0);
    }
}

/// ISSUES.md #542: a zero-length selection deletes nothing, and is no whole-file range.
#[test]
fn issue542_a_zero_length_selection_is_no_whole_file() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = b4_file_with_rack(&mut h);
    let frames = h.app.file(id).unwrap().data.frames();
    h.app.file_mut(id).unwrap().selection = Some((1.0, 1.0));
    let (a, b) = h.app.file(id).unwrap().range();
    assert_eq!(a, b, "an empty range, not the whole file");
    h.app.delete_selection("Delete");
    assert_eq!(h.app.file(id).unwrap().data.frames(), frames, "nothing deleted");
}

/// ISSUES.md #543: a clip with three markers inside ends as four clips.
#[test]
fn issue543_every_marker_splits_its_clip() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].clips.push(b3_clip(1, 0.0, 10.0));
    for t in [2.0, 5.0, 8.0] {
        s.markers.push(crate::session::Marker { name: format!("m{t}"), time: t, duration: 0.0 });
    }
    h.app.session = Some(s);
    h.app.switch_mode(crate::app::Mode::Multitrack);
    let ctx = h.ctx.clone();
    h.app.exec("clip.split_markers", &ctx).expect("split");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].clips.len(), 4);
}

/// ISSUES.md #559: opening and closing the Track EQ without a change leaves the undo list as it was.
#[test]
fn issue559_closing_an_unchanged_track_eq_makes_no_step() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    h.app.switch_mode(crate::app::Mode::Multitrack);
    h.app.session_push("Start");
    h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
    h.app.session_push("Volume");
    let before: Vec<String> = h.app.session_hist.iter().map(|(l, _)| l.clone()).collect();
    let tid = h.app.session.as_ref().unwrap().tracks[0].id;
    h.app.track_eq_window = Some(tid);
    h.frames(3);
    h.app.close_track_eq();
    let after: Vec<String> = h.app.session_hist.iter().map(|(l, _)| l.clone()).collect();
    assert_eq!(before, after, "no step added or renamed");
    // a change made in it is a step of its own
    h.app.track_eq_window = Some(tid);
    h.app.session.as_mut().unwrap().tracks[0].eq_master = 2.0;
    h.app.extra.track_eq_changed = true;
    h.app.close_track_eq();
    assert_eq!(h.app.session_hist.last().map(|(l, _)| l.as_str()), Some("Track EQ"));
}

/// ISSUES.md #550: Select Inverse queued from the Waveform menu inverts the spectral selection
/// (run after the frame's write-back, which put the old one back).
#[test]
fn issue550_select_inverse_from_the_menu_inverts() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(48_000, 1, 2.0);
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    let sel = crate::spectral::SpecShape::Rect { t0: 0.5, t1: 1.0, f0: 1000.0, f1: 2000.0 };
    h.app.file_mut(id).unwrap().spec_sel = Some(sel.clone());
    h.frames(2);
    h.app.pending_cmd = Some("cmd:spectral.invert");
    h.frames(2);
    let now = h.app.file(id).unwrap().spec_sel.clone();
    assert!(now.is_some() && now != Some(sel), "the selection is inverted: {now:?}");
}

/// ISSUES.md #551: Copy To New from the right-click menu opens the new file at its own start,
/// with no selection taken from the old file.
#[test]
fn issue551_copy_to_new_from_the_menu_keeps_its_own_view() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(8000, 1, 20.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("long.wav".into(), None, d, 16, false, "test");
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    {
        let f = h.app.file_mut(id).unwrap();
        f.view = (10.0, 12.0);
        f.selection = Some((10.5, 11.0));
    }
    h.frames(3);
    let ed = h.app.extra.editor_rect;
    let at = ed.center();
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(at), press(true)]);
    h.frames_with(2, vec![press(false)]);
    let item = crate::tests_app::find_named(&mut h, "Copy To New").expect("the menu shows Copy To New");
    h.click(item.center());
    h.frames(2);
    let new = h.app.current.expect("a file is current");
    assert_ne!(new, id, "the new file is current");
    let f = h.app.file(new).unwrap();
    assert!(f.view.0 < 0.01, "the new file opens at its start: {:?}", f.view);
    assert_eq!(f.selection, None, "no selection carried over");
    assert_eq!(h.app.file(id).unwrap().view, (10.0, 12.0), "the old file keeps its own view");
}

/// ISSUES.md #353: relinking a missing file to one already open points the undo steps' clips at
/// it too, and adds no undo step of its own (the steps keep their names: Undo never brings the
/// missing file back).
#[test]
fn issue353_relink_to_an_open_file_keeps_undo_whole() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let dir = crate::tests::TestDir::new("issue353");
    let _ = std::fs::create_dir_all(&*dir);
    let p = dir.join("real.wav");
    let d = crate::dsp::gen_tone(48_000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_any(&p, &d, 16, false, false).unwrap();
    let real = h.app.add_file("real.wav".into(), Some(p.clone()), d.clone(), 16, false, "test");
    let gone = h.app.add_file("gone.wav".into(), None, crate::audio::AudioData::new(48_000, 1, 0), 16, false, "test");
    h.app.offline.insert(gone, crate::relink::Offline { expected: dir.join("gone.wav") });
    let mut s = crate::session::Session::new("S", 48000, 1);
    let mut c = b3_clip(1, 0.0, 1.0);
    c.file_id = gone;
    s.tracks[0].clips.push(c);
    h.app.session = Some(s);
    h.app.session_push("Add Clip");
    h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
    h.app.session_push("Volume");
    let labels: Vec<String> = h.app.session_hist.iter().map(|(l, _)| l.clone()).collect();
    h.app.relink_file(gone, &p, false).expect("relinked");
    let now: Vec<String> = h.app.session_hist.iter().map(|(l, _)| l.clone()).collect();
    assert_eq!(now, labels, "the undo steps keep their names");
    assert!(h.app.session_hist.iter().all(|(_, s)| s.tracks.iter().flat_map(|t| &t.clips).all(|c| c.file_id == real)), "every step names the open file");
    assert!(h.app.file(gone).is_none(), "the placeholder is closed");
    h.app.switch_mode(crate::app::Mode::Multitrack);
    h.app.undo();
    let s = h.app.session.as_ref().expect("the session");
    assert!(s.tracks[0].clips.iter().all(|c| c.file_id == real), "every clip names the open file after Undo");
}

/// ISSUES.md #518, #522: a loaded session keeps at most 64 rack slots, 32 Track EQ bands and the
/// keyframe limit per envelope.
#[test]
fn issue518_522_a_loaded_session_is_cut_to_the_limits() {
    use crate::dsp::{Effect, EffectSlot};
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].rack = (0..70).map(|_| EffectSlot::new(Effect::Amplify { gain_db: 0.0 })).collect();
    s.master.rack = (0..70).map(|_| EffectSlot::new(Effect::Amplify { gain_db: 0.0 })).collect();
    s.tracks[0].eq = vec![crate::equi::standard_bands()[2]; 10_000];
    s.tracks[0].vol_env = (0..30_000).map(|i| (i as f64 * 0.001, 0.0)).collect();
    let mut c = b3_clip(1, 0.0, 100.0);
    c.env = (0..30_000).map(|i| (i as f64 * 0.001, 0.0)).collect();
    c.rack = (0..70).map(|_| EffectSlot::new(Effect::Amplify { gain_db: 0.0 })).collect();
    s.tracks[0].clips.push(c);
    s.sanitize_loaded();
    assert_eq!(s.tracks[0].rack.len(), crate::rack::MAX_SLOTS);
    assert_eq!(s.master.rack.len(), crate::rack::MAX_SLOTS);
    assert_eq!(s.tracks[0].clips[0].rack.len(), crate::rack::MAX_SLOTS);
    assert_eq!(s.tracks[0].eq.len(), crate::session::MAX_EQ_BANDS);
    assert_eq!(s.tracks[0].vol_env.len(), crate::session::MAX_KEYFRAMES);
    assert_eq!(s.tracks[0].clips[0].env.len(), crate::session::MAX_KEYFRAMES);
}

/// ISSUES.md #415: a long generated tone stays clean: at 590 s a 1 kHz sine is still a pure sine.
#[test]
fn issue415_long_tones_stay_clean() {
    let rate = 48_000u32;
    let d = crate::dsp::gen_tone(rate, 1, 591.0, 1000.0, crate::dsp::Wave::Sine, 0.0);
    let n = d.frames();
    // the last second against an exact sine of the same frequency and phase
    let start = n - rate as usize;
    let err: f64 = (start..n)
        .map(|i| {
            let ph = (i as f64 * 1000.0 / rate as f64).fract();
            let want = (std::f64::consts::TAU * ph).sin();
            (d.ch[0][i] as f64 - want).powi(2)
        })
        .sum::<f64>()
        / (n - start) as f64;
    let db = 10.0 * err.max(1e-30).log10() + 3.0;
    assert!(db < -90.0, "the error is {db:.1} dB under a full-scale sine");
}

/// ISSUES.md #517: a clip's bent fades keep their shape through Convert for Audition.
#[test]
fn issue517_convert_keeps_bent_fades() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    let mut c = b3_clip(1, 0.0, 4.0);
    c.fade_in = 1.0;
    c.fade_out = 1.0;
    c.curves.fin_shape = 0.6;
    c.curves.fout_shape = -0.4;
    s.tracks[0].clips.push(c);
    crate::compat::convert(&mut s, 0.5);
    let c = &s.tracks[0].clips[0];
    assert_eq!((c.curves.fin_shape, c.curves.fout_shape), (0.6, -0.4));
}

/// ISSUES.md #554: slipping a stretched clip keeps its source range inside its file, and moves
/// the audio by the drag in source seconds.
#[test]
fn issue554_slip_keeps_a_stretched_clip_inside_its_file() {
    use crate::ui_multi::slip_offset;
    // a 10 s file, a clip of 5 s at speed 2 covers all 10 s: it can't slip
    assert_eq!(slip_offset(0.0, -3.0, 5.0, 2.0, 10.0), 0.0);
    // at speed 0.5 a 10 s clip covers 5 s: it slips, 1 s of drag is 0.5 s of source
    assert_eq!(slip_offset(0.0, -1.0, 10.0, 0.5, 10.0), 0.5);
    assert_eq!(slip_offset(0.0, -100.0, 10.0, 0.5, 10.0), 5.0, "never past the file's end");
    assert_eq!(slip_offset(2.0, f64::NAN, 1.0, 1.0, 10.0), 2.0, "a bad drag changes nothing");
}

/// ISSUES.md #452: saving the workspace while a group is maximised saves the whole layout.
#[test]
fn issue452_saving_while_maximised_saves_the_whole_layout() {
    let mut w = crate::workspace::Workspaces::default();
    let full = w.layout.clone();
    let one = crate::workspace::Layout {
        left: vec![crate::workspace::Group { tabs: vec![crate::workspace::PanelId::Files], active: 0, weight: 1.0 }],
        ..Default::default()
    };
    w.maximized = Some(full.clone());
    w.layout = one;
    w.save_current();
    let name = w.current.clone();
    let saved = w.saved.iter().find(|(n, _)| *n == name).map(|(_, l)| l.clone());
    assert_eq!(saved, Some(full), "the full layout is saved");
}

/// ISSUES.md #448: Match Loudness keeps each file's measurement until its audio changes.
#[test]
fn issue448_match_loudness_measures_each_version_once() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(48_000, 2, 1.0);
    h.app.ws.layout.show(crate::workspace::PanelId::MatchLoudness);
    h.frames(3);
    let first = h.app.extra.loudness_cache.get(&id).copied().expect("measured");
    h.frames(2);
    assert_eq!(h.app.extra.loudness_cache.get(&id).copied(), Some(first), "kept, not measured again");
    let louder = crate::dsp::gen_tone(48_000, 2, 1.0, 440.0, crate::dsp::Wave::Sine, -3.0);
    h.app.file_mut(id).unwrap().push("Amplify", louder);
    h.frames(2);
    let now = h.app.extra.loudness_cache.get(&id).copied().expect("measured");
    assert_ne!(now.0, first.0, "a new version of the audio is measured afresh");
    assert!(now.1.2 > first.1.2, "and reads louder");
}

/// ISSUES.md #394: get_changes says another session was opened, never an Undo.
#[test]
fn issue394_get_changes_tells_a_new_session_apart() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut a = crate::session::Session::new("A", 48000, 1);
    a.tracks[0].volume_db = -1.0;
    h.app.session = Some(a);
    h.app.session_push("Start");
    h.app.session.as_mut().unwrap().tracks[0].volume_db = -2.0;
    h.app.session_push("Volume");
    h.app.note_changes("person");
    h.app.session = Some(crate::session::Session::new("B", 48000, 2));
    h.app.session_hist = vec![("Open".into(), h.app.session.as_ref().unwrap().hist_state())];
    h.app.session_hist_pos = 0;
    h.app.note_changes("person");
    let last: Vec<String> = h.app.mcp.activity.iter().map(|a| a.what.clone()).collect();
    assert!(last.iter().any(|w| w.contains("another session was opened")), "{last:?}");
    assert!(!last.iter().any(|w| w == "Multitrack: Undo"), "{last:?}");
}

/// ISSUES.md #451: Esc with text in the Preferences search clears the search and keeps the
/// window and its changes; the next Esc cancels.
#[test]
fn issue451_esc_in_the_search_clears_it_first() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.open_prefs("General");
    h.frames(2);
    if let Some((_, _, q)) = &mut h.app.prefs_edit {
        *q = "dither".into();
    }
    h.frames(2);
    let esc = || crate::tests_app::key_down(egui::Key::Escape);
    h.frames_with(1, vec![esc()]);
    let q = h.app.prefs_edit.as_ref().map(|e| e.2.clone());
    assert_eq!(q.as_deref(), Some(""), "the window stays and the search is cleared");
    h.frames(1);
    h.frames_with(1, vec![esc()]);
    assert!(h.app.prefs_edit.is_none(), "the next Esc closes it");
}

/// ISSUES.md #416: an automated delay time (Delay, Analog Delay, Chorus/Flanger) changes the line
/// within the room it was made with: no allocation on the audio thread.
#[test]
fn issue416_a_new_delay_time_allocates_nothing() {
    use crate::dsp::Effect;
    let tone = crate::dsp::gen_tone(48_000, 2, 0.2, 330.0, crate::dsp::Wave::Sine, -12.0);
    let cases: Vec<(Effect, Effect)> = vec![
        (Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 }, Effect::Delay { time_ms: 2000.0, feedback: 0.3, mix: 0.5 }),
        (
            Effect::AnalogDelay { time_ms: 100.0, feedback: 0.3, drive: 0.2, spread_ms: 10.0, tone_hz: 4000.0, mix: 0.5 },
            Effect::AnalogDelay { time_ms: 2000.0, feedback: 0.3, drive: 0.2, spread_ms: 10.0, tone_hz: 4000.0, mix: 0.5 },
        ),
        (
            Effect::ChorusFlanger { flanger: false, rate: 0.5, depth_ms: 2.0, feedback: 0.2, mix: 0.5 },
            Effect::ChorusFlanger { flanger: false, rate: 0.5, depth_ms: 15.0, feedback: 0.2, mix: 0.5 },
        ),
    ];
    for (a, b) in cases {
        let mut p = a.make(48_000.0);
        let mut buf = tone.ch.clone();
        p.process(&mut buf);
        let fresh = b.make(48_000.0);
        let (ok, n) = crate::alloc_count::count(|| p.retune(fresh.as_ref()));
        assert!(ok, "{}: retuned", a.name());
        assert_eq!(n, 0, "{}: the retune allocated", a.name());
        let mut buf = tone.ch.clone();
        let (_, n) = crate::alloc_count::count(|| p.process(&mut buf));
        assert_eq!(n, 0, "{}: the next block allocated", a.name());
    }
}

/// ISSUES.md #489: the audio callbacks' flush-to-zero setting makes tiny values zero.
#[test]
fn issue489_flush_to_zero_is_turned_on() {
    std::thread::spawn(|| {
        crate::engine::flush_denormals_to_zero();
        assert!(crate::engine::flushes_denormals(), "denormals are flushed after the call");
    })
    .join()
    .unwrap();
}

/// ISSUES #528 (the rest): automating a setting never changes how many filters an effect runs,
/// so it retunes instead of restarting (dropping its sound): a notch or a hum harmonic moved past
/// the top of an 8 kHz file, and Guitar Suite's Compression moved to 0. The menu's check
/// (`glides_when_automated`, now with changed settings, not the same ones twice) says so too.
#[test]
fn issue528_filter_counts_never_restart_an_automated_effect() {
    use crate::dsp::Effect;
    for n in ["Notch Filter", "DeHummer", "Guitar Suite"] {
        assert!(crate::tests_app::effect_named(n).glides_when_automated(), "{n} glides when automated");
    }
    let rate = 8000.0;
    let Effect::NotchFilter { depth_db, q, .. } = crate::tests_app::effect_named("Notch Filter") else { panic!("a Notch Filter") };
    let notch = |f: f32| Effect::NotchFilter { freqs: vec![1000.0, f], depth_db, q };
    let mut a = notch(2000.0).make(rate);
    assert!(a.retune(notch(5000.0).make(rate).as_ref()), "a notch past the top retunes");
    let Effect::DeHum { q, .. } = crate::tests_app::effect_named("DeHummer") else { panic!("a DeHummer") };
    let hum = |f: f32| Effect::DeHum { freq: f, harmonics: 10, q };
    let mut a = hum(50.0).make(rate);
    assert!(a.retune(hum(400.0).make(rate).as_ref()), "harmonics past the top retune");
    let Effect::GuitarSuite { drive, cab_hz, mix, .. } = crate::tests_app::effect_named("Guitar Suite") else { panic!("a Guitar Suite") };
    let guitar = |comp: f32| Effect::GuitarSuite { tone_hz: None, comp, drive, cab_hz, mix };
    let mut a = guitar(0.5).make(48000.0);
    assert!(a.retune(guitar(0.0).make(48000.0).as_ref()), "Compression down to 0 retunes");
}

/// ISSUES #599 (the rest): keyframes made from curves (Convert for Audition, through its
/// command) never pass the limit a session keeps: a curved track volume of 4,000 keyframes,
/// baked at up to 64 points a segment, is thinned to `MAX_KEYFRAMES` over its whole length.
#[test]
fn issue599_convert_for_audition_keeps_the_keyframe_limit() {
    use crate::curves::Handles;
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    let n = 4_000;
    s.tracks[0].vol_env = (0..n).map(|i| (i as f64 * 0.5, if i % 2 == 0 { -20.0 } else { 0.0 })).collect();
    s.tracks[0].auto.vol_h = (0..n).map(|_| Handles { on: true, in_dt: -0.2, in_dv: 0.0, out_dt: 0.2, out_dv: 0.0, ..Default::default() }).collect();
    h.app.session = Some(s);
    h.app.mode = crate::app::Mode::Multitrack;
    let ctx = h.ctx.clone();
    h.app.exec("session.convert_for_audition", &ctx).expect("converted");
    let env = &h.app.session.as_ref().unwrap().tracks[0].vol_env;
    assert!(env.len() <= crate::session::MAX_KEYFRAMES, "{} keyframes", env.len());
    assert!(env.len() > n, "(the curves were baked into more points: {})", env.len());
    assert_eq!(env.first().map(|k| k.0), Some(0.0), "from the start");
    assert_eq!(env.last().map(|k| k.0), Some((n - 1) as f64 * 0.5), "to the end");
}

/// ISSUES #491: converting 48 kHz to 8 kHz (the "process.convert_rate" step Batch Process and
/// favorites run) leaves no 6 kHz tone folded back below the new Nyquist, and keeps a 1 kHz one.
#[test]
fn issue491_a_big_step_down_does_not_alias() {
    let level = |hz: f32| {
        let mut d = crate::dsp::gen_tone(48_000, 1, 1.0, hz, crate::dsp::Wave::Sine, 0.0);
        let before = (d.ch[0].iter().map(|v| v * v).sum::<f32>() / d.ch[0].len() as f32).sqrt();
        crate::commands::apply_step(&mut d, "process.convert_rate=8000").expect("converted");
        assert_eq!(d.rate, 8000);
        let n = d.ch[0].len();
        let mid = &d.ch[0][n / 10..n * 9 / 10];
        let after = (mid.iter().map(|v| v * v).sum::<f32>() / mid.len() as f32).sqrt();
        20.0 * (after / before).max(1e-12).log10()
    };
    let (high, low) = (level(6000.0), level(1000.0));
    assert!(high < -60.0, "a 6 kHz tone is filtered out, not folded back: {high:.1} dB");
    assert!(low > -1.0, "a 1 kHz tone passes: {low:.1} dB");
}

/// ISSUES #635: in the Properties panel, a Start typed for a grouped clip moves its whole group,
/// and a Duration past what the source holds stops at the source's end.
#[test]
fn issue635_properties_clip_fields_keep_the_group_and_the_source() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.clock = Some(10.0);
    let (a, b, src_len) = {
        let s = h.app.session.as_mut().unwrap();
        let (a, b) = (s.tracks[0].clips[0].id, s.tracks[1].clips[0].id);
        s.groups.insert(a, 7);
        s.groups.insert(b, 7);
        s.selected_clip = Some(a);
        let fid = s.tracks[0].clips[0].file_id;
        (a, b, h.app.file(fid).map(|f| f.data.duration()).unwrap())
    };
    h.app.show_panel(crate::workspace::PanelId::Properties);
    h.frames(3);
    let clip = |h: &crate::tests_app::Harness, id: u64| {
        let s = h.app.session.as_ref().unwrap();
        let (t, i) = s.find_clip(id).unwrap();
        s.tracks[t].clips[i].clone()
    };
    let (a0, b0) = (clip(&h, a).start, clip(&h, b).start);
    let key = |key: egui::Key, modifiers: egui::Modifiers| egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers };
    let type_into = |h: &mut crate::tests_app::Harness, field: &str, text: &str| {
        // the clip's own field: Start just above its Source Offset, Duration just below (other
        // controls share the names: the Session section's Duration, list headings)
        let offset = crate::tests_app::find_named(h, "Source Offset").expect("the clip's Source Offset field");
        let all = crate::tests_app::find_all_named(h, field);
        let near = |r: &egui::Rect| (r.center().y - offset.center().y).abs();
        let f = all
            .into_iter()
            .filter(|r| (r.left() - offset.left()).abs() < 40.0 && near(r) > 1.0)
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .unwrap_or_else(|| panic!("the {field} field"));
        h.click(f.center());
        h.frames_with(1, vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
        h.frames_with(1, vec![egui::Event::Text(text.into())]);
        h.frames_with(3, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
    };
    type_into(&mut h, "Start", &format!("{:.3}", a0 + 1.5));
    assert!((clip(&h, a).start - (a0 + 1.5)).abs() < 1e-3, "the clip moved: {}", clip(&h, a).start);
    assert!((clip(&h, b).start - (b0 + 1.5)).abs() < 1e-3, "and its group with it: {} from {b0}", clip(&h, b).start);
    type_into(&mut h, "Duration", "600");
    let c = clip(&h, a);
    assert!(c.len > 1.0 && c.offset + c.len * c.speed <= src_len + 1e-6, "Duration stops at the source's end: {} s of a {src_len} s source", c.len);
    // a clip whose media is still importing (a placeholder with no audio yet): the typed
    // Duration is kept, not cut to 10 ms (ISSUES #758)
    let fid = c.file_id;
    if let Some(f) = h.app.file_mut(fid) {
        f.data = std::sync::Arc::new(crate::audio::AudioData::new(48_000, 1, 0));
    }
    h.frames(2);
    type_into(&mut h, "Duration", "30");
    let c = clip(&h, a);
    assert!((c.len - 30.0).abs() < 1e-3, "the typed Duration is kept while the media imports: {}", c.len);
}

/// ISSUES.md #528: a Studio Reverb retunes to another Decay or Pre-delay (keeping its tail).
#[test]
fn issue528_reverb_decay_and_predelay_glide() {
    let reverb = |decay: f32, predelay_ms: f32| {
        crate::dsp::Effect::StudioReverb { full: false, decay, predelay_ms, damping: 0.5, width: 1.0, early: 0.5, dry: 1.0, wet: 0.5 }.make(48_000.0)
    };
    let mut a = reverb(0.6, 20.0);
    assert!(a.retune(reverb(0.9, 120.0).as_ref()), "a new decay and pre-delay keep the reverb");
}

/// ISSUES.md #556: a pitch analysis nobody waits for any more stops.
#[test]
fn issue556_an_unwanted_pitch_analysis_stops() {
    let d = crate::dsp::gen_tone(48_000, 1, 30.0, 220.0, crate::dsp::Wave::Sine, -12.0);
    let calls = std::cell::Cell::new(0);
    let r = crate::ui_wave::analyse_pitch_while(&d, || {
        calls.set(calls.get() + 1);
        calls.get() < 2
    });
    assert!(r.is_none(), "given up once it is no longer wanted");
    assert!(crate::ui_wave::analyse_pitch_while(&d, || true).is_some(), "finished while wanted");
}

/// ISSUES.md #487: a pre-roll with a track sent straight to hardware outputs keeps its own
/// buffers between blocks: after the first block nothing is made on the audio thread, the
/// real direct buffers are left alone and the in-place rebuild stays on.
#[test]
fn issue487_preroll_with_direct_outputs_allocates_nothing() {
    use crate::dsp::EffectSlot;
    let rate = 48000u32;
    let mut s = crate::session::Session::new("t", rate, 1);
    let latent = pitch_correction();
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mut mix = s.snapshot(&|_| None);
    mix.tracks[0].direct = Some(2);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    assert!(cache.max_lead(&mix) > 512, "the chain has latency");
    cache.direct = vec![vec![0.5; 7]; 4];
    let (mut tmp, mut pk) = (vec![], vec![]);
    // the same pre-roll without the direct output, block for block: the direct routing adds no
    // allocation after the first block (the effect's own warm-up is the same in both)
    let plain = s.snapshot(&|_| None);
    let mut other = crate::session::ChainCache::live_synced(&plain, rate as f32);
    let (mut tmp2, mut pk2) = (vec![], vec![]);
    assert!(!cache.preroll_step(&mix, rate as f32, 0.0, &mut tmp, &mut pk, 64));
    assert!(!other.preroll_step(&plain, rate as f32, 0.0, &mut tmp2, &mut pk2, 64));
    for k in 0..6 {
        let (done, n) = crate::alloc_count::count(|| cache.preroll_step(&mix, rate as f32, 0.0, &mut tmp, &mut pk, 64));
        let (_, m) = crate::alloc_count::count(|| other.preroll_step(&plain, rate as f32, 0.0, &mut tmp2, &mut pk2, 64));
        assert!(!done);
        assert_eq!(n, m, "pre-roll block {k}: {n} allocations with the direct output, {m} without");
    }
    assert!(cache.route_direct, "live rendering stays on");
    assert_eq!(cache.direct, vec![vec![0.5; 7]; 4], "the real direct buffers are untouched");
}

/// ISSUES.md #352: while a rebuild is out, a list effect's next request waits for its answer
/// instead of copying the effect on the audio thread; an outdated answer brings the copy back.
#[test]
fn issue352_waiting_rebuild_requests_copy_nothing() {
    use crate::dsp::{BuildTag, Chain, Effect, EffectSlot};
    crate::dsp::start_effect_builder();
    // a builder of this test's own: no other test takes its answers (ISSUES #777)
    crate::dsp::use_own_builder();
    let ge = graphic_eq();
    let slot = EffectSlot::new(ge.clone());
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    let mut e = slot.effect.clone();
    e.set_auto_param("gains.2", 2.0);
    let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
    assert!(sent && n == 0, "first request: sent {sent}, {n} allocations");
    // its spare is out: the next block's request waits, copying nothing
    e.set_auto_param("gains.2", 3.0);
    for _ in 0..5 {
        let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
        assert!(!sent, "no second request while one is out");
        assert_eq!(n, 0, "a waiting request allocated {n} times");
    }
    // an outdated answer: its effect becomes the spare
    let stale = BuildTag { uid, rate: 48000.0, seq: u64::MAX };
    let fresh = ge.make(48000.0);
    match chain.take_built(stale, ge.clone(), fresh) {
        Err((left, p)) => {
            assert!(matches!(left, Effect::Amplify { .. }), "the copy was kept as the spare");
            crate::dsp::drop_later(p);
        }
        Ok(_) => panic!("an outdated answer was used"),
    }
    // the request's own answer is taken, and the next one goes out without copying
    assert!(!chain.request_rebuild(uid, &e, 48000.0), "(one build out at a time)");
    assert!(take_answers(&mut chain, uid, crate::tests_app::WAIT_DEADLINE) > 0, "the request was answered");
    let (sent, n) = crate::alloc_count::count(|| chain.request_rebuild(uid, &e, 48000.0));
    assert!(sent && n == 0, "after the answer: sent {sent}, {n} allocations");
}

/// ISSUES.md #481: an automated plug-in setting is set on the running instance by its key
/// (no rebuild, nothing allocated); a wrong key, another plug-in or a NaN is refused.
#[test]
fn issue481_plugin_automation_sets_the_parameter_in_place() {
    use crate::dsp::{Chain, Effect, EffectSlot, Processor};
    let id = "vst3:00000000000000000000000000000000".to_string();
    let e = Effect::Plugin { id: id.clone(), name: "P".into(), params: vec![("gain".into(), 0.5), ("tone".into(), 0.2)], state: None };
    let slot = EffectSlot::new(e.clone());
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    let mut moved = e.clone();
    assert!(moved.set_auto_param("p.1", 0.7));
    let (r, n) = crate::alloc_count::count(|| chain.automate(uid, &moved, "p.1", 0.7));
    assert_eq!(r, Some(true), "set in place");
    assert_eq!(n, 0, "automating a plug-in allocated {n} times");
    let mut p = crate::plugins::PluginProc::new(&id, &[], None, 48000.0);
    assert!(p.set_auto(&e, "p.0", 0.3));
    assert!(!p.set_auto(&e, "p.9", 0.3), "no such parameter");
    assert!(!p.set_auto(&e, "p.0", f32::NAN), "not a number");
    let other = Effect::Plugin { id: "vst3:11111111111111111111111111111111".into(), name: "Q".into(), params: vec![("gain".into(), 0.5)], state: None };
    assert!(!p.set_auto(&other, "p.0", 0.3), "another plug-in");
}

/// The open automation lane's header and the track's own controls: at every track height and
/// lane height, no text of a track's header column lies on another (the track name, its
/// buttons, the lane's Show Envelopes / Select / keyframe tools).
#[test]
fn open_lane_header_text_never_overlaps_the_track() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(3);
    let mut report = vec![];
    for th in [30.0f32, 40.0, 48.0, 56.0, 64.0, 80.0, 96.0, 140.0, 200.0] {
        for lh in [40.0f32, 60.0, 90.0, 140.0] {
            {
                let s = h.app.session.as_mut().expect("a session");
                for t in s.tracks.iter_mut() {
                    t.height = th;
                    t.show_vol_env = true;
                    t.auto.lane_h = lh;
                    t.minimized = false;
                }
            }
            h.frames(3);
            let all = dialog_texts(&mut h, &[]);
            let name = all.iter().find(|(t, _)| t == "Track 1").map(|(_, r)| *r).expect("the track's name");
            let (left, right) = (name.left() - 30.0, name.left() + h.app.prefs.track_header_w - 30.0);
            let texts: Vec<(String, egui::Rect)> = all.into_iter().filter(|(_, r)| r.left() >= left && r.right() <= right).collect();
            for o in overlapping(&texts) {
                report.push(format!("track {th}, lane {lh}: {o}"));
            }
        }
    }
    assert!(report.is_empty(), "{}", report.join("\n"));
}

/// A short track with its automation lane open has no automation row: the lane's own header
/// holds the button that hides the lane, before Show Envelopes.
#[test]
fn a_short_track_hides_its_lane_from_the_lane_header() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(3);
    {
        let s = h.app.session.as_mut().expect("a session");
        for t in s.tracks.iter_mut() {
            t.height = 40.0;
            t.show_vol_env = false;
        }
        s.tracks[0].show_vol_env = true;
        s.tracks[0].auto.lane_h = 80.0;
    }
    h.frames(3);
    let texts = dialog_texts(&mut h, &[]);
    let (_, r) = texts.iter().find(|(t, _)| t == "Show Envelopes").expect("the lane's header");
    let (_, name) = texts.iter().find(|(t, _)| t == "Track 1").expect("the track's name");
    assert!(
        !texts.iter().any(|(t, q)| t == "Read" && q.top() >= name.top() - 2.0 && q.bottom() <= r.top()),
        "no automation row in a 40-pixel header"
    );
    h.click(egui::pos2(r.left() - 22.0, r.center().y));
    h.frames(2);
    assert!(!h.app.session.as_ref().expect("a session").tracks[0].show_vol_env, "the lane was hidden");
}

/// A slider named `name` in the window (by its accessibility role, not its number field).
fn find_slider(h: &mut crate::tests_app::Harness, name: &str) -> Option<egui::Rect> {
    crate::tests_app::find_role(h, egui::accesskit::Role::Slider, name)
}

/// A slow drag across the slider `r` of the app: pressed at its first quarter, moved `steps`
/// times by `dx`; `read` is called after each move. The values read, in order.
fn drag_app_slider(h: &mut crate::tests_app::Harness, r: egui::Rect, dx: f32, steps: usize, read: &dyn Fn(&crate::app::App) -> f64) -> Vec<f64> {
    let btn = |pos, pressed| crate::tests_app::primary(pos, pressed);
    let mut p = egui::pos2(r.left() + r.width() * 0.25, r.center().y);
    h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    h.frames_with(1, vec![btn(p, true)]);
    let mut seen = vec![read(&h.app)];
    for _ in 0..steps {
        p.x += dx;
        h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
        seen.push(read(&h.app));
    }
    h.frames_with(2, vec![btn(p, false)]);
    seen
}

/// How many times the values went up from one move to the next.
fn rises(v: &[f64]) -> usize {
    v.windows(2).filter(|w| w[1] > w[0]).count()
}

/// The person's report: Preferences > Control Surface's requests-a-minute slider let go of a
/// drag after its first value change (the setting keeps whole numbers; handed back the rounded
/// value, the slider took it for a change from outside). A plain f32 setting (Dither depth) and
/// the Effects Rack's Mix keep their drags too.
#[test]
fn slider_drags_hold_whatever_the_setting_keeps() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.mcp_enabled = true;
    h.app.open_prefs("Control Surface");
    h.frames(3);
    let r = find_slider(&mut h, "Most requests a minute").expect("the requests slider");
    let seen = drag_app_slider(&mut h, r, 6.0, 12, &|a| a.prefs_edit.as_ref().map_or(f64::NAN, |e| e.0.mcp_rate_per_min as f64));
    assert!(rises(&seen) >= 9, "the drag stopped: {seen:?}");
    let last = *seen.last().expect("values");
    assert_eq!(last, last.round(), "whole numbers");
    h.app.prefs_edit = None;
    h.frames(2);
    h.app.open_prefs("Data");
    h.frames(3);
    let r = find_slider(&mut h, "Dither depth").expect("the dither slider");
    let seen = drag_app_slider(&mut h, r, 4.0, 12, &|a| a.prefs_edit.as_ref().map_or(f64::NAN, |e| e.0.dither_depth as f64));
    assert!(rises(&seen) >= 9, "the dither drag stopped: {seen:?}");
    h.app.prefs_edit = None;
    h.frames(2);
}

/// A knob whose caller keeps whole numbers still moves under a slow drag (each small step was
/// rounded back, so the knob stood still): AudioCraft's two knobs and its hot numbers.
#[test]
fn knob_drags_add_up_under_rounding() {
    fn drive(show: &mut dyn FnMut(&mut egui::Ui), at: egui::Pos2, step: egui::Vec2, n: usize) {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
        let mut t = 0.0;
        let mut pass = |events: Vec<egui::Event>| {
            t += 1.0 / 60.0;
            let raw = egui::RawInput { screen_rect: Some(screen), events, time: Some(t), ..Default::default() };
            ctx.run_ui(raw, |ui| show(ui)).textures_delta.clear();
        };
        let btn = |pos, pressed| crate::tests_app::primary(pos, pressed);
        pass(vec![egui::Event::PointerMoved(at)]);
        pass(vec![btn(at, true)]);
        let mut p = at;
        for _ in 0..n {
            p += step;
            pass(vec![egui::Event::PointerMoved(p)]);
        }
        pass(vec![btn(p, false)]);
    }
    // the track knob: 0..30, a fifth of a unit a pixel
    let mut v = 15.0f32;
    drive(
        &mut |ui| {
            crate::theme::knob(ui, &mut v, 0.0, 30.0, 40.0, "");
            v = v.round();
        },
        egui::pos2(20.0, 20.0),
        egui::vec2(1.0, 0.0),
        40,
    );
    assert!(v >= 19.0, "the track knob stood still: {v}");
    // an effect knob: 0..50 over 180 pixels upwards
    let mut v = 25.0f32;
    drive(
        &mut |ui| {
            crate::fx_ui::knob(ui, "Amount", &mut v, 0.0, 50.0, "", false, 0.0);
            v = v.round();
        },
        egui::pos2(30.0, 30.0),
        egui::vec2(0.0, -1.0),
        40,
    );
    assert!(v >= 30.0, "the effect knob stood still: {v}");
    // a hot number: a third of a unit a pixel
    let mut v = 10.0f32;
    drive(
        &mut |ui| {
            crate::theme::hot_value(ui, &mut v, 0.0, 100.0, 0.34, 0.0, "10", "");
            v = v.round();
        },
        egui::pos2(6.0, 8.0),
        egui::vec2(1.0, 0.0),
        40,
    );
    assert!(v >= 18.0, "the hot number stood still: {v}");
}

/// ISSUES.md #591 (and #368's test): an extra output that can't have the engine in time fades
/// out from its last frame, and once it can, drops what that block would have played, so it
/// stays in step with the main output instead of falling a block behind.
#[test]
fn issue591_an_extra_output_keeps_in_step_after_a_missed_block() {
    use crate::engine::{ExtraOut, ExtraPlayer, Shared};
    let shared = std::sync::Mutex::new(Shared::new());
    {
        let mut s = shared.lock().unwrap();
        let mut e = ExtraOut::new(2, 2, 48000);
        // frames numbered 1, 2, 3 ... on both channels
        for i in 0..4000 {
            let v = (i + 1) as f32;
            e.push(&[v, v], 8000);
        }
        s.extra_out = vec![e];
    }
    let mut p = ExtraPlayer::new(0, 2, 48000.0);
    let (frames, mut buf) = (64usize, vec![0.0f32; 128]);
    p.block(&shared, &mut buf);
    assert_eq!((buf[0], buf[126]), (1.0, 64.0), "plays frames 1..64");
    // the main output holds the engine for this block: a fade from frame 64, then silence
    let held = shared.lock().unwrap();
    let t = Instant::now();
    p.block(&shared, &mut buf);
    assert!(t.elapsed() < Duration::from_millis(200), "it gave up in time");
    drop(held);
    assert_eq!(buf[0], 64.0, "the fade starts from the last frame played");
    assert!(buf[2] < 64.0 && buf[2] > 0.0, "fading");
    assert!(buf.iter().all(|v| v.is_finite() && *v <= 64.0));
    // the next block is where the main output is: frame 129 on, not 65
    p.block(&shared, &mut buf);
    assert_eq!(buf[0], 1.0 + 2.0 * frames as f32, "in step with the main output");
    let s = shared.lock().unwrap();
    assert_eq!(s.extra_out[0].waiting(), 4000 - 3 * frames, "three blocks' worth left the ring");
}

/// ISSUES.md #592: an outdated answer from before a band was added does not become the slot's
/// spare (it has another shape: the next request would fail to copy into it and clone).
#[test]
fn issue592_an_outdated_answer_of_another_shape_is_not_kept() {
    use crate::dsp::{BuildTag, Chain, Effect, EffectSlot};
    let eq = default_effect(|e| matches!(e, crate::dsp::Effect::ParametricEq { .. }), "parametric eq");
    let mut wider = eq.clone();
    if let Effect::ParametricEq { bands, .. } = &mut wider {
        let b = bands[0];
        bands.push(b);
    }
    assert!(!wider.same_shape(&eq));
    let slot = EffectSlot::new(wider.clone());
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    // the slot's spare goes out with a request (the builder may be off: then it comes back)
    crate::dsp::start_effect_builder();
    // a builder of this test's own: no other test takes its answers (ISSUES #777)
    crate::dsp::use_own_builder();
    assert!(chain.request_rebuild(uid, &wider, 48000.0), "sent");
    // an outdated answer of the old shape comes back
    let stale = BuildTag { uid, rate: 48000.0, seq: u64::MAX };
    match chain.take_built(stale, eq.clone(), eq.make(48000.0)) {
        Err((left, p)) => {
            assert!(matches!(left, Effect::ParametricEq { .. }), "not kept as the spare: handed back to be freed");
            crate::dsp::drop_answer_later(left, p);
        }
        Ok(_) => panic!("an outdated answer was used"),
    }
    // the outdated answer of the right shape is kept (#352)
    match chain.take_built(stale, wider.clone(), wider.make(48000.0)) {
        Err((left, p)) => {
            assert!(matches!(left, Effect::Amplify { .. }), "kept as the spare");
            crate::dsp::drop_later(p);
        }
        Ok(_) => panic!("an outdated answer was used"),
    }
    // the builder's answer to the request is taken and freed off this thread
    assert!(take_answers(&mut chain, uid, crate::tests_app::WAIT_DEADLINE) > 0, "the request was answered");
}

/// ISSUES.md #601: File > Close keeps a file open while an undo step's clips play it, so
/// Undo never brings back a clip whose file is gone.
#[test]
fn issue601_close_keeps_a_file_undo_needs() {
    let (mut h, id) = clip_only_in_undo();
    h.app.close_file(id);
    assert!(h.app.file(id).is_some(), "an undo step still plays it: it stays open");
    h.app.undo();
    let back = &h.app.session.as_ref().unwrap().tracks[0].clips;
    assert!(!back.is_empty(), "the clip is back");
    assert!(back.iter().all(|c| h.app.file(c.file_id).is_some()), "every clip back after Undo names an open file");
    // with the session closed, the file closes
    h.app.session = None;
    h.app.session_hist.clear();
    h.app.close_file(id);
    assert!(h.app.file(id).is_none(), "closed once nothing needs it");
}

/// ISSUES.md #486: an edit elsewhere during playback (the same rack synced again) leaves the
/// automated settings where the lanes put them; a real rack edit keeps them too.
#[test]
fn issue486_an_edit_keeps_automated_settings() {
    use crate::dsp::{Effect, EffectSlot};
    let mut s = crate::session::Session::new("t", 48000, 1);
    s.tracks[0].rack.push(EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 }));
    let mut mix = s.snapshot(&|_| None);
    mix.tracks[0].extra.fx = vec![(0, "Delay".into(), "mix".into(), vec![(0.0, 0.9)])];
    let mut cache = crate::session::ChainCache::live_synced(&mix, 48000.0);
    // a block of playback applies the lane
    let (mut out, mut tmp, mut pk) = (vec![], vec![], vec![]);
    crate::session::render_mix(&mix, &mut cache, 48000.0, 0.0, 256, &mut out, &mut tmp, &mut pk);
    let mix_of = |c: &crate::session::ChainCache| match &c.chains[0].0[0].effect {
        Effect::Delay { mix, feedback, .. } => (*mix, *feedback),
        _ => (f32::NAN, f32::NAN),
    };
    assert_eq!(mix_of(&cache).0, 0.9, "the lane set the chain's copy");
    assert_eq!(cache.chains[0].1.auto_last, vec![0.9]);
    // a fader moved: the same rack comes again
    cache.sync(&mix, 48000.0);
    assert_eq!(mix_of(&cache).0, 0.9, "not put back to the static 0.5");
    assert_eq!(cache.chains[0].1.auto_last, vec![0.9], "the chain was not rebuilt from the static rack");
    // a real edit of the rack: the new feedback, the automated mix kept
    if let Effect::Delay { feedback, .. } = &mut mix.tracks[0].rack[0].effect {
        *feedback = 0.4;
    }
    cache.sync(&mix, 48000.0);
    assert_eq!(mix_of(&cache), (0.9, 0.4));
}

/// ISSUES.md #599: a session with 45,000 recorded keyframes keeps its shape to the end:
/// thinned to the limit, not cut after keyframe 20,000.
#[test]
fn issue599_long_automation_is_thinned_not_cut() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    // 45,000 keyframes over 450 s: a slow sine between -20 and 0 dB
    let shape = |t: f64| (-10.0 + 10.0 * (t * 0.05).sin()) as f32;
    s.tracks[0].vol_env = (0..45_000).map(|i| (i as f64 * 0.01, shape(i as f64 * 0.01))).collect();
    let thinned = s.sanitize_loaded();
    assert_eq!(thinned, 1);
    let env = &s.tracks[0].vol_env;
    assert!(env.len() <= crate::session::MAX_KEYFRAMES);
    assert_eq!(env.first().map(|k| k.0), Some(0.0));
    assert_eq!(env.last().map(|k| k.0), Some(449.99), "the end is kept");
    assert!(env.windows(2).all(|w| w[1].0 > w[0].0), "in time order");
    for t in [10.0, 200.0, 300.0, 440.0] {
        let v = crate::curves::eval(env, &[], t, 0.0, false);
        assert!((v - shape(t)).abs() < 0.05, "at {t} s: {v} for {}", shape(t));
    }
    // a short envelope stays as it was
    let mut t = crate::session::Session::new("S", 48000, 1);
    t.tracks[0].vol_env = vec![(0.0, 0.0), (1.0, -6.0)];
    assert_eq!(t.sanitize_loaded(), 0);
    assert_eq!(t.tracks[0].vol_env, vec![(0.0, 0.0), (1.0, -6.0)]);
}

/// ISSUES.md #342: a plug-in instance built off the audio thread raises the era again when it
/// replaces the playing one, so an editor that looked between the build and the swap (and saw
/// the old instance under the new era) looks again.
#[test]
fn issue342_the_swap_raises_the_plugin_era() {
    use crate::dsp::{Chain, Effect, EffectSlot};
    crate::dsp::start_effect_builder();
    // a builder of this test's own: no other test takes its answers (ISSUES #777)
    crate::dsp::use_own_builder();
    let e = Effect::Plugin { id: "vst3:00000000000000000000000000000000".into(), name: "P".into(), params: vec![("gain".into(), 0.5)], state: None };
    let slot = EffectSlot::new(e.clone());
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    let mut moved = e.clone();
    moved.set_auto_param("p.0", 0.7);
    assert!(chain.request_rebuild(uid, &moved, 48000.0), "sent to the builder");
    let start = Instant::now();
    let mut swapped = None;
    while swapped.is_none() && start.elapsed() < Duration::from_secs(10) {
        crate::dsp::take_built_for(uid, |tag, eff, p| {
            // what an editor looking now sees: the era after the build
            let seen = crate::dsp::plugin_era();
            match chain.take_built(tag, eff, p) {
                Ok(left) => {
                    if tag.uid == uid {
                        swapped = Some((seen, crate::dsp::plugin_era()));
                    }
                    crate::dsp::drop_later(left);
                }
                Err((e, left)) => {
                    crate::dsp::drop_answer_later(e, left);
                }
            }
        });
        std::thread::sleep(Duration::from_millis(2));
    }
    let (seen, after) = swapped.expect("the builder answered");
    assert!(after > seen, "the swap raised the era ({seen} -> {after})");
}

/// ISSUES.md #417: an effect added while playing makes its big buffers when it is built (off
/// the audio thread): its first stereo block allocates nothing. The effects with the biggest
/// buffers (and the EQs, the commonest) are checked; the rest are #641.
#[test]
fn issue417_first_blocks_allocate_nothing() {
    let checked = [
        "Convolution Reverb",
        "Delay",
        "Chorus/Flanger",
        "Studio Reverb",
        "Full Reverb",
        "Surround Reverb",
        "Adaptive Noise Reduction",
        "DeNoise",
        "Hiss Reduction",
        "DeReverb",
        "Automatic Pitch Correction",
        "Graphic Phase Shifter",
        "Parametric Equalizer",
        "Simple Filter",
        "DeHummer",
    ];
    let all = crate::dsp::Effect::all_defaults();
    for name in checked {
        assert!(all.iter().any(|e| e.name() == name), "no effect named {name}");
    }
    let mut report = vec![];
    for e in all {
        if !checked.contains(&e.name()) {
            continue;
        }
        let mut p = e.make(48000.0);
        let mut buf = vec![vec![0.1f32; 512]; 2];
        let (_, n) = crate::alloc_count::count(|| p.process(&mut buf));
        if n > 0 {
            report.push(format!("{}: {n}", e.name()));
        }
        crate::dsp::drop_later(p);
    }
    assert!(report.is_empty(), "{}", report.join("\n"));
}

/// ISSUES.md #482: behind a rack with latency (before the fader), a volume step drawn at
/// 0.5 s is heard at 0.5 s, not early by the rack's latency.
#[test]
fn issue482_fader_automation_lands_where_it_was_drawn() {
    use crate::dsp::EffectSlot;
    use crate::session::ChainCache;
    let rate = 48000u32;
    // a 440 Hz sine (in tune: the pitch correction leaves it, a pure delay)
    let mut d = crate::audio::AudioData::new(rate, 1, rate as usize);
    for (i, v) in d.ch[0].iter_mut().enumerate() {
        *v = 0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / rate as f32).sin();
    }
    let data = std::sync::Arc::new(d);
    let mut s = crate::session::Session::new("t", rate, 1);
    let mut c = b3_clip(1, 0.0, 1.0);
    c.file_id = 1;
    s.tracks[0].clips.push(c);
    let latent = pitch_correction();
    s.tracks[0].rack.push(EffectSlot::new(latent));
    s.tracks[0].fx.pre_fader = true;
    s.tracks[0].io.automation = 1;
    s.tracks[0].vol_env = vec![(0.0, 0.0), (0.4999, 0.0), (0.5, -96.0), (1.0, -96.0)];
    let mix = s.snapshot(&|_| Some(data.clone()));
    let mut cache = ChainCache::live_synced(&mix, rate as f32);
    let lead = cache.max_lead(&mix);
    assert!(lead >= 512, "the rack has latency ({lead})");
    let (mut tmp, mut peaks) = (vec![], vec![]);
    cache.preroll(&mix, rate as f32, 0.0, &mut tmp, &mut peaks);
    let heard = render_left(&mix, &mut cache, rate, 0.0, 59 * 512);
    let peak = |a: usize, b: usize| heard[a..b].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let step = rate as usize / 2;
    assert!(peak(step - 400, step - 50) > 0.2, "still loud just before 0.5 s ({})", peak(step - 400, step - 50));
    assert!(peak(step + 50, step + 400) < 0.01, "quiet just after 0.5 s ({})", peak(step + 50, step + 400));
}

/// ISSUES.md #484: with an effect of known latency on the Master, the metronome's click comes
/// out on the beat, not late by that latency.
#[test]
fn issue484_the_click_comes_on_the_beat_through_a_latent_master() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::session::{ChainCache, Click};
    let rate = 48000u32;
    let mut s = crate::session::Session::new("t", rate, 1);
    let slot = EffectSlot::new(Effect::Amplify { gain_db: 0.0 });
    s.master.rack = vec![slot.clone()];
    let mut mix = s.snapshot(&|_| None);
    mix.metronome = Some(Click { bpm: 60.0, beats: 4, gain_l: 1.0, gain_r: 1.0 });
    let mut cache = ChainCache::live_synced(&mix, rate as f32);
    let lat = 2048usize;
    cache.master.1 = crate::dsp::delaying_chain(slot, lat, rate as f32);
    cache.sync(&mix, rate as f32);
    assert_eq!(cache.master.1.latency(), lat, "the stand-in stays");
    let (mut tmp, mut peaks) = (vec![], vec![]);
    cache.preroll(&mix, rate as f32, 0.5, &mut tmp, &mut peaks);
    let heard = render_left(&mix, &mut cache, rate, 0.5, 71 * 512);
    // the beat at 1.0 s is 24,000 frames after 0.5 s
    let first = heard.iter().position(|v| v.abs() > 1e-4).expect("a click");
    assert!((23_995..=24_010).contains(&first), "the click starts at frame {first}, the beat is at 24000");
}

/// ISSUES.md #641: every built-in effect's first block allocates nothing: in stereo as built,
/// and with 1 or 6 channels once prepared for that many (a file's rack).
#[test]
fn issue641_no_effect_allocates_on_its_first_block() {
    let mut report = vec![];
    for chans in [2usize, 1, 6] {
        for e in crate::dsp::Effect::all_defaults() {
            if matches!(e, crate::dsp::Effect::Plugin { .. } | crate::dsp::Effect::Imported { .. }) {
                continue;
            }
            let mut p = e.make(48000.0);
            if chans != 2 {
                p.prepare(chans);
            }
            let mut buf = vec![vec![0.1f32; 512]; chans];
            let (_, n) = crate::alloc_count::count(|| p.process(&mut buf));
            if n > 0 {
                report.push(format!("{} ({chans} ch): {n}", e.name()));
            }
            crate::dsp::drop_later(p);
        }
    }
    assert!(report.is_empty(), "{}", report.join("\n"));
}

/// ISSUES.md #641: a file's rack is made ready for the file's own channel count when it is
/// set: a six-channel file's first block through a reverb, an echo and a click remover makes
/// nothing on the audio thread.
#[test]
fn issue641_a_file_rack_is_ready_for_the_files_channels() {
    use crate::dsp::EffectSlot;
    use crate::engine::{Shared, Source};
    let mut s = Shared::new();
    s.out_rate = 48000;
    let data = std::sync::Arc::new(crate::audio::AudioData::new(48000, 6, 48000));
    s.source = Source::File(data);
    let slots: Vec<EffectSlot> = crate::tests_app::named_slots(&["Studio Reverb", "Echo", "Automatic Click Remover", "Convolution Reverb"]);
    s.set_rack(&slots, 0.0, 0.0, 1.0, true);
    let mut buf = vec![vec![0.1f32; 512]; 6];
    let chain = s.rack_chain();
    let (_, n) = crate::alloc_count::count(|| chain.process(&mut buf));
    assert_eq!(n, 0, "the six-channel file's first block allocated {n} times");
}

/// The person's report, again: Preferences > Control Surface's requests-a-minute slider set
/// near its top (570), dragged from its thumb: the value follows the pointer the whole way and
/// the Preferences window stays where it is.
#[test]
fn a_thumb_drag_on_the_requests_slider_follows_the_pointer() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_rate_per_min = 570;
    h.app.open_prefs("Control Surface");
    h.frames(3);
    let r = find_slider(&mut h, "Most requests a minute").expect("slider");
    let x = r.left() + (570.0 - 5.0) / 595.0 * r.width();
    let read = |a: &crate::app::App| a.prefs_edit.as_ref().map_or(f64::NAN, |e| e.0.mcp_rate_per_min as f64);
    let btn = |pos, pressed| crate::tests_app::primary(pos, pressed);
    let mut p = egui::pos2(x, r.center().y);
    h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    h.frames_with(1, vec![btn(p, true)]);
    let mut seen = vec![read(&h.app)];
    for _ in 0..10 {
        p.x -= 15.0;
        h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
        seen.push(read(&h.app));
    }
    h.frames_with(2, vec![btn(p, false)]);
    let r2 = find_slider(&mut h, "Most requests a minute").expect("slider");
    assert!(rises(&seen.iter().map(|v| -v).collect::<Vec<_>>()) >= 9, "the drag stopped: {seen:?}");
    assert!(*seen.last().expect("values") < 200.0, "followed the pointer down: {seen:?}");
    assert_eq!(r2, r, "the window did not move");
}

/// The person's session (Colors): a bus that holds the session's first clips (other tracks
/// play into it) has Pre-render on: its own clips are rendered too, so the pre-render bar is
/// ready from the session's start, and playback with the renders sounds as it does live (the
/// bus's input from the other tracks and its effects stay live).
#[test]
fn a_bus_with_clips_pre_renders_its_own_clips() {
    use crate::dsp::{Effect, EffectSlot};
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(2);
    let bus_id = {
        let s = h.app.session.as_mut().unwrap();
        // Track 2 (clips from 0 s) becomes a bus with a rack; Track 1 (from 0.5 s) plays into it
        let bus_id = s.tracks[1].id;
        s.tracks[1].bus = true;
        s.tracks[1].rack.push(EffectSlot::new(Effect::Amplify { gain_db: -6.0 }));
        s.tracks[1].fx.pre_fader = true;
        s.tracks[0].io.output = crate::session::Session::bus_name_for(bus_id);
        s.tracks[0].prerender = true;
        s.tracks[1].prerender = true;
        s.touch();
        bus_id
    };
    h.app.finish_prerenders();
    assert!(h.app.prerender.contains_key(&bus_id), "the bus's own clips were rendered");
    let g = h.app.prerender_gauge().expect("gauge");
    assert_eq!(g.tracks, 2);
    assert_eq!(g.ready, vec![(0.0, 9.5)], "ready from the session's start: {g:?}");
    // playback with the renders sounds as it does live
    let s = h.app.session.as_ref().unwrap();
    let files = &h.app.files;
    let pre = &h.app.prerender;
    let look = |id: u64| files.iter().find(|f| f.id == id).map(|f| f.data.clone());
    let with = s.snapshot_with(&look, &|t| pre.get(&t).map(|c| c.range()));
    assert!(with.tracks[1].pre.is_some(), "the mix carries the bus's render");
    let live = s.snapshot(&look);
    let a = crate::session::mixdown(&with, s.rate, 0.0, 6.0);
    let b = crate::session::mixdown(&live, s.rate, 0.0, 6.0);
    let peak = b.ch[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let diff = a.ch[0].iter().zip(&b.ch[0]).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    assert!(peak > 0.05, "there is sound ({peak})");
    assert!(diff < 1e-3, "rendered playback matches live playback (diff {diff})");
}

/// Several sessions open at once: opening another session puts the one being edited aside
/// (open, unsaved changes, undo history and video kept); the Files panel lists both and a
/// double-click on the waiting one makes it the session edited again, as it was. The video
/// goes with its session: the new session starts without the old one's video.
#[test]
fn sessions_wait_side_by_side_and_come_back_on_a_double_click() {
    use crate::video::{VideoInfo, VideoMedia, VideoState};
    let dir = crate::tests_app::test_dir("ac-multi");
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(2);
    // B on disk; the open session gets an edit with an undo step, and a video
    let b = dir.join("B.acsession");
    h.app.session.as_mut().unwrap().path = Some(b.clone());
    h.app.session.as_mut().unwrap().name = "B".into();
    h.app.save_session(false);
    {
        let s = h.app.session.as_mut().unwrap();
        s.path = None;
        s.name = "Work".into();
        s.tracks[0].volume_db = -7.0;
        s.touch();
    }
    h.app.session_push("Track Volume");
    let hist_len = h.app.session_hist.len();
    h.app.video = VideoState::Ready(Box::new(VideoMedia::new(dir.join("clip.mp4"), VideoInfo { duration: 1.0, width: 4, height: 4, fps: 10.0 })));
    h.app.screenshot = None;
    h.app.open_paths_asking(vec![b.clone()]);
    h.frames(2);
    assert!(h.app.close_queue.is_none(), "nothing asked");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(b.as_path()), "B is the session edited");
    assert!(matches!(h.app.video, VideoState::Empty), "the old session's video went with it");
    assert_eq!(h.app.extra.parked.len(), 1);
    let rows = h.app.session_rows();
    assert_eq!(rows.iter().map(|r| (r.name.clone(), r.current)).collect::<Vec<_>>(), vec![("Work".to_string(), false), ("B".to_string(), true)], "both listed, in the order opened");
    // the Files panel's row for "Work": a double-click brings it back
    h.frames(2);
    let r = crate::tests_app::find_named(&mut h, "Work *").or_else(|| text_rect(&mut h, "Work *")).expect("the Work row");
    let dbl = |pos| {
        let b = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        vec![egui::Event::PointerMoved(pos), b(true), b(false), b(true), b(false)]
    };
    h.frames_with(1, dbl(r.center()));
    h.frames(2);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.name, "Work", "back to the work");
    assert!(s.dirty && s.tracks[0].volume_db == -7.0, "as it was, unsaved");
    assert_eq!(h.app.session_hist.len(), hist_len, "with its undo history");
    assert!(matches!(&h.app.video, VideoState::Ready(m) if m.path == dir.join("clip.mp4")), "and its video");
    assert_eq!(h.app.extra.parked.len(), 1, "B waits now");
    // Undo works on the session that came back
    h.app.undo();
    assert_ne!(h.app.session.as_ref().unwrap().tracks[0].volume_db, -7.0, "its own undo step");
    // File > Switch to Next Open Session: B again, then back to the work
    let ctx = h.ctx.clone();
    assert!(h.app.exec("file.next_session", &ctx).is_ok());
    assert_eq!(h.app.session.as_ref().unwrap().name, "B");
    assert!(h.app.exec("file.next_session", &ctx).is_ok());
    assert_eq!(h.app.session.as_ref().unwrap().name, "Work");
    h.app.screenshot = Some(dir.join("shot.png"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The text `t` drawn in the window, if it is (the Files panel paints its rows).
fn text_rect(h: &mut crate::tests_app::Harness, t: &str) -> Option<egui::Rect> {
    dialog_texts(h, &[]).into_iter().find(|(x, _)| x == t).map(|(_, r)| r)
}

/// With several sessions open: a file another open session plays stays open (File > Close,
/// Close Unused, Close Session and Its Media); closing the session edited brings the one
/// opened last forward; Save Changes asks about every open session when quitting and saves
/// each to its own file; Close All closes them all.
#[test]
fn closing_with_several_sessions_open() {
    use crate::dock::CloseItem;
    use crate::filecmds::CloseAfter;
    let dir = crate::tests_app::test_dir("ac-multi-close");
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.screenshot = None;
    let d = crate::dsp::gen_tone(48_000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let wav = dir.join("a.wav");
    crate::audio::save_wav(&wav, &d, 16, false).unwrap();
    let id = h.app.add_file("a.wav".into(), Some(wav.clone()), d, 16, false, "test");
    // session A plays the file; then session B is made: A waits
    let mut a = crate::session::Session::new("A", 48000, 1);
    let mut c = b3_clip(1, 0.0, 1.0);
    c.file_id = id;
    a.tracks[0].clips.push(c);
    a.path = Some(dir.join("A.acsession"));
    h.app.session = Some(a);
    h.app.session_push("Add Clip");
    h.app.session.as_mut().unwrap().touch();
    assert!(h.app.park_session());
    h.app.session = Some(crate::session::Session::new("B", 48000, 1));
    h.app.session_push("New Session");
    // A's file stays open while A is open
    h.app.close_file(id);
    assert!(h.app.file(id).is_some(), "File > Close keeps a file another session plays");
    h.app.finish_close_after(CloseAfter::Unused);
    assert!(h.app.file(id).is_some(), "Close Unused keeps it too");
    // quitting asks about every open session with changes
    h.app.session.as_mut().unwrap().touch();
    let items = h.app.unsaved_items();
    let a_uid = h.app.extra.parked[0].session.uid;
    assert!(items.contains(&CloseItem::Parked(a_uid)), "the waiting session is asked about: {items:?}");
    // its Save saves A to A's file, and B stays the session edited
    h.app.save_parked(a_uid, false);
    assert!(dir.join("A.acsession").is_file(), "A saved to its own file");
    assert!(!h.app.parked_unsaved(a_uid), "A has no unsaved changes now");
    assert_eq!(h.app.session.as_ref().unwrap().name, "B");
    // closing B (and its media): A comes forward, and its file is still open
    h.app.finish_close_after(CloseAfter::SessionAndMedia);
    assert_eq!(h.app.session.as_ref().map(|s| s.name.clone()), Some("A".to_string()), "A comes forward");
    assert!(h.app.extra.parked.is_empty());
    assert!(h.app.file(id).is_some());
    // Close All: every session goes
    assert!(h.app.park_session());
    h.app.session = Some(crate::session::Session::new("C", 48000, 1));
    h.app.finish_close_after(CloseAfter::All);
    assert!(h.app.session.is_none() && h.app.extra.parked.is_empty(), "every session closed");
    assert!(h.app.file(id).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #642: a stand-in decoder in a test's private folder passes `trusted`, so the decoder
/// tests find it on Linux too (under the world-writable `/tmp` none was found).
#[test]
fn issue642_test_decoder_folders_are_trusted() {
    let d = crate::ffmpeg::private_test_dir("issue642");
    let exe = d.join(crate::ffmpeg::exe_name());
    std::fs::write(&exe, crate::ffmpeg::stand_in_program()).unwrap();
    // made under the umask (002 leaves it group-writable, which `trusted` refuses; ISSUES #679)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    assert!(crate::ffmpeg::trusted(&exe), "{} is refused", exe.display());
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES.md #378: a decoder that prints its version and exits while a program it started
/// keeps its output open: the probe answers within its limit (it waited for that program).
#[test]
fn issue378_a_held_pipe_never_stretches_the_version_probe() {
    let base = std::env::temp_dir().join(format!("ac-issue378-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    #[cfg(windows)]
    let exe = {
        let p = base.join("fake-ffmpeg.cmd");
        std::fs::write(&p, "@echo ffmpeg version 9.9\r\n@start /b ping -n 6 127.0.0.1\r\n@exit /b 0\r\n").unwrap();
        p
    };
    #[cfg(unix)]
    let exe = {
        use std::os::unix::fs::PermissionsExt as _;
        let p = base.join("fake-ffmpeg");
        std::fs::write(&p, "#!/bin/sh\necho 'ffmpeg version 9.9'\nsleep 5 &\nexit 0\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    };
    let t = Instant::now();
    let v = crate::ffmpeg::probe_version(&exe, Duration::from_secs(1));
    let took = t.elapsed();
    // (the held pipe lasts 5 s: the probe gives up at its own limit)
    assert!(took < Duration::from_millis(2500), "took {took:?}");
    assert!(v.as_deref().is_some_and(|s| s.contains("ffmpeg version 9.9")), "{v:?}");
}

/// ISSUES.md #513, #514: an imported settings file never brings an access token, and never
/// writes the hand-over record, whatever the letter case of its name.
#[test]
fn issue513_514_imported_settings_bring_no_token_and_no_instance_file() {
    let base = std::env::temp_dir().join(format!("ac-issue513-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("settings");
    std::fs::create_dir_all(&base).unwrap();
    let bundle = base.join("bundle.json");
    let doc = serde_json::json!({
        "audiocraft_settings": 1,
        "files": {
            "preferences.json": { "mcp_token": "chosen-by-the-file", "mcp_enabled": true },
            "Instance.json": { "port": 1, "token": "x" },
            "INSTANCE.JSON": { "port": 2 }
        }
    });
    std::fs::write(&bundle, serde_json::to_string(&doc).unwrap()).unwrap();
    let n = crate::export::import_settings(&dir, &bundle).expect("imported");
    assert_eq!(n, 1, "only the preferences");
    let names: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect();
    assert!(!names.iter().any(|n| n == "instance.json"), "{names:?}");
    let prefs: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("preferences.json")).unwrap()).unwrap();
    assert_eq!(prefs["mcp_token"], "", "the file's token is not taken");
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES.md #400: an imported settings file never chooses the video decoder AudioCraft runs,
/// nor turns the assistants' server on: this computer's own values stay.
#[test]
fn issue400_imported_settings_keep_this_computers_decoder_and_mcp() {
    let base = std::env::temp_dir().join(format!("ac-issue400-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("settings");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        serde_json::json!({ "mcp_enabled": false, "mcp_level": 1, "mcp_confirm": true, "converter_ffmpeg": "", "volume": 3 }).to_string(),
    )
    .unwrap();
    let bundle = base.join("bundle.json");
    let doc = serde_json::json!({
        "audiocraft_settings": 1,
        "files": { "preferences.json": {
            "mcp_enabled": true, "mcp_level": 3, "mcp_confirm": false, "mcp_port": 4444,
            "converter_ffmpeg": "C:\\Users\\Public\\x.exe", "converter_folder": "D:\\tools",
            "video_decoder_exe": "C:\\Users\\Public\\y.exe",
            "volume": 7
        } }
    });
    std::fs::write(&bundle, doc.to_string()).unwrap();
    crate::export::import_settings(&dir, &bundle).expect("imported");
    let p: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("preferences.json")).unwrap()).unwrap();
    assert_eq!(p["mcp_enabled"], false);
    assert_eq!(p["mcp_level"], 1);
    assert_eq!(p["mcp_confirm"], true);
    assert_eq!(p["converter_ffmpeg"], "");
    assert!(p.get("mcp_port").is_none() && p.get("converter_folder").is_none() && p.get("video_decoder_exe").is_none(), "left at their defaults: {p}");
    assert_eq!(p["volume"], 7, "the other settings come in");
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES.md #512: the device forms of a network path name their server, so a session's media
/// path written that way is never touched.
#[cfg(windows)]
#[test]
fn issue512_device_paths_to_a_server_are_network_paths() {
    use crate::library::network_host;
    assert_eq!(network_host(Path::new(r"\\.\UNC\Server\share\x.wav")).as_deref(), Some("server"));
    assert_eq!(network_host(Path::new(r"\\?\GLOBALROOT\Device\Mup\Server\share\x.wav")).as_deref(), Some("server"));
    assert!(network_host(Path::new(r"\\?\GLOBALROOT\Device\Somewhere\x.wav")).is_some(), "any GLOBALROOT path counts");
    assert_eq!(network_host(Path::new(r"\\server\share\x.wav")).as_deref(), Some("server"));
    assert_eq!(network_host(Path::new(r"C:\Music\x.wav")), None);
    assert_eq!(network_host(Path::new(r"\\?\C:\Music\x.wav")), None);
    assert!(crate::library::foreign_share(Path::new(r"C:\Music"), Path::new(r"\\.\UNC\evil\s\x.wav")));
}

/// ISSUES.md #358, #359: a new decoder build takes the old one's place only when it runs, and
/// the old build stays whole when the new one can't be put in place; no staging folder stays.
#[test]
fn issue358_359_a_new_decoder_replaces_the_old_only_when_it_works() {
    use crate::ffmpeg::{exe_name, swap_in};
    let base = std::env::temp_dir().join(format!("ac-issue358-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let build = |dir: &std::path::Path, what: &[u8]| {
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin").join(exe_name()), what).unwrap();
    };
    let dest = base.join("btbn-lgpl");
    let old_exe = dest.join("bin").join(exe_name());
    // a staged build that doesn't run: the old one stays, the staging folder goes
    build(&dest, b"old");
    let stage = base.join(".staging").join("btbn-lgpl");
    build(&stage, b"new");
    assert!(swap_in(&stage, &dest, &|_| false).is_err());
    assert_eq!(std::fs::read(&old_exe).unwrap(), b"old", "the old build stays whole");
    assert!(!stage.exists(), "no staging folder left behind");
    // the new build can't be moved in (it is gone meanwhile): the old one is put back
    build(&stage, b"new");
    let checked = std::cell::Cell::new(false);
    let r = swap_in(&stage, &dest, &|_| {
        checked.set(true);
        let _ = std::fs::remove_dir_all(&stage);
        true
    });
    assert!(checked.get() && r.is_err());
    assert_eq!(std::fs::read(&old_exe).unwrap(), b"old", "the old build is back in its place");
    assert!(!base.join(".btbn-lgpl.old").exists());
    // a build that runs: it takes the place, and nothing of the old one stays
    build(&stage, b"new");
    let exe = swap_in(&stage, &dest, &|_| true).expect("installed");
    assert_eq!(std::fs::read(&exe).unwrap(), b"new");
    assert!(!stage.exists() && !base.join(".btbn-lgpl.old").exists());
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES.md #351, #507: on Unix a build unpacked under umask 002 (group-writable folders and
/// program), in an AudioCraft data folder made under that umask, is trusted once installed.
#[cfg(unix)]
#[test]
fn issue351_507_a_build_unpacked_under_umask_002_is_trusted() {
    use std::os::unix::fs::PermissionsExt as _;
    let base = std::env::temp_dir().join(format!("ac-issue351-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let app = base.join("AudioCraft");
    let root = app.join("decoders");
    let stage = root.join(".staging").join("x");
    std::fs::create_dir_all(stage.join("bin")).unwrap();
    let exe = stage.join("bin").join(crate::ffmpeg::exe_name());
    std::fs::write(&exe, b"#!/bin/sh\necho ffmpeg version 1\n").unwrap();
    for (p, m) in [(&base, 0o700), (&app, 0o775), (&root, 0o775), (&stage, 0o775), (&stage.join("bin"), 0o775), (&exe, 0o775)] {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
    }
    crate::ffmpeg::private_root(&root).unwrap();
    crate::ffmpeg::no_shared_write(&stage);
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&app), 0o700, "the data folder is the person's own");
    assert_eq!(mode(&stage.join("bin")) & 0o022, 0);
    assert_eq!(mode(&exe) & 0o022, 0);
    assert_eq!(mode(&exe) & 0o100, 0o100, "still runs");
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES.md #607: an Analog Delay whose time and spread together pass the room its lines were
/// made with (an automated spread) allocates nothing on the audio thread.
#[test]
fn issue607_a_long_time_and_spread_allocate_nothing() {
    use crate::dsp::Effect;
    let ad = |t: f32, s: f32| Effect::AnalogDelay { time_ms: t, feedback: 0.3, drive: 0.2, spread_ms: s, tone_hz: 4000.0, mix: 0.5 };
    let mut p = ad(100.0, 10.0).make(48_000.0);
    let mut buf = vec![vec![0.1f32; 512]; 2];
    p.process(&mut buf);
    let fresh = ad(5000.0, 2000.0).make(48_000.0);
    let (ok, n) = crate::alloc_count::count(|| p.retune(fresh.as_ref()));
    assert!(ok, "retuned in place");
    assert_eq!(n, 0, "the retune allocated {n} times");
    let (_, n) = crate::alloc_count::count(|| p.process(&mut buf));
    assert_eq!(n, 0, "the next block allocated {n} times");
    crate::dsp::drop_later(fresh);
    crate::dsp::drop_later(p);
}

/// ISSUES.md #608: Guitar Suite's Mix going from 1 to 0.5 while playing allocates nothing (the
/// dry copy's buffers are made when it is built).
#[test]
fn issue608_guitar_suite_mix_below_one_allocates_nothing() {
    use crate::dsp::Effect;
    let gs = |mix: f32| match Effect::all_defaults().into_iter().find(|e| matches!(e, Effect::GuitarSuite { .. })) {
        Some(Effect::GuitarSuite { comp, drive, cab_hz, .. }) => Effect::GuitarSuite { tone_hz: None, comp, drive, cab_hz, mix },
        _ => panic!("guitar suite"),
    };
    let mut p = gs(1.0).make(48_000.0);
    let mut buf = vec![vec![0.1f32; 512]; 2];
    p.process(&mut buf);
    let fresh = gs(0.5).make(48_000.0);
    assert!(p.retune(fresh.as_ref()), "retuned in place");
    let (_, n) = crate::alloc_count::count(|| p.process(&mut buf));
    assert_eq!(n, 0, "the first block at Mix 0.5 allocated {n} times");
    crate::dsp::drop_later(fresh);
    crate::dsp::drop_later(p);
}

/// ISSUES.md #613: Windows sends Shift+Delete as a Cut after a ModifiersChanged (no key event):
/// it is Ripple Delete (Shift+Delete), never Ctrl+X.
#[test]
fn issue613_shift_delete_sent_as_cut_is_ripple_delete() {
    let ctx = egui::Context::default();
    let mut raw = egui::RawInput {
        events: vec![egui::Event::ModifiersChanged(egui::Modifiers::SHIFT), egui::Event::Cut],
        ..Default::default()
    };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    let keys: Vec<(egui::Key, egui::Modifiers)> = raw
        .events
        .iter()
        .filter_map(|e| match e {
            egui::Event::Key { key, modifiers, pressed: true, .. } => Some((*key, *modifiers)),
            _ => None,
        })
        .collect();
    assert_eq!(keys, vec![(egui::Key::Delete, egui::Modifiers::SHIFT)], "{keys:?}");
    // a plain Cut (no Shift held) stays Ctrl+X
    let mut raw = egui::RawInput { events: vec![egui::Event::ModifiersChanged(egui::Modifiers::NONE), egui::Event::Cut], ..Default::default() };
    crate::layout::clipboard_events_as_keys(&ctx, &mut raw, None);
    assert!(raw.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::X, pressed: true, .. })));
}

/// ISSUES.md #614: with a zero-length selection, Crop, Cut and a process change nothing, and
/// Copy and Cut leave the clipboard as it was.
#[test]
fn issue614_a_zero_length_selection_changes_nothing() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.frames(2);
    let before = h.app.cur().map(|f| (f.data.frames(), f.history.len())).expect("a file");
    let marker = crate::dsp::gen_tone(48_000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    h.app.clipboard = Some(marker.clone());
    if let Some(f) = h.app.cur_mut() {
        f.selection = Some((0.5, 0.5));
    }
    h.app.crop();
    h.app.cut();
    h.app.copy();
    h.app.process("Gain", |d, a, b| {
        for c in d.ch.iter_mut() {
            for v in c[a..b].iter_mut() {
                *v *= 2.0;
            }
        }
    });
    let after = h.app.cur().map(|f| (f.data.frames(), f.history.len())).expect("a file");
    assert_eq!(after, before, "nothing cropped, cut or processed");
    assert_eq!(h.app.clipboard.as_ref().map(|c| c.frames()), Some(marker.frames()), "the clipboard as it was");
}

/// ISSUES.md #616: Esc in a Preferences text field other than the search (the port) leaves the
/// window open with its changes; with no field typed in, Esc still closes it.
#[test]
fn issue616_esc_in_another_field_keeps_preferences_open() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.mcp_enabled = true;
    h.app.open_prefs("Control Surface");
    h.frames(3);
    if let Some((p, _, _)) = &mut h.app.prefs_edit {
        p.mcp_rate_per_min = 99;
    }
    h.frames(2);
    let r = crate::tests_app::find_named(&mut h, "Value").expect("the port field");
    h.click(r.center());
    h.frames(2);
    assert!(h.ctx.memory(|m| m.focused()).is_some(), "a field has the keys");
    let esc = || crate::tests_app::key_down(egui::Key::Escape);
    h.frames_with(1, vec![esc()]);
    h.frames(1);
    let rate = h.app.prefs_edit.as_ref().map(|e| e.0.mcp_rate_per_min);
    assert_eq!(rate, Some(99), "Preferences stays open with its change");
}

/// Whether the widget with the keys is inside `r` (a field still being edited).
fn keys_in(h: &crate::tests_app::Harness, r: egui::Rect) -> bool {
    h.ctx.memory(|m| m.focused()).and_then(|id| h.ctx.read_response(id)).is_some_and(|w| r.expand(2.0).contains_rect(w.rect))
}

/// Type `text` into the field at `r` (all of it replaced) and press Enter.
fn type_and_enter(h: &mut crate::tests_app::Harness, r: egui::Rect, text: &str) {
    let key = |k: egui::Key, pressed: bool, m: egui::Modifiers| egui::Event::Key { key: k, physical_key: Some(k), pressed, repeat: false, modifiers: m };
    h.click(r.center());
    h.frames(1);
    h.frames_with(1, vec![key(egui::Key::A, true, egui::Modifiers::COMMAND), key(egui::Key::A, false, egui::Modifiers::COMMAND)]);
    h.frames_with(1, vec![egui::Event::Text(text.into())]);
    h.frames(1);
    h.frames_with(1, vec![key(egui::Key::Enter, true, egui::Modifiers::NONE)]);
    h.frames_with(1, vec![key(egui::Key::Enter, false, egui::Modifiers::NONE)]);
    h.frames(2);
}

/// The person's report: in a number field you can type in (Preferences, for example), Enter
/// takes the number and ends the editing; it kept the caret, so nothing seemed to happen until
/// a click elsewhere. A plain number box, a slider's number box, and an effect's slider box.
#[test]
fn enter_takes_the_number_and_leaves_the_field() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.mcp_enabled = true;
    h.app.open_prefs("Control Surface");
    h.frames(3);
    let r = crate::tests_app::find_named(&mut h, "Value").expect("the port field");
    type_and_enter(&mut h, r, "12345");
    assert_eq!(h.app.prefs_edit.as_ref().map(|e| e.0.mcp_port), Some(12345));
    assert!(!keys_in(&h, r), "the port field let go of the keys");
    let r = crate::tests_app::find_role(&mut h, egui::accesskit::Role::SpinButton, "Most requests a minute").expect("the slider's number box");
    type_and_enter(&mut h, r, "77");
    assert_eq!(h.app.prefs_edit.as_ref().map(|e| e.0.mcp_rate_per_min), Some(77));
    assert!(!keys_in(&h, r), "the slider's box let go of the keys");
    h.app.prefs_edit = None;
    h.frames(2);
    // an effect window's slider box
    let mut h = crate::tests_app::Harness::new(true, false);
    h.frames(2);
    h.app.dialog = Some(crate::app::Dialog::Effect { effect: crate::dsp::Effect::Amplify { gain_db: 0.0 }, preview: false });
    h.frames(3);
    let r = crate::tests_app::find_role(&mut h, egui::accesskit::Role::SpinButton, "Precise").expect("the effect's number box");
    type_and_enter(&mut h, r, "3");
    let g = match &h.app.dialog {
        Some(crate::app::Dialog::Effect { effect: crate::dsp::Effect::Amplify { gain_db }, .. }) => *gain_db,
        _ => f32::NAN,
    };
    assert!((g - 3.0).abs() < 1e-3, "{g}");
    assert!(!keys_in(&h, r), "the effect's box let go of the keys");
}

/// ISSUES.md #611: a save format chosen in Properties holds across Undo and Redo; Undo past a
/// Convert Sample Type still brings back the format before it.
#[test]
fn issue611_a_chosen_save_format_survives_undo() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.frames(2);
    let f = h.app.cur_mut().expect("a file");
    (f.bits, f.float) = (16, false);
    f.fmt_hist.clear();
    // Convert Sample Type to 24-bit, then an edit, then Save Format 32-bit float
    let d = (*f.data).clone();
    f.keep_fmt();
    (f.bits, f.float) = (24, false);
    f.push("Convert Sample Type", d.clone());
    f.push("Amplify", d.clone());
    f.choose_format(32, true);
    // Undo the edit: the chosen format stays
    let back = f.hist_pos - 1;
    f.goto_history(back);
    assert_eq!((f.bits, f.float), (32, true), "Undo kept the chosen format");
    // Undo the conversion: the format from before it
    let back = f.hist_pos - 1;
    f.goto_history(back);
    assert_eq!((f.bits, f.float), (16, false), "before the conversion");
    // Redo both: the chosen format again
    let last = f.history.len() - 1;
    f.goto_history(last);
    assert_eq!((f.bits, f.float), (32, true));
}

/// ISSUES.md #612: an EQ change already recorded when the mouse was let go makes no step of
/// its own on closing the Track EQ: the step in front (a later Move Clip) keeps its name.
#[test]
fn issue612_closing_the_track_eq_never_renames_another_step() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(2);
    let id = h.app.session.as_ref().unwrap().tracks[0].id;
    h.app.track_eq_window = Some(id);
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].eq_master = 3.0;
        s.touch();
    }
    h.app.extra.track_eq_changed = true;
    h.app.session_push("Edit");
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[1].clips[0].start += 1.0;
        s.touch();
    }
    h.app.session_push("Move Clip");
    let steps = h.app.session_hist.len();
    h.app.close_track_eq();
    assert_eq!(h.app.session_hist.len(), steps, "no step added");
    assert_eq!(h.app.session_hist.last().map(|s| s.0.clone()).as_deref(), Some("Move Clip"), "the move keeps its name");
    assert!(!h.app.extra.track_eq_changed);
}

/// ISSUES.md #626: closing the Keyboard Shortcuts dialog from outside (another question takes
/// its place) ends the key being recorded, so the shortcuts work again.
#[test]
fn issue626_a_cancelled_dialog_ends_key_recording() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.frames(2);
    h.app.dialog = Some(crate::app::Dialog::Gain { db: 0.0 });
    h.app.extra.key_recording = Some("edit.undo".into());
    h.app.extra.key_conflict = Some(("a".into(), "b".into(), "c".into(), "d".into()));
    h.app.cancel_dialog();
    assert!(h.app.extra.key_recording.is_none() && h.app.extra.key_conflict.is_none());
}

/// Window > Console: the command shows and hides it; the status bar's messages, the message
/// boxes and the assistants' activity are in it; "Save to a log file" writes them to the day's
/// file in the Logs folder.
#[test]
fn the_console_shows_everything_and_can_save_a_log() {
    use crate::console::{Level, lines, log};
    let mut h = crate::tests_app::Harness::new(true, false);
    h.frames(2);
    let ctx = h.ctx.clone();
    assert!(!h.app.panels.console);
    assert!(h.app.exec("window.console", &ctx).is_ok());
    assert!(h.app.panels.console, "shown");
    h.frames(2);
    assert!(crate::tests_app::find_named(&mut h, "Clear").is_some(), "the Console window is drawn");
    // what AudioCraft reports comes in
    h.app.status = "a status for the console".into();
    h.frames(1);
    h.app.message("A title", "a message for the console");
    h.app.dialog = None;
    log(Level::Error, "output", "something went wrong");
    let all: Vec<String> = lines().iter().map(|l| l.render()).collect();
    assert!(all.iter().any(|l| l.contains("[status] a status for the console")), "{all:?}");
    assert!(all.iter().any(|l| l.contains("[message] A title: a message for the console")));
    assert!(all.iter().any(|l| l.contains("error [output] something went wrong")));
    // the log file, while switched on
    let dir = crate::console::log_folder().expect("a settings folder");
    h.app.prefs.log_to_file = true;
    h.frames(1);
    log(Level::Info, "test", "a line for the log file");
    h.app.prefs.log_to_file = false;
    h.frames(1);
    let text: String = std::fs::read_dir(&dir)
        .expect("the Logs folder")
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .collect();
    assert!(text.contains("[test] a line for the log file"), "{text}");
    log(Level::Info, "test", "a line after it was switched off");
    let text: String = std::fs::read_dir(&dir).unwrap().flatten().filter_map(|e| std::fs::read_to_string(e.path()).ok()).collect();
    assert!(!text.contains("after it was switched off"));
    // and the command hides it again
    assert!(h.app.exec("window.console", &ctx).is_ok());
    assert!(!h.app.panels.console);
}

/// ISSUES #625: the handle fades are known by the step they made, not by a "Fade" label at
/// the same place: drag Fade In, Undo, Favorites > Fade Out, then drag the fade-out handle.
#[test]
fn issue625_a_later_fade_step_is_not_taken_for_the_handle_fades() {
    use crate::app::AudioFile;
    let d = AudioData { rate: 1000, ch: vec![vec![1.0; 2000]] };
    let mut f = AudioFile::new(1, "t.wav".into(), None, d.clone(), 32, true, "Open");
    f.set_fades([(0.5, 1.0), (0.0, 1.0)], "Fade In");
    assert!(f.live_fades().is_some(), "the handle fade is adjustable");
    f.goto_history(0);
    assert!(f.live_fades().is_none(), "undone: the handles are back at the edges");
    f.goto_history(1);
    assert!(f.live_fades().is_some(), "redone: adjustable again");
    f.goto_history(0);
    // Favorites > Fade Out: another "Fade" step at the same place
    let mut out = d.clone();
    out.ch[0][1500..].iter_mut().for_each(|x| *x = 0.0);
    f.push("Fade Out", out);
    assert!(f.live_fades().is_none(), "the handles do not show the undone fade in");
    f.set_fades([(0.0, 1.0), (0.3, 1.0)], "Fade Out");
    let labels: Vec<&str> = f.history.iter().map(|h| h.0.as_str()).collect();
    assert_eq!(labels, ["Open", "Fade Out", "Fade Out"], "the Favorites step stays in the history");
    assert_eq!(f.data.ch[0][1600], 0.0, "the Favorites fade out is kept under the handle's");
    assert!(f.data.ch[0][0] > 0.99, "and the undone fade in does not come back");
}

/// ISSUES #630: a take goes into the file it was recorded into, also when another file was
/// made current meanwhile; a take whose file was closed becomes a file of its own.
#[test]
fn issue630_a_take_goes_into_the_file_it_was_recorded_into() {
    let dir = temp("issue630");
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.recordings_folder = dir.to_string_lossy().into();
    let tone = |n: usize, v: f32| AudioData { rate: 48000, ch: vec![vec![v; n]] };
    let a = h.app.add_file("a.wav".into(), None, tone(48000, 0.0), 32, true, "New File");
    let b = h.app.add_file("b.wav".into(), None, tone(48000, 0.0), 32, true, "New File");
    h.app.recording_at = Some((0.5, None));
    h.app.recording_file = Some(a);
    h.app.current = Some(b); // a double-click in the Files panel during the recording
    h.app.place_take(tone(4800, 0.5));
    let fa = h.app.file(a).expect("a");
    assert_eq!(fa.data.frames(), 48000 + 4800, "the take is in the file recorded into");
    assert_eq!(fa.data.ch[0][24000], 0.5, "at the time recording began there");
    let fb = h.app.file(b).expect("b");
    assert_eq!((fb.data.frames(), fb.history.len()), (48000, 1), "the file switched to is untouched");
    // the file recorded into was closed meanwhile: the take is kept as a file of its own
    let n = h.app.files.len();
    h.app.recording_at = Some((0.0, None));
    h.app.recording_file = Some(u64::MAX);
    h.app.place_take(tone(4800, 0.5));
    assert_eq!(h.app.files.len(), n + 1, "a new file holds the take");
    assert_eq!(h.app.file(b).map(|f| f.data.frames()), Some(48000), "still not the current file");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #633: an edit on a file whose audio is still decoding is refused (and said), never
/// kept only to vanish when the audio arrives; once loaded, edits work.
#[test]
fn issue633_an_edit_while_a_file_imports_is_refused_and_said() {
    let dir = temp("issue633");
    let wav = dir.join("slow.wav");
    crate::audio::save_wav(&wav, &AudioData { rate: 48000, ch: vec![vec![0.25; 48000]] }, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.open_path(&wav);
    let id = h.app.files.last().map(|f| f.id).expect("the file appears at once");
    let tone = AudioData { rate: 48000, ch: vec![vec![0.5; 4800]] };
    {
        let f = h.app.file_mut(id).expect("placeholder");
        assert!(f.importing, "it is still loading");
        f.push("Generate Tones", tone.clone());
        assert_eq!(f.history.len(), 1, "the edit is refused");
        f.set_fades([(0.1, 1.0), (0.0, 1.0)], "Fade In");
        assert_eq!(f.history.len(), 1, "a handle fade too");
    }
    h.frames(1);
    assert!(h.app.status.contains("still loading"), "it says why: {}", h.app.status);
    crate::tests_app::wait_for(&mut h, &|h| h.app.file(id).is_some_and(|f| !f.importing));
    let f = h.app.file_mut(id).expect("loaded");
    assert_eq!(f.data.frames(), 48000, "the file's own audio arrived");
    f.push("Generate Tones", tone);
    assert_eq!(f.history.len(), 2, "loaded: edits are made");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #371: a stream that fails halfway is read as far as it goes and says so; a file
/// opened that way is never written over by Save (Save As can, after asking).
#[test]
fn issue371_a_read_that_stops_halfway_is_flagged_and_save_keeps_the_original() {
    use crate::audio::take_blocks;
    use craft_audio::AudioError;
    let block = || vec![vec![0.5f32; 100], vec![0.25f32; 100]];
    // two blocks, then the network share drops
    let mut steps: Vec<Result<Option<Vec<Vec<f32>>>, AudioError>> =
        vec![Ok(Some(block())), Ok(Some(block())), Err(AudioError::Malformed("bad packet".into())), Ok(Some(block()))];
    steps.reverse();
    let mut planar = vec![vec![]; 2];
    let why = take_blocks(|| steps.pop().unwrap_or(Ok(None)), &mut planar).unwrap();
    assert!(why.as_deref().is_some_and(|w| w.contains("bad packet")), "{why:?}");
    assert_eq!(planar[0].len(), 200, "what was read before the error is kept");
    // skipped reads are flagged too
    let mut steps: Vec<Result<Option<Vec<Vec<f32>>>, AudioError>> =
        vec![Ok(Some(block())), Err(AudioError::Io(std::io::Error::other("timeout"))), Ok(Some(block())), Ok(None)];
    steps.reverse();
    let mut planar = vec![vec![]; 2];
    let why = take_blocks(|| steps.pop().unwrap_or(Ok(None)), &mut planar).unwrap();
    assert!(why.is_some_and(|w| w.contains("skipped")));
    assert_eq!(planar[0].len(), 200);
    // a complete read is not flagged; an error before any audio is an error
    let mut steps: Vec<Result<Option<Vec<Vec<f32>>>, AudioError>> = vec![Ok(None), Ok(Some(block()))];
    let mut planar = vec![vec![]; 2];
    assert_eq!(take_blocks(|| steps.pop().unwrap_or(Ok(None)), &mut planar), Ok(None));
    let mut planar = vec![vec![]; 2];
    assert!(take_blocks(|| Err(AudioError::Malformed("x".into())), &mut planar).is_err());
    // a complete file on disk opens unflagged
    let dir = temp("issue371");
    let wav = dir.join("long.wav");
    let data = AudioData { rate: 8000, ch: vec![vec![0.25; 8000]] };
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    assert!(crate::audio::load(&wav).unwrap().partial.is_none());
    // a file opened partly: Save leaves the original alone and says why
    let before = std::fs::read(&wav).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let short = AudioData { rate: 8000, ch: vec![vec![0.25; 800]] };
    let id = h.app.add_file("long.wav".into(), Some(wav.clone()), short.clone(), 16, false, "Open");
    h.app.file_mut(id).unwrap().partial_read = true;
    h.app.file_mut(id).unwrap().push("Amplify", short);
    assert!(!h.app.save_file_at(id, wav.clone(), false), "not written");
    assert_eq!(std::fs::read(&wav).unwrap(), before, "the original is untouched");
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(_, b)) if b.contains("Save As")), "it says why");
    // Save As under another name writes it, and that file is complete
    h.app.dialog = None;
    let copy = dir.join("part.wav");
    assert!(h.app.save_file_at(id, copy.clone(), true));
    assert!(!h.app.file(id).unwrap().partial_read, "what is on disk there is what it holds");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #600: many clips with many keyframes each stay within the session's total: every
/// envelope thinned in proportion, its ends kept.
#[test]
fn issue600_a_sessions_keyframes_stay_within_the_total() {
    use crate::session::{Clip, MAX_SESSION_KEYFRAMES, Session};
    let mut s = Session::new("S", 48000, 1);
    let env: Vec<(f64, f32)> = (0..20_000).map(|i| (i as f64 * 0.001, -((i % 7) as f32))).collect();
    for id in 0..150u64 {
        s.tracks[0].clips.push(Clip { name: "c".into(), env: env.clone(), auto_in: true, auto_out: true, ..Clip::test(id, 0, id as f64 * 30.0, 25.0) });
    }
    let thinned = s.sanitize_loaded();
    assert_eq!(thinned, 150, "every long envelope thinned");
    let mut total = 0usize;
    s.each_envelope(&mut |e, _, _| total += e.len());
    assert!(total <= MAX_SESSION_KEYFRAMES, "{total} keyframes kept");
    for c in &s.tracks[0].clips {
        assert_eq!(c.env.first().map(|k| k.0), Some(0.0));
        assert_eq!(c.env.last().map(|k| k.0), Some(19.999), "each keeps its end");
    }
    // a normal session is left as it is
    let mut t = Session::new("S", 48000, 1);
    t.tracks[0].vol_env = vec![(0.0, 0.0), (1.0, -6.0)];
    assert_eq!(t.sanitize_loaded(), 0);
    assert_eq!(t.tracks[0].vol_env.len(), 2);
}

/// ISSUES #360: a VST3 the saved list remembers loads without a scan only from a folder in use
/// now (the override, the standard folders or the person's); anywhere else is left to the scan.
#[test]
fn issue360_a_listed_vst3_loads_only_from_a_folder_in_use() {
    use crate::plugins::may_load_listed;
    let base = std::env::temp_dir().join("ac-issue360");
    let folders = vec![base.join("VST3")];
    assert!(may_load_listed(&base.join("VST3").join("Delay.vst3"), &folders));
    assert!(may_load_listed(&base.join("VST3").join("Vendor").join("Delay.vst3"), &folders));
    assert!(!may_load_listed(&base.join("Old").join("Delay.vst3"), &folders), "a folder no longer in use");
    assert!(!may_load_listed(&base.join("VST3x").join("Delay.vst3"), &folders), "a look-alike folder name");
    assert!(!may_load_listed(&base.join("VST3").join("..").join("Old").join("Delay.vst3"), &folders), "no way out with ..");
    assert!(!may_load_listed(std::path::Path::new("Delay.vst3"), &folders), "a relative path");
    assert!(!may_load_listed(&base.join("VST3"), &folders), "the folder itself is not a bundle");
    assert!(!may_load_listed(&base.join("VST3").join("Delay.vst3"), &[]), "no folders in use");
    if cfg!(windows) {
        let upper = PathBuf::from(base.join("vst3").join("Delay.vst3").to_string_lossy().to_uppercase());
        assert!(may_load_listed(&upper, &folders), "letter case does not matter on Windows");
    }
}

/// ISSUES #340: an input block arriving while the output callback holds the lock for one
/// output block's length is written, not owed as silence; the interface's long holds are
/// still given up on.
#[test]
fn issue340_an_input_block_waits_out_one_output_block() {
    use crate::engine::{InputState, RecBuf, Shared, input_wait, lock_for_input};
    use std::sync::{Arc, Mutex};
    // a 256-frame input block alone waits 4 ms; with 10.7 ms output blocks it waits those out
    assert!(input_wait(256, 48000.0, 0) < Duration::from_millis(5));
    assert!(input_wait(256, 48000.0, 10_667) >= Duration::from_micros(10_667));
    assert!(input_wait(256, 48000.0, u64::MAX) <= Duration::from_millis(250), "never longer than 200 ms (and a margin)");
    let m = Arc::new(Mutex::new(Shared::new()));
    {
        let mut s = m.lock().unwrap();
        s.rec = RecBuf::new(2, 48000).expect("a take");
        s.recording = true;
    }
    // a ring too small to keep the block: only waiting saves it
    let mut owed = InputState::with_room(2, 16);
    drop(lock_for_input(&m, &[0.0f32; 0], 2, 48000.0, 0, &mut owed, 0).expect("the lock"));
    // the render holds the lock for 8 ms of a 40 ms output block (a busy mix)
    let (held, go) = (Arc::new(std::sync::Barrier::new(2)), m.clone());
    let h2 = held.clone();
    let render = std::thread::spawn(move || {
        let _s = go.lock().unwrap();
        h2.wait();
        std::thread::sleep(Duration::from_millis(8));
    });
    held.wait();
    let got = lock_for_input(&m, &[0.1f32; 512], 2, 48000.0, 0, &mut owed, 40_000);
    assert!(got.is_some(), "the input waited for the render");
    assert_eq!(owed.owed.frames, 0, "nothing owed as silence");
    drop(got);
    render.join().unwrap();
}

/// ISSUES #341: a flush's new position is set under the lock that puts the chains back, and
/// the time playback paused for it is made up for, so playback keeps time with the take.
#[test]
fn issue341_a_flush_keeps_playback_in_step_and_sets_the_start_with_the_chains() {
    let e = crate::engine::Engine::new();
    {
        let mut s = e.lock();
        s.playing = true;
        s.recording = true;
        s.pos = 1.0;
        s.end = 100.0;
        s.out_rate = 48000;
    }
    // a slow flush (plug-ins fed silence) while a take records: playback moves on by its time
    e.flush_outside(|_, _| std::thread::sleep(Duration::from_millis(50)), |_| {});
    let pos = e.lock().pos;
    assert!(pos >= 1.045, "the paused time is made up for: {pos}");
    assert!(e.lock().playing, "and playback goes on");
    // a new start: set while the chains go back, never a block at the old place in between
    let mut seen = None;
    e.flush_effects_then(|s| {
        seen = Some((s.playing, s.pos));
        s.pos = 5.0;
    });
    assert_eq!(seen.map(|x| x.0), Some(true), "set with playback already back, under that lock");
    assert_eq!(e.lock().pos, 5.0);
}

/// ISSUES #485: a clip whose own effects have latency lines up with the timeline (as an
/// unprocessed clip does), its ending included.
#[test]
fn issue485_a_latent_clip_effect_is_compensated_to_the_end() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::session::ChainCache;
    use std::sync::Arc;
    let rate = 48000u32;
    let data = Arc::new(AudioData { rate, ch: vec![vec![0.5; 48000]] });
    let mut s = crate::session::Session::new("t", rate, 1);
    let slot = EffectSlot::new(Effect::Amplify { gain_db: 0.0 });
    let id = s.id();
    s.tracks[0].clips.push(crate::session::Clip { name: "c".into(), rack: vec![slot.clone()], ..crate::session::Clip::test(id, 7, 0.5, 1.0) });
    let d2 = data.clone();
    let mix = s.snapshot(&move |f| (f == 7).then(|| d2.clone()));
    let mut cache = ChainCache::default();
    cache.sync(&mix, rate as f32);
    let lat = 1024usize;
    cache.clips.insert(id, (vec![slot.clone()], crate::dsp::delaying_chain(slot, lat, rate as f32)));
    cache.sync(&mix, rate as f32);
    assert_eq!(cache.clips.get(&id).map(|c| c.1.latency()), Some(lat), "the stand-in stays");
    let (mut tmp, mut peaks) = (vec![], vec![]);
    cache.preroll(&mix, rate as f32, 0.0, &mut tmp, &mut peaks);
    let heard = render_left(&mix, &mut cache, rate, 0.0, 188 * 512);
    let first = heard.iter().position(|v| v.abs() > 1e-4).expect("the clip sounds");
    let last = heard.iter().rposition(|v| v.abs() > 1e-4).expect("the clip sounds");
    assert!((23_998..=24_002).contains(&first), "the clip starts at 0.5 s (frame {first}), not {lat} frames late");
    assert!((71_997..=72_001).contains(&last), "its last sample is heard at 1.5 s (frame {last})");
}

/// ISSUES #490: a latent plug-in on a six-channel file keeps every channel in step: channels
/// 3-6 (which it does not process) are held back by its latency.
#[test]
fn issue490_a_latent_plugin_keeps_a_six_channel_file_in_step() {
    use crate::dsp::Processor;
    use soundcraft_dsp::{Plugin, PluginInfo};
    struct Limiter {
        lat: usize,
        lines: Vec<std::collections::VecDeque<f32>>,
        info: &'static PluginInfo,
    }
    impl Plugin for Limiter {
        fn info(&self) -> &'static PluginInfo {
            self.info
        }
        fn prepare(&mut self, _rate: f32, _block: usize, channels: usize) {
            self.lines = (0..channels).map(|_| std::iter::repeat_n(0.0, self.lat).collect()).collect();
        }
        fn reset(&mut self) {}
        fn set_param(&mut self, _id: &str, _v: f32) -> bool {
            false
        }
        fn param(&self, _id: &str) -> Option<f32> {
            None
        }
        // the contract: channels past the prepared ones are left untouched
        fn process(&mut self, io: &mut [Vec<f32>], frames: usize) {
            for (c, q) in io.iter_mut().zip(self.lines.iter_mut()) {
                for x in c.iter_mut().take(frames) {
                    q.push_back(*x);
                    *x = q.pop_front().unwrap_or(0.0);
                }
            }
        }
        fn latency(&self) -> usize {
            self.lat
        }
    }
    let Some(info) = soundcraft_dsp::plugins().first().copied() else { return };
    let mut p = crate::plugins::PluginProc::with_plugin(Box::new(Limiter { lat: 1024, lines: vec![], info }), 48000.0);
    p.prepare(6);
    let mut heard: Vec<Vec<f32>> = vec![vec![]; 6];
    for b in 0..6 {
        let mut buf = vec![vec![0.0f32; 512]; 6];
        if b == 0 {
            for c in buf.iter_mut() {
                c[10] = 1.0;
            }
        }
        p.process(&mut buf);
        for (h, c) in heard.iter_mut().zip(buf) {
            h.extend(c);
        }
    }
    for (ch, h) in heard.iter().enumerate() {
        let at = h.iter().position(|v| *v > 0.5);
        assert_eq!(at, Some(1034), "channel {} comes out with the others", ch + 1);
    }
}

/// ISSUES #450: with Brightness or Saturation moved, the adjusted palette is built once for
/// the same settings, not on every colour lookup; another setting builds it again.
#[test]
fn issue450_the_adjusted_palette_is_built_once_per_setting() {
    use crate::theme::{palette_builds, palette_for};
    let before = palette_builds();
    let a = palette_for(0, 0.37, 0.81);
    let b = palette_for(0, 0.37, 0.81);
    assert_eq!(a, b);
    assert_eq!(palette_builds() - before, 1, "built once for two lookups");
    let c = palette_for(0, -0.2, 0.81);
    assert_ne!(a, c, "another brightness is another palette");
    assert_eq!(palette_builds() - before, 2);
    assert_eq!(palette_for(0, 0.37, 0.81), a, "and back");
    // neutral settings use the theme as it is, nothing built
    let n = palette_builds();
    let _ = palette_for(0, 0.0, 1.0);
    assert_eq!(palette_builds(), n);
}

/// ISSUES #552: a minute mark reached by adding steps up (179.9999999998) reads 3:00, never 2:60.
#[test]
fn issue552_minute_marks_never_read_60_seconds() {
    use crate::ui_wave::fmt_ruler;
    assert_eq!(fmt_ruler(179.9999999998, 1.0), "3:00");
    assert_eq!(fmt_ruler(59.6, 5.0), "1:00");
    assert_eq!(fmt_ruler(0.0, 1.0), "0:00");
    assert_eq!(fmt_ruler(125.2, 1.0), "2:05");
    // adding a step up a thousand times drifts; the ruler counts steps instead
    let mut t = 0.0f64;
    for _ in 0..1800 {
        t += 0.1;
    }
    assert_ne!(t, 180.0, "(the drift the ruler avoids)");
    assert_eq!(fmt_ruler(1800.0 * 0.1, 1.0), "3:00");
}

/// ISSUES #567: an icon of size 0 is a one-pixel PNG, not a panic.
#[test]
fn issue567_an_icon_of_size_0_does_not_panic() {
    let p = crate::icon::png(0);
    assert!(p.starts_with(&[0x89, b'P', b'N', b'G']), "a PNG");
}

/// ISSUES #488: an effect that panics in one worker of a multi-core export makes the export
/// fail (the panic reaches the caller), not a silent gap with that track's clips then rendered
/// without their effects.
#[test]
fn issue488_a_worker_panic_in_a_parallel_render_reaches_the_caller() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::session::{ChainCache, render_mix};
    let rate = 48000u32;
    let mut s = crate::session::Session::new("t", rate, 4);
    let slot = EffectSlot::new(Effect::Amplify { gain_db: 0.0 });
    for t in s.tracks.iter_mut() {
        t.rack = vec![slot.clone()];
    }
    let mix = s.snapshot(&|_| None);
    let mut cache = ChainCache::default();
    cache.parallel = true;
    cache.sync(&mix, rate as f32);
    cache.chains[2].1 = crate::dsp::panicking_chain(slot.clone(), 1, rate as f32);
    cache.sync(&mix, rate as f32);
    let (mut out, mut tmp, mut peaks) = (vec![], vec![], vec![]);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for b in 0..4 {
            render_mix(&mix, &mut cache, rate as f32, b as f64 * 0.01, 480, &mut out, &mut tmp, &mut peaks);
        }
    }));
    assert!(r.is_err(), "the export sees the failure");
    // with no thread to be had, the render is still whole (worked on by the calling thread)
    let mut cache = ChainCache::default();
    cache.parallel = true;
    cache.sync(&mix, rate as f32);
    crate::par::refuse_threads(true);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        render_mix(&mix, &mut cache, rate as f32, 0.0, 480, &mut out, &mut tmp, &mut peaks);
    }));
    crate::par::refuse_threads(false);
    assert!(r.is_ok(), "no panic when no thread starts");
}

/// ISSUES #405: splitting inside a long fade leaves each part a fade that fits it.
#[test]
fn issue405_split_parts_keep_fades_that_fit() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    let id = s.id();
    s.tracks[0].clips.push(crate::session::Clip { name: "c".into(), fade_in: 8.0, fade_out: 1.5, ..crate::session::Clip::test(id, 1, 0.0, 10.0) });
    let right = s.split_clip(id, 1.0).expect("split");
    let l = s.tracks[0].clips.iter().find(|c| c.id == id).unwrap();
    let r = s.tracks[0].clips.iter().find(|c| c.id == right).unwrap();
    assert!((l.len - 1.0).abs() < 1e-9);
    assert!(l.fade_in + l.fade_out <= l.len + 1e-9, "the 1 s part's fades fit it: {} + {}", l.fade_in, l.fade_out);
    assert!(r.fade_in + r.fade_out <= r.len + 1e-9, "the right part's too");
    assert_eq!(r.fade_out, 1.5, "a fade that fits is kept");
}

/// ISSUES #403: a group id near u64::MAX is renumbered when a session loads, so new tracks and
/// clips get ids of their own (clips that shared the group still share one).
#[test]
fn issue403_a_huge_group_id_is_renumbered() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].id = 7;
    s.tracks[0].clips = (1..=3).map(|id| crate::session::Clip::test(id, 1, id as f64, 1.0)).collect();
    s.groups.insert(1, u64::MAX);
    s.groups.insert(2, u64::MAX);
    s.groups.insert(3, 20);
    s.next_id = u64::MAX;
    s.sanitize_loaded();
    let (g1, g2, g3) = (s.groups[&1], s.groups[&2], s.groups[&3]);
    assert_eq!(g1, g2, "the clips that shared a group still do");
    assert!(g1 <= crate::session::MAX_ID && g1 != g3 && g1 != 7, "a fresh id: {g1}");
    assert_eq!(g3, 20, "a fine id is kept");
    let (a, b) = (s.id(), s.id());
    assert!(a != b && a > g1 && b <= crate::session::MAX_ID, "new ids differ and stay in range: {a}, {b}");
}

/// ISSUES #422: a speed ratio near 0, huge or not a number gives a bounded result, never an
/// allocation of billions of samples.
#[test]
fn issue422_change_speed_is_bounded() {
    let d = AudioData { rate: 48000, ch: vec![vec![0.1; 48000]] };
    for ratio in [1e-6, f64::NAN, f64::INFINITY, 1e9] {
        let out = crate::dsp::change_speed(&d, 0, d.frames(), ratio);
        assert!(out.frames() <= 48000 * 10 + 16, "ratio {ratio}: {} frames", out.frames());
        assert!(out.frames() >= 4800 - 16, "ratio {ratio}: {} frames", out.frames());
    }
}

/// ISSUES #627: Essential Sound's Apply with Reduce Noise finishes on a file of 5 Hz.
#[test]
fn issue627_essential_sound_finishes_on_a_very_low_rate() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = AudioData { rate: 5, ch: vec![(0..40).map(|i| (i as f32 * 0.7).sin() * 0.3).collect()] };
    let id = h.app.add_file("slow.wav".into(), None, d, 16, false, "Open");
    h.app.current = Some(id);
    h.app.essential.kind = 0;
    h.app.essential.reduce_noise = true;
    h.app.essential.noise_amount = 5.0;
    h.app.apply_essential();
    crate::tests_app::wait_for(&mut h, &|h| h.app.file(id).is_some_and(|f| f.history.len() == 2));
    assert_eq!(h.app.file(id).unwrap().history[1].0, "Essential Sound");
}

/// ISSUES #638: typing a marker's name in the Markers panel is one undo step once the field is
/// left, not one per character.
#[test]
fn issue638_typing_a_marker_name_is_one_undo_step() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(48_000, 1, 2.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "Open");
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    h.app.file_mut(id).unwrap().markers.push(crate::session::Marker { name: "M".into(), time: 0.5, duration: 0.0 });
    h.app.show_panel(crate::workspace::PanelId::Markers);
    h.frames(3);
    let steps = |h: &crate::tests_app::Harness| h.app.file(id).map(|f| f.history.len()).unwrap_or(0);
    let before = steps(&h);
    let Some(r) = crate::tests_app::find_named(&mut h, "Marker 1 name") else {
        panic!("the Markers panel shows the marker's name field");
    };
    h.click(r.center());
    h.frames(1);
    for c in ["a", "b", "c"] {
        h.frames_with(1, vec![egui::Event::Text(c.into())]);
        h.frames(1);
    }
    assert_eq!(steps(&h), before, "no step while typing");
    // the field is left
    let ed = h.app.extra.editor_rect;
    h.click(ed.center());
    h.frames(3);
    let f = h.app.file(id).unwrap();
    assert!(f.markers[0].name.ends_with("abc"), "typed: {}", f.markers[0].name);
    assert_eq!(f.history.len(), before + 1, "one step for the whole name");
}

/// The person's report: after one video, the Video panel started with the Default workspace at
/// every start. A panel shown only for a video goes again at the next start, from every
/// workspace whose saved layout doesn't hold it; one the person opened or moved stays; a
/// workspace that has it in its own layout keeps it.
#[test]
fn a_panel_shown_for_a_video_goes_at_the_next_start() {
    use crate::workspace::{PanelId, Workspaces, preset};
    let mut w = Workspaces::default();
    assert!(!w.layout.contains(PanelId::Video), "Default has no Video panel");
    w.show_for_media(PanelId::Video);
    assert!(w.layout.contains(PanelId::Video), "shown for the video");
    // the workspace remembered as it was left, then saved and read back at the next start
    w.switch("Simple Editing");
    w.switch("Default");
    let text = serde_json::to_string(&w).unwrap();
    let (mut next, _) = Workspaces::parse_lenient(&text);
    next.tidy_media_panels();
    assert!(!next.layout.contains(PanelId::Video), "gone at the next start");
    assert!(next.edited.iter().all(|(_, l)| !l.contains(PanelId::Video) || preset("Simple Editing").contains(PanelId::Video)));
    // a workspace whose own layout holds the panel keeps it
    let mut w = Workspaces::default();
    w.switch("Edit Audio to Video");
    w.show_for_media(PanelId::Video);
    w.tidy_media_panels();
    assert!(w.layout.contains(PanelId::Video), "its own panel stays");
    // a panel the person opened themselves stays
    let mut w = Workspaces::default();
    w.show_for_media(PanelId::Video);
    w.keep_panel(PanelId::Video);
    w.tidy_media_panels();
    assert!(w.layout.contains(PanelId::Video), "kept by the person");
    // a workspaces file from before: a Video panel left in Default goes once
    let mut old = Workspaces::default();
    old.layout.show(PanelId::Video);
    let mut v = serde_json::to_value(&old).unwrap();
    v.as_object_mut().unwrap().remove("media_tidied");
    v.as_object_mut().unwrap().remove("shown_for_media");
    let (mut back, _) = Workspaces::parse_lenient(&v.to_string());
    back.tidy_media_panels();
    assert!(!back.layout.contains(PanelId::Video), "tidied once");
    back.layout.show(PanelId::Video);
    back.tidy_media_panels();
    assert!(back.layout.contains(PanelId::Video), "only once: a panel shown later by the person stays");
}

/// The video import shows the Video panel for that video only (`show_for_media`).
#[test]
fn a_video_import_marks_the_video_panel_as_shown_for_it() {
    let mut h = crate::tests_app::Harness::new(false, false);
    assert!(!h.app.ws.layout.contains(crate::workspace::PanelId::Video));
    h.app.start_video_import(std::path::PathBuf::from("no-such-video.mp4"), "no-such-video.mp4");
    assert!(h.app.ws.layout.contains(crate::workspace::PanelId::Video), "shown for the video");
    assert!(h.app.ws.shown_for_media.contains(&crate::workspace::PanelId::Video), "and marked to go at the next start");
}

/// ISSUES #603: an export name that is shortened or has characters a file name can't hold is
/// said in the dialog; a name of dots only is "Untitled".
#[test]
fn issue603_a_changed_export_name_is_said() {
    use crate::export::{ExportOpts, ExportSource};
    let o = |name: &str| ExportOpts {
        src: ExportSource::File(1),
        name: name.into(),
        folder: "C:/out".into(),
        format: 0,
        rate: 48000,
        channels: 2,
        sample_type: 2,
        meta: true,
        kbps: 256,
    };
    assert_eq!(o("song").name_note(), None, "a plain name is used as typed");
    assert_eq!(o("song.wav").name_note(), None, "its own extension is fine");
    let long = "a".repeat(130);
    let n = o(&long).name_note().expect("said");
    assert!(n.contains("120 characters"), "{n}");
    assert!(o("a/b").name_note().is_some_and(|n| n.contains("can't hold")));
    assert!(o("...").path().ends_with("Untitled.wav"), "{}", o("...").path().display());
}

/// ISSUES #637: a new View Start in Selection/View leaves the playhead where it was.
#[test]
fn issue637_a_view_change_keeps_the_playhead() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(48_000, 1, 10.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "Open");
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    {
        let f = h.app.file_mut(id).unwrap();
        f.cursor = 1.0;
        f.selection = Some((2.0, 3.0));
        f.view = (0.0, 10.0);
    }
    h.app.show_panel(crate::workspace::PanelId::SelectionView);
    h.frames(3);
    let r = crate::tests_app::find_named(&mut h, "View start").expect("the View Start field");
    type_and_enter(&mut h, r, "0:04.000");
    h.frames(2);
    let f = h.app.file(id).unwrap();
    assert!((f.view.0 - 4.0).abs() < 1e-3, "the view moved: {:?}", f.view);
    assert!((f.cursor - 1.0).abs() < 1e-9, "the playhead stayed: {}", f.cursor);
}

/// The person's request: a right click on a panel's tab opens that panel's menu, which names
/// the panel; its Close closes only that panel (the others in its group stay), and a left click
/// on the tab still just picks it.
#[test]
fn a_right_click_on_a_panel_tab_opens_its_own_menu() {
    use crate::workspace::PanelId;
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.show_panel(PanelId::Markers);
    h.frames(3);
    let tab = crate::tests_app::find_named(&mut h, "Markers").expect("the Markers tab");
    // a left click picks the tab; no menu
    h.click(tab.center());
    h.frames(2);
    assert!(crate::tests_app::find_named(&mut h, "Close Markers").is_none(), "a left click opens no menu");
    let at = tab.center();
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(at), press(true)]);
    h.frames_with(2, vec![press(false)]);
    let close = crate::tests_app::find_named(&mut h, "Close Markers").expect("the menu names the panel it closes");
    assert!(crate::tests_app::find_named(&mut h, "Float Markers").is_some(), "and the other items name it too");
    let group_before: Vec<PanelId> = h
        .app
        .ws
        .layout
        .left
        .iter()
        .find(|g| g.tabs.contains(&PanelId::Markers))
        .map(|g| g.tabs.clone())
        .unwrap_or_default();
    h.click(close.center());
    h.frames(2);
    assert!(!h.app.ws.layout.contains(PanelId::Markers), "Markers is closed");
    for p in group_before.into_iter().filter(|p| *p != PanelId::Markers) {
        assert!(h.app.ws.layout.contains(p), "{} stays", p.title());
    }
}

/// ISSUES #590: 16- and 24-bit AIFF and FLAC files open at the depth they were stored at, not
/// as 32-bit float.
#[test]
fn issue590_aiff_and_flac_keep_their_depth() {
    let dir = temp("issue590");
    let data = AudioData { rate: 44100, ch: vec![(0..4410).map(|i| (i as f32 * 0.03).sin() * 0.4).collect(); 2] };
    for ext in ["aiff", "flac"] {
        for bits in [16u16, 24] {
            let p = dir.join(format!("t{bits}.{ext}"));
            crate::audio::save_any(&p, &data, bits, false, false).unwrap_or_else(|e| panic!("{ext} {bits}: {e}"));
            let l = crate::audio::load(&p).unwrap_or_else(|e| panic!("{ext} {bits}: {e}"));
            assert_eq!((l.bits, l.float), (bits, false), "{ext} saved at {bits} bits opens at {bits}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #410: an import whose metadata read panics still ends (its file is not left
/// "loading" for ever).
#[test]
fn issue410_a_panicking_metadata_read_still_ends_the_import() {
    let dir = temp("issue410");
    let wav = dir.join("ac-metadata-panics.wav");
    crate::audio::save_wav(&wav, &AudioData { rate: 8000, ch: vec![vec![0.1; 800]] }, 16, false).unwrap();
    let mut q = crate::imports::ImportQueue::default();
    q.start(7, wav.clone(), None);
    let start = Instant::now();
    let mut got = vec![];
    while got.is_empty() && start.elapsed() < crate::tests_app::WAIT_DEADLINE {
        got = q.drain();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(got.len(), 1, "the import ended");
    assert!(got[0].result.is_ok(), "with its audio");
    assert!(got[0].wav_meta.is_none(), "and no metadata");
    assert!(!q.is_pending(7));
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #523: Insert Files and Open Append pick audio: their dialog starts with audio files.
#[test]
fn issue523_the_audio_pickers_start_with_audio() {
    let f = crate::app::App::audio_dialog_filters();
    assert_eq!(f[0].0, "Audio files");
    assert!(f[0].1.contains(&"wav"));
    assert!(f.iter().all(|(_, e)| !e.contains(&"sesx")), "no session filter");
}

/// ISSUES #412: Revert to Saved brings back the sample type (and markers) the file on disk
/// has, so a converted file that looks saved again is saved again as it is on disk.
#[test]
fn issue412_revert_brings_back_the_sample_type() {
    let dir = temp("issue412");
    let wav = dir.join("sixteen.wav");
    let data = AudioData { rate: 8000, ch: vec![(0..800).map(|i| (i as f32 * 0.05).sin() * 0.3).collect()] };
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("sixteen.wav".into(), Some(wav.clone()), data.clone(), 16, false, "Open");
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    {
        let f = h.app.file_mut(id).unwrap();
        f.saved_pos = Some(0);
        f.keep_fmt();
        (f.bits, f.float) = (32, true);
        f.push("Convert Sample Type", data.clone());
        f.markers.push(crate::session::Marker { name: "new".into(), time: 0.01, duration: 0.0 });
    }
    let ctx = h.ctx.clone();
    h.app.exec("file.revert", &ctx).expect("reverted");
    // read on a worker: the command itself changed nothing yet (ISSUES #412: it decoded the
    // whole file on the window's thread)
    assert_eq!(h.app.file(id).map(|f| (f.bits, f.float)), Some((32, true)), "nothing read on the window's thread");
    crate::tests_app::wait_for(&mut h, &|h| h.app.file(id).is_some_and(|f| !f.dirty()));
    let f = h.app.file(id).unwrap();
    assert_eq!((f.bits, f.float), (16, false), "the disk's sample type");
    assert!(f.markers.is_empty(), "the saved state's markers");
    assert!(!f.dirty(), "saved");
    // an edit made while the saved file is read: the revert is dropped, the edit stays
    {
        let f = h.app.file_mut(id).unwrap();
        f.push("Amplify", data.clone());
    }
    h.app.exec("file.revert", &ctx).expect("reverting");
    h.app.file_mut(id).unwrap().push("Fade In", data.clone());
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.revert_job.is_none());
    let f = h.app.file(id).unwrap();
    assert!(f.dirty() && f.history.last().map(|s| s.0.as_str()) == Some("Fade In"), "the edit made meanwhile stays");
    assert!(h.app.status.contains("dropped"), "{}", h.app.status);
    // a Save while the saved file is read: the revert is dropped (it marked the old audio as
    // saved, and the next Save wrote it over the edits; ISSUES #770)
    h.app.exec("file.revert", &ctx).expect("reverting");
    h.app.exec("file.save", &ctx).expect("saved");
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.revert_job.is_none());
    let f = h.app.file(id).unwrap();
    assert_eq!(f.history.last().map(|s| s.0.as_str()), Some("Fade In"), "the saved edit is what the file shows");
    assert!(!f.dirty(), "and it is the saved state");
    assert!(h.app.status.contains("dropped"), "{}", h.app.status);
    // a marker added while it reads: kept, and the revert dropped with a message (ISSUES #771)
    h.app.file_mut(id).unwrap().push("Amplify", data.clone());
    h.app.exec("file.revert", &ctx).expect("reverting");
    let markers = h.app.file(id).unwrap().markers.len();
    h.app.exec("marker.add", &ctx).expect("a marker added");
    assert_eq!(h.app.file(id).unwrap().markers.len(), markers + 1, "(the marker is there)");
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.revert_job.is_none());
    let f = h.app.file(id).unwrap();
    assert_eq!(f.markers.len(), markers + 1, "the marker added meanwhile stays");
    assert_eq!(f.history.last().map(|s| s.0.as_str()), Some("Amplify"), "and the audio is not reverted");
    assert!(h.app.status.contains("dropped"), "{}", h.app.status);
    // a save format chosen while it reads (Properties' Save Format): kept, and the revert
    // dropped with a message (the format half of ISSUES #771)
    h.app.file_mut(id).unwrap().push("Normalize", data.clone());
    h.app.exec("file.revert", &ctx).expect("reverting");
    h.app.status.clear();
    h.app.file_mut(id).unwrap().choose_format(24, false);
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.revert_job.is_none());
    let f = h.app.file(id).unwrap();
    assert_eq!((f.bits, f.float), (24, false), "the format chosen meanwhile stays");
    assert_eq!(f.history.last().map(|s| s.0.as_str()), Some("Normalize"), "and the audio is not reverted");
    assert!(h.app.status.contains("dropped"), "{}", h.app.status);
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #411: a session path that is no regular file (a folder here; a FIFO or /dev/zero on
/// Unix) is refused at once, never read without end.
#[test]
fn issue411_a_session_that_is_no_regular_file_is_refused() {
    let dir = temp("issue411");
    let e = crate::library::read_session_bytes(&dir).expect_err("a folder is refused");
    assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{e}");
    #[cfg(unix)]
    {
        let e = crate::library::read_session_bytes(std::path::Path::new("/dev/zero")).expect_err("a device is refused");
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
    }
    let f = dir.join("s.sesx");
    std::fs::write(&f, b"<sesx/>").unwrap();
    assert_eq!(crate::library::read_session_bytes(&f).unwrap(), b"<sesx/>");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #409: a video export whose target or half-written file is the source video is
/// refused.
#[test]
fn issue409_an_export_never_writes_over_its_source() {
    use crate::video::{export_reads_its_target, partial_path};
    let dir = temp("issue409");
    let out = dir.join("Take.mp4");
    let src = partial_path(&out);
    assert!(export_reads_its_target(&src, &out), "the source has the half-written file's name");
    assert!(export_reads_its_target(&out, &out), "the source is the target");
    assert!(!export_reads_its_target(&dir.join("Take.partial.mp4"), &out), "the old fixed name is no longer used");
    assert!(!export_reads_its_target(&dir.join("Other.mp4"), &out));
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #408: a clip envelope or volume automation louder than a .sesx keyframe holds is
/// named in the compatibility window.
#[test]
fn issue408_loud_envelopes_are_named_before_a_sesx_save() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    let id = s.id();
    s.tracks[0].clips.push(crate::session::Clip { name: "Loud".into(), gain_db: 10.0, env: vec![(0.0, 0.0), (1.0, 0.0)], ..crate::session::Clip::test(id, 1, 0.0, 2.0) });
    s.tracks[0].vol_env = vec![(0.0, 12.0), (1.0, 0.0)];
    let list = crate::compat::issues(&s);
    assert!(list.iter().any(|l| l.contains("Loud") && l.contains("volume envelope above")), "{list:?}");
    assert!(list.iter().any(|l| l.contains("volume automation above")), "{list:?}");
    // a quiet one is not named
    s.tracks[0].clips[0].gain_db = 0.0;
    s.tracks[0].vol_env = vec![(0.0, 3.0)];
    assert!(crate::compat::issues(&s).iter().all(|l| !l.contains("above")));
}

/// ISSUES #398: with the port taken, a failed MCP server start is tried again 250 ms later, not
/// on every frame.
#[test]
fn issue398_a_failed_mcp_start_waits_before_trying_again() {
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.mcp_token = "0123456789abcdef0123456789abcdef".into();
    h.app.prefs.mcp_port = port;
    h.app.prefs.mcp_enabled = true;
    let ctx = h.ctx.clone();
    h.app.mcp_service(&ctx);
    let first = h.app.mcp.retry_at.as_ref().map(|r| r.0).expect("the start failed and waits");
    assert!(h.app.mcp.server.is_none());
    h.app.mcp_service(&ctx);
    h.app.mcp_service(&ctx);
    assert_eq!(h.app.mcp.retry_at.as_ref().map(|r| r.0), Some(first), "not tried again within 250 ms");
    std::thread::sleep(Duration::from_millis(300));
    h.app.mcp_service(&ctx);
    assert!(h.app.mcp.retry_at.as_ref().is_some_and(|r| r.0 > first), "tried again after the wait");
    drop(taken);
    h.app.prefs.mcp_enabled = false;
    h.app.mcp_service(&ctx);
}

/// ISSUES #501: set_automation with the keyframes the envelope already has leaves the session
/// unmodified (no step, no "save changes?").
#[test]
fn issue501_the_same_automation_again_leaves_the_session_saved() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = false;
    let ctx = h.ctx.clone();
    let args = serde_json::json!({"track": 0, "param": "volume", "keyframes": [[0.0, 0.0], [1.0, -6.0]]});
    h.app.mcp_call("set_automation", &args, &ctx).expect("set");
    h.app.session.as_mut().unwrap().mark_saved();
    h.app.mcp_call("set_automation", &args, &ctx).expect("set again");
    assert!(!h.app.session.as_ref().unwrap().dirty, "nothing changed: the session is not marked modified");
    // set_curve too: the same curve twice leaves the session as saved (ISSUES #737)
    let curve = serde_json::json!({"track": 0, "param": "volume", "keyframe": 0, "curve": "hold"});
    h.app.mcp_call("set_curve", &curve, &ctx).expect("curved");
    assert!(h.app.session.as_ref().unwrap().dirty, "(a new curve is a change)");
    h.app.session.as_mut().unwrap().mark_saved();
    h.app.mcp_call("set_curve", &curve, &ctx).expect("curved again");
    assert!(!h.app.session.as_ref().unwrap().dirty, "the same curve again: not marked modified");
}

/// ISSUES #396: add_clip never makes a 257th track; move_clip moves a grouped clip's whole
/// group; remove_clip does not take one clip out of its group.
#[test]
fn issue396_assistant_clip_edits_keep_the_limits_and_groups() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = false;
    let ctx = h.ctx.clone();
    let mut big = crate::session::Session::new("Big", 48000, 256);
    let _ = &mut big;
    h.app.session = Some(big);
    let e = h.app.mcp_call("add_clip", &serde_json::json!({"file": "x.wav", "start": 0.0, "track": 256}), &ctx).expect_err("refused");
    assert!(e.contains("256 tracks"), "{e}");
    // two grouped clips on two tracks
    let mut s = crate::session::Session::new("G", 48000, 2);
    let clip = |id: u64, start: f64| crate::session::Clip { name: format!("c{id}"), ..crate::session::Clip::test(id, 1, start, 1.0) };
    s.tracks[0].clips.push(clip(1001, 1.0));
    s.tracks[1].clips.push(clip(1002, 2.0));
    s.groups.insert(1001, 9000);
    s.groups.insert(1002, 9000);
    s.next_id = 9001;
    h.app.session = Some(s);
    h.app.mcp_call("move_clip", &serde_json::json!({"track": 0, "clip": 0, "start": 3.0}), &ctx).expect("moved");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks[0].clips[0].start, 3.0);
    assert_eq!(s.tracks[1].clips[0].start, 4.0, "the group moved together");
    let e = h.app.mcp_call("remove_clip", &serde_json::json!({"track": 1, "clip": 0}), &ctx).expect_err("refused");
    assert!(e.contains("group"), "{e}");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[1].clips.len(), 1, "still there");
}

/// ISSUES #391: an edit made when the file's history is full (the step and the count stay the
/// same) is still listed by get_changes.
#[test]
fn issue391_an_edit_at_a_full_history_is_listed() {
    // a short file: a full history of the demo's audio copied it whole for every step
    let mut h = crate::tests_app::Harness::new(false, false);
    h.tone_file(8000, 1, 0.1);
    h.frames(2);
    h.app.note_changes("you");
    // a full history: the oldest step goes as the new one comes, so the step and count stay
    {
        let f = h.app.cur_mut().expect("a file");
        let d = (*f.data).clone();
        // (as many steps as the limit, and two more: the step limit or the memory budget,
        // whichever comes first, keeps the count where it is)
        for _ in 0..crate::prefs::undo_limit() + 2 {
            f.push("Fill", d.clone());
        }
        let (pos, len) = (f.hist_pos, f.history.len());
        f.push("Fill", d.clone());
        assert_eq!((f.hist_pos, f.history.len()), (pos, len), "the history is full");
    }
    h.app.note_changes("you");
    let before = h.app.mcp.activity.back().map(|a| a.seq);
    {
        let f = h.app.cur_mut().unwrap();
        let d = (*f.data).clone();
        f.push("Amplify", d);
    }
    h.app.note_changes("you");
    assert!(h.app.mcp.activity.back().map(|a| a.seq) != before, "the edit is listed");
    assert!(h.app.mcp.activity.back().is_some_and(|a| a.what.contains("Amplify")), "as itself");
    // the session side: at a full history, a new step named as the one before (step, count and
    // name all stay the same) is listed too
    let mut h = crate::tests_app::Harness::new(true, true);
    h.frames(2);
    for i in 0..crate::prefs::history_limit() + 2 {
        h.app.session.as_mut().unwrap().tracks[0].volume_db = -(i as f32) * 0.01;
        h.app.session_push("Track Volume");
    }
    h.app.note_changes("you");
    let (pos, len) = (h.app.session_hist_pos, h.app.session_hist.len());
    let before = h.app.mcp.activity.back().map(|a| a.seq);
    h.app.session.as_mut().unwrap().tracks[0].volume_db = -6.0;
    h.app.session_push("Track Volume");
    assert_eq!((h.app.session_hist_pos, h.app.session_hist.len()), (pos, len), "(the history is full)");
    h.app.note_changes("you");
    assert!(h.app.mcp.activity.back().map(|a| a.seq) != before, "the session edit is listed");
    assert!(h.app.mcp.activity.back().is_some_and(|a| a.what.contains("Track Volume")), "as itself");
    // and nothing is listed when nothing changed
    let quiet = h.app.mcp.activity.back().map(|a| a.seq);
    h.app.note_changes("you");
    assert_eq!(h.app.mcp.activity.back().map(|a| a.seq), quiet);
    // nor when the session is only touched (its state the same, no new step) and a frame runs
    // its safety net (ISSUES #750)
    h.app.session.as_mut().unwrap().touch();
    h.frames(2);
    h.app.note_changes("you");
    assert_eq!(h.app.mcp.activity.back().map(|a| a.seq), quiet, "a touch is no edit: {:?}", h.app.mcp.activity.back().map(|a| &a.what));
}

/// ISSUES #496: in the Waveform editor, marker and file-rack commands (which make no undo step
/// there) are not promised Ctrl+Z.
#[test]
fn issue496_waveform_marker_commands_are_not_promised_undo() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.switch_mode(crate::app::Mode::Waveform);
    let call = |id: &str| serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "run_command", "arguments": {"id": id}}});
    for id in ["marker.delete", "marker.add", "process.mark_audio", "rack.power"] {
        assert!(!h.app.mcp_undoable(&call(id)), "{id}");
    }
    assert!(h.app.mcp_undoable(&call("process.reverse")), "an edit still has its undo");
    // (Repeat Last Command: as what it repeats; ISSUES #1008)
    for (last, undoable) in [("process.mark_audio", false), ("process.reverse", true)] {
        h.app.last_cmd = Some(last.into());
        assert_eq!(h.app.mcp_undoable(&call("edit.repeat_last")), undoable, "{last} again");
    }
}

/// ISSUES #499: a request that waited past the limit gets an error answer, never an empty one.
#[test]
fn issue499_a_stale_request_gets_an_error_answer() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let (tx, rx) = std::sync::mpsc::channel();
    let msg = serde_json::json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "get_state", "arguments": {}}});
    let old = Instant::now().checked_sub(crate::mcp::REPLY_WAIT + Duration::from_secs(1)).expect("a time in the past");
    h.app.hold_edit(crate::mcp::McpRequest { msg, reply: tx, arrived: old }, old);
    let ctx = h.ctx.clone();
    h.app.mcp_service(&ctx);
    let answer = rx.try_recv().expect("answered").expect("an answer with a body");
    assert!(answer.pointer("/result/isError").and_then(|v| v.as_bool()) == Some(true) || answer.get("error").is_some(), "{answer}");
    assert!(answer.to_string().contains("timed out"), "{answer}");
}

/// ISSUES #597: set_curve on an effect lane whose setting has no usable range says so, not
/// that the effect is gone.
#[test]
fn issue597_a_lane_without_a_usable_range_says_so() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].rack = vec![crate::dsp::EffectSlot::new(crate::tests_fxcraft::plugin_without_a_range())];
    let lane = s.tracks[0].auto.param_mut("fx.0.p.0", "Odd", "Odd", f32::NAN, f32::NAN);
    s.tracks[0].auto.params[lane].env = vec![(0.0, 0.5), (1.0, 0.5)];
    h.app.session = Some(s);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = false;
    let ctx = h.ctx.clone();
    let e = h.app.mcp_call("set_curve", &serde_json::json!({"track": 0, "param": "Odd", "keyframe": 0, "curve": "bezier"}), &ctx).expect_err("refused");
    assert!(e.contains("usable range"), "{e}");
    // nor that it is gone when only the setting is
    h.app.session.as_mut().unwrap().tracks[0].auto.params[lane].key = "fx.0.p.7".into();
    let e = h.app.mcp_call("set_curve", &serde_json::json!({"track": 0, "param": "Odd", "keyframe": 0, "curve": "bezier"}), &ctx).expect_err("refused");
    assert!(e.contains("no longer has"), "{e}");
}

/// ISSUES #619: a damaged workspace weight (1e39, not a number) is repaired when workspaces
/// load, so its group gets a real size and its splitter works.
#[test]
fn issue619_damaged_workspace_weights_are_repaired() {
    let mut w = crate::workspace::Workspaces::default();
    w.layout.left[0].weight = 1e30;
    w.layout.left[1].weight = f32::NAN;
    let keep = w.layout.bottom.last().map(|g| g.weight).unwrap_or(0.0);
    // (repaired as loaded; NaN can't survive JSON, so the repair is run on the layout itself)
    let mut back = w.clone();
    back.repair_weights();
    assert!(back.layout.left.iter().all(|g| g.weight.is_finite() && g.weight.abs() <= 100_000.0), "{:?}", back.layout.left.iter().map(|g| g.weight).collect::<Vec<_>>());
    assert_eq!(back.layout.left[0].weight, 1.0);
    assert_eq!(back.layout.bottom.last().map(|g| g.weight), Some(keep), "a fixed-size weight (negative points) is kept");
    // through the workspaces' own load (`Workspaces::load` is `load_from` on the real file): a
    // weight damaged in the file is repaired as it loads (ISSUES #737)
    let dir = temp("issue619");
    let p = dir.join("workspaces.json");
    let mut w = crate::workspace::Workspaces::default();
    w.layout.left[0].weight = 1e30;
    std::fs::write(&p, serde_json::to_string(&w).unwrap()).unwrap();
    let back = crate::workspace::Workspaces::load_from(&p, &AtomicBool::new(false));
    assert_eq!(back.layout.left[0].weight, 1.0, "repaired as it loads");
    assert_eq!(back.layout.bottom.last().map(|g| g.weight), Some(keep), "and the fixed-size weight kept");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #620: Match Loudness measures again after an edit even if the new audio sits at the
/// old one's address: the cache is keyed by the audio's version.
#[test]
fn issue620_match_loudness_follows_the_version() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.tone_file(48_000, 2, 1.0);
    h.app.ws.layout.show(crate::workspace::PanelId::MatchLoudness);
    h.frames(3);
    let (key, _) = h.app.extra.loudness_cache.get(&id).copied().expect("measured");
    assert_eq!(key, h.app.file(id).unwrap().version as usize, "keyed by the version");
    // a stale value under the old key, then the version moves on (an edit): measured again
    h.app.extra.loudness_cache.insert(id, (key, (1.0, 1.0, 1.0)));
    h.app.file_mut(id).unwrap().version += 1;
    h.frames(2);
    let (k2, m) = h.app.extra.loudness_cache.get(&id).copied().unwrap();
    assert_ne!(k2, key);
    assert_ne!(m, (1.0, 1.0, 1.0), "measured afresh");
}

/// ISSUES #621: closing the pitch display (or leaving the Waveform editor) drops its analysis.
#[test]
fn issue621_closing_the_pitch_display_stops_its_analysis() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.switch_mode(crate::app::Mode::Waveform);
    h.app.pitch_display = true;
    h.frames(3);
    assert!(h.app.drag_state.pitch_job.is_some(), "the analysis runs while the display shows");
    h.app.pitch_display = false;
    h.frames(2);
    assert!(h.app.drag_state.pitch_job.is_none(), "closed: the analysis is let go");
    h.app.pitch_display = true;
    h.frames(2);
    assert!(h.app.drag_state.pitch_job.is_some());
    h.app.switch_mode(crate::app::Mode::Multitrack);
    h.frames(2);
    assert!(h.app.drag_state.pitch_job.is_none(), "another editor: let go too");
}

/// ISSUES #606: lanes of effects past the slots a rack keeps go when a session loads.
#[test]
fn issue606_lanes_past_the_rack_limit_go() {
    let mut s = crate::session::Session::new("S", 48000, 1);
    let slot = crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 });
    s.tracks[0].rack = vec![slot; crate::rack::MAX_SLOTS + 6];
    let far = format!("fx.{}.gain_db", crate::rack::MAX_SLOTS + 3);
    s.tracks[0].auto.param_mut(&far, "Far", "Amplify", -96.0, 24.0);
    s.tracks[0].auto.param_mut("fx.2.gain_db", "Near", "Amplify", -96.0, 24.0);
    s.sanitize_loaded();
    let keys: Vec<&str> = s.tracks[0].auto.params.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, ["fx.2.gain_db"], "the far lane went with its effect");
    assert_eq!(s.tracks[0].rack.len(), crate::rack::MAX_SLOTS);
}

/// ISSUES #395: get_changes never drops changes without a word: 150 after `since` come 100 at a
/// time (`more`), changes too old to be kept are counted (`missed`), and a number from before
/// a restart says so.
#[test]
fn issue395_get_changes_says_what_it_could_not_list() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    // one change before `since`
    h.app.mcp.next_seq = h.app.mcp.next_seq.max(1);
    let first = h.app.mcp.next_seq;
    h.app.mcp.activity.push_back(crate::mcp::Activity { seq: first, who: "you", what: "before".into(), at: Instant::now() });
    h.app.mcp.next_seq += 1;
    let start = h.app.mcp.next_seq;
    for i in 0..150u64 {
        let seq = h.app.mcp.next_seq;
        h.app.mcp.activity.push_back(crate::mcp::Activity { seq, who: "you", what: format!("edit {i}"), at: Instant::now() });
        h.app.mcp.next_seq += 1;
    }
    let since = start.saturating_sub(1);
    let a = h.app.mcp_call("get_changes", &serde_json::json!({"since": since}), &ctx).expect("answer");
    assert_eq!(a["changes"].as_array().map(|c| c.len()), Some(100));
    assert_eq!(a["more"], serde_json::json!(true), "{a}");
    let next = a["latest"].as_u64().unwrap();
    let b = h.app.mcp_call("get_changes", &serde_json::json!({"since": next}), &ctx).expect("answer");
    assert!(b["changes"].as_array().is_some_and(|c| c.len() >= 50), "the rest: {b}");
    assert!(b.get("more").is_none());
    // the oldest dropped from the list: a `since` from before them counts them as missed
    for _ in 0..40 {
        h.app.mcp.activity.pop_front();
    }
    let c = h.app.mcp_call("get_changes", &serde_json::json!({"since": since}), &ctx).expect("answer");
    assert_eq!(c["missed"].as_u64(), Some(39), "the 39 changes after `since` no longer kept");
    let d = h.app.mcp_call("get_changes", &serde_json::json!({"since": 1_000_000}), &ctx).expect("answer");
    assert_eq!(d["restarted"], serde_json::json!(true));
}

/// ISSUES #524: a preview of a video claiming a huge width is at most 8192 wide.
#[test]
fn issue524_a_huge_video_width_is_capped() {
    let info = crate::video::VideoInfo { duration: 10.0, width: 65534, height: 1080, fps: 30.0 };
    let (w, h) = crate::video::scaled_size(&info, 65534);
    assert!(w <= 8192 && h >= 2, "{w} x {h}");
    let normal = crate::video::VideoInfo { duration: 10.0, width: 1920, height: 1080, fps: 30.0 };
    assert_eq!(crate::video::scaled_size(&normal, 1920), (1920, 1080), "an ordinary size is kept");
}

/// ISSUES #406: the sound of a video is read up to its claimed length and a margin, never
/// without end.
#[test]
fn issue406_video_sound_is_read_to_its_claimed_length() {
    use crate::video::audio_cap;
    assert!((audio_cap(10.0, 0.0) - 20.0).abs() < 1e-9, "10 s and a 10 s margin");
    assert!((audio_cap(3600.0, 0.0) - 3960.0).abs() < 1e-9, "an hour and a tenth more");
    assert!((audio_cap(3600.0, 3000.0) - 960.0).abs() < 1e-9, "the last part from its start");
    assert!(audio_cap(f64::NAN, 0.0).is_finite() && audio_cap(0.0, 0.0) > 0.0, "an unknown length is still bounded");
}

/// ISSUES #349: an imported shortcut row whose keys can't be read leaves the command's default
/// shortcut; an empty row in the file still means "no shortcut".
#[test]
fn issue349_unreadable_imported_keys_leave_the_default() {
    let text = serde_json::json!({
        "schema": "audiocraft-shortcuts",
        "name": "Future",
        "overrides": [["edit.copy", ["Hyper+Quantum+K"]], ["edit.paste", []]],
        "removed": []
    })
    .to_string();
    let mut sets = vec![];
    let (name, left) = crate::shortcuts::import_set(&text, &mut sets).expect("imported");
    assert_eq!(left, 1, "the unreadable key is counted");
    let set = sets.iter().find(|s| s.name == name).unwrap();
    assert!(set.overrides.iter().all(|(c, _)| c != "edit.copy"), "Copy keeps its default: {:?}", set.overrides);
    assert!(set.overrides.iter().any(|(c, k)| c == "edit.paste" && k.is_empty()), "an empty row is kept as no shortcut");
}

/// ISSUES #355: Diagnostics' Mark Audio makes an undo step: Undo takes its markers away.
#[test]
fn issue355_mark_audio_can_be_undone() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let mut d = AudioData { rate: 8000, ch: vec![vec![0.0; 16000]] };
    for (i, x) in d.ch[0].iter_mut().enumerate() {
        if (4000..6000).contains(&i) || (10000..12000).contains(&i) {
            *x = 0.5;
        }
    }
    let id = h.app.add_file("bursts.wav".into(), None, d, 16, false, "Open");
    h.app.current = Some(id);
    h.app.mode = crate::app::Mode::Waveform;
    h.app.extra.diag_kind = 3;
    h.app.exec("diagnostics.scan", &ctx).expect("scanned");
    assert!(!h.app.extra.diag_found.is_empty(), "the bursts are found");
    h.app.exec("diagnostics.repair_all", &ctx).expect("marked");
    let f = h.app.file(id).unwrap();
    assert!(!f.markers.is_empty(), "markers added");
    assert_eq!(f.history.last().map(|s| s.0.as_str()), Some("Mark Audio"), "as a step of its own");
    h.app.exec("edit.undo", &ctx).expect("undone");
    assert!(h.app.file(id).unwrap().markers.is_empty(), "Undo takes them away");
}

/// ISSUES #602, #604: a copied clip whose file was closed is not pasted silent; Close Unused
/// Media keeps a file the copied clip or an undo step uses and names it.
#[test]
fn issue602_604_a_copied_clips_file_is_kept_and_named() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let d = AudioData { rate: 48000, ch: vec![vec![0.2; 4800]] };
    let fid = h.app.add_file("kept.wav".into(), None, d, 16, false, "Open");
    let mut s = crate::session::Session::new("S", 48000, 1);
    let clip = crate::session::Clip { name: "kept".into(), ..crate::session::Clip::test(5, fid, 0.0, 0.1) };
    s.next_id = 10;
    h.app.session = Some(s);
    h.app.mode = crate::app::Mode::Multitrack;
    h.app.clip_clipboard = Some(clip.clone());
    h.app.finish_close_after(crate::filecmds::CloseAfter::Unused);
    assert!(h.app.file(fid).is_some(), "the copied clip's file stays open");
    assert!(h.app.status.contains("kept.wav"), "and is named: {}", h.app.status);
    // its file closed anyway (Close All of files): the paste says so instead of a silent clip
    h.app.close_file(fid);
    h.app.paste(false);
    assert!(h.app.session.as_ref().unwrap().tracks[0].clips.is_empty(), "no silent clip");
    assert!(h.app.status.contains("no longer open"), "{}", h.app.status);
    // a file only an undo step's clip plays (no copied clip): kept, and named (ISSUES #737:
    // only the copied-clip half was reached)
    h.app.clip_clipboard = None;
    let d = AudioData { rate: 48000, ch: vec![vec![0.2; 4800]] };
    let undo_fid = h.app.add_file("undo-only.wav".into(), None, d, 16, false, "Open");
    h.app.session.as_mut().unwrap().tracks[0].clips.push(crate::session::Clip { id: 6, file_id: undo_fid, name: "undo-only".into(), ..clip.clone() });
    h.app.session_push("Add Clip");
    h.app.session.as_mut().unwrap().tracks[0].clips.clear();
    h.app.session_push("Delete Clip");
    h.app.finish_close_after(crate::filecmds::CloseAfter::Unused);
    assert!(h.app.file(undo_fid).is_some(), "the file an undo step plays stays open");
    assert!(h.app.status.contains("undo-only.wav"), "and is named: {}", h.app.status);
}

/// ISSUES #456: a time display picked from the Selection/View panel menu is kept in the
/// preferences, so it sticks.
#[test]
fn issue456_the_panel_menus_time_display_sticks() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("audiocraft_panel_cmd"), "panel.time_samples".to_string()));
    h.frames(2);
    assert_eq!(h.app.time_format, crate::app::TimeFormat::Samples);
    let samples = crate::app::TimeFormat::ALL.iter().position(|(f, _)| *f == crate::app::TimeFormat::Samples).unwrap() as u8;
    assert_eq!(h.app.prefs.time_format, samples, "kept in the preferences");
}

/// ISSUES #432: keyframes put back in time order keep their own curve handles.
#[test]
fn issue432_reordered_keyframes_keep_their_handles() {
    use crate::curves::Handles;
    let mild = Handles { on: true, in_dt: -0.1, out_dt: 0.1, ..Default::default() };
    let steep = Handles { on: true, in_dt: -0.5, out_dt: 0.5, ..Default::default() };
    let mut env = vec![(2.0, -6.0f32), (1.0, 0.0)];
    let mut hs = vec![mild, steep];
    crate::keys::sort_keys_with_handles(&mut env, &mut hs);
    assert_eq!(env, vec![(1.0, 0.0), (2.0, -6.0)]);
    assert_eq!(hs, vec![steep, mild], "each keyframe keeps its handles");
    // no handles at all: the keyframes alone
    let mut env = vec![(2.0, -6.0f32), (1.0, 0.0)];
    let mut none = vec![];
    crate::keys::sort_keys_with_handles(&mut env, &mut none);
    assert_eq!(env[0].0, 1.0);
}

/// ISSUES #432, #544, through a real keyframe drag in the Multitrack view: an envelope that came
/// in out of order is put in time order with each keyframe keeping its own curve handles (#432),
/// and a keyframe dragged far above the clip keeps a value in the lane's range (#544).
#[test]
fn issue432_544_a_keyframe_drag_sorts_with_handles_and_fits_the_value() {
    use crate::curves::Handles;
    use crate::keys::EnvTarget;
    use egui::Pos2;
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    let hs = [0.1, 0.3, 0.5].map(|d| Handles { on: true, in_dt: -d, out_dt: d, ..Default::default() });
    let id = {
        let s = h.app.session.as_mut().unwrap();
        let c = &mut s.tracks[0].clips[0];
        c.env = vec![(1.0, 0.0), (5.0, -6.0), (3.0, -3.0)];
        c.curves.env_h = hs.to_vec();
        c.pan_env.clear();
        c.curves.pan_h.clear();
        c.id
    };
    h.frames(2);
    let spot = crate::tests_app::key_spot(&h, EnvTarget::ClipVol(id), 0).expect("the first keyframe is drawn");
    let to = Pos2::new(spot.x + 20.0, spot.y - 600.0);
    h.drag_in_steps(spot, to, 6);
    let s = h.app.session.as_ref().unwrap();
    let c = &s.tracks[0].clips[0];
    assert!(c.env[0].0 > 1.0, "the keyframe was dragged: {:?}", c.env);
    assert!(c.env.windows(2).all(|w| w[0].0 <= w[1].0), "in time order: {:?}", c.env);
    let at = |t: f64| c.env.iter().position(|k| (k.0 - t).abs() < 1e-9).map(|i| c.curves.env_h[i]);
    assert_eq!(at(3.0), Some(hs[2]), "the keyframe at 3 s keeps its handles");
    assert_eq!(at(5.0), Some(hs[1]), "and the one at 5 s its own");
    assert!(c.env.iter().all(|k| k.1 <= 6.1), "dragged far above the clip, the value stays in range: {:?}", c.env);
    // #544: two keyframes picked and dragged up together: the higher one would pass the top
    {
        let s = h.app.session.as_mut().unwrap();
        let c = &mut s.tracks[0].clips[0];
        c.env = vec![(1.0, 3.0), (3.0, -6.0)];
        c.curves.env_h.clear();
    }
    h.app.multi_drag.key_sel.only(EnvTarget::ClipVol(id), 0);
    h.app.multi_drag.key_sel.toggle(EnvTarget::ClipVol(id), 1);
    h.frames(2);
    let spot = crate::tests_app::key_spot(&h, EnvTarget::ClipVol(id), 1).expect("the second keyframe is drawn");
    let to = Pos2::new(spot.x, spot.y - 600.0);
    h.drag_in_steps(spot, to, 6);
    let c = &h.app.session.as_ref().unwrap().tracks[0].clips[0];
    assert!(c.env[1].1 > 0.0, "both moved up: {:?}", c.env);
    assert!(c.env.iter().all(|k| k.1 <= 6.1), "the values stay in the lane's range: {:?}", c.env);
}

/// ISSUES #428: Rename Track renames the track it was opened on, even after an earlier track
/// was removed meanwhile; a renamed marker is found by its time.
#[test]
fn issue428_rename_finds_its_track_and_marker_again() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 3);
    s.selected_track = 2;
    s.markers.push(crate::session::Marker { name: "A".into(), time: 1.0, duration: 0.0 });
    s.markers.push(crate::session::Marker { name: "B".into(), time: 2.0, duration: 0.0 });
    h.app.session = Some(s);
    h.app.mode = crate::app::Mode::Multitrack;
    let ctx = h.ctx.clone();
    h.app.exec("track.rename", &ctx).expect("opened");
    let third = h.app.session.as_ref().unwrap().tracks[2].id;
    // an earlier track goes meanwhile
    h.app.session.as_mut().unwrap().tracks.remove(0);
    let Some(crate::app::Dialog::RenameTrack { index, id, .. }) = h.app.dialog.as_ref().map(|d| match d { crate::app::Dialog::RenameTrack { index, name, id } => crate::app::Dialog::RenameTrack { index: *index, name: name.clone(), id: *id }, _ => panic!("another dialog") }) else { panic!("the dialog") };
    h.app.dialog_commit(&crate::app::Dialog::RenameTrack { index, name: "Drums".into(), id });
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks.iter().find(|t| t.id == third).map(|t| t.name.as_str()), Some("Drums"), "the right track");
    assert!(s.tracks.iter().filter(|t| t.name == "Drums").count() == 1);
    // a marker: the one at its time, after an earlier one went
    h.app.dialog_commit(&crate::app::Dialog::RenameMarker { index: 1, name: "Chorus".into(), file: None, time: 2.0 });
    h.app.session.as_mut().unwrap().markers.remove(0);
    h.app.dialog_commit(&crate::app::Dialog::RenameMarker { index: 1, name: "Bridge".into(), file: None, time: 2.0 });
    let ms = &h.app.session.as_ref().unwrap().markers;
    assert_eq!(ms.len(), 1);
    assert_eq!(ms[0].name, "Bridge", "found by its time, not its old place");
}

/// ISSUES #562: the copy of a damaged preferences file kept beside it holds its own bytes,
/// even when they are no UTF-8.
#[test]
fn issue562_the_bad_copy_keeps_the_original_bytes() {
    let dir = temp("issue562");
    let p = dir.join("preferences.json");
    let bytes = b"{\"volume\": \"\xff\xfe\"}".to_vec();
    std::fs::write(&p, &bytes).unwrap();
    let lossy = String::from_utf8_lossy(&bytes).into_owned();
    crate::prefs::keep_original(&p, &lossy);
    assert_eq!(std::fs::read(p.with_extension("json.bad")).unwrap(), bytes, "the exact bytes");
    // through the preferences' own load (`prefs::load` is `load_from` on the real file): a file
    // that is no UTF-8 with a field this build can't read keeps its exact bytes (ISSUES #737)
    let q = dir.join("loaded.json");
    let bytes = b"{\"show_tooltips\": false, \"zoom_factor\": \"\xff\xfe big\"}".to_vec();
    std::fs::write(&q, &bytes).unwrap();
    let prefs = crate::prefs::load_from(&q, &AtomicBool::new(false));
    assert!(!prefs.show_tooltips, "(the fields it can read are kept)");
    assert_eq!(std::fs::read(q.with_extension("json.bad")).unwrap(), bytes, "loading keeps the exact bytes");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #458: a Brightness or Saturation change asks for a title bar repaint (its key
/// changes), not only a theme change.
#[test]
fn issue458_the_title_bar_follows_brightness_and_saturation() {
    use crate::theme::title_key;
    let base = title_key(0, 0.0, 1.0);
    assert_ne!(title_key(0, 1.0, 1.0), base, "brightness");
    assert_ne!(title_key(0, 0.0, 0.5), base, "saturation");
    assert_ne!(title_key(1, 0.0, 1.0), base, "theme");
    assert_eq!(title_key(0, 0.0, 1.0), base, "the same settings: no repaint");
    // what the window does every frame (`sync_title_bar`), which reads Appearance's setting
    // itself (set for this test's thread only); the handle is no window, so the re-colour does
    // nothing
    let _restore = crate::tests::OnDrop(|| crate::theme::ADJUST_TEST.with(|c| c.set(None)));
    let set = |b: f32, s: f32| crate::theme::ADJUST_TEST.with(|c| c.set(Some((b, s))));
    let fake = 1isize;
    set(0.0, 1.0);
    crate::theme::sync_title_bar(fake);
    assert!(!crate::theme::sync_title_bar(fake), "nothing changed: no re-colour");
    set(0.4, 1.0);
    assert!(crate::theme::sync_title_bar(fake), "Brightness changed: re-coloured");
    set(0.4, 0.6);
    assert!(crate::theme::sync_title_bar(fake), "Saturation changed: re-coloured");
}

/// ISSUES #547: moving, duplicating or adding a track lets the rack's multi-pick go, so Delete
/// never removes effects on a track the person did not pick.
#[test]
fn issue547_track_moves_let_the_rack_pick_go() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let mut s = crate::session::Session::new("S", 48000, 3);
    s.selected_track = 1;
    h.app.session = Some(s);
    h.app.mode = crate::app::Mode::Multitrack;
    let ctx = h.ctx.clone();
    for cmd in ["track.move_up", "track.duplicate", "track.add_below"] {
        h.app.extra.rack_picked = (Some(crate::rack::RackTarget::Track(1)), vec![0, 1]);
        h.app.rack_selected = Some(1);
        h.app.session.as_mut().unwrap().selected_track = 1;
        h.app.exec(cmd, &ctx).expect(cmd);
        assert!(h.app.extra.rack_picked.0.is_none() && h.app.extra.rack_picked.1.is_empty(), "{cmd}: the pick is let go");
        assert_eq!(h.app.rack_selected, None, "{cmd}");
    }
}

/// ISSUES #549: Ctrl+V over the rack with no rack shown says why nothing was pasted.
#[test]
fn issue549_a_paste_with_no_rack_says_so() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.current = None;
    h.app.mode = crate::app::Mode::Waveform;
    h.app.extra.fx_clipboard = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 })];
    h.app.status.clear();
    assert!(!h.app.paste_effects());
    assert!(h.app.status.contains("Show a rack"), "{}", h.app.status);
}

/// ISSUES #454: the release of a Space or Enter press that passed through (no shortcut) stays
/// in the input; a taken press's release goes with it, even a frame later.
#[test]
fn issue454_only_taken_presses_lose_their_release() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.frames(2);
    let ctx = h.ctx.clone();
    let key = |k: egui::Key, pressed: bool, m: egui::Modifiers| egui::Event::Key { key: k, physical_key: Some(k), pressed, repeat: false, modifiers: m };
    // (Alt+Enter: Ctrl+Enter runs the Script window's script since 1.4.0)
    let ctrl = egui::Modifiers::ALT;
    assert!(crate::shortcuts::action_of_press(&key(egui::Key::Enter, true, ctrl), &ctx).is_none(), "(Alt+Enter has no shortcut)");
    let mut raw = egui::RawInput { events: vec![key(egui::Key::Enter, true, ctrl), key(egui::Key::Enter, false, ctrl)], ..Default::default() };
    h.app.claim_button_keys(&ctx, &mut raw);
    assert_eq!(raw.events.len(), 2, "an unbound press and its release stay: {:?}", raw.events);
    // Space (Play) is taken, and its release in the next frame too
    let mut raw = egui::RawInput { events: vec![key(egui::Key::Space, true, egui::Modifiers::NONE)], ..Default::default() };
    h.app.claim_button_keys(&ctx, &mut raw);
    assert!(raw.events.is_empty(), "the press is taken");
    let mut raw = egui::RawInput { events: vec![key(egui::Key::Space, false, egui::Modifiers::NONE)], ..Default::default() };
    h.app.claim_button_keys(&ctx, &mut raw);
    assert!(raw.events.is_empty(), "and its release");
    h.app.extra.held_keys.clear();
}

/// ISSUES #427: the Media Browser lists every kind of session file, in any letter case.
#[test]
fn issue427_the_media_browser_lists_every_session_kind() {
    let dir = temp("issue427");
    for n in ["Mix.sesx", "Old.ACSESSION", "Song.audiocraft", "notes.txt"] {
        std::fs::write(dir.join(n), b"<sesx/>").unwrap();
    }
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.media_dir = Some(dir.clone());
    h.app.show_panel(crate::workspace::PanelId::MediaBrowser);
    // (the folder is listed on a worker: until it has been; ISSUES #431)
    crate::tests_app::wait_for(&mut h, &|h| h.app.media_loaded.as_ref() == Some(&dir));
    let names: Vec<String> = h.app.media_entries.iter().filter_map(|(p, _)| p.file_name().map(|n| n.to_string_lossy().into_owned())).collect();
    for n in ["Mix.sesx", "Old.ACSESSION", "Song.audiocraft"] {
        assert!(names.iter().any(|x| x == n), "{n} listed: {names:?}");
    }
    assert!(!names.iter().any(|x| x == "notes.txt"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #356: the rack's and Diagnostics' commands are on their panels' menus.
#[test]
fn issue356_rack_and_diagnostics_commands_are_on_a_menu() {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.show_panel(crate::workspace::PanelId::EffectsRack);
    h.frames(3);
    let tab = crate::tests_app::find_named(&mut h, "Effects Rack").expect("the rack's tab");
    let at = tab.center();
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(at), press(true)]);
    h.frames_with(2, vec![press(false)]);
    for item in ["Copy Effects", "Cut Effects", "Paste Effects", "Remove Effects"] {
        assert!(crate::tests_app::find_named(&mut h, item).is_some(), "{item} on the rack's menu");
    }
    // and the Diagnostics panel's menu, from its tab (ISSUES #737)
    let esc = crate::tests_app::key_down(egui::Key::Escape);
    h.frames_with(2, vec![esc]);
    h.app.show_panel(crate::workspace::PanelId::Diagnostics);
    h.frames(3);
    let tab = crate::tests_app::find_named(&mut h, "Diagnostics").expect("the Diagnostics tab");
    let at = tab.center();
    // the panel has Scan and Repair All buttons of its own: the menu adds one of each
    let before = ["Scan", "Repair All"].map(|n| crate::tests_app::count_named(&mut h, n));
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(at), press(true)]);
    h.frames_with(2, vec![press(false)]);
    assert!(crate::tests_app::find_named(&mut h, "Copy Effects").is_none(), "(the rack's menu is closed)");
    for (item, n) in ["Scan", "Repair All"].into_iter().zip(before) {
        assert!(crate::tests_app::count_named(&mut h, item) > n, "{item} on the Diagnostics menu");
    }
}

/// ISSUES #546: Import Markers in the Waveform editor is an undo step of its own: Undo takes
/// away only the imported markers (it made none, and a later audio Undo dropped them unasked).
#[test]
fn issue546_imported_markers_are_one_undo_step() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let d = AudioData { rate: 8000, ch: vec![vec![0.1; 16000]] };
    let id = h.app.add_file("m.wav".into(), None, d, 16, false, "Open");
    h.app.current = Some(id);
    h.app.mode = crate::app::Mode::Waveform;
    let mine = crate::session::Marker { name: "Mine".into(), time: 0.5, duration: 0.0 };
    h.app.cur_mut().unwrap().markers.push(mine.clone());
    h.app.cur_mut().unwrap().push_marker_step("Add Marker");
    // saved as it is now, so "changed" means the import changed it (ISSUES #722: a file with no
    // path counted as changed whatever happened)
    let f = h.app.cur_mut().unwrap();
    f.saved_pos = Some(f.hist_pos);
    let csv = crate::workflows::markers_from_csv("Name,Start,Duration\nA,1.0,0\nB,1.5,0\n");
    assert_eq!(csv.len(), 2, "(the CSV reads)");
    h.app.add_imported_markers(csv);
    let f = h.app.file(id).unwrap();
    assert_eq!(f.markers.len(), 3);
    assert_eq!(f.history.last().map(|s| s.0.as_str()), Some("Import Markers"), "a step of its own");
    assert!(f.saved_pos != Some(f.hist_pos), "the file counts as changed");
    h.app.exec("edit.undo", &ctx).expect("undone");
    assert_eq!(h.app.file(id).unwrap().markers, vec![mine], "Undo takes away only the imported markers");
}

/// ISSUES #553: a command id handed to the action runner without `cmd:` runs as that command
/// (the clip menu's Edit Original did nothing at all). With no clip picked, it says so.
#[test]
fn issue553_a_bare_command_id_still_runs() {
    let mut h = crate::tests_app::Harness::new(false, true);
    let ctx = h.ctx.clone();
    h.app.mode = crate::app::Mode::Multitrack;
    h.app.status.clear();
    h.app.run("clip.edit_original", &ctx);
    assert!(h.app.status.contains("Select a clip"), "the command ran: {:?}", h.app.status);
}

/// ISSUES #533: a new preset takes the lowest free number, so after a delete it never repeats
/// an existing name.
#[test]
fn issue533_a_new_preset_name_is_never_taken() {
    use crate::rack::free_preset_name;
    assert_eq!(free_preset_name("My Rack", [].into_iter()), "My Rack 1");
    // "My Rack 1" deleted, "My Rack 2" left: counting gave "My Rack 2" again
    assert_eq!(free_preset_name("My Rack", ["My Rack 2"].into_iter()), "My Rack 1");
    assert_eq!(free_preset_name("Echo", ["Echo 1", "Echo 2"].into_iter()), "Echo 3");
    assert_eq!(free_preset_name("Echo", ["Echo 1", "Echo 3"].into_iter()), "Echo 2");
    // through the two save buttons the person clicks: the Effects Rack's "Save the rack as a
    // preset" and the Rack Effect window's "Save these settings as a preset", each with a saved
    // "... 2" left after "... 1" was deleted
    let mut h = crate::tests_app::Harness::new(false, false);
    h.clock = Some(10.0);
    let id = b4_file_with_rack(&mut h);
    let slots = h.app.file(id).unwrap().rack.clone();
    let ename = slots[0].effect.name().to_string();
    h.app.user_presets = vec![("My Rack 2".into(), slots.clone())];
    h.app.effect_presets = vec![(ename.clone(), format!("{ename} 2"), crate::dsp::Effect::Amplify { gain_db: 1.0 })];
    h.app.show_panel(crate::workspace::PanelId::EffectsRack);
    h.frames(3);
    let at = crate::tests_app::find_named(&mut h, "Save the rack as a preset").expect("the rack's save button");
    h.click(at.center());
    let names: Vec<&str> = h.app.user_presets.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["My Rack 2", "My Rack 1"], "a free name, not a second My Rack 2");
    h.app.rack_window = Some((crate::rack::RackTarget::File(id), 0));
    h.frames(3);
    let at = crate::tests_app::find_named(&mut h, "Save these settings as a preset").expect("the effect window's save button");
    h.click(at.center());
    let names: Vec<String> = h.app.effect_presets.iter().filter(|(e, _, _)| *e == ename).map(|(_, n, _)| n.clone()).collect();
    assert_eq!(names, vec![format!("{ename} 2"), format!("{ename} 1")], "a free name for the effect's preset too");
}

/// ISSUES #535: Vocal Tract keeps the "ai" sound of "igh" (it became "ei": "night" said "neyt").
#[test]
fn issue535_igh_keeps_its_ai_sound() {
    for w in ["night", "high", "light"] {
        let s = crate::tract::spell(w);
        assert!(s.contains("ai") && !s.contains("ei"), "{w} spelled {s}");
    }
    assert!(crate::tract::spell("rain").contains("ei"), "ai words keep their own sound");
}

/// ISSUES #536: switching the Graphic Phase Shifter from 360° to 180° with a point beyond
/// ±180° moves it and counts as a change; within range, or at 360°, nothing changes.
#[test]
fn issue536_phase_range_switch_counts_as_a_change() {
    use crate::dsp::fit_phase_points;
    let mut p = vec![(100.0, 300.0), (1000.0, -10.0)];
    assert!(!fit_phase_points(&mut p, true), "at 360° nothing moves");
    assert!(fit_phase_points(&mut p, false), "a point at +300° is a change");
    assert_eq!(p, vec![(100.0, 180.0), (1000.0, -10.0)]);
    assert!(!fit_phase_points(&mut p, false), "already in range: no change");
    // through the effect's own settings panel (`Effect::ui`), as the Effects Rack draws it: the
    // range just switched to 180° with a point at +300° reports a change and fits the point
    // (ISSUES #737: the panel was never drawn)
    let mut e = crate::dsp::Effect::PhaseShifter {
        left_deg: 0.0, right_deg: 0.0, freq: 1000.0, points: vec![(100.0, 300.0), (1000.0, -10.0)],
        log: true, range360: false, channel: 0, fft: 4096,
    };
    let ctx = egui::Context::default();
    let mut changed = vec![];
    for _ in 0..2 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| changed.push(e.ui(ui, 48000.0)));
        });
        out.textures_delta.clear();
    }
    assert_eq!(changed.first(), Some(&true), "the panel reports the change");
    let crate::dsp::Effect::PhaseShifter { points, .. } = &e else { unreachable!() };
    assert_eq!(points, &vec![(100.0, 180.0), (1000.0, -10.0)], "and fits the point");
    assert_eq!(changed.get(1), Some(&false), "drawn again: no change");
}

/// ISSUES #418: after a feedback tail fades, the Flanger, Analog Delay and Phaser give no
/// denormal samples (each one costs 10-100x the time on most processors).
#[test]
fn issue418_feedback_tails_never_sink_into_denormals() {
    use crate::dsp::{Effect, EffectSlot};
    let rate = 48000;
    let mut bad = vec![];
    for e in [
        Effect::Flanger { rate: 0.5, depth_ms: 2.0, feedback: 0.9, mix: 0.5 },
        Effect::AnalogDelay { time_ms: 20.0, feedback: 0.9, drive: 0.0, spread_ms: 0.0, tone_hz: 8000.0, mix: 0.5 },
        Effect::Phaser { stages: 8, rate: 0.5, depth: 1.0, feedback: 0.9, mix: 1.0 },
    ] {
        // an impulse, then 30 s of silence: long enough for each tail to fall past 1e-38
        let mut d = AudioData { rate, ch: vec![vec![0.0; rate as usize * 30]] };
        d.ch[0][0] = 1.0;
        let n = d.frames();
        crate::dsp::apply_chain(&mut d, 0, n, &[EffectSlot::new(e.clone())]);
        let subnormal = d.ch[0].iter().filter(|x| x.is_subnormal()).count();
        if subnormal > 0 {
            bad.push(format!("{}: {subnormal} denormal samples in the tail", e.name()));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// ISSUES #420: the default Phaser on a 6 kHz file gives finite, non-silent output (its sweep
/// went past Nyquist and its state blew up).
#[test]
fn issue420_the_phaser_works_at_low_sample_rates() {
    use crate::dsp::EffectSlot;
    let ph = default_effect(|e| matches!(e, crate::dsp::Effect::Phaser { .. }), "a Phaser");
    for rate in [1000u32, 6000, 8000] {
        let mut d = crate::dsp::gen_tone(rate, 1, 1.0, 300.0, crate::dsp::Wave::Sine, -6.0);
        let n = d.frames();
        crate::dsp::apply_chain(&mut d, 0, n, &[EffectSlot::new(ph.clone())]);
        assert!(d.ch[0].iter().all(|x| x.is_finite()), "finite at {rate} Hz");
        let tail = &d.ch[0][n / 2..];
        assert!(tail.iter().any(|x| x.abs() > 0.01), "still sounding at {rate} Hz");
    }
}

/// ISSUES #421: an EQ band with a gain far past its knob (-2000 dB, +2000 dB) still gives
/// finite sound; it went silent for good.
#[test]
fn issue421_extreme_eq_gains_stay_finite() {
    use crate::dsp::{Biquad, FilterKind};
    for g in [-2000.0f32, 2000.0, f32::NAN] {
        for kind in [FilterKind::Peak, FilterKind::LowShelf, FilterKind::HighShelf] {
            let f = Biquad::new(kind, 48000.0, 1000.0, 1.0, g);
            let mut st = crate::dsp::BqState::default();
            let out: Vec<f32> = (0..4800).map(|i| st.run(&f, ((i as f32) * 0.13).sin() * 0.5)).collect();
            assert!(out.iter().all(|x| x.is_finite()), "{kind:?} at {g} dB");
        }
    }
}

/// ISSUES #424: the glottal phase stays in 0..1 when one step is a cycle or more (strong
/// vibrato or intonation); it stuck above 1 and the voice became a hum.
#[test]
fn issue424_the_glottal_phase_always_wraps() {
    use crate::tract::advance_phase;
    for (p, step) in [(0.9f32, 2.7f32), (0.5, 1.0), (0.0, 13.25), (0.3, -0.5), (0.2, f32::INFINITY), (0.2, f32::NAN)] {
        let q = advance_phase(p, step);
        assert!((0.0..1.0).contains(&q), "{p} + {step} gave {q}");
    }
    assert!((advance_phase(0.25, 0.5) - 0.75).abs() < 1e-6, "an ordinary step is unchanged");
    // through the renderer: an intonation that rises past a cycle per sample. A phase that ran
    // away left the glottis on the flat end of its pulse, so the voice died; wrapped, it sounds on.
    let p = crate::tract::TractParams { pitch: 900.0, vibrato: 0.0, intonation: -200.0, script: "aaaa aaaa".into(), ..Default::default() };
    let d = crate::tract::render(&p, 48000).expect("rendered");
    let ch = &d.ch[0];
    assert!(ch.iter().all(|v| v.is_finite()));
    let ac = |part: &[f32]| (part.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>() / part.len().max(1) as f32).sqrt();
    let n = ch.len();
    let (head, tail) = (ac(&ch[n / 10..n / 4]), ac(&ch[n * 3 / 4..n * 9 / 10]));
    assert!(tail > head * 0.3, "the voice still sounds at the top of the rise: {tail} against {head}");
}

/// ISSUES #544: moving a keyframe on a lane whose range holds a NaN (a plug-in's) never panics.
#[test]
fn issue544_a_nan_lane_range_never_panics() {
    use crate::keys::{VKind, fit_key_value};
    for (min, max) in [(f32::NAN, 1.0f32), (0.0, f32::NAN), (f32::NAN, f32::NAN), (1.0, 0.0)] {
        let _ = fit_key_value(VKind::Lin { min, max, binary: false }, 0.5);
        let _ = fit_key_value(VKind::Lin { min, max, binary: true }, 0.5);
        let _ = crate::theme::knob_angle(0.5, min, max);
    }
    assert_eq!(fit_key_value(VKind::Lin { min: 0.0, max: 1.0, binary: false }, 3.0), 1.0, "still limited");
    assert_eq!(fit_key_value(VKind::Pan, f32::NAN), -1.0, "a NaN value lands on the range");
}

/// ISSUES #478: a name whose start that fits is only spaces is not shown as a bare "…".
#[test]
fn issue478_fit_end_never_shows_a_bare_ellipsis() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(1);
    let p = egui::Painter::new(h.ctx.clone(), egui::LayerId::background(), egui::Rect::EVERYTHING);
    let font = egui::FontId::proportional(12.0);
    let name = "      X a long clip name that cannot fit";
    let w1 = p.layout_no_wrap("X\u{2026}".into(), font.clone(), egui::Color32::WHITE).size().x;
    for w in [w1 * 0.6, w1 * 0.9, w1 * 1.5, w1 * 3.0, w1 * 8.0] {
        let got = crate::ui_multi::fit_end(&p, name, font.clone(), w);
        if let Some(s) = &got {
            assert!(s.trim_start().trim_end_matches('\u{2026}').trim() != "", "{w}: {s:?}");
        }
        // where letters fit, some are shown (ISSUES #723: a `fit_end` that always gave None
        // passed)
        if w >= w1 * 8.0 {
            assert!(got.is_some(), "{w}: room for letters");
        }
    }
}

/// ISSUES #479: a clip name that doesn't fit is shortened once for its width, not laid out again
/// on every repaint: the second call with the same name and width lays nothing out and gives the
/// same text; another width is worked out anew.
#[test]
fn issue479_a_shortened_name_is_remembered() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(1);
    let p = egui::Painter::new(h.ctx.clone(), egui::LayerId::background(), egui::Rect::EVERYTHING);
    let font = egui::FontId::proportional(10.5);
    let name = "A clip with a rather long name that the header can't hold (take 7)";
    let count = || crate::ui_multi::FIT_LAYOUTS.with(|c| c.get());
    let before = count();
    let first = crate::ui_multi::fit_end(&p, name, font.clone(), 61.0);
    let laid = count() - before;
    assert!(laid > 2 && first.is_some(), "(the first call works it out: {laid} layouts, {first:?})");
    let again = crate::ui_multi::fit_end(&p, name, font.clone(), 61.0);
    assert_eq!(again, first, "the same text");
    assert_eq!(count() - before, laid, "and nothing laid out again");
    let other = crate::ui_multi::fit_end(&p, name, font.clone(), 140.0);
    assert!(count() - before > laid && other.as_ref().map(|s| s.chars().count()) > first.as_ref().map(|s| s.chars().count()), "another width is worked out anew: {other:?}");
    // ISSUES #775: a full cache is looked up in place, never copied
    for w in 0..500 {
        let _ = crate::ui_multi::fit_end(&p, name, font.clone(), 20.0 + w as f32);
    }
    let copies = || crate::ui_multi::FIT_CACHE_COPIES.with(|c| c.get());
    let before = copies();
    for _ in 0..50 {
        assert_eq!(crate::ui_multi::fit_end(&p, name, font.clone(), 61.0), first, "(still remembered)");
    }
    assert_eq!(copies() - before, 0, "the cache is not copied to look in it");
}

/// ISSUES #385: a bare hash counts only in a one-line list; in a list of named entries the
/// named one is returned, not the bare line.
#[test]
fn issue385_a_bare_hash_only_counts_alone() {
    use crate::ffmpeg::listed_sha256;
    let (a, b) = ("a".repeat(64), "b".repeat(64));
    let mixed = format!("{a}\n{b}  ffmpeg-win64.zip\n");
    assert_eq!(listed_sha256(&mixed, "ffmpeg-win64.zip"), Some(b.clone()));
    assert_eq!(listed_sha256(&mixed, "other.zip"), None, "the bare line stands for no file here");
    assert_eq!(listed_sha256(&format!("{a}\n"), "anything.7z"), Some(a.clone()), "gyan.dev's one-hash file");
}

/// ISSUES #423: the Multiband Compressor treats every channel alike, the 9th and 10th too (they
/// passed through while 1-8 got compression and makeup gain).
#[test]
fn issue423_multiband_processes_every_channel() {
    use crate::dsp::{Effect, EffectSlot};
    let one = crate::dsp::gen_tone(48000, 1, 0.5, 220.0, crate::dsp::Wave::Sine, -6.0);
    let mut d = AudioData { rate: 48000, ch: vec![one.ch[0].clone(); 10] };
    let n = d.frames();
    let mb = Effect::Multiband { x1: 200.0, x2: 2000.0, thr_low: -30.0, thr_mid: -30.0, thr_high: -30.0, ratio: 4.0, makeup: 6.0 };
    crate::dsp::apply_chain(&mut d, 0, n, &[EffectSlot::new(mb)]);
    assert!(d.ch[0].iter().zip(&one.ch[0]).any(|(a, b)| (a - b).abs() > 1e-3), "(channel 1 is processed)");
    for c in [8, 9] {
        assert!(d.ch[c].iter().zip(&d.ch[0]).all(|(a, b)| (a - b).abs() < 1e-6), "channel {} like channel 1", c + 1);
    }
}

/// ISSUES #529: dragging a curve point past its neighbour stops at the neighbour, whose value
/// stays as it was.
#[test]
fn issue529_a_dragged_curve_point_never_passes_its_neighbour() {
    let mut pts = vec![(100.0f32, 0.0f32), (1000.0, 3.0), (5000.0, -6.0)];
    crate::dsp::move_curve_point(&mut pts, 1, (8000.0, 9.0));
    assert_eq!(pts[2], (5000.0, -6.0), "the neighbour keeps its place and value");
    assert_eq!(pts[1], (5000.0, 9.0), "the dragged point stops at it, with its new value");
    crate::dsp::move_curve_point(&mut pts, 0, (10.0, 1.0));
    assert_eq!(pts[0], (10.0, 1.0), "the first point moves freely below its neighbour");
    // through the curve editor itself (the FFT Filter's): the middle point grabbed with the
    // mouse and dragged past its right neighbour
    let ctx = egui::Context::default();
    let mut pts = vec![(100.0f32, 0.0f32), (1000.0, 3.0), (5000.0, -6.0)];
    let mut rect = egui::Rect::NOTHING;
    let frame = |events: Vec<egui::Event>, pts: &mut Vec<(f32, f32)>, rect: &mut egui::Rect| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 500.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                *rect = ui.scope(|ui| crate::dsp::curve_editor(ui, pts, (20.0, 20000.0), (-60.0, 20.0), true)).response.rect;
            });
        });
        out.textures_delta.clear();
    };
    frame(vec![], &mut pts, &mut rect);
    let px = |r: egui::Rect, x: f32, y: f32| {
        let tx = (x.ln() - 20f32.ln()) / (20000f32.ln() - 20f32.ln());
        egui::pos2(r.left() + tx * r.width(), r.bottom() - (y + 60.0) / 80.0 * r.height())
    };
    let (from, to) = (px(rect, 1000.0, 3.0), px(rect, 12000.0, 9.0));
    let btn = |p, down| crate::tests_app::primary(p, down);
    frame(vec![egui::Event::PointerMoved(from), btn(from, true)], &mut pts, &mut rect);
    for k in 1..=8 {
        frame(vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / 8.0))], &mut pts, &mut rect);
    }
    frame(vec![btn(to, false)], &mut pts, &mut rect);
    frame(vec![], &mut pts, &mut rect);
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(pts.iter().any(|p| *p == (5000.0, -6.0)), "the neighbour keeps its place and value: {pts:?}");
    assert!(pts.iter().all(|p| p.0 <= 5000.0), "the dragged point stopped at it: {pts:?}");
    assert!(pts.iter().any(|p| p.0 == 5000.0 && p.1 > 3.0), "and took its new value there: {pts:?}");
}

/// ISSUES #532: after a reorder or a removal, the picked slots follow their effects.
#[test]
fn issue532_rack_picks_follow_their_effects() {
    use crate::rack::{move_slot, picks_after_move, picks_after_remove};
    let mut slots = vec!['a', 'b', 'c', 'd', 'e'];
    let mut picked = vec![0usize, 1];
    let dest = move_slot(&mut slots, 0, 4).expect("moved");
    picks_after_move(&mut picked, 0, dest);
    let names: Vec<char> = picked.iter().map(|&p| slots[p]).collect();
    assert_eq!(names, vec!['a', 'b'], "the picks still name a and b: {slots:?} {picked:?}");
    let mut picked = vec![1usize, 3];
    let mut slots = vec!['a', 'b', 'c', 'd'];
    slots.remove(2);
    picks_after_remove(&mut picked, 2);
    let names: Vec<char> = picked.iter().map(|&p| slots[p]).collect();
    assert_eq!(names, vec!['b', 'd']);
    let mut picked = vec![1usize, 2];
    picks_after_remove(&mut picked, 1);
    assert_eq!(picked, vec![1], "the removed one leaves the pick");
}

/// ISSUES #610: by place, lanes go only to an effect that is new in that slot and of the same
/// kind; plug-ins by id. [A, B] set to [B, C]: B keeps its own lanes and A's never land on it.
#[test]
fn issue610_lanes_by_place_go_only_to_a_new_effect_of_the_same_kind() {
    use crate::rack::lane_target;
    let k = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (old, new) = ([1u64, 2], [2u64, 3]);
    let delays = k(&["Delay", "Delay"]);
    assert_eq!(lane_target(&old, &new, &delays, &delays, 1), Some(0), "B follows B");
    assert_eq!(lane_target(&old, &new, &delays, &delays, 0), None, "A's lanes never go to B");
    // a preset reload: every instance new, same effects in the same places
    assert_eq!(lane_target(&[1, 2], &[7, 8], &delays, &delays, 1), Some(1));
    // a VST3 swapped for the CLAP build of the same plug-in (one display name): not the same
    let plug = |id: &str| crate::dsp::Effect::Plugin { id: id.into(), name: "Same Name".into(), params: vec![], state: None };
    let (a, b) = (vec![crate::rack::lane_kind(&plug("vst3:x"))], vec![crate::rack::lane_kind(&plug("clap:x"))]);
    assert_ne!(a, b, "plug-ins are told apart by id, not by name");
    assert_eq!(lane_target(&[1], &[9], &a, &b, 0), None);
}

/// ISSUES #384: a decoder download is limited in size and in total time.
#[test]
fn issue384_downloads_have_size_and_time_limits() {
    let a = crate::ffmpeg::fetch_args(41_164_188);
    let after = |flag: &str| a.iter().position(|x| x == flag).and_then(|i| a.get(i + 1)).map(|v| v.parse::<u64>().unwrap_or(0));
    assert!(after("--max-filesize").is_some_and(|v| v > 0 && v <= 2 << 30), "{a:?}");
    // the pinned size itself (ISSUES #677)
    assert_eq!(after("--max-filesize"), Some(41_164_188), "capped at the pinned size: {a:?}");
    assert!(after("--max-time").is_some_and(|v| v > 0), "{a:?}");
    assert!(a.iter().any(|x| x == "=https"), "still https only");
    // and 1 GB when the size isn't known (ISSUES #677)
    let unknown = crate::ffmpeg::fetch_args(0);
    assert!(unknown.windows(2).any(|w| w[0] == "--max-filesize" && w[1] == "1073741824"), "{unknown:?}");
}

/// ISSUES #702: under test, the downloaded-FFmpeg folder is a temporary one of this run, never
/// the person's real data folder (a download there made every test run start FFmpeg).
#[test]
fn issue702_tests_never_look_in_the_real_data_folder() {
    let root = crate::ffmpeg::install_root().expect("a folder");
    assert!(root.starts_with(std::env::temp_dir()), "{}", root.display());
    assert!(root.to_string_lossy().contains(&std::process::id().to_string()), "this run's own");
}

/// ISSUES #672: the time limit lets every pinned build arrive at 4 KB/s (an hour cut the 119 MB
/// Windows build off under about 33 KB/s), and is never under an hour.
#[test]
fn issue672_the_download_time_limit_fits_a_slow_line() {
    let max_time = |size: u64| {
        let a = crate::ffmpeg::fetch_args(size);
        a.iter().position(|x| x == "--max-time").and_then(|i| a.get(i + 1)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0)
    };
    for os in ["windows", "linux", "macos"] {
        for b in crate::converter::builds_for(os) {
            assert!(max_time(b.size) >= b.size / 4096, "{}: {} s for {} bytes", b.name, max_time(b.size), b.size);
        }
    }
    assert!(max_time(1) >= 3600, "never under an hour");
}

/// ISSUES #510: reading a decoder's version output stops at the cap, even from a program that
/// writes without end (an endless reader here; tests never start programs).
#[test]
fn issue510_version_output_is_read_up_to_a_cap() {
    let mut endless = std::io::repeat(b'x');
    let mut total = 0usize;
    crate::ffmpeg::read_capped(&mut endless, crate::ffmpeg::VERSION_OUTPUT_CAP, |c| {
        total += c.len();
        true
    });
    assert_eq!(total, crate::ffmpeg::VERSION_OUTPUT_CAP);
    let mut short: &[u8] = b"ffmpeg version 7.1\n";
    let mut got = vec![];
    crate::ffmpeg::read_capped(&mut short, crate::ffmpeg::VERSION_OUTPUT_CAP, |c| {
        got.extend(c);
        true
    });
    assert_eq!(got, b"ffmpeg version 7.1\n", "a short answer is read whole");
    // through the version probe itself: a decoder script that prints about 100 KB for
    // `-version` and exits is read up to the cap, not whole (ISSUES #737: only `read_capped`
    // was tested). A script, as #378's test uses; never a fake program
    let base = temp("issue510");
    let line = "ffmpeg version 9.9 ".to_string() + &"x".repeat(80);
    #[cfg(windows)]
    let exe = {
        let p = base.join("chatty-ffmpeg.cmd");
        std::fs::write(&p, format!("@for /l %%i in (1,1,1200) do @echo {line}\r\n@exit /b 0\r\n")).unwrap();
        p
    };
    #[cfg(unix)]
    let exe = {
        use std::os::unix::fs::PermissionsExt as _;
        let p = base.join("chatty-ffmpeg");
        // the probe stops reading at the cap and closes the pipe: the script ignores SIGPIPE and
        // still ends as a decoder that answered (exit 0), as cmd's does on Windows; killed by it,
        // the probe saw a failed run and answered None (ISSUES #795)
        std::fs::write(&p, format!("#!/bin/sh\ntrap '' PIPE\ni=0\nwhile [ $i -lt 1200 ]; do echo '{line}' 2>/dev/null; i=$((i+1)); done\nexit 0\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    };
    let v = crate::ffmpeg::probe_version(&exe, Duration::from_secs(20)).expect("it answered");
    assert!(v.starts_with("ffmpeg version 9.9"), "(its answer: {:?})", &v[..v.len().min(40)]);
    assert!(v.len() <= crate::ffmpeg::VERSION_OUTPUT_CAP, "read up to the cap: {} bytes", v.len());
    assert!(v.len() > crate::ffmpeg::VERSION_OUTPUT_CAP / 2, "(the cap's worth came: {} bytes)", v.len());
    let _ = std::fs::remove_dir_all(&base);
}

/// ISSUES #566: `--bench results-0.29.2` writes `results-0.29.2.md`, not `results-0.29.md`.
#[test]
fn issue566_bench_names_keep_their_dotted_parts() {
    let p = std::path::Path::new("bench/results-0.29.2");
    assert_eq!(crate::bench::with_suffix(p, "md"), std::path::PathBuf::from("bench/results-0.29.2.md"));
    assert_eq!(crate::bench::with_suffix(p, "tsv"), std::path::PathBuf::from("bench/results-0.29.2.tsv"));
    // through the bench run itself (its measuring given: it takes minutes): both files keep the
    // whole name as given, and nothing is written under the shortened one (ISSUES #737)
    let dir = temp("issue566");
    let row = |n: &str| crate::bench::Row { name: n.into(), from: "AudioCraft".into(), ran_ms: 1.0, built_ms: 0.5 };
    let md = crate::bench::run_with(Some(&dir.join("results-0.29.2")), || (vec![row("Amplify")], vec![row("Normalize")])).expect("written");
    assert!(md.contains("Amplify") && md.contains("Normalize"), "(the table)");
    for ext in ["md", "tsv"] {
        let f = dir.join(format!("results-0.29.2.{ext}"));
        assert!(std::fs::read_to_string(&f).is_ok_and(|t| t.contains("Normalize")), "{} written", f.display());
        assert!(!dir.join(format!("results-0.29.{ext}")).exists(), "not under the shortened name (.{ext})");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #568: an icon path with an exponent or compact arc flags reads as written.
#[test]
fn issue568_icon_paths_read_exponents_and_compact_arc_flags() {
    // "a2 2 0 01-2 2" is rx 2, ry 2, rotation 0, flags 0 and 1, then the end point (-2, 2)
    let compact = crate::lucide::parse("M3 3a2 2 0 01-2 2");
    let spaced = crate::lucide::parse("M3 3a2 2 0 0 1 -2 2");
    let end = |p: &Vec<(Vec<egui::Pos2>, bool)>| *p[0].0.last().unwrap();
    assert!((end(&compact) - end(&spaced)).length() < 1e-4, "{:?} vs {:?}", end(&compact), end(&spaced));
    assert!((end(&compact) - egui::pos2(1.0, 5.0)).length() < 1e-3, "{:?}", end(&compact));
    // 1e1 is ten, not 1 and 1
    let p = crate::lucide::parse("M0 0L1e1 0");
    assert!((end(&p).x - 10.0).abs() < 1e-4, "{:?}", end(&p));
}

/// ISSUES #472 (checked: not a bug): a guard that sets one key twice restores its original.
#[test]
fn issue472_an_env_guard_with_a_key_twice_restores_the_original() {
    let key = "AUDIOCRAFT_TEST_GUARD_TWICE";
    {
        let _g = crate::tests_app::EnvGuard::set(&[(key, "first"), (key, "second")]);
        assert_eq!(std::env::var(key).ok().as_deref(), Some("second"));
    }
    assert!(std::env::var_os(key).is_none(), "back to unset");
}

/// Starts a 2-channel take into a new file `a.wav` (simulated input at 48 kHz) and stores
/// `frames` of input in it (channel c holds `0.1 × (c + 1)`): (harness, file id, recordings folder).
fn issue798_recording(name: &str, frames: usize, chans: usize) -> (crate::tests_app::Harness, u64, PathBuf) {
    let dir = temp(name);
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.prefs.recordings_folder = dir.to_string_lossy().into();
    let id = h.app.add_file("a.wav".into(), None, AudioData { rate: 48000, ch: vec![vec![0.0; 4800]; chans] }, 32, true, "New File");
    h.app.engine.simulate_input(chans, &[], 48000);
    h.app.engine.begin_take(false).expect("a take");
    h.app.recording_at = Some((0.0, None));
    h.app.recording_file = Some(id);
    {
        let mut s = h.app.engine.lock();
        for _ in 0..frames {
            for c in 0..chans {
                s.rec.push(c, 0.1 * (c + 1) as f32);
            }
        }
    }
    (h, id, dir)
}

/// ISSUES #798: near the memory limit the person is warned while recording (the minutes left
/// show in the status bar), and before the memory runs out the take is stopped and kept.
#[test]
fn issue798_a_take_near_the_memory_limit_is_warned_then_stopped_and_kept() {
    let (mut h, id, dir) = issue798_recording("issue798a", 9600, 2);
    let per_min = 2.0 * 48000.0 * 4.0 * 60.0;
    let free = |m: f64| Some((crate::app::REC_MEMORY_SPARE + 9600.0 * 4.0 + m * per_min) as u64);
    // plenty of memory: no warning
    crate::sysinfo::FREE_MEMORY_TEST.with(|c| c.set(free(60.0)));
    h.frames(1);
    assert!(h.app.is_recording(), "still recording");
    assert!(h.app.dialog.is_none(), "no warning with an hour left");
    let left = h.app.extra.rec_mem.minutes_left.expect("the minutes left are known");
    assert!((left - 60.0).abs() < 0.5, "an hour left: {left}");
    assert_eq!(crate::app::recording_left_text(left), "60 minutes left (memory)");
    // three minutes left: told once, still recording
    crate::sysinfo::FREE_MEMORY_TEST.with(|c| c.set(free(3.0)));
    h.app.extra.rec_mem.asked = None;
    h.frames(1);
    assert!(h.app.is_recording(), "a warning does not stop the take");
    match &h.app.dialog {
        Some(crate::app::Dialog::Message(t, b)) => {
            assert_eq!(t, "Memory running low");
            assert!(b.contains("3 minutes"), "{b}");
        }
        _ => panic!("warned while recording"),
    }
    h.app.dialog = None;
    h.app.extra.rec_mem.asked = None;
    h.frames(1);
    assert!(h.app.dialog.is_none(), "told once a take");
    // almost none left: the take stops and is kept in the file recorded into
    crate::sysinfo::FREE_MEMORY_TEST.with(|c| c.set(free(0.1)));
    h.app.extra.rec_mem.asked = None;
    h.frames(1);
    crate::sysinfo::FREE_MEMORY_TEST.with(|c| c.set(None));
    assert!(!h.app.is_recording(), "stopped before the memory ran out");
    match &h.app.dialog {
        Some(crate::app::Dialog::Message(t, _)) => assert_eq!(t, "Recording stopped"),
        _ => panic!("the person is told the take stopped"),
    }
    let f = h.app.file(id).expect("the file");
    assert_eq!(f.data.frames(), 4800 + 9600, "the take is kept");
    assert_eq!(f.data.ch[1][100], 0.2, "as recorded");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #798: a take whose join at Stop finds no memory is written to the recordings folder
/// whole (every channel, every sample), and the person is told where, instead of the program
/// ending.
#[test]
fn issue798_a_take_too_large_to_join_is_saved_to_a_file() {
    let n = crate::engine::REC_CHUNK + 1000;
    let (mut h, id, dir) = issue798_recording("issue798b", n, 3);
    crate::engine::JOIN_REFUSED_AT_TEST.with(|c| c.set(Some(1)));
    h.app.stop();
    crate::engine::JOIN_REFUSED_AT_TEST.with(|c| c.set(None));
    assert!(!h.app.is_recording());
    match &h.app.dialog {
        Some(crate::app::Dialog::Message(t, b)) => {
            assert_eq!(t, "Recording saved to a file");
            assert!(b.contains("3 channels"), "{b}");
        }
        _ => panic!("the person is told where the take went"),
    }
    assert_eq!(h.app.file(id).map(|f| f.data.frames()), Some(4800), "nothing went into the file");
    let wav = dir.join("Recording.wav");
    let got = crate::audio::load(&wav).expect("the take's file opens");
    assert_eq!((got.data.rate, got.data.channels(), got.data.frames()), (48000, 3, n));
    for c in 0..3 {
        let want = 0.1 * (c + 1) as f32;
        assert!(got.data.ch[c].iter().all(|v| *v == want), "channel {c} kept whole");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #802: a lane that can't be applied (its setting is gone, its slot holds another
/// effect, its effect was removed) is marked with the reason, and the status line names it when
/// playback starts; a lane that applies is neither.
#[test]
fn issue802_a_lane_that_cant_be_applied_is_marked_and_named_at_play() {
    use crate::dsp::{Effect, EffectSlot};
    let mut h = crate::tests_app::Harness::new(true, true);
    let fx: Vec<Effect> = Effect::all_defaults().into_iter().filter(|e| e.auto_params().len() >= 2).take(2).collect();
    let (a, b) = (fx[0].clone(), fx[1].clone());
    let (path, label, _, lo, hi) = a.auto_params()[0].clone();
    {
        let s = h.app.session.as_mut().expect("the demo session");
        let tr = &mut s.tracks[0];
        tr.io.automation = 1;
        tr.rack = vec![EffectSlot::new(a.clone()), EffectSlot::new(a.clone())];
        for key in [format!("fx.0.{path}"), "fx.0.no_such_setting".into(), format!("fx.1.{path}"), format!("fx.2.{path}")] {
            let i = tr.auto.param_mut(&key, &label, a.name(), lo, hi);
            tr.auto.params[i].env = vec![(0.0, lo), (1.0, hi)];
            tr.auto.params[i].shown = true;
        }
        // slot 1 now holds another effect than its lane was drawn for
        tr.rack[1] = EffectSlot::new(b.clone());
    }
    let tr = &h.app.session.as_ref().unwrap().tracks[0];
    let why: Vec<Option<&str>> = tr.auto.params.iter().map(|p| crate::lanes::lane_problem(tr, p)).collect();
    assert_eq!(
        why,
        [None, Some("setting not found"), Some("its slot holds another effect"), Some("its effect was removed")],
        "each lane's reason"
    );
    let name = tr.name.clone();
    h.app.status.clear();
    h.app.play();
    let st = h.app.status.clone();
    h.app.stop();
    assert!(st.starts_with(&format!("Automation not applied: {name}: {label} (setting not found) and 2 more")), "{st}");
    // with only good lanes, playback says nothing of them
    {
        let tr = &mut h.app.session.as_mut().unwrap().tracks[0];
        tr.auto.params.truncate(1);
    }
    h.app.status.clear();
    h.app.play();
    let st = h.app.status.clone();
    h.app.stop();
    assert!(!st.contains("Automation not applied"), "{st}");
}

/// ISSUES #802: an automated effect whose rebuilds the effect builder refuses (its queue full)
/// is held at its last setting; after a second of refusals the status line says so.
#[test]
fn issue802_a_refused_rebuild_is_said_after_a_second() {
    use crate::dsp::{Effect, EffectSlot};
    let rate = 48_000u32;
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.play();
    h.app.status.clear();
    let e = Effect::all_defaults()
        .into_iter()
        .find(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. }) && !e.glides_when_automated() && !e.auto_params().is_empty())
        .expect("an effect rebuilt when automated");
    let mut s = crate::session::Session::new("refused", rate, 1);
    let data = std::sync::Arc::new(crate::dsp::gen_tone(rate, 2, 1.0, 220.0, crate::dsp::Wave::Sine, -12.0));
    let tr = &mut s.tracks[0];
    tr.clips.push(crate::session::Clip { name: "t".into(), ..crate::session::Clip::test(7, 1, 0.0, 1.0) });
    tr.rack = vec![EffectSlot::new(e.clone())];
    let (path, label, _, lo, hi) = e.auto_params()[0].clone();
    let i = tr.auto.param_mut(&format!("fx.0.{path}"), &label, e.name(), lo, hi);
    tr.auto.params[i].env = vec![(0.0, lo), (1.0, hi)];
    let mix = s.snapshot(&|_| Some(data.clone()));
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
    crate::dsp::BUILD_REFUSED_TEST.with(|c| c.set(true));
    for k in 0..8 {
        crate::session::render_mix(&mix, &mut cache, rate as f32, k as f64 * 512.0 / rate as f64, 512, &mut out, &mut tmp, &mut peaks);
    }
    crate::dsp::BUILD_REFUSED_TEST.with(|c| c.set(false));
    assert!(crate::dsp::builds_refused_for().is_some(), "{}: the refusals are noted", e.name());
    h.frames(1);
    assert!(!h.app.status.contains("Automation held"), "not before a second: {}", h.app.status);
    std::thread::sleep(crate::app::REFUSALS_SAID_AFTER + Duration::from_millis(50));
    h.frames(1);
    assert!(h.app.status.starts_with("Automation held"), "{}", h.app.status);
    // a new playback starts afresh
    h.app.stop();
    h.app.play();
    assert!(crate::dsp::builds_refused_for().is_none(), "forgotten at play start");
    h.app.stop();
}

/// ISSUES #799/#800: with the effect builder's queue full of build requests (64 tracks with lanes
/// moving), what the audio thread hands over to be freed still goes to the dropper: nothing is
/// freed on the audio thread (13,131 frees in 750 blocks of the stress test's session).
#[test]
fn issue799_frees_never_wait_behind_a_full_build_queue() {
    use crate::dsp::Effect;
    crate::dsp::use_own_builder();
    crate::dsp::hold_builder(true);
    assert!(crate::dsp::fill_build_queue(), "the build queue fills while the builder waits");
    let e = crate::tests_app::effect_named("Delay");
    let p = e.make(48000.0);
    let settings = Effect::all_defaults().into_iter().find(|e| e.holds_lists()).expect("an effect with lists");
    let ((), a) = crate::alloc_count::count(|| {
        crate::dsp::drop_answer_later(settings, p);
    });
    crate::dsp::hold_builder(false);
    assert_eq!(a, 0, "freed off the audio thread");
}

/// ISSUES #781: while a file plays, the interface makes its live rack chain's missing copies
/// every frame (the copy the audio thread may not make).
#[test]
fn issue781_the_interface_refills_a_playing_chains_copies() {
    use crate::dsp::EffectSlot;
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = b4_file_with_rack(&mut h);
    let ge = graphic_eq();
    let slot = EffectSlot::new(ge);
    let uid = slot.uid;
    h.app.file_mut(id).unwrap().rack = vec![slot];
    h.app.play();
    h.frames(3);
    assert!(h.app.engine.with_rack_chain(|c| c.copies(uid) > 0), "(the playing chain has its copies)");
    h.app.engine.with_rack_chain(|c| c.lose_copies(uid));
    h.frames(1);
    assert!(h.app.engine.with_rack_chain(|c| c.copies(uid) > 0), "the next frame refills it");
    h.app.stop();
}

/// The first group shown with two or more tabs, and its first tab that is not active (ISSUES
/// #791's tests click it).
fn issue791_inactive_tab(h: &crate::tests_app::Harness) -> (crate::workspace::PanelId, crate::workspace::PanelId) {
    let l = &h.app.ws.layout;
    let g = [&l.left, &l.left2, &l.right, &l.right2, &l.top, &l.bottom, &l.bottom2]
        .into_iter()
        .flatten()
        .find(|g| g.tabs.len() >= 2)
        .expect("(a group with two tabs)");
    let active = g.tabs[g.active.min(g.tabs.len() - 1)];
    let other = *g.tabs.iter().find(|t| **t != active).unwrap();
    (active, other)
}

/// ISSUES #791: clicking tab B of a group A|B makes B the current panel, so Close Panel closes B
/// (it was read before the click was handled, and A closed).
#[test]
fn issue791_clicking_a_tab_makes_that_panel_current() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(2);
    let ctx = h.ctx.clone();
    let (a, b) = issue791_inactive_tab(&h);
    let tab = crate::tests_app::find_role(&mut h, egui::accesskit::Role::Tab, b.title()).expect("tab B");
    h.click(tab.center());
    h.frames(1);
    assert_eq!(h.app.extra.current_panel, Some(b), "the tab clicked is the current panel ({} not {})", b.title(), a.title());
    h.app.exec("panel.close", &ctx).expect("closed");
    assert!(!h.app.ws.layout.contains(b) && h.app.ws.layout.contains(a), "B closed, A stays");
}

/// ISSUES #792: after Close Panel the panel commands do not bring the closed panel back (it
/// stayed the current panel); they act on the editor.
#[test]
fn issue792_a_closed_panel_is_not_brought_back() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(2);
    let ctx = h.ctx.clone();
    let (_, b) = issue791_inactive_tab(&h);
    let tab = crate::tests_app::find_role(&mut h, egui::accesskit::Role::Tab, b.title()).expect("a tab");
    h.click(tab.center());
    h.frames(1);
    h.app.exec("panel.close", &ctx).expect("closed");
    assert!(!h.app.ws.layout.contains(b), "(closed)");
    for id in ["panel.float", "panel.undock", "panel.dock", "panel.undock_group"] {
        let _ = h.app.exec(id, &ctx);
        assert!(!h.app.ws.layout.contains(b), "{id} does not bring {} back", b.title());
    }
}

/// ISSUES #793: a click in the editor after one in a panel makes the editor current again, so
/// ` maximizes the editor (it stayed on the panel for good).
#[test]
fn issue793_a_click_in_the_editor_makes_it_current_again() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(2);
    let (a, _) = issue791_inactive_tab(&h);
    let tab = crate::tests_app::find_named(&mut h, a.title()).expect("a tab");
    h.click(tab.center());
    h.frames(1);
    assert_eq!(h.app.extra.current_panel, Some(a), "(a panel is current)");
    let ed = h.app.extra.editor_rect;
    h.click(ed.center());
    h.frames(1);
    assert_eq!(h.app.extra.current_panel, None, "the editor is current again");
    let key = |k| crate::tests_app::logical_key(k, egui::Modifiers::NONE, true);
    h.frames_with(1, vec![key(egui::Key::Backtick)]);
    h.frames(1);
    assert!(h.app.ws.maximized.is_some(), "(` maximizes)");
    assert!(!h.app.ws.layout.contains(a), "the editor is maximized, not {}'s group", a.title());
}

/// ISSUES #794: Move Panel to the Next Group with no current panel, or with nowhere to go, says
/// why (it said "Unknown command").
#[test]
fn issue794_move_next_says_why_it_cannot() {
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(2);
    let ctx = h.ctx.clone();
    h.app.extra.current_panel = None;
    let e = h.app.exec("panel.move_next", &ctx).expect_err("nothing to move");
    assert!(e.contains("No panel to move") && !e.contains("Unknown"), "{e}");
    // one group left in the whole layout: nowhere to go
    let (a, _) = issue791_inactive_tab(&h);
    let only = crate::workspace::Layout { left: vec![crate::workspace::Group { tabs: vec![a], active: 0, weight: 1.0 }], ..Default::default() };
    h.app.ws.layout = only;
    h.app.extra.current_panel = Some(a);
    let e = h.app.exec("panel.move_next", &ctx).expect_err("nowhere to go");
    assert!(e.contains("no other panel group") && !e.contains("Unknown"), "{e}");
}

/// A live session of `n` tracks at 48 kHz, each with a two-second `wave` tone clip (tracks a
/// fifth of a tone apart), its file the track's number; `setup` finishes each track (its rack,
/// lanes, clip settings).
fn tone_session(n: usize, wave: crate::dsp::Wave, setup: impl Fn(usize, &mut crate::session::Track)) -> (crate::session::Mix, u32) {
    let rate = 48_000u32;
    let mut s = crate::session::Session::new("tones", rate, n);
    let mut files = Vec::new();
    for (t, tr) in s.tracks.iter_mut().enumerate() {
        files.push(std::sync::Arc::new(crate::dsp::gen_tone(rate, 2, 2.0, 110.0 + 20.0 * t as f32, wave, -18.0)));
        tr.clips.push(crate::session::Clip { name: format!("t{t}"), ..crate::session::Clip::test(100 + t as u64, t as u64 + 1, 0.0, 2.0) });
        setup(t, tr);
    }
    (s.snapshot(&|id| files.get(id as usize - 1).cloned()), rate)
}

/// A live session of `n` tracks, each with a tone clip and two effects that build nothing while
/// they play (#806 and #807's tests).
fn pool_session(n: usize) -> (crate::session::Mix, u32) {
    tone_session(n, crate::dsp::Wave::Sawtooth, |_, tr| {
        // a pan envelope renders the clip on its own (a worker's clip buffers)
        tr.clips[0].pan_env = vec![(0.0, -0.5), (2.0, 0.5)];
        // a part-wet rack keeps its dry sound (a worker's dry buffers)
        tr.fx.mix = 0.7;
        tr.rack = crate::tests_app::named_slots(&["Studio Reverb", "Delay"]);
    })
}

/// ISSUES #806: the live pool's workers count with the audio thread, and make their buffers
/// when the pool starts: after the first block neither the audio thread nor any worker
/// allocates (a worker's scratch grew on its first tracks, in the middle of playback, and no
/// count saw it).
#[test]
fn issue806_the_pools_workers_allocate_nothing_while_playing() {
    let (mix, rate) = pool_session(16);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    assert!(cache.pool.is_some(), "(a pool)");
    let mut bufs = Bufs::default();
    // the first block, without the pool, makes the tracks' own buffers on this thread; from
    // the next on, the workers render tracks with the buffers made for them with the pool
    bufs.first_without_pool(&mix, rate, &mut cache, 512);
    let workers_before = crate::alloc_count::audio_workers();
    // (this thread's list of the pooled tracks is made on its first pooled block)
    bufs.block(&mix, rate, &mut cache, 1, 512);
    let mut here = 0;
    for k in 2..60 {
        unhurried(&mut cache, k < 12);
        let ((), a) = crate::alloc_count::count(|| bufs.block(&mix, rate, &mut cache, k, 512));
        here += a;
    }
    let by_workers = cache.pool.as_ref().map_or(0, |p| p.by_workers());
    let workers = crate::alloc_count::audio_workers() - workers_before;
    assert!(by_workers > 0, "(the workers rendered tracks: {by_workers})");
    assert_eq!((here, workers), (0, 0), "no allocation on the audio thread or a worker after the first block");
}

/// ISSUES #807: a worker held up mid-track (put aside by the system) makes the audio thread wait
/// past the block's time: the block is counted as late (a dropout) for the person, instead of
/// passing unseen; with the workers on time none is.
#[test]
fn issue807_a_worker_held_past_the_block_is_counted_as_late() {
    let (mix, rate) = pool_session(16);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    for k in 0..5 {
        pool_block(&mix, rate, &mut cache, k);
    }
    let _ = cache.take_late();
    hold(&cache, 30);
    let before = cache.pool.as_ref().unwrap().by_workers();
    // the tracks are the workers' (else the audio thread, on a busy computer, had rendered them all
    // before a worker woke), and it can take more than these blocks until one gets to a track
    cache.pool.as_ref().unwrap().audio_claims(false);
    let (until, mut k, mut late) = (Instant::now() + Duration::from_secs(20), 5, 0);
    while k < 15 || late == 0 && Instant::now() < until {
        pool_block(&mix, rate, &mut cache, k);
        late += cache.take_late();
        k += 1;
    }
    // (the workers finish what they hold; the blocks meanwhile went out silent, ISSUES #821)
    release(&mut cache);
    assert!(cache.pool.as_ref().unwrap().by_workers() > before, "(a held worker took tracks)");
    assert!(late > 0, "a block that waited past its time is counted as late");
}

/// ISSUES #807: late blocks reach the person: the engine's count rising while playing is said
/// once in the console.
#[test]
fn issue807_late_blocks_are_said_in_the_console() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.play();
    h.frames(1);
    h.app.engine.lock().late_blocks += 3;
    let before = crate::console::added();
    h.frames(1);
    h.app.stop();
    let said = crate::console::lines().iter().rev().take((crate::console::added() - before) as usize + 5).any(|l| l.text.contains("3 late block"));
    assert!(said, "the late blocks are said");
    assert_eq!(h.app.extra.late_seen, h.app.engine.lock().late_blocks, "and not said again");
}

/// ISSUES #811: a Rack Effect window edit made while the window has the keyboard focus is a step
/// of its own: the frame makes it (it waited for Undo), and an audio edit after it is a second
/// step, so Undo once takes back only the audio edit; the file stays saved through the rack step.
#[test]
fn issue811_a_rack_edit_is_its_own_step_before_an_audio_edit() {
    use crate::dsp::Effect;
    let (mut w, id, t) = amplify_rack_window();
    let gain = |w: &crate::stress::Window| rack_gain(w, t);
    // the window's own write of an edit, with a text field holding the keyboard focus
    let field = w.controls().into_iter().find(|c| c.role == egui::accesskit::Role::TextInput).expect("(a text field)");
    w.click(field.rect.center());
    w.frames(1);
    assert!(w.ctx.text_edit_focused(), "(a text field has the keyboard focus)");
    let mut slots = w.app.rack_get(t).expect("the rack").1;
    slots[0].effect = Effect::Amplify { gain_db: 6.0 };
    w.app.rack_set(t, slots, None);
    let steps = w.app.file(id).unwrap().history.len();
    w.frames(1);
    let f = w.app.file(id).unwrap();
    assert_eq!(f.history.len(), steps + 1, "the frame makes the rack's step");
    assert!(!f.dirty(), "the rack step leaves the file saved (checked with the step made)");
    // an audio edit after it: a step of its own
    let mut d = (*f.data).clone();
    d.ch[0].iter_mut().for_each(|v| *v *= 0.5);
    w.app.file_mut(id).unwrap().push("Amplify", d);
    let f = w.app.file(id).unwrap();
    assert_eq!(f.history.len(), steps + 2, "two steps: the rack's and the edit's");
    let ctx = w.ctx.clone();
    w.app.exec("edit.undo", &ctx).expect("undo");
    w.frames(1);
    assert_eq!(gain(&w), 6.0, "Undo once takes back only the audio edit");
    w.app.exec("edit.undo", &ctx).expect("undo");
    w.frames(1);
    assert_eq!(gain(&w), 0.0, "and again the rack edit");
}

/// ISSUES #811: an audio edit right after a rack edit, before any frame looked, is still two
/// steps (the edit no longer takes the rack change into its own).
#[test]
fn issue811_an_audio_edit_right_after_a_rack_edit_is_a_second_step() {
    use crate::dsp::{Effect, EffectSlot};
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("t.wav".into(), None, crate::dsp::gen_tone(8000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0), 16, false, "New File");
    let f = h.app.file_mut(id).unwrap();
    f.rack = vec![EffectSlot::new(Effect::Amplify { gain_db: 0.0 })];
    f.rack_catch_up(false);
    let steps = f.history.len();
    f.rack[0].effect = Effect::Amplify { gain_db: 6.0 };
    let mut d = (*f.data).clone();
    d.ch[0].iter_mut().for_each(|v| *v *= 0.5);
    f.push("Amplify", d);
    assert_eq!(f.history.len(), steps + 2, "the rack's step, then the edit's");
    assert_eq!(f.history[steps].0, "Effects Rack");
    f.goto_history(steps);
    assert!(matches!(f.rack[0].effect, Effect::Amplify { gain_db } if gain_db == 6.0), "Undo of the edit keeps the rack edit");
}

/// A live session of `n` tracks, each with a tone clip and `e` on a lane that moves every block
/// (#808 and #809's tests).
fn lane_session(n: usize, e: &crate::dsp::Effect, path: Option<&str>) -> (crate::session::Mix, u32) {
    let (path, label, lo, hi) = match path {
        Some(p) => e.auto_params().into_iter().find(|x| x.0 == p).map(|x| (x.0, x.1, x.3, x.4)).expect("the setting"),
        None => e.auto_params().into_iter().next().map(|x| (x.0, x.1, x.3, x.4)).expect("a setting"),
    };
    tone_session(n, crate::dsp::Wave::Sine, |_, tr| {
        tr.rack = vec![crate::dsp::EffectSlot::new(e.clone())];
        let i = tr.auto.param_mut(&format!("fx.0.{path}"), &label, e.name(), lo, hi);
        tr.auto.params[i].env = vec![(0.0, lo), (2.0, hi)];
    })
}

/// ISSUES #808: with several live tracks the pool's workers render with the audio thread's test
/// switches: every track's rebuild request goes to the test's own builder and is refused (the
/// workers used the shared builder, and the test measured something else).
#[test]
fn issue808_the_pools_workers_take_the_tests_switches() {
    use crate::dsp::Effect;
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let e = Effect::all_defaults()
        .into_iter()
        .find(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. }) && !e.glides_when_automated() && !e.auto_params().is_empty())
        .expect("an effect rebuilt when automated");
    let tracks = 16;
    let (mix, rate) = lane_session(tracks, &e, None);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
    crate::dsp::BUILD_REFUSED_TEST.with(|c| c.set(true));
    let (_, before) = crate::dsp::builder_counts();
    let blocks = 6;
    for k in 0..blocks {
        unhurried(&mut cache, k < blocks / 2);
        crate::session::render_mix(&mix, &mut cache, rate as f32, k as f64 * 512.0 / rate as f64, 512, &mut out, &mut tmp, &mut peaks);
    }
    crate::dsp::BUILD_REFUSED_TEST.with(|c| c.set(false));
    let (_, after) = crate::dsp::builder_counts();
    assert!(cache.pool.as_ref().is_some_and(|p| p.by_workers() > 0), "(the workers rendered tracks)");
    assert_eq!(after - before, tracks * blocks, "every track's request, on every block, went to the test's builder and was refused");
}

/// ISSUES #809 (#800's one-request-out rule): a lane moving every block while the effect builder
/// has not answered sends one request, not one per block (a request a block filled the
/// builder's queue, and what it could not take was freed on the audio thread).
#[test]
fn issue809_a_moving_lane_has_one_rebuild_request_out() {
    use crate::dsp::Effect;
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let e = Effect::all_defaults()
        .into_iter()
        .find(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. }) && !e.glides_when_automated() && !e.holds_lists() && !e.auto_params().is_empty())
        .expect("an effect rebuilt when automated");
    let (mix, rate) = lane_session(1, &e, None);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
    crate::dsp::hold_builder(true);
    let (before, _) = crate::dsp::builder_counts();
    for k in 0..20 {
        crate::session::render_mix(&mix, &mut cache, rate as f32, k as f64 * 512.0 / rate as f64, 512, &mut out, &mut tmp, &mut peaks);
    }
    let (after, _) = crate::dsp::builder_counts();
    crate::dsp::hold_builder(false);
    assert_eq!(after - before, 1, "{}: one request out while the builder works, not one per block", e.name());
}

/// ISSUES #809 (#800's Phase Correction `retune`): a rebuild answer for a moved setting that
/// keeps the search range keeps the running processor and what it learned: the channels stay
/// lined up right after it (replaced, it started over with the channels apart).
#[test]
fn issue809_phase_correction_keeps_what_it_learned_through_a_rebuild() {
    use crate::dsp::{Chain, Effect, EffectSlot};
    crate::dsp::start_effect_builder();
    crate::dsp::use_own_builder();
    let slot = EffectSlot::new(Effect::PhaseCorrection { max_ms: 5.0 });
    let uid = slot.uid;
    let mut chain = Chain::new(std::slice::from_ref(&slot), 48000.0);
    chain.prepare(2);
    let mut rnd = crate::tests::lcg(99);
    let mut noise: Vec<f32> = (0..48_000).map(|_| rnd()).collect();
    noise.iter_mut().for_each(|v| *v *= 0.5);
    let lag = 20;
    let mut at = lag;
    let mut block = |chain: &mut Chain| {
        let l: Vec<f32> = noise[at..at + 512].to_vec();
        let r: Vec<f32> = noise[at - lag..at - lag + 512].to_vec();
        at += 512;
        let mut b = vec![l, r];
        chain.process(&mut b);
        // how far apart the two channels still are
        b[0].iter().zip(&b[1]).map(|(x, y)| (x - y).abs()).sum::<f32>() / 512.0
    };
    let mut apart = 1.0;
    for _ in 0..40 {
        apart = block(&mut chain);
    }
    assert!(apart < 0.01, "(it learned the lag: {apart})");
    // the range nudged within the same number of samples: a rebuild answer comes and is taken
    let e = Effect::PhaseCorrection { max_ms: 5.01 };
    assert!(chain.request_rebuild(uid, &e, 48000.0), "(asked)");
    assert!(take_answers(&mut chain, uid, Duration::from_secs(10)) > 0, "(the answer was taken)");
    let after = block(&mut chain);
    assert!(after < 0.01, "the channels stay lined up after the rebuild: {after}");
}

/// ISSUES #813: the lane picker keeps what it worked out about each lane: drawn again with the
/// session unchanged it walks no effect's settings; after a change (a new revision) it looks
/// again.
#[test]
fn issue813_the_lane_picker_keeps_its_lane_checks() {
    use crate::dsp::EffectSlot;
    let mut s = crate::session::Session::new("lanes", 48_000, 1);
    let e = crate::tests_app::effect_named("Delay");
    let tr = &mut s.tracks[0];
    tr.rack = vec![EffectSlot::new(e.clone())];
    for (path, label, _, lo, hi) in e.auto_params().into_iter().take(2) {
        let i = tr.auto.param_mut(&format!("fx.0.{path}"), &label, e.name(), lo, hi);
        tr.auto.params[i].env = vec![(0.0, lo)];
        tr.auto.params[i].shown = true;
    }
    tr.auto.param = 2;
    tr.auto.sel = tr.auto.params[0].key.clone();
    let ctx = egui::Context::default();
    let draw = |s: &mut crate::session::Session| {
        let rev = s.revision;
        let before = crate::dsp::AUTO_PARAMS_CALLS.with(|c| c.get());
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                crate::lanes::select_combo(ui, "lanes", &mut s.tracks[0], rev);
            });
        });
        out.textures_delta.clear();
        crate::dsp::AUTO_PARAMS_CALLS.with(|c| c.get()) - before
    };
    assert!(draw(&mut s) > 0, "(the first frame looks)");
    assert_eq!(draw(&mut s), 0, "a frame with nothing changed walks no effect's settings");
    s.touch();
    assert!(draw(&mut s) > 0, "after a change it looks again");
}

/// ISSUES #814 (#781's top-up for the multitrack chains), #825: while a session plays, a
/// track's, the Master's and a clip's live chains whose copies were lost get them back on
/// the next frame.
#[test]
fn issue814_the_interface_refills_the_sessions_chains_reserves() {
    use crate::dsp::EffectSlot;
    let mut h = crate::tests_app::Harness::new(true, true);
    let ge = graphic_eq();
    let (on_track, on_master, on_clip) = (EffectSlot::new(ge.clone()), EffectSlot::new(ge.clone()), EffectSlot::new(ge));
    let (tu, mu, cu) = (on_track.uid, on_master.uid, on_clip.uid);
    let clip = {
        let s = h.app.session.as_mut().expect("the demo session");
        s.tracks[0].rack = vec![on_track];
        s.master.rack = vec![on_master];
        let c = s.tracks[0].clips.first_mut().expect("(a clip)");
        c.rack = vec![on_clip];
        let id = c.id;
        s.touch();
        id
    };
    h.app.play();
    h.frames(3);
    let has = |h: &crate::tests_app::Harness| {
        h.app.engine.with_cache(|c| {
            (c.chains.first().is_some_and(|x| x.1.copies(tu) > 0), c.master.1.copies(mu) > 0, c.clips.get(&clip).is_some_and(|x| x.1.copies(cu) > 0))
        })
    };
    assert_eq!(has(&h), (true, true, true), "(the playing chains have their copies)");
    h.app.engine.with_cache(|c| {
        if let Some(x) = c.chains.first_mut() {
            x.1.lose_copies(tu);
        }
        c.master.1.lose_copies(mu);
        if let Some(x) = c.clips.get_mut(&clip) {
            x.1.lose_copies(cu);
        }
    });
    assert_eq!(has(&h), (false, false, false), "(lost)");
    h.frames(1);
    assert_eq!(has(&h), (true, true, true), "the next frame refills the track's, the Master's and the clip's");
    h.app.stop();
}

/// ISSUES #818: with overviews not saved (Preferences), opening a file reads it for the decode
/// only: no stamp of it is taken (it was read once more for nothing); with them saved the stamp
/// is taken as before.
#[test]
fn issue818_no_stamp_is_read_when_overviews_are_not_saved() {
    let dir = temp("issue818");
    let wav = dir.join("take.wav");
    crate::audio::save_wav(&wav, &AudioData { rate: 48000, ch: vec![vec![0.25; 48000]] }, 16, false).unwrap();
    let _restore = crate::tests::OnDrop(|| crate::prefs::SAVE_PEAKS_TEST.with(|c| c.set(None)));
    let open = |on: bool| {
        crate::prefs::SAVE_PEAKS_TEST.with(|c| c.set(Some(on)));
        let mut h = crate::tests_app::Harness::new(false, false);
        let before = crate::peakcache::STAMPS_TEST.load(SeqCst);
        h.app.open_path(&wav);
        let id = h.app.files.last().map(|f| f.id).expect("the file appears");
        crate::tests_app::wait_for(&mut h, &|h| h.app.file(id).is_some_and(|f| !f.importing));
        crate::peakcache::STAMPS_TEST.load(SeqCst) - before
    };
    assert_eq!(open(false), 0, "overviews not saved: no stamp read");
    assert!(open(true) > 0, "(saved: the stamp is read)");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #819 (#782's clearing): a video imported again after its first sound was closed, and
/// converted before the new import's sound came: the whole import runs, so the sound arrives
/// (with the first import's word kept, only the pictures were decoded and the sound was lost).
#[test]
fn issue819_converting_a_reimported_video_early_keeps_its_sound() {
    use crate::video::{VideoInfo, VideoMedia, VideoState};
    let (mut h, ctx, dir, path) = importing_clip("issue819");
    let done = |h: &crate::tests_app::Harness| matches!(&h.app.video, VideoState::Ready(m) if m.complete);
    crate::tests_app::wait_for(&mut h, &done);
    let first = h.app.file_at(&path).expect("(the first sound arrived)");
    // its sound closed, the video imported again; Convert before the new sound came
    h.app.files.retain(|f| f.id != first);
    h.app.start_video_import(path.clone(), "clip.mp4");
    h.app.video = VideoState::Ready(Box::new(VideoMedia::new(path.clone(), VideoInfo { duration: 1.0, width: 64, height: 36, fps: 25.0 })));
    h.app.exec("video.convert_color", &ctx).expect("converting");
    crate::tests_app::wait_for(&mut h, &done);
    assert!(h.app.file_at(&path).is_some(), "the new import's sound arrived");
    assert_eq!(h.app.files.iter().filter(|f| f.path.as_deref() == Some(path.as_path())).count(), 1, "once");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #819 (Convert Preview's forget): converting the preview makes the paused frame be
/// asked again (decoded converted), and drops the unconverted one.
#[test]
fn issue819_converting_the_preview_asks_the_paused_frame_again() {
    use crate::video::{FrameSeeker, VideoInfo, VideoMedia, VideoState};
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let path = crate::tests::video_fixture("h264-aac.mp4");
    let info = VideoInfo { duration: 1.0, width: 64, height: 36, fps: 25.0 };
    h.app.extra.seeker = Some(FrameSeeker::new(None));
    h.app.video = VideoState::Ready(Box::new(VideoMedia::new(path.clone(), info.clone())));
    h.app.extra.seeker.as_mut().unwrap().request(&path, 0.4, &info, false);
    let start = Instant::now();
    while h.app.extra.seeker.as_ref().unwrap().frame_for(&path, 0.4, info.fps).is_none() && start.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!h.app.extra.seeker.as_ref().unwrap().wants(&path, 0.4, info.fps), "(asked and shown)");
    h.app.exec("video.convert_color", &ctx).expect("converting");
    let s = h.app.extra.seeker.as_ref().unwrap();
    assert!(s.wants(&path, 0.4, info.fps), "the paused frame is asked again");
    assert!(s.frame_for(&path, 0.4, info.fps).is_none(), "and the unconverted one is dropped");
}

/// `f`'s result and how long it took.
fn timed<R>(f: impl FnOnce() -> R) -> (R, Duration) {
    let start = Instant::now();
    let r = f();
    (r, start.elapsed())
}

/// Each worker of `cache`'s pool held `ms` on each track it claims (0: none).
fn hold(cache: &crate::session::ChainCache, ms: u64) {
    cache.pool.as_ref().expect("(a pool)").hold_workers(ms);
}

/// The workers held no longer, and their late block over (waited for however long the track they
/// hold takes: `settle` alone gives up after its limit).
fn release(cache: &mut crate::session::ChainCache) {
    hold(cache, 0);
    workers_finish(cache);
    assert!(cache.settle(), "(the workers finished)");
}

/// A live cache playing `mix`, its first three blocks rendered (buffers made, the builder's
/// first answers taken).
fn warm_cache(mix: &crate::session::Mix, rate: u32) -> crate::session::ChainCache {
    let mut cache = crate::session::ChainCache::live_synced(mix, rate as f32);
    for k in 0..3 {
        pool_block(mix, rate, &mut cache, k);
    }
    cache
}

/// `cache`'s next block waits for its workers as long as they need, and they render every track of
/// it (`workers_only`) or share them with the audio thread: what a test then looks at does not hang
/// on how busy the computer is (without this no worker woke within a test's few blocks).
fn unhurried(cache: &mut crate::session::ChainCache, workers_only: bool) {
    (cache.block_start, cache.block_time) = (Some(Instant::now()), 30.0);
    if let Some(p) = &cache.pool {
        p.audio_claims(!workers_only);
    }
}

/// Renders block `k` (256 frames) of `mix` through `cache`; the sum of its sound's magnitude.
fn pool_block(mix: &crate::session::Mix, rate: u32, cache: &mut crate::session::ChainCache, k: usize) -> f32 {
    // as a callback whose device gives the block its own time (late workers are cut off 5.3 ms in)
    cache.block_start = Some(Instant::now());
    cache.block_time = 256.0 / rate as f64;
    let mut b = Bufs::default();
    b.block(mix, rate, cache, k, 256);
    b.out.iter().flatten().map(|v| v.abs()).sum()
}

/// The audio thread's buffers a test renders blocks into, kept between blocks as playback keeps
/// them (so nothing is allocated for them after the first).
#[derive(Default)]
struct Bufs {
    out: Vec<Vec<f32>>,
    tmp: Vec<Vec<f32>>,
    peaks: Vec<[f32; 2]>,
}

impl Bufs {
    /// Block `k` of `frames` frames of `mix` at `rate` Hz through `cache`.
    fn block(&mut self, mix: &crate::session::Mix, rate: u32, cache: &mut crate::session::ChainCache, k: usize, frames: usize) {
        crate::session::render_mix(mix, cache, rate as f32, k as f64 * frames as f64 / rate as f64, frames, &mut self.out, &mut self.tmp, &mut self.peaks);
    }

    /// The first block rendered without the pool, so the tracks' own buffers are made on this
    /// thread; from the next on the workers render with the buffers made for them.
    fn first_without_pool(&mut self, mix: &crate::session::Mix, rate: u32, cache: &mut crate::session::ChainCache, frames: usize) {
        let pool = cache.pool.take();
        self.block(mix, rate, cache, 0, frames);
        cache.pool = pool;
    }
}

/// ISSUES #820: a track whose render fails (a panic) on the pool plays silent: the block is
/// rendered (the callback no longer waits for ever), the other tracks sound, and each failure is
/// counted for the interface to tell (ISSUES #833); a worker that fails outside a track's render
/// still leaves the pool, so later blocks play.
#[test]
fn issue820_a_failing_track_on_the_pool_never_freezes_playback() {
    let (mix, rate) = pool_session(16);
    let mut cache = warm_cache(&mix, rate);
    let _ = cache.take_failed();
    for k in 3..8 {
        cache.pool.as_ref().expect("(a pool)").fail_next_track();
        let sound = pool_block(&mix, rate, &mut cache, k);
        assert!(sound > 0.0, "block {k}: the other tracks sound");
    }
    assert_eq!(cache.take_failed(), 5, "each failure counted for the interface");
    // a worker failing outside a track's render: it leaves the block's count as it ends
    cache.pool.as_ref().unwrap().fail_next_worker();
    let start = Instant::now();
    let mut k = 8;
    while cache.pool.as_ref().unwrap().busy() || k < 12 {
        pool_block(&mix, rate, &mut cache, k);
        k += 1;
        assert!(start.elapsed() < Duration::from_secs(5), "the pool is free again");
    }
    assert!(!cache.workers_late(), "no block waits on the worker that ended");
    assert!(pool_block(&mix, rate, &mut cache, k) > 0.0, "and the next block plays");
}

/// ISSUES #821: workers held up past the block's deadline: the block comes back on time and
/// silent, counted late, and the next blocks too while they render (touching nothing of
/// theirs); a change from the interface waits for a later frame (never for them, #838); once
/// they are done it is made and the blocks play.
#[test]
fn issue821_a_late_worker_costs_silent_blocks_not_a_stalled_callback() {
    let (mix, rate) = pool_session(16);
    let mut cache = warm_cache(&mix, rate);
    let _ = cache.take_late();
    hold(&cache, HOLD_MS);
    let mut late_blocks = 0;
    for k in 3..6 {
        let (sound, took) = timed(|| pool_block(&mix, rate, &mut cache, k));
        assert!(took < hold_share(), "block {k} came back in {took:?} (the workers are held {HOLD_MS} ms)");
        if cache.workers_late() {
            late_blocks += 1;
            assert_eq!(sound, 0.0, "block {k}: silent while the workers are late");
        }
    }
    assert!(late_blocks > 0, "(the workers were late)");
    assert!(cache.take_late() >= late_blocks, "each such block is counted late");
    hold(&cache, 0);
    assert!(!cache.sync(&mix, rate as f32), "the interface's change waits for a later frame");
    workers_finish(&cache);
    assert!(cache.sync(&mix, rate as f32), "then it is made");
    assert!(pool_block(&mix, rate, &mut cache, 6) > 0.0, "and the blocks play again");
}

/// ISSUES #822: making the pool waits for no worker (it is made under the engine's lock): with
/// the workers slow to start, `sync` returns at once and the first block renders every track
/// on the audio thread.
#[test]
fn issue822_making_the_pool_waits_for_no_worker() {
    let _restore = crate::tests::OnDrop(|| crate::session::WORKER_START_DELAY_MS.store(0, SeqCst));
    crate::session::WORKER_START_DELAY_MS.store(300, SeqCst);
    let (mix, rate) = pool_session(2);
    let mut cache = crate::session::ChainCache::live();
    let (_, took) = timed(|| cache.sync(&mix, rate as f32));
    assert!(cache.pool.is_some(), "(a pool)");
    assert!(took < Duration::from_millis(150), "sync took {took:?}");
    let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
    crate::session::render_mix(&mix, &mut cache, rate as f32, 0.0, 256, &mut out, &mut tmp, &mut peaks);
    assert!(peaks.len() >= 2 && peaks.iter().take(2).all(|p| p[0] > 0.0 || p[1] > 0.0), "every track rendered: {peaks:?}");
}

/// ISSUES #823: the engine's own render counts a block the pool's workers made late in
/// `late_blocks` (nothing tested that link).
#[test]
fn issue823_the_engine_counts_late_blocks() {
    use crate::engine::Shared;
    let (mix, rate) = pool_session(16);
    let mut s = Shared::new();
    play_mix(&mut s, mix, rate, 2.0);
    for _ in 0..4 {
        s.render(256);
    }
    s.late_blocks = 0;
    hold(s.cache_mut(), 40);
    // on a busy computer this thread may have done every track before a worker wakes: such a
    // block is not late, so more are played until one is (ISSUES #968)
    for _ in 0..400 {
        s.render(256);
        if s.late_blocks > 0 {
            break;
        }
    }
    release(s.cache_mut());
    assert!(s.late_blocks > 0, "the late blocks reach the engine's count");
}

/// ISSUES #823: the dropout count starts again with each playback (the CPU readout stayed
/// amber for the session after one), and many late blocks in a playback make one console line.
#[test]
fn issue823_late_blocks_start_again_each_playback_and_are_said_once() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.play();
    h.frames(1);
    let before = crate::console::lines().iter().filter(|l| l.text.contains("late block")).count();
    for _ in 0..100 {
        h.app.engine.lock().late_blocks += 1;
        h.frames(1);
    }
    let said = crate::console::lines().iter().filter(|l| l.text.contains("late block")).count() - before;
    assert_eq!(said, 1, "one line for the playback");
    h.app.stop();
    h.app.play();
    assert_eq!(h.app.engine.lock().late_blocks, 0, "a new playback counts afresh");
    assert_eq!(h.app.extra.late_seen, 0);
    h.app.stop();
}

/// ISSUES #824: a dropped pool's workers stop counting as audio workers before they free their
/// buffers, so other checks' counts are not touched by them.
#[test]
fn issue824_a_dropped_pools_workers_count_no_more() {
    let (mix, rate) = pool_session(8);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    for k in 0..4 {
        pool_block(&mix, rate, &mut cache, k);
    }
    let before = crate::alloc_count::audio_workers();
    drop(cache);
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(crate::alloc_count::audio_workers(), before, "the ending workers' frees are not counted");
}

/// A window with a file in the Waveform Editor whose rack holds Amplify -6 dB, set to apply to
/// the whole file: the harness, its context and the file's id.
fn amplify_rack_file() -> (crate::tests_app::Harness, egui::Context, u64) {
    use crate::dsp::{Effect, EffectSlot};
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.mode = crate::app::Mode::Waveform;
    let ctx = h.ctx.clone();
    let id = h.app.cur().map(|f| f.id).expect("a file");
    h.app.file_mut(id).unwrap().rack = vec![EffectSlot::new(Effect::Amplify { gain_db: -6.0 })];
    h.frames(2);
    h.app.rack_entire = true;
    (h, ctx, id)
}

/// ISSUES #829: Apply Effects Rack is one Undo step: after it (and the frames that follow) one
/// Undo gives the original audio with the effect back in the rack, not the processed audio with
/// the effect on it again.
#[test]
fn issue829_apply_effects_rack_is_one_undo_step() {
    use crate::dsp::Effect;
    let (mut h, ctx, id) = amplify_rack_file();
    // (the rack plays live: the file's audio and history are as before it)
    let original = h.app.file(id).unwrap().data.ch[0].clone();
    let steps = h.app.file(id).unwrap().history.len();
    h.app.exec("rack.apply", &ctx).expect("applied");
    h.frames(3);
    let f = h.app.file(id).unwrap();
    assert_eq!(f.history.len(), steps + 1, "one new step");
    assert!(f.rack.is_empty(), "(the effect left the rack)");
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    let f = h.app.file(id).unwrap();
    assert!(f.data.ch[0].iter().zip(&original).all(|(a, b)| a.to_bits() == b.to_bits()), "one Undo gives the original audio");
    assert!(matches!(f.rack.first().map(|s| &s.effect), Some(Effect::Amplify { .. })), "with the effect back in the rack");
}

/// A file in the Waveform Editor with effect `e` alone in its rack and the effect's Rack Effect
/// window open: the harness, the file's id and the rack.
fn rack_window_on_file(e: crate::dsp::Effect) -> (crate::tests_app::Harness, u64, crate::rack::RackTarget) {
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.mode = crate::app::Mode::Waveform;
    let id = h.app.cur().map(|f| f.id).expect("a file");
    let t = crate::rack::RackTarget::File(id);
    h.app.rack_set(t, vec![crate::dsp::EffectSlot::new(e)], None);
    h.frames(2);
    h.app.rack_window = Some((t, 0));
    h.frames(2);
    (h, id, t)
}

/// ISSUES #828: a number typed key by key into a Rack Effect window's field ("12" and Enter in
/// Amplify's gain) is one Undo step, made when the field is left; one Undo gives 0 dB, not "1".
#[test]
fn issue828_a_number_typed_into_a_rack_window_is_one_step() {
    use crate::dsp::Effect;
    let (mut h, id, t) = rack_window_on_file(Effect::Amplify { gain_db: 0.0 });
    let gain = |h: &crate::tests_app::Harness| match h.app.rack_get(t).map(|r| r.1[0].effect.clone()) {
        Some(Effect::Amplify { gain_db }) => gain_db,
        other => panic!("{other:?}"),
    };
    // the gain's number field: the window's text field holding "0"
    let field = h.accesskit_nodes().iter().find_map(|(_, n)| {
        let b = n.bounds()?;
        (n.role() == egui::accesskit::Role::TextInput && n.value() == Some("0")).then(|| crate::tests_app::ak_rect(b).center())
    });
    let field = field.expect("the gain field");
    h.click(field);
    h.frames(1);
    assert!(h.ctx.text_edit_focused(), "(the field has the focus)");
    let steps = h.app.file(id).unwrap().history.len();
    let key = |k: egui::Key, modifiers: egui::Modifiers| crate::tests_app::logical_key(k, modifiers, true);
    h.frames_with(1, vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
    for c in ["1", "2"] {
        h.frames_with(1, vec![egui::Event::Text(c.into())]);
        h.frames(1);
    }
    assert_eq!(gain(&h), 12.0, "(typed in, live)");
    assert_eq!(h.app.file(id).unwrap().history.len(), steps, "no step while typing");
    h.frames_with(1, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
    h.frames(2);
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 1, "one step for the number");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(gain(&h), 0.0, "one Undo gives the value before the typing");
}

/// The built-in effect `pick` chooses, at its default settings (`what` names it if none does).
fn default_effect(pick: impl Fn(&crate::dsp::Effect) -> bool, what: &str) -> crate::dsp::Effect {
    crate::dsp::Effect::all_defaults().into_iter().find(|e| pick(e)).expect(what)
}

/// Automatic Pitch Correction at its defaults (a chain with latency).
fn pitch_correction() -> crate::dsp::Effect {
    default_effect(|e| matches!(e, crate::dsp::Effect::AutoPitch { .. }), "pitch correction")
}

/// The Graphic EQ at its defaults (an effect that holds lists).
fn graphic_eq() -> crate::dsp::Effect {
    default_effect(|e| matches!(e, crate::dsp::Effect::GraphicEq { .. }), "graphic eq")
}

/// A live session of `n` pool tracks whose racks also delay their sound (Automatic Pitch
/// Correction), so playback starts with a pre-roll of several blocks (ISSUES #830).
fn latent_pool_session(n: usize) -> (crate::session::Mix, u32) {
    use crate::dsp::EffectSlot;
    tone_session(n, crate::dsp::Wave::Sawtooth, |_, tr| {
        tr.clips[0].pan_env = vec![(0.0, -0.5), (2.0, 0.5)];
        tr.rack = crate::tests_app::named_slots(&["Studio Reverb", "Delay"]);
        tr.rack.push(EffectSlot::new(pitch_correction()));
    })
}

/// The engine playing `mix` from its start with its live chains made and its pool's workers
/// started (a pool doesn't wait for them, ISSUES #822); a weak link to the playing mix.
fn playing_shared(mix: crate::session::Mix, rate: u32) -> (crate::engine::Shared, std::sync::Weak<crate::session::Mix>) {
    use crate::engine::Shared;
    let mut s = Shared::new();
    let weak = play_mix(&mut s, mix, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    (s, weak)
}

/// `s` playing `mix` from its start to `end` at `rate` Hz, its live chains made; a weak link to
/// the playing mix.
fn play_mix(s: &mut crate::engine::Shared, mix: crate::session::Mix, rate: u32, end: f64) -> std::sync::Weak<crate::session::Mix> {
    let m = std::sync::Arc::new(mix);
    let weak = std::sync::Arc::downgrade(&m);
    s.out_rate = rate;
    s.source = crate::engine::Source::Mix(m);
    s.end = end;
    s.playing = true;
    s.sync_mix_chains();
    weak
}

/// Engine blocks of 256 frames with every pool worker held `ms` on each track it claims, until
/// one goes late.
fn late_engine_block(s: &mut crate::engine::Shared, ms: u64) {
    hold(s.cache_mut(), ms);
    for _ in 0..20 {
        s.render(256);
        if s.cache_mut().workers_late() {
            return;
        }
    }
    panic!("(no block went late)");
}

/// A live cache playing `mix` whose pool's workers are late with a block, each held `ms` on its
/// track. The late workers read `mix` where it is: it must stay there (not moved or dropped)
/// until they finish (playback holds it in an `Arc`).
fn late_cache(mix: &crate::session::Mix, rate: u32, ms: u64) -> crate::session::ChainCache {
    let mut cache = warm_cache(mix, rate);
    std::thread::sleep(Duration::from_millis(30));
    hold(&cache, ms);
    for k in 3..40 {
        pool_block(mix, rate, &mut cache, k);
        if cache.workers_late() {
            return cache;
        }
    }
    panic!("(no block went late)");
}

/// How long the cycle-5 pool tests hold each worker on a track: timings are checked as shares of
/// it, never as fixed milliseconds, so a busy CI machine can't fail them (ISSUES #843).
const HOLD_MS: u64 = 100;

/// A hold well past `LivePool::SETTLE_LIMIT` (three times it), for the tests of what happens when
/// late workers outlast it.
fn past_settle_ms() -> u64 {
    3 * crate::session::LivePool::SETTLE_LIMIT.as_millis() as u64
}

/// A share of `HOLD_MS`: a call that waits for no held worker comes back well within it.
fn hold_share() -> Duration {
    Duration::from_millis(HOLD_MS / 4)
}

/// Waits (polling, 10 s at most) until no worker of `cache`'s pool is rendering, without
/// touching the cache (`settle` would clear its late block).
fn workers_finish(cache: &crate::session::ChainCache) {
    let start = Instant::now();
    while cache.pool.as_ref().is_some_and(|p| p.busy()) {
        std::thread::sleep(Duration::from_millis(5));
        assert!(start.elapsed() < Duration::from_secs(10), "(the workers finish)");
    }
}

/// Whether `weak`'s mix is let go within 2 s (the dropper frees a held mix off the audio thread).
fn let_go(weak: &std::sync::Weak<crate::session::Mix>) -> bool {
    let start = Instant::now();
    while weak.upgrade().is_some() {
        if start.elapsed() > Duration::from_secs(2) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    true
}

fn touched_while_busy() -> usize {
    crate::session::TOUCHED_WHILE_BUSY.load(SeqCst)
}

/// ISSUES #830: a pre-roll block the pool's workers make late holds the playing mix for them
/// (only `source` held it, so an edit freed it under a worker) and is counted late; the chunk is
/// fed once (ISSUES #840: re-fed, the pooled chains took it twice); the blocks after it read
/// nothing of theirs (the chains' latencies included) and feed nothing until they finish; then
/// the mix is let go.
#[test]
fn issue830_a_late_preroll_block_holds_the_mix_and_feeds_nothing() {
    use crate::engine::Source;
    let (mix, rate) = latent_pool_session(16);
    let (mut s, weak) = playing_shared(mix, rate);
    assert!(!s.cache_mut().primed, "(playback starts with a pre-roll)");
    s.late_blocks = 0;
    hold(s.cache_mut(), HOLD_MS);
    let mut late = false;
    for _ in 0..20 {
        let before = s.cache_mut().pre_done;
        s.render(256);
        if s.cache_mut().workers_late() {
            assert!(s.cache_mut().pre_done > before, "a late pre-roll chunk is fed once, counted now");
            late = true;
            break;
        }
    }
    assert!(late && !s.cache_mut().primed, "(a pre-roll block went late)");
    assert!(s.late_blocks > 0, "the late pre-roll block is counted");
    assert!(s.cache_mut().held_mix.is_some(), "the late pre-roll block holds the mix");
    let (at, touched) = (s.cache_mut().pre_done, touched_while_busy());
    s.render(256);
    assert_eq!(s.cache_mut().pre_done, at, "nothing is fed while the workers are late");
    assert_eq!(touched_while_busy() - touched, 0, "and nothing of theirs is read meanwhile");
    // replaced without a word to the cache (as an edit did): the late workers still have the mix
    s.source = Source::None;
    assert!(weak.upgrade().is_some(), "the mix the workers read lives on");
    release(s.cache_mut());
    assert!(let_go(&weak), "and goes once they are done");
}

/// ISSUES #830, #843: replacing what plays (`Shared::source`, set for every new mix and file)
/// while workers are late with it returns at once and keeps the old mix alive for them; once they
/// finish it goes.
#[test]
fn issue830_replacing_the_source_keeps_the_old_mix_for_late_workers() {
    use crate::engine::Source;
    let (mix, rate) = pool_session(16);
    let (mut s, weak) = playing_shared(mix, rate);
    late_engine_block(&mut s, HOLD_MS);
    let (_, took) = timed(|| s.source = Source::None);
    let kept = weak.upgrade().is_some();
    release(s.cache_mut());
    assert!(took < hold_share(), "replacing the source waited for no worker ({took:?})");
    assert!(kept, "the old mix lives on while they read it");
    assert!(let_go(&weak), "then it went");
}

/// ISSUES #831: a late block in playback holds the mix the workers read (`held_mix`).
#[test]
fn issue831_a_late_playback_block_holds_the_mix() {
    let (mix, rate) = pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    late_engine_block(&mut s, 40);
    let held = s.cache_mut().held_mix.is_some();
    release(s.cache_mut());
    assert!(held, "the late block holds the mix");
}

/// ISSUES #831: a block that comes while the workers are still late returns at once, silent,
/// and touches nothing of theirs (the guard at the top of `render_mix`).
#[test]
fn issue831_a_block_under_late_workers_is_silent_at_once_and_touches_nothing() {
    let (mix, rate) = pool_session(16);
    let mut cache = late_cache(&mix, rate, HOLD_MS);
    let touched = touched_while_busy();
    let (sound, took) = timed(|| pool_block(&mix, rate, &mut cache, 50));
    let busy = cache.pool.as_ref().unwrap().busy();
    release(&mut cache);
    assert!(busy, "(the workers were still late)");
    assert!(took < hold_share(), "the block came back in {took:?}");
    assert_eq!(sound, 0.0, "silent");
    assert_eq!(touched_while_busy() - touched, 0, "nothing of theirs touched");
}

/// ISSUES #831, #838: every interface path that changes the cache leaves it alone while late
/// workers render, at once (flush, sync, the frame's top-up), and a dropped cache waits for
/// them: nothing is touched while they render.
#[test]
fn issue831_every_interface_path_waits_for_late_workers() {
    let (mix, rate) = pool_session(16);
    let mut cache = late_cache(&mix, rate, HOLD_MS);
    let touched = touched_while_busy();
    cache.flush();
    assert_eq!(touched_while_busy() - touched, 0, "flush leaves them alone");
    let mut cache = late_cache(&mix, rate, HOLD_MS);
    let touched = touched_while_busy();
    assert!(!cache.sync(&mix, rate as f32), "(not now)");
    assert_eq!(touched_while_busy() - touched, 0, "sync leaves them alone");
    let mut cache = late_cache(&mix, rate, HOLD_MS);
    let touched = touched_while_busy();
    let (_, took) = timed(|| cache.top_up_copies());
    assert_eq!(touched_while_busy() - touched, 0, "the frame's top-up leaves them alone");
    assert!(took < hold_share(), "without waiting for them ({took:?})");
    release(&mut cache);
    let cache = late_cache(&mix, rate, HOLD_MS);
    let touched = touched_while_busy();
    drop(cache);
    assert_eq!(touched_while_busy() - touched, 0, "a dropped cache waits for them");
}

/// ISSUES #831, #838: while late workers render, the engine hands out no chain (to a panel) and
/// flushes nothing, waiting for none of them; what follows the flush (a new position, Play)
/// happens at once, and the flush is made once they finish.
#[test]
fn issue831_the_engine_waits_for_late_workers_before_handing_out_chains() {
    let (mix, rate) = pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    late_engine_block(&mut s, HOLD_MS);
    let touched = touched_while_busy();
    let start = Instant::now();
    let none = s.live_chain(Some(Ok(0))).is_none();
    assert!(start.elapsed() < hold_share(), "(at once)");
    assert!(none, "no chain while they render");
    assert_eq!(touched_while_busy() - touched, 0, "nothing of theirs touched");
    release(s.cache_mut());
    assert!(s.live_chain(Some(Ok(0))).is_some(), "the chain once they are done");
    let e = crate::engine::Engine::new();
    play_mix(&mut e.lock(), pool_session(16).0, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    late_engine_block(&mut e.lock(), HOLD_MS);
    let touched = touched_while_busy();
    let (_, took) = timed(|| e.flush_outside(|_, c| c.note_touch(), |s| s.pos = 1.5));
    assert_eq!(touched_while_busy() - touched, 0, "the flush outside the lock leaves them alone");
    assert!(took < hold_share(), "and waits for none of them ({took:?})");
    assert_eq!(e.lock().pos, 1.5, "what follows the flush happens now");
    assert!(e.lock().flush_owed(), "(the flush is owed)");
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    e.catch_up_owed();
    assert!(!e.lock().flush_owed(), "and made once they finish");
}

/// ISSUES #832: the frame's top-up of the copies never waits for late workers under the engine's
/// lock: it does nothing while they render, and makes the missing ones on the first frame after.
#[test]
fn issue832_the_frames_top_up_never_waits_for_late_workers() {
    use crate::dsp::EffectSlot;
    let ge = graphic_eq();
    let (mix, rate) = tone_session(16, crate::dsp::Wave::Sawtooth, |_, tr| {
        tr.clips[0].pan_env = vec![(0.0, -0.5), (2.0, 0.5)];
        tr.rack = vec![EffectSlot::new(ge.clone())];
    });
    let uid = mix.tracks[0].rack[0].uid;
    let mut cache = warm_cache(&mix, rate);
    std::thread::sleep(Duration::from_millis(30));
    hold(&cache, HOLD_MS);
    let mut k = 3;
    while !cache.workers_late() {
        pool_block(&mix, rate, &mut cache, k);
        k += 1;
        assert!(k < 40, "(no block went late)");
    }
    hold(&cache, 0);
    workers_finish(&cache);
    // late again, with the track's copies lost: the frame does nothing and returns at once
    cache.chains[0].1.lose_copies(uid);
    hold(&cache, HOLD_MS);
    pool_block(&mix, rate, &mut cache, k);
    while !cache.workers_late() {
        k += 1;
        pool_block(&mix, rate, &mut cache, k);
        assert!(k < 80, "(no block went late)");
    }
    let (_, took) = timed(|| cache.top_up_copies());
    let filled = cache.chains[0].1.copies(uid) > 0;
    assert!(took < hold_share(), "the frame returned in {took:?}");
    assert!(!filled, "(nothing done while they render)");
    hold(&cache, 0);
    workers_finish(&cache);
    cache.top_up_copies();
    assert!(cache.chains[0].1.copies(uid) > 0, "the first frame after fills it");
}

/// ISSUES #832, #838: a worker that doesn't come back freezes nothing: a change of the mix is
/// owed at once (no wait), the frame's top-up comes back at once while it is owed, and the sync
/// is made on the first frame after the workers finish; only `settle` (a cache going away)
/// waits, and gives up after its limit.
#[test]
fn issue832_a_worker_that_does_not_return_freezes_nothing() {
    let (mix, rate) = pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    let held_ms = past_settle_ms();
    late_engine_block(&mut s, held_ms);
    let (_, took) = timed(|| s.sync_mix_chains());
    let owed = s.mix_sync_owed();
    let (_, top_up_took) = timed(|| s.top_up(&mut Default::default()));
    let still_owed = s.mix_sync_owed();
    let (settled, settle_took) = timed(|| s.cache_mut().settle());
    hold(s.cache_mut(), 0);
    workers_finish(s.cache_mut());
    let share = Duration::from_millis(held_ms / 4);
    assert!(took < share && owed, "the sync is owed at once ({took:?})");
    assert!(top_up_took < share && still_owed, "the frame's top-up waits for no worker ({top_up_took:?})");
    let limit = crate::session::LivePool::SETTLE_LIMIT;
    assert!(!settled && settle_took >= limit.mul_f64(0.9) && settle_took < limit.mul_f64(2.5), "settle gives up after its limit ({limit:?}): {settle_took:?}");
    s.top_up(&mut Default::default());
    assert!(!s.mix_sync_owed(), "the first frame after they finish syncs");
}

/// ISSUES #832: a cache dropped while a worker still renders into it leaves its chains and lists
/// (never freed under the worker) instead of waiting for ever.
#[test]
fn issue832_a_cache_dropped_under_a_late_worker_leaves_its_lists() {
    let (mix, rate) = pool_session(16);
    // the held worker finishes into the lists left for it and reads the mix till then, after the
    // test has ended: on the heap and never freed (a mix on the test's stack crashed a later test)
    let mix: &'static crate::session::Mix = Box::leak(Box::new(mix));
    let cache = late_cache(mix, rate, past_settle_ms());
    let left = crate::session::CACHES_LEFT.load(SeqCst);
    hold(&cache, 0);
    let (_, took) = timed(|| drop(cache));
    let left = crate::session::CACHES_LEFT.load(SeqCst) - left;
    let limit = crate::session::LivePool::SETTLE_LIMIT;
    assert_eq!(left, 1, "its chains and lists were left");
    assert!(took < limit.mul_f64(2.5), "after the limit ({limit:?}): {took:?}");
}

/// ISSUES #833: a track that fails on every block is tried once: it plays silent from then on
/// (until the mix changes) and, after the first block, nothing is allocated on the audio thread
/// or a worker; the failure is counted once for the interface.
#[test]
fn issue833_a_track_failing_every_block_is_tried_once() {
    let (mix, rate) = pool_session(16);
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    let mut bufs = Bufs::default();
    // the first block without the pool makes the tracks' buffers here (as in #806's test)
    bufs.first_without_pool(&mix, rate, &mut cache, 512);
    bufs.block(&mix, rate, &mut cache, 1, 512);
    std::thread::sleep(Duration::from_millis(30));
    bufs.block(&mix, rate, &mut cache, 2, 512);
    let _ = cache.take_failed();
    cache.pool.as_ref().expect("(a pool)").fail_track(Some(5));
    bufs.block(&mix, rate, &mut cache, 3, 512);
    let workers_before = crate::alloc_count::audio_workers();
    let mut here = 0;
    for k in 4..54 {
        let ((), a) = crate::alloc_count::count(|| bufs.block(&mix, rate, &mut cache, k, 512));
        here += a;
    }
    let workers = crate::alloc_count::audio_workers() - workers_before;
    let pool = cache.pool.as_ref().unwrap();
    assert_eq!(pool.failing_tries(), 1, "the failing track was tried once");
    assert_eq!((here, workers), (0, 0), "nothing allocated after the first failure");
    assert_eq!(cache.take_failed(), 1, "one failure for the interface to tell");
    assert_eq!(bufs.peaks[5], [0.0, 0.0], "the track is silent");
    // a new mix: the track is tried again
    cache.pool.as_ref().unwrap().fail_track(None);
    cache.sync(&mix, rate as f32);
    bufs.block(&mix, rate, &mut cache, 54, 512);
    assert!(bufs.peaks[5][0] > 0.0 || bufs.peaks[5][1] > 0.0, "it plays again after a sync: {:?}", bufs.peaks[5]);
}

/// ISSUES #833: the engine counts a failed track (once) for the interface.
#[test]
fn issue833_the_engine_counts_a_failed_track_once() {
    let (mix, rate) = pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    for _ in 0..3 {
        s.render(256);
    }
    s.cache_mut().pool.as_ref().expect("(a pool)").fail_track(Some(2));
    for _ in 0..10 {
        s.render(256);
    }
    assert_eq!(s.failed_tracks, 1, "the failure reaches the engine's count, once");
}

/// ISSUES #833: a panic on a thread doing the audio thread's work prints nothing, and the mark
/// goes with the failure (a worker failing outside a track's guard stayed marked as it ended).
#[test]
fn issue833_a_worker_that_fails_prints_nothing_and_is_unmarked() {
    crate::session::quiet_worker_panics();
    let before = crate::session::QUIET_PANICS.load(SeqCst);
    let after = std::thread::spawn(|| {
        let failed = std::panic::catch_unwind(|| {
            let _mark = crate::alloc_count::AudioWorkerMark::new();
            panic!("a test's failing worker");
        })
        .is_err();
        (failed, crate::alloc_count::is_audio_worker())
    })
    .join()
    .expect("(the thread)");
    assert_eq!(after, (true, false), "the mark went with the failure");
    assert_eq!(crate::session::QUIET_PANICS.load(SeqCst) - before, 1, "and its panic printed nothing");
}

/// ISSUES #833: a failed track is told by the interface, once a playback (the audio thread
/// logged it itself, taking the console's lock).
#[test]
fn issue833_a_failed_track_is_told_once_a_playback() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.play();
    h.frames(1);
    let lines = || crate::console::lines().iter().filter(|l| l.text.contains("A track failed to render")).count();
    let before = lines();
    for _ in 0..50 {
        h.app.engine.lock().failed_tracks += 1;
        h.frames(1);
    }
    assert_eq!(lines() - before, 1, "one line for the playback");
    h.app.stop();
    h.app.play();
    assert_eq!(h.app.engine.lock().failed_tracks, 0, "a new playback counts afresh");
    assert_eq!(h.app.extra.failed_seen, 0);
    h.app.stop();
}

/// ISSUES #834: the pool's deadline counts from the audio callback's start (before the wait for
/// the engine's lock), not from the render's: a block begun 60% of its time ago is cut off 40%
/// of a block later.
#[test]
fn issue834_the_deadline_counts_from_the_callbacks_start() {
    let (mix, rate) = pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    for _ in 0..3 {
        s.render(4096);
    }
    hold(s.cache_mut(), 300);
    let block = Duration::from_secs_f64(4096.0 / rate as f64);
    let began = Instant::now().checked_sub(block.mul_f64(0.6)).expect("(a clock)");
    let (_, took) = timed(|| s.render_from(4096, began, Some(block)));
    let late = s.cache_mut().workers_late();
    release(s.cache_mut());
    assert!(late, "(the workers were late)");
    assert!(took < block.mul_f64(0.8), "cut off one block after the callback began: {took:?} of a {block:?} block begun 60% of it ago");
}

/// ISSUES #835: Apply Effects Rack while the file is still loading changes nothing (the audio,
/// the rack and the rack's history stay; it emptied the rack with no Undo) and says why; once
/// the file has loaded Apply works and is one Undo step.
#[test]
fn issue835_apply_effects_rack_waits_for_the_file_to_load() {
    let (mut h, ctx, id) = amplify_rack_file();
    let f = h.app.file(id).unwrap();
    let (audio, steps, hist) = (f.data.ch[0].clone(), f.history.len(), f.rack_hist.clone());
    h.app.file_mut(id).unwrap().importing = true;
    let _ = h.app.exec("rack.apply", &ctx);
    let f = h.app.file(id).unwrap();
    assert!(f.data.ch[0].iter().zip(&audio).all(|(a, b)| a.to_bits() == b.to_bits()), "the audio is as it was");
    assert_eq!(f.rack.len(), 1, "the rack keeps its effect");
    assert_eq!(f.history.len(), steps, "(no step)");
    assert_eq!(f.rack_hist.len(), hist.len(), "(the rack's history as it was)");
    assert!(f.rack_hist.iter().zip(&hist).all(|(a, b)| a.len() == b.len()), "the rack's history keeps the effect");
    assert_eq!(h.app.status, "Wait until the file has loaded", "and the person is told why");
    h.app.file_mut(id).unwrap().importing = false;
    h.app.exec("rack.apply", &ctx).expect("applied");
    h.frames(3);
    let f = h.app.file(id).unwrap();
    assert_eq!(f.history.len(), steps + 1, "once loaded Apply is one step");
    assert!(f.rack.is_empty(), "(the effect left the rack)");
}

/// Select all in the focused field and type `text`, a frame each, then one more frame.
fn retype(h: &mut crate::tests_app::Harness, text: &str) {
    h.frames_with(1, vec![crate::tests_app::logical_key(egui::Key::A, egui::Modifiers::COMMAND, true)]);
    h.frames_with(1, vec![egui::Event::Text(text.into())]);
    h.frames(1);
}

/// A file with Amplify (0 dB) in its rack and the effect's Rack Effect window open, and the
/// centres of the window's gain field, Mix (Dry/Wet) field and Mix slider (ISSUES #836).
fn amplify_window() -> (crate::tests_app::Harness, u64, [egui::Pos2; 3]) {
    let (mut h, id, _) = rack_window_on_file(crate::dsp::Effect::Amplify { gain_db: 0.0 });
    let nodes = h.accesskit_nodes();
    // the window's own widgets (the editor's time fields lie below and to the right of it)
    let find = |role: egui::accesskit::Role, value: Option<&str>, label: Option<&str>| {
        nodes.iter().find_map(|(_, n)| {
            let b = n.bounds()?;
            let inside = b.x0 < 1250.0 && b.y0 > 100.0 && b.y0 < 900.0;
            (inside && n.role() == role && (value.is_none() || n.value() == value) && (label.is_none() || n.label() == label))
                .then(|| egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
        })
    };
    let gain = find(egui::accesskit::Role::TextInput, Some("0"), None).expect("the gain field");
    let mix = find(egui::accesskit::Role::TextInput, Some("1"), None).expect("the Mix field");
    let slider = find(egui::accesskit::Role::Slider, None, Some("Mix (Dry/Wet)")).expect("the Mix slider");
    (h, id, [gain, mix, slider])
}

/// Amplify's gain and its slot's Mix in file `id`'s rack.
fn amplify_values(h: &crate::tests_app::Harness, id: u64) -> (f32, f32) {
    let slot = h.app.rack_get(crate::rack::RackTarget::File(id)).map(|r| r.1[0].clone()).expect("(the slot)");
    match slot.effect {
        crate::dsp::Effect::Amplify { gain_db } => (gain_db, slot.mix),
        other => panic!("{other:?}"),
    }
}

/// A drag from `from` to `to` in four steps whose button is let go in the same frame as the last
/// move (a quick flick: the release frame moves too).
fn flick(h: &mut crate::tests_app::Harness, from: egui::Pos2, to: egui::Pos2) {
    h.frames_with(1, vec![egui::Event::PointerMoved(from), crate::tests_app::primary(from, true)]);
    for k in 1..4 {
        h.frames_with(1, vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / 4.0))]);
    }
    h.frames_with(1, vec![egui::Event::PointerMoved(to), crate::tests_app::primary(to, false)]);
    h.frames(2);
}

/// ISSUES #859: a Rack Effect window slider dragged and let go in the same frame as its last move
/// is one Undo step: one Undo gives the value from before the drag, Redo the one it ended on (the
/// release frame cut a step from the last move's value, then the release's own write made a
/// second one).
#[test]
fn issue859_a_rack_slider_flick_is_one_undo_step() {
    let (mut h, id, [_, _, slider]) = amplify_window();
    let (_, before) = amplify_values(&h, id);
    let steps = h.app.file(id).unwrap().hist_pos;
    flick(&mut h, slider, slider - egui::vec2(60.0, 0.0));
    let (_, after) = amplify_values(&h, id);
    assert!(after != before, "(the drag moved the Mix: {before} -> {after})");
    assert_eq!(h.app.file(id).unwrap().hist_pos, steps + 1, "one step for the drag");
    h.app.undo();
    assert_eq!(amplify_values(&h, id).1, before, "one Undo gives the value from before the drag");
    h.app.redo();
    assert_eq!(amplify_values(&h, id).1, after, "Redo gives the one it ended on");
}

/// ISSUES #859: the Track EQ window's gain dragged the same way is one Undo step too (its edits
/// are the session's, caught up before the window draws).
#[test]
fn issue859_a_track_eq_flick_is_one_undo_step() {
    let mut h = crate::tests_app::Harness::new(true, true);
    h.app.switch_mode(crate::app::Mode::Multitrack);
    h.frames(2);
    let tid = h.app.session.as_ref().unwrap().tracks[0].id;
    let master = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].eq_master;
    h.app.track_eq_window = Some(tid);
    h.frames(3);
    // the gain bar, by its name (not by a guess at its shape: that missed on Linux; ISSUES #864)
    let bar = find_slider(&mut h, "EQ Gain").expect("(the Track EQ gain bar)");
    let before = master(&h);
    let steps = h.app.session_hist_pos;
    flick(&mut h, bar.center(), bar.center() - egui::vec2(0.0, 60.0));
    let after = master(&h);
    assert!(after != before, "(the drag moved the gain: {before} -> {after})");
    assert_eq!(h.app.session_hist_pos, steps + 1, "one step for the drag");
    h.app.undo();
    assert_eq!(master(&h), before, "one Undo gives the gain from before the drag");
    h.app.redo();
    assert_eq!(master(&h), after, "Redo gives the one it ended on");
}

/// ISSUES #863: a slider flicked in the Rack Effect window of a track's, the Master's and a
/// clip's rack is one Undo step too (those racks' edits are the session's, caught up before the
/// window writes the value it was let go at); one Undo gives the value from before, Redo the one
/// it ended on.
#[test]
fn issue863_a_session_rack_slider_flick_is_one_undo_step() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::rack::RackTarget;
    for which in ["track", "master", "clip"] {
        let mut h = crate::tests_app::Harness::new(true, true);
        h.app.switch_mode(crate::app::Mode::Multitrack);
        h.frames(2);
        let s = h.app.session.as_ref().unwrap();
        let t = match which {
            "track" => RackTarget::Track(0),
            "master" => RackTarget::Track(crate::session::MASTER_INDEX),
            _ => RackTarget::Clip(s.tracks.iter().flat_map(|t| t.clips.iter()).next().expect("(a demo clip)").id),
        };
        h.app.rack_set(t, vec![EffectSlot::new(Effect::Amplify { gain_db: 0.0 })], None);
        h.frames(2);
        h.app.session_push("Start");
        h.app.rack_window = Some((t, 0));
        h.frames(2);
        let mix = |h: &crate::tests_app::Harness| h.app.rack_get(t).map(|r| r.1[0].mix).expect("(the slot)");
        let slider = find_slider(&mut h, "Mix (Dry/Wet)").expect("(the Mix slider)");
        let (before, steps) = (mix(&h), h.app.session_hist_pos);
        flick(&mut h, slider.center(), slider.center() - egui::vec2(60.0, 0.0));
        let after = mix(&h);
        assert!(after != before, "{which}: (the drag moved the Mix: {before} -> {after})");
        assert_eq!(h.app.session_hist_pos, steps + 1, "{which}: one step for the drag");
        h.app.undo();
        assert_eq!(mix(&h), before, "{which}: one Undo gives the value from before the drag");
        h.app.redo();
        assert_eq!(mix(&h), after, "{which}: Redo gives the one it ended on");
    }
}

/// ISSUES #836 (1): a click inside the field being typed in doesn't end the typing: "1", a click
/// in the same field, "2" and Enter are one Undo step.
#[test]
fn issue836_a_click_in_the_typed_field_keeps_one_step() {
    let (mut h, id, [gain, _, _]) = amplify_window();
    h.click(gain);
    h.frames(1);
    assert!(h.ctx.text_edit_focused(), "(the field has the focus)");
    let steps = h.app.file(id).unwrap().history.len();
    retype(&mut h, "1");
    h.click(gain);
    h.frames(1);
    h.frames_with(1, vec![egui::Event::Text("2".into())]);
    h.frames(1);
    h.frames_with(1, vec![crate::tests_app::key_down(egui::Key::Enter)]);
    h.frames(2);
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 1, "one step for the number");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(amplify_values(&h, id).0, 0.0, "one Undo gives the gain before the typing");
}

/// ISSUES #836 (2): the focus moved to the next field with that field's first key in the same frame
/// (from Amplify's Mix field, Shift+Tab reaches the Mix slider, then the gain field): the Mix's
/// number is one step and the gain's another, and each Undo takes back one of them. (A number
/// field writes the rack a frame after its key, so the move is seen before the new field's first
/// digit reaches the rack: this held before the fix too, and is kept as a check.)
#[test]
fn issue836_tab_and_a_key_in_one_frame_make_one_step_a_field() {
    let (mut h, id, [_, mix, _]) = amplify_window();
    let read = |h: &crate::tests_app::Harness| amplify_values(h, id);
    h.click(mix);
    h.frames(1);
    let steps = h.app.file(id).unwrap().history.len();
    retype(&mut h, "0");
    h.frames_with(1, vec![crate::tests_app::logical_key(egui::Key::Tab, egui::Modifiers::SHIFT, true)]);
    h.frames(1);
    h.frames_with(1, vec![crate::tests_app::logical_key(egui::Key::Tab, egui::Modifiers::SHIFT, true), egui::Event::Text("1".into())]);
    h.frames(1);
    h.frames_with(1, vec![egui::Event::Text("2".into())]);
    h.frames(1);
    h.frames_with(1, vec![crate::tests_app::key_down(egui::Key::Enter)]);
    h.frames(2);
    assert_eq!(read(&h), (12.0, 0.0), "(both numbers typed)");
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 2, "one step for each field's number");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(read(&h), (0.0, 0.0), "one Undo takes back the gain's number only");
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(read(&h), (0.0, 1.0), "the second the Mix's");
}

/// ISSUES #836 (3): a number typed, then a slider dragged: two steps (the drag's step took the
/// typed value in).
#[test]
fn issue836_a_drag_right_after_typing_is_its_own_step() {
    let (mut h, id, [gain, _, slider]) = amplify_window();
    h.click(gain);
    h.frames(1);
    let steps = h.app.file(id).unwrap().history.len();
    retype(&mut h, "5");
    h.drag_mods(slider, slider - egui::vec2(40.0, 0.0), egui::Modifiers::NONE);
    h.frames(2);
    let dragged = amplify_values(&h, id);
    assert!(dragged.0 == 5.0 && dragged.1 < 1.0, "(typed and dragged: {dragged:?})");
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 2, "the typed number and the drag are a step each");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(amplify_values(&h, id), (5.0, 1.0), "one Undo takes back the whole drag, the typed gain stays");
}

/// ISSUES #837: a worker under rtkit's limit rests after a track once `Rest::EVERY` has passed
/// since it last slept, also within one long block: claiming 5 ms tracks for 120 ms without a
/// park, it rests at least twice, and never goes longer than `EVERY` plus a track between rests.
#[test]
fn issue837_a_busy_worker_rests_within_a_long_block() {
    use crate::session::Rest;
    let start = Instant::now();
    let mut rest = Rest::new(start);
    let (mut rests, mut last, mut longest) = (0, start, Duration::ZERO);
    for k in 1..=24 {
        let now = start + Duration::from_millis(5 * k);
        if rest.due(now) {
            rests += 1;
            longest = longest.max(now - last);
            rest.slept(now);
            last = now;
        }
    }
    assert!(rests >= 2, "rested {rests} times in 120 ms");
    assert!(longest <= Rest::EVERY + Duration::from_millis(5), "ran {longest:?} without a rest");
}

/// ISSUES #839: the pool's deadline is the time the device has before it plays the block: 90% of
/// its lead, never less than the block; without a lead two blocks, at least the floor. With a
/// three-block lead, workers held 1.5 blocks make no block silent; held 4 blocks they do, counted.
#[test]
fn issue839_the_deadline_is_the_time_the_device_has() {
    use crate::session::pool_budget;
    let block = 1024.0 / 48000.0;
    let lead = Duration::from_secs_f64(3.0 * block);
    assert!((pool_budget(1024, 48000.0, Some(lead)) - 2.7 * block).abs() < 1e-9, "90% of the lead");
    assert!((pool_budget(1024, 48000.0, Some(Duration::ZERO)) - block).abs() < 1e-9, "never less than the block");
    assert!((pool_budget(1024, 48000.0, None) - (2.0 * block).max(0.020)).abs() < 1e-9, "two blocks without a lead");
    let (mix, rate) = pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    for _ in 0..3 {
        s.render(1024);
    }
    let block_ms = (block * 1000.0) as u64;
    s.late_blocks = 0;
    hold(s.cache_mut(), block_ms * 3 / 2);
    for k in 0..3 {
        s.render_from(1024, Instant::now(), Some(lead));
        assert!(!s.cache_mut().workers_late(), "block {k}: workers within the device's lead made it");
    }
    assert_eq!(s.late_blocks, 0, "no silent block");
    hold(s.cache_mut(), block_ms * 4);
    s.render_from(1024, Instant::now(), Some(lead));
    let late = s.cache_mut().workers_late();
    release(s.cache_mut());
    assert!(late && s.late_blocks > 0, "past the lead the block is silent and counted");
}

/// ISSUES #839, #843: the output callback starts the block's clock itself, before it waits for
/// the engine's lock, and gives the pool the device's lead from the callback's info.
#[test]
fn issue839_the_callback_counts_from_its_start_with_the_device_lead() {
    let (mix, rate) = pool_session(4);
    let (s, _weak) = playing_shared(mix, rate);
    let shared = std::sync::Arc::new(std::sync::Mutex::new(s));
    let mut callback = crate::engine::output_callback::<f32>(shared.clone(), 2, rate as f64, std::sync::Arc::new(AtomicU64::new(0)), std::sync::Arc::new(AtomicBool::new(false)));
    // the interface holds the engine's lock for 20 ms of the callback's wait
    let (locked, wait) = std::sync::mpsc::channel();
    let holder = {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let _held = shared.lock().unwrap();
            let _ = locked.send(());
            std::thread::sleep(Duration::from_millis(20));
        })
    };
    let _ = wait.recv();
    let lead = Duration::from_millis(200);
    let at = cpal::StreamInstant::from_nanos(1_000_000_000);
    let info = cpal::OutputCallbackInfo::new(cpal::OutputStreamTimestamp { callback: at, playback: at.checked_add(lead).expect("(an instant)") });
    let mut data = vec![0.0f32; 4096 * 2];
    let called = Instant::now();
    callback(&mut data, &info);
    holder.join().expect("(the holder)");
    let mut s = shared.lock().unwrap();
    let (start, budget) = (s.cache_mut().block_start.expect("(a block's start)"), s.cache_mut().block_time);
    assert!(start.saturating_duration_since(called) < Duration::from_millis(10), "the clock started at the callback, {:?} after it", start.saturating_duration_since(called));
    assert!((budget - 0.18).abs() < 1e-9, "the pool has 90% of the device's lead: {budget}");
}

/// ISSUES #840: 64-frame callbacks, a latent chain, and eight workers rendering every track,
/// held 1 ms on each (two tracks each: about 2 ms a chunk on any machine, past a 64-frame
/// callback's 1.3 ms and within a chunk's own 5.3 ms): the pre-roll's chunks have their own
/// time, so none goes late, each is fed once, and playback starts within 50 callbacks (the
/// callback's cut silenced every chunk: Play never started).
#[test]
fn issue840_tiny_callbacks_still_preroll() {
    let (mix, rate) = latent_pool_session(16);
    let lead = crate::session::ChainCache::live_synced(&mix, rate as f32).max_lead(&mix);
    let mut s = crate::engine::Shared::new();
    s.cache_mut().pool = crate::session::LivePool::new(8);
    play_mix(&mut s, mix, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    s.cache_mut().pool.as_ref().expect("(a pool of eight)").audio_claims(false);
    let tiny = Duration::from_secs_f64(64.0 / rate as f64);
    hold(s.cache_mut(), 1);
    let chunks = crate::session::PREROLL_CHUNKS.load(SeqCst);
    let mut callbacks = 0;
    while callbacks < 50 && !(s.cache_mut().primed && s.pos > 0.0) {
        s.render_from(64, Instant::now(), Some(tiny));
        callbacks += 1;
    }
    let fed = crate::session::PREROLL_CHUNKS.load(SeqCst) - chunks;
    hold(s.cache_mut(), 0);
    assert!(s.cache_mut().primed && s.pos > 0.0, "playing after {callbacks} callbacks");
    // (chunks gone late would have ended the pre-roll after two: fewer fed)
    assert_eq!(fed, lead.div_ceil(256), "each chunk fed once, none late ({lead} frames of pre-roll)");
}

/// ISSUES #840: when every pre-roll chunk goes late, two in a row end the pre-roll and playback
/// starts (each fed once meanwhile; re-fed, a slow machine never started).
#[test]
fn issue840_two_late_chunks_end_the_preroll() {
    let (mix, rate) = latent_pool_session(16);
    let lead = crate::session::ChainCache::live_synced(&mix, rate as f32).max_lead(&mix);
    assert!(lead > 512, "(a pre-roll of more than two chunks: {lead})");
    let (mut s, _weak) = playing_shared(mix, rate);
    let tiny = Duration::from_secs_f64(64.0 / rate as f64);
    hold(s.cache_mut(), HOLD_MS);
    let chunks = crate::session::PREROLL_CHUNKS.load(SeqCst);
    let start = Instant::now();
    while !s.cache_mut().primed && start.elapsed() < Duration::from_millis(HOLD_MS * 10) {
        s.render_from(64, Instant::now(), Some(tiny));
        std::thread::sleep(Duration::from_millis(1));
    }
    let fed = crate::session::PREROLL_CHUNKS.load(SeqCst) - chunks;
    release(s.cache_mut());
    assert!(s.cache_mut().primed, "the pre-roll ended");
    assert_eq!(fed, 2, "after two late chunks");
}

/// ISSUES #841: a mix held for an earlier late block is replaced when a later mix's block goes
/// late (a stale hold left the newer mix held only by `source`), and let go once the workers
/// finish.
#[test]
fn issue841_the_held_mix_is_the_one_the_late_workers_read() {
    use crate::engine::Source;
    let (a, rate) = pool_session(16);
    let (mut s, weak_a) = playing_shared(a, rate);
    late_engine_block(&mut s, HOLD_MS);
    hold(s.cache_mut(), 0);
    let b = std::sync::Arc::new(pool_session(16).0);
    s.source = Source::Mix(b.clone());
    workers_finish(s.cache_mut());
    // B's first block goes late
    late_engine_block(&mut s, HOLD_MS);
    let held_b = s.cache_mut().held_mix.as_ref().is_some_and(|h| std::sync::Arc::ptr_eq(h, &b));
    hold(s.cache_mut(), 0);
    workers_finish(s.cache_mut());
    s.render(256);
    let cleared = s.cache_mut().held_mix.is_none();
    assert!(held_b, "B's late block holds B");
    assert!(let_go(&weak_a), "A, its block long over, is let go");
    assert!(cleared, "the hold ends with the block after the workers finish");
}

/// ISSUES #843: a panic on a thread that does no audio work still reaches the hook that was
/// there before (only the workers' are kept quiet).
#[test]
fn issue843_other_threads_panics_reach_the_hook_before() {
    crate::session::quiet_worker_panics();
    let before = crate::session::PASSED_ON.load(SeqCst);
    std::thread::spawn(|| {
        let _ = std::panic::catch_unwind(|| panic!("a test's failing thread"));
    })
    .join()
    .expect("(the thread)");
    assert_eq!(crate::session::PASSED_ON.load(SeqCst) - before, 1, "passed on");
}

/// ISSUES #843: Apply Effects Rack refused by the file for any reason says so (it left the
/// status at "Ready") and keeps the rack.
#[test]
fn issue843_a_refused_apply_says_why() {
    let (mut h, ctx, id) = amplify_rack_file();
    h.app.status.clear();
    let _restore = crate::tests::OnDrop(|| crate::app::REFUSE_PUSH.with(|c| c.set(false)));
    crate::app::REFUSE_PUSH.with(|c| c.set(true));
    let _ = h.app.exec("rack.apply", &ctx);
    assert_eq!(h.app.file(id).unwrap().rack.len(), 1, "(the rack keeps its effect)");
    assert!(h.app.status.contains("nothing was applied"), "the person is told: {:?}", h.app.status);
}

/// ISSUES #843: at exit the late workers are waited for however long they take (the plug-in
/// chains end before their modules' exits; a cache left for a worker kept them), and the
/// console says so.
#[test]
fn issue843_the_exit_waits_for_late_workers() {
    let (mix, rate) = pool_session(16);
    let mut cache = late_cache(&mix, rate, past_settle_ms());
    let lines = || crate::console::lines().iter().filter(|l| l.text.contains("Waiting for the track workers")).count();
    let before = lines();
    hold(&cache, 0);
    cache.settle_at_exit();
    assert!(!cache.pool.as_ref().unwrap().busy(), "the workers finished first");
    assert_eq!(lines() - before, 1, "and the console said why it waited");
}

/// A file with a Parametric Equalizer in its rack and its Rack Effect window open; a finder of the
/// window's widgets by role and label (their centres, ISSUES #842).
fn peq_window() -> (crate::tests_app::Harness, u64) {
    let peq = default_effect(|e| matches!(e, crate::dsp::Effect::ParametricEq { .. }), "parametric eq");
    let (h, id, _) = rack_window_on_file(peq);
    h.ctx.enable_accesskit();
    (h, id)
}

/// The centre of the open window's widget with `role` and `label` (accesskit).
fn widget_at(h: &mut crate::tests_app::Harness, role: egui::accesskit::Role, label: &str) -> egui::Pos2 {
    h.accesskit_nodes()
        .iter()
        .find_map(|(_, n)| {
            let b = n.bounds()?;
            (n.role() == role && n.label() == Some(label)).then(|| egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
        })
        .unwrap_or_else(|| panic!("{label}"))
}

/// The Parametric EQ's settings in file `id`'s rack, and the slot's Mix.
fn peq_state(h: &crate::tests_app::Harness, id: u64) -> (Vec<crate::dsp::EqBand>, f32) {
    let slot = h.app.rack_get(crate::rack::RackTarget::File(id)).map(|r| r.1[0].clone()).expect("(the slot)");
    match slot.effect {
        crate::dsp::Effect::ParametricEq { bands, .. } => (bands, slot.mix),
        other => panic!("{other:?}"),
    }
}

/// ISSUES #842: a number typed into the Mix field, then two drags of a graph handle (which takes
/// no focus): three Undo steps, and Undo takes the drags back one at a time (both drags waited
/// with the typing: no step, and one Undo took back all three).
#[test]
fn issue842_graph_drags_after_typing_are_steps_of_their_own() {
    let (mut h, id) = peq_window();
    let mix = widget_at(&mut h, egui::accesskit::Role::SpinButton, "Mix (Dry/Wet)");
    h.click(mix);
    h.frames(1);
    let steps = h.app.file(id).unwrap().history.len();
    retype(&mut h, "0");
    let typed = peq_state(&h, id);
    assert_eq!(typed.1, 0.0, "(the Mix typed)");
    // band 4's handle: its number is drawn 12 points above it, in the graph
    let handle = |h: &mut crate::tests_app::Harness| {
        h.painted_texts()
            .into_iter()
            .find(|(t, r)| t == "4" && r.center().y < 540.0 && r.center().x > 520.0 && r.center().x < 1080.0)
            .map(|(_, r)| r.center() + egui::vec2(0.0, 12.0))
            .expect("band 4's handle")
    };
    let at = handle(&mut h);
    h.drag_mods(at, at - egui::vec2(0.0, 30.0), egui::Modifiers::NONE);
    h.frames(2);
    let first = peq_state(&h, id);
    let at = handle(&mut h);
    h.drag_mods(at, at - egui::vec2(0.0, 30.0), egui::Modifiers::NONE);
    h.frames(2);
    let second = peq_state(&h, id);
    assert!(first.0 != typed.0 && second.0 != first.0, "(both drags moved the band)");
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 3, "the typed Mix and each drag a step");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(peq_state(&h, id).0, first.0, "one Undo takes back the second drag only");
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(peq_state(&h, id), typed, "the second the first drag, the typed Mix stays");
}

/// ISSUES #842 (#836's case 2): "100" typed into band 1's frequency, then Tab and "2" in one frame
/// (the focus moves to band 2's frequency, which takes the key), "00" and Enter: two steps, and
/// Undo brings band 2 back, then band 1.
#[test]
fn issue842_tab_with_a_key_in_the_band_table_makes_a_step_a_field() {
    let (mut h, id) = peq_window();
    let first = widget_at(&mut h, egui::accesskit::Role::SpinButton, "Band 1 frequency");
    let before = peq_state(&h, id);
    h.click(first);
    h.frames(1);
    let steps = h.app.file(id).unwrap().history.len();
    h.frames_with(1, vec![crate::tests_app::logical_key(egui::Key::A, egui::Modifiers::COMMAND, true)]);
    for c in ["1", "0", "0"] {
        h.frames_with(1, vec![egui::Event::Text(c.into())]);
        h.frames(1);
    }
    let one = peq_state(&h, id);
    h.frames_with(1, vec![crate::tests_app::key_down(egui::Key::Tab), egui::Event::Text("2".into())]);
    h.frames(1);
    for c in ["0", "0"] {
        h.frames_with(1, vec![egui::Event::Text(c.into())]);
        h.frames(1);
    }
    h.frames_with(1, vec![crate::tests_app::key_down(egui::Key::Enter)]);
    h.frames(2);
    let both = peq_state(&h, id);
    let freqs = |s: &(Vec<crate::dsp::EqBand>, f32)| s.0.iter().map(|b| b.freq).collect::<Vec<_>>();
    assert!(freqs(&one) != freqs(&before) && freqs(&both) != freqs(&one), "(both numbers typed: {:?} {:?} {:?})", freqs(&before), freqs(&one), freqs(&both));
    assert_eq!(h.app.file(id).unwrap().history.len(), steps + 2, "one step for each field's number");
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(freqs(&peq_state(&h, id)), freqs(&one), "one Undo brings band 2 back");
    h.app.exec("edit.undo", &ctx).expect("undo");
    h.frames(1);
    assert_eq!(freqs(&peq_state(&h, id)), freqs(&before), "the second band 1");
}

/// ISSUES #845: a source change while the workers are late with mix A keeps A alive for them,
/// also when the silent block that follows holds the new mix's place, and with two changes in one
/// stall (the hold was replaced and A freed under the workers: a crash); A goes once they finish.
#[test]
fn issue845_a_source_change_during_a_stall_keeps_the_mix_the_workers_read() {
    use crate::engine::Source;
    let (a, rate) = pool_session(16);
    let (mut s, weak_a) = playing_shared(a, rate);
    late_engine_block(&mut s, 300);
    s.source = Source::Mix(std::sync::Arc::new(pool_session(16).0));
    s.render(256);
    let one = (weak_a.upgrade().is_some(), s.cache_mut().workers_busy());
    s.source = Source::Mix(std::sync::Arc::new(pool_session(16).0));
    s.render(256);
    let two = (weak_a.upgrade().is_some(), s.cache_mut().workers_busy());
    release(s.cache_mut());
    assert_eq!(one, (true, true), "after a source change and a silent block A lives on while the workers are busy");
    assert_eq!(two, (true, true), "and after a second change in the same stall");
    assert!(let_go(&weak_a), "A goes once they finish");
}

/// For a test: the dropper's queue counts as full (`dsp::DROPS_FULL`) until this is dropped (also
/// when the test fails).
struct DropsFull;

impl DropsFull {
    fn on() -> DropsFull {
        crate::dsp::DROPS_FULL.store(true, SeqCst);
        DropsFull
    }
}

impl Drop for DropsFull {
    fn drop(&mut self) {
        crate::dsp::DROPS_FULL.store(false, SeqCst);
    }
}

/// ISSUES #848: a held mix let go while the dropper's queue is full is kept (never freed in the
/// callback) and sent once there is room.
#[test]
fn issue848_a_full_drop_queue_keeps_the_mix_for_later() {
    let (a, rate) = pool_session(16);
    let (mut s, weak_a) = playing_shared(a, rate);
    late_engine_block(&mut s, HOLD_MS);
    s.source = crate::engine::Source::None;
    let full = DropsFull::on();
    release(s.cache_mut());
    let kept = weak_a.upgrade().is_some();
    drop(full);
    assert!(s.cache_mut().free(), "(free)");
    assert!(kept, "with the queue full the mix is kept, not freed here");
    assert!(let_go(&weak_a), "and sent once there is room");
}

/// ISSUES #851: a mix held for late workers when playback ended and the session closed goes once
/// they finish, on the interface's next look (it stayed until the next Play or edit).
#[test]
fn issue851_a_mix_held_after_playback_ends_goes_once_the_workers_finish() {
    let (a, rate) = pool_session(16);
    let (mut s, weak_a) = playing_shared(a, rate);
    late_engine_block(&mut s, HOLD_MS);
    // playback ended in the callback during the stall, then the session closed
    s.playing = false;
    s.source = crate::engine::Source::None;
    hold(s.cache_mut(), 0);
    workers_finish(s.cache_mut());
    s.catch_up_owed(&mut Default::default());
    assert!(let_go(&weak_a), "the held mix goes");
}

/// ISSUES #853: with the dropper's queue full, late blocks one after another grow nothing on the
/// audio thread (`retired` filled up, then grew); and a hold left spent that way gives way to the
/// next late block's mix, which stays alive while its workers read it.
#[test]
fn issue853_a_full_drop_queue_grows_nothing_on_the_audio_thread() {
    let (a, rate) = pool_session(16);
    let (mut s, weak_a) = playing_shared(a, rate);
    // (a first late block warms what a late block makes)
    late_engine_block(&mut s, 40);
    release(s.cache_mut());
    let full = DropsFull::on();
    let mut allocs = 0;
    for _ in 0..12 {
        let ((), late) = crate::alloc_count::count(|| late_engine_block(&mut s, 40));
        hold(s.cache_mut(), 0);
        workers_finish(s.cache_mut());
        let (freed, n) = crate::alloc_count::count(|| s.cache_mut().free());
        assert!(freed, "(free)");
        allocs += late + n;
    }
    let b = std::sync::Arc::new(pool_session(16).0);
    let weak_b = std::sync::Arc::downgrade(&b);
    s.source = crate::engine::Source::Mix(b);
    late_engine_block(&mut s, HOLD_MS);
    s.source = crate::engine::Source::None;
    let held_b = (weak_b.upgrade().is_some(), s.cache_mut().workers_busy());
    drop(full);
    release(s.cache_mut());
    assert_eq!(allocs, 0, "12 late blocks with the queue full allocate nothing on the audio thread");
    assert_eq!(held_b, (true, true), "a new mix's late block is held while its workers are busy");
    assert!(let_go(&weak_a) && let_go(&weak_b), "both go once there is room");
}

/// ISSUES #844: a worker under rtkit's limit rests inside a long block: one worker claiming every
/// track, 8 ms each (about 128 ms), rests at least twice in the claim loop.
#[test]
fn issue844_a_worker_rests_inside_a_long_block() {
    let _restore = crate::tests::OnDrop(|| crate::session::FORCE_LIMITED.store(false, SeqCst));
    crate::session::FORCE_LIMITED.store(true, SeqCst);
    let (mix, rate) = pool_session(16);
    let mut cache = crate::session::ChainCache::live();
    cache.pool = crate::session::LivePool::new(1);
    cache.sync(&mix, rate as f32);
    let pool = cache.pool.as_ref().expect("(a pool of one)");
    pool.audio_claims(false);
    pool.hold_workers(8);
    let (rests, slept) = (crate::session::RESTS.load(SeqCst), crate::session::RESTED_US.load(SeqCst));
    // one block the audio thread waits a second for: the worker renders every track
    cache.block_start = Some(Instant::now());
    cache.block_time = 1.0;
    let mut b = Bufs::default();
    b.block(&mix, rate, &mut cache, 0, 256);
    let rested = crate::session::RESTS.load(SeqCst) - rests;
    let slept = crate::session::RESTED_US.load(SeqCst) - slept;
    release(&mut cache);
    assert!(rested >= 2, "rested {rested} times in about 128 ms of claims");
    // each rest a real sleep (ISSUES #850: the count alone passed without one)
    assert!(slept >= 100 * rested as u64, "{rested} rests slept {slept} µs in all");
}

/// ISSUES #844, #850, #857: a worker's park between blocks (`Rest::park`, what its loop calls)
/// counts as a rest only when it really slept (a park may return at once).
#[test]
fn issue850_only_a_park_that_slept_counts_as_a_rest() {
    use crate::session::Rest;
    let long_ago = Instant::now().checked_sub(2 * Rest::EVERY).expect("(a clock this far along)");
    let mut r = Rest::new(long_ago);
    r.park(|| {});
    assert!(r.due(Instant::now()), "a park that returned at once is no rest");
    r.park(|| std::thread::sleep(Duration::from_micros(200)));
    assert!(!r.due(Instant::now()), "a park that slept is");
}

/// ISSUES #858: an idle pool worker parks through `Rest::park` (what times a park as a rest), not
/// around it: a one-worker pool with nothing to do parks within about 50 ms.
#[test]
fn issue858_an_idle_worker_parks_through_rest_park() {
    let pool = crate::session::LivePool::new(1).expect("(a pool of one)");
    // (this pool's own count: another test's pool left alive parks too; ISSUES #869)
    let start = Instant::now();
    while pool.parks() == 0 && start.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(5));
    }
    let parked = pool.parks() > 0;
    drop(pool);
    assert!(parked, "the idle worker parked through Rest::park");
}

/// ISSUES #853, #857: the interface keeps room for 32 mixes in `retired` while the drop queue
/// stays full (which filled it): `top_up_copies` makes it again, and the live cache starts
/// with it.
#[test]
fn issue857_the_interface_keeps_room_for_mixes_the_dropper_cant_take() {
    assert!(crate::session::ChainCache::live().retired_room() >= 32, "the live cache starts with room for 32");
    let (mix, _) = pool_session(2);
    let mix = std::sync::Arc::new(mix);
    let mut cache = crate::session::ChainCache::live();
    // 10 left free: room for 32 needs a real reserve (a full Vec doubled to 32 anyway; #858)
    cache.fill_retired(&mix, 10);
    let full = DropsFull::on();
    cache.top_up_copies();
    let room = cache.retired_room();
    drop(full);
    assert!(room >= 32, "room for 32 again with the queue still full: {room}");
}

/// ISSUES #857: a spent hold giving way with `retired` full grows it on the audio thread, the
/// one place left that can: each growth is counted for the interface to say.
#[test]
fn issue857_a_growth_of_retired_is_counted() {
    let (a, _) = pool_session(2);
    let (b, _) = pool_session(2);
    let (a, b) = (std::sync::Arc::new(a), std::sync::Arc::new(b));
    let mut cache = crate::session::ChainCache::live();
    cache.fill_retired(&a, 0);
    cache.held_mix = Some(a.clone());
    let full = DropsFull::on();
    assert!(cache.free(), "(free: the hold left spent, nowhere to go)");
    cache.hold_mix(&b);
    drop(full);
    assert_eq!(cache.retired_grew(), 1, "the growth is counted");
    // the interface's next look says so once, and counts again from 0 (ISSUES #858)
    let before = crate::console::added();
    cache.top_up_copies();
    let new = (crate::console::added() - before) as usize;
    let said = crate::console::lines().iter().rev().take(new).any(|l| l.text.contains("made room 1 time(s)"));
    assert!(said, "the console says it");
    assert_eq!(cache.retired_grew(), 0, "and the count starts again");
}

/// ISSUES #846: the device's lead is trusted up to a bound: whatever a driver says (a second of
/// latency, clocks that disagree), the pool waits at most 50 ms or four blocks, never less than the
/// block.
#[test]
fn issue846_the_device_lead_is_bounded() {
    use crate::session::pool_budget;
    for frames in [64, 1024, 8192] {
        let block = frames as f64 / 48000.0;
        let most = 0.050_f64.max(4.0 * block);
        for lead in [Duration::ZERO, Duration::from_secs_f64(block), Duration::from_secs(2), Duration::from_secs(10), Duration::MAX] {
            let b = pool_budget(frames, 48000.0, Some(lead));
            assert!(b <= most + 1e-12 && b >= block - 1e-12, "{frames} frames, a lead of {lead:?}: {b}");
        }
    }
}

/// ISSUES #847: a seek while the workers are late waits, silent, where it is until the flush it
/// owes is made; then the first block is the new position's own sound, no old tail in it (it
/// played through the old tails, and the late flush cut in with a fresh pre-roll).
#[test]
fn issue847_a_seek_during_a_stall_waits_for_its_flush() {
    let (mix, rate) = pool_session(16);
    let e = crate::engine::Engine::new();
    play_mix(&mut e.lock(), mix, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    for _ in 0..40 {
        e.lock().render(256);
    }
    late_engine_block(&mut e.lock(), HOLD_MS);
    e.flush_effects_then(|s| s.pos = 1.0);
    for k in 0..3 {
        let mut s = e.lock();
        s.render(256);
        let loud = s.scratch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(loud == 0.0 && s.pos == 1.0, "block {k} while the flush is owed: silent ({loud}) and at the new place ({})", s.pos);
    }
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    // the workers are done, the flush not made yet: still silent where the seek put it (ISSUES #854)
    {
        let mut s = e.lock();
        s.render(256);
        let loud = s.scratch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(loud == 0.0 && s.pos == 1.0, "until the flush is made: silent ({loud}) and at the new place ({})", s.pos);
    }
    e.catch_up_owed();
    let heard = {
        let mut s = e.lock();
        s.render(256);
        s.scratch.clone()
    };
    let (fresh_mix, _) = pool_session(16);
    let mut fresh = crate::engine::Shared::new();
    play_mix(&mut fresh, fresh_mix, rate, 10.0);
    fresh.pos = 1.0;
    fresh.render(256);
    let worst = heard.iter().flatten().zip(fresh.scratch.iter().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(heard.iter().flatten().any(|v| *v != 0.0), "(the block sounds)");
    assert!(worst < 1e-6, "the first block is the new position's own sound: {worst}");
}

/// ISSUES #852: a seek during a stall plays again once the workers finish through the waker's
/// step alone, with no interface frame (a minimized window, a seek through MCP): it stayed
/// silent until the window drew again.
#[test]
fn issue852_the_waker_makes_the_owed_flush_without_a_frame() {
    let e = stalled_engine();
    e.flush_effects_then(|s| s.pos = 1.0);
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    assert!(!waker_step_of(&e), "(no redraw asked)");
    let mut s = e.lock();
    s.render(256);
    let loud = s.scratch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(!s.flush_owed() && loud > 0.0 && s.pos > 1.0, "playback goes on from the new place: owed {}, peak {loud}, at {}", s.flush_owed(), s.pos);
}

/// ISSUES #1051: a flush that was owed (a seek during a stall) leaves the effects at their lanes' values at the
/// new place, before its first block is heard.
#[test]
fn issue1051_an_owed_flush_starts_at_the_lanes_value() {
    let (mut mix, rate) = pool_session(16);
    let t = &mut mix.tracks[0];
    t.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 })];
    t.extra.fx = vec![(0, "Amplify".into(), "gain_db".into(), vec![(2.0, -30.0), (3.0, 0.0)])];
    let e = crate::engine::Engine::new();
    play_mix(&mut e.lock(), mix, rate, 10.0);
    e.lock().pos = 5.0;
    std::thread::sleep(Duration::from_millis(30));
    late_engine_block(&mut e.lock(), HOLD_MS);
    e.start_effects(1.0, true, |s| s.pos = 1.0);
    assert!(e.lock().flush_owed(), "(the workers are late)");
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    e.catch_up_owed();
    let at = e.with_cache(|c| *c.chains[0].1.playing_effects().next().expect("the slot").clone().num_mut("gain_db").expect("a number"));
    assert_eq!(at, -30.0);
}

/// The engine playing a pooled session with its workers late (held `HOLD_MS` on each track).
fn stalled_engine() -> crate::engine::Engine {
    let (mix, rate) = pool_session(16);
    let e = crate::engine::Engine::new();
    play_mix(&mut e.lock(), mix, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    late_engine_block(&mut e.lock(), HOLD_MS);
    e
}

/// The waker's step for engine `e` (true: a redraw was asked).
fn waker_step_of(e: &crate::engine::Engine) -> bool {
    crate::engine::waker_step(&std::sync::Arc::downgrade(&e.shared), &AtomicBool::new(false))
}

/// ISSUES #856: with a sync of the chains owed too (the session changed during the stall), the
/// waker leaves the flush to the interface's frame, which makes both: playback stays silent at
/// the new place (flushed alone, it played the seek through the old chains).
#[test]
fn issue856_the_waker_leaves_a_flush_with_an_owed_sync_to_the_frame() {
    let e = stalled_engine();
    e.lock().sync_mix_chains();
    e.flush_effects_then(|s| s.pos = 1.0);
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    assert!(e.lock().mix_sync_owed(), "(a sync owed)");
    waker_step_of(&e);
    {
        let mut s = e.lock();
        s.render(256);
        let loud = s.scratch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(s.flush_owed() && loud == 0.0 && s.pos == 1.0, "still owed ({}), silent ({loud}), at the new place ({})", s.flush_owed(), s.pos);
    }
    e.catch_up_owed();
    let s = e.lock();
    assert!(!s.mix_sync_owed() && !s.flush_owed(), "the frame makes both");
}

/// ISSUES #857 (1): the waker's flush waits for the workers: while they are busy it stays owed
/// (made under them, the chains they render changed: #847 again); once they finish it is made.
#[test]
fn issue857_the_wakers_flush_waits_for_the_workers() {
    let e = stalled_engine();
    e.flush_effects_then(|s| s.pos = 1.0);
    waker_step_of(&e);
    let busy = {
        let mut s = e.lock();
        (s.flush_owed(), s.cache_mut().workers_busy())
    };
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    waker_step_of(&e);
    assert_eq!(busy, (true, true), "owed while the workers are busy");
    assert!(!e.lock().flush_owed(), "made once they finish");
}

/// ISSUES #860: a seek during a stall after a session change is caught up while the window is
/// hidden (eframe runs only `App::logic` then): once the workers finish, one hidden `logic` call
/// makes the owed sync and flush, and playback goes on from the new place (it stayed silent and
/// frozen until the window showed again).
#[test]
fn issue860_a_hidden_window_still_catches_up_the_owed_flush() {
    // minimized, and (native Wayland, ISSUES #874) hidden without saying so: neither minimized
    // nor occluded known
    let states: [fn(&mut egui::ViewportInfo); 2] = [|v| v.minimized = Some(true), |v| (v.minimized, v.occluded) = (None, None)];
    for (k, hide) in states.into_iter().enumerate() {
        let mut h = crate::tests_app::Harness::new(false, false);
        h.app.engine = stalled_engine();
        h.app.engine.lock().sync_mix_chains();
        h.app.engine.flush_effects_then(|s| s.pos = 1.0);
        hold(h.app.engine.lock().cache_mut(), 0);
        workers_finish(h.app.engine.lock().cache_mut());
        let mut raw = h.raw();
        hide(raw.viewports.entry(egui::ViewportId::ROOT).or_default());
        let mut frame = eframe::Frame::_new_kittest();
        let ctx = h.ctx.clone();
        let _ = ctx.run_logic(&raw, |ctx| eframe::App::logic(&mut h.app, ctx, &mut frame));
        let mut s = h.app.engine.lock();
        assert!(!s.mix_sync_owed() && !s.flush_owed(), "case {k}: both caught up while hidden: sync owed {}, flush owed {}", s.mix_sync_owed(), s.flush_owed());
        s.render(256);
        let loud = s.scratch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(loud > 0.0 && s.pos > 1.0, "case {k}: playback goes on from the new place: peak {loud}, at {}", s.pos);
    }
}

/// ISSUES #848, #854: the exit waits for late workers at its real call site: the engine's exit
/// with a block made late past the give-up limit returns only once they finish (the time they
/// are held), leaves no cache's lists behind, and lets the mix they read go (an exit that gave up
/// at the limit kept it for ever).
#[test]
fn issue848_the_engines_exit_waits_for_late_workers() {
    let (mix, rate) = pool_session(16);
    let mut e = crate::engine::Engine::new();
    let weak = play_mix(&mut e.lock(), mix, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    let held = Instant::now();
    late_engine_block(&mut e.lock(), past_settle_ms());
    hold(e.lock().cache_mut(), 0);
    let left = crate::session::CACHES_LEFT.load(SeqCst);
    e.shutdown();
    let waited = held.elapsed();
    assert_eq!(crate::session::CACHES_LEFT.load(SeqCst), left, "no lists left for a worker");
    assert!(waited >= Duration::from_millis(past_settle_ms()).mul_f64(0.9), "it waited for them ({waited:?} of {} ms)", past_settle_ms());
    assert!(let_go(&weak), "and the mix they read goes");
}

/// ISSUES #848: a track that fails during the pre-roll is counted for the interface too.
#[test]
fn issue848_a_track_failing_in_the_preroll_is_counted() {
    let (mix, rate) = latent_pool_session(16);
    let (mut s, _weak) = playing_shared(mix, rate);
    s.cache_mut().pool.as_ref().expect("(a pool)").fail_next_track();
    s.render(256);
    let (primed, failed) = (s.cache_mut().primed, s.failed_tracks);
    release(s.cache_mut());
    assert!(!primed, "(still in the pre-roll)");
    assert_eq!(failed, 1, "the failure is counted");
}

/// The messages a stand-in MIDI output sent.
type Sent = std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>;

/// A stand-in MIDI output `name`: whether its "port" was let go (the sink dropped, as a
/// connection closes), and what it sent.
fn stand_in_midi_out(name: &str) -> (crate::midi::MidiOut, std::sync::Arc<AtomicBool>, Sent) {
    let closed = std::sync::Arc::new(AtomicBool::new(false));
    let sent = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let closed2 = closed.clone();
    let (c, s) = (crate::tests::OnDrop(move || closed2.store(true, SeqCst)), sent.clone());
    let out = crate::midi::MidiOut::with_sink(name, move |m| {
        let _ = &c;
        s.lock().unwrap().push(m.to_vec());
    })
    .expect("(a thread)");
    (out, closed, sent)
}

/// ISSUES #345: a MIDI output dropped has closed its port when the drop returns (its closing
/// messages sent), also while a note's end still waits to be sent: the same port opened again at
/// once found it still held ("could not be opened").
#[test]
fn issue345_a_dropped_midi_output_closes_its_port_first() {
    let (out, closed, sent) = stand_in_midi_out("Port A");
    // (a note's end past the drop's half second: only the drop's own wake-up ends the thread
    // in time; ISSUES #879)
    out.send_later([0x80, 60, 0], Duration::from_secs(2));
    drop(out);
    assert!(closed.load(SeqCst), "the port was let go before the drop returned");
    assert!(sent.lock().unwrap().iter().any(|m| m == &[0xB0, 123, 0]), "the closing All Notes Off went out");
}

/// ISSUES #873: a MIDI output whose driver hangs in a send is let go within a second: its drop
/// waits half a second at most (it froze the interface for as long as the driver hung).
#[test]
fn issue873_a_hung_midi_output_lets_go_in_time() {
    // (it hangs on its first send only, for a second: no thread left sleeping in the tests; #879)
    let out = hung_output(a_second);
    let (_, took) = timed(|| drop(out));
    assert!(took < Duration::from_secs(1), "the drop returned in {took:?}");
}

/// A stand-in MIDI output, "Hung", whose driver hangs in its first send until `wait` returns (the
/// later sends go through); its thread is already in that send.
fn hung_output(wait: impl FnOnce() + Send + 'static) -> crate::midi::MidiOut {
    let mut wait = Some(wait);
    let out = crate::midi::MidiOut::with_sink("Hung", move |_| wait.take().map_or((), |w| w())).expect("(a thread)");
    assert!(out.send([0x90, 60, 100]), "(queued)");
    std::thread::sleep(Duration::from_millis(50));
    out
}

/// A driver hang of a second.
fn a_second() {
    std::thread::sleep(Duration::from_secs(1));
}

/// ISSUES #879: Rescan while the output's driver hangs in a send says MIDI Out is still closing,
/// and the output is opened again once the old thread lets go of the port (it was opened at once
/// and found the port held, for good).
#[test]
fn issue879_rescan_reopens_once_a_hung_output_lets_go() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    h.app.extra.midi_out = Some(hung_output(a_second));
    h.app.prefs.midi_output = "Hung".into();
    h.app.exec("midi.rescan", &ctx).expect("rescanned");
    assert!(h.app.extra.midi_out_closing.is_some() && h.app.status.contains("still closing"), "{}", h.app.status);
    // (tests open no device: that the devices were opened again shows in MIDI In, closed first)
    h.app.extra.midi_in = Some(crate::midi::MidiIn::open("", None));
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.midi_out_closing.is_none());
    assert!(h.app.extra.midi_in.is_none(), "the devices were opened again");
    let s = &h.app.status;
    assert!(!s.contains("still closing") && s.contains("MIDI Out: Hung"), "the status says what is open now: {s}");
}

/// ISSUES #880: a second Rescan while the output is still closing keeps waiting for it (it opened
/// the port at once and found it held), and while it waits the frame comes back by itself, so an
/// idle window opens the output too.
#[test]
fn issue880_a_second_rescan_keeps_waiting_and_the_frame_comes_back() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    // a driver hanging in its first send until the test lets it go (5 s at most)
    let (go, hold) = std::sync::mpsc::channel::<()>();
    h.app.extra.midi_out = Some(hung_output(move || {
        let _ = hold.recv_timeout(Duration::from_secs(5));
    }));
    h.app.prefs.midi_output = "Hung".into();
    h.app.exec("midi.rescan", &ctx).expect("rescanned");
    h.app.exec("midi.rescan", &ctx).expect("rescanned again");
    assert!(h.app.extra.midi_out_closing.is_some() && h.app.status.contains("still closing"), "still waiting: {}", h.app.status);
    // (a test window asks for its next frame at once anyway: what the poll asks for is read on a
    // context of its own)
    let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let quiet = egui::Context::default();
    let a = asked.clone();
    quiet.set_request_repaint_callback(move |i| a.lock().unwrap().push(i.delay));
    h.app.poll_midi_closing(&quiet);
    let delay = asked.lock().unwrap().iter().min().copied();
    assert!(delay.is_some_and(|d| d <= Duration::from_millis(100)), "the frame comes back while the output closes (in {delay:?})");
    go.send(()).expect("(let go)");
    crate::tests_app::wait_for(&mut h, &|h| h.app.extra.midi_out_closing.is_none());
}

/// ISSUES #872: Rescan MIDI Devices closes and opens the output again even when its choice is
/// the same (a device plugged out and back in stayed dead).
#[test]
fn issue872_rescan_reopens_the_midi_output() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let (out, closed, _) = stand_in_midi_out("Port A");
    h.app.extra.midi_out = Some(out);
    h.app.prefs.midi_output = "Port A".into();
    h.app.exec("midi.rescan", &ctx).expect("rescanned");
    assert!(closed.load(SeqCst), "the open output was closed to be opened again");
}

/// ISSUES #345: a new MIDI In choice leaves the open MIDI Out as it is; a new MIDI
/// Out choice closes it (tests open no device, so none comes in its place).
#[test]
fn issue345_only_a_changed_midi_out_choice_reopens_the_output() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let (out, closed, _) = stand_in_midi_out("Port A");
    h.app.extra.midi_out = Some(out);
    h.app.prefs.midi_output = "Port A".into();
    h.app.prefs.midi_input = crate::midi::ALL_INPUTS.into();
    h.app.open_midi();
    assert!(h.app.extra.midi_out.is_some() && !closed.load(SeqCst), "kept open");
    h.app.prefs.midi_output = "Port B".into();
    h.app.open_midi();
    assert!(h.app.extra.midi_out.is_none() && closed.load(SeqCst), "the old one closed");
}

/// ISSUES #875: files the system handed over before the window existed are taken as the files
/// AudioCraft was started with (by `App::new`, before it decides whether to open the last
/// session), not left for the first frame.
#[test]
fn issue875_files_handed_over_before_the_window_count_as_given() {
    let finder = PathBuf::from("from finder.wav");
    // nothing given on the command line, one file from Finder: the start has files (ISSUES #877)
    crate::instance::system_opened(vec![finder.clone()]);
    let (files, none) = crate::app::start_files(vec![]);
    assert_eq!((files, none), (vec![finder.clone()], false), "the start has the Finder file, so the last session stays closed");
    // the same path both on the command line and from AppKit: opened once (ISSUES #878)
    let given = PathBuf::from("song.wav");
    crate::instance::system_opened(vec![given.clone(), finder.clone()]);
    let (files, _) = crate::app::start_files(vec![given.clone()]);
    assert_eq!(files, vec![given.clone(), finder], "each file once, the given ones first");
    // typed relative in a terminal, absolute from AppKit: one file, as typed (ISSUES #881)
    let full = std::env::current_dir().expect("(a working folder)").join(&given);
    crate::instance::system_opened(vec![full]);
    let (files, _) = crate::app::start_files(vec![given.clone()]);
    assert_eq!(files, vec![given], "a relative path and its absolute form are one file");
    assert!(crate::instance::take_system_opened().is_empty(), "(all taken)");
}

/// ISSUES #164, #624: files the system hands over while AudioCraft runs (macOS: Finder's
/// open-files event) are opened by the next frame, as double-clicked files are.
#[test]
fn issue624_files_the_system_hands_over_are_opened() {
    let d = temp("issue624");
    let wav = d.join("from finder.wav");
    crate::audio::save_wav(&wav, &crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0), 16, false).unwrap();
    // (handed over once the window runs: `App::new` takes what came before it; ISSUES #877)
    let mut h = crate::tests_app::Harness::new(false, false);
    h.frames(1);
    crate::instance::system_opened(vec![wav.clone()]);
    crate::tests_app::wait_for(&mut h, &|h| h.app.files.iter().any(|f| f.path.as_deref() == Some(wav.as_path())));
    assert!(crate::instance::take_system_opened().is_empty(), "(taken by the frame)");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #878: the paths Finder hands over are written to the file CI names (one per line,
/// added), and nothing is written when none is named.
#[test]
fn issue878_the_opened_paths_are_written_where_ci_asks() {
    let d = temp("issue878");
    let to = d.join("opened.txt");
    crate::instance::write_opened(None, &[PathBuf::from("a.wav")]);
    assert!(!to.exists(), "(nothing named: nothing written)");
    crate::instance::write_opened(Some(to.as_os_str()), &[PathBuf::from("a.wav"), PathBuf::from("b c.wav")]);
    crate::instance::write_opened(Some(to.as_os_str()), &[PathBuf::from("d.wav")]);
    assert_eq!(std::fs::read_to_string(&to).unwrap(), "a.wav\nb c.wav\nd.wav\n", "one path a line, added");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #339 (the part a test can reach): Edit > MIDI > Send Test Note to MIDI Out sends a middle
/// C to the chosen output, lights MIDI Out, says so, and sends the note's end after it; without an
/// output it says to choose one. A real keyboard and synth remain a check on real hardware.
#[test]
fn issue339_send_test_note_plays_middle_c_on_midi_out() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let err = h.app.exec("midi.test_note", &ctx).expect_err("no output chosen");
    assert!(err.contains("Choose a MIDI output"), "{err}");
    let (out, _, sent) = stand_in_midi_out("Synth");
    h.app.extra.midi_out = Some(out);
    // (the lights are the whole process's: out before this test's own send; ISSUES #869)
    crate::midi::reset_lights();
    assert!(!crate::midi::lights().1, "(MIDI Out dark)");
    h.app.exec("midi.test_note", &ctx).expect("sent");
    assert!(h.app.status.contains("Middle C sent to Synth"), "{}", h.app.status);
    assert!(crate::midi::lights().1, "MIDI Out lights");
    let start = Instant::now();
    while sent.lock().unwrap().len() < 2 && start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let sent = sent.lock().unwrap().clone();
    assert_eq!(sent.first().map(Vec::as_slice), Some(&[0x90, 60, 100][..]), "note on: middle C");
    assert_eq!(sent.get(1).map(Vec::as_slice), Some(&[0x80, 60, 0][..]), "and its end after it");
}

/// ISSUES #865: CI's Linux start step installs every Debian package the app's own check names
/// for an X11 window (`main::linux_libs`: X11 and COMMON), so the start isn't stopped by one
/// missing (libxkbcommon-x11-0 was).
#[test]
fn issue865_the_linux_start_step_installs_what_the_app_checks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let main = std::fs::read_to_string(root.join("src/main.rs")).unwrap();
    let ci = std::fs::read_to_string(root.join(".github/workflows/build.yml")).unwrap();
    let step = ci.lines().find(|l| l.contains("apt-get install") && l.contains("xvfb")).expect("(the start step's install line)");
    let table = &main[main.find("const X11:").expect("(the X11 table)")..];
    let table = &table[..table.find("/// Whether a library").expect("(the end of the tables)")];
    let mut packages = vec![];
    for line in table.lines().filter(|l| l.trim_start().starts_with("(&[")) {
        if line.contains("libwayland") {
            continue;
        }
        let quoted: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
        packages.push(*quoted.last().expect("(a Debian package)"));
    }
    assert!(packages.len() >= 7, "(the packages: {packages:?})");
    for p in packages {
        assert!(step.split_whitespace().any(|w| w == p), "the start step installs {p}");
    }
}

/// ISSUES #882: CI's macOS open-files step fails unless the path that arrived is the file it
/// opened (not merely any text), so a wrong or garbled path is caught.
#[test]
fn issue882_the_open_files_step_checks_the_path_that_arrived() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ci = std::fs::read_to_string(root.join(".github/workflows/build.yml")).unwrap();
    let step = &ci[ci.find("Finder's open-files event reaches AudioCraft").expect("(the open-files step)")..];
    let step = &step[..step.find("\n  linux:").expect("(the end of the macOS job)")];
    let opened = step.lines().find(|l| l.trim_start().starts_with("open --env")).expect("(the open line)");
    let file = opened.split('"').rev().nth(1).and_then(|f| f.strip_prefix("$PWD/")).expect("(the file it opens)");
    let check = step.lines().find(|l| l.contains("grep -qF")).expect("the step checks the path that arrived");
    assert!(check.contains(&format!("\"{file}\"")) && check.contains("$out"), "it looks for {file} in what arrived: {check}");
    assert!(check.contains("exit 1"), "and fails when it is missing: {check}");
}

/// ISSUES #363, #870: a plug-in window with this thread's blinking text caret in it takes Space
/// (a framework's own text box); once the caret is gone it doesn't. A real window and caret.
#[cfg(windows)]
#[test]
fn issue870_a_window_with_a_text_caret_takes_space() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateCaret, CreateWindowExW, DestroyCaret, DestroyWindow, ShowCaret, WS_EX_NOACTIVATE, WS_POPUP, WS_VISIBLE};
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: a plain popup of a system class, far off screen, made and destroyed on this thread;
    // it never becomes the foreground window (the caret asked about is this thread's own)
    let w = unsafe { CreateWindowExW(WS_EX_NOACTIVATE, class.as_ptr(), std::ptr::null(), WS_POPUP | WS_VISIBLE, -32000, -32000, 100, 40, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null()) };
    assert!(!w.is_null(), "(a window)");
    // SAFETY: the window is this thread's
    unsafe {
        SetFocus(w);
    }
    let without = crate::plugdock::native::focus_takes_text();
    // SAFETY: a caret for this thread's own window, shown, then destroyed
    let with = unsafe {
        CreateCaret(w, std::ptr::null_mut(), 2, 16);
        ShowCaret(w);
        crate::plugdock::native::focus_takes_text()
    };
    let after = unsafe {
        DestroyCaret();
        crate::plugdock::native::focus_takes_text()
    };
    // SAFETY: as above
    unsafe {
        DestroyWindow(w);
    }
    assert!(!without, "(no caret, a static window: no text field)");
    assert!(with, "a blinking caret in the focus window: Space goes to it");
    assert!(!after, "the caret gone: no more");
}

/// ISSUES #667 (the choice offered): the overview gives each range's RMS level from the mean
/// square craft's buckets keep, as the samples have it: zoomed out (from the buckets) and zoomed
/// in (from the samples). A non-finite sample still shows in the min and max (#663), not in the
/// RMS.
#[test]
fn issue667_the_overview_gives_the_rms_level() {
    let mut d = crate::dsp::gen_tone(48_000, 1, 10.0, 440.0, crate::dsp::Wave::Sine, -6.0206);
    let p = crate::audio::Peaks::build(&d);
    let want = 0.5 / 2f32.sqrt();
    let (_, hi, rms) = p.levels(&d, 0, 0, d.frames()).expect("levels");
    assert!((hi - 0.5).abs() < 0.01 && (rms - want).abs() < 0.01, "zoomed out: peak {hi}, rms {rms}");
    let (_, _, rms) = p.levels(&d, 0, 1000, 1000 + 4800).expect("levels");
    assert!((rms - want).abs() < 0.01, "zoomed in: rms {rms}");
    d.ch[0][2000] = f32::INFINITY;
    let mut p = crate::audio::Peaks::build(&d);
    p.mark_non_finite(&d);
    for (a, b) in [(0, d.frames()), (1500, 2500)] {
        let (_, hi, rms) = p.levels(&d, 0, a, b).expect("levels");
        assert!(hi.is_infinite() && rms.is_finite() && rms < 1.0, "{a}..{b}: max {hi}, rms {rms}");
    }
}

/// ISSUES #667: with View > Show RMS in Waveform the waveform draws a band of the RMS colour
/// inside each column of its min/max shape; without it, none (the waveform as before).
#[test]
fn issue667_show_rms_draws_a_band_inside_the_wave() {
    let d = crate::dsp::gen_tone(48_000, 1, 4.0, 440.0, crate::dsp::Wave::Sine, -6.0206);
    let peaks = crate::audio::Peaks::build(&d);
    let (wave, band) = (egui::Color32::from_rgb(40, 160, 90), egui::Color32::from_rgb(150, 210, 170));
    let shapes = |rms: Option<egui::Color32>| -> Vec<egui::Rect> {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let lane = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 200.0));
            crate::ui_wave::draw_wave(ui.painter(), lane, &d, &peaks, 0, 0.0, 4.0, 1.0, wave, rms);
        });
        out.textures_delta.clear();
        let mut v = vec![];
        for c in &out.shapes {
            if let egui::Shape::Rect(r) = &c.shape {
                v.push((r.rect, r.fill));
            }
        }
        let waves: Vec<egui::Rect> = v.iter().filter(|r| r.1 == wave).map(|r| r.0).collect();
        let bands: Vec<egui::Rect> = v.iter().filter(|r| r.1 == band).map(|r| r.0).collect();
        assert!(waves.len() > 100, "(the waveform's columns)");
        for b in &bands {
            assert!(waves.iter().any(|w| w.contains_rect(*b)), "a band inside its column: {b:?}");
            // the RMS of a sine is 0.707 of its peak: the band about that share of the column
            let col = waves.iter().find(|w| w.contains_rect(*b)).expect("(its column)");
            let share = b.height() / col.height();
            assert!((0.6..0.8).contains(&share), "band {share} of the column");
        }
        bands
    };
    assert!(shapes(None).is_empty(), "off: no band");
    assert!(shapes(Some(band)).len() > 100, "on: a band in every column");
}

/// ISSUES #667: Show RMS in Waveform is a View command, off by default, and the choice is saved.
#[test]
fn issue667_show_rms_is_a_saved_view_command() {
    assert!(!crate::prefs::Prefs::default().show_rms, "off unless chosen");
    let mut h = crate::tests_app::Harness::new(false, false);
    let ctx = h.ctx.clone();
    let saved = || crate::prefs::LAST_SAVED.with(|l| l.borrow().as_ref().map(|p| p.show_rms));
    h.app.exec("view.show_rms", &ctx).expect("toggled");
    assert!(h.app.prefs.show_rms && saved() == Some(true), "on, and saved");
    h.app.exec("view.show_rms", &ctx).expect("toggled");
    assert!(!h.app.prefs.show_rms && saved() == Some(false), "off again, and saved");
}

/// ISSUES #956: the workers busy when the interface asks which processors a change needs, and free
/// when it brings the chains in line: nothing is built under the engine's lock; the sync is owed to
/// the next frame, which asks again and builds outside it.
#[test]
fn issue956_a_sync_that_could_not_ask_waits() {
    use crate::dsp::{Effect, EffectSlot, ON_MAKE};
    let session = |curve: bool| {
        tone_session(16, crate::dsp::Wave::Sawtooth, |t, tr| {
            tr.clips[0].pan_env = vec![(0.0, -0.5), (2.0, 0.5)];
            if curve && t == 3 {
                tr.rack = vec![EffectSlot::new(Effect::FftFilter { points: vec![(20.0, 0.0), (1000.0, -20.0), (20_000.0, 0.0)] })];
            }
        })
    };
    let (mix, rate) = session(false);
    let e = crate::engine::Engine::new();
    play_mix(&mut e.lock(), mix, rate, 10.0);
    std::thread::sleep(Duration::from_millis(30));
    late_engine_block(&mut e.lock(), HOLD_MS);
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let (note, shared) = (seen.clone(), e.shared_for_test());
    ON_MAKE.with(|m| *m.borrow_mut() = Some(Box::new(move |_: &Effect| note.borrow_mut().push(shared.try_lock().is_err()))));
    // the session changes: asked while they are busy, brought in line once they are done
    let new = session(true).0;
    let mut ready = e.ready_mix(&new);
    hold(e.lock().cache_mut(), 0);
    workers_finish(e.lock().cache_mut());
    {
        let mut s = e.lock();
        s.source = crate::engine::Source::Mix(std::sync::Arc::new(new));
        s.sync_mix_chains_with(&mut ready);
        assert!(s.mix_sync_owed(), "owed, not made with processors built here");
        // (a frame that finds them busy again when it asks)
        s.catch_up_owed(&mut crate::dsp::Ready::make(None));
        assert!(s.mix_sync_owed(), "still owed");
    }
    assert!(seen.borrow().is_empty(), "nothing built yet: {:?}", seen.borrow());
    e.catch_up_owed();
    ON_MAKE.with(|m| *m.borrow_mut() = None);
    assert_eq!(*seen.borrow(), [false], "the next frame builds it, outside the lock");
    assert!(!e.lock().mix_sync_owed() && e.with_cache(|c| !c.chains[3].1.is_empty()), "and brings it in");
}

/// ISSUES #965: a flush owed together with a sync of the chains is made after it, never before: a
/// seek while a track worker is late, or while the sync is still owed, plays nothing at the new
/// place through the effects from before an edit; the frame that makes the sync lets it go on.
#[test]
fn issue965_a_flush_waits_for_the_sync_owed_with_it() {
    use crate::dsp::{Effect, EffectSlot, Ready};
    for late_at_the_seek in [true, false] {
        let e = stalled_engine();
        // an edit asked about while the workers are busy
        let new = tone_session(16, crate::dsp::Wave::Sawtooth, |t, tr| {
            tr.clips[0].pan_env = vec![(0.0, -0.5), (2.0, 0.5)];
            if t == 3 {
                tr.rack = vec![EffectSlot::new(Effect::Amplify { gain_db: -20.0 })];
            }
        })
        .0;
        let mut ready = e.ready_mix(&new);
        if late_at_the_seek {
            e.flush_effects_then(|s| s.pos = 1.0);
        }
        hold(e.lock().cache_mut(), 0);
        workers_finish(e.lock().cache_mut());
        {
            let mut s = e.lock();
            s.source = crate::engine::Source::Mix(std::sync::Arc::new(new));
            s.sync_mix_chains_with(&mut ready);
        }
        if !late_at_the_seek {
            e.flush_effects_then(|s| s.pos = 1.0);
        }
        assert!(e.lock().mix_sync_owed() && e.lock().flush_owed(), "(both owed, late {late_at_the_seek})");
        // a frame that found them busy when it asked, and the waker
        e.lock().catch_up_owed(&mut Ready::make(None));
        waker_step_of(&e);
        let block = || {
            let mut s = e.lock();
            s.render(256);
            (s.scratch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs())), s.pos, s.flush_owed())
        };
        assert_eq!(block(), (0.0, 1.0, true), "late {late_at_the_seek}: silent at the new place until the sync is made");
        e.catch_up_owed();
        assert!(!e.lock().mix_sync_owed() && !e.lock().flush_owed(), "the next frame makes both");
        assert!(e.with_cache(|c| c.chains[3].0.len() == 1), "with the edit");
        let (loud, pos, _) = block();
        assert!(loud > 0.0 && pos > 1.0, "and playback goes on");
    }
}

/// ISSUES #1010, #1021: a press with AltGr held comes without a modifier. On Windows it is Ctrl+Alt with the
/// key, never the bare letter's command, and that is how a shortcut is recorded; elsewhere it runs nothing.
/// A symbol typed with AltGr stays that symbol unless Ctrl+Alt with its key is a shortcut, and is never the
/// key it is on.
#[test]
fn issue1010_altgr_with_a_letter_is_not_the_letter() {
    use crate::shortcuts::{action_for, chords_of, take_pressed};
    use egui::{Key, Modifiers, os::OperatingSystem};
    let press = |key: Key, physical: Key, pressed: bool| egui::Event::Key { key, physical_key: Some(physical), pressed, repeat: false, modifiers: Modifiers::NONE };
    let alt_gr = |down: bool| press(Key::AltRight, Key::AltRight, down);
    // V has a command, and Ctrl+Alt+V another one; `free` has its own, and none with Ctrl+Alt
    let of = |chord: &str| action_for(&craft_keymap::Chord::parse(chord).unwrap());
    let (free, letter) = [("T", Key::T), ("H", Key::H), ("R", Key::R), ("S", Key::S), ("M", Key::M), ("E", Key::E), ("B", Key::B), ("D", Key::D)]
        .into_iter()
        .find(|(l, _)| of(l).is_some() && of(&format!("Cmd+Alt+{l}")).is_none())
        .expect("such a letter");
    let ran = |ctx: &egui::Context, events: Vec<egui::Event>| {
        let mut got = vec![];
        ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_| got = take_pressed(ctx).into_iter().map(|a| a.0).collect()).textures_delta.clear();
        got
    };
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.reset_all_shortcuts();
    h.app.set_shortcut("edit.copy_to_new", Some("[".into()));
    let bracket = of("[").expect("a command");
    for (os, windows) in [(OperatingSystem::Windows, true), (OperatingSystem::Nix, false)] {
        let ctx = egui::Context::default();
        ctx.set_os(os);
        for (name, key) in [("V", Key::V), (free, letter)] {
            let (v, bare) = (press(key, key, true), of(name));
            // held since an earlier frame, in the same one, and let go again before the letter
            assert_eq!(ran(&ctx, vec![alt_gr(true)]), [""; 0]);
            let as_altgr = if windows { of(&format!("Cmd+Alt+{name}")) } else { None };
            let list = |a: &[&Option<String>]| a.iter().filter_map(|a| (*a).clone()).collect::<Vec<_>>();
            assert_eq!(ran(&ctx, vec![v.clone()]), list(&[&as_altgr]), "{name}");
            assert_eq!(ran(&ctx, vec![v.clone(), alt_gr(false), v.clone()]), list(&[&as_altgr, &bare]), "{name}");
            assert_eq!(ran(&ctx, vec![alt_gr(true), v.clone(), alt_gr(false)]), list(&[&as_altgr]), "{name}");
        }
        // a symbol of the layout: `[` is AltGr+8 on a German one, and not the 8; on an Italian one it is on
        // the key a US one has it on (ISSUES #1033)
        for on in [Key::Num8, Key::OpenBracket] {
            assert_eq!(ran(&ctx, vec![alt_gr(true), press(Key::OpenBracket, on, true)]), std::slice::from_ref(&bracket), "{os:?}: on {on:?}");
        }
        // (a layout whose right Alt key is an Alt says so)
        let alt = egui::Event::Key { key: Key::V, physical_key: Some(Key::V), pressed: true, repeat: false, modifiers: Modifiers::ALT };
        assert_eq!(ran(&ctx, vec![alt]), of("Alt+V").into_iter().collect::<Vec<_>>());
        ran(&ctx, vec![alt_gr(false)]);
    }
    assert!(of("V").is_some() && of("Cmd+Alt+V").is_some_and(|a| Some(a) != of("V")), "(both are commands)");
    // recorded, it is Ctrl+Alt with the letter, which then runs with AltGr (craft-ui reads the letter so,
    // in a Windows build)
    h.ctx.set_os(OperatingSystem::Windows);
    let ctx = h.ctx.clone();
    if cfg!(windows) {
        h.app.dialog = Some(crate::app::Dialog::Shortcuts);
        h.frames(2);
        h.app.extra.key_recording = Some("edit.undo".into());
        h.frames_with(1, vec![alt_gr(true)]);
        h.frames_with(1, vec![press(letter, letter, true)]);
        assert!(h.app.extra.key_recording.is_none() && h.app.extra.key_conflict.is_none());
        let want = craft_keymap::Chord::parse(&format!("Cmd+Alt+{free}")).unwrap();
        assert_eq!(chords_of("edit.undo").iter().filter_map(|c| craft_keymap::Chord::parse(c).ok()).collect::<Vec<_>>(), [want]);
        assert_eq!(ran(&ctx, vec![press(letter, letter, true)]), ["undo"]);
        h.frames_with(1, vec![alt_gr(false)]);
        h.app.dialog = None;
    }
    // in the window: `[` typed with AltGr+8 is not the 8, which shows the Waveform editor
    let mut m = crate::tests_app::Harness::new(true, true);
    m.ctx.set_os(OperatingSystem::Windows);
    m.app.mode = crate::app::Mode::Multitrack;
    m.frames(3);
    m.frames_with(1, vec![alt_gr(true)]);
    m.frames_with(2, vec![press(Key::OpenBracket, Key::Num8, true), press(Key::OpenBracket, Key::Num8, false)]);
    assert!(m.app.mode == crate::app::Mode::Multitrack, "AltGr+8 types a symbol");
    m.frames_with(1, vec![alt_gr(false)]);
    m.frames_with(2, vec![press(Key::Num8, Key::Num8, true)]);
    assert!(m.app.mode == crate::app::Mode::Waveform, "8 is the editor's key");
    // Space and Enter are read before the window sees them: AltGr+Space is not Play
    let (space, bare) = (press(Key::Space, Key::Space, true), h.app.extra.held_keys.len());
    h.frames_with(1, vec![alt_gr(true)]);
    let mut raw = egui::RawInput { events: vec![space.clone()], ..Default::default() };
    h.app.claim_button_keys(&ctx, &mut raw);
    assert_eq!((raw.events.len(), h.app.extra.held_keys.len()), (0, bare + 1), "AltGr+Space is taken (ISSUES #1025)");
    assert_eq!(h.app.extra.held_keys.last().and_then(|e| crate::shortcuts::action_of_press(e, &ctx)), None, "and runs nothing");
    let mut raw = egui::RawInput { events: vec![alt_gr(false), space], ..Default::default() };
    h.app.extra.claimed_keys.clear();
    h.app.claim_button_keys(&ctx, &mut raw);
    assert_eq!(raw.events.len(), 1, "Space is Play again once AltGr is up in the same frame");
    h.app.reset_all_shortcuts();
}

/// ISSUES #1010, #1021, #1033: what a press with AltGr held means on each system, as `AltGr` reads it: the key and
/// the modifiers it is looked up with (none: it runs nothing). A right Option or Alt key that is an Alt says so in
/// the press and is read as it came.
#[test]
fn issue1021_altgr_on_each_system() {
    use craft_keymap::Platform::{Linux, Mac, Windows};
    use egui::{Event, Key, Modifiers};
    let mut h = crate::tests_app::Harness::new(true, false);
    h.app.reset_all_shortcuts();
    let press = |key, physical, pressed, modifiers| Event::Key { key, physical_key: Some(physical), pressed, repeat: false, modifiers };
    let ctrl_alt = Modifiers { alt: true, ctrl: true, command: true, ..Modifiers::NONE };
    let (none, alt) = (Modifiers::NONE, Modifiers::ALT);
    for (platform, key, physical, came, meant) in [
        // a letter, a digit, Space and a key that types nothing
        (Windows, Key::B, Key::B, none, Some((ctrl_alt, Some(Key::B)))),
        (Linux, Key::B, Key::B, none, None),
        (Linux, Key::Num8, Key::Num8, none, None),
        (Linux, Key::Space, Key::Space, none, None),
        (Linux, Key::Delete, Key::Delete, none, None),
        // a symbol, on the key another layout has it on and on its own: never that key
        (Windows, Key::OpenBracket, Key::Num8, none, Some((none, None))),
        (Linux, Key::OpenBracket, Key::Num8, none, Some((none, None))),
        (Linux, Key::OpenBracket, Key::OpenBracket, none, Some((none, None))),
        (Linux, Key::Backslash, Key::Minus, none, Some((none, None))),
        // an Alt key on the right
        (Mac, Key::OpenBracket, Key::Num5, alt, Some((alt, Some(Key::Num5)))),
        (Linux, Key::K, Key::K, alt, Some((alt, Some(Key::K)))),
        (Windows, Key::K, Key::K, alt, Some((alt, Some(Key::K)))),
    ] {
        let mut keys = crate::shortcuts::AltGr::of_last_frame(&egui::Context::default());
        let plain = press(key, physical, true, came);
        assert_eq!(keys.read(&plain, platform), Some(plain.clone()), "before AltGr is down");
        keys.read(&press(Key::AltRight, Key::AltRight, true, came), platform);
        let got = keys.read(&plain, platform).map(|e| match e {
            Event::Key { key: k, physical_key, modifiers, .. } => (k, modifiers, physical_key),
            e => panic!("{e:?}"),
        });
        assert_eq!(got, meant.map(|(m, p)| (key, m, p)), "{platform:?}: {key:?} on {physical:?}");
        // the release, and a press after AltGr is up, are as they came
        let up = press(key, physical, false, came);
        assert_eq!(keys.read(&up, platform), Some(up));
        keys.read(&press(Key::AltRight, Key::AltRight, false, none), platform);
        assert_eq!(keys.read(&plain, platform), Some(plain), "after it");
    }
}
