//! Scripts, round one (1.3.0): the engine, its limits and sandbox, its one undo step, the
//! assistant's tools, and every example of docs/SCRIPTING.md.

use crate::script::RunOpts;
use crate::session::{Clip, Session};
use crate::tests_app::Harness;
use serde_json::json;
use std::time::{Duration, Instant};

/// The session the docs' examples run on: Drums, Bass, Vocals, Guitar (each with clips, some
/// shorter than a second) and a bus called Reverb.
fn example_session() -> Session {
    let mut s = Session::new("Examples", 48000, 4);
    for (t, name) in s.tracks.iter_mut().zip(["Drums", "Bass", "Vocals", "Guitar"]) {
        t.name = name.into();
    }
    let lens = [[0.5, 2.0, 0.8], [3.0, 1.5, 0.25], [2.5, 0.6, 4.0], [1.2, 0.9, 6.0]];
    for (ti, l) in lens.iter().enumerate() {
        let mut at = 0.0;
        for (k, len) in l.iter().enumerate() {
            let id = s.id();
            let mut c = Clip::test(id, 1, at, *len);
            c.name = format!("{} {}", s.tracks[ti].name, k + 1);
            s.tracks[ti].clips.push(c);
            at += len + 0.5;
        }
    }
    let b = s.add_bus();
    s.tracks[b].name = "Reverb".into();
    s
}

fn harness() -> Harness {
    let mut h = Harness::new(false, true);
    h.app.session = Some(example_session());
    h.app.session_push("Examples");
    h
}

fn opts(name: &str) -> RunOpts {
    RunOpts { name: name.into(), trial: false, seed: 1 }
}

fn run(h: &mut Harness, code: &str) -> crate::script::ScriptReport {
    h.app.run_script_now(code, opts("Test"), "Test")
}

fn sess(h: &Harness) -> &Session {
    h.app.session.as_ref().unwrap()
}

fn labels(h: &Harness) -> Vec<String> {
    h.app.session_hist.iter().take(h.app.session_hist_pos + 1).map(|e| e.0.clone()).collect()
}

/// Ids unique, every track group whole, the counter past every id.
fn check_whole(s: &Session) {
    let mut ids: Vec<u64> = s.tracks.iter().map(|t| t.id).collect();
    ids.extend(s.tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.id)));
    ids.extend(s.track_groups.iter().map(|g| g.id));
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "ids stay unique");
    assert!(ids.last().is_none_or(|m| s.next_id >= *m), "the id counter is past every id");
    for g in &s.track_groups {
        let m = s.group_members(g.id);
        assert!(!m.is_empty(), "no empty group");
        assert_eq!(s.tracks.iter().filter(|t| t.group == Some(g.id)).count(), m.len(), "a group's tracks side by side");
    }
}

/// The ```lua blocks of docs/SCRIPTING.md.
fn doc_examples() -> Vec<String> {
    let mut out = vec![];
    let mut cur: Option<String> = None;
    for line in crate::script::HELP.lines() {
        match (&mut cur, line.trim()) {
            (None, "```lua") => cur = Some(String::new()),
            (Some(c), "```") => {
                out.push(std::mem::take(c));
                cur = None;
            }
            (Some(c), _) => {
                c.push_str(line);
                c.push('\n');
            }
            _ => {}
        }
    }
    out
}

