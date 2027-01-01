//! AudioCraft's keyboard shortcuts as a craft-keymap catalog: each binding names the action the
//! app runs (`App::run`), and a key press is looked up in the keymap (`take_pressed`) the way
//! every Craft app dispatches its keys. `Cmd` is the primary modifier (Ctrl on Windows and Linux).

use craft_keymap::{Active, Binding, Chord, CommandDef, Keymap, Layout, Lookup, Scope, Scopes};
use std::sync::OnceLock;

/// Every shortcut: its chord (craft-keymap's text form) and the action it runs.
pub const BINDINGS: &[(&str, &str)] = &[
    ("Cmd+R", "cmd:edit.repeat_last"),
    ("Alt+Shift+C", "cmd:edit.copy_to_new"),
    ("Alt+K", "cmd:edit.keyboard_shortcuts"),
    ("Shift+Home", "cmd:edit.select_to_start"),
    ("Shift+End", "cmd:edit.select_to_end"),
    ("Alt+[", "cmd:clip.trim_start"),
    ("Alt+]", "cmd:clip.trim_end"),
    ("Alt+=", "cmd:view.zoom_in_amp"),
    ("Alt+-", "cmd:view.zoom_out_amp"),
    ("F1", "cmd:help.manual"),
    ("Shift+T", "cmd:edit.convert"),
    ("Cmd+Shift+E", "cmd:file.export_file"),
    ("Cmd+Shift+P", "palette"),
    ("Cmd+Shift+K", "prefs"),
    ("Cmd+Shift+Z", "redo"),
    ("Cmd+Z", "undo"),
    ("Cmd+Y", "redo"),
    ("Cmd+Shift+V", "mixpaste"),
    ("Cmd+Alt+V", "pastenew"),
    ("Cmd+X", "cut"),
    ("Cmd+C", "copy"),
    ("Cmd+V", "paste"),
    ("Cmd+Shift+A", "none"),
    ("Cmd+A", "all"),
    ("Cmd+T", "crop"),
    ("Cmd+U", "autoheal"),
    ("Alt+0", "effectsrack"),
    ("Alt+A", "autolane"),
    ("Cmd+K", "split"),
    ("Cmd+Shift+D", "duptrack"),
    ("Cmd+D", "dupclip"),
    ("Cmd+G", "gain"),
    ("Cmd+Shift+G", "cmd:track.group"),
    ("Cmd+Enter", "cmd:script.run"),
    ("Cmd+Shift+Enter", "cmd:script.trial"),
    ("PageDown", "nextmarker"),
    ("PageUp", "prevmarker"),
    ("Cmd+Shift+I", "cmd:file.import_video"),
    ("Cmd+Shift+N", "newsession"),
    ("Cmd+N", "new"),
    ("Cmd+O", "open"),
    ("Cmd+Shift+S", "saveas"),
    ("Cmd+S", "save"),
    ("Cmd+W", "close"),
    ("Cmd+Q", "quit"),
    ("Cmd+Shift+Space", "cmd:transport.play_preroll"),
    ("Shift+Space", "record"),
    ("Shift+D", "spectral"),
    ("Shift+E", "essential"),
    ("Shift+Delete", "rippledelete"),
    ("Shift+Backspace", "rippledelete"),
    ("Space", "play"),
    ("Delete", "delete"),
    ("Backspace", "backspace"),
    ("Home", "home"),
    ("End", "end"),
    ("M", "marker"),
    ("=", "zoomin"),
    ("+", "zoomin"),
    ("-", "zoomout"),
    ("\\", "zoomfull"),
    ("`", "cmd:panel.maximize"),
    ("8", "wave"),
    ("9", "multi"),
    ("V", "tmove"),
    ("A", "tdirect"),
    ("R", "trazor"),
    ("Y", "tslip"),
    ("T", "tsel"),
    ("E", "tmarquee"),
    ("D", "tlasso"),
    ("P", "tbrush"),
    ("B", "theal"),
    ("Escape", "none"),
    ("Left", "left"),
    ("Right", "right"),
];

