# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-21: 79 open issues** (1 High, 8 Medium, 70 Low; 30 open, 11 fixed in part, 38 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 653 | Audio engine | Low | The peak cache can pair an old waveform with a file rewritten while it was opening | Fixed | 2026-12-14 | 2026-12-21 |
| 660 | Audio engine | Low | After an edit, files up to about three minutes rebuild their overview on one thread on the window thread | Fixed | 2026-12-14 | 2026-12-21 |
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 749 | Audio engine | Medium | #593's re-ask counts calls, not time, copies the effect on the audio thread, and can freeze a moving list effect's automation | Fixed | 2026-12-20 | 2026-12-20 |
| 346 | Security and network | Low | If the window can't open, files handed over during startup are lost and the record stays | Fixed | 2026-12-08 | 2026-12-21 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 506 | Security and network | Low | A file double-clicked while AudioCraft closes can be lost | Fixed | 2026-12-09 | 2026-12-21 |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Open | 2026-12-09 |  |
| 515 | Security and network | Low | Locate... in Relink Media touches a network path from the session | Fixed | 2026-12-09 | 2026-12-21 |
| 675 | Security and network | Low | A program that answers one byte at a time can hold a new start for minutes (the rest of #354) | Fixed | 2026-12-14 | 2026-12-21 |
| 677 | Security and network | Low | The download's size cap doesn't stop a stream without a length on curl before 8.4 | Open | 2026-12-14 |  |
| 510 | Security and network | Low | A decoder probed for its version can fill memory | Fixed in part | 2026-12-09 | 2026-12-13 |
| 750 | MCP | Medium | get_changes reports a Multitrack edit that never happened when the session is touched without a new step | Fixed | 2026-12-20 | 2026-12-20 |
| 412 | Files: open, import, export | Low | Revert to Saved keeps the old sample type and markers, and decodes on the interface thread | Fixed | 2026-12-08 | 2026-12-21 |
| 649 | Files: open, import, export | Medium | M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look | Open | 2026-12-14 |  |
| 659 | Files: open, import, export | Low | The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) | Open | 2026-12-14 |  |
| 691 | Files: open, import, export | Low | A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) | Open | 2026-12-14 |  |
| 692 | Files: open, import, export | Low | A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) | Open | 2026-12-14 |  |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Open | 2026-12-14 |  |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Open | 2026-12-14 |  |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Open | 2026-12-14 |  |
| 604 | Files: open, import, export | Low | Close Unused Media keeps files that undo steps use without saying so | Fixed in part | 2026-12-09 | 2026-12-20 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 364 | Effects and plug-ins | Low | Rack effect windows copy the slot and take the engine lock every frame for every effect | Fixed | 2026-12-08 | 2026-12-21 |
| 536 | Effects and plug-ins | Low | Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change | Fixed in part | 2026-12-09 | 2026-12-20 |
| 754 | Effects and plug-ins | High | A DeHummer with a huge Harmonics value from a preset or session file can abort AudioCraft on one allocation | Fixed | 2026-12-20 | 2026-12-20 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 431 | Interface | Low | The Media Browser reads folders on the interface thread and never retries a failed one | Fixed | 2026-12-08 | 2026-12-21 |
| 446 | Interface | Low | A panel dragged from a one-panel float onto a later float lands in its default spot | Fixed | 2026-12-08 | 2026-12-21 |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Open | 2026-12-08 |  |
| 557 | Interface | Low | The pitch display and spectrogram can show another file's result | Fixed | 2026-12-09 | 2026-12-21 |
| 617 | Interface | Low | Internal and assistant copies overwrite the system clipboard with a note | Fixed | 2026-12-09 | 2026-12-21 |
| 631 | Interface | Low | Export Video with Mix freezes the window while it mixes the session | Fixed | 2026-12-09 | 2026-12-21 |
| 562 | Interface | Low | preferences.json.bad is overwritten with the lossy text | Fixed in part | 2026-12-09 | 2026-12-20 |
| 619 | Interface | Low | A damaged workspace weight no longer crashes but is never repaired (#449 in part) | Fixed in part | 2026-12-09 | 2026-12-20 |
| 755 | Interface | Medium | Stop or closing Generate Speech doesn't stop the waiting requests: queued previews still play and queued Adds still insert | Fixed | 2026-12-20 | 2026-12-20 |
| 756 | Interface | Medium | Pressing Add twice on the same text while another speech job runs inserts it twice | Fixed | 2026-12-20 | 2026-12-20 |
| 757 | Interface | Low | After four hung free-space questions the readout stays blank for every folder (#561 in part) | Fixed | 2026-12-20 | 2026-12-21 |
| 758 | Interface | Medium | Typing Source Offset or Duration in Properties cuts a clip to 10 ms while its media is importing or offline | Fixed | 2026-12-20 | 2026-12-20 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Fixed in part | 2026-12-08 | 2026-12-13 |
| 440 | Tests and startup | Low | Two relink race tests can pass without the race happening | Fixed | 2026-12-08 | 2026-12-21 |
| 464 | Tests and startup | Low | Many tests still wait a fixed number of frames instead of WAIT_DEADLINE | Fixed | 2026-12-08 | 2026-12-21 |
| 466 | Tests and startup | Low | Test folders named only by process id are still left behind on a failure | Fixed | 2026-12-08 | 2026-12-21 |
| 467 | Tests and startup | Low | EnvGuard is unsafe in the parallel runs the project itself makes | Fixed | 2026-12-08 | 2026-12-21 |
| 468 | Tests and startup | Low | item129 leaves VST3 host state changed and depends on test order | Fixed | 2026-12-08 | 2026-12-21 |
| 585 | Tests and startup | Low | The installer test claiming list lines can't reach outside the folder never checks it | Fixed | 2026-12-09 | 2026-12-21 |
| 623 | Tests and startup | Low | New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind | Fixed | 2026-12-09 | 2026-12-21 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 645 | Tests and startup | Low | The full test run is near the 120 s limit and sometimes past it | Fixed in part | 2026-12-13 | 2026-12-13 |
| 719 | Tests and startup | Low | `--bench -V` takes the flag as the output name, and #435's test can't catch a revert | Fixed in part | 2026-12-14 | 2026-12-16 |
| 737 | Tests and startup | Medium | 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it | Open | 2026-12-18 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 751 | Tests and startup | Low | #696's test never checks the run count goes back down, and reads a process-wide counter | Fixed | 2026-12-20 | 2026-12-20 |
| 752 | Tests and startup | Low | #745's cap check passes trivially if `decode_sound` takes its packet fallback | Fixed | 2026-12-20 | 2026-12-20 |
| 753 | Tests and startup | Low | #409's test never checks the same file under another spelling (disk identity) | Fixed | 2026-12-20 | 2026-12-20 |
| 759 | Tests and startup | Low | #430's test checks only the lanes, not the clip and automation places the fix also trims | Fixed | 2026-12-20 | 2026-12-21 |
| 760 | Tests and startup | Low | #730's rewritten test no longer checks that the generic window and the selection follow the dragged effect | Fixed | 2026-12-20 | 2026-12-21 |
| 761 | Tests and startup | Low | The new trim-drag test lost #733's check that envelopes don't drift during an out-and-back trim | Fixed | 2026-12-20 | 2026-12-21 |
| 762 | Tests and startup | Low | #732's replaced test no longer checks that idle frames with Preferences open save nothing | Fixed | 2026-12-20 | 2026-12-21 |
| 444 | Build and release | Low | The packaging check doesn't look at the Python build scripts | Fixed | 2026-12-08 | 2026-12-21 |
| 715 | Build and release | Low | An update leaves the folders of removed files behind (empty vendor\ffmpeg) | Fixed | 2026-12-14 | 2026-12-21 |
| 717 | Build and release | Low | check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) | Fixed | 2026-12-14 | 2026-12-21 |
| 726 | Build and release | Low | The packaging scripts still write packages into the project's dist/ folder | Open | 2026-12-14 |  |
| 583 | CI | Low | The cut fix list points to an artifact that holds the same cut list | Open | 2026-12-09 |  |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Open | 2026-12-09 |  |
| 479 | Code quality | Low | Every clip header with a long name lays its name out several times each frame | Fixed | 2026-12-08 | 2026-12-21 |
| 566 | Code quality | Low | `--bench` output names lose a dotted part, and the docs promise a mixdown row | Fixed in part | 2026-12-09 | 2026-12-20 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (4: 1 Medium, 3 Low)

### - [x] 653. The peak cache can pair an old waveform with a file rewritten while it was opening (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.43: the import and relink workers take the file's stamp (size, last change) before decoding, and `peakcache::peaks_for_since` saves the overview only if the stamp is unchanged after the decode and build. Test: `peakcache::issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` (a same-length rewrite between the stamp and the save: nothing saved; an untouched file: saved)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the stamp check removed → the test fails at "nothing is saved for the rewritten file"
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/peakcache.rs:114`: `store` and `load` read the file's identity when they run, after the decode and the seconds-long `build_whole`, so a same-length rewrite in between is saved under the new identity with the old peaks. Every later open shows the old waveform while the new audio plays (the base had the same race with its path/size/mtime key).

**Fix:** Take the `SourceIdentity` in the import worker before decoding, and store only if it still matches after building. **Test:** A test hook that rewrites the file between decode and store: nothing is stored.

### - [x] 660. After an edit, files up to about three minutes rebuild their overview on one thread on the window thread (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.46: `Peaks::build` decides by samples (frames x channels), not frames, and gives a wider file proportionally shorter parts (at least `PEAK_MIN_PART`), so an 8-channel 2:50 file is built in about 16 parts on the cores instead of one pass on one thread. The rebuild after an edit still starts on the window's thread (it waits for the parts): built in the background, the waveform would meanwhile be drawn from the raw samples, which is slower than the build for a long file. Test: `issue660_a_wide_files_overview_is_built_in_parts` (an 8-channel file under the old frame limit: built in parts, and every range read matches the samples)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the old frames-only limit → the test fails at "built in parts"
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:503`, `:535`-`:544`: `Peaks::build` builds anything under 2 x `PEAK_PART` (8.4 M frames, about 175 s at 48 kHz, whatever the channel count) in one craft pass, on the UI thread after every edit (`refresh_peaks`); the base split over threads from about 44 s. Example: an effect on a 2:50 8-channel file runs about 65 M samples through the per-frame builder on the UI thread.

**Fix:** Lower the single-part threshold, count frames x channels, or rebuild off the UI thread. **Test:** A bench of `Peaks::build` on 170 s x 8 channels.

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 749. #593's re-ask counts calls, not time, copies the effect on the audio thread, and can freeze a moving list effect's automation (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.29: a list effect's rebuild waits for its answer by time (`LOST_AFTER`, 500 ms), not by calls; a request made again after that carries a reserve copy made on the interface thread (`fill_spares`), so nothing is copied on the audio thread; and the answer to the request a newer one replaced is still taken (unless the newer one's came first), so a moving lane no longer freezes the effect. Tests: `issue749_a_late_rebuild_answer_is_taken_and_nothing_is_copied`, `issue593_a_lost_rebuild_answer_is_asked_again` (rewritten for time, keeping its checks: first request out, asked again after a while and not never, answers freed; now also no allocation per call)
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: a time limit of 0 → fails at "call 0: not asked again"; the re-ask without the reserve (a copy) → fails at "copies nothing here (1 allocations)"; the replaced request's answer refused → fails at "both taken"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 1); brought in by #593's fix (0.36.26)

`src/dsp.rs:5051`: `Chain::request_rebuild`'s `waits` counts calls (two lanes on one slot count twice a block; at 32-64 frame buffers 64 calls is 40-85 ms), so a build still queued behind other jobs on the single builder thread is taken as lost and asked again with `e.clone()` on the audio thread. When the first answer comes, `take_built` discards it as outdated and keeps it as the spare; the next block finds the spare and asks again at once, outdating the request in flight, so every later answer is outdated too. Case: 32-frame buffers, a Graphic EQ gain lane moving while the builder is busy: the EQ stays frozen until the lane stops.

**Fix:** Measure the wait in time (frames or an `Instant`), count a slot once a block, and let the answer to the request a re-ask replaced still be taken (an answer arriving after a re-ask must not start another request); no allocation on the audio thread. **Test:** a chain whose builder answers late (more than 64 calls, less than the time limit) and a lane moving every block: an answer is taken, and the audio thread makes no copy (`MAKES`/allocation count).

## Security and network (8: 8 Low)

### - [x] 346. If the window can't open, files handed over during startup are lost and the record stays (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.34: `main` keeps `eframe::run_native`'s result; when the window could not open it calls `instance::forget()` (the window's exit never ran) and names on the error output the files handed over meanwhile (`instance::undelivered`, which drains the early listener's waiting paths). Test: none (the window failing to open can't be reached in a test; checked by reading, as the issue says)
- **Note:** 2026-12-21: the fixer's own check, not a validation: read: `src/main.rs`, the end of `main`; `src/instance.rs`, `undelivered`
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Re-checked:** 2026-12-14, still present (`run_native`'s result is returned without `instance::forget()`) (max review of 78cddadd..de21ae5e)

`src/main.rs:439` (`instance::listen_early`, #72's fix) writes `instance.json` and takes handed-over files before `eframe::run_native` (`:500`); the record is removed only on exit from the window (`src/layout.rs:174`), which never runs when `run_native` returns an error (no GL context, the window can't be made). A second double-click in that time hands its file over and exits; the first then fails and quits: the file is never opened, and a stale record is left (the next start's ping finds nobody, so it recovers).

**Fix:** call `instance::forget()` in `main` once `run_native` returns (always, or on an error), and say which files were not opened. **Test:** hard to reach in a test; a code review of `main`'s ending.

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [x] 506. A file double-clicked while AudioCraft closes can be lost (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.35: the listener has a closing flag (`serve_with`), which `instance::forget` sets as AudioCraft closes; from then on every hand-over and ping is answered "no", so the new start opens its files itself. Test: `instance::tests::a_closing_listener_takes_no_files`
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the flag ignored → the test fails at "refused while closing"
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:203`, with `on_exit` (`src/layout.rs:204`): `forget()` runs first, then plug-in teardown takes time while the serve thread still accepts; a start that read the record just before connects, gets 'ok', and exits, and the paths go into a channel nobody reads. Example: closing with several VST3 plug-ins and double-clicking a .sesx at the same moment: the session never opens.

**Fix:** stop the listener (a 'closing' flag the serve thread checks to answer 'no') before or with `forget()`. **Test:** with the flag set, a hand-over returns false.

### - [ ] 509. A new start lets an unchecked process take the foreground (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:160`-`:163`: `AllowSetForegroundWindow(pid)` runs with the record's pid before `ask` checks the proof; after a crash Windows may have reused the pid for another program, which then gets the right to take the focus at each double-click.

**Fix:** call it only after `ask` returned true. **Test:** none (a Windows call; code review).

### - [x] 515. Locate... in Relink Media touches a network path from the session (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.34: Relink Media's Locate... starts its dialog in the expected folder only when that folder is not on another computer than the session's (`library::foreign_share` checked before `is_dir`), so no foreign share is touched. Test: none (a file dialog; checked by reading, as the issue says)
- **Note:** 2026-12-21: the fixer's own check, not a validation: read: `src/relink.rs`, the Locate block: `foreign_share` comes first, so `is_dir()` and `set_directory` never run for such a folder
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Re-checked:** 2026-12-14, still present (relink.rs:660) (max review of 78cddadd..de21ae5e)

`src/relink.rs:632`: `row.expected.parent().filter(|d| d.is_dir())` runs on a foreign `\\host\share` path from the session, which item 35 never touches; Windows connects to the host (sending credentials) just to choose the dialog's starting folder.

**Fix:** skip `is_dir()` and `set_directory` when `library::foreign_share` is true. **Test:** none (a file dialog; code review).

### - [x] 675. A program that answers one byte at a time can hold a new start for minutes (the rest of #354) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.35: a new start reads the running AudioCraft's answers against a deadline (`short_line`, as the listener's `read_line_by` does), not with a timeout per read. Test: `instance::tests::a_trickling_answer_is_given_up_in_time` (a listener answering one byte every 400 ms: `alive()` gives up in about half a second)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the HEAD code (a timeout per read) → the test fails ("given up in time: 102.11 s")
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/instance.rs:154` (`short_line`) reads up to 256 bytes with a timeout per read, not a deadline (the listener got one in REVIEW item 28). A program on the recorded port that sends a byte every 1.4 s holds `hand_over` about 6 minutes and `alive()` in `claim` about 2. #354 as written is gone since #505's challenge.

**Fix:** Read the answer against a deadline of `wait`, as `read_line_by` does. **Test:** A listener that answers with one byte every 400 ms: `alive()` returns within about a second.

### - [ ] 677. The download's size cap doesn't stop a stream without a length on curl before 8.4 (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:443`: on curl older than 8.4 (Ubuntu 22.04 has 7.81, Debian 12 7.88) `--max-filesize` acts only when the server announces a length. The loop reads the file's size every 150 ms and knows the pinned size but never stops at it; a chunked redirect target can write until the hour is up.

**Fix:** Kill curl once the file passes `b.size`, and pass `--max-filesize` as the pinned size. **Test:** A fake fetch that writes past the pinned size is stopped and nothing is installed.

### - [x] 510. A decoder probed for its version can fill memory (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.13: The version probe's reader stops at 64 KB (`ffmpeg::read_capped`, `VERSION_OUTPUT_CAP`), dropping the pipe. Test: `issue510_version_output_is_read_up_to_a_cap` (an endless in-memory reader; with the cap undone it never ends)
- **Note:** earlier check, 2026-12-16: mutation: `read_capped` without its cap → `issue510_version_output_is_read_up_to_a_cap` never ends (killed after 30 s)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `VERSION_OUTPUT_CAP` -> `usize::MAX`: the test calls `read_capped` only
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

## MCP (1: 1 Medium)

### - [x] 750. get_changes reports a Multitrack edit that never happened when the session is touched without a new step (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.30: the change snapshot watches `session_steps`, which only `session_push` bumps when it really adds a step or renames the current one, not `session_hist_seen` (which the safety net moves on any touch). Test: `issue391_an_edit_at_a_full_history_is_listed` (also: a touch and two frames list nothing; its #391 checks kept)
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the snapshot at HEAD (session_hist_seen) → fails at "a touch is no edit" ("Multitrack: Track Volume"); the bump in session_push removed → fails at "the session edit is listed"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, parts 2-3); brought in by #391's fix (0.36.27)

`src/mcp.rs:2316`: the change snapshot's sixth field is `session_hist_seen`, which `session_hist_catch_up` (`src/app.rs:3280`) sets to `s.revision` on every revision bump, even when the state is the same and no step is pushed, and `session_push`'s same-content branch updates too. `note_changes` then lists `Multitrack: <the current step's label>` though the step, count and label are unchanged. Case: a control that only touches the session; the next get_changes tells the assistant the person made a "Track Volume" edit again.

**Fix:** Snapshot a counter that only `session_push` bumps when it really adds or renames a step. **Test:** touch the session without changing its state, run a frame: get_changes lists nothing; a real step at a full history (#391) is still listed.

## Files: open, import, export (10: 1 Medium, 9 Low)

### - [x] 412. Revert to Saved keeps the old sample type and markers, and decodes on the interface thread (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.44: the rest: Revert to Saved reads the saved file on a worker ("Reverting to the saved file...") and `poll_revert` (run each frame beside the import tick) puts it in place with the disk's sample type and the saved markers; an edit made meanwhile (the audio version moved) drops the result. Test: `issue412_revert_brings_back_the_sample_type` (its checks kept; also: nothing read in the command, and an edit made during the read stays)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the command waiting for the read itself (as before) → fails at "nothing read on the window's thread"; the edited-meanwhile check removed → fails at "the edit made meanwhile stays"
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Revert to Saved takes the bits and float of the reloaded file (the steps before keep theirs) and the markers of the saved state, and keeps the partial-read flag; the decode still runs on the interface thread.. Test: `issue412_revert_brings_back_the_sample_type`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/filecmds.rs:1204`: only `data` is pushed while `saved_pos` is set; `bits`, `float` and the markers stay as they were. A 16-bit file converted to 32-bit float, then reverted, looks saved but the next Save writes float.

**Fix:** take `bits`, `float` and the markers from the reload too, and decode through the import queue. **Test:** convert, revert: the file's type is the disk's.

### - [ ] 649. M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look (Medium)

- **Status:** Open
- **Note:** 2026-12-16 00:32 UTC: needs CraftLibs: its MP4 writer (`Mp4Writer`) writes only QuickTime `udta` text atoms; writing `meta/ilst` here would mean moving the media data and rewriting chunk offsets after the writer has finished. To be raised in storytold/craft-libs (an `ilst` option for `WriterOptions.metadata`).
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1381`, `:1254`, relying on craft-media `mux/boxes.rs:370-381` (`write_udta`): only keys starting with `©` are kept, so `trkn` vanishes, and the rest go into QuickTime `moov/udta/©nam` text atoms, not the iTunes `meta/ilst` items FFmpeg wrote. The Metadata panel promises the ID3 tab is "Written into MP3 and AAC (M4A) exports" (`dock.rs:1912`). `mp3_and_aac_exports_are_written_through_craftlibs` only greps the bytes for the title.

**Fix:** Write `udta/meta(hdlr mdir)/ilst` with `data` atoms and a binary `trkn` (in craft-media or here). **Test:** Export with Title and Track 3, parse the boxes: `moov/udta/meta/ilst/©nam` and `ilst/trkn` exist.

### - [ ] 659. The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1357`: only the frame-count flag is set, so the LAME block starts at byte 48 instead of LAME's 0x9C, and the tag CRC and music CRC are 0. Decoders that read the delay at LAME's fixed offset or check the CRC keep the priming and padding (about 24 ms at the start), breaking loops. FFmpeg, mpg123 and AudioCraft's reader trim correctly; depends on the player.

**Fix:** Write LAME's full layout (frames, bytes, TOC, tag at 0x9C) with the CRC-16 over bytes 0-189. **Test:** The exported Info frame has the LAME tag at 0x9C and a CRC that checks.

### - [ ] 691. A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:546`, `:539`-`:542`: `Movie::open` copies every sample into `Track::samples`, `finish()` builds two more vectors of picture times, and `sound_packets` boxes one closure per packet, none checked against free memory, on top of craft-media's own tables (up to 2^26 samples). The boxes alone need 1-4 GB before `ensure_room` (`:478`) runs.

**Fix:** Read times and key flags from the store's tables instead of copying, iterate packets by index without boxing, call `audio::ensure_room` before large copies. **Test:** By reading, plus a count of allocations for a file of N samples.

### - [ ] 692. A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:665` (`next_frame`) sets `errors = 0` on every Ok, including an Ok with no picture, so the 64-error stop never comes. `probe` (`video.rs:291`-`:294`, no cancel) then reads the whole track, and the over-90 s thumbnail path (`:384`-`:395`) reads from every key frame to the end. Example: a WebM of 100,000 VP9 frames all with show_frame=0.

**Fix:** Also stop after N packets (say 256) without a picture, and check `cancel` inside the loop. **Test:** A stand-in decoder that never yields a frame: `next_frame` gives up after N packets.

### - [ ] 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:764` (`OpenMovie`) keeps its cached movie whenever the path is the same, so the seeker keeps the old sample table: a shorter file gives no sharp frame, a longer one wrong pictures.

**Fix:** Key the cache on (path, length, modified time), or clear it when an import of that path starts. **Test:** A seeker asked for a path whose length changed reopens it.

### - [ ] 695. Convert Preview to Rec.709 before a video's sound has arrived loses the sound (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files (pre-existing))

`src/video.rs:228`: the colour dialog opens on Info (`app.rs:2607`) and its Convert restarts the import as frames-only (`extras.rs:1078`-`:1082`); `VideoQueue::start` cancels the running job, `drain` drops its events by job id (`:262`), and the frames-only job never decodes sound (`:493`). The session gets the picture but no Video sound file.

**Fix:** Let a frames-only re-decode run beside the import, or decode the sound in the new job when it hasn't arrived yet. **Test:** Start an import, restart it frames-only before its Audio event: the sound still arrives.

### - [ ] 701. Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:605`: the export takes the first `TrackKind::Video` track, the preview the first one CraftLibs decodes (`Movie::video`); neither checks whether the track is enabled. Example: a disabled chapter-image track before the main H.264 track.

**Fix:** Copy the track the preview uses, skipping disabled tracks. **Test:** A two-video-track fixture exports the preview's track.

### - [x] 604. Close Unused Media keeps files that undo steps use without saying so (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test also deletes a clip whose file only an undo step then uses and runs Close Unused Media: the file is kept and named. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the `session_hist` source of `later` emptied → the test fails at "and is named: Closed 0 unused files"
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Close Unused Media's status names the files kept open because an undo step or the copied clip uses them (`kept_for_undo`).. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Note:** earlier check, 2026-12-16: mutation: the status without `kept_for_undo`'s names → `issue602_604_a_copied_clips_file_is_kept_and_named` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: the `self.session_hist` source of `later` -> `std::iter::empty::<u64>()`: only the copied-clip half is tested
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

## Effects and plug-ins (4: 1 High, 3 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 364. Rack effect windows copy the slot and take the engine lock every frame for every effect (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.41: a Rack Effect window looks up its playing instance (`with_live_proc`, which copies the slot and takes the engine's lock) only for effects with readings (`fx3::has_readings`: the Loudness Meters, Automatic Pitch Correction). Test: `issue364_only_meter_windows_look_up_the_playing_instance` (a test-only count of look-ups: a Convolution Reverb window makes none over five frames, a Loudness Meter window one each frame)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the gate removed → the test fails at "a reverb's window looks up nothing"
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (rack.rs:974) (max review of 78cddadd..de21ae5e)

`src/rack.rs:913` calls `with_live_proc` for every effect shown, to find a meter's readings (item 130); it clones the slot (a Convolution Reverb's impulse response with it) and takes the engine's lock each frame, though only the Loudness Meter and Automatic Pitch Correction have readings.

**Fix:** call it only for effects that have readings. **Test:** a Convolution Reverb window: no lock taken per frame.

### - [x] 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test draws the effect's settings panel (`Effect::ui`) with the range switched to 180° and a point at +300°: it reports a change and fits the point. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: `let _ = fit_phase_points(..)` → the test fails at "the panel reports the change"
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `dsp::fit_phase_points` clamps the points and reports a moved one as a change. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Note:** earlier check, 2026-12-16: mutation: `fit_phase_points` never reporting a moved point → `issue536_phase_range_switch_counts_as_a_change` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `ch |= fit_phase_points(points, *range360);` -> `let _ = fit_phase_points(..);`: the dialog's drawing isn't run
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

### - [x] 754. A DeHummer with a huge Harmonics value from a preset or session file can abort AudioCraft on one allocation (High)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.29: `Effect::make` builds at most `DEHUM_MAX_HARMONICS` (10, the panel's range) DeHummer filters whatever Harmonics a preset, the clipboard or a .sesx holds, so it never asks for gigabytes at once. Test: `dsp::dehum_tests::issue754_a_huge_harmonics_value_is_capped`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the cap removed → the test program aborts ("memory allocation of 85899345900 bytes failed")
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 5); brought in by #528's fix (0.36.17)

`src/dsp.rs:3841`: `Effect::make` turns `1..=harmonics` into one `Biquad` per harmonic with no cap (the old filter kept only harmonics below 0.45 x rate, about 180 at 60 Hz); `collect` reserves it all at once. Only `session.rs` sanitizes effects (1..10); saved presets, the effect clipboard and `.sesx` JSON (`sesx.rs:313`) read the `u32` as it is. Case: a preset with `"DeHum":{"freq":60,"harmonics":4000000000,"q":30}` loaded into a rack asks for about 80 GB and the process aborts (AGENTS.md: never crash).

**Fix:** Cap the count in `make` itself (`harmonics.clamp(1, 10)`, as the panel at dsp.rs:1955 does), and sanitize DeHum where presets, the clipboard and `.sesx` are read. **Test:** `Effect::DeHum { harmonics: u32::MAX, .. }.make(48000.0)` returns at most 10 filters without a large allocation.

## Interface (13: 3 Medium, 10 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 431. The Media Browser reads folders on the interface thread and never retries a failed one (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.39: the Media Browser lists its folder on a worker ("Loading..." meanwhile), and a folder that can't be read shows the error with a Retry button instead of being kept as an empty folder; Retry reads it again. Test: `issue431_a_folder_that_failed_is_read_again` (also `issue427_the_media_browser_lists_every_session_kind` now waits for the listing)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the HEAD panel (read in the draw) → the test fails (no error is ever shown: "waited 60s and it never happened")
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/panels.rs:653`: `read_dir` and an `is_dir()` per entry run inside the draw (an offline share freezes the window until its timeout), and a failed read caches an empty list under `media_loaded` until the folder changes.

**Fix:** list the folder on a worker and show Loading...; on an error keep it unloaded or show the error with Retry. **Test:** a folder that fails to read is read again next time.

### - [x] 446. A panel dragged from a one-panel float onto a later float lands in its default spot (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.43: `place_tab_drop` looks the target group's region up again by its anchor panel after removing the dragged panel (dropping a float's last panel drops that float and renumbers the later ones). Test: `issue446_a_panel_dropped_into_a_later_float_joins_it` (through `place_tab_drop`, which the tab drag and Move Panel To run)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the old index used → the test fails (an empty float made, Markers left out: [[[Properties]], []])
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/dock.rs:1100`-`:1128` (`place_tab_drop`): `lay.remove(d.panel)` drops the emptied float and renumbers the rest, then `groups_mut(lay, Region::Over(i))` uses the old index, makes an empty float or points at the wrong one, the anchor isn't found and `lay.show(d.panel)` runs. Markers alone in float A dragged onto float B goes to the left column. Move Panel To takes the same path.

**Fix:** look the target float up by its id (or the anchor via `find_panel`) after the remove. **Test:** drag the only panel of float 0 onto float 1: it joins float 1.

### - [ ] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Re-checked:** 2026-12-17, still present (`panel_menu` items are not commands) (high review of part 6)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

### - [x] 557. The pitch display and spectrogram can show another file's result (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.42: the rest: a test. Two files sharing one audio buffer (one address) but different ids each get their own spectrogram job (`SpecCache::wanted_key`, test-only) and pitch analysis. Test: `issue557_a_file_at_a_reused_address_gets_its_own_analysis`
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the spectrogram key without the file id and version → fails (never another key); the pitch key by address → fails at "and its pitch analysis too"
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The spectrogram's key holds the file id and audio version beside the data address (the pitch display's key was made the file and version with #621); the --screenshot check is not written.. Test: By reading
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:1430` (and part of the spectrogram key, `:1144`) keys the job by `Arc::as_ptr(&data)`; after a file is closed, another file's data can land at the same address and its old result is shown, with no new analysis until an edit.

**Fix:** key by file id and an edit counter, or by the `Arc` itself. **Test:** a new file at a reused address gets its own analysis.

### - [x] 617. Internal and assistant copies overwrite the system clipboard with a note (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.39: `copy()` (the person's Copy and Cut) leaves the system-clipboard note; `copy_quietly()` (Copy to New, Save Selection As) doesn't, and an assistant's run_command drops a note its command left. Test: `issue617_only_the_persons_copy_replaces_the_system_clipboard` (through `exec("edit.copy_to_new")`, `mcp_call("run_command", edit.copy)` and `exec("edit.copy")`)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: Copy to New calling `copy()` again (HEAD filecmds.rs) → fails at "Copy to New leaves the system clipboard alone"; the HEAD run_command → fails at "an assistant's Copy leaves the system clipboard alone"
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/app.rs:3211` and `:3220` (#539's fix) set `copied_note` inside `copy()`, which Copy to New (`src/filecmds.rs:1251`, `src/ui_wave.rs:2531`) and an assistant's `edit.copy`/`edit.cut` also call: text the person copied elsewhere is replaced by 'AudioCraft: audio copied'.

**Fix:** set the note only for Copy/Cut from the keyboard or the Edit menu. **Test:** Copy to New leaves the system clipboard unchanged.

### - [x] 631. Export Video with Mix freezes the window while it mixes the session (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.45: Export Video with Mix takes only a snapshot of the session on the window's thread (`export_sound`: the clips' audio shared, not copied; the range and loading media checked) and its worker mixes it (`ExportSound::render`) before writing the video (a Cancel during the mix stops it). Test: `a_video_export_from_its_window_writes_the_file_and_says_where` (its checks kept; also: a test-only count of mixdowns on the window's thread doesn't move while Export is clicked)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the sound mixed in `export_video_range` again → the test fails at "no mixdown on the window's thread"
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Re-checked:** 2026-12-17, still present (`export_mix_audio_range` on the UI thread) (high review of part 6)

`src/extras.rs:1140` (`export_mix_audio_range`) runs `session::mixdown` over the whole range on the interface thread from `dialog_commit`; other mixdowns use a worker with progress (`src/app.rs:5535`). A 40-minute session with plug-ins freezes for minutes before the save dialog.

**Fix:** render through the mix job worker, or on the video export worker. **Test:** none (timing); the mix runs on a worker.

### - [x] 562. preferences.json.bad is overwritten with the lossy text (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `prefs::load`'s body is `load_from(path)` (load returns defaults in tests); the test loads a non-UTF-8 file with a field this build can't read. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the old write of the lossy text in `load_from` → the test fails at "loading keeps the exact bytes"
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The preferences load keeps the file's own bytes in `.json.bad` (`prefs::keep_original`), not the text read from them.. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Note:** earlier check, 2026-12-16: mutation: `keep_original` writing the text read → `issue562_the_bad_copy_keeps_the_original_bytes` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `keep_original(&p, &text);` -> the old write of `text`: `prefs::load` returns defaults under `cfg!(test)`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

### - [x] 619. A damaged workspace weight no longer crashes but is never repaired (#449 in part) (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `Workspaces::load`'s body is `load_from(path)`; the test loads a file with huge weights. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: `w.repair_weights();` removed → the test fails (loaded: [1e30, 1e30, 0.18])
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): When workspaces load, every kept layout's group weights that are not finite or past 100,000 become 1, and such column sizes 260 (`Workspaces::repair_weights`); fixed-size (negative) weights stay.. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Note:** earlier check, 2026-12-16: mutation: `Layout::repair_weights` keeping a damaged weight → `issue619_damaged_workspace_weights_are_repaired` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete `w.repair_weights();`: `Workspaces::load` returns the default under `cfg!(test)`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

### - [x] 755. Stop or closing Generate Speech doesn't stop the waiting requests: queued previews still play and queued Adds still insert (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.30: `speech_preview_stop` (the dialog's Stop Preview, and closing it) drops the previews still waiting; waiting Adds still add. Test: `issue755_stop_drops_the_waiting_previews`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the queue not cleared → fails at "no waiting preview started after Stop"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); brought in by #629's fix (0.36.24)

`src/extras.rs:1040`: neither `speech_preview_stop` nor the dialog's close clears `speech_queue`, and `speech_poll` runs every frame from `dialogs()` whether the window is open or not. Case: Preview A, then B, C, D while A is made, then Stop: B, C and D play one after another; with Add, files are inserted after the window closed.

**Fix:** Clear the queue on Stop and when the dialog closes (at least the previews). **Test:** queue three previews, press Stop, let the job finish: nothing more plays.

### - [x] 756. Pressing Add twice on the same text while another speech job runs inserts it twice (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.30: a speech request identical to one already waiting (text, voice, rate, pitch, action) is not queued again. Test: `issue756_a_repeated_add_inserts_once`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the check skipped → fails at "A is added once"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); brought in by #629's fix (0.36.24)

`src/extras.rs:990`: the duplicate check compares a new request only with the running job, not with `speech_queue`, so each repeated press is queued; when the queue drains the second copy comes from the cached result and `speech_finish(_, 2)` runs twice (two identical files or clips). Before #629 a repeated press changed nothing.

**Fix:** Skip the push when the queue already holds the same text, voice, rate, pitch and action. **Test:** while a job runs, press Add twice for B: B is inserted once.

### - [x] 757. After four hung free-space questions the readout stays blank for every folder (#561 in part) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.33: the free-space questions still running are counted per folder (at most 4 for one folder, 16 in all), so after a dead share's questions hang another folder is still asked and shown. (While a folder's own question is out the readout is blank, as before; it shows no "unknown".) Test: `sysinfo::tests::issue757_another_folder_is_asked_after_hung_questions`
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the one shared count at HEAD → the test fails at "the other folder is asked and shown"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); the rest of #561 (0.36.23)

`src/sysinfo.rs:83`: each 10 s timeout leaves its thread counted in `asking`; after 4 (about 40 s on a dead share) `asking >= MAX_DISK_QUESTIONS` blocks every new question, and moving to another folder clears `disk_free` with no question sent, so the status bar shows no free space for the rest of the session.

**Fix:** Let a question for another folder through when the cap is reached (count hung questions per folder), and show "unknown" rather than a lasting blank. **Test:** four hung questions, then a folder change: the new folder's free space is asked and shown.

### - [x] 758. Typing Source Offset or Duration in Properties cuts a clip to 10 ms while its media is importing or offline (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.30: Properties' Offset and Duration limits use only files whose audio is there (frames, not offline): a placeholder still importing or offline gives no limit. Test: `issue635_properties_clip_fields_keep_the_group_and_the_source` (extended, its checks kept: a placeholder clip's typed Duration of 30 s stays)
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the filter removed → fails ("0.01")
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); brought in by #635's fix (0.36.20)

