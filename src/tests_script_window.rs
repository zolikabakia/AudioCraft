//! The Script window (1.4.0): both undo worlds, focus and shortcuts, the assistant's writes and
//! their conflicts, the draft across a restart, saved-script files, permission levels, untrusted
//! text, and a big script. Real keys and clicks where it is about them.

use crate::script_panel::{ScriptAfter, editor_id, safe_name};
use crate::tests_app::{Harness, logical_key, primary};
use egui::{Key, Modifiers, Pos2};
use serde_json::json;
use std::time::{Duration, Instant};

fn harness() -> Harness {
    let mut h = Harness::new(false, true);
    h.app.session = Some(crate::session::Session::new("S", 48000, 3));
    h.app.session_push("Start");
    h.app.show_panel(crate::workspace::PanelId::Script);
    h.frames(3);
    h
}

fn doc(h: &Harness) -> &crate::script_panel::ScriptDoc {
    &h.app.extra.script_doc
}

fn labels(h: &Harness) -> Vec<String> {
    h.app.session_hist.iter().take(h.app.session_hist_pos + 1).map(|e| e.0.clone()).collect()
}

fn focused(h: &Harness) -> bool {
    h.ctx.memory(|m| m.has_focus(editor_id()))
}

/// A click into the editor (its first line).
fn click_editor(h: &mut Harness) {
    let r = h.ctx.read_response(editor_id()).expect("the editor is drawn").rect;
    h.click(Pos2::new(r.left() + 40.0, r.top() + 8.0));
    h.frames(1);
}

fn type_text(h: &mut Harness, t: &str) {
    for ch in t.chars() {
        h.frames_with(1, vec![egui::Event::Text(ch.to_string())]);
    }
    h.frames(1);
}

fn press(h: &mut Harness, k: Key, m: Modifiers) {
    h.frames_with(1, vec![egui::Event::ModifiersChanged(m), logical_key(k, m, true)]);
    h.frames_with(1, vec![logical_key(k, m, false), egui::Event::ModifiersChanged(Default::default())]);
}

fn ctrl() -> Modifiers {
    Modifiers::CTRL | Modifiers::COMMAND
}

/// Run the frames until the running script ends.
fn until_done(h: &mut Harness) {
    for _ in 0..500 {
        if h.app.extra.script.is_none() {
            return;
        }
        h.frames(1);
    }
    panic!("the script did not end");
}

/// A button's label exactly as painted.
fn button(h: &mut Harness, label: &str) -> Option<egui::Rect> {
    h.frames(1);
    h.painted_texts().into_iter().find(|(t, _)| t == label).map(|(_, r)| r)
}

fn painted(h: &mut Harness, part: &str) -> Option<egui::Rect> {
    h.frames(1);
    h.painted_texts().into_iter().find(|(t, _)| t.contains(part)).map(|(_, r)| r)
}

/// Ctrl+Z in the focused editor undoes its own text, never the session; with the focus out of
/// it (Escape), Ctrl+Z undoes the session and leaves the editor's text alone.
#[test]
fn the_editor_and_the_session_keep_their_own_undo() {
    let mut h = harness();
    let before = labels(&h);
    click_editor(&mut h);
    assert!(focused(&h), "a click puts the focus in the editor");
    type_text(&mut h, "print(1)");
    assert_eq!(doc(&h).text, "print(1)");
    press(&mut h, Key::Z, ctrl());
    assert_ne!(doc(&h).text, "print(1)", "Ctrl+Z in the editor undid its typing");
    assert_eq!(labels(&h), before, "and not the session");
    press(&mut h, Key::Y, ctrl());
    assert_eq!(doc(&h).text, "print(1)", "Ctrl+Y redoes it");
    press(&mut h, Key::Escape, Modifiers::NONE);
    assert!(!focused(&h), "Escape gives the focus back");
    let ctx = h.ctx.clone();
    let n = h.app.session.as_ref().unwrap().tracks.len();
    h.app.exec("track.add_stereo", &ctx).expect("adds");
    h.frames(2);
    press(&mut h, Key::Z, ctrl());
    assert_eq!(h.app.session.as_ref().unwrap().tracks.len(), n, "Ctrl+Z out of the editor undid the session");
    assert_eq!(doc(&h).text, "print(1)", "and left the script alone");
}

/// While typing in the editor Space and the single-key shortcuts type, never run (R picks the
/// razor tool only once Escape gave the focus back); Enter keeps the line's indent.
#[test]
fn shortcuts_wait_while_typing() {
    let mut h = harness();
    h.app.tool = crate::app::Tool::Move;
    click_editor(&mut h);
    h.frames_with(1, vec![logical_key(Key::R, Modifiers::NONE, true), egui::Event::Text("r".into()), logical_key(Key::R, Modifiers::NONE, false)]);
    h.frames_with(1, vec![logical_key(Key::Space, Modifiers::NONE, true), egui::Event::Text(" ".into()), logical_key(Key::Space, Modifiers::NONE, false)]);
    h.frames(2);
    assert_eq!(doc(&h).text, "r ", "typed");
    assert_eq!(h.app.tool, crate::app::Tool::Move, "R did not pick the razor tool");
    assert!(!h.app.is_playing(), "Space did not play");
    // indent on Enter
    doc_set(&mut h, "");
    type_text(&mut h, "for i = 1, 3 do");
    press(&mut h, Key::Enter, Modifiers::NONE);
    type_text(&mut h, "print(i)");
    assert_eq!(doc(&h).text, "for i = 1, 3 do\n  print(i)", "{:?}", doc(&h).text);
    press(&mut h, Key::Escape, Modifiers::NONE);
    h.frames_with(1, vec![logical_key(Key::R, Modifiers::NONE, true), egui::Event::Text("r".into()), logical_key(Key::R, Modifiers::NONE, false)]);
    h.frames(2);
    assert_eq!(h.app.tool, crate::app::Tool::Razor, "out of the editor, R picks the razor tool");
}

