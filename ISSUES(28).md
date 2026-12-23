# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-23: 28 open issues** (3 High, 4 Medium, 21 Low; 16 open, 7 fixed in part, 5 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 799 | Audio engine | Medium | Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time | Fixed in part | 2026-12-21 | 2026-12-23 |
| 807 | Audio engine | Medium | The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback | Fixed in part | 2026-12-22 | 2026-12-23 |
| 831 | Audio engine | Medium | #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test | Fixed in part | 2026-12-23 | 2026-12-23 |
| 837 | Audio engine | High | Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency | Fixed in part | 2026-12-23 | 2026-12-23 |
| 844 | Audio engine | High | Linux: after one SIGXCPU the real-time time limit is gone, so the next overrun gets the app killed again (#837's rest) | Fixed in part | 2026-12-23 | 2026-12-23 |
| 850 | Audio engine | High | Linux: #844's SIGXCPU demotion is always refused (EPERM) and its 30 s pause never ends, so an overrun still gets the app killed | Fixed | 2026-12-23 | 2026-12-23 |
| 851 | Audio engine | Low | After playback ends during a stall and the session is closed, the held mix is never freed until the next Play or edit | Fixed | 2026-12-23 | 2026-12-23 |
| 852 | Audio engine | Low | A seek during a stall stays silent until the window draws again (minimized window, MCP seek) | Fixed | 2026-12-23 | 2026-12-23 |
| 853 | Audio engine | Low | `retired` can still grow (allocate) on the audio thread while the drop queue stays full | Fixed | 2026-12-23 | 2026-12-23 |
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
| 854 | Tests and startup | Low | Test holes from 0.38.6: #847's window, #840 on many cores, #848's exit test, item168 | Fixed | 2026-12-23 | 2026-12-23 |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (10: 3 High, 3 Medium, 4 Low)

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
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `98fc8ba1`: its rest #807 is fixed in part (#831, #837, #850)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #807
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
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `98fc8ba1`: its rest is the Linux priority (#831, #837, #850)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #831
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
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `98fc8ba1`: its rest is #837 (fixed in part, #850)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #837
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: its rest is #837 (fixed in part, #844)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #837
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `d0637bef`: part 2 (the tests) proven: each guard removed fails its test (8 mutations). Part 1 builds Linux-only and is wired right (by read: `cfg(not(test))`), but the crate makes libdbus-1.so.3 a hard start-up dependency and sets a process-wide RLIMIT_RTTIME of 100 ms with no SIGXCPU handling, while a worker rests only between blocks: the app can be killed (#837)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #837
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

0.38.3 bounds the pool's wait (#821), but (1) on Linux, without the rights for SCHED_FIFO (the desktop default), the workers stay at normal priority, so under load they are pre-empted and blocks go silent; the `audio_thread_priority` crate (rtkit over D-Bus) was not added because that run was offline. (2) No test fails when the pending guard at the top of `render_mix` (src/session.rs:2633) is removed (a probe shows it works: without it a block under late workers rewrites `ctx` and renders every track, 5.34 ms), nor when the settles in `top_up_reserves`, `flush`, the engine's `live_chain` and `flush_outside`, or `LivePool::drop`, or the `held_mix` hold, are removed.

**Fix:** (1) Add `audio_thread_priority` as a Linux-only dependency (`[target.'cfg(target_os = "linux")'.dependencies]`) and call `promote_current_thread_to_real_time(block_frames, rate)` at worker start after the `pthread_setschedparam` try, ignoring failure (keep the handle alive for the thread's life). Check `cargo check --target x86_64-unknown-linux-gnu` and CI on Linux. If the crate can't be fetched, write down why here and leave this part open. (2) Tests with `hold_workers(40)`: after a late block the next `render_mix` returns in under 2 ms, silent, and `ctx` unchanged; one test per settle path, each failing without its settle (e.g. a `cfg(test)` counter of chain or list changes made while `busy != 0`, asserted 0); `held_mix.is_some()` after a late `Shared::render`.

### - [x] 837. Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency (High)

- **Status:** Fixed in part, see #850
- **Fixed:** 0.38.5: `audio_thread_priority` is gone (with its four vendored crates, `libdbus-1-dev` in CI, `scripts/build-linux.sh`'s D-Bus package and check, and the cross build's D-Bus stand-in: those files are back as they were in 0.38.3). A small rtkit helper on zbus (already in the Linux build through accesskit; its blocking API switched on, no new crate) asks rtkit once per process for its limits, sets `RLIMIT_RTTIME` within them and calls `MakeThreadRealtime` per worker; a refusal is remembered and later workers don't ask; every error is ignored (`src/rtkit.rs`). Two choices differ from the plan: the soft limit is half the hard one, not equal to it (with both equal the kernel checks the hard limit first and sends SIGKILL, so a SIGXCPU handler never runs); and the SIGXCPU handler demotes every registered worker to the normal class (the signal goes to the process, not to the late thread), with plain system calls only. A worker under rtkit's limit rests after each track once 40 ms have passed since it last slept (`Rest`, a real 100 µs sleep, inside the claim loop) (src/session.rs). The README credits zbus instead. Test: `issue837_a_busy_worker_rests_within_a_long_block` (a fake clock: 5 ms tracks for 120 ms rest at least twice, never more than 40 ms plus a track apart).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the rest due only after four times `EVERY` the test fails (no rest in 120 ms); with the fix it passes. The Linux build checked: `cargo check` and `cargo clippy --target x86_64-unknown-linux-gnu` (no warning from the change) and `scripts/build-linux-cross.py`, whose link list is libasound, libm, libc, ld-linux, libpthread and libdl: no libdbus. rtkit itself needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `98fc8ba1`: the rest inside the claim loop now proven (removing it fails `issue844_a_worker_rests_inside_a_long_block`); its SIGXCPU demotion fails like #844's (#850)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #850
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `f8b3142e`: the rest cadence (`Rest::due`) fails its test when changed; the Linux build, the dependency removal (no libdbus-sys, dbus or audio_thread_priority in Cargo.lock, vendor/, CI, scripts; README credits zbus) and the handler's safety by read. Not proven: the rest inside the claim loop (removing session.rs:3582-3585 passes; `priority.limited` is false in tests). After a first SIGXCPU the kernel raises the soft limit by 1 s, above the hard one, and the next pool is made real-time again: its next overrun gets SIGKILL (#844; found by review and validation both)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #844
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`audio_thread_priority` (vendor/crates/audio_thread_priority/src/rt_linux.rs:194-214, 303-327) sets RLIMIT_RTTIME for the whole process: soft 100 ms (SIGXCPU, which ends the process by default), hard rtkit's RTTimeUSecMax (200 ms, SIGKILL). A pool worker rests only between blocks (`rest_if_due`, src/session.rs:3496-3510, and only after 50 ms, with a 1 µs sleep that may not block). With a large ALSA period (4096-8192 frames, up to 170 ms a block) and a heavy session one worker can run past 100 ms without sleeping: the app vanishes with unsaved work, exactly for the desktop users #831 targets. Also: libdbus-sys links libdbus-1.so.3 with no dlopen option, so the app won't start on a system without it (containers, minimal installs) for an optional boost; each of up to 15 workers per pool asks rtkit itself (rtkit allows about 25 requests per 20 s), so a second pool is refused silently; on refusal the crate leaves the limit lowered; the README credits neither audio_thread_priority (MPL-2.0) nor mach2, nor the D-Bus C sources vendored under libdbus-sys. Found by both the review and the validation.

**Fix:** Replace `audio_thread_priority` with a small rtkit helper on **zbus** (pure Rust, already in the Linux build through accesskit; enable its blocking API): on `org.freedesktop.RealtimeKit1` read `MaxRealtimePriority` and `RTTimeUSecMax`, set RLIMIT_RTTIME soft = hard = `RTTimeUSecMax` (only if it is not already lower), call `MakeThreadRealtime(gettid(), min(prio, max))`, ignore every error. Remember a refusal in a static `AtomicBool` so later workers skip the D-Bus call; ask once per pool, not per worker if rtkit allows it. Install once a SIGXCPU handler (`sigaction`) that only calls `sched_setscheduler(0, SCHED_OTHER, ..)` (async-signal-safe syscall) so an overrun demotes the thread instead of killing the app. In `LivePool::work` call the rest check after each claimed track inside the claim loop, and make the rest a real sleep (`thread::sleep(100 µs)`) when 40 ms of running time have passed. Remove the four vendored crates, libdbus-1-dev from CI and build-linux.sh, and the cross-build D-Bus stub; update the README licence section. Check `cargo check --target x86_64-unknown-linux-gnu` and Linux CI; `ldd` on the built binary must not list libdbus. **Test:** a unit test of the rest cadence (a fake clock: a worker claiming tracks for 120 ms rests at least twice); the rtkit path by read and CI build (#332 for a real desktop).

### - [x] 844. Linux: after one SIGXCPU the real-time time limit is gone, so the next overrun gets the app killed again (#837's rest) (High)

- **Status:** Fixed in part, see #850
- **Fixed:** 0.38.6: rtkit's `RTTimeUSecMax` is kept with its proxy and `RLIMIT_RTTIME` is set again before every `MakeThreadRealtime` (`session::rttime_limits`: the hard limit at most rtkit's, the soft one at half of it, so a soft limit a SIGXCPU raised past the hard one comes back). The SIGXCPU handler demotes the thread it hit and every registered worker, notes the time, and keeps `errno`; after a refusal or a demotion no worker asks rtkit for 30 s, then they ask again (the permanent `REFUSED` is gone). At most 4 workers of a pool ask rtkit (`RTKIT_PER_POOL`). The D-Bus connection gives up a call after 500 ms. A park counts as a rest only when it slept at least 50 µs (`Rest::PARK_RESTS`). The module comment says SIGXCPU goes to the thread (src/rtkit.rs, src/session.rs). Tests: `issue844_the_rttime_limit_comes_back_to_half_the_hard_one` (the pure limit function: hard + 1 s soft gives half the hard one; a lower hard one is kept) and `issue844_a_worker_rests_inside_a_long_block` (a test switch `FORCE_LIMITED` makes the workers count as limited; one worker claiming 16 tracks of 8 ms rests at least twice, counted by `RESTS` at the claim-loop sleep).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the rest in the claim loop taken out the rest test fails (0 rests); with the soft limit not halved the limit test fails; with the fix both pass. Linux: `cargo clippy --all-targets --target x86_64-unknown-linux-gnu` clean. rtkit itself still needs a Linux desktop (#332).
- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Note:** 2026-12-23, validation (the review session, not the fixer) at `98fc8ba1`: proven by mutation: the soft limit back at half the hard one, the hard limit capped at rtkit's, the rest in the claim loop; by read: the limit set before every grant, errno saved, at most 4 rtkit requests per pool, the 500 ms D-Bus timeout. Not working on Linux (two validators and the review): the SIGXCPU demotion always gets EPERM (rtkit grants SCHED_RR|SCHED_RESET_ON_FORK, and an unprivileged thread may not clear that flag), so the overrunning worker stays real-time and gets SIGKILL at the hard limit; and `clock()` never starts (`START` is only read with `.get()`), so the 30 s pause never ends and rtkit stays off for the session (#850)
- **Note:** 2026-12-23: came back after a fix: in the next fix run with the plan in #850
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/rtkit.rs:41-87: when SIGXCPU fires the kernel (`check_thread_timers`) raises the soft RLIMIT_RTTIME by 1 s for the process: 100 ms becomes 1.1 s, above rtkit's 200 ms hard limit. `limit_rttime` runs once (`get_or_init`) and `REFUSED` stays false, so the next pool (a new playback, device change, cache rebuild) asks rtkit again; its workers run real-time with no warning signal left, and a 200 ms render without blocking gets SIGKILL, the crash #837 was about. Also: the rest inside the claim loop (session.rs:3582-3585) is untested (`priority.limited` is false in tests); real-time threads that aren't workers are not demoted; one refusal is permanent for the session (rtkit allows about 25 requests per 20 s, a pool has up to 15 workers); the D-Bus calls have no timeout (a hung bus stalls workers ~25 s); `park_timeout` returning at once still resets the rest clock; the handler can change errno; the comment at rtkit.rs:87 says the signal goes to the process (the kernel sends it to the thread). Found by both the review and the validation.

**Fix:** Store rtkit's `RTTimeUSecMax` in `RtKit` and call `limit_rttime(max)` before every `MakeThreadRealtime` (it takes min(cur, hard/2), so it restores the soft limit). In the handler set a `DEMOTED` flag; while it is set `make_realtime` returns None for 30 s, then retries. Also demote the current thread in the handler (`sched_setscheduler(0, SCHED_OTHER)`) besides the registered workers; save and restore errno around the handler's body. Replace the permanent `REFUSED` with a refusal time: retry after 30 s; ask rtkit for at most 4 workers per pool (the rest stay normal). Build the connection with a 500 ms method timeout. Count a park as a rest only if it lasted at least 50 µs. Fix the comment. **Tests:** a pure function for the limit (cur = hard + 1 s gives hard/2); a test-only `FORCE_LIMITED` switch read by `raise_priority` and a `RESTS` counter at the sleep in the claim loop: a pooled session with one worker claiming tracks for 120 ms rests at least twice (must fail with the claim-loop rest removed).

### - [x] 850. Linux: #844's SIGXCPU demotion is always refused (EPERM) and its 30 s pause never ends, so an overrun still gets the app killed (High)

- **Status:** Fixed
- **Fixed:** 0.38.7: (1) a demotion asks for `SCHED_OTHER | SCHED_RESET_ON_FORK` (`DEMOTED_POLICY`, checked against libc's values at compile time on Linux), in the SIGXCPU handler and after a grant that doesn't stand (`demote`); its return value is checked, and a refused demotion (not a thread that had ended) stops rtkit requests for the session, since real-time without a working demotion ends in SIGKILL. (2) `START` is at module scope and started by `may_ask` with `get_or_init`, the first step of `make_realtime`, before rtkit is reached and the handler installed; the handler only reads it. Where the plan said `connect()`: `may_ask` runs before `connect` on every path and is what the tests can call, so the start is proven by a test. (3) `make_realtime` reads `DEMOTED_AT` before asking and, after the grant, demotes this thread and returns None when a SIGXCPU came meanwhile or the soft limit is above half the hard one (`grant_stands`). (4) the rest test also counts the time slept (`RESTED_US`, at least 100 µs a rest). (5) the 50 µs park rule is `Rest::parked`, with a test. The rules (`clock`, `recent`, `may_ask_at`, `grant_stands`, `DEMOTED_POLICY`, `rttime_limits`, moved from session.rs) are built in the tests on every system; the D-Bus and signal code stays Linux only (src/rtkit.rs, src/main.rs, src/session.rs). Tests: `issue850_the_clock_runs_once_asked`, `issue850_the_pause_after_a_refusal_ends`, `issue850_the_demotion_keeps_reset_on_fork`, `issue850_a_grant_during_a_sigxcpu_does_not_stand`, `issue850_only_a_park_that_slept_counts_as_a_rest`, the stronger `issue844_a_worker_rests_inside_a_long_block`, and #844's limit test moved to rtkit.rs.
- **Note:** 2026-12-23: the fixer's own check, not a validation: each test fails with its part undone (six mutations, one at a time per test: the clock never started, plain SCHED_OTHER, the demotion ignored in `grant_stands`, a pause that never ends, the rest without its sleep, every park counted as a rest); with the fix all pass. Linux: `cargo clippy --all-targets --target x86_64-unknown-linux-gnu` clean, which builds rtkit.rs's D-Bus and signal code. rtkit on a real desktop still needs #332.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) src/rtkit.rs:125 and :132: the handler demotes with plain `SCHED_OTHER`. rtkit grants `SCHED_RR|SCHED_RESET_ON_FORK`; the kernel's sched_setscheduler refuses an unprivileged caller that clears `sched_reset_on_fork` ("Normal users shall not reset the sched_reset_on_fork flag", -EPERM without CAP_SYS_NICE). Scenario: one track renders 150 ms; SIGXCPU at 100 ms raises the soft limit to 1.1 s, the demotion fails, the worker stays real-time and at rtkit's 200 ms hard limit the kernel sends SIGKILL. (2) rtkit.rs:41-49 and :88: `clock()` reads `START.get()` and nothing ever initialises it (`let _ = clock();` in `connect` only reads), so `clock()` is always 1 and `recent(1)` always true: after one refusal or SIGXCPU no pool asks rtkit again and the limit is never set again (a verbatim copy printed `at=1 now=1 recent=true` after 1.5 s). (3) rtkit.rs:64-77: a worker granted just after another thread's SIGXCPU runs real-time under soft 1.1 s / hard 200 ms with no warning left. (4) session.rs:3619: the rest test passes with the `thread::sleep(Rest::FOR)` removed (it counts the decision, not the sleep). (5) the 50 µs park rule has no test. Found by the review, validator B and the duplicate scan.

**Fix:** (1) Demote with `libc::SCHED_OTHER | libc::SCHED_RESET_ON_FORK` in both calls (the handler and `demote`), and check the return value. (2) Move `START` to module scope; call `START.get_or_init(Instant::now)` at the top of `connect()` (it runs before `install_demotion`); keep `.get()` in the signal handler (never `get_or_init` there). Move `clock`/`recent`/the policy constant into code built under `cfg(test)` too, and add tests: the clock advances; `recent` ends after `PAUSE`; the demotion policy keeps the reset-on-fork bit (a pure function returning the policy). (3) In `make_realtime` read `DEMOTED_AT` before asking; after the grant, if it changed or the soft limit is above half the hard one, demote this thread and return None. (4) Make the rest test count the measured sleep time (at least 100 µs per rest). (5) Test the 50 µs rule through the RESTS counter with a short and a long park. **Check:** each test fails with its part undone; the Linux CI build compiles rtkit.rs.

### - [x] 851. After playback ends during a stall and the session is closed, the held mix is never freed until the next Play or edit (Low)

- **Status:** Fixed
- **Fixed:** 0.38.7: `Shared::catch_up_owed` starts with `if !self.cache.free() { return; }` (validator A's fix), so once the workers finish the held mix is let go on the interface's next look, also after playback ended and the session closed (src/engine.rs). Test: `issue851_a_mix_held_after_playback_ends_goes_once_the_workers_finish` (a late block, playback ended, the source gone, the workers finish, one `catch_up_owed`: the mix goes).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with the old `workers_busy` line the test fails (the mix stays); with the fix it and the other pool tests pass.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/engine.rs:338-341: `Shared::catch_up_owed` returns early on `workers_busy()` and, once the workers finish, never calls `free()`. In 0.38.5 `set_source` called `free()`; that was removed in 0.38.6 (cleanup). Scenario: playback ends in the callback while workers are late (stopped, no flush owed), then the session is closed (source None): the held mix A, possibly the whole session's audio, stays in the cache. Validator A's probe: A still alive after 20 rounds of `catch_up_owed` + `render`.

**Fix:** Replace `if self.cache.workers_busy() { return; }` in `catch_up_owed` with `if !self.cache.free() { return; }` (validator A tested it: the probe and all 16 `issue84*` tests pass). Add the probe as a regression test (a Weak to A is gone after the workers finish and one `catch_up_owed`); it must fail with the old line.

### - [x] 852. A seek during a stall stays silent until the window draws again (minimized window, MCP seek) (Low)

- **Status:** Fixed
- **Fixed:** 0.38.7: the 15 ms waker thread does `waker_step`: with a weak link to the engine's shared state and `try_lock` (it never waits), it makes the owed flush once the workers finish (`Shared::catch_up_flush`, the same flush the interface's catch-up makes, under the lock as that one is), then asks for a redraw as before. The chain sync stays on the interface (it builds chains). Not taken from the plan's alternatives: playing on after 250 ms would bring back #847's old tails; taking the chains out of the lock on the waker could put plug-in instances back after the exit released them (src/engine.rs). Test: `issue852_the_waker_makes_the_owed_flush_without_a_frame` (a seek during a stall, the workers finish, only `waker_step` runs: the flush is made and playback goes on from the new place).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `waker_step` only passing the redraw flag on, the test fails (still owed, silent, at 1.0); with the fix it passes.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/engine.rs:505-514 (`render_from`'s `flush_owed` gate) and src/app.rs:4867-4878: every block stays silent and `pos` frozen until `catch_up_owed` runs, and only the interface frame calls it. With the window minimized and a seek or Play-from through MCP while a worker is late, playback stays silent and stuck until the window is restored; a running take keeps adding to `rec_wait`.

**Fix:** Have the 15 ms waker thread call `catch_up_owed` when a flush is owed (it already wakes the interface; give it the shared handle), or cap the gate at 250 ms and then play on with the flush still owed. Test: owe a flush with the workers held, release them, and without any interface frame call only the waker's step: playback resumes. It must fail without the change.

### - [x] 853. `retired` can still grow (allocate) on the audio thread while the drop queue stays full (Low)

- **Status:** Fixed
- **Fixed:** 0.38.7: `free` never grows `retired`: a mix the dropper's queue can't take goes to `retired` only while it has room, else it stays in `held_mix`, marked spent (`held_spent`), until a later `free`; the interface keeps room for 8 more in `retired` each playing frame (`top_up_reserves`). Different from the plan: a spent mix left in `held_mix` would have stopped the next late block's mix from being held (`hold_mix` adds only when none is held), bringing back #845's use-after-free if the source changed during that stall; so `hold_mix` lets a spent hold give way (into `retired`, the one place left that can grow, only when the queue stayed full and the interface made no room over many late blocks) (src/session.rs). Test: `issue853_a_full_drop_queue_grows_nothing_on_the_audio_thread` (a full queue, 12 late blocks one after another: no allocation on the audio thread; then a new mix's late block is held while its workers are busy; both mixes go once there is room).
- **Note:** 2026-12-23: the fixer's own check, not a validation: with `free` pushing into `retired` whatever its room the test fails on the allocation count; with the spent hold not giving way the test process crashes (the workers read a freed mix); with the fix it passes.
- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

src/session.rs:2388 and :2594: only `live()` reserves room (8) in `retired`; `free()` extends it inside the callback. While the dropper's queue stays full over more than 8 late-block cycles, the Vec reallocates on the audio thread. Found by the review and validator C.

**Fix:** In `free()`, when `retired.len() == retired.capacity()`, leave the mix in `held_mix` (it is released at the next `free`) instead of pushing. Test with the allocation counter: a full drop queue and 12 late-block cycles allocate nothing on the audio thread; it must fail without the check.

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

### - [x] 854. Test holes from 0.38.6: #847's window, #840 on many cores, #848's exit test, item168 (Low)

- **Status:** Fixed
- **Fixed:** 0.38.7: (1) #847's test renders a block after the workers finish and before `catch_up_owed`: silent, at the new place. (2) #840's tiny-callback test runs eight workers that render every track (`audio_claims(false)`), held 1 ms each: about 2 ms a chunk on any machine, past a 64-frame callback's 1.3 ms and within a chunk's own 5.3 ms; its doc says so. (3) #848's exit test checks the held time passed (90% of it) and that the mix the workers read is let go after `shutdown`. (4) the licence generator has a `--check-only LOCKFILE LICENCES` mode (the same check its full run makes after writing); item168 runs it on a small lock file with an unlisted crate and expects a failure naming it, after a list naming every crate passes (src/tests_review.rs, scripts/third-party-licenses.py).
- **Note:** 2026-12-23: the fixer's own check, not a validation: each fails on its mutation: the gate narrowed to busy workers, the pre-roll chunk on the callback's time, an exit that gives up at the limit, the generator printing instead of exiting; with the fixes all pass. The full generator still runs (707 crates).
- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Note:** 2026-12-23: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) tests_review.rs ~12127: `issue847` never renders a block after the workers finish and before `catch_up_owed`; narrowing the gate to `flush_owed && workers_busy()` brings the issue back and the test still passes (validator A's probe fails there, peak 1.73). (2) `issue840_tiny_callbacks_still_preroll`: with a 1 ms hold and about 16 threads a chunk of 16 tracks takes about 1 ms, under a 64-frame callback's 1.33 ms budget, so the #840 bug would pass; its doc still says 2 ms. (3) `issue848_the_engines_exit_waits_for_late_workers` checks only `took >= SETTLE_LIMIT` (150 ms) while workers are held 450 ms: an exit that gives up at the limit and leaks passes. (4) item168 (tests_review.rs:1204-1206) only greps the generator's source; commenting out its `sys.exit` (scripts/third-party-licenses.py:121-124) keeps `cargo test` green.

**Fix:** (1) After `workers_finish`, render one block before `e.catch_up_owed()` and assert it is silent with pos == 1.0. (2) Put the hold back at 2 ms, or use `audio_claims(false)` with a 1-2 worker pool, and fix the doc. (3) Assert the workers are not busy (or a Weak to the mix is gone) after `shutdown`, and that about 450 ms passed since the hold started. (4) Give the generator a `--check-only LOCKFILE` mode and test it on a temporary Cargo.lock with an extra unlisted crate, expecting a non-zero exit. **Check:** each test fails on its mutation.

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
