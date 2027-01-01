//! MCP (Model Context Protocol) support: AI assistants can look at and work in AudioCraft.
//!
//! The running app serves MCP over HTTP on this computer only (`http://127.0.0.1:PORT/mcp`,
//! JSON-RPC 2.0, the "Streamable HTTP" transport answering with plain JSON). Assistants that
//! start a program instead connect through `audiocraft --mcp-stdio`, a small bridge that
//! forwards each line of stdin to the running app and prints the answers.
//!
//! Protocol: MCP 2025-11-25 (also 2025-06-18, 2025-03-26 and 2024-11-05, whichever the
//! assistant asks for). `initialize` gives an `Mcp-Session-Id`; later requests carry it and the
//! `MCP-Protocol-Version` header (an unknown session is 404, an unknown version 400, and DELETE
//! ends a session). Batches are only accepted from 2025-03-26 and older clients. Tools carry a
//! title, behaviour hints (read-only, destructive, idempotent) and, for the ones that report
//! data, an output schema with the data as `structuredContent` beside the text.
//!
//! Guardrails (Preferences > Control Surface > MCP):
//! - off until the person turns it on; only this computer can connect (127.0.0.1, Host and
//!   Origin checked against browser tricks), and every request needs the secret access token;
//! - four permission levels: Read only, Navigate & play, Edit (every edit is undoable), Full
//!   (also saving); commands that quit, open a dialog, launch other programs or scan plug-ins
//!   are never available;
//! - "Ask me before each change": an edit waits for the person's Allow / Deny in the app
//!   (declined after a minute without an answer);
//! - a requests-per-minute limit, size limits on requests, and an activity log of every call.
//!
//! Working beside the person, live: every change (the person's and the assistant's) goes into
//! a numbered list the assistant reads with `get_changes`, so it sees what the person did since
//! it last looked; its own edits are named "Assistant: ..." in History (Ctrl+Z takes them back)
//! and in the status bar as they happen; and an edit that arrives while the person is dragging
//! something waits until the mouse is let go (at most a few seconds), so the two never pull the
//! same clip at once.

use crate::app::App;
use crate::commands::WorksOn;
use crate::dsp::Reach;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// The largest request body accepted.
const MAX_BODY: usize = 1 << 20;
/// The largest request head (request line and headers) accepted.
const MAX_HEAD: usize = 16 * 1024;
/// The longest a request may take to arrive, head and body (REVIEW item 87): a connection that
/// trickles a byte now and then never keeps a slot for long.
const REQUEST_DEADLINE: Duration = Duration::from_secs(10);
/// Connections served at the same time.
const MAX_CONNECTIONS: usize = 8;
/// How long a change may wait for the person's answer.
pub const CONFIRM_TIMEOUT: Duration = Duration::from_secs(60);
/// The MCP protocol versions spoken, newest first.
pub const PROTOCOL_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// The version assumed for an HTTP request with neither a version header nor a session (the
/// rule the 2025-06-18 transport gives).
const ASSUMED_VERSION: &str = "2025-03-26";
/// The first version without JSON-RPC batches.
const NO_BATCHES_FROM: &str = "2025-06-18";
/// Sessions remembered at the same time (the oldest is forgotten first).
const MAX_SESSIONS: usize = 64;
/// The tools AudioCraft offers.
const TOOL_NAMES: [&str; 30] = [
    "get_state",
    "list_tracks",
    "list_commands",
    "run_command",
    "set_playhead",
    "set_selection",
    "set_track",
    "get_changes",
    "list_effects",
    "add_track",
    "add_clip",
    "move_clip",
    "set_clip",
    "remove_clip",
    "add_marker",
    "add_effect",
    "get_effects",
    "set_effect",
    "remove_effect",
    "move_effect",
    "remove_track",
    "add_bus",
    "set_routing",
    "get_automation",
    "set_automation",
    "set_curve",
    "run_script",
    "script_help",
    "get_script",
    "write_script",
];
/// Changes kept for `get_changes` (the oldest go first).
const MAX_ACTIVITY: usize = 500;
/// How long an assistant's edit may wait while the person drags something in the window.
pub const HOLD_WHILE_DRAGGING: Duration = Duration::from_secs(5);

/// The sessions given out at `initialize`: (session id, protocol version), oldest first.
type Sessions = Arc<Mutex<VecDeque<(String, String)>>>;

fn session_version(sessions: &Sessions, sid: &str) -> Option<String> {
    let list = sessions.lock().ok()?;
    list.iter().find(|(s, _)| same_secret(s, sid)).map(|(_, v)| v.clone())
}

fn add_session(sessions: &Sessions, sid: String, version: &str) {
    if let Ok(mut list) = sessions.lock() {
        list.push_back((sid, version.to_string()));
        while list.len() > MAX_SESSIONS {
            list.pop_front();
        }
    }
}

fn end_session(sessions: &Sessions, sid: &str) -> bool {
    let Ok(mut list) = sessions.lock() else {
        return false;
    };
    let before = list.len();
    list.retain(|(s, _)| !same_secret(s, sid));
    list.len() != before
}

/// The permission levels, lowest first.
pub const LEVELS: [(&str, &str); 4] = [
    ("Read only", "Assistants can look at the session, tracks and commands, and change nothing."),
    (
        "Navigate & play",
        "Also move the playhead and selection, zoom and scroll, and play or stop.",
    ),
    (
        "Edit",
        "Also edit the session and files (each change can be undone with Ctrl+Z).",
    ),
    ("Full", "Also save sessions and files that already have a place on disk."),
];

/// One JSON-RPC message (or batch) from a client, with where to send the answer.
pub struct McpRequest {
    pub msg: Value,
    /// `None`: nothing to answer (only notifications).
    pub reply: mpsc::Sender<Option<Value>>,
    /// When it came in: past `REPLY_WAIT` its client was told 504 and has given up, so it is
    /// never run (a retry would otherwise run twice; REVIEW item 80).
    pub arrived: Instant,
}

/// How long the HTTP side waits for an answer before telling the client 504.
pub const REPLY_WAIT: Duration = Duration::from_secs(75);

/// The answer to a change that would come after `REPLY_WAIT`.
pub const TOO_LATE: &str = "the answer came after the assistant stopped waiting, so nothing was changed; ask again";

/// The HTTP server thread; dropping it stops it.
pub struct McpServer {
    pub port: u16,
    stop: Arc<AtomicBool>,
    pub rx: mpsc::Receiver<McpRequest>,
}

impl Drop for McpServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl McpServer {
    /// A server without a socket: what is sent to the queue arrives as the HTTP side hands it on.
    #[cfg(test)]
    pub fn for_test() -> (McpServer, mpsc::Sender<McpRequest>) {
        let (tx, rx) = mpsc::channel();
        (McpServer { port: 0, stop: Default::default(), rx }, tx)
    }

    /// Listen on 127.0.0.1:`port` (0: any free port). `ctx` wakes the app when a request
    /// comes in.
    pub fn start(port: u16, token: String, ctx: Option<egui::Context>) -> Result<McpServer, String> {
        if token.len() < 16 {
            return Err("the access token is missing".into());
        }
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|e| format!("Could not listen on port {port}: {e}"))?;
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("Could not listen on port {port}: {e}"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let stop2 = stop.clone();
        let active = Arc::new(AtomicUsize::new(0));
        let token = Arc::new(token);
        let sessions: Sessions = Arc::default();
        std::thread::Builder::new()
            .name("mcp-server".into())
            .spawn(move || {
                while !stop2.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, addr)) => {
                            if !addr.ip().is_loopback() {
                                continue;
                            }
                            // every slot taken: said so at once, never dropped without a word
                            // (REVIEW item 87); a slot is taken in one step and given back
                            // however its thread ends (REVIEW item 7)
                            let Some(slot) = ConnSlot::take(&active, MAX_CONNECTIONS) else {
                                let mut stream = stream;
                                let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
                                respond(&mut stream, "503 Service Unavailable", "text/plain", "AudioCraft is busy; try again", "Retry-After: 1\r\n");
                                continue;
                            };
                            let (tx, token, ctx, sessions) = (tx.clone(), token.clone(), ctx.clone(), sessions.clone());
                            // (a thread that can't start drops its slot with the closure)
                            let _ = std::thread::Builder::new()
                                .name("mcp-conn".into())
                                .spawn(move || {
                                    let _slot = slot;
                                    serve(stream, &token, port, &tx, ctx.as_ref(), &sessions);
                                });
                        }
                        Err(_) => std::thread::sleep(Duration::from_millis(25)),
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(McpServer { port, stop, rx })
    }
}

/// The read timeout set to what is left of the request's time; false when none is left.
fn time_left(stream: &TcpStream, deadline: Instant) -> bool {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return false;
    }
    let _ = stream.set_read_timeout(Some(left.min(Duration::from_secs(5))));
    true
}

/// `n` bytes of body, read in pieces within the deadline; None when they don't all arrive.
fn read_body(reader: &mut BufReader<TcpStream>, stream: &TcpStream, n: usize, deadline: Instant) -> Option<Vec<u8>> {
    let mut body = vec![0u8; n];
    let mut got = 0;
    while got < n {
        if !time_left(stream, deadline) {
            return None;
        }
        match reader.read(&mut body[got..(got + 8192).min(n)]) {
            Ok(0) | Err(_) => return None,
            Ok(k) => got += k,
        }
    }
    Some(body)
}

/// One of the server's connection places: taken by a single compare-and-swap (never past
/// `max`, however many connect at once) and given back when dropped, a panicking connection
/// thread included (the check, then the count, could pass the limit and drift; REVIEW item 7).
pub(crate) struct ConnSlot(Arc<AtomicUsize>);

impl ConnSlot {
    pub(crate) fn take(active: &Arc<AtomicUsize>, max: usize) -> Option<ConnSlot> {
        active
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| (n < max).then_some(n + 1))
            .ok()
            .map(|_| ConnSlot(active.clone()))
    }
}

impl Drop for ConnSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// One line of the request head, read through what is left of `MAX_HEAD` (an endless line
/// grew without bound before the size was checked; REVIEW item 6). None at the end of the
/// stream or on an error; a line that reaches the bound comes back over it.
fn head_line(reader: &mut BufReader<TcpStream>, head: usize) -> Option<String> {
    let mut line = String::new();
    let room = (MAX_HEAD.saturating_sub(head) + 1) as u64;
    match reader.by_ref().take(room).read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line),
    }
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str, extra: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n{extra}\r\n{body}",
        body.len()
    );
    let _ = stream.flush();
}

