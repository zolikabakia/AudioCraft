//! The Console (Window > Console): everything AudioCraft reports, in one place. The status bar's
//! messages, the message boxes, the AI assistants' activity and all the program writes to its
//! error output (warnings, a plug-in's complaints, a crash's report) are kept here, the newest
//! `KEEP` lines. With "Save to a log file" on, each line is also written to a daily file in the
//! settings folder's `Logs` folder (flushed line by line, so a crash keeps its report).

use std::collections::VecDeque;
use std::io::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Lines kept in memory.
pub const KEEP: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        }
    }
}

/// One line of the console.
#[derive(Clone, Debug)]
pub struct Line {
    /// hh:mm:ss (UTC).
    pub time: String,
    pub level: Level,
    /// Where it came from: "status", "message", "assistant", "output"...
    pub source: &'static str,
    pub text: String,
}

impl Line {
    /// The line as it is shown, copied and saved.
    pub fn render(&self) -> String {
        format!("{} {:<5} [{}] {}", self.time, self.level.name(), self.source, self.text)
    }
}

static LINES: Mutex<VecDeque<Line>> = Mutex::new(VecDeque::new());
/// How many lines were ever added (the window repaints when it moves).
static ADDED: AtomicU64 = AtomicU64::new(0);
static TO_FILE: AtomicBool = AtomicBool::new(false);
/// The open log file and the day it is for.
static FILE: Mutex<Option<(String, std::fs::File)>> = Mutex::new(None);
/// The last status bar message noted (it is noted once, not every frame).
static LAST_STATUS: Mutex<String> = Mutex::new(String::new());

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Seconds since 1970 (0 if the clock is before it).
fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// hh:mm:ss of `secs` (UTC).
fn clock(secs: u64) -> String {
    let d = secs % 86_400;
    format!("{:02}:{:02}:{:02}", d / 3600, d / 60 % 60, d % 60)
}

/// yyyy-mm-dd of `secs` (UTC; the civil date from the day count).
pub fn date(secs: u64) -> String {
    let days = (secs / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Add a line (any thread). Text over several lines is kept as one line each.
pub fn log(level: Level, source: &'static str, text: &str) {
    let secs = now_secs();
    let time = clock(secs);
    let mut lines: Vec<Line> = text
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .map(|l| Line { time: time.clone(), level, source, text: l.chars().take(4000).collect() })
        .collect();
    if lines.is_empty() {
        return;
    }
    if TO_FILE.load(Ordering::Relaxed) {
        write_file(secs, &lines);
    }
    let mut all = lock(&LINES);
    for l in lines.drain(..) {
        if all.len() >= KEEP {
            all.pop_front();
        }
        all.push_back(l);
        ADDED.fetch_add(1, Ordering::Relaxed);
    }
}

/// The lines kept, oldest first.
pub fn lines() -> Vec<Line> {
    lock(&LINES).iter().cloned().collect()
}

/// How many lines were ever added (changes whenever one comes).
pub fn added() -> u64 {
    ADDED.load(Ordering::Relaxed)
}

/// Forget the lines kept (the log file keeps what it has).
pub fn clear() {
    lock(&LINES).clear();
}

/// The status bar's message, noted once each time it changes.
pub fn note_status(status: &str) {
    let mut last = lock(&LAST_STATUS);
    if *last != status {
        last.clear();
        last.push_str(status);
        drop(last);
        log(Level::Info, "status", status);
    }
}

/// The folder log files go to.
pub fn log_folder() -> Option<std::path::PathBuf> {
    Some(crate::prefs::config_dir()?.join("Logs"))
}

/// Save to a log file on or off (Preferences, the Console's own switch).
pub fn set_log_to_file(on: bool) {
    if TO_FILE.swap(on, Ordering::Relaxed) && !on {
        *lock(&FILE) = None;
    }
}

/// Append `lines` to today's log file (opened, or made, the first time each day).
fn write_file(secs: u64, lines: &[Line]) {
    let day = date(secs);
    let mut f = lock(&FILE);
    if f.as_ref().is_none_or(|(d, _)| *d != day) {
        *f = log_folder().and_then(|dir| {
            std::fs::create_dir_all(&dir).ok()?;
            let p = dir.join(format!("audiocraft-{day}.log"));
            std::fs::OpenOptions::new().create(true).append(true).open(p).ok().map(|file| (day.clone(), file))
        });
    }
    if let Some((_, file)) = f.as_mut() {
        for l in lines {
            let _ = writeln!(file, "{} {}", day, l.render());
        }
        let _ = file.flush();
    }
}

/// Send what the program writes to its error output into the console from now on (the window
/// only: the command-line modes keep theirs). A terminal that started AudioCraft still shows
/// it. Lines with "error" or "panicked" in them are errors, the rest warnings.
pub fn capture_error_output() {
    let Ok((reader, writer)) = std::io::pipe() else {
        return;
    };
    let original = match redirect(&writer) {
        Some(o) => o,
        None => return,
    };
    // the write end stays open for good: it is the program's error output now
    std::mem::forget(writer);
    let _ = std::thread::Builder::new().name("console-output".into()).spawn(move || {
        use std::io::BufRead as _;
        let mut original = original;
        let mut r = std::io::BufReader::new(reader);
        let mut line = String::new();
        loop {
            line.clear();
            match r.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if let Some(o) = original.as_mut() {
                        let _ = o.write_all(line.as_bytes());
                    }
                    let low = line.to_ascii_lowercase();
                    let level = if low.contains("error") || low.contains("panicked") { Level::Error } else { Level::Warn };
                    log(level, "output", &line);
                }
            }
        }
    });
}

