# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-23: 29 open issues** (0 High, 7 Medium, 22 Low; 16 open, 2 fixed in part, 11 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed | 2026-12-21 | 2026-12-23 |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Fixed | 2026-12-22 | 2026-12-23 |
| 821 | Audio engine | Medium | #807: the audio callback still waits without bound on a late pool worker, so one late worker drops the whole output | Fixed | 2026-12-22 | 2026-12-23 |
| 823 | Audio engine | Low | Late blocks are measured from the wrong start, never reset, logged every frame under overload, and the engine link has no test | Fixed | 2026-12-22 | 2026-12-23 |
| 830 | Audio engine | Medium | A late pool block during the pre-roll leaves the playing `Mix` unheld: an edit then frees it while a worker still reads it | Fixed | 2026-12-23 | 2026-12-23 |
| 831 | Audio engine | Medium | #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test | Fixed | 2026-12-23 | 2026-12-23 |
| 832 | Audio engine | Low | The interface's every-frame reserve top-up waits for late workers with the engine lock held, with no time limit | Fixed | 2026-12-23 | 2026-12-23 |
| 833 | Audio engine | Low | A track that fails on every block runs the panic message and the console lock on the audio thread each block | Fixed | 2026-12-23 | 2026-12-23 |
| 834 | Audio engine | Low | #823's first part: the late-block deadline is measured from after the engine lock, not from the callback's start | Fixed | 2026-12-23 | 2026-12-23 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 835 | Interface | Medium | #829: Apply Effects Rack while a file is still importing deletes the rack's effects, with no Undo | Fixed | 2026-12-23 | 2026-12-23 |
| 836 | Interface | Low | #828's edge cases: a click in the field, a Tab with a key in the same frame, or a drag right after typing split or merge Undo steps | Fixed | 2026-12-23 | 2026-12-23 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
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
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.4: the rest is #807 (with #821 and #831) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #807 (with #821 and #831).
- **Fixed:** 0.38.3: the rest is #821 (with #807) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821 (with #807).
- **Fixed:** 0.38.2: the rest is #806, #807 and #808 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #806, #807 and #808.
- **Fixed:** 0.37.1: live playback renders tracks on a pool of real-time workers (`LivePool` in src/session.rs: logical processors - 1, at most 15, started once on the interface thread with the chain cache; raised priority, spin then park; the audio thread takes tracks too and waits for the last; nothing started or allocated per block). Tracks with a hosted plug-in, or clips with effects of their own, stay on the audio thread. Frees from the audio thread now go to a dropper thread with a queue of its own (4096 slots): they shared the builder's queue, which 64 tracks' rebuild requests kept full, so each replaced processor was freed on the audio thread. Tests: `issue799_live_tracks_render_on_the_pool_and_sound_the_same` (the workers render tracks, the sound is the same as on one thread) and `issue799_frees_never_wait_behind_a_full_build_queue` (src/tests_review.rs). Stress re-run: B2 64 tracks x 10 effects at 192 kHz: mean 1.29 ms of a 2.67 ms block (it was 9.6 ms), real-time headroom 2.06x (about 132 such tracks fit; it was 0.28x, about 18), 0 allocations on the audio thread (it was 13,618). 23 of 750 blocks are still over the deadline: every 32nd, where the session's Convolution Reverbs all transform their long partition at once (#805).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the pool switched off, the first test fails ("the pool's workers rendered tracks: 0"; 20 runs with 4 threads passed with it on); with frees put back into the build queue's place (freed here when it is full), the second fails (4 frees on the audio thread); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: its rest #807 is fixed in part (#821, #831)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #807
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rests #806 and #808 proven; #807 is itself fixed in part (#821)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: pool creation off (session.rs:2451), `drop_later` and `drop_effect_later` freeing on the calling thread each fail their test; the claim/busy/generation protocol read, no race. Not covered: the pool's workers are not counted for allocations and grow their scratch on first use (#806); the audio thread spins without limit on the workers, a stall on Linux and macOS (#807)

`src/session.rs` (`ChainCache::parallel`, `render_mix`): offline renders (export, mixdown) spread the tracks over the cores, but live playback renders every track and its effects on the audio thread alone. A 192 kHz session of 64 tracks, each with ten built-in effects and two lanes moving, took 9.6 ms on average (27 ms at the 99.9th percentile) per 512-frame block of 2.67 ms: 0.28 of real time, so about 18 such tracks fit on this 32-thread computer and the rest glitches. Pre-rendering helps only tracks whose sound doesn't change (no lanes moving).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz".