fn rpc_error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Compare without leaking how much matched through timing.
pub(crate) fn same_secret(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Is this Host / Origin header this computer (not a web page posing as it)?
fn local_name(v: &str, port: u16, origin: bool) -> bool {
    let v = v.trim().to_ascii_lowercase();
    let v = if origin {
        match v.strip_prefix("http://") {
            Some(r) => r.to_string(),
            None => return false,
        }
    } else {
        v
    };
    // a bare name is port 80 (for an Origin, a page there, not AudioCraft; ISSUES #500); a
    // Host header without a port is the client's own way to name this server
    ["127.0.0.1", "localhost", "[::1]"].iter().any(|h| {
        v == format!("{h}:{port}") || (v == *h && (!origin || port == 80))
    })
}

/// Answer one HTTP connection: checks, then hand the JSON-RPC message to the app and wait.
fn serve(
    mut stream: TcpStream,
    token: &str,
    port: u16,
    tx: &mpsc::Sender<McpRequest>,
    ctx: Option<&egui::Context>,
    sessions: &Sessions,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let Ok(read_half) = stream.try_clone() else {
        return;
    };
    let deadline = Instant::now() + REQUEST_DEADLINE;
    let mut reader = BufReader::new(read_half);
    if !time_left(&stream, deadline) {
        return;
    }
    let Some(line) = head_line(&mut reader, 0) else {
        return;
    };
    let mut head = line.len();
    if head > MAX_HEAD {
        return respond(&mut stream, "431 Request Header Fields Too Large", "text/plain", "", "");
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let mut headers: Vec<(String, String)> = vec![];
    loop {
        if !time_left(&stream, deadline) {
            return;
        }
        let Some(h) = head_line(&mut reader, head) else {
            return;
        };
        head += h.len();
        if head > MAX_HEAD {
            return respond(&mut stream, "431 Request Header Fields Too Large", "text/plain", "", "");
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let header = |k: &str| headers.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    let declared: usize = header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    // a refusal reads the body sent with it first (up to MAX_BODY): answered before it, the
    // connection can be reset on Windows and the client loses the answer (REVIEW item 90)
    let refuse_http = |stream: &mut TcpStream, reader: &mut BufReader<TcpStream>, status: &str, body: &str, extra: &str| {
        let _ = read_body(reader, stream, declared.min(MAX_BODY), deadline);
        respond(stream, status, "text/plain", body, extra);
    };
    // only this computer: a web page in a browser cannot pose as it
    if header("host").is_some_and(|h| !local_name(h, port, false)) {
        return refuse_http(&mut stream, &mut reader, "403 Forbidden", "host not allowed", "");
    }
    // `Origin: null` (a sandboxed frame, a file: page) is no local origin either (ISSUES #397)
    if header("origin").is_some_and(|o| !local_name(o, port, true)) {
        return refuse_http(&mut stream, &mut reader, "403 Forbidden", "origin not allowed", "");
    }
    if path.split('?').next() != Some("/mcp") {
        return refuse_http(&mut stream, &mut reader, "404 Not Found", "AudioCraft MCP lives at /mcp", "");
    }
    // no server-sent event stream (GET): AudioCraft never sends requests of its own
    if method != "POST" && method != "DELETE" {
        return refuse_http(&mut stream, &mut reader, "405 Method Not Allowed", "", "Allow: POST, DELETE\r\n");
    }
    // the scheme in any case (RFC 7235; REVIEW item 217)
    let auth_ok = header("authorization")
        .and_then(|a| a.trim().split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .is_some_and(|(_, t)| same_secret(t.trim(), token));
    if !auth_ok {
        return refuse_http(
            &mut stream,
            &mut reader,
            "401 Unauthorized",
            "missing or wrong access token (Preferences > Control Surface > MCP)",
            "WWW-Authenticate: Bearer\r\n",
        );
    }
    // DELETE ends a session
    if method == "DELETE" {
        return match header("mcp-session-id") {
            Some(sid) if end_session(sessions, sid) => respond(&mut stream, "200 OK", "text/plain", "", ""),
            Some(_) => respond(&mut stream, "404 Not Found", "text/plain", "unknown session", ""),
            None => respond(&mut stream, "400 Bad Request", "text/plain", "Mcp-Session-Id is missing", ""),
        };
    }
    let len: usize = header("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if len == 0 {
        return respond(&mut stream, "411 Length Required", "text/plain", "", "");
    }
    if len > MAX_BODY {
        return refuse_http(&mut stream, &mut reader, "413 Payload Too Large", "", "");
    }
    // in pieces, within the request's deadline (REVIEW item 87)
    let Some(body) = read_body(&mut reader, &stream, len, deadline) else {
        return;
    };
    // (checked once the body is read: refusing before that can reset the connection on
    // Windows, and the client would lose the answer)
    let header_version = header("mcp-protocol-version").map(str::to_string);
    if let Some(v) = &header_version
        && !PROTOCOL_VERSIONS.contains(&v.as_str()) {
            let err = rpc_error(
                &Value::Null,
                -32600,
                &format!(
                    "unsupported MCP-Protocol-Version {v}; AudioCraft speaks {}",
                    PROTOCOL_VERSIONS.join(", ")
                ),
            );
            return respond(&mut stream, "400 Bad Request", "application/json", &err.to_string(), "");
        }
    if header("content-type").is_some_and(|c| !c.to_ascii_lowercase().starts_with("application/json")) {
        return respond(&mut stream, "415 Unsupported Media Type", "text/plain", "send application/json", "");
    }
    let msg: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            let err = rpc_error(&Value::Null, -32700, &format!("parse error: {e}"));
            return respond(&mut stream, "400 Bad Request", "application/json", &err.to_string(), "");
        }
    };
    let is_init = msg.get("method").and_then(|m| m.as_str()) == Some("initialize");
    // a session id from an earlier run of AudioCraft (or one that was ended) is unknown: the
    // assistant starts again with initialize; requests without one are still served
    let session_v = match header("mcp-session-id") {
        Some(sid) if !is_init => match session_version(sessions, sid) {
            Some(v) => Some(v),
            None => {
                let err = rpc_error(&Value::Null, -32001, "unknown or ended session: initialize again");
                return respond(&mut stream, "404 Not Found", "application/json", &err.to_string(), "");
            }
        },
        _ => None,
    };
    let version = header_version
        .or(session_v)
        .unwrap_or_else(|| ASSUMED_VERSION.to_string());
    if msg.is_array() && version.as_str() >= NO_BATCHES_FROM {
        let err = rpc_error(
            &Value::Null,
            -32600,
            "batches are not part of MCP 2025-06-18 and later: send one message per request",
        );
        return respond(&mut stream, "400 Bad Request", "application/json", &err.to_string(), "");
    }
    let id = msg.get("id").cloned().unwrap_or(Value::Null);
    let (rtx, rrx) = mpsc::channel();
    if tx.send(McpRequest { msg, reply: rtx, arrived: Instant::now() }).is_err() {
        return respond(&mut stream, "503 Service Unavailable", "text/plain", "", "");
    }
    if let Some(ctx) = ctx {
        ctx.request_repaint();
    }
    // an edit may wait for the person to allow it
    match rrx.recv_timeout(REPLY_WAIT) {
        Ok(Some(v)) => {
            // a successful initialize starts a session
            let mut extra = String::new();
            if is_init
                && let Some(pv) = v.pointer("/result/protocolVersion").and_then(|x| x.as_str()) {
                    let sid = new_token()[..32].to_string();
                    extra = format!("Mcp-Session-Id: {sid}\r\n");
                    add_session(sessions, sid, pv);
                }
            respond(&mut stream, "200 OK", "application/json", &v.to_string(), &extra)
        }
        Ok(None) => respond(&mut stream, "202 Accepted", "text/plain", "", ""),
        Err(_) => {
            let err = rpc_error(&id, -32000, "AudioCraft did not answer in time");
            respond(&mut stream, "504 Gateway Timeout", "application/json", &err.to_string(), "")
        }
    }
}

/// A new random access token (64 hex characters).
pub fn new_token() -> String {
    // the system's random source (REVIEW item 9)
    let mut bytes = [0u8; 32];
    if getrandom::fill(&mut bytes).is_ok() {
        return bytes.iter().map(|b| format!("{b:02x}")).collect();
    }
    // (only if the system has none: hashes with random keys, as before)
    use std::hash::{BuildHasher, Hasher};
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut out = String::new();
    for i in 0..4u64 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(i);
        h.write_u128(nanos);
        h.write_u32(std::process::id());
        h.write_usize(&out as *const String as usize);
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

/// What a client remembers between messages: the session AudioCraft gave at initialize and
/// the protocol version agreed there (sent back as headers on every later request).
#[derive(Default, Debug, Clone)]
pub struct Link {
    pub session: Option<String>,
    pub version: Option<String>,
}

/// POST one message to the running app, outside any session; (HTTP status, body).
#[cfg(test)]
pub fn post(port: u16, token: &str, body: &str) -> Result<(u16, String), String> {
    post_in(port, token, body, &mut Link::default())
}

/// POST one message within `link`'s session; an initialize answer fills `link` in.
pub fn post_in(port: u16, token: &str, body: &str, link: &mut Link) -> Result<(u16, String), String> {
    let mut more = String::new();
    if let Some(s) = &link.session {
        more.push_str(&format!("Mcp-Session-Id: {s}\r\n"));
    }
    if let Some(v) = &link.version {
        more.push_str(&format!("MCP-Protocol-Version: {v}\r\n"));
    }
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|e| format!("cannot reach AudioCraft on port {port}: {e}"))?;
    let _ = s.set_read_timeout(Some(CONFIRM_TIMEOUT + Duration::from_secs(30)));
    write!(
        s,
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nAuthorization: Bearer {token}\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .map_err(|e| e.to_string())?;
    let mut resp = String::new();
    s.read_to_string(&mut resp).map_err(|e| e.to_string())?;
    let (head, body) = resp.split_once("\r\n\r\n").unwrap_or((resp.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    if status == 200 {
        if let Some(sid) = head.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case("mcp-session-id").then(|| v.trim().to_string())
        }) {
            link.session = Some(sid);
        }
        if let Some(v) = serde_json::from_str::<Value>(body)
            .ok()
            .and_then(|v| v.pointer("/result/protocolVersion").and_then(|x| x.as_str()).map(str::to_string))
        {
            link.version = Some(v);
        }
    }
    Ok((status, body.to_string()))
}

/// `audiocraft --mcp-stdio`: newline-delimited JSON-RPC on stdin/stdout, forwarded to the
/// running AudioCraft (its port and token come from the saved preferences).
pub fn stdio_bridge() -> i32 {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    let mut link = Link::default();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let msg = serde_json::from_str::<Value>(&line).ok();
        if msg.as_ref().and_then(|m| m.get("method")).and_then(|m| m.as_str()) == Some("initialize") {
            link = Link::default();
        }
        // read for every message: turning MCP on, or a new port or token, works without
        // restarting the assistant
        let p = crate::prefs::load();
        let answer = if !p.mcp_enabled {
            bridge_error(msg.as_ref(), "MCP is off in AudioCraft: turn it on in Preferences > Control Surface")
        } else {
            let mut r = post_in(p.mcp_port, &p.mcp_token, &line, &mut link);
            if matches!(r, Ok((404, _))) && link.session.is_some() {
                // AudioCraft was restarted and does not know the old session: carry on without
                link.session = None;
                r = post_in(p.mcp_port, &p.mcp_token, &line, &mut link);
            }
            let is_rpc = |b: &str| {
                serde_json::from_str::<Value>(b).is_ok_and(|v| v.is_array() || v.get("jsonrpc").is_some())
            };
            match r {
                Ok((_, body)) if is_rpc(&body) => Some(body),
                Ok((202, _)) => None,
                Ok((code, body)) => bridge_error(msg.as_ref(), &format!("AudioCraft answered {code}: {body}")),
                Err(e) => bridge_error(msg.as_ref(), &format!("{e} (is AudioCraft running with MCP on?)")),
            }
        };
        if let Some(a) = answer {
            let _ = writeln!(out, "{a}");
            let _ = out.flush();
        }
    }
    0
}

/// The bridge's error answer to `msg` (one message, or a batch: one error for each element with
/// an id, REVIEW item 89); None when nothing in it expects an answer (notifications).
pub(crate) fn bridge_error(msg: Option<&Value>, why: &str) -> Option<String> {
    let one = |m: &Value| m.get("id").filter(|id| !id.is_null()).map(|id| rpc_error(id, -32000, why));
    match msg {
        Some(Value::Array(batch)) => {
            let out: Vec<Value> = batch.iter().filter_map(one).collect();
            (!out.is_empty()).then(|| Value::Array(out).to_string())
        }
        Some(m) => one(m).map(|v| v.to_string()),
        None => None,
    }
}

/// A change waiting for the person's Allow / Deny.
pub struct McpPending {
    pub msg: Value,
    pub reply: mpsc::Sender<Option<Value>>,
    pub at: Instant,
    /// What the person is asked: as it is when the request arrives, and taken anew after each change the
    /// person allowed and when its window appears. Any other change to it refuses the request (ISSUES #1019).
    pub what: String,
    pub acts_on: ActsOn,
    /// When the request came in: past `REPLY_WAIT` its client was told 504 (and may have sent
    /// it again), so Allow never runs it (ISSUES.md #389).
    pub arrived: Instant,
    /// When its Allow window was first drawn: the Allow buttons work only `ALLOW_ARMS` later
    /// (ISSUES.md #497).
    pub shown: Option<Instant>,
}

/// How long the Allow buttons wait after the window appears: a click meant for what was
/// under it never allows a change (ISSUES.md #497).
pub const ALLOW_ARMS: Duration = Duration::from_millis(700);

#[cfg(test)]
thread_local! {
    /// How often something looked what is at a `Place` (ISSUES #1032).
    pub static LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The app's side of MCP.
#[derive(Default)]
pub struct McpState {
    pub server: Option<McpServer>,
    /// The (port, token) the server was started with.
    pub running_with: Option<(u16, String)>,
    /// When a start that failed was last tried, and for which settings (tried again after
    /// 250 ms, at once for other settings).
    pub retry_at: Option<(Instant, Option<(u16, String)>)>,
    /// The (level, ask before each change) "Allow all" was given under: changing either ends
    /// it (REVIEW item 208).
    pub confirm_with: Option<(u8, bool)>,
    pub status: String,
    /// Recent calls, newest last.
    pub log: VecDeque<String>,
    pub calls: VecDeque<Instant>,
    pub pending: VecDeque<McpPending>,
    /// The person allowed every change until the app closes (or MCP settings change).
    pub allow_all: bool,
    /// Every change, numbered, newest last (`get_changes`).
    pub activity: VecDeque<Activity>,
    /// The number the next change gets.
    pub next_seq: u64,
    /// What the project looked like when the list was last brought up to date.
    pub seen: Option<Snapshot>,
    /// Edits that wait while the person drags something.
    pub held: VecDeque<HeldEdit>,
    /// What the edits behind the call that runs now act on (`ahead_of`).
    pub behind: Vec<ActsOn>,
}

/// An edit that waits: for the end of the person's drag, or for its turn.
pub struct HeldEdit {
    pub req: McpRequest,
    pub at: Instant,
    pub acts_on: ActsOn,
}

/// What an edit acts on, and what the edit means by each.
pub type ActsOn = Vec<(Place, Meant)>;

/// What a waiting edit means by a `Place`. The rule (ISSUES #1022, #1031): what its arguments counted when it
/// arrived, as changed since only by the assistant's own edits ahead of it that ran. So each call that
/// runs takes some of it anew for the edits behind it (`own_call`):
/// - the session, the file and the editor open, what would play and what would be repeated; and where
///   another session (or file) was opened, what the numbers count in it;
/// - a number that counted nothing yet, and counts something now;
/// - a keyframe of the envelope the call drew anew.
///
/// What anyone else changes is never taken anew, and an edit that is denied, refused, late or failed
/// makes nothing: a number behind it that counts nothing yet never will. An edit that no longer finds
/// what it means is refused (`still_there`): one more call for the assistant, where a guess could cost the
/// person their work.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Meant {
    /// There is nothing yet: an edit ahead of it may make it.
    Nothing,
    /// The one with this id.
    This(u64),
    /// What it was sent for is gone, or never came.
    Gone,
}

/// What an edit acts on, as its arguments name it.
#[derive(Clone, PartialEq)]
pub enum Place {
    /// The open session, the open file, the editor on screen.
    Session,
    File,
    Editor,
    /// The file Play Selected File would play, and the command Repeat Last Command would repeat.
    Preview,
    LastCommand,
    /// What a number counts: a track, a clip on one, an effect in the rack these arguments name.
    Track(usize),
    Clip(usize, usize),
    Slot(Value, usize),
    /// The effect whose setting an automation lane of a track drives, by the lane's key or its label.
    Lane(usize, String),
    /// A keyframe of the envelope these arguments name.
    Keyframe(Value),
}

impl Place {
    /// The places that are no number.
    const OPEN: [Place; 5] = [Place::Session, Place::File, Place::Editor, Place::Preview, Place::LastCommand];

    /// What a number counts in: the open file (for its rack) or the session.
    fn counts_in(&self) -> Place {
        match self {
            Place::Slot(args, _) if on_file(args) => Place::File,
            _ => Place::Session,
        }
    }
}

/// An edit ahead of these did not run: what their numbers count that is not there yet never comes (the
/// rule at `Meant`).
fn never_comes<'a>(behind: impl IntoIterator<Item = &'a mut ActsOn>) {
    behind.into_iter().flatten().filter(|(p, m)| *m == Meant::Nothing && !Place::OPEN.contains(p)).for_each(|(_, m)| *m = Meant::Gone);
}

/// The envelope a call's arguments name, to tell two of them apart: track, clip and param.
fn envelope_named(args: &Value) -> (String, Option<u64>, String) {
    let text = |v: &Value| v.as_str().map_or_else(|| v.to_string(), |s| s.trim().to_lowercase());
    (text(&args["track"]), args["clip"].as_u64(), text(&args["param"]))
}

/// The answer to an edit that no longer finds what it means (ISSUES #970, #985, #986, #990, #1022).
const MEANS_ANOTHER: &str = "while this waited, another session or file was opened, or its numbers came to mean other tracks, clips, effects or keyframes, or what it was for never came: call list_tracks and ask again";

/// One change in the project: its number, who made it and what it was.
#[derive(Clone, Debug)]
pub struct Activity {
    pub seq: u64,
    pub who: &'static str,
    pub what: String,
    pub at: Instant,
}

/// The parts of the project whose change is a change worth telling: each editor's history
/// (position, length, the step's name) and the markers, with the open session's identity (its
/// `uid`, ISSUES #394): a changed uid is reported as another session opened, not as edits to
/// this one.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Snapshot {
    /// (step, steps, label, markers, uid, steps taken): the steps taken tell a new step at a full
    /// history, named as the one before, from nothing (ISSUES #391), and only a real step counts
    /// (the session's revision moved when it was only touched; ISSUES #750)
    session: Option<(usize, usize, String, usize, u64, u64)>,
    /// (id, step, steps, label, markers, audio version): the version tells an edit at a full
    /// history (the step and the count stay the same) from nothing (ISSUES #391).
    file: Option<(u64, usize, usize, String, usize, u64)>,
}

/// The permission level a command needs, or `None` when assistants may never run it.
pub fn command_level(id: &str) -> Option<u8> {
    let cmd = crate::commands::find(id)?;
    // commands that need the person (a dialog or a window to fill in), quit, launch other
    // programs, or scan and load plug-ins: never
    if cmd.title.trim_end().ends_with("...") || cmd.title.ends_with('\u{2026}') {
        return None;
    }
    // commands whose titles don't show it: one hands a file to another program, one opens the
    // preferences window, one opens the plug-in manager (REVIEW items 31, 205)
    if matches!(id, "clip.edit_original" | "edit.preferences" | "window.plugin_manager" | "window.command_palette") {
        return None;
    }
    // view commands that rewrite the preferences file, or change the session (the metronome is
    // saved with it; the volume lane makes an undo step and drops Redo): changes, asked like any
    // edit (REVIEW 86, ISSUES #392, #495)
    if matches!(id, "view.theme_toggle" | "view.spectral_log" | "view.toggle_metronome" | "view.volume_automation") {
        return Some(2);
    }
    // the microphone, and files written in the settings folder, are no navigation: asked when
    // "Ask me before each change" is on, like any edit (REVIEW item 31)
    if matches!(id, "transport.record" | "transport.record_ready" | "window.workspace_save" | "window.workspace_reset") {
        return Some(2);
    }
    let group = id.split('.').next().unwrap_or("");
    // the Script window's files and choices are the person's: an assistant runs, trial-runs and
    // stops scripts (its own tools write into the window)
    if group == "script" {
        return match id {
            "script.run" => Some(2),
            "script.trial" => Some(0),
            "script.stop" => Some(1),
            _ => None,
        };
    }
    match group {
        "help" | "plugins" | "video" => return None,
        "file" => {
            return match id {
                "file.save" => Some(3),
                _ => None,
            };
        }
        _ => {}
    }
    // navigation outside those groups is a fixed list: a word in an id ("select" in
    // clip.trim_selection or multitrack.bounce_selection) is no sign of it (REVIEW item 204)
    let navigate = matches!(group, "view" | "transport" | "tool" | "window")
        || matches!(
            id,
            "edit.select_all"
                | "edit.deselect"
                | "edit.select_view"
                | "edit.select_to_start"
                | "edit.select_to_end"
                | "edit.select_track_clips"
                | "keyframes.deselect"
                | "spectral.select_all"
                | "spectral.deselect"
                | "marker.next"
                | "marker.previous"
        );
    Some(if navigate { 1 } else { 2 })
}

fn tool_list() -> Value {
    let obj = |props: Value, req: &[&str]| {
        json!({"type": "object", "properties": props, "required": req, "additionalProperties": false})
    };
    let looks = json!({"readOnlyHint": true, "openWorldHint": false});
    let moves = json!({"readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false});
    let runs = json!({"readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false});
    let num_or_null = json!({"type": ["number", "null"]});
    let state_out = json!({
        "type": "object",
        "properties": {
            "editor": {"type": "string", "enum": ["Waveform", "Multitrack"]},
            "playing": {"type": "boolean"},
            "playhead": {"type": "number", "description": "seconds"},
            "selection": {"type": ["array", "null"], "items": {"type": "number"}, "description": "[start, end] in seconds"},
            "session": {"type": ["object", "null"], "properties": {
                "name": {"type": "string"},
                "saved_at": {"type": ["string", "null"]},
                "sample_rate": {"type": "number"},
                "length": {"type": "number"},
                "tracks": {"type": "integer"}
            }},
            "files": {"type": "array", "items": {"type": "object", "properties": {
                "name": {"type": "string"},
                "seconds": {"type": "number"},
                "channels": {"type": "integer"},
                "sample_rate": {"type": "number"},
                "offline": {"type": "boolean"}
            }}},
            "current_file": {"type": ["string", "null"]},
            "permission": {"type": "string"}
        },
        "required": ["editor", "playing", "playhead", "files", "permission"]
    });
    let tracks_out = json!({
        "type": "object",
        "properties": {"tracks": {"type": "array", "items": {"type": "object", "properties": {
            "track": {"type": "integer"},
            "name": {"type": "string"},
            "volume_db": {"type": "number"},
            "pan": {"type": "number"},
            "mute": {"type": "boolean"},
            "solo": {"type": "boolean"},
            "prerender": {"type": "boolean"},
            "clips": {"type": "array", "items": {"type": "object", "properties": {
                "file": {"type": ["string", "null"]},
                "start": num_or_null,
                "length": {"type": "number"}
            }}}
        }}}},
        "required": ["tracks"]
    });
    let commands_out = json!({
        "type": "object",
        "properties": {"commands": {"type": "array", "items": {"type": "object", "properties": {
            "id": {"type": "string"},
            "title": {"type": "string"},
            "doc": {"type": "string"}
        }}}},
        "required": ["commands"]
    });
    // a keyframe: [seconds, value], or an object with its curve and Bezier handles
    let pair = json!({"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2});
    let curves = json!({"type": "string", "enum": ["linear", "hold", "bezier", "broken"]});
    let key_obj = json!({"type": "object", "properties": {
        "seconds": {"type": "number", "minimum": 0},
        "value": {"type": "number"},
        "curve": curves,
        "in": pair,
        "out": pair
    }, "required": ["seconds", "value"]});
    let keyframes_schema = json!({"type": "array", "maxItems": 2000, "items": {"oneOf": [pair, key_obj]}});
    json!([
        {"name": "get_state", "title": "Get AudioCraft's state",
         "description": "What AudioCraft shows now: the editor (Waveform or Multitrack), playback, playhead and selection in seconds, the session's name, length and track count, and the open files.",
         "inputSchema": obj(json!({}), &[]), "outputSchema": state_out, "annotations": looks},
        {"name": "list_tracks", "title": "List the session's tracks",
         "description": "The multitrack session's tracks: index, name, volume (dB), pan (-100..100), mute, solo, pre-render, and their clips (file, start, length in seconds).",
         "inputSchema": obj(json!({}), &[]), "outputSchema": tracks_out, "annotations": looks},
        {"name": "list_commands", "title": "List the commands you may run",
         "description": "The AudioCraft commands an assistant may run at the current permission level, with their help text.",
         "inputSchema": obj(json!({}), &[]), "outputSchema": commands_out, "annotations": looks},
        {"name": "run_command", "title": "Run a command",
         "description": "Run an AudioCraft command by its id (see list_commands), on the current selection, like the menu item would. Edits can be undone with edit.undo.",
         "inputSchema": obj(json!({"id": {"type": "string", "description": "a command id, e.g. transport.play"}}), &["id"]),
         "annotations": runs},
        {"name": "set_playhead", "title": "Move the playhead",
         "description": "Move the playhead to a time in seconds.",
         "inputSchema": obj(json!({"seconds": {"type": "number", "minimum": 0}}), &["seconds"]),
         "annotations": moves},
        {"name": "set_selection", "title": "Select a time range",
         "description": "Select a time range in seconds (start < end) in the current editor.",
         "inputSchema": obj(json!({"start": {"type": "number", "minimum": 0}, "end": {"type": "number", "minimum": 0}}), &["start", "end"]),
         "annotations": moves},
        {"name": "set_track", "title": "Change a track",
         "description": "Change a multitrack track: its name, volume (dB, -60..+15), pan (-100 left .. 100 right), mute, solo, or track group (by name: an existing group takes it in, a new name makes a group, an empty name takes it out). One undoable step.",
         "annotations": moves,
         "inputSchema": obj(json!({
            "track": {"type": "integer", "minimum": 0, "description": "track index from list_tracks"},
            "name": {"type": "string", "maxLength": 64},
            "volume_db": {"type": "number", "minimum": crate::session::TRACK_DB_MIN, "maximum": crate::session::TRACK_DB_MAX},
            "pan": {"type": "number", "minimum": -100, "maximum": 100},
            "mute": {"type": "boolean"},
            "solo": {"type": "boolean"},
            "group": {"type": "string", "maxLength": 64, "description": "the track group to put it in, by name (a new group when none has that name); an empty name takes it out of its group. A group's tracks stand side by side, so the track may move and the indices of the tracks between change: the answer gives its new index"}
         }), &["track"])},
        {"name": "run_script", "title": "Run a script",
         "description": "Run a Luau script (see script_help for the API) on a copy of the multitrack session. Give `code` (it also shows in the person's Script window, or beside their text when they are typing or have unsaved text; a trial's code only when you may write there without asking), or leave it out to run what is in the Script window. With no error its changes go in at once as ONE undoable step named \"Assistant: <name>\"; an error, a limit (10 s, 64 MB, 64 KB of output) or Stop changes nothing. trial = true runs it without applying and lists what would change (it only reads). The answer: output (what it printed), changes, error and line. If the person edits the session while it runs, nothing is applied (stale): run it again.",
         "annotations": runs,
         "inputSchema": obj(json!({
            "code": {"type": "string", "description": "the script (Luau); left out: the Script window's text"},
            "name": {"type": "string", "maxLength": 64, "description": "a short name: the undo step and the person's Allow window show it"},
            "trial": {"type": "boolean", "description": "only list what would change"},
            "seed": {"type": "integer", "minimum": 0, "description": "start of math.random (the same seed gives the same numbers)"}
         }), &[])},
        {"name": "get_script", "title": "Read the Script window",
         "description": "The text in the person's Script window, its name and version (pass the version to write_script), whether the person is typing or has unsaved text, whether your version waits beside theirs, and the last run's output, changes and error with line.",
         "inputSchema": obj(json!({}), &[]), "annotations": looks},
        {"name": "write_script", "title": "Write into the Script window",
         "description": "Write into the person's Script window, live: the whole text, or lines start_line..end_line (from 1; end_line = start_line - 1 inserts) replaced by `text`. Give the `version` get_script gave: when the text changed since, nothing is written and the current text comes back. While the person is typing or has unsaved text of their own, a whole text goes beside theirs as \"Assistant's version\" (they Take It or Keep Theirs). Lines you wrote are marked for the person. Saved script files are never written by you. Control, invisible and bidirectional characters show as \\u{...} escapes.",
         "annotations": moves,
         "inputSchema": obj(json!({
            "text": {"type": "string"},
            "version": {"type": "integer", "minimum": 0},
            "start_line": {"type": "integer", "minimum": 1},
            "end_line": {"type": "integer", "minimum": 0},
            "name": {"type": "string", "maxLength": 64}
         }), &["text", "version"])},
        {"name": "script_help", "title": "The script API",
         "description": "The whole API run_script offers, with examples (the same page as AudioCraft's docs/SCRIPTING.md).",
         "inputSchema": obj(json!({}), &[]), "annotations": looks},
        {"name": "get_changes", "title": "What changed since you last looked",
         "description": "Every change in the project since change number `since` (0 or left out: the most recent ones), newest last: its number, who made it (\"you\" is the person at the keyboard, \"assistant\" is an AI) and what it was. Call it before you work and again now and then: the person works in the same project at the same time. `latest` is the number to pass next time. At most 100 come at once: `more` says there are others after `latest`; `missed` counts changes too old to be listed any more; `restarted` means AudioCraft started again and the numbers began afresh.",
         "inputSchema": obj(json!({"since": {"type": "integer", "minimum": 0}}), &[]), "annotations": looks},
        {"name": "list_effects", "title": "List the effects",
         "description": "The effects add_effect can put on a track: AudioCraft's own by name, and the built-in plug-ins by name and id (give the id when a plug-in shares its name with one of AudioCraft's). An effect named \"<Name> Classic\" is AudioCraft's original (older) version of <Name>, kept beside it (1.6.0 called it \"<Name> Extra\", which add_effect still takes): `note` says how the two differ.",
         "inputSchema": obj(json!({}), &[]), "annotations": looks},
        {"name": "add_track", "title": "Add a track",
         "description": "Add a track at the end of the multitrack session. One undoable step.",
         "inputSchema": obj(json!({"name": {"type": "string", "maxLength": 64}, "stereo": {"type": "boolean"}}), &[]),
         "annotations": runs},
        {"name": "add_clip", "title": "Place a file on a track",
         "description": "Place an open file (by its name in get_state's files) on a track at `start` seconds. The track may be the next one after the last (it is made). One undoable step.",
         "inputSchema": obj(json!({"track": {"type": "integer", "minimum": 0}, "file": {"type": "string"}, "start": {"type": "number", "minimum": 0}}), &["track", "file", "start"]),
         "annotations": runs},
        {"name": "move_clip", "title": "Move a clip",
         "description": "Move clip `clip` (its index in list_tracks) of track `track` to `start` seconds, and to track `to_track` when given. One undoable step.",
         "inputSchema": obj(json!({"track": {"type": "integer", "minimum": 0}, "clip": {"type": "integer", "minimum": 0}, "start": {"type": "number", "minimum": 0}, "to_track": {"type": "integer", "minimum": 0}}), &["track", "clip", "start"]),
         "annotations": moves},
        {"name": "set_clip", "title": "Change a clip",
         "description": "Change a clip: its name, gain (dB, -60..+24), mute, fade-in / fade-out lengths (seconds), the fades' shapes (`fade_in_shape`, `fade_out_shape`: 0 the plain curve, up to 1 bulging up (fast), down to -1 sagging (slow); set_automation fade_in / fade_out draws a fade point by point), and its stretch: `stretch_percent` is its length against its audio's own (100 plays as recorded, 200 twice as long and slower, 50 half as long; 10..1000), as dragging a clip's stretch handle. One undoable step.",
         "inputSchema": obj(json!({"track": {"type": "integer", "minimum": 0}, "clip": {"type": "integer", "minimum": 0}, "name": {"type": "string", "maxLength": 64}, "gain_db": {"type": "number", "minimum": -60, "maximum": 24}, "mute": {"type": "boolean"}, "fade_in": {"type": "number", "minimum": 0}, "fade_out": {"type": "number", "minimum": 0}, "fade_in_shape": {"type": "number", "minimum": -1, "maximum": 1}, "fade_out_shape": {"type": "number", "minimum": -1, "maximum": 1}, "stretch_percent": {"type": "number", "minimum": 10, "maximum": 1000}}), &["track", "clip"]),
         "annotations": moves},
        {"name": "remove_clip", "title": "Remove a clip",
         "description": "Take a clip off its track (the file stays open). One undoable step.",
         "inputSchema": obj(json!({"track": {"type": "integer", "minimum": 0}, "clip": {"type": "integer", "minimum": 0}}), &["track", "clip"]),
         "annotations": runs},
        {"name": "add_marker", "title": "Add a marker",
         "description": "Add a marker at `seconds` in the current editor, with a name when given.",
         "inputSchema": obj(json!({"seconds": {"type": "number", "minimum": 0}, "name": {"type": "string", "maxLength": 64}}), &["seconds"]),
         "annotations": runs},
        {"name": "add_effect", "title": "Put an effect on a track",
         "description": "Add an effect (a name or a plug-in id from list_effects) to the end of a track's effects, or of the Master's with track \"master\". One undoable step; get_effects then shows its knobs.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"], "description": "a track index, or \"master\""}, "effect": {"type": "string"}}), &["track", "effect"]),
         "annotations": runs},
        {"name": "get_effects", "title": "See a rack's effects and their knobs",
         "description": "The effects in a rack, in order: each one's slot, name, whether it is on, its mix (0..1) and every knob and slider: `param` (the name set_effect takes), its label, value, lowest and highest value, and for a choice its options (the value is the option's index). The rack is a track's (`track` index), the Master's (\"master\"), the open file's in the Waveform editor (\"file\"), or a clip's (`track` and `clip`).",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"], "description": "a track index, \"master\" or \"file\""}, "clip": {"type": "integer", "minimum": 0}}), &["track"]),
         "annotations": looks},
        {"name": "set_effect", "title": "Turn an effect's knob",
         "description": "Set one knob or slider of the effect in slot `slot` (from get_effects): `param` is its param or label (any letter case), `value` the new value (kept within its range; for a choice, the option's index). `enabled` switches the effect on or off and `mix` sets its wet amount (0..1); any of the three may be given. Heard at once while playing; one undoable step.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"]}, "clip": {"type": "integer", "minimum": 0}, "slot": {"type": "integer", "minimum": 0}, "param": {"type": "string"}, "value": {"type": "number"}, "enabled": {"type": "boolean"}, "mix": {"type": "number", "minimum": 0, "maximum": 1}}), &["track", "slot"]),
         "annotations": moves},
        {"name": "remove_effect", "title": "Take an effect off",
         "description": "Remove the effect in slot `slot` of a rack (as for get_effects). One undoable step.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"]}, "clip": {"type": "integer", "minimum": 0}, "slot": {"type": "integer", "minimum": 0}}), &["track", "slot"]),
         "annotations": runs},
        {"name": "move_effect", "title": "Reorder a rack's effects",
         "description": "Move the effect in slot `slot` of a rack (as for get_effects) to slot `to`; the effects between move up or down. A track's effect automation moves with its effect. One undoable step.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"]}, "clip": {"type": "integer", "minimum": 0}, "slot": {"type": "integer", "minimum": 0}, "to": {"type": "integer", "minimum": 0}}), &["track", "slot", "to"]),
         "annotations": moves},
        {"name": "remove_track", "title": "Delete a track",
         "description": "Delete a track with its clips and effects; the tracks after it move up one. Removing a bus sends the tracks that went into it to the Master and switches off sends to it. One undoable step.",
         "inputSchema": obj(json!({"track": {"type": "integer", "minimum": 0}}), &["track"]),
         "annotations": runs},
        {"name": "add_bus", "title": "Add a bus track",
         "description": "Add a stereo bus track at the end. Other tracks reach it through set_routing (their output, or a send); a bus goes on to the Master (or, by set_routing, to another bus or a hardware output). One undoable step.",
         "inputSchema": obj(json!({"name": {"type": "string", "maxLength": 64}}), &[]),
         "annotations": runs},
        {"name": "set_routing", "title": "Route a track: output and send",
         "description": "Where a track goes and what it sends. `output`: \"master\", \"none\" (silent), a bus (its track index, or its name), or a hardware output such as \"Out 3/4\". The send: `send_to` a bus (index or name) or \"none\", `send_on`, `send_db` (-96..+15) and `send_pre_fader` (taken before the track's volume and pan). A bus's own output is the Master, none, a hardware output or another bus (never one leading back to it), and a bus has no send. One undoable step; list_tracks shows the routing.",
         "inputSchema": obj(json!({"track": {"type": "integer", "minimum": 0}, "output": {"type": ["integer", "string"]}, "send_to": {"type": ["integer", "string"]}, "send_on": {"type": "boolean"}, "send_db": {"type": "number", "minimum": -96, "maximum": 15}, "send_pre_fader": {"type": "boolean"}}), &["track"]),
         "annotations": moves},
        {"name": "get_automation", "title": "See automation envelopes",
         "description": "A track's automation envelopes (`track` index, or \"master\": volume only), or a clip's envelopes (`track` and `clip`): volume, pan, and the points that shape its fade-in and fade-out, with the fades' lengths and shapes. Each envelope: `param` (the name set_automation and set_curve take), its label, range and keyframes: a straight-line keyframe is [seconds, value]; a curved one is {seconds, value, curve (\"hold\", \"bezier\" or \"broken\"), in, out}, where `in` and `out` are its Bezier handles as [seconds, value] offsets from the keyframe. Volume is in dB, pan -100..100, others in their own range. `automatable` lists every parameter of the track that can get an envelope (mute, the rack's input/output/mix/power, the Track EQ, every effect knob). Track keyframes are in session seconds, a clip's from the clip's start. `mode` is the track's automation mode; \"Off\" ignores the envelopes.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"]}, "clip": {"type": "integer", "minimum": 0}}), &["track"]),
         "annotations": looks},
        {"name": "set_automation", "title": "Draw an automation envelope",
         "description": "Replace one envelope's keyframes. `param` is \"volume\", \"pan\" or a param from get_automation's automatable list (e.g. \"fx.0.gain_db\", \"mute\", \"rack.mix\"). `keyframes` is a list (an empty list removes the envelope) of [seconds, value], or of {seconds, value, curve, in, out} for curves: `curve` is \"linear\", \"hold\" (stays until the next keyframe, then jumps), \"bezier\" (a smooth curve; its handles stay in line) or \"broken\" (handles that move independently); `in` and `out` are the Bezier handles as [seconds, value] offsets from the keyframe (in points back, out forward). Left out, a Bezier keyframe gets handles that follow its neighbours; for a smooth one, giving one handle mirrors the other. `curve` beside `keyframes` is the curve of every keyframe without its own. Values are kept in the parameter's range: volume in dB, pan -100..100, mute 0 or 1 (on/off envelopes always hold). For a clip (`clip` given): volume (dB, added to the clip's gain) and pan, in seconds from the clip's start, and fade_in / fade_out: points that shape the fade, as [fraction through the fade from its silent end (0..1), gain (0..1)], used while the clip has a fade of that side (set_clip fade_in / fade_out). The envelope's lane opens in the timeline, and a track whose automation is Off is set to Read so it plays. One undoable step.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"]}, "clip": {"type": "integer", "minimum": 0}, "param": {"type": "string"}, "curve": {"type": "string", "enum": ["linear", "hold", "bezier", "broken"]}, "keyframes": keyframes_schema}), &["track", "param", "keyframes"]),
         "annotations": moves},
        {"name": "set_curve", "title": "Curve one keyframe",
         "description": "Change one keyframe's curve and handles without redrawing the envelope: `param` and `track` (and `clip`) as for set_automation, `keyframe` its index in get_automation's list (0 is the first), `curve` \"linear\", \"hold\", \"bezier\" (the default) or \"broken\", and `in` / `out` the Bezier handles as [seconds, value] offsets from the keyframe. A Bezier keyframe without handles given gets ones that follow its neighbours; for a smooth one, one handle given mirrors the other. One undoable step.",
         "inputSchema": obj(json!({"track": {"type": ["integer", "string"]}, "clip": {"type": "integer", "minimum": 0}, "param": {"type": "string"}, "keyframe": {"type": "integer", "minimum": 0}, "curve": {"type": "string", "enum": ["linear", "hold", "bezier", "broken"]}, "in": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2}, "out": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2}}), &["track", "param", "keyframe"]),
         "annotations": moves}
    ])
}

