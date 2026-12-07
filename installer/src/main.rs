#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
//! AudioCraft's installer for Windows: one .exe that installs AudioCraft for the current user,
//! with no administrator rights, into `%LOCALAPPDATA%\Programs\AudioCraft`. It puts AudioCraft
//! in the Start menu and on the desktop and registers it under Settings > Apps, whose Uninstall
//! runs this same program (copied in as `uninstall.exe`) with `--uninstall`.
//!
//! `--quiet` installs or uninstalls without asking (for scripts); `--dir PATH` installs
//! elsewhere.

use std::path::{Path, PathBuf};
use std::process::Command;

const PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
const VERSION: &str = env!("AC_VERSION");
const NAME: &str = "AudioCraft";
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\AudioCraft";

/// One file of the payload: where it goes (relative) and its bytes.
struct Entry {
    path: String,
    data: Vec<u8>,
}

/// The payload's files, unpacked.
fn unpack(mut b: &[u8]) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let take = |b: &mut &[u8], n: usize| -> Result<Vec<u8>, String> {
        if b.len() < n {
            return Err("the installer's files are damaged (cut short)".into());
        }
        let (h, t) = b.split_at(n);
        *b = t;
        Ok(h.to_vec())
    };
    let u64_of = |v: Vec<u8>| v.try_into().map(u64::from_le_bytes).unwrap_or(0);
    while !b.is_empty() {
        let n = take(&mut b, 2)?;
        let len = u16::from_le_bytes([n[0], n[1]]) as usize;
        let path = String::from_utf8(take(&mut b, len)?).map_err(|_| "a file name in the installer is damaged".to_string())?;
        let size = u64_of(take(&mut b, 8)?) as usize;
        let packed_len = u64_of(take(&mut b, 8)?) as usize;
        let packed = take(&mut b, packed_len)?;
        let data = miniz_oxide::inflate::decompress_to_vec_with_limit(&packed, size.max(1))
            .map_err(|_| format!("{path} in the installer is damaged"))?;
        if data.len() != size {
            return Err(format!("{path} in the installer is damaged (size)"));
        }
        // never outside the install folder
        if path.split('/').any(|p| p == ".." || p.is_empty()) || path.contains(':') {
            return Err(format!("{path}: a file name the installer will not write"));
        }
        out.push(Entry { path, data });
    }
    Ok(out)
}

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Where AudioCraft is installed for this user.
fn default_dir() -> Option<PathBuf> {
    env_dir("LOCALAPPDATA").map(|d| d.join("Programs").join(NAME))
}

fn start_menu_link() -> Option<PathBuf> {
    env_dir("APPDATA").map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{NAME}.lnk")))
}

fn desktop_link() -> Option<PathBuf> {
    env_dir("USERPROFILE").map(|d| d.join("Desktop").join(format!("{NAME}.lnk")))
}

/// A PowerShell string literal (single quotes doubled).
fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// A Windows shortcut at `link` that starts `target` (through the shell's own shortcut maker).
fn make_shortcut(link: &Path, target: &Path) -> Result<(), String> {
    let dir = target.parent().unwrap_or(target);
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath={}; $s.WorkingDirectory={}; $s.IconLocation={}; $s.Description='Audio editor and multitrack mixer'; $s.Save()",
        ps_quote(&link.display().to_string()),
        ps_quote(&target.display().to_string()),
        ps_quote(&dir.display().to_string()),
        ps_quote(&format!("{},0", target.display())),
    );
    let ok = hidden(Command::new(system_program(r"WindowsPowerShell\v1.0\powershell.exe")).args(["-NoProfile", "-NonInteractive", "-Command", &script]))
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok { Ok(()) } else { Err(format!("could not make the shortcut {}", link.display())) }
}

/// A Windows program by its full path in the system folder: run by bare name, Windows would
/// look beside the installer first, where a downloaded `powershell.exe`, `reg.exe` or
/// `cmd.exe` could wait (REVIEW item 162).
fn system_program(name: &str) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt as _;
        let mut buf = [0u16; 512];
        // SAFETY: the buffer and its length are given together; the call writes at most that
        // many characters and returns how many (0 on failure)
        let n = unsafe { windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
        let dir = if n > 0 && n < buf.len() {
            std::path::PathBuf::from(std::ffi::OsString::from_wide(&buf[..n]))
        } else {
            std::path::PathBuf::from(r"C:\Windows\System32")
        };
        dir.join(name)
    }
    #[cfg(not(windows))]
    {
        std::path::PathBuf::from(name)
    }
}

