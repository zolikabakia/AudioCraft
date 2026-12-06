# Code review findings: Interface

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 39. The Leveler graph panics for a negative maximum gain (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the Leveler graph's curve (`dsp::leveler_curve`) limits by the bound's size with `audio::fit`. Test: `tests_review::item39_leveler_graph_with_a_negative_maximum`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:2343`: the Leveler's response graph (UI thread) does
`(target - x).clamp(-*max_gain_db, *max_gain_db)`. The UI keeps `max_gain_db` positive, but a value
from a session file is not checked (item 34): a negative one makes `clamp`'s bounds cross and the
program panics when the effect's window draws. AGENTS.md: no `clamp` with bounds that can cross.
**Fix:** `audio::fit` (or `.abs()` the bound), plus item 34. Test: the graph function with
`max_gain_db = -6` returns.

### - [x] 40. A very low sample rate panics the spectral and pitch displays (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the pitch display's range and the frequency zoom use `audio::fit`. Test: `tests_review::item40_a_very_low_rate_frequency_axis_zooms`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/ui_wave.rs:1462-1463`: `pitch_min_hz.clamp(16.0, nyq * 0.5)` and `pitch_max_hz.clamp(40.0, nyq)`
cross for a file below 64 Hz / 80 Hz; `src/ui_wave.rs:180-182` (`zoomed`): `clamp(1.06f32.ln(), full)`
crosses when the Nyquist frequency is below the display's floor. The WAV reader refuses only a
rate of 0, and low-rate WAVs exist (sensor and scientific data). **Fix:** `audio::fit` at these
places (its doc already names this case). Test: open a 50 Hz WAV, show the pitch display and
zoom the frequency axis.

### - [x] 70. Decoder probes can hang the window (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `-version` probes stop the program after 5 s (`ffmpeg::probe_version`). Test: `tests_review::item70_a_hanging_decoder_probe_is_stopped`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/ffmpeg.rs:99`: `version()` and `usable()` run the program with `-version` and wait with no limit,
on the UI thread for Test Selected (`src/prefs_ui.rs:1245`), Detect (`src/video.rs:311`) and
`src/app.rs:2279`. Browsing to the wrong `.exe` (a GUI tool, a wrapper waiting for input) and
clicking Test Selected hangs AudioCraft.

**Fix:** spawn, wait with a deadline (`try_wait` loop for about 5 s, then kill), and run the probes on
a worker. **Test:** `version()` of a helper that sleeps 60 s returns "does not run" in under 10 s.

### - [x] 136. Diagnostics repairs or deletes in the wrong file (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Diagnostics' results are kept with the file and audio they were found in and let go when either changes; Mark All sorts the markers. Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/dock.rs:2096`: the Diagnostics panel keeps its scan results (`diag_found`, frame ranges) in egui
memory, and only changing the Effect picker clears them; switching files or editing the scanned file
does not. Scan file A for silence, switch to file B, click Delete All: A's frame ranges are cut out of B
(in one undo step). The same happens after scanning A and then trimming its start. Mark All also
appends markers without sorting, so next/previous marker jump in the wrong order.

**Fix:** store the file id and the `data` pointer with the results; clear them (or disable
Repair/Delete/Mark All) when either changes; sort markers after Mark All. **Test:** scan a file, make
another file current, run the repair path: B is unchanged and the results list is empty.

### - [x] 137. Markers panel edits in Multitrack are never saved (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): a marker renamed, moved or removed in the Markers panel marks the session changed (and the undo safety net records it). Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:852`: removing (`markers.remove(i)`), renaming or retiming a marker writes into
`s.markers` without `s.touch()`, and `Session::unsaved()` is false unless `dirty` is set. Delete a marker
in a saved session and close AudioCraft: no Save Changes question, and the file still has the marker.

**Fix:** call `s.touch()` (and record an undo step, item 138) whenever a marker row changes or is
removed. **Test:** open a session, remove a marker through `markers_panel`'s path: `unsaved()` is true.

### - [x] 138. Marker and metronome edits are outside Undo (Medium)

- **Status:** Fixed in part, see #290
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the rest: a file's markers are kept with each step of its history; a marker change is a step of its own (or part of an edit made with it), and Undo/Redo bring the markers back. Test: `tests_review::item138_file_markers_are_in_undo`
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): session markers and the metronome are in undo steps; a single file's markers are not yet in its history. Test: `tests_review::item138_the_metronome_is_in_undo`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/session.rs:784`: `HistState` holds only tracks, master, master_db and groups. Session markers (Add
Marker, the Markers panel) and the metronome (`metronome.*` commands, its volume/pan knobs) change
without a step, and Waveform markers (ruler drag, right-click delete at `src/ui_wave.rs:962`, Mark Audio,
Diagnostics Mark All) are outside the file history too. Move a clip, then Tempo Up, then Ctrl+Z: the
clip jumps back and the tempo stays.