/// The permission level a tool call needs (`None`: never allowed).
pub fn call_level(name: &str, args: &Value) -> Option<u8> {
    match name {
        "get_state" | "list_tracks" | "list_commands" | "get_changes" | "list_effects" | "get_effects" => Some(0),
        // a trial run only reads; a run edits
        "script_help" | "get_script" => Some(0),
        "write_script" => Some(2),
        "run_script" => Some(if args.get("trial").and_then(|v| v.as_bool()) == Some(true) { 0 } else { 2 }),
        "set_playhead" | "set_selection" => Some(1),
        "get_automation" => Some(0),
        "set_track" | "add_track" | "add_clip" | "move_clip" | "set_clip" | "remove_clip" | "add_marker"
        | "add_effect" | "set_effect" | "remove_effect" | "move_effect" | "remove_track" | "add_bus"
        | "set_routing" | "set_automation" | "set_curve" => Some(2),
        "run_command" => args.get("id").and_then(|v| v.as_str()).and_then(command_level),
        _ => None,
    }
}

fn r1(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

impl App {
    /// Keep the server in step with Preferences, take requests, and show the Allow / Deny
    /// window for changes that wait for the person. Runs every frame.
    pub fn mcp_service(&mut self, ctx: &egui::Context) {
        let want = if self.prefs.mcp_enabled {
            if self.prefs.mcp_token.len() < 16 {
                self.prefs.mcp_token = new_token();
                self.save_prefs();
            }
            Some((self.prefs.mcp_port, self.prefs.mcp_token.clone()))
        } else {
            None
        };
        // a start that failed is tried again 250 ms later, not on every frame (ISSUES #398)
        let waiting = self
            .mcp
            .retry_at
            .as_ref()
            .is_some_and(|(at, w)| *w == want && at.elapsed() < Duration::from_millis(250));
        if waiting {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.mcp.running_with != want && !waiting {
            // requests still in the old server's queue get the same answer as the waiting ones,
            // not a 504 "did not answer in time" when the queue goes (ISSUES #502)
            if let Some(old) = &self.mcp.server {
                for r in old.rx.try_iter() {
                    let _ = r.reply.send(refuse(&r.msg, "MCP settings changed"));
                }
            }
            self.mcp.server = None;
            self.mcp.allow_all = false;
            // waiting changes are answered: the settings they were asked under are gone; so are
            // edits held during a drag, which must not run after MCP is turned off (REVIEW 209)
            for p in std::mem::take(&mut self.mcp.pending) {
                let _ = p.reply.send(refuse(&p.msg, "MCP settings changed"));
            }
            for HeldEdit { req: r, .. } in std::mem::take(&mut self.mcp.held) {
                let _ = r.reply.send(refuse(&r.msg, "MCP settings changed"));
            }
            let mut started = true;
            self.mcp.status = match &want {
                None => "Off".into(),
                Some((port, token)) => match McpServer::start(*port, token.clone(), Some(ctx.clone())) {
                    Ok(s) => {
                        let st = format!("Listening on http://127.0.0.1:{}/mcp", s.port);
                        self.mcp.server = Some(s);
                        st
                    }
                    Err(e) => {
                        started = false;
                        e
                    }
                },
            };
            // a start that failed (the old server still letting go of the port) is tried again
            // a moment later, never given up on (REVIEW item 78)
            if started {
                self.mcp.running_with = want;
                self.mcp.retry_at = None;
            } else {
                self.mcp.retry_at = Some((Instant::now(), want));
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        // a new level or "Ask me before each change" ends "Allow all" and answers what waits
        // (REVIEW item 208)
        let confirm_now = (self.prefs.mcp_level, self.prefs.mcp_confirm);
        if self.mcp.confirm_with != Some(confirm_now) {
            if self.mcp.confirm_with.is_some() {
                self.mcp.allow_all = false;
                for p in std::mem::take(&mut self.mcp.pending) {
                    let _ = p.reply.send(refuse(&p.msg, "MCP settings changed"));
                }
            }
            self.mcp.confirm_with = Some(confirm_now);
        }
        // what the person changed since the last frame goes into the list as theirs
        self.note_changes("you");
        let mut incoming: Vec<McpRequest> = match &self.mcp.server {
            Some(s) => s.rx.try_iter().collect(),
            None => vec![],
        };
        // an edit that arrives while the person drags something waits until the mouse is let go
        // (or a few seconds), so the assistant never moves what the person holds
        let dragging = ctx.input(|i| i.pointer.primary_down());
        let mut ready = VecDeque::new();
        // held edits run once the mouse is let go or their time is up: straight to `ready`, never
        // held again (a long drag held them until it ended; REVIEW item 79)
        if !dragging || self.mcp.held.front().is_some_and(|h| h.at.elapsed() > HOLD_WHILE_DRAGGING) {
            ready.extend(std::mem::take(&mut self.mcp.held));
        }
        for req in incoming.drain(..) {
            match while_dragging(dragging, self.mcp.held.len(), is_edit(&req.msg)) {
                Held::Hold => self.hold_edit(req, Instant::now()),
                Held::Run => {
                    let edit = self.arrived(req, Instant::now());
                    ready.push_back(edit);
                }
                // never before the 64 held earlier (REVIEW item 213)
                Held::Busy => {
                    let _ = req.reply.send(refuse(&req.msg, "the person is dragging and 64 changes already wait: try again in a moment"));
                }
            }
        }
        if !self.mcp.held.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        while let Some(HeldEdit { req, acts_on, .. }) = ready.pop_front() {
            // refused at once, the person never asked about it: a request its client gave up on (answered
            // 504; an error answer, never an empty one: near the limit the HTTP side may still be waiting,
            // and an empty 202 left the assistant waiting for ever; ISSUES #499), a batch that can't be one,
            // and one that no longer finds what it means
            let why = (req.arrived.elapsed() >= REPLY_WAIT)
                .then_some("timed out: the request waited too long; ask again")
                .or_else(|| batch_refused(&req.msg))
                .or_else(|| (!self.still_there(&acts_on)).then_some(MEANS_ANOTHER));
            if let Some(why) = why {
                let _ = req.reply.send(refuse(&req.msg, why));
                if is_edit(&req.msg) {
                    never_comes(ready.iter_mut().map(|h| &mut h.acts_on));
                }
                continue;
            }
            match self.mcp_waits_for_person(&req.msg) {
                Some(what) => {
                    self.mcp_log(format!("waiting for you: {what}"));
                    self.mcp.pending.push_back(McpPending {
                        acts_on,
                        msg: req.msg,
                        reply: req.reply,
                        at: Instant::now(),
                        what,
                        arrived: req.arrived,
                        shown: None,
                    });
                }
                None => self.ahead_of(ready.iter_mut().map(|h| &mut h.acts_on).collect(), |app| app.mcp_answer(req, ctx)),
            }
        }
        // unanswered for a minute: declined
        while self
            .mcp
            .pending
            .front()
            .is_some_and(|p| p.at.elapsed() > CONFIRM_TIMEOUT || p.arrived.elapsed() >= REPLY_WAIT)
        {
            self.drop_pending("declined (no answer)", "the person did not answer in time");
        }
        self.mcp_confirm_window(ctx);
        if !self.mcp.pending.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn mcp_log(&mut self, s: String) {
        // (an error may quote the assistant's own text)
        let s = crate::script_panel::sanitize(&s);
        crate::console::log(crate::console::Level::Info, "assistant", &s);
        let t = utc_clock_now();
        self.mcp.log.push_back(format!("{t}  {s}"));
        while self.mcp.log.len() > 200 {
            self.mcp.log.pop_front();
        }
    }

    /// A change that must wait for the person ("Ask me before each change"): what it is.
    pub(crate) fn mcp_waits_for_person(&self, msg: &Value) -> Option<String> {
        if !self.mcp_asks() {
            return None;
        }
        self.mcp_waits_for_person_unchecked(msg)
    }

    /// Whether each change waits for the person's Allow.
    fn mcp_asks(&self) -> bool {
        self.prefs.mcp_confirm && !self.mcp.allow_all
    }

    /// Whether an assistant may write into the Script window without asking now.
    pub(crate) fn mcp_writes_freely(&self) -> bool {
        self.prefs.mcp_level >= 2 && !self.mcp_asks()
    }

    /// The changes in `msg` the person is asked about, described as they would run now.
    fn mcp_waits_for_person_unchecked(&self, msg: &Value) -> Option<String> {
        // every change of a batch is shown: Allow runs them all, so the person sees them all
        // (one harmless-looking change could carry others; REVIEW item 30)
        let mut changes: Vec<String> = vec![];
        // the navigation calls of a batch too (selection, playhead, view): they run with it at
        // Allow and decide what its edit acts on, so they are shown with it (ISSUES.md #492)
        let mut moves: Vec<String> = vec![];
        let mut steps: Vec<String> = vec![];
        for m in each_request(msg) {
            // a notification never runs a tool, so the person is never asked about it (REVIEW 91)
            if m.get("method").and_then(|v| v.as_str()) != Some("tools/call") || m.get("id").is_none_or(|id| id.is_null()) {
                continue;
            }
            let (name, args) = tool_call(m).unwrap_or_default();
            let lvl = call_level(&name, &args);
            if lvl.is_some_and(|l| l >= 2 && l <= self.prefs.mcp_level) {
                let d = self.mcp_describe(&name, &args);
                changes.push(d.clone());
                steps.push(d);
            } else if lvl == Some(1) {
                let d = self.mcp_describe(&name, &args);
                moves.push(d.clone());
                steps.push(d);
            }
        }
        // nothing to ask about without a change; with one, every step in the order it runs
        if changes.is_empty() {
            return None;
        }
        let word = if moves.is_empty() { "changes" } else { "steps" };
        if !moves.is_empty() {
            changes = steps;
        }
        match changes.len() {
            0 => None,
            1 => changes.pop(),
            n => Some(format!(
                "{n} {word} at once:\n{}",
                changes.iter().map(|c| format!("\u{2022} {c}")).collect::<Vec<_>>().join("\n")
            )),
        }
    }

    /// The Allow / Deny window for a waiting change.
    fn mcp_confirm_window(&mut self, ctx: &egui::Context) {
        // (the person is never asked about one that would not run)
        while self.mcp.pending.front().is_some_and(|p| p.shown.is_none() && !self.still_there(&p.acts_on)) {
            self.refuse_changed();
        }
        let Some(p) = self.mcp.pending.front() else {
            return;
        };
        // as it is now: the person may have moved the playhead since it arrived (ISSUES #1019)
        let fresh = if p.shown.is_none() { self.mcp_waits_for_person_unchecked(&p.msg) } else { None };
        let Some(p) = self.mcp.pending.front_mut() else {
            return;
        };
        p.what = fresh.unwrap_or_else(|| std::mem::take(&mut p.what));
        let shown = *p.shown.get_or_insert_with(Instant::now);
        let armed = shown.elapsed() >= ALLOW_ARMS;
        if !armed {
            ctx.request_repaint_after(ALLOW_ARMS.saturating_sub(shown.elapsed()));
        }
        let Some(p) = self.mcp.pending.front() else {
            return;
        };
        let what = p.what.clone();
        let undo = if self.mcp_undoable(&p.msg) {
            "It can be undone with Ctrl+Z."
        } else {
            "This cannot be undone with Ctrl+Z (it saves to disk, or changes the open file's effects or markers)."
        };
        let left = CONFIRM_TIMEOUT.saturating_sub(p.at.elapsed()).min(REPLY_WAIT.saturating_sub(p.arrived.elapsed())).as_secs();
        let more = self.mcp.pending.len() - 1;
        let mut choice: Option<u8> = None;
        egui::Window::new("AI assistant request")
            .id(egui::Id::unique("mcp_confirm"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .title_bar(false).frame(crate::cw::window_frame(ctx)).show(ctx, |ui| {
                crate::cw::window_header(ui, "AI assistant request", false);
                crate::cw::label(ui, "An AI assistant connected over MCP wants to:");
                ui.add_space(4.0);
                // a long request (a script's code) scrolls: all of it can be read before Allow
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    crate::cw::text_as(ui, &what, crate::cw::Look::new().strong());
                });
                ui.add_space(4.0);
                crate::cw::text_as(ui, format!(
                        "{undo} Declined in {left} s if you don't answer.{}",
                        if more > 0 { format!(" ({more} more waiting)") } else { String::new() }
                    ), crate::cw::Look::new().caption().muted());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if crate::cw::button(ui, "Deny").clicked() {
                        choice = Some(0);
                    }
                    // the Allow buttons wake a moment after the window appears
                    ui.add_enabled_ui(armed, |ui| {
                        if crate::cw::button(ui, "Allow all until AudioCraft closes")
                            .on_hover_text("Stop asking for this run of AudioCraft")
                            .clicked()
                        {
                            choice = Some(2);
                        }
                        if crate::theme::dialog_button(ui, "Allow", true).clicked() {
                            choice = Some(1);
                        }
                    });
                });
            });
        // (Enter on Allow counts only once the buttons are awake too)
        if let Some(c) = choice.filter(|c| *c == 0 || armed) {
            self.mcp_decide(c, ctx);
        }
    }

    /// Answer the oldest waiting change: 0 deny, 1 allow, 2 allow all until AudioCraft closes.
    pub fn mcp_decide(&mut self, c: u8, ctx: &egui::Context) {
        if c == 0 {
            self.drop_pending("denied", "the person declined this change");
            return;
        }
        if c == 2 {
            self.mcp.allow_all = true;
        }
        self.mcp_run_allowed(ctx);
        // "Allow all": the changes already waiting are allowed too (the window asked about each of them again)
        while c == 2 && !self.mcp.pending.is_empty() {
            self.mcp_run_allowed(ctx);
        }
    }

    /// Run the oldest waiting change, which the person allowed, unless the session changed while they were
    /// asked (a track deleted or renamed, another session opened): what would run is then no longer what
    /// was shown, and it is refused (REVIEW item 212, ISSUES #990).
    fn mcp_run_allowed(&mut self, ctx: &egui::Context) {
        let Some(p) = self.mcp.pending.front() else { return };
        // its client was told 504 and may have sent it again: never run twice (ISSUES.md #389)
        if p.arrived.elapsed() >= REPLY_WAIT {
            return self.drop_pending("refused (the assistant gave up waiting)", TOO_LATE);
        }
        if !self.still_asked(p) || !self.still_there(&p.acts_on) {
            return self.refuse_changed();
        }
        let Some(p) = self.mcp.pending.pop_front() else { return };
        self.mcp_log(format!("allowed: {}", p.what));
        self.allowed_change(|app| app.mcp_answer(McpRequest { msg: p.msg, reply: p.reply, arrived: p.arrived }, ctx));
    }

    fn refuse_changed(&mut self) {
        self.drop_pending("refused (the session or the script changed)", "the session or the script changed while the person was asked; look again and ask again");
    }

    /// The oldest waiting change is not made: `log` says so in the log, `why` to the assistant.
    fn drop_pending(&mut self, log: &str, why: &str) {
        if let Some(p) = self.mcp.pending.pop_front() {
            self.mcp_log(format!("{log}: {}", p.what));
            let _ = p.reply.send(refuse(&p.msg, why));
            self.waits_in_vain();
        }
    }

    /// An edit ahead of everything that waits for the person did not run (`never_comes`).
    pub(crate) fn waits_in_vain(&mut self) {
        never_comes(self.mcp.pending.iter_mut().map(|p| &mut p.acts_on).chain(self.mcp.held.iter_mut().map(|h| &mut h.acts_on)));
    }

    /// Would `p` be described to the person now as it was?
    fn still_asked(&self, p: &McpPending) -> bool {
        self.mcp_waits_for_person_unchecked(&p.msg).is_none_or(|now| now == p.what)
    }

    /// Make a change the person allowed (`run`). What it changes in the texts of the requests that wait
    /// behind it, and in what they follow, is no reason to refuse them (ISSUES #1019).
    pub(crate) fn allowed_change(&mut self, run: impl FnOnce(&mut Self)) {
        let asked: Vec<bool> = self.mcp.pending.iter().map(|p| self.still_asked(p)).collect();
        let (mut waiting, mut held) = (std::mem::take(&mut self.mcp.pending), std::mem::take(&mut self.mcp.held));
        self.ahead_of(waiting.iter_mut().map(|p| &mut p.acts_on).chain(held.iter_mut().map(|h| &mut h.acts_on)).collect(), run);
        for (p, asked) in waiting.iter_mut().zip(asked) {
            if asked && !self.still_asked(p) {
                // (a window already open asks anew: its Allow sleeps again)
                p.what = self.mcp_waits_for_person_unchecked(&p.msg).unwrap_or_default();
                p.shown = None;
            }
        }
        (self.mcp.pending, self.mcp.held) = (waiting, held);
    }

    /// Run something that the edits `behind` wait for: the calls in it bring what those mean up to date.
    fn ahead_of<T>(&mut self, mut behind: Vec<&mut ActsOn>, run: impl FnOnce(&mut Self) -> T) -> T {
        let n = self.mcp.behind.len();
        self.mcp.behind.extend(behind.iter_mut().map(|a| std::mem::take(*a)));
        let out = run(self);
        for (a, now) in behind.into_iter().zip(self.mcp.behind.drain(n..)) {
            *a = now;
        }
        out
    }

    /// Run one call of the assistant's, and bring what the edits behind it mean up to date: the one place
    /// for the rule at `Meant`. Only what the call can have changed is looked at (ISSUES #1032).
    pub(crate) fn own_call<T, E>(&mut self, name: &str, args: &Value, run: impl FnOnce(&mut Self) -> Result<T, E>) -> Result<T, E> {
        let open = |app: &Self| Place::OPEN.map(|p| (app.id_at(&p), p));
        let at = |open: &[(Meant, Place)], p: &Place| open.iter().find(|o| o.1 == *p).map(|o| o.0);
        let was = open(self);
        let mut behind = std::mem::take(&mut self.mcp.behind);
        for (p, m) in behind.iter_mut().flatten() {
            // (changed already, by someone else)
            if at(&was, p).map_or_else(|| *m == Meant::Nothing && self.id_at(p) != *m, |now| now != *m) {
                *m = Meant::Gone;
            }
        }
        self.mcp.behind = behind;
        let out = run(self);
        let now = open(self);
        let mut behind = std::mem::take(&mut self.mcp.behind);
        for (p, m) in behind.iter_mut().flatten().filter(|(_, m)| *m != Meant::Gone) {
            let home = p.counts_in();
            let redrawn = |p: &Place| matches!(p, Place::Keyframe(of) if name == "set_automation" && envelope_named(of) == envelope_named(args));
            if let Some(now) = at(&now, p) {
                *m = now;
            } else if at(&was, &home) != at(&now, &home) || out.is_ok() && (*m == Meant::Nothing || redrawn(p)) {
                *m = self.id_at(p);
            }
        }
        self.mcp.behind = behind;
        if out.is_err() && call_level(name, args).is_some_and(|l| l >= 2) {
            never_comes(&mut self.mcp.behind);
        }
        out
    }

    /// Answer a request: at once, or (run_script) when its script has run, a slice a frame,
    /// so the window never waits for it.
    fn mcp_answer(&mut self, req: McpRequest, ctx: &egui::Context) {
        let McpRequest { msg, reply, arrived } = req;
        if let Some(why) = batch_refused(&msg) {
            let _ = reply.send(refuse(&msg, why));
            return;
        }
        if msg.is_array() || !calls_tool(&msg, |n, _| n == "run_script") {
            let a = self.mcp_handle(&msg, ctx);
            let _ = reply.send(a);
            return;
        }
        // a notification (no id) runs nothing: the person is never asked about one (ISSUES #885)
        if let Err(answer) = request_head(&msg) {
            let _ = reply.send(answer);
            return;
        }
        let args = match call_args(tool_call(&msg).map(|c| c.1).unwrap_or_default()) {
            Ok(a) => a,
            Err(e) => {
                never_comes(&mut self.mcp.behind);
                let _ = reply.send(Some(rpc_error(&msg["id"], -32602, e)));
                return;
            }
        };
        // the same gate as every other tool (ISSUES #896)
        let started = self.own_call("run_script", &args, |app| {
            app.mcp_admit("run_script", &args)?;
            let (code, opts) = app.script_assistant_run_code(&args, Some(ctx))?;
            let label = format!("Assistant: {}", opts.name);
            app.script_start(&code, opts, label).map_err(|r| r.error.unwrap_or_default())
        });
        match started {
            Ok(()) => {
                self.mcp_log(format!("running: {}", describe_briefly("run_script", &args)));
                if let Some(j) = self.extra.script.as_mut() {
                    j.reply = Some(crate::script::ScriptReply { msg, tx: reply, arrived });
                }
            }
            Err(e) => {
                self.mcp_log(format!("{}  refused: {e}", describe_briefly("run_script", &args)));
                let _ = reply.send(Some(tool_answer(&msg, Err(e))));
            }
        }
    }

    /// Answer one JSON-RPC message or batch (`None` for notifications only).
    pub fn mcp_handle(&mut self, msg: &Value, ctx: &egui::Context) -> Option<Value> {
        if let Some(batch) = msg.as_array() {
            if batch.is_empty() {
                return Some(rpc_error(&Value::Null, -32600, "empty batch"));
            }
            if batch.iter().any(|m| m.get("method").and_then(|v| v.as_str()) == Some("initialize")) {
                return Some(rpc_error(&Value::Null, -32600, "initialize must not be part of a batch"));
            }
            // (each call means what it did before the first one ran, as the person was shown)
            let mut rest: VecDeque<ActsOn> = batch.iter().map(|m| self.acts_on(m)).collect();
            let mut out = vec![];
            for m in batch {
                let acts_on = rest.pop_front().unwrap_or_default();
                out.extend(self.ahead_of(rest.iter_mut().collect(), |app| {
                    if app.still_there(&acts_on) {
                        return app.mcp_one(m, ctx);
                    }
                    never_comes(&mut app.mcp.behind);
                    refuse(m, MEANS_ANOTHER)
                }));
            }
            return (!out.is_empty()).then_some(Value::Array(out));
        }
        self.mcp_one(msg, ctx)
    }

    fn mcp_one(&mut self, m: &Value, ctx: &egui::Context) -> Option<Value> {
        let (id, method) = match request_head(m) {
            Ok(h) => h,
            Err(answer) => return answer,
        };
        let ok = |r: Value| Some(json!({"jsonrpc": "2.0", "id": id.clone(), "result": r}));
        match method {
            "initialize" => {
                let asked = m
                    .pointer("/params/protocolVersion")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                // the assistant's version when AudioCraft speaks it, otherwise the newest
                let version = PROTOCOL_VERSIONS
                    .iter()
                    .find(|v| **v == asked)
                    .copied()
                    .unwrap_or(PROTOCOL_VERSIONS[0]);
                self.mcp_log("an assistant connected".into());
                ok(json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {
                        "name": "AudioCraft",
                        "title": "AudioCraft audio editor",
                        "version": env!("CARGO_PKG_VERSION")
                    },
                    "instructions": format!(
                        "AudioCraft is an audio editor (Waveform and Multitrack editors). Permission level: {}. You work beside the person, live, in the same project. The tools cover tracks and busses (routing, sends), clips (stretch too), effects and their knobs, and automation envelopes. Call get_state, list_tracks and get_changes first, and get_changes again before each piece of work to see what the person changed meanwhile. list_commands shows what you may run. Times are in seconds. Edits are undoable (run_command edit.undo) and show in the person's History as \"Assistant: ...\". An edit waits while the person is dragging something; some changes wait for the person to allow them.",
                        LEVELS[self.prefs.mcp_level.min(3) as usize].0
                    )
                }))
            }
            "ping" => ok(json!({})),
            "tools/list" => ok(json!({"tools": tool_list()})),
            "tools/call" => {
                let Some((name, given)) = tool_call(m) else {
                    return Some(rpc_error(&id, -32602, "tools/call needs params.name"));
                };
                // a tool that does not exist is a protocol error (the assistant asked wrongly),
                // not a tool that failed
                if !TOOL_NAMES.contains(&name.as_str()) {
                    self.mcp_log(format!("unknown tool {}", one_line(&name)));
                    return Some(rpc_error(&id, -32602, &format!("unknown tool: {name}")));
                }
                let args = match call_args(given) {
                    Ok(a) => a,
                    Err(e) => {
                        if is_edit(m) {
                            never_comes(&mut self.mcp.behind);
                        }
                        return Some(rpc_error(&id, -32602, e));
                    }
                };
                let r = self.own_call(&name, &args, |app| app.mcp_call(&name, &args, ctx));
                let what = describe_briefly(&name, &args);
                if r.is_ok() && call_level(&name, &args).is_some_and(|l| l >= 2) {
                    self.note_changes("assistant");
                    self.status = format!("Assistant: {what}");
                }
                self.mcp_log(match &r {
                    Ok(_) => format!("{what}  ok"),
                    Err(e) => format!("{what}  refused: {e}"),
                });
                Some(tool_answer(m, r))
            }
            _ => Some(rpc_error(&id, -32601, &format!("unknown method {method}"))),
        }
    }

    /// Slots in rack `t` moved or went: the Rack Effect window, the picked effects and the rack
    /// selection there no longer point at what the person chose, so they are let go (REVIEW 207).
    fn mcp_forget_rack_picks(&mut self, t: crate::rack::RackTarget) {
        if self.rack_window.is_some_and(|(w, _)| w == t) {
            self.rack_window = None;
        }
        if self.extra.rack_picked.0 == Some(t) {
            self.extra.rack_picked = (None, Vec::new());
        }
        if self.rack_target() == Some(t) {
            self.rack_selected = None;
        }
    }

    /// Whether every change in `msg` can be undone with Ctrl+Z: a save writes to disk, and the
    /// open file's rack and markers are in no history (REVIEW item 85).
    pub(crate) fn mcp_undoable(&self, msg: &Value) -> bool {
        each_request(msg).iter().all(|m| {
            let p = &m["params"];
            let name = p["name"].as_str().unwrap_or("");
            let args = &p["arguments"];
            let waveform = self.mode == crate::app::Mode::Waveform;
            let id = self.command_run(name, args);
            // commands with no undo step: recording, workspaces and preferences (ISSUES #393),
            // and in the Waveform editor markers and the file's rack (ISSUES #496)
            let no_undo = matches!(
                id,
                "transport.record" | "transport.record_ready" | "window.workspace_save" | "window.workspace_reset" | "view.theme_toggle" | "view.spectral_log"
            ) || waveform && (id.starts_with("marker.") || id.starts_with("rack.") || id == "process.mark_audio");
            !(id.starts_with("file.")
                || no_undo
                || on_file(args)
                || name == "add_marker" && waveform)
        })
    }

    /// `describe_call` with the tracks the call names (index and name, as they are now).
    fn mcp_describe(&self, name: &str, args: &Value) -> String {
        let mut d = describe_call(name, args);
        if let (Some(i), Some(s)) = (args.get("track").and_then(|v| v.as_u64()), self.session.as_ref())
            && let Some(t) = s.tracks.get(i as usize)
        {
            d.push_str(&format!(" (track {i}: \"{}\")", one_line(&t.name)));
            // the very clip, effect and keyframe, as they are now: compared again on Allow, an
            // index that came to mean another one is refused (ISSUES.md #386)
            if let Some(c) = args.get("clip").and_then(|v| v.as_u64()).and_then(|c| t.clips.get(c as usize)) {
                d.push_str(&format!(" (clip \"{}\", id {})", one_line(&c.name), c.id));
            }
        }
        if let Some(k) = args.get("slot").and_then(|v| v.as_u64())
            && let Some(slots) = self.mcp_rack(args).ok().and_then(|t| self.rack_slots(t))
            && let Some(e) = slots.get(k as usize)
        {
            d.push_str(&format!(" (effect \"{}\", id {})", one_line(e.effect.name()), e.uid));
        }
        if let Some((i, param)) = lane_named(name, args)
            && let Some((_, s)) = self.session.as_ref().and_then(|s| s.tracks.get(i)?.setting(param))
        {
            d.push_str(&format!(" ({})", one_line(&s.label)));
        }
        if name == "set_curve"
            && let Some(t) = self.keyframe_named(args)
        {
            d.push_str(&format!(" (keyframe at {t:.3} s)"));
        }
        // the window's text as it is now, when that is what runs: read before Allow, and
        // compared again at Allow (ISSUES #886)
        if runs_script(name, args) && args.get("code").is_none_or(Value::is_null) {
            let doc = &self.extra.script_doc;
            d.push_str(&format!(" \"{}\" ({} lines):\n{}\n", one_line(&doc.name), doc.text.lines().count(), crate::script_panel::sanitize(&doc.text)));
        }
        // a command acts on the selection and the playhead as they are when it runs: they are
        // part of what is allowed (ISSUES.md #387)
        // (those of what it works on: another file's are none of a session command's; ISSUES #997)
        if name == "run_command" {
            // the command Repeat Last Command repeats, and the file that would play (ISSUES #1007, #1008)
            if args["id"] == REPEAT_LAST
                && let Some(c) = self.last_cmd.as_deref().and_then(crate::commands::find)
            {
                d.push_str(&format!(" (repeats {})", c.title));
            }
            let of_session = || (self.session.as_ref().and_then(|s| s.selection), self.session.as_ref().map(|s| s.cursor));
            let of_file = || (self.cur().and_then(|f| f.selection), self.cur().map(|f| f.cursor));
            let on = match self.call_works_on(name, args) {
                WorksOn::Session => Some(of_session()),
                WorksOn::File => Some(of_file()),
                WorksOn::Editor | WorksOn::Both => Some(if self.mode == crate::app::Mode::Multitrack { of_session() } else { of_file() }),
                WorksOn::Preview => {
                    match self.preview_next().and_then(|id| self.file(id)) {
                        Some(f) => d.push_str(&format!(" (plays \"{}\")", one_line(&f.name))),
                        None if self.files_preview.is_some() => d.push_str(" (stops the file that plays)"),
                        None => {}
                    }
                    None
                }
                WorksOn::Nothing => None,
            };
            if let Some((sel, at)) = on {
                match sel {
                    Some((a, b)) => d.push_str(&format!(" (on the selection {a:.3}-{b:.3}")),
                    None => d.push_str(" (no selection"),
                }
                if let Some(t) = at {
                    d.push_str(&format!(", playhead at {t:.3}"));
                }
                d.push(')');
            }
        }
        d
    }

    /// The guardrails every tool call passes before it does anything: known arguments, no Save
    /// Changes question or window waiting for the person, the rate limit, the permission level.
    fn mcp_admit(&mut self, name: &str, args: &Value) -> Result<(), String> {
        // only the arguments a tool declares: an unknown one could pad the Allow window's text
        // and hide what the call does (REVIEW item 212)
        if let (Some(obj), Some(known)) = (args.as_object(), tool_args(name)) {
            let unknown: Vec<&str> = obj.keys().map(String::as_str).filter(|k| !known.iter().any(|x| x == k)).collect();
            if !unknown.is_empty() {
                return Err(format!("{name} takes no argument {}", unknown.join(", ")));
            }
        }
        // a clip or target track that is no whole number is refused: read as absent, an edit
        // meant for a clip went to its track (ISSUES.md #493)
        // (null means left out, as many assistants send unset arguments; ISSUES #596)
        for key in ["clip", "to_track"] {
            if let Some(v) = args.get(key).filter(|v| !v.is_null())
                && v.as_u64().is_none()
            {
                return Err(format!("{key} must be a whole number of 0 or more (an index from list_tracks)"));
            }
        }
        // the person is answering a Save Changes question: only looking is allowed meanwhile
        if self.question_up() && call_level(name, args).is_some_and(|l| l >= 1) {
            return Err("the person is answering a Save Changes question in AudioCraft; try again in a moment".into());
        }
        // the rate limit
        let limit = self.prefs.mcp_rate_per_min.max(1) as usize;
        let now = Instant::now();
        while self
            .mcp
            .calls
            .front()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_secs(60))
        {
            self.mcp.calls.pop_front();
        }
        if self.mcp.calls.len() >= limit {
            return Err(format!("too many requests: at most {limit} a minute (Preferences > Control Surface)"));
        }
        self.mcp.calls.push_back(now);
        // the permission level
        let level = self.prefs.mcp_level.min(3);
        let need = call_level(name, args).ok_or_else(|| match name {
            "run_command" => "that command is not available to assistants (it needs you, quits, opens a dialog or another program)".to_string(),
            _ => format!("unknown tool {name}"),
        })?;
        if need > level {
            return Err(format!(
                "this needs the \"{}\" permission; AudioCraft allows \"{}\" (Preferences > Control Surface)",
                LEVELS[need as usize].0, LEVELS[level as usize].0
            ));
        }
        // a window waiting for the person holds a track, clip or marker, or acts on the
        // selection on OK: nothing but looking while it is up (ISSUES.md #498)
        if need >= 1 && self.dialog.is_some() {
            return Err("a window in AudioCraft is waiting for the person; try again once it is closed".into());
        }
        Ok(())
    }

    /// Run one tool, with every guardrail (`mcp_admit`).
    /// A text answer is a JSON string; any other value is data (sent as structured content).
    pub fn mcp_call(&mut self, name: &str, args: &Value, ctx: &egui::Context) -> Result<Value, String> {
        self.mcp_admit(name, args)?;
        match name {
            "get_state" => Ok(self.mcp_state()),
            "list_tracks" => Ok(json!({"tracks": self.mcp_tracks()})),
            "list_commands" => {
                let v: Vec<Value> = crate::commands::all()
                    .filter(|c| command_level(c.id).is_some_and(|l| l <= self.prefs.mcp_level.min(3)))
                    .map(|c| json!({"id": c.id, "title": c.title, "doc": c.doc}))
                    .collect();
                Ok(json!({"commands": v}))
            }
            "script_help" => Ok(json!({"text": crate::script::HELP})),
            "get_script" => Ok(self.mcp_get_script(ctx)),
            "write_script" => self.mcp_write_script(args, ctx),
            // a call made here directly (not over the server, where it runs a slice a frame)
            "run_script" => {
                let (code, opts) = self.script_assistant_run_code(args, Some(ctx))?;
                let label = format!("Assistant: {}", opts.name);
                Ok(self.run_script_now(&code, opts, &label).to_json())
            }
            "run_command" => {
                let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("");
                // a window waiting for the person (a Sample Rate question, a half-filled New
                // File) is never replaced by an assistant's command (REVIEW item 206)
                if self.dialog.is_some() {
                    return Err("a window in AudioCraft is waiting for the person; try again once it is closed".into());
                }
                if id == "file.save" {
                    let has_place = match self.mode {
                        crate::app::Mode::Multitrack => self.session.as_ref().is_some_and(|s| s.path.is_some()),
                        crate::app::Mode::Waveform => self.cur().is_some_and(|f| f.path.is_some()),
                    };
                    if !has_place {
                        return Err("save it once yourself first: assistants never choose where files go".into());
                    }
                }
                // an assistant's Copy or Cut is no reason to replace what the person put on the
                // system clipboard (ISSUES #617): a note its command left is dropped
                let had_note = self.extra.copied_note.is_some();
                let ran = self.exec(id, ctx);
                if !had_note {
                    self.extra.copied_note = None;
                }
                ran?;
                if self.dialog.is_some() {
                    return Ok(format!("ran {id}; it opened a dialog in AudioCraft that waits for the person").into());
                }
                Ok(format!("ran {id}").into())
            }
            "set_playhead" => {
                let t = seconds(args.get("seconds")).ok_or("seconds must be a number of seconds, 0 or more")?;
                self.set_cursor(t);
                Ok(format!("playhead at {:.3} s", self.cursor()).into())
            }
            "set_selection" => {
                let (Some(a), Some(b)) = (seconds(args.get("start")), seconds(args.get("end"))) else {
                    return Err("start and end must be seconds, 0 or more".into());
                };
                if b <= a {
                    return Err("end must be after start".into());
                }
                // the answer names what was stored (REVIEW item 215)
                let (a, b) = match self.mode {
                    crate::app::Mode::Multitrack => {
                        let s = self.session.as_mut().ok_or("no session is open")?;
                        s.selection = Some((a, b));
                        (a, b)
                    }
                    crate::app::Mode::Waveform => {
                        let f = self.cur_mut().ok_or("no file is open")?;
                        let d = f.data.duration();
                        if a >= d {
                            return Err(format!("start is at or past the end of the file ({d:.3} s)"));
                        }
                        f.selection = Some((a, b.min(d)));
                        (a, b.min(d))
                    }
                };
                Ok(format!("selected {a:.3}-{b:.3} s").into())
            }
            "set_track" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let order = s.track_ids();
                let r = op_set_track(s, args)?;
                if s.track_ids() != order {
                    self.forget_track_picks();
                }
                self.session_push("Assistant: Track");
                Ok(r)
            }
            "get_changes" => {
                self.note_changes("you");
                let latest = self.mcp.next_seq.saturating_sub(1);
                let asked = args.get("since").and_then(|v| v.as_u64()).unwrap_or(0);
                // a number past the latest is from before a restart (the count began again)
                let restarted = asked > latest;
                let since = if restarted { 0 } else { asked };
                // changes after `since` no longer kept (the list holds the newest 500) are said,
                // and a long list comes 100 at a time from the oldest, `latest` naming the last
                // one given, so nothing is dropped without a word (ISSUES #395)
                let oldest = self.mcp.activity.front().map(|a| a.seq).unwrap_or(latest + 1);
                let missed = if since > 0 { oldest.saturating_sub(since + 1) } else { 0 };
                let list: Vec<&Activity> = self.mcp.activity.iter().filter(|a| a.seq > since).collect();
                let (shown, more) = if since == 0 {
                    (&list[list.len().saturating_sub(100)..], false)
                } else {
                    (&list[..list.len().min(100)], list.len() > 100)
                };
                let changes: Vec<Value> = shown
                    .iter()
                    .map(|a| json!({"change": a.seq, "who": a.who, "what": a.what, "seconds_ago": r1(a.at.elapsed().as_secs_f64())}))
                    .collect();
                let upto = if more { shown.last().map(|a| a.seq).unwrap_or(latest) } else { latest };
                let mut out = json!({"latest": upto, "changes": changes});
                if more {
                    out["more"] = json!(true);
                }
                if missed > 0 {
                    out["missed"] = json!(missed);
                }
                if restarted {
                    out["restarted"] = json!(true);
                }
                Ok(out)
            }
            "list_effects" => Ok(json!({"effects": effect_names()})),
            "add_track" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_add_track(s, args)?;
                self.session_push("Assistant: Add Track");
                Ok(r)
            }
            "add_clip" => {
                let want = args.get("file").and_then(|v| v.as_str()).ok_or("file must be the name of an open file")?;
                let start = seconds(args.get("start")).ok_or("start must be seconds, 0 or more")?;
                let track = index_arg(args, "track", "track must be a track index")?;
                let tracks = self.session.as_ref().ok_or("no session is open")?.tracks.len();
                if track > tracks {
                    return Err(format!("track {track} is not there (the session has {tracks}; use {tracks} for a new one)"));
                }
                // a new track within the limit add_track keeps (ISSUES #396)
                if track == tracks && tracks >= 256 {
                    return Err("the session has 256 tracks already: put the clip on one of them".into());
                }
                let stem = |n: &str| std::path::Path::new(n).file_stem().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                let id = self
                    .files
                    .iter()
                    .find(|f| f.name == want)
                    .or_else(|| self.files.iter().find(|f| stem(&f.name) == stem(want)))
                    .map(|f| f.id)
                    .ok_or_else(|| format!("no open file is called {want} (see get_state's files)"))?;
                // still decoding: its rate and length are not known yet, and a clip of it would
                // be 0 s long (REVIEW item 308)
                if self.imports.is_pending(id) || self.extra.session_media.contains(&id) {
                    return Err(format!("{want} is still loading; try again in a moment."));
                }
                if self.offline.contains_key(&id) {
                    return Err(format!("{want} is offline: ask the person to relink it (Relink Media)."));
                }
                // a file at another rate would play fast or slow: the person decides (the Sample
                // Rate Mismatch question), never the assistant (REVIEW item 83)
                let (fr, sr) = (
                    self.file(id).map(|f| f.data.rate).unwrap_or(0),
                    self.session.as_ref().map(|s| s.rate).unwrap_or(0),
                );
                if fr != sr {
                    return Err(format!(
                        "{want} is {fr} Hz and the session is {sr} Hz: it would play at the wrong speed. Ask the person to convert it (Edit > Convert Sample Type) or to add it themselves."
                    ));
                }
                // the person's selection stays theirs (REVIEW item 211)
                let kept = self.session.as_ref().map(|s| (s.selected_track, s.selected_clip));
                self.add_clip_at(id, track, start);
                if let (Some(s), Some((t, c))) = (self.session.as_mut(), kept) {
                    s.selected_track = t;
                    s.selected_clip = c;
                }
                self.name_last_step("Assistant: Insert Clip");
                let clip = self.session.as_ref().and_then(|s| s.tracks.get(track)).map(|t| t.clips.len().saturating_sub(1)).unwrap_or(0);
                Ok(json!({"track": track, "clip": clip}))
            }
            "move_clip" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_move_clip(s, args)?;
                self.session_push("Assistant: Move Clip");
                Ok(r)
            }
            "set_clip" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_set_clip(s, args)?;
                self.session_push("Assistant: Clip");
                Ok(r)
            }
            "remove_clip" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_remove_clip(s, args)?;
                self.session_push("Assistant: Remove Clip");
                Ok(r)
            }
            "add_marker" => {
                let t = seconds(args.get("seconds")).ok_or("seconds must be 0 or more")?;
                let given = clean_name(args.get("name"));
                // the answer names the time stored: a Waveform marker stays within the file
                // (REVIEW item 215)
                let t = match self.mode {
                    crate::app::Mode::Multitrack => {
                        let prefs = &self.prefs;
                        let s = self.session.as_mut().ok_or("no session is open")?;
                        let t = op_add_marker(s, args, &|n| prefs.marker_name(n))?;
                        // an undo step, as the Allow window promises (REVIEW item 85)
                        self.session_push("Assistant: Add Marker");
                        t
                    }
                    crate::app::Mode::Waveform => {
                        let n = self.cur().ok_or("no file is open")?.markers.len();
                        let name = given.unwrap_or_else(|| self.prefs.marker_name(n + 1));
                        let f = self.cur_mut().ok_or("no file is open")?;
                        let t = t.min(f.data.duration());
                        f.markers.push(crate::session::Marker { name, time: t, duration: 0.0 });
                        f.markers.sort_by(|a, b| a.time.total_cmp(&b.time));
                        t
                    }
                };
                Ok(format!("marker at {t:.3} s").into())
            }
            "add_effect" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_add_effect(s, args)?;
                self.session_push("Assistant: Add Effect");
                Ok(r)
            }
            "get_effects" => {
                let target = self.mcp_rack(args)?;
                let (rack, slots, _) = self.rack_get(target).ok_or("that rack is not there")?;
                let list: Vec<Value> = slots
                    .iter()
                    .enumerate()
                    .map(|(i, e)| {
                        json!({
                            "slot": i,
                            "effect": e.effect.name(),
                            "enabled": e.enabled,
                            "mix": r1(e.mix as f64),
                            "params": knobs(&e.effect).into_iter().map(|k| {
                                let mut v = json!({"param": k.path, "name": k.name, "value": r1(k.value as f64), "min": r1(k.min as f64), "max": r1(k.max as f64)});
                                if !k.choices.is_empty() {
                                    v["choices"] = json!(k.choices);
                                }
                                v
                            }).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                Ok(json!({"rack": rack, "effects": list}))
            }
            "set_effect" => {
                let (target, slot, mut slots) = self.mcp_rack_slot(args)?;
                let changed = op_set_effect_slot(&mut slots[slot], args)?;
                let msg = format!("{} (slot {slot}): {changed}", slots[slot].effect.name());
                self.mcp_rack_set(target, slots, "Assistant: Effect Setting");
                Ok(msg.into())
            }
            "remove_effect" => {
                let (target, slot, mut slots) = self.mcp_rack_slot(args)?;
                let gone = slots.remove(slot);
                // (`rack_set` moves the automation with the effects)
                self.mcp_rack_set(target, slots, "Assistant: Remove Effect");
                self.mcp_forget_rack_picks(target);
                Ok(format!("removed {}", gone.effect.name()).into())
            }
            "move_effect" => {
                let target = self.mcp_rack(args)?;
                let slot = index_arg(args, "slot", "slot must be a slot index from get_effects")?;
                let to = index_arg(args, "to", "to must be a slot index")?;
                let (_, mut slots, _) = self.rack_get(target).ok_or("that rack is not there")?;
                if slot >= slots.len() {
                    return Err(format!("there is no effect in slot {slot}"));
                }
                let to = to.min(slots.len() - 1);
                if to == slot {
                    return Ok(format!("{} stays in slot {slot}", slots[slot].effect.name()).into());
                }
                let e = slots.remove(slot);
                let label = e.effect.name().to_string();
                slots.insert(to, e);
                // every effect keeps its automation (`rack_set` moves it with the effects)
                self.mcp_rack_set(target, slots, "Assistant: Move Effect");
                self.mcp_forget_rack_picks(target);
                Ok(format!("{label} moved from slot {slot} to slot {to}").into())
            }
            "remove_track" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_remove_track(s, args)?;
                self.forget_track_windows();
                self.session_push("Assistant: Delete Track");
                Ok(r)
            }
            "add_bus" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                if s.tracks.len() >= 256 {
                    return Err("the session has 256 tracks already".into());
                }
                let i = s.add_bus();
                if let Some(n) = clean_name(args.get("name")) {
                    s.tracks[i].name = n;
                }
                self.session_push("Assistant: Add Bus Track");
                Ok(json!({"track": i}))
            }
            "set_routing" => {
                let hardware = self.output_pairs();
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_set_routing(s, args, &hardware)?;
                self.session_push("Assistant: Routing");
                Ok(r)
            }
            "get_automation" => {
                let s = self.session.as_ref().ok_or("no session is open")?;
                let env_json = |param: &str, name: &str, lo: f32, hi: f32, e: &[(f64, f32)], hs: &[crate::curves::Handles], scale: f32| {
                    json!({"param": param, "name": name, "min": r1((lo * scale) as f64), "max": r1((hi * scale) as f64), "keyframes": keys_json(e, hs, scale)})
                };
                if matches!(args.get("track"), Some(Value::String(m)) if m.eq_ignore_ascii_case("master")) {
                    return Ok(json!({"track": "master", "envelopes": [
                        env_json("volume", "Volume (dB)", -96.0, crate::session::TRACK_DB_MAX, &s.master.vol_env, &s.master.vol_h, 1.0)
                    ]}));
                }
                let i = index_arg(args, "track", "track must be a track index or \"master\"")?;
                let t = s.tracks.get(i).ok_or_else(|| format!("there is no track {i}"))?;
                if let Some(ci) = args.get("clip").and_then(|v| v.as_u64()) {
                    let c = t.clips.get(ci as usize).ok_or_else(|| format!("track {i} has no clip {ci}"))?;
                    let k = &c.curves;
                    return Ok(json!({"track": i, "clip": ci, "length": r1(c.len), "envelopes": [
                        env_json("volume", "Clip volume (dB, added to its gain)", -96.0, 24.0, &c.env, &k.env_h, 1.0),
                        env_json("pan", "Clip pan", -1.0, 1.0, &c.pan_env, &k.pan_h, 100.0),
                        env_json("fade_in", "Fade-in points (fraction through the fade, gain 0..1)", 0.0, 1.0, &k.fin_pts, &k.fin_h, 1.0),
                        env_json("fade_out", "Fade-out points (fraction from the silent end, gain 0..1)", 0.0, 1.0, &k.fout_pts, &k.fout_h, 1.0)
                    ], "fades": {
                        "fade_in": r1(c.fade_in), "fade_in_shape": r1(k.fin_shape as f64),
                        "fade_out": r1(c.fade_out), "fade_out_shape": r1(k.fout_shape as f64)
                    }}));
                }
                let mut env = vec![
                    env_json("volume", "Volume (dB)", -96.0, crate::session::TRACK_DB_MAX, &t.vol_env, &t.auto.vol_h, 1.0),
                    env_json("pan", "Pan", -1.0, 1.0, &t.auto.pan_env, &t.auto.pan_h, 100.0),
                ];
                for p in t.auto.params.iter().filter(|p| !p.env.is_empty()) {
                    // (drawn for an old Bit Crusher: its setting is listed as a Rate Divide below)
                    let old = crate::craftfx::is_old_rate(&p.label);
                    let name = if old { format!("{} (Hz, from an older version; set_automation replaces it with a lane in the unit under automatable)", p.label) } else { p.label.clone() };
                    env.push(env_json(&p.key, &name, p.min, p.max, &p.env, &p.hs, 1.0));
                }
                let automatable: Vec<Value> = automatable(t)
                    .into_iter()
                    .map(|(k, l, _, lo, hi)| json!({"param": k, "name": l, "min": r1(lo as f64), "max": r1(hi as f64)}))
                    .collect();
                let mode = crate::session::AUTOMATION_MODES.get(t.io.automation as usize).copied().unwrap_or("Read");
                Ok(json!({"track": i, "mode": mode, "envelopes": env, "automatable": automatable}))
            }
            "set_automation" => {
                let s = self.session.as_mut().ok_or("no session is open")?;
                let r = op_set_automation(s, args)?;
                self.forget_picked_keys();
                self.session_push("Assistant: Automation");
                Ok(r)
            }
            "set_curve" => {
                let param = args
                    .get("param")
                    .and_then(|v| v.as_str())
                    .ok_or("param must be the envelope's param from get_automation")?
                    .trim()
                    .to_string();
                let k = index_arg(args, "keyframe", "keyframe must be a keyframe index (0 is the first)")?;
                let curve = curve_named(args.get("curve").unwrap_or(&json!("bezier")))?;
                let spec = KeySpec {
                    t: 0.0,
                    v: 0.0,
                    curve: Some(curve),
                    h_in: handle_arg(args.get("in"))?,
                    h_out: handle_arg(args.get("out"))?,
                };
                let s = self.session.as_mut().ok_or("no session is open")?;
                let what = {
                    let e = env_target(s, args, &param, None)?;
                    let n = e.env.len();
                    if k >= n {
                        return Err(format!("{} has {n} keyframes; there is no keyframe {k}", e.what));
                    }
                    crate::curves::fit(e.hs, n);
                    e.hs[k] = handles_for(e.env, k, &spec, &e);
                    format!("{}: keyframe {k} {}", e.what, curve_name(e.hs[k].interp()))
                };
                self.session_push("Assistant: Keyframe Curve");
                Ok(what.into())
            }
            _ => Err(format!("unknown tool {name}")),
        }
    }

    /// The time of the keyframe that set_curve's arguments name.
    fn keyframe_named(&self, args: &Value) -> Option<f64> {
        use crate::keys::EnvTarget;
        let s = self.session.as_ref()?;
        let (track, _, param) = envelope_named(args);
        let target = if track == "master" {
            EnvTarget::MasterVol
        } else {
            let t = s.tracks.get(args["track"].as_u64()? as usize)?;
            let clip = args["clip"].as_u64().map(|c| t.clips.get(c as usize).map(|c| c.id));
            match (clip, param.as_str()) {
                (Some(c), "volume") => EnvTarget::ClipVol(c?),
                (Some(c), "pan") => EnvTarget::ClipPan(c?),
                (Some(c), "fade_in") => EnvTarget::FadeIn(c?),
                (Some(c), _) => EnvTarget::FadeOut(c?),
                (None, "volume") => EnvTarget::TrackVol(t.id),
                (None, "pan") => EnvTarget::TrackPan(t.id),
                (None, _) => EnvTarget::TrackParam(t.id, lane_there(t, &param)? as u32),
            }
        };
        Some(crate::keys::env_of(s, target)?.0.get(args["keyframe"].as_u64()? as usize)?.0)
    }

    /// What is at `p` now.
    fn id_at(&self, p: &Place) -> Meant {
        #[cfg(test)]
        LOOKS.with(|n| n.set(n.get() + 1));
        let track = |i: usize| self.session.as_ref()?.tracks.get(i);
        let id = match p {
            Place::Session => self.session.as_ref().map(|s| s.uid),
            Place::File => self.cur().map(|f| f.id),
            Place::Editor => Some(u64::from(self.mode == crate::app::Mode::Multitrack)),
            Place::Preview => self.preview_next(),
            Place::LastCommand => crate::commands::all().position(|c| Some(c.id) == self.last_cmd.as_deref()).map(|i| i as u64),
            Place::Track(i) => track(*i).map(|t| t.id),
            Place::Clip(i, c) => track(*i).and_then(|t| t.clips.get(*c)).map(|c| c.id),
            Place::Slot(args, k) => self.mcp_rack(args).ok().and_then(|t| self.rack_slots(t)?.get(*k)).map(|e| e.uid),
            Place::Lane(i, param) => track(*i).and_then(|t| {
                // (a key names its slot, whatever is there: ISSUES #1034)
                let key = if param.starts_with("fx.") { param.clone() } else { lane_key(t, param)? };
                crate::session::fx_place(&key).map_or(Some(0), |(slot, _)| t.rack.get(slot).map(|e| e.uid))
            }),
            Place::Keyframe(args) => self.keyframe_named(args).map(f64::to_bits),
        };
        id.map_or(Meant::Nothing, Meant::This)
    }

    /// The command a run_command call runs: for Repeat Last Command the one it repeats (ISSUES #1008).
    /// Empty for another tool.
    fn command_run<'a>(&'a self, name: &str, args: &'a Value) -> &'a str {
        match args["id"].as_str().filter(|_| name == "run_command") {
            Some(REPEAT_LAST) => self.last_cmd.as_deref().unwrap_or(REPEAT_LAST),
            id => id.unwrap_or(""),
        }
    }

    /// What a tool call works on. A command not in the table may work on both (ISSUES #996, #997).
    fn call_works_on(&self, name: &str, args: &Value) -> WorksOn {
        match name {
            // (only looking, or never run)
            _ if call_level(name, args).is_none_or(|l| l == 0) => WorksOn::Nothing,
            // the Script window's text
            "write_script" => WorksOn::Nothing,
            "run_command" => crate::commands::works_on(self.command_run(name, args)).unwrap_or(WorksOn::Both),
            "add_marker" | "set_playhead" | "set_selection" => WorksOn::Editor,
            _ if on_file(args) => WorksOn::File,
            _ => WorksOn::Session,
        }
    }

    /// Everything the edits in `msg` act on, as it is now. A script may count any track and clip there is.
    fn acts_on(&self, msg: &Value) -> ActsOn {
        let mut v = vec![];
        for (name, args) in each_request(msg).iter().filter(|_| is_edit(msg)).filter_map(tool_call) {
            v.extend_from_slice(match self.call_works_on(&name, &args) {
                WorksOn::Session => &[Place::Session],
                WorksOn::File => &[Place::File],
                WorksOn::Editor if self.mode == crate::app::Mode::Multitrack => &[Place::Editor, Place::Session],
                WorksOn::Editor => &[Place::Editor, Place::File],
                WorksOn::Both => &[Place::Session, Place::File],
                WorksOn::Preview => &[Place::Preview],
                WorksOn::Nothing => &[],
            });
            v.extend((args["id"] == REPEAT_LAST).then_some(Place::LastCommand));
            if runs_script(&name, &args) {
                for (i, t) in self.session.iter().flat_map(|s| &s.tracks).enumerate() {
                    v.push(Place::Track(i));
                    v.extend((0..t.clips.len()).map(|c| Place::Clip(i, c)));
                }
            }
            let number = |key: &str| args[key].as_u64().map(|n| n as usize);
            v.extend(["track", "to_track", "output", "send_to"].into_iter().filter_map(number).map(Place::Track));
            v.extend(number("track").zip(number("clip")).map(|(t, c)| Place::Clip(t, c)));
            v.extend(number("slot").map(|k| Place::Slot(json!({"track": args["track"], "clip": args["clip"]}), k)));
            v.extend(lane_named(&name, &args).map(|(i, param)| Place::Lane(i, param.to_ascii_lowercase())));
            if name == "set_curve" {
                v.push(Place::Keyframe(args));
            }
        }
        v.into_iter().map(|p| (p.clone(), self.id_at(&p))).collect()
    }

    /// Is everything an edit acts on still what it means?
    fn still_there(&self, acts_on: &ActsOn) -> bool {
        acts_on.iter().all(|(p, m)| self.id_at(p) == *m)
    }

    /// A request that just came, with what it means from now on. A lane named by its label is the one of that
    /// name now: the key says which, whatever else gets the name meanwhile (ISSUES #1035).
    fn arrived(&self, mut req: McpRequest, at: Instant) -> HeldEdit {
        let calls = match &mut req.msg {
            Value::Array(batch) => batch.as_mut_slice(),
            one => std::slice::from_mut(one),
        };
        for m in calls {
            let key = tool_call(m).and_then(|(name, args)| {
                let (i, param) = lane_named(&name, &args)?;
                lane_key(self.session.as_ref()?.tracks.get(i)?, param)
            });
            if let (Some(key), Some(param)) = (key, m.pointer_mut("/params/arguments/param")) {
                *param = key.into();
            }
        }
        let acts_on = self.acts_on(&req.msg);
        HeldEdit { req, at, acts_on }
    }

    /// Keep an edit for when the person lets the mouse go (`at`: since when it waits).
    pub(crate) fn hold_edit(&mut self, req: McpRequest, at: Instant) {
        let edit = self.arrived(req, at);
        self.mcp.held.push_back(edit);
    }

    /// The rack a tool's arguments name (see `mcp_rack`), its `slot` and its effects, the slot
    /// checked to hold one.
    fn mcp_rack_slot(&self, args: &Value) -> Result<(crate::rack::RackTarget, usize, Vec<crate::dsp::EffectSlot>), String> {
        let target = self.mcp_rack(args)?;
        let slot = index_arg(args, "slot", "slot must be a slot index from get_effects")?;
        let (_, slots, _) = self.rack_get(target).ok_or("that rack is not there")?;
        if slot >= slots.len() {
            return Err(format!("there is no effect in slot {slot}"));
        }
        Ok((target, slot, slots))
    }

    /// The rack a tool's `track` (and `clip`) names: a track's, the Master's ("master"), the open
    /// file's ("file") or a clip's.
    fn mcp_rack(&self, args: &Value) -> Result<crate::rack::RackTarget, String> {
        use crate::rack::RackTarget;
        let clip = args.get("clip").and_then(|v| v.as_u64()).map(|v| v as usize);
        // a clip given with the Master or the file: never another rack edited (REVIEW item 88)
        // (a null clip is a clip left out, ISSUES #735)
        if args.get("clip").is_some_and(|v| !v.is_null()) && matches!(args.get("track"), Some(Value::String(_))) {
            return Err("clips belong to tracks: give a track index with clip".into());
        }
        match args.get("track") {
            Some(Value::String(t)) if t.eq_ignore_ascii_case("master") => {
                self.session.as_ref().ok_or("no session is open")?;
                Ok(RackTarget::Track(crate::session::MASTER_INDEX))
            }
            Some(Value::String(t)) if t.eq_ignore_ascii_case("file") => {
                Ok(RackTarget::File(self.cur().ok_or("no file is open")?.id))
            }
            Some(v) => {
                let i = v.as_u64().ok_or("track must be a track index, \"master\" or \"file\"")? as usize;
                let s = self.session.as_ref().ok_or("no session is open")?;
                let t = s.tracks.get(i).ok_or_else(|| format!("there is no track {i}"))?;
                match clip {
                    Some(c) => Ok(RackTarget::Clip(t.clips.get(c).ok_or_else(|| format!("track {i} has no clip {c}"))?.id)),
                    None => Ok(RackTarget::Track(i)),
                }
            }
            None => Err("track is needed (an index, \"master\" or \"file\")".into()),
        }
    }

    /// Store a rack an assistant changed, as one undo step named for it.
    fn mcp_rack_set(&mut self, t: crate::rack::RackTarget, slots: Vec<crate::dsp::EffectSlot>, label: &str) {
        match t {
            // a file's rack is not part of its audio's history (as when the person turns it)
            crate::rack::RackTarget::File(_) => self.rack_set(t, slots, None),
            _ => self.rack_set(t, slots, Some(label)),
        }
    }

    /// Bring the list of changes up to date: whatever changed in the project since it was last
    /// looked at is `who`'s (the person's at the start of a frame, the assistant's straight after
    /// one of its tools ran).
    pub fn note_changes(&mut self, who: &'static str) {
        let now = self.snapshot();
        let Some(was) = self.mcp.seen.replace(now.clone()) else {
            return;
        };
        let mut what = vec![];
        if now.session != was.session {
            if let (Some((_, _, _, _, uid, _)), Some((_, _, _, _, puid, _))) = (&now.session, &was.session)
                && uid != puid
            {
                // another session (opened or made): its history starts afresh, which read as an
                // Undo, and the assistant went on with the old one's indices (ISSUES.md #394)
                let name = self.session.as_ref().map(|s| s.name.clone()).unwrap_or_default();
                what.push(format!("Multitrack: another session was opened ({name}); list_tracks again"));
            } else if let (Some((pos, len, label, marks, _, rev)), Some((ppos, plen, _, pmarks, _, prev))) = (&now.session, &was.session) {
                if pos < ppos {
                    what.push("Multitrack: Undo".to_string());
                } else if pos > ppos && len == plen {
                    what.push(format!("Multitrack: Redo {label}"));
                } else if pos != ppos || len != plen || rev != prev || now.session.as_ref().map(|s| &s.2) != was.session.as_ref().map(|s| &s.2) {
                    what.push(format!("Multitrack: {label}"));
                }
                if marks > pmarks && what.is_empty() {
                    what.push("Multitrack: Add Marker".into());
                }
            } else if now.session.is_some() {
                what.push("Multitrack: a session was opened".into());
            }
        }
        if now.file != was.file {
            match (&now.file, &was.file) {
                (Some((id, pos, _, label, marks, ver)), Some((pid, ppos, plen, _, pmarks, pver))) if id == pid => {
                    let len = now.file.as_ref().map(|f| f.2).unwrap_or(0);
                    if pos < ppos {
                        what.push("Waveform: Undo".into());
                    } else if pos > ppos && len == *plen {
                        what.push(format!("Waveform: Redo {label}"));
                    } else if pos != ppos || len != *plen || ver != pver {
                        what.push(format!("Waveform: {label}"));
                    } else if marks > pmarks {
                        what.push("Waveform: Add Marker".into());
                    }
                }
                (Some(_), _) => what.push(format!("Waveform: switched to {}", self.cur().map(|f| f.name.clone()).unwrap_or_default())),
                _ => {}
            }
        }
        for w in what {
            let seq = self.mcp.next_seq.max(1);
            self.mcp.next_seq = seq + 1;
            self.mcp.activity.push_back(Activity { seq, who, what: w, at: Instant::now() });
            while self.mcp.activity.len() > MAX_ACTIVITY {
                self.mcp.activity.pop_front();
            }
        }
    }

    /// The parts of the project `note_changes` compares.
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            session: self.session.as_ref().map(|s| {
                let label = self.session_hist.get(self.session_hist_pos).map(|h| h.0.clone()).unwrap_or_default();
                (self.session_hist_pos, self.session_hist.len(), label, s.markers.len(), s.uid, self.session_steps)
            }),
            file: self.cur().map(|f| {
                let label = f.history.get(f.hist_pos).map(|h| h.0.clone()).unwrap_or_default();
                (f.id, f.hist_pos, f.history.len(), label, f.markers.len(), f.version)
            }),
        }
    }

    /// Whether an AI assistant is at work: it changed something in the last minute, or an edit
    /// of its waits (for Allow, or for the person to let go of the mouse).
    pub fn assistant_active(&self) -> bool {
        !self.mcp.pending.is_empty()
            || !self.mcp.held.is_empty()
            || self
                .mcp
                .activity
                .iter()
                .rev()
                .find(|a| a.who == "assistant")
                .is_some_and(|a| a.at.elapsed() < Duration::from_secs(60))
    }

    /// Name the session's newest History step (an assistant's step made by a shared helper).
    fn name_last_step(&mut self, label: &str) {
        if let Some(step) = self.session_hist.get_mut(self.session_hist_pos) {
            step.0 = label.to_string();
        }
    }

    fn mcp_state(&self) -> Value {
        let mode = match self.mode {
            crate::app::Mode::Waveform => "Waveform",
            crate::app::Mode::Multitrack => "Multitrack",
        };
        let sel = self.active_selection();
        json!({
            "editor": mode,
            "playing": self.is_playing(),
            "playhead": r1(self.cursor()),
            "selection": sel.map(|(a, b)| json!([r1(a), r1(b)])),
            "session": self.session.as_ref().map(|s| json!({
                "name": s.name,
                "saved_at": s.path.as_ref().map(|p| p.display().to_string()),
                "sample_rate": s.rate,
                "length": r1(s.length()),
                "tracks": s.tracks.len(),
            })),
            "files": self.files.iter().map(|f| json!({
                "name": f.name,
                "seconds": r1(f.data.duration()),
                "channels": f.data.channels(),
                "sample_rate": f.data.rate,
                "offline": self.offline.contains_key(&f.id),
            })).collect::<Vec<_>>(),
            "current_file": self.cur().map(|f| f.name.clone()),
            "permission": LEVELS[self.prefs.mcp_level.min(3) as usize].0,
        })
    }

    fn mcp_tracks(&self) -> Value {
        let Some(s) = &self.session else {
            return json!([]);
        };
        Value::Array(
            s.tracks
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    json!({
                        "track": i,
                        "name": t.name,
                        "volume_db": r1(t.volume_db as f64),
                        "pan": (t.pan * 100.0).round(),
                        "mute": t.mute,
                        "solo": t.solo,
                        // its track group (null: none); the group's mute and solo act on it too
                        "group": t.group.and_then(|g| s.track_group(g)).map(|g| json!({
                            "name": g.name,
                            "folded": g.folded,
                            "mute": g.mute,
                            "solo": g.solo,
                        })),
                        "prerender": t.prerender,
                        "bus": t.bus,
                        "output": route_out(s, &t.io.output),
                        "send": if t.bus { Value::Null } else { json!({
                            "to": route_out(s, &t.send.target),
                            "on": t.send.on,
                            "send_db": r1(t.send.level_db as f64),
                            "pre_fader": t.send.pre_fader,
                        }) },
                        "automated": automated(t),
                        "effects": t.rack.iter().map(|e| e.effect.name()).collect::<Vec<_>>(),
                        "clips": t.clips.iter().enumerate().map(|(ci, c)| json!({
                            "clip": ci,
                            "name": c.name,
                            "file": self.file(c.file_id).map(|f| f.name.clone()),
                            "start": r1(c.start),
                            "length": r1(c.len),
                            "gain_db": r1(c.gain_db as f64),
                            "mute": c.muted,
                            "fade_in": r1(c.fade_in),
                            "fade_out": r1(c.fade_out),
                            "stretch_percent": r1(100.0 / c.speed.max(1e-6)),
                        })).collect::<Vec<_>>(),
                    })
                })
                .collect(),
        )
    }

    /// The text to paste into an assistant's settings to connect it to AudioCraft.
    pub fn mcp_client_config(&self) -> String {
        let exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "audiocraft".into());
        json!({
            "mcpServers": {
                "audiocraft": {"command": exe, "args": ["--mcp-stdio"]}
            }
        })
        .to_string()
    }
}

