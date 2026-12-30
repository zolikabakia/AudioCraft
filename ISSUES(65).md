# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-30: 65 open issues** (6 High, 33 Medium, 26 Low; 10 open, 12 fixed in part, 43 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 913 | Audio engine | High | A pre-rendered track in a muted group stays silent after the group is unmuted | Fixed | 2026-12-30 | 2026-12-30 |
| 914 | Audio engine | High | Bounce Track can write a silent file when the session has track groups | Fixed | 2026-12-30 | 2026-12-30 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 885 | MCP | High | An assistant's run_script without an id runs with no Allow window | Fixed | 2026-12-30 | 2026-12-30 |
| 886 | MCP | Medium | Allow for run_script without code does not show or re-check the window's text | Fixed | 2026-12-30 | 2026-12-30 |
| 887 | MCP | Medium | A trial run_script overwrites the Script window's text at the look-only level | Fixed | 2026-12-30 | 2026-12-30 |
| 888 | MCP | High | A script's group colour with an __index function crashes or freezes AudioCraft | Fixed | 2026-12-30 | 2026-12-30 |
| 889 | MCP | Medium | A read-only script run during playback moves the playhead back and renames the last undo step | Fixed | 2026-12-30 | 2026-12-30 |
| 890 | MCP | Medium | A very long mistyped name in a script freezes the window (did_you_mean) | Fixed | 2026-12-30 | 2026-12-30 |
| 891 | MCP | Medium | A plain string.find in a script can freeze the window for hours | Fixed | 2026-12-30 | 2026-12-30 |
| 892 | MCP | Medium | clip:copy and split go past the script's memory limit | Fixed | 2026-12-30 | 2026-12-30 |
| 893 | MCP | Medium | A script over the edit or print limit can still be applied when pcall catches the error | Open | 2026-12-30 |  |
| 894 | MCP | Medium | After a script adds, moves or removes tracks, another track is selected | Fixed | 2026-12-30 | 2026-12-30 |
| 895 | MCP | Medium | An assistant's script can be applied after its request timed out | Fixed | 2026-12-30 | 2026-12-30 |
| 896 | MCP | Medium | run_script skips the rate limit, the argument check and the Save Changes check | Fixed | 2026-12-30 | 2026-12-30 |
| 897 | MCP | Medium | The Allow window shows a script's code before invisible characters are made visible | Fixed | 2026-12-30 | 2026-12-30 |
| 898 | MCP | Medium | A script's error text has no size limit | Fixed | 2026-12-30 | 2026-12-30 |
| 899 | MCP | Low | track.group and track:send go by name: two groups or busses with one name are mixed up | Fixed | 2026-12-30 | 2026-12-30 |
| 904 | MCP | Medium | add_volume_point and add_pan_point straighten the whole curve | Fixed | 2026-12-30 | 2026-12-30 |
| 907 | MCP | Medium | set_track with a group moves the track but answers with the old index | Fixed | 2026-12-30 | 2026-12-30 |
| 908 | MCP | Medium | Grouping a track from the assistant leaves rack picks on another track | Fixed | 2026-12-30 | 2026-12-30 |
| 909 | MCP | Low | run_script is announced as harmless and safe to repeat | Fixed | 2026-12-30 | 2026-12-30 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 881 | Files: open, import, export | Low | Finder opens: the dedupe compares path text; the CI open-files step can never fail | Fixed in part | 2026-12-24 | 2026-12-24 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Fixed in part | 2026-12-08 | 2026-12-24 |
| 884 | Effects and plug-ins | Low | Feature: AudioCraft's own effects back as "<Name> Classic" (1.6.0: "Extra") beside craft's, with notes | Fixed | 2026-12-29 | 2026-12-29 |
| 911 | Effects and plug-ins | High | Convolution Reverb builds its impulse in the audio callback for any room but the default | Fixed | 2026-12-30 | 2026-12-30 |
| 912 | Effects and plug-ins | High | An automated level cut can play tens of dB louder than asked in several craft effects | Fixed | 2026-12-30 | 2026-12-30 |
| 915 | Effects and plug-ins | Medium | The DeEsser cuts treble almost all the time at its default settings | Fixed | 2026-12-30 | 2026-12-30 |
| 916 | Effects and plug-ins | Medium | Automating an FFT Filter point can overrun small audio buffers | Fixed | 2026-12-30 | 2026-12-30 |
| 917 | Effects and plug-ins | Medium | A setting can stay at its old value after a list in an effect changes length | Fixed | 2026-12-30 | 2026-12-30 |
| 918 | Effects and plug-ins | Medium | Adding a Classic effect in front of another Classic cuts the other one's tail | Fixed | 2026-12-30 | 2026-12-30 |
| 919 | Effects and plug-ins | Medium | A Dynamics limit can be passed for some milliseconds when the make-up becomes a cut | Fixed | 2026-12-30 | 2026-12-30 |
| 920 | Effects and plug-ins | Medium | Parametric EQ bands that do not fit craft's slots are silently dropped | Fixed | 2026-12-30 | 2026-12-30 |
| 921 | Effects and plug-ins | Medium | Several effect knobs go past what craft plays | Fixed | 2026-12-30 | 2026-12-30 |
| 922 | Effects and plug-ins | Medium | Effects on files with more than two channels may be made anew in the audio callback (unconfirmed) | Fixed | 2026-12-30 | 2026-12-30 |
| 923 | Effects and plug-ins | Medium | A DeHummer set to another frequency than 50 or 60 Hz notches the wrong one | Fixed | 2026-12-30 | 2026-12-30 |
| 924 | Effects and plug-ins | Medium | An FFT Filter curve with more than eight points loses its detail | Fixed | 2026-12-30 | 2026-12-30 |
| 925 | Effects and plug-ins | Medium | A Rate Divide set on an older session's Bit Crusher is lost when the effect is built again | Fixed | 2026-12-30 | 2026-12-30 |
| 926 | Effects and plug-ins | Low | Changing an old Bit Crusher's sample rate while it plays does nothing | Fixed | 2026-12-30 | 2026-12-30 |
| 927 | Effects and plug-ins | Medium | The rack plug-in Convolution Reverb still builds its impulse in the audio callback when its room changes while playing (unconfirmed) | Open | 2026-12-30 |  |
| 928 | Effects and plug-ins | Low | The DeEsser window's curve is always drawn 24 dB deep, whatever Max Reduction says (unconfirmed) | Open | 2026-12-30 |  |
| 883 | Interface | Low | Feature: a Script window where the person and the AI write and run the same scripts | Fixed | 2026-12-28 |  |
| 900 | Interface | Medium | A script draft over 256 KB is lost at the next start | Fixed | 2026-12-30 | 2026-12-30 |
| 901 | Interface | Medium | Renaming or deleting a script leaves the old path in the draft | Fixed | 2026-12-30 | 2026-12-30 |
| 902 | Interface | Medium | The last words typed in the Script window can be missing at the next start | Fixed | 2026-12-30 | 2026-12-30 |
| 903 | Interface | Low | The Script panel reads the Scripts folder from disk on every frame | Fixed | 2026-12-30 | 2026-12-30 |
| 905 | Interface | Medium | A Script window screenshot overwrites the person's script draft | Fixed | 2026-12-30 | 2026-12-30 |
| 906 | Interface | Medium | After a script runs, Delete can remove keyframes the person never picked | Fixed | 2026-12-30 | 2026-12-30 |
| 910 | Interface | Low | sanitize lets some invisible characters through | Fixed | 2026-12-30 | 2026-12-30 |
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