**Fix:** add `markers` and `metronome` to `HistState`; give marker edits in both editors an undo step
(for files, keep markers with each history entry). **Test:** push a clip move, run
`metronome.tempo_up`, `undo()`: the bpm is back and the clip has not moved.

### - [x] 139. Showing the Properties panel changes the selected track and clip (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Height and Clip Gain are written back only when changed, in the ranges the other controls allow. Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:967`: Track Height is written back every frame as `h.clamp(50, 220)`, while drag-resize
allows 40..600 (`src/ui_multi.rs:3718`); Clip Gain goes through `prop_number(.., -60..=24)`, which
writes back a clamped value even when nothing was typed, while gain dragging allows -96 dB and Clip Gain
Up +48 dB. A 400 px track snaps to 220 px (not marked changed); a clip at -80 dB jumps to -60 dB, 20 dB
louder, which the undo safety net records as an "Edit".

**Fix:** write back only when the field really changed, with the same ranges as the other controls.
**Test:** with height 400 and gain -80 dB, one run of the properties panel leaves both unchanged.

### - [ ] 140. Dragging a clip below the last track adds several tracks (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/ui_multi.rs:4400`: every drag frame with the pointer below the last row runs
`s.add_track(stereo)` again; each new track is one default height, so a pointer further down stays below
the last row and the next frame adds another. Dragging 300 px below and wiggling leaves three tracks,
two empty, even after dragging back up.

**Fix:** create at most one track per drag (remember it in `multi_drag`, reuse it, remove it if the clip
leaves it before release). **Test:** two drag frames 300 px below the last lane raise the track count by
exactly one.

### - [x] 141. The Rack Effect window follows a track index, not a track (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the Rack Effect window follows its track by id each frame and closes when it goes (`App::follow_rack_window`); a session switch closes it. Test: `tests_review::item141_the_rack_window_follows_its_track`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); also through MCP `remove_track`

`src/ui_multi.rs:2999`: the Rack Effect window, the rack's picked effects and `rack_generic` are keyed
by `RackTarget::Track(ti)`, and deleting, moving or undoing tracks never updates them (track.delete,
`src/commands.rs:1918`; the header menu, `src/ui_multi.rs:2899`; `delete_picked_tracks`, `:388`; a track
move, `:2966`; Undo). Open slot 0 of track 2, delete track 1: the window now edits slot 0 of the old
track 3.

**Fix:** key them by track id (as `track_eq_window` already is), or clear them in every path that
removes or reorders tracks and in `restore_session_hist`. **Test:** open `rack_window` on Track(2),
remove track 1, run `rack_windows`: the window is closed or still edits the original track.

### - [x] 142. Undo keeps a keyframe selection by index: Delete removes other keyframes (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): undo, redo and history restores clear the keyframe selection. Test: `tests_review::item142_keyframe_selections_are_dropped_on_undo_and_session_switch`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/app.rs:2623`: `multi_drag.key_sel` holds (target, index list); `end_session_drags` and
`restore_session_hist` neither clear nor remap it, and `delete_selected_keys` (`src/keys.rs:1139`)
removes whatever sits at those indices. Select keyframes C and D, undo the step that added B, press
Delete: the wrong points go.

**Fix:** clear `key_sel` (or rebuild it by keyframe time) in undo, redo and `restore_session_hist`.
**Test:** select indices 2 and 3, undo, `delete_selected_keys`: the keyframes equal the state before
the undo.

### - [x] 143. A clip with a negative length panics when its envelope is clicked (Medium)

