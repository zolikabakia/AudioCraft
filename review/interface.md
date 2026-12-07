# Code review findings: Interface

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 39. The Leveler graph panics for a negative maximum gain (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Leveler graph's curve (`dsp::leveler_curve`) limits by the bound's size with `audio::fit`. Test: `tests_review::item39_leveler_graph_with_a_negative_maximum`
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
- **Fixed:** 2026-12-05, commit `8617e7b0`: the pitch display's range and the frequency zoom use `audio::fit`. Test: `tests_review::item40_a_very_low_rate_frequency_axis_zooms`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/ui_wave.rs:1462-1463`: `pitch_min_hz.clamp(16.0, nyq * 0.5)` and `pitch_max_hz.clamp(40.0, nyq)`
cross for a file below 64 Hz / 80 Hz; `src/ui_wave.rs:180-182` (`zoomed`): `clamp(1.06f32.ln(), full)`
crosses when the Nyquist frequency is below the display's floor. The WAV reader refuses only a
rate of 0, and low-rate WAVs exist (sensor and scientific data). **Fix:** `audio::fit` at these
places (its doc already names this case). Test: open a 50 Hz WAV, show the pitch display and
zoom the frequency axis.

### - [x] 136. Diagnostics repairs or deletes in the wrong file (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: Diagnostics' results are kept with the file and audio they were found in and let go when either changes; Mark All sorts the markers. Test: none (panel)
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
- **Fixed:** 2026-12-05, commit `8617e7b0`: a marker renamed, moved or removed in the Markers panel marks the session changed (and the undo safety net records it). Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:852`: removing (`markers.remove(i)`), renaming or retiming a marker writes into
`s.markers` without `s.touch()`, and `Session::unsaved()` is false unless `dirty` is set. Delete a marker
in a saved session and close AudioCraft: no Save Changes question, and the file still has the marker.

**Fix:** call `s.touch()` (and record an undo step, item 138) whenever a marker row changes or is
removed. **Test:** open a session, remove a marker through `markers_panel`'s path: `unsaved()` is true.

### - [x] 139. Showing the Properties panel changes the selected track and clip (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: Height and Clip Gain are written back only when changed, in the ranges the other controls allow. Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:967`: Track Height is written back every frame as `h.clamp(50, 220)`, while drag-resize
allows 40..600 (`src/ui_multi.rs:3718`); Clip Gain goes through `prop_number(.., -60..=24)`, which
writes back a clamped value even when nothing was typed, while gain dragging allows -96 dB and Clip Gain
Up +48 dB. A 400 px track snaps to 220 px (not marked changed); a clip at -80 dB jumps to -60 dB, 20 dB
louder, which the undo safety net records as an "Edit".

**Fix:** write back only when the field really changed, with the same ranges as the other controls.
**Test:** with height 400 and gain -80 dB, one run of the properties panel leaves both unchanged.

### - [x] 140. Dragging a clip below the last track adds several tracks (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a Move drag makes at most one track below the last (`multi_drag.new_track`), reuses it while the pointer stays below, and removes it again when the clip leaves it empty. Test: `tests_review::item140_one_new_track_per_drag`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/ui_multi.rs:4400`: every drag frame with the pointer below the last row runs
`s.add_track(stereo)` again; each new track is one default height, so a pointer further down stays below
the last row and the next frame adds another. Dragging 300 px below and wiggling leaves three tracks,
two empty, even after dragging back up.

**Fix:** create at most one track per drag (remember it in `multi_drag`, reuse it, remove it if the clip
leaves it before release). **Test:** two drag frames 300 px below the last lane raise the track count by
exactly one.

### - [x] 146. The Properties panel scans the whole file every frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the Properties panel's peak is worked out once per audio (`panels::peak_of`). Test: `tests_review::item146_peak_once_per_audio`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:1007`: in the Waveform editor `prop_text(.., audio::db(f.data.peak()))` folds over every
sample once per frame; with a 1-hour file and playback (60 fps) the playhead and meters stutter.

**Fix:** cache the peak per `data` pointer, or take it from the peak pyramid's top level. **Test:** two
frames with unchanged data make at most one `peak()` call.

### - [x] 147. `sync_engine` clones and compares the file rack every frame under the engine lock (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `sync_engine` keeps the rack it last handed over with the engine's rack generation (`Shared::rack_gen`); an unchanged rack only updates gains and mix (`set_rack_opts`), and is compared outside the engine's lock. Test: `tests_review::item147_an_unchanged_rack_is_not_copied_each_frame`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/app.rs:4110`: in the Waveform editor `sync_engine` copies the file's rack every frame (plug-in
state blobs included) and compares it with the engine's copy while holding the lock the audio callback
needs (item 2). Two VST3s with 500 KB of state: about 1 MB cloned and compared per frame under
`shared.lock()`. Same family as item 133.