fn doc_set(h: &mut Harness, t: &str) {
    let d = &mut h.app.extra.script_doc;
    d.text = t.to_string();
    d.version += 1;
    h.frames(1);
    let ctx = h.ctx.clone();
    let mut st = egui::text_edit::TextEditState::load(&ctx, editor_id()).unwrap_or_default();
    let n = t.chars().count();
    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(n))));
    st.store(&ctx, editor_id());
    h.frames(1);
}

/// Ctrl+Enter in the editor runs the script (one undo step named after it); Ctrl+Shift+Enter is a
/// trial ("nothing was changed"); the Run and Stop buttons work while the rest of the app keeps
/// drawing, and progress shows.
#[test]
fn run_trial_and_stop_from_the_window() {
    let mut h = harness();
    click_editor(&mut h);
    doc_set(&mut h, "for _, t in session.tracks() do t.volume = t.volume - 3 end");
    h.app.extra.script_doc.name = "Quieter".into();
    press(&mut h, Key::Enter, ctrl() | Modifiers::SHIFT);
    until_done(&mut h);
    assert!(h.app.extra.script_last.as_ref().is_some_and(|r| r.trial && r.ok));
    assert!(painted(&mut h, "nothing was changed").is_some(), "a trial says nothing was changed");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].volume_db, 0.0);
    press(&mut h, Key::Enter, ctrl());
    until_done(&mut h);
    assert_eq!(labels(&h).last().map(String::as_str), Some("Quieter"), "one undo step named after the script");
    assert_eq!(h.app.session.as_ref().unwrap().tracks[0].volume_db, -3.0);
    // a slow script: progress, the app stays usable, Stop
    press(&mut h, Key::Escape, Modifiers::NONE);
    doc_set(&mut h, "local t0 = os.clock()\nwhile os.clock() - t0 < 5 do end");
    let run = button(&mut h, "\u{25B6} Run").expect("the Run button");
    h.click(run.center());
    h.frames(2);
    assert!(h.app.extra.script.is_some(), "running");
    assert!(painted(&mut h, "Running").is_some(), "progress shows");
    let stop = button(&mut h, "\u{25A0} Stop").expect("the Stop button");
    h.click(stop.center());
    until_done(&mut h);
    assert_eq!(h.app.extra.script_last.as_ref().and_then(|r| r.error.clone()).as_deref(), Some("stopped"));
}

/// An error's line is marked and its message goes there when clicked; the mark stays until the
/// line is edited. Find (Ctrl+F) finds and wraps.
#[test]
fn errors_go_to_their_line_and_find_finds() {
    let mut h = harness();
    doc_set(&mut h, "local a = 1\nlocal b = 2\nsession.track('Nope').volume = 1\n");
    h.app.script_run_window(false).expect("runs");
    until_done(&mut h);
    assert_eq!(doc(&h).error_mark.as_ref().map(|m| m.0), Some(2), "line 3 marked");
    let msg = painted(&mut h, "Error on line 3").expect("the message");
    h.click(msg.center());
    h.frames(2);
    assert!(focused(&h), "the editor has the focus");
    let st = egui::text_edit::TextEditState::load(&h.ctx, editor_id()).unwrap();
    assert_eq!(st.cursor.char_range().map(|r| r.primary.index.0), Some(24), "the cursor at line 3");
    type_text(&mut h, "x");
    assert!(doc(&h).error_mark.is_none(), "editing the line takes the mark away");
    // find
    press(&mut h, Key::F, ctrl());
    assert!(doc(&h).find_open, "Ctrl+F opens Find");
    h.app.extra.script_doc.find_query = "local".into();
    assert_eq!(h.app.script_find_next(), Some(0));
    assert_eq!(h.app.script_find_next(), Some(12));
    assert_eq!(h.app.script_find_next(), Some(0), "wraps around");
}

fn mcp(h: &mut Harness, name: &str, args: serde_json::Value) -> Result<serde_json::Value, String> {
    let ctx = h.ctx.clone();
    h.app.mcp_call(name, &args, &ctx)
}