- **Status:** Fixed
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. All four `ui_multi.rs` sites use `c.len.max(0.0)`, and `sanitize_loaded` repairs clips on load. Confirmed complete by round 2, part 6.

`src/ui_multi.rs:4161` (and `:4182`, `:4779`, `:4797`): `(t - c.start).clamp(0.0, c.len)` panics when
`c.len < 0`. The native loader (`src/app.rs:4893`) takes clips unchecked, and the hit rect gives such a
clip a 2 px target (`x1.max(x0 + 2.0)`, `:3068`). A session with `"len": -1.0`: show envelopes, click
the clip's line, the UI thread panics. AGENTS.md: no `clamp` whose bounds can cross.

**Fix:** `audio::fit` or `.clamp(0.0, c.len.max(0.0))` here; refuse or repair a non-finite or
non-positive `len` on load (with item 41). **Test:** a session with `len = -1` opens, and adding an
envelope point to that clip does not panic (or the clip is refused at load).

### - [x] 144. Delete Silence copies the whole file once per pause (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Delete Silence and Diagnostics' Delete All cut every range in one pass (`AudioData::without_ranges`). Test: `tests_review::item144_cutting_many_ranges_at_once_matches_one_by_one`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/procs.rs:101`: `delete_silence` runs `out = out.without(cs, ce)` once per quiet span, each copying
the whole file, on the UI thread (`src/dialogs.rs:2601`); Diagnostics' Delete All (`src/dock.rs:2156`)
loops the same way. A 1-hour stereo podcast with 2000 pauses copies terabytes; the window hangs.

**Fix:** build the result in one pass, copying the kept ranges into one new buffer per channel.
**Test:** `delete_silence` with N spans makes one copy per channel, with the same output as today.

### - [x] 145. Fade and Gain Envelope sort the curve for every sample (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the envelope's points are sorted once, not per sample. Test: existing envelope tests
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/procs.rs:7`: `curve_at` does `points.to_vec()` and `sort_by` on every call, and `envelope` calls
it for every sample of every channel (`src/dialogs.rs:2588`, via `App::process`), on the UI thread. A
10-minute stereo file costs about 57 million allocations and sorts; the window freezes for many seconds.

**Fix:** sort once in `envelope` and walk the points with a moving index (or binary search). **Test:**
`envelope` over 1 M frames with 5 points makes no allocation per sample and gives the same output.

### - [ ] 146. The Properties panel scans the whole file every frame (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:1007`: in the Waveform editor `prop_text(.., audio::db(f.data.peak()))` folds over every
sample once per frame; with a 1-hour file and playback (60 fps) the playhead and meters stutter.

**Fix:** cache the peak per `data` pointer, or take it from the peak pyramid's top level. **Test:** two
frames with unchanged data make at most one `peak()` call.

### - [ ] 147. `sync_engine` clones and compares the file rack every frame under the engine lock (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/app.rs:4110`: in the Waveform editor `sync_engine` copies the file's rack every frame (plug-in
state blobs included) and compares it with the engine's copy while holding the lock the audio callback
needs (item 2). Two VST3s with 500 KB of state: about 1 MB cloned and compared per frame under
`shared.lock()`. Same family as item 133.

**Fix:** a rack revision counter on `AudioFile`; call `set_rack` only when it changes, never clone or
compare under the lock. **Test:** two `sync_engine` calls with an unchanged rack do no `rack.clone()`.

### - [ ] 148. Statistics and Frequency Analysis rescan while a selection is dragged (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/dialogs.rs:2786`: `dsp::stats(&data, a, b)` and `average_spectrum` run over the whole selection on
the UI thread whenever (data, a, b) changes, so every frame of a drag. Dragging over 30 minutes of
stereo freezes the window.

**Fix:** compute on a worker keyed by the latest selection (drop stale results), or wait for the drag to
end. **Test:** two frames with different selection ends start at most one background job and never
block the UI thread.

### - [ ] 149. The Diagnostics click scan can freeze on loud noisy audio (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/dock.rs:3005`: for every sample whose prediction error is above 0.2, `diagnose` (kind 0) computes an
RMS over 512 samples: O(n × 512) on the UI thread when most samples pass, as in distorted guitar or
noise.

