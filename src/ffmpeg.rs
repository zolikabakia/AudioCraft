//! Finding, choosing and installing the free FFmpeg decoder AudioCraft uses for video.
//!
//! The bundled executable lives in `vendor/ffmpeg/bin` (both in the source folder and beside
//! the built program). It is a separate LGPL-licensed program that AudioCraft starts as a
//! subprocess. Edit > Preferences > Video lists every decoder found, lets the person pick which
//! one is used, and can download other free builds into AudioCraft's own decoders folder.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// Diagnostic switch used by tests: ignore the bundled copy and search only PATH/folders.
pub const DISABLE_ENV: &str = "AUDIOCRAFT_NO_BUNDLED_FFMPEG";

/// The decoder the person picked in Preferences (empty = automatic).
static SELECTED: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Remember the decoder chosen in Preferences so every caller (import, export) uses it.
/// Only a full path: a bare name or a relative one was checked against the working folder but
/// run from PATH or the program's folders (REVIEW item 197).
pub fn set_selected(path: Option<PathBuf>) {
    if let Ok(mut s) = SELECTED.lock() {
        *s = path.filter(|p| p.is_absolute() && p.is_file());
    }
}

pub fn selected() -> Option<PathBuf> {
    SELECTED
        .lock()
        .ok()
        .and_then(|s| s.clone())
        .filter(|p| p.is_absolute() && p.is_file() && looks_runnable(p))
}

/// For tests: the bytes of a file that looks like a Windows program to `looks_runnable` (an
/// "MZ" header pointing at a "PE" signature) but is never started by them.
#[cfg(test)]
pub(crate) fn stand_in_program() -> Vec<u8> {
    let mut v = vec![0u8; 68];
    v[..2].copy_from_slice(b"MZ");
    v[60..64].copy_from_slice(&64u32.to_le_bytes());
    v[64..68].copy_from_slice(b"PE\0\0");
    v
}

/// Whether Windows can start `p` without asking the person: a `.exe` must be a Windows program
/// (an "MZ" file with a "PE" header). Asked to start anything else (a stub, a broken or cut-off
/// download, a text file named `ffmpeg.exe`), Windows shows "Unsupported 16-Bit Application"
/// and waits for a click, holding whatever started it. Other names (`.cmd` wrappers) and other
/// systems: yes.
pub fn looks_runnable(p: &Path) -> bool {
    let exe = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    if !cfg!(windows) || !exe {
        return true;
    }
    use std::io::{Read as _, Seek as _, SeekFrom};
    let Ok(mut f) = std::fs::File::open(p) else {
        return false;
    };
    let mut head = [0u8; 64];
    if f.read_exact(&mut head).is_err() || &head[..2] != b"MZ" {
        return false;
    }
    let at = u32::from_le_bytes([head[60], head[61], head[62], head[63]]) as u64;
    let mut sig = [0u8; 4];
    f.seek(SeekFrom::Start(at)).is_ok() && f.read_exact(&mut sig).is_ok() && &sig == b"PE\0\0"
}