/// One knob or slider of an effect: the path `set_auto_param` takes, its label, value, range
/// and, for a choice, its options.
struct Knob {
    path: String,
    name: String,
    value: f32,
    min: f32,
    max: f32,
    choices: Vec<String>,
}

/// An effect's knobs and sliders (a plug-in's with the names, ranges and options it reports).
fn knobs(e: &crate::dsp::Effect) -> Vec<Knob> {
    let info = match e {
        crate::dsp::Effect::Plugin { id, .. } => crate::plugins::info(id),
        _ => None,
    };
    let ids: Vec<String> = match e {
        crate::dsp::Effect::Plugin { params, .. } | crate::dsp::Effect::Imported { params, .. } => {
            params.iter().map(|p| p.0.clone()).collect()
        }
        _ => vec![],
    };
    e.auto_params()
        .into_iter()
        .enumerate()
        .map(|(i, (path, name, value, min, max))| {
            let spec = info.and_then(|inf| ids.get(i).and_then(|id| inf.params.iter().find(|p| p.id == id.as_str())));
            match spec {
                Some(p) => Knob {
                    path,
                    name: p.name.to_string(),
                    value,
                    min: p.min,
                    max: p.max,
                    choices: p.choices.iter().map(|c| c.to_string()).collect(),
                },
                None => Knob { path, name, value, min, max, choices: vec![] },
            }
        })
        .collect()
}

