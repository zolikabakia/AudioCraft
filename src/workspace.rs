//! Workspaces: where the panels sit around the editor. Each workspace is a layout of panel
//! groups (tabbed stacks) in columns on the left and right, a row above the editor, a row under
//! it and an optional full-width row at the very bottom. The built-in workspaces follow the
//! classic audio editor arrangements; the person can save changes or new workspaces.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum PanelId {
    Files,
    Favorites,
    MediaBrowser,
    EffectsRack,
    Markers,
    Properties,
    History,
    Video,
    Tracks,
    Levels,
    SelectionView,
    Essential,
    Metadata,
    FreqAnalysis,
    PhaseAnalysis,
    PhaseMeter,
    AmpStats,
    MatchLoudness,
    Diagnostics,
    Mixer,
    Transport,
    Time,
    Zoom,
    PlugIns,
    Script,
}

impl PanelId {
    pub const ALL: [PanelId; 25] = [
        PanelId::Files,
        PanelId::Favorites,
        PanelId::MediaBrowser,
        PanelId::EffectsRack,
        PanelId::Markers,
        PanelId::Properties,
        PanelId::History,
        PanelId::Video,
        PanelId::Tracks,
        PanelId::Levels,
        PanelId::SelectionView,
        PanelId::Essential,
        PanelId::Metadata,
        PanelId::FreqAnalysis,
        PanelId::PhaseAnalysis,
        PanelId::PhaseMeter,
        PanelId::AmpStats,
        PanelId::MatchLoudness,
        PanelId::Diagnostics,
        PanelId::Mixer,
        PanelId::Transport,
        PanelId::Time,
        PanelId::Zoom,
        PanelId::PlugIns,
        PanelId::Script,
    ];

    pub fn title(self) -> &'static str {
        match self {
            PanelId::Files => "Files",
            PanelId::Favorites => "Favorites",
            PanelId::MediaBrowser => "Media Browser",
            PanelId::EffectsRack => "Effects Rack",
            PanelId::Markers => "Markers",
            PanelId::Properties => "Properties",
            PanelId::History => "History",
            PanelId::Video => "Video",
            PanelId::Tracks => "Tracks",
            PanelId::Levels => "Levels",
            PanelId::SelectionView => "Selection/View",
            PanelId::Essential => "Essential Sound",
            PanelId::Metadata => "Metadata",
            PanelId::FreqAnalysis => "Frequency Analysis",
            PanelId::PhaseAnalysis => "Phase Analysis",
            PanelId::PhaseMeter => "Phase Meter",
            PanelId::AmpStats => "Amplitude Statistics",
            PanelId::MatchLoudness => "Match Loudness",
            PanelId::Diagnostics => "Diagnostics",
            PanelId::Mixer => "Mixer",
            PanelId::Transport => "Transport",
            PanelId::Time => "Time",
            PanelId::Zoom => "Zoom",
            PanelId::PlugIns => "Plug-ins",
            PanelId::Script => "Script",
        }
    }

    pub fn from_title(t: &str) -> Option<PanelId> {
        PanelId::ALL.into_iter().find(|p| p.title() == t)
    }
}

/// A stack of tabbed panels. `weight` > 0 shares the space in proportion; < 0 is a fixed size
/// in points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub tabs: Vec<PanelId>,
    pub active: usize,
    pub weight: f32,
}

/// Remove, anywhere in `v`, the tabs that are no panel of this build, then the groups left with
/// none; a group's active tab stays within its tabs.
fn drop_unknown_tabs(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(m) => {
            if let Some(serde_json::Value::Array(tabs)) = m.get_mut("tabs") {
                tabs.retain(|t| serde_json::from_value::<PanelId>(t.clone()).is_ok());
                let n = tabs.len();
                if let Some(a) = m.get_mut("active")
                    && let Some(i) = a.as_u64()
                {
                    *a = serde_json::json!((i as usize).min(n.saturating_sub(1)));
                }
            }
            for x in m.values_mut() {
                drop_unknown_tabs(x);
            }
        }
        serde_json::Value::Array(a) => {
            for x in a.iter_mut() {
                drop_unknown_tabs(x);
            }
            a.retain(|x| x.get("tabs").and_then(|t| t.as_array()).is_none_or(|t| !t.is_empty()));
        }
        _ => {}
    }
}

