//! Track groups (round one): a foldable folder of adjacent tracks in the Multitrack editor.
//!
//! A group never changes the sound by itself: its mute and solo act as if every member had them
//! on (`Session::track_mute_solo`, the one place the mix reads), and a group with neither on
//! renders exactly as its tracks alone. Its members sit together in `Session::tracks` (never
//! split, never an empty group): `Session::normalize_track_groups` keeps that true after every
//! edit, undo and load, and repairs a damaged file instead of failing.
//!
//! Not in this round: a group's own volume, effects or bus, groups inside groups, folding in the
//! Mixer, and editing the clips of a folded group together.
//!
//! The Multitrack editor lays its rows out once, here (`rows`): group headers, tracks, and the
//! rows that take no room (hidden tracks, the members of a folded group).

use crate::app::NEW_TRACK;
use crate::session::{MAX_ID, Session};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// The height of a group's header row (the row its folded members collapse into).
pub const GROUP_HEAD_H: f32 = 34.0;
/// How far a member's header is set in from the left; the group's colour runs down that strip.
pub const GROUP_INDENT: f32 = 8.0;

/// The colours new groups take, in turn.
pub const GROUP_COLORS: [[u8; 3]; 6] = [
    [150, 110, 200],
    [200, 150, 60],
    [70, 170, 170],
    [200, 90, 120],
    [110, 160, 80],
    [90, 120, 210],
];

fn default_group_color() -> [u8; 3] {
    GROUP_COLORS[0]
}

fn default_head_h() -> f32 {
    GROUP_HEAD_H
}

/// A track group: a header row above its tracks, which fold into it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackGroup {
    /// From the session's id counter (the same one tracks and clips use).
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_group_color")]
    pub color: [u8; 3],
    /// The members are folded into the header's row. A view setting: saved with the session,
    /// never an undo step and never changed back by one (like the track heights).
    #[serde(default)]
    pub folded: bool,
    /// Every member is muted (each keeps its own Mute button).
    #[serde(default)]
    pub mute: bool,
    /// As if every member were soloed (each keeps its own Solo button).
    #[serde(default)]
    pub solo: bool,
    /// The header row's height.
    #[serde(default = "default_head_h")]
    pub height: f32,
}

impl TrackGroup {
    /// The header row's height on screen, whatever a file held.
    pub fn head_h(&self) -> f32 {
        if self.height.is_finite() { self.height.clamp(24.0, 80.0) } else { GROUP_HEAD_H }
    }
}

/// The groups as an undo step holds them: `folded` is a view setting, kept out of the history.
pub fn hist_groups(v: &[TrackGroup]) -> Vec<TrackGroup> {
    v.iter()
        .cloned()
        .map(|mut g| {
            g.folded = false;
            g
        })
        .collect()
}

/// A track's or group's name: one line of at most 64 characters.
pub(crate) fn short_name(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(64).collect()
}

