//! Media links that survive moving a project folder.
//!
//! A session remembers each media file *relative to the session file* (`../stm/rain.wav`), so
//! what it really depends on is the **library folder**: the deepest folder that holds the
//! session file and every media file it uses. Move or copy that whole folder anywhere (another
//! drive, another parent) and the session still opens, because only the layout inside the
//! library is expected to stay the same. The absolute path saved alongside is only a fallback.
//!
//! [`find`] is the Relink Media search: look for missing files by name in one folder or in a
//! folder and everything inside it, with a few detector options.

use std::path::{Component, Path, PathBuf};

/// The extension of `p` in lower case (ASCII only), or "" when it has none.
pub fn ext_lower(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// The file name of `p`, extension and all ("" when it has none).
pub fn file_name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The file name of `p` without its extension, or `fallback` when it has none.
pub fn stem_or(p: &Path, fallback: &str) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| fallback.to_string())
}

/// Resolve `.` and `..` without touching the disk.
pub fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                let last_is_normal = matches!(out.components().next_back(), Some(Component::Normal(_)));
                if last_is_normal {
                    out.pop();
                } else if !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn same_part(a: &Component, b: &Component) -> bool {
    // a verbatim prefix is the plain one (`\\?\C:` is `C:`)
    if let (Component::Prefix(x), Component::Prefix(y)) = (a, b) {
        return prefix_key(x) == prefix_key(y);
    }
    let (a, b) = (a.as_os_str().to_string_lossy(), b.as_os_str().to_string_lossy());
    if cfg!(windows) {
        a.to_lowercase() == b.to_lowercase()
    } else {
        a == b
    }
}

/// A relative media path as a session writes it (rule P3): a bare name (media beside the
/// session) gets `./`, so it is never taken for an older save's stand-in.
pub fn dot_slash(rel: String) -> String {
    if !rel.is_empty() && !rel.contains('/') && !rel.contains('\\') && rel != "." && rel != ".." {
        format!("./{rel}")
    } else {
        rel
    }
}

/// `to` written relative to the folder `from`, '/'-separated with `..` steps
/// (`C:/smt/stm/ggg` → `C:/smt/stm/rain.wav` gives `../rain.wav`). `None` when the two share
/// no root (another drive), so nothing relative can reach it.
pub fn relative(from: &Path, to: &Path) -> Option<String> {
    let (nf, nt) = (normalize(from), normalize(to));
    let f: Vec<Component> = nf.components().collect();
    let t: Vec<Component> = nt.components().collect();
    let mut i = 0;
    while i < f.len() && i < t.len() && same_part(&f[i], &t[i]) {
        i += 1;
    }
    // nothing shared, or only a drive letter without its root: no relative way there
    let shares_root = i > 0
        && f[..i]
            .iter()
            .any(|c| matches!(c, Component::RootDir | Component::Normal(_)));
    if !shares_root && (from.has_root() || to.has_root()) {
        return None;
    }
    let mut parts: Vec<String> = vec!["..".into(); f.len() - i];
    parts.extend(t[i..].iter().map(|c| c.as_os_str().to_string_lossy().to_string()));
    if parts.is_empty() {
        return Some(".".into());
    }
    Some(parts.join("/"))
}

/// The library folder: the deepest folder holding the session's folder and every media file.
pub fn library_root(session_dir: &Path, media: &[PathBuf]) -> PathBuf {
    let base = normalize(session_dir);
    let mut root: Vec<Component> = base.components().collect();
    for m in media {
        let dir = m.parent().map(normalize).unwrap_or_default();
        let parts: Vec<Component> = dir.components().collect();
        let mut i = 0;
        while i < root.len() && i < parts.len() && same_part(&root[i], &parts[i]) {
            i += 1;
        }
        root.truncate(i);
    }
    root.iter().map(|c| c.as_os_str()).collect()
}

