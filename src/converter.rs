//! Convert Unsupported Files (the person's decision, 2026-12-13): AudioCraft reads video and
//! sound only through CraftLibs (`movie.rs`, `audio.rs`), and no FFmpeg is bundled. The few
//! formats CraftLibs can't read (ASF/WMV/WMA, FLV, AMR, RealMedia, Monkey's Audio, WavPack,
//! Musepack; DivX/Xvid, WMV or H.263 pictures; DTS or AMR sound) are converted once, by an FFmpeg
//! the person downloads on request (a pinned official build, checked against its SHA-256 before
//! it is ever run) or one they already have. This window is the only place FFmpeg is used.
//!
//! The originals are never changed: a copy is written beside them or into a chosen folder,
//! under a free name or skipped when the name is taken.

use crate::app::App;
use crate::sysui::Ask as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};

/// Extensions of formats CraftLibs has no reader for at all, with their names.
pub const UNREADABLE_EXTS: &[(&str, &str, bool)] = &[
    ("wma", "WMA sound", false),
    ("wmv", "WMV video", true),
    ("asf", "ASF (Windows Media) files", true),
    ("flv", "FLV (Flash Video) files", true),
    ("amr", "AMR sound", false),
    ("awb", "AMR-WB sound", false),
    ("rm", "RealMedia files", true),
    ("rmvb", "RealMedia files", true),
    ("ra", "RealAudio sound", false),
    ("ape", "Monkey's Audio sound", false),
    ("wv", "WavPack sound", false),
    ("mpc", "Musepack sound", false),
    ("dts", "DTS sound", false),
    ("divx", "DivX video", true),
];

/// What CraftLibs can't read in `path`, found without decoding: the extension, or the first
/// bytes (an ASF, FLV or AMR file under another name). `None` for anything else (its real check
/// happens when it is opened).
pub fn unreadable_quick(path: &Path) -> Option<String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if let Some((_, name, _)) = UNREADABLE_EXTS.iter().find(|(e, _, _)| *e == ext) {
        return Some((*name).to_string());
    }
    let mut head = [0u8; 16];
    let n = std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut head)).unwrap_or(0);
    let head = &head[..n];
    if head.starts_with(&[0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11]) {
        return Some("WMV / WMA (ASF) files".into());
    }
    if head.starts_with(b"FLV") {
        return Some("FLV (Flash Video) files".into());
    }
    if head.starts_with(b"#!AMR") {
        return Some("AMR sound".into());
    }
    None
}

/// Why `path` needs converting, if it does: (what AudioCraft can't read in it, whether it holds
/// a picture). A video whose picture or sound CraftLibs can't decode counts (its readable part
/// would open without the other).
pub fn needs_converting(path: &Path) -> Option<(String, bool)> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if let Some((_, name, video)) = UNREADABLE_EXTS.iter().find(|(e, _, _)| *e == ext) {
        return Some(((*name).to_string(), *video));
    }
    if let Some(what) = unreadable_quick(path) {
        return Some((what, true));
    }
    if !crate::video::is_video_path(path) && !matches!(ext.as_str(), "mka" | "m4a" | "ogg" | "oga" | "opus") {
        return None;
    }
    // a reader panic on damaged data counts as a file that can't be read (ISSUES #686)
    let opened = std::panic::catch_unwind(|| crate::movie::Movie::open(path)).unwrap_or_else(|_| Err(crate::movie::MovieError::Failed("the reader stopped".into())));
    match opened {
        Err(crate::movie::MovieError::Unsupported(what)) => Some((what, true)),
        Err(crate::movie::MovieError::Failed(_)) => None,
        Ok(m) => match (&m.video, &m.unreadable_video, &m.audio, &m.unreadable_audio) {
            (None, Some(v), _, _) => Some((v.clone(), true)),
            (_, _, None, Some(a)) => Some((a.clone(), m.video.is_some() || m.unreadable_video.is_some())),
            _ => None,
        },
    }
}

/// Every file under `paths` (folders with their sub-folders, at most 20,000 files) that needs
/// converting, with why.
#[cfg(test)]
pub fn scan(paths: &[PathBuf]) -> Vec<Item> {
    scan_with(paths, &AtomicBool::new(false), &|_, _| {})
}

/// `scan`, stopped when `cancel` is set (with what was found so far), telling `tell` (files
/// looked at, files found) as it goes. Opening a video can read all of it (MPEG-TS, Matroska,
/// Ogg), so this runs on a worker (ISSUES #687: on the window thread a camera card froze
/// AudioCraft for minutes).
pub fn scan_with(paths: &[PathBuf], cancel: &AtomicBool, tell: &dyn Fn(usize, usize)) -> Vec<Item> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = paths.to_vec();
    while let Some(p) = stack.pop() {
        if files.len() >= 20_000 {
            break;
        }
        if p.is_dir() {
            if let Ok(rd) = std::fs::read_dir(&p) {
                let mut kids: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                kids.sort();
                stack.extend(kids.into_iter().rev());
            }
        } else if p.is_file() {
            files.push(p);
        }
    }
    let total = files.len();
    let mut found = Vec::new();
    for (k, p) in files.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if let Some((what, video)) = needs_converting(&p) {
            found.push(Item { path: p, what, video, state: ItemState::Waiting });
        }
        tell(k + 1, total);
    }
    found
}

/// One file on the converter's list.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    /// What AudioCraft can't read in it ("WMA sound").
    pub what: String,
    /// It holds a picture (it becomes an MP4, or its sound alone).
    pub video: bool,
    pub state: ItemState,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemState {
    Waiting,
    /// Converting, how far (0..1).
    Running(f32),
    Done(PathBuf),
    Skipped(String),
    Failed(String),
}

/// What sound becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundTo {
    Flac,
    Wav,
}

/// What a video becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoTo {
    /// H.264 picture and AAC sound in MP4.
    Mp4,
    /// Its sound alone, as FLAC or WAV.
    SoundOnly,
}

/// The settings of one conversion run.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub sound: SoundTo,
    pub video: VideoTo,
    /// `None`: beside the original.
    pub folder: Option<PathBuf>,
    /// A name already taken: a free one with a number (true), or the file is skipped.
    pub rename: bool,
}

impl Plan {
    /// The extension a converted copy of `item` gets.
    pub fn ext(&self, item: &Item) -> &'static str {
        if item.video && self.video == VideoTo::Mp4 {
            "mp4"
        } else if self.sound == SoundTo::Wav {
            "wav"
        } else {
            "flac"
        }
    }
}