impl Session {
    /// Keep the track groups whole: unique ids in range (a wild one gets a fresh id, a second
    /// group with an id already used is dropped), members only of groups that exist, every
    /// group's members side by side at the place of its first one (order kept), no empty group,
    /// and the list in the order the groups appear. A session without groups returns at once.
    /// Returns true when tracks changed places (only a damaged file or a bug can need that).
    pub fn normalize_track_groups(&mut self) -> bool {
        if self.track_groups.is_empty() && self.tracks.iter().all(|t| t.group.is_none()) {
            return false;
        }
        // ids: unique and in range
        let mut fresh: HashMap<u64, u64> = HashMap::new();
        let mut seen: HashSet<u64> = HashSet::new();
        let mut kept = Vec::with_capacity(self.track_groups.len());
        for mut g in std::mem::take(&mut self.track_groups) {
            if g.id == 0 || g.id > MAX_ID {
                let new_id = match fresh.get(&g.id) {
                    Some(f) => *f,
                    None => {
                        let f = self.id();
                        fresh.insert(g.id, f);
                        f
                    }
                };
                g.id = new_id;
            }
            if !seen.insert(g.id) {
                continue;
            }
            if !g.height.is_finite() {
                g.height = GROUP_HEAD_H;
            }
            g.height = g.height.clamp(24.0, 80.0);
            g.name = short_name(&g.name);
            kept.push(g);
        }
        for t in self.tracks.iter_mut() {
            if let Some(f) = t.group.and_then(|g| fresh.get(&g)) {
                t.group = Some(*f);
            }
            if t.group.is_some_and(|g| !seen.contains(&g)) {
                t.group = None;
            }
        }
        // members side by side, at their first one's place
        let n = self.tracks.len();
        let mut order: Vec<usize> = Vec::with_capacity(n);
        let mut placed: HashSet<u64> = HashSet::new();
        for i in 0..n {
            match self.tracks[i].group {
                None => order.push(i),
                Some(g) => {
                    if placed.insert(g) {
                        order.extend((i..n).filter(|&j| self.tracks[j].group == Some(g)));
                    }
                }
            }
        }
        let moved = order.iter().enumerate().any(|(k, &i)| k != i);
        if moved {
            let cur = self.tracks.get(self.selected_track).map(|t| t.id);
            let mut old: Vec<Option<crate::session::Track>> =
                std::mem::take(&mut self.tracks).into_iter().map(Some).collect();
            self.tracks = order.iter().filter_map(|&i| old[i].take()).collect();
            if let Some(i) = cur.and_then(|id| self.tracks.iter().position(|t| t.id == id)) {
                self.selected_track = i;
            }
        }
        // no empty group; the list in the order the groups appear
        let first: HashMap<u64, usize> = self
            .tracks
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(i, t)| t.group.map(|g| (g, i)))
            .collect();
        kept.retain(|g| first.contains_key(&g.id));
        kept.sort_by_key(|g| first.get(&g.id).copied().unwrap_or(usize::MAX));
        self.track_groups = kept;
        moved
    }

    /// The group with id `id`.
    pub fn track_group(&self, id: u64) -> Option<&TrackGroup> {
        self.track_groups.iter().find(|g| g.id == id)
    }

    pub fn track_group_mut(&mut self, id: u64) -> Option<&mut TrackGroup> {
        self.track_groups.iter_mut().find(|g| g.id == id)
    }

    /// The group track `ti` is in.
    pub fn group_of_track(&self, ti: usize) -> Option<&TrackGroup> {
        self.tracks.get(ti).and_then(|t| t.group).and_then(|g| self.track_group(g))
    }

    /// Track `ti` sits in a folded group: it takes no room on screen.
    pub fn track_folded(&self, ti: usize) -> bool {
        self.group_of_track(ti).is_some_and(|g| g.folded)
    }

    /// Track `ti` has a row in the Multitrack editor: neither hidden (the eye in the Tracks
    /// panel) nor folded in its group. The one rule for what the mouse, a drag, Insert and Paste
    /// may reach and what may stay selected: nothing changes unseen.
    pub fn on_screen(&self, ti: usize) -> bool {
        self.tracks.get(ti).is_some_and(|t| !t.hidden) && !self.track_folded(ti)
    }

    /// The places of the tracks on screen, top to bottom.
    pub fn on_screen_tracks(&self) -> Vec<usize> {
        (0..self.tracks.len()).filter(|&i| self.on_screen(i)).collect()
    }

    /// Where a clip meant for track `from` goes: the first track on screen from there down, or
    /// a new track ([`NEW_TRACK`]) when there is none.
    pub fn on_screen_from(&self, from: usize) -> usize {
        (from..self.tracks.len()).find(|&i| self.on_screen(i)).unwrap_or(NEW_TRACK)
    }

    /// The places of group `id`'s members (empty when there is no such group).
    pub fn group_members(&self, id: u64) -> std::ops::Range<usize> {
        let a = self.tracks.iter().position(|t| t.group == Some(id));
        match a {
            Some(a) => {
                let len = self.tracks[a..].iter().take_while(|t| t.group == Some(id)).count();
                a..a + len
            }
            None => 0..0,
        }
    }

    /// Each track's mute and solo as the mix plays them: its own, or its group's.
    pub fn track_mute_solo(&self) -> Vec<(bool, bool)> {
        self.tracks
            .iter()
            .map(|t| {
                let g = t.group.and_then(|id| self.track_group(id));
                (t.mute || g.is_some_and(|g| g.mute), t.solo || g.is_some_and(|g| g.solo))
            })
            .collect()
    }

    /// Group the tracks with ids `ids` (the existing ones; at least one): they come together at
    /// the first one's place, in their order, and leave any group they were in (a group left
    /// empty goes away). The new group's id.
    pub fn group_tracks(&mut self, ids: &[u64]) -> Option<u64> {
        let picked: Vec<usize> = (0..self.tracks.len()).filter(|&i| ids.contains(&self.tracks[i].id)).collect();
        let at = *picked.first()?;
        let gid = self.id();
        let used: HashSet<String> = self.track_groups.iter().map(|g| g.name.clone()).collect();
        let name = (1..).map(|k| format!("Group {k}")).find(|n| !used.contains(n)).unwrap_or_default();
        let color = GROUP_COLORS[self.track_groups.len() % GROUP_COLORS.len()];
        let cur = self.tracks.get(self.selected_track).map(|t| t.id);
        let mut block = Vec::with_capacity(picked.len());
        for &i in picked.iter().rev() {
            block.push(self.tracks.remove(i));
        }
        block.reverse();
        for t in block.iter_mut() {
            t.group = Some(gid);
        }
        let at = at.min(self.tracks.len());
        for (k, t) in block.into_iter().enumerate() {
            self.tracks.insert(at + k, t);
        }
        self.track_groups.push(TrackGroup { id: gid, name, color, folded: false, mute: false, solo: false, height: GROUP_HEAD_H });
        if let Some(i) = cur.and_then(|id| self.tracks.iter().position(|t| t.id == id)) {
            self.selected_track = i;
        }
        self.touch();
        Some(gid)
    }

    /// Ungroup group `id`: its tracks stay where they are. False when there is no such group.
    pub fn ungroup(&mut self, id: u64) -> bool {
        if self.track_group(id).is_none() {
            return false;
        }
        for t in self.tracks.iter_mut().filter(|t| t.group == Some(id)) {
            t.group = None;
        }
        self.track_groups.retain(|g| g.id != id);
        self.touch();
        true
    }

    /// Delete group `id`; with `tracks` its tracks go too (otherwise they stay, ungrouped).
    /// How many tracks were deleted.
    pub fn delete_group(&mut self, id: u64, tracks: bool) -> usize {
        if !tracks {
            self.ungroup(id);
            return 0;
        }
        let r = self.group_members(id);
        let n = r.len();
        for i in r.rev() {
            self.delete_track(i);
        }
        self.track_groups.retain(|g| g.id != id);
        self.touch();
        n
    }

    /// What went off screen is let go: its clips and empty spans leave the selection and its
    /// tracks the picked tracks, so Delete never removes what is out of sight.
    pub fn let_go_off_screen(&mut self) {
        let off: Vec<usize> = (0..self.tracks.len()).filter(|&i| !self.on_screen(i)).collect();
        let ids: HashSet<u64> = off.iter().map(|&i| self.tracks[i].id).collect();
        let clips: HashSet<u64> = off.iter().flat_map(|&i| self.tracks[i].clips.iter().map(|c| c.id)).collect();
        self.picked_tracks.retain(|t| !ids.contains(t));
        self.selected_clips.retain(|c| !clips.contains(c));
        if self.selected_clip.is_some_and(|c| clips.contains(&c)) {
            self.selected_clip = self.selected_clips.first().copied();
        }
        self.selected_gaps.retain(|g| !ids.contains(&g.trk));
    }

    /// Fold or unfold group `id`; what it hides is let go. A view change: no undo step.
    pub fn set_group_folded(&mut self, id: u64, folded: bool) -> bool {
        let Some(g) = self.track_group_mut(id) else { return false };
        if g.folded == folded {
            return false;
        }
        g.folded = folded;
        if folded {
            self.let_go_off_screen();
        }
        self.touch();
        true
    }

    /// Put track `i` into group `group` (after its last track), or with None out of its group
    /// (just below it). Where the track is then.
    pub fn set_track_group(&mut self, i: usize, group: Option<u64>) -> usize {
        let t = &self.tracks[i];
        let (id, cur) = (t.id, t.group);
        if cur == group {
            return i;
        }
        if let Some(g) = group.or(cur) {
            let end = self.group_members(g).end;
            self.move_track_to(i, end, group);
        }
        self.tracks.iter().position(|t| t.id == id).unwrap_or(i)
    }

    /// Fold every group (or unfold every one); true when any changed.
    pub fn fold_all_groups(&mut self, folded: bool) -> bool {
        let ids: Vec<u64> = self.track_groups.iter().map(|g| g.id).collect();
        let mut any = false;
        for id in ids {
            any |= self.set_group_folded(id, folded);
        }
        any
    }

    /// Move track `from` to place `to` (a place in the list as it is now, 0..=len) and into
    /// `group` (None: outside every group). False when nothing changed.
    pub fn move_track_to(&mut self, from: usize, to: usize, group: Option<u64>) -> bool {
        if from >= self.tracks.len() || group.is_some_and(|g| self.track_group(g).is_none()) {
            return false;
        }
        let to = to.min(self.tracks.len());
        let dest = if to > from { to - 1 } else { to };
        if dest == from && self.tracks[from].group == group {
            return false;
        }
        let cur = self.tracks.get(self.selected_track).map(|t| t.id);
        let mut t = self.tracks.remove(from);
        t.group = group;
        self.tracks.insert(dest, t);
        self.selected_track = cur.and_then(|id| self.tracks.iter().position(|t| t.id == id)).unwrap_or(dest);
        self.touch();
        true
    }

    /// Move group `id` with all its tracks to place `to` (a place in the list as it is now). False
    /// when nothing changed.
    pub fn move_group_to(&mut self, id: u64, to: usize) -> bool {
        let r = self.group_members(id);
        if r.is_empty() || (r.start..=r.end).contains(&to) {
            return false;
        }
        let cur = self.tracks.get(self.selected_track).map(|t| t.id);
        let block: Vec<crate::session::Track> = self.tracks.drain(r.clone()).collect();
        let at = if to > r.end { to - block.len() } else { to }.min(self.tracks.len());
        for (k, t) in block.into_iter().enumerate() {
            self.tracks.insert(at + k, t);
        }
        if let Some(i) = cur.and_then(|id| self.tracks.iter().position(|t| t.id == id)) {
            self.selected_track = i;
        }
        self.touch();
        true
    }

    /// A command that would change what is on track `ti`, or the order and number of tracks
    /// there, while it is off screen is refused (Paste, Duplicate, Move and Delete Track, ...):
    /// a click on a folded group's header makes its first track the current one.
    pub fn refuse_off_screen(&self, ti: usize) -> Result<(), String> {
        if self.track_folded(ti) {
            Err("The track is folded in its group: open the group first.".into())
        } else if self.tracks.get(ti).is_some_and(|t| t.hidden) {
            Err("The track is hidden: show it in the Tracks panel first.".into())
        } else {
            Ok(())
        }
    }

    /// Move track `i` one place up or down (Move Track Up / Down): inside its group it changes
    /// places with the next member, at the group's edge it leaves the group (it stays where it
    /// is, now outside), and an ungrouped track passes a whole group at once. A track folded out
    /// of sight is not moved. Its new place.
    pub fn move_track_step(&mut self, i: usize, up: bool) -> Result<usize, String> {
        let n = self.tracks.len();
        if i >= n {
            return Err("Select a track first.".into());
        }
        self.refuse_off_screen(i)?;
        let end = || format!("The track is already at the {}.", if up { "top" } else { "bottom" });
        let to = match self.tracks[i].group {
            Some(gid) => {
                let r = self.group_members(gid);
                if (up && i == r.start) || (!up && i + 1 == r.end) {
                    self.tracks[i].group = None;
                    self.selected_track = i;
                    self.touch();
                    return Ok(i);
                }
                if up { i - 1 } else { i + 1 }
            }
            None => {
                let j = if up { i.checked_sub(1) } else { (i + 1 < n).then_some(i + 1) }.ok_or_else(end)?;
                match self.tracks[j].group {
                    Some(og) => {
                        let r = self.group_members(og);
                        // above the group: to its first place; below it: just after its last
                        // member (the group moves up one place)
                        let place = if up { r.start } else { r.end };
                        self.move_track_to(i, place, None);
                        let to = if up { r.start } else { r.end - 1 };
                        self.selected_track = to;
                        return Ok(to);
                    }
                    None => j,
                }
            }
        };
        self.tracks.swap(i, to);
        self.selected_track = to;
        self.touch();
        Ok(to)
    }

    /// For a file with no place for groups (.sesx) and a bounce: every track carries what its group
    /// decided (mute, solo) and the groups go. How many groups there were.
    pub fn flatten_track_groups(&mut self) -> usize {
        let n = self.track_groups.len();
        if n == 0 {
            return 0;
        }
        let ms = self.track_mute_solo();
        for (t, (m, s)) in self.tracks.iter_mut().zip(ms) {
            t.mute = m;
            t.solo = s;
            t.group = None;
        }
        self.track_groups.clear();
        n
    }
}