/// A command for a helper program that never opens a console window (AudioCraft is a windowed
/// app, so without this every FFmpeg call flashed a terminal) and never waits on stdin.
pub fn command(exe: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(exe);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

pub(crate) fn exe_name() -> &'static str {
    if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

fn relative_path() -> PathBuf {
    Path::new("vendor")
        .join("ffmpeg")
        .join("bin")
        .join(exe_name())
}

/// The copy of FFmpeg shipped with this build, if it is present.
///
/// A release build looks only where the packages put it: beside the program
/// (`<program folder>/vendor/ffmpeg/bin`, and a macOS bundle's `Resources`). The folders above
/// the program, the working folder and the source folder are searched only by a development
/// (debug) build: in a release any account able to create `C:\vendor` or `/tmp/vendor`, or a
/// downloaded folder holding `vendor/ffmpeg/bin`, would otherwise have its program run (REVIEW
/// item 26). `AUDIOCRAFT_NO_BUNDLED_FFMPEG=1` skips it for diagnostics/tests.
pub fn bundled() -> Option<PathBuf> {
    if std::env::var_os(DISABLE_ENV).is_some() {
        return None;
    }
    let exe = std::env::current_exe().ok();
    let cwd = std::env::current_dir().ok();
    let roots = bundled_roots(
        exe.as_deref(),
        cwd.as_deref(),
        Some(Path::new(env!("CARGO_MANIFEST_DIR"))),
        cfg!(debug_assertions),
    );
    bundled_in(&roots, &own_folders(exe.as_deref()))
}

/// The program's own folders: the one it is in, and a macOS bundle's `Resources`.
pub fn own_folders(exe: Option<&Path>) -> Vec<PathBuf> {
    let mut own = Vec::new();
    if let Some(dir) = exe.and_then(|e| e.parent()) {
        own.push(dir.to_path_buf());
        if let Some(res) = bundle_resources(dir).filter(|_| cfg!(target_os = "macos")) {
            own.push(res);
        }
    }
    own
}

/// A macOS bundle's `Resources` for a program in `dir`, only when `dir` is `X.app/Contents/MacOS`:
/// a program anywhere else (`~/.cargo/bin`) never searches `../Resources` (REVIEW item 196).
pub fn bundle_resources(dir: &Path) -> Option<PathBuf> {
    let contents = dir.parent()?;
    let named = |p: &Path, n: &str| p.file_name().is_some_and(|f| f == n);
    let app = contents.parent()?;
    let in_app = app.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"));
    (named(dir, "MacOS") && named(contents, "Contents") && in_app).then(|| contents.join("Resources"))
}

/// The folders `bundled()` searches: the program's own folder (and a macOS bundle's
/// `Resources`); with `dev` (a debug build) also the source folder it was built from, where
/// `vendor/ffmpeg` sits. Never the working folder or the folders above the program: a source
/// build run from Downloads or another account's `F:\vendor` would run a planted copy (REVIEW
/// items 26, 192). `cwd` is kept for the callers and never searched.
pub fn bundled_roots(exe: Option<&Path>, _cwd: Option<&Path>, manifest: Option<&Path>, dev: bool) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = own_folders(exe);
    if dev {
        roots.extend(manifest.map(Path::to_path_buf));
    }
    roots
}

/// The first `vendor/ffmpeg/bin/ffmpeg` under `roots` that is a file AudioCraft trusts. The
/// program's own folders (`own`, from `own_folders`: given, never guessed from the running
/// program, REVIEW item 272) hold what was installed with it; a development build's other
/// roots get the full check.
pub fn bundled_in(roots: &[PathBuf], own: &[PathBuf]) -> Option<PathBuf> {
    let rel = relative_path();
    roots.iter().find_map(|r| {
        let c = r.join(&rel);
        let ok = if own.contains(r) { trusted_own(&c) } else { trusted(&c) };
        (c.is_file() && ok).then_some(c)
    })
}

/// On Unix, a program to run outside AudioCraft's own folder must belong to the person running
/// AudioCraft (its effective user id, never `$HOME`'s owner) or to root and be writable by no
/// one else, and so must every folder above it: one planted by another account is refused
/// (REVIEW items 26, 191). A link (Homebrew's `bin/ffmpeg` leads into its `Cellar`) is followed:
/// the link itself and the folders it sits in, and the file it leads to and the folders that
/// one sits in, all pass the same rules (item 271). Elsewhere: any file.
#[cfg(unix)]
pub fn trusted(p: &Path) -> bool {
    // SAFETY: geteuid has no preconditions and cannot fail
    let me = unsafe { libc::geteuid() };
    trusted_by(p, me)
}

/// `trusted` for the user id `me` (the tests give their own).
#[cfg(unix)]
pub fn trusted_by(p: &Path, me: u32) -> bool {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    let owner_ok = |m: &std::fs::Metadata| m.uid() == 0 || m.uid() == me;
    let ok = |m: &std::fs::Metadata| owner_ok(m) && m.permissions().mode() & 0o022 == 0;
    let folders_ok = |p: &Path| {
        p.ancestors()
            .skip(1)
            .filter(|d| !d.as_os_str().is_empty())
            .all(|d| std::fs::metadata(d).map(|m| ok(&m)).unwrap_or(false))
    };
    // every link of a chain, one hop at a time: its owner (a link's own permission bits mean
    // nothing) and the folders it sits in; a middle link another account could repoint is
    // refused (REVIEW item 287)
    let mut cur = p.to_path_buf();
    for _ in 0..40 {
        let Ok(m) = std::fs::symlink_metadata(&cur) else { return false };
        if !m.file_type().is_symlink() {
            break;
        }
        if !(owner_ok(&m) && folders_ok(&cur)) {
            return false;
        }
        let Ok(next) = std::fs::read_link(&cur) else { return false };
        cur = if next.is_absolute() {
            next
        } else {
            match cur.parent() {
                Some(d) => d.join(next),
                None => next,
            }
        };
    }
    if std::fs::symlink_metadata(&cur).is_ok_and(|m| m.file_type().is_symlink()) {
        return false;
    }
    // the real file and every folder on its real path
    let Ok(real) = std::fs::canonicalize(p) else { return false };
    std::fs::metadata(&real).is_ok_and(|m| m.is_file() && ok(&m)) && folders_ok(&real)
}

