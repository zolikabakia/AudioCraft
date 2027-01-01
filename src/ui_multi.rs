//! Multitrack editor (track headers, clips, tools) and the Mixer view.

use crate::app::{App, Tool};
use crate::audio;
use crate::curves;
use crate::keys::{EnvTarget, KeyView, VKind};
use crate::theme::{self, Icon};
use crate::ui_wave::{draw_ruler, draw_wave, ruler_ticks};
use egui::{Color32, FontId, Pos2, Rect, Sense, Stroke, pos2, vec2};

/// Width of the track headers' resize grab zone: the strip at the headers' right end that holds
/// the tracks' level meters (`head.right() - 13 .. head.right() - 3`) and the gap after them.
pub const HEADER_EDGE_GRAB_W: f32 = 14.0;

/// Where the track headers' right edge can be grabbed to resize them: the headers' last
/// `HEADER_EDGE_GRAB_W` points, ending exactly where the lanes begin (`lanes_left`), so the
/// zone never covers a clip.
pub fn header_edge_zone(lanes_left: f32, tracks: Rect) -> Rect {
    Rect::from_min_max(
        pos2(lanes_left - HEADER_EDGE_GRAB_W, tracks.top()),
        pos2(lanes_left, tracks.bottom()),
    )
}

/// Every time a drag with Snapping on can stick to, given the person's snapping-target
/// settings (the magnet menu in the Multitrack Tools corner, Preferences > Multitrack).
/// `span`/`width` are the visible timeline span and lane width, so the time-display targets
/// are the ruler's labelled (major) marks; `view` is the visible time range. Without the edges
/// of clip `except` (the clip being dragged: its own edges move with it). Every other clip's
/// starts and ends count, on its own track and on the tracks above and below, so a dragged clip
/// or a trimmed edge lines up with any of them.
pub fn collect_snap_targets_except(
    s: &crate::session::Session,
    p: &crate::prefs::Prefs,
    cursor: f64,
    span: f64,
    lanes_width: f32,
    view: (f64, f64),
    except: Option<u64>,
) -> Vec<f64> {
    let mut v: Vec<f64> = Vec::new();
    if p.snap_session_start {
        v.push(0.0);
    }
    if p.snap_playhead {
        v.push(cursor);
    }
    for t in &s.tracks {
        for c in t.clips.iter().filter(|c| Some(c.id) != except) {
            if p.snap_clip_starts {
                v.push(c.start);
            }
            if p.snap_clip_ends {
                v.push(c.end());
            }
        }
    }
    if p.marker_snap {
        v.extend(s.markers.iter().map(|m| m.time));
    }
    if p.snap_time_display && lanes_width > 1.0 && span > 0.0 {
        let (major, _) = ruler_ticks(span, lanes_width);
        let mut t = (view.0 / major).floor() * major;
        // one tick past the right edge, so drags near the edges still snap
        while t <= view.1 + major {
            v.push(t);
            t += major;
        }
    }
    v
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum MDrag {
    #[default]
    None,
    Move {
        id: u64,
        grab: f64,
        orig_start: f64,
        orig_track: usize,
    },
    TrimL {
        id: u64,
    },
    TrimR {
        id: u64,
    },
    FadeIn {
        id: u64,
    },
    FadeOut {
        id: u64,
    },
    Slip {
        id: u64,
        grab: f64,
        orig_offset: f64,
    },
    Env {
        id: u64,
        idx: usize,
    },
    PanEnv {
        id: u64,
        idx: usize,
    },
    MidPan {
        last: egui::Pos2,
    },
    TimeSel {
        anchor: f64,
    },
    Nav {
        grab: f64,
    },
    /// Stretching the time navigator's left / right handle.
    NavL,
    NavR,
    /// Moving the vertical navigator's window, or stretching its top / bottom handle.
    VNav {
        grab: f32,
    },
    VNavTop,
    VNavBot,
    /// Stretching a clip from its left / right top corner (global clip stretching).
    StretchL {
        id: u64,
        end: f64,
        orig_len: f64,
        orig_speed: f64,
        /// The fades when the drag began: every frame fits these into the new length, so a
        /// clip shrunk and grown again in one drag gets its fades back.
        orig_fades: (f64, f64),
    },
    StretchR {
        id: u64,
        orig_len: f64,
        orig_speed: f64,
        orig_fades: (f64, f64),
    },
    /// Dragging a track by its colour strip to another place.
    TrackMove {
        /// Alt was held when the drag began: the track is copied, not moved.
        copy: bool,
    },
    /// Dragging a track group by its header's colour strip (with all its tracks).
    GroupMove {
        id: u64,
    },
    /// Dragging the border under a track to change its height.
    TrackH {
        start_h: f32,
        start_y: f32,
        /// The track's height and minimized state before the drag: a drag that changed
        /// neither records no undo step.
        before: (f32, bool),
    },
    /// Moving a volume-automation point (usize::MAX is the Master lane).
    AutoPoint {
        track: usize,
        idx: usize,
    },
    /// Dragging the border under an open automation lane to change its height.
    LaneH {
        start_h: f32,
        start_y: f32,
    },
    /// Moving a point just added to a clip's fade curve.
    FadePt {
        id: u64,
        out: bool,
        idx: usize,
    },
    /// Dragging a clip's volume icon (bottom left) up or down: its gain.
    ClipGain {
        id: u64,
        y0: f32,
        db0: f32,
    },
}

impl MDrag {
    /// A drag of a real object (a clip, a keyframe, a handle) that Shift can lock to the main
    /// 8 directions. View drags (the navigators, the marquee selection) are not locked.
    pub fn is_object_drag(self) -> bool {
        matches!(
            self,
            MDrag::Move { .. }
                | MDrag::TrimL { .. }
                | MDrag::TrimR { .. }
                | MDrag::FadeIn { .. }
                | MDrag::FadeOut { .. }
                | MDrag::Slip { .. }
                | MDrag::StretchL { .. }
                | MDrag::StretchR { .. }
                | MDrag::Env { .. }
                | MDrag::PanEnv { .. }
                | MDrag::FadePt { .. }
                | MDrag::ClipGain { .. }
                | MDrag::AutoPoint { .. }
        )
    }
}

impl MultiDrag {
    /// A trim drag begins on clip `id`: its group as it is now is where each frame starts from.
    pub fn trim_begin(&mut self, s: &crate::session::Session, id: u64) {
        self.trim_origin = s.group_snapshot(id);
        self.trim_left = self.trim_origin.clone();
    }

    /// Before a trim drag's frame: what a trim changes in clip `id`'s group goes back to where the
    /// drag began. When anything else changed those clips since the drag's last frame (an
    /// assistant's edit, an Undo, a change of group), the snapshot is taken again from the session
    /// as it is now, so that change stays (ISSUES #733, #738: a history position can't tell, it
    /// stays put once the history is full). `left` is a left-edge trim (it shifts the envelopes).
    pub fn trim_from(&mut self, s: &mut crate::session::Session, id: u64, left: bool) {
        let members: Vec<u64> = std::iter::once(id).chain(s.group_peers(id)).collect();
        let same_group = self.trim_origin.len() == members.len() && self.trim_origin.iter().all(|c| members.contains(&c.id));
        if !same_group || self.trim_left.len() != members.len() || !s.trim_fields_match(&self.trim_left) {
            self.trim_origin = s.group_snapshot(id);
        }
        s.restore_clips(&self.trim_origin, left);
    }

    /// After a trim drag's frame: what the drag left, to tell its own changes from others' next frame.
    pub fn trim_done(&mut self, s: &crate::session::Session, id: u64) {
        self.trim_left = s.group_snapshot(id);
    }
}

#[derive(Default)]
pub struct MultiDrag {
    pub drag: MDrag,
    pub scroll_y: f32,
    pub changed: bool,
    /// Last frame's layout (clip area, track rows, view): where files from outside land.
    pub geom: Option<(Rect, Vec<Rect>, (f64, f64))>,
    /// Last frame's clip area and open automation lane of each track row, which clicks on clips
    /// and lanes go by (for tests and hit checks; ISSUES #759).
    pub clip_places: Vec<Rect>,
    pub lane_places: Vec<Option<Rect>>,
    /// Selected keyframes, a keyframe or handle drag, and whether a keyframe is under the pointer.
    pub key_sel: crate::keys::KeySel,
    /// The keyframe selection at the end of the last frame (to see when keyframes are picked).
    pub key_sel_seen: crate::keys::KeySel,
    /// The clip selection (main clip, all selected clips) at the last selection check.
    pub clip_sel_seen: (Option<u64>, Vec<u64>),
    /// The selected empty spans at the last selection check (they share the clip selection).
    pub gap_sel_seen: Vec<crate::session::GapSel>,
    pub key_drag: Option<crate::keys::KeyDrag>,
    pub key_hovered: bool,
    /// Where each keyframe was drawn last frame (for tests and hit checks).
    pub key_spots: Vec<(crate::keys::EnvTarget, usize, egui::Pos2)>,
    /// The floating readout beside the pointer while a value is dragged (keyframe, handle,
    /// clip gain): where, and what it says. Set during the drag, drawn once per frame.
    pub readout: Option<(egui::Pos2, String)>,
    /// Precision dragging (Ctrl held): the real pointer last frame and the slowed "virtual"
    /// pointer the drag follows. `None` while no button is held.
    pub fine: Option<(egui::Pos2, egui::Pos2)>,
    /// Where the pointer button went down this frame's drag (for precision dragging).
    pub press_origin: Option<egui::Pos2>,
    /// The trimmed clip and its group as they were when a trim drag began (ISSUES #344), and as
    /// the drag left them after its last frame (a difference is someone else's edit; #733, #738).
    pub trim_origin: Vec<crate::session::Clip>,
    pub trim_left: Vec<crate::session::Clip>,
    /// Where each keyframe's curve handles were drawn last frame (target, index, in-side, pos).
    pub handle_spots: Vec<(crate::keys::EnvTarget, usize, bool, egui::Pos2)>,
    /// Where each Multitrack Tools button was drawn last frame (for tests and hit checks).
    pub tool_spots: Vec<(u8, Rect)>,
    /// The corner panel the Multitrack Tools sit in last frame (for tests and hit checks).
    pub tool_panel: Option<Rect>,
    /// Where the pre-render gauge was drawn last frame (tests).
    pub prerender_bar: Option<Rect>,
    /// The time a dragged clip edge (trim or stretch) is snapped to, for the snap line.
    pub edge_snap: Option<f64>,
    /// Where a fade-handle drag started (pointer y) and the fade's shape then.
    pub fade_start: (f32, f32),
    /// The clips a Move drag takes with it, recorded where each sat when the drag began:
    /// the whole selection when the grabbed clip is one of several picked, plus its
    /// group. Empty unless a Move drag is on.
    pub crew: Vec<(u64, f64, usize)>,
    /// The track a Move drag made below the last one (by id): reused while the pointer stays
    /// below the tracks, removed again when the clip leaves it empty (each frame below the last
    /// row added another; REVIEW item 140).
    pub new_track: Option<u64>,
}

impl MultiDrag {
    /// No clip, track, border or navigator drag is on any more, nor anything kept for one.
    pub fn end(&mut self) {
        self.drag = MDrag::None;
        self.changed = false;
        self.edge_snap = None;
        self.crew.clear();
        self.new_track = None;
        self.trim_origin.clear();
        self.trim_left.clear();
    }
}

impl App {
    /// The session's sample rate (48 kHz without a session), never 0.
    fn session_rate(&self) -> f64 {
        self.session.as_ref().map(|s| s.rate).unwrap_or(48_000).max(1) as f64
    }

    /// The narrowest view: about a dozen samples across, deep enough to see every sample.
    fn min_span(&self) -> f64 {
        12.0 / self.session_rate()
    }

    /// Where a file dropped from outside the app at `p` goes: (track, time). Over the clip area
    /// it is the track ([`crate::tgroups::drop_place`]) and time under the pointer; elsewhere the
    /// current track (or the next one on screen) at the playhead. None over a folded group.
    pub fn multitrack_drop_target(&self, p: Option<egui::Pos2>) -> Option<(usize, f64)> {
        let s = self.session.as_ref()?;
        if let (Some(p), Some((lanes, _, view))) = (p, &self.multi_drag.geom)
            && lanes.contains(p) {
                let t = (view.0
                    + ((p.x - lanes.left()) / lanes.width().max(1.0)) as f64 * (view.1 - view.0))
                    .max(0.0);
                let tk = crate::tgroups::drop_place(s, p.y - lanes.top() + self.multi_drag.scroll_y)?;
                return Some((tk, t));
            }
        Some((s.on_screen_from(s.selected_track), s.cursor))
    }
}

/// Said when a file is let go over a folded group's header.
pub const FOLDED_DROP: &str = "The group is folded: open it first, or drop the file on a track";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    None,
    Body(u64),
    Header(u64),
    LeftEdge(u64),
    RightEdge(u64),
    FadeIn(u64),
    FadeOut(u64),
    EnvPoint(u64, usize),
    EnvLine(u64),
    PanPoint(u64, usize),
    PanLine(u64),
    StretchL(u64),
    StretchR(u64),
    /// On a clip's fade curve (false = fade-in, true = fade-out): click adds a shaping point.
    FadeLine(u64, bool),
    /// The volume icon in a clip's bottom-left corner: drag up/down for the clip's gain.
    Gain(u64),
}


impl App {
    /// Change the tracks' heights with `resize` while the part of the tracks seen `view_y`
    /// points below the top of the tracks' area stays where it is on screen. Rows above the view
    /// grew or shrank too, so keeping the scroll as it was (or scaling it) moved everything away
    /// when the view was not at the top.
    pub fn resize_tracks_keeping(&mut self, view_y: f32, resize: impl FnOnce(&mut crate::session::Session)) {
        let Some(s) = self.session.as_mut() else { return };
        // worked out on the rows as drawn (group headers, folded and hidden tracks included)
        let anchor = crate::tgroups::rows(s).anchor(self.multi_drag.scroll_y + view_y);
        resize(s);
        let y = crate::tgroups::rows(s).anchor_y(anchor);
        self.multi_drag.scroll_y = (y - view_y).max(0.0);
    }

    /// Every track takes track `ti`'s height, and with `lane` its automation lane's height too
    /// (a double-click on its bottom border, or Same Height for All Tracks). Minimized and
    /// hidden tracks keep that state and take the height for when they are opened or shown; a
    /// minimized `ti` is opened, with its stored height. The spot `view_y` points below the top
    /// of the tracks' area stays where it is on screen. One undo step; false (and no step) when
    /// nothing changed.
    pub fn height_to_all(&mut self, ti: usize, lane: bool, view_y: f32) -> bool {
        let Some((h, lh, was_min)) = self
            .session
            .as_ref()
            .and_then(|s| s.tracks.get(ti))
            .map(|t| (t.height, t.auto.lane_h, t.minimized))
        else {
            return false;
        };
        let changed = was_min
            || self.session.as_ref().is_some_and(|s| {
                s.tracks.iter().any(|t| t.height != h || (lane && t.auto.lane_h != lh))
            });
        if !changed {
            return false;
        }
        self.resize_tracks_keeping(view_y, |s| {
            for t in s.tracks.iter_mut() {
                t.height = h;
                if lane {
                    t.auto.lane_h = lh;
                }
            }
            if let Some(t) = s.tracks.get_mut(ti) {
                t.minimized = false;
            }
        });
        self.session_push("Same Height for All Tracks");
        true
    }
}

/// A click on track `ti`'s header: pick it alone, add or take it away (Ctrl), or pick every
/// track from the current one to it (Shift); it becomes the current track, no clip picked.
pub fn pick_track(s: &mut crate::session::Session, ti: usize, shift: bool, ctrl: bool) {
    let Some(id) = s.tracks.get(ti).map(|t| t.id) else { return };
    if shift {
        let from = s.selected_track.min(s.tracks.len().saturating_sub(1));
        let (a, b) = (from.min(ti), from.max(ti));
        // only tracks on screen: one out of sight is never picked by surprise (Delete would
        // remove it unseen)
        let run: Vec<u64> = (a..=b)
            .filter(|&i| i == ti || s.on_screen(i))
            .map(|i| s.tracks[i].id)
            .collect();
        if !ctrl {
            s.picked_tracks.clear();
        }
        for id in run {
            if !s.picked_tracks.contains(&id) {
                s.picked_tracks.push(id);
            }
        }
    } else if ctrl {
        // the current track counts as picked when Ctrl+click starts a set
        if s.picked_tracks.is_empty()
            && s.on_screen(s.selected_track)
            && let Some(cur) = s.tracks.get(s.selected_track).map(|t| t.id)
                && cur != id {
                    s.picked_tracks.push(cur);
                }
        match s.picked_tracks.iter().position(|p| *p == id) {
            Some(i) => {
                s.picked_tracks.remove(i);
            }
            None => s.picked_tracks.push(id),
        }
    } else {
        s.picked_tracks = vec![id];
    }
    s.selected_track = ti;
    s.master_selected = false;
    s.clear_selected_clips();
}

impl App {
    /// Delete the tracks picked by their headers (one undoable step). False when none is.
    pub fn delete_picked_tracks(&mut self) -> bool {
        let Some(s) = self.session.as_mut() else { return false };
        if s.picked_tracks.is_empty() {
            return false;
        }
        let picked = std::mem::take(&mut s.picked_tracks);
        // each through `delete_track` (highest place first), which clears what pointed at a
        // bus that goes; `retain` left sends and outputs pointing at nothing (ISSUES.md #425)
        let mut at: Vec<usize> = s.tracks.iter().enumerate().filter(|(_, t)| picked.contains(&t.id)).map(|(i, _)| i).collect();
        at.sort_unstable_by(|a, b| b.cmp(a));
        let mut gone = 0;
        for i in at {
            if s.delete_track(i).is_some() {
                gone += 1;
            }
        }
        if gone == 0 {
            return false;
        }
        s.selected_track = s.selected_track.min(s.tracks.len().saturating_sub(1));
        s.clear_selected_clips();
        self.forget_track_windows();
        self.session_push(if gone == 1 { "Delete Track" } else { "Delete Tracks" });
        self.status = format!("Deleted {gone} track{}", if gone == 1 { "" } else { "s" });
        true
    }
}

/// A slipped clip's new source offset: the audio moves by the drag (`delta` timeline seconds,
/// so `delta x speed` source seconds), and the clip's `len x speed` source seconds stay inside
/// its file (`file_len`). The stretch was left out: a stretched clip slipped past its file's
/// end, or not at all (ISSUES.md #554).
pub fn slip_offset(orig_offset: f64, delta: f64, len: f64, speed: f64, file_len: f64) -> f64 {
    let speed = if speed.is_finite() && speed > 0.0 { speed } else { 1.0 };
    let maxo = (file_len - len * speed).max(0.0);
    let o = orig_offset - delta * speed;
    if o.is_finite() { crate::audio::fit(o, 0.0, if maxo.is_finite() { maxo } else { 0.0 }) } else { orig_offset }
}

/// The narrowest and widest the track headers get.
pub const TRACK_HEADER_MIN_W: f32 = 180.0;
pub const TRACK_HEADER_MAX_W: f32 = 520.0;

pub fn gain_icon_rect(cr: Rect) -> Rect {
    Rect::from_min_size(pos2(cr.left() + 6.0, cr.bottom() - 14.0), vec2(14.0, 10.0))
}

/// A fade shape after dragging its handle from `y0` to `y`: up bends it up (to +1), down
/// bends it down (to -1); 80 px from plain to the end.
pub fn fade_shape_drag(shape0: f32, y0: f32, y: f32) -> f32 {
    let v = shape0 + (y0 - y) / 80.0;
    crate::audio::fit_or(v, -1.0, 1.0, 0.0)
}

/// A clip's gain after dragging its volume icon from `y0` to `y`: a tenth of a dB per pixel,
/// up is louder, from -96 dB to +24 dB.
pub fn clip_gain_drag(db0: f32, y0: f32, y: f32) -> f32 {
    let v = ((db0 + (y0 - y) * 0.1) * 10.0).round() / 10.0;
    crate::audio::fit_or(v, -96.0, 24.0, db0)
}

/// One click on a clip. Where the black mouse tool grabs — anywhere with the Move tool,
/// or any tool over a clip's top bar, the one grab zone every tool shares — Shift+click
/// selects every clip of the clicked clip's row and Ctrl+click toggles just that clip.
/// Elsewhere the tool keeps its own click, which selects the clip alone.
fn pick_clip(s: &mut crate::session::Session, id: u64, grab: bool, shift: bool, ctrl: bool) {
    if grab && shift {
        s.select_row_clips(id);
    } else {
        s.select_clips(id, grab && ctrl);
    }
}

/// The rect a clip's volume/pan keyframes are interactive in: the clip's full extent within
/// the track area, so keyframes at the clip's edges stay grabbable even when the clip is
/// scrolled so the edge is at or behind the visible clip area.
pub fn key_clip(cr: Rect, tracks_rect: Rect) -> Rect {
    cr.intersect(tracks_rect)
}

/// Whether the pointer is on a clip's left edge handle: within the usual 7px of the clip's
/// left edge, or — when the clip is scrolled so the edge is behind the visible area — within
/// 7px of the visible boundary, so the clip's length stays trimmable there.
pub fn on_left_edge(r: Rect, lanes: Rect, pp: Pos2) -> bool {
    (pp.x - r.left() < 7.0) || (lanes.left() - r.left() > 0.0 && pp.x < lanes.left() + 7.0)
}

/// A pan position as text: L or R and the percentage, or `centre` in the middle.
fn pan_text(pan: f32, centre: &str) -> String {
    if pan.abs() < 0.005 {
        centre.to_string()
    } else if pan < 0.0 {
        format!("L{:.0}", -pan * 100.0)
    } else {
        format!("R{:.0}", pan * 100.0)
    }
}

/// The height of a clip's header strip (its name), above its body.
const CLIP_HEADER: f32 = 15.0;

/// A clip rectangle's body: what lies under its header.
fn clip_body(r: Rect) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.top() + CLIP_HEADER), r.max)
}

/// The body of clip `id`'s rectangle among `hits` (rectangle, clip id, track).
fn hit_body(hits: &[(Rect, u64, usize)], id: u64) -> Option<Rect> {
    hit_rect(hits, id).map(clip_body)
}

/// Clip `id`'s rectangle among `hits`.
fn hit_rect(hits: &[(Rect, u64, usize)], id: u64) -> Option<Rect> {
    hits.iter().find(|h| h.1 == id).map(|h| h.0)
}

/// The order clips are tried under the pointer `pp`: the clips containing it first, then those
/// it is only near (within a clip's reach past its edges); topmost first in each. Where two
/// clips touch, the pointer just inside one clip takes that clip's edge, not its neighbour's.
pub fn hit_order(hits: &[(Rect, u64, usize)], pp: Pos2) -> Vec<usize> {
    let inside = (0..hits.len()).rev().filter(|&i| hits[i].0.contains(pp));
    let near = (0..hits.len()).rev().filter(|&i| !hits[i].0.contains(pp));
    inside.chain(near).collect()
}

/// Which trim edge of clip `r` the pointer takes: `Some(false)` left, `Some(true)` right.
/// On a clip so narrow that both edges reach the pointer, the nearer edge (as drawn: an edge
/// past the lanes is at the lanes' edge) wins; the left one used to win every time.
pub fn edge_at(r: Rect, lanes: Rect, pp: Pos2) -> Option<bool> {
    match (on_left_edge(r, lanes, pp), on_right_edge(r, lanes, pp)) {
        (true, true) => {
            let (l, rr) = (r.left().max(lanes.left()), r.right().min(lanes.right()));
            Some((pp.x - l).abs() > (rr - pp.x).abs())
        }
        (true, false) => Some(false),
        (false, true) => Some(true),
        (false, false) => None,
    }
}

/// A trim bracket on clip `r`'s edge, enclosing the clip: "[" on the left edge, "]" on the
/// right (`right`). An edge past the visible lanes is drawn where its handle is, at the lanes'
/// edge.
pub fn paint_trim_bracket(p: &egui::Painter, r: Rect, lanes: Rect, right: bool, col: Color32) {
    let (x, dir) = if right {
        (r.right().min(lanes.right()) - 1.5, -1.0)
    } else {
        (r.left().max(lanes.left()) + 1.5, 1.0)
    };
    let (top, bot) = (r.top() + 1.5, r.bottom() - 1.5);
    let arm = 7.0f32.min(r.width() * 0.5) * dir;
    let pts = vec![pos2(x + arm, top), pos2(x, top), pos2(x, bot), pos2(x + arm, bot)];
    // a dark outline keeps it readable on any clip colour
    p.add(egui::Shape::line(pts.clone(), Stroke::new(4.5, Color32::from_black_alpha(150))));
    p.add(egui::Shape::line(pts, Stroke::new(2.5, col)));
}

/// Same for the right edge: when the clip extends past the visible right edge, its edge
/// handle stays reachable at the boundary.
pub fn on_right_edge(r: Rect, lanes: Rect, pp: Pos2) -> bool {
    (r.right() - pp.x < 7.0) || (r.right() - lanes.right() > 0.0 && pp.x > lanes.right() - 7.0)
}

/// Height of a clip-volume envelope point, on the original's scale: the clip's own level sits
/// 65% of the way up, the top is +6 dB and the bottom is silence (the same scale the session
/// files store, so lines look where the original draws them). Automation lanes in dB use the
/// same scale (0 dB at 65 % of the height, +6 dB at the top, silence at the bottom), as the
/// original's lanes do.
pub fn env_y(body: Rect, db: f32) -> f32 {
    let n = crate::sesx::env_key_value(db) as f32;
    body.bottom() - 3.0 - n * (body.height() - 6.0).max(1.0)
}

/// Pan envelope: centre line = centre, left (-1) up, right (+1) down.
pub fn pan_y(body: Rect, p: f32) -> f32 {
    body.center().y + p.clamp(-1.0, 1.0) * (body.height() * 0.5 - 3.0).max(1.0)
}

pub fn pan_at(body: Rect, y: f32) -> f32 {
    ((y - body.center().y) / (body.height() * 0.5 - 3.0).max(1.0)).clamp(-1.0, 1.0)
}

/// A keyframe on clip `c`'s pan line (`pan`) or volume line where it was clicked: at session
/// time `t` (kept within the clip), `y` in its drawn body. The new keyframe's place.
fn insert_line_key(c: &mut crate::session::Clip, pan: bool, t: f64, body: Rect, y: f32) -> usize {
    let rel = (t - c.start).clamp(0.0, c.len.max(0.0));
    if pan {
        curves::insert_key(&mut c.pan_env, &mut c.curves.pan_h, rel, pan_at(body, y))
    } else {
        let d = env_db_at(body, y) - c.gain_db;
        curves::insert_key(&mut c.env, &mut c.curves.env_h, rel, d)
    }
}

pub fn env_db_at(body: Rect, y: f32) -> f32 {
    let n = ((body.bottom() - 3.0 - y) / (body.height() - 6.0).max(1.0)).clamp(0.0, 1.0);
    ((crate::sesx::env_key_db(n as f64) * 10.0).round() / 10.0).clamp(-96.0, 6.1)
}

/// Clip volume line colour and pan line colour (the original's yellow and blue).
pub const VOL_COL: Color32 = Color32::from_rgb(235, 205, 60);
/// The pan lane: the theme's value blue (ISSUES.md #318).
pub fn pan_col() -> Color32 {
    crate::theme::info()
}

/// Screen points of an envelope's line across `r` (curves followed), held flat at both ends.
fn env_line(
    env: &[(f64, f32)],
    hs: &[curves::Handles],
    x_of: &dyn Fn(f64) -> f32,
    y_of: &dyn Fn(f32) -> f32,
    left: f32,
    right: f32,
    empty: f32,
) -> Vec<egui::Pos2> {
    let pts = curves::polyline(env, hs, false, 24);
    let first = pts.first().map(|p| p.1).unwrap_or(empty);
    let last = pts.last().map(|p| p.1).unwrap_or(empty);
    let mut out = vec![pos2(left, y_of(first))];
    for (t, v) in &pts {
        let x = x_of(*t);
        if x < left - 2000.0 || x > right + 2000.0 {
            continue;
        }
        out.push(pos2(x, y_of(*v)));
    }
    out.push(pos2(right, y_of(last)));
    out
}

/// Distance from `p` to a polyline.
fn dist_to_line(pts: &[egui::Pos2], p: egui::Pos2) -> f32 {
    let mut best = f32::MAX;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let l2 = ab.length_sq();
        let u = if l2 > 1e-6 {
            ((p - a).dot(ab) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        best = best.min((a + ab * u).distance(p));
    }
    best
}

/// The little disclosure chevron left of the automation-mode selector: closed points right,
/// open points down. Unlike a static label it can be clicked and has a tooltip.
fn automation_disclosure(ui: &mut egui::Ui, open: bool, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(16.0, 18.0), Sense::click());
    let col = if resp.hovered() {
        Color32::WHITE
    } else {
        theme::text_dim()
    };
    let p = ui.painter();
    let c = r.center();
    let st = Stroke::new(1.4, col);
    if open {
        // the open (down) chevron is as wide as the closed one is tall, and starts where the
        // closed one does, so it never reaches into the track's colour strip on the left
        let cx = c.x + 0.5;
        p.line_segment([pos2(cx - 4.0, c.y - 2.0), pos2(cx, c.y + 2.0)], st);
        p.line_segment([pos2(cx + 4.0, c.y - 2.0), pos2(cx, c.y + 2.0)], st);
    } else {
        p.line_segment([pos2(c.x - 2.0, c.y - 5.0), pos2(c.x + 3.0, c.y)], st);
        p.line_segment([pos2(c.x - 2.0, c.y + 5.0), pos2(c.x + 3.0, c.y)], st);
    }
    resp.on_hover_text(tip)
}

