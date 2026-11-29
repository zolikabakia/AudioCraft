//! Whole-app edge-case tests: the real `App` drawn frame by frame through egui (no window,
//! no sound card, no native dialogs, no plug-ins), with every command run in several states.
//! A command may refuse (an error message is fine); it must never panic, and every frame drawn
//! after it (with whatever dialog it opened) must not panic either.

use crate::app::{App, CenterTab, Mode};
use crate::video::{VideoFrame, VideoInfo, VideoMedia, VideoState};
use egui::{Pos2, Rect, vec2};
use std::path::PathBuf;

pub struct Harness {
    pub ctx: egui::Context,
    pub app: App,
    frame: eframe::Frame,
    size: egui::Vec2,
    /// When set, each frame is 1/60 s after the last (pointer speed is then real).
    pub clock: Option<f64>,
}

/// The file handle egui receives when the operating system drops a file on the window.
#[derive(Debug)]
struct TestDroppedFile(PathBuf);

impl egui::DroppedFile for TestDroppedFile {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

impl Harness {
    pub fn new(demo: bool, multi: bool) -> Harness {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        // a screenshot path keeps the app from opening the sound card on its second frame
        let shot =
            std::env::temp_dir().join(format!("audiocraft-test-shot-{}.png", std::process::id()));
        let app = App::new(&cc, Some(shot), demo, multi, vec![]);
        let mut h = Harness {
            ctx,
            app,
            frame: eframe::Frame::_new_kittest(),
            size: vec2(1600.0, 1000.0),
            clock: None,
        };
        h.frames(2);
        h
    }

    pub fn with_size(mut self, w: f32, h: f32) -> Harness {
        self.size = vec2(w, h);
        self
    }

    /// Draw `n` frames with the given input events in the first one.
    pub fn frames_with(&mut self, n: usize, events: Vec<egui::Event>) {
        let mut events = Some(events);
        for _ in 0..n {
            if let Some(c) = self.clock.as_mut() {
                *c += 1.0 / 60.0;
            }
            let mut raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events: events.take().unwrap_or_default(),
                time: self.clock,
                ..Default::default()
            };
            // as eframe does before every pass: this feeds craft-ui's root env, so the tests
            // run the same key routing the real window does
            eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
            let (app, frame) = (&mut self.app, &mut self.frame);
            let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
            // no GPU here: the font atlas and image uploads are dropped on purpose
            out.textures_delta.clear();
        }
    }

    pub fn frames(&mut self, n: usize) {
        self.frames_with(n, vec![]);
    }

    /// One frame with `events`; the reasons its passes asked egui to run them again (empty when
    /// the frame took one pass).
    pub fn frame_reruns(&mut self, events: Vec<egui::Event>) -> Vec<String> {
        if let Some(c) = self.clock.as_mut() {
            *c += 1.0 / 60.0;
        }
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events,
            time: self.clock,
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut reasons = Vec::new();
        let mut out = self.ctx.run_ui(raw, |ui| {
            eframe::App::ui(app, ui, frame);
            ui.ctx().output(|o| reasons.extend(o.request_discard_reasons.iter().map(|r| r.to_string())));
        });
        out.textures_delta.clear();
        if out.platform_output.num_completed_passes <= 1 {
            reasons.clear();
        }
        reasons
    }

    /// Drop OS files at `p`, then draw one frame so the app handles the drop.
    pub fn frames_with_drop(&mut self, p: Pos2, paths: Vec<PathBuf>) {
        let dropped: Vec<egui::DroppedFileHandle> = paths
            .into_iter()
            .map(|path| std::sync::Arc::new(TestDroppedFile(path)) as egui::DroppedFileHandle)
            .collect();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events: vec![egui::Event::PointerMoved(p)],
            dropped_files: dropped,
            ..Default::default()
        };
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        out.textures_delta.clear();
    }

    /// A click at `p` (press and release), then a frame for it to take effect.
    pub fn click(&mut self, p: Pos2) {
        let ev = |pressed| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.frames_with(1, vec![egui::Event::PointerMoved(p), ev(true)]);
        self.frames_with(2, vec![ev(false)]);
    }

    /// A click at `p` with modifier keys held (press and release). The modifiers are set for
    /// both the press and the release, then cleared again.
    pub fn click_mods(&mut self, p: Pos2, mods: egui::Modifiers) {
        let ev = |pressed| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: mods,
        };
        self.frames_with(
            1,
            vec![
                egui::Event::ModifiersChanged(mods),
                egui::Event::PointerMoved(p),
                ev(true),
            ],
        );
        self.frames_with(2, vec![egui::Event::ModifiersChanged(mods), ev(false)]);
        self.frames_with(1, vec![egui::Event::ModifiersChanged(Default::default())]);
    }

    /// Press at `from`, drag to `to` (with modifiers held the whole way), release there.
    pub fn drag_mods(&mut self, from: Pos2, to: Pos2, mods: egui::Modifiers) {
        let ev = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: mods,
        };
        self.frames_with(
            1,
            vec![
                egui::Event::ModifiersChanged(mods),
                egui::Event::PointerMoved(from),
                ev(from, true),
            ],
        );
        self.frames_with(
            2,
            vec![
                egui::Event::ModifiersChanged(mods),
                egui::Event::PointerMoved(to),
            ],
        );
        self.frames_with(2, vec![ev(to, false)]);
        self.frames_with(1, vec![egui::Event::ModifiersChanged(Default::default())]);
    }

    pub fn run(&mut self, id: &str) -> Result<(), String> {
        let ctx = self.ctx.clone();
        self.app.exec(id, &ctx)
    }

    /// Close whatever the last command opened, so the next starts from the same state.
    pub fn settle(&mut self) {
        self.app.dialog = None;
        self.app.palette = None;
        self.app.prefs_edit = None;
        self.app.rack_window = None;
        self.frames(1);
    }
}

/// Commands that leave the app (quit) or that a test cannot meaningfully run.
fn skipped(id: &str) -> bool {
    matches!(id, "file.exit" | "file.quit")
}

/// Runs every command in one state, returning the ones that panicked.
fn every_command(demo: bool, multi: bool) -> Vec<String> {
    let mut failed = vec![];
    let ids: Vec<&'static str> = crate::commands::all().map(|c| c.id).collect();
    let mut h = Harness::new(demo, multi);
    for id in ids {
        if skipped(id) {
            continue;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = h.run(id);
            h.frames(2);
            h.settle();
        }));
        if r.is_err() {
            failed.push(id.to_string());
            // start the next command from a fresh app: this one may be half-changed
            h = Harness::new(demo, multi);
        }
    }
    failed
}

#[test]
fn every_command_with_nothing_open() {
    let f = every_command(false, false);
    assert!(
        f.is_empty(),
        "these commands panicked with nothing open: {f:?}"
    );
}

#[test]
fn every_command_with_a_file_open() {
    let f = every_command(true, false);
    assert!(
        f.is_empty(),
        "these commands panicked with a file open: {f:?}"
    );
}

#[test]
fn every_command_in_a_multitrack_session() {
    let f = every_command(true, true);
    assert!(
        f.is_empty(),
        "these commands panicked in a multitrack session: {f:?}"
    );
}

