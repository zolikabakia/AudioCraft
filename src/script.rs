//! Scripts (issue #883, round one: the engine and the assistant's tools).
//!
//! A script is Luau (the sandboxed Lua, built from source by the `mlua` crate). It runs on a
//! COPY of the session's content; when it ends without an error its result is applied at once,
//! as one undo step named after the script. An error, Stop or a limit leaves the session as it
//! was. A trial run is the same run, never applied, with a readable list of what would change.
//!
//! Where it runs: in slices on the window's own thread, one slice (about 10 ms) per frame, not on
//! a worker thread. Luau calls an interrupt at every loop turn and function call; the interrupt
//! yields the script when its slice is used up, and the next frame resumes it. So the window
//! never freezes, the audio thread is never involved, the session copy, the editing functions the
//! assistant's tools use and the undo history stay on the one thread that owns them (no locking,
//! no `Send`), and Stop is simply "not resumed again": a yield can't be caught by `pcall`, so
//! even `while true do end` inside a `pcall` ends. If the person edits the session while a script
//! runs (its revision moved), the result is not applied over their edit: the report says so and
//! the script can be run again.
//!
//! Sandbox: Luau's own sandbox mode (read-only globals and libraries, a script-local
//! environment), only the safe libraries (math, string, table, utf8, bit32, buffer; no io, os,
//! debug, coroutine, require), no loading of code or bytecode (`loadstring`, `getfenv`, `setfenv`
//! removed), a fresh Luau state for every run, a memory limit, a time limit, and limits on output
//! and on the number of edits. A clock (`os.clock`) and a seedable random are there.
//!
//! What can't be undone or reaches outside AudioCraft (saving, exporting, opening, files,
//! preferences, plug-in scans, the transport) is not in the API. The window of round two (an
//! editor, saved scripts) drives the same `ScriptRun`: `start`, `step` each frame, `stop`.

use crate::session::Session;
use mlua::chunk::ChunkMode;
use mlua::thread::ThreadStatus;
use mlua::{AnyUserData, FromLua, Lua, LuaOptions, MetaMethod, MultiValue, StdLib, UserData, UserDataMethods, Value as LV, VmState};
use serde_json::{Value, json};
use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Script time (the slices added up) a run may take.
pub const TIME_LIMIT: Duration = if cfg!(test) { Duration::from_millis(1500) } else { Duration::from_secs(10) };
/// Time since the start (frames between the slices included): past it the run stops. (An
/// assistant's run also stops when its request is given up: `ScriptReply::late`.)
pub const WALL_LIMIT: Duration = if cfg!(test) { Duration::from_secs(20) } else { Duration::from_secs(60) };
/// Memory a script's Luau state may use.
pub const MEMORY_LIMIT: usize = 64 << 20;
/// Text a script may print.
pub const OUTPUT_LIMIT: usize = 64 * 1024;
/// Edits (calls that change the session) a run may make.
pub const EDIT_LIMIT: usize = 200_000;
/// The longest script.
pub const CODE_LIMIT: usize = 256 * 1024;
/// One slice: how long a script runs in one frame.
pub const SLICE: Duration = Duration::from_millis(10);
/// How long past its slice's end a script may run inside one library call that can't pause (a
/// sort with a slow comparison, a complicated string pattern): then it stops, so the window is
/// never held up longer than about this.
pub const NO_PAUSE_LIMIT: Duration = Duration::from_millis(250);
/// The most items one `table.sort` takes (about 0.1 s without a comparison, which never pauses).
pub const SORT_LIMIT: usize = 1_000_000;
/// What the clips a run adds (copies, splits) may need: they live in the session's copy, outside
/// the script's own memory limit.
pub const CLIP_BYTES_LIMIT: usize = MEMORY_LIMIT;
/// The most work (characters of the text times characters of the pattern) one search with a
/// `[set]` in its pattern may be: Luau reads the set again for each character without a pause.
pub const SET_WORK_LIMIT: usize = 1 << 28;
/// The longest error message kept.
pub const ERROR_LIMIT: usize = 4000;
/// The most lines the list of changes keeps.
const CHANGES_LIMIT: usize = 500;

/// The API, as `script_help` gives it to an assistant (the same page as docs/SCRIPTING.md).
pub const HELP: &str = include_str!("../docs/SCRIPTING.md");

/// What a run is asked to do.
#[derive(Clone, Debug)]
pub struct RunOpts {
    pub name: String,
    /// Not applied: only the list of what would change.
    pub trial: bool,
    /// The random numbers' start (the same seed, the same numbers).
    pub seed: u64,
}

/// How a run ended.
#[derive(Clone, Debug, Default)]
pub struct ScriptReport {
    pub name: String,
    pub trial: bool,
    /// It ran to its end without an error (a trial run too).
    pub ok: bool,
    /// Its result went into the session (one undo step).
    pub applied: bool,
    /// It is one undo step (false when only the playhead, the selection or folding moved: views,
    /// which are no steps).
    pub undo_step: bool,
    /// The session changed while it ran: its result was not applied.
    pub stale: bool,
    pub output: String,
    /// What changes (or would change, in a trial run), in words.
    pub changes: Vec<String>,
    pub error: Option<String>,
    /// The line the error is on.
    pub line: Option<u32>,
    /// Script time used.
    pub time: Duration,
}

impl ScriptReport {
    /// The report as the assistant's tool gives it.
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "trial": self.trial,
            "ok": self.ok,
            "applied": self.applied,
            "undo_step": self.undo_step,
            "stale": self.stale,
            "output": self.output,
            "changes": self.changes,
            "error": self.error,
            "line": self.line,
            "seconds": (self.time.as_secs_f64() * 1000.0).round() / 1000.0,
        })
    }
}

/// What the run's API works on (shared by its functions through the state's app data).
struct Run {
    s: Session,
    placed: Placed,
    out: String,
    edits: usize,
    /// What the clips it added need (about), in bytes.
    clip_bytes: usize,
    rng: u64,
    started: Instant,
    slice_start: Instant,
    slice_end: Instant,
    spent: Duration,
    /// Why it must stop (Stop, a limit); it yields at the next chance and is not resumed.
    stop: Option<String>,
    /// Interrupts since the stop that could not yield (inside a C call): past a few, an error.
    after_stop: u32,
}

/// What a script set that the person or playback may move meanwhile, whatever it set it to (ISSUES #1043).
#[derive(Clone, Copy, Default)]
pub struct Placed {
    cursor: bool,
    selection: bool,
}

type Shared = Rc<RefCell<Run>>;

/// A script being run, a slice at a time.
pub struct ScriptRun {
    /// The Luau state (kept for as long as its thread runs).
    _lua: Lua,
    thread: mlua::Thread,
    run: Shared,
    pub opts: RunOpts,
    /// The session's identity and revision when it started: a different one at the end means the
    /// person changed it meanwhile.
    pub base_uid: u64,
    pub base_revision: u64,
    before: Session,
    done: Option<ScriptReport>,
}

/// How a run's step ended.
pub enum Step {
    /// Still running: step again next frame.
    Running,
    /// Ended; with the session as the script left it when it ran to its end.
    Done(ScriptReport, Option<Box<Session>>),
}

impl ScriptRun {
    /// Compile `code` and get it ready to run on a copy of `s`.
    pub fn start(s: &Session, code: &str, opts: RunOpts) -> Result<ScriptRun, Box<ScriptReport>> {
        let fail = |msg: String, line: Option<u32>| Box::new(ScriptReport { name: opts.name.clone(), trial: opts.trial, error: Some(msg), line, ..Default::default() });
        if code.len() > CODE_LIMIT {
            return Err(fail(format!("the script is longer than {} KB", CODE_LIMIT / 1024), None));
        }
        let now = Instant::now();
        let run = Rc::new(RefCell::new(Run {
            s: s.clone(),
            placed: Placed::default(),
            out: String::new(),
            edits: 0,
            clip_bytes: 0,
            rng: seed_state(opts.seed),
            started: now,
            slice_start: now,
            slice_end: now,
            spent: Duration::ZERO,
            stop: None,
            after_stop: 0,
        }));
        let setup = || -> mlua::Result<(Lua, mlua::Thread)> {
            let libs = StdLib::MATH | StdLib::STRING | StdLib::TABLE | StdLib::UTF8 | StdLib::BIT | StdLib::BUFFER;
            let lua = Lua::new_with(libs, LuaOptions::new())?;
            lua.set_app_data(run.clone());
            install_api(&lua)?;
            lua.sandbox(true)?;
            let r = run.clone();
            lua.set_interrupt(move |_| interrupt(&r));
            let f = lua.load(code).set_name("script").set_mode(ChunkMode::Text).into_function()?;
            let thread = lua.create_thread(f)?;
            lua.set_memory_limit(MEMORY_LIMIT)?;
            Ok((lua, thread))
        };
        match setup() {
            Ok((lua, thread)) => Ok(ScriptRun { _lua: lua, thread, run, opts, base_uid: s.uid, base_revision: s.revision, before: s.clone(), done: None }),
            Err(e) => {
                let (msg, line) = error_text(&e);
                Err(fail(msg, line))
            }
        }
    }

    /// Stop the run, saying why: it is not resumed again, and nothing of it is applied.
    pub fn stop(&mut self, why: &str) {
        self.run.borrow_mut().stop.get_or_insert_with(|| why.into());
    }

