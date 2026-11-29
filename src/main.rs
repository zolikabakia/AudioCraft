#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
//! AudioCraft: an audio editor with waveform editing, multitrack mixing and effects.

mod app;
mod audio;
mod cmenu;
mod commands;
mod compat;
mod craftfx;
mod curves;
mod cw;
mod dialogs;
mod dock;
mod dsp;
mod engine;
mod equi;
mod export;
mod extras;
mod ffmpeg;
mod fft;
mod filecmds;
mod fx2;
mod fx3;
mod fx_ui;
mod icon;
mod imports;
mod keys;
mod lanes;
mod library;
mod layout;
mod lucide;
mod mcp;
mod peakcache;
mod menus;
mod menus_more;
mod panels;
mod par;
mod plugdock;
mod plugins;
mod prefs;
mod prefs_ui;
mod probe;
mod procs;
mod rack;
mod relink;
mod session;
mod sesx;
mod shortcuts;
mod spectral;
mod speech;
mod sysinfo;
mod sysui;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_app;
#[cfg(test)]
mod tests_codec;
#[cfg(test)]
mod tests_dsp_golden;
#[cfg(test)]
mod tests_sesx_golden;
mod theme;
mod tract;
mod tract_ui;
mod ui_multi;
mod ui_wave;
mod video;
mod workflows;
mod workspace;

use std::path::PathBuf;

/// A line to standard output that a closed pipe (`| head`) ends quietly: println! panics there.
macro_rules! out {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($t)*);
    }};
}

const HELP: &str = "AudioCraft - audio editor and multitrack mixer

Usage:
  audiocraft [files...]                      open files in the editor
  audiocraft --version                       print the version (0.MINOR.PATCH, see CHANGELOG.md)
  audiocraft --list-commands                 print every command (id, title, shortcut, doc) as JSON
  audiocraft --craft-theme-json              print the craft-ui theme made from the saved Appearance

  audiocraft --mcp-stdio                     MCP bridge for AI assistants (stdin/stdout) to the running app
  audiocraft --inspect-session FILE.sesx     print what a session imports as (tracks, clips, fades, effects)
  audiocraft --batch IN --do STEP [--do STEP...] [--out OUT.wav]
                                             process a file without opening a window
  audiocraft --screenshot OUT.png [--demo] [--multitrack | --mixer | --spectral]
                                             [--fxshot EFFECT] [--shot-dialog file|session|close|prefs|color|noise|gain|convert|silence|interpret|rename|message|fade|tone|stretch|noisered|split|envelope|workspaces|about|shortcuts|export|doppler|plugins|speech|batch|compat] [--autoshot]
                                             open a panel or dialog (diagnostic);
                                             --autoshot opens volume automation lanes for the shot

Batch steps:";

/// The `--help` text (with the version and the batch steps) into `out`; an output that closes
/// early (`audiocraft --help | head`) ends it with an error instead of a panic.
fn write_help(out: &mut impl std::io::Write) -> std::io::Result<()> {
    writeln!(out, "AudioCraft {}", env!("CARGO_PKG_VERSION"))?;
    writeln!(out, "{HELP}")?;
    for (s, d) in commands::BATCH_STEPS {
        writeln!(out, "  {s:32} {d}")?;
    }
    Ok(())
}

#[cfg(test)]
mod help_tests {
    /// A writer that takes `room` bytes, then fails as a closed pipe does.
    struct ClosesAfter {
        room: usize,
    }
    impl std::io::Write for ClosesAfter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if self.room == 0 {
                return Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "closed"));
            }
            let n = buf.len().min(self.room);
            self.room -= n;
            Ok(n)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// `audiocraft --help | head` closed the pipe and the help panicked (seen on Fedora).
    #[test]
    fn help_into_a_closed_pipe_ends_without_a_panic() {
        let mut out = ClosesAfter { room: 40 };
        assert!(super::write_help(&mut out).is_err(), "it stops at the closed pipe");
        let mut all = Vec::new();
        assert!(super::write_help(&mut all).is_ok());
        let text = String::from_utf8_lossy(&all);
        assert!(text.starts_with(&format!("AudioCraft {}", env!("CARGO_PKG_VERSION"))), "the help starts with the version");
    }
}