fn g(tabs: &[PanelId], weight: f32) -> Group {
    Group {
        tabs: tabs.to_vec(),
        active: 0,
        weight,
    }
}

fn ga(tabs: &[PanelId], active: usize, weight: f32) -> Group {
    Group {
        tabs: tabs.to_vec(),
        active,
        weight,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Layout {
    /// Columns left of the editor (outermost first) and right of it (outermost first).
    pub left: Vec<Group>,
    pub left_w: f32,
    pub left2: Vec<Group>,
    pub left2_w: f32,
    pub right: Vec<Group>,
    pub right_w: f32,
    pub right2: Vec<Group>,
    pub right2_w: f32,
    /// A row above the editor and one under it (between the columns).
    pub top: Vec<Group>,
    pub top_h: f32,
    pub bottom: Vec<Group>,
    pub bottom_h: f32,
    /// A row across the whole window at the bottom.
    pub bottom2: Vec<Group>,
    pub bottom2_h: f32,
    /// More columns beside the editor than the two fixed ones a side, and more rows above it
    /// than the one (ISSUES.md #322), each nearer the editor than the ones before it.
    #[serde(default)]
    pub more_left: Vec<Column>,
    #[serde(default)]
    pub more_right: Vec<Column>,
    #[serde(default)]
    pub more_top: Vec<Column>,
    /// Panels in windows of their own (Window > New Window, Undock Panel, the dual-monitor
    /// workspace's second screen).
    #[serde(default)]
    pub windows: Vec<FloatWin>,
    /// Panels floating over the main window (Float Panel, or a tab dragged out over the window).
    #[serde(default)]
    pub floats: Vec<FloatPanel>,
}

/// One more column (or row) of panel groups, and its width (height) in points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Column {
    pub groups: Vec<Group>,
    pub size: f32,
}

/// The most columns a side of the editor holds, and rows above it.
pub const MAX_COLUMNS: usize = 4;
pub const MAX_TOP_ROWS: usize = 3;

/// A panel group floating over the main window: where it stands and how big it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloatPanel {
    pub id: u64,
    pub groups: Vec<Group>,
    pub pos: [f32; 2],
    pub size: [f32; 2],
}

/// A separate window holding panel groups stacked top to bottom.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloatWin {
    pub id: u64,
    pub groups: Vec<Group>,
    pub size: [f32; 2],
}

impl Default for FloatWin {
    fn default() -> Self {
        FloatWin {
            id: 0,
            groups: vec![],
            size: [520.0, 640.0],
        }
    }
}

impl Layout {
    fn columns_mut(&mut self) -> Vec<&mut Vec<Group>> {
        let mut v = vec![
            &mut self.left,
            &mut self.left2,
            &mut self.right,
            &mut self.right2,
            &mut self.top,
            &mut self.bottom,
            &mut self.bottom2,
        ];
        for c in self.more_left.iter_mut().chain(self.more_right.iter_mut()).chain(self.more_top.iter_mut()) {
            v.push(&mut c.groups);
        }
        for w in self.windows.iter_mut() {
            v.push(&mut w.groups);
        }
        for f in self.floats.iter_mut() {
            v.push(&mut f.groups);
        }
        v
    }

    /// Weights a damaged workspaces file holds (not a number, or past any sensible size) become
    /// 1 again: such a group drew at a NaN size and its splitter never moved (ISSUES #619).
    pub fn repair_weights(&mut self) {
        for col in self.columns_mut() {
            for g in col.iter_mut() {
                if !g.weight.is_finite() || g.weight.abs() > 100_000.0 {
                    g.weight = 1.0;
                }
            }
        }
        for c in self.more_left.iter_mut().chain(self.more_right.iter_mut()).chain(self.more_top.iter_mut()) {
            if !c.size.is_finite() || c.size.abs() > 100_000.0 {
                c.size = 260.0;
            }
        }
    }

    /// Drop the more columns and rows above the editor that hold no panel any more.
    pub fn tidy_more(&mut self) {
        for more in [&mut self.more_left, &mut self.more_right, &mut self.more_top] {
            more.retain(|c| !c.groups.is_empty());
        }
    }

    /// Float a panel over the main window at `pos` (points); returns the float's id.
    pub fn float(&mut self, p: PanelId, pos: [f32; 2]) -> u64 {
        self.remove(p);
        let id = free_id(self.floats.iter().map(|f| f.id));
        self.floats.push(FloatPanel {
            id,
            groups: vec![Group { tabs: vec![p], active: 0, weight: 1.0 }],
            pos,
            size: [380.0, 460.0],
        });
        id
    }

