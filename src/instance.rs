//! One AudioCraft at a time for files that are opened from outside (a double-click, "Open
//! with", a file dropped on the program): when AudioCraft is already running, the new start
//! hands it the files and closes at once, instead of starting a whole second AudioCraft (its
//! window, audio device and plug-in list) for every file.
//!
//! The running AudioCraft listens on this computer only (127.0.0.1) on a port of its own choice
//! and writes `instance.json` (its port and a secret token) beside the preferences. A start
//! with files reads it, connects, sends the token and the paths, and waits for "ok". Anything
//! that fails (no AudioCraft running, an old one that does not listen, a stale file) simply
//! starts AudioCraft as before.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long a new start waits to reach the running AudioCraft before starting on its own.
const WAIT: Duration = Duration::from_millis(1500);

/// How long the running AudioCraft gives a request to arrive, whole (a deadline, not a time per
/// read: a program trickling a byte now and then never holds the listener; REVIEW item 28). A
/// new start waits for the answer longer than this (`ANSWER`), so a request is never taken by
/// both: once sent, the running AudioCraft has answered (or given up on it) before the new
/// start would open a window.
const READ: Duration = Duration::from_secs(2);
const ANSWER: Duration = Duration::from_secs(6);

/// The most paths one hand-over takes; more and the new start opens them itself (REVIEW 73).
const MAX_PATHS: usize = 256;

/// The most bytes of one request line.
const MAX_LINE: u64 = 128 * 1024;

/// The most hand-over connections served at once (each on its own short-lived thread).
const MAX_CONNECTIONS: usize = 4;

fn info_path() -> Option<PathBuf> {
    Some(crate::prefs::path()?.parent()?.join("instance.json"))
}

/// One hand-over request, as a line of JSON: `{"token": "...", "open": ["path", ...]}`.
pub fn request_line(token: &str, files: &[PathBuf]) -> String {
    let open: Vec<String> = files.iter().map(|p| p.to_string_lossy().to_string()).collect();
    format!("{}\n", serde_json::json!({ "token": token, "open": open }))
}

/// A request that only asks whether this AudioCraft is there (REVIEW item 72).
fn ping_line(token: &str) -> String {
    format!("{}\n", serde_json::json!({ "token": token, "ping": true }))
}

/// What a request line asks, if its token is the right one.
#[derive(Debug, PartialEq)]
enum Request {
    Open(Vec<PathBuf>),
    Ping,
}

/// The paths of a request line, if its token is the right one. Only absolute paths (a real
/// sender makes them so; a relative one would open from the running AudioCraft's own working
/// folder, REVIEW item 198); none left, or more than `MAX_PATHS` (the rest would vanish, item
/// 73): refused, and the new start opens them itself.
#[cfg(test)]
pub fn parse_request(line: &str, token: &str) -> Option<Vec<PathBuf>> {
    match parse(line, token)? {
        Request::Open(p) => Some(p),
        Request::Ping => None,
    }
}

fn parse(line: &str, token: &str) -> Option<Request> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    let given = v.get("token")?.as_str()?;
    if !crate::mcp::same_secret(given, token) {
        return None;
    }
    if v.get("ping").and_then(|p| p.as_bool()) == Some(true) {
        return Some(Request::Ping);
    }
    let list = v.get("open")?.as_array()?;
    if list.len() > MAX_PATHS {
        return None;
    }
    // every entry an absolute path, or the whole request is refused (the new start then opens
    // them all itself): one left out was dropped without a word (ISSUES #379)
    let mut paths: Vec<PathBuf> = Vec::with_capacity(list.len());
    for p in list {
        let p = PathBuf::from(p.as_str().filter(|p| !p.is_empty())?);
        if !p.is_absolute() {
            return None;
        }
        paths.push(p);
    }
    (!paths.is_empty()).then_some(Request::Open(paths))
}

/// The first line a new start sends: a fresh challenge, and nothing else (no token, no path).
fn hello_line(nonce: &str) -> String {
    format!("{}\n", serde_json::json!({ "hello": nonce }))
}

/// The listener's answer to a challenge: a hash of its proof (written in `instance.json`, which
/// only this account can read) and the challenge. Only the AudioCraft that wrote the record can
/// give it, and the proof itself never crosses the connection (ISSUES.md #505).
fn proof_line(proof: &str, nonce: &str) -> String {
    let mut h = crate::sha256::Sha256::default();
    h.update(proof.as_bytes());
    h.update(b"|");
    h.update(nonce.as_bytes());
    format!("proof {}\n", h.hex())
}

/// The challenge of a hello line, if `line` is one.
fn hello_of(line: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    v.get("hello")?.as_str().filter(|n| !n.is_empty() && n.len() <= 128).map(str::to_string)
}