/// The knob of `e` called `want`: its path, label or (a plug-in's) parameter id, any letter case.
fn find_knob(e: &crate::dsp::Effect, want: &str) -> Option<Knob> {
    let w = want.trim().to_lowercase();
    let ids: Vec<String> = match e {
        crate::dsp::Effect::Plugin { params, .. } | crate::dsp::Effect::Imported { params, .. } => {
            params.iter().map(|p| p.0.to_lowercase()).collect()
        }
        _ => vec![],
    };
    knobs(e).into_iter().enumerate().find(|(i, k)| {
        k.path.to_lowercase() == w || k.name.to_lowercase() == w || ids.get(*i).is_some_and(|id| *id == w)
    }).map(|(_, k)| k)
}

/// What becomes of a request that arrives while the person may be dragging.
#[derive(Debug, PartialEq)]
pub(crate) enum Held {
    Hold,
    Run,
    Busy,
}

/// Held while the mouse is down (an edit), up to 64; past that it is refused, never run ahead
/// of the ones held (REVIEW item 213).
pub(crate) fn while_dragging(dragging: bool, held: usize, edit: bool) -> Held {
    match (dragging && edit, held < 64) {
        (false, _) => Held::Run,
        (true, true) => Held::Hold,
        (true, false) => Held::Busy,
    }
}

