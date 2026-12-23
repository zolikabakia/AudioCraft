# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-23: 38 open issues** (1 High, 11 Medium, 26 Low; 16 open, 2 fixed in part, 20 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 765 | Audio engine | Medium | From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) | Fixed | 2026-12-21 | 2026-12-23 |
| 781 | Audio engine | Medium | A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again | Fixed | 2026-12-21 | 2026-12-23 |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed | 2026-12-21 | 2026-12-23 |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Fixed | 2026-12-22 | 2026-12-23 |
| 814 | Audio engine | Low | #781's top-up of the multitrack chains (tracks, master, clips) has no test that fails without it | Fixed | 2026-12-22 | 2026-12-23 |
| 820 | Audio engine | High | A panic while a pool worker renders a track freezes the whole app: the audio callback waits on it forever with the engine lock held | Fixed | 2026-12-22 | 2026-12-23 |
| 821 | Audio engine | Medium | #807: the audio callback still waits without bound on a late pool worker, so one late worker drops the whole output | Fixed | 2026-12-22 | 2026-12-23 |
| 822 | Audio engine | Medium | Adding a track during playback can drop blocks: #806's pool waits for its workers while the engine lock is held | Fixed | 2026-12-22 | 2026-12-23 |
| 823 | Audio engine | Low | Late blocks are measured from the wrong start, never reset, logged every frame under overload, and the engine link has no test | Fixed | 2026-12-22 | 2026-12-23 |
| 824 | Audio engine | Low | Exiting pool workers still count as audio workers, so their frees after a pool is dropped make the allocation checks flaky | Fixed | 2026-12-22 | 2026-12-23 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 818 | Files: open, import, export | Low | #783's stamp re-reads files up to 64 MB even when no overview is saved | Fixed | 2026-12-22 | 2026-12-23 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 805 | Effects and plug-ins | Low | Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms | Fixed | 2026-12-22 | 2026-12-23 |
| 817 | Effects and plug-ins | Low | Several Convolution Reverbs still do their block-fill FFTs in the same block: #805's staggering of instances isn't done | Fixed | 2026-12-22 | 2026-12-23 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 803 | Interface | Medium | Undo doesn't restore an effect setting changed in a file's Rack Effect window | Fixed | 2026-12-21 | 2026-12-23 |
| 811 | Interface | Medium | While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step | Fixed | 2026-12-22 | 2026-12-23 |
| 828 | Interface | Medium | Since #811 every key typed into a Rack Effect window's number field is its own Undo step | Fixed | 2026-12-22 | 2026-12-23 |
| 829 | Interface | Medium | Apply Effects Rack makes two Undo steps: one Undo brings the rack back on processed audio, so the effect plays twice | Fixed | 2026-12-22 | 2026-12-23 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 825 | Tests and startup | Low | #814's top-up of clip chains has no test | Fixed | 2026-12-22 | 2026-12-23 |
| 826 | Tests and startup | Low | #818's relink site has no test | Fixed | 2026-12-22 | 2026-12-23 |
| 827 | Tests and startup | Low | #817's test doesn't see the forward transforms land together | Fixed | 2026-12-22 | 2026-12-23 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (11: 1 High, 6 Medium, 4 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 765. From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #825 (with #781 and #814) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #825 (with #781 and #814).
- **Fixed:** 0.38.2: the rest is #814 (with #781) (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #814 (with #781).
- **Fixed:** 0.38.1: the rest is #781 (fixed in the same version): an empty reserve is refilled by the interface each frame, so also a lost answer whose refill copy is lost with it is asked again.
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #781.
- **Fixed:** 0.36.48: a request made while the slot's reserve is empty carries `BuildTag::refill`; the effect builder then sends a copy of the settings back after the answer (the copy made on its own thread, with a `Gain` stand-in as its processor), and `Chain::take_built` files that copy in the empty reserve (never taken as an answer). So the reserve a lost answer's request took is refilled, and every later loss is asked again too; nothing is copied on the audio thread (src/dsp.rs). Test: `issue765_a_second_lost_rebuild_answer_is_asked_again_too` (src/tests_review.rs): a GraphicEq rebuild's answer lost, asked again (no allocation) and taken with the reserve refilled, then a second answer lost: asked again (no allocation) and taken. #749's test counts the reserve copies apart from the answers, all its checks kept.
- **Note:** 2026-12-21: the fixer's own check, not a validation: with `refill` always false in `request_rebuild`, or the copy not filed in `Chain::take_built`, or the builder not making the copy, the test fails at "the answer is taken and the reserve refilled"; with that in-between check loosened and `refill` false, it fails at "the second loss: asked again after the limit" (the freeze); with the fix it passes.
- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1); brought in by #749's fix (0.36.29), the #593 freeze back
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #781, is itself fixed in part (#814)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #781: the file rack proven, the multitrack path not (#814)
- **Note:** 2026-12-21, validation (the review session, not the fixer) at `f304581c`: with the refill request switched off the test fails (the copy refills the reserve); but the copy travels on the same answer queue, so losing both still freezes the lane: #781

