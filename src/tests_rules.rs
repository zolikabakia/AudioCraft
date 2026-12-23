//! The rules for paths and Open Recent (docs/PATHS-AND-RECENT.md), one test per case found so
//! far, with temporary files. A change to `library::same_path`, `library::same_file`,
//! `library::unopened_from` or Open Recent starts with its rule and these tests.

use crate::library::{FileId, Unopened, same_file, same_file_with, same_path, unopened_from};
use crate::app::Dialog;
use std::path::{Path, PathBuf};

/// A fresh temporary folder for one test.
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ac-rules-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn no_canon(_: &Path) -> std::io::Result<PathBuf> {
    Err(std::io::Error::other("canonicalize fails here (a RAM disk, a subst drive)"))
}

// ------------------------------------------------------------------- P1: lists, text only

#[test]
fn p1_case_and_slashes_are_one_entry() {
    if cfg!(windows) {
        assert!(same_path(Path::new(r"F:\Music\Song.sesx"), Path::new("f:/music/song.sesx")));
    }
    // letter case is folded on Windows and macOS, kept on Linux (case-sensitive folders)
    let folded = same_path(Path::new("/Music/Song.sesx"), Path::new("/music/song.sesx"));
    assert_eq!(folded, cfg!(any(windows, target_os = "macos")));
    assert!(!same_path(Path::new("a/b.sesx"), Path::new("a/c.sesx")));
}

#[test]
fn p1_dots_and_verbatim_prefixes_are_read_through() {
    assert!(same_path(Path::new("a/b/../rain.wav"), Path::new("a/rain.wav")));
    assert!(same_path(Path::new("a/./rain.wav"), Path::new("a/rain.wav")));
    if cfg!(windows) {
        assert!(same_path(Path::new(r"\\?\C:\x\Song.wav"), Path::new(r"C:\x\Song.wav")));
        assert!(same_path(Path::new(r"\\?\UNC\srv\share\f.wav"), Path::new(r"\\srv\share\f.wav")));
        assert!(same_path(Path::new(r"C:\..\x.wav"), Path::new(r"C:\x.wav")), "never past the root");
    }
}

#[test]
fn p1_never_touches_the_disk() {
    // an offline share answers at once: nothing here exists
    let a = Path::new(r"\\offline-server-that-is-not-there\share\Mix.sesx");
    // text only: a name lookup of the share would take tens of seconds; the bound is generous
    // so a busy machine never fails it (REVIEW item 170)
    let t = std::time::Instant::now();
    assert!(same_path(a, a));
    assert!(t.elapsed() < std::time::Duration::from_secs(5));
}

// ------------------------------------------------------------------- P2: identity

#[test]
fn p2_spelled_the_same_is_the_same_without_the_disk() {
    let panic_canon = |_: &Path| -> std::io::Result<PathBuf> { panic!("no disk for one spelling") };
    let panic_details = |_: &Path| -> Option<FileId> { panic!("no disk for one spelling") };
    let p = Path::new("x/kick.wav");
    assert!(same_file_with(p, p, &panic_canon, &panic_details));
}

#[test]
fn p2_different_text_is_different_without_the_disk() {
    let panic_canon = |_: &Path| -> std::io::Result<PathBuf> { panic!("no disk for different names") };
    let panic_details = |_: &Path| -> Option<FileId> { panic!("no disk for different names") };
    assert!(!same_file_with(Path::new("x/kick.wav"), Path::new("x/snare.wav"), &panic_canon, &panic_details));
}