/// A `tools/call` message's tool name and arguments (`Null` when it gives none); None when it
/// names no tool.
fn tool_call(m: &Value) -> Option<(String, Value)> {
    let p = m.get("params")?;
    let name = p.get("name")?.as_str()?.to_string();
    Some((name, p.get("arguments").cloned().unwrap_or(Value::Null)))
}

/// A tool call's arguments: an object (left out or null: none).
fn call_args(given: Value) -> Result<Value, &'static str> {
    match given {
        Value::Null => Ok(json!({})),
        a if a.is_object() => Ok(a),
        _ => Err("arguments must be an object"),
    }
}

/// A request's id and method; or, for what is no request to run, the answer to it: none for a
/// notification (initialized, cancelled...) and for a response from the client (AudioCraft never
/// asks it anything), an error for a malformed one.
fn request_head(m: &Value) -> Result<(Value, &str), Option<Value>> {
    let bad = |id: &Value, why: &str| Err(Some(rpc_error(id, -32600, why)));
    let Some(obj) = m.as_object() else {
        return bad(&Value::Null, "invalid request: expected a JSON-RPC object");
    };
    let id = obj.get("id");
    let Some(method) = obj.get("method").and_then(|v| v.as_str()) else {
        return match id {
            Some(id) if !obj.contains_key("result") && !obj.contains_key("error") => bad(id, "invalid request: no method"),
            _ => Err(None),
        };
    };
    let Some(id) = id else { return Err(None) };
    if !(id.is_string() || id.is_i64() || id.is_u64()) {
        return bad(&Value::Null, "the request id must be a string or an integer");
    }
    if obj.get("jsonrpc").and_then(|v| v.as_str()) != Some("2.0") {
        return bad(id, "jsonrpc must be \"2.0\"");
    }
    Ok((id.clone(), method))
}

/// Whether a message (one request or a batch) holds an edit (a tool at the Edit level or above).
fn is_edit(msg: &Value) -> bool {
    // a notification (no id) never runs a tool: it is no edit (REVIEW item 91)
    let one = |m: &Value| {
        m.get("id").is_some_and(|id| !id.is_null()) && m.get("method").and_then(|v| v.as_str()) == Some("tools/call") && {
            let (name, args) = tool_call(m).unwrap_or_default();
            call_level(&name, &args).is_some_and(|l| l >= 2)
        }
    };
    each_request(msg).iter().any(one)
}

/// Is the call about the open file (its rack)?
fn on_file(args: &Value) -> bool {
    args["track"].as_str().is_some_and(|t| t.eq_ignore_ascii_case("file"))
}

/// Does the call run a script (its own, or the one in the Script window)?
fn runs_script(name: &str, args: &Value) -> bool {
    name == "run_script" || name == "run_command" && args.get("id").and_then(Value::as_str) == Some("script.run")
}

/// The command that repeats another one.
const REPEAT_LAST: &str = "edit.repeat_last";

/// The requests of a message: the batch's, or the one it is.
fn each_request(msg: &Value) -> &[Value] {
    msg.as_array().map_or(std::slice::from_ref(msg), Vec::as_slice)
}

/// A finite number.
fn number(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// A number of seconds, 0 or more and at most the time fields' limit (REVIEW item 33).
fn seconds(v: Option<&Value>) -> Option<f64> {
    number(v).filter(|t| (0.0..=crate::panels::TIME_MAX).contains(t))
}

/// The index argument `key` of a tool call, or `why` when it is missing or not a whole number.
fn index_arg(args: &Value, key: &str, why: &str) -> Result<usize, String> {
    args.get(key).and_then(Value::as_u64).map(|v| v as usize).ok_or_else(|| why.to_string())
}

/// A name without control characters, at most 64 characters, not blank.
fn clean_name(v: Option<&Value>) -> Option<String> {
    let n = crate::tgroups::short_name(v?.as_str()?);
    (!n.trim().is_empty()).then_some(n)
}

/// A routing name as list_tracks shows it: "master", "none", a bus by its track index and name,
/// or a hardware output.
fn route_out(s: &crate::session::Session, name: &str) -> Value {
    match crate::session::bus_ref(name) {
        Some(id) => match s.tracks.iter().position(|t| t.id == id && t.bus) {
            Some(i) => json!({"bus": i, "name": s.tracks[i].name}),
            None => json!("none"),
        },
        None if name == "Master" => json!("master"),
        None if name == "None" => json!("none"),
        None => json!(name),
    }
}

/// The routing name an assistant's `output` / `send_to` means: "master", "none", a bus by
/// track index or name, or (outputs only) a hardware output.
fn route_named(s: &crate::session::Session, v: &Value, hardware: &[String], output: bool) -> Result<String, String> {
    let bus = |i: usize| -> Result<String, String> {
        let t = s.tracks.get(i).ok_or_else(|| format!("there is no track {i}"))?;
        if !t.bus {
            return Err(format!("track {i} ({}) is not a bus (add_bus makes one)", t.name));
        }
        Ok(crate::session::Session::bus_name_for(t.id))
    };
    if let Some(i) = v.as_u64() {
        return bus(i as usize);
    }
    let n = v.as_str().ok_or("give a bus's track index, its name, \"master\" or \"none\"")?.trim();
    if n.eq_ignore_ascii_case("none") {
        return Ok("None".into());
    }
    if output && n.eq_ignore_ascii_case("master") {
        return Ok("Master".into());
    }
    if let Some(i) = s.tracks.iter().position(|t| t.bus && t.name.eq_ignore_ascii_case(n)) {
        return bus(i);
    }
    if output
        && let Some(h) = hardware.iter().find(|h| h.eq_ignore_ascii_case(n)) {
            return Ok(h.clone());
        }
    let busses: Vec<String> = s.busses().into_iter().map(|(_, n)| n).collect();
    Err(format!(
        "no bus{} is called {n}; busses: {}",
        if output { " or output" } else { "" },
        if busses.is_empty() { "none yet (add_bus makes one)".to_string() } else { busses.join(", ") }
    ))
}

/// The parameters of a track that have automation keyframes.
fn automated(t: &crate::session::Track) -> Vec<String> {
    let mut v = vec![];
    if !t.vol_env.is_empty() {
        v.push("volume".to_string());
    }
    if !t.auto.pan_env.is_empty() {
        v.push("pan".to_string());
    }
    v.extend(t.auto.params.iter().filter(|p| !p.env.is_empty()).map(|p| p.key.clone()));
    v
}

/// An envelope's keyframes for an assistant: a plain `[seconds, value]` for a straight-line
/// keyframe, an object with its curve (and Bezier handles) otherwise. Values are in the
/// assistant's units (`scale` times the stored value: pan -100..100).
fn keys_json(env: &[(f64, f32)], hs: &[crate::curves::Handles], scale: f32) -> Vec<Value> {
    let n = env.len();
    env.iter()
        .enumerate()
        .map(|(i, (t, v))| {
            let h = crate::curves::h_at(hs, n, i);
            match h.interp() {
                crate::curves::Interp::Linear => json!([r1(*t), r1((*v * scale) as f64)]),
                crate::curves::Interp::Hold => json!({"seconds": r1(*t), "value": r1((*v * scale) as f64), "curve": "hold"}),
                m => json!({
                    "seconds": r1(*t),
                    "value": r1((*v * scale) as f64),
                    "curve": curve_name(m),
                    "in": [r1(h.in_dt), r1((h.in_dv * scale) as f64)],
                    "out": [r1(h.out_dt), r1((h.out_dv * scale) as f64)],
                }),
            }
        })
        .collect()
}

fn curve_name(m: crate::curves::Interp) -> &'static str {
    match m {
        crate::curves::Interp::Linear => "linear",
        crate::curves::Interp::Hold => "hold",
        crate::curves::Interp::Bezier => "bezier",
        crate::curves::Interp::BezierBroken => "broken",
    }
}

/// A curve by name: linear, hold, bezier (smooth handles in line) or broken (handles that
/// move independently).
fn curve_named(v: &Value) -> Result<crate::curves::Interp, String> {
    use crate::curves::Interp;
    let n = v.as_str().ok_or("curve must be \"linear\", \"hold\", \"bezier\" or \"broken\"")?;
    Ok(match n.trim().to_ascii_lowercase().replace(['-', ' '], "_").as_str() {
        "linear" | "straight" | "line" => Interp::Linear,
        "hold" | "step" => Interp::Hold,
        "bezier" | "smooth" | "curve" | "curved" => Interp::Bezier,
        "broken" | "bezier_broken" | "broken_bezier" | "cusp" => Interp::BezierBroken,
        other => return Err(format!("no curve is called {other}: use linear, hold, bezier or broken")),
    })
}

/// One keyframe as an assistant gives it.
struct KeySpec {
    t: f64,
    v: f32,
    /// `None`: straight line (or the call's own `curve`).
    curve: Option<crate::curves::Interp>,
    /// A handle as (seconds, value) from the keyframe, in the assistant's units.
    h_in: Option<(f64, f32)>,
    h_out: Option<(f64, f32)>,
}

/// A handle `[seconds, value]` (offset from its keyframe).
fn handle_arg(v: Option<&Value>) -> Result<Option<(f64, f32)>, String> {
    let Some(v) = v else { return Ok(None) };
    let a = v.as_array().filter(|a| a.len() == 2);
    let dt = a.and_then(|a| a[0].as_f64()).filter(|x| x.is_finite());
    let dv = a.and_then(|a| a[1].as_f64()).filter(|x| x.is_finite());
    match (dt, dv) {
        (Some(dt), Some(dv)) => Ok(Some((dt.clamp(-3600.0, 3600.0), dv as f32))),
        _ => Err(format!("{v} is not a handle: give [seconds, value] from its keyframe")),
    }
}

/// A keyframe: `[seconds, value]`, or `{"seconds", "value", "curve", "in", "out"}`.
fn key_spec(k: &Value, default_curve: Option<crate::curves::Interp>) -> Result<KeySpec, String> {
    let bad = || format!("{k} is not a keyframe: give [seconds (0 or more), value] or {{\"seconds\", \"value\", \"curve\", \"in\", \"out\"}}");
    let (t, v, curve, h_in, h_out) = if let Some(a) = k.as_array() {
        if a.len() != 2 {
            return Err(bad());
        }
        (number(a.first()), number(a.get(1)), default_curve, None, None)
    } else if let Some(o) = k.as_object() {
        let curve = match o.get("curve") {
            Some(c) => Some(curve_named(c)?),
            None => default_curve,
        };
        (
            number(o.get("seconds").or_else(|| o.get("time")).or_else(|| o.get("t"))),
            number(o.get("value").or_else(|| o.get("v"))),
            curve,
            handle_arg(o.get("in"))?,
            handle_arg(o.get("out"))?,
        )
    } else {
        return Err(bad());
    };
    let (Some(t), Some(v)) = (t.filter(|t| (0.0..=crate::panels::TIME_MAX).contains(t)), v) else {
        return Err(bad());
    };
    // handles given without a curve mean a Bezier keyframe
    let curve = curve.or((h_in.is_some() || h_out.is_some()).then_some(crate::curves::Interp::Bezier));
    Ok(KeySpec { t, v: v as f32, curve, h_in, h_out })
}

/// An envelope an assistant edits, with how its values are shown and limited.
struct EnvRef<'a> {
    env: &'a mut Vec<(f64, f32)>,
    hs: &'a mut Vec<crate::curves::Handles>,
    /// Shown value = stored value * scale (pan: 100).
    scale: f32,
    /// The stored range.
    lo: f32,
    hi: f32,
    /// Keyframe times are kept within 0..=tmax (a clip's length, a fade's 0..1).
    tmax: Option<f64>,
    /// On/off envelopes always hold.
    binary: bool,
    what: String,
    /// A track's other parameter: its automation key.
    key: Option<String>,
}