/// The server a Windows network path names (`\\host\share\...`, `//host/share/...`,
/// `\\?\UNC\host\...`), lower-cased; None for any other path, and on other systems.
pub fn network_host(p: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        // Windows takes `//host/share` as a network path too (a .sesx stores '/')
        let text = p.to_string_lossy().replace('/', "\\");
        match Path::new(&text).components().next() {
            Some(Component::Prefix(pre)) => match pre.kind() {
                Prefix::UNC(host, _) | Prefix::VerbatimUNC(host, _) => Some(host.to_string_lossy().to_lowercase()),
                // the device forms reach a server too: `\\.\UNC\host\share` and
                // `\\?\GLOBALROOT\Device\Mup\host\share` (ISSUES.md #512)
                Prefix::DeviceNS(ns) | Prefix::Verbatim(ns) => {
                    let ns = ns.to_string_lossy().to_ascii_lowercase();
                    let rest: Vec<String> = Path::new(&text)
                        .components()
                        .skip(1)
                        .filter_map(|c| match c {
                            Component::Normal(x) => Some(x.to_string_lossy().to_lowercase()),
                            _ => None,
                        })
                        .collect();
                    match ns.as_str() {
                        "unc" => Some(rest.first().cloned().unwrap_or_else(|| "unc".into())),
                        // any redirector (Mup, LanmanRedirector, WebDav...): the name after it
                        "globalroot" => {
                            let at = rest.iter().position(|c| c == "mup" || c.ends_with("redirector"));
                            Some(at.and_then(|i| rest.get(i + 1).cloned()).unwrap_or_else(|| "globalroot".into()))
                        }
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => None,
        }
    }
    #[cfg(not(windows))]
    {
        let _ = p;
        None
    }
}

/// Whether `p` is on a network server the session in `session_dir` did not come from. Opening
/// a session never touches such a path: on Windows that connects to the server and hands it
/// the person's credentials, so a session someone sent could name any server (REVIEW item 35).
/// The file shows as missing, for Relink Media.
pub fn foreign_share(session_dir: &Path, p: &Path) -> bool {
    network_host(p).is_some_and(|h| network_host(session_dir).as_deref() != Some(h.as_str()))
}

/// Where a session's media file is expected, and whether it is there: first relative to the
/// session (it moves with the library), then the absolute path it was saved with, then a file
/// of the same name beside the session. When none exists the relative place is the expected one.
pub fn resolve(session_dir: &Path, rel: Option<&str>, abs: Option<&Path>) -> (PathBuf, bool) {
    let rel_p = rel
        .filter(|r| !r.trim().is_empty())
        .map(|r| normalize(&session_dir.join(r.replace('\\', "/"))));
    let by_name = abs
        .and_then(|a| a.file_name())
        .or_else(|| rel.and_then(|r| Path::new(r).file_name()))
        .map(|n| session_dir.join(n));
    // an older save wrote the bare name where no relative path reaches the media (another
    // drive or share): only then is that name a stand-in, and the saved absolute path comes
    // first (an unrelated "kick.wav" beside the session never wins over D:\samples\kick.wav).
    // A copied project (C:/proj-copy) or an Audition file's bare name keeps its own media.
    let stand_in = bare_name_is_stand_in(session_dir, rel, abs);
    let order = if stand_in {
        [abs.map(Path::to_path_buf), rel_p.clone(), by_name]
    } else {
        [rel_p.clone(), abs.map(Path::to_path_buf), by_name]
    };
    for p in order
        .into_iter()
        .flatten()
    {
        if !foreign_share(session_dir, &p) && p.is_file() {
            return (p, true);
        }
    }
    let expected = rel_p
        .or_else(|| abs.map(Path::to_path_buf))
        .unwrap_or_default();
    (expected, false)
}

/// Rule P3: a saved bare file name (`rel`) is a stand-in from an older save only when no
/// relative path reaches the saved absolute path `abs` from the session's folder (another
/// drive or share). A copied project, or an Audition file's bare name, is a real relative
/// path, and its own media comes first.
pub fn bare_name_is_stand_in(session_dir: &Path, rel: Option<&str>, abs: Option<&Path>) -> bool {
    rel.is_some_and(|r| {
        let r = r.trim();
        !r.is_empty() && !r.contains('/') && !r.contains('\\')
    }) && abs.is_some_and(|a| relative(session_dir, a).is_none())
}

/// The Relink Media detector settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detect {
    /// Search every folder inside the chosen one too (otherwise that folder only).
    pub recursive: bool,
    /// A file with the same name but another audio extension also counts (rain.wav ↔ rain.flac).
    pub any_extension: bool,
    /// Upper and lower case do not matter (Rain.WAV ↔ rain.wav).
    pub ignore_case: bool,
}

impl Default for Detect {
    fn default() -> Self {
        Detect {
            recursive: true,
            any_extension: false,
            ignore_case: true,
        }
    }
}

/// Audio extensions the detector accepts when "any extension" is on.
pub const AUDIO_EXTS: &[&str] = &[
    "wav", "wave", "bwf", "aif", "aiff", "aifc", "flac", "mp3", "ogg", "oga", "opus", "m4a",
    "aac", "wma", "caf", "w64", "rf64", "mp4", "mov",
];

fn key(name: &str, d: Detect) -> String {
    let n = if d.any_extension {
        Path::new(name)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| name.to_string())
    } else {
        name.to_string()
    };
    if d.ignore_case {
        n.to_lowercase()
    } else {
        n
    }
}