/// The assistant never writes over the person: a write based on an older version is refused with
/// the current text; while the person types or has unsaved text a whole text waits beside theirs
/// (Take It, then one Ctrl+Z in the editor brings theirs back; Keep Mine drops it); otherwise it
/// goes in, its lines marked until edited or run, with a note, the panel opening by itself
/// without taking the focus.
#[test]
fn the_assistant_writes_beside_never_over() {
    let mut h = harness();
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    h.app.ws.layout.remove(crate::workspace::PanelId::Script);
    h.frames(1);
    let v = mcp(&mut h, "get_script", json!({})).unwrap()["version"].as_u64().unwrap();
    let w = mcp(&mut h, "write_script", json!({"text": "print('a')\nprint('b')", "version": v, "name": "AB"})).unwrap();
    assert_eq!(w["written"], true, "{w}");
    h.frames(2);
    assert!(h.app.ws.layout.contains(crate::workspace::PanelId::Script), "the panel opened by itself");
    assert!(!focused(&h), "without taking the focus");
    assert_eq!(doc(&h).assistant_lines.len(), 2, "its lines are marked");
    assert!(doc(&h).note.as_deref().is_some_and(|n| n.contains("Assistant wrote 2 lines")));
    // an old version
    let r = mcp(&mut h, "write_script", json!({"text": "x", "version": v})).unwrap();
    assert_eq!(r["written"], false);
    assert_eq!(r["text"], "print('a')\nprint('b')", "the current text comes back");
    // the person edits line 1: its mark goes
    click_editor(&mut h);
    type_text(&mut h, "-- ");
    assert_eq!(doc(&h).assistant_lines.len(), 1, "the edited line is the person's now");
    // typing: a whole text goes beside
    let v = doc(&h).version;
    let r = mcp(&mut h, "write_script", json!({"text": "print('theirs')", "version": v})).unwrap();
    assert_eq!(r["beside"], true, "{r}");
    let mine = doc(&h).text.clone();
    assert!(mine.contains("-- "), "the person's text stays: {mine}");
    let take = button(&mut h, "Take It").expect("Take It shows");
    h.click(take.center());
    h.frames(2);
    assert_eq!(doc(&h).text, "print('theirs')");
    click_editor(&mut h);
    press(&mut h, Key::Z, ctrl());
    assert_eq!(doc(&h).text, mine, "one Ctrl+Z in the editor brings the person's text back");
    // Keep Mine
    let v = doc(&h).version;
    mcp(&mut h, "write_script", json!({"text": "print('again')", "version": v})).unwrap();
    let keep = button(&mut h, "Keep Mine").expect("Keep Mine shows");
    h.click(keep.center());
    h.frames(2);
    assert!(doc(&h).pending.is_none() && doc(&h).text == mine, "kept");
    // a run takes the marks away; run_script without code runs the window's text
    press(&mut h, Key::Escape, Modifiers::NONE);
    h.app.extra.script_doc.last_person_edit = None;
    h.app.extra.script_doc.own_unsaved = false;
    let v = doc(&h).version;
    mcp(&mut h, "write_script", json!({"text": "print('ran')", "version": v})).unwrap();
    assert!(!doc(&h).assistant_lines.is_empty());
    let r = mcp(&mut h, "run_script", json!({"trial": true})).unwrap();
    assert_eq!(r["output"], "ran\n", "{r}");
    assert!(doc(&h).assistant_lines.is_empty(), "the run took the marks away");
    // a line range, based on this version
    let v = doc(&h).version;
    let r = mcp(&mut h, "write_script", json!({"text": "print('one')\nprint('two')", "version": v, "start_line": 1, "end_line": 1})).unwrap();
    assert_eq!(r["written"], true);
    assert_eq!(doc(&h).text, "print('one')\nprint('two')");
    // the preference off: the panel stays closed
    h.app.prefs.script_open_on_write = false;
    h.app.ws.layout.remove(crate::workspace::PanelId::Script);
    let v = doc(&h).version;
    mcp(&mut h, "write_script", json!({"text": "print(3)", "version": v})).unwrap();
    assert!(!h.app.ws.layout.contains(crate::workspace::PanelId::Script));
}

/// Code an assistant sends to run_script shows in the window, or beside the person's unsaved text.
#[test]
fn code_the_assistant_runs_shows_in_the_window() {
    let mut h = harness();
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    mcp(&mut h, "run_script", json!({"code": "print('shown')", "name": "Shown", "trial": true})).unwrap();
    assert_eq!(doc(&h).text, "print('shown')");
    h.app.extra.script_doc.text = "-- mine".into();
    h.app.extra.script_doc.own_unsaved = true;
    mcp(&mut h, "run_script", json!({"code": "print('beside')", "trial": true})).unwrap();
    assert_eq!(doc(&h).text, "-- mine", "the person's unsaved text stays");
    assert_eq!(doc(&h).pending.as_ref().map(|p| p.text.as_str()), Some("print('beside')"));
}

/// Unsaved text survives a restart (the draft), and New asks before it would drop it.
#[test]
fn unsaved_text_survives_a_restart() {
    let mut h = harness();
    click_editor(&mut h);
    type_text(&mut h, "print('keep me')");
    h.app.extra.script_doc.save_draft();
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let shot = std::env::temp_dir().join(format!("audiocraft-test-shot2-{}.png", std::process::id()));
    let app = crate::app::App::new(&cc, Some(shot), false, true, vec![]);
    let mut h2 = Harness::from_app(ctx, app);
    h2.frames(2);
    assert_eq!(h2.app.extra.script_doc.text, "print('keep me')", "back after the restart");
    assert!(h2.app.extra.script_doc.own_unsaved, "and still not saved");
    let ctx2 = h2.ctx.clone();
    h2.app.exec("script.new", &ctx2).expect("asks");
    assert!(matches!(h2.app.dialog, Some(crate::app::Dialog::ScriptDiscard { then: ScriptAfter::New })), "New asks first");
    assert_eq!(h2.app.extra.script_doc.text, "print('keep me')", "nothing lost");
    let _ = std::fs::remove_file(crate::prefs::config_dir().unwrap().join("script-draft.json"));
}

