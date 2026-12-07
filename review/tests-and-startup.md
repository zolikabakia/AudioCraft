# Code review findings: Tests and startup

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 163. Command-line options print nothing in a Windows console (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: with an option that prints (help, version, list, inspect, batch), the program writes to the console it was started from (`AttachConsole`); `--help` tells about `start /wait` for exit codes. Test: none (needs a console)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/main.rs:1`: release builds use `windows_subsystem = "windows"` and never call `AttachConsole`, so
`--help`, `--version`, `--list-commands`, `--inspect-session` and `--batch`'s success or error are lost,
and cmd doesn't wait for a GUI program: `audiocraft --batch in.wav --do nosuch.step` prints nothing and
returns at once. Output works only when redirected to a file or pipe.

**Fix:** with any CLI option, `AttachConsole(ATTACH_PARENT_PROCESS)` before printing (or ship a
console-subsystem `audiocraft-cli.exe`); document `start /wait` for exit codes. **Test:** Windows CI runs
the built exe with `--version` through a console host and expects "AudioCraft 0." on stdout.

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### - [x] 170. Tests that time things or wait fixed budgets fail at random (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): `wait_for` waits up to 60 s (`WAIT_DEADLINE`) and fails with a message at it instead of returning silently; Clear Missing, relink and video export waits use the same deadline by time; the two "no network" timing checks allow 5 and 10 s. Test: the full suite under the new deadlines (706 passed)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/tests_rules.rs:48` (`p1_never_touches_the_disk`) asserts `same_path` took under 50 ms, its only
evidence of "no disk"; `r3_the_open_session_check_compares_text` (`:464`) allows 2 s. Waits for workers
have fixed budgets: `wait_clear_missing` (`:254`, 5 s), `wait_relinks` (`:669` and
`src/tests_app.rs:3444`, 5 s), the video export (`src/tests_app.rs:803`, 12 s); `wait_for`
(`src/tests_app.rs:8856`) returns silently when its budget runs out. A loaded runner or Defender makes
them fail with no code change.

**Fix:** replace timing checks with injected path checks that panic when called (as the p2 tests do);
give waits a generous deadline (60 s) and make `wait_for` panic at it. **Test:** the suite stays green
under `stress-ng --cpu N`, or with a 100 ms sleep injected into the worker.

### - [ ] 173. Some tests cannot fail on the systems CI runs (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): the two FFmpeg tests are `#[ignore]` off Windows with the reason (listed, never passed without running) and fail on Windows when the bundled FFmpeg is missing; the installer test writes through `write_files`, which `install()` calls, and CI's Windows job runs the installer's tests; still open: `recent_json_keeps_one_entry_per_session` asserts only on Windows (letter case on macOS is a rule P1 change, docs/PATHS-AND-RECENT.md). Test: `cargo test -- --list --ignored` on Linux shows both FFmpeg tests; installer `tests::installing_writes_the_files_into_the_folder`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/tests_app.rs:9806` (`recent_json_keeps_one_entry_per_session`) asserts only under `cfg!(windows)`,
though macOS is case-insensitive too. `bundled_ffmpeg_writes_mp3_and_aac_exports` (`src/tests.rs:456`)
and `a_video_export_from_its_window_writes_the_file_and_says_where` (`src/tests_app.rs:774`) return early
(reported as passed) off Windows or without the 138 MB FFmpeg, as in the only CI test job (Linux). The
installer's `installing_writes_the_files_into_the_folder` writes files itself and never calls
`install()`, and CI does not run the installer crate's tests.

**Fix:** `cfg!(any(windows, target_os = "macos"))` in the recent test; mark FFmpeg tests `#[ignore]` with
a reason or fail when the expected FFmpeg is missing; make the installer's file loop a function that
`install()` calls and the test tests. **Test:** `cargo test -- --list --ignored` shows the FFmpeg tests;
the recent test fails on macOS without the de-duplication.

### - [x] 178. Most High items have no test (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): every item the section names has its test now: 1 (`engine::tests::a_take_fills_chunk_after_chunk_without_allocating`, now also counting allocations: 0), 22 (`tests_auto.rs` is compiled), 26, 41, 63, 92, 106, 107 (`tests_review::item26_…`, `item41_…`, `item63_…`, `item92_…`, `item106_…`, `item107_…`), 118 (`item240_editors_follow_their_instance_and_track`), 94 (`item94_sesx_keeps_master_rack_track_eq_and_metronome`, Master mute too) and the clip groups (`item284_sesx_keeps_clip_groups`). Test: the tests listed; `a_take_fills_chunk_after_chunk_without_allocating` gained the counting-allocator check
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/tests.rs:1008`: items 1, 41, 92, 106, 107 and 118 have no test at all; item 94 is half covered
(`sesx_export_round_trips_effect_racks` checks track racks only, not the Master rack, Track EQ, Master
mute, metronome or groups); item 22 relies on `tests_auto.rs`, which is never compiled (item 158). Items
26 and 63 the other way round: `ffmpeg::tests::bundled_decoder_is_found_and_runs` passes only because of
the parent-folder and working-folder search their fix removes, so that test must change with the fix.

**Fix:** add the test each section names when the item is fixed; extend the .sesx round trip to a
session with a Master rack, Track EQ and clip groups now. **Test:** that round trip fails today, proving
it would catch item 94.