`src/dsp.rs:5108`: the lost path in `Chain::request_rebuild` takes `reserves[i]`; once used, `None => return false` refuses every block. Only `fill_spares` (an interface edit) or an answer arriving while the spare is already full (`dsp.rs:4948`) refills it, and after a loss the re-asked answer lands in the empty spare. Case: a GraphicEq with automated gain, two scrubs during playback (each scrub's temporary cache takes and drops an answer): after the second loss the EQ stays at its old settings for the rest of playback.

**Fix:** Refill the reserve off the audio thread (the builder or drop thread hands a copy back with the next answer, or the interface tops it up each frame as it does the spares). **Test:** two losses in a row: the third request is still made and an answer taken, with no copy on the audio thread.

### - [x] 781. A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #825 (with #814) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #825 (with #814).
- **Fixed:** 0.38.2: the rest is #814 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #814.
- **Fixed:** 0.38.1: the interface tops up every live chain's empty rebuild reserve from the slot's own settings each frame while playing (`Chain::top_up_reserves` in src/dsp.rs, `ChainCache::top_up_reserves` in src/session.rs, `Engine::top_up_reserves` in src/engine.rs, called from `App::sync_engine`): a lost answer whose refill copy was lost with it no longer leaves the slot with neither spare nor reserve, and the copy is still never made on the audio thread. Tests: `issue781_an_answer_lost_with_its_reserve_copy_is_still_asked_again` (a GraphicEq: the answer, then the answer and its refill copy, taken by another thread; after the top-up the lane is asked again past the limit with no allocation and its answer taken) and `issue781_the_interface_refills_a_playing_chains_reserve` (a playing file's rack chain, its reserve emptied: the next frame refills it), src/tests_review.rs.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the top-up doing nothing both tests fail ("a reserve is made on the interface thread", "the next frame refills it"); with the call taken out of `sync_engine` the second fails; with the fix both pass.
- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 1); the rest of #765
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #814, is proven for tracks and the Master, not clip chains (#825)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the Chain top-up made a no-op (dsp.rs:5260) and the call out of `App::sync_engine` (app.rs:4912) each fail the #781 tests. Not proven: the multitrack cache's top-up (engine.rs:1892) removed still passes every #781/#765/#749/#593 test (#814)
- **Note:** 2026-12-21: came back after a fix (validated the same day): left out of the next fix run, as the person asked

`src/dsp.rs:4679` / `src/dsp.rs:5173`: the builder sends the reserve's refill copy on the same answer queue right after the answer. Whatever drops the answer (a scrub's temporary ChainCache draining the queue) drops the copy too; the live chain then has neither spare nor reserve, `request_rebuild` returns false on every block after `LOST_AFTER`, and an automated EQ or curve lane stays frozen until the next interface edit.

