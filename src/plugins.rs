//! Bridge to the vendored SoundCraft plug-in layer (ArtCraft, MIT OR Apache-2.0):
//! SoundCraft's built-in effects (`soundcraft_dsp`) and third-party CLAP/VST3 plug-ins
//! (`soundcraft_clap_host`, `soundcraft_vst3_host`) all share one `Plugin` trait.
//!
//! Instances are created on the UI thread (VST3 requires it). The audio thread only processes.

use crate::dsp::{Effect, Processor};
use soundcraft_dsp::{Category, ParamInfo, Plugin, PluginInfo, Unit};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set once a hosted (CLAP/VST3) binary has been loaded into this process.
static HOSTED_LOADED: AtomicBool = AtomicBool::new(false);

/// Hosting of third-party plug-ins is off in tests (they must never load the machine's real
/// plug-ins) and when `AUDIOCRAFT_NO_PLUGIN_SCAN=1` is set.
pub fn hosting_disabled() -> bool {
    static D: OnceLock<bool> = OnceLock::new();
    *D.get_or_init(|| {
        cfg!(test)
            || std::env::var("AUDIOCRAFT_NO_PLUGIN_SCAN")
                .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false)
    })
}

/// The folders to scan instead of the standard CLAP/VST3 folders: `AUDIOCRAFT_PLUGIN_PATH`
/// (a PATH-style list), or an empty private folder in tests. `None` means the standard folders.
pub fn search_override() -> Option<Vec<PathBuf>> {
    if cfg!(test) {
        let d = std::env::temp_dir().join(format!("audiocraft-no-plugins-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        return Some(vec![d]);
    }
    let v = std::env::var_os("AUDIOCRAFT_PLUGIN_PATH")?;
    Some(
        std::env::split_paths(&v)
            .filter(|p| !p.as_os_str().is_empty())
            .collect(),
    )
}

/// Apply the search-folder policy to both hosts (once per process).
pub fn configure() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        if let Some(dirs) = search_override() {
            soundcraft_clap_host::set_search_paths(Some(dirs.clone()));
            soundcraft_vst3_host::set_search_paths(Some(dirs));
        }
        // the folders the person added in the Plug-in Manager: searched by the next scan, not
        // scanned now (the first plug-in used would otherwise load every VST3; REVIEW item 129);
        // the app's own copy of the preferences when it gave one
        let wanted = crate::console::lock(wanted_folders())
            .clone();
        register_folders(&wanted.unwrap_or_else(|| crate::prefs::load().vst_scan_folders));
    });
}

/// The user-added VST3 folders from the app's preferences (`prefs::set_live`).
fn wanted_folders() -> &'static std::sync::Mutex<Option<Vec<PathBuf>>> {
    static W: OnceLock<std::sync::Mutex<Option<Vec<PathBuf>>>> = OnceLock::new();
    W.get_or_init(|| std::sync::Mutex::new(None))
}

/// The app's preferences hold these user-added VST3 folders (used when hosting starts; changes
/// while it runs go through `set_scan_folds`).
pub fn set_wanted_folders(dirs: &[PathBuf]) {
    *crate::console::lock(wanted_folders()) = Some(dirs.to_vec());
}

/// Make `dirs` the user-added VST3 folders without scanning anything: the next scan (the
/// Plug-in Manager's Scan or Rescan) searches them.
pub fn register_folders(dirs: &[PathBuf]) {
    let mut g = crate::console::lock(user_folders());
    g.0 = dirs.to_vec();
    g.1.retain(|d| !dirs.contains(d));
    drop(g);
    soundcraft_vst3_host::set_user_dirs(dirs.to_vec());
}

/// The user-added VST3 folders now in effect, and the ones removed during this run (their
/// plug-ins are hidden from the lists until the next start, when they are no longer scanned).
fn user_folders() -> &'static std::sync::Mutex<(Vec<PathBuf>, Vec<PathBuf>)> {
    static F: OnceLock<std::sync::Mutex<(Vec<PathBuf>, Vec<PathBuf>)>> = OnceLock::new();
    F.get_or_init(|| std::sync::Mutex::new((vec![], vec![])))
}

/// What changed between the folders in effect and the wanted ones: (added, removed).
pub fn folder_changes(old: &[PathBuf], new: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut added: Vec<PathBuf> = vec![];
    for d in new {
        if !old.contains(d) && !added.contains(d) {
            added.push(d.clone());
        }
    }
    let removed = old.iter().filter(|d| !new.contains(d)).cloned().collect();
    (added, removed)
}

/// Point VST3 scanning at the given user-added folders: they are scanned in addition to the
/// standard folders. Only `add_search_dir` (part of every version of the VST3 host) is used,
/// so this builds against the original SoundCraft host as well as the vendored one.
pub fn set_scan_folds(dirs: &[PathBuf]) {
    if !hosting_disabled() {
        // the search policy (and the folders in effect) first
        configure();
    }
    let mut g = crate::console::lock(user_folders());
    let (added, removed) = folder_changes(&g.0, dirs);
    if added.is_empty() && removed.is_empty() {
        return;
    }
    g.1.retain(|d| !added.contains(d));
    g.1.extend(removed);
    g.0 = dirs.to_vec();
    drop(g);
    if hosting_disabled() || added.is_empty() {
        return;
    }
    // the standard folders first (a plain add would otherwise start the list with only the
    // new folder), then each new folder is scanned and merged in
    let _ = soundcraft_vst3_host::scan();
    for d in &added {
        soundcraft_vst3_host::add_search_dir(d);
    }
}