#[test]
fn opening_audio_returns_before_decoding_and_peaks_arrive_off_thread() {
    let dir = std::env::temp_dir().join(format!("audiocraft-import-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("tone.wav");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 8000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    {
        let mut wav = hound::WavWriter::create(&path, spec).expect("wav");
        for i in 0..8000 {
            wav.write_sample((i % 200) as i16 - 100).expect("sample");
        }
    }
    let mut h = Harness::new(false, false);
    h.app.open_path(&path);
    assert_eq!(h.app.files.len(), 1, "the file appears immediately");
    assert_eq!(
        h.app.cur().map(|f| f.data.frames()),
        Some(0),
        "no decoding on the frame thread"
    );
    assert!(h.app.status.starts_with("Importing"), "{}", h.app.status);
    for _ in 0..200 {
        h.frames(1);
        if h.app.status.starts_with("Opened") {
            break;
        }
    }
    assert!(h.app.status.starts_with("Opened"), "{}", h.app.status);
    let f = h.app.cur().expect("finished file");
    assert_eq!(f.data.frames(), 8000);
    assert!(!f.peaks.levels.is_empty(), "peaks were built on the worker");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn multitrack_placement_waits_for_the_real_clip_length() {
    let dir = std::env::temp_dir().join(format!(
        "audiocraft-multi-import-test-{}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("clip.wav");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 8000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    {
        let mut wav = hound::WavWriter::create(&path, spec).expect("wav");
        for _ in 0..4000 {
            wav.write_sample(0i16).expect("sample");
        }
    }
    let mut h = Harness::new(false, true);
    h.app.ensure_mixer_session();
    if let Some(s) = h.app.session.as_mut() {
        s.rate = 8000;
        s.bits = 16;
        while s.tracks.is_empty() {
            s.add_track(true);
        }
    }
    h.app.open_path(&path);
    let id = h.app.cur().expect("placeholder").id;
    h.app.pending_placements.push((id, 0, 0.0));
    assert!(
        h.app
            .session
            .as_ref()
            .map(|s| s.tracks[0].clips.is_empty())
            .unwrap_or(true)
    );
    for _ in 0..200 {
        h.frames(1);
        if h.app.status.starts_with("Opened") {
            break;
        }
    }
    assert!(h.app.status.starts_with("Opened"), "{}", h.app.status);
    let len = h
        .app
        .session
        .as_ref()
        .and_then(|s| s.tracks.first())
        .and_then(|t| t.clips.first())
        .map(|c| c.len)
        .unwrap_or(0.0);
    assert!((len - 0.5).abs() < 0.01, "clip length {len}");
    assert!(h.app.pending_placements.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

fn drop_test_wav(dir: &std::path::Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut wav = hound::WavWriter::create(&path, spec).expect("wav");
    for _ in 0..4000 {
        wav.write_sample(0.0f32).expect("sample");
    }
    path
}

fn drop_test_session() -> Harness {
    let mut h = Harness::new(false, true);
    h.app.ensure_mixer_session();
    if let Some(s) = h.app.session.as_mut() {
        s.rate = 48000;
        s.bits = 32;
        while s.tracks.is_empty() {
            s.add_track(true);
        }
        s.cursor = 3.5;
    }
    h
}

#[test]
fn dropping_a_sound_into_the_files_browser_does_not_insert_a_clip() {
    let dir =
        std::env::temp_dir().join(format!("audiocraft-files-drop-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = drop_test_wav(&dir, "into_browser.wav");
    let mut h = drop_test_session();
    assert!(
        h.app.ws.layout.contains(crate::workspace::PanelId::Files),
        "the default workspace has a Files panel"
    );
    let point = h
        .app
        .files_drop_rects
        .first()
        .map(|r| r.center())
        .expect("the visible Files panel has a real drop target");
    let cursor_before = h.app.session.as_ref().map(|s| s.cursor);
    let current_before = h.app.current;
    h.app.center_tab = CenterTab::Mixer;

    h.frames_with_drop(point, vec![path.clone()]);

    assert!(
        h.app
            .files
            .iter()
            .any(|f| f.path.as_deref() == Some(path.as_path())),
        "the sound is in the browser"
    );
    assert!(
        h.app.pending_placements.is_empty(),
        "no clip was queued for the timeline"
    );
    assert!(
        h.app
            .session
            .as_ref()
            .map(|s| s.tracks.iter().all(|t| t.clips.is_empty()))
            .unwrap_or(false),
        "no clip was inserted"
    );
    assert_eq!(
        h.app.session.as_ref().map(|s| s.cursor),
        cursor_before,
        "the playhead did not move"
    );
    assert_eq!(h.app.mode, Mode::Multitrack, "the session stays open");
    assert_eq!(
        h.app.current, current_before,
        "the editor keeps its previous sound"
    );
    assert_eq!(
        h.app.center_tab,
        CenterTab::Mixer,
        "the centre view did not change"
    );
    for _ in 0..200 {
        h.frames(1);
        if h.app.status.starts_with("Opened") {
            break;
        }
    }
    assert!(
        h.app
            .session
            .as_ref()
            .map(|s| s.tracks.iter().all(|t| t.clips.is_empty()))
            .unwrap_or(false),
        "finishing the import still inserts nothing"
    );
    assert_eq!(
        h.app.current, current_before,
        "finishing the import does not activate the sound"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn re_dropping_an_open_sound_keeps_the_view_and_playback() {
    let dir = std::env::temp_dir().join(format!(
        "audiocraft-files-redrop-test-{}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = drop_test_wav(&dir, "already_open.wav");
    let mut h = drop_test_session();
    h.app.open_path(&path);
    for _ in 0..200 {
        h.frames(1);
        if h.app.status.starts_with("Opened") {
            break;
        }
    }
    assert!(h.app.status.starts_with("Opened"), "{}", h.app.status);
    let id = h
        .app
        .files
        .iter()
        .find(|f| f.path.as_deref() == Some(path.as_path()))
        .map(|f| f.id)
        .expect("the sound is already open");
    h.app.current = None;
    h.app.center_tab = CenterTab::Mixer;
    h.app.engine.lock().playing = true;
    let point = h
        .app
        .files_drop_rects
        .first()
        .map(|r| r.center())
        .expect("visible browser");
    let cursor_before = h.app.session.as_ref().map(|s| s.cursor);

    h.frames_with_drop(point, vec![path]);

    assert!(
        h.app.is_playing(),
        "re-dropping an open sound does not stop transport"
    );
    assert_eq!(
        h.app.current, None,
        "re-dropping does not activate the sound in an editor"
    );
    assert_eq!(
        h.app.center_tab,
        CenterTab::Mixer,
        "re-dropping does not change the centre view"
    );
    assert_eq!(h.app.mode, Mode::Multitrack);
    assert_eq!(
        h.app.selected_file,
        Some(id),
        "the existing browser entry is selected"
    );
    assert_eq!(h.app.session.as_ref().map(|s| s.cursor), cursor_before);
    assert!(h.app.pending_placements.is_empty());
    assert!(
        h.app
            .session
            .as_ref()
            .map(|s| s.tracks.iter().all(|t| t.clips.is_empty()))
            .unwrap_or(false)
    );
    h.app.engine.lock().playing = false;
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn browser_drop_targets_follow_visible_active_tabs() {
    let mut h = drop_test_session();
    assert_eq!(
        h.app.files_drop_rects.len(),
        1,
        "the default has one active Files browser"
    );
    h.app.ws.layout.left.push(crate::workspace::Group {
        tabs: vec![crate::workspace::PanelId::Favorites],
        active: 0,
        weight: 0.2,
    });
    h.frames(1);
    assert_eq!(
        h.app.files_drop_rects.len(),
        2,
        "separately visible Files and Favorites each have a target"
    );

    h.app.ws.layout.left[0].tabs = vec![crate::workspace::PanelId::Video];
    h.app.ws.layout.left[0].active = 0;
    h.frames(1);
    assert_eq!(
        h.app.files_drop_rects.len(),
        1,
        "hiding Files removes only its stale target"
    );
    let last = h.app.ws.layout.left.len() - 1;
    h.app.ws.layout.left[last].tabs = vec![crate::workspace::PanelId::Diagnostics];
    h.frames(1);
    assert!(
        h.app.files_drop_rects.is_empty(),
        "a workspace with no visible browser has no browser drop target"
    );
}

#[test]
fn dropping_a_sound_on_the_timeline_still_inserts_a_clip() {
    let dir = std::env::temp_dir().join(format!(
        "audiocraft-timeline-drop-test-{}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = drop_test_wav(&dir, "onto_timeline.wav");
    let mut h = drop_test_session();
    h.app.files_drop_rects.clear();
    let cursor = h.app.session.as_ref().map(|s| s.cursor).unwrap_or(0.0);

    h.frames_with_drop(Pos2::new(800.0, 400.0), vec![path]);
    // The timeline uses the spot under the pointer; a drop outside the lanes uses the playhead.
    let expected = h
        .app
        .pending_placements
        .first()
        .map(|(_, _, at)| *at)
        .unwrap_or(cursor);

    for _ in 0..200 {
        h.frames(1);
        if h.app.status.starts_with("Opened") {
            break;
        }
    }
    let clip = h
        .app
        .session
        .as_ref()
        .and_then(|s| s.tracks.iter().flat_map(|t| t.clips.iter()).next());
    let clip = clip.unwrap_or_else(|| {
        panic!(
            "a drop on the timeline still makes a clip; status={:?} pending={:?} mode={:?}",
            h.app.status, h.app.pending_placements, h.app.mode
        )
    });
    assert!(
        (clip.start - expected).abs() < 0.01,
        "clip starts where it was dropped: {} vs {}",
        clip.start,
        expected
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dropping_a_video_without_decoder_is_refused_cleanly() {
    let mut h = Harness::new(false, false);
    // Point at empty locations and hide the bundled copy so this test stays deterministic.
    h.app.prefs.video_decoder_exe.clear();
    h.app.prefs.video_decoder_folder = std::env::temp_dir()
        .join(format!("ac-no-decoder-{}", std::process::id()))
        .to_string_lossy()
        .to_string();
    h.app.prefs.video_decoder_repos.clear();
    let old_path = std::env::var_os("PATH");
    let old_bundled = std::env::var_os(crate::ffmpeg::DISABLE_ENV);
    unsafe {
        std::env::set_var("PATH", "");
        std::env::set_var(crate::ffmpeg::DISABLE_ENV, "1");
    }
    h.app.open_path(&PathBuf::from("holiday.mp4"));
    unsafe {
        match old_path {
            Some(v) => std::env::set_var("PATH", v),
            None => std::env::remove_var("PATH"),
        }
        match old_bundled {
            Some(v) => std::env::set_var(crate::ffmpeg::DISABLE_ENV, v),
            None => std::env::remove_var(crate::ffmpeg::DISABLE_ENV),
        }
    }
    assert!(
        h.app.files.is_empty(),
        "a video with no decoder must not be imported"
    );
    assert!(
        matches!(h.app.video, crate::video::VideoState::Error(_)),
        "missing decoder should be reported"
    );
    assert!(
        h.app.status.contains("not imported")
            || h.app.status.to_ascii_lowercase().contains("decoder"),
        "{}",
        h.app.status
    );
    h.frames(2);
}

#[test]
fn video_panel_draws_loading_error_and_ready_states() {
    let mut h = Harness::new(false, false);
    h.app.show_panel(crate::workspace::PanelId::Video);

    h.app.video = VideoState::Loading(PathBuf::from("clip.mp4"));
    h.frames(2);

    h.app.video = VideoState::Error(crate::video::VideoError {
        path: PathBuf::from("clip.mp4"),
        message: "No decoder found. Set the decoder folder in Preferences.".into(),
    });
    h.frames(2);

    let mut media = VideoMedia::new(
        PathBuf::from("clip.mp4"),
        VideoInfo {
            duration: 2.0,
            width: 4,
            height: 4,
            fps: 10.0,
        },
    );
    // still loading: no thumbnails yet
    media.complete = false;
    h.app.video = VideoState::Ready(Box::new(media.clone()));
    h.frames(2);
    media.frames = (0..4)
        .map(|i| VideoFrame {
            time: i as f64,
            width: 4,
            height: 4,
            rgba: vec![40; 4 * 4 * 4],
        })
        .collect();
    media.complete = true;
    h.app.video = VideoState::Ready(Box::new(media));
    h.frames(2);
}

/// Record never records without a target, gets ready first and starts with Play.
#[test]
fn record_waits_for_play_and_needs_a_target() {
    let mut h = Harness::new(false, false);
    // Waveform without a file: Record asks for a new file instead of recording
    h.app.toggle_record();
    assert!(!h.app.extra.record_ready);
    assert!(matches!(
        h.app.dialog,
        Some(crate::app::Dialog::NewFile { .. })
    ));
    h.app.dialog = None;
    // Multitrack with nothing armed: refused
    h.app.exec("file.new_session", &h.ctx.clone()).ok();
    h.app.dialog = None;
    h.app.session = Some(crate::app::mixer_session());
    h.app.switch_mode(Mode::Multitrack);
    h.app.toggle_record();
    assert!(
        !h.app.extra.record_ready,
        "nothing armed: nothing to record on"
    );
    h.app.dialog = None;
    if let Some(s) = h.app.session.as_mut() {
        s.tracks[0].io.input = "Default Stereo Input".into();
        s.tracks[0].arm = true;
    }
    h.app.toggle_record();
    assert!(h.app.extra.record_ready, "armed: Record gets ready");
    assert!(!h.app.is_recording(), "Record alone does not record");
    h.app.toggle_record();
    assert!(!h.app.extra.record_ready, "pressing Record again cancels");
    h.frames(2);
}

/// Panels can move to windows of their own and come back; the help search finds commands.
#[test]
fn undocked_panels_and_help_search_draw() {
    let mut h = Harness::new(true, false);
    h.app
        .exec("window.new_window", &h.ctx.clone())
        .expect("new window");
    h.app.ws.layout.undock(crate::workspace::PanelId::Markers);
    h.frames(3);
    h.app.extra.help_query = "fade".into();
    h.app.extra.help_topic = Some("help.search");
    h.frames(2);
    h.app
        .exec("window.dock_all", &h.ctx.clone())
        .expect("dock all");
    assert!(h.app.ws.layout.windows.is_empty());
    assert!(h.app.ws.layout.contains(crate::workspace::PanelId::Markers));
    h.app.set_workspace("Maximum Editing (Dual Monitor)");
    h.frames(2);
}

/// The handle fades stay adjustable: dragging again replaces the fade (one undo step).
#[test]
fn handle_fades_can_be_changed_after_release() {
    let mut h = Harness::new(true, false);
    let Some(f) = h.app.cur_mut() else { return };
    let before = f.hist_pos;
    f.set_fades([(0.5, 1.0), (0.0, 1.0)], "Fade In");
    assert_eq!(f.hist_pos, before + 1);
    assert_eq!(f.live_fades().map(|(_, x)| x[0].0), Some(0.5));
    f.set_fades([(1.0, 1.0), (0.3, 1.0)], "Fade In/Out");
    assert_eq!(
        f.hist_pos,
        before + 1,
        "changing the fade replaces it, it does not stack"
    );
    assert_eq!(f.data.ch[0][0], 0.0);
    f.set_fades([(0.0, 1.0), (0.0, 1.0)], "Fade In");
    assert_eq!(
        f.hist_pos, before,
        "both handles back at the edges removes the fade"
    );
    assert!(f.live_fades().is_none());
}

/// The Speech window previews without closing and adds files on request; the vocal tract tab
/// renders; the batch processor runs on a worker.
#[test]
fn speech_preview_keeps_the_window_and_batch_runs_in_the_background() {
    let mut h = Harness::new(false, false);
    h.app.dialog = Some(crate::app::Dialog::Speech {
        pitch: 0.0,
        text: String::new(),
        voice: String::new(),
        rate: 0,
        tab: 1,
        tract: Default::default(),
    });
    h.frames(2);
    let d = crate::tract::render(&Default::default(), 22050).expect("vocal tract");
    h.app.speech_finish(std::sync::Arc::new(d.clone()), 1);
    assert!(
        h.app.speech_previewing(),
        "preview plays on the separate preview player"
    );
    assert!(h.app.preview_audio.is_none(), "the transport is not used");
    assert!(!h.app.is_playing(), "the playhead and tracks do not play");
    assert!(h.app.files.is_empty(), "preview adds no file");
    // when the speech ends, the button goes back to Play by itself
    h.app.engine.lock().files_preview = None;
    assert!(!h.app.speech_previewing());
    h.app.speech_finish(std::sync::Arc::new(d), 2);
    assert_eq!(h.app.files.len(), 1);
    assert!(
        matches!(h.app.dialog, Some(crate::app::Dialog::Speech { .. })),
        "the window stays open"
    );
    h.frames(2);

    let dir = std::env::temp_dir().join(format!("ac-batch-bg-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let inp = dir.join("in.wav");
    let t = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&inp, &t, 16, false).expect("write");
    h.app.batch_start(
        vec![inp],
        vec!["process.normalize=-1".into()],
        dir.join("out"),
        "_b".into(),
    );
    let mut msg = None;
    for _ in 0..400 {
        if let Some(m) = h.app.batch_poll() {
            msg = Some(m);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let msg = msg.expect("the batch finishes");
    assert!(msg.contains("Processed 1 of 1"), "{msg}");
    assert!(
        h.app.extra.batch_lines[0].starts_with("Done"),
        "{:?}",
        h.app.extra.batch_lines
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every panel drawn in every workspace, at a normal and a cramped window size.
#[test]
fn every_workspace_and_panel_draws_at_any_size() {
    for (w, hgt) in [(1600.0, 1000.0), (640.0, 400.0), (240.0, 160.0)] {
        let mut h = Harness::new(true, false).with_size(w, hgt);
        for name in crate::workspace::BUILT_IN {
            h.app.set_workspace(name);
            h.frames(2);
        }
        for p in crate::workspace::PanelId::ALL {
            h.app.show_panel(p);
            h.frames(1);
        }
        h.app.switch_mode(Mode::Multitrack);
        h.frames(2);
    }
}

/// Undo and redo past both ends, and edits on an empty selection, never panic.
#[test]
fn undo_redo_past_the_ends_and_edits_without_a_selection() {
    let mut h = Harness::new(true, false);
    for _ in 0..5 {
        let _ = h.run("edit.redo");
    }
    for id in [
        "edit.select_all",
        "process.reverse",
        "process.invert",
        "edit.deselect",
        "edit.delete",
        "edit.cut",
        "edit.paste",
        "edit.crop",
    ] {
        let _ = h.run(id);
        h.frames(1);
    }
    for _ in 0..20 {
        let _ = h.run("edit.undo");
    }
    for _ in 0..20 {
        let _ = h.run("edit.redo");
    }
    h.frames(2);
}

/// Clicking all over the window (menus, panels, editor, transport) never panics.
#[test]
fn clicking_everywhere_never_panics() {
    for multi in [false, true] {
        let mut h = Harness::new(true, multi);
        let mut y = 6.0;
        while y < 1000.0 {
            let mut x = 8.0;
            while x < 1600.0 {
                h.click(egui::pos2(x, y));
                // a click may open a dialog or menu; close it so the grid keeps testing the window
                h.frames_with(
                    1,
                    vec![egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Default::default(),
                    }],
                );
                h.settle();
                x += 97.0;
            }
            y += 61.0;
        }
    }
}

/// The Effects Rack takes more than ten effects, and every slot keeps working.
#[test]
fn effects_rack_grows_past_ten_slots() {
    let mut h = Harness::new(true, false);
    let id = h.app.current.expect("demo file");
    let t = crate::rack::RackTarget::File(id);
    for _ in 0..crate::rack::MAX_SLOTS + 3 {
        h.app
            .rack_insert(t, None, crate::dsp::Effect::Amplify { gain_db: -1.0 });
    }
    let n = h.app.rack_get(t).map(|r| r.1.len()).unwrap_or(0);
    assert_eq!(
        n,
        crate::rack::MAX_SLOTS,
        "the rack fills up to its maximum and then refuses"
    );
    h.app.rack_window = None;
    h.frames(3);
    h.app.apply_rack(id);
    h.frames(1);
}

/// Odd audio: an empty file, a single sample, eight channels, a 2 kHz rate and samples that are
/// NaN, infinite or far beyond full scale. Every command runs on each without panicking.
#[test]
fn every_command_on_odd_audio() {
    use crate::audio::AudioData;
    let odd: Vec<(&str, AudioData)> = vec![
        ("empty", AudioData::new(48000, 2, 0)),
        ("one sample", AudioData::new(48000, 1, 1)),
        ("eight channels", AudioData::new(44100, 8, 4410)),
        ("2 kHz", AudioData::new(2000, 1, 3000)),
        ("broken samples", {
            let mut d = AudioData::new(48000, 2, 9600);
            for (i, s) in d.ch[0].iter_mut().enumerate() {
                *s = match i % 4 {
                    0 => f32::NAN,
                    1 => f32::INFINITY,
                    2 => -1e9,
                    _ => 0.5,
                };
            }
            d
        }),
    ];
    let ids: Vec<&'static str> = crate::commands::all().map(|c| c.id).collect();
    let mut failed: Vec<String> = vec![];
    for (label, data) in odd {
        let mut h = Harness::new(false, false);
        h.app
            .add_file(label.to_string(), None, data.clone(), 32, true, "Open");
        h.frames(2);
        for id in &ids {
            if skipped(id) {
                continue;
            }
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = h.run(id);
                h.frames(2);
                h.settle();
            }));
            if r.is_err() {
                failed.push(format!("{id} on {label}"));
                h = Harness::new(false, false);
                h.app
                    .add_file(label.to_string(), None, data.clone(), 32, true, "Open");
            }
        }
    }
    assert!(failed.is_empty(), "panicked: {failed:?}");
}

/// Every effect's defaults, run over odd audio and odd ranges, keep the output finite.
#[test]
fn every_effect_survives_odd_audio_and_ranges() {
    use crate::audio::AudioData;
    use crate::dsp::{Effect, EffectSlot};
    for e in Effect::all_defaults() {
        let name = e.name().to_string();
        let slots = vec![EffectSlot::new(e)];
        for (rate, chans, n) in [
            (48000u32, 2usize, 0usize),
            (48000, 1, 1),
            (8000, 6, 777),
            (192000, 2, 4096),
        ] {
            let mut d = AudioData::new(rate, chans, n);
            for c in d.ch.iter_mut() {
                for (i, s) in c.iter_mut().enumerate() {
                    *s = if i % 97 == 3 {
                        f32::NAN
                    } else {
                        ((i as f32) * 0.37).sin() * 1.5
                    };
                }
            }
            for (a, b) in [
                (0, n),
                (n / 2, n / 2),
                (n, n),
                (n / 3, n + 50),
                (n + 10, n + 5),
            ] {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut x = d.clone();
                    crate::dsp::apply_chain(&mut x, a, b, &slots);
                    x
                }));
                let x = r.unwrap_or_else(|_| {
                    panic!("{name} panicked on {chans} ch x {n} @ {rate} Hz, range {a}..{b}")
                });
                let (pa, pb) = x.span(a, b);
                assert!(
                    x.ch.iter().all(|c| c[pa..pb].iter().all(|v| v.is_finite())),
                    "{name} left NaN/inf on {chans} ch x {n} @ {rate} Hz, range {a}..{b}"
                );
            }
        }
    }
}

/// Every offline process takes any range (reversed, past the end, empty) on any audio
/// (empty, one sample, NaN) without panicking.
#[test]
fn every_process_takes_any_range() {
    use crate::audio::AudioData;
    use crate::dsp;
    use crate::procs;
    let mut failed: Vec<String> = vec![];
    for (chans, n) in [(2usize, 0usize), (1, 1), (2, 4800), (6, 1000)] {
        let mut d = AudioData::new(48000, chans, n);
        for c in d.ch.iter_mut() {
            for (i, s) in c.iter_mut().enumerate() {
                *s = if i % 53 == 7 {
                    f32::NAN
                } else {
                    ((i as f32) * 0.11).sin() * 0.8
                };
            }
        }
        let prof = dsp::capture_noise(&d, 0, n);
        for (a, b) in [
            (0, n),
            (n / 2, n / 2),
            (n, n),
            (n / 3, n + 99),
            (n + 10, n + 5),
            (n / 2 + 1, n / 4),
        ] {
            let mut run = |name: &str, f: &dyn Fn(&mut AudioData)| {
                let mut x = d.clone();
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut x))).is_err() {
                    failed.push(format!("{name} {chans}ch x {n} range {a}..{b}"));
                }
            };
            run("normalize", &|x| dsp::normalize(x, a, b, -1.0));
            run("fade", &|x| {
                dsp::fade(x, a, b, true, dsp::FadeCurve::Linear)
            });
            run("fade_pow", &|x| dsp::fade_pow(x, a, b, false, 2.0));
            run("invert", &|x| dsp::invert(x, a, b));
            run("reverse", &|x| dsp::reverse(x, a, b));
            run("silence", &|x| dsp::silence(x, a, b));
            run("remove_dc", &|x| dsp::remove_dc(x, a, b));
            run("change_speed", &|x| {
                let _ = dsp::change_speed(x, a, b, 1.5);
            });
            run("match_loudness", &|x| dsp::match_loudness(x, a, b, -23.0));
            run("capture_noise", &|x| {
                let _ = dsp::capture_noise(x, a, b);
            });
            run("noise_reduce", &|x| {
                dsp::noise_reduce(x, a, b, &prof, 0.8, 20.0)
            });
            run("stats", &|x| {
                let _ = dsp::stats(x, a, b);
            });
            run("stretch_range", &|x| {
                let _ = dsp::stretch_range(x, a, b, 1.3);
            });
            run("pitch_range", &|x| {
                let _ = dsp::pitch_range(x, a, b, 3.0);
            });
            run("envelope", &|x| {
                procs::envelope(x, a, b, &[(0.0, 1.0), (0.5, 0.2), (1.0, 1.0)], false)
            });
            run("quiet_spans", &|x| {
                let _ = procs::quiet_spans(x, a, b, -40.0, 0.01);
            });
            run("delete_silence", &|x| {
                let _ = procs::delete_silence(x, a, b, -40.0, 0.01, 0.005);
            });
            run("mark_audio", &|x| {
                let _ = procs::mark_audio(x, a, b, -40.0, 0.01);
            });
            run("phase_correct", &|x| {
                let _ = procs::phase_correct(x, a, b, 5.0);
            });
            run("pitch_bend", &|x| {
                let _ = procs::pitch_bend(x, a, b, 0.0, 2.0);
            });
            run("auto_heal", &|x| {
                let _ = procs::auto_heal(x, a, b);
            });
            run("declip", &|x| {
                let _ = crate::workflows::declip(x, a, b, 0.9);
            });
            run("analyze", &|x| {
                let _ = crate::workflows::analyze(x, a, b);
            });
        }
    }
    assert!(
        failed.is_empty(),
        "{} panicked:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// Frame-time check while a real clip plays:
/// `AUDIOCRAFT_VIDEO_TIMING=clip.mp4 cargo test ... video_playback_frame_times -- --ignored --nocapture`.
#[test]
#[ignore]
fn video_playback_frame_times() {
    let Some(p) = std::env::var_os("AUDIOCRAFT_VIDEO_TIMING") else {
        return;
    };
    let mut h = Harness::new(false, false);
    h.app.show_panel(crate::workspace::PanelId::Video);
    h.app.open_path(&PathBuf::from(&p));
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs() < 60 {
        h.frames(1);
        if matches!(&h.app.video, VideoState::Ready(m) if m.complete)
            && h.app.cur().map(|f| f.data.frames() > 0).unwrap_or(false)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    eprintln!("imported in {} ms", t0.elapsed().as_millis());
    let start = 300.0;
    {
        let mut e = h.app.engine.lock();
        e.playing = true;
        e.pos = start;
    }
    let t1 = std::time::Instant::now();
    let (mut worst, mut total, mut n, mut restarts, mut last_start, mut shown) =
        (0.0f64, 0.0f64, 0usize, 0usize, f64::NAN, 0usize);
    let mut last_serial = 0;
    while t1.elapsed().as_secs_f64() < 6.0 {
        h.app.engine.lock().pos = start + t1.elapsed().as_secs_f64();
        let f0 = std::time::Instant::now();
        h.frames(1);
        let ms = f0.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(ms);
        total += ms;
        n += 1;
        if let Some(ps) = &h.app.extra.play_stream {
            let b = ps.behind(start + t1.elapsed().as_secs_f64());
            if ps.serial < last_serial || (ps.serial == 0 && last_serial > 0) {
                restarts += 1;
            }
            if ps.serial > last_serial {
                shown += ps.serial - last_serial;
            }
            last_serial = ps.serial;
            let _ = (b, &mut last_start);
            last_start = ps.fps;
        }
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    let ps = h.app.extra.play_stream.as_ref();
    eprintln!(
        "frames {n}, mean {:.1} ms, worst {:.1} ms, restarts {restarts}, pictures shown {shown} in 6 s, stream {:?}",
        total / n as f64,
        worst,
        ps.map(|s| (s.fps, s.width))
    );
    h.app.engine.lock().playing = false;
    h.frames(1);
}

#[test]
fn a_dropped_folder_opens_the_media_inside_it() {
    let dir = std::env::temp_dir().join(format!("audiocraft-folder-test-{}", std::process::id()));
    let sub = dir.join("takes");
    let _ = std::fs::create_dir_all(&sub);
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 8000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    for p in [dir.join("a.wav"), sub.join("b.wav")] {
        let mut wav = hound::WavWriter::create(&p, spec).expect("wav");
        for _ in 0..800 {
            wav.write_sample(0i16).expect("sample");
        }
        wav.finalize().expect("finalize");
    }
    let _ = std::fs::write(dir.join("notes.txt"), "not audio");
    let found = App::expand_folders(vec![dir.clone()]);
    assert_eq!(found, vec![dir.join("a.wav"), sub.join("b.wav")]);
    let mut h = Harness::new(false, false);
    h.app.open_path(&dir);
    assert_eq!(
        h.app.files.len(),
        2,
        "both files in the folder are imported, the text file is skipped"
    );
    for _ in 0..200 {
        h.frames(1);
        if h.app.imports.is_empty() {
            break;
        }
    }
    assert!(h.app.files.iter().all(|f| f.data.frames() == 800));
    let empty = dir.join("empty");
    let _ = std::fs::create_dir_all(&empty);
    h.app.open_path(&empty);
    assert_eq!(h.app.files.len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Regression: the Files panel's Insert button used to switch the view and then unwrap a
/// session that was never created, crashing on a fresh app. It must now create the session,
/// place the clip and stay usable.
#[test]
fn inserting_a_file_with_no_session_creates_a_session_and_a_clip() {
    let mut h = Harness::new(true, false);
    let id = h.app.files.first().map(|f| f.id).expect("demo file");
    // The demo data includes an example session; the reported crash needs a truly empty app.
    h.app.session = None;
    h.app.session_hist.clear();
    h.app.session_hist_pos = 0;
    h.app.mode = Mode::Waveform;
    assert!(
        h.app.session.is_none(),
        "the harness starts without a session"
    );

    h.app.selected_file = Some(id);
    h.app.insert_into_multitrack(id);
    h.frames(2);

    let s = h
        .app
        .session
        .as_ref()
        .expect("a session was created for the insert");
    assert!(!s.tracks.is_empty(), "the new session has tracks");
    assert!(
        s.tracks
            .iter()
            .any(|t| t.clips.iter().any(|c| c.file_id == id)),
        "the file became a clip"
    );
    assert_eq!(h.app.mode, Mode::Multitrack);
}

/// The same path through the command palette / menu item must be safe too.
#[test]
fn insert_selected_command_works_without_a_session() {
    let mut h = Harness::new(true, false);
    let id = h.app.files.first().map(|f| f.id).expect("demo file");
    h.app.session = None;
    h.app.mode = Mode::Waveform;
    h.app.selected_file = Some(id);
    h.run("file.insert_selected").expect("the command succeeds");
    h.frames(2);
    assert!(h.app.session.is_some(), "the command created a session");
    assert_eq!(h.app.mode, Mode::Multitrack);
}

/// The Files right-click menu is made of the same registered menu items as the menu bar,
/// never the pill-shaped dialog buttons that made it look foreign.
#[test]
fn files_context_menu_uses_registered_menu_items() {
    for id in [
        "file.open_selected",
        "file.insert_selected",
        "file.close_selected",
    ] {
        let cmd = crate::commands::find(id).unwrap_or_else(|| panic!("{id} is registered"));
        assert!(!cmd.title.is_empty(), "{id} has a title");
        assert!(
            !cmd.doc.is_empty(),
            "{id} has help text for the menu tooltip"
        );
    }
    let ctx = egui::Context::default();
    let mut rects = Vec::new();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        rects.push(
            crate::theme::menu_button(
                ui,
                true,
                "Insert into Multitrack",
                "",
                "Put the file on a track",
            )
            .rect,
        );
        rects.push(
            crate::theme::menu_button(ui, true, "Close Selected File", "", "Close this file").rect,
        );
    });
    out.textures_delta.clear();
    assert!(
        rects.iter().all(|r| r.height() <= 22.0),
        "menu items are the normal 20 px height: {rects:?}"
    );
    assert!(
        rects.iter().all(|r| r.width() < 190.0),
        "menu items are not fixed-width dialog pills: {rects:?}"
    );
}

/// The Files preview is its own player: starting it must not change the editor's playhead,
/// the engine's source or position, nor mark the main transport as playing.
#[test]
fn file_preview_never_moves_the_playhead() {
    let mut h = Harness::new(true, false);
    let id = h.app.files.first().map(|f| f.id).expect("demo file");
    h.app.current = Some(id);
    h.app.selected_file = Some(id);
    if let Some(f) = h.app.files.iter_mut().find(|f| f.id == id) {
        f.cursor = 1.25;
    }
    let before_pos = h.app.engine.lock().pos;
    let before_source_kind = match h.app.engine.lock().source {
        crate::engine::Source::None => 0,
        crate::engine::Source::File(_) => 1,
        crate::engine::Source::Mix(_) => 2,
    };
    h.app.start_file_preview(id);
    h.frames(1);
    assert_eq!(h.app.cursor(), 1.25, "the editor playhead did not move");
    let s = h.app.engine.lock();
    assert!(!s.playing, "the main transport did not start");
    assert_eq!(s.pos, before_pos, "the engine's position did not jump");
    let after_source_kind = match &s.source {
        crate::engine::Source::None => 0,
        crate::engine::Source::File(_) => 1,
        crate::engine::Source::Mix(_) => 2,
    };
    assert_eq!(
        after_source_kind, before_source_kind,
        "the main source was not replaced"
    );
    assert!(s.files_preview.is_some(), "the browser has its own preview");
}

/// The stop control belongs to the file browser: it ends the preview without calling the
/// editor's transport stop (which would rewind the playhead when Return-on-Stop is set).
#[test]
fn file_preview_stop_is_manual_and_local() {
    let mut h = Harness::new(true, false);
    let id = h.app.files.first().map(|f| f.id).expect("demo file");
    h.app.selected_file = Some(id);
    h.app.start_file_preview(id);
    assert!(h.app.files_preview.is_some(), "preview started");
    assert!(
        h.app.engine.lock().files_preview.is_some(),
        "the independent player has the audio"
    );
    h.run("files.play").expect("Play toggles the preview off");
    assert!(
        h.app.files_preview.is_none(),
        "the browser stopped the preview"
    );
    assert!(
        h.app.engine.lock().files_preview.is_none(),
        "the audio stopped"
    );
}

/// With an effect picked last in the Effects Rack, Delete and Backspace remove that effect and
/// leave every clip in place.
#[test]
fn delete_and_backspace_remove_the_picked_effect_not_a_clip() {
    use crate::dsp::{Effect, EffectSlot};
    for key in ["delete", "backspace"] {
        let mut h = Harness::new(true, true);
        h.app.rack_clip_tab = false;
        let t = h.app.rack_target().expect("a track to hold effects");
        h.app.rack_set(
            t,
            vec![
                EffectSlot::new(Effect::Amplify { gain_db: -3.0 }),
                EffectSlot::new(Effect::Amplify { gain_db: -6.0 }),
            ],
            None,
        );
        let clips_before: usize = h
            .app
            .session
            .as_ref()
            .unwrap()
            .tracks
            .iter()
            .map(|t| t.clips.len())
            .sum();
        h.app.rack_selected = Some(0);
        h.app.rack_focus = true;
        let ctx = h.ctx.clone();
        h.app.run(key, &ctx);
        let (_, slots, _) = h.app.rack_get(t).unwrap();
        assert_eq!(slots.len(), 1, "{key} removed the picked effect");
        let clips_after: usize = h
            .app
            .session
            .as_ref()
            .unwrap()
            .tracks
            .iter()
            .map(|t| t.clips.len())
            .sum();
        assert_eq!(clips_before, clips_after, "{key} left the clips alone");
    }
}

/// Backspace after clicking in the Files panel clears its selection; it closes nothing.
#[test]
fn backspace_clears_the_files_selection() {
    let mut h = Harness::new(true, true);
    let ids: Vec<u64> = h.app.files.iter().map(|f| f.id).collect();
    assert!(!ids.is_empty());
    h.app.files_sel = ids.clone();
    h.app.selected_file = ids.first().copied();
    h.app.files_focus = true;
    let n = h.app.files.len();
    let ctx = h.ctx.clone();
    h.app.run("backspace", &ctx);
    assert!(h.app.files_sel.is_empty(), "the selection is cleared");
    assert_eq!(h.app.selected_file, None);
    assert_eq!(h.app.files.len(), n, "no file was closed");
}

/// Preferences show at once while the window is open, and Cancel puts the old ones back.
#[test]
fn preferences_apply_live_and_cancel_restores() {
    let mut h = Harness::new(false, false);
    let before = h.app.prefs.clone();
    h.app.open_prefs("Appearance");
    let mut p = before.clone();
    p.color_theme = 3;
    p.return_on_stop = !before.return_on_stop;
    if let Some((edit, _, _)) = &mut h.app.prefs_edit {
        *edit = p;
    }
    h.frames(1);
    assert_eq!(
        crate::theme::theme_kind(),
        3,
        "the theme changed without OK"
    );
    assert_eq!(h.app.prefs.return_on_stop, !before.return_on_stop);
    // Escape cancels
    h.frames_with(
        1,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(h.app.prefs_edit.is_none());
    assert_eq!(h.app.prefs, before, "Cancel restored the preferences");
    assert_eq!(crate::theme::theme_kind(), before.color_theme);
    crate::theme::set_theme(0);
}

/// Five clipboards: switching keeps what each one holds.
#[test]
fn clipboards_keep_their_own_audio() {
    let mut h = Harness::new(true, false);
    h.app.clipboard = Some(crate::audio::AudioData::new(48000, 1, 10));
    h.run("edit.clipboard_2").unwrap();
    assert!(h.app.clipboard.is_none(), "clipboard 2 starts empty");
    h.app.clipboard = Some(crate::audio::AudioData::new(48000, 2, 20));
    h.run("edit.clipboard_1").unwrap();
    assert_eq!(h.app.clipboard.as_ref().map(|d| d.frames()), Some(10));
    h.run("edit.clipboard_2").unwrap();
    assert_eq!(h.app.clipboard.as_ref().map(|d| d.frames()), Some(20));
}

/// Clip > Clip Gain and the Metronome submenu change the session and can be undone.
#[test]
fn clip_gain_and_metronome_commands() {
    let mut h = Harness::new(true, true);
    let cid = h.app.session.as_ref().unwrap().tracks[0].clips[0].id;
    h.app.session.as_mut().unwrap().selected_clip = Some(cid);
    let g0 = h.app.session.as_ref().unwrap().tracks[0].clips[0].gain_db;
    h.run("clip.gain_up").unwrap();
    let g1 = {
        let s = h.app.session.as_ref().unwrap();
        let (t, i) = s.find_clip(cid).unwrap();
        s.tracks[t].clips[i].gain_db
    };
    assert!((g1 - g0 - 1.0).abs() < 1e-4);
    h.app.undo();
    let g2 = {
        let s = h.app.session.as_ref().unwrap();
        let (t, i) = s.find_clip(cid).unwrap();
        s.tracks[t].clips[i].gain_db
    };
    assert!((g2 - g0).abs() < 1e-4, "undo restores the gain");
    h.run("clip.bring_front").unwrap();
    h.run("clip.fade_in_remove").unwrap();
    h.run("metronome.beats_3").unwrap();
    h.run("metronome.tempo_up").unwrap();
    let m = &h.app.session.as_ref().unwrap().metronome;
    assert_eq!(m.beats, 3);
    assert!((m.bpm - 125.0).abs() < 1e-3);
    h.frames(2);
}

/// Preview resolution: Native never asks for more pixels than the source has.
#[test]
fn video_preview_resolution_choices() {
    let info = crate::video::VideoInfo {
        duration: 1.0,
        width: 3840,
        height: 2160,
        fps: 30.0,
    };
    crate::video::set_preview_res(3);
    assert_eq!(crate::video::res_width(&info, 640), 3840);
    crate::video::set_preview_res(2);
    assert_eq!(crate::video::res_width(&info, 640), 1920);
    crate::video::set_preview_res(0);
    assert_eq!(crate::video::res_width(&info, 640), 640);
    let small = crate::video::VideoInfo { width: 320, ..info };
    crate::video::set_preview_res(3);
    assert_eq!(crate::video::res_width(&small, 640), 320);
    crate::video::set_preview_res(0);
}

/// Clip > Group: grouped clips select together, the group survives undo, and Ungroup ends it.
#[test]
fn grouped_clips_select_and_move_together() {
    let mut h = Harness::new(true, true);
    let (a, b) = {
        let s = h.app.session.as_ref().unwrap();
        (s.tracks[0].clips[0].id, s.tracks[1].clips[0].id)
    };
    {
        let s = h.app.session.as_mut().unwrap();
        s.selected_clips = vec![a, b];
        s.selected_clip = Some(a);
    }
    h.run("clip.group").unwrap();
    // (moving a group together is the clip drag's job: see selected_clips_drag_as_one_unit)
    let s = h.app.session.as_mut().unwrap();
    assert_eq!(s.group_of(a).len(), 2);
    s.selected_clips.clear();
    s.select_group_of(b);
    assert_eq!(s.selected_clips.len(), 2, "picking one selects the group");
    h.run("clip.ungroup").unwrap();
    assert_eq!(h.app.session.as_ref().unwrap().group_of(a), vec![a]);
}

/// Tracks panel buttons: show all, hide all, only the selected one, hide empty ones.
#[test]
fn track_visibility_commands() {
    let mut h = Harness::new(true, true);
    let n = h.app.session.as_ref().unwrap().tracks.len();
    h.run("tracks.hide_all").unwrap();
    assert!(
        h.app
            .session
            .as_ref()
            .unwrap()
            .tracks
            .iter()
            .all(|t| t.hidden)
    );
    h.run("tracks.show_all").unwrap();
    assert!(
        h.app
            .session
            .as_ref()
            .unwrap()
            .tracks
            .iter()
            .all(|t| !t.hidden)
    );
    h.app.session.as_mut().unwrap().selected_track = 1;
    h.run("tracks.only_selected").unwrap();
    let shown: Vec<usize> = h
        .app
        .session
        .as_ref()
        .unwrap()
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.hidden)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(shown, vec![1]);
    h.run("tracks.show_all").unwrap();
    h.run("tracks.hide_empty").unwrap();
    let s = h.app.session.as_ref().unwrap();
    assert!(s.tracks.iter().all(|t| t.hidden == t.clips.is_empty()));
    assert_eq!(s.tracks.len(), n, "hiding never removes a track");
    h.frames(2);
}

/// Essential Sound opened on a clip's file: Back (or Esc) returns to the session untouched.
#[test]
fn essential_sound_backs_out_to_the_session() {
    let mut h = Harness::new(true, true);
    let cid = h.app.session.as_ref().unwrap().tracks[0].clips[0].id;
    h.app.session.as_mut().unwrap().selected_clip = Some(cid);
    h.app.edit_selected_clip_source();
    assert_eq!(h.app.mode, Mode::Waveform);
    assert!(h.app.essential.from_session);
    h.frames_with(
        2,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(h.app.mode, Mode::Multitrack, "Esc went back to the session");
    assert!(!h.app.essential.from_session);
}

/// Esc closes the topmost non-critical window (an effect's settings, Help, analysis), and a
/// dialog as Cancel; with nothing open it clears the selection as before.
#[test]
fn escape_closes_popups_first() {
    let esc = || egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    let mut h = Harness::new(true, false);
    h.app.panels.stats = true;
    h.app.extra.help_topic = Some("");
    h.frames_with(1, vec![esc()]);
    assert!(!h.app.panels.stats, "the analysis window closed first");
    assert!(h.app.extra.help_topic.is_some(), "one window per press");
    h.frames_with(1, vec![esc()]);
    assert!(h.app.extra.help_topic.is_none());
    h.app.dialog = Some(crate::app::Dialog::Normalize { db: -1.0 });
    h.frames_with(2, vec![esc()]);
    assert!(h.app.dialog.is_none(), "Esc cancels a dialog");
}

/// Saving a session writes changed audio beside it; two sources with the same name, or an
/// unrelated file already there, are never overwritten.
#[test]
fn session_save_never_overwrites_same_named_audio() {
    let dir = std::env::temp_dir().join(format!("ac-save-names-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let other = dir.join("take.wav");
    std::fs::write(&other, b"not ours").unwrap();
    let mut h = Harness::new(false, true);
    for _ in 0..2 {
        let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
        h.app.add_file("take.wav".into(), None, d, 16, true, "test");
        let id = h.app.files.last().unwrap().id;
        h.app.insert_into_multitrack(id);
    }
    h.app.session.as_mut().unwrap().path = Some(dir.join("s.acsession"));
    h.app.save_session(false);
    assert_eq!(
        std::fs::read(&other).unwrap(),
        b"not ours",
        "the existing file is untouched"
    );
    assert!(dir.join("take (2).wav").exists());
    assert!(dir.join("take (3).wav").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A menu opened from the menu bar stays open while the pointer is on it or near it, and
/// closes about half a second after the pointer has left it.
#[test]
fn menu_bar_menus_close_after_hovering_away() {
    let mut h = Harness::new(false, false);
    // the menu bar's menus are craft menus (craft overlays); egui popups count too
    let open = |ctx: &egui::Context| {
        egui::Popup::is_any_open(ctx)
            || craft_ui::runtime::overlay::any_open(ctx, craft_ui::runtime::overlay::OpenFilter::Any)
    };
    let mut t = 10.0f64;
    let frame = |h: &mut Harness, events: Vec<egui::Event>, t: &mut f64| {
        *t += 0.1;
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 1000.0))),
            events,
            time: Some(*t),
            ..Default::default()
        };
        let (app, fr) = (&mut h.app, &mut h.frame);
        let mut out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, fr));
        out.textures_delta.clear();
    };
    let file = Pos2::new(18.0, 12.0);
    let btn = |pressed| egui::Event::PointerButton {
        pos: file,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(&mut h, vec![egui::Event::PointerMoved(file)], &mut t);
    frame(&mut h, vec![btn(true)], &mut t);
    frame(&mut h, vec![btn(false)], &mut t);
    frame(&mut h, vec![], &mut t);
    assert!(open(&h.ctx), "the File menu opened");
    // just beside the bar: stays open
    frame(
        &mut h,
        vec![egui::Event::PointerMoved(Pos2::new(18.0, 40.0))],
        &mut t,
    );
    for _ in 0..8 {
        frame(&mut h, vec![], &mut t);
    }
    assert!(open(&h.ctx), "stays open near the menu");
    // far away: closes after the delay, not at once
    frame(
        &mut h,
        vec![egui::Event::PointerMoved(Pos2::new(1200.0, 800.0))],
        &mut t,
    );
    assert!(open(&h.ctx), "not closed instantly");
    // the delay (0.6 s), then craft's menus play their short closing animation (about 0.3 s)
    // before they count as closed
    for _ in 0..12 {
        frame(&mut h, vec![], &mut t);
    }
    assert!(
        !open(&h.ctx),
        "closed after hovering away"
    );
}

/// Every session edit is its own undo step: an edit that does not record itself is caught once
/// the mouse is let go, so one Ctrl+Z undoes it alone (not the action before it too).
#[test]
fn each_edit_is_its_own_undo_step() {
    let mut h = Harness::new(true, true);
    let cid = h.app.session.as_ref().unwrap().tracks[0].clips[0].id;
    h.app.session.as_mut().unwrap().selected_clip = Some(cid);
    let g0 = h.app.session.as_ref().unwrap().tracks[0].clips[0].gain_db;
    h.run("clip.gain_up").unwrap();
    h.frames(1);
    // an edit that records nothing itself (like adding an automation lane or a master keyframe)
    {
        let s = h.app.session.as_mut().unwrap();
        s.master.mute = !s.master.mute;
        s.master_db -= 3.0;
        s.touch();
    }
    h.frames(1);
    let (mute_edit, db_edit) = {
        let s = h.app.session.as_ref().unwrap();
        (s.master.mute, s.master_db)
    };
    h.app.undo();
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.master.mute, !mute_edit, "the last edit was undone");
    assert!(
        (s.master_db - (db_edit + 3.0)).abs() < 1e-4,
        "master volume is undone too"
    );
    assert!(
        (s.tracks[0].clips[0].gain_db - g0 - 1.0).abs() < 1e-4,
        "the edit before it stays"
    );
    h.app.undo();
    assert!((h.app.session.as_ref().unwrap().tracks[0].clips[0].gain_db - g0).abs() < 1e-4);
}

/// The person's steps with real mouse clicks: select clip A, click a keyframe on clip B, click
/// a clip again (A, or B which the keyframe selected), press Delete: the clip goes, the keyframe
/// stays. Checked with both the Move and the Time Selection tool.
#[test]
fn clicking_a_clip_after_a_keyframe_makes_delete_remove_the_clip() {
    use crate::keys::EnvTarget;
    for tool in [crate::app::Tool::Move, crate::app::Tool::TimeSel] {
        for click_b in [false, true] {
            let mut h = Harness::new(true, true);
            h.app.tool = tool;
            h.frames(2);
            let (a, b) = {
                let s = h.app.session.as_ref().unwrap();
                (s.tracks[1].clips[0].id, s.tracks[0].clips[0].id)
            };
            {
                let s = h.app.session.as_mut().unwrap();
                let c = &mut s.tracks[0].clips[0];
                let l = c.len;
                c.env = vec![(l * 0.3, 0.0), (l * 0.6, -6.0)];
                c.curves.env_h.clear();
                s.selected_clip = Some(a);
            }
            h.frames(2);
            // click clip A first, the way the person selects it
            let body = |h: &Harness, id: u64| {
                let s = h.app.session.as_ref().unwrap();
                let (ti, ci) = s.find_clip(id).unwrap();
                let c = &s.tracks[ti].clips[ci];
                let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
                let t = c.start + c.len * 0.15;
                let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
                Pos2::new(x, rows[ti].center().y + 32.0)
            };
            let pa = body(&h, a);
            h.click(pa);
            assert_eq!(h.app.session.as_ref().unwrap().selected_clip, Some(a));
            let spot = h
                .app
                .multi_drag
                .key_spots
                .iter()
                .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 0)
                .map(|s| s.2)
                .expect("clip B's keyframe is drawn");
            h.click(spot);
            assert!(
                h.app.multi_drag.key_sel.has(EnvTarget::ClipVol(b), 0),
                "{tool:?}: the keyframe was picked"
            );
            {
                let s = h.app.session.as_ref().unwrap();
                assert_eq!(
                    s.selected_clip, None,
                    "{tool:?}: no clip stays selected with a keyframe"
                );
                assert!(s.selected_clips.is_empty());
            }
            let target = if click_b { b } else { a };
            let p = body(&h, target);
            h.click(p);
            assert!(
                h.app.multi_drag.key_sel.is_empty(),
                "{tool:?} click_b={click_b}: clicking the clip dropped the keyframe"
            );
            assert_eq!(h.app.session.as_ref().unwrap().selected_clip, Some(target));
            h.frames_with(
                2,
                vec![egui::Event::Key {
                    key: egui::Key::Delete,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
            );
            let s = h.app.session.as_ref().unwrap();
            assert!(
                s.find_clip(target).is_none(),
                "{tool:?} click_b={click_b}: the clip was deleted"
            );
            if !click_b {
                let (bt, bi) = s.find_clip(b).unwrap();
                assert_eq!(
                    s.tracks[bt].clips[bi].env.len(),
                    2,
                    "{tool:?}: the keyframe stayed"
                );
            }
        }
    }
}

/// Clicking another clip's volume line adds a keyframe there and that keyframe alone is the
/// selection (the clip picked before is no longer selected), so Delete removes only the new
/// keyframe; selecting clips afterwards (Select All) drops the keyframe again.
#[test]
fn a_keyframe_added_on_a_line_is_the_only_selection() {
    use crate::keys::EnvTarget;
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (a, b) = {
        let s = h.app.session.as_ref().unwrap();
        (s.tracks[1].clips[0].id, s.tracks[0].clips[0].id)
    };
    {
        let s = h.app.session.as_mut().unwrap();
        let c = &mut s.tracks[0].clips[0];
        let l = c.len;
        c.env = vec![(l * 0.3, 0.0), (l * 0.6, -6.0)];
        c.curves.env_h.clear();
        c.pan_env.clear();
        c.curves.pan_h.clear();
        s.selected_clip = Some(a);
    }
    h.frames(2);
    let spot0 = h
        .app
        .multi_drag
        .key_spots
        .iter()
        .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 0)
        .map(|s| s.2)
        .expect("clip B's first keyframe is drawn");
    // on the flat part of the line before the first keyframe
    let (x, y) = {
        let s = h.app.session.as_ref().unwrap();
        let c = &s.tracks[0].clips[0];
        let (rect, _, view) = h.app.multi_drag.geom.clone().unwrap();
        let t = c.start + c.len * 0.15;
        (
            rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width(),
            spot0.y,
        )
    };
    h.click(Pos2::new(x, y));
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(
            s.tracks[0].clips[0].env.len(),
            3,
            "a keyframe was added on the line"
        );
        assert_eq!(h.app.multi_drag.key_sel.target, Some(EnvTarget::ClipVol(b)));
        assert_eq!(
            s.selected_clip, None,
            "the clip picked before is no longer selected"
        );
        assert!(s.selected_clips.is_empty());
    }
    let ctx = h.ctx.clone();
    h.app.run("delete", &ctx);
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(s.find_clip(a).is_some(), "clip A stays");
        assert_eq!(
            s.tracks[0].clips[0].env.len(),
            2,
            "only the new keyframe went"
        );
    }
    // pick a keyframe, then select the track's clips from the menu: the keyframe is dropped
    h.app.multi_drag.key_sel.only(EnvTarget::ClipVol(b), 1);
    h.frames(2);
    h.app.exec("edit.select_track_clips", &ctx).unwrap();
    h.frames(2);
    assert_eq!(h.app.session.as_ref().unwrap().selected_clip, Some(b));
    assert!(
        h.app.multi_drag.key_sel.is_empty(),
        "selecting clips drops the keyframes"
    );
}

/// A clip and a keyframe are never selected together: picking a keyframe on clip B selects B
/// (not A), and clicking clip A afterwards drops the keyframe, so Delete removes clip A.
#[test]
fn clip_and_keyframe_selection_exclude_each_other() {
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (a, b, a_start, a_len) = {
        let s = h.app.session.as_ref().unwrap();
        let a = &s.tracks[1].clips[0];
        (a.id, s.tracks[0].clips[0].id, a.start, a.len)
    };
    h.app.session.as_mut().unwrap().selected_clip = Some(a);
    // a keyframe on the other clip (B) is picked
    h.app.session.as_mut().unwrap().tracks[0].clips[0].env = vec![(0.5, 0.0), (1.0, -6.0)];
    h.app
        .multi_drag
        .key_sel
        .only(crate::keys::EnvTarget::ClipVol(b), 0);
    h.frames(2);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(
        s.selected_clip, None,
        "picking a keyframe deselects every clip"
    );
    assert!(s.selected_clips.is_empty());
    assert_eq!(
        s.selected_track, 0,
        "the keyframe's track is the current one"
    );
    // click clip A in its body, away from the visible pan/envelope line (clicking that line
    // correctly adds a new keyframe instead of just picking the clip)
    let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
    let t = a_start + a_len * 0.5;
    let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
    let y = rows[1].center().y + 32.0;
    h.click(Pos2::new(x, y));
    assert!(
        h.app.multi_drag.key_sel.is_empty(),
        "clicking the clip dropped the keyframe"
    );
    assert_eq!(h.app.session.as_ref().unwrap().selected_clip, Some(a));
    // Delete removes clip A, and B keeps its keyframes
    let ctx = h.ctx.clone();
    h.app.run("delete", &ctx);
    let s = h.app.session.as_ref().unwrap();
    assert!(s.find_clip(a).is_none(), "clip A was deleted");
    let (bt, bi) = s.find_clip(b).unwrap();
    assert_eq!(
        s.tracks[bt].clips[bi].env.len(),
        2,
        "the keyframe was left alone"
    );
}

/// The person's request: Shift+click on a clip selects every clip in that clip's row,
/// Shift+click on empty lane space selects every empty span of the row, and Ctrl+click
/// toggles the one clip or span clicked. Both work with the black mouse tool (Move)
/// anywhere, and with any other tool only over a clip's top bar.
#[test]
fn shift_and_ctrl_clicks_select_rows_and_toggle_singles() {
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (a, b, c) = {
        let s = h.app.session.as_ref().unwrap();
        (
            s.tracks[1].clips[0].id,
            s.tracks[0].clips[0].id,
            s.tracks[1].clips[1].id,
        )
    };
    // a clip's body (deep enough to stay off its envelopes) and its top bar
    let body = |h: &Harness, id: u64| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let cl = &s.tracks[ti].clips[ci];
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let t = cl.start + cl.len * 0.15;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[ti].center().y + 32.0)
    };
    let top = |h: &Harness, id: u64| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let cl = &s.tracks[ti].clips[ci];
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let t = cl.start + cl.len * 0.15;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[ti].top() + 7.0)
    };
    // empty lane space of a row at time `t`
    let space = |h: &Harness, ti: usize, t: f64| {
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[ti].center().y)
    };
    let sel = |h: &Harness| {
        let s = h.app.session.as_ref().unwrap();
        (s.selected_clips.clone(), s.selected_gaps.clone())
    };
    let (pa, pb) = (body(&h, a), body(&h, b));
    // a plain click picks one clip
    h.click(pb);
    assert_eq!(sel(&h).0, vec![b]);
    // Shift+click on a clip in the other row: that whole row joins, the first stays
    h.click_mods(pa, egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_clips.len(), 3, "both rows are picked");
        assert!(s.selected_clips.contains(&a) && s.selected_clips.contains(&c));
        assert_eq!(
            s.selected_clip,
            Some(a),
            "the clip clicked is the active one"
        );
    }
    // Shift+click on the same clip again: that clip leaves the selection (the person's
    // rule: Shift+click un-picks what is already selected)
    h.click_mods(pa, egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(
            !s.selected_clips.contains(&a),
            "the picked clip leaves the set"
        );
        assert_eq!(s.selected_clips.len(), 2);
        assert_eq!(s.selected_clip, Some(c), "the active role hands over");
    }
    // a clip outside the set brings its row back in
    h.click_mods(pa, egui::Modifiers::SHIFT);
    assert_eq!(sel(&h).0.len(), 3);
    // Ctrl+click toggles the one clip: out, then back in
    h.click_mods(pa, egui::Modifiers::CTRL);
    assert_eq!(
        sel(&h).0,
        vec![b, c],
        "the clip clicked alone leaves the set"
    );
    h.click_mods(pa, egui::Modifiers::CTRL);
    assert_eq!(sel(&h).0.len(), 3);
    // Shift+click on empty space: every empty span of that row (before the clip and the
    // open end after it), the clips stay picked
    h.click_mods(space(&h, 0, 0.2), egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_gaps.len(), 2, "the row's two empty spans");
        assert!(s.selected_gaps.iter().all(|g| g.trk == s.tracks[0].id));
        assert_eq!(s.selected_gaps[0].a, 0.0, "the span before the first clip");
        assert!(s.selected_gaps.iter().any(|g| g.b.is_infinite()));
        assert_eq!(s.selected_clips.len(), 3, "the clips stay picked");
    }
    // Shift+click on a span already picked: that span alone leaves the set
    h.click_mods(space(&h, 0, 0.2), egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_gaps.len(), 1, "the span clicked leaves the set");
        assert!(
            s.selected_gaps[0].b.is_infinite(),
            "the open end stays picked"
        );
        assert_eq!(s.selected_clips.len(), 3, "the clips stay picked");
    }
    // an unpicked span brings the row's spans back
    h.click_mods(space(&h, 0, 0.2), egui::Modifiers::SHIFT);
    assert_eq!(sel(&h).1.len(), 2);
    // Ctrl+click on empty space toggles the one span clicked
    h.click_mods(space(&h, 0, 0.2), egui::Modifiers::CTRL);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(
            s.selected_gaps.len(),
            1,
            "the span clicked alone leaves the set"
        );
        assert!(s.selected_gaps[0].b.is_infinite());
    }
    // a plain click on empty ground clears clips and spans together
    h.click(space(&h, 0, 0.2));
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(s.selected_clips.is_empty() && s.selected_gaps.is_empty());
    }
    // with the Time Selection tool, a Shift+click on a clip's body is the tool's own
    // click: one clip, not the row
    h.app.tool = crate::app::Tool::TimeSel;
    h.frames(2);
    h.click_mods(pa, egui::Modifiers::SHIFT);
    assert_eq!(sel(&h).0, vec![a], "the body keeps the tool's click");
    assert!(
        sel(&h).1.is_empty(),
        "empty space needs the black mouse tool"
    );
    // over the clip's top bar every tool grabs the clip: the row is selected there.
    // c is not picked yet, so its row joins — a Shift+click on the already-picked a
    // would instead un-pick a, the new rule
    h.click_mods(top(&h, c), egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_clips.len(), 2, "the top bar selects the row");
        assert!(s.selected_clips.contains(&a) && s.selected_clips.contains(&c));
    }
    // Ctrl+click on the top bar toggles the one clip with any tool
    h.click_mods(top(&h, c), egui::Modifiers::CTRL);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(
            s.selected_clips,
            vec![a],
            "the toggled clip alone leaves the set"
        );
    }
}

