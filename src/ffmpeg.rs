//! The FFmpeg the converter runs (`converter.rs`, Convert Unsupported Files), and nothing else:
//! AudioCraft reads every format through CraftLibs and bundles no FFmpeg. Here: the trust check
//! for a program it would run (REVIEW items 26, 191), the version probe, and the checked install
//! of a downloaded build into AudioCraft's own data folder.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use crate::programs::command;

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


pub(crate) fn exe_name() -> &'static str {
    if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

/// On Unix, a program to run must belong to the person running
/// AudioCraft (its effective user id, never `$HOME`'s owner) or to root and be writable by no
/// one else, and so must every folder above it: one planted by another account is refused
/// (REVIEW items 26, 191). A link (Homebrew's `bin/ffmpeg` leads into its `Cellar`) is followed:
/// the link itself and the folders it sits in, and the file it leads to and the folders that
/// one sits in, all pass the same rules (item 271). Elsewhere: any file.
#[cfg(unix)]
pub fn trusted(p: &Path) -> bool {
    trusted_by(p, euid())
}

/// This process's effective user id.
#[cfg(unix)]
pub(crate) fn euid() -> u32 {
    // SAFETY: geteuid has no preconditions and cannot fail
    unsafe { libc::geteuid() }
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
    let base = {
        // a folder of our own (`ac-private-tests`) inside the first place whose every folder
        // up to the root passes `trusted`'s rules: beside the test program, then the session's
        // runtime folder, then ~/.cache. Under umask 002 cargo's folders are group-writable,
        // and the folder beside the program failed (ISSUES #679).
        use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
        let me = euid();
        let chain_ok = |p: &Path| {
            p.ancestors().filter(|d| !d.as_os_str().is_empty()).all(|d| {
                std::fs::metadata(d).is_ok_and(|m| (m.uid() == 0 || m.uid() == me) && m.permissions().mode() & 0o022 == 0)
            })
        };
        let places: Vec<PathBuf> = [
            std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)),
            std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")),
        ]
        .into_iter()
        .flatten()
        .filter(|p| p.is_absolute())
        .collect();
        let pick = places.iter().find(|p| chain_ok(p)).or(places.first()).cloned().unwrap_or_else(std::env::temp_dir);
        pick.join("ac-private-tests")
    };
    #[cfg(not(unix))]
    let base = std::env::temp_dir();
    let d = base.join(format!("ac-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    #[cfg(unix)]
    {
        // only the two folders made and named here: never the place they are in (the
        // fallback once made the temporary folder itself 0700)
        use std::os::unix::fs::PermissionsExt as _;
        for f in [&base, &d] {
            let _ = std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o700));
        }
    }
    d
}

/// Confirm that an executable is a real FFmpeg we can run, not just a file with the right name.
pub fn usable(path: &Path) -> bool {
    probe_version(path, PROBE_LIMIT).is_some()
}

/// How long a decoder may take to answer `-version`.
pub const PROBE_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

/// What `exe -version` prints when it succeeds within `limit`; a program that hangs (a GUI
/// tool, a wrapper waiting for input) is stopped, never waited for (REVIEW item 70).
pub fn probe_version(exe: &Path, limit: std::time::Duration) -> Option<String> {
    run_bounded(exe, &["-version"], limit, VERSION_OUTPUT_CAP, None)
}

/// What `exe args` prints when it succeeds within `limit`: at most `cap` bytes are kept, and the
/// program is stopped when the limit passes or `cancel` is set (looked at every 20 ms). The
/// converter's `-encoders` call ran with `.output()`: no limit, no cap, and Cancel waited for
/// it (ISSUES #670).
pub fn run_bounded(exe: &Path, args: &[&str], limit: std::time::Duration, cap: usize, cancel: Option<&std::sync::atomic::AtomicBool>) -> Option<String> {
    // never started when Windows would stop to ask about it (see `looks_runnable`)
    if !looks_runnable(exe) {
        return None;
    }
    let mut child = command(exe).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    // read on a helper so a full pipe never blocks the program before it exits; what it reads
    // comes over a channel, so the wait for it ends with the limit even when a program the
    // probed one started keeps the pipe open (joining the reader waited for that program;
    // ISSUES.md #378)
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let reader = crate::par::spawn("ffmpeg-output", move || {
        read_capped(&mut out, cap, |chunk| tx.send(chunk).is_ok());
    });
    // no thread for the reader (ISSUES #525): no answer, and the program is stopped
    if reader.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let start = std::time::Instant::now();
    let cancelled = || cancel.is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed));
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) if start.elapsed() < limit && !cancelled() => std::thread::sleep(std::time::Duration::from_millis(20)),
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


