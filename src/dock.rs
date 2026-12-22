//! Draws the current workspace: panel groups (tabbed stacks) in columns and rows around the
//! editor, and the panels only workspaces show (Video, Tracks, Metadata, Phase Analysis, Phase
//! Meter, Match Loudness, Diagnostics, Transport, Time, Zoom).

use crate::app::App;
use crate::layout::sub_panel;
use crate::theme::{self, Icon};
use crate::workspace::{Group, Layout, PanelId};
use egui::{Color32, FontId, Frame, Margin, Rect, Sense, Stroke, pos2, vec2};

/// The smallest bottom-row height that still shows all of Selection/View (its tab, the time
/// format dropdown and the Start/End/Duration rows): the row's resize stopper.
pub const SELECTION_VIEW_MIN_H: f32 = 142.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Region {
    Left,
    Left2,
    Right,
    Right2,
    Top,
    Bottom,
    Bottom2,
    /// A separate window (index into `Layout::windows`).
    Float(usize),
    /// A panel group floating over the main window (index into `Layout::floats`).
    Over(usize),
    /// One more column left of the editor, right of it, or row above it (index into
    /// `Layout::more_left`, `more_right`, `more_top`; ISSUES.md #322).
    LeftN(usize),
    RightN(usize),
    TopN(usize),
}

impl Region {
    /// The region a [`Region::key`] names.
    pub fn from_key(k: usize) -> Option<Region> {
        Some(match k {
            0 => Region::Left,
            1 => Region::Left2,
            2 => Region::Right,
            3 => Region::Right2,
            4 => Region::Top,
            5 => Region::Bottom,
            6 => Region::Bottom2,
            k if k >= 500 => Region::TopN(k - 500),
            k if k >= 400 => Region::RightN(k - 400),
            k if k >= 300 => Region::LeftN(k - 300),
            k if k >= 200 => Region::Over(k - 200),
            k if k >= 100 => Region::Float(k - 100),
            _ => return None,
        })
    }

    pub fn key(self) -> usize {
        match self {
            Region::Left => 0,
            Region::Left2 => 1,
            Region::Right => 2,
            Region::Right2 => 3,
            Region::Top => 4,
            Region::Bottom => 5,
            Region::Bottom2 => 6,
            Region::Float(i) => 100 + i.min(99),
            Region::Over(i) => 200 + i.min(99),
            Region::LeftN(i) => 300 + i.min(99),
            Region::RightN(i) => 400 + i.min(99),
            Region::TopN(i) => 500 + i,
        }
    }
}

static NO_GROUPS: Vec<Group> = Vec::new();

/// A panel tab being dragged: the panel's title (`PanelId::from_title` finds the panel again).
#[derive(Clone, Debug, PartialEq)]
pub struct TabDrag(pub String);

/// Where a dragged tab lands on a group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropSide {
    /// Into the group, as its last tab.
    Into,
    /// A new group of its own before the group (above it in a column, left of it in a row).
    Before,
    /// A new group of its own after the group.
    After,
    /// Out of the main window, into a window of its own.
    Window,
    /// Floating over the main window, its top-left corner here (points).
    Float(f32, f32),
    /// A column (or row) of its own beside the group's: `true` on its left (above a row's group),
    /// `false` on its right (below).
    Beside(bool),
    /// A new column or row at that edge of the editor.
    Editor(EditorEdge),
    /// Into the group at this tab position (dropped on its tab row, between two tabs).
    IntoAt(usize),
}

/// An edge of the editor a panel can be docked against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditorEdge {
    Left,
    Right,
    Top,
    Bottom,
}

/// A panel tab dropped this frame, applied once the frame's groups are drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct TabDrop {
    pub panel: PanelId,
    pub region: Region,
    pub gi: usize,
    pub side: DropSide,
}

impl Region {
    /// Whether the region's groups stack top to bottom (the side columns and windows) rather
    /// than sit side by side (the rows above and under the editor).
    fn stacks(self) -> bool {
        !matches!(self, Region::Top | Region::Bottom | Region::Bottom2 | Region::TopN(_))
    }
}

/// A docked group's body as a craft drop target for panel tabs: the middle half takes the tab
/// into the group, the outer quarters along the region's axis split the group there.
struct GroupTarget {
    body: Rect,
    stacks: bool,
}

impl GroupTarget {
    /// The nearest edge within a quarter of the group splits there: along the region's axis a new
    /// group in the same column (row), across it a column (row) of its own beside this one;
    /// anywhere else the panel joins the group.
    fn side_at(&self, at: egui::Pos2) -> DropSide {
        let b = self.body;
        let fx = (at.x - b.left()) / b.width().max(1.0);
        let fy = (at.y - b.top()) / b.height().max(1.0);
        let edges = [(fx, EditorEdge::Left), (1.0 - fx, EditorEdge::Right), (fy, EditorEdge::Top), (1.0 - fy, EditorEdge::Bottom)];
        let (d, edge) = edges.into_iter().fold((f32::MAX, EditorEdge::Left), |m, e| if e.0 < m.0 { e } else { m });
        if d >= 0.25 {
            return DropSide::Into;
        }
        match (edge, self.stacks) {
            (EditorEdge::Top, true) | (EditorEdge::Left, false) => DropSide::Before,
            (EditorEdge::Bottom, true) | (EditorEdge::Right, false) => DropSide::After,
            (EditorEdge::Left, true) | (EditorEdge::Top, false) => DropSide::Beside(true),
            (EditorEdge::Right, true) | (EditorEdge::Bottom, false) => DropSide::Beside(false),
        }
    }

    /// The part of the group the panel would take.
    fn area(&self, side: DropSide) -> Rect {
        let b = self.body;
        let top = Rect::from_min_max(b.min, pos2(b.right(), b.center().y));
        let bottom = Rect::from_min_max(pos2(b.left(), b.center().y), b.max);
        let left = Rect::from_min_max(b.min, pos2(b.center().x, b.bottom()));
        let right = Rect::from_min_max(pos2(b.center().x, b.top()), b.max);
        match (side, self.stacks) {
            (DropSide::Before, true) | (DropSide::Beside(true), false) => top,
            (DropSide::After, true) | (DropSide::Beside(false), false) => bottom,
            (DropSide::Before, false) | (DropSide::Beside(true), true) => left,
            (DropSide::After, false) | (DropSide::Beside(false), true) => right,
            _ => b,
        }
    }
}

/// A group's tab row as a drop target for tabs from other groups: the panel joins the group,
/// between the two tabs nearest the pointer (an insertion line shows where). A tab of this group
/// is left to the row's own reordering.
struct RowTarget {
    row: Rect,
    tabs: Vec<Rect>,
    own: Vec<String>,
}

impl RowTarget {
    fn index_at(&self, at: egui::Pos2) -> usize {
        self.tabs.iter().filter(|t| t.center().x < at.x).count()
    }

    fn line_x(&self, i: usize) -> f32 {
        match (self.tabs.get(i), self.tabs.last()) {
            (Some(t), _) => t.left(),
            (None, Some(last)) => last.right(),
            _ => self.row.left() + 4.0,
        }
    }
}

impl craft_ui::runtime::drag::DropTarget<TabDrag> for RowTarget {
    type Drop = (String, usize);

    fn accept(&self, payload: &TabDrag, at: egui::Pos2, _: craft_ui::contract::DropOperation) -> Option<Self::Drop> {
        if self.own.contains(&payload.0) {
            return None;
        }
        Some((payload.0.clone(), self.index_at(at)))
    }

    fn mark(&self, drop: &Self::Drop) -> craft_ui::runtime::drag::DropMark {
        let x = self.line_x(drop.1);
        craft_ui::runtime::drag::DropMark::line(pos2(x, self.row.top() + 2.0), pos2(x, self.row.bottom() - 2.0))
    }
}

impl craft_ui::runtime::drag::DropTarget<TabDrag> for GroupTarget {
    type Drop = (String, DropSide);

    fn accept(&self, payload: &TabDrag, at: egui::Pos2, _: craft_ui::contract::DropOperation) -> Option<Self::Drop> {
        Some((payload.0.clone(), self.side_at(at)))
    }

    fn mark(&self, drop: &Self::Drop) -> craft_ui::runtime::drag::DropMark {
        match drop.1 {
            DropSide::Into => craft_ui::runtime::drag::DropMark::Into(self.body),
            side => craft_ui::runtime::drag::DropMark::region(self.area(side)),
        }
    }
}

/// The editor as a drop target for panel tabs: a band along each edge takes the panel as a new
/// column (row) there; the middle takes nothing.
pub struct EditorTarget {
    pub body: Rect,
}

impl EditorTarget {
    fn band(&self) -> (f32, f32) {
        ((self.body.width() * 0.18).clamp(36.0, 160.0), (self.body.height() * 0.18).clamp(36.0, 140.0))
    }

    fn edge_at(&self, at: egui::Pos2) -> Option<EditorEdge> {
        let (bx, by) = self.band();
        let b = self.body;
        let edges = [
            (at.x - b.left(), bx, EditorEdge::Left),
            (b.right() - at.x, bx, EditorEdge::Right),
            (at.y - b.top(), by, EditorEdge::Top),
            (b.bottom() - at.y, by, EditorEdge::Bottom),
        ];
        edges.into_iter().filter(|e| e.0 >= 0.0 && e.0 < e.1).min_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1))).map(|e| e.2)
    }

    fn area(&self, edge: EditorEdge) -> Rect {
        let b = self.body;
        let (w, h) = ((b.width() * 0.28).max(120.0).min(b.width()), (b.height() * 0.28).max(90.0).min(b.height()));
        match edge {
            EditorEdge::Left => Rect::from_min_size(b.min, vec2(w, b.height())),
            EditorEdge::Right => Rect::from_min_max(pos2(b.right() - w, b.top()), b.max),
            EditorEdge::Top => Rect::from_min_size(b.min, vec2(b.width(), h)),
            EditorEdge::Bottom => Rect::from_min_max(pos2(b.left(), b.bottom() - h), b.max),
        }
    }
}

impl craft_ui::runtime::drag::DropTarget<TabDrag> for EditorTarget {
    type Drop = (String, EditorEdge);

    fn accept(&self, payload: &TabDrag, at: egui::Pos2, _: craft_ui::contract::DropOperation) -> Option<Self::Drop> {
        self.edge_at(at).map(|e| (payload.0.clone(), e))
    }

    fn mark(&self, drop: &Self::Drop) -> craft_ui::runtime::drag::DropMark {
        craft_ui::runtime::drag::DropMark::region(self.area(drop.1))
    }
}

/// The columns on one side of the editor, outermost first (empty ones left out), with widths:
/// the two fixed ones, then the side's more (ISSUES.md #322).
fn take_side(l: &mut Layout, left: bool) -> Vec<(Vec<Group>, f32)> {
    let mut cols = if left {
        vec![(std::mem::take(&mut l.left), l.left_w), (std::mem::take(&mut l.left2), l.left2_w)]
    } else {
        vec![(std::mem::take(&mut l.right2), l.right2_w), (std::mem::take(&mut l.right), l.right_w)]
    };
    let more = if left { &mut l.more_left } else { &mut l.more_right };
    cols.extend(std::mem::take(more).into_iter().map(|c| (c.groups, c.size)));
    cols.into_iter().filter(|c| !c.0.is_empty()).collect()
}

/// Puts a side's columns (outermost first) back: the first two in the fixed places, the rest
/// as the side's more columns.
fn put_side(l: &mut Layout, left: bool, cols: Vec<(Vec<Group>, f32)>) {
    let w = |x: f32| if x < 120.0 { 280.0 } else { x };
    let mut it = cols.into_iter();
    let (o, i) = (it.next().unwrap_or_default(), it.next().unwrap_or_default());
    let rest: Vec<crate::workspace::Column> = it.map(|(groups, size)| crate::workspace::Column { groups, size: w(size) }).collect();
    if left {
        (l.left, l.left_w, l.left2, l.left2_w) = (o.0, w(o.1), i.0, w(i.1));
        l.more_left = rest;
    } else {
        (l.right2, l.right2_w, l.right, l.right_w) = (o.0, w(o.1), i.0, w(i.1));
        l.more_right = rest;
    }
}

/// The rows above the editor, top first (empty ones left out), with heights.
fn take_top(l: &mut Layout) -> Vec<(Vec<Group>, f32)> {
    let mut rows = vec![(std::mem::take(&mut l.top), l.top_h)];
    rows.extend(std::mem::take(&mut l.more_top).into_iter().map(|c| (c.groups, c.size)));
    rows.into_iter().filter(|c| !c.0.is_empty()).collect()
}

fn put_top(l: &mut Layout, rows: Vec<(Vec<Group>, f32)>) {
    let h = |x: f32| if x < 60.0 { 220.0 } else { x };
    let mut it = rows.into_iter();
    let first = it.next().unwrap_or_default();
    (l.top, l.top_h) = (first.0, h(first.1));
    l.more_top = it.map(|(groups, size)| crate::workspace::Column { groups, size: h(size) }).collect();
}

/// The regions on the editor's sides that hold panel groups in place (not windows or floats).
fn docked_regions(l: &Layout) -> Vec<Region> {
    let mut v = vec![Region::Left, Region::Left2, Region::Right, Region::Right2, Region::Top, Region::Bottom, Region::Bottom2];
    v.extend((0..l.more_left.len()).map(Region::LeftN));
    v.extend((0..l.more_right.len()).map(Region::RightN));
    v.extend((0..l.more_top.len()).map(Region::TopN));
    v
}

/// Which set of columns (rows) a region belongs to, and its place among that set's non-empty
/// ones (outermost first; the rows top first).
fn line_of(l: &Layout, r: Region) -> Option<(Line, usize)> {
    let (line, order): (Line, Vec<Region>) = match r {
        Region::Left | Region::Left2 | Region::LeftN(_) => {
            (Line::Left, [Region::Left, Region::Left2].into_iter().chain((0..l.more_left.len()).map(Region::LeftN)).collect())
        }
        Region::Right | Region::Right2 | Region::RightN(_) => {
            (Line::Right, [Region::Right2, Region::Right].into_iter().chain((0..l.more_right.len()).map(Region::RightN)).collect())
        }
        Region::Top | Region::TopN(_) => (Line::Above, std::iter::once(Region::Top).chain((0..l.more_top.len()).map(Region::TopN)).collect()),
        Region::Bottom | Region::Bottom2 => (Line::Below, vec![Region::Bottom, Region::Bottom2]),
        _ => return None,
    };
    let filled: Vec<Region> = order.into_iter().filter(|x| !groups(l, *x).is_empty()).collect();
    Some((line, filled.iter().position(|x| *x == r).unwrap_or(0)))
}

/// The innermost non-empty region of a set (the one nearest the editor; the last row below).
fn innermost(l: &Layout, line: Line) -> Region {
    let order: Vec<Region> = match line {
        Line::Left => [Region::Left, Region::Left2].into_iter().chain((0..l.more_left.len()).map(Region::LeftN)).collect(),
        Line::Right => [Region::Right2, Region::Right].into_iter().chain((0..l.more_right.len()).map(Region::RightN)).collect(),
        Line::Above => std::iter::once(Region::Top).chain((0..l.more_top.len()).map(Region::TopN)).collect(),
        Line::Below => vec![Region::Bottom, Region::Bottom2],
    };
    let fallback = order[0];
    order.into_iter().rev().find(|r| !groups(l, *r).is_empty()).unwrap_or(fallback)
}

