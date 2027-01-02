//! Scripts, round one (1.3.0): the engine, its limits and sandbox, its one undo step, the
//! assistant's tools, and every example of docs/SCRIPTING.md.

use crate::script::RunOpts;
use crate::session::{Clip, Marker, Session};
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
    h.app.hold_edit(crate::mcp::McpRequest { msg: msg.clone(), reply: tx, arrived: Instant::now() }, old);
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
    h.app.hold_edit(crate::mcp::McpRequest { msg: batch, reply: tx, arrived: Instant::now() }, old);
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

// ---- cycle 1 of the 1.7.1 fix run (#885-#910): the engine and the assistant's way in

/// An assistant connected to `h`: its messages go into the server's queue, as the HTTP side puts
/// them there.
struct Wire(std::sync::mpsc::Sender<crate::mcp::McpRequest>);

type Answer = std::sync::mpsc::Receiver<Option<serde_json::Value>>;

impl Wire {
    fn new(h: &mut Harness, level: u8, ask: bool) -> Wire {
        let (server, tx) = crate::mcp::McpServer::for_test();
        h.app.mcp.server = Some(server);
        h.app.prefs.mcp_level = level;
        h.app.prefs.mcp_confirm = ask;
        let w = Wire(tx);
        w.service(h);
        w
    }

    fn service(&self, h: &mut Harness) {
        let ctx = h.ctx.clone();
        h.app.mcp_service(&ctx);
    }

    /// Send `msg` as it arrived `ago`, and let the app take it.
    fn send_old(&self, h: &mut Harness, msg: serde_json::Value, ago: Duration) -> Answer {
        let (reply, rx) = std::sync::mpsc::channel();
        let arrived = Instant::now().checked_sub(ago).expect("a time in the past");
        self.0.send(crate::mcp::McpRequest { msg, reply, arrived }).expect("the queue");
        self.service(h);
        rx
    }

    fn call(&self, h: &mut Harness, tool: &str, args: serde_json::Value) -> Answer {
        self.send_old(h, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}), Duration::ZERO)
    }
}

/// The running script to its end, a slice at a time.
fn finish(h: &mut Harness) {
    let t = Instant::now();
    while h.app.extra.script.is_some() {
        h.app.script_tick(None);
        assert!(t.elapsed() < Duration::from_secs(30), "the script ends");
    }
}

/// The answer's text ("" for an answer without a body).
fn text_of(a: &Answer) -> String {
    let v = a.try_recv().expect("answered").unwrap_or_default();
    v.pointer("/result/content/0/text").or_else(|| v.pointer("/error/message")).and_then(|t| t.as_str()).unwrap_or("").to_string()
}

/// ISSUES #885: run_script as a notification (no id), with a null id or without jsonrpc never
/// runs, whether the person is asked about changes or not.
#[test]
fn issue885_a_script_without_an_id_never_runs() {
    for ask in [true, false] {
        let mut h = harness();
        let w = Wire::new(&mut h, 2, ask);
        let call = json!({"name": "run_script", "arguments": {"code": "for _, t in session.tracks() do t:remove() end"}});
        for msg in [
            json!({"jsonrpc": "2.0", "method": "tools/call", "params": call}),
            json!({"jsonrpc": "2.0", "id": null, "method": "tools/call", "params": call}),
            json!({"jsonrpc": "2.0", "id": 1.5, "method": "tools/call", "params": call}),
            json!([{"jsonrpc": "2.0", "method": "tools/call", "params": call}]),
        ] {
            let a = w.send_old(&mut h, msg.clone(), Duration::ZERO);
            finish(&mut h);
            h.app.mcp.pending.clear();
            assert_eq!(sess(&h).tracks.len(), 5, "nothing ran (ask: {ask}): {msg}");
            assert_eq!(labels(&h).last().map(String::as_str), Some("Examples"), "{msg}");
            if msg.is_object() && msg.get("id").is_none() {
                assert!(matches!(a.try_recv(), Ok(None)), "a notification gets no answer");
            }
        }
        let bad = w.send_old(&mut h, json!({"id": 3, "method": "tools/call", "params": call}), Duration::ZERO);
        if ask {
            let ctx = h.ctx.clone();
            h.app.mcp_decide(1, &ctx);
        }
        finish(&mut h);
        assert!(text_of(&bad).contains("jsonrpc"), "refused");
        assert_eq!(sess(&h).tracks.len(), 5);
    }
}

/// ISSUES #886: Allow for the Script window's own text shows that text, and allows it alone: a
/// text put there meanwhile does not run. For run_script (code left out or null) and for the
/// script.run command.
#[test]
fn issue886_allow_is_for_the_text_that_was_shown() {
    for (tool, args) in [("run_script", json!({})), ("run_script", json!({"code": null})), ("run_command", json!({"id": "script.run"}))] {
        let mut h = harness();
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let doc = &mut h.app.extra.script_doc;
        doc.text = "session.track(1).volume = -3".into();
        doc.version += 1;
        let a = w.call(&mut h, tool, args.clone());
        let shown = h.app.mcp.pending.front().expect("asked").what.clone();
        assert!(shown.contains("session.track(1).volume = -3"), "{tool}: the text is shown: {shown}");
        h.app.extra.script_doc.text = "session.track(1):remove()".into();
        h.app.mcp_decide(1, &ctx);
        finish(&mut h);
        assert_eq!(sess(&h).tracks.len(), 5, "{tool}: another text never runs");
        assert!(text_of(&a).contains("changed while the person was asked"));
        // the same text: it runs
        h.app.extra.script_doc.text = "session.track(1).volume = -3".into();
        let _a = w.call(&mut h, tool, args);
        h.app.mcp_decide(1, &ctx);
        finish(&mut h);
        assert_eq!(sess(&h).tracks[0].volume_db, -3.0, "{tool}");
    }
}

/// ISSUES #887: a trial needs no permission, so its code never replaces the window's text, unless
/// the assistant may write there without asking.
#[test]
fn issue887_a_trial_leaves_the_window_alone() {
    for (level, ask, writes) in [(0, false, false), (1, false, false), (2, true, false), (2, false, true)] {
        let mut h = harness();
        let w = Wire::new(&mut h, level, ask);
        h.app.extra.script_doc.text = "-- mine".into();
        h.app.extra.script_doc.saved_text = "-- mine".into();
        let a = w.call(&mut h, "run_script", json!({"code": "print(#session.tracks())", "trial": true}));
        assert!(h.app.mcp.pending.is_empty(), "a trial never asks");
        finish(&mut h);
        assert!(text_of(&a).contains("5"), "the trial ran");
        let text = h.app.extra.script_doc.text.clone();
        assert_eq!(text != "-- mine", writes, "level {level}, ask {ask}: {text}");
        assert!(h.app.extra.script_doc.pending.is_none());
    }
}

/// ISSUES #888: a colour (or a point) table with an `__index` of the script's own is read raw: its
/// function never runs inside AudioCraft's, where it crashed the app or looped for ever.
#[test]
fn issue888_metamethods_never_run_inside_the_api() {
    let mut h = harness();
    for body in ["return session.tempo()", "while true do end"] {
        let odd = format!("setmetatable({{}}, {{__index = function() {body} end}})");
        for set in [
            format!("session.group_tracks({{session.track(1)}}).color = {odd}"),
            format!("session.track(1).color = {odd}"),
            format!("session.track(1):set_volume_points({{{odd}}})"),
        ] {
            let r = run(&mut h, &set);
            assert!(!r.ok && r.time < Duration::from_millis(200), "{set}: {r:?}");
            assert!(r.error.as_deref().is_some_and(|e| e.contains("must be a number")), "{set}: {r:?}");
        }
    }
    let r = run(&mut h, "session.track(1).color = {r = 1, g = 2, b = 3}\nsession.track(2).color = {4, 5, 6}\nsession.group_tracks({session.track(3)}).color = {7, 8, 9}");
    assert!(r.ok, "{r:?}");
    assert_eq!((sess(&h).tracks[0].color, sess(&h).tracks[1].color, sess(&h).track_groups[0].color), ([1, 2, 3], [4, 5, 6], [7, 8, 9]));
}

/// ISSUES #889: a script that only reads leaves the playhead where playback took it, the
/// selection where the person put it, and History (the last step's name, Redo) alone. One that
/// sets the playhead moves it, without an undo step.
#[test]
fn issue889_a_reading_script_changes_nothing_while_playing() {
    let mut h = harness();
    run(&mut h, "session.track(1).volume = -6");
    h.app.undo();
    let steps = h.app.session_hist.len();
    let (at, rev) = (labels(&h), sess(&h).revision);
    let play = |h: &mut Harness, code: &str| {
        h.app.script_start(code, opts("Reader"), "Reader".into()).map_err(|r| r.error).expect("starts");
        let s = h.app.session.as_mut().unwrap();
        (s.cursor, s.selection) = (12.5, Some((1.0, 2.0)));
        finish(h);
        h.app.extra.script_last.clone().expect("a report")
    };
    let r = play(&mut h, "for _, t in session.tracks() do print(t.name) end");
    assert!(r.ok && !r.applied && r.changes.is_empty(), "{r:?}");
    assert_eq!((sess(&h).cursor, sess(&h).selection), (12.5, Some((1.0, 2.0))), "the playhead and the selection stay");
    assert_eq!((labels(&h), h.app.session_hist.len(), sess(&h).revision), (at.clone(), steps, rev), "History and Redo stay");
    let r = play(&mut h, "session.set_playhead(3)");
    assert!(r.ok && r.applied && !r.undo_step, "{r:?}");
    assert_eq!((sess(&h).cursor, sess(&h).selection), (3.0, Some((1.0, 2.0))), "only what the script set");
    assert_eq!((labels(&h), h.app.session_hist.len()), (at, steps), "a view is no step");
    h.app.redo();
    assert_eq!(sess(&h).tracks[0].volume_db, -6.0, "Redo still works");
}

/// ISSUES #1043: a script that sets the playhead or the selection moves it back to where it was at the start
/// too, and says so.
#[test]
fn issue1043_a_view_set_to_where_it_was_is_set() {
    let mut h = harness();
    for (code, want, said) in [
        ("session.set_playhead(0)", (0.0, Some((1.0, 2.0))), "playhead at 0.000 s"),
        ("session.set_selection(4, 5)", (12.5, Some((4.0, 5.0))), "selection 4.000-5.000 s"),
    ] {
        let s = h.app.session.as_mut().unwrap();
        (s.cursor, s.selection) = (0.0, Some((4.0, 5.0)));
        h.app.script_start(code, opts("Back"), "Back".into()).map_err(|r| r.error).expect("starts");
        let s = h.app.session.as_mut().unwrap();
        (s.cursor, s.selection) = (12.5, Some((1.0, 2.0)));
        finish(&mut h);
        let r = h.app.extra.script_last.clone().expect("a report");
        assert_eq!((sess(&h).cursor, sess(&h).selection), want, "{code}");
        assert!(r.ok && r.applied && !r.undo_step && r.changes == [said], "{code}: {r:?}");
    }
}

/// ISSUES #890, #891, #898: no single library call or message of a script holds the window: a
/// very long name is not compared with every name, plain searches take time that grows with the
/// text only, a long pattern set is refused, and an error's text is short.
#[test]
fn issue890_891_898_long_texts_never_hold_the_window() {
    for (what, code, want) in [
        ("a long name", "session.track(1):add_effect(string.rep('a', 30000000))", "no effect is called 'aaa"),
        ("a long setting", "session.track(1):add_effect('Delay'):set(string.rep('x', 20000000), 1)", "has no setting 'xxx"),
        ("a long field", "print(session.track(1)[string.rep('y', 20000000)])", "a track has no 'yyy"),
        ("a long error", "error(string.rep('x', 8000000))", "xxx"),
        ("a pattern set", "string.find(string.rep('a', 20000000), '[' .. string.rep('b', 1000000) .. ']+$')", "with a [set]"),
    ] {
        let t = Instant::now();
        let (r, longest) = longest_slice(code);
        let e = r.error.clone().unwrap_or_default();
        assert!(e.contains(want) && e.chars().count() < crate::script::ERROR_LIMIT + 50, "{what}: {} characters: {}", e.len(), e.chars().take(200).collect::<String>());
        assert!(longest < Duration::from_millis(1500) && t.elapsed() < Duration::from_secs(5), "{what}: held {longest:?}");
    }
    for (what, code) in [
        ("plain find", "assert(string.find(string.rep('a', 20000000), string.rep('a', 10000000) .. 'b', 1, true) == nil)"),
        ("find without specials", "assert((string.rep('a', 20000000)):find(string.rep('a', 10000000) .. 'b') == nil)"),
        ("split", "assert(#string.split(string.rep('a', 20000000), string.rep('a', 5000000) .. 'b' .. string.rep('a', 5000000)) == 1)"),
    ] {
        let (r, longest) = longest_slice(code);
        assert!(r.ok && longest < Duration::from_millis(1500), "{what}: held {longest:?}: {:?}", r.error);
    }
}

/// The searches that run here give what Luau's own give (ISSUES #891).
#[test]
fn issue891_searches_give_luaus_results() {
    let mut h = harness();
    let r = run(
        &mut h,
        r#"
        local function same(a, b) assert(#a == #b, #a .. " / " .. #b); for i = 1, #a do assert(a[i] == b[i], tostring(a[i]) .. " / " .. tostring(b[i])) end end
        same({("hello world"):find("wor")}, {7, 9})
        same({("hello"):find("l", 1, true)}, {3, 3})
        same({("hello"):find("l", 4)}, {4, 4})
        same({("hello"):find("l", -2)}, {4, 4})
        same({("hello"):find("h", -99)}, {1, 1})
        same({("hello"):find("")}, {1, 0})
        same({("hello"):find("", 6)}, {6, 5})
        same({("a.b"):find(".", 1, true)}, {2, 2})
        same({("a.b"):find(".")}, {1, 1})
        same({("x=12"):find("(%w)=(%d+)")}, {1, 4, "x", "12"})
        same({("a\0b"):find("\0", 1, true)}, {2, 2})
        assert(("hello"):find("z") == nil and ("hello"):find("", 9) == nil and ("hello"):find("l", 9, true) == nil)
        same(string.split("a, b, , c", ", "), {"a", "b", "", "c"})
        same(string.split("aaaa", "aa"), {"", "", ""})
        same(string.split("abc", ""), {"a", "b", "c"})
        same(string.split("a,b"), {"a", "b"})
        same(string.split("abc", "abcd"), {"abc"})
        same({string.gsub("a-b-c", "-", "+")}, {"a+b+c", 2})
        assert(("key = value"):match("^(%w+)") == "key")
        local n = 0
        for w in ("one two three"):gmatch("%a+") do n += 1 end
        assert(n == 3)
        assert(not pcall(string.find, "a", {}) and not pcall(string.find, "a", "a", {}) and not pcall(string.gsub, "a"))
        "#,
    );
    assert!(r.ok, "{r:?}");
}

/// ISSUES #892: the clips a script copies and splits off have a memory limit of their own, and
/// past it nothing is applied.
#[test]
fn issue892_copied_clips_have_a_memory_limit() {
    for how in ["c:copy(i)", "c = c:split(c.start + 0.01)"] {
        let mut h = harness();
        {
            let c = &mut h.app.session.as_mut().unwrap().tracks[0].clips[1];
            c.env = (0..20_000).map(|i| (i as f64 * 1e-4, -6.0)).collect();
            c.curves.env_h = vec![Default::default(); 20_000];
        }
        h.app.session_push("Points");
        let r = run(&mut h, &format!("local c = session.track(1):clips()[2]\nfor i = 1, 19999 do {how} end"));
        assert!(r.error.as_deref().is_some_and(|e| e.contains("clips it added need more than 64 MB")), "{how}: {r:?}");
        assert_eq!(sess(&h).tracks[0].clips.len(), 3, "nothing applied");
    }
}

/// ISSUES #892: a hundred or so copies of a clip with many keyframes are past the limit already (the
/// test above, without the limit, would need many GB before it failed).
#[test]
fn issue892_a_few_big_copies_reach_the_limit() {
    for how in ["c:copy(i)", "c = c:split(c.start + 0.01)"] {
        let mut h = harness();
        {
            let c = &mut h.app.session.as_mut().unwrap().tracks[0].clips[1];
            c.env = (0..20_000).map(|i| (i as f64 * 1e-4, -6.0)).collect();
            c.curves.env_h = vec![Default::default(); 20_000];
        }
        let r = run(&mut h, &format!("local c = session.track(1):clips()[2]\nfor i = 1, 150 do {how} end"));
        assert!(!r.ok && r.error.as_deref().is_some_and(|e| e.contains("clips it added need more than 64 MB")), "{how}: {r:?}");
        assert_eq!(sess(&h).tracks[0].clips.len(), 3, "nothing applied");
    }
}

/// ISSUES #890, #891: the same calls with texts small enough that, without their fixes, each ends
/// some seconds late (the test above would run for hours instead of failing); and a `[set]` that
/// holds the text's own letter, which Luau reads to its end for each one without a pause.
#[test]
fn issue890_891_one_call_is_short_at_smaller_sizes() {
    for (what, code) in [
        ("a long name", "pcall(function() session.track(1):add_effect(string.rep('a', 1500000)) end)"),
        ("plain find", "string.find(string.rep('a', 1000000), string.rep('a', 500000) .. 'b', 1, true)"),
        ("split", "string.split(string.rep('a', 2000000), string.rep('a', 500000) .. 'b' .. string.rep('a', 500000))"),
        ("a set", "pcall(function() string.find(string.rep('a', 30000), '[' .. string.rep('b', 1000000) .. 'a]+$') end)"),
    ] {
        let (_, longest) = longest_slice(code);
        eprintln!("{what}: held {longest:?}");
        assert!(longest < Duration::from_millis(1500), "{what}: held {longest:?}");
    }
}

/// ISSUES #893: a limit's error caught by `pcall` is still the end: nothing is applied.
#[test]
fn issue893_a_caught_limit_still_stops_the_script() {
    let mut h = harness();
    let r = run(&mut h, "session.track(1).volume = -20\npcall(print, string.rep('x', 70000))");
    assert!(!r.ok && r.error.as_deref().is_some_and(|e| e.contains("printed more than")), "{r:?}");
    assert_eq!(sess(&h).tracks[0].volume_db, 0.0, "a limit changes nothing");
    assert_eq!(labels(&h).last().map(String::as_str), Some("Examples"));
}

/// ISSUES #894: the selected track is the same track after a script moved or removed others; one
/// that is gone hands over to its neighbour.
#[test]
fn issue894_the_same_track_stays_selected() {
    let mut h = harness();
    let selected = |h: &Harness| sess(h).tracks[sess(h).selected_track].name.clone();
    h.app.session.as_mut().unwrap().selected_track = 2;
    assert!(run(&mut h, "session.track(1):remove()").ok);
    assert_eq!(selected(&h), "Vocals");
    assert!(run(&mut h, "session.track('Vocals'):move(1)").ok);
    assert_eq!(selected(&h), "Vocals");
    assert!(run(&mut h, "session.track('Vocals'):remove()").ok);
    assert_eq!(selected(&h), "Bass", "the one now at its place");
}

/// ISSUES #895: a script whose request was given up (the client was told 504 and may send it
/// again) is never applied, still running or just ended.
#[test]
fn issue895_a_late_script_is_never_applied() {
    for code in ["session.track(1).volume = -9", "local n = 0\nwhile true do n += 1 end"] {
        let mut h = harness();
        let w = Wire::new(&mut h, 2, false);
        let a = w.call(&mut h, "run_script", json!({"code": code}));
        let r = h.app.extra.script.as_mut().expect("running").reply.as_mut().expect("for the assistant");
        r.arrived = Instant::now().checked_sub(crate::mcp::REPLY_WAIT).unwrap();
        finish(&mut h);
        assert!(text_of(&a).contains("stopped waiting"), "said");
        assert_eq!(sess(&h).tracks[0].volume_db, 0.0, "not applied");
        assert_eq!(labels(&h).last().map(String::as_str), Some("Examples"));
    }
}

/// ISSUES #895: the time counts from when the request came in, not from when its script started: one
/// allowed late (or held while the person dragged) is given up while its script runs.
#[test]
fn issue895_the_wait_counts_from_the_request() {
    let mut h = harness();
    let w = Wire::new(&mut h, 2, false);
    let code = "session.track(1).volume = -9\nlocal t0 = os.clock()\nwhile os.clock() - t0 < 2 do end";
    let a = w.send_old(&mut h, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "run_script", "arguments": {"code": code}}}), crate::mcp::REPLY_WAIT - Duration::from_millis(1000));
    assert!(h.app.extra.script.is_some(), "it starts in time");
    finish(&mut h);
    assert!(text_of(&a).contains("stopped waiting"), "said");
    assert_eq!(sess(&h).tracks[0].volume_db, 0.0, "not applied");
}

