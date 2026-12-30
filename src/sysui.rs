//! The operating system's own windows: file dialogs and the file browser / default app.
//! Every such call goes through here, so tests (which drive the whole app, command by
//! command) never block on a native dialog or start another program.

use std::path::{Path, PathBuf};

#[cfg(test)]
thread_local! {
    /// For tests: what the next dialog that opens several files answers on this thread.
    pub static PICKED: std::cell::RefCell<Option<Vec<PathBuf>>> = const { std::cell::RefCell::new(None) };
}

/// The native file dialogs, answered with "cancel" in tests (`PICKED`).
pub trait Ask {
    fn ask_file(self) -> Option<PathBuf>;
    fn ask_files(self) -> Option<Vec<PathBuf>>;
    fn ask_save(self) -> Option<PathBuf>;
    fn ask_folder(self) -> Option<PathBuf>;
}

impl Ask for rfd::FileDialog {
    fn ask_file(self) -> Option<PathBuf> {
        if cfg!(test) { None } else { self.pick_file() }
    }
    fn ask_files(self) -> Option<Vec<PathBuf>> {
        #[cfg(test)]
        return PICKED.take();
        #[cfg(not(test))]
        self.pick_files()
    }
    fn ask_save(self) -> Option<PathBuf> {
        if cfg!(test) { None } else { self.save_file() }
    }
    fn ask_folder(self) -> Option<PathBuf> {
        if cfg!(test) { None } else { self.pick_folder() }
    }
}

/// Start the system's opener, by its full path (never a copy beside AudioCraft; REVIEW item
/// 264): on Windows `explorer.exe` from the Windows folder with `windows_raw` as its exact
/// command line (Explorer reads its own quoting, not the usual one), `/usr/bin/open` on macOS,
/// `xdg-open` from an absolute PATH folder elsewhere.
fn launch(windows_raw: std::ffi::OsString, macos: Vec<std::ffi::OsString>, other: Vec<std::ffi::OsString>) -> std::io::Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        let _ = (macos, other);
        let windows_dir = crate::programs::system_folder().parent().map(Path::to_path_buf).unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
        std::process::Command::new(windows_dir.join("explorer.exe")).raw_arg(windows_raw).spawn().map(|_| ())
    }
    #[cfg(not(windows))]
    {
        let _ = windows_raw;
        let (prog, args) = if cfg!(target_os = "macos") {
            (std::path::PathBuf::from("/usr/bin/open"), macos)
        } else {
            (crate::programs::system_program("xdg-open"), other)
        };
        std::process::Command::new(prog).args(args).spawn().map(|_| ())
    }
}

/// Explorer's command line that selects `p`: the path in quotes after `/select,`, so a space or
/// a comma in it never splits it. The path goes as it is, never as text made from it (a name
/// that is no valid Unicode came back changed; REVIEW item 11).
pub fn reveal_arg(p: &Path) -> std::ffi::OsString {
    let mut s = std::ffi::OsString::from("/select,\"");
    s.push(p.as_os_str());
    s.push("\"");
    s
}

/// `p` in double quotes, as it is.
fn quoted(p: &Path) -> std::ffi::OsString {
    let mut s = std::ffi::OsString::from("\"");
    s.push(p.as_os_str());
    s.push("\"");
    s
}

/// Open a file (or folder) with the operating system's default application.
pub fn open_external(p: &Path) -> std::io::Result<()> {
    let s = p.as_os_str().to_os_string();
    launch(quoted(p), vec![s.clone()], vec![s])
}

/// Show a file in the system's file browser (its folder, on systems that cannot select it).
pub fn reveal(p: &Path) -> std::io::Result<()> {
    let s = p.as_os_str().to_os_string();
    let dir = p.parent().unwrap_or(p).as_os_str().to_os_string();
    launch(reveal_arg(p), vec!["-R".into(), s], vec![dir])
}