## Audio engine (3: 2 High, 1 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-26 (1.5.0, the fixer, for the person's choice): the option is built: View > Show RMS in Waveform (command `view.show_rms`, a saved preference, off by default) draws the RMS level from the mean square inside the waveform, in the Waveform editor and the Multitrack clips (`Peaks::levels`, `ui_wave::draw_wave`; tests `issue667_*`). Screenshots of the same demo: `../AudioCraft-build/rms-off.png` and `rms-on.png` (`--screenshot out.png --demo --rms`). The person chooses: keep the option (the mean square is then used, so it stays), or remove the mean square instead (which still needs the craft-libs option above, and this option goes).
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 913. A pre-rendered track in a muted group stays silent after the group is unmuted (High)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `prerender_copy` takes the track out of its group. Test: `issue913_914_group_mutes_reach_no_kept_render_and_no_bounce`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:4557`: A pre-rendered track in a muted track group stays silent after the group is unmuted. `prerender_copy` clears the track's own mute, but `prerender_start` clones the session with its `track_groups`, and `snapshot_with` now mutes by group (`track_mute_solo`), so the render is silence; the group's mute is not in the cache key.

**Failure:** A track with Pre-render on sits in a group whose Mute is on; the background render fills its cache with silence. The group is unmuted: the key is the same, so the silent cache is played and the track is not heard until something in it is edited.

**Fix:** Set `tr.group = None` in `prerender_copy`. **Test:** the failure above, failing without the fix.

### - [x] 914. Bounce Track can write a silent file when the session has track groups (High)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: Bounce Track flattens the groups before it sets each track's mute and solo. Test: `issue913_914_group_mutes_reach_no_kept_render_and_no_bounce`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: the test's second half asks for the bounce (undone together with #913 it fails at the first)
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/filecmds.rs:1562`: Bounce Track can write a silent file when the session has track groups. The command sets each track's own mute and solo in a copy, but the copy keeps `track_groups`, and `snapshot_with` now adds the group's mute and solo on top.

**Failure:** The selected track is in a muted group, or another group is soloed: the first makes the track muted in the copy, the second makes it not soloed while a solo is on, so `audible` is false and the bounce is silence. An own mute or another track's own solo is overridden as before.

**Fix:** Call `copy.flatten_track_groups()` before the loop that sets mute and solo. **Test:** the failure above, failing without the fix.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (19: 2 High, 15 Medium, 2 Low)

### - [x] 885. An assistant's run_script without an id runs with no Allow window (High)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `mcp_answer` checks the message's head (`request_head`, shared with `mcp_one`) before a script starts: a notification, a null or odd id and a missing jsonrpc run nothing. Test: `issue885_a_script_without_an_id_never_runs` (through the server's queue).
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:1338`: An assistant can run an editing script without the Allow window ever showing. `mcp_waits_for_person_unchecked` skips any message with a missing or null `id`, because a notification used to run nothing, but the new `run_script` branch in `mcp_answer` starts the script without checking the id.

**Failure:** "Ask me before each change" is on, at the Edit level. The client posts {"jsonrpc":"2.0","method":"tools/call","params":{"name":"run_script","arguments":{"code":"for _, t in session.tracks() do t:remove() end"}}} with no id. `mcp_waits_for_person` returns None, `mcp_answer` starts the script, and every track is deleted with no question asked.

**Fix:** In `mcp_answer`, run a script only for a message with a valid string or integer id and jsonrpc 2.0 (the checks in `mcp_one`), and return None for notifications. **Test:** the failure above, failing without the fix.

### - [x] 886. Allow for run_script without code does not show or re-check the window's text (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the Allow window shows the Script window's name and text for run_script without code (left out or null) and for `run_command script.run`, and compares it again at Allow. Test: `issue886_allow_is_for_the_text_that_was_shown`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:3242`: The person can allow one script and have another one run. For `run_script` without `code`, the Allow window only says "run the script in the Script window". The re-check at Allow (line 1319) compares that same fixed sentence, so a change of the window's text in between goes unnoticed. `run_command script.run` has the same gap.

**Failure:** The assistant asks for `run_script` with no code, and the Allow window appears. While it waits, the assistant sends `run_script {trial:true, code:<other script>}`, which is level 0 and never asks, and which replaces the window's text. The person clicks Allow for the script they had read, and the other script edits the session.

**Fix:** Put the window's text (or its version and hash) into the description in `mcp_describe`, so it is shown and compared again on Allow. **Test:** the failure above, failing without the fix.

### - [x] 887. A trial run_script overwrites the Script window's text at the look-only level (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a trial's code goes into the window only when the assistant may write there without asking (`mcp_writes_freely`); otherwise it runs and leaves the window alone. Test: `issue887_a_trial_leaves_the_window_alone`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:997`: An assistant limited to looking can overwrite the Script window's text. A trial `run_script` counts as level 0, but when it carries `code`, `script_assistant_run_code` (src/script_panel.rs:734) writes that code into the window, sets its name and may open the panel. `write_script` needs level 2 and the Allow step for the same change.

**Failure:** The permission level is the read-only one and the person has a saved script open with no unsaved changes. The assistant calls `run_script {trial:true, code:"..."}`. The person's script disappears from the editor, replaced by the assistant's text, with no question.

**Fix:** Write a trial's code into the window only when the level and the Allow setting would permit `write_script`; otherwise run it without touching the document. **Test:** the failure above, failing without the fix.

### - [x] 888. A script's group colour with an __index function crashes or freezes AudioCraft (High)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: colours and points are read with raw gets, a colour before the run is held for the change, and every API function takes the run with `try_borrow` (`reading`, `editing`): an error, never a panic. Test: `issue888_metamethods_never_run_inside_the_api`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:948`: A script can crash AudioCraft, or freeze it for good, by setting a group's colour. `GroupRef`'s NewIndex takes `sh.borrow_mut()` first and then calls `color_of`, whose `t.get` runs the script's own `__index` metamethod. Any API call in there makes `sh.borrow()` panic, and mlua re-raises that panic out of `thread.resume` with nothing to catch it. A loop in there never stops, because `interrupt` returns Continue while the run is borrowed (line 286).

**Failure:** `local g = session.group_tracks({session.track(1)}); g.color = setmetatable({}, {__index = function() return session.tempo() end})` panics with "already mutably borrowed" and the app closes with unsaved work. With `__index = function() while true do end end`, the window hangs forever and neither Stop nor the time limit works. A trial run does it too.

**Fix:** Read the colour before borrowing, as `TrackRef` does, use raw gets in `color_of`, and use `try_borrow` with an error in the API functions. **Test:** the failure above, failing without the fix.