**Fix:** When the reserve and spare are both empty and the answer is lost, get a copy another way (a refill-only job to the builder, or the interface thread's `fill_spares` on its next update), never a clone on the audio thread. **Test:** the answer and its refill copy both taken by another thread: the lane is still rebuilt later.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #821 (with #807) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821 (with #807).
- **Fixed:** 0.38.2: the rest is #806, #807 and #808 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #806, #807 and #808.
- **Fixed:** 0.37.1: live playback renders tracks on a pool of real-time workers (`LivePool` in src/session.rs: logical processors - 1, at most 15, started once on the interface thread with the chain cache; raised priority, spin then park; the audio thread takes tracks too and waits for the last; nothing started or allocated per block). Tracks with a hosted plug-in, or clips with effects of their own, stay on the audio thread. Frees from the audio thread now go to a dropper thread with a queue of its own (4096 slots): they shared the builder's queue, which 64 tracks' rebuild requests kept full, so each replaced processor was freed on the audio thread. Tests: `issue799_live_tracks_render_on_the_pool_and_sound_the_same` (the workers render tracks, the sound is the same as on one thread) and `issue799_frees_never_wait_behind_a_full_build_queue` (src/tests_review.rs). Stress re-run: B2 64 tracks x 10 effects at 192 kHz: mean 1.29 ms of a 2.67 ms block (it was 9.6 ms), real-time headroom 2.06x (about 132 such tracks fit; it was 0.28x, about 18), 0 allocations on the audio thread (it was 13,618). 23 of 750 blocks are still over the deadline: every 32nd, where the session's Convolution Reverbs all transform their long partition at once (#805).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the pool switched off, the first test fails ("the pool's workers rendered tracks: 0"; 20 runs with 4 threads passed with it on); with frees put back into the build queue's place (freed here when it is full), the second fails (4 frees on the audio thread); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rests #806 and #808 proven; #807 is itself fixed in part (#821)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: pool creation off (session.rs:2451), `drop_later` and `drop_effect_later` freeing on the calling thread each fail their test; the claim/busy/generation protocol read, no race. Not covered: the pool's workers are not counted for allocations and grow their scratch on first use (#806); the audio thread spins without limit on the workers, a stall on Linux and macOS (#807)

`src/session.rs` (`ChainCache::parallel`, `render_mix`): offline renders (export, mixdown) spread the tracks over the cores, but live playback renders every track and its effects on the audio thread alone. A 192 kHz session of 64 tracks, each with ten built-in effects and two lanes moving, took 9.6 ms on average (27 ms at the 99.9th percentile) per 512-frame block of 2.67 ms: 0.28 of real time, so about 18 such tracks fit on this 32-thread computer and the rest glitches. Pre-rendering helps only tracks whose sound doesn't change (no lanes moving).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz".

**Fix:** Render independent tracks on a small pool of real-time worker threads started with the output (no thread started or allocation made per block), joining before the master; keep the master and sends on the audio thread. **Test:** the B2 session at 192 kHz renders each block within its deadline on a computer with 8 or more cores.

### - [x] 807. The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #821 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821.
- **Fixed:** 0.38.2: the plan's "silence for a claimed track past the budget" was not done: a claimed track's worker is still writing its chain, its buffer and its signal slot, and the next block clears and refills those same lists (and may replace the `Mix` it reads), so leaving it behind is a data race; making it safe means giving each track's work its own lists. Done instead: the workers ask for the audio thread's urgency on Linux (real-time FIFO at a low priority, where the system allows it) and macOS (the user-interactive class) as on Windows (`raise_priority`); the audio thread's wait spins briefly, then gives the processor away (`yield_now`: on a busy machine the worker put aside may need this very core); and a block whose wait outlasts the block's own time is counted as a dropout (`LivePool::take_late`, `ChainCache::take_late`, `Shared::late_blocks`), shown in the CPU readout's tip (its colour turns to a warning) and said once in the console per rise (`App::watch_late_blocks`) (src/session.rs, src/engine.rs, src/app.rs, src/layout.rs). Tests: `issue807_a_worker_held_past_the_block_is_counted_as_late` (a test hook holds each worker 30 ms on every track it claims: the blocks are counted late) and `issue807_late_blocks_are_said_in_the_console` (src/tests_review.rs).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the count taken out the first test fails at "a block that waited past its time is counted as late"; with the console watch not called the second fails; with the fix both pass. The priority calls by reading (on GitHub's Linux machines no real-time rights are given: the call is refused and the thread stays as it was).
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the late count (session.rs:3302) and `watch_late_blocks` (app.rs:4933) each fail their test. Not done: the wait is still unbounded (session.rs:3290-3297), so a late worker drops the whole output (the callback holds the engine lock); the issue's deadline test doesn't exist (#821). Not proven: the link `late_blocks += take_late()` (engine.rs:595) and the Linux/macOS priority (by a read; SCHED_FIFO is refused without rights) (#823)
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`LivePool::render` (src/session.rs) waits with `while busy != 0 { spin_loop() }`. `raise_priority` works only on Windows, so on Linux and macOS a worker at normal priority that is pre-empted mid-track holds up the audio callback for as long as the scheduler keeps it off; before #799 that track ran on the audio thread itself. Case: Linux, a loaded machine, two or more pooled tracks: dropouts.

**Fix:** Raise the workers' priority on Linux and macOS too (or join the audio thread's work group), and bound the wait: past the block's budget the audio thread renders the unclaimed tracks itself or outputs silence for them and reports it. **Test:** a worker held up on purpose: the callback returns within its deadline.

### - [x] 814. #781's top-up of the multitrack chains (tracks, master, clips) has no test that fails without it (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #825 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #825.
- **Fixed:** 0.38.2: test (no code change): `issue814_the_interface_refills_the_sessions_chains_reserves` (src/tests_review.rs): the demo session plays with a Graphic EQ on track 1 and on the Master; their live chains' reserves are taken away (`Engine::with_cache`, tests only); the next frame refills both.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with `s.cache.top_up_reserves()` taken out of `Engine::top_up_reserves` the test fails (neither is refilled); with the code as it is it passes.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #781
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the engine's top-up (engine.rs:1892) and the Master's (session.rs:2425) each fail `issue814_…`; the clip chains' top-up (session.rs:2427) removed still passes every test (#825)
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

Removing `s.cache.top_up_reserves()` (src/engine.rs:1892) still passes every #781, #765, #749 and #593 test: they all use the file rack. The multitrack track, master and clip chains, where automation lanes most often run, are covered only by reading.

**Fix:** No code change needed if the read holds. **Test:** a multitrack track with an automated GraphicEq; take its reserve and answer away (`AnswerThief`), run `Engine::top_up_reserves` via the interface frame; the lane is rebuilt later. Must fail with engine.rs:1892 removed.

### - [x] 820. A panic while a pool worker renders a track freezes the whole app: the audio callback waits on it forever with the engine lock held (High)