/// The rows under the editor, top first (empty ones left out), with heights.
fn take_rows(l: &mut Layout) -> Vec<(Vec<Group>, f32)> {
    vec![(std::mem::take(&mut l.bottom), l.bottom_h), (std::mem::take(&mut l.bottom2), l.bottom2_h)]
        .into_iter()
        .filter(|c| !c.0.is_empty())
        .collect()
}

fn put_rows(l: &mut Layout, mut rows: Vec<(Vec<Group>, f32)>) {
    let h = |x: f32| if x < 60.0 { 142.0 } else { x };
    let lower = if rows.len() > 1 { rows.pop() } else { None };
    let upper = rows.pop();
    let (u, d) = (upper.unwrap_or_default(), lower.unwrap_or_default());
    (l.bottom, l.bottom_h, l.bottom2, l.bottom2_h) = (u.0, h(u.1), d.0, h(d.1));
}

/// Inserts a new column (row) holding `p` at `at` among a side's columns (outermost first) or the
/// rows under the editor; false when that side already has two and the caller stacks it instead.
fn insert_line(l: &mut Layout, which: Line, at: usize, p: PanelId) -> bool {
    let group = Group { tabs: vec![p], active: 0, weight: 1.0 };
    let mut lines = match which {
        Line::Left => take_side(l, true),
        Line::Right => take_side(l, false),
        Line::Above => take_top(l),
        Line::Below => take_rows(l),
    };
    let most = match which {
        Line::Left | Line::Right => crate::workspace::MAX_COLUMNS,
        Line::Above => crate::workspace::MAX_TOP_ROWS,
        Line::Below => 2,
    };
    let fits = lines.len() < most;
    if fits {
        let at = at.min(lines.len());
        lines.insert(at, (vec![group], 0.0));
    }
    match which {
        Line::Left => put_side(l, true, lines),
        Line::Right => put_side(l, false, lines),
        Line::Above => put_top(l, lines),
        Line::Below => put_rows(l, lines),
    }
    fits
}

/// The sets of columns (rows) a panel can open a new one in.
#[derive(Clone, Copy, PartialEq)]
enum Line {
    Left,
    Right,
    Above,
    Below,
}

/// Where `p` sits now: its region and its group's index there.
fn find_panel(l: &Layout, p: PanelId) -> Option<(Region, usize)> {
    let mut regions = docked_regions(l);
    regions.extend((0..l.windows.len()).map(Region::Float));
    regions.extend((0..l.floats.len()).map(Region::Over));
    regions.into_iter().find_map(|r| groups(l, r).iter().position(|g| g.tabs.contains(&p)).map(|i| (r, i)))
}

fn groups(l: &Layout, r: Region) -> &Vec<Group> {
    match r {
        Region::Float(i) => l.windows.get(i).map(|w| &w.groups).unwrap_or(&NO_GROUPS),
        Region::Over(i) => l.floats.get(i).map(|f| &f.groups).unwrap_or(&NO_GROUPS),
        Region::Left => &l.left,
        Region::Left2 => &l.left2,
        Region::Right => &l.right,
        Region::Right2 => &l.right2,
        Region::Top => &l.top,
        Region::Bottom => &l.bottom,
        Region::Bottom2 => &l.bottom2,
        Region::LeftN(i) => l.more_left.get(i).map(|c| &c.groups).unwrap_or(&NO_GROUPS),
        Region::RightN(i) => l.more_right.get(i).map(|c| &c.groups).unwrap_or(&NO_GROUPS),
        Region::TopN(i) => l.more_top.get(i).map(|c| &c.groups).unwrap_or(&NO_GROUPS),
    }
}

fn groups_mut(l: &mut Layout, r: Region) -> &mut Vec<Group> {
    match r {
        Region::Float(i) => {
            if i >= l.windows.len() {
                l.windows.resize_with(i + 1, Default::default);
            }
            &mut l.windows[i].groups
        }
        Region::Over(i) => {
            // no such float: an empty one, cleared again before the next frame draws
            if i >= l.floats.len() {
                l.floats.resize_with(i + 1, || crate::workspace::FloatPanel {
                    id: 0,
                    groups: vec![],
                    pos: [0.0, 0.0],
                    size: [0.0, 0.0],
                });
            }
            &mut l.floats[i].groups
        }
        Region::Left => &mut l.left,
        Region::Left2 => &mut l.left2,
        Region::Right => &mut l.right,
        Region::Right2 => &mut l.right2,
        Region::Top => &mut l.top,
        Region::Bottom => &mut l.bottom,
        Region::Bottom2 => &mut l.bottom2,
        Region::LeftN(i) | Region::RightN(i) | Region::TopN(i) => {
            let more = match r {
                Region::LeftN(_) => &mut l.more_left,
                Region::RightN(_) => &mut l.more_right,
                _ => &mut l.more_top,
            };
            // no such column: an empty one, dropped again when the layout is tidied
            if i >= more.len() {
                more.resize_with(i + 1, Default::default);
            }
            &mut more[i].groups
        }
    }
}

/// Moves the tab at `from` to `to`, counted in the order left once it is taken out; indices out
/// of range leave the tabs as they are.
pub fn move_tab<T>(tabs: &mut Vec<T>, from: usize, to: usize) {
    if from >= tabs.len() {
        return;
    }
    let t = tabs.remove(from);
    let to = to.min(tabs.len());
    tabs.insert(to, t);
}

/// Moves the border between groups `i` and `i + 1` (now `sa` and `sb` long) by `d` points,
/// keeping each at least a tab row and a little more; a fixed-size group (negative weight) keeps
/// a fixed size, the new one.
pub fn resize_pair(gs: &mut [Group], i: usize, sa: f32, sb: f32, d: f32) {
    const MIN: f32 = 56.0;
    let total = sa + sb;
    // a NaN or infinite size (a damaged weight in workspaces.json) leaves the pair as it is:
    // the clamp below panicked on it (ISSUES.md #449); `!(total >= ..)` is false for NaN
    if i + 1 >= gs.len() || !total.is_finite() || !sa.is_finite() || !sb.is_finite() || total < 2.0 * MIN || !d.is_finite() {
        return;
    }
    if !gs[i].weight.is_finite() || !gs[i + 1].weight.is_finite() {
        return;
    }
    let na = (sa + d).clamp(MIN, total - MIN);
    let nb = total - na;
    let (wa, wb) = (gs[i].weight, gs[i + 1].weight);
    match (wa > 0.0, wb > 0.0) {
        (true, true) => {
            let w = wa + wb;
            if !w.is_finite() {
                return;
            }
            gs[i].weight = w * na / total;
            gs[i + 1].weight = w - gs[i].weight;
        }
        (false, true) => gs[i].weight = -na,
        (true, false) => gs[i + 1].weight = -nb,
        (false, false) => {
            gs[i].weight = -na;
            gs[i + 1].weight = -nb;
        }
    }
}

/// Split `len` between groups: fixed sizes (negative weights) first, the rest by weight.
fn split(len: f32, gs: &[Group]) -> Vec<f32> {
    let fixed: f32 = gs
        .iter()
        .filter(|g| g.weight < 0.0)
        .map(|g| -g.weight)
        .sum();
    let wsum: f32 = gs
        .iter()
        .filter(|g| g.weight > 0.0)
        .map(|g| g.weight)
        .sum::<f32>()
        .max(1e-6);
    let rest = (len - fixed).max(0.0);
    gs.iter()
        .map(|g| {
            if g.weight < 0.0 {
                (-g.weight).min(len)
            } else {
                rest * g.weight / wsum
            }
        })
        .collect()
}

/// While docked panels draw, their own headers are left out (the group draws the tabs).
pub fn set_skip_headers(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("ac_skip_headers"), on));
}

pub fn skip_headers(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("ac_skip_headers")))
        .unwrap_or(false)
}

/// The group after `p`'s, in the order the panel menu's Move To lists the groups (docked,
/// windows, floating), going round: (region key, group index). None when `p` is in no group or
/// there is no other group (Move Panel to the Next Group, ISSUES #461).
pub(crate) fn next_group_for(lay: &Layout, p: PanelId) -> Option<(usize, usize)> {
    let mut regions = docked_regions(lay);
    regions.extend((0..lay.windows.len()).map(Region::Float));
    regions.extend((0..lay.floats.len()).map(Region::Over));
    let all: Vec<(usize, usize, bool)> =
        regions.into_iter().flat_map(|r| groups(lay, r).iter().enumerate().map(move |(gi, g)| (r.key(), gi, g.tabs.contains(&p)))).collect();
    let here = all.iter().position(|g| g.2)?;
    (1..all.len()).map(|k| all[(here + k) % all.len()]).find(|g| !g.2).map(|g| (g.0, g.1))
}

/// For tests: the group holding `p` (region key, group index).
#[cfg(test)]
pub(crate) fn group_of_for_test(lay: &Layout, p: PanelId) -> Option<(usize, usize)> {
    let mut regions = docked_regions(lay);
    regions.extend((0..lay.windows.len()).map(Region::Float));
    regions.extend((0..lay.floats.len()).map(Region::Over));
    regions.into_iter().find_map(|r| groups(lay, r).iter().position(|g| g.tabs.contains(&p)).map(|gi| (r.key(), gi)))
}

impl App {
    /// Lay out the workspace's panels; the editor takes what is left (drawn by the caller).
    pub fn dock(&mut self, ui: &mut egui::Ui) {
        // more columns and rows that lost their last panel go (between frames, so a drop never
        // finds its region renumbered)
        self.ws.layout.tidy_more();
        let lay = self.ws.layout.clone();
        // every group, named by its panels, for the panel menus' Move Panel To
        let mut named: Vec<(usize, usize, String)> = Vec::new();
        let mut regions = docked_regions(&lay);
        regions.extend((0..lay.windows.len()).map(Region::Float));
        regions.extend((0..lay.floats.len()).map(Region::Over));
        for r in regions {
            for (gi, g) in groups(&lay, r).iter().enumerate() {
                let label: Vec<&str> = g.tabs.iter().map(|t| t.title()).collect();
                named.push((r.key(), gi, label.join(" / ")));
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("ac_dock_groups"), named));
        self.extra.splitters.clear();
        let key = self.ws.current.clone();
        let fill = Frame::new().fill(theme::bg()).inner_margin(Margin::same(1));
        if !lay.bottom2.is_empty() {
            egui::Panel::bottom(egui::Id::unique(("ws_b2", &key)))
                .resizable(true)
                .default_size(lay.bottom2_h)
                .size_range(60.0..=400.0)
                .frame(fill)
                .show(ui, |ui| self.dock_row(ui, Region::Bottom2));
        }
        if !lay.left.is_empty() {
            egui::Panel::left(egui::Id::unique(("ws_l", &key)))
                .resizable(true)
                .default_size(lay.left_w)
                .size_range(160.0..=900.0)
                .frame(fill)
                .show(ui, |ui| self.dock_column(ui, Region::Left));
        }
        if !lay.left2.is_empty() {
            egui::Panel::left(egui::Id::unique(("ws_l2", &key)))
                .resizable(true)
                .default_size(lay.left2_w)
                .size_range(90.0..=600.0)
                .frame(fill)
                .show(ui, |ui| self.dock_column(ui, Region::Left2));
        }
        // the more columns, each nearer the editor (ISSUES.md #322)
        for (i, c) in lay.more_left.iter().enumerate().filter(|(_, c)| !c.groups.is_empty()) {
            egui::Panel::left(egui::Id::unique(("ws_ln", &key, i)))
                .resizable(true)
                .default_size(c.size)
                .size_range(90.0..=900.0)
                .frame(fill)
                .show(ui, |ui| self.dock_column(ui, Region::LeftN(i)));
        }
        // a plug-in editor that just opened widens its column once to fit (the person can
        // still drag the border afterwards); the editor in the middle keeps 600 points
        let fit = self.plug_dock.fit_px.take().map(|px| {
            // the panel's frames, padding and scroll bar around the editor
            let w = px as f32 / ui.ctx().pixels_per_point().max(0.1) + 50.0;
            let room = ui.available_width()
                - 600.0
                - if lay.right.is_empty() || lay.right2.is_empty() {
                    0.0
                } else {
                    lay.right_w.min(lay.right2_w)
                };
            w.min(room).max(300.0)
        });
        let fit_in = |gs: &Vec<crate::workspace::Group>| {
            fit.filter(|_| gs.iter().any(|g| g.tabs.contains(&PanelId::PlugIns)))
        };
        if !lay.right2.is_empty() {
            let mut p = egui::Panel::right(egui::Id::unique(("ws_r2", &key)))
                .resizable(true)
                .default_size(lay.right2_w)
                .size_range(60.0..=1600.0)
                .frame(fill);
            if let Some(w) = fit_in(&lay.right2) {
                p = p.exact_size(w);
            }
            p.show(ui, |ui| self.dock_column(ui, Region::Right2));
        }
        if !lay.right.is_empty() {
            let mut p = egui::Panel::right(egui::Id::unique(("ws_r", &key)))
                .resizable(true)
                .default_size(lay.right_w)
                .size_range(160.0..=1600.0)
                .frame(fill);
            if let Some(w) = fit_in(&lay.right) {
                p = p.exact_size(w);
            }
            p.show(ui, |ui| self.dock_column(ui, Region::Right));
        }
        for (i, c) in lay.more_right.iter().enumerate().filter(|(_, c)| !c.groups.is_empty()) {
            egui::Panel::right(egui::Id::unique(("ws_rn", &key, i)))
                .resizable(true)
                .default_size(c.size)
                .size_range(90.0..=1600.0)
                .frame(fill)
                .show(ui, |ui| self.dock_column(ui, Region::RightN(i)));
        }
        if !lay.bottom.is_empty() {
            // a stopper: with Selection/View in the bottom row, the row can't be dragged
            // smaller than that panel's format dropdown and its two rows of times
            let min_b = if lay
                .bottom
                .iter()
                .any(|g| g.tabs.contains(&crate::workspace::PanelId::SelectionView))
            {
                SELECTION_VIEW_MIN_H
            } else {
                60.0
            };
            egui::Panel::bottom(egui::Id::unique(("ws_b", &key)))
                .resizable(true)
                .default_size(lay.bottom_h.max(min_b))
                .size_range(min_b..=700.0)
                .frame(fill)
                .show(ui, |ui| self.dock_row(ui, Region::Bottom));
        }
        if !lay.top.is_empty() {
            egui::Panel::top(egui::Id::unique(("ws_t", &key)))
                .resizable(true)
                .default_size(lay.top_h)
                .size_range(80.0..=800.0)
                .frame(fill)
                .show(ui, |ui| self.dock_row(ui, Region::Top));
        }
        for (i, c) in lay.more_top.iter().enumerate().filter(|(_, c)| !c.groups.is_empty()) {
            egui::Panel::top(egui::Id::unique(("ws_tn", &key, i)))
                .resizable(true)
                .default_size(c.size)
                .size_range(60.0..=800.0)
                .frame(fill)
                .show(ui, |ui| self.dock_row(ui, Region::TopN(i)));
        }
    }

