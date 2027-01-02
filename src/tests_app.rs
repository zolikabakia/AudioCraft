//! Whole-app edge-case tests: the real `App` drawn frame by frame through egui (no window,
//! no sound card, no native dialogs, no plug-ins), with every command run in several states.
//! A command may refuse (an error message is fine); it must never panic, and every frame drawn
//! after it (with whatever dialog it opened) must not panic either.

use crate::app::{App, CenterTab, Dialog, Mode};
use crate::dock::CloseItem;
use crate::video::{VideoFrame, VideoInfo, VideoMedia, VideoState};
use egui::{Pos2, Rect, vec2};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A mouse button event at `pos` (`pressed`: down, else up) with `mods` held.
pub(crate) fn pointer(pos: Pos2, button: egui::PointerButton, pressed: bool, mods: egui::Modifiers) -> egui::Event {
    egui::Event::PointerButton { pos, button, pressed, modifiers: mods }
}

/// The primary (left) button at `pos`, down or up, no keys held.
pub(crate) fn primary(pos: Pos2, pressed: bool) -> egui::Event {
    pointer(pos, egui::PointerButton::Primary, pressed, egui::Modifiers::NONE)
}

/// A take saved as `name` in `test_dir(tag)` (a -12 dB tone), opened with an Amplify edit (to
/// -3 dB) not saved yet, and placed in a new Multitrack session: the folder, the take's own file,
/// the harness and the file's id (the session save tests).
pub(crate) fn edited_take(tag: &str, name: &str) -> (PathBuf, PathBuf, Harness, u64) {
    // emptied first: a folder left by an earlier run whose process had the same id (Windows
    // reuses them) held a session file, and "the session was not written" failed (ISSUES #338)
    let dir = fresh_test_dir(tag);
    let own = dir.join(name);
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_any(&own, &d, 16, false, false).unwrap();
    let mut h = Harness::new(false, true);
    let id = h.app.add_file(name.into(), Some(own.clone()), d, 16, false, "test");
    let louder = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -3.0);
    h.app.file_mut(id).unwrap().push("Amplify", louder);
    h.app.insert_into_multitrack(id);
    (dir, own, h, id)
}

/// A key event (`pressed`: down, else up) with `mods` held, by the key's meaning only (no
/// physical key).
pub(crate) fn logical_key(k: egui::Key, mods: egui::Modifiers, pressed: bool) -> egui::Event {
    egui::Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: mods }
}

/// Key `k` pressed, nothing held (by its meaning only).
pub(crate) fn key_down(k: egui::Key) -> egui::Event {
    logical_key(k, egui::Modifiers::NONE, true)
}

/// The built-in effect called `name`, at its default settings.
pub(crate) fn effect_named(name: &str) -> crate::dsp::Effect {
    crate::dsp::Effect::all_defaults().into_iter().find(|e| e.name() == name).expect(name)
}

/// A rack of the built-in effects called `names`, in order, at their default settings.
pub(crate) fn named_slots(names: &[&str]) -> Vec<crate::dsp::EffectSlot> {
    names.iter().map(|n| crate::dsp::EffectSlot::new(effect_named(n))).collect()
}

/// A temporary folder `<tag>-<this process>`, made if missing (the tests' files go there), and
/// emptied the first time this run asks for it: one of that name left by an earlier run whose
/// process had the same id (Windows reuses them) held that run's files (ISSUES #338, #867).
pub(crate) fn test_dir(tag: &str) -> PathBuf {
    static SEEN: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
    let d = test_path(tag);
    if crate::console::lock(&SEEN).insert(tag.to_string()) {
        let _ = std::fs::remove_dir_all(&d);
    }
    let _ = std::fs::create_dir_all(&d);
    d
}

/// `test_dir`, emptied first: a fresh folder for one test.
pub(crate) fn fresh_test_dir(tag: &str) -> PathBuf {
    let _ = std::fs::remove_dir_all(test_path(tag));
    test_dir(tag)
}

pub(crate) fn test_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("{tag}-{}", std::process::id()))
}

pub struct Harness {
    pub ctx: egui::Context,
    pub app: App,
    pub(crate) frame: eframe::Frame,
    pub(crate) size: egui::Vec2,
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

/// The texts among `shapes` (walking nested shape lists), with where each sits.
pub fn shape_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, Rect)> {
    let mut texts = Vec::new();
    for cs in shapes {
        let mut stack = vec![cs.shape.clone()];
        while let Some(s) = stack.pop() {
            match s {
                egui::Shape::Vec(v) => stack.extend(v),
                egui::Shape::Text(t) => texts.push((t.galley.text().to_string(), t.visual_bounding_rect())),
                _ => {}
            }
        }
    }
    texts
}

impl Harness {
    pub fn new(demo: bool, multi: bool) -> Harness {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        // a screenshot path keeps the app from opening the sound card on its second frame
        let shot =
            std::env::temp_dir().join(format!("audiocraft-test-shot-{}.png", std::process::id()));
        // each test starts with an empty Script window (the draft is shared by the process's tests)
        let _ = std::fs::remove_file(crate::prefs::config_dir().unwrap_or_default().join("script-draft.json"));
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

    /// A harness around an app made by the caller, no frame drawn yet.
    pub fn from_app(ctx: egui::Context, app: App) -> Harness {
        Harness { ctx, app, frame: eframe::Frame::_new_kittest(), size: vec2(1600.0, 1000.0), clock: None }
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
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events: events.take().unwrap_or_default(),
                time: self.clock,
                ..Default::default()
            };
            self.pass(raw);
        }
    }

    /// The accessibility tree of the next frame (AccessKit switched on): its nodes.
    pub fn accesskit_nodes(&mut self) -> Vec<(egui::accesskit::NodeId, egui::accesskit::Node)> {
        self.ctx.enable_accesskit();
        let raw = self.raw();
        self.pass(raw).platform_output.accesskit_update.map(|u| u.nodes).unwrap_or_default()
    }

    /// A frame's input with nothing in it but the window's size.
    pub fn raw(&self) -> egui::RawInput {
        egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), ..Default::default() }
    }

    /// One frame of `raw` through the app, as eframe runs it: the raw-input hook first (it feeds
    /// craft-ui's root env, so the tests run the same key routing the real window does). Its
    /// output, with the GPU uploads (the font atlas, images) dropped: there is no GPU here.
    pub fn pass(&mut self, mut raw: egui::RawInput) -> egui::FullOutput {
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        out.textures_delta.clear();
        out
    }

    pub fn frames(&mut self, n: usize) {
        self.frames_with(n, vec![]);
    }

    /// One frame of `raw` without the raw-input hook (as the tests that read what was painted
    /// ran it); its output, the GPU uploads dropped (a character new on screen brings one).
    pub fn pass_no_hook(&mut self, raw: egui::RawInput) -> egui::FullOutput {
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        out.textures_delta.clear();
        out
    }

    /// Every text painted in a plain frame (see `pass_no_hook`), with where it sits.
    pub fn painted_texts(&mut self) -> Vec<(String, Rect)> {
        let raw = self.raw();
        let out = self.pass_no_hook(raw);
        shape_texts(&out.shapes)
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
        if let Some(c) = self.clock.as_mut() {
            *c += 1.0 / 60.0;
        }
        let dropped: Vec<egui::DroppedFileHandle> = paths
            .into_iter()
            .map(|path| std::sync::Arc::new(TestDroppedFile(path)) as egui::DroppedFileHandle)
            .collect();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events: vec![egui::Event::PointerMoved(p)],
            dropped_files: dropped,
            time: self.clock,
            ..Default::default()
        };
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        out.textures_delta.clear();
    }

    /// A click at `p` (press and release), then a frame for it to take effect.
    pub fn click(&mut self, p: Pos2) {
        let ev = |pressed| primary(p, pressed);
        self.frames_with(1, vec![egui::Event::PointerMoved(p), ev(true)]);
        self.frames_with(2, vec![ev(false)]);
    }

    /// A click at `p` with modifier keys held (press and release). The modifiers are set for
    /// both the press and the release, then cleared again.
    pub fn click_mods(&mut self, p: Pos2, mods: egui::Modifiers) {
        let ev = |pressed| pointer(p, egui::PointerButton::Primary, pressed, mods);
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

    /// Press at `from`, move to `to` over `steps` frames, a step each, then release there.
    pub fn drag_in_steps(&mut self, from: Pos2, to: Pos2, steps: usize) {
        self.frames_with(1, vec![egui::Event::PointerMoved(from), primary(from, true)]);
        for k in 1..=steps {
            self.frames_with(1, vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / steps as f32))]);
        }
        self.frames_with(2, vec![primary(to, false)]);
    }

    /// Press at `from`, drag to `to` (with modifiers held the whole way), release there.
    pub fn drag_mods(&mut self, from: Pos2, to: Pos2, mods: egui::Modifiers) {
        let ev = |pos, pressed| pointer(pos, egui::PointerButton::Primary, pressed, mods);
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

    /// A 440 Hz tone at -12 dB opened as the new file "t.wav" (not placed in a session); its id.
    pub fn tone_file(&mut self, rate: u32, channels: usize, secs: f32) -> u64 {
        let d = crate::dsp::gen_tone(rate, channels, secs, 440.0, crate::dsp::Wave::Sine, -12.0);
        self.app.add_file("t.wav".into(), None, d, 16, false, "test")
    }

    /// A 0.1 s tone (440 Hz, -12 dB, 8 kHz mono) added as a new file `name` and placed in the
    /// Multitrack session; its file's id.
    pub fn tone_clip(&mut self, name: &str) -> u64 {
        let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
        let id = self.app.add_file(name.into(), None, d, 16, true, "test");
        self.app.insert_into_multitrack(id);
        id
    }

    pub fn run(&mut self, id: &str) -> Result<(), String> {
        let ctx = self.ctx.clone();
        self.app.exec(id, &ctx)
    }

    /// Whether a command left something open that `close_all` closes (a dialog, the palette,
    /// Preferences, a tool window or panel).
    pub fn anything_open(&self) -> bool {
        let a = &self.app;
        a.dialog.is_some()
            || a.palette.is_some()
            || a.prefs_edit.is_some()
            || a.rack_window.is_some()
            || a.extra.help_topic.is_some()
            || a.panels.console
            || a.panels.stats
            || a.panels.freq
            || a.extra.converter.is_some()
            || a.relink.is_some()
            || a.track_eq_window.is_some()
    }

    /// Run command `id` the way the "every command" tests do: one frame draws what it did, and a
    /// second what it opened (only then: a command that opens nothing looks the same in both);
    /// then whatever it opened is closed, drawn by the next command's frame (ISSUES #849).
    pub fn run_and_close(&mut self, id: &str) {
        let _ = self.run(id);
        self.frames(1);
        if self.anything_open() {
            self.frames(1);
        }
        self.close_all();
    }

    /// Close whatever the last command opened, so the next starts from the same state, and draw
    /// a frame.
    pub fn settle(&mut self) {
        self.close_all();
        self.frames(1);
    }

    /// `settle` without its frame.
    pub fn close_all(&mut self) {
        self.app.dialog = None;
        self.app.palette = None;
        self.app.prefs_edit = None;
        self.app.rack_window = None;
        // the tool windows too: left open, every later command drew Help, the Console and the
        // converter again, which made up most of the "every command" tests' time (ISSUES #645)
        self.app.extra.help_topic = None;
        self.app.panels.console = false;
        self.app.panels.stats = false;
        self.app.panels.freq = false;
        self.app.extra.converter = None;
        self.app.relink = None;
        self.app.track_eq_window = None;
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
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.run_and_close(id)));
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
    let dir = test_dir("audiocraft-import-test");
    let path = dir.join("tone.wav");
    write_wav16(&path, (0..8000).map(|i| (i % 200) as i16 - 100));
    let mut h = Harness::new(false, false);
    h.app.open_path(&path);
    assert_eq!(h.app.files.len(), 1, "the file appears immediately");
    assert_eq!(
        h.app.cur().map(|f| f.data.frames()),
        Some(0),
        "no decoding on the frame thread"
    );
    assert!(h.app.status.starts_with("Importing"), "{}", h.app.status);
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 0, |h| h.app.status.starts_with("Opened"));
    assert!(h.app.status.starts_with("Opened"), "{}", h.app.status);
    let f = h.app.cur().expect("finished file");
    assert_eq!(f.data.frames(), 8000);
    assert!(!f.peaks.is_empty(), "peaks were built on the worker");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn multitrack_placement_waits_for_the_real_clip_length() {
    let dir = test_dir("audiocraft-multi-import-test");
    let path = dir.join("clip.wav");
    write_wav16(&path, std::iter::repeat_n(0, 4000));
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
    h.app.place_file(id, 0, 0.0);
    assert!(
        h.app
            .session
            .as_ref()
            .map(|s| s.tracks[0].clips.is_empty())
            .unwrap_or(true)
    );
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 0, |h| h.app.status.starts_with("Opened"));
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

/// A mono 8 kHz 16-bit WAV at `path` holding `samples` (written with hound, independently of
/// AudioCraft's own writer).
fn write_wav16(path: &std::path::Path, samples: impl IntoIterator<Item = i16>) {
    let spec = hound::WavSpec { channels: 1, sample_rate: 8000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut wav = hound::WavWriter::create(path, spec).expect("wav");
    for s in samples {
        wav.write_sample(s).expect("sample");
    }
    wav.finalize().expect("finalize");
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
    let dir = test_dir("audiocraft-files-drop-test");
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
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 0, |h| h.app.status.starts_with("Opened"));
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
    let dir = test_dir("audiocraft-files-redrop-test");
    let path = drop_test_wav(&dir, "already_open.wav");
    let mut h = drop_test_session();
    h.app.open_path(&path);
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 0, |h| h.app.status.starts_with("Opened"));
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
    let dir = test_dir("audiocraft-timeline-drop-test");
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
        .map(|w| w.at)
        .unwrap_or(cursor);

    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 0, |h| h.app.status.starts_with("Opened"));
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

/// Environment variables set for one test and put back when it ends, a panic included: a test
/// that failed between setting PATH and restoring it left it empty for every later test
/// (REVIEW item 171).
/// Sets environment variables for one test and puts them back when dropped (also after a panic).
/// It holds a lock for its whole life, so two guards never change variables at once when the
/// tests run on several threads (Craft Anything's check does); its users set only AudioCraft's
/// own variables, never ones other tests read such as PATH (ISSUES #467).
pub struct EnvGuard {
    saved: Vec<(String, Option<std::ffi::OsString>)>,
    _held: std::sync::MutexGuard<'static, ()>,
}

static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl EnvGuard {
    pub fn set(vars: &[(&str, &str)]) -> EnvGuard {
        let held = crate::console::lock(&ENV_LOCK);
        let saved = vars.iter().map(|(k, _)| (k.to_string(), std::env::var_os(k))).collect();
        for (k, v) in vars {
            // SAFETY: only while the lock is held (one guard at a time), and only AudioCraft's
            // own variables, which no other code reads at the same moment
            unsafe { std::env::set_var(k, v) };
        }
        EnvGuard { saved, _held: held }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (k, v) in self.saved.drain(..) {
            // SAFETY: as in `set`
            unsafe {
                match v {
                    Some(v) => std::env::set_var(&k, v),
                    None => std::env::remove_var(&k),
                }
            }
        }
    }
}

#[test]
fn an_env_guard_restores_after_a_panic() {
    // a variable that has a value, and one that has none: both come back as they were after a
    // panic (AudioCraft's own names: emptying PATH upset tests starting programs beside it;
    // ISSUES #467)
    let set = "AUDIOCRAFT_TEST_GUARD_SET";
    // SAFETY: AudioCraft's own test variable, read by nothing else
    unsafe { std::env::set_var(set, "kept") };
    let r = std::panic::catch_unwind(|| {
        let _g = EnvGuard::set(&[(set, ""), ("AUDIOCRAFT_TEST_GUARD", "1")]);
        panic!("a failing test");
    });
    assert!(r.is_err());
    assert_eq!(std::env::var_os(set).as_deref(), Some(std::ffi::OsStr::new("kept")), "the value it had is back");
    assert!(std::env::var_os("AUDIOCRAFT_TEST_GUARD").is_none(), "the one it set is gone");
    // SAFETY: as above
    unsafe { std::env::remove_var(set) };
}