/// What a row of the Multitrack editor shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    /// A group's header (its index in `Session::track_groups`).
    Group(usize),
    Track(usize),
}

/// One row: where it starts below the first row's top, its height (0: takes no room, and has
/// no paint, hit area, border or lane), the height of its open automation lane, and how far
/// its header is set in (a group's member).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    pub top: f32,
    pub h: f32,
    pub lane_h: f32,
    pub indent: f32,
}

impl Row {
    pub fn bottom(&self) -> f32 {
        self.top + self.h
    }
}

/// The Multitrack editor's rows, top to bottom: the one layout the drawing, the scrolling, the
/// vertical navigator, the drops and the anchors all use.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    pub rows: Vec<Row>,
    /// The row of each track.
    pub track_row: Vec<usize>,
    /// The header row of each group (by index in `Session::track_groups`).
    pub group_row: Vec<usize>,
    /// The height of every row together.
    pub total: f32,
}

impl Rows {
    /// Track `ti`'s row.
    pub fn track(&self, ti: usize) -> Option<&Row> {
        self.track_row.get(ti).and_then(|&r| self.rows.get(r))
    }

    /// Where `y` (points below the first row's top) falls: (row, fraction into it), skipping
    /// rows without height. Past the end: (number of rows, points past it).
    pub fn anchor(&self, y: f32) -> (usize, f32) {
        for (i, r) in self.rows.iter().enumerate() {
            if r.h > 0.0 && y < r.bottom() {
                return (i, ((y - r.top) / r.h).clamp(0.0, 1.0));
            }
        }
        (self.rows.len(), (y - self.total).max(0.0))
    }

