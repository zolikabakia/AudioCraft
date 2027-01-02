//! The Script window (issue #883, round two): a dockable panel where the person and an AI
//! assistant write and run the same Luau scripts (`src/script.rs` runs them).
//!
//! - The editor is egui's multi-line text field (craft-ui's text field is a form field: no
//!   colours, gutter or find), in code mode, with a line-number gutter, Luau colours (laid out
//!   once per text), indent on Enter, find (Ctrl+F) and its own undo while it has the focus. While
//!   it has the focus the app's shortcuts are off (the app's key handling stands back for any text
//!   field), so Ctrl+Z there never undoes the session; Escape gives the focus back.
//! - Shared with the assistant: `get_script`, `write_script` (based on a version; never over the
//!   person's typing or their unsaved text: then it waits beside it as "Assistant's version", with
//!   Take It / Keep Mine), and `run_script` without code runs the window's text. Lines the
//!   assistant wrote are marked in the margin until the person edits or runs them. Everything the
//!   assistant sends is untrusted: size-limited, and control, invisible and bidirectional
//!   characters are turned into visible `\u{...}` escapes (in a string they mean the same).
//! - Saved scripts are `.luau` text files in the Scripts folder beside the settings; only the
//!   person writes, renames or deletes them. Unsaved text is kept in a draft beside the settings,
//!   so it survives closing the panel and restarting, and is never dropped without a question.

use crate::app::App;
use crate::script::{CODE_LIMIT, RunOpts, ScriptReport};
use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::text_edit::TextEditState;
use egui::{Color32, FontId, Key, Modifiers, Sense, Stroke, pos2, vec2};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The person counts as typing this long after their last keystroke.
pub const TYPING: Duration = Duration::from_secs(5);
/// The file extension of saved scripts.
pub const EXT: &str = "luau";

/// The editor's id.
pub fn editor_id() -> egui::Id {
    egui::Id::unique("script_editor")
}

/// What waits for the person's answer to "discard the unsaved script?".
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptAfter {
    New,
    Open(PathBuf),
    Example(usize),
}

/// The assistant's whole text, waiting beside the person's.
#[derive(Clone, Debug)]
pub struct AssistantVersion {
    pub text: String,
    pub name: String,
}

/// The Script window's document.
#[derive(Default)]
pub struct ScriptDoc {
    pub text: String,
    pub name: String,
    /// The saved script file it was opened from or saved to.
    pub path: Option<PathBuf>,
    /// Goes up with every change of the text, by anyone.
    pub version: u64,
    /// The text as last saved, opened or started anew.
    pub saved_text: String,
    /// The person changed it since it was saved (an assistant's text is not theirs).
    pub own_unsaved: bool,
    pub last_person_edit: Option<Instant>,
    /// Lines (0-based) the assistant wrote, with their text then: marked until changed or run.
    pub assistant_lines: BTreeMap<usize, String>,
    /// "Assistant wrote 12 lines" and the like.
    pub note: Option<String>,
    pub pending: Option<AssistantVersion>,
    /// Showing the assistant's version (true) or the person's.
    pub show_pending: bool,
    /// The line (0-based) of the last error, with its text then: marked until edited.
    pub error_mark: Option<(usize, String)>,
    pub find_open: bool,
    pub find_query: String,
    /// The last match (char range).
    pub find_hit: Option<(usize, usize)>,
    pub focus_find: bool,
    /// Bring this char into view next frame (and put the cursor there).
    pub goto: Option<usize>,
    pub show_help: bool,
    pub help_query: String,
    /// The draft on disk holds this version (None: none does, a write failed).
    pub draft_version: Option<u64>,
    /// When it was last written, or tried.
    pub draft_at: Option<Instant>,
    /// The Scripts folder's files, and when they were read (`kept_scripts`).
    saved_list: Option<(Instant, Vec<(String, PathBuf)>)>,
    /// The colours laid out for (text hash, dark).
    layout_cache: Option<(u64, bool, LayoutJob)>,
    /// The last frame's galley (find, go to line).
    last_galley: Option<(Arc<egui::Galley>, egui::Pos2)>,
}

impl ScriptDoc {
    /// A fresh document (a draft from before is read by `load_draft`).
    pub fn new() -> ScriptDoc {
        ScriptDoc { name: "Untitled".into(), draft_version: Some(0), ..Default::default() }
    }

    /// The text differs from what was saved.
    pub fn unsaved(&self) -> bool {
        self.text != self.saved_text
    }

    /// The person typed in the last few seconds.
    pub fn typing(&self) -> bool {
        self.last_person_edit.is_some_and(|t| t.elapsed() < TYPING)
    }

    fn lines(&self) -> Vec<&str> {
        self.text.split('\n').collect()
    }

    /// Marks whose line changed go (a line edited by the person is theirs now).
    fn prune_marks(&mut self) {
        let lines: Vec<&str> = self.text.split('\n').collect();
        let same = |i: usize, t: &str| lines.get(i) == Some(&t);
        self.assistant_lines.retain(|i, t| same(*i, t));
        if self.error_mark.as_ref().is_some_and(|(i, t)| !same(*i, t)) {
            self.error_mark = None;
        }
    }

    /// The person changed the text (in the editor).
    fn person_changed(&mut self) {
        self.version += 1;
        self.last_person_edit = Some(Instant::now());
        self.own_unsaved = self.unsaved();
        self.prune_marks();
    }

    /// Replace the text with `text` (the person's choice: New, Open, an example, Take It), one
    /// undo step in the editor.
    fn replace(&mut self, ctx: Option<&egui::Context>, text: String) {
        add_editor_undo(ctx, &self.text);
        self.text = text;
        self.version += 1;
        self.assistant_lines.clear();
        self.error_mark = None;
        self.find_hit = None;
    }

    /// The assistant's text goes in (the person is not typing and has no unsaved text of their
    /// own, or it is a change of some lines of this very version): one undo step in the editor,
    /// its changed lines marked. A `whole` new text takes the marks of the old one away.
    fn assistant_replace(&mut self, ctx: Option<&egui::Context>, text: String, whole: bool) -> usize {
        add_editor_undo(ctx, &self.text);
        let old = std::mem::replace(&mut self.text, text);
        let old: Vec<&str> = old.split('\n').collect();
        self.version += 1;
        if whole {
            self.find_hit = None;
            self.error_mark = None;
            self.assistant_lines.clear();
        }
        let mut marked = 0;
        for (i, l) in self.text.split('\n').enumerate() {
            if old.get(i) != Some(&l) && !l.trim().is_empty() {
                self.assistant_lines.insert(i, l.to_string());
                marked += 1;
            }
        }
        marked
    }

    /// The assistant's whole text under `name`. Another name is another script: the window lets
    /// go of the saved file it showed, or Save would write the assistant's script over it.
    fn assistant_script(&mut self, ctx: Option<&egui::Context>, text: String, name: String) -> usize {
        if name != self.name {
            self.path = None;
            self.saved_text = String::new();
        }
        self.name = name;
        self.assistant_replace(ctx, text, true)
    }