/// Every example of docs/SCRIPTING.md runs without an error, and the four the person asked for
/// do what they say.
#[test]
fn every_example_of_the_docs_runs() {
    let examples = doc_examples();
    assert!(examples.len() >= 10, "the page's examples ({})", examples.len());
    for code in &examples {
        let mut h = harness();
        let r = run(&mut h, code);
        assert!(r.ok && r.error.is_none(), "example failed: {:?} at line {:?}\n{code}", r.error, r.line);
        check_whole(sess(&h));
        let s = sess(&h);
        if code.contains("c.length < 1") {
            for c in s.tracks.iter().flat_map(|t| t.clips.iter()) {
                if c.len < 1.0 {
                    assert!((c.fade_in - c.len / 4.0).abs() < 1e-9 && (c.fade_out - c.len / 4.0).abs() < 1e-9, "short clip faded");
                } else {
                    assert_eq!((c.fade_in, c.fade_out), (0.0, 0.0), "a long clip is not");
                }
            }
        }
        if code.contains("math.randomseed(7)") {
            for c in &s.tracks[0].clips {
                assert!((-6.0..=0.0).contains(&c.gain_db), "gain {}", c.gain_db);
                let p = c.pan_env.first().map(|p| p.1 * 100.0).unwrap_or(99.0);
                assert!((-40.0..=40.0).contains(&p), "pan {p}");
            }
            assert!(s.tracks[0].clips.iter().any(|c| c.gain_db != 0.0));
        }
        if code.contains("\"Melody\"") {
            let g = s.track_groups.iter().find(|g| g.name == "Melody").expect("a Melody group");
            let names: Vec<&str> = s.tracks[s.group_members(g.id)].iter().map(|t| t.name.as_str()).collect();
            assert_eq!(names, ["Vocals", "Guitar"]);
        }
        if code.contains("set_pan_points") {
            let t = s.tracks.iter().find(|t| t.name == "Guitar").unwrap();
            assert!(t.auto.pan_env.len() >= 5, "{:?}", t.auto.pan_env);
            for (k, (time, v)) in t.auto.pan_env.iter().enumerate() {
                assert!((time - 2.0 * k as f64).abs() < 1e-6, "every 2 s");
                assert!((v - if k % 2 == 0 { -0.8 } else { 0.8 }).abs() < 1e-6, "left, right, left...");
            }
        }
    }
    // the page's error example
    let mut h = harness();
    let r = run(&mut h, "session.track(\"Drms\")");
    assert_eq!(r.line, Some(1));
    assert!(r.error.as_deref().is_some_and(|e| e.contains("did you mean 'Drums'")), "{:?}", r.error);
}

/// A script's changes are one undo step named after it; undo takes all of them back, redo puts
/// them in again.
#[test]
fn a_script_is_one_undo_step() {
    let mut h = harness();
    let before = sess(&h).hist_state();
    let n = labels(&h).len();
    let r = h.app.run_script_now(
        "for _, t in session.tracks() do t.volume = -4 end\nsession.track('Bass'):clips()[1].gain = -9\nsession.add_track{name = 'New'}",
        opts("Quieter"),
        "Quieter",
    );
    assert!(r.ok && r.applied, "{r:?}");
    assert!(r.changes.iter().any(|c| c.contains("volume 0.0 \u{2192} -4.0 dB")), "{:?}", r.changes);
    assert_eq!(labels(&h).len(), n + 1, "one step");
    assert_eq!(labels(&h).last().map(String::as_str), Some("Quieter"));
    let after = sess(&h).hist_state();
    let ctx = h.ctx.clone();
    h.app.exec("edit.undo", &ctx).expect("undo");
    assert_eq!(sess(&h).hist_state(), before, "undo takes it all back");
    h.app.exec("edit.redo", &ctx).expect("redo");
    assert_eq!(sess(&h).hist_state(), after, "redo puts it in again");
}

/// An error halfway (after edits) leaves the session as it was, and says on which line.
#[test]
fn an_error_halfway_changes_nothing() {
    let mut h = harness();
    let before = sess(&h).hist_state();
    let n = labels(&h).len();
    let r = run(&mut h, "session.track(1).volume = -10\nsession.track(2):remove()\n\nerror('boom')\n");
    assert!(!r.ok && !r.applied);
    assert!(r.error.as_deref().is_some_and(|e| e.contains("boom")), "{:?}", r.error);
    assert_eq!(r.line, Some(4));
    assert_eq!(sess(&h).hist_state(), before);
    assert_eq!(labels(&h).len(), n, "no step");
    // a wrong field, with its line and a guess
    let r = run(&mut h, "local t = session.track(1)\nt.volum = 3");
    assert_eq!(r.line, Some(2));
    assert!(r.error.as_deref().is_some_and(|e| e.contains("did you mean 'volume'")), "{:?}", r.error);
    let r = run(&mut h, "session.track(1):add_effect('Delayy')");
    assert!(r.error.as_deref().is_some_and(|e| e.contains("did you mean 'Delay'")), "{:?}", r.error);
    assert_eq!(sess(&h).hist_state(), before);
}