/// Opening a file CraftLibs can't read (a WMA, a WMV) never starts an import that fails: the
/// converter opens with the file on its list and asks to convert it, naming the format.
#[test]
fn opening_an_unreadable_file_offers_the_converter() {
    let mut h = Harness::new(false, false);
    let dir = test_dir("ac-unreadable");
    let wma = dir.join("tone.wma");
    std::fs::copy(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video/tone.wma"), &wma).unwrap();
    h.app.open_path(&wma);
    assert!(h.app.files.is_empty(), "nothing is imported");
    let c = h.app.extra.converter.as_ref().expect("the converter opens");
    assert!(c.items.iter().any(|i| i.path == wma), "with the file on its list");
    let (p, what) = c.asked_for.clone().expect("asking about it");
    assert_eq!(p, wma);
    assert!(what.contains("WMA"), "{what}");
    assert!(h.app.status.contains("can't read"), "{}", h.app.status);
    h.frames(2);
    assert!(find_named(&mut h, "Convert").is_some(), "the window shows its Convert button");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn video_panel_draws_loading_error_and_ready_states() {
    let mut h = Harness::new(false, false);
    h.app.show_panel(crate::workspace::PanelId::Video);

    h.app.video = VideoState::Loading(PathBuf::from("clip.mp4"));
    h.frames(2);

    h.app.video = VideoState::Error(crate::video::VideoError {
        path: PathBuf::from("clip.mp4"),
        message: "AudioCraft can't read WMV video. Convert it (File > Convert Unsupported Files).".into(),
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

/// Export Video with Mix opens a window with the sound's and the picture's From and To: it
/// starts on the selection, the picture follows the sound (kept within the video), and with
/// "follows" off the picture has its own range. The sound it takes is that range of the mix.
#[test]
fn video_export_sets_the_sound_and_picture_ranges() {
    use crate::video::{VideoInfo, VideoMedia, VideoState};
    let mut h = Harness::new(true, true);
    h.frames(2);
    let len = h.app.export_sound_len();
    assert!(len > 2.0, "the demo session has sound: {len}");
    // without a video there is nothing to export
    let ctx = h.ctx.clone();
    assert!(h.app.exec("file.export_video", &ctx).is_err());
    let mut media = VideoMedia::new(PathBuf::from("clip.mp4"), VideoInfo { duration: 1.5, width: 4, height: 4, fps: 10.0 });
    media.complete = true;
    h.app.video = VideoState::Ready(Box::new(media));
    h.app.session.as_mut().unwrap().selection = Some((0.5, 2.0));
    h.app.exec("file.export_video", &ctx).expect("the window opens");
    let Some(&Dialog::ExportVideo { a0, a1, v0, v1, follow, video_len, .. }) = h.app.dialog.as_ref() else {
        panic!("the export window: {:?}", h.app.dialog.is_some());
    };
    assert_eq!((a0, a1), (0.5, 2.0), "the selection");
    assert!(follow);
    assert_eq!((v0, v1), (0.5, 1.5), "the picture follows, within the video's 1.5 s");
    assert_eq!(video_len, 1.5);
    // the window draws its fields and what the ranges make, with no egui warning
    let w = egui_warnings(&mut h, vec![]);
    assert!(w.is_empty(), "{w:?}");
    assert!(shows_text(&mut h, "Picture From"));
    assert!(shows_text(&mut h, "longer than the picture"), "1.5 s of sound over 1 s of picture");
    // a time field scrubs with a sideways drag, as the other time readouts do
    // the field, right of its label (both carry the name)
    let r = find_all_named(&mut h, "Sound From").into_iter().max_by(|a, b| a.min.x.total_cmp(&b.min.x)).expect("the Sound From field");
    let at = r.center();
    let button = |pos, pressed| primary(pos, pressed);
    h.frames_with(1, vec![egui::Event::PointerMoved(at), button(at, true)]);
    for k in 1..=5 {
        h.frames_with(1, vec![egui::Event::PointerMoved(at + egui::vec2(8.0 * k as f32, 0.0))]);
    }
    let end = at + egui::vec2(40.0, 0.0);
    h.frames_with(2, vec![button(end, false)]);
    let Some(&Dialog::ExportVideo { a0: scrubbed, v0: followed, .. }) = h.app.dialog.as_ref() else { panic!("still open") };
    assert!(scrubbed > 0.6, "dragged right, From moves later: {scrubbed}");
    assert_eq!(followed, scrubbed.min(1.5), "and the picture follows");
    // the picture gets its own range when it no longer follows
    if let Some(Dialog::ExportVideo { follow, v0, v1, .. }) = h.app.dialog.as_mut() {
        *follow = false;
        (*v0, *v1) = (0.0, 1.5);
    }
    h.frames(2);
    let Some(&Dialog::ExportVideo { v0, v1, .. }) = h.app.dialog.as_ref() else { panic!("still open") };
    assert_eq!((v0, v1), (0.0, 1.5), "kept as set");
    assert!(shows_text(&mut h, "The video will be"));
    // the sound is exactly that range of the mix
    let rate = h.app.session.as_ref().unwrap().rate as f64;
    let part = h.app.export_mix_audio_range(0.5, 2.0).expect("sound");
    assert_eq!(part.frames(), (1.5 * rate).round() as usize);
    assert!(h.app.export_mix_audio_range(2.0, 2.0).is_none(), "an empty range has no sound");
    // the notes
    let n = crate::dialogs::video_export_notes(0.0, 1.0, 0.0, 3.0);
    assert!(n.iter().any(|(w, l)| *w && l.contains("shorter")), "{n:?}");
    let n = crate::dialogs::video_export_notes(1.0, 1.0, 0.0, 3.0);
    assert!(n[0].0 && n[0].1.contains("sound's To"), "{n:?}");
    assert!(crate::dialogs::video_export_notes(0.0, 2.0, 1.0, 3.0).iter().any(|(_, l)| l.contains("encoded again")));
}

/// The whole way, as the person goes: Export Video with Mix, the window's Export button, a save
/// name typed without an extension. A progress window shows while it is written, the video
/// file is there afterwards (with the extension added), and a window says where it went.
/// ISSUES #636: a name typed without its extension, where the extension AudioCraft adds makes
/// the name of a video that is there, replaces nothing: the export says so instead.
#[test]
fn a_video_export_never_replaces_a_file_the_dialog_did_not_ask_about() {
    let (dir, mut h) = video_export_window("audiocraft-video-taken");
    let taken = dir.join("final.mp4");
    std::fs::write(&taken, b"the earlier export").unwrap();
    h.app.extra.test_save_path = Some(dir.join("final"));
    let r = find_all_named(&mut h, "Export...").into_iter().next().expect("the Export button");
    h.click(r.center());
    h.frames(3);
    assert!(h.app.extra.video_export.is_none(), "no export started");
    assert_eq!(std::fs::read(&taken).unwrap(), b"the earlier export", "the video there is kept");
    let said = matches!(&h.app.dialog, Some(Dialog::Message(_, b)) if b.contains("already exists")) || h.app.status.contains("already exists");
    assert!(said, "it says why: {:?} / {}", h.app.dialog.as_ref().map(|_| "a dialog"), h.app.status);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The Export Video window open over the demo session, with the test video (complete, 2 s,
/// 160x96, 25 fps) copied to the folder `tag` and 0.5-1.5 s selected: the folder and the harness.
fn video_export_window(tag: &str) -> (PathBuf, Harness) {
    use crate::video::{VideoInfo, VideoMedia, VideoState};
    let dir = test_dir(tag);
    let clip = dir.join("clip.mp4");
    std::fs::copy(crate::tests::video_fixture("h264-aac.mp4"), &clip).unwrap();
    let mut h = Harness::new(true, true);
    h.frames(2);
    let mut media = VideoMedia::new(clip.clone(), VideoInfo { duration: 2.0, width: 160, height: 96, fps: 25.0 });
    media.complete = true;
    h.app.video = VideoState::Ready(Box::new(media));
    h.app.session.as_mut().unwrap().selection = Some((0.5, 1.5));
    let ctx = h.ctx.clone();
    h.app.exec("file.export_video", &ctx).expect("the window opens");
    h.frames(2);
    (dir, h)
}

#[test]
fn a_video_export_from_its_window_writes_the_file_and_says_where() {
    let (dir, mut h) = video_export_window("audiocraft-video-window");
    // the person types a name without ".mp4"
    let out = dir.join("my video");
    let _ = std::fs::remove_file(dir.join("my video.mp4"));
    h.app.extra.test_save_path = Some(out);
    let r = find_all_named(&mut h, "Export...").into_iter().next().expect("the Export button");
    // the session is mixed by the export's worker, not on the window's thread (ISSUES #631)
    let mixed_before = crate::session::MIXDOWNS.with(|c| c.get());
    h.click(r.center());
    h.frames(2);
    assert_eq!(crate::session::MIXDOWNS.with(|c| c.get()), mixed_before, "no mixdown on the window's thread");
    assert!(h.app.extra.video_export.is_some() || matches!(h.app.dialog, Some(Dialog::VideoExported(_))), "the export started");
    let start = Instant::now();
    while start.elapsed() < WAIT_DEADLINE {
        if h.app.extra.video_export.is_none() {
            break;
        }
        shows_text(&mut h, "Exporting Video");
        h.frames(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(h.app.extra.video_export.is_none(), "the export finished");
    let written = dir.join("my video.mp4");
    match &h.app.dialog {
        Some(Dialog::VideoExported(p)) => assert_eq!(p, &written),
        Some(Dialog::Message(t, b)) => panic!("{t}: {b}"),
        _ => panic!("a window says where the video went"),
    }
    assert!(std::fs::metadata(&written).map(|m| m.len() > 1000).unwrap_or(false), "the video file is there");
    // the window opens in the frame the export ends: its first frame only measures it (drawn
    // invisibly), so it shows from the next one
    h.frames(2);
    assert!(shows_text(&mut h, "Show in Folder"));
    let w = egui_warnings(&mut h, vec![]);
    assert!(w.is_empty(), "{w:?}");
    let _ = std::fs::remove_dir_all(&dir);
    // a typed extension is kept; a missing one gets the video's
    assert_eq!(crate::extras::with_video_ext(PathBuf::from("a/b.MOV"), "mp4"), PathBuf::from("a/b.MOV"));
    assert_eq!(crate::extras::with_video_ext(PathBuf::from("a/take 2.final"), "mp4"), PathBuf::from("a/take 2.final.mp4"));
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

    let dir = test_dir("ac-batch-bg");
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
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    let wait_end = Instant::now() + WAIT_DEADLINE;
    while Instant::now() < wait_end {
        if let Some(m) = h.app.batch_poll() {
            msg = Some(m);
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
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
                    vec![key_down(egui::Key::Escape)],
                );
                // a frame for what Escape left open only: the next click's frames draw the rest
                if h.anything_open() {
                    h.settle();
                }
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
    let _ = h.app.apply_rack(id);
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
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.run_and_close(id)));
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
    let t0 = Instant::now();
    while t0.elapsed().as_secs() < 60 {
        h.frames(1);
        if matches!(&h.app.video, VideoState::Ready(m) if m.complete)
            && h.app.cur().map(|f| f.data.frames() > 0).unwrap_or(false)
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    eprintln!("imported in {} ms", t0.elapsed().as_millis());
    let start = 300.0;
    {
        let mut e = h.app.engine.lock();
        e.playing = true;
        e.pos = start;
    }
    let t1 = Instant::now();
    let (mut worst, mut total, mut n, mut restarts, mut shown) = (0.0f64, 0.0f64, 0usize, 0usize, 0usize);
    let mut last_serial = 0;
    while t1.elapsed().as_secs_f64() < 6.0 {
        h.app.engine.lock().pos = start + t1.elapsed().as_secs_f64();
        let f0 = Instant::now();
        h.frames(1);
        let ms = f0.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(ms);
        total += ms;
        n += 1;
        if let Some(ps) = &h.app.extra.play_stream {
            if ps.serial < last_serial || (ps.serial == 0 && last_serial > 0) {
                restarts += 1;
            }
            if ps.serial > last_serial {
                shown += ps.serial - last_serial;
            }
            last_serial = ps.serial;
        }
        std::thread::sleep(Duration::from_millis(16));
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
    for p in [dir.join("a.wav"), sub.join("b.wav")] {
        write_wav16(&p, std::iter::repeat_n(0, 800));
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
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 0, |h| h.app.imports.is_empty());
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
        h.app.run_key(key, false, &ctx);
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
        vec![key_down(egui::Key::Escape)],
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
        vec![key_down(egui::Key::Escape)],
    );
    assert_eq!(h.app.mode, Mode::Multitrack, "Esc went back to the session");
    assert!(!h.app.essential.from_session);
}

/// Esc closes the topmost non-critical window (an effect's settings, Help, analysis), and a
/// dialog as Cancel; with nothing open it clears the selection as before.
#[test]
fn escape_closes_popups_first() {
    let esc = || key_down(egui::Key::Escape);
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
    let dir = test_dir("ac-save-names");
    let other = dir.join("take.wav");
    std::fs::write(&other, b"not ours").unwrap();
    let mut h = Harness::new(false, true);
    for _ in 0..2 {
        h.tone_clip("take.wav");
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
    let btn = |pressed| primary(file, pressed);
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
            let spot = key_spot(&h, EnvTarget::ClipVol(b), 0)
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
                vec![key_down(egui::Key::Delete)],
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
    let spot0 = key_spot(&h, EnvTarget::ClipVol(b), 0)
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
        h.frames_with(2, vec![logical_key(key, mods, true)]);
    };
    let cmd_key = |h: &mut Harness, key: egui::Key| {
        // the real backend marks Ctrl as the command key; a bare `CTRL` would not match
        h.frames_with(2, vec![logical_key(key, egui::Modifiers::COMMAND, true)]);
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
        vec![key_down(egui::Key::Delete)],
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
    let spot = key_spot(&h, EnvTarget::ClipVol(b), 0)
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
    let spot = key_spot(&h, EnvTarget::ClipVol(b), 0)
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

/// Whether a click at `at` changed one of the tools' states.
fn tool_click_changes(h: &mut Harness, at: Pos2) -> bool {
    let before = tools_states(&h.app);
    h.click(at);
    before != tools_states(&h.app)
}

/// The person's request: the Multitrack Tools back in the corner where they were, and however
/// tall the tracks grow (3x) and wherever they scroll (to the bottom), the tracks must never
/// make the tools' buttons unpressable. Every button answers after growing and scrolling, every
/// button sits inside the corner panel, and the panel ends where the tracks begin.
#[test]
fn multitrack_tools_stay_clickable_when_tracks_grow_and_scroll() {
    let mut h = Harness::new(true, true);
    h.frames(3);
    // first: a click on every button with the tracks at their normal height
    let spots = h.app.multi_drag.tool_spots.clone();
    assert_eq!(spots.len(), 9, "nine tool buttons drawn");
    for (_, r) in &spots {
        h.click(r.center());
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
        if !tool_click_changes(&mut h, r.center()) && i != 0 {
            panic!(
                "tools button {i} at {} did not answer after growing the tracks and scrolling to the bottom",
                r.center()
            );
        }
    }
    // and one more pass with the snap-target panel open (the corner hangs over the tracks)
    {
        let (_, r) = *spots.iter().find(|(k, _)| *k == 7).unwrap();
        h.click(r.center());
    }
    h.frames(3);
    assert!(h.app.snap_menu_open, "the snap-target panel opened");
    let spots = h.app.multi_drag.tool_spots.clone();
    for (i, (_, r)) in spots.iter().enumerate() {
        if !tool_click_changes(&mut h, r.center()) && !matches!(i, 0 | 7) {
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
            h.app.prerender_tick(Duration::from_millis(8));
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
            export_ends(&mut h);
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
        export_ends(&mut h);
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
    export_ends(&mut h);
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
        bus.rack = vec![crate::dsp::EffectSlot::new(effect_named("Studio Reverb"))];
        s.tracks.push(bus);
        let echo = effect_named("Analog Delay");
        let comp = effect_named("Single-band Compressor");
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
        let press = |pos, pressed| primary(pos, pressed);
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
        // the media decode in the background (REVIEW item 105)
        wait_for(&mut h, &|h| h.app.imports.is_empty());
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
    wait_relink_search(&mut h);
    assert!(h.app.relink.as_ref().unwrap().rows[0].found.is_empty(), "not in that folder itself");
    h.app.relink.as_mut().unwrap().detect.recursive = true;
    h.app.relink_search();
    wait_relink_search(&mut h);
    assert_eq!(h.app.relink.as_ref().unwrap().rows[0].found.len(), 1, "found inside");
    h.app.relink_apply();
    // read on a worker through the import queue, swapped in when it arrives
    wait_relinks(&mut h);
    assert!(h.app.offline.is_empty(), "relinked");
    let f = h.app.files.iter().find(|f| f.id == fid).expect("same file id");
    assert_eq!(f.path.as_deref(), Some(away.as_path()));
    assert!(f.data.duration() > 0.4, "real audio now");
    // the window draws without trouble, and says plainly that every missing file is found
    h.frames(2);
    assert_eq!(h.app.status, "All media found: the session is complete");
    assert!(shows_text(&mut h, "The missing file is found and linked"), "a clear 'done'");
    assert!(shows_text(&mut h, "Linked"));
    let w = egui_warnings(&mut h, vec![]);
    assert!(w.is_empty(), "{w:?}");
    // its Done closes the window
    let done = find_all_named(&mut h, "Done").into_iter().last().expect("a Done button");
    h.click(done.center());
    h.frames(2);
    assert!(h.app.relink.is_none(), "Done closes Relink Media");
    // a file too short for its clips is refused when the length check is on
    let short = base.join("short.wav");
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&short, &d, 16, false).unwrap();
    let before = h.app.file(fid).unwrap().path.clone();
    h.app.relink_file(fid, &short, true).unwrap();
    wait_relinks(&mut h);
    assert_eq!(h.app.file(fid).unwrap().path, before, "refused when read: too short for its clips");
    let _ = std::fs::remove_dir_all(&base);
}

/// A mouse-wheel step of `dy` points with Alt held.
fn alt_wheel(dy: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, dy),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::ALT,
    }
}

/// The open session changed (track 1 one dB quieter), so it has unsaved changes.
fn change_session(h: &mut Harness) {
    let s = h.app.session.as_mut().unwrap();
    s.tracks[0].volume_db -= 1.0;
    s.touch();
}

/// Where keyframe `idx` of `target` is drawn in the Multitrack editor (None: not drawn).
pub(crate) fn key_spot(h: &Harness, target: crate::keys::EnvTarget, idx: usize) -> Option<Pos2> {
    h.app.multi_drag.key_spots.iter().find(|(t, i, _)| *t == target && *i == idx).map(|s| s.2)
}

/// Waits for the Relink Media search to end (up to the shared deadline, not a fixed count: a
/// loaded machine took longer; ISSUES #464).
fn wait_relink_search(h: &mut Harness) {
    let wait_end = Instant::now() + WAIT_DEADLINE;
    while Instant::now() < wait_end {
        h.app.relink_poll();
        if h.app.relink.as_ref().unwrap().searching.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Waits (at most `WAIT_DEADLINE`) for the relinks asked for to arrive and be swapped in.
pub(crate) fn wait_relinks(h: &mut Harness) {
    let start = Instant::now();
    while start.elapsed() < WAIT_DEADLINE {
        h.frames(1);
        if h.app.extra.relinks.is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the relinks never arrived");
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

pub(crate) fn ctrl_z(h: &mut Harness) {
    let m = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    h.frames_with(
        2,
        vec![
            egui::Event::ModifiersChanged(m),
            logical_key(egui::Key::Z, m, true),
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
        let spot = key_spot(&h, EnvTarget::ClipVol(b), 1)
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
    let spot = key_spot(&h, EnvTarget::ClipVol(b), 1)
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
        let spot = key_spot(&h, EnvTarget::ClipVol(b), 1)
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
            key_spot(h, EnvTarget::ClipVol(b), 1)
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
    let press = |pos, pressed| primary(pos, pressed);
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
            let spot = key_spot(&h, EnvTarget::ClipVol(b), 1)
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
        let Some(spot) = key_spot(&h, target, 1)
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
    assert!(h.app.status.contains("doubled extension"), "and said so: {}", h.app.status);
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
    let btn = |pos, pressed| primary(pos, pressed);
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

/// The person's requests: Alt+dragging a track by its colour strip copies it to where it is
/// dropped (the original stays; the copy's clips are its own), one undo takes the copy back;
/// and the track headers' width is dragged at their right edge (double-click: the default).
#[test]
fn alt_drag_copies_a_track_and_the_headers_widen() {
    let mut h = Harness::new(true, true);
    h.clock = Some(10.0);
    if let Some(s) = h.app.session.as_mut() {
        while s.tracks.len() < 4 {
            s.add_track(true);
        }
        for t in s.tracks.iter_mut() {
            t.height = 90.0;
        }
    }
    h.app.prefs.track_header_w = 222.0;
    h.frames(3);
    let (lanes, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    let left = lanes.left() - h.app.prefs.track_header_w;
    let ids = |h: &Harness| h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.id).collect::<Vec<_>>();
    let before = ids(&h);
    let first_clips: Vec<u64> = h.app.session.as_ref().unwrap().tracks[0].clips.iter().map(|c| c.id).collect();
    let steps = h.app.session_hist_pos;
    let drag = |h: &mut Harness, from: Pos2, to: Pos2, mods: egui::Modifiers| {
        let ev = |p, down| pointer(p, egui::PointerButton::Primary, down, mods);
        h.frames_with(1, vec![egui::Event::ModifiersChanged(mods), egui::Event::PointerMoved(from), ev(from, true)]);
        for k in 1..=10 {
            let p = from + (to - from) * (k as f32 / 10.0);
            h.frames_with(1, vec![egui::Event::ModifiersChanged(mods), egui::Event::PointerMoved(p)]);
        }
        h.frames_with(1, vec![ev(to, false)]);
        h.frames_with(2, vec![egui::Event::ModifiersChanged(Default::default())]);
    };
    // track 1's colour strip, Alt+dragged below track 3
    let strip = Pos2::new(left + 3.0, lanes.top() + 45.0);
    let below_third = Pos2::new(left + 3.0, lanes.top() + 3.0 * 90.0 + 70.0);
    drag(&mut h, strip, below_third, egui::Modifiers::ALT);
    let after = ids(&h);
    assert_eq!(after.len(), before.len() + 1, "a copy was added: {before:?} -> {after:?}");
    assert_eq!(after[..3], before[..3], "the original tracks stay where they were");
    let s = h.app.session.as_ref().unwrap();
    let copy = s.tracks.iter().find(|t| t.name.ends_with(" copy")).expect("a track named ... copy");
    assert_eq!(copy.clips.len(), first_clips.len(), "with the original's clips");
    assert!(copy.clips.iter().all(|c| !first_clips.contains(&c.id)), "as clips of its own");
    assert_eq!(h.app.session_hist_pos, steps + 1, "one step");
    h.app.undo();
    assert_eq!(ids(&h), before, "one undo takes the copy back");
    // the headers' edge (its grab zone is the headers' end, over the meters), dragged 80
    // points to the right
    let edge = Pos2::new(lanes.left() - 6.0, lanes.top() + 40.0);
    drag(&mut h, edge, edge + vec2(80.0, 0.0), Default::default());
    assert!((h.app.prefs.track_header_w - 302.0).abs() < 2.0, "the headers are wider: {}", h.app.prefs.track_header_w);
    let (lanes2, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    assert!((lanes2.left() - lanes.left() - 80.0).abs() < 2.0, "and the clips start further right");
    // never narrower than the controls need
    drag(&mut h, Pos2::new(lanes2.left(), lanes.top() + 40.0), Pos2::new(lanes2.left() - 400.0, lanes.top() + 40.0), Default::default());
    assert!((h.app.prefs.track_header_w - crate::ui_multi::TRACK_HEADER_MIN_W).abs() < 0.5);
}

/// The person's request: effects are copied and pasted between racks. Several effects picked in
/// the Effects Rack (Ctrl+click) are copied with Ctrl+C, with their settings; Ctrl+V in another
/// track's rack puts them in at the picked slot, the first one there and the rest after it, and
/// the effects already in the rack move down instead of being replaced. One undo takes the paste
/// back; Ctrl+X cuts; Delete removes every picked effect.
#[test]
fn effects_are_copied_and_pasted_between_racks() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::rack::RackTarget;
    let mut h = Harness::new(true, true);
    h.frames(2);
    let fx: Vec<Effect> = Effect::all_defaults().into_iter().filter(|e| !e.auto_params().is_empty()).take(5).collect();
    let names = |slots: &[EffectSlot]| slots.iter().map(|s| s.effect.name().to_string()).collect::<Vec<_>>();
    let mut a = EffectSlot::new(fx[0].clone());
    let (path, _, v, lo, hi) = a.effect.auto_params()[0].clone();
    let turned = if (v - hi).abs() > 1e-3 { hi } else { lo };
    assert!(a.effect.set_auto_param(&path, turned));
    if let Some(s) = h.app.session.as_mut() {
        s.tracks[0].rack = vec![a, EffectSlot::new(fx[1].clone()), EffectSlot::new(fx[2].clone())];
        s.tracks[1].rack = vec![EffectSlot::new(fx[3].clone()), EffectSlot::new(fx[4].clone())];
        s.selected_track = 0;
    }
    h.app.session_push("Set up the racks");
    h.app.rack_clip_tab = false;
    let rack = |h: &Harness, i: usize| names(&h.app.session.as_ref().unwrap().tracks[i].rack);
    let ctx = h.ctx.clone();
    // pick slots 1 and 3 of track 1's rack (Ctrl+click), copy
    h.app.pick_rack_slot(RackTarget::Track(0), 0, false, false, 3);
    h.app.rack_selected = Some(0);
    h.app.pick_rack_slot(RackTarget::Track(0), 2, false, true, 3);
    h.app.rack_selected = Some(2);
    h.app.rack_focus = true;
    h.app.run_key("copy", false, &ctx);
    assert_eq!(names(&h.app.extra.fx_clipboard), vec![fx[0].name().to_string(), fx[2].name().to_string()], "both picked effects are copied");
    // track 2's rack, its second slot picked: the copies go in there, none is replaced
    if let Some(s) = h.app.session.as_mut() {
        s.selected_track = 1;
    }
    h.app.rack_selected = Some(1);
    h.app.extra.rack_picked = (Some(RackTarget::Track(1)), vec![1]);
    h.app.rack_focus = true;
    let before = rack(&h, 1);
    h.app.run_key("paste", false, &ctx);
    let want = vec![fx[3].name().to_string(), fx[0].name().to_string(), fx[2].name().to_string(), fx[4].name().to_string()];
    assert_eq!(rack(&h, 1), want, "pasted at the picked slot, the others moved down");
    let pasted = &h.app.session.as_ref().unwrap().tracks[1].rack[1];
    let kept = pasted.effect.auto_params().into_iter().find(|p| p.0 == path).map(|p| p.2).unwrap_or(f32::NAN);
    assert!((kept - turned).abs() < 1e-3, "with its settings ({kept} vs {turned})");
    // one undo takes the paste back
    h.app.undo();
    assert_eq!(rack(&h, 1), before, "one undo");
    h.app.redo();
    // Delete removes every picked effect (the two pasted are picked after a paste)
    h.app.rack_focus = true;
    h.app.run_key("delete", false, &ctx);
    assert_eq!(rack(&h, 1), before, "Delete removed both picked effects");
    // Ctrl+X cuts: out of track 1's rack, into the clipboard
    if let Some(s) = h.app.session.as_mut() {
        s.selected_track = 0;
    }
    h.app.rack_selected = Some(1);
    h.app.extra.rack_picked = (Some(RackTarget::Track(0)), vec![1]);
    h.app.rack_focus = true;
    h.app.run_key("cut", false, &ctx);
    assert_eq!(rack(&h, 0), vec![fx[0].name().to_string(), fx[2].name().to_string()]);
    assert_eq!(names(&h.app.extra.fx_clipboard), vec![fx[1].name().to_string()]);
}

/// The person's request: several tracks can be picked by their headers (Ctrl+click adds one,
/// Shift+click takes a run) and Delete removes them all, in one undoable step; a click in the
/// clips' area lets them go.
#[test]
fn picked_tracks_are_deleted_with_delete() {
    let mut h = Harness::new(true, true);
    h.clock = Some(10.0);
    if let Some(s) = h.app.session.as_mut() {
        while s.tracks.len() < 5 {
            s.add_track(true);
        }
        for t in s.tracks.iter_mut() {
            t.height = 90.0;
        }
    }
    h.frames(3);
    let (lanes, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    let ids = |h: &Harness| h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.id).collect::<Vec<_>>();
    let all = ids(&h);
    // a spot of each header with nothing on it: just left of the clips, near the row's bottom
    let header = |h: &Harness, ti: usize| {
        let s = h.app.session.as_ref().unwrap();
        let top: f32 = s.tracks.iter().take(ti).map(|t| t.shown_height()).sum::<f32>() - h.app.multi_drag.scroll_y;
        Pos2::new(lanes.left() - 8.0, lanes.top() + top + s.tracks[ti].shown_height() - 5.0)
    };
    let click = |h: &mut Harness, p: Pos2, mods: egui::Modifiers| {
        let ev = |down| pointer(p, egui::PointerButton::Primary, down, mods);
        h.frames_with(1, vec![egui::Event::ModifiersChanged(mods), egui::Event::PointerMoved(p), ev(true)]);
        h.frames_with(1, vec![ev(false)]);
        h.frames_with(1, vec![egui::Event::ModifiersChanged(Default::default())]);
    };
    let picked = |h: &Harness| h.app.session.as_ref().unwrap().picked_tracks.clone();
    let p0 = header(&h, 0);
    click(&mut h, p0, Default::default());
    assert_eq!(picked(&h), vec![all[0]], "a header click picks its track");
    let p2 = header(&h, 2);
    click(&mut h, p2, egui::Modifiers::CTRL);
    assert_eq!(picked(&h), vec![all[0], all[2]], "Ctrl+click adds one");
    // Delete takes both, in one step
    let steps = h.app.session_hist_pos;
    let del = |pressed| egui::Event::Key { key: egui::Key::Delete, physical_key: Some(egui::Key::Delete), pressed, repeat: false, modifiers: Default::default() };
    h.frames_with(1, vec![del(true)]);
    h.frames_with(2, vec![del(false)]);
    let left = ids(&h);
    assert_eq!(left, vec![all[1], all[3], all[4]], "the two picked tracks are gone");
    assert_eq!(h.app.session_hist_pos, steps + 1, "in one step");
    h.app.undo();
    h.frames(1);
    assert_eq!(ids(&h), all, "one undo brings both back");
    // Shift+click picks a run, and a click among the clips lets the pick go
    let p1 = header(&h, 1);
    click(&mut h, p1, Default::default());
    let p3 = header(&h, 3);
    click(&mut h, p3, egui::Modifiers::SHIFT);
    assert_eq!(picked(&h), vec![all[1], all[2], all[3]], "Shift+click takes the run");
    let lane = Pos2::new(lanes.right() - 30.0, header(&h, 4).y);
    click(&mut h, lane, Default::default());
    assert!(picked(&h).is_empty(), "a click among the clips lets the tracks go");
}

/// The person's requests: resizing the tracks while scrolled down keeps the view where it is,
/// around the mouse: the spot under it stays under it (the rows above grow too, which pushed
/// everything away).
#[test]
fn resizing_tracks_keeps_the_view_where_it_is() {
    let mut h = Harness::new(true, true);
    h.clock = Some(10.0);
    if let Some(s) = h.app.session.as_mut() {
        while s.tracks.len() < 12 {
            s.add_track(true);
        }
        for t in s.tracks.iter_mut() {
            t.height = 120.0;
        }
    }
    h.frames(3);
    // scrolled down into the middle: the top of the view is 40 % into track 5
    h.app.multi_drag.scroll_y = 5.0 * 120.0 + 48.0;
    h.frames(2);
    let (lanes, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    let over = lanes.center();
    let under_mouse = |h: &Harness| {
        let s = h.app.session.as_ref().unwrap();
        crate::tgroups::rows(s).anchor(h.app.multi_drag.scroll_y + over.y - lanes.top())
    };
    let (ti, f) = under_mouse(&h);
    assert!(ti >= 5, "scrolled down: track {ti} is under the mouse");
    let before: f32 = h.app.session.as_ref().unwrap().tracks[0].height;
    for dy in [80.0, 80.0, -40.0] {
        h.frames_with(1, vec![egui::Event::PointerMoved(over), egui::Event::ModifiersChanged(egui::Modifiers::ALT), alt_wheel(dy)]);
        h.frames_with(2, vec![egui::Event::ModifiersChanged(egui::Modifiers::ALT)]);
    }
    h.frames_with(2, vec![egui::Event::ModifiersChanged(Default::default())]);
    let after = h.app.session.as_ref().unwrap().tracks[0].height;
    assert!(after > before, "the tracks grew ({before} -> {after})");
    let (ti2, f2) = under_mouse(&h);
    assert_eq!(ti2, ti, "the same track is under the mouse");
    assert!((f2 - f).abs() < 0.02, "at the same place in it ({f} -> {f2})");
    // the helper keeps any spot: a clamped and a minimized track do not scale with the rest
    if let Some(s) = h.app.session.as_mut() {
        s.tracks[1].minimized = true;
        s.tracks[2].height = 590.0;
    }
    let spot = h.app.multi_drag.scroll_y + 100.0;
    let at = crate::tgroups::rows(h.app.session.as_ref().unwrap()).anchor(spot);
    h.app.resize_tracks_keeping(100.0, |s| {
        for t in s.tracks.iter_mut() {
            t.height = (t.height * 1.5).clamp(40.0, 600.0);
        }
    });
    let again = crate::tgroups::rows(h.app.session.as_ref().unwrap()).anchor(h.app.multi_drag.scroll_y + 100.0);
    assert_eq!(again.0, at.0);
    assert!((again.1 - at.1).abs() < 1e-3, "the spot stayed at the same place on screen");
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
    let under = |h: &Harness| {
        let s = h.app.session.as_ref().unwrap();
        crate::tgroups::rows(s).anchor(h.app.multi_drag.scroll_y + over.y - lanes.top())
    };
    let spot = under(&h);
    for _ in 0..4 {
        h.frames_with(
            1,
            vec![
                egui::Event::PointerMoved(over),
                egui::Event::ModifiersChanged(egui::Modifiers::ALT),
                alt_wheel(60.0),
            ],
        );
        h.frames_with(20, vec![egui::Event::ModifiersChanged(egui::Modifiers::ALT)]);
    }
    h.frames_with(10, vec![egui::Event::ModifiersChanged(Default::default())]);
    let after = heights(&h);
    assert!(
        after.iter().zip(&before).all(|(a, b)| a > b),
        "every track grew: {before:?} -> {after:?}"
    );
    // the tracks grow around the mouse: the spot under it stays under it
    let now = under(&h);
    assert_eq!(now.0, spot.0, "the same track is under the mouse");
    assert!((now.1 - spot.1).abs() < 0.03, "at the same place in it ({spot:?} -> {now:?})");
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

/// The demo session with the assistant allowed to edit, without asking.
fn mcp_harness() -> Harness {
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    h
}

/// The first track with a clip, and its first clip's length.
fn first_clip(h: &Harness) -> (usize, f64) {
    let s = h.app.session.as_ref().unwrap();
    let ti = s.tracks.iter().position(|t| !t.clips.is_empty()).expect("a demo clip");
    (ti, s.tracks[ti].clips[0].len)
}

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

/// The warning finder sees egui's ID-clash warning (so the tests that expect none mean it). The
/// test sets what the warning depends on itself: the warning switched on (by default only where
/// debug assertions are) and a screen to show it on (ISSUES #747).
#[test]
fn the_egui_warning_finder_sees_an_id_clash() {
    let ctx = egui::Context::default();
    ctx.options_mut(|o| o.warn_on_id_clash = true);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0));
    let mut found = false;
    let mut last = vec![];
    for _ in 0..3 {
        let raw = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            let id = egui::Id::unique("the same id");
            ui.interact(Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(50.0, 20.0)), id, egui::Sense::click());
            ui.interact(Rect::from_min_size(egui::pos2(10.0, 200.0), vec2(50.0, 20.0)), id, egui::Sense::click());
        });
        let all: Vec<String> = shape_texts(&out.shapes).into_iter().map(|t| t.0).collect();
        out.textures_delta.clear();
        found |= all.iter().any(|t| t.contains("use of") && t.contains(" ID "));
        last = all;
    }
    // (what the next rare failure shows: every text painted in the last frame; #868)
    assert!(found, "a deliberate clash is seen; texts painted: {last:?}");
}

/// What an allowed assistant edit brings on screen draws no egui warning either: new tracks
/// (also two of one name), clips, an effect, a marker, clip changes, in both editors.
#[test]
fn an_assistants_edits_draw_no_egui_warning() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.frames(2);
    let file = h.app.files[0].name.clone();
    let n = h.app.session.as_ref().unwrap().tracks.len();
    let calls = vec![
        ("add_track", json!({"name": "Track 1"})),
        ("add_track", json!({"name": "Track 1"})),
        ("add_track", json!({})),
        ("add_clip", json!({"track": n, "file": file, "start": 0.5})),
        ("add_clip", json!({"track": n, "file": file, "start": 0.5})),
        ("add_clip", json!({"track": n + 1, "file": file, "start": 2.0})),
        ("set_clip", json!({"track": n, "clip": 0, "gain_db": -3.0, "fade_in": 0.3, "name": "Same"})),
        ("set_clip", json!({"track": n, "clip": 1, "name": "Same"})),
        ("add_effect", json!({"track": n, "effect": crate::dsp::Effect::all_defaults()[1].name()})),
        ("add_effect", json!({"track": n, "effect": crate::dsp::Effect::all_defaults()[1].name()})),
        ("add_effect", json!({"track": "master", "effect": crate::dsp::Effect::all_defaults()[2].name()})),
        ("add_marker", json!({"seconds": 1.0, "name": "Here"})),
        ("add_marker", json!({"seconds": 1.0, "name": "Here"})),
        ("set_track", json!({"track": n, "volume_db": -4.0, "pan": 20.0, "solo": true})),
        ("run_command", json!({"id": "edit.undo"})),
        ("run_command", json!({"id": "edit.redo"})),
    ];
    let mut seen = Vec::new();
    for (i, (name, args)) in calls.into_iter().enumerate() {
        let (err, text) = mcp_call(&mut h, 100 + i as u64, name, args);
        assert!(!err, "{name}: {text}");
        for _ in 0..3 {
            seen.extend(egui_warnings(&mut h, vec![]).into_iter().map(|w| format!("after {name}: {w}")));
        }
    }
    // and in the Waveform editor
    h.app.switch_mode(crate::app::Mode::Waveform);
    for _ in 0..3 {
        seen.extend(egui_warnings(&mut h, vec![]));
    }
    let (err, text) = mcp_call(&mut h, 200, "add_marker", json!({"seconds": 1.0, "name": "Here"}));
    assert!(!err, "{text}");
    let (err, text) = mcp_call(&mut h, 201, "add_marker", json!({"seconds": 1.0, "name": "Here"}));
    assert!(!err, "{text}");
    for _ in 0..3 {
        seen.extend(egui_warnings(&mut h, vec![]).into_iter().map(|w| format!("waveform: {w}")));
    }
    seen.dedup();
    assert!(seen.is_empty(), "egui warned: {seen:?}");
    // allowed to work freely, an assistant sends edit after edit: one lands every frame
    h.app.switch_mode(crate::app::Mode::Multitrack);
    h.frames(2);
    let mut seen = Vec::new();
    for i in 0..12u64 {
        let args = match i % 4 {
            0 => json!({"track": 0, "volume_db": -(i as f64)}),
            1 => json!({"track": 1, "pan": i as f64 * 5.0}),
            2 => json!({"track": 0, "name": format!("Lead {i}")}),
            _ => json!({"track": 1, "mute": i % 2 == 0}),
        };
        let (err, text) = mcp_call(&mut h, 300 + i, "set_track", args);
        assert!(!err, "{text}");
        seen.extend(egui_warnings(&mut h, vec![]).into_iter().map(|w| format!("edit {i}: {w}")));
    }
    seen.dedup();
    assert!(seen.is_empty(), "edits every frame warned: {seen:?}");
}

/// The person's report: the AI assistant's Allow / Deny window showed egui's red-and-white
/// warning. No window of AudioCraft's may: the request window, hovered and with its buttons
/// pressed, draws none.
#[test]
fn the_assistant_request_window_draws_no_egui_warning() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    let (tx, _rx) = std::sync::mpsc::channel();
    let msg = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "set_track", "arguments": {"track": 1, "mute": true}}});
    for _ in 0..2 {
        h.app.mcp.pending.push_back(crate::mcp::McpPending { msg: msg.clone(), reply: tx.clone(), at: Instant::now(), what: "change track 1".into(), compared: String::new(), no: 0, allowed: false, arrived: Instant::now(), shown: Some(Instant::now() - Duration::from_secs(5)) });
    }
    let mut seen = Vec::new();
    for _ in 0..3 {
        seen.extend(egui_warnings(&mut h, vec![]));
    }
    // hover each of its buttons, and press "Allow" once
    for name in ["Deny", "Allow all until AudioCraft closes", "Allow"] {
        if let Some(r) = find_named(&mut h, name) {
            seen.extend(egui_warnings(&mut h, vec![egui::Event::PointerMoved(r.center())]));
            seen.extend(egui_warnings(&mut h, vec![]));
        }
    }
    assert!(seen.is_empty(), "egui warned: {seen:?}");
    // the person's case: pressing "Allow all until AudioCraft closes" (two requests waiting),
    // after resting on it long enough for its tooltip
    let r = find_named(&mut h, "Allow all until AudioCraft closes").expect("the Allow all button");
    let press = |down| primary(r.center(), down);
    let mut seen = Vec::new();
    seen.extend(egui_warnings(&mut h, vec![egui::Event::PointerMoved(r.center())]));
    for _ in 0..90 {
        seen.extend(egui_warnings(&mut h, vec![]));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(shows_text(&mut h, "Stop asking"), "the tooltip showed");
    seen.extend(egui_warnings(&mut h, vec![press(true)]));
    seen.extend(egui_warnings(&mut h, vec![press(false)]));
    for _ in 0..6 {
        seen.extend(egui_warnings(&mut h, vec![]));
    }
    assert!(h.app.mcp.allow_all, "the button was pressed");
    assert!(h.app.mcp.pending.is_empty(), "Allow all let the waiting request through as well");
    assert!(seen.is_empty(), "pressing Allow all warned: {seen:?}");
    // Preferences > Control Surface while an assistant works: its activity log has the same
    // line twice when it makes the same call twice in a second
    let _ = h.app.mcp.pending.drain(..);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_port = 0;
    h.app.prefs.mcp_level = 2;
    for _ in 0..3 {
        h.app.mcp.log.push_back("12:00:01 UTC  get_state {}  ok".into());
        h.app.mcp.log.push_back("12:00:01 UTC  set_track 1  ok".into());
    }
    h.app.open_prefs("Control Surface");
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.extend(egui_warnings(&mut h, vec![]));
    }
    assert!(seen.is_empty(), "the Control Surface page warned: {seen:?}");
    // a request arrives while Preferences is open (the person had just allowed assistants)
    h.app.mcp.allow_all = false;
    h.app.prefs.mcp_confirm = true;
    // a frame for the changed setting first: requests made under the old settings are answered
    // "MCP settings changed" (REVIEW item 208), so these must come after it
    h.frames(1);
    for _ in 0..2 {
        h.app.mcp.pending.push_back(crate::mcp::McpPending { msg: msg.clone(), reply: tx.clone(), at: Instant::now(), what: "change track 1".into(), compared: String::new(), no: 0, allowed: false, arrived: Instant::now(), shown: Some(Instant::now() - Duration::from_secs(5)) });
    }
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.extend(egui_warnings(&mut h, vec![]));
    }
    // the question shows over Preferences and answers (ISSUES #465: when it never appeared the
    // press was skipped and the test passed)
    let r = find_named(&mut h, "Allow all until AudioCraft closes").expect("the Allow all button over Preferences");
    let press = |down| primary(r.center(), down);
    seen.extend(egui_warnings(&mut h, vec![egui::Event::PointerMoved(r.center())]));
    seen.extend(egui_warnings(&mut h, vec![press(true)]));
    seen.extend(egui_warnings(&mut h, vec![press(false)]));
    for _ in 0..6 {
        seen.extend(egui_warnings(&mut h, vec![]));
    }
    assert!(h.app.mcp.allow_all, "the button over Preferences was pressed");
    assert!(seen.is_empty(), "a request over Preferences warned: {seen:?}");
    h.app.prefs.mcp_enabled = false;
}

/// Working beside the person, live: the assistant sees the person's changes in get_changes,
/// builds in the session with the new tools (track, clip, clip settings, effect, marker), its
/// steps are named "Assistant: ..." in History and the status bar, get_changes tells them
/// apart from the person's, and Ctrl+Z (edit.undo) takes them back.
#[test]
fn an_assistant_works_beside_the_person_live() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.frames(2);
    let changes = |h: &mut Harness, since: u64| -> serde_json::Value {
        let ctx = h.ctx.clone();
        let msg = json!({"jsonrpc": "2.0", "id": 99, "method": "tools/call",
            "params": {"name": "get_changes", "arguments": {"since": since}}});
        let r = h.app.mcp_handle(&msg, &ctx).expect("an answer");
        r["result"]["structuredContent"].clone()
    };
    let start = changes(&mut h, 0)["latest"].as_u64().unwrap_or(0);
    // the person changes something
    let file_id = h.app.files[0].id;
    let file_name = h.app.files[0].name.clone();
    h.app.add_clip_at(file_id, 0, 5.0);
    h.frames(1);
    let seen = changes(&mut h, start);
    let list = seen["changes"].as_array().cloned().unwrap_or_default();
    assert!(
        list.iter().any(|c| c["who"] == "you" && c["what"].as_str().unwrap_or("").contains("Insert Clip")),
        "the assistant sees the person's change: {seen}"
    );
    let mark = seen["latest"].as_u64().unwrap_or(0);
    // the assistant builds
    let tracks = h.app.session.as_ref().unwrap().tracks.len();
    let (err, text) = mcp_call(&mut h, 1, "add_track", json!({"name": "AI Pad"}));
    assert!(!err, "{text}");
    assert_eq!(h.app.session.as_ref().unwrap().tracks.len(), tracks + 1);
    assert_eq!(h.app.session.as_ref().unwrap().tracks[tracks].name, "AI Pad");
    let (err, text) = mcp_call(&mut h, 2, "add_clip", json!({"track": tracks, "file": file_name, "start": 1.0}));
    assert!(!err, "{text}");
    let (err, text) = mcp_call(&mut h, 3, "set_clip", json!({"track": tracks, "clip": 0, "gain_db": -6.0, "fade_in": 0.5}));
    assert!(!err, "{text}");
    let (err, text) = mcp_call(&mut h, 4, "move_clip", json!({"track": tracks, "clip": 0, "start": 2.5}));
    assert!(!err, "{text}");
    let c = &h.app.session.as_ref().unwrap().tracks[tracks].clips[0];
    assert!((c.start - 2.5).abs() < 1e-9 && (c.gain_db + 6.0).abs() < 1e-6 && (c.fade_in - 0.5).abs() < 1e-9, "the clip is as asked");
    let effect = crate::dsp::Effect::all_defaults()[1].name().to_string();
    let (err, text) = mcp_call(&mut h, 5, "add_effect", json!({"track": tracks, "effect": effect.to_lowercase()}));
    assert!(!err, "{text}");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[tracks].rack.len(), 1);
    // its steps carry its name, in History and in the status bar
    let label = &h.app.session_hist[h.app.session_hist_pos].0;
    assert_eq!(label, "Assistant: Add Effect", "History names the assistant's step");
    let (err, text) = mcp_call(&mut h, 6, "add_marker", json!({"seconds": 3.0, "name": "Chorus"}));
    assert!(!err, "{text}");
    assert!(h.app.session.as_ref().unwrap().markers.iter().any(|m| m.name == "Chorus"));
    assert!(h.app.status.starts_with("Assistant:"), "the status bar shows it: {}", h.app.status);
    assert!(h.app.assistant_active() && shows_text(&mut h, "AI working"), "and that an AI is at work");
    // get_changes tells whose change is whose
    let mine = changes(&mut h, mark);
    let list = mine["changes"].as_array().cloned().unwrap_or_default();
    assert!(list.len() >= 5, "every step is listed: {mine}");
    assert!(list.iter().all(|c| c["who"] == "assistant"), "and they are the assistant's: {mine}");
    // a wrong reference is a readable refusal, and Ctrl+Z takes the assistant's step back
    let (err, text) = mcp_call(&mut h, 7, "set_clip", json!({"track": tracks, "clip": 9, "mute": true}));
    assert!(err && text.contains("no clip 9"), "{text}");
    let (err, text) = mcp_call(&mut h, 8, "add_effect", json!({"track": 0, "effect": "No Such Effect"}));
    assert!(err && text.contains("list_effects"), "{text}");
    // the marker is its own step (REVIEW item 85), then the effect
    let (err, _) = mcp_call(&mut h, 9, "run_command", json!({"id": "edit.undo"}));
    assert!(!err);
    assert!(!h.app.session.as_ref().unwrap().markers.iter().any(|m| m.name == "Chorus"), "the marker is undone");
    let (err, _) = mcp_call(&mut h, 10, "run_command", json!({"id": "edit.undo"}));
    assert!(!err);
    assert!(h.app.session.as_ref().unwrap().tracks[tracks].rack.is_empty(), "the effect is undone");
}

/// The person's report: an assistant could not turn effects' knobs and sliders. Now it reads a
/// rack's effects with every knob (label, value, range, options) and turns them by name, in any
/// letter case and kept in range; it switches effects on and off, sets their mix, works on the
/// Master's and the open file's racks and on plug-in effects, takes effects off, and each step
/// is undoable.
#[test]
fn an_assistant_turns_effect_knobs() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.frames(2);
    let effect = crate::dsp::Effect::all_defaults()
        .into_iter()
        .find(|e| e.auto_params().len() >= 2)
        .expect("an effect with knobs");
    let (err, text) = mcp_call(&mut h, 1, "add_effect", json!({"track": 0, "effect": effect.name()}));
    assert!(!err, "{text}");
    let ctx = h.ctx.clone();
    let read = |h: &mut Harness, args: serde_json::Value| -> serde_json::Value {
        let msg = json!({"jsonrpc": "2.0", "id": 50, "method": "tools/call", "params": {"name": "get_effects", "arguments": args}});
        h.app.mcp_handle(&msg, &ctx).expect("an answer")["result"]["structuredContent"].clone()
    };
    let rack = read(&mut h, json!({"track": 0}));
    let fx = &rack["effects"][0];
    assert_eq!(fx["effect"], effect.name(), "{rack}");
    let knob = &fx["params"][0];
    let (label, max) = (knob["name"].as_str().unwrap().to_string(), knob["max"].as_f64().unwrap());
    // turned by its label in another letter case, and kept within its range
    let (err, text) = mcp_call(&mut h, 2, "set_effect", json!({"track": 0, "slot": 0, "param": label.to_uppercase(), "value": max + 1000.0}));
    assert!(!err, "{text}");
    let after = read(&mut h, json!({"track": 0}));
    let now = after["effects"][0]["params"][0]["value"].as_f64().unwrap();
    assert!((now - max).abs() < 1e-2, "the knob is at its top ({now} of {max})");
    assert_eq!(h.app.session_hist[h.app.session_hist_pos].0, "Assistant: Effect Setting");
    // off, and half wet
    let (err, text) = mcp_call(&mut h, 3, "set_effect", json!({"track": 0, "slot": 0, "enabled": false, "mix": 0.5}));
    assert!(!err, "{text}");
    let slot = &h.app.session.as_ref().unwrap().tracks[0].rack[0];
    assert!(!slot.enabled && (slot.mix - 0.5).abs() < 1e-6);
    // a knob that is not there is named in the refusal, with the ones that are
    let (err, text) = mcp_call(&mut h, 4, "set_effect", json!({"track": 0, "slot": 0, "param": "no such knob", "value": 1.0}));
    assert!(err && text.contains("its knobs"), "{text}");
    // undo takes the last step back
    let (err, _) = mcp_call(&mut h, 5, "run_command", json!({"id": "edit.undo"}));
    assert!(!err);
    assert!(h.app.session.as_ref().unwrap().tracks[0].rack[0].enabled, "undone");
    // a plug-in effect on the Master: its knobs carry the plug-in's own names
    let entry = crate::plugins::builtin_list().into_iter().find(|e| crate::plugins::info(&e.id).is_some_and(|i| !i.params.is_empty())).expect("a built-in plug-in");
    let (err, text) = mcp_call(&mut h, 6, "add_effect", json!({"track": "master", "effect": entry.id}));
    assert!(!err, "{text}");
    let master = read(&mut h, json!({"track": "master"}));
    let last = master["effects"].as_array().unwrap().len() - 1;
    let p0 = &master["effects"][last]["params"][0];
    let info = crate::plugins::info(&entry.id).unwrap();
    assert_eq!(p0["name"], info.params[0].name, "the plug-in's own name: {master}");
    let target = (info.params[0].min + info.params[0].max) / 2.0;
    let (err, text) = mcp_call(&mut h, 7, "set_effect", json!({"track": "master", "slot": last, "param": info.params[0].name, "value": target}));
    assert!(!err, "{text}");
    let master = read(&mut h, json!({"track": "master"}));
    let v = master["effects"][last]["params"][0]["value"].as_f64().unwrap() as f32;
    assert!((v - target).abs() < 1e-2, "the plug-in's knob turned ({v} vs {target})");
    // take it off again
    let (err, text) = mcp_call(&mut h, 8, "remove_effect", json!({"track": "master", "slot": last}));
    assert!(!err, "{text}");
    assert_eq!(h.app.session.as_ref().unwrap().master.rack.len(), last);
    // the open file's rack in the Waveform editor
    h.app.switch_mode(crate::app::Mode::Waveform);
    h.frames(1);
    if let Some(f) = h.app.cur_mut() {
        f.rack = vec![crate::dsp::EffectSlot::new(effect.clone())];
    }
    let (err, text) = mcp_call(&mut h, 9, "set_effect", json!({"track": "file", "slot": 0, "param": label, "value": max}));
    assert!(!err, "{text}");
    let file = read(&mut h, json!({"track": "file"}));
    assert!((file["effects"][0]["params"][0]["value"].as_f64().unwrap() - max).abs() < 1e-2, "{file}");
}

/// Everything the person does to a mix, an assistant can do too: busses, outputs and sends,
/// reordering effects (their automation follows), automation envelopes, clip envelopes and
/// stretch, and deleting tracks. The mix it builds survives a .sesx save and reopen.
#[test]
fn an_assistant_routes_automates_stretches_and_deletes() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.app.prefs.mcp_rate_per_min = 1000;
    h.frames(2);
    let ctx = h.ctx.clone();
    let call = |h: &mut Harness, name: &str, args: serde_json::Value| -> serde_json::Value {
        let msg = json!({"jsonrpc": "2.0", "id": 77, "method": "tools/call", "params": {"name": name, "arguments": args}});
        let r = h.app.mcp_handle(&msg, &ctx).expect("an answer");
        assert!(!r["result"]["isError"].as_bool().unwrap_or(true), "{name}: {r}");
        r["result"]["structuredContent"].clone()
    };
    let refused = |h: &mut Harness, name: &str, args: serde_json::Value| -> String {
        let msg = json!({"jsonrpc": "2.0", "id": 78, "method": "tools/call", "params": {"name": name, "arguments": args}});
        let r = h.app.mcp_handle(&msg, &ctx).expect("an answer");
        assert!(r["result"]["isError"].as_bool().unwrap_or(false), "{name} should be refused: {r}");
        r["result"]["content"][0]["text"].as_str().unwrap_or("").to_string()
    };
    while h.app.session.as_ref().unwrap().tracks.len() < 2 {
        call(&mut h, "add_track", json!({}));
    }
    // a bus, a track into it, another sending to it
    let bus = call(&mut h, "add_bus", json!({"name": "Verb Bus"}))["track"].as_u64().unwrap() as usize;
    call(&mut h, "set_routing", json!({"track": 0, "output": "verb bus"}));
    call(&mut h, "set_routing", json!({"track": 1, "send_to": bus, "send_db": -9.0, "send_pre_fader": true}));
    {
        let s = h.app.session.as_ref().unwrap();
        let key = crate::session::Session::bus_name_for(s.tracks[bus].id);
        assert_eq!(s.tracks[0].io.output, key);
        let sd = &s.tracks[1].send;
        assert!(sd.on && sd.pre_fader && sd.target == key && (sd.level_db + 9.0).abs() < 1e-4);
    }
    assert_eq!(h.app.session_hist[h.app.session_hist_pos].0, "Assistant: Routing");
    let tracks = call(&mut h, "list_tracks", json!({}));
    assert_eq!(tracks["tracks"][0]["output"]["bus"], bus, "{tracks}");
    assert_eq!(tracks["tracks"][1]["send"]["to"]["name"], "Verb Bus");
    // what cannot be: a send to a plain track, a bus looping back, a send on a bus
    assert!(refused(&mut h, "set_routing", json!({"track": 1, "send_to": 0})).contains("not a bus"));
    let bus2 = call(&mut h, "add_bus", json!({}))["track"].as_u64().unwrap() as usize;
    // a bus may feed another bus, but never back into itself
    call(&mut h, "set_routing", json!({"track": bus2, "output": bus}));
    assert!(refused(&mut h, "set_routing", json!({"track": bus, "output": bus2})).contains("back into itself"));
    call(&mut h, "set_routing", json!({"track": bus2, "output": "master"}));
    refused(&mut h, "set_routing", json!({"track": bus, "send_db": 0.0}));
    // two effects; the first gets automation, then moves below the second: the envelope follows
    let knobbed: Vec<crate::dsp::Effect> = crate::dsp::Effect::all_defaults()
        .into_iter()
        .filter(|e| !e.auto_params().is_empty())
        .take(2)
        .collect();
    for e in &knobbed {
        call(&mut h, "add_effect", json!({"track": 0, "effect": e.name()}));
    }
    let auto = call(&mut h, "get_automation", json!({"track": 0}));
    let path = &knobbed[0].auto_params()[0].0;
    let key = format!("fx.0.{path}");
    assert!(
        auto["automatable"].as_array().unwrap().iter().any(|p| p["param"] == key.as_str()),
        "{auto}"
    );
    let (lo, hi) = (knobbed[0].auto_params()[0].3, knobbed[0].auto_params()[0].4);
    call(&mut h, "set_automation", json!({"track": 0, "param": key, "keyframes": [[1.0, lo], [2.0, hi + 1000.0]]}));
    {
        let t = &h.app.session.as_ref().unwrap().tracks[0];
        let p = t.auto.params.iter().find(|p| p.key == key).expect("the envelope");
        assert_eq!(p.env.len(), 2);
        assert!((p.env[1].1 - hi).abs() < 1e-3, "kept within the knob's range");
        assert!(t.show_vol_env && p.shown && t.io.automation != 0, "the lane opens and plays");
    }
    call(&mut h, "move_effect", json!({"track": 0, "slot": 0, "to": 1}));
    {
        let t = &h.app.session.as_ref().unwrap().tracks[0];
        assert_eq!(t.rack[1].effect.name(), knobbed[0].name());
        assert!(t.auto.params.iter().any(|p| p.key == format!("fx.1.{path}")), "the automation moved with its effect");
        assert!(!t.auto.params.iter().any(|p| p.key == key));
    }
    // removing it takes its automation along
    call(&mut h, "remove_effect", json!({"track": 0, "slot": 1}));
    assert!(h.app.session.as_ref().unwrap().tracks[0].auto.params.iter().all(|p| !p.key.starts_with("fx.1.")));
    // volume and pan automation, the Master's volume
    call(&mut h, "set_automation", json!({"track": 1, "param": "volume", "keyframes": [[0.0, 0.0], [3.0, -20.0]]}));
    call(&mut h, "set_automation", json!({"track": 1, "param": "pan", "keyframes": [[0.0, -100.0], [3.0, 100.0]]}));
    call(&mut h, "set_automation", json!({"track": "master", "param": "volume", "keyframes": [[1.0, -6.0]]}));
    let a1 = call(&mut h, "get_automation", json!({"track": 1}));
    assert_eq!(a1["envelopes"][0]["keyframes"][1], json!([3.0, -20.0]), "{a1}");
    assert_eq!(a1["envelopes"][1]["keyframes"][0], json!([0.0, -100.0]));
    assert_eq!(h.app.session.as_ref().unwrap().master.vol_env, vec![(1.0, -6.0)]);
    // a clip: its own envelope and a stretch to twice its length
    if h.app.session.as_ref().unwrap().tracks[0].clips.is_empty() {
        let file = h.app.files[0].name.clone();
        call(&mut h, "add_clip", json!({"track": 0, "file": file, "start": 0.0}));
    }
    let (len0, speed0) = {
        let c = &h.app.session.as_ref().unwrap().tracks[0].clips[0];
        (c.len, c.speed)
    };
    call(&mut h, "set_automation", json!({"track": 0, "clip": 0, "param": "volume", "keyframes": [[0.0, -12.0], [0.5, 0.0]]}));
    call(&mut h, "set_clip", json!({"track": 0, "clip": 0, "stretch_percent": 200.0 * speed0}));
    {
        let c = &h.app.session.as_ref().unwrap().tracks[0].clips[0];
        assert_eq!(c.env.len(), 2);
        assert!((c.speed - 0.5).abs() < 1e-6 && (c.len - len0 * speed0 * 2.0).abs() < 1e-6, "twice as long: {} {}", c.speed, c.len);
    }
    let tracks = call(&mut h, "list_tracks", json!({}));
    assert!((tracks["tracks"][0]["clips"][0]["stretch_percent"].as_f64().unwrap() - 200.0).abs() < 0.01);
    // saved as .sesx and opened again: busses, routing and automation are all there
    let dir = crate::tests::TestDir::new("mcp_mix");
    let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("mix.sesx");
    let files: Vec<String> = h.app.files.iter().map(|f| f.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|| f.name.clone())).collect();
    let mut copy = h.app.session.as_ref().unwrap().clone();
    for t in copy.tracks.iter_mut() {
        t.clips.clear();
    }
    crate::sesx::export(&copy, &files, &p).unwrap();
    let (back, _) = crate::sesx::import(&p).unwrap();
    assert!(back.tracks[bus].bus && back.tracks[bus].name == "Verb Bus");
    assert_eq!(back.route_label(&back.tracks[0].io.output), "Verb Bus");
    assert_eq!(back.route_label(&back.tracks[1].send.target), "Verb Bus");
    assert!(back.tracks[1].send.on && back.tracks[1].send.pre_fader);
    assert_eq!(back.tracks[1].vol_env.len(), 2);
    assert_eq!(back.tracks[1].auto.pan_env.len(), 2);
    // deleting the bus: the track that went into it goes to the Master, the send switches off
    let before = h.app.session.as_ref().unwrap().tracks.len();
    call(&mut h, "remove_track", json!({"track": bus}));
    {
        let s = h.app.session.as_ref().unwrap();
        assert_eq!(s.tracks.len(), before - 1);
        assert_eq!(s.tracks[0].io.output, "Master");
        assert!(!s.tracks[1].send.on && s.tracks[1].send.target == "None");
    }
    assert_eq!(h.app.session_hist[h.app.session_hist_pos].0, "Assistant: Delete Track");
    // and undo brings it back, routed as before
    call(&mut h, "run_command", json!({"id": "edit.undo"}));
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks.len(), before);
    assert_eq!(s.route_label(&s.tracks[0].io.output), "Verb Bus");
}

/// An assistant draws curves: Bezier keyframes (handles that follow the neighbours, given
/// handles, broken handles, one handle mirrored), hold keyframes, one keyframe's curve changed
/// afterwards, on/off envelopes that always hold, and a clip's fade shaped by points and by its
/// shape. get_automation shows the curves and handles back.
#[test]
fn an_assistant_draws_curves_and_handles() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.app.prefs.mcp_rate_per_min = 1000;
    h.frames(2);
    let ctx = h.ctx.clone();
    let call = |h: &mut Harness, name: &str, args: serde_json::Value| -> (bool, serde_json::Value) {
        let msg = json!({"jsonrpc": "2.0", "id": 90, "method": "tools/call", "params": {"name": name, "arguments": args}});
        let r = h.app.mcp_handle(&msg, &ctx).expect("an answer");
        let err = r["result"]["isError"].as_bool().unwrap_or(true);
        (err, if err { r["result"]["content"][0]["text"].clone() } else { r["result"]["structuredContent"].clone() })
    };
    let ok = |h: &mut Harness, name: &str, args: serde_json::Value| -> serde_json::Value {
        let (err, v) = call(h, name, args);
        assert!(!err, "{name}: {v}");
        v
    };
    // the tool list offers set_curve with its curves
    let tools = h.app.mcp_handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), &ctx).unwrap();
    assert!(tools["result"]["tools"].as_array().unwrap().iter().any(|t| t["name"] == "set_curve"));
    ok(&mut h, "set_automation", json!({"track": 0, "param": "volume", "keyframes": [
        [0.0, 0.0],
        {"seconds": 1.0, "value": -12.0, "curve": "bezier"},
        {"seconds": 2.0, "value": -6.0, "curve": "broken", "in": [-0.3, 2.0], "out": [0.2, -4.0]},
        {"seconds": 3.0, "value": 0.0, "curve": "hold"}
    ]}));
    {
        let t = &h.app.session.as_ref().unwrap().tracks[0];
        let hs = &t.auto.vol_h;
        assert_eq!(hs.len(), 4);
        assert!(!hs[0].on && !hs[0].hold);
        assert!(hs[1].on && !hs[1].broken && hs[1].out_dt > 0.0 && hs[1].in_dt < 0.0, "handles that follow the neighbours");
        assert!(hs[2].on && hs[2].broken);
        assert!((hs[2].in_dt + 0.3).abs() < 1e-9 && (hs[2].in_dv - 2.0).abs() < 1e-6);
        assert!((hs[2].out_dt - 0.2).abs() < 1e-9 && (hs[2].out_dv + 4.0).abs() < 1e-6);
        assert!(hs[3].hold);
        // the curve is what plays: baked, it needs more straight lines than the four keyframes
        assert!(crate::curves::bake(&t.vol_env, hs, false, 0.01).len() > 4);
    }
    let auto = ok(&mut h, "get_automation", json!({"track": 0}));
    let keys = &auto["envelopes"][0]["keyframes"];
    assert_eq!(keys[0], json!([0.0, 0.0]), "{auto}");
    assert_eq!(keys[1]["curve"], "bezier");
    assert_eq!(keys[2]["curve"], "broken");
    assert_eq!(keys[2]["in"], json!([-0.3, 2.0]));
    assert_eq!(keys[2]["out"], json!([0.2, -4.0]));
    assert_eq!(keys[3]["curve"], "hold");
    // pan: one handle given on a smooth keyframe mirrors the other, in pan's -100..100
    ok(&mut h, "set_automation", json!({"track": 0, "param": "pan", "keyframes": [
        {"seconds": 0.0, "value": -100.0, "out": [0.5, 50.0]}, [2.0, 100.0]
    ]}));
    {
        let ph = &h.app.session.as_ref().unwrap().tracks[0].auto.pan_h;
        assert!(ph[0].on && !ph[0].broken, "handles alone make a Bezier keyframe");
        assert!((ph[0].out_dv - 0.5).abs() < 1e-6 && (ph[0].in_dv + 0.5).abs() < 1e-6 && (ph[0].in_dt + 0.5).abs() < 1e-9);
    }
    // one keyframe changed afterwards: straightened, then curved by its out handle
    ok(&mut h, "set_curve", json!({"track": 0, "param": "volume", "keyframe": 1, "curve": "linear"}));
    assert!(!h.app.session.as_ref().unwrap().tracks[0].auto.vol_h[1].on);
    assert_eq!(h.app.session_hist[h.app.session_hist_pos].0, "Assistant: Keyframe Curve");
    ok(&mut h, "set_curve", json!({"track": 0, "param": "volume", "keyframe": 0, "out": [0.4, 3.0]}));
    {
        let k = h.app.session.as_ref().unwrap().tracks[0].auto.vol_h[0];
        assert!(k.on && (k.out_dt - 0.4).abs() < 1e-9 && (k.in_dv + 3.0).abs() < 1e-6);
    }
    let (err, text) = call(&mut h, "set_curve", json!({"track": 0, "param": "volume", "keyframe": 9}));
    assert!(err && text.as_str().unwrap().contains("4 keyframes"), "{text}");
    let (err, _) = call(&mut h, "set_curve", json!({"track": 0, "param": "volume", "keyframe": 0, "curve": "wobbly"}));
    assert!(err);
    // undo takes the last curve back
    ok(&mut h, "run_command", json!({"id": "edit.undo"}));
    assert!(!h.app.session.as_ref().unwrap().tracks[0].auto.vol_h[0].on);
    // on/off envelopes always hold, whatever curve is asked
    ok(&mut h, "set_automation", json!({"track": 0, "param": "mute", "curve": "bezier", "keyframes": [[0.0, 1.0], [1.0, 0.0]]}));
    {
        let t = &h.app.session.as_ref().unwrap().tracks[0];
        let m = t.auto.params.iter().find(|p| p.key == "mute").unwrap();
        assert!(m.hs.iter().all(|h| h.hold));
    }
    // a clip's fade: its shape, and points with a smooth curve through them
    if h.app.session.as_ref().unwrap().tracks[0].clips.is_empty() {
        let file = h.app.files[0].name.clone();
        ok(&mut h, "add_clip", json!({"track": 0, "file": file, "start": 0.0}));
    }
    ok(&mut h, "set_clip", json!({"track": 0, "clip": 0, "fade_in": 0.5, "fade_out_shape": -0.6}));
    ok(&mut h, "set_automation", json!({"track": 0, "clip": 0, "param": "fade_in", "curve": "bezier", "keyframes": [[0.5, 0.8]]}));
    {
        let c = &h.app.session.as_ref().unwrap().tracks[0].clips[0];
        assert!((c.curves.fout_shape + 0.6).abs() < 1e-6);
        assert_eq!(c.curves.fin_pts, vec![(0.5, 0.8)]);
        assert!(c.curves.fin_h[0].on);
    }
    let clip = ok(&mut h, "get_automation", json!({"track": 0, "clip": 0}));
    assert_eq!(clip["envelopes"][2]["param"], "fade_in");
    assert_eq!(clip["envelopes"][2]["keyframes"][0]["curve"], "bezier", "{clip}");
    assert!((clip["fades"]["fade_out_shape"].as_f64().unwrap() + 0.6).abs() < 1e-3);
}