#[cfg(not(unix))]
pub fn trusted(_: &Path) -> bool {
    true
}

/// A fresh folder for a test's stand-in decoder that `trusted` accepts. On Unix the temporary
/// folder is `/tmp`, writable by everyone, so a decoder under it is (rightly) refused and the
/// tests found none (ISSUES #642): the folder goes beside the test program instead, made
/// owner-only. Elsewhere it is in the temporary folder.
#[cfg(test)]
pub fn private_test_dir(name: &str) -> PathBuf {
    #[cfg(unix)]
    let base = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.join("ac-private-tests")))
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(not(unix))]
    let base = std::env::temp_dir();
    let d = base.join(format!("ac-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        for f in [&base, &d] {
            let _ = std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o700));
        }
    }
    d
}

/// A file in the program's own folder (the bundled copy): installed with the program by
/// whoever installed it (an admin, for every account), so only a link is refused there.
fn trusted_own(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| !m.file_type().is_symlink())
}

/// Confirm that an executable is a real FFmpeg we can run, not just a file with the right name.
pub fn usable(path: &Path) -> bool {
    probe_version(path, PROBE_LIMIT).is_some()
}

/// The first line of `ffmpeg -version`, or a short note when it doesn't run.
pub fn version(exe: &Path) -> String {
    match probe_version(exe, PROBE_LIMIT) {
        Some(out) => out.lines().next().unwrap_or("FFmpeg").trim().to_string(),
        None => "does not run".into(),
    }
}

/// How long a decoder may take to answer `-version`.
pub const PROBE_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

/// What `exe -version` prints when it succeeds within `limit`; a program that hangs (a GUI
/// tool, a wrapper waiting for input) is stopped, never waited for (REVIEW item 70).
pub fn probe_version(exe: &Path, limit: std::time::Duration) -> Option<String> {
    // never started when Windows would stop to ask about it (see `looks_runnable`)
    if !looks_runnable(exe) {
        return None;
    }
    let mut child = command(exe).arg("-version").stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    // read on a helper so a full pipe never blocks the program before it exits; what it reads
    // comes over a channel, so the wait for it ends with the limit even when a program the
    // probed one started keeps the pipe open (joining the reader waited for that program;
    // ISSUES.md #378)
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let reader = crate::par::spawn("decoder-version", move || {
        read_capped(&mut out, VERSION_OUTPUT_CAP, |chunk| tx.send(chunk).is_ok());
    });
    // no thread for the reader (ISSUES #525): no answer, and the program is stopped
    if reader.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let start = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(std::time::Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                // the reader is left to finish on its own: a program the stopped one started
                // may still hold the pipe open
                return None;
            }
        }
    };
    let mut text: Vec<u8> = Vec::new();
    let deadline = start + limit;
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        match rx.recv_timeout(left.max(std::time::Duration::from_millis(50))) {
            Ok(c) => text.extend_from_slice(&c),
            // the pipe closed (all read), or the time is up: what came is the answer
            Err(_) => break,
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
    }
    while let Ok(c) = rx.try_recv() {
        text.extend_from_slice(&c);
    }
    status.filter(|s| s.success()).map(|_| String::from_utf8_lossy(&text).to_string())
}

fn on_path() -> Option<PathBuf> {
    on_path_in(std::env::var_os("PATH").as_deref())
}

/// `on_path` for the search list `path` (the tests give their own, never changing the
/// process's PATH under tests running beside them).
fn on_path_in(path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    system_dirs(std::env::consts::OS, path)
        .into_iter()
        .map(|d| d.join(exe_name()))
        .find(|c| c.is_file())
}

/// The system's FFmpeg on the search list `path` when it can be offered: trusted, and it runs
/// (a stub or broken one was taken by video import; ISSUES.md #377).
pub(crate) fn system_build(path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    on_path_in(path).filter(|p| trusted(p) && usable(p))
}

