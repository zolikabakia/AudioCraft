# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-22: 43 open issues** (0 High, 10 Medium, 33 Low; 16 open, 2 fixed in part, 25 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 765 | Audio engine | Medium | From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) | Fixed | 2026-12-21 | 2026-12-22 |
| 781 | Audio engine | Medium | A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again | Fixed | 2026-12-21 | 2026-12-22 |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed | 2026-12-21 | 2026-12-22 |
| 800 | Audio engine | Medium | Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always | Fixed | 2026-12-21 | 2026-12-22 |
| 806 | Audio engine | Medium | The allocation count misses #799's pool workers, and each worker grows its scratch buffers during playback | Fixed | 2026-12-22 | 2026-12-22 |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Fixed | 2026-12-22 | 2026-12-22 |
| 809 | Audio engine | Low | #800's one-request-out rule and Phase Correction's retune have no test that fails without them | Fixed | 2026-12-22 | 2026-12-22 |
| 814 | Audio engine | Low | #781's top-up of the multitrack chains (tracks, master, clips) has no test that fails without it | Fixed | 2026-12-22 | 2026-12-22 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 768 | Security and network | Low | When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) | Fixed | 2026-12-21 | 2026-12-22 |
| 789 | Security and network | Low | Any event-loop error is reported as "could not open its window", listing the start's own files as not opened | Fixed | 2026-12-21 | 2026-12-22 |
| 815 | Security and network | Low | An error at the first frame is reported as "stopped because of an error": #789's window flag is set before anything is shown | Fixed | 2026-12-22 | 2026-12-22 |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Fixed | 2026-12-14 | 2026-12-22 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 784 | Files: open, import, export | Low | A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker | Fixed | 2026-12-21 | 2026-12-22 |
| 816 | Files: open, import, export | Low | A decode already running when #784's `forget` is called puts the old render's picture back | Fixed | 2026-12-22 | 2026-12-22 |
| 818 | Files: open, import, export | Low | #783's stamp re-reads files up to 64 MB even when no overview is saved | Fixed | 2026-12-22 | 2026-12-22 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 801 | Effects and plug-ins | Medium | Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding | Fixed | 2026-12-21 | 2026-12-22 |
| 805 | Effects and plug-ins | Low | Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms | Fixed | 2026-12-22 | 2026-12-22 |
| 810 | Effects and plug-ins | Low | #801's test can't tell a Chorus or Flanger depth jump, or a Center Channel level jump, from a glide | Fixed | 2026-12-22 | 2026-12-22 |
| 817 | Effects and plug-ins | Low | Several Convolution Reverbs still do their block-fill FFTs in the same block: #805's staggering of instances isn't done | Fixed | 2026-12-22 | 2026-12-22 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 803 | Interface | Medium | Undo doesn't restore an effect setting changed in a file's Rack Effect window | Fixed | 2026-12-21 | 2026-12-22 |
| 811 | Interface | Medium | While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step | Fixed | 2026-12-22 | 2026-12-22 |
| 813 | Interface | Low | The lane picker walks the effect's parameter list as JSON every frame for each shown lane | Fixed | 2026-12-22 | 2026-12-22 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 808 | Tests and startup | Low | Test switches kept per thread (OWN_BUILDER, BUILD_REFUSED_TEST, LOST_AFTER_TEST) don't reach #799's pool workers | Fixed | 2026-12-22 | 2026-12-22 |
| 812 | Tests and startup | Low | #804's test depends on timing, and its comment says 300 ms where the assert is 100 ms | Fixed | 2026-12-22 | 2026-12-22 |
| 819 | Tests and startup | Low | Three cycle-1 fixes have parts no test checks: #787's caller, #782's clearing and Convert Preview's forget | Fixed | 2026-12-22 | 2026-12-22 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (9: 6 Medium, 3 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 765. From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #814 (with #781) (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #814 (with #781).
- **Fixed:** 0.38.1: the rest is #781 (fixed in the same version): an empty reserve is refilled by the interface each frame, so also a lost answer whose refill copy is lost with it is asked again.
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #781.
- **Fixed:** 0.36.48: a request made while the slot's reserve is empty carries `BuildTag::refill`; the effect builder then sends a copy of the settings back after the answer (the copy made on its own thread, with a `Gain` stand-in as its processor), and `Chain::take_built` files that copy in the empty reserve (never taken as an answer). So the reserve a lost answer's request took is refilled, and every later loss is asked again too; nothing is copied on the audio thread (src/dsp.rs). Test: `issue765_a_second_lost_rebuild_answer_is_asked_again_too` (src/tests_review.rs): a GraphicEq rebuild's answer lost, asked again (no allocation) and taken with the reserve refilled, then a second answer lost: asked again (no allocation) and taken. #749's test counts the reserve copies apart from the answers, all its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `refill` always false in `request_rebuild`, or the copy not filed in `Chain::take_built`, or the builder not making the copy, the test fails at "the answer is taken and the reserve refilled"; with that in-between check loosened and `refill` false, it fails at "the second loss: asked again after the limit" (the freeze); with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1); brought in by #749's fix (0.36.29), the #593 freeze back
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #781: the file rack proven, the multitrack path not (#814)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the refill request switched off the test fails (the copy refills the reserve); but the copy travels on the same answer queue, so losing both still freezes the lane: #781