/// Draw one envelope of an automation lane (its keyframes come from the keyframe layer).
/// Returns the line's screen points, for clicking on it.
#[allow(clippy::too_many_arguments)]
fn paint_auto_env(
    p: &egui::Painter,
    r: Rect,
    env: &[(f64, f32)],
    hs: &[curves::Handles],
    x_of: &dyn Fn(f64) -> f32,
    pan: bool,
    editing: bool,
    read: bool,
) -> Vec<egui::Pos2> {
    if !r.is_positive() {
        return vec![];
    }
    let base = if pan { pan_col() } else { VOL_COL };
    let col = if !read {
        crate::theme::gray(120)
    } else if editing {
        base
    } else {
        base.gamma_multiply(0.45)
    };
    let y_of = |v: f32| if pan { pan_y(r, v) } else { env_y(r, v) };
    let pts = env_line(env, hs, x_of, &y_of, r.left(), r.right(), 0.0);
    p.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(if editing { 1.5 } else { 1.0 }, col),
    ));
    pts
}

/// The open automation lane's background and its 0 dB / centre guide.
fn paint_lane_bg(p: &egui::Painter, r: Rect) {
    if !r.is_positive() {
        return;
    }
    p.rect_filled(r, 0.0, theme::auto_lane());
    p.line_segment(
        [r.left_top(), r.right_top()],
        Stroke::new(1.0, crate::theme::gray(20)),
    );
}

/// Add a shaping point on a clip's fade curve where it was clicked; returns its index.
fn fade_point_at(
    s: &mut crate::session::Session,
    eff: &std::collections::HashMap<u64, (f64, f64, bool, bool)>,
    id: u64,
    out: bool,
    t: f64,
    pp: egui::Pos2,
    hits: &[(Rect, u64, usize)],
) -> Option<usize> {
    let r = hit_rect(hits, id)?;
    let body_top = r.top() + CLIP_HEADER;
    let (efin, efout, _, _) = eff.get(&id).copied()?;
    let c = s.clip_mut(id)?;
    let (len, x) = if out {
        (efout, (c.end() - t) / efout.max(1e-9))
    } else {
        (efin, (t - c.start) / efin.max(1e-9))
    };
    if len <= 0.0 {
        return None;
    }
    let x = x.clamp(0.02, 0.98);
    let g = ((r.bottom() - pp.y) / (r.bottom() - body_top).max(1.0)).clamp(0.0, 1.0);
    let (pts, hs) = if out {
        (&mut c.curves.fout_pts, &mut c.curves.fout_h)
    } else {
        (&mut c.curves.fin_pts, &mut c.curves.fin_h)
    };
    Some(curves::insert_key(pts, hs, x, g))
}

fn clip_colors(c: [u8; 3]) -> (Color32, Color32, Color32) {
    let [r, g, b] = c;
    let bg = Color32::from_rgb(
        (r as f32 * 0.32) as u8,
        (g as f32 * 0.32) as u8,
        (b as f32 * 0.32) as u8,
    );
    let head = Color32::from_rgb(
        (r as f32 * 0.6) as u8,
        (g as f32 * 0.6) as u8,
        (b as f32 * 0.6) as u8,
    );
    let wave = Color32::from_rgb(
        r.saturating_add(60),
        g.saturating_add(60),
        b.saturating_add(60),
    );
    (bg, head, wave)
}

#[derive(Clone, Copy, PartialEq)]
enum HeadGlyph {
    Io,
    Fx,
    Sends,
    Eq,
    Metronome,
    Stretch,
    AutoScroll,
}

/// A toolbar toggle at a chosen size (the corner panel's rows are shorter than the old strip).
fn head_tool_sized(
    ui: &mut egui::Ui,
    g: HeadGlyph,
    on: bool,
    tip: &str,
    size: egui::Vec2,
    icon: f32,
) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    // every button has its own face (not the layers behind it)
    let bg = theme::control_fill(on, theme::selected(), &resp, true);
    p.rect_filled(r.shrink2(vec2(0.5, 0.0)), theme::ROUND as f32, bg);
    let col = if on || resp.hovered() {
        theme::strong()
    } else {
        theme::text()
    };
    let c = r.center();
    let ir = Rect::from_center_size(c, vec2(icon, icon));
    let def = match g {
        HeadGlyph::Fx => {
            p.text(
                c,
                egui::Align2::CENTER_CENTER,
                "fx",
                FontId::new(icon + 1.0, egui::FontFamily::Proportional),
                col,
            );
            None
        }
        HeadGlyph::Io => Some(&crate::lucide::IO),
        HeadGlyph::Sends => Some(&crate::lucide::SENDS),
        HeadGlyph::Eq => Some(&crate::lucide::EQ),
        HeadGlyph::Metronome => Some(&crate::lucide::METRONOME),
        HeadGlyph::Stretch => Some(&crate::lucide::STRETCH),
        HeadGlyph::AutoScroll => Some(&crate::lucide::AUTOSCROLL),
    };
    if let Some(d) = def {
        crate::lucide::draw(p, ir, d, col);
    }
    resp.on_hover_text(tip)
}

/// The snapping split button, in the same design style as the other drop-down controls: one
/// rounded face, the magnet on the left (toggles snapping) and a small arrow on the right
/// (opens the snapping-targets dropdown). Returns the magnet's and the arrow's responses.
fn snap_split_button(
    ui: &mut egui::Ui,
    on: bool,
    open: bool,
    snap_tip: &str,
    menu_tip: &str,
) -> (egui::Response, egui::Response) {
    let size = vec2(24.0, 22.0);
    let (r, hov) = ui.allocate_exact_size(size, egui::Sense::hover());
    let hover = hov.hovered();
    let menu_zone_w = 9.0;
    let toggle_r = Rect::from_min_max(r.min, pos2(r.right() - menu_zone_w, r.bottom()));
    let menu_r = Rect::from_min_max(pos2(r.right() - menu_zone_w, r.top()), r.max);
    let toggle = ui.interact(toggle_r, ui.scope_id().with("snap_toggle"), egui::Sense::click());
    let menu = ui.interact(menu_r, ui.scope_id().with("snap_menu"), egui::Sense::click());
    let p = ui.painter();
    // the same face the other corner buttons use (on state tinted, hover and press shown)
    let bg = if on {
        theme::selected()
    } else if toggle.is_pointer_button_down_on() || menu.is_pointer_button_down_on() {
        theme::pressed()
    } else if hover {
        theme::hover()
    } else {
        theme::control()
    };
    p.rect_filled(r.shrink2(vec2(0.5, 0.0)), theme::ROUND as f32, bg);
    let col = if on || hover {
        theme::strong()
    } else {
        theme::text()
    };
    let ir = Rect::from_center_size(pos2(toggle_r.center().x, r.center().y), vec2(12.0, 12.0));
    crate::lucide::draw(p, ir, &crate::lucide::MAGNET, col);
    let chev = Rect::from_center_size(
        pos2(r.right() - menu_zone_w * 0.5, r.center().y + 1.0),
        vec2(6.0, 6.0),
    );
    crate::lucide::draw(
        p,
        chev,
        &crate::lucide::CHEVRON_DOWN,
        if open { theme::strong() } else { col },
    );
    (
        toggle.on_hover_text(snap_tip),
        menu.on_hover_text(menu_tip),
    )
}

/// Where a clip header's texts go: the right-hand items (their widths, rightmost first) end at
/// `right` and go leftwards with a gap, each kept only while at least `min_name` points stay
/// for the name from `name_x`. Returns where each kept item ends (None: left out) and the width
/// left for the name.
pub fn header_layout(name_x: f32, right: f32, items: &[f32], min_name: f32) -> (Vec<Option<f32>>, f32) {
    const GAP: f32 = 6.0;
    let mut x = right;
    let mut out = vec![];
    let mut full = false;
    for w in items {
        if !full && x - w - GAP >= name_x + min_name {
            out.push(Some(x));
            x -= w + GAP;
        } else {
            // once one does not fit, the rest stay out too (they are further left)
            full = true;
            out.push(None);
        }
    }
    (out, (x - GAP - name_x).max(0.0))
}

/// `text` as it fits in `max_w` points: whole, or cut with "…"; None when not even one letter
/// and the "…" fit.
pub fn fit_end(p: &egui::Painter, text: &str, font: FontId, max_w: f32) -> Option<String> {
    // remembered per name, font size and width (to half a point): every clip header with a long
    // name laid it out about log2(length) + 2 times on every repaint (ISSUES #479)
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    // (and the interface zoom: a width in points lays out differently at another zoom)
    p.ctx().pixels_per_point().to_bits().hash(&mut h);
    let key = (h.finish(), font.size.to_bits(), (max_w * 2.0).round() as i64);
    let id = egui::Id::unique("ac_fit_end_cache");
    // looked up in place: `get_temp` copied the whole map (up to 512 names) on every call, for
    // every clip header on every repaint (ISSUES #775)
    if let Some(hit) = p.ctx().data_mut(|d| d.get_temp_mut_or_default::<FitCache>(id).0.get(&key).cloned()) {
        return hit;
    }
    let fitted = fit_end_uncached(p, text, font, max_w);
    p.ctx().data_mut(|d| {
        let c = d.get_temp_mut_or_default::<FitCache>(id);
        if c.0.len() >= 512 {
            c.0.clear();
        }
        c.0.insert(key, fitted.clone());
    });
    fitted
}

/// `fit_end`'s answers by (name's hash, font size, width in half points).
#[derive(Default)]
struct FitCache(std::collections::HashMap<(u64, u32, i64), Option<String>>);

// egui's store asks for Clone; a copy is counted in the tests (ISSUES #775)
impl Clone for FitCache {
    fn clone(&self) -> Self {
        #[cfg(test)]
        FIT_CACHE_COPIES.with(|c| c.set(c.get() + 1));
        FitCache(self.0.clone())
    }
}

#[cfg(test)]
thread_local! {
    /// Names laid out by `fit_end` on this thread (the tests count them).
    pub static FIT_LAYOUTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Copies of `fit_end`'s cache made on this thread (the tests count them).
    pub static FIT_CACHE_COPIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn fit_end_uncached(p: &egui::Painter, text: &str, font: FontId, max_w: f32) -> Option<String> {
    let width = |t: &str| {
        #[cfg(test)]
        FIT_LAYOUTS.with(|c| c.set(c.get() + 1));
        p.layout_no_wrap(t.to_owned(), font.clone(), Color32::WHITE).size().x
    };
    if width(text) <= max_w {
        return Some(text.to_owned());
    }
    let chars: Vec<char> = text.chars().collect();
    // the longest start that fits with the "…" (found by halving: long names are common)
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = chars[..mid].iter().collect::<String>() + "\u{2026}";
        if width(&t) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    // a start of only spaces (" X long name" with room for one letter) is no letter: the name
    // doesn't fit, rather than showing a bare "…" (ISSUES #478)
    let start = chars[..lo].iter().collect::<String>();
    let start = start.trim_end();
    (!start.trim_start().is_empty()).then(|| start.to_owned() + "\u{2026}")
}

/// Width of the coloured strip at the left of each track header.
pub const COLOR_STRIP_W: f32 = 10.0;

/// Mute lights the theme's green, Solo its yellow (ISSUES.md #318).
pub fn mute_on() -> Color32 {
    crate::theme::success()
}
pub fn solo_on() -> Color32 {
    crate::theme::warn()
}

/// Dim small text in a header.
fn ui_dim(ui: &mut egui::Ui, t: &str) {
    crate::cw::text_as(ui, t, crate::cw::Look::new().caption().muted());
}

/// The small icon left of a track's name: click to fold the track to one row (or back).
fn minimize_button(ui: &mut egui::Ui, minimized: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(16.0, 18.0), Sense::click_and_drag());
    let col = if resp.hovered() {
        Color32::WHITE
    } else {
        theme::text_dim()
    };
    let p = ui.painter();
    // three short waves
    for k in 0..3 {
        let x = r.left() + 2.0 + k as f32 * 4.0;
        let c = r.center().y;
        p.line_segment([pos2(x, c - 3.0), pos2(x + 2.0, c)], Stroke::new(1.2, col));
        p.line_segment([pos2(x + 2.0, c), pos2(x, c + 3.0)], Stroke::new(1.2, col));
    }
    resp.on_hover_text(if minimized {
        "Restore the track"
    } else {
        "Minimize the track"
    })
}

/// A track group's fold arrow: pointing right when folded, down when open.
fn fold_arrow(ui: &mut egui::Ui, folded: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(16.0, 18.0), Sense::click());
    let col = if resp.hovered() { Color32::WHITE } else { theme::text_dim() };
    let c = r.center();
    let pts = if folded {
        vec![pos2(c.x - 3.0, c.y - 5.0), pos2(c.x + 4.0, c.y), pos2(c.x - 3.0, c.y + 5.0)]
    } else {
        vec![pos2(c.x - 5.0, c.y - 3.0), pos2(c.x + 5.0, c.y - 3.0), pos2(c.x, c.y + 4.0)]
    };
    ui.painter().add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
    resp.on_hover_text(if folded {
        "Open the group (Alt+click: every group)"
    } else {
        "Fold the group into this row (Alt+click: every group)"
    })
}

/// Automation mode menu in the original's order (Off, Read, Write, Latch, Touch).
pub fn automation_combo(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    mode: &mut u8,
) -> bool {
    let names = crate::session::AUTOMATION_MODES;
    let cur = names.get(*mode as usize).copied().unwrap_or("Read");
    let mut changed = false;
    // each track's picker keeps its own identity (every track can show "Read")
    let w = (ui.available_width() - 4.0).max(40.0);
    ui.push_id(id, |ui| crate::cmenu::combo(ui, w, (cur).to_string(), |ui| {
            for i in [0usize, 1, 4, 2, 3] {
                if crate::cmenu::radio(ui, true, *mode as usize == i, &*(names[i]), "").clicked() {
                    *mode = i as u8;
                    changed = true;
                }
            }
         }));
    changed
}

/// The Track EQ's response, small, for the EQ header view.
pub(crate) fn mini_eq(
    p: &egui::Painter,
    r: Rect,
    bands: &[crate::dsp::EqBand],
    master: f32,
    on: bool,
    rate: f32,
) {
    // the curve the Track EQ plays with
    let eq = crate::dsp::Effect::ParametricEq { bands: bands.to_vec(), master_db: master };
    let Some(response) = crate::fxcraft::response(&eq, rate, false) else {
        return;
    };
    let (lo, hi) = (20f32.ln(), (rate * 0.5).min(22000.0).ln());
    let pts: Vec<egui::Pos2> = (0..=(r.width() as usize).max(2))
        .map(|i| {
            let x = r.left() + i as f32;
            let f = (lo + (i as f32 / r.width().max(1.0)) * (hi - lo)).exp();
            let d = response(f).clamp(-15.0, 15.0);
            pos2(x, r.center().y - d / 15.0 * r.height() * 0.5)
        })
        .collect();
    p.add(egui::Shape::line(
        pts,
        Stroke::new(
            1.2,
            if on {
                Color32::from_rgb(92, 112, 255)
            } else {
                crate::theme::gray(150)
            },
        ),
    ));
}

/// Small square toggle with a letter (M / S / R).
/// The power toggle's "letter": `letter_toggle` paints the power icon for it.
const POWER: &str = "\u{23fb}";

fn letter_toggle(
    ui: &mut egui::Ui,
    on: &mut bool,
    letter: &str,
    on_col: Color32,
    tip: &str,
) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 18.0), Sense::click());
    let enabled = ui.is_enabled();
    let bg = if !enabled {
        theme::own_or(crate::theme::gray(40), theme::panel())
    } else if *on {
        on_col
    } else if resp.hovered() {
        theme::own_or(crate::theme::gray(70), theme::hover())
    } else {
        theme::own_or(crate::theme::gray(52), theme::control())
    };
    ui.painter().rect_filled(r, theme::ROUND as f32, bg);
    let fg = if !enabled {
        theme::own_or(
            crate::theme::gray(80),
            theme::text_dim().gamma_multiply(0.6),
        )
    } else if *on {
        Color32::BLACK
    } else {
        theme::text()
    };
    if letter == POWER {
        // no interface face has the power symbol: the painted icon the racks use
        theme::paint_icon(ui.painter(), r.shrink2(vec2(4.0, 3.0)), theme::Icon::Power, fg);
    } else {
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, letter, FontId::proportional(11.0), fg);
    }
    if !enabled {
        resp.on_disabled_hover_text(format!("{tip}: choose an input first"));
        return false;
    }
    let clicked = resp.clicked();
    if clicked {
        *on = !*on;
    }
    resp.on_hover_text(tip);
    clicked
}

#[derive(Clone, Copy)]
enum Glyph {
    Volume,
    Pan,
}

/// The small volume (rising bars) and pan (bars both ways) marks in front of the track knobs.
fn small_glyph(ui: &mut egui::Ui, g: Glyph) {
    let (r, _) = ui.allocate_exact_size(vec2(14.0, 18.0), Sense::hover());
    let p = ui.painter();
    let col = theme::text_dim();
    let base = r.center().y + 5.0;
    match g {
        Glyph::Volume => {
            for i in 0..5 {
                let x = r.left() + 1.0 + i as f32 * 2.6;
                let h = 2.0 + i as f32 * 2.0;
                p.line_segment([pos2(x, base), pos2(x, base - h)], Stroke::new(1.0, col));
            }
        }
        Glyph::Pan => {
            for i in 0..5 {
                let x = r.left() + 1.0 + i as f32 * 2.6;
                let h = 2.0 + (i as f32 - 2.0).abs() * 3.0;
                p.line_segment([pos2(x, base), pos2(x, base - h)], Stroke::new(1.0, col));
            }
        }
    }
}

/// How much slower a drag follows the mouse while Ctrl is held (precision dragging).
pub const FINE_DRAG: f32 = 0.2;

impl App {
    /// The pointer a drag follows: the real one, or with Ctrl held one that moves at
    /// [`FINE_DRAG`] of the mouse's speed. Switching Ctrl during a drag never jumps: only the
    /// mouse's movement from then on is slowed.
    pub fn fine_pos(&mut self, real: egui::Pos2, ctrl: bool) -> egui::Pos2 {
        // a new drag starts from where the button went down, so the few pixels before the drag
        // was recognised are slowed too
        let (last, virt) = self.multi_drag.fine.unwrap_or_else(|| {
            let o = self.multi_drag.press_origin.unwrap_or(real);
            (o, o)
        });
        let k = if ctrl { FINE_DRAG } else { 1.0 };
        let virt = virt + (real - last) * k;
        self.multi_drag.fine = Some((real, virt));
        virt
    }

    fn vertical_navigator(
        &mut self,
        ui: &mut egui::Ui,
        p: &egui::Painter,
        r: Rect,
        view_h: f32,
        total_h: f32,
    ) {
        p.rect_filled(r, 0.0, crate::theme::gray(24));
        let Some(s) = self.session.as_ref() else {
            return;
        };
        let total_h = total_h.max(1.0);
        let inner = r.shrink2(vec2(2.0, 2.0));
        let scale = inner.height() / total_h.max(view_h);
        // miniature: one bar per row (group headers too) in its colour
        let lay = crate::tgroups::rows(s);
        for r in lay.rows.iter().filter(|r| r.h > 0.0) {
            let col = match r.kind {
                crate::tgroups::RowKind::Group(gi) => s.track_groups.get(gi).map(|g| g.color).unwrap_or([128; 3]),
                crate::tgroups::RowKind::Track(ti) => s.tracks.get(ti).map(|t| t.color).unwrap_or([128; 3]),
            };
            let (_, head, _) = clip_colors(col);
            let (y, h) = (inner.top() + r.top * scale, r.h * scale);
            p.rect_filled(
                Rect::from_min_size(
                    pos2(inner.left() + 3.0, y + 0.5),
                    vec2(inner.width() - 6.0, (h - 1.0).max(1.0)),
                ),
                0.0,
                head.gamma_multiply(0.6),
            );
        }
        let win_top = inner.top() + self.multi_drag.scroll_y * scale;
        let win = Rect::from_min_max(
            pos2(inner.left(), win_top),
            pos2(
                inner.right(),
                (win_top + view_h * scale)
                    .min(inner.bottom())
                    .max(win_top + 8.0),
            ),
        );
        p.rect_filled(win, 0.0, crate::theme::gray_a(255, 16));
        p.rect_stroke(
            win,
            0.0,
            Stroke::new(1.0, crate::theme::gray(170)),
            egui::StrokeKind::Inside,
        );
        for gy in [win.top() + 2.5, win.bottom() - 2.5] {
            p.rect_filled(
                Rect::from_center_size(pos2(win.center().x, gy), vec2(win.width() - 6.0, 3.0)),
                0.0,
                crate::theme::gray(190),
            );
        }
        let resp = ui.interact(r, ui.scope_id().with("vnav"), Sense::click_and_drag());
        let near = |y: f32| -> Option<bool> {
            if (y - win.top()).abs() < 5.0 {
                Some(false)
            } else if (y - win.bottom()).abs() < 5.0 {
                Some(true)
            } else {
                None
            }
        };
        let mut height_k = 1.0f32;
        if let Some(hp) = resp.hover_pos() {
            if near(hp.y).is_some()
                || matches!(self.multi_drag.drag, MDrag::VNavTop | MDrag::VNavBot)
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            let sy = ui.input(|i| i.smooth_scroll_delta.y);
            if sy.abs() > 0.1 {
                height_k = (1.0025f32).powf(sy);
            }
        }
        if resp.drag_started() {
            let o = ui.input(|i| i.pointer.press_origin()).unwrap_or(r.center());
            self.multi_drag.drag = match near(o.y) {
                Some(false) => MDrag::VNavTop,
                Some(true) => MDrag::VNavBot,
                None => MDrag::VNav {
                    grab: if o.y >= win.top() && o.y <= win.bottom() {
                        o.y - win.top()
                    } else {
                        win.height() / 2.0
                    },
                },
            };
        }
        if resp.dragged() {
            let dy = resp.drag_delta().y;
            if let Some(pp) = resp.interact_pointer_pos() {
                match self.multi_drag.drag {
                    MDrag::VNav { grab } => {
                        self.multi_drag.scroll_y =
                            ((pp.y - grab - inner.top()) / scale.max(1e-6)).max(0.0)
                    }
                    // a taller window shows more tracks, so they get shorter
                    MDrag::VNavBot => height_k = win.height() / (win.height() + dy).max(8.0),
                    MDrag::VNavTop => height_k = win.height() / (win.height() - dy).max(8.0),
                    _ => {}
                }
            }
        }
        if resp.clicked()
            && let Some(pp) = resp.interact_pointer_pos() {
                self.multi_drag.scroll_y =
                    ((pp.y - inner.top()) / scale.max(1e-6) - view_h / 2.0).max(0.0);
            }
        // which edge of the visible window stays put while the tracks change height: the bottom
        // when the top grip is dragged (so it stretches upward), the top for the bottom grip and
        // for the wheel (what the view shows at its top stays there)
        let anchor = match self.multi_drag.drag {
            MDrag::VNavTop => 1.0,
            _ => 0.0,
        };
        if resp.drag_stopped() {
            self.multi_drag.drag = MDrag::None;
        }
        if resp.double_clicked() {
            // fit every track in the view
            if let Some(s) = self.session.as_mut() {
                // the open tracks on screen grow or shrink; the rest of the rows (group headers,
                // minimized tracks, lanes) and the tracks off screen keep their height
                let mut open = s.on_screen_tracks();
                open.retain(|&i| !s.tracks[i].minimized);
                let open_h: f32 = open.iter().map(|&i| s.tracks[i].height).sum();
                let fixed = (crate::tgroups::rows(s).total - open_h).max(0.0);
                let k = ((view_h - fixed).max(40.0) / open_h.max(1.0)).max(0.01);
                for i in open {
                    let t = &mut s.tracks[i];
                    t.height = (t.height * k).clamp(40.0, 600.0);
                }
            }
            self.keep_heights_out_of_undo();
            self.multi_drag.scroll_y = 0.0;
            height_k = 1.0;
        }
        if (height_k - 1.0).abs() > 1e-4 {
            // the part of the tracks at the anchor stays put on screen (worked out from the rows
            // themselves: clamped heights and minimized tracks do not scale with the factor)
            self.resize_tracks_keeping(view_h * anchor, |s| {
                for t in s.tracks.iter_mut() {
                    t.height = (t.height * height_k).clamp(40.0, 600.0);
                }
            });
            // the navigator's grips and wheel only change the view: never an undo step
            self.keep_heights_out_of_undo();
        }
        resp.on_hover_text("Drag to scroll the tracks; drag the top or bottom grip, or use the wheel here, to resize them; double-click to fit all tracks");
    }

    /// Close the Track EQ window: an undo step only for a change made in it; with none, pushing
    /// renamed the last step, and Undo then undid that (ISSUES.md #559).
    pub fn close_track_eq(&mut self) {
        self.track_eq_window = None;
        if std::mem::take(&mut self.extra.track_eq_changed) && self.session_unrecorded() {
            self.session_push("Track EQ");
        }
    }

    /// Whether the session differs from the undo step shown: an EQ change already recorded (on
    /// the mouse's release) needs no step of its own; pushed anyway, it renamed the step in front
    /// (a later Move Clip) or cut off Redo (ISSUES.md #612).
    pub(crate) fn session_unrecorded(&self) -> bool {
        match (self.session.as_ref(), self.session_hist.get(self.session_hist_pos)) {
            (Some(s), Some((_, h))) => s.hist_state() != *h,
            _ => false,
        }
    }

    /// The Track EQ window (pencil in the EQ header view): the parametric EQ of one track.
    pub fn track_eq_windows(&mut self, ctx: &egui::Context) {
        let Some(id) = self.track_eq_window else {
            return;
        };
        let Some(s) = self.session.as_mut() else {
            self.track_eq_window = None;
            self.extra.track_eq_changed = false;
            return;
        };
        let rate = s.rate as f32;
        let Some(t) = s.tracks.iter_mut().find(|t| t.id == id) else {
            self.track_eq_window = None;
            self.extra.track_eq_changed = false;
            return;
        };
        let mut open = true;
        let mut changed = false;
        let eq_title = format!("Track EQ: {}", t.name);
        crate::cw::tool_window(ctx, &eq_title, "track_eq", &mut open, egui::vec2(760.0, 520.0), |ui| {
                if t.eq.is_empty() {
                    t.eq = crate::equi::standard_bands();
                }
                changed |= crate::equi::parametric(ui, &mut t.eq, &mut t.eq_master, rate, false);
                ui.separator();
                ui.horizontal(|ui| {
                    let tip = if t.eq_on {
                        "Track EQ is on (click to bypass)"
                    } else {
                        "Track EQ is off (click to turn on)"
                    };
                    if letter_toggle(ui, &mut t.eq_on, "\u{23fb}", theme::power_on(), tip) {
                        changed = true;
                    }
                    crate::cw::text_as(ui, format!("Track: {}", t.name), crate::cw::Look::new().muted());
                });
            });
        if changed {
            s.touch();
            self.extra.track_eq_changed = true;
        }
        if !open {
            self.close_track_eq();
        }
    }

    /// Recording inputs offered on the track headers.
    /// The inputs a track can record from: every pair and every single input the input
    /// device has ("Stereo In 3/4", "Mono In 5").
    pub fn input_choices(&self) -> Vec<String> {
        let n = self.engine.input_channel_count().max(1);
        let mut v: Vec<String> = (0..n / 2)
            .map(|p| format!("Stereo In {}/{}", 2 * p + 1, 2 * p + 2))
            .collect();
        v.extend((0..n).map(|c| format!("Mono In {}", c + 1)));
        v
    }

    /// The hardware output pairs a track can go straight to ("Out 3/4").
    pub fn output_pairs(&self) -> Vec<String> {
        let n = self.engine.lock().out_channels.max(2);
        (0..n / 2)
            .map(|p| format!("Out {}/{}", 2 * p + 1, 2 * p + 2))
            .collect()
    }
}

/// Shorten `text` with an ellipsis so it fits `max_w` points in the small button font, so a
/// long input or output name never spills out of the track header.
fn fit_text(ui: &egui::Ui, text: &str, max_w: f32) -> String {
    let font = egui::TextStyle::Small.resolve(ui.style());
    crate::panels::middle_ellipsis(ui.painter(), text, font, max_w.max(20.0))
}

