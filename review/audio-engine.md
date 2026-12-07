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

### - [x] 18. Monitored input piles up with no output stream (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, commit `8617e7b0`: the input callback puts frames on the monitor ring through `Shared::push_monitor`, which drops the oldest past `MON_FRAMES` frames, so the ring stays bounded with no output taking from it. Test: `tests_review::item18_monitor_ring_stays_bounded_without_output`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1364`: the input callback pushes every monitored frame onto `mon_ring`; only the
output callback trims it (`mix_monitors`, `:632`). With the output device failed or closed while
a track's input is monitored, the ring grows for as long as the input runs.

**Fix:** trim in the input callback too (drop the oldest frames past the same cap). Test: push
frames through the input path with no `render` call; the ring stays under its cap.

### - [x] 19. The input callback allocates on every buffer (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, commit `8617e7b0`: the input callback's per-channel peaks are a `[f32; MAX_CHANNELS]` on the stack, as `build_extra_in` does. Test: none (no allocation; covered by the build and item 188's test)
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1346`: `let mut per = vec![0.0f32; chans];` on each input callback. Same kind as
item 1 (smaller): use a fixed `[f32; MAX_CHANNELS]` as `build_extra_in` does (`:1298`). Fix it with
item 1.

### - [x] 20. A loop shorter than one sample would hang the audio thread (Low, hardening)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a loop shorter than one sample (or the wrong way round) plays silence for the rest of the block instead of spinning the audio thread. Test: `tests_review::item20_a_loop_shorter_than_a_sample_does_not_hang`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:476-485`: when looping, `to_end == 0` sets `pos = loop_start` and `continue`s. If
`end - loop_start` were under one sample (or `loop_start >= end`), the `while` would never end, in
the output callback. Today every caller keeps the range at least about 24 samples long
(`app.rs:3265`, `:3316`, `commands.rs:1698`), so it cannot happen yet.

**Fix:** after the reset, if `(end - loop_start) / dt < 1`, stop looping (or play silence) instead
of `continue`. Test: `render` with `looping`, `loop_start == end` returns.

### - [ ] 24. The multitrack render allocates on every block (Low)

- **Status:** Open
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

### - [x] 25. The delay-compensation read-ahead renders in one callback (Low)

- **Status:** Fixed in part, see #296
- **Fixed:** 2026-12-06, commit `8617e7b0`: live playback feeds the read-ahead one block's worth per callback (`ChainCache::preroll_step`); the blocks before are silent and the position waits. Offline renders still feed it at once. Test: `tests_review::item25_preroll_is_spread_over_blocks`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/session.rs:1858-1872`: after a flush (every play start and seek), `preroll` renders the
whole read-ahead (`max_lead`, the sum of the latencies on the slowest path) in the first output
callback. With a linear-phase EQ or a look-ahead plug-in that can be tens of thousands of frames,
rendered in a callback that has a few milliseconds: playback starts with a dropout.

**Fix:** run the pre-roll on the UI thread when playback starts (the flush happens there
already), or spread it over the first blocks. Test: with a chain reporting 48 000 frames of
latency, the first `render` call renders no more than one block.

### - [x] 44. Clip effect chains keep the old rate after a rate change (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, commit `8617e7b0`: `ChainCache::sync` clears the clip chains on a rate change too. Test: `tests_review::item44_clip_chains_follow_a_rate_change`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/session.rs:1889`: `ChainCache::sync` clears `chains` and `master` when the rate moves, not
`clips`; an existing clip entry whose rack is unchanged is kept (`Some(e) if e.0 == c.rack => {}`),
so `Chain::update`'s own rate check never runs. With item 43's path, clip delays, reverbs and EQs
play at the wrong rate.

**Fix:** `self.clips.clear()` in the rate-change branch (and size `path_delays` again). **Test:** sync a
mix with a clip Delay at 48000, then at 44100: the clip chain's rate is 44100.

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

### - [x] 51. Automation looked up by linear scan per sample (Low)