/// A shortcut as the keymap writes it on this platform: "Ctrl+Shift+Z" on Windows and Linux,
/// "⇧⌘Z" on a Mac. AudioCraft's own texts say Ctrl for the primary modifier. Text that names no
/// single chord ("Ctrl+Click", "Alt+Drag") stays as it is.
pub fn display(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return String::new();
    }
    let primary = t.replace("Ctrl+", "Cmd+");
    match Chord::parse(&primary) {
        Ok(c) => c.display(craft_keymap::Platform::current()),
        Err(_) => t.to_string(),
    }
}

/// A chord's canonical text ("Cmd+Shift+Z"), from AudioCraft's own way of writing it (Ctrl for
/// the primary modifier); `None` for text that names no chord.
pub fn canon(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    Chord::parse(&t.replace("Ctrl+", "Cmd+")).ok().map(|c| c.to_string())
}

/// The person's changes to the shortcuts (Edit > Keyboard Shortcuts), saved in the preferences:
/// each changed command's chords (none: no shortcut), and default chords taken away from the
/// command that had them when another command took them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyConfig {
    pub overrides: Vec<(String, Vec<String>)>,
    pub removed: Vec<String>,
}

/// A named set of shortcuts (ISSUES.md #323): the changes it makes to AudioCraft's own, kept in
/// the preferences, switched to in Edit > Keyboard Shortcuts, and written to or read from a file.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct KeySet {
    pub name: String,
    pub overrides: Vec<(String, Vec<String>)>,
    pub removed: Vec<String>,
}

/// The name of AudioCraft's own shortcuts (no changes), always there and never stored.
pub const DEFAULT_SET: &str = "AudioCraft Default";

impl KeySet {
    /// The shortcuts this set gives.
    pub fn config(&self) -> KeyConfig {
        KeyConfig { overrides: self.overrides.clone(), removed: self.removed.clone() }
    }
}

/// Keep `cfg` as set `name` in `sets` (a set of that name, in any letter case, is replaced).
/// Returns the name kept; refuses an empty name and the default's.
pub fn store_set(sets: &mut Vec<KeySet>, name: &str, cfg: &KeyConfig) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Give the shortcut set a name.".into());
    }
    if name.eq_ignore_ascii_case(DEFAULT_SET) {
        return Err(format!("\u{201c}{DEFAULT_SET}\u{201d} is AudioCraft's own set; pick another name."));
    }
    let set = KeySet { name: name.to_string(), overrides: cfg.overrides.clone(), removed: cfg.removed.clone() };
    match sets.iter_mut().find(|s| s.name.eq_ignore_ascii_case(name)) {
        Some(s) => *s = set,
        None => sets.push(set),
    }
    Ok(name.to_string())
}