**Fix:** Render independent tracks on a small pool of real-time worker threads started with the output (no thread started or allocation made per block), joining before the master; keep the master and sends on the audio thread. **Test:** the B2 session at 192 kHz renders each block within its deadline on a computer with 8 or more cores.

### - [x] 807. The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.4: the rest is #821 (with #831) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821 (with #831).
- **Fixed:** 0.38.3: the rest is #821 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821.
- **Fixed:** 0.38.2: the plan's "silence for a claimed track past the budget" was not done: a claimed track's worker is still writing its chain, its buffer and its signal slot, and the next block clears and refills those same lists (and may replace the `Mix` it reads), so leaving it behind is a data race; making it safe means giving each track's work its own lists. Done instead: the workers ask for the audio thread's urgency on Linux (real-time FIFO at a low priority, where the system allows it) and macOS (the user-interactive class) as on Windows (`raise_priority`); the audio thread's wait spins briefly, then gives the processor away (`yield_now`: on a busy machine the worker put aside may need this very core); and a block whose wait outlasts the block's own time is counted as a dropout (`LivePool::take_late`, `ChainCache::take_late`, `Shared::late_blocks`), shown in the CPU readout's tip (its colour turns to a warning) and said once in the console per rise (`App::watch_late_blocks`) (src/session.rs, src/engine.rs, src/app.rs, src/layout.rs). Tests: `issue807_a_worker_held_past_the_block_is_counted_as_late` (a test hook holds each worker 30 ms on every track it claims: the blocks are counted late) and `issue807_late_blocks_are_said_in_the_console` (src/tests_review.rs).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the count taken out the first test fails at "a block that waited past its time is counted as late"; with the console watch not called the second fails; with the fix both pass. The priority calls by reading (on GitHub's Linux machines no real-time rights are given: the call is refused and the thread stays as it was).
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: the bounded wait proven through #821's deadline; the Linux rtkit priority is still open (#831)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #821
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the late count (session.rs:3302) and `watch_late_blocks` (app.rs:4933) each fail their test. Not done: the wait is still unbounded (session.rs:3290-3297), so a late worker drops the whole output (the callback holds the engine lock); the issue's deadline test doesn't exist (#821). Not proven: the link `late_blocks += take_late()` (engine.rs:595) and the Linux/macOS priority (by a read; SCHED_FIFO is refused without rights) (#823)
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`LivePool::render` (src/session.rs) waits with `while busy != 0 { spin_loop() }`. `raise_priority` works only on Windows, so on Linux and macOS a worker at normal priority that is pre-empted mid-track holds up the audio callback for as long as the scheduler keeps it off; before #799 that track ran on the audio thread itself. Case: Linux, a loaded machine, two or more pooled tracks: dropouts.

**Fix:** Raise the workers' priority on Linux and macOS too (or join the audio thread's work group), and bound the wait: past the block's budget the audio thread renders the unclaimed tracks itself or outputs silence for them and reports it. **Test:** a worker held up on purpose: the callback returns within its deadline.

