# Code review findings: Audio engine

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 1. Recording grows a `Vec` inside the audio input callback (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 182 and 268. Test: see #268
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-03, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The input callback no longer grows a `Vec` (chunks from a pool the UI tops up), but the fix brought in #182, #183 and #189 (round 2, part 1).

`src/engine.rs:1305` and `:1355`: every input sample is `ch.push(f)` onto `s.rec`, which starts
empty (`:1184`, `:1539`). Each time a channel's `Vec` fills up it doubles: the whole recording is
copied to a new block of memory, inside the real-time input callback, while holding the shared
engine lock that the output callback also needs. After 10 minutes of stereo at 48 kHz a channel
holds about 115 MB, so a single doubling copies that much in the middle of an audio callback.
The input overruns (samples are lost from the take) and playback drops out.

**Fix:** never allocate in the callback. Either reserve ahead (`reserve` for, say, 10 minutes at
`start_recording`, and grow from the UI thread when 80 % full), or better, store the take in
fixed-size chunks (`Vec<Box<[f32; 65536]>>`) handed in from a pool, or send the samples through
a lock-free ring buffer to a writer thread that appends them (and can stream them to disk, which
also protects long takes from a crash). Test: record 30 minutes in a test with a simulated
callback and assert no callback took longer than its buffer.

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

### - [x] 22. Effect automation rebuilds effects inside the audio callback (High)

- **Status:** Fixed in part, see #295
- **Fixed:** 2026-12-05, commit `8617e7b0`: automation sets values in place on the chain's own copy of the rack (no rack copy per block, a lane that holds still costs nothing); a processor that can't take a value in place gets one made by the effect builder thread (`dsp::start_effect_builder`), whose settings it takes over (`retune`), and what is left over is dropped there: live playback builds and frees no processor on the audio thread. Offline renders still build in place. Test: `tests_auto::live_automation_builds_nothing_on_the_audio_thread`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/session.rs:2503-2517` (`track_signal`, run by the output callback through `render_mix`):
a track with an automated effect or Track EQ setting (`fx.<slot>.<param>`, `eq.<param>` lanes)
does, on every block:

- `let mut rack = t.rack.clone();`: the whole rack, including each plug-in's saved state blob
  (often hundreds of KB), copied about 375 times a second;
- `entry.1.update(&rack, rate)` whenever the automated value moved since the last block, which is
  every block of a ramp. `Chain::update` (`src/dsp.rs:4205-4218`) asks the processor to
  `update()`; the built-in effects don't have one (only `retune`), so it calls
  `s.effect.make(rate)` and builds a **complete new processor** (delay lines, reverb combs, FFT
  plans) in the callback, copies its settings over with `retune`, and drops it (freeing in the
  callback too);
- for a plug-in, `PluginProc::update` (`src/plugins.rs:469`) runs `set_param` (and `load_state`
  when the state differs) on the audio thread. Its own comment says "Live changes (UI thread)",
  and `Chain::new` says hosted plug-ins must be created there. VST3 in particular wants parameter
  changes from the audio thread to come through `process()`'s parameter queue, not the
  controller.

Under automation the callback allocates and frees large blocks continuously: dropouts that
grow with the rack, and threading rules broken for hosted plug-ins.

**Fix:** a non-allocating path for automation. Give `Processor` an `automate(path, value)` (default
false) that sets a value in place; implement it for the built-ins whose settings are
automatable (most are a few coefficients: recompute them, never reallocate buffers); for
`PluginProc`, queue the change and hand it to the plug-in inside `process()` (the host's
parameter queue). `track_signal` then calls `automate` per automated lane, no `rack.clone()`, no
`Chain::update`. Keep `Chain::update` for UI edits only (it runs under the engine lock from the
UI thread already). Test: a render with an automated delay time and reverb size makes no call
to `Effect::make` after the first block (a test counter in `make`), and its output matches the
current one within a tolerance.

### - [x] 23. Every chain update resets the dry delay of part-wet effects (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `Chain::update` keeps a slot's dry line when the same instance with the same latency is still there. Test: `dsp::denormal_tests::a_chain_update_keeps_the_dry_line`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/dsp.rs:4164`: `Chain::update` starts with `self.dry_delay.clear()`. For a slot mixed below
100 % whose effect has latency, `process_inner` (`:4316-4328`) then rebuilds the dry line with
`lat` frames of silence. With item 22, that is every block of an automation ramp: the dry part
gets a gap of `lat` frames per block, heard as crackle, and the `VecDeque`s are reallocated in
the callback. A UI edit while playing causes one gap.

**Fix:** keep the held dry frames when a slot's processor and latency are unchanged (clear only
the slots that were rebuilt, or whose latency changed). Test: process a sine through a part-wet
latent effect, call `update` with an equal-latency change between blocks; the dry part has no
gap.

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