    /// Put a float's panels back where they usually live.
    pub fn dock_float(&mut self, id: u64) {
        let Some(i) = self.floats.iter().position(|f| f.id == id) else {
            return;
        };
        let f = self.floats.remove(i);
        for g in f.groups {
            for t in g.tabs {
                self.show(t);
            }
        }
    }

    /// Every group of panels, wherever it is (docked, in a window of its own, floating).
    fn groups(&self) -> impl Iterator<Item = &Group> {
        [
            &self.left,
            &self.left2,
            &self.right,
            &self.right2,
            &self.top,
            &self.bottom,
            &self.bottom2,
        ]
        .into_iter()
        .chain(self.more_left.iter().chain(&self.more_right).chain(&self.more_top).map(|c| &c.groups))
        .chain(self.windows.iter().map(|w| &w.groups))
        .chain(self.floats.iter().map(|f| &f.groups))
        .flatten()
    }

    pub fn contains(&self, p: PanelId) -> bool {
        self.groups().any(|g| g.tabs.contains(&p))
    }

    /// Panel `p` is in the layout and in front in its group: its contents are on screen.
    pub fn shows(&self, p: PanelId) -> bool {
        self.groups().any(|g| g.tabs.get(g.active) == Some(&p))
    }

    /// Open a new, empty window for panels; returns its id.
    pub fn new_window(&mut self, tabs: Vec<PanelId>) -> u64 {
        let id = free_id(self.windows.iter().map(|w| w.id));
        let groups = if tabs.is_empty() {
            vec![]
        } else {
            vec![Group {
                tabs,
                active: 0,
                weight: 1.0,
            }]
        };
        self.windows.push(FloatWin {
            id,
            groups,
            ..Default::default()
        });
        id
    }

    /// Move a panel out of the main window into a new window of its own.
    pub fn undock(&mut self, p: PanelId) -> u64 {
        self.remove(p);
        self.new_window(vec![p])
    }

    /// Move a panel's whole group into a new window.
    pub fn undock_group(&mut self, p: PanelId) -> u64 {
        let mut tabs = vec![p];
        for col in self.columns_mut() {
            if let Some(g) = col.iter().find(|g| g.tabs.contains(&p)) {
                tabs = g.tabs.clone();
                break;
            }
        }
        for t in &tabs {
            self.remove(*t);
        }
        self.new_window(tabs)
    }

    /// Put a window's panels back where they usually live and close the window.
    pub fn dock_window(&mut self, id: u64) {
        let Some(i) = self.windows.iter().position(|w| w.id == id) else {
            return;
        };
        let w = self.windows.remove(i);
        for g in w.groups {
            for t in g.tabs {
                self.show(t);
            }
        }
    }

    /// Add a panel to a window (into its last group).
    pub fn add_to_window(&mut self, id: u64, p: PanelId) {
        self.remove(p);
        if let Some(w) = self.windows.iter_mut().find(|w| w.id == id) {
            match w.groups.last_mut() {
                Some(g) => {
                    g.tabs.push(p);
                    g.active = g.tabs.len() - 1;
                }
                None => w.groups.push(Group {
                    tabs: vec![p],
                    active: 0,
                    weight: 1.0,
                }),
            }
        }
    }

    /// Bring a panel to the front of its group; returns false when it is not in the layout.
    pub fn activate(&mut self, p: PanelId) -> bool {
        for col in self.columns_mut() {
            for grp in col.iter_mut() {
                if let Some(i) = grp.tabs.iter().position(|t| *t == p) {
                    grp.active = i;
                    return true;
                }
            }
        }
        false
    }

    /// Take a panel out (an emptied group goes too).
    pub fn remove(&mut self, p: PanelId) {
        for col in self.columns_mut() {
            for grp in col.iter_mut() {
                grp.tabs.retain(|t| *t != p);
                if grp.active >= grp.tabs.len() {
                    grp.active = grp.tabs.len().saturating_sub(1);
                }
            }
            col.retain(|grp| !grp.tabs.is_empty());
        }
        // a float whose last panel left closes
        self.floats.retain(|f| !f.groups.is_empty());
        // a window whose last panel left stays open (empty) so panels can be added to it
    }

