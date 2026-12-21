//! Preferences (Edit > Preferences): every setting the Preferences window shows, saved as JSON
//! next to the workspaces. Unknown or missing fields fall back to their defaults, so an older or
//! newer preferences file never stops the app from starting.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The categories of the Preferences window, in the order the list shows them.
pub const CATEGORIES: [&str; 17] = [
    "General",
    "Appearance",
    "Audio Channel Mapping",
    "Audio Hardware",
    "Auto Save",
    "Control Surface",
    "Data",
    "Effects",
    "Markers & Metadata",
    "Media & Disk Cache",
    "Memory",
    "Multitrack",
    "Multitrack Clips",
    "Playback and Recording",
    "Spectral Displays",
    "Time Display",
    "Video",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    // Audio Hardware: the devices (empty: the system default) and the extra devices whose
    // channels follow the main device's (Out 3/4, In 3 and on)
    pub audio_output: String,
    pub audio_input: String,
    pub extra_outputs: Vec<String>,
    pub extra_inputs: Vec<String>,
    // Keyboard shortcuts the person changed (Edit > Keyboard Shortcuts): each changed command's
    // chords, and default chords taken from the command that had them
    pub shortcut_overrides: Vec<(String, Vec<String>)>,
    pub shortcut_removed: Vec<String>,
    // Named shortcut sets (Edit > Keyboard Shortcuts), and the one in use ("" or "AudioCraft
    // Default": AudioCraft's own, or changes not kept as a set)
    pub shortcut_sets: Vec<crate::shortcuts::KeySet>,
    pub shortcut_set: String,
    // MIDI devices (Audio Hardware): the input ("" none, "*" every one, or a port's name) and the
    // output port's name ("" none)
    pub midi_input: String,
    pub midi_output: String,
    // General
    pub show_tooltips: bool,
    pub zoom_factor: f32,
    pub auto_scroll_mode: u8,
    pub return_on_stop: bool,
    pub open_last_session: bool,
    pub history_limit: u32,
    // Appearance
    pub brightness: f32,
    pub ui_scale: f32,
    pub saturation: f32,
    /// 0 = AudioCraft's usual theme, 1 = the darker Audition-style theme.
    pub color_theme: u8,
    // Audio Channel Mapping
    pub map_left: u8,
    pub map_right: u8,
    // Auto Save
    pub autosave_on: bool,
    pub autosave_minutes: u32,
    pub autosave_keep: u32,
    // Control Surface
    pub control_surface: String,
    // Data
    pub dither_on: bool,
    pub dither_depth: f32,
    pub interpret_float_clip: bool,
    pub smooth_delete_ms: f32,
    pub smooth_edit_crossfade: bool,
    // Effects
    /// Use several processor cores: tracks render side by side in an export or mixdown, and
    /// stretching, pitch shifting and resampling work in parallel.
    pub fx_parallel: bool,
    /// How many cores at most (0: every core).
    pub cpu_threads: u32,
    /// Draw the window through the GPU's own interface (wgpu: Direct3D 12, Vulkan or Metal)
    /// instead of OpenGL. Read at start-up.
    pub gpu_renderer: bool,
    pub fx_default_mix: f32,
    pub plugin_scan_start: bool,
    /// VST3/CLAP editors open docked in the Plug-ins panel (off: in their own windows).
    pub dock_plugin_editors: bool,
    /// VST3 scan folders the person added (Blender-style folder stack, kept as paths).
    pub vst_scan_folders: Vec<PathBuf>,
    // Markers & Metadata
    pub marker_snap: bool,
    pub marker_name_prefix: String,
    // Media & Disk Cache
    pub save_peak_files: bool,
    pub temp_folder: String,
    pub cache_limit_gb: f32,
    // General: where new files and sessions are saved by default.
    /// 0 = a default location, 1 = where the first imported file is, 2 = where the last file was saved.
    pub default_save_mode: u8,
    /// The default save location when `default_save_mode == 0`; empty means the standard default.
    pub default_save_folder: String,
    // General: the undo history of each file.
    pub undo_steps: u32,
    // Multitrack
    pub default_track_height: f32,
    pub default_lane_height: f32,
    pub keyframe_size: f32,
    pub keyframe_hover_scale: f32,
    pub handle_size: f32,
    pub handle_line: f32,
    pub keyframe_selected_color: [u8; 3],
    pub keyframe_hit_radius: f32,
    pub smooth_automation: bool,
    pub warn_sesx_compat: bool,
    pub sesx_bake_tolerance_db: f32,
    pub pre_render_tracks: bool,
    /// Pre-render cache cap (MB) shared by every pre-rendered track. When a track's whole
    /// render fits its share, the whole session is rendered; otherwise a window follows the
    /// playhead.
    pub prerender_cap_mb: f32,
    /// MCP: AI assistants may connect (Preferences > Control Surface). Off until turned on.
    pub mcp_enabled: bool,
    /// The local port the MCP server listens on (127.0.0.1 only).
    pub mcp_port: u16,
    /// The secret every MCP request must carry (made when MCP is first turned on).
    pub mcp_token: String,
    /// 0 read only, 1 navigate & play, 2 edit, 3 full (also saving).
    pub mcp_level: u8,
    /// Changes wait for the person's Allow / Deny.
    pub mcp_confirm: bool,
    /// Most MCP tool calls a minute.
    pub mcp_rate_per_min: u32,
    /// Window > Console: every line is also written to a daily file in the Logs folder.
    pub log_to_file: bool,
    /// The snapping line's own colour (Preferences > Multitrack); `None`: the theme's.
    pub snap_line_color: Option<[u8; 3]>,
    /// Seconds a following pre-render keeps ready in front of the playhead.
    pub prerender_ahead_s: f32,
    /// Seconds a following pre-render keeps behind the playhead.
    pub prerender_behind_s: f32,
    /// The longest effect tail (reverb, delay) rendered after a track's last clip; the render
    /// stops earlier as soon as the tail has died away.
    pub prerender_max_tail_s: f32,
    /// Height of a track's Input and Output buttons (Preferences > Multitrack).
    pub track_io_button_height: f32,
    /// Width of the Multitrack editor's track headers (dragged at their right edge).
    pub track_header_w: f32,
    /// Distance in screen pixels within which a drag with Snapping on lands on a snap target
    /// (Preferences > Multitrack > Snapping distance).
    pub snapping_distance_px: f32,
    /// What a drag with Snapping on considers a target (the magnet menu in the Multitrack
    /// Tools window, and Preferences > Multitrack). "Snap to markers" lives with the marker
    /// settings and applies here too.
    pub snap_time_display: bool,
    pub snap_clip_starts: bool,
    pub snap_clip_ends: bool,
    pub snap_playhead: bool,
    pub snap_session_start: bool,
    // Multitrack Clips
    pub auto_crossfade: bool,
    pub default_crossfade_curve: u8,
    pub clip_fade_points_smooth: bool,
    pub clip_header_height: f32,
    pub play_overlap: bool,
    // Playback and Recording
    pub preroll_s: f32,
    pub postroll_s: f32,
    pub record_punch: bool,
    pub stop_at_end: bool,
    /// Every recorded take is written here as a WAV file the moment recording stops
    /// (empty = Documents/AudioCraft/Recordings).
    pub recordings_folder: String,
    // Spectral Displays
    pub spec_window: u8,
    pub spec_resolution: u32,
    pub spec_db_range: f32,
    pub spec_log_scale: bool,
    /// Older setting, no longer used (kept so saved preferences still load).
    pub spec_proportional_move: bool,
    /// Moving a spectral selection keeps its octaves instead of its Hz range (off by default:
    /// the selection keeps the range it covers, like the original).
    pub spec_move_keep_octaves: bool,
    pub pitch_resolution: u32,
    pub pitch_db_range: f32,
    pub pitch_min_hz: f32,
    pub pitch_max_hz: f32,
    // Time Display
    pub frames_per_second: f32,
    pub time_format: u8,
    // Video
    pub video_preview: bool,
    pub video_quality: u8,
    /// Picture size of the video preview: 0 = fit the panel, 1 = 720p, 2 = 1080p, 3 = native.
    pub video_resolution: u8,
    /// The FFmpeg Convert Unsupported Files runs (downloaded or the person's own; empty: none
    /// yet). AudioCraft itself never runs it: it reads through CraftLibs. (The decoder path of
    /// earlier versions is taken over.)
    #[serde(alias = "video_decoder_exe")]
    pub converter_ffmpeg: String,
    /// The converter writes sound as WAV (else FLAC).
    pub converter_wav: bool,
    /// The converter keeps only a video's sound (else it makes an MP4).
    pub converter_sound_only: bool,
    /// Where the converter writes (empty: beside the original).
    pub converter_folder: String,
    /// The converter skips a file whose new name is taken (else it adds a number).
    pub converter_skip_taken: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            audio_output: String::new(),
            audio_input: String::new(),
            extra_outputs: Vec::new(),
            extra_inputs: Vec::new(),
            shortcut_overrides: Vec::new(),
            shortcut_removed: Vec::new(),
            shortcut_sets: Vec::new(),
            shortcut_set: String::new(),
            midi_input: String::new(),
            midi_output: String::new(),
            show_tooltips: true,
            zoom_factor: 1.0,
            auto_scroll_mode: 0,
            return_on_stop: false,
            open_last_session: false,
            history_limit: 1000,
            brightness: 0.0,
            ui_scale: 1.0,
            saturation: 1.0,
            color_theme: 0,
            map_left: 1,
            map_right: 2,
            autosave_on: true,
            autosave_minutes: 5,
            autosave_keep: 10,
            control_surface: "None".into(),
            dither_on: true,
            dither_depth: 1.0,
            interpret_float_clip: false,
            smooth_delete_ms: 5.0,
            smooth_edit_crossfade: true,
            fx_parallel: true,
            cpu_threads: 0,
            gpu_renderer: false,
            fx_default_mix: 100.0,
            plugin_scan_start: true,
            dock_plugin_editors: true,
            vst_scan_folders: vec![],
            marker_snap: true,
            marker_name_prefix: "Marker".into(),
            save_peak_files: true,
            temp_folder: String::new(),
            cache_limit_gb: 10.0,
            undo_steps: 1000,
            default_save_mode: 0,
            default_save_folder: String::new(),
            default_track_height: 96.0,
            default_lane_height: 120.0,
            keyframe_size: 5.0,
            keyframe_hover_scale: 1.5,
            handle_size: 4.0,
            handle_line: 1.0,
            keyframe_selected_color: [64, 150, 255],
            keyframe_hit_radius: 6.0,
            smooth_automation: false,
            warn_sesx_compat: true,
            sesx_bake_tolerance_db: 0.25,
            pre_render_tracks: false,
            prerender_cap_mb: 1024.0,
            snap_line_color: None,
            mcp_enabled: false,
            mcp_port: 17_345,
            mcp_token: String::new(),
            mcp_level: 1,
            mcp_confirm: true,
            mcp_rate_per_min: 60,
            log_to_file: false,
            prerender_ahead_s: 30.0,
            prerender_behind_s: 10.0,
            prerender_max_tail_s: 30.0,
            track_io_button_height: 22.0,
            track_header_w: 222.0,
            snapping_distance_px: 7.0,
            snap_time_display: true,
            snap_clip_starts: true,
            snap_clip_ends: true,
            snap_playhead: true,
            snap_session_start: true,
            auto_crossfade: true,
            default_crossfade_curve: 0,
            clip_fade_points_smooth: true,
            clip_header_height: 15.0,
            play_overlap: false,
            preroll_s: 2.0,
            postroll_s: 2.0,
            record_punch: false,
            stop_at_end: true,
            recordings_folder: String::new(),
            spec_window: 0,
            spec_resolution: 2048,
            spec_db_range: 132.0,
            spec_log_scale: true,
            spec_proportional_move: true,
            spec_move_keep_octaves: false,
            pitch_resolution: 8192,
            pitch_db_range: 90.0,
            pitch_min_hz: 30.87,
            pitch_max_hz: 1760.0,
            frames_per_second: 30.0,
            time_format: 0,
            video_preview: true,
            video_quality: 1,
            video_resolution: 0,
            converter_ffmpeg: String::new(),
            converter_wav: false,
            converter_sound_only: false,
            converter_folder: String::new(),
            converter_skip_taken: false,
        }
    }
}

