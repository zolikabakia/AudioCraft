# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-24: 23 open issues** (0 High, 2 Medium, 21 Low; 7 open, 6 fixed in part, 10 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 860 | Audio engine | Low | A seek during a stall after a session change stays silent and frozen for as long as the window is minimized or covered | Fixed | 2026-12-24 | 2026-12-24 |
| 861 | Audio engine | Low | Linux: an rtkit D-Bus timeout counts as a refusal, but the thread may have been made real-time anyway and then never rests | Fixed | 2026-12-24 | 2026-12-24 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Fixed in part | 2026-12-08 | 2026-12-24 |
| 859 | Effects and plug-ins | Medium | A slider drag in a Rack Effect window becomes two Undo steps when the button is released in the same frame as the last move (stress C1: Loudness Meter) | Fixed | 2026-12-24 | 2026-12-24 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Fixed | 2026-12-08 | 2026-12-24 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Fixed | 2026-12-08 | 2026-12-24 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Fixed in part | 2026-12-09 | 2026-12-24 |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Fixed | 2026-12-20 | 2026-12-24 |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Fixed | 2026-12-20 | 2026-12-24 |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Fixed | 2026-12-21 | 2026-12-24 |
| 857 | Tests and startup | Low | Untested guards from 0.38.7, and item168 needs Python | Fixed | 2026-12-23 | 2026-12-24 |
| 858 | Tests and startup | Low | #857's test holes: item168 mistakes a broken generator for no Python, and three guards pass when undone | Fixed | 2026-12-24 | 2026-12-24 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Fixed in part | 2026-11-26 | 2026-12-24 |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Fixed in part | 2026-12-08 | 2026-12-24 |

## Audio engine (3: 3 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 860. A seek during a stall after a session change stays silent and frozen for as long as the window is minimized or covered (Low)