/// Look for each of `names` (file names) under `root`: one list of candidate paths per name,
/// nearest folders first. Stops after `limit` directory entries so a huge drive never hangs it.
/// It also says whether it stopped early at `limit` entries (then "none found" isn't sure).
pub fn find_limited(root: &Path, names: &[String], d: Detect, limit: usize) -> (Vec<Vec<PathBuf>>, bool) {
    let wanted: Vec<String> = names.iter().map(|n| key(n, d)).collect();
    let mut out: Vec<Vec<PathBuf>> = vec![vec![]; names.len()];
    let mut queue = std::collections::VecDeque::from([(root.to_path_buf(), 0usize)]);
    let mut seen = 0usize;
    while let Some((dir, depth)) = queue.pop_front() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut subdirs = vec![];
        for e in rd.flatten() {
            seen += 1;
            if seen > limit {
                return (out, true);
            }
            let Ok(ft) = e.file_type() else { continue };
            let p = e.path();
            if ft.is_dir() {
                if d.recursive && !ft.is_symlink() {
                    subdirs.push(p);
                }
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if d.any_extension {
                let ext = Path::new(&name)
                    .extension()
                    .map(|x| x.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if !AUDIO_EXTS.contains(&ext.as_str()) {
                    continue;
                }
            }
            let k = key(&name, d);
            for (i, w) in wanted.iter().enumerate() {
                if *w == k {
                    out[i].push(p.clone());
                }
            }
        }
        subdirs.sort();
        for s in subdirs {
            queue.push_back((s, depth + 1));
        }
    }
    (out, false)
}

/// Extensions AudioCraft saves or opens as sessions: a name never keeps one of these (or an
/// audio extension) in front of its real extension ("xyz.sesx.acsession" is "xyz.acsession").
pub const KNOWN_EXTS: &[&str] = &["sesx", "acsession", "audiocraft", "xml"];

fn is_known_ext(e: &str) -> bool {
    let e = e.to_ascii_lowercase();
    KNOWN_EXTS.contains(&e.as_str()) || AUDIO_EXTS.contains(&e.as_str())
}

/// `name` as one plain file name in a folder: path separators, a drive's `:`, the characters
/// Windows refuses and control characters become `_`; leading and trailing dots and spaces go;
/// nothing left (or `.`/`..`) is "Session". Never a path to elsewhere (REVIEW item 229).
pub fn safe_file_stem(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect();
    let t = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if t.is_empty() { "Session".into() } else { t.chars().take(120).collect() }
}

/// A name without any trailing known extensions ("xyz.sesx.sesx" -> "xyz"; "my.song" stays).
pub fn bare_name(name: &str) -> String {
    let mut n = name.trim().to_string();
    loop {
        let p = Path::new(&n);
        match (p.file_stem(), p.extension()) {
            (Some(stem), Some(ext)) if is_known_ext(&ext.to_string_lossy()) && !stem.is_empty() => {
                n = stem.to_string_lossy().to_string();
            }
            _ => return n,
        }
    }
}

/// Whether `p` is a session: `.sesx`, `.acsession` and the older `.audiocraft` by name; an
/// `.xml` only when it holds a session (it names `<sesx`), so markers and presets saved as XML
/// never count as one. The XML may be UTF-8 or UTF-16 and may start with a long header
/// (comments, a document type): up to 256 KB is looked at.
pub fn is_session_file(p: &Path) -> bool {
    let ext = ext_lower(p);
    // a folder named "Mix.sesx" is a folder (what is inside it opens through the same checks).
    // (Open Recent opens its entries without this: an entry on an offline share would hold the
    // window, see `App::open_recent`.)
    if p.is_dir() {
        return false;
    }
    match ext.as_str() {
        "sesx" | "acsession" | "audiocraft" => true,
        // one that can't be read now (locked for a moment by a virus scanner, a network
        // error) counts as a session: it is kept in lists and opened as one (a load that
        // then fails says so), never dropped for good
        "xml" => xml_is_session(p) != Some(false),
        _ => false,
    }
}

/// Whether the `.xml` file `p` holds a session (it names `<sesx` in its first 256 KB): false
/// when it is not there, None when it is there but can't be read now (locked, access denied,
/// a network error), so a caller keeping a list keeps the entry then.
pub fn xml_is_session(p: &Path) -> Option<bool> {
    use std::io::Read as _;
    let mut head = Vec::new();
    match std::fs::File::open(p).and_then(|f| f.take(256 * 1024).read_to_end(&mut head)) {
        Ok(_) => {}
        // a file that is not there is no session (a deleted one never opens as one)
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(false),
        Err(_) => return None,
    }
    // the XML reader's own reading of the bytes (UTF-8, or UTF-16 by its marks)
    Some(String::from_utf8_lossy(&craft_xml::to_utf8(&head)).to_ascii_lowercase().contains("<sesx"))
}

/// Rule P1 (docs/PATHS-AND-RECENT.md): whether two paths are one list entry, compared as text
/// the way the file system does: on Windows (and macOS) letter case doesn't matter, on Windows
/// neither does the slash direction ("F:\Music\Song.sesx" is "f:/music/song.sesx"), and "."
/// steps, ".." and a verbatim prefix are read through. It never touches the disk, so a path on
/// an offline network share never holds the window. For lists and the "already open?" check
/// only: what acts on a file (plays, writes over, deletes) asks `same_file` (rule P2).
pub fn same_path(a: &Path, b: &Path) -> bool {
    normal_parts(a) == normal_parts(b)
}

/// A path prefix as text with a verbatim prefix read as the plain one, case folded.
fn prefix_key(px: &std::path::PrefixComponent) -> String {
    use std::path::Prefix;
    let s = match px.kind() {
        Prefix::VerbatimDisk(d) | Prefix::Disk(d) => format!("{}:", d as char),
        Prefix::VerbatimUNC(server, share) | Prefix::UNC(server, share) => {
            format!("UNCSEP{}SEP{}", server.to_string_lossy(), share.to_string_lossy())
        }
        Prefix::Verbatim(s) => s.to_string_lossy().into_owned(),
        Prefix::DeviceNS(s) => format!("DEVICE{}", s.to_string_lossy()),
    };
    s.to_lowercase()
}

/// A path's parts as `same_path` compares them: a Windows verbatim prefix (`\\?\C:\`,
/// `\\?\UNC\server\share`) read as the plain one, "." dropped, ".." taking back the part
/// before it, and letter case folded where the file system ignores it.
fn normal_parts(p: &Path) -> Vec<String> {
    use std::path::Prefix;
    let fold = cfg!(windows) || cfg!(target_os = "macos");
    let mut out: Vec<String> = vec![];
    // how many parts at the front are the root (a prefix, the root separator): ".." never
    // takes those back
    let mut fixed = 0;
    for c in p.components() {
        match c {
            Component::Prefix(px) => {
                let s = match px.kind() {
                    Prefix::VerbatimDisk(d) | Prefix::Disk(d) => format!("{}:", d as char),
                    Prefix::VerbatimUNC(server, share) | Prefix::UNC(server, share) => format!(
                        "\\\\{}\\{}",
                        server.to_string_lossy(),
                        share.to_string_lossy()
                    ),
                    Prefix::Verbatim(s) => s.to_string_lossy().into_owned(),
                    Prefix::DeviceNS(s) => format!("\\\\.\\{}", s.to_string_lossy()),
                };
                out.push(s);
                fixed = out.len();
            }
            Component::RootDir => {
                out.push(std::path::MAIN_SEPARATOR.to_string());
                fixed = out.len();
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if out.len() > fixed && out.last().is_some_and(|l| l != "..") {
                    out.pop();
                } else if fixed == 0 {
                    out.push("..".into());
                }
            }
            Component::Normal(s) => out.push(s.to_string_lossy().into_owned()),
        }
    }
    if fold {
        for s in out.iter_mut() {
            *s = s.to_lowercase();
        }
    }
    out
}

/// Rule P2 (docs/PATHS-AND-RECENT.md): whether `a` and `b` are the same file, for everything
/// that acts on a file (the open file for a path, what a save may write over, the session
/// asked for). Spelled the same: yes. Different even as normalized, case-folded text: no.
/// Otherwise the disk decides: canonical paths, else the files' real identity (`file_id`);
/// when neither answers, different (a wrong "same" plays, overwrites or deletes the wrong
/// file; a wrong "different" only loads twice or picks a free name).
pub fn same_file(a: &Path, b: &Path) -> bool {
    same_file_with(a, b, &|p| std::fs::canonicalize(p), &file_id)
}

/// A file's real identity: (volume serial number, 128-bit file id) on Windows (ReFS needs all
/// 128 bits; the 64-bit file index where the 128-bit one isn't offered), (device, inode) on
/// Unix. None when it can't be looked up, or on a system without one.
pub type FileId = (u64, u128);

#[cfg(windows)]
pub fn file_id(p: &Path) -> Option<FileId> {
    use std::os::windows::fs::OpenOptionsExt as _;
    use std::os::windows::io::AsRawHandle as _;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_ID_INFO, FileIdInfo, GetFileInformationByHandle,
        GetFileInformationByHandleEx,
    };
    // asks for no access (attributes only), shares everything, and opens folders too
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    let f = std::fs::OpenOptions::new()
        .access_mode(0)
        .share_mode(0x7)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(p)
        .ok()?;
    let h = f.as_raw_handle() as _;
    // SAFETY: the handle is the open file's for this whole call; each struct is a plain one
    // the call fills in, zeroed first, with its own size given.
    let mut id: FILE_ID_INFO = unsafe { std::mem::zeroed() };
    let ok = unsafe {
        GetFileInformationByHandleEx(
            h,
            FileIdInfo,
            &mut id as *mut FILE_ID_INFO as *mut core::ffi::c_void,
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if ok != 0 {
        return Some((id.VolumeSerialNumber, u128::from_le_bytes(id.FileId.Identifier)));
    }
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetFileInformationByHandle(h, &mut info) };
    if ok == 0 {
        return None;
    }
    let index = ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64;
    Some((info.dwVolumeSerialNumber as u64, index as u128))
}

#[cfg(unix)]
pub fn file_id(p: &Path) -> Option<FileId> {
    use std::os::unix::fs::MetadataExt as _;
    let m = std::fs::metadata(p).ok()?;
    Some((m.dev(), m.ino() as u128))
}

#[cfg(not(any(windows, unix)))]
pub fn file_id(_: &Path) -> Option<FileId> {
    None
}

/// Rule P2 with the disk lookups given (the tests give failing ones).
pub fn same_file_with(
    a: &Path,
    b: &Path,
    canon: &dyn Fn(&Path) -> std::io::Result<PathBuf>,
    id: &dyn Fn(&Path) -> Option<FileId>,
) -> bool {
    // 1. spelled the same (on Windows '/' and '\' are one: a .sesx stores '/')
    if a.as_os_str() == b.as_os_str() || (cfg!(windows) && slashes(a) == slashes(b)) {
        return true;
    }
    // 2. different even as normalized, case-folded text: no disk
    if !same_path(a, b) {
        return false;
    }
    // 3. they differ by case, ".", "..", a prefix or slashes only: the disk decides
    if let (Ok(x), Ok(y)) = (canon(a), canon(b)) {
        return x == y;
    }
    match (id(a), id(b)) {
        (Some(x), Some(y)) => x == y,
        // can't tell: different (never write over, delete or play on a guess)
        _ => false,
    }
}

/// Why a session could not be opened, for rule R2 (docs/PATHS-AND-RECENT.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unopened {
    /// The load read the file, and it is no session: its Open Recent entry goes.
    NotSession,
    /// Any other failure (not found, a drive or share not there, locked, access denied, a
    /// network error): the entry stays, and its message offers Remove from List.
    NotOpened,
}