/// One short answer line from `s` (at most `max` bytes, before its read timeout).
fn short_line(s: &TcpStream, max: usize, deadline: Instant) -> String {
    // read against a deadline, not a timeout per read: a program answering one byte at a time
    // held a new start for minutes (ISSUES #675)
    let mut buf: Vec<u8> = Vec::new();
    let mut piece = [0u8; 256];
    let mut r = s;
    while buf.len() < max {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let _ = s.set_read_timeout(Some(left));
        let want = (max - buf.len()).min(piece.len());
        match r.read(&mut piece[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                buf.extend_from_slice(&piece[..n]);
                if let Some(i) = buf.iter().position(|b| *b == b'\n') {
                    buf.truncate(i + 1);
                    break;
                }
            }
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

/// The answer that proves the listener is the AudioCraft that wrote `instance.json`: "ok" and
/// the proof written there, which only this account can read (REVIEW item 66).
fn ok_line(proof: &str) -> String {
    format!("ok {proof}\n")
}

/// Send `line` to the AudioCraft `info` names; true when it answered with its proof. The answer
/// is read through a small window: a program on a stale port streaming bytes never grows this
/// start's memory (REVIEW item 67).
fn ask(info: &serde_json::Value, line: &str, wait: Duration) -> bool {
    let (Some(port), Some(proof)) = (
        info.get("port").and_then(|p| p.as_u64()).and_then(|p| u16::try_from(p).ok()),
        info.get("proof").and_then(|t| t.as_str()),
    ) else {
        return false;
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, wait) else {
        return false;
    };
    let _ = s.set_write_timeout(Some(WAIT));
    // it proves itself first: a program that took a stale port gets no token and no path
    // (ISSUES.md #505)
    let nonce = crate::mcp::new_token();
    if s.write_all(hello_line(&nonce).as_bytes()).is_err() {
        return false;
    }
    if short_line(&s, 256, Instant::now() + wait.max(Duration::from_millis(500))) != proof_line(proof, &nonce) {
        return false;
    }
    if s.write_all(line.as_bytes()).is_err() {
        return false;
    }
    short_line(&s, 256, Instant::now() + ANSWER) == ok_line(proof)
}

/// Hand `files` to the AudioCraft already running. True when it took them (this start can
/// close); false to start normally.
pub fn hand_over(files: &[PathBuf]) -> bool {
    if files.is_empty() || cfg!(test) {
        return false;
    }
    let Some(info) = info_path().and_then(|p| std::fs::read_to_string(p).ok()) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&info) else {
        return false;
    };
    hand_over_to(&v, files)
}

/// `hand_over` to the AudioCraft that `info` (an `instance.json`) names.
fn hand_over_to(info: &serde_json::Value, files: &[PathBuf]) -> bool {
    // more than one hand-over takes: this start opens them all itself (REVIEW item 73); so
    // does a name that is no valid Unicode, which the request's text would change (item 68)
    if files.len() > MAX_PATHS || files.iter().any(|p| p.to_str().is_none()) {
        return false;
    }
    let Some(token) = info.get("token").and_then(|t| t.as_str()) else {
        return false;
    };
    // absolute paths: the running AudioCraft has its own working folder
    // (one that can't be made absolute: this start opens them all itself, ISSUES #379)
    let Ok(abs) = files.iter().map(std::path::absolute).collect::<Result<Vec<PathBuf>, _>>() else {
        return false;
    };
    // let the running AudioCraft come to the front (Windows only lets the program the person
    // just started hand that on)
    #[cfg(windows)]
    if let Some(pid) = foreground_pid(info, alive) {
        // SAFETY: a plain call with a process id; it fails harmlessly for a wrong one
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid) };
    }
    ask(info, &request_line(token, &abs), WAIT)
}

/// The process `info` names, once `answers` says the AudioCraft there answered as itself (its
/// proof checked): after a crash the recorded id may belong to another program, which was given
/// the right to take the foreground before anything was checked (ISSUES #509).
#[cfg(any(windows, test))]
fn foreground_pid(info: &serde_json::Value, answers: impl Fn(&serde_json::Value) -> bool) -> Option<u32> {
    let pid = info.get("pid").and_then(|p| p.as_u64()).and_then(|p| u32::try_from(p).ok())?;
    answers(info).then_some(pid)
}

/// Whether the AudioCraft `info` names is running and answers as itself.
fn alive(info: &serde_json::Value) -> bool {
    info.get("token").and_then(|t| t.as_str()).is_some_and(|t| ask(info, &ping_line(t), Duration::from_millis(500)))
}

/// A listener's closing flag: `forget` sets it, and from then on every hand-over is answered
/// "no" (ISSUES #506). A hand-over is checked against it and passed on under its lock, which
/// `forget` takes too: a request either lands before the flag (and `on_exit` takes it after
/// `forget`) or is told "no", never "ok" into a queue nobody reads (ISSUES #767).
#[derive(Default)]
pub(crate) struct Closing {
    flag: std::sync::Mutex<bool>,
    /// For tests: run by a connection just before it takes the lock to answer (where the
    /// flag was read before, unlocked: a close landing there was told "ok").
    #[cfg(test)]
    before_answer: Option<Box<dyn Fn() + Send + Sync>>,
}

impl Closing {
    fn lock(&self) -> std::sync::MutexGuard<'_, bool> {
        crate::console::lock(&self.flag)
    }
}

/// This AudioCraft's listener's closing flag.
static CLOSING: std::sync::Mutex<Option<Arc<Closing>>> = std::sync::Mutex::new(None);