/// Saved scripts: names made safe, only in the Scripts folder, written whole (no temporary file
/// left), listed, run from the menu as one undo step; damaged, huge and non-text files refused;
/// rename and delete only inside the folder; an assistant can't save, rename or delete them.
#[test]
fn saved_scripts_are_kept_safe() {
    assert_eq!(safe_name("../../evil"), Some("_.._evil".into()));
    assert_eq!(safe_name("a/b\\c:d*e?"), Some("a_b_c_d_e_".into()));
    assert_eq!(safe_name("CON"), Some("CON_".into()));
    assert_eq!(safe_name("com1.luau"), Some("com1_".into()));
    assert_eq!(safe_name("  ..  "), None);
    assert_eq!(safe_name("Fade shorts.luau"), Some("Fade shorts".into()));
    let mut h = harness();
    let dir = crate::script_panel::scripts_dir().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    h.app.extra.script_doc.text = "for _, t in session.tracks() do t.mute = true end".into();
    h.app.script_save(Some("../Mute all".into())).expect("saves");
    let names: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(names, vec!["_Mute all.luau".to_string()], "one file, inside the folder, no temporary file left");
    assert!(!h.app.extra.script_doc.unsaved());
    let p = dir.join("_Mute all.luau");
    assert_eq!(crate::script_panel::saved_scripts().len(), 1);
    // run from Multitrack > Scripts: one undo step named after it
    h.app.run_saved_script(&p).expect("runs");
    until_done(&mut h);
    assert_eq!(labels(&h).last().map(String::as_str), Some("_Mute all"));
    // damaged, huge, non-text
    std::fs::write(dir.join("bin.luau"), [0u8, 1, 2, 3]).unwrap();
    std::fs::write(dir.join("bad.luau"), [0xFF, 0xFE, 0x41]).unwrap();
    std::fs::write(dir.join("huge.luau"), vec![b'a'; crate::script_panel::FILE_LIMIT + 1]).unwrap();
    for f in ["bin.luau", "bad.luau", "huge.luau"] {
        assert!(crate::script_panel::read_script_file(&dir.join(f)).is_err(), "{f} refused");
    }
    // rename and delete only inside the folder
    let outside = std::env::temp_dir().join(format!("audiocraft-outside-{}.luau", std::process::id()));
    std::fs::write(&outside, "print(1)").unwrap();
    assert!(h.app.script_rename(&outside, "x").is_err() && h.app.script_delete(&outside).is_err() && outside.exists());
    h.app.script_rename(&p, "Mute every track").expect("renames");
    assert!(dir.join("Mute every track.luau").exists() && !p.exists());
    h.app.script_delete(&dir.join("Mute every track.luau")).expect("deletes");
    let _ = std::fs::remove_file(&outside);
    // an assistant can't
    h.app.prefs.mcp_level = 3;
    h.app.prefs.mcp_confirm = false;
    for cmd in ["script.save", "script.save_as", "script.rename", "script.delete", "script.take_assistant", "script.open_folder"] {
        assert!(crate::mcp::command_level(cmd).is_none(), "{cmd} is the person's");
        assert!(mcp(&mut h, "run_command", json!({"id": cmd})).is_err(), "{cmd}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// get_script reads at any level; write_script needs the Edit level and asks where the level
/// asks, showing the text.
#[test]
fn script_tools_follow_the_permission_levels() {
    let mut h = harness();
    h.app.prefs.mcp_confirm = false;
    h.app.prefs.mcp_level = 0;
    assert!(mcp(&mut h, "get_script", json!({})).is_ok(), "reading");
    assert!(mcp(&mut h, "write_script", json!({"text": "x", "version": 0})).is_err(), "writing needs Edit");
    h.app.prefs.mcp_level = 1;
    assert!(mcp(&mut h, "write_script", json!({"text": "x", "version": 0})).is_err());
    h.app.prefs.mcp_level = 2;
    let v = doc(&h).version;
    assert!(mcp(&mut h, "write_script", json!({"text": "print(9)", "version": v})).is_ok());
    h.app.prefs.mcp_confirm = true;
    h.app.mcp.allow_all = false;
    let msg = json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "write_script", "arguments": {"text": "print('shown to you')", "version": 1}}});
    let asked = h.app.mcp_waits_for_person(&msg).expect("asks");
    assert!(asked.contains("print('shown to you')"), "{asked}");
    let read = json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "get_script", "arguments": {}}});
    assert!(h.app.mcp_waits_for_person(&read).is_none(), "reading is not asked");
}

/// What an assistant sends is untrusted: control, invisible and bidirectional characters show as
/// visible escapes; too much text is refused.
#[test]
fn untrusted_text_shows_what_it_is() {
    let mut h = harness();
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    let v = doc(&h).version;
    let sneaky = "local s = \"admin\u{202E}\u{2066}\"\u{200B}\nprint(s)\u{7}\r\n";
    mcp(&mut h, "write_script", json!({"text": sneaky, "version": v})).unwrap();
    let t = &doc(&h).text;
    assert!(t.contains("\\u{202E}") && t.contains("\\u{2066}") && t.contains("\\u{200B}") && t.contains("\\u{7}"), "{t}");
    assert!(!t.chars().any(|c| matches!(c as u32, 0x202E | 0x2066 | 0x200B | 7 | 13)), "none of them is left hidden");
    let big = "x".repeat(crate::script::CODE_LIMIT + 1);
    let v = doc(&h).version;
    assert!(mcp(&mut h, "write_script", json!({"text": big, "version": v})).is_err(), "too big");
}