/// The folders VST3 plug-ins load from now: `AUDIOCRAFT_PLUGIN_PATH`'s (or the standard ones)
/// and the folders the person added in the Plug-in Manager.
fn vst3_folders_in_use() -> Vec<PathBuf> {
    let mut v = search_override().unwrap_or_else(soundcraft_vst3_host::scan::default_search_paths);
    v.extend(
        crate::console::lock(user_folders())
            .0
            .iter()
            .cloned(),
    );
    v
}

/// Whether a bundle the saved list remembers may load without a scan: it lies inside one of
/// `folders` (no `..` leading out; letter case ignored on Windows, as its file system does).
pub(crate) fn may_load_listed(path: &std::path::Path, folders: &[PathBuf]) -> bool {
    use std::path::Component;
    let parts = |p: &std::path::Path| -> Vec<String> {
        p.components()
            .filter(|c| !matches!(c, Component::CurDir))
            .map(|c| {
                let s = c.as_os_str().to_string_lossy().into_owned();
                if cfg!(windows) { s.to_lowercase() } else { s }
            })
            .collect()
    };
    if path.components().any(|c| matches!(c, Component::ParentDir)) || !path.is_absolute() {
        return false;
    }
    let p = parts(path);
    folders.iter().filter(|d| d.is_absolute()).any(|d| {
        let d = parts(d);
        !d.is_empty() && p.len() > d.len() && p[..d.len()] == d[..]
    })
}

/// Whether a VST3 bundle lives in a folder the person removed during this run.
fn in_removed_folder(path: &std::path::Path) -> bool {
    let g = crate::console::lock(user_folders());
    g.1.iter().any(|d| path.starts_with(d)) && !g.0.iter().any(|d| path.starts_with(d))
}

/// True once a hosted plug-in binary was loaded into this process.
pub fn hosted_loaded() -> bool {
    HOSTED_LOADED.load(Ordering::Acquire)
}

/// Gate every call that may load a plug-in binary.
fn allow_hosting() -> Result<(), String> {
    if hosting_disabled() {
        return Err(
            "plug-in scanning is disabled (AUDIOCRAFT_NO_PLUGIN_SCAN or a test run)".into(),
        );
    }
    configure();
    HOSTED_LOADED.store(true, Ordering::Release);
    Ok(())
}

/// Orderly shutdown on the main thread, after every plug-in instance has been dropped (each
/// instance's Drop already calls `terminate()` on its component and controller): release the
/// VST3 factories and run each module's exit (`ExitDll`) while the process is still fully alive,
/// instead of from an exit handler. Plug-in libraries are never unloaded (never FreeLibrary).
pub fn shutdown_hosting() {
    if hosted_loaded() {
        soundcraft_vst3_host::shutdown();
    }
}

/// After `shutdown_hosting`, when plug-in binaries were loaded: end AudioCraft's own process
/// at once, so the system does not run the plug-ins' DLL detach code or C++ static destructors
/// on the way out (some deadlock there). Every file save is already atomic and synced, so
/// nothing is pending. Not used when no plug-in was ever loaded.
pub fn finish_without_teardown() -> ! {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut core::ffi::c_void;
            fn TerminateProcess(process: *mut core::ffi::c_void, exit_code: u32) -> i32;
        }
        // SAFETY: Win32 calls on this process's own pseudo-handle; does not return on success.
        unsafe {
            TerminateProcess(GetCurrentProcess(), 0);
        }
    }
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn _exit(code: i32) -> !;
        }
        // SAFETY: `_exit` ends this process immediately without running exit handlers.
        unsafe { _exit(0) }
    }
    #[allow(unreachable_code)]
    std::process::exit(0)
}

/// One plug-in that can be inserted into a rack.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginEntry {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub format: &'static str,
    pub category: &'static str,
}

fn cat_name(c: Category) -> &'static str {
    match c {
        Category::Eq => "Filter and EQ",
        Category::Dynamics => "Amplitude and Compression",
        Category::PitchShift => "Time and Pitch",
        Category::Reverb => "Reverb",
        Category::Delay => "Delay and Echo",
        Category::Modulation => "Modulation",
        Category::Harmonic => "Special",
        Category::Dither => "Special",
        Category::Instrument => "Instrument",
        Category::Other => "Special",
    }
}

pub fn is_hosted(id: &str) -> bool {
    id.starts_with("clap:") || id.starts_with("vst3:")
}