`src/panels.rs:910`: the new limits read the file's length from `self.files`, but a session's media opens as an empty placeholder (`load_session_media`) and missing files as Offline placeholders, so the length is 0: Offset is fitted to 0 and Duration to 0.01 s. Case: a 60 s clip at offset 12 s, media still "Importing...", Duration typed as 30 s: the clip becomes 10 ms long at the wrong place (only Undo brings it back).

**Fix:** No limit when the file is importing, offline or has no frames (`file_len` returns None). **Test:** a clip whose file is still a placeholder: typing Duration keeps the typed value.

## Tests and startup (24: 2 Medium, 22 Low)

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

### - [ ] 435. `--bench` takes the next option as its output name (Low)

- **Status:** Fixed in part, see #719
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #719.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `check_args` and `main` both take `--bench`'s file only through `optional_value` (not an option). Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file`
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/main.rs:292`: `check_args` (`:195`) treats a following word starting with `--` as another option, but `main` always takes the next word: `audiocraft --bench --demo` writes `--demo.md` and `--demo.tsv` into the current folder.

**Fix:** in `main`, take the next word only when it exists and doesn't start with "--", as `check_args` does. **Test:** the parse of `--bench --demo` gives no output name.

### - [x] 440. Two relink race tests can pass without the race happening (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.42: `an_older_import_never_overwrites_a_newer_relink` and `relink_belongs_to_its_session` wait (up to `WAIT_DEADLINE`) until every import and relink job has come back (`imports.is_empty()`) before checking, instead of a fixed 50 frames. Tests: those two (their checks kept)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the relink branch in `tick_imports` removed → the first fails ("the relinks never arrived"); the stale-path check removed → the second fails at "session A's placeholder is not filled while B is open"
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_rules.rs:828` (`an_older_import_never_overwrites_a_newer_relink`) and `:867` (`relink_belongs_to_its_session`) wait a fixed 50 frames of 5 ms and then check; on a loaded machine the stale import finishes later, so a regression where it overwrites the relink would not be caught.

