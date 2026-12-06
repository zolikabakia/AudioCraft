//! Double-clicking AudioCraft's files: Windows opens a file type with the program the person
//! once chose ("Open with"), by the command kept under that program's name. When that program
//! moves (a new build, a new install, the project folder renamed) or was the installer, a
//! double-click opens nothing, or the installer. So AudioCraft, each time it starts, points
//! those commands at itself:
//!
//! - `Applications\<its file name>` (what an "Open with" choice of it names), with the file
//!   types it opens;
//! - a program id `AudioCraft.Session` for sessions, offered for `.acsession` and `.sesx` in
//!   "Open with", and the default for `.acsession` (AudioCraft's own type) when nothing else
//!   claimed it;
//! - an "Open with" choice of an AudioCraft installer (`AudioCraft-…-setup.exe`) opens the file
//!   in AudioCraft instead of starting the installer.
//!
//! Only the person's own settings (HKEY_CURRENT_USER\Software\Classes) are written, and only
//! values that differ. Windows keeps which program a person chose for a type hash-protected;
//! that choice is never touched (the person makes it in "Open with" > "Always").

// The registry writing is Windows only; the pure list below is kept on every system so its
// tests run everywhere (elsewhere only the tests use it).
#![cfg_attr(not(windows), allow(dead_code))]

use std::path::Path;

/// The program id AudioCraft's sessions open with.
pub const PROGID: &str = "AudioCraft.Session";

/// The session types AudioCraft opens.
pub const SESSION_EXTS: [&str; 2] = [".acsession", ".sesx"];

/// Audio types listed for AudioCraft under "Open with" (never made the default).
pub const AUDIO_EXTS: [&str; 7] = [".wav", ".flac", ".mp3", ".ogg", ".aif", ".aiff", ".m4a"];

/// One value to keep: (key under HKCU\Software\Classes, value name ("" the default), data).
pub type Entry = (String, String, String);

/// The command that opens a file with `exe`.
pub fn open_command(exe: &Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}

/// Every value AudioCraft keeps for `exe` (a pure list, so it can be checked anywhere).
pub fn entries(exe: &Path) -> Vec<Entry> {
    let cmd = open_command(exe);
    let name = exe
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "audiocraft.exe".into());
    let app = format!(r"Applications\{name}");
    let e = |k: &str, v: &str, d: &str| (k.to_string(), v.to_string(), d.to_string());
    let mut v = vec![
        e(&format!(r"{app}\shell\open\command"), "", &cmd),
        e(&app, "FriendlyAppName", "AudioCraft"),
        e(PROGID, "", "AudioCraft Session"),
        e(&format!(r"{PROGID}\DefaultIcon"), "", &format!("\"{}\",0", exe.display())),
        e(&format!(r"{PROGID}\shell\open\command"), "", &cmd),
    ];
    for x in SESSION_EXTS.iter().chain(AUDIO_EXTS.iter()) {
        v.push(e(&format!(r"{app}\SupportedTypes"), x, ""));
    }
    for x in SESSION_EXTS {
        v.push(e(&format!(r"{x}\OpenWithProgids"), PROGID, ""));
    }
    v
}

/// Whether `.acsession`'s default program id may be set to AudioCraft's: none yet, or one
/// Windows made up itself for an "Open with" choice (`acsession_auto_file`).
pub fn may_claim_default(current: Option<&str>) -> bool {
    match current.map(str::trim) {
        None | Some("") => true,
        Some(c) => c.eq_ignore_ascii_case(PROGID) || c.to_ascii_lowercase().ends_with("_auto_file"),
    }
}

/// An "Open with" entry Windows made for an AudioCraft installer.
pub fn is_installer_app(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    k.starts_with("audiocraft") && k.ends_with("-setup.exe")
}

/// Point the open commands at `exe`. Returns how many values changed.
#[cfg(windows)]
pub fn register(exe: &Path) -> Result<usize, String> {
    let mut changed = 0;
    for (k, v, d) in entries(exe) {
        if reg::set(&k, &v, &d)? {
            changed += 1;
        }
    }
    let cur = reg::get(".acsession", "");
    if may_claim_default(cur.as_deref()) && reg::set(".acsession", "", PROGID)? {
        changed += 1;
    }
    // an installer chosen to open sessions: its "Open with" command opens them in AudioCraft
    let cmd = open_command(exe);
    for k in reg::subkeys("Applications").into_iter().filter(|k| is_installer_app(k)) {
        if reg::set(&format!(r"Applications\{k}\shell\open\command"), "", &cmd)? {
            changed += 1;
        }
    }
    if changed > 0 {
        reg::notify();
    }
    Ok(changed)
}

#[cfg(not(windows))]
pub fn register(_exe: &Path) -> Result<usize, String> {
    Ok(0)
}

/// Keep the open commands pointing at the running AudioCraft (on start-up, on its own thread:
/// it never delays the window). Not in tests, screenshots or command-line runs.
pub fn register_current() {
    if cfg!(test) || !cfg!(windows) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let _ = std::thread::Builder::new().name("file-types".into()).spawn(move || {
        let _ = register(&exe);
    });
}