/// An endless loop (bare and inside pcall), deep recursion, a memory hog, a huge string, an
/// output flood and too many edits are stopped, and change nothing.
#[test]
fn limits_stop_runaway_scripts() {
    let cases = [
        ("while true do end", "time limit"),
        ("while true do pcall(function() while true do end end) end", "time limit"),
        ("local function f(n) return f(n + 1) + 1 end\nf(1)", "stack"),
        ("local t = {}\nfor i = 1, 1e9 do t[i] = string.rep('x', 4096) .. i end", "memory"),
        ("local s = string.rep('x', 200 * 1024 * 1024)", "memory"),
        ("while true do print(string.rep('y', 1000)) end", "printed more than"),
        ("local t = session.track(1)\nwhile true do t.volume = -1 end", "edits"),
        // a comparison that never returns can't pause: stopped about 250 ms past its slice
        ("table.sort({3, 2, 1, 5, 4}, function(a, b) while true do end end)", "without a pause"),
    ];
    for (code, why) in cases {
        let mut h = harness();
        let before = sess(&h).hist_state();
        let t0 = Instant::now();
        let r = run(&mut h, &format!("session.track(1).name = 'changed'\n{code}"));
        assert!(!r.ok && !r.applied, "{code}: {r:?}");
        let e = r.error.clone().unwrap_or_default();
        assert!(e.to_lowercase().contains(why), "{code}: {e}");
        assert_eq!(sess(&h).hist_state(), before, "{code}: nothing changed");
        assert!(t0.elapsed() < Duration::from_secs(15), "{code}: stopped in time ({:?})", t0.elapsed());
        assert!(h.app.extra.script.is_none());
    }
}

/// Stop ends a running script, even an endless loop inside pcall, and nothing of it is applied.
#[test]
fn stop_ends_a_running_script() {
    for code in ["while true do end", "while true do pcall(function() while true do end end) end"] {
        let mut h = harness();
        let before = sess(&h).hist_state();
        h.app.script_start(&format!("session.track(1).mute = true\n{code}"), opts("Loop"), "Loop".into()).expect("starts");
        for _ in 0..3 {
            assert!(h.app.script_tick(None).is_none(), "still running");
        }
        let ctx = h.ctx.clone();
        h.app.exec("script.stop", &ctx).expect("stops");
        let r = h.app.script_tick(None).expect("ended");
        assert!(r.error.as_deref() == Some("stopped") && !r.applied, "{r:?}");
        assert_eq!(sess(&h).hist_state(), before);
        assert!(h.app.exec("script.stop", &ctx).is_err(), "nothing runs now");
    }
}

/// io, os (but its clock), debug, require, coroutine and code loading are out of reach, and the
/// known escapes fail: getfenv/setfenv, the string metatable, changing the libraries or the API,
/// rawset on a library, the API handles' metatables, coroutine around the interrupt.
#[test]
fn the_sandbox_holds() {
    let mut h = harness();
    let r = run(&mut h, "print(io, debug, require, loadstring, getfenv, setfenv, coroutine, load, dofile, os.execute, os.getenv, os.remove, collectgarbage)");
    assert!(r.ok, "{r:?}");
    assert_eq!(r.output.trim(), ["nil"; 13].join("\t"), "nothing of them reachable");
    let r = run(&mut h, "print(type(os.clock()))");
    assert_eq!(r.output.trim(), "number", "a clock is there");
    for escape in [
        "getmetatable('').__index.rep = nil",
        "string.rep = function() end",
        "math.random = nil",
        "rawset(string, 'x', 1)",
        "setmetatable(string, {})",
        "session.track = nil",
        "getmetatable(session.track(1)).__index = nil",
        "coroutine.wrap(function() end)()",
        "getfenv(1).x = 1",
        "loadstring('return 1')()",
        "require('io')",
        "local f = string.dump",
    ] {
        let r = run(&mut h, escape);
        assert!(!r.ok || r.output.is_empty(), "{escape}: {r:?}");
        if escape != "local f = string.dump" {
            assert!(!r.ok, "{escape} must fail: {r:?}");
        }
    }
    // a bytecode chunk is never loaded: the text is compiled as text
    let r = run(&mut h, "\x1bLua");
    assert!(!r.ok, "{r:?}");
    // each run starts afresh: a global set by one run is gone in the next
    run(&mut h, "x_from_before = 42");
    let r = run(&mut h, "print(x_from_before)");
    assert_eq!(r.output.trim(), "nil");
}

