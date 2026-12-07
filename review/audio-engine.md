# Code review findings: Audio engine

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 2. The audio callbacks wait on the interface's lock (Medium)

- **Status:** Fixed in part, see #303
- **Fixed:** 2026-12-05, commit `8617e7b0`: the output callback waits for the engine's lock a quarter of its buffer at most, then fades out from the last frame instead of leaving the sound card without samples; the input callbacks still wait, and the slow work under the lock is not moved out yet. Test: none (needs a sound card)
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1002` (`build_out`), `:967` (`build_extra_out`) and the input callbacks take
`shared.lock()`, the same `Mutex<Shared>` the interface locks in about 135 places. While the UI
thread holds it (the comment at `:1006` names one case: flushing effect tails after Stop), the
audio thread waits, and the sound card gets nothing. `stop_recording` (`:1401`) runs `even_out`
(padding every channel) under the lock too.

**Fix:** in the output callback use `try_lock()` and, when it fails, play the previous block's
tail faded to silence (and count an under-run for the status bar). Move slow work out of the lock:
build new state on the UI thread and swap it in with a short lock or a message (`rtrb` /
`crossbeam` channel the callback drains). For `stop_recording`, `mem::take` the take under the
lock and run `even_out` after dropping it.

### - [x] 24. The multitrack render allocates on every block (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): `render_mix` keeps its per-block lists (read-ahead, path delays, order, slots, signals) in the cache and refills them; live playback renders the tracks one after another with the cache's own chains and clip effects (no lists of references, no per-track map of clip chains); a bus's input is lent instead of copied; `max_lead` (asked every pre-roll block) works in kept lists; offline renders keep the parallel path. Test: `tests_review::item24_the_multitrack_render_allocates_nothing` (three tracks with clips, fades, volume automation, track racks, a clip effect, a bus and a send: 1 s warm-up, then 2 s under a counting allocator, 0 allocations, and the mix sounds)
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/session.rs:1980-2035` and `:2082`: each `render_mix` call (every output callback in
Multitrack) builds `leads()` and `path_offsets()` vectors, `order`, `plain`, `slot_of`, `sigs`,
`chains`, `slots` and `work`, a `HashMap` of clip chains per track (removing them from
`cache.clips` and inserting them back), and clones each bus's input. Small, but allocator calls
in the callback can wait on a lock under memory pressure.

**Fix:** compute leads, offsets and the render order in `ChainCache::sync` (UI thread) and keep
them in the cache; keep the per-block vectors in the cache and `clear()` them; keep clip chains
per track (a `Vec` indexed like the tracks) instead of moving them through a `HashMap`; read the
bus input by reference. Same family as items 1, 5 and 19.

### - [x] 49. The audio callbacks wait on egui's lock (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the audio callbacks only set a flag; a small thread (`Engine::start_waker`) asks egui to redraw. Test: none (timing)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1058` (output, every buffer while playing) and `:1378-1380` (input, every buffer) call
`request_repaint`, which takes the context's write lock (`vendor/crates/egui/src/context.rs:2247`);
`Context::tessellate` holds it for the whole frame's tessellation (`:3510`). A busy Multitrack view
(several ms of tessellation) while recording or monitoring: the input callback waits each frame,
input overruns. Adds to item 2.

**Fix:** set an `AtomicBool` in the callback and wake the UI from a small helper thread or the UI's own
`request_repaint_after` while playing. **Test:** hold egui's write lock on one thread and time the
callback path on another: it does not wait.

### - [x] 53. F64 inputs are chosen but cannot be opened (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, commit `8617e7b0`: `open_input` and `open_extra_inputs` open F64 inputs (`build_in::<f64>`, `build_extra_in::<f64>`), as `widest` and `at_rate` allow. Test: none (needs an F64 input device)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1222`: `widest` and `at_rate` accept `SampleFormat::F64` (`:760`, `:778`) but
`open_input` (`:1217-1223`) and `open_extra_inputs` (`:1252-1258`) have no F64 arm: "unsupported input
format f64", although the default format would have worked.

**Fix:** add `build_in::<f64>` / `build_extra_in::<f64>`, or leave F64 out of `ours` for inputs.
**Test:** `widest` with an F64-only wider range, then the input format match handles it.

### - [x] 183. Stop copies the whole take under the engine lock (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `ff4c6c64`: the take is joined after the engine lock is let go. Test: none (timing)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/engine.rs:1557` (item 1's fix): `stop_recording` calls `buf.take()`, which joins every 256 KB
chunk into new channel `Vec`s and frees the chunks, all inside `self.lock()`, which the output and
input callbacks wait on. Before the fix this was a constant-time `mem::take`. A 1-hour stereo take at
48 kHz (about 1.4 GB in some 5,000 chunks) blocks both callbacks for hundreds of milliseconds or more:
an audible glitch in monitoring, extra outputs or the next playback.