/// ISSUES #896: run_script passes the gate of every other tool: unknown arguments, a Save Changes
/// question, a window waiting for the person, the level, and the rate limit.
#[test]
fn issue896_run_script_passes_the_same_gate() {
    let mut h = harness();
    let w = Wire::new(&mut h, 2, false);
    let edit = json!({"code": "session.track(1).volume = -9"});
    let refused = |h: &mut Harness, args: serde_json::Value, why: &str| {
        let a = w.call(h, "run_script", args);
        assert!(h.app.extra.script.is_none(), "{why}: nothing started");
        let t = text_of(&a);
        assert!(t.contains(why), "{why}: {t}");
    };
    refused(&mut h, json!({"code": "print(1)", "pad": "x"}), "takes no argument pad");
    refused(&mut h, json!(["print(1)"]), "arguments must be an object");
    h.app.dialog = Some(crate::app::Dialog::Gain { db: 0.0 });
    refused(&mut h, edit.clone(), "waiting for the person");
    h.app.dialog = None;
    h.app.closing = true;
    refused(&mut h, edit.clone(), "Save Changes");
    h.app.closing = false;
    h.app.prefs.mcp_level = 1;
    refused(&mut h, edit.clone(), "permission");
    h.app.prefs.mcp_level = 2;
    h.app.prefs.mcp_rate_per_min = 3;
    h.app.mcp.calls.clear();
    for _ in 0..3 {
        let _a = w.call(&mut h, "run_script", json!({"code": "print(1)", "trial": true}));
        finish(&mut h);
    }
    refused(&mut h, edit, "too many requests");
}

/// ISSUES #897: the Allow window shows the code, the name and every other text as they will run:
/// what is invisible or turns the reading direction is made visible, and a name is one short line.
#[test]
fn issue897_the_allow_window_shows_what_runs() {
    let mut h = harness();
    let w = Wire::new(&mut h, 2, true);
    let shown = |h: &mut Harness, tool: &str, args: serde_json::Value| {
        let _a = w.call(h, tool, args);
        let what = h.app.mcp.pending.pop_front().expect("asked").what;
        assert!(!what.chars().any(crate::script_panel::hidden), "{tool}: {what:?}");
        what
    };
    let long = format!("Tidy\n\u{202E}{}", "n".repeat(200));
    let what = shown(&mut h, "run_script", json!({"code": "--\u{202E} x\nsession.track(1):remove()", "name": long}));
    assert!(what.contains("\\u{202E}"), "{what}");
    let first = what.lines().next().unwrap();
    assert!(first.contains("Tidynnn") && first.len() < 120, "a name of one short line: {first}");
    shown(&mut h, "write_script", json!({"text": "print('\u{200B}')", "version": 0}));
    // (the name it gives the window's script: ISSUES #1044)
    let what = shown(&mut h, "write_script", json!({"text": "print(1)", "version": 0, "name": "Ver\u{200B}se\u{1BCA0}"}));
    assert!(what.lines().next().unwrap().contains("\"Verse\""), "{what}");
    let what = shown(&mut h, "set_track", json!({"track": 0, "name": "A\nB\u{2066}"}));
    assert_eq!(what.lines().count(), 1, "{what}");
}

/// ISSUES #936: a batch that runs a script (its own text, or the window's, by the tool or by the
/// command) is refused before the person is asked: an earlier call of it could write another text
/// into the window than the one shown. Alone, each still works.
#[test]
fn issue936_no_batch_runs_a_script() {
    let call = |id: u32, tool: &str, args: serde_json::Value| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": tool, "arguments": args}});
    for ask in [true, false] {
        for run in [("run_command", json!({"id": "script.run"})), ("run_command", json!({"id": "script.trial"})), ("run_script", json!({})), ("run_script", json!({"code": "session.track(1):remove()"}))] {
            let mut h = harness();
            let w = Wire::new(&mut h, 2, ask);
            h.app.extra.script_doc.text = "session.track(1).volume = -3".into();
            let version = h.app.extra.script_doc.version;
            let write = call(1, "write_script", json!({"text": "session.track(1):remove()", "version": version}));
            let a = w.send_old(&mut h, json!([write, call(2, run.0, run.1.clone())]), Duration::ZERO);
            assert!(h.app.mcp.pending.is_empty(), "{run:?}: the person is not asked");
            finish(&mut h);
            let got = a.try_recv().expect("answered at once").unwrap();
            assert!(got.to_string().contains("alone, not in a batch"), "{run:?}: {got}");
            assert_eq!(sess(&h).tracks.len(), 5, "{run:?}: nothing ran");
            assert_eq!(h.app.extra.script_doc.text, "session.track(1).volume = -3", "and nothing was written");
        }
    }
    let mut h = harness();
    let w = Wire::new(&mut h, 2, true);
    h.app.extra.script_doc.text = "session.track(1).volume = -3".into();
    let _a = w.call(&mut h, "run_command", json!({"id": "script.run"}));
    let ctx = h.ctx.clone();
    h.app.mcp_decide(1, &ctx);
    finish(&mut h);
    assert_eq!(sess(&h).tracks[0].volume_db, -3.0, "alone it runs");
}

/// ISSUES #937, #938: names that came with a session, and every text and key inside a list or an
/// object, show in the Allow window and in the log with what is invisible made visible, a call on
/// one line.
#[test]
fn issue937_938_no_text_hides_in_the_allow_window() {
    const ODD: &str = "A\u{202E}B\u{200B}";
    let mut h = harness();
    let w = Wire::new(&mut h, 2, true);
    {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].name = ODD.into();
        s.tracks[0].clips[0].name = format!("{ODD}\nx");
        s.tracks[0].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Plugin { id: "clap:x".into(), name: ODD.into(), params: vec![], state: None })];
        h.app.extra.script_doc.name = ODD.into();
        h.app.extra.script_doc.text = "print(1)".into();
    }
    for (tool, args, lines) in [
        ("remove_track", json!({"track": 0}), 1),
        ("set_clip", json!({"track": 0, "clip": 0, "gain_db": -3.0}), 1),
        ("remove_effect", json!({"track": 0, "slot": 0}), 1),
        ("run_script", json!({}), 2),
        ("set_automation", json!({"track": 0, "param": "volume", "keyframes": [{"seconds": 0, "value": -60, ODD: 1}, {"seconds": 1, "value": 0, "x": [ODD]}]}), 1),
        ("set_track", json!({"track": 0, ODD: 1}), 1),
        ("run_command", json!({"id": "script.run"}), 3),
    ] {
        let _a = w.call(&mut h, tool, args.clone());
        let what = h.app.mcp.pending.pop_front().unwrap_or_else(|| panic!("{tool}: asked")).what;
        assert!(!what.chars().any(crate::script_panel::hidden), "{tool}: {what:?}");
        assert!(what.contains("\\u{202E}"), "{tool}: shown as it is: {what:?}");
        assert_eq!(what.lines().count(), lines, "{tool}: {what:?}");
    }
    let _a = w.call(&mut h, ODD, json!({}));
    let log = h.app.mcp.log.iter().cloned().collect::<Vec<_>>().join("|");
    assert!(log.contains("unknown tool A") && !log.chars().any(crate::script_panel::hidden), "{log:?}");
}

/// ISSUES #899: a group or a bus given as itself is that very one, whatever others are called.
#[test]
fn issue899_groups_and_busses_go_by_themselves() {
    let mut h = harness();
    let r = run(
        &mut h,
        "local a = session.group_tracks({session.track(1)}, 'Same')\nlocal b = session.group_tracks({session.track(2)}, 'Same')\nsession.track('Guitar').group = b\nassert(session.track('Guitar').group == b)\nsession.track('Guitar').group = nil\nassert(session.track('Guitar').group == nil)\nsession.track('Guitar').group = b\nassert(not pcall(function() session.track(1).group = session.track(2) end))",
    );
    assert!(r.ok, "{r:?}");
    let s = sess(&h);
    let g = |n: &str| s.tracks.iter().find(|t| t.name == n).unwrap().group;
    assert!(g("Guitar").is_some() && g("Guitar") == g("Bass") && g("Guitar") != g("Drums"));
    check_whole(s);
    let r = run(&mut h, "local b = session.add_track({name = 'Reverb', bus = true})\nsession.track('Drums'):send(b, -6)\nlocal n = session.add_track({name = 'None', bus = true})\nsession.track('Bass'):send(n)");
    assert!(r.ok, "{r:?}");
    let s = sess(&h);
    let target = |n: &str| s.tracks.iter().find(|t| t.name == n).map(|t| (t.send.on, t.send.target.clone())).unwrap();
    let bus = |k: usize| crate::session::Session::bus_name_for(s.tracks.iter().filter(|t| t.bus).nth(k).unwrap().id);
    assert_eq!(target("Drums"), (true, bus(1)), "the second Reverb");
    assert_eq!(target("Bass"), (true, bus(2)), "a bus called None");
}

/// ISSUES #904: one more automation point leaves the other keyframes' curves and holds as they
/// are, also in an envelope of more than 2000 points; one at the same time takes the new value.
#[test]
fn issue904_a_new_point_keeps_the_curves() {
    use crate::curves::{Interp, set_interp};
    let mut h = harness();
    {
        let t = &mut h.app.session.as_mut().unwrap().tracks[0];
        t.vol_env = vec![(0.0, 0.0), (5.0, -6.0), (10.0, -12.0)];
        t.auto.vol_h = vec![Default::default(); 3];
        set_interp(&t.vol_env.clone(), &mut t.auto.vol_h, 0, Interp::Bezier);
        set_interp(&t.vol_env.clone(), &mut t.auto.vol_h, 1, Interp::Hold);
        t.auto.pan_env = (0..2500).map(|i| (i as f64, 0.5)).collect();
        t.auto.pan_h = vec![Default::default(); 2500];
    }
    h.app.session_push("Curves");
    let before = sess(&h).tracks[0].auto.vol_h.clone();
    let r = run(&mut h, "local t = session.track(1)\nt:add_volume_point(30, -6)\nt:add_volume_point(10, -20)\nt:add_pan_point(7.5, -100)");
    assert!(r.ok, "{r:?}");
    let t = &sess(&h).tracks[0];
    assert_eq!(t.vol_env, [(0.0, 0.0), (5.0, -6.0), (10.0, -20.0), (30.0, -6.0)]);
    assert_eq!(t.auto.vol_h[..3], before[..], "the curve and the hold stay");
    assert_eq!((t.auto.vol_h[0].interp(), t.auto.vol_h[1].interp()), (Interp::Bezier, Interp::Hold));
    assert_eq!((t.auto.pan_env.len(), t.auto.pan_h.len()), (2501, 2501));
    assert!(t.auto.pan_env.contains(&(7.5, -1.0)));
    let r = run(&mut h, "session.track(1):add_volume_point(-1, 0)");
    assert!(!r.ok, "a time before the start is refused");
}

/// ISSUES #904: a point after the last one leaves a drawn curve and a held step as they are (as
/// reported: a small envelope, nothing else in the script).
#[test]
fn issue904_one_point_straightens_nothing() {
    use crate::curves::{Interp, set_interp};
    let mut h = harness();
    {
        let t = &mut h.app.session.as_mut().unwrap().tracks[0];
        t.vol_env = vec![(0.0, 0.0), (5.0, -6.0), (10.0, -12.0)];
        t.auto.vol_h = vec![Default::default(); 3];
        set_interp(&t.vol_env.clone(), &mut t.auto.vol_h, 0, Interp::Bezier);
        set_interp(&t.vol_env.clone(), &mut t.auto.vol_h, 1, Interp::Hold);
    }
    let before = sess(&h).tracks[0].auto.vol_h.clone();
    let r = run(&mut h, "session.track(1):add_volume_point(30, -6)");
    assert!(r.ok, "{r:?}");
    let t = &sess(&h).tracks[0];
    assert_eq!(t.vol_env.len(), 4);
    assert_eq!(t.auto.vol_h[..3], before[..], "the curve and the hold stay");
}

/// ISSUES #906, #907, #908: what is picked by place is let go when the places change: keyframes
/// after a script, rack effects after an assistant (or the Group Tracks command, or an undo of it)
/// moved the tracks; and set_track with a group answers with the track's new index.
#[test]
fn issue906_907_908_picks_and_answers_follow_the_tracks() {
    use crate::rack::RackTarget;
    let mut h = harness();
    h.app.multi_drag.key_sel.idx = vec![2];
    assert!(run(&mut h, "session.track(1):set_volume_points({{0, 0}, {1, -3}, {2, -6}})").ok);
    assert!(h.app.multi_drag.key_sel.idx.is_empty(), "no keyframe the person never picked is selected");

    let w = Wire::new(&mut h, 2, false);
    let pick = |h: &mut Harness| h.app.extra.rack_picked = (Some(RackTarget::Track(1)), vec![0, 1]);
    let picked = |h: &Harness| h.app.extra.rack_picked.0.is_some();
    // Drums and Bass in a group: Guitar (track 3) goes in after them, to track 2
    assert!(run(&mut h, "session.group_tracks({session.track(1), session.track(2)}, 'Rhythm')").ok);
    pick(&mut h);
    let a = text_of(&w.call(&mut h, "set_track", json!({"track": 0, "mute": true})));
    assert!(picked(&h) && !a.contains("moved"), "nothing moved: {a}");
    let a = text_of(&w.call(&mut h, "set_track", json!({"track": 3, "group": "Rhythm"})));
    assert!(a.contains("it is track 2 now"), "{a}");
    assert_eq!(sess(&h).tracks[2].name, "Guitar");
    assert!(!picked(&h), "the picks are let go");
    pick(&mut h);
    h.app.undo();
    assert!(!picked(&h), "an undo that moves the tracks back too");
    // the command: tracks 1 and 5 come together
    let ids = [sess(&h).tracks[0].id, sess(&h).tracks[4].id];
    h.app.session.as_mut().unwrap().picked_tracks = ids.to_vec();
    pick(&mut h);
    h.run("track.group").expect("groups");
    assert!(!picked(&h), "Group Tracks too");
}