/// Where the converted copy of `src` goes: `folder` (or beside it), its name with `ext`. A name
/// that is taken, or that is the original itself, gets " (2)", " (3)"... when `rename`, else the
/// file is skipped (Err says why). Never the original's path.
pub fn output_path(src: &Path, folder: Option<&Path>, ext: &str, rename: bool) -> Result<PathBuf, String> {
    let dir = folder.map(Path::to_path_buf).or_else(|| src.parent().map(Path::to_path_buf)).unwrap_or_default();
    // the source's own name, bytes and all (a Latin-1 byte became U+FFFD; ISSUES #736)
    let stem = src.file_stem().map(|s| s.to_os_string()).unwrap_or_else(|| "converted".into());
    let named = |tail: &str| {
        let mut n = stem.clone();
        n.push(tail);
        n
    };
    let taken = |p: &Path| p.exists() || crate::library::same_path(p, src);
    let first = dir.join(named(&format!(".{ext}")));
    if !taken(&first) {
        return Ok(first);
    }
    if !rename {
        return Err(format!("{} is already there", first.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
    }
    for k in 2..1000 {
        let p = dir.join(named(&format!(" ({k}).{ext}")));
        if !taken(&p) {
            return Ok(p);
        }
    }
    Err("no free name for it in that folder".into())
}

/// FFmpeg's arguments for one file: its picture as H.264 (`h264`: the encoder this FFmpeg has)
/// and its sound as AAC in MP4, or its sound alone as FLAC or 24-bit WAV. The input is only
/// read; `out` is written. Progress goes to standard output.
/// FFmpeg's arguments to convert `src` into `out`. Paths go as they are (a file name that isn't
/// UTF-8 reached FFmpeg changed, and couldn't be opened; ISSUES #700). `copy_picture`: the
/// picture is H.264 or HEVC, which AudioCraft reads, so it is copied into the MP4, not encoded
/// again (hours for a long 4K file, and 10-bit became 8-bit; ISSUES #699).
pub fn ffmpeg_args(src: &Path, out: &Path, item_video: bool, plan: &Plan, h264: &str, copy_picture: bool) -> Vec<std::ffi::OsString> {
    let mut a: Vec<std::ffi::OsString> = ["-hide_banner", "-nostdin", "-loglevel", "error", "-y", "-i"].iter().map(|s| s.into()).collect();
    a.push(src.as_os_str().to_owned());
    let s = |v: &[&str]| v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
    if item_video && plan.video == VideoTo::Mp4 {
        a.extend(s(&["-map", "0:v:0?", "-map", "0:a:0?", "-sn", "-dn"]));
        if copy_picture {
            a.extend(s(&["-c:v", "copy"]));
        } else {
            a.extend(s(&["-c:v", h264]));
            if h264 == "libx264" {
                a.extend(s(&["-preset", "medium", "-crf", "18"]));
            } else {
                a.extend(s(&["-b:v", "12M"]));
            }
            a.extend(s(&["-pix_fmt", "yuv420p"]));
        }
        a.extend(s(&["-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart"]));
    } else {
        a.extend(s(&["-map", "0:a:0", "-vn", "-sn", "-dn"]));
        match plan.sound {
            SoundTo::Flac => a.extend(s(&["-c:a", "flac"])),
            SoundTo::Wav => a.extend(s(&["-c:a", "pcm_s24le"])),
        }
    }
    a.extend(s(&["-progress", "pipe:1", "-nostats"]));
    a.push(out.as_os_str().to_owned());
    a
}

/// A picture AudioCraft reads that an MP4 holds as it is: H.264 and HEVC.
pub fn picture_copies_into_mp4(codec: craft_media::CodecId) -> bool {
    matches!(codec, craft_media::CodecId::H264 | craft_media::CodecId::Hevc)
}

/// The H.264 encoder an FFmpeg has: x264, then OpenH264, then the system's (Media Foundation,
/// VideoToolbox), from its `-encoders` list. `None` when it has none (an MP4 can't be made; the
/// sound alone still can).
pub fn pick_h264(encoders: &str) -> Option<&'static str> {
    let has = |name: &str| encoders.lines().any(|l| l.split_whitespace().nth(1) == Some(name));
    ["libx264", "libopenh264", "h264_mf", "h264_videotoolbox"].into_iter().find(|n| has(n))
}

/// Where a conversion is written until it is complete (beside the target, this process's id in
/// the name), then moved into place.
pub fn partial_path(out: &Path) -> PathBuf {
    let mut name = out.file_stem().map(|s| s.to_os_string()).unwrap_or_default();
    name.push(format!(".converting-{}.", std::process::id()));
    name.push(out.extension().unwrap_or_default());
    out.with_file_name(name)
}

/// What a cancelled conversion answers.
pub const CANCELLED: &str = "cancelled";

/// Run `ffmpeg` with `args` (their last one the output, here the partial file), telling
/// `progress` how far it got from its progress report (`seconds`: the file's length, if known),
/// stopping it when `cancel` is set. The original is never written; a failed or cancelled run
/// leaves no file behind.
/// The last `ERROR_KEEP` bytes of what `r` gives (read up to `ERROR_READ_CAP`), as text, with
/// bytes that are no UTF-8 (a Latin-1 file name) shown as U+FFFD: FFmpeg's reason for a failure
/// is its last line. Read in full, one such byte lost the whole message, and the output had no
/// cap (ISSUES #678).
pub fn error_tail(r: &mut impl std::io::Read) -> String {
    let mut tail: Vec<u8> = Vec::new();
    crate::ffmpeg::read_capped(r, ERROR_READ_CAP, |c| {
        tail.extend(c);
        if tail.len() > 2 * ERROR_KEEP {
            tail.drain(..tail.len() - ERROR_KEEP);
        }
        true
    });
    if tail.len() > ERROR_KEEP {
        tail.drain(..tail.len() - ERROR_KEEP);
    }
    String::from_utf8_lossy(&tail).into_owned()
}
const ERROR_KEEP: usize = 8 * 1024;
const ERROR_READ_CAP: usize = 64 << 20;

pub fn run_ffmpeg(ffmpeg: &Path, args: &[std::ffi::OsString], out: &Path, seconds: Option<f64>, progress: &dyn Fn(f32), cancel: &AtomicBool) -> Result<(), String> {
    use std::io::BufRead as _;
    let partial = partial_path(out);
    let mut args = args.to_vec();
    if let Some(last) = args.last_mut() {
        *last = partial.as_os_str().to_owned();
    }
    let mut child = crate::programs::command(ffmpeg)
        .args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("FFmpeg could not start: {e}"))?;
    // its errors are read on the side, so a long report never stalls it
    let (etx, erx) = mpsc::channel::<String>();
    if let Some(mut e) = child.stderr.take() {
        let _ = crate::par::spawn("converter-errors", move || {
            let _ = etx.send(error_tail(&mut e));
        });
    }
    // its progress lines are read on the side too, and Cancel is looked at every 50 ms: read
    // here, Cancel waited for FFmpeg's next line, so a stalled FFmpeg could not be stopped
    // (ISSUES #644)
    let (tx, lines) = std::sync::mpsc::channel::<String>();
    if let Some(out_pipe) = child.stdout.take() {
        let _ = crate::par::spawn("converter-progress", move || {
            for line in std::io::BufReader::new(out_pipe).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    let mut cancelled = false;
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            let _ = child.kill();
            break child.wait();
        }
        match lines.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(line) => {
                if let (Some(v), Some(total)) = (line.strip_prefix("out_time_us=").or_else(|| line.strip_prefix("out_time_ms=")), seconds)
                    && let Ok(us) = v.trim().parse::<f64>()
                    && total > 0.0
                {
                    progress(((us / 1e6 / total) as f32).clamp(0.0, 0.99));
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if let Ok(Some(st)) = child.try_wait() {
                    break Ok(st);
                }
            }
            // its output closed: it has ended, or is about to
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break child.wait(),
        }
    };
    // a cancelled run's error reader is left to finish on its own: a program FFmpeg started can
    // hold the pipe open after FFmpeg is stopped
    // its errors, waited for a moment at most: a program FFmpeg started can hold the pipe open
    // after FFmpeg ended (ISSUES #678, as #378)
    let err = if cancelled { String::new() } else { erx.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or_default() };
    if cancelled {
        let _ = std::fs::remove_file(&partial);
        return Err(CANCELLED.into());
    }
    if !status.map(|s| s.success()).unwrap_or(false) {
        let _ = std::fs::remove_file(&partial);
        let err = err.trim();
        return Err(if err.is_empty() { "FFmpeg could not convert it.".into() } else { err.lines().last().unwrap_or(err).to_string() });
    }
    if std::fs::metadata(&partial).map(|m| m.len() == 0).unwrap_or(true) {
        let _ = std::fs::remove_file(&partial);
        return Err("FFmpeg finished without writing anything.".into());
    }
    // the name may have been taken meanwhile: never written over
    if out.exists() {
        let _ = std::fs::remove_file(&partial);
        return Err(format!("{} appeared while converting: nothing was written over it", out.display()));
    }
    std::fs::rename(&partial, out).map_err(|e| {
        let _ = std::fs::remove_file(&partial);
        format!("Could not put the copy in place at {}: {e}", out.display())
    })?;
    progress(1.0);
    Ok(())
}

// ------------------------------------------------------------------- getting FFmpeg

/// An official FFmpeg build that can be downloaded from inside AudioCraft, pinned: its address,
/// size and SHA-256 are fixed here, and the archive is checked against them before anything in
/// it is unpacked or run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub licence: &'static str,
    /// Who publishes it (the site ffmpeg.org links to).
    pub source: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size: u64,
}

/// The builds for this system. macOS has none (use your own, e.g. from Homebrew).
pub fn builds() -> &'static [Build] {
    builds_on(std::env::consts::OS, std::env::consts::ARCH)
}

/// [`builds_for`] on a processor as `std::env::consts::ARCH` names it: the Linux build is for
/// x86_64 only (a Raspberry Pi downloaded 41 MB it could not run; ISSUES #680).
pub fn builds_on(os: &str, arch: &str) -> &'static [Build] {
    if os == "linux" && arch != "x86_64" {
        return &[];
    }
    builds_for(os)
}

/// [`builds`] for an operating system as `std::env::consts::OS` names it.
pub fn builds_for(os: &str) -> &'static [Build] {
    match os {
        "windows" => &[Build {
            id: "gyan-9.1-essentials",
            name: "FFmpeg 9.1 essentials (gyan.dev)",
            version: "9.1",
            licence: "GPL-3.0 (FFmpeg's own licence for this build)",
            source: "gyan.dev, the Windows builds linked from ffmpeg.org (github.com/GyanD/codexffmpeg)",
            url: "https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip",
            sha256: "b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd",
            size: 119_467_219,
        }],
        "linux" => &[Build {
            id: "jvs-6.0.1-amd64",
            name: "FFmpeg 6.0.1 static (John Van Sickle)",
            version: "6.0.1",
            licence: "GPL-3.0 (FFmpeg's own licence for this build)",
            source: "johnvansickle.com, the Linux static builds linked from ffmpeg.org",
            url: "https://johnvansickle.com/ffmpeg/old-releases/ffmpeg-6.0.1-amd64-static.tar.xz",
            sha256: "28268bf402f1083833ea269331587f60a242848880073be8016501d864bd07a5",
            size: 41_164_188,
        }],
        _ => &[],
    }
}

/// Where a downloaded build goes: AudioCraft's own data folder (`decoders/<build id>`).
pub fn build_folder(b: &Build) -> Option<PathBuf> {
    crate::ffmpeg::install_root().map(|r| r.join(b.id))
}

/// The downloaded copy of `b`, if it is there and AudioCraft trusts it.
pub fn downloaded(b: &Build) -> Option<PathBuf> {
    found_in(&build_folder(b)?)
}

/// The FFmpeg in a build's folder `d` (up to three folders deep), if AudioCraft trusts it: one in
/// a folder others can write to is never used (REVIEW item 194).
pub fn found_in(d: &Path) -> Option<PathBuf> {
    crate::ffmpeg::exe_below(d, 3).filter(|p| crate::ffmpeg::trusted(p))
}

/// Remove the downloaded copy of `b`.
pub fn remove_downloaded(b: &Build) -> Result<(), String> {
    let Some(d) = build_folder(b) else { return Ok(()) };
    if d.exists() {
        std::fs::remove_dir_all(&d).map_err(|e| format!("Could not remove {}: {e}", d.display()))?;
    }
    Ok(())
}

/// Install the downloaded `archive` (named `name`) into `dest`, only when its SHA-256 is
/// `expected`: a wrong or damaged download installs nothing (and runs nothing). Unpacked into a
/// staging folder first; the build is tried before it takes the place of an old one.
pub fn install_verified(archive: &Path, expected: &str, name: &str, dest: &Path, tar: &Path, cancel: &AtomicBool) -> Result<PathBuf, String> {
    let got = crate::sha256::file_hex(archive).map_err(|e| format!("Could not read the download: {e}"))?;
    if !got.eq_ignore_ascii_case(expected) {
        return Err(format!("The download of {name} does not match its published checksum (SHA-256 {got}, expected {expected}): nothing was installed. Try again later, or use your own FFmpeg."));
    }
    crate::ffmpeg::install_checked(archive, &format!("{expected}  {name}"), name, dest, tar, cancel)
}

/// Download `b` into AudioCraft's data folder, check it, install it. `progress` hears 0..1
/// (from the bytes arrived); `cancel` stops it with nothing left behind.
pub fn download(b: &Build, cancel: &AtomicBool, progress: &dyn Fn(f32)) -> Result<PathBuf, String> {
    download_with(b, cancel, progress, &fetch_with_curl)
}

/// How a build's archive is fetched into a file: `(build, archive, cancel, progress)`.
type Fetch<'a> = dyn Fn(&Build, &Path, &AtomicBool, &dyn Fn(f32)) -> Result<(), String> + 'a;

