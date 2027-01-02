# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2027-01-02: 32 open issues** (0 High, 8 Medium, 24 Low; 11 open, 21 fixed in part, 0 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 893 | MCP | Medium | A script over the edit or print limit can still be applied when pcall catches the error | Open | 2026-12-30 |  |
| 1036 | MCP | Medium | After the person denies an assistant's add_track, a waiting edit meant for it can change another track | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1037 | MCP | Low | An edit sent after one that opens a new file is refused, though the person allowed both | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1043 | MCP | Low | A script that sets the playhead or the selection to where it was at the start does not move it back | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1044 | MCP | Low | The Allow window does not show the name write_script gives the script | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1046 | MCP | Medium | A waiting Delete Track from an assistant deletes whichever track is selected by then | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1047 | MCP | Medium | A waiting Undo from an assistant takes back the person's own newer step | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1048 | MCP | Low | A waiting edit that names a bus or a file can mean another one by then | Fixed in part | 2027-01-01 | 2027-01-02 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 881 | Files: open, import, export | Low | Finder opens: the dedupe compares path text; the CI open-files step can never fail | Fixed in part | 2026-12-24 | 2026-12-24 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Fixed in part | 2026-12-08 | 2026-12-24 |
| 1049 | Effects and plug-ins | Low | A plug-in with a setting it no longer has loads its whole saved state again at every knob move | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1050 | Effects and plug-ins | Medium | An export follows a fast effect lane up to 5 dB off | Fixed in part | 2027-01-01 | 2027-01-02 |
| 1055 | Interface | Medium | A session saved while a file is still being read can be closed without the file, unasked | Open | 2027-01-02 |  |
| 1056 | Interface | Medium | An export or bounce made while an inserted file is being read leaves it out without a word | Open | 2027-01-02 |  |
| 1057 | Interface | Low | A bounce that finishes after an Undo cuts off Redo | Open | 2027-01-02 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Fixed in part | 2026-12-09 | 2026-12-24 |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Fixed in part | 2026-12-21 | 2026-12-24 |
| 868 | Tests and startup | Low | The rare failures #747, #748 and #763 are still unexplained after 1.0.2 | Fixed in part | 2026-12-24 | 2026-12-24 |
| 882 | CI | Low | The macOS open-files CI step checks only that a path arrived, not which one; the Finder-launch timing needs a real Mac | Fixed in part | 2026-12-24 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Fixed in part | 2026-11-26 | 2026-12-24 |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Fixed in part | 2026-12-08 | 2026-12-24 |

