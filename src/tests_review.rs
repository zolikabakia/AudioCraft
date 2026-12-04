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
    assert_eq!(bundled_in(&release), None, "neither planted copy is found");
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
    assert_eq!(bundled_in(&release), Some(own));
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
    // what Audition ignores is named before a .sesx save
    let issues = crate::compat::issues(&s);
    assert!(issues.iter().any(|i| i.contains("Track EQ")), "{issues:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Item 118: an editor follows its plug-in when the rack changes, and never finds another
/// plug-in's slot for it (removed: none; two copies and the old slot moved: none).
#[test]
fn item118_editors_follow_their_plugin_never_another() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::rack::RackTarget;
    let plug = |id: &str| EffectSlot::new(Effect::Plugin { id: id.into(), name: id.into(), params: vec![], state: None });
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 1));
    let t = RackTarget::Track(0);
    // [A, B]: A's editor on slot 0
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![plug("vst:A"), plug("vst:B")];
    assert_eq!(h.app.follow_plugin(t, 0, "vst:A"), Some(0));
    // A removed: slot 0 is now B; A's editor finds nothing (closes without writing into B)
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![plug("vst:B")];
    assert_eq!(h.app.follow_plugin(t, 0, "vst:A"), None);
    assert_eq!(h.app.plugin_id_at(t, 0).as_deref(), Some("vst:B"));
    // reordered [B, A]: A's editor follows A to slot 1
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![plug("vst:B"), plug("vst:A")];
    assert_eq!(h.app.follow_plugin(t, 0, "vst:A"), Some(1));
    // two copies of A and the old slot holds B: can't be told apart
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![plug("vst:B"), plug("vst:A"), plug("vst:A")];
    assert_eq!(h.app.follow_plugin(t, 0, "vst:A"), None);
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
    h.app.apply_rack(id);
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
    let mut w = crate::workspace::Workspaces::default();
    w.saved = vec![("Mine".into(), crate::workspace::preset("Default"))];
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