/// A 256 KB script: the editor draws it, and typing in it, quickly (each frame's time reported).
#[test]
fn a_big_script_stays_smooth() {
    let mut h = harness();
    let line = "local x = math.random(1, 100) -- a line of a long script\n";
    let text = line.repeat(crate::script::CODE_LIMIT / line.len());
    doc_set(&mut h, &text);
    let t0 = Instant::now();
    h.frames(1);
    let first = t0.elapsed();
    let t0 = Instant::now();
    h.frames(1);
    let still = t0.elapsed();
    click_editor(&mut h);
    let t0 = Instant::now();
    type_text(&mut h, "y");
    let typing = t0.elapsed() / 2;
    eprintln!("256 KB script: first frame {first:?}, a frame after {still:?}, a frame typing {typing:?}");
    assert!(still < Duration::from_millis(250) && typing < Duration::from_millis(1500), "{still:?} {typing:?}");
}

/// The examples are the docs' tested text with a line each; loading one asks first over unsaved
/// text. The empty window says what it is for; Help is searchable.
#[test]
fn examples_help_and_the_empty_window() {
    let mut h = harness();
    assert!(painted(&mut h, "This is the Script window").is_some(), "the empty window says what it is for");
    let ex = crate::script_panel::examples();
    assert!(ex.len() >= 6 && ex.iter().all(|(d, c)| !d.is_empty() && !d.contains('(') && !c.trim().is_empty()), "{ex:?}");
    let ctx = h.ctx.clone();
    h.app.script_after(ScriptAfter::Example(0), Some(&ctx), false).unwrap();
    assert_eq!(doc(&h).text, ex[0].1);
    h.app.extra.script_doc.text.push_str("-- mine\n");
    h.app.extra.script_doc.own_unsaved = true;
    h.app.script_after(ScriptAfter::Example(1), Some(&ctx), false).unwrap();
    assert!(matches!(h.app.dialog, Some(crate::app::Dialog::ScriptDiscard { .. })), "asks first");
    let found = crate::script_panel::help_sections("trial run");
    assert!(!found.is_empty() && found.iter().all(|s| s.to_lowercase().contains("trial run")));
    h.app.dialog = None;
    h.app.exec("script.help", &ctx).unwrap();
    assert!(painted(&mut h, "Search help").is_some(), "the help page opens in the panel");
}

/// The window's Run button (a real click) runs the script as one undo step named after it.
#[test]
fn the_run_button_runs_one_undo_step() {
    let mut h = harness();
    doc_set(&mut h, "session.track(1).mute = true");
    h.app.extra.script_doc.name = "Mute one".into();
    let run = button(&mut h, "\u{25B6} Run").expect("Run");
    h.frames_with(1, vec![egui::Event::PointerMoved(run.center()), primary(run.center(), true)]);
    h.frames_with(1, vec![primary(run.center(), false)]);
    until_done(&mut h);
    assert!(h.app.session.as_ref().unwrap().tracks[0].mute);
    assert_eq!(labels(&h).last().map(String::as_str), Some("Mute one"));
}

/// The editor is in the screen-reader tree as a multi-line text field, like other fields.
#[test]
fn the_editor_is_in_the_screen_reader_tree() {
    let mut h = harness();
    h.app.extra.script_doc.text = "print(1)".into();
    h.frames(1);
    let nodes = h.accesskit_nodes();
    assert!(nodes.iter().any(|(_, n)| n.role() == egui::accesskit::Role::MultilineTextInput), "a multi-line text field");
}

/// Another script the assistant puts in the window (straight in, or taken from beside the
/// person's) never gets the saved script's file: Save asks for a name, and the file stays as it
/// was. A new version of the same script (its own name) still saves into its file.
#[test]
fn another_assistant_script_never_saves_over_the_open_one() {
    let mut h = harness();
    let ctx = h.ctx.clone();
    for beside in [false, true] {
        doc_set(&mut h, "print('mine')");
        h.app.extra.script_doc.path = None;
        let name = if beside { "Mine beside" } else { "Mine" };
        h.app.script_save(Some(name.into())).expect("saves");
        let file = doc(&h).path.clone().expect("a saved script");
        if beside {
            h.app.extra.script_doc.text.push_str(" -- more");
            h.app.extra.script_doc.own_unsaved = true;
        }
        h.app.script_assistant_text("print('other')".into(), Some("Other".into()), Some(&ctx));
        if beside {
            assert_eq!(doc(&h).path.as_ref(), Some(&file), "still the person's");
            h.app.script_take(true, Some(&ctx));
        }
        assert_eq!((doc(&h).text.as_str(), doc(&h).name.as_str()), ("print('other')", "Other"));
        h.app.dialog = None;
        h.app.script_save(None).expect("asks for a name");
        assert!(matches!(h.app.dialog, Some(crate::app::Dialog::ScriptName { .. })), "beside {beside}: Save asks");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "print('mine')", "beside {beside}: the saved script is untouched");
        h.app.dialog = None;
        h.app.script_after(ScriptAfter::Open(file.clone()), Some(&ctx), true).expect("opens");
        h.app.script_assistant_text("print('better')".into(), None, Some(&ctx));
        h.app.script_save(None).expect("saves");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "print('better')");
        std::fs::remove_file(&file).unwrap();
        h.app.extra.script_doc.path = None;
    }
}

// ---- cycle 1 of the 1.7.1 fix run: the draft, the saved files, and what shows

/// The draft as the next start reads it.
fn next_start() -> crate::script_panel::ScriptDoc {
    crate::script_panel::ScriptDoc::load_draft()
}

