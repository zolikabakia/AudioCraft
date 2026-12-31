//! Offline media and the Relink Media window.
//!
//! A session whose media cannot be found keeps its clips: each missing file becomes an
//! *offline* placeholder (silent, marked "Offline" in the Files panel) that remembers where it
//! was expected, so saving keeps the link and Relink Media can point it at the real file later.
//! Relink Media searches a folder (only that folder, or it and every folder inside it) by file
//! name with detector options, or lets the person locate each file by hand.

use crate::app::App;
use crate::library::{self, Detect};
use crate::sysui::Ask as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A media file the session uses but that could not be found.
#[derive(Clone, Debug, Default)]
pub struct Offline {
    /// Where it is expected (relative to the session's library, see [`crate::library`]).
    pub expected: PathBuf,
}

/// One row of the Relink Media window.
#[derive(Clone, Debug)]
pub struct RelinkRow {
    pub file_id: u64,
    pub name: String,
    pub expected: PathBuf,
    pub found: Vec<PathBuf>,
    /// The candidate to relink to (index into `found`).
    pub pick: usize,
    pub note: String,
    /// Relinked: a later search leaves this row (and the file picked for it) alone.
    pub done: bool,
}

/// The Relink Media window's state.
/// A search's answer: the candidates found for each row (by row id), and whether it finished.
pub type SearchFound = (Vec<(u64, Vec<PathBuf>)>, bool);

pub struct RelinkState {
    pub folder: String,
    pub detect: Detect,
    /// Only a candidate at least as long as the audio its clips use counts.
    pub check_length: bool,
    /// List every file the session uses, not only the offline ones.
    pub all_files: bool,
    pub rows: Vec<RelinkRow>,
    /// A search running on a worker: its results, each tagged with the file it is for (the
    /// rows may be rebuilt meanwhile, so results are never matched by position).
    pub searching: Option<std::sync::mpsc::Receiver<SearchFound>>,
    /// The session this window was opened for (`Session::uid`): it closes when another
    /// session is open.
    pub session_uid: u64,
    pub message: String,
    /// How many files were offline when the window opened (to say when all are found).
    pub start_offline: usize,
}

/// Directory entries one search may look at (a whole drive never hangs the window).
const SEARCH_LIMIT: usize = 400_000;

