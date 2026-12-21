# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-21: 59 open issues** (0 High, 6 Medium, 53 Low; 36 open, 12 fixed in part, 11 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 765 | Audio engine | Medium | From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) | Fixed | 2026-12-21 | 2026-12-21 |
| 766 | Audio engine | Low | #653's stamp (size, modification time) misses a same-size rewrite within one time tick | Fixed | 2026-12-21 | 2026-12-21 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Open | 2026-12-09 |  |
| 677 | Security and network | Low | The download's size cap doesn't stop a stream without a length on curl before 8.4 | Fixed | 2026-12-14 | 2026-12-21 |
| 510 | Security and network | Low | A decoder probed for its version can fill memory | Fixed in part | 2026-12-09 | 2026-12-13 |
| 767 | Security and network | Low | A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) | Open | 2026-12-21 |  |
| 768 | Security and network | Low | When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) | Open | 2026-12-21 |  |
| 769 | Security and network | Low | 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) | Open | 2026-12-21 |  |
| 773 | Security and network | Low | Relink Media's Browse and Search can still start in a folder on a server the session names (the rest of #515) | Open | 2026-12-21 |  |
| 649 | Files: open, import, export | Medium | M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look | Open | 2026-12-14 |  |
| 659 | Files: open, import, export | Low | The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) | Open | 2026-12-14 |  |
| 691 | Files: open, import, export | Low | A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) | Open | 2026-12-14 |  |
| 692 | Files: open, import, export | Low | A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) | Fixed | 2026-12-14 | 2026-12-21 |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Fixed | 2026-12-14 | 2026-12-21 |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Fixed | 2026-12-14 | 2026-12-21 |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Open | 2026-12-14 |  |
| 604 | Files: open, import, export | Low | Close Unused Media keeps files that undo steps use without saying so | Fixed in part | 2026-12-09 | 2026-12-20 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 770 | Files: open, import, export | Medium | A Revert to Saved that lands after a Save marks the old audio as saved, and the next Save overwrites the edits on disk | Fixed | 2026-12-21 | 2026-12-21 |
| 771 | Files: open, import, export | Medium | Markers or the save format changed while a revert reads are thrown away without a word | Fixed | 2026-12-21 | 2026-12-21 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 536 | Effects and plug-ins | Low | Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change | Fixed in part | 2026-12-09 | 2026-12-20 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Open | 2026-12-08 |  |
| 562 | Interface | Low | preferences.json.bad is overwritten with the lossy text | Fixed in part | 2026-12-09 | 2026-12-20 |
| 619 | Interface | Low | A damaged workspace weight no longer crashes but is never repaired (#449 in part) | Fixed in part | 2026-12-09 | 2026-12-20 |
| 772 | Interface | Low | Stop or closing Generate Speech still lets the preview being made play (the rest of #755) | Open | 2026-12-21 |  |
| 774 | Interface | Low | Going back to a folder before its new listing arrives (or after one failed) shows it as empty in the Media Browser (the rest of #431) | Open | 2026-12-21 |  |
| 775 | Interface | Low | #479's name cache clones the whole map on every lookup, costing more than the layouts it saves (the rest of #479) | Open | 2026-12-21 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Fixed in part | 2026-12-08 | 2026-12-13 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 645 | Tests and startup | Low | The full test run is near the 120 s limit and sometimes past it | Fixed in part | 2026-12-13 | 2026-12-13 |
| 719 | Tests and startup | Low | `--bench -V` takes the flag as the output name, and #435's test can't catch a revert | Fixed in part | 2026-12-14 | 2026-12-16 |
| 737 | Tests and startup | Medium | 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it | Open | 2026-12-18 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 753 | Tests and startup | Low | #409's test never checks the same file under another spelling (disk identity) | Fixed in part | 2026-12-20 | 2026-12-20 |
| 764 | Tests and startup | Low | No test reaches `export_reads_its_target`'s disk-identity check (the rest of #753) | Fixed | 2026-12-21 | 2026-12-21 |
| 776 | Tests and startup | Low | #440's relink race test can still check before the older import lands | Open | 2026-12-21 |  |
| 777 | Tests and startup | Low | `take_built_for` allocates and makes the zero-allocation tests fail at random | Open | 2026-12-21 |  |
| 778 | Tests and startup | Low | #749's and #593's tests can lose their builder answers to another thread's ChainCache, and #749's first phase depends on 200 calls within 500 ms | Fixed | 2026-12-21 | 2026-12-21 |
| 779 | Tests and startup | Low | item181 sets AUDIOCRAFT_WRITE_GOLDEN, which the golden tests on other threads read (the rest of #467) | Open | 2026-12-21 |  |
| 780 | Tests and startup | Low | The test-folder sweep keeps another run's folder whose name contains this run's process id (the rest of #466) | Open | 2026-12-21 |  |
| 726 | Build and release | Low | The packaging scripts still write packages into the project's dist/ folder | Open | 2026-12-14 |  |
| 583 | CI | Low | The cut fix list points to an artifact that holds the same cut list | Fixed | 2026-12-09 | 2026-12-21 |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Open | 2026-12-09 |  |
| 566 | Code quality | Low | `--bench` output names lose a dotted part, and the docs promise a mixdown row | Fixed in part | 2026-12-09 | 2026-12-20 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (3: 1 Medium, 2 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 765. From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) (Medium)

- **Status:** Fixed
- **Fixed:** 0.36.48: a request made while the slot's reserve is empty carries `BuildTag::refill`; the effect builder then sends a copy of the settings back after the answer (the copy made on its own thread, with a `Gain` stand-in as its processor), and `Chain::take_built` files that copy in the empty reserve (never taken as an answer). So the reserve a lost answer's request took is refilled, and every later loss is asked again too; nothing is copied on the audio thread (src/dsp.rs). Test: `issue765_a_second_lost_rebuild_answer_is_asked_again_too` (src/tests_review.rs): a GraphicEq rebuild's answer lost, asked again (no allocation) and taken with the reserve refilled, then a second answer lost: asked again (no allocation) and taken. #749's test counts the reserve copies apart from the answers, all its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `refill` always false in `request_rebuild`, or the copy not filed in `Chain::take_built`, or the builder not making the copy, the test fails at "the answer is taken and the reserve refilled"; with that in-between check loosened and `refill` false, it fails at "the second loss: asked again after the limit" (the freeze); with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1); brought in by #749's fix (0.36.29), the #593 freeze back

`src/dsp.rs:5108`: the lost path in `Chain::request_rebuild` takes `reserves[i]`; once used, `None => return false` refuses every block. Only `fill_spares` (an interface edit) or an answer arriving while the spare is already full (`dsp.rs:4948`) refills it, and after a loss the re-asked answer lands in the empty spare. Case: a GraphicEq with automated gain, two scrubs during playback (each scrub's temporary cache takes and drops an answer): after the second loss the EQ stays at its old settings for the rest of playback.

**Fix:** Refill the reserve off the audio thread (the builder or drop thread hands a copy back with the next answer, or the interface tops it up each frame as it does the spares). **Test:** two losses in a row: the third request is still made and an answer taken, with no copy on the audio thread.

### - [x] 766. #653's stamp (size, modification time) misses a same-size rewrite within one time tick (Low)

- **Status:** Fixed
- **Fixed:** 0.36.49: `peakcache::Stamp` is now (size, change time, a fingerprint of the file's first and last 64 KB) and is None when the change time can't be read, so nothing is saved then; `peaks_for_since` saves the overview only when the stamp after the decode equals the one before (src/peakcache.rs). A same-length rewrite within one time tick changes the fingerprint and is no longer saved under the new file's identity. Test: `issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` gained a case that rewrites the file at the same length and puts its change time back: nothing is saved; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the fingerprint left out of the stamp (always 0) the test fails at "nothing is saved for the file rewritten within one tick"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1)

`src/peakcache.rs:275`: `Stamp` is only (length, mtime). On FAT32/exFAT (2 s ticks), many SMB shares, or where `modified()` fails (both stamps `None`), a same-length rewrite during the decode compares equal, and `store` saves the old audio's overview under the new file's identity: later opens show the wrong waveform.

**Fix:** Compare the source identity (fingerprint of the file's ends) taken before and after the decode, not the mtime alone; save nothing when the time can't be read. **Test:** rewrite a file at the same length and the same mtime during the decode: nothing is saved.

## Security and network (8: 8 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [ ] 509. A new start lets an unchecked process take the foreground (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:160`-`:163`: `AllowSetForegroundWindow(pid)` runs with the record's pid before `ask` checks the proof; after a crash Windows may have reused the pid for another program, which then gets the right to take the focus at each double-click.

**Fix:** call it only after `ask` returned true. **Test:** none (a Windows call; code review).

### - [x] 677. The download's size cap doesn't stop a stream without a length on curl before 8.4 (Low)

- **Status:** Fixed
- **Fixed:** 0.36.51: the converter's download is followed by `follow_fetch` (src/converter.rs), which stops curl and fails with "The download was larger than the published size ... nothing was installed" once the file passes the build's pinned size, so a stream without a length (which curl before 8.4 doesn't cap) can't write on until the time limit; the part downloaded is removed by its `TempFile`. `ffmpeg::fetch_args` passes the pinned size as `--max-filesize` (1 GB when it isn't known). Test: `issue677_a_download_past_its_pinned_size_is_stopped` (src/converter.rs) runs `download_with` with a stand-in fetch process that writes 64 KB on every poll (no program started): stopped after at most 3 chunks, the fetch killed, the part removed, nothing installed; one within its size is followed to its end. `issue384_downloads_have_size_and_time_limits` checks the cap is the pinned size and 1 GB for an unknown size; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the size stop removed from `follow_fetch` the #677 test fails at "stopped for its size" (the whole stream arrived and only the checksum refused it); with `fetch_args` back to a fixed 1 GB the #384 test fails at "capped at the pinned size"; with the fix both pass.
- **Fixed:** 0.36.51: the converter's download loop is now `follow_fetch` (src/converter.rs), which stops the fetch (kill, then wait) once the file passes the build's pinned size and returns "The download was larger than the published size ... nothing was installed"; the half-download is removed by its temporary file. curl's `--max-filesize` is the pinned size (1 GB when unknown; `ffmpeg::fetch_args`). `follow_fetch` takes a `FetchProcess` (curl's `Child` for real), so the test starts no program. Test: `issue677_a_download_past_its_pinned_size_is_stopped` (src/converter.rs): through `download_with`, a stand-in that writes 64 KB per poll against a pinned 100 000 bytes is stopped within 3 chunks, killed, its file removed and nothing installed; one within its size is followed to its end. `issue384_downloads_have_size_and_time_limits` checks the cap is the pinned size; its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the size stop taken out of `follow_fetch` the test fails at "stopped for its size" (the stream ran to its end and failed the checksum instead); with `fetch_args` back at a fixed 1 GB, #384's test fails at "capped at the pinned size"; with the fix both pass.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:443`: on curl older than 8.4 (Ubuntu 22.04 has 7.81, Debian 12 7.88) `--max-filesize` acts only when the server announces a length. The loop reads the file's size every 150 ms and knows the pinned size but never stops at it; a chunked redirect target can write until the hour is up.

**Fix:** Kill curl once the file passes `b.size`, and pass `--max-filesize` as the pinned size. **Test:** A fake fetch that writes past the pinned size is stopped and nothing is installed.

### - [x] 510. A decoder probed for its version can fill memory (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.13: The version probe's reader stops at 64 KB (`ffmpeg::read_capped`, `VERSION_OUTPUT_CAP`), dropping the pipe. Test: `issue510_version_output_is_read_up_to_a_cap` (an endless in-memory reader; with the cap undone it never ends)
- **Note:** earlier check, 2026-12-16: mutation: `read_capped` without its cap → `issue510_version_output_is_read_up_to_a_cap` never ends (killed after 30 s)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `VERSION_OUTPUT_CAP` -> `usize::MAX`: the test calls `read_capped` only
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

### - [ ] 767. A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #506
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:297`: `serve_with` checks `closing` once before answering "ok" and sending; `forget()` sets it only from `on_exit` (`layout.rs:229`), after the last frame drained `open_requests`. A request arriving between that drain and `on_exit`, or one past the check just before the flag is set, gets "ok" into a receiver nobody reads.

**Fix:** Check and send under one lock `forget` also takes, and set the flag when closing is decided (the close request); or drain `open_requests` after setting it and name what was left. **Test:** set closing between check and send (a hook): the request is answered "no".

### - [ ] 768. When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #346
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:567`: `console::capture_error_output()` (line 488) already points stderr at an in-app pipe; `attach_parent_console()` afterwards doesn't point it back, the pipe's reader copies only to the original stderr (none for an Explorer start), and `main` returns at once. Case: a broken GPU driver, a double-click handed song.wav over meanwhile: the file is lost without a word.

**Fix:** Tell the person without stderr (a native message box on Windows, a log file), or write to the saved original handle and flush before returning; name this start's own files too. **Test:** the message is built by a function the failure path calls and reaches the chosen sink (by reading if no sink is testable).

### - [ ] 769. 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #757
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/sysinfo.rs:87`: the limit is per folder (4) and 16 in all, but a hung share is one volume with many folders: after \\nas\a..d collect 4 each, `room()` refuses every folder, C:\ included, and 16 threads stay blocked forever (the cap grew from 4).

**Fix:** Key the limit by volume (drive or share root), and keep room for folders on volumes with no hung question. **Test:** four folders of one hung share, then a local folder: the local folder is asked and shown.

### - [ ] 773. Relink Media's Browse and Search can still start in a folder on a server the session names (the rest of #515) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); the rest of #515 (pre-existing)
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/relink.rs:636`: only Locate checks `library::foreign_share`; `relink_start` falls through to the offline files' expected folders when the library root and the session folder are bare roots, and Browse runs `is_dir()` on it and Search scans it. Case: a session saved at a drive or share root with an offline clip on \\attacker\share\a: Browse connects there and Windows sends the person's credentials.

**Fix:** Filter the candidate folders through `foreign_share` before `relink_start`, and check it before the `is_dir()` and the search. **Test:** such a session: the relink start is not the foreign folder and nothing touches it.

## MCP (0)

## Files: open, import, export (11: 3 Medium, 8 Low)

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

### - [x] 692. A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.54: `Pictures::next_frame` (src/movie.rs) counts packets in a row that decode without giving a picture (`dry`, reset by a picture and by `seek_index`) and stops after `MAX_DRY` (256), so the probe and the thumbnails no longer read a whole track of frames never shown. A failed decode still counts as an error (64 in a row stop, as before). Cancel is not checked inside `next_frame`: the 256-packet stop bounds the loop instead. Test: `issue692_packets_without_pictures_are_given_up` (src/movie.rs): a stand-in decoder that takes every packet and gives no picture (test-only `Dec::Never`), with the limit at 8 for the test's thread: `next_frame` gives up after at most 10 of the fixture's 50 packets; a real H.264 track still gives every picture.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the counter never counting (the old behaviour) the test fails at "given up after 8 packets without a picture, not at the end: 50 of 50 read"; with the fix it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:665` (`next_frame`) sets `errors = 0` on every Ok, including an Ok with no picture, so the 64-error stop never comes. `probe` (`video.rs:291`-`:294`, no cancel) then reads the whole track, and the over-90 s thumbnail path (`:384`-`:395`) reads from every key frame to the end. Example: a WebM of 100,000 VP9 frames all with show_frame=0.

**Fix:** Also stop after N packets (say 256) without a picture, and check `cancel` inside the loop. **Test:** A stand-in decoder that never yields a frame: `next_frame` gives up after N packets.

### - [x] 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** the code change came with #688 (0.36.4): the stopped-playhead seeker (`FrameSeeker`) takes its movie from `video::shared_movie`, keyed by (path, size, modification time), so a video re-rendered in place is opened anew with its own index; the `OpenMovie` cache by path the issue names is gone. 0.36.53 adds the check at the seeker itself. Test: `issue694_the_seeker_reads_a_video_rerendered_in_place` (src/video.rs): a seeker shows a frame of clip.mp4 (H.264), the file is replaced in place by another render (AV1, another size), asked again: the frame equals the new file's own decode, not the old one's. A same-size rewrite within one time tick is still taken for the old file (as #766 was for overviews).
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `shared_movie` keyed by the path alone (the bug as reported) the test fails at "the new render's frame, from its own index"; with the code as it is it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:764` (`OpenMovie`) keeps its cached movie whenever the path is the same, so the seeker keeps the old sample table: a shorter file gives no sharp frame, a longer one wrong pictures.

**Fix:** Key the cache on (path, length, modified time), or clear it when an import of that path starts. **Test:** A seeker asked for a path whose length changed reopens it.

### - [x] 695. Convert Preview to Rec.709 before a video's sound has arrived loses the sound (Low)

- **Status:** Fixed
- **Fixed:** 0.36.52: `convert_video_color` (src/extras.rs) restarts the import pictures-only only when the video's sound is open (`file_at` finds it and it isn't an Offline placeholder); before the sound has arrived it restarts the whole import with the colour conversion, so the sound is decoded and added (the Info handler keeps the converted preview). Test: `issue695_converting_the_preview_early_keeps_the_sound` (src/tests_review.rs): an import started, its size known and its sound not yet, `video.convert_color` run: the sound arrives labelled "Video" and the converted pictures come; run again with the sound open: no second copy and the converted pictures again.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with Convert always pictures-only (the old code) the test fails at "the sound arrived"; with the fix it passes. Always restarting the whole import also passes (the second case can't tell it apart: the sound already open is only selected again, at the cost of a second decode).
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

### - [x] 770. A Revert to Saved that lands after a Save marks the old audio as saved, and the next Save overwrites the edits on disk (Medium)

- **Status:** Fixed
- **Fixed:** 0.36.47: Revert to Saved now keeps a snapshot of the file's state when it starts (edit version, saved point, path, markers, save format) in `RevertJob` (src/extras.rs); `poll_revert` (src/filecmds.rs) drops the read result with the status "Revert to Saved was dropped: the file was edited meanwhile" when any of them changed, so a Save or Save As made during the read is never marked as the old audio. Test: `issue412_revert_brings_back_the_sample_type` (src/tests_review.rs) gained a case that saves while the revert reads and checks the saved edit stays, the file is not dirty and the status says dropped; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the saved-point and path compare taken out of `poll_revert` the test fails at "the saved edit is what the file shows"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); brought in by #412's fix (0.36.44)

`src/filecmds.rs:811`: `poll_revert` checks only `f.version`; Save and Save As change neither the version nor anything else it compares, so a revert read before the save pushes the old audio and sets `saved_pos = hist_pos`. Case: edit a long file, Revert, Ctrl+S while it decodes (or an MCP file.save right after file.revert): the editor shows the pre-edit audio as saved while the disk holds the edits; no prompt on close, and the next edit plus Save writes the old audio over them.

**Fix:** Put the path and `saved_pos` (or a save counter) in `RevertJob` and drop the result if either changed, or refuse Save/Save As while `revert_job` is set. **Test:** start a revert, save, then let the revert land: the edits stay and are not marked as the old state.

### - [x] 771. Markers or the save format changed while a revert reads are thrown away without a word (Medium)

- **Status:** Fixed
- **Fixed:** 0.36.47: the revert snapshot also holds the markers and the save format (bits, float); when either changed during the read, the result is dropped and the status line says so ("Revert to Saved was dropped: the file was edited meanwhile") instead of throwing the change away quietly. Test: `issue412_revert_brings_back_the_sample_type` gained a case that adds a marker while the revert reads and checks the marker stays, the edit stays and the status says dropped.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the markers compare taken out of `poll_revert` the test fails at "the marker added meanwhile stays"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); brought in by #412's fix (0.36.44)

`src/filecmds.rs:819`: only data changes bump `f.version`; `add_marker`, marker edits and `choose_format` don't, so `poll_revert` overwrites `f.markers` and `bits`/`float` and says "Reverted to the saved file".

**Fix:** Snapshot the markers and (bits, float) when the revert starts and drop the result with the "edited meanwhile" message if they differ. **Test:** start a revert, add a marker: when the audio arrives the marker is kept and the revert dropped with a message.

## Effects and plug-ins (2: 2 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Status:** Fixed in part, see #737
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

### - [ ] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Re-checked:** 2026-12-17, still present (`panel_menu` items are not commands) (high review of part 6)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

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

### - [ ] 772. Stop or closing Generate Speech still lets the preview being made play (the rest of #755) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); the rest of #755
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/extras.rs:1112`: `speech_preview_stop` drops only the waiting previews; a running job with `speech_then == 1` finishes and `speech_poll` plays it.

**Fix:** In `speech_preview_stop`, set a running preview's action to cache-only. **Test:** Preview, Stop during synthesis, let the job finish: nothing plays.

### - [ ] 774. Going back to a folder before its new listing arrives (or after one failed) shows it as empty in the Media Browser (the rest of #431) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 6); the rest of #431
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/panels.rs:704`: a new listing empties `media_entries` but leaves `media_loaded` on the old folder; back on that folder (`media_loaded == dir`) nothing is listed again and the empty list shows "No folders or audio files here." Case: A listed, open unreadable subfolder B, click Up: A looks empty.

**Fix:** Clear `media_loaded` wherever `media_entries` is cleared (and in the Err branch), or keep the old entries until the answer comes. **Test:** list A, open a failing B, go Up: A is listed again.

### - [ ] 775. #479's name cache clones the whole map on every lookup, costing more than the layouts it saves (the rest of #479) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 6); the rest of #479
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/ui_multi.rs:906`: `get_temp::<FitCache>` clones the value (a HashMap of up to 512 Strings) on every `fit_end` call, for every clip header, every repaint; egui already caches galleys.

**Fix:** Look up inside `data_mut(|d| d.get_temp_mut_or_default::<FitCache>(id).0.get(&key).cloned())`, or keep the map behind an `Arc<Mutex<..>>`. **Test:** a count of map clones (test hook) stays 0 over repaints with a full cache.

## Tests and startup (17: 2 Medium, 15 Low)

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

### - [x] 753. #409's test never checks the same file under another spelling (disk identity) (Low)

- **Status:** Fixed in part, see #764
- **Fixed:** 2026-12-20, 0.36.31: the #409 test also exports onto the source under other spellings (a "." step; other letter case on Windows) and reads another output's half-written file under such a spelling, and checks the file being read (not only the source) is untouched. The `same_file` calls in `export_reads_its_target` can't be shown by a test: by rule P2 (docs/PATHS-AND-RECENT.md) `same_file` only says yes where `same_path` already does (a different normalized text, hard links included, is another file). Test: `video::tests::issue409_an_export_over_its_source_is_refused` (its checks kept)
- **Note:** 2026-12-20: the fixer's own check, not a validation: mutation: a plain text compare (`video == out || video == partial`) → the test fails (the export over ".\\Take.mp4" runs); removing only the `same_file` calls changes nothing a test can see, as written above
- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)
- **Note:** 2026-12-21, validation (the review session) at `dd9f8b5c`: with the `same_file` calls removed from `export_reads_its_target`, both #409 tests still pass (other spellings are caught by `same_path` on Windows); the rest is #764

`src/video.rs:1477`: `issue409_an_export_over_its_source_is_refused` uses identical path strings only, so removing `same_file(video, out) || same_file(video, &partial)` from `export_reads_its_target` passes; docs/PATHS-AND-RECENT.md asks for disk identity on writes. Its second case also checks `video` instead of the half-written file.

**Fix/Test:** add the output as the same file under another spelling (a `.\\` prefix, other case on Windows, a hard link) and check the source in each case; fails with the `same_file` calls removed.

### - [x] 764. No test reaches `export_reads_its_target`'s disk-identity check (the rest of #753) (Low)

- **Status:** Fixed
- **Fixed:** 0.36.50: the new test showed a real gap: `same_file` answers "different" for two different spellings before it looks at the disk (rule P2), so the export's own check never caught a hard link. `video::export_reads_its_target` now follows the write-guard rule of docs/PATHS-AND-RECENT.md: P2, then the disk identity (`library::file_id`) of the target and of its half-written file against the source video's (src/video.rs; the rule's text names this check now). Test: `issue409_an_export_over_its_source_is_refused` (src/video.rs) gained two cases, an output that is a hard link of the source and an output whose half-written name is a hard link of the source: both refused with the source untouched; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: the new cases failed on the code as it was ("refused: ()"); with the identity compare removed, or only the target's, the test fails at "refused"; with only the half-written file's removed, the export wrote through the link and the source changed ("Take.mp4 changed since it was opened"). Removing the `same_file` calls alone no longer fails: for files that exist, the identity compare covers them.
- **Found:** 2026-12-21, validation of the builder's cycle-2 fixes in a copy of main at `dd9f8b5c`

`src/video.rs:594`: removing `same_file(video, out) || same_file(video, &partial)` leaves `issue409_an_export_never_writes_over_its_source` and `issue409_an_export_over_its_source_is_refused` green: the other spellings the test uses (a `.` step, other letter case) are already caught by `same_path` on Windows.

**Fix/Test:** add an output that is the same file only by disk identity (a hard link, or a junction/symlinked folder) and check it is refused; fails with the `same_file` calls removed.

### - [ ] 776. #440's relink race test can still check before the older import lands (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #440
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/tests_rules.rs:831`: `ImportQueue::pending` is keyed by file id; `relink_file` overwrites the entry of the older import and `drain()` removes it on the first event for that id, so if the relink answers first `imports.is_empty()` is already true and the asserts run before the stale import lands; removing the guard in `tick_imports` can pass again.

**Fix:** Wait on something only the older import's event changes (a per-path counter or a drained-event count for the id, expect 2). **Test:** with the guard removed the test fails every run.

### - [ ] 777. `take_built_for` allocates and makes the zero-allocation tests fail at random (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #623
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dsp.rs:4741`: it pushes other instances' answers into a new `others` Vec and extends `KEPT` (allocations), and the cfg(test) drain added to the real `take_built` frees KEPT's buffer on every `ChainCache::take_built`: `item295_rebuilt_list_effects_allocate_nothing` and counted renders (`tests_review.rs:3651`) can see an allocation from another test's leftover answer.

**Fix:** Send other instances' answers to `drop_later` again, or use a preallocated buffer, and keep the drain out of the production path and counted regions. **Test:** item295 passes 50 runs after a Harness test leaves an answer queued.

### - [x] 778. #749's and #593's tests can lose their builder answers to another thread's ChainCache, and #749's first phase depends on 200 calls within 500 ms (Low)

- **Status:** Fixed
- **Fixed:** 0.36.49: the rebuild tests (#593, #749, #765) send their requests to an effect builder of their own thread (`dsp::use_own_builder`, test-only; `effect_builder()` returns it on that thread), so another thread's `ChainCache::take_built` can't take their answers; #749's first part is measured against a test-only limit of 60 s (`dsp::LOST_AFTER_TEST`, read through `lost_after()`), so a pause of the test's thread can't pass it. The tests now run beside an `AnswerThief` thread that takes and drops their instance's answers from the shared queue, and #749's 200-call loop holds a 600 ms pause; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `use_own_builder` doing nothing, #749 fails at "the late answer is taken" and #765 at "(the answer came, and was lost)"; with the test limit ignored, #749 fails at "call 100: not asked again while the answer is only late". With the fix: the three tests passed 50 runs beside `issue412_revert_brings_back_the_sample_type` and 50 beside `played_automation_stays_in_its_range` (4 test threads), 0 failures.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the tests of #749 (0.36.29)

`src/tests_review.rs:5863`: only `take_built_for` callers keep other instances' answers; a Harness frame on another thread takes and drops them through `ChainCache::take_built`, so `take_all` returns (0,0); and a preemption over `LOST_AFTER` during the 200-call loop fails "not asked again while the answer is only late".

**Fix:** A private builder queue for these tests (or ChainCache keeping answers for uids it doesn't own), and phase one measured against a test-only longer limit. **Test:** both pass 50 runs beside a Harness test on another thread.

### - [ ] 779. item181 sets AUDIOCRAFT_WRITE_GOLDEN, which the golden tests on other threads read (the rest of #467) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #467
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/tests_app.rs:642`: EnvGuard's lock only serializes guards; `item181_golden_switch_names_its_file` (`tests_review.rs:3042`) sets `AUDIOCRAFT_WRITE_GOLDEN=dsp`, and `builtin_effects_match_their_golden_output` on another thread then rewrites the checked-in golden file instead of comparing, hiding a regression.

**Fix:** Test `writes_golden` through a function taking the value, so item181 touches no environment. **Test:** item181 no longer sets the variable (read).

### - [ ] 780. The test-folder sweep keeps another run's folder whose name contains this run's process id (the rest of #466) (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #466
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/tests_review.rs:2250` / `src/prefs.rs:697`: the own-run check is `!name.contains(me)`; with pid 40000 every `...-4000000001` folder is kept and `issue466_left_test_folders_are_swept` fails; a real run also never sweeps a folder whose id contains its own (pid 4000 keeps `...-14000`).

**Fix:** Compare the trailing `-<pid>`/`_<pid>` part for equality, and use test ids that can't collide. **Test:** the sweep with me = 40000 removes `x-4000000001` and keeps `x-40000`.

## Build and release (1: 1 Low)

### - [ ] 726. The packaging scripts still write packages into the project's dist/ folder (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))

`scripts/build-linux-cross.py:32`, `scripts/build-windows-installer.py:27`: CLAUDE.md says only `target/` may hold build output in the project folder and other builds go to `../AudioCraft-build/`; build-files.txt calls dist/ build output. Whether a finished package counts is a reading of the rule.

**Fix:** Write packages under target/ or ../AudioCraft-build/, and update the CI upload paths. **Test:** None (a read of the scripts).

## CI (2: 2 Low)

### - [x] 583. The cut fix list points to an artifact that holds the same cut list (Low)

- **Status:** Fixed
- **Fixed:** 0.36.55: `.github/review-report.py` takes a third argument, a file it writes the whole uncut list to; the Review workflow passes `review-report-full.md` and uploads it with `review-report.md` as the `review-report` artifact, and the cut note names that file. In the cut list a lint's heading is added only together with an item under it that fits, so no empty sections are left after the cut.
- **Note:** 2026-12-21: the fixer's own check, not a validation: no CI test (as the issue says). Checked locally with 455 made-up findings of three kinds: the script before the change printed an empty `clippy::too_many_lines` section and pointed at the artifact holding the same cut list; after it the cut list has no empty section, ends "... and 282 more (full list in the run's `review-report` artifact, `full.md`)", and the full file holds all 455 items under all three headings.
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

## Code quality (1: 1 Low)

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