/// The built-in realtime effects: craft-libs' (craft-audio-dsp), then the SoundCraft ones that
/// have no craft-libs counterpart (instruments and generators excluded).
pub fn builtin_list() -> Vec<PluginEntry> {
    let craft = crate::craftfx::list().map(|i| PluginEntry {
        id: i.id.to_string(),
        name: i.name.to_string(),
        vendor: "craft-libs".into(),
        format: "Built-in",
        category: cat_name(i.category),
    });
    let soundcraft = soundcraft_dsp::plugins()
        .iter()
        .filter(|i| {
            !i.is_instrument && !soundcraft_dsp::is_generator(i.id) && crate::craftfx::migrate(i.id).is_none()
        })
        .map(|i| PluginEntry {
            id: i.id.to_string(),
            name: i.name.to_string(),
            vendor: "SoundCraft".into(),
            format: "Built-in",
            category: cat_name(i.category),
        });
    craft.chain(soundcraft).collect()
}

/// Scan the standard CLAP and VST3 folders (loads plug-in binaries' entry points; no instances).
pub fn scan_hosted(rescan: bool) -> Vec<PluginEntry> {
    let mut v = vec![];
    if allow_hosting().is_err() {
        return v;
    }
    let clap = if rescan {
        soundcraft_clap_host::rescan()
    } else {
        soundcraft_clap_host::scan()
    };
    for d in clap.into_iter().filter(|d| !d.is_instrument) {
        v.push(PluginEntry {
            id: d.id,
            name: d.name,
            vendor: d.vendor,
            format: "CLAP",
            category: cat_name(d.category),
        });
    }
    let vst = if rescan {
        soundcraft_vst3_host::rescan()
    } else {
        soundcraft_vst3_host::scan()
    };
    let mut places: Vec<(String, PathBuf)> = vec![];
    for d in vst
        .into_iter()
        .filter(|d| !d.is_instrument && !in_removed_folder(&d.path))
    {
        places.push((d.id.clone(), d.path.clone()));
        v.push(PluginEntry {
            id: d.id,
            name: d.name,
            vendor: d.vendor,
            format: "VST3",
            category: cat_name(d.category),
        });
    }
    v.sort_by(|a, b| {
        a.format
            .cmp(b.format)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    save_list(&v, &places);
    v
}

/// The plug-in list from the last scan, kept beside the preferences: AudioCraft shows it at
/// start-up without loading any plug-in (loading every plug-in made opening and closing the
/// app slow); a plug-in itself loads only when it is used.
fn list_path() -> Option<std::path::PathBuf> {
    Some(crate::prefs::config_dir()?.join("plugin-list.json"))
}

fn save_list(v: &[PluginEntry], places: &[(String, PathBuf)]) {
    if cfg!(test) {
        return;
    }
    let Some(p) = list_path() else { return };
    let rows = list_rows(v, places);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = crate::audio::write_atomic(&p, serde_json::Value::Array(rows).to_string().as_bytes());
}

/// The saved list's rows; a VST3 row keeps its bundle's path, so using it later loads only that
/// bundle (REVIEW item 129).
pub fn list_rows(v: &[PluginEntry], places: &[(String, PathBuf)]) -> Vec<serde_json::Value> {
    v.iter()
        .map(|e| {
            let mut row = serde_json::json!({"id": e.id, "name": e.name, "vendor": e.vendor,
                "format": e.format, "category": e.category});
            if let Some((_, p)) = places.iter().find(|(id, _)| *id == e.id)
                && let Some(o) = row.as_object_mut()
            {
                o.insert("path".into(), serde_json::Value::String(p.to_string_lossy().into_owned()));
            }
            row
        })
        .collect()
}

/// Where the saved list `txt` says the VST3 plug-in `id` lives (None: not listed, no path, or
/// not a VST3).
pub fn listed_path(txt: &str, id: &str) -> Option<PathBuf> {
    if !id.starts_with("vst3:") {
        return None;
    }
    let rows: Vec<serde_json::Value> = serde_json::from_str(txt).ok()?;
    let row = rows.iter().find(|r| r.get("id").and_then(|x| x.as_str()) == Some(id))?;
    let p = row.get("path")?.as_str()?;
    (!p.is_empty()).then(|| PathBuf::from(p))
}

/// Before a VST3 plug-in is first used: when nothing was scanned yet, read only its own bundle
/// (where the saved list says it lives) and tell the host, so no full scan runs (REVIEW item
/// 129). Anything missing or moved falls back to the scan.
fn locate_vst3(id: &str) {
    if soundcraft_vst3_host::findable(id) || soundcraft_vst3_host::is_scanned() {
        return;
    }
    let Some(txt) = list_path().and_then(|p| std::fs::read_to_string(p).ok()) else { return };
    let Some(path) = listed_path(&txt, id) else { return };
    // only from a folder in use now: one kept out by AUDIOCRAFT_PLUGIN_PATH, or removed in an
    // earlier run, is left to the scan (which no longer looks there; ISSUES #360)
    if in_removed_folder(&path) || !may_load_listed(&path, &vst3_folders_in_use()) {
        return;
    }
    if let Ok(ds) = soundcraft_vst3_host::load_bundle(&path) {
        soundcraft_vst3_host::remember(ds);
    }
}

/// The plug-in list saved by the last scan (no plug-in is loaded to read it).
pub fn saved_list() -> Option<Vec<PluginEntry>> {
    if hosting_disabled() {
        return None;
    }
    let txt = std::fs::read_to_string(list_path()?).ok()?;
    let rows: Vec<serde_json::Value> = serde_json::from_str(&txt).ok()?;
    let fixed = |s: &str, known: &[&'static str], fallback: &'static str| -> &'static str {
        known.iter().find(|k| **k == s).copied().unwrap_or(fallback)
    };
    const FORMATS: &[&str] = &["CLAP", "VST3"];
    const CATS: &[&str] = &[
        "Filter and EQ",
        "Amplitude and Compression",
        "Time and Pitch",
        "Reverb",
        "Delay and Echo",
        "Modulation",
        "Special",
        "Instrument",
    ];
    let v: Vec<PluginEntry> = rows
        .iter()
        .filter_map(|r| {
            let id = r.get("id")?.as_str()?.to_string();
            is_hosted(&id).then(|| PluginEntry {
                name: r.get("name").and_then(|x| x.as_str()).unwrap_or(&id).to_string(),
                vendor: r.get("vendor").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                format: fixed(r.get("format").and_then(|x| x.as_str()).unwrap_or(""), FORMATS, "VST3"),
                category: fixed(r.get("category").and_then(|x| x.as_str()).unwrap_or(""), CATS, "Special"),
                id,
            })
        })
        .collect();
    Some(v)
}

#[cfg(test)]
type MakePlugin = fn() -> Box<dyn Plugin>;

#[cfg(test)]
thread_local! {
    /// Tests: what is known about every plug-in instead: nothing (as before the scan), or this.
    pub static KNOWN: std::cell::Cell<Option<Option<&'static PluginInfo>>> = const { std::cell::Cell::new(None) };
    /// Tests: what every plug-in is made with instead.
    pub static MAKE: std::cell::Cell<Option<MakePlugin>> = const { std::cell::Cell::new(None) };
}

pub fn info(id: &str) -> Option<&'static PluginInfo> {
    #[cfg(test)]
    if let Some(known) = KNOWN.with(|k| k.get()) {
        return known;
    }
    if is_hosted(id) {
        allow_hosting().ok()?;
    }
    if id.starts_with("clap:") {
        soundcraft_clap_host::plugin_info(id)
    } else if id.starts_with("vst3:") {
        locate_vst3(id);
        soundcraft_vst3_host::plugin_info(id)
    } else {
        // a SoundCraft built-in saved in an older session opens as its craft-libs counterpart
        let id = crate::craftfx::migrate(id).unwrap_or(id);
        crate::craftfx::info(id).or_else(|| soundcraft_dsp::plugin_info(id))
    }
}

/// Create a plug-in instance by id. Errors are returned, never panics.
pub fn create(id: &str) -> Result<Box<dyn Plugin>, String> {
    #[cfg(test)]
    if let Some(make) = MAKE.with(|m| m.get()) {
        return Ok(make());
    }
    if is_hosted(id) {
        allow_hosting()?;
    }
    if id.starts_with("clap:") {
        soundcraft_clap_host::instantiate(id).map_err(|e| e.to_string())
    } else if id.starts_with("vst3:") {
        locate_vst3(id);
        soundcraft_vst3_host::instantiate(id).map_err(|e| e.to_string())
    } else {
        let id = crate::craftfx::migrate(id).unwrap_or(id);
        crate::craftfx::create(id)
            .or_else(|| soundcraft_dsp::create(id))
            .ok_or_else(|| format!("no built-in effect `{id}`"))
    }
}

/// A rack effect for a plug-in, with its default parameter values.
pub fn effect_for(entry: &PluginEntry) -> Effect {
    let params = info(&entry.id)
        .map(|i| {
            i.params
                .iter()
                .map(|p| (p.id.to_string(), p.default))
                .collect()
        })
        .unwrap_or_default();
    Effect::Plugin {
        id: entry.id.clone(),
        name: entry.name.clone(),
        params,
        state: None,
    }
}

/// The value of a setting a damaged file held no number for, until its plug-in is there to say what it is
/// (`settle`). It keeps its place in the list, as lanes name a setting by that (ISSUES #1026), and is never
/// sent: the plug-in plays its own value, from its saved state or its default. (A number no setting has, so
/// a session file holds it as any other.)
pub const NOT_SET: f32 = f32::MIN;

/// Every setting that is `NOT_SET` and whose plug-in is there gets the value it plays with, which the
/// plug-in says with the saved state loaded (ISSUES #1039, #1042). True when one did. Interface thread only,
/// as it makes the plug-in.
pub fn settle<'a>(slots: impl Iterator<Item = &'a mut crate::dsp::EffectSlot>) -> bool {
    /// A plug-in's id and saved state, and the plug-in, if it is there.
    type Made = (String, Option<Vec<u8>>, Option<Box<dyn Plugin>>);
    // (made once for all undo steps that hold it)
    let mut made: Vec<Made> = vec![];
    let mut settled = false;
    for s in slots {
        let Effect::Plugin { id, params, state, .. } = &mut s.effect else { continue };
        for (key, value) in params.iter_mut().filter(|p| p.1 == NOT_SET) {
            let i = made.iter().position(|m| m.0 == *id && m.1 == *state).unwrap_or_else(|| {
                let mut plugin = create(id).ok();
                if let (Some(p), Some(s)) = (&mut plugin, &state) {
                    p.load_state(s);
                }
                made.push((id.clone(), state.clone(), plugin));
                made.len() - 1
            });
            if let Some(v) = made[i].2.as_ref().and_then(|p| p.param(key)).filter(|v| v.is_finite()) {
                *value = v;
                settled = true;
            }
        }
    }
    settled
}