### - [x] 821. #807: the audio callback still waits without bound on a late pool worker, so one late worker drops the whole output (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.4: the rest is #831 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #831.
- **Fixed:** 0.38.3: the pool's wait has a deadline: the block's time from the callback's start (`POOL_DEADLINE`, `ChainCache::block_start`, `block_time`, set by `Shared::render`; else from the wait's start). Not the plan's 80%: with 80% the stress run's B2 (paced like a device) had about twice the dropouts of the old unbounded wait (3 over and 18 silent, against 10 over), as blocks that finish between 80% and 100% of their time were silenced; a block not done at 100% misses the device anyway. With 100% B2's mean and dropouts are those of 0.38.2 (see the stress note in the commit). Past it the block is silence, counted late, and the cache is marked `pending` with every list put back untouched; while the workers are still busy each later block is silence too (checked before `take_built`, so nothing of theirs is touched); once they finish rendering resumes. Every interface-thread path that changes the cache waits for them first (`ChainCache::settle` at the start of `sync`, `top_up_reserves` and `flush`; the engine's `live_chain` and `flush_outside`; a dropped pool settles before it quits). The `Mix` the late block read is held (`held_mix`) until the workers finish, so it is not freed under them. Not done: rtkit priority on Linux (the `audio_thread_priority` crate is a new dependency this offline run could not add; the bounded wait makes a pre-empted worker cost silent blocks, not a stall) (src/session.rs, src/engine.rs). Test: `issue821_a_late_worker_costs_silent_blocks_not_a_stalled_callback` (src/tests_review.rs): with `hold_workers(40)` each block returns in under 20 ms, silent and counted late while the workers are late; `sync` waits for them; then the blocks play. `issue807_...` now settles before it reads the workers' count.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the deadline ignored (waiting for the workers as before) a block took 40.6 ms and the test fails; with the settle taken out of `sync` it fails at "sync waited for them"; with the fix it passes (also under `hold_workers`, as the person asked).
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #807
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: the deadline (session.rs:3449) ignored makes a block take 40.6 ms; the settle in `sync` (2529) removed fails at "sync waited for them". No test covers the pending guard at the top of `render_mix` (2633; a probe shows it works), the settles in `top_up_reserves`, `flush`, `live_chain`, `flush_outside` and `Drop`, or the `held_mix` hold: each can be removed with every test passing. A read finds them right except the pre-roll (#830). The 100% deadline is sound as a bound. Linux rtkit priority not done (#831)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #831
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

src/session.rs:3290-3297 still loops `while busy != 0 { spin / yield_now }`. On Linux without real-time rights (SCHED_FIFO is refused for desktop users) a pre-empted worker holds up the callback, which holds the engine lock: every track drops out, not one. The builder rightly found that leaving a claimed track behind is a data race (its chain, buffer and signal slot are reused next block).

**Fix:** A race-free bounded wait: give the wait a deadline (about 80% of the block). Past it the callback writes silence for the block, counts it late and sets `pending = true` without touching the lists. Every later block, and every interface-thread path that changes `ChainCache` (`sync`, `top_up_reserves`, flush), checks `busy == 0` first and outputs silence or skips until the workers finish; then rendering resumes. Also get real-time priority through rtkit on Linux (e.g. the `audio_thread_priority` crate's `promote_current_thread_to_real_time`, falling back to `pthread_setschedparam`). **Test:** `hold_workers(30)`: `render_mix` returns within the block time, the block is counted late, the next block after release renders normally.

### - [x] 823. Late blocks are measured from the wrong start, never reset, logged every frame under overload, and the engine link has no test (Low)

- **Status:** Fixed
- **Fixed:** 0.38.4: the rest is #834 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #834.
- **Fixed:** 0.38.3: (1) the late check measures from the callback's start against the block's time (#821); (2) `late_blocks` and `late_seen` start at 0 with each playback (`App::play`); (3) the console line is said once per playback, with the count ("N late block(s): ... the CPU readout's tip keeps the count"); (4) the engine's link has a test (src/engine.rs, src/app.rs). Tests: `issue823_the_engine_counts_late_blocks` (`Shared::render` on a pool session with `hold_workers(40)` raises `late_blocks`) and `issue823_late_blocks_start_again_each_playback_and_are_said_once` (100 late frames give one line; stop and play give 0 again) (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `late_blocks += take_late()` taken out the first test fails; with the reset in `play` taken out the second fails at "a new playback counts afresh"; with the line said on every rise it fails at "one line for the playback"; with the fix both pass.
- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #807
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: the reset in `play` (app.rs:3838), the once-per-playback line (app.rs:3966) and `late_blocks += take_late()` (engine.rs:615) each fail their test. Part (1), measuring from the callback's start, is untested (dropping `block_start`, engine.rs:387, still passes) and not done as stated: the clock starts after `lock_within` (#834)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #834
- **Note:** 2026-12-22: came back after a fix: in the next fix run with the plan under **Fix** (the person's rule, 2026-12-22: held-back items get a working plan)

(1) `began` is taken after the block is published and the budget is the whole block (src/session.rs:3287-3303), leaving out the master, sends and the rest of the callback. (2) `late_blocks` (src/engine.rs:104) and `late_seen` (src/layout.rs:2598) never go back to 0, so after one dropout the CPU readout stays amber for the session. (3) `watch_late_blocks` writes a console line every frame under steady overload. (4) Removing `late_blocks += take_late()` (src/engine.rs:595) passes every test.

**Fix:** Measure from the callback's start against the device buffer time; reset `late_blocks` and `late_seen` when playback starts (where `build_refusal_said` is reset); log at most one line per playback (or per second) with the count. **Tests:** play, a late block, stop, play: the tone isn't Warn; `Engine::render` on a pool session with `hold_workers(30)` raises `Shared::late_blocks`; 100 late frames give one console line.

### - [x] 830. A late pool block during the pre-roll leaves the playing `Mix` unheld: an edit then frees it while a worker still reads it (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.4: every part of the plan. A pre-roll block the workers make late holds the playing mix (`held_mix`) as the main loop does, and its late and failed counts are taken (src/engine.rs); `preroll_step` returns at once, reading nothing (the chains' latencies included), while late workers are busy, and counts a chunk as fed only when it was rendered (a late chunk is fed again; src/session.rs); every replacement of what plays goes through `Shared::set_source`, which waits for late workers first and, past the wait's limit (#832), keeps the old mix alive for them (app.rs: the new mix and both file swaps; dialogs.rs: the four previews; engine.rs: the reset). Tests: `issue830_a_late_preroll_block_holds_the_mix_and_feeds_nothing` (with `hold_workers(60)` on a 16-track session with Automatic Pitch Correction: the late pre-roll block holds the mix and leaves `pre_done`; the next block feeds and reads nothing; with `source` replaced directly a `Weak` to the old mix stays alive until the workers finish, then it goes) and `issue830_replacing_the_source_waits_for_late_workers` (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the pre-roll hold taken out the first test crashed (an access violation: the use-after-free itself); with the late chunk counted as fed it fails at "a late pre-roll chunk is not counted as fed"; with the check at the top of `preroll_step` taken out it fails at "nothing of theirs is read meanwhile" (a test-only count of touches while workers are late, `TOUCHED_WHILE_BUSY`); with `set_source` not waiting the second fails at "set_source waited for the workers"; with the fix both pass.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`Shared::render` (src/engine.rs:572-579): when `preroll_step` returns false the code breaks out of `'mix` before the `held_mix` hold at engine.rs:618-620, but `preroll_step` calls `render_mix` (session.rs:2435), which uses the pool and can leave `pending` set. The callback's own `Arc<Mix>` clone is dropped at its end, so only `s.source` holds the mix. An edit then runs `sh.source = Source::Mix(Arc::new(mix))` (app.rs:4438), which frees the old mix before `sync_mix_chains` settles, while a late worker still reads `ctx.mix` (a raw `&Mix`): a use-after-free. The `Source::File` swaps (app.rs:3879, 4970; dialogs.rs:800, 857, 880, 900) never settle at all. Also `preroll_step` reads chain latencies (`max_lead`, session.rs:2422) before the pending check, and adds `pre_done += n` for chunks that were never rendered. Case: a long-latency chain under load, a pre-roll over several callbacks, a worker past the deadline, then an edit. Found by both the review and the validation.

**Fix:** In the pre-roll branch, before `break 'mix`, do as the main loop does: `if self.cache.workers_late() && self.cache.held_mix.is_none() { self.cache.held_mix = Some(m.clone()); }`. Settle before every `source` replacement: add `Shared::set_source(&mut self, src: Source)` that calls `self.cache.settle()` then assigns, and use it at app.rs:4438 and every `Source::File` swap. At the top of `preroll_step` return false with `pre_done` unchanged when `pending` is set and the workers are busy; add to `pre_done` only for a rendered chunk. **Test:** `hold_workers(40)` with a latent chain in pre-roll: after a late pre-roll block `held_mix.is_some()`; replace the source through `set_source`; a `Weak` to the old `Mix` stays alive until the workers finish; `pre_done` doesn't move on silent blocks. Each part must fail its test when undone.

### - [x] 831. #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.4: (1) `audio_thread_priority` 0.38 is a Linux-only dependency (vendored with `dbus` 0.9.12, `libdbus-sys` 0.2.7 and, for the lock file, `mach2` 0.4.3): a worker whose `pthread_setschedparam` is refused asks rtkit over D-Bus (`promote_current_thread_to_real_time(4800, 48000)`: rtkit's limit on running without a sleep becomes 100 ms) and keeps the grant for its life; a worker under that limit sleeps 1 µs whenever 50 ms pass without a sleep, so a steady load never reaches it (the system ends the program past it) (`Priority`, `raise_priority`, src/session.rs; not in the tests, which reach no D-Bus). Linux builds need the D-Bus development package: added to CI's four Linux jobs, `scripts/build-linux.sh` (with a check) and the README; the cross build makes a D-Bus stand-in as it does for ALSA (`scripts/build-linux-cross.py`); the program now needs `libdbus-1.so.3`, on every desktop. (2) Tests, each failing without its guard: `issue831_a_block_under_late_workers_is_silent_at_once_and_touches_nothing` (the guard at the top of `render_mix`), `issue831_every_interface_path_waits_for_late_workers` (`flush`, `sync`, the frame's top-up, a dropped cache), `issue831_the_engine_waits_for_late_workers_before_handing_out_chains` (`live_chain`, `flush_outside`) and `issue831_a_late_playback_block_holds_the_mix` (`held_mix`) (src/tests_review.rs), with a test-only count of touches of the cache while late workers are busy (`ChainCache::note_touch`, `TOUCHED_WHILE_BUSY`).
- **Note:** 2026-12-23: the fixer's own check, not a validation: each guard taken out on its own fails its test: the `render_mix` guard ("nothing of theirs touched"), the settles in `flush`, `sync` and the cache's `Drop`, the top-up's skip, the settles in `live_chain` and `flush_outside`, and the `held_mix` hold in playback; with them all in place all pass. (1) checked by building: `cargo check --target x86_64-unknown-linux-gnu` (tests and program) and `scripts/build-linux-cross.py` (the program links and needs `libdbus-1.so.3`, `libasound.so.2` and glibc only); the rtkit call itself needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

0.38.3 bounds the pool's wait (#821), but (1) on Linux, without the rights for SCHED_FIFO (the desktop default), the workers stay at normal priority, so under load they are pre-empted and blocks go silent; the `audio_thread_priority` crate (rtkit over D-Bus) was not added because that run was offline. (2) No test fails when the pending guard at the top of `render_mix` (src/session.rs:2633) is removed (a probe shows it works: without it a block under late workers rewrites `ctx` and renders every track, 5.34 ms), nor when the settles in `top_up_reserves`, `flush`, the engine's `live_chain` and `flush_outside`, or `LivePool::drop`, or the `held_mix` hold, are removed.

**Fix:** (1) Add `audio_thread_priority` as a Linux-only dependency (`[target.'cfg(target_os = "linux")'.dependencies]`) and call `promote_current_thread_to_real_time(block_frames, rate)` at worker start after the `pthread_setschedparam` try, ignoring failure (keep the handle alive for the thread's life). Check `cargo check --target x86_64-unknown-linux-gnu` and CI on Linux. If the crate can't be fetched, write down why here and leave this part open. (2) Tests with `hold_workers(40)`: after a late block the next `render_mix` returns in under 2 ms, silent, and `ctx` unchanged; one test per settle path, each failing without its settle (e.g. a `cfg(test)` counter of chain or list changes made while `busy != 0`, asserted 0); `held_mix.is_some()` after a late `Shared::render`.

### - [x] 832. The interface's every-frame reserve top-up waits for late workers with the engine lock held, with no time limit (Low)

- **Status:** Fixed
- **Fixed:** 0.38.4: the frame's reserve top-up does nothing while late workers are busy (no wait under the engine's lock) and fills the reserves on the first frame after; `LivePool::settle` waits at most `SETTLE_LIMIT` (1 s) and says whether the workers finished; `ChainCache::settle`, `sync` and `flush` give up past it (the block stays pending, the mix held), `Shared::sync_mix_chains` then owes the sync and `Shared::top_up` (each playing frame) makes it once the workers are done; `live_chain` hands out no chain and `flush_outside` skips the flush; a cache dropped with workers still running leaves (never frees) its chains, block buffers, lists and held mix (`ChainCache`'s `Drop`; src/session.rs, src/engine.rs). Tests: `issue832_the_frames_top_up_never_waits_for_late_workers`, `issue832_a_worker_that_does_not_return_freezes_nothing` (a worker held 2.5 s: `sync` and `settle` give up after about a second, the sync is owed and made after) and `issue832_a_cache_dropped_under_a_late_worker_leaves_its_lists` (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the top-up waiting again the first test fails (the frame took the workers' time); with no limit the second fails (sync took 2.5 s); with no sync retry it fails at "the first frame after they finish syncs"; with the lists freed instead of left the third crashed (freed under the worker); with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`ChainCache::top_up_reserves` (src/session.rs:2483) calls `settle()`, whose wait is `LivePool::settle`'s 200 µs sleep loop (3466-3469), from app.rs:4940 on every playing frame, under the engine lock. Under overload the callback's `lock_within` then misses and one more block goes silent on each frame; a worker that never returns freezes the interface. Found by both validation and review.

**Fix:** In `top_up_reserves` replace `self.settle();` with `if self.pending { return; }`: the reserves fill on the first frame after the workers finish. Give `LivePool::settle` a limit (about 1 s) and return `bool`; `sync` returns early when it fails and retries on the next frame; a cache dropped with workers still running `mem::forget`s its chains instead of freeing them under a worker. **Test:** `pending` forced on: a frame returns at once and the reserves fill after it clears; a worker held 3 s: `settle` returns false after about 1 s.

### - [x] 833. A track that fails on every block runs the panic message and the console lock on the audio thread each block (Low)

- **Status:** Fixed
- **Fixed:** 0.38.4: a track whose render fails is flagged (`PoolInner::failed`, per track) and not tried again until the next `sync` (silence meanwhile); the failure is counted (`take_failed`, `Shared::failed_tracks`) and the interface says it in the console once a playback (`App::watch_failed_tracks`; the count starts again at Play), never the audio thread; one panic hook, set by the first pool, prints nothing on threads marked as audio workers and passes the rest on (`quiet_worker_panics`); the mark is a guard (`alloc_count::AudioWorkerMark`) whose `Drop` unmarks, also when a worker fails (src/session.rs, src/alloc_count.rs, src/engine.rs, src/app.rs). Tests: `issue833_a_track_failing_every_block_is_tried_once` (50 blocks: tried once, 0 allocations on the audio thread or a worker after the first, one failure counted, silent, tried again after a sync), `issue833_the_engine_counts_a_failed_track_once`, `issue833_a_worker_that_fails_prints_nothing_and_is_unmarked` and `issue833_a_failed_track_is_told_once_a_playback` (src/tests_review.rs); #820's test now checks the count instead of the console.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the failed flag not checked the first test fails (tried every block); without the engine's count the second fails; without the hook, or with the mark's `Drop` doing nothing, the third fails; without the interface's watch, or without the reset at Play, the fourth fails; with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

#820's `render_guarded` (src/session.rs:~3480) catches the panic, but no panic hook is set, so the default hook formats and writes a message to stderr on every caught panic, on the audio thread or a worker (allocations and the stderr lock). The first failure's `console::log` takes a mutex and may write a file from whichever thread fails first, which can be the callback. A worker that panics outside `render_guarded` stays marked as an audio worker while it unwinds.

**Fix:** Keep a failed flag per pool slot (an `AtomicBool` in `PoolInner`): after the first failure `render_one` skips that track (silence) until the next `sync`. Set an atomic `track_failed` instead of calling `console::log`; the interface reads it (as with `late_blocks`) and logs once. Install one panic hook at startup that prints nothing on threads marked as audio workers (the `alloc_count` mark) and passes the rest to the default hook. Make the audio-worker mark a guard whose `Drop` unmarks. **Test:** a track made to panic on every block for 50 blocks: one console line, the track's render tried once, 0 allocations counted on the audio thread after the first block.

### - [x] 834. #823's first part: the late-block deadline is measured from after the engine lock, not from the callback's start (Low)

- **Status:** Fixed
- **Fixed:** 0.38.4: the output callback takes the clock as its first line and passes it in (`Shared::render_from`; `render` keeps taking the clock for the other callers), so the pool's deadline counts from the callback's start, before the wait for the engine's lock (src/engine.rs). Test: `issue834_the_deadline_counts_from_the_callbacks_start` (a 4096-frame block begun 60% of its time ago, workers held 300 ms: cut off within 80% of a block, src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the clock taken inside the render again the test fails (the call lasted a whole block); with the fix it passes.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`Shared::render` sets `block_start` (src/engine.rs:387) after `lock_within`, which can take up to 75% of the buffer, so the worst case is about 1.75 blocks plus the work after the pool. Removing `block_start` still passes every test.

**Fix:** Take `Instant::now()` as the first line of the output closure (engine.rs:2216), pass it into `Shared::render` (a parameter) and set `block_start` from it; remove the clock at engine.rs:387. **Test:** call the render path with a start instant 60% of a block in the past plus `hold_workers`: the block is cut off and counted late at one block's time from that start, not 1.6 blocks.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (0)

## Files: open, import, export (1: 1 Low)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

## Effects and plug-ins (1: 1 Low)

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

## Interface (3: 1 Medium, 2 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [x] 835. #829: Apply Effects Rack while a file is still importing deletes the rack's effects, with no Undo (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.4: Apply Effects Rack refuses while the file is loading ("Wait until the file has loaded") before changing anything, and changes the rack and its history only when the step was made (`AudioFile::push` now says whether it made one; src/rack.rs, src/app.rs); the Apply button is greyed out while the file loads, with a tooltip saying why. Test: `issue835_apply_effects_rack_waits_for_the_file_to_load` (src/tests_review.rs): Apply on a loading file leaves the audio, the rack and the rack's history and says why; once loaded it is one step.
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the check at the start taken out the test fails at the status (the rack is still kept, by the push check); with both taken out it fails at "the rack keeps its effect"; with the fix it passes. The greyed button by reading.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`apply_rack` (src/rack.rs:899-907): `f.push("Effects Rack", d)` refuses while the file is importing (app.rs:701-704), but `f.rack.retain(|s| !s.enabled)` and the new `f.rack_hist[f.hist_pos] = f.rack.clone()` still run and overwrite the previous step's rack. `rack.apply` (commands.rs:1567) and the Apply button (rack.rs:1653, enabled when the rack has slots and power) both reach it. Case: open a long file, add an effect while it loads, press Apply: the audio is not processed, the enabled effects disappear, and Undo can't bring them back (before 0.38.3 the catch-up step after the import could).

**Fix:** In `apply_rack` return false with a status ("Wait until the file has loaded") when `f.importing`, before any change. Also keep `hist_pos` before `push` and do the `retain` and the `rack_hist` overwrite only if `push` made a step, so any other refusal is safe too. Disable the Apply button while importing. **Test:** a file marked importing with an enabled Amplify in the rack: Apply leaves the audio, the rack and `rack_hist` unchanged and sets the status; after the import ends Apply works and is one Undo step.

### - [x] 836. #828's edge cases: a click in the field, a Tab with a key in the same frame, or a drag right after typing split or merge Undo steps (Low)

- **Status:** Fixed
- **Fixed:** 0.38.4: the plan's fix: the field keeps waiting whatever the pointer does (a click inside it no longer ends the wait), a field the focus moved to with a key takes over, and the number typed into the field just left gets its own step on that frame even with the pointer down (src/layout.rs). Case (2), Tab with a key in the same frame, did not go wrong in a real window: the number field writes the rack a frame after its key, so the move is seen first; a test keeps it so. (A same-frame detection of Tab and presses outside the field was tried and dropped: no test could fail without it.) Tests: `issue836_a_click_in_the_typed_field_keeps_one_step`, `issue836_tab_and_a_key_in_one_frame_make_one_step_a_field` and `issue836_a_drag_right_after_typing_is_its_own_step` (each with what Undo brings back; a real Amplify Rack Effect window, src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the wait ended while the pointer is down the first test fails (two steps); with the step for the field just left taken out the third fails (Undo took back the typed gain with the drag); the second passes before and after the fix (see above); with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/layout.rs:481-495: (1) `next = focused` is set only when `by_keys && !pointer`, so a click inside the field being typed in ends the wait: "1", click, "2" make two steps. (2) If one frame carries both the focus move from field A to B (Tab) and B's first key, `next` stays `None`; the next frame without a key makes a step for that one digit, and the rest of B's number a second. (3) Typing then dragging a slider: the press frame holds the step (pointer down), so one step covers the typed value and the drag.

**Fix:** Set `next = focused` whenever `by_keys || (typing && keys)`, regardless of the pointer (`rack_catch_up` is already held while the pointer is down). Before the existing call add `if left_field { f.rack_catch_up(false) }`, so a value typed in a field that loses focus gets its own step on that frame, even with the pointer down. **Tests** (a real Rack Effect window, as in #828's test): "1", a click in the same field, "2", Enter: one step; Tab then `Text("3")` in the same frame, "4", Enter: two steps in all (A's and B's); type "5" then drag a slider: two steps.

## Tests and startup (6: 1 Medium, 5 Low)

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