- **Status:** Fixed in part, see #298
- **Fixed:** 2026-12-06, commit `8617e7b0`: `env_db` finds its keys by halving (`partition_point`), and the master automation gain is worked out once per frame for all channels. Test: `tests_review::item51_envelope_lookup_matches_the_walk`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/session.rs:2219`: `env_db` (`:216-236`) walks the envelope from its first key on every call;
`render_mix` calls it per frame for volume (`:2138`, `:2496`), pan (`gains`, `:1679`), Mute (`:2143`)
and the master envelope (`:2219`, inside the per-channel loop: twice per frame). Written automation
with tens of thousands of points on several tracks: late in the session the load passes 100 %.

**Fix:** binary search (`partition_point`) or a cursor kept across the block; the master gain once per
frame. **Test:** `env_db` on 100 000 points matches the linear version; a 1-second render with
50 000-point lanes stays in a time budget.

### - [x] 52. Dry delay keeps the old latency (Low)

- **Status:** Fixed in part, see #294
- **Fixed:** 2026-12-06, commit `8617e7b0`: a part-wet slot's dry line takes the processor's current latency each block (drops the oldest when shorter, silence first when longer). Test: `dsp::denormal_tests::a_latency_change_keeps_dry_and_wet_in_step`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/dsp.rs:4321`: a slot's dry delay queues are made once with `lat` zeros and reset only by
`update`/`flush`; a latency change made in the plug-in's own window goes through `adopt_slot`, so the
queues keep the old length: dry and wet drift apart until Stop.

**Fix:** store the latency each queue was made for; on a change pad or trim it (off the audio thread
if it needs memory). **Test:** a test processor going from 256 to 64 frames at mix 0.5: the dry
impulse lines up with the wet one after the change.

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

### - [x] 57. The Multitrack callback allocates `part` every block (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, commit `8617e7b0`: the Multitrack block buffer `part` is kept in `Shared` between callbacks. Test: `tests_review::item57_multitrack_part_buffer_is_kept`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:475`: `let mut part = vec![]` on every callback, grown by `render_mix` to 2 x `len`
(`src/session.rs:1957-1961`) and freed. Same family as item 24 (which lists `render_mix` only).

**Fix:** keep `part` in `Shared`, as `scratch` and `tmp` are. **Test:** a counting allocator shows no
allocation in `render` after the first block.

### - [x] 58. `par::map` drops a failed worker's results (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `par::map_min` waits for every worker and hands a worker's panic to the caller, as with one thread, instead of returning fewer results. Test: `tests_review::item58_a_failed_worker_is_not_a_shorter_result`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/par.rs:68`: a worker that panics leaves its part empty and callers such as `resample`
(`src/audio.rs:236`) don't check the count: a channel up to 65 536 frames short, and code that
assumes equal channel lengths (`remap_channels` `copy_from_slice`, `wav_bytes`) panics later, far
from the cause. With one thread the panic goes straight to the caller instead.

**Fix:** return `Option`/`Result` from `map_min` when a join fails, and report it. **Test:** a `map`
whose `f` panics for one index returns an error, not a shorter `Vec`.

### - [x] 59. Extra-device notes repeat and vanish (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, commit `8617e7b0`: output and input notes are separate lists (`extra_out_note`, `extra_in_note`), each cleared when its side reopens; Preferences shows both (`Engine::extra_note`). Test: `tests_review::item59_device_notes_are_kept_per_side`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1240`: `open_extra_inputs` adds to `extra_note` without clearing it (each input reopen
adds the same warnings again), and `open_extra_outputs` (`:912`) clears the whole list, input notes
included, on every output restart.

**Fix:** separate output and input note lists, each cleared when its side reopens. **Test:** open the
input twice with a missing extra device: the note appears once.

### - [x] 60. `build_out` and a 0-channel config (hardening) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: every device stream's channel count goes through `engine::device_channels`, never 0. Test: `tests_review::item60_zero_device_channels_count_as_one`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1030`: `chans = config.channels` without `.max(1)` (unlike `build_extra_out`, `:962`,
and `build_in`, `:1331`): `data.chunks_mut(0)` panics on the audio thread for a driver reporting 0
channels.