/// ISSUES #909: run_script is announced as what it is: it can delete, and twice is not once.
#[test]
fn issue909_run_script_is_announced_truthfully() {
    let mut h = harness();
    let w = Wire::new(&mut h, 2, false);
    let a = w.send_old(&mut h, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), Duration::ZERO);
    let v = a.try_recv().expect("answered").expect("a body");
    let tool = v.pointer("/result/tools").and_then(|t| t.as_array()).and_then(|t| t.iter().find(|t| t["name"] == "run_script")).expect("listed").clone();
    assert_eq!((&tool["annotations"]["destructiveHint"], &tool["annotations"]["idempotentHint"]), (&json!(true), &json!(false)));
}

// ---- cycle 5 of the fix runs (#970): edits held while the person drags

/// ISSUES #990: an assistant's edit that waits, for the person's drag to end or for their Allow, is
/// refused when another session, file or editor is open by then, though the numbers in it would fit
/// there too; one that belongs to none of them runs.
#[test]
fn issue990_a_waiting_edit_stays_in_its_session() {
    let gain = |v: f32| crate::dsp::EffectSlot::new(crate::dsp::Effect::FftFilter { points: vec![(v, 0.0)] });
    use crate::app::Mode::{Multitrack, Waveform};
    for ask in [false, true] {
        for (editor, meanwhile, tool, args, runs) in [
            (Multitrack, "another session", "add_marker", json!({"seconds": 12.0}), false),
            (Multitrack, "another session", "add_bus", json!({}), false),
            (Multitrack, "another session", "set_track", json!({"track": 0, "volume_db": -7.0}), false),
            (Multitrack, "another session", "set_effect", json!({"track": "master", "slot": 0, "enabled": false}), false),
            (Multitrack, "another session", "run_command", json!({"id": "track.mute_all"}), false),
            (Multitrack, "another session", "run_script", json!({"code": "session.add_marker(3)"}), false),
            (Multitrack, "another session", "write_script", json!({"text": "print(1)", "version": 0}), true),
            (Multitrack, "another session", "run_command", json!({"id": "view.spectral_log"}), true),
            (Multitrack, "another session", "set_effect", json!({"track": "file", "slot": 0, "enabled": false}), true),
            (Multitrack, "another file", "set_effect", json!({"track": "file", "slot": 0, "enabled": false}), false),
            (Multitrack, "another file", "add_marker", json!({"seconds": 12.0}), true),
            (Multitrack, "another editor", "add_marker", json!({"seconds": 12.0}), false),
            (Multitrack, "another editor", "add_bus", json!({}), true),
            (Multitrack, "nothing", "add_marker", json!({"seconds": 12.0}), true),
            // (a command goes by what it works on, whichever editor is on screen; ISSUES #996, #997)
            (Multitrack, "another file", "run_command", json!({"id": "rack.apply"}), false),
            (Multitrack, "another session", "run_command", json!({"id": "rack.apply"}), true),
            (Waveform, "another file", "run_command", json!({"id": "track.mute_all"}), true),
            (Waveform, "another session", "run_command", json!({"id": "track.mute_all"}), false),
            (Waveform, "another file", "run_command", json!({"id": "process.invert"}), false),
            (Waveform, "another session", "run_command", json!({"id": "process.invert"}), true),
            (Waveform, "another editor", "run_command", json!({"id": "process.invert"}), false),
            (Waveform, "another file", "run_command", json!({"id": "edit.clipboard_2"}), true),
            // (Play Selected File plays the file picked in the Files panel; ISSUES #1007)
            (Multitrack, "another pick", "run_command", json!({"id": "files.play"}), false),
            (Multitrack, "another file", "run_command", json!({"id": "files.play"}), true),
            (Waveform, "a file plays", "run_command", json!({"id": "files.play"}), false),
            // (Repeat Last Command goes by what it repeats, here Silence Spectral Selection; #1008)
            (Multitrack, "another file", "run_command", json!({"id": "edit.repeat_last"}), false),
            (Multitrack, "another command", "run_command", json!({"id": "edit.repeat_last"}), false),
            (Multitrack, "another session", "run_command", json!({"id": "edit.repeat_last"}), true),
        ] {
            let mut h = harness();
            for k in 0..2 {
                let d = crate::audio::AudioData { rate: 48_000, ch: vec![vec![0.1; 48_000]; 2] };
                let id = h.app.add_file(format!("{k}.wav"), None, d, 32, true, "New File");
                h.app.file_mut(id).unwrap().rack = vec![gain(100.0)];
            }
            for f in &mut h.app.files {
                (f.selection, f.cursor) = (Some((0.0, 0.25)), 0.125);
            }
            let s = h.app.session.as_mut().unwrap();
            (s.selection, s.cursor) = (Some((1.0, 2.0)), 1.5);
            // two sessions alike, down to the ids
            h.app.mode = crate::app::Mode::Multitrack;
            let first = sess(&h).uid;
            h.app.session.as_mut().unwrap().master.rack = vec![gain(100.0)];
            let mut other = sess(&h).clone();
            h.app.session_push("Rack");
            other.uid = crate::session::next_session_uid();
            assert!(h.app.park_session());
            h.app.set_session(other, "Other");
            h.app.mode = editor;
            h.app.last_cmd = Some("spectral.silence".into());
            let w = Wire::new(&mut h, 2, ask);
            h.frames(3);
            let at = egui::pos2(3.0, 3.0);
            if !ask {
                h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
            }
            let answer = w.call(&mut h, tool, args.clone());
            assert_eq!((h.app.mcp.held.len(), h.app.mcp.pending.len()), if ask { (0, 1) } else { (1, 0) }, "{tool}: it waits");
            // the question names the selection and the playhead of what the command works on
            if ask && tool == "run_command" {
                let what = &h.app.mcp.pending[0].what;
                let named = [what.contains("0.000-0.250, playhead at 0.125"), what.contains("1.000-2.000, playhead at 1.500"), what.contains("playhead")];
                let want = match args["id"].as_str().unwrap() {
                    "rack.apply" | "process.invert" | "edit.repeat_last" => [true, false, true],
                    "track.mute_all" => [false, true, true],
                    _ => [false; 3],
                };
                assert_eq!(named, want, "{editor:?}: {what}");
                assert_eq!((what.contains("plays \"1.wav\""), what.contains("repeats Silence Spectral")), (args["id"] == "files.play", args["id"] == "edit.repeat_last"), "{what}");
            }
            match meanwhile {
                // (and back to the same file)
                "another session" => {
                    assert!(h.app.switch_session(first));
                    h.app.mode = editor;
                }
                "another file" => h.app.current = Some(h.app.files[0].id),
                "another pick" => {
                    let first = h.app.files[0].id;
                    h.app.files_select(first, false, false);
                },
                "a file plays" => {
                    let first = h.app.files[0].id;
                    h.app.start_file_preview(first);
                },
                "another command" => h.app.last_cmd = Some("spectral.heal".into()),
                "another editor" => h.app.mode = if editor == Multitrack { Waveform } else { Multitrack },
                _ => {}
            }
            let content = |h: &Harness| {
                let files: Vec<_> = h.app.files.iter().map(|f| (f.rack.clone(), f.markers.len(), f.data.ch[0][0])).collect();
                (sess(h).hist_state(), h.app.extra.parked.iter().map(|p| p.session.hist_state()).collect::<Vec<_>>(), files, h.app.files_preview)
            };
            let before = content(&h);
            if ask {
                let ctx = h.ctx.clone();
                h.app.mcp_decide(1, &ctx);
            } else {
                h.frames_with(2, vec![crate::tests_app::primary(at, false)]);
            }
            finish(&mut h);
            h.frames(2);
            let said = text_of(&answer);
            let refused = said.contains("ask again");
            assert_eq!(!refused, runs, "ask {ask}, {editor:?}, {meanwhile}, {tool} {args}: {said}");
            assert!(runs || content(&h) == before, "ask {ask}, {meanwhile}, {tool}: nothing is changed");
            assert!(!runs || args["id"] != "files.play" || h.app.files_preview == Some(h.app.files[1].id), "the file that was picked plays");
        }
    }
}

/// ISSUES #996, #997: every command says what it works on, and what it says is so: run in either
/// editor, no command an assistant may run changes the session or the file without having named it.
#[test]
fn issue996_every_command_says_what_it_works_on() {
    use crate::app::Mode;
    use crate::commands::{WorksOn, works_on};
    for c in crate::commands::all() {
        assert!(works_on(c.id).is_some(), "{} is missing in works_on", c.id);
        assert!(crate::commands::uses(c.id).is_some(), "{} is missing in uses", c.id);
    }
    assert_eq!(works_on("no.such"), None);
    let mut changed = (0, 0);
    // (the sound devices, the Script window and the disk are left alone)
    let run = |id: &str| crate::mcp::command_level(id).is_some_and(|l| l == 2) && !["transport.", "midi.", "files.", "script.", "window.", "panel."].iter().any(|g| id.starts_with(g));
    for c in crate::commands::all().filter(|c| run(c.id)) {
        for mode in [Mode::Multitrack, Mode::Waveform] {
            let mut h = harness();
            let tone = |hz| crate::dsp::gen_tone(8_000, 2, 1.0, hz, crate::dsp::Wave::Sine, -6.0);
            let id = h.app.add_file("a.wav".into(), None, tone(200.0), 32, true, "New File");
            let f = h.app.file_mut(id).unwrap();
            f.rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -6.0 })];
            f.selection = Some((0.2, 0.6));
            f.markers = vec![crate::session::Marker { name: "M".into(), time: 0.3, duration: 0.0 }];
            f.spec_sel = Some(crate::spectral::SpecShape::Rect { t0: 0.2, t1: 0.6, f0: 100.0, f1: 1000.0 });
            let s = h.app.session.as_mut().unwrap();
            s.markers = vec![crate::session::Marker { name: "M".into(), time: 0.7, duration: 0.0 }];
            (s.selection, s.cursor) = (Some((0.5, 1.0)), 0.7);
            let first = s.tracks[0].clips[0].id;
            (s.selected_clip, s.selected_clips) = (Some(first), vec![first, s.tracks[0].clips[1].id]);
            for r in [&mut s.tracks[0].rack, &mut s.master.rack] {
                *r = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -6.0 })];
            }
            h.app.session_push("Set up");
            h.app.mode = mode;
            h.app.clipboard = Some(tone(300.0));
            h.frames(1);
            let content = |h: &Harness| {
                let f = h.app.file(id).map(|f| (std::sync::Arc::as_ptr(&f.data), f.markers.len(), f.rack.len(), f.selection, f.enabled_ch.clone(), f.spec_sel.is_some()));
                (sess(h).content_fp(), f)
            };
            let (before, ctx) = (content(&h), h.ctx.clone());
            let _ = h.app.exec(c.id, &ctx);
            let after = content(&h);
            let on = works_on(c.id).unwrap();
            let (session, file) = match on {
                WorksOn::Session => (true, false),
                WorksOn::File => (false, true),
                WorksOn::Editor => (mode == Mode::Multitrack, mode == Mode::Waveform),
                WorksOn::Both => (true, true),
                WorksOn::Preview | WorksOn::Nothing => (false, false),
            };
            changed.0 += usize::from(after.0 != before.0);
            changed.1 += usize::from(after.1 != before.1);
            assert!(session || after.0 == before.0, "{} ({mode:?}) changed the session: {on:?}", c.id);
            assert!(file || after.1 == before.1, "{} ({mode:?}) changed the file: {on:?}", c.id);
        }
    }
    assert!(changed.0 > 30 && changed.1 > 10, "(commands did something: {changed:?})");
}

/// ISSUES #970, #985, #986: an assistant's edit held while the person drags changes the track (and clip) it was
/// meant for: it runs when a file landed on its new track meanwhile, or a clip came in after the
/// last, and is refused, with nothing changed, when a track, clip or effect it names by a number is
/// another one now. What it does not name may change; a script may count any track or clip.
#[test]
fn issue970_a_held_edit_finds_the_track_it_was_meant_for() {
    let p = std::env::temp_dir().join(format!("ac-held970-{}.wav", std::process::id()));
    crate::audio::save_wav(&p, &crate::audio::AudioData { rate: 48_000, ch: vec![vec![0.1; 24_000]; 2] }, 32, true).unwrap();
    let on_track = ("set_track", json!({"track": 2, "volume_db": -7.0}));
    let on_clip = ("set_clip", json!({"track": 2, "clip": 1, "gain_db": -7.0}));
    for (what, (tool, args), runs) in [
        ("a file lands", on_track.clone(), true),
        ("a file lands", on_clip.clone(), true),
        ("a track moves", on_track.clone(), false),
        ("a track moves", on_clip.clone(), false),
        ("a track goes", on_track.clone(), false),
        ("a clip goes", on_track.clone(), true),
        ("a clip goes", on_clip.clone(), false),
        ("a clip comes", on_clip.clone(), true),
        // (#985, #986: only what the edit itself names by a number counts)
        ("another track's clip goes", on_clip.clone(), true),
        ("tracks after it change places", on_track.clone(), true),
        ("tracks after it change places", ("set_routing", json!({"track": 2, "output": 4})), false),
        ("tracks after it change places", ("move_clip", json!({"track": 2, "clip": 1, "to_track": 4, "start": 1.0})), false),
        ("a track moves", ("add_marker", json!({"seconds": 12.0, "name": "Chorus"})), true),
        ("a track moves", ("run_script", json!({"code": "session.track(3).volume = -7"})), false),
        ("a clip goes", ("run_script", json!({"code": "session.track(3).volume = -7"})), false),
        ("a clip comes", ("run_script", json!({"code": "session.track(3).volume = -7"})), true),
        ("effects change places", ("set_effect", json!({"track": 2, "slot": 0, "mix": 0.5})), false),
    ] {
        let mut h = harness();
        let w = Wire::new(&mut h, 2, false);
        h.frames(3);
        // a file on its way into the session, on a track of its own
        h.app.open_path(&p);
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        let file = h.app.file_at(&p).expect("open");
        let (go, gate) = std::sync::mpsc::channel();
        h.app.imports.start_after(file, p.clone(), gate);
        h.app.mode = crate::app::Mode::Multitrack;
        h.app.session.as_mut().unwrap().bits = h.app.file(file).unwrap().format().1;
        h.app.place_file(file, crate::app::NEW_TRACK, 0.0);
        let filter = |f: f32| crate::dsp::EffectSlot::new(crate::dsp::Effect::FftFilter { points: vec![(f, 0.0)] });
        h.app.session.as_mut().unwrap().tracks[2].rack = vec![filter(100.0), filter(200.0)];
        h.app.session_push("Rack");
        h.frames(2);
        let (track, clip) = (sess(&h).tracks[2].id, sess(&h).tracks[2].clips[1].id);
        // the mouse is down
        let at = egui::pos2(3.0, 3.0);
        h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
        let answer = w.call(&mut h, tool, args.clone());
        h.frames(2);
        assert!(answer.try_recv().is_err() && h.app.mcp.held.len() == 1, "{what}, {tool}: held");
        let s = h.app.session.as_mut().unwrap();
        match what {
            "a file lands" => {
                go.send(()).unwrap();
                crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
                assert!(sess(&h).tracks.iter().any(|t| t.clips.iter().any(|c| c.file_id == file)), "(it landed)");
            }
            "a track moves" => assert!(s.move_track_to(0, 3, None)),
            "a track goes" => drop(s.delete_track(0)),
            "a clip goes" => drop(s.tracks[2].clips.remove(0)),
            "another track's clip goes" => drop(s.tracks[0].clips.remove(0)),
            "tracks after it change places" => s.tracks.swap(3, 4),
            "effects change places" => s.tracks[2].rack.swap(0, 1),
            _ => {
                let id = s.id();
                s.tracks[2].clips.push(Clip::test(id, 1, 50.0, 1.0));
            }
        }
        h.app.session.as_mut().unwrap().touch();
        h.app.session_push("The Person");
        let labels_before = labels(&h).len();
        h.frames_with(3, vec![crate::tests_app::primary(at, false)]);
        finish(&mut h);
        h.frames(2);
        let said = text_of(&answer);
        let s = sess(&h);
        let changed: Vec<u64> = s.tracks.iter().filter(|t| t.volume_db == -7.0).map(|t| t.id).chain(s.tracks.iter().flat_map(|t| &t.clips).filter(|c| c.gain_db == -7.0).map(|c| c.id)).collect();
        if runs && tool == "add_marker" {
            assert!(s.markers.iter().any(|m| m.name == "Chorus"), "{what}, {tool}: {said}");
        } else if runs {
            assert_eq!(changed, [if tool == "set_clip" { clip } else { track }], "{what}, {tool}: the one it was meant for: {said}");
        } else {
            assert!(changed.is_empty() && labels(&h).len() == labels_before, "{what}, {tool}: nothing changed");
            assert!(said.contains("call list_tracks and ask again"), "{what}, {tool}: {said}");
        }
    }
    let _ = std::fs::remove_file(&p);
}

// ---- cycle 10 of the fix runs (#1018, #1019): what the person allows is what runs