    /// Run one slice of at most `budget`.
    pub fn step(&mut self, budget: Duration) -> Step {
        if let Some(r) = self.done.take() {
            return Step::Done(r, None);
        }
        {
            let r = self.run.borrow();
            let why = r.stop.clone().or_else(|| {
                if r.spent >= TIME_LIMIT {
                    Some(format!("the time limit ({} s) was reached", TIME_LIMIT.as_secs_f64()))
                } else if r.started.elapsed() >= WALL_LIMIT {
                    Some(format!("the script ran longer than {} s", WALL_LIMIT.as_secs()))
                } else {
                    None
                }
            });
            if let Some(why) = why {
                drop(r);
                return Step::Done(self.report(Some((why, None))), None);
            }
        }
        {
            let mut r = self.run.borrow_mut();
            let now = Instant::now();
            r.slice_start = now;
            r.slice_end = now + budget.min(TIME_LIMIT.saturating_sub(r.spent));
        }
        let res = self.thread.resume::<MultiValue>(());
        let stop = {
            let mut r = self.run.borrow_mut();
            let used = r.slice_start.elapsed();
            r.spent += used;
            r.stop.clone()
        };
        // a stop counts however the script came out of it: as an error (inside a C call), still
        // running, or at its end (a `pcall` caught the limit's error; ISSUES #893)
        if let Some(why) = stop {
            return Step::Done(self.report(Some((why, None))), None);
        }
        match res {
            Err(e) => Step::Done(self.report(Some(error_text(&e))), None),
            Ok(_) if self.thread.status() == ThreadStatus::Resumable => Step::Running,
            Ok(_) => {
                let rep = self.report(None);
                let after = std::mem::replace(&mut self.run.borrow_mut().s, Session::new("", 48_000, 0));
                Step::Done(rep, Some(Box::new(after)))
            }
        }
    }

    fn report(&self, err: Option<(String, Option<u32>)>) -> ScriptReport {
        let r = self.run.borrow();
        let ok = err.is_none();
        let changes = if ok { describe_changes(&self.before, &r.s, r.placed) } else { vec![] };
        let (error, line) = match err {
            Some((m, l)) => (Some(m), l),
            None => (None, None),
        };
        ScriptReport {
            name: self.opts.name.clone(),
            trial: self.opts.trial,
            ok,
            applied: false,
            undo_step: false,
            stale: false,
            output: r.out.clone(),
            changes,
            error,
            line,
            time: r.spent,
        }
    }
}

fn interrupt(r: &Shared) -> mlua::Result<VmState> {
    // a callback of ours holds it (a `__tostring` of the script's, called from `print`): go on
    let Ok(mut r) = r.try_borrow_mut() else { return Ok(VmState::Continue) };
    let now = Instant::now();
    if r.stop.is_some() {
        r.after_stop += 1;
        // the yield is ignored inside a C call (a sort's comparison, a string pattern): an error
        // gets it out
        if r.after_stop > 1000 || now >= r.slice_end + NO_PAUSE_LIMIT {
            return Err(mlua::Error::runtime(r.stop.clone().unwrap_or_default()));
        }
        return Ok(VmState::Yield);
    }
    // well past the slice's end without a pause: inside one library call that can't pause (a
    // yield there is ignored), which would hold the window up: it stops
    if now >= r.slice_end + NO_PAUSE_LIMIT {
        let why = format!(
            "stopped: one library call (such as a sort with a slow comparison, or a complicated string pattern) ran {} ms without a pause, which would hold up the window",
            (now - r.slice_start).as_millis()
        );
        r.stop = Some(why.clone());
        return Err(mlua::Error::runtime(why));
    }
    if r.spent + (now - r.slice_start) >= TIME_LIMIT {
        r.stop = Some(format!("the time limit ({} s) was reached", TIME_LIMIT.as_secs_f64()));
        return Ok(VmState::Yield);
    }
    if now >= r.slice_end {
        return Ok(VmState::Yield);
    }
    Ok(VmState::Continue)
}

/// An error's text without Luau's chunk name, at most `ERROR_LIMIT` characters (`error` takes a
/// text of any size, and the window lays it out as one label; ISSUES #898), and its line.
pub fn error_text(e: &mlua::Error) -> (String, Option<u32>) {
    let (msg, line) = error_parts(e);
    (cut(&msg, ERROR_LIMIT), line)
}

fn error_parts(e: &mlua::Error) -> (String, Option<u32>) {
    let mut msg = match e {
        mlua::Error::SyntaxError { message, .. } => message.clone(),
        mlua::Error::MemoryError(_) => "out of memory (the script uses more than the memory limit)".into(),
        mlua::Error::CallbackError { cause, .. } => return error_parts(cause),
        mlua::Error::RuntimeError(m) => m.clone(),
        mlua::Error::WithContext { cause, .. } => return error_parts(cause),
        other => other.to_string(),
    };
    // a stack trace (a library function's error) is cut off; the line comes from it when the
    // message has none
    let mut trace_line = None;
    if let Some((head, trace)) = msg.split_once("\nstack traceback:") {
        trace_line = trace.find("\"]:").and_then(|i| trace[i + 3..].split(':').next()).and_then(|n| n.trim().parse::<u32>().ok());
        msg = head.to_string();
    }
    // "line 3: ..." from the API's own errors
    if let Some(rest) = msg.strip_prefix("line ")
        && let Some((n, text)) = rest.split_once(": ")
        && let Ok(l) = n.parse::<u32>()
    {
        return (text.to_string(), Some(l));
    }
    // `[string "script"]:3: ...` or `script:3: ...` from Luau
    if let Some(i) = msg.find("\"]:").map(|i| i + 3).or_else(|| msg.find("script:").map(|i| i + 7)) {
        let tail = &msg[i..];
        if let Some((n, text)) = tail.split_once(':')
            && let Ok(l) = n.trim().parse::<u32>()
        {
            return (text.trim_start().to_string(), Some(l));
        }
    }
    (msg, trace_line)
}

// ---- the API

fn shared(lua: &Lua) -> mlua::Result<Shared> {
    lua.app_data_ref::<Shared>().map(|r| r.clone()).ok_or_else(|| mlua::Error::runtime("the script has no session"))
}

/// The run, to read. No script code runs while one of the API's functions holds it; should one
/// ever call back in, it gets an error, never a panic (mlua raises a panic again outside the
/// script, which closed the app; ISSUES #888).
fn reading(sh: &Shared) -> mlua::Result<Ref<'_, Run>> {
    sh.try_borrow().map_err(|_| mlua::Error::runtime("the session can't be read from inside another call"))
}

/// What `f` reads from the script's session.
fn look<T>(lua: &Lua, f: impl FnOnce(&Session) -> T) -> mlua::Result<T> {
    let sh = shared(lua)?;
    let r = reading(&sh)?;
    Ok(f(&r.s))
}

/// The run, to change (see `reading`).
fn editing(sh: &Shared) -> mlua::Result<RefMut<'_, Run>> {
    sh.try_borrow_mut().map_err(|_| mlua::Error::runtime("the session can't be changed from inside another call"))
}

/// The line of the script that called into the API.
fn caller_line(lua: &Lua) -> Option<usize> {
    for level in 1..12 {
        let found = lua.inspect_stack(level, |d| {
            let src = d.source();
            let ours = src.short_src.as_deref().is_some_and(|s| s.contains("script"));
            if ours { d.current_line() } else { None }
        });
        match found {
            Some(Some(l)) => return Some(l),
            Some(None) => continue,
            None => break,
        }
    }
    None
}

/// An error at the line the script called from.
fn err(lua: &Lua, msg: impl std::fmt::Display) -> mlua::Error {
    match caller_line(lua) {
        Some(l) => mlua::Error::runtime(format!("line {l}: {msg}")),
        None => mlua::Error::runtime(msg.to_string()),
    }
}

/// The longest name a suggestion is looked for and an error repeats in full (ISSUES #890: the
/// comparison of a 30 MB name with every effect's held the window for minutes).
const NAME_SHOWN: usize = 64;

/// The closest of `names` to `want` (letter case ignored), when it is close enough. None for a
/// `want` too long to be a mistyped name.
pub fn did_you_mean<'a>(want: &str, names: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let long = |t: &str| t.chars().nth(NAME_SHOWN).is_some();
    if long(want) {
        return None;
    }
    let w = want.to_lowercase();
    let mut best: Option<(usize, &str)> = None;
    for n in names.into_iter().filter(|n| !long(n)) {
        let d = edit_distance(&w, &n.to_lowercase());
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, n));
        }
    }
    best.filter(|(d, n)| *d <= 2.max(n.len() / 3)).map(|(_, n)| n.to_string())
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != *cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// `t` cut to `max` characters, saying how long it was.
fn cut(t: &str, max: usize) -> String {
    match t.char_indices().nth(max) {
        Some((i, _)) => format!("{}... ({} characters)", &t[..i], t.chars().count()),
        None => t.to_string(),
    }
}

/// "`what` 'want'" with the closest of `names` when one is close, else with `otherwise`.
fn no_such<'a>(lua: &Lua, what: &str, want: &str, names: impl IntoIterator<Item = &'a str>, otherwise: &str) -> mlua::Error {
    let shown = cut(want, NAME_SHOWN);
    match did_you_mean(want, names) {
        Some(n) => err(lua, format!("{what} '{shown}' (did you mean '{n}'?)")),
        None => err(lua, format!("{what} '{shown}'{otherwise}")),
    }
}

fn unknown(lua: &Lua, what: &str, key: &str, names: &[&str]) -> mlua::Error {
    no_such(lua, &format!("{what} has no"), key, names.iter().copied(), &format!("; it has: {}", names.join(", ")))
}

/// A finite number, not huge.
fn num(lua: &Lua, v: &LV, what: &str) -> mlua::Result<f64> {
    let x = match v {
        LV::Integer(i) => *i as f64,
        LV::Number(n) => *n,
        _ => return Err(err(lua, format!("{what} must be a number (got {})", v.type_name()))),
    };
    if !x.is_finite() || x.abs() > 1e9 {
        return Err(err(lua, format!("{what} must be a finite number of reasonable size (got {x})")));
    }
    Ok(x)
}

fn boolean(lua: &Lua, v: &LV, what: &str) -> mlua::Result<bool> {
    match v {
        LV::Boolean(b) => Ok(*b),
        _ => Err(err(lua, format!("{what} must be true or false (got {})", v.type_name()))),
    }
}

fn text(lua: &Lua, v: &LV, what: &str) -> mlua::Result<String> {
    match v {
        LV::String(s) => Ok(s.to_str().map(|s| s.to_string()).unwrap_or_default()),
        _ => Err(err(lua, format!("{what} must be text (got {})", v.type_name()))),
    }
}