### - [x] 889. A read-only script run during playback moves the playhead back and renames the last undo step (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a finished run is compared with the session as it was at its start; the playhead, the selection and folding are applied only where the script set them, and make no undo step (`ScriptReport::undo_step`). Test: `issue889_a_reading_script_changes_nothing_while_playing`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:1758`: A script that only reads can still change the session when it runs during playback. The playhead moves without raising `revision`, so `after.cursor != s.cursor` makes `differs` true, and the old playhead and selection are applied over the person's current ones. `session_push` then renames the person's last undo step to the script's name, or drops their Redo steps.

**Failure:** The session is playing after the person moved a clip. They run a script that only prints track names over a few frames. The report says "Done: 0 change(s), one undo step", the session is marked modified, and the "Move Clip" step in History now carries the script's name. If they had just pressed Ctrl+Z, Redo is gone.

**Fix:** Compare `after` with the session as it was at the start (`run.before`), apply the playhead, selection and folding only when the script itself changed them, and push an undo step only when `hist_state` differs. **Test:** the failure above, failing without the fix.

### - [x] 890. A very long mistyped name in a script freezes the window (did_you_mean) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: no suggestion for a name over 64 characters, and errors shorten names (`no_such`, one helper for the five copies). Test: `issue890_891_898_long_texts_never_hold_the_window`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: the test shares its first lines with #891, whose undo hangs it; read: `did_you_mean` returns before any comparison
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:387`: A mistyped name that is very long freezes the window. `did_you_mean` runs a full edit distance in Rust over the script's string, with one allocation per character, against every track, group, effect or setting name. No interrupt runs inside it, so the time limit and Stop cannot end it.

**Failure:** `session.track(1):add_effect(string.rep("a", 30000000))` compares 30 million characters with every effect name. The window hangs for minutes, also in a trial run that needs no permission.

**Fix:** Skip the suggestion when the wanted name is longer than about 64 characters, and shorten the name in the error message. **Test:** the failure above, failing without the fix.

### - [x] 891. A plain string.find in a script can freeze the window for hours (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a plain `string.find` and `string.split` run in AudioCraft with a linear-time search (`memchr`, already vendored) and the same results; `find`, `match`, `gmatch` and `gsub` refuse a pattern with a `[set]` whose length times the text's passes 2^28 (Luau's set loop has no pause either). Test: `issue890_891_898_...`, `issue891_searches_give_luaus_results`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the plain search undone the test hangs, as reported
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:175`: A plain text search in a script can freeze the window far past the 250 ms promise. Luau's `lmemfind`, used by `string.find(s, p, 1, true)` and by patterns without special characters, compares in a loop with no interrupt. Only the pattern matcher calls the interrupt.

**Failure:** `string.find(string.rep("a", 20000000), string.rep("a", 10000000).."b", 1, true)` fits in the 64 MB limit but needs about 10 million comparisons of 10 MB each. The app hangs for hours, and Stop is never reached.

**Fix:** Wrap `string.find` as `table.sort` is wrapped and refuse a plain search when the two lengths multiply past a limit; check `string.split`, `string.gsub` and `string.gmatch` for the same loop. **Test:** the failure above, failing without the fix.

### - [x] 892. clip:copy and split go past the script's memory limit (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the clips a run copies or splits off may need 64 MB (`Clip::mem_bytes`, `count_clip`); past it the run stops and nothing is applied. Test: `issue892_copied_clips_have_a_memory_limit`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: not undone (it would take many GB); the error the test asks for comes only from this limit
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:889`: A script can use far more memory than its 64 MB limit. The limit covers only Luau's own state, while `clip:copy` (and `split`) adds full clips, with their envelopes and effects, to the Rust-side session copy. Only the 200,000 edit limit bounds that.

**Failure:** A clip has a 2,000-keyframe volume envelope (tens of KB with its handles). `for i = 1, 199999 do c:copy(i) end` asks for many GB within the 10 s limit. The allocation fails and the app aborts, or the computer starts swapping.

**Fix:** Cap the clips a run may add, or estimate the bytes each copy adds and stop the run past a limit. **Test:** the failure above, failing without the fix.

### - [ ] 893. A script over the edit or print limit can still be applied when pcall catches the error (Medium)

- **Status:** Open
- **Note:** 2026-12-30: the fixer: the failure does not happen, left for the reviewer. Luau also calls the interrupt at a function's `return`, so when the main chunk ends right after a `pcall` that caught the limit's error, the stop is seen there: the script yields and the next `step` reports the limit. With the finished branch as it was in 1.7.0 the example is reported as "printed more than 64 KB" and changes nothing (test `issue893_a_caught_limit_still_stops_the_script` passes with and without the change). `step` now looks at the stop after every resume, whichever way the script came out, so the rule no longer hangs on that.
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:252`: A script that hits the edit or print limit can still have its changes applied. The limit sets `run.stop` and raises an error, but `pcall` catches the error. If the script then ends without another loop turn or call, `step` takes the finished branch, which never looks at `stop`.

**Failure:** `session.track(1).volume = -20; pcall(print, string.rep("x", 70000))` goes over the 64 KB output limit. The run is reported as ok and the volume change is applied, although the docs say a limit changes nothing.

**Fix:** In the finished branch, report the stop reason and return no session when `run.stop` is set. **Test:** the failure above, failing without the fix.

### - [x] 894. After a script adds, moves or removes tracks, another track is selected (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the selected track is found again by its id; one that is gone hands over to the one the script's copy selects. Test: `issue894_the_same_track_stays_selected`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:1654`: After a script adds, moves or removes tracks, a different track can be the selected one. The script's copy keeps `selected_track` on the right track (`delete_track`, `move_track_to`), but `apply` ignores that and only clamps the old index.

**Failure:** Track 3 is selected and a script removes track 1. The selected index stays the same, so the next track down is now selected. The person's Delete Track or volume shortcut then acts on the wrong track.

**Fix:** Remember the selected track's id before applying and select that id afterwards, or take `after.selected_track`. **Test:** the failure above, failing without the fix.

### - [x] 895. An assistant's script can be applied after its request timed out (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the job keeps when its request arrived (`ScriptReply`); past `REPLY_WAIT` a running script is stopped and a finished one is not applied. Test: `issue895_a_late_script_is_never_applied`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:1730`: An assistant's script can be applied after the assistant was told it timed out. The Allow step may take up to 60 s and the script up to another 60 s (`WALL_LIMIT`), but the request is answered with 504 after 75 s. `script_tick` applies the result without checking how old the request is.

**Failure:** The person clicks Allow after 58 s and the script needs 20 s of wall time. At 75 s the client gets "did not answer in time" and sends the script again. The first run is still applied at 78 s, and the second one doubles every edit.

**Fix:** Keep `arrived` in `ScriptJob`, and stop the run without applying once `REPLY_WAIT` has passed, as `mcp_run_allowed` does. **Test:** the failure above, failing without the fix.

### - [x] 896. run_script skips the rate limit, the argument check and the Save Changes check (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the checks of `mcp_call` are one function (`mcp_admit`), which `mcp_answer` calls for run_script too. Test: `issue896_run_script_passes_the_same_gate`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:1338`: `run_script` skips the guardrails every other tool passes. `mcp_answer` handles it before `mcp_call`, so the requests-per-minute limit, the refusal of unknown arguments and the refusal while a Save Changes question is open never run.