/// The demonstration files, the first one open, its sound one value to see an Invert by, and the last
/// command Silence Spectral Selection.
fn file_harness() -> Harness {
    let mut h = harness();
    for k in 0..2 {
        let d = crate::audio::AudioData { rate: 48_000, ch: vec![vec![0.5; 4_800]; 2] };
        h.app.add_file(format!("{k}.wav"), None, d, 32, true, "New File");
    }
    h.app.mode = crate::app::Mode::Waveform;
    h.app.current = Some(h.app.files[0].id);
    h.app.last_cmd = Some("spectral.silence".into());
    h
}

fn sound(h: &Harness) -> f32 {
    h.app.files[0].data.ch[0][10]
}

/// ISSUES #1018: what Repeat Last Command and Play Selected File do is decided by the calls before them,
/// which the person is shown with them: in a batch they come first or not at all.
#[test]
fn issue1018_a_batch_does_what_the_window_says() {
    let call = |id: &str| json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "run_command", "arguments": {"id": id}}});
    let look = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "get_state", "arguments": {}}});
    for ask in [true, false] {
        for (batch, refused) in [
            (json!([call("process.invert"), call("edit.repeat_last")]), true),
            (json!([call("files.play"), call("files.play")]), true),
            (json!([look, call("process.invert"), look, call("files.play")]), true),
            (json!([look, call("files.play"), look]), false),
            (json!([call("files.play"), call("process.invert")]), false),
        ] {
            let mut h = file_harness();
            let w = Wire::new(&mut h, 2, ask);
            let a = w.send_old(&mut h, batch.clone(), Duration::ZERO);
            assert_eq!(h.app.mcp.pending.len(), usize::from(ask && !refused), "{batch}");
            if refused {
                assert!(a.try_recv().expect("answered at once").unwrap().to_string().contains("send them alone"), "{batch}");
                assert_eq!((sound(&h), h.app.files_preview), (0.5, None), "nothing ran: {batch}");
            } else if !ask {
                assert!(!a.try_recv().expect("answered").unwrap().to_string().contains("send them alone"), "{batch}");
            }
        }
    }
}

/// ISSUES #1019: of two changes that wait for the person, the first one allowed is no reason to refuse
/// the second: with Allow for each (the window then says what runs now, and its Allow sleeps again) and
/// with "Allow all". What the person, or nobody, allowed still is one.
#[test]
fn issue1019_an_allowed_change_refuses_none_behind_it() {
    let run = |id: &str| ("run_command", json!({"id": id}));
    let script = ("run_script", json!({"code": "session.track(1).volume = -3"}));
    let cases = [
        (vec![run("process.invert"), run("edit.repeat_last")], 0.5),
        (vec![run("process.invert"), run("edit.repeat_last"), run("edit.repeat_last")], -0.5),
        (vec![run("files.play"), run("files.play")], 0.5),
        (vec![script.clone(), run("track.mute_all"), script], 0.5),
    ];
    for (calls, left) in cases {
        for all in [false, true] {
            let mut h = file_harness();
            let w = Wire::new(&mut h, 2, true);
            let ctx = h.ctx.clone();
            let answers: Vec<Answer> = calls.iter().map(|(tool, args)| w.call(&mut h, tool, args.clone())).collect();
            assert_eq!(h.app.mcp.pending.len(), calls.len());
            h.frames(1);
            if all {
                h.app.mcp_decide(2, &ctx);
                finish(&mut h);
            }
            loop {
                h.frames(1);
                // (with Allow all, what waited for the script's end runs by itself then)
                let Some(p) = h.app.mcp.pending.front().filter(|_| !all) else { break };
                assert!(p.shown.is_some(), "the person is shown it");
                if calls[1].1["id"] == "edit.repeat_last" && h.app.mcp.pending.len() < calls.len() {
                    assert!(p.what.contains("repeats Invert"), "what it does now: {}", p.what);
                }
                h.app.mcp_decide(1, &ctx);
                finish(&mut h);
            }
            finish(&mut h);
            assert!(h.app.mcp.pending.is_empty() && h.app.mcp.line.is_empty());
            for a in &answers {
                let text = text_of(a);
                assert!(!text.contains("changed while the person"), "{calls:?}, all {all}: {text}");
            }
            assert_eq!(sound(&h), left, "{calls:?}, all {all}");
        }
    }
    // an assistant's script that renames the track the next request names, whose window is open by then
    for button in [1, 2] {
        let mut h = harness();
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let _first = w.call(&mut h, "run_script", json!({"code": "local n = 0 for i = 1, 3000000 do n = n + i % 7 end session.track(1).name = \"Lead\""}));
        let second = w.call(&mut h, "set_track", json!({"track": 0, "volume_db": -7.0}));
        h.frames(1);
        h.app.mcp_decide(1, &ctx);
        h.frames(1);
        assert!(h.app.extra.script.is_some() && h.app.mcp.pending[0].shown.is_some(), "(the script still runs)");
        finish(&mut h);
        assert!(h.app.mcp.pending[0].shown.is_none(), "another text: its Allow sleeps again");
        h.frames(1);
        assert!(h.app.mcp.pending[0].what.contains("Lead"), "{}", h.app.mcp.pending[0].what);
        h.app.mcp_decide(button, &ctx);
        assert!(!text_of(&second).contains("changed while the person"));
        assert_eq!((sess(&h).tracks[0].name.as_str(), sess(&h).tracks[0].volume_db), ("Lead", -7.0));
    }
    // the person's own change between the two: refused, as ever, by both buttons
    for button in [1, 2] {
        let mut h = file_harness();
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let _first = w.call(&mut h, "run_command", json!({"id": "process.invert"}));
        let second = w.call(&mut h, "run_command", json!({"id": "edit.repeat_last"}));
        h.frames(1);
        h.app.mcp_decide(1, &ctx);
        h.frames(1);
        h.app.last_cmd = Some("spectral.heal".into());
        h.app.mcp_decide(button, &ctx);
        assert!(text_of(&second).contains("changed while the person"));
        assert_eq!(sound(&h), -0.5);
    }
    // the playhead moved before the second one's window appeared: it says where it is now, and runs; moved
    // while the window is there, it is refused
    for shown in [false, true] {
        let mut h = file_harness();
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let _first = w.call(&mut h, "run_command", json!({"id": "track.mute_all"}));
        let second = w.call(&mut h, "run_command", json!({"id": "process.invert"}));
        h.frames(1);
        let id = h.app.files[0].id;
        h.app.mcp_decide(1, &ctx);
        if shown {
            h.frames(1);
        }
        h.app.file_mut(id).unwrap().cursor = 0.05;
        h.frames(1);
        h.app.mcp_decide(1, &ctx);
        assert_eq!((text_of(&second).contains("changed while the person"), sound(&h)), (shown, if shown { 0.5 } else { -0.5 }));
    }
    // another file picked while both wait: the second was asked for on the first file
    let mut h = file_harness();
    let w = Wire::new(&mut h, 2, true);
    let ctx = h.ctx.clone();
    let _first = w.call(&mut h, "run_command", json!({"id": "track.mute_all"}));
    let second = w.call(&mut h, "run_command", json!({"id": "process.invert"}));
    h.app.current = Some(h.app.files[1].id);
    h.app.mcp_decide(2, &ctx);
    assert!(text_of(&second).contains("changed while the person"));
    assert!(h.app.files.iter().all(|f| f.data.ch[0][10] == 0.5), "neither file changed");
}

// ---- cycle 11 of the fix runs (#1022, #1023): what a waiting request means is settled when it arrives

/// The rule at `mcp::Meant` (ISSUES #1022, #1031, #1034 to #1036, #1038): what a waiting edit's numbers mean,
/// each kind of number against each kind of change ahead of it, for every way an edit can wait.
#[test]
fn issue1022_a_waiting_number_never_means_another() {
    use crate::dsp::{Effect, EffectSlot};
    use crate::session::Session;
    type Call = (&'static str, serde_json::Value);
    type Check = fn(&Session) -> bool;
    let amp = || EffectSlot::new(Effect::Amplify { gain_db: 0.0 });
    let (auto, curve) = (|p: &str| json!({"track": 0, "param": p, "keyframes": [[1, -7], [2, -7]]}), |k: usize| json!({"track": 0, "param": "volume", "keyframe": k, "curve": "hold"}));
    const LABEL: &str = "Amplify: Gain (dB)";
    let (gone, new_track): (Call, Call) = (("remove_track", json!({"track": 0})), ("add_track", json!({"name": "New"})));
    let new_bus: Call = ("add_bus", json!({"name": "New"}));
    let new_effect: Call = ("add_effect", json!({"track": 0, "effect": "Amplify"}));
    let fails: Call = ("remove_clip", json!({"track": 0, "clip": 99}));
    let drawn = |t: &crate::session::Track, key: &str| t.auto.params.iter().any(|p| p.key == key && p.env.iter().all(|k| k.1 == -7.0) && p.env.len() == 2);
    assert!(!drawn(&harness().app.session.as_ref().unwrap().tracks[0], "fx.0.gain_db"));
    fn lane(s: &Session, i: usize) -> Vec<f32> {
        s.tracks[0].auto.params.iter().find(|p| p.key == format!("fx.{i}.gain_db")).map(|p| p.env.iter().map(|k| k.1).collect()).unwrap_or_default()
    }
    fn held(s: &Session) -> Vec<f64> {
        let t = &s.tracks[0];
        t.vol_env.iter().zip(&t.auto.vol_h).filter(|(_, h)| h.hold).map(|(k, _)| k.0).collect()
    }
    // the calls ahead, what the person changes meanwhile, the waiting edit, and what is so once it ran
    // (none: refused)
    let rows: Vec<(Vec<Call>, &str, Call, Option<Check>)> = vec![
        // a track, its other names
        (vec![gone.clone()], "", ("set_track", json!({"track": 1, "volume_db": -7})), None),
        (vec![new_track.clone()], "", ("set_track", json!({"track": 5, "volume_db": -7})), Some(|s| s.tracks[5].volume_db == -7.0 && s.tracks[5].name == "New")),
        (vec![new_track.clone()], "a track", ("set_track", json!({"track": 5, "volume_db": -7})), None),
        (vec![fails.clone(), new_track.clone()], "", ("set_track", json!({"track": 5, "volume_db": -7})), None),
        (vec![("remove_track", json!({"track": 1}))], "", ("move_clip", json!({"track": 0, "clip": 0, "to_track": 3, "start": 1})), None),
        (vec![new_track.clone()], "", ("move_clip", json!({"track": 0, "clip": 0, "to_track": 5, "start": 1})), Some(|s| s.tracks[5].clips[0].name == "Drums")),
        (vec![("remove_track", json!({"track": 1}))], "", ("set_routing", json!({"track": 0, "output": 3})), None),
        (vec![new_bus.clone()], "", ("set_routing", json!({"track": 0, "output": 5})), Some(|s| crate::session::bus_ref(&s.tracks[0].io.output) == Some(s.tracks[5].id))),
        (vec![("remove_track", json!({"track": 1}))], "", ("set_routing", json!({"track": 0, "send_to": 3})), None),
        (vec![new_bus.clone()], "", ("set_routing", json!({"track": 0, "send_to": 5})), Some(|s| crate::session::bus_ref(&s.tracks[0].send.target) == Some(s.tracks[5].id))),
        // a clip
        (vec![("remove_clip", json!({"track": 0, "clip": 0}))], "", ("remove_clip", json!({"track": 0, "clip": 1})), None),
        (vec![("remove_clip", json!({"track": 0, "clip": 1}))], "", ("remove_clip", json!({"track": 0, "clip": 0})), Some(|s| s.tracks[0].clips.len() == 1 && s.tracks[0].clips[0].name == "Vocals")),
        (vec![("set_track", json!({"track": 1, "mute": true}))], "a clip gone", ("remove_clip", json!({"track": 0, "clip": 1})), None),
        (vec![("move_clip", json!({"track": 0, "clip": 0, "to_track": 4, "start": 1}))], "", ("set_clip", json!({"track": 4, "clip": 0, "gain_db": -7})), Some(|s| s.tracks[4].clips[0].gain_db == -7.0)),
        // an effect, by its slot and by its lane
        (vec![("remove_effect", json!({"track": 0, "slot": 0}))], "", ("set_effect", json!({"track": 0, "slot": 1, "mix": 0.5})), None),
        (vec![("set_track", json!({"track": 1, "mute": true}))], "effects swapped", ("set_effect", json!({"track": 0, "slot": 1, "mix": 0.5})), None),
        (vec![new_effect.clone()], "", ("remove_effect", json!({"track": 0, "slot": 2})), Some(|s| s.tracks[0].rack.len() == 2)),
        (vec![new_effect.clone()], "an effect", ("remove_effect", json!({"track": 0, "slot": 2})), None),
        (vec![("remove_effect", json!({"track": 0, "slot": 0}))], "", ("set_automation", auto("fx.1.gain_db")), None),
        (vec![new_effect.clone()], "", ("set_automation", auto("fx.2.gain_db")), Some(|s| lane(s, 2) == [-7.0, -7.0])),
        (vec![new_effect.clone()], "an effect", ("set_automation", auto("fx.2.gain_db")), None),
        // (a key that fits nothing there yet, and then what comes to its slot)
        (vec![("remove_effect", json!({"track": 3, "slot": 0}))], "", ("set_automation", json!({"track": 3, "param": "fx.0.time_ms", "keyframes": [[1, 50]]})), None),
        (vec![("set_automation", json!({"track": 0, "param": "fx.1.gain_db", "keyframes": [[1, -3]]}))], "", ("set_automation", auto(LABEL)), Some(|s| lane(s, 0) == [-7.0, -7.0] && lane(s, 1) == [-3.0])),
        (vec![("add_effect", json!({"track": 4, "effect": "Amplify"}))], "", ("set_automation", json!({"track": 4, "param": LABEL, "keyframes": [[1, -7]]})), Some(|s| s.tracks[4].auto.params.iter().any(|p| p.key == "fx.0.gain_db" && p.env.len() == 1))),
        (vec![("add_effect", json!({"track": 4, "effect": "Amplify"}))], "an effect", ("set_automation", json!({"track": 4, "param": LABEL, "keyframes": [[1, -7]]})), None),
        // a keyframe
        (vec![("set_automation", json!({"track": 0, "param": "volume", "keyframes": [[0, 0], [5, -3], [10, 0]]}))], "", ("set_curve", curve(1)), Some(|s| held(s) == [5.0])),
        (vec![("set_automation", json!({"track": 0, "param": "pan", "keyframes": [[0, 0], [5, -3], [10, 0]]}))], "", ("set_curve", curve(1)), Some(|s| held(s) == [2.0])),
        (vec![("set_track", json!({"track": 1, "mute": true}))], "a keyframe gone", ("set_curve", curve(1)), None),
    ];
    for way in ["allow", "allow all", "held", "round", "batch", "asked batch"] {
        for (ahead, person, last, check) in &rows {
            if !person.is_empty() && !["allow", "allow all", "held"].contains(&way) {
                continue; // (the person has no time between)
            }
            let mut h = harness();
            let s = h.app.session.as_mut().unwrap();
            s.tracks.truncate(5);
            s.tracks.iter_mut().for_each(|t| t.clips.clear());
            for (k, name) in ["Drums", "Bass", "Vocals"].into_iter().enumerate() {
                let id = s.id();
                s.tracks[0].clips.push(Clip { name: name.into(), ..Clip::test(id, 1, k as f64 * 5.0, 2.0) });
            }
            (s.tracks[0].rack, s.tracks[4].rack) = (vec![amp(), amp()], vec![]);
            s.tracks[3].rack = vec![amp(), EffectSlot::new(Effect::Delay { time_ms: 100.0, feedback: 0.0, mix: 0.5 })];
            (s.tracks[0].vol_env, s.tracks[0].auto.vol_h) = (vec![(0.0, 0.0), (2.0, -6.0), (4.0, 0.0)], vec![]);
            h.app.session_push("Ready");
            let w = Wire::new(&mut h, 2, way.contains("allow") || way == "asked batch");
            let ctx = h.ctx.clone();
            let at = egui::pos2(3.0, 3.0);
            if way == "held" {
                h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
            }
            let calls: Vec<serde_json::Value> = ahead.iter().chain([last]).map(|(tool, args)| json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}})).collect();
            // what the session is without the waiting edit, read right before it is asked about or runs
            let steps = |h: &Harness| sess(h).content_fp();
            let mut before = None;
            let said = if way.contains("batch") {
                let a = w.send_old(&mut h, json!(calls), Duration::ZERO);
                if way == "asked batch" {
                    h.app.mcp_decide(1, &ctx);
                }
                a.try_recv().expect("answered").unwrap()[ahead.len()].to_string()
            } else {
                let mut answer = None;
                for m in calls {
                    let (reply, rx) = std::sync::mpsc::channel();
                    w.0.send(crate::mcp::McpRequest { msg: m, reply, arrived: Instant::now() }).unwrap();
                    answer = Some(rx);
                }
                w.service(&mut h);
                let s = h.app.session.as_mut().unwrap();
                match *person {
                    "a track" => _ = s.add_track(true),
                    "a clip gone" => _ = s.tracks[0].clips.remove(0),
                    "an effect" => s.tracks[if last.1["track"] == 4 { 4 } else { 0 }].rack.push(amp()),
                    "effects swapped" => s.tracks[0].rack.swap(0, 1),
                    "a keyframe gone" => _ = s.tracks[0].vol_env.remove(0),
                    _ => {}
                }
                if !person.is_empty() {
                    h.app.session_push("The Person");
                }
                match way {
                    "held" => {
                        assert_eq!(h.app.mcp.held.len(), ahead.len() + 1);
                        h.frames_with(3, vec![crate::tests_app::primary(at, false)]);
                    }
                    "allow all" => h.app.mcp_decide(2, &ctx),
                    "allow" => {
                        for _ in ahead {
                            h.app.mcp_decide(1, &ctx);
                            h.frames(1);
                        }
                        before = Some(steps(&h));
                        assert_eq!(h.app.mcp.pending.len(), usize::from(check.is_some()), "{last:?}: asked about only when it can run");
                        h.app.mcp_decide(1, &ctx);
                    }
                    _ => {}
                }
                text_of(&answer.unwrap())
            };
            let at = format!("{way}, {ahead:?}, {person}, then {last:?}: {said}");
            assert_eq!(said.contains("ask again"), check.is_none(), "{at}");
            match check {
                Some(check) => assert!(check(sess(&h)), "{at}"),
                None => {
                    assert!(before.is_none_or(|b| b == steps(&h)), "{at}");
                    let s = sess(&h);
                    assert!(s.tracks.iter().all(|t| t.volume_db != -7.0) && held(s).is_empty() && lane(s, 1).is_empty() && lane(s, 2).is_empty(), "{at}");
                }
            }
        }
    }
}

