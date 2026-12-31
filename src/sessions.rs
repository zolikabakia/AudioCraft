//! More than one multitrack session open at a time, as the reference's Files panel lists them:
//! the session being edited is `App::session`; the others wait in `Extras::parked`, each with
//! its undo history, pre-renders and video, and come back exactly as they were when the person
//! double-clicks them in the Files panel. Opening or making a session puts the one being edited
//! aside instead of closing it (and its media), so nothing is asked and nothing is lost.

use crate::app::{App, Mode, PreCache, PrerenderKeys};
use crate::session::{HistState, Session};

/// An open session that is not the one being edited.
pub struct ParkedSession {
    pub session: Session,
    pub hist: Vec<(String, HistState)>,
    pub hist_pos: usize,
    pub hist_seen: u64,
    pub prerender: std::collections::HashMap<u64, PreCache>,
    pub prerender_keys: Option<PrerenderKeys>,
    /// The video that was open with it (shown again when it comes back).
    pub video: crate::video::VideoState,
    /// The files on their way into it: they land when it comes back (ISSUES #961).
    pub waiting: Vec<crate::app::Waiting>,
}

/// One row of the Files panel's session list.
#[derive(Clone)]
pub struct SessionRow {
    pub uid: u64,
    pub name: String,
    pub dirty: bool,
    pub rate: u32,
    pub bits: u16,
    /// The session being edited.
    pub current: bool,
    pub path: Option<std::path::PathBuf>,
}

impl App {
    /// Make `s` the session being edited, its undo history starting with one step `label`
    /// ("New Session", "Open Session"). The one before is put aside first by the caller.
    pub fn set_session(&mut self, s: Session, label: &str) {
        self.session_hist = vec![(label.into(), s.hist_state())];
        self.session_hist_pos = 0;
        self.session = Some(s);
    }

    /// Put the session being edited aside: it stays open as it is (with its undo history,
    /// pre-renders and video) and no session is current. Playback (and a recording) stops
    /// first, so a take lands in the session it was recorded for. False when none was open.
    pub fn park_session(&mut self) -> bool {
        if self.session.is_none() {
            return false;
        }
        self.stop();
        let Some(session) = self.session.take() else {
            return false;
        };
        let mut waiting = std::mem::take(&mut self.pending_placements);
        waiting.iter_mut().for_each(|w| w.asked = false);
        self.forget_session_work();
        self.close_session_windows();
        let video = self.take_session_video();
        let uid = session.uid;
        self.extra.parked.push(ParkedSession {
            session,
            hist: std::mem::take(&mut self.session_hist),
            hist_pos: std::mem::replace(&mut self.session_hist_pos, 0),
            hist_seen: self.session_hist_seen,
            prerender: std::mem::take(&mut self.prerender),
            prerender_keys: self.prerender_keys.take(),
            video,
            waiting,
        });
        self.prerender_pushed = None;
        if !self.extra.session_order.contains(&uid) {
            self.extra.session_order.push(uid);
        }
        self.mix_key.0 = u64::MAX;
        true
    }

    /// Make the parked session `uid` the one being edited (the current one is put aside).
    /// False when there is no such session.
    pub fn switch_session(&mut self, uid: u64) -> bool {
        if self.session.as_ref().is_some_and(|s| s.uid == uid) {
            self.switch_mode(Mode::Multitrack);
            return true;
        }
        if !self.extra.parked.iter().any(|p| p.session.uid == uid) {
            return false;
        }
        if let Some(why) = self.busy_with() {
            self.message("Not switched", &format!("AudioCraft is {why}. Switch sessions when it has finished."));
            return false;
        }
        self.park_session();
        let Some(i) = self.extra.parked.iter().position(|p| p.session.uid == uid) else {
            return false;
        };
        let p = self.extra.parked.remove(i);
        self.unpark(p);
        true
    }

    /// After the session being edited was closed: the session opened last among the others
    /// (if any) becomes the one being edited.
    pub fn unpark_last(&mut self) -> bool {
        if self.session.is_some() {
            return false;
        }
        let at = self
            .extra
            .session_order
            .iter()
            .rev()
            .find_map(|uid| self.extra.parked.iter().position(|p| p.session.uid == *uid))
            .or_else(|| self.extra.parked.len().checked_sub(1));
        let Some(i) = at else {
            return false;
        };
        let p = self.extra.parked.remove(i);
        self.unpark(p);
        true
    }

    fn unpark(&mut self, p: ParkedSession) {
        let name = p.session.name.clone();
        let uid = p.session.uid;
        self.session = Some(p.session);
        self.session_hist = p.hist;
        self.session_hist_pos = p.hist_pos;
        self.session_hist_seen = p.hist_seen;
        self.prerender = p.prerender;
        self.prerender_keys = p.prerender_keys;
        self.prerender_pushed = None;
        self.put_session_video(p.video);
        self.pending_placements = p.waiting;
        if !self.extra.session_order.contains(&uid) {
            self.extra.session_order.push(uid);
        }
        self.mode = Mode::Multitrack;
        self.mix_key.0 = u64::MAX;
        self.refresh_mix(true);
        self.status = format!("Editing session '{name}'");
    }

    /// The video goes with the session it was opened in. One still importing stays where it is
    /// (its import reports to the app, not to a session).
    fn take_session_video(&mut self) -> crate::video::VideoState {
        if self.video.is_loading() {
            return crate::video::VideoState::Empty;
        }
        self.clear_video_view();
        std::mem::replace(&mut self.video, crate::video::VideoState::Empty)
    }

    fn put_session_video(&mut self, v: crate::video::VideoState) {
        if self.video.is_loading() {
            return;
        }
        self.clear_video_view();
        self.video = v;
    }

