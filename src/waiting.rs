//! What an assistant's edit means while it waits: for its turn, for the end of a drag, for the person's Allow,
//! or for a script of the assistant's that still runs.
//!
//! The rule (ISSUES #1022, #1031, #1036, #1037, #985, #1046 to #1048): an edit is for what was there when it
//! came in, as changed since only by the assistant's own edits ahead of it that ran.
//!
//! - **What it can depend on** is a list of `Place`s: the session, the file or the editor with what it shows;
//!   what its numbers and names find; what is selected, marked or copied; the step Undo takes back; the command
//!   Repeat Last Command repeats; and for a script everything it could count.
//! - `arrive` settles all of it, once, when the edit comes in. `still_there` compares all of it, once, right
//!   before the edit is asked about or runs. What differs then was changed by someone else: refused.
//! - `own_call` is the one place where a call of the assistant's brings what the edits behind it mean up to
//!   date, and only where they still found what they meant right before it. A number that counted nothing is
//!   for what the call made, never for what was there before and only moved to that number.
//! - `in_turn` is the one way an edit gets its turn, whatever becomes of it: unless a call in it says that it
//!   ran, the edits behind it are told that it did not (`did_not_run`), and what it could have made or set for
//!   them is `Gone`.
//!
//! An edit that no longer finds what it means is refused: one more call for the assistant, where a guess
//! could cost the person their work. What an edit does not use never refuses it (ISSUES #986, #997).

use crate::app::{App, Mode};
use crate::commands::{Uses, WorksOn};
use crate::mcp::{call_level, each_request, envelope_named, is_edit, lane_key, lane_named, on_file, runs_script, tool_call};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::Bound::{Excluded, Unbounded};

/// An edit's place in the line: the number its request got when it came in, and which of a batch it is (0: the
/// request itself, or the whole batch).
pub type Turn = (u64, usize);

/// What an edit depends on, and what it means by each.
type ActsOn = Vec<(Place, Meant)>;

/// The assistant's edits that wait, in the order they came in, each with what it means.
#[derive(Default)]
pub struct Line {
    last: u64,
    meant: BTreeMap<Turn, ActsOn>,
    /// Whose turn it is, and whether it ran.
    now: Option<(Turn, bool)>,
}

impl Line {
    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// Nothing waits any more.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.meant.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Meant {
    /// There is nothing yet: an edit ahead of it may make it.
    Nothing,
    /// The one with this id (for what has none: a hash of what it is).
    This(u64),
    /// What it was sent for is gone, or never came.
    Gone,
}

/// One thing an edit depends on.
#[derive(Clone, PartialEq)]
enum Place {
    /// The open session, and the open file.
    Session,
    File,
    /// The editor on screen with its session or file.
    Editor,
    /// The file Play Selected File would play, and the command Repeat Last Command would repeat.
    Preview,
    LastCommand,
    /// What a command that works there uses.
    Uses(Uses, WorksOn),
    /// The volume and pan keyframes of a track (a script counts them).
    Points(usize),
    /// What a number counts: a track, a clip on one, an effect in the rack these arguments name; for a script
    /// also the track groups and the markers.
    Track(usize),
    Clip(usize, usize),
    Slot(Value, usize),
    Group(usize),
    Marker(usize),
    /// The effect whose setting an automation lane of a track drives, by the lane's key or its label.
    Lane(usize, String),
    /// A keyframe of the envelope these arguments name.
    Keyframe(Value),
    /// What a name finds: a bus, an open file.
    Bus(String),
    FileNamed(String),
}

impl Place {
    /// Whether it is a number or a name in a call's arguments, which may find nothing yet.
    fn counted(&self) -> bool {
        !matches!(self, Place::Session | Place::File | Place::Editor | Place::Preview | Place::LastCommand | Place::Uses(..) | Place::Points(_))
    }