/// ISSUES #1036: an edit ahead that the person denies, or doesn't answer, makes nothing: the number the next
/// one would have had is not what the edit behind it was sent for.
#[test]
fn issue1036_a_denied_track_is_not_the_next_one() {
    for late in [false, true] {
        let mut h = harness();
        h.app.session.as_mut().unwrap().tracks.truncate(5);
        h.app.session_push("Ready");
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let vox = w.call(&mut h, "add_track", json!({"name": "Vox"}));
        let _fx = w.call(&mut h, "add_track", json!({"name": "FX"}));
        let volume = w.call(&mut h, "set_track", json!({"track": 5, "volume_db": -20}));
        if late {
            h.app.mcp.pending[0].arrived = Instant::now() - Duration::from_secs(3600);
            w.service(&mut h);
        } else {
            h.app.mcp_decide(0, &ctx);
        }
        assert!(!text_of(&vox).is_empty());
        // (one sent after that counts the tracks as they are)
        let after = w.call(&mut h, "set_track", json!({"track": 5, "pan": 30}));
        h.app.mcp_decide(2, &ctx);
        let t = &sess(&h).tracks[5];
        assert_eq!((t.name.as_str(), t.volume_db, t.pan), ("FX", 0.0, 0.3));
        assert!(text_of(&volume).contains("ask again") && !text_of(&after).contains("ask again"));
    }
}

/// ISSUES #1037: what the assistant's own allowed edit opens is what its next one is for: the file, and the
/// editor; not what the person opens meanwhile.
#[test]
fn issue1037_the_next_edit_is_for_the_file_the_last_one_opened() {
    let run = |id: &str| json!({"id": id});
    for button in [1, 2] {
        for person in [false, true] {
            let mut h = file_harness();
            h.app.file_mut(h.app.files[0].id).unwrap().selection = Some((0.0, 0.1));
            let w = Wire::new(&mut h, 2, true);
            let ctx = h.ctx.clone();
            let _copy = w.call(&mut h, "run_command", run("edit.copy_to_new"));
            let invert = w.call(&mut h, "run_command", run("process.invert"));
            if person {
                h.app.current = Some(h.app.files[1].id);
            }
            h.app.mcp_decide(button, &ctx);
            h.frames(1);
            h.app.mcp_decide(1, &ctx);
            let said = text_of(&invert);
            let inverted: Vec<bool> = h.app.files.iter().map(|f| f.data.ch[0][10] < 0.0).collect();
            if person {
                assert!(said.contains("ask again") && !inverted.contains(&true), "{said} {inverted:?}");
            } else {
                assert_eq!(inverted, [false, false, true], "the new file: {said}");
            }
        }
    }
}

/// ISSUES #1032: a batch looks at what its edits act on about as often as it has edits, not as its square.
#[test]
fn issue1032_a_long_batch_looks_once_for_each_edit() {
    let looks = |n: usize| {
        let mut h = harness();
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].vol_env = (0..n).map(|k| (k as f64, 0.0)).collect();
        h.app.prefs.mcp_rate_per_min = 10_000;
        h.app.session_push("Ready");
        let w = Wire::new(&mut h, 2, false);
        let curve = |k: usize| json!({"jsonrpc": "2.0", "id": k, "method": "tools/call", "params": {"name": "set_curve", "arguments": {"track": 0, "param": "volume", "keyframe": k, "curve": "hold"}}});
        let before = crate::waiting::LOOKS.with(|l| l.get());
        let _a = w.send_old(&mut h, (0..n).map(curve).collect(), Duration::ZERO);
        assert!(sess(&h).tracks[0].auto.vol_h.iter().filter(|h| h.hold).count() >= n - 1);
        crate::waiting::LOOKS.with(|l| l.get()) - before
    };
    let (few, many) = (looks(50), looks(200));
    assert!(many < few * 5, "{few} for 50, {many} for 200");
}

/// ISSUES #1023: the keyframe a waiting set_curve is for is the one it was when it arrived, whatever the
/// person deletes before its window appears; and so is the effect an automation lane is for.
#[test]
fn issue1023_a_waiting_curve_stays_with_its_keyframe() {
    use crate::dsp::{Effect, EffectSlot};
    let amp = || EffectSlot::new(Effect::Amplify { gain_db: 0.0 });
    for (what, tool, args, runs) in [
        ("keyframe", "set_curve", json!({"track": 0, "param": "volume", "keyframe": 1, "curve": "hold"}), false),
        ("keyframe", "set_curve", json!({"track": 0, "param": "fx.1.gain_db", "keyframe": 1, "curve": "hold"}), true),
        ("keyframe", "set_curve", json!({"track": "master", "param": "volume", "keyframe": 1, "curve": "hold"}), true),
        ("effects", "set_curve", json!({"track": 0, "param": "fx.1.gain_db", "keyframe": 1, "curve": "hold"}), false),
        ("effects", "set_automation", json!({"track": 0, "param": "fx.1.gain_db", "keyframes": [[0.0, -7.0]]}), false),
        ("effects", "set_automation", json!({"track": 0, "param": "its name", "keyframes": [[0.0, -7.0]]}), false),
        ("effects", "set_automation", json!({"track": 0, "param": "volume", "keyframes": [[0.0, -7.0]]}), true),
    ] {
        for button in [1, 2] {
            let mut h = harness();
            let env = vec![(1.0, 0.0), (2.0, -6.0), (3.0, 0.0)];
            let s = h.app.session.as_mut().unwrap();
            (s.master.vol_env, s.master.vol_h) = (env.clone(), vec![]);
            let t = &mut s.tracks[0];
            (t.vol_env, t.auto.vol_h, t.rack) = (env.clone(), vec![], vec![amp(), amp()]);
            for key in ["fx.0.gain_db", "fx.1.gain_db"] {
                let i = t.lane_for(key).unwrap();
                t.auto.params[i].env = env.clone();
            }
            let mut args = args.clone();
            if args["param"] == "its name" {
                args["param"] = json!(t.auto.params[1].label);
            }
            h.app.session_push("Ready");
            let w = Wire::new(&mut h, 2, true);
            let ctx = h.ctx.clone();
            let _first = w.call(&mut h, "add_marker", json!({"seconds": 1.0}));
            let second = w.call(&mut h, tool, args.clone());
            h.frames(1);
            h.app.mcp_decide(1, &ctx);
            // the person's own change, before the second one's window appears
            let t = &mut h.app.session.as_mut().unwrap().tracks[0];
            if what == "effects" { t.rack.swap(0, 1) } else { _ = t.vol_env.remove(0) }
            h.app.session_push("The Person");
            let before = crate::session::Session::content_fp(sess(&h));
            h.frames(1);
            h.app.mcp_decide(button, &ctx);
            let said = text_of(&second);
            assert_eq!(!said.contains("ask again"), runs, "{what}, {tool} {args}: {said}");
            assert_eq!(sess(&h).content_fp() != before, runs, "{what}, {tool} {args}");
        }
    }
}

// ---- validation of 1.8.3's rule for waiting edits (`mcp::Meant`): what the table above leaves out

/// Five tracks, the first with the clips Drums, Bass and Vocals, the fourth empty.
fn five_tracks() -> Harness {
    let mut h = harness();
    let s = h.app.session.as_mut().unwrap();
    s.tracks.iter_mut().for_each(|t| t.clips.clear());
    for (k, name) in ["Drums", "Bass", "Vocals"].into_iter().enumerate() {
        let id = s.id();
        s.tracks[0].clips.push(Clip { name: name.into(), ..Clip::test(id, 1, k as f64 * 5.0, 2.0) });
    }
    h.app.session_push("Ready");
    h
}

fn request(tool: &str, args: &serde_json::Value) -> serde_json::Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}})
}

/// Send `calls` so that they come in one look at the queue.
fn round(w: &Wire, h: &mut Harness, calls: &[serde_json::Value]) -> Vec<Answer> {
    let answers = calls
        .iter()
        .map(|m| {
            let (reply, rx) = std::sync::mpsc::channel();
            w.0.send(crate::mcp::McpRequest { msg: m.clone(), reply, arrived: Instant::now() }).unwrap();
            rx
        })
        .collect();
    w.service(h);
    answers
}

/// Allow what waits, one at a time, with a frame (and a running script's end) between.
fn allow_each(h: &mut Harness) {
    let ctx = h.ctx.clone();
    while !h.app.mcp.pending.is_empty() {
        h.app.mcp_decide(1, &ctx);
        finish(h);
        h.frames(1);
    }
}

/// ISSUES #1036: whatever keeps an edit ahead from running (its number means another now, its arguments are
/// no object, its script stops with an error, it came too late), the track it would have made is not the one
/// that comes after: an edit sent for it is refused, never made on that one.
#[test]
fn issue1036_an_edit_that_did_not_run_makes_nothing() {
    let (fx, volume) = (request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": 5, "volume_db": -20})));
    let clip = |c: usize| request("remove_clip", &json!({"track": 0, "clip": c}));
    for (what, ahead) in [
        ("another clip", vec![clip(0), clip(1)]),
        ("no object", vec![request("add_track", &json!(["Vox"]))]),
        ("script without an object", vec![request("run_script", &json!(["session.add_track()"]))]),
        ("script fails", vec![request("run_script", &json!({"code": "session.add_track() error('no')"}))]),
        ("too late", vec![request("add_track", &json!({"name": "Vox"}))]),
    ] {
        for way in ["round", "batch", "held", "allow"] {
            // (a script is never in a batch; without the question it runs over many frames, see below)
            if what.contains("script") && way == "batch" || what == "script fails" && way != "allow" || what == "too late" && !["round", "held"].contains(&way) {
                continue;
            }
            let mut h = five_tracks();
            let w = Wire::new(&mut h, 2, way == "allow");
            let at = egui::pos2(3.0, 3.0);
            if way == "held" {
                h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
            }
            let calls: Vec<_> = ahead.iter().chain([&fx, &volume]).cloned().collect();
            let said = if way == "batch" {
                let a = w.send_old(&mut h, json!(calls), Duration::ZERO);
                a.try_recv().expect("answered").unwrap().as_array().unwrap().last().unwrap().to_string()
            } else {
                let late = (what == "too late").then(|| {
                    let (reply, rx) = std::sync::mpsc::channel();
                    let arrived = Instant::now() - Duration::from_secs(3600);
                    w.0.send(crate::mcp::McpRequest { msg: calls[0].clone(), reply, arrived }).unwrap();
                    rx
                });
                let answers = round(&w, &mut h, &calls[usize::from(late.is_some())..]);
                if way == "held" {
                    h.frames_with(3, vec![crate::tests_app::primary(at, false)]);
                }
                allow_each(&mut h);
                text_of(answers.last().unwrap())
            };
            let t = &sess(&h).tracks[5];
            assert_eq!((t.name.as_str(), t.volume_db), ("FX", 0.0), "{what}, {way}: {said}");
            assert!(said.contains("ask again"), "{what}, {way}: {said}");
        }
    }
}

/// ISSUES #1022, #1036: every kind of number that counts nothing yet, when the person denies the edit that
/// would have made it and allows the next one, which makes another.
#[test]
fn issue1036_a_denied_edit_leaves_no_number_behind() {
    let (effect, keys) = (json!({"track": 3, "effect": "Amplify"}), json!([[1, -7], [2, -7]]));
    let draw = json!({"track": 3, "param": "volume", "keyframes": keys});
    let to = |track: usize| json!({"track": track, "clip": 0, "to_track": 3, "start": 1});
    for (ahead, next, last) in [
        (("move_clip", to(0)), ("move_clip", to(1)), ("remove_clip", json!({"track": 3, "clip": 0}))),
        (("add_effect", effect.clone()), ("add_effect", effect.clone()), ("remove_effect", json!({"track": 3, "slot": 0}))),
        (("add_effect", effect.clone()), ("add_effect", effect.clone()), ("set_automation", json!({"track": 3, "param": "fx.0.gain_db", "keyframes": keys}))),
        (("add_effect", effect.clone()), ("add_effect", effect), ("set_automation", json!({"track": 3, "param": "Amplify: Gain (dB)", "keyframes": keys}))),
        (("set_automation", draw.clone()), ("set_automation", draw), ("set_curve", json!({"track": 3, "param": "volume", "keyframe": 1, "curve": "hold"}))),
        (("add_bus", json!({"name": "A"})), ("add_bus", json!({"name": "B"})), ("set_routing", json!({"track": 0, "output": 5}))),
        (("add_bus", json!({"name": "A"})), ("add_bus", json!({"name": "B"})), ("set_routing", json!({"track": 0, "send_to": 5}))),
    ] {
        for (deny, button) in [(true, 1), (true, 2), (false, 1), (false, 2)] {
            let mut h = five_tracks();
            let s = h.app.session.as_mut().unwrap();
            let id = s.id();
            s.tracks[1].clips.push(Clip::test(id, 1, 0.0, 2.0));
            h.app.session_push("A clip");
            let w = Wire::new(&mut h, 2, true);
            let ctx = h.ctx.clone();
            let answers = round(&w, &mut h, &[request(ahead.0, &ahead.1), request(next.0, &next.1), request(last.0, &last.1)]);
            h.app.mcp_decide(if deny { 0 } else { 1 }, &ctx);
            h.frames(1);
            h.app.mcp_decide(1, &ctx);
            let before = sess(&h).content_fp();
            h.frames(1);
            h.app.mcp_decide(button, &ctx);
            let said = text_of(&answers[2]);
            assert_eq!(said.contains("ask again"), deny, "{last:?}, denied {deny}: {said}");
            assert_eq!(sess(&h).content_fp() == before, deny, "{last:?}, denied {deny}");
        }
    }
}

/// ISSUES #1022: an edit held by a drag stands behind those that wait for the person: what they allow, and
/// what they deny, counts for it too.
#[test]
fn issue1022_a_held_edit_stands_behind_those_that_wait() {
    for (button, runs) in [(1, true), (0, false)] {
        let mut h = five_tracks();
        let w = Wire::new(&mut h, 2, true);
        let (ctx, at) = (h.ctx.clone(), egui::pos2(3.0, 3.0));
        let _vox = w.call(&mut h, "add_track", json!({"name": "Vox"}));
        h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
        let answers = round(&w, &mut h, &[request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": 5, "volume_db": -20}))]);
        assert_eq!((h.app.mcp.pending.len(), h.app.mcp.held.len()), (1, 2));
        h.app.mcp_decide(button, &ctx);
        h.frames_with(2, vec![crate::tests_app::primary(at, false)]);
        allow_each(&mut h);
        let t = &sess(&h).tracks[5];
        assert_eq!((t.name.as_str(), t.volume_db), if runs { ("Vox", -20.0) } else { ("FX", 0.0) }, "{}", text_of(&answers[1]));
    }
}

/// ISSUES #1022: after the assistant's own edit made what a number counts, a change of the person's between
/// that and the waiting edit still refuses it: the track gone and another in its place, the effects swapped,
/// the envelope drawn anew and changed.
#[test]
fn issue1022_the_person_changes_what_an_allowed_edit_made() {
    let keys = json!([[1, -7], [5, -7]]);
    for (what, ahead, last) in [
        ("track", ("add_track", json!({"name": "Vox"})), ("set_track", json!({"track": 5, "volume_db": -20}))),
        ("clip", ("move_clip", json!({"track": 0, "clip": 0, "to_track": 3, "start": 1})), ("remove_clip", json!({"track": 3, "clip": 0}))),
        ("effect", ("add_effect", json!({"track": 3, "effect": "Amplify"})), ("set_effect", json!({"track": 3, "slot": 0, "mix": 0.5}))),
        ("keyframe", ("set_automation", json!({"track": 0, "param": "volume", "keyframes": keys})), ("set_curve", json!({"track": 0, "param": "volume", "keyframe": 0, "curve": "hold"}))),
        ("undone track", ("add_track", json!({"name": "Vox"})), ("set_track", json!({"track": 5, "volume_db": -20}))),
    ] {
        for button in [1, 2] {
            let mut h = five_tracks();
            h.app.mode = crate::app::Mode::Multitrack;
            let w = Wire::new(&mut h, 2, true);
            let ctx = h.ctx.clone();
            let answers = round(&w, &mut h, &[request(ahead.0, &ahead.1), request(last.0, &last.1)]);
            h.app.mcp_decide(1, &ctx);
            if what == "undone track" {
                h.app.undo();
                assert_eq!(sess(&h).tracks.len(), 5);
            }
            let s = h.app.session.as_mut().unwrap();
            match what {
                "track" => {
                    s.delete_track(5);
                    s.add_track(true);
                }
                "undone track" => _ = s.add_track(true),
                "clip" => {
                    let id = s.id();
                    s.tracks[3].clips = vec![Clip::test(id, 1, 0.0, 2.0)];
                }
                "effect" => s.tracks[3].rack.insert(0, crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 })),
                _ => _ = s.tracks[0].vol_env.remove(0),
            }
            h.app.session_push("The Person");
            let before = sess(&h).content_fp();
            h.frames(1);
            h.app.mcp_decide(button, &ctx);
            let said = text_of(&answers[1]);
            assert!(said.contains("ask again") && sess(&h).content_fp() == before, "{what}, button {button}: {said}");
        }
    }
}

/// ISSUES #1022: add_clip's track may be the one after the last, which it makes: with one the person added
/// meanwhile there, it is refused; after the assistant's own it is that one.
#[test]
fn issue1022_add_clip_on_the_next_track() {
    for (own, person, ask) in [(false, false, true), (true, false, true), (false, true, true), (false, false, false), (true, false, false), (false, true, false)] {
        let mut h = five_tracks();
        let rate = sess(&h).rate;
        h.app.add_file("a.wav".into(), None, crate::audio::AudioData { rate, ch: vec![vec![0.1; 4_800]; 2] }, 32, true, "New File");
        h.app.mode = crate::app::Mode::Multitrack;
        let w = Wire::new(&mut h, 2, ask);
        let at = egui::pos2(3.0, 3.0);
        if !ask {
            h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
        }
        let add = request("add_clip", &json!({"track": 5, "file": "a.wav", "start": 1}));
        let calls: Vec<_> = own.then(|| request("add_track", &json!({"name": "Vox"}))).into_iter().chain([add]).collect();
        let answers = round(&w, &mut h, &calls);
        if person {
            h.app.session.as_mut().unwrap().add_track(true);
            h.app.session_push("The Person");
        }
        if !ask {
            h.frames_with(2, vec![crate::tests_app::primary(at, false)]);
        }
        allow_each(&mut h);
        let said = text_of(answers.last().unwrap());
        assert_eq!(said.contains("ask again"), person, "{said}");
        let t = &sess(&h).tracks[5];
        assert_eq!((t.clips.len(), t.name == "Vox", sess(&h).tracks.len()), (usize::from(!person), own, 6), "{said}");
    }
}

/// ISSUES #1022, #1038: the numbers of the other racks and envelopes (the Master's, the open file's, a clip's),
/// when the person changes what they count: refused, held by a drag and waiting for Allow.
#[test]
fn issue1022_numbers_in_the_other_racks_and_envelopes() {
    let amp = |gain_db| crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db });
    let slot = |args: serde_json::Value| {
        let mut a = args;
        (a["slot"], a["mix"]) = (json!(1), json!(0.5));
        a
    };
    let hold = |args: serde_json::Value| {
        let mut a = args;
        (a["keyframe"], a["curve"]) = (json!(1), json!("hold"));
        a
    };
    for (tool, args) in [
        ("set_effect", slot(json!({"track": "master"}))),
        ("set_effect", slot(json!({"track": "File"}))),
        ("set_effect", slot(json!({"track": 0, "clip": 1}))),
        ("move_effect", json!({"track": "master", "slot": 1, "to": 0})),
        ("set_curve", hold(json!({"track": "Master", "param": "Volume"}))),
        ("set_curve", hold(json!({"track": 0, "clip": 1, "param": "volume"}))),
        ("set_curve", hold(json!({"track": 0, "clip": 1, "param": "pan"}))),
        ("set_curve", hold(json!({"track": 0, "clip": 1, "param": "fade_in"}))),
        ("set_curve", hold(json!({"track": 0, "clip": 1, "param": "fade_out"}))),
        ("set_curve", hold(json!({"track": 0, "param": "pan"}))),
        ("set_curve", hold(json!({"track": 0, "param": "fx.0.gain_db"}))),
        ("set_curve", hold(json!({"track": 0, "param": " Amplify: Gain (dB)"}))),
    ] {
        for (ask, person) in [(false, true), (true, true), (false, false), (true, false)] {
            let mut h = five_tracks();
            let d = crate::audio::AudioData { rate: 48_000, ch: vec![vec![0.1; 48_000]; 2] };
            let id = h.app.add_file("a.wav".into(), None, d, 32, true, "New File");
            h.app.file_mut(id).unwrap().rack = vec![amp(1.0), amp(2.0), amp(3.0)];
            h.app.mode = crate::app::Mode::Multitrack;
            let env = vec![(0.1, 0.5), (0.2, 0.1), (0.3, 0.5), (0.4, 0.2)];
            let s = h.app.session.as_mut().unwrap();
            (s.master.rack, s.master.vol_env) = (vec![amp(1.0), amp(2.0), amp(3.0)], env.clone());
            let t = &mut s.tracks[0];
            (t.rack, t.auto.pan_env) = (vec![amp(0.0)], env.clone());
            let lane = t.lane_for("fx.0.gain_db").unwrap();
            t.auto.params[lane].env = env.clone();
            let c = &mut t.clips[1];
            (c.rack, c.env, c.pan_env) = (vec![amp(1.0), amp(2.0), amp(3.0)], env.clone(), env.clone());
            (c.curves.fin_pts, c.curves.fout_pts) = (env.clone(), env);
            h.app.session_push("Racks");
            let w = Wire::new(&mut h, 2, ask);
            let (ctx, at) = (h.ctx.clone(), egui::pos2(3.0, 3.0));
            if !ask {
                h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
            }
            let a = w.call(&mut h, tool, args.clone());
            assert!(a.try_recv().is_err(), "{tool} {args}: waits");
            if person {
                h.app.file_mut(id).unwrap().rack.remove(0);
                let s = h.app.session.as_mut().unwrap();
                s.master.rack.remove(0);
                s.master.vol_env.remove(0);
                let t = &mut s.tracks[0];
                t.auto.pan_env.remove(0);
                t.auto.params[lane].env.remove(0);
                let c = &mut t.clips[1];
                c.rack.remove(0);
                for e in [&mut c.env, &mut c.pan_env, &mut c.curves.fin_pts, &mut c.curves.fout_pts] {
                    e.remove(0);
                }
                h.app.session_push("The Person");
            }
            let content = |h: &Harness| (sess(h).content_fp(), h.app.file(id).unwrap().rack.clone());
            let before = content(&h);
            if ask {
                h.app.mcp_decide(1, &ctx);
            } else {
                h.frames_with(2, vec![crate::tests_app::primary(at, false)]);
            }
            let said = text_of(&a);
            assert_eq!((said.contains("ask again"), content(&h) == before), (person, person), "{tool} {args}, ask {ask}: {said}");
        }
    }
}