    /// Show a panel: bring it forward, or add it where it usually lives.
    pub fn show(&mut self, p: PanelId) {
        if self.activate(p) {
            return;
        }
        use PanelId::*;
        if p == Script {
            // a code editor wants room: at the right, at least 420 wide
            if self.right.is_empty() {
                self.right.push(g(&[p], 1.0));
            } else {
                let i = self.right.len() / 2;
                self.right[i].tabs.push(p);
                self.right[i].active = self.right[i].tabs.len() - 1;
            }
            self.right_w = self.right_w.max(420.0);
            return;
        }
        if p == PlugIns {
            // plug-in editors are wide: a column of their own at the right edge (or, when a
            // narrow meter column is already there, the next column in), at least 440 wide
            if self.right2.is_empty() {
                self.right2.push(g(&[p], 1.0));
                self.right2_w = self.right2_w.max(440.0);
            } else {
                self.right.push(g(&[p], 1.0));
                self.right_w = self.right_w.max(440.0);
            }
            return;
        }
        let col = match p {
            Levels | SelectionView | PhaseMeter | Transport | Time | Zoom => &mut self.bottom,
            Essential | Metadata | FreqAnalysis | PhaseAnalysis | AmpStats | Mixer => {
                &mut self.right
            }
            MatchLoudness => &mut self.top,
            _ => &mut self.left,
        };
        if col.is_empty() {
            col.push(g(&[p], 1.0));
        } else {
            // join the middle group of that place
            let i = col.len() / 2;
            col[i].tabs.push(p);
            col[i].active = col[i].tabs.len() - 1;
        }
        if self.left_w <= 0.0 {
            self.left_w = 330.0;
        }
        if self.right_w <= 0.0 {
            self.right_w = 300.0;
        }
        if self.bottom_h <= 0.0 {
            self.bottom_h = 142.0;
        }
        if self.top_h <= 0.0 {
            self.top_h = 300.0;
        }
    }

    /// Close every other panel of `p`'s group (the panel menu's "Close Other Panels in
    /// Group"); the editor-like Mixer stays. Returns how many closed.
    pub fn close_others_in_group(&mut self, p: PanelId) -> usize {
        for col in self.columns_mut() {
            for grp in col.iter_mut() {
                if grp.tabs.contains(&p) {
                    let before = grp.tabs.len();
                    grp.tabs.retain(|t| *t == p || *t == PanelId::Mixer);
                    grp.active = grp.tabs.iter().position(|t| *t == p).unwrap_or(0);
                    return before - grp.tabs.len();
                }
            }
        }
        0
    }

    pub fn toggle(&mut self, p: PanelId) {
        if self.contains(p) {
            self.remove(p);
        } else {
            self.show(p);
        }
    }
}

/// Built-in workspaces, in menu order (the first three are shown as tabs in the toolbar).
pub const BUILT_IN: [&str; 11] = [
    "Default",
    "Edit Audio to Video",
    "Radio Production",
    "Essential Video Mixing",
    "Advanced Mixing",
    "Simple Editing",
    "Mastering and Analysis",
    "Loudness",
    "Restoration",
    "Classic",
    "Maximum Editing (Dual Monitor)",
];

