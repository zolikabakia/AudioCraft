# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-22: 54 open issues** (0 High, 10 Medium, 44 Low; 24 open, 6 fixed in part, 24 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 765 | Audio engine | Medium | From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) | Fixed | 2026-12-21 | 2026-12-22 |
| 766 | Audio engine | Low | #653's stamp (size, modification time) misses a same-size rewrite within one time tick | Fixed | 2026-12-21 | 2026-12-22 |
| 781 | Audio engine | Medium | A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again | Fixed | 2026-12-21 | 2026-12-22 |
| 783 | Audio engine | Low | #766's stamp hashes only the file's first and last 64 KB, so a same-length rewrite of the middle within one time tick still saves the old overview | Fixed | 2026-12-21 | 2026-12-22 |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed in part | 2026-12-21 | 2026-12-22 |
| 800 | Audio engine | Medium | Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always | Fixed in part | 2026-12-21 | 2026-12-22 |
| 806 | Audio engine | Medium | The allocation count misses #799's pool workers, and each worker grows its scratch buffers during playback | Open | 2026-12-22 |  |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Open | 2026-12-22 |  |
| 809 | Audio engine | Low | #800's one-request-out rule and Phase Correction's retune have no test that fails without them | Open | 2026-12-22 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 767 | Security and network | Low | A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) | Fixed | 2026-12-21 | 2026-12-22 |
| 768 | Security and network | Low | When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) | Fixed | 2026-12-21 | 2026-12-22 |
| 769 | Security and network | Low | 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) | Fixed | 2026-12-21 | 2026-12-22 |
| 786 | Security and network | Low | On Linux, #769's volume key groups folders under one root, so a hung NFS mount still blanks a local folder | Fixed | 2026-12-21 | 2026-12-22 |
| 787 | Security and network | Low | Files told "ok" at close are lost without a word when the new start can't be spawned | Fixed | 2026-12-21 | 2026-12-22 |
| 788 | Security and network | Low | The new start at close inherits the old program's stdio, so an early message can panic it | Fixed | 2026-12-21 | 2026-12-22 |
| 789 | Security and network | Low | Any event-loop error is reported as "could not open its window", listing the start's own files as not opened | Fixed | 2026-12-21 | 2026-12-22 |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Fixed | 2026-12-14 | 2026-12-22 |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Fixed | 2026-12-14 | 2026-12-22 |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Fixed | 2026-12-14 | 2026-12-22 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 782 | Files: open, import, export | Low | Convert Preview after Save As (or closing) the video's sound imports the sound a second time | Fixed | 2026-12-21 | 2026-12-22 |
| 784 | Files: open, import, export | Low | A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker | Fixed | 2026-12-21 | 2026-12-22 |
| 790 | Files: open, import, export | Low | A video's sound can come from another track than the one #701's order picks, or be cut short | Fixed | 2026-12-21 | 2026-12-22 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 801 | Effects and plug-ins | Medium | Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding | Fixed in part | 2026-12-21 | 2026-12-22 |
| 805 | Effects and plug-ins | Low | Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms | Fixed | 2026-12-22 | 2026-12-22 |
| 810 | Effects and plug-ins | Low | #801's test can't tell a Chorus or Flanger depth jump, or a Center Channel level jump, from a glide | Open | 2026-12-22 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Fixed | 2026-12-08 | 2026-12-22 |
| 791 | Interface | Low | Clicking tab B in a group A|B makes A the current panel, so Close and Float Panel act on A | Fixed | 2026-12-21 | 2026-12-22 |
| 792 | Interface | Low | After Close Panel (or a workspace switch or Reset) the panel commands bring the closed panel back | Fixed | 2026-12-21 | 2026-12-22 |
| 793 | Interface | Low | Maximize (`) can never reach the editor again once a panel was clicked | Fixed | 2026-12-21 | 2026-12-22 |
| 794 | Interface | Low | panel.move_next with no current panel or no other group says "Unknown command" | Fixed | 2026-12-21 | 2026-12-22 |
| 803 | Interface | Medium | Undo doesn't restore an effect setting changed in a file's Rack Effect window | Fixed in part | 2026-12-21 | 2026-12-22 |
| 811 | Interface | Medium | While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step | Open | 2026-12-22 |  |
| 813 | Interface | Low | The lane picker walks the effect's parameter list as JSON every frame for each shown lane | Open | 2026-12-22 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 785 | Tests and startup | Low | #767's test `a_close_during_a_hand_over_answers_no` races | Fixed | 2026-12-21 | 2026-12-22 |
| 808 | Tests and startup | Low | Test switches kept per thread (OWN_BUILDER, BUILD_REFUSED_TEST, LOST_AFTER_TEST) don't reach #799's pool workers | Open | 2026-12-22 |  |
| 812 | Tests and startup | Low | #804's test depends on timing, and its comment says 300 ms where the assert is 100 ms | Open | 2026-12-22 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (10: 6 Medium, 4 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 765. From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #781 (fixed in the same version): an empty reserve is refilled by the interface each frame, so also a lost answer whose refill copy is lost with it is asked again.
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #781.
- **Fixed:** 0.36.48: a request made while the slot's reserve is empty carries `BuildTag::refill`; the effect builder then sends a copy of the settings back after the answer (the copy made on its own thread, with a `Gain` stand-in as its processor), and `Chain::take_built` files that copy in the empty reserve (never taken as an answer). So the reserve a lost answer's request took is refilled, and every later loss is asked again too; nothing is copied on the audio thread (src/dsp.rs). Test: `issue765_a_second_lost_rebuild_answer_is_asked_again_too` (src/tests_review.rs): a GraphicEq rebuild's answer lost, asked again (no allocation) and taken with the reserve refilled, then a second answer lost: asked again (no allocation) and taken. #749's test counts the reserve copies apart from the answers, all its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `refill` always false in `request_rebuild`, or the copy not filed in `Chain::take_built`, or the builder not making the copy, the test fails at "the answer is taken and the reserve refilled"; with that in-between check loosened and `refill` false, it fails at "the second loss: asked again after the limit" (the freeze); with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1); brought in by #749's fix (0.36.29), the #593 freeze back
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the refill request switched off the test fails (the copy refills the reserve); but the copy travels on the same answer queue, so losing both still freezes the lane: #781

`src/dsp.rs:5108`: the lost path in `Chain::request_rebuild` takes `reserves[i]`; once used, `None => return false` refuses every block. Only `fill_spares` (an interface edit) or an answer arriving while the spare is already full (`dsp.rs:4948`) refills it, and after a loss the re-asked answer lands in the empty spare. Case: a GraphicEq with automated gain, two scrubs during playback (each scrub's temporary cache takes and drops an answer): after the second loss the EQ stays at its old settings for the rest of playback.

**Fix:** Refill the reserve off the audio thread (the builder or drop thread hands a copy back with the next answer, or the interface tops it up each frame as it does the spares). **Test:** two losses in a row: the third request is still made and an answer taken, with no copy on the audio thread.

### - [x] 766. #653's stamp (size, modification time) misses a same-size rewrite within one time tick (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #783 (fixed in the same version): the stamp now reads the whole file (or blocks spread through a large one), not only its ends.
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #783.
- **Fixed:** 0.36.49: `peakcache::Stamp` is now (size, change time, a fingerprint of the file's first and last 64 KB) and is None when the change time can't be read, so nothing is saved then; `peaks_for_since` saves the overview only when the stamp after the decode equals the one before (src/peakcache.rs). A same-length rewrite within one time tick changes the fingerprint and is no longer saved under the new file's identity. Test: `issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` gained a case that rewrites the file at the same length and puts its change time back: nothing is saved; every earlier check kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the fingerprint left out of the stamp (always 0) the test fails at "nothing is saved for the file rewritten within one tick"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the fingerprint set to 0 the #653 test fails; a rewrite that changes only the middle of a long file is still missed: #783

`src/peakcache.rs:275`: `Stamp` is only (length, mtime). On FAT32/exFAT (2 s ticks), many SMB shares, or where `modified()` fails (both stamps `None`), a same-length rewrite during the decode compares equal, and `store` saves the old audio's overview under the new file's identity: later opens show the wrong waveform.

**Fix:** Compare the source identity (fingerprint of the file's ends) taken before and after the decode, not the mtime alone; save nothing when the time can't be read. **Test:** rewrite a file at the same length and the same mtime during the decode: nothing is saved.

### - [x] 781. A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.1: the interface tops up every live chain's empty rebuild reserve from the slot's own settings each frame while playing (`Chain::top_up_reserves` in src/dsp.rs, `ChainCache::top_up_reserves` in src/session.rs, `Engine::top_up_reserves` in src/engine.rs, called from `App::sync_engine`): a lost answer whose refill copy was lost with it no longer leaves the slot with neither spare nor reserve, and the copy is still never made on the audio thread. Tests: `issue781_an_answer_lost_with_its_reserve_copy_is_still_asked_again` (a GraphicEq: the answer, then the answer and its refill copy, taken by another thread; after the top-up the lane is asked again past the limit with no allocation and its answer taken) and `issue781_the_interface_refills_a_playing_chains_reserve` (a playing file's rack chain, its reserve emptied: the next frame refills it), src/tests_review.rs.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the top-up doing nothing both tests fail ("a reserve is made on the interface thread", "the next frame refills it"); with the call taken out of `sync_engine` the second fails; with the fix both pass.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 1); the rest of #765
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dsp.rs:4679` / `src/dsp.rs:5173`: the builder sends the reserve's refill copy on the same answer queue right after the answer. Whatever drops the answer (a scrub's temporary ChainCache draining the queue) drops the copy too; the live chain then has neither spare nor reserve, `request_rebuild` returns false on every block after `LOST_AFTER`, and an automated EQ or curve lane stays frozen until the next interface edit.