    // ---- the draft (unsaved text across closing and restarting)

    fn draft_path() -> Option<PathBuf> {
        crate::prefs::config_dir().map(|d| d.join("script-draft.json"))
    }

    /// The document as the last run left it (the draft beside the settings), or a fresh one.
    pub fn load_draft() -> ScriptDoc {
        let mut d = ScriptDoc::new();
        let Some(p) = Self::draft_path() else { return d };
        let Ok(bytes) = std::fs::read(&p) else { return d };
        let Ok(v) = serde_json::from_slice::<Value>(&bytes) else { return d };
        // whatever its length: a text too long to run is still the person's (ISSUES #900)
        let s = |k: &str| v[k].as_str().map(str::to_string);
        d.text = s("text").unwrap_or_default();
        d.saved_text = s("saved_text").unwrap_or_default();
        d.name = s("name").filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Untitled".into());
        // a saved script's path only when it is one of the Scripts folder's files
        d.path = s("path").map(PathBuf::from).filter(|p| scripts_dir().is_some_and(|dir| inside(&dir, p)));
        d.own_unsaved = d.unsaved();
        d.version = 1;
        d.draft_version = Some(1);
        d
    }

    /// The text can't run: it is longer than a script may be.
    pub fn too_long(&self) -> bool {
        self.text.len() > CODE_LIMIT
    }

    /// `saved_scripts`, read again once the last reading is a second old: the menus that list them
    /// ask on every frame they are open (ISSUES #903).
    pub fn kept_scripts(&mut self) -> &[(String, PathBuf)] {
        if self.saved_list.as_ref().is_none_or(|(at, _)| at.elapsed() >= Duration::from_secs(1)) {
            self.saved_list = Some((Instant::now(), saved_scripts()));
        }
        self.saved_list.as_ref().map_or(&[], |(_, l)| l)
    }

    /// Write the draft (now). A write that failed is tried again (`script_draft_tick`).
    pub fn save_draft(&mut self) {
        let Some(p) = Self::draft_path() else { return };
        let v = json!({
            "text": self.text,
            "saved_text": self.saved_text,
            "name": self.name,
            "path": self.path.as_ref().map(|p| p.to_string_lossy().to_string()),
        });
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let written = crate::audio::write_atomic(&p, v.to_string().as_bytes()).is_ok();
        self.draft_version = written.then_some(self.version);
        self.draft_at = Some(Instant::now());
    }

    /// The saved files changed here (saved, renamed, deleted): the draft follows at once, or the
    /// next start would show the old file's name and path (ISSUES #901), and so does the list.
    fn files_changed(&mut self) {
        self.saved_list = None;
        self.save_draft();
    }
}

/// "Assistant wrote 12 lines".
fn wrote_note(lines: usize) -> String {
    format!("Assistant wrote {lines} line{}", if lines == 1 { "" } else { "s" })
}

/// Put `text` as an undo point of the editor's own history (an assistant's write, Take It,
/// New...): one Ctrl+Z in the editor brings it back.
fn add_editor_undo(ctx: Option<&egui::Context>, text: &str) {
    let Some(ctx) = ctx else { return };
    let id = editor_id();
    let mut st = TextEditState::load(ctx, id).unwrap_or_default();
    let cur = st.cursor.char_range().unwrap_or_default();
    let mut u = st.undoer();
    u.add_undo(&(cur, text.to_string()));
    st.set_undoer(u);
    st.store(ctx, id);
}

