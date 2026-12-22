# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-22: 51 open issues** (0 High, 9 Medium, 42 Low; 31 open, 11 fixed in part, 9 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 765 | Audio engine | Medium | From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) | Fixed in part | 2026-12-21 | 2026-12-21 |
| 766 | Audio engine | Low | #653's stamp (size, modification time) misses a same-size rewrite within one time tick | Fixed in part | 2026-12-21 | 2026-12-21 |
| 781 | Audio engine | Medium | A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again | Open | 2026-12-21 |  |
| 783 | Audio engine | Low | #766's stamp hashes only the file's first and last 64 KB, so a same-length rewrite of the middle within one time tick still saves the old overview | Open | 2026-12-21 |  |
| 796 | Audio engine | Medium | With several input devices at small buffers, a block is lost when their callbacks wait on each other for the engine lock | Fixed | 2026-12-21 | 2026-12-22 |
| 797 | Audio engine | Low | Extra input devices drift against the main one: their clocks are not followed, only cut or padded at the end | Fixed | 2026-12-21 | 2026-12-22 |
| 798 | Audio engine | Low | Near the memory limit a take turns into silence with no warning until Stop, and the join at Stop asks for memory unchecked | Fixed | 2026-12-21 | 2026-12-22 |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed | 2026-12-21 | 2026-12-22 |
| 800 | Audio engine | Medium | Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always | Fixed | 2026-12-21 | 2026-12-22 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 767 | Security and network | Low | A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) | Fixed in part | 2026-12-21 | 2026-12-21 |
| 768 | Security and network | Low | When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) | Fixed in part | 2026-12-21 | 2026-12-21 |
| 769 | Security and network | Low | 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) | Fixed in part | 2026-12-21 | 2026-12-21 |
| 786 | Security and network | Low | On Linux, #769's volume key groups folders under one root, so a hung NFS mount still blanks a local folder | Open | 2026-12-21 |  |
| 787 | Security and network | Low | Files told "ok" at close are lost without a word when the new start can't be spawned | Open | 2026-12-21 |  |
| 788 | Security and network | Low | The new start at close inherits the old program's stdio, so an early message can panic it | Open | 2026-12-21 |  |
| 789 | Security and network | Low | Any event-loop error is reported as "could not open its window", listing the start's own files as not opened | Open | 2026-12-21 |  |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Fixed in part | 2026-12-14 | 2026-12-21 |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Fixed in part | 2026-12-14 | 2026-12-21 |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Fixed in part | 2026-12-14 | 2026-12-21 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 782 | Files: open, import, export | Low | Convert Preview after Save As (or closing) the video's sound imports the sound a second time | Open | 2026-12-21 |  |
| 784 | Files: open, import, export | Low | A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker | Open | 2026-12-21 |  |
| 790 | Files: open, import, export | Low | A video's sound can come from another track than the one #701's order picks, or be cut short | Open | 2026-12-21 |  |
| 804 | Files: open, import, export | Medium | A 1080p DNxHR video plays at about 16 frames a second: the picture falls 1-2 seconds behind the sound and never catches up | Fixed | 2026-12-21 | 2026-12-22 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 801 | Effects and plug-ins | Medium | Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding | Fixed | 2026-12-21 | 2026-12-22 |
| 802 | Effects and plug-ins | Low | An automation lane that can't be applied is skipped without a word | Fixed | 2026-12-21 | 2026-12-22 |
| 805 | Effects and plug-ins | Low | Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms | Open | 2026-12-22 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Fixed in part | 2026-12-08 | 2026-12-21 |
| 791 | Interface | Low | Clicking tab B in a group A|B makes A the current panel, so Close and Float Panel act on A | Open | 2026-12-21 |  |
| 792 | Interface | Low | After Close Panel (or a workspace switch or Reset) the panel commands bring the closed panel back | Open | 2026-12-21 |  |
| 793 | Interface | Low | Maximize (`) can never reach the editor again once a panel was clicked | Open | 2026-12-21 |  |
| 794 | Interface | Low | panel.move_next with no current panel or no other group says "Unknown command" | Open | 2026-12-21 |  |
| 803 | Interface | Medium | Undo doesn't restore an effect setting changed in a file's Rack Effect window | Fixed | 2026-12-21 | 2026-12-22 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 785 | Tests and startup | Low | #767's test `a_close_during_a_hand_over_answers_no` races | Open | 2026-12-21 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (10: 5 Medium, 5 Low)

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

### - [x] 796. With several input devices at small buffers, a block is lost when their callbacks wait on each other for the engine lock (Medium)

- **Status:** Fixed
- **Fixed:** 0.37.1: each input device's callback has a ring of its own (`InputState`, made with the stream: half a second, at most 16 MB): a block that finds the engine's lock held (another device's callback, the render, the interface) is kept there in order and goes into the take, before the next block, by the next callback that has the lock; only what finds no room in the ring is owed as silence, as before (src/engine.rs `lock_for_input`). Tests: `an_input_block_never_waits_long_and_the_take_keeps_its_timing` (a block that missed the lock is kept, not owed) and `blocks_missed_before_record_never_start_the_take_with_silence` (with the ring small and large), src/engine.rs; `stress::tests::part_a_short` (a hold within the ring loses nothing). Stress re-run (2026-12-22): A3 three devices at 64-frame buffers: device 0 all 1,920,000 frames exact, no overrun (in 0.37.0 a block was lost about once in four takes); A2 the interface holding the lock 205 ms (within the ring): 122,880,000 samples bit-exact; past the ring (783 ms) the loss is silent in place and reported, as before.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the ring switched off (every missed block owed), the engine test fails at "kept, not owed" and `part_a_short` at "a short hold costs nothing"; with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/engine.rs` (`lock_for_input`, `input_wait`): every input device's callback takes the one engine lock and waits at most three quarters of its own block (250 µs at 64 frames, 192 kHz) before giving the block up (written as silence, the take marked as having lost input). With three devices (32 + 16 + 16 channels at 192 kHz, 64-frame buffers) the others' callbacks held the lock long enough: one device's block waited 381 µs and was lost, about once in four 10-second takes (case A3; in one full run the main device lost samples instead). In another full run, with Ableton Live running on the same computer, a callback holding the lock was held up for 8 to 15 ms and all three devices lost blocks at once (about 3,000 frames on the main device): any holder's delay costs every device. (The simulated devices' threads run at normal priority; a driver's run raised, so a real system sees this less often.) The loss is reported at Stop, but the take has holes on those channels.

**Reproduce:** `audiocraft --stress OUT`, row "A3 three devices": "NOT all of its … frames exact (… silence …); overrun reported: true" (run it a few times).

**Fix:** Let input devices not wait on one another: each device's samples into a lock-free ring of its own that the take drains, or a lock per input device for the take's channels, so only the interface's long holds can cost input. **Test:** three simulated devices at 32-frame buffers for 60 s: every channel bit-exact.

### - [x] 797. Extra input devices drift against the main one: their clocks are not followed, only cut or padded at the end (Low)

- **Status:** Fixed
- **Fixed:** 0.37.1: each input device's frame count is fitted against the time its blocks arrive (`ClockFit` in `RecBuf`, noted in `lock_for_input` when the lock is had: Welford sums, nothing stored or allocated; of each 0.1 s of blocks only the least late one counts, since a block can arrive late but never early). At Stop `follow_clocks` takes each extra device's rate against the main device's (the ratio of the fits) and, when its drift over the take is clear of the fit's scatter and more than 2 frames, resamples its channels to the main clock (4-point Catmull-Rom, src/engine.rs). The stress test's simulated devices now pace each block from the exact rate (a period rounded to whole nanoseconds ran them 1-2 ppm off their stated clock). Tests: `a_device_clock_fit_ignores_late_blocks` (src/engine.rs: 10 s at +100 ppm with a burst of late blocks: within 0.05 ppm) and `stress::tests::part_a_short` (a device 5000 ppm fast: every sample within a sample of its own time, the end too). Stress re-run: A3 at +100 / -100 ppm for 10 s: all 30,715,760 and 30,715,728 samples of the extra devices within a sample of their own time, 0 frames off at the end (it was 192 frames, 360 ms an hour).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with `follow_clocks` not called at Stop, `part_a_short` fails ("followed: 1794 of 95896, the end 240 frames off"); with every block fitted (no window minimum), `a_device_clock_fit_ignores_late_blocks` fails (19.8 ppm off); with the fix both pass, and three full-size A3 runs gave 0 frames off.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/engine.rs` (`even_out`, `stop_recording`): an extra input device's channels are taken sample by sample as it delivers them and, at Stop, cut or padded with silence to the main device's length. Nothing follows its clock, so a device 100 ppm fast or slow (common between two interfaces without word clock) drifts 360 ms an hour against the main device's channels, and the drift grows through the take (case A3: 192 frames in 10 s at ±100 ppm; each channel is exact against its own device).

**Reproduce:** `audiocraft --stress OUT`, rows "A3 three devices" (192 frames cut and padded) and "A3 clock drift between devices".

**Fix:** Resample each extra device's channels to the main device's clock (measure its rate against the main device's over the take and correct continuously), or at least say in Preferences > Audio Hardware that extra devices must share a clock (word clock), and show the measured drift after a take. **Test:** a simulated extra device at +100 ppm for 60 s: its channels line up with the main device's within a sample at the end.

### - [x] 798. Near the memory limit a take turns into silence with no warning until Stop, and the join at Stop asks for memory unchecked (Low)

- **Status:** Fixed
- **Fixed:** 0.37.1: while recording, the status bar shows how long the free memory still lets the take go on ("12 minutes left (memory)", asked once a second: free memory less 256 MB and the join's one channel, at the take's channels and rate); at 5 minutes left the person is told once; below 15 seconds, or when the take's chunks can't be had at all, the take stops and is kept, with a message (src/app.rs `watch_recording_memory`, src/layout.rs). At Stop `RecBuf::take` asks for each channel's memory with `try_reserve_exact` and gives the take back unjoined when it fails (`Unjoined`); the app then writes it from its chunks to the recordings folder as a 32-bit float WAV (RF64 past 4 GB) and says where (src/engine.rs, src/app.rs `keep_unjoined_take`). Tests: `issue798_a_take_near_the_memory_limit_is_warned_then_stopped_and_kept` and `issue798_a_take_too_large_to_join_is_saved_to_a_file` (src/tests_review.rs; free memory and a refused join set per thread). Stress re-run: A4 64 channels at 192 kHz, 2.76 GB a minute, about 13 minutes with 38.4 GB free; the row is now information (the warning, the stop and the checked join are in place).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the memory watch not called, the first test fails ("the minutes left are known"); with `finish_recording` using the unchecked stop, the second fails ("the person is told where the take went"); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/engine.rs` (`RecBuf::chunk`, `RecBuf::take`), `src/app.rs` (`finish_recording`): 64 channels at 192 kHz take 2.76 GB a minute (measured; the copy at Stop adds about 6 %), so this computer (about 37 GB free) records about 12 minutes. As the memory runs out, the chunks that can't be had are written as silence (try_reserve) and the loss is only said after Stop (`rec_overrun`): the person records on into silence without knowing. At Stop each channel's block is asked for with `Vec::with_capacity` (no check), so with too little left the program ends instead of keeping the take.

**Reproduce:** `audiocraft --stress OUT`, rows "A4 long take", "A4 the copy at Stop" and "A4 how long this computer can record".

**Fix:** While recording, show the minutes left at the free memory (status bar), warn well before it runs out, and stop the take cleanly when the pool can't be refilled; at Stop use `try_reserve_exact` per channel and keep the chunks as they are (or save them) when it fails. **Test:** a take with the free memory reported as nearly none: a warning while recording, and Stop keeps what was recorded.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed
- **Fixed:** 0.37.1: live playback renders tracks on a pool of real-time workers (`LivePool` in src/session.rs: logical processors - 1, at most 15, started once on the interface thread with the chain cache; raised priority, spin then park; the audio thread takes tracks too and waits for the last; nothing started or allocated per block). Tracks with a hosted plug-in, or clips with effects of their own, stay on the audio thread. Frees from the audio thread now go to a dropper thread with a queue of its own (4096 slots): they shared the builder's queue, which 64 tracks' rebuild requests kept full, so each replaced processor was freed on the audio thread. Tests: `issue799_live_tracks_render_on_the_pool_and_sound_the_same` (the workers render tracks, the sound is the same as on one thread) and `issue799_frees_never_wait_behind_a_full_build_queue` (src/tests_review.rs). Stress re-run: B2 64 tracks x 10 effects at 192 kHz: mean 1.29 ms of a 2.67 ms block (it was 9.6 ms), real-time headroom 2.06x (about 132 such tracks fit; it was 0.28x, about 18), 0 allocations on the audio thread (it was 13,618). 23 of 750 blocks are still over the deadline: every 32nd, where the session's Convolution Reverbs all transform their long partition at once (#805).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the pool switched off, the first test fails ("the pool's workers rendered tracks: 0"; 20 runs with 4 threads passed with it on); with frees put back into the build queue's place (freed here when it is full), the second fails (4 frees on the audio thread); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/session.rs` (`ChainCache::parallel`, `render_mix`): offline renders (export, mixdown) spread the tracks over the cores, but live playback renders every track and its effects on the audio thread alone. A 192 kHz session of 64 tracks, each with ten built-in effects and two lanes moving, took 9.6 ms on average (27 ms at the 99.9th percentile) per 512-frame block of 2.67 ms: 0.28 of real time, so about 18 such tracks fit on this 32-thread computer and the rest glitches. Pre-rendering helps only tracks whose sound doesn't change (no lanes moving).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz".

**Fix:** Render independent tracks on a small pool of real-time worker threads started with the output (no thread started or allocation made per block), joining before the master; keep the master and sends on the audio thread. **Test:** the B2 session at 192 kHz renders each block within its deadline on a computer with 8 or more cores.

### - [x] 800. Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always (Medium)

- **Status:** Fixed
- **Fixed:** 0.37.1: a live chain has one rebuild request out at a time for any effect (`Chain::request_rebuild`: a lane moving each block asked for a processor a block, the builder fell behind and what its queue could not take was freed on the audio thread); the FFT Filter's new processor swaps its impulse response into the playing one (`Fir::retune_mut`) instead of replacing it; Automatic Phase Correction keeps its processor when only its settings move (`retune`) and makes its history at full length in `prepare` (src/dsp.rs, src/fx2.rs, src/fx3.rs). Together with #799's dropper. Test: `issue800_live_effects_with_moving_lanes_allocate_nothing` (src/tests_review.rs: every built-in effect alone on a track with lanes on four settings, 100 blocks after a warm-up: no allocation). Stress re-run: B2's session 0 allocations on the audio thread in 750 blocks (13,618 in 0.37.0).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the one-request-out rule removed, 9 effects allocate; with the FFT Filter swap removed, it allocates 225 times; with Phase Correction's `retune` removed, 336; with its old `prepare` length, 84; with the fix none.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/dsp.rs` (and the effects' processors): the live path is meant to allocate nothing on the audio thread (REVIEW items 22, 295). Rendering one track at 48 kHz, 512-frame blocks, after a warm-up: an FFT Filter with a lane moving allocated 108 times in 50 blocks, and Automatic Phase Correction 28 times in 50 blocks with no lane at all. In the 64-track session the audio thread allocated 13,618 times in 750 blocks.

**Reproduce:** `audiocraft --stress OUT`, row "B2 …": "… allocations on the audio thread" (any session with either effect playing).

**Fix:** Find the allocations (the FFT Filter's rebuild for a moved point, Automatic Phase Correction's per-block buffers) and keep their buffers between blocks or hand the work to the effect builder. **Test:** each built-in effect, alone on a track with a lane on each setting, renders 100 blocks with no allocation after the first few.

## Security and network (8: 8 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [x] 767. A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) (Low)

- **Status:** Fixed in part, see #785, #787, #788
- **Fixed:** 0.36.61: the listener's closing flag is a `Closing` (src/instance.rs) behind a lock: a connection checks it and writes "ok" and queues the files under that lock, and `forget` sets it under the same lock, so a hand-over either lands before the flag or is told "no". `on_exit` (src/layout.rs), right after `forget`, takes what is still queued (`taken_after_close`: told "ok" after the last frame looked) and opens it in a new AudioCraft start (`open_in_new_start`, never in tests), which is what the sending start would have done with "no". Test: `instance::tests::a_close_during_a_hand_over_answers_no`: with a test hook setting the flag just before the connection answers (where it was read before), the request is told no and nothing is queued; an answered one no frame took is what `taken_after_close` gives. `a_closing_listener_takes_no_files` kept with the new flag type.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the flag read before the hook and the answer given without its lock (the old order), the test fails at "closed during the answer: told no"; with the fix it passes. The new start in `on_exit` is not run by a test (it starts a program): by reading.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #506
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: the old flag order fails the test; holding the lock across the write and send is not tested, and the new start in `on_exit` has rests: #785, #787, #788
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:297`: `serve_with` checks `closing` once before answering "ok" and sending; `forget()` sets it only from `on_exit` (`layout.rs:229`), after the last frame drained `open_requests`. A request arriving between that drain and `on_exit`, or one past the check just before the flag is set, gets "ok" into a receiver nobody reads.

**Fix:** Check and send under one lock `forget` also takes, and set the flag when closing is decided (the close request); or drain `open_requests` after setting it and name what was left. **Test:** set closing between check and send (a hook): the request is answered "no".

### - [x] 768. When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) (Low)

- **Status:** Fixed in part, see #789
- **Fixed:** 0.36.61: when the window can't open, `main` builds the message with `window_failed_message` (why, this start's own files and those handed over meanwhile, and what may help) and `tell_window_failed` tells it: a note `start-error.txt` in the settings folder (`write_start_note`), the terminal if one started AudioCraft, and on Windows a message box (not for `--screenshot` runs) that names the note. Test: `window_failed_tests::the_person_is_told_which_files_were_not_opened` (src/main.rs): the message names the error and both kinds of files, and the note holds it.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the handed-over files left out of the message the test fails; the failure path in `main` (the window failing to open) can't run in a test: by reading, as the issue allows.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #346
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: leaving the handed-over files out of the message fails the test (the helper; main's failure path by reading); the message is wrong for other event-loop errors: #789
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:567`: `console::capture_error_output()` (line 488) already points stderr at an in-app pipe; `attach_parent_console()` afterwards doesn't point it back, the pipe's reader copies only to the original stderr (none for an Explorer start), and `main` returns at once. Case: a broken GPU driver, a double-click handed song.wav over meanwhile: the file is lost without a word.

**Fix:** Tell the person without stderr (a native message box on Windows, a log file), or write to the saved original handle and flush before returning; name this start's own files too. **Test:** the message is built by a function the failure path calls and reaches the chosen sink (by reading if no sink is testable).

### - [x] 769. 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) (Low)

- **Status:** Fixed in part, see #786
- **Fixed:** 0.36.61: the free-space questions are counted per volume (`sysinfo::volume_of`: the drive, the server of a network path, or the root and first two folders on Unix), at most 4 for one volume and 16 in all, and a volume with none out is asked even when 16 are out. Test: `sysinfo::tests::a_hung_server_leaves_room_for_a_local_folder`: four folders of one hung server take at most four places; with three more hung servers every place is taken; a local folder is then asked and shown. #757's test kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the old per-folder count the test fails at "one server takes at most four places: 16"; without the rule for a volume with none out, at "the local folder is asked and shown"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #757
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: both halves fail the test when undone; on Linux the volume key still groups folders under one root: #786
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/sysinfo.rs:87`: the limit is per folder (4) and 16 in all, but a hung share is one volume with many folders: after \\nas\a..d collect 4 each, `room()` refuses every folder, C:\ included, and 16 threads stay blocked forever (the cap grew from 4).

**Fix:** Key the limit by volume (drive or share root), and keep room for folders on volumes with no hung question. **Test:** four folders of one hung share, then a local folder: the local folder is asked and shown.

### - [ ] 786. On Linux, #769's volume key groups folders under one root, so a hung NFS mount still blanks a local folder (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #769
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/sysinfo.rs:54`: `volume_of` keys on the root plus two folders, so `/home/me/nas` (a hung NFS mount) and `/home/me/work` share one group.

**Fix:** Key on the mount point (from `/proc/self/mountinfo`, or `st_dev`). **Test:** two folders on different mounts under one parent count as different volumes.

### - [ ] 787. Files told "ok" at close are lost without a word when the new start can't be spawned (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:569`: `open_in_new_start` ignores the `spawn()` error (e.g. a list longer than Windows' 32K command line).

**Fix:** Report the failure (start-error.txt or a message), and pass long lists another way (a file). **Test:** a spawn that fails leaves a note naming the files.

### - [ ] 788. The new start at close inherits the old program's stdio, so an early message can panic it (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:569`: the new start inherits stderr, which is the in-app console pipe that is gone at exit, so an early `eprintln!` panics.

**Fix:** Start it with `Stdio::null()` for stdin, stdout and stderr. **Test:** the spawn's command sets null stdio (by a seam).

### - [ ] 789. Any event-loop error is reported as "could not open its window", listing the start's own files as not opened (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #768
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:613`: `run_native` returns Err for any event-loop error, but the message always says the window could not open and lists the start's own files as not opened.

**Fix:** Tell the window failing to open apart from a later error, and word each. **Test:** the message for an error after the window opened.

## MCP (0)

## Files: open, import, export (8: 1 Medium, 7 Low)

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

- **Status:** Fixed in part, see #790
- **Fixed:** 0.36.63: an MP4's tracks are looked at with the enabled ones first (`movie::mp4_track_order`), both when the preview opens it (`Movie::open_mp4`) and when Export Video with Mix picks the picture to copy, which now asks `movie::mp4_picture_track` (the first picture track CraftLibs decodes in that order, else the first picture track) instead of taking the first picture track there was (src/movie.rs, src/video.rs). Test: `video::tests::issue701_the_export_copies_the_track_the_preview_shows`: an MP4 built with two picture tracks, the first holding 10 pictures and disabled (its `tkhd` flag cleared), the second all 50: the preview's track has 50 pictures, and so has the export's.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the export taking the first picture track again the test fails at "the export copies the track the preview shows"; with the enabled-first order removed, at "the preview shows the enabled track"; with the fix it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: both halves fail the test when undone; the sound is still decoded from craft-audio's own track choice: #790

`src/video.rs:605`: the export takes the first `TrackKind::Video` track, the preview the first one CraftLibs decodes (`Movie::video`); neither checks whether the track is enabled. Example: a disabled chapter-image track before the main H.264 track.

**Fix:** Copy the track the preview uses, skipping disabled tracks. **Test:** A two-video-track fixture exports the preview's track.

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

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

### - [ ] 790. A video's sound can come from another track than the one #701's order picks, or be cut short (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #701
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/movie.rs:276` orders enabled tracks first for the sound too, so `Movie.audio` can be a later enabled track; `decode_sound` (`movie.rs:499`) reads through `audio::load_limited` (craft-audio's own track choice) and caps the length by `Movie.audio`'s rate.

**Fix:** Decode the track `Movie.audio` names (or have craft-audio take that track). **Test:** a file whose enabled sound track is not the first: that track's sound, at full length.

### - [x] 804. A 1080p DNxHR video plays at about 16 frames a second: the picture falls 1-2 seconds behind the sound and never catches up (Medium)

- **Status:** Fixed
- **Fixed:** 0.37.1: the playback stream follows the playhead (`PlayStream::clock`); a picture that would show more than a frame late is skipped when a key frame lies ahead, and the decoder jumps to the key frame due once it is decoded and converted (the playhead plus running averages of both costs; `Pictures::key_before`, src/video.rs, src/movie.rs). With no key frame ahead (long-GOP H.264) the late picture is shown as before. Test: `issue804_a_slow_decoder_keeps_up_with_the_playhead` (src/video.rs: a DNxHR clip decoded 60 ms a picture at 25 fps: the picture within 100 ms of the playhead at the median after the first second; 145 ms with jumps aimed at the playhead itself). Stress re-run: C2 1080p DNxHR at normal speed 76 ms behind at the median, 135 ms at the 99th percentile (it was 1.1 s and 2.1 s), 46 pictures skipped; 2x speed 164 / 244 ms (1.5 / 3.9 s); scrubbing 272 / 675 ms (1.5 / 3.4 s); half speed 12 ms. The low-resolution H.264 clip is unchanged (12 ms). Decoding at the panel's size was not done.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with no jump, the test's lag is 1.13 s; with the jump aimed at the playhead itself, 145 ms at the median; with the fix it passes (four runs).
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/video.rs` (`PlayStream`): a 1920×1080 DNxHR LB clip at 25 fps (made by the stress test with CraftLibs' encoder) decodes slower than real time here, and the stream shows every picture in turn instead of skipping to the one due: at normal speed 97 pictures in 6 s, the picture 1.1 s behind the playhead at the median and 2.1 s at the 99th percentile (2× speed: 1.5 and 3.9 s; scrubbing: 1.5 and 3.4 s). At half speed it keeps up (13 ms). A long low-resolution H.264 clip keeps up at every speed (12 ms median), with a restart each time a scrub goes back.

**Reproduce:** `audiocraft --stress OUT`, rows "C2 high-resolution clip, playhead …".

**Fix:** When the stream falls more than a frame or two behind, skip to the picture due (decode only from the key frame before it, or drop pictures), and decode the preview at the panel's size where the codec allows (DNx, ProRes and MJPEG can decode at reduced resolution). **Test:** the 1080p DNxHR clip at normal speed: the picture within 100 ms of the playhead after the first second.

## Effects and plug-ins (4: 1 Medium, 3 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 801. Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding (Medium)

- **Status:** Fixed
- **Fixed:** 0.37.1: delay times glide (a one-pole over about 30 ms, per sample) with interpolated reads from lines made long enough for the whole range beforehand (`GlideLine`, `glide`, `read_behind` in src/dsp.rs): Delay, Echo and Analog Delay times, Chorus/Flanger depth and base delay (`ModDelay`), Studio, Full and Surround Reverb pre-delay taps; the Center Channel Extractor's level glides and its settings move without a rebuild (src/fx2.rs). Test: `stress::tests::issue801_moved_delays_glide` (each of these settings moved every block over a tone: no jump between neighbouring samples more than three times the largest the effect makes held at either end of its range). Stress re-run: B3 "clicks from settings moved each block": none of the 202 settings (in 0.37.0 Analog Delay Time 152 %, Chorus Depth 75 %, Delay Time 29 % ... of the peak). B3's measure now compares with the same effect held still, so FFT Filter points and Mastering High (flagged in 0.37.0) are not counted as clicks.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the glide made instant, the test fails for Delay, Analog Delay, Echo, Studio and Surround Reverb; with the Center Channel's `retune` removed it fails there; with ModDelay's old line resizing it fails for Chorus and Flanger; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/dsp.rs` (the delay-line effects' `set_auto` / `update`): a delay time moved by automation is taken as a new read position each block (64 frames), so the output jumps. Moved smoothly from its lowest to its highest value and back each half second over a tone, the largest jump between neighbouring samples reached (as a share of the output's peak; unchanged: 4-6 %): Analog Delay Time 152 %, Chorus Depth 75 %, Flanger Depth 65 %, Chorus/Flanger Depth 64 %, Echo Left 55 %, Analog Delay Spread 45 %, Studio Reverb Predelay 46 %, Full Reverb Predelay 40 %, Echo Right 39 %, Delay Time 29 %, FFT Filter points 24 %, Mastering High 35 %, and five more. No effect lost its state (tails ring on, #528 holds) and none gave NaN, infinite or subnormal samples.

**Reproduce:** `audiocraft --stress OUT`, row "B3 clicks from settings moved each block".

**Fix:** Glide delay times per sample toward the new value (a one-pole or a ramp over the block) with interpolated reads, as hardware delays do, and ramp other settings that change the sound abruptly. **Test:** each of these settings moved each block: no jump between neighbouring samples above twice the unchanged output's.

### - [x] 802. An automation lane that can't be applied is skipped without a word (Low)

- **Status:** Fixed
- **Fixed:** 0.37.1: `lanes::lane_problem` tells why a lane can't be applied ("setting not found", "its slot holds another effect", "its effect was removed"); the lane picker marks such lanes with the reason, and when Multitrack playback starts the status line names them ("Automation not applied: Track 1: Gone (setting not found) and 2 more ..."). A rebuild refused by the effect builder (its queue full) is noted on the builder; after a second of refusals the status line says the effect is held at its last setting, once a playback (src/lanes.rs, src/app.rs, src/dsp.rs `builds_refused_for`). Tests: `issue802_a_lane_that_cant_be_applied_is_marked_and_named_at_play` and `issue802_a_refused_rebuild_is_said_after_a_second` (src/tests_review.rs). Stress re-run: B4 is ok: "the lane list marks it: setting not found; playback names it: Track 1: Gone (setting not found)".
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the play-start check not called, the first test fails (nothing named) and the second at "forgotten at play start"; with the refusal watch not called, the second fails; with the refusal not noted in `send_build`, it fails at "the refusals are noted"; with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/session.rs` (the lanes in `render_mix`): a lane naming a setting its effect no longer has (the effect was changed after the lane was drawn) is skipped (`if !s.effect.set_auto_param(path, v) { continue; }`), as is a lane whose slot now holds another effect, and a rebuild the effect builder refuses is asked again every block without end. In each case the sound simply stays unautomated: neither the lane, the effect nor the status line says so.

**Reproduce:** `audiocraft --stress OUT`, row "B4 a lane naming a setting its effect no longer has".

**Fix:** Mark such lanes in the track's automation list (greyed, "setting not found" / "slot holds another effect") and say so once in the status line when playback finds them; report a rebuild refused for a second. **Test:** a lane on a missing setting: the lane shows the problem, and the status line names it when playback starts.

### - [ ] 805. Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms (Low)

- **Status:** Open
- **Found:** 2026-12-22, `audiocraft --stress` re-run after #799 (0.37.1), on this computer (Windows, 32 logical processors, 62 GB)

`src/fx*.rs` (Convolution Reverb's processor): alone on a track at 192 kHz in 512-frame blocks it takes about 2 µs a block, then about 1.2 ms every 32nd block (16,384 frames), when its long partition is transformed. In the stress test's session (64 tracks, ten effects each, so about 14 Convolution Reverbs) all of them do that work in the same block: with tracks rendered on the live pool (#799) the session averages 1.3 ms of a 2.67 ms block, but blocks 31, 63, 95 ... take 4.6-5.0 ms (23 of 750 blocks over). Automatic Phase Correction does the same on a smaller scale (128 µs every 8th block).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz": the blocks over the deadline are every 32nd.

**Fix:** Spread the long partition's transform over the blocks before it is needed (non-uniform partitioned convolution with the large partitions computed a block at a time, or on a worker thread a partition ahead), and stagger the instances' phases. **Test:** a Convolution Reverb with a 2 s impulse at 192 kHz: no 512-frame block takes more than three times the median.

## Interface (7: 1 Medium, 6 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Fixed in part, see #791, #792, #793, #794
- **Fixed:** 0.36.65: the panel menu's docking items are registered commands (src/commands.rs): `panel.undock`, `panel.undock_group`, `panel.move_next` (into the next group, as Move To lists them: `dock::next_group_for`), `panel.float`, `panel.dock`, `panel.close`, `panel.close_others` and `panel.maximize`, run through `App::exec`, which turns them into the request the menu item sends (`panel_command_request`) and carries it out (`run_panel_request`, split out of `handle_panel_request`). They act on the current panel (`extra.current_panel`): the one last clicked in (dock.rs) or whose menu was used; the editor when none was. ` is bound to Maximize Panel Group (src/shortcuts.rs), as the menu shows. docs/COMMANDS.md regenerated from `--list-commands` (8 rows added, the rest unchanged). Test: `issue461_panel_menu_items_are_commands` (src/tests_review.rs): every panel command is found by `commands::find`; a click on the Files tab makes Files current; Float, Dock, Move to the Next Group and Close act on it through `exec`; the ` key maximizes and puts back.
- **Note:** 2026-12-21: the fixer's own check, not a validation: without the click setting the current panel the test fails at "the panel clicked in is the current one"; without the ` binding, at "` maximizes"; with `exec` not routing panel commands, at "floated: Unknown command 'panel.float'"; with the fix it passes.
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: each of the three parts fails the test when undone; the current panel is wrong in several cases: #791-#794
- **Re-checked:** 2026-12-17, still present (`panel_menu` items are not commands) (high review of part 6)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

### - [ ] 791. Clicking tab B in a group A|B makes A the current panel, so Close and Float Panel act on A (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dock.rs:1011`: `current_panel` is set to the group's active tab read before `tab_header_ex` handles the click.

**Fix:** Read the active tab after the click is handled. **Test:** click tab B, then panel.close: B closes.

### - [ ] 792. After Close Panel (or a workspace switch or Reset) the panel commands bring the closed panel back (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/layout.rs:965`: `current_panel` stays on the removed panel, so undock, float, dock and maximize bring it back.

**Fix:** Clear it when the panel leaves the layout, or treat a panel the layout doesn't hold as the editor. **Test:** close a panel, then panel.float: nothing comes back.

### - [ ] 793. Maximize (`) can never reach the editor again once a panel was clicked (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dock.rs:1011`: `current_panel` is only ever set to Some; a click in the editor never sets None, against the commands' docs.

**Fix:** Set None on a click in the editor. **Test:** click a panel, then the editor, then `: the editor maximizes.

### - [ ] 794. panel.move_next with no current panel or no other group says "Unknown command" (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/layout.rs:925`: `panel_command_request` returns None there, so `exec` reports "Unknown command 'panel.move_next'".

**Fix:** Return a real message (nothing to move, or no other group). **Test:** the command's message in both cases.

### - [x] 803. Undo doesn't restore an effect setting changed in a file's Rack Effect window (Medium)

- **Status:** Fixed
- **Fixed:** 0.37.1: a file keeps its rack with each history step (`AudioFile::rack_hist`); an edit in a Rack Effect window becomes an "Effects Rack" step when the drag or edit ends (`rack_catch_up`, from the frame and before Undo), with the same audio, so Undo and Redo restore effect settings; a file whose saved step and current step share the audio, markers and format is not marked changed by it (src/app.rs, src/layout.rs). Test: `issue803_undo_takes_back_a_rack_effect_window_edit` (src/tests_review.rs: with the Rack Effect window open, Amplify's gain changed through the window's own write, `rack_set(t, slots, None)`; Undo: the old gain; Redo: the new one; the file stays saved. A mouse drag on the slider, as first written, missed it on CI's machines; the stress test's C1 drives the real sliders). Stress re-run: C1 "Undo and Redo of effect panel changes": of 36 changes, Undo and Redo restored all (in 0.37.0 none in ten effects).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the catch-up removed, Undo leaves the gain at 7.5 dB and the test fails; with the old `dirty()`, "a rack edit leaves the file saved" fails; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)

`src/rack.rs`, `src/dsp.rs` (`Effect::ui`): a slider or number changed in the Rack Effect window of a file's rack changes the effect at once, but makes no history step: Edit > Undo answers "Ready" and the setting stays (Amplify's Gain 0 → 12 dB, Undo: still 12 dB; Phaser's Stages 8 → 12, Undo: still 12). Driving every built-in effect's panel, Undo restored none of the changes in Amplify, Parametric Equalizer, DeHummer, Phaser, Graphic Equalizer, Notch Filter, Scientific Filter, Loudness Meter, Loudness Radar Meter and Automatic Pitch Correction. Changes stick and nothing panicked; frames stayed under 9 ms and the sound played on without a gap.

**Reproduce:** `audiocraft --stress OUT`, row "C1 Undo and Redo of effect panel changes (a file's rack)".

**Fix:** Record a rack step when a panel drag or edit ends (one step per gesture, as track racks in a session do, or a rack history of the file's own), so Undo and Redo restore effect settings. **Test:** Amplify's Gain dragged in the Rack Effect window, Undo: the old gain; Redo: the new one.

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

### - [ ] 785. #767's test `a_close_during_a_hand_over_answers_no` races (Low)

- **Status:** Open
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:751`: the server writes "ok" before `tx.send`, and `taken_after_close` uses `try_iter`, which doesn't wait, so the test can check before the file arrives.

**Fix:** Wait for the file (a bounded `recv_timeout`) before checking. **Test:** the test passes 50 runs in a row under load.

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