**Fix:** a running sum of squares over the window, and the scan on a worker with progress. **Test:**
`diagnose` on 1 M samples of full-scale white noise finishes within a fixed time.

### - [ ] 151. Free disk space is queried on the UI thread every second (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/sysinfo.rs:46`: the status bar asks for free space on the current file's folder once a second
(`src/layout.rs:2318`, `GetDiskFreeSpaceExW`/`statvfs`). For a file on a network share that dropped
(VPN, sleeping NAS) each call can block for seconds: the window freezes again and again.

**Fix:** query on a background thread and show the last value, or skip network paths. **Test:** with a
disk-free stand-in that sleeps 2 s, `tick` returns at once with the previous value.

### - [ ] 152. "Add Stereo Track Below" clones the clicked track (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/ui_multi.rs:2887`: it keeps the source's mono/stereo and bus flags, arm and solo, input, sends,
automation and EQ, clearing only clips and rack. Below an armed mono vocal it adds an armed mono track
on the same input; below a bus, a second bus.

**Fix:** `Session::add_track(true)` for fresh defaults, then move it to `ti + 1`. **Test:** the added
track is stereo, not a bus, not armed, with no automation.

### - [ ] 153. The header menu's Delete Track differs from Edit > Delete Track (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); also through MCP `remove_track`

`src/ui_multi.rs:2899`: it sets `selected_track = 0` instead of the neighbouring track and leaves
`picked_tracks`, `selected_clip` and `selected_clips` naming the removed track's ids, so a following
rack action or Delete acts on track 1.

**Fix:** share track.delete's logic (keep the index nearby, clear picks, clip selection and the rack
window of item 141). **Test:** delete through the menu path: `selected_track` is the old index clamped
and `picked_tracks` no longer holds the removed id.

### - [ ] 154. Middle ellipsis measures one string per character (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:1527`: `middle_ellipsis_by` shortens a name a character at a time, laying out a fresh
string each step, for every row, every frame, and fills egui's galley cache with one-off strings. Fifty
clips with 200-character names: about 10 000 layouts per frame.

**Fix:** binary-search `keep`, or cache per (text, width). **Test:** a 200-character name takes at most
about 10 measure calls.

### - [ ] 155. The Media Browser lists the current drive twice (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:704`: entries hold `"C:\\"` but `drive` is the prefix `"C:"`, so the current drive is
never found and is added again; picking a drive then goes to `"D:\\" + "\\"`.

**Fix:** compare with the backslash added (or store values without it) and build the path from the
value as it is. **Test:** with drives [C:\, D:\] and dir C:\x, the list holds one C:.

### - [ ] 156. Session commands create a session when none is open (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/commands.rs:1913`: many session commands (track.delete, clip.duplicate, clip.fade_in,
clip.crossfade, track.rename, metronome.*) call `ensure_session()` before any check. Run from the
palette, a shortcut or MCP with no session, they create an "Untitled Session 1" at 48 kHz, even when the
command then fails, and later Mixer or Multitrack actions use it.

**Fix:** return "Open a multitrack session first." and create sessions only in commands meant to.
**Test:** `exec("track.delete")` with no session returns Err and `session` stays None.

### - [ ] 157. Track header and Diagnostics actions are not commands (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/ui_multi.rs:2886`: Add Stereo Track Below, Minimize/Restore Track and Height Small/Medium/Large in
the track header's menu, and Diagnostics' Scan and Repair All, are not registered in
`src/commands.rs`, so the palette, MCP, `--list-commands` and docs/COMMANDS.md don't have them.
AGENTS.md: every feature is a command runnable through `App::exec`.

**Fix:** register them (e.g. `track.add_below`, `track.minimize`, `track.height_small`/`_medium`/
`_large`), route the menu through `exec`, regenerate docs/COMMANDS.md. **Test:**
`commands::find("track.add_below")` is Some and `exec` runs it.