/// The settings in `params` that have a value: those a plug-in gets.
pub fn given(params: &[(String, f32)]) -> impl Iterator<Item = (&str, f32)> {
    params.iter().filter(|p| p.1 != NOT_SET).map(|(k, v)| (k.as_str(), *v))
}

/// The default of setting `key`, where its plug-in is known.
pub fn default_value(info: Option<&PluginInfo>, key: &str) -> Option<f32> {
    info?.params.iter().find(|p| p.id == key).map(|p| p.default)
}

/// The block size plug-ins are prepared for; longer buffers are fed in pieces of this size.
pub const PLUGIN_BLOCK: usize = 1024;

/// The most latency a hosted plug-in may report (2 s at 192 kHz).
pub const MAX_PLUGIN_LATENCY: usize = 384_000;

/// A rack processor running a plug-in. If the plug-in cannot be created the audio passes through.
///
/// The plug-in is created *and activated* here, on the UI thread (VST3 and CLAP expect
/// activation there; some plug-ins stay silent when it happens on the audio thread). It is
/// prepared for stereo: mono audio is fed to both of its inputs and its outputs are averaged,
/// so the audio thread never has to re-activate it. Settings and saved states arriving later
/// are applied to this same instance, so a live edit never rebuilds it.
pub struct PluginProc {
    plugin: Option<Box<dyn Plugin>>,
    /// Craft's own effect in place of `plugin`, for one with settings never worked out on the
    /// audio thread (ISSUES #927).
    craft: Option<Box<crate::fxcraft::CraftFx>>,
    id: String,
    max_block: usize,
    /// The saved state last loaded into the instance.
    state: Option<Vec<u8>>,
    /// The settings that had no value (`NOT_SET`) when they were handed over last: as in the saved state, or at
    /// their defaults, since then.
    unset: Vec<String>,
    /// Why the plug-in could not be created (the audio then passes through unchanged).
    #[cfg_attr(not(test), allow(dead_code))]
    pub error: Option<String>,
    scratch: Vec<Vec<f32>>,
    /// Channels past the two the plug-in is prepared for (a 5.1 file): held back by its
    /// latency, so they stay in step with channels 1-2 (ISSUES #490: they came out early).
    others: Vec<std::collections::VecDeque<f32>>,
}