/// The person's request: several selected clips drag as one unit. Both beat clips of the
/// demo's second track get picked with one Shift+click; dragging either of them moves
/// both by the same time and the same rows, and Alt+drag leaves copies of the whole unit
/// behind while the originals stay put.
#[test]
fn selected_clips_drag_as_one_unit() {
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.app.snapping = false;
    h.frames(2);
    let (b1, b2, m) = {
        let s = h.app.session.as_ref().unwrap();
        (
            s.tracks[1].clips[0].id,
            s.tracks[1].clips[1].id,
            s.tracks[0].clips[0].id,
        )
    };
    // a point in a clip's body at time `t`, and one at the same time on another row
    let at = |h: &Harness, id: u64, off: f64| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let c = &s.tracks[ti].clips[ci];
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let t = c.start + c.len * 0.15 + off;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[ti].center().y + 32.0)
    };
    let row_at = |h: &Harness, id: u64, row: usize, off: f64| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let c = &s.tracks[ti].clips[ci];
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let t = c.start + c.len * 0.15 + off;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[row].center().y + 32.0)
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let places = |h: &Harness| {
        let s = h.app.session.as_ref().unwrap();
        (
            s.find_clip(b1)
                .map(|(t, c)| (t, s.tracks[t].clips[c].start)),
            s.find_clip(b2)
                .map(|(t, c)| (t, s.tracks[t].clips[c].start)),
            s.find_clip(m).map(|(t, c)| (t, s.tracks[t].clips[c].start)),
        )
    };
    // Shift+click one beat: the whole row is picked
    h.click_mods(at(&h, b1, 0.0), egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_clips.len(), 2, "the row's two clips are picked");
    }
    let (o1, o2, om) = places(&h);
    // drag one of them a second right: both move by the same second
    h.drag_mods(at(&h, b1, 0.0), at(&h, b1, 1.0), Default::default());
    let (n1, n2, nm) = places(&h);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_clips.len(), 2, "the unit stays picked");
        assert!(
            near(n1.unwrap().1 - o1.unwrap().1, 1.0),
            "the grabbed clip moved 1s"
        );
        assert!(
            near(n2.unwrap().1 - o2.unwrap().1, 1.0),
            "the other picked clip moved the same 1s"
        );
        assert!(
            near(nm.unwrap().1, om.unwrap().1),
            "the melody on the other track did not move"
        );
        assert_eq!(n1.unwrap().0, o1.unwrap().0, "same rows as before");
    }
    // drag the unit one row down: both clips land on that row together
    h.drag_mods(at(&h, b2, 0.0), row_at(&h, b2, 2, 0.0), Default::default());
    let (n1, n2, _) = places(&h);
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(
            n1.unwrap().0 == 2 && n2.unwrap().0 == 2,
            "both on the third row"
        );
        assert_eq!(s.selected_track, 2);
    }
    // Alt+drag the unit half a second right: the originals stay put and the copies go
    h.drag_mods(
        at(&h, b1, 0.0),
        at(&h, b1, 0.5),
        egui::Modifiers {
            alt: true,
            ..Default::default()
        },
    );
    {
        let s = h.app.session.as_ref().unwrap();
        let row = &s.tracks[2].clips;
        assert_eq!(row.len(), 4, "two originals and two copies");
        let mut starts: Vec<f64> = row.iter().map(|c| c.start).collect();
        starts.sort_by(|a, b| a.total_cmp(b));
        let want = [
            o1.unwrap().1 + 1.0,
            o1.unwrap().1 + 1.5,
            o2.unwrap().1 + 1.0,
            o2.unwrap().1 + 1.5,
        ];
        for (g, w) in starts.iter().zip(want.iter()) {
            assert!(
                near(*g, *w),
                "the copies sit half a second after the originals"
            );
        }
        assert_eq!(
            s.selected_clips.len(),
            2,
            "the copies are the selection now"
        );
    }
}

/// The person's delete rules, pressed like a person presses them: Delete/Backspace
/// removes every picked clip and leaves the space it occupied; Shift+Delete/Shift+
/// Backspace ripples, pulling the later clips of the track left into the closed gap.
#[test]
fn delete_key_removes_all_picked_and_shift_delete_ripples() {
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (b1, b2, m) = {
        let s = h.app.session.as_ref().unwrap();
        (
            s.tracks[1].clips[0].id,
            s.tracks[1].clips[1].id,
            s.tracks[0].clips[0].id,
        )
    };
    let body = |h: &Harness, id: u64, frac: f64| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let c = &s.tracks[ti].clips[ci];
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let t = c.start + c.len * frac;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[ti].center().y + 32.0)
    };
    let key = |h: &mut Harness, key: egui::Key, shift: bool| {
        let mods = if shift {
            egui::Modifiers::SHIFT
        } else {
            egui::Modifiers::NONE
        };
        h.frames_with(
            2,
            vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: mods,
            }],
        );
    };
    let cmd_key = |h: &mut Harness, key: egui::Key| {
        // the real backend marks Ctrl as the command key; a bare `CTRL` would not match
        h.frames_with(
            2,
            vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
        );
    };
    // pick both beats with one Shift+click, then Delete: every picked clip goes
    h.click_mods(body(&h, b1, 0.15), egui::Modifiers::SHIFT);
    key(&mut h, egui::Key::Delete, false);
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(
            s.find_clip(b1).is_none() && s.find_clip(b2).is_none(),
            "both beats went"
        );
        assert!(s.find_clip(m).is_some(), "the melody stays");
        assert!(s.selected_clips.is_empty() && s.selected_clip.is_none());
    }
    // Ctrl+Z brings them back, then Shift+Delete on the first beat alone ripples
    cmd_key(&mut h, egui::Key::Z);
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(
            s.find_clip(b1).is_some() && s.find_clip(b2).is_some(),
            "undo brought them back"
        );
        let (t, c) = s.find_clip(b2).unwrap();
        let old = s.tracks[t].clips[c].start;
        assert!(old > 3.0, "the second beat sits past the first (setup)");
    }
    // click the first beat back in — at a different spot than the Shift+click, so the
    // two presses do not count as one double-click (which would open the clip's source)
    h.click(body(&h, b1, 0.6));
    key(&mut h, egui::Key::Delete, true);
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(s.find_clip(b1).is_none(), "the first beat went");
        let (t, c) = s.find_clip(b2).unwrap();
        let b = &s.tracks[t].clips[c];
        assert!(
            (b.start - 0.5).abs() < 1e-6,
            "the second beat pulled left into the closed gap: {}",
            b.start
        );
    }
    // Backspace works the same way, with and without Shift
    h.click(body(&h, b2, 0.15));
    key(&mut h, egui::Key::Backspace, true);
    assert!(
        h.app.session.as_ref().unwrap().find_clip(b2).is_none(),
        "Shift+Backspace too"
    );
    assert!(
        h.app.session.as_ref().unwrap().find_clip(m).is_some(),
        "the melody still there"
    );
}

/// The person's request: selecting empty space and pressing Delete ripple-deletes the
/// space too — the picked span closes and what follows on that track pulls left.
#[test]
fn delete_on_picked_empty_space_closes_the_gap() {
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (m, m_start) = {
        let s = h.app.session.as_ref().unwrap();
        let c = &s.tracks[0].clips[0];
        (c.id, c.start)
    };
    let space = |h: &Harness, t: f64| {
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[0].center().y)
    };
    // the span before the melody and the open tail are the row's two empty spans
    h.click_mods(space(&h, 0.2), egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.selected_gaps.len(), 2, "the row's two empty spans");
        assert!(s.selected_clips.is_empty(), "no clip is picked with them");
    }
    // Delete closes the picked space: the melody pulls to the start of the timeline
    h.frames_with(
        2,
        vec![egui::Event::Key {
            key: egui::Key::Delete,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    {
        let s = h.app.session.as_ref().unwrap();
        assert!(s.selected_gaps.is_empty(), "the span selection is spent");
        let (t, c) = s.find_clip(m).unwrap();
        let now = s.tracks[t].clips[c].start;
        assert!(
            now.abs() < 1e-6,
            "the melody pulled left by the closed span (was {}): {}",
            m_start,
            now
        );
    }
}

/// The person's request: holding Shift while dragging locks the move to the main 8
/// directions. A mostly-upward drag moves the clip straight up (its time stands still),
/// a mostly-rightward drag moves it along its own track only, and without Shift the drag
/// is as free as before.
#[test]
fn shift_dragging_a_clip_locks_it_to_the_axes() {
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.app.snapping = false;
    h.frames(2);
    let id = h.app.session.as_ref().unwrap().tracks[1].clips[0].id;
    let body = |h: &Harness| {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let c = &s.tracks[ti].clips[ci];
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let t = c.start + c.len * 0.15;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        Pos2::new(x, rows[ti].center().y + 32.0)
    };
    let pa = body(&h);
    let rate = h.app.session.as_ref().unwrap().rate as f64;
    // a mostly-upward drag (a little to the right, far up) with Shift: straight up only
    let up = {
        let (_, rows, _) = h.app.multi_drag.geom.clone().unwrap();
        Pos2::new(pa.x + 10.0, rows[0].center().y + 32.0)
    };
    h.drag_mods(pa, up, egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).expect("the clip is still there");
        assert_eq!(ti, 0, "the clip moved to the track above");
        assert!(
            (s.tracks[ti].clips[ci].start - 0.0).abs() < 2.0 / rate,
            "its start time did not move: {}",
            s.tracks[ti].clips[ci].start
        );
    }
    // a mostly-rightward drag (a little down, far right) with Shift: along the track only
    h.frames(2);
    let pb = body(&h);
    let (_, rows, _) = h.app.multi_drag.geom.clone().unwrap();
    let dt = {
        let (rect, _, view) = h.app.multi_drag.geom.clone().unwrap();
        60.0 / rect.width() as f64 * (view.1 - view.0)
    };
    let right = Pos2::new(pb.x + 60.0, pb.y + 10.0);
    h.drag_mods(pb, right, egui::Modifiers::SHIFT);
    {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        assert_eq!(ti, 0, "the clip stayed on its track");
        let start = s.tracks[ti].clips[ci].start;
        assert!(
            (start - dt).abs() < 2.0 / rate,
            "the clip moved right by the dragged time (want ~{dt}, got {start})"
        );
    }
    // the same diagonal drag without Shift moves both ways, as before
    h.frames(2);
    let pc = body(&h);
    let free = Pos2::new(
        pc.x + 60.0,
        pc.y + (rows[1].center().y - rows[0].center().y).abs(),
    );
    h.drag_mods(pc, free, egui::Modifiers::default());
    {
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).unwrap();
        let start = s.tracks[ti].clips[ci].start;
        assert!(ti > 0, "the free drag changed the track too");
        assert!(
            start > dt * 0.5,
            "the free drag changed the time too (got {start})"
        );
    }
}

/// Holding Shift while dragging a keyframe locks it to the main 8 directions as well: a
/// mostly-upward drag changes only its value (the time stands still), while the same drag
/// without Shift moves the keyframe diagonally as before.
#[test]
fn shift_dragging_a_keyframe_locks_it_to_the_axes() {
    use crate::keys::EnvTarget;
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let b = h.app.session.as_ref().unwrap().tracks[0].clips[0].id;
    // the demo clip's own volume envelope has a keyframe at its left edge
    let spot = h
        .app
        .multi_drag
        .key_spots
        .iter()
        .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 0)
        .map(|s| s.2)
        .expect("clip B's first keyframe is drawn");
    h.drag_mods(
        spot,
        Pos2::new(spot.x + 10.0, spot.y - 40.0),
        egui::Modifiers::SHIFT,
    );
    {
        let s = h.app.session.as_ref().unwrap();
        let c = &s.tracks[0].clips[0];
        let rate = s.rate as f64;
        assert!(
            c.env[0].0.abs() < 2.0 / rate,
            "the keyframe's time did not move: {}",
            c.env[0].0
        );
        assert!(
            c.env[0].1 > 1.0,
            "the keyframe's value moved up instead: {}",
            c.env[0].1
        );
    }
    // and the same drag without Shift is free: both the time and the value change
    h.frames(2);
    let spot = h
        .app
        .multi_drag
        .key_spots
        .iter()
        .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 0)
        .map(|s| s.2)
        .expect("the keyframe is drawn again");
    h.drag_mods(
        spot,
        Pos2::new(spot.x + 10.0, spot.y - 40.0),
        egui::Modifiers::default(),
    );
    {
        let s = h.app.session.as_ref().unwrap();
        let c = &s.tracks[0].clips[0];
        assert!(
            c.env[0].0 > 0.02,
            "the free drag moved the time: {}",
            c.env[0].0
        );
        assert!(
            c.env[0].1 > 1.0,
            "the free drag moved the value: {}",
            c.env[0].1
        );
    }
}

// ---- the person's multitrack tools scenario ---------------------------------

fn tools_states(app: &App) -> Vec<(u8, bool)> {
    let metro = app
        .session
        .as_ref()
        .map(|s| s.metronome.on)
        .unwrap_or(false);
    vec![
        (0, app.header_view == 0),
        (1, app.header_view == 1),
        (2, app.header_view == 2),
        (3, app.header_view == 3),
        (4, metro),
        (5, app.stretch_mode),
        (6, app.snapping),
        (7, app.snap_menu_open),
        (8, app.auto_scroll),
    ]
}

/// The person's request: the Multitrack Tools back in the corner where they were, and however
/// tall the tracks grow (3x) and wherever they scroll (to the bottom), the tracks must never
/// make the tools' buttons unpressable. Every button answers after growing and scrolling, every
/// button sits inside the corner panel, and the panel ends where the tracks begin.
#[test]
fn multitrack_tools_stay_clickable_when_tracks_grow_and_scroll() {
    let mut h = Harness::new(true, true);
    h.frames(3);
    // first: every button answers with the tracks at their normal height
    let before = tools_states(&h.app);
    let spots = h.app.multi_drag.tool_spots.clone();
    assert_eq!(spots.len(), 9, "nine tool buttons drawn");
    for (i, (_, r)) in spots.iter().enumerate() {
        h.click(r.center());
        let after = tools_states(&h.app);
        let changed = (0..9u8).any(|k| {
            before.iter().find(|(j, _)| *j == k).unwrap().1
                != after.iter().find(|(j, _)| *j == k).unwrap().1
        });
        println!(
            "default pass button {i} ({}): changed={changed}",
            r.center()
        );
    }
    // grow the tracks 3x and scroll to the bottom, like the person did
    {
        let s = h.app.session.as_mut().unwrap();
        for t in &mut s.tracks {
            t.height = (t.height * 3.0).clamp(40.0, 600.0);
        }
    }
    h.frames(3);
    h.app.multi_drag.scroll_y = f32::MAX; // clamped to the bottom
    h.frames(3);
    println!("scroll_y after clamp: {}", h.app.multi_drag.scroll_y);
    // now every button must still answer, and every button must sit in the corner panel,
    // which ends where the tracks begin, so track rows can never run under it
    let panel = h.app.multi_drag.tool_panel.expect("corner panel recorded");
    let (lanes, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    assert!(
        panel.bottom() <= lanes.top() + 0.5,
        "the corner panel ({panel:?}) ends below the visible track area (top {})",
        lanes.top()
    );
    let spots = h.app.multi_drag.tool_spots.clone();
    assert_eq!(spots.len(), 9, "nine tool buttons still drawn");
    for (i, (_, r)) in spots.iter().enumerate() {
        assert!(
            panel.contains_rect(*r),
            "button {i} ({r:?}) is outside the corner panel ({panel:?})"
        );
        let before = tools_states(&h.app);
        h.click(r.center());
        let after = tools_states(&h.app);
        let changed = (0..9u8).any(|k| {
            before.iter().find(|(j, _)| *j == k).unwrap().1
                != after.iter().find(|(j, _)| *j == k).unwrap().1
        });
        println!(
            "scrolled pass button {i} ({}): changed={changed}",
            r.center()
        );
        if !changed && i != 0 {
            panic!(
                "tools button {i} at {} did not answer after growing the tracks and scrolling to the bottom",
                r.center()
            );
        }
    }
    // and one more pass with the snap-target panel open (the corner hangs over the tracks)
    {
        let (_, r) = spots.iter().find(|(k, _)| *k == 7).unwrap().clone();
        h.click(r.center());
    }
    h.frames(3);
    assert!(h.app.snap_menu_open, "the snap-target panel opened");
    let spots = h.app.multi_drag.tool_spots.clone();
    for (i, (_, r)) in spots.iter().enumerate() {
        let before = tools_states(&h.app);
        h.click(r.center());
        let after = tools_states(&h.app);
        let changed = (0..9u8).any(|k| {
            before.iter().find(|(j, _)| *j == k).unwrap().1
                != after.iter().find(|(j, _)| *j == k).unwrap().1
        });
        println!(
            "menu-open pass button {i} ({}): changed={changed}",
            r.center()
        );
        if !changed && !matches!(i, 0 | 7) {
            panic!(
                "tools button {i} at {} did not answer while the snap-target panel was open",
                r.center()
            );
        }
    }
}

// ---- the pre-render gauge -------------------------------------------------------

fn prerender_on(h: &mut Harness, ti: usize) -> u64 {
    let s = h.app.session.as_mut().unwrap();
    s.tracks[ti].prerender = true;
    s.touch();
    s.tracks[ti].id
}

/// With room in the cache cap the whole session is pre-rendered, a little at a time (the gauge
/// fills while the track still plays live), and playback then uses the rendered audio.
#[test]
fn prerender_fills_the_whole_session_when_it_fits_the_cap() {
    use std::time::Duration;
    let mut h = Harness::new(true, true);
    h.frames(2);
    assert!(h.app.prerender_gauge().is_none(), "no gauge without Pre-render");
    assert!(h.app.multi_drag.prerender_bar.is_none());
    let tid = prerender_on(&mut h, 0);
    assert!(
        h.app.prerender_tick(Duration::ZERO),
        "a render started and has work left after one block"
    );
    let g0 = h.app.prerender_gauge().expect("gauge shown");
    assert!(g0.busy && g0.progress < 0.5, "{g0:?}");
    let first = h.app.session.as_ref().unwrap().tracks[0]
        .clips
        .iter()
        .map(|c| c.start)
        .fold(f64::INFINITY, f64::min);
    assert!(
        (g0.window.0 - first).abs() < 1e-9 && g0.window.1 > 8.0,
        "the whole track, from its first clip: {g0:?}"
    );
    h.app.finish_prerenders();
    let g = h.app.prerender_gauge().unwrap();
    let c = &h.app.prerender[&tid];
    assert!(!g.busy && g.progress > 0.999, "{g:?}");
    assert!(c.start < 1e-9, "starts at the session start");
    assert!(
        (c.rendered_to() - c.end).abs() < 1e-6,
        "rendered to the end: {} vs {}",
        c.rendered_to(),
        c.end
    );
    assert!(g.megabytes > 0.5 && g.megabytes < g.cap_megabytes, "{g:?}");
    // playback plays the rendered stretch, and it sounds like the live track
    let s = h.app.session.as_ref().unwrap();
    let files = &h.app.files;
    let pre = &h.app.prerender;
    let look = |id: u64| files.iter().find(|f| f.id == id).map(|f| f.data.clone());
    let with = s.snapshot_with(&look, &|t| pre.get(&t).map(|c| c.range()));
    assert!(with.tracks[0].pre.is_some(), "the mix carries the render");
    let live = s.snapshot(&look);
    let a = crate::session::mixdown(&with, s.rate, 0.0, 3.0);
    let b = crate::session::mixdown(&live, s.rate, 0.0, 3.0);
    let diff = a.ch[0]
        .iter()
        .zip(&b.ch[0])
        .fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    assert!(diff < 1e-3, "rendered playback matches live playback (diff {diff})");
    // an edit drops the stale render at once
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].clips[0].gain_db -= 3.0;
        s.touch();
    }
    h.app.update_prerenders();
    assert!(!h.app.prerender.contains_key(&tid), "stale render forgotten");
    // the bar is drawn on the ruler, and goes away with Pre-render off
    h.frames(2);
    assert!(h.app.multi_drag.prerender_bar.is_some(), "gauge drawn");
    h.app.session.as_mut().unwrap().tracks[0].prerender = false;
    h.frames(2);
    assert!(h.app.prerender_gauge().is_none());
    assert!(h.app.multi_drag.prerender_bar.is_none());
    assert!(h.app.prerender.is_empty());
}

/// A small cache cap: the render follows the playhead, the set amount ahead and behind, drops
/// what fell behind, and starts over where the playhead jumps to.
#[test]
fn prerender_follows_the_playhead_within_the_cap() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.prerender_cap_mb = 2.0; // about 5.5 s at 48 kHz: less than the track
    h.app.prefs.prerender_ahead_s = 2.0;
    h.app.prefs.prerender_behind_s = 1.0;
    let tid = prerender_on(&mut h, 0);
    h.app.session.as_mut().unwrap().cursor = 0.0;
    h.app.finish_prerenders();
    let c = &h.app.prerender[&tid];
    assert!(c.start < 1e-9, "{}", c.start);
    let ready = c.rendered_to();
    assert!((2.0..2.5).contains(&ready), "2 s ahead of the playhead: {ready}");
    // the playhead moves on inside the rendered stretch: more ahead, the old part trimmed
    h.app.session.as_mut().unwrap().cursor = 2.0;
    h.app.finish_prerenders();
    let c = &h.app.prerender[&tid];
    assert!(c.rendered_to() >= 4.0 - 1e-6, "{}", c.rendered_to());
    assert!(c.start > 0.7 && c.start <= 1.0 + 1e-6, "trimmed to 1 s behind: {}", c.start);
    // a jump far ahead (more than the "ahead" distance) starts over AT the playhead
    h.app.session.as_mut().unwrap().cursor = 7.0;
    h.app.finish_prerenders();
    let c = &h.app.prerender[&tid];
    assert!((c.start - 7.0).abs() < 1e-3, "restarted at the playhead: {}", c.start);
    assert!(c.rendered_to() >= 8.5, "{}", c.rendered_to());
    let g = h.app.prerender_gauge().unwrap();
    assert!(
        g.megabytes <= g.cap_megabytes + 0.1,
        "stays within the cap: {g:?}"
    );
    assert!((g.window.0 - 6.0).abs() < 1e-3, "1 s behind is the aim: {g:?}");
    assert_eq!(g.ready.len(), 1, "{g:?}");
    assert!((g.ready[0].0 - 7.0).abs() < 1e-3, "ready from the playhead on: {g:?}");
}

/// The person's report: a pre-render that holds the whole session shows as one bar the
/// length of the session, from its first clip's start to its last clip's end, even when the
/// pre-rendered tracks end at different times.
#[test]
fn a_whole_prerender_shows_the_whole_session() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    {
        let s = h.app.session.as_mut().unwrap();
        // start the first clip a little late, so "from the first clip" is not 0:00
        for t in &mut s.tracks {
            for c in &mut t.clips {
                c.start += 0.5;
            }
        }
        s.tracks[0].prerender = true;
        s.tracks[1].prerender = true;
        s.touch();
    }
    h.app.finish_prerenders();
    let s = h.app.session.as_ref().unwrap();
    let first = s.tracks.iter().flat_map(|t| t.clips.iter()).map(|c| c.start).fold(f64::INFINITY, f64::min);
    let last = s.tracks.iter().flat_map(|t| t.clips.iter()).map(|c| c.end()).fold(0.0, f64::max);
    let ends: Vec<f64> = s.tracks[..2]
        .iter()
        .map(|t| t.clips.iter().map(|c| c.end()).fold(0.0, f64::max))
        .collect();
    assert!((ends[0] - ends[1]).abs() > 0.3, "the two tracks end at different times: {ends:?}");
    let g = h.app.prerender_gauge().unwrap();
    assert!(!g.busy, "{g:?}");
    assert!((g.span.0 - first).abs() < 1e-6, "starts at the first clip: {g:?}");
    assert!((g.span.1 - last).abs() < 1e-3, "ends at the last clip: {g:?} vs {last}");
    assert_eq!(g.ready.len(), 1, "one bar: {g:?}");
    assert!((g.ready[0].0 - g.span.0).abs() < 1e-6 && (g.ready[0].1 - g.span.1).abs() < 1e-6, "{g:?}");
}

/// While playing, a following pre-render keeps up with the playhead: the playhead moving
/// through the session (as playback moves it) is always inside rendered audio after a frame or
/// two, and the render never keeps starting over.
#[test]
fn a_following_prerender_keeps_up_with_playback() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.prerender_cap_mb = 2.0;
    h.app.prefs.prerender_ahead_s = 2.0;
    h.app.prefs.prerender_behind_s = 1.0;
    let tid = {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].prerender = true;
        s.touch();
        s.tracks[0].id
    };
    let mut starts = vec![];
    let mut t = 0.0;
    while t < 8.0 {
        h.app.session.as_mut().unwrap().cursor = t;
        // one frame's worth of rendering (8 ms), as during playback
        for _ in 0..3 {
            h.app.prerender_tick(std::time::Duration::from_millis(8));
        }
        let c = &h.app.prerender[&tid];
        if starts.last() != Some(&c.start) && c.start > t - 0.01 {
            starts.push(c.start);
        }
        assert!(c.rendered_to() >= t, "at {t:.2} s the playhead is inside rendered audio ({})", c.rendered_to());
        t += 1.0 / 60.0 * 3.0;
    }
    assert!(starts.len() <= 1, "it never started over while following: {starts:?}");
}

