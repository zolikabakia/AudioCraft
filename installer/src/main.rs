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
    let ok = hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]))
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok { Ok(()) } else { Err(format!("could not make the shortcut {}", link.display())) }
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
    hidden(Command::new("reg").args(["add", UNINSTALL_KEY, "/v", name, "/t", kind, "/d", value, "/f"]))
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

/// Install: write the files, copy the installer in as the uninstaller, make the shortcuts and
/// register AudioCraft with Windows. Returns the program's path.
fn install(dir: &Path, desktop: bool) -> Result<PathBuf, String> {
    let entries = unpack(PAYLOAD)?;
    if entries.is_empty() {
        return Err("this installer holds no files (it was built without AudioCraft)".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
    for e in &entries {
        let to = dir.join(e.path.replace('/', "\\"));
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p).map_err(|err| format!("could not make {}: {err}", p.display()))?;
        }
        std::fs::write(&to, &e.data).map_err(|err| {
            format!("could not write {}: {err}\n\nIf AudioCraft is open, close it and run the installer again.", to.display())
        })?;
    }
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
        && reg_set("UninstallString", "REG_SZ", &format!("\"{}\" --uninstall", uninstaller.display()))
        && reg_set("QuietUninstallString", "REG_SZ", &format!("\"{}\" --uninstall --quiet", uninstaller.display()))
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
    let _ = hidden(Command::new("reg").args(["delete", UNINSTALL_KEY, "/f"])).status();
    if !dir.join("audiocraft.exe").exists() {
        return Ok(());
    }
    // a program cannot delete its own folder while it runs: a hidden shell waits a moment
    // after it closes, then removes the folder
    let target = dir.display().to_string();
    if target.len() < 10 || !target.to_lowercase().contains("audiocraft") {
        return Err(format!("{target} does not look like AudioCraft's folder; remove it by hand"));
    }
    hidden(Command::new("cmd").args(["/C", &format!("ping -n 3 127.0.0.1 >nul & rmdir /S /Q \"{target}\"")]))
        .spawn()
        .map_err(|e| format!("could not remove {target}: {e}"))?;
    Ok(())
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
    let custom = args.iter().position(|a| a == "--dir").and_then(|i| args.get(i + 1)).map(PathBuf::from);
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
    fn installing_writes_the_files_into_the_folder() {
        // the files part of an install (shortcuts and registry are left to the real run)
        let dir = std::env::temp_dir().join(format!("ac_setup_test_{}", std::process::id()));
        let e = unpack(&pack(&[("audiocraft.exe", b"exe"), ("docs/README.md", b"read me")])).expect("unpacks");
        for x in &e {
            let to = dir.join(&x.path);
            std::fs::create_dir_all(to.parent().expect("a parent")).expect("folder");
            std::fs::write(&to, &x.data).expect("write");
        }
        assert_eq!(std::fs::read(dir.join("docs/README.md")).expect("written"), b"read me");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
