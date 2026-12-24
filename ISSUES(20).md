# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-24: 20 open issues** (0 High, 1 Medium, 19 Low; 7 open, 10 fixed in part, 3 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 881 | Files: open, import, export | Low | Finder opens: the dedupe compares path text; the CI open-files step can never fail | Fixed | 2026-12-24 | 2026-12-24 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Fixed in part | 2026-12-08 | 2026-12-24 |
| 879 | Interface | Low | MIDI Out: after a hung send Rescan finds the port still held; two test weaknesses | Fixed | 2026-12-24 | 2026-12-24 |
| 880 | Interface | Low | MIDI Out: a second Rescan while the output is closing loses the wait; the reopen is untested and may wait for input | Fixed | 2026-12-24 | 2026-12-24 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Fixed in part | 2026-12-09 | 2026-12-24 |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Fixed in part | 2026-12-21 | 2026-12-24 |
| 868 | Tests and startup | Low | The rare failures #747, #748 and #763 are still unexplained after 1.0.2 | Fixed in part | 2026-12-24 | 2026-12-24 |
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

## MCP (0)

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

- **Status:** Fixed
- **Fixed:** 1.0.5: (1) `app::start_files` compares the `std::path::absolute` forms with `library::same_path` (rule P1, no disk read), so a relative path typed in a terminal and AppKit's absolute one open once, as typed. (2) the macOS CI open-files step no longer has `continue-on-error` or `|| true` on `open`: it fails the job with an error when the file is not received within 60 s (.github/workflows/build.yml). Test: `issue875_files_handed_over_before_the_window_count_as_given` (a relative given path with its absolute form queued).
- **Note:** 2026-12-24: the fixer's own check, not a validation: (1) the test fails with the text compare (`files.contains`) back. (2) the step's YAML parses; its run on both macOS runners is checked by CI after the push. (3) of the issue (the Finder launch order and the running-app path) still needs a real Mac.
- **Found:** 2026-12-24, validation of the fix run 1.0.4 (the review session) at `479dcba2`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) app.rs:6163 compares the exact text and argv stays as typed (main.rs:338), so a relative argv path plus AppKit's absolute one would still open twice (whether AppKit sends that for a terminal start is unverified). (2) The CI step is `continue-on-error` with `|| true`; now that both Macs show the event arriving, a later regression would go unnoticed. (3) Still unproven: that the event arrives before `App::new` on a Finder launch, and the running-app path (need a real Mac). Found by validator B.

**Fix:** (1) Compare `std::path::absolute()` forms with `library::same_path`; test a relative given path with the absolute queued one. (2) Make the step fail when `opened.txt` stays empty (drop continue-on-error). **Check:** (1) fails without the change; (2) the step passes on both macOS runners.

## Effects and plug-ins (1: 1 Low)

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

## Interface (2: 2 Low)

### - [x] 879. MIDI Out: after a hung send Rescan finds the port still held; two test weaknesses (Low)

- **Status:** Fixed
- **Fixed:** 1.0.5: the rest is #880 (the second Rescan, the reopen's test, the repaint while closing).
- **Note:** 2026-12-24: the fixer's own check, not a validation: see #880.
- **Fixed:** 1.0.4: (1) `MidiOut::close` (the drop's steps too) gives back what says when the thread lets go of the port when that takes over half a second; Rescan keeps it (`midi_out_closing`), says "MIDI Out is still closing", and each frame `poll_midi_closing` opens the output once the port is free; `open_midi` keeps its hands off the output meanwhile (src/midi.rs, src/extras.rs, src/layout.rs). (2) #345's test sends its note's end after 2 s, past the drop's half second. (3) the hanging stand-in hangs on its first send only, for a second (`hang_once`). Test: `issue879_rescan_reopens_once_a_hung_output_lets_go`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the Rescan test fails with the output dropped plainly; #345's test fails without the drop's wake-up message.
- **Found:** 2026-12-24, validation of the fix run 1.0.3 (the review session) at `653a1d1a`
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `479dcba2`: Rescan keeping the closing output (extras.rs:528), the per-frame poll (layout.rs:581) and the #345 test's 2 s delay each fail on their mutation; but removing `open_midi()` in `poll_midi_closing` still passes (the last assertion also matches "still closing"), and a second Rescan while closing brings the bug back (scratch test)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #880
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) midi.rs:243-251 / extras.rs:523: if a driver send hangs over 500 ms, Drop stops waiting while the old thread still holds the port; Rescan reopens at once, finds it held, and MIDI Out stays "could not be opened" with no retry. (2) `issue345_a_dropped_midi_output_closes_its_port_first` passes without the wake, because its 400 ms `send_later` wakes the thread inside the 500 ms window. (3) The #873 test leaves a detached thread sleeping about 99 s in the test process. Found by validator A.

**Fix:** (1) Turn the Drop body into `close(&mut self) -> bool`; in midi.rescan, when it returns false, keep the `ended` receiver and reopen on a later frame when it signals (or show "MIDI Out is still closing; Rescan again"). (2) Make that delay 2 s. (3) Let the stand-in hang only on its first call and for at most ~1 s. **Check:** (1) a test with a hanging stand-in: after Rescan the output is reopened once the old thread ends; (2) fails without the wake.

### - [x] 880. MIDI Out: a second Rescan while the output is closing loses the wait; the reopen is untested and may wait for input (Low)

- **Status:** Fixed
- **Fixed:** 1.0.5: (1) Rescan closes an output only when there is one (`if let Some(out) = midi_out.take()`), so a second Rescan while the first output is still closing keeps that wait (extras.rs, `midi.rescan`). (2) #879's test now checks that the devices were opened again (MIDI In, which the reopen closes first: tests open no device, so the output's own status reads the same either way, and the plan's status check alone would not catch a missing `open_midi()`) and that the status no longer says "still closing" but "MIDI Out: Hung". (3) `poll_midi_closing(ctx)` asks for the next frame in 100 ms while the output closes (src/extras.rs, src/layout.rs). Test: `issue880_a_second_rescan_keeps_waiting_and_the_frame_comes_back` (a stand-in that hangs until the test lets it go, so no timing; the repaint is read through a context of its own, as a test window asks for its next frame at once anyway).
- **Note:** 2026-12-24: the fixer's own check, not a validation: each fails on its mutation: the old `take().and_then(close)` (#880's test), the repaint request taken out (#880's test), `open_midi()` taken out of the poll and the status line taken out of the poll (#879's test).
- **Found:** 2026-12-24, validation of the fix run 1.0.4 (the review session) at `479dcba2`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) extras.rs:528: with `midi_out` already None, `take().and_then(close)` replaces the stored receiver with None, so the port opens while the old thread still holds it and the status stays "could not be opened". (2) tests_review.rs:12480: `contains("MIDI Out")` also matches "MIDI Out is still closing". (3) layout.rs:581: nothing asks for a repaint while closing, so an idle window reopens only on the next input. Found by validator A.

**Fix:** (1) `if let Some(out) = self.extra.midi_out.take() { self.extra.midi_out_closing = out.close(); }`; test: Rescan twice, assert `midi_out_closing.is_some()`. (2) Assert the status lacks "still closing" and contains "MIDI Out: Hung". (3) `ctx.request_repaint_after(100 ms)` while `midi_out_closing` is Some. **Check:** each fails on its mutation.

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

## CI (0)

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