### - [x] 41. A clip offset or speed from a session file panics `sample_at` (High)

- **Status:** Fixed
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-03, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `sample_at` returns silence for empty audio and wild, infinite or NaN times; clip times and speeds are made safe on load. Confirmed complete by round 2, part 1.

`src/session.rs:1731-1743`: `x as usize` saturates to `usize::MAX` once `t * rate` passes 2^64 (or
is infinite); `i + 1` then overflows (a panic in the dev profile, out-of-bounds `c[i]` in release).
The read time is `st = c.offset + rel * c.speed` (`track_signal`, `:2442`), and neither is checked
when it comes from a file: `.sesx` gives `offset: sin / r` (`src/sesx.rs:793`), native sessions
deserialize `speed` (`snapshot_with` only requires it finite and above 0). A zero-channel
`AudioData` also underflows `d.channels() - 1` (`:1732`). A `.sesx` with `sourceInPoint="1e300"`, or
a session with `"speed": 1e300`, then Play: the output callback panics and poisons the engine
lock; Mixdown or Export panics on the UI thread and unsaved work is lost.

**Fix:** in `sample_at`, return 0.0 when `!(x < c.len() as f64)` before the cast, and when `d.ch` is
empty; clamp clip offset and speed on load (item 34). **Test:** `sample_at(&d, 0, 1e300)`, `INFINITY`
and `4e14` return 0.0; a mix with a clip at offset 1e300 renders a block.

### - [x] 42. A lost audio device is never noticed or reopened (Medium)

- **Status:** Fixed in part, see #297
- **Fixed:** 2026-12-05, commit `8617e7b0`: a stream error meaning the device is gone sets a flag; the interface keeps a recording's take, stops, reopens the devices and says so (`App::follow_audio_devices`). Test: `tests_review::item42_a_lost_device_is_noticed`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1062` (output), `:980` (extra output), `:1382` (input): the stream error callbacks only
`eprintln!`. `out_stream` stays `Some`, so `ensure_output` (`:851`) never reopens, and nothing reaches
`s.error`. Unplugging a USB interface while playing: the transport shows playing, nothing is
heard, no message. A recording through it stops getting samples and `stop_recording` returns a
short take with no warning. A changed system default device is never followed.

**Fix:** the error callbacks set a flag in `Shared` (`device_lost`); the UI thread drops and reopens
the stream (`restart_output` / the input) and shows the error; while recording, say the take was
cut. **Test:** with a stand-in, set the flag; `ensure_output` rebuilds the stream and sets `error`.

### - [x] 43. A device switch leaves effects at the old sample rate (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `start_output` rebuilds every chain when the rate changes and the interface re-syncs the mix. Test: `tests_review::item42_a_lost_device_is_noticed`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/prefs_ui.rs:1382` and `:1446` (device change) call `restart_output`; `start_output`
(`src/engine.rs:888`) overwrites `out_rate`, but only the startup path (`src/layout.rs:250-254`)
compares the rate and calls `reset_chains` and resets `mix_key`. The same for a later
`ensure_output` that succeeds after a failed start at the 48 kHz default. File rack, preview,
track, master and clip chains keep coefficients and delay lengths for the old rate: a 500 ms
delay heard at about 544 ms after switching from 48 to 44.1 kHz, filters about 9 % off,
pre-renders and delay compensation out of step until every rack is edited or the app restarts.

**Fix:** do the rate check in `Engine::start_output`: on a different rate, `reset_chains()` under the
lock and have the app re-sync the mix (`mix_key`). **Test:** a rack built at 48000, restart at
44100: the chain's rate (or a delay's length in frames) matches 44100.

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