impl Unopened {
    /// Rule R2: only a file read and found to be no session leaves Open Recent by itself.
    pub fn leaves_recent(self) -> bool {
        self == Unopened::NotSession
    }
}

/// Rule R2: from the error the load itself got (`err`; None when it read the file and it did
/// not parse as a session). Never the disk: no guess whether a file is gone for good or its
/// drive is just unplugged.
/// The largest session file AudioCraft reads (the biggest real ones are a few MB).
pub const MAX_SESSION_BYTES: u64 = 256 << 20;

/// A session file's bytes, refused unread when it is larger than `MAX_SESSION_BYTES` (a 6 GB
/// XML was read whole, copied twice, on the interface thread; REVIEW item 110). The refusal
/// is no "not a session" (rule R2 keeps its Open Recent entry).
pub fn read_session_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    let meta = std::fs::metadata(path)?;
    // a regular file only: a FIFO or a device (`/dev/zero`) reports a length of 0 and was read
    // without end on the interface thread (ISSUES #411)
    if !meta.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{} is not a regular file", path.display()),
        ));
    }
    let len = meta.len();
    if len > MAX_SESSION_BYTES {
        return Err(std::io::Error::other(format!(
            "{} is {} MB: a session file is at most {} MB",
            path.display(),
            len >> 20,
            MAX_SESSION_BYTES >> 20
        )));
    }
    // never more than the limit, whatever the file turns into while it is read
    use std::io::Read as _;
    let mut out = Vec::new();
    std::fs::File::open(path)?.take(MAX_SESSION_BYTES + 1).read_to_end(&mut out)?;
    if out.len() as u64 > MAX_SESSION_BYTES {
        return Err(std::io::Error::other(format!("{}: a session file is at most {} MB", path.display(), MAX_SESSION_BYTES >> 20)));
    }
    Ok(out)
}