/// A set as a file: JSON with a schema name, its name, its changes.
pub fn export_set(set: &KeySet) -> String {
    let v = serde_json::json!({
        "schema": "audiocraft-shortcuts",
        "version": 1,
        "name": set.name,
        "overrides": set.overrides,
        "removed": set.removed,
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// Read a set written by `export_set` into `sets` (under a free name if its own is taken).
/// Commands this AudioCraft doesn't have and keys it can't read are left out; Ok holds the
/// name it took and how many entries were left out.
pub fn import_set(text: &str, sets: &mut Vec<KeySet>) -> Result<(String, usize), String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| "That file is no AudioCraft shortcut set.".to_string())?;
    if v.get("schema").and_then(|s| s.as_str()) != Some("audiocraft-shortcuts") {
        return Err("That file is no AudioCraft shortcut set.".into());
    }
    let mut left = 0usize;
    let mut overrides: Vec<(String, Vec<String>)> = vec![];
    for row in v.get("overrides").and_then(|o| o.as_array()).cloned().unwrap_or_default() {
        let id = row.get(0).and_then(|x| x.as_str()).unwrap_or("");
        let Some(cmd) = crate::commands::find(id) else {
            left += 1;
            continue;
        };
        let mut keys = vec![];
        let listed = row.get(1).and_then(|x| x.as_array()).cloned().unwrap_or_default();
        for k in &listed {
            match k.as_str().and_then(canon) {
                Some(c) => keys.push(c),
                None => left += 1,
            }
        }
        // a row whose keys could none of them be read leaves the command as it is: kept, it
        // took the default shortcut away (ISSUES #349); a row the file left empty on purpose
        // still means "no shortcut"
        if keys.is_empty() && !listed.is_empty() {
            continue;
        }
        if !overrides.iter().any(|(c, _)| c == cmd.id) {
            overrides.push((cmd.id.to_string(), keys));
        }
    }
    let mut removed = vec![];
    for k in v.get("removed").and_then(|o| o.as_array()).cloned().unwrap_or_default() {
        match k.as_str().and_then(canon) {
            Some(c) => removed.push(c),
            None => left += 1,
        }
    }
    let base = v.get("name").and_then(|n| n.as_str()).map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Imported");
    let taken = |n: &str| n.eq_ignore_ascii_case(DEFAULT_SET) || sets.iter().any(|s| s.name.eq_ignore_ascii_case(n));
    let mut name = base.to_string();
    let mut i = 2;
    while taken(&name) {
        name = format!("{base} ({i})");
        i += 1;
    }
    sets.push(KeySet { name: name.clone(), overrides, removed });
    Ok((name, left))
}

struct Live {
    config: KeyConfig,
    bindings: Vec<(String, String)>,
    map: Keymap,
}

fn live() -> &'static std::sync::RwLock<Live> {
    static LIVE: OnceLock<std::sync::RwLock<Live>> = OnceLock::new();
    LIVE.get_or_init(|| std::sync::RwLock::new(build(KeyConfig::default())))
}

fn build(config: KeyConfig) -> Live {
    let bindings = effective(&config);
    let map = Keymap::new(catalog(&bindings), Scopes::new(), craft_keymap::Platform::current());
    Live { config, bindings, map }
}

/// Use `config` from now on (at start-up from the preferences, and after each change).
pub fn configure(config: KeyConfig) {
    let l = build(config);
    match live().write() {
        Ok(mut g) => *g = l,
        Err(p) => *p.into_inner() = l,
    }
}

/// The shortcuts in use now.
pub fn config() -> KeyConfig {
    match live().read() {
        Ok(g) => g.config.clone(),
        Err(p) => p.into_inner().config.clone(),
    }
}

/// The action a command runs from the keyboard: `cmd:<id>` for a command the keymap runs by its
/// id, or the older action name the defaults bind its shortcut to ("undo" for Edit > Undo).
pub fn action_of(id: &str) -> String {
    static LEGACY: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();
    let legacy = LEGACY.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for c in crate::commands::all() {
            let want = format!("cmd:{}", c.id);
            if BINDINGS.iter().any(|(_, a)| *a == want) {
                continue;
            }
            if let Some(k) = canon(c.shortcut)
                && let Some((_, a)) = BINDINGS.iter().find(|(ch, a)| !a.starts_with("cmd:") && canon(ch).as_deref() == Some(k.as_str())) {
                    m.insert(c.id.to_string(), a.to_string());
                }
        }
        m
    });
    legacy.get(id).cloned().unwrap_or_else(|| format!("cmd:{id}"))
}

/// The chords a command has by default: every chord of its own `cmd:` action, or the one chord
/// of its older action that its shortcut names (Redo's Ctrl+Y stays with the action).
pub fn default_chords(id: &str) -> Vec<String> {
    let action = action_of(id);
    if action.starts_with("cmd:") {
        return BINDINGS.iter().filter(|(_, a)| *a == action).filter_map(|(c, _)| canon(c)).collect();
    }
    crate::commands::find(id).and_then(|c| canon(c.shortcut)).into_iter().collect()
}