/// Run a helper program without a console window flashing up.
fn hidden(c: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

fn reg_set(name: &str, kind: &str, value: &str) -> bool {
    hidden(Command::new(system_program("reg.exe")).args(["add", UNINSTALL_KEY, "/v", name, "/t", kind, "/d", value, "/f"]))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// The size of everything in `dir` (bytes).
fn size_of(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| {
                    let p = e.path();
                    if p.is_dir() { size_of(&p) } else { e.metadata().map(|m| m.len()).unwrap_or(0) }
                })
                .sum()
        })
        .unwrap_or(0)
}

/// The files part of an install: every entry written into `dir`, then the list of what was
/// installed, so uninstalling removes exactly that and never a person's own files kept in the
/// folder (REVIEW item 161). `install` calls it, and so does the test (REVIEW item 173).
fn write_files(dir: &Path, entries: &[Entry]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
    for e in entries {
        let to = dir.join(e.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p).map_err(|err| format!("could not make {}: {err}", p.display()))?;
        }
        std::fs::write(&to, &e.data).map_err(|err| {
            format!("could not write {}: {err}\n\nIf AudioCraft is open, close it and run the installer again.", to.display())
        })?;
    }
    let mut listed: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
    listed.push("uninstall.exe".into());
    listed.push(MANIFEST.into());
    std::fs::write(dir.join(MANIFEST), listed.join("\n"))
        .map_err(|e| format!("could not write {}: {e}", dir.join(MANIFEST).display()))
}

/// Install: write the files, copy the installer in as the uninstaller, make the shortcuts and
/// register AudioCraft with Windows. Returns the program's path.
fn install(dir: &Path, desktop: bool) -> Result<PathBuf, String> {
    let entries = unpack(PAYLOAD)?;
    if entries.is_empty() {
        return Err("this installer holds no files (it was built without AudioCraft)".into());
    }
    write_files(dir, &entries)?;
    let exe = dir.join("audiocraft.exe");
    let uninstaller = dir.join("uninstall.exe");
    if let Ok(me) = std::env::current_exe() {
        if me != uninstaller {
            let _ = std::fs::copy(&me, &uninstaller);
        }
    }
    if let Some(l) = start_menu_link() {
        make_shortcut(&l, &exe)?;
    }
    if desktop {
        if let Some(l) = desktop_link() {
            let _ = make_shortcut(&l, &exe);
        }
    }
    let kb = (size_of(dir) / 1024).to_string();
    let registered = reg_set("DisplayName", "REG_SZ", NAME)
        && reg_set("DisplayVersion", "REG_SZ", VERSION)
        && reg_set("Publisher", "REG_SZ", "AudioCraft")
        && reg_set("DisplayIcon", "REG_SZ", &exe.display().to_string())
        && reg_set("InstallLocation", "REG_SZ", &dir.display().to_string())
        // the folder is named, so an install made with --dir is uninstalled from there (161)
        // `arg_quote`: a folder ending in a backslash read back as `...AudioCraft"` (REVIEW 314)
        && reg_set("UninstallString", "REG_SZ", &format!("\"{}\" --uninstall --dir {}", uninstaller.display(), arg_quote(&dir.display().to_string())))
        && reg_set("QuietUninstallString", "REG_SZ", &format!("\"{}\" --uninstall --quiet --dir {}", uninstaller.display(), arg_quote(&dir.display().to_string())))
        && reg_set("EstimatedSize", "REG_DWORD", &kb)
        && reg_set("NoModify", "REG_DWORD", "1")
        && reg_set("NoRepair", "REG_DWORD", "1");
    if !registered {
        return Err("AudioCraft was installed, but Windows could not list it under Settings > Apps".into());
    }
    Ok(exe)
}

/// Uninstall: the shortcuts and the Settings entry go at once; the folder goes once this
/// uninstaller (which runs from it) has closed.
fn uninstall(dir: &Path) -> Result<(), String> {
    for l in [start_menu_link(), desktop_link()].into_iter().flatten() {
        let _ = std::fs::remove_file(l);
    }
    let _ = hidden(Command::new(system_program("reg.exe")).args(["delete", UNINSTALL_KEY, "/f"])).status();
    if !dir.join("audiocraft.exe").exists() {
        return Ok(());
    }
    remove_installed(dir)?;
    // a program cannot delete itself while it runs: a hidden shell waits a moment after it
    // closes, then removes the uninstaller and the folder, only if nothing else is left in it
    // (`rmdir` without /S). The line is handed over exactly: cmd reads its own quoting (160)
    let line = finish_line(dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        hidden(Command::new(system_program("cmd.exe")).raw_arg(&line))
            .spawn()
            .map_err(|e| format!("could not remove {}: {e}", dir.display()))?;
    }
    #[cfg(not(windows))]
    let _ = line;
    Ok(())
}