**Failure:** The person is answering "Save changes?" and an assistant's `run_script` edits the session underneath, so what is saved is not what they were asked about. An assistant can also send scripts in a loop past the Preferences limit.

**Fix:** Move those checks from `mcp_call` into one function and call it from `mcp_answer` too. **Test:** the failure above, failing without the fix.

### - [x] 897. The Allow window shows a script's code before invisible characters are made visible (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `describe_call` shows code, text and every other string through `sanitize`, a script's name as one line of at most 64 characters (`script_name`), other values on one line. Test: `issue897_the_allow_window_shows_what_runs`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:3246`: The Allow window can show code that looks different from what runs. `describe_call` puts the raw `code`, `text` and `name` into the window, while `sanitize`, which makes invisible and bidirectional characters visible, runs only after Allow. The name's 64-character limit is not applied here either.

**Failure:** An assistant sends code with right-to-left override characters, so a harmful line reads as a comment in the Allow window. A name with line breaks can also imitate a short harmless script, with the real code far below it. The person allows it, and the hidden code runs.

**Fix:** Pass the code and text through `sanitize`, and clean and shorten the name, inside `describe_call`. **Test:** the failure above, failing without the fix.

### - [x] 898. A script's error text has no size limit (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `error_text` keeps 4000 characters and says how long it was. Test: `issue890_891_898_long_texts_never_hold_the_window`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:323`: A script's error text has no size limit. Printed text stops at 64 KB, but `error(...)` can carry a string of tens of MB. It is copied into the report, the console and the assistant's answer, and the Script panel lays it out as one label.

**Failure:** `error(string.rep("x", 50000000))` ends the script, and then the results view tries to lay out 50 MB of text. The window freezes or runs out of memory, and it happens again on each `get_script`, because `last_run` repeats the text.

**Fix:** Shorten the message in `error_text` to a few KB. **Test:** the failure above, failing without the fix.

### - [x] 899. track.group and track:send go by name: two groups or busses with one name are mixed up (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a group goes by its id (`Session::set_track_group`), a bus by its place. Test: `issue899_groups_and_busses_go_by_themselves`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:606`: Setting `track.group` to a group object can put the track in the wrong group. The setter turns the object into its name, and `op_set_track` takes the first group with that name after trimming it. `track:send(bus)` does the same with bus names (line 707).

**Failure:** Two groups are both called "Drums" and the script sets `t.group = second`: the track joins the first. With two busses called "Reverb", `t:send(second_bus)` feeds the first. A bus named "None" switches the send off or gives an error.

**Fix:** Use the group's id directly, and pass a bus's track index to `op_set_routing`, which already accepts one. **Test:** the failure above, failing without the fix.

### - [x] 904. add_volume_point and add_pan_point straighten the whole curve (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: one keyframe goes in with `curves::insert_key` (`op_add_keyframe`); the others keep their handles, and the 2,000 limit is gone. Test: `issue904_a_new_point_keeps_the_curves`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:779`: Adding one automation point from a script straightens the whole curve. `add_volume_point` and `add_pan_point` read back only each point's time and value and send them all to `op_set_automation`, which replaces the handles, so every Bezier and hold keyframe becomes a straight line. An envelope that already holds 2,000 points also refuses the new one.

**Failure:** The person drew a volume envelope with smooth curves and held steps. A script calls `t:add_volume_point(30, -6)`. All the curves and holds on that track are gone and the mix sounds different, while the change list only says "5 volume point(s)".

**Fix:** Insert the point and a default handle into the envelope directly, and keep the other keyframes' handles. **Test:** the failure above, failing without the fix.

### - [x] 907. set_track with a group moves the track but answers with the old index (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: set_track's answer names the track's new index, and the description says that indices can change. Test: `issue906_907_908_picks_and_answers_follow_the_tracks`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:2813`: After an assistant puts a track in a group, its next edits can hit another track. `op_set_track` may move the track to its group's place, but the answer still names the old index, and neither the answer nor the tool's description says that tracks moved.

**Failure:** The assistant calls `set_track {track: 5, group: "Drums"}`, and the Drums group sits at tracks 0 to 2. The track moves to index 3 but the answer says "track 5 group". The assistant then calls `remove_track {track: 5}` or sets its volume, and a different track is deleted or changed.

**Fix:** Find the track again by its id after grouping, return its new index, and say in the description that indices can change. **Test:** the failure above, failing without the fix.

### - [x] 908. Grouping a track from the assistant leaves rack picks on another track (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `forget_track_picks` when set_track changed the order; also after Group Tracks, a dragged track or group, and an undo that moves tracks (the same gap). Test: `issue906_907_908_picks_and_answers_follow_the_tracks`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:1687`: When an assistant groups a track, effects picked in the rack can end up belonging to another track. `set_track` with `group` reorders the tracks, but this branch never calls `forget_track_picks`, which Move Track and Duplicate Track call because rack picks are kept by track place (ISSUES #547). The `track.group` command leaves it out too.

**Failure:** The person has two effects picked in the rack of track 2. An assistant groups another track, so a different track now stands at place 2. When the person selects that track, two of its effects show as picked, and Delete or Cut removes them.

**Fix:** Call `forget_track_picks()` when `op_set_track` changed the track order. **Test:** the failure above, failing without the fix.

### - [x] 909. run_script is announced as harmless and safe to repeat (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the `runs` annotations. Test: `issue909_run_script_is_announced_truthfully`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:891`: AI clients are told that running a script is harmless and safe to repeat. `run_script` carries the `moves` annotations (`destructiveHint: false`, `idempotentHint: true`), although a script can delete tracks and clips and adds things again on each run. `remove_track`, `remove_clip` and `add_track` use `runs` for this reason.

**Failure:** A client that skips its own question for non-destructive tools runs a script that removes tracks without asking. A client that repeats idempotent calls after a lost answer runs `session.add_track("Bus")` twice, and the session gets two tracks.

**Fix:** Give `run_script` the `runs` annotations. **Test:** the failure above, failing without the fix.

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

## Effects and plug-ins (18: 2 High, 12 Medium, 4 Low)

