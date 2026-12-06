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

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

/// How long a new start waits to reach the running AudioCraft before starting on its own.
const WAIT: Duration = Duration::from_millis(1500);

/// How long the running AudioCraft waits for a request line. A new start waits for the answer
/// longer than this (`ANSWER`), so a request is never taken by both: once sent, the running
/// AudioCraft has answered (or given up on it) before the new start would open a window.
const READ: Duration = Duration::from_secs(2);
const ANSWER: Duration = Duration::from_secs(6);

/// The most paths one hand-over takes.
const MAX_PATHS: usize = 256;

fn info_path() -> Option<PathBuf> {
    Some(crate::prefs::path()?.parent()?.join("instance.json"))
}

/// One hand-over request, as a line of JSON: `{"token": "...", "open": ["path", ...]}`.
pub fn request_line(token: &str, files: &[PathBuf]) -> String {
    let open: Vec<String> = files.iter().map(|p| p.to_string_lossy().to_string()).collect();
    format!("{}\n", serde_json::json!({ "token": token, "open": open }))
}

/// The paths of a request line, if its token is the right one.
pub fn parse_request(line: &str, token: &str) -> Option<Vec<PathBuf>> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    let given = v.get("token")?.as_str()?;
    if !crate::mcp::same_secret(given, token) {
        return None;
    }
    Some(
        v.get("open")?
            .as_array()?
            .iter()
            .filter_map(|p| p.as_str())
            .filter(|p| !p.is_empty())
            .take(MAX_PATHS)
            .map(PathBuf::from)
            .collect(),
    )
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
    let (Some(port), Some(token)) = (v.get("port").and_then(|p| p.as_u64()), v.get("token").and_then(|t| t.as_str())) else {
        return false;
    };
    let Ok(port) = u16::try_from(port) else { return false };
    // absolute paths: the running AudioCraft has its own working folder
    let abs: Vec<PathBuf> = files
        .iter()
        .map(|p| std::path::absolute(p).unwrap_or_else(|_| p.clone()))
        .collect();
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, WAIT) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(ANSWER));
    let _ = s.set_write_timeout(Some(WAIT));
    // let the running AudioCraft come to the front (Windows only lets the program the person
    // just started hand that on)
    #[cfg(windows)]
    if let Some(pid) = v.get("pid").and_then(|p| p.as_u64()).and_then(|p| u32::try_from(p).ok()) {
        // SAFETY: a plain call with a process id; it fails harmlessly for a wrong one
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid) };
    }
    if s.write_all(request_line(token, &abs).as_bytes()).is_err() {
        return false;
    }
    let mut answer = String::new();
    let _ = BufReader::new(s).read_line(&mut answer);
    answer.trim() == "ok"
}

/// The running AudioCraft's side: listen, write `instance.json`, and pass every path handed
/// over to `tx` (then wake the window). Returns None when it cannot listen (it then simply
/// runs on its own, as before).
pub fn listen(ctx: egui::Context) -> Option<Receiver<Vec<PathBuf>>> {
    if cfg!(test) {
        return None;
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let token = crate::mcp::new_token();
    let path = info_path()?;
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let info = serde_json::json!({ "port": port, "token": token, "pid": std::process::id(), "version": env!("CARGO_PKG_VERSION") });
    crate::audio::write_private(&path, info.to_string().as_bytes()).ok()?;
    let (tx, rx): (Sender<Vec<PathBuf>>, Receiver<Vec<PathBuf>>) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new().name("open-files".into()).spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut s) = conn else { continue };
            let _ = s.set_read_timeout(Some(READ));
            let mut line = String::new();
            {
                let mut r = BufReader::new(&s).take(256 * 1024);
                let _ = r.read_line(&mut line);
            }
            match parse_request(&line, &token) {
                Some(paths) => {
                    let _ = s.write_all(b"ok\n");
                    if tx.send(paths).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
                None => {
                    let _ = s.write_all(b"no\n");
                }
            }
        }
    });
    Some(rx)
}

/// Forget `instance.json` when this AudioCraft closes (only if it is still ours).
pub fn forget() {
    let Some(p) = info_path() else { return };
    let ours = std::fs::read_to_string(&p)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("pid").and_then(|x| x.as_u64()))
        == Some(std::process::id() as u64);
    if ours {
        let _ = std::fs::write(&p, b"{}");
    }
}

use std::io::Read as _;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_over_needs_the_token_and_brings_its_paths() {
        let files = vec![PathBuf::from(r"C:\music\take one.sesx"), PathBuf::from("/home/a/b.wav")];
        let line = request_line("secret-123", &files);
        assert_eq!(parse_request(&line, "secret-123"), Some(files));
        assert_eq!(parse_request(&line, "another"), None, "a wrong token is refused");
        assert_eq!(parse_request("not json", "secret-123"), None);
        assert_eq!(parse_request("{\"token\":\"secret-123\"}", "secret-123"), None);
    }

    /// The listener and the hand-over talk over this computer only.
    #[test]
    fn a_listener_takes_a_hand_over() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&s).read_line(&mut line).unwrap();
            let got = parse_request(&line, "tok");
            s.write_all(b"ok\n").unwrap();
            got
        });
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(request_line("tok", &[PathBuf::from("x.sesx")]).as_bytes()).unwrap();
        let mut answer = String::new();
        BufReader::new(s).read_line(&mut answer).unwrap();
        assert_eq!(answer.trim(), "ok");
        assert_eq!(t.join().unwrap(), Some(vec![PathBuf::from("x.sesx")]));
    }
}