/// Past a limit: the run stops, saying `why`.
fn over_limit(lua: &Lua, run: &mut Run, why: String) -> mlua::Error {
    let e = err(lua, &why);
    run.stop.get_or_insert(why);
    e
}

/// One more edit; past the limit the run stops.
fn count_edit(lua: &Lua, run: &mut Run) -> mlua::Result<()> {
    run.edits += 1;
    if run.edits > EDIT_LIMIT {
        return Err(over_limit(lua, run, format!("more than {EDIT_LIMIT} edits")));
    }
    Ok(())
}

/// `src` is about to be added once more (a copy, a split's second half): past the memory the
/// added clips may need, the run stops (ISSUES #892).
fn count_clip(lua: &Lua, run: &mut Run, src: (usize, usize)) -> mlua::Result<()> {
    count_edit(lua, run)?;
    run.clip_bytes += run.s.tracks[src.0].clips[src.1].mem_bytes();
    if run.clip_bytes > CLIP_BYTES_LIMIT {
        return Err(over_limit(lua, run, format!("the clips it added need more than {} MB", CLIP_BYTES_LIMIT >> 20)));
    }
    Ok(())
}

/// Run one of the editing tools the assistant uses, on the script's copy.
fn op(lua: &Lua, f: impl FnOnce(&mut Session) -> Result<Value, String>) -> mlua::Result<Value> {
    let sh = shared(lua)?;
    let mut run = editing(&sh)?;
    count_edit(lua, &mut run)?;
    f(&mut run.s).map_err(|e| err(lua, e))
}

fn track_ix(lua: &Lua, s: &Session, id: u64) -> mlua::Result<usize> {
    s.tracks.iter().position(|t| t.id == id).ok_or_else(|| err(lua, "that track is no longer there"))
}

/// Where track `id` is now.
fn track_now(lua: &Lua, id: u64) -> mlua::Result<usize> {
    look(lua, |s| track_ix(lua, s, id))?
}

/// Where clip `id` is: its track's place and its own on it.
fn clip_at(s: &Session, id: u64) -> Result<(usize, usize), String> {
    s.find_clip(id).ok_or_else(|| "that clip is no longer there".into())
}

fn clip_ix(lua: &Lua, s: &Session, id: u64) -> mlua::Result<(usize, usize)> {
    clip_at(s, id).map_err(|e| err(lua, e))
}

fn no_group(lua: &Lua) -> mlua::Error {
    err(lua, "that group is no longer there")
}

/// A track of the script's session.
#[derive(Clone, Copy)]
struct TrackRef(u64);
/// A clip.
#[derive(Clone, Copy)]
struct ClipRef(u64);
/// A track group.
#[derive(Clone, Copy)]
struct GroupRef(u64);
/// An effect in a track's rack (track id, the slot's id).
#[derive(Clone, Copy)]
struct EffectRef(u64, u64);

const TRACK_FIELDS: &[&str] = &["id", "index", "name", "color", "volume", "pan", "mute", "solo", "group", "bus", "output"];
const TRACK_METHODS: &[&str] = &[
    "clips", "remove", "move", "add_effect", "effects", "send", "send_off", "volume_points", "set_volume_points",
    "add_volume_point", "clear_volume_points", "pan_points", "set_pan_points", "add_pan_point", "clear_pan_points",
];
const CLIP_FIELDS: &[&str] = &["id", "name", "start", "length", "finish", "gain", "pan", "fade_in", "fade_out", "mute", "track"];
const CLIP_METHODS: &[&str] = &["move", "split", "copy", "remove"];
const GROUP_FIELDS: &[&str] = &["id", "name", "color", "folded", "mute", "solo"];
const GROUP_METHODS: &[&str] = &["tracks", "ungroup"];
const EFFECT_FIELDS: &[&str] = &["name", "index", "enabled", "mix"];
const EFFECT_METHODS: &[&str] = &["set", "get", "params"];

fn all<'a>(a: &'a [&'a str], b: &'a [&'a str]) -> Vec<&'a str> {
    a.iter().chain(b.iter()).copied().collect()
}

fn color_table(lua: &Lua, c: [u8; 3]) -> mlua::Result<LV> {
    let t = lua.create_table()?;
    t.set("r", c[0])?;
    t.set("g", c[1])?;
    t.set("b", c[2])?;
    Ok(LV::Table(t))
}

/// A colour from the table's own keys (raw: a script's `__index` never runs in here).
fn color_of(lua: &Lua, v: &LV) -> mlua::Result<[u8; 3]> {
    let LV::Table(t) = v else { return Err(err(lua, "a colour is a table {r=, g=, b=} of 0..255")) };
    let mut c = [0u8; 3];
    for (i, k) in ["r", "g", "b"].iter().enumerate() {
        let v: LV = t.raw_get(*k)?;
        let v = if v.is_nil() { t.raw_get::<LV>(i + 1)? } else { v };
        let x = num(lua, &v, &format!("the colour's {k}"))?;
        if !(0.0..=255.0).contains(&x) {
            return Err(err(lua, format!("the colour's {k} must be 0..255")));
        }
        c[i] = x.round() as u8;
    }
    Ok(c)
}

/// Keyframes as a table of {time, value}.
fn points_table(lua: &Lua, env: &[(f64, f32)], scale: f32) -> mlua::Result<LV> {
    let t = lua.create_table()?;
    for (i, (time, v)) in env.iter().enumerate() {
        let p = lua.create_table()?;
        p.set("time", *time)?;
        p.set("value", (*v * scale) as f64)?;
        t.set(i + 1, p)?;
    }
    Ok(LV::Table(t))
}

/// A table of points ({time, value} or {time=, value=}) as the keyframes the assistant's
/// `set_automation` takes.
fn points_of(lua: &Lua, v: &LV) -> mlua::Result<Vec<Value>> {
    let LV::Table(t) = v else { return Err(err(lua, "points must be a table of {time, value}")) };
    let mut out = vec![];
    for p in t.clone().sequence_values::<LV>() {
        let LV::Table(p) = p? else { return Err(err(lua, "each point must be a table {time, value}")) };
        let time: LV = p.raw_get("time")?;
        let time = if time.is_nil() { p.raw_get::<LV>(1)? } else { time };
        let value: LV = p.raw_get("value")?;
        let value = if value.is_nil() { p.raw_get::<LV>(2)? } else { value };
        out.push(json!([num(lua, &time, "a point's time")?, num(lua, &value, "a point's value")?]));
        if out.len() > 2000 {
            return Err(err(lua, "at most 2000 points"));
        }
    }
    Ok(out)
}

fn set_points(lua: &Lua, tid: u64, param: &str, pts: Vec<Value>) -> mlua::Result<()> {
    let ti = track_now(lua, tid)?;
    op(lua, |s| crate::mcp::op_set_automation(s, &json!({"track": ti, "param": param, "keyframes": pts})))?;
    Ok(())
}

impl UserData for TrackRef {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, this, key: String| {
            let sh = shared(lua)?;
            let run = reading(&sh)?;
            let s = &run.s;
            let ti = track_ix(lua, s, this.0)?;
            let t = &s.tracks[ti];
            Ok(match key.as_str() {
                "id" => LV::Integer(t.id as i64),
                "index" => LV::Integer(ti as i64 + 1),
                "name" => LV::String(lua.create_string(&t.name)?),
                "color" => color_table(lua, t.color)?,
                "volume" => LV::Number(t.volume_db as f64),
                "pan" => LV::Number((t.pan * 100.0) as f64),
                "mute" => LV::Boolean(t.mute),
                "solo" => LV::Boolean(t.solo),
                "bus" => LV::Boolean(t.bus),
                "output" => LV::String(lua.create_string(s.route_label(&t.io.output))?),
                "group" => match t.group {
                    Some(g) => LV::UserData(lua.create_userdata(GroupRef(g))?),
                    None => LV::Nil,
                },
                _ => return Err(unknown(lua, "a track", &key, &all(TRACK_FIELDS, TRACK_METHODS))),
            })
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, this, (key, v): (String, LV)| {
            let id = this.0;
            let ti = track_now(lua, id)?;
            let args = match key.as_str() {
                "name" => json!({"track": ti, "name": text(lua, &v, "a track's name")?}),
                "volume" => json!({"track": ti, "volume_db": num(lua, &v, "a track's volume (dB)")?}),
                "pan" => json!({"track": ti, "pan": num(lua, &v, "a track's pan (-100..100)")?}),
                "mute" => json!({"track": ti, "mute": boolean(lua, &v, "mute")?}),
                "solo" => json!({"track": ti, "solo": boolean(lua, &v, "solo")?}),
                "group" => {
                    // a group itself, never its name: two groups may share one (ISSUES #899)
                    let g = match &v {
                        LV::Nil => None,
                        LV::String(_) => {
                            let a = json!({"track": ti, "group": text(lua, &v, "a group's name")?});
                            op(lua, |s| crate::mcp::op_set_track(s, &a))?;
                            return Ok(());
                        }
                        LV::UserData(u) => u.borrow::<GroupRef>().ok().map(|g| g.0),
                        _ => None,
                    };
                    if g.is_none() && !v.is_nil() {
                        return Err(err(lua, "a track's group must be a group, its name or nil"));
                    }
                    let sh = shared(lua)?;
                    let mut r = editing(&sh)?;
                    if g.is_some_and(|g| r.s.track_group(g).is_none()) {
                        return Err(no_group(lua));
                    }
                    count_edit(lua, &mut r)?;
                    r.s.set_track_group(ti, g);
                    return Ok(());
                }
                "color" => {
                    let c = color_of(lua, &v)?;
                    let sh = shared(lua)?;
                    let mut r = editing(&sh)?;
                    count_edit(lua, &mut r)?;
                    r.s.tracks[ti].color = c;
                    return Ok(());
                }
                "output" => {
                    let o = text(lua, &v, "a track's output")?;
                    op(lua, |s| crate::mcp::op_set_routing(s, &json!({"track": ti, "output": o}), &[]))?;
                    return Ok(());
                }
                "id" | "index" | "bus" => return Err(err(lua, format!("a track's {key} can't be set"))),
                _ => return Err(unknown(lua, "a track", &key, TRACK_FIELDS)),
            };
            op(lua, |s| crate::mcp::op_set_track(s, &args))?;
            Ok(())
        });
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| {
            look(lua, |s| match s.tracks.iter().find(|t| t.id == this.0) {
                Some(t) => format!("track \"{}\"", t.name),
                None => "track (removed)".into(),
            })
        });
        m.add_meta_method(MetaMethod::Eq, |_, this, o: AnyUserData| Ok(o.borrow::<TrackRef>().is_ok_and(|o| o.0 == this.0)));
        m.add_method("clips", |lua, this, ()| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let ti = track_ix(lua, &r.s, this.0)?;
            let ids: Vec<u64> = r.s.tracks[ti].clips.iter().map(|c| c.id).collect();
            lua.create_sequence_from(ids.into_iter().map(ClipRef))
        });
        m.add_method("remove", |lua, this, ()| {
            let ti = track_now(lua, this.0)?;
            op(lua, |s| crate::mcp::op_remove_track(s, &json!({"track": ti})))?;
            Ok(())
        });
        m.add_method("move", |lua, this, to: LV| {
            let n = num(lua, &to, "a track's new place")?;
            let id = this.0;
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            count_edit(lua, &mut r)?;
            let len = r.s.tracks.len();
            if n < 1.0 || n > len as f64 || n.fract() != 0.0 {
                return Err(err(lua, format!("a track's place is 1..{len}")));
            }
            let from = track_ix(lua, &r.s, id)?;
            let dest = n as usize - 1;
            // its group stays only when it lands among its group's tracks
            let g = r.s.tracks[from].group.filter(|g| r.s.group_members(*g).contains(&dest));
            let place = if dest > from { dest + 1 } else { dest };
            r.s.move_track_to(from, place, g);
            Ok(())
        });
        m.add_method("add_effect", |lua, this, name: LV| {
            let name = text(lua, &name, "an effect's name")?;
            let id = this.0;
            if crate::mcp::effect_named(&name).is_none() {
                let names = crate::mcp::effect_list();
                return Err(no_such(lua, "no effect is called", &name, names.iter().map(String::as_str), ""));
            }
            let ti = track_now(lua, id)?;
            op(lua, |s| crate::mcp::op_add_effect(s, &json!({"track": ti, "effect": name})))?;
            look(lua, |s| EffectRef(id, s.tracks[ti].rack.last().map_or(0, |e| e.uid)))
        });
        m.add_method("effects", |lua, this, ()| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let ti = track_ix(lua, &r.s, this.0)?;
            let refs: Vec<EffectRef> = r.s.tracks[ti].rack.iter().map(|e| EffectRef(this.0, e.uid)).collect();
            lua.create_sequence_from(refs)
        });
        m.add_method("send", |lua, this, (to, db, pre): (LV, LV, LV)| {
            // a bus itself goes by its place, never its name: two may share one (ISSUES #899)
            let target = match &to {
                LV::UserData(u) => {
                    let id = u.borrow::<TrackRef>().map_err(|_| err(lua, "a send goes to a bus track or its name"))?.0;
                    json!(track_now(lua, id)?)
                }
                _ => json!(text(lua, &to, "a send's bus")?),
            };
            let ti = track_now(lua, this.0)?;
            let mut a = json!({"track": ti, "send_to": target, "send_on": true});
            if !db.is_nil() {
                a["send_db"] = json!(num(lua, &db, "a send's level (dB)")?);
            }
            if !pre.is_nil() {
                a["send_pre_fader"] = json!(boolean(lua, &pre, "pre_fader")?);
            }
            op(lua, |s| crate::mcp::op_set_routing(s, &a, &[]))?;
            Ok(())
        });
        m.add_method("send_off", |lua, this, ()| {
            let ti = track_now(lua, this.0)?;
            op(lua, |s| crate::mcp::op_set_routing(s, &json!({"track": ti, "send_on": false}), &[]))?;
            Ok(())
        });
        for (getter, scale, param) in [("volume_points", 1.0f32, "volume"), ("pan_points", 100.0, "pan")] {
            m.add_method(getter, move |lua, this, ()| {
                let sh = shared(lua)?;
                let r = reading(&sh)?;
                let t = &r.s.tracks[track_ix(lua, &r.s, this.0)?];
                points_table(lua, if param == "volume" { &t.vol_env } else { &t.auto.pan_env }, scale)
            });
        }
        for (setter, param) in [("set_volume_points", "volume"), ("set_pan_points", "pan")] {
            m.add_method(setter, move |lua, this, pts: LV| {
                let pts = points_of(lua, &pts)?;
                set_points(lua, this.0, param, pts)
            });
        }
        for (adder, param) in [("add_volume_point", "volume"), ("add_pan_point", "pan")] {
            m.add_method(adder, move |lua, this, (time, value): (LV, LV)| {
                let time = num(lua, &time, "a point's time")?;
                let value = num(lua, &value, "a point's value")?;
                let ti = track_now(lua, this.0)?;
                // that one keyframe only: the others keep their curves and holds (ISSUES #904)
                op(lua, |s| crate::mcp::op_add_keyframe(s, &json!({"track": ti, "param": param, "keyframe": [time, value]})))?;
                Ok(())
            });
        }
        for (clearer, param) in [("clear_volume_points", "volume"), ("clear_pan_points", "pan")] {
            m.add_method(clearer, move |lua, this, ()| set_points(lua, this.0, param, vec![]));
        }
    }
}