/// Untrusted text (an assistant's, a file's) made safe to show: line ends as `\n`, and control,
/// invisible and bidirectional characters as visible `\u{...}` escapes (in a string they mean
/// the same; elsewhere they were never valid code), so the code can't look different from what it
/// does.
pub fn sanitize(text: &str) -> String {
    let t = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(t.len());
    for c in t.chars() {
        if (c.is_control() && c != '\n' && c != '\t') || hidden(c) {
            out.push_str(&format!("\\u{{{:X}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

/// Whether `c` shows as nothing, or turns the reading direction: soft hyphens, joiners, fillers
/// (Hangul, Khmer, Mongolian), variation selectors, line and paragraph separators, bidirectional
/// marks, shorthand controls and Unicode tags (ISSUES #910, #1045): all that Unicode calls
/// Default_Ignorable_Code_Point, and the separators.
pub fn hidden(c: char) -> bool {
    matches!(c as u32,
        0x00AD | 0x034F | 0x061C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F | 0x200B..=0x200F | 0x2028..=0x202E
        | 0x2060..=0x206F | 0x3164 | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFFB | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0000..=0xE0FFF)
}

/// A script text from an assistant, made safe to show (`sanitize`) and no longer than a script may
/// be, before that and after (the escapes make it longer).
fn assistant_code(raw: &str) -> Result<String, String> {
    let code = if raw.len() > CODE_LIMIT { None } else { Some(sanitize(raw)).filter(|t| t.len() <= CODE_LIMIT) };
    code.ok_or_else(|| format!("the script is longer than {} KB", CODE_LIMIT / 1024))
}

// ---- Luau colours

const KEYWORDS: &[&str] = &[
    "and", "break", "continue", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not",
    "or", "repeat", "return", "then", "true", "until", "while", "type", "export",
];
const API: &[&str] = &["session", "print", "math", "string", "table", "os", "utf8", "bit32", "buffer", "pcall", "error", "assert", "tostring", "tonumber", "ipairs", "pairs", "select", "type", "unpack"];

/// The text laid out in Luau's colours.
pub fn highlight(text: &str, dark: bool, font: FontId) -> LayoutJob {
    let (kw, st, cm, nu, ap, tx) = if dark {
        (Color32::from_rgb(198, 134, 220), Color32::from_rgb(214, 170, 110), Color32::from_rgb(110, 150, 110), Color32::from_rgb(170, 210, 150), Color32::from_rgb(110, 180, 230), Color32::from_rgb(220, 220, 220))
    } else {
        (Color32::from_rgb(140, 40, 160), Color32::from_rgb(160, 80, 20), Color32::from_rgb(60, 120, 60), Color32::from_rgb(30, 120, 60), Color32::from_rgb(20, 90, 170), Color32::from_rgb(30, 30, 30))
    };
    let mut job = LayoutJob::default();
    let fmt = |c: Color32| TextFormat { font_id: font.clone(), color: c, ..Default::default() };
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    let push = |job: &mut LayoutJob, a: usize, z: usize, c: Color32| {
        if z > a {
            job.append(&text[a..z], 0.0, fmt(c));
        }
    };
    // a long bracket `[==[`: its level, when one starts at `j`
    let long_open = |j: usize| -> Option<usize> {
        if b.get(j) != Some(&b'[') {
            return None;
        }
        let mut k = j + 1;
        while b.get(k) == Some(&b'=') {
            k += 1;
        }
        (b.get(k) == Some(&b'[')).then_some(k - j - 1)
    };
    let long_close = |from: usize, level: usize| -> usize {
        let close = format!("]{}]", "=".repeat(level));
        text[from..].find(&close).map(|p| from + p + close.len()).unwrap_or(n)
    };
    while i < n {
        let c = b[i];
        if c == b'-' && b.get(i + 1) == Some(&b'-') {
            let end = match long_open(i + 2) {
                Some(level) => long_close(i + 4 + level, level),
                None => text[i..].find('\n').map(|p| i + p).unwrap_or(n),
            };
            push(&mut job, i, end, cm);
            i = end;
        } else if c == b'"' || c == b'\'' || c == b'`' {
            let mut j = i + 1;
            while j < n && b[j] != c && b[j] != b'\n' {
                if b[j] == b'\\' {
                    j += 1;
                }
                j += 1;
            }
            let end = (j + 1).min(n);
            let end = if text.is_char_boundary(end) { end } else { n };
            push(&mut job, i, end, st);
            i = end;
        } else if let Some(level) = long_open(i) {
            let end = long_close(i + 2 + level, level);
            push(&mut job, i, end, st);
            i = end;
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let mut j = i + 1;
            while j < n && (b[j].is_ascii_alphanumeric() || b[j] == b'.' || b[j] == b'_') {
                j += 1;
            }
            push(&mut job, i, j, nu);
            i = j;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let mut j = i + 1;
            while j < n && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            let w = &text[i..j];
            let col = if KEYWORDS.contains(&w) { kw } else if API.contains(&w) { ap } else { tx };
            push(&mut job, i, j, col);
            i = j;
        } else {
            // anything else up to the next character that starts a token
            let mut j = i + text[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
            while j < n && !(b[j].is_ascii_alphanumeric() || matches!(b[j], b'_' | b'"' | b'\'' | b'`' | b'-' | b'[' | b'.')) {
                j += text[j..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
            }
            push(&mut job, i, j, tx);
            i = j;
        }
    }
    job.wrap.max_width = f32::INFINITY;
    job
}

fn text_hash(t: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

/// Byte index of char index `c` in `t`.
fn byte_at(t: &str, c: usize) -> usize {
    t.char_indices().nth(c).map(|(b, _)| b).unwrap_or(t.len())
}

/// The char index where line `l` (0-based) starts.
pub fn line_start(t: &str, l: usize) -> usize {
    if l == 0 {
        return 0;
    }
    let mut seen = 0;
    for (ci, ch) in t.chars().enumerate() {
        if ch == '\n' {
            seen += 1;
            if seen == l {
                return ci + 1;
            }
        }
    }
    t.chars().count()
}

// ---- examples (the tested text of docs/SCRIPTING.md)

/// The ready examples: (one-line description, code), from docs/SCRIPTING.md's "Your first script"
/// and "Examples" (the same text a test runs).
pub fn examples() -> Vec<(String, String)> {
    let mut out = vec![];
    let mut in_examples = false;
    let mut last_line = String::new();
    let mut code: Option<String> = None;
    for line in crate::script::HELP.lines() {
        if let Some(c) = &mut code {
            if line.trim() == "```" {
                out.push((example_title(&last_line), std::mem::take(c)));
                code = None;
            } else {
                c.push_str(line);
                c.push('\n');
            }
            continue;
        }
        if line.starts_with("## ") {
            in_examples = line.contains("Examples") || line.contains("Your first script");
            continue;
        }
        if in_examples && line.trim() == "```lua" {
            code = Some(String::new());
        } else if !line.trim().is_empty() && !line.starts_with("```") {
            last_line = line.trim().to_string();
        }
    }
    out
}

/// An example's line as its title: up to its first parenthesis or colon.
fn example_title(line: &str) -> String {
    let t = line.split(" (").next().unwrap_or(line);
    t.trim_end_matches(':').trim().to_string()
}

// ---- saved scripts

/// The Scripts folder beside the settings.
pub fn scripts_dir() -> Option<PathBuf> {
    crate::prefs::config_dir().map(|d| d.join("Scripts"))
}

/// `p` is a file right inside `dir` (never outside it, never in a folder below).
fn inside(dir: &Path, p: &Path) -> bool {
    p.parent().is_some_and(|q| q == dir) && p.file_name().is_some()
}

/// A script's name made safe as a file name: letters, digits, spaces, `-`, `_`, `.`, `(` and `)`
/// (anything else becomes `_`), no leading or trailing dots and spaces, at most 64 characters, and
/// never a name Windows keeps for devices. None when nothing is left.
pub fn safe_name(name: &str) -> Option<String> {
    let mut s: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '(' | ')') { c } else { '_' })
        .take(64)
        .collect();
    let ext = format!(".{EXT}");
    if s.to_lowercase().ends_with(&ext) {
        s.truncate(s.len() - ext.len());
    }
    let s = s.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    if s.is_empty() || s.chars().all(|c| c == '_') {
        return None;
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
    Some(if reserved { format!("{s}_") } else { s })
}

/// A script file's name as the window shows it (without its extension).
fn stem_of(p: &Path) -> String {
    p.file_stem().map_or_else(|| "Script".into(), |s| s.to_string_lossy().to_string())
}

/// The saved scripts, by name.
pub fn saved_scripts() -> Vec<(String, PathBuf)> {
    let Some(dir) = scripts_dir() else { return vec![] };
    let Ok(rd) = std::fs::read_dir(&dir) else { return vec![] };
    let mut v: Vec<(String, PathBuf)> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXT)))
        .filter_map(|p| Some((p.file_stem()?.to_string_lossy().to_string(), p)))
        .collect();
    v.sort_by_key(|a| a.0.to_lowercase());
    v
}

/// The biggest file the window opens: more than runs (`CODE_LIMIT`), so whatever it saved it
/// can open again (ISSUES #900).
pub const FILE_LIMIT: usize = 16 << 20;

/// A script file's text: refused when it is too big, not text, or damaged.
pub fn read_script_file(p: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(p).map_err(|e| format!("could not read {}: {e}", p.display()))?;
    if meta.len() > FILE_LIMIT as u64 {
        return Err(format!("{} is too big for a script (more than {} MB)", p.display(), FILE_LIMIT >> 20));
    }
    let bytes = std::fs::read(p).map_err(|e| format!("could not read {}: {e}", p.display()))?;
    if bytes.contains(&0) {
        return Err(format!("{} is not a text file", p.display()));
    }
    let text = String::from_utf8(bytes).map_err(|_| format!("{} is not UTF-8 text (damaged, or not a script)", p.display()))?;
    Ok(sanitize(text.strip_prefix('\u{feff}').unwrap_or(&text)))
}

// ---- the panel

impl App {
    /// The document after a run of the window's text: an error's line is marked; the assistant's
    /// marks go (the person ran them).
    pub fn script_doc_after_run(&mut self, rep: &ScriptReport, code: &str) {
        let doc = &mut self.extra.script_doc;
        if code != doc.text {
            return;
        }
        doc.assistant_lines.clear();
        doc.error_mark = rep.line.and_then(|l| {
            let i = (l as usize).checked_sub(1)?;
            doc.text.split('\n').nth(i).map(|t| (i, t.to_string()))
        });
    }

    /// Keep the draft on disk: a moment after the last change, and `now` on closing (the last
    /// words typed; ISSUES #902). A screenshot run shows an example in the window, which never
    /// goes over the person's draft (ISSUES #905).
    pub fn script_draft_tick(&mut self, now: bool) {
        let doc = &mut self.extra.script_doc;
        let due = now || doc.draft_at.is_none_or(|t| t.elapsed() > Duration::from_millis(500));
        if self.screenshot.is_none() && due && doc.draft_version != Some(doc.version) {
            doc.save_draft();
        }
    }

    /// Run the window's text (a trial only lists what would change).
    pub fn script_run_window(&mut self, trial: bool) -> Result<(), String> {
        let doc = &self.extra.script_doc;
        if doc.text.trim().is_empty() {
            return Err("The Script window is empty: write a script or pick an example first.".into());
        }
        let code = doc.text.clone();
        let name = doc.name.clone();
        self.extra.script_doc.assistant_lines.clear();
        self.script_start(&code, RunOpts { name: name.clone(), trial, seed: 0 }, name).map_err(|r| r.error.unwrap_or_default())
    }

    /// Start anew, open, or load an example: asks first when the person's text is unsaved.
    pub fn script_after(&mut self, then: ScriptAfter, ctx: Option<&egui::Context>, asked: bool) -> Result<(), String> {
        if !asked && self.extra.script_doc.own_unsaved && !self.extra.script_doc.text.trim().is_empty() {
            self.dialog = Some(crate::app::Dialog::ScriptDiscard { then });
            return Ok(());
        }
        let (text, name, path) = match then {
            ScriptAfter::New => (String::new(), "Untitled".to_string(), None),
            ScriptAfter::Open(p) => {
                let t = read_script_file(&p)?;
                let n = stem_of(&p);
                let saved = scripts_dir().is_some_and(|d| inside(&d, &p));
                (t, n, saved.then_some(p))
            }
            ScriptAfter::Example(i) => {
                let ex = examples();
                let (d, c) = ex.get(i).cloned().ok_or("There is no such example.")?;
                (c, d, None)
            }
        };
        let doc = &mut self.extra.script_doc;
        doc.replace(ctx, text.clone());
        doc.name = name;
        doc.saved_text = if path.is_some() { text } else { String::new() };
        doc.path = path;
        doc.own_unsaved = false;
        doc.note = None;
        self.show_panel(crate::workspace::PanelId::Script);
        Ok(())
    }

    /// Save the window's text in the Scripts folder (asks for a name the first time).
    pub fn script_save(&mut self, name: Option<String>) -> Result<(), String> {
        let dir = scripts_dir().ok_or("There is no settings folder on this system.")?;
        let path = match (name, self.extra.script_doc.path.clone()) {
            (None, Some(p)) if inside(&dir, &p) => p,
            (None, _) => {
                let n = self.extra.script_doc.name.clone();
                self.dialog = Some(crate::app::Dialog::ScriptName { name: if n == "Untitled" { String::new() } else { n }, rename: None });
                return Ok(());
            }
            (Some(n), _) => {
                let safe = safe_name(&n).ok_or("Give the script a name.")?;
                let p = dir.join(format!("{safe}.{EXT}"));
                if p.exists() && self.extra.script_doc.path.as_deref() != Some(p.as_path()) {
                    return Err(format!("A saved script is already called \"{safe}\": choose another name."));
                }
                p
            }
        };
        if !inside(&dir, &path) {
            return Err("A script is saved only in the Scripts folder.".into());
        }
        std::fs::create_dir_all(&dir).map_err(|e| format!("could not make the Scripts folder: {e}"))?;
        let text = self.extra.script_doc.text.clone();
        if text.len() > FILE_LIMIT {
            return Err(format!("The script is too long to save (more than {} MB).", FILE_LIMIT >> 20));
        }
        crate::audio::write_atomic(&path, text.as_bytes()).map_err(|e| format!("could not save the script: {e}"))?;
        let doc = &mut self.extra.script_doc;
        doc.saved_text = text;
        doc.own_unsaved = false;
        doc.name = stem_of(&path);
        doc.path = Some(path);
        doc.files_changed();
        self.status = format!("Script \"{}\" saved", self.extra.script_doc.name);
        Ok(())
    }

    /// Rename a saved script (within the Scripts folder).
    pub fn script_rename(&mut self, from: &Path, name: &str) -> Result<(), String> {
        let dir = scripts_dir().ok_or("There is no settings folder on this system.")?;
        if !inside(&dir, from) || !from.is_file() {
            return Err("Only a saved script in the Scripts folder can be renamed.".into());
        }
        let safe = safe_name(name).ok_or("Give the script a name.")?;
        let to = dir.join(format!("{safe}.{EXT}"));
        if to.exists() && to != from {
            return Err(format!("A saved script is already called \"{safe}\"."));
        }
        std::fs::rename(from, &to).map_err(|e| format!("could not rename the script: {e}"))?;
        let doc = &mut self.extra.script_doc;
        if doc.path.as_deref() == Some(from) {
            doc.path = Some(to);
            doc.name = safe;
        }
        doc.files_changed();
        Ok(())
    }

    /// Delete a saved script (asked first; AudioCraft has no Recycle Bin path, so it is gone).
    pub fn script_delete(&mut self, p: &Path) -> Result<(), String> {
        let dir = scripts_dir().ok_or("There is no settings folder on this system.")?;
        if !inside(&dir, p) || !p.is_file() {
            return Err("Only a saved script in the Scripts folder can be deleted.".into());
        }
        std::fs::remove_file(p).map_err(|e| format!("could not delete the script: {e}"))?;
        let doc = &mut self.extra.script_doc;
        if doc.path.as_deref() == Some(p) {
            doc.path = None;
            doc.saved_text = String::new();
            doc.own_unsaved = doc.unsaved();
        }
        doc.files_changed();
        Ok(())
    }

    /// Run a saved script on the session (Multitrack > Scripts): one undo step named after it.
    pub fn run_saved_script(&mut self, p: &Path) -> Result<(), String> {
        let code = read_script_file(p)?;
        let name = stem_of(p);
        self.script_start(&code, RunOpts { name: name.clone(), trial: false, seed: 0 }, name).map_err(|r| r.error.unwrap_or_default())
    }

    /// Text an assistant sends (write_script, run_script with code) goes into the window, or
    /// beside it when the person is typing or has unsaved text of their own. The panel opens by
    /// itself when the preference says so (it never takes the keyboard focus).
    pub fn script_assistant_text(&mut self, text: String, name: Option<String>, ctx: Option<&egui::Context>) -> Value {
        let doc = &mut self.extra.script_doc;
        let name = name.unwrap_or_else(|| doc.name.clone());
        let beside = doc.typing() || (doc.own_unsaved && !doc.text.trim().is_empty());
        let lines = text.lines().count();
        let answer = if beside {
            doc.pending = Some(AssistantVersion { text, name });
            doc.note = Some(format!("The assistant's version ({lines} lines) waits beside yours: Take It or Keep Mine"));
            json!({"written": false, "beside": true, "message": "the person is typing or has unsaved text: your text waits beside theirs as \"Assistant's version\" until they take it or keep theirs", "version": doc.version})
        } else {
            let marked = doc.assistant_script(ctx, text, name);
            doc.note = Some(wrote_note(marked));
            json!({"written": true, "version": doc.version, "lines": marked})
        };
        if self.prefs.script_open_on_write {
            self.show_panel(crate::workspace::PanelId::Script);
        }
        if let Some(n) = self.extra.script_doc.note.clone() {
            self.status = n;
        }
        answer
    }

    /// The assistant's `get_script`.
    pub fn mcp_get_script(&self, ctx: &egui::Context) -> Value {
        let d = &self.extra.script_doc;
        let focused = ctx.memory(|m| m.has_focus(editor_id()));
        let last = self.extra.script_last.as_ref().map(|r| r.to_json());
        json!({
            "text": d.text,
            "name": d.name,
            "version": d.version,
            "typing": d.typing() || focused,
            "unsaved": d.own_unsaved,
            "assistant_version_waiting": d.pending.is_some(),
            "running": self.extra.script.is_some(),
            "last_run": last,
        })
    }

    /// The assistant's `write_script`: the whole text, or lines `start_line..=end_line` (from 1)
    /// replaced, based on `version`; never over the person's newer text.
    pub fn mcp_write_script(&mut self, args: &Value, ctx: &egui::Context) -> Result<Value, String> {
        let base = args.get("version").and_then(|v| v.as_u64()).ok_or("version must be the version get_script gave (the text you based this on)")?;
        let text = assistant_code(args.get("text").and_then(|v| v.as_str()).ok_or("text must be the script text")?)?;
        let name = args.get("name").and_then(|v| v.as_str()).and_then(crate::script::script_name);
        let doc = &self.extra.script_doc;
        if base != doc.version {
            return Ok(json!({"written": false, "refused": "the window's text changed since that version: here it is as it is now; base your change on it", "version": doc.version, "text": doc.text}));
        }
        let range = (args.get("start_line"), args.get("end_line"));
        let whole = match range {
            (None, None) => text,
            (Some(a), Some(b)) => {
                let (a, b) = (a.as_u64().ok_or("start_line must be a line number from 1")? as usize, b.as_u64().ok_or("end_line must be a line number")? as usize);
                let lines = doc.lines();
                if a == 0 || a > lines.len() + 1 || b + 1 < a || b > lines.len() {
                    return Err(format!("the lines must be within 1..{} (end_line = start_line - 1 inserts)", lines.len()));
                }
                let joined = [&lines[..a - 1], &text.split('\n').collect::<Vec<_>>(), &lines[b..]].concat().join("\n");
                if joined.len() > CODE_LIMIT {
                    return Err(format!("the script would be longer than {} KB", CODE_LIMIT / 1024));
                }
                // a range is based on this very version: it never lands over newer typing, so it
                // goes in (the person sees it marked)
                let doc = &mut self.extra.script_doc;
                let marked = doc.assistant_replace(Some(ctx), joined, false);
                doc.note = Some(wrote_note(marked));
                if self.prefs.script_open_on_write {
                    self.show_panel(crate::workspace::PanelId::Script);
                }
                return Ok(json!({"written": true, "version": self.extra.script_doc.version, "lines": marked}));
            }
            _ => return Err("give both start_line and end_line, or neither (the whole text)".into()),
        };
        Ok(self.script_assistant_text(whole, name, Some(ctx)))
    }

    /// The code and options of an assistant's run_script: its `code` (shown in the window, or
    /// beside it), or the window's text. A trial needs no permission, so its code goes into the
    /// window only when the assistant may write there without asking (ISSUES #887).
    pub fn script_assistant_run_code(&mut self, args: &Value, ctx: Option<&egui::Context>) -> Result<(String, RunOpts), String> {
        let mut opts = crate::script::opts_from_args(args)?;
        match args.get("code").filter(|v| !v.is_null()) {
            Some(code) => {
                let code = assistant_code(code.as_str().ok_or("code must be the script text")?)?;
                if !opts.trial || self.mcp_writes_freely() {
                    self.script_assistant_text(code.clone(), Some(opts.name.clone()), ctx);
                }
                Ok((code, opts))
            }
            None => {
                let d = &self.extra.script_doc;
                if d.text.trim().is_empty() {
                    return Err("the Script window is empty: give code, or write_script first".into());
                }
                if args.get("name").is_none() {
                    opts.name = d.name.clone();
                }
                Ok((d.text.clone(), opts))
            }
        }
    }

    /// The Script panel.
    pub fn script_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let running = self.extra.script.is_some();
        let mut run: Option<bool> = None;
        let mut after: Option<ScriptAfter> = None;
        let mut save = false;
        let mut stop = false;
        let mut open_dialog = false;
        let mut take: Option<bool> = None;
        let mut rename: Option<(PathBuf, String)> = None;
        let mut delete: Option<PathBuf> = None;
        let mut run_saved: Option<PathBuf> = None;
        let mut open_folder = false;
        // ---- the toolbar
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!running, |ui| {
                if crate::cw::button(ui, "\u{25B6} Run").on_hover_text("Run the script on the session: its changes are one undo step (Ctrl+Enter)").clicked() {
                    run = Some(false);
                }
                if crate::cw::button(ui, "Trial Run").on_hover_text("Run it without changing anything: lists what would change (Ctrl+Shift+Enter)").clicked() {
                    run = Some(true);
                }
            });
            ui.add_enabled_ui(running, |ui| {
                if crate::cw::button(ui, "\u{25A0} Stop").on_hover_text("Stop the running script: nothing of it is applied").clicked() {
                    stop = true;
                }
            });
            ui.separator();
            if crate::cw::button(ui, "New").on_hover_text("Start a new, empty script (asks first when yours is not saved)").clicked() {
                after = Some(ScriptAfter::New);
            }
            if crate::cw::button(ui, "Open...").on_hover_text("Open a .luau script file").clicked() {
                open_dialog = true;
            }
            if crate::cw::button(ui, "Save").on_hover_text("Save the script in the Scripts folder (it then shows under Multitrack > Scripts)").clicked() {
                save = true;
            }
            crate::cmenu::combo(ui, 90.0, "Saved", |ui| {
                // (the folder is read while the menu is open, not on every frame of the panel)
                let saved = self.extra.script_doc.kept_scripts();
                if saved.is_empty() {
                    crate::cw::label(ui, "No saved scripts yet");
                }
                for (name, p) in saved {
                    crate::cmenu::submenu(ui, name, |ui| {
                        if crate::cmenu::item(ui, true, "Open", "", "").clicked() {
                            after = Some(ScriptAfter::Open(p.clone()));
                            ui.close();
                        }
                        if crate::cmenu::item(ui, true, "Run", "", "").clicked() {
                            run_saved = Some(p.clone());
                            ui.close();
                        }
                        if crate::cmenu::item(ui, true, "Rename...", "", "").clicked() {
                            rename = Some((p.clone(), name.clone()));
                            ui.close();
                        }
                        if crate::cmenu::item(ui, true, "Delete...", "", "").clicked() {
                            delete = Some(p.clone());
                            ui.close();
                        }
                    });
                }
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, true, "Open Scripts Folder", "", "").clicked() {
                    open_folder = true;
                    ui.close();
                }
            });
            crate::cmenu::combo(ui, 100.0, "Examples", |ui| {
                for (i, (d, _)) in examples().iter().enumerate() {
                    if crate::cmenu::item(ui, true, d, "", "").clicked() {
                        after = Some(ScriptAfter::Example(i));
                        ui.close();
                    }
                }
            });
            let help_on = self.extra.script_doc.show_help;
            if crate::cw::button(ui, if help_on { "Close Help" } else { "Help" }).on_hover_text("The script API, with examples (searchable)").clicked() {
                self.extra.script_doc.show_help = !help_on;
            }
        });
        {
            let d = &self.extra.script_doc;
            let mut line = d.name.clone();
            if d.unsaved() {
                line.push_str(" \u{2022} not saved");
            }
            if d.too_long() {
                line.push_str(&format!(" \u{2022} too long to run (over {} KB)", CODE_LIMIT / 1024));
            }
            if let Some(j) = &self.extra.script {
                line = format!("Running \"{}\"... (the app stays usable; Stop ends it)", j.run.opts.name);
            }
            ui.horizontal(|ui| {
                if running {
                    ui.add(egui::Spinner::new().size(12.0));
                }
                crate::cw::text_as(ui, line, crate::cw::Look::new().caption().muted());
            });
            if let Some(n) = &d.note {
                crate::cw::text_as(ui, n.clone(), crate::cw::Look::new().caption());
            }
        }
        // ---- the assistant's version, beside the person's
        if self.extra.script_doc.pending.is_some() {
            let lines = self.extra.script_doc.pending.as_ref().map(|p| p.text.lines().count()).unwrap_or(0);
            ui.horizontal_wrapped(|ui| {
                let d = &mut self.extra.script_doc;
                if ui.selectable_label(!d.show_pending, "Your script").clicked() {
                    d.show_pending = false;
                }
                if ui.selectable_label(d.show_pending, format!("Assistant's version ({lines} lines)")).clicked() {
                    d.show_pending = true;
                }
                if crate::cw::button(ui, "Take It").on_hover_text("Use the assistant's version (Ctrl+Z in the editor brings yours back)").clicked() {
                    take = Some(true);
                }
                if crate::cw::button(ui, "Keep Mine").on_hover_text("Keep your script; the assistant's version goes").clicked() {
                    take = Some(false);
                }
            });
        }
        if !self.extra.script_doc.assistant_lines.is_empty() {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(4.0, 12.0), Sense::hover());
                ui.painter().rect_filled(r, 0.0, assistant_colour());
                crate::cw::text_as(ui, "lines the assistant wrote (until you edit or run them)", crate::cw::Look::new().caption().muted());
            });
        }
        if self.extra.script_doc.find_open {
            self.script_find_bar(ui);
        }
        // ---- the editor and, under it, the results (or the help page)
        let avail = ui.available_height();
        let editor_h = (avail * 0.62).max(120.0).min(avail - 60.0).max(60.0);
        let keys = self.script_editor(ui, editor_h);
        run = run.or(keys);
        ui.separator();
        if self.extra.script_doc.show_help {
            self.script_help_view(ui);
        } else {
            self.script_results(ui);
        }
        // ---- what was asked
        if stop {
            self.script_stop();
        }
        if let Some(t) = run
            && let Err(e) = self.script_run_window(t)
        {
            self.status = e;
        }
        if let Some(a) = after
            && let Err(e) = self.script_after(a, Some(&ctx), false)
        {
            self.message("Script", &e);
        }
        if open_dialog && !cfg!(test) {
            let start = scripts_dir();
            let mut fd = rfd::FileDialog::new().add_filter("Luau script", &[EXT, "lua", "txt"]);
            if let Some(d) = start {
                fd = fd.set_directory(d);
            }
            if let Some(p) = crate::sysui::Ask::ask_file(fd)
                && let Err(e) = self.script_after(ScriptAfter::Open(p), Some(&ctx), false)
            {
                self.message("Script", &e);
            }
        }
        if save && let Err(e) = self.script_save(None) {
            self.message("Script", &e);
        }
        if let Some(t) = take {
            self.script_take(t, Some(&ctx));
        }
        if let Some((p, n)) = rename {
            self.dialog = Some(crate::app::Dialog::ScriptName { name: n, rename: Some(p) });
        }
        if let Some(p) = delete {
            self.dialog = Some(crate::app::Dialog::ScriptDelete { path: p });
        }
        if let Some(p) = run_saved
            && let Err(e) = self.run_saved_script(&p)
        {
            self.message("Script", &e);
        }
        if open_folder {
            let _ = self.exec("script.open_folder", &ctx);
        }
    }

    /// Take the assistant's version (one Ctrl+Z in the editor brings the person's back) or keep
    /// the person's.
    pub fn script_take(&mut self, take: bool, ctx: Option<&egui::Context>) {
        let d = &mut self.extra.script_doc;
        let Some(p) = d.pending.take() else { return };
        d.show_pending = false;
        if take {
            let marked = d.assistant_script(ctx, p.text, p.name);
            d.own_unsaved = d.unsaved();
            d.note = Some(format!("You took the assistant's version ({marked} lines marked)"));
        } else {
            d.note = None;
        }
    }

    fn script_find_bar(&mut self, ui: &mut egui::Ui) {
        let mut next = false;
        let mut close = false;
        ui.horizontal(|ui| {
            let d = &mut self.extra.script_doc;
            crate::cw::label(ui, "Find:");
            let r = ui.add(egui::TextEdit::singleline(&mut d.find_query).desired_width(160.0).id_salt("script_find"));
            if d.focus_find {
                r.request_focus();
                d.focus_find = false;
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                next = true;
                d.focus_find = true;
            }
            if r.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close = true;
            }
            if crate::cw::button(ui, "Next").on_hover_text("The next place it is found (Enter, F3)").clicked() {
                next = true;
            }
            if crate::cw::button(ui, "Close").on_hover_text("Close Find (Escape)").clicked() {
                close = true;
            }
            if let Some((a, _)) = d.find_hit {
                let line = d.text.chars().take(a).filter(|c| *c == '\n').count() + 1;
                crate::cw::text_as(ui, format!("line {line}"), crate::cw::Look::new().caption().muted());
            } else if !d.find_query.is_empty() && next {
                crate::cw::text_as(ui, "not found", crate::cw::Look::new().caption().muted());
            }
        });
        if ui.input(|i| i.key_pressed(Key::F3)) {
            next = true;
        }
        if next {
            self.script_find_next();
        }
        if close {
            let d = &mut self.extra.script_doc;
            d.find_open = false;
            d.find_hit = None;
        }
    }

    /// The next place the find text is (letter case ignored), from the last one; wraps around.
    pub fn script_find_next(&mut self) -> Option<usize> {
        let d = &mut self.extra.script_doc;
        if d.find_query.is_empty() {
            return None;
        }
        let hay: Vec<char> = d.text.to_lowercase().chars().collect();
        let needle: Vec<char> = d.find_query.to_lowercase().chars().collect();
        if needle.len() > hay.len() || hay.len() != d.text.chars().count() {
            d.find_hit = None;
            return None;
        }
        let from = d.find_hit.map(|h| h.0 + 1).unwrap_or(0);
        let at = |i: usize| hay[i..].starts_with(&needle);
        let found = (from..=hay.len() - needle.len()).find(|&i| at(i)).or_else(|| (0..from.min(hay.len() - needle.len() + 1)).find(|&i| at(i)));
        d.find_hit = found.map(|a| (a, a + needle.len()));
        if let Some(a) = found {
            d.goto = Some(a);
        }
        found
    }

    /// Go to line `l` (from 1) in the editor: the cursor there, in view, the editor focused.
    pub fn script_goto_line(&mut self, l: u32, ctx: &egui::Context) {
        let d = &mut self.extra.script_doc;
        let c = line_start(&d.text, (l as usize).saturating_sub(1));
        d.goto = Some(c);
        let id = editor_id();
        let mut st = TextEditState::load(ctx, id).unwrap_or_default();
        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(c))));
        st.store(ctx, id);
        ctx.memory_mut(|m| m.request_focus(id));
        self.extra.script_doc.show_pending = false;
    }

    /// The editor: gutter, colours, marks; its own keys while focused. A run asked from the keys
    /// (Ctrl+Enter, Ctrl+Shift+Enter).
    fn script_editor(&mut self, ui: &mut egui::Ui, height: f32) -> Option<bool> {
        let ctx = ui.ctx().clone();
        let id = editor_id();
        let focused = ctx.memory(|m| m.has_focus(id));
        let mut run = None;
        let mut enter = false;
        if focused {
            // (the repeats of a key held run nothing; those of a press from before the editor had
            // the keys never come here: `claim_button_keys`)
            ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { key: Key::Enter, repeat: true, modifiers, .. } if modifiers.command)));
            for (m, trial) in [(Modifiers::COMMAND | Modifiers::SHIFT, true), (Modifiers::COMMAND, false)] {
                if ui.input_mut(|i| i.consume_key(m, Key::Enter)) {
                    run = Some(trial);
                }
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
                let d = &mut self.extra.script_doc;
                d.find_open = true;
                d.focus_find = true;
            }
            enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        }
        let dark = ui.visuals().dark_mode;
        let font = FontId::monospace(13.0);
        let row_h = ui.fonts_mut(|f| f.row_height(&font));
        let show_pending = self.extra.script_doc.show_pending && self.extra.script_doc.pending.is_some();
        let d = &mut self.extra.script_doc;
        let mut text = if show_pending { d.pending.as_ref().map(|p| p.text.clone()).unwrap_or_default() } else { std::mem::take(&mut d.text) };
        let mut cache = d.layout_cache.take();
        let lines = text.split('\n').count().max(1);
        let gutter_w = (lines.to_string().len() as f32 + 1.5) * row_h * 0.55 + 10.0;
        let goto = d.goto.take();
        let marks: Vec<usize> = d.assistant_lines.keys().copied().collect();
        let err_line = d.error_mark.as_ref().map(|m| m.0);
        let hit = d.find_hit;
        let empty = text.is_empty() && !show_pending;
        let mut changed = false;
        let mut galley_out: Option<(Arc<egui::Galley>, egui::Pos2)> = None;
        let area = egui::ScrollArea::both().id_salt("script_scroll").max_height(height).auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let (gutter, _) = ui.allocate_exact_size(vec2(gutter_w, row_h * lines as f32), Sense::hover());
                let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, _wrap: f32| {
                    let s = buf.as_str();
                    let h = text_hash(s);
                    let job = match &cache {
                        Some((ch, cd, job)) if *ch == h && *cd == dark => job.clone(),
                        _ => {
                            let job = highlight(s, dark, font.clone());
                            cache = Some((h, dark, job.clone()));
                            job
                        }
                    };
                    ui.painter().layout_job(job)
                };
                let te = egui::TextEdit::multiline(&mut text)
                    .id(id)
                    .code_editor()
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY)
                    .desired_rows(((height / row_h) as usize).max(4))
                    .interactive(!show_pending)
                    .layouter(&mut layouter);
                let out = te.show(ui);
                changed = out.response.changed();
                let p = ui.painter();
                let galley = out.galley.clone();
                let gp = out.galley_pos;
                // line numbers and marks, row by row (a logical line starts after a newline)
                let mut line = 0usize;
                let mut starts = true;
                for row in galley.rows.iter() {
                    let r = row.rect().translate(gp.to_vec2());
                    if starts {
                        let col = if Some(line) == err_line { Color32::from_rgb(230, 90, 90) } else { crate::theme::text_dim() };
                        p.text(pos2(gutter.right() - 6.0, r.center().y), egui::Align2::RIGHT_CENTER, format!("{}", line + 1), FontId::monospace(11.0), col);
                        if marks.contains(&line) {
                            p.rect_filled(egui::Rect::from_min_max(pos2(gutter.right() - 3.0, r.top()), pos2(gutter.right(), r.bottom())), 0.0, assistant_colour());
                        }
                    }
                    if Some(line) == err_line {
                        let w = r.width().max(ui.clip_rect().width());
                        p.rect_filled(egui::Rect::from_min_size(r.min, vec2(w, r.height())), 0.0, Color32::from_rgba_unmultiplied(230, 60, 60, 40));
                    }
                    starts = row.ends_with_newline;
                    if row.ends_with_newline {
                        line += 1;
                    }
                }
                if let Some((a, b)) = hit {
                    let ra = galley.pos_from_cursor(CCursor::new(a)).translate(gp.to_vec2());
                    let rb = galley.pos_from_cursor(CCursor::new(b)).translate(gp.to_vec2());
                    let r = egui::Rect::from_min_max(ra.min, pos2(rb.max.x.max(ra.min.x + 4.0), ra.max.y));
                    p.rect_filled(r, 2.0, Color32::from_rgba_unmultiplied(240, 200, 60, 70));
                    p.rect_stroke(r, 2.0, Stroke::new(1.0, Color32::from_rgb(240, 200, 60)), egui::StrokeKind::Outside);
                }
                if let Some(c) = goto {
                    let r = galley.pos_from_cursor(CCursor::new(c)).translate(gp.to_vec2());
                    ui.scroll_to_rect(r.expand(row_h), Some(egui::Align::Center));
                }
                if empty && !out.response.has_focus() {
                    let hint = "This is the Script window. A script changes the whole session in one go: for example, fade every short clip, pan a track's clips, or group tracks by name.\n\nPick one under Examples, write your own, or let your AI assistant write one here. Run it with Run (Ctrl+Enter); Trial Run shows what would change without changing anything. Ctrl+Z outside the editor takes a run back.";
                    let r = out.response.rect.shrink(8.0);
                    let g = ui.painter().layout(hint.to_string(), FontId::proportional(12.5), crate::theme::text_dim(), r.width().clamp(160.0, 460.0));
                    p.galley(r.min, g, crate::theme::text_dim());
                }
                galley_out = Some((galley, gp));
            });
        });
        let _ = area;
        let d = &mut self.extra.script_doc;
        d.layout_cache = cache;
        d.last_galley = galley_out;
        if !show_pending {
            d.text = text;
            if changed {
                d.person_changed();
            }
        }
        // indent on Enter: the new line starts as indented as the one before (one step more
        // after `do`, `then`, `function ...(...)`, `repeat`, `{` or `(`)
        if enter && !show_pending {
            let mut st = TextEditState::load(&ctx, id).unwrap_or_default();
            let range = st.cursor.char_range().unwrap_or_default();
            let (a, b) = {
                let (x, y) = (range.primary.index.0, range.secondary.index.0);
                (x.min(y), x.max(y))
            };
            let d = &mut self.extra.script_doc;
            let (ba, bb) = (byte_at(&d.text, a), byte_at(&d.text, b));
            let line_begin = d.text[..ba].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let line = &d.text[line_begin..ba];
            let mut indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
            let t = line.trim_end();
            let opens = t.ends_with(" do") || t == "do" || t.ends_with(" then") || t.ends_with(')') && t.contains("function") || t.ends_with("repeat") || t.ends_with('{') || t.ends_with('(') || t.ends_with("else");
            if opens {
                indent.push_str("  ");
            }
            add_editor_undo(Some(&ctx), &d.text);
            let ins = format!("\n{indent}");
            d.text.replace_range(ba..bb, &ins);
            let c = a + ins.chars().count();
            st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(c))));
            st.store(&ctx, id);
            d.person_changed();
        }
        run
    }

    fn script_results(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut goto: Option<u32> = None;
        egui::ScrollArea::vertical().id_salt("script_results").auto_shrink([false, false]).show(ui, |ui| {
            if let Some(j) = &self.extra.script {
                crate::cw::text_as(ui, format!("Running \"{}\"...", j.run.opts.name), crate::cw::Look::new().strong());
                return;
            }
            let Some(r) = &self.extra.script_last else {
                crate::cw::text_as(ui, "The output, the changes and any error of a run show here.", crate::cw::Look::new().caption().muted());
                return;
            };
            if let Some(e) = &r.error {
                let text = match r.line {
                    Some(l) => format!("Error on line {l}: {e}"),
                    None => format!("Error: {e}"),
                };
                let resp = ui.add(egui::Label::new(egui::RichText::new(text).color(Color32::from_rgb(230, 100, 100))).sense(Sense::click()));
                if let Some(l) = r.line
                    && resp.on_hover_text("Go to the line").clicked()
                {
                    goto = Some(l);
                }
                crate::cw::text_as(ui, "Nothing was changed.", crate::cw::Look::new().caption().muted());
            } else if r.trial && r.changes.is_empty() {
                crate::cw::text_as(ui, format!("Trial run of \"{}\": nothing was changed, and running it would change nothing.", r.name), crate::cw::Look::new().strong());
            } else if r.trial {
                crate::cw::text_as(ui, format!("Trial run of \"{}\": nothing was changed. Running it would make {} change(s):", r.name, r.changes.len()), crate::cw::Look::new().strong());
            } else if r.stale {
                crate::cw::text_as(ui, "Not applied: the session changed while the script ran. Run it again.", crate::cw::Look::new().strong());
            } else if r.applied && !r.undo_step {
                crate::cw::text_as(ui, "Done. Only the playhead, the selection or folding changed: no undo step.", crate::cw::Look::new().strong());
            } else if r.applied {
                crate::cw::text_as(ui, format!("Done: {} change(s), one undo step \"{}\" (Ctrl+Z outside the editor takes it back).", r.changes.len(), r.name), crate::cw::Look::new().strong());
            } else {
                crate::cw::text_as(ui, "The script ran and changed nothing.", crate::cw::Look::new().strong());
            }
            if r.error.is_none() {
                for c in r.changes.iter().take(200) {
                    crate::cw::text_as(ui, format!("\u{2022} {c}"), crate::cw::Look::new().caption());
                }
                if r.changes.len() > 200 {
                    crate::cw::text_as(ui, format!("... and {} more", r.changes.len() - 200), crate::cw::Look::new().caption().muted());
                }
            }
            if !r.output.is_empty() {
                ui.add_space(4.0);
                crate::cw::text_as(ui, "Printed:", crate::cw::Look::new().caption().muted());
                ui.add(egui::Label::new(egui::RichText::new(r.output.trim_end()).monospace()).selectable(true));
            }
        });
        if let Some(l) = goto {
            self.script_goto_line(l, &ctx);
        }
    }

    fn script_help_view(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            crate::cw::label(ui, "Search help:");
            ui.add(egui::TextEdit::singleline(&mut self.extra.script_doc.help_query).desired_width(180.0).id_salt("script_help_find"));
        });
        let q = self.extra.script_doc.help_query.to_lowercase();
        egui::ScrollArea::vertical().id_salt("script_help").auto_shrink([false, false]).show(ui, |ui| {
            for section in help_sections(&q) {
                ui.add(egui::Label::new(egui::RichText::new(section).size(12.0)).selectable(true));
                ui.add_space(6.0);
            }
        });
    }
}

/// The help page's sections (split at its headings) that hold `query` (all when empty).
pub fn help_sections(query: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    for line in crate::script::HELP.lines() {
        if line.starts_with("## ") && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        cur.push_str(line);
        cur.push('\n');
    }
    out.push(cur);
    out.into_iter().filter(|s| query.is_empty() || s.to_lowercase().contains(query)).collect()
}

/// The colour of the assistant's lines in the margin.
pub fn assistant_colour() -> Color32 {
    Color32::from_rgb(120, 170, 255)
}
