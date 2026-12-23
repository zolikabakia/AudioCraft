# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-23: 30 open issues** (3 High, 7 Medium, 20 Low; 16 open, 8 fixed in part, 6 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed in part | 2026-12-21 | 2026-12-23 |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Fixed in part | 2026-12-22 | 2026-12-23 |
| 831 | Audio engine | Medium | #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test | Fixed in part | 2026-12-23 | 2026-12-23 |
| 837 | Audio engine | High | Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency | Fixed in part | 2026-12-23 | 2026-12-23 |
| 841 | Audio engine | Low | A stale `held_mix` can leave a newer mix unheld, so #830's use-after-free can still happen after two stalls | Fixed in part | 2026-12-23 | 2026-12-23 |
| 844 | Audio engine | High | Linux: after one SIGXCPU the real-time time limit is gone, so the next overrun gets the app killed again (#837's rest) | Fixed | 2026-12-23 | 2026-12-23 |
| 845 | Audio engine | High | #841 brought back the use-after-free: a source change during a worker stall frees the mix the late workers still read | Fixed | 2026-12-23 | 2026-12-23 |
| 846 | Audio engine | Medium | The device lead from cpal's timestamps is not clamped: a stalled worker can hold the callback, and the engine lock, for seconds | Fixed | 2026-12-23 | 2026-12-23 |
| 847 | Audio engine | Medium | A seek or Play-from during a worker stall plays the new position through the old effect tails, then the owed flush cuts in and pre-rolls again | Fixed | 2026-12-23 | 2026-12-23 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 843 | Tests and startup | Low | Test holes and timing-fragile tests from 0.38.4 | Fixed in part | 2026-12-23 | 2026-12-23 |
| 848 | Tests and startup | Low | #843's holes and three flaky timing tests from 0.38.5 | Fixed | 2026-12-23 | 2026-12-23 |
| 849 | Tests and startup | Medium | The full test suite takes 120-150 s, over the project's 120 s limit | Fixed | 2026-12-23 | 2026-12-23 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (10: 3 High, 5 Medium, 2 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed in part, see #807
- **Fixed:** 0.38.5: the rest is #807 (with #831 and #837) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #807 (with #831 and #837).
- **Fixed:** 0.38.4: the rest is #807 (with #821 and #831) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #807 (with #821 and #831).
- **Fixed:** 0.38.3: the rest is #821 (with #807) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821 (with #807).
- **Fixed:** 0.38.2: the rest is #806, #807 and #808 (fixed in the same version).
- **Note:** 2026-12-22: the fixer's own check, not a validation: see #806, #807 and #808.
- **Fixed:** 0.37.1: live playback renders tracks on a pool of real-time workers (`LivePool` in src/session.rs: logical processors - 1, at most 15, started once on the interface thread with the chain cache; raised priority, spin then park; the audio thread takes tracks too and waits for the last; nothing started or allocated per block). Tracks with a hosted plug-in, or clips with effects of their own, stay on the audio thread. Frees from the audio thread now go to a dropper thread with a queue of its own (4096 slots): they shared the builder's queue, which 64 tracks' rebuild requests kept full, so each replaced processor was freed on the audio thread. Tests: `issue799_live_tracks_render_on_the_pool_and_sound_the_same` (the workers render tracks, the sound is the same as on one thread) and `issue799_frees_never_wait_behind_a_full_build_queue` (src/tests_review.rs). Stress re-run: B2 64 tracks x 10 effects at 192 kHz: mean 1.29 ms of a 2.67 ms block (it was 9.6 ms), real-time headroom 2.06x (about 132 such tracks fit; it was 0.28x, about 18), 0 allocations on the audio thread (it was 13,618). 23 of 750 blocks are still over the deadline: every 32nd, where the session's Convolution Reverbs all transform their long partition at once (#805).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the pool switched off, the first test fails ("the pool's workers rendered tracks: 0"; 20 runs with 4 threads passed with it on); with frees put back into the build queue's place (freed here when it is full), the second fails (4 frees on the audio thread); with the fix both pass.
- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: its rest #807 is fixed in part (#831, #837, #844)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #807
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: its rest #807 is fixed in part (#831, #837)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #807
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: its rest #807 is fixed in part (#821, #831)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #807
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: its rests #806 and #808 proven; #807 is itself fixed in part (#821)
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: pool creation off (session.rs:2451), `drop_later` and `drop_effect_later` freeing on the calling thread each fail their test; the claim/busy/generation protocol read, no race. Not covered: the pool's workers are not counted for allocations and grow their scratch on first use (#806); the audio thread spins without limit on the workers, a stall on Linux and macOS (#807)

`src/session.rs` (`ChainCache::parallel`, `render_mix`): offline renders (export, mixdown) spread the tracks over the cores, but live playback renders every track and its effects on the audio thread alone. A 192 kHz session of 64 tracks, each with ten built-in effects and two lanes moving, took 9.6 ms on average (27 ms at the 99.9th percentile) per 512-frame block of 2.67 ms: 0.28 of real time, so about 18 such tracks fit on this 32-thread computer and the rest glitches. Pre-rendering helps only tracks whose sound doesn't change (no lanes moving).

**Reproduce:** `audiocraft --stress OUT`, row "B2 64 tracks × 10 effects at 192 kHz".

**Fix:** Render independent tracks on a small pool of real-time worker threads started with the output (no thread started or allocation made per block), joining before the master; keep the master and sends on the audio thread. **Test:** the B2 session at 192 kHz renders each block within its deadline on a computer with 8 or more cores.

### - [x] 807. The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback (Medium)

- **Status:** Fixed in part, see #831
- **Fixed:** 0.38.5: the rest is #831 (with #837) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #831 (with #837).
- **Fixed:** 0.38.4: the rest is #821 (with #831) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821 (with #831).
- **Fixed:** 0.38.3: the rest is #821 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821.
- **Fixed:** 0.38.2: the plan's "silence for a claimed track past the budget" was not done: a claimed track's worker is still writing its chain, its buffer and its signal slot, and the next block clears and refills those same lists (and may replace the `Mix` it reads), so leaving it behind is a data race; making it safe means giving each track's work its own lists. Done instead: the workers ask for the audio thread's urgency on Linux (real-time FIFO at a low priority, where the system allows it) and macOS (the user-interactive class) as on Windows (`raise_priority`); the audio thread's wait spins briefly, then gives the processor away (`yield_now`: on a busy machine the worker put aside may need this very core); and a block whose wait outlasts the block's own time is counted as a dropout (`LivePool::take_late`, `ChainCache::take_late`, `Shared::late_blocks`), shown in the CPU readout's tip (its colour turns to a warning) and said once in the console per rise (`App::watch_late_blocks`) (src/session.rs, src/engine.rs, src/app.rs, src/layout.rs). Tests: `issue807_a_worker_held_past_the_block_is_counted_as_late` (a test hook holds each worker 30 ms on every track it claims: the blocks are counted late) and `issue807_late_blocks_are_said_in_the_console` (src/tests_review.rs).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the count taken out the first test fails at "a block that waited past its time is counted as late"; with the console watch not called the second fails; with the fix both pass. The priority calls by reading (on GitHub's Linux machines no real-time rights are given: the call is refused and the thread stays as it was).
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: its rest is the Linux priority (#831, #837, #844)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #831
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: its rest is the Linux priority (#831, #837)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #831
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: the bounded wait proven through #821's deadline; the Linux rtkit priority is still open (#831)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #821
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the late count (session.rs:3302) and `watch_late_blocks` (app.rs:4933) each fail their test. Not done: the wait is still unbounded (session.rs:3290-3297), so a late worker drops the whole output (the callback holds the engine lock); the issue's deadline test doesn't exist (#821). Not proven: the link `late_blocks += take_late()` (engine.rs:595) and the Linux/macOS priority (by a read; SCHED_FIFO is refused without rights) (#823)
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`LivePool::render` (src/session.rs) waits with `while busy != 0 { spin_loop() }`. `raise_priority` works only on Windows, so on Linux and macOS a worker at normal priority that is pre-empted mid-track holds up the audio callback for as long as the scheduler keeps it off; before #799 that track ran on the audio thread itself. Case: Linux, a loaded machine, two or more pooled tracks: dropouts.

**Fix:** Raise the workers' priority on Linux and macOS too (or join the audio thread's work group), and bound the wait: past the block's budget the audio thread renders the unclaimed tracks itself or outputs silence for them and reports it. **Test:** a worker held up on purpose: the callback returns within its deadline.

### - [x] 831. #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test (Medium)

- **Status:** Fixed in part, see #837
- **Fixed:** 0.38.5: the rest is #837 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #837.
- **Fixed:** 0.38.4: (1) `audio_thread_priority` 0.38 is a Linux-only dependency (vendored with `dbus` 0.9.12, `libdbus-sys` 0.2.7 and, for the lock file, `mach2` 0.4.3): a worker whose `pthread_setschedparam` is refused asks rtkit over D-Bus (`promote_current_thread_to_real_time(4800, 48000)`: rtkit's limit on running without a sleep becomes 100 ms) and keeps the grant for its life; a worker under that limit sleeps 1 µs whenever 50 ms pass without a sleep, so a steady load never reaches it (the system ends the program past it) (`Priority`, `raise_priority`, src/session.rs; not in the tests, which reach no D-Bus). Linux builds need the D-Bus development package: added to CI's four Linux jobs, `scripts/build-linux.sh` (with a check) and the README; the cross build makes a D-Bus stand-in as it does for ALSA (`scripts/build-linux-cross.py`); the program now needs `libdbus-1.so.3`, on every desktop. (2) Tests, each failing without its guard: `issue831_a_block_under_late_workers_is_silent_at_once_and_touches_nothing` (the guard at the top of `render_mix`), `issue831_every_interface_path_waits_for_late_workers` (`flush`, `sync`, the frame's top-up, a dropped cache), `issue831_the_engine_waits_for_late_workers_before_handing_out_chains` (`live_chain`, `flush_outside`) and `issue831_a_late_playback_block_holds_the_mix` (`held_mix`) (src/tests_review.rs), with a test-only count of touches of the cache while late workers are busy (`ChainCache::note_touch`, `TOUCHED_WHILE_BUSY`).
- **Note:** 2026-12-23: the fixer's own check, not a validation: each guard taken out on its own fails its test: the `render_mix` guard ("nothing of theirs touched"), the settles in `flush`, `sync` and the cache's `Drop`, the top-up's skip, the settles in `live_chain` and `flush_outside`, and the `held_mix` hold in playback; with them all in place all pass. (1) checked by building: `cargo check --target x86_64-unknown-linux-gnu` (tests and program) and `scripts/build-linux-cross.py` (the program links and needs `libdbus-1.so.3`, `libasound.so.2` and glibc only); the rtkit call itself needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: its rest is #837 (fixed in part, #844)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #837
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: part 2 (the tests) proven: each guard removed fails its test (8 mutations). Part 1 builds Linux-only and is wired right (by read: `cfg(not(test))`), but the crate makes libdbus-1.so.3 a hard start-up dependency and sets a process-wide RLIMIT_RTTIME of 100 ms with no SIGXCPU handling, while a worker rests only between blocks: the app can be killed (#837)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #837
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

0.38.3 bounds the pool's wait (#821), but (1) on Linux, without the rights for SCHED_FIFO (the desktop default), the workers stay at normal priority, so under load they are pre-empted and blocks go silent; the `audio_thread_priority` crate (rtkit over D-Bus) was not added because that run was offline. (2) No test fails when the pending guard at the top of `render_mix` (src/session.rs:2633) is removed (a probe shows it works: without it a block under late workers rewrites `ctx` and renders every track, 5.34 ms), nor when the settles in `top_up_reserves`, `flush`, the engine's `live_chain` and `flush_outside`, or `LivePool::drop`, or the `held_mix` hold, are removed.

**Fix:** (1) Add `audio_thread_priority` as a Linux-only dependency (`[target.'cfg(target_os = "linux")'.dependencies]`) and call `promote_current_thread_to_real_time(block_frames, rate)` at worker start after the `pthread_setschedparam` try, ignoring failure (keep the handle alive for the thread's life). Check `cargo check --target x86_64-unknown-linux-gnu` and CI on Linux. If the crate can't be fetched, write down why here and leave this part open. (2) Tests with `hold_workers(40)`: after a late block the next `render_mix` returns in under 2 ms, silent, and `ctx` unchanged; one test per settle path, each failing without its settle (e.g. a `cfg(test)` counter of chain or list changes made while `busy != 0`, asserted 0); `held_mix.is_some()` after a late `Shared::render`.

### - [x] 837. Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency (High)

- **Status:** Fixed in part, see #844
- **Fixed:** 0.38.5: `audio_thread_priority` is gone (with its four vendored crates, `libdbus-1-dev` in CI, `scripts/build-linux.sh`'s D-Bus package and check, and the cross build's D-Bus stand-in: those files are back as they were in 0.38.3). A small rtkit helper on zbus (already in the Linux build through accesskit; its blocking API switched on, no new crate) asks rtkit once per process for its limits, sets `RLIMIT_RTTIME` within them and calls `MakeThreadRealtime` per worker; a refusal is remembered and later workers don't ask; every error is ignored (`src/rtkit.rs`). Two choices differ from the plan: the soft limit is half the hard one, not equal to it (with both equal the kernel checks the hard limit first and sends SIGKILL, so a SIGXCPU handler never runs); and the SIGXCPU handler demotes every registered worker to the normal class (the signal goes to the process, not to the late thread), with plain system calls only. A worker under rtkit's limit rests after each track once 40 ms have passed since it last slept (`Rest`, a real 100 µs sleep, inside the claim loop) (src/session.rs). The README credits zbus instead. Test: `issue837_a_busy_worker_rests_within_a_long_block` (a fake clock: 5 ms tracks for 120 ms rest at least twice, never more than 40 ms plus a track apart).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the rest due only after four times `EVERY` the test fails (no rest in 120 ms); with the fix it passes. The Linux build checked: `cargo check` and `cargo clippy --target x86_64-unknown-linux-gnu` (no warning from the change) and `scripts/build-linux-cross.py`, whose link list is libasound, libm, libc, ld-linux, libpthread and libdl: no libdbus. rtkit itself needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: the rest cadence (`Rest::due`) fails its test when changed; the Linux build, the dependency removal (no libdbus-sys, dbus or audio_thread_priority in Cargo.lock, vendor/, CI, scripts; README credits zbus) and the handler's safety by read. Not proven: the rest inside the claim loop (removing session.rs:3582-3585 passes; `priority.limited` is false in tests). After a first SIGXCPU the kernel raises the soft limit by 1 s, above the hard one, and the next pool is made real-time again: its next overrun gets SIGKILL (#844; found by review and validation both)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #844
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`audio_thread_priority` (vendor/crates/audio_thread_priority/src/rt_linux.rs:194-214, 303-327) sets RLIMIT_RTTIME for the whole process: soft 100 ms (SIGXCPU, which ends the process by default), hard rtkit's RTTimeUSecMax (200 ms, SIGKILL). A pool worker rests only between blocks (`rest_if_due`, src/session.rs:3496-3510, and only after 50 ms, with a 1 µs sleep that may not block). With a large ALSA period (4096-8192 frames, up to 170 ms a block) and a heavy session one worker can run past 100 ms without sleeping: the app vanishes with unsaved work, exactly for the desktop users #831 targets. Also: libdbus-sys links libdbus-1.so.3 with no dlopen option, so the app won't start on a system without it (containers, minimal installs) for an optional boost; each of up to 15 workers per pool asks rtkit itself (rtkit allows about 25 requests per 20 s), so a second pool is refused silently; on refusal the crate leaves the limit lowered; the README credits neither audio_thread_priority (MPL-2.0) nor mach2, nor the D-Bus C sources vendored under libdbus-sys. Found by both the review and the validation.

**Fix:** Replace `audio_thread_priority` with a small rtkit helper on **zbus** (pure Rust, already in the Linux build through accesskit; enable its blocking API): on `org.freedesktop.RealtimeKit1` read `MaxRealtimePriority` and `RTTimeUSecMax`, set RLIMIT_RTTIME soft = hard = `RTTimeUSecMax` (only if it is not already lower), call `MakeThreadRealtime(gettid(), min(prio, max))`, ignore every error. Remember a refusal in a static `AtomicBool` so later workers skip the D-Bus call; ask once per pool, not per worker if rtkit allows it. Install once a SIGXCPU handler (`sigaction`) that only calls `sched_setscheduler(0, SCHED_OTHER, ..)` (async-signal-safe syscall) so an overrun demotes the thread instead of killing the app. In `LivePool::work` call the rest check after each claimed track inside the claim loop, and make the rest a real sleep (`thread::sleep(100 µs)`) when 40 ms of running time have passed. Remove the four vendored crates, libdbus-1-dev from CI and build-linux.sh, and the cross-build D-Bus stub; update the README licence section. Check `cargo check --target x86_64-unknown-linux-gnu` and Linux CI; `ldd` on the built binary must not list libdbus. **Test:** a unit test of the rest cadence (a fake clock: a worker claiming tracks for 120 ms rests at least twice); the rtkit path by read and CI build (#332 for a real desktop).

### - [x] 841. A stale `held_mix` can leave a newer mix unheld, so #830's use-after-free can still happen after two stalls (Low)

- **Status:** Fixed in part, see #845
- **Fixed:** 0.38.5: `ChainCache::hold_mix` holds the mix the late workers read, replacing a different one held before (an earlier late block's, whose workers had finished), which goes to the dropper (`dsp::drop_mix_later`, a new `Dropped::Mix`); `free` lets the held mix go (to the dropper) as soon as the workers are found finished, on the audio thread or the interface; `set_source` holds the old mix while they are busy (src/session.rs, src/engine.rs, src/dsp.rs). Test: `issue841_the_held_mix_is_the_one_the_late_workers_read` (A held; replaced by B; B's late block holds B; A is let go; the hold ends with the block after the workers finish) (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the old code (the hold set only when none, and only `settle` clearing it) the test fails; with only the release in `free` taken out it fails at "the hold ends"; with the fix it passes.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: removing the release in `free` fails "the hold ends", but the replace path in `hold_mix` is wrong: a late block on mix A, `set_source(B)`, then B's silent block (or a second `set_source` during the stall) replaces the held A and frees it while the workers still read it: STATUS_ACCESS_VIOLATION and a segfault in two validators' probes (#845)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #845
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

The callback clears `pending` itself, but only `settle` clears `held_mix` (src/engine.rs:632, 681 check `held_mix.is_none()`; `set_source` at 366). Probe: mix A held; `set_source(B)` gives up its settle; A's workers finish; B's next block goes late: `held_mix` is still A, B is held only by `source` (strong count 2: test and source). A later `set_source(C)` that also gives up would free B under its workers. Needs back-to-back stalls over 1 s.

**Fix:** Where the callback holds a mix, if the held one is not `Arc::ptr_eq` to the playing one, replace it and send the old one to `drop_later` (never freed on the audio thread). Also clear `held_mix` (through `drop_later`) when the callback finds the workers finished. **Test:** the probe above: after B's late block `held_mix` is B; after the workers finish it is cleared.

### - [x] 844. Linux: after one SIGXCPU the real-time time limit is gone, so the next overrun gets the app killed again (#837's rest) (High)

- **Status:** Fixed
- **Fixed:** 0.38.6: rtkit's `RTTimeUSecMax` is kept with its proxy and `RLIMIT_RTTIME` is set again before every `MakeThreadRealtime` (`session::rttime_limits`: the hard limit at most rtkit's, the soft one at half of it, so a soft limit a SIGXCPU raised past the hard one comes back). The SIGXCPU handler demotes the thread it hit and every registered worker, notes the time, and keeps `errno`; after a refusal or a demotion no worker asks rtkit for 30 s, then they ask again (the permanent `REFUSED` is gone). At most 4 workers of a pool ask rtkit (`RTKIT_PER_POOL`). The D-Bus connection gives up a call after 500 ms. A park counts as a rest only when it slept at least 50 µs (`Rest::PARK_RESTS`). The module comment says SIGXCPU goes to the thread (src/rtkit.rs, src/session.rs). Tests: `issue844_the_rttime_limit_comes_back_to_half_the_hard_one` (the pure limit function: hard + 1 s soft gives half the hard one; a lower hard one is kept) and `issue844_a_worker_rests_inside_a_long_block` (a test switch `FORCE_LIMITED` makes the workers count as limited; one worker claiming 16 tracks of 8 ms rests at least twice, counted by `RESTS` at the claim-loop sleep).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the rest in the claim loop taken out the rest test fails (0 rests); with the soft limit not halved the limit test fails; with the fix both pass. Linux: `cargo clippy --all-targets --target x86_64-unknown-linux-gnu` clean. rtkit itself still needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/rtkit.rs:41-87: when SIGXCPU fires the kernel (`check_thread_timers`) raises the soft RLIMIT_RTTIME by 1 s for the process: 100 ms becomes 1.1 s, above rtkit's 200 ms hard limit. `limit_rttime` runs once (`get_or_init`) and `REFUSED` stays false, so the next pool (a new playback, device change, cache rebuild) asks rtkit again; its workers run real-time with no warning signal left, and a 200 ms render without blocking gets SIGKILL, the crash #837 was about. Also: the rest inside the claim loop (session.rs:3582-3585) is untested (`priority.limited` is false in tests); real-time threads that aren't workers are not demoted; one refusal is permanent for the session (rtkit allows about 25 requests per 20 s, a pool has up to 15 workers); the D-Bus calls have no timeout (a hung bus stalls workers ~25 s); `park_timeout` returning at once still resets the rest clock; the handler can change errno; the comment at rtkit.rs:87 says the signal goes to the process (the kernel sends it to the thread). Found by both the review and the validation.

**Fix:** Store rtkit's `RTTimeUSecMax` in `RtKit` and call `limit_rttime(max)` before every `MakeThreadRealtime` (it takes min(cur, hard/2), so it restores the soft limit). In the handler set a `DEMOTED` flag; while it is set `make_realtime` returns None for 30 s, then retries. Also demote the current thread in the handler (`sched_setscheduler(0, SCHED_OTHER)`) besides the registered workers; save and restore errno around the handler's body. Replace the permanent `REFUSED` with a refusal time: retry after 30 s; ask rtkit for at most 4 workers per pool (the rest stay normal). Build the connection with a 500 ms method timeout. Count a park as a rest only if it lasted at least 50 µs. Fix the comment. **Tests:** a pure function for the limit (cur = hard + 1 s gives hard/2); a test-only `FORCE_LIMITED` switch read by `raise_priority` and a `RESTS` counter at the sleep in the claim loop: a pooled session with one worker claiming tracks for 120 ms rests at least twice (must fail with the claim-loop rest removed).

### - [x] 845. #841 brought back the use-after-free: a source change during a worker stall frees the mix the late workers still read (High)

- **Status:** Fixed
- **Fixed:** 0.38.6: `ChainCache::hold_mix` only ever adds a hold (`if held_mix.is_none()`): the mix held is the one the late workers read, and it goes only through `free`, once they are found finished, before any new block. `Shared::set_source` is gone: it only assigned the field, since the late block already holds the mix (callers set `source`) (src/session.rs, src/engine.rs). Test: `issue845_a_source_change_during_a_stall_keeps_the_mix_the_workers_read` (a late block on A, a source change and a silent block, then a second change in the same stall: A lives on while the workers are busy, and goes once they finish).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `hold_mix` replacing a different held mix again (the 0.38.5 code) the test process crashes (the late workers read a freed mix); with the fix it passes, also in the full suite.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`ChainCache::hold_mix` (src/session.rs:2586-2593), called from `note_pool_block` (engine.rs:394-399, 692) and `set_source`, replaces a held mix: workers late on mix A (A held); `set_source(B)`; the next callback is silent (workers busy) and `note_pool_block(&B)` sees `pending` and replaces A with B, sending A to the dropper, which frees it while the workers read it. Two `set_source` calls in one stall do the same; a fader drag sends a source every frame, so one stall is enough. Two validators' probes crashed the test process (STATUS_ACCESS_VIOLATION; segfault, exit 139). Before 0.38.5 the hold was set only when none was held. #841's test lets the workers finish before B's first block, so it misses it. The hold in `set_source` is redundant (`note_pool_block` already holds), so its test can't fail.

**Fix:** Make `hold_mix` only ever add a hold: `if self.held_mix.is_none() { self.held_mix = Some(m.clone()); }` (`free()` already lets go of a finished hold before any new block is published, which is what #841 needed). Remove the redundant hold from `set_source`, or keep it and test it by making the block late through `render_mix` directly. **Tests:** play `pool_session(16)`, `late_engine_block(&mut s, 300)`, `set_source(Mix(B))`, `s.render(256)`: a `Weak` to A still upgrades while the pool is busy; the same with two `set_source` calls in one stall; after the workers finish, A is released. Must crash or fail with the old replace logic.

### - [x] 846. The device lead from cpal's timestamps is not clamped: a stalled worker can hold the callback, and the engine lock, for seconds (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.6: `pool_budget` trusts the device's lead up to `MAX_LEAD_BUDGET` (50 ms) or four blocks if those are longer, never less than the block (the floor applied last, so the bounds can't cross). A negative lead is already none (`checked_duration_since`), and a `Duration` has no non-finite value (src/session.rs). `workers_busy()` stays the one place that decides; no wait was added on the audio thread. Test: `issue846_the_device_lead_is_bounded` (64, 1024 and 8192 frames, leads of 0, a block, 2 s, 10 s and `Duration::MAX`).
- **Note:** 2026-12-23: the fixer's own check, not a validation: without the upper bound the test fails at a 2 s lead; with the fix it passes.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`device_lead` (src/engine.rs:1218, session.rs:2307) → `pool_budget` uses 0.9 × the lead with no upper bound. WASAPI's playback time includes hardware latency (Bluetooth), ALSA's pulse plug-in and some dmix setups report 0.2-2 s, and when clocks disagree it can be huge. Probe: a 64-frame block with a 10 s lead and workers held 500 ms made `render_from` wait 500 ms with the engine lock held: the interface freezes (#838 again) and the device underruns.

**Fix:** Clamp it: `budget = (0.9 * lead).min(0.05_f64.max(4.0 * block)).max(block)` (bounds can't cross: the max is applied last). Treat a non-finite or negative lead as none. **Test:** a unit test of `pool_budget` with leads of 0, a block, 2 s, 10 s and `f64::MAX`: never above max(50 ms, 4 blocks), never below the block.

### - [x] 847. A seek or Play-from during a worker stall plays the new position through the old effect tails, then the owed flush cuts in and pre-rolls again (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.6: while a flush is owed (`flush_owed`: a seek or Play-from while the workers were late), `Shared::render_from` outputs silence and leaves the position where the seek put it (meters fall back, input monitoring goes on: `idle_block`, shared with the stopped path; held time is counted while recording). `catch_up_owed` makes the flush once the workers are free, and playback then starts with a normal pre-roll. No wait on the audio thread; `workers_busy()` still decides (src/engine.rs). Test: `issue847_a_seek_during_a_stall_waits_for_its_flush` (40 blocks of tails, a late block, a seek to 1 s: the blocks before the flush are silent and the position stays; after `catch_up_owed` the output matches a fresh render from 1 s within 1e-6).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the owed-flush silence taken out the test fails (the old tails are heard at the new position); with the fix it passes.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Since #838 the `set` closures (app.rs:3823, 3962) run at once and the flush is only marked owed (engine.rs:2164-2167, `catch_up_owed` 335-346). When the workers finish, blocks at the new position play with the old tails and delay lines (the #341 problem); a UI frame later the owed flush cuts them (a click), sets `primed = false`, and the pre-roll runs again in mid-playback: a silent stretch.

**Fix:** While `flush_owed` is set, `Shared::render` outputs silence and does not move the position; `catch_up_owed` flushes once the workers are free, and playback starts with a normal pre-roll. **Test:** a seek during a held stall: blocks rendered before `catch_up_owed` are silent and `pos` is unchanged; after it the first audible block starts at the new position with no old tail (compare against a fresh render from that position).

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

## Interface (1: 1 Low)

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

## Tests and startup (9: 2 Medium, 7 Low)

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

### - [x] 843. Test holes and timing-fragile tests from 0.38.4 (Low)

- **Status:** Fixed in part, see #848
- **Fixed:** 0.38.5: (1) `note_touch` counts on a worker rendering a track this moment (a test-only count around each render), whatever `pending` says; (2) the cycle-4 and cycle-5 pool tests check times as shares of the time workers are held (`HOLD_MS`, `hold_share`), never fixed milliseconds; (3) tests for the holes: a panic on another thread reaches the hook before (`PASSED_ON`), `set_source` keeps the old mix for late workers, a late pre-roll chunk is counted (in #830's test), and the output callback starts its clock before the lock (#839's callback test); (4) Apply Effects Rack refused by `push` for any reason says so ("nothing was applied"); (5) at exit `release_plugins` waits for late workers without a limit and says so in the console past a second (`settle_at_exit`), so plug-in chains end before their modules' exits (src/session.rs, src/engine.rs, src/rack.rs, src/app.rs). Tests: `issue843_other_threads_panics_reach_the_hook_before`, `issue843_a_refused_apply_says_why` (a test switch makes `push` refuse), `issue843_the_exit_waits_for_late_workers`, and the rewritten `issue830_replacing_the_source_keeps_the_old_mix_for_late_workers` (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `free` clearing `pending` without checking the workers, `issue831_a_block_under_late_workers…` fails on the touch count (1); with the hook passing nothing on, with the status line taken out, with `settle_at_exit` not waiting, and with `set_source` holding nothing, each test fails; without the pre-roll's count #830's test fails at "the late pre-roll block is counted"; with the callback's clock started after the lock #839's callback test fails; with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: (1) the touch counter on busy alone, (2) share-based limits (by read), (3c) the pre-roll late count, (3d) the callback's start instant, (4) the refused-apply status and (5) the wait inside `settle_at_exit` each proven. Holes: (3a) passes with `before(info)` removed; (3b) passes with `set_source`'s hold removed; (5) the real call site (engine.rs:257) is unreached; the pre-roll's failed-track count untested (#848)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #848
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) `note_touch` (src/session.rs:2309) counts only when `pending && busy`, so a guard that clears `pending` without waiting is missed (the busy-only variant of the `render_mix` guard was caught only by a 2 ms timing check). (2) New tests assert wall-clock times under 2 ms (`issue831_a_block_under_late_workers…`) and 10 ms (`issue831_every_interface_path…`, `issue832_the_frames_top_up…`): one pre-emption on a shared CI runner fails them. (3) No test: non-worker panics reach the previous hook; `set_source`'s hold when `settle` gives up; the pre-roll branch's late and failed counts; #834's closure call site (the test calls `render_from` directly). (4) `apply_rack` returns false without a status if `push` refuses for another reason (rack.rs:907), so `rack.apply` reports a stale "Ready". (5) A cache forgotten at shutdown during a stall also forgets plug-in chains, so those instances are not terminated before `ExitDll` (AGENTS.md).

**Fix:** (1) Count on `pool.busy()` alone. (2) Compare against a share of the time the workers are held (e.g. under 25% of `hold_ms`), as d0637bef did. (3) A test per hole: a non-worker thread's panic calls a counting previous hook; `set_source` with a held worker past the limit keeps the old mix alive (`Weak`); a late pre-roll chunk raises `late_blocks`; the output closure passes its own start instant (a `cfg(test)` hook records it). (4) Set a status before that `return false`. (5) Before forgetting, move plug-in chains out and terminate them on the main thread once the workers finish, or wait for the workers without a limit at shutdown only (the pool is quitting; say so in the console after 1 s).

### - [x] 848. #843's holes and three flaky timing tests from 0.38.5 (Low)

- **Status:** Fixed
- **Fixed:** 0.38.6: (3a) under `cfg(test)` the previous panic hook is wrapped, so `PASSED_ON` counts inside it (a hook not called fails the test). (5) an Engine test reaches the real exit: a block made late past the settle limit, then `Engine::shutdown()` waits for the workers (`settle_at_exit`) and no cache is left over. The pre-roll's failed-track count has a test. Flaky tests: #843's exit test and #832's give-up test hold past three settle limits (derived from it, #849); #832's dropped-cache test leaks its mix (`Box::leak`) instead of a 700 ms sleep and drop, so a starved worker never reads freed memory; #840's tiny-callback test holds 1 ms. Drop queue full: `dsp::drop_mix_later` gives the mix back, and `free` keeps it in `retired` (room reserved with the live cache) and sends it again on the next `free`; it is never freed in the callback (src/session.rs, src/dsp.rs). Tests: `issue848_a_full_drop_queue_keeps_the_mix_for_later` (a test switch makes the queue count as full), `issue848_the_engines_exit_waits_for_late_workers`, `issue848_a_track_failing_in_the_preroll_is_counted`, and the reworked #843 hook test.
- **Note:** 2026-12-23: the fixer's own check, not a validation: each fails on its own mutation: the mix dropped at once when the queue is full, the previous hook not called, the exit without `settle_at_exit`, and the pre-roll failure not counted; with the fix all pass, also in two full runs.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(3a) the non-worker panic test passes with `before(info)` removed (`PASSED_ON` counts before that call); (3b) `set_source`'s hold is untestable (see #845); (5) no test calls `release_plugins` or `Engine::shutdown`, so `settle_at_exit`'s real call site (engine.rs:257) is unreached; the pre-roll's failed-track count is untested. Flaky: `issue843_the_exit_waits_for_late_workers` has ~100 ms margin (1100 ms hold against the 1000 ms limit); `issue832_a_cache_dropped…` drops `mix` ~400 ms after the held worker wakes while it still reads it (a starved worker would crash the test binary); `issue840_tiny_callbacks_still_preroll` asserts an exact chunk count with ~3 ms slack. Also: if the 4096-slot drop queue is full, `free()` frees the held mix on the audio thread.

**Fix:** (3a) under `cfg(test)` wrap the previous hook so the counter sits inside it. (5) an Engine test: a block made late (hold past the limit), then `shutdown()`: the pool is not busy afterwards and `CACHES_LEFT` didn't rise. Pre-roll failed count: `fail_next_track()` during a latent pre-roll gives `failed_tracks == 1` while not primed. Flaky: hold 1400 ms (or derive it from the limit, see #849); `std::mem::forget(mix)` instead of the 700 ms sleep and drop; hold 1 ms or assert a range. Drop queue full: keep the mix held until a later block can send it, never free it on the audio thread.

### - [x] 849. The full test suite takes 120-150 s, over the project's 120 s limit (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.6: `SETTLE_LIMIT`, `dsp::LOST_AFTER` and `app::REFUSALS_SAID_AFTER` are 150 ms under `cfg(test)` (1 s, 500 ms and 1 s in the app), and the tests that waited them out derive their waits from them. The every_command and odd-audio loops close what a command opened instead of building a new harness each time (`run_and_close`), and the clicking test settles only when something opened. item168 checks that the scripts run the licence generator and that it refuses an unlisted crate (it now checks every Cargo.lock crate is listed), instead of running it. The stress `_short` runs are shorter where the check keeps its meaning; #378, #133 and #391 wait less; cleanup-c5 E23 (b)-(d) replace fixed sleeps with the checks they stood for. Kept, so no test is weaker: `--test-threads=1`, #804's 3 s video run, the stress drift recording. Time of the full suite (`cargo test`, 1108 tests before, 1116 after): 121.5 s before, 88.8-89.8 s on a quiet machine (97 s with other programs using the processor) after.
- **Note:** 2026-12-23: the fixer's own check, not a validation: the per-test times before and after (`--report-time`); every new or changed timing test passes in repeated full runs; the mutation checks of #844-#848 still fail as before.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Measured at f8b3142e: about 120-127 s alone, 151.6 s under load (1108 tests). tests_app 83 s, tests_review 41 s; 29 tests of 1 s or more take 82 s together. Slowest: every_command_on_odd_audio 9.6-16.3 s, every_command_in_a_multitrack_session 10.2 s, clicking_everywhere_never_panics 7.2-11.2 s, item168 licences 9.1 s (starts Python, reads vendor/), stress part_a_short 3.6 s, video issue804 3.2 s, every_command_with_a_file_open 3.2 s, issue391 3.0 s, stress part_c_short 2.5 s. Fixed waits: `ChainCache::SETTLE_LIMIT` 1 s, the "after a second" lost-answer timers (#749/#765/#781/#802), engine.rs:3116 1000 ms, the #832/#843 holds.

**Fix:** Without weakening any test and keeping `--test-threads=1`: (1) make `SETTLE_LIMIT` and the lost-answer timer test-configurable (a `cfg(test)` value of 150 ms) and derive the tests' holds from it (e.g. 1.4 × the limit); (2) in the every_command and clicking tests build the harness and demo audio once per test and step only the frames each command needs; (3) item168: read only each locked crate's Cargo.toml (or move the generator into check-build-files.py and CI); (4) shorten the stress `_short` runs and give the video slow-decoder test a fake clock; (5) cleanup-c5 E23's sleep cuts. Target: under 90 s alone. **Check:** time the full suite before and after; every test still fails on its own mutation where one exists.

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