pub fn preset(name: &str) -> Layout {
    use PanelId::*;
    let lv_sv = vec![g(&[Levels], 1.0), g(&[SelectionView], -370.0)];
    let base = Layout {
        left_w: 330.0,
        left2_w: 140.0,
        right_w: 300.0,
        right2_w: 80.0,
        top_h: 300.0,
        bottom_h: 142.0,
        bottom2_h: 104.0,
        ..Default::default()
    };
    match name {
        "Edit Audio to Video" => Layout {
            left: vec![
                g(&[Video, EffectsRack, Properties], 0.33),
                g(&[MediaBrowser, Files, Markers], 0.37),
                g(&[History], 0.3),
            ],
            left_w: 370.0,
            left2: vec![g(&[Tracks], 1.0)],
            bottom: lv_sv,
            ..base
        },
        "Radio Production" => Layout {
            left: vec![
                g(&[Files], 0.3),
                ga(&[Properties, EffectsRack], 1, 0.37),
                g(&[History], 0.33),
            ],
            right: vec![g(&[Metadata], 1.0)],
            right_w: 280.0,
            bottom: lv_sv,
            ..base
        },
        "Essential Video Mixing" => Layout {
            // the Media Browser shares the Files group as a tab: a squeezed group of its own
            // used to spill over the Effects Rack
            left: vec![
                g(&[Files, MediaBrowser, Markers], 0.3),
                g(&[EffectsRack], 0.45),
                g(&[SelectionView], 0.25),
            ],
            left_w: 310.0,
            top: vec![g(&[Properties], 1.0), g(&[Video], 1.0)],
            top_h: 330.0,
            left2: vec![g(&[Tracks], 1.0)],
            right: vec![g(&[Essential], 1.0)],
            right_w: 280.0,
            right2: vec![g(&[Levels], 1.0)],
            ..base
        },
        "Advanced Mixing" => Layout {
            left: vec![
                g(&[Video], 0.3),
                g(&[Files, Markers], 0.3),
                g(&[MediaBrowser], 0.25),
                g(&[SelectionView], 0.15),
            ],
            left_w: 260.0,
            top: vec![g(&[Tracks], 1.0)],
            top_h: 200.0,
            bottom: vec![g(&[Mixer], 1.0)],
            bottom_h: 300.0,
            right: vec![
                g(&[Metadata], 0.45),
                g(&[PhaseAnalysis], 0.42),
                g(&[PhaseMeter], 0.13),
            ],
            right_w: 260.0,
            right2: vec![g(&[Levels], 1.0)],
            ..base
        },
        "Simple Editing" => Layout {
            left: vec![
                g(&[Files, Markers], 0.3),
                ga(&[EffectsRack, Properties], 1, 0.4),
                ga(&[History, Video], 1, 0.3),
                g(&[SelectionView], -110.0),
            ],
            left_w: 350.0,
            right2: vec![g(&[Levels], 1.0)],
            ..base
        },
        "Mastering and Analysis" => Layout {
            left: vec![
                g(&[Files], 0.3),
                g(&[MediaBrowser, EffectsRack, Diagnostics, Properties], 0.4),
                g(&[History, Video], 0.3),
            ],
            right: vec![
                g(&[FreqAnalysis], 0.42),
                g(&[AmpStats, PhaseAnalysis, Markers], 0.58),
            ],
            right_w: 420.0,
            bottom: vec![
                g(&[Levels], 1.0),
                g(&[PhaseMeter], 1.4),
                g(&[SelectionView], -330.0),
            ],
            ..base
        },
        "Loudness" => Layout {
            left: vec![
                g(&[Files], 0.3),
                ga(&[MediaBrowser, Markers, Properties], 2, 0.37),
                g(&[AmpStats], 0.33),
            ],
            left_w: 440.0,
            top: vec![g(&[MatchLoudness], 1.0)],
            top_h: 300.0,
            bottom: lv_sv,
            ..base
        },
        "Restoration" => Layout {
            left: vec![
                g(&[Files, Favorites], 0.3),
                ga(
                    &[MediaBrowser, Diagnostics, EffectsRack, Markers, Properties],
                    1,
                    0.48,
                ),
                g(&[History], 0.22),
            ],
            top: vec![
                g(&[FreqAnalysis], 1.0),
                g(&[PhaseAnalysis], 1.3),
                g(&[AmpStats], 1.0),
            ],
            top_h: 320.0,
            bottom: lv_sv,
            ..base
        },
        "Classic" => Layout {
            left: vec![g(&[Files, EffectsRack, Favorites], 1.0)],
            bottom2: vec![
                g(&[Transport], -380.0),
                g(&[Time], -430.0),
                g(&[Zoom], -300.0),
                g(&[SelectionView], 1.0),
            ],
            bottom2_h: 120.0,
            ..Layout {
                bottom: vec![],
                ..base.clone()
            }
        }
        .with_levels_row(),
        // the editor fills the main window; the panels go to a second window that can be
        // moved to the other monitor
        "Maximum Editing (Dual Monitor)" => Layout {
            bottom: lv_sv,
            windows: vec![FloatWin {
                id: 1,
                groups: vec![
                    g(&[Files], 0.25),
                    g(&[MediaBrowser, Markers, EffectsRack, Properties], 0.45),
                    ga(&[History, Video, Mixer, Metadata], 0, 0.3),
                ],
                size: [900.0, 900.0],
            }],
            ..base
        },
        // Default
        _ => Layout {
            left: vec![
                // the rack gets the most room, as in the original's Default workspace
                ga(&[Files, Favorites], 0, 0.26),
                ga(&[MediaBrowser, EffectsRack, Markers, Properties], 1, 0.56),
                g(&[History], 0.18),
            ],
            bottom: lv_sv,
            ..base
        },
    }
}