/// Folders searched for a system FFmpeg: PATH, then on macOS Homebrew's folders (Apple silicon
/// and Intel), because an app started from Finder gets a PATH without them.
fn system_dirs(os: &str, path: Option<&std::ffi::OsStr>) -> Vec<PathBuf> {
    // only absolute entries: an empty or relative one (a trailing ';') would be the working
    // folder, where a planted ffmpeg would run (REVIEW item 65)
    // (on Windows a drive or share is needed; elsewhere a path from the root)
    let rooted = |d: &PathBuf| if os == "windows" { d.is_absolute() } else { d.is_absolute() || d.has_root() };
    let mut dirs: Vec<PathBuf> = path
        .map(|p| std::env::split_paths(p).filter(|d| rooted(d)).collect())
        .unwrap_or_default();
    if os == "macos" {
        for d in ["/opt/homebrew/bin", "/usr/local/bin"] {
            let d = PathBuf::from(d);
            if !dirs.contains(&d) {
                dirs.push(d);
            }
        }
    }
    dirs
}

/// A program of the operating system by its full path, never a copy beside AudioCraft or in
/// the working folder: Windows searches the program's own folder first, and an empty PATH entry
/// is the working folder on Unix (REVIEW items 135, 193). On Windows `name` is relative to the
/// system folder (`System32`); elsewhere the first absolute PATH entry holding it, else
/// `/usr/bin`.
pub fn system_program(name: &str) -> PathBuf {
    #[cfg(windows)]
    {
        system_folder().join(name)
    }
    #[cfg(not(windows))]
    {
        system_dirs(std::env::consts::OS, std::env::var_os("PATH").as_deref())
            .into_iter()
            .map(|d| d.join(name))
            .find(|p| p.is_file())
            .unwrap_or_else(|| PathBuf::from("/usr/bin").join(name))
    }
}