**Fix:** wait until the stale import has finished before asserting. **Test:** the tests fail with the guard removed, also under load.

### - [x] 464. Many tests still wait a fixed number of frames instead of WAIT_DEADLINE (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.37: the 19 loops in `tests_app.rs` that awaited a worker for a fixed count of frames or sleeps (imports, the batch, exports, relink searches, MCP holds, file previews) wait until `WAIT_DEADLINE` instead, their checks unchanged. Test: none (test hygiene, as the issue says); every one of those tests passes
- **Note:** 2026-12-21: the fixer's own check, not a validation: read: `src/tests_app.rs`, each `let wait_end = .. + WAIT_DEADLINE` loop
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

Item 170 (fixed) left these: imports waited 200 frames with no sleep (`src/tests_app.rs:284`, `:336`, `:442`, `:473`, `:590`), relink searches 200 x 5 ms (`:3423`, `:3433`), background save 3000 x 2 ms (`:3150`), export 2000 x 2 ms (`:3188`, `:3210`), MCP holds 400 x 5 ms (`:5089`, `:5100`, `:5162`, `:5181`, `:5304`, `:9081`). On a loaded machine an import takes longer than 200 fast frames and the test fails at random.

**Fix:** use `wait_for` or a loop timed by `WAIT_DEADLINE` wherever a worker is awaited. **Test:** none (test hygiene); a slowed import still passes.