/// An assistant's edit that arrives while the person drags something waits until the mouse is
/// let go, so the two never pull at the same thing.
#[test]
fn an_assistant_edit_waits_while_the_person_drags() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_port = 0;
    h.app.prefs.mcp_token = "d".repeat(40);
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    h.frames(2);
    let port = h.app.mcp.server.as_ref().expect("listening").port;
    let token = h.app.prefs.mcp_token.clone();
    // the person holds the mouse down (somewhere in the window)
    let at = Pos2::new(700.0, 870.0);
    let button = |pressed| primary(at, pressed);
    h.frames_with(1, vec![egui::Event::PointerMoved(at), button(true)]);
    let edit = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "set_track", "arguments": {"track": 1, "mute": true}}})
    .to_string();
    let worker = std::thread::spawn(move || crate::mcp::post(port, &token, &edit));
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 5, |h| !h.app.mcp.held.is_empty());
    assert_eq!(h.app.mcp.held.len(), 1, "the edit waits while the mouse is down");
    h.frames(3);
    assert!(!h.app.session.as_ref().unwrap().tracks[1].mute, "nothing changed under the person's hand");
    h.frames_with(1, vec![button(false)]);
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 5, |_| worker.is_finished());
    let (code, text) = worker.join().unwrap().unwrap();
    assert_eq!(code, 200, "{text}");
    assert!(h.app.session.as_ref().unwrap().tracks[1].mute, "let go: the edit is done");
    h.app.prefs.mcp_enabled = false;
    h.frames(1);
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
    use crate::tests_review::mcp_raw;
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}).to_string();
    // no token
    let r = mcp_raw(port, &format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ));
    assert!(r.starts_with("HTTP/1.1 401"), "{r}");
    // a web page's origin
    let r = mcp_raw(port, &format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://web.page.example\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ));
    assert!(r.starts_with("HTTP/1.1 403"), "{r}");
    // GET is not served
    let r = mcp_raw(port, &format!(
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
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    let wait_end = Instant::now() + WAIT_DEADLINE;
    while Instant::now() < wait_end {
        h.frames(1);
        if worker.is_finished() {
            answer = Some(worker.join().unwrap());
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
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
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 5, |h| !h.app.mcp.pending.is_empty());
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
        // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
        frames_until(h, 5, |_| worker.is_finished());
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
    use crate::tests_review::mcp_raw;
    let del = format!(
        "DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nMcp-Session-Id: {sid}\r\n\r\n"
    );
    assert!(mcp_raw(port, &del).starts_with("HTTP/1.1 200"));
    assert!(mcp_raw(port, &del).starts_with("HTTP/1.1 404"));
    let (code, _) = crate::mcp::post_in(port, &token, &ping, &mut link.clone()).unwrap();
    assert_eq!(code, 404, "the ended session is gone");
    // a page posting a form is turned away
    let r = mcp_raw(port, &format!(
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
    let spot = key_spot(&h, EnvTarget::ClipVol(b), 1)
        .expect("keyframe drawn");
    assert!(h.app.multi_drag.readout.is_none(), "nothing before a drag");
    let press = |pos, pressed| primary(pos, pressed);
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
    let press = |pos, pressed| pointer(pos, egui::PointerButton::Primary, pressed, mods);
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
        let spot = key_spot(&h, EnvTarget::ClipVol(b), 1)
            .unwrap();
        drag_held(&mut h, spot, spot + vec2(0.0, -40.0), mods);
        h.frames(2);
        // how far it moved on screen (the dB scale is not linear, the screen is)
        let after = key_spot(&h, EnvTarget::ClipVol(b), 1)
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
    // a device with outputs 1-4 (on a stereo device the track plays through the Master)
    live.out_channels = 4;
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
    let p = crate::prefs::Prefs {
        history_limit: 5,
        default_lane_height: 200.0,
        pre_render_tracks: true,
        auto_crossfade: false,
        auto_scroll_mode: 1,
        ..Default::default()
    };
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
    h.app.autosave_at = Some(Instant::now() - Duration::from_secs(61));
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
    h.app.autosave_at = Some(Instant::now() - Duration::from_secs(61));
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
    assert_eq!(smooth.frames(), 800, "exactly the selection goes, no more");
    assert_eq!(&smooth.ch[0][..400], &d.ch[0][..400], "before the cut: untouched");
    assert_eq!(&smooth.ch[0][410..], &d.ch[0][610..], "after the seam: the same audio at the same time");
    let seam = &smooth.ch[0][400..410];
    assert!(seam.iter().all(|v| v.abs() < 1.0), "the seam passes through the middle: {seam:?}");
    assert!(seam[0] > 0.5 && seam[9] < -0.5, "from one side to the other: {seam:?}");
    // a fade longer than what follows the cut is shortened to it; deleting to the end is plain
    assert_eq!(d.without_smooth(400, 995, 10).frames(), 405);
    assert_eq!(d.without_smooth(400, 1000, 10).frames(), 400);
    // dither
    let tmp = test_dir("ac-dither");
    let mut c = crate::audio::AudioData::new(8000, 1, 2000);
    for v in c.ch[0].iter_mut() {
        *v = 0.3;
    }
    let mut p = crate::prefs::Prefs {
        dither_on: false,
        ..Default::default()
    };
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
    let p = crate::prefs::Prefs {
        fx_default_mix: 40.0,
        ..Default::default()
    };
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
    let mut p = crate::prefs::Prefs {
        // the default crossfade curve
        default_crossfade_curve: 0,
        ..Default::default()
    };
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
    // straight from (0, 0) to the point (0.5, 0.2): 0.1 halfway (it was a spline, ISSUES #530)
    assert!((straight - 0.1).abs() < 1e-3, "a straight segment when off: {straight}");
    p.clip_fade_points_smooth = true;
    crate::prefs::set_live(&p);
    let smooth = crate::curves::fade_gain(&pts, &[], 0.25, &|x| x as f32);
    assert!((smooth - straight).abs() > 1e-3, "a smooth curve when on: {smooth}");
    // overlaps
    let mut s = crate::session::Session::new("t", 48000, 0);
    s.add_track(true);
    let mk = |id: u64, start: f64, len: f64| crate::session::Clip { auto_in: true, auto_out: true, ..crate::session::Clip::test(id, 1, start, len) };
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
    let p = crate::prefs::Prefs {
        save_peak_files: true,
        ..Default::default()
    };
    crate::prefs::set_live(&p);
    let built = crate::peakcache::peaks_for(&wav, &data);
    let cached = crate::peakcache::load(&wav, &data).expect("saved in the cache");
    assert!(cached.whole().is_some() && cached.whole() == built.whole(), "the same peaks come back");
    // a changed file is not mistaken for the old one
    let d2 = crate::dsp::gen_tone(48000, 2, 0.4, 440.0, crate::dsp::Wave::Sine, -6.0);
    std::thread::sleep(Duration::from_millis(20));
    crate::audio::save_wav(&wav, &d2, 16, false).unwrap();
    let data2 = crate::audio::load(&wav).unwrap().data;
    assert!(crate::peakcache::load(&wav, &data2).is_none(), "the changed file has no cache yet");
    let _ = crate::peakcache::peaks_for(&wav, &data2);
    assert!(crate::peakcache::load(&wav, &data2).is_some(), "the changed file's peaks are saved");
    // a cache file of the format before craft's (0.34 and earlier) goes at the next prune, so
    // the cache is rebuilt once; the current one stays under the limit
    let old = crate::peakcache::cache_dir().join("0123456789abcdef.acpk");
    std::fs::write(&old, b"ACPK01").unwrap();
    crate::peakcache::prune(u64::MAX);
    assert!(!old.exists(), "the old-format file is gone");
    assert!(crate::peakcache::load(&wav, &data2).is_some(), "the current one stays");
    // the limit
    crate::peakcache::prune(0);
    assert!(crate::peakcache::load(&wav, &data2).is_none());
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

/// Reported mix bugs: a pre-fader send ignores the fader with a post-fader rack too; soloing a
/// bus keeps the tracks feeding it (by output or send) playing into it; an output pair the
/// device does not have plays through the Master; a pre-rendered bus never keeps the gauge busy.
#[test]
fn sends_solo_busses_and_missing_outputs_behave() {
    let h = Harness::new(true, true);
    let mut s = h.app.session.clone().unwrap();
    let files = &h.app.files;
    let look = |id: u64| files.iter().find(|f| f.id == id).map(|f| f.data.clone());
    let peak = |s: &crate::session::Session| -> f32 {
        let mix = s.snapshot(&look);
        let d = crate::session::mixdown(&mix, s.rate, 0.5, 0.7);
        d.ch[0].iter().fold(0.0f32, |m, v| m.max(v.abs()))
    };
    s.tracks[0].mute = true;
    let alone = peak(&s);
    assert!(alone > 1e-3);
    let b = s.add_bus();
    let key = crate::session::Session::bus_name_for(s.tracks[b].id);
    // a pre-fader send with the rack after the fader: the fader all the way down still sends
    s.tracks[1].fx.pre_fader = false;
    // a +12 dB effect in that rack: the pre-fader send is dry, before both fader and rack
    s.tracks[1].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 12.0 })];
    s.tracks[1].volume_db = -60.0;
    s.tracks[1].send = crate::session::TrackSend { on: true, target: key.clone(), level_db: 0.0, pre_fader: true };
    let sent = peak(&s);
    assert!((sent / alone - 1.0).abs() < 0.05, "the pre-fader send carries the track at full level: {sent} vs {alone}");
    // post-fader: the send follows the fader down
    s.tracks[1].send.pre_fader = false;
    assert!(peak(&s) < alone * 0.01, "a post-fader send follows the fader");
    s.tracks[1].volume_db = 0.0;
    s.tracks[1].send.pre_fader = true;
    s.tracks[1].rack.clear();
    // solo the bus: the track keeps sending into it, but its own path to the Master is quiet
    s.tracks[b].solo = true;
    let soloed = peak(&s);
    assert!((soloed / alone - 1.0).abs() < 0.05, "only the bus is heard, fed by the track: {soloed} vs {alone}");
    // the whole track into the soloed bus
    s.tracks[1].send.on = false;
    s.tracks[1].io.output = key.clone();
    assert!((peak(&s) / alone - 1.0).abs() < 0.05, "a track routed into a soloed bus keeps playing");
    s.tracks[b].solo = false;
    s.tracks[1].io.output = "Master".into();
    // "Out 3/4" on a stereo device: heard through the Master, not lost
    s.tracks[1].io.output = "Out 3/4".into();
    let mix = s.snapshot(&look);
    let mut cache = crate::session::ChainCache::live();
    cache.out_channels = 2;
    let rate = s.rate as f32;
    cache.sync(&mix, rate);
    let (mut out, mut tmp, mut pk) = (vec![], vec![], vec![]);
    crate::session::render_mix(&mix, &mut cache, rate, 0.5, 4096, &mut out, &mut tmp, &mut pk);
    let master = out[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(master > alone * 0.5, "a missing output pair plays through the Master: {master}");
    // with four outputs it goes to them instead
    cache.out_channels = 4;
    crate::session::render_mix(&mix, &mut cache, rate, 0.5, 4096, &mut out, &mut tmp, &mut pk);
    let master = out[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let direct = cache.direct.get(2).map(|c| c.iter().fold(0.0f32, |m, v| m.max(v.abs()))).unwrap_or(0.0);
    assert!(master < 1e-6 && direct > alone * 0.5, "Out 3/4 exists: there, not the Master ({master}, {direct})");
}

/// Second review: busses feed busses and a solo follows the chain (Drums -> Drum Group -> Mix
/// Bus); the mix with a post-fader rack and a pre-fader send is the same with Pre-render on or
/// off; automated Mute silences a pre-fader send; a delete shorter than the smooth-delete fade
/// never mixes the audio after the cut with a shifted copy of itself.
#[test]
fn nested_busses_prerender_sends_mute_and_short_smooth_deletes() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    let files: Vec<(u64, std::sync::Arc<crate::audio::AudioData>)> = h.app.files.iter().map(|f| (f.id, f.data.clone())).collect();
    let look = |id: u64| files.iter().find(|f| f.0 == id).map(|f| f.1.clone());
    let peak_of = |d: &crate::audio::AudioData| d.ch[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let peak = |s: &crate::session::Session| -> f32 {
        let mix = s.snapshot(&look);
        peak_of(&crate::session::mixdown(&mix, s.rate, 0.5, 0.7))
    };
    let mut s = h.app.session.clone().unwrap();
    s.tracks[0].mute = true;
    let alone = peak(&s);
    // Drums (track 1) -> Drum Group -> Mix Bus -> Master
    let grp = s.add_bus();
    let mixb = s.add_bus();
    let (gk, mk) = (
        crate::session::Session::bus_name_for(s.tracks[grp].id),
        crate::session::Session::bus_name_for(s.tracks[mixb].id),
    );
    s.tracks[1].io.output = gk.clone();
    s.tracks[grp].io.output = mk.clone();
    assert_eq!(s.out_bus(grp), Some(mixb), "a bus feeds a bus");
    assert!((peak(&s) / alone - 1.0).abs() < 0.05, "through two unity busses it sounds the same");
    s.tracks[mixb].volume_db = -60.0;
    assert!(peak(&s) < alone * 0.01, "the Mix Bus fader has the last word");
    s.tracks[mixb].volume_db = 0.0;
    // a loop is never followed: Mix Bus back into Drum Group plays to the Master
    s.tracks[mixb].io.output = gk.clone();
    assert_eq!(s.out_bus(mixb), None, "no loop");
    s.tracks[mixb].io.output = "Master".into();
    // solo the Mix Bus: the drums two levels up keep playing
    s.tracks[mixb].solo = true;
    assert!((peak(&s) / alone - 1.0).abs() < 0.05, "soloing the Mix Bus keeps the drums: {} vs {alone}", peak(&s));
    s.tracks[mixb].solo = false;
    s.tracks[1].io.output = "Master".into();
    // a post-fader rack (+12 dB) and a pre-fader send to the Drum Group, fader at -20 dB
    {
        let t = &mut s.tracks[1];
        t.fx.pre_fader = false;
        t.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 12.0 })];
        t.volume_db = -20.0;
        t.send = crate::session::TrackSend { on: true, target: gk.clone(), level_db: 0.0, pre_fader: true };
    }
    let live = crate::session::mixdown(&s.snapshot(&look), s.rate, 0.2, 1.2);
    h.app.session = Some(s.clone());
    h.app.session.as_mut().unwrap().tracks[1].prerender = true;
    h.app.session.as_mut().unwrap().touch();
    h.app.finish_prerenders();
    let tid = s.tracks[1].id;
    assert!(h.app.prerender.contains_key(&tid), "pre-rendered");
    let pre = &h.app.prerender;
    let mut s2 = s.clone();
    s2.tracks[1].prerender = true;
    let mix = s2.snapshot_with(&look, &|id| pre.get(&id).map(|p| p.range()));
    assert!(mix.tracks[1].pre.is_some(), "the mix plays the pre-render");
    let rendered = crate::session::mixdown(&mix, s.rate, 0.2, 1.2);
    let diff = live.ch[0].iter().zip(&rendered.ch[0]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(diff < peak_of(&live) * 0.02 + 1e-4, "Pre-render on or off, the same mix (largest difference {diff})");
    // automated Mute silences the send as well as the track
    let pk = s.tracks[1].auto.param_mut("mute", "Mute", "", 0.0, 1.0);
    s.tracks[1].auto.params[pk].env = vec![(0.0, 1.0)];
    s.tracks[1].io.automation = 1;
    assert!(peak(&s) < 1e-6, "muted by automation: nothing reaches the bus either ({})", peak(&s));
    // smooth delete: 10 frames deleted with a 100-frame fade
    let mut d = crate::audio::AudioData::new(1000, 1, 1000);
    for (i, v) in d.ch[0].iter_mut().enumerate() {
        *v = (i as f32 * 0.37).sin();
    }
    let cut = d.without_smooth(400, 410, 100);
    assert_eq!(cut.frames(), 990);
    assert_eq!(&cut.ch[0][..400], &d.ch[0][..400]);
    assert_eq!(&cut.ch[0][410..], &d.ch[0][420..], "after a fade as long as the delete, the audio is untouched");
}

/// Third review: a send through slower busses holds the track's output back to match; bus
/// loops in a loaded session are broken as they play; a pre-render is not made again for
/// things it does not hold (a send's level, a post-fader rack's knob, the fader).
#[test]
fn send_delays_bus_loops_and_prerender_keys() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    let mut s = h.app.session.clone().unwrap();
    let grp = s.add_bus();
    let mixb = s.add_bus();
    let (gk, mk) = (
        crate::session::Session::bus_name_for(s.tracks[grp].id),
        crate::session::Session::bus_name_for(s.tracks[mixb].id),
    );
    s.tracks[grp].io.output = mk.clone();
    s.tracks[1].send = crate::session::TrackSend { on: true, target: gk.clone(), level_db: 0.0, pre_fader: false };
    let files: Vec<(u64, std::sync::Arc<crate::audio::AudioData>)> = h.app.files.iter().map(|f| (f.id, f.data.clone())).collect();
    let mix = s.snapshot(&|id| files.iter().find(|f| f.0 == id).map(|f| f.1.clone()));
    // the Drum Group delays 100 frames and the Mix Bus 50: the track's own output (straight to
    // the Master) waits 150 frames for its send
    let mut own = vec![0usize; mix.tracks.len()];
    own[grp] = 100;
    own[mixb] = 50;
    let off = crate::session::ChainCache::path_offsets(&mix, &own);
    assert_eq!(off[1], (150, 0), "{off:?}");
    assert_eq!(off[0], (0, 0), "no send: nothing to wait for");
    // the delay line gives back what came in `d` frames before
    let mut d = crate::session::Delay::default();
    let outs: Vec<f32> = (0..6).map(|i| d.step(i as f32, 0.0, 3).0).collect();
    assert_eq!(outs, vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0]);
    // a loop between two busses (as a file can hold): the first goes to the Master
    s.tracks[mixb].io.output = gk.clone();
    assert_eq!(s.break_bus_loops(), 1);
    assert_eq!(s.out_bus(mixb), Some(grp), "Mix Bus -> Drum Group stays");
    assert_eq!(s.tracks[grp].io.output, "Master", "the loop is broken where it plays");
    assert_eq!(s.break_bus_loops(), 0);
    // pre-render keys follow only what the render holds
    let mut t = s.tracks[1].clone();
    t.fx.pre_fader = false;
    t.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 3.0 })];
    let k0 = h.app.prerender_key(&t);
    t.send.level_db = -6.0;
    t.volume_db = -10.0;
    t.rack[0].effect = crate::dsp::Effect::Amplify { gain_db: 9.0 };
    t.name = "Renamed".into();
    assert_eq!(h.app.prerender_key(&t), k0, "send level, fader, post-fader knob, name: no new render");
    t.clips[0].gain_db += 3.0;
    assert_ne!(h.app.prerender_key(&t), k0, "a clip change renders again");
    // a pre-fader rack is part of the render
    let mut u = s.tracks[1].clone();
    u.fx.pre_fader = true;
    u.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 3.0 })];
    let k1 = h.app.prerender_key(&u);
    u.rack[0].effect = crate::dsp::Effect::Amplify { gain_db: 9.0 };
    assert_ne!(h.app.prerender_key(&u), k1, "its knob renders again");
}