/// Run `set_clip` (the assistant's tool) on clip `id`.
fn set_clip(lua: &Lua, id: u64, mut args: Value) -> mlua::Result<()> {
    op(lua, |s| {
        let (ti, ci) = clip_at(s, id)?;
        args["track"] = json!(ti);
        args["clip"] = json!(ci);
        crate::mcp::op_set_clip(s, &args)
    })?;
    Ok(())
}

/// A track argument: a track or its name; None when nil.
fn track_arg(lua: &Lua, v: &LV) -> mlua::Result<Option<usize>> {
    match v {
        LV::Nil => Ok(None),
        LV::UserData(u) => {
            let id = u.borrow::<TrackRef>().map_err(|_| err(lua, "expected a track"))?.0;
            track_now(lua, id).map(Some)
        }
        LV::String(_) => {
            let n = text(lua, v, "a track's name")?;
            look(lua, |s| find_track(lua, s, &n))?.map(Some)
        }
        _ => Err(err(lua, "expected a track or its name")),
    }
}

/// The place of `want` among `names`, by its exact name first, then whatever the letter case;
/// `what` ("no track is called") begins the error when there is none.
fn named<'a>(lua: &Lua, what: &str, want: &str, names: impl Iterator<Item = &'a str> + Clone) -> mlua::Result<usize> {
    let at = names.clone().position(|n| n == want).or_else(|| names.clone().position(|n| n.eq_ignore_ascii_case(want)));
    at.ok_or_else(|| no_such(lua, what, want, names, ""))
}

fn find_track(lua: &Lua, s: &Session, name: &str) -> mlua::Result<usize> {
    named(lua, "no track is called", name, s.tracks.iter().map(|t| t.name.as_str()))
}

impl UserData for ClipRef {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, this, key: String| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let (ti, ci) = clip_ix(lua, &r.s, this.0)?;
            let c = &r.s.tracks[ti].clips[ci];
            Ok(match key.as_str() {
                "id" => LV::Integer(c.id as i64),
                "name" => LV::String(lua.create_string(&c.name)?),
                "start" => LV::Number(c.start),
                "length" => LV::Number(c.len),
                "finish" => LV::Number(c.end()),
                "gain" => LV::Number(c.gain_db as f64),
                "pan" => LV::Number((c.pan_env.first().map(|p| p.1).unwrap_or(0.0) * 100.0) as f64),
                "fade_in" => LV::Number(c.fade_in),
                "fade_out" => LV::Number(c.fade_out),
                "mute" => LV::Boolean(c.muted),
                "track" => LV::UserData(lua.create_userdata(TrackRef(r.s.tracks[ti].id))?),
                _ => return Err(unknown(lua, "a clip", &key, &all(CLIP_FIELDS, CLIP_METHODS))),
            })
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, this, (key, v): (String, LV)| {
            let id = this.0;
            match key.as_str() {
                "name" => set_clip(lua, id, json!({"name": text(lua, &v, "a clip's name")?})),
                "gain" => set_clip(lua, id, json!({"gain_db": num(lua, &v, "a clip's gain (dB)")?})),
                "mute" => set_clip(lua, id, json!({"mute": boolean(lua, &v, "mute")?})),
                "fade_in" => set_clip(lua, id, json!({"fade_in": num(lua, &v, "a fade (seconds)")?.max(0.0)})),
                "fade_out" => set_clip(lua, id, json!({"fade_out": num(lua, &v, "a fade (seconds)")?.max(0.0)})),
                "start" => {
                    let t = num(lua, &v, "a clip's start (seconds)")?;
                    move_clip(lua, id, t, None)
                }
                "pan" => {
                    // the clip's own pan: one pan keyframe (its pan envelope, -100..100)
                    let p = (num(lua, &v, "a clip's pan (-100..100)")? / 100.0).clamp(-1.0, 1.0) as f32;
                    let sh = shared(lua)?;
                    let mut r = editing(&sh)?;
                    count_edit(lua, &mut r)?;
                    let (ti, ci) = clip_ix(lua, &r.s, id)?;
                    let c = &mut r.s.tracks[ti].clips[ci];
                    c.pan_env = vec![(0.0, p)];
                    c.curves.pan_h.clear();
                    Ok(())
                }
                "id" | "length" | "finish" | "track" => Err(err(lua, format!("a clip's {key} can't be set (move, split or copy it)"))),
                _ => Err(unknown(lua, "a clip", &key, CLIP_FIELDS)),
            }
        });
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| {
            look(lua, |s| match s.find_clip(this.0) {
                Some((ti, ci)) => format!("clip \"{}\"", s.tracks[ti].clips[ci].name),
                None => "clip (removed)".into(),
            })
        });
        m.add_meta_method(MetaMethod::Eq, |_, this, o: AnyUserData| Ok(o.borrow::<ClipRef>().is_ok_and(|o| o.0 == this.0)));
        m.add_method("move", |lua, this, (start, track): (LV, LV)| {
            let t = num(lua, &start, "a clip's start (seconds)")?;
            let to = track_arg(lua, &track)?;
            move_clip(lua, this.0, t, to)
        });
        m.add_method("split", |lua, this, at: LV| {
            let t = num(lua, &at, "where to split (seconds)")?;
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            let src = clip_ix(lua, &r.s, this.0)?;
            count_clip(lua, &mut r, src)?;
            let new = r.s.split_clip(this.0, t).ok_or_else(|| err(lua, format!("{t} s is not inside the clip")))?;
            Ok(ClipRef(new))
        });
        m.add_method("copy", |lua, this, (start, track): (LV, LV)| {
            let t = num(lua, &start, "the copy's start (seconds)")?;
            if !(0.0..=crate::panels::TIME_MAX).contains(&t) {
                return Err(err(lua, "the copy's start must be 0 or more"));
            }
            let to = track_arg(lua, &track)?;
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            let (ti, ci) = clip_ix(lua, &r.s, this.0)?;
            count_clip(lua, &mut r, (ti, ci))?;
            let id = r.s.id();
            let c = crate::workflows::duplicate_clip(&r.s.tracks[ti].clips[ci], id, t);
            r.s.tracks[to.unwrap_or(ti)].clips.push(c);
            Ok(ClipRef(id))
        });
        m.add_method("remove", |lua, this, ()| {
            let id = this.0;
            op(lua, |s| {
                let (ti, ci) = clip_at(s, id)?;
                crate::mcp::op_remove_clip(s, &json!({"track": ti, "clip": ci}))
            })?;
            Ok(())
        });
    }
}