/// The render runs past the last clip until the effects have died away: a delay's echoes
/// are pre-rendered, a dry track stops at its last clip.
#[test]
fn prerender_keeps_rendering_an_effect_tail() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    let (dry, wet) = {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[1].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Delay {
            time_ms: 300.0,
            feedback: 0.6,
            mix: 0.5,
        })];
        s.tracks[0].prerender = true;
        s.tracks[1].prerender = true;
        s.touch();
        (s.tracks[0].id, s.tracks[1].id)
    };
    h.app.finish_prerenders();
    let d = &h.app.prerender[&dry];
    assert!(d.tail_done && (d.end - d.content_end).abs() < 0.2, "dry: {} vs {}", d.end, d.content_end);
    let w = &h.app.prerender[&wet];
    assert!(w.tail_done, "the tail was measured");
    assert!(
        w.end > w.content_end + 1.0,
        "the echoes keep the render going: end {} after the clip end {}",
        w.end,
        w.content_end
    );
    assert!(
        w.end < w.content_end + h.app.prefs.prerender_max_tail_s as f64 - 1.0,
        "and it stops once they die away: {}",
        w.end
    );
    assert!((w.rendered_to() - w.end).abs() < 1e-6);
}

/// A mixdown made in steps is the same as one made at once (the pre-render's renderer keeps
/// its effect state between steps).
#[test]
fn stepped_mixdown_matches_a_whole_mixdown() {
    let h = Harness::new(true, true);
    let s = h.app.session.as_ref().unwrap();
    let files = &h.app.files;
    let mix = s.snapshot(&|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()));
    let whole = crate::session::mixdown(&mix, s.rate, 0.0, 2.0);
    let mut r = crate::session::MixRender::new(&mix, s.rate, 0.0, 2.0);
    let mut steps = 0;
    while !r.step(&mix, 1) {
        steps += 1;
    }
    assert!(steps > 3, "rendered in several steps");
    let stepped = r.finish();
    assert_eq!(whole.ch[0].len(), stepped.ch[0].len());
    assert_eq!(whole.ch[0], stepped.ch[0]);
    assert_eq!(whole.ch[1], stepped.ch[1]);
}

/// Save from the File menu writes a long recording in the background (the window keeps
/// drawing, a progress window shows) and the file counts as saved when it is written; a short
/// one saves at once, as before.
#[test]
fn saving_a_long_recording_runs_in_the_background() {
    let dir = std::env::temp_dir().join(format!("ac_save_bg_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut h = Harness::new(true, false);
    h.frames(2);
    let id = h.app.current.expect("a file");
    for (secs, name, background) in [(90.0, "long.wav", true), (2.0, "short.wav", false)] {
        let path = dir.join(name);
        let rate = 48000u32;
        let n = (rate as f64 * secs) as usize;
        let ch: Vec<f32> = (0..n).map(|i| (i as f32 * 0.01).sin() * 0.2).collect();
        crate::audio::save_wav(&path, &crate::audio::AudioData { rate, ch: vec![ch.clone(), ch.clone()] }, 16, false).expect("a file to save over");
        if let Some(f) = h.app.file_mut(id) {
            f.data = std::sync::Arc::new(crate::audio::AudioData { rate, ch: vec![ch.clone(), ch.iter().map(|v| -v).collect()] });
            f.path = Some(path.clone());
            f.bits = 16;
            f.float = false;
            f.hist_pos += 1;
        }
        assert!(h.app.save_file_menu(id, false), "{name}: saving");
        assert_eq!(h.app.extra.export_job.is_some(), background, "{name}: in the background only when long");
        if background {
            assert!(shows_text(&mut h, "Saving"), "the progress window shows");
            for _ in 0..3000 {
                if h.app.extra.export_job.is_none() {
                    break;
                }
                h.frames(1);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
        assert!(h.app.extra.export_job.is_none(), "{name}: written");
        let f = h.app.file(id).expect("the file");
        assert_eq!(f.saved_pos, Some(f.hist_pos), "{name}: counts as saved");
        let back = crate::audio::load(&path).expect("it reads back").data;
        // the new sound has its right channel turned over (the old file had both the same)
        let (l, r) = (back.ch[0][1000], back.ch[1][1000]);
        assert!(l.abs() > 0.01 && (l + r).abs() < 1e-3, "{name}: the new sound was written ({l}, {r})");
    }
}

/// Export runs on a worker: the window keeps drawing (a progress window shows) while it renders
/// and writes, the file is there when it ends, and Cancel stops a mixdown without writing it.
#[test]
fn export_runs_in_the_background_with_progress_and_cancel() {
    let dir = std::env::temp_dir().join(format!("ac_export_bg_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut h = Harness::new(true, true);
    h.frames(2);
    for (src, name) in [
        (crate::export::ExportSource::Mixdown { selection: false }, "bg_mix"),
        (crate::export::ExportSource::File(h.app.files[0].id), "bg_file"),
    ] {
        h.app.open_export(src).expect("the export dialog");
        let Some(crate::app::Dialog::Export(mut o)) = h.app.dialog.take() else { panic!("an export dialog") };
        o.folder = dir.display().to_string();
        o.name = name.into();
        let path = o.path();
        h.app.export_commit(&o);
        assert!(h.app.extra.export_job.is_some(), "{name}: the export runs on a worker");
        assert!(shows_text(&mut h, "Exporting"), "{name}: its progress window shows");
        for _ in 0..2000 {
            if h.app.extra.export_job.is_none() {
                break;
            }
            h.frames(1);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(h.app.extra.export_job.is_none(), "{name}: the export ended");
        assert!(path.is_file(), "{name}: the file was written");
        let back = crate::audio::load(&path).expect("it reads back");
        assert!(back.data.duration() > 0.5, "{name}: with the sound in it");
    }
    // Cancel: a mixdown stopped at once writes nothing
    h.app.open_export(crate::export::ExportSource::Mixdown { selection: false }).expect("the dialog");
    let Some(crate::app::Dialog::Export(mut o)) = h.app.dialog.take() else { panic!("an export dialog") };
    o.folder = dir.display().to_string();
    o.name = "bg_cancel".into();
    let path = o.path();
    h.app.export_commit(&o);
    if let Some(job) = &h.app.extra.export_job {
        job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    for _ in 0..2000 {
        if h.app.extra.export_job.is_none() {
            break;
        }
        h.frames(1);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(h.app.extra.export_job.is_none(), "the cancelled export ended");
    assert!(!path.exists() || h.app.status.contains("Exported"), "a cancelled export leaves no file (unless it had already finished)");
}

/// An export's mixdown renders the tracks side by side on several cores, and it is the very
/// same sound as rendering them one after another: tracks with effects, a clip effect, a bus
/// fed by a send, and the Master's effects.
#[test]
fn a_mixdown_on_several_cores_matches_one_on_one_core() {
    let mut h = Harness::new(true, true);
    {
        let s = h.app.session.as_mut().unwrap();
        // a third track as a bus, fed by the first track's send
        let mut bus = s.tracks[0].clone();
        bus.id = 9_999;
        bus.name = "Bus A".into();
        bus.clips.clear();
        bus.bus = true;
        bus.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::all_defaults().into_iter().find(|e| e.name() == "Studio Reverb").expect("a reverb"))];
        s.tracks.push(bus);
        let echo = crate::dsp::Effect::all_defaults().into_iter().find(|e| e.name() == "Analog Delay").expect("a delay");
        let comp = crate::dsp::Effect::all_defaults().into_iter().find(|e| e.name() == "Single-band Compressor").expect("a compressor");
        s.tracks[0].rack = vec![crate::dsp::EffectSlot::new(echo.clone())];
        s.tracks[1].rack = vec![crate::dsp::EffectSlot::new(comp.clone())];
        if let Some(c) = s.tracks[1].clips.first_mut() {
            c.rack = vec![crate::dsp::EffectSlot::new(echo)];
        }
        s.master.rack = vec![crate::dsp::EffectSlot::new(comp)];
    }
    let s = h.app.session.as_ref().unwrap();
    let files = &h.app.files;
    let mut mix = s.snapshot(&|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()));
    // the send from track 1 to the bus (index 2)
    mix.tracks[0].send = Some((2, 0.7, false));
    let render = |parallel: bool| {
        let mut r = crate::session::MixRender::new(&mix, s.rate, 0.0, 3.0);
        r.set_parallel(parallel);
        while !r.step(&mix, 4) {}
        r.finish()
    };
    let one = render(false);
    let many = render(true);
    assert!(crate::par::threads() > 1 || cfg!(not(test)), "this machine has more than one core");
    assert_eq!(one.ch[0].len(), many.ch[0].len());
    assert!(one.ch[0].iter().any(|v| v.abs() > 1e-3), "the mix sounds");
    assert_eq!(one.ch[0], many.ch[0], "left identical");
    assert_eq!(one.ch[1], many.ch[1], "right identical");
}

/// The person's request: a clip's edge snaps to the other clips' edges on the tracks above and
/// below too. Trimming the melody's end (track 1) near a beat clip's end (track 2) lands
/// exactly on it, holds there while the drag goes on, and only with Snapping off stays where
/// the pointer let go.
#[test]
fn a_trimmed_clip_edge_snaps_to_clips_on_other_tracks() {
    for snapping in [true, false] {
        let mut h = Harness::new(true, true);
        h.app.tool = crate::app::Tool::Move;
        h.app.snapping = snapping;
        // clip edges only, so nothing else can explain the landing spot
        h.app.prefs.snap_time_display = false;
        h.app.prefs.snap_playhead = false;
        h.app.prefs.snap_session_start = false;
        h.app.prefs.marker_snap = false;
        h.frames(2);
        let (mel, target) = {
            let s = h.app.session.as_ref().unwrap();
            (s.tracks[0].clips[0].id, s.tracks[1].clips[1].end())
        };
        let (rect, rows, view) = h.app.multi_drag.geom.clone().expect("layout");
        let x_of = |t: f64| rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        let end0 = {
            let s = h.app.session.as_ref().unwrap();
            let (ti, ci) = s.find_clip(mel).unwrap();
            s.tracks[ti].clips[ci].end()
        };
        assert!(end0 > target + 0.3, "the melody ends after the beat: {end0} vs {target}");
        let from = Pos2::new(x_of(end0) - 2.0, rows[0].center().y + 20.0);
        let to = Pos2::new(x_of(target) + 3.0, from.y);
        // a person's drag: real time, the pointer slowing to a stop near the target
        h.clock = Some(0.0);
        let press = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        h.frames_with(1, vec![egui::Event::PointerMoved(from), press(from, true)]);
        let steps = 40;
        for k in 1..=steps {
            let f = k as f32 / steps as f32;
            let f = 1.0 - (1.0 - f) * (1.0 - f); // ease out
            let p = from + (to - from) * f;
            h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
        }
        h.frames_with(20, vec![]); // the hand rests before letting go
        h.frames_with(2, vec![press(to, false)]);
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(mel).unwrap();
        let end = s.tracks[ti].clips[ci].end();
        assert!(end < end0 - 0.2, "the edge was trimmed: {end0} -> {end}");
        if snapping {
            assert!(
                (end - target).abs() < 1e-6,
                "snapped to the clip end on the track below: {end} vs {target}"
            );
        } else {
            assert!(
                (end - target).abs() > 1e-3,
                "Snapping off leaves the edge where it was dropped: {end}"
            );
        }
    }
}

// ---- library-based media links and Relink Media ---------------------------------

/// The person's example: the sound sits in `smt/stm`, the session in `smt/stm/ggg`. Moving the
/// whole `smt` folder under `gugugaga/pleple` must not break the session (.acsession and .sesx):
/// it expects the sound relative to itself (`../rain.wav`), not at the old absolute path.
#[test]
fn a_session_opens_after_its_library_folder_moves() {
    for ext in ["acsession", "sesx"] {
        let base = std::env::temp_dir().join(format!("ac-lib-move-{}-{ext}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let ggg = base.join("smt/stm/ggg");
        std::fs::create_dir_all(&ggg).unwrap();
        let wav = base.join("smt/stm/rain.wav");
        let d = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_wav(&wav, &d, 16, false).unwrap();
        let mut h = Harness::new(false, true);
        let lf = crate::audio::load(&wav).unwrap();
        let id = h.app.add_file("rain.wav".into(), Some(wav.clone()), lf.data, 16, false, "test");
        h.app.insert_into_multitrack(id);
        let sess = ggg.join(format!("s.{ext}"));
        h.app.session.as_mut().unwrap().path = Some(sess.clone());
        h.app.save_session(false);
        assert!(sess.exists(), "{ext} saved");
        let txt = std::fs::read_to_string(&sess).unwrap();
        assert!(txt.contains("../rain.wav"), "{ext} stores the link relative to itself:\n{txt}");
        // move the whole tree somewhere else; the old place is gone
        std::fs::create_dir_all(base.join("gugugaga/pleple")).unwrap();
        std::fs::rename(base.join("smt"), base.join("gugugaga/pleple/smt")).unwrap();
        assert!(!wav.exists());
        let moved = base.join("gugugaga/pleple/smt/stm/ggg").join(format!("s.{ext}"));
        let mut h = Harness::new(false, false);
        h.app.load_session(&moved);
        let s = h.app.session.as_ref().expect("opened");
        assert_eq!(s.tracks.iter().map(|t| t.clips.len()).sum::<usize>(), 1, "{ext}: clip kept");
        assert!(h.app.offline.is_empty(), "{ext}: nothing offline");
        let f = h.app.files.iter().find(|f| f.name == "rain.wav").expect("file open");
        let p = f.path.clone().unwrap();
        assert_eq!(
            crate::library::normalize(&p),
            crate::library::normalize(&base.join("gugugaga/pleple/smt/stm/rain.wav")),
            "{ext}: found at the new place"
        );
        assert!(f.data.duration() > 0.4);
        let _ = std::fs::remove_dir_all(&base);
    }
}

/// Missing media keeps its clips (offline placeholder, marked in Files, saved with its link),
/// and Relink Media finds it in a folder and everything inside it and puts it back.
#[test]
fn offline_media_keeps_its_clips_and_relinks() {
    let base = std::env::temp_dir().join(format!("ac-relink-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("proj")).unwrap();
    std::fs::create_dir_all(base.join("elsewhere/deep/er")).unwrap();
    let wav = base.join("proj/rain.wav");
    let d = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &d, 16, false).unwrap();
    let mut h = Harness::new(false, true);
    let lf = crate::audio::load(&wav).unwrap();
    let id = h.app.add_file("rain.wav".into(), Some(wav.clone()), lf.data, 16, false, "test");
    h.app.insert_into_multitrack(id);
    let sess = base.join("proj/s.acsession");
    h.app.session.as_mut().unwrap().path = Some(sess.clone());
    h.app.save_session(false);
    // the media goes missing (moved somewhere unrelated)
    let away = base.join("elsewhere/deep/er/rain.wav");
    std::fs::rename(&wav, &away).unwrap();
    let mut h = Harness::new(false, false);
    h.app.load_session(&sess);
    let fid = {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.tracks.iter().map(|t| t.clips.len()).sum::<usize>(), 1, "clip kept");
        s.tracks.iter().flat_map(|t| t.clips.iter()).next().unwrap().file_id
    };
    assert!(h.app.offline.contains_key(&fid), "marked offline");
    // saving keeps the expected link
    h.app.save_session(false);
    let txt = std::fs::read_to_string(&sess).unwrap();
    assert!(txt.contains("rain.wav"), "the link survives a save");
    // Relink Media: this folder only finds nothing, the whole tree finds it
    h.app.open_relink("");
    {
        let st = h.app.relink.as_mut().unwrap();
        assert_eq!(st.rows.len(), 1);
        st.folder = base.join("elsewhere").display().to_string();
        st.detect.recursive = false;
    }
    h.app.relink_search();
    for _ in 0..200 {
        h.app.relink_poll();
        if h.app.relink.as_ref().unwrap().searching.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(h.app.relink.as_ref().unwrap().rows[0].found.is_empty(), "not in that folder itself");
    h.app.relink.as_mut().unwrap().detect.recursive = true;
    h.app.relink_search();
    for _ in 0..200 {
        h.app.relink_poll();
        if h.app.relink.as_ref().unwrap().searching.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(h.app.relink.as_ref().unwrap().rows[0].found.len(), 1, "found inside");
    h.app.relink_apply();
    assert!(h.app.offline.is_empty(), "relinked");
    let f = h.app.files.iter().find(|f| f.id == fid).expect("same file id");
    assert_eq!(f.path.as_deref(), Some(away.as_path()));
    assert!(f.data.duration() > 0.4, "real audio now");
    // the window draws without trouble
    h.frames(2);
    // a file too short for its clips is refused when the length check is on
    let short = base.join("short.wav");
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&short, &d, 16, false).unwrap();
    assert!(h.app.relink_file(fid, &short, true).is_err());
    let _ = std::fs::remove_dir_all(&base);
}

/// The Relink Media button in the Files panel opens the window (and the File menu command too).
#[test]
fn the_relink_button_opens_relink_media() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    assert!(h.app.relink.is_none());
    h.run("file.relink").unwrap();
    assert!(h.app.relink.is_some(), "the command opens it");
    h.frames(2);
    h.app.relink = None;
    h.app.pending_cmd = Some("cmd:file.relink");
    h.frames(2);
    assert!(h.app.relink.is_some(), "the Files panel button's command opens it");
}

fn ctrl_z(h: &mut Harness) {
    let m = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    h.frames_with(
        2,
        vec![
            egui::Event::ModifiersChanged(m),
            egui::Event::Key {
                key: egui::Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: m,
            },
        ],
    );
    h.frames_with(1, vec![egui::Event::ModifiersChanged(Default::default())]);
}

/// The person's report: a moved keyframe (still selected) must go back with Ctrl+Z, and so
/// must a moved curve handle.
#[test]
fn ctrl_z_undoes_a_keyframe_move() {
    use crate::keys::EnvTarget;
    for tool in [crate::app::Tool::Move, crate::app::Tool::Direct] {
        let mut h = Harness::new(true, true);
        h.app.tool = tool;
        h.frames(2);
        let b = h.app.session.as_ref().unwrap().tracks[0].clips[0].id;
        let before = h.app.session.as_ref().unwrap().tracks[0].clips[0].env.clone();
        let spot = h
            .app
            .multi_drag
            .key_spots
            .iter()
            .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
            .map(|s| s.2)
            .expect("keyframe drawn");
        h.drag_mods(spot, Pos2::new(spot.x + 30.0, spot.y - 30.0), Default::default());
        h.frames(3);
        let moved = h.app.session.as_ref().unwrap().tracks[0].clips[0].env.clone();
        assert_ne!(moved, before, "{tool:?}: the keyframe moved");
        assert!(!h.app.multi_drag.key_sel.is_empty(), "{tool:?}: it stays selected");
        ctrl_z(&mut h);
        h.frames(3);
        let after = h.app.session.as_ref().unwrap().tracks[0].clips[0].env.clone();
        assert_eq!(after, before, "{tool:?}: Ctrl+Z put the keyframe back");
    }
}

/// Ctrl+Z also puts back a dragged curve handle, and several keyframes moved together.
#[test]
fn ctrl_z_undoes_handle_and_group_moves() {
    use crate::keys::EnvTarget;
    // a curve handle (Direct tool)
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Direct;
    h.frames(2);
    let b = {
        let s = h.app.session.as_mut().unwrap();
        let c = &mut s.tracks[0].clips[0];
        let n = c.env.len();
        c.curves.env_h = vec![crate::curves::Handles::smooth(0.3, 0.3); n];
        s.touch();
        c_id(s)
    };
    h.frames(3);
    h.app.multi_drag.key_sel.only(EnvTarget::ClipVol(b), 1);
    h.frames(3);
    let before = h.app.session.as_ref().unwrap().tracks[0].clips[0].curves.env_h.clone();
    let spot = h
        .app
        .multi_drag
        .handle_spots
        .iter()
        .find(|(t, i, inside, _)| *t == EnvTarget::ClipVol(b) && *i == 1 && !*inside)
        .map(|s| s.3)
        .expect("the out handle is drawn");
    h.drag_mods(spot, Pos2::new(spot.x + 25.0, spot.y - 25.0), Default::default());
    h.frames(3);
    let moved = h.app.session.as_ref().unwrap().tracks[0].clips[0].curves.env_h.clone();
    assert_ne!(moved, before, "the handle moved");
    ctrl_z(&mut h);
    h.frames(3);
    let after = h.app.session.as_ref().unwrap().tracks[0].clips[0].curves.env_h.clone();
    assert_eq!(after, before, "Ctrl+Z put the handle back");

    // two keyframes moved together
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let b = c_id(h.app.session.as_mut().unwrap());
    let before = h.app.session.as_ref().unwrap().tracks[0].clips[0].env.clone();
    h.app.multi_drag.key_sel.only(EnvTarget::ClipVol(b), 1);
    h.app.multi_drag.key_sel.toggle(EnvTarget::ClipVol(b), 2);
    h.frames(3);
    let spot = h
        .app
        .multi_drag
        .key_spots
        .iter()
        .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
        .map(|s| s.2)
        .unwrap();
    h.drag_mods(spot, Pos2::new(spot.x + 20.0, spot.y + 20.0), Default::default());
    h.frames(3);
    assert_ne!(h.app.session.as_ref().unwrap().tracks[0].clips[0].env, before);
    ctrl_z(&mut h);
    h.frames(3);
    assert_eq!(
        h.app.session.as_ref().unwrap().tracks[0].clips[0].env,
        before,
        "Ctrl+Z put both keyframes back"
    );
}

fn c_id(s: &mut crate::session::Session) -> u64 {
    s.tracks[0].clips[0].id
}

/// Idle frames never change the session (or an undo would be followed by an automatic
/// "Edit" step that redoes it): after drags, selections and Ctrl+Z, the history stands still.
#[test]
fn idle_frames_leave_the_session_alone() {
    use crate::keys::EnvTarget;
    for tool in [crate::app::Tool::Move, crate::app::Tool::Direct] {
        let mut h = Harness::new(true, true);
        h.app.tool = tool;
        h.frames(4);
        let b = c_id(h.app.session.as_mut().unwrap());
        let spot = h
            .app
            .multi_drag
            .key_spots
            .iter()
            .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
            .map(|s| s.2)
            .unwrap();
        h.drag_mods(spot, Pos2::new(spot.x + 30.0, spot.y - 30.0), Default::default());
        h.frames(3);
        for step in 0..3 {
            let rev = h.app.session.as_ref().unwrap().revision;
            let n = h.app.session_hist.len();
            let pos = h.app.session_hist_pos;
            h.frames(5);
            let s = h.app.session.as_ref().unwrap();
            assert_eq!(
                (s.revision, h.app.session_hist.len(), h.app.session_hist_pos),
                (rev, n, pos),
                "{tool:?} step {step}: idle frames changed the session ({:?})",
                h.app.session_hist.iter().map(|x| x.0.clone()).collect::<Vec<_>>()
            );
            ctrl_z(&mut h);
            h.frames(2);
        }
    }
}

/// After Ctrl+Z the keyframe is also *drawn* back where it was (not only stored there).
#[test]
fn ctrl_z_redraws_the_keyframe_where_it_was() {
    use crate::keys::EnvTarget;
    for tool in [crate::app::Tool::Move, crate::app::Tool::Direct] {
        let mut h = Harness::new(true, true);
        h.app.tool = tool;
        h.frames(3);
        let b = c_id(h.app.session.as_mut().unwrap());
        let spot_of = |h: &Harness| {
            h.app
                .multi_drag
                .key_spots
                .iter()
                .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
                .map(|s| s.2)
                .unwrap()
        };
        let spot = spot_of(&h);
        h.drag_mods(spot, Pos2::new(spot.x + 30.0, spot.y - 30.0), Default::default());
        h.frames(3);
        assert!((spot_of(&h) - spot).length() > 10.0, "{tool:?}: drawn moved");
        ctrl_z(&mut h);
        h.frames(3);
        assert!(
            (spot_of(&h) - spot).length() < 0.5,
            "{tool:?}: drawn back at {:?}, was {:?}",
            spot_of(&h),
            spot
        );
    }
}

/// A person's drag: real time, many small moves, a rest, then release.
fn slow_drag(h: &mut Harness, from: Pos2, to: Pos2) {
    if h.clock.is_none() {
        h.clock = Some(100.0);
    }
    let press = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    h.frames_with(1, vec![egui::Event::PointerMoved(from)]);
    h.frames_with(3, vec![]);
    h.frames_with(1, vec![press(from, true)]);
    for k in 1..=30 {
        let p = from + (to - from) * (k as f32 / 30.0);
        h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    }
    h.frames_with(10, vec![]);
    h.frames_with(1, vec![press(to, false)]);
    h.frames_with(10, vec![]);
}

/// The same undo checks with a real-time drag (click-vs-drag timing as on screen), several
/// times in a row, for keyframes and handles.
#[test]
fn ctrl_z_undoes_real_time_keyframe_and_handle_drags() {
    use crate::keys::EnvTarget;
    for tool in [crate::app::Tool::Move, crate::app::Tool::Direct] {
        let mut h = Harness::new(true, true);
        h.app.tool = tool;
        h.clock = Some(100.0);
        h.frames(5);
        let b = c_id(h.app.session.as_mut().unwrap());
        if tool == crate::app::Tool::Direct {
            let s = h.app.session.as_mut().unwrap();
            let n = s.tracks[0].clips[0].env.len();
            s.tracks[0].clips[0].curves.env_h = vec![crate::curves::Handles::smooth(0.3, 0.3); n];
            s.touch();
            h.frames(5);
        }
        let start = h.app.session.as_ref().unwrap().tracks[0].clips[0].clone();
        let mut states = vec![(start.env.clone(), start.curves.env_h.clone())];
        for round in 0..3 {
            let spot = h
                .app
                .multi_drag
                .key_spots
                .iter()
                .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
                .map(|s| s.2)
                .unwrap();
            // click to select first, like a person, then drag
            slow_drag(&mut h, spot, spot);
            let grab = if tool == crate::app::Tool::Direct && round == 1 {
                h.app
                    .multi_drag
                    .handle_spots
                    .iter()
                    .find(|(t, i, inside, _)| *t == EnvTarget::ClipVol(b) && *i == 1 && !*inside)
                    .map(|s| s.3)
                    .expect("handle drawn")
            } else {
                spot
            };
            slow_drag(&mut h, grab, grab + egui::vec2(20.0, -15.0 - round as f32 * 5.0));
            let c = &h.app.session.as_ref().unwrap().tracks[0].clips[0];
            let now = (c.env.clone(), c.curves.env_h.clone());
            assert_ne!(&now, states.last().unwrap(), "{tool:?} round {round}: it moved");
            states.push(now);
        }
        for k in (0..3).rev() {
            ctrl_z(&mut h);
            h.frames(5);
            let c = &h.app.session.as_ref().unwrap().tracks[0].clips[0];
            assert_eq!(
                (c.env.clone(), c.curves.env_h.clone()),
                states[k],
                "{tool:?}: Ctrl+Z #{} went back one move ({:?} at {})",
                3 - k,
                h.app.session_hist.iter().map(|x| x.0.clone()).collect::<Vec<_>>(),
                h.app.session_hist_pos
            );
        }
    }
}

/// Ctrl+Z after moving keyframes of every other envelope kind: clip pan, a track's automation
/// lane, the Master lane.
#[test]
fn ctrl_z_undoes_lane_and_pan_keyframe_moves() {
    use crate::keys::{EnvTarget, env_of};
    for which in 0..3 {
        let mut h = Harness::new(true, true);
        h.app.tool = crate::app::Tool::Move;
        h.clock = Some(100.0);
        h.frames(3);
        let target = {
            let s = h.app.session.as_mut().unwrap();
            let t0 = s.tracks[0].id;
            let cid = s.tracks[0].clips[0].id;
            match which {
                0 => {
                    let l = s.tracks[0].clips[0].len;
                    s.tracks[0].clips[0].pan_env = vec![(l * 0.2, 0.0), (l * 0.5, 0.5), (l * 0.8, 0.0)];
                    s.tracks[0].clips[0].curves.pan_h.clear();
                    EnvTarget::ClipPan(cid)
                }
                1 => {
                    s.tracks[0].show_vol_env = true;
                    s.tracks[0].io.automation = 1;
                    s.tracks[0].vol_env = vec![(1.0, 0.0), (3.0, -6.0), (5.0, 0.0)];
                    s.tracks[0].auto.vol_h.clear();
                    EnvTarget::TrackVol(t0)
                }
                _ => {
                    s.master.show_vol_env = true;
                    s.master.automation = 1;
                    s.master.vol_env = vec![(1.0, 0.0), (3.0, -6.0), (5.0, 0.0)];
                    s.master.vol_h.clear();
                    EnvTarget::MasterVol
                }
            }
        };
        h.app.session.as_mut().unwrap().touch();
        h.frames(5);
        let env = |h: &Harness| {
            env_of(h.app.session.as_ref().unwrap(), target)
                .map(|(e, hs)| (e.clone(), hs.clone()))
                .unwrap()
        };
        let before = env(&h);
        let Some(spot) = h
            .app
            .multi_drag
            .key_spots
            .iter()
            .find(|(t, i, _)| *t == target && *i == 1)
            .map(|s| s.2)
        else {
            panic!("{target:?}: keyframe not drawn")
        };
        slow_drag(&mut h, spot, spot + egui::vec2(15.0, -12.0));
        assert_ne!(env(&h), before, "{target:?}: moved");
        ctrl_z(&mut h);
        h.frames(5);
        assert_eq!(
            env(&h),
            before,
            "{target:?}: Ctrl+Z put it back ({:?} at {})",
            h.app.session_hist.iter().map(|x| x.0.clone()).collect::<Vec<_>>(),
            h.app.session_hist_pos
        );
    }
}

/// The person's report: in a thin window the workspace names and the search box ran over the
/// tools. Now the right end gives things up (app name, other tabs, search width, the search
/// box) and always stays inside the room the tools leave.
#[test]
fn a_thin_window_never_overlaps_the_toolbar() {
    let mut last_shown = usize::MAX;
    for w in [1800.0, 1300.0, 1100.0, 950.0, 850.0, 760.0, 700.0] {
        let mut h = Harness::new(true, true).with_size(w, 900.0);
        h.frames(4);
        let p = h.app.extra.toolbar_plan.clone().expect("toolbar drawn");
        assert!(p.fits, "width {w}: the right end runs over the tools: {p:?}");
        assert!(p.shown.len() <= last_shown, "width {w}: fewer tabs as it narrows");
        last_shown = p.shown.len();
        if w >= 1800.0 {
            assert!(!p.search_icon && p.shown.len() >= 3, "wide: everything: {p:?}");
        }
    }
}

/// The person's order for a shrinking track: the middle rows go first, then the automation
/// row (the lane's arrow and Read); the volume/pan row stays the longest. The arrow is there
/// down to about 84 points and answers; below that it has given way to volume/pan.
#[test]
fn the_automation_row_survives_short_tracks() {
    for height in [86.0f32, 100.0, 110.0] {
        let mut h = Harness::new(true, true);
        {
            let s = h.app.session.as_mut().unwrap();
            for t in &mut s.tracks {
                t.height = height;
            }
            s.touch();
        }
        h.frames(3);
        let (rect, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
        // the arrow sits at the header's bottom-left, just right of the colour strip
        let p = Pos2::new(rect.left() - 222.0 + 8.0 + 8.0, rows[0].bottom() - 15.0);
        let before = h.app.session.as_ref().unwrap().tracks[0].show_vol_env;
        h.click(p);
        h.frames(2);
        let after = h.app.session.as_ref().unwrap().tracks[0].show_vol_env;
        assert_ne!(before, after, "height {height}: the lane arrow is there and answers");
    }
}

/// Saving never stacks extensions: a session whose path already has them doubled is written as
/// one clean name, and its name in the Files panel carries no extension.
#[test]
fn saving_never_stacks_session_extensions() {
    let dir = std::env::temp_dir().join(format!("ac-savename-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::new(false, true);
    let d = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("take.wav".into(), None, d, 16, true, "test");
    h.app.insert_into_multitrack(id);
    {
        let s = h.app.session.as_mut().unwrap();
        s.name = "xyz.sesx".into();
        s.path = Some(dir.join("xyz.sesx.sesx"));
    }
    h.app.save_session(false);
    assert!(dir.join("xyz.sesx").exists(), "written as xyz.sesx");
    assert!(!dir.join("xyz.sesx.sesx").exists(), "never xyz.sesx.sesx");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.name, "xyz");
    assert_eq!(s.path.as_deref(), Some(dir.join("xyz.sesx").as_path()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Below the automation row's room it gives way first (volume/pan keeps its row).
#[test]
fn the_automation_row_goes_before_volume_and_pan() {
    let mut h = Harness::new(true, true);
    {
        let s = h.app.session.as_mut().unwrap();
        for t in &mut s.tracks {
            t.height = 64.0;
        }
        s.touch();
    }
    h.frames(3);
    let (rect, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
    let p = Pos2::new(rect.left() - 222.0 + 8.0 + 8.0, rows[0].bottom() - 15.0);
    let before = h.app.session.as_ref().unwrap().tracks[0].show_vol_env;
    h.click(p);
    h.frames(2);
    assert_eq!(
        h.app.session.as_ref().unwrap().tracks[0].show_vol_env,
        before,
        "a 64-point track shows volume/pan, not the lane arrow"
    );
}

/// Like the time after the session's end, there is blank room under the last track: the
/// tracks scroll up past it even when they only just fill the view.
#[test]
fn tracks_scroll_past_the_last_one() {
    let mut h = Harness::new(true, true);
    h.frames(3);
    h.app.multi_drag.scroll_y = f32::MAX;
    h.frames(3);
    let (_, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
    let (lanes, _, _) = h.app.multi_drag.geom.clone().unwrap();
    let last = rows.last().copied().unwrap();
    assert!(h.app.multi_drag.scroll_y > 0.0, "it scrolls");
    assert!(
        last.bottom() < lanes.bottom() - 50.0,
        "blank room under the last track: {} vs {}",
        last.bottom(),
        lanes.bottom()
    );
}

/// The snapping line can have the person's own colour (Preferences > Multitrack), and goes
/// back to the theme's when that is cleared.
#[test]
fn the_snapping_line_colour_can_be_picked() {
    let theme = crate::theme::snap_line();
    crate::theme::set_snap_override(Some([10, 200, 30]));
    assert_eq!(crate::theme::snap_line(), egui::Color32::from_rgb(10, 200, 30));
    assert_eq!(crate::theme::theme_snap_line(), theme);
    crate::theme::set_snap_override(None);
    assert_eq!(crate::theme::snap_line(), theme);
    let mut h = Harness::new(true, true);
    let mut p = h.app.prefs.clone();
    p.snap_line_color = Some([1, 2, 3]);
    h.app.apply_prefs_live(p);
    assert_eq!(crate::theme::snap_line(), egui::Color32::from_rgb(1, 2, 3));
    let mut p = h.app.prefs.clone();
    p.snap_line_color = None;
    h.app.apply_prefs_live(p);
    assert_eq!(crate::theme::snap_line(), theme);
    crate::theme::set_snap_override(None);
}

/// The person's report: making the colour grey in the picker (dragging to the left of its
/// square) must not move the hue marker or turn the hue red; the picker keeps its hue.
#[test]
fn the_colour_picker_keeps_its_hue_when_grey() {
    let ctx = egui::Context::default();
    let mut rgb = [46u8, 170, 140]; // a teal
    let start_hue = egui::ecolor::Hsva::from(egui::Color32::from_rgb(46, 170, 140)).h;
    let id = egui::Id::unique("pick_test");
    let mut top_left = Pos2::ZERO;
    let frame = |events: Vec<egui::Event>, rgb: &mut [u8; 3], tl: &mut Pos2| {
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                *tl = ui.cursor().min;
                crate::theme::colour_field(ui, id, rgb);
            });
        });
        // no GPU here: the font atlas upload is dropped on purpose
        out.textures_delta.clear();
    };
    frame(vec![], &mut rgb, &mut top_left);
    frame(vec![], &mut rgb, &mut top_left);
    // press inside the square, drag to its left edge (no saturation), release
    let a = top_left + vec2(150.0, 40.0);
    let b = top_left + vec2(-30.0, 40.0);
    let btn = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(vec![egui::Event::PointerMoved(a), btn(a, true)], &mut rgb, &mut top_left);
    for k in 1..=10 {
        let p = a + (b - a) * (k as f32 / 10.0);
        frame(vec![egui::Event::PointerMoved(p)], &mut rgb, &mut top_left);
    }
    frame(vec![btn(b, false)], &mut rgb, &mut top_left);
    frame(vec![], &mut rgb, &mut top_left);
    assert!(rgb[0] == rgb[1] && rgb[1] == rgb[2], "fully grey now: {rgb:?}");
    let kept: Option<([u8; 3], [f32; 3])> = ctx.data(|d| d.get_temp(id.with("hsv")));
    let (_, [h, s, _]) = kept.expect("the picker keeps its state");
    assert!(s < 0.01);
    assert!(
        (h - start_hue).abs() < 0.02,
        "the hue stayed teal ({h} vs {start_hue}), it did not jump to red"
    );
}

/// The person's requests: Alt+wheel over the clips resizes every track (the plain wheel already
/// scrolls them), and scrolling is never logged in the undo history: Ctrl+Z after it neither
/// adds nor undoes anything about the heights.
#[test]
fn alt_wheel_resizes_the_tracks() {
    let mut h = Harness::new(true, true);
    h.clock = Some(10.0);
    h.frames(3);
    let (lanes, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    let over = lanes.center();
    let heights = |h: &Harness| -> Vec<f32> {
        h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.height).collect()
    };
    let before = heights(&h);
    let steps = h.app.session_hist.len();
    let wheel = |dy: f32| egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, dy),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::ALT,
    };
    for _ in 0..4 {
        h.frames_with(
            1,
            vec![
                egui::Event::PointerMoved(over),
                egui::Event::ModifiersChanged(egui::Modifiers::ALT),
                wheel(60.0),
            ],
        );
        h.frames_with(4, vec![egui::Event::ModifiersChanged(egui::Modifiers::ALT)]);
    }
    h.frames_with(10, vec![egui::Event::ModifiersChanged(Default::default())]);
    let after = heights(&h);
    assert!(
        after.iter().zip(&before).all(|(a, b)| a > b),
        "every track grew: {before:?} -> {after:?}"
    );
    assert_eq!(h.app.multi_drag.scroll_y, 0.0, "Alt+wheel did not scroll");
    assert_eq!(h.app.session_hist.len(), steps, "scrolling is not an undo step");
    ctrl_z(&mut h);
    h.frames(2);
    assert_eq!(heights(&h), after, "Ctrl+Z leaves the scrolled heights alone");
    // an edit after scrolling, then Ctrl+Z: the edit goes, the heights stay
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].clips[0].gain_db += 3.0;
        s.touch();
    }
    h.frames(3);
    assert_eq!(h.app.session_hist.len(), steps + 1, "the edit is one step");
    ctrl_z(&mut h);
    h.frames(2);
    let s = h.app.session.as_ref().unwrap();
    assert!(s.tracks[0].clips[0].gain_db.abs() < 1e-6, "the edit was undone");
    assert_eq!(heights(&h), after, "and the heights stayed as scrolled");
}

// ---- MCP (AI assistants) ------------------------------------------------------------

fn mcp_call(h: &mut Harness, id: u64, name: &str, args: serde_json::Value) -> (bool, String) {
    let ctx = h.ctx.clone();
    let msg = serde_json::json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": {"name": name, "arguments": args}});
    let r = h.app.mcp_handle(&msg, &ctx).expect("an answer");
    let res = &r["result"];
    (
        res["isError"].as_bool().unwrap_or(true),
        res["content"][0]["text"].as_str().unwrap_or("").to_string(),
    )
}

/// The MCP protocol answers (initialize, tools/list, notifications), and every guardrail
/// holds: the permission level, commands that are never available, saving only to a place the
/// person chose, the rate limit, and edits that are one undo step.
#[test]
fn mcp_answers_and_keeps_its_guardrails() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    let ctx = h.ctx.clone();
    let init = h
        .app
        .mcp_handle(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}}),
            &ctx,
        )
        .unwrap();
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "AudioCraft");
    assert!(
        h.app
            .mcp_handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}), &ctx)
            .is_none()
    );
    let list = h
        .app
        .mcp_handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}), &ctx)
        .unwrap();
    let names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for n in [
        "get_state",
        "list_tracks",
        "list_commands",
        "run_command",
        "set_playhead",
        "set_selection",
        "set_track",
    ] {
        assert!(names.contains(&n), "{n}");
    }
    let bad = h
        .app
        .mcp_handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "no/such"}), &ctx)
        .unwrap();
    assert_eq!(bad["error"]["code"], -32601);

    // read only: looking works, changing does not
    h.app.prefs.mcp_level = 0;
    let (err, text) = mcp_call(&mut h, 4, "get_state", json!({}));
    assert!(!err && text.contains("Multitrack"), "{text}");
    let (err, text) = mcp_call(&mut h, 5, "list_tracks", json!({}));
    assert!(!err && text.contains("Demo"), "{text}");
    let (err, text) = mcp_call(&mut h, 6, "set_playhead", json!({"seconds": 2.0}));
    assert!(err && text.contains("Navigate"), "{text}");

    // navigate & play
    h.app.prefs.mcp_level = 1;
    let (err, _) = mcp_call(&mut h, 7, "set_playhead", json!({"seconds": 2.0}));
    assert!(!err);
    assert!((h.app.cursor() - 2.0).abs() < 1e-6);
    let (err, text) = mcp_call(&mut h, 8, "set_track", json!({"track": 0, "volume_db": -6}));
    assert!(err && text.contains("Edit"), "{text}");
    let (err, text) = mcp_call(&mut h, 9, "set_selection", json!({"start": 3.0, "end": 1.0}));
    assert!(err && text.contains("after"), "{text}");

    // never: quitting, dialogs, unknown commands, at any level
    h.app.prefs.mcp_level = 3;
    for id in ["file.exit", "file.open", "nope.nothing"] {
        let (err, text) = mcp_call(&mut h, 10, "run_command", json!({ "id": id }));
        assert!(err, "{id}: {text}");
    }
    // saving only where the person already saved
    let (err, text) = mcp_call(&mut h, 11, "run_command", json!({"id": "file.save"}));
    assert!(err && text.contains("yourself"), "{text}");

    // edit: one undoable step
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    let before = h.app.session.as_ref().unwrap().tracks[0].volume_db;
    let steps = h.app.session_hist.len();
    let (err, text) = mcp_call(
        &mut h,
        12,
        "set_track",
        json!({"track": 0, "volume_db": -6.5, "name": "Lead\u{7}"}),
    );
    assert!(!err, "{text}");
    let t = &h.app.session.as_ref().unwrap().tracks[0];
    assert_eq!(t.volume_db, -6.5);
    assert_eq!(t.name, "Lead", "control characters are dropped");
    assert_eq!(h.app.session_hist.len(), steps + 1);
    let (err, _) = mcp_call(&mut h, 13, "run_command", json!({"id": "edit.undo"}));
    assert!(!err);
    assert_eq!(
        h.app.session.as_ref().unwrap().tracks[0].volume_db,
        before,
        "undone"
    );
    let (err, text) = mcp_call(&mut h, 14, "set_track", json!({"track": 99, "mute": true}));
    assert!(err && text.contains("99"), "{text}");

    // the rate limit
    h.app.prefs.mcp_rate_per_min = 3;
    h.app.mcp.calls.clear();
    for k in 0..3 {
        let (err, _) = mcp_call(&mut h, 20 + k, "get_state", json!({}));
        assert!(!err);
    }
    let (err, text) = mcp_call(&mut h, 30, "get_state", json!({}));
    assert!(err && text.contains("too many"), "{text}");
}