/// The bindings in use under `config`: the defaults, less the chords changed commands had and
/// the chords taken away, plus the changed commands' own.
pub fn effective(config: &KeyConfig) -> Vec<(String, String)> {
    let mut b: Vec<(String, String)> = BINDINGS.iter().filter_map(|(c, a)| canon(c).map(|k| (k, a.to_string()))).collect();
    for (id, _) in &config.overrides {
        let action = action_of(id);
        let mine = default_chords(id);
        b.retain(|(k, a)| !(a == &action && mine.contains(k)));
    }
    b.retain(|(k, _)| !config.removed.contains(k));
    for (id, chords) in &config.overrides {
        let action = action_of(id);
        for c in chords.iter().filter_map(|c| canon(c)) {
            b.retain(|(k, _)| k != &c);
            b.push((c, action.clone()));
        }
    }
    b
}

/// The chords a command has now, in the keymap's text form.
pub fn chords_of(id: &str) -> Vec<String> {
    let action = action_of(id);
    let g = match live().read() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if let Some((_, chords)) = g.config.overrides.iter().find(|(c, _)| c == id) {
        return chords.iter().filter_map(|c| canon(c)).filter(|c| g.bindings.iter().any(|(k, a)| k == c && a == &action)).collect();
    }
    let mine = default_chords(id);
    g.bindings.iter().filter(|(k, a)| a == &action && (action.starts_with("cmd:") || mine.contains(k))).map(|(k, _)| k.clone()).collect()
}

/// The command a chord runs now (its title for a message), if any: the first command whose
/// action the chord's binding runs.
pub fn owner_of(chord: &str) -> Option<(String, String)> {
    let k = canon(chord)?;
    let g = match live().read() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let (_, action) = g.bindings.iter().find(|(c, _)| c == &k)?.clone();
    drop(g);
    let id = crate::commands::all().find(|c| action_of(c.id) == action && chords_of(c.id).contains(&k)).map(|c| c.id.to_string());
    let title = id.as_deref().and_then(crate::commands::find).map(|c| c.title.to_string()).unwrap_or_else(|| action.clone());
    Some((id.unwrap_or(action), title))
}

/// The shortcut a command's menu row, the command palette and Help show: the keymap's chord when
/// the keymap runs the command (the person's own when they changed it), else the command's own
/// shortcut text (keys a panel or the editor handles itself), written the keymap's way.
pub fn for_command(id: &str) -> String {
    if let Some(c) = chords_of(id).first() {
        return display(c);
    }
    if config().overrides.iter().any(|(c, _)| c == id) {
        return String::new();
    }
    let action = action_of(id);
    if action.starts_with("cmd:") && BINDINGS.iter().any(|(_, a)| *a == action) {
        return String::new();
    }
    display(crate::commands::find(id).map(|c| c.shortcut).unwrap_or(""))
}

/// The catalog: one command per action, with every chord that runs it as a default binding.
fn catalog(bindings: &[(String, String)]) -> Vec<CommandDef> {
    let mut defs: Vec<CommandDef> = Vec::new();
    let mut ids: Vec<&str> = Vec::new();
    for (chord, action) in bindings {
        let Ok(binding) = Binding::parse(chord) else {
            continue;
        };
        if let Some(i) = ids.iter().position(|a| a == action) {
            let d = defs.remove(i);
            defs.insert(i, d.with_default(binding));
        } else {
            ids.push(action);
            defs.push(CommandDef::new(action.as_str(), action.as_str(), Scope::app()).with_default(binding));
        }
    }
    defs
}