- **Status:** Fixed
- **Fixed:** 1.0.2: `App::logic` (eframe calls it alone while the window is minimized or covered, and before each shown frame) runs the engine's catch-up when the window is hidden (`viewport().visible() == Some(false)`): the frame's own choice, shared as `App::engine_catch_up` (`top_up_reserves` while playing, `catch_up_owed` otherwise) (src/layout.rs, src/app.rs). The take's chunks while hidden were already kept filled by the recording's pool helper. Test: `issue860_a_hidden_window_still_catches_up_the_owed_flush` (a sync and a flush owed during a stall, the workers finish, one hidden `logic` call: both made, the next block plays from the new place).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with `logic` doing nothing the test fails (both still owed); with it, it passes.
- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/layout.rs:224 (`impl eframe::App for App` has no `logic`), :389 (`sync_engine` runs only in `ui`), src/engine.rs:1258 (the waker skips this case on purpose since #856). In the pinned eframe fork a minimized or occluded root window gets no `ui` pass; eframe calls only `App::logic` (at most every 100 ms after `request_repaint`), and AudioCraft keeps the default empty `logic`. So nothing calls `catch_up_owed` and `render` stays on the `flush_owed` idle branch (engine.rs:516) with `pos` frozen until the window shows again, possibly hours; while recording `rec_wait` keeps growing. Scenario: the session changes and a seek happens during a stall, then the window is minimized or fully covered before the workers finish. Found by validator B.

**Fix:** Add `fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) { if ctx.input(|i| i.viewport().visible() == Some(false)) { self.catch_up_hidden(); } }` with `App::catch_up_hidden()` calling `self.engine.catch_up_owed()` (interface thread, the right one for building chains; the callback sets `wake` on every block and the waker calls `request_repaint`, so `logic` runs about every 100 ms while hidden). Test: owe a sync and a flush, let the workers finish, call `catch_up_hidden` with the window hidden, assert both are cleared and the next render is not gated; it must fail without the call.

### - [x] 861. Linux: an rtkit D-Bus timeout counts as a refusal, but the thread may have been made real-time anyway and then never rests (Low)

- **Status:** Fixed
- **Fixed:** 1.0.2: a request rtkit refused (a call given up after its 500 ms timeout too) checks `Steps::is_realtime` (`sched_getscheduler(0)` in a real-time class, the reset-on-fork bit ignored); a thread that is real-time all the same takes the put-back path, with `StillRealtime` (tracked, resting) when that is refused. `make_realtime`'s doc says it returns the grant when the put-back is refused (src/rtkit.rs). Test: `issue861_a_timed_out_request_that_was_granted_is_put_back`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the check undone the test fails (NotGranted with the thread left real-time); Linux: `cargo clippy --all-targets --target x86_64-unknown-linux-gnu` clean. rtkit on a real desktop is still #332.
- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/rtkit.rs:216: a 500 ms D-Bus timeout is treated as a refusal, but rtkit may still have made the thread real-time after zbus gave up. That thread is then real-time, missing from the handler's list (`WORKERS`) and never rests, so a long render can reach the hard limit (SIGKILL). Older than 1.0.1. Also rtkit.rs:177-179's doc says `make_realtime` returns None when a SIGXCPU came during the request; it now returns Some when the put-back is refused (`Outcome::StillRealtime`). Found by validator A.

**Fix:** In `request`'s `Some(false)` branch add a `Steps::is_realtime` check (`sched_getscheduler(0)` has the real-time class): if real-time, take the `demote()` path, with `StillRealtime` (tracked, resting) when that is refused. Test with a `Fake` whose `ask` returns `Some(false)` and whose `is_realtime` returns true: the outcome is a demotion (or StillRealtime), never NotGranted with the thread left real-time. Fix the doc comment at :177-179.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (0)

## Files: open, import, export (1: 1 Low)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Note:** 2026-12-24: nothing more can be checked here: the offer by processor is tested through `builds_on`; that `builds()` passes the real processor can only fail on a machine that is not x86_64. Left: an ARM64 Linux machine (or an ARM Linux CI runner) where Get FFmpeg offers no download.
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

## Effects and plug-ins (2: 1 Medium, 1 Low)

### - [x] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Fixed in part
- **Fixed:** 1.0.2: Space also goes to a plug-in window with a blinking text caret in it (`GetGUIThreadInfo`: this thread's caret in the focus window or a child): a framework that draws its text boxes inside one window of its own shows where typing goes with the system caret. Different from the plan: `DLGC_WANTCHARS` alone is no text box (such frameworks answer it for their whole editor, so Space would never play or stop from one; item131's test says so); the caret is what tells typing apart (src/plugdock.rs). Test: `item131_space_goes_to_plugin_text_fields` (a JUCE class with a caret is a text field, without one it is not).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the caret ignored the test fails. Left for a real machine: a JUCE plug-in's text box on Windows, to see that it shows the system caret while typing (if it doesn't, Space there still plays).
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 859. A slider drag in a Rack Effect window becomes two Undo steps when the button is released in the same frame as the last move (stress C1: Loudness Meter) (Medium)