/// Where downloaded decoders are installed (one sub-folder per build), in the person's own
/// data folder. None without one: a relative `XDG_DATA_HOME`/`LOCALAPPDATA` (resolved against
/// the working folder) is ignored, and there is no fallback to the shared temporary folder,
/// where another account could plant a decoder (REVIEW item 76).
pub fn install_root() -> Option<PathBuf> {
    // the tests never look in (or start a program from) the person's real data folder: a
    // download there made every test run start `ffmpeg -version` (ISSUES #702)
    if cfg!(test) {
        return Some(std::env::temp_dir().join(format!("ac-test-data-{}", std::process::id())).join("AudioCraft").join("decoders"));
    }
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

/// The folder `dest` for a download (a staging folder), made private to the person, with the
/// folder it is in (mode 0700 on Unix).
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
            // a signal during the read is retried, as std's readers do (ISSUES #681)
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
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

/// curl's arguments for downloading `size` bytes: https only (redirects too), 20 s to
/// connect, stopped below 1 KB/s for a minute, at most `size` (1 GB when it isn't known; the
/// converter also stops a stream without a length there, which curl before 8.4 doesn't cap,
/// ISSUES #677), and in all at most the time `size` takes at 4 KB/s plus ten minutes (an hour
/// at least), so a redirect or a misbehaving proxy can never stream into the data folder until
/// the disk is full (REVIEW item 69, ISSUES #384). A fixed hour cut the 119 MB Windows build off
/// on every line under about 33 KB/s (#672). The output file and the URL follow.
pub fn fetch_args(size: u64) -> Vec<String> {
    let max_time = (size / 4096 + 600).max(3600);
    let max_size = if size > 0 { size.min(1 << 30) } else { 1 << 30 };
    let fixed = [
        "-L", "--fail", "--silent", "--show-error", "--proto", "=https", "--proto-redir", "=https",
        "--connect-timeout", "20", "--speed-limit", "1024", "--speed-time", "60",
    ];
    fixed
        .iter()
        .map(|a| a.to_string())
        .chain(["--max-filesize".to_string(), max_size.to_string(), "--max-time".to_string(), max_time.to_string()])
        .collect()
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
pub fn install_checked(archive: &Path, list: &str, name: &str, dest: &Path, tar: &Path, cancel: &std::sync::atomic::AtomicBool) -> Result<PathBuf, String> {
    use std::sync::atomic::Ordering;
    let want = listed_sha256(list, name).ok_or_else(|| format!("The publisher lists no checksum for {name}: nothing was installed."))?;
    let got = crate::sha256::file_hex(archive).map_err(|e| format!("Could not read the download: {e}"))?;
    if got != want {
        return Err(format!("The download of {name} does not match its published checksum: nothing was installed."));
    }
    // a Cancel during the download, or during the unpack below, installs nothing (ISSUES #511)
    if cancel.load(Ordering::Relaxed) {
        return Err(crate::converter::CANCELLED.into());
    }
    let root = dest.parent().ok_or("no decoders folder")?;
    // this AudioCraft's own staging folder: two windows installing at once shared one, and
    // each emptied it first (ISSUES #383)
    let mut leaf = dest.file_name().unwrap_or_default().to_os_string();
    leaf.push(format!("-{}", std::process::id()));
    let stage = root.join(".staging").join(leaf);
    let _ = std::fs::remove_dir_all(&stage);
    private_dir(&stage)?;
    let mut child = command(tar)
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&stage)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start tar: {e}"))?;
    let (etx, erx) = std::sync::mpsc::channel::<String>();
    if let Some(mut e) = child.stderr.take() {
        let _ = crate::par::spawn("tar-errors", move || {
            let _ = etx.send(crate::converter::error_tail(&mut e));
        });
    }
    // looked at every 50 ms, Cancel stops tar and leaves nothing behind
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(&stage);
            return Err(crate::converter::CANCELLED.into());
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => {
                let _ = child.kill();
                let _ = std::fs::remove_dir_all(&stage);
                return Err(format!("Could not follow tar: {e}"));
            }
        }
    };
    if !status.success() {
        let _ = std::fs::remove_dir_all(&stage);
        let err = erx.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or_default();
        return Err(format!("Could not unpack the decoder: {}", err.trim()));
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
    // beside the builds, hidden (a name starting with '.', which no build has)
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