    /// Panel groups floating over the main window: each a craft-styled window with its tab row
    /// (drag a tab onto a docked group to dock it back); its close button docks the panels back.
    pub fn float_panels(&mut self, ctx: &egui::Context) {
        self.ws.layout.floats.retain(|f| !f.groups.is_empty());
        let floats: Vec<(u64, [f32; 2], [f32; 2])> =
            self.ws.layout.floats.iter().map(|f| (f.id, f.pos, f.size)).collect();
        let mut close: Vec<u64> = Vec::new();
        for (i, (id, pos, size)) in floats.into_iter().enumerate() {
            let mut open = true;
            let title: Vec<&str> = self.ws.layout.floats[i]
                .groups
                .iter()
                .flat_map(|g| g.tabs.iter().map(|t| t.title()))
                .collect();
            let title = title.join(", ");
            // a craft header in AudioCraft's colours: the panels' names (drag here, or on any
            // empty part, to move the float) and a craft close button that docks them back
            let frame = Frame::new()
                .fill(theme::panel())
                .stroke(Stroke::new(1.0, theme::gray(60)))
                .corner_radius(theme::ROUND)
                .shadow(ctx.global_style().visuals.popup_shadow)
                .inner_margin(Margin::same(2));
            let shown = egui::Window::new(title.clone())
                .id(egui::Id::unique(("ac_float_panel", id)))
                .title_bar(false)
                .default_pos(pos)
                .default_size(size)
                .min_size([220.0, 140.0])
                .resizable(true)
                .collapsible(false)
                .frame(frame)
                .show(ctx, |ui| {
                    use craft_ui::contract::{Props as _, Show as _};
                    ui.set_min_size(ui.available_size());
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        craft_ui::display::Text::new(title.clone())
                            .role(craft_ui::style::TypeRole::Caption)
                            .shade(craft_ui::display::Shade::Muted)
                            .elide(craft_ui::display::Elide::End)
                            .show(ui);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("close"))
                                .label(format!("Close {title}"))
                                .tooltip("Dock these panels back in the main window")
                                .size(craft_theme::ControlSize::Sm)
                                .show(ui)
                                .clicked()
                            {
                                open = false;
                            }
                        });
                    });
                    // the groups take the room under the header
                    let rest = ui.available_rect_before_wrap();
                    let mut body = ui.new_child(egui::UiBuilder::new().max_rect(rest));
                    self.dock_column(&mut body, Region::Over(i));
                    ui.allocate_rect(rest, Sense::hover());
                });
            if let Some(r) = shown.map(|s| s.response.rect)
                && let Some(f) = self.ws.layout.floats.iter_mut().find(|f| f.id == id) {
                    f.pos = [r.left(), r.top()];
                    f.size = [r.width().max(220.0), r.height().max(140.0)];
                }
            if !open {
                close.push(id);
            }
        }
        for id in close {
            self.ws.layout.dock_float(id);
            self.ws.persist();
        }
    }

    /// Files dropped on a panel window of its own: into the Files browser when the window
    /// shows Files or Favorites, else opened as a drop on the main window opens them (a video
    /// goes to the Video panel, a session opens, audio opens as a file).
    pub fn drop_into_window(&mut self, id: u64, paths: Vec<std::path::PathBuf>) {
        // as on the main window: a question up refuses it, a session opens with its audio
        if self.close_queue.is_some()
            || self.close_after.is_some()
            || self.closing
            || self.busy_with().is_some()
            || paths.iter().any(|p| crate::library::is_session_file(p))
        {
            self.open_paths_asking(paths);
            return;
        }
        let paths = App::expand_folders(paths);
        if paths.is_empty() {
            self.status = "The dropped folder has no audio or video files.".into();
            return;
        }
        let browser = self.ws.layout.windows.iter().find(|w| w.id == id).is_some_and(|w| {
            w.groups.iter().any(|g| matches!(g.tabs.get(g.active), Some(PanelId::Files | PanelId::Favorites)))
        });
        for p in paths {
            if browser && !crate::video::is_video_path(&p) {
                self.import_path_into_browser(&p);
            } else {
                self.open_path(&p);
            }
        }
    }

    /// Panels in windows of their own: Window > New Window, a panel's Undock Panel, and the
    /// dual-monitor workspace's second window. Closing a window docks its panels back.
    pub fn float_windows(&mut self, ctx: &egui::Context) {
        let wins: Vec<(u64, [f32; 2], String)> = self
            .ws
            .layout
            .windows
            .iter()
            .map(|w| {
                let names: Vec<&str> = w
                    .groups
                    .iter()
                    .flat_map(|g| g.tabs.iter().map(|t| t.title()))
                    .collect();
                (
                    w.id,
                    w.size,
                    if names.is_empty() {
                        "AudioCraft - Panels".to_string()
                    } else {
                        format!("AudioCraft - {}", names.join(", "))
                    },
                )
            })
            .collect();
        let mut window_drops: Vec<(u64, Vec<std::path::PathBuf>)> = Vec::new();
        let mut close: Vec<u64> = Vec::new();
        for (i, (id, size, title)) in wins.into_iter().enumerate() {
            let vid = egui::ViewportId::from_hash_of(("ac_float", id));
            let mut builder = egui::ViewportBuilder::default()
                .with_title(title)
                .with_inner_size(size)
                .with_min_inner_size([260.0, 180.0]);
            if self.screenshot.is_some() {
                builder = builder.with_active(false);
            }
            let closed = ctx.show_viewport_immediate(vid, builder, |ui, _class| {
                // files dropped on this window arrive in its own input, not the main window's
                let here: Vec<std::path::PathBuf> = ui.ctx().input(|i| {
                    i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect()
                });
                if !here.is_empty() {
                    window_drops.push((id, here));
                }
                ui.painter().rect_filled(ui.max_rect(), 0.0, theme::bg());
                egui::Panel::top(egui::Id::unique(("float_bar", id))).exact_size(26.0).frame(Frame::new().fill(theme::panel_header()).inner_margin(Margin::symmetric(6, 2))).show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        crate::cmenu::menu_button(ui, "Add Panel", |ui| {
                            for p in PanelId::ALL {
                                if p == PanelId::PlugIns || p == PanelId::Mixer && self.ws.layout.contains(p) {
                                    continue;
                                }
                                let here = self.ws.layout.windows.iter().find(|w| w.id == id).map(|w| w.groups.iter().any(|g| g.tabs.contains(&p))).unwrap_or(false);
                                if crate::cmenu::item(ui, !here, p.title(), "", "").clicked() {
                                    self.ws.layout.add_to_window(id, p);
                                    ui.close();
                                }
                            }
                        });
                        use craft_ui::contract::{Props as _, Show as _};
                        if craft_ui::buttons::Button::new("Dock Back")
                            .size(craft_theme::ControlSize::Sm)
                            .tooltip("Put these panels back in the main window and close this window")
                            .show(ui)
                            .clicked()
                        {
                            close.push(id);
                        }
                    });
                });
                egui::CentralPanel::default().frame(Frame::new().fill(theme::bg()).inner_margin(Margin::same(1))).show(ui, |ui| {
                    if groups(&self.ws.layout, Region::Float(i)).is_empty() {
                        ui.centered_and_justified(|ui| {
                            use craft_ui::contract::Show as _;
                            craft_ui::display::Text::new("An empty window: add panels with Add Panel above.")
                                .shade(craft_ui::display::Shade::Muted)
                                .show(ui);
                        });
                    } else {
                        self.dock_column(ui, Region::Float(i));
                    }
                });
                if let Some(r) = ui.ctx().input(|i| i.viewport().inner_rect)
                    && let Some(w) = self.ws.layout.windows.iter_mut().find(|w| w.id == id) {
                        w.size = [r.width().max(260.0), r.height().max(180.0)];
                    }
                ui.ctx().input(|i| i.viewport().close_requested())
            });
            if closed {
                close.push(id);
            }
        }
        let had_close = !close.is_empty();
        for (id, paths) in window_drops {
            self.drop_into_window(id, paths);
        }
        for id in close {
            self.ws.layout.dock_window(id);
        }
        if had_close {
            // a window docked back is kept that way for the next start (ISSUES #460)
            self.ws.persist();
        }
    }

    fn dock_column(&mut self, ui: &mut egui::Ui, region: Region) {
        let r = ui.max_rect();
        let gs = groups(&self.ws.layout, region).clone();
        let sizes = split(r.height(), &gs);
        let mut y = r.top();
        for (gi, h) in sizes.iter().copied().enumerate() {
            let gr = Rect::from_min_size(pos2(r.left(), y), vec2(r.width(), h));
            y += h;
            self.dock_group(ui, gr, region, gi);
        }
        self.group_splitters(ui, region, r, &sizes, true);
        ui.allocate_rect(r, Sense::hover());
    }

    fn dock_row(&mut self, ui: &mut egui::Ui, region: Region) {
        let r = ui.max_rect();
        let gs = groups(&self.ws.layout, region).clone();
        let sizes = split(r.width(), &gs);
        let mut x = r.left();
        for (gi, w) in sizes.iter().copied().enumerate() {
            let gr = Rect::from_min_size(pos2(x, r.top()), vec2(w, r.height()));
            x += w;
            self.dock_group(ui, gr, region, gi);
        }
        self.group_splitters(ui, region, r, &sizes, false);
        ui.allocate_rect(r, Sense::hover());
    }

    /// The dividers between a column's (row's) groups: dragging one moves the border between the
    /// two groups beside it (their heights, or widths in a row); the workspace keeps the new sizes.
    fn group_splitters(&mut self, ui: &mut egui::Ui, region: Region, r: Rect, sizes: &[f32], stacked: bool) {
        let mut at = if stacked { r.top() } else { r.left() };
        for i in 0..sizes.len().saturating_sub(1) {
            at += sizes[i];
            let hit = if stacked {
                Rect::from_min_max(pos2(r.left(), at - 4.0), pos2(r.right(), at + 4.0))
            } else {
                Rect::from_min_max(pos2(at - 4.0, r.top()), pos2(at + 4.0, r.bottom()))
            };
            self.extra.splitters.push((region.key(), i, hit));
            let resp = ui.interact(hit, egui::Id::unique(("ac_group_split", region.key(), i)), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(if stacked {
                    egui::CursorIcon::ResizeVertical
                } else {
                    egui::CursorIcon::ResizeHorizontal
                });
                let line = if stacked {
                    [pos2(r.left() + 2.0, at), pos2(r.right() - 2.0, at)]
                } else {
                    [pos2(at, r.top() + 2.0), pos2(at, r.bottom() - 2.0)]
                };
                ui.painter().line_segment(line, Stroke::new(2.0, theme::accent()));
            }
            if resp.dragged() {
                let d = if stacked { resp.drag_delta().y } else { resp.drag_delta().x };
                if d != 0.0 {
                    resize_pair(groups_mut(&mut self.ws.layout, region), i, sizes[i], sizes[i + 1], d);
                }
            }
            if resp.drag_stopped() {
                self.ws.persist();
            }
        }
    }

    fn dock_group(&mut self, ui: &mut egui::Ui, rect: Rect, region: Region, gi: usize) {
        let Some(grp) = groups(&self.ws.layout, region).get(gi).cloned() else {
            return;
        };
        if grp.tabs.is_empty() || rect.height() < 4.0 || rect.width() < 4.0 {
            return;
        }
        let mut gui = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt((
            "dock",
            region.key(),
            gi,
        )));
        gui.set_clip_rect(rect);
        let active = grp.tabs.get(grp.active).copied().unwrap_or(grp.tabs[0]);
        // a click in a group makes its panel the one the panel commands act on (ISSUES #461):
        // the tab active once the tab row has taken the click (read before it, a click on tab B
        // of A|B made A current; ISSUES #791)
        let pressed = ui.input(|i| i.pointer.any_pressed()) && ui.rect_contains_pointer(rect);
        if active == PanelId::EffectsRack {
            self.rack_rect = rect;
            self.rack_layer = Some(gui.layer_id());
        }
        // Used by the drop handler on the next frame: dropping a file on a visible browser
        // imports it there, without placing a clip at the playhead. Keep every visible browser
        // separately; the list is cleared before the workspace is drawn each frame.
        if matches!(active, PanelId::Files | PanelId::Favorites) {
            self.files_drop_rects.push(rect);
        }
        sub_panel(&mut gui, |ui| {
            let tabs: Vec<(PanelId, &str)> = grp.tabs.iter().map(|p| (*p, p.title())).collect();
            let mut a = active;
            let mut row = theme::TabRow::default();
            theme::tab_header_ex(ui, &tabs, &mut a, Some(&mut row));
            // (a tab switches when the click ends, a frame after the press)
            if pressed || a != active {
                self.extra.current_panel = Some(a);
            }
            if let Some(g) = groups_mut(&mut self.ws.layout, region).get_mut(gi) {
                // a tab dragged to a new place in its group
                if let Some((from, to)) = row.moved {
                    move_tab(&mut g.tabs, from, to);
                }
                g.active = g.tabs.iter().position(|t| *t == a).unwrap_or(0);
            }
            // a tab dragged out of every group: released over the main window the panel floats
            // there; released outside it, it gets a window of its own
            if let (Some(p), Some(at)) = (row.torn.and_then(|i| tabs.get(i)).map(|t| t.0), row.torn_at) {
                let main = ui.ctx().content_rect();
                let side = if main.contains(at) && !matches!(region, Region::Float(_)) {
                    DropSide::Float(at.x - 40.0, at.y - 12.0)
                } else {
                    DropSide::Window
                };
                self.extra.tab_drop = Some(TabDrop { panel: p, region, gi, side });
            }
            // the tab row takes tabs from other groups between its own tabs
            if row.rect.is_positive() {
                let target = RowTarget {
                    row: row.rect,
                    tabs: row.tabs.clone(),
                    own: tabs.iter().map(|t| t.1.to_string()).collect(),
                };
                let zone = craft_ui::runtime::drag::DropZone::new(ui.layer_id(), row.rect);
                let owner = egui::Id::unique(("ac_row_drop", region.key(), gi));
                if let Some((title, at)) = craft_ui::runtime::drag::zone_target(ui, owner, zone, &target)
                    && let Some(p) = PanelId::from_title(&title) {
                        self.extra.tab_drop = Some(TabDrop { panel: p, region, gi, side: DropSide::IntoAt(at) });
                    }
            }
            // the body under the tab row takes tabs dragged from any group
            let body = Rect::from_min_max(pos2(rect.left(), row.rect.bottom().max(rect.top())), rect.max);
            if body.height() > 8.0 {
                let target = GroupTarget { body, stacks: region.stacks() };
                let zone = craft_ui::runtime::drag::DropZone::new(ui.layer_id(), body);
                let owner = egui::Id::unique(("ac_group_drop", region.key(), gi));
                if let Some((title, side)) = craft_ui::runtime::drag::zone_target(ui, owner, zone, &target)
                    && let Some(p) = PanelId::from_title(&title) {
                        self.extra.tab_drop = Some(TabDrop { panel: p, region, gi, side });
                    }
            }
            set_skip_headers(ui.ctx(), true);
            self.panel_content(ui, a);
            set_skip_headers(ui.ctx(), false);
        });
    }

    /// Applies the panel tab dropped this frame: into a group, beside it as a group of its own,
    /// or out into a window. A drop that would change nothing is let go.
    pub fn apply_tab_drop(&mut self) {
        let Some(d) = self.extra.tab_drop.take() else {
            return;
        };
        // a panel the person drags somewhere is theirs to keep (`Workspaces::shown_for_media`)
        self.ws.keep_panel(d.panel);
        self.place_tab_drop(d);
        // the arrangement survives a restart (and the workspace keeps it until Reset)
        self.ws.persist();
    }

    pub(crate) fn place_tab_drop(&mut self, d: TabDrop) {
        let lay = &mut self.ws.layout;
        if d.side == DropSide::Window {
            if lay.contains(d.panel) {
                lay.undock(d.panel);
            }
            return;
        }
        if let DropSide::Float(x, y) = d.side {
            if lay.contains(d.panel) {
                lay.float(d.panel, [x, y]);
            }
            return;
        }
        if let DropSide::Editor(edge) = d.side {
            if !lay.contains(d.panel) {
                return;
            }
            lay.remove(d.panel);
            let group = Group { tabs: vec![d.panel], active: 0, weight: 1.0 };
            let placed = match edge {
                // the innermost place on that side, next to the editor
                EditorEdge::Left => insert_line(lay, Line::Left, usize::MAX, d.panel),
                EditorEdge::Right => insert_line(lay, Line::Right, usize::MAX, d.panel),
                EditorEdge::Bottom => insert_line(lay, Line::Below, 0, d.panel),
                // a row of its own above the editor, nearest it (ISSUES.md #322)
                EditorEdge::Top => insert_line(lay, Line::Above, usize::MAX, d.panel),
            };
            if !placed {
                // that side is full: the panel joins its innermost column (or the upper row)
                let line = match edge {
                    EditorEdge::Left => Line::Left,
                    EditorEdge::Right => Line::Right,
                    EditorEdge::Top => Line::Above,
                    EditorEdge::Bottom => Line::Below,
                };
                let r = if line == Line::Below { Region::Bottom } else { innermost(lay, line) };
                groups_mut(lay, r).push(group);
            }
            return;
        }
        let Some(target) = groups(lay, d.region).get(d.gi).cloned() else {
            return;
        };
        // a panel of the group stays put through the move, to find the group again
        let Some(anchor) = target.tabs.iter().copied().find(|t| *t != d.panel) else {
            return;
        };
        if d.side == DropSide::Into && target.tabs.contains(&d.panel) {
            return;
        }
        lay.remove(d.panel);
        if let DropSide::Beside(before) = d.side {
            // a column (row) of its own beside the group's
            if let Some((region, _)) = find_panel(lay, anchor) {
                // the anchor's column among the side's columns (outermost first) or rows
                if let Some((line, c)) = line_of(lay, region) {
                    // the left side's columns run outward-in left to right, the right side's
                    // right to left, the rows top to bottom
                    let at = match (line, before) {
                        (Line::Right, true) | (Line::Left, false) | (Line::Below, false) | (Line::Above, false) => c + 1,
                        _ => c,
                    };
                    if insert_line(lay, line, at, d.panel) {
                        return;
                    }
                }
            }
        }
        // the target group's place after the remove: dropping the last panel of a float drops the
        // float and renumbers the later ones, so the old index named another float or none and
        // the panel landed in its default spot (ISSUES #446)
        let region = find_panel(lay, anchor).map(|(r, _)| r).unwrap_or(d.region);
        let d = TabDrop {
            side: match d.side {
                DropSide::Beside(true) => DropSide::Before,
                DropSide::Beside(false) => DropSide::After,
                s => s,
            },
            region,
            ..d
        };
        let col = groups_mut(lay, d.region);
        let Some(i) = col.iter().position(|g| g.tabs.contains(&anchor)) else {
            lay.show(d.panel);
            return;
        };
        match d.side {
            DropSide::Before | DropSide::After => {
                let w = col[i].weight;
                let weight = if w > 0.0 {
                    col[i].weight = w / 2.0;
                    w / 2.0
                } else {
                    1.0
                };
                let at = if d.side == DropSide::Before { i } else { i + 1 };
                col.insert(at, Group { tabs: vec![d.panel], active: 0, weight });
            }
            DropSide::IntoAt(at) => {
                let at = at.min(col[i].tabs.len());
                col[i].tabs.insert(at, d.panel);
                col[i].active = at;
            }
            _ => {
                col[i].tabs.push(d.panel);
                col[i].active = col[i].tabs.len() - 1;
            }
        }
    }

    /// The contents of one panel (without its header).
    pub fn panel_content(&mut self, ui: &mut egui::Ui, p: PanelId) {
        let pad = |ui: &mut egui::Ui, f: &mut dyn FnMut(&mut egui::Ui)| {
            Frame::new()
                .inner_margin(Margin::same(6))
                .show(ui, |ui| f(ui));
        };
        match p {
            PanelId::Files => {
                self.files_tab = crate::app::FilesTab::Files;
                self.files_panel(ui);
            }
            PanelId::Favorites => {
                self.files_tab = crate::app::FilesTab::Favorites;
                self.files_panel(ui);
            }
            PanelId::MediaBrowser => pad(ui, &mut |ui| self.media_browser(ui)),
            PanelId::EffectsRack => pad(ui, &mut |ui| self.effects_rack(ui)),
            PanelId::Markers => pad(ui, &mut |ui| self.markers_panel(ui)),
            PanelId::Properties => pad(ui, &mut |ui| self.properties_panel(ui)),
            PanelId::History => self.history_panel(ui),
            PanelId::Levels => self.levels_panel(ui),
            PanelId::SelectionView => self.selection_view(ui),
            PanelId::Essential => self.essential_panel(ui),
            PanelId::Mixer => {
                let r = ui.available_rect_before_wrap();
                let mut mui = ui.new_child(egui::UiBuilder::new().max_rect(r));
                mui.set_clip_rect(r);
                self.mixer_view(&mut mui);
                ui.allocate_rect(r, Sense::hover());
            }
            PanelId::FreqAnalysis => pad(ui, &mut |ui| self.freq_analysis_ui(ui)),
            PanelId::AmpStats => pad(ui, &mut |ui| self.amp_stats_ui(ui)),
            PanelId::Video => self.video_panel(ui),
            PanelId::Tracks => pad(ui, &mut |ui| self.tracks_panel(ui)),
            PanelId::Metadata => pad(ui, &mut |ui| self.metadata_panel(ui)),
            PanelId::PhaseAnalysis => pad(ui, &mut |ui| self.phase_analysis_panel(ui)),
            PanelId::PhaseMeter => pad(ui, &mut |ui| self.phase_meter_panel(ui)),
            PanelId::MatchLoudness => pad(ui, &mut |ui| self.match_loudness_panel(ui)),
            PanelId::Diagnostics => pad(ui, &mut |ui| self.diagnostics_panel(ui)),
            PanelId::Transport => self.transport_panel(ui),
            PanelId::Time => self.time_panel(ui),
            PanelId::Zoom => self.zoom_panel(ui),
            PanelId::PlugIns => pad(ui, &mut |ui| self.plugins_panel(ui)),
        }
    }

    fn video_panel(&mut self, ui: &mut egui::Ui) {
        let r = ui.available_rect_before_wrap().shrink(4.0);
        ui.painter().rect_filled(r, 0.0, crate::theme::gray(14));
        use crate::video::VideoState;
        let (playing, engine_pos) = {
            let e = self.engine.lock();
            (e.playing, e.pos)
        };
        let t = if playing {
            engine_pos
        } else {
            self.cur()
                .filter(|f| f.path.as_deref() == self.video.path())
                .map(|f| f.cursor)
                .unwrap_or(0.0)
        };
        // stopped: ask for the exact frame under the playhead at a sharper size
        if !playing && self.prefs.video_preview
            && let VideoState::Ready(m) = &self.video
                && m.info.width > 0 {
                    let ctx = ui.ctx().clone();
                    let seeker = self
                        .extra
                        .seeker
                        .get_or_insert_with(|| crate::video::FrameSeeker::new(Some(ctx)));
                    if seeker.wants(&m.path, t, m.info.fps) {
                        seeker.request(&m.path, t, &m.info, m.converted);
                    }
                }
        // playing: a stream decodes every frame from the playhead on at full frame rate
        let mut play_key: Option<usize> = None;
        if playing && self.prefs.video_preview {
            if let VideoState::Ready(m) = &self.video
                && m.info.width > 0 {
                    // frames as wide as the panel shows them (in steps, so resizing doesn't restart)
                    let px =
                        ((r.width() * ui.ctx().pixels_per_point()) / 160.0).ceil() as u32 * 160;
                    let ok = self
                        .extra
                        .play_stream
                        .as_ref()
                        .map(|s| s.serves(&m.path, t))
                        .unwrap_or(false);
                    // A computer that can't keep up gets fewer, smaller frames instead of a stall.
                    // Only judged once pictures flow: a big clip's seek and warm-up (about a second
                    // for 4K AV1) is not lag, and restarting for it would never let a picture through.
                    let lagging = self
                        .extra
                        .play_stream
                        .as_ref()
                        .filter(|s| ok && s.flowing_for() > 2.0 && s.behind(t) > 0.6)
                        .map(|s| (s.fps, s.width));
                    if !ok || lagging.is_some() {
                            let (fps, width) = match lagging {
                                Some((f, w)) => ((f / 2.0).max(12.0), (w * 3 / 4).max(480)),
                                None => self
                                    .extra
                                    .play_stream
                                    .as_ref()
                                    .filter(|s| s.path_is(&m.path))
                                    .map(|s| (s.fps, s.width))
                                    .unwrap_or((
                                        m.info.fps,
                                        crate::video::res_width(&m.info, px.min(1920)),
                                    )),
                            };
                            // start as far ahead as the last decoder needed to warm up
                            let lead = self.extra.video_lead.clamp(0.0, 2.0);
                            let mut ps = crate::video::PlayStream::launch(
                                &m.path,
                                t + lead,
                                &m.info,
                                m.converted,
                                width,
                                fps,
                                Some(ui.ctx().clone()),
                            );
                            ps.lead = lead;
                            self.extra.play_stream = Some(ps);
                        }
                    if let Some(ps) = &mut self.extra.play_stream {
                        ps.advance(t);
                        if let Some(s) = ps.startup {
                            self.extra.video_lead = s;
                        }
                        if ps.current.is_some() {
                            play_key = Some(usize::MAX / 2 + ps.serial);
                        }
                    }
                }
        } else {
            self.extra.play_stream = None;
        }
        let exact = match (&self.video, &self.extra.seeker, playing) {
            (VideoState::Ready(m), Some(sk), false) => sk
                .exact_time(&m.path, t, m.info.fps)
                .map(|ft| (ft, m.path.clone(), m.info.fps)),
            _ => None,
        };
        let picked = match &self.video {
            VideoState::Empty => None,
            VideoState::Loading(p) => {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                ui.painter().text(
                    r.center() - vec2(0.0, 12.0),
                    egui::Align2::CENTER_CENTER,
                    "Importing video…",
                    FontId::proportional(14.0),
                    theme::accent(),
                );
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    name,
                    FontId::proportional(12.0),
                    theme::text_dim(),
                );
                let phase = (ui.ctx().input(|i| i.time) * 1.5) % 1.0;
                let bar = egui::Rect::from_min_size(
                    egui::pos2(r.center().x - 80.0, r.center().y + 18.0),
                    vec2(160.0, 3.0),
                );
                ui.painter().rect_filled(bar, 0.0, crate::theme::gray(60));
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(bar.min, vec2(bar.width() * phase as f32, 3.0)),
                    0.0,
                    theme::accent(),
                );
                None
            }
            VideoState::Error(e) => {
                // A visible slate, so an imported video is never mistaken for a silent WAV even
                // when the bundled decoder is missing from this installation.
                let slate = r.shrink(16.0);
                ui.painter()
                    .rect_filled(slate, 4.0, Color32::from_rgb(26, 36, 44));
                let step = slate.width() / 8.0;
                for i in 0..8 {
                    let x = slate.min.x + i as f32 * step;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(x, slate.min.y),
                            vec2(5.0, slate.height()),
                        ),
                        0.0,
                        Color32::from_rgb(44, 58, 68),
                    );
                }
                let name = e
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "video".into());
                let short: String = name.chars().take(38).collect();
                ui.painter().text(
                    r.center() - vec2(0.0, 30.0),
                    egui::Align2::CENTER_CENTER,
                    "VIDEO",
                    FontId::proportional(20.0),
                    theme::accent(),
                );
                ui.painter().text(
                    r.center() - vec2(0.0, 4.0),
                    egui::Align2::CENTER_CENTER,
                    short,
                    FontId::proportional(12.0),
                    crate::theme::gray(235),
                );
                let first: String = e
                    .message
                    .lines()
                    .next()
                    .unwrap_or(&e.message)
                    .chars()
                    .take(72)
                    .collect();
                ui.painter().text(
                    r.center() + vec2(0.0, 18.0),
                    egui::Align2::CENTER_CENTER,
                    first,
                    FontId::proportional(10.0),
                    Color32::from_rgb(210, 130, 120),
                );
                ui.painter().text(r.center() + vec2(0.0, 34.0), egui::Align2::CENTER_CENTER, "A format AudioCraft can't read can be converted: File > Convert Unsupported Files.", FontId::proportional(10.0), theme::text_dim());
                None
            }
            VideoState::Ready(m) => {
                if !self.prefs.video_preview {
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        "Video preview is off",
                        FontId::proportional(13.0),
                        theme::text_dim(),
                    );
                    None
                } else {
                    let info = format!(
                        "{}×{} · {:.1} fps · {:.1}s{}",
                        m.info.width,
                        m.info.height,
                        m.info.fps,
                        m.info.duration,
                        if m.complete {
                            String::new()
                        } else {
                            format!(" · loading preview ({} frames)", m.frames.len())
                        }
                    );
                    if m.frames.is_empty() && exact.is_none() && play_key.is_none() {
                        ui.painter().text(
                            r.center() - vec2(0.0, 8.0),
                            egui::Align2::CENTER_CENTER,
                            &m.name,
                            FontId::proportional(13.0),
                            theme::text(),
                        );
                        ui.painter().text(
                            r.center() + vec2(0.0, 10.0),
                            egui::Align2::CENTER_CENTER,
                            "Decoding the preview…",
                            FontId::proportional(11.0),
                            theme::text_dim(),
                        );
                        None
                    } else {
                        // the exact frame (stopped) wins over the nearest cached thumbnail
                        let idx = match (play_key, &exact) {
                            (Some(k), _) => k,
                            (None, Some((ft, _, _))) => usize::MAX - (ft * 1000.0) as usize,
                            (None, None) => m.frame_at(t).map(|(i, _)| i).unwrap_or(0),
                        };
                        Some((idx, 0, 0, m.name.clone(), info))
                    }
                }
            }
        };
        if let Some((idx, _, _, name, info)) = picked {
            if self.video_tex.as_ref().map(|t| t.0) != Some(idx) {
                let frame = match (&exact, &self.extra.seeker) {
                    _ if play_key.is_some() => self
                        .extra
                        .play_stream
                        .as_ref()
                        .and_then(|s| s.current.clone()),
                    (Some((_, path, fps)), Some(sk)) => sk.frame_for(path, t, *fps),
                    _ => match &self.video {
                        VideoState::Ready(m) => m.frame_at(t).map(|(_, f)| f.clone()),
                        _ => None,
                    },
                };
                if let Some(f) = frame
                    && f.rgba.len() == f.width as usize * f.height as usize * 4 {
                        // opaque pixels: no alpha conversion needed; the texture is updated in place
                        let img = egui::ColorImage::from_rgba_premultiplied(
                            [f.width.max(1) as usize, f.height.max(1) as usize],
                            &f.rgba,
                        );
                        match &mut self.video_tex {
                            Some((k, tex)) if tex.size() == img.size => {
                                tex.set(img, egui::TextureOptions::LINEAR);
                                *k = idx;
                            }
                            _ => {
                                self.video_tex = Some((
                                    idx,
                                    ui.ctx().load_texture(
                                        "video_frame",
                                        img,
                                        egui::TextureOptions::LINEAR,
                                    ),
                                ))
                            }
                        }
                    }
            }
            if let Some((_, tex)) = &self.video_tex {
                // the picture above, one caption line below it: name (shortened to fit) and time on
                // the left, the clip's format on the right, never drawn over each other
                let caption_h = 18.0;
                let pic = egui::Rect::from_min_max(
                    r.min,
                    egui::pos2(r.max.x, (r.max.y - caption_h).max(r.min.y + 1.0)),
                );
                let [tw, th] = tex.size();
                let scale = (pic.width() / tw.max(1) as f32).min(pic.height() / th.max(1) as f32);
                let sz = vec2(tw as f32 * scale, th as f32 * scale);
                let img_rect = egui::Rect::from_center_size(pic.center(), sz);
                ui.painter().image(
                    tex.id(),
                    img_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                let p = ui.painter().with_clip_rect(r);
                let y = r.max.y - caption_h / 2.0;
                let time = format!("{:.2}s", t.max(0.0));
                let tg = p.layout_no_wrap(time, FontId::monospace(11.0), crate::theme::gray(230));
                let ig = p.layout_no_wrap(info, FontId::proportional(10.0), theme::text_dim());
                let avail = r.width() - 12.0;
                // the format line gives way first when the panel is narrow
                let show_info = tg.size().x + ig.size().x + 80.0 <= avail;
                let name_w =
                    avail - tg.size().x - 10.0 - if show_info { ig.size().x + 14.0 } else { 0.0 };
                let mut job = egui::text::LayoutJob::single_section(
                    name,
                    egui::TextFormat::simple(FontId::proportional(11.0), crate::theme::gray(230)),
                );
                job.wrap = egui::text::TextWrapping {
                    max_width: name_w.max(0.0),
                    max_rows: 1,
                    break_anywhere: true,
                    overflow_character: Some('\u{2026}'),
                };
                let ng = p.layout_job(job);
                let mut x = r.min.x + 6.0;
                if name_w > 24.0 {
                    p.galley(
                        egui::pos2(x, y - ng.size().y / 2.0),
                        ng.clone(),
                        Color32::WHITE,
                    );
                    x += ng.size().x + 10.0;
                }
                p.galley(egui::pos2(x, y - tg.size().y / 2.0), tg, Color32::WHITE);
                if show_info {
                    p.galley(
                        egui::pos2(r.max.x - 6.0 - ig.size().x, y - ig.size().y / 2.0),
                        ig,
                        Color32::WHITE,
                    );
                }
            }
        } else if matches!(&self.video, VideoState::Empty) {
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                "No video",
                FontId::proportional(13.0),
                theme::text_dim(),
            );
        }
        ui.allocate_rect(r, Sense::hover());
    }

    /// Every track with an eye to show or hide it in the editor; click a name to select it.
    /// The Tracks panel: which tracks the Editor shows. Hiding a track only takes it out of
    /// view (it still plays and mixes); the eye at the left of each row shows or hides it.
    fn tracks_panel(&mut self, ui: &mut egui::Ui) {
        use craft_ui::contract::{Props as _, Show as _};
        let note = |ui: &mut egui::Ui, t: &str| {
            craft_ui::display::Text::new(t.to_owned())
                .role(craft_ui::style::TypeRole::Caption)
                .shade(craft_ui::display::Shade::Muted)
                .show(ui);
        };
        if self.session.is_none() {
            note(ui, "Open or create a multitrack session.");
            return;
        }
        let ctx = ui.ctx().clone();
        note(ui, "Choose which tracks the Editor shows. Click an eye to hide or show a track; hidden tracks still play.");
        ui.add_space(2.0);
        let mut run: Option<&'static str> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (label, id, tip) in [
                ("Show All", "tracks.show_all", "Show every track"),
                (
                    "Hide All",
                    "tracks.hide_all",
                    "Hide every track (they still play)",
                ),
                (
                    "Only Selected",
                    "tracks.only_selected",
                    "Show just the selected track",
                ),
                (
                    "Hide Empty",
                    "tracks.hide_empty",
                    "Hide tracks without clips",
                ),
            ] {
                if craft_ui::buttons::Button::new(label).tooltip(tip).show(ui).clicked() {
                    run = Some(id);
                }
            }
        });
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let shown = s.tracks.iter().filter(|t| !t.hidden).count();
        note(ui, &format!("{shown} of {} tracks shown", s.tracks.len()));
        ui.separator();
        let mut touched = false;
        egui::ScrollArea::vertical()
            .id_salt("tracks_panel")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for ti in 0..s.tracks.len() {
                    let sel = s.selected_track == ti && !s.master_selected;
                    let (row, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
                    let t = &mut s.tracks[ti];
                    let p = ui.painter();
                    if sel {
                        p.rect_filled(row, 0.0, theme::track_head_sel());
                    } else if resp.hovered() {
                        p.rect_filled(row, 0.0, theme::hover());
                    }
                    // the eye always sits in the same place, whatever its state
                    let eye = egui::Rect::from_min_size(row.min + vec2(4.0, 2.0), vec2(18.0, 18.0));
                    let er = ui.interact(eye, ui.scope_id().with(("track_eye", ti)), Sense::click_and_drag());
                    if er.hovered() {
                        p.rect_filled(eye, 3.0, theme::control());
                    }
                    crate::lucide::draw(
                        p,
                        eye.shrink(1.5),
                        if t.hidden {
                            &crate::lucide::EYE_OFF
                        } else {
                            &crate::lucide::EYE
                        },
                        if t.hidden {
                            theme::text_dim()
                        } else {
                            theme::text()
                        },
                    );
                    let er = er.on_hover_text(if t.hidden {
                        "Hidden: click to show this track in the Editor (press and drag to show or hide several)"
                    } else {
                        "Shown: click to hide this track; it still plays (press and drag to hide or show several)"
                    });
                    if theme::drag_toggle(ui, "track_eye", &er, &mut t.hidden) {
                        touched = true;
                    }
                    let c = crate::theme::saturated(Color32::from_rgb(t.color[0], t.color[1], t.color[2]));
                    let sw = egui::Rect::from_min_size(row.min + vec2(28.0, 4.0), vec2(4.0, 14.0));
                    p.rect_filled(sw, 1.0, if t.hidden { c.gamma_multiply(0.4) } else { c });
                    let name_col = if t.hidden {
                        theme::text_dim()
                    } else if sel {
                        theme::strong()
                    } else {
                        theme::text()
                    };
                    p.with_clip_rect(row).text(
                        pos2(row.left() + 38.0, row.center().y),
                        egui::Align2::LEFT_CENTER,
                        &t.name,
                        egui::FontId::proportional(12.0),
                        name_col,
                    );
                    let n = t.clips.len();
                    let mut info = format!("{n} clip{}", if n == 1 { "" } else { "s" });
                    if t.mute {
                        info.push_str("  M");
                    }
                    if t.solo {
                        info.push_str("  S");
                    }
                    if t.hidden {
                        info = format!("hidden \u{2022} {info}");
                    }
                    p.text(
                        pos2(row.right() - 6.0, row.center().y),
                        egui::Align2::RIGHT_CENTER,
                        info,
                        egui::FontId::proportional(10.5),
                        theme::text_dim(),
                    );
                    if resp.clicked() {
                        s.selected_track = ti;
                        s.master_selected = false;
                    }
                }
            });
        if touched {
            s.touch();
        }
        if let Some(id) = run
            && let Err(e) = self.exec(id, &ctx) {
                self.status = e;
            }
    }

    /// Metadata of the current file: one tab per schema, each with its own fields. RIFF INFO,
    /// Broadcast Wave and iXML are written into WAV files on save; ID3 tags go into MP3/AAC
    /// exports; the rest stays with the file while it is open.
    fn metadata_panel(&mut self, ui: &mut egui::Ui) {
        let id = ui.make_persistent_id("meta_tab");
        let mut tab: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
        {
            use craft_ui::contract::{Bind, Entry, Show as _};
            let schemas: Vec<Entry<usize>> = ["BWF", "ID3", "IXML", "RIFF", "CART", "XMP"]
                .iter()
                .enumerate()
                .map(|(i, n)| Entry::new(i, *n))
                .collect();
            craft_ui::pickers::Select::new("Schema", Bind::bound(&mut tab), &schemas).sizing(craft_ui::contract::Sizing::Content).show(ui);
        }
        ui.data_mut(|d| d.insert_temp(id, tab));
        let fid = ui.make_persistent_id("meta_filter");
        let mut filter: String = ui.data(|d| d.get_temp(fid)).unwrap_or_default();
        {
            use craft_ui::contract::{Bind, Show as _};
            craft_ui::text::TextField::search("Filter fields", Bind::bound(&mut filter)).show(ui);
        }
        ui.data_mut(|d| d.insert_temp(fid, filter.clone()));
        let Some(f) = self.cur_mut() else {
            craft_ui::display::Text::new("Open a file in the Waveform Editor to see and edit its metadata.")
                .shade(craft_ui::display::Shade::Muted)
                .show(ui);
            return;
        };
        let info = [
            ("Name", f.name.clone()),
            (
                "Path",
                f.path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(not saved)".into()),
            ),
            ("Sample Rate", format!("{} Hz", f.data.rate)),
            ("Channels", format!("{}", f.data.channels())),
            (
                "Bit Depth",
                if f.float {
                    "32 (float)".to_string()
                } else {
                    format!("{}", f.bits)
                },
            ),
            ("Duration", crate::audio::fmt_time(f.data.duration())),
        ];
        // (section, [(label, key in the metadata map)])
        let sections: Vec<(&str, Vec<(&str, String)>)> = match tab {
            0 => vec![(
                "Broadcast Audio Extension (bext)",
                vec![
                    ("Description", "bext.Description".into()),
                    ("Originator", "bext.Originator".into()),
                    ("Originator Reference", "bext.OriginatorReference".into()),
                    ("Coding History", "bext.CodingHistory".into()),
                ],
            )],
            1 => vec![(
                "ID3",
                vec![
                    ("Title", "Title".into()),
                    ("Artist", "Artist".into()),
                    ("Album", "Album".into()),
                    ("Year", "Date".into()),
                    ("Track", "Track".into()),
                    ("Genre", "Genre".into()),
                    ("Comment", "Comment".into()),
                ],
            )],
            2 => vec![(
                "iXML",
                vec![
                    ("Project", "ixml.Project".into()),
                    ("Scene", "ixml.Scene".into()),
                    ("Take", "ixml.Take".into()),
                    ("Tape", "ixml.Tape".into()),
                    ("Note", "ixml.Note".into()),
                ],
            )],
            3 => vec![(
                "RIFF Info",
                vec![
                    ("Title (INAM)", "Title".into()),
                    ("Artist (IART)", "Artist".into()),
                    ("Product (IPRD)", "Album".into()),
                    ("Genre (IGNR)", "Genre".into()),
                    ("Comment (ICMT)", "Comment".into()),
                    ("Copyright (ICOP)", "Copyright".into()),
                    ("Creation Date (ICRD)", "Date".into()),
                    ("Engineer (IENG)", "Engineer".into()),
                ],
            )],
            4 => vec![(
                "AES CART",
                vec![
                    ("Title", "cart.Title".into()),
                    ("Artist", "cart.Artist".into()),
                    ("Cut ID", "cart.CutID".into()),
                    ("Client ID", "cart.ClientID".into()),
                    ("Category", "cart.Category".into()),
                    ("Classification", "cart.Classification".into()),
                    ("Out Cue", "cart.OutCue".into()),
                    ("Start Date", "cart.StartDate".into()),
                    ("End Date", "cart.EndDate".into()),
                ],
            )],
            _ => vec![
                (
                    "Dublin Core",
                    vec![
                        ("Title", "Title".into()),
                        ("Creator", "Artist".into()),
                        ("Description", "xmp.Description".into()),
                        ("Rights", "Copyright".into()),
                        ("Subject", "xmp.Subject".into()),
                    ],
                ),
                (
                    "Basic",
                    vec![
                        ("Label", "xmp.Label".into()),
                        ("Rating", "xmp.Rating".into()),
                        ("Creator Tool", "xmp.CreatorTool".into()),
                    ],
                ),
                (
                    "Rights Management",
                    vec![
                        ("Copyright Status", "xmp.CopyrightStatus".into()),
                        ("Usage Terms", "xmp.UsageTerms".into()),
                        ("Web Statement", "xmp.WebStatement".into()),
                    ],
                ),
                (
                    "Dynamic Media",
                    vec![
                        ("Album", "Album".into()),
                        ("Artist", "Artist".into()),
                        ("Genre", "Genre".into()),
                        ("Engineer", "Engineer".into()),
                        ("Log Comment", "Comment".into()),
                    ],
                ),
            ],
        };
        let flt = filter.to_lowercase();
        let mut changed = false;
        use craft_ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
        let inspector = craft_ui::contract::LabelScheme::Inspector;
        egui::ScrollArea::vertical()
            .id_salt("meta")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                craft_ui::sections::Section::new("File Properties").show(ui, |ui, _| {
                    craft_ui::form::FieldGroup::new("File Properties").labels(inspector).show(ui, |ui, _| {
                        for (k, v) in &info {
                            if flt.is_empty() || k.to_lowercase().contains(&flt) {
                                craft_ui::form::Field::new(*k).value(v.clone()).show(ui, |ui, _| {
                                    craft_ui::display::Text::new(v.clone()).show(ui);
                                });
                            }
                        }
                    });
                });
                if tab == 0 {
                    let before = f.bwf;
                    let _ = craft_ui::choice::Checkbox::new(Bind::bound(&mut f.bwf))
                        .label("Write the Broadcast Wave (bext) chunk when saving as WAV")
                        .show(ui);
                    changed |= before != f.bwf;
                }
                for (title, fields) in &sections {
                    craft_ui::sections::Section::new(*title).show(ui, |ui, _| {
                        craft_ui::form::FieldGroup::new(*title).labels(inspector).show(ui, |ui, _| {
                            for (label, key) in fields {
                                if !flt.is_empty() && !label.to_lowercase().contains(&flt) {
                                    continue;
                                }
                                let old = f.meta.get(key).cloned().unwrap_or_default();
                                let mut v = old.clone();
                                craft_ui::form::Field::new(*label).show(ui, |ui, _| {
                                    craft_ui::text::TextField::new(*label, Bind::bound(&mut v)).show(ui);
                                });
                                if v != old {
                                    if v.is_empty() {
                                        f.meta.remove(key);
                                    } else {
                                        f.meta.insert(key.clone(), v);
                                    }
                                    changed = true;
                                }
                            }
                        });
                    });
                }
                let where_ = match tab {
                    0 | 2 | 3 => "Written into the file when you save it as WAV.",
                    1 => "Written into MP3 and AAC (M4A) exports.",
                    _ => "Kept with the file while it is open.",
                };
                craft_ui::display::Text::new(where_)
                    .role(craft_ui::style::TypeRole::Caption)
                    .shade(craft_ui::display::Shade::Muted)
                    .show(ui);
            });
        if changed {
            // saving writes the new metadata: the file counts as changed
            f.saved_pos = None;
        }
    }

    /// Goniometer of the output: left/right as a dot cloud (mono up, out of phase down).
    fn phase_analysis_panel(&mut self, ui: &mut egui::Ui) {
        let scope: Vec<[f32; 2]> = self.engine.lock().scope.iter().copied().collect();
        let r = ui.available_rect_before_wrap();
        let side = r.width().min(r.height() - 4.0).max(40.0);
        let sq = Rect::from_center_size(r.center(), vec2(side, side));
        let p = ui.painter_at(r);
        p.rect_filled(sq, 0.0, Color32::BLACK);
        for k in 1..=10 {
            p.circle_stroke(
                sq.center(),
                side * 0.5 * k as f32 / 10.0,
                Stroke::new(1.0, Color32::from_rgb(20, 90, 30)),
            );
        }
        p.line_segment(
            [
                pos2(sq.center().x, sq.top()),
                pos2(sq.center().x, sq.bottom()),
            ],
            Stroke::new(1.0, Color32::from_rgb(160, 30, 30)),
        );
        p.line_segment(
            [
                pos2(sq.left(), sq.center().y),
                pos2(sq.right(), sq.center().y),
            ],
            Stroke::new(1.0, Color32::from_rgb(160, 30, 30)),
        );
        p.text(
            pos2(sq.center().x, sq.top() + 3.0),
            egui::Align2::CENTER_TOP,
            "Mono",
            FontId::proportional(10.0),
            Color32::from_rgb(200, 40, 40),
        );
        p.text(
            pos2(sq.left() + 3.0, sq.center().y),
            egui::Align2::LEFT_BOTTOM,
            "Left",
            FontId::proportional(10.0),
            Color32::from_rgb(200, 40, 40),
        );
        p.text(
            pos2(sq.right() - 3.0, sq.center().y),
            egui::Align2::RIGHT_BOTTOM,
            "Right",
            FontId::proportional(10.0),
            Color32::from_rgb(200, 40, 40),
        );
        p.text(
            pos2(sq.center().x, sq.bottom() - 3.0),
            egui::Align2::CENTER_BOTTOM,
            "Inverse",
            FontId::proportional(10.0),
            Color32::from_rgb(200, 40, 40),
        );
        for [l, rr] in scope.iter().step_by(2) {
            // mid up, side across
            let m = (l + rr) * 0.5;
            let sd = (rr - l) * 0.5;
            let q = pos2(
                sq.center().x + sd.clamp(-1.0, 1.0) * side * 0.5,
                sq.center().y - m.clamp(-1.0, 1.0) * side * 0.5,
            );
            p.rect_filled(
                Rect::from_center_size(q, vec2(1.5, 1.5)),
                0.0,
                Color32::from_rgb(230, 220, 120),
            );
        }
        ui.allocate_rect(r, Sense::hover());
        if self.is_playing() {
            ui.ctx().request_repaint();
        }
    }

    /// Phase correlation of the output: -1 (out of phase) .. +1 (mono).
    fn phase_meter_panel(&mut self, ui: &mut egui::Ui) {
        let scope: Vec<[f32; 2]> = self.engine.lock().scope.iter().copied().collect();
        let (mut lr, mut ll, mut rr) = (0.0f64, 0.0f64, 0.0f64);
        for [l, r] in &scope {
            lr += (*l as f64) * (*r as f64);
            ll += (*l as f64) * (*l as f64);
            rr += (*r as f64) * (*r as f64);
        }
        let corr = if ll * rr > 1e-12 {
            (lr / (ll * rr).sqrt()) as f32
        } else {
            0.0
        };
        let r = ui.available_rect_before_wrap();
        let bar = Rect::from_min_max(
            pos2(r.left() + 6.0, r.top() + 6.0),
            pos2(r.right() - 6.0, (r.bottom() - 18.0).max(r.top() + 12.0)),
        );
        let p = ui.painter_at(r);
        let n = 40;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let c = if t < 0.5 {
                Color32::from_rgb(200, (60.0 + t * 2.0 * 150.0) as u8, 30)
            } else {
                Color32::from_rgb((200.0 - (t - 0.5) * 2.0 * 160.0) as u8, 200, 40)
            };
            let x0 = bar.left() + t * bar.width();
            p.rect_filled(
                Rect::from_min_max(
                    pos2(x0, bar.top()),
                    pos2(x0 + bar.width() / n as f32, bar.bottom()),
                ),
                0.0,
                c,
            );
        }
        let x = bar.left() + (corr.clamp(-1.0, 1.0) + 1.0) * 0.5 * bar.width();
        p.line_segment(
            [pos2(x, bar.top() - 2.0), pos2(x, bar.bottom() + 2.0)],
            Stroke::new(2.0, Color32::WHITE),
        );
        for k in -5..=5 {
            let v = k as f32 / 5.0;
            let xx = bar.left() + (v + 1.0) * 0.5 * bar.width();
            p.text(
                pos2(xx, bar.bottom() + 2.0),
                egui::Align2::CENTER_TOP,
                format!("{v:.1}"),
                FontId::proportional(9.0),
                theme::text_dim(),
            );
        }
        ui.allocate_rect(r, Sense::hover());
        if self.is_playing() {
            ui.ctx().request_repaint();
        }
    }

    /// Match Loudness: measure the open files and bring them to one target.
    fn match_loudness_panel(&mut self, ui: &mut egui::Ui) {
        let tid = ui.make_persistent_id("ml_target");
        let mut target: f32 = ui.data(|d| d.get_temp(tid)).unwrap_or(-23.0);
        let mut run = false;
        use craft_ui::contract::{Bind, Props as _, Show as _};
        let muted = |ui: &mut egui::Ui, t: &str| {
            crate::panels::cell_text(t.to_owned()).shade(craft_ui::display::Shade::Muted).show(ui);
        };
        ui.horizontal(|ui| {
            muted(ui, "Target loudness");
            // a scrub holds though the target is kept as f32 (see `cw::held`)
            let key = egui::Id::unique(("ac_match_target", ui.next_auto_id()));
            let (n, ()) = crate::cw::held_opt(ui, key, target as f64, |ui, n| {
                let r = craft_ui::text::NumberField::new("Target loudness", Bind::bound(n))
                    .range(-40.0..=-6.0)
                    .step(0.1)
                    .unit("LUFS")
                    .sizing(craft_ui::contract::Sizing::Content)
                    .show(ui);
                crate::cw::leave_on_enter(ui, &r.response);
            });
            if let Some(v) = n {
                target = crate::audio::fit(v, -40.0, -6.0) as f32;
            }
            let can = !self.files.is_empty();
            run = craft_ui::buttons::Button::new("Run")
                .variant(craft_theme::variant::Variant::PRIMARY)
                .enabled(can)
                .tooltip("Bring every file to the target loudness")
                .show(ui)
                .clicked()
                && can;
        });
        ui.data_mut(|d| d.insert_temp(tid, target));
        ui.separator();
        if self.files.is_empty() {
            ui.centered_and_justified(|ui| muted(ui, "Open audio files to measure them here"));
            return;
        }
        let rows: Vec<(u64, String, f32, f32, f32)> = self
            .files
            .iter()
            .map(|f| {
                // once per version of the file's audio: every sample was read on every frame,
                // which made long files' repaints take hundreds of ms (ISSUES.md #448)
                // keyed by the audio's version, which every edit raises (an address could be
                // taken again by a new version after old steps went; ISSUES #620)
                let key = f.version as usize;
                let (lufs, rms, peak) = match self.extra.loudness_cache.get(&f.id) {
                    Some((k, m)) if *k == key => *m,
                    _ => {
                        let m = measure(&f.data);
                        self.extra.loudness_cache.insert(f.id, (key, m));
                        m
                    }
                };
                (f.id, f.name.clone(), lufs, rms, peak)
            })
            .collect();
        egui::ScrollArea::vertical()
            .id_salt("ml_rows")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("ml_grid")
                    .striped(true)
                    .num_columns(5)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        for h in ["Name", "ITU Loudness", "Total RMS", "Peak", "Status"] {
                            muted(ui, h);
                        }
                        ui.end_row();
                        for (_, n, l, r, pk) in &rows {
                            crate::panels::cell_text(n.clone()).show(ui);
                            crate::panels::cell_text(format!("{l:.1} LUFS")).tone(craft_theme::variant::Tone::Accent).show(ui);
                            crate::panels::cell_text(format!("{r:.1} dB")).show(ui);
                            crate::panels::cell_text(format!("{pk:.1} dB")).show(ui);
                            let ok = (l - target).abs() < 0.5;
                            crate::panels::cell_text(if ok { "Matched" } else { "" }).tone(craft_theme::variant::Tone::Good).show(ui);
                            ui.end_row();
                        }
                    });
            });
        if run {
            for (id, ..) in rows {
                if let Some(f) = self.file_mut(id) {
                    let mut d = (*f.data).clone();
                    let n = d.frames();
                    crate::dsp::match_loudness(&mut d, 0, n, target);
                    f.push("Match Loudness", d);
                }
            }
            self.status = format!("Matched {} files to {target:.1} LUFS", self.files.len());
        }
    }

    /// Diagnostics: scan the file for clicks, clipping or silence and repair what is found.
    /// The file and audio Diagnostics results belong to now.
    fn diag_now(&self) -> Option<(u64, usize)> {
        self.cur().map(|f| (f.id, std::sync::Arc::as_ptr(&f.data) as usize))
    }

    /// Scan the current file for the Diagnostics problem chosen; how many were found (None
    /// without a file). The `diagnostics.scan` command and the panel's Scan.
    pub fn diag_scan(&mut self) -> Option<usize> {
        let found = self.cur().map(|f| diagnose(&f.data, self.extra.diag_kind))?;
        let n = found.len();
        self.extra.diag_found = found;
        self.extra.diag_for = self.diag_now();
        Some(n)
    }

    /// Repair, delete or mark what the last scan found (`diagnostics.repair_all` and the panel's
    /// button); false when it found nothing in the file on screen as it is now.
    pub fn diag_repair_all(&mut self) -> bool {
        let found = std::mem::take(&mut self.extra.diag_found);
        let fresh = self.extra.diag_for.is_some() && self.extra.diag_for == self.diag_now();
        self.extra.diag_for = None;
        if found.is_empty() || !fresh {
            return false;
        }
        let kind = self.extra.diag_kind;
        let rate = self.cur().map(|f| f.data.rate).unwrap_or(48000).max(1) as f64;
        match kind {
            3 => {
                if let Some(f) = self.cur_mut() {
                    // marker changes made before are their own step first; Mark Audio's markers
                    // then get a step Undo takes away (ISSUES #355)
                    f.marker_catch_up(false);
                    for (i, (a, b, _)) in found.iter().enumerate() {
                        f.markers.push(crate::session::Marker {
                            name: format!("Audio {:02}", i + 1),
                            time: *a as f64 / rate,
                            duration: (*b - *a) as f64 / rate,
                        });
                    }
                    // in time order, so next and previous marker go the right way
                    f.markers.sort_by(|a, b| a.time.total_cmp(&b.time));
                    f.push_marker_step("Mark Audio");
                }
            }
            2 => {
                if let Some(f) = self.cur_mut() {
                    let cuts: Vec<(usize, usize)> = found.iter().map(|(a, b, _)| (*a, *b)).collect();
                    let d = f.data.without_ranges(&cuts);
                    f.push("Delete Silence", d);
                }
            }
            _ => {
                if let Some(f) = self.cur_mut() {
                    let mut d = (*f.data).clone();
                    for (a, b, _) in &found {
                        let pad = 8;
                        crate::procs::auto_heal(&mut d, a.saturating_sub(pad), b + pad);
                    }
                    f.push(if kind == 0 { "DeClicker" } else { "DeClipper" }, d);
                }
            }
        }
        true
    }

    fn diagnostics_panel(&mut self, ui: &mut egui::Ui) {
        let mut kind = self.extra.diag_kind;
        let mut found = std::mem::take(&mut self.extra.diag_found);
        // the results belong to the file and audio they were found in: another file, or an
        // edit since, lets them go (Delete All cut file A's ranges out of file B; REVIEW 136)
        let now = self.diag_now();
        if self.extra.diag_for != now {
            found.clear();
        }
        let names = ["DeClicker", "DeClipper", "Delete Silence", "Mark Audio"];
        let mut scan = false;
        let mut repair_all = false;
        use craft_ui::contract::{Bind, Entry, Props as _, Show as _};
        let muted = |ui: &mut egui::Ui, t: &str| {
            crate::panels::cell_text(t.to_owned()).shade(craft_ui::display::Shade::Muted).show(ui);
        };
        ui.horizontal(|ui| {
            muted(ui, "Effect:");
            let entries: Vec<Entry<usize>> = names.iter().enumerate().map(|(i, n)| Entry::new(i, *n)).collect();
            let before = kind;
            craft_ui::pickers::Select::new("Effect", Bind::bound(&mut kind), &entries).sizing(craft_ui::contract::Sizing::Content).show(ui);
            if kind != before {
                found.clear();
            }
        });
        let has = self.cur().is_some();
        ui.horizontal(|ui| {
            scan = craft_ui::buttons::Button::new("Scan").enabled(has).show(ui).clicked() && has;
            let any = !found.is_empty();
            let label = if kind == 3 {
                "Mark All"
            } else if kind == 2 {
                "Delete All"
            } else {
                "Repair All"
            };
            repair_all = craft_ui::buttons::Button::new(label)
                .variant(craft_theme::variant::Variant::PRIMARY)
                .enabled(any)
                .show(ui)
                .clicked()
                && any;
            if craft_ui::buttons::Button::new("Clear").enabled(any).show(ui).clicked() && any {
                found.clear();
            }
        });
        // the panel's buttons run the same as the commands (REVIEW item 157)
        self.extra.diag_kind = kind;
        if scan {
            self.diag_scan();
            found = std::mem::take(&mut self.extra.diag_found);
        }
        ui.separator();
        let rate = self.cur().map(|f| f.data.rate).unwrap_or(48000).max(1) as f64;
        egui::ScrollArea::vertical()
            .id_salt("diag_rows")
            .max_height((ui.available_height() - 24.0).max(40.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("diag_grid")
                    .striped(true)
                    .num_columns(3)
                    .show(ui, |ui| {
                        for h in ["Start", "Duration", "Channel"] {
                            muted(ui, h);
                        }
                        ui.end_row();
                        for (a, b, c) in found.iter().take(500) {
                            if craft_ui::buttons::Link::new(crate::audio::fmt_time(*a as f64 / rate))
                                .tooltip("Select this problem in the editor")
                                .show(ui)
                                .clicked()
                                && let Some(f) = self.cur_mut() {
                                    f.selection = Some((*a as f64 / rate, *b as f64 / rate));
                                    f.cursor = *a as f64 / rate;
                                }
                            crate::panels::cell_text(format!("{:.3} s", (b - a) as f64 / rate)).show(ui);
                            crate::panels::cell_text(if *c == usize::MAX {
                                "All".to_string()
                            } else {
                                format!("{}", c + 1)
                            })
                            .show(ui);
                            ui.end_row();
                        }
                    });
            });
        muted(ui, &format!("{} problems detected.", found.len()));
        self.extra.diag_found = found;
        self.extra.diag_for = if self.extra.diag_found.is_empty() { None } else { now };
        if repair_all {
            self.diag_repair_all();
        }
    }

    fn transport_panel(&mut self, ui: &mut egui::Ui) {
        let (playing, rec, looping) = {
            let s = self.engine.lock();
            (s.playing, s.recording, s.looping)
        };
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            let sz = vec2(30.0, 26.0);
            if theme::icon_button_sized(ui, Icon::Stop, false, "Stop", sz).clicked() {
                self.stop();
            }
            if theme::icon_button_sized(ui, Icon::Play, playing, "Play (Space)", sz).clicked() {
                self.toggle_play();
            }
            if theme::icon_button_sized(ui, Icon::Pause, false, "Pause", sz).clicked() {
                self.pause();
            }
            if theme::icon_button_sized(ui, Icon::ToStart, false, "Move Playhead to Start", sz)
                .clicked()
            {
                self.set_cursor(0.0);
            }
            if theme::icon_button_sized(ui, Icon::ToEnd, false, "Move Playhead to End", sz)
                .clicked()
            {
                let ctx = ui.ctx().clone();
                self.run("end", &ctx);
            }
            let lit = rec || self.record_lit(ui.ctx());
            if theme::icon_button_sized(
                ui,
                Icon::Record,
                lit,
                "Record: get ready, then Play starts recording",
                sz,
            )
            .clicked()
            {
                self.toggle_record();
            }
            if theme::icon_button_sized(ui, Icon::Loop, looping, "Loop Playback", sz).clicked() {
                let mut s = self.engine.lock();
                s.looping = !s.looping;
            }
        });
    }

    fn time_panel(&mut self, ui: &mut egui::Ui) {
        let r = ui.available_rect_before_wrap();
        let txt = self.fmt(self.cursor());
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            txt,
            FontId::proportional((r.height() * 0.55).clamp(14.0, 64.0)),
            crate::theme::gray(150),
        );
        ui.allocate_rect(r, Sense::hover());
        if self.is_playing() {
            ui.ctx().request_repaint();
        }
    }

    fn zoom_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(6.0);
            for (ic, tip, cmd) in [
                (Icon::ZoomIn, "Zoom In", "zoomin"),
                (Icon::ZoomOut, "Zoom Out", "zoomout"),
                (Icon::ZoomFull, "Zoom Out Full", "zoomfull"),
                (Icon::ZoomSelIn, "Zoom to Selection", "zoomsel"),
                (Icon::ZoomInAmp, "Zoom In Amplitude", "ampin"),
                (Icon::ZoomOutAmp, "Zoom Out Amplitude", "ampout"),
            ] {
                if theme::icon_button_sized(ui, ic, false, tip, vec2(30.0, 26.0)).clicked() {
                    match cmd {
                        "zoomsel" => self.zoom_selection(),
                        "ampin" => {
                            self.drag_state.amp_zoom = (self.drag_state.amp_zoom * 1.5).min(64.0)
                        }
                        "ampout" => {
                            self.drag_state.amp_zoom = (self.drag_state.amp_zoom / 1.5).max(0.25)
                        }
                        c => {
                            let ctx = ui.ctx().clone();
                            self.run(c, &ctx);
                        }
                    }
                }
            }
        });
    }

    /// The workspace tabs at the right of the toolbar, with the workspace menu and the overflow.
    /// The workspace tabs in `shown` (the current one with its ≡ menu), then » listing every
    /// workspace not shown.
    pub fn workspace_bar(&mut self, ui: &mut egui::Ui, shown: &[String]) {
        use craft_ui::contract::{Props as _, Show as _};
        let names = self.ws.names();
        let current = self.ws.current.clone();
        let mut pick: Option<String> = None;
        let mut action: Option<&'static str> = None;
        for n in shown {
            let on = *n == current;
            // the current workspace in the accent outline, the others plain
            let variant = if on {
                craft_theme::variant::Variant::look(craft_theme::variant::Emphasis::Outline, craft_theme::variant::Tone::Accent)
            } else {
                craft_theme::variant::Variant::GHOST
            };
            let resp = craft_ui::buttons::Button::new(n.clone())
                .variant(variant)
                .selected(on)
                .size(craft_theme::ControlSize::Sm)
                .show(ui)
                .response;
            if resp.clicked() && !on {
                pick = Some(n.clone());
            }
            if on {
                let _ = { let __r = craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("menu"))
                        .label("Workspace menu")
                        .tooltip("Reset, save or edit workspaces")
                        .size(craft_theme::ControlSize::Sm)
                        .show(ui)
                        .response; let __open = crate::cmenu::dropdown(ui, "Workspace", &__r, |ui| {
                    if crate::cmenu::item(ui, true, "Reset to Saved Layout", "", "").clicked() {
                        action = Some("reset");
                        ui.close();
                    }
                    if crate::cmenu::item(ui, true, "Save Changes to this Workspace", "", "").clicked() {
                        action = Some("save");
                        ui.close();
                    }
                    if crate::cmenu::item(ui, true, "Save as New Workspace...", "", "").clicked() {
                        action = Some("new");
                        ui.close();
                    }
                    crate::cmenu::sep(ui);
                    if crate::cmenu::item(ui, true, "Edit Workspaces...", "", "").clicked() {
                        action = Some("edit");
                        ui.close();
                    }
                }); (__r, if __open { Some(()) } else { None }) };
            }
            ui.add_space(4.0);
        }
        let _ = { let __r = craft_ui::buttons::IconButton::new(craft_behavior::IconId::new("chevrons_right"))
            .label("More workspaces")
            .tooltip("More workspaces")
            .size(craft_theme::ControlSize::Sm)
            .show(ui)
            .response; let __open = crate::cmenu::dropdown(ui, "Workspace", &__r, |ui| {
            for n in names.iter().filter(|n| !shown.contains(n)) {
                if crate::cmenu::radio(ui, true, *n == current, n, "").clicked() {
                    pick = Some(n.clone());
                    ui.close();
                }
            }
            crate::cmenu::sep(ui);
            if crate::cmenu::item(ui, true, "Edit Workspaces...", "", "").clicked() {
                action = Some("edit");
                ui.close();
            }
        }); (__r, if __open { Some(()) } else { None }) };
        if let Some(n) = pick {
            self.set_workspace(&n);
        }
        match action {
            Some("reset") => self.ws.reset(),
            Some("save") => {
                self.ws.save_current();
                self.status = format!("Saved the \"{}\" workspace", self.ws.current);
            }
            Some("new") => {
                self.dialog = Some(crate::app::Dialog::NewWorkspace {
                    name: format!("{} copy", self.ws.current),
                })
            }
            Some("edit") => self.dialog = Some(crate::app::Dialog::EditWorkspaces),
            _ => {}
        }
    }

    /// What the right end of the toolbar shows in `avail` points: the workspace tabs and the
    /// Search Help box (or just its magnifier). A narrow window gives things up in this order so
    /// nothing ever runs over the tools: the other workspace tabs
    /// (they stay in the » menu), the search box's width, the search box itself (a magnifier
    /// remains), and finally the current workspace's tab.
    pub fn toolbar_right_plan(
        avail: f32,
        tab_w: &dyn Fn(&str, bool) -> f32,
        more_w: f32,
        names: &[String],
        current: &str,
    ) -> ToolbarPlan {
        let mut shown: Vec<String> = names.iter().take(3).cloned().collect();
        if !shown.iter().any(|n| n == current) {
            shown.push(current.to_string());
        }
        let mut plan = ToolbarPlan {
            shown,
            search_w: 200.0,
            search_icon: false,
            fits: true,
        };
        let total = |p: &ToolbarPlan| {
            6.0 + if p.search_icon { 26.0 } else { p.search_w }
                + 6.0
                + p.shown.iter().map(|n| tab_w(n, n == current)).sum::<f32>()
                + more_w
        };
        for _ in 0..32 {
            let t = total(&plan);
            if t <= avail {
                break;
            }
            if let Some(i) = plan.shown.iter().rposition(|n| n != current) {
                plan.shown.remove(i);
            } else if !plan.search_icon && plan.search_w > 110.0 {
                plan.search_w = (plan.search_w - (t - avail)).max(110.0);
            } else if !plan.search_icon {
                plan.search_icon = true;
            } else if !plan.shown.is_empty() {
                plan.shown.clear();
            } else {
                break;
            }
        }
        plan
    }

    /// Right end of the toolbar (laid out right to left): Search Help and the workspace tabs,
    /// fitted into the space the tools leave (see [`App::toolbar_right_plan`]).
    pub fn workspace_bar_rtl(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_width();
        let font = egui::TextStyle::Button.resolve(ui.style());
        let pad = 2.0 * ui.spacing().button_padding.x;
        let isx = ui.spacing().item_spacing.x;
        let painter = ui.painter().clone();
        let text_w =
            |s: &str| painter.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x;
        let menu_w = text_w("\u{2261}") + pad + isx;
        let tab_w = |n: &str, on: bool| {
            text_w(n) + pad + 14.0 + isx + if on { menu_w } else { 0.0 }
        };
        let more_w = text_w("\u{00bb}") + pad + isx;
        let names = self.ws.names();
        let current = self.ws.current.clone();
        let plan = Self::toolbar_right_plan(avail, &tab_w, more_w, &names, &current);
        self.extra.toolbar_plan = Some(plan.clone());
        let tabs_w_full =
            plan.shown.iter().map(|n| tab_w(n, *n == current)).sum::<f32>() + more_w;
        ui.add_space(6.0);
        if plan.search_icon {
            // too narrow for the box: the magnifier opens Help, where searching goes on
            if crate::theme::icon_button(ui, crate::theme::Icon::ZoomIn, false, "Search Help")
                .clicked()
            {
                self.help_topic_open(None);
            }
        } else {
            self.search_help_box(ui, plan.search_w);
        }
        ui.add_space(6.0);
        // the tabs sit right against the search box, like the original: their area is as wide
        // as they were drawn last frame (the estimate above only decides what fits)
        let wid = ui.make_persistent_id(("ws_tabs_width", plan.shown.clone()));
        let measured: Option<f32> = ui.data(|d| d.get_temp(wid));
        let tabs_w = measured
            .unwrap_or(tabs_w_full)
            .min(tabs_w_full)
            .min(ui.available_width().max(0.0));
        let used = ui.allocate_ui_with_layout(
            vec2(tabs_w, ui.available_height()),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                self.workspace_bar(ui, &plan.shown);
                ui.min_rect().width()
            },
        );
        let real = used.inner.ceil();
        if measured.is_none_or(|m| (m - real).abs() > 0.5) && real > 0.0 {
            ui.data_mut(|d| d.insert_temp(wid, real));
            ui.ctx().request_repaint();
        }
        // did everything stay inside the room the tools left? (tests)
        let (used, room) = (ui.min_rect(), ui.max_rect());
        if let Some(p) = self.extra.toolbar_plan.as_mut() {
            p.fits = used.left() >= room.left() - 0.5;
        }
    }

    /// The Search Help box, `w` points wide, with its results under it while typing.
    fn search_help_box(&mut self, ui: &mut egui::Ui, w: f32) {
        use craft_ui::contract::{Bind, Props as _, Show as _};
        let mut q = std::mem::take(&mut self.extra.help_query);
        // a craft search field: its magnifier, a clear part while there is text, and Escape clears
        let out = ui
            .allocate_ui(vec2(w, ui.available_height()), |ui| {
                craft_ui::text::TextField::search("Search Help", Bind::bound(&mut q))
                    .placeholder("Search Help")
                    .submits()
                    .size(craft_theme::ControlSize::Sm)
                    .show(ui)
            })
            .inner;
        let r = out.response;
        // the field's text part holds the focus inside the field's rect
        let focused = r.has_focus()
            || ui.ctx().memory(|m| m.focused()).is_some_and(|id| {
                ui.ctx().read_response(id).is_some_and(|f| r.rect.contains(f.rect.center()))
            });
        let enter = out.submitted;
        self.extra.help_query = q;
        // results drop down under the box as you type; Enter opens the first one's help
        if enter {
            let first = App::help_matches(&self.extra.help_query)
                .first()
                .map(|c| c.id);
            self.help_topic_open(first);
        } else {
            let ctx = ui.ctx().clone();
            self.help_results_popup(&ctx, r.rect, focused);
        }
    }

    /// Window menu: workspaces and every panel (ticked when it is in the workspace).
    pub fn window_menu(&mut self, ui: &mut egui::Ui) {
        crate::cmenu::submenu(ui, "Workspace", |ui| {
            for n in self.ws.names() {
                if crate::cmenu::radio(ui, true, self.ws.current == n, &n, "").clicked() {
                    self.set_workspace(&n);
                    ui.close();
                }
            }
            crate::cmenu::sep(ui);
            if crate::cmenu::item(ui, true, "Reset to Saved Layout", "", "").clicked() {
                self.ws.reset();
                ui.close();
            }
            if crate::cmenu::item(ui, true, "Save Changes to this Workspace", "", "").clicked() {
                self.ws.save_current();
                ui.close();
            }
            if crate::cmenu::item(ui, true, "Save as New Workspace...", "", "").clicked() {
                self.dialog = Some(crate::app::Dialog::NewWorkspace {
                    name: format!("{} copy", self.ws.current),
                });
                ui.close();
            }
            if crate::cmenu::item(ui, true, "Edit Workspaces...", "", "").clicked() {
                self.dialog = Some(crate::app::Dialog::EditWorkspaces);
                ui.close();
            }
        });
        if crate::cmenu::item(ui, true, "New Window", "", "")
            .on_hover_text("A new window to put panels in")
            .clicked()
        {
            let _ = self.exec("window.new_window", ui.ctx());
            ui.close();
        }
        if crate::cmenu::item(ui, !self.ws.layout.windows.is_empty(), "Dock All Windows", "", "")
            .clicked()
        {
            let _ = self.exec("window.dock_all", ui.ctx());
            ui.close();
        }
        crate::cmenu::sep(ui);
        let mut sorted = PanelId::ALL.to_vec();
        sorted.sort_by_key(|p| p.title());
        for p in sorted {
            let on = self.ws.layout.contains(p);
            if crate::cmenu::check(ui, true, on, p.title(), "").clicked() {
                self.ws.layout.toggle(p);
                self.ws.keep_panel(p);
                ui.close();
            }
        }
        crate::cmenu::sep(ui);
        if crate::cmenu::item(ui, true, "Editor: Mixer", "", "").clicked() {
            self.open_mixer();
            ui.close();
        }
        theme::check_toggle(
            ui,
            &mut self.panels.stats,
            "Amplitude Statistics (floating)",
            "",
        );
        theme::check_toggle(
            ui,
            &mut self.panels.freq,
            "Frequency Analysis (floating)",
            "",
        );
        crate::cmenu::sep(ui);
        let key = crate::commands::find("window.console").map(|c| c.shortcut).unwrap_or("");
        theme::check_toggle(ui, &mut self.panels.console, "Console", key);
    }
}