/// The action the keymap runs for `chord`, if any.
pub fn action_for(chord: &Chord) -> Option<String> {
    let g = match live().read() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    match g.map.lookup(chord, false, &Active::NONE) {
        Lookup::Run(c) => Some(c.key()),
        Lookup::Cycle(v) => v.first().map(|c| c.key()),
        _ => None,
    }
}

/// Whether AltGr is down, followed through a list of events. A press with AltGr held comes without any
/// modifier, so AltGr+V was V's own command (ISSUES #1010, #1021). craft-ui reads letters so itself
/// on Windows since 1.8.0, but not before the window's first look at the keys (`claim_button_keys`), and it does not
/// know AudioCraft's own shortcuts.
pub struct AltGr(bool);

impl AltGr {
    /// Before the events that came since the last frame (the raw input's).
    pub fn of_last_frame(ctx: &egui::Context) -> AltGr {
        AltGr(ctx.input(|i| i.key_down(egui::Key::AltRight)))
    }

    /// Before this frame's events, which egui has counted already.
    pub fn of_frame_start(i: &egui::InputState) -> AltGr {
        let first = i.events.iter().find_map(|e| match e {
            egui::Event::Key { key: egui::Key::AltRight, pressed, repeat, .. } => Some(!*pressed || *repeat),
            _ => None,
        });
        AltGr(first.unwrap_or_else(|| i.key_down(egui::Key::AltRight)))
    }

    /// Is it down, after the events read so far?
    pub fn held(&self) -> bool {
        self.0
    }

    /// The next event as it is meant (only key presses are read anew): with AltGr held, one with Ctrl and
    /// Alt on Windows, and elsewhere none at all, as AltGr only types there. A symbol the layout types with
    /// AltGr (`[`, on the 8 of a German one) stays that symbol where nothing is bound to the Ctrl+Alt chord,
    /// and is never the key it is on. (Where the right Alt key is an Alt, its presses come with Alt.)
    pub fn read(&mut self, ev: &egui::Event, platform: craft_keymap::Platform) -> Option<egui::Event> {
        let mut meant = ev.clone();
        let egui::Event::Key { key, physical_key, pressed, modifiers, .. } = &mut meant else { return Some(meant) };
        if *key == egui::Key::AltRight {
            self.0 = *pressed;
            return Some(meant);
        }
        if !self.0 || !*pressed || modifiers.alt || modifiers.ctrl || modifiers.command {
            return Some(meant);
        }
        // (whichever key it is on: an Italian `[` is on that of a US one, ISSUES #1033)
        let symbol = craft_keymap::Key::from_egui(*key).is_some_and(|k| k.is_symbol());
        if platform == craft_keymap::Platform::Windows {
            let mut chord = ev.clone();
            if let egui::Event::Key { modifiers, .. } = &mut chord {
                *modifiers = egui::Modifiers { alt: true, ctrl: true, command: true, ..*modifiers };
            }
            if !symbol || action_in_keymap(&chord, platform).is_some() {
                return Some(chord);
            }
        }
        *physical_key = None;
        symbol.then_some(meant)
    }
}

/// The action a key press runs, if the keymap binds it.
pub fn action_of_press(ev: &egui::Event, ctx: &egui::Context) -> Option<String> {
    action_in_keymap(ev, craft_keymap::egui::platform(ctx))
}

fn action_in_keymap(ev: &egui::Event, platform: craft_keymap::Platform) -> Option<String> {
    let input = craft_keymap::KeyInput::from_egui(ev, platform)?;
    let layout = Layout::new();
    layout.resolve(&input).and_then(|c| action_for(&c)).or_else(|| layout.candidates(&input).iter().find_map(action_for))
}

/// The chord a key press means (for recording a new shortcut): `None` for a press that names no
/// key, and for a modifier alone.
pub fn chord_of_press(ev: &egui::Event, ctx: &egui::Context) -> Option<String> {
    let input = craft_keymap::KeyInput::from_egui(ev, craft_keymap::egui::platform(ctx))?;
    Layout::new().resolve(&input).map(|c| c.to_string())
}