    /// The `y` of an anchor from [`Rows::anchor`].
    pub fn anchor_y(&self, (i, f): (usize, f32)) -> f32 {
        match self.rows.get(i) {
            Some(r) => r.top + f * r.h,
            None => self.total + f,
        }
    }
}

/// Lay out the rows of `s`.
pub fn rows(s: &Session) -> Rows {
    let mut out = Rows { track_row: Vec::with_capacity(s.tracks.len()), ..Default::default() };
    out.group_row = vec![usize::MAX; s.track_groups.len()];
    let gi_of: HashMap<u64, usize> = s.track_groups.iter().enumerate().map(|(i, g)| (g.id, i)).collect();
    let mut y = 0.0f32;
    let mut prev_group: Option<u64> = None;
    for (ti, t) in s.tracks.iter().enumerate() {
        let gi = t.group.and_then(|g| gi_of.get(&g).copied());
        let g = gi.map(|i| &s.track_groups[i]);
        if let (Some(gi), Some(g)) = (gi, g)
            && prev_group != Some(g.id)
        {
            let members = s.group_members(g.id);
            let shown = s.tracks[members].iter().any(|t| !t.hidden);
            let h = if shown { g.head_h() } else { 0.0 };
            out.group_row[gi] = out.rows.len();
            out.rows.push(Row { kind: RowKind::Group(gi), top: y, h, lane_h: 0.0, indent: 0.0 });
            y += h;
        }
        prev_group = g.map(|g| g.id);
        let folded = g.is_some_and(|g| g.folded);
        let h = if t.hidden || folded { 0.0 } else { t.shown_height() };
        let lane_h = if h > 0.0 { t.lane_height() } else { 0.0 };
        out.track_row.push(out.rows.len());
        out.rows.push(Row { kind: RowKind::Track(ti), top: y, h, lane_h, indent: if g.is_some() { GROUP_INDENT } else { 0.0 } });
        y += h;
    }
    out.total = y;
    out
}