fn move_clip(lua: &Lua, id: u64, start: f64, to: Option<usize>) -> mlua::Result<()> {
    op(lua, |s| {
        let (ti, ci) = clip_at(s, id)?;
        let mut a = json!({"track": ti, "clip": ci, "start": start});
        if let Some(to) = to {
            a["to_track"] = json!(to);
        }
        crate::mcp::op_move_clip(s, &a)
    })?;
    Ok(())
}

impl UserData for GroupRef {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, this, key: String| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let g = r.s.track_group(this.0).ok_or_else(|| no_group(lua))?;
            Ok(match key.as_str() {
                "id" => LV::Integer(g.id as i64),
                "name" => LV::String(lua.create_string(&g.name)?),
                "color" => color_table(lua, g.color)?,
                "folded" => LV::Boolean(g.folded),
                "mute" => LV::Boolean(g.mute),
                "solo" => LV::Boolean(g.solo),
                _ => return Err(unknown(lua, "a group", &key, &all(GROUP_FIELDS, GROUP_METHODS))),
            })
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, this, (key, v): (String, LV)| {
            // read before the run is held for the change
            let color = if key == "color" { color_of(lua, &v)? } else { [0; 3] };
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            r.s.track_group(this.0).ok_or_else(|| no_group(lua))?;
            let id = this.0;
            match key.as_str() {
                "name" => {
                    let n = crate::tgroups::short_name(&text(lua, &v, "a group's name")?);
                    if n.trim().is_empty() {
                        return Err(err(lua, "a group's name can't be empty"));
                    }
                    count_edit(lua, &mut r)?;
                    if let Some(g) = r.s.track_group_mut(id) {
                        g.name = n;
                    }
                }
                "color" => {
                    count_edit(lua, &mut r)?;
                    if let Some(g) = r.s.track_group_mut(id) {
                        g.color = color;
                    }
                }
                "folded" => {
                    let f = boolean(lua, &v, "folded")?;
                    count_edit(lua, &mut r)?;
                    r.s.set_group_folded(id, f);
                }
                "mute" | "solo" => {
                    let b = boolean(lua, &v, &key)?;
                    count_edit(lua, &mut r)?;
                    if let Some(g) = r.s.track_group_mut(id) {
                        if key == "mute" { g.mute = b } else { g.solo = b }
                    }
                }
                "id" => return Err(err(lua, "a group's id can't be set")),
                _ => return Err(unknown(lua, "a group", &key, GROUP_FIELDS)),
            }
            r.s.touch();
            Ok(())
        });
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| {
            look(lua, |s| match s.track_group(this.0) {
                Some(g) => format!("group \"{}\"", g.name),
                None => "group (gone)".into(),
            })
        });
        m.add_meta_method(MetaMethod::Eq, |_, this, o: AnyUserData| Ok(o.borrow::<GroupRef>().is_ok_and(|o| o.0 == this.0)));
        m.add_method("tracks", |lua, this, ()| {
            let ids: Vec<u64> = look(lua, |s| s.tracks[s.group_members(this.0)].iter().map(|t| t.id).collect())?;
            lua.create_sequence_from(ids.into_iter().map(TrackRef))
        });
        m.add_method("ungroup", |lua, this, ()| {
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            count_edit(lua, &mut r)?;
            if !r.s.ungroup(this.0) {
                return Err(no_group(lua));
            }
            Ok(())
        });
    }
}

fn effect_slot(lua: &Lua, s: &Session, e: EffectRef) -> mlua::Result<(usize, usize)> {
    let ti = track_ix(lua, s, e.0)?;
    let k = s.tracks[ti].rack.iter().position(|x| x.uid == e.1).ok_or_else(|| err(lua, "that effect is no longer there"))?;
    Ok((ti, k))
}

/// Change an effect slot with the assistant's `set_effect`.
fn set_effect(lua: &Lua, e: EffectRef, args: Value) -> mlua::Result<()> {
    let sh = shared(lua)?;
    let mut r = editing(&sh)?;
    count_edit(lua, &mut r)?;
    let (ti, k) = effect_slot(lua, &r.s, e)?;
    let slot = &mut r.s.tracks[ti].rack[k];
    if let Some(p) = args.get("param").and_then(|v| v.as_str())
        && crate::mcp::knob_paths(&slot.effect).iter().all(|n| !n.eq_ignore_ascii_case(p))
    {
        let names = crate::mcp::knob_paths(&slot.effect);
        let what = format!("{} has no setting", slot.effect.name());
        return Err(no_such(lua, &what, p, names.iter().map(String::as_str), &format!("; its settings: {}", names.join(", "))));
    }
    crate::mcp::op_set_effect_slot(slot, &args).map_err(|m| err(lua, m))?;
    r.s.touch();
    Ok(())
}

impl UserData for EffectRef {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, this, key: String| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let (ti, k) = effect_slot(lua, &r.s, *this)?;
            let e = &r.s.tracks[ti].rack[k];
            Ok(match key.as_str() {
                "name" => LV::String(lua.create_string(e.effect.name())?),
                "index" => LV::Integer(k as i64 + 1),
                "enabled" => LV::Boolean(e.enabled),
                "mix" => LV::Number(e.mix as f64),
                _ => return Err(unknown(lua, "an effect", &key, &all(EFFECT_FIELDS, EFFECT_METHODS))),
            })
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, this, (key, v): (String, LV)| match key.as_str() {
            "enabled" => set_effect(lua, *this, json!({"enabled": boolean(lua, &v, "enabled")?})),
            "mix" => set_effect(lua, *this, json!({"mix": num(lua, &v, "an effect's mix (0..1)")?})),
            "name" | "index" => Err(err(lua, format!("an effect's {key} can't be set"))),
            _ => Err(unknown(lua, "an effect", &key, EFFECT_FIELDS)),
        });
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| {
            look(lua, |s| match effect_slot(lua, s, *this) {
                Ok((ti, k)) => format!("effect \"{}\"", s.tracks[ti].rack[k].effect.name()),
                Err(_) => "effect (removed)".into(),
            })
        });
        m.add_method("set", |lua, this, (param, value): (LV, LV)| {
            let p = text(lua, &param, "a setting's name")?;
            let v = num(lua, &value, "a setting's value")?;
            set_effect(lua, *this, json!({"param": p, "value": v}))
        });
        m.add_method("get", |lua, this, param: LV| {
            let p = text(lua, &param, "a setting's name")?;
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let (ti, k) = effect_slot(lua, &r.s, *this)?;
            let e = &r.s.tracks[ti].rack[k].effect;
            let params = e.auto_params();
            match params.iter().find(|x| x.0.eq_ignore_ascii_case(&p)) {
                Some(x) => Ok(known(x.2)),
                None => Err(no_such(lua, &format!("{} has no setting", e.name()), &p, params.iter().map(|x| x.0.as_str()), "")),
            }
        });
        m.add_method("params", |lua, this, ()| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let (ti, k) = effect_slot(lua, &r.s, *this)?;
            let t = lua.create_table()?;
            for (i, (path, name, value, lo, hi)) in r.s.tracks[ti].rack[k].effect.auto_params().into_iter().enumerate() {
                let p = lua.create_table()?;
                p.set("name", path)?;
                p.set("label", name)?;
                p.set("value", known(value))?;
                p.set("min", lo as f64)?;
                p.set("max", hi as f64)?;
                t.set(i + 1, p)?;
            }
            Ok(t)
        });
    }
}

/// A setting's value for a script: nil while nobody knows it (its plug-in is missing).
fn known(v: f32) -> Option<f64> {
    v.is_finite().then_some(f64::from(v))
}

