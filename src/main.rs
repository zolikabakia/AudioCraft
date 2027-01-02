#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
//! AudioCraft: an audio editor with waveform editing, multitrack mixing and effects.

mod app;
mod assoc;
mod instance;
mod midi;
mod audio;
mod bench;
mod cmenu;
mod commands;
mod compat;
mod console;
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
mod fxcraft;
mod fxextra;
mod fx_ui;
mod icon;
mod imports;
mod keys;
mod lanes;
mod library;
mod layout;
mod lucide;
mod mcp;
mod waiting;
mod movie;
mod converter;
mod programs;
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
#[cfg(target_os = "macos")]
mod finder;
#[cfg(any(target_os = "linux", test))]
mod rtkit;
mod session;
mod sessions;
mod script;
mod script_panel;
mod sesx;
mod shortcuts;
mod spectral;
mod speech;
mod sha256;
mod sysinfo;
mod sysui;
mod stress;
mod alloc_count;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_app;
#[cfg(test)]
mod tests_auto;
#[cfg(test)]
mod tests_codec;
#[cfg(test)]
mod tests_dsp_golden;
#[cfg(test)]
mod tests_fxcraft;
#[cfg(test)]
mod tests_rules;
#[cfg(test)]
mod tests_groups;
#[cfg(test)]
mod tests_review;
#[cfg(test)]
mod tests_script;
#[cfg(test)]
mod tests_script_window;
#[cfg(test)]
mod tests_verify;
#[cfg(test)]
mod tests_sesx_golden;
mod tgroups;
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
  audiocraft --version                       print the version (MAJOR.MINOR.PATCH, see CHANGELOG.md)
  audiocraft --bench [OUT]                   time every effect and the offline work; OUT.md and OUT.tsv
  audiocraft --stress [OUT]                  stress test: 64-channel recording, effects, automation,
                                             the interface and video (minutes; OUT.md and OUT.tsv)
  audiocraft --list-commands                 print every command (id, title, shortcut, doc) as JSON
  audiocraft --craft-theme-json              print the craft-ui theme made from the saved Appearance

  audiocraft --mcp-stdio                     MCP bridge for AI assistants (stdin/stdout) to the running app
  audiocraft --inspect-session FILE.sesx     print what a session imports as (tracks, clips, fades, effects)
  audiocraft --batch IN --do STEP [--do STEP...] [--out OUT.wav]
                                             process a file without opening a window (writes WAV)
  audiocraft --screenshot OUT.png [--demo] [--multitrack | --mixer | --spectral]
                                             [--fxshot EFFECT] [--shot-dialog file|session|close|prefs|color|noise|gain|convert|silence|interpret|rename|message|fade|tone|stretch|noisered|split|envelope|workspaces|about|shortcuts|export|doppler|plugins|speech|batch|compat|help|window|palette|manual|converter|console|stats|freq] [--autoshot]
                                             [--pitch] [--selshot] [--workspace NAME] [--groupshot open|folded|selected|narrow] [--scriptshot narrow|wide|floating|error|trial|assistant]
                                             open a panel or dialog (diagnostic);
                                             --autoshot opens volume automation lanes for the shot,
                                             --pitch the pitch display, --selshot a multi-clip selection,
                                             --groupshot a track group (open, folded, a member selected, a narrow header),
                                             --scriptshot the Script window (docked narrow or wide, floating, an error, a trial, an assistant's version),
                                             --workspace starts in that workspace's layout
  audiocraft --probe-plugin NAME             load one plug-in in its own process and report whether it works
                                             (a diagnostic to run by hand)
                                             (used by the plug-in scan)

On Windows, `start /wait audiocraft --batch ...` waits for it to finish and gives its exit code.

Batch steps:";

/// The options that print to the console (and the batch run, whose result is printed).
/// `--bench` prints its table and its errors (REVIEW item 434: on Windows they went nowhere).
const CONSOLE_OPTIONS: [&str; 11] = [
    "--help",
    "-h",
    "--version",
    "-V",
    "--list-commands",
    "--inspect-session",
    "--batch",
    "--craft-theme-json",
    "--probe-plugin",
    "--bench",
    "--stress",
];

/// On Windows the program has no console of its own (it is a window program): when started with
/// an option that prints, it writes to the console it was started from, so `audiocraft --version`
/// in cmd or PowerShell shows its answer (REVIEW item 163).
fn attach_console_for_output() {
    if arg_pairs(std::env::args_os().skip(1).collect()).iter().any(|(a, _)| CONSOLE_OPTIONS.contains(&a.as_str())) {
        attach_parent_console();
    }
}

/// Write to the console this program was started from (Windows; elsewhere output already goes
/// there).
fn attach_parent_console() {
    // SAFETY: no preconditions; it fails harmlessly when there is no parent console or the
    // output is already redirected to a file or a pipe
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
}

/// Options that take a value, and options that stand alone (`--bench` takes an optional file).
const VALUE_OPTIONS: &[&str] = &[
    "--screenshot",
    "--fxshot",
    "--shot-dialog",
    "--workspace",
    "--groupshot",
    "--scriptshot",
    "--probe-plugin",
    "--batch",
    "--do",
    "--out",
    "--inspect-session",
];
const FLAG_OPTIONS: &[&str] = &[
    "--demo",
    "--multitrack",
    "--mixer",
    "--spectral",
    "--pitch",
    "--rms",
    "--autoshot",
    "--selshot",
    "--mcp-stdio",
    "--craft-theme-json",
    "--list-commands",
    "--version",
    "-V",
    "--help",
    "-h",
];

/// Command-line mistakes, found before anything runs (REVIEW items 176, 177): an unknown
/// `--` option (it was opened as a file), an option without its value (the window opened and
/// a script waited for a person), and `--do`/`--out` without `--batch` (ignored).
pub fn check_args(args: &[String]) -> Result<(), String> {
    let mut i = 0;
    let (mut batch, mut needs_batch) = (false, None);
    while i < args.len() {
        let a = args[i].as_str();
        if VALUE_OPTIONS.contains(&a) {
            match args.get(i + 1) {
                Some(v) if !v.trim().is_empty() && !v.starts_with("--") => {}
                _ => return Err(format!("{a} needs a value (see --help)")),
            }
            if a == "--batch" {
                batch = true;
            }
            if a == "--do" || a == "--out" {
                needs_batch = Some(a);
            }
            // the batch run always writes WAV: a song.flac that holds WAV is refused by players
            // (REVIEW item 576)
            if a == "--out"
                && let Some(v) = args.get(i + 1)
                && !std::path::Path::new(v)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
            {
                return Err(format!("--out writes a WAV file: name it .wav, not {v} (see --help)"));
            }
            i += 2;
            continue;
        }
        if a == "--bench" || a == "--stress" {
            i += if optional_value(args.get(i + 1).map(String::as_str)).is_some() { 2 } else { 1 };
            continue;
        }
        if !FLAG_OPTIONS.contains(&a) && a.starts_with("--") {
            return Err(format!("unknown option {a} (see --help)"));
        }
        i += 1;
    }
    match needs_batch {
        Some(o) if !batch => Err(format!("{o} works with --batch (see --help)")),
        _ => Ok(()),
    }
}

/// The value of an option whose value is optional (`--bench [OUT]`): the next word, unless there
/// is none or it is another option. `check_args` and `main` both decide with this, so
/// `--bench --demo` no longer writes `--demo.md` (REVIEW item 435).
/// Each argument as given, with its text (any part that isn't valid Unicode shown as U+FFFD) for
/// matching the options; file names are taken from the argument as given.
pub fn arg_pairs(args: Vec<std::ffi::OsString>) -> Vec<(String, std::ffi::OsString)> {
    args.into_iter().map(|a| (a.to_string_lossy().into_owned(), a)).collect()
}

/// An option that does its own work and ends the program (the window never opens).
#[derive(Debug, PartialEq)]
pub(crate) enum Action {
    ProbePlugin(String),
    McpStdio,
    CraftThemeJson,
    ListCommands,
    /// `--bench [OUT]`: the output name, never an option (ISSUES #435, #719).
    Bench(Option<PathBuf>),
    /// `--stress [OUT]`: the stress test, its output name as `--bench` takes it.
    Stress(Option<PathBuf>),
    Version,
    Help,
    InspectSession(Option<std::ffi::OsString>),
}

/// The command line as `main` uses it: the first action (parsing stops there, as the action
/// ends the program), and the options of a normal start.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Parsed {
    pub action: Option<Action>,
    pub screenshot: Option<PathBuf>,
    pub demo: bool,
    pub multi: bool,
    pub files: Vec<PathBuf>,
    pub batch: Option<PathBuf>,
    pub steps: Vec<String>,
    pub out: Option<PathBuf>,
}