/// Fourth review. A session double-clicked into the running window opens beside the unsaved
/// work (which stays open, put aside, as it was; nothing is asked), and nothing is opened while
/// exporting. Held-back sound plays out after a clip ends; a pre-fader send before a post-fader
/// rack waits for the rack's latency; a pre-render keeps its polarity once and follows the
/// automation switch.
#[test]
fn handed_sessions_ask_first_and_held_sound_plays_out() {
    let dir = test_dir("ac-handover");
    let mut h = Harness::new(true, true);
    h.frames(2);
    // another session on disk (A), and unsaved work in the open one
    let a = dir.join("A.acsession");
    h.app.session.as_mut().unwrap().path = Some(a.clone());
    h.app.save_session(false);
    assert!(a.is_file());
    {
        let s = h.app.session.as_mut().unwrap();
        s.path = None;
        s.name = "Work".into();
        s.tracks[0].volume_db = -3.0;
        s.touch();
    }
    assert!(h.app.item_unsaved(crate::dock::CloseItem::Session), "unsaved work");
    h.app.screenshot = None;
    let (tx, rx) = std::sync::mpsc::channel();
    h.app.extra.open_requests = Some(rx);
    tx.send(vec![a.clone()]).unwrap();
    h.frames(2);
    // it opens at once; the unsaved work stays open, put aside, as it was
    assert!(h.app.close_queue.is_none(), "nothing to ask: nothing is replaced");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(a.as_path()), "the new session is the one edited");
    assert_eq!(h.app.extra.parked.len(), 1);
    assert_eq!(h.app.extra.parked[0].session.name, "Work");
    assert!(h.app.extra.parked[0].session.dirty, "its changes are kept");
    // handed over again: already open, not opened twice
    tx.send(vec![a.clone()]).unwrap();
    h.frames(2);
    assert_eq!(h.app.extra.parked.len(), 1, "not opened twice");
    // busy exporting: nothing opens, and it says why
    let (_keep, done) = std::sync::mpsc::channel();
    h.app.extra.video_export = Some(crate::extras::VideoExportJob {
        done,
        path: dir.join("v.mp4"),
        progress: Default::default(),
        cancel: Default::default(),
        started: Instant::now(),
    });
    let files_before = h.app.files.len();
    h.app.open_paths_asking(vec![dir.join("x.wav")]);
    assert_eq!(h.app.files.len(), files_before, "not opened while exporting");
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, b)) if t == "Not opened" && b.contains("exporting")));
    h.app.extra.video_export = None;
    h.app.dialog = None;
    h.app.screenshot = Some(dir.join("shot.png"));
    let _ = std::fs::remove_dir_all(&dir);

    // the mix: track 1 alone, sending (almost nothing) to a bus whose effect delays it, so the
    // track's own output is held back to match
    let mut s = h.app.session.clone().unwrap();
    for (i, t) in s.tracks.iter_mut().enumerate() {
        t.mute = i != 1;
    }
    let b = s.add_bus();
    let key = crate::session::Session::bus_name_for(s.tracks[b].id);
    let slow = crate::dsp::Effect::SpectralRepair { cutoff_hz: None, mode: 1, amount: 0.0, reduce_db: 0.0 };
    let lat = crate::dsp::Chain::new(&[crate::dsp::EffectSlot::new(slow.clone())], s.rate as f32).latency();
    assert!(lat > 100, "a delaying effect: {lat}");
    s.tracks[b].rack = vec![crate::dsp::EffectSlot::new(slow)];
    s.tracks[1].send = crate::session::TrackSend { on: true, target: key, level_db: -96.0, pre_fader: false };
    let files: Vec<(u64, std::sync::Arc<crate::audio::AudioData>)> = h.app.files.iter().map(|f| (f.id, f.data.clone())).collect();
    let look = |id: u64| files.iter().find(|f| f.0 == id).map(|f| f.1.clone());
    let end = s.tracks[1].clips.iter().map(|c| c.end()).fold(0.0, f64::max);
    let mix = s.snapshot(&look);
    let d = crate::session::mixdown(&mix, s.rate, 0.0, end + 1.0);
    let r = s.rate as f64;
    // the last stretch before the clip's end, as long as the held-back part: not missing
    let a0 = ((end - 0.9 * lat as f64 / r) * r) as usize;
    let a1 = ((end - 0.1 * lat as f64 / r) * r) as usize;
    let tail = d.ch[0][a0..a1].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(tail > 1e-4, "the end of the clip plays out of the delay line ({tail})");
    // a pre-fader send before a post-fader rack with latency waits for that latency
    let mut s2 = s.clone();
    s2.tracks[1].fx.pre_fader = false;
    s2.tracks[1].send.pre_fader = true;
    s2.tracks[b].rack.clear();
    let mix2 = s2.snapshot(&look);
    let mut own = vec![0usize; mix2.tracks.len()];
    own[1] = 300;
    assert_eq!(crate::session::ChainCache::path_offsets(&mix2, &own)[1], (0, 300), "the send waits for the rack");
    // delay slots belong to a track by id: another track's slot is emptied before use
    let mut cache = crate::session::ChainCache::default();
    cache.sync(&mix, s.rate as f32);
    cache.path_delays[1].0 = 424242;
    let (mut out, mut tmp, mut pk) = (vec![], vec![], vec![]);
    crate::session::render_mix(&mix, &mut cache, s.rate as f32, 0.5, 256, &mut out, &mut tmp, &mut pk);
    assert_eq!(cache.path_delays[1].0, s.tracks[1].id);
    // pre-render keys: automation Off vs on renders again; Read vs Latch does not
    let mut t = s.tracks[1].clone();
    t.io.automation = 1;
    let k_read = h.app.prerender_key(&t);
    t.io.automation = 2;
    assert_eq!(h.app.prerender_key(&t), k_read);
    t.io.automation = 0;
    assert_ne!(h.app.prerender_key(&t), k_read, "Off renders again");
    // inverted polarity is applied once with a pre-render, as without it
    let mut p = h.app.session.clone().unwrap();
    for (i, t) in p.tracks.iter_mut().enumerate() {
        t.mute = i != 1;
    }
    p.tracks[1].io.invert = true;
    let live = crate::session::mixdown(&p.snapshot(&look), p.rate, 0.2, 1.0);
    p.tracks[1].prerender = true;
    p.touch();
    h.app.session = Some(p.clone());
    h.app.finish_prerenders();
    let pre = &h.app.prerender;
    let mix = p.snapshot_with(&look, &|id| pre.get(&id).map(|x| x.range()));
    assert!(mix.tracks[1].pre.is_some());
    let rendered = crate::session::mixdown(&mix, p.rate, 0.2, 1.0);
    let diff = live.ch[0].iter().zip(&rendered.ch[0]).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    let peak = live.ch[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak > 1e-3 && diff < peak * 0.02 + 1e-4, "inverted once either way (difference {diff}, peak {peak})");
}

/// Fifth review: opening never cuts across a Save Changes question (Close All, quitting); a
/// file closed while the session question is up joins it; the session question is never
/// skipped; the session already open is not reloaded over its edits; an .xml is a session
/// only when it holds one; several sessions at once say which were not opened. Delay lines
/// keep their sound when the delay changes and hold nothing on a way that is not used.
#[test]
fn open_requests_wait_for_questions_and_delays_keep_their_sound() {
    let dir = test_dir("ac-fifth");
    let mut h = Harness::new(true, true);
    h.frames(2);
    let a = dir.join("A.acsession");
    h.app.session.as_mut().unwrap().path = Some(a.clone());
    h.app.save_session(false);
    let dirty = |h: &mut Harness| {
        let s = h.app.session.as_mut().unwrap();
        s.path = None;
        s.name = "Work".into();
        change_session(h);
    };
    dirty(&mut h);
    h.app.screenshot = None;
    // a question already up (Close All's): opening is refused, the question stays as it was
    let q = (vec![CloseItem::Session], false);
    h.app.close_queue = Some(q.clone());
    h.app.close_after = Some(crate::filecmds::CloseAfter::All);
    h.app.open_paths_asking(vec![a.clone()]);
    assert_eq!(h.app.close_queue, Some(q), "the question is untouched");
    // the reason waits behind the question (never over it)
    // the reason shows at once (the question steps aside while it is read)
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, b)) if t == "Not opened" && b.contains("Answer the Save Changes question")));
    h.app.close_queue = None;
    h.app.close_after = None;
    h.app.dialog = None;
    h.app.extra.dialog_queue.clear();
    // the session opens beside the unsaved work, which stays open (put aside); a
    // double-click on it in the Files panel brings it back
    h.app.open_paths_asking(vec![a.clone()]);
    assert!(h.app.close_queue.is_none(), "nothing asked");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(a.as_path()));
    let work = h.app.extra.parked.iter().find(|p| p.session.name == "Work").map(|p| p.session.uid).expect("the work is still open");
    assert!(h.app.switch_session(work));
    assert_eq!(h.app.session.as_ref().unwrap().name, "Work", "back as it was");
    // the session already open: not reloaded over its edits
    h.app.session.as_mut().unwrap().path = Some(a.clone());
    let edited = h.app.session.as_ref().unwrap().tracks[0].volume_db;
    h.app.open_paths_asking(vec![a.clone()]);
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].volume_db, edited, "edits kept");
    assert!(h.app.status.contains("already open"), "{}", h.app.status);
    assert!(h.app.close_queue.is_none());
    // .xml: a session only when it holds one
    let markers = dir.join("markers.xml");
    std::fs::write(&markers, "<?xml version=\"1.0\"?><markers><marker/></markers>").unwrap();
    let sx = dir.join("other.xml");
    std::fs::write(&sx, "<?xml version=\"1.0\"?>\n<sesx version=\"1.9\"><session/></sesx>").unwrap();
    assert!(!crate::library::is_session_file(&markers));
    assert!(crate::library::is_session_file(&sx));
    assert!(crate::library::is_session_file(std::path::Path::new("x.SESX")));
    // several sessions: each opens (C is not there, so it says so), the first is shown
    h.app.screenshot = Some(dir.join("shot.png"));
    let b = dir.join("B.acsession");
    std::fs::copy(&a, &b).unwrap();
    h.app.open_paths_asking(vec![b.clone(), dir.join("C.sesx")]);
    assert!(!h.app.extra.parked.iter().any(|p| p.session.path.as_deref() == Some(dir.join("C.sesx").as_path())), "C is not there");
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(..) | Dialog::RecentUnopened { .. })) || h.app.extra.dialog_queue.iter().any(|d| matches!(d, Dialog::Message(..))), "C's failure is said");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(b.as_path()));
    h.app.dialog = None;
    let _ = std::fs::remove_dir_all(&dir);

    // a delay that changes keeps its sound: the frames go on from the new place, no gap
    let mut d = crate::session::Delay::default();
    d.reserve(16);
    let mut outs = vec![];
    for i in 1..=10 {
        outs.push(d.step(i as f32, 0.0, 5).0);
    }
    for i in 11..=14 {
        outs.push(d.step(i as f32, 0.0, 3).0);
    }
    assert_eq!(&outs[5..10], &[1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(&outs[10..], &[8.0, 9.0, 10.0, 11.0], "reads 3 back, nothing lost or zeroed");
    // a ring that has to grow keeps what it holds
    let mut g = crate::session::Delay::default();
    for i in 1..=4 {
        g.step(i as f32, 0.0, 3);
    }
    assert_eq!(g.step(5.0, 0.0, 40).0, 0.0);
    assert_eq!(g.step(6.0, 0.0, 3).0, 3.0, "after growing, 3 back is still 3");
    assert!(g.holds_sound(3));
    // a send switched off: its delay holds nothing (no burst when it comes back)
    let mut s = h.app.session.clone().unwrap();
    let bus = s.add_bus();
    let key = crate::session::Session::bus_name_for(s.tracks[bus].id);
    s.tracks[1].send = crate::session::TrackSend { on: false, target: key, level_db: 0.0, pre_fader: false };
    let files: Vec<(u64, std::sync::Arc<crate::audio::AudioData>)> = h.app.files.iter().map(|f| (f.id, f.data.clone())).collect();
    let mix = s.snapshot(&|id| files.iter().find(|f| f.0 == id).map(|f| f.1.clone()));
    assert!(mix.tracks[1].send.is_none());
    let mut cache = crate::session::ChainCache::default();
    cache.sync(&mix, s.rate as f32);
    cache.path_delays[1].0 = s.tracks[1].id;
    for _ in 0..50 {
        cache.path_delays[1].2.step(0.5, 0.5, 40);
    }
    assert!(cache.path_delays[1].2.holds_sound(40));
    let (mut out, mut tmp, mut pk) = (vec![], vec![], vec![]);
    crate::session::render_mix(&mix, &mut cache, s.rate as f32, 0.5, 256, &mut out, &mut tmp, &mut pk);
    assert!(!cache.path_delays[1].2.holds_sound(40), "the unused send delay was emptied");
}

/// Delay lines, sample by sample (the reviewer's list): a tail ending with a 1-frame and an
/// N-frame delay comes out whole; a delay that grows or shrinks while playing never plays
/// audio twice; a send switched off and on starts empty.
#[test]
fn delay_lines_are_sample_exact() {
    use crate::session::Delay;
    // a ramp 1..=8, then silence: with a delay of d, out[i] = in[i - d], every sample once
    for d in [1usize, 2, 7] {
        let mut dl = Delay::default();
        dl.reserve(16);
        let input: Vec<f32> = (1..=8).map(|v| v as f32).chain(std::iter::repeat_n(0.0, 12)).collect();
        let mut out = vec![];
        let mut pending_after_last = vec![];
        for (i, x) in input.iter().enumerate() {
            out.push(dl.step(*x, 0.0, d).0);
            if i >= 7 {
                pending_after_last.push(dl.holds_sound(d));
            }
        }
        for (i, y) in out.iter().enumerate() {
            let want = if i >= d { input[i - d] } else { 0.0 };
            assert_eq!(*y, want, "delay {d}, frame {i}: {out:?}");
        }
        // after the last sample went in, the line says it still holds sound exactly until the
        // last sample has come out (d more frames), so a tail is played to its very end
        let holding = pending_after_last.iter().filter(|h| **h).count();
        assert_eq!(holding, d, "delay {d}: holds sound for {d} frames after the last one: {pending_after_last:?}");
        assert!(!dl.holds_sound(d));
    }
    // a delay that grows while playing: silence for the extra frames, nothing played twice
    let mut dl = Delay::default();
    dl.reserve(64);
    let mut out = vec![];
    for i in 1..=10 {
        out.push(dl.step(i as f32, 0.0, 0).0);
    }
    for i in 11..=20 {
        out.push(dl.step(i as f32, 0.0, 4).0);
    }
    assert_eq!(&out[..10], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]);
    assert_eq!(&out[10..14], &[0.0, 0.0, 0.0, 0.0], "a growing delay leaves a gap, never a replay");
    assert_eq!(&out[14..], &[11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
    // from 4 to 7: three frames of silence, then on where it was
    let mut out = vec![];
    for i in 21..=30 {
        out.push(dl.step(i as f32, 0.0, 7).0);
    }
    assert_eq!(&out[..3], &[0.0, 0.0, 0.0], "{out:?}");
    assert_eq!(out[3], 17.0, "{out:?}");
    // a delay that shrinks skips ahead: never a sample twice
    let mut out = vec![];
    for i in 31..=36 {
        out.push(dl.step(i as f32, 0.0, 2).0);
    }
    let mut seen: Vec<f32> = out.iter().copied().filter(|v| *v != 0.0).collect();
    let n = seen.len();
    seen.dedup();
    assert_eq!(seen.len(), n, "no repeats: {out:?}");
    assert_eq!(*out.last().unwrap(), 34.0);

    // the whole mix: a track whose own output waits for a slow send bus (its effect delays the
    // send) sounds exactly as without the send, to its last sample
    let h = Harness::new(true, true);
    let mut s = h.app.session.clone().unwrap();
    for (i, t) in s.tracks.iter_mut().enumerate() {
        t.mute = i != 1;
    }
    let files: Vec<(u64, std::sync::Arc<crate::audio::AudioData>)> = h.app.files.iter().map(|f| (f.id, f.data.clone())).collect();
    let look = |id: u64| files.iter().find(|f| f.0 == id).map(|f| f.1.clone());
    let end = s.tracks[1].clips.iter().map(|c| c.end()).fold(0.0, f64::max);
    let plain = crate::session::mixdown(&s.snapshot(&look), s.rate, 0.0, end + 0.5);
    let b = s.add_bus();
    let key = crate::session::Session::bus_name_for(s.tracks[b].id);
    s.tracks[b].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::SpectralRepair { cutoff_hz: None, mode: 1, amount: 0.0, reduce_db: 0.0 })];
    // the bus itself is muted: only the track's own (held back) output is heard
    s.tracks[b].mute = true;
    s.tracks[1].send = crate::session::TrackSend { on: true, target: key, level_db: 0.0, pre_fader: false };
    let mix = s.snapshot(&look);
    let held = crate::session::mixdown(&mix, s.rate, 0.0, end + 0.5);
    assert_eq!(plain.frames(), held.frames());
    let worst = plain.ch[0].iter().zip(&held.ch[0]).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
    assert!(worst < 1e-6, "held back and on time, to the last sample (worst difference {worst})");
    // rendered in small blocks, as the sound card asks, the same
    let mut cache = crate::session::ChainCache::live_synced(&mix, s.rate as f32);
    let rate = s.rate as f32;
    let (mut out, mut tmp, mut pk) = (vec![], vec![], vec![]);
    let mut got: Vec<f32> = vec![];
    let blocks = ((end + 0.5) * s.rate as f64 / 97.0) as usize;
    let mut t0 = 0.0f64;
    cache.preroll(&mix, rate, 0.0, &mut tmp, &mut pk);
    for _ in 0..blocks {
        crate::session::render_mix(&mix, &mut cache, rate, t0, 97, &mut out, &mut tmp, &mut pk);
        got.extend_from_slice(&out[0]);
        t0 += 97.0 / rate as f64;
    }
    let worst = got.iter().zip(&plain.ch[0]).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
    assert!(worst < 1e-6, "97-frame blocks: the same sound (worst difference {worst})");
    let (own, _) = cache.leads(&mix);
    let d = crate::session::ChainCache::path_offsets(&mix, &own)[1].0;
    assert!(d > 100, "the track's output is held back: {d}");
    assert!(!cache.path_delays[1].1.holds_sound(d), "nothing left to come out at the next playback");
    // the send switched off and on again: its line starts empty
    let mut s_off = s.clone();
    s_off.tracks[1].send.on = false;
    let off = s_off.snapshot(&look);
    crate::session::render_mix(&off, &mut cache, rate, 0.5, 256, &mut out, &mut tmp, &mut pk);
    assert!(!cache.path_delays[1].2.holds_sound(100_000), "a send switched off holds nothing");
}