/// A trial run changes nothing and lists what would change.
#[test]
fn a_trial_run_changes_nothing() {
    let mut h = harness();
    let before = sess(&h).hist_state();
    let n = labels(&h).len();
    let r = h.app.run_script_now(
        "session.track('Drums').volume = -6\nsession.clips()[1]:remove()\nsession.group_tracks({session.track(1), session.track(2)}, 'G')",
        RunOpts { name: "Try".into(), trial: true, seed: 0 },
        "Try",
    );
    assert!(r.ok && !r.applied && r.trial, "{r:?}");
    assert_eq!(sess(&h).hist_state(), before, "nothing changed");
    assert_eq!(labels(&h).len(), n);
    let all = r.changes.join("\n");
    assert!(all.contains("track \"Drums\": volume 0.0 \u{2192} -6.0 dB"), "{all}");
    assert!(all.contains("removed") && all.contains("new group \"G\""), "{all}");
}

/// If the person edits the session while a script runs, its result is not applied over their
/// edit: the report says so.
#[test]
fn a_script_never_overwrites_an_edit_made_meanwhile() {
    let mut h = harness();
    h.app.script_start(
        "session.track(1).volume = -12\nlocal t0 = os.clock()\nwhile os.clock() - t0 < 0.1 do end",
        opts("Slow"),
        "Slow".into(),
    )
    .expect("starts");
    assert!(h.app.script_tick(None).is_none(), "still running after one slice");
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[1].name = "Mine".into();
        s.touch();
    }
    h.app.session_push("Rename");
    let r = loop {
        if let Some(r) = h.app.script_tick(None) {
            break r;
        }
    };
    assert!(r.ok && r.stale && !r.applied, "{r:?}");
    assert!(r.output.contains("run it again"));
    assert_eq!(sess(&h).tracks[1].name, "Mine", "the person's edit stays");
    assert_eq!(sess(&h).tracks[0].volume_db, 0.0, "the script's is not applied");
}

/// The assistant's tools: run_script follows the permission levels (a trial run reads, a run
/// edits), asks where the level asks (showing the script's name and code), names its undo step
/// "Assistant: <name>", answers over the server when the script has run (a slice a frame), and
/// script_help gives the API page.
#[test]
fn the_assistants_script_tools() {
    let mut h = harness();
    let ctx = h.ctx.clone();
    let code = "session.track(1).volume = -3";
    h.app.prefs.mcp_confirm = false;
    // read only: a trial runs, a run is refused
    h.app.prefs.mcp_level = 0;
    let trial = h.app.mcp_call("run_script", &json!({"code": code, "name": "Peek", "trial": true}), &ctx).expect("a trial only reads");
    assert_eq!(trial["applied"], false);
    assert!(h.app.mcp_call("run_script", &json!({"code": code, "name": "Do"}), &ctx).is_err(), "a run needs the Edit level");
    assert_eq!(sess(&h).tracks[0].volume_db, 0.0);
    let help = h.app.mcp_call("script_help", &json!({}), &ctx).expect("help reads");
    assert!(help["text"].as_str().is_some_and(|t| t.contains("session.tracks()")));
    // Edit: it runs and is one step named for the assistant
    h.app.prefs.mcp_level = 2;
    let done = h.app.mcp_call("run_script", &json!({"code": code, "name": "Do"}), &ctx).expect("runs");
    assert_eq!(done["applied"], true, "{done}");
    assert_eq!(labels(&h).last().map(String::as_str), Some("Assistant: Do"));
    // the levels that ask show the name and the whole code
    h.app.prefs.mcp_confirm = true;
    h.app.mcp.allow_all = false;
    let msg = json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "run_script", "arguments": {"code": "-- line one\nsession.track(2).mute = true", "name": "Mute Bass"}}});
    let asked = h.app.mcp_waits_for_person(&msg).expect("asks");
    assert!(asked.contains("\"Mute Bass\"") && asked.contains("session.track(2).mute = true"), "{asked}");
    let trial_msg = json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "run_script", "arguments": {"code": "print(1)", "trial": true}}});
    assert!(h.app.mcp_waits_for_person(&trial_msg).is_none(), "a trial run is reading: not asked");
    // over the server: answered when the script has run, frames later (a slice a frame: the
    // window goes on drawing meanwhile)
    h.app.prefs.mcp_confirm = false;
    let msg = json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "run_script", "arguments": {"code": "session.track(2).mute = true\nlocal t0 = os.clock()\nwhile os.clock() - t0 < 0.1 do end", "name": "Mute Bass"}}});
    let (tx, rx) = std::sync::mpsc::channel();
    let old = Instant::now().checked_sub(Duration::from_secs(10)).unwrap();
    h.app.mcp.held.push_back((crate::mcp::McpRequest { msg: msg.clone(), reply: tx, arrived: Instant::now() }, old));
    h.frames(1);
    assert!(rx.try_recv().is_err() && h.app.extra.script.is_some(), "still running after a frame: the window was not held up");
    let mut answer = None;
    for _ in 0..200 {
        h.frames(1);
        if let Ok(a) = rx.try_recv() {
            answer = a;
            break;
        }
    }
    let answer = answer.expect("answered");
    assert!(answer.to_string().contains("\\\"applied\\\":true") || answer.to_string().contains("\"applied\":true"), "{answer}");
    assert!(sess(&h).tracks[1].mute);
    assert_eq!(labels(&h).last().map(String::as_str), Some("Assistant: Mute Bass"));
    // never in a batch (it would hold the window up)
    let (tx, rx) = std::sync::mpsc::channel();
    let batch = json!([msg]);
    h.app.mcp.held.push_back((crate::mcp::McpRequest { msg: batch, reply: tx, arrived: Instant::now() }, old));
    h.frames(2);
    let a = rx.try_recv().expect("answered").expect("a body");
    assert!(a.to_string().contains("not in a batch"), "{a}");
}