pub fn unopened_from(err: Option<&std::io::Error>) -> Unopened {
    match err {
        None => Unopened::NotSession,
        Some(e) if e.kind() == std::io::ErrorKind::InvalidData => Unopened::NotSession,
        Some(_) => Unopened::NotOpened,
    }
}

/// `p` with Windows' '/' read as '\' (the same path spelled with other slashes).
fn slashes(p: &Path) -> String {
    p.to_string_lossy().replace('/', "\\")
}

/// Rule R2's Clear Missing: whether the session at `p` is confirmed missing. Its own folder must
/// answer that it is there, and the file must not be in it. A drive letter not there, an
/// unmounted volume or an offline share leave the folder unanswered, and the entry stays (in
/// case it comes back). Anything that can't be told keeps the entry.
pub fn confirmed_missing(p: &Path) -> bool {
    confirmed_missing_with(p, &Disk::real())
}

/// The three things Clear Missing asks the disk, given so a test can stand in for an offline
/// share without reaching the network (REVIEW item 174).
pub struct Disk<'a> {
    /// The path answers (Some) as there (true) or not (false); None when it can't be told.
    pub exists: &'a dyn Fn(&Path) -> Option<bool>,
    pub is_dir: &'a dyn Fn(&Path) -> bool,
    /// The folder lists at least one entry.
    pub has_entries: &'a dyn Fn(&Path) -> bool,
}

