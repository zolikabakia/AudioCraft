//! Starting other programs: the operating system's own (by their full path, never a copy
//! beside AudioCraft or in the working folder), without a console window. AudioCraft itself
//! reads every format through CraftLibs; these start PowerShell (speech), the system's file
//! opener, curl and tar (the converter's download) and the FFmpeg the converter runs.

use std::path::PathBuf;
use std::process::{Command, Stdio};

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

/// Folders searched for a system program: PATH, then on macOS Homebrew's folders (Apple
/// silicon and Intel), because an app started from Finder gets a PATH without them.
#[cfg_attr(windows, allow(dead_code))]
fn system_dirs(os: &str, path: Option<&std::ffi::OsStr>) -> Vec<PathBuf> {
    // only absolute entries: an empty or relative one (a trailing ';') would be the working
    // folder, where a planted program would run (REVIEW item 65)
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
        system_program_in(name, std::env::var_os("PATH").as_deref())
    }
}

/// [`system_program`] with the PATH given. One that others could have put there is passed
/// over, as an FFmpeg is (FIXED #377; ISSUES #674: a group-writable /usr/local/bin's tar ran on
/// the verified archive).
#[cfg(not(windows))]
pub fn system_program_in(name: &str, path: Option<&std::ffi::OsStr>) -> PathBuf {
    system_dirs(std::env::consts::OS, path)
        .into_iter()
        .map(|d| d.join(name))
        .find(|p| p.is_file() && crate::ffmpeg::trusted(p))
        .unwrap_or_else(|| PathBuf::from("/usr/bin").join(name))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A program started from Finder gets a PATH without Homebrew's folders: they are searched
    /// on macOS, and only there; a relative PATH entry (the working folder) never is (REVIEW
    /// item 65).
    #[test]
    fn macos_also_looks_in_the_homebrew_folders() {
        let dirs = system_dirs("macos", Some(std::ffi::OsStr::new("/usr/bin")));
        assert_eq!(dirs.first(), Some(&PathBuf::from("/usr/bin")));
        assert!(system_dirs("macos", None).contains(&PathBuf::from("/opt/homebrew/bin")));
        // and both Homebrew folders when a PATH is given too (ISSUES #682)
        for d in ["/opt/homebrew/bin", "/usr/local/bin"] {
            assert!(dirs.contains(&PathBuf::from(d)), "{d}: {dirs:?}");
        }
        assert!(system_dirs("linux", None).is_empty());
        assert!(system_dirs("windows", None).is_empty());
        let sep = if cfg!(windows) { ";" } else { ":" };
        let dirs = system_dirs_for_test("linux", &format!("relative{sep}/usr/bin"));
        assert!(!dirs.contains(&PathBuf::from("relative")), "{dirs:?}");
    }

    /// ISSUES #674: a program in a PATH folder others can write to is passed over for the next
    /// folder's (nothing is run).
    #[cfg(unix)]
    #[test]
    fn issue674_an_open_path_folder_is_passed_over() {
        use std::os::unix::fs::PermissionsExt as _;
        let d = crate::ffmpeg::private_test_dir("issue674");
        let (open, closed) = (d.join("open"), d.join("closed"));
        for (f, mode) in [(&open, 0o777), (&closed, 0o755)] {
            std::fs::create_dir_all(f).unwrap();
            let p = f.join("ac-tool");
            std::fs::write(&p, b"#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            std::fs::set_permissions(f, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let path = std::env::join_paths([&open, &closed]).unwrap();
        assert_eq!(system_program_in("ac-tool", Some(&path)), closed.join("ac-tool"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