/// The track a clip or file let go at `y` (points below the first row's top) lands on: the one
/// under it, over an open group's header the group's first track on screen, below the last row
/// a new track ([`NEW_TRACK`]). None over a folded group's header: its tracks are out of sight.
pub fn drop_place(s: &Session, y: f32) -> Option<usize> {
    let lay = rows(s);
    if y >= lay.total {
        return Some(NEW_TRACK);
    }
    match lay.rows.iter().find(|r| r.h > 0.0 && y >= r.top && y < r.bottom())?.kind {
        RowKind::Track(ti) => Some(ti),
        RowKind::Group(gi) => s.group_members(s.track_groups[gi].id).find(|&i| s.on_screen(i)),
    }
}

/// Where a dragged track lands: before track place `to`, in `group` (None: outside every
/// group), the drop mark at `mark_y` (points below the first row's top), set in when it lands
/// inside a group. A folded group takes nothing: a drop there goes above or below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackDrop {
    pub to: usize,
    pub group: Option<u64>,
    pub mark_y: f32,
}

/// Where a track dragged to `y` (points below the first row's top) lands.
pub fn track_drop(s: &Session, rows: &Rows, y: f32) -> TrackDrop {
    let shown: Vec<&Row> = rows.rows.iter().filter(|r| r.h > 0.0).collect();
    let k = shown.iter().position(|r| y < r.top + r.h * 0.5).unwrap_or(shown.len());
    let prev = k.checked_sub(1).map(|i| shown[i]);
    let next = shown.get(k).copied();
    let mark_y = next.map(|r| r.top).or(prev.map(|r| r.bottom())).unwrap_or(0.0);
    let group_open = |gi: usize| s.track_groups.get(gi).filter(|g| !g.folded).map(|g| g.id);
    // the place after everything before the mark
    let to_after = |r: &Row| match r.kind {
        RowKind::Track(ti) => ti + 1,
        RowKind::Group(gi) => {
            let g = &s.track_groups[gi];
            if g.folded { s.group_members(g.id).end } else { s.group_members(g.id).start }
        }
    };
    let to = match next {
        Some(r) => match r.kind {
            RowKind::Track(ti) => ti,
            RowKind::Group(gi) => s.group_members(s.track_groups[gi].id).start,
        },
        None => prev.map(to_after).unwrap_or(0),
    };
    // inside: under an open group's header, between its members, or over the lower half of
    // its last member
    let group = match (prev.map(|r| r.kind), next.map(|r| r.kind)) {
        (Some(RowKind::Group(gi)), _) => group_open(gi),
        (_, Some(RowKind::Track(ti))) if s.tracks[ti].group.is_some() && !s.track_folded(ti) => {
            s.tracks[ti].group
        }
        (Some(RowKind::Track(pi)), _) if s.tracks[pi].group.is_some() && !s.track_folded(pi) => {
            let p = prev.unwrap_or(shown[0]);
            if y < p.bottom() {
                return TrackDrop { to: pi + 1, group: s.tracks[pi].group, mark_y: p.bottom() };
            }
            None
        }
        _ => None,
    };
    TrackDrop { to, group, mark_y }
}

