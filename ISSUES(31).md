# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-24: 31 open issues** (1 High, 4 Medium, 26 Low; 7 open, 10 fixed in part, 14 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 871 | Audio engine | Low | Linux: an rtkit grant that lands after the `is_realtime` check is still never put back | Fixed | 2026-12-24 | 2026-12-24 |
| 873 | Audio engine | Low | The MIDI Out thread wakes every 20 ms for its whole life, and its Drop can freeze the interface | Fixed | 2026-12-24 | 2026-12-24 |
| 874 | Audio engine | Low | #860 is still open on native Wayland: a hidden window there never reports itself hidden | Fixed | 2026-12-24 | 2026-12-24 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 875 | Files: open, import, export | Low | macOS: a start from Finder also opens the last session first | Fixed | 2026-12-24 | 2026-12-24 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Fixed in part | 2026-12-08 | 2026-12-24 |
| 859 | Effects and plug-ins | Medium | A slider drag in a Rack Effect window becomes two Undo steps when the button is released in the same frame as the last move (stress C1: Loudness Meter) | Fixed | 2026-12-24 | 2026-12-24 |
| 863 | Effects and plug-ins | Medium | #859 is still open for Track, Master and Clip racks: a quick slider drag there is still two Undo steps | Fixed | 2026-12-24 | 2026-12-24 |
| 870 | Effects and plug-ins | Low | #363: the caret check is untested and asks about the foreground thread | Fixed | 2026-12-24 | 2026-12-24 |
| 872 | Interface | Low | Rescan MIDI Devices no longer reopens an output that is already open | Fixed | 2026-12-24 | 2026-12-24 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Fixed in part | 2026-12-09 | 2026-12-24 |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Fixed in part | 2026-12-21 | 2026-12-24 |
| 862 | Tests and startup | High | macOS: every start aborts since 1.0.2 (the Finder open-files handler replaces winit's app delegate) | Fixed | 2026-12-24 | 2026-12-24 |
| 864 | Tests and startup | Medium | `issue859_a_track_eq_flick_is_one_undo_step` fails on Linux CI: the drag does not move the gain | Fixed | 2026-12-24 | 2026-12-24 |
| 866 | Tests and startup | Low | The #748 test does not notice if the sweep stops calling `forget_earlier_runs_config` | Fixed | 2026-12-24 | 2026-12-24 |
| 867 | Tests and startup | Low | Two more save tests fail with a leftover folder from a reused process id (like #338) | Fixed | 2026-12-24 | 2026-12-24 |
| 868 | Tests and startup | Low | The rare failures #747, #748 and #763 are still unexplained after 1.0.2 | Fixed in part | 2026-12-24 | 2026-12-24 |
| 869 | Tests and startup | Low | Test holes: process-wide counters can make three tests pass on their own; item168 fails on Python 2 | Fixed | 2026-12-24 | 2026-12-24 |
| 865 | CI | Low | The Linux CI start step needs libxkbcommon-x11-0 | Fixed | 2026-12-24 | 2026-12-24 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Fixed in part | 2026-11-26 | 2026-12-24 |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Fixed in part | 2026-12-08 | 2026-12-24 |

## Audio engine (4: 4 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 871. Linux: an rtkit grant that lands after the `is_realtime` check is still never put back (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: rtkit's answer tells a timeout from a refusal (`Answer::TimedOut`: zbus's I/O error that timed out); a timed-out request whose thread is not real-time (yet) ends `Outcome::Pending`: the thread stays registered (the handler puts it back if it turns real-time and overruns) and rests (src/rtkit.rs). Test: `issue871_a_timed_out_request_keeps_the_thread_registered`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the timeout treated as a refusal the test fails; Linux clippy clean.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/rtkit.rs:116: if rtkit acts after zbus gave up and after the new check, the thread turns real-time after `make_realtime` returned None; its WORKERS slot is already cleared, so the SIGXCPU handler never demotes it. Found by validator A.

**Fix:** On a zbus timeout (not a refusal reply) keep the Granted registration in WORKERS; the soft RLIMIT_RTTIME is already set, so the handler will demote the thread if it ever turns real-time. **Check:** a Fake whose `ask` times out and whose `is_realtime` is false keeps the thread registered.

### - [x] 873. The MIDI Out thread wakes every 20 ms for its whole life, and its Drop can freeze the interface (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: the MIDI Out thread blocks on its channel (no wake-up every 20 ms); its drop sets the closing flag, wakes the thread with one message and waits for its "done" for half a second at most, then lets it end on its own (src/midi.rs). Test: `issue873_a_hung_midi_output_lets_go_in_time` (a stand-in whose send hangs 3 s: the drop returns within a second); #345's tests pass.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with an unbounded wait the test fails (3 s).
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/midi.rs:193: the thread polls every 20 ms even when idle; `Drop` (midi.rs:234-236) joins it on the UI thread with no time limit, so a driver `send` that hangs freezes the interface. Found by validator A.

**Fix:** Block on the channel (`recv`, or `recv_timeout` only while a delayed note-off is pending); in Drop wait for the join through a channel for at most ~500 ms, then let the thread go. **Check:** a test with a stand-in output whose send blocks: dropping returns within 1 s; #345's tests still pass.

### - [x] 874. #860 is still open on native Wayland: a hidden window there never reports itself hidden (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: `App::logic` catches up unless the window is known to be shown (`visible() != Some(true)`), so native Wayland, where a hidden window never says so, is covered (src/layout.rs). Test: `issue860_a_hidden_window_still_catches_up_the_owed_flush` (now also with minimized and occluded unknown).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the old `== Some(false)` check the test fails in its second case.
- **Found:** 2026-12-24, medium review of 1.0.2 (the review session, review-c9) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/layout.rs:229: `App::logic` catches up only when `visible() == Some(false)`. On native Wayland winit returns `None` for `is_minimized` and never sends `Occluded`, so egui's `visible()` stays `None`, while eframe still runs logic-only passes for the hidden window (native/run.rs:372-388). After a seek during a stall the owed sync and flush wait until the window shows again (the #860 symptom). Affects `AUDIOCRAFT_WAYLAND=1` and sessions with no `DISPLAY`. Found by the medium review.

**Fix:** Call the catch-up unconditionally in `logic` (it runs right before `ui` on every full pass) and remove it from `sync_engine`, or check `visible() != Some(true)`. Extend issue860's test with `minimized`/`occluded` left as `None`. **Check:** the extended test fails with the old `Some(false)` check.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (0)

## Files: open, import, export (2: 2 Low)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Note:** 2026-12-24: nothing more can be checked here (as before): an ARM64 Linux machine is needed.
- **Note:** 2026-12-24: nothing more can be checked here: the offer by processor is tested through `builds_on`; that `builds()` passes the real processor can only fail on a machine that is not x86_64. Left: an ARM64 Linux machine (or an ARM Linux CI runner) where Get FFmpeg offers no download.
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 875. macOS: a start from Finder also opens the last session first (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: `App::new` takes the files the system queued before the window existed into the files it was started with, before it decides whether to open the last session (src/app.rs). Test: `issue875_files_handed_over_before_the_window_count_as_given`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: without the change the test fails (the queue left for the first frame).
- **Found:** 2026-12-24, medium review of 1.0.2 (the review session, review-c9) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/app.rs:1529, src/layout.rs:577: Finder's `openURLs` arrives before `App::new`, so the files wait in `SYSTEM_OPENED` while argv is empty and `no_files` is true; with "Open the last session on start-up" on, the whole last session loads first (with its relink prompts), then the first frame opens the Finder file. On Windows and Linux the file comes as an argument, so only it opens. Depends on #862 being fixed. Found by the medium review.

**Fix:** In `App::new` take the files already waiting in `SYSTEM_OPENED` into `files` (or count them as files given) before deciding to reopen the last session. Harness test: push a path into the queue, build the app with the reopen setting on, assert only that file is open. **Check:** fails without the change.

## Effects and plug-ins (4: 2 Medium, 2 Low)

### - [x] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Fixed in part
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

### - [x] 859. A slider drag in a Rack Effect window becomes two Undo steps when the button is released in the same frame as the last move (stress C1: Loudness Meter) (Medium)

- **Status:** Fixed
- **Fixed:** 1.0.3: the rest is #863 (the session's racks) and #864 (the Track EQ test on Linux).
- **Note:** 2026-12-24: the fixer's own check, not a validation: see #863 and #864.
- **Fixed:** 1.0.2: the rack's catch-up counts the release frame as the pointer still down (`any_down() || any_released()`, src/layout.rs), so a Rack Effect window that writes the value it was let go at after the catch-up makes no second step; Undo in that frame still steps (`App::undo` catches up first). Track EQ checked: its gain writes only while the drag is held, so a release frame writes nothing and the drag stays one step; `session_hist_catch_up` is left as it is (a test keeps it so). Tests: `issue859_a_rack_slider_flick_is_one_undo_step` (Mix dragged, the button let go in the same frame as the last move: one step, one Undo back, Redo forward) and `issue859_a_track_eq_flick_is_one_undo_step`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the rack test failed before the fix (two steps) and fails with the line undone; with it, it and the 10 other rack-history tests pass. `--stress` C1 at 1.0.2: see the CHANGELOG entry (no Loudness Meter problem).
- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: proven for a file's rack: `any_down()` back at layout.rs:492 fails "one step for the drag" (3 vs 2); the Track EQ guard fails with `session_hist_catch_up(false)` (3 vs 1). Not fixed: the Rack Effect windows of Track, Master and Clip racks still split a drag (#863), and the Track EQ test fails on Linux CI (#864)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #863
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Stress row C1 "Undo and Redo of effect panel changes (a file's rack)" (src/stress.rs:1514-1523) lists Loudness Meter under "Undo did not restore" in 1.0.0 and 1.0.1. Reproduced at 27140790: one drag of Target Loudness from -23 to -12.04 made two "Effects Rack" steps (hist_pos 2 to 4): -11.959 (the last move frame) and -12.041 (written in the release frame), so one Undo gives -11.959 instead of -23. Cause: src/layout.rs:479 sets `pointer = any_down()` and :500 calls `rack_catch_up(pointer || by_keys)` before `rack_windows` draws (:520); on the release frame `any_down()` is already false, so `App::rack_catch_up` (src/app.rs:600-621) cuts a step from the previous value, then the slider writes its release value (`rack_set`, src/rack.rs:1063-1065) and the next frame records a second step. With real input it happens on any quick flick-and-release of any rack slider or number box; only the meter trips the stress run because its window is still settling its width. `session_hist_catch_up(down)` at layout.rs:470 uses the same rule and the Track EQ windows draw after it (:521), so Track EQ drags may split the same way. Found by a helper of the review session.

**Fix:** src/layout.rs:479 becomes `let pointer = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());` (Undo in that frame still works: `App::undo` calls `rack_catch_up(false)` first, app.rs:3138). Do the same for `session_hist_catch_up` at :470 if a Track EQ drag splits too (test it). Make `stress::Window::press` `pub(crate)` and add to tests_review.rs `rack_slider_drag_released_with_a_move_is_one_undo_step`: release with a final move in the same frame, assert one step, one Undo back to -23, and Redo (fails before: hist_pos 3, expected 2; the helper proved it), plus the Track EQ twin. `--stress` C1 must then show no Loudness Meter problem.

### - [x] 863. #859 is still open for Track, Master and Clip racks: a quick slider drag there is still two Undo steps (Medium)

- **Status:** Fixed
- **Fixed:** 1.0.3: the session's catch-up counts the release frame as the pointer still down too (`any_down() || any_released()`, src/layout.rs; one `pointer` now serves the rack's and the session's catch-up). Test: `issue863_a_session_rack_slider_flick_is_one_undo_step` (a track's, the Master's and a clip's Rack Effect window: the Mix flicked and let go in the move's frame is one step, one Undo back, Redo forward).
- **Note:** 2026-12-24: the fixer's own check, not a validation: the test failed before the fix (track: 3 steps for 2) and fails with `any_down()` alone; with it, it and the 11 other history tests pass.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/rack.rs:1063 writes these racks with `rack_set(.., None)` and relies on `session_hist_catch_up(down)`, and `down` at src/layout.rs:477 is still `any_down()` only, so on the release frame a step is cut before the slider writes its release value. Proof: a probe test (track 0 Amplify, Mix slider flicked and released in the same frame) fails 3 vs 2. Found by validator A.

**Fix:** src/layout.rs:477 becomes `let down = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released()) || typing;` (validator A tested it: the probe and both #859 tests pass). Add the probe as a regression test (track, master and clip rack, one Undo back to the start value, Redo). **Check:** the full suite stays green.

### - [x] 870. #363: the caret check is untested and asks about the foreground thread (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: the caret check asks about this thread (`GetGUIThreadInfo(GetCurrentThreadId())`), and `focus_takes_text` is reached by a test with a real window and caret (src/plugdock.rs). Test: `issue870_a_window_with_a_text_caret_takes_space` (a popup that never becomes the foreground: without a caret no, with a blinking caret yes, the caret gone no).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with `GetGUIThreadInfo(0)` back the test fails (the foreground thread is another program's).
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/plugdock.rs:1158 calls `GetGUIThreadInfo(0)`, which reads the foreground thread, not this thread as its comment says; `caret_blinks_in` (:1152) is reached by no test (item131 calls `is_text_field` directly). Found by validator C.

**Fix:** Use `GetGUIThreadInfo(GetCurrentThreadId())`. Add a Windows test: create a child window, `CreateCaret`, `ShowCaret`, `SetFocus`, assert `focus_takes_text()` is true; after `DestroyCaret` it is false. **Check:** fails with `caret ||` removed or the caret check returning false.

## Interface (1: 1 Low)

### - [x] 872. Rescan MIDI Devices no longer reopens an output that is already open (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: Rescan MIDI Devices drops the output before `open_midi` (its drop closes the port first, so #345 stays), so the output is opened again (src/extras.rs). Test: `issue872_rescan_reopens_the_midi_output`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: without the line the test fails (the output kept).
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/extras.rs:520 calls `open_midi`, which since #345 keeps an unchanged output, so a MIDI Out device unplugged and plugged back stays dead, against the command's doc (extras.rs:47: closes and reopens both). Found by validator A.

**Fix:** In "midi.rescan" set `self.extra.midi_out = None;` before `open_midi()` (the new Drop closes the port first, so #345 stays fixed). Test with the stand-in output: rescan reopens it (a new open counted). **Check:** fails without the line.

## Tests and startup (11: 1 High, 2 Medium, 8 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #862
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

- **Status:** Fixed in part, see #862
- **Note:** 2026-12-24: the start abort is fixed (#862, winit's delegate kept); files handed over before the window count as given (#875). Left for a Mac: Open With and the Dock icon open files (AudioCraft running and not); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Fixed:** 1.0.2: macOS: an application delegate of AudioCraft's own (`src/finder.rs`, objc2, the versions winit uses) takes `application:openURLs:` and hands the paths to `instance::system_opened`; the next frame opens them with the double-clicked ones. So the files a launch from Finder opens arrive too, AudioCraft makes its event loop itself on macOS (`eframe::create_native`) and sets the delegate before it runs; a window that never showed on that path is still reported as one that could not open (src/main.rs). CI's macOS jobs now start the built app once (`--screenshot --demo`) and keep the picture. Test: `issue624_files_the_system_hands_over_are_opened` (the queue, filled before the window exists, opened by the frame).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the queue never drained the test fails; the macOS build type-checks here (`cargo clippy --target aarch64-apple-darwin`, clean). Left for a Mac: a file opened with Open With > AudioCraft, and one dropped on the Dock icon, open (AudioCraft running and not running); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the queue part is proven, but `finder::install()` replaces winit's app delegate and every macOS launch aborts (#862, High)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #862
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 747. `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (Low, unconfirmed)

- **Status:** Fixed in part, see #868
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
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: the same likely cause as #748: the test clicks by the Multitrack layout (header width, track heights), which a settings folder left by an earlier run with the same process id changed; this run's settings folder is now emptied first (see #748).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; covered by #748's test.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-21, the builder's full test run for 0.36.31 (Windows, `--test-threads=1`)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: NOT validated: same as #748, planted leftovers do not make issue430 fail; the cause is unknown (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_review.rs` (`issue430_a_deleted_row_leaves_the_frames_layout`): one full run reported it FAILED (992 passed); its message was not kept. The next full run, two runs of every `tests_review` test and five runs of it alone all passed. Nothing in the 0.36.31 changes touches the Multitrack rows or the header menu, so something an earlier test leaves behind (a shared setting, the menu state) may change what it finds; like #747 and #748.

**Fix:** Run the suite in a loop keeping the output, read the failing assertion, and make the test set what it depends on itself. **Test:** the test passes in 20 full runs.

### - [x] 862. macOS: every start aborts since 1.0.2 (the Finder open-files handler replaces winit's app delegate) (High)

- **Status:** Fixed
- **Fixed:** 1.0.3: winit's delegate stays the application's delegate. `finder::install` adds `application:openURLs:` to the class of the delegate winit set (`class_addMethod`, objc2's runtime; a class that already answers it keeps its own), after the event loop is made and before it runs, and sets that same delegate again so AppKit reads what it answers; the method hands the paths to the existing queue (`instance::system_opened`) and never panics (src/finder.rs). The event loop of AudioCraft's own on macOS stays: the method must be there before the launch hands its files over. `application:openFiles:` is not added: AppKit calls `openURLs` when the delegate answers it (macOS 10.13 and later).
- **Note:** 2026-12-24: the fixer's own check, not a validation: `cargo clippy --target aarch64-apple-darwin` clean (the same code builds for Intel). The proof is CI: the macOS arm64 and Intel start steps run the real startup path. The open-files event itself needs a Mac (#624). The queue's test (`issue624_files_the_system_hands_over_are_opened`) is kept.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/finder.rs:42 (called from src/main.rs:656) installs its own NSApplication delegate. The pinned winit fork (60d49bec) sets its own delegate in `EventLoop::new` (event_loop.rs:247), and `ApplicationDelegate::get` panics when the delegate is not winit's (app_state.rs:239). CI run 51509074025, macOS arm64 start step: "tried to get a delegate that was not the one Winit has registered", a panic in a function that cannot unwind, Abort trap 6 (exit 134). Every launch, normal ones too; the DMG built in that job is affected. 1.0.2 was not released because CI failed; v1.0.1 is still the latest release. Windows and Linux are unaffected. Found by validator C.

**Fix:** Keep winit's delegate. After the event loop is built, add `application:openURLs:` (and `application:openFiles:`) to winit's delegate class with `class_addMethod` (objc2 runtime), pushing the paths into the existing `system_opened` queue, then set the same delegate again with `setDelegate:` so AppKit re-reads what it responds to. Alternative that avoids touching winit's class: register an `NSAppleEventManager` handler for `kAEOpenDocuments` ('aevt'/'odoc') from an `NSApplicationWillFinishLaunchingNotification` observer. Remove the separate event loop at launch if it is only there for the replaced delegate. **Check:** the CI start steps on macOS arm64 AND macOS Intel must pass (they run the real startup path); keep issue624's queue test. If neither approach can be shown working on CI, take `finder::install()` out so macOS starts again, and leave #624 open.

### - [x] 864. `issue859_a_track_eq_flick_is_one_undo_step` fails on Linux CI: the drag does not move the gain (Medium)

- **Status:** Fixed
- **Fixed:** 1.0.3: the Track EQ's gain bar says what it is to accessibility (a slider named "EQ Gain", src/equi.rs), and the test finds it by that name (`find_slider`), not by a guess at a tall narrow shape (which found something else on Linux). Test: `issue859_a_track_eq_flick_is_one_undo_step`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the name taken away the test fails (no slider found); on Windows it passes. The Linux CI tests job is the proof.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

CI run 51509074025, Linux `tests` job: tests_review.rs:11636 panicked "(the drag moved the gain: 0 -> 0)"; 1134 passed, 1 failed. On Windows it passes. Probably the Track EQ window or its slider sits at a different place on Linux (fonts, screen size or window placement), so the test's pointer misses the slider. Found in CI by the review session.

**Fix:** Find the slider's rect from the drawn frame (the widget's response rect, or an id lookup as other tests do) instead of fixed coordinates, and give the test a fixed screen size and font setup; assert first that the press lands on the slider. **Check:** green on the Linux CI tests job, and still failing on Windows when `session_hist_catch_up(false)` is put back.

### - [x] 866. The #748 test does not notice if the sweep stops calling `forget_earlier_runs_config` (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: the sweep's two steps are `prefs::sweep_old_test_folders_in(base, me)`, which the once-per-run sweep calls; #748's test runs it, not the helper alone. Test: `issue748_an_earlier_runs_settings_folder_with_this_id_is_emptied`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the call to `forget_earlier_runs_config` taken out of the sweep the test fails.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

tests_review.rs:2240 calls the helper directly, so removing the call from the sweep (prefs.rs:645) still passes. Found by validator B.

**Fix:** Test through the sweep: plant a leftover config folder under a test pid, run `sweep_old_test_folders_in(base, me)` (or the function the sweep really uses), assert it is emptied. **Check:** fails with the call removed.

### - [x] 867. Two more save tests fail with a leftover folder from a reused process id (like #338) (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: `test_dir` empties its folder the first time a run asks for it (later calls in the run keep what the run put there), so every test folder named by a reused process id starts empty, the two save tests among them (src/tests_app.rs). Test: `issue867_a_test_folder_starts_empty_in_each_run`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the emptying taken out the test fails.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Proven with planted leftovers on the fixed binary: the test at tests_app.rs:9001 fails at :9013, the one at :9066 fails at :9084. Both still use `test_dir`, which keeps an earlier run's files when Windows reuses the pid. Found by validator B.

**Fix:** Switch both to `fresh_test_dir` (or make `test_dir` empty its folder the first time each process uses it, which covers every test at once). **Check:** with a planted leftover both pass; with the old helper both fail.

### - [x] 868. The rare failures #747, #748 and #763 are still unexplained after 1.0.2 (Low)

- **Status:** Fixed in part
- **Fixed:** 1.0.3: not reproduced, no cause found; the three tests now say what the next failure needs: #748's the pick, the rack it is for, the mode, the current file and the slots; #763's where the header was pressed, the lanes and rows, the menu item; #747's every text painted in its last frame.
- **Note:** 2026-12-24: tried: the three tests in full-suite order (`tests_review` 4 times, 489 tests each, and `tests_app` 4 times, 216 each, `--test-threads=1`), all passed; in 1.0.2, 30 runs of each alone under load. Shared state looked at: libtest runs each test on a thread of its own (thread-locals start fresh); every Harness has its own egui context, a fixed screen size and a test clock; the process-wide statics a test can change (theme, brightness and saturation, snap colour, shortcuts, live preferences) are set again by each `App::new`; the "unread" flags only stop saving; craft-ui reads the wall clock only for animations, not gestures.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Validator B: the folders the 1.0.2 fix empties are never read under `cfg(test)` (prefs.rs:755 and workspace.rs:747 return defaults); planted leftovers (header width 400, track height 300, zoom 2, a bad workspaces file, recent.json) leave issue430 and issue730 passing. For #747, egui's debug assertions were already on for tests (Cargo.toml:118). So the 1.0.2 changes are harmless but not the cause.

**Fix:** Look for shared state between tests in one process instead: statics (egui ids, `midi::lights`, console, PARKS), window positions remembered in `egui::Memory`, and timing (frame dt). Run the three tests 200 times each in a full-suite order (`--test-threads=1`, after the tests that run before them) and log the first failing frame's state (window rect, pointer, layer order). Make each test start from a fresh `egui::Context` with fixed screen size and dt. **Check:** 200 full runs without a failure, and write down what was found.

### - [x] 869. Test holes: process-wide counters can make three tests pass on their own; item168 fails on Python 2 (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: (1) parks are counted by the pool (`LivePool::parks`, in the closure the worker loop hands to `Rest::park`), not by a process-wide counter. (2) the #339 test puts the MIDI lights out first (`midi::reset_lights`) and checks the change its own send made. (3) `python_runs` asks for Python 3.6 or newer (`python_at_least`). Tests: `issue858_an_idle_worker_parks_through_rest_park`, `issue339_send_test_note_plays_middle_c_on_midi_out`, `issue869_only_a_new_enough_python_counts`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: (3) fails with the version check back to `--version`; (1) fails with the pool's count taken out of the park closure; (2) is a robustness change (with the reset undone the test still passes alone).
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) tests_review.rs:12197: the `PARKS` counter is shared by the whole process, so a pool left alive by an earlier test can make the park test pass. (2) The #339 test checks `midi::lights()`, also process-wide. (3) item168: where `python` is Python 2, `--version` succeeds and the generator then fails, so the test fails instead of skipping. Found by validators B and C.

**Fix:** (1) Count parks per pool (a counter in the pool's shared state, read by the test). (2) Reset the lights at the start of the test and check the change caused by this test's own send (or give the stand-in output its own counter). (3) `python_runs` checks for Python 3.6 or newer (`-c "import sys; sys.exit(sys.version_info < (3,6))"`). **Check:** each fails on its mutation.

## Build and release (0)

## CI (1: 1 Low)

### - [x] 865. The Linux CI start step needs libxkbcommon-x11-0 (Low)

- **Status:** Fixed
- **Fixed:** 1.0.3: the Linux start step installs libxkbcommon-x11-0 and every other Debian package the app's own check names for an X11 window (libx11-6, libxcursor1, libxrandr2, libxi6, libxkbcommon0, libegl1). Test: `issue865_the_linux_start_step_installs_what_the_app_checks` (reads the check's table in src/main.rs and the step in build.yml).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with libxkbcommon-x11-0 taken out of the step the test fails. The CI start step itself is the proof.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

.github/workflows/build.yml:102: the new xvfb start step (#332) exited 1 with "system libraries are missing (the keyboard) ... libxkbcommon-x11-0". Found by validator C.

**Fix:** Add `libxkbcommon-x11-0` to that step's `apt-get install` (and anything else the app's own check names). **Check:** the Linux start step passes on CI and uploads a screenshot.

## Code quality (0)

## Checks on real hardware and software (7: 7 Low)

### - [ ] 327. A plug-in window reconnecting during playback, with real VST3s (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: tests never load real plug-ins; `plug_reattach` is covered with stand-in windows (tests_review: the plug-in window tests). Left: your own VST3s, a window reconnecting while playing.
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Each plug-in window reconnects to the copy that plays (`plugdock::plug_reattach`). It can't be tried here (tests never load real plug-ins), so it needs a check with your own VST3s during playback.

### - [ ] 328. A hosted plug-in heard through the real sound device (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: the mix and the effect chain are tested to the sample (render hashes, the stress run); left: a hosted plug-in heard through the real sound card.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: a hosted plug-in (Replika) heard through the real sound device.

### - [ ] 329. Docked VST3 / CLAP editors drawing and taking the mouse (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: docking is tested with stand-in windows; left: real VST3/CLAP editors drawing and taking the mouse in the Plug-ins panel.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.

### - [ ] 330. A multichannel interface (8 or more channels) on Windows (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: picking the widest format and the extra devices' formats is tested (`widest`, `at_rate`, `usable_at`); left: an interface with 8 or more channels on Windows.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code. Windows' shared mode offers only the device's mix format (checked: every device here lists 2 channels), so such an interface shows its channels only if Windows' speaker setup gives the device that many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would need the ASIO SDK (Steinberg's licence) and is not built in.

### - [ ] 331. A real AI assistant connecting over MCP (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: the handshake an assistant makes (initialize, the protocol version, the tools list, calls, the HTTP origin checks) is tested; left: a real assistant connecting.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and tests: a real AI assistant connecting over MCP.

### - [x] 332. The Linux build on a real Linux desktop (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: the start step's missing package is in (#865); left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager, the rtkit grant and its demotion, MIDI through ALSA.
- **Fixed:** 1.0.2: CI's Linux job starts the built app once on a virtual display (`xvfb-run`, Mesa's software OpenGL, `--screenshot --demo`) and keeps the picture, so a Linux start that fails is seen on every push. rtkit's decisions are tested on every system (src/rtkit.rs tests).
- **Note:** 2026-12-24: left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager (XWayland), the rtkit grant and its demotion, MIDI through ALSA.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the new Linux start step on CI exited 1: the runner lacks libxkbcommon-x11-0 (#865), so no Linux start has been shown yet
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #865

Checked only in code and CI: the Linux build run on a Linux desktop.

### - [x] 339. A MIDI keyboard and a MIDI synth with the MIDI In / Out lights (Low)

- **Status:** Fixed in part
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