/// Vertical fader in dB, over the track volume range (-60..+15). Returns (changed, released).
fn fader(ui: &mut egui::Ui, rect: Rect, db: &mut f32) -> (bool, bool) {
    let resp = ui.interact(rect, ui.scope_id().with("fader"), Sense::click_and_drag());
    let to_pos = |d: f32| -> f32 {
        let (lo, hi) = (crate::session::TRACK_DB_MIN, crate::session::TRACK_DB_MAX);
        let d = d.clamp(lo, hi);
        // a gentle curve: more resolution near 0 dB
        let t = if d >= -12.0 {
            0.55 + (d + 12.0) / (hi + 12.0) * 0.45
        } else {
            (d - lo) / (-12.0 - lo) * 0.55
        };
        rect.bottom() - 8.0 - t * (rect.height() - 16.0)
    };
    let from_pos = |y: f32| -> f32 {
        let (lo, hi) = (crate::session::TRACK_DB_MIN, crate::session::TRACK_DB_MAX);
        let t = ((rect.bottom() - 8.0 - y) / (rect.height() - 16.0)).clamp(0.0, 1.0);
        if t >= 0.55 {
            -12.0 + (t - 0.55) / 0.45 * (hi + 12.0)
        } else {
            lo + t / 0.55 * (-12.0 - lo)
        }
    };
    let mut changed = false;
    if resp.dragged()
        && let Some(p) = resp.interact_pointer_pos() {
            *db = from_pos(p.y);
            changed = true;
        }
    if resp.double_clicked() {
        *db = 0.0;
        changed = true;
    }
    let p = ui.painter();
    let groove = Rect::from_center_size(
        pos2(rect.center().x, rect.center().y),
        vec2(4.0, rect.height() - 12.0),
    );
    p.rect_filled(groove, 0.0, crate::theme::gray(15));
    for (d, l) in [
        (15.0, "+15"),
        (6.0, "+6"),
        (0.0, "0"),
        (-6.0, "-6"),
        (-12.0, "-12"),
        (-24.0, "-24"),
        (-48.0, "-48"),
    ] {
        let y = to_pos(d);
        p.line_segment(
            [pos2(rect.left() + 2.0, y), pos2(rect.left() + 8.0, y)],
            Stroke::new(1.0, theme::text_dim()),
        );
        p.text(
            pos2(rect.left() - 2.0, y),
            egui::Align2::RIGHT_CENTER,
            l,
            FontId::proportional(8.5),
            theme::text_dim(),
        );
    }
    let y = to_pos(*db);
    let cap = Rect::from_center_size(pos2(rect.center().x, y), vec2(rect.width().min(26.0), 12.0));
    p.rect_filled(
        cap,
        0.0,
        if resp.hovered() || resp.dragged() {
            crate::theme::gray(200)
        } else {
            crate::theme::gray(165)
        },
    );
    p.line_segment(
        [pos2(cap.left() + 2.0, y), pos2(cap.right() - 2.0, y)],
        Stroke::new(1.0, crate::theme::gray(40)),
    );
    (changed, resp.drag_stopped() || resp.double_clicked())
}

impl App {
    /// Keep one kind of selection, whichever was picked last: keyframes picked since the last
    /// check deselect every clip (their track stays the current one), and clips picked since
    /// then (a click, Select All, a menu) drop the keyframes. So a clip and a keyframe never
    /// look selected together, and Delete removes exactly what is highlighted.
    pub(crate) fn keys_take_selection(&mut self) {
        self.forget_unseen_keys();
        let keys_now = self.multi_drag.key_sel.clone();
        let clips_now = self
            .session
            .as_ref()
            .map(|s| (s.selected_clip, s.selected_clips.clone()))
            .unwrap_or_default();
        let gaps_now = self
            .session
            .as_ref()
            .map(|s| s.selected_gaps.clone())
            .unwrap_or_default();
        let keys_changed = keys_now != self.multi_drag.key_sel_seen;
        let clips_changed =
            clips_now != self.multi_drag.clip_sel_seen || gaps_now != self.multi_drag.gap_sel_seen;
        let keys_on = keys_now.target.is_some() && !keys_now.idx.is_empty();
        let clips_on = clips_now.0.is_some() || !clips_now.1.is_empty() || !gaps_now.is_empty();
        if keys_changed && keys_on {
            if let Some(s) = self.session.as_mut() {
                // the keyframe's own track stays the current track, but no clip stays selected
                if let Some(t) = keys_now.target
                    && t.on_clip()
                    && let Some(ti) = t.track_in(s)
                {
                    s.selected_track = ti;
                }
                s.clear_selected_clips();
            }
        } else if clips_changed && clips_on && keys_on {
            self.multi_drag.key_sel.clear();
        }
        self.multi_drag.key_sel_seen = self.multi_drag.key_sel.clone();
        self.multi_drag.clip_sel_seen = self
            .session
            .as_ref()
            .map(|s| (s.selected_clip, s.selected_clips.clone()))
            .unwrap_or_default();
        self.multi_drag.gap_sel_seen = self
            .session
            .as_ref()
            .map(|s| s.selected_gaps.clone())
            .unwrap_or_default();
    }

