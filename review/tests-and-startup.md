# Code review findings: Tests and startup

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 77. No test reaches the real listener (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `fix/review-items-5` (not committed yet): the serving loop is `instance::serve`, called by `listen` and by the tests, which run the real listener (wrong token: "no" and nothing sent; right token: the proof and the paths; slow, gone and fake clients). Test: `instance::tests::a_wrong_token_gets_no_from_the_real_listener` and the other `instance::tests`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:175`: the test writes its own accept loop, and `hand_over`/`listen` return early under
`cfg(test)`; the cap, timeout, "no" answer and channel send can break with the suite green, and the
fixes for items 28 and 66-75 have nothing to test against.

**Fix:** move the serving loop into a function taking a `TcpListener`, token, `Sender` and a repaint
callback; call it from `listen()` and the test. **Test:** a wrong token gets "no" and nothing sent; the
right one gets "ok" and the paths.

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

### - [ ] 170. Tests that time things or wait fixed budgets fail at random (Low)

- **Status:** Open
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

### - [x] 171. A test empties PATH while workers run, and restores it without a guard (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): tests set environment variables through `tests_app::EnvGuard`, which puts them back when the test ends, a panic included. Test: `tests_app::an_env_guard_restores_after_a_panic`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/tests_app.rs:629` (`dropping_a_video_without_decoder_is_refused_cleanly`) sets PATH to "" while the
App's worker threads are alive (`set_var` beside a concurrent `getenv` is undefined behaviour on glibc),
and puts it back in straight-line code: a panic in `open_path` leaves PATH empty (and the FFmpeg switch
set) for every later test, giving dozens of unrelated failures. The theme tests in `src/tests.rs`
(`set_theme` then `set_theme(0)`) restore after asserting the same way.

**Fix:** a guard that restores in Drop; better, give `ffmpeg::find` a search-path parameter. **Test:** a
guard unit test that panics inside the scope and checks PATH is restored.

### - [x] 172. Tests share fixed temporary folders and never clean up (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `fix/review-items-5` (not committed yet): the tests that used fixed folders use `tests::TestDir` (process id, name and a counter, removed when the test ends), and each run removes the per-run folders earlier runs left once they are a day old (`prefs::sweep_old_test_folders`, only names these tests make). Test: `tests_review::item172_test_folders_are_private_and_removed`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/tests.rs:17` (`audiocraft_test`), `:439` (`audiocraft_meta_test`), `:826`, `:842`, `:1008`, `:2231`
(the `audiocraft_sesx*` folders), `src/tests_app.rs:4895` (`audiocraft_mcp_mix`) and commands.rs's
`audiocraft_batch` are the same for every run on the machine; `src/tests_app.rs:7618` points `out_dir` at
the temp root itself. Two runs at once (target and target-alt, two worktrees) overwrite each other's
files mid-test. The per-run `audiocraft-test-config-<pid>`, `audiocraft-no-plugins-<pid>` and screenshot
folders pile up in temp.

**Fix:** one helper that makes a per-process, per-test folder (pid, test name, counter) and removes it in
Drop. **Test:** two test processes at once, filtered to these tests, 50 times: no failures.

### - [ ] 173. Some tests cannot fail on the systems CI runs (Low)

- **Status:** Open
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

### - [x] 174. A test reaches out to the network on Windows (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): Clear Missing asks the disk through `library::Disk` (`confirmed_missing_with`); the offline-share case in the R2 test uses a stand-in that never answers, so the test never reaches the network. Test: `tests_rules::r2_clear_missing_lists_only_files_gone_from_their_folders`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/tests_rules.rs:276` (`r2_clear_missing_lists_only_files_gone_from_their_folders`) calls
`confirmed_missing` on `\\offline-server-x9\share\Mix.sesx`, which resolves the name and tries SMB:
tens of seconds on a slow resolver (near AGENTS.md's 120 s limit), and on a hostile LAN NTLM
credentials go to whoever answers (item 35).

**Fix:** an injectable "read folder" function and a stand-in for the offline share, as in the p2 tests.
**Test:** with the stand-in, zero real file-system calls for UNC paths.

### - [x] 176. `--probe-plugin` skips the shutdown and picks any plug-in without a name (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `--probe-plugin` without a name (or an empty one) is a usage error, and the VST3 module exits run (`shutdown_hosting`) before `finish_without_teardown`. Test: `arg_tests::command_line_mistakes_are_refused`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/main.rs:186`: after `probe()` loads a VST3, main calls `plugins::finish_without_teardown()` without
`plugins::shutdown_hosting()` first, whose doc says it must come first; AGENTS.md: on exit the app runs
the VST3 module exits on the main thread. With no name, `unwrap_or_default()` gives "", which `contains`
matches, so the first installed plug-in is loaded and run.

**Fix:** `shutdown_hosting()` before `finish_without_teardown()`; exit 2 with a message when the name is
missing or empty. **Test:** factored-out argument handling given `["--probe-plugin"]` returns a usage
error without scanning.

### - [x] 177. Command-line mistakes are never reported (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `check_args` runs before anything else: an unknown `--` option, an option without its value and `--do`/`--out` without `--batch` print a usage error and exit with code 2 (the console is attached for it on Windows). Test: `arg_tests::command_line_mistakes_are_refused`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/main.rs:319`: any unknown option becomes a file to open (`other => files.push`), so `--scrennshot
out.png` hands both words to the running AudioCraft; `--batch`, `--out` or `--screenshot` with no value
is dropped and the window opens (a script with an empty input variable hangs until a person closes it);
`--do` and `--out` without `--batch` are ignored. Exit code 0 in every case.

**Fix:** parse in a function returning Result; refuse unknown `--` options, missing values, and
`--do`/`--out` without `--batch`, with a usage error and exit code 2. **Test:** the parser gives Err for
`["--batch"]`, `["--bogus"]` and `["--out", "x.wav"]`.

### - [ ] 178. Most High items have no test (Low)

- **Status:** Open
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

### - [x] 181. `AUDIOCRAFT_WRITE_GOLDEN` rewrites every golden file (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `AUDIOCRAFT_WRITE_GOLDEN` names the files it rewrites (`dsp`, `sesx`, or both), and each rewrite is said on stderr. Test: `tests_review::item181_golden_switch_names_its_file`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`src/tests_sesx_golden.rs:32`: with the variable set, both golden tests rewrite their reference files and
pass without comparing. Refreshing the DSP golden on a full run also rewrites `rich-sesx.json`, so a
`.sesx` reader regression becomes the new reference; a variable left in the shell makes the golden checks
meaningless.

**Fix:** one value per golden file (`AUDIOCRAFT_WRITE_GOLDEN=sesx` / `=dsp`), and say on stderr when a
file was written. **Test:** with the variable naming only dsp, the sesx test still compares.

### - [x] 281. Tests of the second fix batch that cannot fail (Low)

- **Status:** Fixed in part, see #288
- **Fixed:** 2026-12-04, commit `c11a0041`: the 221 test uses a hard link, the 191 test runs in a safe folder and checks that the user's own file passes; 244 has fake-editor tests (276, 278, 279); 258 by 268's test. Test: the tests named in 221, 191, 268, 276, 278, 279 (183 and 189 are timing and page-fault matters with no test)
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/tests_review.rs:416`: `d/./take2.wav` is already matched by the old text compare, so the item 221
part passes without `may_be_same_file`. `:445` (item 191): under `/tmp` every check fails anyway
(world-writable folder above), so the link and other-owner assertions pass without the new rules;
the "own file passes" case has no assertion. Items 244, 258, 183 and 189 have no test. Reverting
`may_be_same_file` or `trusted_by` leaves the tests green.

**Fix:** use a spelling only the disk can match (symlink, `subst`/junction); run the 191 test in a
safe folder and assert the user's own file passes; add an App-level test that Save or Copy with a
fake open editor stores its state. **Test:** each test fails with its fix reverted.

### - [x] 288. The item 191/271 test can skip itself and pass (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the test picks a folder safe from other accounts (beside the test program, home or source folder) and fails when there is none, never skipping itself. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix)
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/tests_review.rs:460`: when `safe(&d)` is false the test prints "skipped" and returns, so it
passes. On a CI runner under a group-writable folder a return of item 271 (every link refused) goes
unnoticed: the "tests that cannot fail" class of item 173.

**Fix:** make a private 0700 temporary folder whose ancestors pass, or skip in a way CI reports.
**Test:** the test fails with `trusted_by`'s link handling reverted, in CI's folder.

### - [x] 311. The item 55 test cannot fail (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the item 55 test claims 200 MB (a size the memory check allows) and requires the load to succeed with a small reservation. Test: the test itself
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/tests_review.rs:1132`: without the `can_hold` cap, `load` asks `ensure_room` for ~8.6 GB and gets
`Err` on almost any machine; the test's `Err(e) => assert!(!e.is_empty())` accepts that.

**Fix:** require `Ok` with the real frame count and a small capacity, or claim a size `ensure_room`
allows (e.g. 200 MB). **Test:** the test fails with the cap reverted.

### - [x] 312. The item 36 test never runs in CI (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the item 36 test uses a stand-in decoder that writes part of the file and fails, so it runs everywhere, CI too. Test: the test itself (it checks the stand-in ran)
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/tests_review.rs:1078`: it returns unless `ffmpeg::bundled()` finds a bundled FFmpeg, and the Linux
`tests` job never fetches one. Reverting item 36's fix leaves CI green (the class of item 173).

**Fix:** use a stand-in program that fails as FFmpeg would, or `#[ignore]` it with a reason.
**Test:** the test fails in CI with item 36's fix reverted.
