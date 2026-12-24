# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-24: 21 open issues** (0 High, 1 Medium, 20 Low; 16 open, 2 fixed in part, 3 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 855 | Audio engine | Low | Linux: a refused demotion after a grant still returns the thread as real-time, and a SIGXCPU just before asking skips the 30 s pause | Fixed | 2026-12-23 | 2026-12-24 |
| 856 | Audio engine | Low | The waker's owed flush skips the mix sync, so a minimized window can play a seek through the chains from before a session change | Fixed | 2026-12-23 | 2026-12-24 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 857 | Tests and startup | Low | Untested guards from 0.38.7, and item168 needs Python | Fixed | 2026-12-23 | 2026-12-24 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (3: 3 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 855. Linux: a refused demotion after a grant still returns the thread as real-time, and a SIGXCPU just before asking skips the 30 s pause (Low)

- **Status:** Fixed
- **Fixed:** 1.0.1: one request for real-time priority is `rtkit::request` over a `Steps` trait (rtkit and the scheduler on Linux, `Desktop`; a stand-in in the tests), built in the tests on every system. (2) `DEMOTED_AT` is read before `may_ask` and the limit, so a SIGXCPU from then on voids the grant. (1) When a grant doesn't stand and putting the thread back is refused, `DEMOTION_REFUSED` is set and the limit is set again (`limit_rttime`). Different from the plan: `make_realtime` still returns the grant in that case (`Outcome::StillRealtime`): the thread is real-time whatever is returned, and returning None would drop it from the handler's list and stop its rests, making the SIGKILL more likely (src/rtkit.rs). Tests: `issue855_a_refused_put_back_stops_the_asking_and_sets_the_limit_again` (a plain grant stands, a refusal starts the pause, a voided grant is put back, a refused put-back sets the flag and the limit again) and `issue855_a_sigxcpu_before_asking_voids_the_grant` (a SIGXCPU during the checks).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the flag and the second limit taken out, the first test fails; with `DEMOTED_AT` read after the checks, the second fails; with the fix both pass. Linux: `cargo clippy --all-targets --target x86_64-unknown-linux-gnu` clean (it builds the `Desktop` steps). rtkit on a real desktop still needs #332.
- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) src/rtkit.rs:139-144: when `grant_stands` fails and `demote(0)` is then refused, `make_realtime` returns `Some(granted)` without setting `DEMOTION_REFUSED`; the soft limit stays where SIGXCPU raised it (1.1 s against 200 ms), so that worker gets SIGKILL at the hard limit and other workers keep asking. Only a fallback since #850's policy fix. (2) rtkit.rs:121-133: `DEMOTED_AT` is read after `may_ask` and `limit_rttime`; a SIGXCPU in between lets a grant stand inside the 30 s pause (not fatal: the limit is restored). Found by the final review and validator A.

**Fix:** (1) In that branch store `DEMOTION_REFUSED = true`, call `limit_rttime(rtkit.max_rttime)` again and return None. (2) Read `DEMOTED_AT` before `may_ask`, or check `recent()` again after the grant. Make the branch a pure function under `cfg(test)` and test both cases.

### - [x] 856. The waker's owed flush skips the mix sync, so a minimized window can play a seek through the chains from before a session change (Low)