#[test]
fn p2_case_only_difference_asks_the_disk() {
    // a case-insensitive volume (this one on Windows): the same file
    let d = temp("case");
    let kick = d.join("kick.wav");
    std::fs::write(&kick, b"x").unwrap();
    if cfg!(windows) {
        assert!(same_file(&kick, &d.join("KICK.WAV")));
    }
    // a case-sensitive folder: "kick.WAV" and "kick.wav" are two files, the disk says so
    let canon = |p: &Path| Ok(p.to_path_buf());
    let details = |_: &Path| -> Option<FileId> { Some((1, 1)) };
    assert!(!same_file_with(Path::new("x/kick.WAV"), Path::new("x/kick.wav"), &canon, &details));
    // and when only one of them is there
    let one = |p: &Path| -> Option<FileId> { p.to_string_lossy().ends_with("WAV").then_some((1, 1)) };
    assert!(!same_file_with(Path::new("x/kick.WAV"), Path::new("x/kick.wav"), &no_canon, &one));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p2_dot_dot_resolves_on_disk() {
    let d = temp("dotdot");
    std::fs::create_dir_all(d.join("a").join("b")).unwrap();
    let rain = d.join("a").join("rain.wav");
    std::fs::write(&rain, b"x").unwrap();
    assert!(same_file(&d.join("a").join("b").join("..").join("rain.wav"), &rain));
    // through a junction, ".." is wherever the junction leads: the canonical paths differ
    let canon = |p: &Path| -> std::io::Result<PathBuf> {
        Ok(if p.to_string_lossy().contains("junction") { PathBuf::from("/elsewhere/rain.wav") } else { p.to_path_buf() })
    };
    let details = |_: &Path| -> Option<FileId> { Some((1, 1)) };
    assert!(!same_file_with(Path::new("a/junction/../rain.wav"), Path::new("a/rain.wav"), &canon, &details));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p2_canonicalize_failing_falls_back_to_the_files_identity() {
    // the file's own copy on a RAM disk: one file identity, the same file (no "Song (2).wav")
    let same = |_: &Path| -> Option<FileId> { Some((7, 42)) };
    // case folds only where the file system does (Windows, macOS); on Linux the two names are
    // two files and the text decides (REVIEW item 4)
    if cfg!(any(windows, target_os = "macos")) {
        assert!(same_file_with(Path::new("r:/Song.WAV"), Path::new("r:/Song.wav"), &no_canon, &same));
    }
    // two files with their own identities (copies made with `cp -p` match on size and times:
    // those never decide)
    let differ = |p: &Path| -> Option<FileId> { Some((7, p.to_string_lossy().len() as u128)) };
    assert!(!same_file_with(Path::new("r:/a/../Song.wav"), Path::new("r:/Song.wav"), &no_canon, &differ));
}

#[test]
fn p2_cannot_tell_is_different() {
    // nothing can be looked up: never "same" on the text alone (it decides what is overwritten)
    let none = |_: &Path| -> Option<FileId> { None };
    assert!(!same_file_with(Path::new("r:/Song.WAV"), Path::new("r:/Song.wav"), &no_canon, &none));
    // only one of them answers
    let one = |p: &Path| -> Option<FileId> { p.to_string_lossy().ends_with("WAV").then_some((1, 1)) };
    assert!(!same_file_with(Path::new("r:/Song.WAV"), Path::new("r:/Song.wav"), &no_canon, &one));
}

#[test]
fn p2_copies_with_the_same_size_and_times_are_two_files() {
    // a copy keeping the original's times (cp -p): the real identities differ
    let d = temp("copy");
    let a = d.join("a").join("take.wav");
    std::fs::create_dir_all(a.parent().unwrap()).unwrap();
    std::fs::write(&a, b"same bytes").unwrap();
    let b = d.join("b").join("take.wav");
    std::fs::create_dir_all(b.parent().unwrap()).unwrap();
    std::fs::copy(&a, &b).unwrap();
    // `x/..` is walked on the disk outside Windows: the folder exists (REVIEW item 4)
    std::fs::create_dir_all(d.join("a").join("x")).unwrap();
    let ia = crate::library::file_id(&a);
    let ib = crate::library::file_id(&b);
    if cfg!(any(windows, unix)) {
        assert!(ia.is_some() && ib.is_some(), "file identities are available here");
        assert_ne!(ia, ib, "two files, whatever their size and times");
        assert_eq!(crate::library::file_id(&d.join("a").join("x").join("..").join("take.wav")), ia);
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p2_finds_the_open_file_by_identity() {
    // App::file_at uses P2: a second spelling of one file is that file
    let d = temp("fileat");
    let p = d.join("take.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_any(&p, &data, 16, false, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.add_file("take.wav".into(), Some(p.clone()), data, 16, false, "test");
    let id = h.app.files.last().unwrap().id;
    std::fs::create_dir_all(d.join("x")).unwrap();
    assert_eq!(h.app.file_at(&d.join("x").join("..").join("take.wav")), Some(id));
    if cfg!(windows) {
        assert_eq!(h.app.file_at(&d.join("TAKE.WAV")), Some(id));
    }
    assert_eq!(h.app.file_at(&d.join("other.wav")), None);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p2_write_guards_find_another_spelling_by_the_kept_identity() {
    // a hard link is a spelling only the disk can match (P2 itself calls it different)
    let d = temp("writeguard");
    let p = d.join("take.wav");
    let other = d.join("same-file.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_any(&p, &data, 16, false, false).unwrap();
    std::fs::hard_link(&p, &other).unwrap();
    assert!(!same_file(&p, &other), "P2 alone: different");
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("take.wav".into(), Some(p.clone()), data, 16, false, "test");
    assert_eq!(h.app.open_file_at_write(&other), Some(id), "the write guard finds it");
    assert_eq!(h.app.open_file_at_write(&d.join("new.wav")), None, "a new file is no open file");
    // the open files' identities are kept: one lookup per write, for the target only
    let calls = std::cell::Cell::new(0);
    let id_of = |q: &Path| -> Option<FileId> {
        calls.set(calls.get() + 1);
        crate::library::file_id(q)
    };
    assert_eq!(h.app.open_file_at_write_with(&other, None, &id_of), Some(id));
    assert_eq!(calls.get(), 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p2_write_guards_never_ask_other_volumes_or_the_interface_at_open() {
    // opening asks the disk nothing (REVIEW item 283): no identity is kept yet
    let data = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let mut h = crate::tests_app::Harness::new(false, false);
    let (pa, pb, pc) = (PathBuf::from("V1/a.wav"), PathBuf::from("V2/b.wav"), PathBuf::from("V2/c.wav"));
    let a = h.app.add_file("a.wav".into(), Some(pa.clone()), data.clone(), 16, false, "test");
    let b = h.app.add_file("b.wav".into(), Some(pb.clone()), data.clone(), 16, false, "test");
    let c = h.app.add_file("c.wav".into(), Some(pc.clone()), data, 16, false, "test");
    assert_eq!(h.app.file(a).unwrap().kept_identity(), None, "nothing looked up on open");
    h.app.file(a).unwrap().keep_identity(Some((1, 10)));
    h.app.file(b).unwrap().keep_identity(Some((2, 20)));
    h.app.file(c).unwrap().keep_identity(None);
    // a write on volume 1: the target and a (same volume) are asked; b (volume 2, maybe a
    // share that went offline) and c (not found before) never are
    let asked = std::cell::RefCell::new(Vec::<PathBuf>::new());
    let id_of = |q: &Path| -> Option<FileId> {
        asked.borrow_mut().push(q.to_path_buf());
        if q == pa { Some((1, 10)) } else { Some((1, 99)) }
    };
    assert_eq!(h.app.open_file_at_write_with(Path::new("V1/new.wav"), None, &id_of), None);
    let asked = asked.into_inner();
    assert!(asked.contains(&pa), "{asked:?}");
    assert!(!asked.contains(&pb) && !asked.contains(&pc), "{asked:?}");
}

#[test]
fn p2_write_guards_ask_again_after_a_failed_lookup_at_import() {
    // REVIEW item 299: the import's worker could not look a.wav up (a slow share): that is not
    // kept, so a later write to another spelling of it still asks it, and finds it
    let data = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    let mut h = crate::tests_app::Harness::new(false, false);
    let pa = PathBuf::from("V1/a.wav");
    let a = h.app.add_file("a.wav".into(), Some(pa.clone()), data, 16, false, "test");
    h.app.file(a).unwrap().keep_import_identity(None);
    assert_eq!(h.app.file(a).unwrap().kept_identity(), None, "a failed import lookup is not kept");
    let id_of = |q: &Path| -> Option<FileId> { if q == pa || q == Path::new("Z:/a.wav") { Some((1, 10)) } else { None } };
    assert_eq!(h.app.open_file_at_write_with(Path::new("Z:/a.wav"), None, &id_of), Some(a));
}

#[test]
fn p2_write_guards_find_a_file_another_program_replaced() {
    // REVIEW item 289: a.wav replaced by a rename (a new file id) after it was opened; a write
    // to it under another spelling is still refused
    let d = temp("replaced");
    let p = d.join("a.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.1, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_any(&p, &data, 16, false, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let id = h.app.add_file("a.wav".into(), Some(p.clone()), data.clone(), 16, false, "test");
    h.app.file(id).unwrap().refresh_disk_identity();
    // an identity must be kept, or the check below proves nothing (ISSUES #470)
    let kept = Some(h.app.file(id).unwrap().kept_identity().flatten().expect("the opened file's identity is kept"));
    let tmp = d.join("a-new.wav");
    crate::audio::save_any(&tmp, &data, 16, false, false).unwrap();
    std::fs::rename(&tmp, &p).unwrap();
    assert_ne!(crate::library::file_id(&p), kept, "the rename gave it a new identity");
    let other = d.join("a-link.wav");
    std::fs::hard_link(&p, &other).unwrap();
    assert_eq!(h.app.open_file_at_write(&other), Some(id));
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------------- R2: what leaves Open Recent

use std::io::ErrorKind;

/// The error a load got, as the loaders hand it over.
fn err(k: ErrorKind) -> std::io::Error {
    std::io::Error::from(k)
}

#[test]
fn r2_only_a_file_read_and_no_session_leaves_by_itself() {
    assert_eq!(unopened_from(None), Unopened::NotSession, "read, did not parse");
    assert_eq!(unopened_from(Some(&err(ErrorKind::InvalidData))), Unopened::NotSession, "not valid text");
    assert!(Unopened::NotSession.leaves_recent());
}

#[test]
fn r2_every_other_failure_keeps_the_entry() {
    // not found (deleted, or an unplugged drive: no guessing which), a folder in its place,
    // locked, access denied, network errors
    for k in [
        ErrorKind::NotFound,
        ErrorKind::IsADirectory,
        ErrorKind::PermissionDenied,
        ErrorKind::TimedOut,
        ErrorKind::Other,
    ] {
        let u = unopened_from(Some(&err(k)));
        assert_eq!(u, Unopened::NotOpened, "{k:?}");
        assert!(!u.leaves_recent());
    }
    if cfg!(windows) {
        for code in [2, 3, 5, 21, 53, 67, 1231] {
            let e = std::io::Error::from_raw_os_error(code);
            assert_eq!(unopened_from(Some(&e)), Unopened::NotOpened, "Windows error {code}");
        }
    }
}

/// A failed open from Open Recent: the entry stays, and its message offers Remove from List.
fn open_failing_entry(h: &mut crate::tests_app::Harness, p: &Path) {
    let shot = h.app.screenshot.take();
    h.app.recent = vec![p.to_path_buf()];
    h.app.open_recent(p.to_path_buf());
    h.app.screenshot = shot;
}

#[test]
fn r2_a_deleted_session_stays_until_removed_from_its_message() {
    let d = temp("deleted");
    let p = d.join("Gone").join("Mix.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    open_failing_entry(&mut h, &p);
    assert_eq!(h.app.recent, vec![p.clone()], "kept: no guess whether it is gone for good");
    let dlg = h.app.dialog.take().expect("a message");
    assert!(matches!(&dlg, Dialog::RecentUnopened { path, .. } if *path == p), "with Remove from List");
    // Remove from List
    let shot = h.app.screenshot.take();
    h.app.dialog_commit(&dlg);
    h.app.screenshot = shot;
    assert!(h.app.recent.is_empty(), "taken out with one click");
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(windows)]
#[test]
fn r2_a_locked_file_keeps_the_entry_when_opened() {
    use std::os::windows::fs::OpenOptionsExt as _;
    let d = temp("locked");
    let p = d.join("Mix.sesx");
    std::fs::write(&p, b"<sesx/>").unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let hold = std::fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap();
    open_failing_entry(&mut h, &p);
    drop(hold);
    assert_eq!(h.app.recent, vec![p.clone()], "the entry stays");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_a_file_that_is_no_session_leaves_by_itself() {
    let d = temp("notsession");
    let p = d.join("Mix.acsession");
    std::fs::write(&p, b"this is no session").unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    open_failing_entry(&mut h, &p);
    assert!(h.app.recent.is_empty(), "read, and no session: it goes");
    assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "Could not open session"));
    let _ = std::fs::remove_dir_all(&d);
}

/// Waits (at most `WAIT_DEADLINE`) for Clear Missing's answer.
fn wait_clear_missing(h: &mut crate::tests_app::Harness) {
    let start = std::time::Instant::now();
    while start.elapsed() < crate::tests_app::WAIT_DEADLINE {
        if h.app.poll_clear_missing() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("Clear Missing never answered");
}

#[test]
fn r2_clear_missing_lists_only_files_gone_from_their_folders() {
    use crate::library::confirmed_missing;
    let d = temp("confirmed");
    // an empty folder may be a mount point left behind by an unmounted drive (/mnt/usb)
    assert!(!confirmed_missing(&d.join("Gone.sesx")), "an empty folder keeps its entries");
    let here = d.join("Here.sesx");
    std::fs::write(&here, b"<sesx/>").unwrap();
    assert!(confirmed_missing(&d.join("Gone.sesx")), "its folder answered with something in it, the file isn't");
    assert!(!confirmed_missing(&here));
    // a drive or volume not there now: its folder doesn't answer, the entry stays
    assert!(!confirmed_missing(&d.join("Unplugged").join("Proj").join("Mix.sesx")));
    if cfg!(windows) {
        assert!(!confirmed_missing(Path::new(r"Q:\Proj\Mix.sesx")) || Path::new(r"Q:\Proj").is_dir());
    }
    // an offline share: a stand-in that never answers, so the test never reaches the network
    // (a real name lookup took tens of seconds and could send credentials; REVIEW item 174)
    let asked = std::cell::Cell::new(0);
    let silent = crate::library::Disk {
        exists: &|_| {
            asked.set(asked.get() + 1);
            None
        },
        is_dir: &|_| false,
        has_entries: &|_| false,
    };
    let share = if cfg!(windows) { r"\\offline-server-x9\share\Mix.sesx" } else { "/net/offline-server-x9/share/Mix.sesx" };
    assert!(!crate::library::confirmed_missing_with(Path::new(share), &silent), "an offline share keeps its entry");
    assert_eq!(asked.get(), 1, "only its folder is asked, through the stand-in");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_clear_missing_asks_before_taking_anything_out() {
    let d = temp("clearmissing");
    let here = d.join("Here.sesx");
    std::fs::write(&here, b"<sesx/>").unwrap();
    let gone = d.join("Gone.sesx");
    let unplugged = d.join("Unplugged").join("Mix.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![here.clone(), gone.clone(), unplugged.clone()];
    h.app.clear_missing_recent();
    wait_clear_missing(&mut h);
    assert_eq!(h.app.recent.len(), 3, "nothing taken out before the person confirms");
    let dlg = h.app.dialog.take().expect("the list to confirm");
    match &dlg {
        Dialog::ClearMissing { paths, .. } => assert_eq!(paths, &vec![gone.clone()], "only the confirmed one is listed"),
        _ => panic!("the Clear Missing list"),
    }
    // Remove N: each is looked at again, then only it goes
    h.app.dialog_commit(&dlg);
    wait_clear_missing(&mut h);
    h.app.screenshot = shot;
    assert_eq!(h.app.recent, vec![here.clone(), unplugged.clone()], "the unplugged one stays");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_clear_missing_takes_nothing_out_when_the_list_changed() {
    let d = temp("clearchanged");
    std::fs::write(d.join("Here.sesx"), b"<sesx/>").unwrap();
    let gone = d.join("Gone.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![gone.clone()];
    h.app.clear_missing_recent();
    wait_clear_missing(&mut h);
    let dlg = h.app.dialog.take().expect("the list to confirm");
    h.app.add_recent(&d.join("New.sesx"));
    h.app.dialog_commit(&dlg);
    h.app.screenshot = shot;
    assert!(h.app.recent.contains(&gone), "the list changed meanwhile: nothing taken out");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_one_clear_missing_worker_at_a_time() {
    use std::sync::atomic::Ordering;
    let d = temp("oneworker");
    std::fs::write(d.join("Here.sesx"), b"<sesx/>").unwrap();
    let gone = d.join("Gone.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![gone.clone()];
    // a worker still stuck on a network share
    h.app.extra.clear_missing_busy.store(true, Ordering::SeqCst);
    h.app.clear_missing_recent();
    assert!(h.app.extra.clear_missing.is_none(), "no second blocked thread");
    assert!(h.app.status.contains("Still waiting"), "{}", h.app.status);
    // once it is done, a click starts one
    h.app.extra.clear_missing_busy.store(false, Ordering::SeqCst);
    h.app.clear_missing_recent();
    wait_clear_missing(&mut h);
    h.app.screenshot = shot;
    assert!(matches!(&h.app.dialog, Some(Dialog::ClearMissing { .. })));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_a_session_restored_before_confirming_stays() {
    let d = temp("restored");
    std::fs::write(d.join("Other.sesx"), b"<sesx/>").unwrap();
    let back = d.join("Back.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![back.clone()];
    h.app.clear_missing_recent();
    wait_clear_missing(&mut h);
    let dlg = h.app.dialog.take().expect("the list to confirm");
    // restored while the question was up
    std::fs::write(&back, b"<sesx/>").unwrap();
    h.app.dialog_commit(&dlg);
    wait_clear_missing(&mut h);
    h.app.screenshot = shot;
    assert_eq!(h.app.recent, vec![back.clone()], "looked at again when confirmed: it stays");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_a_real_change_meanwhile_is_reported_never_dropped() {
    let d = temp("changes");
    std::fs::write(d.join("Here.sesx"), b"<sesx/>").unwrap();
    let gone = d.join("Gone.sesx");
    let other = d.join("Other.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![gone.clone(), other.clone()];
    h.app.clear_missing_recent();
    // Remove from List (or Clear Recent, or an automatic removal) meanwhile
    h.app.remove_recent(&other);
    wait_clear_missing(&mut h);
    h.app.screenshot = shot;
    assert!(h.app.dialog.is_none(), "no question about an older list");
    assert!(h.app.status.contains("changed meanwhile"), "said, never dropped silently: {}", h.app.status);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_saving_the_session_at_the_top_changes_nothing() {
    let d = temp("topsave");
    std::fs::write(d.join("Here.sesx"), b"<sesx/>").unwrap();
    let top = d.join("Here.sesx");
    let gone = d.join("Gone.sesx");
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.recent = vec![top.clone(), gone.clone()];
    h.app.clear_missing_recent();
    // a save (or open) of the session already at the top, while the check runs
    let v = h.app.extra.recent_gen;
    h.app.add_recent(&top);
    assert_eq!(h.app.extra.recent_gen, v, "the list did not change");
    wait_clear_missing(&mut h);
    let dlg = h.app.dialog.take().expect("the list to confirm, not 'changed meanwhile'");
    // and again while the question is up: Remove still works
    h.app.add_recent(&top);
    h.app.dialog_commit(&dlg);
    wait_clear_missing(&mut h);
    h.app.screenshot = shot;
    assert_eq!(h.app.recent, vec![top.clone()], "{}", h.app.status);
    // a different session to the top is a change
    let v = h.app.extra.recent_gen;
    let shot = h.app.screenshot.take();
    h.app.add_recent(&d.join("New.sesx"));
    h.app.screenshot = shot;
    assert_eq!(h.app.extra.recent_gen, v + 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r2_a_finished_check_is_never_left_busy() {
    use std::sync::atomic::Ordering;
    let d = temp("busy");
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.recent = vec![d.join("Gone.sesx")];
    h.app.clear_missing_recent();
    wait_clear_missing(&mut h);
    assert!(!h.app.extra.clear_missing_busy.load(Ordering::SeqCst));
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------------- R3: opening an entry

#[test]
fn r3_a_deleted_xml_entry_is_never_imported_as_audio() {
    let d = temp("xmlgone");
    let p = d.join("Mix.xml");
    let mut h = crate::tests_app::Harness::new(false, false);
    let files = h.app.files.len();
    open_failing_entry(&mut h, &p);
    assert!(matches!(&h.app.dialog, Some(Dialog::RecentUnopened { .. })), "the session loader says so");
    assert_eq!(h.app.files.len(), files, "nothing was imported as audio");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn r3_the_open_session_check_compares_text() {
    // "is it the open session already?" never looks at the disk (an offline share would
    // freeze the window): the same path in other letter case or slashes is the open one
    let mut h = crate::tests_app::Harness::new(true, true);
    let p = if cfg!(windows) {
        PathBuf::from(r"\\offline-server-x9\share\Mix.sesx")
    } else {
        PathBuf::from("/offline-server-x9/share/Mix.sesx")
    };
    h.app.session.as_mut().unwrap().path = Some(p.clone());
    let other = if cfg!(windows) {
        PathBuf::from("//OFFLINE-SERVER-X9/share/mix.sesx")
    } else {
        p.clone()
    };
    let t = std::time::Instant::now();
    h.app.open_paths_asking(vec![other]);
    // generous: a lookup over the network takes tens of seconds (REVIEW item 170)
    assert!(t.elapsed() < std::time::Duration::from_secs(10), "answered without the network");
    assert!(h.app.status.contains("already open"), "{}", h.app.status);
}

// ------------------------------------------------------------------- media paths in a .sesx

#[test]
fn p3_a_copied_project_plays_its_own_media() {
    use crate::library::{bare_name_is_stand_in, resolve};
    // C:/proj copied to C:/proj-copy: its bare "kick.wav" is the copy's own
    let d = temp("copied");
    let copy = d.join("proj-copy");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("kick.wav"), b"the copy's").unwrap();
    let original = d.join("proj").join("kick.wav");
    std::fs::create_dir_all(original.parent().unwrap()).unwrap();
    std::fs::write(&original, b"the original's").unwrap();
    assert!(!bare_name_is_stand_in(&copy, Some("kick.wav"), Some(&original)));
    let (found, ok) = resolve(&copy, Some("kick.wav"), Some(&original));
    assert!(ok);
    assert!(same_file(&found, &copy.join("kick.wav")), "the copy's own: {}", found.display());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p3_a_bare_name_is_a_stand_in_only_where_no_relative_path_reaches() {
    use crate::library::bare_name_is_stand_in;
    if cfg!(windows) {
        // another drive: an older save's stand-in, the absolute path comes first
        assert!(bare_name_is_stand_in(Path::new(r"C:\proj"), Some("kick.wav"), Some(Path::new(r"D:\samples\kick.wav"))));
        assert!(!bare_name_is_stand_in(Path::new(r"C:\proj"), Some("kick.wav"), Some(Path::new(r"C:\other\kick.wav"))));
    }
    // a real relative path is never one
    assert!(!bare_name_is_stand_in(Path::new("/a/proj"), Some("../samples/kick.wav"), Some(Path::new("/z/kick.wav"))));
    assert!(!bare_name_is_stand_in(Path::new("/a/proj"), Some(""), Some(Path::new("/z/kick.wav"))));
}

#[cfg(windows)]
#[test]
fn a_verbatim_prefix_still_has_a_relative_path() {
    use crate::library::relative;
    assert_eq!(relative(Path::new(r"\\?\C:\proj"), Path::new(r"C:\proj\a\kick.wav")).as_deref(), Some("a/kick.wav"));
    assert_eq!(relative(Path::new(r"C:\proj"), Path::new(r"D:\samples\kick.wav")), None, "another drive: none");
}

// ------------------------------------------------------------------- what a save may write over

#[test]
fn a_repaired_session_name_never_writes_over_another_session() {
    let d = temp("repair");
    let other = d.join("Song.sesx");
    std::fs::write(&other, b"another session").unwrap();
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.session.as_mut().unwrap().path = Some(d.join("Song.sesx.sesx"));
    h.app.save_session(false);
    assert_eq!(std::fs::read(&other).unwrap(), b"another session", "the other session is untouched");
    assert!(d.join("Song (2).sesx").exists(), "saved under a free name");
    assert!(h.app.status.contains("Song (2).sesx"), "and said so: {}", h.app.status);
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------------- P3 and Relink, more cases

#[test]
fn p3_new_saves_write_media_beside_the_session_as_dot_slash() {
    let d = temp("dotslash");
    let sess = d.join("Song.sesx");
    let rain = d.join("rain.wav");
    let s = crate::session::Session::new("Song", 48000, 1);
    crate::sesx::export(&s, &[rain.to_string_lossy().to_string()], &sess).unwrap();
    let text = std::fs::read_to_string(&sess).unwrap();
    assert!(text.contains("relativePath=\"./rain.wav\""), "{text}");
    // never taken for a stand-in, even when the copy sits on another drive than the original
    let other = if cfg!(windows) { Path::new(r"D:\orig\rain.wav") } else { Path::new("/orig/rain.wav") };
    assert!(!crate::library::bare_name_is_stand_in(&d, Some("./rain.wav"), Some(other)));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p3_native_sessions_write_media_beside_the_session_as_dot_slash() {
    // REVIEW item 95: the .acsession writer follows P3 too
    let d = temp("dotslash-native");
    let rain = d.join("rain.wav");
    let s = crate::session::Session::new("Song", 48000, 1);
    let v = crate::app::session_json(&s, &s.tracks, &[rain.to_string_lossy().to_string()], &d);
    assert_eq!(v["relative_files"][0].as_str(), Some("./rain.wav"), "{}", v["relative_files"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn relink_never_starts_at_a_bare_root() {
    use crate::library::relink_start;
    if cfg!(windows) {
        let s = Path::new(r"C:\music\proj");
        assert_eq!(relink_start(s, &[PathBuf::from(r"C:\samples\kick.wav")]), (s.to_path_buf(), false), "only C:\\ shared");
        assert_eq!(relink_start(s, &[PathBuf::from(r"D:\samples\kick.wav")]), (s.to_path_buf(), false), "another drive");
        assert_eq!(relink_start(s, &[PathBuf::from(r"C:\music\drums\kick.wav")]), (PathBuf::from(r"C:\music"), false));
        // a session saved at a drive root: the media's folder, never all of E:\
        let at_root = Path::new(r"E:\");
        assert_eq!(relink_start(at_root, &[PathBuf::from(r"D:\samples\kick.wav")]), (PathBuf::from(r"D:\samples"), false));
        // nothing but roots: that root, searched without its folders
        assert_eq!(relink_start(at_root, &[PathBuf::from(r"D:\kick.wav")]), (at_root.to_path_buf(), true));
    } else {
        let s = Path::new("/home/me/proj");
        assert_eq!(relink_start(s, &[PathBuf::from("/srv/kick.wav")]), (s.to_path_buf(), false), "only / shared");
        assert_eq!(relink_start(s, &[PathBuf::from("/home/me/drums/kick.wav")]), (PathBuf::from("/home/me"), false));
        assert_eq!(relink_start(Path::new("/"), &[PathBuf::from("/kick.wav")]), (PathBuf::from("/"), true));
    }
}

/// ISSUES #773: a session saved at a drive root whose offline file is on another server: Relink
/// Media (through its own window) starts at the session's root, never in that server's folder,
/// so Browse and Search never connect there. A share of the session's own server is fine.
#[cfg(windows)]
#[test]
fn relink_never_starts_on_a_server_the_session_names() {
    use crate::library::relink_start;
    let open_at = |session: &str, media: &str| {
        let mut h = crate::tests_app::Harness::new(false, false);
        let mut s = crate::session::Session::new("S", 48000, 1);
        s.path = Some(PathBuf::from(session));
        h.app.session = Some(s);
        let id = h.app.add_offline(PathBuf::from(media), 48000);
        let clip = crate::session::Clip { name: "kick".into(), ..crate::session::Clip::test(5, id, 0.0, 0.1) };
        h.app.session.as_mut().unwrap().tracks[0].clips.push(clip);
        h.app.open_relink("");
        h.app.relink.as_ref().map(|r| r.folder.clone()).unwrap_or_default()
    };
    let folder = open_at(r"E:\s.acsession", r"\\host.invalid\share\a\kick.wav");
    assert!(!folder.to_ascii_lowercase().contains("host.invalid"), "not the named server's folder: {folder}");
    assert_eq!(relink_start(Path::new(r"E:\"), &[PathBuf::from(r"\\host.invalid\share\a\kick.wav")]), (PathBuf::from(r"E:\"), true));
    // the session's own server's folders are still where it looks
    assert_eq!(
        relink_start(Path::new(r"\\nas\music"), &[PathBuf::from(r"\\nas\music\drums\kick.wav")]).0,
        PathBuf::from(r"\\nas\music\drums")
    );
}

#[cfg(windows)]
#[test]
fn p2_a_slash_only_difference_needs_no_disk() {
    // a .sesx stores "C:/x/rain.wav": the open "C:\x\rain.wav" is found without the disk
    let panic_canon = |_: &Path| -> std::io::Result<PathBuf> { panic!("no disk for slashes") };
    let panic_id = |_: &Path| -> Option<FileId> { panic!("no disk for slashes") };
    assert!(same_file_with(Path::new("C:/x/rain.wav"), Path::new(r"C:\x\rain.wav"), &panic_canon, &panic_id));
}

// ------------------------------------------------------------------- Relink

#[test]
fn relink_starts_in_the_first_media_folder_that_is_no_bare_root() {
    use crate::library::relink_start;
    if cfg!(windows) {
        // the session and the first media file at E:\, another media file in E:\Audio
        let at_root = Path::new(r"E:\");
        let media = [PathBuf::from(r"E:\a.wav"), PathBuf::from(r"E:\Audio\b.wav")];
        assert_eq!(relink_start(at_root, &media), (PathBuf::from(r"E:\Audio"), false));
    } else {
        let media = [PathBuf::from("/a.wav"), PathBuf::from("/Audio/b.wav")];
        assert_eq!(relink_start(Path::new("/"), &media), (PathBuf::from("/Audio"), false));
    }
}

#[test]
fn relink_results_go_to_the_file_they_were_searched_for() {
    use crate::relink::{RelinkRow, RelinkState};
    let row = |id: u64, name: &str| RelinkRow {
        file_id: id,
        name: name.into(),
        expected: PathBuf::from(name),
        found: vec![],
        pick: 0,
        note: String::new(),
        done: false,
    };
    let mut h = crate::tests_app::Harness::new(false, false);
    let (tx, rx) = std::sync::mpsc::channel();
    h.app.relink = Some(RelinkState {
        folder: String::new(),
        detect: Default::default(),
        check_length: true,
        all_files: false,
        // the rows were rebuilt after the search began: rain first now
        rows: vec![row(2, "rain.wav"), row(1, "kick.wav")],
        searching: Some(rx),
        message: String::new(),
        start_offline: 0,
        session_uid: 0,
    });
    tx.send((vec![(1, vec![PathBuf::from("/x/kick.wav")]), (2, vec![PathBuf::from("/x/rain.wav")])], false)).unwrap();
    h.app.relink_poll();
    let st = h.app.relink.as_ref().unwrap();
    assert_eq!(st.rows[0].found, vec![PathBuf::from("/x/rain.wav")], "rain's result to rain");
    assert_eq!(st.rows[1].found, vec![PathBuf::from("/x/kick.wav")], "kick's to kick");
}

#[test]
fn relink_a_search_whose_worker_died_ends() {
    use crate::relink::RelinkState;
    let mut h = crate::tests_app::Harness::new(false, false);
    let (tx, rx) = std::sync::mpsc::channel::<(Vec<(u64, Vec<PathBuf>)>, bool)>();
    drop(tx);
    h.app.relink = Some(RelinkState {
        folder: String::new(),
        detect: Default::default(),
        check_length: true,
        all_files: false,
        rows: vec![],
        searching: Some(rx),
        message: String::new(),
        start_offline: 0,
        session_uid: 0,
    });
    h.app.relink_poll();
    let st = h.app.relink.as_ref().unwrap();
    assert!(st.searching.is_none(), "no spinner forever");
    assert!(st.message.contains("stopped"), "{}", st.message);
}

// ------------------------------------------------------------------- Relink goes through the import queue

/// A session with one clip whose source is offline (its file moved away); returns the harness,
/// the clip's file id and the folder.
fn offline_session(name: &str) -> (crate::tests_app::Harness, u64, PathBuf) {
    let d = temp(name);
    let wav = d.join("rain.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.add_file("rain.wav".into(), Some(wav.clone()), data, 16, false, "test");
    let id = h.app.files.last().unwrap().id;
    h.app.insert_into_multitrack(id);
    let sess = d.join("s.acsession");
    h.app.session.as_mut().unwrap().path = Some(sess.clone());
    h.app.save_session(false);
    std::fs::rename(&wav, d.join("moved.wav")).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.load_session(&sess);
    let fid = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.clips.iter()).next().unwrap().file_id;
    assert!(h.app.offline.contains_key(&fid));
    (h, fid, d)
}

use crate::tests_app::wait_relinks;

#[test]
fn relink_reads_on_a_worker_and_swaps_in_when_it_arrives() {
    let (mut h, fid, d) = offline_session("relinkasync");
    let moved = d.join("moved.wav");
    h.app.relink_file(fid, &moved, true).unwrap();
    assert!(h.app.offline.contains_key(&fid), "nothing decoded on the main thread");
    wait_relinks(&mut h);
    assert!(!h.app.offline.contains_key(&fid));
    assert!(same_file(h.app.file(fid).unwrap().path.as_ref().unwrap(), &moved));
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #826 (#818 at the relink): with overviews not saved, a relink reads the file for its
/// decode only: no stamp of it is taken.
#[test]
fn a_relink_reads_no_stamp_when_overviews_are_not_saved() {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            crate::prefs::SAVE_PEAKS_TEST.with(|c| c.set(None));
        }
    }
    let _restore = Restore;
    crate::prefs::SAVE_PEAKS_TEST.with(|c| c.set(Some(false)));
    let (mut h, fid, d) = offline_session("relinkstamp");
    let moved = d.join("moved.wav");
    let before = crate::peakcache::STAMPS_TEST.load(std::sync::atomic::Ordering::SeqCst);
    h.app.relink_file(fid, &moved, true).unwrap();
    wait_relinks(&mut h);
    assert!(!h.app.offline.contains_key(&fid), "(relinked)");
    assert_eq!(crate::peakcache::STAMPS_TEST.load(std::sync::atomic::Ordering::SeqCst), before, "no stamp read");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_older_import_never_overwrites_a_newer_relink() {
    // the missing file dragged in (an import into its placeholder), then relinked elsewhere
    // before that import finished: only the relink lands
    let (mut h, fid, d) = offline_session("relinkrace");
    let other = d.join("other.wav");
    let long = crate::dsp::gen_tone(8000, 2, 1.0, 220.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&other, &long, 16, false).unwrap();
    // the older import lands after the relink, every run: it waits until the relink is in
    // (ISSUES #776: it could land first, and the guard it tests went unchecked)
    let (go, gate) = std::sync::mpsc::channel();
    h.app.imports.start_after(fid, d.join("moved.wav"), gate);
    h.app.relink_file(fid, &other, false).unwrap();
    wait_relinks(&mut h);
    assert!(same_file(h.app.file(fid).unwrap().path.as_ref().unwrap(), &other), "(the relink is in)");
    let _ = go.send(());
    // until the older import has come back too: its event counted, as the pending list forgot
    // it when the relink started (a fixed wait let it land after the checks on a loaded machine,
    // so a regression could pass; ISSUES #440, #776)
    crate::tests_app::wait_for(&mut h, &|h| h.app.imports.drained(fid) >= 2 && h.app.imports.is_empty());
    let f = h.app.file(fid).unwrap();
    assert!(same_file(f.path.as_ref().unwrap(), &other), "the relink's path");
    assert_eq!(f.data.channels(), 2, "and the relink's audio");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn relink_refuses_a_file_with_unsaved_changes() {
    let d = temp("relinkdirty");
    let wav = d.join("kick.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.add_file("kick.wav".into(), Some(wav.clone()), data.clone(), 16, false, "test");
    let id = h.app.files.last().unwrap().id;
    h.app.file_mut(id).unwrap().saved_pos = Some(0);
    h.app.file_mut(id).unwrap().push("Edit", data);
    let e = h.app.relink_file(id, &d.join("elsewhere.wav"), false).unwrap_err();
    assert!(e.contains("unsaved changes"), "{e}");
    assert!(h.app.extra.relinks.is_empty(), "nothing started");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn relink_belongs_to_its_session() {
    let (mut h, fid, d) = offline_session("relinksession");
    h.app.open_relink("");
    assert!(h.app.relink.is_some());
    assert_eq!(h.app.session_offline_count(), 1);
    h.app.relink_file(fid, &d.join("moved.wav"), false).unwrap();
    // another session opens: the window and its waiting relinks go
    h.app.session = Some(crate::session::Session::new("B", 48000, 1));
    h.app.forget_session_work();
    assert!(h.app.relink.is_none());
    assert!(h.app.extra.relinks.is_empty());
    // until session A's relink has come back (and been let go), not a fixed wait (ISSUES #440)
    crate::tests_app::wait_for(&mut h, &|h| h.app.imports.is_empty());
    assert!(h.app.offline.contains_key(&fid), "session A's placeholder is not filled while B is open");
    assert_eq!(h.app.session_offline_count(), 0, "another session's placeholders never count");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_second_search_leaves_relinked_rows_alone() {
    use crate::relink::{RelinkRow, RelinkState};
    let mut h = crate::tests_app::Harness::new(false, false);
    let (tx, rx) = std::sync::mpsc::channel();
    let picked = PathBuf::from("/picked/kick.wav");
    h.app.relink = Some(RelinkState {
        folder: String::new(),
        detect: Default::default(),
        check_length: true,
        all_files: false,
        rows: vec![RelinkRow {
            file_id: 1,
            name: "kick.wav".into(),
            expected: PathBuf::from("kick.wav"),
            found: vec![picked.clone()],
            pick: 0,
            note: "Relinked".into(),
            done: true,
        }],
        searching: Some(rx),
        message: String::new(),
        start_offline: 0,
        session_uid: 0,
    });
    tx.send((vec![(1, vec![PathBuf::from("/other/kick.wav")])], false)).unwrap();
    h.app.relink_poll();
    let r = &h.app.relink.as_ref().unwrap().rows[0];
    assert_eq!(r.found, vec![picked], "the file picked by hand stays");
    assert_eq!(r.note, "Relinked");
}

#[test]
fn a_search_that_stopped_early_says_so() {
    use crate::library::{Detect, find_limited};
    let d = temp("searchlimit");
    for i in 0..5 {
        std::fs::write(d.join(format!("f{i}.txt")), b"x").unwrap();
    }
    let (found, stopped) = find_limited(&d, &["kick.wav".into()], Detect::default(), 3);
    assert!(stopped, "stopped at the limit");
    assert!(found[0].is_empty());
    let (_, stopped) = find_limited(&d, &["kick.wav".into()], Detect::default(), 100);
    assert!(!stopped);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_source_there_but_unreadable_says_why() {
    // the file is where the session expects it, but it can't be decoded: the message says so
    // (with the decoder's reason), never "could not be found"
    let d = temp("unreadable");
    let wav = d.join("rain.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.5, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.add_file("rain.wav".into(), Some(wav.clone()), data, 16, false, "test");
    let id = h.app.files.last().unwrap().id;
    h.app.insert_into_multitrack(id);
    let sess = d.join("s.acsession");
    h.app.session.as_mut().unwrap().path = Some(sess.clone());
    h.app.save_session(false);
    std::fs::write(&wav, b"this is no audio at all").unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    let shot = h.app.screenshot.take();
    h.app.load_session(&sess);
    // the media decode in the background (REVIEW item 105): the reason comes when it fails
    crate::tests_app::wait_for(&mut h, &|h| h.app.imports.is_empty());
    h.app.screenshot = shot;
    let msg = h.app.relink.as_ref().map(|st| st.message.clone()).unwrap_or_default();
    assert!(msg.contains("could not be read"), "{msg}");
    assert!(!msg.contains("could not be found"), "{msg}");
    // and a placeholder still offline, reused by the next session, is counted too
    let mut h2 = h;
    h2.app.relink = None;
    let shot = h2.app.screenshot.take();
    h2.app.load_session(&sess);
    h2.app.screenshot = shot;
    assert!(h2.app.relink.is_some(), "the reused offline placeholder gets its Relink prompt");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #404: an edit made while a relink reads its audio stays; the relink is not applied.
#[test]
fn issue404_an_edit_during_a_relink_survives() {
    let d = temp("relinkedit");
    let wav = d.join("kick.wav");
    let other = d.join("other.wav");
    let data = crate::dsp::gen_tone(8000, 1, 0.2, 440.0, crate::dsp::Wave::Sine, -12.0);
    crate::audio::save_wav(&wav, &data, 16, false).unwrap();
    crate::audio::save_wav(&other, &data, 16, false).unwrap();
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.add_file("kick.wav".into(), Some(wav.clone()), data.clone(), 16, false, "Open");
    let id = h.app.files.last().unwrap().id;
    h.app.file_mut(id).unwrap().saved_pos = Some(0);
    h.app.relink_file(id, &other, false).unwrap();
    // Amplify while the relink reads (before any frame takes its answer)
    let mut loud = data.clone();
    loud.ch[0].iter_mut().for_each(|x| *x *= 2.0);
    h.app.file_mut(id).unwrap().push("Amplify", loud);
    wait_relinks(&mut h);
    let f = h.app.file(id).unwrap();
    let labels: Vec<&str> = f.history.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(labels, ["Open", "Amplify"], "the edit and its undo step stay");
    assert!(same_file(f.path.as_ref().unwrap(), &wav), "not relinked over the edit");
    assert!(f.dirty(), "and the edit still asks to be saved");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #516: a relink whose path became another open file while it read moves its clips to
/// that file, never a second open file for one disk file.
/// ISSUES #516, through the Relink Media window's Relink: two missing files with the same name
/// whose rows both pick one disk file: only the first is linked to it, the second row says why,
/// and the disk file is one open file.
#[test]
fn issue516_two_rows_picking_one_file_link_only_one() {
    let d = temp("relink-two-rows");
    let found = d.join("found");
    let _ = std::fs::create_dir_all(&found);
    let mut h = crate::tests_app::Harness::new(false, true);
    for (sub, hz) in [("a", 440.0), ("b", 660.0)] {
        let dir = d.join(sub);
        let _ = std::fs::create_dir_all(&dir);
        let data = crate::dsp::gen_tone(8000, 1, 0.5, hz, crate::dsp::Wave::Sine, -12.0);
        crate::audio::save_wav(&dir.join("rain.wav"), &data, 16, false).unwrap();
        h.app.add_file("rain.wav".into(), Some(dir.join("rain.wav")), data, 16, false, "test");
        let id = h.app.files.last().unwrap().id;
        h.app.insert_into_multitrack(id);
    }
    let sess = d.join("s.acsession");
    h.app.session.as_mut().unwrap().path = Some(sess.clone());
    h.app.save_session(false);
    let target = found.join("rain.wav");
    std::fs::rename(d.join("a").join("rain.wav"), &target).unwrap();
    std::fs::remove_file(d.join("b").join("rain.wav")).unwrap();
    let mut h = crate::tests_app::Harness::new(false, false);
    h.app.load_session(&sess);
    assert_eq!(h.app.offline.len(), 2, "(both files are missing)");
    h.app.open_relink("");
    {
        let st = h.app.relink.as_mut().expect("the Relink Media window");
        assert_eq!(st.rows.len(), 2);
        for r in st.rows.iter_mut() {
            (r.found, r.pick) = (vec![target.clone()], 0);
        }
    }
    h.app.relink_apply();
    let notes: Vec<String> = h.app.relink.as_ref().unwrap().rows.iter().map(|r| r.note.clone()).collect();
    assert!(notes.iter().filter(|n| n.contains("another missing file is being linked")).count() == 1, "the second row waits: {notes:?}");
    wait_relinks(&mut h);
    let open_at = h.app.files.iter().filter(|f| f.path.as_deref().is_some_and(|p| same_file(p, &target))).count();
    assert_eq!(open_at, 1, "one open file for the disk file");
    assert_eq!(h.app.offline.len(), 1, "the other file is still missing");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn issue516_a_relink_to_a_path_opened_meanwhile_uses_that_file() {
    let (mut h, fid, d) = offline_session("relinktwice");
    let moved = d.join("moved.wav");
    h.app.relink_file(fid, &moved, false).unwrap();
    // meanwhile another relink (or an open) made the same disk file an open file
    let data = crate::audio::load(&moved).unwrap().data;
    let other = h.app.add_file("moved.wav".into(), Some(moved.clone()), data, 16, false, "Open");
    wait_relinks(&mut h);
    let open_at_moved = h.app.files.iter().filter(|f| f.path.as_deref().is_some_and(|p| same_file(p, &moved))).count();
    assert_eq!(open_at_moved, 1, "one open file for the disk file");
    let s = h.app.session.as_ref().unwrap();
    assert!(s.tracks.iter().flat_map(|t| t.clips.iter()).all(|c| c.file_id == other), "the clips use the open file");
    let _ = std::fs::remove_dir_all(&d);
}
