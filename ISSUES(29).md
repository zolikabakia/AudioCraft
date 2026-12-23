# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-23: 29 open issues** (1 High, 8 Medium, 20 Low; 16 open, 2 fixed in part, 11 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed | 2026-12-21 | 2026-12-23 |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Fixed | 2026-12-22 | 2026-12-23 |
| 831 | Audio engine | Medium | #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test | Fixed | 2026-12-23 | 2026-12-23 |
| 837 | Audio engine | High | Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency | Fixed | 2026-12-23 | 2026-12-23 |
| 838 | Audio engine | Medium | During a worker stall over 1 s the interface still freezes: the owed-sync retry waits a second every frame, and Play or a seek is lost | Fixed | 2026-12-23 | 2026-12-23 |
| 839 | Audio engine | Medium | Small device buffers: #821's deadline turns worker jitter into sure silent blocks that the device's queue would have absorbed | Fixed | 2026-12-23 | 2026-12-23 |
| 840 | Audio engine | Medium | At small buffers a latent chain's live pre-roll can stay silent forever: Play never starts | Fixed | 2026-12-23 | 2026-12-23 |
| 841 | Audio engine | Low | A stale `held_mix` can leave a newer mix unheld, so #830's use-after-free can still happen after two stalls | Fixed | 2026-12-23 | 2026-12-23 |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 836 | Interface | Low | #828's edge cases: a click in the field, a Tab with a key in the same frame, or a drag right after typing split or merge Undo steps | Fixed | 2026-12-23 | 2026-12-23 |
| 842 | Interface | Medium | #836: after a key goes into a Rack Effect field, graph drags make no Undo step until the field loses focus | Fixed | 2026-12-23 | 2026-12-23 |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Open | 2026-12-20 |  |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Open | 2026-12-20 |  |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Open | 2026-12-21 |  |
| 843 | Tests and startup | Low | Test holes and timing-fragile tests from 0.38.4 | Fixed | 2026-12-23 | 2026-12-23 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (9: 1 High, 6 Medium, 2 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

### - [x] 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Status:** Fixed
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

- **Status:** Fixed
- **Fixed:** 0.38.5: the rest is #831 (with #837) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #831 (with #837).
- **Fixed:** 0.38.4: the rest is #821 (with #831) (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821 (with #831).
- **Fixed:** 0.38.3: the rest is #821 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #821.
- **Fixed:** 0.38.2: the plan's "silence for a claimed track past the budget" was not done: a claimed track's worker is still writing its chain, its buffer and its signal slot, and the next block clears and refills those same lists (and may replace the `Mix` it reads), so leaving it behind is a data race; making it safe means giving each track's work its own lists. Done instead: the workers ask for the audio thread's urgency on Linux (real-time FIFO at a low priority, where the system allows it) and macOS (the user-interactive class) as on Windows (`raise_priority`); the audio thread's wait spins briefly, then gives the processor away (`yield_now`: on a busy machine the worker put aside may need this very core); and a block whose wait outlasts the block's own time is counted as a dropout (`LivePool::take_late`, `ChainCache::take_late`, `Shared::late_blocks`), shown in the CPU readout's tip (its colour turns to a warning) and said once in the console per rise (`App::watch_late_blocks`) (src/session.rs, src/engine.rs, src/app.rs, src/layout.rs). Tests: `issue807_a_worker_held_past_the_block_is_counted_as_late` (a test hook holds each worker 30 ms on every track it claims: the blocks are counted late) and `issue807_late_blocks_are_said_in_the_console` (src/tests_review.rs).
- **Note:** 2026-12-22: the fixer's own check, not a validation: with the count taken out the first test fails at "a block that waited past its time is counted as late"; with the console watch not called the second fails; with the fix both pass. The priority calls by reading (on GitHub's Linux machines no real-time rights are given: the call is refused and the thread stays as it was).
- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: its rest is the Linux priority (#831, #837)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #831
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `37b959c8`: the bounded wait proven through #821's deadline; the Linux rtkit priority is still open (#831)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #821
- **Note:** 2026-12-22, validation (the review session, not the fixer) at `6be3a6ef`: the late count (session.rs:3302) and `watch_late_blocks` (app.rs:4933) each fail their test. Not done: the wait is still unbounded (session.rs:3290-3297), so a late worker drops the whole output (the callback holds the engine lock); the issue's deadline test doesn't exist (#821). Not proven: the link `late_blocks += take_late()` (engine.rs:595) and the Linux/macOS priority (by a read; SCHED_FIFO is refused without rights) (#823)
- **Note:** 2026-12-22: came back after a fix: left out of the next fix run, as the person asked

`LivePool::render` (src/session.rs) waits with `while busy != 0 { spin_loop() }`. `raise_priority` works only on Windows, so on Linux and macOS a worker at normal priority that is pre-empted mid-track holds up the audio callback for as long as the scheduler keeps it off; before #799 that track ran on the audio thread itself. Case: Linux, a loaded machine, two or more pooled tracks: dropouts.

**Fix:** Raise the workers' priority on Linux and macOS too (or join the audio thread's work group), and bound the wait: past the block's budget the audio thread renders the unclaimed tracks itself or outputs silence for them and reports it. **Test:** a worker held up on purpose: the callback returns within its deadline.

### - [x] 831. #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.5: the rest is #837 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #837.
- **Fixed:** 0.38.4: (1) `audio_thread_priority` 0.38 is a Linux-only dependency (vendored with `dbus` 0.9.12, `libdbus-sys` 0.2.7 and, for the lock file, `mach2` 0.4.3): a worker whose `pthread_setschedparam` is refused asks rtkit over D-Bus (`promote_current_thread_to_real_time(4800, 48000)`: rtkit's limit on running without a sleep becomes 100 ms) and keeps the grant for its life; a worker under that limit sleeps 1 µs whenever 50 ms pass without a sleep, so a steady load never reaches it (the system ends the program past it) (`Priority`, `raise_priority`, src/session.rs; not in the tests, which reach no D-Bus). Linux builds need the D-Bus development package: added to CI's four Linux jobs, `scripts/build-linux.sh` (with a check) and the README; the cross build makes a D-Bus stand-in as it does for ALSA (`scripts/build-linux-cross.py`); the program now needs `libdbus-1.so.3`, on every desktop. (2) Tests, each failing without its guard: `issue831_a_block_under_late_workers_is_silent_at_once_and_touches_nothing` (the guard at the top of `render_mix`), `issue831_every_interface_path_waits_for_late_workers` (`flush`, `sync`, the frame's top-up, a dropped cache), `issue831_the_engine_waits_for_late_workers_before_handing_out_chains` (`live_chain`, `flush_outside`) and `issue831_a_late_playback_block_holds_the_mix` (`held_mix`) (src/tests_review.rs), with a test-only count of touches of the cache while late workers are busy (`ChainCache::note_touch`, `TOUCHED_WHILE_BUSY`).
- **Note:** 2026-12-23: the fixer's own check, not a validation: each guard taken out on its own fails its test: the `render_mix` guard ("nothing of theirs touched"), the settles in `flush`, `sync` and the cache's `Drop`, the top-up's skip, the settles in `live_chain` and `flush_outside`, and the `held_mix` hold in playback; with them all in place all pass. (1) checked by building: `cargo check --target x86_64-unknown-linux-gnu` (tests and program) and `scripts/build-linux-cross.py` (the program links and needs `libdbus-1.so.3`, `libasound.so.2` and glibc only); the rtkit call itself needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: part 2 (the tests) proven: each guard removed fails its test (8 mutations). Part 1 builds Linux-only and is wired right (by read: `cfg(not(test))`), but the crate makes libdbus-1.so.3 a hard start-up dependency and sets a process-wide RLIMIT_RTTIME of 100 ms with no SIGXCPU handling, while a worker rests only between blocks: the app can be killed (#837)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #837
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

0.38.3 bounds the pool's wait (#821), but (1) on Linux, without the rights for SCHED_FIFO (the desktop default), the workers stay at normal priority, so under load they are pre-empted and blocks go silent; the `audio_thread_priority` crate (rtkit over D-Bus) was not added because that run was offline. (2) No test fails when the pending guard at the top of `render_mix` (src/session.rs:2633) is removed (a probe shows it works: without it a block under late workers rewrites `ctx` and renders every track, 5.34 ms), nor when the settles in `top_up_reserves`, `flush`, the engine's `live_chain` and `flush_outside`, or `LivePool::drop`, or the `held_mix` hold, are removed.

**Fix:** (1) Add `audio_thread_priority` as a Linux-only dependency (`[target.'cfg(target_os = "linux")'.dependencies]`) and call `promote_current_thread_to_real_time(block_frames, rate)` at worker start after the `pthread_setschedparam` try, ignoring failure (keep the handle alive for the thread's life). Check `cargo check --target x86_64-unknown-linux-gnu` and CI on Linux. If the crate can't be fetched, write down why here and leave this part open. (2) Tests with `hold_workers(40)`: after a late block the next `render_mix` returns in under 2 ms, silent, and `ctx` unchanged; one test per settle path, each failing without its settle (e.g. a `cfg(test)` counter of chain or list changes made while `busy != 0`, asserted 0); `held_mix.is_some()` after a late `Shared::render`.

### - [x] 837. Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency (High)

- **Status:** Fixed
- **Fixed:** 0.38.5: `audio_thread_priority` is gone (with its four vendored crates, `libdbus-1-dev` in CI, `scripts/build-linux.sh`'s D-Bus package and check, and the cross build's D-Bus stand-in: those files are back as they were in 0.38.3). A small rtkit helper on zbus (already in the Linux build through accesskit; its blocking API switched on, no new crate) asks rtkit once per process for its limits, sets `RLIMIT_RTTIME` within them and calls `MakeThreadRealtime` per worker; a refusal is remembered and later workers don't ask; every error is ignored (`src/rtkit.rs`). Two choices differ from the plan: the soft limit is half the hard one, not equal to it (with both equal the kernel checks the hard limit first and sends SIGKILL, so a SIGXCPU handler never runs); and the SIGXCPU handler demotes every registered worker to the normal class (the signal goes to the process, not to the late thread), with plain system calls only. A worker under rtkit's limit rests after each track once 40 ms have passed since it last slept (`Rest`, a real 100 µs sleep, inside the claim loop) (src/session.rs). The README credits zbus instead. Test: `issue837_a_busy_worker_rests_within_a_long_block` (a fake clock: 5 ms tracks for 120 ms rest at least twice, never more than 40 ms plus a track apart).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the rest due only after four times `EVERY` the test fails (no rest in 120 ms); with the fix it passes. The Linux build checked: `cargo check` and `cargo clippy --target x86_64-unknown-linux-gnu` (no warning from the change) and `scripts/build-linux-cross.py`, whose link list is libasound, libm, libc, ld-linux, libpthread and libdl: no libdbus. rtkit itself needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`audio_thread_priority` (vendor/crates/audio_thread_priority/src/rt_linux.rs:194-214, 303-327) sets RLIMIT_RTTIME for the whole process: soft 100 ms (SIGXCPU, which ends the process by default), hard rtkit's RTTimeUSecMax (200 ms, SIGKILL). A pool worker rests only between blocks (`rest_if_due`, src/session.rs:3496-3510, and only after 50 ms, with a 1 µs sleep that may not block). With a large ALSA period (4096-8192 frames, up to 170 ms a block) and a heavy session one worker can run past 100 ms without sleeping: the app vanishes with unsaved work, exactly for the desktop users #831 targets. Also: libdbus-sys links libdbus-1.so.3 with no dlopen option, so the app won't start on a system without it (containers, minimal installs) for an optional boost; each of up to 15 workers per pool asks rtkit itself (rtkit allows about 25 requests per 20 s), so a second pool is refused silently; on refusal the crate leaves the limit lowered; the README credits neither audio_thread_priority (MPL-2.0) nor mach2, nor the D-Bus C sources vendored under libdbus-sys. Found by both the review and the validation.

**Fix:** Replace `audio_thread_priority` with a small rtkit helper on **zbus** (pure Rust, already in the Linux build through accesskit; enable its blocking API): on `org.freedesktop.RealtimeKit1` read `MaxRealtimePriority` and `RTTimeUSecMax`, set RLIMIT_RTTIME soft = hard = `RTTimeUSecMax` (only if it is not already lower), call `MakeThreadRealtime(gettid(), min(prio, max))`, ignore every error. Remember a refusal in a static `AtomicBool` so later workers skip the D-Bus call; ask once per pool, not per worker if rtkit allows it. Install once a SIGXCPU handler (`sigaction`) that only calls `sched_setscheduler(0, SCHED_OTHER, ..)` (async-signal-safe syscall) so an overrun demotes the thread instead of killing the app. In `LivePool::work` call the rest check after each claimed track inside the claim loop, and make the rest a real sleep (`thread::sleep(100 µs)`) when 40 ms of running time have passed. Remove the four vendored crates, libdbus-1-dev from CI and build-linux.sh, and the cross-build D-Bus stub; update the README licence section. Check `cargo check --target x86_64-unknown-linux-gnu` and Linux CI; `ldd` on the built binary must not list libdbus. **Test:** a unit test of the rest cadence (a fake clock: a worker claiming tracks for 120 ms rests at least twice); the rtkit path by read and CI build (#332 for a real desktop).

### - [x] 838. During a worker stall over 1 s the interface still freezes: the owed-sync retry waits a second every frame, and Play or a seek is lost (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.5: one test decides whether late workers are busy (`ChainCache::workers_busy`), and nothing on the interface waits for them any more: `ChainCache::free` (busy: false; else the late block is over) opens `sync`, `flush`, the frame's reserve top-up, `live_chain` and `flush_outside`; a sync or flush kept off is owed and made by `Shared::catch_up_owed` on the first frame after the workers finish, each frame whether playing or not (src/session.rs, src/engine.rs, src/app.rs). `flush_outside` always runs its `after` (the new position, Play), skipping only the flush while the workers are busy. Only a cache going away still waits (`settle`, 1 s; at exit without a limit, #843). Tests: `issue832_a_worker_that_does_not_return_freezes_nothing` (a sync owed at once and the top-up back at once with a worker held 2.5 s; the sync made after) and `issue831_the_engine_waits_for_late_workers_before_handing_out_chains` (no chain and no flush while busy, waiting for none; `after` sets the position at once; the owed flush made once they finish) (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `sync` waiting again (`settle`) the first test fails (the sync took about a second); with `after` skipped while busy the second fails at "what follows the flush happens now"; with `live_chain` waiting again it fails at once; with the fix both pass.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`Shared::top_up` (src/engine.rs:337-344), called under the engine lock every playing frame, retries an owed `sync_mix_chains`, whose `sync` → `settle` waits up to `SETTLE_LIMIT` (1 s). Measured: `top_up` took 1.0005 s with a sync owed and the workers busy: the interface runs at 1 frame a second and the callback misses the lock every block, the freeze #832 meant to remove. `flush_outside` (engine.rs:2038-2042) returns without running `after` when `settle` gives up, so the new position, end, loop start and `playing = true` (app.rs:3813-3822, 3964; dialogs.rs:798) are dropped: Play or a seek does nothing. plugdock's `with_live_proc` → `live_chain` also waits on `settle` (older; was unbounded).

**Fix:** Add `ChainCache::workers_busy()` (pending and pool busy). `top_up` retries the owed sync only when `!workers_busy()`. `flush_outside` always runs `after(&mut s)` under the lock and skips only the flush when the workers are busy (do the flush on the next frame through an owed flag). `live_chain` returns `None` while busy (the caller already handles no chain). **Test:** `hold_workers` past 1 s with a sync owed: `top_up` returns in under 10% of a block's time; Play during the stall sets `playing` and the position; after release the sync and flush happen.

### - [x] 839. Small device buffers: #821's deadline turns worker jitter into sure silent blocks that the device's queue would have absorbed (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.5: the pool's deadline is the time the device has: the output callback reads cpal's timestamp (playback minus callback, `device_lead`) and passes it through `Shared::render_from`, and `pool_budget` gives 90% of it, never less than the block; without it two blocks, at least `NO_LEAD_FLOOR` (src/session.rs, src/engine.rs). The output callback is now built by `output_callback` so a test can run it. Two differences from the plan: the floor without a lead is 20 ms, not 2 ms (drivers give the timestamp; renders outside a callback, the tests' among them, don't, and a 2 ms cut silenced a block on CI); and the extra 25% wait in `render_mix`'s pending guard is not done, as the person asked for no new waits on the audio thread. The special deadline d0637bef gave `delay_lines_are_sample_exact` is removed and the test passes. Tests: `issue839_the_deadline_is_the_time_the_device_has` (with a three-block lead, workers held 1.5 blocks make no block silent; held 4 blocks the block is silent and counted) and `issue839_the_callback_counts_from_its_start_with_the_device_lead` (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the lead ignored the first test fails; with the callback passing no lead the second fails ("the pool has 90% of the device's lead"); with the fix both pass.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

The pool's deadline is the block's own time (`frames/rate`). In a probe with 64-frame blocks under load and workers at normal priority (Linux without rtkit), wake-up jitter of 0.1-20 ms silenced 8-23 blocks, where the unbounded wait had 7-21 overruns, only 4-7 past twice the block; a device that queues 2 or more periods survived most of those. d0637bef had to give `delay_lines_are_sample_exact` (97-frame blocks) a generous deadline because Linux CI made a silent block. With raised priority (Windows) none went silent.

**Fix:** Base the deadline on the time the device really has: in the output callback read cpal's `info.timestamp()` and use `max(0.9 × (playback − callback), frames/rate)`; when the timestamp is missing use `max(2 × frames/rate, 2 ms)`. Pass it through `render_from` as `block_time`. In `render_mix`'s pending guard, wait up to 25% of `block_time` for `busy == 0` before going silent. **Test:** `hold_workers` for 1.5 blocks with a 64-frame block and a 3-block device lead: no silent block; held for 4 blocks: silent and counted late. Remove the special deadline from `delay_lines_are_sample_exact` and keep it passing.

### - [x] 840. At small buffers a latent chain's live pre-roll can stay silent forever: Play never starts (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.5: a pre-roll chunk's workers have the chunk's own time (`block_time` raised to the chunk's length for its render: its sound is not played); a chunk that goes late is counted as fed (its workers finish it; the tracks on the audio thread skip it), so no chain is fed twice and the pre-roll always moves on; two late chunks in a row end it and playback starts (`preroll_late`, src/session.rs). Differs from the plan in one point: the non-pooled tracks are not fed the late chunk afterwards (that needs a second, partial render of an abandoned block while its lists are still the workers'); they miss that one chunk of read-ahead, only after an overload. Tests: `issue840_tiny_callbacks_still_preroll` (64-frame callbacks, workers held 2 ms: playing within 50 callbacks, each chunk fed once, `PREROLL_CHUNKS`) and `issue840_two_late_chunks_end_the_preroll`; #830's test now expects a late chunk fed once (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: without the chunk's own time the first test fails (every chunk late: the pre-roll ended after two); without the two-late rule the second fails (every chunk fed); with a late chunk fed again #830's test fails at "a late pre-roll chunk is fed once"; with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`Shared::render`'s pre-roll renders chunks of `n.max(256)` frames (src/engine.rs:627) under the callback's own deadline, and a late chunk is fed again (session.rs ~2490). Probe: 64-frame callbacks, workers held 2 ms per track: not primed after 3000 callbacks, the position frozen; at 256 frames primed in 4. A pre-roll callback costs 1.6 of a normal block, so on a slow machine Play with a latent chain never starts. Re-feeding also feeds the pooled chains that chunk twice and skips the non-pooled tracks.

**Fix:** In `preroll_step` set `block_time = max(block_time, chunk/rate)` (pre-roll output is silent anyway). Count a late chunk as fed once its workers finish, feeding the non-pooled tracks in the same step, so no chain is fed twice; after 2 late chunks in a row, stop pre-rolling and start playback (counted late). **Test:** 64-frame callbacks with workers held 2 ms per track: primed and playing within 50 callbacks; each chain fed each chunk once (a test counter).

### - [x] 841. A stale `held_mix` can leave a newer mix unheld, so #830's use-after-free can still happen after two stalls (Low)

- **Status:** Fixed
- **Fixed:** 0.38.5: `ChainCache::hold_mix` holds the mix the late workers read, replacing a different one held before (an earlier late block's, whose workers had finished), which goes to the dropper (`dsp::drop_mix_later`, a new `Dropped::Mix`); `free` lets the held mix go (to the dropper) as soon as the workers are found finished, on the audio thread or the interface; `set_source` holds the old mix while they are busy (src/session.rs, src/engine.rs, src/dsp.rs). Test: `issue841_the_held_mix_is_the_one_the_late_workers_read` (A held; replaced by B; B's late block holds B; A is let go; the hold ends with the block after the workers finish) (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the old code (the hold set only when none, and only `settle` clearing it) the test fails; with only the release in `free` taken out it fails at "the hold ends"; with the fix it passes.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

The callback clears `pending` itself, but only `settle` clears `held_mix` (src/engine.rs:632, 681 check `held_mix.is_none()`; `set_source` at 366). Probe: mix A held; `set_source(B)` gives up its settle; A's workers finish; B's next block goes late: `held_mix` is still A, B is held only by `source` (strong count 2: test and source). A later `set_source(C)` that also gives up would free B under its workers. Needs back-to-back stalls over 1 s.

**Fix:** Where the callback holds a mix, if the held one is not `Arc::ptr_eq` to the playing one, replace it and send the old one to `drop_later` (never freed on the audio thread). Also clear `held_mix` (through `drop_later`) when the callback finds the workers finished. **Test:** the probe above: after B's late block `held_mix` is B; after the workers finish it is cleared.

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

### - [x] 836. #828's edge cases: a click in the field, a Tab with a key in the same frame, or a drag right after typing split or merge Undo steps (Low)

- **Status:** Fixed
- **Fixed:** 0.38.5: the rest is #842 (fixed in the same version).
- **Note:** 2026-12-23: the fixer's own check, not a validation: see #842.
- **Fixed:** 0.38.4: the plan's fix: the field keeps waiting whatever the pointer does (a click inside it no longer ends the wait), a field the focus moved to with a key takes over, and the number typed into the field just left gets its own step on that frame even with the pointer down (src/layout.rs). Case (2), Tab with a key in the same frame, did not go wrong in a real window: the number field writes the rack a frame after its key, so the move is seen first; a test keeps it so. (A same-frame detection of Tab and presses outside the field was tried and dropped: no test could fail without it.) Tests: `issue836_a_click_in_the_typed_field_keeps_one_step`, `issue836_tab_and_a_key_in_one_frame_make_one_step_a_field` and `issue836_a_drag_right_after_typing_is_its_own_step` (each with what Undo brings back; a real Amplify Rack Effect window, src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the wait ended while the pointer is down the first test fails (two steps); with the step for the field just left taken out the third fails (Undo took back the typed gain with the drag); the second passes before and after the fix (see above); with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: cases 1 (a click in the field) and 3 (a drag after typing) each fail their test when undone. Case 2's `|| typed` is untested: removing it passes all three tests (the test goes field → slider → field); field → field (Parametric EQ band table) needs it. The fix also makes graph drags after typing in a field wait for the field to lose focus: one Undo takes back the typing and every drag (#842)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #842
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/layout.rs:481-495: (1) `next = focused` is set only when `by_keys && !pointer`, so a click inside the field being typed in ends the wait: "1", click, "2" make two steps. (2) If one frame carries both the focus move from field A to B (Tab) and B's first key, `next` stays `None`; the next frame without a key makes a step for that one digit, and the rest of B's number a second. (3) Typing then dragging a slider: the press frame holds the step (pointer down), so one step covers the typed value and the drag.

**Fix:** Set `next = focused` whenever `by_keys || (typing && keys)`, regardless of the pointer (`rack_catch_up` is already held while the pointer is down). Before the existing call add `if left_field { f.rack_catch_up(false) }`, so a value typed in a field that loses focus gets its own step on that frame, even with the pointer down. **Tests** (a real Rack Effect window, as in #828's test): "1", a click in the same field, "2", Enter: one step; Tab then `Text("3")` in the same frame, "4", Enter: two steps in all (A's and B's); type "5" then drag a slider: two steps.

### - [x] 842. #836: after a key goes into a Rack Effect field, graph drags make no Undo step until the field loses focus (Medium)

- **Status:** Fixed
- **Fixed:** 0.38.5: the plan's rule: a press outside the waiting field (`press_origin` outside its rect, or the field gone) ends the wait, so the typed number is its step and a graph drag (which takes no focus) its own (src/layout.rs). Tests: `issue842_graph_drags_after_typing_are_steps_of_their_own` (Parametric Equalizer: Mix "0", two drags of band 4's handle: three steps, Undo takes the drags back one at a time) and `issue842_tab_with_a_key_in_the_band_table_makes_a_step_a_field` (#836's case 2: "100" in band 1's frequency, Tab and "2" in one frame, "00", Enter: two steps, Undo brings band 2 back, then band 1) (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the press rule taken out the first test fails (the drags made no step); with `|| typed` taken out the second fails; with the fix both pass.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/layout.rs:480-501: the Rack Effect window keeps keyboard focus in a field (Mix has it when the window opens); egui drops focus on clicks, not presses, and a drag on the EQ graph doesn't take focus. Since 0.38.4, once one key has gone into the field, every later graph drag waits with it: type Mix "0", drag a graph handle twice: 0 steps, and one Undo takes back the Mix and both drags (before: 2 steps, one drag at a time). Escape doesn't end it. Also #836's case 2 (Tab with a key in the same frame, field → field) has no test.

**Fix:** End the wait when a press lands outside the waiting field (tested in a validator's copy): `let press = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.press_origin() } else { None }); let pressed_elsewhere = press.is_some_and(|p| waiting.and_then(|w| ctx.read_response(w)).is_none_or(|r| !r.rect.contains(p))); let left_field = waiting.is_some_and(|f| Some(f) != focused || !typing || pressed_elsewhere);`. **Tests:** Parametric EQ: type Mix "0", drag the band-4 handle twice: 3 steps, Undo takes back the drags one at a time; Parametric EQ band table: type "100" in Band 1 frequency, send [Tab, "2"] in one frame, then "00" and Enter: 2 steps, Undo brings band 2 back, then band 1 (must fail without `|| typed`).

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

- **Status:** Fixed
- **Fixed:** 0.38.5: (1) `note_touch` counts on a worker rendering a track this moment (a test-only count around each render), whatever `pending` says; (2) the cycle-4 and cycle-5 pool tests check times as shares of the time workers are held (`HOLD_MS`, `hold_share`), never fixed milliseconds; (3) tests for the holes: a panic on another thread reaches the hook before (`PASSED_ON`), `set_source` keeps the old mix for late workers, a late pre-roll chunk is counted (in #830's test), and the output callback starts its clock before the lock (#839's callback test); (4) Apply Effects Rack refused by `push` for any reason says so ("nothing was applied"); (5) at exit `release_plugins` waits for late workers without a limit and says so in the console past a second (`settle_at_exit`), so plug-in chains end before their modules' exits (src/session.rs, src/engine.rs, src/rack.rs, src/app.rs). Tests: `issue843_other_threads_panics_reach_the_hook_before`, `issue843_a_refused_apply_says_why` (a test switch makes `push` refuse), `issue843_the_exit_waits_for_late_workers`, and the rewritten `issue830_replacing_the_source_keeps_the_old_mix_for_late_workers` (src/tests_review.rs).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `free` clearing `pending` without checking the workers, `issue831_a_block_under_late_workers…` fails on the touch count (1); with the hook passing nothing on, with the status line taken out, with `settle_at_exit` not waiting, and with `set_source` holding nothing, each test fails; without the pre-roll's count #830's test fails at "the late pre-roll block is counted"; with the callback's clock started after the lock #839's callback test fails; with the fix all pass.
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) `note_touch` (src/session.rs:2309) counts only when `pending && busy`, so a guard that clears `pending` without waiting is missed (the busy-only variant of the `render_mix` guard was caught only by a 2 ms timing check). (2) New tests assert wall-clock times under 2 ms (`issue831_a_block_under_late_workers…`) and 10 ms (`issue831_every_interface_path…`, `issue832_the_frames_top_up…`): one pre-emption on a shared CI runner fails them. (3) No test: non-worker panics reach the previous hook; `set_source`'s hold when `settle` gives up; the pre-roll branch's late and failed counts; #834's closure call site (the test calls `render_from` directly). (4) `apply_rack` returns false without a status if `push` refuses for another reason (rack.rs:907), so `rack.apply` reports a stale "Ready". (5) A cache forgotten at shutdown during a stall also forgets plug-in chains, so those instances are not terminated before `ExitDll` (AGENTS.md).

**Fix:** (1) Count on `pool.busy()` alone. (2) Compare against a share of the time the workers are held (e.g. under 25% of `hold_ms`), as d0637bef did. (3) A test per hole: a non-worker thread's panic calls a counting previous hook; `set_source` with a held worker past the limit keeps the old mix alive (`Weak`); a late pre-roll chunk raises `late_blocks`; the output closure passes its own start instant (a `cfg(test)` hook records it). (4) Set a status before that `return false`. (5) Before forgetting, move plug-in chains out and terminate them on the main thread once the workers finish, or wait for the workers without a limit at shutdown only (the pool is quitting; say so in the console after 1 s).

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