/// `download` with the fetch given (curl for real; the tests give a local copy).
fn download_with(b: &Build, cancel: &AtomicBool, progress: &dyn Fn(f32), fetch: &Fetch<'_>) -> Result<PathBuf, String> {
    let dest = build_folder(b).ok_or("AudioCraft has no private folder to keep FFmpeg in (no HOME or local application data folder).")?;
    let root = dest.parent().map(Path::to_path_buf).ok_or("no data folder")?;
    crate::ffmpeg::private_root(&root)?;
    let name = b.url.rsplit('/').next().unwrap_or(b.url);
    // this AudioCraft's own names: two windows downloading at once shared them (ISSUES #383)
    let archive = crate::speech::TempFile(root.join(format!(".{}.{}.download", b.id, std::process::id())));
    fetch(b, &archive.0, cancel, progress)?;
    progress(0.92);
    let tar = crate::programs::system_program(if cfg!(windows) { "tar.exe" } else { "tar" });
    let exe = install_verified(&archive.0, b.sha256, name, &dest, &tar, cancel)?;
    progress(1.0);
    Ok(exe)
}

/// Fetch `b`'s archive into `archive` with the system's curl (HTTPS only, size and time capped).
fn fetch_with_curl(b: &Build, archive: &Path, cancel: &AtomicBool, progress: &dyn Fn(f32)) -> Result<(), String> {
    let curl = crate::programs::system_program(if cfg!(windows) { "curl.exe" } else { "curl" });
    let mut child = crate::programs::command(&curl)
        .args(crate::ffmpeg::fetch_args(b.size))
        .arg("-o")
        .arg(archive)
        .arg(b.url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start the download (curl): {e}"))?;
    if !follow_fetch(&mut child, b.size, archive, cancel, progress)? {
        let mut err = String::new();
        if let Some(mut e) = child.stderr.take() {
            let _ = std::io::Read::read_to_string(&mut e, &mut err);
        }
        let err = err.trim();
        return Err(if err.is_empty() { "The download failed (no internet connection, or the site did not answer).".into() } else { format!("The download failed: {err}") });
    }
    Ok(())
}

/// A running fetch as `follow_fetch` sees it: curl's process (the tests give a stand-in that
/// writes the file, starting no program).
trait FetchProcess {
    /// Some(whether it succeeded) once it has ended.
    fn poll(&mut self) -> std::io::Result<Option<bool>>;
    fn kill(&mut self);
    /// Waits for it to end after `kill`.
    fn reap(&mut self);
}

impl FetchProcess for std::process::Child {
    fn poll(&mut self) -> std::io::Result<Option<bool>> {
        self.try_wait().map(|s| s.map(|s| s.success()))
    }
    fn kill(&mut self) {
        let _ = std::process::Child::kill(self);
    }
    fn reap(&mut self) {
        let _ = self.wait();
    }
}

/// Follow a fetch writing `archive` until it ends (Ok(whether it succeeded)), telling `progress`
/// of the bytes arrived. Stopped when cancelled, and once the file passes `size`, the build's
/// pinned size: curl before 8.4 (Ubuntu 22.04, Debian 12) applies `--max-filesize` only when the
/// server announces a length, and a stream without one wrote on until the time limit (ISSUES
/// #677).
fn follow_fetch(p: &mut dyn FetchProcess, size: u64, archive: &Path, cancel: &AtomicBool, progress: &dyn Fn(f32)) -> Result<bool, String> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            p.kill();
            p.reap();
            return Err(CANCELLED.into());
        }
        match p.poll() {
            Ok(Some(ok)) => return Ok(ok),
            Ok(None) => {}
            // the status can't be read (on Unix, reaped elsewhere): an error, not a loop for
            // ever (ISSUES #673)
            Err(e) => {
                p.kill();
                return Err(format!("The download could not be followed (curl): {e}"));
            }
        }
        let have = std::fs::metadata(archive).map(|m| m.len()).unwrap_or(0);
        if size > 0 && have > size {
            p.kill();
            p.reap();
            return Err(format!("The download was larger than the published size ({size} bytes) and was stopped: nothing was installed. Try again later, or use your own FFmpeg."));
        }
        progress((have as f64 / size.max(1) as f64).min(0.99) as f32 * 0.9);
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
}

/// Check an FFmpeg the person chose: a full path to a file AudioCraft trusts (REVIEW 191: on
/// Unix the person's own, writable by no one else) that runs and says its version. The version
/// line, or why it can't be used.
pub fn check_ffmpeg(path: &Path) -> Result<String, String> {
    if !path.is_absolute() || !path.is_file() {
        return Err(format!("{} is not a file.", path.display()));
    }
    if !crate::ffmpeg::trusted(path) {
        return Err(format!("{} can be changed by other accounts on this computer, so AudioCraft won't run it.", path.display()));
    }
    if !crate::ffmpeg::looks_runnable(path) {
        return Err(format!("{} is not a program this system runs.", path.display()));
    }
    let v = crate::ffmpeg::probe_version(path, crate::ffmpeg::PROBE_LIMIT).ok_or(format!("{} did not answer as FFmpeg (ffmpeg -version).", path.display()))?;
    let first = v.lines().next().unwrap_or("").trim().to_string();
    if !first.to_ascii_lowercase().starts_with("ffmpeg version") {
        return Err(format!("{} is not FFmpeg: it says \"{first}\".", path.display()));
    }
    Ok(first)
}

/// Whether AudioCraft would run the program at `p`: a full path to a file it trusts (REVIEW
/// 191) that this system runs (`looks_runnable`). Starts nothing.
fn runnable(p: &Path) -> bool {
    p.is_absolute() && p.is_file() && crate::ffmpeg::trusted(p) && crate::ffmpeg::looks_runnable(p)
}

/// The FFmpeg the converter uses: the one in the settings when AudioCraft would run it, else
/// the downloaded build. A saved path is checked as one chosen is (ISSUES #668: a cut-off 0.32
/// download, or a file others can change, was run as it was). Starts nothing.
pub fn current_ffmpeg(prefs: &crate::prefs::Prefs) -> Option<PathBuf> {
    let chosen = PathBuf::from(prefs.converter_ffmpeg.trim());
    if runnable(&chosen) {
        return Some(chosen);
    }
    builds().iter().find_map(downloaded).filter(|p| runnable(p))
}

/// What the converter knows of FFmpeg: the one it uses with its version, why another was
/// refused, and whether a downloaded copy is there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub ffmpeg: Option<PathBuf>,
    pub version: Option<String>,
    /// Why the saved choice, or the `candidate` looked at, can't be used.
    pub problem: Option<String>,
    pub has_downloaded: bool,
    /// The candidate passed (it is the one in use and is saved as the choice).
    pub candidate_ok: bool,
}

/// Find and check FFmpeg: `candidate` (just chosen or downloaded) first, then the `saved`
/// choice, then the downloaded build. It runs `ffmpeg -version` (up to 5 s each), so it runs on
/// a worker (ISSUES #669, #671: on the window thread it froze the window for each file offered,
/// and every second while the converter was open).
pub fn look_up(saved: &str, candidate: Option<&Path>) -> Found {
    let mut found = Found { has_downloaded: builds().iter().any(|b| downloaded(b).is_some()), ..Found::default() };
    if let Some(c) = candidate {
        match check_ffmpeg(c) {
            Ok(v) => {
                found.ffmpeg = Some(c.to_path_buf());
                found.version = Some(v);
                found.candidate_ok = true;
                return found;
            }
            Err(e) => found.problem = Some(e),
        }
    }
    let saved = PathBuf::from(saved.trim());
    let downloads: Vec<PathBuf> = builds().iter().filter_map(downloaded).collect();
    for p in std::iter::once(saved).filter(|p| !p.as_os_str().is_empty()).chain(downloads) {
        match check_ffmpeg(&p) {
            Ok(v) => {
                found.ffmpeg = Some(p);
                found.version = Some(v);
                return found;
            }
            Err(e) => {
                if p.exists() && found.problem.is_none() {
                    found.problem = Some(e);
                }
            }
        }
    }
    found
}

// ------------------------------------------------------------------- the window

/// The converter window's state.
pub struct Converter {
    pub items: Vec<Item>,
    /// The file it was opened for (the question at its top).
    pub asked_for: Option<(PathBuf, String)>,
    /// A build whose details are shown, waiting for Download.
    pub confirm: Option<Build>,
    pub download: Option<Job<PathBuf>>,
    pub run: Option<Run>,
    pub note: String,
    /// What the last look-up found (`look_up`); `None` until it answers.
    pub found: Option<Found>,
    /// The look-up running on a worker, started when the window opens and after a download, a
    /// removal or a choice (never on a timer: ISSUES #671).
    pub looking: Option<mpsc::Receiver<Found>>,
    /// Folders and files being looked through on a worker (`scan_with`): the answer, (files
    /// looked at, files in all), Cancel.
    pub scanning: Option<Scanning>,
}

/// A scan of added files and folders on a worker.
pub struct Scanning {
    pub done: mpsc::Receiver<Vec<Item>>,
    pub progress: Arc<(AtomicU32, AtomicU32)>,
    pub cancel: Arc<AtomicBool>,
}

/// A background job: its answer, progress (0..10,000) and cancel switch.
pub struct Job<T> {
    pub done: mpsc::Receiver<Result<T, String>>,
    pub progress: Arc<AtomicU32>,
    pub cancel: Arc<AtomicBool>,
}

/// A conversion run: (item index, new state) as each file moves on.
pub struct Run {
    pub events: mpsc::Receiver<(usize, ItemState)>,
    pub cancel: Arc<AtomicBool>,
}

impl App {
    /// Open the converter, with `files` (and the files needing conversion in folders among
    /// them) on its list.
    pub fn open_converter(&mut self, files: Vec<PathBuf>) {
        if self.extra.converter.is_none() {
            self.extra.converter = Some(Converter { items: Vec::new(), asked_for: None, confirm: None, download: None, run: None, note: String::new(), found: None, looking: None, scanning: None });
            // FFmpeg is looked up once, when the window opens (ISSUES #669)
            self.converter_look(None);
        }
        if !files.is_empty() {
            self.converter_add(files);
        }
    }

    /// Look FFmpeg up on a worker (`look_up`), `candidate` first; the answer arrives in
    /// `converter_poll`.
    pub fn converter_look(&mut self, candidate: Option<PathBuf>) {
        let Some(c) = &mut self.extra.converter else { return };
        let saved = self.prefs.converter_ffmpeg.clone();
        let (tx, rx) = mpsc::channel();
        let ctx = self.engine.ctx.clone();
        let spawned = crate::par::spawn("ffmpeg-look-up", move || {
            let _ = tx.send(look_up(&saved, candidate.as_deref()));
            if let Some(c) = &ctx {
                c.request_repaint();
            }
        });
        match spawned {
            Ok(_) => c.looking = Some(rx),
            Err(e) => c.note = format!("Could not look for FFmpeg: {e}"),
        }
    }

