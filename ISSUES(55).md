# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-21: 55 open issues** (0 High, 6 Medium, 49 Low; 20 open, 6 fixed in part, 29 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 765 | Audio engine | Medium | From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) | Fixed in part | 2026-12-21 | 2026-12-21 |
| 766 | Audio engine | Low | #653's stamp (size, modification time) misses a same-size rewrite within one time tick | Fixed in part | 2026-12-21 | 2026-12-21 |
| 781 | Audio engine | Medium | A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again | Open | 2026-12-21 |  |
| 783 | Audio engine | Low | #766's stamp hashes only the file's first and last 64 KB, so a same-length rewrite of the middle within one time tick still saves the old overview | Open | 2026-12-21 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Fixed | 2026-12-09 | 2026-12-21 |
| 510 | Security and network | Low | A decoder probed for its version can fill memory | Fixed | 2026-12-09 | 2026-12-21 |
| 767 | Security and network | Low | A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) | Fixed | 2026-12-21 | 2026-12-21 |
| 768 | Security and network | Low | When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) | Fixed | 2026-12-21 | 2026-12-21 |
| 769 | Security and network | Low | 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) | Fixed | 2026-12-21 | 2026-12-21 |
| 773 | Security and network | Low | Relink Media's Browse and Search can still start in a folder on a server the session names (the rest of #515) | Fixed | 2026-12-21 | 2026-12-21 |
| 649 | Files: open, import, export | Medium | M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look | Fixed | 2026-12-14 | 2026-12-21 |
| 659 | Files: open, import, export | Low | The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) | Fixed | 2026-12-14 | 2026-12-21 |
| 691 | Files: open, import, export | Low | A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) | Fixed | 2026-12-14 | 2026-12-21 |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Fixed in part | 2026-12-14 | 2026-12-21 |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Fixed in part | 2026-12-14 | 2026-12-21 |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Fixed | 2026-12-14 | 2026-12-21 |
| 604 | Files: open, import, export | Low | Close Unused Media keeps files that undo steps use without saying so | Fixed | 2026-12-09 | 2026-12-21 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 771 | Files: open, import, export | Medium | Markers or the save format changed while a revert reads are thrown away without a word | Fixed | 2026-12-21 | 2026-12-21 |
| 782 | Files: open, import, export | Low | Convert Preview after Save As (or closing) the video's sound imports the sound a second time | Open | 2026-12-21 |  |
| 784 | Files: open, import, export | Low | A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker | Open | 2026-12-21 |  |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 536 | Effects and plug-ins | Low | Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change | Fixed | 2026-12-09 | 2026-12-21 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Fixed | 2026-12-08 | 2026-12-21 |
| 562 | Interface | Low | preferences.json.bad is overwritten with the lossy text | Fixed | 2026-12-09 | 2026-12-21 |
| 619 | Interface | Low | A damaged workspace weight no longer crashes but is never repaired (#449 in part) | Fixed | 2026-12-09 | 2026-12-21 |
| 772 | Interface | Low | Stop or closing Generate Speech still lets the preview being made play (the rest of #755) | Fixed | 2026-12-21 | 2026-12-21 |
| 774 | Interface | Low | Going back to a folder before its new listing arrives (or after one failed) shows it as empty in the Media Browser (the rest of #431) | Fixed | 2026-12-21 | 2026-12-21 |
| 775 | Interface | Low | #479's name cache clones the whole map on every lookup, costing more than the layouts it saves (the rest of #479) | Fixed | 2026-12-21 | 2026-12-21 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Fixed | 2026-12-08 | 2026-12-21 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 719 | Tests and startup | Low | `--bench -V` takes the flag as the output name, and #435's test can't catch a revert | Fixed | 2026-12-14 | 2026-12-21 |
| 737 | Tests and startup | Medium | 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it | Fixed | 2026-12-18 | 2026-12-21 |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 776 | Tests and startup | Low | #440's relink race test can still check before the older import lands | Fixed | 2026-12-21 | 2026-12-21 |
| 777 | Tests and startup | Low | `take_built_for` allocates and makes the zero-allocation tests fail at random | Fixed | 2026-12-21 | 2026-12-21 |
| 779 | Tests and startup | Low | item181 sets AUDIOCRAFT_WRITE_GOLDEN, which the golden tests on other threads read (the rest of #467) | Fixed | 2026-12-21 | 2026-12-21 |
| 780 | Tests and startup | Low | The test-folder sweep keeps another run's folder whose name contains this run's process id (the rest of #466) | Fixed | 2026-12-21 | 2026-12-21 |
| 726 | Build and release | Low | The packaging scripts still write packages into the project's dist/ folder | Fixed | 2026-12-14 | 2026-12-21 |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Fixed | 2026-12-09 | 2026-12-21 |
| 566 | Code quality | Low | `--bench` output names lose a dotted part, and the docs promise a mixdown row | Fixed | 2026-12-09 | 2026-12-21 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (5: 2 Medium, 3 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 765. From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) (Medium)

- **Status:** Fixed in part, see #781
- **Fixed:** 0.36.48: a request made while the slot's reserve is empty carries `BuildTag::refill`; the effect builder then sends a copy of the settings back after the answer (the copy made on its own thread, with a `Gain` stand-in as its processor), and `Chain::take_built` files that copy in the empty reserve (never taken as an answer). So the reserve a lost answer's request took is refilled, and every later loss is asked again too; nothing is copied on the audio thread (src/dsp.rs). Test: `issue765_a_second_lost_rebuild_answer_is_asked_again_too` (src/tests_review.rs): a GraphicEq rebuild's answer lost, asked again (no allocation) and taken with the reserve refilled, then a second answer lost: asked again (no allocation) and taken. #749's test counts the reserve copies apart from the answers, all its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `refill` always false in `request_rebuild`, or the copy not filed in `Chain::take_built`, or the builder not making the copy, the test fails at "the answer is taken and the reserve refilled"; with that in-between check loosened and `refill` false, it fails at "the second loss: asked again after the limit" (the freeze); with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1); brought in by #749's fix (0.36.29), the #593 freeze back
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the refill request switched off the test fails (the copy refills the reserve); but the copy travels on the same answer queue, so losing both still freezes the lane: #781

`src/dsp.rs:5108`: the lost path in `Chain::request_rebuild` takes `reserves[i]`; once used, `None => return false` refuses every block. Only `fill_spares` (an interface edit) or an answer arriving while the spare is already full (`dsp.rs:4948`) refills it, and after a loss the re-asked answer lands in the empty spare. Case: a GraphicEq with automated gain, two scrubs during playback (each scrub's temporary cache takes and drops an answer): after the second loss the EQ stays at its old settings for the rest of playback.

**Fix:** Refill the reserve off the audio thread (the builder or drop thread hands a copy back with the next answer, or the interface tops it up each frame as it does the spares). **Test:** two losses in a row: the third request is still made and an answer taken, with no copy on the audio thread.

### - [x] 766. #653's stamp (size, modification time) misses a same-size rewrite within one time tick (Low)

- **Status:** Fixed in part, see #783
- **Fixed:** 0.36.49: `peakcache::Stamp` is now (size, change time, a fingerprint of the file's first and last 64 KB) and is None when the change time can't be read, so nothing is saved then; `peaks_for_since` saves the overview only when the stamp after the decode equals the one before (src/peakcache.rs). A same-length rewrite within one time tick changes the fingerprint and is no longer saved under the new file's identity. Test: `issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` gained a case that rewrites the file at the same length and puts its change time back: nothing is saved; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the fingerprint left out of the stamp (always 0) the test fails at "nothing is saved for the file rewritten within one tick"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the fingerprint set to 0 the #653 test fails; a rewrite that changes only the middle of a long file is still missed: #783

`src/peakcache.rs:275`: `Stamp` is only (length, mtime). On FAT32/exFAT (2 s ticks), many SMB shares, or where `modified()` fails (both stamps `None`), a same-length rewrite during the decode compares equal, and `store` saves the old audio's overview under the new file's identity: later opens show the wrong waveform.

**Fix:** Compare the source identity (fingerprint of the file's ends) taken before and after the decode, not the mtime alone; save nothing when the time can't be read. **Test:** rewrite a file at the same length and the same mtime during the decode: nothing is saved.

### - [ ] 781. A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again (Medium)

- **Status:** Open
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 1); the rest of #765
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dsp.rs:4679` / `src/dsp.rs:5173`: the builder sends the reserve's refill copy on the same answer queue right after the answer. Whatever drops the answer (a scrub's temporary ChainCache draining the queue) drops the copy too; the live chain then has neither spare nor reserve, `request_rebuild` returns false on every block after `LOST_AFTER`, and an automated EQ or curve lane stays frozen until the next interface edit.

**Fix:** When the reserve and spare are both empty and the answer is lost, get a copy another way (a refill-only job to the builder, or the interface thread's `fill_spares` on its next update), never a clone on the audio thread. **Test:** the answer and its refill copy both taken by another thread: the lane is still rebuilt later.

### - [ ] 783. #766's stamp hashes only the file's first and last 64 KB, so a same-length rewrite of the middle within one time tick still saves the old overview (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #766
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/peakcache.rs:278`: an in-place edit of a long WAV (gain on 10 s in its middle, same header and length) within one FAT32/exFAT or network-share time tick leaves size, time and both ends the same; the old audio's peaks are saved for the new file and shown on every later open.

**Fix:** Also hash a few blocks spread through the file (or the whole file when it is small). **Test:** rewrite only the middle at the same length and change time: nothing is saved.

## Security and network (7: 7 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [x] 509. A new start lets an unchecked process take the foreground (Low)

- **Status:** Fixed
- **Fixed:** 0.36.62: `hand_over_to` (src/instance.rs) gives the foreground right only to the process `foreground_pid` returns: the recorded id, once the AudioCraft there answered a ping with its proof (`alive`); a record left by a crash (nothing listening, the id perhaps another program's now) names nobody. Test: `instance::tests::the_foreground_right_waits_for_the_proof`: a running listener answering as itself gives its id; a stale record (port closed) and a wrong proof give none.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `foreground_pid` returning the id without asking, the test fails at "a crashed one's record names nobody"; with the fix it passes. The Windows call itself is not run by a test (as the issue says).
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:160`-`:163`: `AllowSetForegroundWindow(pid)` runs with the record's pid before `ask` checks the proof; after a crash Windows may have reused the pid for another program, which then gets the right to take the focus at each double-click.

**Fix:** call it only after `ask` returned true. **Test:** none (a Windows call; code review).

### - [x] 510. A decoder probed for its version can fill memory (Low)

- **Status:** Fixed
- **Fixed:** the rest (#737), 0.36.56: the test also runs the version probe itself (`ffmpeg::probe_version`) on a decoder script (`.cmd` on Windows, `sh` on Unix, as #378's test does; never a fake program) that prints about 121 KB for `-version` and exits: the answer is at most `VERSION_OUTPUT_CAP`. Test: `issue510_version_output_is_read_up_to_a_cap`, its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `VERSION_OUTPUT_CAP` -> `usize::MAX` at the call in `probe_version` (ffmpeg.rs:177) the test fails at "read up to the cap: 121200 bytes"; with the fix it passes.
- **Fixed:** 2026-12-13, 0.32.13: The version probe's reader stops at 64 KB (`ffmpeg::read_capped`, `VERSION_OUTPUT_CAP`), dropping the pipe. Test: `issue510_version_output_is_read_up_to_a_cap` (an endless in-memory reader; with the cap undone it never ends)
- **Note:** earlier check, 2026-12-16: mutation: `read_capped` without its cap → `issue510_version_output_is_read_up_to_a_cap` never ends (killed after 30 s)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `VERSION_OUTPUT_CAP` -> `usize::MAX`: the test calls `read_capped` only
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

### - [x] 767. A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.61: the listener's closing flag is a `Closing` (src/instance.rs) behind a lock: a connection checks it and writes "ok" and queues the files under that lock, and `forget` sets it under the same lock, so a hand-over either lands before the flag or is told "no". `on_exit` (src/layout.rs), right after `forget`, takes what is still queued (`taken_after_close`: told "ok" after the last frame looked) and opens it in a new AudioCraft start (`open_in_new_start`, never in tests), which is what the sending start would have done with "no". Test: `instance::tests::a_close_during_a_hand_over_answers_no`: with a test hook setting the flag just before the connection answers (where it was read before), the request is told no and nothing is queued; an answered one no frame took is what `taken_after_close` gives. `a_closing_listener_takes_no_files` kept with the new flag type.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the flag read before the hook and the answer given without its lock (the old order), the test fails at "closed during the answer: told no"; with the fix it passes. The new start in `on_exit` is not run by a test (it starts a program): by reading.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #506
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:297`: `serve_with` checks `closing` once before answering "ok" and sending; `forget()` sets it only from `on_exit` (`layout.rs:229`), after the last frame drained `open_requests`. A request arriving between that drain and `on_exit`, or one past the check just before the flag is set, gets "ok" into a receiver nobody reads.

**Fix:** Check and send under one lock `forget` also takes, and set the flag when closing is decided (the close request); or drain `open_requests` after setting it and name what was left. **Test:** set closing between check and send (a hook): the request is answered "no".

### - [x] 768. When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.61: when the window can't open, `main` builds the message with `window_failed_message` (why, this start's own files and those handed over meanwhile, and what may help) and `tell_window_failed` tells it: a note `start-error.txt` in the settings folder (`write_start_note`), the terminal if one started AudioCraft, and on Windows a message box (not for `--screenshot` runs) that names the note. Test: `window_failed_tests::the_person_is_told_which_files_were_not_opened` (src/main.rs): the message names the error and both kinds of files, and the note holds it.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the handed-over files left out of the message the test fails; the failure path in `main` (the window failing to open) can't run in a test: by reading, as the issue allows.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #346
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:567`: `console::capture_error_output()` (line 488) already points stderr at an in-app pipe; `attach_parent_console()` afterwards doesn't point it back, the pipe's reader copies only to the original stderr (none for an Explorer start), and `main` returns at once. Case: a broken GPU driver, a double-click handed song.wav over meanwhile: the file is lost without a word.

**Fix:** Tell the person without stderr (a native message box on Windows, a log file), or write to the saved original handle and flush before returning; name this start's own files too. **Test:** the message is built by a function the failure path calls and reaches the chosen sink (by reading if no sink is testable).

### - [x] 769. 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.61: the free-space questions are counted per volume (`sysinfo::volume_of`: the drive, the server of a network path, or the root and first two folders on Unix), at most 4 for one volume and 16 in all, and a volume with none out is asked even when 16 are out. Test: `sysinfo::tests::a_hung_server_leaves_room_for_a_local_folder`: four folders of one hung server take at most four places; with three more hung servers every place is taken; a local folder is then asked and shown. #757's test kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the old per-folder count the test fails at "one server takes at most four places: 16"; without the rule for a volume with none out, at "the local folder is asked and shown"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #757
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/sysinfo.rs:87`: the limit is per folder (4) and 16 in all, but a hung share is one volume with many folders: after \\nas\a..d collect 4 each, `room()` refuses every folder, C:\ included, and 16 threads stay blocked forever (the cap grew from 4).

**Fix:** Key the limit by volume (drive or share root), and keep room for folders on volumes with no hung question. **Test:** four folders of one hung share, then a local folder: the local folder is asked and shown.

### - [x] 773. Relink Media's Browse and Search can still start in a folder on a server the session names (the rest of #515) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.61: `library::relink_start` never picks a folder on another server than the session's own (`foreign_share`), so Relink Media's window never starts in it and Browse and Search never connect there; a share of the session's own server is still used. docs/PATHS-AND-RECENT.md says so. Test: `relink_never_starts_on_a_server_the_session_names` (src/tests_rules.rs, Windows): a session at E:\ with an offline file on \\host.invalid\share opened in Relink Media (`open_relink`): its folder is not on that server; `relink_start` gives E:\ (root only); a session on \\nas\music keeps \\nas\music\drums.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the filter taken out of `relink_start` the test fails at "not the named server's folder: \\host.invalid\share\a"; with the fix it passes (and touched no network: 0.03 s).
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); the rest of #515 (pre-existing)
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/relink.rs:636`: only Locate checks `library::foreign_share`; `relink_start` falls through to the offline files' expected folders when the library root and the session folder are bare roots, and Browse runs `is_dir()` on it and Search scans it. Case: a session saved at a drive or share root with an offline clip on \\attacker\share\a: Browse connects there and Windows sends the person's credentials.

**Fix:** Filter the candidate folders through `foreign_share` before `relink_start`, and check it before the `is_dir()` and the search. **Test:** such a session: the relink start is not the foreign folder and nothing touches it.

## MCP (0)

## Files: open, import, export (11: 2 Medium, 9 Low)

### - [x] 649. M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look (Medium)

- **Status:** Fixed
- **Fixed:** 0.36.57, written in AudioCraft (src/audio.rs), not waiting for craft-media: `m4a_bytes` muxes without craft-media's QuickTime text atoms, then `with_ilst` adds `moov/udta/meta` (an `mdir` handler) holding `ilst` items, each a box named by its key with a UTF-8 `data` box, and the Track number as iTunes' binary `trkn` (track and total, 16 bits each; a Track that is no number is left out). The media behind the grown `moov` moves, so every `stco`/`co64` chunk offset moves by the same bytes (`shift_chunk_offsets`); if one would pass what its table holds, the file falls back to the old text atoms. With the 16-bit text atom gone, a long value is no longer cut. docs/CRAFT-LIBS.md says so. Test: `issue649_m4a_tags_are_itunes_items_with_the_track` (src/audio.rs): Title, Artist and Track 3/12 exported: an `mdir` handler, `ilst/©nam`, `©ART` and `trkn` = 3 of 12, no QuickTime `©nam` text atom, the structure opens, and the audio reads back at 1 s and 440 Hz. `issue658_a_long_m4a_tag_keeps_the_file_whole` rewritten for the item layout, each check kept (the structure opens; the comment's sizes agree with its text; it plays); `mp3_and_aac_exports_are_written_through_craftlibs` passes unchanged.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the text atoms written instead (the old code) the test fails at "a meta handler"; with the chunk offsets not moved, at "0 Hz" (the audio reads wrong); with `trkn` left out, at "track 3 of 12"; with the fix it passes.
- **Note:** 2026-12-16 00:32 UTC: needs CraftLibs: its MP4 writer (`Mp4Writer`) writes only QuickTime `udta` text atoms; writing `meta/ilst` here would mean moving the media data and rewriting chunk offsets after the writer has finished. To be raised in storytold/craft-libs (an `ilst` option for `WriterOptions.metadata`).
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1381`, `:1254`, relying on craft-media `mux/boxes.rs:370-381` (`write_udta`): only keys starting with `©` are kept, so `trkn` vanishes, and the rest go into QuickTime `moov/udta/©nam` text atoms, not the iTunes `meta/ilst` items FFmpeg wrote. The Metadata panel promises the ID3 tab is "Written into MP3 and AAC (M4A) exports" (`dock.rs:1912`). `mp3_and_aac_exports_are_written_through_craftlibs` only greps the bytes for the title.

**Fix:** Write `udta/meta(hdlr mdir)/ilst` with `data` atoms and a binary `trkn` (in craft-media or here). **Test:** Export with Title and Track 3, parse the boxes: `moov/udta/meta/ilst/©nam` and `ilst/trkn` exist.

### - [x] 659. The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.64: `mp3_info_frame` (src/audio.rs) writes LAME's own Info layout whenever the frame holds it (every bit rate but the lowest): flags 0x0F with the frame count, the byte count, a 100-entry seek table (a straight line, the stream being constant bit rate) and a quality, so the LAME tag sits at 0x9C for MPEG-1 stereo; the tag carries revision 0 / constant bit rate, the bit rate, the delay and padding, the music length, the music CRC (CRC-16/ARC of the audio frames) and the tag CRC (CRC-16/ARC of the frame's first 190 bytes, `crc16_arc`). A frame too small for it keeps the frame-count-only layout. Written from the public description of LAME's Info tag. Test: `audio::codec_tests::issue659_the_mp3_info_frame_has_lames_layout_and_crcs`: an exported MP3 (with an ID3 tag) has "LAME" at 0x9C of its Info frame, both CRCs check, and it reads back at exactly its length; `crc16_arc` gives CRC-16/ARC's check value 0xBB3D.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the compact layout kept the test fails at "the LAME tag at 0x9C"; with the tag CRC left at 0, at "the tag CRC checks"; with the fix it passes, and the other MP3 tests (length, bit rate, tags) pass.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1357`: only the frame-count flag is set, so the LAME block starts at byte 48 instead of LAME's 0x9C, and the tag CRC and music CRC are 0. Decoders that read the delay at LAME's fixed offset or check the CRC keep the priming and padding (about 24 ms at the start), breaking loops. FFmpeg, mpg123 and AudioCraft's reader trim correctly; depends on the player.

**Fix:** Write LAME's full layout (frames, bytes, TOC, tag at 0x9C) with the CRC-16 over bytes 0-189. **Test:** The exported Info frame has the LAME tag at 0x9C and a CRC that checks.

### - [x] 691. A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.66 (src/movie.rs): the sound packets are no longer one boxed reader each: `sound_packets` returns `SoundPackets` (an AVI stream's frames found across its chunks, or a track and its sample count) and `read_sound` reads packet i; MP4 and Matroska files ask for the room of their sample tables (`room_for_samples`, through `audio::ensure_room`) before copying them, and refuse a file that states more than memory holds; `finish` asks for the room of the picture times before sorting them (without it the rate stays 25). The store's tables are still copied once (reading them in place would mean another `Movie` design). Test: `movie::tests::issue691_sound_packets_cost_nothing_a_packet`: for an MP4 (95 packets) listing the packets allocates at most 2 times, and the last packet reads; an AVI's framed MP3 too. The room checks by reading.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with one allocation a packet again (as the boxed readers made) the test fails at "h264-aac.mp4: 96 allocations for 95 packets"; with the fix it passes, and the movie and video tests (31) pass.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:546`, `:539`-`:542`: `Movie::open` copies every sample into `Track::samples`, `finish()` builds two more vectors of picture times, and `sound_packets` boxes one closure per packet, none checked against free memory, on top of craft-media's own tables (up to 2^26 samples). The boxes alone need 1-4 GB before `ensure_room` (`:478`) runs.

**Fix:** Read times and key flags from the store's tables instead of copying, iterate packets by index without boxing, call `audio::ensure_room` before large copies. **Test:** By reading, plus a count of allocations for a file of N samples.

### - [x] 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Status:** Fixed in part, see #784
- **Fixed:** the code change came with #688 (0.36.4): the stopped-playhead seeker (`FrameSeeker`) takes its movie from `video::shared_movie`, keyed by (path, size, modification time), so a video re-rendered in place is opened anew with its own index; the `OpenMovie` cache by path the issue names is gone. 0.36.53 adds the check at the seeker itself. Test: `issue694_the_seeker_reads_a_video_rerendered_in_place` (src/video.rs): a seeker shows a frame of clip.mp4 (H.264), the file is replaced in place by another render (AV1, another size), asked again: the frame equals the new file's own decode, not the old one's. A same-size rewrite within one time tick is still taken for the old file (as #766 was for overviews).
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `shared_movie` keyed by the path alone (the bug as reported) the test fails at "the new render's frame, from its own index"; with the code as it is it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the movie cache keyed by the path alone the test fails; but the test clears `seeker.asked` by hand, which no import does, so the app still shows the old frame: #784

`src/video.rs:764` (`OpenMovie`) keeps its cached movie whenever the path is the same, so the seeker keeps the old sample table: a shorter file gives no sharp frame, a longer one wrong pictures.

**Fix:** Key the cache on (path, length, modified time), or clear it when an import of that path starts. **Test:** A seeker asked for a path whose length changed reopens it.

### - [x] 695. Convert Preview to Rec.709 before a video's sound has arrived loses the sound (Low)

- **Status:** Fixed in part, see #782
- **Fixed:** 0.36.52: `convert_video_color` (src/extras.rs) restarts the import pictures-only only when the video's sound is open (`file_at` finds it and it isn't an Offline placeholder); before the sound has arrived it restarts the whole import with the colour conversion, so the sound is decoded and added (the Info handler keeps the converted preview). Test: `issue695_converting_the_preview_early_keeps_the_sound` (src/tests_review.rs): an import started, its size known and its sound not yet, `video.convert_color` run: the sound arrives labelled "Video" and the converted pictures come; run again with the sound open: no second copy and the converted pictures again.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with Convert always pictures-only (the old code) the test fails at "the sound arrived"; with the fix it passes. Always restarting the whole import also passes (the second case can't tell it apart: the sound already open is only selected again, at the cost of a second decode).
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files (pre-existing))
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with Convert always pictures-only the test fails; the sound is looked up by the video's path, so after Save As a second copy is added: #782

`src/video.rs:228`: the colour dialog opens on Info (`app.rs:2607`) and its Convert restarts the import as frames-only (`extras.rs:1078`-`:1082`); `VideoQueue::start` cancels the running job, `drain` drops its events by job id (`:262`), and the frames-only job never decodes sound (`:493`). The session gets the picture but no Video sound file.

**Fix:** Let a frames-only re-decode run beside the import, or decode the sound in the new job when it hasn't arrived yet. **Test:** Start an import, restart it frames-only before its Audio event: the sound still arrives.

### - [x] 701. Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.63: an MP4's tracks are looked at with the enabled ones first (`movie::mp4_track_order`), both when the preview opens it (`Movie::open_mp4`) and when Export Video with Mix picks the picture to copy, which now asks `movie::mp4_picture_track` (the first picture track CraftLibs decodes in that order, else the first picture track) instead of taking the first picture track there was (src/movie.rs, src/video.rs). Test: `video::tests::issue701_the_export_copies_the_track_the_preview_shows`: an MP4 built with two picture tracks, the first holding 10 pictures and disabled (its `tkhd` flag cleared), the second all 50: the preview's track has 50 pictures, and so has the export's.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the export taking the first picture track again the test fails at "the export copies the track the preview shows"; with the enabled-first order removed, at "the preview shows the enabled track"; with the fix it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:605`: the export takes the first `TrackKind::Video` track, the preview the first one CraftLibs decodes (`Movie::video`); neither checks whether the track is enabled. Example: a disabled chapter-image track before the main H.264 track.

**Fix:** Copy the track the preview uses, skipping disabled tracks. **Test:** A two-video-track fixture exports the preview's track.

### - [x] 604. Close Unused Media keeps files that undo steps use without saying so (Low)

- **Status:** Fixed
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 test part was never committed, so it is written again: the test also adds a clip of another file, records an undo step (`session_push`), deletes the clip, records again and runs Close Unused Media with no copied clip: the file is kept and the status names it. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`, its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the `self.session_hist` source of `later` in `kept_for_undo` -> `std::iter::empty::<u64>()` the test fails at "and is named: Closed 0 unused files"; with the fix it passes.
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

### - [x] 771. Markers or the save format changed while a revert reads are thrown away without a word (Medium)

- **Status:** Fixed
- **Fixed:** the rest, 0.36.56: the save-format half now has its test: `issue412_revert_brings_back_the_sample_type` gained a case that chooses a save format (`AudioFile::choose_format(24, false)`, as Properties' Save Format does) while the revert reads: the format stays 24-bit, the audio is not reverted and the status says dropped; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `|| (f.bits, f.float) != job.format` removed from `poll_revert` the test fails at "the format chosen meanwhile stays"; with the fix it passes.
- **Fixed:** 0.36.47: the revert snapshot also holds the markers and the save format (bits, float); when either changed during the read, the result is dropped and the status line says so ("Revert to Saved was dropped: the file was edited meanwhile") instead of throwing the change away quietly. Test: `issue412_revert_brings_back_the_sample_type` gained a case that adds a marker while the revert reads and checks the marker stays, the edit stays and the status says dropped.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the markers compare taken out of `poll_revert` the test fails at "the marker added meanwhile stays"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); brought in by #412's fix (0.36.44)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the marker compare removed the #412 test fails; with the save-format compare `(f.bits, f.float) != job.format` removed it still passes: the format half has no test yet

`src/filecmds.rs:819`: only data changes bump `f.version`; `add_marker`, marker edits and `choose_format` don't, so `poll_revert` overwrites `f.markers` and `bits`/`float` and says "Reverted to the saved file".

**Fix:** Snapshot the markers and (bits, float) when the revert starts and drop the result with the "edited meanwhile" message if they differ. **Test:** start a revert, add a marker: when the audio arrives the marker is kept and the revert dropped with a message.

### - [ ] 782. Convert Preview after Save As (or closing) the video's sound imports the sound a second time (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #695
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/extras.rs:1182`: `sound_here` looks for an open file at the video's path. After Save As of the video's sound (its path now e.g. clip-edit.wav) or closing it, `file_at` finds none, the whole import runs again and `tick_video_import` adds and selects a second copy of the sound. Before #695's fix Convert Preview only decoded pictures.

**Fix:** Use the full import only while the first import's sound has not arrived (remember that its Audio message came, or the id of the file it made), not by path. **Test:** import, Save As the sound, Convert Preview: no second file.

### - [ ] 784. A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #694
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/video.rs:941` / `src/dock.rs:1248`: `FrameSeeker::request` and `wants` treat the same path and time as already asked, and `latest` keeps the old picture; only `sessions.rs:153` resets `extra.seeker`, never a video import. #694's test clears `seeker.asked` by hand, a step the app never takes.

**Fix:** Reset `extra.seeker` (or its `asked` and `latest`) when a video import starts and on Convert Video Color. **Test:** through the import itself, without touching `seeker.asked`.

## Effects and plug-ins (2: 2 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Status:** Fixed
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 panel test was never committed (the commit holds no #536 change), so it is written again: the test draws the effect's settings panel (`Effect::ui`) headless with the range at 180° and a point at +300°: it reports a change and fits the point, and drawn again reports none. Test: `issue536_phase_range_switch_counts_as_a_change`, its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `ch |= fit_phase_points(points, *range360);` -> `let _ = fit_phase_points(..);` (dsp.rs:3729) the test fails at "the panel reports the change"; with the fix it passes.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test draws the effect's settings panel (`Effect::ui`) with the range switched to 180° and a point at +300°: it reports a change and fits the point. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: `let _ = fit_phase_points(..)` → the test fails at "the panel reports the change"
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `dsp::fit_phase_points` clamps the points and reports a moved one as a change. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Note:** earlier check, 2026-12-16: mutation: `fit_phase_points` never reporting a moved point → `issue536_phase_range_switch_counts_as_a_change` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `ch |= fit_phase_points(points, *range360);` -> `let _ = fit_phase_points(..);`: the dialog's drawing isn't run
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

## Interface (7: 7 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Fixed
- **Fixed:** 0.36.65: the panel menu's docking items are registered commands (src/commands.rs): `panel.undock`, `panel.undock_group`, `panel.move_next` (into the next group, as Move To lists them: `dock::next_group_for`), `panel.float`, `panel.dock`, `panel.close`, `panel.close_others` and `panel.maximize`, run through `App::exec`, which turns them into the request the menu item sends (`panel_command_request`) and carries it out (`run_panel_request`, split out of `handle_panel_request`). They act on the current panel (`extra.current_panel`): the one last clicked in (dock.rs) or whose menu was used; the editor when none was. ` is bound to Maximize Panel Group (src/shortcuts.rs), as the menu shows. docs/COMMANDS.md regenerated from `--list-commands` (8 rows added, the rest unchanged). Test: `issue461_panel_menu_items_are_commands` (src/tests_review.rs): every panel command is found by `commands::find`; a click on the Files tab makes Files current; Float, Dock, Move to the Next Group and Close act on it through `exec`; the ` key maximizes and puts back.
- **Note:** 2026-12-21: the fixer's own check, not a validation: without the click setting the current panel the test fails at "the panel clicked in is the current one"; without the ` binding, at "` maximizes"; with `exec` not routing panel commands, at "floated: Unknown command 'panel.float'"; with the fix it passes.
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Re-checked:** 2026-12-17, still present (`panel_menu` items are not commands) (high review of part 6)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

### - [x] 562. preferences.json.bad is overwritten with the lossy text (Low)

- **Status:** Fixed
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 test part was never committed (only `load_from` was), so it is written again: the test loads a preferences file that is no UTF-8 and has a field this build can't read through `prefs::load_from` (what `prefs::load` runs on the real file): the `.json.bad` copy holds the file's exact bytes. Test: `issue562_the_bad_copy_keeps_the_original_bytes`, its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `keep_original(p, &text);` in `load_from` replaced by the old write of `text` the test fails at "loading keeps the exact bytes"; with the fix it passes.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `prefs::load`'s body is `load_from(path)` (load returns defaults in tests); the test loads a non-UTF-8 file with a field this build can't read. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: the old write of the lossy text in `load_from` → the test fails at "loading keeps the exact bytes"
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The preferences load keeps the file's own bytes in `.json.bad` (`prefs::keep_original`), not the text read from them.. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Note:** earlier check, 2026-12-16: mutation: `keep_original` writing the text read → `issue562_the_bad_copy_keeps_the_original_bytes` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `keep_original(&p, &text);` -> the old write of `text`: `prefs::load` returns defaults under `cfg!(test)`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

### - [x] 619. A damaged workspace weight no longer crashes but is never repaired (#449 in part) (Low)

- **Status:** Fixed
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 test part was never committed (only `load_from` was), so it is written again: the test writes a workspaces file with a weight of 1e30 and loads it through `Workspaces::load_from` (what `Workspaces::load` runs on the real file): the weight is repaired to 1 and a fixed-size weight kept. Test: `issue619_damaged_workspace_weights_are_repaired`, its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `w.repair_weights();` deleted from `load_from` the test fails at "repaired as it loads"; with the fix it passes.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `Workspaces::load`'s body is `load_from(path)`; the test loads a file with huge weights. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: `w.repair_weights();` removed → the test fails (loaded: [1e30, 1e30, 0.18])
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): When workspaces load, every kept layout's group weights that are not finite or past 100,000 become 1, and such column sizes 260 (`Workspaces::repair_weights`); fixed-size (negative) weights stay.. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Note:** earlier check, 2026-12-16: mutation: `Layout::repair_weights` keeping a damaged weight → `issue619_damaged_workspace_weights_are_repaired` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete `w.repair_weights();`: `Workspaces::load` returns the default under `cfg!(test)`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Note:** 2026-12-20, validation (the review session) in a copy of main at `54b7dbb7`: undone at the call site, the whole suite (1002 tests) still passes; the test still calls only the helper. Claimed fixed twice: left out of the next fix run

### - [x] 772. Stop or closing Generate Speech still lets the preview being made play (the rest of #755) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.60: `speech_preview_stop` (src/extras.rs) also turns the preview being spoken now (`speech_then == 1` with a job running) into keep-only (0): when it is ready its speech is kept as the result but not played; a running Add still adds. Test: `issue755_stop_drops_the_waiting_previews` gained two cases: a Preview being spoken, Stop, the job finishes: nothing plays and the speech is kept; an Add being spoken, Stop: it still adds. Its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the new lines taken out of `speech_preview_stop` the test fails at "nothing plays after Stop"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); the rest of #755
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/extras.rs:1112`: `speech_preview_stop` drops only the waiting previews; a running job with `speech_then == 1` finishes and `speech_poll` plays it.

**Fix:** In `speech_preview_stop`, set a running preview's action to cache-only. **Test:** Preview, Stop during synthesis, let the job finish: nothing plays.

### - [x] 774. Going back to a folder before its new listing arrives (or after one failed) shows it as empty in the Media Browser (the rest of #431) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.60: the Media Browser (src/panels.rs) forgets which folder its list holds (`media_loaded = None`) whenever it empties the list for a new listing and when a listing fails, so a folder opened again is listed again instead of showing "No folders or audio files here.". Test: `issue431_a_folder_that_failed_is_read_again` gained a case: the folder listed, a subfolder that can't be read opened, back up: the folder's file is listed again. Its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with both `media_loaded = None` lines taken out the test fails at "back up, the folder is listed again: []"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 6); the rest of #431
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/panels.rs:704`: a new listing empties `media_entries` but leaves `media_loaded` on the old folder; back on that folder (`media_loaded == dir`) nothing is listed again and the empty list shows "No folders or audio files here." Case: A listed, open unreadable subfolder B, click Up: A looks empty.

**Fix:** Clear `media_loaded` wherever `media_entries` is cleared (and in the Err branch), or keep the old entries until the answer comes. **Test:** list A, open a failing B, go Up: A is listed again.

### - [x] 775. #479's name cache clones the whole map on every lookup, costing more than the layouts it saves (the rest of #479) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.60: `fit_end` (src/ui_multi.rs) looks its answer up in place (`data_mut` + `get_temp_mut_or_default`), never through `get_temp`, which copied the whole map on every call. `FitCache`'s Clone (egui's store needs one) counts copies in tests (`FIT_CACHE_COPIES`). Test: `issue479_a_shortened_name_is_remembered` gained a case: the cache filled with 500 widths, 50 lookups make no copy. Its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the lookup back on `get_temp` the test fails at "the cache is not copied to look in it"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 6); the rest of #479
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/ui_multi.rs:906`: `get_temp::<FitCache>` clones the value (a HashMap of up to 512 Strings) on every `fit_end` call, for every clip header, every repaint; egui already caches galleys.

**Fix:** Look up inside `data_mut(|d| d.get_temp_mut_or_default::<FitCache>(id).0.get(&key).cloned())`, or keep the map behind an `Arc<Mutex<..>>`. **Test:** a count of map clones (test hook) stays 0 over repaints with a full cache.

## Tests and startup (13: 2 Medium, 11 Low)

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

### - [x] 435. `--bench` takes the next option as its output name (Low)

- **Status:** Fixed
- **Fixed:** the rest (#719), 0.36.58: `main` takes `--bench`'s output name from `parse_args`, which the test runs: see #719.
- **Note:** 2026-12-21: the fixer's own check, not a validation: as #719's.
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #719.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `check_args` and `main` both take `--bench`'s file only through `optional_value` (not an option). Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file`
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/main.rs:292`: `check_args` (`:195`) treats a following word starting with `--` as another option, but `main` always takes the next word: `audiocraft --bench --demo` writes `--demo.md` and `--demo.tsv` into the current folder.

**Fix:** in `main`, take the next word only when it exists and doesn't start with "--", as `check_args` does. **Test:** the parse of `--bench --demo` gives no output name.

### - [ ] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 719. `--bench -V` takes the flag as the output name, and #435's test can't catch a revert (Low)

- **Status:** Fixed
- **Fixed:** the rest, 0.36.58: main's option loop is now a pure `parse_args` (src/main.rs), which returns `Parsed` (the first `Action`: probe a plug-in, the MCP bridge, the craft theme, list commands, `Bench(output name)`, version, help, inspect a session; and the options of a normal start: screenshot, demo, multitrack, files, batch, steps, out). `main` only does what it returns. `--bench` takes the next word only through `optional_value`. Checked by hand: `--version`, `--inspect-session` with no file (error, exit 2), `--list-commands` and a `--screenshot --demo` start behave as before. Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file` also parses through `parse_args`: `--bench --demo` and `--bench -V` give no output name, `--bench b` gives b, options before an action are read, a normal start and a batch keep all their options, and the first action is the one run; its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `parse_args`'s `--bench` arm taking the next word (`args.next()`, the loop as it was before #435) the test fails at "--demo is no output name"; with the fix it passes.
- **Fixed:** 2026-12-16, 0.36.6: `optional_value` refuses any word starting with `-`, so `--bench -V` prints the version. Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file` (now with `-V`; it fails with the old check). Still open: main's option loop is not a pure `parse_args` yet, so a revert of the loop itself (to `args.next()`) is not caught
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/main.rs:244` (`optional_value`) refuses only words starting with `--`, so `--bench -V` writes -V.md/-V.tsv instead of printing the version. `:672`: the test calls only `optional_value` and `check_args`, but the bug lived in main's loop (`:331`); reverting it to `args.next()` stays green.

**Fix:** Refuse any word starting with `-`; move main's option loop into a pure `parse_args` and test that. **Test:** `optional_value(Some("-V"))` is None; `parse_args(["--bench", "--demo"])` keeps `--demo` a flag.

### - [x] 737. 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it (Medium)

- **Status:** Fixed
- **Fixed:** 0.36.56: the items left here get tests through their real call sites: #510 (the version probe on a decoder script), #536 (the effect's panel drawn), #562 and #619 (loading through `load_from`), #566 (the bench run with its measuring given), #604 (an undo step's file). The 0.36.15 round's tests for #536, #562, #566, #604 and #619 were never committed (that commit holds only the code side), which is why they still passed with their call sites undone; they are written again. Each now fails with the undo this item lists. Not done: #680, whose undo (`ARCH` -> "x86_64") can't be told apart on an x86_64 machine; it stays in its own item.
- **Note:** 2026-12-21: the fixer's own check, not a validation: each undo as listed above fails its item's test (see each item's note); the whole suite passes with the fixes.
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

### - [x] 776. #440's relink race test can still check before the older import lands (Low)

- **Status:** Fixed
- **Fixed:** 0.36.59: the older import is held (test-only `ImportQueue::start_after`, the real `start` with a gate before its decode) until the relink has landed, so it always comes last; the test then waits until two events for the file have been drained (test-only `ImportQueue::drained`, counted in `drain`) and the queue is empty. Test: `an_older_import_never_overwrites_a_newer_relink` (src/tests_rules.rs), its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the path guard in `tick_imports` ("pointed at another path since this import began") removed, the test failed 10 runs of 10 at "and the relink's audio"; with it, it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #440
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/tests_rules.rs:831`: `ImportQueue::pending` is keyed by file id; `relink_file` overwrites the entry of the older import and `drain()` removes it on the first event for that id, so if the relink answers first `imports.is_empty()` is already true and the asserts run before the stale import lands; removing the guard in `tick_imports` can pass again.

**Fix:** Wait on something only the older import's event changes (a per-path counter or a drained-event count for the id, expect 2). **Test:** with the guard removed the test fails every run.

### - [x] 777. `take_built_for` allocates and makes the zero-allocation tests fail at random (Low)

- **Status:** Fixed
- **Fixed:** 0.36.59: the answers stored for other tests (`KEPT`, #623) are gone, with their drain in the real `dsp::take_built`; `take_built_for` frees another instance's answer off the thread (`drop_later`/`drop_effect_later`), allocating nothing. Every test that takes builder answers uses a builder of its own thread (`use_own_builder`: item295, item310, #352, #592, #342, `live_automation_builds_nothing_on_the_audio_thread`, besides #593, #749, #765), so no other test's answer is in its queue. Test: `item295_rebuilt_list_effects_allocate_nothing` gained a case: another instance's answer waiting, taking this one's allocates nothing; its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `take_built_for` storing the other answer in a list again (as it did), the test fails at "taking with another instance's answer waiting allocated 2 times"; with the fix, the builder tests passed 50 runs of 50 beside `played_automation_stays_in_its_range` and `issue412_revert_brings_back_the_sample_type` (4 test threads).
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #623
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dsp.rs:4741`: it pushes other instances' answers into a new `others` Vec and extends `KEPT` (allocations), and the cfg(test) drain added to the real `take_built` frees KEPT's buffer on every `ChainCache::take_built`: `item295_rebuilt_list_effects_allocate_nothing` and counted renders (`tests_review.rs:3651`) can see an allocation from another test's leftover answer.

**Fix:** Send other instances' answers to `drop_later` again, or use a preallocated buffer, and keep the drain out of the production path and counted regions. **Test:** item295 passes 50 runs after a Harness test leaves an answer queued.

### - [x] 779. item181 sets AUDIOCRAFT_WRITE_GOLDEN, which the golden tests on other threads read (the rest of #467) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.59: `tests_dsp_golden::writes_golden` reads the variable and asks `writes_golden_with(value, name)`; `item181_golden_switch_names_its_file` gives the value there and sets no environment (no EnvGuard), so the golden tests on other threads always compare. No test sets AUDIOCRAFT_WRITE_GOLDEN now. Test: item181, with a list in any letter case and the unset case added.
- **Note:** 2026-12-21: the fixer's own check, not a validation: by reading, as the issue gives: `grep AUDIOCRAFT_WRITE_GOLDEN src` finds it only in `writes_golden` and the doc comments.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #467
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/tests_app.rs:642`: EnvGuard's lock only serializes guards; `item181_golden_switch_names_its_file` (`tests_review.rs:3042`) sets `AUDIOCRAFT_WRITE_GOLDEN=dsp`, and `builtin_effects_match_their_golden_output` on another thread then rewrites the checked-in golden file instead of comparing, hiding a regression.

**Fix:** Test `writes_golden` through a function taking the value, so item181 touches no environment. **Test:** item181 no longer sets the variable (read).

### - [x] 780. The test-folder sweep keeps another run's folder whose name contains this run's process id (the rest of #466) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.59: `prefs::sweep_test_folders_in` takes a folder as this run's only when one of its name's digit groups equals the process id (the id at the end or in the middle, as `ac-lib-<pid>-<name>`), not when the name contains it. Test: `issue466_left_test_folders_are_swept` gained a case: run 40000 sweeps `ac-rules-x-4000000001` and keeps `ac-rules-x-40000` and `ac-lib-40000-take`; its checks kept (its ids, 4000000001, can't be a Windows or Linux process id).
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the old `!name.contains(me)` the test fails at "ac-rules-x-4000000001 was swept by run 40000"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #466
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/tests_review.rs:2250` / `src/prefs.rs:697`: the own-run check is `!name.contains(me)`; with pid 40000 every `...-4000000001` folder is kept and `issue466_left_test_folders_are_swept` fails; a real run also never sweeps a folder whose id contains its own (pid 4000 keeps `...-14000`).

**Fix:** Compare the trailing `-<pid>`/`_<pid>` part for equality, and use test ids that can't collide. **Test:** the sweep with me = 40000 removes `x-4000000001` and keeps `x-40000`.

## Build and release (1: 1 Low)

### - [x] 726. The packaging scripts still write packages into the project's dist/ folder (Low)

- **Status:** Fixed
- **Fixed:** 0.36.62: every packaging script writes its package under `target/dist/` (the only folder that may hold build output): build-windows-installer.py (`target/dist/windows`), build-linux-cross.py (`target/dist/linux`), build-linux.sh, build-appimage.sh and build-macos.sh; the CI uploads, README's tables and build-files.txt follow.
- **Note:** 2026-12-21: the fixer's own check, not a validation: by reading, as the issue gives (none of the scripts runs in a test): no script, workflow or doc names `dist/` outside `target/dist/` any more (grep); the shell scripts pass `bash -n`, the Python ones compile, and `scripts/check-build-files.py` prints OK.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))

`scripts/build-linux-cross.py:32`, `scripts/build-windows-installer.py:27`: CLAUDE.md says only `target/` may hold build output in the project folder and other builds go to `../AudioCraft-build/`; build-files.txt calls dist/ build output. Whether a finished package counts is a reading of the rule.

**Fix:** Write packages under target/ or ../AudioCraft-build/, and update the CI upload paths. **Test:** None (a read of the scripts).

## CI (1: 1 Low)

### - [x] 589. The test suite runs only on Linux in CI, while most users install the Windows build (Low)

- **Status:** Fixed
- **Fixed:** 0.36.62: a `tests-windows` job (windows-latest) runs `cargo test --offline --locked -- --test-threads=1`, and the release now needs it besides the Linux tests (.github/workflows/build.yml).
- **Note:** 2026-12-21: the fixer's own check, not a validation: none in a test (CI, as the issue says): the workflow parses (yaml) with the job listed in `release.needs`; the same command passes here on Windows (1015 tests).
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/workflows/build.yml:174`: a release is published once the Linux tests pass; Windows-only code (`cfg(windows)` paths, the installer's quoting) is never tested in CI.

**Fix:** add a windows-latest `cargo test --offline --locked -- --test-threads=1` that the release needs. **Test:** none (CI).

## Code quality (1: 1 Low)

### - [x] 566. `--bench` output names lose a dotted part, and the docs promise a mixdown row (Low)

- **Status:** Fixed
- **Fixed:** the rest (#737), 0.36.56: `bench::run` is `run_with(out, measure)` with the real measuring; the test runs `run_with` with made-up rows (measuring takes minutes) and the name `results-0.29.2`: both `results-0.29.2.md` and `.tsv` are written with the table and nothing under `results-0.29.*`. The writes are back inline in `run_with` (no `write_results`). Test: `issue566_bench_names_keep_their_dotted_parts`, its earlier checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with either `with_suffix(out, ..)` in `run_with` -> `out.with_extension(..)` the test fails at "results-0.29.2.md written" / "results-0.29.2.tsv written"; with the fix it passes.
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