fn seed_state(seed: u64) -> u64 {
    // splitmix64 of the seed: never 0
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn next_random(r: &mut Run) -> f64 {
    // xorshift64*
    let mut x = r.rng;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    r.rng = x;
    (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
}

fn install_api(lua: &Lua) -> mlua::Result<()> {
    let g = lua.globals();
    // a sort without a comparison never pauses: past a million items it would hold up the window
    // (a million take about 0.1 s), so a bigger one is refused
    let table: mlua::Table = g.get("table")?;
    let sort: mlua::Function = table.get("sort")?;
    table.set(
        "sort",
        lua.create_function(move |lua, (t, cmp): (LV, LV)| {
            if let LV::Table(tt) = &t
                && tt.raw_len() > SORT_LIMIT
            {
                return Err(err(lua, format!("table.sort sorts at most {SORT_LIMIT} items at once (this table has {})", tt.raw_len())));
            }
            sort.call::<()>((t, cmp))
        })?,
    )?;
    guard_searches(lua, &g.get("string")?)?;
    // nothing that loads code or changes environments
    for name in ["getfenv", "setfenv", "loadstring", "require", "collectgarbage", "load", "dofile", "loadfile"] {
        g.set(name, LV::Nil)?;
    }
    g.set(
        "print",
        lua.create_function(|lua, args: MultiValue| {
            let tostring: mlua::Function = lua.globals().get("tostring")?;
            let mut parts = vec![];
            for a in args {
                let s: String = tostring.call(a)?;
                parts.push(s);
            }
            let line = parts.join("\t");
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            if r.out.len() + line.len() + 1 > OUTPUT_LIMIT {
                return Err(over_limit(lua, &mut r, format!("the script printed more than {} KB", OUTPUT_LIMIT / 1024)));
            }
            r.out.push_str(&line);
            r.out.push('\n');
            Ok(())
        })?,
    )?;
    // a clock, and nothing else of os
    let os = lua.create_table()?;
    os.set(
        "clock",
        lua.create_function(|lua, ()| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            Ok(r.started.elapsed().as_secs_f64())
        })?,
    )?;
    g.set("os", os)?;
    // seeded random numbers (the run's `seed`; `math.randomseed` starts again)
    let math: mlua::Table = g.get("math")?;
    math.set(
        "random",
        lua.create_function(|lua, (a, b): (LV, LV)| {
            let sh = shared(lua)?;
            let x = next_random(&mut *editing(&sh)?);
            match (a.is_nil(), b.is_nil()) {
                (true, _) => Ok(LV::Number(x)),
                (false, true) => {
                    let m = num(lua, &a, "random's upper bound")?.floor();
                    if m < 1.0 {
                        return Err(err(lua, "random(m) needs m of 1 or more"));
                    }
                    Ok(LV::Integer(1 + (x * m) as i64))
                }
                (false, false) => {
                    let lo = num(lua, &a, "random's lower bound")?.floor();
                    let hi = num(lua, &b, "random's upper bound")?.floor();
                    if hi < lo {
                        return Err(err(lua, "random(m, n) needs m <= n"));
                    }
                    Ok(LV::Integer(lo as i64 + (x * (hi - lo + 1.0)) as i64))
                }
            }
        })?,
    )?;
    math.set(
        "randomseed",
        lua.create_function(|lua, seed: LV| {
            let s = num(lua, &seed, "randomseed's seed")?;
            let sh = shared(lua)?;
            editing(&sh)?.rng = seed_state(s as i64 as u64);
            Ok(())
        })?,
    )?;
    g.set("session", session_table(lua)?)?;
    Ok(())
}

/// The string searches whose loops in Luau never pause (ISSUES #891). A plain `find` and a
/// `split` compare the wanted text again at every place that starts like it, hours of work for
/// two long texts: these run here instead, in time that grows with the text alone, with the same
/// results. A pattern's `[set]` is read again for every character: a long one over a long text is
/// refused.
fn guard_searches(lua: &Lua, string: &mlua::Table) -> mlua::Result<()> {
    let find: mlua::Function = string.get("find")?;
    string.set(
        "find",
        lua.create_function(move |lua, (t, p, init, plain): (LV, LV, LV, LV)| {
            if let (LV::String(ts), LV::String(ps)) = (&t, &p)
                && (!matches!(plain, LV::Nil | LV::Boolean(false)) || !ps.as_bytes().iter().any(|c| b"^$*+?.([%-".contains(c)))
                && let Ok(init) = Option::<i64>::from_lua(init.clone(), lua)
            {
                let (ts, ps) = (ts.as_bytes(), ps.as_bytes());
                // from 1; from the end when negative, as Luau counts
                let from = match init.unwrap_or(1) {
                    i if i < 0 => (ts.len() as i64 + i).max(0),
                    i => i.max(1) - 1,
                };
                let hit = usize::try_from(from).ok().and_then(|f| Some(f + memchr::memmem::find(ts.get(f..)?, &ps)?));
                return Ok(match hit {
                    Some(at) => vec![LV::Integer(at as i64 + 1), LV::Integer((at + ps.len()) as i64)],
                    None => vec![LV::Nil],
                }
                .into_iter()
                .collect::<MultiValue>());
            }
            set_work(lua, "find", &t, &p)?;
            find.call::<MultiValue>((t, p, init, plain))
        })?,
    )?;
    let split: mlua::Function = string.get("split")?;
    string.set(
        "split",
        lua.create_function(move |lua, (t, sep): (LV, LV)| {
            if let (LV::String(ts), LV::String(ss)) = (&t, &sep)
                && ss.as_bytes().len() > 1
            {
                let (ts, ss) = (ts.as_bytes(), ss.as_bytes());
                let out = lua.create_table()?;
                let mut from = 0;
                for at in memchr::memmem::find_iter(&ts, &ss) {
                    out.raw_push(lua.create_string(&ts[from..at])?)?;
                    from = at + ss.len();
                }
                out.raw_push(lua.create_string(&ts[from..])?)?;
                return Ok(out);
            }
            split.call::<mlua::Table>((t, sep))
        })?,
    )?;
    for name in ["match", "gmatch", "gsub"] {
        let f: mlua::Function = string.get(name)?;
        string.set(
            name,
            lua.create_function(move |lua, args: MultiValue| {
                if let (Some(t), Some(p)) = (args.front(), args.get(1)) {
                    set_work(lua, name, t, p)?;
                }
                f.call::<MultiValue>(args)
            })?,
        )?;
    }
    Ok(())
}

/// Refuse a search of `t` for the pattern `p` when its `[set]` would be read too often.
fn set_work(lua: &Lua, call: &str, t: &LV, p: &LV) -> mlua::Result<()> {
    if let (LV::String(t), LV::String(p)) = (t, p)
        && let (t, p) = (t.as_bytes(), p.as_bytes())
        && t.len().saturating_mul(p.len()) > SET_WORK_LIMIT
        && p.contains(&b'[')
    {
        return Err(err(lua, format!("string.{call}: a pattern of {} characters with a [set] over a text of {} would hold up the window: use a shorter set or a shorter text", p.len(), t.len())));
    }
    Ok(())
}

fn session_table(lua: &Lua) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    t.set(
        "tracks",
        lua.create_function(|lua, ()| {
            let ids = look(lua, Session::track_ids)?;
            lua.create_sequence_from(ids.into_iter().map(TrackRef))
        })?,
    )?;
    t.set(
        "track",
        lua.create_function(|lua, which: LV| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let ti = match &which {
                LV::Integer(_) | LV::Number(_) => {
                    let n = num(lua, &which, "a track's number")?;
                    let len = r.s.tracks.len();
                    if n < 1.0 || n > len as f64 || n.fract() != 0.0 {
                        return Err(err(lua, format!("there is no track {n} (the session has {len})")));
                    }
                    n as usize - 1
                }
                LV::String(_) => find_track(lua, &r.s, &text(lua, &which, "a track's name")?)?,
                _ => return Err(err(lua, "session.track takes a track's number or name")),
            };
            Ok(TrackRef(r.s.tracks[ti].id))
        })?,
    )?;
    t.set(
        "add_track",
        lua.create_function(|lua, opts: LV| {
            let (mut name, mut stereo, mut bus) = (None, true, false);
            match &opts {
                LV::Nil => {}
                LV::Table(o) => {
                    for pair in o.clone().pairs::<String, LV>() {
                        let (k, v) = pair?;
                        match k.as_str() {
                            "name" => name = Some(text(lua, &v, "the track's name")?),
                            "stereo" => stereo = boolean(lua, &v, "stereo")?,
                            "bus" => bus = boolean(lua, &v, "bus")?,
                            _ => return Err(unknown(lua, "add_track's options", &k, &["name", "stereo", "bus"])),
                        }
                    }
                }
                LV::String(_) => name = Some(text(lua, &opts, "the track's name")?),
                _ => return Err(err(lua, "add_track takes {name=, stereo=, bus=} or a name")),
            }
            let r = op(lua, |s| {
                if bus {
                    if s.tracks.len() >= 256 {
                        return Err("the session has 256 tracks already".into());
                    }
                    let i = s.add_bus();
                    if let Some(n) = &name {
                        s.tracks[i].name = crate::tgroups::short_name(n);
                    }
                    return Ok(json!({"track": i}));
                }
                let mut a = json!({"stereo": stereo});
                if let Some(n) = &name {
                    a["name"] = json!(n);
                }
                crate::mcp::op_add_track(s, &a)
            })?;
            let i = r.get("track").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            look(lua, |s| TrackRef(s.tracks.get(i).map_or(0, |t| t.id)))
        })?,
    )?;
    t.set(
        "clips",
        lua.create_function(|lua, ()| {
            let ids: Vec<u64> = look(lua, |s| s.tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.id)).collect())?;
            lua.create_sequence_from(ids.into_iter().map(ClipRef))
        })?,
    )?;
    t.set(
        "groups",
        lua.create_function(|lua, ()| {
            let ids: Vec<u64> = look(lua, |s| s.track_groups.iter().map(|g| g.id).collect())?;
            lua.create_sequence_from(ids.into_iter().map(GroupRef))
        })?,
    )?;
    t.set(
        "group",
        lua.create_function(|lua, name: LV| {
            let name = text(lua, &name, "a group's name")?;
            look(lua, |s| {
                let i = named(lua, "no group is called", &name, s.track_groups.iter().map(|g| g.name.as_str()))?;
                Ok(GroupRef(s.track_groups[i].id))
            })?
        })?,
    )?;
    t.set(
        "group_tracks",
        lua.create_function(|lua, (list, name): (LV, LV)| {
            let LV::Table(list) = list else { return Err(err(lua, "group_tracks takes a table of tracks")) };
            let mut ids = vec![];
            for v in list.sequence_values::<LV>() {
                let v = v?;
                let ti = track_arg(lua, &v)?.ok_or_else(|| err(lua, "group_tracks takes a table of tracks"))?;
                ids.push(look(lua, |s| s.tracks[ti].id)?);
            }
            if ids.is_empty() {
                return Err(err(lua, "group_tracks needs at least one track"));
            }
            let name = if name.is_nil() { None } else { Some(text(lua, &name, "the group's name")?) };
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            count_edit(lua, &mut r)?;
            let g = r.s.group_tracks(&ids).ok_or_else(|| err(lua, "those tracks are no longer there"))?;
            if let Some(n) = name {
                let n = crate::tgroups::short_name(&n);
                if let Some(gm) = r.s.track_group_mut(g)
                    && !n.trim().is_empty()
                {
                    gm.name = n;
                }
            }
            Ok(GroupRef(g))
        })?,
    )?;
    t.set(
        "markers",
        lua.create_function(|lua, ()| {
            let sh = shared(lua)?;
            let r = reading(&sh)?;
            let t = lua.create_table()?;
            for (i, m) in r.s.markers.iter().enumerate() {
                let x = lua.create_table()?;
                x.set("name", m.name.clone())?;
                x.set("time", m.time)?;
                t.set(i + 1, x)?;
            }
            Ok(t)
        })?,
    )?;
    t.set(
        "add_marker",
        lua.create_function(|lua, (time, name): (LV, LV)| {
            let t = num(lua, &time, "a marker's time (seconds)")?;
            let mut a = json!({"seconds": t});
            if !name.is_nil() {
                a["name"] = json!(text(lua, &name, "a marker's name")?);
            }
            op(lua, |s| crate::mcp::op_add_marker(s, &a, &|n| format!("Marker {n:02}")).map(|t| json!(t)))?;
            Ok(())
        })?,
    )?;
    t.set(
        "selection",
        lua.create_function(|lua, ()| {
            look(lua, |s| match s.selection {
                Some((a, b)) => (LV::Number(a), LV::Number(b)),
                None => (LV::Nil, LV::Nil),
            })
        })?,
    )?;
    t.set(
        "set_selection",
        lua.create_function(|lua, (a, b): (LV, LV)| {
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            if a.is_nil() && b.is_nil() {
                (r.s.selection, r.placed.selection) = (None, true);
                return Ok(());
            }
            let (a, b) = (num(lua, &a, "the selection's start")?, num(lua, &b, "the selection's end")?);
            if !(0.0 <= a && a < b && b <= crate::panels::TIME_MAX) {
                return Err(err(lua, "the selection needs 0 <= start < end"));
            }
            (r.s.selection, r.placed.selection) = (Some((a, b)), true);
            Ok(())
        })?,
    )?;
    t.set(
        "playhead",
        lua.create_function(|lua, ()| look(lua, |s| s.cursor))?,
    )?;
    t.set(
        "set_playhead",
        lua.create_function(|lua, at: LV| {
            let t = num(lua, &at, "the playhead (seconds)")?;
            if !(0.0..=crate::panels::TIME_MAX).contains(&t) {
                return Err(err(lua, "the playhead must be 0 or more"));
            }
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            (r.s.cursor, r.placed.cursor) = (t, true);
            Ok(())
        })?,
    )?;
    t.set(
        "tempo",
        lua.create_function(|lua, ()| look(lua, |s| s.metronome.bpm as f64))?,
    )?;
    t.set(
        "set_tempo",
        lua.create_function(|lua, bpm: LV| {
            let b = num(lua, &bpm, "the tempo (beats a minute)")?;
            if !(20.0..=400.0).contains(&b) {
                return Err(err(lua, "the tempo must be 20..400 beats a minute"));
            }
            let sh = shared(lua)?;
            let mut r = editing(&sh)?;
            count_edit(lua, &mut r)?;
            r.s.metronome.bpm = b as _;
            r.s.touch();
            Ok(())
        })?,
    )?;
    t.set(
        "length",
        lua.create_function(|lua, ()| look(lua, |s| s.length()))?,
    )?;
    t.set(
        "rate",
        lua.create_function(|lua, ()| look(lua, |s| s.rate))?,
    )?;
    Ok(t)
}