    /// A file AudioCraft can't read was opened: the converter opens with it on its list, asking
    /// "AudioCraft can't read WMA sound. Convert it?".
    pub fn offer_conversion(&mut self, path: &Path, what: &str) {
        // the file is known to be unreadable: it goes on the list as it is, unopened
        self.open_converter(Vec::new());
        if let Some(c) = &mut self.extra.converter {
            if !c.items.iter().any(|i| i.path == path) {
                c.items.push(Item { path: path.to_path_buf(), what: what.to_string(), video: false, state: ItemState::Waiting });
            }
            c.asked_for = Some((path.to_path_buf(), what.to_string()));
        }
        self.status = format!("AudioCraft can't read {what}: {} can be converted (File > Convert Unsupported Files)", path.display());
    }

    /// Start converting every waiting file with the current settings.
    pub fn converter_start(&mut self) -> Result<(), String> {
        let ffmpeg = current_ffmpeg(&self.prefs).ok_or("Get FFmpeg first: download it, or choose the one you have.")?;
        let plan = self.converter_plan();
        let Some(c) = &mut self.extra.converter else { return Err("The converter is not open.".into()) };
        if c.run.is_some() {
            return Err("A conversion is already running.".into());
        }
        if RUNS.load(Ordering::SeqCst) > 0 {
            return Err("The conversion from before is still stopping: try again in a moment.".into());
        }
        let jobs: Vec<(usize, Item)> = c.items.iter().cloned().enumerate().filter(|(_, i)| !matches!(i.state, ItemState::Done(_))).collect();
        if jobs.is_empty() {
            return Err("Add the files to convert first.".into());
        }
        for (k, _) in &jobs {
            c.items[*k].state = ItemState::Waiting;
        }
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let ctx = self.engine.ctx.clone();
        let spawned = std::thread::Builder::new().name("converter".into()).spawn(move || {
            convert_all(&ffmpeg, &jobs, &plan, &stop, &|k, s| {
                let _ = tx.send((k, s));
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            });
        });
        if let Err(e) = spawned {
            return Err(format!("Could not start converting: {e}"));
        }
        c.run = Some(Run { events: rx, cancel });
        c.asked_for = None;
        Ok(())
    }

    /// The settings of a run, from the preferences.
    pub fn converter_plan(&self) -> Plan {
        let p = &self.prefs;
        Plan {
            sound: if p.converter_wav { SoundTo::Wav } else { SoundTo::Flac },
            video: if p.converter_sound_only { VideoTo::SoundOnly } else { VideoTo::Mp4 },
            folder: Some(PathBuf::from(p.converter_folder.trim())).filter(|f| f.is_absolute()),
            rename: !p.converter_skip_taken,
        }
    }