impl App {
    /// The ids of every file a clip of the session uses.
    fn session_file_ids(&self) -> Vec<u64> {
        let mut v: Vec<u64> = self
            .session
            .iter()
            .flat_map(|s| crate::session::clip_file_ids(&s.tracks))
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Seconds of source audio the clips need from file `id`, in every open session (a relink
    /// changes them all; ISSUES #971).
    pub fn needed_secs(&self, id: u64) -> f64 {
        self.session
            .iter()
            .chain(self.extra.parked.iter().map(|p| &p.session))
            .flat_map(|s| s.tracks.iter())
            .flat_map(|t| t.clips.iter())
            .filter(|c| c.file_id == id)
            .map(|c| c.offset + c.len * c.speed.max(0.0))
            .fold(0.0, f64::max)
    }

    /// Make an offline placeholder for a file that is not where it is expected: a moment of
    /// silence with the expected path, so its clips stay in the session and saving keeps the
    /// link. Returns its file id.
    pub fn add_offline(&mut self, expected: PathBuf, rate: u32) -> u64 {
        let name = expected
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Missing media".into());
        // a few samples of silence: a clip reads silence past a file's end anyway, and a crafted
        // session listing thousands of missing files at a high rate asked for gigabytes (REVIEW 224)
        let rate = rate.max(1);
        let data = crate::audio::AudioData::new(rate, 1, 16);
        let id = self.add_file(name, Some(expected.clone()), data, 24, false, "Offline");
        // missing: a write guard never asks the disk about it (it may sit on a share that's gone)
        if let Some(f) = self.file(id) {
            f.keep_identity(None);
        }
        self.offline.insert(id, Offline { expected });
        self.extra.session_brought.insert(id);
        id
    }

    /// Open the Relink Media window (offline files listed; the session's library folder is
    /// where it searches first).
    pub fn open_relink(&mut self, message: &str) {
        let session_dir = self
            .session
            .as_ref()
            .and_then(|s| s.path.as_ref())
            .and_then(|p| p.parent())
            .map(Path::to_path_buf);
        let media: Vec<PathBuf> = self
            .session_file_ids()
            .iter()
            .filter_map(|id| self.file(*id).and_then(|f| f.path.clone()))
            .collect();
        let folder = match &session_dir {
            // never a whole drive: the library root, the session's folder or a media folder
            // (an offline file's first)
            Some(d) => {
                let mut ordered: Vec<PathBuf> = self
                    .session_file_ids()
                    .iter()
                    .filter(|id| self.offline.contains_key(id))
                    .filter_map(|id| self.offline.get(id).map(|o| o.expected.clone()))
                    .collect();
                ordered.extend(media.iter().cloned());
                library::relink_start(d, &ordered).0
            }
            None => media
                .first()
                .and_then(|p| p.parent())
                .map(Path::to_path_buf)
                .unwrap_or_default(),
        };
        // a bare drive or share root to start from: that folder only, not all inside it
        let mut detect = Detect::default();
        if library::is_bare_root(&folder) {
            detect.recursive = false;
        }
        let mut st = RelinkState {
            folder: folder.display().to_string(),
            detect,
            check_length: true,
            all_files: false,
            rows: vec![],
            searching: None,
            message: message.to_string(),
            start_offline: self.session_offline_count(),
            session_uid: self.session.as_ref().map(|s| s.uid).unwrap_or(0),
        };
        st.all_files = self.session_offline_count() == 0;
        self.relink = Some(st);
        self.relink_fill_rows();
    }

    fn relink_fill_rows(&mut self) {
        let Some(st) = self.relink.as_ref() else {
            return;
        };
        let all = st.all_files;
        let rows: Vec<RelinkRow> = self
            .session_file_ids()
            .into_iter()
            .filter(|id| all || self.offline.contains_key(id))
            .filter_map(|id| {
                let f = self.file(id)?;
                let expected = self
                    .offline
                    .get(&id)
                    .map(|o| o.expected.clone())
                    .or_else(|| f.path.clone())
                    .unwrap_or_default();
                Some(RelinkRow {
                    file_id: id,
                    name: expected
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| f.name.clone()),
                    expected,
                    found: vec![],
                    pick: 0,
                    note: String::new(),
                    done: false,
                })
            })
            .collect();
        if let Some(st) = self.relink.as_mut() {
            st.rows = rows;
        }
    }

    /// Start a search in the window's folder with its detector settings (on a worker thread).
    pub fn relink_search(&mut self) {
        let Some(st) = self.relink.as_mut() else {
            return;
        };
        let root = PathBuf::from(st.folder.trim());
        if !root.is_dir() {
            st.message = format!("\"{}\" is not a folder.", root.display());
            return;
        }
        let names: Vec<String> = st.rows.iter().map(|r| r.name.clone()).collect();
        let ids: Vec<u64> = st.rows.iter().map(|r| r.file_id).collect();
        let d = st.detect;
        let (tx, rx) = std::sync::mpsc::channel();
        // a refused thread drops `tx`: the poll sees the search end (REVIEW item 237)
        let _ = std::thread::Builder::new().name("relink-search".into()).spawn(move || {
            let (found, stopped) = library::find_limited(&root, &names, d, SEARCH_LIMIT);
            let _ = tx.send((ids.into_iter().zip(found).collect(), stopped));
        });
        st.searching = Some(rx);
        st.message = "Searching...".into();
    }

    /// Take a finished search's results (call every frame while the window is open).
    pub fn relink_poll(&mut self) {
        let Some(st) = self.relink.as_mut() else {
            return;
        };
        let Some(rx) = st.searching.as_ref() else {
            return;
        };
        let (found, stopped) = match rx.try_recv() {
            Ok(f) => f,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            // the worker stopped without an answer: the search ends (never a spinner forever)
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                st.searching = None;
                st.message = "The search stopped before it finished. Try again.".into();
                return;
            }
        };
        st.searching = None;
        let mut n = 0;
        for row in st.rows.iter_mut() {
            // a row already relinked keeps its file (pressing Relink again never replaces it)
            if row.done {
                continue;
            }
            // each result goes to the file it was searched for, wherever its row is now
            let f = found.iter().find(|(id, _)| *id == row.file_id).map(|(_, f)| f.clone()).unwrap_or_default();
            if !f.is_empty() {
                n += 1;
            }
            row.found = f;
            row.pick = 0;
            row.note.clear();
        }
        let rows = st.rows.iter().filter(|r| !r.done).count();
        st.message = match (n, stopped) {
            (0, false) => format!("None of the {rows} file(s) was found in that folder."),
            (0, true) => format!(
                "The search stopped early after {SEARCH_LIMIT} entries without finding the {rows} file(s). Pick a folder closer to the media."
            ),
            (n, false) => format!("Found {n} of {rows} file(s). Press Relink to link them."),
            (n, true) => format!(
                "Found {n} of {rows} file(s) before the search stopped early ({SEARCH_LIMIT} entries). Press Relink to link them, or pick a folder closer to the rest."
            ),
        };
    }