- **Status:** Fixed
- **Fixed:** 0.38.3: a pool worker leaves a block's count through a guard (`BusyGuard`, its `Drop` lowers `busy`), so a worker that fails anywhere in its claims still lets the block go; each track's render on a worker or the audio thread runs inside `catch_unwind` (`render_guarded`): a failing track plays silent (its signal slot stays empty) and the console says so once per pool ("A track failed to render ..."). The audio thread's other waits were read: the callbacks take the engine with `lock_within`, `take_built` uses `try_lock`, `drop_later` `try_send`, and the pool's wait now has a deadline (#821); the blocking engine locks are on the recording helper and interface threads (src/session.rs). Test: `issue820_a_failing_track_on_the_pool_never_freezes_playback` (src/tests_review.rs): a test switch makes a track's render panic on five blocks: each block returns with the other tracks sounding and one console line; a worker made to panic outside a track's render leaves the pool free and later blocks play.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `catch_unwind` taken out the test hangs (killed at the 25-minute limit) instead of passing; with the guard taken out (the count lowered after the claims, as before) the worker that fails outside a render hangs it too; with the fix it passes in well under a second.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #799
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

`LivePool::work` (src/session.rs:3242-3260) decrements `busy` only after `render_one` returns. If `render_one` panics (an index or arithmetic bug in `track_signal` or an effect), the worker unwinds without the decrement; the callback spins in `render` forever while it holds the engine mutex, and the interface thread's next `engine.lock()` blocks: the app freezes instead of losing a block.

**Fix:** Decrement `busy` in a drop guard (`struct BusyGuard<'a>(&'a AtomicUsize)` whose `Drop` does `fetch_sub`), made right after `busy.fetch_add`; wrap each `render_one` in `std::panic::catch_unwind(AssertUnwindSafe(..))`, leave that track's `sigs` slot `None` (silence) and log once. **Test:** a `cfg(test)` hook that makes a worker panic: `render` returns, the other tracks play, the console has one line.

### - [x] 821. #807: the audio callback still waits without bound on a late pool worker, so one late worker drops the whole output (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the pool's wait has a deadline: the block's time from the callback's start (`POOL_DEADLINE`, `ChainCache::block_start`, `block_time`, set by `Shared::render`; else from the wait's start). Not the plan's 80%: with 80% the stress run's B2 (paced like a device) had about twice the dropouts of the old unbounded wait (3 over and 18 silent, against 10 over), as blocks that finish between 80% and 100% of their time were silenced; a block not done at 100% misses the device anyway. With 100% B2's mean and dropouts are those of 0.38.2 (see the stress note in the commit). Past it the block is silence, counted late, and the cache is marked `pending` with every list put back untouched; while the workers are still busy each later block is silence too (checked before `take_built`, so nothing of theirs is touched); once they finish rendering resumes. Every interface-thread path that changes the cache waits for them first (`ChainCache::settle` at the start of `sync`, `top_up_reserves` and `flush`; the engine's `live_chain` and `flush_outside`; a dropped pool settles before it quits). The `Mix` the late block read is held (`held_mix`) until the workers finish, so it is not freed under them. Not done: rtkit priority on Linux (the `audio_thread_priority` crate is a new dependency this offline run could not add; the bounded wait makes a pre-empted worker cost silent blocks, not a stall) (src/session.rs, src/engine.rs). Test: `issue821_a_late_worker_costs_silent_blocks_not_a_stalled_callback` (src/tests_review.rs): with `hold_workers(40)` each block returns in under 20 ms, silent and counted late while the workers are late; `sync` waits for them; then the blocks play. `issue807_...` now settles before it reads the workers' count.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the deadline ignored (waiting for the workers as before) a block took 40.6 ms and the test fails; with the settle taken out of `sync` it fails at "sync waited for them"; with the fix it passes (also under `hold_workers`, as the person asked).
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #807
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

src/session.rs:3290-3297 still loops `while busy != 0 { spin / yield_now }`. On Linux without real-time rights (SCHED_FIFO is refused for desktop users) a pre-empted worker holds up the callback, which holds the engine lock: every track drops out, not one. The builder rightly found that leaving a claimed track behind is a data race (its chain, buffer and signal slot are reused next block).

**Fix:** A race-free bounded wait: give the wait a deadline (about 80% of the block). Past it the callback writes silence for the block, counts it late and sets `pending = true` without touching the lists. Every later block, and every interface-thread path that changes `ChainCache` (`sync`, `top_up_reserves`, flush), checks `busy == 0` first and outputs silence or skips until the workers finish; then rendering resumes. Also get real-time priority through rtkit on Linux (e.g. the `audio_thread_priority` crate's `promote_current_thread_to_real_time`, falling back to `pthread_setschedparam`). **Test:** `hold_workers(30)`: `render_mix` returns within the block time, the block is counted late, the next block after release renders normally.

### - [x] 822. Adding a track during playback can drop blocks: #806's pool waits for its workers while the engine lock is held (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: making the pool no longer waits for its workers: each worker makes its scratch (`Scratch::with_room`) before its claim loop, and one not ready yet claims nothing, so the audio thread renders those tracks (`LivePool::new`, src/session.rs). Test: `issue822_making_the_pool_waits_for_no_worker` (src/tests_review.rs): with a test delay of 300 ms on each worker's start, `sync` returns in under 150 ms and the first block renders every track.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the old wait put back (a sleep in `new` standing for it) `sync` took 301 ms and the test fails; with the fix it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #806
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

`LivePool::new` (src/session.rs:3183-3188) spins until every worker has made its scratch (up to 2 s). It runs in `ChainCache::sync` ← `Shared::sync_mix_chains` (src/engine.rs:305) ← the App under `self.engine.lock()` (src/app.rs:4430), so the callback is shut out: adding a second track while playing makes the pool mid-playback and blocks drop.

**Fix:** Remove the wait: a worker builds `Scratch::with_room` before it enters its claim loop, so one that isn't ready simply claims nothing and the audio thread renders those tracks. (Or build the pool outside the lock and hand it in, as `flush_effects` does.) **Test:** a test hook delaying a worker's start 300 ms: `sync` on a 2-track mix returns in under 20 ms and the first `render_mix` still renders every track.

### - [x] 823. Late blocks are measured from the wrong start, never reset, logged every frame under overload, and the engine link has no test (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: (1) the late check measures from the callback's start against the block's time (#821); (2) `late_blocks` and `late_seen` start at 0 with each playback (`App::play`); (3) the console line is said once per playback, with the count ("N late block(s): ... the CPU readout's tip keeps the count"); (4) the engine's link has a test (src/engine.rs, src/app.rs). Tests: `issue823_the_engine_counts_late_blocks` (`Shared::render` on a pool session with `hold_workers(40)` raises `late_blocks`) and `issue823_late_blocks_start_again_each_playback_and_are_said_once` (100 late frames give one line; stop and play give 0 again) (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `late_blocks += take_late()` taken out the first test fails; with the reset in `play` taken out the second fails at "a new playback counts afresh"; with the line said on every rise it fails at "one line for the playback"; with the fix both pass.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #807
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

(1) `began` is taken after the block is published and the budget is the whole block (src/session.rs:3287-3303), leaving out the master, sends and the rest of the callback. (2) `late_blocks` (src/engine.rs:104) and `late_seen` (src/layout.rs:2598) never go back to 0, so after one dropout the CPU readout stays amber for the session. (3) `watch_late_blocks` writes a console line every frame under steady overload. (4) Removing `late_blocks += take_late()` (src/engine.rs:595) passes every test.

**Fix:** Measure from the callback's start against the device buffer time; reset `late_blocks` and `late_seen` when playback starts (where `build_refusal_said` is reset); log at most one line per playback (or per second) with the count. **Tests:** play, a late block, stop, play: the tone isn't Warn; `Engine::render` on a pool session with `hold_workers(30)` raises `Shared::late_blocks`; 100 late frames give one console line.

### - [x] 824. Exiting pool workers still count as audio workers, so their frees after a pool is dropped make the allocation checks flaky (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: a pool worker unmarks itself as an audio worker (`alloc_count::unmark_audio_worker`) as soon as it sees `quit`, before its buffers and chains are freed (`LivePool::work`, src/session.rs, src/alloc_count.rs). Test: `issue824_a_dropped_pools_workers_count_no_more` (src/tests_review.rs): the audio-worker count is the same 150 ms after a pool is dropped.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the unmark call taken out the test fails (the count stays raised by the ended workers); with the fix it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #806
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

`AUDIO_WORKERS` (src/alloc_count.rs) is one process-wide count and a worker stays marked until its thread ends; a dropped pool's workers free `scratch`, `clips` and their chains after `Drop` returns (not joined). A pool dropped just before another test's snapshot shows allocations in `issue806_…` or `part_b_short`, and a false PROBLEM in the stress run.

**Fix:** Add `alloc_count::unmark_audio_worker()` and call it in `LivePool::work` as soon as `quit` is seen, before the locals drop. **Test:** make a pool, read `audio_workers()`, drop the pool, wait 100 ms: the count is unchanged.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (0)

## Files: open, import, export (2: 2 Low)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 818. #783's stamp re-reads files up to 64 MB even when no overview is saved (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #826 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #826.
- **Fixed:** 0.38.2: the stamp is taken only when overviews are saved (Preferences): the import and relink workers get the setting from the thread that starts them (`start_gated`, `start_relink`, src/imports.rs), so with saving off the file is read once, for its decode. An uncacheable file or a cache hit can't be told before the decode without reading the file (a stale cache file would otherwise never be replaced), so they keep the stamp. Test: `issue818_no_stamp_is_read_when_overviews_are_not_saved` (a count of stamps, tests only: off, an opened file takes none; on, it does).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the stamp taken always the test counts 2 stamps with saving off; with the fix none.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #783
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the stamp check in `start_gated` (imports.rs:106) made unconditional fails `issue818_…`; the same change in `start_relink` (imports.rs:127) passes it and all 17 relink tests (#826). With overviews saved, uncacheable files and cache hits still take the stamp (accepted: known only after the decode)
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

src/imports.rs:104 and :124 call `peakcache::stamp` before every decode; the stamp is thrown away when `peaks_for_since` returns early (peak files off, an uncacheable file, a cache hit). Opening a 60 MB WAV from a NAS with peak files off reads it twice; with the overview saved, three times.

**Fix:** Ask `peakcache` first whether it will save (prefs on, cacheable, no hit) and compute the stamp only then; keep the after-decode stamp check as is. **Test:** with peak files off, a counting reader sees the file read once.

## Effects and plug-ins (3: 3 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 805. Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #827 (with #817) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #827 (with #817).
- **Fixed:** 0.38.2: the rest is #817 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #817.
- **Fixed:** 0.38.1: a long room's tail now starts two of its 16,384-sample blocks into the response (the head, in 2,048-sample pieces, covers the first 32,768 samples), so each tail block has a whole block of time: when it fills only its forward transform is made, its pieces are summed a share at each call over the next block and transformed back once all are in, and it plays the block after (`Convolver::slices`, `slice_start`, `slice_advance`, `slice_back`; `accumulate` split into `push_spectrum` and `sum_parts`; src/fx2.rs). The same sound: the response is the same, only where it is cut moved. Tests: `a_long_rooms_tail_is_worked_out_a_slice_at_a_time` (src/tests.rs: the cathedral at 192 kHz in 512-frame calls: no call sums more than twice its share of the tail's 69 pieces; it summed all 69 in one) and `a_long_room_with_its_tail_in_big_pieces_matches_direct_convolution` (the sound against direct convolution, sample by sample; the new seam at 32,768 added to the samples checked). `audiocraft --stress` (2026-12-22), B2's 64 tracks × 10 effects at 192 kHz: 2 of 750 blocks over the deadline, the slowest 2.68 ms of 2.67 ms (it was 23, every 32nd, the slowest 5.3 ms); mean 1.26 ms.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the tail not sliced the slice test fails ("one 512-frame call summed 69 of the tail's 69 pieces (its share is 3)") and so does the direct-convolution test (the tail then comes a block early); with the fix both pass.
- **Found:** 2026-12-22, `audiocraft --stress` re-run after #799 (0.37.1), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest, #817, is itself fixed in part (#827)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: slicing off (fx2.rs:1379), `slice_advance` never called (:1739) and the old cut (:1256) each fail; 0 allocations over 1-3 channels and odd block sizes. Not done: the issue's staggering of instances; each reverb still does its block-fill FFTs in the same block, 2 late blocks remain in the stress test (#817)

`src/fx*.rs` (Convolution Reverb's processor): alone on a track at 192 kHz in 512-frame blocks it takes about 2 µs a block, then about 1.2 ms every 32nd block (16,384 frames), when its long partition is transformed. In the stress test's session (64 tracks, ten effects each, so about 14 Convolution Reverbs) all of them do that work in the same block: with tracks rendered on the live pool (#799) the session averages 1.3 ms of a 2.67 ms block, but blocks 31, 63, 95 ... take 4.6-5.0 ms (23 of 750 blocks over). Automatic Phase Correction does the same on a smaller scale (128 µs every 8th block).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz": the blocks over the deadline are every 32nd.

**Fix:** Spread the long partition's transform over the blocks before it is needed (non-uniform partitioned convolution with the large partitions computed a block at a time, or on a worker thread a partition ahead), and stagger the instances' phases. **Test:** a Convolution Reverb with a 2 s impulse at 192 kHz: no 512-frame block takes more than three times the median.

### - [x] 817. Several Convolution Reverbs still do their block-fill FFTs in the same block: #805's staggering of instances isn't done (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #827 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #827.
- **Fixed:** 0.38.2: each long room's tail keeps its filled block (`ConvCh::snap`) and has its own place (`phase`, spread over the first half of the block after its own by the golden ratio, `next_phase`): there it makes the forward transform, sums its pieces over the next half block and transforms back (`slice_start`, `slice_forward`, `slice_advance`, `sum_to`, `slice_back`), so a session's reverbs, which fill their blocks together, work on different calls. The latency and the sound are unchanged: the same operations in the same order (a long room's output over uneven buffers hashed the same before and after, bit for bit). The pair transforms are shared with `block_out_pair` (`forward_pair`, `inverse_pair`, `write_half`: cleanup item 2) (src/fx2.rs). Test: `several_long_rooms_spread_their_work_over_the_calls` (src/tests.rs: 14 cathedrals at 192 kHz in 512-frame calls: the most work in a call, pieces summed plus four per transform, is at most twice the mean; all 14 outputs equal bit for bit). The direct-convolution and #805 tests pass.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with every instance at the same place (`phase` 0) the test fails (126 against a mean of 33.7); with the fix it passes.
- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #805
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: every instance at the same phase (`next_phase` 0, fx2.rs:1557) fails `several_long_rooms_spread_their_work_over_the_calls` (126 vs mean 33.7); output bit-identical before and after (hash over 6 cases, uneven buffers), 0 allocations. Not proven: the forward transform delayed to its phase: made at block fill again, the test still passes (#827)
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

#805 spread the tail's pieces over calls, but every instance still does its remaining pieces plus an inverse and a forward 32768-point FFT per channel pair at the same block boundary, so N reverbs peak together. The stress test still shows 2 blocks over the deadline in the 64-track session; the test counts pieces, not the issue's timing measure.

**Fix:** Give each Convolver a phase offset (a global instance counter modulo the tail block count) so instances reach their block-fill on different calls, and spread the FFT pair itself as its own slice (forward on one call, inverse on the next) without changing latency or output. **Test:** 14 instances, one block size: the largest per-call work (pieces + FFTs) is at most 2× the mean; the output stays bit-identical to the direct convolution test.

## Interface (5: 4 Medium, 1 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 803. Undo doesn't restore an effect setting changed in a file's Rack Effect window (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #828 (with #811) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #828 (with #811).
- **Fixed:** 0.38.2: the rest is #811 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #811.
- **Fixed:** 0.37.1: a file keeps its rack with each history step (`AudioFile::rack_hist`); an edit in a Rack Effect window becomes an "Effects Rack" step when the drag or edit ends (`rack_catch_up`, from the frame and before Undo), with the same audio, so Undo and Redo restore effect settings; a file whose saved step and current step share the audio, markers and format is not marked changed by it (src/app.rs, src/layout.rs). Test: `issue803_undo_takes_back_a_rack_effect_window_edit` (src/tests_review.rs: with the Rack Effect window open, Amplify's gain changed through the window's own write, `rack_set(t, slots, None)`; Undo: the old gain; Redo: the new one; the file stays saved. A mouse drag on the slider, as first written, missed it on CI's machines; the stress test's C1 drives the real sliders). Stress re-run: C1 "Undo and Redo of effect panel changes": of 36 changes, Undo and Redo restored all (in 0.37.0 none in ten effects).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the catch-up removed, Undo leaves the gain at 7.5 dB and the test fails; with the old `dirty()`, "a rack edit leaves the file saved" fails; with the fix it passes.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rest `dirty()` (app.rs:579) proven; #811 is itself fixed in part (#828)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: both catch-up calls removed (layout.rs:472, app.rs:3175) or the rack restore on Undo removed (app.rs:801) fail at "Undo brings the old gain back". Not proven: the new `dirty()`: the test checks it before any step exists; while the Rack Effect window has keyboard focus no step is made until Undo (#811)

`src/rack.rs`, `src/dsp.rs` (`Effect::ui`): a slider or number changed in the Rack Effect window of a file's rack changes the effect at once, but makes no history step: Edit > Undo answers "Ready" and the setting stays (Amplify's Gain 0 → 12 dB, Undo: still 12 dB; Phaser's Stages 8 → 12, Undo: still 12). Driving every built-in effect's panel, Undo restored none of the changes in Amplify, Parametric Equalizer, DeHummer, Phaser, Graphic Equalizer, Notch Filter, Scientific Filter, Loudness Meter, Loudness Radar Meter and Automatic Pitch Correction. Changes stick and nothing panicked; frames stayed under 9 ms and the sound played on without a gap.

**Reproduce:** `audiocraft --stress OUT`, row "C1 Undo and Redo of effect panel changes (a file's rack)".

**Fix:** Record a rack step when a panel drag or edit ends (one step per gesture, as track racks in a session do, or a rack history of the file's own), so Undo and Redo restore effect settings. **Test:** Amplify's Gain dragged in the Rack Effect window, Undo: the old gain; Redo: the new one.

### - [x] 811. While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: the rest is #828 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #828.
- **Fixed:** 0.38.2: a rack change not yet in the history becomes its own "Effects Rack" step before an audio edit (`AudioFile::push` runs `rack_catch_up` first), and the frame's catch-up of the rack waits for the pointer only, not for keyboard focus (src/app.rs, src/layout.rs): the Rack Effect window holds the focus while open, and its edits waited for Undo; an audio edit in between took them into its own step. Tests: `issue811_a_rack_edit_is_its_own_step_before_an_audio_edit` (stress::Window: a real text field holds the focus, the window writes an edit: the next frame makes its step, the file stays saved with the step made; an audio edit is a second step; Undo once takes back only the audio edit) and `issue811_an_audio_edit_right_after_a_rack_edit_is_a_second_step` (src/tests_review.rs). `item257_rack_actions_are_commands` now lets a frame make the rack's step after setting the rack, as an edit in the rack does; its check (Apply is one step) is unchanged.
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the frame's catch-up waiting on the keyboard focus again the first test fails at "the frame makes the rack's step"; with the catch-up taken out of `push` the second fails (3 steps, not 4); with the fix both pass.
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #803
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: `rack_catch_up(down)` back (layout.rs:479) and `push`'s catch-up removed (app.rs:709) each fail their #811 test. But with the focus wait gone, every key typed in a Rack Effect window number field becomes its own Undo step (#828)
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

The per-frame `rack_catch_up(down)` does not run while `typing` is true, and a probe shows `typing=true` while the Rack Effect window is open. So the step is made only by Undo's own catch-up. #803's test checks "a rack edit leaves the file saved" (`dirty()`) before any step exists and passes for the wrong reason (`saved_pos != Some(hist_pos)` put back still passes). In the app, an audio edit made while the window keeps focus swallows the rack change into its step.

**Fix:** Make the catch-up independent of keyboard focus (on the window's change, not on the frame's typing state). **Test:** a rack edit with the window focused, then an audio edit: two steps; Undo once takes back only the audio edit; `dirty()` checked after the step exists.

### - [x] 828. Since #811 every key typed into a Rack Effect window's number field is its own Undo step (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: while a text field has the focus a rack change waits for the field to be left: the first frame a key changes it notes the field (`extra.rack_typed`), and the step is made when the focus moves or ends (Enter, Tab, a click); pointer edits keep the release rule, and `push`'s and Undo's catch-ups still cover an edit made in between (src/layout.rs, src/extras.rs). Test: `issue828_a_number_typed_into_a_rack_window_is_one_step` (src/tests_review.rs): "1", "2" and Enter typed into Amplify's gain field in a real Rack Effect window make one step, and one Undo gives 0 dB.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the wait for the field taken out (a key makes the step at once, as before) the test fails (a step for each digit); with the fix it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #811
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

The craft `NumberField` writes typed digits live (commit on Enter is opt-in), and the frame's catch-up (src/layout.rs:479) no longer waits for focus. Typing "12" and Enter in Amplify's gain makes two steps (1, then 12), clears Redo, and Undo goes to 1 dB, a value nobody chose (#638 fixed the same for names).

**Fix:** While a text field has focus, hold the rack's step until the focus leaves it: note the pending step the first time the rack differs while `typing`, and run `rack_catch_up` when `ctx.memory(|m| m.focused())` changes or becomes `None` (Enter, Tab, click). Pointer changes keep the release rule; `push`'s and Undo's catch-ups still cover an edit made in between. **Test:** type "12" and Enter in the gain field: one new step; one Undo gives 0 dB.

### - [x] 829. Apply Effects Rack makes two Undo steps: one Undo brings the rack back on processed audio, so the effect plays twice (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.3: after Apply Effects Rack empties the rack's enabled effects, the step it pushed records the rack as it is left (`apply_rack`, src/rack.rs), so the next frame makes no second step. Test: `issue829_apply_effects_rack_is_one_undo_step` (src/tests_review.rs): Apply and three frames make one step; one Undo gives the original audio with the effect back in the rack.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the `rack_hist` line taken out the test fails (two new steps, not one); with the fix it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #803
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

`apply_rack` (src/rack.rs:899-901) pushes the processed audio, recording the full rack in `rack_hist`, then empties the enabled effects; the next frame's `rack_catch_up` sees the rack differ and adds a second "Effects Rack" step. Amplify −6 dB, Apply, one Undo: the audio stays processed and the rack holds Amplify again: −12 dB. `item257_rack_actions_are_commands` checks the history before any frame runs.

**Fix:** After `f.rack.retain(|s| !s.enabled)` set `if let Some(r) = f.rack_hist.get_mut(f.hist_pos) { *r = f.rack.clone(); }`. **Test:** Apply, `frames(3)`: exactly one new step; one Undo gives the original audio with the rack holding the effect.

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

### - [x] 825. #814's top-up of clip chains has no test (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: test (no code change): `issue814_the_interface_refills_the_sessions_chains_reserves` (src/tests_review.rs) now also gives clip 0 a Graphic EQ of its own, takes its live chain's reserve away and checks the next frame refills it.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the clip chains' top-up taken out of `ChainCache::top_up_reserves` the test fails (track and Master refilled, the clip not); with the code as it is it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #814
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

Removing the clip chains' top-up (src/session.rs:2427) passes #814, #781 and #765.

**Fix:** **Test:** extend `issue814_…` with a clip that has its own GraphicEq rack: `lose_reserve` on its chain, run a frame, the reserve is back. Must fail with session.rs:2427 removed.

### - [x] 826. #818's relink site has no test (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: test (no code change): `a_relink_reads_no_stamp_when_overviews_are_not_saved` (src/tests_rules.rs): a relink through `start_relink` with overview saving off takes no stamp. (The import and relink workers now share `imports::prepare`, cleanup item B4; the test covers the shared code.)
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the stamp in `start_relink` made unconditional the test counts 2 stamps and fails; with the code as it is it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #818
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

Making the stamp unconditional in `start_relink` (src/imports.rs:127) passes the #818 test and all 17 relink tests.

**Fix:** **Test:** relink a file with overview saving off through `start_relink` (as in `relink_reads_on_a_worker_and_swaps_in_when_it_arrives`): `STAMPS_TEST` doesn't change. Must fail with imports.rs:127 unconditional.

### - [x] 827. #817's test doesn't see the forward transforms land together (Low)

- **Status:** Fixed
- **Fixed:** 0.38.3: test (no code change): `several_long_rooms_spread_their_work_over_the_calls` (src/tests.rs) also counts the forward transforms of each call on their own and asserts at most 4 in any call (one instance's share).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the forward transform made at block fill again (`slice_forward` at the end of `slice_start`) the test fails (14 in one call); with the code as it is it passes.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #817
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

With the forward transform made at block fill again (`slice_forward()` at the end of `slice_start`, src/fx2.rs:~1574), all 14 instances' forward transforms land in one call (14 × 4 = 56), under the test's 2 × mean (67.4), so `several_long_rooms_spread_their_work_over_the_calls` still passes.

**Fix:** **Test:** count transforms per call on their own and assert at most 4 in any call (one instance's share). Must fail with the forward made at block fill.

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