/// The settings without a value.
fn unset(params: &[(String, f32)]) -> impl Iterator<Item = &String> {
    params.iter().filter(|p| p.1 == NOT_SET).map(|p| &p.0)
}

impl PluginProc {
    /// For tests: a slot around the given (stand-in) plug-in, prepared for stereo.
    #[cfg(test)]
    pub(crate) fn with_plugin(mut p: Box<dyn Plugin>, rate: f32) -> Self {
        p.prepare(rate, PLUGIN_BLOCK, 2);
        PluginProc { plugin: Some(p), craft: None, id: String::new(), max_block: PLUGIN_BLOCK, state: None, unset: vec![], error: None, scratch: vec![], others: vec![] }
    }

    /// For tests: the value the plug-in plays parameter `id` with.
    #[cfg(test)]
    pub(crate) fn param(&self, id: &str) -> Option<f32> {
        match &self.craft {
            Some(c) => c.param(id),
            None => self.plugin.as_ref()?.param(id),
        }
    }

    pub fn new(id: &str, params: &[(String, f32)], state: Option<&[u8]>, rate: f32) -> Self {
        let craft = crate::fxcraft::heavy_plugin(id).and_then(|_| {
            let e = Effect::Plugin { id: id.into(), name: String::new(), params: params.to_vec(), state: None };
            crate::fxcraft::CraftFx::new(&e, rate).map(Box::new)
        });
        let made = if craft.is_some() { Ok(None) } else { create(id).map(Some) };
        let (plugin, error) = match made {
            Ok(None) => (None, None),
            Ok(Some(mut p)) => {
                if let Some(s) = state {
                    p.load_state(s);
                }
                for (k, v) in given(params) {
                    p.set_param(k, v);
                }
                p.prepare(rate, PLUGIN_BLOCK, 2);
                (Some(p), None)
            }
            Err(e) => (None, Some(e)),
        };
        PluginProc {
            plugin,
            craft,
            id: id.to_string(),
            max_block: PLUGIN_BLOCK,
            state: state.map(|s| s.to_vec()),
            unset: unset(params).cloned().collect(),
            error,
            scratch: vec![],
            others: vec![],
        }
    }