**Fix:** `let chans = (config.channels as usize).max(1);`. **Test:** the frame-mapping loop, factored
out, with 0 channels.

### - [x] 61. `remap_channels` and empty audio (hardening) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `remap_channels` of audio with no channels gives silence of the asked shape. Test: `tests_review::item61_remap_of_no_channels_is_silence`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/audio.rs:167`: with `d.channels() == 0` and `channels >= 2`, `ci % d.channels()` panics
(`AudioData::default()` has no channels; conforming an empty clipboard would reach it).

**Fix:** return `AudioData::new(d.rate, channels, 0)` when `d.ch` is empty. **Test:**
`remap_channels(&AudioData::default(), 2)` gives 2 empty channels.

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

### - [x] 188. Extra-output, monitor and scope queues grow inside the callbacks (Low)

- **Status:** Fixed in part, see #293
- **Fixed:** 2026-12-06, commit `8617e7b0`: the monitor ring gets its full room when monitoring is set (`Shared::set_monitors`, interface thread), an extra output's ring is made at `extra_cap` frames, and both and the scope drop old values before taking new ones (`push_scope`), so no callback grows them. Test: `tests_review::item188_audio_queues_never_grow_in_the_callbacks`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/engine.rs:714`: `ExtraOut::new` makes its ring with `VecDeque::new()` (`:708`), so `push`
reallocates in the output callback as it fills toward `cap * chans`; `mon_ring` gets 16,384 slots but
`mix_monitors` lets it reach `(n*3+256)*stride` (26,624 at 8 inputs and 1,024-frame buffers), so the
input callback reallocates; `scope` gets 2,048 slots but up to 2,048 + n entries are pushed before it is
trimmed (`:575-581`). Each can wait on the allocator's lock: dropouts at the start of playback or
monitoring. Same family as items 19 and 57.

**Fix:** create each queue at its maximum size (`with_capacity(cap * chans)`; `mon_ring` and `scope`
for the largest block) and trim before pushing. **Test:** under a counting allocator, 10 s of callbacks
with an extra output and 8 monitored inputs allocate nothing after the first block.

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

### - [x] 293. Monitor queue still grows inside the input callback (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the monitor ring's room is made where the input opens (`Shared::reserve_monitor`, main and extra inputs) as well as when monitoring is set. Test: `tests_review::item293_monitor_room_follows_the_input`
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/engine.rs:647`: `set_monitors` reserves room from `in_channels`, but the app calls it before
`set_listening` opens the input, while `in_channels` is 0 (taken as 1). Monitor a stereo track with the
input closed: about 8256 floats reserved, `push_monitor` keeps up to `MON_FRAMES * stride` (16384), so
the `VecDeque` reallocates in the input callback under the engine lock; `set_monitors` is not called again.

**Fix:** reserve when the input opens (where `in_channels` is set), or reserve `MON_FRAMES * 64`
once. **Test:** the monitor queue's capacity after opening a stereo input covers `MON_FRAMES * 2`.

### - [x] 294. Part-wet dry delay allocates inside the audio callback (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the rack's and the slots' dry lines are sized on the interface thread with room for one more frame (`Chain::prepare_dry`), and the callback takes out before it puts in; a latency change pads or trims in place. Test: `tests_review::item304_294_the_rack_dry_line_is_ready_and_never_stale` (allocation-counting)
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/dsp.rs:4434`: `Chain::delay_dry` rebuilds `rack_dry` with `collect()` in the callback on first
use and on every latency change; its `push_back` before `pop_front` overflows a deque built at
exactly `lat`, so it reallocates on the first sample. The engine's `dry_buf.resize`/`extend_from_slice`
(`engine.rs` ~447) and the `push_front` padding in `Chain::process` also grow in the callback. Rack Mix
50% over a 4096-sample plug-in: two 4096-sample deques allocated, then reallocated, on every latency change.