/// Windows' system folder (`C:\Windows\System32`), from Windows itself.
#[cfg(windows)]
pub fn system_folder() -> PathBuf {
    use std::os::windows::ffi::OsStringExt as _;
    let mut buf = [0u16; 512];
    // SAFETY: the buffer and its length are given together; the call writes at most that many
    // characters and returns how many (0 on failure)
    let n = unsafe { windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n > 0 && n < buf.len() {
        PathBuf::from(std::ffi::OsString::from_wide(&buf[..n]))
    } else {
        PathBuf::from(r"C:\Windows\System32")
    }
}

/// `system_dirs` for the tests, with PATH given as text.
#[cfg(test)]
pub fn system_dirs_for_test(os: &str, path: &str) -> Vec<PathBuf> {
    system_dirs(os, Some(std::ffi::OsStr::new(path)))
}

/// The decoder for export and import: the person's choice, then the bundled copy, then PATH.
/// No probe process is started for the common case, so finding it costs nothing.
pub fn find() -> Option<PathBuf> {
    // the order video import uses ("bundled first, then downloaded, then the system's"), so
    // a decoder that imports video also exports MP3 and AAC (REVIEW item 195): the chosen one,
    // the folders chosen in Preferences > Video, the bundled and downloaded builds, then PATH
    selected()
        // a chosen folder only when it is a full path, and (on Unix) a program found there only
        // when it passes the same checks as any other: a relative one such as `bin` was looked
        // up in the working folder, so a downloaded folder could plant one (ISSUES.md #376)
        .or_else(|| chosen_folders().iter().find_map(|f| exe_below(f, 2).filter(|e| trusted(e) && looks_runnable(e))))
        .or_else(|| own_builds().into_iter().next().map(|i| i.path))
        // the system's only when it runs: a stub `ffmpeg` on PATH failed later with a
        // confusing decoder error (REVIEW item 300)
        .or_else(|| on_path().filter(|p| usable(p)))
}

static CHOSEN: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// The folders chosen in Preferences > Video (kept when the preferences change).
pub fn set_chosen_folders(f: Vec<PathBuf>) {
    *CHOSEN.lock().unwrap_or_else(|e| e.into_inner()) = f;
}

fn chosen_folders() -> Vec<PathBuf> {
    absolute_only(&CHOSEN.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The folders of `f` given as full paths (a relative one would be read against the working
/// folder; ISSUES.md #376).
pub fn absolute_only(f: &[PathBuf]) -> Vec<PathBuf> {
    f.iter().filter(|p| p.is_absolute()).cloned().collect()
}

/// Where downloaded decoders are installed (one sub-folder per build), in the person's own
/// data folder. None without one: a relative `XDG_DATA_HOME`/`LOCALAPPDATA` (resolved against
/// the working folder) is ignored, and there is no fallback to the shared temporary folder,
/// where another account could plant a decoder (REVIEW item 76).
pub fn install_root() -> Option<PathBuf> {
    install_root_from(&|k| std::env::var_os(k))
}

/// `install_root` with the environment given (the tests give their own).
pub fn install_root_from(env: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let abs = |v: Option<std::ffi::OsString>| v.map(PathBuf::from).filter(|p| p.is_absolute());
    let base = abs(env("LOCALAPPDATA"))
        .or_else(|| abs(env("XDG_DATA_HOME")))
        .or_else(|| abs(env("HOME")).map(|h| h.join(".local").join("share")))?;
    Some(base.join("AudioCraft").join("decoders"))
}

/// A free decoder build that can be downloaded from inside the app.
pub struct Download {
    pub id: &'static str,
    pub name: &'static str,
    pub licence: &'static str,
    pub url: &'static str,
    /// Where its publisher lists the archive's SHA-256 (REVIEW item 29).
    pub sums: &'static str,
}

/// Free FFmpeg builds published by their maintainers for this system. LGPL builds first (the
/// default family). Empty on macOS: there are no builds there that this downloader can use, so
/// Preferences points to Homebrew instead.
pub fn catalogue() -> &'static [Download] {
    catalogue_for(std::env::consts::OS)
}

/// The catalogue for an operating system as `std::env::consts::OS` names it.
pub fn catalogue_for(os: &str) -> &'static [Download] {
    if os == "macos" {
        // BtbN publishes Windows and Linux builds only; the Linux ones do not run on macOS
        &[]
    } else if os == "windows" {
        &[
            Download {
                id: "btbn-lgpl",
                name: "FFmpeg (BtbN, LGPL, latest)",
                licence: "LGPL-2.1+",
                url: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-lgpl.zip",
                sums: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/checksums.sha256",
            },
            Download {
                id: "btbn-gpl",
                name: "FFmpeg (BtbN, GPL, more codecs)",
                licence: "GPL-3.0",
                url: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
                sums: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/checksums.sha256",
            },
            Download {
                id: "gyan-essentials",
                name: "FFmpeg (gyan.dev essentials release)",
                licence: "GPL-3.0",
                url: "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip",
                sums: "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256",
            },
        ]
    } else {
        &[
            Download {
                id: "btbn-lgpl",
                name: "FFmpeg (BtbN, LGPL, latest)",
                licence: "LGPL-2.1+",
                url: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-lgpl.tar.xz",
                sums: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/checksums.sha256",
            },
            Download {
                id: "btbn-gpl",
                name: "FFmpeg (BtbN, GPL, more codecs)",
                licence: "GPL-3.0",
                url: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz",
                sums: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/checksums.sha256",
            },
        ]
    }
}

/// Find `ffmpeg` up to three folders deep (archives usually hold one versioned folder with bin/).
pub fn exe_below(folder: &Path, depth: usize) -> Option<PathBuf> {
    let direct = folder.join(exe_name());
    if direct.is_file() {
        return Some(direct);
    }
    if depth == 0 {
        return None;
    }
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs.iter().find_map(|d| exe_below(d, depth - 1))
}

/// One decoder AudioCraft can use, for the Preferences list.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    pub label: String,
    pub path: PathBuf,
}

/// Every decoder found: bundled, downloaded ones, PATH. Cheap: only checks that files exist.
pub fn installed() -> Vec<Installed> {
    let mut out = own_builds();
    // the system's only when it can be trusted and runs, as for export (item 300): a stub or
    // broken `ffmpeg` on PATH was taken by video import (ISSUES.md #377)
    if let Some(p) = system_build(std::env::var_os("PATH").as_deref())
        && !out.iter().any(|i| i.path == p)
    {
        out.push(Installed { label: "System FFmpeg (PATH)".into(), path: p });
    }
    out
}

/// The bundled build and the downloaded or installed ones (not the system's on PATH).
fn own_builds() -> Vec<Installed> {
    let mut out: Vec<Installed> = Vec::new();
    let mut push = |label: String, path: PathBuf| {
        if !out.iter().any(|i| i.path == path) {
            out.push(Installed { label, path });
        }
    };
    if let Some(p) = bundled() {
        push("Bundled FFmpeg (LGPL)".into(), p);
    }
    if let Some(root) = install_root() {
        for i in builds_in(&root) {
            push(i.label, i.path);
        }
    }
    out
}

/// The downloaded and installed decoders in the decoders folder `root`: only one AudioCraft
/// trusts (on Unix the person's own, writable by no one else, and so are the folders above
/// it): another account that can write there (a shared `XDG_DATA_HOME`, a mode-0777 data
/// folder) never gets a planted decoder run (REVIEW items 194, 76).
pub fn builds_in(root: &Path) -> Vec<Installed> {
    let mut out: Vec<Installed> = Vec::new();
    let mut push = |label: String, path: PathBuf| {
        if trusted(&path) && !out.iter().any(|i| i.path == path) {
            out.push(Installed { label, path });
        }
    };
    for d in catalogue().iter() {
        if let Some(p) = exe_below(&root.join(d.id), 3) {
            push(format!("{} — downloaded", d.name), p);
        }
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            // a hidden folder (`.staging`, where a download is unpacked) holds no installed
            // build: one half unpacked was listed and could run (ISSUES.md #503)
            if name.starts_with('.') || catalogue().iter().any(|d| d.id == name) {
                continue;
            }
            if let Some(p) = exe_below(&e.path(), 3) {
                push(format!("{name} — installed"), p);
            }
        }
    }
    out
}