    /// What a number counts in: the open file (for its rack) or the session.
    fn counts_in(&self) -> Place {
        match self {
            Place::Slot(args, _) if on_file(args) => Place::File,
            _ => Place::Session,
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How often something looked what is at a `Place` (ISSUES #1032).
    pub static LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One number for `what`.
fn id_of(what: impl Hash) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    what.hash(&mut h);
    h.finish()
}

fn bits(span: Option<(f64, f64)>) -> Option<(u64, u64)> {
    span.map(|(a, b)| (a.to_bits(), b.to_bits()))
}

/// The tool calls in `msg` with their arguments. What can't be read is one too, without a name: whoever sent
/// it may have meant an edit by it.
pub(crate) fn calls_in(msg: &Value) -> Vec<(String, Value)> {
    let calls = |m: &&Value| m["result"].is_null() && m["error"].is_null() && m["method"].as_str().is_none_or(|x| x == "tools/call");
    each_request(msg).iter().filter(calls).map(|m| tool_call(m).unwrap_or_default()).collect()
}

/// Whether the call, which did not run, could have made or set what an edit behind it means by `p`.
fn could_make(name: &str, args: &Value, p: &Place, m: Meant) -> bool {
    let id = args["id"].as_str().filter(|_| name == "run_command");
    let (group, _) = id.and_then(|id| id.split_once('.')).unwrap_or_default();
    let (known, moves) = (call_level(name, args).is_some(), call_level(name, args) == Some(1));
    match p {
        // (the commands that put another session, file or editor in front)
        Place::Session => group == "file" && id != Some("file.save"),
        Place::File => {
            group == "file" && id != Some("file.save")
                || matches!(id, Some("edit.copy_to_new" | "edit.paste_new" | "edit.extract_mono" | "edit.frequency_band_splitter" | "clip.mixdown_new" | "clip.edit_source"))
        }
        Place::Editor => {
            could_make(name, args, &Place::File, m)
                || matches!(id, Some("view.waveform" | "view.multitrack" | "view.spectral" | "track.add_stereo" | "track.add_mono" | "track.add_bus"))
        }
        Place::Preview | Place::LastCommand => id.is_some(),
        Place::Uses(Uses::Script, _) => name == "write_script",
        // (these neither select nor mark anything)
        Place::Uses(u, _) if *u != Uses::Step && (["metronome", "panel", "window", "tool", "midi"].contains(&group) || matches!(id, Some("track.mute_all" | "track.solo_clear"))) => false,
        Place::Uses(Uses::Time | Uses::Playhead, _) => !known || id.is_some() || ["set_playhead", "set_selection", "run_script"].contains(&name),
        Place::Uses(Uses::Clipboard, _) => id.is_some(),
        Place::Uses(Uses::Step, _) | Place::Points(_) => !moves,
        Place::Uses(..) => !moves || id.is_some(),
        _ => m == Meant::Nothing && !moves,
    }
}

impl App {
    /// Give a request that just came in its number, and settle what it means from now on. A lane named by its
    /// label is the one of that name now: the key says which, whatever else gets the name meanwhile (ISSUES #1035).
    pub(crate) fn arrive(&mut self, msg: &mut Value) -> u64 {
        let calls = match &mut *msg {
            Value::Array(batch) => batch.as_mut_slice(),
            one => std::slice::from_mut(one),
        };
        for m in calls {
            let key = tool_call(m).and_then(|(name, args)| {
                let (i, param) = lane_named(&name, &args)?;
                lane_key(self.session.as_ref()?.tracks.get(i)?, param)
            });
            if let (Some(key), Some(param)) = (key, m.pointer_mut("/params/arguments/param")) {
                *param = key.into();
            }
        }
        let no = self.mcp.line.next();
        self.settle((no, 0), msg);
        no
    }

    fn settle(&mut self, at: Turn, msg: &Value) {
        let acts_on: ActsOn = self.places_of(msg).into_iter().map(|p| { let m = self.id_at(&p); (p, m) }).collect();
        if !acts_on.is_empty() {
            self.mcp.line.meant.insert(at, acts_on);
        }
    }

    /// Is everything the edit `at` depends on still what it means?
    pub(crate) fn still_there(&self, at: Turn) -> bool {
        self.mcp.line.meant.get(&at).is_none_or(|a| a.iter().all(|(p, m)| self.id_at(p) == *m))
    }

    /// The person is asked about edit `no`: the question says where a command's time selection and playhead are,
    /// so they are those it shows (and compares at Allow), not those of when it came in (ISSUES #1019).
    pub(crate) fn asks_about(&mut self, no: u64, msg: &Value) {
        if let Some(a) = self.mcp.line.meant.get_mut(&(no, 0)).filter(|_| calls_in(msg).iter().all(|(name, _)| name != "run_script")) {
            a.retain(|(p, _)| !matches!(p, Place::Uses(Uses::Time | Uses::Playhead, _)));
        }
    }

    /// An assistant's request takes its turn: `run` makes it, or answers why not. Whatever `run` does, and
    /// wherever it returns early: unless it said that the edit ran (`ran`, which `own_call` says for it), the
    /// edits behind it are told that `calls` did not run.
    pub(crate) fn in_turn<T>(&mut self, at: Turn, calls: &[(String, Value)], run: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.mcp.line.now.replace((at, false));
        let out = run(self);
        let ran = std::mem::replace(&mut self.mcp.line.now, outer).is_some_and(|n| n.1);
        if !ran {
            self.did_not_run(at, calls);
        }
        self.mcp.line.meant.remove(&at);
        out
    }

    /// The requests of a batch, one after the other. Each means what it did before the first one ran, as the
    /// person was shown.
    pub(crate) fn each_in_turn<T>(&mut self, batch: &[Value], mut run: impl FnMut(&mut Self, &Value, bool) -> T) -> Vec<T> {
        let no = match self.mcp.line.now {
            Some(((no, _), _)) => no,
            None => self.mcp.line.next(),
        };
        for (i, m) in batch.iter().enumerate() {
            self.settle((no, i + 1), m);
        }
        let out = batch.iter().enumerate().map(|(i, m)| self.in_turn((no, i + 1), &calls_in(m), |app| { let there = app.still_there((no, i + 1)); run(app, m, there) }));
        let out = out.collect();
        // (each of them told those behind it)
        self.ran();
        out
    }

    /// The edit whose turn it is ran.
    pub(crate) fn ran(&mut self) {
        if let Some(now) = &mut self.mcp.line.now {
            now.1 = true;
        }
    }

    /// Whose turn it is (a script that starts now goes on with it, over many frames).
    pub(crate) fn turn(&self) -> Option<Turn> {
        self.mcp.line.now.map(|n| n.0)
    }

    fn did_not_run(&mut self, at: Turn, calls: &[(String, Value)]) {
        let lost: Vec<_> = calls.iter().filter(|(name, args)| call_level(name, args) != Some(0)).collect();
        for (p, m) in self.mcp.line.meant.range_mut((Excluded(at), Unbounded)).flat_map(|(_, a)| a) {
            if lost.iter().any(|(name, args)| could_make(name, args, p, *m)) {
                *m = Meant::Gone;
            }
        }
    }

    /// Run one call of the assistant's, and bring what the edits behind it mean up to date. Only what the call
    /// can have changed is looked at (ISSUES #1032).
    pub(crate) fn own_call<T, E>(&mut self, name: &str, args: &Value, run: impl FnOnce(&mut Self) -> Result<T, E>) -> Result<T, E> {
        let Some(at) = self.turn() else { return run(self) };
        let after = (at.0, at.1 + 1);
        let mut behind = self.mcp.line.meant.split_off(&after);
        let mut open: Vec<(Place, Meant)> = [Place::Session, Place::File].map(|p| { let m = self.id_at(&p); (p, m) }).into();
        let mut there = None;
        for (p, m) in behind.values_mut().flatten().filter(|(_, m)| *m != Meant::Gone) {
            let now = if p.counted() {
                if *m != Meant::Nothing {
                    continue;
                }
                self.id_at(p)
            } else if let Some((_, now)) = open.iter().find(|o| o.0 == *p) {
                *now
            } else {
                open.push((p.clone(), self.id_at(p)));
                open[open.len() - 1].1
            };
            // (changed already, by someone else)
            if now != *m {
                *m = Meant::Gone;
            } else if p.counted() {
                self.add_there(there.get_or_insert_with(|| self.all_there(name, args)), p);
            }
        }
        self.mcp.line.meant.append(&mut behind);
        let out = run(self);
        let mut behind = self.mcp.line.meant.split_off(&after);
        let now: Vec<Meant> = open.iter().map(|(p, _)| self.id_at(p)).collect();
        let changed = |home: Place| open.iter().zip(&now).any(|(o, now)| o.0 == home && o.1 != *now);
        for (p, m) in behind.values_mut().flatten().filter(|(_, m)| *m != Meant::Gone) {
            if !p.counted() {
                if let Some(i) = open.iter().position(|o| o.0 == *p) {
                    *m = now[i];
                }
            } else if changed(p.counts_in()) || out.is_ok() && matches!(p, Place::Keyframe(of) if name == "set_automation" && envelope_named(of) == envelope_named(args)) {
                *m = self.id_at(p);
            } else if out.is_ok() && *m == Meant::Nothing {
                *m = self.id_at(p);
                if there.as_ref().is_some_and(|t| was_there(t, p, *m)) {
                    *m = Meant::Gone;
                }
            }
        }
        self.mcp.line.meant.append(&mut behind);
        if out.is_ok() {
            self.ran();
        }
        out
    }

    /// The tracks, clips and effects there are before the call (`move_clip`'s own clip, which that call puts
    /// under another number, left out).
    fn all_there(&self, name: &str, args: &Value) -> HashSet<(u8, u64)> {
        let moved = (name == "move_clip").then(|| args["track"].as_u64().zip(args["clip"].as_u64())).flatten();
        let mut all = HashSet::new();
        let rack = |all: &mut HashSet<(u8, u64)>, rack: &[crate::dsp::EffectSlot]| all.extend(rack.iter().map(|e| (2, e.uid)));
        for (i, t) in self.session.iter().flat_map(|s| &s.tracks).enumerate() {
            all.insert((0, t.id));
            rack(&mut all, &t.rack);
            for (_, c) in t.clips.iter().enumerate().filter(|(c, _)| moved != Some((i as u64, *c as u64))) {
                all.insert((1, c.id));
                rack(&mut all, &c.rack);
            }
        }
        self.session.iter().for_each(|s| rack(&mut all, &s.master.rack));
        self.cur().into_iter().for_each(|f| rack(&mut all, &f.rack));
        all
    }

    /// The keyframes there are in the envelope `p` counts, too.
    fn add_there(&self, there: &mut HashSet<(u8, u64)>, p: &Place) {
        if let Place::Keyframe(args) = p {
            there.extend(self.envelope_of(args).into_iter().flatten().map(|k| (3, id_of((envelope_named(args), k.0.to_bits())))));
        }
    }

    /// The keyframes of the envelope that set_curve's arguments name.
    fn envelope_of(&self, args: &Value) -> Option<&[(f64, f32)]> {
        use crate::keys::EnvTarget;
        let s = self.session.as_ref()?;
        let (track, _, param) = envelope_named(args);
        let target = if track == "master" {
            EnvTarget::MasterVol
        } else {
            let t = s.tracks.get(args["track"].as_u64()? as usize)?;
            let clip = args["clip"].as_u64().map(|c| t.clips.get(c as usize).map(|c| c.id));
            match (clip, param.as_str()) {
                (Some(c), "volume") => EnvTarget::ClipVol(c?),
                (Some(c), "pan") => EnvTarget::ClipPan(c?),
                (Some(c), "fade_in") => EnvTarget::FadeIn(c?),
                (Some(c), _) => EnvTarget::FadeOut(c?),
                (None, "volume") => EnvTarget::TrackVol(t.id),
                (None, "pan") => EnvTarget::TrackPan(t.id),
                (None, _) => EnvTarget::TrackParam(t.id, crate::mcp::lane_there(t, &param)? as u32),
            }
        };
        Some(crate::keys::env_of(s, target)?.0)
    }

    /// The time of the keyframe that set_curve's arguments name.
    pub(crate) fn keyframe_named(&self, args: &Value) -> Option<f64> {
        Some(self.envelope_of(args)?.get(args["keyframe"].as_u64()? as usize)?.0)
    }

    /// What is at `p` now.
    fn id_at(&self, p: &Place) -> Meant {
        #[cfg(test)]
        LOOKS.with(|n| n.set(n.get() + 1));
        let s = self.session.as_ref();
        let track = |i: usize| s?.tracks.get(i);
        let id = match p {
            Place::Session => s.map(|s| s.uid),
            Place::File => self.cur().map(|f| f.id),
            Place::Editor if self.mode == Mode::Multitrack => Some(id_of((true, s.map(|s| s.uid)))),
            Place::Editor => Some(id_of((false, self.cur().map(|f| f.id)))),
            Place::Preview => self.preview_next(),
            Place::LastCommand => crate::commands::all().position(|c| Some(c.id) == self.last_cmd.as_deref()).map(|i| i as u64),
            Place::Uses(u, on) => Some(self.used(*u, self.in_session(*on))),
            Place::Points(i) => track(*i).map(|t| {
                let points = |env: &[(f64, f32)]| env.iter().map(|k| (k.0.to_bits(), k.1.to_bits())).collect::<Vec<_>>();
                id_of((points(&t.vol_env), points(&t.auto.pan_env)))
            }),
            Place::Track(i) => track(*i).map(|t| t.id),
            Place::Clip(i, c) => track(*i).and_then(|t| t.clips.get(*c)).map(|c| c.id),
            Place::Slot(args, k) => self.mcp_rack(args).ok().and_then(|t| self.rack_slots(t)?.get(*k)).map(|e| e.uid),
            Place::Group(i) => s.and_then(|s| s.track_groups.get(*i)).map(|g| g.id),
            Place::Marker(i) => s.and_then(|s| s.markers.get(*i)).map(|m| id_of((&m.name, m.time.to_bits()))),
            Place::Lane(i, param) => track(*i).and_then(|t| {
                // (a key names its slot, whatever is there: ISSUES #1034)
                let key = if param.starts_with("fx.") { param.clone() } else { lane_key(t, param)? };
                crate::session::fx_place(&key).map_or(Some(0), |(slot, _)| t.rack.get(slot).map(|e| e.uid))
            }),
            Place::Keyframe(args) => self.keyframe_named(args).map(f64::to_bits),
            Place::Bus(name) => s.and_then(|s| s.tracks.iter().find(|t| t.bus && t.name.eq_ignore_ascii_case(name))).map(|t| t.id),
            Place::FileNamed(name) => self.file_named(name).map(|f| f.id),
        };
        id.map_or(Meant::Nothing, Meant::This)
    }

    /// Whether a command that works there works on the session now, not on the open file.
    fn in_session(&self, on: WorksOn) -> bool {
        on == WorksOn::Session || on != WorksOn::File && self.mode == Mode::Multitrack
    }

    /// What a command uses, as one number. `session`: it works there, not on the open file (where no track, clip
    /// or keyframe is selected).
    fn used(&self, u: Uses, session: bool) -> u64 {
        let s = self.session.as_ref().filter(|_| session);
        let f = self.cur().filter(|_| !session);
        match u {
            Uses::Tracks => id_of(s.map(|s| (s.tracks.get(s.selected_track).map(|t| t.id), &s.picked_tracks, s.master_selected))),
            Uses::Clips => id_of(s.map(|s| s.picked_clip_ids())),
            Uses::Keyframes => id_of(s.map(|s| {
                let sel = &self.multi_drag.key_sel;
                let env = sel.target.and_then(|t| crate::keys::env_of(s, t)).map_or(&[][..], |e| e.0);
                (sel.target, sel.idx.iter().map(|i| env.get(*i).map(|k| k.0.to_bits())).collect::<Vec<_>>())
            })),
            Uses::Effects => id_of(self.rack_target().map(|t| {
                let uids: Vec<u64> = self.rack_slots(t).into_iter().flatten().map(|e| e.uid).collect();
                let rack = match t {
                    crate::rack::RackTarget::File(id) | crate::rack::RackTarget::Clip(id) => id,
                    crate::rack::RackTarget::Track(i) => s.and_then(|s| s.tracks.get(i)).map_or(0, |t| t.id),
                };
                (rack, uids, self.picked_effects(t))
            })),
            Uses::Time => id_of((s.map(|s| bits(s.selection)), f.map(|f| (bits(f.selection), format!("{:?}", f.spec_sel), &f.enabled_ch)))),
            // (while it plays it moves by itself)
            Uses::Playhead if self.is_playing() => 0,
            Uses::Playhead => id_of((s.map(|s| s.cursor.to_bits()), f.map(|f| f.cursor.to_bits()))),
            Uses::Clipboard => id_of((
                self.clipboards.current,
                self.clipboard.as_ref().map(|d| (d.rate, d.ch.iter().map(|c| (c.as_ptr() as usize, c.len())).collect::<Vec<_>>())),
                self.clip_clipboard.as_ref().map(|c| (c.id, c.file_id, c.start.to_bits(), c.offset.to_bits())),
                self.extra.fx_clipboard.iter().map(|e| e.uid).collect::<Vec<_>>(),
            )),
            // (an edit not recorded yet, like a drag still going on, would be taken back too)
            Uses::Step => id_of((
                s.map(|s| {
                    let open = s.revision != self.session_hist_seen && self.session_hist.get(self.session_hist_pos).is_some_and(|h| h.1 != s.hist_state());
                    (self.session_hist_pos, self.session_steps, open)
                }),
                f.map(|f| (f.hist_pos, f.history.len(), f.version)),
            )),
            Uses::Script => id_of(&self.extra.script_doc.text),
        }
    }

    /// What of `used` the Allow window names: the selected tracks or clips, and the step Undo or Redo is for.
    pub(crate) fn used_words(&self, id: &str, on: WorksOn) -> String {
        let named = |kind: &str, names: Vec<&str>| {
            let list = names.iter().take(8).map(|n| format!("\"{}\"", crate::mcp::one_line(n))).collect::<Vec<_>>().join(", ");
            let more = if names.len() > 8 { format!(" and {} more", names.len() - 8) } else { String::new() };
            if names.is_empty() { format!(" (no {kind} selected)") } else { format!(" (selected {kind}{}: {list}{more})", if names.len() == 1 { "" } else { "s" }) }
        };
        let s = self.session.as_ref().filter(|_| self.in_session(on));
        let mut d = String::new();
        for u in crate::commands::uses(id).unwrap_or_default() {
            match (u, s) {
                (Uses::Tracks, Some(s)) => {
                    let group = id == "track.group" && !s.picked_tracks.is_empty();
                    let tracks = s.tracks.iter().enumerate().filter(|(i, t)| if group { s.picked_tracks.contains(&t.id) } else { *i == s.selected_track });
                    d += &named("track", tracks.map(|(_, t)| t.name.as_str()).collect());
                }
                (Uses::Clips, Some(s)) => {
                    let ids = s.picked_clip_ids();
                    d += &named("clip", s.tracks.iter().flat_map(|t| &t.clips).filter(|c| ids.contains(&c.id)).map(|c| c.name.as_str()).collect());
                }
                (Uses::Step, _) => {
                    let (at, steps): (usize, Vec<&str>) = match (s, self.cur()) {
                        (Some(_), _) => (self.session_hist_pos, self.session_hist.iter().map(|h| h.0.as_str()).collect()),
                        (None, Some(f)) => (f.hist_pos, f.history.iter().map(|h| h.0.as_str()).collect()),
                        _ => continue,
                    };
                    let step = if id == "edit.redo" { steps.get(at + 1) } else { steps.get(at).filter(|_| at > 0) };
                    d += &step.map_or(" (nothing to do)".into(), |l| format!(" (the step \"{}\")", crate::mcp::one_line(l)));
                }
                _ => {}
            }
        }
        d
    }

    /// The open file an assistant means by `name`: that very name, or the same without the extension.
    pub(crate) fn file_named(&self, name: &str) -> Option<&crate::app::AudioFile> {
        let stem = |n: &str| std::path::Path::new(n).file_stem().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        self.files.iter().find(|f| f.name == name).or_else(|| self.files.iter().find(|f| stem(&f.name) == stem(name)))
    }

    /// Everything the edits in `msg` depend on.
    fn places_of(&self, msg: &Value) -> Vec<Place> {
        let mut v = vec![];
        for (name, args) in each_request(msg).iter().filter(|_| is_edit(msg)).filter_map(tool_call) {
            let on = self.call_works_on(&name, &args);
            v.extend_from_slice(match on {
                WorksOn::Session => &[Place::Session],
                WorksOn::File => &[Place::File],
                WorksOn::Editor => &[Place::Editor],
                WorksOn::Both => &[Place::Session, Place::File],
                WorksOn::Preview => &[Place::Preview],
                WorksOn::Nothing => &[],
            });
            if name == "run_command" {
                const ALL: &[Uses] = &[Uses::Tracks, Uses::Clips, Uses::Keyframes, Uses::Effects, Uses::Time, Uses::Playhead, Uses::Clipboard, Uses::Step, Uses::Script];
                v.extend((args["id"] == crate::mcp::REPEAT_LAST).then_some(Place::LastCommand));
                let uses = crate::commands::uses(self.command_run(&name, &args)).unwrap_or(ALL);
                v.extend(uses.iter().map(|u| Place::Uses(*u, on)));
            }
            if runs_script(&name, &args) {
                self.places_of_script(&args, &mut v);
            }
            let number = |key: &str| args[key].as_u64().map(|n| n as usize);
            let word = |key: &str| args[key].as_str().map(str::trim);
            v.extend(["track", "to_track", "output", "send_to"].into_iter().filter_map(number).map(Place::Track));
            v.extend(number("track").zip(number("clip")).map(|(t, c)| Place::Clip(t, c)));
            v.extend(number("slot").map(|k| Place::Slot(json!({"track": args["track"], "clip": args["clip"]}), k)));
            v.extend(lane_named(&name, &args).map(|(i, param)| Place::Lane(i, param.to_ascii_lowercase())));
            let fixed = |n: &&str| ["master", "none"].iter().any(|f| f.eq_ignore_ascii_case(n));
            v.extend(["output", "send_to"].into_iter().filter_map(word).filter(|n| !fixed(n)).map(|n| Place::Bus(n.into())));
            v.extend(args["file"].as_str().filter(|_| name == "add_clip").map(|n| Place::FileNamed(n.into())));
            if name == "set_curve" {
                v.push(Place::Keyframe(args));
            }
        }
        v
    }

    /// All that a script can count (ISSUES #985), and the window's text when that is what runs.
    fn places_of_script(&self, args: &Value, v: &mut Vec<Place>) {
        let code = args["code"].as_str();
        if code.is_none() {
            v.push(Place::Uses(Uses::Script, WorksOn::Session));
        }
        let code = code.unwrap_or(&self.extra.script_doc.text);
        v.extend(code.contains("selection").then_some(Place::Uses(Uses::Time, WorksOn::Session)));
        v.extend(code.contains("playhead").then_some(Place::Uses(Uses::Playhead, WorksOn::Session)));
        let Some(s) = &self.session else { return };
        for (i, t) in s.tracks.iter().enumerate() {
            v.extend([Place::Track(i), Place::Points(i)]);
            v.extend((0..t.clips.len()).map(|c| Place::Clip(i, c)));
            v.extend((0..t.rack.len()).map(|k| Place::Slot(json!({"track": i}), k)));
        }
        v.extend((0..s.track_groups.len()).map(Place::Group));
        v.extend((0..s.markers.len()).map(Place::Marker));
    }
}

/// Was what `p` counts now (`m`) there before the call? Then it only moved to that number.
fn was_there(there: &HashSet<(u8, u64)>, p: &Place, m: Meant) -> bool {
    let Meant::This(id) = m else { return false };
    there.contains(&match p {
        Place::Track(_) => (0, id),
        Place::Clip(..) => (1, id),
        Place::Slot(..) | Place::Lane(..) => (2, id),
        Place::Keyframe(args) => (3, id_of((envelope_named(args), id))),
        // (a name is for whatever the call gave it to)
        _ => return false,
    })
}