`src/dsp.rs:5108`: the lost path in `Chain::request_rebuild` takes `reserves[i]`; once used, `None => return false` refuses every block. Only `fill_spares` (an interface edit) or an answer arriving while the spare is already full (`dsp.rs:4948`) refills it, and after a loss the re-asked answer lands in the empty spare. Case: a GraphicEq with automated gain, two scrubs during playback (each scrub's temporary cache takes and drops an answer): after the second loss the EQ stays at its old settings for the rest of playback.

**Fix:** Refill the reserve off the audio thread (the builder or drop thread hands a copy back with the next answer, or the interface tops it up each frame as it does the spares). **Test:** two losses in a row: the third request is still made and an answer taken, with no copy on the audio thread.

### - [x] 781. A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #814 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #814.
- **Fixed:** 0.38.1: the interface tops up every live chain's empty rebuild reserve from the slot's own settings each frame while playing (`Chain::top_up_reserves` in src/dsp.rs, `ChainCache::top_up_reserves` in src/session.rs, `Engine::top_up_reserves` in src/engine.rs, called from `App::sync_engine`): a lost answer whose refill copy was lost with it no longer leaves the slot with neither spare nor reserve, and the copy is still never made on the audio thread. Tests: `issue781_an_answer_lost_with_its_reserve_copy_is_still_asked_again` (a GraphicEq: the answer, then the answer and its refill copy, taken by another thread; after the top-up the lane is asked again past the limit with no allocation and its answer taken) and `issue781_the_interface_refills_a_playing_chains_reserve` (a playing file's rack chain, its reserve emptied: the next frame refills it), src/tests_review.rs.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the top-up doing nothing both tests fail ("a reserve is made on the interface thread", "the next frame refills it"); with the call taken out of `sync_engine` the second fails; with the fix both pass.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 1); the rest of #765
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the Chain top-up made a no-op (dsp.rs:5260) and the call out of `App::sync_engine` (app.rs:4912) each fail the #781 tests. Not proven: the multitrack cache's top-up (engine.rs:1892) removed still passes every #781/#765/#749/#593 test (#814)
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dsp.rs:4679` / `src/dsp.rs:5173`: the builder sends the reserve's refill copy on the same answer queue right after the answer. Whatever drops the answer (a scrub's temporary ChainCache draining the queue) drops the copy too; the live chain then has neither spare nor reserve, `request_rebuild` returns false on every block after `LOST_AFTER`, and an automated EQ or curve lane stays frozen until the next interface edit.

**Fix:** When the reserve and spare are both empty and the answer is lost, get a copy another way (a refill-only job to the builder, or the interface thread's `fill_spares` on its next update), never a clone on the audio thread. **Test:** the answer and its refill copy both taken by another thread: the lane is still rebuilt later.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #806, #807 and #808 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #806, #807 and #808.
- **Fixed:** 0.37.1: live playback renders tracks on a pool of real-time workers (`LivePool` in src/session.rs: logical processors - 1, at most 15, started once on the interface thread with the chain cache; raised priority, spin then park; the audio thread takes tracks too and waits for the last; nothing started or allocated per block). Tracks with a hosted plug-in, or clips with effects of their own, stay on the audio thread. Frees from the audio thread now go to a dropper thread with a queue of its own (4096 slots): they shared the builder's queue, which 64 tracks' rebuild requests kept full, so each replaced processor was freed on the audio thread. Tests: `issue799_live_tracks_render_on_the_pool_and_sound_the_same` (the workers render tracks, the sound is the same as on one thread) and `issue799_frees_never_wait_behind_a_full_build_queue` (src/tests_review.rs). Stress re-run: B2 64 tracks x 10 effects at 192 kHz: mean 1.29 ms of a 2.67 ms block (it was 9.6 ms), real-time headroom 2.06x (about 132 such tracks fit; it was 0.28x, about 18), 0 allocations on the audio thread (it was 13,618). 23 of 750 blocks are still over the deadline: every 32nd, where the session's Convolution Reverbs all transform their long partition at once (#805).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the pool switched off, the first test fails ("the pool's workers rendered tracks: 0"; 20 runs with 4 threads passed with it on); with frees put back into the build queue's place (freed here when it is full), the second fails (4 frees on the audio thread); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: pool creation off (session.rs:2451), `drop_later` and `drop_effect_later` freeing on the calling thread each fail their test; the claim/busy/generation protocol read, no race. Not covered: the pool's workers are not counted for allocations and grow their scratch on first use (#806); the audio thread spins without limit on the workers, a stall on Linux and macOS (#807)

`src/session.rs` (`ChainCache::parallel`, `render_mix`): offline renders (export, mixdown) spread the tracks over the cores, but live playback renders every track and its effects on the audio thread alone. A 192 kHz session of 64 tracks, each with ten built-in effects and two lanes moving, took 9.6 ms on average (27 ms at the 99.9th percentile) per 512-frame block of 2.67 ms: 0.28 of real time, so about 18 such tracks fit on this 32-thread computer and the rest glitches. Pre-rendering helps only tracks whose sound doesn't change (no lanes moving).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz".

**Fix:** Render independent tracks on a small pool of real-time worker threads started with the output (no thread started or allocation made per block), joining before the master; keep the master and sends on the audio thread. **Test:** the B2 session at 192 kHz renders each block within its deadline on a computer with 8 or more cores.

### - [x] 800. Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #809 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #809.
- **Fixed:** 0.37.1: a live chain has one rebuild request out at a time for any effect (`Chain::request_rebuild`: a lane moving each block asked for a processor a block, the builder fell behind and what its queue could not take was freed on the audio thread); the FFT Filter's new processor swaps its impulse response into the playing one (`Fir::retune_mut`) instead of replacing it; Automatic Phase Correction keeps its processor when only its settings move (`retune`) and makes its history at full length in `prepare` (src/dsp.rs, src/fx2.rs, src/fx3.rs). Together with #799's dropper. Test: `issue800_live_effects_with_moving_lanes_allocate_nothing` (src/tests_review.rs: every built-in effect alone on a track with lanes on four settings, 100 blocks after a warm-up: no allocation). Stress re-run: B2's session 0 allocations on the audio thread in 750 blocks (13,618 in 0.37.0).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the one-request-out rule removed, 9 effects allocate; with the FFT Filter swap removed, it allocates 225 times; with Phase Correction's `retune` removed, 336; with its old `prepare` length, 84; with the fix none.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the FFT Filter swap back on the cloning `retune` (fx2.rs:982) fails ("FFT Filter: 225"); Phase Correction's old `prepare` length (fx3.rs:946) fails (56). Not proven: the one-request-out rule (dsp.rs:5263) and Phase Correction's `retune` (fx3.rs:938): with either undone the test still passes (#809)

`src/dsp.rs` (and the effects' processors): the live path is meant to allocate nothing on the audio thread (REVIEW items 22, 295). Rendering one track at 48 kHz, 512-frame blocks, after a warm-up: an FFT Filter with a lane moving allocated 108 times in 50 blocks, and Automatic Phase Correction 28 times in 50 blocks with no lane at all. In the 64-track session the audio thread allocated 13,618 times in 750 blocks.

**Reproduce:** `audiocraft --stress OUT`, row "B2 …": "… allocations on the audio thread" (any session with either effect playing).

**Fix:** Find the allocations (the FFT Filter's rebuild for a moved point, Automatic Phase Correction's per-block buffers) and keep their buffers between blocks or hand the work to the effect builder. **Test:** each built-in effect, alone on a track with a lane on each setting, renders 100 blocks with no allocation after the first few.

### - [x] 806. The allocation count misses #799's pool workers, and each worker grows its scratch buffers during playback (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the live pool's workers mark themselves as doing the audio thread's work (`alloc_count::mark_audio_worker`; their allocations add up in `alloc_count::audio_workers`), and each worker makes its scratch buffers (2 channels x 8,192 frames, `Scratch::with_room`) before it counts and before `LivePool::new` returns (it waits for every worker to be ready, on the interface thread), so nothing grows in the middle of playback (src/alloc_count.rs, src/session.rs). The stress test's B2 adds the workers' allocations to the audio thread's ("on the audio thread and its track workers"). Test: `issue806_the_pools_workers_allocate_nothing_while_playing` (src/tests_review.rs: 16 tracks whose clips render on their own (a pan envelope) through part-wet racks; the first block without the pool makes the tracks' buffers; then neither the audio thread nor any worker allocates).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the worker's scratch made empty again (`Scratch::default`) the test fails with 90 allocations on the workers; with that and the workers not marked it passes (the marking is what makes them seen); with the fix it passes (three runs).
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`src/alloc_count.rs` counts per thread. Since #799 the live tracks render on `LivePool` workers, so the stress test's B2 "0 allocations on the audio thread" and `part_b_short`'s assert no longer see the track rendering at all: part of the drop from 13,618 to 0 is work moved to threads nobody counts. Each worker's `Scratch::default()` also grows its buffers on first use (src/session.rs `LivePool::work`), which allocates in the middle of playback.

**Fix:** Count the pool's workers with the audio thread (mark them like the audio thread), size each worker's scratch when the pool is made. **Test:** B2 small with two or more tracks: no allocations on the audio thread or any worker after the first block.

### - [x] 807. The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the plan's "silence for a claimed track past the budget" was not done: a claimed track's worker is still writing its chain, its buffer and its signal slot, and the next block clears and refills those same lists (and may replace the `Mix` it reads), so leaving it behind is a data race; making it safe means giving each track's work its own lists. Done instead: the workers ask for the audio thread's urgency on Linux (real-time FIFO at a low priority, where the system allows it) and macOS (the user-interactive class) as on Windows (`raise_priority`); the audio thread's wait spins briefly, then gives the processor away (`yield_now`: on a busy machine the worker put aside may need this very core); and a block whose wait outlasts the block's own time is counted as a dropout (`LivePool::take_late`, `ChainCache::take_late`, `Shared::late_blocks`), shown in the CPU readout's tip (its colour turns to a warning) and said once in the console per rise (`App::watch_late_blocks`) (src/session.rs, src/engine.rs, src/app.rs, src/layout.rs). Tests: `issue807_a_worker_held_past_the_block_is_counted_as_late` (a test hook holds each worker 30 ms on every track it claims: the blocks are counted late) and `issue807_late_blocks_are_said_in_the_console` (src/tests_review.rs).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the count taken out the first test fails at "a block that waited past its time is counted as late"; with the console watch not called the second fails; with the fix both pass. The priority calls by reading (on GitHub's Linux machines no real-time rights are given: the call is refused and the thread stays as it was).
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`LivePool::render` (src/session.rs) waits with `while busy != 0 { spin_loop() }`. `raise_priority` works only on Windows, so on Linux and macOS a worker at normal priority that is pre-empted mid-track holds up the audio callback for as long as the scheduler keeps it off; before #799 that track ran on the audio thread itself. Case: Linux, a loaded machine, two or more pooled tracks: dropouts.

**Fix:** Raise the workers' priority on Linux and macOS too (or join the audio thread's work group), and bound the wait: past the block's budget the audio thread renders the unclaimed tracks itself or outputs silence for them and reports it. **Test:** a worker held up on purpose: the callback returns within its deadline.

### - [x] 809. #800's one-request-out rule and Phase Correction's retune have no test that fails without them (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: tests for #800's two parts (no code change): `issue809_a_moving_lane_has_one_rebuild_request_out` (the builder held, a lane moving for 20 blocks: one request sent, not one per block) and `issue809_phase_correction_keeps_what_it_learned_through_a_rebuild` (Automatic Phase Correction learns a 20-sample lag between the channels; a rebuild answer for a range within the same samples is taken: the channels stay lined up; replaced, it starts over with them 0.17 apart) (src/tests_review.rs; builder counters `dsp::builder_counts`, tests only).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the one-request-out rule switched off the first test counts 20 requests; with Phase Correction's `retune` returning false the second fails ("the channels stay lined up after the rebuild: 0.17"); with the code as it is both pass.
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #800
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

With the one-request-out rule switched off (src/dsp.rs:5263) the #800 test passes 5 of 5 runs, as does `part_b_short`; with Phase Correction's `retune` returning false (src/fx3.rs:938) it passes 3 of 3. The builder's note claimed 9 effects and 336 allocations; that is not reproduced, likely because the dropper now takes the frees. Both parts read as harmless, but nothing guards them.

**Fix:** **Test:** fill the builder's queue (several lanes moving at once) and count the audio thread's allocations with the rule on and off; and a Phase Correction lane that moves: no allocations.

### - [x] 814. #781's top-up of the multitrack chains (tracks, master, clips) has no test that fails without it (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: test (no code change): `issue814_the_interface_refills_the_sessions_chains_reserves` (src/tests_review.rs): the demo session plays with a Graphic EQ on track 1 and on the Master; their live chains' reserves are taken away (`Engine::with_cache`, tests only); the next frame refills both.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with `s.cache.top_up_reserves()` taken out of `Engine::top_up_reserves` the test fails (neither is refilled); with the code as it is it passes.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #781
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

Removing `s.cache.top_up_reserves()` (src/engine.rs:1892) still passes every #781, #765, #749 and #593 test: they all use the file rack. The multitrack track, master and clip chains, where automation lanes most often run, are covered only by reading.

**Fix:** No code change needed if the read holds. **Test:** a multitrack track with an automated GraphicEq; take its reserve and answer away (`AnswerThief`), run `Engine::top_up_reserves` via the interface frame; the lane is rebuilt later. Must fail with engine.rs:1892 removed.

## Security and network (4: 4 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [x] 768. When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #815 (with #789) (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #815 (with #789).
- **Fixed:** 0.38.1: the rest is #789 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #789.
- **Fixed:** 0.36.61: when the window can't open, `main` builds the message with `window_failed_message` (why, this start's own files and those handed over meanwhile, and what may help) and `tell_window_failed` tells it: a note `start-error.txt` in the settings folder (`write_start_note`), the terminal if one started AudioCraft, and on Windows a message box (not for `--screenshot` runs) that names the note. Test: `window_failed_tests::the_person_is_told_which_files_were_not_opened` (src/main.rs): the message names the error and both kinds of files, and the note holds it.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with the handed-over files left out of the message the test fails; the failure path in `main` (the window failing to open) can't run in a test: by reading, as the issue allows.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #346
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #789, is itself fixed in part (#815)
- **Note:** 2026-12-21, validation (the review session) at `1c9eeaaa`: leaving the handed-over files out of the message fails the test (the helper; main's failure path by reading); the message is wrong for other event-loop errors: #789
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:567`: `console::capture_error_output()` (line 488) already points stderr at an in-app pipe; `attach_parent_console()` afterwards doesn't point it back, the pipe's reader copies only to the original stderr (none for an Explorer start), and `main` returns at once. Case: a broken GPU driver, a double-click handed song.wav over meanwhile: the file is lost without a word.

**Fix:** Tell the person without stderr (a native message box on Windows, a log file), or write to the saved original handle and flush before returning; name this start's own files too. **Test:** the message is built by a function the failure path calls and reaches the chosen sink (by reading if no sink is testable).

### - [x] 789. Any event-loop error is reported as "could not open its window", listing the start's own files as not opened (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #815 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #815.
- **Fixed:** 0.38.1: `main` notes when `run_native` made the app (`WINDOW_OPENED`, src/main.rs), and `window_failed_message` takes it: an error after the window opened is told as "AudioCraft stopped because of an error", names only the handed-over files no frame took (this start's own were opened) and gives no graphics-driver advice; a window that could not open is told as before. Test: `window_failed_tests::an_error_after_the_window_opened_is_told_as_such`; #768's test kept.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the flag ignored (always "could not open") the test fails; with the fix it passes. That the flag is set in `run_native`'s app creator is by reading (the event loop can't run in a test).
- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #768
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: `window_failed_message` ignoring `opened` (main.rs:658) fails `an_error_after_the_window_opened…`; but `WINDOW_OPENED` is set in eframe's app creator, before the first frame, so a driver that fails at the first present still gets the wrong message (#815, from the review)
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/main.rs:613`: `run_native` returns Err for any event-loop error, but the message always says the window could not open and lists the start's own files as not opened.

**Fix:** Tell the window failing to open apart from a later error, and word each. **Test:** the message for an error after the window opened.

### - [x] 815. An error at the first frame is reported as "stopped because of an error": #789's window flag is set before anything is shown (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the window counts as open when a frame after the first begins (`note_window_shown`, called from `App::ui` once egui has completed a frame: eframe draws again only after the first was presented), not when the app is made nor during its first frame, which the plan's "first completed update" still was: a driver that fails at the first present is still told as the window failing to open, with the renderer advice and every file named (src/main.rs, src/layout.rs). Test: `window_failed_tests::the_window_counts_as_open_after_its_first_frame` (an app made: not open; its first frame drawn: not open, and the message gives the renderer advice and names the start's file; the second frame: open). `Harness::from_app` added for it.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the flag set at any frame the test fails at "its first frame drawn: not shown yet"; with the fix it passes (#768's and #789's tests too).
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #789
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

`WINDOW_OPENED` (src/main.rs:633) is set when eframe calls the app creator, after the GL/wgpu context exists but before the first frame is presented. A driver that fails at the first present or surface configure makes `run_native` return Err with `opened == true`: no `AUDIOCRAFT_RENDERER` advice, and the files the person opened aren't listed although none opened.

**Fix:** Set the flag from `App::update` on its first completed call (one `AtomicBool::store` guarded by a `first_frame` bool), not in the creator. **Test:** `window_failed_message` with the state "created, no frame" gives the renderer advice and names the start's own files; a harness check that the flag is false until the first `update`.

## MCP (0)

## Files: open, import, export (5: 5 Low)

### - [x] 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #816 (with #784) (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #816 (with #784).
- **Fixed:** 0.38.1: the rest is #784 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #784.
- **Fixed:** the code change came with #688 (0.36.4): the stopped-playhead seeker (`FrameSeeker`) takes its movie from `video::shared_movie`, keyed by (path, size, modification time), so a video re-rendered in place is opened anew with its own index; the `OpenMovie` cache by path the issue names is gone. 0.36.53 adds the check at the seeker itself. Test: `issue694_the_seeker_reads_a_video_rerendered_in_place` (src/video.rs): a seeker shows a frame of clip.mp4 (H.264), the file is replaced in place by another render (AV1, another size), asked again: the frame equals the new file's own decode, not the old one's. A same-size rewrite within one time tick is still taken for the old file (as #766 was for overviews).
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `shared_movie` keyed by the path alone (the bug as reported) the test fails at "the new render's frame, from its own index"; with the code as it is it passes.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #784, is itself fixed in part (#816)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the movie cache keyed by the path alone the test fails; but the test clears `seeker.asked` by hand, which no import does, so the app still shows the old frame: #784

`src/video.rs:764` (`OpenMovie`) keeps its cached movie whenever the path is the same, so the seeker keeps the old sample table: a shorter file gives no sharp frame, a longer one wrong pictures.

**Fix:** Key the cache on (path, length, modified time), or clear it when an import of that path starts. **Test:** A seeker asked for a path whose length changed reopens it.

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 784. A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #816 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #816.
- **Fixed:** 0.38.1: `FrameSeeker::forget(path)` (src/video.rs) drops what was asked and the picture kept for that video; `start_video_import` (src/app.rs) and Convert Video Preview to Rec.709 (`convert_video_color`, src/extras.rs) call it, so a video imported again (re-rendered in place) or converted has its paused frame decoded anew. Test: `issue784_importing_again_resets_the_paused_frame` (src/video.rs): a seeker shows a frame of clip.mp4, the file is replaced by another render and `start_video_import` runs (nothing touches `asked`): the seeker wants the frame again, the old picture is gone, and the next frame is the new render's.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the call taken out of `start_video_import` the test fails at "the import makes the paused frame be asked again"; with the fix it passes. The call in `convert_video_color` by reading.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #694
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: `s.forget(&path)` removed (app.rs:2634) fails the #784 test; but a decode already running for the old render can put the old picture back after `forget` (#816, from the review)
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/video.rs:941` / `src/dock.rs:1248`: `FrameSeeker::request` and `wants` treat the same path and time as already asked, and `latest` keeps the old picture; only `sessions.rs:153` resets `extra.seeker`, never a video import. #694's test clears `seeker.asked` by hand, a step the app never takes.

**Fix:** Reset `extra.seeker` (or its `asked` and `latest`) when a video import starts and on Convert Video Color. **Test:** through the import itself, without touching `seeker.asked`.

### - [x] 816. A decode already running when #784's `forget` is called puts the old render's picture back (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the frame seeker has a generation (`era`): every request carries the one it was asked in, `forget` moves it on (under the lock the picture is kept under) and clears what was asked, and the worker keeps a picture only if its generation is still current, checked under that lock: a decode running when the video is imported again drops the old render's picture (src/video.rs). Test: `issue816_a_decode_running_at_forget_drops_its_picture` (the worker held after a decode by a test hook, `forget`, released: no picture; a new request is answered).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the generation check ignored the test fails at "the old decode's picture is dropped"; with the fix it passes; #784's test passes.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #784
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

`FrameSeeker::forget` (src/video.rs:960) clears `asked` and `latest`, but a seeker thread in the middle of `decode_one` for the same path (old `Arc<Movie>`) then writes `latest = Some((path, old_frame))` after the forget; `frame_for` shows the old render until the new decode lands (visible with slow decoders such as DNxHR, #804).

**Fix:** Give the seeker a generation counter: `forget` bumps it, each job carries the generation it was sent with, the worker drops a result whose generation is old. **Test:** hold the worker inside a decode with a gate (as the other seeker tests do), `forget`, release: `frame_for` stays None until the new request is answered.

### - [x] 818. #783's stamp re-reads files up to 64 MB even when no overview is saved (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the stamp is taken only when overviews are saved (Preferences): the import and relink workers get the setting from the thread that starts them (`start_gated`, `start_relink`, src/imports.rs), so with saving off the file is read once, for its decode. An uncacheable file or a cache hit can't be told before the decode without reading the file (a stale cache file would otherwise never be replaced), so they keep the stamp. Test: `issue818_no_stamp_is_read_when_overviews_are_not_saved` (a count of stamps, tests only: off, an opened file takes none; on, it does).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the stamp taken always the test counts 2 stamps with saving off; with the fix none.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #783
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

src/imports.rs:104 and :124 call `peakcache::stamp` before every decode; the stamp is thrown away when `peaks_for_since` returns early (peak files off, an uncacheable file, a cache hit). Opening a 60 MB WAV from a NAS with peak files off reads it twice; with the overview saved, three times.

**Fix:** Ask `peakcache` first whether it will save (prefs on, cacheable, no hit) and compute the stamp only then; keep the after-decode stamp check as is. **Test:** with peak files off, a counting reader sees the file read once.

## Effects and plug-ins (5: 1 Medium, 4 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 801. Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #810 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #810.
- **Fixed:** 0.37.1: delay times glide (a one-pole over about 30 ms, per sample) with interpolated reads from lines made long enough for the whole range beforehand (`GlideLine`, `glide`, `read_behind` in src/dsp.rs): Delay, Echo and Analog Delay times, Chorus/Flanger depth and base delay (`ModDelay`), Studio, Full and Surround Reverb pre-delay taps; the Center Channel Extractor's level glides and its settings move without a rebuild (src/fx2.rs). Test: `stress::tests::issue801_moved_delays_glide` (each of these settings moved every block over a tone: no jump between neighbouring samples more than three times the largest the effect makes held at either end of its range). Stress re-run: B3 "clicks from settings moved each block": none of the 202 settings (in 0.37.0 Analog Delay Time 152 %, Chorus Depth 75 %, Delay Time 29 % ... of the peak). B3's measure now compares with the same effect held still, so FFT Filter points and Mastering High (flagged in 0.37.0) are not counted as clicks.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the glide made instant, the test fails for Delay, Analog Delay, Echo, Studio and Surround Reverb; with the Center Channel's `retune` removed it fails there; with ModDelay's old line resizing it fails for Chorus and Flanger; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the glide made instant (`glide()`, dsp.rs:5804) fails for Delay, Analog Delay time and spread, Echo, Studio and Surround Reverb (Full Reverb is the same processor, by a read). Not proven: the Chorus and Flanger depth and Center Channel level glides: with the glide instant the test still passes (#810)

`src/dsp.rs` (the delay-line effects' `set_auto` / `update`): a delay time moved by automation is taken as a new read position each block (64 frames), so the output jumps. Moved smoothly from its lowest to its highest value and back each half second over a tone, the largest jump between neighbouring samples reached (as a share of the output's peak; unchanged: 4-6 %): Analog Delay Time 152 %, Chorus Depth 75 %, Flanger Depth 65 %, Chorus/Flanger Depth 64 %, Echo Left 55 %, Analog Delay Spread 45 %, Studio Reverb Predelay 46 %, Full Reverb Predelay 40 %, Echo Right 39 %, Delay Time 29 %, FFT Filter points 24 %, Mastering High 35 %, and five more. No effect lost its state (tails ring on, #528 holds) and none gave NaN, infinite or subnormal samples.

**Reproduce:** `audiocraft --stress OUT`, row "B3 clicks from settings moved each block".

**Fix:** Glide delay times per sample toward the new value (a one-pole or a ramp over the block) with interpolated reads, as hardware delays do, and ramp other settings that change the sound abruptly. **Test:** each of these settings moved each block: no jump between neighbouring samples above twice the unchanged output's.

### - [x] 805. Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #817 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #817.
- **Fixed:** 0.38.1: a long room's tail now starts two of its 16,384-sample blocks into the response (the head, in 2,048-sample pieces, covers the first 32,768 samples), so each tail block has a whole block of time: when it fills only its forward transform is made, its pieces are summed a share at each call over the next block and transformed back once all are in, and it plays the block after (`Convolver::slices`, `slice_start`, `slice_advance`, `slice_back`; `accumulate` split into `push_spectrum` and `sum_parts`; src/fx2.rs). The same sound: the response is the same, only where it is cut moved. Tests: `a_long_rooms_tail_is_worked_out_a_slice_at_a_time` (src/tests.rs: the cathedral at 192 kHz in 512-frame calls: no call sums more than twice its share of the tail's 69 pieces; it summed all 69 in one) and `a_long_room_with_its_tail_in_big_pieces_matches_direct_convolution` (the sound against direct convolution, sample by sample; the new seam at 32,768 added to the samples checked). `audiocraft --stress` (2026-12-22), B2's 64 tracks × 10 effects at 192 kHz: 2 of 750 blocks over the deadline, the slowest 2.68 ms of 2.67 ms (it was 23, every 32nd, the slowest 5.3 ms); mean 1.26 ms.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the tail not sliced the slice test fails ("one 512-frame call summed 69 of the tail's 69 pieces (its share is 3)") and so does the direct-convolution test (the tail then comes a block early); with the fix both pass.
- **Found:** 2026-12-22, `audiocraft --stress` re-run after #799 (0.37.1), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: slicing off (fx2.rs:1379), `slice_advance` never called (:1739) and the old cut (:1256) each fail; 0 allocations over 1-3 channels and odd block sizes. Not done: the issue's staggering of instances; each reverb still does its block-fill FFTs in the same block, 2 late blocks remain in the stress test (#817)

`src/fx*.rs` (Convolution Reverb's processor): alone on a track at 192 kHz in 512-frame blocks it takes about 2 µs a block, then about 1.2 ms every 32nd block (16,384 frames), when its long partition is transformed. In the stress test's session (64 tracks, ten effects each, so about 14 Convolution Reverbs) all of them do that work in the same block: with tracks rendered on the live pool (#799) the session averages 1.3 ms of a 2.67 ms block, but blocks 31, 63, 95 ... take 4.6-5.0 ms (23 of 750 blocks over). Automatic Phase Correction does the same on a smaller scale (128 µs every 8th block).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz": the blocks over the deadline are every 32nd.

**Fix:** Spread the long partition's transform over the blocks before it is needed (non-uniform partitioned convolution with the large partitions computed a block at a time, or on a worker thread a partition ahead), and stagger the instances' phases. **Test:** a Convolution Reverb with a 2 s impulse at 192 kHz: no 512-frame block takes more than three times the median.

### - [x] 810. #801's test can't tell a Chorus or Flanger depth jump, or a Center Channel level jump, from a glide (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: tests (no code change): `stress::tests::issue810_a_jumping_depth_level_or_predelay_glides` jumps a Chorus's and a Flanger's depth and the Center Channel's level every 100 ms and compares the output's largest second difference (how sharply it bends from one sample to the next, which the running sweep barely changes and a jump in a delay's read position or a gain shows at once) with the effect held at either end: within three times; `issue801_moved_delays_glide` gained Full Reverb's pre-delay. A stopped sweep, as the plan said, sits at its zero, where the depth changes nothing; the second difference works with the sweep running.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with `glide` made instant the #810 test fails for Chorus (76.6 %), Flanger (74.7 %) and the Center Channel (41.6 %; held 3-5 %), and #801's for Delay, Analog Delay, Echo and the Studio, Full and Surround Reverb pre-delays; with the code as it is both pass.
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #801
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

With `glide()` made instant (src/dsp.rs:5804) the #801 test still passes for Chorus depth, Flanger depth and the Center Channel level: its measure can't separate them from the held-still LFO. What fails instead is the old ModDelay line resize and the removed Center Channel `retune` (src/fx2.rs:681), so the glide itself is shown only by reading. Full Reverb has no case of its own.

**Fix:** **Test:** a measure that catches a step in those three (e.g. the LFO stopped and the depth stepped: the output's largest sample-to-sample change), failing with the glide instant; a Full Reverb case.

### - [x] 817. Several Convolution Reverbs still do their block-fill FFTs in the same block: #805's staggering of instances isn't done (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: each long room's tail keeps its filled block (`ConvCh::snap`) and has its own place (`phase`, spread over the first half of the block after its own by the golden ratio, `next_phase`): there it makes the forward transform, sums its pieces over the next half block and transforms back (`slice_start`, `slice_forward`, `slice_advance`, `sum_to`, `slice_back`), so a session's reverbs, which fill their blocks together, work on different calls. The latency and the sound are unchanged: the same operations in the same order (a long room's output over uneven buffers hashed the same before and after, bit for bit). The pair transforms are shared with `block_out_pair` (`forward_pair`, `inverse_pair`, `write_half`: cleanup item 2) (src/fx2.rs). Test: `several_long_rooms_spread_their_work_over_the_calls` (src/tests.rs: 14 cathedrals at 192 kHz in 512-frame calls: the most work in a call, pieces summed plus four per transform, is at most twice the mean; all 14 outputs equal bit for bit). The direct-convolution and #805 tests pass.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with every instance at the same place (`phase` 0) the test fails (126 against a mean of 33.7); with the fix it passes.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #805
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

#805 spread the tail's pieces over calls, but every instance still does its remaining pieces plus an inverse and a forward 32768-point FFT per channel pair at the same block boundary, so N reverbs peak together. The stress test still shows 2 blocks over the deadline in the 64-track session; the test counts pieces, not the issue's timing measure.

**Fix:** Give each Convolver a phase offset (a global instance counter modulo the tail block count) so instances reach their block-fill on different calls, and spread the FFT pair itself as its own slice (forward on one call, inverse on the next) without changing latency or output. **Test:** 14 instances, one block size: the largest per-call work (pieces + FFTs) is at most 2× the mean; the output stays bit-identical to the direct convolution test.

## Interface (4: 2 Medium, 2 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 803. Undo doesn't restore an effect setting changed in a file's Rack Effect window (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: the rest is #811 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #811.
- **Fixed:** 0.37.1: a file keeps its rack with each history step (`AudioFile::rack_hist`); an edit in a Rack Effect window becomes an "Effects Rack" step when the drag or edit ends (`rack_catch_up`, from the frame and before Undo), with the same audio, so Undo and Redo restore effect settings; a file whose saved step and current step share the audio, markers and format is not marked changed by it (src/app.rs, src/layout.rs). Test: `issue803_undo_takes_back_a_rack_effect_window_edit` (src/tests_review.rs: with the Rack Effect window open, Amplify's gain changed through the window's own write, `rack_set(t, slots, None)`; Undo: the old gain; Redo: the new one; the file stays saved. A mouse drag on the slider, as first written, missed it on CI's machines; the stress test's C1 drives the real sliders). Stress re-run: C1 "Undo and Redo of effect panel changes": of 36 changes, Undo and Redo restored all (in 0.37.0 none in ten effects).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the catch-up removed, Undo leaves the gain at 7.5 dB and the test fails; with the old `dirty()`, "a rack edit leaves the file saved" fails; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: both catch-up calls removed (layout.rs:472, app.rs:3175) or the rack restore on Undo removed (app.rs:801) fail at "Undo brings the old gain back". Not proven: the new `dirty()`: the test checks it before any step exists; while the Rack Effect window has keyboard focus no step is made until Undo (#811)

`src/rack.rs`, `src/dsp.rs` (`Effect::ui`): a slider or number changed in the Rack Effect window of a file's rack changes the effect at once, but makes no history step: Edit > Undo answers "Ready" and the setting stays (Amplify's Gain 0 → 12 dB, Undo: still 12 dB; Phaser's Stages 8 → 12, Undo: still 12). Driving every built-in effect's panel, Undo restored none of the changes in Amplify, Parametric Equalizer, DeHummer, Phaser, Graphic Equalizer, Notch Filter, Scientific Filter, Loudness Meter, Loudness Radar Meter and Automatic Pitch Correction. Changes stick and nothing panicked; frames stayed under 9 ms and the sound played on without a gap.

**Reproduce:** `audiocraft --stress OUT`, row "C1 Undo and Redo of effect panel changes (a file's rack)".

**Fix:** Record a rack step when a panel drag or edit ends (one step per gesture, as track racks in a session do, or a rack history of the file's own), so Undo and Redo restore effect settings. **Test:** Amplify's Gain dragged in the Rack Effect window, Undo: the old gain; Redo: the new one.

### - [x] 811. While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.2: a rack change not yet in the history becomes its own "Effects Rack" step before an audio edit (`AudioFile::push` runs `rack_catch_up` first), and the frame's catch-up of the rack waits for the pointer only, not for keyboard focus (src/app.rs, src/layout.rs): the Rack Effect window holds the focus while open, and its edits waited for Undo; an audio edit in between took them into its own step. Tests: `issue811_a_rack_edit_is_its_own_step_before_an_audio_edit` (stress::Window: a real text field holds the focus, the window writes an edit: the next frame makes its step, the file stays saved with the step made; an audio edit is a second step; Undo once takes back only the audio edit) and `issue811_an_audio_edit_right_after_a_rack_edit_is_a_second_step` (src/tests_review.rs). `item257_rack_actions_are_commands` now lets a frame make the rack's step after setting the rack, as an edit in the rack does; its check (Apply is one step) is unchanged.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the frame's catch-up waiting on the keyboard focus again the first test fails at "the frame makes the rack's step"; with the catch-up taken out of `push` the second fails (3 steps, not 4); with the fix both pass.
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #803
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

The per-frame `rack_catch_up(down)` does not run while `typing` is true, and a probe shows `typing=true` while the Rack Effect window is open. So the step is made only by Undo's own catch-up. #803's test checks "a rack edit leaves the file saved" (`dirty()`) before any step exists and passes for the wrong reason (`saved_pos != Some(hist_pos)` put back still passes). In the app, an audio edit made while the window keeps focus swallows the rack change into its step.

**Fix:** Make the catch-up independent of keyboard focus (on the window's change, not on the frame's typing state). **Test:** a rack edit with the window focused, then an audio edit: two steps; Undo once takes back only the audio edit; `dirty()` checked after the step exists.

### - [x] 813. The lane picker walks the effect's parameter list as JSON every frame for each shown lane (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the lane picker keeps what it worked out about each lane (`lanes::lane_problem_kept`, keyed by the session's revision and a hash of the lane, its effect's name and the rack's instances; `select_combo` takes the revision): a frame with nothing changed walks no effect's settings (src/lanes.rs, src/ui_multi.rs). Test: `issue813_the_lane_picker_keeps_its_lane_checks` (a count of `auto_params` calls, tests only: the picker drawn again walks none; after a change it looks again).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the picker calling `lane_problem` again the test counts a walk on the second frame; with the fix none. #802's tests pass.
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

### - [x] 808. Test switches kept per thread (OWN_BUILDER, BUILD_REFUSED_TEST, LOST_AFTER_TEST) don't reach #799's pool workers (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: the test switches (a test's own effect builder, a refused queue, the time an answer is waited for) go into each block's work for the pool (`dsp::TestSwitches`, `test_switches`, `set_test_switches`; `BlockCtx::tests`, set on the worker before it renders), so a test with several live tracks measures its own builder on every track (src/dsp.rs, src/session.rs; tests only). Test: `issue808_the_pools_workers_take_the_tests_switches` (16 tracks with a lane moving, the queue refused: every track's request on every block reaches the test's builder and is refused, 96 of 96).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the worker not taking the switches the test counts 1 refusal of 96; with the fix 96.
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`src/dsp.rs:4736-4760`: these test switches are thread-locals. In a test with two or more live tracks the pooled tracks run on workers, use the global builder and ignore the switches, so such a test quietly measures something else. Today's #800 and #802 tests use one track and are not affected.

**Fix:** Give the switches to the session or chain instead of the thread, or make the pool honour them. **Test:** a two-track test with `BUILD_REFUSED_TEST` set: both tracks see the refusal.

### - [x] 812. #804's test depends on timing, and its comment says 300 ms where the assert is 100 ms (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: #804's test says what it checks: within 100 ms at the median after the first second, and within 200 ms where `CI` is set (GitHub sets it: a shared machine's load adds to every wait), still far from the 1.1 s it fell behind without the jumps (src/video.rs). A clock not tied to time was not done: the decoder's cost is real sleeps on its own thread and the stream blocks on its channel, so the test and the decoder would have to run in lockstep.
- **Note:** 2026-12-22: the fixer's own check, not a validation: by reading (a test change); locally the jump aimed at the playhead itself still fails it (145 ms), and it passed three runs in a row.
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #804
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

The #804 test sleeps 60 ms per step and asserts the median lag over 3 s is under 100 ms, so it can fail on a loaded CI machine; its doc comment still says "within 300 ms after three seconds".

**Fix:** Drive the player with a fake clock instead of sleeps (or allow margin as on CI), and make the comment match the assert.

### - [x] 819. Three cycle-1 fixes have parts no test checks: #787's caller, #782's clearing and Convert Preview's forget (Low)

- **Status:** Fixed
- **Fixed:** 0.38.2: tests (no code change): `instance::tests::a_long_list_is_spawned_as_several_starts` (2,000 names through `open_in_new_starts_with` with a fake spawner: several starts, every file once), `issue819_converting_a_reimported_video_early_keeps_its_sound` (a video imported, its sound closed, imported again and converted before the new sound came: the sound arrives, once) and `issue819_converting_the_preview_asks_the_paused_frame_again` (src/tests_review.rs).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the groups skipped (`vec![files.to_vec()]`) the first fails (1 start); with `video_sound = None` taken out of `start_video_import` the second fails (no sound); with the forget taken out of Convert Preview the third fails; with the code as it is all pass.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #787, #782, #784
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

(1) `open_in_new_starts_with` skipping the groups (src/instance.rs:622, `vec![files.to_vec()]`) still passes both #787 tests; (2) removing `video_sound = None` in `start_video_import` (src/app.rs:2631) passes every test, and would bring #695 back for a video imported again whose Convert comes before its sound; (3) the `forget` in Convert Preview (src/extras.rs:1209) has no test.

**Fix:** **Tests:** (1) a long list through `open_in_new_starts_with` with a fake spawner: more than one start; (2) import a video, import it again, Convert before the sound arrives: one sound, the new one; (3) Convert Preview: the seeker asks the paused frame again. Each must fail with its line undone.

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
