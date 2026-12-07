# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-07: 28 open issues** (0 High, 4 Medium, 24 Low; 20 open, 8 fixed in part).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 2 | Audio engine | Medium | The audio callbacks wait on the same lock the interface holds | Fixed in part (#303 is fixed; the input callbacks still wait) | 2026-12-03 | 2026-12-05 |
| 72 | Security and network | Low | Opening and closing a second AudioCraft leaves the first one deaf to double-clicked files | Fixed in part | 2026-12-03 | 2026-12-06 |
| 97 | Files: open, import, export | Medium | A video's sound is imported with no memory check, holding two full copies | Fixed in part, see #317 | 2026-12-03 | 2026-12-05 |
| 231 | Files: open, import, export | Low | Open Append decodes on the UI thread and copies the growing result for each file, with no memory check for the total | Fixed in part | 2026-12-04 | 2026-12-06 |
| 317 | Files: open, import, export | Low | A video longer than two minutes still holds its sound twice while the decoded parts are joined (item 97's fix) | Open | 2026-12-07 |  |
| 38 | Effects and plug-ins | Low | Some effects allocate on every block or FFT frame on the audio thread | Fixed in part | 2026-12-03 | 2026-12-07 |
| 133 | Effects and plug-ins | Low | With editors open, every frame clones each rack and takes the engine lock | Fixed in part | 2026-12-04 | 2026-12-06 |
| 318 | Interface | Low | Coloured fixed colours don't follow the theme's accent | Open | 2026-11-22 |  |
| 319 | Interface | Low | Meters stay dark in light themes | Open | 2026-11-22 |  |
| 320 | Interface | Low | Grouped clips show no group mark, and trimming one doesn't trim the others | Open | 2026-11-22 |  |
| 336 | Interface | Low | Preferences > Video: choosing "Other:" snaps back and does nothing (came back after the 2026-11-22 fix) | Open | 2026-12-07 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 173 | Tests and startup | Low | Some tests cannot fail on the systems CI runs (return early, or check nothing) | Fixed in part | 2026-12-04 | 2026-12-07 |
| 335 | Tests and startup | Low | Relink Media's Browse and Locate open the system dialog directly: a test that reaches them would hang | Open | 2026-12-07 |  |
| 333 | Code quality | Low | The snap-target panel is an egui popup (kept on purpose) | Open | 2026-11-26 |  |
| 334 | Code quality | Low | egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) | Open | 2026-11-26 |  |
| 321 | Missing features | Medium | Running a newer installer installs again instead of updating | Open | 2026-11-26 |  |
| 322 | Missing features | Low | No more than two columns a side or one row above the editor | Open | 2026-11-26 |  |
| 323 | Missing features | Low | No named shortcut sets | Open | 2026-11-26 |  |
| 324 | Missing features | Low | MIDI in/out activity lights are not wired to a device | Open | 2026-11-26 |  |
| 325 | Missing features | Low | No vertical craft slider: the Graphic EQ's bands stay egui sliders | Open | 2026-11-26 |  |
| 326 | Missing features | Low | No screenshot hooks for the Command Palette and Help windows | Open | 2026-11-26 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |

## Audio engine (1: 1 Medium)

### - [ ] 2. The audio callbacks wait on the interface's lock (Medium)

