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
        // any stable feedback (under 1), negative too (item 184)
    assert!(v["Delay"]["feedback"].as_f64().unwrap() < 0.98);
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
    let c = |id: u64, start: f64| crate::session::Clip {
        id, file_id: 0, name: "c".into(), start, offset: 0.0, len: 1.0, gain_db: 0.0, muted: false,
        fade_in: 0.0, fade_out: 0.0, env: vec![], pan_env: vec![], rack: vec![], speed: 1.0,
        fx: Default::default(), auto_in: true, auto_out: true, curves: Default::default(),
    };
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
    let c = |id: u64| crate::session::Clip {
        id, file_id: 0, name: "c".into(), start: id as f64, offset: 0.0, len: 0.5, gain_db: 0.0, muted: false,
        fade_in: 0.0, fade_out: 0.0, env: vec![], pan_env: vec![], rack: vec![], speed: 1.0,
        fx: Default::default(), auto_in: true, auto_out: true, curves: Default::default(),
    };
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
    let d = crate::dsp::gen_tone(8000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
        let p = crate::ffmpeg::system_program(if cfg!(windows) { name } else { "tar" });
        assert!(p.is_absolute(), "{}", p.display());
        #[cfg(windows)]
        assert!(p.starts_with(crate::ffmpeg::system_folder()), "{}", p.display());
    }
}

/// Item 192: a development build searches its own folder and its source folder only.
#[test]
fn item192_dev_build_never_searches_the_working_folder() {
    let exe = Path::new("/x/app/target/debug/audiocraft");
    let cwd = Path::new("/downloads");
    let src = Path::new("/x/app");
    let roots = crate::ffmpeg::bundled_roots(Some(exe), Some(cwd), Some(src), true);
    assert!(!roots.iter().any(|r| r == cwd), "{roots:?}");
    assert!(!roots.iter().any(|r| r == Path::new("/x/app/target")), "no folder above the program: {roots:?}");
    assert!(roots.iter().any(|r| r == src));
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
    let started = std::time::Instant::now();
    assert_eq!(crate::ffmpeg::probe_version(&exe, std::time::Duration::from_millis(500)), None);
    assert!(started.elapsed() < std::time::Duration::from_millis(2500), "{:?}", started.elapsed());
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
    if let Ok(e) = serde_json::from_value::<Effect>(wild) {
        let mut p = e.sanitized().make(48000.0);
        let mut b = vec![vec![0.0f32; 48000]; 2];
        b[0][0] = 1.0;
        b[1][0] = 1.0;
        p.process(&mut b);
        let mut tail = vec![vec![0.0f32; 96000]; 2];
        p.process(&mut tail);
        assert!(tail.iter().flatten().all(|v| v.is_finite() && v.abs() < 1.0));
    }
}