### - [x] 466. Test folders named only by process id are still left behind on a failure (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.36: every folder name the tests use in the temporary folder is in one list (`prefs::TEST_FOLDER_PREFIXES`), which the start-of-run sweep (`sweep_test_folders_in`) uses, so a folder a failed test left is removed by a later run. Test: `issue466_left_test_folders_are_swept` (stand-in folders in a folder of its own: the issue's prefixes swept; this run's, other names and files left)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the old four-prefix list → the test fails at "ac-rules-x-4000000001 was swept"
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present, with new pid-only folders: `ac-unreadable-`, `audiocraft-lossy-export-`, `audiocraft-video-window-`, `ac-conv-`, `ac-video-`, `ac-private-tests` (max review of 78cddadd..de21ae5e)

Item 172 (fixed) is only partly done: `tests_rules::temp` (`src/tests_rules.rs:11`), `tests_review::temp` (`:9`) and dozens of folders in tests.rs and tests_app.rs (e.g. `src/tests.rs:537`, `:2200`; `src/tests_app.rs:260`, `:3128`, `:5665`) are removed only by a line at the end, and `sweep_old_test_folders` (`src/prefs.rs:644`) doesn't know prefixes such as `ac-rules-`, `ac_save_bg_`, `audiocraft-item98-`, `ac-sesx-`: every failing run leaves its folder in %TEMP%.