impl Layout {
    /// Classic: the Levels meter runs across the whole window under the transport row.
    fn with_levels_row(mut self) -> Self {
        // kept as its own full-width row by putting it last in bottom2 rows is not possible
        // with one row, so the editor's bottom row holds it
        self.bottom = vec![g(&[PanelId::Levels], 1.0)];
        self.bottom_h = 90.0;
        self
    }
}

/// The workspaces: built-ins (with any saved changes) and the person's own, and the live layout.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workspaces {
    /// Saved layouts by name (built-ins appear here once their changes are saved).
    pub saved: Vec<(String, Layout)>,
    /// The person's own workspaces, in order.
    pub custom: Vec<String>,
    pub current: String,
    /// What is on screen now (may differ from the saved layout until saved or reset).
    pub layout: Layout,
    /// Layout before "Maximize Panel Group", to restore.
    #[serde(skip)]
    pub maximized: Option<Layout>,
    /// Each workspace's arrangement as it was last left (panels dragged, split or popped out),
    /// kept until Reset puts the saved layout back.
    #[serde(default)]
    pub edited: Vec<(String, Layout)>,
    /// Panels AudioCraft put in for a moment's need (the Video panel when a video is
    /// imported), not the person: taken out again at the next start, from every workspace
    /// whose saved layout doesn't hold them, unless the person kept them (opened or moved them
    /// themselves). The Video panel stayed in Default for good after one video.
    #[serde(default)]
    pub shown_for_media: Vec<PanelId>,
    /// The one-time tidy of a Video panel left in workspaces by imports before
    /// `shown_for_media` existed has run.
    #[serde(default)]
    pub media_tidied: bool,
}

impl Default for Workspaces {
    fn default() -> Self {
        Workspaces {
            saved: vec![],
            custom: vec![],
            current: "Default".into(),
            layout: preset("Default"),
            maximized: None,
            edited: vec![],
            shown_for_media: vec![],
            media_tidied: true,
        }
    }
}

fn store_path() -> Option<PathBuf> {
    Some(crate::prefs::config_dir()?.join("workspaces.json"))
}