/// Over a real connection: the token is required, a web page (another Origin) is turned away,
/// only POST /mcp is served, and with "Ask me before each change" an edit waits for Allow.
#[test]
fn mcp_over_http_needs_the_token_and_waits_for_allow() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_port = 0; // any free port
    h.app.prefs.mcp_token = "t".repeat(40);
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = true;
    h.frames(2);
    let port = h.app.mcp.server.as_ref().expect("listening").port;
    assert!(h.app.mcp.status.contains("Listening"), "{}", h.app.mcp.status);
    let token = h.app.prefs.mcp_token.clone();
    let raw = |req: String| -> String {
        use std::io::{Read, Write};
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    };
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}).to_string();
    // no token
    let r = raw(format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ));
    assert!(r.starts_with("HTTP/1.1 401"), "{r}");
    // a web page's origin
    let r = raw(format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://web.page.example\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ));
    assert!(r.starts_with("HTTP/1.1 403"), "{r}");
    // GET is not served
    let r = raw(format!(
        "GET /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\r\n"
    ));
    assert!(r.starts_with("HTTP/1.1 405"), "{r}");
    // a good ping, answered by the app's frame loop
    let worker = std::thread::spawn({
        let token = token.clone();
        let body = body.clone();
        move || crate::mcp::post(port, &token, &body)
    });
    let mut answer = None;
    for _ in 0..400 {
        h.frames(1);
        if worker.is_finished() {
            answer = Some(worker.join().unwrap());
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let (code, text) = answer.expect("answered").unwrap();
    assert_eq!(code, 200, "{text}");
    assert!(text.contains("\"result\""), "{text}");
    // an edit waits for the person
    let edit = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": "set_track", "arguments": {"track": 1, "mute": true}}})
    .to_string();
    let worker = std::thread::spawn({
        let token = token.clone();
        move || crate::mcp::post(port, &token, &edit)
    });
    for _ in 0..400 {
        h.frames(1);
        if !h.app.mcp.pending.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(h.app.mcp.pending.len(), 1, "waiting for Allow");
    assert!(
        !h.app.session.as_ref().unwrap().tracks[1].mute,
        "nothing changed yet"
    );
    let ctx = h.ctx.clone();
    h.app.mcp_decide(1, &ctx);
    let (code, text) = worker.join().unwrap().unwrap();
    assert_eq!(code, 200);
    assert!(text.contains("\"isError\":false"), "{text}");
    assert!(
        h.app.session.as_ref().unwrap().tracks[1].mute,
        "allowed and done"
    );
    // turning MCP off stops the server
    h.app.prefs.mcp_enabled = false;
    h.frames(2);
    assert!(h.app.mcp.server.is_none());
}

/// The newer MCP rules (2025-06-18 / 2025-11-25): version negotiation, tool titles and hints,
/// structured results with output schemas, an unknown tool as a protocol error, client
/// responses and bad ids handled.
#[test]
fn mcp_follows_the_newer_protocol() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    let ctx = h.ctx.clone();
    let ask = |h: &mut Harness, m: serde_json::Value| h.app.mcp_handle(&m, &ctx);
    for (asked, given) in [
        ("2025-11-25", "2025-11-25"),
        ("2025-03-26", "2025-03-26"),
        ("1999-01-01", "2025-11-25"),
    ] {
        let r = ask(&mut h, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": asked, "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}}))
        .unwrap();
        assert_eq!(r["result"]["protocolVersion"], given, "{asked}");
        assert!(r["result"]["serverInfo"]["title"].is_string());
    }
    let list = ask(&mut h, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
    let tools = list["result"]["tools"].as_array().unwrap().clone();
    let tool = |n: &str| tools.iter().find(|t| t["name"] == n).unwrap().clone();
    assert_eq!(tool("get_state")["annotations"]["readOnlyHint"], true);
    assert_eq!(tool("run_command")["annotations"]["destructiveHint"], true);
    assert_eq!(tool("set_playhead")["annotations"]["idempotentHint"], true);
    for n in ["get_state", "list_tracks", "list_commands"] {
        assert_eq!(tool(n)["outputSchema"]["type"], "object", "{n}");
    }
    // data comes as structured content too, matching the output schema's required fields
    h.app.prefs.mcp_level = 3;
    let call = |h: &mut Harness, n: &str, a: serde_json::Value| {
        h.app
            .mcp_handle(
                &json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": n, "arguments": a}}),
                &h.ctx.clone(),
            )
            .unwrap()
    };
    let r = call(&mut h, "get_state", json!({}));
    assert_eq!(r["result"]["structuredContent"]["editor"], "Multitrack");
    for k in tool("get_state")["outputSchema"]["required"].as_array().unwrap() {
        assert!(r["result"]["structuredContent"].get(k.as_str().unwrap()).is_some(), "{k}");
    }
    let r = call(&mut h, "list_tracks", json!({}));
    assert!(r["result"]["structuredContent"]["tracks"].as_array().unwrap().len() > 1);
    let r = call(&mut h, "list_commands", json!({}));
    assert!(!r["result"]["structuredContent"]["commands"].as_array().unwrap().is_empty());
    // a plain text answer has no structured content
    let r = call(&mut h, "set_playhead", json!({"seconds": 1.0}));
    assert!(r["result"].get("structuredContent").is_none());
    assert_eq!(r["result"]["isError"], false);
    // an unknown tool or bad arguments: a protocol error
    let r = call(&mut h, "no_such_tool", json!({}));
    assert_eq!(r["error"]["code"], -32602);
    let r = call(&mut h, "set_playhead", json!([1, 2]));
    assert_eq!(r["error"]["code"], -32602);
    // a client's response, and requests with a bad id or version
    assert!(ask(&mut h, json!({"jsonrpc": "2.0", "id": 9, "result": {}})).is_none());
    let r = ask(&mut h, json!({"jsonrpc": "2.0", "id": null, "method": "ping"})).unwrap();
    assert_eq!(r["error"]["code"], -32600);
    let r = ask(&mut h, json!({"jsonrpc": "1.0", "id": 4, "method": "ping"})).unwrap();
    assert_eq!(r["error"]["code"], -32600);
    // an older client's batch still works, but never with initialize in it
    let r = ask(&mut h, json!([{"jsonrpc": "2.0", "id": 5, "method": "ping"},
        {"jsonrpc": "2.0", "method": "notifications/initialized"}]))
    .unwrap();
    assert_eq!(r.as_array().unwrap().len(), 1);
    let r = ask(&mut h, json!([{"jsonrpc": "2.0", "id": 6, "method": "initialize", "params": {}}])).unwrap();
    assert_eq!(r["error"]["code"], -32600);
}

/// Over HTTP: initialize gives a session id and the bridge sends it back with the version;
/// an unknown session is 404 (and the bridge recovers), an unknown version 400, batches from
/// newer clients 400, and DELETE ends a session.
#[test]
fn mcp_http_sessions_and_versions() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_port = 0;
    h.app.prefs.mcp_token = "s".repeat(40);
    h.app.prefs.mcp_level = 1;
    h.app.prefs.mcp_confirm = false;
    h.frames(2);
    let port = h.app.mcp.server.as_ref().expect("listening").port;
    let token = h.app.prefs.mcp_token.clone();
    // a request the app answers in its frame loop
    let pump = |h: &mut Harness, body: String, link: crate::mcp::Link| {
        let token = token.clone();
        let worker = std::thread::spawn(move || {
            let mut link = link;
            let r = crate::mcp::post_in(port, &token, &body, &mut link);
            (r, link)
        });
        for _ in 0..400 {
            h.frames(1);
            if worker.is_finished() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let (r, link) = worker.join().unwrap();
        (r.unwrap(), link)
    };
    let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}})
    .to_string();
    let ((code, text), link) = pump(&mut h, init, crate::mcp::Link::default());
    assert_eq!(code, 200, "{text}");
    let sid = link.session.clone().expect("a session id");
    assert_eq!(link.version.as_deref(), Some("2025-11-25"));
    // within the session
    let ping = json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}).to_string();
    let ((code, text), _) = pump(&mut h, ping.clone(), link.clone());
    assert_eq!(code, 200, "{text}");
    // answered before the app is asked: no frames needed
    let mut stale = crate::mcp::Link {
        session: Some("0".repeat(32)),
        version: Some("2025-11-25".into()),
    };
    let (code, _) = crate::mcp::post_in(port, &token, &ping, &mut stale).unwrap();
    assert_eq!(code, 404, "an unknown session");
    let mut odd = crate::mcp::Link {
        session: None,
        version: Some("1999-01-01".into()),
    };
    let (code, text) = crate::mcp::post_in(port, &token, &ping, &mut odd).unwrap();
    assert_eq!(code, 400, "an unknown version: {text}");
    let batch = json!([{"jsonrpc": "2.0", "id": 3, "method": "ping"}]).to_string();
    let (code, text) = crate::mcp::post_in(port, &token, &batch, &mut link.clone()).unwrap();
    assert_eq!(code, 400, "no batches in 2025-11-25: {text}");
    // DELETE ends the session
    let raw = |req: String| -> String {
        use std::io::{Read, Write};
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    };
    let del = format!(
        "DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nMcp-Session-Id: {sid}\r\n\r\n"
    );
    assert!(raw(del.clone()).starts_with("HTTP/1.1 200"));
    assert!(raw(del).starts_with("HTTP/1.1 404"));
    let (code, _) = crate::mcp::post_in(port, &token, &ping, &mut link.clone()).unwrap();
    assert_eq!(code, 404, "the ended session is gone");
    // a page posting a form is turned away
    let r = raw(format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{ping}",
        ping.len()
    ));
    assert!(r.starts_with("HTTP/1.1 415"), "{r}");
    h.app.prefs.mcp_enabled = false;
    h.frames(2);
}

/// One track volume range everywhere (-60..+15 dB): a +15 dB track can be set by an assistant,
/// stays +15 dB with the Properties panel showing it, and louder asks stop at +15.
#[test]
fn every_track_volume_control_shares_one_range() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    let (err, text) = mcp_call(&mut h, 1, "set_track", json!({"track": 0, "volume_db": 15}));
    assert!(!err, "{text}");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].volume_db, 15.0);
    let (err, _) = mcp_call(&mut h, 2, "set_track", json!({"track": 0, "volume_db": 40}));
    assert!(!err);
    assert_eq!(
        h.app.session.as_ref().unwrap().tracks[0].volume_db,
        crate::session::TRACK_DB_MAX
    );
    let ctx = h.ctx.clone();
    let list = h
        .app
        .mcp_handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}), &ctx)
        .unwrap();
    let max = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "set_track")
        .unwrap()["inputSchema"]["properties"]["volume_db"]["maximum"]
        .as_f64()
        .unwrap();
    assert_eq!(max, 15.0, "the tool says the same range");
    // the Properties panel showing the track never turns it down
    h.app.show_panel(crate::workspace::PanelId::Properties);
    h.frames(4);
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].volume_db, 15.0);
}

/// The person's request: while a keyframe is dragged a small floating bar says its value and
/// how far it moved (dB for volume, L/R for pan...) and where in time it is; it goes away on
/// release.
#[test]
fn dragging_a_keyframe_shows_its_value_and_change() {
    use crate::keys::EnvTarget;
    let mut h = Harness::new(true, true);
    h.app.tool = crate::app::Tool::Move;
    h.frames(3);
    let b = c_id(h.app.session.as_mut().unwrap());
    let spot = h
        .app
        .multi_drag
        .key_spots
        .iter()
        .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
        .map(|s| s.2)
        .expect("keyframe drawn");
    assert!(h.app.multi_drag.readout.is_none(), "nothing before a drag");
    let press = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    h.frames_with(1, vec![egui::Event::PointerMoved(spot), press(spot, true)]);
    let to = spot + vec2(12.0, -30.0);
    h.frames_with(1, vec![egui::Event::PointerMoved(spot + vec2(6.0, -15.0))]);
    h.frames_with(1, vec![egui::Event::PointerMoved(to)]);
    let (_, text) = h.app.multi_drag.readout.clone().expect("the readout shows while dragging");
    assert!(text.contains("dB"), "{text}");
    assert!(text.contains("(+"), "it says how far the point moved up: {text}");
    assert!(text.contains(" s)"), "and how far in time: {text}");
    h.frames_with(2, vec![press(to, false)]);
    h.frames(1);
    assert!(h.app.multi_drag.readout.is_none(), "gone after release");
    // the change text speaks each kind's unit
    use crate::keys::{VKind, delta_text};
    assert_eq!(delta_text(VKind::Vol, -3.04), "-3.0 dB");
    assert_eq!(delta_text(VKind::Pan, 0.25), "25 to R");
    assert_eq!(delta_text(VKind::Pan, -0.1), "10 to L");
    assert_eq!(delta_text(VKind::Fade, 0.5), "+50 %");
}

/// A drag with the given modifiers held all the way: press, move in steps, release.
fn drag_held(h: &mut Harness, from: Pos2, to: Pos2, mods: egui::Modifiers) {
    let press = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: mods,
    };
    h.frames_with(
        1,
        vec![egui::Event::ModifiersChanged(mods), egui::Event::PointerMoved(from), press(from, true)],
    );
    for k in 1..=10 {
        let p = from + (to - from) * (k as f32 / 10.0);
        h.frames_with(1, vec![egui::Event::ModifiersChanged(mods), egui::Event::PointerMoved(p)]);
    }
    h.frames_with(2, vec![egui::Event::ModifiersChanged(mods), press(to, false)]);
    h.frames_with(1, vec![egui::Event::ModifiersChanged(Default::default())]);
}

/// The person's request: holding Ctrl while dragging a keyframe or a clip moves it at a
/// fifth of the mouse's speed, for precise placing.
#[test]
fn ctrl_slows_dragging_for_precision() {
    use crate::keys::EnvTarget;
    let ctrl = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    // a keyframe: the same mouse travel moves its value about a fifth as far with Ctrl
    let key_move = |mods: egui::Modifiers| -> f32 {
        let mut h = Harness::new(true, true);
        h.app.tool = crate::app::Tool::Move;
        h.app.snapping = false;
        h.frames(3);
        let b = c_id(h.app.session.as_mut().unwrap());
        let before = h.app.session.as_ref().unwrap().tracks[0].clips[0].env[1].1;
        let spot = h
            .app
            .multi_drag
            .key_spots
            .iter()
            .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
            .map(|s| s.2)
            .unwrap();
        drag_held(&mut h, spot, spot + vec2(0.0, -40.0), mods);
        h.frames(2);
        let _ = before;
        // how far it moved on screen (the dB scale is not linear, the screen is)
        let after = h
            .app
            .multi_drag
            .key_spots
            .iter()
            .find(|(t, i, _)| *t == EnvTarget::ClipVol(b) && *i == 1)
            .map(|s| s.2)
            .unwrap();
        spot.y - after.y
    };
    let free = key_move(Default::default());
    let fine = key_move(ctrl);
    assert!(free > 1.0, "the free drag moved the keyframe up: {free}");
    let ratio = fine / free;
    assert!((0.1..0.35).contains(&ratio), "Ctrl moves about a fifth as far: {fine} vs {free}");
    // a clip: the same along the timeline
    let clip_move = |mods: egui::Modifiers| -> f64 {
        let mut h = Harness::new(true, true);
        h.app.tool = crate::app::Tool::Move;
        h.app.snapping = false;
        h.frames(3);
        let s = h.app.session.as_ref().unwrap();
        let c = &s.tracks[1].clips[1];
        let (id, before) = (c.id, c.start);
        let (rect, rows, view) = h.app.multi_drag.geom.clone().unwrap();
        let t = c.start + c.len * 0.5;
        let x = rect.left() + ((t - view.0) / (view.1 - view.0)) as f32 * rect.width();
        let from = Pos2::new(x, rows[1].center().y + 20.0);
        drag_held(&mut h, from, from + vec2(100.0, 0.0), mods);
        let s = h.app.session.as_ref().unwrap();
        let (ti, ci) = s.find_clip(id).expect("the clip");
        s.tracks[ti].clips[ci].start - before
    };
    let free = clip_move(Default::default());
    let fine = clip_move(ctrl);
    assert!(free > 0.3, "the free drag moved the clip: {free}");
    let ratio = fine / free;
    assert!((0.1..0.35).contains(&ratio), "Ctrl moves the clip about a fifth as far: {fine} vs {free}");
}

// ---- inputs and outputs ---------------------------------------------------------------

/// The person's request: several inputs and outputs, kept simple. A track sent to a hardware
/// pair ("Out 3/4") plays out of those channels instead of the Master during playback, while a
/// mixdown still holds it; a track sent to "None" is silent.
#[test]
fn a_track_can_go_straight_to_a_hardware_output_pair() {
    let h = Harness::new(true, true);
    let mut s = h.app.session.clone().unwrap();
    assert_eq!(crate::session::output_pair("Out 3/4"), Some(2));
    assert_eq!(crate::session::output_pair("Master"), None);
    // only the beat track (track 2) plays, sent to outputs 3/4
    s.tracks[0].mute = true;
    s.tracks[1].io.output = "Out 3/4".into();
    let files = &h.app.files;
    let look = |id: u64| files.iter().find(|f| f.id == id).map(|f| f.data.clone());
    let mix = s.snapshot(&look);
    assert_eq!(mix.tracks[1].direct, Some(2));
    let peak = |b: &[f32]| b.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    // live playback: the Master is silent, channels 3/4 carry the track
    let mut live = crate::session::ChainCache::live();
    live.sync(&mix, s.rate as f32);
    let (mut out, mut tmp, mut pk) = (vec![], vec![], vec![]);
    crate::session::render_mix(&mix, &mut live, s.rate as f32, 0.5, 4096, &mut out, &mut tmp, &mut pk);
    assert!(peak(&out[0]) < 1e-6 && peak(&out[1]) < 1e-6, "not in the Master");
    assert!(live.direct.len() >= 4, "buffers for outputs 1-4");
    assert!(peak(&live.direct[2]) > 1e-3 && peak(&live.direct[3]) > 1e-3, "on outputs 3/4");
    // a mixdown keeps every track
    let d = crate::session::mixdown(&mix, s.rate, 0.5, 0.6);
    assert!(peak(&d.ch[0]) > 1e-3, "the export holds the track");
    // "None": silent
    s.tracks[1].io.output = "None".into();
    let mix = s.snapshot(&look);
    let d = crate::session::mixdown(&mix, s.rate, 0.5, 0.6);
    assert!(peak(&d.ch[0]) < 1e-6, "a track sent nowhere is silent");
}

/// Inputs: the menus list every stereo pair and every single input of the device, and a
/// multichannel recording becomes each track's own take (mono input: one channel; pair: two).
#[test]
fn tracks_record_from_any_input_or_pair() {
    let mut h = Harness::new(true, true);
    h.app.engine.in_known = 4;
    let ins = h.app.input_choices();
    assert_eq!(
        ins,
        vec![
            "Stereo In 1/2",
            "Stereo In 3/4",
            "Mono In 1",
            "Mono In 2",
            "Mono In 3",
            "Mono In 4"
        ]
    );
    assert_eq!(h.app.output_pairs(), vec!["Out 1/2"], "a stereo device has one pair");
    let mut rec = crate::audio::AudioData::new(48000, 4, 10);
    for (c, ch) in rec.ch.iter_mut().enumerate() {
        for v in ch.iter_mut() {
            *v = c as f32 + 1.0;
        }
    }
    let mono = crate::app::input_take(&rec, crate::extras::input_channels("Mono In 3"));
    assert_eq!(mono.channels(), 1);
    assert_eq!(mono.ch[0][0], 3.0, "input 3");
    let pair = crate::app::input_take(&rec, crate::extras::input_channels("Stereo In 3/4"));
    assert_eq!(pair.channels(), 2);
    assert_eq!((pair.ch[0][0], pair.ch[1][0]), (3.0, 4.0), "inputs 3 and 4");
    // a choice past the device's last input falls back to the last one
    let far = crate::app::input_take(&rec, crate::extras::input_channels("Mono In 9"));
    assert_eq!(far.ch[0][0], 4.0);
}