**Fix:** use `tests::TestDir` there, or add the prefixes to the sweep. **Test:** a panicking test leaves no folder.

### - [x] 467. EnvGuard is unsafe in the parallel runs the project itself makes (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.37: `EnvGuard` holds a lock for its whole life (two guards never change variables at once), its users set only AudioCraft's own variables, and its self-test no longer empties PATH (it used a test variable with a value and one without, both checked back after a panic). Test: `an_env_guard_restores_after_a_panic` (rewritten keeping its checks: an existing value comes back, a set one goes)
- **Note:** 2026-12-21: the fixer's own check, not a validation: read: `src/tests_app.rs`, `EnvGuard` and its self-test; no EnvGuard user touches PATH any more
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (a new EnvGuard use in the issue472 test) (max review of 78cddadd..de21ae5e)

`src/tests_app.rs:626`: `EnvGuard` relies on one thread ("SAFETY: the tests run on one thread"), but rebuild_check runs `cargo test` with several (see #338); `PATH=""` from `dropping_a_video_without_decoder_is_refused_cleanly` is then seen by tests starting processes, and `set_var` beside `var_os` in other threads is undefined behaviour.

**Fix:** hold a global Mutex for the guard's lifetime and take it in tests that read PATH or start processes, or run such tests serially. **Test:** none (test hygiene).

### - [x] 468. item129 leaves VST3 host state changed and depends on test order (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.37: `item129_first_vst3_use_scans_nothing` puts the VST3 host's search folders (the tests' empty folder) and user folders back in a drop guard however it ends, and checks "not scanned yet" only when no earlier test scanned; its scan counts compare only its own work. (The stand-in it remembers stays findable: the host has no way to forget a descriptor; its bundle path doesn't exist.) Test: none (test hygiene, as the issue says); the test passes
- **Note:** 2026-12-21: the fixer's own check, not a validation: read: `src/tests_review.rs`, `item129_first_vst3_use_scans_nothing` (the `Host` guard, `scanned_before`)
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:3455` (`item129_first_vst3_use_scans_nothing`): `set_search_paths` stays pointing at a deleted TestDir, the remembered stand-in stays findable, a panic before `register_folders(&[])` leaves user folders set, and its `!is_scanned()` and `scan_count() == before + 1` depend on no earlier test having scanned.

**Fix:** save and restore search paths, user folders and remembered descriptors in a drop guard; compare scan counts only from this test's work. **Test:** none (test hygiene).

### - [x] 585. The installer test claiming list lines can't reach outside the folder never checks it (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.39: the installer test puts the install folder inside a parent of its own (named for the run and the moment) beside a real `outside.txt`, which the damaged list names as `../outside.txt`, and checks it is still there after uninstalling. Test: `installer` crate, `tests::uninstalling_removes_only_what_was_installed` (its checks kept)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: `inside()` letting `..` through → the test fails at "a file outside the folder the list names (../outside.txt) stays"
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`installer/src/main.rs:700` (`uninstalling_removes_only_what_was_installed`) lists `../outside.txt` but never creates it or checks it afterwards; it also uses a temp folder named only by process id (item 466).

**Fix:** create the sibling `outside.txt` first and assert it still exists. **Test:** an `inside()` that lets `..` through fails the test.

### - [x] 623. New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.36: the tests that take finished effect builds take only their own instance's (`dsp::take_built_for`, test-only; other answers wait for their taker instead of being dropped), the #352 test waits `WAIT_DEADLINE`, the #343 test puts the shortcuts back in a drop guard, and the #353 test's comment says what it checks (no undo step). Test: none (test hygiene, as the issue says); the seven tests changed all pass
- **Note:** 2026-12-21: the fixer's own check, not a validation: read: `src/dsp.rs` (`take_built_for`, `KEPT`), `src/tests_review.rs` (the seven `take_built_for(uid, ..)` calls, the #343 guard, the #353 comment)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:5229` (#352) waits `Duration::from_secs(10)` with 2 ms sleeps instead of `WAIT_DEADLINE`, and drains the process-wide `dsp::take_built` queue, dropping other chains' answers (unsafe in parallel runs, #467). `:4386` (#343) sets a live key and saves set 'Mine' to the test preferences with no drop guard, so a failed assertion leaves them for later tests. The #353 test's comment (`:4921`) says the relink is an undo step though it checks that none is added.

**Fix:** use `WAIT_DEADLINE` and take only this chain's answers; restore keys and preferences in a Drop guard; fix the comment. **Test:** none (test hygiene).

### - [ ] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 645. The full test run is near the 120 s limit and sometimes past it (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-13, 0.36.1: a profile of the test frames (timers around `App::ui`'s parts) found the cost in open tool windows, not in the editors: craft's window ran a window's whole contents up to three times a frame (two measuring runs), the Help list laid out all of its ~400 rows, and the converter looked for FFmpeg on disk twice a frame. Now a measuring run answers with the last real run's size (`cw::tool_window_with`), the Help list draws only the rows in view (`show_rows`), and the converter looks on disk once a second or after a change. An idle frame with Help, the Console and the converter open went from 17 to 6 ms; back to back on one machine, `every_command_on_odd_audio` went from 34-37 s to 24-29 s and `every_command_with_a_file_open` from 7-10 s to 5-6 s. The suite took 107 s afterwards: still near the limit when the machine is busy. Test: none (timings, measured)
- **Note:** 2026-12-16 00:41 UTC: the suite reached 127 s with 935 tests. The test harness's `settle()` ("close whatever the last command opened") now also closes Help, the Console, the analysis windows, the converter, Relink Media and the Track EQ, which later commands drew again: 96 s.
- **Note:** 2026-12-20, the builder: 974 tests took 85-104 s in the test program alone (three runs, other programs busy on the machine), plus about 25 s of cargo before the tests start, so `cargo test` passed 120 s once.
- **Found:** 2026-12-13, 0.36.0 (timing the suite with `--report-time`)

Five runs of the same suite on 2026-12-13 took 104 to 123 s with `--test-threads=1` (AGENTS.md: kill a run past 120 s). The "every command" tests take about 42 s of it: `every_command_on_odd_audio` 23 s (5 odd files x about 400 commands x 3 drawn frames of about 4 ms at 1600 x 1000), `every_command_with_a_file_open`, `..._in_a_multitrack_session` and `..._with_nothing_open` about 4.8 s each, `clicking_everywhere_never_panics` 5.4 s. Cutting their frames or files would weaken them.

**Fix:** find what a test frame spends 4 ms on (a profile of `Harness::frames`), and make that cheaper in the app; or run the odd files on separate harnesses at once if the app's globals allow it. **Test:** the suite's time, measured.

### - [x] 719. `--bench -V` takes the flag as the output name, and #435's test can't catch a revert (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-16, 0.36.6: `optional_value` refuses any word starting with `-`, so `--bench -V` prints the version. Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file` (now with `-V`; it fails with the old check). Still open: main's option loop is not a pure `parse_args` yet, so a revert of the loop itself (to `args.next()`) is not caught
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/main.rs:244` (`optional_value`) refuses only words starting with `--`, so `--bench -V` writes -V.md/-V.tsv instead of printing the version. `:672`: the test calls only `optional_value` and `check_args`, but the bug lived in main's loop (`:331`); reverting it to `args.next()` stays green.

**Fix:** Refuse any word starting with `-`; move main's option loop into a pure `parse_args` and test that. **Test:** `optional_value(Some("-V"))` is None; `parse_args(["--bench", "--demo"])` keeps `--demo` a flag.

### - [ ] 737. 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it (Medium)

- **Status:** Open
- **Note:** 2026-12-20, the fixer (not validated): items given a test through their real call site: #344 (0.36.13); #356, #373, #397, #409, #424, #432, #458, #501, #511, #544 (0.36.14); #516, #529, #532, #533, #536, #562, #566, #604, #619, #678, #696, #699, #730 (0.36.15). Left: #510 (needs a program that prints over 64 KB for `-version` and exits; tests may not start stand-in programs) and #680 (only differs on a non-x86_64 Linux)
- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: 25 of the 27 undos listed on 2026-12-18 left their item's test green, as did #730's drag call (#511 needed a static flag to compile); each item is back in this list as Fixed in part, see #737. #530 is proven after all (`issue665_a_played_fade_follows_the_smoothing_setting` fails). #523 could not be undone in a test (the file dialog can't run in one) and stays in FIXED.md, its call sites untested.
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: of the items the fixer gave call-site tests, 21 are proven (each fails with its call site undone) and moved to FIXED.md; #536 (the change flag), #562 (`load_from`'s `keep_original`), #566 (the bench's `with_suffix` calls), #604 (`kept_for_undo`'s undo-history source) and #619 (`repair_weights` on load) still pass the whole suite with the call site undone. They are what is left here, besides #510, and they are left out of the next fix run (claimed fixed twice).

Each fix below is in the code, but its named test still passes with the undo given (the test calls a helper, or its checks hold without the fix), so the fix is unproven where it matters:

- **#344** (`src/ui_multi.rs:4625, :4634`): delete `s.restore_clips(&self.multi_drag.trim_origin);` (and the snapshot at :4247, :4251): the drag is not exercised.
- **#356** (`src/theme.rs:2719-2720`): delete the Diagnostics menu's Scan and Repair All entries: the test opens only the Effects Rack menu.
- **#373** (`src/peakcache.rs:28`): `cache_file_with(path, crate::prefs::clip_float_on_open())` -> `cache_file_with(path, false)`.
- **#397** (`src/mcp.rs:377`): `!local_name(o, port, true)` -> `o != "null" && !local_name(o, port, true)`: the test calls `local_name` only.
- **#409** (`src/video.rs:623`): `if export_reads_its_target(video, out) {` -> `if false {`: no test reaches the refusal in `mux_audio_with`.
- **#424** (`src/tract.rs:817`): `phase = advance_phase(phase, f0 * dt);` -> `phase += f0 * dt; if phase >= 1.0 { phase -= 1.0; }`: rendering isn't run.
- **#432** (`src/keys.rs:968`): `sort_keys_with_handles(env, hs);` -> `env.sort_by(|a, b| a.0.total_cmp(&b.0));`.
- **#458** (`src/theme.rs:3336`): `title_key(theme_kind(), b, s)` -> `title_key(theme_kind(), 0.0, 1.0)` (Windows title bar).
- **#501** (`src/mcp.rs:2202`): insert `s.touch();` before `self.session_push("Assistant: Keyframe Curve")`: `set_curve` is untested.
- **#510** (`src/ffmpeg.rs:177`): `VERSION_OUTPUT_CAP` -> `usize::MAX`: the test calls `read_capped` only.
- **#511** (`src/converter.rs:533`): pass `&AtomicBool::new(false)` instead of `cancel` to `install_verified`: the real download path isn't tested.
- **#516** (`src/relink.rs:441`): `if taken.iter().any(..same_path(t, &p)) {` -> `if false {`: only `finish_relink` is tested.
- **#529** (`src/dsp.rs:6791`): `move_curve_point(points, i, from_px(q));` -> `points[i] = from_px(q);`: the drag handler is not exercised.
- **#532** (`src/rack.rs:914, :1534`): delete `picks_after_move(..)` in `rack_slot_moved` or `picks_after_remove(..)` on Remove: the tests never set `rack_picked`.
- **#533** (`src/rack.rs:984, :1300`): `free_preset_name(..)` -> `format!("{ename} {}", n + 1)` at both call sites.
- **#536** (`src/dsp.rs:3714`): `ch |= fit_phase_points(points, *range360);` -> `let _ = fit_phase_points(..);`: the dialog's drawing isn't run.
- **#544** (`src/keys.rs:964`): `env[j] = (t, fit_key_value(v.kind, val));` -> `env[j] = (t, val);`: the keyframe drag is not exercised.
- **#562** (`src/prefs.rs:714`): `keep_original(&p, &text);` -> the old write of `text`: `prefs::load` returns defaults under `cfg!(test)`.
- **#566** (`src/bench.rs:140-141`): `with_suffix(out, ..)` -> `out.with_extension(..)`: the bench run isn't exercised.
- **#604** (`src/filecmds.rs:1051-1054`): the `self.session_hist` source of `later` -> `std::iter::empty::<u64>()`: only the copied-clip half is tested.
- **#619** (`src/workspace.rs:753`): delete `w.repair_weights();`: `Workspaces::load` returns the default under `cfg!(test)`.
- **#678** (`src/converter.rs:315, ffmpeg.rs:411`): `error_tail(&mut e)` -> a plain `read_to_string`: the fake FFmpeg's error text is ASCII.
- **#680** (`src/converter.rs:408`): `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only.
- **#696** (`src/converter.rs:1288`): delete `let _running = RunCount::new();`: the test makes its own `RunCount`.
- **#699** (`src/converter.rs:1320 / :250`): `let copy_picture = false;`: the test passes `copy_picture` into `ffmpeg_args` itself.
- **#730** (`src/rack.rs:1524`): removing the drag release's call `self.rack_slot_moved(t, from, dest);` (`rack.rs:1524`): the test calls `rack_slot_moved` itself.

**Fix:** for each, a test that drives the code path the fix is in (the app method, the dialog or drag through the headless harness), or move that logic into a function the test calls. **Test:** each undo listed fails its item's test.

### - [ ] 747. `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (Low, unconfirmed)

- **Status:** Open
- **Found:** 2026-12-20, the builder's full test runs for 0.36.15 (Windows, `--test-threads=1`)

`src/tests_app.rs:4506`: in one of three full runs of the test program the test failed at "a deliberate clash is seen" (973 passed, 1 failed); the run before and after passed, and it passed alone five times out of five. egui's `check_for_id_clash` itself is deterministic, so something the process shares (fonts loaded on another thread, a test before it) may leave the warning's text out of the shapes. Not seen before 0.36.15; the tests added in that round don't touch egui's options or fonts.

**Fix:** Find what the warning text depends on (run the suite in a loop, log the shapes when it fails) and make the test wait for it or set it itself. **Test:** the test passes in 20 full runs.

### - [ ] 748. `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (Low, unconfirmed)

- **Status:** Open
- **Found:** 2026-12-20, the builder's mutation checks for 0.36.15 (Windows, the test alone)

`src/tests_review.rs` (`issue730_the_drag_moves_the_open_window`): right after an interrupted session, while another test run may have been going on the same machine, the test failed three times in about 20 runs, each time with a rack pick naming another effect: after the drag ["Hard Limiter", "Single-band Compressor"] instead of ["Amplify", "Single-band Compressor"], once after Remove Effect ["Hard Limiter"] instead of ["Amplify"]. Afterwards it passed 80 times out of 80 (30 with a log of the pick after every step, 20 with every core busy). The harness gives egui made-up times, and nothing that changes `rack_picked` reads the clock, so the cause is not known; a pick on the wrong effect is what #532 was about, so it may be a real (rare) app bug.

**Fix:** Find what can shift the pick (run it in a loop beside a full test run, log the pick and the slots each frame when it fails). **Test:** the test passes in 100 runs beside a full suite.

### - [ ] 763. `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (Low, unconfirmed)

- **Status:** Open
- **Found:** 2026-12-21, the builder's full test run for 0.36.31 (Windows, `--test-threads=1`)

`src/tests_review.rs` (`issue430_a_deleted_row_leaves_the_frames_layout`): one full run reported it FAILED (992 passed); its message was not kept. The next full run, two runs of every `tests_review` test and five runs of it alone all passed. Nothing in the 0.36.31 changes touches the Multitrack rows or the header menu, so something an earlier test leaves behind (a shared setting, the menu state) may change what it finds; like #747 and #748.

**Fix:** Run the suite in a loop keeping the output, read the failing assertion, and make the test set what it depends on itself. **Test:** the test passes in 20 full runs.

### - [x] 751. #696's test never checks the run count goes back down, and reads a process-wide counter (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.31: `RunCount` also keeps a test-only count of the runs on its own thread (`RUNS_HERE`), which other tests' runs can't touch; the test reads it during the run (above where it was) and after (back where it was). Test: `converter::tests::issue696_699_a_run_copies_a_readable_picture_and_counts_itself` (its checks kept)
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the guard forgotten (`std::mem::forget`) → fails at "no longer counted once the run is over"; the guard removed → fails at "counted while working: [0, 0]"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)

`src/converter.rs:1630`: `issue696_699_a_run_copies_a_readable_picture_and_counts_itself` checks `RUNS >= 1` during the run but not `RUNS == 0` after `convert_all` returns; a leaked count (`std::mem::forget(_running)`) passes and every later Convert is refused with "still stopping". Under a parallel `cargo test`, another test's `RunCount` (line 1602) can also make it pass without the fix.

**Fix/Test:** compare with the count read before the run and assert it is back after `convert_all` returns; fails with the guard forgotten.

### - [x] 752. #745's cap check passes trivially if `decode_sound` takes its packet fallback (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.31: the #745 test asserts that `decode_sound` read the sound through `load_limited` (`DECODED` above 0) before its cap checks. Test: `movie::tests::issue745_decode_sound_stops_at_the_claimed_length`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: `decode_sound` sent to its packet fallback → fails at "decode_sound read the sound through load_limited"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)

`src/movie.rs:987`: `DECODED` is only set inside `load_limited`; if `decode_sound` falls back to the packet decoder, `DECODED` stays 0 and `decoded < most` always holds, and `duration < 30` passes even when all 40 s were decoded and then cut.

**Fix/Test:** assert `decoded > 0` (that `load_limited` ran), or count the fallback's frames too.

### - [x] 753. #409's test never checks the same file under another spelling (disk identity) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-20, 0.36.31: the #409 test also exports onto the source under other spellings (a "." step; other letter case on Windows) and reads another output's half-written file under such a spelling, and checks the file being read (not only the source) is untouched. The `same_file` calls in `export_reads_its_target` can't be shown by a test: by rule P2 (docs/PATHS-AND-RECENT.md) `same_file` only says yes where `same_path` already does (a different normalized text, hard links included, is another file). Test: `video::tests::issue409_an_export_over_its_source_is_refused` (its checks kept)
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: a plain text compare (`video == out || video == partial`) → the test fails (the export over ".\\Take.mp4" runs); removing only the `same_file` calls changes nothing a test can see, as written above
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)

`src/video.rs:1477`: `issue409_an_export_over_its_source_is_refused` uses identical path strings only, so removing `same_file(video, out) || same_file(video, &partial)` from `export_reads_its_target` passes; docs/PATHS-AND-RECENT.md asks for disk identity on writes. Its second case also checks `video` instead of the half-written file.

**Fix/Test:** add the output as the same file under another spelling (a `.\\` prefix, other case on Windows, a hard link) and check the source in each case; fails with the `same_file` calls removed.

### - [x] 759. #430's test checks only the lanes, not the clip and automation places the fix also trims (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.32: the Multitrack keeps each frame's clip areas and open automation lanes (`multi_drag.clip_places`, `lane_places`, for tests and hit checks), and the #430 test, with the deleted track's lane open, checks in the deleting frame that neither the deleted row's clip area nor its lane is the next track's. Test: `issue430_a_deleted_row_leaves_the_frames_layout` (its checks kept)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the clip-area removal undone → fails at "the deleted row's clip area is not the next track's"; the lane removal undone → fails at "nor its automation lane"; the lane-rect removal undone → fails at its old check
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)

`src/tests_review.rs:2196`: the fix (`src/ui_multi.rs:3086-3093`) removes the deleted row from `lane_rects`, `clip_rects` and `auto_rects`; `issue430_a_deleted_row_leaves_the_frames_layout` reads only `multi_drag.geom` (the lanes). Undoing the `clip_rects` or `auto_rects` removal passes, though a drop on the deleted row then goes to the next track again.

**Fix/Test:** in the release frame, drop or click at the old row's spot and assert nothing lands on the next track; fails with either removal undone.

### - [x] 760. #730's rewritten test no longer checks that the generic window and the selection follow the dragged effect (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.32: the #730 test puts the generic window on the third effect and checks after the mouse drag that it moved with its effect and that the dragged effect is the selected slot. Test: `issue730_the_drag_moves_the_open_window` (its checks kept)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the `rack_generic = window_after_move(..)` line removed → fails at "the generic window moved up with its effect"; `rack_selected = Some(dest)` removed → fails at "the dragged effect is the selected slot"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)

`src/tests_review.rs:4877`: the mouse-driven rewrite of `issue730_the_drag_moves_the_open_window` dropped its `rack_generic` and `rack_selected` checks; deleting `self.rack_generic = window_after_move(..)` (`src/rack.rs:916`) passes every test, and a plug-in's generic window then edits another effect after a drag (#707's other window).

**Fix/Test:** put the generic window on another slot and assert it and `rack_selected` after the drag; fails with that line removed.

### - [x] 761. The new trim-drag test lost #733's check that envelopes don't drift during an out-and-back trim (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.32: the trim-drag test gives both grouped clips a volume envelope and checks after the out-and-back drag that both starts are back at 2 s and both envelopes are as they were. Test: `issue738_trim_drags_keep_edits_made_during_them` (its checks kept)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the left trim's envelope restore undone (`restore_clips(.., false)`) → fails at "their envelopes did not drift"
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)

`src/tests_review.rs:4382`: `issue738_trim_drags_keep_edits_made_during_them` replaced `issue733_a_trim_drag_keeps_other_changes` but never gives the clips an envelope before the out-and-back drag, and checks only that both starts are equal, not that they are back where they began. Undoing the envelope restore of #733 passes.

**Fix/Test:** give the clips a volume envelope first; after out-and-back assert it is unchanged and both starts are back at their first value.

### - [x] 762. #732's replaced test no longer checks that idle frames with Preferences open save nothing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.32: the #744 test also checks that idle frames with an unconfirmed Preferences edit save nothing, and ticks the snap popover's Clip ends with the mouse: the box stays, the file has it without Preferences' edit, and Cancel keeps it. Test: `issue744_a_header_drag_with_preferences_open_saves_the_confirmed_settings` (its checks kept)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: a save on every Preferences frame → fails at "idle frames save nothing"; the per-frame merge removed → fails (the width springs back)
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)