/// Takes this frame's key presses that the keymap binds, in the order pressed, and returns their
/// actions, each with whether it is the keyboard's repeat of a key still held; the presses are
/// removed from egui's input so nothing else acts on them too.
pub fn take_pressed(ctx: &egui::Context) -> Vec<(String, bool)> {
    let platform = craft_keymap::egui::platform(ctx);
    // the window turns Ctrl+C, Ctrl+X and Ctrl+V into clipboard events instead of key presses,
    // so the keymap never saw them and Copy, Cut and Paste never ran from the keyboard (the
    // Effects Rack's included): they run what the keymap binds to those chords (called only
    // when no text field has the keys, which keep their own clipboard)
    let clip = |chord: &str| Chord::parse(chord).ok().and_then(|c| action_for(&c));
    let (copy, cut, paste) = (clip("Cmd+C"), clip("Cmd+X"), clip("Cmd+V"));
    ctx.input_mut(|i| {
        let mut out = Vec::new();
        let mut alt_gr = AltGr::of_frame_start(i);
        i.events.retain(|ev| {
            let from_clipboard = match ev {
                egui::Event::Copy => Some(&copy),
                egui::Event::Cut => Some(&cut),
                egui::Event::Paste(_) => Some(&paste),
                _ => None,
            };
            if let Some(action) = from_clipboard {
                return match action {
                    Some(a) => {
                        out.push((a.clone(), false));
                        false
                    }
                    None => true,
                };
            }
            let meant = alt_gr.read(ev, platform);
            let egui::Event::Key { pressed: true, repeat, .. } = ev else {
                return true;
            };
            match meant.and_then(|m| action_in_keymap(&m, platform)) {
                Some(a) => {
                    out.push((a, *repeat));
                    false
                }
                None => true,
            }
        });
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command the keymap runs shows the keymap's chord in its menu row, and the command list's
    /// own shortcut text names that same chord (so the docs and the palette never disagree).
    #[test]
    fn menu_labels_come_from_the_keymap() {
        for (chord, action) in BINDINGS {
            let Some(id) = action.strip_prefix("cmd:") else { continue };
            assert_eq!(for_command(id), display(chord), "{id}");
            if let Some(c) = crate::commands::find(id)
                && !c.shortcut.is_empty() {
                    assert_eq!(display(c.shortcut), display(chord), "{id}: the command list says {}", c.shortcut);
                }
        }
        assert_eq!(display("Ctrl+Shift+Z"), Chord::parse("Cmd+Shift+Z").map(|c| c.display(craft_keymap::Platform::current())).unwrap_or_default());
        assert_eq!(display("Ctrl+Click"), "Ctrl+Click", "a gesture stays as written");
    }

    /// Lists the command-list shortcuts the keymap does not run (keys a panel or the editor
    /// handles itself), for a person checking the catalog: `cargo test unbound -- --nocapture`.
    #[test]
    fn unbound_command_shortcuts_are_listed() {
        let bound: Vec<String> = BINDINGS.iter().map(|(c, _)| display(c)).collect();
        for c in crate::commands::COMMANDS {
            let d = display(c.shortcut);
            if !d.is_empty() && Chord::parse(&c.shortcut.replace("Ctrl+", "Cmd+")).is_ok() && !bound.contains(&d) {
                println!("unbound: {} {}", c.id, c.shortcut);
            }
        }
    }

    /// Every shortcut is valid keymap text and its chord reaches its own action: no binding is
    /// lost to a typo or shadowed by another action on the same chord.
    #[test]
    fn every_shortcut_parses_and_runs_its_action() {
        for (text, action) in BINDINGS {
            let chord = Chord::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
            assert_eq!(action_for(&chord).as_deref(), Some(*action), "{text} runs {action}");
        }
    }
}
