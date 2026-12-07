# Code review findings: Tests and startup

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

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