/// Parse the arguments (each with its text for matching the options), with nothing run: `main`
/// does what they ask. Pure, so the tests check the parse `main` uses (ISSUES #719: they
/// checked a helper, and a change to main's own loop went unseen).
pub(crate) fn parse_args(pairs: Vec<(String, std::ffi::OsString)>) -> Parsed {
    let mut p = Parsed::default();
    let mut args = pairs.into_iter().peekable();
    while let Some((a, a_os)) = args.next() {
        let action = match a.as_str() {
            "--screenshot" => {
                p.screenshot = args.next().map(|(_, o)| PathBuf::from(o));
                continue;
            }
            // app.rs reads these names again from the process arguments; skip the name here
            "--fxshot" | "--shot-dialog" | "--workspace" | "--groupshot" | "--scriptshot" => {
                let _ = args.next();
                continue;
            }
            "--demo" => {
                p.demo = true;
                continue;
            }
            "--multitrack" | "--mixer" => {
                p.multi = true;
                continue;
            }
            "--spectral" | "--pitch" | "--rms" | "--autoshot" | "--selshot" => continue,
            "--batch" => {
                p.batch = args.next().map(|(_, o)| PathBuf::from(o));
                continue;
            }
            "--do" => {
                if let Some((s, _)) = args.next() {
                    p.steps.push(s);
                }
                continue;
            }
            "--out" => {
                p.out = args.next().map(|(_, o)| PathBuf::from(o));
                continue;
            }
            "--probe-plugin" => Action::ProbePlugin(args.next().map(|(s, _)| s).unwrap_or_default()),
            "--mcp-stdio" => Action::McpStdio,
            "--craft-theme-json" => Action::CraftThemeJson,
            "--list-commands" => Action::ListCommands,
            // the next word is the output name only when it is no option (ISSUES #435, #719)
            "--bench" => Action::Bench(args.next_if(|(v, _)| optional_value(Some(v)).is_some()).map(|(_, o)| PathBuf::from(o))),
            "--stress" => Action::Stress(args.next_if(|(v, _)| optional_value(Some(v)).is_some()).map(|(_, o)| PathBuf::from(o))),
            "--version" | "-V" => Action::Version,
            "--help" | "-h" => Action::Help,
            "--inspect-session" => Action::InspectSession(args.next().map(|(_, o)| o)),
            _ => {
                p.files.push(PathBuf::from(a_os));
                continue;
            }
        };
        p.action = Some(action);
        break;
    }
    p
}