**Fix:** size these on the UI thread (`Chain::update`/sync) with room for latency + 1 and only rotate
them in the callback. **Test:** an allocation-counting test of a latency change allocates nothing in `process`.

### - [x] 296. Scrub jumps restart the pre-roll badly (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a scrub jump starts the pre-roll from the beginning (`ChainCache::reprime`), and scrubbing plays its grains without a pre-roll. Test: `tests_review::item296_a_jump_feeds_the_whole_new_range`
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/engine.rs:381`: a scrub jump sets `cache.primed = false` but keeps `cache.pre_done`, unlike
`flush()`, so a jump during an unfinished pre-roll feeds only the tail of the new range and the delayed
tracks hold audio from the old position. Every jump also silences scrubbing until `lead` frames are
fed: with a 1 s-latency plug-in, dragging the playhead stays silent.

**Fix:** reset `pre_done` on a jump (a small `reprime()`), and consider skipping the pre-roll while
scrubbing. **Test:** a jump mid pre-roll feeds the whole new range.

### - [x] 298. A replaced automation lane can skip its value (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): each chain keeps which lanes its last values belong to (`auto_key`, a hash of slot, effect and path); another list of lanes starts afresh. Test: `tests_review::item298_a_replaced_lane_is_applied`
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/session.rs:2681`: `auto_last` is matched to lanes by position and resized only when the lane
count changes. A track automates `fx.0.mix` at 0.5; the lane is deleted and a `fx.1.gain_db` lane at 0.5
added: the count stays 1, `auto_last[0] == 0.5`, so the new parameter is never set during playback.

**Fix:** clear `auto_last` when the lane list changes (`sync`/`refresh_mix`), or key it by (slot,
path). **Test:** replace a lane with one at the same value; playback sets the new parameter.

### - [x] 309. Loop read-ahead uses automation from past the loop end (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): effect lanes and rack options are read at the wrapped time on a loop, as the clips' audio is. Test: `tests_review::item309_loop_read_ahead_takes_lanes_from_the_loop_start` (fails with the fix reverted)
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/session.rs:2685`: the new `at()` closure wraps clip samples, volume and pan, but `env_db(env, t0)`
and `t.extra.rack_opts(&t.fx, t0)` use the unwrapped `t0`. Loop 0-8 s, a 1 s latent effect, a cutoff
lane that sweeps after 8 s: the start of every repeat is filtered with the 8-9 s cutoff.

**Fix:** evaluate those lanes at `at(t0)` too. **Test:** a looped render with a lane that differs
past the loop end matches the first pass.

### - [x] 310. Stale effect builds are applied (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): each build carries its instance, rate and request number (`BuildTag`); a chain takes only the answer to its latest request at its own rate, and any change made on the interface outdates the requests before it. Test: `tests_review::item310_stale_builds_are_not_taken`
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/dsp.rs:4419`: `Chain::take_built` applies whatever the builder returns for a uid: it ignores the
rate the build was asked for and overwrites `slots[i].effect` with the settings from when it was
requested. A lane requests a build at 44.1 kHz, the output reopens at 48 kHz, `reset_chains`
rebuilds; the queued 44.1 kHz processor is then swapped in. A knob change made while a build is in
flight is briefly replaced by the older settings.

**Fix:** keep the build's rate and a sequence number per uid; drop results whose rate differs or that
are older than the last update. **Test:** a build finished after a rate change is not applied.

### - [ ] 315. A stale comment on the output callback's lock wait (Low)

- **Status:** Open
- **Found:** 2026-12-07, branch `fix/review-items-5` (verifying item 303)

`src/engine.rs:1566`: the comment opening the output callback says the engine's lock is "waited for a
quarter of this buffer at most"; two lines below, the note for item 303 says it now waits for most of
the buffer (`block_wait`, 3/4). The first sentence describes the code before item 303's fix.

**Fix:** reword the first comment to match `block_wait`, and drop the second note. **Test:** none
(comment only; read).