/// Sixth review: a session dropped (or picked from Open Recent, or any other way into
/// open_path) asks about unsaved work first and never cuts across a question; Ctrl+W during
/// Close Session closes that file once answered; the same session in other letter case counts
/// as open; .xml sessions in UTF-16 or with a long header are recognised and open.
#[test]
fn every_way_to_open_a_session_asks_first() {
    let dir = test_dir("ac-sixth");
    let mut h = Harness::new(true, true);
    h.frames(2);
    let a = dir.join("Song.acsession");
    h.app.session.as_mut().unwrap().path = Some(a.clone());
    h.app.save_session(false);
    {
        let s = h.app.session.as_mut().unwrap();
        s.path = None;
        s.name = "Work".into();
    }
    change_session(&mut h);
    h.app.screenshot = None;
    // a drop (or Open Recent): straight into open_path, which opens it beside the work
    h.app.open_path(&a);
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(a.as_path()), "opened");
    let work = h.app.extra.parked.iter().find(|p| p.session.name == "Work" && p.session.dirty).map(|p| p.session.uid).expect("the unsaved work stays open");
    assert!(h.app.switch_session(work));
    assert_eq!(h.app.session.as_ref().unwrap().name, "Work");
    // the rest is about one session: the one opened beside it goes
    h.app.extra.parked.clear();
    h.app.close_queue = None;
    h.app.dialog = None;
    // Ctrl+W during Close Session's question: that file closes once answered
    let fid = h.app.files[0].id;
    if let Some(f) = h.app.file_mut(fid) {
        f.saved_pos = None;
    }
    assert!(h.app.item_unsaved(CloseItem::File(fid)), "the file has unsaved changes"); {
        h.app.close_after = Some(crate::filecmds::CloseAfter::SessionAndMedia);
        h.app.close_queue = Some((vec![CloseItem::Session], false));
        h.app.request_close_file(fid);
        assert!(h.app.extra.close_also.contains(&fid));
        // Don't Save Any answers both
        h.frames(2);
        let r = find_all_named(&mut h, "Don't Save Any").into_iter().next().expect("Don't Save Any");
        h.click(r.center());
        h.frames(3);
        assert!(h.app.file(fid).is_none(), "the Ctrl+W file closed with the answer");
        assert!(h.app.extra.close_also.is_empty());
    }
    h.app.screenshot = Some(dir.join("shot.png"));
    // the same session in other letter case is the one already open
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.session.as_mut().unwrap().path = Some(a.clone());
    h.app.save_session(false);
    h.app.session.as_mut().unwrap().tracks[0].volume_db = -7.0;
    let upper = std::path::PathBuf::from(a.to_string_lossy().to_uppercase());
    if cfg!(windows) {
        assert!(crate::library::same_path(&a, &upper));
        h.app.open_paths_asking(vec![upper]);
        assert_eq!(h.app.session.as_ref().unwrap().tracks[0].volume_db, -7.0, "not reloaded over the edit");
        assert!(h.app.status.contains("already open"), "{}", h.app.status);
    }
    // .xml sessions: UTF-16 with a byte-order mark, and UTF-8 after a long header
    let sesx = dir.join("plain.sesx");
    let s = h.app.session.clone().unwrap();
    crate::sesx::export(&s, &[], &sesx).unwrap();
    let text = std::fs::read_to_string(&sesx).unwrap();
    let mut wide: Vec<u8> = vec![0xFF, 0xFE];
    for u in text.replacen("UTF-8", "UTF-16", 1).encode_utf16() {
        wide.extend_from_slice(&u.to_le_bytes());
    }
    let w16 = dir.join("wide.xml");
    std::fs::write(&w16, &wide).unwrap();
    assert!(crate::library::is_session_file(&w16), "UTF-16");
    let (r, _) = crate::sesx::import(&w16).expect("a UTF-16 session opens");
    assert_eq!(r.tracks.len(), s.tracks.len());
    let long = dir.join("long.xml");
    let header = format!("<?xml version=\"1.0\"?>\n<!--{}-->\n", "x".repeat(20_000));
    std::fs::write(&long, format!("{header}{}", text.split_once("?>").map(|(_, b)| b).unwrap_or(&text))).unwrap();
    assert!(crate::library::is_session_file(&long), "a long header");
    let markers = dir.join("m.xml");
    std::fs::write(&markers, "<?xml version=\"1.0\"?><markers/>").unwrap();
    assert!(!crate::library::is_session_file(&markers));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Seventh review: every entry point hands all its paths to open_paths_asking at once. A
/// session dropped with audio opens first (after the save question) and the audio goes into
/// it; several sessions follow "one at a time"; a refused open never switches the editor; a
/// Latin-1 session keeps its file names (other non-UTF-8 text is refused with the reason);
/// Ctrl+W on a session file during Close Session is no "File in use"; a drop on an undocked
/// window waits for the question too; a folder named like a session is a folder.
#[test]
fn every_entry_point_opens_through_one_door() {
    let dir = test_dir("ac-seventh");
    let mut h = Harness::new(true, true);
    h.frames(2);
    // the audio in the session's own format (no sample-rate question in between)
    let wav = dir.join("extra.wav");
    let (rate, bits) = h.app.session.as_ref().map(|s| (s.rate, s.bits)).unwrap();
    let d = crate::dsp::gen_tone(rate, 1, 0.3, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &d, bits, bits == 32).unwrap();
    let a = dir.join("New.acsession");
    h.app.session.as_mut().unwrap().path = Some(a.clone());
    h.app.save_session(false);
    let tracks_in_a = h.app.session.as_ref().unwrap().tracks.len();
    {
        let s = h.app.session.as_mut().unwrap();
        s.path = None;
        s.name = "Work".into();
    }
    change_session(&mut h);
    h.app.screenshot = None;
    // a drop of the session and an audio file: opened at once, nothing goes into "Work"
    let work_tracks = h.app.session.as_ref().unwrap().tracks.len();
    h.app.open_paths_asking(vec![wav.clone(), a.clone()]);
    assert!(
        h.app.extra.parked.iter().any(|p| p.session.name == "Work" && p.session.tracks.len() == work_tracks),
        "the old session gets nothing and stays open"
    );
    wait_for(&mut h, &|h| h.app.pending_placements.is_empty() && h.app.files.iter().all(|f| f.data.frames() > 0));
    h.frames(2);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.path.as_deref(), Some(a.as_path()), "the new session opened");
    assert_eq!(s.tracks.len(), tracks_in_a + 1, "with the dropped audio on a track of its own");
    let fid = h.app.files.iter().find(|f| f.path.as_deref() == Some(wav.as_path())).map(|f| f.id).expect("the audio");
    assert!(s.tracks.last().unwrap().clips.iter().any(|c| c.file_id == fid), "the clip is in the new session");
    assert_eq!(h.app.mode, Mode::Multitrack);
    // several sessions in one call: all open, the first is the one shown
    h.app.screenshot = Some(dir.join("shot.png"));
    let b = dir.join("B.acsession");
    std::fs::copy(&a, &b).unwrap();
    let c = dir.join("C.acsession");
    std::fs::copy(&a, &c).unwrap();
    h.app.open_paths_asking(vec![b.clone(), c.clone()]);
    assert!(h.app.extra.parked.iter().any(|p| p.session.path.as_deref() == Some(c.as_path())), "C is open too");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(b.as_path()));
    // the rest is about one session: the others go
    h.app.extra.parked.clear();
    h.app.dialog = None;
    // refused while busy: the editor stays where it is (Open Recent used to switch first)
    let (_keep, done) = std::sync::mpsc::channel();
    h.app.extra.video_export = Some(crate::extras::VideoExportJob { done, path: dir.join("v.mp4"), progress: Default::default(), cancel: Default::default(), started: Instant::now() });
    h.app.open_paths_asking(vec![wav.clone()]);
    assert_eq!(h.app.mode, Mode::Multitrack, "a refused open switches nothing");
    h.app.extra.video_export = None;
    h.app.dialog = None;
    // an upper-case .SESX is a session (it never switches to the Waveform Editor)
    assert!(crate::library::is_session_file(std::path::Path::new("SONG.SESX")));
    // a folder named like a session is a folder
    let folder = dir.join("Mix.sesx");
    let _ = std::fs::create_dir_all(&folder);
    assert!(!crate::library::is_session_file(&folder));
    // a drop on an undocked window waits for a question up
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    let before = h.app.files.len();
    h.app.drop_into_window(12345, vec![dir.join("x.wav")]);
    assert_eq!(h.app.files.len(), before, "nothing imported across the question");
    h.app.close_queue = None;
    h.app.dialog = None;
    // Ctrl+W on a file the session uses, during Close Session: no "File in use"
    h.app.screenshot = None;
    let used = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.file_id)).next();
    let used = used.expect("the session uses a file"); {
        if let Some(f) = h.app.file_mut(used) {
            f.saved_pos = None;
        }
        change_session(&mut h);
        h.app.close_with_prompt(crate::filecmds::CloseAfter::SessionAndMedia);
        h.app.request_close_file(used);
        h.frames(2);
        let r = find_all_named(&mut h, "Don't Save Any").into_iter().next().expect("Don't Save Any");
        h.click(r.center());
        h.frames(3);
        assert!(!matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "File in use"), "no false File in use");
        assert!(h.app.file(used).is_none(), "closed with the session");
    }
    h.app.screenshot = Some(dir.join("shot.png"));
    // Latin-1 sessions keep their names; other non-UTF-8 text is refused with the reason
    let latin = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>\n<sesx version=\"1.9\"><session sampleRate=\"48000\"><tracks></tracks></session><files><file absolutePath=\"C:/a/L\xe4rm.wav\" id=\"0\" relativePath=\"L\xe4rm.wav\"/></files></sesx>";
    let lp = dir.join("latin.sesx");
    std::fs::write(&lp, latin).unwrap();
    let (_, files) = crate::sesx::import(&lp).expect("a Latin-1 session opens");
    assert!(files[0].to_string_lossy().ends_with("Lärm.wav"), "{files:?}");
    let mut odd = latin.to_vec();
    let at = odd.windows(10).position(|w| w == b"ISO-8859-1").unwrap();
    odd.splice(at..at + 10, b"KOI8-R".iter().copied());
    std::fs::write(&lp, &odd).unwrap();
    // another declared encoding is refused with the reason (never garbled names)
    let e = crate::sesx::import(&lp).expect_err("an unread encoding is refused");
    assert!(e.contains("koi8-r") && e.contains("UTF-8"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Eighth review: a project folder (a session and its audio) adds only what the session does
/// not use yet; a file that fails to decode or is empty leaves no track and nothing waiting;
/// several Sample Rate Mismatch questions are asked in turn; clips still decoding never land in
/// the next session; a Ctrl+W close that was answered stays done after a later Cancel; a
/// session with a stray Latin-1 byte opens.
#[test]
fn project_folders_mismatches_and_answered_closes() {
    let dir = std::env::temp_dir().join(format!("ac-eighth-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let proj = dir.join("Project");
    std::fs::create_dir_all(&proj).unwrap();
    let mut h = Harness::new(false, true);
    h.frames(2);
    let tone = |p: &std::path::Path, rate: u32| {
        let d = crate::dsp::gen_tone(rate, 1, 0.3, 440.0, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_wav(p, &d, 16, false).unwrap();
    };
    // a session in a project folder using one file there; a second file sits beside it
    let used = proj.join("used.wav");
    tone(&used, 48000);
    let lf = crate::audio::load(&used).unwrap();
    let id = h.app.add_file("used.wav".into(), Some(used.clone()), lf.data, 16, false, "test");
    h.app.insert_into_multitrack(id);
    let sess = proj.join("Song.acsession");
    {
        let s = h.app.session.as_mut().unwrap();
        s.path = Some(sess.clone());
        s.rate = 48000;
        s.bits = 16;
    }
    h.app.save_session(false);
    let extra = proj.join("extra.wav");
    tone(&extra, 48000);
    // and two that fail: an empty one and one that is not audio
    std::fs::write(proj.join("broken.wav"), b"not a wave file at all").unwrap();
    crate::audio::save_wav(&proj.join("empty.wav"), &crate::audio::AudioData::new(48000, 1, 0), 16, false).unwrap();
    let mut h = Harness::new(false, false);
    h.frames(2);
    h.app.open_paths_asking(vec![proj.clone()]);
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    h.frames(3);
    if let Some(Dialog::Message(..)) = &h.app.dialog {
        h.app.dialog = None; // "Could not open broken.wav"
    }
    let s = h.app.session.as_ref().expect("the session opened");
    let uses = |p: &std::path::Path| {
        let fid = h.app.files.iter().find(|f| f.path.as_deref() == Some(p)).map(|f| f.id);
        s.tracks.iter().flat_map(|t| t.clips.iter()).filter(|c| Some(c.file_id) == fid).count()
    };
    assert_eq!(uses(&used), 1, "the session's own file is not added a second time");
    assert_eq!(uses(&extra), 1, "the other file comes in once");
    // (AudioCraft removes no track by itself, ISSUES #978)
    assert_eq!(s.tracks.iter().filter(|t| t.clips.is_empty() && !t.bus).count(), 1, "the unreadable file's track stays");
    assert!(h.app.pending_placements.is_empty(), "nothing waits forever (an empty file)");
    // several mismatched files: one question after the other
    let r1 = dir.join("r1.wav");
    let r2 = dir.join("r2.wav");
    tone(&r1, 22050);
    tone(&r2, 22050);
    let mut ids = vec![];
    for p in [&r1, &r2] {
        let lf = crate::audio::load(p).unwrap();
        ids.push(h.app.add_file(p.file_name().unwrap().to_string_lossy().to_string(), Some(p.to_path_buf()), lf.data, 16, false, "test"));
    }
    h.app.place_file(ids[0], crate::app::NEW_TRACK, 0.0);
    h.app.place_file(ids[1], crate::app::NEW_TRACK, 0.0);
    assert!(matches!(&h.app.dialog, Some(Dialog::RateMismatch { waiting, .. }) if waiting.file == ids[0]));
    assert_eq!(h.app.pending_placements.iter().map(|w| w.file).collect::<Vec<_>>(), ids, "the second waits");
    h.app.cancel_dialog();
    h.frames(1);
    assert!(matches!(&h.app.dialog, Some(Dialog::RateMismatch { waiting, .. }) if waiting.file == ids[1]), "then the second is asked");
    h.app.cancel_dialog();
    // clips still decoding for this session never land in the next one
    h.app.place_file(ids[0], 0, 0.0);
    assert_eq!(h.app.pending_placements.len(), 1, "(it waits for its question)");
    h.app.load_session(&sess);
    assert!(h.app.pending_placements.is_empty());
    // nor is one closed while the session put aside waits for it (ISSUES #971)
    h.app.close_file(ids[0]);
    assert!(h.app.file(ids[0]).is_some() && matches!(h.app.dialog.take(), Some(Dialog::Message(t, _)) if t == "File in use"));
    h.app.extra.parked.iter_mut().for_each(|p| p.waiting.clear());
    // a Ctrl+W close answered, then Cancel on a later question: the answered file stays closed
    h.app.screenshot = None;
    for id in &ids {
        if let Some(f) = h.app.file_mut(*id) {
            f.saved_pos = None;
        }
    }
    assert!(ids.iter().all(|id| h.app.item_unsaved(CloseItem::File(*id))), "both files have unsaved changes"); {
        h.app.close_after = Some(crate::filecmds::CloseAfter::Unused);
        h.app.close_queue = Some((vec![], false));
        h.app.request_close_file(ids[0]);
        h.app.close_queue.as_mut().unwrap().0.push(CloseItem::File(ids[1]));
        h.frames(2);
        let r = find_all_named(&mut h, "Don't Save").into_iter().next().expect("Don't Save");
        h.click(r.center());
        h.frames(2);
        assert!(h.app.file(ids[0]).is_none(), "answered: closed at once");
        h.frames_with(2, vec![key_down(egui::Key::Escape)]);
        assert!(h.app.file(ids[0]).is_none(), "a later Cancel does not bring it back");
        assert!(h.app.file(ids[1]).is_some(), "the cancelled one stays");
    }
    h.app.screenshot = Some(dir.join("shot.png"));
    // a session that says UTF-8 with one stray Latin-1 byte opens, the byte read as Latin-1
    let stray = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sesx version=\"1.9\"><session sampleRate=\"48000\"><tracks></tracks></session><files><file absolutePath=\"C:/a/Caf\xe9.wav\" id=\"0\" relativePath=\"Caf\xe9.wav\"/><file absolutePath=\"C:/a/N\xc3\xa9.wav\" id=\"1\" relativePath=\"N\xc3\xa9.wav\"/></files></sesx>";
    let sp = dir.join("stray.sesx");
    std::fs::write(&sp, stray).unwrap();
    let (_, files) = crate::sesx::import(&sp).expect("it opens");
    assert!(files[0].to_string_lossy().ends_with("Café.wav"), "{files:?}");
    assert!(files[1].to_string_lossy().ends_with("Né.wav"), "real UTF-8 stays UTF-8: {files:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The Sample Rate Mismatch question about file `file`, on its way onto the first track.
fn mismatch_question(h: &mut Harness, file: u64) -> Dialog {
    let s = h.app.session.as_mut().unwrap();
    let clip = s.id();
    s.tracks[0].coming.push(clip);
    let waiting = crate::app::Waiting { file, name: "a.wav".into(), clip, new_track: false, at: 0.0, own_session: false };
    h.app.pending_placements.push(waiting.clone());
    Dialog::RateMismatch { waiting, choice: 0 }
}

/// Ninth review: the work queued for a session goes only when that session is really replaced
/// or closed (a session that fails to open keeps it); a message waits behind a question on
/// screen; a Sample Rate Mismatch question waits for the Save Changes prompt; a file met twice
/// in one open is added once; a file the session uses, closed with Ctrl+W, stays open when the
/// session's question is cancelled (it is still in use).
#[test]
fn queued_work_follows_its_session() {
    let dir = test_dir("ac-ninth");
    let mut h = Harness::new(true, true);
    h.frames(2);
    let fid = h.app.files[0].id;
    // a corrupt session fails to open: the open session's queued work stays
    let bad = dir.join("bad.acsession");
    std::fs::write(&bad, b"{ not json").unwrap();
    h.app.session.as_mut().unwrap().rate = 22_050;
    h.app.place_file(fid, 0, 0.0);
    h.app.load_session(&bad);
    assert_eq!(h.app.pending_placements.len(), 1, "the failed open took nothing away");
    h.app.dialog = h.app.extra.dialog_queue.pop_front();
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t.contains("Could not open")));
    h.app.dialog = None;
    // closing the session takes its queued work (and a mismatch question on screen) with it
    h.app.dialog = Some(mismatch_question(&mut h, fid));
    h.app.finish_close_after(crate::filecmds::CloseAfter::SessionAndMedia);
    assert!(h.app.pending_placements.is_empty());
    assert!(!matches!(h.app.dialog, Some(Dialog::RateMismatch { .. })), "no stale question for a new session");
    // a message waits behind a question on screen, then shows
    let mut h = Harness::new(true, true);
    h.frames(2);
    let fid = h.app.files[0].id;
    h.app.dialog = Some(mismatch_question(&mut h, fid));
    h.app.message("Could not open file", "broken.wav");
    assert!(matches!(h.app.dialog, Some(Dialog::RateMismatch { .. })), "the question stays");
    h.app.dialog = None;
    h.frames(1);
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "Could not open file"), "then the message");
    h.app.dialog = None;
    // a mismatch question waits for the Save Changes prompt
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    let lf = {
        let p = dir.join("r.wav");
        let d = crate::dsp::gen_tone(22050, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_wav(&p, &d, 16, false).unwrap();
        (p.clone(), crate::audio::load(&p).unwrap())
    };
    let rid = h.app.add_file("r.wav".into(), Some(lf.0.clone()), lf.1.data, 16, false, "test");
    h.app.place_file(rid, crate::app::NEW_TRACK, 0.0);
    assert!(h.app.dialog.is_none(), "not over the Save Changes prompt");
    assert_eq!(h.app.pending_placements.len(), 1);
    h.app.close_queue = None;
    h.app.pending_placements.clear();
    // a file met twice in one open (a folder and a file from inside it) is added once
    let proj = dir.join("Proj");
    std::fs::create_dir_all(&proj).unwrap();
    let (rate, bits) = h.app.session.as_ref().map(|s| (s.rate, s.bits)).unwrap();
    let twice = proj.join("twice.wav");
    let d = crate::dsp::gen_tone(rate, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&twice, &d, bits, bits == 32).unwrap();
    let sess = dir.join("S.acsession");
    h.app.session.as_mut().unwrap().path = Some(sess.clone());
    h.app.save_session(false);
    h.app.open_paths_asking(vec![sess.clone(), proj.clone(), twice.clone()]);
    wait_for(&mut h, &|h| h.app.imports.is_empty() && h.app.pending_placements.is_empty());
    h.frames(2);
    let tid = h.app.files.iter().find(|f| f.path.as_deref() == Some(twice.as_path())).map(|f| f.id).expect("imported");
    let n = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.clips.iter()).filter(|c| c.file_id == tid).count();
    assert_eq!(n, 1, "added once");
    // Ctrl+W on a file the session uses, answered, then Cancel on the session: still in use
    h.app.screenshot = None;
    let used = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.file_id)).next().expect("a used file");
    if let Some(f) = h.app.file_mut(used) {
        f.saved_pos = None;
    }
    change_session(&mut h);
    assert!(h.app.item_unsaved(CloseItem::File(used)));
    assert!(h.app.item_unsaved(CloseItem::Session));
    h.app.close_after = Some(crate::filecmds::CloseAfter::SessionAndMedia);
    h.app.close_queue = Some((vec![], false));
    h.app.request_close_file(used);
    h.app.close_queue.as_mut().unwrap().0.push(CloseItem::Session);
    h.frames(2);
    let r = find_all_named(&mut h, "Don't Save").into_iter().next().expect("Don't Save");
    h.click(r.center());
    h.frames(2);
    h.frames_with(2, vec![key_down(egui::Key::Escape)]);
    assert!(h.app.session.is_some(), "Cancel keeps the session");
    assert!(h.app.file(used).is_some(), "its file stays open: the session still uses it");
    assert!(!matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "File in use"));
    h.app.screenshot = Some(dir.join("shot.png"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Tenth review: one check (screen_busy) for what is on screen. A message shows at once and the
/// Save Changes question steps aside (Enter dismisses the message, never presses Save); a
/// finished export waits behind a Sample Rate Mismatch question; a mismatch waits for Relink
/// Media; the same message is queued once; Insert into > New Multitrack Session asks first;
/// US-ASCII and `encoding = "..."` declarations open.
#[test]
fn one_check_for_what_is_on_screen() {
    let dir = test_dir("ac-tenth");
    let mut h = Harness::new(true, true);
    h.frames(2);
    change_session(&mut h);
    assert!(h.app.item_unsaved(CloseItem::Session));
    h.app.screenshot = None;
    // the question up, then a message: the message is what shows, the question waits
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    h.app.message("Could not save", "disk full");
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "Could not save"));
    let enter = key_down(egui::Key::Enter);
    h.frames_with(2, vec![enter.clone()]);
    assert!(h.app.close_queue.is_some(), "Enter never answered the question behind the message");
    assert!(h.app.item_unsaved(CloseItem::Session), "nothing was saved by that Enter");
    // the same message twice while another is up: queued once
    h.app.dialog = Some(Dialog::Message("A".into(), "x".into()));
    h.app.message("B", "y");
    h.app.message("B", "y");
    h.app.message("A", "x");
    assert_eq!(h.app.extra.dialog_queue.len(), 1, "one B, and the A on screen is not queued again");
    h.app.dialog = None;
    h.app.extra.dialog_queue.clear();
    h.app.close_queue = None;
    // a finished export never replaces a Sample Rate Mismatch question
    let fid = h.app.files[0].id;
    h.app.dialog = Some(mismatch_question(&mut h, fid));
    h.app.show_dialog(Dialog::VideoExported(dir.join("v.mp4")));
    assert!(matches!(h.app.dialog, Some(Dialog::RateMismatch { .. })));
    assert_eq!(h.app.extra.dialog_queue.len(), 1);
    h.app.dialog = None;
    h.frames(1);
    assert!(matches!(h.app.dialog, Some(Dialog::VideoExported(_))), "then the export says where it went");
    h.app.dialog = None;
    // a mismatch question waits for Relink Media
    let p = dir.join("r.wav");
    let d = crate::dsp::gen_tone(22050, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&p, &d, 16, false).unwrap();
    let lf = crate::audio::load(&p).unwrap();
    let rid = h.app.add_file("r.wav".into(), Some(p.clone()), lf.data, 16, false, "test");
    h.app.open_relink("");
    h.app.place_file(rid, crate::app::NEW_TRACK, 0.0);
    assert!(h.app.dialog.is_none() && h.app.pending_placements.len() == 1, "waits for Relink Media");
    h.app.relink = None;
    h.app.pending_placements.clear();
    // Insert into > New Multitrack Session: at once, the unsaved session stays open beside it
    h.app.current = Some(fid);
    let parked_before = h.app.extra.parked.len();
    h.app.insert_current_into_multitrack(true);
    assert_eq!(h.app.extra.parked.len(), parked_before + 1, "the unsaved session is put aside, not replaced");
    h.frames(2);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.name, "Untitled Session", "the new session");
    assert!(s.tracks.iter().any(|t| t.clips.iter().any(|c| c.file_id == fid)), "with the file in it");
    h.app.screenshot = Some(dir.join("shot.png"));
    // US-ASCII, and a space after `encoding =`, with a stray byte: opens
    for decl in ["encoding=\"US-ASCII\"", "encoding= \"UTF-8\"", "encoding = 'utf-8'"] {
        let text = format!("<?xml version=\"1.0\" {decl}?>\n<sesx version=\"1.9\"><session sampleRate=\"48000\"><tracks></tracks></session><files><file absolutePath=\"C:/a/L\u{0}rm.wav\" id=\"0\" relativePath=\"L\u{0}rm.wav\"/></files></sesx>");
        let bytes: Vec<u8> = text.bytes().map(|b| if b == 0 { 0xE4 } else { b }).collect();
        let f = dir.join("decl.sesx");
        std::fs::write(&f, &bytes).unwrap();
        let (_, files) = crate::sesx::import(&f).unwrap_or_else(|e| panic!("{decl}: {e}"));
        assert!(files[0].to_string_lossy().ends_with("Lärm.wav"), "{decl}: {files:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Eleventh review: a waiting insert whose file was closed does nothing (the session is kept);
/// Enter used by the Save Changes question never also dismisses the "Could not save" it opens;
/// a dialog the person opened does not hide the question; dialogs never jump the queue (the
/// video colour question included); an insert and an open waiting together never ask about
/// the new session; encoding declarations with any whitespace around the = are read.
#[test]
fn waiting_actions_check_their_targets_and_keys_are_used_once() {
    let dir = test_dir("ac-eleventh");
    let mut h = Harness::new(true, true);
    h.frames(2);
    let dirty = change_session;
    dirty(&mut h);
    h.app.screenshot = None;
    let name = h.app.session.as_ref().unwrap().name.clone();
    // 1. Insert into > New Multitrack Session: at once, beside the unsaved session (kept open)
    let fid = h.app.files[0].id;
    h.app.current = Some(fid);
    h.app.insert_current_into_multitrack(true);
    assert!(h.app.close_queue.is_none(), "nothing asked");
    assert!(h.app.extra.parked.iter().any(|p| p.session.name == name && p.session.dirty), "the unsaved session stays open");
    assert!(
        h.app.session.as_ref().unwrap().tracks.iter().any(|t| t.clips.iter().any(|c| c.file_id == fid)),
        "the file is in the new session"
    );
    // 2. Enter answers Save, the save fails: its message stays on screen
    let mut h = Harness::new(true, true);
    h.frames(2);
    dirty(&mut h);
    h.app.screenshot = None;
    let blocker = dir.join("a-file");
    std::fs::write(&blocker, b"x").unwrap();
    h.app.session.as_mut().unwrap().path = Some(blocker.join("cannot.acsession"));
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    h.frames(2);
    let enter = key_down(egui::Key::Enter);
    h.frames_with(1, vec![enter]);
    h.frames(1);
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t.contains("Could not save")), "the failure is shown: {:?}", h.app.dialog.is_some());
    h.app.dialog = None;
    h.app.close_queue = None;
    h.frames(1);
    // 3. a dialog the person opened does not hide the question (it gives way to it)
    h.app.dialog = Some(Dialog::Gain { db: 0.0 });
    assert!(!h.app.dialog_came_on_its_own());
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    h.frames(2);
    assert!(shows_text(&mut h, "before closing"), "the question is up over Gain");
    h.app.close_queue = None;
    h.app.dialog = None;
    // 5/6. never ahead of what waits: a colour question, a message, an export window
    h.app.dialog = Some(mismatch_question(&mut h, 1));
    h.app.show_dialog(Dialog::ColorSpace { path: dir.join("v.mp4"), why: "HDR".into() });
    assert!(matches!(h.app.dialog, Some(Dialog::RateMismatch { .. })), "the colour question waits");
    h.app.dialog = None;
    h.app.message("Later", "comes after the colour question");
    assert!(matches!(h.app.dialog, None | Some(Dialog::ColorSpace { .. })), "no jumping ahead");
    assert!(h.app.extra.dialog_queue.iter().any(|d| matches!(d, Dialog::Message(t, _) if t == "Later")));
    h.app.extra.dialog_queue.clear();
    h.app.dialog = None;
    h.app.screenshot = Some(dir.join("shot.png"));
    // 4. whitespace on both sides of the =
    for (head, want) in [
        ("<?xml version=\"1.0\" encoding  =\t'Shift_JIS'?>", "shift_jis"),
        ("<?xml version=\"1.0\" encoding\n=\n\"GBK\"?>", "gbk"),
        ("<?xml version=\"1.0\"?>", ""),
    ] {
        assert_eq!(crate::sesx::declared_encoding(&head.to_ascii_lowercase()), want, "{head:?}");
    }
    let sj = b"<?xml version=\"1.0\" encoding  =  \"Shift_JIS\"?>\n<sesx version=\"1.9\"><session sampleRate=\"48000\"><tracks></tracks></session><files><file absolutePath=\"C:/a/\x83\x65.wav\" id=\"0\"/></files></sesx>";
    let f = dir.join("sj.sesx");
    std::fs::write(&f, sj).unwrap();
    let e = crate::sesx::import(&f).expect_err("Shift_JIS is refused, never garbled");
    assert!(e.contains("shift_jis"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Twelfth review (the redesign): one thing on top at a time. The Save Changes question waits
/// behind any dialog AudioCraft raised (a file-exists or Sample Rate Mismatch question
/// included) and cancels a dialog the person had open when it starts; Ctrl+Enter used by the
/// question reaches nothing else; one action waits at a time, and a waiting open whose session
/// file is gone opens its files on their own and says so.
#[test]
fn one_thing_on_top_and_one_action_waiting() {
    let dir = test_dir("ac-twelfth");
    let mut h = Harness::new(true, true);
    h.frames(2);
    change_session(&mut h);
    h.app.screenshot = None;
    let fid = h.app.files[0].id;
    // a question AudioCraft raised stays on top; the Save Changes question waits, not drawn
    for d in [
        mismatch_question(&mut h, fid),
        Dialog::ConfirmReplace { id: fid, path: dir.join("x.wav") },
    ] {
        h.app.dialog = Some(d);
        h.app.close_queue = Some((vec![CloseItem::Session], false));
        h.frames(2);
        assert!(h.app.dialog.is_some(), "the raised question stays");
        assert!(!shows_text(&mut h, "before closing"), "the Save Changes question waits behind it");
        h.app.dialog = None;
        h.frames(2);
        assert!(shows_text(&mut h, "before closing"), "and comes once it is answered");
        h.app.close_queue = None;
        h.frames(1);
    }
    // a dialog the person opened gives way when the question starts (never acts later)
    h.app.dialog = Some(Dialog::Gain { db: 6.0 });
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    h.frames(2);
    assert!(h.app.dialog.is_none(), "Gain was cancelled");
    assert!(shows_text(&mut h, "before closing"));
    // Ctrl+Enter answers the question and reaches nothing after it
    let blocker = dir.join("a-file");
    std::fs::write(&blocker, b"x").unwrap();
    h.app.session.as_mut().unwrap().path = Some(blocker.join("cannot.acsession"));
    let ctrl_enter = logical_key(egui::Key::Enter, egui::Modifiers::CTRL, true);
    let enter = key_down(egui::Key::Enter);
    h.frames_with(1, vec![enter, ctrl_enter]);
    h.frames(1);
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t.contains("Could not save")), "the failure stays on screen");
    h.app.dialog = None;
    h.app.close_queue = None;
    h.frames(1);
    // one action waits: an open whose session file is gone opens its files on their own
    let wav = dir.join("comes-with.wav");
    let d = crate::dsp::gen_tone(48000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &d, 16, false).unwrap();
    let gone = dir.join("gone.acsession");
    h.app.session.as_mut().unwrap().path = None;
    h.app.open_session_with(&gone, vec![wav.clone()]);
    h.frames(2);
    assert!(h.app.files.iter().any(|f| f.path.as_deref() == Some(wav.as_path())), "its file opened on its own");
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, b)) if t == "Not opened" && b.contains("opened on their own")));
    assert!(h.app.close_queue.is_none(), "nothing left waiting");
    h.app.screenshot = Some(dir.join("shot.png"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Thirteenth review: one gate (question_up) keeps everything else still while the Save
/// Changes question is up or an action waits: commands, shortcuts and the menus are refused,
/// Preferences and the palette close when it starts, inserts (also into the existing session)
/// and assistants' edits are refused. A missing session's message counts what really opened.
#[test]
fn nothing_gets_past_the_question() {
    let dir = test_dir("ac-thirteenth");
    let mut h = Harness::new(true, true);
    h.frames(2);
    change_session(&mut h);
    h.app.screenshot = None;
    // Preferences and the palette open, then the question starts: both close
    h.app.open_prefs("General");
    h.app.palette = Some(String::new());
    assert!(h.app.prefs_edit.is_some());
    h.app.close_queue = Some((vec![CloseItem::Session], false));
    h.frames(2);
    assert!(h.app.prefs_edit.is_none() && h.app.palette.is_none(), "closed when the question starts");
    assert!(h.app.question_up());
    // commands, the palette, Preferences and shortcuts are refused meanwhile
    let ctx = h.ctx.clone();
    assert!(h.app.exec("process.gain", &ctx).is_err());
    h.app.run("cmd:window.command_palette", &ctx);
    assert!(h.app.palette.is_none() && h.app.dialog.is_none(), "nothing opened over the question");
    // inserts: into a new session and into the existing one
    let fid = h.app.files[0].id;
    let clips = |h: &Harness| h.app.session.as_ref().unwrap().tracks.iter().map(|t| t.clips.len()).sum::<usize>();
    let before = clips(&h);
    h.app.current = Some(fid);
    h.app.insert_current_into_multitrack(false);
    h.app.insert_into_multitrack(fid);
    assert_eq!(clips(&h), before, "nothing lands in the session the answer is about");
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "Not inserted"));
    h.app.dialog = None;
    // assistants may look, not edit
    let (err, _) = mcp_call(&mut h, 1, "set_track", serde_json::json!({"track": 0, "mute": true}));
    assert!(err, "an assistant's edit waits");
    // Cancel: everything is open again
    h.frames_with(2, vec![key_down(egui::Key::Escape)]);
    h.frames(1);
    assert!(!h.app.question_up());
    assert!(h.app.exec("window.command_palette", &ctx).is_ok());
    h.app.palette = None;
    // a missing session's message counts what really opened
    let real = dir.join("real.wav");
    let d = crate::dsp::gen_tone(48000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&real, &d, 16, false).unwrap();
    h.app.open_session_with(&dir.join("gone.acsession"), vec![real.clone(), dir.join("not-there.wav")]);
    h.frames(2);
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, b)) if t == "Not opened" && b.contains("1 of the 2")), "counted by what opened");
    assert_eq!(h.app.mode, crate::app::Mode::Waveform, "shown in the Waveform Editor");
    h.app.screenshot = Some(dir.join("shot.png"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Play with pre- and post-roll, and a punch-in, stop where the post-roll ends even when the
/// mix is refreshed meanwhile; a pre-rendered bus leaves the gauge alone.
#[test]
fn the_post_roll_end_holds_and_a_bus_never_keeps_the_gauge_busy() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.preroll_s = 0.5;
    h.app.prefs.postroll_s = 0.5;
    h.app.session.as_mut().unwrap().selection = Some((1.0, 1.5));
    h.app.play_with_roll();
    let end = h.app.engine.lock().end;
    assert!((end - 2.0).abs() < 1e-6, "selection end + post-roll: {end}");
    h.app.refresh_mix(true);
    let end = h.app.engine.lock().end;
    assert!((end - 2.0).abs() < 1e-6, "a refreshed mix keeps the post-roll's end: {end}");
    h.app.stop();
    // a plain Play lets the mix move the end again
    h.app.play();
    assert!(!h.app.engine.lock().hold_end);
    h.app.stop();
    // a bus with Pre-render on: no gauge (nothing of it is ever pre-rendered)
    let s = h.app.session.as_mut().unwrap();
    for t in s.tracks.iter_mut() {
        t.prerender = false;
    }
    let b = s.add_bus();
    s.tracks[b].prerender = true;
    assert!(h.app.prerender_gauge().is_none(), "a pre-rendered bus shows no busy gauge");
}

/// Several picked clips from different groups drag with all of their groups; a plain Save
/// writes the very file the session came from; the crossfade preferences mark pre-renders stale.
#[test]
fn groups_stay_whole_save_keeps_its_name_and_crossfade_prefs_restamp() {
    let mut h = Harness::new(true, true);
    h.frames(2);
    // a group (a, b); a and the lone clip c picked, c dragged: b must come too
    let ids: Vec<u64> = {
        let s = h.app.session.as_ref().unwrap();
        s.tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.id)).collect()
    };
    assert!(ids.len() >= 3, "the demo has clips: {ids:?}");
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    {
        let s = h.app.session.as_mut().unwrap();
        s.groups.insert(a, 1);
        s.groups.insert(b, 1);
        s.selected_clips = vec![a, c];
        let crew: Vec<u64> = s.drag_crew(c).into_iter().map(|x| x.0).collect();
        for id in [a, b, c] {
            assert!(crew.contains(&id), "{id} drags along: {crew:?}");
        }
    }
    // a plain Save keeps an unusual name exactly
    let dir = fresh_test_dir("ac-save-name");
    // (an upper-case extension: the old Save wrote "take.sesx", another file on Linux)
    let odd = dir.join("Take.SESX");
    let _ = std::fs::remove_file(&odd);
    h.app.session.as_mut().unwrap().path = Some(odd.clone());
    h.app.prefs.warn_sesx_compat = false;
    // a note left over from an earlier save that never finished is not this save's
    h.app.extra.save_note = Some(" (stale note)".into());
    h.app.save_session(false);
    assert!(!h.app.status.contains("stale"), "{}", h.app.status);
    assert!(odd.is_file(), "written where it came from");
    let names: Vec<String> = std::fs::read_dir(&dir)
        .map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    assert!(names.iter().any(|n| n == "Take.SESX"), "the very name, never another: {names:?}");
    assert!(!names.iter().any(|n| n == "Take.sesx"), "{names:?}");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(odd.as_path()));
    // an older .audiocraft session is not overwritten as something else: Save asks (no dialog
    // in tests, so nothing is written)
    let old = dir.join("song.audiocraft");
    h.app.session.as_mut().unwrap().path = Some(old.clone());
    h.app.save_session(false);
    assert!(!dir.join("song.sesx").exists() && !dir.join("song.acsession").exists());
    let _ = std::fs::remove_dir_all(&dir);
    // the crossfade and overlap preferences change the stamp pre-renders are checked against
    let mut p = crate::prefs::Prefs::default();
    crate::prefs::set_live(&p);
    let before = crate::prefs::mix_prefs_stamp();
    p.auto_crossfade = !p.auto_crossfade;
    crate::prefs::set_live(&p);
    assert_ne!(crate::prefs::mix_prefs_stamp(), before, "auto crossfade");
    p.auto_crossfade = !p.auto_crossfade;
    p.play_overlap = !p.play_overlap;
    crate::prefs::set_live(&p);
    assert_ne!(crate::prefs::mix_prefs_stamp(), before, "overlapped portions");
    crate::prefs::set_live(&crate::prefs::Prefs::default());
}