fn put_text(h: &mut Harness, t: &str) {
    let d = &mut h.app.extra.script_doc;
    d.text = t.into();
    d.version += 1;
    d.own_unsaved = true;
}

/// ISSUES #900: a text too long to run is kept across a restart, and one saved to a file opens
/// again; the window says it can't run. An assistant's text is measured as it goes in (escapes
/// make it longer).
#[test]
fn issue900_a_long_text_is_never_lost() {
    let mut h = harness();
    let long = format!("-- data\n{}", "x = 1\n".repeat(50_000));
    assert!(long.len() > crate::script::CODE_LIMIT);
    put_text(&mut h, &long);
    h.app.extra.script_doc.save_draft();
    let d = next_start();
    assert!(d.text == long && d.unsaved(), "{} of {} bytes came back", d.text.len(), long.len());
    assert!(painted(&mut h, "too long to run").is_some(), "the window says so");
    assert!(h.app.script_run_window(false).is_err_and(|e| e.contains("longer than 256 KB")));
    h.app.script_save(Some("Long one".into())).expect("saves");
    let p = h.app.extra.script_doc.path.clone().unwrap();
    assert!(crate::script_panel::read_script_file(&p).is_ok_and(|t| t == long), "and opens again");
    h.app.script_delete(&p).unwrap();
    // 100 KB of zero-width spaces are 800 KB once visible
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_confirm = false;
    let v = doc(&h).version;
    let e = mcp(&mut h, "write_script", json!({"text": "\u{200B}".repeat(50_000), "version": v})).expect_err("too long as shown");
    assert!(e.contains("longer than"), "{e}");
}

/// ISSUES #901: after a rename or a delete the next start shows the script as it is now.
#[test]
fn issue901_the_draft_follows_a_rename_and_a_delete() {
    let mut h = harness();
    put_text(&mut h, "print('fades')");
    h.app.script_save(Some("Fades".into())).unwrap();
    let old = h.app.extra.script_doc.path.clone().unwrap();
    h.app.script_rename(&old, "Short fades").unwrap();
    let new = h.app.extra.script_doc.path.clone().unwrap();
    let d = next_start();
    assert_eq!((d.name.as_str(), d.path.as_deref()), ("Short fades", Some(new.as_path())));
    h.app.script_delete(&new).unwrap();
    let d = next_start();
    assert!(d.path.is_none() && d.unsaved() && d.text == "print('fades')", "the text stays, as unsaved");
}

/// ISSUES #902, #905: closing writes the last words typed, whenever the draft was last written;
/// a screenshot run (which shows an example) never writes over the person's draft.
#[test]
fn issue902_905_closing_keeps_the_last_words_a_screenshot_nothing() {
    use eframe::App as _;
    let mut h = harness();
    put_text(&mut h, "print('mine')");
    let shot = h.app.screenshot.take();
    h.app.script_draft_tick(false);
    assert_eq!(next_start().text, "print('mine')");
    // typed right after a write, then the window is closed
    put_text(&mut h, "print('mine')\nprint('last words')");
    h.app.script_draft_tick(false);
    assert_eq!(next_start().text, "print('mine')", "(not yet: a moment after the last write)");
    h.app.on_exit(None);
    assert_eq!(next_start().text, "print('mine')\nprint('last words')");
    // as `--scriptshot` runs
    h.app.screenshot = shot;
    put_text(&mut h, "-- an example");
    h.app.script_draft_tick(true);
    assert_eq!(next_start().text, "print('mine')\nprint('last words')", "the person's draft stays");
}

/// ISSUES #902: a draft that could not be written is not taken for written.
#[test]
fn issue902_a_failed_write_is_tried_again() {
    let mut h = harness();
    let p = crate::prefs::config_dir().unwrap().join("script-draft.json");
    let _ = std::fs::remove_file(&p);
    std::fs::create_dir_all(&p).unwrap(); // a folder in its place: no file can be written
    put_text(&mut h, "print('kept')");
    h.app.extra.script_doc.save_draft();
    assert_eq!(doc(&h).draft_version, None, "not on disk");
    std::fs::remove_dir(&p).unwrap();
    h.app.screenshot = None;
    h.app.script_draft_tick(true);
    assert_eq!(next_start().text, "print('kept')");
}

/// ISSUES #903: the Scripts folder is read once for the many frames a menu is open, and again
/// after a change made here.
#[test]
fn issue903_the_scripts_folder_is_not_read_every_frame() {
    let mut h = harness();
    let names = |h: &mut Harness| h.app.extra.script_doc.kept_scripts().iter().map(|s| s.0.clone()).collect::<Vec<_>>();
    put_text(&mut h, "print(1)");
    h.app.script_save(Some("Kept A".into())).unwrap();
    let a = h.app.extra.script_doc.path.clone().unwrap();
    assert!(names(&mut h).contains(&"Kept A".to_string()));
    let b = a.with_file_name("Kept B.luau");
    std::fs::write(&b, "print(2)").unwrap();
    assert!(!names(&mut h).contains(&"Kept B".to_string()), "the list read a moment ago is shown");
    h.app.script_delete(&a).unwrap();
    let now = names(&mut h);
    assert!(now.contains(&"Kept B".to_string()) && !now.contains(&"Kept A".to_string()), "a change here reads it again: {now:?}");
    std::fs::remove_file(b).unwrap();
}