/// A program argument in quotes, as Windows reads it back: backslashes before the closing
/// quote are doubled, so a folder ending in `\` does not escape the quote (REVIEW item 314).
fn arg_quote(s: &str) -> String {
    let tail = s.len() - s.trim_end_matches('\\').len();
    format!("\"{s}{}\"", "\\".repeat(tail))
}

/// `rel` (a line of the installed-files list) inside `dir`: every part a plain name, never a
/// root, a drive or `..` (`/Users/x` and `D:x` are not absolute on Windows, yet joined they
/// leave the folder; REVIEW item 313). None for anything else.
fn inside(dir: &Path, rel: &str) -> Option<PathBuf> {
    let rel = Path::new(rel);
    let mut parts = rel.components().peekable();
    parts.peek()?;
    if !parts.all(|c| matches!(c, std::path::Component::Normal(_))) {
        return None;
    }
    // a drive letter in a name (`D:x` on other systems) is not a plain name either
    if rel.to_string_lossy().contains(':') {
        return None;
    }
    let p = dir.join(rel);
    p.starts_with(dir).then_some(p)
}

/// The list of installed files (one relative path a line) the installer writes.
const MANIFEST: &str = "installed-files.txt";

/// Remove the files the manifest lists (all but the running uninstaller) and the folders they
/// leave empty. Without a manifest (an install from before it), only `audiocraft.exe`'s own
/// known files go. A person's files in the folder are never touched (REVIEW item 161).
fn remove_installed(dir: &Path) -> Result<(), String> {
    let listed: Vec<String> = match std::fs::read_to_string(dir.join(MANIFEST)) {
        Ok(t) => t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect(),
        Err(_) => unpack(PAYLOAD)?.into_iter().map(|e| e.path).collect(),
    };
    let mut folders: Vec<PathBuf> = vec![];
    for rel in &listed {
        // only paths inside the folder (a damaged list never reaches outside it)
        if rel == "uninstall.exe" {
            continue;
        }
        let Some(p) = inside(dir, rel) else { continue };
        let _ = std::fs::remove_file(&p);
        let mut up = p.parent();
        while let Some(f) = up.filter(|f| f.starts_with(dir) && *f != dir) {
            folders.push(f.to_path_buf());
            up = f.parent();
        }
    }
    folders.sort_by_key(|f| std::cmp::Reverse(f.components().count()));
    folders.dedup();
    for f in folders {
        let _ = std::fs::remove_dir(f);
    }
    Ok(())
}

/// The command line the finishing shell runs: wait for the uninstaller to close, delete it,
/// then remove the folder if it is empty.
fn finish_line(dir: &Path) -> String {
    let d = dir.display();
    format!("/C ping -n 3 127.0.0.1 >nul & del /F /Q \"{d}\\uninstall.exe\" & rmdir \"{d}\"")
}

#[cfg(windows)]
mod ui {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IDOK, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OKCANCEL, MB_YESNO, MessageBoxW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn show(text: &str, flags: u32) -> i32 {
        let (t, c) = (wide(text), wide(&format!("{} {}", super::NAME, super::VERSION)));
        // SAFETY: both strings are NUL-terminated UTF-16 buffers that outlive the call, and a
        // null owner window is allowed.
        unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), flags) }
    }

    pub fn ask(text: &str) -> bool {
        show(text, MB_OKCANCEL | MB_ICONQUESTION) == IDOK
    }
    pub fn yes(text: &str) -> bool {
        show(text, MB_YESNO | MB_ICONQUESTION) == IDYES
    }
    pub fn info(text: &str) {
        show(text, MB_ICONINFORMATION);
    }
    pub fn error(text: &str) {
        show(text, MB_ICONERROR);
    }
}