/// The decoders folder for a download, made private to the person (mode 0700 on Unix).
/// The decoders folder and AudioCraft's data folder above it, only the person's: made under
/// the umask (0775 with 002), the data folder failed `trusted()` for every build below it
/// (ISSUES.md #507).
pub(crate) fn private_root(root: &Path) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| format!("Could not create {}: {e}", root.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        for d in [root.parent(), Some(root)].into_iter().flatten() {
            let _ = std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o700));
        }
    }
    Ok(())
}

fn private_dir(dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|e| format!("Could not create {}: {e}", dest.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Some(root) = dest.parent() {
            let _ = std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700));
        }
        let _ = std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// Download and unpack a catalogue build into the decoders folder. Runs on a worker thread;
/// uses the curl and tar programs that ship with Windows 10+ and every Linux desktop.
/// (Stopped when `cancel` is set: the Video page's Cancel.)
pub fn download_with(id: &str, cancel: &std::sync::atomic::AtomicBool) -> Result<PathBuf, String> {
    let d = catalogue()
        .iter()
        .find(|d| d.id == id)
        .ok_or("unknown decoder")?;
    let root = install_root()
        .ok_or("AudioCraft has no private folder to keep decoders in (no HOME or local application data folder)")?;
    let dest = root.join(d.id);
    private_root(&root)?;
    private_dir(&root.join(".staging"))?;
    // the archive and the checksum list beside the builds, removed however this ends
    let archive = crate::speech::TempFile(root.join(format!(".{}.{}", d.id, if d.url.ends_with(".zip") { "zip" } else { "tar.xz" })));
    let sums = crate::speech::TempFile(root.join(format!(".{}.sha256", d.id)));
    fetch(d.url, &archive.0, cancel)?;
    fetch(d.sums, &sums.0, cancel)?;
    let list = std::fs::read_to_string(&sums.0).map_err(|e| format!("Could not read the checksum list: {e}"))?;
    let name = d.url.rsplit('/').next().unwrap_or(d.url);
    let tar = system_program(if cfg!(windows) { "tar.exe" } else { "tar" });
    // (it runs: `install_checked` tried it before it took the old build's place)
    install_checked(&archive.0, &list, name, &dest, &tar)
}

/// The most of a decoder's `-version` output that is read: the answer is a few lines, and a
/// broken or hostile program writing without end filled the memory (ISSUES #510).
pub const VERSION_OUTPUT_CAP: usize = 64 * 1024;

/// Read `r` in chunks, handing each to `each` (which says whether to go on), until it ends,
/// fails or `cap` bytes have been read. Stopping drops the pipe, so the program writing it
/// gets an error instead of filling the memory on our side (ISSUES #510).
pub fn read_capped(r: &mut impl std::io::Read, cap: usize, mut each: impl FnMut(Vec<u8>) -> bool) {
    let mut buf = [0u8; 4096];
    let mut total = 0usize;
    while total < cap {
        let want = buf.len().min(cap - total);
        match r.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                total += n;
                if !each(buf[..n].to_vec()) {
                    break;
                }
            }
        }
    }
}

/// curl's arguments for a decoder download: https only (redirects too), a minute to connect,
/// stopped below 1 KB/s for a minute, and at most 1 GB and an hour in all, so a redirect or a
/// misbehaving proxy can never stream into the decoders folder until the disk is full
/// (REVIEW item 69, ISSUES #384). The output file and the URL follow.
pub fn fetch_args() -> [&'static str; 18] {
    [
        "-L", "--fail", "--silent", "--show-error", "--proto", "=https", "--proto-redir", "=https",
        "--connect-timeout", "20", "--speed-limit", "1024", "--speed-time", "60",
        "--max-filesize", "1073741824", "--max-time", "3600",
    ]
}