/// When the process started (for `AUDIOCRAFT_STARTUP_TIME=1`, which prints the time to the first frame).
pub static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn main() -> eframe::Result<()> {
    STARTED.get_or_init(std::time::Instant::now);
    let mut args = std::env::args().skip(1);
    let mut screenshot: Option<PathBuf> = None;
    let mut demo = false;
    let mut multi = false;
    let mut files = vec![];
    let mut batch: Option<PathBuf> = None;
    let mut steps: Vec<String> = vec![];
    let mut out: Option<PathBuf> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => screenshot = args.next().map(PathBuf::from),
            // app.rs reads these names again from the process arguments
            "--fxshot" | "--shot-dialog" => {
                let _ = args.next();
            }
            "--demo" => demo = true,
            "--multitrack" => multi = true,
            "--mixer" => multi = true,
            "--spectral" | "--pitch" | "--autoshot" => {}
            "--workspace" => {
                // read again by the app; skip the name here
                let _ = args.next();
            }
            "--probe-plugin" => {
                let name = args.next().unwrap_or_default();
                let code = probe::probe(&name);
                use std::io::Write;
                let _ = std::io::stdout().flush();
                if code != 0 || !plugins::hosted_loaded() {
                    std::process::exit(code);
                }
                plugins::finish_without_teardown();
            }
            "--mcp-stdio" => {
                // the MCP bridge for assistants that start a program: stdin/stdout to the
                // running AudioCraft (Preferences > Control Surface > MCP)
                std::process::exit(mcp::stdio_bridge());
            }
            "--craft-theme-json" => {
                // the craft-ui theme AudioCraft gives craft widgets, from the saved Appearance
                // (theme, Brightness, Saturation), for the craftui-compare tool
                let prefs = prefs::load();
                theme::set_theme(prefs.color_theme);
                theme::set_adjust(prefs.brightness, prefs.saturation);
                use std::io::Write;
                let _ = write!(std::io::stdout(), "{}", theme::craft_theme_json());
                return Ok(());
            }
            "--list-commands" => {
                // a closed pipe (`| head`) ends the listing quietly instead of panicking
                use std::io::Write;
                let _ = writeln!(std::io::stdout(), "{}", commands::list_json());
                return Ok(());
            }
            // a closed pipe (`| head`) ends these quietly too (println! panicked on it)
            "--version" | "-V" => {
                use std::io::Write;
                let _ = writeln!(std::io::stdout(), "AudioCraft {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                let _ = write_help(&mut std::io::stdout());
                return Ok(());
            }
            "--inspect-session" => {
                let Some(p) = args.next() else {
                    eprintln!("error: --inspect-session needs a .sesx file");
                    std::process::exit(2);
                };
                match sesx::import(std::path::Path::new(&p)) {
                    Ok((s, files)) => {
                        out!(
                            "{}  ({} Hz, {} tracks, {} files)",
                            s.name,
                            s.rate,
                            s.tracks.len(),
                            files.len()
                        );
                        for f in &files {
                            out!(
                                "  file {} {}",
                                if f.exists() { "ok     " } else { "MISSING" },
                                f.display()
                            );
                        }
                        for t in &s.tracks {
                            let fx: Vec<String> = t
                                .rack
                                .iter()
                                .map(|e| {
                                    format!(
                                        "{}{}",
                                        e.effect.name(),
                                        if e.enabled { "" } else { " (off)" }
                                    )
                                })
                                .collect();
                            out!(
                                "  {}: vol {:+.1} dB, pan {:+.0}, mute {}, {} clips, rack [{}] {} mix {:.0}%",
                                t.name,
                                t.volume_db,
                                t.pan * 100.0,
                                t.mute,
                                t.clips.len(),
                                fx.join(", "),
                                if t.fx.pre_fader {
                                    "pre-fader"
                                } else {
                                    "post-fader"
                                },
                                t.fx.mix * 100.0
                            );
                            let eff = session::effective_fades(t);
                            for (c, e) in t.clips.iter().zip(eff) {
                                let cfx: Vec<&str> =
                                    c.rack.iter().map(|e| e.effect.name()).collect();
                                out!(
                                    "    clip '{}' {:.3}-{:.3} s, src +{:.3}, speed {:.3}, gain {:+.1}, fades {:.3}/{:.3}{}{}, env {} pts{}",
                                    c.name,
                                    c.start,
                                    c.end(),
                                    c.offset,
                                    c.speed,
                                    c.gain_db,
                                    e.0,
                                    e.1,
                                    if e.2 { " xin" } else { "" },
                                    if e.3 { " xout" } else { "" },
                                    c.env.len(),
                                    if cfx.is_empty() {
                                        String::new()
                                    } else {
                                        format!(", clip fx [{}]", cfx.join(", "))
                                    }
                                );
                            }
                        }
                        return Ok(());
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(2);
                    }
                }
            }
            "--batch" => batch = args.next().map(PathBuf::from),
            "--do" => {
                if let Some(s) = args.next() {
                    steps.push(s);
                }
            }
            "--out" => out = args.next().map(PathBuf::from),
            other => files.push(PathBuf::from(other)),
        }
    }

    if let Some(input) = batch {
        let stem = input
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let output = out.unwrap_or_else(|| input.with_file_name(format!("{stem}_processed.wav")));
        match commands::run_batch(&input, &steps, &output) {
            Ok(msg) => {
                out!("{msg}");
                return Ok(());
            }
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(2);
            }
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("AudioCraft")
        .with_icon(std::sync::Arc::new(app_icon(256)))
        // Linux: the window's app id (Wayland) and class (X11) name the desktop entry and its
        // icon (Wayland ignores the icon above and shows the installed one)
        .with_app_id(icon::APP_ID)
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([960.0, 600.0]);
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        // diagnostic: AUDIOCRAFT_SHOT_WIDTH=960 takes the picture of a narrower window
        if let Some(w) = std::env::var("AUDIOCRAFT_SHOT_WIDTH")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|w| w.is_finite() && *w >= 960.0)
        {
            viewport = viewport.with_inner_size([w, 880.0]);
        }
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    // OpenGL starts in a fraction of the time the wgpu renderer takes on Windows;
    // AUDIOCRAFT_RENDERER=wgpu switches back.
    // Preferences > Effects > "Draw through the graphics card's own interface" picks wgpu too
    let renderer = if std::env::var("AUDIOCRAFT_RENDERER")
        .map(|v| v.eq_ignore_ascii_case("wgpu"))
        .unwrap_or_else(|_| prefs::load().gpu_renderer)
    {
        eframe::Renderer::Wgpu
    } else {
        eframe::Renderer::Glow
    };
    // changed below on Linux only
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };
    // Linux: winit cannot receive files dragged in from a file manager on Wayland, so under a
    // Wayland desktop the window opens through XWayland (X11), where dropping files works.
    // AUDIOCRAFT_WAYLAND=1 keeps native Wayland.
    #[cfg(target_os = "linux")]
    if std::env::var_os("DISPLAY").is_some() && std::env::var_os("AUDIOCRAFT_WAYLAND").is_none() {
        use winit::platform::x11::EventLoopBuilderExtX11;
        options.event_loop_builder = Some(Box::new(|b| {
            b.with_x11();
        }));
    }
    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(|b| {
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native(
        "AudioCraft",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot, demo, multi, files)))),
    )
}

/// The window and taskbar icon (the same drawing the .exe and the package icons use).
fn app_icon(size: u32) -> egui::IconData {
    egui::IconData {
        rgba: icon::rgba(size),
        width: size,
        height: size,
    }
}