/// ISSUES #903: the two menus that list the saved scripts (the window's Saved, Multitrack > Scripts)
/// show the list read when they opened, and nothing reads the folder while they are closed.
#[test]
fn issue903_the_menus_read_the_scripts_folder_when_they_open() {
    let dir = crate::script_panel::scripts_dir().unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let file = |n: &str| dir.join(format!("{n}.luau"));
    for bar in [false, true] {
        let mut h = harness();
        let (first, later) = (if bar { "Bar first" } else { "Panel first" }, if bar { "Bar later" } else { "Panel later" });
        h.frames(3);
        // (a list read on one of those frames would not have it)
        std::fs::write(file(first), "print(1)").unwrap();
        if bar {
            let at = h.painted_texts().into_iter().find(|(t, r)| t == "Multitrack" && r.center().y < 32.0).expect("the Multitrack menu").1;
            h.click(at.center());
            h.frames(2);
            let at = button(&mut h, "Scripts").expect("its Scripts submenu");
            h.click(at.center());
        } else {
            let at = button(&mut h, "Saved").expect("the Saved menu");
            h.click(at.center());
        }
        let t = Instant::now();
        assert!(button(&mut h, first).is_some(), "bar {bar}: the menu lists it");
        std::fs::write(file(later), "print(2)").unwrap();
        h.frames(2);
        let shown = button(&mut h, later).is_some();
        assert!(!shown || t.elapsed() > Duration::from_millis(700), "bar {bar}: the folder was read again on the next frame");
        std::fs::remove_file(file(first)).unwrap();
        std::fs::remove_file(file(later)).unwrap();
    }
}

/// ISSUES #910: tags, variation selectors and fillers show as escapes too.
#[test]
fn issue910_every_invisible_character_shows() {
    for c in ['\u{E0041}', '\u{E0001}', '\u{FE0F}', '\u{E0100}', '\u{034F}', '\u{115F}', '\u{1160}', '\u{3164}', '\u{FFA0}', '\u{200B}', '\u{202E}'] {
        let t = crate::script_panel::sanitize(&format!("session.track('Dr{c}ums')"));
        assert_eq!(t, format!("session.track('Dr\\u{{{:X}}}ums')", c as u32));
    }
    // all that Unicode's DerivedCoreProperties.txt calls Default_Ignorable_Code_Point (ISSUES #1045)
    for r in [
        0xAD..=0xAD, 0x34F..=0x34F, 0x61C..=0x61C, 0x115F..=0x1160, 0x17B4..=0x17B5, 0x180B..=0x180F, 0x200B..=0x200F,
        0x202A..=0x202E, 0x2060..=0x206F, 0x3164..=0x3164, 0xFE00..=0xFE0F, 0xFEFF..=0xFEFF, 0xFFA0..=0xFFA0,
        0xFFF0..=0xFFF8, 0x1BCA0..=0x1BCA3, 0x1D173..=0x1D17A, 0xE0000..=0xE0FFF,
    ] {
        for c in r.filter_map(char::from_u32) {
            assert!(crate::script_panel::hidden(c), "U+{:X}", c as u32);
        }
    }
    let plain = "-- \u{e9}\u{4e2d}\u{1f3b5} \u{ac00}\tok\n";
    assert_eq!(crate::script_panel::sanitize(plain), plain, "letters, signs and emoji stay");
}

/// Ctrl+Enter and Ctrl+Shift+Enter never run a script that is not in sight: with the Script
/// window closed, or behind another tab, they show it first and the next press runs it
/// (ISSUES #947).
#[test]
fn issue947_the_shortcuts_run_only_the_script_in_sight() {
    use crate::workspace::PanelId::Script;
    for m in [ctrl(), ctrl() | Modifiers::SHIFT] {
        for closed in [true, false] {
            let mut h = harness();
            h.app.extra.script_doc.text = "print('ran')".into();
            if closed {
                h.app.ws.layout.remove(Script);
            } else {
                let g = h.app.ws.layout.right.iter_mut().find(|g| g.tabs.contains(&Script)).unwrap();
                g.tabs.push(crate::workspace::PanelId::Markers);
                g.active = g.tabs.len() - 1;
            }
            h.frames(2);
            assert!(!h.app.ws.layout.shows(Script));
            press(&mut h, Key::Enter, m);
            assert!(h.app.extra.script.is_none() && h.app.extra.script_last.is_none(), "nothing ran");
            assert!(h.app.ws.layout.shows(Script), "it is shown");
            press(&mut h, Key::Enter, m);
            until_done(&mut h);
            assert!(h.app.extra.script_last.is_some(), "the next press runs it: {}", h.app.status);
        }
    }
}

/// ISSUES #958: a key held a moment too long is one press: the keyboard's repeats of Ctrl+Enter
/// neither run the script its press only showed (also when the editor got the keys meanwhile) nor
/// run it a second time; the next real press does.
#[test]
fn issue958_a_held_key_is_one_press() {
    use crate::workspace::PanelId::Script;
    let idle = |h: &Harness| h.app.extra.script.is_none() && h.app.extra.script_last.is_none();
    for m in [ctrl(), ctrl() | Modifiers::SHIFT] {
        // (winit says of no press that it is a repeat: egui finds it out from the keys held)
        let down = |h: &mut Harness| h.frames_with(1, vec![egui::Event::ModifiersChanged(m), logical_key(Key::Enter, m, true)]);
        let up = |h: &mut Harness| h.frames_with(1, vec![logical_key(Key::Enter, m, false), egui::Event::ModifiersChanged(Default::default())]);
        for in_editor in [false, true] {
            let mut h = harness();
            h.app.extra.script_doc.text = "print('ran')".into();
            h.app.ws.layout.remove(Script);
            h.frames(2);
            down(&mut h);
            assert!(h.app.ws.layout.shows(Script), "the press shows it");
            h.frames(1);
            if in_editor {
                h.ctx.memory_mut(|x| x.request_focus(editor_id()));
                h.frames(1);
                assert!(focused(&h));
            }
            for k in 0..5 {
                down(&mut h);
                assert!(idle(&h), "repeat {k} (editor {in_editor}) ran a script just shown");
            }
            up(&mut h);
            down(&mut h);
            until_done(&mut h);
            assert!(h.app.extra.script_last.take().is_some(), "the next press runs it (editor {in_editor}): {}", h.app.status);
            for k in 0..5 {
                down(&mut h);
                assert!(idle(&h), "repeat {k} (editor {in_editor}) ran it again");
            }
            up(&mut h);
        }
    }
}