/// Download `url` into `to` over https only (a dropped connection or a captive portal ends it
/// within a minute or so; REVIEW item 69). Stopped when `cancel` is set.
fn fetch(url: &str, to: &Path, cancel: &std::sync::atomic::AtomicBool) -> Result<(), String> {
    let curl = system_program(if cfg!(windows) { "curl.exe" } else { "curl" });
    let mut child = command(&curl)
        .args(fetch_args())
        .arg("-o")
        .arg(to)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start curl: {e}"))?;
    let status = loop {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Download cancelled.".into());
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(e) => return Err(format!("curl: {e}")),
        }
    };
    if !status.success() {
        let mut err = String::new();
        if let Some(mut e) = child.stderr.take() {
            use std::io::Read as _;
            let _ = e.read_to_string(&mut err);
        }
        return Err(format!("Download failed: {}", err.trim()));
    }
    Ok(())
}

/// The SHA-256 a checksum list gives for `name`: a `<hash>  <name>` line (BtbN's list), or a
/// file holding only the hash (gyan.dev's `.sha256`).
pub fn listed_sha256(list: &str, name: &str) -> Option<String> {
    let is_hash = |h: &str| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit());
    // a bare hash names no file: it stands for `name` only in a one-line list (gyan.dev's), never
    // inside a list of named entries, where it was taken for every archive (ISSUES #385)
    let single = list.lines().filter(|l| !l.trim().is_empty()).count() == 1;
    for line in list.lines() {
        let mut parts = line.split_whitespace();
        let (Some(h), rest) = (parts.next(), parts.next()) else { continue };
        let file = rest.map(|f| f.trim_start_matches('*'));
        let names_it = match file {
            None => single,
            Some(f) => f == name || f.rsplit('/').next() == Some(name),
        };
        if is_hash(h) && names_it {
            return Some(h.to_ascii_lowercase());
        }
    }
    None
}

/// Install `archive` into `dest` only when its SHA-256 is the one `list` gives for `name`:
/// unpacked into an empty staging folder first and moved into place only when it holds
/// ffmpeg, so a wrong or partial download installs nothing and the build already there stays
/// (and two builds are never mixed in one folder; REVIEW item 29).
pub fn install_checked(archive: &Path, list: &str, name: &str, dest: &Path, tar: &Path) -> Result<PathBuf, String> {
    let want = listed_sha256(list, name).ok_or_else(|| format!("The publisher lists no checksum for {name}: nothing was installed."))?;
    let got = crate::sha256::file_hex(archive).map_err(|e| format!("Could not read the download: {e}"))?;
    if got != want {
        return Err(format!("The download of {name} does not match its published checksum: nothing was installed."));
    }
    let root = dest.parent().ok_or("no decoders folder")?;
    let stage = root.join(".staging").join(dest.file_name().unwrap_or_default());
    let _ = std::fs::remove_dir_all(&stage);
    private_dir(&stage)?;
    let unpacked = command(tar)
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&stage)
        .output()
        .map_err(|e| format!("Could not start tar: {e}"))?;
    if !unpacked.status.success() {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!(
            "Could not unpack the decoder: {}",
            String::from_utf8_lossy(&unpacked.stderr).trim()
        ));
    }
    // what tar unpacked got the person's umask (002 on many Linux systems): writable by the
    // group, `trusted()` refused the build right after the download (ISSUES.md #351)
    #[cfg(unix)]
    no_shared_write(&stage);
    swap_in(&stage, dest, &|p| usable(p))
}

/// Put the unpacked build `stage` in the place of `dest` (the build already there, if any):
/// only one that runs on this computer (`runs`; ISSUES.md #359), and the old one stays whole
/// until the new one is in place: it is moved aside, not deleted, and put back when the move
/// fails (ISSUES.md #358). The staging folder never stays behind.
pub(crate) fn swap_in(stage: &Path, dest: &Path, runs: &dyn Fn(&Path) -> bool) -> Result<PathBuf, String> {
    let Some(exe) = exe_below(stage, 3) else {
        let _ = std::fs::remove_dir_all(stage);
        return Err("The download did not contain ffmpeg: nothing was installed.".into());
    };
    if !runs(&exe) {
        let _ = std::fs::remove_dir_all(stage);
        return Err("The downloaded decoder does not run on this computer, so it was not installed; the one already there was kept.".into());
    }
    let name = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    // beside the builds, hidden (`builds_in` never lists a name starting with '.')
    let old = dest.with_file_name(format!(".{name}.old"));
    let _ = std::fs::remove_dir_all(&old);
    let had_old = dest.exists();
    if had_old && let Err(e) = std::fs::rename(dest, &old) {
        let _ = std::fs::remove_dir_all(stage);
        return Err(format!("Could not move the decoder already there aside ({e}); is it still running? Nothing was changed."));
    }
    if let Err(e) = std::fs::rename(stage, dest) {
        if had_old {
            let _ = std::fs::rename(&old, dest);
        }
        let _ = std::fs::remove_dir_all(stage);
        return Err(format!("Could not put the decoder in place ({e}); the one already there was kept."));
    }
    if had_old {
        let _ = std::fs::remove_dir_all(&old);
    }
    exe_below(dest, 3).ok_or_else(|| "The download did not contain ffmpeg".into())
}