**Fix:** a rack revision counter on `AudioFile`; call `set_rack` only when it changes, never clone or
compare under the lock. **Test:** two `sync_engine` calls with an unchanged rack do no `rack.clone()`.

### - [x] 148. Statistics and Frequency Analysis rescan while a selection is dragged (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): Amplitude Statistics and Frequency Analysis keep their numbers while a selection is dragged and work them out when the mouse is let go (`dialogs::recompute_now`). Test: `tests_review::item148_no_rescans_while_dragging`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/dialogs.rs:2786`: `dsp::stats(&data, a, b)` and `average_spectrum` run over the whole selection on
the UI thread whenever (data, a, b) changes, so every frame of a drag. Dragging over 30 minutes of
stereo freezes the window.

**Fix:** compute on a worker keyed by the latest selection (drop stale results), or wait for the drag to
end. **Test:** two frames with different selection ends start at most one background job and never
block the UI thread.

### - [x] 149. The Diagnostics click scan can freeze on loud noisy audio (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the click scan's local level is a running sum over its sliding window (O(n) in all), not a sum per loud sample. Test: `tests_review::item149_click_scan_on_noise_is_quick` (1 M samples of noise)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/dock.rs:3005`: for every sample whose prediction error is above 0.2, `diagnose` (kind 0) computes an
RMS over 512 samples: O(n × 512) on the UI thread when most samples pass, as in distorted guitar or
noise.

**Fix:** a running sum of squares over the window, and the scan on a worker with progress. **Test:**
`diagnose` on 1 M samples of full-scale white noise finishes within a fixed time.

### - [x] 151. Free disk space is queried on the UI thread every second (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): free disk space is asked on a helper thread and shown when it comes; never asked again while one question is out (`Monitor::tick_with`). Test: `tests_review::item151_free_space_is_asked_on_the_side`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 6)

`src/sysinfo.rs:46`: the status bar asks for free space on the current file's folder once a second
(`src/layout.rs:2318`, `GetDiskFreeSpaceExW`/`statvfs`). For a file on a network share that dropped
(VPN, sleeping NAS) each call can block for seconds: the window freezes again and again.

**Fix:** query on a background thread and show the last value, or skip network paths. **Test:** with a
disk-free stand-in that sleeps 2 s, `tick` returns at once with the previous value.

### - [x] 152. "Add Stereo Track Below" clones the clicked track (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): "Add Stereo Track Below" adds a fresh stereo track (`Session::add_track`) and moves it below. Test: `tests_review::item152_153_track_add_and_delete_are_clean`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/ui_multi.rs:2887`: it keeps the source's mono/stereo and bus flags, arm and solo, input, sends,
automation and EQ, clearing only clips and rack. Below an armed mono vocal it adds an armed mono track
on the same input; below a bus, a second bus.

**Fix:** `Session::add_track(true)` for fresh defaults, then move it to `ti + 1`. **Test:** the added
track is stereo, not a bus, not armed, with no automation.

### - [x] 153. The header menu's Delete Track differs from Edit > Delete Track (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the header menu, Edit > Delete Track and the assistant's `remove_track` share `Session::delete_track` (bus outputs and sends back to the Master, picks and clip selections let go, the selection stays near) and `App::forget_track_windows`. Test: `tests_review::item152_153_track_add_and_delete_are_clean`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); also through MCP `remove_track`