### - [x] 45. Input monitoring at different input and output rates (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: input monitoring reads the input at its own rate against the output's (linear between frames), so a 44.1 kHz input heard at 48 kHz keeps its pitch, without gaps. Test: `engine::multichannel_tests::monitoring_follows_the_input_rate`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1359` pushes input frames at the input rate into `mon_ring`; `mix_monitors`
(`:626-662`) takes one per output frame, with no resampling or drift correction. A USB mic at
44.1 kHz with the output at 48 kHz (a common Windows default): the singer hears themself about
1.5 semitones high with a gap every buffer (or chunks skipped the other way).

**Fix:** compare `rec_rate` and `out_rate`; resample the monitored frames (linear is enough) or adjust
the read step to hold the ring at a target fill; at least refuse monitoring and say why.
**Test:** feed the ring at 44100 frames/s, render at 48000: the sine's frequency is unchanged and no
block has a gap.

### - [x] 46. A Multitrack loop with latency plays past its end (Medium)

- **Status:** Fixed in part, see #309
- **Fixed:** 2026-12-05, commit `8617e7b0`: while looping, the tracks' read-ahead wraps to the loop's start (`ChainCache::loop_range`); a scrub jump primes the delayed effects again. Test: `tests_auto::a_loop_with_latency_plays_its_start_after_each_wrap`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:481`: tracks are read `lead` frames ahead (`src/session.rs:2393`). Before the wrap the
latent chains have taken input up to `end + lead`; the wrap only sets `pos = loop_start`, so the next
`lead` frames out are the audio after the end and `loop_start..loop_start + lead` is never fed. The
scrub jump (`:359`) moves `pos` the same way without re-priming. Loop 0:00-0:04 with a linear-phase
EQ: every wrap plays a slice of what follows 0:04 and loses the downbeat.

**Fix:** wrap the read-ahead time (`t + lead` past `end` reads `loop_start + (t + lead - end)`); for a
scrub jump set `cache.primed = false`. **Test:** a 1000-frame-latency test processor and a click at
`loop_start`, looping 0.5 s: after the first wrap the click is at the loop start and nothing past
`end` is heard.

### - [x] 47. A part-wet rack with latency comb-filters (Medium)

- **Status:** Fixed in part, see #304
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rack Mix's dry sound is held back by the chain's latency (`Chain::delay_dry`), on tracks and on the file rack (whose dry copy is now kept between blocks). Test: `dsp::denormal_tests::a_part_wet_rack_blends_in_step`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:5686` (`run_rack`) blends the undelayed dry copy with the chain's output, which comes
`chain.latency()` frames late; `process_inner` delays the dry part per slot (`:4314-4328`), the rack
Mix does not. The file rack (`src/engine.rs:429-447`, `rack_mix`) has the same mistake. A 512-frame
plug-in at rack Mix 50 %: dry and wet 10 ms apart, a comb at multiples of about 94 Hz.

**Fix:** hold the rack's dry copy back by `chain.latency()` frames (a ring kept with the rack, sized off
the audio thread). **Test:** an impulse through a latent rack at Mix 50 % gives one peak at the
latency, not two.

### - [x] 48. NaN and infinite samples reach the sound card (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the output callback turns NaN and infinities into silence and limits every sample to +-4 (`engine::safe_out`). Test: `dsp::denormal_tests::output_samples_are_finite_and_limited`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:1050`: only `Chain::process` and `PluginProc::process` replace non-finite samples. A
file with no rack (`render`, `:392-464`), Multitrack tracks without effects, and `run_rack`'s output
gain after the clean (`src/dsp.rs:5684`; `out_db` from a file is unclamped) pass them on, and
`build_out` converts them unchanged. A damaged float WAV (load does not clean it) played on an F32
device: a full-scale blast, or the system output muted until the stream restarts.

**Fix:** in the output callback, replace non-finite values with 0 and add a hard safety clip (about
±4.0) before `from_sample`. **Test:** render a File source holding `INFINITY` and `NaN`: every output
sample is finite.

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