/// The keyframes about to come to an envelope, for the range its lane gets (`Track::settle_lane`).
#[derive(Clone, Copy, Default)]
struct Coming<'a> {
    /// Their values. Empty: nothing comes yet.
    asked: &'a [f32],
    /// What the lane played before it was cleared to be drawn anew.
    played: &'a [f32],
}

/// The track and the lane an edit of a track's automation names, but for its volume's and its pan's.
fn lane_named<'a>(name: &str, args: &'a Value) -> Option<(usize, &'a str)> {
    let param = args["param"].as_str()?.trim();
    let other = matches!(name, "set_automation" | "set_curve") && args["clip"].is_null() && !["volume", "pan"].iter().any(|p| param.eq_ignore_ascii_case(p));
    other.then_some(())?;
    Some((args["track"].as_u64()? as usize, param))
}

/// The lane of track `t` that `param` names, by its key or its name.
fn lane_there(t: &crate::session::Track, param: &str) -> Option<usize> {
    let same = |s: &str| s.eq_ignore_ascii_case(param.trim());
    // (a lane without keyframes has no name of its own: only its key counts)
    t.auto.params.iter().position(|a| same(&a.key) || !a.env.is_empty() && same(&a.label))
}

/// The key of the setting of track `t` that `param` names, by its key or its name: one with a lane, or else
/// any that can get one.
fn lane_key(t: &crate::session::Track, param: &str) -> Option<String> {
    let same = |s: &str| s.eq_ignore_ascii_case(param.trim());
    let lane = lane_there(t, param).map(|i| t.auto.params[i].key.clone());
    lane.or_else(|| automatable(t).into_iter().find(|(k, l, ..)| same(k) || same(l)).map(|(k, ..)| k))
}

/// The envelope `param` of the track/Master/clip that `args` names. With keyframes `coming`, a track
/// parameter without an envelope yet gets one.
fn env_target<'a>(s: &'a mut crate::session::Session, args: &Value, param: &str, coming: Option<Coming>) -> Result<EnvRef<'a>, String> {
    let p = param.trim().to_ascii_lowercase();
    let er = |env, hs, scale, lo, hi, tmax, what: String| EnvRef { env, hs, scale, lo, hi, tmax, binary: false, what, key: None };
    if matches!(args.get("track"), Some(Value::String(m)) if m.eq_ignore_ascii_case("master")) {
        // a clip given with the Master: never the Master's envelope edited (REVIEW item 88)
        if args.get("clip").is_some_and(|v| !v.is_null()) {
            return Err("clips belong to tracks: give a track index with clip".into());
        }
        if p != "volume" {
            return Err("the Master's automation is its volume".into());
        }
        let m = &mut s.master;
        return Ok(er(&mut m.vol_env, &mut m.vol_h, 1.0, -96.0, crate::session::TRACK_DB_MAX, None, "Master volume".into()));
    }
    let i = index_arg(args, "track", "track must be a track index or \"master\"")?;
    let t = s.tracks.get_mut(i).ok_or_else(|| format!("there is no track {i}"))?;
    if let Some(ci) = args.get("clip").and_then(|v| v.as_u64()) {
        let c = t.clips.get_mut(ci as usize).ok_or_else(|| format!("track {i} has no clip {ci}"))?;
        let what = |n: &str| format!("clip {ci} of track {i}: {n}");
        let len = c.len;
        let k = &mut c.curves;
        return match p.as_str() {
            "volume" => Ok(er(&mut c.env, &mut k.env_h, 1.0, -96.0, 24.0, Some(len), what("volume"))),
            "pan" => Ok(er(&mut c.pan_env, &mut k.pan_h, 100.0, -1.0, 1.0, Some(len), what("pan"))),
            "fade_in" => Ok(er(&mut k.fin_pts, &mut k.fin_h, 1.0, 0.0, 1.0, Some(1.0), what("fade-in points"))),
            "fade_out" => Ok(er(&mut k.fout_pts, &mut k.fout_h, 1.0, 0.0, 1.0, Some(1.0), what("fade-out points"))),
            _ => Err("a clip's envelopes are volume, pan, fade_in and fade_out".into()),
        };
    }
    match p.as_str() {
        "volume" => Ok(er(&mut t.vol_env, &mut t.auto.vol_h, 1.0, -96.0, crate::session::TRACK_DB_MAX, None, format!("track {i}: volume"))),
        "pan" => Ok(er(&mut t.auto.pan_env, &mut t.auto.pan_h, 100.0, -1.0, 1.0, None, format!("track {i}: pan"))),
        _ => {
            let key = lane_key(t, param);
            let pi = match t.auto.params.iter().position(|a| Some(&a.key) == key.as_ref()) {
                Some(pi) => pi,
                None if coming.is_some() => key
                    .and_then(|k| t.lane_for(&k))
                    .ok_or_else(|| format!("track {i} has no parameter {param} to automate (see get_automation's automatable)"))?,
                None => return Err(format!("track {i} has no {param} envelope (see get_automation)")),
            };
            // an effect lane whose slot now holds another effect (or none): playback skips it, so
            // it is made afresh for what is there, or refused (REVIEW item 210)
            let now = t.setting(&t.auto.params[pi].key);
            let a = &mut t.auto.params[pi];
            match &now {
                // its effect is there with a setting of no usable range (#390 leaves such settings
                // out of `automatable`): said as that (ISSUES #597)
                Some((_, s)) if matches!(s.range, Reach::Own(lo, hi) if !lo.is_finite() || !hi.is_finite()) => {
                    return Err(format!("track {i}'s {} has no usable range to automate", s.label));
                }
                Some((fx, _)) if *fx != a.fx_name && a.key.starts_with("fx.") => {
                    if coming.is_none() {
                        return Err(format!("track {i}'s {} lane was for {}; that slot now holds {fx} (set_automation makes it afresh)", a.label, a.fx_name));
                    }
                    *a = crate::session::AutoParam { key: a.key.clone(), fx_name: fx.clone(), shown: a.shown, max: 1.0, ..Default::default() };
                }
                None if a.key.starts_with("fx.") => {
                    let there = crate::session::fx_place(&a.key).and_then(|(slot, _)| t.rack.get(slot)).is_some_and(|e| e.effect.name() == a.fx_name);
                    let what = if there { "a setting its effect no longer has" } else { "an effect that is no longer there" };
                    return Err(format!("track {i}'s {} lane automates {what}", a.label));
                }
                _ => {}
            }
            let look = t.lane_look(&t.auto.params[pi]);
            let (lo, hi) = match coming.filter(|c| !c.asked.is_empty()) {
                Some(c) => t.settle_lane(pi, c.asked, c.played, None),
                None => (look.min, look.max),
            };
            let a = &mut t.auto.params[pi];
            Ok(EnvRef {
                scale: 1.0,
                lo,
                hi,
                tmax: None,
                binary: a.binary(),
                what: format!("track {i}: {}", look.label),
                key: Some(a.key.clone()),
                env: &mut a.env,
                hs: &mut a.hs,
            })
        }
    }
}

/// The handles keyframe `i` of `env` gets from what the assistant asked.
fn handles_for(env: &[(f64, f32)], i: usize, k: &KeySpec, e: &EnvRef) -> crate::curves::Handles {
    use crate::curves::{Handles, Interp};
    let curve = if e.binary { Interp::Hold } else { k.curve.unwrap_or(Interp::Linear) };
    match curve {
        Interp::Linear => Handles::default(),
        Interp::Hold => Handles { hold: true, ..Handles::default() },
        Interp::Bezier | Interp::BezierBroken => {
            let broken = curve == Interp::BezierBroken;
            let mut h = crate::curves::auto_handles(env, i);
            // a handle reaches at most four times the envelope's range
            let reach = ((e.hi - e.lo).abs() * 4.0).max(1e-3);
            let to_stored = |dv: f32| (dv / e.scale).clamp(-reach, reach);
            if let Some((dt, dv)) = k.h_out {
                h.out_dt = dt.abs();
                h.out_dv = to_stored(dv);
                if !broken && k.h_in.is_none() {
                    // a smooth keyframe's handles stay in line
                    h.in_dt = -h.out_dt;
                    h.in_dv = -h.out_dv;
                }
            }
            if let Some((dt, dv)) = k.h_in {
                h.in_dt = -dt.abs();
                h.in_dv = to_stored(dv);
                if !broken && k.h_out.is_none() {
                    h.out_dt = -h.in_dt;
                    h.out_dv = -h.in_dv;
                }
            }
            h.on = true;
            h.hold = false;
            h.broken = broken;
            h
        }
    }
}

/// The keyframes and their handles, in time order, kept within the envelope's range.
fn build_env(mut specs: Vec<KeySpec>, e: &EnvRef) -> (Vec<(f64, f32)>, Vec<crate::curves::Handles>) {
    for k in specs.iter_mut() {
        // `fit`: a range that is not a number never panics here (ISSUES.md #390)
        k.v = crate::audio::fit(k.v / e.scale, e.lo, e.hi);
        if let Some(m) = e.tmax {
            k.t = k.t.min(m);
        }
    }
    specs.sort_by(|a, b| a.t.total_cmp(&b.t));
    // two keyframes at the same time: the later one in the list stays
    let mut kept: Vec<KeySpec> = vec![];
    for k in specs {
        match kept.last_mut() {
            Some(last) if (last.t - k.t).abs() < 1e-6 => *last = k,
            _ => kept.push(k),
        }
    }
    let env: Vec<(f64, f32)> = kept.iter().map(|k| (k.t, k.v)).collect();
    let hs = kept.iter().enumerate().map(|(i, k)| handles_for(&env, i, k, e)).collect();
    (env, hs)
}

/// Open the lane of an envelope an assistant just drew, so the person sees it (and make sure
/// the track plays its automation).
fn show_lane(s: &mut crate::session::Session, args: &Value, param: &str, key: Option<&str>, n: usize) {
    if n == 0 || args.get("clip").is_some_and(|v| !v.is_null()) {
        return;
    }
    if matches!(args.get("track"), Some(Value::String(_))) {
        s.master.show_vol_env = true;
        return;
    }
    let Some(t) = args.get("track").and_then(|v| v.as_u64()).and_then(|i| s.tracks.get_mut(i as usize)) else {
        return;
    };
    match param.trim().to_ascii_lowercase().as_str() {
        "volume" => {
            t.auto.show_vol = true;
            t.auto.param = 0;
        }
        "pan" => {
            t.auto.show_pan = true;
            t.auto.param = 1;
        }
        _ => {
            if let Some(k) = key {
                if let Some(a) = t.auto.params.iter_mut().find(|a| a.key == k) {
                    a.shown = true;
                }
                t.auto.param = 2;
                t.auto.sel = k.to_string();
            }
        }
    }
    t.show_vol_env = true;
    if t.io.automation == 0 {
        t.io.automation = 1;
    }
}

/// Every parameter of a track that can get an envelope: (param, label, effect name, min, max).
fn automatable(t: &crate::session::Track) -> Vec<(String, String, String, f32, f32)> {
    let mut v: Vec<(String, String, String, f32, f32)> =
        crate::session::TRACK_LANES.iter().map(|(key, label, lo, hi)| (key.to_string(), label.to_string(), String::new(), *lo, *hi)).collect();
    let eq = crate::dsp::Effect::ParametricEq { bands: t.eq.clone(), master_db: t.eq_master };
    for (path, label, _, lo, hi) in eq.auto_params() {
        v.push((format!("eq.{path}"), format!("Track EQ: {label}"), "Parametric Equalizer".into(), lo, hi));
    }
    for (slot, s) in t.rack.iter().enumerate() {
        let name = s.effect.name().to_string();
        // a setting without a usable range (a plug-in's NaN bounds) is not offered (#390)
        for (path, label, _, lo, hi) in s.effect.auto_params().into_iter().filter(|p| p.3.is_finite() && p.4.is_finite()) {
            v.push((format!("fx.{slot}.{path}"), format!("{name}: {label}"), name.clone(), lo, hi));
        }
    }
    v
}

// ---- the editing tools on a session, shared by the assistant's tools and scripts

/// Change a track: name, volume_db, pan (-100..100), mute, solo, group (by name). Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_set_track(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let i = index_arg(args, "track", "track must be a track index")?;
    let t = s.tracks.get_mut(i).ok_or_else(|| format!("there is no track {i}"))?;
    let mut changed = vec![];
    if let Some(n) = clean_name(args.get("name")) {
        t.name = n;
        changed.push("name");
    }
    if let Some(v) = number(args.get("volume_db")) {
        t.volume_db = (v as f32)
            .clamp(crate::session::TRACK_DB_MIN, crate::session::TRACK_DB_MAX);
        changed.push("volume");
    }
    if let Some(v) = number(args.get("pan")) {
        t.pan = (v as f32 / 100.0).clamp(-1.0, 1.0);
        changed.push("pan");
    }
    if let Some(v) = args.get("mute").and_then(|v| v.as_bool()) {
        t.mute = v;
        changed.push("mute");
    }
    if let Some(v) = args.get("solo").and_then(|v| v.as_bool()) {
        t.solo = v;
        changed.push("solo");
    }
    let group_req = args.get("group").and_then(|v| v.as_str()).map(|g| {
        crate::tgroups::short_name(g).trim().to_string()
    });
    if group_req.is_some() {
        changed.push("group");
    }
    if changed.is_empty() {
        return Err("nothing to change: give name, volume_db, pan, mute, solo or group".into());
    }
    let mut now = i;
    if let Some(name) = group_req {
        if name.is_empty() {
            now = s.set_track_group(i, None);
        } else if let Some(g) = s.track_groups.iter().find(|g| g.name == name).map(|g| g.id) {
            now = s.set_track_group(i, Some(g));
        } else {
            // a new group stands where its one track was
            let id = s.tracks[i].id;
            if let Some(g) = s.group_tracks(&[id])
                && let Some(gm) = s.track_group_mut(g)
            {
                gm.name = name;
            }
            now = s.tracks.iter().position(|t| t.id == id).unwrap_or(i);
        }
    }
    let mut msg = format!("track {i} {}", changed.join(", "));
    if now != i {
        msg.push_str(&format!("; it moved to its group's place: it is track {now} now, and the tracks between moved by one"));
    }
    Ok(msg.into())
}

/// Add a track (stereo unless `stereo` is false), named `name` if given. Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_add_track(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let stereo = args.get("stereo").and_then(|v| v.as_bool()).unwrap_or(true);
    if s.tracks.len() >= 256 {
        return Err("the session has 256 tracks already".into());
    }
    let i = s.add_track(stereo);
    if let Some(n) = clean_name(args.get("name")) {
        s.tracks[i].name = n;
    }
    Ok(json!({"track": i}))
}

/// Change a clip: name, gain_db, mute, fades, fade shapes, stretch_percent. Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_set_clip(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let (ti, ci) = clip_ref(args)?;
    let c = s.tracks.get_mut(ti).and_then(|t| t.clips.get_mut(ci)).ok_or_else(|| format!("track {ti} has no clip {ci}"))?;
    let mut changed = vec![];
    if let Some(n) = clean_name(args.get("name")) {
        c.name = n;
        changed.push("name");
    }
    if let Some(g) = number(args.get("gain_db")) {
        c.gain_db = (g as f32).clamp(-60.0, 24.0);
        changed.push("gain");
    }
    if let Some(m) = args.get("mute").and_then(|v| v.as_bool()) {
        c.muted = m;
        changed.push("mute");
    }
    // the stretch first: the fades asked for are fitted into the new length
    if let Some(p) = number(args.get("stretch_percent")) {
        // the same audio over a longer or shorter time, as the stretch handle does
        let source = c.len * c.speed;
        c.speed = (100.0 / p.clamp(10.0, 1000.0)).clamp(0.1, 10.0);
        c.len = source / c.speed;
        c.keep_fades_apart();
        changed.push("stretch");
    }
    // as the fade drags allow: together no longer than the clip; a fade asked for in
    // this call wins over the other fade's old length
    let (fin, fout) = (seconds(args.get("fade_in")), seconds(args.get("fade_out")));
    if fin.is_some() || fout.is_some() {
        let len = c.len.max(0.0);
        let mut a = fin.unwrap_or(c.fade_in).clamp(0.0, len);
        let mut b = fout.unwrap_or(c.fade_out).clamp(0.0, len);
        if a + b > len {
            match (fin.is_some(), fout.is_some()) {
                (true, false) => b = len - a,
                (false, true) => a = len - b,
                _ => (a, b) = crate::session::fit_fades(a, b, len),
            }
        }
        (c.fade_in, c.fade_out) = (a, b);
    }
    if fin.is_some() {
        c.auto_in = false;
        changed.push("fade-in");
    }
    if fout.is_some() {
        c.auto_out = false;
        changed.push("fade-out");
    }
    if let Some(v) = number(args.get("fade_in_shape")) {
        c.curves.fin_shape = (v as f32).clamp(-1.0, 1.0);
        changed.push("fade-in shape");
    }
    if let Some(v) = number(args.get("fade_out_shape")) {
        c.curves.fout_shape = (v as f32).clamp(-1.0, 1.0);
        changed.push("fade-out shape");
    }
    if changed.is_empty() {
        return Err("nothing to change: give name, gain_db, mute, fade_in, fade_out, fade_in_shape, fade_out_shape or stretch_percent".into());
    }
    let msg = format!("clip {ci} of track {ti}: {}", changed.join(", "));
    Ok(msg.into())
}

/// Move a clip to `start` (and `to_track`); a grouped clip moves with its group. Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_move_clip(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let (ti, ci) = clip_ref(args)?;
    let start = seconds(args.get("start")).ok_or("start must be seconds, 0 or more")?;
    let to = args.get("to_track").and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(ti);
    if to >= s.tracks.len() {
        return Err(format!("there is no track {to}"));
    }
    let t = s.tracks.get_mut(ti).ok_or_else(|| format!("there is no track {ti}"))?;
    if ci >= t.clips.len() {
        return Err(format!("track {ti} has no clip {ci}"));
    }
    // a grouped clip moves with its group, each clip on its own track, as a drag
    // moves them (ISSUES #396: one clip left its group behind)
    let (cid, from) = (t.clips[ci].id, t.clips[ci].start);
    let members = s.groups.get(&cid).map(|g| s.groups.iter().filter(|(_, v)| *v == g).map(|(k, _)| *k).collect::<Vec<u64>>()).unwrap_or_default();
    if members.len() > 1 {
        if to != ti {
            return Err(format!("clip {ci} of track {ti} is grouped with {} other clip(s): it moves with its group on its own tracks (leave to_track out), or ask the person to ungroup it", members.len() - 1));
        }
        let earliest = s.tracks.iter().flat_map(|t| t.clips.iter()).filter(|c| members.contains(&c.id)).map(|c| c.start).fold(f64::INFINITY, f64::min);
        let delta = (start - from).max(-earliest);
        for c in s.tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).filter(|c| members.contains(&c.id)) {
            c.start += delta;
        }
        return Ok(json!({"track": ti, "clip": ci, "group": members.len()}));
    }
    let mut c = t.clips.remove(ci);
    // the person's selected clip moved: its track is selected with it, as a drag does
    if s.selected_clip == Some(c.id) {
        s.selected_track = to;
    }
    c.start = start;
    s.tracks[to].clips.push(c);
    let at = s.tracks[to].clips.len() - 1;
    Ok(json!({"track": to, "clip": at}))
}

/// Remove a clip (never one clip of a clip group alone). Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_remove_clip(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let (ti, ci) = clip_ref(args)?;
    let t = s.tracks.get_mut(ti).ok_or_else(|| format!("there is no track {ti}"))?;
    if ci >= t.clips.len() {
        return Err(format!("track {ti} has no clip {ci}"));
    }
    // one clip of a group is not taken out alone (ISSUES #396)
    let cid = t.clips[ci].id;
    let grouped = s.groups.get(&cid).is_some_and(|g| s.groups.values().filter(|v| *v == g).count() > 1);
    if grouped {
        return Err(format!("clip {ci} of track {ti} is in a clip group: ask the person to ungroup it (or to remove the group) first"));
    }
    let t = s.tracks.get_mut(ti).ok_or_else(|| format!("there is no track {ti}"))?;
    let c = t.clips.remove(ci);
    if s.selected_clip == Some(c.id) {
        s.selected_clip = None;
    }
    Ok(format!("removed clip {ci} ({}) from track {ti}", c.name).into())
}

/// Add the effect named `effect` to a track's rack (or the master's). Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_add_effect(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let want = args.get("effect").and_then(|v| v.as_str()).ok_or("effect must be a name from list_effects")?;
    let effect = effect_named(want).ok_or_else(|| format!("no effect is called {want} (see list_effects)"))?;
    let rack = match args.get("track") {
        Some(Value::String(m)) if m.eq_ignore_ascii_case("master") => &mut s.master.rack,
        Some(v) => {
            let i = v.as_u64().ok_or("track must be a track index or \"master\"")? as usize;
            &mut s.tracks.get_mut(i).ok_or_else(|| format!("there is no track {i}"))?.rack
        }
        None => return Err("track is needed".into()),
    };
    if rack.len() >= crate::rack::MAX_SLOTS {
        return Err(format!("that rack is full ({} effects)", crate::rack::MAX_SLOTS));
    }
    let label = effect.name().to_string();
    rack.push(crate::dsp::EffectSlot::new(effect));
    Ok(format!("added {label}").into())
}