    /// Live changes: a new saved state is loaded into the running instance and the settings are
    /// handed over, without rebuilding it (which would cut the sound and make a turned knob unheard
    /// until playback stops). `here`: a slow setting of craft's is worked out in this call, for an
    /// offline render (`Processor::update_here`, ISSUES #952); otherwise false says it needs a
    /// rebuild.
    fn set(&mut self, e: &Effect, here: bool) -> bool {
        let Effect::Plugin {
            id, params, state, ..
        } = e
        else {
            return false;
        };
        if *id != self.id {
            return false;
        }
        if let Some(c) = self.craft.as_mut() {
            return if here { c.update_here(e) } else { c.update(e) };
        }
        if let Some(p) = self.plugin.as_mut() {
            // (one that is not set, or no more, is as in the saved state or at its default, not as it was
            // sent last: ISSUES #1039; once, not with every change of another one: ISSUES #1049)
            let mut newly = unset(params).filter(|k| !self.unset.contains(k)).peekable();
            match state {
                Some(s) if newly.peek().is_some() || *state != self.state => {
                    p.load_state(s);
                    self.state = state.clone();
                }
                Some(_) => {}
                None => newly.for_each(|k| _ = default_value(Some(p.info()), k).map(|v| p.set_param(k, v))),
            }
            if !unset(params).eq(&self.unset) {
                self.unset = unset(params).cloned().collect();
            }
            for (k, v) in given(params) {
                p.set_param(k, v);
            }
        }
        true
    }
}

impl Processor for PluginProc {
    fn latency(&self) -> usize {
        // a latency past two seconds at 192 kHz is a plug-in not ready yet or broken (some
        // report u32::MAX): taken as none, since it sizes buffers on the audio thread (REVIEW 187)
        let own = self.craft.as_ref().map(|c| c.latency());
        own.or_else(|| self.plugin.as_ref().map(|p| p.latency())).filter(|&l| l <= MAX_PLUGIN_LATENCY).unwrap_or(0)
    }
    fn prepare(&mut self, channels: usize) {
        // the lines made here, on the interface thread (the audio thread only rotates them)
        let lat = self.latency();
        self.others = (2..channels.max(2)).map(|_| std::iter::repeat_n(0.0, lat).collect()).collect();
        self.scratch = (0..2).map(|_| Vec::with_capacity(self.max_block)).collect();
    }

    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let lat = self.latency();
        if self.plugin.is_none() && self.craft.is_none() {
            return;
        }
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        if n == 0 {
            return;
        }
        // the plug-in gets the two channels it was prepared for; the others wait for it
        let pair = buf.len().min(2);
        let (buf, rest) = buf.split_at_mut(pair);
        if self.others.len() < rest.len() {
            self.others.resize_with(rest.len(), Default::default);
        }
        for (c, q) in rest.iter_mut().zip(self.others.iter_mut()) {
            // a latency changed since: the line follows (silence in, or the oldest frames out)
            while q.len() > lat {
                q.pop_front();
            }
            while q.len() < lat {
                q.push_back(0.0);
            }
            if lat == 0 {
                continue;
            }
            // oldest out first, so the line never grows past its room
            for x in c.iter_mut() {
                let out = q.pop_front().unwrap_or(0.0);
                q.push_back(*x);
                *x = out;
            }
        }
        if let Some(c) = self.craft.as_mut() {
            c.process(buf);
        }
        // feed in chunks no larger than the prepared block size
        let mut pos = 0;
        while let Some(p) = self.plugin.as_mut().filter(|_| pos < n) {
            let len = (n - pos).min(self.max_block);
            if pos == 0 && len == n {
                p.process(buf, n);
            } else {
                self.scratch.resize(buf.len(), vec![]);
                for (s, c) in self.scratch.iter_mut().zip(buf.iter()) {
                    s.clear();
                    s.extend_from_slice(&c[pos..pos + len]);
                }
                p.process(&mut self.scratch, len);
                for (s, c) in self.scratch.iter().zip(buf.iter_mut()) {
                    c[pos..pos + len].copy_from_slice(&s[..len]);
                }
            }
            pos += len;
        }
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                if !s.is_finite() {
                    *s = 0.0;
                }
            }
        }
    }

    fn takes(&self, e: &Effect) -> bool {
        matches!(e, Effect::Plugin { id, .. } if *id == self.id) && self.craft.as_ref().is_none_or(|c| c.takes(e))
    }

    fn update(&mut self, e: &Effect) -> bool {
        self.set(e, false)
    }

    fn update_here(&mut self, e: &Effect) -> bool {
        self.set(e, true)
    }

    /// A new curve or room, built off the audio thread: faded in (`CraftFx`).
    fn retune_mut(&mut self, fresh: &mut dyn Processor) -> bool {
        let f = fresh.as_any_mut().downcast_mut::<PluginProc>().and_then(|f| f.craft.as_mut());
        match (&mut self.craft, f) {
            (Some(c), Some(f)) => c.retune_mut(f.as_mut()),
            _ => false,
        }
    }

    fn set_auto(&mut self, e: &Effect, path: &str, v: f32) -> bool {
        let Effect::Plugin { id, params, .. } = e else {
            return false;
        };
        // (craft's own takes the whole of `e`, in `update`)
        if self.craft.is_some() || *id != self.id || !v.is_finite() {
            return false;
        }
        let Some(key) = path.strip_prefix("p.").and_then(|s| s.parse::<usize>().ok()).and_then(|i| params.get(i)).map(|(k, _)| k) else {
            return false;
        };
        if let Some(p) = self.plugin.as_mut() {
            p.set_param(key, v);
        }
        true
    }

    fn live_editor(&mut self) -> Option<crate::dsp::LiveEditor> {
        let p = self.plugin.as_mut()?;
        let ed = p.editor()?;
        Some((ed, p.state_reader()))
    }

    fn adopt_state(&mut self, s: &[u8]) {
        self.state = Some(s.to_vec());
    }

    fn tail(&self) -> usize {
        match &self.craft {
            Some(c) => c.tail(),
            None => self.plugin.as_ref().map(|p| p.tail_samples()).unwrap_or(0),
        }
    }
}