/// Every API function, field and method given wrong values (nil, wrong types, NaN, infinity,
/// huge numbers, tables, functions) gives an error or a sane change, never a panic, and leaves
/// ids unique and groups whole.
#[test]
fn bad_arguments_never_panic() {
    let values = [
        "nil", "true", "'x'", "1/0", "0/0", "-1/0", "1e300", "-1e300", "{}", "function() end", "-1", "0", "1e10", "'Drums'",
        "session.track(1)", "string.rep('z', 300)", "{r = 1e9, g = 0/0, b = -5}", "{{0/0, 1}, {1, 1/0}}", "2.5", "{1, 2, 3}",
    ];
    let templates = [
        "session.track(V)", "session.add_track(V)", "session.add_track{name = V, stereo = V, bus = V}", "session.group(V)",
        "session.group_tracks(V, V)", "session.group_tracks({V}, V)", "session.add_marker(V, V)", "session.set_selection(V, V)",
        "session.set_playhead(V)", "session.set_tempo(V)",
        "local t = session.track(1); t.name = V", "local t = session.track(1); t.volume = V", "local t = session.track(1); t.pan = V",
        "local t = session.track(1); t.mute = V", "local t = session.track(1); t.solo = V", "local t = session.track(1); t.color = V",
        "local t = session.track(1); t.group = V", "local t = session.track(1); t.output = V", "local t = session.track(1); t.id = V",
        "local t = session.track(1); t[V] = V", "local t = session.track(1); local x = t[V]", "local t = session.track(1); t:move(V)",
        "local t = session.track(1); t:add_effect(V)", "local t = session.track(1); t:send(V, V, V)",
        "local t = session.track(1); t:set_volume_points(V)", "local t = session.track(1); t:add_volume_point(V, V)",
        "local t = session.track(1); t:set_pan_points(V)", "local t = session.track(1); t:add_pan_point(V, V)",
        "local c = session.clips()[1]; c.name = V", "local c = session.clips()[1]; c.gain = V", "local c = session.clips()[1]; c.pan = V",
        "local c = session.clips()[1]; c.fade_in = V", "local c = session.clips()[1]; c.fade_out = V", "local c = session.clips()[1]; c.mute = V",
        "local c = session.clips()[1]; c.start = V", "local c = session.clips()[1]; c.length = V", "local c = session.clips()[1]; c[V] = V",
        "local c = session.clips()[1]; c:move(V, V)", "local c = session.clips()[1]; c:split(V)", "local c = session.clips()[1]; c:copy(V, V)",
        "local g = session.group_tracks({session.track(1)}, 'G'); g.name = V", "local g = session.group_tracks({session.track(1)}, 'G'); g.color = V",
        "local g = session.group_tracks({session.track(1)}, 'G'); g.folded = V", "local g = session.group_tracks({session.track(1)}, 'G'); g.mute = V",
        "local g = session.group_tracks({session.track(1)}, 'G'); g[V] = V",
        "local e = session.track(1):add_effect('Amplify'); e:set(V, V)", "local e = session.track(1):add_effect('Amplify'); e:get(V)",
        "local e = session.track(1):add_effect('Amplify'); e.mix = V", "local e = session.track(1):add_effect('Amplify'); e.enabled = V",
        "math.random(V, V)", "math.random(V)", "math.randomseed(V)", "print(V)",
    ];
    let mut h = harness();
    let mut runs = 0;
    for t in templates {
        for v in values {
            let code = t.replace('V', v);
            let r = run(&mut h, &code);
            assert!(r.ok || r.error.is_some(), "{code}");
            check_whole(sess(&h));
            runs += 1;
        }
        // now and then a fresh session, so removed tracks and clips are there again
        h.app.session = Some(example_session());
    }
    assert_eq!(runs, templates.len() * values.len());
}

