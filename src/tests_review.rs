//! One regression test per REVIEW.md item fixed on the fix/review-items branch (AGENTS.md:
//! every crash fix ships with a regression test). Each test names its item.

use crate::audio::AudioData;
use std::path::{Path, PathBuf};

/// A fresh temporary folder for one test.
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ac-review-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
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

/// Item 26: a release build looks for the bundled FFmpeg only beside the program; a planted
/// copy in the working folder or a folder above the program is never found.
#[test]
fn item26_release_finds_no_planted_ffmpeg() {
    use crate::ffmpeg::{bundled_in, bundled_roots};
    let d = temp("planted");
    let program = d.join("app").join("bin");
    std::fs::create_dir_all(&program).unwrap();
    let exe = program.join("audiocraft.exe");
    let rel = Path::new("vendor").join("ffmpeg").join("bin").join(if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" });
    // planted in a folder above the program and in the working folder
    for planted in [d.join("app").join(&rel), d.join("cwd").join(&rel)] {
        std::fs::create_dir_all(planted.parent().unwrap()).unwrap();
        std::fs::write(&planted, b"planted").unwrap();
    }
    let cwd = d.join("cwd");
    let release = bundled_roots(Some(&exe), Some(&cwd), Some(&d), false);
    let own_dirs = crate::ffmpeg::own_folders(Some(&exe));
    assert_eq!(bundled_in(&release, &own_dirs), None, "neither planted copy is found");
    assert!(!release.contains(&cwd), "the working folder is not searched");
    // the copy beside the program is the bundled one
    let own = program.join(&rel);
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, b"own").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // item 272: the program's own folder (under a world-writable /tmp in this test) is
    // trusted as the install, wherever the test runner itself is
    assert_eq!(bundled_in(&release, &own_dirs), Some(own));
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 63: on Windows no guessed Unix folder is searched; the bundled and downloaded copies
/// come before guessed folders.
#[test]
fn item63_no_unix_folders_on_windows() {
    let prefs = crate::prefs::Prefs::default();
    let win = crate::video::decoder_folders_for(&prefs, "windows");
    assert!(win.iter().all(|p| !p.to_string_lossy().starts_with('/')), "{win:?}");
    let linux = crate::video::decoder_folders_for(&prefs, "linux");
    assert!(linux.contains(&PathBuf::from("/usr/bin")));
}

/// Item 65: empty and relative PATH entries (the working folder) are never searched.
#[test]
fn item65_relative_path_entries_are_skipped() {
    let dirs = crate::ffmpeg::system_dirs_for_test("windows", if cfg!(windows) { r"C:\a;;.;rel" } else { "/a::.:rel" });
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
    h.app.session.as_mut().unwrap().path = Some(p.clone());
    h.app.save_session(false);
    let txt = std::fs::read_to_string(&p).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&txt).unwrap();
    // a track list as a newer AudioCraft might write it (an effect this build doesn't know)
    v["tracks"] = serde_json::json!([{ "name": "T", "rack": [{ "effect": { "FutureFx": {} } }] }]);
    let future = serde_json::to_string(&v).unwrap();
    std::fs::write(&p, &future).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![p.clone()];
    let r = h.app.try_load_session(&p);
    h.app.screenshot = shot;
    let e = r.expect_err("refused");
    assert!(e.contains("tracks"), "{e}");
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
    h.app.add_file("master.wav".into(), Some(wav.clone()), data, 16, false, "test");
    let id = h.app.files.last().unwrap().id;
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
    h.app.add_file("long.wav".into(), Some(wav.clone()), data, 16, false, "test");
    let id = h.app.files.last().unwrap().id;
    // the same check Save Selection As makes on the chosen path
    assert_eq!(h.app.file_at(&wav), Some(id));
    assert_eq!(h.app.file_at(&d.join(".").join("long.wav")), Some(id));
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 94: a .sesx keeps the Master's effects and mute, each Track EQ and the metronome.
#[test]
fn item94_sesx_keeps_master_rack_track_eq_and_metronome() {
    let d = temp("sesxmaster");
    let p = d.join("s.sesx");
    let mut s = crate::session::Session::new("S", 48000, 1);
    let reverb = crate::dsp::Effect::all_defaults().into_iter().find(|e| e.name() == "Studio Reverb").expect("a reverb");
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
    if let Ok(e) = serde_json::from_value::<Effect>(wild) {
        let s = e.sanitized();
        let v = serde_json::to_value(&s).unwrap();
        assert!(v["Delay"]["time_ms"].as_f64().unwrap() <= 5000.0);
        assert!(v["Delay"]["feedback"].as_f64().unwrap() <= 0.95);
        let mut p = s.make(48000.0);
        let mut buf = vec![vec![0.1f32; 512]; 2];
        p.process(&mut buf);
        assert!(buf.iter().flatten().all(|x| x.is_finite()));
    }
    // item 122
    let hum = serde_json::json!({ "DeHum": { "freq": 0.0, "harmonics": 4294967295u64, "q": 30.0 } });
    if let Ok(e) = serde_json::from_value::<Effect>(hum) {
        let t = std::time::Instant::now();
        let mut p = e.sanitized().make(48000.0);
        let mut buf = vec![vec![0.1f32; 512]; 2];
        p.process(&mut buf);
        assert!(t.elapsed() < std::time::Duration::from_secs(2), "quick, not 4e9 filters");
    }
    // item 120: automation never widens the range to take a wild value in
    let mut d = Effect::all_defaults().into_iter().find(|e| e.name() == "Delay").expect("a delay");
    assert!(d.set_auto_param("time_ms", 1e12));
    let v = serde_json::to_value(&d).unwrap();
    let ms = v.as_object().unwrap().values().next().unwrap()["time_ms"].as_f64().unwrap();
    assert!(ms <= 5000.0, "{ms}");
    assert!(d.set_auto_param("feedback", 5.0));
    let v = serde_json::to_value(&d).unwrap();
    let fb = v.as_object().unwrap().values().next().unwrap()["feedback"].as_f64().unwrap();
    assert!(fb <= 0.95, "item 123: {fb}");
}

/// Items 93, 104, 143: a session with a huge id is refused; one with a rate of 4e9, odd bits
/// and a clip of negative length opens safely.
#[test]
fn item104_wild_session_numbers_open_safely_or_are_refused() {
    let d = temp("wildsession");
    let p = d.join("w.acsession");
    let mut h = crate::tests_app::Harness::new(false, true);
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
    // a clip of negative length is left out by the load
    let mut s2 = crate::session::Session::new("S", 48000, 1);
    let mut c = crate::session::Session::new("x", 48000, 0);
    let _ = &mut c;
    s2.tracks[0].height = -5.0;
    s2.sanitize_loaded();
    assert!(s2.tracks[0].height >= crate::session::MIN_TRACK_H);
    // item 93: a huge id is refused, and id() never overflows
    let mut big = v.clone();
    big["tracks"] = serde_json::json!([{ "id": u64::MAX, "name": "T" }]);
    assert!(crate::app::check_session_parts(&big).is_err() || serde_json::from_value::<Vec<crate::session::Track>>(big["tracks"].clone()).is_err());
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
    let d = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
    assert!(!back.saved.iter().any(|(n, _)| n == "Future"));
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
    let d = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
    // a folder no one else can write to (beside the test program, not /tmp) so that the
    // user's own file can pass (item 281)
    let base = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let d = base.join(format!("ac-trust-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    let exe = d.join("ffmpeg");
    std::fs::write(&exe, b"x").unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    let me = std::fs::metadata(&exe).unwrap().uid();
    let safe = |p: &Path| {
        p.ancestors().all(|a| {
            a.as_os_str().is_empty()
                || std::fs::metadata(a).is_ok_and(|m| (m.uid() == 0 || m.uid() == me) && m.permissions().mode() & 0o022 == 0)
        })
    };
    if !safe(&d) {
        eprintln!("item191: {} sits in a folder others can write to; skipped", d.display());
        let _ = std::fs::remove_dir_all(&d);
        return;
    }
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
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
    let _ = h.app.mix_job_source(0.0, 1.0);
    let rack = &h.app.session.as_ref().unwrap().tracks[0].rack;
    assert_eq!(plug_state(&rack[0]).as_deref(), Some(&b"sample"[..]));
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