/// ISSUES #963: Ctrl+Enter still held from the press that only showed the Script window runs nothing
/// in the editor either, however its repeat and its release come together in one frame; a real press
/// in that frame does.
#[test]
fn issue963_a_repeat_and_the_release_in_one_frame() {
    use crate::workspace::PanelId::Script;
    let (down, up) = (logical_key(Key::Enter, ctrl(), true), logical_key(Key::Enter, ctrl(), false));
    for in_editor in [true, false] {
        let mut h = harness();
        h.app.extra.script_doc.text = "print('ran')".into();
        h.app.ws.layout.remove(Script);
        h.frames(2);
        h.frames_with(1, vec![egui::Event::ModifiersChanged(ctrl()), down.clone()]);
        assert!(h.app.ws.layout.shows(Script), "the press shows it");
        h.frames(1);
        if in_editor {
            h.ctx.memory_mut(|x| x.request_focus(editor_id()));
            h.frames(1);
            assert!(focused(&h));
        }
        h.frames_with(1, vec![down.clone(), up.clone()]);
        assert!(h.app.extra.script.is_none() && h.app.extra.script_last.is_none(), "a repeat ran a script just shown (editor {in_editor})");
        // held again, its repeat, let go and pressed anew, all at once
        h.frames_with(1, vec![down.clone()]);
        until_done(&mut h);
        assert!(h.app.extra.script_last.take().is_some(), "a press runs it (editor {in_editor}): {}", h.app.status);
        h.frames_with(1, vec![down.clone(), up.clone(), down.clone()]);
        until_done(&mut h);
        assert!(h.app.extra.script_last.take().is_some(), "and so does the next one (editor {in_editor})");
        // the modifier let go first: what is left of the press is nothing to the editor or a button
        let plain = logical_key(Key::Enter, Modifiers::NONE, true);
        let text = doc(&h).text.clone();
        h.frames_with(1, vec![egui::Event::ModifiersChanged(Modifiers::NONE), plain]);
        if !in_editor {
            assert!(h.app.extra.script.is_none() && h.app.extra.script_last.is_none());
            assert_eq!(doc(&h).text, text);
        }
        h.frames_with(1, vec![up.clone()]);
    }
}

/// ISSUES #964 (of #958): the same with the script run by another key, which the keymap takes from
/// egui's own input: held, it runs a script once and never one it only showed.
#[test]
fn issue964_another_key_held_is_one_press() {
    use crate::workspace::PanelId::Script;
    let saved = crate::shortcuts::config();
    let _keys = crate::tests::OnDrop(move || crate::shortcuts::configure(saved.clone()));
    let mut h = harness();
    h.app.set_shortcut("script.run", Some("F5".into()));
    h.app.extra.script_doc.text = "print('ran')".into();
    h.app.ws.layout.remove(Script);
    h.frames(2);
    let key = |h: &mut Harness, down: bool| h.frames_with(1, vec![logical_key(Key::F5, Modifiers::NONE, down)]);
    let idle = |h: &Harness| h.app.extra.script.is_none() && h.app.extra.script_last.is_none();
    key(&mut h, true);
    assert!(h.app.ws.layout.shows(Script), "the press shows it");
    for k in 0..4 {
        key(&mut h, true);
        assert!(idle(&h), "repeat {k} ran a script just shown");
    }
    key(&mut h, false);
    key(&mut h, true);
    until_done(&mut h);
    assert!(h.app.extra.script_last.take().is_some(), "the next press runs it: {}", h.app.status);
    for k in 0..4 {
        key(&mut h, true);
        assert!(idle(&h), "repeat {k} ran it again");
    }
}

/// ISSUES #964 (of #958): Ctrl+Enter let go while another window has the keyboard is never heard of:
/// back in AudioCraft the next press is a press.
#[test]
fn issue964_a_key_let_go_elsewhere_is_let_go() {
    let mut h = harness();
    h.app.extra.script_doc.text = "print('ran')".into();
    let down = |h: &mut Harness| h.frames_with(1, vec![egui::Event::ModifiersChanged(ctrl()), logical_key(Key::Enter, ctrl(), true)]);
    down(&mut h);
    until_done(&mut h);
    assert!(h.app.extra.script_last.take().is_some(), "(the first press runs it)");
    h.frames_with(1, vec![egui::Event::WindowFocused(false)]);
    h.frames_with(1, vec![egui::Event::WindowFocused(true)]);
    down(&mut h);
    until_done(&mut h);
    assert!(h.app.extra.script_last.is_some(), "pressed anew: {}", h.app.status);
}