    /// Download the build `b` in the background.
    pub fn converter_download(&mut self, b: Build) {
        let (tx, rx) = mpsc::channel();
        let progress = Arc::new(AtomicU32::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let (p, c) = (progress.clone(), cancel.clone());
        let ctx = self.engine.ctx.clone();
        let spawned = std::thread::Builder::new().name("ffmpeg-download".into()).spawn(move || {
            let r = download(&b, &c, &|f| {
                p.store((f.clamp(0.0, 1.0) * 10_000.0) as u32, Ordering::Relaxed);
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            });
            let _ = tx.send(r);
        });
        if let Some(conv) = &mut self.extra.converter {
            conv.confirm = None;
            match spawned {
                Ok(_) => conv.download = Some(Job { done: rx, progress, cancel }),
                Err(e) => conv.note = format!("Could not start the download: {e}"),
            }
        }
    }

    /// Use the FFmpeg at `path` once its check passes (on a worker), and remember it.
    pub fn converter_use_own(&mut self, path: &Path) {
        if let Some(c) = &mut self.extra.converter {
            c.note = format!("Checking {}...", path.display());
        }
        self.converter_look(Some(path.to_path_buf()));
    }

    /// Take the background jobs' news (download, conversions).
    pub fn converter_poll(&mut self) {
        let mut chosen: Option<PathBuf> = None;
        let mut look_at: Option<PathBuf> = None;
        let Some(c) = &mut self.extra.converter else { return };
        if let Some(rx) = &c.looking {
            match rx.try_recv() {
                Ok(f) => {
                    c.looking = None;
                    if f.candidate_ok {
                        chosen = f.ffmpeg.clone();
                        c.note = format!("Using {}", f.ffmpeg.as_deref().unwrap_or(Path::new("")).display());
                    } else if let Some(p) = &f.problem {
                        c.note = p.clone();
                    }
                    c.found = Some(f);
                }
                Err(mpsc::TryRecvError::Disconnected) => c.looking = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(sc) = &c.scanning {
            match sc.done.try_recv() {
                Ok(items) => {
                    let n = items.len();
                    let cancelled = sc.cancel.load(Ordering::Relaxed);
                    c.scanning = None;
                    for i in items {
                        if !c.items.iter().any(|x| x.path == i.path) {
                            c.items.push(i);
                        }
                    }
                    c.note = match (n, cancelled) {
                        (_, true) => format!("Stopped looking: {n} files added."),
                        (0, _) => "Nothing there needs converting: AudioCraft reads those files already.".into(),
                        _ => format!("{n} files added."),
                    };
                }
                Err(mpsc::TryRecvError::Disconnected) => c.scanning = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(job) = &c.download {
            match job.done.try_recv() {
                Ok(Ok(exe)) => {
                    c.download = None;
                    c.note = format!("FFmpeg is ready: {}", exe.display());
                    // checked on a worker, and saved as the choice when it passes
                    look_at = Some(exe);
                }
                Ok(Err(e)) => {
                    c.download = None;
                    c.note = if e == CANCELLED { "The download was cancelled; nothing was installed.".into() } else { e };
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    c.download = None;
                    c.note = "The download stopped before it finished.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(run) = &c.run {
            let mut finished = false;
            loop {
                match run.events.try_recv() {
                    Ok((k, s)) => {
                        if let Some(i) = c.items.get_mut(k) {
                            i.state = s;
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        finished = true;
                        break;
                    }
                }
            }
            if finished {
                c.run = None;
                let (done, skipped, failed) = summary(&c.items);
                c.note = format!("{done} converted, {skipped} skipped, {failed} failed.");
            }
        }
        if let Some(exe) = chosen {
            self.prefs.converter_ffmpeg = exe.to_string_lossy().to_string();
            self.save_prefs();
        }
        if let Some(exe) = look_at {
            self.converter_look(Some(exe));
        }
    }

    /// Open every converted copy in AudioCraft.
    pub fn converter_open_converted(&mut self) {
        let done: Vec<PathBuf> = self
            .extra
            .converter
            .as_ref()
            .map(|c| c.items.iter().filter_map(|i| if let ItemState::Done(p) = &i.state { Some(p.clone()) } else { None }).collect())
            .unwrap_or_default();
        for p in done {
            self.open_path(&p);
        }
    }

    /// The converter window, drawn each frame while it is open.
    pub fn converter_window(&mut self, ctx: &egui::Context) {
        self.converter_poll();
        let Some(c) = &self.extra.converter else { return };
        let busy = c.run.is_some() || c.scanning.is_some();
        let has_downloaded = c.found.as_ref().is_some_and(|f| f.has_downloaded);
        let mut act: Vec<Act> = Vec::new();
        let mut open = true;
        let downloads = builds();
        let mut wav = self.prefs.converter_wav;
        let mut sound_only = self.prefs.converter_sound_only;
        let mut skip_taken = self.prefs.converter_skip_taken;
        let mut folder = self.prefs.converter_folder.clone();
        // the footer's buttons (Convert / Cancel Converting, Open Converted, Close): pressed in the
        // footer, acted on after the window (the body holds `act`)
        let any_done = c.items.iter().any(|i| matches!(i.state, ItemState::Done(_)));
        let pressed: std::cell::Cell<Option<u8>> = std::cell::Cell::new(None);
        let footer = |ui: &mut egui::Ui| {
            ui.horizontal(|ui| {
                if busy {
                    if crate::cw::button(ui, "Cancel Converting").clicked() {
                        pressed.set(Some(1));
                    }
                } else if crate::cw::button(ui, "Convert").clicked() {
                    pressed.set(Some(0));
                }
                if any_done && !busy && crate::cw::button(ui, "Open Converted").clicked() {
                    pressed.set(Some(2));
                }
                if crate::cw::button(ui, "Close").clicked() {
                    pressed.set(Some(3));
                }
            });
        };
        crate::cw::tool_window_footed(ctx, "Convert Unsupported Files", "converter", &mut open, egui::vec2(640.0, 470.0), footer, |ui| {
                ui.set_min_width(560.0);
                let look = crate::cw::Look::new();
                if let Some((p, what)) = &c.asked_for {
                    crate::cw::text_as(ui, format!("AudioCraft can't read {what}. Convert it?"), look.strong());
                    crate::cw::text_as(ui, p.display().to_string(), look.caption().muted());
                    ui.add_space(6.0);
                }
                // FFmpeg
                crate::cw::text_as(ui, "FFmpeg", look.strong());
                let _ = match (&c.found, &c.looking) {
                    (_, Some(_)) => crate::cw::text_as(ui, "Checking FFmpeg...", look.caption().muted()),
                    (Some(Found { ffmpeg: Some(p), version: Some(v), .. }), _) => crate::cw::text_as(ui, format!("{v}\n{}", p.display()), look.caption()),
                    (Some(Found { problem: Some(why), .. }), _) => crate::cw::text_as(ui, format!("Not usable: {why}"), look.caption()),
                    _ => crate::cw::text_as(ui, "Not set up. AudioCraft reads video and sound itself; FFmpeg is only needed here, to convert the formats it can't read.", look.caption().muted()),
                };
                if let Some(job) = &c.download {
                    let f = job.progress.load(Ordering::Relaxed) as f32 / 10_000.0;
                    ui.horizontal(|ui| {
                        use craft_ui::contract::Show as _;
                        ui.allocate_ui_with_layout(egui::vec2(360.0, 14.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            craft_ui::display::Progress::new(f).show(ui);
                        });
                        crate::cw::text_as(ui, format!("{:.0} %", f * 100.0), look.caption());
                        if crate::cw::button(ui, "Cancel").clicked() {
                            act.push(Act::CancelDownload);
                        }
                    });
                } else if let Some(b) = &c.confirm {
                    crate::cw::text_as(ui, b.name, look.strong());
                    crate::cw::text_as(
                        ui,
                        format!(
                            "Version {}, {:.0} MB, from {}.\nLicence: {}.\nIt is checked against its published SHA-256 before anything in it runs, and kept in AudioCraft's own data folder.\n{}",
                            b.version,
                            b.size as f64 / 1e6,
                            b.source,
                            b.licence,
                            b.url
                        ),
                        look.caption(),
                    );
                    ui.horizontal(|ui| {
                        if crate::cw::button(ui, "Download").clicked() {
                            act.push(Act::Download(*b));
                        }
                        if crate::cw::button(ui, "Cancel").clicked() {
                            act.push(Act::CloseConfirm);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        for b in downloads {
                            if crate::cw::button(ui, "Download FFmpeg...").on_hover_text(b.name).clicked() {
                                act.push(Act::Confirm(*b));
                            }
                        }
                        if crate::cw::button(ui, "Use My Own...").on_hover_text("Choose an ffmpeg program already on this computer").clicked() {
                            act.push(Act::ChooseOwn);
                        }
                        if has_downloaded && crate::cw::button(ui, "Remove Downloaded Copy").clicked() {
                            act.push(Act::RemoveDownloaded);
                        }
                    });
                    if downloads.is_empty() {
                        crate::cw::text_as(ui, "No download is offered on this system: install FFmpeg (for example with Homebrew: brew install ffmpeg), then choose it with Use My Own.", look.caption().muted());
                    }
                }
                ui.add_space(8.0);
                // files
                crate::cw::text_as(ui, "Files", look.strong());
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if crate::cw::button(ui, "Add Files...").clicked() {
                            act.push(Act::AddFiles);
                        }
                        if crate::cw::button(ui, "Add Folder...").on_hover_text("Every file in it and its sub-folders that needs converting").clicked() {
                            act.push(Act::AddFolder);
                        }
                        if crate::cw::button(ui, "Clear List").clicked() {
                            act.push(Act::Clear);
                        }
                    });
                });
                if let Some(sc) = &c.scanning {
                    let (seen, total) = (sc.progress.0.load(Ordering::Relaxed), sc.progress.1.load(Ordering::Relaxed));
                    ui.horizontal(|ui| {
                        crate::cw::text_as(ui, if total > 0 { format!("Looking through the files: {seen} of {total}...") } else { "Looking for files...".to_string() }, look.caption());
                        if crate::cw::button(ui, "Stop").clicked() {
                            act.push(Act::CancelScan);
                        }
                    });
                }
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    if c.items.is_empty() {
                        crate::cw::text_as(ui, "No files yet. Files AudioCraft reads already are left off the list.", look.caption().muted());
                    }
                    for i in &c.items {
                        let name = i.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        let state = match &i.state {
                            ItemState::Waiting => "waiting".to_string(),
                            ItemState::Running(f) => format!("converting {:.0} %", f * 100.0),
                            ItemState::Done(p) => format!("done: {}", p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()),
                            ItemState::Skipped(w) => format!("skipped: {w}"),
                            ItemState::Failed(w) => format!("failed: {w}"),
                        };
                        crate::cw::text_as(ui, format!("{name}  ·  {}  ·  {state}", i.what), look.caption()).on_hover_text(i.path.display().to_string());
                    }
                });
                ui.add_space(8.0);
                // settings
                crate::cw::text_as(ui, "Convert to", look.strong());
                ui.add_enabled_ui(!busy, |ui| {
                    ui.horizontal(|ui| {
                        crate::cw::text_as(ui, "Sound:", look.muted());
                        crate::cw::radio_value(ui, &mut wav, false, "FLAC (lossless)");
                        crate::cw::radio_value(ui, &mut wav, true, "WAV");
                    });
                    ui.horizontal(|ui| {
                        crate::cw::text_as(ui, "Video:", look.muted());
                        crate::cw::radio_value(ui, &mut sound_only, false, "MP4 (H.264 + AAC)");
                        crate::cw::radio_value(ui, &mut sound_only, true, "Sound only");
                    });
                    ui.horizontal(|ui| {
                        crate::cw::text_as(ui, "Write to:", look.muted());
                        let mut beside = folder.trim().is_empty();
                        if crate::cw::radio_value(ui, &mut beside, true, "Beside the original").clicked() {
                            folder.clear();
                        }
                        if crate::cw::radio_value(ui, &mut beside, false, "A folder...").clicked() {
                            act.push(Act::ChooseFolder);
                        }
                        if !folder.trim().is_empty() {
                            crate::cw::text_as(ui, folder.clone(), look.caption());
                        }
                    });
                    ui.horizontal(|ui| {
                        crate::cw::text_as(ui, "Name taken:", look.muted());
                        crate::cw::radio_value(ui, &mut skip_taken, false, "Add a number");
                        crate::cw::radio_value(ui, &mut skip_taken, true, "Skip the file");
                    });
                });
                crate::cw::text_as(ui, "The originals are never changed or removed.", look.caption().muted());
                if !c.note.is_empty() {
                    ui.add_space(4.0);
                    crate::cw::text_as(ui, c.note.clone(), look.caption());
                }
            });
        match pressed.get() {
            Some(0) => act.push(Act::Convert),
            Some(1) => act.push(Act::CancelRun),
            Some(2) => act.push(Act::OpenConverted),
            Some(3) => open = false,
            _ => {}
        }
        // the settings are kept for the next time
        if (wav, sound_only, skip_taken, &folder) != (self.prefs.converter_wav, self.prefs.converter_sound_only, self.prefs.converter_skip_taken, &self.prefs.converter_folder) {
            self.prefs.converter_wav = wav;
            self.prefs.converter_sound_only = sound_only;
            self.prefs.converter_skip_taken = skip_taken;
            self.prefs.converter_folder = folder;
            self.save_prefs();
        }
        for a in act {
            self.converter_act(a);
        }
        if !open {
            if let Some(c) = &self.extra.converter {
                if let Some(r) = &c.run {
                    r.cancel.store(true, Ordering::Relaxed);
                }
                if let Some(d) = &c.download {
                    d.cancel.store(true, Ordering::Relaxed);
                }
                if let Some(sc) = &c.scanning {
                    sc.cancel.store(true, Ordering::Relaxed);
                }
            }
            self.extra.converter = None;
        }
    }

    /// What a click in the converter window asked for.
    pub fn converter_act(&mut self, a: Act) {
        let note = |app: &mut App, s: String| {
            if let Some(c) = &mut app.extra.converter {
                c.note = s;
            }
        };
        match a {
            Act::Confirm(b) => {
                if let Some(c) = &mut self.extra.converter {
                    c.confirm = Some(b);
                }
            }
            Act::CloseConfirm => {
                if let Some(c) = &mut self.extra.converter {
                    c.confirm = None;
                }
            }
            Act::Download(b) => self.converter_download(b),
            Act::CancelDownload => {
                if let Some(d) = self.extra.converter.as_ref().and_then(|c| c.download.as_ref()) {
                    d.cancel.store(true, Ordering::Relaxed);
                }
            }
            Act::ChooseOwn => {
                let picked = match self.extra.test_save_path.take() {
                    Some(p) => Some(p),
                    None => rfd::FileDialog::new().set_title("Choose FFmpeg").ask_file(),
                };
                if let Some(p) = picked {
                    self.converter_use_own(&p);
                }
            }
            Act::RemoveDownloaded => {
                for b in builds() {
                    let was = downloaded(b);
                    match remove_downloaded(b) {
                        Ok(()) => {
                            if was.as_ref().is_some_and(|w| Path::new(self.prefs.converter_ffmpeg.trim()) == w.as_path()) {
                                self.prefs.converter_ffmpeg.clear();
                                self.save_prefs();
                            }
                            note(self, "The downloaded FFmpeg was removed.".into());
                        }
                        Err(e) => note(self, e),
                    }
                }
                self.converter_look(None);
            }
            Act::AddFiles => {
                if let Some(files) = rfd::FileDialog::new().ask_files() {
                    self.converter_add(files);
                }
            }
            Act::AddFolder => {
                if let Some(dir) = rfd::FileDialog::new().ask_folder() {
                    self.converter_add(vec![dir]);
                }
            }
            Act::Clear => {
                if let Some(c) = &mut self.extra.converter {
                    c.items.clear();
                    c.asked_for = None;
                }
            }
            Act::ChooseFolder => {
                if let Some(dir) = rfd::FileDialog::new().ask_folder() {
                    self.prefs.converter_folder = dir.to_string_lossy().to_string();
                    self.save_prefs();
                }
            }
            Act::Convert => {
                if let Err(e) = self.converter_start() {
                    note(self, e);
                }
            }
            Act::CancelRun => {
                if let Some(r) = self.extra.converter.as_ref().and_then(|c| c.run.as_ref()) {
                    r.cancel.store(true, Ordering::Relaxed);
                }
            }
            Act::OpenConverted => self.converter_open_converted(),
            Act::CancelScan => {
                if let Some(sc) = self.extra.converter.as_ref().and_then(|c| c.scanning.as_ref()) {
                    sc.cancel.store(true, Ordering::Relaxed);
                }
            }
        }
    }

    /// Add `paths` (files, folders) to the list; files AudioCraft already reads are left off,
    /// and the note says how many.
    /// The files are looked through on a worker (`scan_with`); they join the list in
    /// `converter_poll`.
    pub fn converter_add(&mut self, paths: Vec<PathBuf>) {
        let Some(c) = &mut self.extra.converter else { return };
        if c.scanning.is_some() {
            c.note = "Still looking through the files added before.".into();
            return;
        }
        let (tx, rx) = mpsc::channel();
        let progress = Arc::new((AtomicU32::new(0), AtomicU32::new(0)));
        let cancel = Arc::new(AtomicBool::new(false));
        let (p, stop) = (progress.clone(), cancel.clone());
        let ctx = self.engine.ctx.clone();
        let spawned = crate::par::spawn("converter-scan", move || {
            let found = scan_with(&paths, &stop, &|seen, total| {
                p.0.store(seen as u32, Ordering::Relaxed);
                p.1.store(total as u32, Ordering::Relaxed);
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            });
            let _ = tx.send(found);
            if let Some(c) = &ctx {
                c.request_repaint();
            }
        });
        match spawned {
            Ok(_) => c.scanning = Some(Scanning { done: rx, progress, cancel }),
            Err(e) => c.note = format!("Could not look through the files: {e}"),
        }
    }
}

/// A click in the converter window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Confirm(Build),
    CloseConfirm,
    Download(Build),
    CancelDownload,
    ChooseOwn,
    RemoveDownloaded,
    AddFiles,
    AddFolder,
    Clear,
    ChooseFolder,
    Convert,
    CancelRun,
    OpenConverted,
    CancelScan,
}

/// How a run ended: (converted, skipped, failed).
pub fn summary(items: &[Item]) -> (usize, usize, usize) {
    let count = |f: fn(&ItemState) -> bool| items.iter().filter(|i| f(&i.state)).count();
    (count(|s| matches!(s, ItemState::Done(_))), count(|s| matches!(s, ItemState::Skipped(_))), count(|s| matches!(s, ItemState::Failed(_))))
}

/// Convert `jobs` one after the other with `ffmpeg` (tells `tell` each file's state as it
/// moves). A cancel stops the running file (its partial copy removed) and skips the rest.
/// How many conversion runs are working (a closed window's run goes on to its end, or its
/// cancel): a new run waits for them, so two never write the same half-written file (its name
/// holds only the process id; ISSUES #696).
pub static RUNS: AtomicU32 = AtomicU32::new(0);

// The runs working on this thread, for the tests: `RUNS` is shared by every test running at
// once, so another test's run could make a check pass (ISSUES #751).
#[cfg(test)]
thread_local! {
    static RUNS_HERE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

struct RunCount;
impl RunCount {
    fn new() -> RunCount {
        RUNS.fetch_add(1, Ordering::SeqCst);
        #[cfg(test)]
        RUNS_HERE.with(|c| c.set(c.get() + 1));
        RunCount
    }
}
impl Drop for RunCount {
    fn drop(&mut self) {
        RUNS.fetch_sub(1, Ordering::SeqCst);
        #[cfg(test)]
        RUNS_HERE.with(|c| c.set(c.get().saturating_sub(1)));
    }
}

/// FFmpeg's arguments for one file of a run, and its length when known (for the progress): a
/// picture AudioCraft reads (H.264, HEVC) is copied, not encoded again (ISSUES #699).
fn args_for(item: &Item, out: &Path, plan: &Plan, h264: &str) -> (Vec<std::ffi::OsString>, Option<f64>) {
    let movie = crate::movie::Movie::open(&item.path).ok();
    let seconds = movie.as_ref().map(|m| m.duration).filter(|d| *d > 0.0);
    let copy_picture = movie.as_ref().and_then(|m| m.video.as_ref()).is_some_and(|v| picture_copies_into_mp4(v.params.codec));
    (ffmpeg_args(&item.path, out, item.video, plan, h264, copy_picture), seconds)
}

pub fn convert_all(ffmpeg: &Path, jobs: &[(usize, Item)], plan: &Plan, cancel: &AtomicBool, tell: &dyn Fn(usize, ItemState)) {
    let _running = RunCount::new();
    // the H.264 encoder this FFmpeg has, asked once
    let h264 = if jobs.iter().any(|(_, i)| i.video) && plan.video == VideoTo::Mp4 {
        // bounded like the version probe: 30 s at most, 1 MB of output, and Cancel stops it
        // (ISSUES #670)
        crate::ffmpeg::run_bounded(ffmpeg, &["-hide_banner", "-encoders"], std::time::Duration::from_secs(30), 1 << 20, Some(cancel)).and_then(|o| pick_h264(&o))
    } else {
        None
    };
    for (k, item) in jobs {
        if cancel.load(Ordering::Relaxed) {
            tell(*k, ItemState::Skipped("cancelled".into()));
            continue;
        }
        let out = match output_path(&item.path, plan.folder.as_deref(), plan.ext(item), plan.rename) {
            Ok(p) => p,
            Err(why) => {
                tell(*k, ItemState::Skipped(why));
                continue;
            }
        };
        let as_mp4 = item.video && plan.video == VideoTo::Mp4;
        let enc = match (as_mp4, h264) {
            (true, None) => {
                tell(*k, ItemState::Failed("this FFmpeg has no H.264 encoder: choose Sound only, or another FFmpeg".into()));
                continue;
            }
            (_, e) => e.unwrap_or("libx264"),
        };
        tell(*k, ItemState::Running(0.0));
        let (args, seconds) = args_for(item, &out, plan, enc);
        let r = run_ffmpeg(ffmpeg, &args, &out, seconds, &|f| tell(*k, ItemState::Running(f)), cancel);
        tell(
            *k,
            match r {
                Ok(()) => ItemState::Done(out),
                Err(e) if e == CANCELLED => ItemState::Skipped("cancelled".into()),
                Err(e) => ItemState::Failed(e),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("video").join(name)
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ac-conv-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A stand-in FFmpeg (a script, never a program): `mode` "ok" writes its last argument,
    /// "fail" says why and fails, "slow" waits a few seconds first (for Cancel).
    fn fake_ffmpeg(dir: &Path, mode: &str) -> PathBuf {
        #[cfg(windows)]
        {
            let p = dir.join(format!("fake-{mode}.cmd"));
            if mode == "fail8" {
                // an error line with a byte that is no UTF-8 (an ANSI file name)
                std::fs::write(&p, b"@echo Invalid data found in caf\xe9.wma 1>&2\r\n@exit /b 1\r\n").unwrap();
                return p;
            }
            let body = match mode {
                "wait" => "@ping -n 6 127.0.0.1 >nul\r\n@exit /b 0\r\n".to_string(),
                "fail" => "@echo Invalid data found when processing input 1>&2\r\n@exit /b 1\r\n".to_string(),
                "slow" => "@for %%a in (%*) do @set last=%%a\r\n@echo out_time_us=500000\r\n@ping -n 6 127.0.0.1 >nul\r\n@echo converted> %last%\r\n@exit /b 0\r\n".to_string(),
                _ => "@for %%a in (%*) do @set last=%%a\r\n@echo out_time_us=500000\r\n@echo converted> %last%\r\n@exit /b 0\r\n".to_string(),
            };
            std::fs::write(&p, body).unwrap();
            p
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let p = dir.join(format!("fake-{mode}"));
            if mode == "fail8" {
                std::fs::write(&p, b"#!/bin/sh\nprintf 'Invalid data found in caf\\351.wma\\n' >&2\nexit 1\n").unwrap();
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).unwrap();
                return p;
            }
            let body = match mode {
                "wait" => "#!/bin/sh\nsleep 5\n".to_string(),
                "fail" => "#!/bin/sh\necho 'Invalid data found when processing input' >&2\nexit 1\n".to_string(),
                "slow" => "#!/bin/sh\nfor last; do :; done\necho out_time_us=500000\nsleep 5\necho converted > \"$last\"\n".to_string(),
                _ => "#!/bin/sh\nfor last; do :; done\necho out_time_us=500000\necho converted > \"$last\"\n".to_string(),
            };
            std::fs::write(&p, body).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).unwrap();
            p
        }
    }

    fn plan() -> Plan {
        Plan { sound: SoundTo::Flac, video: VideoTo::Mp4, folder: None, rename: true }
    }

    #[test]
    fn unreadable_files_are_found_and_readable_ones_left_off() {
        let d = temp("scan");
        for f in ["tone.wma", "tone.amr", "wmv2-wmav2.wmv", "h264-dts.mkv", "mpeg4-mp3.avi", "h264-aac.mp4", "vp9-opus.webm"] {
            std::fs::copy(fixture(f), d.join(f)).unwrap();
        }
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::copy(fixture("flv1-mp3.flv"), d.join("sub").join("old.flv")).unwrap();
        let found = scan(std::slice::from_ref(&d));
        let names: Vec<String> = found.iter().map(|i| i.path.file_name().unwrap().to_string_lossy().to_string()).collect();
        for want in ["tone.wma", "tone.amr", "wmv2-wmav2.wmv", "h264-dts.mkv", "mpeg4-mp3.avi", "old.flv"] {
            assert!(names.contains(&want.to_string()), "{want} in {names:?}");
        }
        assert!(!names.iter().any(|n| n == "h264-aac.mp4" || n == "vp9-opus.webm"), "readable files are left off: {names:?}");
        let dts = found.iter().find(|i| i.path.ends_with("h264-dts.mkv")).unwrap();
        assert!(dts.what.contains("DTS") && dts.video, "{dts:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn output_names_never_take_the_original_or_a_taken_name() {
        let d = temp("names");
        let src = d.join("song.wma");
        std::fs::write(&src, b"x").unwrap();
        assert_eq!(output_path(&src, None, "flac", true).unwrap(), d.join("song.flac"));
        std::fs::write(d.join("song.flac"), b"taken").unwrap();
        assert_eq!(output_path(&src, None, "flac", true).unwrap(), d.join("song (2).flac"));
        assert!(output_path(&src, None, "flac", false).is_err(), "skipped when asked to");
        // the same extension as the original: never the original itself
        let wav = d.join("take.wav");
        std::fs::write(&wav, b"x").unwrap();
        assert_eq!(output_path(&wav, None, "wav", true).unwrap(), d.join("take (2).wav"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn ffmpeg_arguments_make_mp4_or_the_sound_alone() {
        let p = plan();
        let join = |a: Vec<std::ffi::OsString>| a.iter().map(|x| x.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
        let s = join(ffmpeg_args(Path::new("in.wmv"), Path::new("out.mp4"), true, &p, "libx264", false));
        assert!(s.contains("-c:v libx264") && s.contains("-c:a aac") && s.ends_with("out.mp4"), "{s}");
        // ISSUES #699: a picture AudioCraft reads is copied, only the sound converted
        let s = join(ffmpeg_args(Path::new("in.mkv"), Path::new("out.mp4"), true, &p, "libx264", true));
        assert!(s.contains("-c:v copy") && !s.contains("libx264") && !s.contains("yuv420p") && s.contains("-c:a aac"), "{s}");
        let s = join(ffmpeg_args(Path::new("in.wma"), Path::new("out.flac"), false, &p, "libx264", false));
        assert!(s.contains("-vn") && s.contains("-c:a flac") && !s.contains("-c:v"), "{s}");
        let wav = Plan { sound: SoundTo::Wav, video: VideoTo::SoundOnly, ..p };
        assert_eq!(wav.ext(&Item { path: "a.wmv".into(), what: String::new(), video: true, state: ItemState::Waiting }), "wav");
        assert_eq!(pick_h264(" V....D libopenh264  OpenH264\n V....D mpeg4 MPEG-4"), Some("libopenh264"));
        assert_eq!(pick_h264(" V....D mpeg4 MPEG-4"), None);
    }

    /// The convert flow with a stand-in FFmpeg: a copy beside the original, the original
    /// untouched; a failure says why and leaves nothing; a cancel removes the partial copy.
    #[test]
    fn converting_writes_a_copy_and_never_touches_the_original() {
        let d = temp("convert");
        let src = d.join("tone.wma");
        std::fs::copy(fixture("tone.wma"), &src).unwrap();
        let before = std::fs::read(&src).unwrap();
        let item = Item { path: src.clone(), what: "WMA sound".into(), video: false, state: ItemState::Waiting };
        let states = std::sync::Mutex::new(Vec::new());
        convert_all(&fake_ffmpeg(&d, "ok"), &[(0, item.clone())], &plan(), &AtomicBool::new(false), &|k, s| states.lock().unwrap().push((k, s)));
        let last = states.lock().unwrap().last().cloned();
        assert_eq!(last, Some((0, ItemState::Done(d.join("tone.flac")))), "{:?}", states.lock().unwrap());
        assert!(d.join("tone.flac").is_file());
        assert_eq!(std::fs::read(&src).unwrap(), before, "the original is untouched");
        // a failure: why, and no file
        let states = std::sync::Mutex::new(Vec::new());
        convert_all(&fake_ffmpeg(&d, "fail"), &[(0, item.clone())], &plan(), &AtomicBool::new(false), &|k, s| states.lock().unwrap().push((k, s)));
        match states.lock().unwrap().last() {
            Some((0, ItemState::Failed(why))) => assert!(why.contains("Invalid data"), "{why}"),
            other => panic!("{other:?}"),
        }
        assert!(!d.join("tone (2).flac").exists() && !partial_path(&d.join("tone (2).flac")).exists());
        // a cancel while it runs: no copy, no partial file
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        let stopper = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(700));
            c2.store(true, Ordering::Relaxed);
        });
        let states = std::sync::Mutex::new(Vec::new());
        let started = std::time::Instant::now();
        convert_all(&fake_ffmpeg(&d, "slow"), &[(0, item.clone())], &plan(), &cancel, &|k, s| states.lock().unwrap().push((k, s)));
        // ISSUES #644: the stand-in prints one line and then waits 5 s; Cancel stops it then,
        // not when it prints again or ends
        assert!(started.elapsed() < std::time::Duration::from_secs(4), "cancel took {:?}", started.elapsed());
        let _ = stopper.join();
        assert_eq!(states.lock().unwrap().last().cloned(), Some((0, ItemState::Skipped("cancelled".into()))));
        assert!(!d.join("tone (2).flac").exists() && !partial_path(&d.join("tone (2).flac")).exists());
        assert_eq!(std::fs::read(&src).unwrap(), before);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #670: the `-encoders` question that starts a video conversion stops at Cancel (the
    /// stand-in waits 5 s and writes nothing); the run then skips its files.
    #[test]
    fn issue670_cancel_stops_the_encoders_question() {
        let d = temp("encoders");
        let src = d.join("clip.wmv");
        std::fs::write(&src, b"not read").unwrap();
        let item = Item { path: src, what: "WMV video".into(), video: true, state: ItemState::Waiting };
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        let stopper = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(500));
            c2.store(true, Ordering::Relaxed);
        });
        let states = std::sync::Mutex::new(Vec::new());
        let started = std::time::Instant::now();
        convert_all(&fake_ffmpeg(&d, "wait"), &[(0, item)], &plan(), &cancel, &|k, s| states.lock().unwrap().push((k, s)));
        assert!(started.elapsed() < std::time::Duration::from_secs(3), "took {:?}", started.elapsed());
        let _ = stopper.join();
        assert_eq!(states.lock().unwrap().last().cloned(), Some((0, ItemState::Skipped("cancelled".into()))));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #668: a saved FFmpeg is checked before it is used (on Windows a text file named
    /// ffmpeg.exe, on Unix a program in a folder others can write to). Nothing is run.
    #[test]
    fn issue668_a_saved_ffmpeg_is_checked_before_it_runs() {
        let d = crate::ffmpeg::private_test_dir("issue668");
        #[cfg(windows)]
        let bad = {
            let p = d.join("ffmpeg.exe");
            std::fs::write(&p, b"not a program").unwrap();
            p
        };
        #[cfg(unix)]
        let bad = {
            use std::os::unix::fs::PermissionsExt as _;
            let open = d.join("open");
            std::fs::create_dir_all(&open).unwrap();
            std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
            let p = open.join("ffmpeg");
            std::fs::write(&p, b"#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            p
        };
        let prefs = crate::prefs::Prefs { converter_ffmpeg: bad.to_string_lossy().to_string(), ..Default::default() };
        assert_eq!(current_ffmpeg(&prefs), None, "the saved file is not used");
        let found = look_up(&prefs.converter_ffmpeg, None);
        assert_eq!(found.ffmpeg, None);
        assert!(found.problem.is_some(), "and the window says why");
        let mut h = crate::tests_app::Harness::new(false, false);
        h.app.prefs = prefs;
        h.app.open_converter(Vec::new());
        assert!(h.app.converter_start().is_err(), "Convert refuses it");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #669, #671, #687: FFmpeg is looked up once, on a worker, when the window opens, not
    /// again for each file offered nor on a timer; added folders are looked through on a worker.
    #[test]
    fn issue669_the_converter_looks_things_up_off_the_window_thread() {
        let mut h = crate::tests_app::Harness::new(false, false);
        h.app.open_converter(Vec::new());
        assert!(h.app.extra.converter.as_ref().is_some_and(|c| c.looking.is_some()), "the look-up runs on a worker");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while h.app.extra.converter.as_ref().is_some_and(|c| c.looking.is_some() || c.found.is_none()) && std::time::Instant::now() < deadline {
            h.frames(1);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(h.app.extra.converter.as_ref().is_some_and(|c| c.found.is_some()), "it answered");
        for name in ["a.wma", "b.wma", "c.wmv"] {
            h.app.offer_conversion(Path::new(name), "WMA sound");
            assert!(h.app.extra.converter.as_ref().is_some_and(|c| c.looking.is_none()), "no new look-up for {name}");
        }
        h.frames(3);
        assert!(h.app.extra.converter.as_ref().is_some_and(|c| c.looking.is_none() && c.items.len() == 3), "nor on a timer");
        // a folder is looked through on a worker
        let d = temp("scan-worker");
        std::fs::copy(fixture("tone.wma"), d.join("x.wma")).unwrap();
        h.app.converter_add(vec![d.clone()]);
        assert!(h.app.extra.converter.as_ref().is_some_and(|c| c.scanning.is_some()), "the scan runs on a worker");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while h.app.extra.converter.as_ref().is_some_and(|c| c.scanning.is_some()) && std::time::Instant::now() < deadline {
            h.frames(1);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(h.app.extra.converter.as_ref().is_some_and(|c| c.items.iter().any(|i| i.path == d.join("x.wma"))), "and its files join the list");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #511: a download cancelled by the time it is checked installs nothing and runs no
    /// unpacker (the archive's checksum is right, so only the cancel stops it).
    #[test]
    fn issue511_a_cancelled_download_is_not_unpacked() {
        let d = temp("cancel-unpack");
        let archive = d.join("ffmpeg.zip");
        std::fs::write(&archive, b"a build, as published").unwrap();
        let sum = crate::sha256::file_hex(&archive).unwrap();
        let dest = d.join("decoders").join("build");
        let e = install_verified(&archive, &sum, "ffmpeg.zip", &dest, Path::new("tar-never-run"), &AtomicBool::new(true)).expect_err("cancelled");
        assert_eq!(e, CANCELLED);
        assert!(!dest.exists() && !d.join("decoders").join(".staging").exists(), "nothing unpacked");
        // through `download` itself: Cancel pressed once the archive has arrived (the 0.92 step)
        // stops it before anything is unpacked
        let b = Build { id: "test-issue511", name: "test", version: "0", licence: "", source: "", url: "https://example.invalid/ffmpeg.zip", sha256: Box::leak(sum.into_boxed_str()), size: 21 };
        let cancel = AtomicBool::new(false);
        let local = |_: &Build, to: &Path, _: &AtomicBool, _: &dyn Fn(f32)| std::fs::copy(&archive, to).map(|_| ()).map_err(|e| e.to_string());
        let progress = |p: f32| if p >= 0.92 { cancel.store(true, std::sync::atomic::Ordering::Relaxed) };
        let e = download_with(&b, &cancel, &progress, &local).expect_err("cancelled");
        assert_eq!(e, CANCELLED, "cancelled while unpacking");
        assert!(build_folder(&b).is_some_and(|f| !f.exists()), "nothing installed");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #677: a fetch that writes past the build's pinned size (a stream without a length,
    /// which curl before 8.4 doesn't cap) is stopped, and nothing is installed; one that stays
    /// within it is followed to its end. The stand-in writes the file; no program is started.
    #[test]
    fn issue677_a_download_past_its_pinned_size_is_stopped() {
        struct Stream<'a> {
            to: &'a Path,
            polls: usize,
            ends_after: usize,
            killed: &'a std::cell::Cell<bool>,
        }
        impl FetchProcess for Stream<'_> {
            fn poll(&mut self) -> std::io::Result<Option<bool>> {
                use std::io::Write as _;
                self.polls += 1;
                if self.polls > self.ends_after {
                    return Ok(Some(true));
                }
                let mut f = std::fs::OpenOptions::new().create(true).append(true).open(self.to)?;
                f.write_all(&[b'x'; 64 * 1024])?;
                Ok(None)
            }
            fn kill(&mut self) {
                self.killed.set(true);
            }
            fn reap(&mut self) {}
        }
        let d = temp("oversize");
        // through `download` itself: the pinned size is 100 000 bytes, the stream goes on (it
        // would end after 20 chunks, 1.3 MB, if nothing stopped it)
        let b = Build { id: "test-issue677", name: "test", version: "0", licence: "", source: "", url: "https://example.invalid/ffmpeg.zip", sha256: "0000000000000000000000000000000000000000000000000000000000000000", size: 100_000 };
        let killed = std::cell::Cell::new(false);
        let seen = std::cell::RefCell::new(None);
        let fetch = |b: &Build, to: &Path, cancel: &AtomicBool, progress: &dyn Fn(f32)| {
            let mut s = Stream { to, polls: 0, ends_after: 20, killed: &killed };
            let r = follow_fetch(&mut s, b.size, to, cancel, progress).map(|_| ());
            *seen.borrow_mut() = Some((s.polls, to.to_path_buf()));
            r
        };
        let e = download_with(&b, &AtomicBool::new(false), &|_| {}, &fetch).expect_err("stopped");
        assert!(e.contains("larger than the published size"), "stopped for its size: {e}");
        assert!(killed.get(), "the fetch is stopped");
        let (polls, archive) = seen.borrow().clone().expect("(fetched)");
        assert!(polls <= 3, "stopped once past the size, not at its end: {polls} chunks");
        assert!(!archive.exists(), "the part downloaded is removed");
        assert!(build_folder(&b).is_some_and(|f| !f.exists()), "nothing installed");
        // one within its size is followed to its end
        let small = d.join("small.download");
        killed.set(false);
        let mut s = Stream { to: &small, polls: 0, ends_after: 1, killed: &killed };
        assert_eq!(follow_fetch(&mut s, 100_000, &small, &AtomicBool::new(false), &|_| {}), Ok(true));
        assert!(!killed.get(), "(not stopped)");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #699: a run's arguments for a video whose picture is H.264 copy the picture; for
    /// one whose picture AudioCraft can't read they encode it. ISSUES #696: a run counts itself
    /// while it works (so a new one waits for it), and not after.
    #[test]
    fn issue696_699_a_run_copies_a_readable_picture_and_counts_itself() {
        let plan = Plan { sound: SoundTo::Flac, video: VideoTo::Mp4, folder: None, rename: true };
        let video = |n: &str| Item { path: fixture(n), what: "video".into(), video: true, state: ItemState::Waiting };
        let has = |a: &[std::ffi::OsString], pair: [&str; 2]| a.windows(2).any(|w| w[0] == pair[0] && w[1] == pair[1]);
        let (a, seconds) = args_for(&video("h264-aac.mp4"), Path::new("out.mp4"), &plan, "libx264");
        assert!(has(&a, ["-c:v", "copy"]), "an H.264 picture is copied: {a:?}");
        assert!(seconds.is_some(), "(its length is known)");
        let (a, _) = args_for(&video("wmv2-wmav2.wmv"), Path::new("out.mp4"), &plan, "libx264");
        assert!(has(&a, ["-c:v", "libx264"]), "a WMV picture is encoded: {a:?}");
        // the run counts itself while a file converts (Running is told from inside the run)
        let d = temp("runs");
        let src = d.join("tone.wma");
        std::fs::copy(fixture("tone.wma"), &src).unwrap();
        let item = Item { path: src, what: "WMA sound".into(), video: false, state: ItemState::Waiting };
        let seen = std::sync::Mutex::new(Vec::new());
        let sound = Plan { video: VideoTo::SoundOnly, ..plan };
        // (this thread's runs: other tests' runs at the same moment don't count; ISSUES #751)
        let before = RUNS_HERE.with(|c| c.get());
        convert_all(&fake_ffmpeg(&d, "ok"), &[(0, item)], &sound, &AtomicBool::new(false), &|_, s| {
            if matches!(s, ItemState::Running(_)) {
                seen.lock().unwrap().push(RUNS_HERE.with(|c| c.get()));
            }
        });
        assert!(seen.lock().unwrap().iter().all(|n| *n > before) && !seen.lock().unwrap().is_empty(), "counted while working: {:?}", seen.lock().unwrap());
        assert_eq!(RUNS_HERE.with(|c| c.get()), before, "and no longer counted once the run is over");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #678: FFmpeg's error text with a byte that is no UTF-8 (an ANSI file name) still
    /// reaches the failed file's line, through the run itself.
    #[test]
    fn issue678_an_error_with_a_latin1_byte_is_shown() {
        let d = temp("fail8");
        let src = d.join("tone.wma");
        std::fs::copy(fixture("tone.wma"), &src).unwrap();
        let item = Item { path: src, what: "WMA sound".into(), video: false, state: ItemState::Waiting };
        let states = std::sync::Mutex::new(Vec::new());
        let plan = Plan { sound: SoundTo::Flac, video: VideoTo::SoundOnly, folder: None, rename: true };
        convert_all(&fake_ffmpeg(&d, "fail8"), &[(0, item)], &plan, &AtomicBool::new(false), &|k, s| states.lock().unwrap().push((k, s)));
        match states.lock().unwrap().last() {
            Some((_, ItemState::Failed(e))) => assert!(e.contains("Invalid data found in caf"), "the error is shown: {e}"),
            other => panic!("failed expected: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ISSUES #696: a new conversion waits while a run from before (a closed window's) still
    /// works, so two never write one half-written file.
    #[test]
    fn issue696_a_new_run_waits_for_the_old_one() {
        let mut h = crate::tests_app::Harness::new(false, false);
        h.app.open_converter(Vec::new());
        if let Some(c) = &mut h.app.extra.converter {
            c.items.push(Item { path: "a.wma".into(), what: "WMA sound".into(), video: false, state: ItemState::Waiting });
            c.found = Some(Found { ffmpeg: Some(std::env::current_exe().unwrap()), ..Found::default() });
        }
        h.app.prefs.converter_ffmpeg = std::env::current_exe().unwrap().to_string_lossy().to_string();
        let _old = RunCount::new();
        let e = h.app.converter_start().expect_err("the old run still works");
        assert!(e.contains("still stopping"), "{e}");
    }

    /// A download whose SHA-256 is not the pinned one installs nothing (and runs nothing).
    #[test]
    fn a_download_that_does_not_match_its_checksum_is_refused() {
        let d = temp("checksum");
        let archive = d.join("ffmpeg.zip");
        std::fs::write(&archive, b"not the build that was published").unwrap();
        let dest = d.join("install");
        let e = install_verified(&archive, &"0".repeat(64), "ffmpeg.zip", &dest, Path::new("tar-never-run"), &AtomicBool::new(false)).expect_err("refused");
        assert!(e.contains("checksum") && e.contains("nothing was installed"), "{e}");
        assert!(!dest.exists(), "nothing installed");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn every_build_is_pinned_over_https() {
        for os in ["windows", "linux"] {
            let b = builds_for(os);
            assert!(!b.is_empty(), "{os}");
            for b in b {
                assert!(b.url.starts_with("https://"), "{}", b.url);
                assert!(b.sha256.len() == 64 && b.sha256.chars().all(|c| c.is_ascii_hexdigit()), "{}", b.sha256);
                assert!(b.size > 1_000_000 && !b.licence.is_empty() && !b.source.is_empty());
            }
        }
        assert!(builds_for("macos").is_empty(), "no download on macOS: use your own");
        // each system is offered a build made for it (ISSUES #682: swapped entries passed)
        assert!(builds_for("windows").iter().all(|b| b.url.ends_with(".zip") && b.url.to_lowercase().contains("ffmpeg")), "a Windows .zip");
        assert!(builds_for("linux").iter().all(|b| b.url.ends_with(".tar.xz") && b.url.contains("amd64")), "a Linux x86_64 .tar.xz");
    }

    #[test]
    fn a_chosen_file_that_is_not_ffmpeg_is_refused() {
        let d = temp("own");
        let not = d.join("notes.txt");
        std::fs::write(&not, b"hello").unwrap();
        assert!(check_ffmpeg(&not).is_err());
        assert!(check_ffmpeg(Path::new("relative/ffmpeg")).is_err());
        assert!(check_ffmpeg(&d.join("missing.exe")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod real {
    use super::*;

    /// The whole way with the real pinned build (needs the internet, so never in a normal run):
    /// download into a temporary data folder, check, install, then convert the WMA, WMV and FLV
    /// fixtures into files AudioCraft reads. Run by hand:
    /// `cargo test --target-dir ../AudioCraft-build/alt real_download_and_convert -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_download_and_convert() {
        let data = std::env::temp_dir().join(format!("ac-real-ffmpeg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        let key = if cfg!(windows) { "LOCALAPPDATA" } else { "XDG_DATA_HOME" };
        let _g = crate::tests_app::EnvGuard::set(&[(key, data.to_str().unwrap())]);
        let b = builds()[0];
        let t0 = std::time::Instant::now();
        let exe = download(&b, &AtomicBool::new(false), &|_| {}).expect("downloaded, checked and installed");
        eprintln!("downloaded {} in {:.0} s: {}", b.name, t0.elapsed().as_secs_f64(), exe.display());
        assert!(exe.starts_with(&data), "kept in the data folder");
        let v = check_ffmpeg(&exe).expect("it runs");
        eprintln!("{v}");
        let out = data.join("out");
        std::fs::create_dir_all(&out).unwrap();
        let fx = |n: &str| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video").join(n);
        let jobs: Vec<(usize, Item)> = ["tone.wma", "wmv2-wmav2.wmv", "flv1-mp3.flv", "h264-dts.mkv", "tone.amr"]
            .iter()
            .enumerate()
            .map(|(k, n)| {
                let (what, video) = needs_converting(&fx(n)).expect("needs converting");
                (k, Item { path: fx(n), what, video, state: ItemState::Waiting })
            })
            .collect();
        let plan = Plan { sound: SoundTo::Flac, video: VideoTo::Mp4, folder: Some(out.clone()), rename: true };
        let done = std::sync::Mutex::new(Vec::new());
        convert_all(&exe, &jobs, &plan, &AtomicBool::new(false), &|k, s| {
            if !matches!(s, ItemState::Running(_)) {
                done.lock().unwrap().push((k, s));
            }
        });
        for (k, s) in done.lock().unwrap().iter() {
            match s {
                ItemState::Done(p) => {
                    eprintln!("{} -> {}", jobs[*k].1.path.display(), p.display());
                    if jobs[*k].1.video {
                        let m = crate::movie::Movie::open(p).expect("the MP4 opens");
                        assert!(m.video.is_some() && m.audio.is_some(), "{}: picture and sound", p.display());
                    } else {
                        let l = crate::audio::load(p).expect("the FLAC opens");
                        assert!(l.data.frames() > 1000);
                    }
                }
                other => panic!("{}: {other:?}", jobs[*k].1.path.display()),
            }
        }
        remove_downloaded(&b).expect("removed");
        assert!(downloaded(&b).is_none(), "the downloaded copy is gone");
        let _ = std::fs::remove_dir_all(&data);
    }
}