### - [x] 260. Auto Heal that heals nothing undoes the wrong edit (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Auto Heal runs only in the Waveform editor and checks it can heal before recording a step (`procs::can_auto_heal`). Test: `tests_review::item260_auto_heal_that_heals_nothing_changes_nothing`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/menus.rs:287`: `auto_heal` always pushes a file step through `process` and, if nothing was healed,
calls `self.undo()`. In the Multitrack editor (Ctrl+U, the palette and MCP have no mode check)
`undo()` takes back the session's last edit instead, and the hidden file keeps a junk "Auto Heal"
step and shows as changed. In the Waveform editor the push clears the redo stack and, at the undo
limit, drops the oldest step and the saved mark. Example: select 50 ms at the start of a file, switch
to Multitrack, move a clip, press Ctrl+U: "not enough audio", and the clip move is undone.

**Fix:** run `procs::auto_heal` on a copy first and push only when it returns true; refuse the command
outside the Waveform editor. **Test:** with a session step pushed and a file selection at frame 0,
`exec("process.auto_heal")` in Multitrack leaves `session_hist_pos` and the file's `history.len()`
unchanged.

### - [x] 261. A keyframe selection survives opening another session (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `forget_session_work` clears the keyframe selection, rack drag, picked effects and track rack window. Test: `tests_review::item142_keyframe_selections_are_dropped_on_undo_and_session_switch`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/app.rs:4839`: `forget_session_work` does not clear `multi_drag.key_sel` or `rack_drag`
(`finish_close_after` does). The pruning in `src/keys.rs:833` only checks that the envelope exists
and is long enough; a Master target always exists, and clip ids restart in a new session, so
`ClipVol(id)` targets can collide too. Select two Master volume keyframes in session A, open session
B with Ctrl+O or Open Recent and press Delete: B's Master keyframes 0 and 1 are removed. The Rack
Effect window keyed by track index (item 141) also carries over a session replacement.

**Fix:** clear `key_sel`, `key_sel_seen`, `rack_drag`, the rack selection and the rack window in
`forget_session_work`. **Test:** with `key_sel` = `MasterVol` [0, 1], `try_load_session` on a session
whose master has 3 keys, then `delete_selected_keys()` returns false and the envelope keeps 3 points.

### - [x] 264. Reveal in Explorer fails for paths with spaces or commas (unconfirmed) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Explorer gets `/select,"path"` as its exact command line; explorer, open and xdg-open run by full path. Test: `tests_review::item264_reveal_keeps_the_whole_path`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/sysui.rs:67`: the argument `/select,C:\My Music\a.wav` contains a space, so Rust's argument
quoting wraps the whole switch in quotes, which explorer does not read as `/select` (it opens a
default folder); a comma in the path splits it. Revealing "C:\Users\me\My Music\Smith, John\take.wav"
opens another folder. Also `explorer`, `open` and `xdg-open` are found by bare name, so on Windows the
program's own folder is searched first (the class of items 135, 162 and 193). Not yet confirmed by
running it.

**Fix:** on Windows `raw_arg(format!("/select,\"{}\"", path))` or `SHOpenFolderAndSelectItems`, and run
`%SystemRoot%\explorer.exe` by full path. **Test:** factor out the argument builder; for a path with a
space and a comma the raw command line is `/select,"<path>"`.

### - [x] 266. A stepped number field can store a value above its maximum (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `number` snaps to its step first and limits after (`fx_ui::snap_number`). Test: `tests_review::item266_a_stepped_number_stays_below_its_maximum`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/fx_ui.rs:301`: `number` clamps to `lo..=hi`, then snaps to `lo + round((x - lo) / step) * step`,
which can round past `hi` when `hi - lo` is not a multiple of `step`: lo 2, hi 9, step 2 and 9 typed
stores 10. `count_slider` (`:326`) snaps first, then clamps.

**Fix:** clamp after snapping, as `count_slider` does. **Test:** `number` with lo 2, hi 9, step 2 and
input 9 stores at most 9.

### - [ ] 290. Multitrack M marker is lost by the next Undo (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:3324`: markers are now in the session undo history, but `add_marker` only sets
`s.dirty = true`; no `s.touch()` or `session_push`. Move a clip, press M, Ctrl+Z: the step restored
predates the marker, so it disappears, and Redo restores a step without it too.

**Fix:** call `s.touch()` (or `session_push("Add Marker")`) as marker.delete and marker.import do.
**Test:** add a marker with M after an edit; Undo removes only the marker, Redo brings it back.