**Fix:** `mem::take` the `RecBuf` under the lock, release it, then `take()` and `even_out` outside.
**Test:** a test hook that counts the lock's hold time around `stop_recording` with a large take: the
lock is held for a constant time, not proportional to the take.

### - [x] 186. A rate change makes automation rebuild plug-in chains on the audio thread (Medium)

- **Status:** Fixed in part, see #310
- **Fixed:** 2026-12-05, commit `8617e7b0`: automation never updates a chain built for another rate on the audio thread. Test: none (audio thread)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/dsp.rs:4233`: `Chain::update` replaces the whole chain (`*self = Chain::new(slots, rate)`) when
the rate differs from the chain's, and `track_signal` calls it from the output callback for automated
tracks (`src/session.rs:2554`) with the engine's new `out_rate`. `start_output` changes `out_rate`
without rebuilding the chains (item 43), so until the UI's next `sync` each automated track's chain is
rebuilt in the callback: `PluginProc::new` loads, instantiates and prepares the plug-in, and the old
instances are terminated, on the real-time thread. Switching to a 44.1 kHz device during playback with
an automated VST3 reverb gives a long dropout, and a hang or crash with plug-ins that need the main
thread.

**Fix:** never take the rate-change branch on the audio thread (skip `update` in `track_signal` when the
cached chain's rate differs), and rebuild chains in `start_output` (item 43). **Test:** with a stand-in
plug-in counting instantiations per thread, a rate change during a render makes none on the render
thread.

### - [x] 187. Unlimited plug-in latency sizes buffers on the audio thread (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a plug-in latency past 2 s at 192 kHz (`MAX_PLUGIN_LATENCY`) is taken as none. Test: none (needs a plug-in)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/plugins.rs:428`: `PluginProc::latency` returns whatever the plug-in reports (the VST3 host
refreshes it inside `process`). It feeds `Chain::latency` and `ChainCache::max_lead`; `preroll` then
renders `lead` frames in one output callback (`out.resize(n)`, `src/session.rs:1909`, `:1997-2000`),
`Chain::process_inner` builds a `lat`-long dry queue (`src/dsp.rs:4388`), and `sync` reserves `Delay`
rings of that size (`src/session.rs:1979`). A plug-in reporting 0xFFFFFFFF (some do before activation,
or when buggy) on a part-wet track or in Multitrack makes Play ask for about 32 GB in the callback, and
the program aborts.

**Fix:** cap the accepted latency (e.g. rate × 2 s) in `PluginProc::latency`; treat anything larger as
0 with a note. **Test:** a stand-in plug-in reporting `u32::MAX` gives a chain latency within the cap,
and a render of one block allocates at most a few MB.

### - [x] 189. Recording chunks page-fault inside the input callback (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `ff4c6c64`: new chunks have every page written once before they are handed in (`RecBuf::chunk`). Test: none (page faults)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/engine.rs:1337` (item 1's fix): `top_up_recording` makes chunks with `vec![0.0; REC_CHUNK]`, which
for this size is backed by pages the system has not handed over yet. The first write to each 4 KB page
happens in the input callback, with the engine lock held: 64 page faults per chunk. Recording 16
channels at 96 kHz crosses a chunk boundary on each channel about every 0.7 s: DSP-load spikes and
possible input overruns on a busy system.

**Fix:** touch every page of a chunk on the UI thread before handing it in (or reuse chunks from earlier
takes). **Test:** hard to test directly; a test that `top_up_recording`'s chunks have been written to
(e.g. filled through a helper that writes every page) documents it.

### - [x] 270. The recording helper thread: unchecked spawn, old helpers live on (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the helper is started with `thread::Builder` (no thread: the interface's top-up still fills the pool) and ends when its take number (`Shared::rec_take`) changes. Test: none (needs a real device)
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/engine.rs:1359`: `start_recording` starts its pool helper with `std::thread::spawn`, which
panics if the system refuses a thread (AGENTS.md: never crash), and starts a new helper on every
start. Stop and Record within the helper's 100 ms sleep leave the old helper running (it sees
`recording == true` again), so several helpers fill one pool past `ahead` (item 269).

**Fix:** `thread::Builder::spawn` with an error (or the UI top-up as fallback); give each take a
number the helper checks, so an old helper exits. **Test:** start/stop/start within 100 ms leaves one
live helper; a failing spawner gives an error, not a panic.

### - [x] 315. A stale comment on the output callback's lock wait (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): the output callback's comment says three quarters of the buffer (`block_wait`), one note for items 2, 303 and 315. Test: none (comment only; read)
- **Found:** 2026-12-07, branch `fix/review-items-5` (verifying item 303)

`src/engine.rs:1566`: the comment opening the output callback says the engine's lock is "waited for a
quarter of this buffer at most"; two lines below, the note for item 303 says it now waits for most of
the buffer (`block_wait`, 3/4). The first sentence describes the code before item 303's fix.

**Fix:** reword the first comment to match `block_wait`, and drop the second note. **Test:** none
(comment only; read).