/// Replace an envelope's keyframes (volume, pan, or a parameter lane). Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_set_automation(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let param = args
        .get("param")
        .and_then(|v| v.as_str())
        .ok_or("param must be \"volume\", \"pan\" or a param from get_automation")?
        .trim()
        .to_string();
    let raw = args.get("keyframes").and_then(|v| v.as_array()).ok_or("keyframes must be a list of [seconds, value] or keyframe objects")?;
    if raw.len() > 2000 {
        return Err("at most 2000 keyframes".into());
    }
    let default_curve = match args.get("curve") {
        Some(v) => Some(curve_named(v)?),
        None => None,
    };
    let specs = raw.iter().map(|k| key_spec(k, default_curve)).collect::<Result<Vec<_>, String>>()?;
    let (n, curved, what, key) = {
        // every keyframe there goes: without them the lane is one of what its setting is now, in
        // name, unit and range (ISSUES #974, #987, #998)
        let e = env_target(s, args, &param, Some(Coming::default()))?;
        // (cut as it was played: a damaged file may hold any value; ISSUES #1003)
        let played: Vec<f32> = std::mem::take(e.env).iter().map(|k| crate::audio::fit(k.1, e.lo, e.hi)).collect();
        e.hs.clear();
        let param = e.key.unwrap_or(param.clone());
        let asked: Vec<f32> = specs.iter().map(|k| k.v).collect();
        let e = env_target(s, args, &param, Some(Coming { asked: &asked, played: &played }))?;
        let (env, hs) = build_env(specs, &e);
        let n = env.len();
        let curved = hs.iter().filter(|h| h.on || h.hold).count();
        *e.env = env;
        *e.hs = hs;
        (n, curved, e.what, e.key)
    };
    show_lane(s, args, &param, key.as_deref(), n);
    // (no touch here: `session_push` marks the session changed when something did;
    // the same keyframes again left it marked modified, ISSUES #501)
    let msg = format!("{what}: {n} keyframes{}", if curved > 0 { format!(", {curved} curved or held") } else { String::new() });
    Ok(msg.into())
}

/// Add one keyframe ([seconds, value], a straight line) to an envelope; the others keep their
/// values, curves and holds. One already at that time takes the new value. For scripts.
pub(crate) fn op_add_keyframe(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let param = args.get("param").and_then(|v| v.as_str()).ok_or("param must be \"volume\" or \"pan\"")?;
    let k = key_spec(args.get("keyframe").unwrap_or(&Value::Null), None)?;
    // (the first one on a lane comes to a range that holds it; the range grows round any other)
    let first = env_target(s, args, param, Some(Coming::default()))?.env.is_empty();
    let asked = [k.v];
    let (mut at, mut n, key) = {
        let e = env_target(s, args, param, Some(Coming { asked: if first { &asked } else { &[] }, played: &[] }))?;
        let v = if e.key.is_some() { k.v } else { crate::audio::fit(k.v / e.scale, e.lo, e.hi) };
        let at = match e.env.iter().position(|p| (p.0 - k.t).abs() < 1e-6) {
            Some(i) => {
                e.env[i].1 = v;
                i
            }
            None => crate::curves::insert_key(e.env, e.hs, k.t, v),
        };
        (at, e.env.len(), e.key)
    };
    if let Some(key) = &key
        && let Some(t) = args["track"].as_u64().and_then(|i| s.tracks.get_mut(i as usize))
        && let Some(i) = t.auto.params.iter().position(|p| p.key == *key)
    {
        t.settle_lane(i, &asked, &[], Some(&mut at));
        n = t.auto.params[i].env.len();
    }
    show_lane(s, args, param, key.as_deref(), n);
    Ok(json!(n))
}

/// Delete track `track` (busses pointing at it go back to the Master). Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_remove_track(s: &mut crate::session::Session, args: &Value) -> Result<Value, String> {
    let i = index_arg(args, "track", "track must be a track index")?;
    if i >= s.tracks.len() {
        return Err(format!("there is no track {i}"));
    }
    // the person's selected track stays the same track (REVIEW item 84)
    let t = s.delete_track(i).ok_or_else(|| format!("there is no track {i}"))?;
    Ok(format!("deleted track {i} ({}); the tracks after it moved up one", t.name).into())
}

/// Change a track's output and send (`hardware`: the outputs the person has). Shared by the assistant's tool and scripts (`src/script.rs`).
pub(crate) fn op_set_routing(s: &mut crate::session::Session, args: &Value, hardware: &[String]) -> Result<Value, String> {
    let i = index_arg(args, "track", "track must be a track index")?;
    let is_bus = s.tracks.get(i).ok_or_else(|| format!("there is no track {i}"))?.bus;
    let send_args = ["send_to", "send_on", "send_db", "send_pre_fader"];
    if is_bus && send_args.iter().any(|k| args.get(*k).is_some()) {
        return Err("a bus has no send".into());
    }
    // every argument is checked before anything changes: an error never leaves half
    // a routing behind (REVIEW item 82)
    let out = match args.get("output") {
        Some(v) => {
            let out = route_named(s, v, hardware, true)?;
            if is_bus {
                // a bus may feed another bus, never one that leads back to it
                if let Some(target) = crate::session::bus_ref(&out).and_then(|id| s.tracks.iter().position(|b| b.id == id))
                    && (target == i || s.bus_path(target).contains(&i)) {
                        return Err("that would route the bus back into itself".into());
                    }
            }
            Some(out)
        }
        None => None,
    };
    let to = match args.get("send_to") {
        Some(v) => Some(route_named(s, v, &[], false)?),
        None => None,
    };
    if args.get("send_on").and_then(|v| v.as_bool()) == Some(true)
        && to.as_deref().unwrap_or(s.tracks[i].send.target.as_str()) == "None"
    {
        return Err("the send has no bus yet: give send_to".into());
    }
    let mut changed = vec![];
    if let Some(out) = out {
        s.tracks[i].io.output = out;
        changed.push(format!("output {}", s.route_label(&s.tracks[i].io.output)));
    }
    if let Some(to) = to {
        let t = &mut s.tracks[i];
        // choosing a bus switches the send on, as in the send menu
        t.send.on = to != "None";
        t.send.target = to;
        changed.push(format!("send to {}", s.route_label(&s.tracks[i].send.target)));
    }
    let t = &mut s.tracks[i];
    if let Some(on) = args.get("send_on").and_then(|v| v.as_bool()) {
        t.send.on = on;
        changed.push(format!("send {}", if on { "on" } else { "off" }));
    }
    if let Some(d) = number(args.get("send_db")) {
        t.send.level_db = (d as f32).clamp(-96.0, 15.0);
        changed.push(format!("send level {:.1} dB", t.send.level_db));
    }
    if let Some(pre) = args.get("send_pre_fader").and_then(|v| v.as_bool()) {
        t.send.pre_fader = pre;
        changed.push(if pre { "send pre-fader".into() } else { "send post-fader".into() });
    }
    if changed.is_empty() {
        return Err("nothing to change: give output, send_to, send_on, send_db or send_pre_fader".into());
    }
    s.touch();
    let msg = format!("track {i}: {}", changed.join(", "));
    Ok(msg.into())
}

/// Add a session marker at `seconds` (named `name`, or `default_name(its number)`); the time
/// stored. Shared by the assistant's tool and scripts.
pub(crate) fn op_add_marker(s: &mut crate::session::Session, args: &Value, default_name: &dyn Fn(usize) -> String) -> Result<f64, String> {
    let t = seconds(args.get("seconds")).ok_or("seconds must be 0 or more")?;
    let name = clean_name(args.get("name")).unwrap_or_else(|| default_name(s.markers.len() + 1));
    s.markers.push(crate::session::Marker { name, time: t, duration: 0.0 });
    s.markers.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(t)
}

/// Change one effect slot: `param` with `value` (within its range), `enabled`, `mix`; what
/// changed, in words. Shared by the assistant's tool and scripts.
pub(crate) fn op_set_effect_slot(e: &mut crate::dsp::EffectSlot, args: &Value) -> Result<String, String> {
    let mut changed = vec![];
    if let Some(want) = args.get("param").and_then(|v| v.as_str()) {
        let v = number(args.get("value")).ok_or("value must be a number")?;
        let k = find_knob(&e.effect, want).ok_or_else(|| {
            let names: Vec<String> = knobs(&e.effect).into_iter().map(|k| k.path).collect();
            format!("{} has no knob {want}; its knobs: {}", e.effect.name(), names.join(", "))
        })?;
        // `fit`: a plug-in's NaN or reversed range made `clamp` panic (REVIEW 214)
        if !(k.min.is_finite() && k.max.is_finite()) {
            return Err(format!("{} reports no usable range for {}", e.effect.name(), k.path));
        }
        let v = crate::audio::fit(v as f32, k.min.min(k.max), k.max.max(k.min));
        if !e.effect.set_auto_param(&k.path, v) {
            return Err(format!("{} could not take {} = {v}", e.effect.name(), k.path));
        }
        // what was stored, after the effect's own safe limits (REVIEW item 201)
        let stored = e.effect.auto_params().into_iter().find(|p| p.0 == k.path).map(|p| p.2).unwrap_or(v);
        changed.push(format!("{} {stored}", k.name));
    } else if args.get("value").is_some() {
        return Err("give `param` with `value` (see get_effects)".into());
    }
    if let Some(on) = args.get("enabled").and_then(|v| v.as_bool()) {
        e.enabled = on;
        changed.push(if on { "on".into() } else { "off".into() });
    }
    if let Some(m) = number(args.get("mix")) {
        e.mix = (m as f32).clamp(0.0, 1.0);
        changed.push(format!("mix {:.2}", e.mix));
    }
    if changed.is_empty() {
        return Err("nothing to change: give param and value, enabled or mix".into());
    }
    Ok(changed.join(", "))
}

/// The (track, clip) indices of a clip tool's arguments.
fn clip_ref(args: &Value) -> Result<(usize, usize), String> {
    let t = index_arg(args, "track", "track must be a track index")?;
    let c = index_arg(args, "clip", "clip must be a clip index from list_tracks")?;
    Ok((t, c))
}

/// The effects add_effect knows: AudioCraft's own (by name), then the built-in plug-ins (by
/// name and id; a plug-in that shares a name with one of AudioCraft's is reached by its id).
fn effect_names() -> Vec<Value> {
    // an effect with an Extra, and the Extra, say how the two differ (1.6.0)
    let mut v: Vec<Value> = crate::dsp::Effect::all_defaults()
        .iter()
        .map(|e| match crate::fxextra::menu_note(e.name()) {
            Some(note) => json!({"name": e.name(), "note": note}),
            None => json!({"name": e.name()}),
        })
        .collect();
    for e in crate::plugins::builtin_list() {
        v.push(json!({"name": e.name, "id": e.id}));
    }
    v
}

/// The names add_effect knows (AudioCraft's own effects, then the built-in plug-ins).
pub(crate) fn effect_list() -> Vec<String> {
    effect_names().into_iter().filter_map(|v| v["name"].as_str().map(str::to_string)).collect()
}

/// The setting names (`param` of set_effect) effect `e` has.
pub(crate) fn knob_paths(e: &crate::dsp::Effect) -> Vec<String> {
    knobs(e).into_iter().map(|k| k.path).collect()
}

/// The effect called `name` (any letter case), or the built-in plug-in of that id, with its
/// default settings.
pub(crate) fn effect_named(name: &str) -> Option<crate::dsp::Effect> {
    // a Classic by what 1.6.0 called it ("Reverb Extra"): a script or an assistant may still say it
    if let Some(now) = crate::fxextra::current_name(name) {
        return effect_named(&now);
    }
    let n = name.trim();
    if let Some(e) = crate::plugins::builtin_list().into_iter().find(|e| e.id == n) {
        return Some(crate::plugins::effect_for(&e));
    }
    crate::dsp::Effect::all_defaults()
        .into_iter()
        .find(|e| e.name().eq_ignore_ascii_case(n))
        .or_else(|| {
            crate::plugins::builtin_list()
                .into_iter()
                .find(|e| e.name.eq_ignore_ascii_case(n))
                .map(|e| crate::plugins::effect_for(&e))
        })
}

/// A tools/call answer: text, data (as structured content plus the same JSON as text, for
/// assistants that only read text), or an error the assistant can read.
pub(crate) fn tool_answer(m: &Value, r: Result<Value, String>) -> Value {
    let id = m.get("id").cloned().unwrap_or(Value::Null);
    let result = match r {
        Ok(Value::String(t)) => json!({"content": [{"type": "text", "text": t}], "isError": false}),
        Ok(v) => json!({
            "content": [{"type": "text", "text": v.to_string()}],
            "structuredContent": v,
            "isError": false
        }),
        Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
    };
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// Answer a waiting message (one request or a batch) with the same refusal for each request.
pub(crate) fn refuse(msg: &Value, why: &str) -> Option<Value> {
    match msg.as_array() {
        Some(batch) => {
            let out: Vec<Value> = batch
                .iter()
                .filter(|m| m.get("id").is_some() && m.get("method").is_some())
                .map(|m| tool_answer(m, Err(why.to_string())))
                .collect();
            (!out.is_empty()).then_some(Value::Array(out))
        }
        // a notification gets no answer, never one with a null id (REVIEW item 91)
        None if msg.get("id").is_none_or(|id| id.is_null()) => None,
        None => Some(tool_answer(msg, Err(why.to_string()))),
    }
}

/// The argument names tool `name` declares (its input schema's properties).
fn tool_args(name: &str) -> Option<Vec<String>> {
    let tools = tool_list();
    let t = tools.as_array()?.iter().find(|t| t["name"] == name)?;
    Some(t["inputSchema"]["properties"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default())
}

/// Text from an assistant or a file (a name) as one line of the Allow window or the log: what is
/// invisible or turns the reading direction is made visible (ISSUES #897, #937).
fn one_line(text: &str) -> String {
    crate::script_panel::sanitize(text).replace('\n', "\\n")
}

/// Whether `m` is a call of a tool `which` picks (by name and arguments).
fn calls_tool(m: &Value, which: impl Fn(&str, &Value) -> bool) -> bool {
    m.get("method").and_then(|v| v.as_str()) == Some("tools/call") && tool_call(m).is_some_and(|(n, a)| which(&n, &call_args(a).unwrap_or_default()))
}

/// Why `msg` is a batch that can't run: the person is shown all of it before its first call, and that
/// may decide what a later one does.
fn batch_refused(msg: &Value) -> Option<&'static str> {
    let command = |n: &str, a: &Value, ids: &[&str]| n == "run_command" && a["id"].as_str().is_some_and(|id| ids.contains(&id));
    let batch = msg.as_array()?;
    // a script runs over many frames, and an earlier call may write another text into the Script window
    // than the one the person was shown (ISSUES #936)
    if batch.iter().any(|m| calls_tool(m, |n, a| n == "run_script" || command(n, a, &["script.run", "script.trial"]))) {
        return Some("a script runs on its own: send run_script (or script.run) alone, not in a batch");
    }
    // which command is the last one, and which file plays, an earlier call changes (ISSUES #1018)
    let acts = batch.iter().position(|m| calls_tool(m, |n, a| call_level(n, a) != Some(0)))?;
    batch[acts + 1..]
        .iter()
        .any(|m| calls_tool(m, |n, a| command(n, a, &[REPEAT_LAST, "files.play"])))
        .then_some("edit.repeat_last and files.play depend on the calls before them: send them alone, or first in a batch")
}

/// A short readable description of a tool call for the Allow window. Text from the assistant shows
/// as it will run: what is invisible is made visible first (ISSUES #897).
fn describe_call(name: &str, args: &Value) -> String {
    let text_arg = |k: &str| args.get(k).and_then(|v| v.as_str()).map(crate::script_panel::sanitize);
    match name {
        // the script's name and its whole code: the person reads it before allowing it
        "write_script" => {
            let text = text_arg("text").unwrap_or_default();
            let lines = match (args.get("start_line").and_then(|v| v.as_u64()), args.get("end_line").and_then(|v| v.as_u64())) {
                (Some(a), Some(b)) => format!(" lines {a}-{b}"),
                _ => String::new(),
            };
            format!("write into the Script window{lines} ({} lines):\n{text}", text.lines().count())
        }
        "run_script" => {
            let run = if args.get("trial").and_then(|v| v.as_bool()) == Some(true) { "trial-run (nothing applied)" } else { "run" };
            match text_arg("code") {
                Some(code) => {
                    let name = args.get("name").and_then(|v| v.as_str()).and_then(crate::script::script_name).unwrap_or_else(|| "Script".into());
                    format!("{run} the script \"{name}\" ({} lines):\n{code}", code.lines().count())
                }
                None => format!("{run} the script in the Script window"),
            }
        }
        "run_command" => {
            let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("?");
            match crate::commands::find(id) {
                Some(c) => format!("run \"{}\" ({id})", c.title),
                None => format!("run {}", one_line(id)),
            }
        }
        // every argument, each in full: cut at 80 characters, a long first one hid the others
        // (a harmless rename hid a 10x stretch; ISSUES.md #388)
        _ => {
            let parts: Vec<String> = args
                .as_object()
                .map(|o| o.iter().map(|(k, v)| format!("{} = {}", one_line(k), shown_value(v))).collect())
                .unwrap_or_default();
            if parts.is_empty() { name.to_string() } else { format!("{name}: {}", parts.join(", ")) }
        }
    }
}

/// `describe_call` for the log and the status bar: a script's code, below its first line, is left
/// out.
fn describe_briefly(name: &str, args: &Value) -> String {
    describe_call(name, args).lines().next().unwrap_or("").trim_end_matches(':').to_string()
}

/// An argument's value for the Allow window, on one line: a very long text shows its start and its
/// length (only that value is shortened, never another argument).
fn shown_value(v: &Value) -> String {
    let t = match v {
        Value::String(s) => format!("\"{}\"", one_line(s)),
        // (a list's or an object's own texts and keys too; ISSUES #938)
        _ => one_line(&v.to_string()),
    };
    let n = t.chars().count();
    if n > 300 {
        format!("{}... ({n} characters)", t.chars().take(300).collect::<String>())
    } else {
        t
    }
}

/// hh:mm:ss UTC now (for the activity log): the console's clock.
fn utc_clock_now() -> String {
    format!("{} UTC", crate::console::clock(crate::console::now_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// REVIEW item 85: the Allow window says "cannot be undone" for what has no undo step (a
    /// file command such as saving, the open file's effects, a marker on the open file), and
    /// "can be undone" for session edits and the session's markers.
    #[test]
    fn item85_the_allow_window_knows_what_cannot_be_undone() {
        let call = |name: &str, args: Value| json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}});
        let mut h = crate::tests_app::Harness::new(false, true);
        assert_eq!(h.app.mode, crate::app::Mode::Multitrack);
        assert!(h.app.mcp_undoable(&call("set_track", json!({"track": 0, "volume_db": -3.0}))));
        assert!(h.app.mcp_undoable(&call("add_marker", json!({"time": 1.0}))), "a session marker has an undo step");
        assert!(!h.app.mcp_undoable(&call("run_command", json!({"id": "file.save"}))), "saving");
        // ISSUES #393: commands with no undo step are not promised Ctrl+Z
        for id in ["transport.record", "transport.record_ready", "window.workspace_save", "window.workspace_reset", "view.theme_toggle", "view.spectral_log"] {
            assert!(!h.app.mcp_undoable(&call("run_command", json!({"id": id}))), "{id}");
        }
        // ISSUES #392, #495: commands that change the session are asked
        assert_eq!(command_level("view.toggle_metronome"), Some(2));
        assert_eq!(command_level("view.volume_automation"), Some(2));
        assert!(!h.app.mcp_undoable(&call("add_effect", json!({"track": "file", "effect": "Gain"}))), "the open file's rack");
        let batch = json!([call("set_track", json!({"track": 0})), call("run_command", json!({"id": "file.save"}))]);
        assert!(!h.app.mcp_undoable(&batch), "one change without undo in a batch");
        h.app.mode = crate::app::Mode::Waveform;
        assert!(!h.app.mcp_undoable(&call("add_marker", json!({"time": 1.0}))), "a marker on the open file");
    }

    #[test]
    fn commands_that_need_the_person_are_never_available() {
        assert_eq!(command_level("file.exit"), None);
        assert_eq!(command_level("file.open"), None);
        assert_eq!(command_level("file.save"), Some(3));
        assert_eq!(command_level("no.such.command"), None);
        // every command that opens a dialog ("...") is out
        for c in crate::commands::all() {
            if c.title.trim_end().ends_with("...") {
                assert_eq!(command_level(c.id), None, "{}", c.id);
            }
        }
        // there are commands at each of navigate and edit
        assert!(crate::commands::all().any(|c| command_level(c.id) == Some(1)));
        assert!(crate::commands::all().any(|c| command_level(c.id) == Some(2)));
    }

    #[test]
    fn only_this_computer_names_pass() {
        assert!(local_name("127.0.0.1:4000", 4000, false));
        assert!(local_name("localhost:4000", 4000, false));
        assert!(!local_name("evil.example:4000", 4000, false));
        assert!(!local_name("127.0.0.1:4001", 4000, false));
        assert!(local_name("http://localhost:4000", 4000, true));
        assert!(!local_name("https://evil.example", 4000, true));
        // ISSUES #500, #397: a bare local origin is port 80, not this server; "null" is foreign
        assert!(!local_name("http://localhost", 4000, true));
        assert!(!local_name("http://127.0.0.1", 4000, true));
        assert!(local_name("http://localhost", 80, true));
        assert!(!local_name("null", 4000, true));
        assert!(local_name("localhost", 4000, false), "a Host header without its port still names this computer");
        assert!(same_secret("abc", "abc"));
        assert!(!same_secret("abc", "abd"));
        assert!(!same_secret("abc", "abcd"));
        let a = new_token();
        assert_eq!(a.len(), 64);
        assert_ne!(a, new_token());
    }

    #[test]
    fn sessions_are_kept_found_and_ended() {
        let s: Sessions = Arc::default();
        add_session(&s, "abc".into(), "2025-11-25");
        assert_eq!(session_version(&s, "abc").as_deref(), Some("2025-11-25"));
        assert_eq!(session_version(&s, "abd"), None);
        assert!(end_session(&s, "abc"));
        assert!(!end_session(&s, "abc"));
        for i in 0..MAX_SESSIONS + 5 {
            add_session(&s, format!("s{i}"), "2025-06-18");
        }
        assert_eq!(s.lock().unwrap().len(), MAX_SESSIONS, "the oldest are forgotten");
        assert_eq!(session_version(&s, "s0"), None);
        // every tool is offered, and every offered tool has a permission level
        let tools = tool_list();
        for t in tools.as_array().unwrap() {
            let n = t["name"].as_str().unwrap();
            assert!(TOOL_NAMES.contains(&n), "{n}");
            assert!(t["title"].is_string() && t["annotations"].is_object(), "{n}");
        }
        assert_eq!(tools.as_array().unwrap().len(), TOOL_NAMES.len());
    }
}