/// Generating a sound can be undone: from the Multitrack Editor (a new file, whose first
/// state is empty) and into an open file (inserted at the playhead); redo brings it back.
#[test]
fn generated_sound_can_be_undone() {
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
    let raw = h.raw();
    let out = h.pass_no_hook(raw);
    let mut at = std::collections::HashMap::new();
    // craft's form labels may draw the colon as its own glyph, so a label matches by its text
    // with or without the colon behind it
    let known = ["File Name", "Sample Rate", "Channels", "Bit Depth"];
    for (txt, r) in shape_texts(&out.shapes) {
        if ["Untitled 1", "Stereo"].contains(&txt.as_str()) || known.iter().any(|k| txt == *k || txt.strip_suffix(':') == Some(*k)) {
            at.entry(txt).or_insert(r);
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
    let texts = h.painted_texts();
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
    let esc = key_down(egui::Key::Escape);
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
    let esc = key_down(egui::Key::Escape);
    h.frames_with(2, vec![esc]);
    assert!(h.app.dialog.is_none(), "Esc cancels the New Audio File dialog");
    assert_eq!(h.app.files.len(), n, "cancel makes no file");
    // and Enter in the name field still accepts it
    h.frames_with(1, vec![logical_key(egui::Key::Escape, egui::Modifiers::NONE, false)]);
    h.app.dialog = Some(crate::app::Dialog::NewFile {
        name: "Untitled 2".into(),
        rate: 48000,
        channels: 2,
        bits: 32,
        make_default: false,
    });
    h.frames(20);
    let enter = key_down(egui::Key::Enter);
    h.frames_with(2, vec![enter]);
    assert!(h.app.dialog.is_none(), "Enter accepts the dialog");
    assert!(h.app.files.len() > n, "Enter made the new file");
}

/// The simple form dialogs moved to craft-ui paint their fields (craft containers run their
/// body twice a pass; a body that ran once left the dialogs blank) and Escape cancels them.
#[test]
fn craft_form_dialogs_show_their_fields_and_escape_cancels() {
    let cases: Vec<(Dialog, &str)> = vec![
        (Dialog::Gain { db: 3.0 }, "Applies to"),
        (Dialog::Fade { fade_in: false, curve: crate::dsp::FadeCurve::Linear }, "Logarithmic"),
        (Dialog::Normalize { db: -1.0 }, "Peak"),
        (Dialog::Convert { rate: 44100, channels: 2, bits: 16 }, "Bit Depth"),
        (Dialog::DeleteSilence { thr_db: -50.0, min_s: 0.5, keep_s: 0.2 }, "Keep of each pause"),
        (Dialog::RenameTrack { index: 0, name: "Drums".into(), id: None }, "Drums"),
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
        let raw = h.raw();
        let out = h.pass_no_hook(raw);
        let found = shape_texts(&out.shapes).iter().any(|(txt, _)| txt == want || txt.strip_suffix(':') == Some(want) || txt.starts_with(want));
        assert!(found, "the dialog painted {want:?}");
        let key = |pressed| logical_key(egui::Key::Escape, egui::Modifiers::NONE, pressed);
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
        let raw = h.raw();
        let out = h.pass_no_hook(raw);
        let found: Vec<String> = crate::tests_app::shape_texts(&out.shapes).into_iter().map(|t| t.0).collect();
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
        writes: vec![],
        fp: 0,
    });
    h.frames(4);
    assert!(h.app.sesx_pending.is_some(), "the popup waits for an answer");
    let key = |pressed| logical_key(egui::Key::Escape, egui::Modifiers::NONE, pressed);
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
        let raw = h.raw();
        let out = h.pass_no_hook(raw);
        let texts: Vec<String> = crate::tests_app::shape_texts(&out.shapes).into_iter().map(|t| t.0).collect();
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
pub(crate) fn find_all_named(h: &mut Harness, name: &str) -> Vec<Rect> {
    h.accesskit_nodes().iter().filter(|(_, n)| n.label() == Some(name)).filter_map(|(_, n)| n.bounds()).map(ak_rect).collect()
}

/// An accessibility node's bounds as a rectangle on screen.
pub(crate) fn ak_rect(b: egui::accesskit::Rect) -> Rect {
    Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32))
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
/// Every widget named `name` in the next frame (a panel's button and a menu's item can share it).
pub(crate) fn count_named(h: &mut Harness, name: &str) -> usize {
    h.accesskit_nodes().iter().filter(|(_, n)| n.label() == Some(name)).count()
}

pub(crate) fn find_named(h: &mut Harness, name: &str) -> Option<Rect> {
    h.accesskit_nodes().iter().find_map(|(_, n)| (n.label() == Some(name)).then(|| n.bounds().map(ak_rect)).flatten())
}

/// Where the control with this accessibility role and name is (a tab, not the menu title with
/// the same name; a slider, not its number box).
pub(crate) fn find_role(h: &mut Harness, role: egui::accesskit::Role, name: &str) -> Option<Rect> {
    h.accesskit_nodes().iter().find_map(|(_, n)| (n.role() == role && n.label() == Some(name)).then(|| n.bounds().map(ak_rect)).flatten())
}

/// The red-and-white warnings egui draws over the window in the next frame (`events` sent
/// with it): an ID used by two widgets ("Double use of ... ID", "First use of ... ID"), or a
/// frame laid out twice over and over ("request_discard"). Empty when there is none.
fn egui_warnings(h: &mut Harness, events: Vec<egui::Event>) -> Vec<String> {
    if let Some(c) = h.clock.as_mut() {
        *c += 1.0 / 60.0;
    }
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        events,
        time: h.clock,
        ..Default::default()
    };
    let out = h.pass(raw);
    let all: Vec<String> = shape_texts(&out.shapes).into_iter().map(|t| t.0).collect();
    let mut moved = 0;
    for c in &out.shapes {
        // "a widget's rect changed id between passes": a red frame over everything
        if c.clip_rect == Rect::EVERYTHING
            && let egui::Shape::Rect(r) = &c.shape
                && r.stroke.color == egui::Color32::RED && r.stroke.width >= 2.0 {
                    moved += 1;
                }
    }
    let mut found: Vec<String> = all
        .into_iter()
        .filter(|t| t.contains("use of") && t.contains(" ID ") || t.contains("request_discard"))
        .collect();
    if moved > 0 {
        found.push(format!("{moved} widget(s) changed id between passes"));
    }
    found
}

/// Whether the next frame shows a text containing `part` (a label or value read out to screen
/// readers).
fn shows_text(h: &mut Harness, part: &str) -> bool {
    h.accesskit_nodes().iter().any(|(_, n)| {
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
    let ev = |pressed| primary(p, pressed);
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
    h.frames_with(2, vec![key_down(egui::Key::Escape)]);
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
        assert_eq!(taken.iter().map(|t| &t.0).collect::<Vec<_>>(), ["trazor"]);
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
    let ev = |pos, pressed| primary(pos, pressed);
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
    let ev = |pos, pressed| primary(pos, pressed);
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
    let (cols, _) = group_of(&h, PanelId::Files).expect("Files docked");
    let n_before = cols.len();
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
    // the tab itself: the floating window and its title text have the name too (a tab is a
    // row's height, the title text less, the window far wider), and which comes first follows
    // the widget ids, which differ between Windows and Linux
    let tab = smallest_named(&mut h, "Markers", |r| r.height() >= 20.0 && r.width() < 300.0).expect("the floating Markers tab");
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
    h.frames_with(3, vec![key_down(egui::Key::Enter)]);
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
    run(release(c), &mut v, &mut pick, &mut hit);
    run(vec![], &mut v, &mut pick, &mut hit);
    assert!(v, "the check box flipped");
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
                        // egui's id-clash note says "ID" as a word ("Double use of ... ID"); a menu row
                        // named "MIDI" is no error mark
                        let id_word = s.split(|c: char| !c.is_alphanumeric()).any(|w| w == "ID");
                        if red || layer == "Debug" || id_word || s.contains("Double use") {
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
    let btn = |pos, pressed| primary(pos, pressed);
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
                        .filter(|(_, n)| n.label() == Some("Amount"))
                        .filter_map(|(_, n)| n.bounds())
                        .map(ak_rect)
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
        let btn = |p, pressed| primary(p, pressed);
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
    let dir = test_dir("audiocraft-windrop");
    let wav = dir.join("tone.wav");
    let d = crate::audio::AudioData { rate: 48000, ch: vec![vec![0.25; 4800]] };
    crate::audio::save_wav(&wav, &d, 16, false).expect("a test file");
    let id = h.app.ws.layout.undock(crate::workspace::PanelId::Files);
    let before = h.app.files.len();
    h.app.drop_into_window(id, vec![wav.clone()]);
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 5, |h| h.app.files.len() > before);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(h.app.files.len() > before, "the dropped file was imported");
}

/// The workspace bar has no app name.
#[test]
fn the_workspace_bar_has_no_app_name() {
    let mut h = Harness::new(true, false);
    h.frames(2);
    let raw = h.raw();
    let out = h.pass_no_hook(raw);
    let found = crate::tests_app::shape_texts(&out.shapes).iter().any(|t| t.0 == "AudioCraft");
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

/// The tests can read a frame with a character that was not on screen before (a figure of the status bar
/// did it now and then, and the test that read it failed).
#[test]
fn a_new_character_fails_no_reading_of_the_screen() {
    let mut h = Harness::new(true, false);
    h.frames(3);
    h.app.status = "\u{416}\u{3a9}".into();
    assert!(h.painted_texts().iter().any(|t| t.0.contains('\u{416}')));
}

/// ISSUES #1025: AltGr with Space or Enter does not press the button clicked last: a button takes either for
/// the bare key, whatever is held with it.
#[test]
fn issue1025_altgr_with_space_presses_no_button() {
    let key = |key: egui::Key, pressed: bool| egui::Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: Default::default() };
    for os in [egui::os::OperatingSystem::Windows, egui::os::OperatingSystem::Nix] {
        for k in [egui::Key::Space, egui::Key::Enter] {
            let mut h = Harness::new(true, false);
            h.ctx.set_os(os);
            h.frames(2);
            use egui::accesskit::{Action, ActionRequest, TreeId};
            let target_node = h.accesskit_nodes().iter().find(|(_, n)| n.label() == Some("Loop Playback")).expect("the Loop button").0;
            let before = h.ctx.memory(|m| m.focused());
            h.frames_with(2, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Focus, target_tree: TreeId::ROOT, target_node, data: None })]);
            assert_ne!(h.ctx.memory(|m| m.focused()), before, "the Loop button has the keys");
            let now = |h: &Harness| {
                let looping = h.app.engine.lock().looping;
                (looping, h.app.is_playing())
            };
            let was = now(&h);
            h.frames_with(1, vec![key(egui::Key::AltRight, true)]);
            // the press, a repeat of it and its release
            for events in [vec![key(k, true)], vec![key(k, true)], vec![key(k, false), key(egui::Key::AltRight, false)]] {
                h.frames_with(2, events);
                assert_eq!(now(&h), was, "{os:?}: AltGr+{k:?}");
            }
            if k == egui::Key::Space {
                h.frames_with(1, vec![key(k, true)]);
                h.frames_with(2, vec![key(k, false)]);
                assert_ne!(h.app.is_playing(), was.1, "Space alone plays again");
            }
        }
    }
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

/// Draw frames until `until` holds, for at most `WAIT_DEADLINE`; past it the test fails
/// with a clear message instead of going on as if it had happened (REVIEW item 170).
pub(crate) fn wait_for(h: &mut Harness, until: &dyn Fn(&Harness) -> bool) {
    if !frames_until(h, 5, until) {
        panic!("waited {WAIT_DEADLINE:?} and it never happened");
    }
}