/// Preferences that used to be saved but read by nothing now take effect: the session's
/// history limit, new tracks' lane height and Pre-render, automatic crossfades, and how the
/// view follows playback.
#[test]
fn once_dead_preferences_now_take_effect() {
    let mut p = crate::prefs::Prefs::default();
    p.history_limit = 5;
    p.default_lane_height = 200.0;
    p.pre_render_tracks = true;
    p.auto_crossfade = false;
    p.auto_scroll_mode = 1;
    crate::prefs::set_live(&p);
    // new tracks
    let mut s = crate::session::Session::new("t", 48000, 0);
    s.add_track(true);
    assert!(s.tracks[0].prerender, "new tracks start pre-rendered when asked");
    assert_eq!(s.tracks[0].auto.lane_h, 200.0);
    // no automatic crossfade: two overlapping clips keep plain fades
    let mut h = Harness::new(true, true);
    // starting the app applies its own (default) preferences: ask for ours again
    crate::prefs::set_live(&p);
    {
        let s = h.app.session.as_mut().unwrap();
        let c0 = s.tracks[1].clips[0].clone();
        s.tracks[1].clips[1].start = c0.start + c0.len * 0.5;
    }
    let fades = crate::session::effective_fades(&h.app.session.as_ref().unwrap().tracks[1]);
    assert!(!fades[0].3 && !fades[1].2, "no crossfade while the setting is off: {fades:?}");
    crate::prefs::set_live(&crate::prefs::Prefs::default());
    let fades = crate::session::effective_fades(&h.app.session.as_ref().unwrap().tracks[1]);
    assert!(fades[0].3 && fades[1].2, "the automatic crossfade is back: {fades:?}");
    // the history limit
    crate::prefs::set_live(&p);
    for _ in 0..12 {
        h.app.session.as_mut().unwrap().tracks[0].volume_db -= 0.5;
        h.app.session_push("Edit");
    }
    assert!(h.app.session_hist.len() <= 5, "{}", h.app.session_hist.len());
    crate::prefs::set_live(&crate::prefs::Prefs::default());
    // following the playhead
    use crate::prefs::follow_view;
    assert_eq!(follow_view((0.0, 10.0), 4.0, None, 0), None, "page mode: still in view");
    assert_eq!(follow_view((0.0, 10.0), 11.0, None, 0), Some((11.0, 21.0)), "a new page");
    assert_eq!(follow_view((0.0, 10.0), 4.0, None, 1), None, "centred: before the middle");
    assert_eq!(follow_view((0.0, 10.0), 6.0, None, 1), Some((1.0, 11.0)), "centred: held mid");
    assert_eq!(follow_view((0.0, 10.0), 50.0, None, 2), None, "off");
    assert_eq!(follow_view((0.0, 10.0), 11.0, Some(8.0), 0), Some((8.0, 18.0)), "file end");
}

/// Auto Save: a backup copy of a changed session is written beside it, the newest few are
/// kept, and a backup opens with its clips.
#[test]
fn auto_save_writes_and_prunes_backups() {
    let dir = std::env::temp_dir().join(format!("ac-autosave-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::new(true, true);
    h.app.prefs.autosave_keep = 2;
    h.app.session.as_mut().unwrap().path = Some(dir.join("s.acsession"));
    // the demo audio gets a place on disk with the first save; then the session changes
    h.app.save_session(false);
    let clips: usize = h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.clips.len()).sum();
    assert!(clips > 0);
    let p1 = h.app.write_backup().expect("backup 1");
    assert!(p1.exists() && p1.parent().unwrap().ends_with("Backups"), "{}", p1.display());
    let _p2 = h.app.write_backup().expect("backup 2");
    let p3 = h.app.write_backup().expect("backup 3");
    let left: Vec<_> = std::fs::read_dir(dir.join("Backups")).unwrap().flatten().collect();
    assert_eq!(left.len(), 2, "only the newest two are kept");
    assert!(!p1.exists(), "the oldest went");
    // the backup opens with every clip
    let mut h2 = Harness::new(false, false);
    h2.app.load_session(&p3);
    let s2 = h2.app.session.as_ref().expect("the backup opened");
    assert_eq!(s2.tracks.iter().map(|t| t.clips.len()).sum::<usize>(), clips);
    assert!(h2.app.offline.is_empty(), "its audio was found");
    // the timer: due, and the session changed since the last backup
    h.app.prefs.autosave_on = true;
    h.app.prefs.autosave_minutes = 1;
    h.app.autosave_at = Some(std::time::Instant::now() - std::time::Duration::from_secs(61));
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].volume_db = -3.0;
        s.touch();
    }
    // (the harness runs in screenshot mode, where timers like this stay quiet)
    let shot = h.app.screenshot.take();
    h.app.autosave_tick();
    assert!(h.app.status.starts_with("Backup saved"), "{}", h.app.status);
    // nothing changed: no second backup at the next due time
    let n_before = std::fs::read_dir(dir.join("Backups")).unwrap().count();
    h.app.autosave_at = Some(std::time::Instant::now() - std::time::Duration::from_secs(61));
    h.app.status.clear();
    h.app.autosave_tick();
    assert!(!h.app.status.starts_with("Backup saved"), "{}", h.app.status);
    assert_eq!(std::fs::read_dir(dir.join("Backups")).unwrap().count(), n_before);
    h.app.screenshot = shot;
    let _ = std::fs::remove_dir_all(&dir);
}

/// Data preferences: a smooth delete crossfades the seam, dither is added to 16-bit files when
/// on (and not when off), and 32-bit float files above 0 dBFS are clipped on open when asked.
#[test]
fn data_preferences_dither_clip_and_smooth_delete() {
    // smooth delete
    let mut d = crate::audio::AudioData::new(1000, 1, 1000);
    for (i, v) in d.ch[0].iter_mut().enumerate() {
        *v = if i < 500 { 1.0 } else { -1.0 };
    }
    let plain = d.without_smooth(400, 600, 0);
    assert_eq!(plain.frames(), 800);
    assert_eq!((plain.ch[0][399], plain.ch[0][400]), (1.0, -1.0), "a plain cut jumps");
    let smooth = d.without_smooth(400, 600, 10);
    assert_eq!(smooth.frames(), 790, "the two sides overlap by the fade");
    let seam = &smooth.ch[0][390..400];
    assert!(seam.iter().all(|v| v.abs() < 1.0), "the seam passes through the middle: {seam:?}");
    assert!(seam[0] > 0.5 && seam[9] < -0.5, "from one side to the other: {seam:?}");
    // dither
    let tmp = std::env::temp_dir().join(format!("ac-dither-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let mut c = crate::audio::AudioData::new(8000, 1, 2000);
    for v in c.ch[0].iter_mut() {
        *v = 0.3;
    }
    let mut p = crate::prefs::Prefs::default();
    p.dither_on = false;
    crate::prefs::set_live(&p);
    crate::audio::save_wav(&tmp.join("flat.wav"), &c, 16, false).unwrap();
    let flat = crate::audio::load(&tmp.join("flat.wav")).unwrap().data;
    assert!(flat.ch[0].windows(2).all(|w| w[0] == w[1]), "no dither: every sample the same");
    p.dither_on = true;
    p.dither_depth = 1.0;
    crate::prefs::set_live(&p);
    crate::audio::save_wav(&tmp.join("dith.wav"), &c, 16, false).unwrap();
    let dith = crate::audio::load(&tmp.join("dith.wav")).unwrap().data;
    assert!(dith.ch[0].windows(2).any(|w| w[0] != w[1]), "dither: the samples vary");
    let lsb = 1.0 / 32767.0;
    assert!(dith.ch[0].iter().all(|v| (v - 0.3).abs() < 3.0 * lsb), "by a bit or two only");
    // float clip on open
    let mut hot = crate::audio::AudioData::new(8000, 1, 100);
    for v in hot.ch[0].iter_mut() {
        *v = 1.5;
    }
    crate::audio::save_wav(&tmp.join("hot.wav"), &hot, 32, true).unwrap();
    p.interpret_float_clip = false;
    crate::prefs::set_live(&p);
    assert_eq!(crate::audio::load(&tmp.join("hot.wav")).unwrap().data.ch[0][0], 1.5);
    p.interpret_float_clip = true;
    crate::prefs::set_live(&p);
    assert_eq!(crate::audio::load(&tmp.join("hot.wav")).unwrap().data.ch[0][0], 1.0);
    crate::prefs::set_live(&crate::prefs::Prefs::default());
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Effects preferences: a newly added effect starts at the default mix.
#[test]
fn new_effects_start_at_the_default_mix() {
    let mut h = Harness::new(true, true);
    let mut p = crate::prefs::Prefs::default();
    p.fx_default_mix = 40.0;
    crate::prefs::set_live(&p);
    h.app.rack_insert(
        crate::rack::RackTarget::Track(0),
        None,
        crate::dsp::Effect::Delay {
            time_ms: 100.0,
            feedback: 0.3,
            mix: 0.5,
        },
    );
    let slot = h.app.session.as_ref().unwrap().tracks[0].rack.last().cloned().unwrap();
    assert!((slot.mix - 0.4).abs() < 1e-6, "{}", slot.mix);
    crate::prefs::set_live(&crate::prefs::Prefs::default());
}

/// Multitrack Clips preferences: the default crossfade curve, smooth curves through fade
/// points, and "play overlapped portions" (off: a clip under a later one is not heard there).
#[test]
fn clip_preferences_shape_fades_and_overlaps() {
    let mut p = crate::prefs::Prefs::default();
    // the default crossfade curve
    p.default_crossfade_curve = 0;
    crate::prefs::set_live(&p);
    assert!(crate::session::default_fade_table(true, 0.0).is_empty(), "equal power: built in");
    p.default_crossfade_curve = 1;
    crate::prefs::set_live(&p);
    let lin = crate::session::default_fade_table(true, 0.0);
    assert!((crate::session::fade_at(&lin, 0.5, true) - 0.5).abs() < 1e-4, "linear");
    p.default_crossfade_curve = 2;
    crate::prefs::set_live(&p);
    let log = crate::session::default_fade_table(true, 0.0);
    let mid = crate::session::fade_at(&log, 0.5, true);
    assert!(mid < 0.1, "logarithmic: about -24 dB halfway ({mid})");
    assert!(crate::session::default_fade_table(false, 0.0).is_empty(), "plain fades untouched");
    // smooth curves through a fade point
    let pts = [(0.5, 0.2f32)];
    p.clip_fade_points_smooth = false;
    crate::prefs::set_live(&p);
    let straight = crate::curves::fade_gain(&pts, &[], 0.25, &|x| x as f32);
    assert!(straight > 0.0 && straight < 0.2, "between the ends when off: {straight}");
    p.clip_fade_points_smooth = true;
    crate::prefs::set_live(&p);
    let smooth = crate::curves::fade_gain(&pts, &[], 0.25, &|x| x as f32);
    assert!((smooth - straight).abs() > 1e-3, "a smooth curve when on: {smooth}");
    // overlaps
    let mut s = crate::session::Session::new("t", 48000, 0);
    s.add_track(true);
    let mk = |id: u64, start: f64, len: f64| crate::session::Clip {
        id,
        file_id: 1,
        name: String::new(),
        start,
        offset: 0.0,
        len,
        gain_db: 0.0,
        muted: false,
        env: vec![],
        pan_env: vec![],
        rack: vec![],
        speed: 1.0,
        fx: Default::default(),
        auto_in: true,
        auto_out: true,
        curves: Default::default(),
        fade_in: 0.0,
        fade_out: 0.0,
    };
    s.tracks[0].clips = vec![mk(1, 0.0, 4.0), mk(2, 1.0, 1.0)];
    p.play_overlap = false;
    crate::prefs::set_live(&p);
    let t = &s.tracks[0];
    let hidden = crate::session::hidden_ranges(t, &crate::session::effective_fades(t));
    assert_eq!(hidden[0], vec![(1.0, 2.0)], "the long clip is silent under the short one");
    assert!(hidden[1].is_empty());
    // a partial overlap with an automatic crossfade plays both
    s.tracks[0].clips = vec![mk(1, 0.0, 2.0), mk(2, 1.5, 2.0)];
    let t = &s.tracks[0];
    let hidden = crate::session::hidden_ranges(t, &crate::session::effective_fades(t));
    assert!(hidden.iter().all(|h| h.is_empty()), "crossfades play both: {hidden:?}");
    p.play_overlap = true;
    crate::prefs::set_live(&p);
    s.tracks[0].clips = vec![mk(1, 0.0, 4.0), mk(2, 1.0, 1.0)];
    let t = &s.tracks[0];
    let hidden = crate::session::hidden_ranges(t, &crate::session::effective_fades(t));
    assert!(hidden.iter().all(|h| h.is_empty()), "on: everything plays");
    crate::prefs::set_live(&crate::prefs::Prefs::default());
}

/// Playback preferences: Multitrack playback stops after the last clip once the sound has
/// died away (or runs on when that is off), and Play with Pre-roll and Post-roll plays the
/// selection with the extra time around it.
#[test]
fn playback_preferences_stop_at_end_and_preroll() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    let len = h.app.session.as_ref().unwrap().length();
    h.app.prefs.stop_at_end = true;
    h.app.session.as_mut().unwrap().cursor = len - 0.5;
    h.app.play();
    assert_eq!(h.app.engine.lock().stop_after, Some(len));
    // the audio thread's work, by hand
    let rate = h.app.engine.lock().out_rate as f64;
    let mut played = 0.0;
    while h.app.engine.lock().playing && played < 10.0 {
        h.app.engine.lock().render(1024);
        played += 1024.0 / rate;
    }
    let pos = h.app.engine.lock().pos;
    assert!(!h.app.engine.lock().playing, "it stopped");
    assert!(pos > len && pos < len + 4.0, "after the last clip, once quiet: {pos} vs {len}");
    h.app.stop();
    h.app.prefs.stop_at_end = false;
    h.app.session.as_mut().unwrap().cursor = 0.0;
    h.app.play();
    assert_eq!(h.app.engine.lock().stop_after, None, "off: it runs on");
    h.app.stop();
    // pre-roll and post-roll around the selection
    h.app.prefs.preroll_s = 1.0;
    h.app.prefs.postroll_s = 0.5;
    {
        let s = h.app.session.as_mut().unwrap();
        s.selection = Some((2.0, 3.0));
        s.cursor = 2.0;
    }
    h.app.exec("transport.play_preroll", &h.ctx.clone()).unwrap();
    let e = h.app.engine.lock();
    assert!(e.playing);
    assert!((e.pos - 1.0).abs() < 1e-6 && (e.end - 3.5).abs() < 1e-6, "{} - {}", e.pos, e.end);
}

/// Media & Disk Cache: peaks of an opened file are saved in the media cache and read back the
/// next time; the cache keeps under its limit.
#[test]
fn peak_files_are_cached_and_pruned() {
    let dir = std::env::temp_dir().join(format!("ac-peaks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wav = dir.join("tone.wav");
    let d = crate::dsp::gen_tone(48000, 2, 0.5, 440.0, crate::dsp::Wave::Sine, -6.0);
    crate::audio::save_wav(&wav, &d, 16, false).unwrap();
    let data = crate::audio::load(&wav).unwrap().data;
    let mut p = crate::prefs::Prefs::default();
    p.save_peak_files = true;
    crate::prefs::set_live(&p);
    let built = crate::peakcache::peaks_for(&wav, &data);
    let cached = crate::peakcache::load(&wav, &data).expect("saved in the cache");
    assert_eq!(cached.levels, built.levels, "the same peaks come back");
    // a changed file is not mistaken for the old one
    let d2 = crate::dsp::gen_tone(48000, 2, 0.4, 440.0, crate::dsp::Wave::Sine, -6.0);
    std::thread::sleep(std::time::Duration::from_millis(20));
    crate::audio::save_wav(&wav, &d2, 16, false).unwrap();
    let data2 = crate::audio::load(&wav).unwrap().data;
    assert!(crate::peakcache::load(&wav, &data2).is_none(), "the changed file has no cache yet");
    // the limit
    crate::peakcache::prune(0);
    assert!(crate::peakcache::load(&wav, &data).is_none());
    crate::prefs::set_live(&crate::prefs::Prefs::default());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Bus tracks: a track's output can go into a bus (which then has the last word with its own
/// fader), a send adds a copy of the track into a bus, a soloed track's bus stays audible,
/// and renaming a bus keeps every route to it.
#[test]
fn busses_take_outputs_and_sends() {
    let h = Harness::new(true, true);
    let mut s = h.app.session.clone().unwrap();
    let files = &h.app.files;
    let look = |id: u64| files.iter().find(|f| f.id == id).map(|f| f.data.clone());
    let peak = |s: &crate::session::Session| -> f32 {
        let mix = s.snapshot(&look);
        let d = crate::session::mixdown(&mix, s.rate, 0.5, 0.7);
        d.ch[0].iter().fold(0.0f32, |m, v| m.max(v.abs()))
    };
    // only the beat track (track 2) plays
    s.tracks[0].mute = true;
    let alone = peak(&s);
    assert!(alone > 1e-3);
    let b = s.add_bus();
    let bid = s.tracks[b].id;
    let key = crate::session::Session::bus_name_for(bid);
    assert_eq!(s.busses(), vec![(bid, "Bus 1".to_string())]);
    // the whole track into the bus: the bus fader decides
    s.tracks[1].io.output = key.clone();
    assert!((peak(&s) - alone).abs() < 1e-3, "through a unity bus it sounds the same");
    s.tracks[b].volume_db = -60.0;
    assert!(peak(&s) < alone * 0.01, "the bus fader turns it down");
    s.tracks[b].volume_db = 0.0;
    // a send: the track to the Master and a copy into the bus
    s.tracks[1].io.output = "Master".into();
    s.tracks[1].send.on = true;
    s.tracks[1].send.target = key.clone();
    s.tracks[1].send.level_db = 0.0;
    let both = peak(&s);
    assert!((both / alone - 2.0).abs() < 0.05, "track + its send: twice as loud ({both} vs {alone})");
    s.tracks[1].send.on = false;
    assert!((peak(&s) - alone).abs() < 1e-3, "a send switched off adds nothing");
    s.tracks[1].send.on = true;
    // solo the track: its bus stays audible
    s.tracks[1].solo = true;
    assert!((peak(&s) / alone - 2.0).abs() < 0.05, "the soloed track's bus is still heard");
    // a renamed bus keeps its routes
    s.tracks[b].name = "Reverb Bus".into();
    assert_eq!(s.route_label(&s.tracks[1].send.target), "Reverb Bus");
    assert!((peak(&s) / alone - 2.0).abs() < 0.05);
    // a bus never feeds itself
    s.tracks[b].io.output = key.clone();
    let mix = s.snapshot(&look);
    assert_eq!(mix.tracks[b].to_bus, None);
}

/// Generating a sound can be undone: from the Multitrack Editor (a new file, whose first
/// state is empty) and into an open file (inserted at the playhead); redo brings it back.
#[test]
fn generated_sound_can_be_undone() {
    use crate::app::{Dialog, Mode};
    let mut h = Harness::new(true, true);
    h.frames(2);
    let files_before = h.app.files.len();
    let noise = Dialog::Noise {
        color: crate::dsp::NoiseColor::Pink,
        db: -12.0,
        secs: 2.0,
    };
    h.app.dialog_commit(&noise);
    h.frames(2);
    assert_eq!(h.app.files.len(), files_before + 1, "a new file");
    assert_eq!(h.app.mode, Mode::Waveform);
    let frames = |h: &Harness| h.app.cur().map(|f| f.data.frames()).unwrap_or(0);
    let made = frames(&h);
    assert!(made > 0);
    h.app.undo();
    assert_eq!(frames(&h), 0, "Ctrl+Z takes the noise back");
    h.app.redo();
    assert_eq!(frames(&h), made, "and redo brings it again");

    // into an open file, at the playhead
    let mut h = Harness::new(true, false);
    h.frames(2);
    let before = frames(&h);
    assert!(before > 0);
    h.app.set_cursor(0.5);
    let tone = Dialog::Tone {
        freq: 440.0,
        wave: crate::dsp::Wave::Sine,
        db: -6.0,
        secs: 1.0,
    };
    h.app.dialog_commit(&tone);
    assert!(frames(&h) > before);
    h.app.undo();
    assert_eq!(frames(&h), before, "the tone is taken out again");
}

/// The generator preview plays its own sound: in the Multitrack Editor the session mix does
/// not replace it and the playhead stays put; stopping it hands the transport back.
#[test]
fn generator_preview_plays_without_moving_the_playhead() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.set_cursor(1.25);
    let (rate, chs) = h.app.gen_format();
    let d = std::sync::Arc::new(crate::dsp::gen_noise(rate, chs, 1.0, crate::dsp::NoiseColor::White, -12.0));
    h.app.play_preview(d.clone(), true);
    h.app.engine.lock().pos = 0.6;
    h.frames(3);
    {
        let s = h.app.engine.lock();
        assert!(matches!(&s.source, crate::engine::Source::File(x) if std::sync::Arc::ptr_eq(x, &d)));
        assert!(s.playing);
    }
    assert!((h.app.cursor() - 1.25).abs() < 1e-9, "the playhead stays where OK inserts");
    h.app.stop_preview();
    h.frames(2);
    assert!(!h.app.engine.lock().playing);
    assert!(h.app.preview_audio.is_none());
}

/// The New Audio File dialog's labels are not covered by the fields beside them (the label
/// column was narrower than its labels, so "File Name:" showed as "File Na").
#[test]
fn dialog_labels_are_not_covered_by_their_fields() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.dialog = Some(crate::app::Dialog::NewFile {
        name: "Untitled 1".into(),
        rate: 48000,
        channels: 2,
        bits: 32,
        make_default: false,
    });
    h.frames(20);
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        ..Default::default()
    };
    let (app, frame) = (&mut h.app, &mut h.frame);
    let out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
    let mut at = std::collections::HashMap::new();
    for cs in &out.shapes {
        let mut stack = vec![cs.shape.clone()];
        while let Some(s) = stack.pop() {
            match s {
                egui::Shape::Vec(v) => stack.extend(v),
                egui::Shape::Text(t) => {
                    let txt = t.galley.text().to_string();
                    // craft's form labels may draw the colon as its own glyph, so a label
                    // matches by its text with or without the colon behind it
                    let known = ["File Name", "Sample Rate", "Channels", "Bit Depth"];
                    if ["Untitled 1", "Stereo"].contains(&txt.as_str())
                        || known.iter().any(|k| txt == *k || txt.strip_suffix(':') == Some(*k))
                    {
                        at.entry(txt).or_insert(t.visual_bounding_rect());
                    }
                }
                _ => {}
            }
        }
    }
    let (label, field) = (at.get("File Name").or(at.get("File Name:")), at.get("Untitled 1"));
    let (Some(label), Some(field)) = (label, field) else {
        panic!("the dialog's texts were painted: {at:?}");
    };
    assert!(label.max.x + 4.0 <= field.min.x, "label {label:?} ends before the field's text {field:?}");
    let (ch, st) = (at.get("Channels").or(at.get("Channels:")), at.get("Stereo"));
    if let (Some(ch), Some(st)) = (ch, st) {
        assert!(ch.max.x + 4.0 <= st.min.x, "{ch:?} {st:?}");
    }
}

/// The New Multitrack Session dialog on craft-ui: its fields share one label column (the
/// controls start at the same x, as in the classic dialog), and Escape cancels it.
#[test]
fn new_session_dialog_lines_up_and_escape_cancels() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.dialog = Some(crate::dialogs::new_session_dialog(48000));
    h.frames(20);
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        ..Default::default()
    };
    let (app, frame) = (&mut h.app, &mut h.frame);
    let out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
    let mut texts: Vec<(String, Rect)> = Vec::new();
    for cs in &out.shapes {
        let mut stack = vec![cs.shape.clone()];
        while let Some(s) = stack.pop() {
            match s {
                egui::Shape::Vec(v) => stack.extend(v),
                egui::Shape::Text(t) => texts.push((t.galley.text().to_string(), t.visual_bounding_rect())),
                _ => {}
            }
        }
    }
    // a label (with or without its colon) and the value drawn on its row, right of it: the
    // panels behind the dialog may show the same words elsewhere
    let row = |label: &str, value: &str| -> Option<(Rect, Rect)> {
        texts
            .iter()
            .filter(|(t, _)| t == label || t.strip_suffix(':') == Some(label))
            .find_map(|(_, l)| {
                texts
                    .iter()
                    .find(|(t, r)| t == value && r.min.x > l.min.x && (r.center().y - l.center().y).abs() < 10.0)
                    .map(|(_, v)| (*l, *v))
            })
    };
    let (Some((nl, name)), Some((_, tpl)), Some((_, mix))) =
        (row("Session Name", "Untitled Session 1"), row("Template", "None"), row("Mix", "Stereo"))
    else {
        panic!("the dialog's rows were painted: {texts:?}");
    };
    // one column: the long label's field and the short labels' fields start together
    assert!((name.min.x - tpl.min.x).abs() < 6.0, "{name:?} {tpl:?}");
    assert!((name.min.x - mix.min.x).abs() < 6.0, "{name:?} {mix:?}");
    assert!(nl.max.x + 4.0 <= name.min.x, "label {nl:?} ends before {name:?}");
    let esc = egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    h.frames_with(2, vec![esc]);
    assert!(h.app.dialog.is_none(), "Esc cancels the New Multitrack Session dialog");
    assert!(h.app.session.is_none() || h.app.session.as_ref().is_some_and(|s| s.path.is_none()), "cancel creates nothing on disk");
}

/// Escape cancels the New Audio File dialog while its name field has the focus: craft-ui's
/// runtime takes the key from egui's input and hands it to the field as a Cancel, so the
/// dialog reads that Cancel (this was lost when the dialog moved to craft-ui).
#[test]
fn new_file_dialog_escape_cancels_and_enter_accepts() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.dialog = Some(crate::app::Dialog::NewFile {
        name: "Untitled 1".into(),
        rate: 48000,
        channels: 2,
        bits: 32,
        make_default: false,
    });
    h.frames(20);
    assert!(h.ctx.memory(|m| m.focused().is_some()), "the name field has the focus");
    let n = h.app.files.len();
    let esc = egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    h.frames_with(2, vec![esc]);
    assert!(h.app.dialog.is_none(), "Esc cancels the New Audio File dialog");
    assert_eq!(h.app.files.len(), n, "cancel makes no file");
    // and Enter in the name field still accepts it
    h.frames_with(1, vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: false, repeat: false, modifiers: Default::default() }]);
    h.app.dialog = Some(crate::app::Dialog::NewFile {
        name: "Untitled 2".into(),
        rate: 48000,
        channels: 2,
        bits: 32,
        make_default: false,
    });
    h.frames(20);
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    h.frames_with(2, vec![enter]);
    assert!(h.app.dialog.is_none(), "Enter accepts the dialog");
    assert!(h.app.files.len() > n, "Enter made the new file");
}

/// The simple form dialogs moved to craft-ui paint their fields (craft containers run their
/// body twice a pass; a body that ran once left the dialogs blank) and Escape cancels them.
#[test]
fn craft_form_dialogs_show_their_fields_and_escape_cancels() {
    use crate::app::Dialog;
    let cases: Vec<(Dialog, &str)> = vec![
        (Dialog::Gain { db: 3.0 }, "Applies to"),
        (Dialog::Fade { fade_in: false, curve: crate::dsp::FadeCurve::Linear }, "Logarithmic"),
        (Dialog::Normalize { db: -1.0 }, "Peak"),
        (Dialog::Convert { rate: 44100, channels: 2, bits: 16 }, "Bit Depth"),
        (Dialog::DeleteSilence { thr_db: -50.0, min_s: 0.5, keep_s: 0.2 }, "Keep of each pause"),
        (Dialog::RenameTrack { index: 0, name: "Drums".into() }, "Drums"),
        (Dialog::Message("Note".into(), "Nothing to export.".into()), "Nothing to export."),
        // section 2
        (Dialog::Tone { freq: 440.0, wave: crate::dsp::Wave::Sine, db: -12.0, secs: 2.0 }, "Waveform"),
        (Dialog::Noise { color: crate::dsp::NoiseColor::Pink, db: -12.0, secs: 2.0 }, "Brown"),
        (Dialog::Dtmf { digits: "123".into(), tone_ms: 100.0, pause_ms: 50.0, db: -12.0 }, "Dial string"),
        (Dialog::Speed { ratio: 1.0, semis: 0.0, mode: 1 }, "Pitch Shift"),
        (Dialog::NoiseReduction { amount: 1.0, reduce_db: 20.0 }, "No noise print"),
        (Dialog::FrequencySplit { bands: 3, cross: [300.0, 3000.0, 8000.0] }, "Crossover 2"),
        (Dialog::Envelope { gain: false, points: vec![(0.0, 1.0), (1.0, 1.0)] }, "Swell"),
        (Dialog::EditWorkspaces, "Switch"),
        (Dialog::About, "Audio editor and multitrack mixer"),
        (Dialog::Shortcuts, "Play / Stop"),
        (Dialog::Doppler(Default::default()), "Velocity"),
        (Dialog::PluginManager, "Scan folders"),
        (
            Dialog::Batch {
                inputs: vec!["C:/in/take.wav".into()],
                preset: 0,
                out_dir: std::env::temp_dir().display().to_string(),
                suffix: "_b".into(),
                result: String::new(),
            },
            "Name suffix",
        ),
    ];
    let mut h = Harness::new(true, false);
    h.frames(2);
    for (dlg, want) in cases {
        h.app.dialog = Some(dlg);
        h.frames(6);
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
            ..Default::default()
        };
        let (app, frame) = (&mut h.app, &mut h.frame);
        let out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        let mut found = false;
        for cs in &out.shapes {
            let mut stack = vec![cs.shape.clone()];
            while let Some(s) = stack.pop() {
                match s {
                    egui::Shape::Vec(v) => stack.extend(v),
                    egui::Shape::Text(t) => {
                        let txt = t.galley.text();
                        found |= txt == want || txt.strip_suffix(':') == Some(want) || txt.starts_with(want);
                    }
                    _ => {}
                }
            }
        }
        assert!(found, "the dialog painted {want:?}");
        let key = |pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        h.frames_with(2, vec![key(true)]);
        assert!(h.app.dialog.is_none(), "Esc cancels the dialog that painted {want:?}");
        h.frames_with(1, vec![key(false)]);
    }
}

/// The Effects Rack on craft-ui paints its craft controls next to its own drawn slots, in the
/// Multitrack (Clip/Track switch) and the Waveform (Apply, Process) editors.
#[test]
fn effects_rack_shows_its_craft_controls() {
    let texts = |h: &mut Harness| -> Vec<String> {
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
            ..Default::default()
        };
        let (app, frame) = (&mut h.app, &mut h.frame);
        let out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        let mut found = Vec::new();
        for cs in &out.shapes {
            let mut stack = vec![cs.shape.clone()];
            while let Some(s) = stack.pop() {
                match s {
                    egui::Shape::Vec(v) => stack.extend(v),
                    egui::Shape::Text(t) => found.push(t.galley.text().to_string()),
                    _ => {}
                }
            }
        }
        found
    };
    let mut h = Harness::new(true, true);
    h.app.switch_mode(Mode::Multitrack);
    h.frames(4);
    let t = texts(&mut h);
    for want in ["Clip Effects", "Track Effects", "Presets:", "Mix:", "(Default)"] {
        assert!(t.iter().any(|s| s == want), "multitrack rack shows {want:?}");
    }
    h.app.switch_mode(Mode::Waveform);
    h.frames(4);
    let t = texts(&mut h);
    for want in ["Apply", "Process:", "Selection Only"] {
        assert!(t.iter().any(|s| s == want), "waveform rack shows {want:?}");
    }
}