### - [x] 884. Feature: AudioCraft's own effects back as "<Name> Classic" (1.6.0: "Extra") beside craft's, with notes (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-29, 1.6.0: 25 Extras (`src/fxextra.rs`, `Effect::Extra`): 1.4.0's code for each, its settings (the Reverb's Width, the Tube-modeled Compressor's Drive, the Guitar Suite's Tone, the Hiss Reduction's Above) kept with craft's effect again when a session is saved; under each counterpart in the Effects menu and the rack's list, with commands, scripts, MCP; a note on both in the dialog, rack window and menu tooltip (one table, `fxextra::EXTRAS`, docs/CRAFT-LIBS.md tested against it); Use the Extra Version (dialog, rack window, slot menu, `rack.use_extra_version`, one undo step, lanes kept). Tests: `extra_effects_sound_as_1_4_0_did` (87 cases rendered by b4899030, bit-exact on Windows x86_64), `fxextra::tests::*` (pairs, notes, commands, docs, wild values, the 1.0.6 fixture, sessions, the switch and its undo), the 1.4.0 tests of that code (`fxextra::old_tests`), `sessions_with_old_effect_settings_save_and_open` (nothing dropped now).
- **Note:** 2026-12-29, 1.7.0: renamed "Classic" by the person (stored form and command ids kept; "<Name> Extra" still read); Classic versions of Dynamics, Dynamics Processing and Single-band Compressor added (golden: 15 more cases rendered by b4899030). Found while doing so and fixed in our mapping (`fxcraft::makeup_before_limit`, test `dynamics_makeup_comes_before_the_limit`): since 1.5.0 the Dynamics' negative make-up played up to 30 dB louder and the Dynamics Processing's make-up came after its limit. Also fixed: lanes moved by Use the Classic Version stopped playing (`use_the_extra_version_is_one_step_and_keeps_the_lanes` now checks they play). 1.6.0's own release failed on GitHub's Linux test run (job 162549601296): `tests_script::library_calls_never_hold_the_window_long` (1.4.0's test, not this feature) demanded that a gsub over 4 MB runs to its end, but on GitHub's slower runner it took over 260 ms and the script limit stopped it, as designed (found from the log the person pasted). The test now asks usual sizes to work and lets the biggest end or reach the limit (nothing else). Two full WSL runs: 5fbd7adf, 1234 passed and a WSL-only converter failure (it trusts no file on the 9p-mounted F: drive); the 1.7.0 code run from WSL's own disk, 1237 passed.
- **Found:** 2026-12-29, version 1.5.0 (asked for by the person; a new feature, not a bug)

The person, after 1.5.0 moved the Effects menu onto craft-audio-dsp: "can you add back the other effects but with notes? like reverb extra?". Craft's effects keep their names and stay the default; AudioCraft's own come back as "<Name> Extra", each with a short plain note on both versions saying how they differ. Left out: the effects that sound about the same at their defaults, and the SoundCraft Ring Modulator and Bit Crusher (SoundCraft's code, not AudioCraft's).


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

### - [x] 911. Convolution Reverb builds its impulse in the audio callback for any room but the default (High)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a Convolution Reverb plays one silent frame where it is made (`craftfx::settle`), so its impulse is worked out there; another room is built off the audio thread and faded in (`CraftFx::hand_over`), never set in place. The rack's own craft Convolution Reverb plug-in is made ready the same way. Test: `tests_fxcraft::issue911_a_room_is_ready_before_it_plays`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:321`: A Convolution Reverb on any room but the default builds its impulse inside the audio callback. `CraftFx::new` creates craft's reverb with impulse 1, then `take` sets the saved room, which only marks it dirty; `fx.reset()` does not rebuild, so the first `process` generates the impulse and its FFTs.

**Failure:** A session saved with room Cathedral (kind 4) is played, or the room is changed in the dialog during playback: the first block generates a 3.5 s stereo impulse and up to about 1,400 FFTs in the callback, far longer than a 256-frame buffer, so there is a dropout. It repeats after each Stop, as `Chain::flush` makes the effect again.

**Fix:** Build it off the audio thread (run one silent block and reset in `CraftFx::new`, and make `take` return false when `impulse` changes so a fresh processor is built). **Test:** the failure above, failing without the fix.

### - [x] 912. An automated level cut can play tens of dB louder than asked in several craft effects (High)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: what craft's range can't hold plays as a gain of `CraftFx`'s own before or after the effect (`BEFORE`, `AFTER`), gliding over 20 ms: Hard Limiter boost and ceiling, both equalizers' master, Scientific gain, Multiband, Tube and Single-band output, Dynamics make-up and limit, and the Mastering's maximizer (not in the report, the same fault). Multiband's Output Gain now also plays its last 6 dB. Test: `tests_fxcraft::issue912_a_level_cut_is_as_deep_as_asked`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:108`: An automated level cut can play tens of dB louder than asked, the fault 1.7.0 fixed only for the two Dynamics. Lanes for these settings run -60..24 dB, but craft clamps Hard Limiter input boost at 0 and ceiling at -24, Graphic EQ master at -24 (line 267), Parametric EQ master at -30 (80), Multiband output at -18 (216), Tube output (242) and Scientific gain (300) at -30, and Dynamics output and limit at -30 (438-439).

**Failure:** A 1.4.0 session fades a track with a Graphic Equalizer master lane down to -60 dB: it now stops at -24 dB, 36 dB louder. A Hard Limiter Input Boost lane at -20 dB plays at 0 dB, 20 dB louder.

**Fix:** Apply what craft's range cannot hold as an extra gain in `CraftFx`, or give these lanes craft's range. **Test:** the failure above, failing without the fix.

### - [x] 915. The DeEsser cuts treble almost all the time at its default settings (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the threshold goes over 18 dB higher (a level of the sibilance as heard at the usual -18 dBFS, against craft's own scale): the default -30 is craft's default -12. Ordinary sound loses 0.5 dB of treble in the test where it lost 6.3. The knob covers what craft plays (-58..-18 dB); stored values stay as they are. Test: `tests_fxcraft::issue915_the_deesser_takes_sibilance_only`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:202`: The DeEsser cuts treble almost all the time at its default settings. Our threshold was an absolute level of the sibilance band in dBFS; craft's is the band's level relative to the whole signal, and the stored number is passed over unchanged.

**Failure:** Default threshold -30: craft ducks whenever the band above 6.5 kHz is within 30 dB of the full signal and above -70 dBFS, which is most speech and music, so up to 10 dB of treble goes even on quiet material that 1.4.0 left alone. The knob's -60..-40 all play as -40.

**Fix:** Convert the threshold to craft's relative scale (or change the default), or keep the 1.4.0 DeEsser as a Classic. **Test:** the failure above, failing without the fix.

### - [x] 916. Automating an FFT Filter point can overrun small audio buffers (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a moved point never sets craft's curve on the audio thread: the effect builder makes the new curve and it fades in (`heavy`, `CraftFx::retune_mut`), nothing allocated or freed there; an offline render still sets it in place, exactly (`Processor::update_here`). Test: `tests_fxcraft::issue916_a_moving_curve_is_built_elsewhere`, `issue800_live_effects_with_moving_lanes_allocate_nothing`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:458`: Automating an FFT Filter point can overrun small audio buffers. `take` calls craft's `set_param` for each changed value, and each call works out the whole curve again (a sort, log2 and powf for each of 1,025 bins at 48 kHz, more at higher rates). Moving one point also moves the filled-in points around it, so this happens several times a block, up to 16.

**Failure:** A lane on `points.1.0` (frequency) or `points.1.1` (gain) moves during playback at 64-128 frames, worse at 192 kHz: thousands of log/pow evaluations with sorting run in every callback and the sound drops out.

**Fix:** Set all points in one step with one recompute, or mark the curve dirty and compute it once per block. **Test:** the failure above, failing without the fix.

### - [x] 917. A setting can stay at its old value after a list in an effect changes length (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `take` drops what it holds past the settings sent. Test: `tests_fxcraft::issue917_no_setting_stays_behind_when_a_list_changes`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:551`: A setting can stay at its old value after an edit that changes a list's length. `take` caches sent values by position; when a shorter list sends fewer values, the cache's tail keeps stale entries, and a later longer list with the same tail value is skipped as already sent.

**Failure:** Notch Filter with 2 notches, Q 12 (width 0); remove a notch, set Q 60 (width 2); jump back in History or load a preset to 2 notches and Q 12 in one step. Position 10 still says width 0, so craft keeps width 2 (Q 50) while the dialog shows Q 12.

**Fix:** Clear the entries past `i` after each `take`, or cache by parameter id. **Test:** the failure above, failing without the fix.

### - [x] 918. Adding a Classic effect in front of another Classic cuts the other one's tail (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: every slot takes its own instance (by uid) first, then the others look for one; two Classic effects are the same only when their effects are (`Effect::same_kind`). Test: `tests_fxcraft::issue918_a_classic_in_front_keeps_the_next_ones_tail`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with both undone the tail is cut and the test fails (either alone already keeps it)
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/dsp.rs:4902`: Adding a Classic effect in front of another Classic cuts the other one's tail. In `Chain::update_slots`, `same` compares only the outer enum kind, and every Classic is `Effect::Extra`, so a new slot takes the running processor of a different Classic, cannot use it and drops it.

**Failure:** A Reverb Classic is ringing; a Delay Classic is inserted before it. The Delay slot takes the reverb's processor, `update` and `retune` fail and it is dropped, then the Reverb slot finds its own gone and is made new: the tail stops with a click.

**Fix:** Compare the inner effects of two `Extra`s here and at line 4934, and give instances with a matching uid their processors first. **Test:** the failure above, failing without the fix.

### - [x] 919. A Dynamics limit can be passed for some milliseconds when the make-up becomes a cut (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: craft's limiter threshold follows the gain after it while that glides, in steps of 32 frames (`CraftFx::follow_limit`). Test: `tests_fxcraft::issue919_the_limit_holds_while_settings_jump`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:439`: A Dynamics limit can be passed briefly when the make-up goes from 0 or more to a cut. `makeup_before_limit` raises the limiter threshold by the cut, which craft applies at once, while the matching output cut glides over 20 ms.

**Failure:** Limit -20 dB, make-up moved from 0 to -24 dB by a preset, a stepped lane or a script on loud material: the ceiling jumps to 0 dB while the output is still near 0 dB, so a burst up to 20 dB over the limit is heard for some milliseconds.

**Fix:** Glide both together, for example apply the cut as a gain before the limiter instead of raising the threshold. **Test:** the failure above, failing without the fix.

### - [x] 920. Parametric EQ bands that do not fit craft's slots are silently dropped (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: bands craft has no slot for (a notch or band-pass, a second pass filter or shelf, a sixth peak) make the whole equalizer play on AudioCraft's original one (`kept_original`), its curve drawn, and the dialog says so. Test: `tests_fxcraft::issue920_923_924_nothing_is_left_out_without_a_word`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:66`: Parametric EQ bands that do not fit craft's nine slots are silently dropped. The `_ => {}` arm skips a second high-pass, low-pass or shelf, a sixth peak, and every Notch and Band Pass band, all of which 1.4.0 played.

**Failure:** An older session or a script holds an EQ with a Notch band at 50 Hz or six peaks: it opens without an error, the band is still listed, and it no longer does anything.

**Fix:** Play the bands left over with our own biquads (or keep the 1.4.0 equalizer for such settings), and say so in the dialog. **Test:** the failure above, failing without the fix.

### - [x] 921. Several effect knobs go past what craft plays (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the dialogs of craft's versions end where craft's effects do (`fxcraft::top`: Multiband splits, DeEsser frequency, threshold and reduction, flanger Width, Scientific order, noise Reduce By, Guitar Suite cabinet), and the dialog tells about a stored value past them (delay times and attacks too). The Classic versions keep 1.4.0's ranges. Test: `tests_fxcraft::issue921_knobs_end_where_crafts_effects_do`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:208`: Several knobs still go past what craft plays, so part of their travel does nothing and older settings change. Multiband Low/Mid goes to 2000 Hz (craft stops at 1000), Mid/High to 16000 (8000), Output Gain to 24 dB (18); also DeEsser frequency 16000 (12000) and Max Reduction 40 (24), flanger Width 20 ms (4.7), Scientific Filter order 16 (12), noise Reduce By 60 dB (40), and delay times stored over 2000 ms.

**Failure:** A 1.4.0 session with Multiband splits at 1500 Hz and 12 kHz plays with splits at 1000 Hz and 8 kHz while the dialog shows 1500 and 12000.

**Fix:** Give craft's versions craft's ranges in the dialogs and tell the user when a stored value is cut. **Test:** the failure above, failing without the fix.

### - [x] 922. Effects on files with more than two channels may be made anew in the audio callback (unconfirmed) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: confirmed: nothing prepared the chain again after a flush. The chain keeps its channel count and makes every processor ready for it (`Chain::make`): after a Stop, an edit and a rate change. Test: `tests_fxcraft::issue922_a_stop_keeps_the_channels_ready`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:605`: A file with more than two channels may make its craft effects anew inside the audio callback. `CraftFx` is always built for 2 channels and `process` calls `remake`, which allocates and builds the whole effect; `Chain::flush` replaces processors through `make` without calling `prepare` for the file's channel count. The Loudness Meter does the same for mono or many channels (src/fx3.rs:151).

**Failure:** A 5.1 file with a rack Reverb is played, stopped (flush) and played again: the first block builds new reverb lines in the callback. A mono file with a Loudness Meter builds a new meter there.

**Fix:** Have the chain remember its channel count and call `prepare` in `flush`; first check that callers do not already prepare again after a flush, which this review did not establish. **Test:** the failure above, failing without the fix.

### - [x] 923. A DeHummer set to another frequency than 50 or 60 Hz notches the wrong one (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: any frequency but 50 and 60 Hz plays on 1.4.0's own notches, side by side with craft's (`HumFilter`): it changes between them with a fade, so lanes on the frequency stay and never restart it (instead of leaving it out of the lanes, which would have stopped saved ones). Test: `tests_fxcraft::issue923_the_hum_frequency_sweeps`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:164`: A DeHummer set to another frequency now notches the wrong one. Anything from 55 Hz up plays as 60 Hz and the rest as 50, while 1.4.0 notched the stored frequency, and `freq` is still offered as a 20-20000 Hz lane.

**Failure:** A session, script or lane sets the DeHummer to 100 Hz: 60, 120, 180 Hz are notched and the 100 Hz hum stays.

**Fix:** Play other frequencies with our own notches, and leave `freq` out of the lanes for craft's version. **Test:** the failure above, failing without the fix.

### - [x] 924. An FFT Filter curve with more than eight points loses its detail (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a curve of more than eight points plays on AudioCraft's original FFT Filter, and the dialog says so. Test: `tests_fxcraft::issue920_923_924_nothing_is_left_out_without_a_word`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with `kept_original` undone the test fails (at its first case, #920)
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:480`: An FFT Filter curve with more than eight points loses its detail. `fft_points` reads such a curve at eight evenly spaced frequencies, so a narrow dip or peak between them disappears.

**Failure:** A curve of 9 points (the curve editor adds points without a limit) with a -40 dB dip at 1 kHz between 900 and 1100 Hz: none of the eight sample frequencies falls in the dip and it is not applied.

**Fix:** Pick the eight points that keep the curve closest, or set craft's bins from the full curve, and tell the user when points are lost. **Test:** the failure above, failing without the fix.

### - [x] 925. A Rate Divide set on an older session's Bit Crusher is lost when the effect is built again (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: a Rate Divide replaces the old rate in Hz, in the running effect and in the saved settings when it is moved; the dialog shows the divide that plays (`craftfx::saved_value`). Test: `tests_fxcraft::issue925_926_an_old_bit_crushers_rate`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/craftfx.rs:205`: A Rate Divide set on a Bit Crusher from an older session is lost when the effect is built again. The slot's stored settings keep the old `sample_rate` beside the new `rate_divide`; `PluginProc::new` sets both, then `prepare` turns `sample_rate` into `rate_divide` and overwrites the user's value. The dialog also shows the default 4 until the knob is moved, not the divide that plays.

**Failure:** A pre-1.5.0 session has the Bit Crusher at 8 kHz; Rate Divide is turned to 2 during playback and heard. The export, or the reopened session, builds the effect again and plays divide 6, while the dialog shows 2.

**Fix:** Rewrite the stored settings once on opening (Hz to divide, `sample_rate` removed), or let an explicit `rate_divide` win. **Test:** the failure above, failing without the fix.

### - [x] 926. Changing an old Bit Crusher's sample rate while it plays does nothing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the old rate in Hz is heard at once and worked out again at another device rate. Test: `tests_fxcraft::issue925_926_an_old_bit_crushers_rate`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/craftfx.rs:233`: Changing an old Bit Crusher's sample rate while it plays does nothing. `set_param("sample_rate")` only stores the Hz value and returns true; it becomes `rate_divide` at the next `prepare`, which also takes it away, so a later change of device rate keeps the old divide.

**Failure:** A pre-1.5.0 session has a lane on the Bit Crusher's sample rate: the lane moves but the sound stays. With 8 kHz stored, going from 48 to 96 kHz output keeps divide 6 and plays at 16 kHz.

**Fix:** Remember the prepared rate, convert at once, and keep the Hz value for the next `prepare`. **Test:** the failure above, failing without the fix.

### - [ ] 927. The rack plug-in Convolution Reverb still builds its impulse in the audio callback when its room changes while playing (unconfirmed) (Medium)

- **Status:** Open
- **Found:** 2026-12-30, commit `b591905c` (reported by the 1.7.1 fix run, not checked by the review session)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/craftfx.rs` (`craft:convolution_reverb`): #911 fixed the effect in `src/fxcraft.rs`; the rack plug-in version still rebuilds its impulse in the callback.

**Failure:** the plug-in's room, size or damping is moved during playback: the impulse and its FFTs are made in the callback, and the sound can drop out.

**Fix:** Use #911's way here too: build the new processor off the audio thread and fade it in. **Test:** a room change while processing makes no impulse in the callback.

### - [ ] 928. The DeEsser window's curve is always drawn 24 dB deep, whatever Max Reduction says (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-30, commit `b591905c` (reported by the 1.7.1 fix run, not checked by the review session)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/dsp.rs` (the DeEsser's window): the curve is drawn at a fixed -24 dB, since the first version.

**Failure:** Max Reduction is set to 6 dB: the curve still shows 24 dB.

**Fix:** Draw the curve to the set Max Reduction. **Test:** the curve's depth follows the setting.

## Interface (8: 5 Medium, 3 Low)

### - [ ] 883. Feature: a Script window where the person and the AI write and run the same scripts (Low)

- **Status:** Fixed (round one 1.3.0: the engine and the assistant's tools; round two 1.4.0: the Script window)
- **Fixed:** 1.4.0, round two: the Script window (`src/script_panel.rs`; Window > Script, a dockable panel): egui's multi-line field in code mode with line numbers, Luau colours, indent on Enter, find, its own undo (the app's shortcuts stand back while it has the focus; Escape leaves); Run (Ctrl+Enter, one undo step named after the script), Trial Run (Ctrl+Shift+Enter, "nothing was changed"), Stop, New / Open / Save, Saved (open, run, rename, delete, Open Scripts Folder; also Multitrack > Scripts), Examples (the docs' tested text), Help (searchable); an error's line is marked and its message goes there. Saved scripts are `.luau` files in the Scripts folder (safe names, only inside it, written whole, damaged / huge / non-text refused); unsaved text is kept in a draft. MCP: `get_script`, `write_script` (based on a version; never over the person's typing or unsaved text: "Assistant's version" with Take It / Keep Mine; one Ctrl+Z in the editor takes it back; lines marked until edited or run; the panel opens without taking the focus, a preference), `run_script` without code runs the window's text; untrusted text shows hidden characters as escapes. Also: a library call that can't pause stops 250 ms past its slice (260 ms measured), `table.sort` takes at most 1,000,000 items (about 0.1 s). Tests: `src/tests_script_window.rs` (`the_editor_and_the_session_keep_their_own_undo`, `shortcuts_wait_while_typing`, `run_trial_and_stop_from_the_window`, `errors_go_to_their_line_and_find_finds`, `the_assistant_writes_beside_never_over`, `code_the_assistant_runs_shows_in_the_window`, `unsaved_text_survives_a_restart`, `saved_scripts_are_kept_safe`, `script_tools_follow_the_permission_levels`, `untrusted_text_shows_what_it_is`, `a_big_script_stays_smooth`, `examples_help_and_the_empty_window`, `the_run_button_runs_one_undo_step`, `the_editor_is_in_the_screen_reader_tree`) and `library_calls_never_hold_the_window_long`.
- **Fixed:** 1.3.0, round one: `src/script.rs` runs Luau (mlua 0.12.3, luau0-src 0.24.1+luau748, vendored) in Luau's sandbox, a fresh state per run, on a copy of the session, a slice a frame on the window's thread (never the audio thread); its result is one undo step, an error / Stop (Multitrack > Stop Script, `script.stop`) / limit (10 s, 64 MB, 64 KB of output, 200,000 edits) changes nothing, a trial run lists what would change, an edit made meanwhile is never overwritten. The API (session, tracks, clips, groups, markers, selection, playhead, tempo, automation, effects, print, a seeded random) reuses the assistant's editing tools (`mcp::op_*`). MCP: `run_script` (trial = reading, a run = Edit level; the Allow window shows the name and the code; history "Assistant: <name>") and `script_help` (docs/SCRIPTING.md, whose examples a test runs). Builds on Windows; Linux (zig 2.28) and macOS (aarch64) compiled from a probe. Tests: `src/tests_script.rs`. Left: round two (the Script window with shared editing and saved scripts).
- **Found:** 2026-12-28, version 1.1.0 (asked for by the person; a new feature, not a bug)
- **Note:** 2026-12-28: to be built after track groups, so scripts can use groups too.

The person asked for code-based editing beside the MCP tools (2026-12-28): one script does a whole edit, with loops and conditions, instead of one tool call per change; "make it a window I and the AI write into, so I can see what it does and I can do stuff too".

**The window**
- A dockable Script window: code editor (colours, line numbers, error marks on the line), Run, Trial Run, Stop, an output list, and saved scripts that can be run from a menu. It works without any AI.
- The AI writes into the same window over MCP, live, so the person sees the code before and while it runs, and can change it. Who wrote what is shown. The AI never overwrites what the person is typing: it gets a conflict to read first, or puts its version beside it.
- New MCP tools to read the script, change it, run it and read its output. They follow the assistant's permission level; at the levels that ask first, a script the AI wrote runs only after the person allows it.

**Running**
- A script can only use AudioCraft's own actions (the commands and MCP tools it already has): no files, network, programs or loading of code.
- One undo step for a whole script. An error or Stop puts everything back.
- Trial Run lists what would change and changes nothing.
- Limits on time and memory, so an endless loop stops; the window stays usable and the audio thread is never touched.
- Example: fade every clip shorter than one second and spread them across the stereo field

**Language (decided by the person, 2026-12-28):** Lua, in its Luau version, embedded with the `mlua` crate. It is small, made for running untrusted scripts inside a program (sandbox, a hook to stop a running script, a memory limit), easy to read, known in audio from REAPER, and AIs write it well. To check first: its C++ part builds on every platform the project ships for, and its licence is listed. The same language, window and names in AbleCraft (its #1045), so scripts feel the same in both; share the code between the two if CraftLibs is a fit.

**Fix:** build it in two rounds: (1) the script engine with one undo step, trial run, limits and the MCP tools; (2) the window with shared editing and saved scripts. **Tests:** a script's edits undo in one step; an error halfway leaves the session as it was; an endless loop and a memory hog are stopped; files, network and programs are out of reach; the AI's change does not overwrite the person's typing; a trial run changes nothing.

### - [x] 900. A script draft over 256 KB is lost at the next start (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the draft loads at any length, a file up to 16 MB opens and saves, the window says when a text is too long to run, and an assistant's text is measured after `sanitize` too. Test: `issue900_a_long_text_is_never_lost`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script_panel.rs:192`: A long unsaved script is lost at the next start. The editor has no length limit, and `save_draft` writes any size, but `load_draft` drops a text over 256 KB without a word. `sanitize` can also push an assistant's text over the limit after it was checked. Save has the same gap: it writes a file that `read_script_file` then refuses to open.

**Failure:** The person pastes a 300 KB script with a data table, works on it and closes AudioCraft. At the next start the window is empty, and the next change overwrites the draft that still held the text.

**Fix:** Load the draft at whatever size was written, say when a text is too long to run, and check the length after `sanitize`. **Test:** the failure above, failing without the fix.

### - [x] 901. Renaming or deleting a script leaves the old path in the draft (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: rename and delete write the draft (`files_changed`). Test: `issue901_the_draft_follows_a_rename_and_a_delete`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script_panel.rs:594`: After a rename or delete, a restart brings back the old file path. `script_rename` and `script_delete` change `doc.path` without raising `version` or calling `save_draft`, so the draft on disk keeps the old path and name.

**Failure:** The person renames the open script "Fades" to "Short fades" and closes AudioCraft. At the next start the window shows "Fades" again. Save then writes a new Fades.luau without asking, and later edits go there and not into the renamed script.

**Fix:** Call `save_draft()` at the end of both, as `script_save` does. **Test:** the failure above, failing without the fix.

### - [x] 902. The last words typed in the Script window can be missing at the next start (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `on_exit` writes the draft, and a failed write is no longer taken for written (`draft_version` is None). Test: `issue902_905_closing_keeps_the_last_words_a_screenshot_nothing`, `issue902_a_failed_write_is_tried_again`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script_panel.rs:498`: The last words typed before closing can be missing at the next start. The draft is written at most every 500 ms from the frame loop, and `on_exit` in src/layout.rs never writes it. `save_draft` also ignores a failed write and marks the version as saved, so it is not tried again.

**Failure:** The person pastes a block of code into the Script window and presses Alt+F4 within half a second of the last draft write. The pasted block is gone at the next start, with no question asked.

**Fix:** Save the draft in `on_exit` when `version != draft_version`, and set `draft_version` only after a successful write. **Test:** the failure above, failing without the fix.

### - [x] 903. The Script panel reads the Scripts folder from disk on every frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the list is read only while a menu that shows it is open, and kept for a second (`kept_scripts`). Test: `issue903_the_scripts_folder_is_not_read_every_frame`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script_panel.rs:789`: The Script panel reads the Scripts folder from disk on every frame. `saved_scripts()` lists the folder and checks each file on the window's thread even while the Saved menu is closed. REVIEW.md's interface checklist names "slow work every frame (disk, decoding on the UI thread)".

**Failure:** The settings folder is on a network profile or a sleeping disk, or holds hundreds of scripts. With the Script panel open, every frame waits for the disk, so typing and playback drawing stutter.

**Fix:** Read the list when the menu opens, or keep it for a second or two. **Test:** the failure above, failing without the fix.

### - [x] 905. A Script window screenshot overwrites the person's script draft (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `script_draft_tick` writes nothing in a screenshot run. Test: `issue902_905_closing_keeps_the_last_words_a_screenshot_nothing`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script_panel.rs:500`: Taking a Script window screenshot destroys the person's unsaved script. `--scriptshot` (src/app.rs:1866) puts an example in the document with version 1 and draft version 0, and `script_doc_tick` then writes it over the real `script-draft.json`. Autosave is off in a screenshot run, but this write is not.

**Failure:** The person has an unsaved script in the draft and closes AudioCraft. Then `audiocraft --screenshot out.png --scriptshot wide` is run to retake a picture. At the next normal start the Script window holds the example, and the person's text is gone.

**Fix:** Return early from `script_doc_tick` when `self.screenshot` is set, as autosave does. **Test:** the failure above, failing without the fix.

### - [x] 906. After a script runs, Delete can remove keyframes the person never picked (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: `forget_picked_keys` after a script is applied (the same call undo and closing a session use). Test: `issue906_907_908_picks_and_answers_follow_the_tracks`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:1644`: After a script runs, Delete can remove keyframes the person never picked. Picked keyframes are remembered by their place in the envelope, and `apply` replaces the envelopes without clearing that pick. `restore_session_hist` in src/app.rs clears `multi_drag.key_sel` for exactly this reason (REVIEW item 142).

**Failure:** The person has keyframe 2 of a track's volume lane selected and runs a script that calls `set_volume_points` with new points. Keyframe 2 of the new envelope now counts as selected, and pressing Delete removes it.

**Fix:** Clear `key_sel` and `key_sel_seen` in `script_finish` after a result is applied. **Test:** the failure above, failing without the fix.

### - [x] 910. sanitize lets some invisible characters through (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.1: the list (`hidden`) has the tags, the variation selectors and the fillers too. Test: `issue910_every_invisible_character_shows`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script_panel.rs:243`: Some invisible characters still get through `sanitize`. The list leaves out the Unicode tag characters (U+E0000 to U+E007F), variation selectors, U+034F, U+115F, U+1160 and U+3164.

**Failure:** An assistant's script has a track name in a string that contains tag characters. It looks identical to the real name in the editor but does not match it, so the person cannot see why the script behaves differently from what it says.

**Fix:** Add these ranges to `hidden`. **Test:** the failure above, failing without the fix.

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