`src/tests_review.rs:4510`: replacing `issue732_changes_made_elsewhere_survive_preferences` dropped its idle-frames check and the snap-popover path (another window's change survives Cancel and is saved without Preferences' edit); a regression saving every frame while Preferences is open is caught by no test.

**Fix/Test:** keep the idle-frames assertion (`LAST_SAVED` stays None over several frames with an unconfirmed edit) and the snap-popover case beside the header-drag test.

## Build and release (4: 4 Low)

### - [x] 444. The packaging check doesn't look at the Python build scripts (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.38: its rest (#717) is done: the check reads path-part chains in the Python scripts. Test: as #717
- **Note:** 2026-12-21: the fixer's own check, not a validation: see #717
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #717.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The check scans `scripts/*.py` as well as `scripts/*.sh`. Test: `python scripts/check-build-files.py` prints OK
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`scripts/check-build-files.py:193` scans only `scripts/*.sh`; `build-windows-installer.py` and `build-linux-cross.py` read `docs/COMMANDS.md`, `packaging/linux/*.sh` and `vendor/ffmpeg`, so a folder only they need is never flagged (AGENTS.md: such folders go into build-files.txt).

**Fix:** include `scripts/*.py` in the scan. **Test:** a folder read only by a .py script and missing from build-files.txt makes the check fail.