pub const SPEC_WINDOWS: [&str; 5] = [
    "Blackman-Harris",
    "Hann",
    "Hamming",
    "Blackman",
    "Rectangular",
];
pub const SPEC_RESOLUTIONS: [u32; 6] = [256, 512, 1024, 2048, 4096, 8192];
pub const PITCH_RESOLUTIONS: [u32; 4] = [2048, 4096, 8192, 16384];
pub const CROSSFADE_CURVES: [&str; 3] = ["Equal Power (balanced)", "Linear", "Logarithmic"];

impl Prefs {
    /// The folder every recording is saved to (the chosen one, or the default).
    pub fn recordings_dir(&self) -> PathBuf {
        if self.recordings_folder.trim().is_empty() {
            PathBuf::from(crate::dialogs::default_session_folder()).join("Recordings")
        } else {
            PathBuf::from(self.recordings_folder.trim())
        }
    }
    /// Keyframe square size for drawing, never too small to see or too big to aim between.
    pub fn key_size(&self) -> f32 {
        self.keyframe_size.clamp(2.0, 16.0)
    }
    pub fn handle_px(&self) -> f32 {
        self.handle_size.clamp(2.0, 14.0)
    }
    pub fn hit_radius(&self) -> f32 {
        self.keyframe_hit_radius
            .clamp(3.0, 16.0)
            .max(self.key_size() * 0.75)
    }
    pub fn selected_color(&self) -> egui::Color32 {
        let [r, g, b] = self.keyframe_selected_color;
        egui::Color32::from_rgb(r, g, b)
    }
}