- **Status:** Fixed
- **Fixed:** 1.0.1: `waker_step` makes the owed flush only when no sync of the chains is owed too (`!mix_sync_owed`); the interface's frame makes both, the sync first (src/engine.rs). Test: `issue856_the_waker_leaves_a_flush_with_an_owed_sync_to_the_frame` (a sync owed during a stall, then a seek; the workers finish; the waker's step leaves the flush owed and playback silent at the new place; `catch_up_owed` then makes both).
- **Note:** 2026-12-24: the fixer's own check, not a validation: without the check the test fails (the waker flushed: not owed any more); with it it passes.
- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/engine.rs `waker_step` / `catch_up_flush` (0.38.7, #852): the waker makes only the owed flush, while `catch_up_owed` syncs the chains first. Scenario: during a stall the session changes (`mix_sync_owed`), a seek sets `flush_owed`, the window is minimized or the seek came through MCP: the waker's flush opens the #847 gate and playback goes on through the old chains until the window draws. Before 0.38.7 that state stayed silent. Wrong sound, not memory safety. Found by the final review.

**Fix:** In `waker_step`, skip the flush while `mix_sync_owed` is set (the interface frame does both). Test: owe both, call `waker_step`, assert still silent and the flush still owed; it must fail without the check.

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
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

## Effects and plug-ins (1: 1 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

## Interface (1: 1 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

## Tests and startup (7: 1 Medium, 6 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #624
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

### - [ ] 338. A save test failed once in a parallel run (Low)

- **Status:** Open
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

### - [ ] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [ ] 747. `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (Low, unconfirmed)

- **Status:** Open
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's full test runs for 0.36.15 (Windows, `--test-threads=1`)

`src/tests_app.rs:4506`: in one of three full runs of the test program the test failed at "a deliberate clash is seen" (973 passed, 1 failed); the run before and after passed, and it passed alone five times out of five. egui's `check_for_id_clash` itself is deterministic, so something the process shares (fonts loaded on another thread, a test before it) may leave the warning's text out of the shapes. Not seen before 0.36.15; the tests added in that round don't touch egui's options or fonts.

**Fix:** Find what the warning text depends on (run the suite in a loop, log the shapes when it fails) and make the test wait for it or set it itself. **Test:** the test passes in 20 full runs.

### - [ ] 748. `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (Low, unconfirmed)

- **Status:** Open
- **Note:** 2026-12-22: tried to reproduce: 100 runs beside full test runs (all passed; the issue's own test bar), five full runs (passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's mutation checks for 0.36.15 (Windows, the test alone)

`src/tests_review.rs` (`issue730_the_drag_moves_the_open_window`): right after an interrupted session, while another test run may have been going on the same machine, the test failed three times in about 20 runs, each time with a rack pick naming another effect: after the drag ["Hard Limiter", "Single-band Compressor"] instead of ["Amplify", "Single-band Compressor"], once after Remove Effect ["Hard Limiter"] instead of ["Amplify"]. Afterwards it passed 80 times out of 80 (30 with a log of the pick after every step, 20 with every core busy). The harness gives egui made-up times, and nothing that changes `rack_picked` reads the clock, so the cause is not known; a pick on the wrong effect is what #532 was about, so it may be a real (rare) app bug.

**Fix:** Find what can shift the pick (run it in a loop beside a full test run, log the pick and the slots each frame when it fails). **Test:** the test passes in 100 runs beside a full suite.

### - [ ] 763. `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (Low, unconfirmed)

- **Status:** Open
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-21, the builder's full test run for 0.36.31 (Windows, `--test-threads=1`)

`src/tests_review.rs` (`issue430_a_deleted_row_leaves_the_frames_layout`): one full run reported it FAILED (992 passed); its message was not kept. The next full run, two runs of every `tests_review` test and five runs of it alone all passed. Nothing in the 0.36.31 changes touches the Multitrack rows or the header menu, so something an earlier test leaves behind (a shared setting, the menu state) may change what it finds; like #747 and #748.

**Fix:** Run the suite in a loop keeping the output, read the failing assertion, and make the test set what it depends on itself. **Test:** the test passes in 20 full runs.

### - [x] 857. Untested guards from 0.38.7, and item168 needs Python (Low)

- **Status:** Fixed
- **Fixed:** 1.0.1: (1) `issue857_the_wakers_flush_waits_for_the_workers`: a flush owed with the workers busy stays owed through the waker's step, and is made once they finish. (2) `issue857_the_interface_keeps_room_for_mixes_the_dropper_cant_take`: with the drop queue full and `retired` full, `top_up_reserves` makes room for 32 again; the live cache starts with room for 32. (3) the park and its timing are `Rest::park`, which the worker loop calls with its `park_timeout` and the test with a no-op and a 200 µs sleep (`Rest::parked` folded into it). (4) item168 is skipped with a message when no Python runs (`python_or_skip`), never failed; AGENTS.md says the full check needs Python. (5) `retired` keeps room for 32 (`RETIRED_ROOM`, in `live()` and each playing frame), and each growth on the audio thread is counted and said in the console by the interface (src/engine.rs, src/session.rs, src/tests_review.rs, AGENTS.md). Tests: the three above, `issue850_only_a_park_that_slept_counts_as_a_rest` (now through `Rest::park`), `issue857_a_growth_of_retired_is_counted`, `issue857_the_licence_check_is_skipped_without_python`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: each fails on its mutation: the `free` guard taken out of `catch_up_flush`, no `reserve` in `top_up_reserves`, `live()` reserving 8, every park counted as a rest, the growth not counted, `python_or_skip` expecting a Python; with the fix all pass.
- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) engine.rs:353: removing the `&& self.cache.free()` guard in `catch_up_flush` passes all 74 `issue8*` tests, yet would bring back #847 through the waker. (2) session.rs:2666: removing `retired.reserve(8)` in `top_up_reserves` is caught by no test. (3) session.rs:3607: a worker-loop call site that counts every park as a rest passes (the test calls `Rest::parked` directly). (4) item168 now runs the real generator and `expect`s a Python: `cargo test` fails on a machine without Python (or with only the Windows Store aliases, exit 9009). (5) The last-resort push in `hold_mix` (session.rs:2628) can still allocate on the audio thread when the drop queue is full and about 8 late blocks pass with no interface frame. Found by validators A and B and the final review.

**Fix:** (1) Owe a flush with the workers held, call `waker_step`, assert still owed; release, call again, assert gone. (2) With the drop queue full and `retired` at capacity, call `top_up_reserves` and assert room for 8 more. (3) Move park-and-measure into a small function the test drives with a no-op and a 200 µs park. (4) Skip item168 with a message when no Python runs, and say in AGENTS.md that the full check needs Python. (5) Reserve 32 instead of 8 in `live()` and `top_up_reserves`, and count each growth for the interface to log. **Check:** each test fails on its mutation.

## Build and release (0)

## CI (0)

## Code quality (0)

## Checks on real hardware and software (7: 7 Low)

### - [ ] 327. A plug-in window reconnecting during playback, with real VST3s (Low)

- **Status:** Open
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Each plug-in window reconnects to the copy that plays (`plugdock::plug_reattach`). It can't be tried here (tests never load real plug-ins), so it needs a check with your own VST3s during playback.

### - [ ] 328. A hosted plug-in heard through the real sound device (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: a hosted plug-in (Replika) heard through the real sound device.

### - [ ] 329. Docked VST3 / CLAP editors drawing and taking the mouse (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.

### - [ ] 330. A multichannel interface (8 or more channels) on Windows (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code. Windows' shared mode offers only the device's mix format (checked: every device here lists 2 channels), so such an interface shows its channels only if Windows' speaker setup gives the device that many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would need the ASIO SDK (Steinberg's licence) and is not built in.

### - [ ] 331. A real AI assistant connecting over MCP (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and tests: a real AI assistant connecting over MCP.

### - [ ] 332. The Linux build on a real Linux desktop (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and CI: the Linux build run on a Linux desktop.

### - [ ] 339. A MIDI keyboard and a MIDI synth with the MIDI In / Out lights (Low)

- **Status:** Open
- **Found:** 2026-12-08, branch `review/verify-older` (#324's MIDI support; tests never open a MIDI device)

Choose a MIDI keyboard as MIDI In and a synth (or a loopback port) as MIDI Out in Edit >
Preferences > Audio Hardware: the status bar's MIDI In light flashes while keys are played and
the message count in its tooltip grows; Edit > MIDI > Send Test Note to MIDI Out plays a middle C
on the synth and flashes MIDI Out; Rescan MIDI Devices finds a device plugged in after the start;
on Windows, another program using the same port shows it as "could not be opened". On macOS
(CoreMIDI) and Linux (ALSA) too.