    /// The Multitrack Tools back in the corner where they were: what the track headers show,
    /// then the global toggles (metronome, stretching, snapping with its target dropdown,
    /// auto-scroll), one row at the size the old tools strip used. The time-format selector
    /// lives in the Selection/View panel. The tools are pinned to the corner as their own top
    /// layer (Order::Middle, not movable), so however tall the tracks grow and wherever they
    /// scroll, nothing on the tracks can cover the buttons or take their clicks;
    /// View > Multitrack Tools hides the tool row again.
    fn multitrack_tools_corner(&mut self, ui: &mut egui::Ui, panel: Rect) {
        let mut open_prefs_multi = false;
        egui::Area::new(egui::Id::unique("multitrack_tools"))
            .order(egui::Order::Middle)
            .movable(false)
            .fixed_pos(panel.min)
            .show(ui.ctx(), |ui| {
                ui.set_width(panel.width());
                if self.show_multitrack_tools {
                    let row = Rect::from_min_max(
                        pos2(panel.left() + 2.0, panel.top() + 5.0),
                        pos2(panel.right() - 2.0, panel.bottom() - 5.0),
                    );
                    let mut r2 = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(row)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    r2.spacing_mut().item_spacing.x = 2.0;
                    let size = vec2(24.0, 22.0);
                    for (m, g, tip) in [
                        (0u8, HeadGlyph::Io, "Inputs/Outputs"),
                        (1, HeadGlyph::Fx, "Effects"),
                        (2, HeadGlyph::Sends, "Sends"),
                        (3, HeadGlyph::Eq, "EQ"),
                    ] {
                        let r = head_tool_sized(&mut r2, g, self.header_view == m, tip, size, 15.0);
                        self.multi_drag.tool_spots.push((m, r.rect));
                        if r.clicked() {
                            self.header_view = m;
                        }
                    }
                    let metro_on = self
                        .session
                        .as_ref()
                        .map(|s| s.metronome.on)
                        .unwrap_or(false);
                    let metro = head_tool_sized(
                        &mut r2,
                        HeadGlyph::Metronome,
                        metro_on,
                        "Toggle Metronome",
                        size,
                        15.0,
                    );
                    self.multi_drag.tool_spots.push((4, metro.rect));
                    if metro.clicked()
                        && let Some(s) = self.session.as_mut() {
                            s.metronome.on = !metro_on;
                            s.touch();
                        }
                    let stretch = head_tool_sized(
                        &mut r2,
                        HeadGlyph::Stretch,
                        self.stretch_mode,
                        "Toggle Global Clip Stretching",
                        size,
                        15.0,
                    );
                    self.multi_drag.tool_spots.push((5, stretch.rect));
                    if stretch.clicked() {
                        self.stretch_mode = !self.stretch_mode;
                    }
                    // Snapping is a split button in the same design style as the other
                    // drop-downs: the magnet side toggles snapping, the small arrow side opens
                    // its target dropdown.
                    let (snap, targets) = snap_split_button(
                        &mut r2,
                        self.snapping,
                        self.snap_menu_open,
                        "Toggle Snapping",
                        "Snapping Targets",
                    );
                    self.multi_drag.tool_spots.push((6, snap.rect));
                    if snap.clicked() {
                        self.snapping = !self.snapping;
                    }
                    self.multi_drag.tool_spots.push((7, targets.rect));
                    // the snap targets hang from the arrow in a craft popover (ISSUES #333): it
                    // stays open while boxes are ticked and closes on the arrow again or a press
                    // anywhere else, and that press still reaches what is under it, so the corner's
                    // tool buttons keep working while it is open (a craft menu would take it)
                    if targets.clicked() {
                        self.snap_menu_open = !self.snap_menu_open;
                    }
                    let mut snap_open = self.snap_menu_open;
                    let mut snap_changed = false;
                    let mut to_prefs = false;
                    {
                        use craft_ui::contract::{Bind, ShowContainer as _};
                        let p = &mut self.prefs;
                        craft_ui::popover::Popover::new("Snap to", Bind::bound(&mut snap_open))
                            .opened_by(&targets)
                            .show(ui, |ui, _| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                crate::cw::text_as(ui, "Snap to", crate::cw::Look::new().caption().muted());
                                for (v, label) in [
                                    (&mut p.snap_time_display, "Time display (ruler marks)"),
                                    (&mut p.snap_clip_starts, "Clip starts"),
                                    (&mut p.snap_clip_ends, "Clip ends"),
                                    (&mut p.marker_snap, "Markers"),
                                    (&mut p.snap_playhead, "Playhead"),
                                    (&mut p.snap_session_start, "Session start"),
                                ] {
                                    snap_changed |= crate::cw::checkbox(ui, v, label).changed();
                                }
                                ui.add_space(4.0);
                                if crate::cw::button(ui, "Snapping Preferences...").clicked() {
                                    to_prefs = true;
                                }
                            });
                    }
                    if to_prefs {
                        snap_open = false;
                        open_prefs_multi = true;
                    }
                    // kept for the next start, as Preferences keeps them (ISSUES #555)
                    if snap_changed {
                        self.save_prefs();
                    }
                    self.snap_menu_open = snap_open;
                    let auto = head_tool_sized(
                        &mut r2,
                        HeadGlyph::AutoScroll,
                        self.auto_scroll,
                        "Toggle Playback Auto-Scroll",
                        size,
                        15.0,
                    );
                    self.multi_drag.tool_spots.push((8, auto.rect));
                    if auto.clicked() {
                        self.auto_scroll = !self.auto_scroll;
                    }
                }
            });
        if open_prefs_multi {
            self.open_prefs("Multitrack");
        }
    }

    pub fn multitrack_view(&mut self, ui: &mut egui::Ui) {
        self.keys_take_selection();
        self.multi_drag.readout = None;
        if !ui.input(|i| i.pointer.any_down()) {
            self.multi_drag.fine = None;
        }
        self.multi_drag.press_origin = ui.input(|i| i.pointer.press_origin());
        self.multi_drag.tool_spots.clear();
        let full = ui.max_rect();
        let p = ui.painter_at(full);
        p.rect_filled(full, 0.0, theme::panel());
        if self.session.is_none() {
            self.ensure_session();
        }
        // the track headers' width: dragged at their right edge, kept in the preferences
        let header_w = self.prefs.track_header_w.clamp(TRACK_HEADER_MIN_W, TRACK_HEADER_MAX_W);
        // the vertical navigator runs down the right edge, beside the tracks
        let vnav_w = 16.0;
        let nav = Rect::from_min_size(full.min, vec2(full.width() - vnav_w, 18.0));
        let ruler = Rect::from_min_max(
            pos2(full.left() + header_w, nav.bottom()),
            pos2(full.right() - vnav_w, nav.bottom() + 22.0),
        );
        let master_h = 86.0;
        // the metronome, when shown, is a short row above all the tracks
        let metro_h = if self
            .session
            .as_ref()
            .map(|s| s.metronome.on)
            .unwrap_or(false)
        {
            46.0
        } else {
            0.0
        };
        let metro = Rect::from_min_max(
            pos2(full.left(), ruler.bottom()),
            pos2(full.right() - vnav_w, ruler.bottom() + metro_h),
        );
        let tracks_rect = Rect::from_min_max(
            pos2(full.left(), ruler.bottom() + metro_h),
            pos2(full.right() - vnav_w, full.bottom() - master_h),
        );
        let vnav = Rect::from_min_max(
            pos2(full.right() - vnav_w, tracks_rect.top()),
            pos2(full.right(), full.bottom() - master_h),
        );
        let lanes = Rect::from_min_max(
            pos2(full.left() + header_w, tracks_rect.top()),
            tracks_rect.max,
        );
        let master = Rect::from_min_max(pos2(full.left(), full.bottom() - master_h), full.max);

        let (mut view, mut cursor, mut selection) = {
            let s = self.session.as_ref().unwrap();
            (s.view, s.cursor, s.selection)
        };
        let sess_len = self.session.as_ref().unwrap().length();
        let total = (sess_len + 10.0).max(30.0).max(view.1);
        if view.1 <= view.0 {
            view = (0.0, 30.0);
        }
        let span = view.1 - view.0;

        // ---------- navigator
        p.rect_filled(nav, 0.0, crate::theme::gray(24));
        {
            let s = self.session.as_ref().unwrap();
            let nl = nav.left() + header_w;
            let nw = nav.width() - header_w;
            let n_tr = s.tracks.len().max(1) as f32;
            for (ti, t) in s.tracks.iter().enumerate() {
                let (_, head, _) = clip_colors(t.color);
                for c in &t.clips {
                    let x0 = nl + (c.start / total) as f32 * nw;
                    let x1 = nl + (c.end() / total) as f32 * nw;
                    let y0 = nav.top() + 2.0 + ti as f32 * (nav.height() - 4.0) / n_tr;
                    p.rect_filled(
                        Rect::from_min_max(
                            pos2(x0, y0),
                            pos2(
                                x1.max(x0 + 1.0),
                                y0 + ((nav.height() - 4.0) / n_tr).max(1.0),
                            ),
                        ),
                        0.0,
                        head,
                    );
                }
            }
            let vr = Rect::from_min_max(
                pos2(nl + (view.0 / total) as f32 * nw, nav.top() + 1.0),
                pos2(
                    (nl + (view.1 / total) as f32 * nw)
                        .max(nl + (view.0 / total) as f32 * nw + 6.0),
                    nav.bottom() - 1.0,
                ),
            );
            p.rect_filled(vr, 0.0, crate::theme::gray_a(255, 14));
            p.rect_stroke(
                vr,
                0.0,
                Stroke::new(1.0, crate::theme::gray(170)),
                egui::StrokeKind::Inside,
            );
            // grips at both ends: drag to stretch (zoom), drag the middle to move
            for x in [vr.left() + 2.5, vr.right() - 2.5] {
                p.rect_filled(
                    Rect::from_center_size(pos2(x, vr.center().y), vec2(3.0, vr.height() - 6.0)),
                    0.0,
                    crate::theme::gray(190),
                );
            }
            let nresp = ui.interact(
                Rect::from_min_max(pos2(nl, nav.top()), nav.max),
                ui.scope_id().with("mnav"),
                Sense::click_and_drag(),
            );
            let near_edge = |x: f32| -> Option<bool> {
                if (x - vr.left()).abs() < 6.0 {
                    Some(false)
                } else if (x - vr.right()).abs() < 6.0 {
                    Some(true)
                } else {
                    None
                }
            };
            if let Some(hp) = nresp.hover_pos() {
                if near_edge(hp.x).is_some()
                    || matches!(self.multi_drag.drag, MDrag::NavL | MDrag::NavR)
                {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                // the wheel over the navigator stretches the view around its centre
                let (sy, zd) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
                let f = if zd != 1.0 {
                    1.0 / zd as f64
                } else if sy.abs() > 0.1 {
                    (0.996f64).powf(sy as f64)
                } else {
                    1.0
                };
                if f != 1.0 {
                    let c = (view.0 + view.1) * 0.5;
                    let min_w = self.min_span();
                    let w = (span * f).clamp(min_w, total.max(min_w));
                    let a = (c - w / 2.0).max(0.0);
                    view = (a, a + w);
                }
            }
            let min_w = self.min_span();
            if let Some(pp) = nresp.interact_pointer_pos() {
                let t = (((pp.x - nl) / nw) as f64 * total).max(0.0);
                if nresp.drag_started() {
                    let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pp);
                    let ot = ((origin.x - nl) / nw) as f64 * total;
                    self.multi_drag.drag = match near_edge(origin.x) {
                        Some(false) => MDrag::NavL,
                        Some(true) => MDrag::NavR,
                        None => MDrag::Nav {
                            grab: if ot >= view.0 && ot <= view.1 {
                                ot - view.0
                            } else {
                                span / 2.0
                            },
                        },
                    };
                }
                if nresp.dragged() {
                    match self.multi_drag.drag {
                        MDrag::Nav { grab } => {
                            let a = (t - grab).clamp(0.0, (total - span).max(0.0));
                            view = (a, a + span);
                        }
                        MDrag::NavL => view.0 = t.min(view.1 - min_w).max(0.0),
                        MDrag::NavR => view.1 = t.max(view.0 + min_w),
                        _ => {}
                    }
                }
                if nresp.clicked() {
                    let a = (t - span / 2.0).clamp(0.0, (total - span).max(0.0));
                    view = (a, a + span);
                }
            }
            if nresp.drag_stopped() {
                self.multi_drag.drag = MDrag::None;
            }
            if nresp.double_clicked() {
                // show the whole session
                view = (0.0, (sess_len * 1.05).max(10.0));
            }
        }
        let span = view.1 - view.0;
        let v0 = view.0;
        let x_of = move |t: f64| lanes.left() + ((t - v0) / span) as f32 * lanes.width();
        let t_of = move |x: f32| v0 + ((x - lanes.left()) / lanes.width()) as f64 * span;

        // ---------- ruler
        draw_ruler(&p, ruler, view.0, view.1);
        // the pre-render gauge: a thin bar along the ruler's top edge (like a video editor's
        // render bar) whenever a track has Pre-render on. It covers the session, from the first
        // clip to the last: faded over what the renders aim to hold (the whole session when it
        // fits the cache cap, otherwise the stretch around the playhead), filled where every
        // pre-rendered track is ready, with a running render's edge marked; all in the theme's
        // colours
        if let Some(g) = self.prerender_gauge() {
            let bar = Rect::from_min_max(ruler.min, pos2(ruler.right(), ruler.top() + 4.0));
            self.multi_drag.prerender_bar = Some(bar);
            let clip_x = |x: f32| x.clamp(bar.left(), bar.right());
            let span_rect = |a: f64, b: f64| {
                Rect::from_min_max(
                    pos2(clip_x(x_of(a)), bar.top()),
                    pos2(clip_x(x_of(b)), bar.bottom()),
                )
            };
            let (wa, wb) = (g.window.0.max(g.span.0), g.window.1.min(g.span.1));
            if wb > wa {
                let w = span_rect(wa, wb);
                if w.width() > 0.0 {
                    p.rect_filled(w, 0.0, theme::render_todo());
                }
            }
            for &(a, b) in &g.ready {
                let d = span_rect(a, b);
                if d.width() > 0.0 {
                    p.rect_filled(d, 0.0, theme::render_done());
                }
            }
            if let Some(e) = g.edge {
                let xr = x_of(e);
                if xr >= bar.left() && xr <= bar.right() {
                    p.rect_filled(
                        Rect::from_min_max(
                            pos2(xr - 1.0, bar.top()),
                            pos2(xr + 1.0, bar.bottom() + 1.0),
                        ),
                        0.0,
                        theme::render_edge(),
                    );
                }
            }
            let hover = ui.interact(
                Rect::from_min_max(bar.min, pos2(bar.right(), bar.bottom() + 2.0)),
                ui.scope_id().with("prerender_gauge"),
                Sense::hover(),
            );
            let tracks = format!(
                "{} track{}",
                g.tracks,
                if g.tracks == 1 { "" } else { "s" }
            );
            let fmt = self.time_format;
            let rate = self.rate();
            let ready = if g.ready.is_empty() {
                "nothing yet".to_string()
            } else {
                g.ready
                    .iter()
                    .take(3)
                    .map(|(a, b)| format!("{} - {}", fmt.format(*a, rate), fmt.format(*b, rate)))
                    .collect::<Vec<_>>()
                    .join(", ")
                    + if g.ready.len() > 3 { ", ..." } else { "" }
            };
            hover.on_hover_text(format!(
                "{}\nReady: {ready}\nSession: {} - {}\nCache: {:.0} of {:.0} MB",
                if g.busy {
                    format!("Pre-rendering {tracks}: {:.0}%", g.progress * 100.0)
                } else {
                    format!("{tracks} pre-rendered")
                },
                fmt.format(g.span.0, rate),
                fmt.format(g.span.1, rate),
                g.megabytes,
                g.cap_megabytes
            ));
        } else {
            self.multi_drag.prerender_bar = None;
        }
        p.rect_filled(
            Rect::from_min_max(
                pos2(full.left(), ruler.top()),
                pos2(ruler.left(), ruler.bottom()),
            ),
            0.0,
            theme::ruler(),
        );
        // the corner left of the ruler: the Multitrack Tools pinned there as their own top
        // layer, so tracks growing and scrolling underneath can never cover the buttons or
        // take their clicks. The ruler's time-format selector lives in the Selection/View
        // panel.
        {
            let panel = Rect::from_min_max(
                pos2(full.left(), nav.top()),
                pos2(full.left() + header_w, ruler.bottom()),
            );
            p.rect_filled(panel, 0.0, theme::track_head());
            p.rect_filled(
                Rect::from_min_max(pos2(panel.right() - 2.0, panel.top()), panel.max),
                0.0,
                theme::track_divider(),
            );
            p.line_segment(
                [panel.left_bottom(), panel.right_bottom()],
                Stroke::new(1.0, crate::theme::gray(18)),
            );
            self.multi_drag.tool_panel = Some(panel);
            self.multitrack_tools_corner(ui, panel);
        }
        // metronome row
        if metro_h > 0.0 {
            let mhead = Rect::from_min_max(metro.min, pos2(lanes.left(), metro.bottom()));
            p.rect_filled(mhead, 0.0, Color32::from_rgb(34, 34, 40));
            p.rect_filled(
                Rect::from_min_max(pos2(lanes.left(), metro.top()), metro.max),
                0.0,
                crate::theme::gray(27),
            );
            p.rect_filled(
                Rect::from_min_size(mhead.min, vec2(4.0, mhead.height())),
                0.0,
                Color32::from_rgb(60, 70, 130),
            );
            p.line_segment(
                [
                    pos2(metro.left(), metro.bottom()),
                    pos2(metro.right(), metro.bottom()),
                ],
                Stroke::new(1.0, crate::theme::gray(12)),
            );
            // beat ticks across the lane
            if let Some(m) = self.session.as_ref().map(|s| s.metronome.clone()) {
                let beat = 60.0 / m.bpm.max(1.0) as f64;
                let first = (view.0 / beat).floor() as i64;
                let last = (view.1 / beat).ceil() as i64;
                if last - first < 2000 {
                    for b in first..=last {
                        let x = x_of(b as f64 * beat);
                        if x >= lanes.left() && x <= lanes.right() {
                            let bar = b.rem_euclid(m.beats.max(1) as i64) == 0;
                            p.line_segment(
                                [
                                    pos2(x, metro.bottom() - if bar { 16.0 } else { 8.0 }),
                                    pos2(x, metro.bottom() - 2.0),
                                ],
                                Stroke::new(1.0, crate::theme::gray(if bar { 150 } else { 90 })),
                            );
                        }
                    }
                }
            }
            let mut mui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(
                pos2(mhead.left() + 10.0, mhead.top() + 2.0),
                pos2(mhead.right() - 8.0, mhead.bottom()),
            )));
            mui.set_clip_rect(mhead);
            mui.spacing_mut().item_spacing.y = 2.0;
            if let Some(s) = self.session.as_mut() {
                let m = &mut s.metronome;
                let mut touched = false;
                mui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    crate::cw::label(ui, "\u{25b3}  Metronome");
                    ui.add_space((ui.available_width() - 70.0).max(0.0));
                    if letter_toggle(ui, &mut m.mute, "M", mute_on(), "Mute the metronome") {
                        touched = true;
                    }
                    let tip = format!("Tempo {:.0} BPM, {}/4 (drag)", m.bpm, m.beats);
                    let mut b = m.bpm;
                    if theme::hot_value(
                        ui,
                        &mut b,
                        20.0,
                        300.0,
                        0.5,
                        120.0,
                        &format!("{:.0}", m.bpm),
                        &tip,
                    )
                    .changed()
                    {
                        m.bpm = b.round();
                        touched = true;
                    }
                });
                mui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    small_glyph(ui, Glyph::Volume);
                    let mut v = m.volume_db;
                    let k = theme::knob(ui, &mut v, -60.0, 15.0, 18.0, "Metronome volume");
                    let hv = theme::hot_value(
                        ui,
                        &mut v,
                        -60.0,
                        15.0,
                        0.1,
                        0.0,
                        &format!("{:+.0}", m.volume_db),
                        "Metronome volume",
                    );
                    if k.changed() || hv.changed() {
                        m.volume_db = v.round();
                        touched = true;
                    }
                    ui.add_space(8.0);
                    small_glyph(ui, Glyph::Pan);
                    let mut pn = m.pan * 100.0;
                    let k2 = theme::knob(ui, &mut pn, -100.0, 100.0, 18.0, "Metronome pan");
                    let hp = theme::hot_value(
                        ui,
                        &mut pn,
                        -100.0,
                        100.0,
                        0.5,
                        0.0,
                        &format!("{:.0}", m.pan * 100.0),
                        "Metronome pan",
                    );
                    if k2.changed() || hp.changed() {
                        m.pan = pn.round() / 100.0;
                        touched = true;
                    }
                });
                if touched {
                    s.touch();
                }
            }
        }
        {
            let s = self.session.as_ref().unwrap();
            for m in &s.markers {
                let x = x_of(m.time);
                if x >= ruler.left() && x <= ruler.right() {
                    theme::paint_marker_flag(&p, x, ruler.top(), &m.name);
                }
            }
        }
        let rresp = ui.interact(ruler, ui.scope_id().with("mruler"), Sense::click_and_drag());
        let srate = self.session_rate();
        if let Some(pp) = rresp.interact_pointer_pos() {
            if rresp.clicked() || rresp.dragged() {
                // the playhead lands on sample points (exact at close zoom)
                cursor = ((t_of(pp.x).max(0.0) * srate).round() / srate).max(0.0);
            }
            // dragging the playhead past either edge keeps scrolling the view
            if rresp.dragged() {
                let edge = 16.0;
                if pp.x > ruler.right() - edge {
                    let d = span * 0.02 * (1.0 + ((pp.x - ruler.right() + edge) / edge) as f64);
                    view = (view.0 + d, view.1 + d);
                    cursor = cursor.max(view.1 - span * 0.02);
                    ui.ctx().request_repaint();
                } else if pp.x < ruler.left() + edge && view.0 > 0.0 {
                    let d = (span * 0.02 * (1.0 + ((ruler.left() + edge - pp.x) / edge) as f64))
                        .min(view.0);
                    view = (view.0 - d, view.1 - d);
                    cursor = cursor.min(view.0 + span * 0.02).max(0.0);
                    ui.ctx().request_repaint();
                }
            }
        }
        if rresp.drag_started() || rresp.dragged() {
            self.scrub_to(Some(cursor));
        } else if rresp.drag_stopped() {
            self.scrub_to(None);
        }

        // ---------- track headers & lanes
        let n_tracks = self.session.as_ref().unwrap().tracks.len();
        // empty spans picked with Shift+click (the whole row) or Ctrl+click (the one span);
        // kept by track id, so rows added or reordered around them do not move them
        let sel_gaps: Vec<crate::session::GapSel> = self
            .session
            .as_ref()
            .map(|s| s.selected_gaps.clone())
            .unwrap_or_default();
        // the rows (group headers, tracks; folded and hidden ones take no room): one layout
        let lay = crate::tgroups::rows(self.session.as_ref().unwrap());
        let total_h: f32 = lay.total
            // blank room under the last track, like the time after the session's end: the
            // last track can be scrolled up away from the bottom edge
            + (tracks_rect.height() * 0.4).max(60.0);
        let max_scroll = (total_h - tracks_rect.height()).max(0.0);
        self.multi_drag.scroll_y = self.multi_drag.scroll_y.clamp(0.0, max_scroll);
        let base_y = tracks_rect.top() - self.multi_drag.scroll_y;
        // a group header's colour strip was let go at this y: the group moves there
        let mut group_drop_at: Option<(u64, f32)> = None;
        let mut lane_rects: Vec<Rect> = vec![];
        // the clips' part of each row, and the automation lane under it when open
        let mut clip_rects: Vec<Rect> = vec![];
        let mut auto_rects: Vec<Option<Rect>> = vec![];
        let clip_painter = p.with_clip_rect(tracks_rect);
        let mut want_rack: Option<usize> = None;
        // (track, slot) of an effect to open from the Effects header view
        let mut want_slot: Option<(usize, usize)> = None;
        // Track EQ window to open (u64::MAX: the audio hardware settings)
        let mut want_eq: Option<u64> = None;
        // (track id, colour) to open the colour picker for; (track, drop y) of a dragged track
        let mut want_color: Option<(u64, [u8; 3])> = None;
        let mut track_drop: Option<(usize, f32, bool)> = None;
        let mut hist: Option<&'static str> = None;
        // a track header was clicked: the tracks are what Delete takes (no keyframe stays picked)
        let mut header_picked = false;
        let mut track_removed: Option<usize> = None;
        // a header menu action, run as its command once the rows are drawn (REVIEW item 157)
        let mut header_cmd: Option<(usize, &'static str)> = None;
        let (track_meters, in_peaks) = {
            let e = self.engine.lock();
            (e.track_meters.clone(), e.in_peaks.clone())
        };
        for ti in 0..n_tracks {
            let (th, minimized, lane_h, indent, top, group_col) = {
                let s = self.session.as_ref().unwrap();
                let t = &s.tracks[ti];
                let r = lay.track(ti).copied();
                (
                    r.map(|r| r.h).unwrap_or(0.0),
                    t.minimized,
                    r.map(|r| r.lane_h).unwrap_or(0.0),
                    r.map(|r| r.indent).unwrap_or(0.0),
                    r.map(|r| r.top).unwrap_or(lay.total),
                    s.group_of_track(ti).map(|g| g.color),
                )
            };
            let row = Rect::from_min_size(pos2(full.left(), base_y + top), vec2(full.width(), th));
            // the track's own controls sit beside its clips (set in when it is a group's member);
            // the open lane gets its own header below
            let head = Rect::from_min_max(pos2(row.min.x + indent, row.min.y), pos2(lanes.left(), row.bottom() - lane_h));
            let lane = Rect::from_min_max(pos2(lanes.left(), row.top()), row.max);
            lane_rects.push(lane);
            clip_rects.push(Rect::from_min_max(
                lane.min,
                pos2(lane.right(), row.bottom() - lane_h),
            ));
            auto_rects.push(if lane_h > 0.0 {
                Some(Rect::from_min_max(
                    pos2(lanes.left(), row.bottom() - lane_h),
                    row.max,
                ))
            } else {
                None
            });
            // a hidden track, or one folded in its group, has no row: nothing painted, no hit areas
            if th <= 0.0 {
                continue;
            }
            if row.bottom() < tracks_rect.top() || row.top() > tracks_rect.bottom() {
                continue;
            }
            let selected = {
                let s = self.session.as_ref().unwrap();
                (s.selected_track == ti && !s.master_selected)
                    || s.tracks.get(ti).is_some_and(|t| s.picked_tracks.contains(&t.id))
            };
            clip_painter.rect_filled(
                Rect::from_min_max(row.min, pos2(lanes.left(), row.bottom())),
                0.0,
                if selected {
                    theme::track_head_sel()
                } else {
                    theme::track_head()
                },
            );
            clip_painter.rect_filled(
                lane,
                0.0,
                if ti % 2 == 0 {
                    theme::track_lane_a()
                } else {
                    theme::track_lane_b()
                },
            );
            // a group's member: the group's colour down its side
            if let Some(c) = group_col {
                clip_painter.rect_filled(
                    Rect::from_min_max(row.min, pos2(row.left() + 4.0, row.bottom())),
                    0.0,
                    crate::theme::saturated(Color32::from_rgb(c[0], c[1], c[2])),
                );
            }
            // a hard divider keeps the track settings from blending into the timeline.
            // a solid 2px rect just inside the header stays crisp and cannot be hidden by a
            // playhead parked at time 0 (which used to paint over a thin stroked line).
            clip_painter.rect_filled(
                Rect::from_min_max(
                    pos2(lanes.left() - 2.0, row.top()),
                    pos2(lanes.left(), row.bottom()),
                ),
                0.0,
                theme::track_divider(),
            );
            clip_painter.line_segment(
                [
                    pos2(full.left(), row.bottom()),
                    pos2(full.right(), row.bottom()),
                ],
                Stroke::new(1.0, crate::theme::gray(12)),
            );
            // the row's selected empty spans, shaded like the time selection with a soft
            // edge (Shift+click took every span of the row, Ctrl+click the one clicked)
            {
                let area = clip_rects[ti];
                let trk = self.session.as_ref().unwrap().tracks[ti].id;
                for g in sel_gaps.iter().filter(|g| g.trk == trk) {
                    let ga = x_of(g.a).max(lanes.left());
                    let gb = x_of(g.b).min(lanes.right());
                    if gb <= ga {
                        continue;
                    }
                    let gr = Rect::from_min_max(
                        pos2(ga, area.top() + 2.0),
                        pos2(gb, area.bottom() - 2.0),
                    )
                    .intersect(tracks_rect);
                    if !gr.is_positive() {
                        continue;
                    }
                    clip_painter.rect_filled(gr, 0.0, crate::theme::gray_a(255, 26));
                    clip_painter.rect_stroke(
                        gr,
                        0.0,
                        Stroke::new(1.0, crate::theme::gray_a(255, 80)),
                        egui::StrokeKind::Inside,
                    );
                }
            }
            let color = self.session.as_ref().unwrap().tracks[ti].color;
            let strip = Rect::from_min_size(head.min, vec2(COLOR_STRIP_W, row.height()));
            // The track keeps its own colour when selected: selection is already shown by the
            // lighter clip and track header, so recolouring the strip to orange was misleading.
            let strip_col =
                crate::theme::saturated(Color32::from_rgb(color[0], color[1], color[2]));
            clip_painter.rect_filled(strip, 0.0, strip_col);
            // per-track level meter: left and right channel side by side
            // an armed or monitored track meters its input (before and while recording)
            let lvl = self
                .track_input_level(ti, &in_peaks)
                .unwrap_or_else(|| track_meters.get(ti).copied().unwrap_or([0.0; 2]));
            let mr = Rect::from_min_max(
                pos2(head.right() - 13.0, head.top() + 5.0),
                pos2(head.right() - 3.0, head.bottom() - 5.0),
            );
            if !minimized {
                theme::vmeter(&clip_painter.with_clip_rect(tracks_rect), mr, &lvl);
            }
            let hr = head.shrink2(vec2(8.0, 4.0)).intersect(tracks_rect);
            if hr.height() < 10.0 {
                continue;
            }
            // the header's own click area goes first, so the buttons and knobs drawn on top of it
            // get their clicks (registered later = on top)
            // (known by the track, not its place: a track that comes in above during a drag, or
            // while a name is typed, takes nothing over; ISSUES #969)
            let tid = self.session.as_ref().unwrap().tracks[ti].id;
            let hresp = ui.interact(head, ui.scope_id().with(("thead", tid)), Sense::click());
            // the colour strip: an open hand says it can be dragged (to reorder the tracks);
            // double-click opens the colour picker
            let sresp = ui.interact(
                strip.intersect(tracks_rect),
                ui.scope_id().with(("tstrip", tid)),
                Sense::click_and_drag(),
            );
            if sresp.hovered() || sresp.dragged() {
                ui.ctx().set_cursor_icon(if sresp.dragged() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                });
            }
            if sresp.double_clicked() {
                let t = &self.session.as_ref().unwrap().tracks[ti];
                want_color = Some((t.id, t.color));
            }
            if sresp.drag_started() {
                // Alt+drag copies the track to where it is dropped
                let copy = ui.input(|i| i.modifiers.alt);
                self.multi_drag.drag = MDrag::TrackMove { copy };
            }
            if matches!(self.multi_drag.drag, MDrag::TrackMove { copy: true, .. }) && sresp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Copy);
            }
            let sresp = sresp.on_hover_text(
                "Drag to move the track (Alt+drag to copy it), double-click to change its colour",
            );
            if sresp.drag_stopped() {
                if let (MDrag::TrackMove { copy }, Some(pp)) =
                    (self.multi_drag.drag, sresp.interact_pointer_pos())
                {
                    track_drop = Some((ti, pp.y, copy));
                }
                self.multi_drag.drag = MDrag::None;
            }
            let header = egui::UiBuilder::new().scope_id(ui.scope_id().with(("track_header", tid)));
            let mut hui = ui.new_child(header.max_rect(Rect::from_min_max(
                pos2(head.left() + COLOR_STRIP_W + 5.0, head.top() + 4.0),
                pos2(head.right() - 16.0, head.bottom() - 2.0),
            )));
            hui.set_clip_rect(tracks_rect.intersect(head));
            let in_names = self.input_choices();
            let out_pairs = self.output_pairs();
            let view_mode = self.header_view;
            let s_rate = self
                .session
                .as_ref()
                .map(|s| s.rate as f32)
                .unwrap_or(48000.0);
            let rack_open = &mut want_slot;
            let eq_open = &mut want_eq;
            let s = self.session.as_mut().unwrap();
            // the bus tracks this track can feed (never itself; a bus never one that leads back to it)
            let is_bus = s.tracks[ti].bus;
            // a bus can feed another bus (a group into a mix bus), never one that leads back to it
            let busses: Vec<(u64, String)> = s
                .busses()
                .into_iter()
                .filter(|(id, _)| *id != tid)
                .filter(|(id, _)| {
                    !is_bus
                        || s.tracks
                            .iter()
                            .position(|b| b.id == *id)
                            .is_none_or(|bi| !s.bus_path(bi).contains(&ti))
                })
                .collect();
            let out_label = s.route_label(&s.tracks[ti].io.output);
            let send_label = s.route_label(&s.tracks[ti].send.target);
            let revision = s.revision;
            let (g_mute, g_solo) = s.group_of_track(ti).map(|g| (g.mute, g.solo)).unwrap_or((false, false));
            let tr = &mut s.tracks[ti];
            let mut touched = false;
            hui.spacing_mut().item_spacing.y = 3.0;
            // row 1: minimise, name, M S R I
            hui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let mb = minimize_button(ui, tr.minimized).on_hover_text(
                    "Minimise or restore the track (press and drag down to do the same to the tracks below)",
                );
                if theme::drag_toggle(ui, "track_minimize", &mb, &mut tr.minimized) {
                    touched = true;
                }
                let w = (ui.available_width() - 4.0 * 23.0).max(30.0);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut tr.name)
                        .desired_width(w)
                        .font(FontId::proportional(12.0)),
                );
                if r.changed() {
                    touched = true;
                }
                // Mute is green, Solo is yellow; dimmed while the track's group decides (each
                // keeps its own state)
                let m = ui
                    .scope(|ui| {
                        if g_mute {
                            ui.multiply_opacity(0.4);
                        }
                        letter_toggle(ui, &mut tr.mute, "M", mute_on(), if g_mute { "Mute (its group is muted, so this track is too)" } else { "Mute" })
                    })
                    .inner;
                if m {
                    touched = true;
                    hist = Some("Mute Track");
                }
                let so = ui
                    .scope(|ui| {
                        if g_solo {
                            ui.multiply_opacity(0.4);
                        }
                        letter_toggle(ui, &mut tr.solo, "S", solo_on(), if g_solo { "Solo (its group is soloed, so this track is too)" } else { "Solo" })
                    })
                    .inner;
                if so {
                    touched = true;
                    hist = Some("Solo Track");
                }
                // arming needs an input; without one R is greyed out
                let can = tr.can_record();
                if !can {
                    tr.arm = false;
                }
                if ui
                    .add_enabled_ui(can, |ui| {
                        letter_toggle(
                            ui,
                            &mut tr.arm,
                            "R",
                            Color32::from_rgb(230, 80, 80),
                            "Arm for Record",
                        )
                    })
                    .inner
                {
                    touched = true;
                }
                if ui
                    .add_enabled_ui(can, |ui| {
                        letter_toggle(
                            ui,
                            &mut tr.io.monitor,
                            "I",
                            Color32::from_rgb(90, 160, 230),
                            "Monitor Input",
                        )
                    })
                    .inner
                {
                    touched = true;
                }
            });
            if !minimized {
                // Shrinking a track hides its rows in this order: the middle rows (inputs/
                // outputs, effects, sends, EQ) first, then the automation row (the lane's
                // arrow and Read), and the volume/pan row last: it has the highest priority
                // after the name. An open lane keeps its automation row.
                let vol_fits = head.height() >= 54.0;
                // the automation row needs the same room with the lane open: shown in a
                // shorter header it lay on the track's name (the lane's own header then holds
                // the button that hides the lane)
                let auto_fits = head.height() >= 84.0;
                // row 2: volume and pan
                if vol_fits {
                hui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    small_glyph(ui, Glyph::Volume);
                    let mut v = tr.volume_db;
                    let k = theme::knob(
                        ui,
                        &mut v,
                        crate::session::TRACK_DB_MIN,
                        crate::session::TRACK_DB_MAX,
                        20.0,
                        "Volume (drag, double-click resets)",
                    );
                    let hv = theme::hot_value(
                        ui,
                        &mut v,
                        crate::session::TRACK_DB_MIN,
                        crate::session::TRACK_DB_MAX,
                        0.1,
                        0.0,
                        &format!("{:+.1}", tr.volume_db),
                        "Volume: drag left/right, double-click for 0 dB",
                    );
                    if k.changed() || hv.changed() {
                        tr.volume_db = (v * 10.0).round() / 10.0;
                        touched = true;
                    }
                    if k.drag_stopped()
                        || hv.drag_stopped()
                        || k.double_clicked()
                        || hv.double_clicked()
                    {
                        hist = Some("Track Volume");
                    }
                    ui.add_space(8.0);
                    small_glyph(ui, Glyph::Pan);
                    let mut pn = tr.pan * 100.0;
                    let k2 = theme::knob(
                        ui,
                        &mut pn,
                        -100.0,
                        100.0,
                        20.0,
                        "Pan (drag, double-click centers)",
                    );
                    let pl = pan_text(tr.pan, "0");
                    let hp = theme::hot_value(
                        ui,
                        &mut pn,
                        -100.0,
                        100.0,
                        0.5,
                        0.0,
                        &pl,
                        "Pan: drag left/right, double-click centres",
                    );
                    if k2.changed() || hp.changed() {
                        tr.pan = pn.round() / 100.0;
                        touched = true;
                    }
                    if k2.drag_stopped()
                        || hp.drag_stopped()
                        || k2.double_clicked()
                        || hp.double_clicked()
                    {
                        hist = Some("Track Pan");
                    }
                    ui.add_space(4.0);
                    if ui
                        .add(
                            egui::Label::new(
                                egui::RichText::new(if tr.stereo {
                                    "((\u{2022}))"
                                } else {
                                    "(\u{2022})"
                                })
                                .small()
                                .color(theme::text_dim()),
                            )
                            .sense(Sense::click()),
                        )
                        .on_hover_text(if tr.stereo {
                            "Stereo track (click for mono)"
                        } else {
                            "Mono track (click for stereo)"
                        })
                        .clicked()
                    {
                        tr.stereo = !tr.stereo;
                        touched = true;
                        hist = Some("Track Channels");
                    }
                });
                }
                // the middle: inputs/outputs, effects, sends or EQ (header toolbar choice)
                let show_auto = auto_fits;
                let body_h = (head.bottom() - 30.0 - hui.cursor().top()).max(0.0);
                // the middle rows only once the automation row has its room
                if body_h >= 18.0 && show_auto {
                    match view_mode {
                        1 => {
                            // effects: the rack's slots, each with its power switch
                            let rows = ((body_h / 20.0) as usize).max(1);
                            let used: Vec<(usize, String, bool)> = tr
                                .rack
                                .iter()
                                .enumerate()
                                .map(|(i, e)| (i, e.effect.name().to_string(), e.enabled))
                                .collect();
                            if used.is_empty() {
                                ui_dim(&mut hui, "No track effects (fx: open the rack)");
                                if crate::cw::small_button(&mut hui, "fx  Effects Rack").clicked() {
                                    want_rack = Some(ti);
                                }
                            }
                            for (i, name, on) in used.into_iter().take(rows) {
                                hui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    if letter_toggle(
                                        ui,
                                        &mut tr.rack[i].enabled,
                                        "\u{23fb}",
                                        theme::power_on(),
                                        if on {
                                            "Turn this effect off"
                                        } else {
                                            "Turn this effect on"
                                        },
                                    ) {
                                        touched = true;
                                    }
                                    let w = (ui.available_width() - 4.0).max(30.0);
                                    if ui
                                        .add(
                                            egui::Button::new(egui::RichText::new(&name).small())
                                                .min_size(vec2(w, 18.0)),
                                        )
                                        .on_hover_text("Open the effect's settings")
                                        .clicked()
                                    {
                                        *rack_open = Some((ti, i));
                                    }
                                });
                            }
                        }
                        2 => {
                            // sends: one send slot (busses route to it)
                            hui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                if letter_toggle(
                                    ui,
                                    &mut tr.send.on,
                                    "\u{23fb}",
                                    theme::power_on(),
                                    "Send on/off",
                                ) {
                                    touched = true;
                                }
                                let w = (ui.available_width() - 4.0).max(30.0);
                                { let r = (ui).add(egui::Button::new(
                                        egui::RichText::new(fit_text(
                                            ui,
                                            &format!("S1: {send_label}"),
                                            w - 22.0,
                                        ))
                                        .small(),
                                    )
                                    .min_size(vec2(w, 18.0))
                                    .right_text("\u{203a}"),); crate::cmenu::dropdown(ui, "Track", &r, |ui| {
                                    if crate::cmenu::radio(ui, true, tr.send.target == "None", "None", "")
                                        .clicked()
                                    {
                                        tr.send.target = "None".into();
                                        ui.close();
                                    }
                                    if busses.is_empty() {
                                        crate::cmenu::item(ui, false, if is_bus {
                                                "A bus has no send: its output (to the Master, a hardware output or another bus) is its way on"
                                            } else {
                                                "No bus yet (Multitrack > Track > Add Stereo Bus Track)"
                                            }, "", "");
                                    }
                                    for (bid, bname) in &busses {
                                        let key = crate::session::Session::bus_name_for(*bid);
                                        if crate::cmenu::radio(ui, true, tr.send.target == key, bname, "").clicked() {
                                            tr.send.target = key;
                                            // a send to a bus is meant to be heard: on, and at
                                            // unity if it was still at its silent default
                                            tr.send.on = true;
                                            if tr.send.level_db <= -90.0 {
                                                tr.send.level_db = 0.0;
                                            }
                                            touched = true;
                                            hist = Some("Track Send");
                                            ui.close();
                                        }
                                    }
                                }); }
                            });
                            if body_h >= 40.0 {
                                hui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    let tip = if tr.send.pre_fader {
                                        "Pre-fader send (click for post-fader)"
                                    } else {
                                        "Post-fader send (click for pre-fader)"
                                    };
                                    if letter_toggle(
                                        ui,
                                        &mut tr.send.pre_fader,
                                        "\u{21b1}",
                                        Color32::from_rgb(170, 50, 50),
                                        tip,
                                    ) {
                                        touched = true;
                                    }
                                    small_glyph(ui, Glyph::Volume);
                                    let mut v = tr.send.level_db;
                                    let k =
                                        theme::knob(ui, &mut v, -96.0, 15.0, 20.0, "Send level");
                                    let txt = if v <= -95.9 {
                                        "-\u{221e}".to_string()
                                    } else {
                                        format!("{v:+.1}")
                                    };
                                    let hv = theme::hot_value(
                                        ui,
                                        &mut v,
                                        -96.0,
                                        15.0,
                                        0.2,
                                        -96.0,
                                        &txt,
                                        "Send level: drag left/right",
                                    );
                                    if k.changed() || hv.changed() {
                                        tr.send.level_db = v;
                                        touched = true;
                                    }
                                });
                            }
                        }
                        3 if body_h < 46.0 => {
                            // short track: power and an "EQ..." button on one row
                            hui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if letter_toggle(
                                    ui,
                                    &mut tr.eq_on,
                                    "\u{23fb}",
                                    theme::power_on(),
                                    "Track EQ on/off",
                                ) {
                                    touched = true;
                                    hist = Some("Track EQ");
                                }
                                let w = (ui.available_width() - 4.0).max(40.0);
                                if ui
                                    .add(
                                        egui::Button::new(egui::RichText::new("EQ...").small())
                                            .corner_radius(crate::theme::ROUND)
                                            .min_size(vec2(w, 18.0)),
                                    )
                                    .on_hover_text("Open the Track EQ")
                                    .clicked()
                                {
                                    *eq_open = Some(tr.id);
                                }
                            });
                        }
                        3 => {
                            // EQ: power and pencil on the left, the response on the right
                            let top = hui.cursor().top();
                            let er = Rect::from_min_max(
                                pos2(head.left() + 8.0, top),
                                pos2(head.right() - 18.0, (top + body_h - 2.0).max(top + 18.0)),
                            );
                            let bcol =
                                Rect::from_min_max(er.min, pos2(er.left() + 24.0, er.bottom()));
                            let gr = Rect::from_min_max(pos2(bcol.right() + 2.0, er.top()), er.max);
                            let pnt = hui.painter().clone();
                            pnt.rect_filled(er, 0.0, crate::theme::gray(28));
                            pnt.rect_stroke(
                                gr,
                                0.0,
                                Stroke::new(1.0, crate::theme::gray(55)),
                                egui::StrokeKind::Inside,
                            );
                            let mut b1 = hui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(bcol.shrink(2.0))
                                    .layout(egui::Layout::top_down(egui::Align::Center)),
                            );
                            if letter_toggle(
                                &mut b1,
                                &mut tr.eq_on,
                                "\u{23fb}",
                                theme::power_on(),
                                "Track EQ on/off",
                            ) {
                                touched = true;
                                hist = Some("Track EQ");
                            }
                            if letter_toggle(
                                &mut b1,
                                &mut false.clone(),
                                "\u{270f}",
                                Color32::GRAY,
                                "Edit the Track EQ",
                            ) {
                                *eq_open = Some(tr.id);
                            }
                            if tr.eq.is_empty() {
                                tr.eq = crate::equi::standard_bands();
                            }
                            mini_eq(
                                &pnt.with_clip_rect(gr),
                                gr.shrink(2.0),
                                &tr.eq,
                                tr.eq_master,
                                tr.eq_on,
                                s_rate,
                            );
                            hui.allocate_rect(er, Sense::hover());
                        }
                        _ => {
                            // inputs and outputs
                            let io_h = crate::prefs::io_button_height();
                            hui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                ui.label(egui::RichText::new("\u{2192}").color(theme::text_dim()))
                                    .on_hover_text("Input");
                                let w = (ui.available_width() - 30.0).max(40.0);
                                { let r = (ui).add(egui::Button::new(
                                        egui::RichText::new(fit_text(ui, &tr.io.input, w - 22.0))
                                            .small(),
                                    )
                                    .min_size(vec2(w, io_h))
                                    .right_text("\u{203a}"),); crate::cmenu::dropdown(ui, "Track", &r, |ui| {
                                    if crate::cmenu::radio(ui, true, tr.io.input == "None", "None", "").clicked()
                                    {
                                        tr.io.input = "None".into();
                                        tr.arm = false;
                                        touched = true;
                                        ui.close();
                                    }
                                    crate::cmenu::sep(ui);
                                    for (kind, mono) in [("Stereo", false), ("Mono", true)] {
                                        crate::cmenu::submenu(ui, kind, |ui| {
                                            for n in in_names.iter().filter(|n| n.starts_with("Mono") == mono) {
                                                if crate::cmenu::radio(ui, true, tr.io.input == *n, n, "").clicked() {
                                                    tr.io.input = n.clone();
                                                    touched = true;
                                                    ui.close();
                                                }
                                            }
                                        });
                                    }
                                    crate::cmenu::sep(ui);
                                    if crate::cmenu::item(ui, true, "Audio Hardware...", "", "").clicked() {
                                        *eq_open = Some(u64::MAX);
                                        ui.close();
                                    }
                                }); }
                                if letter_toggle(
                                    ui,
                                    &mut tr.io.invert,
                                    "\u{d8}",
                                    Color32::from_rgb(200, 140, 230),
                                    "Invert Polarity",
                                ) {
                                    touched = true;
                                    hist = Some("Invert Polarity");
                                }
                            });
                            if body_h >= 40.0 {
                                hui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    ui.label(
                                        egui::RichText::new("\u{2190}").color(theme::text_dim()),
                                    )
                                    .on_hover_text("Output");
                                    let w = (ui.available_width() - 4.0).max(40.0);
                                    { let r = (ui).add(egui::Button::new(
                                            egui::RichText::new(fit_text(
                                                ui,
                                                &out_label,
                                                w - 22.0,
                                            ))
                                            .small(),
                                        )
                                        .min_size(vec2(w, io_h))
                                        .right_text("\u{203a}"),); crate::cmenu::dropdown(ui, "Track", &r, |ui| {
                                        for n in ["None", "Master"] {
                                            if crate::cmenu::radio(ui, true, tr.io.output == n, n, "").clicked() {
                                                tr.io.output = n.into();
                                                touched = true;
                                                ui.close();
                                            }
                                            crate::cmenu::sep(ui);
                                        }
                                        crate::cmenu::submenu(ui, "Bus", |ui| {
                                            if busses.is_empty() {
                                                crate::cmenu::item(ui, false, if is_bus {
                                                        "No other bus to feed"
                                                    } else {
                                                        "No bus yet (Multitrack > Track > Add Stereo Bus Track)"
                                                    }, "", "");
                                            }
                                            for (bid, bname) in &busses {
                                                let key = crate::session::Session::bus_name_for(*bid);
                                                if crate::cmenu::radio(ui, true, tr.io.output == key, bname, "")
                                                    .on_hover_text("The whole track goes into this bus instead of the Master")
                                                    .clicked()
                                                {
                                                    tr.io.output = key;
                                                    touched = true;
                                                    hist = Some("Track Output");
                                                    ui.close();
                                                }
                                            }
                                        });
                                        crate::cmenu::sep(ui);
                                        crate::cmenu::submenu(ui, "Hardware output", |ui| {
                                            for n in out_pairs.iter() {
                                                if crate::cmenu::radio(ui, true, tr.io.output == *n, n, "")
                                                    .on_hover_text("Straight to these outputs of your audio interface, skipping the Master (mixdowns and exports still include the track)")
                                                    .clicked()
                                                {
                                                    tr.io.output = n.clone();
                                                    touched = true;
                                                    ui.close();
                                                }
                                            }
                                        });
                                        crate::cmenu::sep(ui);
                                        if crate::cmenu::item(ui, true, "Audio Hardware...", "", "").clicked() {
                                            *eq_open = Some(u64::MAX);
                                            ui.close();
                                        }
                                    }); }
                                });
                            }
                        }
                    }
                }
                if show_auto {
                    // automation mode sits at the bottom of the header
                    let ar = Rect::from_min_max(
                        pos2(head.left() + 8.0, head.bottom() - 26.0),
                        pos2(head.right() - 18.0, head.bottom() - 4.0),
                    );
                    let mut aui = hui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(ar)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    if automation_disclosure(
                        &mut aui,
                        tr.show_vol_env,
                        "Show or hide this track's automation lane (it opens under the track)",
                    )
                    .clicked()
                    {
                        tr.show_vol_env = !tr.show_vol_env;
                        if tr.show_vol_env {
                            tr.minimized = false;
                            if !tr.auto.show_vol && !tr.auto.show_pan {
                                tr.auto.show_vol = true;
                            }
                        }
                        touched = true;
                        hist = Some(if tr.show_vol_env {
                            "Show Automation Lane"
                        } else {
                            "Hide Automation Lane"
                        });
                    }
                    if automation_combo(&mut aui, "automode", &mut tr.io.automation) {
                        touched = true;
                    }
                }
                // the open lane's own header: which envelopes it shows, which one is edited, and
                // its keyframe tools (protect, clear, previous / add / next keyframe)
                if lane_h > 0.0 {
                    let lh = Rect::from_min_max(
                        pos2(head.left() + COLOR_STRIP_W + 5.0, head.bottom() + 6.0),
                        pos2(lanes.left() - 8.0, row.bottom() - 4.0),
                    );
                    let lclip = tracks_rect.intersect(lh.expand(3.0));
                    let mut lui = hui.new_child(egui::UiBuilder::new().max_rect(lh));
                    lui.set_clip_rect(lclip);
                    // no automation row in a short track header: the lane's hide button sits
                    // before Show Envelopes
                    let off = if show_auto { 0.0 } else { 22.0 };
                    if !show_auto {
                        let dr = Rect::from_min_size(lh.min, vec2(18.0, 24.0));
                        let mut dui = lui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(dr)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        dui.set_clip_rect(lclip);
                        if automation_disclosure(&mut dui, true, "Hide this track's automation lane").clicked() {
                            tr.show_vol_env = false;
                            touched = true;
                            hist = Some("Hide Automation Lane");
                        }
                    }
                    let cr = Rect::from_min_max(pos2(lh.left() + off, lh.top()), lh.max);
                    let mut cui = lui.new_child(egui::UiBuilder::new().max_rect(cr));
                    cui.set_clip_rect(lclip);
                    crate::cmenu::combo(&mut cui, cr.width(), "Show Envelopes", |ui| {
                        if crate::lanes::show_envelopes_menu(ui, tr) {
                            touched = true;
                        }
                    });
                    if lh.height() >= 56.0 {
                        let sy = if lh.height() > 110.0 {
                            lh.center().y + 10.0
                        } else {
                            lh.top() + 38.0
                        };
                        let sr = Rect::from_min_max(
                            pos2(lh.left(), sy - 11.0),
                            pos2(lh.right(), sy + 11.0),
                        );
                        let mut sui = lui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(sr)
                                .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        );
                        sui.set_clip_rect(lclip);
                        if crate::lanes::select_combo(&mut sui, "autoparam", tr, revision) {
                            touched = true;
                        }
                        crate::cw::text_as(&mut sui, "Select:", crate::cw::Look::new().muted());
                    }
                    if lh.height() >= 84.0 {
                        let br = Rect::from_min_max(pos2(lh.left(), lh.bottom() - 20.0), lh.max);
                        let mut bui = lui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(br)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        bui.set_clip_rect(lclip);
                        bui.spacing_mut().item_spacing.x = 8.0;
                        let (tch, h) = crate::lanes::lane_tools(&mut bui, tr, &mut cursor);
                        if tch {
                            touched = true;
                        }
                        if h.is_some() {
                            hist = h;
                        }
                    }
                }
            }
            if touched {
                s.touch();
            }
            if hresp.clicked() {
                let (shift, ctrl) = crate::keys::shift_and_ctrl(ui);
                // the tracks are what Delete takes now, not a clip
                pick_track(s, ti, shift, ctrl);
                header_picked = true;
            }
            crate::cmenu::context(ui, "Track", &hresp, |ui| {
                if crate::cmenu::item(ui, true, "Add Stereo Track Below", "", "").clicked() {
                    header_cmd = Some((ti, "track.add_below"));
                    ui.close();
                }
                if crate::cmenu::item(ui, true, "Delete Track", "", "").clicked() {
                    // as Edit > Delete Track does it (REVIEW item 153)
                    if s.delete_track(ti).is_some() {
                        track_removed = Some(ti);
                    }
                    hist = Some("Delete Track");
                    ui.close();
                }
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, true, if s.tracks.get(ti).map(|t| t.minimized).unwrap_or(false) {
                        "Restore Track"
                    } else {
                        "Minimize Track"
                    }, "", "")
                    .clicked()
                {
                    header_cmd = Some((ti, "track.minimize"));
                    ui.close();
                }
                for (id, l) in [("track.height_small", "Small"), ("track.height_medium", "Medium"), ("track.height_large", "Large")] {
                    if crate::cmenu::item(ui, true, &format!("Height: {l}"), "", "").clicked() {
                        header_cmd = Some((ti, id));
                        ui.close();
                    }
                }
                if crate::cmenu::item(ui, true, "Same Height for All Tracks", "", "").clicked() {
                    header_cmd = Some((ti, "track.height_to_all"));
                    ui.close();
                }
                crate::cmenu::sep(ui);
                if crate::cmenu::item(ui, true, "Group Tracks", "Ctrl+Shift+G", "").clicked() {
                    // the picked tracks, or this one when it is not among them
                    if let Some(id) = s.tracks.get(ti).map(|t| t.id)
                        && !s.picked_tracks.contains(&id)
                    {
                        s.picked_tracks.clear();
                    }
                    header_cmd = Some((ti, "track.group"));
                    ui.close();
                }
                if s.tracks.get(ti).is_some_and(|t| t.group.is_some())
                    && crate::cmenu::item(ui, true, "Ungroup Tracks", "", "").clicked()
                {
                    header_cmd = Some((ti, "track.ungroup"));
                    ui.close();
                }
            });
            if self.session.as_ref().unwrap().tracks.len() != n_tracks {
                break;
            }
        }
        // ---------- track groups: a header row above each group's tracks (fold arrow, name,
        // how many tracks, the group's Mute and Solo; colour strip to drag the group by or
        // double-click for its colour). A folded group shows its tracks' clips small in that row.
        if self.session.as_ref().is_some_and(|s| s.tracks.len() == n_tracks) {
            let heads: Vec<(usize, f32, f32)> = lay
                .rows
                .iter()
                .filter_map(|r| match r.kind {
                    crate::tgroups::RowKind::Group(gi) if r.h > 0.0 => Some((gi, r.top, r.h)),
                    _ => None,
                })
                .collect();
            for (gi, top, h) in heads {
                let row = Rect::from_min_size(pos2(full.left(), base_y + top), vec2(full.width(), h));
                if row.bottom() < tracks_rect.top() || row.top() > tracks_rect.bottom() {
                    continue;
                }
                let Some(g) = self.session.as_ref().and_then(|s| s.track_groups.get(gi)).cloned() else {
                    continue;
                };
                let s = self.session.as_ref().unwrap();
                let members = s.group_members(g.id);
                let head = Rect::from_min_max(row.min, pos2(lanes.left(), row.bottom()));
                let lane = Rect::from_min_max(pos2(lanes.left(), row.top()), row.max);
                let gcol = crate::theme::saturated(Color32::from_rgb(g.color[0], g.color[1], g.color[2]));
                // its tracks on screen: none when it is folded
                let on_screen: Vec<usize> = members.clone().filter(|&i| s.on_screen(i)).collect();
                let picked = !on_screen.is_empty()
                    && on_screen.iter().all(|&i| s.picked_tracks.contains(&s.tracks[i].id));
                clip_painter.rect_filled(head, 0.0, if picked { theme::track_head_sel() } else { theme::track_head() });
                clip_painter.rect_filled(head, 0.0, gcol.gamma_multiply(0.12));
                clip_painter.rect_filled(lane, 0.0, gcol.gamma_multiply(if g.folded { 0.16 } else { 0.08 }));
                clip_painter.rect_filled(
                    Rect::from_min_max(pos2(lanes.left() - 2.0, row.top()), pos2(lanes.left(), row.bottom())),
                    0.0,
                    theme::track_divider(),
                );
                clip_painter.line_segment(
                    [pos2(full.left(), row.bottom()), pos2(full.right(), row.bottom())],
                    Stroke::new(1.0, crate::theme::gray(12)),
                );
                // folded: each shown member's clips as small blocks in its colour, at their times
                if g.folded {
                    let shown: Vec<usize> = members.clone().filter(|&i| !s.tracks[i].hidden).collect();
                    if !shown.is_empty() {
                        let band = ((h - 8.0) / shown.len() as f32).clamp(2.0, 8.0);
                        let mut by = row.center().y - band * shown.len() as f32 * 0.5;
                        let lp = clip_painter.with_clip_rect(lane.intersect(tracks_rect));
                        for &i in &shown {
                            let t = &s.tracks[i];
                            let (_, headc, _) = clip_colors(t.color);
                            for c in &t.clips {
                                let x0 = x_of(c.start).max(lanes.left());
                                let x1 = x_of(c.end()).min(lanes.right());
                                if x1 <= x0 {
                                    continue;
                                }
                                lp.rect_filled(
                                    Rect::from_min_max(pos2(x0, by + 0.5), pos2(x1.max(x0 + 1.0), by + band - 0.5)),
                                    1.0,
                                    if c.muted { headc.gamma_multiply(0.4) } else { headc },
                                );
                            }
                            by += band;
                        }
                    }
                }
                let strip = Rect::from_min_size(head.min, vec2(COLOR_STRIP_W, h));
                clip_painter.rect_filled(strip, 0.0, gcol);
                if head.shrink2(vec2(8.0, 4.0)).intersect(tracks_rect).height() < 10.0 {
                    continue;
                }
                let hresp = ui.interact(head, ui.scope_id().with(("ghead", g.id)), Sense::click());
                let sresp = ui.interact(strip.intersect(tracks_rect), ui.scope_id().with(("gstrip", g.id)), Sense::click_and_drag());
                if sresp.hovered() || sresp.dragged() {
                    ui.ctx().set_cursor_icon(if sresp.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                }
                if sresp.double_clicked() {
                    want_color = Some((g.id, g.color));
                }
                if sresp.drag_started() {
                    self.multi_drag.drag = MDrag::GroupMove { id: g.id };
                }
                let sresp = sresp.on_hover_text("Drag to move the group with its tracks, double-click to change its colour");
                if sresp.drag_stopped() {
                    if let (MDrag::GroupMove { id }, Some(pp)) = (self.multi_drag.drag, sresp.interact_pointer_pos()) {
                        group_drop_at = Some((id, pp.y));
                    }
                    self.multi_drag.drag = MDrag::None;
                }
                let inner_h = 20.0f32.min(h - 4.0);
                let header = egui::UiBuilder::new().scope_id(ui.scope_id().with(("group_header", g.id)));
                let mut hui = ui.new_child(header.max_rect(Rect::from_min_max(
                    pos2(head.left() + COLOR_STRIP_W + 5.0, row.center().y - inner_h * 0.5),
                    pos2(head.right() - 8.0, row.center().y + inner_h * 0.5),
                )));
                hui.set_clip_rect(tracks_rect.intersect(head));
                let n = members.len();
                let s = self.session.as_mut().unwrap();
                let mut fold_click: Option<bool> = None;
                let mut touched = false;
                let mut renamed = false;
                hui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if fold_arrow(ui, g.folded).clicked() {
                        fold_click = Some(ui.input(|i| i.modifiers.alt));
                    }
                    let Some(gm) = s.track_group_mut(g.id) else { return };
                    let w = (ui.available_width() - 2.0 * 23.0 - 22.0).max(30.0);
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut gm.name)
                            .desired_width(w)
                            .font(FontId::proportional(12.0)),
                    );
                    // one undo step when the typing ends (the name it had when typing began)
                    let key = ui.scope_id().with(("group_name_was", g.id));
                    if r.gained_focus() {
                        let was = g.name.clone();
                        ui.data_mut(|d| d.insert_temp(key, was));
                    }
                    if r.changed() {
                        touched = true;
                    }
                    if r.lost_focus() {
                        let was: Option<String> = ui.data(|d| d.get_temp(key));
                        renamed = was.is_some_and(|w| w != gm.name);
                    }
                    ui.label(egui::RichText::new(format!("{n}")).small().color(theme::text_dim()))
                        .on_hover_text(format!("{n} track{} in the group", if n == 1 { "" } else { "s" }));
                    if letter_toggle(ui, &mut gm.mute, "M", mute_on(), "Mute the group (every track of it)") {
                        touched = true;
                        hist = Some("Mute Group");
                    }
                    if letter_toggle(ui, &mut gm.solo, "S", solo_on(), "Solo the group (as if every track of it were soloed)") {
                        touched = true;
                        hist = Some("Solo Group");
                    }
                });
                if touched {
                    s.touch();
                }
                if renamed {
                    hist = Some("Rename Group");
                }
                // folding is a view change: never an undo step
                match fold_click {
                    Some(true) => {
                        s.fold_all_groups(!g.folded);
                    }
                    Some(false) => {
                        s.set_group_folded(g.id, !g.folded);
                    }
                    None => {}
                }
                if hresp.clicked() {
                    // the group's tracks on screen are picked (what Delete and the track commands
                    // take); a folded group has none: its first track just becomes the current
                    // one, for the group commands
                    s.picked_tracks = on_screen.iter().map(|&i| s.tracks[i].id).collect();
                    s.selected_track = on_screen.first().copied().unwrap_or(members.start);
                    s.master_selected = false;
                    header_picked = true;
                }
                crate::cmenu::context(ui, "Track Group", &hresp, |ui| {
                    if crate::cmenu::item(ui, true, if g.folded { "Open Group" } else { "Fold Group" }, "", "").clicked() {
                        header_cmd = Some((members.start, "track.group_fold"));
                        ui.close();
                    }
                    if crate::cmenu::item(ui, true, "Fold or Unfold All Groups", "", "").clicked() {
                        header_cmd = Some((members.start, "track.group_fold_all"));
                        ui.close();
                    }
                    crate::cmenu::sep(ui);
                    if crate::cmenu::item(ui, true, "Ungroup Tracks", "", "").clicked() {
                        header_cmd = Some((members.start, "track.ungroup"));
                        ui.close();
                    }
                    if crate::cmenu::item(ui, true, "Delete Group...", "", "").clicked() {
                        header_cmd = Some((members.start, "track.group_delete"));
                        ui.close();
                    }
                });
            }
        }
        if header_picked {
            self.multi_drag.key_sel.clear();
        }
        if let Some(gone) = track_removed {
            self.forget_track_windows();
            // the deleted row's places leave this frame's lists: kept, they sent a click or a
            // drop there to the track that took its index (the rows after it are drawn next
            // frame; ISSUES #430)
            for v in [&mut lane_rects, &mut clip_rects] {
                if gone < v.len() {
                    v.remove(gone);
                }
            }
            if gone < auto_rects.len() {
                auto_rects.remove(gone);
            }
            ui.ctx().request_repaint();
        }
        if let Some((ti, id)) = header_cmd {
            if let Some(s) = self.session.as_mut() {
                s.selected_track = ti;
                s.master_selected = false;
            }
            let ctx = ui.ctx().clone();
            self.exec_or_status(id, &ctx);
        }
        if let Some((id, color)) = want_color {
            self.dialog = Some(crate::app::Dialog::TrackColor { track: id, color });
        }
        // a dropped track goes between the rows around the pointer: into a group (under its
        // header, between its members, over the lower half of its last one) or outside; a
        // folded group takes nothing (the drop goes above or below it)
        if let Some((from, y, copy)) = track_drop
            && let Some(s) = self.session.as_mut()
        {
            let d = crate::tgroups::track_drop(s, &crate::tgroups::rows(s), y - base_y);
            if copy {
                // Alt+drag: a copy of the track (its clips and effects) goes where it was dropped
                if let Some(src) = s.tracks.get(from).cloned() {
                    let (tid, mut nid) = (s.id(), s.next_id + 1);
                    let mut copy = crate::workflows::duplicate_track(&src, format!("{} copy", src.name), tid, &mut nid);
                    copy.group = d.group;
                    s.next_id = nid.max(s.next_id);
                    let to = d.to.min(s.tracks.len());
                    s.tracks.insert(to, copy);
                    s.selected_track = to;
                    s.picked_tracks.clear();
                    s.touch();
                    hist = Some("Duplicate Track");
                }
            } else if s.move_track_to(from, d.to, d.group) {
                hist = Some("Move Track");
            }
        }
        // a dropped group goes between the other groups and ungrouped tracks
        if let Some((id, y)) = group_drop_at
            && let Some(s) = self.session.as_mut()
        {
            let (to, _) = crate::tgroups::group_drop(s, &crate::tgroups::rows(s), y - base_y);
            if s.move_group_to(id, to) {
                hist = Some("Move Group");
            }
        }
        if matches!(hist, Some("Move Track" | "Duplicate Track" | "Move Group")) {
            self.forget_track_picks();
        }
        // while a track or a group is dragged, a line shows where it will land: set in, in the
        // group's colour and with a tick at its start, when it lands inside a group
        if let (MDrag::TrackMove { .. } | MDrag::GroupMove { .. }, Some(pp), Some(s)) =
            (self.multi_drag.drag, ui.ctx().pointer_latest_pos(), self.session.as_ref())
        {
            let lay_now = crate::tgroups::rows(s);
            let (mark_y, inside) = match self.multi_drag.drag {
                MDrag::GroupMove { .. } => (crate::tgroups::group_drop(s, &lay_now, pp.y - base_y).1, None),
                _ => {
                    let d = crate::tgroups::track_drop(s, &lay_now, pp.y - base_y);
                    (d.mark_y, d.group.and_then(|g| s.track_group(g)).map(|g| g.color))
                }
            };
            let y = base_y + mark_y;
            match inside {
                Some(c) => {
                    let col = crate::theme::saturated(Color32::from_rgb(c[0], c[1], c[2]));
                    let x0 = full.left() + crate::tgroups::GROUP_INDENT + COLOR_STRIP_W;
                    clip_painter.line_segment([pos2(x0, y), pos2(lanes.right(), y)], Stroke::new(3.0, col));
                    clip_painter.line_segment([pos2(x0, y - 6.0), pos2(x0, y + 6.0)], Stroke::new(3.0, col));
                }
                None => {
                    clip_painter.line_segment(
                        [pos2(full.left(), y), pos2(lanes.right(), y)],
                        Stroke::new(2.0, theme::accent()),
                    );
                }
            }
        }
        if let Some((ti, slot)) = want_slot {
            if let Some(s) = &mut self.session {
                s.selected_track = ti;
                s.master_selected = false;
            }
            self.rack_clip_tab = false;
            self.rack_window = Some((crate::rack::RackTarget::Track(ti), slot));
        }
        match want_eq {
            Some(u64::MAX) => self.dialog = Some(crate::app::Dialog::Preferences),
            Some(id) => {
                // another track's EQ in its place: what was changed in the one before is a step
                if self.track_eq_window.is_some_and(|w| w != id) && std::mem::take(&mut self.extra.track_eq_changed) && self.session_unrecorded() {
                    self.session_push("Track EQ");
                }
                self.track_eq_window = Some(id)
            }
            None => {}
        }
        if let Some(ti) = want_rack {
            if let Some(s) = &mut self.session {
                s.selected_track = ti;
            }
            self.show_panel(crate::workspace::PanelId::EffectsRack);
        }
        let n_tracks = self.session.as_ref().unwrap().tracks.len();
        lane_rects.truncate(n_tracks);
        clip_rects.truncate(n_tracks);
        auto_rects.truncate(n_tracks);
        // every envelope drawn this frame, for the keyframe layer
        let mut key_views: Vec<KeyView> = vec![];
        let (kv_xl, kv_v0, kv_pps) = (lanes.left(), view.0, lanes.width() as f64 / span.max(1e-12));
        let direct_tool = self.tool == Tool::Direct;

        // ---------- clips
        let show_env = self.show_env;
        let show_pan = self.show_pan_env;
        let selected_clip = self.session.as_ref().unwrap().selected_clip;
        // the whole picked set is highlighted, not just the clip picked last
        let sel_clips: Vec<u64> = self
            .session
            .as_ref()
            .map(|s| s.selected_clips.clone())
            .unwrap_or_default();
        // the fades actually heard (auto crossfades included), by clip id
        let eff: std::collections::HashMap<u64, (f64, f64, bool, bool)> = self
            .session
            .as_ref()
            .map(|s| {
                s.tracks
                    .iter()
                    .flat_map(|t| {
                        t.clips
                            .iter()
                            .map(|c| c.id)
                            .zip(crate::session::effective_fades(t))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut hits: Vec<(Rect, u64, usize)> = vec![];
        let stretch_handles = self.stretch_mode;
        let drag_now = self.multi_drag.drag;
        // crossfade curves (both the fade-out and the fade-in over an overlap), drawn on top
        let mut xfade_lines: Vec<(Rect, Vec<egui::Pos2>)> = vec![];
        {
            let s = self.session.as_ref().unwrap();
            // once per frame, not once per grouped clip (ISSUES #558)
            let group_numbers = s.group_numbers();
            for (ti, t) in s.tracks.iter().enumerate() {
                let Some(lane) = clip_rects.get(ti) else {
                    continue;
                };
                if !s.on_screen(ti) {
                    // a hidden or folded track's clips are neither drawn nor hit
                    hits.extend(t.clips.iter().map(|c| (Rect::NOTHING, c.id, ti)));
                    continue;
                }
                let (bg, headc, wavec) = clip_colors(t.color);
                for c in &t.clips {
                    let x0 = x_of(c.start);
                    let x1 = x_of(c.end());
                    if x1 < lanes.left() || x0 > lanes.right() {
                        hits.push((Rect::NOTHING, c.id, ti));
                        continue;
                    }
                    let cr = Rect::from_min_max(
                        pos2(x0, lane.top() + 2.0),
                        pos2(x1.max(x0 + 2.0), lane.bottom() - 2.0),
                    );
                    hits.push((cr, c.id, ti));
                    let vis = cr.intersect(lanes).intersect(tracks_rect);
                    if !vis.is_positive() {
                        continue;
                    }
                    let cp = clip_painter.with_clip_rect(vis);
                    let sel = selected_clip == Some(c.id) || sel_clips.contains(&c.id);
                    // A selected clip keeps its track colour, only lighter.
                    let lighter = crate::theme::lighter;
                    let body_col = if c.muted {
                        crate::theme::gray(40)
                    } else if sel {
                        lighter(bg, 0.22)
                    } else {
                        bg
                    };
                    let wave_col = if c.muted {
                        crate::theme::gray(90)
                    } else if sel {
                        lighter(wavec, 0.35)
                    } else {
                        wavec
                    };
                    cp.rect_filled(cr, 0.0, body_col);
                    let hb = Rect::from_min_max(cr.min, pos2(cr.right(), cr.top() + CLIP_HEADER));
                    cp.rect_filled(hb, 0.0, if sel { lighter(headc, 0.22) } else { headc });
                    // a grouped clip shows its group's number before its name (ISSUES.md #320)
                    let mut name_x = cr.left() + 5.0;
                    if let Some(n) = s.groups.get(&c.id).and_then(|g| group_numbers.get(g).copied()) {
                        let label = format!("G{n}");
                        let w = 8.0 + 6.0 * label.len() as f32;
                        let badge = Rect::from_min_size(pos2(cr.left() + 3.0, hb.top() + 2.0), egui::vec2(w, hb.height() - 4.0));
                        cp.rect_filled(badge, 3.0, Color32::from_black_alpha(110));
                        cp.text(badge.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(9.0), Color32::WHITE);
                        name_x = badge.right() + 4.0;
                    }
                    // the header's texts never run into each other (a short or zoomed-out clip
                    // drew its name over its gain and length): the gain and the stretched length
                    // at the right while they fit beside some of the name, the name cut to what
                    // is left
                    let pct = 100.0 / c.speed.max(1e-6);
                    let mut right_items: Vec<(String, Color32)> = vec![];
                    if c.gain_db.abs() > 0.05 {
                        right_items.push((format!("{:+.1} dB", c.gain_db), Color32::WHITE));
                    }
                    // stretched clips show their length as a share of the original
                    if (pct - 100.0).abs() > 0.05 {
                        right_items.push((format!("{pct:.1}%"), Color32::from_rgb(255, 220, 120)));
                    }
                    let galleys: Vec<_> = right_items.into_iter().map(|(t, col)| cp.layout_no_wrap(t, FontId::proportional(9.5), col)).collect();
                    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x).collect();
                    let (spots, name_w) = header_layout(name_x, cr.right() - 22.0, &widths, 36.0);
                    for (g, spot) in galleys.into_iter().zip(spots) {
                        if let Some(right) = spot {
                            let y = hb.center().y - g.size().y / 2.0;
                            cp.galley(pos2(right - g.size().x, y), g, Color32::WHITE);
                        }
                    }
                    if let Some(name) = fit_end(&cp, &c.name, FontId::proportional(10.5), name_w) {
                        let g = cp.layout_no_wrap(name, FontId::proportional(10.5), Color32::WHITE);
                        cp.galley(pos2(name_x, hb.center().y - g.size().y / 2.0), g, Color32::WHITE);
                    }
                    if stretch_handles {
                        for (corner, left) in [(cr.left_top(), true), (cr.right_top(), false)] {
                            let d = if left { 1.0 } else { -1.0 };
                            let tri = vec![
                                corner + vec2(d * 1.0, 1.0),
                                corner + vec2(d * 11.0, 1.0),
                                corner + vec2(d * 1.0, 11.0),
                            ];
                            cp.add(egui::Shape::convex_polygon(
                                tri,
                                crate::theme::gray(235),
                                Stroke::new(1.0, crate::theme::gray(30)),
                            ));
                        }
                    }
                    if let MDrag::StretchL { id, .. } | MDrag::StretchR { id, .. } = drag_now
                        && id == c.id {
                            clip_painter.text(
                                pos2(cr.center().x, cr.center().y),
                                egui::Align2::CENTER_CENTER,
                                format!("{pct:.1}%"),
                                FontId::proportional(16.0),
                                Color32::WHITE,
                            );
                        }
                    // waveform
                    if let Some(f) = self.file(c.file_id) {
                        let body = Rect::from_min_max(pos2(cr.left(), hb.bottom()), cr.max);
                        let nch = f.data.channels().clamp(1, 2);
                        let h = body.height() / nch as f32;
                        let g = audio::undb(c.gain_db);
                        // map session time to source time: source = offset + (t - start)
                        let s0 = c.offset + (view.0 - c.start) * c.speed;
                        let s1 = c.offset + (view.1 - c.start) * c.speed;
                        let full_lane = Rect::from_min_max(
                            pos2(lanes.left(), body.top()),
                            pos2(lanes.right(), body.bottom()),
                        );
                        let wp = cp.with_clip_rect(vis.intersect(body));
                        for ch in 0..nch {
                            let lane_r = Rect::from_min_size(
                                pos2(full_lane.left(), full_lane.top() + ch as f32 * h),
                                vec2(full_lane.width(), h),
                            );
                            // the zero (-inf) line sits under the waveform
                            let zy = lane_r.center().y;
                            let zero_col = if sel && !c.muted {
                                crate::theme::gray(70)
                            } else {
                                theme::zero_line()
                            };
                            wp.line_segment(
                                [pos2(vis.left(), zy), pos2(vis.right(), zy)],
                                Stroke::new(1.0, zero_col),
                            );
                            draw_wave(&wp, lane_r, &f.data, &f.peaks, ch, s0, s1, g, wave_col, self.prefs.show_rms.then(|| lighter(wave_col, 0.45)));
                        }
                    }
                    // fades (effective: an overlap gives a balanced crossfade spanning it)
                    let (efin, efout, xin, xout) = eff
                        .get(&c.id)
                        .copied()
                        .unwrap_or((c.fade_in, c.fade_out, false, false));
                    let body_top = cr.top() + CLIP_HEADER;
                    let cc = &c.curves;
                    let curve = |a: f64, b: f64, rising: bool, x: bool| -> Vec<egui::Pos2> {
                        let (pts, hs) = if rising {
                            (&cc.fin_pts, &cc.fin_h)
                        } else {
                            (&cc.fout_pts, &cc.fout_h)
                        };
                        let shape = if rising { cc.fin_shape } else { cc.fout_shape };
                        (0..=60)
                            .map(|k| {
                                let f = k as f64 / 60.0;
                                let g = curves::fade_gain(
                                    pts,
                                    hs,
                                    if rising { f } else { 1.0 - f },
                                    &|u| crate::session::shaped_fade(u, x, shape),
                                );
                                pos2(
                                    x_of(a + (b - a) * f),
                                    cr.bottom() - g * (cr.bottom() - body_top),
                                )
                            })
                            .collect()
                    };
                    let fcol = Color32::from_rgb(200, 170, 70);
                    // fade points: keyframes on the fade curve (fraction from the silent end, gain)
                    let fade_area = Rect::from_min_max(pos2(cr.left(), body_top), cr.max);
                    let fclip = Rect::from_min_max(
                        pos2(lanes.left(), body_top - 1.0),
                        pos2(lanes.right(), cr.bottom() + 1.0),
                    )
                    .intersect(tracks_rect);
                    // a fade's keyframes: `scale` is the fade's length, negative for a fade out
                    let fade_view = |target, origin, scale| KeyView {
                        target,
                        area: fade_area,
                        clip: fclip,
                        kind: VKind::Fade,
                        origin,
                        scale,
                        voff: 0.0,
                        tmin: 0.0,
                        tmax: 1.0,
                        col: crate::theme::gray(235),
                        xl: kv_xl,
                        v0: kv_v0,
                        pps: kv_pps,
                        editable: true,
                    };
                    if efin > 0.0 && (!cc.fin_pts.is_empty() || direct_tool) {
                        key_views.push(fade_view(EnvTarget::FadeIn(c.id), c.start, efin));
                    }
                    if efout > 0.0 && (!cc.fout_pts.is_empty() || direct_tool) {
                        key_views.push(fade_view(EnvTarget::FadeOut(c.id), c.end(), -efout));
                    }
                    // a fade's shading from the clip's top corner (`corner`) down to the curve
                    // `pts` (drawn from the fade's start, so a fade out's is walked backwards);
                    // the curve of a crossfade (`xf`) waits for the overlay pass, as the
                    // neighbouring clip covers this part
                    let mut fade_shade = |corner: f32, pts: Vec<Pos2>, backwards: bool, xf: bool| {
                        let mut shade = vec![pos2(corner, body_top)];
                        if backwards {
                            shade.extend(pts.iter().rev().copied());
                        } else {
                            shade.extend(pts.iter().copied());
                        }
                        cp.add(egui::Shape::Path(egui::epaint::PathShape {
                            points: shade,
                            closed: true,
                            fill: Color32::from_rgba_unmultiplied(0, 0, 0, if xf { 40 } else { 90 }),
                            stroke: Stroke::NONE.into(),
                        }));
                        if xf {
                            xfade_lines.push((fclip, pts));
                        } else {
                            cp.add(egui::Shape::line(pts, Stroke::new(1.0, fcol)));
                        }
                    };
                    if efin > 0.0 {
                        fade_shade(cr.left(), curve(c.start, c.start + efin, true, xin), false, xin);
                    }
                    if efout > 0.0 {
                        fade_shade(cr.right(), curve(c.end() - efout, c.end(), false, xout), true, xout);
                    }
                    // fade handles
                    let hi = pos2(x_of(c.start + efin).max(cr.left() + 5.0), body_top + 1.0);
                    let ho = pos2(x_of(c.end() - efout).min(cr.right() - 5.0), body_top + 1.0);
                    for hp in [hi, ho] {
                        cp.rect_filled(
                            Rect::from_center_size(hp + vec2(0.0, 4.0), vec2(10.0, 10.0)),
                            0.0,
                            crate::theme::gray(225),
                        );
                        cp.rect_stroke(
                            Rect::from_center_size(hp + vec2(0.0, 4.0), vec2(10.0, 10.0)),
                            0.0,
                            Stroke::new(1.0, crate::theme::gray(40)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    // volume icon (bottom left): drag it up/down to make the clip louder/quieter
                    if cr.width() > 30.0 && cr.height() > 30.0 {
                        let gr = gain_icon_rect(cr);
                        let active = matches!(self.multi_drag.drag, MDrag::ClipGain { id, .. } if id == c.id);
                        let hover = ui
                            .ctx()
                            .pointer_hover_pos()
                            .map(|p| gr.expand(3.0).contains(p))
                            .unwrap_or(false);
                        let col = if active || hover {
                            Color32::WHITE
                        } else {
                            crate::theme::gray(205)
                        };
                        for k in 0..4 {
                            let h = 3.0 + k as f32 * 2.2;
                            let x = gr.left() + 1.0 + k as f32 * 3.2;
                            cp.rect_filled(
                                Rect::from_min_max(
                                    pos2(x, gr.bottom() - h),
                                    pos2(x + 2.0, gr.bottom()),
                                ),
                                0.0,
                                col,
                            );
                        }
                        if active || hover {
                            let txt = format!("{:+.1} dB", c.gain_db);
                            cp.text(
                                pos2(gr.right() + 5.0, gr.center().y),
                                egui::Align2::LEFT_CENTER,
                                txt,
                                FontId::proportional(11.0),
                                Color32::WHITE,
                            );
                        }
                    }
                    let kclip = key_clip(cr, tracks_rect);
                    if show_env {
                        let body = clip_body(cr);
                        let g = c.gain_db;
                        let pts = env_line(
                            &c.env,
                            &c.curves.env_h,
                            &|t| x_of(c.start + t),
                            &|v| env_y(body, v + g),
                            cr.left(),
                            cr.right(),
                            0.0,
                        );
                        cp.add(egui::Shape::line(pts, Stroke::new(1.2, VOL_COL)));
                        key_views.push(KeyView {
                            target: EnvTarget::ClipVol(c.id),
                            area: body,
                            clip: kclip,
                            kind: VKind::Vol,
                            origin: c.start,
                            scale: 1.0,
                            voff: g,
                            tmin: 0.0,
                            tmax: c.len,
                            col: VOL_COL,
                            xl: kv_xl,
                            v0: kv_v0,
                            pps: kv_pps,
                            editable: true,
                        });
                    }
                    if show_pan {
                        let body = clip_body(cr);
                        // a little see-through so the zero line under a centred pan line still shows
                        let pcol = Color32::from_rgba_unmultiplied(90, 165, 255, 190);
                        let pts = env_line(
                            &c.pan_env,
                            &c.curves.pan_h,
                            &|t| x_of(c.start + t),
                            &|v| pan_y(body, v),
                            cr.left(),
                            cr.right(),
                            0.0,
                        );
                        cp.add(egui::Shape::line(pts, Stroke::new(1.2, pcol)));
                        key_views.push(KeyView {
                            target: EnvTarget::ClipPan(c.id),
                            area: body,
                            clip: kclip,
                            kind: VKind::Pan,
                            origin: c.start,
                            scale: 1.0,
                            voff: 0.0,
                            tmin: 0.0,
                            tmax: c.len,
                            col: pan_col(),
                            xl: kv_xl,
                            v0: kv_v0,
                            pps: kv_pps,
                            editable: true,
                        });
                    }
                    cp.rect_stroke(
                        cr,
                        0.0,
                        Stroke::new(
                            if sel { 1.5 } else { 1.0 },
                            if sel {
                                Color32::WHITE
                            } else {
                                crate::theme::gray(10)
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        for (clip, pts) in xfade_lines {
            let xp = clip_painter.with_clip_rect(clip);
            xp.add(egui::Shape::line(
                pts,
                Stroke::new(1.6, Color32::from_rgb(200, 180, 60)),
            ));
        }

        // ---------- automation lanes, opened under their tracks by the chevron left of Read
        // (track index, lane rect, the edited envelope's line on screen, and its scale where it is a
        // setting's: a lane's setting is looked at once per frame; ISSUES #1005)
        let mut auto_lanes: Vec<(usize, Rect, Vec<egui::Pos2>, Option<VKind>)> = vec![];
        {
            let s = self.session.as_ref().unwrap();
            for (ti, t) in s.tracks.iter().enumerate() {
                let Some(Some(full_r)) = auto_rects.get(ti).copied() else {
                    continue;
                };
                let vis = full_r.intersect(tracks_rect);
                if !vis.is_positive() {
                    continue;
                }
                let lp = clip_painter.with_clip_rect(vis);
                paint_lane_bg(&lp, full_r);
                let r = full_r.shrink2(vec2(0.0, 3.0));
                let read = t.io.automation != 0;
                let a = &t.auto;
                let (mut edit_line, mut edit_kind) = (vec![], None);
                // the extra parameters (Mute, rack, Track EQ, effect settings) under the main pair
                for (pi, prm) in a.params.iter().enumerate() {
                    if !prm.shown {
                        continue;
                    }
                    let editing = a.param == 2 && a.sel == prm.key;
                    let look = t.lane_look(prm);
                    let kind = crate::lanes::kind_of(prm, &look);
                    let base = crate::lanes::param_color(pi);
                    let col = if !read {
                        crate::theme::gray(120)
                    } else if editing {
                        base
                    } else {
                        base.gamma_multiply(0.45)
                    };
                    let empty = look.value.unwrap_or(look.min);
                    let y_of = |v: f32| crate::keys::y_of(kind, r, v);
                    let line =
                        env_line(&prm.env, &prm.hs, &x_of, &y_of, r.left(), r.right(), empty);
                    lp.add(egui::Shape::line(
                        line.clone(),
                        Stroke::new(if editing { 1.5 } else { 1.0 }, col),
                    ));
                    if editing {
                        lp.text(
                            pos2(r.left() + 6.0, r.bottom() - 3.0),
                            egui::Align2::LEFT_BOTTOM,
                            &look.label,
                            FontId::proportional(9.5),
                            col,
                        );
                        (edit_line, edit_kind) = (line, Some(kind));
                    }
                    key_views.push(KeyView {
                        target: EnvTarget::TrackParam(t.id, pi as u32),
                        area: r,
                        clip: vis,
                        kind,
                        origin: 0.0,
                        scale: 1.0,
                        voff: 0.0,
                        tmin: 0.0,
                        tmax: f64::MAX / 4.0,
                        col: base,
                        xl: kv_xl,
                        v0: kv_v0,
                        pps: kv_pps,
                        editable: editing && !a.lock,
                    });
                }
                // the other envelope first (dimmed), the selected one on top
                for pan in [a.param != 1, a.param == 1] {
                    let shown = if pan { a.show_pan } else { a.show_vol };
                    if !shown {
                        continue;
                    }
                    let editing = a.param < 2 && (a.param == 1) == pan;
                    let (env, hs) = if pan {
                        (&a.pan_env, &a.pan_h)
                    } else {
                        (&t.vol_env, &a.vol_h)
                    };
                    let line = paint_auto_env(&lp, r, env, hs, &x_of, pan, editing, read);
                    if editing {
                        edit_line = line;
                    }
                    key_views.push(KeyView {
                        target: if pan {
                            EnvTarget::TrackPan(t.id)
                        } else {
                            EnvTarget::TrackVol(t.id)
                        },
                        area: r,
                        clip: vis,
                        kind: if pan { VKind::Pan } else { VKind::Vol },
                        origin: 0.0,
                        scale: 1.0,
                        voff: 0.0,
                        tmin: 0.0,
                        tmax: f64::MAX / 4.0,
                        col: if pan { pan_col() } else { VOL_COL },
                        xl: kv_xl,
                        v0: kv_v0,
                        pps: kv_pps,
                        editable: editing && !a.lock,
                    });
                }
                if a.lock {
                    lp.text(
                        pos2(r.left() + 6.0, r.top() + 4.0),
                        egui::Align2::LEFT_TOP,
                        "\u{1f512} protected",
                        FontId::proportional(9.5),
                        theme::text_dim(),
                    );
                }
                auto_lanes.push((ti, full_r, edit_line, edit_kind));
            }
        }

        // ---------- time selection overlay
        if let Some((a, b)) = selection {
            let xa = x_of(a).max(lanes.left());
            let xb = x_of(b).min(lanes.right());
            if xb > xa {
                clip_painter.rect_filled(
                    Rect::from_min_max(pos2(xa, tracks_rect.top()), pos2(xb, tracks_rect.bottom())),
                    0.0,
                    crate::theme::gray_a(255, 28),
                );
                p.rect_filled(
                    Rect::from_min_max(pos2(xa, ruler.bottom() - 4.0), pos2(xb, ruler.bottom())),
                    0.0,
                    theme::accent(),
                );
            }
        }

        // ---------- interaction
        let resp = ui.interact(
            lanes.intersect(tracks_rect),
            egui::Id::unique("multitrack timeline canvas"),
            Sense::click_and_drag(),
        );
        // craft-ui's runtime: the timeline is this window's document canvas while it shows, so
        // the keys a focused editor takes (Escape and Enter among them) stay in egui's input;
        // with nothing else focused the canvas takes the focus for the same reason
        // (after the canvas, so the edge takes the drag where the two meet)
        // the edge between the track headers and the clips: drag to make the headers wider or
        // narrower (double-click: back to the default width). Its grab zone is the headers' right
        // end, over the tracks' level meters, and never reaches into the lanes: a clip starting
        // at zero keeps its left edge for trimming
        {
            let edge = header_edge_zone(full.left() + header_w, tracks_rect);
            let er = ui.interact(edge, ui.scope_id().with("track_header_edge"), Sense::click_and_drag());
            if er.hovered() || er.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if er.dragged() {
                let w = (self.prefs.track_header_w + er.drag_delta().x).clamp(TRACK_HEADER_MIN_W, TRACK_HEADER_MAX_W);
                self.prefs.track_header_w = w;
            }
            // the zone lies on the headers (over their meters): a plain click there is still the
            // header's, and picks its track as a click on the header does
            if er.clicked() {
                let row = er
                    .interact_pointer_pos()
                    .and_then(|p| lane_rects.iter().position(|r| p.y >= r.top() && p.y < r.bottom()));
                if let (Some(ti), Some(s)) = (row, self.session.as_mut()) {
                    let (shift, ctrl) = crate::keys::shift_and_ctrl(ui);
                    pick_track(s, ti, shift, ctrl);
                    self.multi_drag.key_sel.clear();
                }
            }
            if er.double_clicked() {
                self.prefs.track_header_w = crate::prefs::Prefs::default().track_header_w;
            }
            if er.drag_stopped() || er.double_clicked() {
                self.save_prefs();
            }
            let _ = er.on_hover_text("Drag to make the track headers wider or narrower; double-click for the default width");
        }
        self.host_editor_canvas(ui, resp.id);
        // the border under each track's clips makes the track taller or shorter; the border
        // under an open automation lane changes the lane's height. A double-click on either gives
        // every track this track's height (under the lane: its lane's height too).
        for (ti, lr) in lane_rects.iter().enumerate() {
            // a track off screen has no border: its zone lay on the border of the visible track
            // above it and, registered later, took that track's drags
            let Some(tid) = self.session.as_ref().filter(|s| s.on_screen(ti)).map(|s| s.tracks[ti].id) else {
                continue;
            };
            let cb = clip_rects
                .get(ti)
                .map(|r| r.bottom())
                .unwrap_or(lr.bottom());
            let has_lane = matches!(auto_rects.get(ti), Some(Some(_)));
            for (lane_border, yb) in [(false, cb), (true, lr.bottom())] {
                if lane_border && !has_lane {
                    continue;
                }
                let zone = Rect::from_min_max(
                    pos2(full.left() + 4.0, yb - 3.0),
                    pos2(lanes.right(), yb + 3.0),
                )
                .intersect(tracks_rect);
                if !zone.is_positive() {
                    continue;
                }
                let zr = ui.interact(
                    zone,
                    ui.scope_id().with(("track_border", tid, lane_border)),
                    Sense::click_and_drag(),
                );
                if zr.hovered() || zr.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                }
                if zr.drag_started() {
                    let y0 = ui
                        .input(|i| i.pointer.press_origin())
                        .map(|p| p.y)
                        .unwrap_or(yb);
                    let t = self.session.as_ref().and_then(|s| s.tracks.get(ti));
                    self.multi_drag.drag = if lane_border {
                        MDrag::LaneH {
                            start_h: t.map(|t| t.auto.lane_h).unwrap_or(120.0),
                            start_y: y0,
                        }
                    } else {
                        let h = t
                            .map(|t| {
                                if t.minimized {
                                    crate::session::MIN_TRACK_H
                                } else {
                                    t.height
                                }
                            })
                            .unwrap_or(96.0);
                        MDrag::TrackH {
                            start_h: h,
                            start_y: y0,
                            before: t.map(|t| (t.height, t.minimized)).unwrap_or((h, false)),
                        }
                    };
                }
                if zr.dragged()
                    && let (Some(pp), Some(t)) = (zr.interact_pointer_pos(), self.session.as_mut().and_then(|s| s.tracks.get_mut(ti)))
                    {
                        match self.multi_drag.drag {
                            MDrag::TrackH { start_h, start_y, .. } => {
                                t.minimized = false;
                                t.height = (start_h + pp.y - start_y).clamp(40.0, 600.0);
                            }
                            MDrag::LaneH { start_h, start_y } => {
                                t.auto.lane_h = (start_h + pp.y - start_y).clamp(40.0, 600.0);
                            }
                            _ => {}
                        }
                    }
                if zr.drag_stopped() {
                    // a resized track is its own undo step, so undoing a later change keeps the
                    // height; a drag that changed nothing adds (or renames) no step
                    if let MDrag::TrackH { before, .. } = self.multi_drag.drag
                        && self
                            .session
                            .as_ref()
                            .and_then(|s| s.tracks.get(ti))
                            .is_some_and(|t| (t.height, t.minimized) != before)
                    {
                        self.session_push("Resize Track");
                    }
                    self.multi_drag.drag = MDrag::None;
                }
                if zr.double_clicked() {
                    // the double-clicked border stays under the mouse
                    self.height_to_all(ti, lane_border, yb - tracks_rect.top());
                }
                let _ = zr.on_hover_text(if lane_border {
                    "Drag to make the automation lane taller or shorter; double-click to give every track this track's height and lane height"
                } else {
                    "Drag to make the track taller or shorter; double-click to give every track this height"
                });
            }
        }

        // The automation lanes are registered after the clip area, so their clicks win (and the
        // keyframes, registered later still, win over the lanes). Like the original: click on the
        // selected envelope's line to add a keyframe there (drag to place it), click elsewhere
        // to deselect keyframes.
        let mut auto_hist: Option<&'static str> = None;
        let snap_rate = self.session_rate();
        let snap_time = |x: f32| -> f64 { (t_of(x).max(0.0) * snap_rate).round() / snap_rate };
        for (ti, full_r, line, kind) in &auto_lanes {
            let r = full_r.shrink2(vec2(0.0, 3.0));
            // 3 points short of each edge: the borders over and under the lane (registered
            // earlier) keep their whole zones, so a press right on a border resizes; the
            // keyframes, registered later, stay clickable there
            let aresp = ui.interact(
                full_r.shrink2(vec2(0.0, 3.0)).intersect(tracks_rect),
                ui.scope_id().with(("autolane", *ti)),
                Sense::click_and_drag(),
            );
            let (target, kind, locked) = {
                let t = &self.session.as_ref().unwrap().tracks[*ti];
                let kind = kind.unwrap_or_else(|| crate::lanes::edited(t).1);
                (crate::lanes::edited_target(t), kind, t.auto.lock)
            };
            let on_line = |p: egui::Pos2| !line.is_empty() && dist_to_line(line, p) < 6.0;
            if let Some(hp) = aresp.hover_pos() {
                ui.ctx().set_cursor_icon(if on_line(hp) && !locked {
                    egui::CursorIcon::Crosshair
                } else {
                    egui::CursorIcon::Default
                });
            }
            let value_at = |y: f32| crate::keys::v_at(kind, r, y);
            let add = |s: &mut crate::session::Session, pp: egui::Pos2, dragged: bool| -> Option<usize> {
                let tr = s.tracks.get_mut(*ti)?;
                let add = if dragged { crate::lanes::add_dragged_key } else { crate::lanes::add_key };
                let i = add(tr, snap_time(pp.x), value_at(pp.y));
                s.selected_track = *ti;
                s.master_selected = false;
                s.touch();
                Some(i)
            };
            if aresp.clicked()
                && let Some(pp) = aresp.interact_pointer_pos() {
                    if on_line(pp) && !locked {
                        if let Some(s) = self.session.as_mut()
                            && let Some(i) = add(s, pp, false)
                        {
                            self.multi_drag.key_sel.only(target, i);
                        }
                        auto_hist = Some("Add Automation Keyframe");
                    } else {
                        self.multi_drag.key_sel.clear();
                        if let Some(s) = self.session.as_mut() {
                            s.selected_track = *ti;
                            s.master_selected = false;
                        }
                    }
                }
            if aresp.drag_started() && !locked
                && let Some(pp) = ui
                    .input(|i| i.pointer.press_origin())
                    .or(aresp.interact_pointer_pos())
                    && on_line(pp)
                        && let Some(idx) = self.session.as_mut().and_then(|s| add(s, pp, true)) {
                            self.multi_drag.key_sel.only(target, idx);
                            self.multi_drag.drag = MDrag::AutoPoint { track: *ti, idx };
                        }
            if aresp.dragged()
                && let (Some(pp), MDrag::AutoPoint { track, idx }) =
                    (aresp.interact_pointer_pos(), self.multi_drag.drag)
                    && track == *ti {
                        // Shift locks the point to the main 8 directions, like clips and keyframes
                        let pp = crate::keys::shift_snap(ui, pp);
                        if let Some(s) = self.session.as_mut() {
                            if let Some((e, _)) = crate::keys::env_mut(s, target) {
                                crate::workflows::move_auto_point(
                                    e,
                                    idx,
                                    snap_time(pp.x),
                                    value_at(pp.y),
                                );
                            }
                            s.touch();
                        }
                    }
            if aresp.drag_stopped()
                && let MDrag::AutoPoint { track, idx } = self.multi_drag.drag
                && track == *ti
            {
                self.multi_drag.drag = MDrag::None;
                // (one undo step, with the range the lane has from now on; the keyframe stays selected
                // when that put others before it)
                if let Some(s) = self.session.as_mut() {
                    let at = crate::keys::env_mut(s, target).and_then(|(e, _)| e.get(idx).copied());
                    if let Some(t) = s.tracks.get_mut(*ti) {
                        crate::lanes::settle_edited(t);
                    }
                    if let Some(i) = crate::keys::env_mut(s, target).and_then(|(e, _)| e.iter().position(|k| Some(k.0) == at.map(|k| k.0))) {
                        self.multi_drag.key_sel.only(target, i);
                    }
                }
                auto_hist = Some("Edit Automation");
            }
        }
        let stretch_mode = self.stretch_mode;
        let razor = self.tool == Tool::Razor;
        // the clip under a point (topmost), whatever part of it
        let clip_at = |pp: egui::Pos2| -> Option<u64> {
            hits.iter()
                .rev()
                .find(|(r, _, _)| r.contains(pp))
                .map(|(_, id, _)| *id)
        };
        let hit_test = |s: &crate::session::Session, pp: egui::Pos2| -> (Hit, Option<usize>) {
            let track = lane_rects
                .iter()
                // a hidden track's row has no height: never the one under the pointer
                .position(|r| r.height() > 0.0 && (r.contains(pp) || (pp.y >= r.top() && pp.y < r.bottom())));
            // on a fade curve (a crossfade's hidden fade-out too): click there to shape it
            if !razor {
                for (r, id, _) in hits.iter().rev() {
                    let Some(c) = s.find_clip(*id).map(|(t, ci)| &s.tracks[t].clips[ci]) else {
                        continue;
                    };
                    let (efin, efout, xin, xout) = eff
                        .get(id)
                        .copied()
                        .unwrap_or((c.fade_in, c.fade_out, false, false));
                    let body_top = r.top() + CLIP_HEADER;
                    if pp.y < body_top - 2.0 || pp.y > r.bottom() {
                        continue;
                    }
                    let gy = |g: f32| r.bottom() - g * (r.bottom() - body_top);
                    // leave the fade handles at the top corners to their own drag
                    let near_handle = pp.y < r.top() + 30.0
                        && ((pp.x - x_of(c.start + efin).max(r.left() + 5.0)).abs() < 11.0
                            || (pp.x - x_of(c.end() - efout).min(r.right() - 5.0)).abs() < 11.0);
                    if near_handle {
                        continue;
                    }
                    if efin > 0.0 && pp.x >= x_of(c.start) && pp.x <= x_of(c.start + efin) {
                        let f = ((t_of(pp.x) - c.start) / efin).clamp(0.0, 1.0);
                        let g = curves::fade_gain(&c.curves.fin_pts, &c.curves.fin_h, f, &|u| {
                            crate::session::shaped_fade(u, xin, c.curves.fin_shape)
                        });
                        if (gy(g) - pp.y).abs() < 5.0 {
                            return (Hit::FadeLine(*id, false), track);
                        }
                    }
                    if efout > 0.0 && pp.x >= x_of(c.end() - efout) && pp.x <= x_of(c.end()) {
                        let f = ((c.end() - t_of(pp.x)) / efout).clamp(0.0, 1.0);
                        let g = curves::fade_gain(&c.curves.fout_pts, &c.curves.fout_h, f, &|u| {
                            crate::session::shaped_fade(u, xout, c.curves.fout_shape)
                        });
                        if (gy(g) - pp.y).abs() < 5.0 {
                            return (Hit::FadeLine(*id, true), track);
                        }
                    }
                }
            }
            // the clip under the pointer first: where two clips touch, the side of the seam the
            // pointer is on decides whose edge it takes (a clip's reach past its own edge never
            // takes its neighbour's last pixels)
            for (r, id, _) in hit_order(&hits, pp).into_iter().map(|i| &hits[i]) {
                if !r.expand(4.0).contains(pp) {
                    continue;
                }
                let Some(c) = s.find_clip(*id).map(|(t, ci)| &s.tracks[t].clips[ci]) else {
                    continue;
                };
                // the razor cuts wherever it lands on a clip
                if razor && r.contains(pp) {
                    return (Hit::Body(*id), track);
                }
                // stretch handles on both top corners while global clip stretching is on
                if stretch_mode && pp.y < r.top() + 14.0 {
                    if pp.x - r.left() < 12.0 {
                        return (Hit::StretchL(*id), track);
                    }
                    if r.right() - pp.x < 12.0 {
                        return (Hit::StretchR(*id), track);
                    }
                }
                if gain_icon_rect(*r).expand(3.0).contains(pp) {
                    return (Hit::Gain(*id), track);
                }
                let (efin, efout, _, _) = eff
                    .get(id)
                    .copied()
                    .unwrap_or((c.fade_in, c.fade_out, false, false));
                let fi = x_of(c.start + efin).max(r.left() + 5.0);
                let fo = x_of(c.end() - efout).min(r.right() - 5.0);
                let hy = r.top() + 20.0;
                if (pp.x - fi).abs() < 9.0 && (pp.y - hy).abs() < 9.0 {
                    return (Hit::FadeIn(*id), track);
                }
                if (pp.x - fo).abs() < 9.0 && (pp.y - hy).abs() < 9.0 {
                    return (Hit::FadeOut(*id), track);
                }
                if show_pan && pp.y > r.top() + CLIP_HEADER {
                    let body = clip_body(*r);
                    for (i, (et, ep)) in c.pan_env.iter().enumerate() {
                        if pos2(x_of(c.start + et), pan_y(body, *ep)).distance(pp) < 9.0 {
                            return (Hit::PanPoint(*id, i), track);
                        }
                    }
                }
                if show_env && pp.y > r.top() + CLIP_HEADER {
                    let body = clip_body(*r);
                    for (i, (et, ed)) in c.env.iter().enumerate() {
                        if pos2(x_of(c.start + et), env_y(body, *ed + c.gain_db)).distance(pp) < 9.0
                        {
                            return (Hit::EnvPoint(*id, i), track);
                        }
                    }
                    let ly = env_y(
                        body,
                        crate::session::env_db(&c.env, t_of(pp.x) - c.start) + c.gain_db,
                    );
                    if (pp.y - ly).abs() < 6.0 && pp.x - r.left() >= 7.0 && r.right() - pp.x >= 7.0
                    {
                        return (Hit::EnvLine(*id), track);
                    }
                }
                if show_pan && pp.y > r.top() + CLIP_HEADER {
                    let body = clip_body(*r);
                    let ly = pan_y(
                        body,
                        crate::session::env_db(&c.pan_env, t_of(pp.x) - c.start),
                    );
                    if (pp.y - ly).abs() < 6.0 && pp.x - r.left() >= 7.0 && r.right() - pp.x >= 7.0
                    {
                        return (Hit::PanLine(*id), track);
                    }
                }
                match edge_at(*r, lanes, pp) {
                    Some(false) => return (Hit::LeftEdge(*id), track),
                    Some(true) => return (Hit::RightEdge(*id), track),
                    None => {}
                }
                if pp.y < r.top() + CLIP_HEADER {
                    return (Hit::Header(*id), track);
                }
                return (Hit::Body(*id), track);
            }
            (Hit::None, track)
        };
        if let Some(hp) = resp.hover_pos() {
            let (h, _) = hit_test(self.session.as_ref().unwrap(), hp);
            let icon = match (h, self.tool) {
                (Hit::StretchL(_) | Hit::StretchR(_), _) => egui::CursorIcon::ResizeColumn,
                (Hit::LeftEdge(_) | Hit::RightEdge(_), _) => egui::CursorIcon::ResizeHorizontal,
                // a fade handle drags both ways: sideways its length, up/down its curve
                (Hit::FadeIn(_) | Hit::FadeOut(_), _) => egui::CursorIcon::Move,
                (Hit::Gain(_), _) => egui::CursorIcon::ResizeVertical,
                (Hit::EnvPoint(..) | Hit::PanPoint(..), _) => egui::CursorIcon::Move,
                (Hit::FadeLine(..), _) => egui::CursorIcon::Crosshair,
                (Hit::PanLine(_), _) => egui::CursorIcon::Crosshair,
                (Hit::EnvLine(_), _) => egui::CursorIcon::Crosshair,
                (Hit::Body(_) | Hit::Header(_), Tool::Razor) => egui::CursorIcon::Crosshair,
                (Hit::Body(_) | Hit::Header(_), Tool::Move) | (Hit::Header(_), _) => {
                    egui::CursorIcon::Grab
                }
                (Hit::Body(_), Tool::Slip) => egui::CursorIcon::ResizeColumn,
                _ => egui::CursorIcon::Text,
            };
            ui.ctx().set_cursor_icon(icon);
        }
        // trim brackets: the clip edge a press would trim (and the one being trimmed) shows a
        // bracket enclosing the clip, "[" on its left edge and "]" on its right; at a seam
        // between touching clips only the edge the pointer's side takes
        {
            let edge = match &self.multi_drag.drag {
                MDrag::TrimL { id } => Some((*id, false)),
                MDrag::TrimR { id } => Some((*id, true)),
                MDrag::None => resp.hover_pos().and_then(|hp| match hit_test(self.session.as_ref().unwrap(), hp).0 {
                    Hit::LeftEdge(id) => Some((id, false)),
                    Hit::RightEdge(id) => Some((id, true)),
                    _ => None,
                }),
                _ => None,
            };
            if let Some((id, right)) = edge
                && let Some(r) = hit_rect(&hits, id).filter(|r| r.is_positive()) {
                    let p = ui.painter().with_clip_rect(lanes.intersect(tracks_rect));
                    paint_trim_bracket(&p, r, lanes, right, theme::accent());
                }
        }
        let snap_px = self.prefs.snapping_distance();
        let snap_prefs = self.prefs.clone();
        let snapping = self.snapping;
        // the targets as the drag began this frame (the cursor and view may change below)
        let (snap_cursor, snap_view) = (cursor, view);
        // the dragged clip's own edges are left out by clip (not by position), so an edge that
        // has landed on another clip's edge, on any track, stays snapped to it
        let snap = |s: &crate::session::Session, t: f64, exclude: Option<u64>, len: f64| -> f64 {
            if !snapping {
                return t;
            }
            let mut best = t;
            let mut bd = snap_px as f64 / lanes.width() as f64 * span;
            let pts = collect_snap_targets_except(
                s,
                &snap_prefs,
                snap_cursor,
                snap_view.1 - snap_view.0,
                lanes.width(),
                snap_view,
                exclude,
            );
            for p in pts {
                for cand in [p, p - len] {
                    if (cand - t).abs() < bd {
                        bd = (cand - t).abs();
                        best = cand;
                    }
                }
            }
            best
        };
        let srate = self.session_rate();
        // snap a time to the session's sample grid (clip ends meet exactly on sample points)
        let on_grid = move |t: f64| (t * srate).round() / srate;
        // Sticky snapping, with the mouse's help: a drag holds the snap target it landed on
        // until it travels past the snapping distance (so an inch of drag does not unsnap it),
        // and a fast mouse (`speed`, in points per second) is not pulled to a snap it cannot
        // stop for (the drag only follows the pointer when it is still moving gently).
        let sticky_snap = |s: &crate::session::Session, raw: f64, id: u64, len: f64, speed: f32| {
            if speed > snap_px * 60.0 || !snapping {
                on_grid(raw)
            } else {
                let sn = snap(s, raw, Some(id), len);
                on_grid(if (sn - raw).abs() > 1e-12 { sn } else { raw })
            }
        };
        let middle = ui.input(|i| i.pointer.middle_down());
        if resp.drag_started() && !middle {
            // hit-test where the button went down, not where the drag was recognised
            if let Some(pp) = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos())
            {
                let t = t_of(pp.x).max(0.0);
                let (h, track) = hit_test(self.session.as_ref().unwrap(), pp);
                let s = self.session.as_mut().unwrap();
                if let Some(tk) = track {
                    s.selected_track = tk;
                }
                self.multi_drag.drag = match (h, self.tool) {
                    // the razor only cuts (on click); dragging with it does nothing to clips
                    (_, Tool::Razor) => MDrag::None,
                    (Hit::StretchL(id), _) => match s.find_clip(id) {
                        Some((a, b)) => {
                            let c = &s.tracks[a].clips[b];
                            MDrag::StretchL {
                                id,
                                end: c.end(),
                                orig_len: c.len,
                                orig_speed: c.speed,
                                orig_fades: (c.fade_in, c.fade_out),
                            }
                        }
                        None => MDrag::None,
                    },
                    (Hit::StretchR(id), _) => match s.find_clip(id) {
                        Some((a, b)) => {
                            let c = &s.tracks[a].clips[b];
                            MDrag::StretchR {
                                id,
                                orig_len: c.len,
                                orig_speed: c.speed,
                                orig_fades: (c.fade_in, c.fade_out),
                            }
                        }
                        None => MDrag::None,
                    },
                    (Hit::LeftEdge(id), _) => {
                        self.multi_drag.trim_begin(s, id);
                        MDrag::TrimL { id }
                    }
                    (Hit::RightEdge(id), _) => {
                        self.multi_drag.trim_begin(s, id);
                        MDrag::TrimR { id }
                    }
                    (Hit::FadeIn(id), _) => {
                        let sh = s.clip_mut(id).map(|c| c.curves.fin_shape).unwrap_or(0.0);
                        self.multi_drag.fade_start = (pp.y, sh);
                        MDrag::FadeIn { id }
                    }
                    (Hit::FadeOut(id), _) => {
                        let sh = s.clip_mut(id).map(|c| c.curves.fout_shape).unwrap_or(0.0);
                        self.multi_drag.fade_start = (pp.y, sh);
                        MDrag::FadeOut { id }
                    }
                    (Hit::Gain(id), _) => match s.clip_mut(id) {
                        Some(c) => MDrag::ClipGain {
                            id,
                            y0: pp.y,
                            db0: c.gain_db,
                        },
                        None => MDrag::None,
                    },
                    (Hit::EnvPoint(id, idx), _) => MDrag::Env { id, idx },
                    (Hit::PanPoint(id, idx), _) => MDrag::PanEnv { id, idx },
                    (Hit::FadeLine(id, out), _) => {
                        match fade_point_at(s, &eff, id, out, t, pp, &hits) {
                            Some(idx) => {
                                s.touch();
                                self.multi_drag.changed = true;
                                self.multi_drag.key_sel.only(
                                    if out {
                                        EnvTarget::FadeOut(id)
                                    } else {
                                        EnvTarget::FadeIn(id)
                                    },
                                    idx,
                                );
                                MDrag::FadePt { id, out, idx }
                            }
                            None => MDrag::None,
                        }
                    }
                    (Hit::PanLine(id), _) => {
                        let body_y = hit_body(&hits, id);
                        match (s.clip_mut(id), body_y) {
                            (Some(c), Some(body)) => {
                                let idx = insert_line_key(c, true, t, body, pp.y);
                                s.touch();
                                self.multi_drag.changed = true;
                                self.multi_drag.key_sel.only(EnvTarget::ClipPan(id), idx);
                                MDrag::PanEnv { id, idx }
                            }
                            _ => MDrag::None,
                        }
                    }
                    (Hit::EnvLine(id), _) => {
                        let body_y = hit_body(&hits, id);
                        match (s.clip_mut(id), body_y) {
                            (Some(c), Some(body)) => {
                                let idx = insert_line_key(c, false, t, body, pp.y);
                                s.touch();
                                self.multi_drag.changed = true;
                                self.multi_drag.key_sel.only(EnvTarget::ClipVol(id), idx);
                                MDrag::Env { id, idx }
                            }
                            _ => MDrag::None,
                        }
                    }
                    (Hit::Body(id), Tool::Slip) => {
                        let off = s.clip_mut(id).map(|c| c.offset).unwrap_or(0.0);
                        MDrag::Slip {
                            id,
                            grab: t,
                            orig_offset: off,
                        }
                    }
                    (Hit::Body(id), Tool::Move)
                    | (Hit::Header(id), Tool::Move | Tool::TimeSel | Tool::Slip | Tool::Direct) => {
                        let (st, tk) = s
                            .find_clip(id)
                            .map(|(tk, ci)| (s.tracks[tk].clips[ci].start, tk))
                            .unwrap_or((0.0, 0));
                        MDrag::Move {
                            id,
                            grab: t - st,
                            orig_start: st,
                            orig_track: tk,
                        }
                    }
                    _ => MDrag::TimeSel { anchor: t },
                };
                // several picked clips drag as one unit: record who moves with the clip
                // in hand, and where each of them sits now
                if let MDrag::Move { id, .. } = self.multi_drag.drag
                    && self.multi_drag.crew.is_empty() {
                        self.multi_drag.crew = s.drag_crew(id);
                    }
                // Alt+drag moves a copy of the whole unit and leaves the originals in place
                if let (
                    MDrag::Move {
                        id,
                        grab,
                        orig_start,
                        orig_track,
                    },
                    true,
                ) = (self.multi_drag.drag, ui.input(|i| i.modifiers.alt))
                {
                    let crew = self.multi_drag.crew.clone();
                    let mut copies: Vec<(u64, f64, usize)> = vec![];
                    let mut new_ids: Vec<u64> = vec![];
                    let mut grabbed: Option<u64> = None;
                    for (cid, cst, _ctrk) in crew {
                        if let Some((a, b)) = s.find_clip(cid) {
                            let nid = s.id();
                            let mut c = s.tracks[a].clips[b].clone();
                            c.id = nid;
                            s.tracks[a].clips.push(c);
                            copies.push((nid, cst, a));
                            new_ids.push(nid);
                            if cid == id {
                                grabbed = Some(nid);
                            }
                        }
                    }
                    if let Some(nid) = grabbed {
                        // the copies become the selection; the originals stay put
                        s.selected_clips = new_ids;
                        s.selected_clip = Some(nid);
                        s.touch();
                        self.multi_drag.changed = true;
                        self.multi_drag.crew = copies;
                        self.multi_drag.drag = MDrag::Move {
                            id: nid,
                            grab,
                            orig_start,
                            orig_track,
                        };
                    }
                }
                match self.multi_drag.drag {
                    MDrag::Move { id, .. } => {
                        s.selected_clip = Some(id);
                        // a multi-selection keeps its picked clips through the drag (the
                        // crew already carries the grabbed clip's group with it); a clip
                        // grabbed outside the selection picks up its group as before
                        if !s.selected_clips.contains(&id) || s.selected_clips.len() == 1 {
                            s.select_group_of(id);
                        }
                        // a clip picked last is what Delete removes, not a keyframe picked before
                        self.multi_drag.key_sel.clear();
                    }
                    MDrag::TrimL { id }
                    | MDrag::TrimR { id }
                    | MDrag::FadeIn { id }
                    | MDrag::FadeOut { id }
                    | MDrag::ClipGain { id, .. }
                    | MDrag::Slip { id, .. }
                    | MDrag::StretchL { id, .. }
                    | MDrag::StretchR { id, .. } => {
                        s.selected_clip = Some(id);
                        s.select_group_of(id);
                        // a clip picked last is what Delete removes, not a keyframe picked before
                        self.multi_drag.key_sel.clear();
                    }
                    // dragging a keyframe (or one just added on a line) selects it, not its clip
                    MDrag::Env { .. } | MDrag::PanEnv { .. } | MDrag::FadePt { .. } => {
                        s.clear_selected_clips();
                    }
                    _ => {}
                }
            }
        }
        if resp.dragged() && !middle
            && let Some(pp) = resp.interact_pointer_pos() {
                let drag = self.multi_drag.drag;
                // the readout stays by the real pointer
                let real_pp = pp;
                // Ctrl held: clips, edges, fades and gain follow the mouse at a fifth of its speed
                let pp = if drag.is_object_drag() {
                    let ctrl = crate::keys::ctrl_or_cmd(ui);
                    self.fine_pos(pp, ctrl)
                } else {
                    pp
                };
                // Shift locks the drag to the main 8 directions: a clip, keyframe or handle
                // grabbed with Shift moves along one straight line only, so a mostly-upward
                // drag moves straight up and a mostly-rightward one straight right
                let pp = if drag.is_object_drag() {
                    crate::keys::shift_snap(ui, pp)
                } else {
                    pp
                };
                let t = on_grid(t_of(pp.x).max(0.0));
                let mut snapped: Option<f64> = None;
                // a trimmed or stretched clip edge snaps like a moved clip: to the other clips'
                // starts and ends on every track (above and below too), markers, the playhead...
                let t = match drag {
                    MDrag::TrimL { id }
                    | MDrag::TrimR { id }
                    | MDrag::StretchL { id, .. }
                    | MDrag::StretchR { id, .. } => {
                        let vel = ui.input(|i| i.pointer.velocity());
                        let fast = vel.length() > self.prefs.snapping_distance() * 60.0;
                        let sn = if fast || !snapping {
                            t
                        } else {
                            on_grid(snap(self.session.as_ref().unwrap(), t, Some(id), 0.0))
                        };
                        self.multi_drag.edge_snap = ((sn - t).abs() > 1e-12).then_some(sn);
                        sn
                    }
                    _ => t,
                };
                if let MDrag::Move { id, grab, .. } = drag {
                    let len = self
                        .session
                        .as_ref()
                        .unwrap()
                        .find_clip(id)
                        .map(|(a, b)| self.session.as_ref().unwrap().tracks[a].clips[b].len)
                        .unwrap_or(0.0);
                    let raw = (t - grab).max(0.0);
                    let speed = ui.input(|i| i.pointer.velocity().length());
                    snapped = Some(sticky_snap(self.session.as_ref().unwrap(), raw, id, len, speed));
                }
                let s = self.session.as_mut().unwrap();
                match drag {
                    MDrag::Move { id, .. } => {
                        let mut new_start = snapped.unwrap_or(0.0);
                        if let Some((ti, ci)) = s.find_clip(id) {
                            // the whole crew — every picked clip plus the grabbed clip's
                            // group — moves as one rigid unit
                            let mut crew = self.multi_drag.crew.clone();
                            if !crew.iter().any(|(c, _, _)| *c == id) {
                                // a drag without a crew (the session changed under it)
                                // still moves the clip in hand on its own
                                crew.push((id, s.tracks[ti].clips[ci].start, ti));
                            }
                            let (orig0, otrk0) = match crew.iter().find(|(c, _, _)| *c == id) {
                                Some((_, st, tr)) => (*st, *tr),
                                None => (s.tracks[ti].clips[ci].start, ti),
                            };
                            // none of the unit may go before the start of the timeline
                            let earliest = crew.iter().map(|(_, st, _)| *st).fold(orig0, f64::min);
                            new_start = new_start.max(orig0 - earliest);
                            let delta = new_start - orig0;
                            // one row for the clip in hand: the track under the pointer, a
                            // new one below the last, or its own when the pointer left the
                            // tracks or is over a folded group
                            let under = crate::tgroups::drop_place(s, pp.y - base_y);
                            let below_last = under == Some(crate::app::NEW_TRACK) && pp.y < tracks_rect.bottom();
                            let made = self.multi_drag.new_track.and_then(|tid| s.tracks.iter().position(|t| t.id == tid));
                            let target = if below_last {
                                match made {
                                    Some(i) => Some(i),
                                    None => {
                                        let stereo = s.tracks[ti].stereo;
                                        let i = s.add_track(stereo);
                                        self.multi_drag.new_track = Some(s.tracks[i].id);
                                        Some(i)
                                    }
                                }
                            } else {
                                // the track made for this drag, left and empty: gone again
                                // (it is the last one, so no other row moves)
                                if let Some(i) = made
                                    && under != Some(i)
                                    && s.tracks[i].clips.is_empty()
                                {
                                    s.delete_track(i);
                                    self.multi_drag.new_track = None;
                                }
                                under.filter(|t| *t < s.tracks.len())
                            };
                            // the shift counts the tracks on screen only: no clip of the unit
                            // lands on one out of sight
                            let shown = s.on_screen_tracks();
                            let place = |t: usize| shown.iter().position(|&i| i == t).map(|p| p as i64);
                            let shift = target.and_then(place).zip(place(otrk0)).map_or(0, |(to, from)| to - from);
                            for (cid, ost, otrk) in crew {
                                let Some((ct, cc)) = s.find_clip(cid) else {
                                    continue;
                                };
                                s.tracks[ct].clips[cc].start = (ost + delta).max(0.0);
                                // the unit keeps its shape across the rows too; a clip on a
                                // track off screen (one of a clip group) keeps its track
                                let row = place(otrk).map_or(otrk, |p| shown[(p + shift).clamp(0, shown.len() as i64 - 1) as usize]);
                                if row != ct {
                                    let c = s.tracks[ct].clips.remove(cc);
                                    s.tracks[row].clips.push(c);
                                    if cid == id {
                                        s.selected_track = row;
                                    }
                                }
                            }
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::StretchR {
                        id,
                        orig_len,
                        orig_speed,
                        orig_fades,
                    } => {
                        // stretching: the same audio over a longer or shorter time
                        if let Some(c) = s.clip_mut(id) {
                            let nl = (t - c.start).max(0.02);
                            c.len = nl;
                            c.speed = (orig_speed * orig_len / nl).clamp(0.1, 10.0);
                            c.len = orig_len * orig_speed / c.speed;
                            (c.fade_in, c.fade_out) = crate::session::fit_fades(orig_fades.0, orig_fades.1, c.len);
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::StretchL {
                        id,
                        end,
                        orig_len,
                        orig_speed,
                        orig_fades,
                    } => {
                        if let Some(c) = s.clip_mut(id) {
                            let nl = (end - t).max(0.02);
                            c.speed = (orig_speed * orig_len / nl).clamp(0.1, 10.0);
                            c.len = orig_len * orig_speed / c.speed;
                            c.start = (end - c.len).max(0.0);
                            (c.fade_in, c.fade_out) = crate::session::fit_fades(orig_fades.0, orig_fades.1, c.len);
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    // a grouped clip's trim trims the rest of its group by the same amount
                    // (ISSUES.md #320)
                    MDrag::TrimL { id } => {
                        if s.find_clip(id).is_some() {
                            self.multi_drag.trim_from(s, id, true);
                            s.trim_group_start(id, t);
                            self.multi_drag.trim_done(s, id);
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::TrimR { id } => {
                        if s.find_clip(id).is_some() {
                            let files = &self.files;
                            self.multi_drag.trim_from(s, id, false);
                            s.trim_group_end(id, t, |fid| files.iter().find(|f| f.id == fid).map(|f| f.data.duration()));
                            self.multi_drag.trim_done(s, id);
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::FadeIn { id } => {
                        let (y0, sh0) = self.multi_drag.fade_start;
                        if let Some(c) = s.clip_mut(id) {
                            // a dragged fade is the person's own length from now on (it may end
                            // before the overlap with the next clip does); up/down bends its curve
                            c.auto_in = false;
                            c.fade_in = (t - c.start).min(c.len - c.fade_out).max(0.0);
                            c.curves.fin_shape = fade_shape_drag(sh0, y0, pp.y);
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::FadeOut { id } => {
                        let (y0, sh0) = self.multi_drag.fade_start;
                        if let Some(c) = s.clip_mut(id) {
                            c.auto_out = false;
                            c.fade_out = (c.end() - t).min(c.len - c.fade_in).max(0.0);
                            c.curves.fout_shape = fade_shape_drag(sh0, y0, pp.y);
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::ClipGain { id, y0, db0 } => {
                        if let Some(c) = s.clip_mut(id) {
                            c.gain_db = clip_gain_drag(db0, y0, pp.y);
                            self.multi_drag.readout = Some((
                                real_pp,
                                format!(
                                    "Clip gain {:+.1} dB   ({:+.1} dB)",
                                    c.gain_db,
                                    c.gain_db - db0
                                ),
                            ));
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::Slip {
                        id,
                        grab,
                        orig_offset,
                    } => {
                        let file_len = s.find_clip(id).and_then(|(a, b)| {
                            let fid = s.tracks[a].clips[b].file_id;
                            self.files
                                .iter()
                                .find(|f| f.id == fid)
                                .map(|f| f.data.duration())
                        });
                        if let Some(c) = s.clip_mut(id) {
                            c.offset = slip_offset(orig_offset, t - grab, c.len, c.speed, file_len.unwrap_or(c.offset + c.len * c.speed));
                            s.touch();
                            self.multi_drag.changed = true;
                        }
                    }
                    MDrag::Env { id, idx } => {
                        let body = hit_body(&hits, id);
                        if let (Some(c), Some(body)) = (s.clip_mut(id), body)
                            && idx < c.env.len() {
                                let lo = if idx > 0 { c.env[idx - 1].0 } else { 0.0 };
                                let hi = if idx + 1 < c.env.len() {
                                    c.env[idx + 1].0
                                } else {
                                    c.len
                                };
                                c.env[idx] = (
                                    (t - c.start).max(lo).min(hi),
                                    env_db_at(body, pp.y) - c.gain_db,
                                );
                                self.multi_drag.readout = Some((
                                    real_pp,
                                    crate::keys::value_text(
                                        crate::keys::VKind::Vol,
                                        c.env[idx].1 + c.gain_db,
                                    ),
                                ));
                                s.touch();
                                self.multi_drag.changed = true;
                            }
                    }
                    MDrag::FadePt { id, out, idx } => {
                        let (efin, efout) = eff.get(&id).map(|e| (e.0, e.1)).unwrap_or((0.0, 0.0));
                        let body = hit_body(&hits, id);
                        if let (Some(c), Some(body)) = (s.clip_mut(id), body) {
                            let (pts, len, x) = if out {
                                (
                                    &mut c.curves.fout_pts,
                                    efout,
                                    (c.start + c.len - t) / efout.max(1e-9),
                                )
                            } else {
                                (&mut c.curves.fin_pts, efin, (t - c.start) / efin.max(1e-9))
                            };
                            if idx < pts.len() && len > 0.0 {
                                let lo = if idx > 0 { pts[idx - 1].0 + 1e-3 } else { 1e-3 };
                                let hi = if idx + 1 < pts.len() {
                                    pts[idx + 1].0 - 1e-3
                                } else {
                                    1.0 - 1e-3
                                };
                                let g = ((body.bottom() - pp.y) / body.height().max(1.0))
                                    .clamp(0.0, 1.0);
                                pts[idx] = (if hi > lo { x.clamp(lo, hi) } else { lo }, g);
                                self.multi_drag.readout = Some((
                                    real_pp,
                                    crate::keys::value_text(crate::keys::VKind::Fade, g),
                                ));
                                s.touch();
                                self.multi_drag.changed = true;
                            }
                        }
                    }
                    MDrag::PanEnv { id, idx } => {
                        let body = hit_body(&hits, id);
                        if let (Some(c), Some(body)) = (s.clip_mut(id), body)
                            && idx < c.pan_env.len() {
                                let lo = if idx > 0 { c.pan_env[idx - 1].0 } else { 0.0 };
                                let hi = if idx + 1 < c.pan_env.len() {
                                    c.pan_env[idx + 1].0
                                } else {
                                    c.len
                                };
                                c.pan_env[idx] =
                                    ((t - c.start).max(lo).min(hi), pan_at(body, pp.y));
                                self.multi_drag.readout = Some((
                                    real_pp,
                                    crate::keys::value_text(
                                        crate::keys::VKind::Pan,
                                        c.pan_env[idx].1,
                                    ),
                                ));
                                s.touch();
                                self.multi_drag.changed = true;
                            }
                    }
                    MDrag::TimeSel { anchor } => {
                        let (a, b) = if t < anchor { (t, anchor) } else { (anchor, t) };
                        selection = if b - a > 0.0 { Some((a, b)) } else { None };
                        cursor = a;
                    }
                    _ => {}
                }
                // auto-scroll horizontally at edges
                if pp.x > lanes.right() - 20.0 {
                    let d = span * 0.015;
                    view = (view.0 + d, view.1 + d);
                } else if pp.x < lanes.left() + 20.0 && view.0 > 0.0 {
                    let d = (span * 0.015).min(view.0);
                    view = (view.0 - d, view.1 - d);
                }
                ui.ctx().request_repaint();
            }
        if resp.drag_stopped() {
            let label = match self.multi_drag.drag {
                MDrag::Move { .. } => Some(if self.multi_drag.crew.len() > 1 {
                    "Move Clips"
                } else {
                    "Move Clip"
                }),
                MDrag::StretchL { .. } | MDrag::StretchR { .. } => Some("Stretch Clip"),
                MDrag::TrimL { .. } | MDrag::TrimR { .. } => Some("Trim Clip"),
                MDrag::FadeIn { .. } | MDrag::FadeOut { .. } => Some("Clip Fade"),
                MDrag::FadePt { .. } => Some("Shape Fade"),
                MDrag::ClipGain { .. } => Some("Clip Volume"),
                MDrag::Slip { .. } => Some("Slip Clip"),
                MDrag::Env { .. } => Some("Clip Volume Envelope"),
                MDrag::PanEnv { .. } => Some("Clip Pan Envelope"),
                _ => None,
            };
            if let (Some(l), true) = (label, self.multi_drag.changed) {
                hist = Some(l);
            }
            self.multi_drag.end();
        }
        if resp.clicked()
            && let Some(pp) = resp.interact_pointer_pos() {
                let t = t_of(pp.x).max(0.0);
                let (h, track) = hit_test(self.session.as_ref().unwrap(), pp);
                let (shift, ctrl) =
                    crate::keys::shift_and_ctrl(ui);
                let s = self.session.as_mut().unwrap();
                s.picked_tracks.clear();
                if let Some(tk) = track {
                    s.selected_track = tk;
                }
                // the razor cuts on the sample grid, anywhere on a clip (also on one cut before)
                let razor_hit = if self.tool == Tool::Razor {
                    clip_at(pp)
                } else {
                    None
                };
                // Shift and Ctrl pick a selection where the black mouse tool grabs: anywhere
                // with the Move tool, and on a clip's top bar with any tool (the one grab zone
                // every tool shares). Elsewhere the tool keeps its own click.
                let grab = self.tool == Tool::Move || matches!(h, Hit::Header(_));
                match (h, self.tool) {
                    (_, Tool::Razor) if razor_hit.is_some() || shift => {
                        let t = on_grid(t);
                        if shift {
                            let ids: Vec<u64> = s
                                .tracks
                                .iter()
                                .flat_map(|tr| tr.clips.iter())
                                .filter(|c| c.start < t && c.end() > t)
                                .map(|c| c.id)
                                .collect();
                            for i in ids {
                                s.split_clip(i, t);
                            }
                        } else if let Some(id) = razor_hit {
                            s.split_clip(id, t);
                        }
                        hist = Some("Split");
                    }
                    (Hit::StretchL(id) | Hit::StretchR(id) | Hit::Gain(id), _) => {
                        pick_clip(s, id, grab, shift, ctrl);
                        self.multi_drag.key_sel.clear();
                    }
                    (Hit::FadeLine(id, out), _) => {
                        if let Some(idx) = fade_point_at(s, &eff, id, out, t, pp, &hits) {
                            s.touch();
                            self.multi_drag.key_sel.only(
                                if out {
                                    EnvTarget::FadeOut(id)
                                } else {
                                    EnvTarget::FadeIn(id)
                                },
                                idx,
                            );
                            hist = Some("Add Fade Point");
                            s.clear_selected_clips();
                        } else {
                            pick_clip(s, id, grab, shift, ctrl);
                            self.multi_drag.key_sel.clear();
                        }
                    }
                    (Hit::None, _) => {
                        // Shift picks every empty span of the row — or drops the span
                        // clicked when it is already picked — and Ctrl toggles the span
                        // clicked; both with the black mouse tool only
                        if self.tool == Tool::Move && (shift || ctrl) {
                            if let Some(tk) = track {
                                if shift {
                                    s.select_row_gaps(tk, t);
                                } else {
                                    s.toggle_gap(tk, t);
                                }
                                self.multi_drag.key_sel.clear();
                            }
                        } else {
                            s.clear_selected_clips();
                            selection = None;
                            cursor = t;
                            self.multi_drag.key_sel.clear();
                        }
                    }
                    (Hit::EnvLine(id), _) => {
                        let body = hit_body(&hits, id);
                        if let (Some(c), Some(body)) = (s.clip_mut(id), body) {
                            let idx = insert_line_key(c, false, t, body, pp.y);
                            self.multi_drag.key_sel.only(EnvTarget::ClipVol(id), idx);
                            hist = Some("Add Envelope Point");
                        }
                        // the new keyframe is the selection, not the clip it is on
                        s.clear_selected_clips();
                    }
                    (Hit::EnvPoint(..) | Hit::PanPoint(..), _) => {
                        // the keyframe layer picks the keyframe; the clip is not selected with it
                        s.clear_selected_clips();
                    }
                    (Hit::PanLine(id), _) => {
                        let body = hit_body(&hits, id);
                        if let (Some(c), Some(body)) = (s.clip_mut(id), body) {
                            let idx = insert_line_key(c, true, t, body, pp.y);
                            self.multi_drag.key_sel.only(EnvTarget::ClipPan(id), idx);
                            hist = Some("Add Pan Point");
                        }
                        s.clear_selected_clips();
                    }
                    (
                        Hit::Body(id)
                        | Hit::Header(id)
                        | Hit::LeftEdge(id)
                        | Hit::RightEdge(id)
                        | Hit::FadeIn(id)
                        | Hit::FadeOut(id),
                        _,
                    ) => {
                        pick_clip(s, id, grab, shift, ctrl);
                        // the clip clicked last is what Delete removes, not a keyframe from before
                        self.multi_drag.key_sel.clear();
                        if self.tool == Tool::TimeSel {
                            cursor = t;
                            selection = None;
                        }
                    }
                }
            }
        if resp.double_clicked()
            && let Some(pp) = resp.interact_pointer_pos() {
                let h = hit_test(self.session.as_ref().unwrap(), pp).0;
                if let Hit::PanPoint(id, idx) = h {
                    if let Some(c) = self.session.as_mut().and_then(|s| s.clip_mut(id)) {
                        curves::remove_key(&mut c.pan_env, &mut c.curves.pan_h, idx);
                    }
                    hist = Some("Remove Pan Point");
                } else if let Hit::EnvPoint(id, idx) = h {
                    if let Some(c) = self.session.as_mut().and_then(|s| s.clip_mut(id)) {
                        curves::remove_key(&mut c.env, &mut c.curves.env_h, idx);
                    }
                    hist = Some("Remove Envelope Point");
                } else if let Hit::Body(id) | Hit::Header(id) = h {
                    if let Some(s) = &mut self.session {
                        s.selected_clip = Some(id);
                    }
                    self.pending_cmd = Some("editsource");
                }
            }
        self.multi_drag.geom = Some((lanes.intersect(tracks_rect), lane_rects.clone(), view));
        self.multi_drag.clip_places.clone_from(&clip_rects);
        self.multi_drag.lane_places.clone_from(&auto_rects);
        // drop from Files panel: the clip's start snaps to the session start, the playhead and the
        // edges of the clips already on that track when it comes within a few pixels of them
        let drop_start =
            |s: &crate::session::Session, hp: egui::Pos2, tk: usize, len: f64| -> (f64, bool) {
                let t = t_of(hp.x).max(0.0);
                if !snapping {
                    return (t, false);
                }
                let p = &self.prefs;
                let mut targets = vec![];
                if p.snap_session_start {
                    targets.push(0.0);
                }
                if p.snap_playhead {
                    targets.push(cursor);
                }
                if let Some(tr) = s.tracks.get(tk) {
                    for c in &tr.clips {
                        if p.snap_clip_starts {
                            targets.push(c.start);
                        }
                        if p.snap_clip_ends {
                            // so the dropped clip's end can land on an existing clip's start
                            targets.push(c.end());
                            targets.push(c.start - len);
                        }
                    }
                }
                let px = |a: f64| ((a - t) / span) as f32 * lanes.width();
                match targets
                    .into_iter()
                    .filter(|a| *a >= 0.0)
                    .map(|a| (a, px(a).abs()))
                    .filter(|(_, d)| *d < 12.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                {
                    Some((a, _)) => (a, true),
                    None => (t, false),
                }
            };
        if let Some(fid) = resp.dnd_hover_payload::<u64>()
            && let Some(hp) = ui.ctx().pointer_hover_pos() {
                let tk = crate::tgroups::drop_place(self.session.as_ref().unwrap(), hp.y - base_y);
                if tk.is_none() {
                    // over a folded group: nothing lands there
                    ui.ctx().set_cursor_icon(egui::CursorIcon::NoDrop);
                } else if let (Some(tk), Some(f)) = (tk.filter(|t| *t < lane_rects.len()), self.file(*fid)) {
                    let lane = lane_rects[tk];
                    let len = f.data.duration();
                    let (t0, snapped) = drop_start(self.session.as_ref().unwrap(), hp, tk, len);
                    let x0 = x_of(t0);
                    let x1 = x0 + (len / span) as f32 * lanes.width();
                    let r = Rect::from_min_max(
                        pos2(x0, lane.top() + 2.0),
                        pos2(x1, lane.bottom() - 2.0),
                    );
                    clip_painter.rect_filled(r, 0.0, crate::theme::gray_a(255, 18));
                    clip_painter.rect_stroke(
                        r,
                        0.0,
                        Stroke::new(1.5, theme::accent()),
                        egui::StrokeKind::Inside,
                    );
                    if snapped {
                        clip_painter.line_segment(
                            [pos2(x0, tracks_rect.top()), pos2(x0, tracks_rect.bottom())],
                            Stroke::new(1.0, Color32::WHITE),
                        );
                    }
                } else if let Some(f) = self.file(*fid) {
                    // below the last track: the drop adds a new track
                    let top = lane_rects
                        .last()
                        .map(|r| r.bottom())
                        .unwrap_or(tracks_rect.top());
                    if hp.y >= top {
                        let len = f.data.duration();
                        let (t0, _) = drop_start(self.session.as_ref().unwrap(), hp, crate::app::NEW_TRACK, len);
                        let x0 = x_of(t0);
                        let x1 = x0 + (len / span) as f32 * lanes.width();
                        let r = Rect::from_min_max(pos2(x0, top + 2.0), pos2(x1, top + 94.0));
                        clip_painter.rect_filled(
                            Rect::from_min_max(
                                pos2(lanes.left(), top),
                                pos2(lanes.right(), top + 96.0),
                            ),
                            0.0,
                            crate::theme::gray_a(255, 8),
                        );
                        clip_painter.rect_filled(r, 0.0, crate::theme::gray_a(255, 18));
                        clip_painter.rect_stroke(
                            r,
                            0.0,
                            Stroke::new(1.5, theme::accent()),
                            egui::StrokeKind::Inside,
                        );
                        clip_painter.text(
                            pos2(lanes.left() + 8.0, top + 6.0),
                            egui::Align2::LEFT_TOP,
                            "New track",
                            FontId::proportional(11.0),
                            theme::text_dim(),
                        );
                    }
                }
            }
        if let Some(fid) = resp.dnd_release_payload::<u64>()
            && let Some(hp) = ui
                .ctx()
                .pointer_interact_pos()
                .or(ui.ctx().pointer_hover_pos())
            {
                let s = self.session.as_ref().unwrap();
                match crate::tgroups::drop_place(s, hp.y - base_y) {
                    Some(tk) => {
                        let len = self.file(*fid).map(|f| f.data.duration()).unwrap_or(0.0);
                        let (t, _) = drop_start(s, hp, tk, len);
                        self.place_file(*fid, tk, t);
                    }
                    None => self.status = FOLDED_DROP.into(),
                }
            }
        crate::cmenu::context(ui, "Track", &resp, |ui| {
            let has = self
                .session
                .as_ref()
                .and_then(|s| s.selected_clip)
                .is_some();
            if crate::cmenu::item(ui, has, "Split at Playhead", "Ctrl+K", "")
                .clicked()
            {
                self.pending_cmd = Some("split");
                ui.close();
            }
            if crate::cmenu::item(ui, has, "Delete Clip", "Del", "")
                .clicked()
            {
                self.pending_cmd = Some("delete");
                ui.close();
            }
            if crate::cmenu::item(ui, has, "Mute / Unmute Clip", "", "")
                .clicked()
            {
                if let Some(s) = &mut self.session
                    && let Some(c) = s.selected_clip.and_then(|id| s.clip_mut(id)) {
                        c.muted = !c.muted;
                    }
                hist = Some("Mute Clip");
                ui.close();
            }
            if crate::cmenu::item(ui, has, "Edit Source File", "", "")
                .clicked()
            {
                self.pending_cmd = Some("editsource");
                ui.close();
            }
            if crate::cmenu::item(ui, has, "Edit Original", "", "")
                .clicked()
            {
                self.pending_cmd = Some("cmd:clip.edit_original");
                ui.close();
            }
            crate::cmenu::sep(ui);
            if crate::cmenu::item(ui, true, "Add Marker", "", "").clicked() {
                self.pending_cmd = Some("marker");
                ui.close();
            }
            if crate::cmenu::item(ui, true, "Mixdown Session to New File", "", "").clicked() {
                self.pending_cmd = Some("mixdown");
                ui.close();
            }
        });
        // middle button drag pans the view (time and tracks)
        if ui.rect_contains_pointer(tracks_rect)
            || ui.rect_contains_pointer(ruler)
            || matches!(self.multi_drag.drag, MDrag::MidPan { .. })
        {
            let (mid, delta) = ui.input(|i| (i.pointer.middle_down(), i.pointer.delta()));
            if mid {
                if let Some(pp) = ui.ctx().pointer_latest_pos() {
                    self.multi_drag.drag = MDrag::MidPan { last: pp };
                }
                let d = -(delta.x as f64) / lanes.width().max(1.0) as f64 * span;
                let a = (view.0 + d).max(0.0);
                view = (a, a + span);
                self.multi_drag.scroll_y -= delta.y;
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if matches!(self.multi_drag.drag, MDrag::MidPan { .. }) {
                self.multi_drag.drag = MDrag::None;
            }
        }
        // wheel: scroll tracks (Ctrl zooms), resize tracks over the headers
        if ui.rect_contains_pointer(tracks_rect) {
            let (scroll, zoom_d, mods) =
                ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers));
            let hp = ui.ctx().pointer_hover_pos().unwrap_or(lanes.center());
            if mods.alt || hp.x < lanes.left() {
                // over the track headers (or anywhere with Alt held) the wheel resizes every
                // track, like the original; the plain wheel already scrolls them up and down
                // Alt can turn a vertical wheel sideways on some systems: take either axis
                let wheel = if scroll.y.abs() >= scroll.x.abs() {
                    scroll.y
                } else {
                    scroll.x
                };
                let scroll = egui::vec2(0.0, wheel);
                if scroll.y.abs() > 0.1 {
                    let k = (1.0025f32).powf(scroll.y);
                    let mut resized = false;
                    // the spot under the mouse stays under it, as zooming does (the rows above
                    // it grow too)
                    self.resize_tracks_keeping(hp.y - tracks_rect.top(), |s| {
                        for t in s.tracks.iter_mut() {
                            let h = (t.height * k).clamp(40.0, 600.0);
                            resized |= h != t.height;
                            t.height = h;
                        }
                    });
                    if resized {
                        // scrolling the track heights is a view change, not an edit: it is
                        // never logged in the undo history
                        self.keep_heights_out_of_undo();
                    }
                }
            } else {
                // over the clips: the wheel scrolls the tracks up and down, Ctrl+wheel zooms
                // time around the pointer, Shift+wheel (or a sideways wheel) scrolls time
                let tc = t_of(hp.x);
                let mut factor = 1.0;
                if zoom_d != 1.0 {
                    factor = 1.0 / zoom_d as f64;
                } else if mods.command && scroll.y.abs() > 0.1 {
                    factor = (0.996f64).powf(scroll.y as f64);
                } else if scroll.y.abs() > 0.1 {
                    self.multi_drag.scroll_y -= scroll.y;
                }
                if factor != 1.0 {
                    // deep enough to see every sample (about a dozen across the view)
                    let min_w = self.min_span();
                    let w = (span * factor).clamp(min_w, (total * 2.0).max(min_w));
                    let a = (tc - (tc - view.0) * (w / span)).max(0.0);
                    view = (a, a + w);
                }
                if scroll.x.abs() > 0.1 {
                    let d = -(scroll.x as f64) / lanes.width() as f64 * span;
                    let a = (view.0 + d).max(0.0);
                    view = (a, a + (view.1 - view.0));
                }
            }
        }

        // ---------- Master: the last row, styled like a track; it carries the session's output
        // (the Levels panel at the bottom of the window shows the same master output)
        {
            let head = Rect::from_min_max(master.min, pos2(lanes.left(), master.bottom()));
            let lane = Rect::from_min_max(pos2(lanes.left(), master.top()), master.max);
            p.rect_filled(head, 0.0, theme::track_head());
            p.rect_filled(lane, 0.0, theme::track_lane_a());
            p.rect_filled(
                Rect::from_min_max(
                    pos2(lanes.left() - 2.0, master.top()),
                    pos2(lanes.left(), master.bottom()),
                ),
                0.0,
                theme::track_divider(),
            );
            p.line_segment(
                [master.left_top(), master.right_top()],
                Stroke::new(2.0, crate::theme::gray(15)),
            );
            p.rect_filled(
                Rect::from_min_size(head.min, vec2(4.0, head.height())),
                0.0,
                Color32::from_rgb(40, 60, 110),
            );
            let meter = self.engine.lock().meter;
            let mr = Rect::from_min_max(
                pos2(head.right() - 14.0, head.top() + 6.0),
                pos2(head.right() - 4.0, head.bottom() - 6.0),
            );
            theme::vmeter(&p, mr, &meter);
            // the master header: click selects it (its effects then show in the Effects Rack)
            let mhresp = ui.interact(head, ui.scope_id().with("master_head"), Sense::click());
            let mut mui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(
                pos2(head.left() + 10.0, head.top() + 4.0),
                pos2(head.right() - 18.0, head.bottom()),
            )));
            mui.set_clip_rect(head.intersect(mui.clip_rect()));
            mui.spacing_mut().item_spacing.y = 3.0;
            let dev = self.engine.out_device_name.clone();
            let mut open_fx = false;
            let mut open_hw = false;
            let s = self.session.as_mut().unwrap();
            if s.master_selected {
                p.rect_filled(
                    Rect::from_min_max(pos2(head.left() + 4.0, head.top()), head.max),
                    0.0,
                    Color32::from_rgba_unmultiplied(80, 110, 160, 30),
                );
            }
            let mut touched = false;
            mui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                theme::paint_icon(
                    ui.painter(),
                    Rect::from_min_size(ui.cursor().min + vec2(0.0, 2.0), vec2(14.0, 14.0)),
                    Icon::Forward,
                    theme::text(),
                );
                ui.add_space(18.0);
                ui.label(egui::RichText::new("Master").strong());
                ui.add_space((ui.available_width() - 2.0 * 23.0).max(0.0));
                if letter_toggle(ui, &mut s.master.mute, "M", mute_on(), "Mute the Master") {
                    touched = true;
                }
                if letter_toggle(ui, &mut s.master.solo, "S", solo_on(), "Solo safe") {
                    touched = true;
                }
            });
            mui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                small_glyph(ui, Glyph::Volume);
                let mut v = s.master_db;
                let k = theme::knob(
                    ui,
                    &mut v,
                    -60.0,
                    15.0,
                    20.0,
                    "Master volume (drag; double-click resets)",
                );
                let hv = theme::hot_value(
                    ui,
                    &mut v,
                    -60.0,
                    15.0,
                    0.1,
                    0.0,
                    &format!("{:+.1}", s.master_db),
                    "Master volume: drag left/right, double-click for 0 dB",
                );
                if k.changed() || hv.changed() {
                    s.master_db = (v * 10.0).round() / 10.0;
                    touched = true;
                }
                let n = s.master.rack.iter().filter(|e| e.enabled).count();
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new("fx").small().color(if n > 0 {
                            theme::accent()
                        } else {
                            theme::text_dim()
                        }))
                        .min_size(vec2(22.0, 18.0)),
                    )
                    .on_hover_text(format!("Master effects ({n} on): show in the Effects Rack"))
                    .clicked()
                {
                    open_fx = true;
                }
                ui.label(egui::RichText::new("\u{2190}").color(theme::text_dim()))
                    .on_hover_text("Output");
                // long device names are cut short with an ellipsis; the full name is in the tooltip
                let w = (ui.available_width() - 4.0).max(40.0);
                let shown = if s.master.output == "Default Output" {
                    dev.clone()
                } else {
                    s.master.output.clone()
                };
                { let r = (ui).add(egui::Button::new(egui::RichText::new(shown).small())
                        .truncate()
                        .min_size(vec2(w, 18.0))
                        .right_text("\u{203a}"),); crate::cmenu::dropdown(ui, "Track", &r, |ui| {
                    if crate::cmenu::radio(ui, true, true, &format!("Stereo: {dev}"), "")
                        .clicked()
                    {
                        s.master.output = "Default Output".into();
                        ui.close();
                    }
                    crate::cmenu::sep(ui);
                    if crate::cmenu::item(ui, true, "Audio Hardware...", "", "").clicked() {
                        open_hw = true;
                        ui.close();
                    }
                }); r }
                .on_hover_text(format!("Output device: {dev}"));
            });
            mui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if automation_disclosure(
                    ui,
                    s.master.show_vol_env,
                    "Show or hide the Master volume automation lane",
                )
                .clicked()
                {
                    s.master.show_vol_env = !s.master.show_vol_env;
                    touched = true;
                }
                if automation_combo(ui, "master_auto", &mut s.master.automation) {
                    touched = true;
                }
            });
            if touched {
                s.touch();
            }
            if mhresp.clicked() || open_fx {
                s.master_selected = true;
            }
            if open_fx {
                self.show_panel(crate::workspace::PanelId::EffectsRack);
                self.rack_clip_tab = false;
            }
            if open_hw {
                self.dialog = Some(crate::app::Dialog::Preferences);
            }
            // master peak readout in the empty lane
            let pk = crate::audio::db(meter[0].max(meter[1]));
            let txt = if pk < -90.0 {
                "Master output: -\u{221e} dB".to_string()
            } else {
                format!("Master output: {pk:+.1} dB")
            };
            p.text(
                pos2(lane.left() + 10.0, lane.center().y),
                egui::Align2::LEFT_CENTER,
                txt,
                egui::FontId::proportional(11.0),
                theme::text_dim(),
            );
            // the Master's own chevron opens the same kind of lane for the Master fader (over the
            // Master row: its keyframes come from the keyframe layer below)
            if self.session.as_ref().unwrap().master.show_vol_env {
                let ar = Rect::from_min_max(
                    pos2(lanes.left(), master.top() + 4.0),
                    pos2(master.right(), master.bottom() - 2.0),
                );
                // clipped to the lane, like the tracks' lanes: a keyframe left of the view sends
                // the line over the Master's header otherwise
                let ap = p.with_clip_rect(ar.intersect(p.clip_rect()));
                paint_lane_bg(&ap, ar);
                let line = {
                    let m = &self.session.as_ref().unwrap().master;
                    paint_auto_env(&ap, ar, &m.vol_env, &m.vol_h, &x_of, false, true, m.automation != 0)
                };
                ap.text(
                    pos2(ar.left() + 6.0, ar.top() + 3.0),
                    egui::Align2::LEFT_TOP,
                    "Master Volume",
                    FontId::proportional(9.5),
                    theme::text_dim(),
                );
                key_views.push(KeyView {
                    target: EnvTarget::MasterVol,
                    area: ar,
                    clip: ar,
                    kind: VKind::Vol,
                    origin: 0.0,
                    scale: 1.0,
                    voff: 0.0,
                    tmin: 0.0,
                    tmax: f64::MAX / 4.0,
                    col: VOL_COL,
                    xl: kv_xl,
                    v0: kv_v0,
                    pps: kv_pps,
                    editable: true,
                });
                let aresp = ui.interact(
                    ar,
                    ui.scope_id().with("master_auto_lane"),
                    Sense::click_and_drag(),
                );
                let master_rate = self.session_rate();
                let snap_master =
                    |x: f32| -> f64 { (t_of(x).max(0.0) * master_rate).round() / master_rate };
                let on_line = |pp: egui::Pos2| dist_to_line(&line, pp) < 6.0;
                if let Some(hp) = aresp.hover_pos() {
                    ui.ctx().set_cursor_icon(if on_line(hp) {
                        egui::CursorIcon::Crosshair
                    } else {
                        egui::CursorIcon::Default
                    });
                }
                if aresp.clicked()
                    && let Some(pp) = aresp.interact_pointer_pos() {
                        if on_line(pp) {
                            if let Some(s) = self.session.as_mut() {
                                let i = curves::insert_key(
                                    &mut s.master.vol_env,
                                    &mut s.master.vol_h,
                                    snap_master(pp.x),
                                    env_db_at(ar, pp.y),
                                );
                                s.master_selected = true;
                                s.touch();
                                self.multi_drag.key_sel.only(EnvTarget::MasterVol, i);
                                auto_hist = Some("Add Master Automation Keyframe");
                            }
                        } else {
                            self.multi_drag.key_sel.clear();
                        }
                    }
                if aresp.drag_started()
                    && let Some(pp) = ui
                        .input(|i| i.pointer.press_origin())
                        .or(aresp.interact_pointer_pos())
                        && on_line(pp)
                            && let Some(s) = self.session.as_mut() {
                                let idx = curves::insert_key(
                                    &mut s.master.vol_env,
                                    &mut s.master.vol_h,
                                    snap_master(pp.x),
                                    env_db_at(ar, pp.y),
                                );
                                s.master_selected = true;
                                s.touch();
                                self.multi_drag.key_sel.only(EnvTarget::MasterVol, idx);
                                self.multi_drag.drag = MDrag::AutoPoint {
                                    track: usize::MAX,
                                    idx,
                                };
                            }
                if aresp.dragged()
                    && let (Some(pp), MDrag::AutoPoint { track, idx }) =
                        (aresp.interact_pointer_pos(), self.multi_drag.drag)
                        && track == usize::MAX {
                            // Shift locks the point to the main 8 directions, like clips and keyframes
                            let pp = crate::keys::shift_snap(ui, pp);
                            if let Some(s) = self.session.as_mut() {
                                crate::workflows::move_auto_point(
                                    &mut s.master.vol_env,
                                    idx,
                                    snap_master(pp.x),
                                    env_db_at(ar, pp.y),
                                );
                                s.touch();
                            }
                        }
                if aresp.drag_stopped()
                    && matches!(self.multi_drag.drag, MDrag::AutoPoint { track, .. } if track == usize::MAX)
                {
                    self.multi_drag.drag = MDrag::None;
                    auto_hist = Some("Edit Master Volume Automation");
                }
            }
        }

        // keyframes of every envelope drawn above: hover, select, move, delete, handles
        let key_painter = p.with_clip_rect(Rect::from_min_max(
            pos2(lanes.left(), tracks_rect.top()),
            pos2(lanes.right(), master.bottom()),
        ));
        if let Some(h) = self.key_layer(ui, &key_views, &key_painter) {
            hist = Some(h);
        }
        // the floating readout of the value being dragged, above everything
        if let Some((at, text)) = self.multi_drag.readout.clone() {
            let fine = self.multi_drag.fine.is_some()
                && crate::keys::ctrl_or_cmd(ui);
            let text = if fine { format!("{text}\nfine (Ctrl)") } else { text };
            theme::drag_readout(ui.ctx(), at, &text);
        }

        // the take being recorded grows on every armed track as it comes in
        if let Some((at, Some(_))) = self.recording_at {
            let armed: Vec<usize> = self
                .session
                .as_ref()
                .map(|s| {
                    s.tracks
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| t.arm && t.can_record())
                        .map(|(i, _)| i)
                        .collect()
                })
                .unwrap_or_default();
            let lp = p.with_clip_rect(Rect::from_min_max(
                pos2(lanes.left(), tracks_rect.top()),
                pos2(lanes.right(), tracks_rect.bottom()),
            ));
            for ti in armed {
                if let Some(cr) = clip_rects.get(ti) {
                    self.draw_live_take(&lp, *cr, at, &x_of);
                }
            }
        }
        // playhead
        let px = x_of(cursor);
        if px >= lanes.left() && px <= lanes.right() {
            theme::paint_playhead(&p, px, ruler.top(), tracks_rect.bottom());
        }
        // the snapping point: like the playhead line but brighter and in the theme's
        // negative colour, so it is obvious where a dragged edge is about to snap
        if self.snapping && resp.dragged() {
            let snap_x = match self.multi_drag.drag {
                MDrag::Move { id, grab, .. } => {
                    // the same (possibly slowed) pointer the drag itself follows
                    let fine_pp = self.multi_drag.fine.map(|f| f.1);
                    if let Some(pp) = fine_pp.or(resp.interact_pointer_pos()) {
                        let len = self
                            .session
                            .as_ref()
                            .and_then(|s| s.find_clip(id).map(|(a, b)| s.tracks[a].clips[b].len))
                            .unwrap_or(0.0);
                        let raw = (on_grid(t_of(pp.x).max(0.0)) - grab).max(0.0);
                        let speed = ui.input(|i| i.pointer.velocity().length());
                        Some(x_of(sticky_snap(self.session.as_ref().unwrap(), raw, id, len, speed)))
                    } else {
                        None
                    }
                }
                MDrag::TrimL { .. }
                | MDrag::TrimR { .. }
                | MDrag::StretchL { .. }
                | MDrag::StretchR { .. } => self.multi_drag.edge_snap.map(x_of),
                _ => None,
            };
            if let Some(x) = snap_x
                && x >= lanes.left() && x <= lanes.right() {
                    p.line_segment(
                        [pos2(x, ruler.top()), pos2(x, tracks_rect.bottom())],
                        Stroke::new(2.0, theme::snap_line()),
                    );
                }
        }
        // vertical navigator: a miniature of the tracks with the visible window; drag the window to
        // scroll, stretch its top/bottom grips (or use the wheel over it) to make the tracks taller
        // or shorter
        self.vertical_navigator(ui, &p, vnav, tracks_rect.height(), total_h);

        // write back
        let playing = self.is_playing();
        let s = self.session.as_mut().unwrap();
        s.view = view;
        s.selection = selection;
        let moved = (s.cursor - cursor).abs() > 1e-9;
        s.cursor = cursor;
        if moved && playing {
            self.set_cursor(cursor);
        }
        if let Some(h) = auto_hist.or(hist) {
            self.session_push(h);
        }
        if let Some(c) = self.pending_cmd.take() {
            let ctx = ui.ctx().clone();
            match c {
                "editsource" => self.edit_selected_clip_source(),
                "mixdown" => self.mixdown(false, false),
                other => self.run(other, &ctx),
            }
        }
    }

    pub fn mixer_view(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let p = ui.painter_at(full);
        p.rect_filled(full, 0.0, crate::theme::gray(30));
        if self.session.is_none() {
            // nothing is made behind the person's back: the Mixer offers a new session
            let mut make = false;
            ui.scope_builder(egui::UiBuilder::new().max_rect(full.shrink(16.0)), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space((full.height() * 0.3).min(160.0));
                    crate::cw::text_as(ui, "The Mixer shows the tracks of a multitrack session.", crate::cw::Look::new().muted());
                    ui.add_space(8.0);
                    make = crate::cw::button(ui, "New Multitrack Session...").clicked();
                });
            });
            if make {
                self.open_mixer();
            }
            return;
        }
        // the mixer's own document canvas for craft-ui's runtime: it sits under the strips (an
        // allocate first is drawn first), so a click on the empty space focuses it, and the
        // keys a focused view takes (Escape and Enter among them) stay in egui's input
        let (_, mresp) = ui.allocate_exact_size(full.size(), Sense::click_and_drag());
        self.host_editor_canvas(ui, mresp.id);
        self.ensure_mixer_session();
        let strip_w = 104.0;
        let meters = self.engine.lock().track_meters.clone();
        let master_meter = self.engine.lock().meter;
        let n = self.session.as_ref().unwrap().tracks.len();
        let mut hist: Option<&'static str> = None;
        let mut scroll_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(
            full.min,
            pos2(full.right() - strip_w - 6.0, full.bottom()),
        )));
        egui::ScrollArea::horizontal()
            .id_salt("mixer_scroll")
            .auto_shrink([false, false])
            .show(&mut scroll_ui, |ui| {
                ui.horizontal_top(|ui| {
                    for ti in 0..n {
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(strip_w, (full.height() - 6.0).max(1.0)),
                            Sense::hover(),
                        );
                        let lvl = meters.get(ti).copied().unwrap_or([0.0; 2]);
                        let s = self.session.as_mut().unwrap();
                        let selected = s.selected_track == ti;
                        let tr = &mut s.tracks[ti];
                        let mut touched = false;
                        // (its controls are known by the track, not its place; ISSUES #969)
                        let own = egui::UiBuilder::new().scope_id(ui.scope_id().with(("mixer_strip", tr.id)));
                        let mut sui = ui.new_child(own.max_rect(rect));
                        // arming needs an input, as in the track header (ISSUES #560)
                        let can = tr.can_record();
                        if !can {
                            tr.arm = false;
                        }
                        if strip(
                            &mut sui,
                            rect,
                            &mut tr.name,
                            &mut tr.volume_db,
                            Some(&mut tr.pan),
                            Some((&mut tr.mute, &mut tr.solo, &mut tr.arm, can)),
                            &lvl,
                            tr.color,
                            tr.rack.len(),
                            selected,
                            &mut touched,
                            &mut hist,
                        ) {
                            s.selected_track = ti;
                            self.ws.layout.show(crate::workspace::PanelId::EffectsRack);
                        }
                        if touched
                            && let Some(s) = self.session.as_mut() {
                                s.touch();
                            }
                    }
                });
            });
        // master strip
        let mrect = Rect::from_min_max(
            pos2(full.right() - strip_w - 4.0, full.top() + 3.0),
            pos2(full.right() - 4.0, full.bottom() - 3.0),
        );
        let s = self.session.as_mut().unwrap();
        let mut name = "Mix".to_string();
        let mut touched = false;
        strip(
            ui,
            mrect,
            &mut name,
            &mut s.master_db,
            None,
            None,
            &master_meter,
            [200, 200, 200],
            0,
            false,
            &mut touched,
            &mut hist,
        );
        if touched {
            s.touch();
        }
        if let Some(h) = hist {
            self.session_push(h);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn strip(
    ui: &mut egui::Ui,
    rect: Rect,
    name: &mut String,
    vol: &mut f32,
    pan: Option<&mut f32>,
    // Mute, Solo and Arm, and whether the track can be armed (it has an input)
    msr: Option<(&mut bool, &mut bool, &mut bool, bool)>,
    meter: &[f32],
    color: [u8; 3],
    fx: usize,
    selected: bool,
    touched: &mut bool,
    hist: &mut Option<&'static str>,
) -> bool {
    let p = ui.painter().clone();
    p.rect_filled(
        rect,
        0.0,
        if selected {
            crate::theme::own_or(
                Color32::from_rgb(46, 50, 56),
                crate::theme::track_head_sel(),
            )
        } else {
            crate::theme::gray(38)
        },
    );
    p.rect_filled(
        Rect::from_min_size(rect.min, vec2(rect.width(), 4.0)),
        0.0,
        crate::theme::saturated(Color32::from_rgb(color[0], color[1], color[2])),
    );
    let mut fx_clicked = false;
    let inner = rect.shrink2(vec2(6.0, 8.0));
    let mut sui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    sui.spacing_mut().item_spacing.y = 4.0;
    if sui
        .add(
            egui::Button::new(egui::RichText::new(format!("fx  {fx}")).small())
                .min_size(vec2(inner.width(), 18.0)),
        )
        .on_hover_text("Edit effects in the Effects Rack")
        .clicked()
    {
        fx_clicked = true;
    }
    if let Some(pan) = pan {
        let mut pn = *pan * 100.0;
        let k = theme::knob(&mut sui, &mut pn, -100.0, 100.0, 30.0, "Pan");
        if k.changed() {
            *pan = pn / 100.0;
            *touched = true;
        }
        if k.drag_stopped() {
            *hist = Some("Track Pan");
        }
        let pl = pan_text(*pan, "C");
        sui.label(egui::RichText::new(pl).small().color(theme::time_blue()));
    } else {
        sui.add_space(50.0);
    }
    if let Some((m, s, r, can_arm)) = msr {
        sui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.spacing_mut().item_spacing.x = 3.0;
            *touched |= letter_toggle(ui, m, "M", mute_on(), "Mute");
            *touched |= letter_toggle(ui, s, "S", solo_on(), "Solo");
            // greyed out without an input, as in the track header (ISSUES #560)
            *touched |= ui
                .add_enabled_ui(can_arm, |ui| letter_toggle(ui, r, "R", Color32::from_rgb(230, 80, 80), "Arm for Record"))
                .inner;
        });
    } else {
        sui.add_space(22.0);
    }
    let fader_top = sui.cursor().top() + 4.0;
    let fader_bottom = inner.bottom() - 44.0;
    if fader_bottom > fader_top + 40.0 {
        let fr = Rect::from_min_max(
            pos2(inner.left() + 26.0, fader_top),
            pos2(inner.left() + 56.0, fader_bottom),
        );
        let (ch, rel) = fader(ui, fr, vol);
        if ch {
            *touched = true;
        }
        if rel {
            *hist = Some("Volume");
        }
        let mr = Rect::from_min_max(
            pos2(inner.right() - 18.0, fader_top + 8.0),
            pos2(inner.right() - 2.0, fader_bottom - 8.0),
        );
        theme::vmeter(&p, mr, meter);
    }
    p.text(
        pos2(rect.center().x, inner.bottom() - 32.0),
        egui::Align2::CENTER_CENTER,
        format!("{:+.1} dB", vol),
        FontId::monospace(11.0),
        theme::time_blue(),
    );
    let nr = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 20.0), inner.max);
    let mut nui = ui.new_child(egui::UiBuilder::new().max_rect(nr));
    if nui
        .add(
            egui::TextEdit::singleline(name)
                .desired_width(nr.width())
                .align(egui::Align2::CENTER_CENTER),
        )
        .changed()
    {
        *touched = true;
    }
    fx_clicked
}