#[cfg(not(windows))]
mod ui {
    pub fn ask(text: &str) -> bool {
        eprintln!("{text}");
        true
    }
    pub fn yes(_text: &str) -> bool {
        false
    }
    pub fn info(text: &str) {
        eprintln!("{text}");
    }
    pub fn error(text: &str) {
        eprintln!("error: {text}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quiet = args.iter().any(|a| a == "--quiet");
    let mut custom = args.iter().position(|a| a == "--dir").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    // an uninstall started without --dir removes the copy it belongs to: its own folder (161)
    if custom.is_none() && args.iter().any(|a| a == "--uninstall") {
        custom = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf))
            .filter(|d| d.join("audiocraft.exe").exists());
    }
    let Some(dir) = custom.or_else(default_dir) else {
        ui::error("Your user folder (LOCALAPPDATA) is not set, so there is nowhere to install AudioCraft.");
        std::process::exit(1);
    };
    if args.iter().any(|a| a == "--files-only") {
        // a check of the installer: only the files, into --dir; no shortcuts, no Settings entry
        let result = unpack(PAYLOAD).and_then(|entries| {
            for e in &entries {
                let to = dir.join(e.path.replace('/', "\\"));
                if let Some(p) = to.parent() {
                    std::fs::create_dir_all(p).map_err(|err| err.to_string())?;
                }
                std::fs::write(&to, &e.data).map_err(|err| err.to_string())?;
            }
            Ok(entries.len())
        });
        match result {
            Ok(n) => println!("{n} files written to {}", dir.display()),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    // started with a file (Windows "Open with" this installer, or a file dropped on it): open
    // the file in the installed AudioCraft instead of installing again
    let file = args.iter().find(|a| !a.starts_with("--") && Path::new(a.as_str()).is_file()).cloned();
    if let Some(f) = &file {
        let exe = dir.join("audiocraft.exe");
        if exe.is_file() {
            if let Err(e) = Command::new(&exe).arg(f).current_dir(&dir).spawn() {
                ui::error(&format!("AudioCraft could not be started to open {f}.\n\n{e}"));
                std::process::exit(1);
            }
            return;
        }
    }
    if args.iter().any(|a| a == "--uninstall") {
        if !quiet && !ui::ask(&format!("Remove AudioCraft from this computer?\n\n{}\n\nYour own audio files and sessions stay where they are.", dir.display())) {
            return;
        }
        match uninstall(&dir) {
            Ok(()) => {
                if !quiet {
                    ui::info("AudioCraft was removed.");
                }
            }
            Err(e) => {
                ui::error(&e);
                std::process::exit(1);
            }
        }
        return;
    }
    if !quiet
        && !ui::ask(&format!(
            "Install AudioCraft {VERSION}?\n\nIt goes into\n{}\nfor your user only (no administrator rights needed), with a Start menu entry and a desktop shortcut.\n\nAn earlier AudioCraft there is replaced; your settings and files are kept.",
            dir.display()
        ))
    {
        return;
    }
    match install(&dir, true) {
        Ok(exe) if file.is_some() => {
            // installed to open a file: open it now
            let _ = Command::new(&exe).args(file.iter()).current_dir(&dir).spawn();
        }
        Ok(exe) => {
            if !quiet && ui::yes("AudioCraft is installed.\n\nIt is in the Start menu and on the desktop, and Settings > Apps can uninstall it.\n\nStart AudioCraft now?") {
                let _ = Command::new(&exe).current_dir(&dir).spawn();
            }
        }
        Err(e) => {
            ui::error(&format!("AudioCraft could not be installed.\n\n{e}"));
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// REVIEW item 162: PowerShell, reg and cmd are run from the system folder, never found
    /// by name (a planted copy beside the installer would win).
    #[cfg(windows)]
    #[test]
    fn item162_system_tools_come_from_the_system_folder() {
        for name in ["reg.exe", "cmd.exe", r"WindowsPowerShell\v1.0\powershell.exe"] {
            let p = system_program(name);
            assert!(p.is_absolute(), "{}", p.display());
            assert!(p.is_file(), "{}", p.display());
            assert!(p.parent().unwrap().to_string_lossy().to_ascii_lowercase().contains("system32"), "{}", p.display());
        }
    }

    fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut p = Vec::new();
        for (name, data) in files {
            let packed = miniz_oxide::deflate::compress_to_vec(data, 6);
            p.extend_from_slice(&(name.len() as u16).to_le_bytes());
            p.extend_from_slice(name.as_bytes());
            p.extend_from_slice(&(data.len() as u64).to_le_bytes());
            p.extend_from_slice(&(packed.len() as u64).to_le_bytes());
            p.extend_from_slice(&packed);
        }
        p
    }

    #[test]
    fn the_payload_unpacks_to_the_same_files() {
        let big: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        let p = pack(&[("audiocraft.exe", &big), ("licenses/LICENSE.txt", b"MIT")]);
        let e = unpack(&p).expect("it unpacks");
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].path, "audiocraft.exe");
        assert_eq!(e[0].data, big);
        assert_eq!(e[1].data, b"MIT");
    }

    #[test]
    fn a_damaged_or_escaping_payload_is_refused() {
        let p = pack(&[("audiocraft.exe", b"abc")]);
        assert!(unpack(&p[..p.len() - 1]).is_err(), "cut short");
        assert!(unpack(&pack(&[("../evil.exe", b"x")])).is_err(), "outside the folder");
        assert!(unpack(&pack(&[("C:/evil.exe", b"x")])).is_err(), "another drive");
    }

    #[test]
    fn uninstalling_removes_only_what_was_installed() {
        // REVIEW items 160, 161: a person's own session in the folder stays, and so does the folder
        let dir = std::env::temp_dir().join(format!("ac_uninstall_test_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("docs")).expect("folder");
        std::fs::write(dir.join("audiocraft.exe"), b"exe").expect("write");
        std::fs::write(dir.join("docs").join("README.md"), b"read me").expect("write");
        std::fs::write(dir.join("my.sesx"), b"mine").expect("write");
        std::fs::write(dir.join(MANIFEST), "audiocraft.exe\ndocs/README.md\nuninstall.exe\n../outside.txt").expect("write");
        remove_installed(&dir).expect("removed");
        assert!(!dir.join("audiocraft.exe").exists() && !dir.join("docs").exists());
        assert!(dir.join("my.sesx").exists(), "the person's file stays");
        let line = finish_line(&dir);
        assert!(line.contains(&format!("rmdir \"{}\"", dir.display())) && !line.contains("/S"), "{line}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// REVIEW item 313: root- or drive-relative lines, `..` and empty lines reach nothing.
    #[test]
    fn a_damaged_list_never_leaves_the_folder() {
        let dir = Path::new("inst");
        assert_eq!(inside(dir, "docs/README.md"), Some(dir.join("docs/README.md")));
        // a backslash separates only on Windows (elsewhere it is part of a name)
        #[cfg(windows)]
        assert_eq!(inside(dir, "\\Users\\me\\song.sesx"), None);
        for bad in ["/Users/me/song.sesx", "D:x", "C:/x", "../x", "docs/../../x", ""] {
            assert_eq!(inside(dir, bad), None, "{bad}");
        }
    }

    /// REVIEW item 314: the stored folder reads back as itself, a trailing backslash too.
    #[test]
    fn the_stored_folder_reads_back() {
        // Windows' rule for a quoted argument: 2n backslashes and a quote are n backslashes and
        // the end; 2n+1 are n and a literal quote
        fn read_back(q: &str) -> String {
            let mut out = String::new();
            let mut slashes = 0;
            for ch in q.chars().skip(1) {
                match ch {
                    '\\' => slashes += 1,
                    '"' if slashes % 2 == 0 => {
                        out.push_str(&"\\".repeat(slashes / 2));
                        return out;
                    }
                    '"' => {
                        out.push_str(&"\\".repeat(slashes / 2));
                        out.push('"');
                        slashes = 0;
                    }
                    c => {
                        out.push_str(&"\\".repeat(slashes));
                        slashes = 0;
                        out.push(c);
                    }
                }
            }
            out
        }
        for d in ["C:\\Apps\\AudioCraft\\", "C:\\Apps\\AudioCraft", "C:\\"] {
            assert_eq!(read_back(&arg_quote(d)), d);
        }
    }

    #[test]
    fn installing_writes_the_files_into_the_folder() {
        // the files part of an install (shortcuts and registry are left to the real run)
        let dir = std::env::temp_dir().join(format!("ac_setup_test_{}", std::process::id()));
        let e = unpack(&pack(&[("audiocraft.exe", b"exe"), ("docs/README.md", b"read me")])).expect("unpacks");
        // the function install() uses (REVIEW item 173)
        write_files(&dir, &e).expect("written");
        assert_eq!(std::fs::read(dir.join("docs").join("README.md")).expect("written"), b"read me");
        let list = std::fs::read_to_string(dir.join(MANIFEST)).expect("the list of installed files");
        assert!(list.contains("docs/README.md") && list.contains("uninstall.exe"), "{list}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