### - [x] 715. An update leaves the folders of removed files behind (empty vendor\ffmpeg) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.38: after an update removes the files the new version no longer ships, it removes the folders they left empty (deepest first, inside the install folder only; a folder still holding anything stays). Test: `installer` crate, `tests::an_update_removes_the_folders_it_empties` (an update from a version with `vendor/ffmpeg/bin/ffmpeg.exe` leaves no vendor folder; a folder with the person's file stays)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the HEAD installer → the test fails at "the emptied vendor folder is gone"
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`installer/src/main.rs:404`: stale files are removed but not the folders they leave empty. 0.33 dropped `vendor/ffmpeg/*` from the payload, so an update from 0.32 leaves empty `vendor\ffmpeg\bin`, `vendor\ffmpeg` and `vendor`, which uninstall doesn't remove either (only parents of files in the new manifest).

**Fix:** After removing stale files, remove the folders they left empty (the loop of `remove_installed`). **Test:** An update with an old manifest listing `vendor/ffmpeg/bin/ffmpeg.exe` leaves no vendor folder.

### - [x] 717. check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.38: check-build-files.py also follows path-part chains in the scripts (`APP / "docs" / "x"`, `os.path.join(APP, "docs", "x")`), `.join("tools/...")` (and installer, packaging, docs, tests) paths in the Rust code, and tools/ and installer/ paths in the scripts; build output (`target`, paths outside the project) is skipped. (A stale untracked `installer/target` cargo cache, build output in the project folder, was removed.) Test: a scratch script reading `APP / "notlisted-717" / "f"` with that folder present makes the check exit 1 (then removed)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the HEAD check with the same scratch script → exit 0 ("OK"); the new check → exit 1 naming notlisted-717/f
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`scripts/check-build-files.py:126`: the regex sees only whole `/` paths under packaging|docs|vendor|tests, so #444's own cases (`build-linux-cross.py:124`, `:132` `os.path.join(APP, "docs", ...)`, `build-windows-installer.py:64`-`:68` `APP / "docs" / ...`) can't match; the Rust scan (`:117`) misses `root.join("tools/appimage/...")`.