// ---- what changed

/// What changes from `a` to `b`, in words: tracks, clips, groups, markers, tempo, playhead and
/// selection; at most `CHANGES_LIMIT` lines.
pub fn describe_changes(a: &Session, b: &Session, placed: Placed) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let tname = |t: &crate::session::Track| format!("track \"{}\"", t.name);
    for t in &b.tracks {
        match a.tracks.iter().find(|o| o.id == t.id) {
            None => out.push(format!("new {}{}", tname(t), if t.bus { " (bus)" } else { "" })),
            Some(o) => {
                let mut d = vec![];
                if o.name != t.name {
                    d.push(format!("renamed \"{}\"", t.name));
                }
                if o.volume_db != t.volume_db {
                    d.push(format!("volume {:.1} \u{2192} {:.1} dB", o.volume_db, t.volume_db));
                }
                if o.pan != t.pan {
                    d.push(format!("pan {:.0} \u{2192} {:.0}", o.pan * 100.0, t.pan * 100.0));
                }
                if o.mute != t.mute {
                    d.push(if t.mute { "muted".into() } else { "unmuted".into() });
                }
                if o.solo != t.solo {
                    d.push(if t.solo { "soloed".into() } else { "solo off".into() });
                }
                if o.color != t.color {
                    d.push("colour".into());
                }
                if o.io.output != t.io.output {
                    d.push(format!("output {}", b.route_label(&t.io.output)));
                }
                if o.send != t.send {
                    d.push("send".into());
                }
                if o.rack.len() != t.rack.len() {
                    d.push(format!("{} effect(s)", t.rack.len()));
                } else if o.rack != t.rack {
                    d.push("effect settings".into());
                }
                if o.vol_env != t.vol_env {
                    d.push(format!("{} volume point(s)", t.vol_env.len()));
                }
                if o.auto.pan_env != t.auto.pan_env {
                    d.push(format!("{} pan point(s)", t.auto.pan_env.len()));
                }
                if o.group != t.group {
                    d.push(match t.group.and_then(|g| b.track_group(g)) {
                        Some(g) => format!("in group \"{}\"", g.name),
                        None => "out of its group".into(),
                    });
                }
                if !d.is_empty() {
                    out.push(format!("{}: {}", tname(t), d.join(", ")));
                }
            }
        }
    }
    for o in &a.tracks {
        if !b.tracks.iter().any(|t| t.id == o.id) {
            out.push(format!("{} removed", tname(o)));
        }
    }
    let (oa, ob): (Vec<u64>, Vec<u64>) = (a.track_ids().into_iter().filter(|i| has_track(b, *i)).collect(), b.track_ids().into_iter().filter(|i| has_track(a, *i)).collect());
    if oa != ob {
        out.push("tracks in another order".into());
    }
    // clips
    fn clips(s: &Session) -> std::collections::BTreeMap<u64, (u64, &crate::session::Clip)> {
        s.tracks.iter().flat_map(|t| t.clips.iter().map(move |c| (c.id, (t.id, c)))).collect()
    }
    let (ca, cb) = (clips(a), clips(b));
    let track_name = |s: &Session, id: u64| s.tracks.iter().find(|t| t.id == id).map(|t| t.name.clone()).unwrap_or_default();
    for (id, (tb, c)) in &cb {
        match ca.get(id) {
            None => out.push(format!("new clip \"{}\" on \"{}\" at {:.3} s", c.name, track_name(b, *tb), c.start)),
            Some((ta, o)) => {
                let mut d = vec![];
                if ta != tb {
                    d.push(format!("moved to \"{}\"", track_name(b, *tb)));
                }
                if o.start != c.start {
                    d.push(format!("start {:.3} \u{2192} {:.3} s", o.start, c.start));
                }
                if o.len != c.len {
                    d.push(format!("length {:.3} \u{2192} {:.3} s", o.len, c.len));
                }
                if o.gain_db != c.gain_db {
                    d.push(format!("gain {:.1} \u{2192} {:.1} dB", o.gain_db, c.gain_db));
                }
                if o.fade_in != c.fade_in {
                    d.push(format!("fade-in {:.3} s", c.fade_in));
                }
                if o.fade_out != c.fade_out {
                    d.push(format!("fade-out {:.3} s", c.fade_out));
                }
                if o.pan_env != c.pan_env {
                    d.push(format!("pan {:.0}", c.pan_env.first().map(|p| p.1).unwrap_or(0.0) * 100.0));
                }
                if o.muted != c.muted {
                    d.push(if c.muted { "muted".into() } else { "unmuted".into() });
                }
                if o.name != c.name {
                    d.push(format!("renamed \"{}\"", c.name));
                }
                if !d.is_empty() {
                    out.push(format!("clip \"{}\" on \"{}\": {}", c.name, track_name(b, *tb), d.join(", ")));
                }
            }
        }
    }
    for (id, (ta, o)) in &ca {
        if !cb.contains_key(id) {
            out.push(format!("clip \"{}\" on \"{}\" removed", o.name, track_name(a, *ta)));
        }
    }
    // groups
    for g in &b.track_groups {
        match a.track_groups.iter().find(|o| o.id == g.id) {
            None => out.push(format!("new group \"{}\" ({} tracks)", g.name, b.group_members(g.id).len())),
            Some(o) if o != g => {
                let mut d = vec![];
                if o.name != g.name {
                    d.push(format!("renamed \"{}\"", g.name));
                }
                if o.mute != g.mute {
                    d.push(if g.mute { "muted".into() } else { "unmuted".into() });
                }
                if o.solo != g.solo {
                    d.push(if g.solo { "soloed".into() } else { "solo off".into() });
                }
                if o.folded != g.folded {
                    d.push(if g.folded { "folded".into() } else { "opened".into() });
                }
                if o.color != g.color {
                    d.push("colour".into());
                }
                if !d.is_empty() {
                    out.push(format!("group \"{}\": {}", g.name, d.join(", ")));
                }
            }
            _ => {}
        }
    }
    for o in &a.track_groups {
        if !b.track_groups.iter().any(|g| g.id == o.id) {
            out.push(format!("group \"{}\" taken apart", o.name));
        }
    }
    if a.markers != b.markers {
        out.push(format!("markers: {} \u{2192} {}", a.markers.len(), b.markers.len()));
    }
    if a.metronome != b.metronome {
        out.push(format!("tempo {} \u{2192} {}", a.metronome.bpm, b.metronome.bpm));
    }
    if placed.selection {
        out.push(match b.selection {
            Some((x, y)) => format!("selection {x:.3}-{y:.3} s"),
            None => "no selection".into(),
        });
    }
    if placed.cursor {
        out.push(format!("playhead at {:.3} s", b.cursor));
    }
    if out.len() > CHANGES_LIMIT {
        let more = out.len() - CHANGES_LIMIT;
        out.truncate(CHANGES_LIMIT);
        out.push(format!("... and {more} more"));
    }
    out
}