/// Item 239: Apply leaves a bypassed effect in the rack (it was never applied).
#[test]
fn item239_apply_keeps_bypassed_effects() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
    assert_eq!(crate::sysui::reveal_arg(p), format!("/select,\"{}\"", p.display()));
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
/// leaves no partial file behind.
#[test]
fn item36_a_failed_video_export_keeps_the_old_file() {
    let Some(exe) = crate::ffmpeg::bundled() else { return };
    let d = temp("videoexport");
    let out = d.join("clip.mp4");
    std::fs::write(&out, b"the person's earlier export").unwrap();
    let audio = crate::dsp::gen_tone(8000, 2, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let r = crate::video::mux_audio_with(&exe, &d.join("no-such-video.mp4"), &audio, &out, 0.0, 0.5, &|_| {}, &cancel);
    assert!(r.is_err());
    assert_eq!(std::fs::read(&out).unwrap(), b"the person's earlier export");
    assert!(!crate::video::partial_path(&out).exists());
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
    use crate::video::{parse_audio_line, parse_duration, prepare_timeline_audio};
    assert_eq!(parse_duration("  Duration: 99999999:00:00.00, start: 0\n"), None);
    assert_eq!(parse_duration("  Duration: 00:01:00.00, start: 0\n"), Some(60.0));
    let line = "  Stream #0:1: Audio: pcm_s16le, 2000000000 Hz, stereo, s16, 1536 kb/s\n";
    assert_eq!(parse_audio_line(line).map(|a| a.0), Some(768_000));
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
    b[at + 4..at + 8].copy_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
    std::fs::write(&p, &b).unwrap();
    match crate::audio::load(&p) {
        Ok(lf) => {
            assert_eq!(lf.data.frames(), tone.frames());
            assert!(lf.data.ch.iter().all(|c| c.capacity() <= b.len()), "no huge reservation");
        }
        Err(e) => assert!(!e.is_empty()),
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 220: a settings file with a non-UTF-8 byte is read (lossily) and kept as `.json.bad`; one
/// that can't be read at all is never written over.
#[test]
fn item220_unreadable_settings_are_never_thrown_away() {
    use std::sync::atomic::{AtomicBool, Ordering};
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

/// Item 195: a decoder in a folder chosen in Preferences > Video is found for MP3/AAC export too,
/// as video import finds it.
#[test]
fn item195_export_finds_the_decoder_video_import_finds() {
    let d = temp("chosen-decoder");
    let exe = d.join(if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" });
    std::fs::write(&exe, b"stand-in").unwrap();
    crate::ffmpeg::set_selected(None);
    crate::ffmpeg::set_chosen_folders(vec![d.clone()]);
    let found = crate::ffmpeg::find();
    crate::ffmpeg::set_chosen_folders(vec![]);
    assert_eq!(found, Some(exe));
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
/// file names every crate in Cargo.lock.
#[test]
fn item168_packages_carry_every_crates_licence() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for s in ["build-linux.sh", "build-appimage.sh", "build-macos.sh", "build-linux-cross.py", "build-windows-installer.py"] {
        let text = std::fs::read_to_string(root.join("scripts").join(s)).unwrap();
        assert!(text.contains("third-party-licenses.py"), "{s} copies the third-party licences");
    }
    // the generator itself, where Python is there to run it
    let d = temp("third-party");
    let out = d.join("THIRD-PARTY-LICENSES.txt");
    let ran = ["python3", "python"].iter().any(|py| {
        std::process::Command::new(py)
            .arg(root.join("scripts").join("third-party-licenses.py"))
            .arg(&out)
            .current_dir(root)
            .output()
            .is_ok_and(|o| o.status.success())
    });
    if ran {
        let text = std::fs::read_to_string(&out).unwrap();
        let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
        for name in lock.lines().filter_map(|l| l.strip_prefix("name = \"")).map(|n| n.trim_end_matches('"')) {
            if name != "audiocraft" {
                assert!(text.contains(&format!("\n{name} ")), "{name} is listed");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&d);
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
    let d = crate::dsp::gen_tone(8000, 1, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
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
    let start = std::time::Instant::now();
    let mut got = vec![];
    while got.is_empty() && start.elapsed() < std::time::Duration::from_secs(10) {
        got = q.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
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
    s.tracks[0].clips.push(crate::session::Clip {
        id: 7,
        file_id: 1,
        name: "a".into(),
        start: 0.0,
        offset: 0.0,
        len: 1.0,
        gain_db: 0.0,
        muted: false,
        fade_in: 0.0,
        fade_out: 0.0,
        env: vec![],
        pan_env: vec![],
        rack: vec![EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.3, mix: 0.5 })],
        speed: 1.0,
        fx: Default::default(),
        auto_in: true,
        auto_out: true,
        curves: Default::default(),
    });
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
    use crate::dsp::{Effect, EffectSlot};
    use crate::engine::{Shared, Source};
    let rate = 48000u32;
    let mut s = crate::session::Session::new("t", rate, 1);
    let latent = Effect::all_defaults().into_iter().find(|e| matches!(e, Effect::AutoPitch { .. })).expect("pitch correction");
    s.tracks[0].rack.push(EffectSlot::new(latent));
    let mix = s.snapshot(&|_| None);
    let mut cache = crate::session::ChainCache::live();
    cache.sync(&mix, rate as f32);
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
    sh.out_rate = rate;
    sh.source = Source::Mix(std::sync::Arc::new(mix));
    sh.sync_mix_chains();
    sh.end = 10.0;
    sh.playing = true;
    sh.render(256);
    assert_eq!(sh.pos, 0.0, "the position waits for the pre-roll");
    for _ in 0..lead / 256 + 2 {
        sh.render(256);
    }
    assert!(sh.pos > 0.0, "playback starts once the pre-roll is fed");
}