/// Take group and world write off everything below `dir` (links are left as they are).
#[cfg(unix)]
pub(crate) fn no_shared_write(dir: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    let Ok(m) = std::fs::symlink_metadata(dir) else {
        return;
    };
    if m.file_type().is_symlink() {
        return;
    }
    let mode = m.permissions().mode();
    if mode & 0o022 != 0 {
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode & !0o022));
    }
    if m.is_dir()
        && let Ok(rd) = std::fs::read_dir(dir)
    {
        for e in rd.flatten() {
            no_shared_write(&e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_decoder_is_found_and_runs() {
        if !cfg!(windows) {
            return; // a Linux build uses the system decoder instead
        }
        let exe = bundled().expect("AudioCraft must ship a bundled FFmpeg on Windows");
        assert!(exe.is_file(), "{}", exe.display());
        assert!(
            exe.to_string_lossy()
                .replace('\\', "/")
                .ends_with("vendor/ffmpeg/bin/ffmpeg.exe")
        );
        assert!(usable(&exe), "bundled FFmpeg must run: {}", exe.display());
        assert!(version(&exe).starts_with("ffmpeg version"));
        set_selected(None);
        assert_eq!(
            find(),
            Some(exe),
            "export and import should use the bundled decoder"
        );
    }

    #[test]
    fn diagnostic_switch_can_hide_the_bundled_decoder() {
        let before = std::env::var_os(DISABLE_ENV);
        unsafe { std::env::set_var(DISABLE_ENV, "1") }
        let hidden = bundled();
        unsafe {
            match before {
                Some(v) => std::env::set_var(DISABLE_ENV, v),
                None => std::env::remove_var(DISABLE_ENV),
            }
        }
        assert!(hidden.is_none());
    }

    #[test]
    fn a_selected_decoder_wins_and_nested_archives_are_found() {
        let root = std::env::temp_dir().join(format!("audiocraft-ffsel-{}", std::process::id()));
        let bin = root.join("ffmpeg-7.1-full").join("bin");
        let _ = std::fs::create_dir_all(&bin);
        let exe = bin.join(exe_name());
        let _ = std::fs::write(&exe, stand_in_program());
        assert_eq!(exe_below(&root, 3), Some(exe.clone()));
        set_selected(Some(exe.clone()));
        assert_eq!(find(), Some(exe.clone()));
        set_selected(None);
        assert_ne!(find(), Some(exe));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_catalogue_only_lists_free_builds() {
        for os in ["windows", "linux"] {
            assert!(!catalogue_for(os).is_empty());
            for d in catalogue_for(os) {
                assert!(d.url.starts_with("https://"));
                assert!(d.licence.contains("GPL"));
            }
        }
    }

    // Regression: a Finder-started macOS app has no Homebrew folders on PATH, so a Homebrew
    // FFmpeg was never found.
    #[test]
    fn macos_also_looks_in_the_homebrew_folders() {
        let dirs = system_dirs("macos", Some(std::ffi::OsStr::new("/usr/bin")));
        assert_eq!(dirs[0], PathBuf::from("/usr/bin"));
        assert!(dirs.contains(&PathBuf::from("/opt/homebrew/bin")));
        assert!(dirs.contains(&PathBuf::from("/usr/local/bin")));
        assert!(system_dirs("macos", None).contains(&PathBuf::from("/opt/homebrew/bin")));
        assert!(system_dirs("linux", None).is_empty());
        assert!(system_dirs("windows", None).is_empty());
    }

    // Regression: macOS was offered the Linux builds, which cannot run there.
    #[test]
    fn each_system_is_offered_only_builds_that_run_on_it() {
        assert!(catalogue_for("macos").is_empty());
        for d in catalogue_for("linux") {
            assert!(d.url.contains("linux"), "{}", d.url);
        }
        for d in catalogue_for("windows") {
            assert!(!d.url.contains("linux"), "{}", d.url);
        }
        assert_eq!(catalogue().len(), catalogue_for(std::env::consts::OS).len());
    }
}