fn has_track(s: &Session, id: u64) -> bool {
    s.tracks.iter().any(|t| t.id == id)
}

/// The groups' folding (a view, in no undo step).
fn folds(s: &Session) -> Vec<(u64, bool)> {
    s.track_groups.iter().map(|g| (g.id, g.folded)).collect()
}

/// Put what a finished run changed from `before` to `after` into `s`: its content (`edited`: it
/// differs; the undo step is the caller's) with the id counter, and the playhead, the selection
/// and the folding only where the script itself set them (`placed`), as the person or playback may have
/// moved them meanwhile (ISSUES #889). The selected track stays the same track (ISSUES #894), and the
/// person's picks that point at what is gone are let go.
pub fn apply(s: &mut Session, before: &Session, after: &Session, placed: Placed, edited: bool) {
    if edited {
        let selected = s.tracks.get(s.selected_track).map(|t| t.id);
        s.set_hist_state(&after.hist_state());
        s.next_id = s.next_id.max(after.next_id);
        s.selected_track = selected
            .and_then(|id| s.tracks.iter().position(|t| t.id == id))
            .unwrap_or(after.selected_track)
            .min(s.tracks.len().saturating_sub(1));
        s.picked_tracks = s.picked_tracks.iter().copied().filter(|t| has_track(after, *t)).collect();
        s.prune_selection();
    }
    let was = folds(before);
    for (id, folded) in folds(after) {
        if !was.contains(&(id, folded)) {
            s.set_group_folded(id, folded);
        }
    }
    if placed.cursor {
        s.cursor = after.cursor;
    }
    if placed.selection {
        s.selection = after.selection;
    }
}

// ---- in the app

/// A run in progress, with whom to answer when it ends (an assistant's request waits for it).
pub struct ScriptJob {
    pub run: ScriptRun,
    /// The undo step's name ("Assistant: <name>" for an assistant's script).
    pub label: String,
    pub reply: Option<ScriptReply>,
    /// Whose turn it was in the line of the assistant's edits, when a call of the assistant's started it: those
    /// behind it wait for its end.
    pub turn: Option<crate::waiting::Turn>,
    /// The code it runs (the Script window marks an error's line when it is the window's text).
    pub code: String,
}

/// The assistant's request a run answers.
pub struct ScriptReply {
    pub msg: Value,
    pub tx: std::sync::mpsc::Sender<Option<Value>>,
    /// When it came in (see `mcp::McpRequest::arrived`).
    pub arrived: Instant,
}

impl ScriptReply {
    /// Its client was told that no answer came, and may have sent the script again.
    fn late(&self) -> bool {
        self.arrived.elapsed() >= crate::mcp::REPLY_WAIT
    }
}

/// A script's name as an assistant gave it, for the undo step and the Allow window: one line of at
/// most 64 characters, nothing invisible. None when nothing is left.
pub fn script_name(name: &str) -> Option<String> {
    let n: String = name.chars().filter(|c| !c.is_control() && !crate::script_panel::hidden(*c)).take(64).collect();
    Some(n.trim().to_string()).filter(|n| !n.is_empty())
}

/// A run's options from an assistant's arguments.
pub fn opts_from_args(args: &Value) -> Result<RunOpts, String> {
    let name = args.get("name").and_then(|v| v.as_str()).and_then(script_name).unwrap_or_else(|| "Script".into());
    let trial = match args.get("trial") {
        None | Some(Value::Null) => false,
        Some(v) => v.as_bool().ok_or("trial must be true or false")?,
    };
    let seed = match args.get("seed") {
        None | Some(Value::Null) => 0,
        Some(v) => v.as_u64().ok_or("seed must be a whole number, 0 or more")?,
    };
    Ok(RunOpts { name, trial, seed })
}

impl crate::app::App {
    /// Start a script on the open session (one at a time); it runs a slice each frame.
    pub fn script_start(&mut self, code: &str, opts: RunOpts, label: String) -> Result<(), Box<ScriptReport>> {
        let fail = |m: &str| Box::new(ScriptReport { name: opts.name.clone(), trial: opts.trial, error: Some(m.to_string()), ..Default::default() });
        if self.extra.script.is_some() {
            return Err(fail("another script is running: wait for it, or stop it"));
        }
        let Some(s) = self.session.as_ref() else {
            return Err(fail("open a multitrack session first"));
        };
        // (a trial run makes nothing that an edit could wait for)
        let turn = self.turn().filter(|_| !opts.trial);
        let run = ScriptRun::start(s, code, opts)?;
        self.extra.script = Some(ScriptJob { run, label, reply: None, turn, code: code.to_string() });
        Ok(())
    }

    /// Stop the running script: nothing of it is applied.
    pub fn script_stop(&mut self) {
        if let Some(j) = self.extra.script.as_mut() {
            j.run.stop("stopped");
        }
    }

    /// One slice of the running script; its report when it ended (then applied, or not).
    pub fn script_tick(&mut self, ctx: Option<&egui::Context>) -> Option<ScriptReport> {
        let job = self.extra.script.as_mut()?;
        let step = job.run.step(SLICE);
        // the assistant was told its request timed out and may send the script again: applied
        // now, its edits would be there twice (ISSUES #895)
        let late = job.reply.as_ref().is_some_and(ScriptReply::late);
        let step = match step {
            Step::Done(mut rep, Some(_)) if late => {
                (rep.ok, rep.error, rep.changes) = (false, Some(crate::mcp::TOO_LATE.into()), vec![]);
                Step::Done(rep, None)
            }
            Step::Running if late => {
                job.run.stop(crate::mcp::TOO_LATE);
                Step::Running
            }
            step => step,
        };
        match step {
            Step::Running => {
                if let Some(c) = ctx {
                    c.request_repaint();
                }
                None
            }
            Step::Done(rep, after) => {
                let job = self.extra.script.take()?;
                let rep = match job.turn {
                    Some(at) => self.in_turn(at, &[("run_script".into(), Value::Null)], |app| {
                        let rep = app.script_finish(&job, rep, after);
                        if rep.error.is_none() && !rep.stale {
                            app.ran();
                        }
                        rep
                    }),
                    None => self.script_finish(&job, rep, after),
                };
                self.script_doc_after_run(&rep, &job.code);
                if let Some(ScriptReply { msg, tx, .. }) = job.reply {
                    if rep.applied {
                        self.note_changes("assistant");
                        self.status = format!("Assistant: script \"{}\"", rep.name);
                    }
                    self.script_log(&rep);
                    let _ = tx.send(Some(crate::mcp::tool_answer(&msg, Ok(rep.to_json()))));
                }
                self.extra.script_last = Some(rep.clone());
                Some(rep)
            }
        }
    }

    fn script_log(&mut self, rep: &ScriptReport) {
        let what = match (&rep.error, rep.stale, rep.applied) {
            (Some(e), _, _) => format!("script \"{}\" failed: {e}", rep.name),
            (None, true, _) => format!("script \"{}\" not applied: the session changed meanwhile", rep.name),
            (None, false, true) => format!("script \"{}\" ok: {} change(s)", rep.name, rep.changes.len()),
            (None, false, false) => format!("script \"{}\" ok, nothing applied ({} change(s))", rep.name, rep.changes.len()),
        };
        crate::console::log(crate::console::Level::Info, "script", &what);
    }

    /// Apply a finished run: one undo step when it changed the session's content. A trial, a run
    /// that changed nothing, and one the session changed under (it says so) apply nothing.
    fn script_finish(&mut self, job: &ScriptJob, mut rep: ScriptReport, after: Option<Box<Session>>) -> ScriptReport {
        let (Some(after), true, false) = (after, rep.ok, rep.trial) else { return rep };
        let Some(s) = self.session.as_mut() else { return rep };
        if s.uid != job.run.base_uid || s.revision != job.run.base_revision {
            rep.stale = true;
            rep.output.push_str("(not applied: the session changed while the script ran; run it again)\n");
            return rep;
        }
        // against the session as it was when the script started: playback moves the playhead
        // without a change of the revision (ISSUES #889)
        let before = &job.run.before;
        let edited = after.hist_state() != before.hist_state();
        let placed = job.run.run.borrow().placed;
        if !edited && !placed.cursor && !placed.selection && folds(&after) == folds(before) {
            return rep;
        }
        let moved = after.track_ids() != s.track_ids();
        let change = |app: &mut Self| {
            if let Some(s) = app.session.as_mut() {
                apply(s, before, &after, placed, edited);
            }
            if moved {
                app.forget_track_windows();
            }
            if edited {
                app.forget_picked_keys();
                app.session_push(&job.label);
            }
        };
        // (an assistant's script is a change the person allowed)
        if job.turn.is_some() {
            let done = |app: &mut Self| {
                change(app);
                Ok::<(), ()>(())
            };
            self.allowed_change(|app| _ = app.own_call("run_script", &Value::Null, done));
        } else {
            change(self);
        }
        rep.applied = true;
        rep.undo_step = edited;
        rep
    }

    /// Run a script to its end here (tests, and an assistant's call made directly).
    pub fn run_script_now(&mut self, code: &str, opts: RunOpts, label: &str) -> ScriptReport {
        if let Err(r) = self.script_start(code, opts, label.to_string()) {
            return *r;
        }
        loop {
            if let Some(r) = self.script_tick(None) {
                return r;
            }
        }
    }
}