**Fix:** When the reserve and spare are both empty and the answer is lost, get a copy another way (a refill-only job to the builder, or the interface thread's `fill_spares` on its next update), never a clone on the audio thread. **Test:** the answer and its refill copy both taken by another thread: the lane is still rebuilt later.

### - [x] 783. #766's stamp hashes only the file's first and last 64 KB, so a same-length rewrite of the middle within one time tick still saves the old overview (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: `peakcache::stamp` fingerprints a file up to 64 MB whole, and a larger one by 256 blocks of 64 KB spread evenly from its first byte to its last (16 MB read, any same-length rewrite longer than the blocks' spacing changes it: 4 MB in a 1 GB file), instead of its first and last 64 KB (src/peakcache.rs, `stamp_with`). Tests: `issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` gained a case where only the middle of a 60 s take is rewritten at the same length and change time (nothing is saved), and `issue783_spread_blocks_see_a_rewrite_of_the_middle` (a 40 MB file stamped by spread blocks: 1 MB in its middle changed, the stamp changes; read twice, the same).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the whole-file branch reading only the two ends again the #653 test fails at "nothing is saved for the file whose middle was rewritten"; with the spread path reading only its first and last block the #783 test fails; with the fix both pass.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #766
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/peakcache.rs:278`: an in-place edit of a long WAV (gain on 10 s in its middle, same header and length) within one FAT32/exFAT or network-share time tick leaves size, time and both ends the same; the old audio's peaks are saved for the new file and shown on every later open.

**Fix:** Also hash a few blocks spread through the file (or the whole file when it is small). **Test:** rewrite only the middle at the same length and change time: nothing is saved.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed in part, see #806, #807
- **Fixed:** 0.37.1: live playback renders tracks on a pool of real-time workers (`LivePool` in src/session.rs: logical processors - 1, at most 15, started once on the interface thread with the chain cache; raised priority, spin then park; the audio thread takes tracks too and waits for the last; nothing started or allocated per block). Tracks with a hosted plug-in, or clips with effects of their own, stay on the audio thread. Frees from the audio thread now go to a dropper thread with a queue of its own (4096 slots): they shared the builder's queue, which 64 tracks' rebuild requests kept full, so each replaced processor was freed on the audio thread. Tests: `issue799_live_tracks_render_on_the_pool_and_sound_the_same` (the workers render tracks, the sound is the same as on one thread) and `issue799_frees_never_wait_behind_a_full_build_queue` (src/tests_review.rs). Stress re-run: B2 64 tracks x 10 effects at 192 kHz: mean 1.29 ms of a 2.67 ms block (it was 9.6 ms), real-time headroom 2.06x (about 132 such tracks fit; it was 0.28x, about 18), 0 allocations on the audio thread (it was 13,618). 23 of 750 blocks are still over the deadline: every 32nd, where the session's Convolution Reverbs all transform their long partition at once (#805).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the pool switched off, the first test fails ("the pool's workers rendered tracks: 0"; 20 runs with 4 threads passed with it on); with frees put back into the build queue's place (freed here when it is full), the second fails (4 frees on the audio thread); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: pool creation off (session.rs:2451), `drop_later` and `drop_effect_later` freeing on the calling thread each fail their test; the claim/busy/generation protocol read, no race. Not covered: the pool's workers are not counted for allocations and grow their scratch on first use (#806); the audio thread spins without limit on the workers, a stall on Linux and macOS (#807)

`src/session.rs` (`ChainCache::parallel`, `render_mix`): offline renders (export, mixdown) spread the tracks over the cores, but live playback renders every track and its effects on the audio thread alone. A 192 kHz session of 64 tracks, each with ten built-in effects and two lanes moving, took 9.6 ms on average (27 ms at the 99.9th percentile) per 512-frame block of 2.67 ms: 0.28 of real time, so about 18 such tracks fit on this 32-thread computer and the rest glitches. Pre-rendering helps only tracks whose sound doesn't change (no lanes moving).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz".

**Fix:** Render independent tracks on a small pool of real-time worker threads started with the output (no thread started or allocation made per block), joining before the master; keep the master and sends on the audio thread. **Test:** the B2 session at 192 kHz renders each block within its deadline on a computer with 8 or more cores.

### - [x] 800. Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always (Medium)

- **Status:** Fixed in part, see #809
- **Fixed:** 0.37.1: a live chain has one rebuild request out at a time for any effect (`Chain::request_rebuild`: a lane moving each block asked for a processor a block, the builder fell behind and what its queue could not take was freed on the audio thread); the FFT Filter's new processor swaps its impulse response into the playing one (`Fir::retune_mut`) instead of replacing it; Automatic Phase Correction keeps its processor when only its settings move (`retune`) and makes its history at full length in `prepare` (src/dsp.rs, src/fx2.rs, src/fx3.rs). Together with #799's dropper. Test: `issue800_live_effects_with_moving_lanes_allocate_nothing` (src/tests_review.rs: every built-in effect alone on a track with lanes on four settings, 100 blocks after a warm-up: no allocation). Stress re-run: B2's session 0 allocations on the audio thread in 750 blocks (13,618 in 0.37.0).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the one-request-out rule removed, 9 effects allocate; with the FFT Filter swap removed, it allocates 225 times; with Phase Correction's `retune` removed, 336; with its old `prepare` length, 84; with the fix none.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the FFT Filter swap back on the cloning `retune` (fx2.rs:982) fails ("FFT Filter: 225"); Phase Correction's old `prepare` length (fx3.rs:946) fails (56). Not proven: the one-request-out rule (dsp.rs:5263) and Phase Correction's `retune` (fx3.rs:938): with either undone the test still passes (#809)

`src/dsp.rs` (and the effects' processors): the live path is meant to allocate nothing on the audio thread (REVIEW items 22, 295). Rendering one track at 48 kHz, 512-frame blocks, after a warm-up: an FFT Filter with a lane moving allocated 108 times in 50 blocks, and Automatic Phase Correction 28 times in 50 blocks with no lane at all. In the 64-track session the audio thread allocated 13,618 times in 750 blocks.

**Reproduce:** `audiocraft --stress OUT`, row "B2 …": "… allocations on the audio thread" (any session with either effect playing).

**Fix:** Find the allocations (the FFT Filter's rebuild for a moved point, Automatic Phase Correction's per-block buffers) and keep their buffers between blocks or hand the work to the effect builder. **Test:** each built-in effect, alone on a track with a lane on each setting, renders 100 blocks with no allocation after the first few.

### - [ ] 806. The allocation count misses #799's pool workers, and each worker grows its scratch buffers during playback (Medium)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`src/alloc_count.rs` counts per thread. Since #799 the live tracks render on `LivePool` workers, so the stress test's B2 "0 allocations on the audio thread" and `part_b_short`'s assert no longer see the track rendering at all: part of the drop from 13,618 to 0 is work moved to threads nobody counts. Each worker's `Scratch::default()` also grows its buffers on first use (src/session.rs `LivePool::work`), which allocates in the middle of playback.

**Fix:** Count the pool's workers with the audio thread (mark them like the audio thread), size each worker's scratch when the pool is made. **Test:** B2 small with two or more tracks: no allocations on the audio thread or any worker after the first block.

### - [ ] 807. The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback (Medium)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`LivePool::render` (src/session.rs) waits with `while busy != 0 { spin_loop() }`. `raise_priority` works only on Windows, so on Linux and macOS a worker at normal priority that is pre-empted mid-track holds up the audio callback for as long as the scheduler keeps it off; before #799 that track ran on the audio thread itself. Case: Linux, a loaded machine, two or more pooled tracks: dropouts.

**Fix:** Raise the workers' priority on Linux and macOS too (or join the audio thread's work group), and bound the wait: past the block's budget the audio thread renders the unclaimed tracks itself or outputs silence for them and reports it. **Test:** a worker held up on purpose: the callback returns within its deadline.

### - [ ] 809. #800's one-request-out rule and Phase Correction's retune have no test that fails without them (Low)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #800
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

With the one-request-out rule switched off (src/dsp.rs:5263) the #800 test passes 5 of 5 runs, as does `part_b_short`; with Phase Correction's `retune` returning false (src/fx3.rs:938) it passes 3 of 3. The builder's note claimed 9 effects and 336 allocations; that is not reproduced, likely because the dropper now takes the frees. Both parts read as harmless, but nothing guards them.

**Fix:** **Test:** fill the builder's queue (several lanes moving at once) and count the audio thread's allocations with the rule on and off; and a Phase Correction lane that moves: no allocations.

## Security and network (8: 8 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [x] 767. A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rests are #785, #787 and #788 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #785, #787, #788.
- **Fixed:** 0.36.61: the listener's closing flag is a `Closing` (src/instance.rs) behind a lock: a connection checks it and writes "ok" and queues the files under that lock, and `forget` sets it under the same lock, so a hand-over either lands before the flag or is told "no". `on_exit` (src/layout.rs), right after `forget`, takes what is still queued (`taken_after_close`: told "ok" after the last frame looked) and opens it in a new AudioCraft start (`open_in_new_start`, never in tests), which is what the sending start would have done with "no". Test: `instance::tests::a_close_during_a_hand_over_answers_no`: with a test hook setting the flag just before the connection answers (where it was read before), the request is told no and nothing is queued; an answered one no frame took is what `taken_after_close` gives. `a_closing_listener_takes_no_files` kept with the new flag type.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the flag read before the hook and the answer given without its lock (the old order), the test fails at "closed during the answer: told no"; with the fix it passes. The new start in `on_exit` is not run by a test (it starts a program): by reading.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #506
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: the old flag order fails the test; holding the lock across the write and send is not tested, and the new start in `on_exit` has rests: #785, #787, #788
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:297`: `serve_with` checks `closing` once before answering "ok" and sending; `forget()` sets it only from `on_exit` (`layout.rs:229`), after the last frame drained `open_requests`. A request arriving between that drain and `on_exit`, or one past the check just before the flag is set, gets "ok" into a receiver nobody reads.

**Fix:** Check and send under one lock `forget` also takes, and set the flag when closing is decided (the close request); or drain `open_requests` after setting it and name what was left. **Test:** set closing between check and send (a hook): the request is answered "no".

### - [x] 768. When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #789 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #789.
- **Fixed:** 0.36.61: when the window can't open, `main` builds the message with `window_failed_message` (why, this start's own files and those handed over meanwhile, and what may help) and `tell_window_failed` tells it: a note `start-error.txt` in the settings folder (`write_start_note`), the terminal if one started AudioCraft, and on Windows a message box (not for `--screenshot` runs) that names the note. Test: `window_failed_tests::the_person_is_told_which_files_were_not_opened` (src/main.rs): the message names the error and both kinds of files, and the note holds it.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the handed-over files left out of the message the test fails; the failure path in `main` (the window failing to open) can't run in a test: by reading, as the issue allows.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #346
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: leaving the handed-over files out of the message fails the test (the helper; main's failure path by reading); the message is wrong for other event-loop errors: #789
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:567`: `console::capture_error_output()` (line 488) already points stderr at an in-app pipe; `attach_parent_console()` afterwards doesn't point it back, the pipe's reader copies only to the original stderr (none for an Explorer start), and `main` returns at once. Case: a broken GPU driver, a double-click handed song.wav over meanwhile: the file is lost without a word.

**Fix:** Tell the person without stderr (a native message box on Windows, a log file), or write to the saved original handle and flush before returning; name this start's own files too. **Test:** the message is built by a function the failure path calls and reaches the chosen sink (by reading if no sink is testable).

### - [x] 769. 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #786 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #786.
- **Fixed:** 0.36.61: the free-space questions are counted per volume (`sysinfo::volume_of`: the drive, the server of a network path, or the root and first two folders on Unix), at most 4 for one volume and 16 in all, and a volume with none out is asked even when 16 are out. Test: `sysinfo::tests::a_hung_server_leaves_room_for_a_local_folder`: four folders of one hung server take at most four places; with three more hung servers every place is taken; a local folder is then asked and shown. #757's test kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the old per-folder count the test fails at "one server takes at most four places: 16"; without the rule for a volume with none out, at "the local folder is asked and shown"; with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #757
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: both halves fail the test when undone; on Linux the volume key still groups folders under one root: #786
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/sysinfo.rs:87`: the limit is per folder (4) and 16 in all, but a hung share is one volume with many folders: after \\nas\a..d collect 4 each, `room()` refuses every folder, C:\ included, and 16 threads stay blocked forever (the cap grew from 4).

**Fix:** Key the limit by volume (drive or share root), and keep room for folders on volumes with no hung question. **Test:** four folders of one hung share, then a local folder: the local folder is asked and shown.

### - [x] 786. On Linux, #769's volume key groups folders under one root, so a hung NFS mount still blanks a local folder (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: on Linux a folder's volume is the mount point it is under, the deepest one in the kernel's mount table (`/proc/self/mountinfo`, read without touching the mounted disks; its `\040`-style escapes read back), so a hung NFS mount at /home/me/nas and a local /home/me/work count apart (`volume_in`, `mount_points`, `parse_mountinfo` in src/sysinfo.rs); the root mount `/` names no volume (it holds everything), so elsewhere, and for a path under no other mount, the key is as before. Tests get a mount table of their own per thread (`MOUNTS_TEST`): #769's test, run on GitHub's Linux machines (which mount /mnt), had its made-up /mnt/nas folders read as one volume. Test: `folders_on_different_mounts_under_one_parent_are_different_volumes` (src/sysinfo.rs: a mount table with /, /home, an NFS mount under /home and a USB stick whose name has a space).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the mount table ignored the test fails at "the mount and the local folder are two volumes"; with the root mount counted it fails at "two folders under only the root mount"; with the fix it passes (#769's test kept, now with an empty mount table set).
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #769
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/sysinfo.rs:54`: `volume_of` keys on the root plus two folders, so `/home/me/nas` (a hung NFS mount) and `/home/me/work` share one group.

**Fix:** Key on the mount point (from `/proc/self/mountinfo`, or `st_dev`). **Test:** two folders on different mounts under one parent count as different volumes.

### - [x] 787. Files told "ok" at close are lost without a word when the new start can't be spawned (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: `open_in_new_start` (src/instance.rs) goes through `open_in_new_starts_with`: the files are given to as many new starts as their names need (at most 24,000 characters each, under Windows' 32,767-character command line: a longer list failed to start at all; the first start becomes the running AudioCraft and the others hand their files to it), and the files of a start that can't be spawned (or when the program's own path can't be read) are named in `start-error.txt` in the settings folder, as a window that can't open is (`write_start_note`). Tests: `files_a_new_start_could_not_open_are_named_in_a_note` (a spawn that fails: the note names both files and why; one that spawns: no note, the files as its arguments) and `a_long_list_of_files_is_split_over_several_starts` (2,000 long names: several starts, each within the room, every file once and in order), src/instance.rs.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the spawn's error ignored the first test fails at "a note is written"; with no splitting the second fails at "more than one start: 1"; with the fix both pass.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:569`: `open_in_new_start` ignores the `spawn()` error (e.g. a list longer than Windows' 32K command line).

**Fix:** Report the failure (start-error.txt or a message), and pass long lists another way (a file). **Test:** a spawn that fails leaves a note naming the files.

### - [x] 788. The new start at close inherits the old program's stdio, so an early message can panic it (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: each new start at close is started with no standard input, output or error of the closing program (`new_start_command`, src/instance.rs: `Stdio::null()` for all three), so an early message in it no longer writes into the in-app console's pipe that is gone.
- **Note:** 2026-12-22: the fixer's own check, not a validation: by reading: `Command` gives no way to read back the standard streams it was set to, so no test can see them; `files_a_new_start_could_not_open_are_named_in_a_note` goes through the same `new_start_command`.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:569`: the new start inherits stderr, which is the in-app console pipe that is gone at exit, so an early `eprintln!` panics.

**Fix:** Start it with `Stdio::null()` for stdin, stdout and stderr. **Test:** the spawn's command sets null stdio (by a seam).

### - [x] 789. Any event-loop error is reported as "could not open its window", listing the start's own files as not opened (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: `main` notes when `run_native` made the app (`WINDOW_OPENED`, src/main.rs), and `window_failed_message` takes it: an error after the window opened is told as "AudioCraft stopped because of an error", names only the handed-over files no frame took (this start's own were opened) and gives no graphics-driver advice; a window that could not open is told as before. Test: `window_failed_tests::an_error_after_the_window_opened_is_told_as_such`; #768's test kept.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the flag ignored (always "could not open") the test fails; with the fix it passes. That the flag is set in `run_native`'s app creator is by reading (the event loop can't run in a test).
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #768
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:613`: `run_native` returns Err for any event-loop error, but the message always says the window could not open and lists the start's own files as not opened.

**Fix:** Tell the window failing to open apart from a later error, and word each. **Test:** the message for an error after the window opened.

## MCP (0)

## Files: open, import, export (7: 7 Low)

### - [x] 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #784 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #784.
- **Fixed:** the code change came with #688 (0.36.4): the stopped-playhead seeker (`FrameSeeker`) takes its movie from `video::shared_movie`, keyed by (path, size, modification time), so a video re-rendered in place is opened anew with its own index; the `OpenMovie` cache by path the issue names is gone. 0.36.53 adds the check at the seeker itself. Test: `issue694_the_seeker_reads_a_video_rerendered_in_place` (src/video.rs): a seeker shows a frame of clip.mp4 (H.264), the file is replaced in place by another render (AV1, another size), asked again: the frame equals the new file's own decode, not the old one's. A same-size rewrite within one time tick is still taken for the old file (as #766 was for overviews).
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `shared_movie` keyed by the path alone (the bug as reported) the test fails at "the new render's frame, from its own index"; with the code as it is it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the movie cache keyed by the path alone the test fails; but the test clears `seeker.asked` by hand, which no import does, so the app still shows the old frame: #784

`src/video.rs:764` (`OpenMovie`) keeps its cached movie whenever the path is the same, so the seeker keeps the old sample table: a shorter file gives no sharp frame, a longer one wrong pictures.

**Fix:** Key the cache on (path, length, modified time), or clear it when an import of that path starts. **Test:** A seeker asked for a path whose length changed reopens it.

### - [x] 695. Convert Preview to Rec.709 before a video's sound has arrived loses the sound (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #782 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #782.
- **Fixed:** 0.36.52: `convert_video_color` (src/extras.rs) restarts the import pictures-only only when the video's sound is open (`file_at` finds it and it isn't an Offline placeholder); before the sound has arrived it restarts the whole import with the colour conversion, so the sound is decoded and added (the Info handler keeps the converted preview). Test: `issue695_converting_the_preview_early_keeps_the_sound` (src/tests_review.rs): an import started, its size known and its sound not yet, `video.convert_color` run: the sound arrives labelled "Video" and the converted pictures come; run again with the sound open: no second copy and the converted pictures again.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with Convert always pictures-only (the old code) the test fails at "the sound arrived"; with the fix it passes. Always restarting the whole import also passes (the second case can't tell it apart: the sound already open is only selected again, at the cost of a second decode).
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files (pre-existing))
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with Convert always pictures-only the test fails; the sound is looked up by the video's path, so after Save As a second copy is added: #782

`src/video.rs:228`: the colour dialog opens on Info (`app.rs:2607`) and its Convert restarts the import as frames-only (`extras.rs:1078`-`:1082`); `VideoQueue::start` cancels the running job, `drain` drops its events by job id (`:262`), and the frames-only job never decodes sound (`:493`). The session gets the picture but no Video sound file.

**Fix:** Let a frames-only re-decode run beside the import, or decode the sound in the new job when it hasn't arrived yet. **Test:** Start an import, restart it frames-only before its Audio event: the sound still arrives.

### - [x] 701. Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rest is #790 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #790.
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

### - [x] 782. Convert Preview after Save As (or closing) the video's sound imports the sound a second time (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the import notes that its sound arrived (`extra.video_sound`, set when the sound message comes, as a new file or one already open; cleared when a new import starts, src/app.rs), and Convert Preview decodes only the pictures once it did, wherever the sound's file went since (src/extras.rs); before it, the whole import as #695 made it. Test: `issue782_converting_after_save_as_adds_no_second_sound` (src/tests_review.rs): import, the sound saved under another name, Convert: no second file and the converted pictures; the sound closed, Convert again: none either. #695's test still passes.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the note not set when the sound arrives the test fails at "no second copy of the sound" (2 files); with the fix it passes.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #695
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/extras.rs:1182`: `sound_here` looks for an open file at the video's path. After Save As of the video's sound (its path now e.g. clip-edit.wav) or closing it, `file_at` finds none, the whole import runs again and `tick_video_import` adds and selects a second copy of the sound. Before #695's fix Convert Preview only decoded pictures.

**Fix:** Use the full import only while the first import's sound has not arrived (remember that its Audio message came, or the id of the file it made), not by path. **Test:** import, Save As the sound, Convert Preview: no second file.

### - [x] 784. A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: `FrameSeeker::forget(path)` (src/video.rs) drops what was asked and the picture kept for that video; `start_video_import` (src/app.rs) and Convert Video Preview to Rec.709 (`convert_video_color`, src/extras.rs) call it, so a video imported again (re-rendered in place) or converted has its paused frame decoded anew. Test: `issue784_importing_again_resets_the_paused_frame` (src/video.rs): a seeker shows a frame of clip.mp4, the file is replaced by another render and `start_video_import` runs (nothing touches `asked`): the seeker wants the frame again, the old picture is gone, and the next frame is the new render's.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the call taken out of `start_video_import` the test fails at "the import makes the paused frame be asked again"; with the fix it passes. The call in `convert_video_color` by reading.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #694
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/video.rs:941` / `src/dock.rs:1248`: `FrameSeeker::request` and `wants` treat the same path and time as already asked, and `latest` keeps the old picture; only `sessions.rs:153` resets `extra.seeker`, never a video import. #694's test clears `seeker.asked` by hand, a step the app never takes.

**Fix:** Reset `extra.seeker` (or its `asked` and `latest`) when a video import starts and on Convert Video Color. **Test:** through the import itself, without touching `seeker.asked`.

### - [x] 790. A video's sound can come from another track than the one #701's order picks, or be cut short (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: a video's sound is decoded from the track the video's own reading picked (enabled tracks first, #701), not craft-audio's own first track: `Movie::sound_ordinal` gives that track's place among the file's sound tracks (MP4/MOV, Matroska/WebM, Ogg), and `audio::load_limited_track` passes it to craft-audio (`DecodeOptions::with_track`), so the length cap by that track's rate matches the sound decoded (src/movie.rs, src/audio.rs). Test: `issue790_the_sound_is_the_track_the_video_picks` (src/video.rs): an MP4 with a picture track, a short disabled sound track and a whole enabled one: the whole track's sound (96,000 frames).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the track left to craft-audio (None) the test fails ("10240 frames of 96000": the short track); with the fix it passes.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #701
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/movie.rs:276` orders enabled tracks first for the sound too, so `Movie.audio` can be a later enabled track; `decode_sound` (`movie.rs:499`) reads through `audio::load_limited` (craft-audio's own track choice) and caps the length by `Movie.audio`'s rate.

**Fix:** Decode the track `Movie.audio` names (or have craft-audio take that track). **Test:** a file whose enabled sound track is not the first: that track's sound, at full length.

## Effects and plug-ins (4: 1 Medium, 3 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 801. Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding (Medium)

- **Status:** Fixed in part, see #810
- **Fixed:** 0.37.1: delay times glide (a one-pole over about 30 ms, per sample) with interpolated reads from lines made long enough for the whole range beforehand (`GlideLine`, `glide`, `read_behind` in src/dsp.rs): Delay, Echo and Analog Delay times, Chorus/Flanger depth and base delay (`ModDelay`), Studio, Full and Surround Reverb pre-delay taps; the Center Channel Extractor's level glides and its settings move without a rebuild (src/fx2.rs). Test: `stress::tests::issue801_moved_delays_glide` (each of these settings moved every block over a tone: no jump between neighbouring samples more than three times the largest the effect makes held at either end of its range). Stress re-run: B3 "clicks from settings moved each block": none of the 202 settings (in 0.37.0 Analog Delay Time 152 %, Chorus Depth 75 %, Delay Time 29 % ... of the peak). B3's measure now compares with the same effect held still, so FFT Filter points and Mastering High (flagged in 0.37.0) are not counted as clicks.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the glide made instant, the test fails for Delay, Analog Delay, Echo, Studio and Surround Reverb; with the Center Channel's `retune` removed it fails there; with ModDelay's old line resizing it fails for Chorus and Flanger; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the glide made instant (`glide()`, dsp.rs:5804) fails for Delay, Analog Delay time and spread, Echo, Studio and Surround Reverb (Full Reverb is the same processor, by a read). Not proven: the Chorus and Flanger depth and Center Channel level glides: with the glide instant the test still passes (#810)

`src/dsp.rs` (the delay-line effects' `set_auto` / `update`): a delay time moved by automation is taken as a new read position each block (64 frames), so the output jumps. Moved smoothly from its lowest to its highest value and back each half second over a tone, the largest jump between neighbouring samples reached (as a share of the output's peak; unchanged: 4-6 %): Analog Delay Time 152 %, Chorus Depth 75 %, Flanger Depth 65 %, Chorus/Flanger Depth 64 %, Echo Left 55 %, Analog Delay Spread 45 %, Studio Reverb Predelay 46 %, Full Reverb Predelay 40 %, Echo Right 39 %, Delay Time 29 %, FFT Filter points 24 %, Mastering High 35 %, and five more. No effect lost its state (tails ring on, #528 holds) and none gave NaN, infinite or subnormal samples.

**Reproduce:** `audiocraft --stress OUT`, row "B3 clicks from settings moved each block".

**Fix:** Glide delay times per sample toward the new value (a one-pole or a ramp over the block) with interpolated reads, as hardware delays do, and ramp other settings that change the sound abruptly. **Test:** each of these settings moved each block: no jump between neighbouring samples above twice the unchanged output's.

### - [x] 805. Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: a long room's tail now starts two of its 16,384-sample blocks into the response (the head, in 2,048-sample pieces, covers the first 32,768 samples), so each tail block has a whole block of time: when it fills only its forward transform is made, its pieces are summed a share at each call over the next block and transformed back once all are in, and it plays the block after (`Convolver::slices`, `slice_start`, `slice_advance`, `slice_back`; `accumulate` split into `push_spectrum` and `sum_parts`; src/fx2.rs). The same sound: the response is the same, only where it is cut moved. Tests: `a_long_rooms_tail_is_worked_out_a_slice_at_a_time` (src/tests.rs: the cathedral at 192 kHz in 512-frame calls: no call sums more than twice its share of the tail's 69 pieces; it summed all 69 in one) and `a_long_room_with_its_tail_in_big_pieces_matches_direct_convolution` (the sound against direct convolution, sample by sample; the new seam at 32,768 added to the samples checked). `audiocraft --stress` (2026-12-22), B2's 64 tracks × 10 effects at 192 kHz: 2 of 750 blocks over the deadline, the slowest 2.68 ms of 2.67 ms (it was 23, every 32nd, the slowest 5.3 ms); mean 1.26 ms.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the tail not sliced the slice test fails ("one 512-frame call summed 69 of the tail's 69 pieces (its share is 3)") and so does the direct-convolution test (the tail then comes a block early); with the fix both pass.
- **Found:** 2026-12-22, `audiocraft --stress` re-run after #799 (0.37.1), on this computer (Windows, 32 logical processors, 62 GB)

`src/fx*.rs` (Convolution Reverb's processor): alone on a track at 192 kHz in 512-frame blocks it takes about 2 µs a block, then about 1.2 ms every 32nd block (16,384 frames), when its long partition is transformed. In the stress test's session (64 tracks, ten effects each, so about 14 Convolution Reverbs) all of them do that work in the same block: with tracks rendered on the live pool (#799) the session averages 1.3 ms of a 2.67 ms block, but blocks 31, 63, 95 ... take 4.6-5.0 ms (23 of 750 blocks over). Automatic Phase Correction does the same on a smaller scale (128 µs every 8th block).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz": the blocks over the deadline are every 32nd.

**Fix:** Spread the long partition's transform over the blocks before it is needed (non-uniform partitioned convolution with the large partitions computed a block at a time, or on a worker thread a partition ahead), and stagger the instances' phases. **Test:** a Convolution Reverb with a 2 s impulse at 192 kHz: no 512-frame block takes more than three times the median.

### - [ ] 810. #801's test can't tell a Chorus or Flanger depth jump, or a Center Channel level jump, from a glide (Low)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #801
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

With `glide()` made instant (src/dsp.rs:5804) the #801 test still passes for Chorus depth, Flanger depth and the Center Channel level: its measure can't separate them from the held-still LFO. What fails instead is the old ModDelay line resize and the removed Center Channel `retune` (src/fx2.rs:681), so the glide itself is shown only by reading. Full Reverb has no case of its own.

**Fix:** **Test:** a measure that catches a step in those three (e.g. the LFO stopped and the depth stepped: the output's largest sample-to-sample change), failing with the glide instant; a Full Reverb case.

## Interface (9: 2 Medium, 7 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the rests are #791-#794 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #791-#794.
- **Fixed:** 0.36.65: the panel menu's docking items are registered commands (src/commands.rs): `panel.undock`, `panel.undock_group`, `panel.move_next` (into the next group, as Move To lists them: `dock::next_group_for`), `panel.float`, `panel.dock`, `panel.close`, `panel.close_others` and `panel.maximize`, run through `App::exec`, which turns them into the request the menu item sends (`panel_command_request`) and carries it out (`run_panel_request`, split out of `handle_panel_request`). They act on the current panel (`extra.current_panel`): the one last clicked in (dock.rs) or whose menu was used; the editor when none was. ` is bound to Maximize Panel Group (src/shortcuts.rs), as the menu shows. docs/COMMANDS.md regenerated from `--list-commands` (8 rows added, the rest unchanged). Test: `issue461_panel_menu_items_are_commands` (src/tests_review.rs): every panel command is found by `commands::find`; a click on the Files tab makes Files current; Float, Dock, Move to the Next Group and Close act on it through `exec`; the ` key maximizes and puts back.
- **Note:** 2026-12-21: the fixer's own check, not a validation: without the click setting the current panel the test fails at "the panel clicked in is the current one"; without the ` binding, at "` maximizes"; with `exec` not routing panel commands, at "floated: Unknown command 'panel.float'"; with the fix it passes.
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: each of the three parts fails the test when undone; the current panel is wrong in several cases: #791-#794
- **Re-checked:** 2026-12-17, still present (`panel_menu` items are not commands) (high review of part 6)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

### - [x] 791. Clicking tab B in a group A|B makes A the current panel, so Close and Float Panel act on A (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the current panel is set after the tab row has handled the click, to the tab then active (`dock_group`, src/dock.rs), and also when the row switched tabs (a tab switches when the click ends, a frame after the press). Test: `issue791_clicking_a_tab_makes_that_panel_current` (src/tests_review.rs): a click on the inactive tab of a two-tab group makes it current, and Close Panel closes it and not the other.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the old order (the active tab read before the click) the test fails (Files current instead of Favorites); with the fix it passes.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dock.rs:1011`: `current_panel` is set to the group's active tab read before `tab_header_ex` handles the click.

**Fix:** Read the active tab after the click is handled. **Test:** click tab B, then panel.close: B closes.

### - [x] 792. After Close Panel (or a workspace switch or Reset) the panel commands bring the closed panel back (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: `panel_command_request` (src/layout.rs) takes a current panel the layout no longer holds (closed, or gone with a workspace switch or Reset) as none, so the panel commands act on the editor and bring nothing back. Test: `issue792_a_closed_panel_is_not_brought_back`: a panel clicked and closed, then Float, Undock, Dock and Undock Group: it stays closed.
- **Note:** 2026-12-22: the fixer's own check, not a validation: without the check the test fails at "panel.float does not bring Favorites back"; with the fix it passes.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/layout.rs:965`: `current_panel` stays on the removed panel, so undock, float, dock and maximize bring it back.

**Fix:** Clear it when the panel leaves the layout, or treat a panel the layout doesn't hold as the editor. **Test:** close a panel, then panel.float: nothing comes back.

### - [x] 793. Maximize (`) can never reach the editor again once a panel was clicked (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: a press in the editor makes the editor the current "panel" again (src/layout.rs, beside `editor_rect`; a floating panel over the editor does not count), so Maximize (`) reaches the editor. Test: `issue793_a_click_in_the_editor_makes_it_current_again`: a panel clicked, then the editor: none current, and ` maximizes the editor (no panel left in the live layout).
- **Note:** 2026-12-22: the fixer's own check, not a validation: without the reset the test fails at "the editor is current again"; with the fix it passes.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dock.rs:1011`: `current_panel` is only ever set to Some; a click in the editor never sets None, against the commands' docs.

**Fix:** Set None on a click in the editor. **Test:** click a panel, then the editor, then `: the editor maximizes.

### - [x] 794. panel.move_next with no current panel or no other group says "Unknown command" (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: `panel_command_request` returns a message when it can't act: Move Panel to the Next Group with no current panel says there is no panel to move, and with no other group that there is none to move it into; `App::exec` passes the message on (it said "Unknown command 'panel.move_next'"), and routes only the eight panel commands (src/layout.rs, src/commands.rs). Test: `issue794_move_next_says_why_it_cannot` (both cases).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the old "Unknown command" answer the test fails; with the fix it passes.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/layout.rs:925`: `panel_command_request` returns None there, so `exec` reports "Unknown command 'panel.move_next'".

**Fix:** Return a real message (nothing to move, or no other group). **Test:** the command's message in both cases.

### - [x] 803. Undo doesn't restore an effect setting changed in a file's Rack Effect window (Medium)

- **Status:** Fixed in part, see #811
- **Fixed:** 0.37.1: a file keeps its rack with each history step (`AudioFile::rack_hist`); an edit in a Rack Effect window becomes an "Effects Rack" step when the drag or edit ends (`rack_catch_up`, from the frame and before Undo), with the same audio, so Undo and Redo restore effect settings; a file whose saved step and current step share the audio, markers and format is not marked changed by it (src/app.rs, src/layout.rs). Test: `issue803_undo_takes_back_a_rack_effect_window_edit` (src/tests_review.rs: with the Rack Effect window open, Amplify's gain changed through the window's own write, `rack_set(t, slots, None)`; Undo: the old gain; Redo: the new one; the file stays saved. A mouse drag on the slider, as first written, missed it on CI's machines; the stress test's C1 drives the real sliders). Stress re-run: C1 "Undo and Redo of effect panel changes": of 36 changes, Undo and Redo restored all (in 0.37.0 none in ten effects).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the catch-up removed, Undo leaves the gain at 7.5 dB and the test fails; with the old `dirty()`, "a rack edit leaves the file saved" fails; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: both catch-up calls removed (layout.rs:472, app.rs:3175) or the rack restore on Undo removed (app.rs:801) fail at "Undo brings the old gain back". Not proven: the new `dirty()`: the test checks it before any step exists; while the Rack Effect window has keyboard focus no step is made until Undo (#811)

`src/rack.rs`, `src/dsp.rs` (`Effect::ui`): a slider or number changed in the Rack Effect window of a file's rack changes the effect at once, but makes no history step: Edit > Undo answers "Ready" and the setting stays (Amplify's Gain 0 → 12 dB, Undo: still 12 dB; Phaser's Stages 8 → 12, Undo: still 12). Driving every built-in effect's panel, Undo restored none of the changes in Amplify, Parametric Equalizer, DeHummer, Phaser, Graphic Equalizer, Notch Filter, Scientific Filter, Loudness Meter, Loudness Radar Meter and Automatic Pitch Correction. Changes stick and nothing panicked; frames stayed under 9 ms and the sound played on without a gap.

**Reproduce:** `audiocraft --stress OUT`, row "C1 Undo and Redo of effect panel changes (a file's rack)".

**Fix:** Record a rack step when a panel drag or edit ends (one step per gesture, as track racks in a session do, or a rack history of the file's own), so Undo and Redo restore effect settings. **Test:** Amplify's Gain dragged in the Rack Effect window, Undo: the old gain; Redo: the new one.

### - [ ] 811. While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step (Medium)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #803
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

The per-frame `rack_catch_up(down)` does not run while `typing` is true, and a probe shows `typing=true` while the Rack Effect window is open. So the step is made only by Undo's own catch-up. #803's test checks "a rack edit leaves the file saved" (`dirty()`) before any step exists and passes for the wrong reason (`saved_pos != Some(hist_pos)` put back still passes). In the app, an audio edit made while the window keeps focus swallows the rack change into its step.

**Fix:** Make the catch-up independent of keyboard focus (on the window's change, not on the frame's typing state). **Test:** a rack edit with the window focused, then an audio edit: two steps; Undo once takes back only the audio edit; `dirty()` checked after the step exists.

### - [ ] 813. The lane picker walks the effect's parameter list as JSON every frame for each shown lane (Low)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #802
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`lanes::select_combo` calls `lane_problem` → `auto_params()`, a serde_json walk, every frame for each shown lane. It is on the interface thread, so a cost, not a real-time problem.

**Fix:** Work out the lane problems when the lanes or the chain change and keep them. **Test:** none needed beyond the #802 tests; a count of `auto_params` calls per frame.

## Tests and startup (9: 1 Medium, 8 Low)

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

### - [x] 785. #767's test `a_close_during_a_hand_over_answers_no` races (Low)

- **Status:** Fixed
- **Fixed:** 0.38.1: the test takes the closing flag's lock before it reads what was handed over, as `forget` does before `taken_after_close` in the app: the answering thread holds that lock from its "ok" until the files are sent, so they are there (read at once, the test could look before the send). The app's order was already right (src/instance.rs, test only).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with a 50 ms pause put between the "ok" and the send, the test passes with the fix and fails without it ("an answered one no frame took is given after the close": nothing yet); with the fix it passed 50 runs in a row while a second test process ran the suite.
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/instance.rs:751`: the server writes "ok" before `tx.send`, and `taken_after_close` uses `try_iter`, which doesn't wait, so the test can check before the file arrives.

**Fix:** Wait for the file (a bounded `recv_timeout`) before checking. **Test:** the test passes 50 runs in a row under load.

### - [ ] 808. Test switches kept per thread (OWN_BUILDER, BUILD_REFUSED_TEST, LOST_AFTER_TEST) don't reach #799's pool workers (Low)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`src/dsp.rs:4736-4760`: these test switches are thread-locals. In a test with two or more live tracks the pooled tracks run on workers, use the global builder and ignore the switches, so such a test quietly measures something else. Today's #800 and #802 tests use one track and are not affected.

**Fix:** Give the switches to the session or chain instead of the thread, or make the pool honour them. **Test:** a two-track test with `BUILD_REFUSED_TEST` set: both tracks see the refusal.

### - [ ] 812. #804's test depends on timing, and its comment says 300 ms where the assert is 100 ms (Low)

- **Status:** Open
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #804
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

The #804 test sleeps 60 ms per step and asserts the median lag over 3 s is under 100 ms, so it can fail on a loaded CI machine; its doc comment still says "within 300 ms after three seconds".

**Fix:** Drive the player with a fake clock instead of sleeps (or allow margin as on CI), and make the comment match the assert.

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