/// Where a dragged group lands: before track place `to`, the mark at `mark_y`. Only between
/// whole groups and ungrouped tracks.
pub fn group_drop(s: &Session, rows: &Rows, y: f32) -> (usize, f32) {
    // the top-level items: (first track, top, bottom)
    let mut items: Vec<(usize, f32, f32)> = vec![];
    for r in rows.rows.iter() {
        match r.kind {
            RowKind::Group(gi) => {
                let m = s.group_members(s.track_groups[gi].id);
                let bottom = rows.track(m.end.saturating_sub(1)).map(|r| r.bottom()).unwrap_or(r.bottom());
                if bottom > r.top {
                    items.push((m.start, r.top, bottom));
                }
            }
            RowKind::Track(ti) if s.tracks[ti].group.is_none() && r.h > 0.0 => items.push((ti, r.top, r.bottom())),
            _ => {}
        }
    }
    match items.iter().find(|(_, a, b)| y < (a + b) * 0.5) {
        Some((ti, a, _)) => (*ti, *a),
        None => (s.tracks.len(), items.last().map(|i| i.2).unwrap_or(0.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(n: usize) -> Session {
        let mut s = Session::new("t", 48000, n);
        for (i, t) in s.tracks.iter_mut().enumerate() {
            t.height = 100.0;
            t.name = format!("T{i}");
        }
        s
    }

    fn names(s: &Session) -> Vec<String> {
        s.tracks.iter().map(|t| t.name.clone()).collect()
    }

    #[test]
    fn grouping_scattered_tracks_brings_them_together_in_order() {
        let mut s = session(5);
        let ids = [s.tracks[3].id, s.tracks[1].id];
        let g = s.group_tracks(&ids).unwrap();
        assert_eq!(names(&s), ["T0", "T1", "T3", "T2", "T4"]);
        assert_eq!(s.group_members(g), 1..3);
        // grouping tracks of another group moves them; the group left empty goes away
        let g2 = s.group_tracks(&[s.tracks[1].id, s.tracks[2].id]).unwrap();
        assert!(s.track_group(g).is_none() && s.track_groups.len() == 1 && s.track_group(g2).is_some());
        assert!(s.next_id >= g2, "the id came from the session's counter");
    }

    #[test]
    fn a_damaged_file_is_repaired() {
        let mut s = session(5);
        let g = |id: u64| TrackGroup { id, name: "G".into(), color: [1, 2, 3], folded: false, mute: false, solo: false, height: f32::NAN };
        // a duplicate id, a wild id, an unknown id, a group with no member, split members
        s.track_groups = vec![g(500), g(500), g(u64::MAX), g(700)];
        s.tracks[0].group = Some(500);
        s.tracks[2].group = Some(500);
        s.tracks[1].group = Some(u64::MAX);
        s.tracks[3].group = Some(999);
        s.normalize_track_groups();
        assert_eq!(names(&s), ["T0", "T2", "T1", "T3", "T4"], "split members joined at the first one's place");
        assert_eq!(s.track_groups.len(), 2, "duplicate and empty groups gone: {:?}", s.track_groups);
        assert!(s.tracks[1].group == Some(500) && s.tracks[3].group.is_none());
        let wild = s.tracks[2].group.unwrap();
        assert!(wild <= MAX_ID && wild != 500, "a wild id got a fresh one");
        assert!(s.track_groups.iter().all(|g| g.height.is_finite()));
    }

    #[test]
    fn the_mix_plays_group_mute_and_solo_as_the_members() {
        let mut s = session(3);
        let g = s.group_tracks(&[s.tracks[0].id, s.tracks[1].id]).unwrap();
        assert_eq!(s.track_mute_solo(), vec![(false, false); 3]);
        s.track_group_mut(g).unwrap().mute = true;
        assert_eq!(s.track_mute_solo(), vec![(true, false), (true, false), (false, false)]);
        s.track_group_mut(g).unwrap().mute = false;
        s.track_group_mut(g).unwrap().solo = true;
        assert_eq!(s.track_mute_solo(), vec![(false, true), (false, true), (false, false)]);
    }

    #[test]
    fn rows_of_folded_and_hidden_tracks_take_no_room() {
        let mut s = session(4);
        let g = s.group_tracks(&[s.tracks[1].id, s.tracks[2].id]).unwrap();
        let r = rows(&s);
        assert_eq!(r.rows.len(), 5);
        assert_eq!(r.total, 400.0 + GROUP_HEAD_H);
        assert_eq!(r.track(1).unwrap().top, 100.0 + GROUP_HEAD_H);
        s.set_group_folded(g, true);
        let r = rows(&s);
        assert_eq!(r.total, 200.0 + GROUP_HEAD_H);
        assert!(r.track(1).unwrap().h == 0.0 && r.track(2).unwrap().h == 0.0);
        assert!(r.rows[r.group_row[0]].h == GROUP_HEAD_H, "the folded group keeps its header row");
        // all members hidden: no header either
        s.set_group_folded(g, false);
        s.tracks[1].hidden = true;
        s.tracks[2].hidden = true;
        assert_eq!(rows(&s).total, 200.0);
    }
}