/// The workspaces file could not be read this run: it is never written over.
pub static WORKSPACES_UNREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Workspaces {
    pub fn load() -> Self {
        if cfg!(test) {
            return Workspaces::default();
        }
        let Some(p) = store_path() else { return Workspaces::default() };
        Workspaces::load_from(&p, &WORKSPACES_UNREAD)
    }

    /// `load` from the workspaces file `p` (the tests give their own).
    pub(crate) fn load_from(p: &std::path::Path, unread: &std::sync::atomic::AtomicBool) -> Self {
        let Some(text) = crate::prefs::read_settings_file(p, unread) else { return Workspaces::default() };
        let (mut w, dropped) = Workspaces::parse_lenient(&text);
        w.repair_weights();
        w.tidy_media_panels();
        if dropped {
            // the file as it was is kept beside it before a save writes over what was left out,
            // once: a later lenient load never writes over the first copy (REVIEW item 223)
            let bad = p.with_extension("json.bad");
            if !bad.exists() {
                let _ = crate::audio::write_atomic(&bad, text.as_bytes());
            }
        }
        w
    }

    /// Workspaces from `text`, entry by entry (REVIEW item 111): a layout this build can't read
    /// (a panel from a newer AudioCraft) is left out, every other workspace is kept. True when
    /// something was left out.
    pub fn parse_lenient(text: &str) -> (Workspaces, bool) {
        if let Ok(w) = serde_json::from_str::<Workspaces>(text) {
            return (w, false);
        }
        let Ok(mut v) = serde_json::from_str::<serde_json::Value>(text) else {
            return (Workspaces::default(), true);
        };
        // JSON that is no object (`[1]`, `5`): nothing to keep; indexing it below panicked
        // (ISSUES.md #399)
        if !v.is_object() {
            return (Workspaces::default(), true);
        }
        // a panel this build doesn't know (from a newer AudioCraft) leaves just its tab; the
        // layout keeps every other panel where it was (REVIEW item 223)
        drop_unknown_tabs(&mut v);
        for key in ["saved", "edited"] {
            if let Some(a) = v.get_mut(key).and_then(|x| x.as_array_mut()) {
                a.retain(|e| serde_json::from_value::<(String, Layout)>(e.clone()).is_ok());
            }
        }
        if serde_json::from_value::<Layout>(v["layout"].clone()).is_err()
            && let Ok(l) = serde_json::to_value(preset("Default")) {
                v["layout"] = l;
            }
        match serde_json::from_value::<Workspaces>(v) {
            Ok(w) => (w, true),
            Err(_) => (Workspaces::default(), true),
        }
    }

    pub fn persist(&self) {
        // a workspaces file that could not be read this run is never written over (REVIEW 220)
        if cfg!(test) || WORKSPACES_UNREAD.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        if let Some(p) = store_path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(t) = serde_json::to_string_pretty(self) {
                // atomically: a crash mid-write never leaves half a file (REVIEW item 8)
                let _ = crate::audio::write_atomic(&p, t.as_bytes());
            }
        }
    }

    /// All workspace names in menu order.
    pub fn names(&self) -> Vec<String> {
        BUILT_IN
            .iter()
            .map(|s| s.to_string())
            .chain(self.custom.iter().cloned())
            .collect()
    }

    /// The saved layout of a workspace (built-in preset unless changes were saved).
    pub fn saved_layout(&self, name: &str) -> Layout {
        self.saved
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, l)| l.clone())
            .unwrap_or_else(|| preset(name))
    }

    /// `Layout::repair_weights` on every layout kept (the one shown, the saved and the left ones).
    pub fn repair_weights(&mut self) {
        self.layout.repair_weights();
        for (_, l) in self.saved.iter_mut().chain(self.edited.iter_mut()) {
            l.repair_weights();
        }
    }

    /// Show panel `p` because something needs it now (a video imported): when it was not in
    /// the layout, it goes again at the next start (`tidy_media_panels`).
    pub fn show_for_media(&mut self, p: PanelId) {
        if !self.layout.contains(p) && !self.shown_for_media.contains(&p) {
            self.shown_for_media.push(p);
        }
        self.layout.show(p);
    }

    /// The person opened, moved or docked panel `p` themselves: it stays.
    pub fn keep_panel(&mut self, p: PanelId) {
        self.shown_for_media.retain(|x| *x != p);
    }

    /// At start: the panels shown only for a moment's need leave the current layout and the
    /// remembered arrangements of workspaces whose saved layout doesn't hold them. The first
    /// time, a Video panel such an import left behind before this was kept track of goes the
    /// same way.
    pub fn tidy_media_panels(&mut self) {
        let mut list = std::mem::take(&mut self.shown_for_media);
        if !self.media_tidied {
            self.media_tidied = true;
            if !list.contains(&PanelId::Video) {
                list.push(PanelId::Video);
            }
        }
        if list.is_empty() {
            return;
        }
        let current = self.current.clone();
        let keeps = |w: &Workspaces, name: &str, p: PanelId| w.saved_layout(name).contains(p);
        for p in list {
            if self.layout.contains(p) && !keeps(self, &current, p) {
                self.layout.remove(p);
            }
            let names: Vec<String> = self.edited.iter().map(|(n, _)| n.clone()).collect();
            for (i, name) in names.iter().enumerate() {
                if !keeps(self, name, p)
                    && let Some((_, l)) = self.edited.get_mut(i)
                {
                    l.remove(p);
                }
            }
        }
        // an arrangement that is the saved layout again is not kept apart
        let saved: Vec<Layout> = self.edited.iter().map(|(n, _)| self.saved_layout(n)).collect();
        let mut k = 0;
        self.edited.retain(|(_, l)| {
            let same = saved.get(k).is_some_and(|s| s == l);
            k += 1;
            !same
        });
    }

    /// Keeps the current workspace's arrangement for when it is picked again (nothing is kept
    /// while it matches the saved layout).
    pub fn remember_current(&mut self) {
        let name = self.current.clone();
        let live = self.maximized.clone().unwrap_or_else(|| self.layout.clone());
        self.edited.retain(|(n, _)| *n != name);
        if live != self.saved_layout(&name) {
            self.edited.push((name, live));
        }
    }

    pub fn switch(&mut self, name: &str) {
        self.remember_current();
        self.current = name.to_string();
        self.layout = self
            .edited
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, l)| l.clone())
            .unwrap_or_else(|| self.saved_layout(name));
        self.maximized = None;
        self.persist();
    }

    /// Puts the workspace's saved layout back and forgets the arrangement it was left in.
    pub fn reset(&mut self) {
        let name = self.current.clone();
        self.edited.retain(|(n, _)| *n != name);
        self.layout = self.saved_layout(&name);
        self.maximized = None;
        self.persist();
    }

    pub fn save_current(&mut self) {
        let name = self.current.clone();
        self.edited.retain(|(n, _)| *n != name);
        self.saved.retain(|(n, _)| *n != name);
        // the whole layout, never the one maximised panel standing in for it (ISSUES.md #452)
        let live = self.maximized.clone().unwrap_or_else(|| self.layout.clone());
        self.saved.push((name, live));
        self.persist();
    }

    pub fn save_as(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        if !self.names().iter().any(|n| n == name) {
            self.custom.push(name.to_string());
        }
        self.current = name.to_string();
        self.save_current();
    }

    pub fn delete(&mut self, name: &str) {
        self.custom.retain(|n| n != name);
        self.edited.retain(|(n, _)| n != name);
        self.saved.retain(|(n, _)| n != name);
        if self.current == name {
            self.switch("Default");
        }
        self.persist();
    }
}