    /// The video panel's picture and players start afresh (another video, or none).
    fn clear_video_view(&mut self) {
        self.video_tex = None;
        self.extra.seeker = None;
        self.extra.play_stream = None;
    }

    /// Windows that act on the session's tracks and clips close with it: their track numbers
    /// and clip ids mean other things in another session.
    fn close_session_windows(&mut self) {
        self.track_eq_window = None;
        self.extra.track_eq_changed = false;
        let mut i = self.plug_dock.wins.len();
        while i > 0 {
            i -= 1;
            if !matches!(self.plug_dock.wins[i].target, crate::rack::RackTarget::File(_)) {
                self.plug_close(i);
            }
        }
    }

    /// The session being edited has closed: its video goes with it, and the session opened
    /// last among the others comes forward.
    pub fn session_closed(&mut self) {
        if !self.video.is_loading() {
            self.clear_video_view();
            self.video = crate::video::VideoState::Empty;
        }
        self.close_session_windows();
        self.unpark_last();
    }

    /// Every open session, in the order they were opened, for the Files panel.
    pub fn session_rows(&self) -> Vec<SessionRow> {
        let mut rows: Vec<SessionRow> = vec![];
        let row = |s: &Session, current: bool| SessionRow {
            uid: s.uid,
            name: s.name.clone(),
            dirty: s.dirty,
            rate: s.rate,
            bits: s.bits,
            current,
            path: s.path.clone(),
        };
        let all: Vec<SessionRow> = self
            .session
            .iter()
            .map(|s| row(s, true))
            .chain(self.extra.parked.iter().map(|p| row(&p.session, false)))
            .collect();
        for uid in &self.extra.session_order {
            if let Some(r) = all.iter().position(|r| r.uid == *uid) {
                rows.push(all[r].clone());
            }
        }
        for r in &all {
            if !rows.iter().any(|x| x.uid == r.uid) {
                rows.push(r.clone());
            }
        }
        rows
    }

    /// Keep the list of open sessions in the order they were opened (a session made or opened
    /// joins at the end; a closed one leaves). Once a frame.
    pub fn keep_session_order(&mut self) {
        let open: Vec<u64> = self.session.iter().map(|s| s.uid).chain(self.extra.parked.iter().map(|p| p.session.uid)).collect();
        self.extra.session_order.retain(|u| open.contains(u));
        for u in open {
            if !self.extra.session_order.contains(&u) {
                self.extra.session_order.push(u);
            }
        }
    }

    /// The parked session opened from `path`, if one is.
    pub fn parked_at(&self, path: &std::path::Path) -> Option<u64> {
        self.extra
            .parked
            .iter()
            .find(|p| p.session.path.as_deref().is_some_and(|q| crate::library::same_path(q, path)))
            .map(|p| p.session.uid)
    }

    /// Does a parked session play file `id`, in its clips now or in a step of its undo history, or
    /// is the file on its way into one?
    pub fn parked_uses(&self, id: u64) -> bool {
        let plays = |tracks: &[crate::session::Track]| crate::session::plays_file(tracks, id);
        self.extra.parked.iter().any(|p| plays(&p.session.tracks) || p.hist.iter().any(|(_, h)| plays(&h.tracks)) || p.waiting.iter().any(|w| w.file == id))
    }

    /// Open session `p` (and put `files` into it): one already open is brought forward
    /// instead of being read again over its edits.
    pub fn open_one_session(&mut self, p: &std::path::Path, files: Vec<std::path::PathBuf>) {
        let name = crate::library::file_name_of(p);
        let current = self
            .session
            .as_ref()
            .and_then(|s| s.path.as_deref())
            .is_some_and(|q| crate::library::same_path(q, p));
        if current {
            self.switch_mode(Mode::Multitrack);
            self.status = format!("{name} is already open");
            self.add_into_session(files);
            return;
        }
        if let Some(uid) = self.parked_at(p) {
            if self.switch_session(uid) {
                self.status = format!("{name} is already open");
                self.add_into_session(files);
            }
            return;
        }
        self.open_session_with(p, files);
    }

    /// A name for a new untitled session that no open session has.
    pub fn untitled_session_name(&self) -> String {
        let taken = |n: &str| {
            self.session.iter().map(|s| s.name.as_str()).chain(self.extra.parked.iter().map(|p| p.session.name.as_str())).any(|x| x == n)
        };
        if !taken("Untitled Session") {
            return "Untitled Session".into();
        }
        (2..)
            .map(|k| format!("Untitled Session {k}"))
            .find(|n| !taken(n))
            .unwrap_or_else(|| "Untitled Session".into())
    }

    /// Does the parked session `uid` have changes worth asking about?
    pub fn parked_unsaved(&self, uid: u64) -> bool {
        self.extra.parked.iter().any(|p| p.session.uid == uid && p.session.worth_asking())
    }

    /// The name of the parked session `uid`.
    pub fn parked_name(&self, uid: u64) -> String {
        self.extra.parked.iter().find(|p| p.session.uid == uid).map(|p| p.session.name.clone()).unwrap_or_default()
    }

    /// Save the parked session `uid` (Save Changes when quitting): it takes the place of the
    /// one being edited for the save only.
    pub fn save_parked(&mut self, uid: u64, as_new: bool) {
        let Some(i) = self.extra.parked.iter().position(|p| p.session.uid == uid) else {
            return;
        };
        let placeholder = Session::new("", 48000, 0);
        let theirs = std::mem::replace(&mut self.extra.parked[i].session, placeholder);
        let mine = self.session.replace(theirs);
        self.save_session(as_new);
        let theirs = self.session.take();
        self.session = mine;
        if let (Some(t), Some(p)) = (theirs, self.extra.parked.get_mut(i)) {
            p.session = t;
        }
    }
}