    /// How many of the open session's files are offline (other sessions' placeholders never
    /// count).
    pub fn session_offline_count(&self) -> usize {
        self.session_file_ids().iter().filter(|id| self.offline.contains_key(id)).count()
    }

    /// Ask for file `id` to be pointed at `path`: its audio is read on a worker through the
    /// import queue (never decoded on the main thread), and `finish_relink` swaps it in when it
    /// arrives, if it is still what was asked for. Only an offline file, or one with no unsaved
    /// changes, can be relinked: an edited file is refused, so no work is ever lost. With
    /// `check_length`, a file shorter than its clips need is refused when it is read.
    pub fn relink_file(&mut self, id: u64, path: &Path, check_length: bool) -> Result<(), String> {
        let f = self.file(id).ok_or("that file is no longer open")?;
        if !self.offline.contains_key(&id) && f.dirty() {
            return Err(format!(
                "{} has unsaved changes: save or close it first, then relink",
                f.name
            ));
        }
        let need = check_length.then(|| self.needed_secs(id));
        // the path is open already as another file (rule P2): the clips use that one, never a
        // second entry for one disk file (saving one would write under the other; REVIEW 112)
        if let Some(other) = self.file_at(path).filter(|o| *o != id) {
            let len = self.file(other).map(|f| f.data.duration()).unwrap_or(0.0);
            if let Some(need) = need
                && len + 0.01 < need
            {
                return Err(format!("{} is {len:.2} s long; its clips need {need:.2} s", path.display()));
            }
            // in every open session: its clips; its undo steps' clips, as the placeholder closes,
            // and an Undo brought back clips naming it, which played silence and could not be
            // relinked (ISSUES.md #353); and the files on their way into it (ISSUES #960, #971)
            let follow = |s: &mut crate::session::Session, hist: &mut [(String, crate::session::HistState)], waiting: &mut [crate::app::Waiting]| {
                let on = |tracks: &mut [crate::session::Track]| {
                    let clips = tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).filter(|c| c.file_id == id);
                    clips.map(|c| c.file_id = other).count() > 0
                };
                if on(&mut s.tracks) {
                    s.touch();
                }
                hist.iter_mut().for_each(|(_, h)| {
                    on(&mut h.tracks);
                });
                waiting.iter_mut().filter(|w| w.file == id).for_each(|w| w.file = other);
            };
            if let Some(s) = self.session.as_mut() {
                follow(s, &mut self.session_hist, &mut self.pending_placements);
            }
            for p in self.extra.parked.iter_mut() {
                follow(&mut p.session, &mut p.hist, &mut p.waiting);
            }
            // and a copied clip of it pastes the open file too (ISSUES #602)
            if let Some(c) = self.clip_clipboard.as_mut().filter(|c| c.file_id == id) {
                c.file_id = other;
            }
            self.offline.remove(&id);
            self.close_file(id);
            self.mix_key.0 = u64::MAX;
            self.refresh_mix(true);
            // (no step of its own: every step already names the open file, and pushing the same
            // content would only rename the step before)
            return Ok(());
        }
        let uid = self.session.as_ref().map(|s| s.uid).unwrap_or(0);
        let version = self.file(id).map(|f| f.version).unwrap_or(0);
        self.extra.relinks.insert(id, (path.to_path_buf(), uid, version));
        self.imports.start_relink(id, path.to_path_buf(), need, self.engine.ctx.clone());
        Ok(())
    }

    /// A relink's audio arrived (from `tick_imports`). It is swapped in only when it is the
    /// path asked for last, for the session still open; the file keeps its id (every clip
    /// follows), its effects rack and its markers. A result for an older request is dropped.
    pub(crate) fn finish_relink(&mut self, event: crate::imports::ImportEvent) {
        let Some((want, uid, version)) = self.extra.relinks.get(&event.id).cloned() else { return };
        if !crate::library::same_path(&want, &event.path) {
            return; // an older request (a newer one is on its way)
        }
        self.extra.relinks.remove(&event.id);
        if self.session.as_ref().map(|s| s.uid) != Some(uid) {
            return; // asked for a session no longer open
        }
        // the file was edited while its audio was read (an Amplify, an Undo): the edit stays
        let edited = self.file(event.id).is_some_and(|f| f.version != version);
        let note = match event.result {
            Ok(_) if edited => "it was edited while its audio was read: not relinked (relink it again to replace the edit)".to_string(),
            // the path became another open file meanwhile: the clips go to that one, never a
            // second open file for one disk file (rule P2, ISSUES #516)
            Ok(_) if self.file_at(&event.path).is_some_and(|o| o != event.id) => match self.relink_file(event.id, &event.path, false) {
                Ok(()) => "Relinked".to_string(),
                Err(e) => e,
            },
            Ok(prepared) => match self.file_mut(event.id) {
                Some(f) => {
                    let data = Arc::new(prepared.data);
                    f.peaks_ptr = Arc::as_ptr(&data) as usize;
                    f.view = (0.0, data.duration().max(0.001));
                    f.enabled_ch = vec![true; data.channels()];
                    f.data = data.clone();
                    f.peaks = prepared.peaks;
                    f.version += 1;
                    f.bits = prepared.bits;
                    f.float = prepared.float;
                    f.cursor = 0.0;
                    f.selection = None;
                    f.history = vec![("Relink".to_string(), data)];
                    f.marker_hist = vec![f.markers.clone()];
                    // the formats with it: the old ones set the wrong depth on Undo (ISSUES.md #615)
                    f.fmt_hist = vec![(f.bits, f.float)];
                    f.hist_pos = 0;
                    f.saved_pos = Some(0);
                    f.partial_read = prepared.partial.is_some();
                    f.path = Some(event.path.clone());
                    f.keep_identity(event.disk_id);
                    f.name = event
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    self.offline.remove(&event.id);
                    if let Some(s) = self.session.as_mut() {
                        s.touch();
                    }
                    self.mix_key.0 = u64::MAX;
                    self.refresh_mix(true);
                    "Relinked".to_string()
                }
                None => "that file is no longer open".to_string(),
            },
            Err(e) => e,
        };
        let relinked = note == "Relinked";
        if let Some(r) = self.relink.as_mut().and_then(|st| st.rows.iter_mut().find(|r| r.file_id == event.id)) {
            r.note = note;
            r.done = relinked;
        }
        self.relink_report();
    }

    /// The window's line and the status bar after relinks finished.
    fn relink_report(&mut self) {
        let left = self.session_offline_count();
        let waiting = self.extra.relinks.len();
        let done = self.relink.as_ref().map(|st| st.rows.iter().filter(|r| r.done).count()).unwrap_or(0);
        if let Some(st) = self.relink.as_mut() {
            st.message = if waiting > 0 {
                format!("Relinking {waiting} file(s)...")
            } else if left == 0 {
                String::new()
            } else {
                format!("Relinked {done} file(s); {left} still offline.")
            };
        }
        if waiting == 0 {
            if left == 0 && done > 0 {
                self.status = "All media found: the session is complete".into();
            } else if done > 0 {
                self.status = format!("Relinked {done} file(s)");
            }
        }
    }

    /// Relink every row that has a candidate picked.
    pub fn relink_apply(&mut self) {
        let Some(st) = self.relink.as_ref() else {
            return;
        };
        let check = st.check_length;
        let todo: Vec<(usize, u64, PathBuf)> = st
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| !r.done)
            .filter_map(|(i, r)| r.found.get(r.pick).map(|p| (i, r.file_id, p.clone())))
            .collect();
        let mut notes: Vec<(usize, String)> = vec![];
        // one disk file for one open file: a second row picking a path another row (or a relink
        // still reading) takes waits for it (ISSUES #516: both rows became open files with one
        // path, and saving one left the other stale)
        let mut taken: Vec<PathBuf> = self.extra.relinks.values().map(|(p, _, _)| p.clone()).collect();
        for (i, id, p) in todo {
            if taken.iter().any(|t| crate::library::same_path(t, &p)) {
                notes.push((i, "another missing file is being linked to this one: Relink again once it is done, and this one's clips use it too".into()));
                continue;
            }
            taken.push(p.clone());
            match self.relink_file(id, &p, check) {
                Ok(()) => notes.push((i, "Relinking...".into())),
                Err(e) => notes.push((i, e)),
            }
        }
        if let Some(st) = self.relink.as_mut() {
            for (i, n) in notes {
                if let Some(r) = st.rows.get_mut(i) {
                    r.note = n;
                }
            }
        }
        self.relink_report();
    }

    /// The Relink Media window.
    pub fn relink_window(&mut self, ctx: &egui::Context) {
        let Some(uid) = self.relink.as_ref().map(|st| st.session_uid) else {
            return;
        };
        // the window belongs to the session it was opened for
        if self.session.as_ref().map(|s| s.uid) != Some(uid) {
            self.relink = None;
            return;
        }
        self.relink_poll();
        let mut open = true;
        let mut search = false;
        let mut apply = false;
        let mut refill = false;
        let mut locate: Option<usize> = None;
        let mut browse = false;
        let offline_n = self.session_offline_count();
        let offline_ids: Vec<u64> = self
            .session_file_ids()
            .into_iter()
            .filter(|id| self.offline.contains_key(id))
            .collect();
        let started = self.relink.as_ref().map(|s| s.start_offline).unwrap_or(0);
        // every file that was missing is linked again: say so plainly
        let all_found = started > 0 && offline_n == 0;
        let mut shut = false;
        crate::cw::tool_window(ctx, "Relink Media", "relink_media", &mut open, egui::vec2(680.0, 520.0), |ui| {
                let Some(st) = self.relink.as_mut() else {
                    return;
                };
                if all_found {
                    use craft_ui::contract::Show as _;
                    let msg = if started == 1 {
                        "The missing file is found and linked. The session is complete: you can close this window.".to_string()
                    } else {
                        format!("All {started} missing files are found and linked. The session is complete: you can close this window.")
                    };
                    let out = craft_ui::notices::Notice::new(craft_theme::variant::Tone::Good, msg)
                        .action(craft_ui::notices::NoticeAction::new("Done"))
                        .show(ui);
                    if out.action.is_some() {
                        shut = true;
                    }
                    ui.add_space(4.0);
                } else if !st.message.is_empty() {
                    crate::cw::label(ui, &st.message);
                }
                let offline_text = if offline_n == 0 {
                    "No file is offline.".to_string()
                } else {
                    format!("{offline_n} file(s) still offline.")
                };
                crate::cw::text_as(ui, format!(
                        "{offline_text} A session finds its media relative to its own folder, so moving the whole library folder (the one holding the session and all its media) keeps every link."
                    ), crate::cw::Look::new().caption().muted());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    crate::cw::label(ui, "Search in:");
                    let w = (ui.available_width() - 90.0).max(120.0);
                    crate::cw::text_field(ui, &mut st.folder, "Folder to search", w);
                    if crate::cw::button(ui, "Browse...").clicked() {
                        browse = true;
                    }
                });
                ui.horizontal(|ui| {
                    crate::cw::radio_value(ui, &mut st.detect.recursive, false, "This folder only");
                    crate::cw::radio_value(ui, &mut st.detect.recursive, true, "This folder and every folder inside it");
                });
                ui.horizontal_wrapped(|ui| {
                    crate::cw::checkbox(ui, &mut st.detect.ignore_case, "Ignore upper/lower case");
                    crate::cw::checkbox(ui, &mut st.detect.any_extension, "Same name with any audio extension");
                    crate::cw::checkbox(ui, &mut st.check_length, "Must be long enough for its clips");
                    // the rows stay as they are while a search runs
                    let searching = st.searching.is_some();
                    ui.add_enabled_ui(!searching, |ui| {
                        if crate::cw::checkbox(ui, &mut st.all_files, "List all session files")
                            .changed()
                        {
                            refill = true;
                        }
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        egui::Grid::new("relink_rows")
                            .num_columns(4)
                            .striped(true)
                            .spacing([10.0, 4.0])
                            .show(ui, |ui| {
                                crate::cw::text_as(ui, "File", crate::cw::Look::new().caption().muted());
                                crate::cw::text_as(ui, "Expected at", crate::cw::Look::new().caption().muted());
                                crate::cw::text_as(ui, "Found", crate::cw::Look::new().caption().muted());
                                crate::cw::label(ui, "");
                                ui.end_row();
                                for (i, r) in st.rows.iter_mut().enumerate() {
                                    crate::cw::label(ui, &r.name);
                                    let folder = r.expected.parent().map(|p| p.display().to_string()).unwrap_or_default();
                                    crate::cw::text_as(ui, folder, crate::cw::Look::new().caption().muted())
                                        .on_hover_text(r.expected.display().to_string());
                                    let linked = !offline_ids.contains(&r.file_id) && (r.note == "Relinked" || all_found);
                                    if linked {
                                        use craft_ui::contract::Show as _;
                                        craft_ui::display::Text::new("Linked")
                                            .tone(craft_theme::variant::Tone::Good)
                                            .show(ui);
                                    } else if r.found.is_empty() {
                                        crate::cw::text_as(ui, if r.note.is_empty() {
                                                "-"
                                            } else {
                                                r.note.as_str()
                                            }, crate::cw::Look::new().caption().muted());
                                    } else {
                                        ui.vertical(|ui| {
                                            let shown = r
                                                .found
                                                .get(r.pick)
                                                .map(|p| p.display().to_string())
                                                .unwrap_or_default();
                                            crate::cmenu::combo(ui, 260.0, (shown).to_string(), |ui| {
                                                    for (k, p) in r.found.iter().enumerate() {
                                                        crate::cmenu::value(ui, &mut r.pick, k, &(p.display().to_string()));
                                                    }
                                                 });
                                            if !r.note.is_empty() {
                                                crate::cw::text_as(ui, &r.note, crate::cw::Look::new().caption().muted());
                                            }
                                        });
                                    }
                                    if crate::cw::button(ui, "Locate...").clicked() {
                                        locate = Some(i);
                                    }
                                    ui.end_row();
                                }
                            });
                        if st.rows.is_empty() {
                            crate::cw::text_as(ui, "No media to relink.", crate::cw::Look::new().caption().muted());
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if all_found {
                        if crate::cw::button(ui, "Done").clicked() {
                            shut = true;
                        }
                        return;
                    }
                    let busy = st.searching.is_some();
                    if crate::cw::button_if(ui, !busy && !st.rows.is_empty(), "Search")
                        .clicked()
                    {
                        search = true;
                    }
                    if busy {
                        ui.spinner();
                    }
                    let any = st.rows.iter().any(|r| !r.found.is_empty());
                    if crate::cw::button_if(ui, any && !busy, "Relink")
                        .clicked()
                    {
                        apply = true;
                    }
                });
            });
        if shut { open = false; }
        if browse {
            let start = self.relink.as_ref().map(|s| s.folder.clone()).unwrap_or_default();
            let mut dlg = rfd::FileDialog::new();
            if Path::new(&start).is_dir() {
                dlg = dlg.set_directory(&start);
            }
            // through sysui: answered "cancel" in tests (ISSUES.md #335)
            if let Some(d) = dlg.ask_folder()
                && let Some(st) = self.relink.as_mut() {
                    st.folder = d.display().to_string();
                }
        }
        if refill {
            self.relink_fill_rows();
        }
        if search {
            self.relink_search();
        }
        if apply {
            self.relink_apply();
        }
        if let Some(i) = locate {
            let row = self.relink.as_ref().and_then(|s| s.rows.get(i).cloned());
            if let Some(row) = row {
                let mut dlg = rfd::FileDialog::new()
                    .set_title(format!("Locate {}", row.name))
                    .add_filter("Audio", library::AUDIO_EXTS);
                // a folder on another computer named by the session is never touched just to
                // start the dialog there: Windows connected to it, sending the credentials
                // (REVIEW item 35; ISSUES #515)
                let session_dir = self.session.as_ref().and_then(|s| s.path.as_ref()).and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_default();
                if let Some(d) = row.expected.parent().filter(|d| !library::foreign_share(&session_dir, d) && d.is_dir()) {
                    dlg = dlg.set_directory(d);
                }
                if let Some(p) = dlg.ask_file() {
                    let check = self.relink.as_ref().map(|s| s.check_length).unwrap_or(true);
                    let note = match self.relink_file(row.file_id, &p, check) {
                        Ok(()) => "Relinking...".to_string(),
                        Err(e) => e,
                    };
                    if let Some(r) = self.relink.as_mut().and_then(|s| s.rows.get_mut(i)) {
                        r.note = note;
                    }
                }
            }
        }
        if self
            .relink
            .as_ref()
            .is_some_and(|s| s.searching.is_some())
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        if !open {
            self.relink = None;
        }
    }
}