/// Serve hand-overs on `listener`: each connection on a short-lived thread with a deadline for
/// its request, at most `MAX_CONNECTIONS` at once (more are told "no", and their start opens on
/// its own). Paths go to `tx` only once "ok" was written: a start that gave up never has its
/// files opened here too (REVIEW item 74). `wake` is called for each. Once `closing` is set every
/// hand-over is answered "no": a start that read the record just before AudioCraft closed was
/// told "ok", and its files went where nobody reads (ISSUES #506).
fn serve_with(
    listener: TcpListener,
    token: String,
    proof: String,
    tx: Sender<Vec<PathBuf>>,
    wake: Arc<dyn Fn() + Send + Sync>,
    closing: Arc<Closing>,
) {
    let active = Arc::new(AtomicUsize::new(0));
    let (token, proof) = (Arc::new(token), Arc::new(proof));
    let mut errors = 0u32;
    for conn in listener.incoming() {
        let Ok(mut s) = conn else {
            // a lasting error (no file handles left) never spins a core (REVIEW item 75)
            errors += 1;
            std::thread::sleep(Duration::from_millis(100));
            if errors > 600 {
                break;
            }
            continue;
        };
        errors = 0;
        if active.load(Ordering::Relaxed) >= MAX_CONNECTIONS {
            let _ = s.set_write_timeout(Some(Duration::from_millis(200)));
            let _ = s.write_all(b"no\n");
            continue;
        }
        active.fetch_add(1, Ordering::Relaxed);
        let (tx, wake, mine, token, proof, closing) = (tx.clone(), wake.clone(), active.clone(), token.clone(), proof.clone(), closing.clone());
        let spawned = std::thread::Builder::new().name("open-files-conn".into()).spawn(move || {
            // the slot comes back however this ends: a panic in here (the wake-up on a window
            // being torn down) kept it, and after four every hand-over was told "no" (ISSUES #382)
            struct Slot(Arc<AtomicUsize>);
            impl Drop for Slot {
                fn drop(&mut self) {
                    self.0.fetch_sub(1, Ordering::Relaxed);
                }
            }
            let _slot = Slot(mine);
            let mut line = read_line_by(&s, Instant::now() + READ);
            let _ = s.set_write_timeout(Some(READ));
            // a challenge first: answered with the proof's hash, then the request follows
            // (ISSUES.md #505)
            if let Some(nonce) = line.as_deref().and_then(hello_of) {
                line = if s.write_all(proof_line(&proof, &nonce).as_bytes()).is_ok() {
                    read_line_by(&s, Instant::now() + READ)
                } else {
                    None
                };
            }
            #[cfg(test)]
            if let Some(f) = &closing.before_answer {
                f();
            }
            // closing: nothing is taken any more, not even a ping (the new start opens its
            // files). Checked and answered under the flag's lock (ISSUES #767)
            let closed = closing.lock();
            match line.as_deref().filter(|_| !*closed).and_then(|l| parse(l, &token)) {
                Some(Request::Open(paths)) => {
                    let taken = s.write_all(ok_line(&proof).as_bytes()).is_ok() && tx.send(paths).is_ok();
                    drop(closed);
                    if taken {
                        wake();
                    }
                }
                Some(Request::Ping) => {
                    let _ = s.write_all(ok_line(&proof).as_bytes());
                }
                None => {
                    let _ = s.write_all(b"no\n");
                }
            }
        });
        if spawned.is_err() {
            // (the closure and its count went with the failed spawn)
            active.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// One request line from `s`, read in pieces before `deadline` (at most `MAX_LINE` bytes).
fn read_line_by(s: &TcpStream, deadline: Instant) -> Option<String> {
    let mut buf: Vec<u8> = Vec::new();
    let mut piece = [0u8; 4096];
    let mut r = s;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() || buf.len() as u64 >= MAX_LINE {
            return None;
        }
        let _ = s.set_read_timeout(Some(left));
        match r.read(&mut piece) {
            Ok(0) | Err(_) => return None,
            Ok(n) => {
                buf.extend_from_slice(&piece[..n]);
                if let Some(i) = buf.iter().position(|b| *b == b'\n') {
                    buf.truncate(i);
                    return String::from_utf8(buf).ok();
                }
            }
        }
    }
}

/// Record this AudioCraft in `path` (port, token, proof, pid) unless another AudioCraft that
/// is running and answers is recorded there: the newest start never takes the files from an
/// older window still open, and so never clears its record on quitting (REVIEW item 72). True
/// when written.
fn claim(path: &Path, info: &serde_json::Value) -> Claimed {
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    // the look and the write under one lock: several starts at once (three files opened
    // together) each found no one and all listened, and several windows opened (ISSUES.md #504)
    let Some(_held) = LockFile::take(&path.with_extension("lock")) else {
        return Claimed::Failed;
    };
    if let Some(old) = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        && old.get("pid").and_then(|p| p.as_u64()) != info.get("pid").and_then(|p| p.as_u64())
        && alive(&old)
    {
        return Claimed::Other;
    }
    if crate::audio::write_private(path, info.to_string().as_bytes()).is_ok() {
        Claimed::Ours
    } else {
        Claimed::Failed
    }
}

/// What `claim` found.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Claimed {
    /// This AudioCraft is recorded: it takes the files from now on.
    Ours,
    /// Another AudioCraft is running and answers: files go to it.
    Other,
    /// The record could not be written (this one runs on its own, as before).
    Failed,
}

/// A lock file made with `create_new` (only one start can make it), removed when dropped. One
/// left by a start that died is taken over after 10 s.
struct LockFile(PathBuf);

impl LockFile {
    fn take(p: &Path) -> Option<LockFile> {
        let start = Instant::now();
        loop {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(p) {
                Ok(_) => return Some(LockFile(p.to_path_buf())),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::metadata(p)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|age| age > Duration::from_secs(10));
                    if stale {
                        let _ = std::fs::remove_file(p);
                        continue;
                    }
                    if start.elapsed() > Duration::from_secs(5) {
                        return None;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(_) => return None,
            }
        }
    }
}

impl Drop for LockFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The window this AudioCraft wakes when files are handed over: none until it exists.
type WakeSlot = Arc<std::sync::Mutex<Option<egui::Context>>>;

/// The listener started before the window (`listen_early`): its paths and its wake-up slot,
/// waiting for the app to take them.
static EARLY: std::sync::Mutex<Option<(Receiver<Vec<PathBuf>>, WakeSlot)>> = std::sync::Mutex::new(None);

/// A wake-up that repaints the window in `slot` once there is one.
fn wake_from(slot: WakeSlot) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || {
        if let Some(c) = crate::console::lock(&slot).as_ref() {
            c.request_repaint();
        }
    })
}

/// Listen and write `instance.json` at start, before the window is made (ISSUES.md #72: the
/// window takes a while to open, and a second double-click meanwhile started a second
/// AudioCraft). Files handed over before the window exists wait for it (`listen` takes them).
/// Returns `Claimed::Other` when another AudioCraft, started at the same moment, took the files
/// first: the caller hands its files to it (ISSUES.md #504).
pub fn listen_early() -> Claimed {
    if cfg!(test) {
        return Claimed::Failed;
    }
    let slot: WakeSlot = Arc::new(std::sync::Mutex::new(None));
    let Some(path) = info_path() else { return Claimed::Failed };
    match start_at(&path, wake_from(slot.clone())) {
        Ok(rx) => {
            *crate::console::lock(&EARLY) = Some((rx, slot));
            Claimed::Ours
        }
        Err(c) => c,
    }
}

/// Listen on this computer, record this AudioCraft in `path` (unless another running one is
/// recorded there) and pass every path handed over to the returned receiver, calling `wake`.
fn start_at(path: &Path, wake: Arc<dyn Fn() + Send + Sync>) -> Result<Receiver<Vec<PathBuf>>, Claimed> {
    start_at_with(path, wake, |serve| std::thread::Builder::new().name("open-files".into()).spawn(serve).map(|_| ()))
}