/// Scripts that copy, split, add and group keep every id unique and every group whole.
#[test]
fn ids_stay_unique_and_groups_whole() {
    let mut h = harness();
    let r = run(
        &mut h,
        "for _, c in session.clips() do c:copy(c.finish + 1) end\nfor _, c in session.track(1):clips() do if c.length > 1 then c:split(c.start + 0.5) end end\nlocal a = session.add_track{name = 'A'}\nlocal b = session.add_track{name = 'B'}\nsession.group_tracks({session.track(1), a, b}, 'Mixed')\nsession.track(2).group = 'Mixed'\nb:move(1)",
    );
    assert!(r.ok && r.applied, "{r:?}");
    check_whole(sess(&h));
    assert!(sess(&h).track_groups.iter().any(|g| g.name == "Mixed"));
}

/// A script that edits 5,000 clips: how long it takes (reported) and that it stays well within
/// the time limit.
#[test]
fn a_script_edits_5000_clips_in_time() {
    let mut h = Harness::new(false, true);
    let mut s = Session::new("Many", 48000, 10);
    for ti in 0..10 {
        for k in 0..500 {
            let id = s.id();
            s.tracks[ti].clips.push(Clip::test(id, 1, k as f64 * 2.0, 1.5));
        }
    }
    h.app.session = Some(s);
    h.app.session_push("Many");
    let code = "local n = 0\nfor _, c in session.clips() do\n  c.gain = -3\n  c.fade_in = 0.1\n  c.fade_out = 0.2\n  n += 1\nend\nprint(n)";
    let t0 = Instant::now();
    let r = h.app.run_script_now(code, RunOpts { name: "Many".into(), trial: false, seed: 0 }, "Many");
    let wall = t0.elapsed();
    assert!(r.ok && r.applied, "{r:?}");
    assert_eq!(r.output.trim(), "5000");
    assert!(sess(&h).tracks.iter().flat_map(|t| t.clips.iter()).all(|c| c.gain_db == -3.0 && c.fade_out == 0.2));
    eprintln!("5000 clips, 15000 edits: script time {:?}, with applying {:?}", r.time, wall);
    assert!(r.time < crate::script::TIME_LIMIT, "{:?}", r.time);
}

/// Run `code` a slice at a time as the window does; how it ended and the longest slice (the time
/// the window waited for one frame's part of the script).
fn longest_slice(code: &str) -> (crate::script::ScriptReport, Duration) {
    let s = example_session();
    let mut run = crate::script::ScriptRun::start(&s, code, RunOpts { name: "Slices".into(), trial: true, seed: 0 }).expect("starts");
    let mut longest = Duration::ZERO;
    loop {
        let t0 = Instant::now();
        let step = run.step(crate::script::SLICE);
        longest = longest.max(t0.elapsed());
        if let crate::script::Step::Done(r, _) = step {
            return (r, longest);
        }
    }
}