/// Settings read deep inside the editors (undo history, new tracks), kept here so code without
/// access to the app's preferences follows them. Set by `set_live` at start-up and on OK.
static UNDO_LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(80);
static TRACK_HEIGHT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(96);
static IO_BUTTON_PX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(22);

/// Undo steps kept per file are also held to this much audio, so a long file can never fill
/// the memory with its history (the oldest steps go first; two always stay).
pub const UNDO_MEMORY_BUDGET: usize = 3 << 30;

static FPS_X100: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(3000);
static HISTORY_LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(100);
static LANE_HEIGHT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(120);
static PRE_RENDER_DEFAULT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static AUTO_CROSSFADE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static AUTO_SCROLL_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static DITHER_X100: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static CLIP_FLOAT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SMOOTH_MS_X10: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static FX_MIX_PCT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
static SMOOTH_FADE_POINTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static XFADE_CURVE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static PLAY_OVERLAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static SAVE_PEAKS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static CACHE_MB: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(10 * 1024);
static TEMP_FOLDER: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// Curves are drawn smoothly through fade points that have no handles of their own
/// (Preferences > Multitrack Clips > Smooth curves through fade points).
pub fn smooth_fade_points() -> bool {
    SMOOTH_FADE_POINTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// The shape of automatic crossfades: 0 equal power, 1 linear, 2 logarithmic
/// (Preferences > Multitrack Clips > Default crossfade curve).
pub fn crossfade_curve() -> u8 {
    XFADE_CURVE.load(std::sync::atomic::Ordering::Relaxed).min(2)
}

/// Clips under a later clip still sound (Preferences > Multitrack Clips > Play overlapped
/// portions of clips). Off: where a clip lies on top of another without a crossfade, only the
/// top one is heard.
pub fn play_overlap() -> bool {
    PLAY_OVERLAP.load(std::sync::atomic::Ordering::Relaxed)
}

/// Waveform peaks are kept in the media cache (Preferences > Media & Disk Cache).
pub fn save_peak_files() -> bool {
    #[cfg(test)]
    if let Some(on) = SAVE_PEAKS_TEST.with(|c| c.get()) {
        return on;
    }
    SAVE_PEAKS.load(std::sync::atomic::Ordering::Relaxed)
}

// A test's own "save waveform overviews", on its thread only (the setting is process-wide).
#[cfg(test)]
thread_local! {
    pub static SAVE_PEAKS_TEST: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// The media cache's size limit in bytes.
pub fn cache_limit_bytes() -> u64 {
    CACHE_MB.load(std::sync::atomic::Ordering::Relaxed) * 1024 * 1024
}

/// The folder for AudioCraft's temporary files and media cache (Preferences > Media & Disk
/// Cache > Temporary folder; the system's when none is chosen or it can't be used).
pub fn temp_dir() -> PathBuf {
    let chosen = TEMP_FOLDER.read().map(|s| s.trim().to_string()).unwrap_or_default();
    if !chosen.is_empty() && !cfg!(test) {
        let p = PathBuf::from(chosen);
        if std::fs::create_dir_all(&p).is_ok() {
            return p;
        }
    }
    std::env::temp_dir()
}

/// Dither added when audio is written at 8, 16 or 24 bits, in least-significant bits (0: off;
/// Preferences > Data).
pub fn dither_lsb() -> f32 {
    DITHER_X100.load(std::sync::atomic::Ordering::Relaxed) as f32 / 100.0
}

/// Clip 32-bit float files above 0 dBFS when they are opened (Preferences > Data).
pub fn clip_float_on_open() -> bool {
    #[cfg(test)]
    if let Some(on) = CLIP_FLOAT_TEST.with(|c| c.get()) {
        return on;
    }
    CLIP_FLOAT.load(std::sync::atomic::Ordering::Relaxed)
}

// A test's own "clip float files on open", on its thread only: the setting is process-wide, and
// other tests run beside it.
#[cfg(test)]
thread_local! {
    pub static CLIP_FLOAT_TEST: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Frames of crossfade at a delete or cut seam in the Waveform editor (0: a plain cut;
/// Preferences > Data > Smooth delete and cut boundaries).
pub fn smooth_delete_frames(rate: u32) -> usize {
    let ms = SMOOTH_MS_X10.load(std::sync::atomic::Ordering::Relaxed) as f64 / 10.0;
    (ms / 1000.0 * rate as f64).round() as usize
}

/// The mix (0..=1) a newly added effect starts with (Preferences > Effects).
pub fn fx_default_mix() -> f32 {
    FX_MIX_PCT.load(std::sync::atomic::Ordering::Relaxed).min(100) as f32 / 100.0
}

/// How many undo steps a multitrack session keeps (Preferences > Memory > History limit).
pub fn history_limit() -> usize {
    HISTORY_LIMIT.load(std::sync::atomic::Ordering::Relaxed).clamp(2, 100_000)
}

/// Height of a new track's automation lane (Preferences > Multitrack > Automation lane height).
pub fn lane_height() -> f32 {
    LANE_HEIGHT.load(std::sync::atomic::Ordering::Relaxed) as f32
}

/// New tracks start with Pre-render on (Preferences > Multitrack).
pub fn pre_render_default() -> bool {
    PRE_RENDER_DEFAULT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Overlapping clips get an automatic crossfade (Preferences > Multitrack Clips).
pub fn auto_crossfade() -> bool {
    AUTO_CROSSFADE.load(std::sync::atomic::Ordering::Relaxed)
}

/// The preferences that change how clips sound together (automatic crossfades, their curve,
/// overlapped portions, smooth fade points), as one number: a pre-render made under other
/// settings is stale.
pub fn mix_prefs_stamp() -> u64 {
    (auto_crossfade() as u64)
        | (play_overlap() as u64) << 1
        | (smooth_fade_points() as u64) << 2
        | (crossfade_curve() as u64) << 3
}

/// How the view follows playback (Preferences > General): 0 page by page, 1 centred, 2 off.
pub fn auto_scroll_mode() -> u8 {
    AUTO_SCROLL_MODE.load(std::sync::atomic::Ordering::Relaxed).min(2)
}

/// Where the view should move so the playhead stays in sight while playing, or `None` to
/// leave it: page by page (a new page when the playhead leaves the view), centred (the
/// playhead held in the middle once it passes it), or never. `max_start`, when known, is the
/// furthest the view may start (a file's end minus the view's width).
pub fn follow_view(view: (f64, f64), cursor: f64, max_start: Option<f64>, mode: u8) -> Option<(f64, f64)> {
    let w = view.1 - view.0;
    if w.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let clamp = |a: f64| {
        let a = a.max(0.0);
        match max_start {
            Some(m) => a.min(m.max(0.0)),
            None => a,
        }
    };
    match mode {
        2 => None,
        1 => {
            let mid = view.0 + w * 0.5;
            if cursor > mid + 1e-9 || cursor < view.0 {
                let a = clamp(cursor - w * 0.5);
                ((a - view.0).abs() > 1e-9).then_some((a, a + w))
            } else {
                None
            }
        }
        _ => {
            if cursor > view.1 || cursor < view.0 {
                let a = clamp(cursor);
                Some((a, a + w))
            } else {
                None
            }
        }
    }
}

pub fn set_live(p: &Prefs) {
    use std::sync::atomic::Ordering::Relaxed;
    crate::plugins::set_wanted_folders(&p.vst_scan_folders);
    UNDO_LIMIT.store(p.undo_steps.clamp(1, 100_000) as usize, Relaxed);
    TRACK_HEIGHT.store(p.default_track_height.clamp(40.0, 400.0) as u32, Relaxed);
    let io = if p.track_io_button_height.is_finite() {
        p.track_io_button_height.clamp(14.0, 40.0)
    } else {
        22.0
    };
    IO_BUTTON_PX.store((io * 10.0).round() as u32, Relaxed);
    let fps = if p.frames_per_second.is_finite() {
        p.frames_per_second.clamp(1.0, 120.0)
    } else {
        30.0
    };
    FPS_X100.store((fps * 100.0).round() as u32, Relaxed);
    HISTORY_LIMIT.store(p.history_limit.clamp(2, 100_000) as usize, Relaxed);
    let lane = if p.default_lane_height.is_finite() {
        p.default_lane_height.clamp(40.0, 400.0)
    } else {
        120.0
    };
    LANE_HEIGHT.store(lane.round() as u32, Relaxed);
    PRE_RENDER_DEFAULT.store(p.pre_render_tracks, Relaxed);
    AUTO_CROSSFADE.store(p.auto_crossfade, Relaxed);
    AUTO_SCROLL_MODE.store(p.auto_scroll_mode.min(2), Relaxed);
    let dither = if p.dither_on && p.dither_depth.is_finite() {
        (p.dither_depth.clamp(0.0, 4.0) * 100.0).round() as u32
    } else {
        0
    };
    DITHER_X100.store(dither, Relaxed);
    CLIP_FLOAT.store(p.interpret_float_clip, Relaxed);
    let smooth = if p.smooth_edit_crossfade && p.smooth_delete_ms.is_finite() {
        (p.smooth_delete_ms.clamp(0.0, 200.0) * 10.0).round() as u32
    } else {
        0
    };
    SMOOTH_MS_X10.store(smooth, Relaxed);
    let mix = if p.fx_default_mix.is_finite() {
        p.fx_default_mix.clamp(0.0, 100.0).round() as u32
    } else {
        100
    };
    FX_MIX_PCT.store(mix, Relaxed);
    SMOOTH_FADE_POINTS.store(p.clip_fade_points_smooth, Relaxed);
    XFADE_CURVE.store(p.default_crossfade_curve.min(2), Relaxed);
    PLAY_OVERLAP.store(p.play_overlap, Relaxed);
    SAVE_PEAKS.store(p.save_peak_files, Relaxed);
    let gb = if p.cache_limit_gb.is_finite() {
        p.cache_limit_gb.clamp(0.1, 1000.0)
    } else {
        10.0
    };
    CACHE_MB.store((gb * 1024.0) as u64, Relaxed);
    if let Ok(mut t) = TEMP_FOLDER.write() {
        *t = p.temp_folder.clone();
    }
}

/// Frames per second of the SMPTE time display (Preferences > Time Display).
pub fn fps() -> f64 {
    FPS_X100.load(std::sync::atomic::Ordering::Relaxed) as f64 / 100.0
}

/// How many undo steps each file keeps (Preferences > Memory > Undo steps).
pub fn undo_limit() -> usize {
    UNDO_LIMIT.load(std::sync::atomic::Ordering::Relaxed).max(1)
}

/// Height of a new track (Preferences > Multitrack > Default track height).
pub fn track_height() -> f32 {
    TRACK_HEIGHT.load(std::sync::atomic::Ordering::Relaxed) as f32
}

/// Height of the Input and Output buttons in a fresh track's header.
pub fn io_button_height() -> f32 {
    IO_BUTTON_PX.load(std::sync::atomic::Ordering::Relaxed) as f32 / 10.0
}

impl Prefs {
    /// The snapping distance in screen pixels within which a drag with Snapping on lands on
    /// a snap target (Preferences > Multitrack > Snapping distance).
    pub fn snapping_distance(&self) -> f32 {
        if self.snapping_distance_px.is_finite() {
            self.snapping_distance_px.clamp(0.0, 100.0)
        } else {
            7.0
        }
    }
}

impl Prefs {
    /// The name of the next marker: "<prefix> NN" (Preferences > Markers & Metadata).
    pub fn marker_name(&self, n: usize) -> String {
        let p = self.marker_name_prefix.trim();
        format!("{} {n:02}", if p.is_empty() { "Marker" } else { p })
    }
}

/// Tests only, once a run: the per-run folders earlier test runs left in the temporary folder
/// (`audiocraft-test-config-<pid>`, `audiocraft-no-plugins-<pid>`, `audiocraft-t-...`, `ac-review-...`) are
/// removed when a day old, never one of a run that may still be going (REVIEW item 172).
pub fn sweep_old_test_folders() {
    if !cfg!(test) {
        return;
    }
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        let day = std::time::Duration::from_secs(24 * 3600);
        sweep_test_folders_in(&std::env::temp_dir(), &std::process::id().to_string(), day);
    });
}

/// The names the tests give their folders in the temporary folder (each followed by a test name
/// and a process id). A folder a failed test left behind is removed by a later run only when its
/// name is here: most were missing, so every failing run left its folder (ISSUES #466).
#[cfg(test)]
const TEST_FOLDER_PREFIXES: &[&str] = &[
    "audiocraft-test-config-", "audiocraft-no-plugins-", "audiocraft-t-", "audiocraft-test-shot-", "audiocraft-atomic-",
    "audiocraft-codec-", "audiocraft-files-drop-test-", "audiocraft-folder-test-", "audiocraft-import-test-", "audiocraft-item15-",
    "audiocraft-item98-", "audiocraft-lossy-export-", "audiocraft-sesx-bad-", "audiocraft-video-taken-", "audiocraft-video-window-",
    "audiocraft-windrop-", "audiocraft_takes_", "audiocraft_settings_", "ac_export_bg_", "ac_save_bg_",
    "ac-review-", "ac-rules-", "ac-issue", "ac-test-data-", "ac-test-media-cache-", "ac-conv-", "ac-real-ffmpeg-", "ac-video-",
    "ac-forget-", "ac-instance-", "ac-lib-", "ac-autosave-", "ac-batch-bg-", "ac-compat-esc-", "ac-dither-", "ac-gone-",
    "ac-handover-", "ac-multi-", "ac-peaks-", "ac-recent-", "ac-relink-", "ac-rollback-", "ac-same-disk-", "ac-save-",
    "ac-savename-", "ac-sesx-", "ac-swap-media-", "ac-unreadable-", "ac-wav-load-", "ac-fifth-", "ac-sixth-", "ac-seventh-",
    "ac-eighth-", "ac-ninth-", "ac-tenth-", "ac-eleventh-", "ac-twelfth-", "ac-thirteenth-",
];

/// Remove the folders in `base` that tests made (`TEST_FOLDER_PREFIXES`), last changed more than
/// `older` ago, and not this run's (`me`, its process id): files and other names are left alone.
#[cfg(test)]
pub fn sweep_test_folders_in(base: &Path, me: &str, older: std::time::Duration) {
    let Ok(rd) = std::fs::read_dir(base) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let ours = TEST_FOLDER_PREFIXES.iter().any(|p| name.starts_with(p));
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age >= older);
        // this run's: one of the name's digit groups is its process id, whole (a name that only
        // contained it, as `-4000000001` contains 40000, was kept for ever; ISSUES #780)
        let mine = name.split(|c: char| !c.is_ascii_digit()).any(|g| g == me);
        if ours && old && !mine && e.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

#[cfg(not(test))]
fn sweep_test_folders_in(_: &Path, _: &str, _: std::time::Duration) {}

/// AudioCraft's settings folder (preferences, workspaces, recent files): `%APPDATA%\AudioCraft`
/// or `~/.config/AudioCraft`. Tests get a private temporary folder, so they never read or
/// change the person's own settings.
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(test) {
        sweep_old_test_folders();
        return Some(
            std::env::temp_dir().join(format!("audiocraft-test-config-{}", std::process::id())),
        );
    }
    config_dir_from(&|k| std::env::var_os(k))
}

/// `config_dir` with the environment given (the tests give their own). Only an absolute
/// `APPDATA` or `HOME` counts: a relative one put the settings and `instance.json` (its token
/// and proof) in the working folder, perhaps a shared one (ISSUES #508).
pub fn config_dir_from(env: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let abs = |k: &str| env(k).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = abs("APPDATA").or_else(|| abs("HOME").map(|h| h.join(".config")))?;
    Some(base.join("AudioCraft"))
}

pub fn path() -> Option<PathBuf> {
    Some(config_dir()?.join("preferences.json"))
}

/// A settings file's text for loading (REVIEW item 220). Missing: None (a first start). Not
/// UTF-8 (an ANSI hand edit): read lossily, with the file kept beside it as `.json.bad` first.
/// Not readable at all (a virus scanner's lock): None, and `unread` is set so no save writes
/// defaults over a file that was never read.
pub fn read_settings_file(p: &Path, unread: &std::sync::atomic::AtomicBool) -> Option<String> {
    match std::fs::read(p) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(t) => Some(t),
            Err(e) => {
                let bytes = e.into_bytes();
                let _ = crate::audio::write_private(&p.with_extension("json.bad"), &bytes);
                Some(String::from_utf8_lossy(&bytes).into_owned())
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => {
            unread.store(true, std::sync::atomic::Ordering::Relaxed);
            None
        }
    }
}

/// The preferences file could not be read this run: it is never written over.
pub static PREFS_UNREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn load() -> Prefs {
    if cfg!(test) {
        return Prefs::default();
    }
    let Some(p) = path() else { return Prefs::default() };
    load_from(&p, &PREFS_UNREAD)
}

/// `load` from the settings file `p` (the tests give their own).
pub(crate) fn load_from(p: &Path, unread: &std::sync::atomic::AtomicBool) -> Prefs {
    let Some(text) = read_settings_file(p, unread) else { return Prefs::default() };
    let (prefs, bad) = parse_lenient(&text);
    if !bad.is_empty() {
        // the file as it was is kept beside it before any save writes over the bad fields
        keep_original(p, &text);
    }
    prefs
}

/// Keep the settings file `p` as it is on disk beside it (`.json.bad`): its own bytes, never
/// the text read from them, which replaced bytes that were no UTF-8 (ISSUES #562).
pub(crate) fn keep_original(p: &Path, text: &str) {
    let bytes = std::fs::read(p).unwrap_or_else(|_| text.as_bytes().to_vec());
    let _ = crate::audio::write_private(&p.with_extension("json.bad"), &bytes);
}

/// Preferences from `text`, field by field (REVIEW item 150): a field this build can't read
/// (its type changed between versions, a hand edit) gets its default, and every other field is
/// kept. Returns the names of the fields left at their default.
pub fn parse_lenient(text: &str) -> (Prefs, Vec<String>) {
    if let Ok(p) = serde_json::from_str::<Prefs>(text) {
        return (p, vec![]);
    }
    let Ok(serde_json::Value::Object(file)) = serde_json::from_str::<serde_json::Value>(text) else {
        return (Prefs::default(), vec!["(the whole file)".into()]);
    };
    let Ok(serde_json::Value::Object(mut merged)) = serde_json::to_value(Prefs::default()) else {
        return (Prefs::default(), vec!["(the whole file)".into()]);
    };
    let base = merged.clone();
    let mut bad = vec![];
    let fits = |k: &str, v: &serde_json::Value| {
        let mut one = base.clone();
        one.insert(k.to_string(), v.clone());
        serde_json::from_value::<Prefs>(serde_json::Value::Object(one)).is_ok()
    };
    for (k, v) in file {
        // the old name of the FFmpeg path: under it, it clashed with the default's
        // `converter_ffmpeg` and was dropped (ISSUES #724)
        let k = if k == "video_decoder_exe" { "converter_ffmpeg".to_string() } else { k };
        if fits(&k, &v) {
            merged.insert(k, v);
        } else if let serde_json::Value::Object(entries) = &v {
            // a map (the shortcuts, say) with one bad entry keeps every other entry, never the
            // whole map reset (REVIEW item 220)
            let mut kept = serde_json::Map::new();
            for (ek, ev) in entries {
                let mut trial = kept.clone();
                trial.insert(ek.clone(), ev.clone());
                if fits(&k, &serde_json::Value::Object(trial.clone())) {
                    kept = trial;
                } else {
                    bad.push(format!("{k}.{ek}"));
                }
            }
            if fits(&k, &serde_json::Value::Object(kept.clone())) {
                merged.insert(k, serde_json::Value::Object(kept));
            } else {
                bad.push(k);
            }
        } else if let serde_json::Value::Array(items) = &v {
            // a list (the shortcut overrides, say): the same, item by item
            let mut kept: Vec<serde_json::Value> = vec![];
            for (i, it) in items.iter().enumerate() {
                let mut trial = kept.clone();
                trial.push(it.clone());
                if fits(&k, &serde_json::Value::Array(trial.clone())) {
                    kept = trial;
                } else {
                    bad.push(format!("{k}[{i}]"));
                }
            }
            if fits(&k, &serde_json::Value::Array(kept.clone())) {
                merged.insert(k, serde_json::Value::Array(kept));
            } else {
                bad.push(k);
            }
        } else {
            bad.push(k);
        }
    }
    let p = serde_json::from_value(serde_json::Value::Object(merged)).unwrap_or_default();
    (p, bad)
}

/// The names of the settings that differ between `a` and `b` (as saved: serde field names).
pub fn changed_fields(a: &Prefs, b: &Prefs) -> Vec<String> {
    let (Ok(serde_json::Value::Object(a)), Ok(serde_json::Value::Object(b))) = (serde_json::to_value(a), serde_json::to_value(b)) else {
        return vec![];
    };
    b.iter().filter(|(k, v)| a.get(*k) != Some(*v)).map(|(k, _)| k.clone()).collect()
}

/// `into` with the settings named in `fields` taken from `from`.
pub fn take_fields(into: &mut Prefs, from: &Prefs, fields: &[String]) {
    let (Ok(serde_json::Value::Object(mut to)), Ok(serde_json::Value::Object(src))) = (serde_json::to_value(&*into), serde_json::to_value(from)) else {
        return;
    };
    for f in fields {
        if let Some(v) = src.get(f) {
            to.insert(f.clone(), v.clone());
        }
    }
    if let Ok(p) = serde_json::from_value::<Prefs>(serde_json::Value::Object(to)) {
        *into = p;
    }
}

#[cfg(test)]
thread_local! {
    /// What `save` would have written last on this thread (the tests write no file).
    pub static LAST_SAVED: std::cell::RefCell<Option<Prefs>> = const { std::cell::RefCell::new(None) };
}

pub fn save(p: &Prefs) {
    #[cfg(test)]
    LAST_SAVED.with(|l| *l.borrow_mut() = Some(p.clone()));
    if cfg!(test) || PREFS_UNREAD.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    if let (Some(path), Ok(s)) = (path(), serde_json::to_string_pretty(p)) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = crate::audio::write_private(&path, s.as_bytes());
    }
}

#[cfg(test)]
mod tests {

    /// No FFmpeg is set up until the person asks for one; the converter writes FLAC beside the
    /// original and adds a number to a taken name; the decoder path of earlier versions is kept
    /// as the converter's.
    #[test]
    fn converter_defaults_and_the_old_decoder_path() {
        let p = Prefs::default();
        assert!(p.converter_ffmpeg.is_empty() && p.converter_folder.is_empty());
        assert!(!p.converter_wav && !p.converter_sound_only && !p.converter_skip_taken);
        let old: Prefs = serde_json::from_str(r#"{"video_decoder_exe": "C:/tools/ffmpeg.exe", "video_decoder_folder": "D:/x"}"#).expect("an old file reads");
        assert_eq!(old.converter_ffmpeg, "C:/tools/ffmpeg.exe");
    }
    use super::*;

    #[test]
    fn preference_menu_matches_the_reference_categories() {
        assert_eq!(
            CATEGORIES,
            [
                "General",
                "Appearance",
                "Audio Channel Mapping",
                "Audio Hardware",
                "Auto Save",
                "Control Surface",
                "Data",
                "Effects",
                "Markers & Metadata",
                "Media & Disk Cache",
                "Memory",
                "Multitrack",
                "Multitrack Clips",
                "Playback and Recording",
                "Spectral Displays",
                "Time Display",
                "Video",
            ]
        );
    }

    #[test]
    fn partial_or_odd_preference_files_still_load() {
        let p: Prefs = serde_json::from_str("{\"keyframe_size\": 9.0, \"nonsense\": 1}").unwrap();
        assert_eq!(p.keyframe_size, 9.0);
        assert!(p.warn_sesx_compat);
        let p: Prefs = serde_json::from_str("{\"keyframe_size\": -50.0}").unwrap();
        assert!(p.key_size() >= 2.0);
    }

}