/// `start_at` with the way its serving thread is started given (a test gives one that fails).
fn start_at_with(
    path: &Path,
    wake: Arc<dyn Fn() + Send + Sync>,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
) -> Result<Receiver<Vec<PathBuf>>, Claimed> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| Claimed::Failed)?;
    let port = listener.local_addr().map_err(|_| Claimed::Failed)?.port();
    let (token, proof) = (crate::mcp::new_token(), crate::mcp::new_token());
    let info = serde_json::json!({ "port": port, "token": token, "proof": proof, "pid": std::process::id(), "version": env!("CARGO_PKG_VERSION") });
    // serving before the record names this port: a start that reads the record at once is
    // answered (the listener's queue holds it until then)
    let (tx, rx): (Sender<Vec<PathBuf>>, Receiver<Vec<PathBuf>>) = std::sync::mpsc::channel();
    match claim(path, &info) {
        Claimed::Ours => {}
        other => return Err(other),
    }
    // no thread to serve: the record goes again (it named a listener that never answers, so
    // every later start waited for it; ISSUES #381)
    let closing: Arc<Closing> = Arc::default();
    *crate::console::lock(&CLOSING) = Some(closing.clone());
    if spawn(Box::new(move || serve_with(listener, token, proof, tx, wake, closing))).is_err() {
        forget_at(path);
        return Err(Claimed::Failed);
    }
    Ok(rx)
}

/// The running AudioCraft's side, once its window exists: the listener `listen_early` started
/// (its waiting files now wake this window), or a new one. Returns None when it cannot listen,
/// or another AudioCraft already takes the files (it then simply runs on its own, as before).
pub fn listen(ctx: egui::Context) -> Option<Receiver<Vec<PathBuf>>> {
    if cfg!(test) {
        return None;
    }
    if let Some((rx, slot)) = crate::console::lock(&EARLY).take() {
        *crate::console::lock(&slot) = Some(ctx.clone());
        ctx.request_repaint();
        return Some(rx);
    }
    start_at(&info_path()?, Arc::new(move || ctx.request_repaint())).ok()
}

/// The files handed over before the window existed that no window took (the window could not
/// open): named to the person, so none is lost without a word (ISSUES #346).
pub fn undelivered() -> Vec<PathBuf> {
    match crate::console::lock(&EARLY).take() {
        Some((rx, _)) => rx.try_iter().flatten().collect(),
        None => Vec::new(),
    }
}

/// Files the system asked AudioCraft to open, until a frame takes them, and the window to wake for
/// them (see `system_opened`).
static SYSTEM_OPENED: std::sync::Mutex<(Vec<PathBuf>, Option<egui::Context>)> = std::sync::Mutex::new((Vec::new(), None));

/// Files the system hands over (macOS: Finder's Open With, a file dropped on the Dock icon, the
/// files a launch from Finder opens, which come as an event, not as arguments): the next frame
/// opens them as it opens double-clicked ones; queued until the window exists (ISSUES #164,
/// #624).
#[cfg(any(target_os = "macos", test))]
pub fn system_opened(paths: Vec<PathBuf>) {
    let mut s = crate::console::lock(&SYSTEM_OPENED);
    s.0.extend(paths);
    if let Some(ctx) = &s.1 {
        ctx.request_repaint();
    }
}