/// Frames until the export job ends (looked at before each frame, 2 ms apart), up to the
/// shared deadline, not a fixed count: a loaded machine took longer (ISSUES #464).
fn export_ends(h: &mut Harness) {
    let wait_end = Instant::now() + WAIT_DEADLINE;
    while Instant::now() < wait_end {
        if h.app.extra.export_job.is_none() {
            break;
        }
        h.frames(1);
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Draw frames, each followed by a look at `until` (then a pause of `sleep_ms`), until it holds
/// or `WAIT_DEADLINE` passes: whether it held (the caller asserts what it needs).
pub(crate) fn frames_until(h: &mut Harness, sleep_ms: u64, until: impl Fn(&Harness) -> bool) -> bool {
    let wait_end = Instant::now() + WAIT_DEADLINE;
    while Instant::now() < wait_end {
        h.frames(1);
        if until(h) {
            return true;
        }
        if sleep_ms > 0 {
            std::thread::sleep(Duration::from_millis(sleep_ms));
        }
    }
    false
}

/// How long a test waits for a worker: generous, so a busy machine (a virus scan, a loaded CI
/// runner) slows a test down instead of failing it (REVIEW item 170).
pub(crate) const WAIT_DEADLINE: Duration = Duration::from_secs(60);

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
    let ev = |pos, pressed| primary(pos, pressed);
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
    // (up to the shared deadline, not a fixed count: a loaded machine took longer; ISSUES #464)
    frames_until(&mut h, 5, |h| h.app.preview_audio.is_some());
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
    let ev = |pos, pressed| primary(pos, pressed);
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
    let ev = |pos, pressed| primary(pos, pressed);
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

/// The spectral selection's gain knob sits in the first spectral lane, inside margins of 2 px
/// and 26 px. With the waveform/spectral border dragged low, a stereo file's lanes are shorter
/// than that, and the editor crashed (`clamp` with crossed bounds) once a selection was made.
#[test]
fn spectral_gain_knob_fits_a_short_lane() {
    let mut h = Harness::new(true, false).with_size(700.0, 420.0);
    h.app.spectral = true;
    h.app.drag_state.split_wave = 0.9;
    h.frames(2);
    let f = h.app.cur_mut().expect("the demo file");
    assert!(f.data.channels() > 1, "a stereo demo file: two spectral lanes");
    f.spec_sel = Some(crate::spectral::SpecShape::Rect { t0: 0.1, t1: 0.5, f0: 200.0, f1: 2000.0 });
    h.frames(3);
    assert!(h.app.cur().and_then(|f| f.spec_sel.as_ref()).is_some(), "the selection is still there");
}

/// Preferences > Control Surface shows the first 8 characters of the MCP access token. It cut
/// the text at byte 8, which panics inside a character: a token edited by hand in
/// preferences.json with an accented letter there crashed the page.
#[test]
fn mcp_token_preview_cuts_by_characters() {
    let mut h = Harness::new(false, false);
    h.app.prefs.mcp_enabled = true;
    h.app.prefs.mcp_port = 0;
    // 'é' takes bytes 7 and 8
    h.app.prefs.mcp_token = "abcdefg\u{e9}-hand-edited".into();
    h.app.open_prefs("Control Surface");
    h.frames(3);
    assert!(h.app.prefs_edit.is_some(), "Preferences is still open");
}

/// A clip whose source is not an open file was saved pointing at the session's first file, so
/// it played the wrong audio when the session was opened again. The save is refused with a
/// message naming the clip, and no session file is written.
#[test]
fn a_session_save_refuses_a_clip_without_its_source() {
    let dir = test_dir("ac-save-lost");
    let mut h = Harness::new(false, true);
    let mut ids = vec![];
    for name in ["first.wav", "second.wav"] {
        let id = h.tone_clip(name);
        ids.push(id);
    }
    // the second clip's source goes away behind the session's back
    h.app.files.retain(|f| f.id != ids[1]);
    let target = dir.join("s.acsession");
    h.app.session.as_mut().unwrap().path = Some(target.clone());
    h.app.save_session(false);
    assert!(!target.exists(), "no session that points the clip at the wrong file");
    match &h.app.dialog {
        Some(crate::app::Dialog::Message(title, body)) => {
            assert_eq!(title, "Could not save session");
            assert!(body.contains("second"), "the clip is named: {body}");
        }
        other => panic!("a message says why (a dialog: {})", other.is_some()),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// set_clip's stretch kept each fade within the whole new length, so the two fades could
/// overlap; like the fade setters, each is at most half the clip now.
#[test]
fn an_assistant_stretch_keeps_the_fades_apart() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.frames(2);
    let (ti, len) = first_clip(&h);
    let (err, text) = mcp_call(&mut h, 1, "set_clip", json!({"track": ti, "clip": 0, "fade_in": len, "fade_out": len}));
    assert!(!err, "{text}");
    let (err, text) = mcp_call(&mut h, 2, "set_clip", json!({"track": ti, "clip": 0, "stretch_percent": 50.0}));
    assert!(!err, "{text}");
    let c = &h.app.session.as_ref().unwrap().tracks[ti].clips[0];
    assert!(c.fade_in + c.fade_out <= c.len + 1e-9, "fades {} + {} within {}", c.fade_in, c.fade_out, c.len);
}

/// A session with a clip whose source is gone, never saved yet: the message comes before the
/// Save As dialog (the person learned the save could not happen only after choosing a path;
/// in tests the dialog answers Cancel, so without the early check nothing was said at all).
#[test]
fn a_session_that_cannot_be_saved_says_so_before_asking_where() {
    let mut h = Harness::new(false, true);
    let mut ids = vec![];
    for name in ["first.wav", "second.wav"] {
        let id = h.tone_clip(name);
        ids.push(id);
    }
    h.app.files.retain(|f| f.id != ids[1]);
    h.app.session.as_mut().unwrap().path = None;
    h.app.save_session(true);
    assert!(
        matches!(&h.app.dialog, Some(crate::app::Dialog::Message(t, _)) if t == "Could not save session"),
        "the message, without a Save As dialog first"
    );
}

/// A session save writes its changed sources only with the session file, and adopts them only
/// once that file was written. A .sesx save waiting on the compatibility question writes
/// nothing; one whose session file cannot be written takes its new WAVs away and leaves the
/// open file as it was.
#[test]
fn a_session_save_that_does_not_happen_leaves_its_sources_alone() {
    let dir = test_dir("ac-save-undo");
    let mut h = Harness::new(false, true);
    let id = h.tone_clip("take.wav");
    let saved_before = h.app.file(id).unwrap().saved_pos;
    let wav = dir.join("take.wav");
    // 1. a .sesx save waiting on the compatibility question (a shaped fade-in)
    {
        let s = h.app.session.as_mut().unwrap();
        let c = s.tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).next().expect("the clip");
        c.fade_in = 0.05;
        c.curves.fin_pts = vec![(0.5, 0.25)];
        s.path = Some(dir.join("s.sesx"));
    }
    h.app.prefs.warn_sesx_compat = true;
    let shot = h.app.screenshot.take();
    h.app.save_session(false);
    h.app.screenshot = shot;
    assert!(h.app.sesx_pending.is_some(), "the compatibility question waits");
    assert!(!wav.exists(), "no source written while the question waits");
    assert!(h.app.file(id).unwrap().path.is_none(), "the open file is not moved");
    h.app.sesx_pending = None; // Cancel
    assert!(!wav.exists());
    // 2. a session file that cannot be written: a folder already has its name
    let blocked = dir.join("s.acsession");
    let _ = std::fs::create_dir_all(&blocked);
    h.app.session.as_mut().unwrap().path = Some(blocked.clone());
    h.app.save_session(false);
    assert!(blocked.is_dir(), "the session was not written");
    assert!(!wav.exists(), "the new source WAV is taken away again");
    let f = h.app.file(id).unwrap();
    assert!(f.path.is_none() && f.saved_pos == saved_before, "the open file is as it was");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An assistant's set_clip stretches first and then fits the fades asked for, as the fade
/// drags allow (together no longer than the clip): a fade-in of three quarters of the clip
/// with a 200% stretch keeps its length in the clip twice as long.
#[test]
fn an_assistant_fade_and_stretch_keep_the_fade() {
    use serde_json::json;
    let mut h = mcp_harness();
    h.frames(2);
    let (ti, len) = first_clip(&h);
    let (err, text) = mcp_call(&mut h, 1, "set_clip", json!({"track": ti, "clip": 0, "fade_out": 0.0}));
    assert!(!err, "{text}");
    let want = 0.75 * len;
    let (err, text) = mcp_call(&mut h, 2, "set_clip", json!({"track": ti, "clip": 0, "fade_in": want, "stretch_percent": 200.0}));
    assert!(!err, "{text}");
    let c = &h.app.session.as_ref().unwrap().tracks[ti].clips[0];
    assert!((c.len - 2.0 * len).abs() < 1e-6, "stretched: {}", c.len);
    assert!((c.fade_in - want).abs() < 1e-9, "the fade asked for: {} (want {want})", c.fade_in);
}

/// A .sesx save waiting at the compatibility question writes what was planned: an edit made
/// meanwhile is not marked saved, and a source closed meanwhile fails the save (nothing is
/// written) instead of pointing the session at a WAV that was never written.
#[test]
fn a_waiting_sesx_save_writes_what_was_planned() {
    let dir = fresh_test_dir("ac-sesx-wait");
    // an edit while it waits
    let mut h = Harness::new(false, true);
    let id = sesx_question_waiting(&mut h, &dir, "take.wav");
    let edited = crate::dsp::gen_tone(8000, 1, 0.1, 880.0, crate::dsp::Wave::Sine, -12.0);
    h.app.file_mut(id).unwrap().push("Edit", edited);
    answer_sesx(&mut h);
    let f = h.app.file(id).unwrap();
    assert_eq!(f.path.as_deref(), Some(dir.join("take.wav").as_path()), "the source took its WAV");
    assert!(f.dirty(), "the edit made while the question waited is not in the save");
    let _ = std::fs::remove_file(dir.join("take.wav"));
    let _ = std::fs::remove_file(dir.join("A.sesx"));
    // a source closed while it waits
    let mut h = Harness::new(false, true);
    let id = sesx_question_waiting(&mut h, &dir, "take.wav");
    h.app.files.retain(|f| f.id != id);
    answer_sesx(&mut h);
    assert!(!dir.join("A.sesx").exists(), "no session that points at a WAV never written");
    assert!(!dir.join("take.wav").exists());
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(..))), "a message says why");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A session save that fails leaves a source's own WAV as it was (it was overwritten first,
/// and never put back), and leaves no staging file behind.
#[test]
fn a_failed_session_save_keeps_the_sources_own_wav() {
    let (dir, own, mut h, id) = edited_take("ac-save-own", "take.wav");
    let before = std::fs::read(&own).unwrap();
    let blocked = dir.join("s.acsession");
    let _ = std::fs::create_dir_all(&blocked);
    h.app.session.as_mut().unwrap().path = Some(blocked.clone());
    h.app.save_session(false);
    assert!(blocked.is_dir(), "the session was not written");
    assert_eq!(std::fs::read(&own).unwrap(), before, "the source's own WAV is as it was");
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(left.len(), 2, "no staging file is left: {left:?}");
    assert!(h.app.file(id).unwrap().dirty(), "the edit is still unsaved");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Save All waits while a save's question or message is on screen, then carries on with the
/// next file (several questions replaced each other, and those files were left unsaved).
#[test]
fn save_all_waits_for_each_question() {
    let dir = test_dir("ac-save-all");
    let mut h = Harness::new(false, false);
    let mut ids = vec![];
    for name in ["one.wav", "two.wav"] {
        let p = dir.join(name);
        let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_any(&p, &d, 16, false, false).unwrap();
        let id = h.app.add_file(name.into(), Some(p), d.clone(), 16, false, "test");
        h.app.file_mut(id).unwrap().push("Edit", d);
        ids.push(id);
    }
    // a question is up for the first file's save: the second waits
    h.app.message("File Already Exists", "Replace it?");
    h.app.extra.save_all = Some(crate::filecmds::SaveAllRun {
        queue: vec![ids[1]].into(),
        total: 2,
        saved: 0,
        waiting: Some(Some(ids[0])),
    });
    h.app.continue_save_all();
    assert!(h.app.file(ids[1]).unwrap().dirty(), "nothing more is saved while the question is up");
    assert!(h.app.extra.save_all.is_some());
    // answered (the first file was not replaced): Save All carries on
    h.app.dialog = None;
    h.app.continue_save_all();
    assert!(h.app.extra.save_all.is_none(), "Save All finished");
    assert!(!h.app.file(ids[1]).unwrap().dirty(), "the next file was saved");
    assert_eq!(h.app.status, "Saved 1 of 2 files; 1 not saved");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The paths drawn in one frame with `events` (the trim brackets are 4-point lines).
fn frame_paths(h: &mut Harness, events: Vec<egui::Event>) -> Vec<(Vec<Pos2>, egui::Color32, f32)> {
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
        events,
        ..Default::default()
    };
    let out = h.pass(raw);
    out.shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Path(p) => match &p.stroke.color {
                egui::epaint::ColorMode::Solid(col) => Some((p.points.clone(), *col, p.stroke.width)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Over a clip's trimmable edge a bracket encloses the clip: "[" on its left edge (arms
/// pointing into the clip, to the right), "]" on its right edge; a clip starting at zero
/// shows it right where the lanes begin.
#[test]
fn a_trimmable_clip_edge_shows_a_bracket() {
    let mut h = Harness::new(true, true);
    {
        let s = h.app.session.as_mut().unwrap();
        s.view = (0.0, 10.0);
        let t = s.tracks.iter_mut().find(|t| !t.clips.is_empty()).expect("a clip");
        t.clips[0].start = 0.0;
    }
    h.frames(3);
    let (lanes, rows, _) = h.app.multi_drag.geom.clone().expect("layout");
    let ti = h.app.session.as_ref().unwrap().tracks.iter().position(|t| !t.clips.is_empty()).unwrap();
    // just under the clip's title bar, clear of its fade handle and its icons
    let y = rows[ti].top() + 18.0;
    let accent = crate::theme::accent();
    let brackets = |paths: &[(Vec<Pos2>, egui::Color32, f32)]| -> Vec<Vec<Pos2>> {
        paths.iter().filter(|(p, c, w)| p.len() == 4 && *c == accent && (*w - 2.5).abs() < 0.01).map(|(p, _, _)| p.clone()).collect()
    };
    let at = lanes.left() + 3.0;
    frame_paths(&mut h, vec![egui::Event::PointerMoved(Pos2::new(at, y))]);
    let b = brackets(&frame_paths(&mut h, vec![egui::Event::PointerMoved(Pos2::new(at, y))]));
    assert_eq!(b.len(), 1, "one bracket on the clip's left edge");
    let p = &b[0];
    assert!(p[0].x > p[1].x && p[3].x > p[2].x, "a '[': its arms point into the clip: {p:?}");
    assert!((p[1].x - lanes.left()).abs() < 3.0, "on the edge at the lanes' start");
    // its right edge (the clip is 9 s long in a 10 s view): "]"
    let end_x = lanes.left() + lanes.width() * 0.9;
    let near_end = Pos2::new(end_x - 3.0, y);
    frame_paths(&mut h, vec![egui::Event::PointerMoved(near_end)]);
    let b = brackets(&frame_paths(&mut h, vec![egui::Event::PointerMoved(near_end)]));
    assert_eq!(b.len(), 1, "one bracket on the clip's right edge");
    let p = &b[0];
    assert!(p[0].x < p[1].x && p[3].x < p[2].x, "a ']': its arms point into the clip: {p:?}");
    // away from the edges, no bracket
    let mid = Pos2::new(lanes.left() + 60.0, y);
    frame_paths(&mut h, vec![egui::Event::PointerMoved(mid)]);
    assert!(brackets(&frame_paths(&mut h, vec![egui::Event::PointerMoved(mid)])).is_empty());
}

/// A session with a shaped fade (so a .sesx save asks the compatibility question), its source
/// "take" not yet on disk, and the question waiting. Returns the source's id.
/// A one-clip session (source `name`, a fade with a curve) saved as `dir/A.sesx`, its
/// compatibility question waiting; the source's file id.
fn sesx_question_waiting(h: &mut Harness, dir: &std::path::Path, name: &str) -> u64 {
    let id = h.tone_clip(name);
    let s = h.app.session.as_mut().unwrap();
    let c = s.tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).next().expect("the clip");
    c.fade_in = 0.05;
    c.curves.fin_pts = vec![(0.5, 0.25)];
    s.path = Some(dir.join("A.sesx"));
    h.app.prefs.warn_sesx_compat = true;
    let shot = h.app.screenshot.take();
    h.app.save_session(false);
    h.app.screenshot = shot;
    assert!(h.app.sesx_pending.is_some(), "the question waits");
    id
}

fn answer_sesx(h: &mut Harness) {
    let p = h.app.sesx_pending.take().expect("waiting");
    h.app.finish_sesx_save(&p.path, &p.copy, &p.files, &p.writes, p.fp);
}

/// The .sesx question does not hold the app: a session opened (or made) while it waits must
/// not take the first session's file. The question goes, and nothing is written.
#[test]
fn a_waiting_sesx_save_never_applies_to_another_session() {
    let dir = fresh_test_dir("ac-sesx-other");
    let mut h = Harness::new(false, true);
    sesx_question_waiting(&mut h, &dir, "take.wav");
    // session B replaces A while the question is up
    h.app.session = Some(crate::session::Session::new("B", 48000, 2));
    h.frames(2);
    assert!(h.app.sesx_pending.is_none(), "the question went with its session");
    assert!(!dir.join("A.sesx").exists(), "nothing was written");
    assert!(h.app.session.as_ref().unwrap().path.is_none(), "B did not take A's path");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An edit made while the question waits is not in the file: the session still asks to be
/// saved afterwards. The source written to a new WAV shows its new name in its tab.
#[test]
fn an_edit_while_the_sesx_question_waits_stays_unsaved() {
    let dir = test_dir("ac-sesx-edit");
    let mut h = Harness::new(false, true);
    let id = sesx_question_waiting(&mut h, &dir, "song.mp3");
    {
        let s = h.app.session.as_mut().unwrap();
        let c = s.tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).next().unwrap();
        c.start += 1.0;
        s.touch();
    }
    answer_sesx(&mut h);
    assert!(dir.join("A.sesx").exists(), "the session was written");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.path.as_deref(), Some(dir.join("A.sesx").as_path()));
    assert!(s.unsaved(), "the move made while the question waited still asks to be saved");
    let f = h.app.file(id).unwrap();
    assert_eq!(f.name, "song.wav", "the tab names the file it now is");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file that appears at a source's new name while the question waits is not written over:
/// the save stops with a message, and nothing is written.
#[test]
fn a_file_that_appears_while_the_question_waits_is_kept() {
    let dir = fresh_test_dir("ac-sesx-appear");
    let mut h = Harness::new(false, true);
    sesx_question_waiting(&mut h, &dir, "take.wav");
    std::fs::write(dir.join("take.wav"), b"someone else's").unwrap();
    answer_sesx(&mut h);
    assert_eq!(std::fs::read(dir.join("take.wav")).unwrap(), b"someone else's");
    assert!(!dir.join("A.sesx").exists(), "the session was not written");
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(..))), "a message says why");
    assert!(h.app.session.as_ref().unwrap().unsaved(), "nothing counts as saved");
    let _ = std::fs::remove_dir_all(&dir);
}

/// ISSUES #867: a test folder starts empty the first time a run asks for it: files an earlier
/// run with the same process id left there are gone.
#[test]
fn issue867_a_test_folder_starts_empty_in_each_run() {
    let d = test_path("ac-867-planted");
    let _ = std::fs::create_dir_all(&d);
    std::fs::write(d.join("s.acsession"), b"an earlier run's").unwrap();
    let d = test_dir("ac-867-planted");
    assert!(!d.join("s.acsession").exists(), "the earlier run's file is gone");
    std::fs::write(d.join("mine.txt"), b"this run's").unwrap();
    assert!(test_dir("ac-867-planted").join("mine.txt").exists(), "this run's files stay for the rest of it");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #338: a save test's folder starts empty: a session file left there by an earlier run
/// with the same process id doesn't pass for the save's own.
#[test]
fn issue338_a_save_tests_folder_starts_empty() {
    let left = test_dir("ac-338-stale").join("s.acsession");
    std::fs::write(&left, b"an earlier run's").unwrap();
    let (dir, own, _h, _) = edited_take("ac-338-stale", "take.wav");
    assert!(!left.exists() && own.exists(), "only the take is there");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A source that cannot be put in place fails the whole save: the session is not marked saved
/// (Save All counts it as not saved) and the source's own WAV is as it was.
#[cfg(windows)]
#[test]
fn a_source_that_cannot_be_put_in_place_fails_the_save() {
    use std::os::windows::fs::OpenOptionsExt as _;
    let (dir, own, mut h, id) = edited_take("ac-save-locked", "take.wav");
    let before = std::fs::read(&own).unwrap();
    // the old WAV cannot be moved aside: another program holds it, sharing nothing, longer
    // than the rename's retries wait
    let hold = std::fs::OpenOptions::new().read(true).share_mode(0).open(&own).unwrap();
    h.app.session.as_mut().unwrap().path = Some(dir.join("s.acsession"));
    h.app.save_session(false);
    drop(hold);
    // what happened, for a failure that shows only now and then (ISSUES.md #338)
    let seen: Vec<String> = std::fs::read_dir(&dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    let said = match &h.app.dialog {
        Some(crate::app::Dialog::Message(t, b)) => format!("{t}: {b}"),
        _ => String::new(),
    };
    assert!(!dir.join("s.acsession").exists(), "the session was not written; files {seen:?}, status {:?}, message {said:?}", h.app.status);
    assert!(h.app.session.as_ref().unwrap().unsaved(), "the session is not marked saved");
    assert_eq!(std::fs::read(&own).unwrap(), before, "the source's WAV is as it was");
    assert!(h.app.file(id).unwrap().dirty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// "Save as AudioCraft Session…" asks before writing over an .acsession already there, and
/// the session keeps its path until a save really happens.
#[test]
fn save_as_audiocraft_session_asks_before_replacing() {
    let dir = test_dir("ac-sesx-native");
    let existing = dir.join("A.acsession");
    std::fs::write(&existing, b"keep me").unwrap();
    let mut h = Harness::new(false, true);
    sesx_question_waiting(&mut h, &dir, "take.wav");
    h.frames(2);
    let r = find_all_named(&mut h, "Save as AudioCraft Session\u{2026}").into_iter().next().expect("the button");
    h.click(r.center());
    h.frames(2);
    assert!(
        matches!(&h.app.dialog, Some(crate::app::Dialog::ConfirmReplaceSession { .. })),
        "it asks first"
    );
    assert_eq!(std::fs::read(&existing).unwrap(), b"keep me");
    assert_eq!(h.app.session.as_ref().unwrap().path.as_deref(), Some(dir.join("A.sesx").as_path()), "the path is not changed yet");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A .sesx save names the session after its file. The name is part of the content check, so a
/// save to a name other than the session's (Save As, an Audition file whose inner name
/// differs) left the session looking edited for good.
#[test]
fn a_sesx_save_under_another_name_leaves_the_session_saved() {
    let dir = test_dir("ac-sesx-name");
    let mut h = Harness::new(false, true);
    sesx_question_waiting(&mut h, &dir, "take.wav");
    assert_ne!(h.app.session.as_ref().unwrap().name, "A", "the session is named otherwise");
    answer_sesx(&mut h);
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.name, "A");
    assert!(!s.unsaved(), "saved, with its new name");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A replaced source that can't be put back from its backup is named in the error, with
/// where its audio is, instead of being left unsaid under the backup's name.
#[test]
fn a_rollback_that_cannot_restore_says_where_the_audio_is() {
    let dir = test_dir("ac-rollback");
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let w = crate::app::SourceWrite {
        id: 1,
        path: dir.join("song.wav"),
        token: crate::app::next_save_token(),
        own: Some(dir.join("song.wav")),
        data: std::sync::Arc::new(d),
        bits: 16,
        float: false,
        bwf: false,
        meta: Default::default(),
    };
    std::fs::write(w.backup(), b"the original audio").unwrap();
    // the original's name is taken by a folder holding a file: the backup can't go back
    let _ = std::fs::create_dir_all(&w.path);
    std::fs::write(w.path.join("x"), b"x").unwrap();
    let lost = crate::app::App::roll_back(&[&w], &[w.backup()]);
    assert_eq!(lost.len(), 1, "the failure is reported");
    assert!(lost[0].contains(&w.backup().display().to_string()), "with where the audio is: {}", lost[0]);
    assert_eq!(std::fs::read(w.backup()).unwrap(), b"the original audio");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A source whose file is "Song.WAV" replaces itself on a session save ("Song.wav" is the
/// same file on Windows), instead of leaving another "Song (2).wav" every save.
#[cfg(windows)]
#[test]
fn a_source_replaces_itself_whatever_its_names_case() {
    let (dir, own, mut h, id) = edited_take("ac-save-case", "Song.WAV");
    h.app.session.as_mut().unwrap().path = Some(dir.join("s.acsession"));
    h.app.save_session(false);
    assert!(dir.join("s.acsession").exists(), "saved");
    assert!(!dir.join("Song (2).wav").exists(), "no second copy");
    let f = h.app.file(id).unwrap();
    assert!(crate::library::same_path(f.path.as_ref().unwrap(), &own), "the source is its own file");
    assert!(!f.dirty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed save leaves the original audio in its backup, and the error says so. The next
/// save must never take that file for its own backup: backups carry each save's number, so a
/// later save (succeeding or failing) leaves it alone.
#[test]
fn a_later_save_leaves_an_earlier_saves_backup_alone() {
    let (dir, _own, mut h, _id) = edited_take("ac-save-backup", "take.wav");
    // what an earlier failed save left: the original audio under a backup name of this run
    let earlier = dir.join(format!("take.replaced-{}.wav", std::process::id()));
    std::fs::write(&earlier, b"the original audio").unwrap();
    let earlier_token = dir.join(format!("take.replaced-{}-1.wav", std::process::id()));
    std::fs::write(&earlier_token, b"the original audio").unwrap();
    h.app.session.as_mut().unwrap().path = Some(dir.join("s.acsession"));
    h.app.save_session(false);
    assert!(dir.join("s.acsession").exists(), "this save succeeded");
    assert_eq!(std::fs::read(&earlier).unwrap(), b"the original audio", "the earlier backup is kept");
    assert_eq!(std::fs::read(&earlier_token).unwrap(), b"the original audio");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Open Recent lists a session once, however its path is written.
#[cfg(windows)]
#[test]
fn open_recent_lists_a_session_once() {
    let dir = test_dir("ac-recent-dupe");
    let a = dir.join("Song.sesx");
    std::fs::write(&a, b"<sesx/>").unwrap();
    let b = std::path::PathBuf::from(a.to_string_lossy().to_lowercase().replace('\\', "/"));
    let mut h = Harness::new(false, false);
    // (tests keep their settings, the recent list too, in a temporary folder)
    let shot = h.app.screenshot.take();
    h.app.recent = vec![];
    h.app.add_recent(&a);
    h.app.add_recent(&b);
    h.app.screenshot = shot;
    assert_eq!(h.app.recent, vec![b.clone()], "one entry, the latest spelling");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A rollback puts back only the backups its own save made: a file of the same kind left by an
/// earlier save (or an earlier run, which may have had the same process id) is never moved
/// over the original.
#[test]
fn a_rollback_never_moves_another_saves_backup() {
    let dir = test_dir("ac-rollback-own");
    let d = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let w = crate::app::SourceWrite {
        id: 1,
        path: dir.join("song.wav"),
        token: crate::app::next_save_token(),
        own: None,
        data: std::sync::Arc::new(d),
        bits: 16,
        float: false,
        bwf: false,
        meta: Default::default(),
    };
    // what this save placed, and a file at its backup's name it did not make
    std::fs::write(&w.path, b"new").unwrap();
    std::fs::write(w.backup(), b"someone else's").unwrap();
    let lost = crate::app::App::roll_back(&[&w], &[]);
    assert!(lost.is_empty());
    assert!(!w.path.exists(), "the new file is taken away");
    assert_eq!(std::fs::read(w.backup()).unwrap(), b"someone else's", "the other file is left alone");
    // save marks are unique: two in a row differ
    assert_ne!(crate::app::next_save_token(), crate::app::next_save_token());
    let _ = std::fs::remove_dir_all(&dir);
}

/// One path comparison everywhere, as text: letter case and slashes don't matter on Windows,
/// and the disk is never touched (a path on an offline share answers at once).
#[test]
fn paths_compare_as_text_without_the_disk() {
    use crate::library::same_path;
    use std::path::Path;
    if cfg!(windows) {
        assert!(same_path(Path::new("F:\\Music\\Song.sesx"), Path::new("f:/music/song.sesx")));
        assert!(same_path(Path::new("\\\\offline-server\\share\\Mix.sesx"), Path::new("//OFFLINE-SERVER/share/mix.sesx")));
    }
    assert!(same_path(Path::new("a/./b.wav"), Path::new("a/b.wav")));
    assert!(!same_path(Path::new("a/b.wav"), Path::new("a/c.wav")));
}

/// A deleted .xml is no session: opening it with a session given beside it must not take it
/// for one (it failed, and left the real session unopened). One there but locked still counts.
#[test]
fn a_missing_xml_is_not_a_session() {
    let gone = std::env::temp_dir().join(format!("ac-gone-{}.xml", std::process::id()));
    let _ = std::fs::remove_file(&gone);
    assert_eq!(crate::library::xml_is_session(&gone), Some(false));
    assert!(!crate::library::is_session_file(&gone));
}

/// A list from an older version keeps one entry per session.
#[test]
fn recent_json_keeps_one_entry_per_session() {
    let dir = test_dir("ac-recent-dupes");
    let mut h = Harness::new(false, false);
    let shot = h.app.screenshot.take();
    // recent.json with two spellings of one session (tests keep it in a temporary folder)
    let a = dir.join("Song.sesx");
    let b = std::path::PathBuf::from(a.to_string_lossy().to_uppercase());
    h.app.recent = vec![a.clone(), b.clone()];
    h.app.save_recent();
    let loaded = crate::app::load_recent();
    h.app.screenshot = shot;
    // rule P1 folds letter case where the file system ignores it (Windows and macOS); on Linux
    // the two spellings are two files and both stay (ISSUES.md #173: this checked only Windows)
    if cfg!(any(windows, target_os = "macos")) {
        assert_eq!(loaded, vec![a.clone()], "one entry per session");
    } else {
        assert_eq!(loaded, vec![a.clone(), b.clone()], "two files on a case-sensitive system");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The path comparison resolves ".." and reads a verbatim prefix as the plain one, so a source
/// is never loaded twice under two spellings of one path.
#[test]
fn paths_compare_after_dots_and_verbatim_prefixes() {
    use crate::library::same_path;
    use std::path::Path;
    assert!(same_path(Path::new("a/b/../rain.wav"), Path::new("a/rain.wav")));
    assert!(!same_path(Path::new("a/b/../rain.wav"), Path::new("b/rain.wav")));
    if cfg!(windows) {
        assert!(same_path(Path::new(r"F:\a\b\..\rain.wav"), Path::new(r"F:\a\rain.wav")));
        assert!(same_path(Path::new(r"\\?\C:\x\Song.wav"), Path::new(r"c:\x\song.wav")));
        assert!(same_path(Path::new(r"\\?\UNC\srv\share\f.wav"), Path::new(r"\\srv\share\f.wav")));
        assert!(same_path(Path::new(r"C:\..\x.wav"), Path::new(r"C:\x.wav")), "nothing above the root");
    }
}

/// Overwriting decides by the disk when the spellings differ: two spellings of one file are
/// one file, and an unrelated file is never taken for the one being saved.
#[test]
fn overwriting_asks_the_disk_when_spellings_differ() {
    use crate::library::same_file as same_file_on_disk;
    let dir = test_dir("ac-same-disk");
    let kick = dir.join("kick.wav");
    std::fs::write(&kick, b"x").unwrap();
    assert!(same_file_on_disk(&kick, &kick));
    assert!(same_file_on_disk(&kick, &dir.join(".").join("kick.wav")));
    assert!(!same_file_on_disk(&kick, &dir.join("snare.wav")), "another (missing) file");
    if cfg!(windows) {
        // the volume ignores case: the same file
        assert!(same_file_on_disk(&kick, &dir.join("KICK.WAV")));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A session that can't be opened stays in Open Recent (it may be on a drive unplugged for
/// now), and its message offers Remove from List. Opening an entry does not look at the disk
/// first; the load says what went wrong.
#[test]
fn a_recent_session_that_fails_to_open_stays_and_offers_removal() {
    let gone = std::env::temp_dir().join(format!("ac-gone-{}.sesx", std::process::id()));
    let _ = std::fs::remove_file(&gone);
    let mut h = Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![gone.clone()];
    h.app.open_recent(gone.clone());
    h.app.screenshot = shot;
    assert_eq!(h.app.recent, vec![gone.clone()], "kept");
    assert!(
        matches!(&h.app.dialog, Some(crate::app::Dialog::RecentUnopened { .. })),
        "the load says so, with Remove from List"
    );
}

/// Opening another session keeps the one being edited open, with its media (several sessions
/// are open at once); closing a session and its media closes only the files no other open
/// session uses, and never one the person opened themselves.
#[test]
fn a_waiting_session_keeps_its_media_until_it_closes() {
    let base = std::env::temp_dir().join(format!("ac-swap-media-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let wav = |name: &str| {
        let p = base.join(name);
        let d = crate::dsp::gen_tone(8000, 1, 0.25, 440.0, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_wav(&p, &d, 16, false).unwrap();
        p
    };
    let (a, shared, edited, b, c) = (wav("a.wav"), wav("shared.wav"), wav("edited.wav"), wav("b.wav"), wav("c.wav"));
    let add = |h: &mut Harness, p: &std::path::Path| {
        let lf = crate::audio::load(p).unwrap();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        h.app.add_file(name, Some(p.to_path_buf()), lf.data, 16, false, "test")
    };
    // session B (b.wav and shared.wav), saved
    let mut hb = Harness::new(false, false);
    for p in [&b, &shared] {
        let id = add(&mut hb, p);
        hb.app.insert_into_multitrack(id);
    }
    let sess_b = base.join("B.acsession");
    hb.app.session.as_mut().unwrap().path = Some(sess_b.clone());
    hb.app.save_session(false);
    // session A (a.wav, shared.wav, edited.wav), saved, then opened: its files come in with it
    let mut ha = Harness::new(false, false);
    for p in [&a, &shared, &edited] {
        let id = add(&mut ha, p);
        ha.app.insert_into_multitrack(id);
    }
    let sess_a = base.join("A.acsession");
    ha.app.session.as_mut().unwrap().path = Some(sess_a.clone());
    ha.app.save_session(false);
    let mut h = Harness::new(false, false);
    // a file the person opened themselves stays whatever session comes and goes (REVIEW 259)
    let mine = add(&mut h, &c);
    h.app.load_session(&sess_a);
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    // edited.wav has unsaved edits
    if let Some(f) = h.app.files.iter_mut().find(|f| f.name == "edited.wav") {
        f.saved_pos = None;
    }
    let names = |h: &Harness| {
        let mut v: Vec<String> = h.app.files.iter().map(|f| f.name.clone()).collect();
        v.sort();
        v
    };
    h.app.load_session(&sess_b);
    wait_for(&mut h, &|h| h.app.imports.is_empty());
    assert_eq!(
        names(&h),
        vec!["a.wav", "b.wav", "c.wav", "edited.wav", "shared.wav"],
        "A waits, open, with its media; B's come in"
    );
    assert_eq!(h.app.extra.parked.len(), 1, "A is still open");
    // A becomes the session edited again and closes with its media: a.wav goes; shared.wav
    // stays (B uses it), and so does c.wav (the person opened it)
    let a_uid = h.app.extra.parked[0].session.uid;
    assert!(h.app.switch_session(a_uid));
    if let Some(f) = h.app.files.iter_mut().find(|f| f.name == "edited.wav") {
        f.saved_pos = Some(f.hist_pos);
    }
    h.app.finish_close_after(crate::filecmds::CloseAfter::SessionAndMedia);
    assert_eq!(h.app.session.as_ref().and_then(|s| s.path.clone()).as_deref(), Some(sess_b.as_path()), "B comes forward");
    let left = names(&h);
    assert!(!left.contains(&"a.wav".to_string()), "A's own file closed: {left:?}");
    assert!(left.contains(&"shared.wav".to_string()) && left.contains(&"b.wav".to_string()), "B's files stay: {left:?}");
    assert!(left.contains(&"c.wav".to_string()), "the person's own file stays: {left:?}");
    h.app.close_file(mine);
    let _ = std::fs::remove_dir_all(&base);
}

/// REVIEW items 31, 204, 205: what each command needs is decided by the command, never by a
/// word in its id; recording and workspace files are edits; launching programs is never allowed.
#[test]
fn mcp_command_levels_follow_what_commands_do() {
    use crate::mcp::command_level;
    assert_eq!(command_level("transport.record"), Some(2));
    assert_eq!(command_level("window.workspace_save"), Some(2));
    assert_eq!(command_level("clip.trim_selection"), Some(2));
    assert_eq!(command_level("multitrack.bounce_selection"), Some(2));
    assert_eq!(command_level("clip.edit_original"), None);
    assert_eq!(command_level("edit.preferences"), None);
    assert_eq!(command_level("edit.select_all"), Some(1));
    assert_eq!(command_level("transport.play"), Some(1));
    assert_eq!(command_level("marker.next"), Some(1));
}

/// REVIEW item 30: a batch's every change is shown in the Allow window.
#[test]
fn mcp_a_batch_shows_every_change() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = true;
    let call = |id: u64, name: &str, args: serde_json::Value| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}});
    let batch = json!([call(1, "add_marker", json!({"time": 1.0})), call(2, "set_track", json!({"track": 1, "mute": true}))]);
    let what = h.app.mcp_waits_for_person(&batch).expect("it asks");
    assert!(what.starts_with("2 changes"), "{what}");
}

/// REVIEW item 81: an assistant edit that changes nothing leaves the person's last step alone.
#[test]
fn mcp_a_no_op_edit_keeps_the_persons_step() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 3;
    h.app.session.as_mut().unwrap().tracks[0].mute = true;
    h.app.session_push("Mute");
    let (len, label) = (h.app.session_hist.len(), h.app.session_hist[h.app.session_hist_pos].0.clone());
    let (err, text) = mcp_call(&mut h, 1, "set_track", json!({"track": 0, "mute": true}));
    assert!(!err, "{text}");
    assert_eq!(h.app.session_hist.len(), len);
    assert_eq!(h.app.session_hist[h.app.session_hist_pos].0, label, "still the person's step");
}

/// REVIEW items 82, 84, 201: set_routing changes nothing when one argument is wrong; deleting a
/// track above the person's selection keeps the selection on its track; set_effect answers the
/// value it stored.
#[test]
fn mcp_tools_leave_no_half_changes_and_answer_what_they_stored() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 3;
    let (err, _) = mcp_call(&mut h, 1, "add_bus", json!({"name": "Bus A"}));
    assert!(!err);
    let before = h.app.session.as_ref().unwrap().tracks[1].io.output.clone();
    let (err, _) = mcp_call(&mut h, 2, "set_routing", json!({"track": 1, "output": "Bus A", "send_to": "NoSuchBus"}));
    assert!(err, "refused");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[1].io.output, before, "the output is unchanged");
    // the person's selected track keeps its identity
    let s = h.app.session.as_mut().unwrap();
    s.selected_track = 2;
    let picked = s.tracks[2].id;
    let (err, text) = mcp_call(&mut h, 3, "remove_track", json!({"track": 0}));
    assert!(!err, "{text}");
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks[s.selected_track].id, picked);
    // the answer is the stored value, after the effect's own limits
    h.app.session.as_mut().unwrap().tracks[0].rack =
        vec![crate::dsp::EffectSlot::new(effect_named("Chorus"))];
    let (err, text) = mcp_call(&mut h, 4, "set_effect", json!({"track": 0, "slot": 0, "param": "depth_ms", "value": 50}));
    assert!(!err, "{text}");
    assert!(!text.contains("50"), "{text}");
}

/// REVIEW item 203: a curve handle never bends a played volume lane past the fader's range.
#[test]
fn played_automation_stays_in_its_range() {
    use crate::curves::Handles;
    let env = vec![(0.0, 15.0), (10.0, 15.0)];
    let hs = vec![Handles { on: true, broken: true, out_dt: 3.0, out_dv: 444.0, ..Default::default() }, Handles::default()];
    let baked = crate::curves::bake_within(&env, &hs, 0.01, -96.0, crate::session::TRACK_DB_MAX);
    assert!(baked.iter().all(|k| k.1 <= crate::session::TRACK_DB_MAX), "{:?}", baked.iter().map(|k| k.1).fold(f32::MIN, f32::max));
}

/// REVIEW items 206, 207, 208, 211, 212: an assistant never replaces a window the person is
/// filling in, never leaves the rack window on a moved slot, loses "Allow all" when the level
/// changes, keeps the person's selection, and may use only the arguments a tool declares.
#[test]
fn mcp_leaves_the_persons_windows_and_choices_alone() {
    use crate::rack::RackTarget;
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.app.prefs.mcp_level = 3;
    // 206
    h.app.dialog = Some(crate::app::Dialog::Message("Wait".into(), "the person reads this".into()));
    let (err, _) = mcp_call(&mut h, 1, "run_command", json!({"id": "view.zoom_full"}));
    assert!(err, "refused while a window waits");
    assert!(matches!(&h.app.dialog, Some(crate::app::Dialog::Message(t, _)) if t == "Wait"));
    h.app.dialog = None;
    // 207
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![
        crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 1.0 }),
        crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 2.0 }),
    ];
    h.app.rack_window = Some((RackTarget::Track(0), 1));
    let (err, text) = mcp_call(&mut h, 2, "remove_effect", json!({"track": 0, "slot": 0}));
    assert!(!err, "{text}");
    assert_eq!(h.app.rack_window, None, "the window no longer edits another slot");
    // 211
    let s = h.app.session.as_mut().unwrap();
    s.selected_track = 1;
    s.selected_clip = None;
    let file = h.app.files[0].name.clone();
    let (_err, _text) = mcp_call(&mut h, 3, "add_clip", json!({"file": file, "track": 0, "start": 30.0}));
    assert_eq!(h.app.session.as_ref().unwrap().selected_track, 1, "the person's track stays selected");
    // 212
    let (err, text) = mcp_call(&mut h, 4, "set_track", json!({"track": 0, "mute": true, "aaa": "padding"}));
    assert!(err && text.contains("aaa"), "{text}");
    // 208
    let ctx = h.ctx.clone();
    h.app.mcp_service(&ctx);
    h.app.mcp.allow_all = true;
    h.app.prefs.mcp_level = 2;
    h.app.mcp_service(&ctx);
    assert!(!h.app.mcp.allow_all, "a new level ends Allow all");
}

/// REVIEW item 236: Bounce renders in the background (the command returns at once), and the new
/// track with its clip appears when the render is done.
#[test]
fn bounce_runs_in_the_background_and_places_its_clip() {
    let mut h = Harness::new(true, true);
    let ctx = h.ctx.clone();
    let tracks = h.app.session.as_ref().unwrap().tracks.len();
    h.app.session.as_mut().unwrap().selected_track = 0;
    h.app.exec("multitrack.bounce_track", &ctx).expect("it starts");
    assert!(h.app.extra.export_job.is_some(), "a render job runs");
    assert_eq!(h.app.session.as_ref().unwrap().tracks.len(), tracks, "nothing placed yet");
    wait_for(&mut h, &|h| h.app.extra.export_job.is_none());
    let s = h.app.session.as_ref().unwrap();
    assert_eq!(s.tracks.len(), tracks + 1, "a new track");
    assert_eq!(s.tracks[tracks].clips.len(), 1, "with the bounce on it");
}

/// REVIEW item 32: a mix far longer than memory is refused before anything is allocated.
#[test]
fn a_mix_that_cannot_fit_is_refused() {
    assert!(crate::session::mix_room(48000, 0.0, 1e9).is_err());
    assert!(crate::session::mix_room(48000, 0.0, f64::INFINITY).is_err());
    assert!(crate::session::mix_room(48000, 0.0, 10.0).is_ok());
}

/// REVIEW item 100: a track routed to a bus bounces with its sound, and the Master's gain is
/// not baked in (the new track plays through the Master again).
#[test]
fn bounce_takes_the_track_alone_not_the_master() {
    let peak_of_bounce = |master_db: f32| -> f32 {
        let mut h = Harness::new(true, true);
        let ctx = h.ctx.clone();
        let s = h.app.session.as_mut().unwrap();
        let b = s.add_bus();
        let key = crate::session::Session::bus_name_for(s.tracks[b].id);
        s.tracks[0].io.output = key;
        s.master_db = master_db;
        s.selected_track = 0;
        let tracks = s.tracks.len();
        h.app.exec("multitrack.bounce_track", &ctx).expect("it starts");
        wait_for(&mut h, &|h| h.app.extra.export_job.is_none());
        let s = h.app.session.as_ref().unwrap();
        let fid = s.tracks[tracks].clips[0].file_id;
        let d = &h.app.file(fid).unwrap().data;
        d.ch.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()))
    };
    let flat = peak_of_bounce(0.0);
    assert!(flat > 0.01, "the bus-routed track is heard: {flat}");
    let loud = peak_of_bounce(6.0);
    assert!((loud - flat).abs() < 1e-4, "the Master's +6 dB is not in the bounce: {flat} vs {loud}");
}

/// A waiting assistant change, as the service queues it (`what` described as it would run now).
fn queue_change(h: &mut Harness, msg: &serde_json::Value) -> std::sync::mpsc::Receiver<Option<serde_json::Value>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let (what, compared) = h.app.asked_now(msg).expect("the person is asked");
    h.app.mcp.pending.push_back(crate::mcp::McpPending {
        msg: msg.clone(),
        reply: tx,
        at: Instant::now(),
        what,
        compared,
        no: 0,
        allowed: false,
        arrived: Instant::now(),
        shown: Some(Instant::now() - Duration::from_secs(5)),
    });
    rx
}

fn tool_msg(name: &str, args: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": name, "arguments": args}})
}

/// ISSUES.md #386-#389: what runs on Allow is what was shown. A clip index that came to mean
/// another clip, a selection changed under a waiting command, or a change its assistant gave up
/// on (told 504) is refused; every argument is in the text shown.
#[test]
fn allow_runs_only_what_was_shown() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = true;
    h.app.mcp.allow_all = false;
    let ctx = h.ctx.clone();
    let answer = |rx: &std::sync::mpsc::Receiver<Option<serde_json::Value>>| rx.try_recv().ok().flatten().map(|v| v.to_string()).unwrap_or_default();
    // #386: remove clip 1 of track 1; a clip comes in before it while the person is asked
    let msg = tool_msg("remove_clip", json!({"track": 1, "clip": 1}));
    let rx = queue_change(&mut h, &msg);
    let before = h.app.session.as_ref().unwrap().tracks[1].clips.clone();
    {
        let s = h.app.session.as_mut().unwrap();
        let mut c = s.tracks[1].clips[0].clone();
        c.id = 9_999;
        s.tracks[1].clips.insert(0, c);
    }
    h.app.mcp_decide(1, &ctx);
    assert!(answer(&rx).contains("changed"), "refused");
    let now = &h.app.session.as_ref().unwrap().tracks[1].clips;
    assert_eq!(now.len(), before.len() + 1, "no clip removed");
    // #388: every argument is in the text, however long one is
    let what = h.app.mcp_waits_for_person(&tool_msg("set_clip", json!({"track": 1, "clip": 0, "name": "x".repeat(64), "stretch_percent": 1000}))).unwrap();
    assert!(what.contains("stretch_percent = 1000") && what.contains(&"x".repeat(64)), "{what}");
    // #387: a command waits; the selection changes (as an assistant's set_selection would)
    if let Some(s) = h.app.session.as_mut() {
        s.selection = Some((1.0, 1.2));
    }
    h.app.mode = crate::app::Mode::Multitrack;
    let cmd = tool_msg("run_command", json!({"id": "edit.delete"}));
    let shown = h.app.mcp_waits_for_person(&cmd).expect("a delete is asked about");
    assert!(shown.contains("1.000-1.200"), "the selection it acts on is shown: {shown}");
    let rx = queue_change(&mut h, &cmd);
    h.app.session.as_mut().unwrap().selection = Some((0.0, 600.0));
    h.app.mcp_decide(1, &ctx);
    assert!(answer(&rx).contains("changed"), "a command over another selection is refused");
    // #389: a change whose assistant was told 504 (it came in 80 s ago) never runs on Allow
    let tracks = h.app.session.as_ref().unwrap().tracks.len();
    let add = tool_msg("add_track", json!({}));
    let rx = queue_change(&mut h, &add);
    if let Some(p) = h.app.mcp.pending.back_mut() {
        p.arrived = Instant::now() - Duration::from_secs(80);
    }
    h.app.mcp_decide(1, &ctx);
    assert!(answer(&rx).contains("stopped waiting"), "refused");
    assert_eq!(h.app.session.as_ref().unwrap().tracks.len(), tracks, "nothing added");
}

/// ISSUES.md #497: the Allow buttons wake a moment after the window appears: a click meant for
/// what was under it allows nothing.
#[test]
fn the_allow_buttons_wait_a_moment() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = true;
    // the settings taken in first (a change of them answers what waits)
    h.frames(1);
    let (tx, _rx) = std::sync::mpsc::channel();
    let msg = tool_msg("set_track", json!({"track": 1, "mute": true}));
    let pending = |shown| crate::mcp::McpPending { msg: msg.clone(), reply: tx.clone(), at: Instant::now(), what: "change track 1".into(), compared: String::new(), no: 0, allowed: false, arrived: Instant::now(), shown };
    // where Allow is (the window always sits in the middle): from one already awake
    h.app.mcp.pending.push_back(pending(Some(Instant::now() - Duration::from_secs(5))));
    h.frames(3);
    // (the "Allow all" button: the plain Allow is a dialog button whose name the test can't see)
    let r = find_named(&mut h, "Allow all until AudioCraft closes").expect("the Allow all button");
    h.app.mcp.pending.clear();
    h.frames(1);
    // a window just come up: a click on Allow does nothing
    h.app.mcp.pending.push_back(pending(None));
    h.frames(1);
    h.click(r.center());
    assert_eq!(h.app.mcp.pending.len(), 1, "a click the moment it appears allows nothing");
    // (as if it came up longer ago than the arming takes: the arming reads only that)
    if let Some(p) = h.app.mcp.pending.front_mut() {
        p.shown = p.shown.map(|t| t - crate::mcp::ALLOW_ARMS - Duration::from_millis(100));
    }
    h.frames(1);
    h.click(r.center());
    h.frames(1);
    assert!(h.app.mcp.pending.is_empty(), "allowed once awake");
    h.app.mcp.allow_all = false;
}

/// ISSUES.md #498: while a dialog waits for the person, assistants may only look: edits and
/// moving the selection or the playhead are refused.
#[test]
fn assistants_only_look_while_a_dialog_waits() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = false;
    h.app.dialog = Some(crate::app::Dialog::Gain { db: 0.0 });
    for (name, args) in [
        ("set_track", json!({"track": 1, "mute": true})),
        ("set_playhead", json!({"seconds": 3.0})),
        ("set_selection", json!({"start": 0.0, "end": 600.0})),
        ("remove_track", json!({"track": 1})),
    ] {
        let (err, text) = mcp_call(&mut h, 3, name, args);
        assert!(err && text.contains("waiting for the person"), "{name}: {text}");
    }
    let (err, _) = mcp_call(&mut h, 4, "list_tracks", json!({}));
    assert!(!err, "looking is fine");
    h.app.dialog = None;
}

/// ISSUES.md #492: a batch that moves the selection and then deletes shows both steps in the
/// Allow text, in the order they run (the move decides what the delete takes).
#[test]
fn a_batchs_navigation_is_shown_with_its_change() {
    use serde_json::json;
    let mut h = Harness::new(true, true);
    h.frames(2);
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = true;
    h.app.mcp.allow_all = false;
    let call = |id: u64, name: &str, args: serde_json::Value| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}});
    let batch = json!([call(1, "set_selection", json!({"start": 0.0, "end": 600.0})), call(2, "run_command", json!({"id": "edit.delete"}))]);
    let what = h.app.mcp_waits_for_person(&batch).expect("asked");
    let sel = what.find("set_selection").expect("the selection step is shown");
    let del = what.find("Delete").expect("the delete is shown");
    assert!(sel < del, "in the order they run: {what}");
    assert!(what.contains("600"), "with where it moves the selection: {what}");
    // navigation alone asks nothing
    let only = json!([call(3, "set_selection", json!({"start": 0.0, "end": 1.0}))]);
    assert!(h.app.mcp_waits_for_person(&only).is_none());
}