- **Status:** Fixed in part (#303 is fixed; the input callbacks still wait)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the output callback waits for the engine's lock a quarter of its buffer at most, then fades out from the last frame instead of leaving the sound card without samples; the input callbacks still wait, and the slow work under the lock is not moved out yet. Test: none (needs a sound card)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is proven: `tests_review::item2_a_long_hold_is_given_up_on_in_time` (a long hold is given up on within the limit; fails when the callback waits for the lock) and `item303_a_short_hold_still_renders_the_block`; the wait is now three quarters of the buffer (`block_wait`, item 303). The input callbacks and the slow work under the lock stay open.
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1002` (`build_out`), `:967` (`build_extra_out`) and the input callbacks take
`shared.lock()`, the same `Mutex<Shared>` the interface locks in about 135 places. While the UI
thread holds it (the comment at `:1006` names one case: flushing effect tails after Stop), the
audio thread waits, and the sound card gets nothing. `stop_recording` (`:1401`) runs `even_out`
(padding every channel) under the lock too.

**Fix:** in the output callback use `try_lock()` and, when it fails, play the previous block's
tail faded to silence (and count an under-run for the status bar). Move slow work out of the lock:
build new state on the UI thread and swap it in with a short lock or a message (`rtrb` /
`crossbeam` channel the callback drains). For `stop_recording`, `mem::take` the take under the
lock and run `even_out` after dropping it.

## Security and network (1: 1 Low)

### - [ ] 72. The newest instance takes and then clears the hand-over record (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `listen` leaves `instance.json` to an AudioCraft recorded there that is running and answers as itself (`claim` asks it with a ping), so the newest start never takes the files from an older window or clears its record; still open: the window opens before `listen`, so a second double-click in that moment starts another AudioCraft. Test: `instance::tests::a_live_instance_keeps_its_record`
- **Note:** 2026-12-07 13:03 UTC: the fixed part is proven by its test (passes); the part still open stays.
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:116`: every AudioCraft started without files overwrites `instance.json`; when the
newest quits, `forget()` writes `{}` and the older one still open stops receiving files. The window
opens before `listen()` runs (`src/app.rs:1124`), so a second double-click meanwhile starts a second
AudioCraft.

**Fix:** in `listen()`, don't write when `instance.json` names a live pid that answers on its port;
write it earlier in startup, or hold a lock file or named mutex while starting. **Test:** with a fake
live instance recorded, `listen()` leaves the file unchanged.

## Files: open, import, export (3: 1 Medium, 2 Low)

### - [x] 97. Video audio import doubles memory unchecked (Medium)

- **Status:** Fixed in part, see #317
- **Fixed:** 2026-12-05, commit `8617e7b0`: the memory is checked before a video's sound is read, and samples are deinterleaved as they arrive (no second full copy). Test: none (needs a long video)
- **Note:** 2026-12-07 19:52 UTC: code review: one part (up to two minutes) is read straight into the channels, but longer videos are decoded in parts that are all kept while the joined channels are reserved at full length: two copies again at the join (#317).
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:732`: `stream_audio_part` reads all of FFmpeg's f32 output into `bytes`, then builds the
channel `Vec`s beside it (2x at the peak), without `ensure_room`. A 3-hour 7.1 film on a 16 GB machine
aborts instead of reporting it.

**Fix:** deinterleave each read straight into the channels, `ensure_room(duration * rate * channels * 4)`
first, and stop with an error past it. **Test:** an over-budget fake reader returns an error; peak
memory stays near 1x.

### - [ ] 231. Open Append freezes and can run out of memory (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-06, commit `daa8dfc6`: Open Append checks the memory for the whole result first (`append_bytes`, `ensure_room`) and builds it once (`append_all`, no growing copies); still open: the files are decoded on the interface thread. Test: `tests_review::item231_append_all_checks_and_builds_once`
- **Note:** 2026-12-07 13:03 UTC: the fixed part (memory check, one build) is proven by its test (passes); decoding on the interface thread stays open.
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/filecmds.rs:932`: every file is decoded on the interface thread, all are kept in memory, then
joined with a fold where each `append` clones the growing result: peak memory is the files plus two
copies of the result, with no `ensure_room` for the total. Ten one-hour stereo 96 kHz WAVs (about 27 GB
as f32) on a 32 GB machine each pass their own check, then the joining aborts.

**Fix:** decode on the import worker, `ensure_room` for the summed length, build the result once with
`reserve_exact` and `extend_from_slice`. **Test:** an append whose total exceeds the memory budget
returns an error.

### - [ ] 317. Long videos still hold their sound twice while the parts are joined (Low)

- **Status:** Open
- **Found:** 2026-12-07, commit `1f49d571` (code review while verifying item 97)

`src/video.rs:741-771`: a video longer than 120 s is decoded in up to six parts at once; every
part's channels are kept in `pieces` until all have finished, then `ch` is reserved at the whole
length (`Vec::with_capacity`) and each part is copied in. At the first copy the parts and the
joined channels are both in memory: about twice the sound, while `stream_audio` checked room for
1.1 times it (`ensure_room`). A two-hour 48 kHz 6-channel film (about 8 GB as f32) needs about
16 GB at the join.

**Fix:** have each part write into its own range of the final channels (allocate `ch` once, split
it with `split_at_mut` per part, and have `stream_audio_part` fill a slice), or join part by part,
dropping each as it is copied, without reserving the whole length first. **Test:** the join of
parts never holds more than one copy (count the bytes allocated while joining stand-in parts).

## Effects and plug-ins (2: 2 Low)

### - [ ] 38. Some effects allocate on the audio thread every block (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-07, commit `6557d8fc`: no built-in effect allocates once playing (two channels): `ensure` builds its default only when entries are missing (it built a `vec!` every block for the EQ banks, Phaser, reverbs and the suites), and the Convolver, Click Remover, the DeNoise family, Automatic Pitch Correction (`DiffScratch`), Automatic Phase Correction (`LagScratch`, plans kept) and the Graphic Phase Shifter keep their working buffers; still open: craft-libs effects on more than two channels build a list of channel slices per block. Test: `tests_review::item38_effects_allocate_nothing_while_playing` (every built-in effect, 2 s of warm-up, then 2 s under a counting allocator)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is proven: `item38_effects_allocate_nothing_while_playing` fails when `ensure` builds its default every block again (11 effects allocate). Effects on more than two channels stay open.
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/fx2.rs:1709-1715` (`ClickRemover::process`): per channel and block, `self.hist[ci].clone()`
plus `extend_from_slice`, then `tmp[keep..].to_vec()`. `src/fx3.rs:600` (the FFT filter): a new
`Vec<Complex>` for every FFT frame. `src/craftfx.rs:209-215`: a `Vec` of channel slices per block
for more than two channels. Same family as items 1, 19 and 24: keep the buffers in the processor
and reuse them.

The part 5 review (2026-12-04) found more, and the earlier note that the other allocations happen only
once is wrong: Convolver (Convolution Reverb, and the FFT Filter through `Fir`) clones the whole
transform (`let spec = work.clone()`, `src/fx2.rs:1300`) and allocates two `bins` Vecs per channel in
`accumulate` (`:1267`) every block; Spectral (DeNoise, Adaptive NR, Hiss, DeReverb) allocates `y0`/`y1`
(`:1534-1535`) and `c.acc.drain().collect()` (`:1561`) every 512-sample hop; AutoPitch's `detect` →
`difference_fn` allocates `d`, `z`, `cross_spectrum` and `total` every hop (`src/fx3.rs:184-207`);
PhaseCorrection's `best_lag` builds two FFT plans and buffers every 4096 samples (`:673-683`); the
paired PhaseCurve path does the same as `:603` (`:521`). **Test:** run each processor for 10 s of
blocks under a counting `#[global_allocator]` and assert no allocations after the first block.

### - [ ] 133. Open editors clone racks and lock the engine every frame (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the open editors read racks borrowed (`App::rack_slots`, `rack_label`): no rack or plug-in state is copied per frame, only the one slot a live lookup needs; still open: each editor still takes the engine's lock every 50 ms to find its playing instance. Test: `tests_review::item133_254_rack_slots_are_borrowed`
- **Note:** 2026-12-07 13:03 UTC: the fixed part (no rack copies per frame) is proven by its test (passes); the lock taken every 50 ms stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5), and worse: item 118's fix adds more rack clones per editor per frame (#254)

`src/plugdock.rs:478`: `plug_reattach` → `live_addr` → `live_place` → `rack_get` clones every slot
(plug-in state blobs included), `with_live_proc` takes the engine lock, and `slot_is_hosted` clones the
rack again, at least every 50 ms per open editor. Three editors with 500 KB of state each copy about
3 MB per frame and add three engine-lock takes competing with the output callback (item 2).

**Fix:** borrow the slots instead of cloning; check for a replaced instance only when the chain was
rebuilt (a generation counter in the engine). **Test:** count `rack_get` clones in one `plug_service`
with two open editors and nothing changed: none.

## Interface (4: 4 Low)

### - [ ] 318. Coloured fixed colours don't follow the theme's accent (Low)

- **Status:** Open
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Blues, reds and greens for selections, record and solo use AudioCraft's own colours in every theme. They read well everywhere, but don't take a theme's accent.

**Fix:** take them from the theme (accent, danger, success). **Test:** a theme with another accent gives the selection its colour.

### - [ ] 319. Meters stay dark in light themes (Low)

- **Status:** Open
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

A deliberate choice (meter colours need a dark well); could get a light variant.

**Fix:** a light meter well for light themes, if wanted.

### - [ ] 320. Grouped clips show no group mark, and trimming one doesn't trim the others (Low)

- **Status:** Open
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Clips select, move and delete together, but a group has no mark on screen and a trim applies to one clip only.

**Fix:** draw a group mark; trim every clip of the group by the same amount. **Test:** trimming one grouped clip trims the others, with undo.

### - [ ] 336. Preferences > Video: choosing "Other:" snaps back and does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-07, commit `54a3b8fa` (re-checking the fixes of the 2026-11-22 review)
- **Note:** the 2026-11-22 review fixed this ("It now puts the cursor in the path box"); the fix is no longer in the code, probably lost when Preferences moved onto craft-ui (2026-11-26). It was taken out of FIXED.md.

`src/prefs_ui.rs:1190-1225`: the radio group's choice is worked out from the path each frame
(`auto` when the path is empty, `other` only when the path is not one of the found decoders).
Choosing **Other:** does nothing to the path (`"other" => {}`) and nothing puts the cursor in the
path box, so with an empty path (or a found decoder's path) the next frame shows the old choice
again: the click is lost, with no feedback.

**Fix:** keep the choice made (a `video_other` flag in the page's state, set by the radio and
cleared by Automatic or a found decoder), and focus the path box when Other is chosen.
**Test:** choosing Other with an empty path keeps Other selected and the path box focused.

## Tests and startup (3: 1 Medium, 2 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read: `scripts/build-macos.sh`, which CI's macOS job runs, writes no `CFBundleDocumentTypes`. The open-files event handler stays open.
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
- **Fixed:** 2026-12-07, commit `6557d8fc`: the two FFmpeg tests are `#[ignore]` off Windows with the reason (listed, never passed without running) and fail on Windows when the bundled FFmpeg is missing; the installer test writes through `write_files`, which `install()` calls, and CI's Windows job runs the installer's tests; still open: `recent_json_keeps_one_entry_per_session` asserts only on Windows (letter case on macOS is a rule P1 change, docs/PATHS-AND-RECENT.md). Test: `cargo test -- --list --ignored` on Linux shows both FFmpeg tests; installer `tests::installing_writes_the_files_into_the_folder`
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read and seen in CI: the FFmpeg tests carry `ignore` off Windows and `expect` the bundled FFmpeg on Windows; the installer test writes through `write_files`, which `install()` calls; the Windows job's "Test the installer" step passed on `1f49d571`. `recent_json_keeps_one_entry_per_session` stays open.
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

### - [ ] 335. Relink Media's Browse and Locate open the system dialog directly (Low)

- **Status:** Open
- **Found:** 2026-12-07, commit `54a3b8fa` (re-checking the fixes of the 2026-11-22 review)

`src/relink.rs:610` (Browse) and `:633` (Locate) call `rfd`'s `pick_folder` and `pick_file`
themselves instead of `sysui::Ask` (`ask_folder`, `ask_file`), which answers "cancel" in tests.
Every other file picker goes through it (the 2026-11-22 review moved the three it found); these
two came with the craft-ui move (2026-11-26). Today no test clicks them; one that did would
open a real dialog and hang the run.

**Fix:** use `ask_folder` and `ask_file`. **Test:** a test clicks Browse and Locate in Relink
Media and the window stays as it was; a check that no code outside `sysui.rs` calls `pick_*` or
`save_file`.

## Code quality (2: 2 Low)

### - [ ] 333. The snap-target panel is an egui popup (kept on purpose) (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Kept on purpose, could go later: the tool buttons beside it must answer while it is open, and a craft menu takes the click that closes it.

### - [ ] 334. egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Kept on purpose, could go later: their chrome is AudioCraft's craft header and frame (`cw::window_header`, `cw::window_frame`); the window itself is still egui's.

## Missing features (6: 1 Medium, 5 Low)

### - [ ] 321. Running a newer installer installs again instead of updating (Medium)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Asked for by the person, 2026-12-04. Running a newer installer should be an update:

- **Update prompt:** find the installed copy (the `InstallLocation` and `DisplayVersion` the
  installer already writes under `HKCU\...\Uninstall\AudioCraft`) and ask "Update AudioCraft
  0.x to 0.y?"; say so when the installed copy is the same or newer (reinstall / downgrade).
- **Remember the install folder:** an update goes where the last install went. Today the
  installer always defaults to `%LOCALAPPDATA%\Programs\AudioCraft` unless `--dir` is given, so a
  copy installed elsewhere gets a second copy instead of being updated.
- **Choose the folder** on a first install (today only through `--dir`), and keep the choice,
  the desktop-shortcut choice and the user's settings across updates.
- **AudioCraft running:** ask to close it first (its exe cannot be replaced while it runs).
- **Old files:** remove files the new version no longer ships; replace files atomically so a
  failed update leaves the old version working.
- Possibly later: AudioCraft itself checking for a newer version (only when the person turns it
  on; nothing is fetched unless asked).

### - [ ] 322. No more than two columns a side or one row above the editor (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

The workspace layout has fixed places (`workspace::Layout`: two columns left, two right, one row above, two below); a third column needs the layout to hold lists of columns.

### - [ ] 323. No named shortcut sets (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Shortcuts are editable one by one (Edit > Keyboard Shortcuts: Change, a key press, Reset, Reset All; saved in the preferences), but there are no named sets to switch between or import from other editors (craft-keymap's `profiles` and `import` could give both).

### - [ ] 324. MIDI in/out activity lights are not wired to a device (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

The MIDI in / out activity indicators next to the overload light are drawn but not wired to any MIDI device (noted by the person earlier; left alone as asked).

### - [ ] 325. No vertical craft slider: the Graphic EQ's bands stay egui sliders (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

craft-ui has no vertical slider, so the Graphic EQ's band sliders stay egui sliders (`theme::RSlider`); they take no input in a craft container's measuring run.

### - [ ] 326. No screenshot hooks for the Command Palette and Help windows (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

`--shot-dialog` has no name for them, so they are checked by tests only.

## Checks on real hardware and software (6: 6 Low)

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