### - [x] 50. Denormals in reverb and delay tails (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: delay, comb and allpass feedback is flushed below 1e-20 (`dsp::flush_denormal`). Test: `dsp::denormal_tests::a_reverb_tail_never_goes_subnormal`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:4597`: Freeverb's `Comb` (`store`, `buf`), the `Allpass` buffers and `DelayFx` feedback
lines (`:4580`) are never flushed of subnormals, and the output callback (`src/engine.rs:1000`)
does not set FTZ/DAZ (the vendored DSP crates flush their own state). On x86 subnormal maths is
10-100x slower: after a long reverb the DSP load jumps while nothing plays.

**Fix:** set FTZ/DAZ (MXCSR bits 15 and 6) at the start of each audio callback and restore it after,
or flush the feedback state in these processors. **Test:** Freeverb on an impulse then 30 s of
silence: no state value `is_subnormal`.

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

### - [x] 182. A stalled UI empties the recording pool: input is dropped and the take shifts (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 268. Test: see #268
- **Fixed:** 2026-12-04, commit `ff4c6c64`: a helper thread keeps the pool filled; input that found no room is written as silence, so the take keeps its timing. Test: `engine::multichannel_tests::a_take_whose_pool_ran_dry_keeps_its_timing`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #268

`src/engine.rs:866` (item 1's fix): the input callback can only take a chunk from a pool of 8 per
channel (`RecBuf::AHEAD`, `:818`), and only `sync_engine` refills it, once per UI frame
(`src/app.rs:4143`). A file dialog opened while recording (the `rfd::FileDialog` calls in `src/app.rs`
block the UI thread) or any long UI-thread job empties the pool after about 11 s at 48 kHz (2.7 s at
192 kHz). The lost samples are cut out, not replaced with silence, so everything recorded afterwards
lands early on the timeline; the pool is shared, so channels (and an extra input device) can lose
different amounts and drift apart. The only notice is "Some input was lost". Example: record at
96 kHz, open File > Import for 10 s: about 4.5 s is dropped and the rest of the take plays 4.5 s early
against the backing tracks.

**Fix:** count the frames dropped per channel and write that many zeros once a chunk is available, so
timing and alignment hold; size the read-ahead in seconds (rate × seconds), or refill from a helper
thread that does not depend on UI frames. **Test:** a `RecBuf` with an empty pool fed N frames, then
given chunks, holds a take of the full length with N zeros where the gap was, on every channel.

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

### - [x] 258. A minimized window stops refilling the recording pool: input is lost after ~11 s (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 268. Test: see #268
- **Fixed:** 2026-12-04, commit `ff4c6c64`: the pool is refilled by a helper thread that runs whether the window draws or not. Test: `engine::multichannel_tests::a_take_whose_pool_ran_dry_keeps_its_timing` (the refill itself needs a real device)
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #268

`src/app.rs:4143`: the recording pool (item 182) is refilled only from `sync_engine`, which runs inside
`eframe::App::ui` (`src/layout.rs:297`). eframe 0.37 does not run `ui` for a viewport that is not
visible (minimized, or fully covered on macOS); it runs only `App::logic`, which AudioCraft does not
implement. Arm a track at 48 kHz, record and minimize the window: the 8-chunk pool (`RecBuf::AHEAD`)
runs out in about 11 s and every later sample is dropped. The take comes back short and everything
after the gap lands early on the timeline (item 182's damage, from an ordinary minimize).

**Fix:** move `top_up_recording` (and the other engine housekeeping in `sync_engine`) into an
`App::logic` override, which eframe still calls for hidden windows, or refill from a helper thread.
**Test:** a harness that calls only `App::logic` (skipping `ui`) for longer than `AHEAD` chunks of input
still gives a take with every frame.

### - [x] 268. After a gap, the input callback writes all owed silence at once (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: owed silence is paid by moving the channel's fill on (a chunk is silence where unwritten), at most one chunk per push, so every channel gets its turn. Test: `engine::multichannel_tests::owed_silence_is_paid_a_chunk_at_a_time_on_every_channel`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/engine.rs:896` (item 182's fix): once the pool has chunks again, `RecBuf::push` runs
`while left > 0 && put(0.0)` until all the silence owed is written or the pool is used up. After a
30 s gap on 8 channels at 48 kHz, channel 0 writes about 7.8 M zeros in one callback (well over
10 ms): the callback overruns and more input is dropped; channel 0 also takes every pooled chunk, so
channels 1-7 stay dry and owe more.

**Fix:** new chunks are already zero, so pay the debt by moving `fill` on (whole chunks at a time),
and limit the work per callback. **Test:** a `RecBuf` owing 10 chunks' worth of samples pays it in
O(chunks) steps and every channel ends at the same length.

### - [x] 269. The recording pool can reserve about 1 GB at Record (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the pool holds at most `RecBuf::POOL_BYTES` (192 MiB) besides 20 s; `give` never fills past what is wanted; chunks are allocated fallibly and Record says when memory is short. Test: `engine::multichannel_tests::the_pool_stays_under_its_byte_cap_and_two_fillers_never_double_it`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/engine.rs:829`: `ahead = ceil(rate * 20 / REC_CHUNK)` chunks per input channel, allocated and
touched on the UI thread when Record is pressed. 64 channels at 192 kHz: 64 × 59 chunks of 256 KiB,
about 944 MiB (128 MiB before). The helper thread and `sync_engine`'s `top_up_recording` both read
`chunks_wanted()` and then call `give()`, so the pool can reach twice that; with less free memory
`vec!` aborts the process.

**Fix:** cap the pool's total bytes, not seconds per channel; keep one filler (or recheck
`chunks_wanted` under the lock in `give`); refuse the recording if allocation fails. **Test:** a
pool for 64 channels at 192 kHz stays under the byte cap, and two fillers never exceed `ahead`.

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

### - [ ] 293. Monitor queue still grows inside the input callback (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/engine.rs:647`: `set_monitors` reserves room from `in_channels`, but the app calls it before
`set_listening` opens the input, while `in_channels` is 0 (taken as 1). Monitor a stereo track with the
input closed: about 8256 floats reserved, `push_monitor` keeps up to `MON_FRAMES * stride` (16384), so
the `VecDeque` reallocates in the input callback under the engine lock; `set_monitors` is not called again.

**Fix:** reserve when the input opens (where `in_channels` is set), or reserve `MON_FRAMES * 64`
once. **Test:** the monitor queue's capacity after opening a stereo input covers `MON_FRAMES * 2`.

### - [ ] 294. Part-wet dry delay allocates inside the audio callback (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/dsp.rs:4434`: `Chain::delay_dry` rebuilds `rack_dry` with `collect()` in the callback on first
use and on every latency change; its `push_back` before `pop_front` overflows a deque built at
exactly `lat`, so it reallocates on the first sample. The engine's `dry_buf.resize`/`extend_from_slice`
(`engine.rs` ~447) and the `push_front` padding in `Chain::process` also grow in the callback. Rack Mix
50% over a 4096-sample plug-in: two 4096-sample deques allocated, then reallocated, on every latency change.

**Fix:** size these on the UI thread (`Chain::update`/sync) with room for latency + 1 and only rotate
them in the callback. **Test:** an allocation-counting test of a latency change allocates nothing in `process`.

### - [ ] 295. Live automation still allocates on the audio thread (High)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/session.rs:2681`: `set_auto_param` round-trips the whole effect through `serde_json::Value`,
`Chain::automate` does `clone_from` (a full clone for effects that hold a `Vec`) and `request_build`
clones the effect. A Graphic EQ band or Reverb setting under a moving lane does this in every
512-frame callback, under the engine lock: heap traffic on the real-time thread, dropouts under load.

**Fix:** a direct numeric setter per effect, or prepare the automated settings off the audio thread
so the callback only swaps values. **Test:** an allocation-counting test of a block with a moving
lane allocates nothing.

### - [ ] 296. Scrub jumps restart the pre-roll badly (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/engine.rs:381`: a scrub jump sets `cache.primed = false` but keeps `cache.pre_done`, unlike
`flush()`, so a jump during an unfinished pre-roll feeds only the tail of the new range and the delayed
tracks hold audio from the old position. Every jump also silences scrubbing until `lead` frames are
fed: with a 1 s-latency plug-in, dragging the playhead stays silent.

**Fix:** reset `pre_done` on a jump (a small `reprime()`), and consider skipping the pre-roll while
scrubbing. **Test:** a jump mid pre-roll feeds the whole new range.

### - [ ] 297. Any lost device stops playback and reopens the output (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:3801`: one device-lost flag for every stream. Unplug a USB microphone listed as an extra
input during playback: playback stops, the output reopens and "sound device was disconnected"
appears though the output is fine. An error callback from a stream already replaced can set the flag
again: a second restart and message.

**Fix:** separate lost flags for output and inputs, and restart only the side that failed; ignore
errors from replaced streams. **Test:** a lost extra input leaves playback running.

### - [ ] 298. A replaced automation lane can skip its value (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/session.rs:2681`: `auto_last` is matched to lanes by position and resized only when the lane
count changes. A track automates `fx.0.mix` at 0.5; the lane is deleted and a `fx.1.gain_db` lane at 0.5
added: the count stays 1, `auto_last[0] == 0.5`, so the new parameter is never set during playback.

**Fix:** clear `auto_last` when the lane list changes (`sync`/`refresh_mix`), or key it by (slot,
path). **Test:** replace a lane with one at the same value; playback sets the new parameter.

### - [ ] 302. Overdubs land early with a latent effect (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/engine.rs:499`: the pre-roll is fed one block per callback and the play position waits for it,
but `begin_recording` starts capturing at once and places the take at `at`. A 4096-sample plug-in
(85 ms at 48 kHz) on any track: every overdub plays ~85 ms early against the backing tracks; a 1 s
plug-in, a full second.

**Fix:** start capturing when `preroll_step` returns true, or drop the first `lead` frames of the take
(or shift its clip). **Test:** record during a pre-roll and check where the clip lands.

### - [ ] 303. Short lock holds now drop out and shift recordings (High)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/engine.rs:1430`: the output callback spins on `try_lock` for `frames/rate/4` (0.67 ms at 128
frames, 48 kHz), then plays a faded silent block. Holds that waiting used to absorb (`refresh_mix` →
`sync_mix_chains` making an effect, the per-frame rack clones of items 133 and 147) are now audible
gaps. During a dropped block `pos` does not move but the input keeps recording, so each one shifts the
rest of a take by one buffer.