fn optional_value(next: Option<&str>) -> Option<&str> {
    // any option, `-V` too, is no value (ISSUES #719: `--bench -V` wrote -V.md)
    next.filter(|v| !v.starts_with('-'))
}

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

/// When the process started (for `AUDIOCRAFT_STARTUP_TIME=1`, which prints the time to the first frame).
pub static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn main() -> eframe::Result<()> {
    STARTED.get_or_init(std::time::Instant::now);
    attach_console_for_output();
    // the arguments as given (a file name need not be valid Unicode: `std::env::args` panicked
    // on one before any window; ISSUES #716), each with its text for matching the options
    let pairs = arg_pairs(std::env::args_os().skip(1).collect());
    let argv: Vec<String> = pairs.iter().map(|(a, _)| a.clone()).collect();
    if let Err(e) = check_args(&argv) {
        attach_parent_console();
        eprintln!("error: {e}");
        std::process::exit(2);
    }
    let Parsed { action, screenshot, demo, multi, files, batch, steps, out } = parse_args(pairs);
    if let Some(action) = action {
        match action {
            Action::ProbePlugin(name) => {
                let code = probe::probe(&name);
                use std::io::Write;
                let _ = std::io::stdout().flush();
                if code != 0 || !plugins::hosted_loaded() {
                    std::process::exit(code);
                }
                // the VST3 module exits on this (the main) thread first, as AGENTS.md has it
                // (REVIEW item 176)
                plugins::shutdown_hosting();
                plugins::finish_without_teardown();
            }
            Action::McpStdio => {
                // the MCP bridge for assistants that start a program: stdin/stdout to the
                // running AudioCraft (Preferences > Control Surface > MCP)
                std::process::exit(mcp::stdio_bridge());
            }
            Action::CraftThemeJson => {
                // the craft-ui theme AudioCraft gives craft widgets, from the saved Appearance
                // (theme, Brightness, Saturation), for the craftui-compare tool
                let prefs = prefs::load();
                theme::set_theme(prefs.color_theme);
                theme::set_adjust(prefs.brightness, prefs.saturation);
                use std::io::Write;
                let _ = write!(std::io::stdout(), "{}", theme::craft_theme_json());
                return Ok(());
            }
            Action::ListCommands => {
                // a closed pipe (`| head`) ends the listing quietly instead of panicking
                use std::io::Write;
                let _ = writeln!(std::io::stdout(), "{}", commands::list_json());
                return Ok(());
            }
            // a closed pipe (`| head`) ends these quietly too (println! panicked on it)
            Action::Bench(to) => {
                // the same measurements on every system (Windows and Linux compared side by side)
                match bench::run(to.as_deref()) {
                    Ok(md) => out!("{md}"),
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(2);
                    }
                }
                return Ok(());
            }
            Action::Stress(to) => {
                match stress::run(to.as_deref()) {
                    Ok(md) => out!("{md}"),
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(2);
                    }
                }
                return Ok(());
            }
            Action::Version => {
                use std::io::Write;
                let _ = writeln!(std::io::stdout(), "AudioCraft {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            Action::Help => {
                let _ = write_help(&mut std::io::stdout());
                return Ok(());
            }
            Action::InspectSession(p) => {
                let Some(p) = p else {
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
        }
    }

    if let Some(input) = batch {
        let stem = crate::library::stem_or(&input, "");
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

    // Linux: the window's libraries are loaded at start; a missing one panicked deep inside the
    // window code ("libxkbcommon-x11.so could not be loaded"). Say which and how to install it.
    #[cfg(target_os = "linux")]
    if screenshot.is_none() || std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let missing = linux_libs::missing();
        if !missing.is_empty() {
            eprintln!("{}", linux_libs::message(&missing));
            std::process::exit(1);
        }
    }
    // files opened from outside (a double-click) go to the AudioCraft already running, which
    // opens them at once, instead of a whole second AudioCraft starting for them
    if screenshot.is_none() && !demo && instance::hand_over(&files) {
        return Ok(());
    }
    // this start takes the files from now on, before its window opens (a second double-click
    // while it opened started another AudioCraft; ISSUES.md #72)
    // what the program writes to its error output shows in Window > Console from here on
    console::capture_error_output();
    if screenshot.is_none() && !demo
        && instance::listen_early() == instance::Claimed::Other
        && instance::hand_over(&files)
    {
        // another AudioCraft started at the same moment took the files first: they go to it
        // (ISSUES.md #504)
        return Ok(());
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
    let (own, headless) = (files.clone(), screenshot.is_some());
    let creator: eframe::AppCreator<'_> = Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot, demo, multi, files))));
    #[cfg(target_os = "macos")]
    let result = run_on_macos(options, creator, headless);
    #[cfg(not(target_os = "macos"))]
    let result = eframe::run_native("AudioCraft", options, creator);
    // the window could not open: the record that named this AudioCraft goes (the window's exit
    // never ran to remove it), and the person is told, with this start's files and those another
    // start handed over meanwhile named, not lost without a word (ISSUES #346). Not only on the
    // error output: that is the in-app console's pipe by now, and a double-click start has no
    // terminal (ISSUES #768)
    if let Err(e) = &result {
        instance::forget();
        let handed = instance::undelivered();
        let opened = window_shown();
        let msg = window_failed_message(&e.to_string(), opened, &own, &handed);
        tell_window_failed(&msg, !headless);
    }
    result
}

/// macOS: eframe on an event loop of AudioCraft's own, so the delegate that takes Finder's
/// open-files event is set before the loop runs (a launch from Finder hands its files over then;
/// ISSUES #624). eframe keeps an error that stopped the window to itself on this path: a window
/// that never showed is reported as one that could not open.
#[cfg(target_os = "macos")]
fn run_on_macos(options: eframe::NativeOptions, creator: eframe::AppCreator<'_>, headless: bool) -> eframe::Result {
    use winit::platform::macos::EventLoopBuilderExtMacOS;
    let mut builder = winit::event_loop::EventLoop::<eframe::UserEvent>::with_user_event();
    if headless {
        builder.with_activate_ignoring_other_apps(false);
    }
    let event_loop = builder.build().map_err(eframe::Error::WinitEventLoop)?;
    finder::install();
    let mut app = eframe::create_native("AudioCraft", options, creator, &event_loop);
    event_loop.run_app(&mut app).map_err(eframe::Error::WinitEventLoop)?;
    if !window_shown() {
        return Err(eframe::Error::AppCreation("the window never showed".into()));
    }
    Ok(())
}

/// One indented line per file, for a message naming files that were not opened.
pub(crate) fn file_lines<'a>(files: impl IntoIterator<Item = &'a PathBuf>) -> String {
    files.into_iter().map(|p| format!("  {}\n", p.display())).collect()
}

/// What the person is told when the window could not open: why, and the files that were not
/// opened (this start's own, and those another start handed over meanwhile).
/// `opened`: the window had opened (the error came later, from the running program): then this
/// start's own files were opened, and only those handed over that no frame took are named; any
/// later error was told as the window failing to open (ISSUES #789).
fn window_failed_message(err: &str, opened: bool, own: &[PathBuf], handed: &[PathBuf]) -> String {
    let mut m = if opened {
        format!("AudioCraft stopped because of an error: {err}\n")
    } else {
        format!("AudioCraft could not open its window: {err}\n")
    };
    let files: Vec<&PathBuf> = if opened { handed.iter().collect() } else { own.iter().chain(handed).collect() };
    if !files.is_empty() {
        m.push_str(if opened { "These files handed to it were not opened yet:\n" } else { "These files were not opened:\n" });
        m.push_str(&file_lines(files));
    }
    if !opened {
        m.push_str("Updating the graphics driver often helps; setting AUDIOCRAFT_RENDERER=wgpu tries the other way of drawing.\n");
    }
    m
}

/// The window showed its first frame (see `note_window_shown`): an error after this is no
/// failure to open it.
static WINDOW_OPENED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The app's second frame began, so its first was presented: the window is open. Set when the
/// app was made, before anything was shown, a driver failing at the first present was reported
/// as "stopped because of an error", without the renderer advice and the files not opened
/// (ISSUES #815).
pub(crate) fn note_window_shown() {
    WINDOW_OPENED.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the window showed its first frame.
pub(crate) fn window_shown() -> bool {
    WINDOW_OPENED.load(std::sync::atomic::Ordering::Relaxed)
}

/// For tests: as before any window.
#[cfg(test)]
pub(crate) fn forget_window_shown() {
    WINDOW_OPENED.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// The note `msg` as `start-error.txt` in `dir` (the settings folder): it stays after the
/// program ends. Its path, when written.
fn write_start_note(dir: &std::path::Path, msg: &str) -> Option<PathBuf> {
    std::fs::create_dir_all(dir).ok()?;
    let p = dir.join("start-error.txt");
    std::fs::write(&p, msg).ok()?;
    Some(p)
}

/// Tell `msg` where the person sees it: a note in the settings folder, the terminal that
/// started AudioCraft (if any), and on Windows a message box (`show_box`; never for a
/// `--screenshot` run, where nobody would close it).
fn tell_window_failed(msg: &str, show_box: bool) {
    let note = prefs::config_dir().and_then(|d| write_start_note(&d, msg));
    attach_parent_console();
    eprintln!("{msg}");
    #[cfg(windows)]
    if show_box {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let text = match &note {
            Some(p) => format!("{msg}\n(This note is kept in {}.)", p.display()),
            None => msg.to_string(),
        };
        let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (text, title) = (wide(&text), wide("AudioCraft"));
        // SAFETY: both strings are NUL-terminated UTF-16 that live through the call; no owner
        // window
        unsafe {
            MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
    #[cfg(not(windows))]
    let _ = (show_box, note);
}

/// The libraries the window loads on Linux when it opens (they are not linked, so a missing one
/// only shows when AudioCraft starts): found or not, and the packages that bring them.
#[cfg(target_os = "linux")]
mod linux_libs {
    /// (library file names, any one is enough; what it is for; Fedora package; Debian/Ubuntu
    /// package). AudioCraft opens through X11 when DISPLAY is set (see main), else Wayland.
    const X11: &[(&[&str], &str, &str, &str)] = &[
        (&["libX11.so.6", "libX11.so"], "the X11 window", "libX11", "libx11-6"),
        (&["libXcursor.so.1", "libXcursor.so"], "mouse pointers", "libXcursor", "libxcursor1"),
        (&["libXrandr.so.2", "libXrandr.so"], "screen sizes", "libXrandr", "libxrandr2"),
        (&["libXi.so.6", "libXi.so"], "mouse and keyboard input", "libXi", "libxi6"),
        (&["libxkbcommon-x11.so.0", "libxkbcommon-x11.so"], "the keyboard", "libxkbcommon-x11", "libxkbcommon-x11-0"),
    ];
    const WAYLAND: &[(&[&str], &str, &str, &str)] = &[
        (&["libwayland-client.so.0", "libwayland-client.so"], "the Wayland window", "libwayland-client", "libwayland-client0"),
        (&["libwayland-cursor.so.0", "libwayland-cursor.so"], "mouse pointers", "libwayland-cursor", "libwayland-cursor0"),
        (&["libwayland-egl.so.1", "libwayland-egl.so"], "drawing on Wayland", "libwayland-egl", "libwayland-egl1"),
    ];
    const COMMON: &[(&[&str], &str, &str, &str)] = &[
        (&["libxkbcommon.so.0", "libxkbcommon.so"], "the keyboard", "libxkbcommon", "libxkbcommon0"),
        (&["libEGL.so.1", "libEGL.so", "libGL.so.1"], "drawing (OpenGL)", "mesa-libEGL", "libegl1"),
    ];

    /// Whether a library of one of these names can be loaded.
    fn loads(names: &[&str]) -> bool {
        names.iter().any(|n| {
            let Ok(c) = std::ffi::CString::new(*n) else { return false };
            // SAFETY: dlopen gets a NUL-terminated name; the handle is only checked and closed.
            unsafe {
                let h = libc::dlopen(c.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
                if h.is_null() {
                    false
                } else {
                    libc::dlclose(h);
                    true
                }
            }
        })
    }

    /// The libraries this start would need and cannot load: (what for, Fedora, Debian/Ubuntu).
    pub fn missing() -> Vec<(&'static str, &'static str, &'static str)> {
        let x11 = std::env::var_os("DISPLAY").is_some() && std::env::var_os("AUDIOCRAFT_WAYLAND").is_none();
        let set: Vec<_> = COMMON.iter().chain(if x11 { X11 } else { WAYLAND }).collect();
        set.into_iter().filter(|(names, ..)| !loads(names)).map(|(_, what, fed, deb)| (*what, *fed, *deb)).collect()
    }

    /// What to tell the person, with the command that installs the missing packages.
    pub fn message(missing: &[(&str, &str, &str)]) -> String {
        let what: Vec<&str> = missing.iter().map(|m| m.0).collect();
        let fed: Vec<&str> = missing.iter().map(|m| m.1).collect();
        let deb: Vec<&str> = missing.iter().map(|m| m.2).collect();
        format!(
            "AudioCraft cannot open its window: system libraries are missing ({}).\n\
             Install them, then start AudioCraft again:\n  \
             Fedora:        sudo dnf install {}\n  \
             Debian/Ubuntu: sudo apt install {}",
            what.join(", "),
            fed.join(" "),
            deb.join(" ")
        )
    }
}

/// The window and taskbar icon (the same drawing the .exe and the package icons use).
fn app_icon(size: u32) -> egui::IconData {
    egui::IconData {
        rgba: icon::rgba(size),
        width: size,
        height: size,
    }
}

#[cfg(test)]
mod arg_tests {
    use super::check_args;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    /// REVIEW items 176, 177: mistakes on the command line are said, never run.
    #[test]
    fn command_line_mistakes_are_refused() {
        for bad in [
            &["--batch"][..],
            &["--bogus"],
            &["--out", "x.wav"],
            &["--probe-plugin"],
            &["--probe-plugin", ""],
            &["--scrennshot", "out.png"],
            &["--screenshot", "--demo"],
        ] {
            assert!(check_args(&v(bad)).is_err(), "{bad:?}");
        }
        for good in [
            &["song.sesx"][..],
            &["--batch", "in.wav", "--do", "process.normalize", "--out", "o.wav"],
            &["--screenshot", "s.png", "--demo", "--multitrack"],
            &["--bench"],
            &["--bench", "b.md"],
            &["--version"],
            &["-psn_0_12345"],
        ] {
            assert!(check_args(&v(good)).is_ok(), "{good:?}");
        }
    }

    /// REVIEW item 434: `--bench` prints, so on Windows it attaches to the console it was
    /// started from like every other option that prints.
    #[test]
    fn issue434_bench_prints_to_the_console() {
        for o in ["--bench", "--help", "--version", "--list-commands", "--inspect-session", "--batch"] {
            assert!(super::CONSOLE_OPTIONS.contains(&o), "{o} prints, so it needs the console");
        }
    }

    /// REVIEW item 435: `--bench --demo` takes no output name (it wrote `--demo.md`); a plain
    /// word after it is still the name.
    #[test]
    fn issue435_bench_never_takes_an_option_as_its_file() {
        assert_eq!(super::optional_value(Some("--demo")), None);
        // ISSUES #719: a short option is no output name either
        assert_eq!(super::optional_value(Some("-V")), None);
        assert_eq!(super::optional_value(None), None);
        assert_eq!(super::optional_value(Some("b")), Some("b"));
        assert!(check_args(&v(&["--bench", "--demo"])).is_ok());
        // ISSUES #719: through the parse `main` uses (`parse_args`), not only its helper
        use super::{Action, parse_args};
        let parse = |a: &[&str]| parse_args(super::arg_pairs(a.iter().map(std::ffi::OsString::from).collect()));
        assert_eq!(parse(&["--bench", "--demo"]).action, Some(Action::Bench(None)), "--demo is no output name");
        assert_eq!(parse(&["--bench", "-V"]).action, Some(Action::Bench(None)), "-V is no output name");
        assert_eq!(parse(&["--bench"]).action, Some(Action::Bench(None)));
        assert_eq!(parse(&["--bench", "b"]).action, Some(Action::Bench(Some("b".into()))), "a plain word is the name");
        // the options before an action are read, and a normal start keeps all of its own
        let p = parse(&["--demo", "--bench", "out"]);
        assert!(p.demo && p.action == Some(Action::Bench(Some("out".into()))));
        let p = parse(&["--screenshot", "s.png", "--demo", "--multitrack", "song.wav"]);
        assert_eq!((p.screenshot, p.demo, p.multi, p.files, p.action), (Some("s.png".into()), true, true, vec!["song.wav".into()], None));
        let p = parse(&["--batch", "in.wav", "--do", "process.normalize", "--out", "o.wav"]);
        assert_eq!((p.batch, p.steps, p.out), (Some("in.wav".into()), vec!["process.normalize".to_string()], Some("o.wav".into())));
        assert_eq!(parse(&["-V", "--bench"]).action, Some(Action::Version), "the first action is the one run");
    }

    /// `--stress [OUT]` is parsed as `--bench` is: an option after it is no output name; it is
    /// accepted by the option check and prints to the console it was started from.
    #[test]
    fn stress_takes_an_optional_output_name() {
        use super::{Action, parse_args};
        let parse = |a: &[&str]| parse_args(super::arg_pairs(a.iter().map(std::ffi::OsString::from).collect()));
        assert_eq!(parse(&["--stress"]).action, Some(Action::Stress(None)));
        assert_eq!(parse(&["--stress", "s"]).action, Some(Action::Stress(Some("s".into()))));
        assert_eq!(parse(&["--stress", "--demo"]).action, Some(Action::Stress(None)), "--demo is no output name");
        assert!(check_args(&v(&["--stress", "out"])).is_ok() && check_args(&v(&["--stress"])).is_ok());
        assert!(super::CONSOLE_OPTIONS.contains(&"--stress"));
    }

    /// REVIEW item 576: the batch run writes WAV, so an --out named .flac or .mp3 is refused
    /// with a message (it wrote WAV under that name and said it had worked).
    #[test]
    fn issue576_batch_out_must_be_a_wav_name() {
        for bad in ["x.flac", "x.mp3", "x"] {
            let e = check_args(&v(&["--batch", "in.wav", "--do", "process.normalize", "--out", bad]));
            assert!(e.as_ref().is_err_and(|e| e.contains(".wav")), "{bad}: {e:?}");
        }
        assert!(check_args(&v(&["--batch", "in.wav", "--do", "process.normalize", "--out", "O.WAV"])).is_ok());
    }
}

#[cfg(test)]
mod window_failed_tests {
    /// ISSUES #768: when the window can't open, the message names why and every file not opened
    /// (this start's and those handed over meanwhile), and is kept as a note in the settings
    /// folder (the error output alone went into the in-app console's pipe).
    #[test]
    fn the_person_is_told_which_files_were_not_opened() {
        use std::path::PathBuf;
        let own = vec![PathBuf::from("song.wav")];
        let handed = vec![PathBuf::from("take two.sesx")];
        let m = super::window_failed_message("no OpenGL", false, &own, &handed);
        assert!(m.contains("no OpenGL") && m.contains("song.wav") && m.contains("take two.sesx"), "{m}");
        let dir = std::env::temp_dir().join(format!("ac-issue768-{}", std::process::id()));
        let note = super::write_start_note(&dir, &m).expect("the note is written");
        assert_eq!(std::fs::read_to_string(&note).unwrap(), m, "kept as it was told");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ISSUES #815: the window counts as open only once its first frame was shown (the app's
    /// second frame begins): made, or drawing its first frame, a failure is still the window
    /// failing to open, with the renderer advice and every file named.
    #[test]
    fn the_window_counts_as_open_after_its_first_frame() {
        super::forget_window_shown();
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let shot = std::env::temp_dir().join(format!("audiocraft-test-shot-815-{}.png", std::process::id()));
        let app = crate::app::App::new(&cc, Some(shot), false, false, vec![]);
        assert!(!super::window_shown(), "made: not open yet");
        let mut h = crate::tests_app::Harness::from_app(ctx, app);
        h.frames(1);
        assert!(!super::window_shown(), "its first frame drawn: not shown yet");
        let m = super::window_failed_message("the surface could not be configured", super::window_shown(), &[std::path::PathBuf::from("song.wav")], &[]);
        assert!(m.contains("could not open its window") && m.contains("song.wav") && m.contains("AUDIOCRAFT_RENDERER"), "{m}");
        h.frames(1);
        assert!(super::window_shown(), "the second frame begins: the first was shown");
    }

    /// ISSUES #789: an error after the window opened is told as such, not as the window failing
    /// to open: this start's own files (opened) are not named, the handed-over ones no frame
    /// took are, and no graphics-driver advice is given.
    #[test]
    fn an_error_after_the_window_opened_is_told_as_such() {
        use std::path::PathBuf;
        let own = vec![PathBuf::from("song.wav")];
        let handed = vec![PathBuf::from("take two.sesx")];
        let m = super::window_failed_message("the event loop stopped", true, &own, &handed);
        assert!(m.contains("stopped because of an error") && m.contains("the event loop stopped"), "{m}");
        assert!(!m.contains("could not open its window") && !m.contains("graphics driver"), "{m}");
        assert!(!m.contains("song.wav") && m.contains("take two.sesx"), "{m}");
    }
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