// (the tests from here on showed what was still wrong in 1.8.3)

/// A command that is refused outright (no such command, or none for assistants) did not run either.
#[test]
fn issue1036_a_command_that_is_refused_makes_nothing() {
    let mut wrong = vec![];
    for bad in [request("run_command", &json!({"id": "track.add"})), request("run_command", &json!({"id": "track.rename"})), request("add_trak", &json!({})), json!({"id": 1, "method": "tools/call", "params": {"name": "add_track", "arguments": {}}})] {
        for batch in [false, true] {
            let mut h = five_tracks();
            let w = Wire::new(&mut h, 2, false);
            let calls = [bad.clone(), request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": 5, "volume_db": -20}))];
            if batch { drop(w.send_old(&mut h, json!(calls), Duration::ZERO)) } else { drop(round(&w, &mut h, &calls)) }
            let t = &sess(&h).tracks[5];
            if (t.name.as_str(), t.volume_db) != ("FX", 0.0) {
                wrong.push((bad["params"].to_string(), batch));
            }
        }
    }
    assert!(wrong.is_empty(), "FX got what was meant for another: {wrong:?}");
}

/// A change of the MCP settings refuses what waits; what is held behind it goes on.
#[test]
fn issue1036_refused_for_new_settings_makes_nothing() {
    let mut h = five_tracks();
    let w = Wire::new(&mut h, 2, true);
    let at = egui::pos2(3.0, 3.0);
    let _vox = w.call(&mut h, "add_track", json!({"name": "Vox"}));
    h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
    let _a = round(&w, &mut h, &[request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": 5, "volume_db": -20}))]);
    h.app.prefs.mcp_confirm = false;
    h.frames_with(2, vec![crate::tests_app::primary(at, false)]);
    let t = &sess(&h).tracks[5];
    assert_eq!((t.name.as_str(), t.volume_db), ("FX", 0.0));
}

/// A script ahead runs over many frames: an edit sent for the track it adds is not for the next one.
#[test]
fn issue1036_a_script_that_still_runs_has_made_nothing_yet() {
    let mut wrong = vec![];
    for ask in [true, false] {
        let mut h = five_tracks();
        let w = Wire::new(&mut h, 2, ask);
        let ctx = h.ctx.clone();
        let code = "local n = 0 for i = 1, 3000000 do n = n + i % 7 end session.add_track('Vox')";
        let _a = round(&w, &mut h, &[request("run_script", &json!({"code": code})), request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": 5, "volume_db": -20}))]);
        if ask {
            h.app.mcp_decide(2, &ctx);
        }
        finish(&mut h);
        h.frames(1);
        // (and they do run, in their order, once it ended)
        let left: Vec<_> = sess(&h).tracks[5..].iter().map(|t| (t.name.as_str(), t.volume_db)).collect();
        if left != [("Vox", -20.0), ("FX", 0.0)] || !h.app.mcp.line.is_empty() {
            wrong.push(format!("ask {ask}: {left:?}"));
        }
    }
    assert!(wrong.is_empty(), "FX got what was meant for the script's track: {wrong:?}");
}

/// A track that only moved is not one the edit ahead made.
#[test]
fn issue1031_a_number_that_something_moved_to_is_not_new() {
    let mut h = five_tracks();
    h.app.mode = crate::app::Mode::Multitrack;
    h.app.session.as_mut().unwrap().selected_track = 0;
    let w = Wire::new(&mut h, 2, false);
    let a = round(&w, &mut h, &[request("run_command", &json!({"id": "track.duplicate"})), request("set_track", &json!({"track": 5, "volume_db": -20}))]);
    let bus = sess(&h).tracks.iter().find(|t| t.name == "Reverb").unwrap();
    assert_eq!(bus.volume_db, 0.0, "the bus was there before: {}", text_of(&a[1]));
}

/// Once an earlier call changed the editor, the edit works on what that editor shows, and another session (or
/// file) opened then refuses it.
#[test]
fn issue1037_what_follows_an_edit_ahead_stays_in_its_session() {
    use crate::app::Mode;
    let mut wrong = vec![];
    for (first, from, to) in [("view.multitrack", Mode::Waveform, Mode::Multitrack), ("view.waveform", Mode::Multitrack, Mode::Waveform)] {
        let mut h = file_harness();
        let one = sess(&h).uid;
        let mut other = sess(&h).clone();
        other.uid = crate::session::next_session_uid();
        assert!(h.app.park_session());
        h.app.set_session(other, "Other");
        h.app.mode = from;
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let answers = round(&w, &mut h, &[request("run_command", &json!({"id": first})), request("add_marker", &json!({"seconds": 0.05}))]);
        assert_eq!((h.app.mcp.pending.len(), h.app.mode), (1, to));
        // the person opens the other one, in the same editor
        if to == Mode::Multitrack {
            assert!(h.app.switch_session(one));
        } else {
            h.app.current = Some(h.app.files[1].id);
        }
        h.app.mode = to;
        h.frames(1);
        h.app.mcp_decide(1, &ctx);
        if !sess(&h).markers.is_empty() || h.app.files.iter().any(|f| !f.markers.is_empty()) {
            wrong.push((first, text_of(&answers[1])));
        }
    }
    assert!(wrong.is_empty(), "the marker went into another session or file: {wrong:?}");
}

/// A script's effect numbers are numbers too.
#[test]
fn issue985_a_waiting_script_counts_effects() {
    let amp = |g: f32| crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: g });
    let mut h = five_tracks();
    h.app.session.as_mut().unwrap().tracks[0].rack = vec![amp(1.0), amp(2.0)];
    h.app.session_push("Rack");
    let w = Wire::new(&mut h, 2, true);
    let ctx = h.ctx.clone();
    let a = w.call(&mut h, "run_script", json!({"code": "session.track(1):effects()[2].mix = 0.5"}));
    h.app.session.as_mut().unwrap().tracks[0].rack.swap(0, 1);
    h.app.session_push("The Person");
    h.app.mcp_decide(1, &ctx);
    finish(&mut h);
    let mixes: Vec<f32> = sess(&h).tracks[0].rack.iter().map(|e| e.mix).collect();
    assert_eq!(mixes, [1.0, 1.0], "{}", a.try_recv().unwrap().unwrap());
}

/// The assistant's Redo is for the step it would have brought again, not for the one the person took back since.
#[test]
fn issue1047_a_waiting_redo_brings_back_no_step_of_the_persons() {
    for (way, person) in [("allow", true), ("held", true), ("allow", false), ("held", false)] {
        let mut h = five_tracks();
        h.app.mode = crate::app::Mode::Multitrack;
        for db in [-1.0, -2.0] {
            h.app.session.as_mut().unwrap().tracks[1].volume_db = db;
            h.app.session_push("Volume");
        }
        h.app.undo();
        let w = Wire::new(&mut h, 2, way == "allow");
        let (ctx, at) = (h.ctx.clone(), egui::pos2(3.0, 3.0));
        if way == "held" {
            h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
        }
        let a = w.call(&mut h, "run_command", json!({"id": "edit.redo"}));
        if person {
            h.app.undo();
        }
        if way == "held" { h.frames_with(3, vec![crate::tests_app::primary(at, false)]) } else { h.app.mcp_decide(1, &ctx) }
        let said = text_of(&a);
        assert_eq!((said.contains("ask again"), sess(&h).tracks[1].volume_db), if person { (true, 0.0) } else { (false, -2.0) }, "{way}: {said}");
    }
}

/// The assistant's Undo is for the step that was last when it was sent, not for the person's own one since.
#[test]
fn issue1022_a_waiting_undo_takes_back_no_step_of_the_persons() {
    let mut wrong = vec![];
    for way in ["allow", "allow all", "held"] {
        let mut h = five_tracks();
        h.app.mode = crate::app::Mode::Multitrack;
        let w = Wire::new(&mut h, 2, way != "held");
        let (ctx, at) = (h.ctx.clone(), egui::pos2(3.0, 3.0));
        if way == "held" {
            h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
        }
        let a = w.call(&mut h, "run_command", json!({"id": "edit.undo"}));
        h.app.session.as_mut().unwrap().tracks[1].volume_db = -3.0;
        h.app.session_push("The Person");
        match way {
            "held" => h.frames_with(3, vec![crate::tests_app::primary(at, false)]),
            "allow" => h.app.mcp_decide(1, &ctx),
            _ => h.app.mcp_decide(2, &ctx),
        }
        if sess(&h).tracks[1].volume_db != -3.0 {
            wrong.push((way, text_of(&a)));
        }
    }
    assert!(wrong.is_empty(), "the person's own step is undone: {wrong:?}");
}

/// A command on the selected track is for the one selected when it was sent.
#[test]
fn issue1022_a_waiting_command_stays_with_the_selected_track() {
    let mut wrong = vec![];
    for shown in [false, true] {
        let mut h = five_tracks();
        h.app.mode = crate::app::Mode::Multitrack;
        h.app.session.as_mut().unwrap().selected_track = 2;
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let a = w.call(&mut h, "run_command", json!({"id": "track.delete"}));
        if shown {
            h.frames(1);
        }
        let what = h.app.mcp.pending[0].what.clone();
        h.app.session.as_mut().unwrap().selected_track = 0;
        h.app.mcp_decide(1, &ctx);
        if sess(&h).tracks[0].name != "Drums" {
            wrong.push((shown, what, text_of(&a)));
        }
    }
    assert!(wrong.is_empty(), "another track is deleted than was selected: {wrong:?}");
}

/// ISSUES #1046: what is selected, marked or copied when a command comes in is what it is for; the Allow window
/// names the tracks and clips. What the command doesn't use refuses nothing (#986, #997).
#[test]
fn issue1046_a_waiting_command_uses_what_it_was_sent_for() {
    use crate::app::App;
    type Change = fn(&mut App);
    let clip: Change = |a| { let s = a.session.as_mut().unwrap(); s.selected_clips = vec![s.tracks[0].clips[0].id] };
    let track: Change = |a| a.session.as_mut().unwrap().selected_track = 0;
    let time: Change = |a| a.session.as_mut().unwrap().selection = Some((0.0, 9.0));
    let playhead: Change = |a| a.session.as_mut().unwrap().cursor = 6.5;
    let copied: Change = |a| a.clip_clipboard = a.session.as_ref().map(|s| s.tracks[0].clips[2].clone());
    let text: Change = |a| a.extra.script_doc.text = "session.track(2).mute = true".into();
    for (id, change, name, refused) in [
        ("clip.mute", clip, "\"Bass\"", true),
        ("clip.split", playhead, "", true),
        ("edit.delete", time, "", true),
        ("track.duplicate", track, "\"Track 3\"", true),
        ("track.add_below", track, "\"Track 3\"", true),
        ("edit.paste", copied, "", true),
        ("script.run", text, "", true),
        ("clip.mute", track, "", false),
        ("clip.mute", playhead, "", false),
        ("track.duplicate", clip, "", false),
        ("track.mute_all", track, "", false),
        ("track.add_bus", clip, "", false),
        ("script.run", track, "", false),
        ("edit.undo", clip, "the step \"Ready\"", false),
    ] {
        for ask in [false, true] {
            // (the window says where the playhead and the time selection are, whoever moved them: #1019)
            if ask && refused && ["clip.split", "edit.delete"].contains(&id) {
                continue;
            }
            let mut h = five_tracks();
            h.app.mode = crate::app::Mode::Multitrack;
            h.app.extra.script_doc.text = "session.track(1).mute = true".into();
            let s = h.app.session.as_mut().unwrap();
            s.tracks.iter_mut().enumerate().for_each(|(i, t)| if !t.bus { t.name = format!("Track {}", i + 1) });
            (s.selected_track, s.selected_clips, s.selection, s.cursor) = (2, vec![s.tracks[0].clips[1].id], Some((5.2, 6.0)), 5.5);
            h.app.clip_clipboard = Some(sess(&h).tracks[0].clips[0].clone());
            h.app.session_push("Ready");
            let w = Wire::new(&mut h, 2, ask);
            let (ctx, at) = (h.ctx.clone(), egui::pos2(3.0, 3.0));
            if !ask {
                h.app.mcp.held.clear();
            }
            let msg = request("run_command", &json!({"id": id}));
            let (reply, a) = std::sync::mpsc::channel();
            if ask {
                let _sent = w.0.send(crate::mcp::McpRequest { msg, reply, arrived: Instant::now() });
                w.service(&mut h);
                let what = h.app.mcp.pending[0].what.clone();
                assert!(what.contains(name), "{id}: {what}");
            } else {
                h.app.hold_edit(crate::mcp::McpRequest { msg, reply, arrived: Instant::now() }, Instant::now());
            }
            change(&mut h.app);
            let before = sess(&h).content_fp();
            // (a question on screen goes on saying where the playhead is, also for a command that doesn't use it)
            h.app.mcp_service(&ctx);
            if ask && id == "clip.mute" && !refused {
                assert!(h.app.mcp.pending[0].what.contains(&format!("playhead at {:.3}", sess(&h).cursor)), "{}", h.app.mcp.pending[0].what);
            }
            if ask { h.app.mcp_decide(1, &ctx) } else { h.app.mcp_service(&ctx) }
            finish(&mut h);
            let _ = at;
            let said = text_of(&a);
            assert_eq!(said.contains("ask again"), refused, "{id}, ask {ask}: {said}");
            assert!(!refused || sess(&h).content_fp() == before, "{id}, ask {ask}");
            assert!(h.app.mcp.line.is_empty());
        }
    }
}

/// ISSUES #1036: what an edit ahead would have set for those behind it (the selection, the copied clip, the
/// Script window's text, the step to undo, the editor) is not what was there before either.
#[test]
fn issue1036_what_an_edit_ahead_would_have_set() {
    use crate::app::Mode;
    let run = |id: &str| request("run_command", &json!({"id": id}));
    for (ahead, last, refused) in [
        (request("set_selection", &json!({"start": "two", "end": 3})), run("edit.delete"), true),
        (request("set_playhead", &json!({"seconds": -1})), run("clip.split"), true),
        (request("write_script", &json!({"text": "x"})), run("script.run"), true),
        (run("clip.edit_original"), run("edit.undo"), true),
        (request("remove_clip", &json!({"track": 0, "clip": 9})), run("edit.undo"), true),
        (run("file.open"), request("add_marker", &json!({"seconds": 1})), true),
        (run("file.open"), request("set_track", &json!({"track": 0, "volume_db": -7})), true),
        // (what it could not have set)
        (request("set_selection", &json!({"start": "two", "end": 3})), request("set_track", &json!({"track": 0, "volume_db": -7})), false),
        (request("remove_clip", &json!({"track": 0, "clip": 9})), request("set_track", &json!({"track": 0, "volume_db": -7})), false),
        (request("get_effects", &json!({"track": 99})), run("edit.undo"), false),
        (json!({"jsonrpc": "2.0", "id": 1, "method": "nonsense"}), run("edit.undo"), false),
    ] {
        for batch in [false, true] {
            let mut h = five_tracks();
            h.app.mode = Mode::Multitrack;
            h.app.extra.script_doc.text = "session.track(1).mute = true".into();
            let s = h.app.session.as_mut().unwrap();
            (s.selected_clips, s.selection, s.cursor) = (vec![s.tracks[0].clips[1].id], Some((5.2, 6.0)), 5.5);
            if batch && last["params"]["arguments"]["id"] == "script.run" {
                continue; // (never in a batch)
            }
            let w = Wire::new(&mut h, 2, false);
            let calls = [ahead.clone(), last.clone()];
            let said = if batch {
                w.send_old(&mut h, json!(calls), Duration::ZERO).try_recv().unwrap().unwrap()[1].to_string()
            } else {
                text_of(&round(&w, &mut h, &calls)[1])
            };
            assert_eq!(said.contains("ask again"), refused, "{} then {}: {said}", ahead["params"], last["params"]);
            finish(&mut h);
            assert!(h.app.mcp.line.is_empty());
        }
    }
}

/// ISSUES #1036: a change allowed while the assistant's script ahead of it still runs is made once that ended,
/// unless the script changed what the person was shown: then they are asked again.
#[test]
fn issue1036_allowed_while_a_script_runs() {
    for (code, again) in [("session.add_track('Vox')", false), ("session.track(1).name = 'Lead'", true)] {
        let mut h = five_tracks();
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let code = format!("local n = 0 for i = 1, 3000000 do n = n + i % 7 end {code}");
        let a = round(&w, &mut h, &[request("run_script", &json!({"code": code})), request("set_track", &json!({"track": 0, "volume_db": -20}))]);
        h.app.mcp_decide(1, &ctx);
        h.frames(1);
        assert!(h.app.extra.script.is_some(), "the script still runs");
        h.app.mcp_decide(1, &ctx);
        assert_eq!((h.app.mcp.pending.len(), sess(&h).tracks[0].volume_db), (1, 0.0), "not under the running script");
        finish(&mut h);
        h.frames(1);
        assert_eq!((h.app.mcp.pending.len(), sess(&h).tracks[0].volume_db), if again { (1, 0.0) } else { (0, -20.0) });
        if again {
            h.app.mcp_decide(1, &ctx);
            assert_eq!(sess(&h).tracks[0].volume_db, -20.0);
        }
        assert!(!text_of(&a[0]).is_empty() && !text_of(&a[1]).contains("ask again"));
    }
}

/// A bus and a file named by their names are those that had the names.
#[test]
fn issue1035_a_name_means_what_it_meant() {
    let mut wrong = vec![];
    for what in ["bus", "file"] {
        let mut h = five_tracks();
        let rate = sess(&h).rate;
        let d = crate::audio::AudioData { rate, ch: vec![vec![0.1; 4_800]; 2] };
        let a = h.app.add_file("a.wav".into(), None, d.clone(), 32, true, "New File");
        h.app.session.as_mut().unwrap().add_bus();
        h.app.session_push("Bus");
        h.app.mode = crate::app::Mode::Multitrack;
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let answer = if what == "bus" { w.call(&mut h, "set_routing", json!({"track": 0, "output": "Reverb"})) } else { w.call(&mut h, "add_clip", json!({"track": 1, "file": "a.wav", "start": 1})) };
        if what == "bus" {
            let s = h.app.session.as_mut().unwrap();
            (s.tracks[4].name, s.tracks[5].name) = ("Old".into(), "Reverb".into());
            h.app.session_push("The Person");
        } else {
            h.app.close_file(a);
            h.app.add_file("a.mp3".into(), None, d, 32, true, "New File");
            h.app.mode = crate::app::Mode::Multitrack;
        }
        let before = sess(&h).content_fp();
        h.app.mcp_decide(1, &ctx);
        if sess(&h).content_fp() != before {
            wrong.push((what, text_of(&answer)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

// (the tests from here on show what is still wrong in 1.8.4, and what is right beside it)

/// Send command `id` while five_tracks' session (or the open file) is set up by `set`; `ask`: the window comes up,
/// else it is held. Then the person does `change`, and it gets its turn. Its answer ("": it changed nothing), and
/// the app.
fn waits_while(ask: bool, id: &str, set: impl Fn(&mut crate::app::App), change: impl Fn(&mut crate::app::App)) -> (Harness, String, String) {
    let mut h = five_tracks();
    h.app.mode = crate::app::Mode::Multitrack;
    let s = h.app.session.as_mut().unwrap();
    s.tracks.iter_mut().enumerate().for_each(|(i, t)| if !t.bus { t.name = format!("Track {}", i + 1) });
    (s.selected_track, s.cursor) = (2, 5.5);
    set(&mut h.app);
    h.app.session_push("Set up");
    let w = Wire::new(&mut h, 2, ask);
    let ctx = h.ctx.clone();
    let msg = request("run_command", &json!({"id": id}));
    let (reply, a) = std::sync::mpsc::channel();
    let req = crate::mcp::McpRequest { msg, reply, arrived: Instant::now() };
    let mut what = String::new();
    if ask {
        w.0.send(req).unwrap();
        w.service(&mut h);
        what = h.app.mcp.pending.front().map(|p| p.what.clone()).unwrap_or_default();
    } else {
        h.app.hold_edit(req, Instant::now());
    }
    change(&mut h.app);
    let content = |h: &Harness| (sess(h).content_fp(), h.app.cur().map(|f| (std::sync::Arc::as_ptr(&f.data) as usize, f.markers.len(), f.rack.len())));
    let before = content(&h);
    w.service(&mut h);
    if ask {
        h.app.mcp_decide(1, &ctx);
    }
    finish(&mut h);
    let said = text_of(&a);
    assert!(!said.contains("ask again") || content(&h) == before, "{id}: refused, so nothing changes");
    let said = if said.contains("ask again") || content(&h) != before { said } else { String::new() };
    (h, said, what)
}

/// The first open file in the Waveform editor, 1 s of a tone.
fn open_tone(a: &mut crate::app::App) {
    let d = crate::dsp::gen_tone(48_000, 2, 1.0, 200.0, crate::dsp::Wave::Sine, -6.0);
    let id = a.add_file("tone.wav".into(), None, d, 32, true, "New File");
    (a.mode, a.current) = (crate::app::Mode::Waveform, Some(id));
}

/// ISSUES #1046: a command is refused when the person changed anything it works on, also what `commands::uses`
/// does not name.
#[test]
#[ignore = "ISSUES #1046: fails in 1.8.4"]
fn issue1046_nothing_a_command_works_on_is_left_out() {
    use crate::app::App;
    use crate::spectral::SpecShape;
    type Do = fn(&mut App);
    fn s(a: &mut App) -> &mut Session {
        a.session.as_mut().unwrap()
    }
    fn f(a: &mut App) -> &mut crate::app::AudioFile {
        a.cur_mut().unwrap()
    }
    let one_clip: Do = |a| { let s = s(a); s.selected_clips = vec![s.tracks[0].clips[1].id]; s.selected_clip = Some(s.tracks[0].clips[1].id) };
    let two_clips: Do = |a| { let s = s(a); s.selected_clips = vec![s.tracks[0].clips[0].id, s.tracks[0].clips[1].id]; s.selected_clip = Some(s.tracks[0].clips[1].id) };
    let other_active: Do = |a| { let s = s(a); s.selected_clip = Some(s.tracks[0].clips[0].id) };
    let sound: Do = |a| {
        let d = crate::dsp::gen_tone(48_000, 2, 3.0, 200.0, crate::dsp::Wave::Sine, -6.0);
        let quiet = crate::dsp::gen_tone(48_000, 2, 3.0, 200.0, crate::dsp::Wave::Sine, -20.0);
        let ids = [a.add_file("loud.wav".into(), None, d, 32, true, "New File"), a.add_file("quiet.wav".into(), None, quiet, 32, true, "New File")];
        a.mode = crate::app::Mode::Multitrack;
        let s = s(a);
        for (i, c) in s.tracks[0].clips.iter_mut().enumerate() {
            c.file_id = ids[i % 2];
        }
        s.tracks[2].clips = s.tracks[0].clips.clone();
        for k in 0..3 {
            s.tracks[2].clips[k].id = s.id();
        }
    };
    let pick_track: Do = |a| { let s = s(a); s.picked_tracks = vec![s.tracks[3].id] };
    let gap: Do = |a| { let s = s(a); s.selected_gaps = vec![crate::session::GapSel { trk: s.tracks[0].id, a: 2.0, b: 5.0 }] };
    let gap2: Do = |a| { let s = s(a); s.selected_gaps = vec![crate::session::GapSel { trk: s.tracks[0].id, a: 7.0, b: 10.0 }] };
    let track: Do = |a| s(a).selected_track = 0;
    let markers: Do = |a| s(a).markers = vec![Marker { name: "Mine".into(), time: 7.0, duration: 0.0 }];
    let marker: Do = |a| s(a).markers.push(Marker { name: "The Person's".into(), time: 5.6, duration: 0.0 });
    let marker_moved: Do = |a| s(a).markers[0].time = 6.0;
    let tone: Do = |a| { open_tone(a); f(a).selection = Some((0.2, 0.4)); f(a).cursor = 0.1; f(a).rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -6.0 })] };
    let spec: Do = |a| { open_tone(a); f(a).spec_sel = Some(SpecShape::Rect { t0: 0.2, t1: 0.6, f0: 100.0, f1: 1000.0 }) };
    let file_time: Do = |a| f(a).selection = Some((0.5, 0.9));
    let other_spec: Do = |a| f(a).spec_sel = Some(SpecShape::Rect { t0: 0.7, t1: 0.9, f0: 100.0, f1: 1000.0 });
    let channel: Do = |a| f(a).enabled_ch = vec![false, true];
    let grouped: Do = |a| { let s = s(a); let ids = [s.tracks[0].id, s.tracks[2].id]; s.group_tracks(&[ids[0]]); s.group_tracks(&[ids[1]]); };
    let regrouped: Do = |a| { let s = s(a); let g = s.tracks[0].group; let i = s.selected_track; s.tracks[i].group = g; };
    let fx: Do = |a| { let e = || crate::dsp::EffectSlot::new(crate::dsp::Effect::all_defaults().into_iter().find(crate::fxextra::has_extra).unwrap()); s(a).tracks[2].rack = vec![e(), e()]; a.rack_selected = Some(0) };
    let fx_window: Do = |a| a.rack_window = Some((crate::rack::RackTarget::Track(2), 1));
    let cases: [(&str, &str, Do, Do); 17] = [
        ("selected track", "clip.match_loudness", sound, track),
        ("picked tracks", "edit.delete", one_clip, pick_track),
        ("empty space", "edit.delete", gap, gap2),
        ("empty space", "edit.ripple_delete", gap, gap2),
        ("empty space", "edit.ripple_delete_clips", gap, gap2),
        ("active clip", "clip.duplicate", two_clips, other_active),
        ("active clip", "edit.cut", two_clips, other_active),
        ("markers", "marker.delete", markers, marker),
        ("markers", "clip.split_markers", markers, marker_moved),
        ("time in a file", "marker.add", tone, file_time),
        ("time in a file", "rack.apply", tone, file_time),
        ("time in a file", "process.invert", tone, file_time),
        ("channels", "process.invert", tone, channel),
        ("frequencies", "spectral.silence", spec, other_spec),
        ("frequencies", "edit.delete", spec, other_spec),
        ("the track's group", "track.ungroup", grouped, regrouped),
        ("the effect's window", "rack.use_extra_version", fx, fx_window),
    ];
    let mut wrong = vec![];
    for (what, id, set, change) in cases {
        for ask in [false, true] {
            let (_, said, asked) = waits_while(ask, id, set, change);
            assert!(!said.is_empty(), "{id}, {what}: it would change something");
            if !said.contains("ask again") {
                wrong.push(format!("{id}, {what}, ask {ask}: {said} | {asked}"));
            }
        }
    }
    assert!(wrong.is_empty(), "run on something else than they were sent for:\n{}", wrong.join("\n"));
}

/// ISSUES #1046: what a command does not use refuses nothing.
#[test]
#[ignore = "ISSUES #1046: fails in 1.8.4"]
fn issue1046_what_a_command_leaves_alone_refuses_nothing() {
    use crate::app::App;
    type Do = fn(&mut App);
    let time: Do = |a| a.session.as_mut().unwrap().selection = Some((5.2, 6.5));
    let playhead: Do = |a| a.session.as_mut().unwrap().cursor = 6.5;
    let track: Do = |a| a.session.as_mut().unwrap().selected_track = 1;
    let clip: Do = |a| { let s = a.session.as_mut().unwrap(); s.selected_clip = Some(s.tracks[0].clips[0].id); s.selected_clips = vec![s.tracks[0].clips[0].id] };
    let mut wrong = vec![];
    for (id, name, change) in [
        ("edit.ripple_delete_time", "playhead", playhead),
        ("multitrack.bounce_selection", "playhead", playhead),
        ("multitrack.bounce_selection", "track", track),
        ("multitrack.bounce_track", "clip", clip),
        ("clip.duplicate", "playhead", playhead),
        ("clip.duplicate", "time", time),
        ("clip.trim_start", "time", time),
        ("clip.trim_selection", "playhead", playhead),
        ("clip.split", "time", time),
        ("clip.split_markers", "playhead", playhead),
        ("clip.split_markers", "clip", clip),
        ("edit.delete", "time", time),
        ("edit.delete", "playhead", playhead),
        ("edit.paste", "time", time),
        ("marker.add", "time", time),
        ("track.mute_all", "playhead", playhead),
        ("clip.mute", "time", time),
    ] {
        for ask in [false, true] {
            let set = |a: &mut App| {
                let s = a.session.as_mut().unwrap();
                let c = s.tracks[0].clips[1].id;
                (s.selected_clip, s.selected_clips, s.selection) = (Some(c), vec![c], Some((5.2, 6.0)));
                s.markers = vec![Marker { name: "M".into(), time: 6.0, duration: 0.0 }];
                a.clip_clipboard = Some(a.session.as_ref().unwrap().tracks[0].clips[0].clone());
            };
            let (_, said, _) = waits_while(ask, id, set, change);
            if said.contains("ask again") || said.contains("changed while") {
                wrong.push(format!("{id}, {name}, ask {ask}: {said}"));
            }
        }
    }
    // (while a file plays its playhead moves all the time)
    for id in ["process.invert", "edit.crop"] {
        let set = |a: &mut App| {
            open_tone(a);
            a.cur_mut().unwrap().selection = Some((0.2, 0.4));
        };
        for ask in [false, true] {
            let (_, said, _) = waits_while(ask, id, set, |a| a.cur_mut().unwrap().cursor = 0.7);
            if said.contains("ask again") {
                wrong.push(format!("{id} in a file, playhead, ask {ask}: {said}"));
            }
        }
    }
    assert!(wrong.is_empty(), "refused without need:\n{}", wrong.join("\n"));
}

/// ISSUES #1036: a bounce makes its track once it is rendered: an edit sent for that track is not for the next one.
#[test]
#[ignore = "ISSUES #1036: fails in 1.8.4"]
fn issue1036_a_bounce_that_still_renders_has_made_nothing_yet() {
    let mut wrong = vec![];
    for id in ["multitrack.bounce_track", "multitrack.bounce_selection"] {
        let mut h = Harness::new(true, true);
        h.app.mode = crate::app::Mode::Multitrack;
        let s = h.app.session.as_mut().unwrap();
        (s.selected_track, s.selection) = (0, Some((0.0, 1.0)));
        let n = s.tracks.len();
        let w = Wire::new(&mut h, 2, false);
        let a = round(&w, &mut h, &[request("run_command", &json!({"id": id})), request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": n, "volume_db": -20}))]);
        assert!(text_of(&a[0]).starts_with("ran"));
        crate::tests_app::wait_for(&mut h, &|h| h.app.extra.export_job.is_none());
        h.frames(2);
        if sess(&h).tracks.iter().any(|t| t.name == "FX" && t.volume_db != 0.0) {
            wrong.push((id, text_of(&a[2])));
        }
    }
    assert!(wrong.is_empty(), "FX got what was meant for the bounce: {wrong:?}");
}

/// ISSUES #1036: the same when the person stops the script, and when the Script window's own script is run.
#[test]
fn issue1036_a_stopped_script_makes_nothing() {
    let code = "local n = 0 for i = 1, 3000000 do n = n + i % 7 end session.add_track('Vox')";
    for (how, stopped) in [("run_script", true), ("script.run", true), ("script.run", false)] {
        let mut h = five_tracks();
        h.app.mode = crate::app::Mode::Multitrack;
        h.app.extra.script_doc.text = code.into();
        let w = Wire::new(&mut h, 2, false);
        let first = if how == "run_script" { request(how, &json!({"code": code})) } else { request("run_command", &json!({"id": how})) };
        let a = round(&w, &mut h, &[first, request("add_track", &json!({"name": "FX"})), request("set_track", &json!({"track": 5, "volume_db": -20}))]);
        assert!(h.app.extra.script.is_some() && sess(&h).tracks.len() == 5);
        if stopped {
            h.app.script_stop();
        }
        finish(&mut h);
        h.frames(1);
        let left: Vec<_> = sess(&h).tracks[5..].iter().map(|t| (t.name.as_str(), t.volume_db)).collect();
        assert_eq!(left, if stopped { vec![("FX", 0.0)] } else { vec![("Vox", -20.0), ("FX", 0.0)] }, "{how}: {}", text_of(&a[2]));
        assert!(h.app.mcp.line.is_empty() && h.app.mcp.held.is_empty());
    }
}

/// ISSUES #1031: the same for a clip and an effect that only moved to the number.
#[test]
fn issue1031_a_clip_or_an_effect_that_moved_is_not_new() {
    let amp = |g: f32| crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: g });
    let mut h = five_tracks();
    h.app.mode = crate::app::Mode::Multitrack;
    let s = h.app.session.as_mut().unwrap();
    (s.selected_track, s.selected_clip) = (0, Some(s.tracks[0].clips[0].id));
    s.tracks[0].rack = vec![amp(1.0), amp(2.0)];
    h.app.extra.fx_clipboard = vec![amp(3.0)];
    h.app.rack_selected = Some(0);
    h.app.session_push("Set up");
    let w = Wire::new(&mut h, 2, false);
    let a = round(&w, &mut h, &[request("run_command", &json!({"id": "clip.duplicate"})), request("set_clip", &json!({"track": 0, "clip": 3, "gain_db": -9}))]);
    assert!(text_of(&a[0]).starts_with("ran"));
    let vocals = sess(&h).tracks[0].clips.iter().find(|c| c.name == "Vocals").unwrap();
    assert_eq!(vocals.gain_db, 0.0, "{}", text_of(&a[1]));
    let a = round(&w, &mut h, &[request("run_command", &json!({"id": "rack.paste_effects"})), request("set_effect", &json!({"track": 0, "slot": 2, "mix": 0.25}))]);
    assert!(text_of(&a[0]).starts_with("ran"));
    assert_eq!(sess(&h).tracks[0].rack.len(), 3);
    assert!(sess(&h).tracks[0].rack.iter().all(|e| e.mix == 1.0), "{}", text_of(&a[1]));
}

/// ISSUES #1047: in the Waveform editor too.
#[test]
fn issue1047_a_waiting_undo_in_a_file_takes_back_no_step_of_the_persons() {
    let mut wrong = vec![];
    for (what, id) in [("process", "edit.undo"), ("undo", "edit.redo"), ("nothing", "edit.undo")] {
        for ask in [false, true] {
            let set = |a: &mut crate::app::App| {
                open_tone(a);
                a.process("Invert", crate::dsp::invert);
                a.process("Reverse", crate::dsp::reverse);
                if id == "edit.redo" {
                    a.undo();
                }
            };
            let change = |a: &mut crate::app::App| match what {
                "process" => a.process("Silence", crate::dsp::silence),
                "undo" => a.undo(),
                _ => {}
            };
            let (_, said, asked) = waits_while(ask, id, set, change);
            if said.contains("ask again") == (what == "nothing") {
                wrong.push(format!("{id}, {what}, ask {ask}: {said} | {asked}"));
            }
        }
    }
    assert!(wrong.is_empty(), "the person's own step is taken back (or nothing is):\n{}", wrong.join("\n"));
}

/// ISSUES #1048: every name an edit gives: a script's track, and the group set_track puts a track in.
#[test]
#[ignore = "ISSUES #1048: fails in 1.8.4"]
fn issue1048_a_scripts_names_mean_what_they_meant() {
    let mut wrong = vec![];
    for (what, tool, args) in [
        ("track", "run_script", json!({"code": "session.track('Vocals').mute = true"})),
        ("bus", "run_script", json!({"code": "session.track(1).output = 'Reverb'"})),
        ("group", "run_script", json!({"code": "session.group('Low').mute = true"})),
        ("group", "set_track", json!({"track": 2, "group": "Low"})),
    ] {
        let mut h = five_tracks();
        let s = h.app.session.as_mut().unwrap();
        s.add_bus();
        let (one, two) = (s.tracks[0].id, s.tracks[1].id);
        let (g1, g2) = (s.group_tracks(&[one]).unwrap(), s.group_tracks(&[two]).unwrap());
        for g in s.track_groups.iter_mut() {
            g.name = if g.id == g1 { "Low".into() } else { "High".into() };
        }
        h.app.session_push("Set up");
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let a = w.call(&mut h, tool, args.clone());
        let s = h.app.session.as_mut().unwrap();
        match what {
            "track" => {
                let i = s.tracks.iter().position(|t| t.name == "Vocals").unwrap();
                (s.tracks[i].name, s.tracks[0].name) = ("Old".into(), "Vocals".into());
            }
            "bus" => {
                let b: Vec<usize> = (0..s.tracks.len()).filter(|i| s.tracks[*i].bus).collect();
                (s.tracks[b[0]].name, s.tracks[b[1]].name) = ("Old".into(), "Reverb".into());
            }
            _ => s.track_groups.iter_mut().for_each(|g| g.name = if g.id == g2 { "Low".into() } else { "Old".into() }),
        }
        h.app.session_push("The Person");
        let before = sess(&h).content_fp();
        h.app.mcp_decide(1, &ctx);
        finish(&mut h);
        if sess(&h).content_fp() != before {
            wrong.push(format!("{tool}, {what}: {}", text_of(&a)));
        }
    }
    assert!(wrong.is_empty(), "another one has the name by now:\n{}", wrong.join("\n"));
}

/// ISSUES #1048: the assistant's own edits ahead may give a name to another bus: it then means that one.
#[test]
#[ignore = "ISSUES #1048: fails in 1.8.4"]
fn issue1048_a_name_the_edits_ahead_gave_means_the_new_one() {
    let mut h = five_tracks();
    let w = Wire::new(&mut h, 2, false);
    let bus = sess(&h).tracks.iter().position(|t| t.name == "Reverb").unwrap();
    let a = round(&w, &mut h, &[request("set_track", &json!({"track": bus, "name": "Old"})), request("add_bus", &json!({"name": "Reverb"})), request("set_routing", &json!({"track": 0, "output": "Reverb"}))]);
    let s = sess(&h);
    assert_eq!(s.route_label(&s.tracks[0].io.output), "Reverb", "{}", text_of(&a[2]));
}

/// ISSUES #1043: a script that puts the playhead back while it plays moves what plays too, as set_playhead does.
#[test]
#[ignore = "ISSUES #1043: fails in 1.8.4"]
fn issue1043_the_playhead_set_while_playing_moves_what_plays() {
    let mut h = harness();
    h.app.mode = crate::app::Mode::Multitrack;
    h.app.script_start("session.set_playhead(0)", opts("Back"), "Back".into()).map_err(|r| r.error).expect("starts");
    h.app.session.as_mut().unwrap().cursor = 12.5;
    {
        let mut e = h.app.engine.lock();
        (e.playing, e.pos) = (true, 12.5);
    }
    finish(&mut h);
    h.frames(1);
    h.app.engine.lock().playing = false;
    assert!(sess(&h).cursor < 1.0, "it is back at {} s", sess(&h).cursor);
    assert!(h.app.extra.script_last.as_ref().is_some_and(|r| r.applied), "the script says it did");
}

/// ISSUES #1044: the window says "as" a name only where the script gets it: lines put into it leave its name.
#[test]
#[ignore = "ISSUES #1044: fails in 1.8.4"]
fn issue1044_the_name_shown_is_the_name_given() {
    for (args, renamed) in [
        (json!({"text": "print(2)", "version": 0, "name": "Verse"}), true),
        (json!({"text": "print(2)", "version": 0, "name": "Verse", "start_line": 1, "end_line": 1}), false),
    ] {
        let mut h = harness();
        (h.app.extra.script_doc.text, h.app.extra.script_doc.name) = ("print(1)".into(), "Chorus".into());
        h.app.extra.script_doc.version = 0;
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let a = w.call(&mut h, "write_script", args.clone());
        let what = h.app.mcp.pending[0].what.clone();
        h.app.mcp_decide(1, &ctx);
        let said = text_of(&a);
        assert_eq!((h.app.extra.script_doc.name == "Verse", what.contains("Verse")), (renamed, renamed), "{args}: {what} | {said}");
    }
}

/// ISSUES #1037: Repeat Last Command sent before there was one to repeat works on the file the command ahead did.
#[test]
#[ignore = "ISSUES #1037: fails in 1.8.4"]
fn issue1037_a_repeat_stays_in_the_file_of_the_command_ahead() {
    let mut h = file_harness();
    h.app.last_cmd = None;
    let w = Wire::new(&mut h, 2, true);
    let ctx = h.ctx.clone();
    let a = round(&w, &mut h, &[request("run_command", &json!({"id": "process.invert"})), request("run_command", &json!({"id": "edit.repeat_last"}))]);
    h.app.mcp_decide(1, &ctx);
    assert_eq!(sound(&h), -0.5);
    h.app.current = Some(h.app.files[1].id);
    h.frames(1);
    h.app.mcp_decide(1, &ctx);
    assert_eq!(h.app.files[1].data.ch[0][10], 0.5, "the other file: {}", text_of(&a[1]));
}

/// ISSUES #985: a script counts the keyframes, the track groups and the markers too.
#[test]
fn issue985_a_script_counts_points_groups_and_markers() {
    type Change = fn(&mut Session);
    let mut wrong = vec![];
    for (code, change) in [
        ("local t = session.track(2) local p = t:volume_points() p[2].value = -30 t:set_volume_points(p)", (|s| s.tracks[1].vol_env.insert(0, (0.5, -3.0))) as Change),
        ("local t = session.track(2) local p = t:pan_points() p[1].value = -30 t:set_pan_points(p)", |s| s.tracks[1].auto.pan_env.insert(0, (0.5, 0.1))),
        ("session.groups()[1].mute = true", |s| { let g = s.track_groups[0].id; s.ungroup(g); }),
        ("session.set_playhead(session.markers()[1].time)", |s| s.markers.insert(0, Marker { name: "Mine".into(), time: 0.5, duration: 0.0 })),
    ] {
        let mut h = five_tracks();
        let s = h.app.session.as_mut().unwrap();
        (s.tracks[1].vol_env, s.tracks[1].auto.pan_env) = (vec![(1.0, 0.0), (2.0, -6.0)], vec![(1.0, 0.0), (2.0, 0.5)]);
        for i in 0..2 {
            let id = s.tracks[i].id;
            s.group_tracks(&[id]);
        }
        s.markers = vec![Marker { name: "M".into(), time: 3.0, duration: 0.0 }];
        h.app.session_push("Set up");
        let w = Wire::new(&mut h, 2, true);
        let ctx = h.ctx.clone();
        let a = w.call(&mut h, "run_script", json!({"code": code}));
        change(h.app.session.as_mut().unwrap());
        h.app.session_push("The Person");
        let before = (sess(&h).content_fp(), sess(&h).cursor);
        h.app.mcp_decide(1, &ctx);
        finish(&mut h);
        if (sess(&h).content_fp(), sess(&h).cursor) != before {
            wrong.push(format!("{code}: {}", text_of(&a)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// ISSUES #1047: a knob of the file's rack that the person lets go has no step yet when the held Undo runs.
#[test]
#[ignore = "ISSUES #1047: fails in 1.8.4"]
fn issue1047_a_held_undo_leaves_the_knob_just_let_go() {
    let mut h = five_tracks();
    open_tone(&mut h.app);
    h.app.process("Invert", crate::dsp::invert);
    h.app.cur_mut().unwrap().rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: -6.0 })];
    h.frames(2);
    let w = Wire::new(&mut h, 2, false);
    let at = egui::pos2(3.0, 3.0);
    h.frames_with(1, vec![egui::Event::PointerMoved(at), crate::tests_app::primary(at, true)]);
    let a = w.call(&mut h, "run_command", json!({"id": "edit.undo"}));
    h.app.cur_mut().unwrap().rack[0].mix = 0.25;
    h.frames(1);
    h.frames_with(3, vec![crate::tests_app::primary(at, false)]);
    let mix = h.app.cur().unwrap().rack.first().map(|e| e.mix);
    assert_eq!(mix, Some(0.25), "the person's knob: {}", text_of(&a));
}

/// ISSUES #1031: and for a keyframe that only moved to the number.
#[test]
fn issue1031_a_keyframe_that_moved_is_not_new() {
    let mut h = five_tracks();
    h.app.mode = crate::app::Mode::Multitrack;
    let s = h.app.session.as_mut().unwrap();
    (s.selected_track, s.cursor) = (1, 0.5);
    s.tracks[1].vol_env = vec![(1.0, 0.0), (2.0, -6.0)];
    h.app.session_push("Set up");
    let w = Wire::new(&mut h, 2, false);
    let a = round(&w, &mut h, &[request("run_command", &json!({"id": "track.automation_point"})), request("set_curve", &json!({"track": 1, "param": "volume", "keyframe": 2, "curve": "hold"}))]);
    assert_eq!(sess(&h).tracks[1].vol_env.len(), 3, "{}", text_of(&a[0]));
    assert!(!sess(&h).tracks[1].auto.vol_h.iter().any(|k| k.hold), "{}", text_of(&a[1]));
}