**Fix:** wait most of the buffer period (or keep the blocking lock and remove the long holds); when
a block is dropped, advance `pos` or note it for the take. **Test:** holding the lock for half a buffer
still renders the block.

### - [ ] 304. A part-wet rack replays old dry audio after Stop (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/dsp.rs:4544`: `Chain::flush` clears `dry_delay` but not the new `rack_dry` line that
`delay_dry` keeps between blocks, and file playback has no pre-roll to push it out. Waveform, Mix 50 %,
a 2048-sample plug-in: play file A, Stop, open B, Play: the first ~43 ms of dry sound are the end of A.
Raising Mix to 100 % and lowering it again brings the same stale audio back (`rack_dry` is not fed
while blending is off).

**Fix:** clear `rack_dry` and `rack_dry_lat` in `Chain::flush` and when blending turns back on.
**Test:** flush, then process silence: the dry output is silent.

### - [ ] 309. Loop read-ahead uses automation from past the loop end (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/session.rs:2685`: the new `at()` closure wraps clip samples, volume and pan, but `env_db(env, t0)`
and `t.extra.rack_opts(&t.fx, t0)` use the unwrapped `t0`. Loop 0-8 s, a 1 s latent effect, a cutoff
lane that sweeps after 8 s: the start of every repeat is filtered with the 8-9 s cutoff.

**Fix:** evaluate those lanes at `at(t0)` too. **Test:** a looped render with a lane that differs
past the loop end matches the first pass.

### - [ ] 310. Stale effect builds are applied (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/dsp.rs:4419`: `Chain::take_built` applies whatever the builder returns for a uid: it ignores the
rate the build was asked for and overwrites `slots[i].effect` with the settings from when it was
requested. A lane requests a build at 44.1 kHz, the output reopens at 48 kHz, `reset_chains`
rebuilds; the queued 44.1 kHz processor is then swapped in. A knob change made while a build is in
flight is briefly replaced by the older settings.

**Fix:** keep the build's rate and a sequence number per uid; drop results whose rate differs or that
are older than the last update. **Test:** a build finished after a rate change is not applied.