/// Round one's check (1.4.0): work that stays inside one library call can't pause for the next
/// frame. A sort with a slow comparison and a complicated string pattern are stopped about 250 ms
/// past their slice ("without a pause"), so the window is never held up long; a lying comparison
/// ends; long strings, a concatenation, a sort and a gsub of a usual size still work. The biggest
/// ones take 0.05 to 0.25 s, so a slow computer may reach the limit (GitHub's did, 1.6.0): they
/// end, or are stopped by the limit and nothing else. Every case says how long it held the window.
#[test]
fn library_calls_never_hold_the_window_long() {
    let stopped = [
        ("slow comparison", "local t = {}\nfor i = 1, 20000 do t[i] = (i * 7919) % 20011 end\ntable.sort(t, function(a, b) local x = 0 for k = 1, 300 do x += k end return a < b end)"),
        ("string pattern", "local s = string.rep('a', 5000)\nlocal r = string.find(s, string.rep('a-', 8) .. 'b')"),
        ("pattern in gsub", "local s = string.rep('a', 3000)\nlocal r = string.gsub(s, string.rep('a-', 7) .. 'b', 'x')"),
    ];
    for (what, code) in stopped {
        let (r, longest) = longest_slice(code);
        eprintln!("{what}: held the window {longest:?} ({})", r.error.clone().unwrap_or_else(|| "ran to its end".into()));
        assert!(r.error.as_deref().is_some_and(|e| e.contains("without a pause")), "{what}: {r:?}");
        assert!(longest < Duration::from_millis(1500), "{what}: held {longest:?}");
    }
    let (r, longest) = longest_slice("local t = {}\nfor i = 1, 2000 do t[i] = i end\ntable.sort(t, function(a, b) return true end)");
    eprintln!("lying comparison: held {longest:?} ({:?})", r.error);
    assert!(longest < Duration::from_millis(1500), "a lying comparison ends: {longest:?}");
    assert!(r.error.as_deref().is_some_and(|e| !e.contains("traceback")) && r.line == Some(3), "a short message with its line: {r:?}");
    // a library error's stack trace is cut off; its line comes from the trace
    let (msg, line) = crate::script::error_text(&mlua::Error::RuntimeError("invalid order function for sorting\nstack traceback:\n\t[C]: in function 'sort'\n\t[string \"script\"]:3: in function <[string \"script\"]:1>".into()));
    assert_eq!((msg.as_str(), line), ("invalid order function for sorting", Some(3)));
    // a sort bigger than a million items is refused (it would hold the window past 0.1 s)
    let (r, _) = longest_slice("local t = {}\nfor i = 1, 1000001 do t[i] = i end\ntable.sort(t)");
    assert!(r.error.as_deref().is_some_and(|e| e.contains("at most 1000000")) && r.line == Some(3), "{r:?}");
    let fine = [
        ("sort of 10,000 with a comparison", "local t = {}\nfor i = 1, 10000 do t[i] = (i * 7919) % 10007 end\ntable.sort(t, function(a, b) return a > b end)\nassert(t[1] >= t[2])"),
        ("sort of 100,000, no comparison", "local t = {}\nfor i = 1, 100000 do t[i] = (i * 7919) % 100003 end\ntable.sort(t)\nassert(t[1] <= t[2])"),
        ("long string", "local s = string.rep('x', 40 * 1024 * 1024)\nassert(#s == 40 * 1024 * 1024)"),
        ("concatenation", "local t = {}\nfor i = 1, 200000 do t[i] = 'item' .. i end\nlocal s = table.concat(t, ',')\nassert(#s > 1000000)"),
        ("gsub over 400 KB", "local s = string.rep('ab', 200000)\nlocal r, n = string.gsub(s, 'a', 'c')\nassert(n == 200000)"),
    ];
    for (what, code) in fine {
        let (r, longest) = longest_slice(code);
        eprintln!("{what}: held the window {longest:?} ({})", r.error.clone().unwrap_or_else(|| "ran to its end".into()));
        assert!(r.ok, "{what} still works: {r:?}");
    }
    let big = [
        ("big sort, no comparison", "local t = {}\nfor i = 1, 1000000 do t[i] = (i * 7919) % 1000003 end\ntable.sort(t)\nassert(t[1] <= t[2])"),
        ("sort of 100,000 with a comparison", "local t = {}\nfor i = 1, 100000 do t[i] = (i * 7919) % 100003 end\ntable.sort(t, function(a, b) return a > b end)\nassert(t[1] >= t[2])"),
        ("gsub over 4 MB", "local s = string.rep('ab', 2000000)\nlocal r, n = string.gsub(s, 'a', 'c')\nassert(n == 2000000)"),
    ];
    for (what, code) in big {
        let (r, longest) = longest_slice(code);
        eprintln!("{what}: held the window {longest:?} ({})", r.error.clone().unwrap_or_else(|| "ran to its end".into()));
        let limit = longest >= Duration::from_millis(250) && r.error.as_deref().is_some_and(|e| e.contains("without a pause"));
        assert!(r.ok || limit, "{what} ends or reaches the limit: {r:?}");
        assert!(longest < Duration::from_millis(1500), "{what}: held {longest:?}");
    }
}