impl App {
    /// What still has unsaved changes, as close-prompt items.
    pub(crate) fn unsaved_items(&self) -> Vec<CloseItem> {
        let mut v: Vec<CloseItem> = self
            .files
            .iter()
            .filter(|f| f.dirty() && f.data.frames() > 0)
            .map(|f| CloseItem::File(f.id))
            .collect();
        if let Some(s) = &self.session
            && s.worth_asking() {
                v.push(CloseItem::Session);
            }
        // the other open sessions with changes are asked about too
        v.extend(self.extra.parked.iter().filter(|p| p.session.worth_asking()).map(|p| CloseItem::Parked(p.session.uid)));
        v
    }

    pub(crate) fn item_unsaved(&self, it: CloseItem) -> bool {
        match it {
            CloseItem::File(id) => self
                .file(id)
                .map(|f| f.dirty() && f.data.frames() > 0)
                .unwrap_or(false),
            CloseItem::Session => self
                .session
                .as_ref()
                .map(|s| s.worth_asking())
                .unwrap_or(false),
            CloseItem::Parked(uid) => self.parked_unsaved(uid),
        }
    }

    /// File > Close: a file with unsaved changes is asked about first; otherwise it closes.
    pub fn request_close_file(&mut self, id: u64) {
        if self.item_unsaved(CloseItem::File(id)) && self.screenshot.is_none() {
            // a question already up keeps its place: this file is asked about after it
            match self.close_queue.as_mut() {
                Some((q, _)) => {
                    if !q.contains(&CloseItem::File(id)) {
                        q.push(CloseItem::File(id));
                    }
                    // a close command is asking (Close Unused, Close Session): this file closes
                    // too once answered, whatever that command itself closes
                    if self.close_after.is_some() && !self.extra.close_also.contains(&id) {
                        self.extra.close_also.push(id);
                    }
                }
                None => self.close_queue = Some((vec![CloseItem::File(id)], false)),
            }
        } else {
            self.close_file(id);
        }
    }