/// The paths the system handed over, one per line, added to the file `to` (none: nothing
/// written): CI's proof that Finder's open-files event reaches AudioCraft, which it asks for
/// with `AUDIOCRAFT_OPENED_TO` (ISSUES #878). Errors are ignored.
#[cfg(any(target_os = "macos", test))]
pub fn write_opened(to: Option<&std::ffi::OsStr>, paths: &[PathBuf]) {
    let Some(to) = to else { return };
    let text: String = paths.iter().map(|p| format!("{}\n", p.display())).collect();
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(to) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// The window to wake when the system hands files over (some may be waiting already).
pub fn wake_for_system_opened(ctx: egui::Context) {
    ctx.request_repaint();
    crate::console::lock(&SYSTEM_OPENED).1 = Some(ctx);
}

/// The files the system handed over since the last look.
pub fn take_system_opened() -> Vec<PathBuf> {
    std::mem::take(&mut crate::console::lock(&SYSTEM_OPENED).0)
}

/// Forget `instance.json` when this AudioCraft closes (only if it is still ours).
pub fn forget() {
    // the listener answers "no" from now on: this AudioCraft takes no more files (ISSUES #506)
    // (under the flag's lock: a hand-over being answered finishes first; ISSUES #767)
    if let Some(c) = crate::console::lock(&CLOSING).as_ref() {
        *c.lock() = true;
    }
    if let Some(p) = info_path() {
        forget_at(&p);
    }
}

/// The files handed over and told "ok" that no frame took (they came after the last one looked,
/// before `forget` set the flag): what `rx` still holds. Call after `forget` (ISSUES #767).
pub fn taken_after_close(rx: Option<&Receiver<Vec<PathBuf>>>) -> Vec<PathBuf> {
    rx.map(|rx| rx.try_iter().flatten().collect()).unwrap_or_default()
}

/// Open `files` in a new AudioCraft start: they were handed to this one as it closed, and told
/// "ok", so the start that sent them did not open them itself (ISSUES #767). Never in tests.
pub fn open_in_new_start(files: &[PathBuf]) {
    if files.is_empty() || cfg!(test) {
        return;
    }
    let exe = std::env::current_exe();
    let _ = open_in_new_starts_with(files, exe, crate::prefs::config_dir(), |c| c.spawn().map(drop));
}

/// The most characters of file names one new start is given: Windows takes a command line of
/// 32,767 characters, and a longer list failed to start at all (ISSUES #787).
const NEW_START_ROOM: usize = 24_000;

/// `files` in groups that each fit one start's command line (a name longer than the room goes
/// alone); in their order.
fn new_start_groups(files: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    let mut groups: Vec<Vec<PathBuf>> = vec![];
    let mut used = 0;
    for f in files {
        // the name, its quotes and the space before it
        let n = f.as_os_str().len() + 3;
        match groups.last_mut() {
            Some(g) if used + n <= NEW_START_ROOM => g.push(f.clone()),
            _ => {
                groups.push(vec![f.clone()]);
                used = 0;
            }
        }
        used += n;
    }
    groups
}

/// The command for one new start: the files as its arguments, and none of this program's
/// standard input and output (its error output is the in-app console's pipe, gone once this
/// program ends: an early message in the new start panicked it; ISSUES #788).
fn new_start_command(exe: &Path, files: &[PathBuf]) -> std::process::Command {
    let mut c = std::process::Command::new(exe);
    c.args(files)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    c
}

/// `open_in_new_start` with the program, the settings folder and the spawn given: one start
/// per group (the first becomes the running AudioCraft, the others hand their files to it).
/// Files whose start could not be spawned are named in `start-error.txt` in `note_dir`, which
/// is returned (they were lost without a word; ISSUES #787).
fn open_in_new_starts_with(
    files: &[PathBuf],
    exe: std::io::Result<PathBuf>,
    note_dir: Option<PathBuf>,
    mut spawn: impl FnMut(&mut std::process::Command) -> std::io::Result<()>,
) -> Option<PathBuf> {
    let mut lost: Vec<PathBuf> = vec![];
    let mut why = String::new();
    match exe {
        Ok(exe) => {
            for g in new_start_groups(files) {
                if let Err(e) = spawn(&mut new_start_command(&exe, &g)) {
                    why = e.to_string();
                    lost.extend(g);
                }
            }
        }
        Err(e) => {
            why = e.to_string();
            lost.extend_from_slice(files);
        }
    }
    if lost.is_empty() {
        return None;
    }
    let mut msg = format!(
        "AudioCraft was closing when these files were handed to it, and could not start again to open them ({why}):\n"
    );
    msg.push_str(&crate::file_lines(&lost));
    msg.push_str("Open them with File > Open.\n");
    crate::write_start_note(&note_dir?, &msg)
}

/// Remove the record at `p` if it still names this AudioCraft, checked just before: another
/// AudioCraft's record is never wiped, and no half-written file is left (REVIEW item 71).
fn forget_at(p: &Path) {
    let ours = std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("pid").and_then(|x| x.as_u64()))
        == Some(u64::from(std::process::id()));
    if ours {
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};

    #[test]
    fn listening_before_the_window_takes_files_and_wakes_it_later() {
        // ISSUES.md #72: the record is written and files are taken before any window exists;
        // they wait for it, and a second start leaves the record to this one
        let dir = crate::tests::TestDir::new("instance-early");
        let _ = std::fs::create_dir_all(&*dir);
        let p = dir.join("instance.json");
        let slot: WakeSlot = Arc::new(std::sync::Mutex::new(None));
        let rx = start_at(&p, wake_from(slot.clone())).expect("listening");
        let info: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let file = std::path::absolute(dir.join("a.wav")).unwrap();
        assert!(hand_over_to(&info, std::slice::from_ref(&file)), "taken with no window yet (the wake-up has nowhere to go)");
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).ok(), Some(vec![file.clone()]), "the files wait for the window");
        // the window arrives: later hand-overs wake it
        *slot.lock().unwrap() = Some(egui::Context::default());
        assert!(hand_over_to(&info, std::slice::from_ref(&file)));
        assert!(rx.recv_timeout(Duration::from_secs(5)).is_ok());
        // a second start (another process: the record's pid is not this one) finds this one
        // running and answering: it leaves the record alone
        let mut other = info.clone();
        other["pid"] = serde_json::json!(1);
        std::fs::write(&p, other.to_string()).unwrap();
        assert_eq!(start_at(&p, wake_from(Arc::new(std::sync::Mutex::new(None)))).err(), Some(Claimed::Other));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), other.to_string());
    }

    #[test]
    fn a_hand_over_needs_the_token_and_brings_its_paths() {
        let files = vec![std::env::temp_dir().join("take one.sesx"), std::env::temp_dir().join("b.wav")];
        let line = request_line("secret-123", &files);
        assert_eq!(parse_request(&line, "secret-123"), Some(files));
        assert_eq!(parse_request(&line, "another"), None, "a wrong token is refused");
        assert_eq!(parse_request("not json", "secret-123"), None);
        assert_eq!(parse_request("{\"token\":\"secret-123\"}", "secret-123"), None);
    }

    /// A running listener and an info record naming it (as `listen` writes it).
    fn running(token: &str, proof: &str) -> (serde_json::Value, Receiver<Vec<PathBuf>>) {
        running_with(token, proof, Arc::new(|| {}), Arc::default())
    }

    /// `running`, with its wake-up and closing flag given.
    fn running_with(token: &str, proof: &str, wake: Arc<dyn Fn() + Send + Sync>, closing: Arc<Closing>) -> (serde_json::Value, Receiver<Vec<PathBuf>>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = std::sync::mpsc::channel();
        let (t, p) = (token.to_string(), proof.to_string());
        std::thread::spawn(move || serve_with(listener, t, p, tx, wake, closing));
        (serde_json::json!({ "port": port, "token": token, "proof": proof }), rx)
    }

    /// ISSUES #382: a connection whose handling panics (here its wake-up) still gives back its
    /// place: more hand-overs than `MAX_CONNECTIONS` in a row are all taken.
    #[test]
    fn a_panicking_connection_gives_back_its_place() {
        let (info, rx) = running_with("tok", "proof-2", Arc::new(|| panic!("the wake-up failed (on purpose)")), Arc::default());
        let f = std::env::temp_dir().join("z.sesx");
        for i in 0..MAX_CONNECTIONS + 2 {
            // (each handler ends, by its panic, right after answering)
            let start = Instant::now();
            let mut taken = hand_over_to(&info, std::slice::from_ref(&f));
            while !taken && start.elapsed() < Duration::from_secs(2) {
                std::thread::sleep(Duration::from_millis(20));
                taken = hand_over_to(&info, std::slice::from_ref(&f));
            }
            assert!(taken, "hand-over {i} is taken");
            assert!(rx.recv_timeout(Duration::from_secs(5)).is_ok());
        }
    }

    /// ISSUES #381: when the thread that would answer can't be started, no record is left that
    /// names its listener (every later start waited for it).
    #[test]
    fn a_listener_that_cannot_start_leaves_no_record() {
        let dir = crate::tests::TestDir::new("instance-nothread");
        let _ = std::fs::create_dir_all(&*dir);
        let p = dir.join("instance.json");
        let r = start_at_with(&p, Arc::new(|| {}), |_| Err(std::io::Error::other("no threads left (on purpose)")));
        assert_eq!(r.err(), Some(Claimed::Failed));
        assert!(!p.exists(), "no record names it");
    }

    /// ISSUES #508: the settings folder (where `instance.json` and its token go) comes only from
    /// an absolute APPDATA or HOME: a relative one is ignored, not the working folder used.
    #[test]
    fn the_record_never_goes_to_a_relative_folder() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| std::ffi::OsString::from(v));
        let home = if cfg!(windows) { r"C:\Users\someone" } else { "/home/someone" };
        assert_eq!(crate::prefs::config_dir_from(&env(&[("HOME", ".")])), None, "HOME=. is no settings folder");
        assert_eq!(crate::prefs::config_dir_from(&env(&[("APPDATA", "rel")])), None, "nor a relative APPDATA");
        let leaked: &'static [(&'static str, &'static str)] = Box::leak(vec![("APPDATA", "rel"), ("HOME", home)].into_boxed_slice());
        assert_eq!(crate::prefs::config_dir_from(&env(leaked)), Some(PathBuf::from(home).join(".config").join("AudioCraft")), "a relative APPDATA gives way to an absolute HOME");
    }

    /// ISSUES #675: a program on the recorded port that answers one byte at a time can't hold a
    /// new start: the answer is read against a deadline, not a timeout per read.
    #[test]
    fn a_trickling_answer_is_given_up_in_time() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let _ = read_line_by(&s, Instant::now() + Duration::from_secs(2));
                for _ in 0..300 {
                    if s.write_all(b"p").is_err() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
        });
        let info = serde_json::json!({ "port": port, "token": "tok", "proof": "proof-3" });
        let start = Instant::now();
        assert!(!alive(&info), "a trickle is no AudioCraft");
        assert!(start.elapsed() < Duration::from_secs(2), "given up in time: {:?}", start.elapsed());
    }

    /// ISSUES #506: once this AudioCraft is closing (its listener's flag set, as `forget` does), a
    /// hand-over is refused, so the new start opens its files itself.
    #[test]
    fn a_closing_listener_takes_no_files() {
        let closing: Arc<Closing> = Arc::default();
        let (info, rx) = running_with("tok", "proof-4", Arc::new(|| {}), closing.clone());
        let f = std::env::temp_dir().join("w.sesx");
        assert!(hand_over_to(&info, std::slice::from_ref(&f)), "(taken while open)");
        assert!(rx.recv_timeout(Duration::from_secs(5)).is_ok());
        *closing.lock() = true;
        assert!(!hand_over_to(&info, std::slice::from_ref(&f)), "refused while closing");
        assert!(!alive(&info), "and not counted as running");
        assert!(rx.try_recv().is_err(), "nothing was taken");
    }

    /// ISSUES #767: AudioCraft closes while a hand-over is being answered (the flag set just
    /// before the connection answers, where it was read before): the request is told "no" and
    /// nothing is queued. One answered "ok" before the close is what `taken_after_close` gives.
    #[test]
    fn a_close_during_a_hand_over_answers_no() {
        let closing = Arc::new(std::sync::OnceLock::<Arc<Closing>>::new());
        let set = closing.clone();
        let c = Arc::new(Closing {
            flag: std::sync::Mutex::new(false),
            // the close lands here, as `forget` does
            before_answer: Some(Box::new(move || {
                if let Some(c) = set.get() {
                    *c.lock() = true;
                }
            })),
        });
        let f = std::env::temp_dir().join("v.sesx");
        let (info, rx) = running_with("tok", "proof-5", Arc::new(|| {}), c.clone());
        assert!(hand_over_to(&info, std::slice::from_ref(&f)), "(taken while open: the hook is not armed)");
        // the close takes the flag's lock first, as `forget` does: the answering thread holds it
        // from its "ok" until the files are sent, so they are there (checked at once, the test
        // could look before the send; ISSUES #785)
        drop(c.lock());
        assert_eq!(taken_after_close(Some(&rx)), vec![f.clone()], "an answered one no frame took is given after the close");
        let _ = closing.set(c.clone());
        assert!(!hand_over_to(&info, std::slice::from_ref(&f)), "closed during the answer: told no");
        assert!(taken_after_close(Some(&rx)).is_empty(), "and nothing was queued");
    }

    /// ISSUES #787: files told "ok" at close whose new start can't be spawned are named in a
    /// note in the settings folder; a start that spawns leaves none.
    #[test]
    fn files_a_new_start_could_not_open_are_named_in_a_note() {
        let dir = std::env::temp_dir().join(format!("ac-issue787-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let files = vec![PathBuf::from("song.wav"), PathBuf::from("take two.sesx")];
        let exe = || Ok(PathBuf::from("audiocraft"));
        let mut asked = vec![];
        let none = open_in_new_starts_with(&files, exe(), Some(dir.clone()), |c| {
            asked.push(c.get_args().map(PathBuf::from).collect::<Vec<_>>());
            Ok(())
        });
        assert!(none.is_none() && !dir.join("start-error.txt").exists(), "a start that spawns leaves no note");
        assert_eq!(asked, vec![files.clone()], "the files are the new start's arguments");
        let note = open_in_new_starts_with(&files, exe(), Some(dir.clone()), |_| Err(std::io::Error::other("the command line is too long")))
            .expect("a note is written");
        let text = std::fs::read_to_string(&note).unwrap();
        assert!(text.contains("song.wav") && text.contains("take two.sesx") && text.contains("too long"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ISSUES #819 (#787's caller): a list too long for one command line, given to
    /// `open_in_new_starts_with`, is spawned as several starts, every file once.
    #[test]
    fn a_long_list_is_spawned_as_several_starts() {
        let files: Vec<PathBuf> = (0..2000).map(|i| PathBuf::from(format!("C:/Music/A long folder name/take number {i:05}.wav"))).collect();
        let mut starts: Vec<Vec<PathBuf>> = vec![];
        let note = open_in_new_starts_with(&files, Ok(PathBuf::from("audiocraft")), None, |c| {
            starts.push(c.get_args().map(PathBuf::from).collect());
            Ok(())
        });
        assert!(note.is_none(), "(every start spawned)");
        assert!(starts.len() > 1, "several starts: {}", starts.len());
        assert_eq!(starts.concat(), files, "every file once, in order");
    }

    /// ISSUES #787: a list too long for one command line goes to several starts, each within
    /// the room, every file once and in order.
    #[test]
    fn a_long_list_of_files_is_split_over_several_starts() {
        let files: Vec<PathBuf> = (0..2000).map(|i| PathBuf::from(format!("C:/Music/A long folder name/take number {i:05}.wav"))).collect();
        let groups = new_start_groups(&files);
        assert!(groups.len() > 1, "(more than one start: {})", groups.len());
        for g in &groups {
            let chars: usize = g.iter().map(|f| f.as_os_str().len() + 3).sum();
            assert!(chars <= NEW_START_ROOM, "each start's list fits: {chars}");
        }
        assert_eq!(groups.concat(), files, "every file once, in order");
        assert_eq!(new_start_groups(&files[..3]).len(), 1, "a short list is one start");
    }

    /// ISSUES #509: the foreground right goes to the recorded process only once the AudioCraft
    /// there answered with its proof: a record left by a crash (nothing listening) names nobody.
    #[test]
    fn the_foreground_right_waits_for_the_proof() {
        let (mut info, _rx) = running("tok", "proof-6");
        info["pid"] = serde_json::json!(4242);
        assert_eq!(foreground_pid(&info, alive), Some(4242), "a running AudioCraft that answers as itself");
        // a stale record: its port taken back, nothing answers
        let gone = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = gone.local_addr().unwrap().port();
        drop(gone);
        let stale = serde_json::json!({ "port": port, "token": "tok", "proof": "proof-6", "pid": 4242 });
        assert_eq!(foreground_pid(&stale, alive), None, "a crashed one's record names nobody");
        // one answering without the proof is no AudioCraft either
        let mut wrong = info.clone();
        wrong["proof"] = serde_json::json!("not-the-proof");
        assert_eq!(foreground_pid(&wrong, alive), None, "a wrong proof names nobody");
    }

    /// The listener and the hand-over talk over this computer only.
    #[test]
    fn a_listener_takes_a_hand_over() {
        let (info, rx) = running("tok", "proof-1");
        let f = std::env::temp_dir().join("x.sesx");
        assert!(hand_over_to(&info, std::slice::from_ref(&f)));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), vec![f]);
        assert!(alive(&info));
    }

    /// REVIEW item 198: relative paths are refused; item 73: more than MAX_PATHS too.
    #[test]
    fn only_absolute_paths_and_never_too_many() {
        let abs = std::env::temp_dir().join("y.sesx");
        // one relative path among them: the whole request is refused, not that path dropped
        // without a word (ISSUES #379)
        let line = request_line("t", &[PathBuf::from("x.sesx"), abs.clone()]);
        assert_eq!(parse_request(&line, "t"), None);
        assert_eq!(parse_request(&request_line("t", std::slice::from_ref(&abs)), "t"), Some(vec![abs.clone()]));
        // and the running listener answers such a request "no" (its start opens them itself)
        let (info, rx) = running("t", "p");
        let blank = format!("{}\n", serde_json::json!({ "token": "t", "open": [abs.to_string_lossy(), ""] }));
        assert!(!ask(&info, &blank, WAIT), "a request with a blank entry is refused");
        assert!(!ask(&info, &request_line("t", &[abs.clone(), PathBuf::from("rel.wav")]), WAIT), "and one with a relative path");
        assert!(rx.try_recv().is_err(), "nothing was opened");
        assert_eq!(parse_request(&request_line("t", &[PathBuf::from("x.sesx")]), "t"), None);
        let many: Vec<PathBuf> = (0..300).map(|i| std::env::temp_dir().join(format!("{i}.wav"))).collect();
        assert_eq!(parse_request(&request_line("t", &many), "t"), None);
        let (info, _rx2) = running("t", "p");
        assert!(!hand_over_to(&info, &many), "the new start opens them itself");
    }

    /// REVIEW items 66, 67: a program answering a plain "ok", or streaming bytes, is not taken
    /// for AudioCraft, and its answer is read through a small window.
    #[test]
    fn a_fake_listener_is_not_trusted() {
        for answer in [b"ok\n".to_vec(), vec![b'o'; 1 << 20]] {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let port = listener.local_addr().unwrap().port();
            let t = std::thread::spawn(move || {
                let (mut s, _) = listener.accept().unwrap();
                let mut line = String::new();
                let _ = BufReader::new(&s).read_line(&mut line);
                let _ = s.write_all(&answer);
            });
            let info = serde_json::json!({ "port": port, "token": "t", "proof": "the-real-one" });
            assert!(!hand_over_to(&info, &[std::env::temp_dir().join("a.wav")]));
            let _ = t.join();
        }
    }

    /// REVIEW items 28, 74: a client that trickles bytes is dropped at the deadline and the next
    /// hand-over is answered; a client that sends a request and closes at once opens nothing.
    #[test]
    fn slow_or_gone_clients_never_hold_or_open() {
        let (info, rx) = running("tok", "proof-2");
        let port = info["port"].as_u64().unwrap() as u16;
        let mut slow = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let _ = slow.write_all(b"{");
        let f = std::env::temp_dir().join("z.sesx");
        assert!(hand_over_to(&info, std::slice::from_ref(&f)), "answered while one trickles");
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), vec![f.clone()]);
        // gone before the answer: its files are never opened
        {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let _ = s.write_all(request_line("tok", std::slice::from_ref(&f)).as_bytes());
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
        let late = rx.recv_timeout(Duration::from_secs(3));
        // (a socket closed after its request may still take the "ok" on some systems; then
        // the file opens once, never twice)
        assert!(late.is_err() || rx.recv_timeout(Duration::from_millis(500)).is_err());
        drop(slow);
    }

    /// REVIEW item 68: a name that is no valid Unicode is never handed over as changed text:
    /// this start opens it itself.
    #[test]
    fn an_odd_name_is_opened_here() {
        #[cfg(unix)]
        let odd: PathBuf = {
            use std::os::unix::ffi::OsStringExt as _;
            PathBuf::from(std::ffi::OsString::from_vec(b"/music/take\xff.wav".to_vec()))
        };
        #[cfg(windows)]
        let odd: PathBuf = {
            use std::os::windows::ffi::OsStringExt as _;
            let mut w: Vec<u16> = r"C:\music\take".encode_utf16().collect();
            w.push(0xD800);
            PathBuf::from(std::ffi::OsString::from_wide(&w))
        };
        let (info, rx) = running("tok", "proof-4");
        assert!(!hand_over_to(&info, &[odd]));
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "nothing was sent");
    }

    /// REVIEW item 77: the real listener answers a wrong token "no" and sends nothing on.
    #[test]
    fn a_wrong_token_gets_no_from_the_real_listener() {
        let (info, rx) = running("right", "proof-5");
        let port = info["port"].as_u64().unwrap() as u16;
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(request_line("wrong", &[std::env::temp_dir().join("x.wav")]).as_bytes()).unwrap();
        let mut answer = String::new();
        BufReader::new(s).read_line(&mut answer).unwrap();
        assert_eq!(answer.trim(), "no");
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "nothing was sent on");
    }

    /// REVIEW item 71: forgetting leaves another AudioCraft's record as it is.
    #[test]
    fn forget_leaves_another_record() {
        let d = crate::tests_app::test_dir("ac-forget");
        let p = d.join("instance.json");
        let other = serde_json::json!({ "port": 1, "pid": 1 }).to_string();
        std::fs::write(&p, &other).unwrap();
        forget_at(&p);
        assert_eq!(std::fs::read_to_string(&p).unwrap(), other);
        std::fs::write(&p, serde_json::json!({ "port": 1, "pid": std::process::id() }).to_string()).unwrap();
        forget_at(&p);
        assert!(!p.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// REVIEW item 72: a running AudioCraft recorded in instance.json keeps its record.
    #[test]
    fn a_live_instance_keeps_its_record() {
        let (info, _rx) = running("tok", "proof-3");
        let d = crate::tests_app::test_dir("ac-instance");
        let path = d.join("instance.json");
        let mut old = info.clone();
        old["pid"] = serde_json::json!(1);
        std::fs::write(&path, old.to_string()).unwrap();
        let mine = serde_json::json!({ "port": 1, "token": "x", "proof": "y", "pid": std::process::id() });
        assert_eq!(claim(&path, &mine), Claimed::Other, "the older window keeps the files");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), old.to_string());
        // a record of one that is gone is taken over
        std::fs::write(&path, serde_json::json!({ "port": 1, "token": "x", "proof": "z", "pid": 1 }).to_string()).unwrap();
        assert_eq!(claim(&path, &mine), Claimed::Ours);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES.md #505: a program on a stale port that can't prove itself (it doesn't know the
    /// proof) is sent no token and no path: only the challenge.
    #[test]
    fn a_listener_that_cannot_prove_itself_learns_nothing() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let got = Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
        let seen = got.clone();
        let t = std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let _ = s.set_read_timeout(Some(Duration::from_millis(1500)));
                let mut buf = [0u8; 4096];
                // a wrong answer to whatever comes, then everything else that is sent
                if let Ok(n) = s.read(&mut buf) {
                    seen.lock().unwrap().extend_from_slice(&buf[..n]);
                }
                let _ = s.write_all(b"proof 0000\n");
                while let Ok(n) = s.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    seen.lock().unwrap().extend_from_slice(&buf[..n]);
                }
            }
        });
        let info = serde_json::json!({ "port": port, "token": "the-secret-token", "proof": "proof-x" });
        let f = std::env::temp_dir().join("private interview.wav");
        assert!(!hand_over_to(&info, std::slice::from_ref(&f)), "not handed over");
        let _ = t.join();
        let text = String::from_utf8_lossy(&got.lock().unwrap()).to_string();
        assert!(text.contains("hello"), "only a challenge was sent: {text:?}");
        assert!(!text.contains("the-secret-token") && !text.contains("interview"), "{text:?}");
        assert!(!text.contains("proof-x"), "nor the proof");
    }

    /// ISSUES.md #504: two starts at the same moment on one record: one listens, the other
    /// finds it and hands over (never two listening, two windows).
    #[test]
    fn two_starts_at_once_never_both_listen() {
        let dir = crate::tests::TestDir::new("instance-race");
        let _ = std::fs::create_dir_all(&*dir);
        let p = dir.join("instance.json");
        let go = Arc::new(std::sync::Barrier::new(2));
        let looked = Arc::new(std::sync::Barrier::new(2));
        // two AudioCraft processes (their own pids), each listening, claim the record at once
        let starts: Vec<_> = (0..2u64)
            .map(|k| {
                let (p, go, looked) = (p.clone(), go.clone(), looked.clone());
                std::thread::spawn(move || {
                    let (mut info, _rx) = running(&format!("tok{k}"), &format!("proof{k}"));
                    info["pid"] = serde_json::json!(1000 + k);
                    go.wait();
                    let c = claim(&p, &info);
                    // the listener's receiver kept alive until both have looked
                    looked.wait();
                    c
                })
            })
            .collect();
        let results: Vec<Claimed> = starts.into_iter().map(|t| t.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| **r == Claimed::Ours).count(), 1, "exactly one listens: {results:?}");
        assert!(results.contains(&Claimed::Other), "the other finds it and hands over: {results:?}");
        assert!(!p.with_extension("lock").exists(), "the lock is let go");
    }
}