impl Disk<'static> {
    pub fn real() -> Disk<'static> {
        Disk {
            exists: &|p| p.try_exists().ok(),
            is_dir: &|p| p.is_dir(),
            has_entries: &|p| std::fs::read_dir(p).map(|mut r| r.next().is_some()).unwrap_or(false),
        }
    }
}

/// `confirmed_missing` asking `disk`.
pub fn confirmed_missing_with(p: &Path, disk: &Disk) -> bool {
    let Some(dir) = p.parent().filter(|d| !d.as_os_str().is_empty()) else { return false };
    if !((disk.exists)(dir) == Some(true) && (disk.is_dir)(dir)) {
        return false;
    }
    // an empty folder may be a mount point whose drive is unmounted (an fstab /mnt/usb stays
    // behind empty): its entries stay
    (disk.has_entries)(dir) && (disk.exists)(p) == Some(false)
}

/// Where Relink Media starts searching: the library root (the deepest folder holding the
/// session's folder and every media file), unless that is only a drive or share root. Then
/// the session's own folder, or else the first media file's folder. The search never starts
/// at a bare root with its folders searched too: `relink_start` says when the start is one
/// (a session saved at E:\ with its media elsewhere), and Relink then searches that folder
/// only.
pub fn relink_start(session_dir: &Path, media: &[PathBuf]) -> (PathBuf, bool) {
    let root = library_root(session_dir, media);
    // the library root, the session's folder, then each media file's folder in order (the
    // caller lists offline files first): the first that is no bare root
    let folders = media.iter().filter_map(|m| m.parent().map(Path::to_path_buf));
    let candidates = [root, session_dir.to_path_buf()].into_iter().chain(folders);
    // never a folder on another server than the session's own: Browse and Search would connect
    // there (and Windows send the person's credentials) for a server a session file names
    // (ISSUES #773, as Locate already refused; #515)
    for c in candidates.filter(|c| !foreign_share(session_dir, c)) {
        if !is_bare_root(&c) {
            return (c, false);
        }
    }
    (session_dir.to_path_buf(), true)
}