    /// Closing the window (or a file) with unsaved changes asks about each one in turn, like the
    /// original: Yes saves it (Alt+click saves a copy under a new name), No drops the changes,
    /// the To All answers do the same for every one left, and Cancel stops. Enter is Yes, Esc is
    /// Cancel.
    pub fn close_guard(&mut self, ctx: &egui::Context) {
        if self.closing || (self.screenshot.is_some() && self.close_queue.is_none()) {
            return;
        }
        if self.screenshot.is_none() && ctx.input(|i| i.viewport().close_requested()) {
            let items = self.unsaved_items();
            if !items.is_empty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                match self.close_queue.as_mut() {
                    // a question already up (a file, a session to open): quitting joins it,
                    // and nothing opens afterwards
                    Some((q, quit)) => {
                        for it in items {
                            if !q.contains(&it) {
                                q.push(it);
                            }
                        }
                        *quit = true;
                    }
                    None => self.close_queue = Some((items, true)),
                }
            }
        }
        // One thing on top at a time. When the question starts, a dialog the person opened gives
        // way (cancelled); one AudioCraft raised stays on top. From then on, any dialog on screen
        // (one the answer opened, "Could not save", a file-exists question) is on top and the
        // question waits behind it, neither drawn nor answered, so only what is on top gets
        // input.
        if self.close_queue.is_some() {
            if !self.extra.prompt_up {
                self.extra.prompt_up = true;
                if self.dialog.is_some() && !self.dialog_came_on_its_own() {
                    self.cancel_dialog();
                }
                // Preferences and the command palette live outside the dialog slot: they close
                // too (Preferences as its Cancel: nothing changed is kept)
                self.prefs_edit = None;
                self.palette = None;
            }
            if self.dialog.is_some() {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                return;
            }
        } else if !self.extra.answering_close {
            self.extra.prompt_up = false;
        }
        // while the answer is handled the question counts as on screen (see `screen_busy`)
        self.extra.answering_close = true;
        self.close_guard_answer(ctx);
        self.extra.answering_close = false;
    }

    /// The Save Changes question itself: drawn, and its answer carried out.
    fn close_guard_answer(&mut self, ctx: &egui::Context) {
        let Some((mut queue, quit)) = self.close_queue.take() else {
            return;
        };
        // items saved or closed elsewhere meanwhile need no question
        queue.retain(|it| self.item_unsaved(*it));
        let Some(&cur) = queue.first() else {
            self.finish_close_queue(ctx, quit);
            return;
        };
        let name = match cur {
            CloseItem::File(id) => self.file(id).map(|f| f.name.clone()).unwrap_or_default(),
            CloseItem::Session => self
                .session
                .as_ref()
                .map(|s| s.name.clone())
                .unwrap_or_default(),
            CloseItem::Parked(uid) => self.parked_name(uid),
        };
        let more = queue.len() > 1;
        // 0 yes, 1 yes to all, 2 save as new, 3 no, 4 no to all, 5 cancel
        let mut choice: Option<u8> = None;
        let (enter, esc) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if enter {
            choice = Some(0);
        }
        if esc {
            choice = Some(5);
        }
        if enter || esc {
            // the question has used this key: every Enter and Esc press of this frame (with
            // Ctrl, Shift or Alt too) is taken out, so a dialog drawn later in the frame (a
            // "Could not save" the answer opens) never sees it
            ctx.input_mut(|i| {
                i.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Enter | egui::Key::Escape, .. }))
            });
        }
        // dim the window behind; the dim layer never takes the pointer
        // it takes the pointer, so nothing behind the question (a panel, a track) is clicked
        egui::Area::new(egui::Id::unique("close_dim"))
            .order(egui::Order::Middle)
            .fixed_pos(pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let r = ctx.content_rect();
                ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(110));
                ui.allocate_rect(r, Sense::click_and_drag());
            });
        // the same window style, buttons and hover as every other dialog
        let mut __shut = false;
        egui::Window::new("Save Changes")
            .id(egui::Id::unique("close_prompt"))
            .resizable(false)
            .collapsible(false)
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .constrain(true)
            .title_bar(false).frame(crate::cw::window_frame(ctx)).show(ctx, |ui| {
            if crate::cw::window_header(ui, "Save Changes", false) { __shut = true; }
                ui.set_width(520.0);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let (wr, _) = ui.allocate_exact_size(vec2(40.0, 32.0), Sense::hover());
                    let tri = vec![
                        pos2(wr.center().x, wr.top()),
                        pos2(wr.left() + 3.0, wr.bottom()),
                        pos2(wr.right() - 3.0, wr.bottom()),
                    ];
                    ui.painter().add(egui::Shape::convex_polygon(
                        tri,
                        Color32::from_rgb(246, 199, 30),
                        Stroke::new(1.5, Color32::from_rgb(211, 159, 10)),
                    ));
                    ui.painter().text(
                        wr.center() + vec2(0.0, 6.0),
                        egui::Align2::CENTER_CENTER,
                        "!",
                        FontId::proportional(19.0),
                        Color32::from_rgb(49, 42, 25),
                    );
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        crate::cw::text_as(
                            ui,
                            format!("Save changes to \u{2018}{name}\u{2019} before closing?"),
                            crate::cw::Look::new().strong(),
                        );
                        let rest = queue.len().saturating_sub(1);
                        if rest > 0 {
                            crate::cw::text_as(ui, format!(
                                    "{rest} more unsaved item(s) after this one."
                                ), crate::cw::Look::new().caption().muted());
                        }
                    });
                });
                ui.add_space(10.0);
                ui.separator();
                ui.horizontal(|ui| {
                    // what throws the changes away sits on the left, apart from Cancel and Save
                    if crate::theme::dialog_button(ui, "Don't Save", false)
                        .on_hover_text("Close without saving")
                        .clicked()
                    {
                        choice = Some(3);
                    }
                    if more && crate::theme::dialog_button(ui, "Don't Save Any", false).clicked() {
                        choice = Some(4);
                    }
                    ui.add_space(24.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::theme::dialog_button(ui, "Save", true)
                            .on_hover_text("Save changes; Alt+click to save as a new file")
                            .clicked()
                        {
                            choice = Some(if ui.input(|i| i.modifiers.alt) { 2 } else { 0 });
                        }
                        if more && crate::theme::dialog_button(ui, "Save All", false).clicked() {
                            choice = Some(1);
                        }
                        if crate::theme::dialog_button(ui, "Cancel", false).clicked() {
                            choice = Some(5);
                        }
                    });
                });
            });
        let _ = __shut;
        // keep hover feedback moving while the question is up
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        let save = |app: &mut App, it: CloseItem, as_new: bool| match it {
            CloseItem::File(id) => {
                app.save_file(id, as_new);
            }
            CloseItem::Session => app.save_session(as_new),
            CloseItem::Parked(uid) => app.save_parked(uid, as_new),
        };
        match choice {
            Some(0) | Some(2) => {
                save(self, cur, choice == Some(2));
                // still unsaved (the save was cancelled or failed): the question stays
                if !self.item_unsaved(cur) {
                    queue.remove(0);
                    if !quit {
                        self.discard_item(cur);
                    }
                }
            }
            Some(1) => {
                for it in queue.clone() {
                    save(self, it, false);
                }
                // what was saved closes, as Save and Don't Save close theirs (ISSUES #455)
                if !quit {
                    for it in queue.clone() {
                        if !self.item_unsaved(it) {
                            self.discard_item(it);
                        }
                    }
                }
                queue.retain(|it| self.item_unsaved(*it));
                if !queue.is_empty() {
                    self.status = "Some changes were not saved".into();
                }
            }
            Some(3) => {
                queue.remove(0);
                if cur == CloseItem::Session {
                    self.session_let_go = true;
                }
                if !quit {
                    self.discard_item(cur);
                }
            }
            Some(4) => {
                let rest: Vec<CloseItem> = std::mem::take(&mut queue);
                if rest.contains(&CloseItem::Session) {
                    self.session_let_go = true;
                }
                if !quit {
                    for it in rest {
                        self.discard_item(it);
                    }
                }
            }
            Some(5) => {
                // Cancel: nothing more closes
                self.close_after = None;
                self.extra.close_also.clear();
                return;
            }
            _ => {}
        }
        if queue.is_empty() {
            self.finish_close_queue(ctx, quit);
        } else {
            self.close_queue = Some((queue, quit));
        }
    }

    /// Closing a single file: after its question is answered, it closes.
    fn discard_item(&mut self, it: CloseItem) {
        // Close All and the like close everything together once every question is answered;
        // a file whose own close joined their question (Ctrl+W) closes as soon as it is
        // answered (a Cancel later on does not undo that answer); one the session uses waits
        // until the command has closed the session, so it is never "in use"
        if self.close_after.is_some() {
            if let CloseItem::File(id) = it {
                let in_session = self
                    .session
                    .as_ref()
                    .is_some_and(|s| s.tracks.iter().any(|t| t.clips.iter().any(|c| c.file_id == id)));
                if !in_session
                    && let Some(i) = self.extra.close_also.iter().position(|x| *x == id) {
                        self.extra.close_also.remove(i);
                        self.close_file(id);
                    }
            }
            return;
        }
        if let CloseItem::File(id) = it {
            self.close_file(id);
        }
    }

    fn finish_close_queue(&mut self, ctx: &egui::Context, quit: bool) {
        if let (false, Some(after)) = (quit, self.close_after) {
            self.finish_close_after(after);
        }
        // files closed with Ctrl+W while that question was up (answered by Save All)
        for id in std::mem::take(&mut self.extra.close_also) {
            if !quit {
                self.close_file(id);
            }
        }
        self.session_let_go = false;
        if quit {
            self.closing = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// Something the close prompt asks about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CloseItem {
    File(u64),
    Session,
    /// Another open session (not the one being edited), by its `uid`.
    Parked(u64),
}

/// (approximate loudness LUFS, RMS dB, peak dB) of the whole file.
pub fn measure(d: &crate::audio::AudioData) -> (f32, f32, f32) {
    let n = d.frames();
    if n == 0 || d.channels() == 0 {
        return (-96.0, -96.0, -96.0);
    }
    let mut ms = 0.0f64;
    let mut pk = 0.0f32;
    for c in &d.ch {
        for v in c {
            ms += (*v as f64) * (*v as f64);
            pk = pk.max(v.abs());
        }
    }
    ms /= (n * d.channels()) as f64;
    let rms = if ms > 1e-12 {
        10.0 * ms.log10() as f32
    } else {
        -96.0
    };
    (rms - 0.691, rms, crate::audio::db(pk))
}

/// Problems a diagnostics scan finds: (start frame, end frame, channel or MAX for all).
pub fn diagnose(d: &crate::audio::AudioData, kind: usize) -> Vec<(usize, usize, usize)> {
    let mut out = vec![];
    match kind {
        // clicks: a sample far from the line its neighbours make, compared with the local level
        0 => {
            for (ci, c) in d.ch.iter().enumerate() {
                let n = c.len();
                let win = 256usize;
                // the local level's window slides along with a running sum: a sum over the
                // whole window for every loud sample took n x 512 steps on noisy audio and froze
                // the window (REVIEW item 149)
                let (mut wa, mut wb, mut sum) = (0usize, 0usize, 0.0f64);
                let mut i = 2;
                while i + 2 < n {
                    let pred = 2.0 * c[i - 1] - c[i - 2];
                    let err = (c[i] - pred).abs();
                    let a = i.saturating_sub(win);
                    let b = (i + win).min(n);
                    if err > 0.2 {
                        while wb < b {
                            sum += f64::from(c[wb]) * f64::from(c[wb]);
                            wb += 1;
                        }
                        while wa < a {
                            sum -= f64::from(c[wa]) * f64::from(c[wa]);
                            wa += 1;
                        }
                        let lvl = (sum.max(0.0) / (b - a) as f64).sqrt() as f32;
                        if err > 8.0 * lvl.max(0.005) {
                            out.push((i.saturating_sub(4), (i + 4).min(n), ci));
                            i += 64;
                            continue;
                        }
                    }
                    i += 1;
                }
            }
        }
        // clipping: runs of 3+ samples at full scale
        1 => {
            for (ci, c) in d.ch.iter().enumerate() {
                let mut i = 0;
                while i < c.len() {
                    if c[i].abs() >= 0.999 {
                        let s = i;
                        while i < c.len() && c[i].abs() >= 0.999 {
                            i += 1;
                        }
                        if i - s >= 3 {
                            out.push((s, i, ci));
                        }
                    }
                    i += 1;
                }
            }
        }
        2 => {
            out = crate::procs::quiet_spans(d, 0, d.frames(), -50.0, 0.5)
                .into_iter()
                .map(|(a, b)| (a, b, usize::MAX))
                .collect();
        }
        _ => {
            // audio between the quiet stretches
            let q = crate::procs::quiet_spans(d, 0, d.frames(), -50.0, 0.5);
            let mut prev = 0;
            for (a, b) in q {
                if a > prev {
                    out.push((prev, a, usize::MAX));
                }
                prev = b;
            }
            if prev < d.frames() {
                out.push((prev, d.frames(), usize::MAX));
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{self, Wave};

    #[test]
    fn diagnostics_find_clicks_and_clipping() {
        let mut d = dsp::gen_tone(48000, 1, 0.5, 200.0, Wave::Sine, -20.0);
        d.ch[0][10000] = 0.9;
        let clicks = diagnose(&d, 0);
        assert!(
            clicks.iter().any(|(a, b, _)| *a <= 10000 && *b > 10000),
            "{clicks:?}"
        );
        d.ch[0][20000..20010].fill(1.0);
        assert!(!diagnose(&d, 1).is_empty());
        let (l, r, p) = measure(&d);
        assert!(l < r && p > -0.1);
    }
}

/// The right end of the toolbar as it fits the window (see `App::toolbar_right_plan`).
#[derive(Clone, Debug, PartialEq)]
pub struct ToolbarPlan {
    /// Workspace tabs shown (the rest are in the » menu).
    pub shown: Vec<String>,
    /// The Search Help box's width.
    pub search_w: f32,
    /// Only the magnifier is shown (no room for the box).
    pub search_icon: bool,
    /// Everything stayed inside the room the tools left (measured after drawing).
    pub fits: bool,
}