**Fix:** Collect quoted-part chains after APP/ROOT and widen the prefixes. **Test:** A scratch script with `APP / "notlisted" / "f"` makes the check exit 1.

### - [ ] 726. The packaging scripts still write packages into the project's dist/ folder (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))

`scripts/build-linux-cross.py:32`, `scripts/build-windows-installer.py:27`: CLAUDE.md says only `target/` may hold build output in the project folder and other builds go to `../AudioCraft-build/`; build-files.txt calls dist/ build output. Whether a finished package counts is a reading of the rule.

**Fix:** Write packages under target/ or ../AudioCraft-build/, and update the CI upload paths. **Test:** None (a read of the scripts).

## CI (2: 2 Low)

### - [ ] 583. The cut fix list points to an artifact that holds the same cut list (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/review-report.py:141`: "full list in the run's review-report artifact", but the artifact is the same cut `review-report.md`; later lint kinds still add their `### code` headings after the cut (`:129`), leaving empty sections.

**Fix:** write the full list to a second file uploaded as the artifact, and add a heading only when an item under it fits. **Test:** none (CI).

### - [ ] 589. The test suite runs only on Linux in CI, while most users install the Windows build (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/workflows/build.yml:174`: a release is published once the Linux tests pass; Windows-only code (`cfg(windows)` paths, the installer's quoting) is never tested in CI.

**Fix:** add a windows-latest `cargo test --offline --locked -- --test-threads=1` that the release needs. **Test:** none (CI).

## Code quality (2: 2 Low)

### - [x] 479. Every clip header with a long name lays its name out several times each frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-21, 0.36.40: `fit_end` remembers each shortened clip name by (name, font size, width to half a point, interface zoom) in a small per-window cache (cleared at 512 entries), so a long name is laid out once for its width, not about log2(length) + 2 times on every repaint. Test: `issue479_a_shortened_name_is_remembered` (a test-only count of layouts: the second call lays out nothing and gives the same text; another width is worked out anew)
- **Note:** 2026-12-21: the fixer's own check, not a validation: mutation: the cache never hit → the test fails at "and nothing laid out again"
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Re-checked:** 2026-12-17, still present (`fit_end` lays out per search step) (high review of part 6)

`src/ui_multi.rs:842` (`fit_end`, 0.29.1) searches by halving and builds a String and a galley at each step, for every visible clip whose name doesn't fit, on every repaint (about log2(length)+2 layouts per clip). egui caches galleys, so the cost is hashing and allocation, but a zoomed-out session with hundreds of clips pays it each frame (REVIEW.md part 6: slow work every frame).

**Fix:** remember the shortened name per clip keyed by (name, width rounded) in `ui.data`. **Test:** none (performance).

### - [x] 566. `--bench` output names lose a dotted part, and the docs promise a mixdown row (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `bench::run` writes through `write_results`, which the test runs with a dotted name (a real run measures for minutes). Test: `issue566_bench_names_keep_their_dotted_parts`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: `out.with_extension("md")` in `write_results` → the test fails at "the version's own files"
- **Fixed:** 2026-12-13, 0.32.13: `bench::with_suffix` adds `.md`/`.tsv` to the name as given; the docs no longer promise a mixdown row. Test: `issue566_bench_names_keep_their_dotted_parts`
- **Note:** earlier check, 2026-12-16: mutation: `with_suffix` through `with_extension` again → `issue566_bench_names_keep_their_dotted_parts` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `with_suffix(out, ..)` -> `out.with_extension(..)`: the bench run isn't exercised
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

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