/// ISSUES #628: the Stretch preview's pieces belong to the sound they were made from: a new
/// selection renders the new range, and an edit lets the pieces go.
#[test]
fn issue628_the_stretch_preview_follows_a_new_selection_and_an_edit() {
    let mut h = stretch_harness(9.0, 1.0, 0.5);
    if let Some(f) = h.app.cur_mut() {
        f.selection = Some((1.0, 2.0));
    }
    h.app.play();
    let sel = |h: &Harness, a: f64| h.app.extra.stretch_parts.iter().any(|p| p.piece == -1 && (p.start - a).abs() < 0.01);
    wait_for(&mut h, &|h| sel(h, 1.0));
    if let Some(f) = h.app.cur_mut() {
        f.selection = Some((4.0, 6.0));
    }
    wait_for(&mut h, &|h| sel(h, 4.0));
    assert!(!sel(&h, 1.0), "the old selection's sound is let go");
    // an edit changes the file's audio: what was made from the old audio is let go
    let before = h.app.extra.stretch_gen;
    if let Some(f) = h.app.cur_mut() {
        let d = (*f.data).clone();
        f.push("Invert", d);
    }
    h.frames(1);
    assert!(h.app.extra.stretch_gen > before, "new pieces are made from the edited audio");
    h.app.stop();
}

/// The person's report (1.0.7): with the Master's volume lane open and the view scrolled past a
/// keyframe, the Master's yellow envelope line ran left out of its lane over the Master's header
/// (volume knob, fx, output name). The lane, its line and its name are drawn clipped to the
/// lane now, like the tracks' lanes.
#[test]
fn the_master_volume_line_stays_inside_its_lane() {
    let mut h = Harness::new(true, true);
    {
        let s = h.app.session.as_mut().unwrap();
        s.master.show_vol_env = true;
        s.master.automation = 1;
        // keyframes before, inside and after the visible range
        s.master.vol_env = vec![(0.5, 0.0), (2.0, -6.0), (9.0, -3.0), (60.0, -12.0)];
        s.master.vol_h.clear();
        s.view = (6.0, 18.0);
        s.touch();
    }
    h.frames(3);
    let raw = h.raw();
    let out = h.pass_no_hook(raw);
    let label = shape_texts(&out.shapes)
        .into_iter()
        .find(|t| t.0 == "Master Volume")
        .expect("the Master's volume lane is drawn")
        .1;
    // the lane's name sits 6 px into the lane
    let lane_left = label.left() - 6.0;
    let screen = Rect::from_min_size(Pos2::ZERO, h.size);
    let mut reaching_left = 0;
    for cs in &out.shapes {
        match &cs.shape {
            egui::Shape::Path(p)
                if p.stroke.color == egui::epaint::ColorMode::Solid(crate::ui_multi::VOL_COL)
                    && p.points.iter().all(|q| q.y >= label.top() - 4.0) =>
            {
                if p.points.iter().any(|q| q.x < lane_left - 1.0) {
                    reaching_left += 1;
                }
                assert!(
                    cs.clip_rect.left() >= lane_left - 1.0,
                    "the Master's envelope is painted left of its lane (clip {:?}, lane starts at {lane_left})",
                    cs.clip_rect
                );
                assert!(
                    cs.clip_rect.right() <= screen.right() + 0.5,
                    "the Master's envelope is clipped inside the window (clip {:?})",
                    cs.clip_rect
                );
            }
            egui::Shape::Text(t) if t.galley.text() == "Master Volume" => {
                assert!(cs.clip_rect.left() >= lane_left - 1.0, "the lane's name is clipped to the lane");
            }
            _ => {}
        }
    }
    assert!(
        reaching_left > 0,
        "the view is scrolled past the first keyframe: the line's points reach left of the lane"
    );
}

// ---- 1.1.0: track borders with hidden tracks; Same Height for All Tracks

/// A session of `flags.len()` empty tracks, 64 high with an 80-point automation lane; per track
/// (hidden, lane open, minimized). `tweak` changes it further; then one undo step records it.
pub(crate) fn border_session(flags: &[(bool, bool, bool)], tweak: impl FnOnce(&mut crate::session::Session)) -> Harness {
    let mut h = Harness::new(true, true).with_size(1600.0, 1200.0);
    h.clock = Some(100.0);
    {
        let s = h.app.session.as_mut().unwrap();
        while s.tracks.len() < flags.len() {
            let n = s.tracks.len();
            s.add_track_below(n - 1);
        }
        s.tracks.truncate(flags.len());
        for (t, &(hidden, lane, min)) in s.tracks.iter_mut().zip(flags) {
            t.clips.clear();
            t.height = 64.0;
            t.auto.lane_h = 80.0;
            t.hidden = hidden;
            t.show_vol_env = lane;
            t.minimized = min;
        }
        s.selected_track = 0;
        tweak(s);
        s.touch();
    }
    h.frames(4);
    h.app.session_push("Test Layout");
    h.frames(4);
    h
}

/// Each track's (height, lane height, minimized, hidden).
pub(crate) fn track_heights(h: &Harness) -> Vec<(f32, f32, bool, bool)> {
    h.app.session.as_ref().unwrap().tracks.iter().map(|t| (t.height, t.auto.lane_h, t.minimized, t.hidden)).collect()
}

/// The undo steps up to the current one.
pub(crate) fn hist_labels(h: &Harness) -> Vec<String> {
    h.app.session_hist.iter().take(h.app.session_hist_pos + 1).map(|e| e.0.clone()).collect()
}

/// The border under track `ti`'s clips (or under its open lane), in the middle of the clip area.
pub(crate) fn border_spot(h: &Harness, ti: usize, under_lane: bool) -> Pos2 {
    let r = h.app.multi_drag.clip_places[ti];
    let y = if under_lane { h.app.multi_drag.lane_places[ti].expect("the lane is open").bottom() } else { r.bottom() };
    egui::pos2(r.center().x, y)
}

/// A real-time drag through `pts` (press at the first, release at the last).
pub(crate) fn drag_path(h: &mut Harness, pts: &[Pos2]) {
    h.frames_with(1, vec![egui::Event::PointerMoved(pts[0])]);
    h.frames_with(3, vec![]);
    h.frames_with(1, vec![primary(pts[0], true)]);
    for w in pts.windows(2) {
        for k in 1..=15 {
            h.frames_with(1, vec![egui::Event::PointerMoved(w[0] + (w[1] - w[0]) * (k as f32 / 15.0))]);
        }
    }
    h.frames_with(5, vec![]);
    h.frames_with(1, vec![primary(pts[pts.len() - 1], false)]);
    h.frames_with(5, vec![]);
}

/// A double-click at `p`, as on screen (two quick clicks).
pub(crate) fn double_click_at(h: &mut Harness, p: Pos2) {
    h.frames_with(1, vec![egui::Event::PointerMoved(p)]);
    h.frames_with(3, vec![]);
    for _ in 0..2 {
        h.frames_with(1, vec![primary(p, true)]);
        h.frames_with(1, vec![primary(p, false)]);
    }
    h.frames_with(5, vec![]);
}

/// A double-click on the border under track `ti`'s clips (or its open lane).
pub(crate) fn double_click_border(h: &mut Harness, ti: usize, under_lane: bool) {
    let p = border_spot(h, ti, under_lane);
    double_click_at(h, p);
}

/// Drags the border under track `ti`'s clips down by `dy` and checks that only that track got
/// taller, logged as "Resize Track".
fn drag_resizes_only(h: &mut Harness, ti: usize, dy: f32, what: &str) {
    let before = track_heights(h);
    let p = border_spot(h, ti, false);
    drag_path(h, &[p, p + vec2(0.0, dy)]);
    let after = track_heights(h);
    for (k, (b, a)) in before.iter().zip(&after).enumerate() {
        if k == ti {
            assert!((a.0 - (b.0 + dy)).abs() < 1.5, "{what}: track {ti} went {} -> {} (wanted +{dy}); all: {after:?}", b.0, a.0);
            assert_eq!(a.1, b.1, "{what}: its lane kept its height");
        } else {
            assert_eq!(a, b, "{what}: track {k} changed while track {ti}'s border was dragged");
        }
    }
    assert_eq!(hist_labels(h).last().map(String::as_str), Some("Resize Track"), "{what}");
}

/// The person's report: dragging a track's bottom border logged "Resize Track" but no track
/// changed height. A hidden track (no height on screen) still had a border zone, right on the
/// visible track's above it and registered later, so the hidden track took the drag. Hidden
/// tracks first, last and several in a row; with their lanes open too (a hidden track's lane
/// lay over the track above and took the drag).
#[test]
fn hidden_tracks_never_take_a_visible_tracks_border_drag() {
    for lanes_on_hidden in [false, true] {
        let f = |hidden: bool| (hidden, hidden && lanes_on_hidden, false);
        let mut h = border_session(&[f(true), f(false), f(true), f(true), f(false), f(true)], |_| {});
        let what = if lanes_on_hidden { "hidden tracks with lanes open" } else { "hidden tracks" };
        drag_resizes_only(&mut h, 1, 40.0, what);
        drag_resizes_only(&mut h, 4, 30.0, what);
        for ti in [0usize, 2, 3, 5] {
            assert!(h.app.multi_drag.lane_places[ti].is_none(), "{what}: hidden track {ti} has no lane on screen");
            assert!(h.app.multi_drag.clip_places[ti].height() <= 0.0, "{what}: hidden track {ti} has no row");
        }
    }
}

/// A click right on the top edge of the first shown track, with a hidden track before it, picks
/// the shown track (the hidden one's empty row lay on that edge and was taken as hit).
#[test]
fn a_click_on_a_rows_edge_never_picks_a_hidden_track() {
    let mut h = border_session(&[(true, false, false), (false, false, false), (false, false, false)], |s| s.selected_track = 2);
    let r = h.app.multi_drag.clip_places[1];
    h.click(egui::pos2(r.center().x, r.top()));
    h.frames(3);
    assert_eq!(h.app.session.as_ref().unwrap().selected_track, 1, "the shown track is picked");
}

/// A visible track with its automation lane open: a press right on the border between its
/// clips and its lane resizes the track (the lane, registered later, covered the zone's lower
/// half), right on the lane's bottom border resizes the lane, and the lane's keyframes and
/// line still take their clicks.
#[test]
fn the_border_over_an_open_lane_resizes_the_track() {
    let mut h = border_session(&[(false, true, false), (false, false, false)], |s| {
        s.tracks[0].io.automation = 1;
    });
    drag_resizes_only(&mut h, 0, 30.0, "border over an open lane");
    // the lane's bottom border changes the lane
    let p = border_spot(&h, 0, true);
    drag_path(&mut h, &[p, p + vec2(0.0, 25.0)]);
    let t = track_heights(&h)[0];
    assert!((t.1 - 105.0).abs() < 1.5 && (t.0 - 94.0).abs() < 1.5, "the lane got taller, the track kept its height: {t:?}");
    // a click on the lane's line (no keyframes yet: a flat line) adds a keyframe there
    let lane = h.app.multi_drag.lane_places[0].unwrap();
    h.frames(1);
    let raw = h.raw();
    let out = h.pass_no_hook(raw);
    let line_y = out
        .shapes
        .iter()
        .find_map(|c| match &c.shape {
            egui::Shape::Path(p)
                if p.points.len() >= 2
                    && p.points.iter().all(|q| lane.contains(*q))
                    && p.points.iter().all(|q| (q.y - p.points[0].y).abs() < 0.5) =>
            {
                Some(p.points[0].y)
            }
            _ => None,
        })
        .expect("the lane's flat line is drawn");
    h.click(egui::pos2(lane.center().x, line_y));
    h.frames(3);
    let tid = h.app.session.as_ref().unwrap().tracks[0].id;
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].vol_env.len(), 1, "a click on the line adds a keyframe");
    // that keyframe moved to the lane's top, just under the border, still takes its drag
    h.app.session.as_mut().unwrap().tracks[0].vol_env[0].1 = 15.0;
    h.app.session.as_mut().unwrap().touch();
    h.frames(4);
    let spot = key_spot(&h, crate::keys::EnvTarget::TrackVol(tid), 0).expect("the keyframe is drawn");
    let border = h.app.multi_drag.clip_places[0].bottom();
    assert!(spot.y - border < 8.0, "the keyframe sits by the border ({} under it)", spot.y - border);
    let before = h.app.session.as_ref().unwrap().tracks[0].vol_env.clone();
    let hb = track_heights(&h)[0];
    drag_path(&mut h, &[spot, spot + vec2(30.0, 20.0)]);
    assert_ne!(h.app.session.as_ref().unwrap().tracks[0].vol_env, before, "the keyframe moved");
    assert_eq!(track_heights(&h)[0], hb, "the track kept its height");
}

/// A drag on a border that ends at the height it began with adds no undo step and renames
/// none ("Resize Track" took the name of the step before it).
#[test]
fn a_border_drag_that_changes_nothing_logs_nothing() {
    let mut h = border_session(&[(false, false, false), (false, false, false)], |_| {});
    let (labels, heights) = (hist_labels(&h), track_heights(&h));
    let p = border_spot(&h, 0, false);
    drag_path(&mut h, &[p, p + vec2(0.0, 30.0), p]);
    assert_eq!(track_heights(&h), heights, "back where it began");
    assert_eq!(hist_labels(&h), labels, "no step added or renamed");
    h.click(p);
    h.frames(3);
    assert_eq!(hist_labels(&h), labels, "a click on the border logs nothing");
}

/// The person's wish: a double-click on a track's bottom border gives every track that track's
/// height. Minimized and hidden tracks stay so but take it too; one undo step, undone and
/// redone in one go; a second double-click (nothing left to change) logs nothing; the two
/// clicks log no "Resize Track".
#[test]
fn double_click_on_a_track_border_gives_every_track_its_height() {
    let flags = [(false, false, false), (false, false, true), (true, false, false), (false, true, false), (false, false, false)];
    let mut h = border_session(&flags, |s| s.tracks[0].height = 120.0);
    let (labels, before) = (hist_labels(&h), track_heights(&h));
    double_click_border(&mut h, 0, false);
    let after = track_heights(&h);
    for (k, t) in after.iter().enumerate() {
        assert_eq!(t.0, 120.0, "track {k} took the height: {after:?}");
        assert_eq!(t.1, 80.0, "track {k}: the lanes keep theirs (the border under the clips)");
        assert_eq!((t.2, t.3), (before[k].2, before[k].3), "track {k} stays minimized/hidden as it was");
    }
    let mut want = labels.clone();
    want.push("Same Height for All Tracks".into());
    assert_eq!(hist_labels(&h), want, "one step, no Resize Track");
    double_click_border(&mut h, 0, false);
    assert_eq!(hist_labels(&h), want, "nothing changed: nothing logged");
    ctrl_z(&mut h);
    h.frames(3);
    assert_eq!(track_heights(&h), before, "undo brings every height back");
    let ctx = h.ctx.clone();
    h.app.exec("edit.redo", &ctx).expect("redo");
    h.frames(3);
    assert_eq!(track_heights(&h), after, "redo gives them the height again");
}

/// Under an open automation lane the double-click copies the lane's height too; on a minimized
/// track it opens the track and uses its stored height.
#[test]
fn double_click_under_a_lane_or_on_a_minimized_track() {
    let mut h = border_session(&[(false, true, false), (false, false, false), (false, false, false)], |s| {
        s.tracks[0].height = 90.0;
        s.tracks[0].auto.lane_h = 150.0;
    });
    double_click_border(&mut h, 0, true);
    assert!(track_heights(&h).iter().all(|t| t.0 == 90.0 && t.1 == 150.0), "height and lane height: {:?}", track_heights(&h));
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Same Height for All Tracks"));

    let mut h = border_session(&[(false, false, false), (false, false, true), (false, false, false)], |s| {
        s.tracks[1].height = 130.0;
    });
    double_click_border(&mut h, 1, false);
    let t = track_heights(&h);
    assert!(!t[1].2, "the double-clicked minimized track is opened");
    assert!(t.iter().all(|t| t.0 == 130.0), "every track takes its stored height: {t:?}");
}

/// The double-clicked border stays under the mouse when the rows above it change height with
/// the view scrolled down.
#[test]
fn double_click_keeps_the_border_under_the_mouse() {
    let mut h = border_session(&[(false, false, false); 8], |s| {
        for t in s.tracks.iter_mut() {
            t.height = 150.0;
        }
        s.tracks[4].height = 100.0;
    });
    h.app.multi_drag.scroll_y = 300.0;
    h.frames(3);
    let p = border_spot(&h, 4, false);
    double_click_at(&mut h, p);
    assert!(track_heights(&h).iter().all(|t| t.0 == 100.0));
    let y = border_spot(&h, 4, false).y;
    assert!((y - p.y).abs() < 1.5, "the border moved from {} to {y}", p.y);
}

/// The same as a command for the selected track, beside the Track Height entries: undo and
/// redo; the lane's height comes along when the track's lane is open.
#[test]
fn same_height_for_all_tracks_command() {
    assert!(crate::commands::find("track.height_to_all").is_some());
    let mut h = border_session(&[(false, false, false), (false, true, false), (true, false, false)], |s| {
        s.tracks[1].height = 77.0;
        s.tracks[1].auto.lane_h = 120.0;
        s.selected_track = 1;
    });
    let ctx = h.ctx.clone();
    let before = track_heights(&h);
    h.app.exec("track.height_to_all", &ctx).expect("runs");
    let after = track_heights(&h);
    assert!(after.iter().all(|t| t.0 == 77.0 && t.1 == 120.0), "{after:?}");
    assert!(after[2].3, "the hidden track stays hidden");
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Same Height for All Tracks"));
    let n = hist_labels(&h).len();
    h.app.exec("track.height_to_all", &ctx).expect("runs");
    assert_eq!(hist_labels(&h).len(), n, "nothing to change: no step");
    h.app.exec("edit.undo", &ctx).expect("undo");
    assert_eq!(track_heights(&h), before);
    h.app.exec("edit.redo", &ctx).expect("redo");
    assert_eq!(track_heights(&h), after);
}

/// ISSUES #913, #914: a muted group, or another group's solo, reaches neither the kept render of
/// a pre-rendered track (it stayed silent after the group was unmuted) nor a bounced track.
#[test]
fn issue913_914_group_mutes_reach_no_kept_render_and_no_bounce() {
    for solo_other in [false, true] {
        let mut h = Harness::new(true, true);
        h.frames(2);
        let ctx = h.ctx.clone();
        let tid = prerender_on(&mut h, 0);
        let s = h.app.session.as_mut().unwrap();
        let other = s.tracks[1].id;
        let g = s.group_tracks(&[if solo_other { other } else { tid }]).unwrap();
        let gm = s.track_group_mut(g).unwrap();
        if solo_other { gm.solo = true } else { gm.mute = true }
        s.selected_track = 0;
        // rendered while the group silences the track, played once it no longer does
        h.app.finish_prerenders();
        assert!(h.app.prerender.contains_key(&tid));
        if let Some(g) = h.app.session.as_mut().unwrap().track_group_mut(g) {
            (g.mute, g.solo) = (false, false);
        }
        h.app.update_prerenders();
        let s = h.app.session.as_ref().unwrap();
        let (files, pre) = (&h.app.files, &h.app.prerender);
        let mut mix = s.snapshot_with(&|id| files.iter().find(|f| f.id == id).map(|f| f.data.clone()), &|t| pre.get(&t).map(|c| c.range()));
        mix.tracks.truncate(1);
        assert!(mix.tracks[0].pre.is_some(), "the kept render plays");
        let peak = |d: &crate::audio::AudioData| d.ch.iter().flatten().fold(0f32, |m, v| m.max(v.abs()));
        assert!(peak(&crate::session::mixdown(&mix, s.rate, 0.0, 3.0)) > 0.01, "and it is no silence (another's solo: {solo_other})");
        // the bounce
        if let Some(g) = h.app.session.as_mut().unwrap().track_group_mut(g) {
            (g.mute, g.solo) = (!solo_other, solo_other);
        }
        h.app.exec("multitrack.bounce_track", &ctx).expect("it starts");
        wait_for(&mut h, &|h| h.app.extra.export_job.is_none());
        let s = h.app.session.as_ref().unwrap();
        let clip = &s.tracks.last().unwrap().clips[0];
        let file = h.app.files.iter().find(|f| f.id == clip.file_id).expect("the bounce");
        assert!(peak(&file.data) > 0.01, "the bounce is no silence (another's solo: {solo_other})");
    }
}

/// A TrueType font without hinting instructions, whose one letter, the Hebrew bet, is a bar 20 units wide and 700
/// tall: what egui draws through the automatic hinter.
fn bar_font() -> Vec<u8> {
    let words = |w: &[i32]| w.iter().flat_map(|w| (*w as i16).to_be_bytes()).collect::<Vec<u8>>();
    let longs = |l: &[u32]| l.iter().flat_map(|l| l.to_be_bytes()).collect::<Vec<u8>>();
    // one contour of four points on the curve, each with two-byte steps
    let glyph = [words(&[1, 0, 0, 20, 700, 3, 0]), vec![1; 4], words(&[0, 0, 20, 0, 0, 700, 0, -700])].concat();
    let tables: [(&[u8; 4], Vec<u8>); 7] = [
        (b"cmap", [words(&[0, 1, 3, 10]), longs(&[12]), words(&[12, 0]), longs(&[28, 0, 1, 0x5d1, 0x5d1, 1])].concat()),
        (b"glyf", glyph.clone()),
        (b"head", [longs(&[0x10000, 0x10000, 0, 0x5f0f_3cf5]), words(&[0, 1000]), longs(&[0; 4]), words(&[0, 0, 20, 700, 0, 8, 2, 0, 0])].concat()),
        (b"hhea", [longs(&[0x10000]), words(&[800, -200, 0, 500, 0, 0, 20, 1, 0, 0, 0, 0, 0, 0, 0, 2])].concat()),
        (b"hmtx", words(&[500, 0, 300, 0])),
        (b"loca", words(&[0, 0, glyph.len() as i32 / 2])),
        (b"maxp", [longs(&[0x10000]), words(&[2, 4, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0])].concat()),
    ];
    let mut font = [longs(&[0x10000]), words(&[7, 64, 2, 48])].concat();
    let mut at = font.len() + 16 * tables.len();
    for (tag, t) in &tables {
        font.extend([tag.to_vec(), longs(&[0, at as u32, t.len() as u32])].concat());
        at += t.len().next_multiple_of(4);
    }
    for (_, mut t) in tables {
        t.resize(t.len().next_multiple_of(4), 0);
        font.extend(t);
    }
    font
}

/// ISSUES #1011: a name with a tall Hebrew letter, in a font without hinting instructions, is laid out (the
/// automatic hinter of the `skrifa` on crates.io goes round its outline for ever).
#[test]
fn issue1011_a_tall_hebrew_letter_is_laid_out() {
    let (done, width) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::empty();
        fonts.font_data.insert("bar".into(), std::sync::Arc::new(egui::FontData::from_owned(bar_font())));
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.insert(family, vec!["bar".into()]);
        }
        ctx.set_fonts(fonts);
        let mut w = 0.0;
        ctx.run_ui(egui::RawInput::default(), |ui| {
            w = ui.painter().layout_no_wrap("\u{5d1}".into(), egui::FontId::proportional(14.0), egui::Color32::WHITE).size().x;
        })
        .textures_delta
        .clear();
        let _ = done.send(w);
    });
    let w = width.recv_timeout(std::time::Duration::from_secs(20)).expect("the letter is laid out");
    assert!((w - 14.0 * 0.3).abs() < 1.5, "as wide as the font says: {w}");
}