`src/ui_multi.rs:2899`: it sets `selected_track = 0` instead of the neighbouring track and leaves
`picked_tracks`, `selected_clip` and `selected_clips` naming the removed track's ids, so a following
rack action or Delete acts on track 1.

**Fix:** share track.delete's logic (keep the index nearby, clear picks, clip selection and the rack
window of item 141). **Test:** delete through the menu path: `selected_track` is the old index clamped
and `picked_tracks` no longer holds the removed id.

### - [x] 154. Middle ellipsis measures one string per character (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `middle_ellipsis_by` finds how much to keep by halving (about log2(n) measures). Test: `tests_review::item154_middle_ellipsis_measures_little`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:1527`: `middle_ellipsis_by` shortens a name a character at a time, laying out a fresh
string each step, for every row, every frame, and fills egui's galley cache with one-off strings. Fifty
clips with 200-character names: about 10 000 layouts per frame.

**Fix:** binary-search `keep`, or cache per (text, width). **Test:** a 200-character name takes at most
about 10 measure calls.

### - [x] 155. The Media Browser lists the current drive twice (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the drive list and the current drive are both `C:\` (`panels::drive_values`), and a pick goes to the drive as listed. Test: `tests_review::item155_the_current_drive_is_listed_once`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:704`: entries hold `"C:\\"` but `drive` is the prefix `"C:"`, so the current drive is
never found and is added again; picking a drive then goes to `"D:\\" + "\\"`.

**Fix:** compare with the backslash added (or store values without it) and build the path from the
value as it is. **Test:** with drives [C:\, D:\] and dir C:\x, the list holds one C:.

### - [x] 156. Session commands create a session when none is open (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): session commands that need a session say "Open a multitrack session first." (`App::need_session`); only the add-track commands make one. Test: `tests_review::item156_session_commands_make_no_session`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/commands.rs:1913`: many session commands (track.delete, clip.duplicate, clip.fade_in,
clip.crossfade, track.rename, metronome.*) call `ensure_session()` before any check. Run from the
palette, a shortcut or MCP with no session, they create an "Untitled Session 1" at 48 kHz, even when the
command then fails, and later Mixer or Multitrack actions use it.

**Fix:** return "Open a multitrack session first." and create sessions only in commands meant to.
**Test:** `exec("track.delete")` with no session returns Err and `session` stays None.

### - [x] 157. Track header and Diagnostics actions are not commands (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `track.add_below`, `track.minimize`, `track.height_small`/`_medium`/`_large`, `diagnostics.scan` and `diagnostics.repair_all` are registered; the track header's menu and the Diagnostics panel's buttons run them (its state moved from egui's memory into the app), and docs/COMMANDS.md is regenerated. Test: `tests_review::item157_header_and_diagnostics_actions_are_commands`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/ui_multi.rs:2886`: Add Stereo Track Below, Minimize/Restore Track and Height Small/Medium/Large in
the track header's menu, and Diagnostics' Scan and Repair All, are not registered in
`src/commands.rs`, so the palette, MCP, `--list-commands` and docs/COMMANDS.md don't have them.
AGENTS.md: every feature is a command runnable through `App::exec`.

**Fix:** register them (e.g. `track.add_below`, `track.minimize`, `track.height_small`/`_medium`/
`_large`), route the menu through `exec`, regenerate docs/COMMANDS.md. **Test:**
`commands::find("track.add_below")` is Some and `exec` runs it.

### - [x] 266. A stepped number field can store a value above its maximum (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `number` snaps to its step first and limits after (`fx_ui::snap_number`). Test: `tests_review::item266_a_stepped_number_stays_below_its_maximum`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/fx_ui.rs:301`: `number` clamps to `lo..=hi`, then snaps to `lo + round((x - lo) / step) * step`,
which can round past `hi` when `hi - lo` is not a multiple of `step`: lo 2, hi 9, step 2 and 9 typed
stores 10. `count_slider` (`:326`) snaps first, then clamps.

**Fix:** clamp after snapping, as `count_slider` does. **Test:** `number` with lo 2, hi 9, step 2 and
input 9 stores at most 9.