- **Status:** Fixed
- **Fixed:** 1.0.2: the rack's catch-up counts the release frame as the pointer still down (`any_down() || any_released()`, src/layout.rs), so a Rack Effect window that writes the value it was let go at after the catch-up makes no second step; Undo in that frame still steps (`App::undo` catches up first). Track EQ checked: its gain writes only while the drag is held, so a release frame writes nothing and the drag stays one step; `session_hist_catch_up` is left as it is (a test keeps it so). Tests: `issue859_a_rack_slider_flick_is_one_undo_step` (Mix dragged, the button let go in the same frame as the last move: one step, one Undo back, Redo forward) and `issue859_a_track_eq_flick_is_one_undo_step`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the rack test failed before the fix (two steps) and fails with the line undone; with it, it and the 10 other rack-history tests pass. `--stress` C1 at 1.0.2: see the CHANGELOG entry (no Loudness Meter problem).
- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Stress row C1 "Undo and Redo of effect panel changes (a file's rack)" (src/stress.rs:1514-1523) lists Loudness Meter under "Undo did not restore" in 1.0.0 and 1.0.1. Reproduced at 27140790: one drag of Target Loudness from -23 to -12.04 made two "Effects Rack" steps (hist_pos 2 to 4): -11.959 (the last move frame) and -12.041 (written in the release frame), so one Undo gives -11.959 instead of -23. Cause: src/layout.rs:479 sets `pointer = any_down()` and :500 calls `rack_catch_up(pointer || by_keys)` before `rack_windows` draws (:520); on the release frame `any_down()` is already false, so `App::rack_catch_up` (src/app.rs:600-621) cuts a step from the previous value, then the slider writes its release value (`rack_set`, src/rack.rs:1063-1065) and the next frame records a second step. With real input it happens on any quick flick-and-release of any rack slider or number box; only the meter trips the stress run because its window is still settling its width. `session_hist_catch_up(down)` at layout.rs:470 uses the same rule and the Track EQ windows draw after it (:521), so Track EQ drags may split the same way. Found by a helper of the review session.

**Fix:** src/layout.rs:479 becomes `let pointer = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());` (Undo in that frame still works: `App::undo` calls `rack_catch_up(false)` first, app.rs:3138). Do the same for `session_hist_catch_up` at :470 if a Track EQ drag splits too (test it). Make `stress::Window::press` `pub(crate)` and add to tests_review.rs `rack_slider_drag_released_with_a_move_is_one_undo_step`: release with a final move in the same frame, assert one step, one Undo back to -23, and Redo (fails before: hist_pos 3, expected 2; the helper proved it), plus the Track EQ twin. `--stress` C1 must then show no Loudness Meter problem.

## Interface (1: 1 Low)