/// Generic parameter editor for a plug-in slot. Returns true when a value was committed.
pub fn params_ui(ui: &mut egui::Ui, id: &str, params: &mut Vec<(String, f32)>, rate: f32) -> bool {
    let Some(info) = info(id) else {
        ui.colored_label(
            egui::Color32::from_rgb(235, 170, 80),
            "This plug-in is not installed or failed to load. Audio passes through unchanged.",
        );
        return false;
    };
    let mut changed = false;
    if info.params.is_empty() {
        crate::cw::label(ui, "This plug-in has no parameters.");
    }
    egui::Grid::new(ui.next_auto_id())
        .num_columns(3)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            for pi in info.params.iter() {
                let cur = crate::craftfx::saved_value(id, params, pi.id, rate).unwrap_or(pi.default);
                crate::cw::label(ui, pi.name);
                let mut v = cur;
                let r = param_widget(ui, pi, &mut v);
                crate::cw::text_as(ui, pi.format(v), crate::cw::Look::new().mono().tone(craft_theme::variant::Tone::Accent));
                ui.end_row();
                // only a control the person moved writes back: drawn, a value went through the
                // control's normalized form and came back a hair off, marking the session
                // changed (ISSUES #531)
                if r.changed() && (v - cur).abs() > f32::EPSILON {
                    crate::craftfx::save_value(params, pi.id, v);
                    changed = true;
                }
            }
        });
    changed
}

fn param_widget(ui: &mut egui::Ui, pi: &ParamInfo, v: &mut f32) -> egui::Response {
    match pi.unit {
        Unit::Toggle => {
            let mut on = *v >= 0.5;
            let r = crate::cw::checkbox(ui, &mut on, "");
            *v = if on { 1.0 } else { 0.0 };
            r
        }
        Unit::Choice if !pi.choices.is_empty() => {
            let mut idx = (*v).round().max(0.0) as usize;
            let r = crate::cmenu::combo(ui, 160.0, (pi.choices.get(idx).copied().unwrap_or("?")).to_string(), |ui| {
                    for (i, c) in pi.choices.iter().enumerate() {
                        crate::cmenu::value(ui, &mut idx, i, c);
                    }
                 });
            let before = *v;
            *v = idx as f32;
            let mut r = r;
            if (before - *v).abs() > f32::EPSILON {
                r.mark_changed();
            }
            r
        }
        _ => {
            let mut t = pi.to_normalized(*v);
            let r = crate::cw::slider(ui, pi.name, &mut t, 0.0..=1.0);
            *v = pi.from_normalized(t);
            r
        }
    }
}

/// An editor (GUI) window for a hosted plug-in, owned by the UI.
///
/// Normally it drives the very instance that is playing (`shared`): the plug-in's own window
/// then changes the sound at once, during playback too, because its controller and processor
/// are one plug-in talking to each other directly (formats allow GUI calls on the main thread
/// while the instance processes on the audio thread). When the effect is not running (bypassed,
/// another file, another editor mode) it falls back to a UI-owned instance whose edits are
/// copied to the slot.
pub struct OpenEditor {
    /// The UI-owned instance (fallback only).
    instance: Option<Box<dyn Plugin>>,
    editor: Option<Box<dyn soundcraft_dsp::PluginEditor>>,
    /// Reads the live instance's state when the window closes (shared editors).
    reader: Option<Box<dyn soundcraft_dsp::PluginStateReader>>,
}

impl OpenEditor {
    /// Open the plug-in's own window on a UI-owned instance (main thread).
    pub fn open(id: &str, params: &[(String, f32)], state: Option<&[u8]>) -> Result<Self, String> {
        let mut p = create(id)?;
        if let Some(s) = state {
            p.load_state(s);
        }
        for (k, v) in given(params) {
            p.set_param(k, v);
        }
        p.prepare(48_000.0, PLUGIN_BLOCK, 2);
        let mut editor = p.editor();
        match editor.as_mut() {
            Some(e) => e.open()?,
            None => p.open_editor()?,
        }
        Ok(OpenEditor {
            instance: Some(p),
            editor,
            reader: None,
        })
    }

    /// Open the window of the instance that is playing (from `Processor::live_editor`).
    pub fn open_live(
        mut editor: Box<dyn soundcraft_dsp::PluginEditor>,
        reader: Option<Box<dyn soundcraft_dsp::PluginStateReader>>,
    ) -> Result<Self, String> {
        editor.open()?;
        Ok(OpenEditor {
            instance: None,
            editor: Some(editor),
            reader,
        })
    }

    /// Whether this window drives the playing instance.
    pub fn is_live(&self) -> bool {
        self.instance.is_none()
    }