/// 1.5.0: every effect an assistant or a script can add (the swapped ones run on craft's effects)
/// works from what came after the swap: a script adds it and sets each of its settings to its
/// top and to its bottom, the assistant's automation tool moves one of its settings, the session
/// renders finite sound, and one undo takes the script's changes back.
#[test]
fn every_effect_works_from_scripts_automation_and_undo() {
    let rate = 48000u32;
    let mut d = crate::audio::AudioData::new(rate, 2, rate as usize / 2);
    for ch in d.ch.iter_mut() {
        for (i, v) in ch.iter_mut().enumerate() {
            *v = 0.3 * (2.0 * std::f32::consts::PI * 220.0 * i as f32 / rate as f32).sin();
        }
    }
    let data = std::sync::Arc::new(d);
    let names = crate::mcp::effect_list();
    assert!(names.len() > 40, "{}", names.len());
    for name in &names {
        for end in ["max", "min"] {
            let mut h = Harness::new(false, true);
            let mut s = Session::new("FX", rate, 1);
            let id = s.id();
            s.tracks[0].clips.push(Clip::test(id, 1, 0.0, 0.5));
            h.app.session = Some(s);
            h.app.session_push("FX");
            let before = h.app.session.as_ref().unwrap().hist_state();
            let code = format!(
                "local e = session.track(1):add_effect({name:?})\nfor _, p in e:params() do e:set(p.name, p.{end}) end\nprint(e.name, #e:params())"
            );
            let r = h.app.run_script_now(&code, RunOpts { name: "FX".into(), trial: false, seed: 0 }, "FX");
            assert!(r.ok && r.applied, "{name} ({end}): {r:?}");
            // the assistant's automation tool on its first automatable setting
            h.app.prefs.mcp_level = 2;
            h.app.prefs.mcp_confirm = false;
            let ctx = h.ctx.clone();
            let auto = h.app.mcp_call("get_automation", &serde_json::json!({"track": 0}), &ctx).expect("reads");
            let mut steps = 1;
            if let Some(p) = auto["automatable"].as_array().and_then(|a| a.iter().find(|p| p["param"].as_str().is_some_and(|k| k.starts_with("fx.")))) {
                let (lo, hi) = (p["min"].as_f64().unwrap_or(0.0), p["max"].as_f64().unwrap_or(1.0));
                let keys = serde_json::json!([[0.0, lo], [0.25, hi], [0.5, lo]]);
                h.app.mcp_call("set_automation", &serde_json::json!({"track": 0, "param": p["param"], "keyframes": keys}), &ctx).unwrap_or_else(|e| panic!("{name}: {e}"));
                steps += 1;
            }
            let s = h.app.session.as_ref().unwrap();
            let mix = s.snapshot(&|_| Some(data.clone()));
            let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
            let heard = crate::tests_review::render_left(&mix, &mut cache, rate, 0.0, 48 * 512);
            assert!(heard.iter().all(|v| v.is_finite()), "{name} ({end}): finite sound");
            // undo takes the automation, then the whole script, back
            for _ in 0..steps {
                h.app.exec("edit.undo", &ctx).expect("undo");
            }
            assert_eq!(h.app.session.as_ref().unwrap().hist_state(), before, "{name} ({end}): one undo per step takes it all back");
        }
    }
}