### - [x] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Fixed
- **Fixed:** 1.0.2: a dropped `MidiOut` closes its port before it returns: its thread sees a closing flag (also while a note's end holds a sender), sends the closing All Notes Off and lets go of the port, and the drop joins it; `open_midi` opens the output again only when its choice changed (a new MIDI In choice or a rescan keeps it) (src/midi.rs, src/extras.rs). The port's connection is now a sink handed to the thread (`MidiOut::with_sink`), which the tests give a stand-in. Tests: `issue345_a_dropped_midi_output_closes_its_port_first` (a note's end pending: the port let go and the closing message sent when the drop returns), `issue345_only_a_changed_midi_out_choice_reopens_the_output`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the drop not waiting, and with the output always reopened, each test fails. Trying a real Windows MIDI port held by another program is part of #339.
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

## Tests and startup (8: 1 Medium, 7 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #624
- **Note:** 2026-12-24: the event handler is in (#624): what is left is the check on a Mac and the document types in `scripts/build-macos.sh` (see #624).
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read: `scripts/build-macos.sh`, which CI's macOS job runs, writes no `CFBundleDocumentTypes`. The open-files event handler stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### - [x] 338. A save test failed once in a parallel run (Low)

- **Status:** Fixed
- **Fixed:** 1.0.2: likely cause found by reading: `edited_take` used `test_dir`, which keeps what is in the folder, and the folder's name ends in the process id, which Windows reuses: a folder left by an earlier run (killed, or failed before cleaning up) with the same id could hold `s.acsession` already, and "the session was not written" then fails though the save wrote nothing. `edited_take` and the four sesx tests that check a file is absent now start from an emptied folder (`fresh_test_dir`) (src/tests_app.rs). Test: `issue338_a_save_tests_folder_starts_empty`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the test fails with `edited_take` back on `test_dir`. Tried to reproduce: 30 runs of the test alone while a full test run went on beside it (all passed). Not reproduced; the cause above fits the failure's message (it lists the folder's files).
- **Note:** 2026-12-22: tried to reproduce: 50 runs of the test alone beside five full test runs (all passed, 1052 each), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (the test passed in each; it runs in `tests-windows`). Not reproduced, cause not found. Since `.cargo/config.toml` sets RUST_TEST_THREADS=1, `rebuild_check` no longer runs the tests in parallel, which is where it failed.
- **Found:** 2026-12-08, branch `review/verify-older` (a `rebuild_check` run, which runs `cargo test` with several threads)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)
- **Note:** 2026-12-08: the test now says, when it fails, which files the folder holds, the status line and any message shown, so the next failure shows the path the save took; four full parallel runs in a row passed, so it could not be made to fail here.

`src/tests_app.rs:9616` (`a_source_that_cannot_be_put_in_place_fails_the_save`, Windows): it holds
the source WAV open sharing nothing, saves the session, and expects no session file. Once, in a
parallel run, the session file was there ("the session was not written" failed at `:9636`); the
next full parallel run and every one-thread run passed. Reading `save_session` and
`commit_session_save` did not show how the save could get past the held file: it is
synchronous, and moving the held WAV aside (`rename_retrying`) should fail every retry. Either
the save does take a path that does not move the WAV (a free name chosen because
`same_file`/`exists` could not read the held file), or another test touches the same folder or
state.

**Fix:** find the path the save took when it passes (log which source path it chose); make the
test hold the file the way the save looks at it, or make the save fail the same way every time.
**Test:** the test passes 20 parallel runs in a row.

### - [x] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Fixed in part
- **Fixed:** 1.0.2: macOS: an application delegate of AudioCraft's own (`src/finder.rs`, objc2, the versions winit uses) takes `application:openURLs:` and hands the paths to `instance::system_opened`; the next frame opens them with the double-clicked ones. So the files a launch from Finder opens arrive too, AudioCraft makes its event loop itself on macOS (`eframe::create_native`) and sets the delegate before it runs; a window that never showed on that path is still reported as one that could not open (src/main.rs). CI's macOS jobs now start the built app once (`--screenshot --demo`) and keep the picture. Test: `issue624_files_the_system_hands_over_are_opened` (the queue, filled before the window exists, opened by the frame).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the queue never drained the test fails; the macOS build type-checks here (`cargo clippy --target aarch64-apple-darwin`, clean). Left for a Mac: a file opened with Open With > AudioCraft, and one dropped on the Dock icon, open (AudioCraft running and not running); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 747. `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (Low, unconfirmed)

- **Status:** Fixed
- **Fixed:** 1.0.2: the test sets what the warning depends on itself: egui's ID-clash warning switched on (`warn_on_id_clash`, on by default only where debug assertions are) and a screen to show it on (the default input had none) (src/tests_app.rs).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run, and a full run of the test program run directly (passed; the direct-run failures noted in earlier cycles were runs of a mutated binary left by the mutation checks). Not reproduced.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's full test runs for 0.36.15 (Windows, `--test-threads=1`)

`src/tests_app.rs:4506`: in one of three full runs of the test program the test failed at "a deliberate clash is seen" (973 passed, 1 failed); the run before and after passed, and it passed alone five times out of five. egui's `check_for_id_clash` itself is deterministic, so something the process shares (fonts loaded on another thread, a test before it) may leave the warning's text out of the shapes. Not seen before 0.36.15; the tests added in that round don't touch egui's options or fonts.

**Fix:** Find what the warning text depends on (run the suite in a loop, log the shapes when it fails) and make the test wait for it or set it itself. **Test:** the test passes in 20 full runs.

### - [x] 748. `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (Low, unconfirmed)

- **Status:** Fixed
- **Fixed:** 1.0.2: a likely cause found: the tests keep their settings (preferences, workspaces, recent files) in `audiocraft-test-config-<process id>` in the temporary folder, and the sweep of old test folders kept this run's own by name. A folder left by an earlier run whose process had the same id (Windows reuses them; "right after an interrupted session") was read as this run's settings, which can move the panels and change which rack a click goes to: in the failures the picks belonged to another rack target when the drag remapped them (the window, remapped in the same call, moved). The sweep now empties this run's own settings folder once, before the run writes there (`prefs::forget_earlier_runs_config`) (src/prefs.rs). Test: `issue748_an_earlier_runs_settings_folder_with_this_id_is_emptied`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the test fails with the folder kept. Tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; the cause fits the failure (only after an interrupted run).
- **Note:** 2026-12-22: tried to reproduce: 100 runs beside full test runs (all passed; the issue's own test bar), five full runs (passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's mutation checks for 0.36.15 (Windows, the test alone)

`src/tests_review.rs` (`issue730_the_drag_moves_the_open_window`): right after an interrupted session, while another test run may have been going on the same machine, the test failed three times in about 20 runs, each time with a rack pick naming another effect: after the drag ["Hard Limiter", "Single-band Compressor"] instead of ["Amplify", "Single-band Compressor"], once after Remove Effect ["Hard Limiter"] instead of ["Amplify"]. Afterwards it passed 80 times out of 80 (30 with a log of the pick after every step, 20 with every core busy). The harness gives egui made-up times, and nothing that changes `rack_picked` reads the clock, so the cause is not known; a pick on the wrong effect is what #532 was about, so it may be a real (rare) app bug.

**Fix:** Find what can shift the pick (run it in a loop beside a full test run, log the pick and the slots each frame when it fails). **Test:** the test passes in 100 runs beside a full suite.

### - [x] 763. `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (Low, unconfirmed)

- **Status:** Fixed
- **Fixed:** 1.0.2: the same likely cause as #748: the test clicks by the Multitrack layout (header width, track heights), which a settings folder left by an earlier run with the same process id changed; this run's settings folder is now emptied first (see #748).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; covered by #748's test.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-21, the builder's full test run for 0.36.31 (Windows, `--test-threads=1`)

`src/tests_review.rs` (`issue430_a_deleted_row_leaves_the_frames_layout`): one full run reported it FAILED (992 passed); its message was not kept. The next full run, two runs of every `tests_review` test and five runs of it alone all passed. Nothing in the 0.36.31 changes touches the Multitrack rows or the header menu, so something an earlier test leaves behind (a shared setting, the menu state) may change what it finds; like #747 and #748.

**Fix:** Run the suite in a loop keeping the output, read the failing assertion, and make the test set what it depends on itself. **Test:** the test passes in 20 full runs.

### - [x] 857. Untested guards from 0.38.7, and item168 needs Python (Low)

- **Status:** Fixed
- **Fixed:** 1.0.2: the rest is #858's four parts (see #858).
- **Note:** 2026-12-24: the fixer's own check, not a validation: see #858.
- **Fixed:** 1.0.1: (1) `issue857_the_wakers_flush_waits_for_the_workers`: a flush owed with the workers busy stays owed through the waker's step, and is made once they finish. (2) `issue857_the_interface_keeps_room_for_mixes_the_dropper_cant_take`: with the drop queue full and `retired` full, `top_up_reserves` makes room for 32 again; the live cache starts with room for 32. (3) the park and its timing are `Rest::park`, which the worker loop calls with its `park_timeout` and the test with a no-op and a 200 µs sleep (`Rest::parked` folded into it). (4) item168 is skipped with a message when no Python runs (`python_or_skip`), never failed; AGENTS.md says the full check needs Python. (5) `retired` keeps room for 32 (`RETIRED_ROOM`, in `live()` and each playing frame), and each growth on the audio thread is counted and said in the console by the interface (src/engine.rs, src/session.rs, src/tests_review.rs, AGENTS.md). Tests: the three above, `issue850_only_a_park_that_slept_counts_as_a_rest` (now through `Rest::park`), `issue857_a_growth_of_retired_is_counted`, `issue857_the_licence_check_is_skipped_without_python`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: each fails on its mutation: the `free` guard taken out of `catch_up_flush`, no `reserve` in `top_up_reserves`, `live()` reserving 8, every park counted as a rest, the growth not counted, `python_or_skip` expecting a Python; with the fix all pass.
- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `27140790`: (1) the `free()` guard (engine.rs:353) and (2) the reserves in `top_up_reserves` and `live()` each fail their test; (4) the test really skips with only the Windows Store aliases; (5) the growth count is proven. Holes: `reserve(8)` in `top_up_reserves` still passes; a worker loop that bypasses `Rest::park` passes; with Python present a broken generator is reported as "no Python" and passes; the console line and the count's reset are untested (#858)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #858
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) engine.rs:353: removing the `&& self.cache.free()` guard in `catch_up_flush` passes all 74 `issue8*` tests, yet would bring back #847 through the waker. (2) session.rs:2666: removing `retired.reserve(8)` in `top_up_reserves` is caught by no test. (3) session.rs:3607: a worker-loop call site that counts every park as a rest passes (the test calls `Rest::parked` directly). (4) item168 now runs the real generator and `expect`s a Python: `cargo test` fails on a machine without Python (or with only the Windows Store aliases, exit 9009). (5) The last-resort push in `hold_mix` (session.rs:2628) can still allocate on the audio thread when the drop queue is full and about 8 late blocks pass with no interface frame. Found by validators A and B and the final review.

**Fix:** (1) Owe a flush with the workers held, call `waker_step`, assert still owed; release, call again, assert gone. (2) With the drop queue full and `retired` at capacity, call `top_up_reserves` and assert room for 8 more. (3) Move park-and-measure into a small function the test drives with a no-op and a 200 µs park. (4) Skip item168 with a message when no Python runs, and say in AGENTS.md that the full check needs Python. (5) Reserve 32 instead of 8 in `live()` and `top_up_reserves`, and count each growth for the interface to log. **Check:** each test fails on its mutation.

### - [x] 858. #857's test holes: item168 mistakes a broken generator for no Python, and three guards pass when undone (Low)

- **Status:** Fixed
- **Fixed:** 1.0.2: (1) item168 decides that Python runs by `--version` (`python_runs`, shared with #857's test) and asserts the list naming every crate passes before the unlisted-crate check: a broken generator fails the test, not "skipped". (2) the room test fills `retired` to 10 short of capacity (`fill_retired(m, left)`), so a reserve of 8 no longer passes. (3) the growth test runs `top_up_reserves` and checks the console says "made room 1 time(s)" and the count starts again. (4) `Rest::park` counts its calls (`PARKS`, tests only); `issue858_an_idle_worker_parks_through_rest_park`: an idle one-worker pool parks through it within about 50 ms (src/tests_review.rs, src/session.rs).
- **Note:** 2026-12-24: the fixer's own check, not a validation: each fails on its mutation: a generator that lists nothing, `reserve(8)`, no console line, the count not reset, a worker loop that parks around `Rest::park`; with the fixes all pass.
- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) tests_review.rs:1209: the "Python runs" check is the generator's own check, so a generator that fails on a correct list (an empty-set parser, a crash) is reported as "skipped: no Python runs here" and the test passes. (2) tests_review.rs:12117: `fill_retired` fills to capacity, so Vec's doubling gives 32 free slots anyway and `reserve(8)` in `top_up_reserves` (session.rs:2697) passes. (3) session.rs:2698-2701: removing the console line, or the count's reset, is caught by no test. (4) session.rs:3640: a worker loop that parks with `park_timeout` and calls `rest.slept(now)` itself, bypassing `Rest::park`, passes every rest test. Found by validator C.

**Fix:** (1) Decide "Python runs" with `py --version`/`python --version` (as the #857 test does); then `assert!(check(py, "listed.lock").status.success(), stderr)` before the `more.lock` check. (2) Fill `retired` to capacity minus 10 before `top_up_reserves`, then assert room >= 32. (3) In `issue857_a_growth_of_retired_is_counted` call `top_up_reserves`, then assert the console lines after `console::added()` contain "made room 1 time(s)" and `retired_grew() == 0`. (4) A `#[cfg(test)] PARKS` counter in `Rest::park` and a test with a one-worker `LivePool` that waits about 50 ms and asserts it grew. **Check:** each fails on its mutation.

## Build and release (0)

## CI (0)

## Code quality (0)

## Checks on real hardware and software (7: 7 Low)

### - [ ] 327. A plug-in window reconnecting during playback, with real VST3s (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here: tests never load real plug-ins; `plug_reattach` is covered with stand-in windows (tests_review: the plug-in window tests). Left: your own VST3s, a window reconnecting while playing.
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Each plug-in window reconnects to the copy that plays (`plugdock::plug_reattach`). It can't be tried here (tests never load real plug-ins), so it needs a check with your own VST3s during playback.

### - [ ] 328. A hosted plug-in heard through the real sound device (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here: the mix and the effect chain are tested to the sample (render hashes, the stress run); left: a hosted plug-in heard through the real sound card.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: a hosted plug-in (Replika) heard through the real sound device.

### - [ ] 329. Docked VST3 / CLAP editors drawing and taking the mouse (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here: docking is tested with stand-in windows; left: real VST3/CLAP editors drawing and taking the mouse in the Plug-ins panel.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.

### - [ ] 330. A multichannel interface (8 or more channels) on Windows (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here: picking the widest format and the extra devices' formats is tested (`widest`, `at_rate`, `usable_at`); left: an interface with 8 or more channels on Windows.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code. Windows' shared mode offers only the device's mix format (checked: every device here lists 2 channels), so such an interface shows its channels only if Windows' speaker setup gives the device that many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would need the ASIO SDK (Steinberg's licence) and is not built in.

### - [ ] 331. A real AI assistant connecting over MCP (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here: the handshake an assistant makes (initialize, the protocol version, the tools list, calls, the HTTP origin checks) is tested; left: a real assistant connecting.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and tests: a real AI assistant connecting over MCP.

### - [x] 332. The Linux build on a real Linux desktop (Low)

- **Status:** Fixed in part
- **Fixed:** 1.0.2: CI's Linux job starts the built app once on a virtual display (`xvfb-run`, Mesa's software OpenGL, `--screenshot --demo`) and keeps the picture, so a Linux start that fails is seen on every push. rtkit's decisions are tested on every system (src/rtkit.rs tests).
- **Note:** 2026-12-24: left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager (XWayland), the rtkit grant and its demotion, MIDI through ALSA.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and CI: the Linux build run on a Linux desktop.

### - [x] 339. A MIDI keyboard and a MIDI synth with the MIDI In / Out lights (Low)

- **Status:** Fixed in part
- **Fixed:** 1.0.2: what a test can reach: Send Test Note to MIDI Out sends a middle C and its end to the chosen output, lights MIDI Out and says so (a stand-in output, `MidiOut::with_sink`). Test: `issue339_send_test_note_plays_middle_c_on_midi_out`.
- **Note:** 2026-12-24: left for real hardware: a keyboard lighting MIDI In and counting messages, a synth playing the test note, Rescan finding a device plugged in later, a port held by another program shown as "could not be opened" (Windows), on macOS and Linux too.
- **Found:** 2026-12-08, branch `review/verify-older` (#324's MIDI support; tests never open a MIDI device)

Choose a MIDI keyboard as MIDI In and a synth (or a loopback port) as MIDI Out in Edit >
Preferences > Audio Hardware: the status bar's MIDI In light flashes while keys are played and
the message count in its tooltip grows; Edit > MIDI > Send Test Note to MIDI Out plays a middle C
on the synth and flashes MIDI Out; Rescan MIDI Devices finds a device plugged in after the start;
on Windows, another program using the same port shows it as "could not be opened". On macOS
(CoreMIDI) and Linux (ALSA) too.