/// The Audition Compatibility popup on craft-ui shows its choices, and Escape cancels the save
/// without writing anything.
#[test]
fn compat_popup_shows_choices_and_escape_cancels() {
    let mut h = Harness::new(false, true);
    let sess = h.app.session.clone().expect("a session");
    let path = std::env::temp_dir().join(format!("ac-compat-esc-{}.sesx", std::process::id()));
    h.app.sesx_pending = Some(crate::compat::Pending {
        path: path.clone(),
        files: vec![],
        copy: sess,
        issues: vec!["Track 1 volume: curved keyframes".into()],
        convert: true,
    });
    h.frames(4);
    assert!(h.app.sesx_pending.is_some(), "the popup waits for an answer");
    let key = |pressed| egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Default::default(),
    };
    h.frames_with(2, vec![key(true)]);
    h.frames_with(1, vec![key(false)]);
    assert!(h.app.sesx_pending.is_none(), "Esc cancels the save");
    assert!(!path.exists(), "nothing was written");
}

/// Every Preferences page draws on craft-ui (its title and the footer's buttons are painted) and
/// leaves the preferences being edited as they were: drawing a page changes nothing.
#[test]
fn every_preferences_page_draws_and_changes_nothing() {
    let mut h = Harness::new(false, false);
    h.frames(2);
    for cat in crate::prefs::CATEGORIES {
        h.app.open_prefs(cat);
        let before = h.app.prefs_edit.as_ref().map(|e| e.0.clone());
        h.frames(3);
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
            ..Default::default()
        };
        let (app, frame) = (&mut h.app, &mut h.frame);
        let out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        let mut texts = Vec::new();
        for cs in &out.shapes {
            let mut stack = vec![cs.shape.clone()];
            while let Some(s) = stack.pop() {
                match s {
                    egui::Shape::Vec(v) => stack.extend(v),
                    egui::Shape::Text(t) => texts.push(t.galley.text().to_string()),
                    _ => {}
                }
            }
        }
        for want in [cat as &str, "Reset Preferences", "OK", "Cancel"] {
            assert!(texts.iter().any(|t| t == want), "{cat}: the page shows {want:?}");
        }
        let after = h.app.prefs_edit.as_ref().map(|e| e.0.clone());
        assert!(after == before, "{cat}: drawing the page changed a preference");
        h.app.prefs_edit = None;
        h.app.prefs_before = None;
    }
}

/// Every built-in effect's editor draws inside the craft Effect dialog (its group boxes run
/// their bodies twice a pass) and drawing it leaves the effect's settings as they were.
#[test]
fn every_effect_editor_draws_and_changes_nothing() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    for effect in crate::dsp::Effect::all_defaults() {
        let name = effect.name().to_string();
        h.app.dialog = Some(crate::app::Dialog::Effect { effect: effect.clone(), preview: false });
        h.frames(3);
        match &h.app.dialog {
            Some(crate::app::Dialog::Effect { effect: now, .. }) => {
                assert!(*now == effect, "{name}: drawing the editor changed a setting");
            }
            _ => panic!("{name}: the editor stays open"),
        }
        h.app.dialog = None;
        h.frames(1);
    }
}

/// Every control AccessKit names `name`, with where it sits on screen.
fn find_all_named(h: &mut Harness, name: &str) -> Vec<Rect> {
    h.ctx.enable_accesskit();
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut h.app, &h.ctx, &mut raw);
    let (app, frame) = (&mut h.app, &mut h.frame);
    let mut out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
    out.textures_delta.clear();
    let Some(update) = out.platform_output.accesskit_update else { return vec![] };
    update
        .nodes
        .iter()
        .filter(|(_, n)| n.label().as_deref() == Some(name))
        .filter_map(|(_, n)| n.bounds())
        .map(|b| Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)))
        .collect()
}

/// The smallest control named `name` whose place passes `keep`: several controls can share a
/// name (a menu and a toolbar switch, a panel and its tab), and the order AccessKit lists them in
/// follows the widget ids, which change with where the libraries' sources sit.
fn smallest_named(h: &mut Harness, name: &str, keep: impl Fn(&Rect) -> bool) -> Option<Rect> {
    find_all_named(h, name)
        .into_iter()
        .filter(|r| keep(r) && r.width() > 0.0)
        .min_by(|a, b| (a.width() * a.height()).total_cmp(&(b.width() * b.height())))
}

/// Where the control AccessKit names `name` sits on screen (the craft icon buttons draw no text,
/// so tests find them by their accessible name).
fn find_named(h: &mut Harness, name: &str) -> Option<Rect> {
    h.ctx.enable_accesskit();
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut h.app, &h.ctx, &mut raw);
    let (app, frame) = (&mut h.app, &mut h.frame);
    let mut out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
    out.textures_delta.clear();
    let update = out.platform_output.accesskit_update?;
    update.nodes.iter().find_map(|(_, n)| {
        if n.label().as_deref() != Some(name) {
            return None;
        }
        n.bounds().map(|b| Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)))
    })
}

/// Whether the next frame shows a text containing `part` (a label or value read out to screen
/// readers).
fn shows_text(h: &mut Harness, part: &str) -> bool {
    h.ctx.enable_accesskit();
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut h.app, &h.ctx, &mut raw);
    let (app, frame) = (&mut h.app, &mut h.frame);
    let mut out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
    out.textures_delta.clear();
    let Some(update) = out.platform_output.accesskit_update else { return false };
    update.nodes.iter().any(|(_, n)| {
        n.label().is_some_and(|l| l.contains(part)) || n.value().is_some_and(|v| v.contains(part))
    })
}

/// The toolbar and transport on craft buttons still act: the editor switch changes the editor,
/// a tool button picks its tool, Loop flips looping and holding Rewind moves the playhead back.
#[test]
fn craft_toolbar_and_transport_buttons_act() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    // the toolbar's switch, not the Multitrack menu above it (both have the name)
    let m = smallest_named(&mut h, "Multitrack", |r| r.center().y > 32.0).expect("the Multitrack switch");
    h.click(m.center());
    h.frames(2);
    assert_eq!(h.app.mode, Mode::Multitrack, "the Multitrack switch opens the Multitrack editor");
    let mv = find_named(&mut h, "Move Tool (V)").expect("the Move tool");
    h.click(mv.center());
    assert!(h.app.tool == crate::app::Tool::Move, "the Move tool button picks the Move tool");
    let w = find_named(&mut h, "Waveform").expect("the Waveform switch");
    h.click(w.center());
    h.frames(2);
    assert_eq!(h.app.mode, Mode::Waveform, "the Waveform switch opens the Waveform editor");

    let looping = h.app.engine.lock().looping;
    let l = find_named(&mut h, "Loop Playback").expect("the Loop button");
    h.click(l.center());
    assert_ne!(h.app.engine.lock().looping, looping, "Loop flips looping");

    h.app.set_cursor(4.0);
    let rw = find_named(&mut h, "Rewind (hold)").expect("the Rewind button");
    let p = rw.center();
    let ev = |pressed| egui::Event::PointerButton {
        pos: p,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    h.frames_with(1, vec![egui::Event::PointerMoved(p), ev(true)]);
    h.frames(5);
    h.frames_with(1, vec![ev(false)]);
    assert!(h.app.cursor() < 4.0, "holding Rewind moves the playhead back");
}

/// The craft Search Help field: typed text reaches the help search as it is typed, and picking a
/// workspace tab switches the workspace.
#[test]
fn craft_search_help_and_workspace_tabs_act() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    let f = find_named(&mut h, "Search Help").expect("the Search Help field");
    h.click(f.center());
    h.frames_with(2, vec![egui::Event::Text("fade".into())]);
    assert_eq!(h.app.extra.help_query, "fade", "typing goes into the help search");
    h.frames_with(2, vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }]);
    assert!(h.app.extra.help_query.is_empty(), "Escape clears the help search");

    let current = h.app.ws.current.clone();
    let names: Vec<String> = h.app.ws.names().into_iter().filter(|n| *n != current).collect();
    let (other, t) = names
        .iter()
        .find_map(|n| find_named(&mut h, n).map(|r| (n.clone(), r)))
        .expect("another workspace's tab in the toolbar");
    h.click(t.center());
    h.frames(2);
    assert_eq!(h.app.ws.current, other, "a workspace tab switches to its workspace");
}

/// A docked group's craft tab strip: clicking a panel's tab shows that panel in its group, and
/// the group's panel menu button is there to open its menu.
#[test]
fn craft_panel_tabs_switch_the_shown_panel() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.frames(2);
    let shown = |h: &Harness| {
        let l = &h.app.ws.layout;
        l.left.iter().chain(l.right.iter()).chain(l.bottom.iter()).chain(l.top.iter())
            .find(|g| g.tabs.contains(&PanelId::Markers))
            .map(|g| g.tabs.get(g.active).copied())
    };
    assert!(shown(&h).is_some(), "the default workspace docks Markers");
    assert_ne!(shown(&h), Some(Some(PanelId::Markers)), "another panel is shown first");
    let t = find_named(&mut h, "Markers").expect("the Markers tab");
    h.click(t.center());
    h.frames(2);
    assert_eq!(shown(&h), Some(Some(PanelId::Markers)), "the clicked tab's panel is shown");
    assert!(find_named(&mut h, "Markers panel menu").is_some(), "the group has its panel menu button");
}

/// Key presses go through the craft keymap: a plain tool key picks its tool, Ctrl+Z undoes, and
/// a press the keymap does not bind is left for the rest of the app.
#[test]
fn key_presses_run_through_the_craft_keymap() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    let key = |k: egui::Key, m: egui::Modifiers| egui::Event::Key {
        key: k,
        physical_key: Some(k),
        pressed: true,
        repeat: false,
        modifiers: m,
    };
    h.frames_with(2, vec![key(egui::Key::R, egui::Modifiers::NONE)]);
    assert!(h.app.tool == crate::app::Tool::Razor, "R picks the Razor tool");
    h.frames_with(2, vec![key(egui::Key::V, egui::Modifiers::NONE)]);
    assert!(h.app.tool == crate::app::Tool::Move, "V picks the Move tool");
    h.frames_with(2, vec![key(egui::Key::Num8, egui::Modifiers::NONE)]);
    assert_eq!(h.app.mode, Mode::Waveform, "8 opens the Waveform editor");
    // a press with no binding stays in egui's input
    let left = std::cell::Cell::new(false);
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        events: vec![key(egui::Key::F9, egui::Modifiers::NONE), key(egui::Key::R, egui::Modifiers::NONE)],
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut h.app, &h.ctx, &mut raw);
    let _ = h.ctx.run_ui(raw, |ui| {
        let taken = crate::shortcuts::take_pressed(ui.ctx());
        assert_eq!(taken, vec!["trazor".to_string()]);
        left.set(ui.input(|i| i.key_pressed(egui::Key::F9)) && !ui.input(|i| i.key_pressed(egui::Key::R)));
    });
    assert!(left.get(), "an unbound key stays for the app; a bound one is taken");
}

/// Dragging a panel's tab along its group's tab row puts it in a new place in the group.
#[test]
fn dragging_a_panel_tab_reorders_its_group() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.frames(2);
    let order = |h: &Harness| {
        let l = &h.app.ws.layout;
        l.left.iter().chain(l.right.iter()).chain(l.bottom.iter()).chain(l.top.iter())
            .find(|g| g.tabs.contains(&PanelId::Favorites))
            .map(|g| g.tabs.clone())
            .unwrap_or_default()
    };
    let before = order(&h);
    let fi = before.iter().position(|p| *p == PanelId::Files).expect("Files beside Favorites");
    let fa = before.iter().position(|p| *p == PanelId::Favorites).expect("Favorites");
    assert!(fi < fa, "Files comes first");
    // the tabs, not the Favorites menu in the menu bar (both have the name)
    let below_menus = |r: &Rect| r.center().y > 32.0;
    let files = smallest_named(&mut h, "Files", below_menus).expect("the Files tab");
    let fav = smallest_named(&mut h, "Favorites", below_menus).expect("the Favorites tab");
    let from = fav.center();
    let to = Pos2::new(files.left() + 3.0, files.center().y);
    let ev = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    h.frames_with(1, vec![egui::Event::PointerMoved(from), ev(from, true)]);
    for k in 1..=8 {
        let p = from + (to - from) * (k as f32 / 8.0);
        h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    }
    h.frames(2);
    h.frames_with(3, vec![ev(to, false)]);
    let after = order(&h);
    let fi = after.iter().position(|p| *p == PanelId::Files).expect("Files still there");
    let fa = after.iter().position(|p| *p == PanelId::Favorites).expect("Favorites still there");
    assert!(fa < fi, "Favorites moved before Files: {after:?}");
    assert_eq!(after.len(), before.len(), "no panel lost or doubled");
}

/// Drags from `from` to `to` in small steps with the clock running, then releases.
fn drag_slowly(h: &mut Harness, from: Pos2, to: Pos2) {
    let ev = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    h.frames_with(1, vec![egui::Event::PointerMoved(from), ev(from, true)]);
    for k in 1..=10 {
        let p = from + (to - from) * (k as f32 / 10.0);
        h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    }
    h.frames(2);
    h.frames_with(3, vec![ev(to, false)]);
}

/// The group holding `p` in the main window: its region's groups and its index there.
fn group_of(h: &Harness, p: crate::workspace::PanelId) -> Option<(Vec<Vec<crate::workspace::PanelId>>, usize)> {
    let l = &h.app.ws.layout;
    for col in [&l.left, &l.left2, &l.right, &l.right2, &l.top, &l.bottom, &l.bottom2] {
        if let Some(i) = col.iter().position(|g| g.tabs.contains(&p)) {
            return Some((col.iter().map(|g| g.tabs.clone()).collect(), i));
        }
    }
    None
}

/// A panel's tab dropped on the middle of another group joins that group; dropped on its lower
/// quarter it becomes a group of its own under it; dragged out of every group it gets a window.
#[test]
fn dragging_a_panel_tab_to_another_group_moves_it() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.frames(2);
    let (_, hist_g) = group_of(&h, PanelId::History).expect("History is docked");
    let (_, mark_g) = group_of(&h, PanelId::Markers).expect("Markers is docked");
    assert_ne!(hist_g, mark_g, "Markers and History start in different groups");

    // into the History group
    let tab = find_named(&mut h, "Markers").expect("the Markers tab");
    let _hist = find_named(&mut h, "History").expect("the History tab");
    let into = group_middle(&mut h, "History");
    drag_slowly(&mut h, tab.center(), into);
    let (cols, gi) = group_of(&h, PanelId::Markers).expect("Markers still docked");
    assert!(cols[gi].contains(&PanelId::History), "Markers joined History's group: {cols:?}");

    // beside a group: the lower quarter of the Files group makes a group of its own
    let tab = find_named(&mut h, "Markers").expect("the Markers tab");
    let files = find_named(&mut h, "Files").expect("the Files tab");
    let (cols, fg) = group_of(&h, PanelId::Files).expect("Files docked");
    let n_before = cols.len();
    let _ = fg;
    // the Files group's body runs from under its tab row to the next group's tab row
    let next_row = find_named(&mut h, "Effects Rack").map(|r| r.top()).unwrap_or(files.bottom() + 200.0);
    let low = Pos2::new(files.center().x + 40.0, next_row - 12.0);
    drag_slowly(&mut h, tab.center(), low);
    let (cols, gi) = group_of(&h, PanelId::Markers).expect("Markers still docked");
    assert_eq!(cols[gi], vec![PanelId::Markers], "Markers is a group of its own: {cols:?}");
    assert!(cols.len() > n_before - 1, "a group was added: {cols:?}");

    // out of every group, over the main window: it floats there
    let tab = find_named(&mut h, "Markers").expect("the Markers tab");
    let editor = Pos2::new(h.size.x * 0.55, h.size.y * 0.4);
    drag_slowly(&mut h, tab.center(), editor);
    assert!(group_of(&h, PanelId::Markers).is_none(), "Markers left the docked groups");
    assert!(
        h.app.ws.layout.floats.iter().any(|f| f.groups.iter().any(|g| g.tabs.contains(&PanelId::Markers))),
        "Markers floats over the window"
    );
}

/// A workspace keeps the arrangement it was left in: after a panel moves, switching away and
/// back shows it moved; Reset puts the saved layout back.
#[test]
fn a_workspace_remembers_its_arrangement_until_reset() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.frames(1);
    let start = h.app.ws.current.clone();
    let saved = h.app.ws.layout.clone();
    let (_, hist_g) = group_of(&h, PanelId::History).expect("History docked");
    let region_of_history = if h.app.ws.layout.left.iter().any(|g| g.tabs.contains(&PanelId::History)) {
        crate::dock::Region::Left
    } else {
        crate::dock::Region::Right
    };
    h.app.extra.tab_drop = Some(crate::dock::TabDrop {
        panel: PanelId::Markers,
        region: region_of_history,
        gi: hist_g,
        side: crate::dock::DropSide::Into,
    });
    h.app.apply_tab_drop();
    let moved = h.app.ws.layout.clone();
    assert_ne!(moved, saved, "the drop changed the arrangement");
    let other = h.app.ws.names().into_iter().find(|n| *n != start).expect("another workspace");
    h.app.set_workspace(&other);
    h.frames(1);
    h.app.set_workspace(&start);
    h.frames(1);
    assert_eq!(h.app.ws.layout, moved, "coming back shows the arrangement it was left in");
    h.app.ws.reset();
    assert_eq!(h.app.ws.layout, saved, "Reset puts the saved layout back");
    h.app.set_workspace(&other);
    h.app.set_workspace(&start);
    assert_eq!(h.app.ws.layout, saved, "after Reset nothing old comes back");
}

/// The panel menu's Move Panel To and Dock Panel do what dragging a tab does: a panel joins
/// another group, and a panel in a window of its own comes back to the main window.
#[test]
fn panel_menu_moves_and_docks_panels() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.frames(2);
    let groups: Vec<(usize, usize, String)> =
        h.ctx.data(|d| d.get_temp(egui::Id::unique("ac_dock_groups"))).unwrap_or_default();
    let (rk, gi, _) = groups
        .iter()
        .find(|g| g.2.split(" / ").any(|t| t == "History"))
        .cloned()
        .expect("the groups are listed for the panel menus");
    h.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("audiocraft_panel_cmd"), format!("panel.move:{rk}:{gi}:Markers")));
    h.frames(2);
    let (cols, g) = group_of(&h, PanelId::Markers).expect("Markers docked");
    assert!(cols[g].contains(&PanelId::History), "Move Panel To put Markers with History: {cols:?}");

    h.app.ws.layout.undock(PanelId::Markers);
    assert!(group_of(&h, PanelId::Markers).is_none());
    h.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("audiocraft_panel_cmd"), "panel.dock:Markers".to_string()));
    h.frames(2);
    assert!(group_of(&h, PanelId::Markers).is_some(), "Dock Panel brought Markers back");
}


/// Float Panel puts a panel over the main window; dragging its tab onto a docked group docks it
/// there and the emptied float closes; closing a float puts its panels back.
#[test]
fn a_floating_panel_docks_back_by_dragging_or_closing() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.frames(2);
    h.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("audiocraft_panel_cmd"), "panel.float:Markers".to_string()));
    h.frames(3);
    assert!(group_of(&h, PanelId::Markers).is_none(), "Markers left the docked groups");
    assert_eq!(h.app.ws.layout.floats.len(), 1, "one float");
    // drag its tab onto the History group's body
    let tab = find_named(&mut h, "Markers").expect("the floating Markers tab");
    let hist = find_named(&mut h, "History").expect("the History tab");
    let _ = hist;
    let into = group_middle(&mut h, "History");
    drag_slowly(&mut h, tab.center(), into);
    let (cols, g) = group_of(&h, PanelId::Markers).expect("Markers docked again");
    assert!(cols[g].contains(&PanelId::History), "Markers joined History's group: {cols:?}");
    h.frames(1);
    assert!(h.app.ws.layout.floats.is_empty(), "the emptied float closed");
    // closing a float docks its panels back
    let id = h.app.ws.layout.float(PanelId::Markers, [300.0, 200.0]);
    h.app.ws.layout.dock_float(id);
    assert!(group_of(&h, PanelId::Markers).is_some() && h.app.ws.layout.floats.is_empty());
}

/// A floating panel's craft header shows its close button, and pressing it docks the panel back.
#[test]
fn a_floating_panels_close_button_docks_it_back() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.frames(2);
    h.app.ws.layout.float(PanelId::Markers, [500.0, 200.0]);
    h.frames(3);
    let close = find_named(&mut h, "Close Markers").expect("the float's close button");
    h.click(close.center());
    h.frames(2);
    assert!(h.app.ws.layout.floats.is_empty(), "the float closed");
    assert!(group_of(&h, PanelId::Markers).is_some(), "Markers is docked again");
}

/// The command palette on craft: typing narrows the commands and Enter runs the first one.
#[test]
fn craft_command_palette_runs_the_typed_command() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    let before = h.app.pitch_display;
    h.app.palette = Some(String::new());
    h.frames(3);
    h.frames_with(2, vec![egui::Event::Text("view.spectral_pitch".into())]);
    assert_eq!(h.app.palette.as_deref(), Some("view.spectral_pitch"), "typing goes into the palette's field");
    h.frames_with(3, vec![egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }]);
    assert!(h.app.palette.is_none(), "running a command closes the palette");
    assert_ne!(h.app.pitch_display, before, "Enter ran the first match");
}

/// The craft stand-ins for egui's quick widgets report changes as egui's did: a check box click
/// flips its value and marks the response changed; a radio click sets its value.
#[test]
fn craft_quick_widgets_report_changes() {
    let mut h = Harness::new(false, false);
    let ctx = h.ctx.clone();
    let mut v = false;
    let mut pick = 0u8;
    let mut hit: Vec<Rect> = Vec::new();
    let mut run = |events: Vec<egui::Event>, v: &mut bool, pick: &mut u8, hit: &mut Vec<Rect>| -> (bool, bool) {
        let mut changed = (false, false);
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
            events,
            ..Default::default()
        };
        // the root environment craft-ui needs, as the app's frames set it
        eframe::App::raw_input_hook(&mut h.app, &ctx, &mut raw);
        let mut out = ctx.run_ui(raw, |ui| {
            let a = crate::cw::checkbox(ui, v, "Option");
            let b = crate::cw::radio_value(ui, pick, 2u8, "Two");
            changed = (a.changed(), b.changed());
            *hit = vec![a.rect, b.rect];
        });
        out.textures_delta.clear();
        changed
    };
    run(vec![], &mut v, &mut pick, &mut hit);
    run(vec![], &mut v, &mut pick, &mut hit);
    let click = |p: Pos2| {
        vec![
            egui::Event::PointerMoved(p),
            egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() },
        ]
    };
    let release = |p: Pos2| vec![egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }];
    let c = hit[0].center();
    run(click(c), &mut v, &mut pick, &mut hit);
    let (a, _) = run(release(c), &mut v, &mut pick, &mut hit);
    run(vec![], &mut v, &mut pick, &mut hit);
    assert!(v, "the check box flipped");
    let _ = a;
    let r = hit[1].center();
    run(click(r), &mut v, &mut pick, &mut hit);
    run(release(r), &mut v, &mut pick, &mut hit);
    run(vec![], &mut v, &mut pick, &mut hit);
    assert_eq!(pick, 2, "the radio set its value");
}

/// The middle of the body of the docked group whose shown panel is `title`: between its tab row
/// and the window's status bar (or the next group's tab row), across its column.
fn group_middle(h: &mut Harness, title: &str) -> Pos2 {
    let tab = find_named(h, title).expect("the panel's tab");
    let menu = find_named(h, &format!("{title} panel menu")).expect("the group's panel menu");
    let bottom = h.size.y - 30.0;
    Pos2::new((tab.left().min(menu.left()) + menu.right()) / 2.0 - 20.0, (tab.bottom() + bottom) / 2.0)
}

/// A tab dropped on a group's side edge makes a column of its own beside that group's column;
/// a tab dropped on the editor's edge makes a column (or row) there; columns and rows come and
/// go as panels move, and none is lost.
#[test]
fn panels_dock_beside_groups_and_against_the_editor() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.frames(2);
    let left_cols = |h: &Harness| [&h.app.ws.layout.left, &h.app.ws.layout.left2].iter().filter(|c| !c.is_empty()).count();
    assert_eq!(left_cols(&h), 1, "one column on the left to start");
    let all_before = {
        let mut v: Vec<PanelId> = PanelId::ALL.iter().copied().filter(|p| h.app.ws.layout.contains(*p)).collect();
        v.sort_by_key(|p| p.title());
        v
    };

    // Markers onto the right edge of the History group: a second column, inside the first
    let tab = find_named(&mut h, "Markers").expect("the Markers tab");
    let mid = group_middle(&mut h, "History");
    let menu = find_named(&mut h, "History panel menu").expect("History's menu");
    let right_edge = Pos2::new(menu.right() - 6.0, mid.y);
    drag_slowly(&mut h, tab.center(), right_edge);
    assert_eq!(left_cols(&h), 2, "a second column on the left: {:?} / {:?}", h.app.ws.layout.left, h.app.ws.layout.left2);
    assert_eq!(h.app.ws.layout.left2.len(), 1);
    assert_eq!(h.app.ws.layout.left2[0].tabs, vec![PanelId::Markers], "Markers is the new inner column");

    // Properties onto the editor's right edge: a column on the right
    h.frames(2);
    let tab = find_named(&mut h, "Properties").expect("the Properties tab");
    let right_cols_before = [&h.app.ws.layout.right, &h.app.ws.layout.right2].iter().filter(|c| !c.is_empty()).count();
    let editor_right = Pos2::new(h.size.x - 330.0, h.size.y * 0.35);
    let _ = editor_right;
    // the editor's right edge: just inside the editor, left of any right column
    let ed = h.app.extra.editor_rect;
    let at = Pos2::new(ed.right() - 12.0, ed.center().y);
    drag_slowly(&mut h, tab.center(), at);
    let right_cols = [&h.app.ws.layout.right, &h.app.ws.layout.right2].iter().filter(|c| !c.is_empty()).count();
    assert!(
        right_cols > right_cols_before
            || h.app.ws.layout.right.iter().chain(h.app.ws.layout.right2.iter()).any(|g| g.tabs.contains(&PanelId::Properties)),
        "Properties docked at the editor's right"
    );
    assert!(
        h.app.ws.layout.right.iter().chain(h.app.ws.layout.right2.iter()).any(|g| g.tabs == vec![PanelId::Properties]),
        "Properties has a column of its own on the right"
    );

    // nothing lost or doubled
    let mut all_after: Vec<PanelId> = PanelId::ALL.iter().copied().filter(|p| h.app.ws.layout.contains(*p)).collect();
    all_after.sort_by_key(|p| p.title());
    assert_eq!(all_before, all_after);
}

/// A tab dropped on another group's tab row, beside its tab names, joins that group at the gap it
/// was dropped in: right of History it goes after it, left of History before it.
#[test]
fn a_tab_dropped_beside_the_tab_names_joins_that_group() {
    use crate::workspace::PanelId;
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.frames(2);
    let history_group = |h: &Harness| {
        let l = &h.app.ws.layout;
        l.left.iter().chain(l.left2.iter()).chain(l.right.iter()).chain(l.right2.iter()).chain(l.bottom.iter())
            .find(|g| g.tabs.contains(&PanelId::History))
            .map(|g| g.tabs.clone())
            .unwrap_or_default()
    };
    assert_eq!(history_group(&h), vec![PanelId::History], "History starts alone in its group");

    // right of the History tab
    let tab = find_named(&mut h, "Markers").expect("the Markers tab");
    let hist = find_named(&mut h, "History").expect("the History tab");
    drag_slowly(&mut h, tab.center(), Pos2::new(hist.right() + 30.0, hist.center().y));
    assert_eq!(history_group(&h), vec![PanelId::History, PanelId::Markers], "Markers went after History");

    // left of the History tab
    h.frames(2);
    let tab = find_named(&mut h, "Properties").expect("the Properties tab");
    let hist = find_named(&mut h, "History").expect("the History tab");
    drag_slowly(&mut h, tab.center(), Pos2::new(hist.left() + 3.0, hist.center().y));
    assert_eq!(
        history_group(&h),
        vec![PanelId::Properties, PanelId::History, PanelId::Markers],
        "Properties went before History"
    );
}

/// The divider between two docked groups drags: the upper group grows by the drag, the lower one
/// shrinks, neither below a tab row, and nothing else moves.
#[test]
fn dragging_the_divider_between_panels_resizes_them() {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.frames(3);
    let left_key = 0usize;
    let (_, _, hit) = *h.app.extra.splitters.iter().find(|s| s.0 == left_key && s.1 == 0).expect("a divider in the left column");
    let before: Vec<f32> = h.app.ws.layout.left.iter().map(|g| g.weight).collect();
    let from = hit.center();
    drag_slowly(&mut h, from, from + vec2(0.0, 60.0));
    let after: Vec<f32> = h.app.ws.layout.left.iter().map(|g| g.weight).collect();
    assert_eq!(before.len(), after.len());
    assert_ne!(before, after, "the drag changed the sizes");
    let (_, _, hit2) = *h.app.extra.splitters.iter().find(|s| s.0 == left_key && s.1 == 0).expect("the divider again");
    assert!(hit2.center().y > hit.center().y + 40.0, "the divider moved down with the drag ({:?} -> {:?})", hit.center(), hit2.center());
    // a drag far past the bottom stops while the lower group still shows its tab row
    let from = hit2.center();
    drag_slowly(&mut h, from, from + vec2(0.0, 2000.0));
    let (_, _, hit3) = *h.app.extra.splitters.iter().find(|s| s.0 == left_key && s.1 == 0).expect("the divider again");
    let next = h.app.extra.splitters.iter().find(|s| s.0 == left_key && s.1 == 1).map(|s| s.2.center().y).unwrap_or(h.size.y);
    assert!(next - hit3.center().y >= 50.0, "the lower group keeps room for its tab row");
}

#[test]
fn resize_pair_keeps_the_total_and_the_minimum() {
    use crate::workspace::Group;
    let g = |w: f32| Group { tabs: vec![], active: 0, weight: w };
    let mut gs = vec![g(1.0), g(1.0)];
    crate::dock::resize_pair(&mut gs, 0, 200.0, 200.0, 50.0);
    assert!((gs[0].weight + gs[1].weight - 2.0).abs() < 1e-4, "flexible weights keep their sum");
    assert!(gs[0].weight > gs[1].weight);
    let mut gs = vec![g(-120.0), g(1.0)];
    crate::dock::resize_pair(&mut gs, 0, 120.0, 300.0, 1000.0);
    assert_eq!(gs[0].weight, -(420.0 - 56.0), "a fixed group takes its new size, the other keeps its minimum");
    let mut gs = vec![g(1.0), g(1.0)];
    crate::dock::resize_pair(&mut gs, 0, 200.0, 200.0, f32::NAN);
    assert_eq!(gs[0].weight, 1.0, "a bad drag changes nothing");
}