/// The next id after the highest in use, or (when that is the largest there is, from a damaged
/// or imported workspaces.json) the first one free: `max + 1` overflowed (REVIEW item 235).
pub(crate) fn free_id(ids: impl Iterator<Item = u64>) -> u64 {
    let used: std::collections::BTreeSet<u64> = ids.collect();
    match used.last() {
        None => 1,
        Some(m) if *m < u64::MAX => m + 1,
        Some(_) => (1..).find(|k| !used.contains(k)).unwrap_or(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_workspace_has_an_editor_layout_and_panels_can_move() {
        for n in BUILT_IN {
            let l = preset(n);
            assert!(
                l.contains(PanelId::Levels) || n.starts_with("Maximum"),
                "{n} shows the levels"
            );
        }
        let mut l = preset("Default");
        assert!(l.contains(PanelId::EffectsRack));
        l.remove(PanelId::EffectsRack);
        assert!(!l.contains(PanelId::EffectsRack));
        l.show(PanelId::EffectsRack);
        assert!(l.contains(PanelId::EffectsRack));
        l.toggle(PanelId::Metadata);
        assert!(l.contains(PanelId::Metadata));
        let mut w = Workspaces::default();
        w.switch("Loudness");
        assert!(w.layout.contains(PanelId::MatchLoudness));
        w.layout.remove(PanelId::Files);
        w.reset();
        assert!(w.layout.contains(PanelId::Files));
        w.save_as("Mine");
        assert_eq!(w.current, "Mine");
        assert!(w.names().contains(&"Mine".to_string()));
        w.delete("Mine");
        assert_eq!(w.current, "Default");
    }

    #[test]
    fn panels_can_live_in_their_own_windows() {
        let dual = preset("Maximum Editing (Dual Monitor)");
        assert_eq!(
            dual.windows.len(),
            1,
            "the dual-monitor workspace opens a second window"
        );
        assert!(dual.contains(PanelId::Files));
        let mut l = preset("Default");
        let id = l.undock(PanelId::Markers);
        assert!(l.contains(PanelId::Markers));
        assert!(
            l.windows
                .iter()
                .any(|w| w.id == id && w.groups[0].tabs == vec![PanelId::Markers])
        );
        let empty = l.new_window(vec![]);
        l.add_to_window(empty, PanelId::History);
        assert!(
            l.windows
                .iter()
                .find(|w| w.id == empty)
                .map(|w| w.groups[0].tabs.contains(&PanelId::History))
                .unwrap_or(false)
        );
        l.dock_window(id);
        assert!(l.contains(PanelId::Markers) && !l.windows.iter().any(|w| w.id == id));
        // the saved layout still reads without the new field
        let old = serde_json::to_string(&preset("Default"))
            .unwrap()
            .replace(",\"windows\":[]", "");
        assert!(serde_json::from_str::<Layout>(&old).is_ok());
    }
}