    /// Service the window; returns parameter edits made in it.
    pub fn poll(&mut self) -> Vec<(String, f32)> {
        self.editor.as_mut().map(|e| e.idle()).unwrap_or_default()
    }
    pub fn is_open(&self) -> bool {
        self.editor.as_ref().map(|e| e.is_open()).unwrap_or(true)
    }
    /// The plug-in's full state now, the window staying open (read before a save, Copy or
    /// Cut, so a sample loaded in it is never lost: REVIEW item 244).
    pub fn read_state(&mut self) -> Option<Vec<u8>> {
        match (self.reader.as_mut(), self.instance.as_mut()) {
            (Some(r), _) => r.save_state(),
            (None, Some(p)) => p.save_state(),
            (None, None) => None,
        }
    }

    /// Close the window and return the plug-in's full state for the session.
    pub fn close(mut self) -> Option<Vec<u8>> {
        match (self.editor.as_mut(), self.instance.as_mut()) {
            (Some(e), _) => e.close(),
            (None, Some(p)) => p.close_editor(),
            (None, None) => {}
        }
        self.read_state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A built-in plug-in that reports whatever latency it is given.
    struct Late(Box<dyn Plugin>, usize);
    impl Plugin for Late {
        fn info(&self) -> &'static PluginInfo { self.0.info() }
        fn prepare(&mut self, r: f32, b: usize, c: usize) { self.0.prepare(r, b, c) }
        fn reset(&mut self) { self.0.reset() }
        fn set_param(&mut self, id: &str, v: f32) -> bool { self.0.set_param(id, v) }
        fn param(&self, id: &str) -> Option<f32> { self.0.param(id) }
        fn process(&mut self, io: &mut [Vec<f32>], n: usize) { self.0.process(io, n) }
        fn latency(&self) -> usize { self.1 }
    }

    /// REVIEW item 187: a latency past `MAX_PLUGIN_LATENCY` (some plug-ins report u32::MAX)
    /// is taken as none, so it never sizes the chain's buffers; a real one is kept.
    #[test]
    fn item187_absurd_plugin_latency_is_taken_as_none() {
        let id = &builtin_list()[0].id;
        for (said, kept) in [(480, 480), (MAX_PLUGIN_LATENCY, MAX_PLUGIN_LATENCY), (MAX_PLUGIN_LATENCY + 1, 0), (u32::MAX as usize, 0)] {
            let mut p = PluginProc::new(id, &[], None, 48000.0);
            let inner = p.plugin.take().expect("built-in");
            p.plugin = Some(Box::new(Late(inner, said)));
            assert_eq!(p.latency(), kept, "reported {said}");
        }
    }

    #[test]
    fn builtins_process_without_nan() {
        let list = builtin_list();
        assert!(list.len() > 5);
        for e in &list {
            let mut p = PluginProc::new(&e.id, &[], None, 48000.0);
            assert!(p.error.is_none(), "{}: {:?}", e.id, p.error);
            let mut buf = vec![
                (0..3000)
                    .map(|i| ((i as f32) * 0.05).sin() * 0.5)
                    .collect::<Vec<f32>>();
                2
            ];
            p.process(&mut buf);
            assert!(
                buf.iter().flat_map(|c| c.iter()).all(|v| v.is_finite()),
                "{}",
                e.id
            );
        }
    }

    /// Regression for the `cargo test` hang: tests loaded the machine's real VST3s and the test
    /// process then deadlocked while those DLLs were torn down at exit.
    #[test]
    fn tests_never_scan_or_load_real_plugins() {
        assert!(hosting_disabled());
        assert!(scan_hosted(false).is_empty());
        assert!(scan_hosted(true).is_empty());
        assert!(info("vst3:00000000000000000000000000000000").is_none());
        assert!(info("clap:com.example.none").is_none());
        assert!(create("vst3:00000000000000000000000000000000").is_err());
        assert!(!hosted_loaded(), "a test loaded a plug-in binary");
        let dirs = search_override().unwrap_or_default();
        assert_eq!(dirs.len(), 1);
        assert!(dirs[0].starts_with(std::env::temp_dir()));
        assert!(
            std::fs::read_dir(&dirs[0])
                .map(|mut d| d.next().is_none())
                .unwrap_or(true)
        );
    }

    /// Loads the machine's real plug-ins. Never part of a normal run; start it by hand with
    /// `cargo test --target-dir ../AudioCraft-build/alt -- --ignored --test-threads=1`.
    #[test]
    #[ignore]
    fn real_plugins_scan_and_load() {
        let all = soundcraft_vst3_host::scan();
        for d in all.iter().take(3) {
            let _ = soundcraft_vst3_host::instantiate(&d.id);
        }
        soundcraft_vst3_host::shutdown();
    }

    #[test]
    fn missing_plugins_pass_audio_through() {
        let mut p = PluginProc::new("vst3:00000000000000000000000000000000", &[], None, 48000.0);
        assert!(p.error.as_deref().unwrap_or("").contains("disabled"));
        assert!(!hosted_loaded());
        let mut buf = vec![vec![0.25f32; 64]; 2];
        p.process(&mut buf);
        assert!(buf[0].iter().all(|v| (*v - 0.25).abs() < 1e-7));
        let mut q = PluginProc::new("no_such_effect", &[], None, 48000.0);
        q.process(&mut buf);
        assert!(q.error.is_some());
    }
}