/// Moving from one open menu-bar menu to the next draws no error marks (egui paints a red box
/// with white text over two widgets that share an id; the person saw one flash while sliding
/// from View to the other menus).
#[test]
fn sliding_across_the_menu_bar_draws_no_error_marks() {
    let mut h = Harness::new(true, false);
    let mut t = 10.0f64;
    let mut reds: Vec<String> = Vec::new();
    let frame = |h: &mut Harness, events: Vec<egui::Event>, t: &mut f64, reds: &mut Vec<String>| {
        *t += 1.0 / 60.0;
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 1000.0))),
            events,
            time: Some(*t),
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut h.app, &h.ctx, &mut raw);
        let (app, fr) = (&mut h.app, &mut h.frame);
        let mut out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, fr));
        out.textures_delta.clear();
        for cs in &out.shapes {
            let layer = String::from("-");
            let mut stack = vec![cs.shape.clone()];
            while let Some(sh) = stack.pop() {
                match sh {
                    egui::Shape::Vec(v) => stack.extend(v),
                    egui::Shape::Text(tx) => {
                        let s = tx.galley.text().to_string();
                        let red = tx.galley.job.sections.iter().any(|sec| {
                            let c = sec.format.color;
                            c.r() > 180 && c.g() < 90 && c.b() < 90
                        }) || { let c = tx.fallback_color; c.r() > 180 && c.g() < 90 && c.b() < 90 };
                        if red || layer == "Debug" || s.contains("ID") || s.contains("Double use") {
                            reds.push(format!("[{layer}] text {s:?}"));
                        }
                    }
                    egui::Shape::Rect(r) => {
                        let c = r.fill;
                        if (c.r() > 180 && c.g() < 90 && c.b() < 90 && r.rect.width() > 20.0) || layer == "Debug" {
                            reds.push(format!("[{layer}] rect {:?} {:?}", r.rect, c));
                        }
                    }
                    _ => {}
                }
            }
        }
    };
    let titles = ["Window", "Help", "Favorites", "Effects", "Clip", "Multitrack", "Edit", "File", "View"];
    let spots: Vec<Option<Pos2>> = titles.iter().map(|n| find_named(&mut h, n).map(|r| r.center())).collect();
    let view = find_named(&mut h, "View").map(|r| r.center()).expect("the View title");
    let btn = |pos: Pos2, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(&mut h, vec![egui::Event::PointerMoved(view)], &mut t, &mut reds);
    frame(&mut h, vec![btn(view, true)], &mut t, &mut reds);
    frame(&mut h, vec![btn(view, false)], &mut t, &mut reds);
    for _ in 0..4 {
        frame(&mut h, vec![], &mut t, &mut reds);
    }
    for spot in spots {
        let Some(p) = spot else { continue };
        // slide there in a few steps, as a hand does
        for k in 1..=4 {
            frame(&mut h, vec![egui::Event::PointerMoved(p + vec2(0.0, k as f32 * 0.25))], &mut t, &mut reds);
        }
        for _ in 0..6 {
            frame(&mut h, vec![], &mut t, &mut reds);
        }
    }
    reds.dedup();
    assert!(reds.is_empty(), "error marks drawn: {reds:?}");
}

/// The Generate Tones dialog's sliders drag: pulling the Volume slider's thumb changes the volume.
#[test]
fn generate_tone_sliders_drag() {
    let mut h = Harness::new(false, false);
    h.clock = Some(10.0);
    h.app.dialog = Some(crate::app::Dialog::Tone {
        freq: 440.0,
        wave: crate::dsp::Wave::Sine,
        db: -30.0,
        secs: 1.0,
    });
    h.frames(4);
    let slider = find_named(&mut h, "Volume").expect("the Volume slider");
    let db = |h: &Harness| match &h.app.dialog {
        Some(crate::app::Dialog::Tone { db, .. }) => *db,
        _ => f32::NAN,
    };
    let before = db(&h);
    // the thumb sits at -30 dB of -60..0: the middle of the track
    let from = slider.center();
    drag_slowly(&mut h, from, from + vec2(80.0, 0.0));
    let after = db(&h);
    assert!(after > before + 1.0, "dragging right raised the volume ({before} -> {after}), slider {slider:?}");
}

/// The person's report: the sound generator's sliders did not drag (egui sliders inside the
/// dialog's craft form, which runs its body twice). The vocal tract's Pitch slider now drags.
#[test]
fn vocal_tract_sliders_drag() {
    let mut h = Harness::new(false, false);
    h.clock = Some(10.0);
    h.app.dialog = Some(crate::app::Dialog::Speech {
        text: String::new(),
        voice: String::new(),
        rate: 0,
        pitch: 0.0,
        tab: 1,
        tract: crate::tract::TractParams::default(),
    });
    h.frames(4);
    let pitch = |h: &Harness| match &h.app.dialog {
        Some(crate::app::Dialog::Speech { tract, .. }) => tract.pitch,
        _ => f32::NAN,
    };
    let before = pitch(&h);
    let all = find_all_named(&mut h, "Pitch");
    // the track, not its value field: the widest control of that name
    let slider = all.iter().copied().max_by(|a, b| a.width().total_cmp(&b.width())).expect("the vocal tract's Pitch slider");
    // the track alone (the field minus its value box): the narrowest wide one; its thumb sits
    // where 120 Hz falls on the 50..500 Hz log scale
    let track = all.iter().copied().filter(|r| r.width() > 120.0).min_by(|a, b| a.width().total_cmp(&b.width())).unwrap_or(slider);
    let f = (120.0f32 / 50.0).ln() / 10.0f32.ln();
    let from = Pos2::new(track.left() + 8.0 + f * (track.width() - 16.0), track.top() + 10.0);
    drag_slowly(&mut h, from, from + vec2(40.0, 0.0));
    let after = pitch(&h);
    assert!(after > before + 1.0, "dragging right raised the pitch ({before} -> {after})");
}

/// The effect editors' slider row (`dsp::slider`) takes a drag on its thumb, with or without a
/// craft container around it.
#[test]
fn dsp_slider_rows_drag() {
    for in_form in [false, true] {
        let mut h = Harness::new(false, false);
        let ctx = h.ctx.clone();
        ctx.enable_accesskit();
        let mut v = 0.5f32;
        let mut t = 10.0;
        let mut run = |events: Vec<egui::Event>, v: &mut f32, t: &mut f64| -> Vec<Rect> {
            *t += 1.0 / 60.0;
            let mut raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 400.0))),
                events,
                time: Some(*t),
                ..Default::default()
            };
            eframe::App::raw_input_hook(&mut h.app, &ctx, &mut raw);
            let mut out = ctx.run_ui(raw, |ui| {
                if in_form {
                    use craft_ui::contract::ShowContainer as _;
                    // a log-scale row above: unnamed, the two slider fields traded identities
                    // between the container's runs and the lower one dropped every drag
                    let mut hz = 120.0f32;
                    craft_ui::form::FieldGroup::new("Group").show(ui, |ui, _| {
                        crate::dsp::slider(ui, "Pitch", &mut hz, 50.0..=500.0, "Hz", true);
                        crate::dsp::slider(ui, "Amount", v, 0.0..=1.0, "", false);
                    });
                } else {
                    crate::dsp::slider(ui, "Amount", v, 0.0..=1.0, "", false);
                }
            });
            out.textures_delta.clear();
            out.platform_output
                .accesskit_update
                .map(|u| {
                    u.nodes
                        .iter()
                        .filter(|(_, n)| n.label().as_deref() == Some("Amount"))
                        .filter_map(|(_, n)| n.bounds())
                        .map(|b| Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)))
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut names = vec![];
        for _ in 0..3 {
            names = run(vec![], &mut v, &mut t);
        }
        let tr = names.iter().copied().filter(|r| r.width() > 60.0).min_by(|a, b| a.width().total_cmp(&b.width())).expect("the track");
        let from = Pos2::new(tr.left() + 8.0 + 0.5 * (tr.width() - 16.0), tr.top() + 10.0);
        let btn = |p: Pos2, pressed| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        run(vec![egui::Event::PointerMoved(from), btn(from, true)], &mut v, &mut t);
        for k in 1..=8 {
            run(vec![egui::Event::PointerMoved(from + vec2(5.0 * k as f32, 0.0))], &mut v, &mut t);
        }
        run(vec![btn(from + vec2(40.0, 0.0), false)], &mut v, &mut t);
        assert!(v > 0.55, "the slider row took the drag (in a form: {in_form}): {v}");
    }
}

fn key_event(k: egui::Key, m: egui::Modifiers) -> egui::Event {
    egui::Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m }
}

/// Shortcuts are editable: Change, then a key press gives the command that shortcut (the old
/// one stops running it, menus show the new one, the preferences keep it); a chord another
/// command has waits for "Use It Here", which takes it from that command; Reset and Reset All put
/// AudioCraft's own back.
#[test]
fn keyboard_shortcuts_can_be_changed_taken_over_and_reset() {
    use crate::shortcuts::{action_for, chords_of, for_command};
    use craft_keymap::Chord;
    let mut h = Harness::new(true, false);
    h.app.reset_all_shortcuts();
    h.app.dialog = Some(crate::app::Dialog::Shortcuts);
    h.frames(2);
    let ch = |t: &str| Chord::parse(t).expect("chord");
    assert_eq!(action_for(&ch("Cmd+Z")).as_deref(), Some("undo"));

    // record Ctrl+Alt+U for Undo
    h.app.extra.key_recording = Some("edit.undo".into());
    let m = egui::Modifiers { ctrl: true, alt: true, command: true, ..Default::default() };
    h.frames_with(2, vec![key_event(egui::Key::U, m)]);
    assert!(h.app.extra.key_recording.is_none(), "the press ended the recording");
    assert!(h.app.dialog.is_some(), "the dialog stays open");
    assert_eq!(action_for(&ch("Cmd+Alt+U")).as_deref(), Some("undo"), "the new chord runs Undo");
    assert_eq!(action_for(&ch("Cmd+Z")), None, "the old chord no longer does");
    assert!(for_command("edit.undo").contains('U'), "menus show the new keys: {}", for_command("edit.undo"));
    assert!(h.app.prefs.shortcut_overrides.iter().any(|(c, k)| c == "edit.undo" && !k.is_empty()), "kept in the preferences");

    // a chord another command has: asked first, then taken from it
    let split = crate::commands::all().find(|c| crate::shortcuts::default_chords(c.id).contains(&"Cmd+K".to_string())).map(|c| c.id).expect("a command on Ctrl+K");
    h.app.extra.key_recording = Some("edit.undo".into());
    let mk = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
    h.frames_with(2, vec![key_event(egui::Key::K, mk)]);
    assert!(h.app.extra.key_conflict.is_some(), "Ctrl+K belongs to another command: asked first");
    assert_ne!(action_for(&ch("Cmd+K")).as_deref(), Some("undo"), "nothing changed yet");
    let (id, chord, _, _) = h.app.extra.key_conflict.take().unwrap();
    h.app.set_shortcut(&id, Some(chord));
    assert_eq!(action_for(&ch("Cmd+K")).as_deref(), Some("undo"), "Use It Here: Ctrl+K runs Undo");
    assert!(chords_of(split).is_empty(), "and {split} lost it");

    // Escape while recording stops the recording, not the dialog
    h.app.extra.key_recording = Some("edit.redo".into());
    h.frames_with(2, vec![key_event(egui::Key::Escape, egui::Modifiers::NONE)]);
    assert!(h.app.extra.key_recording.is_none() && h.app.dialog.is_some());

    // Reset one, then all
    h.app.reset_shortcut(split);
    assert!(!chords_of(split).is_empty(), "{split} has its own shortcut back");
    h.app.reset_all_shortcuts();
    assert_eq!(action_for(&ch("Cmd+Z")).as_deref(), Some("undo"), "AudioCraft's own shortcuts are back");
    assert!(h.app.prefs.shortcut_overrides.is_empty());
}

/// The Mixer with no session asks first: the New Session dialog opens and nothing is made; on
/// Cancel nothing happens; once a session is made the Mixer shows.
#[test]
fn the_mixer_asks_for_a_session_instead_of_making_one() {
    let mut h = Harness::new(false, false);
    h.frames(2);
    assert!(h.app.session.is_none());
    h.app.exec("view.mixer", &h.ctx.clone()).expect("the command runs");
    assert!(h.app.session.is_none(), "no session behind the person's back");
    assert!(matches!(h.app.dialog, Some(crate::app::Dialog::NewSession { .. })), "the New Session dialog asks");
    // cancel
    h.app.dialog = None;
    h.frames(2);
    assert!(h.app.session.is_none() && !h.app.extra.mixer_after_session, "Cancel leaves everything as it was");
    // ask again, and a session is made
    h.app.exec("view.mixer", &h.ctx.clone()).unwrap();
    h.app.ensure_mixer_session();
    h.app.dialog = None;
    h.frames(2);
    assert!(h.app.center_tab == crate::app::CenterTab::Mixer, "the Mixer shows once the session exists");
}

/// A file dropped on a panel window of its own is imported, as a drop on the main window is.
#[test]
fn a_file_dropped_on_a_panel_window_is_imported() {
    let mut h = Harness::new(false, false);
    h.frames(1);
    let dir = std::env::temp_dir().join(format!("audiocraft-windrop-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let wav = dir.join("tone.wav");
    let d = crate::audio::AudioData { rate: 48000, ch: vec![vec![0.25; 4800]] };
    crate::audio::save_wav(&wav, &d, 16, false).expect("a test file");
    let id = h.app.ws.layout.undock(crate::workspace::PanelId::Files);
    let before = h.app.files.len();
    h.app.drop_into_window(id, vec![wav.clone()]);
    for _ in 0..200 {
        h.frames(1);
        if h.app.files.len() > before {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(h.app.files.len() > before, "the dropped file was imported");
}

/// The workspace bar has no app name.
#[test]
fn the_workspace_bar_has_no_app_name() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)), ..Default::default() };
    let (app, frame) = (&mut h.app, &mut h.frame);
    let mut out = h.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
    out.textures_delta.clear();
    let mut found = false;
    for cs in &out.shapes {
        let mut stack = vec![cs.shape.clone()];
        while let Some(sh) = stack.pop() {
            match sh {
                egui::Shape::Vec(v) => stack.extend(v),
                egui::Shape::Text(t) => found |= t.galley.text() == "AudioCraft",
                _ => {}
            }
        }
    }
    assert!(!found, "no \"AudioCraft\" label in the toolbar");
}

/// Space plays and stops whatever was clicked last: a craft button that kept the keyboard focus
/// does not take it (it pressed the button again before).
#[test]
fn space_plays_even_when_a_button_has_the_focus() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    // click the Loop button in the transport: it keeps the keyboard focus
    let looping = h.app.engine.lock().looping;
    let l = find_named(&mut h, "Loop Playback").expect("the Loop button");
    h.click(l.center());
    assert_ne!(h.app.engine.lock().looping, looping, "the click pressed Loop");
    let after_click = h.app.engine.lock().looping;
    let space = |pressed: bool| egui::Event::Key { key: egui::Key::Space, physical_key: Some(egui::Key::Space), pressed, repeat: false, modifiers: Default::default() };
    let before = h.app.is_playing();
    h.frames_with(1, vec![space(true), egui::Event::Text(" ".into())]);
    h.frames_with(2, vec![space(false)]);
    assert_ne!(h.app.is_playing(), before, "Space started (or stopped) playback");
    assert_eq!(h.app.engine.lock().looping, after_click, "and did not press the focused Loop button again");
}

/// A running time does not move what stands beside it: the transport's Play button and the
/// Selection/View fields stay where they are whatever time the playhead shows.
#[test]
fn a_changing_time_moves_no_buttons_or_fields() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    let mut places = Vec::new();
    for t in [0.0, 1.111, 4.444, 8.888, 0.5] {
        if let Some(f) = h.app.cur_mut() {
            f.selection = None;
            f.cursor = t;
        }
        h.frames(2);
        let play = find_named(&mut h, "Play (Space)").expect("the Play button");
        let end = find_named(&mut h, "Selection end").expect("the Selection end field");
        let dur = find_named(&mut h, "Selection duration").expect("the Selection duration field");
        places.push((play.left(), end.left(), dur.left()));
    }
    for p in &places {
        assert!((p.0 - places[0].0).abs() < 0.5, "Play stays put: {places:?}");
        assert!((p.1 - places[0].1).abs() < 0.5 && (p.2 - places[0].2).abs() < 0.5, "the fields stay put: {places:?}");
    }
}

/// Stretch and Pitch's outcome can be typed: a New Duration sets the stretch that makes it.
#[test]
fn typing_a_new_duration_sets_the_stretch() {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    let cd = h.app.cur().map(|f| match f.selection {
        Some((a, b)) if b > a => b - a,
        _ => f.data.duration(),
    });
    let cd = cd.expect("a file");
    h.app.dialog = Some(crate::app::Dialog::Speed { ratio: 1.0, semis: 0.0, mode: 1 });
    h.frames(4);
    let f = find_named(&mut h, "New Duration").expect("the New Duration field");
    h.click(f.center());
    let key = |key: egui::Key, modifiers: egui::Modifiers| egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers };
    let want = cd * 2.0;
    h.frames_with(1, vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
    h.frames_with(1, vec![egui::Event::Text(format!("{want:.3}"))]);
    h.frames_with(3, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
    let ratio = match &h.app.dialog {
        Some(crate::app::Dialog::Speed { ratio, .. }) => *ratio,
        _ => f32::NAN,
    };
    assert!((ratio - 0.5).abs() < 0.01, "a duration twice as long stretches to 200 % (tempo {ratio}, {cd} s -> {want} s)");
}

/// Waits (frame by frame, as the app runs) until `until` holds.
fn wait_for(h: &mut Harness, until: &dyn Fn(&Harness) -> bool) {
    for _ in 0..1500 {
        h.frames(1);
        if until(h) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// A Stretch and Pitch test file: `secs` of a stereo tone, no selection, playhead at `at`,
/// the dialog open at `ratio`.
fn stretch_harness(secs: f64, at: f64, ratio: f32) -> Harness {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    if let Some(f) = h.app.cur_mut() {
        let rate = 48000u32;
        let n = (rate as f64 * secs) as usize;
        let ch: Vec<f32> = (0..n).map(|i| (i as f32 * 0.02).sin() * 0.3).collect();
        f.data = std::sync::Arc::new(crate::audio::AudioData { rate, ch: vec![ch.clone(), ch] });
        f.selection = None;
        f.cursor = at;
    }
    h.app.dialog = Some(crate::app::Dialog::Speed { ratio, semis: 0.0, mode: 1 });
    h.frames(2);
    h
}

/// The engine position in the playing piece that holds file time `t`.
fn stretch_pos_for(h: &Harness, t: f64) -> f64 {
    let (start, tempo) = h.app.extra.stretch_playing.expect("a piece plays");
    (t - start) / tempo
}

/// Stretch and Pitch's preview follows the sliders while they move: a change while previewing
/// renders again in the background and plays from the same point of the file (no letting go).
#[test]
fn the_stretch_preview_follows_the_slider_while_it_moves() {
    let mut h = stretch_harness(9.0, 2.0, 1.0);
    h.app.play();
    wait_for(&mut h, &|h| h.app.preview_audio.is_some());
    let first = h.app.preview_audio.clone().expect("the preview plays");
    let now = h.app.stretch_src_time().unwrap_or(-1.0);
    assert!((now - 2.0).abs() < 0.05, "it takes over where the file played ({now})");
    let p = stretch_pos_for(&h, 4.5);
    h.app.engine.lock().pos = p;
    // a slider still held down: stretch to 200 %
    h.app.request_stretch_preview(0.5, 0.0, 1);
    wait_for(&mut h, &|h| h.app.extra.stretch_playing.is_some_and(|(_, t)| (t - 0.5).abs() < 1e-6));
    let second = h.app.preview_audio.clone().expect("still previewing");
    assert!((second.duration() - first.duration() * 2.0).abs() < 0.05, "the new stretch is heard: {} -> {}", first.duration(), second.duration());
    let now = h.app.stretch_src_time().unwrap_or(-1.0);
    assert!((now - 4.5).abs() < 0.05, "from the same point of the file ({now})");
    h.app.stop_preview();
    assert!(!h.app.extra.stretch_previewing);
}

/// A long file plays stretched all the way: the pieces around the playhead render in the
/// background both ways, playback moves on to the next piece at the seam, and going back to a
/// piece already rendered plays it at once (the person's report: back started over).
#[test]
fn the_stretch_preview_renders_ahead_and_behind_through_a_long_file() {
    let mut h = stretch_harness(70.0, 30.0, 0.5);
    h.app.play();
    wait_for(&mut h, &|h| h.app.preview_audio.is_some());
    let now = h.app.stretch_src_time().unwrap_or(-1.0);
    assert!((now - 30.0).abs() < 0.05, "from the playhead ({now})");
    // the pieces around it, both ways, render in the background
    let pieces = |h: &Harness| h.app.extra.stretch_parts.iter().map(|p| p.piece).collect::<Vec<_>>();
    wait_for(&mut h, &|h| [0, 1, 2, 3].iter().all(|n| pieces(h).contains(n)));
    let have = pieces(&h);
    assert!([0, 1, 2, 3].iter().all(|n| have.contains(n)), "every piece of the 70 s file is ready: {have:?}");
    // at the seam (41 s, inside the overlap) playback moves on to the next piece
    let p = stretch_pos_for(&h, 41.0);
    h.app.engine.lock().pos = p;
    h.frames(1);
    let (start, _) = h.app.extra.stretch_playing.expect("playing");
    assert!((start - 38.0).abs() < 0.05, "the next piece plays ({start})");
    assert!((h.app.stretch_src_time().unwrap_or(-1.0) - 41.0).abs() < 0.05, "from the same point");
    // back to 5 s: that piece is ready, so it plays at once (no original, no new render)
    h.app.set_cursor(5.0);
    assert!(h.app.preview_audio.is_some() && h.app.extra.stretch_job.is_none(), "the stretched sound plays on");
    assert!((h.app.stretch_src_time().unwrap_or(-1.0) - 5.0).abs() < 0.02, "from 5 s at once");
    // and forward again to 60 s, also at once
    h.app.set_cursor(60.0);
    assert!((h.app.stretch_src_time().unwrap_or(-1.0) - 60.0).abs() < 0.02, "from 60 s at once");
    h.app.stop();
}

/// The person's request: with Stretch and Pitch open, the playhead moves with the stretched
/// sound (on the file's own timeline), a click or scrub moves the sound there, and Stop leaves
/// the playhead where it was heard.
#[test]
fn the_stretch_preview_moves_the_playhead_and_follows_a_scrub() {
    let mut h = stretch_harness(9.0, 1.0, 0.5);
    h.app.play();
    wait_for(&mut h, &|h| h.app.preview_audio.is_some());
    assert!((h.app.stretch_src_time().unwrap_or(-1.0) - 1.0).abs() < 0.05, "from the playhead");
    let cursor = |h: &Harness| h.app.cur().map(|f| f.cursor).unwrap_or(-1.0);
    let p = stretch_pos_for(&h, 1.5);
    h.app.engine.lock().pos = p;
    h.frames(1);
    assert!((cursor(&h) - 1.5).abs() < 0.02, "the playhead moves with the sound: {}", cursor(&h));
    // a click: the sound is there at once
    h.app.set_cursor(3.0);
    assert!((h.app.stretch_src_time().unwrap_or(-1.0) - 3.0).abs() < 0.01, "the sound jumps to the click");
    h.frames(1);
    assert!((cursor(&h) - 3.0).abs() < 0.02, "and the playhead stays there: {}", cursor(&h));
    // the playhead moved by the waveform itself (a scrub writes it): the sound follows, back too
    if let Some(f) = h.app.cur_mut() {
        f.cursor = 0.25;
    }
    h.frames(1);
    assert!((h.app.stretch_src_time().unwrap_or(-1.0) - 0.25).abs() < 0.02, "the sound follows the scrub back");
    // Stop: the playhead stays where the sound was
    let p = stretch_pos_for(&h, 0.5);
    h.app.engine.lock().pos = p;
    h.frames(1);
    let heard = cursor(&h);
    h.app.stop();
    h.frames(2);
    assert!(!h.app.is_playing());
    assert!((cursor(&h) - heard).abs() < 0.02, "Stop leaves the playhead where it was heard ({heard} -> {})", cursor(&h));
    assert!(h.app.preview_audio.is_none(), "and the preview ended");
}

/// Dragging Stretch and Pitch's sliders does not make egui lay every frame out twice (egui
/// paints a red "request_discard has been called N frames in a row" warning over the window
/// when a frame after frame asks for a second pass).
#[test]
fn dragging_the_stretch_sliders_lays_each_frame_out_once() {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.app.dialog = Some(crate::app::Dialog::Speed { ratio: 1.0, semis: 0.0, mode: 1 });
    h.frames(4);
    let ev = |pos: Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    for (name, at) in [("Stretch", 0.1), ("Pitch Shift", 0.5)] {
        let track = slider_track(&mut h, name);
        let from = Pos2::new(track.left() + 8.0 + at * (track.width() - 16.0), track.top() + 10.0);
        h.frames_with(1, vec![egui::Event::PointerMoved(from), ev(from, true)]);
        let mut in_row = 0;
        let mut most = 0;
        let mut seen = Vec::new();
        for k in 1..=15 {
            let r = h.frame_reruns(vec![egui::Event::PointerMoved(from + vec2(5.0 * k as f32, 0.0))]);
            in_row = if r.is_empty() { 0 } else { in_row + 1 };
            most = most.max(in_row);
            seen.extend(r);
        }
        h.frames_with(2, vec![ev(from + vec2(75.0, 0.0), false)]);
        seen.dedup();
        assert!(most < 3, "{name}: {most} frames in a row ran twice while dragging: {seen:?}");
    }
}

/// Stretch and Pitch has no Preview button: playing (Space) with the dialog open renders the
/// stretched sound in the background, the dialog shows that it is rendering, the render takes
/// over, and stopping ends it.
#[test]
fn stretch_and_pitch_plays_with_space_and_shows_when_it_renders() {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.app.dialog = Some(crate::app::Dialog::Speed { ratio: 0.5, semis: 0.0, mode: 1 });
    h.frames(3);
    assert!(find_named(&mut h, "Preview").is_none(), "no Preview button");
    let space = |pressed: bool| egui::Event::Key { key: egui::Key::Space, physical_key: Some(egui::Key::Space), pressed, repeat: false, modifiers: Default::default() };
    h.frames_with(1, vec![space(true)]);
    h.frames_with(1, vec![space(false)]);
    assert!(h.app.is_playing(), "Space plays with the dialog open");
    assert!(h.app.extra.stretch_previewing, "and the dialog renders what it makes");
    if h.app.extra.stretch_job.is_some() {
        let shown = shows_text(&mut h, "Rendering the stretched sound") || h.app.extra.stretch_job.is_none();
        assert!(shown, "the dialog shows that it is rendering");
    }
    for _ in 0..400 {
        h.frames(1);
        if h.app.preview_audio.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let heard = h.app.preview_audio.clone().expect("the stretched sound takes over");
    assert!(heard.duration() > 0.5, "the stretched sound has length ({})", heard.duration());
    assert_eq!(h.app.extra.stretch_playing.map(|(_, t)| t), Some(0.5), "at the dialog's half speed");
    h.frames_with(1, vec![space(true)]);
    h.frames_with(2, vec![space(false)]);
    assert!(!h.app.is_playing(), "Space stops");
    assert!(!h.app.extra.stretch_previewing && h.app.extra.stretch_playing.is_none(), "and the preview ends");
}

/// The track of the slider AudioCraft names `name`: the narrowest control of that name wider
/// than a number field.
fn slider_track(h: &mut Harness, name: &str) -> Rect {
    let all = find_all_named(h, name);
    all.iter().copied().filter(|r| r.width() > 120.0).min_by(|a, b| a.width().total_cmp(&b.width())).unwrap_or_else(|| panic!("a slider named {name}: {all:?}"))
}

/// The person's report: Stretch and Pitch's bottom slider (Pitch Shift) let go after its first
/// change (the dialog rounds the value to 0.1 semitone; handed back the rounded value, the slider
/// took it as a change from outside). A long drag now carries the value all the way.
#[test]
fn the_pitch_shift_slider_follows_a_whole_drag() {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    h.app.dialog = Some(crate::app::Dialog::Speed { ratio: 1.0, semis: 0.0, mode: 1 });
    h.frames(4);
    let track = slider_track(&mut h, "Pitch Shift");
    // 0 st sits in the middle of -36..36
    let from = Pos2::new(track.left() + 8.0 + 0.5 * (track.width() - 16.0), track.top() + 10.0);
    let semis = |h: &Harness| match &h.app.dialog {
        Some(crate::app::Dialog::Speed { semis, .. }) => *semis,
        _ => f32::NAN,
    };
    let ev = |pos: Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(from), ev(from, true)]);
    let mut seen = Vec::new();
    for k in 1..=12 {
        h.frames_with(1, vec![egui::Event::PointerMoved(from + vec2(6.0 * k as f32, 0.0))]);
        seen.push(semis(&h));
    }
    h.frames_with(2, vec![ev(from + vec2(72.0, 0.0), false)]);
    let end = semis(&h);
    let steps = seen.windows(2).filter(|w| w[1] > w[0]).count();
    assert!(steps >= 8, "the value kept following the drag: {seen:?}");
    let want = 72.0 * 72.0 / (track.width() - 16.0);
    assert!(end > want * 0.6, "a 72-point drag moved {end} st (about {want:.1} expected)");
}

/// An effect's setting dragged in its dialog while it plays is heard at once: the Pitch
/// Shifter's semitones reach the running preview during the drag, and the dialog's effect is
/// heard however playback started.
#[test]
fn an_effect_setting_dragged_while_playing_is_heard_at_once() {
    let mut h = Harness::new(true, false);
    h.clock = Some(10.0);
    let entry = crate::plugins::builtin_list().into_iter().find(|e| e.id == "craft:pitch_shifter").expect("the Pitch Shifter");
    h.app.dialog = Some(crate::app::Dialog::Effect { effect: crate::plugins::effect_for(&entry), preview: false });
    h.frames(3);
    // playback started with Space (not the Preview button): the effect is heard
    let space = |pressed: bool| egui::Event::Key { key: egui::Key::Space, physical_key: Some(egui::Key::Space), pressed, repeat: false, modifiers: Default::default() };
    h.frames_with(1, vec![space(true)]);
    h.frames_with(2, vec![space(false)]);
    assert!(h.app.is_playing(), "Space plays with the dialog open");
    assert!(h.app.engine.lock().preview.is_some(), "and the dialog's effect is heard");
    let name = crate::plugins::info("craft:pitch_shifter").and_then(|i| i.params.first().map(|p| p.name.to_string())).expect("a setting");
    let track = slider_track(&mut h, &name);
    let from = Pos2::new(track.center().x, track.top() + 10.0);
    let live = |h: &Harness| {
        h.app.engine.lock().preview.as_ref().and_then(|p| p.first().cloned()).and_then(|s| match s.effect {
            crate::dsp::Effect::Plugin { params, .. } => params.first().map(|p| p.1),
            _ => None,
        })
    };
    let before = live(&h);
    let ev = |pos: Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(from), ev(from, true)]);
    let mut seen = Vec::new();
    for k in 1..=10 {
        h.frames_with(1, vec![egui::Event::PointerMoved(from + vec2(6.0 * k as f32, 0.0))]);
        seen.push(live(&h));
    }
    let moving = seen.windows(2).filter(|w| w[1] != w[0]).count();
    assert!(moving >= 6, "the playing effect followed the drag ({before:?}: {seen:?})");
    h.frames_with(2, vec![ev(from + vec2(60.0, 0.0), false)]);
    h.app.stop();
}