/// Point the error output at `writer`; the original one (a terminal), if there was one.
#[cfg(windows)]
fn redirect(writer: &std::io::PipeWriter) -> Option<Option<std::fs::File>> {
    use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _};
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, SetStdHandle};
    // SAFETY: plain calls; the handle given is the pipe's, kept open for good by the caller
    unsafe {
        let old = GetStdHandle(STD_ERROR_HANDLE);
        if SetStdHandle(STD_ERROR_HANDLE, writer.as_raw_handle() as _) == 0 {
            return None;
        }
        let original = (!old.is_null() && old != INVALID_HANDLE_VALUE).then(|| std::fs::File::from_raw_handle(old as _));
        Some(original)
    }
}

#[cfg(unix)]
fn redirect(writer: &std::io::PipeWriter) -> Option<Option<std::fs::File>> {
    use std::os::fd::{AsRawFd as _, FromRawFd as _};
    // SAFETY: plain descriptor calls; fd 2 then refers to the pipe, kept open by the caller
    unsafe {
        let old = libc::dup(2);
        if libc::dup2(writer.as_raw_fd(), 2) < 0 {
            if old >= 0 {
                libc::close(old);
            }
            return None;
        }
        Some((old >= 0).then(|| std::fs::File::from_raw_fd(old)))
    }
}

#[cfg(not(any(windows, unix)))]
fn redirect(_writer: &std::io::PipeWriter) -> Option<Option<std::fs::File>> {
    None
}

impl crate::app::App {
    /// The Console window (Window > Console), while `panels.console` is on.
    pub fn console_window(&mut self, ctx: &egui::Context) {
        if !self.panels.console {
            return;
        }
        let mut open = true;
        let mut shut = false;
        let mut to_file = self.prefs.log_to_file;
        egui::Window::new("Console")
            .id(egui::Id::unique("console_window"))
            .open(&mut open)
            .default_size([720.0, 320.0])
            .resizable(true)
            .title_bar(false)
            .frame(crate::cw::window_frame(ctx))
            .show(ctx, |ui| {
                if crate::cw::window_header(ui, "Console", true) {
                    shut = true;
                }
                let lines = lines();
                ui.horizontal(|ui| {
                    ui.add_sized(
                        egui::vec2(200.0, 22.0),
                        egui::TextEdit::singleline(&mut self.extra.console_filter).hint_text("Filter"),
                    );
                    ui.checkbox(&mut self.extra.console_errors_only, "Warnings and errors only");
                    if crate::cw::button(ui, "Clear").on_hover_text("Forget the lines shown (a log file keeps them)").clicked() {
                        clear();
                    }
                    if crate::cw::button(ui, "Copy").on_hover_text("Copy every line shown").clicked() {
                        let text: Vec<String> = lines.iter().filter(|l| self.console_shows(l)).map(Line::render).collect();
                        ui.ctx().copy_text(text.join("\n"));
                    }
                    if crate::cw::button(ui, "Save As...").on_hover_text("Save every line kept to a text file").clicked() {
                        self.console_save_as(&lines);
                    }
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut to_file, "Save to a log file")
                        .on_hover_text("Write every line to a file of the day in the settings folder's Logs folder (kept between runs)");
                    if let Some(dir) = log_folder() {
                        if crate::cw::button(ui, "Open Log Folder").clicked() {
                            let _ = std::fs::create_dir_all(&dir);
                            if let Err(e) = crate::sysui::reveal(&dir) {
                                log(Level::Warn, "console", &format!("Could not open {}: {e}", dir.display()));
                            }
                        }
                        crate::cw::text_as(ui, dir.display().to_string(), crate::cw::Look::new().caption().muted());
                    }
                });
                ui.separator();
                let shown: Vec<&Line> = lines.iter().filter(|l| self.console_shows(l)).collect();
                egui::ScrollArea::vertical()
                    .id_salt("console_lines")
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show_rows(ui, 16.0, shown.len(), |ui, rows| {
                        for l in &shown[rows] {
                            let col = match l.level {
                                Level::Info => crate::theme::text(),
                                Level::Warn => crate::theme::warn(),
                                Level::Error => crate::theme::danger(),
                            };
                            ui.add(egui::Label::new(egui::RichText::new(l.render()).monospace().color(col)).truncate());
                        }
                    });
            });
        if shut {
            open = false;
        }
        self.panels.console = open;
        if to_file != self.prefs.log_to_file {
            self.prefs.log_to_file = to_file;
            set_log_to_file(to_file);
            crate::prefs::save(&self.prefs);
            log(Level::Info, "console", if to_file { "Saving to a log file" } else { "No longer saving to a log file" });
        }
        // new lines show as they come
        if self.extra.console_seen != added() {
            self.extra.console_seen = added();
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }

    fn console_shows(&self, l: &Line) -> bool {
        (!self.extra.console_errors_only || l.level != Level::Info)
            && (self.extra.console_filter.is_empty()
                || l.render().to_lowercase().contains(&self.extra.console_filter.to_lowercase()))
    }

    fn console_save_as(&mut self, lines: &[Line]) {
        let name = format!("audiocraft-console-{}.txt", date(now_secs()));
        use crate::sysui::Ask as _;
        let Some(p) = rfd::FileDialog::new().add_filter("Text", &["txt", "log"]).set_file_name(name).ask_save() else {
            return;
        };
        let text: String = lines.iter().map(|l| l.render() + "\n").collect();
        match crate::audio::write_atomic(&p, text.as_bytes()) {
            Ok(()) => self.status = format!("Console saved to {}", p.display()),
            Err(e) => self.message("Could not save the console", &e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_lines() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(951_782_400), "2000-02-29");
        assert_eq!(date(1_796_947_200), "2026-12-11");
        assert_eq!(clock(3_661), "01:01:01");
    }
}