#[cfg(windows)]
mod reg {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey,
        RegCreateKeyExW, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn classes(key: &str) -> Vec<u16> {
        wide(&format!(r"Software\Classes\{key}"))
    }

    /// A string value under HKCU\Software\Classes\`key` (`name` "" is the default value).
    pub fn get(key: &str, name: &str) -> Option<String> {
        let k = classes(key);
        let n = wide(name);
        let mut buf = vec![0u16; 2048];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: the key and value names are NUL-terminated; the buffer and its byte size match
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                k.as_ptr(),
                if name.is_empty() { std::ptr::null() } else { n.as_ptr() },
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if r != ERROR_SUCCESS {
            return None;
        }
        let len = (size as usize / 2).min(buf.len());
        let s = String::from_utf16_lossy(&buf[..len]);
        Some(s.trim_end_matches('\0').to_string())
    }

    /// Set a string value when it differs. Returns whether it changed.
    pub fn set(key: &str, name: &str, data: &str) -> Result<bool, String> {
        if get(key, name).as_deref() == Some(data) {
            return Ok(false);
        }
        let k = classes(key);
        let mut h: HKEY = std::ptr::null_mut();
        // SAFETY: a NUL-terminated key name; `h` receives the opened key
        let r = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                k.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_READ | KEY_WRITE,
                std::ptr::null(),
                &mut h,
                std::ptr::null_mut(),
            )
        };
        if r != ERROR_SUCCESS {
            return Err(format!("could not open {key} ({r})"));
        }
        let n = wide(name);
        let d = wide(data);
        // SAFETY: `h` is open; the data is NUL-terminated UTF-16 of the given byte length
        let r = unsafe {
            RegSetValueExW(
                h,
                if name.is_empty() { std::ptr::null() } else { n.as_ptr() },
                0,
                REG_SZ,
                d.as_ptr().cast(),
                (d.len() * 2) as u32,
            )
        };
        // SAFETY: `h` was opened above
        unsafe { RegCloseKey(h) };
        if r != ERROR_SUCCESS {
            return Err(format!("could not write {key} ({r})"));
        }
        Ok(true)
    }

    /// The names of the keys under HKCU\Software\Classes\`key`.
    pub fn subkeys(key: &str) -> Vec<String> {
        let k = classes(key);
        let mut h: HKEY = std::ptr::null_mut();
        // SAFETY: a NUL-terminated key name; `h` receives the opened key
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, k.as_ptr(), 0, KEY_READ, &mut h) } != ERROR_SUCCESS {
            return vec![];
        }
        let mut out = vec![];
        for i in 0..100_000u32 {
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            // SAFETY: `h` is open; `buf` holds `len` characters
            let r = unsafe {
                RegEnumKeyExW(
                    h,
                    i,
                    buf.as_mut_ptr(),
                    &mut len,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if r != ERROR_SUCCESS {
                break;
            }
            out.push(String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())]));
        }
        // SAFETY: `h` was opened above
        unsafe { RegCloseKey(h) };
        out
    }

    /// Tell Explorer the file types changed (icons and "Open with" refresh).
    pub fn notify() {
        // SHCNE_ASSOCCHANGED, SHCNF_IDLIST
        // SAFETY: no item pointers are passed with this event
        unsafe { windows_sys::Win32::UI::Shell::SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Windows names and registry keys (REVIEW item 4): the module only acts there
    #[cfg(windows)]
    #[test]
    fn the_open_commands_name_the_running_program() {
        let exe = std::path::PathBuf::from(r"C:\Users\x\AppData\Local\Programs\AudioCraft\audiocraft.exe");
        let e = entries(&exe);
        let cmd = r#""C:\Users\x\AppData\Local\Programs\AudioCraft\audiocraft.exe" "%1""#;
        assert!(e.contains(&(r"Applications\audiocraft.exe\shell\open\command".into(), "".into(), cmd.into())));
        assert!(e.contains(&(r"AudioCraft.Session\shell\open\command".into(), "".into(), cmd.into())));
        assert!(e.contains(&(r".sesx\OpenWithProgids".into(), PROGID.into(), "".into())));
        assert!(e.contains(&(r"Applications\audiocraft.exe\SupportedTypes".into(), ".acsession".into(), "".into())));
        // audio types are only offered, never claimed
        assert!(!e.iter().any(|(k, _, _)| k.starts_with(".wav")));
    }

    #[test]
    fn only_an_unclaimed_or_windows_made_default_is_taken() {
        assert!(may_claim_default(None));
        assert!(may_claim_default(Some("")));
        assert!(may_claim_default(Some("acsession_auto_file")));
        assert!(may_claim_default(Some(PROGID)));
        assert!(!may_claim_default(Some("SomeOtherApp.Session")));
    }

    #[test]
    fn an_installer_chosen_to_open_files_is_recognised() {
        assert!(is_installer_app("AudioCraft-0.10.0-setup.exe"));
        assert!(is_installer_app("audiocraft-1.2.3-setup.exe"));
        assert!(!is_installer_app("audiocraft.exe"));
        assert!(!is_installer_app("OtherApp-setup.exe"));
    }
}