/// Whether `p` is only a drive or share root (`C:\`, `\\server\share`, `/`), or empty: no
/// folder in it.
pub fn is_bare_root(p: &Path) -> bool {
    !p.components().any(|c| matches!(c, Component::Normal(_)))
}

/// A free name beside `p` when `p` is taken: "Song (2).sesx", "Song (3).sesx"...
pub fn free_name(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let stem = stem_or(p, "");
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut n = 2;
    loop {
        let q = p.with_file_name(format!("{stem} ({n}){ext}"));
        if !q.exists() {
            return q;
        }
        n += 1;
    }
}

/// The path a Save / Save As really writes: the chosen extension stays (or `default_ext` when
/// there is none or it is not one of `allowed`), and every known extension doubled in front of
/// it is dropped, so saving "xyz.sesx" as an AudioCraft session gives "xyz.acsession", never
/// "xyz.sesx.acsession", and saving again never grows "xyz.sesx.sesx".
pub fn clean_save_path(p: &Path, allowed: &[&str], default_ext: &str) -> PathBuf {
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    // trailing dots never stay ("xyz." is "xyz"), and a name that is only an extension
    // (".sesx") is that extension with no name yet
    let name = name.trim_end_matches('.').to_string();
    let only_ext = name.strip_prefix('.').filter(|e| !e.is_empty() && !e.contains('.'));
    if let Some(e) = only_ext {
        // ".sesx" keeps its kind; ".wav" (no session kind) gets the default one
        let ext = if allowed.iter().any(|a| a.eq_ignore_ascii_case(e)) { e } else { default_ext };
        return p.with_file_name(format!("Untitled.{}", ext.to_ascii_lowercase()));
    }
    let ext = Path::new(&name)
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .filter(|e| allowed.iter().any(|a| a.eq_ignore_ascii_case(e)))
        .unwrap_or_else(|| default_ext.to_string());
    let mut stem = bare_name(&name);
    if stem.is_empty() {
        stem = "Untitled".into();
    }
    p.with_file_name(format!("{stem}.{}", ext.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_names_never_stack_extensions() {
        let s = ["sesx", "acsession"];
        let c = |p: &str| clean_save_path(Path::new(p), &s, "sesx");
        assert_eq!(c("/a/xyz.sesx.sesx"), PathBuf::from("/a/xyz.sesx"));
        assert_eq!(c("/a/xyz.sesx.acsession"), PathBuf::from("/a/xyz.acsession"));
        assert_eq!(c("/a/xyz.acsession.sesx.sesx"), PathBuf::from("/a/xyz.sesx"));
        assert_eq!(c("/a/xyz"), PathBuf::from("/a/xyz.sesx"));
        assert_eq!(c("/a/my.song.sesx"), PathBuf::from("/a/my.song.sesx"));
        assert_eq!(c("/a/xyz.SESX"), PathBuf::from("/a/xyz.sesx"));
        assert_eq!(c("/a/.sesx"), PathBuf::from("/a/Untitled.sesx"), "a name that is only the extension");
        assert_eq!(c("/a/xyz."), PathBuf::from("/a/xyz.sesx"), "a trailing dot");
        assert_eq!(c("/a/xyz.sesx."), PathBuf::from("/a/xyz.sesx"));
        assert_eq!(c("/a/.wav"), PathBuf::from("/a/Untitled.sesx"), "only another kind's extension");
        let a = ["wav", "mp3", "flac"];
        assert_eq!(
            clean_save_path(Path::new("/a/rain.wav.mp3"), &a, "wav"),
            PathBuf::from("/a/rain.mp3")
        );
        assert_eq!(bare_name("Hangokos.sesx"), "Hangokos");
        assert_eq!(bare_name(".sesx"), ".sesx");
    }

    fn tmp(name: &str) -> PathBuf {
        crate::tests_app::test_dir(&format!("ac-lib-{name}"))
    }

    #[test]
    fn relative_paths_climb_out_of_the_session_folder() {
        let s = Path::new("/smt/stm/ggg");
        assert_eq!(relative(s, Path::new("/smt/stm/rain.wav")).as_deref(), Some("../rain.wav"));
        assert_eq!(
            relative(s, Path::new("/smt/stm/ggg/a/b.wav")).as_deref(),
            Some("a/b.wav")
        );
        assert_eq!(
            relative(s, Path::new("/smt/other/c.wav")).as_deref(),
            Some("../../other/c.wav")
        );
        assert_eq!(normalize(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
    }

    #[cfg(windows)]
    #[test]
    fn another_drive_has_no_relative_path() {
        assert_eq!(relative(Path::new("C:\\a\\b"), Path::new("D:\\a\\x.wav")), None);
        assert_eq!(
            relative(Path::new("C:\\A\\b"), Path::new("c:\\a\\x.wav")).as_deref(),
            Some("../x.wav")
        );
    }

    #[test]
    fn the_library_folder_holds_the_session_and_all_media() {
        let r = library_root(
            Path::new("/smt/stm/ggg"),
            &[PathBuf::from("/smt/stm/rain.wav"), PathBuf::from("/smt/stm/ggg/x/y.wav")],
        );
        assert_eq!(r, PathBuf::from("/smt/stm"));
    }

    /// The person's example: sound in `stm`, session in `stm/ggg`; the whole tree moves to
    /// another parent and the session still finds the sound through its relative link.
    #[test]
    fn a_moved_library_still_resolves() {
        let base = tmp("moved");
        let old = base.join("smt/stm/ggg");
        let new_root = base.join("gugugaga/pleple/stm/ggg");
        std::fs::create_dir_all(&new_root).unwrap();
        std::fs::write(base.join("gugugaga/pleple/stm/rain.wav"), b"x").unwrap();
        let rel = relative(&old, &base.join("smt/stm/rain.wav")).unwrap();
        assert_eq!(rel, "../rain.wav");
        let (p, found) = resolve(&new_root, Some(&rel), Some(&base.join("smt/stm/rain.wav")));
        assert!(found, "found at {}", p.display());
        assert_eq!(p, normalize(&base.join("gugugaga/pleple/stm/rain.wav")));
        // nothing there: the relative place is what it expects
        let (p, found) = resolve(&new_root, Some("../gone.wav"), None);
        assert!(!found);
        assert_eq!(p, normalize(&base.join("gugugaga/pleple/stm/gone.wav")));
    }

    #[test]
    fn the_detector_searches_one_folder_or_all_inside_it() {
        let base = tmp("find");
        std::fs::create_dir_all(base.join("a/b")).unwrap();
        std::fs::write(base.join("Rain.WAV"), b"x").unwrap();
        std::fs::write(base.join("a/b/rain.flac"), b"x").unwrap();
        std::fs::write(base.join("a/notes.txt"), b"x").unwrap();
        let names = vec!["rain.wav".to_string()];
        let (only, _) = find_limited(
            &base,
            &names,
            Detect {
                recursive: false,
                any_extension: false,
                ignore_case: true,
            },
            10_000,
        );
        assert_eq!(only[0].len(), 1, "{:?}", only);
        let (strict, _) = find_limited(
            &base,
            &names,
            Detect {
                recursive: true,
                any_extension: false,
                ignore_case: false,
            },
            10_000,
        );
        assert!(strict[0].is_empty(), "case matters: {:?}", strict);
        let (all, _) = find_limited(
            &base,
            &names,
            Detect {
                recursive: true,
                any_extension: true,
                ignore_case: true,
            },
            10_000,
        );
        assert_eq!(all[0].len(), 2, "both, nearest first: {:?}", all);
        assert!(all[0][0].ends_with("Rain.WAV"));
    }
}