## Audio engine (1: 1 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2027-01-02: DECIDED by the person: fix the memory. Plan: keep View > Show RMS (it uses the mean square) and store the overview more compactly: AudioCraft's own buckets of three half floats (6 bytes a channel instead of 12; min and max rounded outwards, so no peak ever looks smaller), converted part by part while building, so that craft's large copy never stands beside it whole. Check who reads exact min/max (`Peaks::range`, `Peaks::levels`, the cache file in `peakcache.rs`) and keep old cache files readable or build them anew. Measure a 2-hour stereo overview and the drawing speed before and after. If it can't be exact or fast enough, write why here and leave the option: it is not removed without the person's word.
- **Note:** 2026-12-26 (1.5.0, the fixer, for the person's choice): the option is built: View > Show RMS in Waveform (command `view.show_rms`, a saved preference, off by default) draws the RMS level from the mean square inside the waveform, in the Waveform editor and the Multitrack clips (`Peaks::levels`, `ui_wave::draw_wave`; tests `issue667_*`). Screenshots of the same demo: `../AudioCraft-build/rms-off.png` and `rms-on.png` (`--screenshot out.png --demo --rms`). The person chooses: keep the option (the mean square is then used, so it stays), or remove the mean square instead (which still needs the craft-libs option above, and this option goes).
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (8: 4 Medium, 4 Low)

### - [ ] 893. A script over the edit or print limit can still be applied when pcall catches the error (Medium)

- **Status:** Open
- **Note:** 2026-12-30: the fixer: the failure does not happen, left for the reviewer. Luau also calls the interrupt at a function's `return`, so when the main chunk ends right after a `pcall` that caught the limit's error, the stop is seen there: the script yields and the next `step` reports the limit. With the finished branch as it was in 1.7.0 the example is reported as "printed more than 64 KB" and changes nothing (test `issue893_a_caught_limit_still_stops_the_script` passes with and without the change). `step` now looks at the stop after every resume, whichever way the script came out, so the rule no longer hangs on that.
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:252`: A script that hits the edit or print limit can still have its changes applied. The limit sets `run.stop` and raises an error, but `pcall` catches the error. If the script then ends without another loop turn or call, `step` takes the finished branch, which never looks at `stop`.

**Failure:** `session.track(1).volume = -20; pcall(print, string.rep("x", 70000))` goes over the 64 KB output limit. The run is reported as ok and the volume change is applied, although the docs say a limit changes nothing.

**Fix:** In the finished branch, report the stop reason and return no session when `run.stop` is set. **Test:** the failure above, failing without the fix.

### - [x] 1036. After the person denies an assistant's add_track, a waiting edit meant for it can change another track (Medium)

- **Status:** Fixed in part, see #1036
- **Fixed:** 2027-01-02, 1.8.4: every edit gets its turn through `waiting::in_turn`: unless it said that it ran, those behind it are told so after it, whichever way `run` returned, so no early return can skip it. What an edit that did not run would have made or set is gone for them. An assistant's script has its turn until it ends, and what comes behind it waits. Tests: `tests_script::issue1036_an_edit_that_did_not_run_makes_nothing`, `issue1036_a_denied_edit_leaves_no_number_behind`, `issue1036_a_command_that_is_refused_makes_nothing`, `issue1036_refused_for_new_settings_makes_nothing`, `issue1036_a_script_that_still_runs_has_made_nothing_yet`, `issue1036_what_an_edit_ahead_would_have_set`, `issue1036_allowed_while_a_script_runs`.
- **Note:** first fixed in part: 2027-01-01, 1.8.3: an edit that is denied, not answered, refused, late or failed makes nothing: a number behind it that counts nothing yet never will, and that edit is refused (`never_comes`). Test: `tests_script::issue1036_a_denied_track_is_not_the_next_one`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but a bounce says that it ran before its track exists. multitrack.bounce_track (or bounce_selection), add_track "FX", set_track n at -20 dB (n: the bounce's track): the bounce makes its track when its render ends, so FX becomes track n and gets the -20 dB (`src/waiting.rs` `in_turn`/`own_call`; `src/export.rs:633` `start_render_job`). Fix: the turn stays with the render job as it does with a script's: what is behind waits for its end, then it ran (when the clip is placed) or did not (failed, cancelled). clip.mixdown_new starts the same kind of job (read, not tried). Failing test, ignored until then: `issue1036_a_bounce_that_still_renders_has_made_nothing_yet`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1036
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `d75881b24`: its own failure is fixed and proven, but an edit ahead that did not run is not always told to those behind it. The assistant sends [something for track 5], add_track "FX", set_track 5 at -20 dB, and FX gets the -20 dB, when (a) the first is an unknown or forbidden command, an unknown tool or a call without "jsonrpc" (`src/mcp.rs:1528` asks `call_level(..) >= 2`, None for these, and `mcp_one` returns early at 1611 and 1650; fix: `is_none_or(|l| l >= 2)`, and `never_comes` at both returns); (b) the first waits for Allow, the others are held by a drag, and the settings change (`src/mcp.rs:1187` tells nobody; fix: `waits_in_vain()` after that loop); (c) the first is a run_script that still runs: the two behind it run at once and the script is then thrown away as stale (fix: while an assistant's script runs, edits behind it stay in the queue, in `mcp_decide`'s Allow all loop and the `ready` loop). Failing tests, ignored until then: `issue1036_a_command_that_is_refused_makes_nothing`, `issue1036_refused_for_new_settings_makes_nothing`, `issue1036_a_script_that_still_runs_has_made_nothing_yet`.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan above
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1468`, `change_before` (rest of #1022): a number that counted nothing takes on whatever the next allowed change puts there, and nobody tells it that the edit it waited for was denied, refused, failed or too late.

**Failure:** The session has 5 tracks. The assistant sends add_track "Vox", add_track "FX" and set_track 5 (volume -20 dB, meant for Vox), and all wait. The person denies Vox and presses "Allow all": FX becomes track 5 and is set to -20 dB.

**Fix:** See #1031: when an edit ahead does not run, those behind it whose numbers count nothing yet are refused. **Test:** the failure above, failing without the fix.

### - [x] 1037. An edit sent after one that opens a new file is refused, though the person allowed both (Low)

- **Status:** Fixed in part, see #1037
- **Fixed:** 2027-01-02, 1.8.4: the editor on screen is one thing with its session or its file (`Place::Editor`); the rule stands once, at the top of `src/waiting.rs`: all that an edit can depend on is settled when it comes in (`arrive`) and compared before it runs (`still_there`). Test: `tests_script::issue1037_what_follows_an_edit_ahead_stays_in_its_session`.
- **Note:** first fixed in part: 2027-01-01, 1.8.3: the file, the session or the editor the assistant's own allowed edit opened is the one its next edit is for; one the person opens meanwhile is not. Test: `tests_script::issue1037_the_next_edit_is_for_the_file_the_last_one_opened`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but Repeat Last Command's places are chosen from the last command of the moment it comes in (`src/waiting.rs:514`). process.invert and edit.repeat_last in one round with no last command yet; the first is allowed, the person opens another file, Allow: that file is inverted, and the window doesn't name it. Fix: settle its places anew when an own edit ahead changes the last command; until there is one it depends on the editor and is refused when that changes. Failing test, ignored until then: `issue1037_a_repeat_stays_in_the_file_of_the_command_ahead`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1037
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `d75881b24`: its own failure is fixed and proven, but after a call ahead changed the editor, the session or file it then works on is not remembered (`src/mcp.rs:2329`). view.multitrack and add_marker in one round; the person opens another session, then Allow: the marker goes into that one (the same with view.waveform and another file). Fix: one place for what the editor on screen shows (the editor with its session's uid or its file's id) instead of two. Failing test, ignored until then: `issue1037_what_follows_an_edit_ahead_stays_in_its_session`.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan above
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:753`: `Session`, `File` and `Editor` are no longer taken anew after an allowed change, as 1.8.1 did; in a batch, or when nothing is asked, the same two calls run.

**Failure:** "Ask me before each change" is on. In the Waveform editor the assistant sends edit.copy_to_new and process.invert as two requests. The person allows the first, the new file becomes the current one, and the second is refused with "another session or file was opened", though the person opened nothing.

**Fix:** See #1031: the file the assistant's own allowed edit opened is what the next one means; the window names the file, so the person sees it. **Test:** the failure above, failing without the fix.

### - [x] 1043. A script that sets the playhead or the selection to where it was at the start does not move it back (Low)

- **Status:** Fixed in part, see #1043
- **Fixed:** 2027-01-02, 1.8.4: a run remembers that the script set the playhead or the selection (`script::Placed`), and that is applied and told whatever its value. Test: `tests_script::issue1043_a_view_set_to_where_it_was_is_set`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but not while it really plays: `apply` (`src/script.rs:1784`) sets only the session's cursor, and the next frame writes the engine's position over it (`src/app.rs:5092`), while the answer says "playhead at 0.000 s". Fix: `App::set_cursor` when the script set the playhead, as the set_playhead tool does. Failing test, ignored until then: `issue1043_the_playhead_set_while_playing_moves_what_plays`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1043
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/script.rs`, `script_finish`/`apply` compare the value at the end with the value at the start.

**Failure:** The playhead is at 0. A script that runs for some seconds during playback ends with `session.set_playhead(0)`: the playhead stays where playback moved it (12.5 s), and the answer says that nothing was changed. The same for a selection. Seen with a temporary test.

**Fix:** Remember in `Run` that the script set it, and apply it then, whatever its value. **Test:** the failure above, for the playhead and for the selection, failing without the fix; #889's test (a script that only reads) still passes.

### - [x] 1044. The Allow window does not show the name write_script gives the script (Low)

- **Status:** Fixed in part, see #1044
- **Fixed:** 2027-01-02, 1.8.4: the Allow window shows the name as it will be (`script_name`). Test: `tests_script::issue897_the_allow_window_shows_what_runs`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but write_script with start_line, end_line and a name shows `as "Verse"`, though a write of lines never renames (`src/mcp.rs` `describe_call`, `src/script_panel.rs` `mcp_write_script`). Fix: leave the name out of the text when lines are given. Failing test, ignored until then: `issue1044_the_name_shown_is_the_name_given`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1044
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs`, `describe_call`: `write_script`'s `name` is left out, although it renames the script in the Script window and lets go of its saved file. (From reading, not tried.)

**Failure:** The person has "Chorus" open in the Script window. The assistant sends write_script with the name "Verse": the Allow window shows only the text, and after Allow the window's script is called "Verse" and is no longer the saved file.

**Fix:** Show the name, made visible as script names are elsewhere (`script_name`). **Test:** the window's text holds the name, also one with an invisible character, failing without the fix.

### - [x] 1046. A waiting Delete Track from an assistant deletes whichever track is selected by then (Medium)

- **Status:** Fixed in part, see #1046
- **Fixed:** 2027-01-02, 1.8.4: each command says what it uses (`commands::uses`: tracks, clips, keyframes, effects, time selection, playhead, clipboard, undo step, script), and that is compared like all the rest; the Allow window names the selected tracks or clips. What a command doesn't use refuses nothing: the window goes on saying where the playhead is, but it is no longer compared for such a command (`McpPending::compared`). Test: `tests_script::issue1046_a_waiting_command_uses_what_it_was_sent_for`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but `commands::uses` has gaps and names too much. (a) Runs on something else than it was sent for: edit.delete sent for a clip deletes a TRACK when the person picked a track header before Allow, while the window names the clip; clip.match_loudness works on the selected track, `uses` says clips; picked empty space (`selected_gaps`) is in no entry (edit.delete, ripple_delete, ripple_delete_clips); the active clip within the same picks (clip.duplicate, edit.cut; by reading edit.copy, clip.split, fade_in/out, crossfade, edit_source); the time selection of marker.add and rack.apply in a file; markers (marker.delete, clip.split_markers); the track's group (track.ungroup, by reading group_fold); the open Rack Effect window (rack.use_extra_version); with Allow only: the spectral selection (spectral.silence, edit.delete) and the enabled channels (process.invert). By reading only: diagnostics.repair_all (the last scan), transport.record (the armed tracks). (b) Refused without need: with Allow the time selection and the playhead are compared together when a command uses either, so process.invert, edit.crop, edit.ripple_delete_time and bounce_selection are refused once the playhead moved, by reading always during playback; and `uses` names too much for clip.duplicate, clip.split, trim_start/end, trim_selection, split_markers, bounce_track, bounce_selection, and edit.paste and edit.delete in a session. Fix: derive it instead of listing it by hand, or hold the list against the truth: a test that runs EVERY command that can wait in two states that differ in one thing (each kind of selection, the active clip, gaps, markers, group, open effect window, spectral selection, channels, playhead) and compares the results: a different result means the command uses it, and `uses` must say so, and nothing more. Compare the time selection and the playhead apart. The row ("edit.delete", time) of `issue1046_a_waiting_command_uses_what_it_was_sent_for` expects a needless refusal and changes with it. Failing tests, ignored until then: `issue1046_nothing_a_command_works_on_is_left_out`, `issue1046_what_a_command_leaves_alone_refuses_nothing`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1046
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs`: a command that works on the selected track or the selected clips remembers neither, and the Allow window does not name them.

**Failure:** The assistant sends track.delete while Vocals is selected. The person clicks Drums and then Allow, also with the window already open: Drums is deleted. The window says only "Delete Track". By reading, commands on selected clips go the same way.

**Fix:** Name the selected track and clips in the question, and remember them as the time selection is: another selection by the person means asking anew or a refusal. Failing test, ignored until then: `issue1022_a_waiting_command_stays_with_the_selected_track`; add one with selected clips.

### - [x] 1047. A waiting Undo from an assistant takes back the person's own newer step (Medium)

- **Status:** Fixed in part, see #1047
- **Fixed:** 2027-01-02, 1.8.4: Undo and Redo use the step they were sent for (`Uses::Step`), and the Allow window names it. Tests: `tests_script::issue1022_a_waiting_undo_takes_back_no_step_of_the_persons`, `issue1047_a_waiting_redo_brings_back_no_step_of_the_persons`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but in the Waveform editor a held Undo takes back the rack knob just let go: it runs in the frame the mouse is released, one frame before the knob gets its step, and `App::undo` records that first and takes it back (`src/waiting.rs` `used`, `Uses::Step`; `src/app.rs:606`). Fix: for a file too, "the rack or the markers differ from the current step", as the session's `open` flag. Failing test, ignored until then: `issue1047_a_held_undo_leaves_the_knob_just_let_go`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1047
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs`: nothing remembers which step a waiting edit.undo (or redo) was sent for.

**Failure:** The assistant sends edit.undo. Before it runs, the person changes a volume. Allow, Allow all and the end of a drag all undo the person's change. A drag that makes a step itself is the likely case.

**Fix:** A place for the step Undo or Redo would take (the history's position and its step's identity), taken anew only after the assistant's own edits. Failing test, ignored until then: `issue1022_a_waiting_undo_takes_back_no_step_of_the_persons`; add Redo.

### - [x] 1048. A waiting edit that names a bus or a file can mean another one by then (Low)

- **Status:** Fixed in part, see #1048
- **Fixed:** 2027-01-02, 1.8.4: a bus or a file given by name is the one that had it when the edit came in (`Place::Bus`, `Place::FileNamed`). Test: `tests_script::issue1035_a_name_means_what_it_meant`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but (a) other names are still looked up when the edit runs: in a script session.track("Vocals"), .output = "Reverb", session.group("Low"), and set_track's `group`; the person gives the name to another one, Allow: that one is changed. (b) Refused without need: set_track (bus Reverb becomes "Old"), add_bus "Reverb", set_routing output "Reverb", all by the assistant. Both in `src/waiting.rs`, `places_of`, `places_of_script`, `own_call`. Fix: a place for the group's name; for a script the names of tracks and groups beside their ids; and for Bus and FileNamed the id anew after an own edit that ran, if it still found what it meant before. Failing tests, ignored until then: `issue1048_a_scripts_names_mean_what_they_meant`, `issue1048_a_name_the_edits_ahead_gave_means_the_new_one`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1048
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:2000` and the routing's names: a bus and a file named by name are looked up when the edit runs.

**Failure:** set_routing output "Reverb" waits; the person renames that bus and gives another the name: the track goes to the other. add_clip "a.wav" waits; the person closes it and opens a.mp3: that one is placed, as the name without its ending matches.

**Fix:** Settle both when the edit arrives, as #1035 does for labels. Failing test, ignored until then: `issue1035_a_name_means_what_it_meant`.

## Files: open, import, export (2: 2 Low)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be checked here (as before): an ARM64 Linux machine is needed.
- **Note:** 2026-12-24: nothing more can be checked here: the offer by processor is tested through `builds_on`; that `builds()` passes the real processor can only fail on a machine that is not x86_64. Left: an ARM64 Linux machine (or an ARM Linux CI runner) where Get FFmpeg offers no download.
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 881. Finder opens: the dedupe compares path text; the CI open-files step can never fail (Low)

- **Status:** Fixed in part, see #882
- **Fixed:** 1.0.5: (1) `app::start_files` compares the `std::path::absolute` forms with `library::same_path` (rule P1, no disk read), so a relative path typed in a terminal and AppKit's absolute one open once, as typed. (2) the macOS CI open-files step no longer has `continue-on-error` or `|| true` on `open`: it fails the job with an error when the file is not received within 60 s (.github/workflows/build.yml). Test: `issue875_files_handed_over_before_the_window_count_as_given` (a relative given path with its absolute form queued).
- **Note:** 2026-12-24: the fixer's own check, not a validation: (1) the test fails with the text compare (`files.contains`) back. (2) the step's YAML parses; its run on both macOS runners is checked by CI after the push. (3) of the issue (the Finder launch order and the running-app path) still needs a real Mac.
- **Found:** 2026-12-24, validation of the fix run 1.0.4 (the review session) at `479dcba2`
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `c4e65a13`: (1) `files.contains` back at app.rs:6163 fails issue875 at :12564, and `same_path` without `std::path::absolute` fails too; (2) the CI step now fails the job on a miss and passed on both macOS runners (run 51609379185, "received: .../tests/fixtures/s16.wav"); (3) a Finder launch before `App::new` and the running-app path still need a real Mac (#882)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #882
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) app.rs:6163 compares the exact text and argv stays as typed (main.rs:338), so a relative argv path plus AppKit's absolute one would still open twice (whether AppKit sends that for a terminal start is unverified). (2) The CI step is `continue-on-error` with `|| true`; now that both Macs show the event arriving, a later regression would go unnoticed. (3) Still unproven: that the event arrives before `App::new` on a Finder launch, and the running-app path (need a real Mac). Found by validator B.

**Fix:** (1) Compare `std::path::absolute()` forms with `library::same_path`; test a relative given path with the absolute queued one. (2) Make the step fail when `opened.txt` stays empty (drop continue-on-error). **Check:** (1) fails without the change; (2) the step passes on both macOS runners.

## Effects and plug-ins (3: 1 Medium, 2 Low)

### - [x] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Fixed:** 1.0.3: the caret check's own test is #870 (a real window and caret).
- **Note:** 2026-12-24: left for a real machine: a JUCE plug-in's text box on Windows, to see that it shows the system caret while typing.
- **Fixed:** 1.0.2: Space also goes to a plug-in window with a blinking text caret in it (`GetGUIThreadInfo`: this thread's caret in the focus window or a child): a framework that draws its text boxes inside one window of its own shows where typing goes with the system caret. Different from the plan: `DLGC_WANTCHARS` alone is no text box (such frameworks answer it for their whole editor, so Space would never play or stop from one; item131's test says so); the caret is what tells typing apart (src/plugdock.rs). Test: `item131_space_goes_to_plugin_text_fields` (a JUCE class with a caret is a text field, without one it is not).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the caret ignored the test fails. Left for a real machine: a JUCE plug-in's text box on Windows, to see that it shows the system caret while typing (if it doesn't, Space there still plays).
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: undoing `caret ||` in `is_text_field` (plugdock.rs:1629) fails item131's test; the caret check itself (`caret_blinks_in`, plugdock.rs:1152) is untested and asks about the foreground thread (#870)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #870
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 1049. A plug-in with a setting it no longer has loads its whole saved state again at every knob move (Low)

- **Status:** Fixed in part, see #1049
- **Fixed:** 2027-01-02, 1.8.4: `PluginProc` keeps which settings had no value, and loads the state or a default only for one that newly has none. Test: `tests_fxcraft::issue1039_an_unknown_setting_loads_the_state_once`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but the fix brought a new fault in `PluginProc::set` (`src/plugins.rs`): when a saved state goes from some to none, a setting that never had a value stays where that state put it instead of at its default (plays 0.2, should be 1.0). As rare as #1049 itself. Fix (tried, both tests pass): before `newly`, `if state.is_none() && self.state.take().is_some() { self.unset.clear(); }`. Failing test, ignored until then: `issue1049_a_state_that_goes_leaves_the_default`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1049
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/plugins.rs:653`, `PluginProc::set` (from #1039's fix): while one setting stays `NOT_SET`, every live change of another one loads the saved state again, under the engine's lock.

**Failure:** A damaged session's plug-in has a setting without a number that the installed version no longer has. Ten small moves of another knob load the state ten times; a real plug-in may start its sound anew at each. Lanes don't do it. Rare, and seen only on the tests' stand-in.

**Fix:** Keep which settings were not set at the last `set`, and load only when one newly is or the state changed. Failing test, ignored until then: `issue1039_an_unknown_setting_loads_the_state_once`.

### - [x] 1050. An export follows a fast effect lane up to 5 dB off (Medium)

- **Status:** Fixed in part, see #1050
- **Fixed:** 2027-01-02, 1.8.4: where a lane of the effects or the rack moves, a block of an export goes in pieces of 512 samples (`MixRender::LANE_BLOCK`); all else is rendered as before. Tests: `tests_fxcraft::issue1050_an_export_follows_a_lane_as_playback_does`, `issue1050_lanes_that_stand_still_change_no_export`.
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-02, validation (the review session, not the fixer) at `031fbc04f`: its own failure is fixed and proven, but the read-ahead for late effects is still one block (`MixRender::new`, `src/session.rs`: `cache.preroll`): with a lane moving at the start and a late effect behind it, the first 43 to 85 ms of every export, bounce and pre-render are 4 to 13 dB off playback (1.8.3 too). Fix (tried: 0 dB for all twelve effects, sessions without moving lanes bit for bit the same): where a lane moves between `a - lead` and `a + lead`, call `preroll_step` with `LANE_BLOCK` until it says true, before the `preroll` there now. Failing test, ignored until then: `issue1050_an_export_with_a_late_effect_follows_its_lane_from_the_start`.
- **Note:** 2027-01-02: came back after a fix: in the next fix run with the plan in #1050
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-02: measured (5 s, 8 tracks with moving lanes, buses and sends): 0.158 s instead of 0.144 s. Without moving lanes the time is the same and the sound bit for bit that of 1.8.3.
- **Note:** 2027-01-02: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:4797`, `MixRender::BLOCK`: an export takes an effect lane's value once in 4,096 samples (85 ms at 48 kHz); playback does so once in a device block. Older than these fixes.

**Failure:** An Amplify lane fades from 0 to -30 dB in 0.5 s. The export is up to 5.0 dB off the lane, playback in blocks of 512 up to 1.2 dB, so the file doesn't sound like what the person heard.

**Fix:** Render in blocks of at most 512 where an effect lane moves (split the block there, so that sessions without such lanes export as fast as now and bit for bit the same), for exports, bounces and pre-rendered tracks. Say in the CHANGELOG that exports with moving effect lanes change. Measure the time of an export with and without lanes. Failing test, ignored until then: `issue1050_an_export_follows_a_lane_as_playback_does`.

## Interface (3: 2 Medium, 1 Low)

### - [ ] 1055. A session saved while a file is still being read can be closed without the file, unasked (Medium)

- **Status:** Open
- **Found:** 2027-01-02, commit `031fbc04f` (found while 1.8.4's fixes were validated)
- **Note:** 2027-01-02: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

The session counts as saved and worth no question while `pending_placements` still holds an inserted file. The same in 1.8.3.

**Failure:** The person inserts a slow file, saves, and closes the session before the file is in: the clip is in no file, and nothing says so. Seen with a probe ("unsaved false, asks false").

**Fix:** The close question also asks while an inserted file is being read, and Save either waits for it or leaves the session unsaved until it is in (it gets unsaved when the file comes). **Test:** the failure above, for closing the session and the program, failing without the fix.

### - [ ] 1056. An export or bounce made while an inserted file is being read leaves it out without a word (Medium)

- **Status:** Open
- **Found:** 2027-01-02, commit `031fbc04f` (found while 1.8.4's fixes were validated)
- **Note:** 2027-01-02: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`media_loading` looks at clips only; a file that is still being read has none yet. The same in 1.8.3.

**Failure:** The person inserts a slow file and exports at once: the file is missing from the export, and nothing says so.

**Fix:** Count the files in `pending_placements` whose track is in the session, and answer as for media that is still loading. **Test:** the failure above for export, bounce and mixdown, failing without the fix.

### - [ ] 1057. A bounce that finishes after an Undo cuts off Redo (Low)

- **Status:** Open
- **Found:** 2027-01-02, commit `031fbc04f` (found while 1.8.4's fixes were validated)
- **Note:** 2027-01-02: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`export_service` (`src/export.rs:737`, `add_clip_at`) pushes its step when the render ends: the kind of #1054, here with the person's own edit. By reading, it also splits a drag held meanwhile. The same in 1.8.3.

**Failure:** The person starts a long bounce, presses Ctrl+Z to compare, the bounce ends, and Redo does nothing any more.

**Fix:** Let the finished bounce wait while a drag is held, and decide once what it does to Redo: if it can be put in like a late file (in the step it was started from), do that; if not, say in the bounce's message that Redo is gone. **Test:** the failure above and the held drag, failing without the fix.

## Tests and startup (6: 1 Medium, 5 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #862
- **Note:** 2026-12-24: see #624 and #878.
- **Note:** 2026-12-24: see #624 and #862.
- **Note:** 2026-12-24: the event handler is in (#624): what is left is the check on a Mac and the document types in `scripts/build-macos.sh` (see #624).
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read: `scripts/build-macos.sh`, which CI's macOS job runs, writes no `CFBundleDocumentTypes`. The open-files event handler stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the queue part is proven (`handed.extend(take_system_opened())` undone at layout.rs:577 fails issue624's test), but the new Finder handler makes every macOS start abort (#862)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #862
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### - [x] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Fixed in part, see #878
- **Note:** 2026-12-24: #878's CI step now asks AppKit for the event on both Macs and reports the result (it can't fail the build). Left for a Mac: Open With and the Dock icon open files, AudioCraft running and not; then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Note:** 2026-12-24: the start abort is fixed (#862, winit's delegate kept); files handed over before the window count as given (#875). Left for a Mac: Open With and the Dock icon open files (AudioCraft running and not); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Fixed:** 1.0.2: macOS: an application delegate of AudioCraft's own (`src/finder.rs`, objc2, the versions winit uses) takes `application:openURLs:` and hands the paths to `instance::system_opened`; the next frame opens them with the double-clicked ones. So the files a launch from Finder opens arrive too, AudioCraft makes its event loop itself on macOS (`eframe::create_native`) and sets the delegate before it runs; a window that never showed on that path is still reported as one that could not open (src/main.rs). CI's macOS jobs now start the built app once (`--screenshot --demo`) and keep the picture. Test: `issue624_files_the_system_hands_over_are_opened` (the queue, filled before the window exists, opened by the frame).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the queue never drained the test fails; the macOS build type-checks here (`cargo clippy --target aarch64-apple-darwin`, clean). Left for a Mac: a file opened with Open With > AudioCraft, and one dropped on the Dock icon, open (AudioCraft running and not running); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `653a1d1a`: macOS starts again (#862); left: proof that AppKit calls the added method, `CFBundleDocumentTypes` (build-macos.sh:73), and a real Mac's Open With and Dock drop with AudioCraft running and not running
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #878
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the queue part is proven, but `finder::install()` replaces winit's app delegate and every macOS launch aborts (#862, High)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #862
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 747. `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (Low, unconfirmed)

- **Status:** Fixed in part, see #868
- **Note:** 2026-12-24: see #868: three more full-order runs, no failure.
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: the test sets what the warning depends on itself: egui's ID-clash warning switched on (`warn_on_id_clash`, on by default only where debug assertions are) and a screen to show it on (the default input had none) (src/tests_app.rs).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run, and a full run of the test program run directly (passed; the direct-run failures noted in earlier cycles were runs of a mutated binary left by the mutation checks). Not reproduced.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's full test runs for 0.36.15 (Windows, `--test-threads=1`)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: by read the test now sets egui's warning switch itself, but Cargo.toml:118 already turned egui's debug assertions on for `cargo test`, so the one failure seen is still unexplained (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_app.rs:4506`: in one of three full runs of the test program the test failed at "a deliberate clash is seen" (973 passed, 1 failed); the run before and after passed, and it passed alone five times out of five. egui's `check_for_id_clash` itself is deterministic, so something the process shares (fonts loaded on another thread, a test before it) may leave the warning's text out of the shapes. Not seen before 0.36.15; the tests added in that round don't touch egui's options or fonts.

**Fix:** Find what the warning text depends on (run the suite in a loop, log the shapes when it fails) and make the test wait for it or set it itself. **Test:** the test passes in 20 full runs.

### - [x] 748. `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (Low, unconfirmed)

- **Status:** Fixed in part, see #868
- **Note:** 2026-12-24: see #868: three more full-order runs, no failure.
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: a likely cause found: the tests keep their settings (preferences, workspaces, recent files) in `audiocraft-test-config-<process id>` in the temporary folder, and the sweep of old test folders kept this run's own by name. A folder left by an earlier run whose process had the same id (Windows reuses them; "right after an interrupted session") was read as this run's settings, which can move the panels and change which rack a click goes to: in the failures the picks belonged to another rack target when the drag remapped them (the window, remapped in the same call, moved). The sweep now empties this run's own settings folder once, before the run writes there (`prefs::forget_earlier_runs_config`) (src/prefs.rs). Test: `issue748_an_earlier_runs_settings_folder_with_this_id_is_emptied`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the test fails with the folder kept. Tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; the cause fits the failure (only after an interrupted run).
- **Note:** 2026-12-22: tried to reproduce: 100 runs beside full test runs (all passed; the issue's own test bar), five full runs (passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's mutation checks for 0.36.15 (Windows, the test alone)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: NOT validated: the emptied folder is real, but under `cfg(test)` the tests never read preferences or workspaces from it (prefs.rs:755, workspace.rs:747), and planted leftovers make issue430/issue730 pass anyway; the cause is unknown and the test misses a removed sweep call (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_review.rs` (`issue730_the_drag_moves_the_open_window`): right after an interrupted session, while another test run may have been going on the same machine, the test failed three times in about 20 runs, each time with a rack pick naming another effect: after the drag ["Hard Limiter", "Single-band Compressor"] instead of ["Amplify", "Single-band Compressor"], once after Remove Effect ["Hard Limiter"] instead of ["Amplify"]. Afterwards it passed 80 times out of 80 (30 with a log of the pick after every step, 20 with every core busy). The harness gives egui made-up times, and nothing that changes `rack_picked` reads the clock, so the cause is not known; a pick on the wrong effect is what #532 was about, so it may be a real (rare) app bug.

**Fix:** Find what can shift the pick (run it in a loop beside a full test run, log the pick and the slots each frame when it fails). **Test:** the test passes in 100 runs beside a full suite.

### - [x] 763. `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (Low, unconfirmed)

- **Status:** Fixed in part, see #868
- **Note:** 2026-12-24: see #868: three more full-order runs, no failure.
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: the same likely cause as #748: the test clicks by the Multitrack layout (header width, track heights), which a settings folder left by an earlier run with the same process id changed; this run's settings folder is now emptied first (see #748).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; covered by #748's test.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-21, the builder's full test run for 0.36.31 (Windows, `--test-threads=1`)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: NOT validated: same as #748, planted leftovers do not make issue430 fail; the cause is unknown (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_review.rs` (`issue430_a_deleted_row_leaves_the_frames_layout`): one full run reported it FAILED (992 passed); its message was not kept. The next full run, two runs of every `tests_review` test and five runs of it alone all passed. Nothing in the 0.36.31 changes touches the Multitrack rows or the header menu, so something an earlier test leaves behind (a shared setting, the menu state) may change what it finds; like #747 and #748.

**Fix:** Run the suite in a loop keeping the output, read the failing assertion, and make the test set what it depends on itself. **Test:** the test passes in 20 full runs.

### - [x] 868. The rare failures #747, #748 and #763 are still unexplained after 1.0.2 (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: tried again for 1.0.4: `tests_review` (491 tests) and `tests_app` (216) three times each in full-suite order, with clippy building beside them: no failure. Still no cause found; the failure messages carry the state (#748's second assertion too now, #876).
- **Fixed:** 1.0.3: not reproduced, no cause found; the three tests now say what the next failure needs: #748's the pick, the rack it is for, the mode, the current file and the slots; #763's where the header was pressed, the lanes and rows, the menu item; #747's every text painted in its last frame.
- **Note:** 2026-12-24: tried: the three tests in full-suite order (`tests_review` 4 times, 489 tests each, and `tests_app` 4 times, 216 each, `--test-threads=1`), all passed; in 1.0.2, 30 runs of each alone under load. Shared state looked at: libtest runs each test on a thread of its own (thread-locals start fresh); every Harness has its own egui context, a fixed screen size and a test clock; the process-wide statics a test can change (theme, brightness and saturation, snap colour, shortcuts, live preferences) are set again by each `App::new`; the "unread" flags only stop saving; craft-ui reads the wall clock only for animations, not gestures.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Validator B: the folders the 1.0.2 fix empties are never read under `cfg(test)` (prefs.rs:755 and workspace.rs:747 return defaults); planted leftovers (header width 400, track height 300, zoom 2, a bad workspaces file, recent.json) leave issue430 and issue730 passing. For #747, egui's debug assertions were already on for tests (Cargo.toml:118). So the 1.0.2 changes are harmless but not the cause.

**Fix:** Look for shared state between tests in one process instead: statics (egui ids, `midi::lights`, console, PARKS), window positions remembered in `egui::Memory`, and timing (frame dt). Run the three tests 200 times each in a full-suite order (`--test-threads=1`, after the tests that run before them) and log the first failing frame's state (window rect, pointer, layer order). Make each test start from a fresh `egui::Context` with fixed screen size and dt. **Check:** 200 full runs without a failure, and write down what was found.

## Build and release (0)

## CI (1: 1 Low)

### - [ ] 882. The macOS open-files CI step checks only that a path arrived, not which one; the Finder-launch timing needs a real Mac (Low)

- **Status:** Fixed in part (the CI path check is done; the Finder-launch timing needs a real Mac)
- **Found:** 2026-12-24, validation of the fix run 1.0.5 (the review session) at `c4e65a13`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Fixed:** 2026-12-24, 1.0.6: build.yml's open-files step now also fails unless the path that arrived contains `tests/fixtures/s16.wav` (the file it opened); test `issue882_the_open_files_step_checks_the_path_that_arrived`.
- **Note:** 2026-12-24 (the review session, the fixer here): with the grep replaced by `true` the test fails at tests_review.rs:12659; restored it passes. Left: on a real Mac, Open With and a Dock drop with AudioCraft running and not running, and that a Finder launch delivers the event before `App::new`.
- **Note:** 2026-12-24, validation (a separate helper, not the fixer) at `5138636b`: changing the file name in the grep fails the test at tests_review.rs:12660, deleting the grep line fails it at :12659; CI Build for `56403909` green on all jobs, both macOS runners printed "received: .../tests/fixtures/s16.wav"; v1.0.6 released. The CI half is proven; it stays Fixed in part for the real-Mac half.

build.yml:79 checks that `opened.txt` is not empty, so a wrong or garbled path would pass. Still unproven without a real Mac: that a Finder launch delivers the event before `App::new`, and the running-app path. Found by the 1.0.5 validator.

**Fix:** Add `grep -qF "tests/fixtures/s16.wav" "$out" || { echo "::error title=Finder open-files event::wrong path: $(cat "$out")"; exit 1; }`. On a real Mac: Open With and a Dock drop with AudioCraft running and not running. **Check:** the step passes on both macOS runners.

## Code quality (0)

## Checks on real hardware and software (7: 7 Low)

### - [ ] 327. A plug-in window reconnecting during playback, with real VST3s (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: tests never load real plug-ins; `plug_reattach` is covered with stand-in windows (tests_review: the plug-in window tests). Left: your own VST3s, a window reconnecting while playing.
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Each plug-in window reconnects to the copy that plays (`plugdock::plug_reattach`). It can't be tried here (tests never load real plug-ins), so it needs a check with your own VST3s during playback.

### - [ ] 328. A hosted plug-in heard through the real sound device (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: the mix and the effect chain are tested to the sample (render hashes, the stress run); left: a hosted plug-in heard through the real sound card.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: a hosted plug-in (Replika) heard through the real sound device.

### - [ ] 329. Docked VST3 / CLAP editors drawing and taking the mouse (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: docking is tested with stand-in windows; left: real VST3/CLAP editors drawing and taking the mouse in the Plug-ins panel.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.

### - [ ] 330. A multichannel interface (8 or more channels) on Windows (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: picking the widest format and the extra devices' formats is tested (`widest`, `at_rate`, `usable_at`); left: an interface with 8 or more channels on Windows.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code. Windows' shared mode offers only the device's mix format (checked: every device here lists 2 channels), so such an interface shows its channels only if Windows' speaker setup gives the device that many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would need the ASIO SDK (Steinberg's licence) and is not built in.

### - [ ] 331. A real AI assistant connecting over MCP (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: the handshake an assistant makes (initialize, the protocol version, the tools list, calls, the HTTP origin checks) is tested; left: a real assistant connecting.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and tests: a real AI assistant connecting over MCP.

### - [x] 332. The Linux build on a real Linux desktop (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: the start step's missing package is in (#865); left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager, the rtkit grant and its demotion, MIDI through ALSA.
- **Fixed:** 1.0.2: CI's Linux job starts the built app once on a virtual display (`xvfb-run`, Mesa's software OpenGL, `--screenshot --demo`) and keeps the picture, so a Linux start that fails is seen on every push. rtkit's decisions are tested on every system (src/rtkit.rs tests).
- **Note:** 2026-12-24: left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager (XWayland), the rtkit grant and its demotion, MIDI through ALSA.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the new Linux start step on CI exited 1: the runner lacks libxkbcommon-x11-0 (#865), so no Linux start has been shown yet
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #865

Checked only in code and CI: the Linux build run on a Linux desktop.

### - [x] 339. A MIDI keyboard and a MIDI synth with the MIDI In / Out lights (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: the test's lights are its own now (#869); left for real hardware as before.
- **Fixed:** 1.0.2: what a test can reach: Send Test Note to MIDI Out sends a middle C and its end to the chosen output, lights MIDI Out and says so (a stand-in output, `MidiOut::with_sink`). Test: `issue339_send_test_note_plays_middle_c_on_midi_out`.
- **Note:** 2026-12-24: left for real hardware: a keyboard lighting MIDI In and counting messages, a synth playing the test note, Rescan finding a device plugged in later, a port held by another program shown as "could not be opened" (Windows), on macOS and Linux too.
- **Found:** 2026-12-08, branch `review/verify-older` (#324's MIDI support; tests never open a MIDI device)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the Send Test Note test is proven (note-on, `send_later` and the status line each fail on their mutation); `midi::lights()` is shared by the whole test process (#869); a real MIDI device still has to be checked
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #869

Choose a MIDI keyboard as MIDI In and a synth (or a loopback port) as MIDI Out in Edit >
Preferences > Audio Hardware: the status bar's MIDI In light flashes while keys are played and
the message count in its tooltip grows; Edit > MIDI > Send Test Note to MIDI Out plays a middle C
on the synth and flashes MIDI Out; Rescan MIDI Devices finds a device plugged in after the start;
on Windows, another program using the same port shows it as "could not be opened". On macOS
(CoreMIDI) and Linux (ALSA) too.
