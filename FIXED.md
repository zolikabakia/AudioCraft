# AudioCraft: fixed issues

Every issue that was fixed and checked. Open issues are in [ISSUES(32).md](ISSUES(32).md); the method is in [REVIEW.md](REVIEW.md). Each entry keeps the fix's date, commit and test; the full write-up (where, what happened, the fix) is in git history: `git log -p -S "### - [x] N." -- review/ REVIEW.md`.

**On 2027-01-02: 1042 fixed**: 1014 numbered issues (41 High, 429 Medium, 544 Low), 25 fixes from the reviews before the numbered list, and 3 checks made on real hardware. Besides them, 11 issues were closed because the code they were in left the app ([below](#closed-because-the-code-is-gone-11)).

| Category | High | Medium | Low | All |
|---|---:|---:|---:|---:|
| Audio engine | 14 | 54 | 56 | 124 |
| Security and network | 2 | 24 | 43 | 69 |
| MCP | 3 | 65 | 38 | 106 |
| Files: open, import, export | 9 | 81 | 83 | 173 |
| Effects and plug-ins | 10 | 81 | 68 | 159 |
| Interface | 1 | 96 | 106 | 203 |
| Tests and startup | 1 | 12 | 96 | 109 |
| Build and release | 0 | 12 | 20 | 32 |
| CI | 1 | 3 | 7 | 11 |
| Code quality | 0 | 0 | 21 | 21 |
| Dependencies | 0 | 0 | 1 | 1 |
| Missing features | 0 | 1 | 5 | 6 |
| **All numbered** | **41** | **429** | **544** | **1014** |
| Before the numbered list | | | | 25 |
| Checked on real hardware | | | | 3 |

## Audio engine (124: 14 High, 54 Medium, 56 Low)

### 1. Recording grows a `Vec` inside the audio input callback (High)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 182 and 268. Test: see #268
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The input callback no longer grows a `Vec` (chunks from a pool the UI tops up), but the fix brought in #182, #183 and #189 (round 2, part 1).
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 22. Effect automation rebuilds effects inside the audio callback (High)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Was:** Fixed in part, see #295 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: automation sets values in place on the chain's own copy of the rack (no rack copy per block, a lane that holds still costs nothing); a processor that can't take a value in place gets one made by the effect builder thread (`dsp::start_effect_builder`), whose settings it takes over (`retune`), and what is left over is dropped there: live playback builds and frees no processor on the audio thread. Offline renders still build in place. Test: `tests_auto::live_automation_builds_nothing_on_the_audio_thread`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 41. A clip offset or speed from a session file panics `sample_at` (High)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `sample_at` returns silence for empty audio and wild, infinite or NaN times; clip times and speeds are made safe on load. Confirmed complete by round 2, part 1.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 182. A stalled UI empties the recording pool: input is dropped and the take shifts (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 268. Test: see #268
- **Fixed:** 2026-12-04, commit `ff4c6c64`: a helper thread keeps the pool filled; input that found no room is written as silence, so the take keeps its timing. Test: `engine::multichannel_tests::a_take_whose_pool_ran_dry_keeps_its_timing`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 258. A minimized window stops refilling the recording pool: input is lost after ~11 s (High)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 268. Test: see #268
- **Fixed:** 2026-12-04, commit `ff4c6c64`: the pool is refilled by a helper thread that runs whether the window draws or not. Test: `engine::multichannel_tests::a_take_whose_pool_ran_dry_keeps_its_timing` (the refill itself needs a real device)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 295. Live automation still allocates on the audio thread (High)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 303. Short lock holds now drop out and shift recordings (High)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 23. Every chain update resets the dry delay of part-wet effects (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `Chain::update` keeps a slot's dry line when the same instance with the same latency is still there. Test: `dsp::denormal_tests::a_chain_update_keeps_the_dry_line`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 42. A lost audio device is never noticed or reopened (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #297 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a stream error meaning the device is gone sets a flag; the interface keeps a recording's take, stops, reopens the devices and says so (`App::follow_audio_devices`). Test: `tests_review::item42_a_lost_device_is_noticed`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 43. A device switch leaves effects at the old sample rate (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `start_output` rebuilds every chain when the rate changes and the interface re-syncs the mix. Test: `tests_review::item42_a_lost_device_is_noticed`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 45. Input monitoring at different input and output rates (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: input monitoring reads the input at its own rate against the output's (linear between frames), so a 44.1 kHz input heard at 48 kHz keeps its pitch, without gaps. Test: `engine::multichannel_tests::monitoring_follows_the_input_rate`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 46. A Multitrack loop with latency plays past its end (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #309 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: while looping, the tracks' read-ahead wraps to the loop's start (`ChainCache::loop_range`); a scrub jump primes the delayed effects again. Test: `tests_auto::a_loop_with_latency_plays_its_start_after_each_wrap`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 47. A part-wet rack with latency comb-filters (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #304 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rack Mix's dry sound is held back by the chain's latency (`Chain::delay_dry`), on tracks and on the file rack (whose dry copy is now kept between blocks). Test: `dsp::denormal_tests::a_part_wet_rack_blends_in_step`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 48. NaN and infinite samples reach the sound card (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the output callback turns NaN and infinities into silence and limits every sample to +-4 (`engine::safe_out`). Test: `dsp::denormal_tests::output_samples_are_finite_and_limited`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 49. The audio callbacks wait on egui's lock (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the audio callbacks only set a flag; a small thread (`Engine::start_waker`) asks egui to redraw. Test: none (timing)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 50. Denormals in reverb and delay tails (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: delay, comb and allpass feedback is flushed below 1e-20 (`dsp::flush_denormal`). Test: `dsp::denormal_tests::a_reverb_tail_never_goes_subnormal`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 183. Stop copies the whole take under the engine lock (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: the take is joined after the engine lock is let go. Test: none (timing)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 186. A rate change makes automation rebuild plug-in chains on the audio thread (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #310 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: automation never updates a chain built for another rate on the audio thread. Test: none (audio thread)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 187. Unlimited plug-in latency sizes buffers on the audio thread (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a plug-in latency past 2 s at 192 kHz (`MAX_PLUGIN_LATENCY`) is taken as none. Test: none (needs a plug-in)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 268. After a gap, the input callback writes all owed silence at once (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: owed silence is paid by moving the channel's fill on (a chunk is silence where unwritten), at most one chunk per push, so every channel gets its turn. Test: `engine::multichannel_tests::owed_silence_is_paid_a_chunk_at_a_time_on_every_channel`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 269. The recording pool can reserve about 1 GB at Record (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: the pool holds at most `RecBuf::POOL_BYTES` (192 MiB) besides 20 s; `give` never fills past what is wanted; chunks are allocated fallibly and Record says when memory is short. Test: `engine::multichannel_tests::the_pool_stays_under_its_byte_cap_and_two_fillers_never_double_it`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 297. Any lost device stops playback and reopens the output (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 302. Overdubs land early with a latent effect (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 304. A part-wet rack replays old dry audio after Stop (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 2. The audio callbacks wait on the interface's lock (Medium)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-07, in 0.25.9 (see CHANGELOG): the input callbacks wait for the engine's lock no longer than the output's (`lock_for_input`: `block_wait`, then the block is given up on and owed to the take as silence, written before the next samples, so the take keeps its timing and says it lost samples); the slow work moved out of the lock: `Engine::flush_effects` takes the chains out under a short lock (playback paused meanwhile), rebuilds the built-in effects and feeds plug-ins their silence with the lock free, and puts them back (Stop, Play from another spot, Play with pre-roll, the start of a scrub, Stretch and Pitch's seeks); `stop_recording` already joined the take outside it. Test: `engine::tests::an_input_block_never_waits_long_and_the_take_keeps_its_timing`, `engine::tests::effects_are_flushed_outside_the_engine_lock`
- **Verified:** 2026-12-08: both tests fail without the fix: `engine::multichannel_tests::an_input_block_never_waits_long_and_the_take_keeps_its_timing` (input lock waited 1 s: "waited 1.0s"; owed silence not written: "the take says it lost samples") and `effects_are_flushed_outside_the_engine_lock` (work run under the lock: "WouldBlock")

### 372. A zero-length or reversed loop in Waveform outputs a constant value (Medium)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-09, commit `44676c6f`: a loop shorter than one sample, or reversed, counts as no loop in `render`: the playhead moves on to the end instead of holding one sample. Test: `tests_review::issue372_a_zero_length_loop_is_no_loop`
- **Verified:** 2026-12-09: `tests_verify::v372_crossing_a_zero_length_loop_holds_no_sample` (written 2026-12-09: the old test never reached the loop point, #622) fails with the fix undone in a copy of main at `e197d021`

### 489. The audio callbacks never turn on flush-to-zero, so effect tails can sink into denormals (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the output callback turns on flush-to-zero and denormals-are-zero for its thread on every block (`engine::flush_denormals_to_zero`: MXCSR FTZ+DAZ on x86-64, FPCR FZ on aarch64); the effects' own `flush_denormal` stays as a backup. Test: `tests_review::issue489_flush_to_zero_is_turned_on` (a tiny product is zero after the call)
- **Verified:** 2026-12-09: code review: both output callbacks (`build_output_stream` for the main and the extra outputs, `src/engine.rs:1613`, `:1678`) call `flush_denormals_to_zero` first, which sets FTZ and DAZ (0x8040) on x86-64 and FPCR.FZ on aarch64; the callbacks can't run in a test (cpal)

### 481. Automating one plug-in setting sends every setting of the plug-in each block (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `Processor::set_auto(e, path, v)` (default: not handled); `PluginProc` sets only the one parameter (`p.N` to its key) and `Chain::automate` tries it before `update`.. Test: `issue481_plugin_automation_sets_the_parameter_in_place`
- **Verified:** 2026-12-09: code review: `Chain::automate` (`src/dsp.rs:4693`) tries `Processor::set_auto` first, and `PluginProc::set_auto` (`src/plugins.rs`) sends only the moved setting (`set_param(key, v)`) after checking the plug-in id, the index and a finite value; the full `update` is only the fallback for other effects. The stand-in plug-in that could count `set_param` calls is private to `plugins.rs`

### 340. Under heavy load the input callbacks give up and write silence into the take (Medium)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-11, commit `614d5152`: The main output callback stores its block length (`Engine::out_block_us`); `lock_for_input` waits `input_wait`: the input block's own `block_wait`, and at least 1.1 output blocks (capped at 200 ms), so the render's own hold no longer turns real input into silence. Test: `issue340_an_input_block_waits_out_one_output_block`
- **Verified:** 2026-12-12: mutation: `input_wait` back to `block_wait` alone → `issue340_an_input_block_waits_out_one_output_block` fails (the wait is shorter than one output block)

### 341. Flushing effects pauses playback while a take records, and can let old audio into the cleared effects (Medium)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-11, commit `614d5152`: `flush_outside` takes an `after` closure run under the lock that puts the chains back (`Engine::flush_effects_then`; play, play with pre-roll and the Stretch preview set `pos`/`end` there), and when it paused playback it makes up the paused time with `skip_frames`, as for a missed output block. Test: `issue341_a_flush_keeps_playback_in_step_and_sets_the_start_with_the_chains`
- **Verified:** 2026-12-12: mutation: the paused time not made up (`skip_frames` call removed from `flush_outside`) → `issue341_a_flush_keeps_playback_in_step_and_sets_the_start_with_the_chains` fails ("the paused time is made up for"); the start set under the same lock (`after` run on the guard) can't be seen by a one-thread test: code review of `Engine::flush_outside` (`src/engine.rs:1570`)

### 350. Blocks missed while stopped are skipped from the start of the next Play (Medium)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-11, commit `614d5152`: The output callback remembers its play run after each block (`Shared::run_mark`: the position while playing, None when stopped); missed blocks are made up for (`catch_up`) only when the same run still plays from that position, so a hold while stopped, or while the interface set a new start, skips nothing. Test: `blocks_missed_while_stopped_never_skip_the_next_play`
- **Verified:** 2026-12-12: mutation: `catch_up` skips whatever the run → `blocks_missed_while_stopped_never_skip_the_next_play` fails (1.1 s instead of 1.0)

### 367. Input blocks missed before Record are written into the new take as silence (Medium)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-11, commit `614d5152`: Each take has an id (`RecBuf::id`); the input callbacks keep `Owed { frames, take }` with the take recording at their last lock, and write missed frames only into that same take; with no take, or another one, they are dropped. Test: `blocks_missed_before_record_never_start_the_take_with_silence`; `an_input_block_never_waits_long_and_the_take_keeps_its_timing` still passes
- **Verified:** 2026-12-12: mutation: owed frames written into whatever take records now (take id check removed) → `blocks_missed_before_record_never_start_the_take_with_silence` fails (512 frames of silence)

### 482. Fader, pan and Mute automation act early by the track rack's latency (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-10, commit `f51ebda9`: `track_signal` returns the time the rack's output belongs to (`t0 + after`, without the rack's own latency); the fader, pan, volume lane and Mute after the rack are read there. Test: `issue482_fader_automation_lands_where_it_was_drawn` (fails without the fix: the step was heard 1,024 samples early)
- **Verified:** 2026-12-12: mutation: fader, pan and Mute read at the rack's input time (`t0 + lead`) → `issue482_fader_automation_lands_where_it_was_drawn` fails (still loud just before 0.5 s)

### 484. With a latent effect on the Master, the metronome is late by its latency (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-10, commit `f51ebda9`: The click is made at `t0 + master latency` (as every track is read ahead), wrapped on a loop like the tracks, so it comes out of the Master rack on the beat. Test: `issue484_the_click_comes_on_the_beat_through_a_latent_master` (fails without the fix: the click starts 2,049 frames late)
- **Verified:** 2026-12-12: mutation: the click made at `t0` (no Master latency) → `issue484_the_click_comes_on_the_beat_through_a_latent_master` fails (click at frame 26049, beat at 24000)

### 485. Clip effects with latency are not compensated, and their last samples are lost (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `track_signal` reads a clip with a non-neutral clip chain ahead by that chain's latency and keeps running the chain until the clip's end in timeline time, so it lines up with the other clips and its last samples come out. Test: `issue485_a_latent_clip_effect_is_compensated_to_the_end`
- **Verified:** 2026-12-12: mutation: the clip read with no look-ahead for its chain's latency → `issue485_a_latent_clip_effect_is_compensated_to_the_end` fails (1024 frames late)

### 486. Any edit during playback briefly puts automated effects back to their static settings (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-10, commit `f51ebda9`: `ChainCache::sync` compares the chain's copy with the given rack after putting the lanes' last values on it (`with_lanes`): an edit elsewhere no longer counts as a rack change; a real change updates the chain with the lane values on and keeps `auto_last`. Test: `issue486_an_edit_keeps_automated_settings`
- **Verified:** 2026-12-12: mutation: the chain compared with the rack without the lanes' values (`with_lanes` not used) → `issue486_an_edit_keeps_automated_settings` fails (0.9 put back to 0.5)

### 490. A plug-in on a file with more than two channels processes only channels 1-2 (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `PluginProc` hands the plug-in only its two prepared channels and holds channels 3 and up back by its latency (lines made in `prepare`, rotated on the audio thread), so a multichannel file stays in step. Test: `issue490_a_latent_plugin_keeps_a_six_channel_file_in_step`
- **Verified:** 2026-12-12: mutation: channels 3 and up not held back in `PluginProc::process` → `issue490_a_latent_plugin_keeps_a_six_channel_file_in_step` fails

### 591. An extra output device now plays dropouts and falls behind the main one under load (#368's change) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-09, commit `f51ebda9`: The extra output's callback is `ExtraPlayer::block`: a block it can't have in time fades out from its last frame (64 frames) and counts the frames missed; the next block drops them from the ring (`ExtraOut::skip`), so the device stays in step with the main one. Test: `issue591_an_extra_output_keeps_in_step_after_a_missed_block`
- **Verified:** 2026-12-12: mutation: the extra output keeps the missed frames (`ExtraOut::skip` not called) → `issue591_an_extra_output_keeps_in_step_after_a_missed_block` fails (65 vs 129)

### 592. After a band count change while playing, automating an EQ copies it on the audio thread again (#352 back) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-09, commit `f51ebda9`: `Chain::take_built` keeps an outdated answer's effect as the spare only when it has the slot's shape (`same_shape`); another shape is handed back to be freed off the audio thread. Test: `issue592_an_outdated_answer_of_another_shape_is_not_kept`
- **Verified:** 2026-12-12: mutation: the `same_shape` check removed from `Chain::take_built` → `issue592_an_outdated_answer_of_another_shape_is_not_kept` fails

### 18. Monitored input piles up with no output stream (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `8617e7b0`: the input callback puts frames on the monitor ring through `Shared::push_monitor`, which drops the oldest past `MON_FRAMES` frames, so the ring stays bounded with no output taking from it. Test: `tests_review::item18_monitor_ring_stays_bounded_without_output`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 19. The input callback allocates on every buffer (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `8617e7b0`: the input callback's per-channel peaks are a `[f32; MAX_CHANNELS]` on the stack, as `build_extra_in` does. Test: none (no allocation; covered by the build and item 188's test)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 20. A loop shorter than one sample would hang the audio thread (hardening) (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a loop shorter than one sample (or the wrong way round) plays silence for the rest of the block instead of spinning the audio thread. Test: `tests_review::item20_a_loop_shorter_than_a_sample_does_not_hang`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 24. The multitrack render allocates on every block (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-07, commit `6557d8fc`: `render_mix` keeps its per-block lists (read-ahead, path delays, order, slots, signals) in the cache and refills them; live playback renders the tracks one after another with the cache's own chains and clip effects (no lists of references, no per-track map of clip chains); a bus's input is lent instead of copied; `max_lead` (asked every pre-roll block) works in kept lists; offline renders keep the parallel path. Test: `tests_review::item24_the_multitrack_render_allocates_nothing` (three tracks with clips, fades, volume automation, track racks, a clip effect, a bus and a send: 1 s warm-up, then 2 s under a counting allocator, 0 allocations, and the mix sounds)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 25. The delay-compensation read-ahead renders in one callback (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Was:** Fixed in part, see #296 (that one is fixed too)
- **Fixed:** 2026-12-06, commit `8617e7b0`: live playback feeds the read-ahead one block's worth per callback (`ChainCache::preroll_step`); the blocks before are silent and the position waits. Offline renders still feed it at once. Test: `tests_review::item25_preroll_is_spread_over_blocks`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 44. Clip effect chains keep the old rate after a rate change (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `8617e7b0`: `ChainCache::sync` clears the clip chains on a rate change too. Test: `tests_review::item44_clip_chains_follow_a_rate_change`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 51. Automation looked up by linear scan per sample (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #298 (that one is fixed too)
- **Fixed:** 2026-12-06, commit `8617e7b0`: `env_db` finds its keys by halving (`partition_point`), and the master automation gain is worked out once per frame for all channels. Test: `tests_review::item51_envelope_lookup_matches_the_walk`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 52. Dry delay keeps the old latency (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #294 (that one is fixed too)
- **Fixed:** 2026-12-06, commit `8617e7b0`: a part-wet slot's dry line takes the processor's current latency each block (drops the oldest when shorter, silence first when longer). Test: `dsp::denormal_tests::a_latency_change_keeps_dry_and_wet_in_step`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 53. F64 inputs are chosen but cannot be opened (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `8617e7b0`: `open_input` and `open_extra_inputs` open F64 inputs (`build_in::<f64>`, `build_extra_in::<f64>`), as `widest` and `at_rate` allow. Test: none (needs an F64 input device)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 57. The Multitrack callback allocates `part` every block (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `8617e7b0`: the Multitrack block buffer `part` is kept in `Shared` between callbacks. Test: `tests_review::item57_multitrack_part_buffer_is_kept`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 58. `par::map` drops a failed worker's results (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `par::map_min` waits for every worker and hands a worker's panic to the caller, as with one thread, instead of returning fewer results. Test: `tests_review::item58_a_failed_worker_is_not_a_shorter_result`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 59. Extra-device notes repeat and vanish (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `8617e7b0`: output and input notes are separate lists (`extra_out_note`, `extra_in_note`), each cleared when its side reopens; Preferences shows both (`Engine::extra_note`). Test: `tests_review::item59_device_notes_are_kept_per_side`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 60. `build_out` and a 0-channel config (hardening) (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: every device stream's channel count goes through `engine::device_channels`, never 0. Test: `tests_review::item60_zero_device_channels_count_as_one`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 61. `remap_channels` and empty audio (hardening) (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `remap_channels` of audio with no channels gives silence of the asked shape. Test: `tests_review::item61_remap_of_no_channels_is_silence`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 188. Extra-output, monitor and scope queues grow inside the callbacks (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #293 (that one is fixed too)
- **Fixed:** 2026-12-06, commit `8617e7b0`: the monitor ring gets its full room when monitoring is set (`Shared::set_monitors`, interface thread), an extra output's ring is made at `extra_cap` frames, and both and the scope drop old values before taking new ones (`push_scope`), so no callback grows them. Test: `tests_review::item188_audio_queues_never_grow_in_the_callbacks`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 189. Recording chunks page-fault inside the input callback (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: new chunks have every page written once before they are handed in (`RecBuf::chunk`). Test: none (page faults)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 270. The recording helper thread: unchecked spawn, old helpers live on (Low)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: the helper is started with `thread::Builder` (no thread: the interface's top-up still fills the pool) and ends when its take number (`Shared::rec_take`) changes. Test: none (needs a real device)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 293. Monitor queue still grows inside the input callback (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the monitor ring's room is made where the input opens (`Shared::reserve_monitor`, main and extra inputs) as well as when monitoring is set. Test: `tests_review::item293_monitor_room_follows_the_input`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 294. Part-wet dry delay allocates inside the audio callback (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the rack's and the slots' dry lines are sized on the interface thread with room for one more frame (`Chain::prepare_dry`), and the callback takes out before it puts in; a latency change pads or trims in place. Test: `tests_review::item304_294_the_rack_dry_line_is_ready_and_never_stale` (allocation-counting)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 296. Scrub jumps restart the pre-roll badly (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a scrub jump starts the pre-roll from the beginning (`ChainCache::reprime`), and scrubbing plays its grains without a pre-roll. Test: `tests_review::item296_a_jump_feeds_the_whole_new_range`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 298. A replaced automation lane can skip its value (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: each chain keeps which lanes its last values belong to (`auto_key`, a hash of slot, effect and path); another list of lanes starts afresh. Test: `tests_review::item298_a_replaced_lane_is_applied`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 309. Loop read-ahead uses automation from past the loop end (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: effect lanes and rack options are read at the wrapped time on a loop, as the clips' audio is. Test: `tests_review::item309_loop_read_ahead_takes_lanes_from_the_loop_start` (fails with the fix reverted)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 310. Stale effect builds are applied (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: each build carries its instance, rate and request number (`BuildTag`); a chain takes only the answer to its latest request at its own rate, and any change made on the interface outdates the requests before it. Test: `tests_review::item310_stale_builds_are_not_taken`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 315. A stale comment on the output callback's lock wait (Low)

- **Found:** 2026-12-07, branch `fix/review-items-5` (verifying item 303)
- **Fixed:** 2026-12-07, commit `6557d8fc`: the output callback's comment says three quarters of the buffer (`block_wait`), one note for items 2, 303 and 315. Test: none (comment only; read)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 375. If the input probe thread can't start, the input count stays at 2 for the session (Low)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-12, commit `614d5152`: `probe_input_channels` waits on a probe only when its thread started; `take_probe_answer` drops a probe that ended without an answer, so it is asked again, up to three times (`note_probe_failed`), then two inputs are assumed; choosing another input resets the count. Test: `engine::multichannel_tests::issue375_a_probe_without_an_answer_is_asked_again`
- **Verified:** 2026-12-12: mutation: a probe without an answer gives up at once (2 inputs) → `issue375_a_probe_without_an_answer_is_asked_again` fails

### 488. A panic in one worker of a parallel export is dropped, and the export reports success (Low)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-12, commit `614d5152`: The parallel render hands each part through a slot: a worker's panic is resumed in the caller after all are joined (the export thread ends and the export says it failed), and a part whose thread is refused is rendered on the calling thread. Test: `issue488_a_worker_panic_in_a_parallel_render_reaches_the_caller`
- **Verified:** 2026-12-12: mutation: a worker's panic dropped in the join loop → `issue488_a_worker_panic_in_a_parallel_render_reaches_the_caller` fails ("the export sees the failure")

### 594. Building waveform peaks can still crash when no thread can start (#369 in part) (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, commit `614d5152`: `par::map_min` starts its parts with `par::spawn_scoped` and works on any refused part on the calling thread; tests can refuse a thread's starts (`par::refuse_threads`). Test: `par::tests::issue594_map_works_when_no_thread_starts` (the #369 test still does not count threads)
- **Verified:** 2026-12-12: mutation: a refused part dropped in `par::map_min` → `par::tests::issue594_map_works_when_no_thread_starts` fails (empty result)


### 647. Long or multichannel files never read their peak cache back, so every open rebuilds and rewrites it (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-15, 0.36.2: `peakcache::cacheable` keeps out of the cache an overview whose finest level craft's reader can't read back in one go (over `MAX_READ_BYTES`) or with more than 256 channels; such audio gets the parallel `Peaks::build` and nothing is written. The cache file is read through a `BufReader`, not `fs::read`. Test: `issue647_only_readable_overviews_are_cached`
- **Verified:** 2026-12-15: mutation: `cacheable` without the size and channel limits → the test fails

### 368. Extra output devices still wait on the engine lock without a limit (Medium)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-09, commit `44676c6f`: The extra output's callback waits `block_wait(frames, rate)` with `lock_within` and writes silence for a block it can't have (with flush-to-zero on), like the main output.. Test: By reading: the callback uses the same bounded wait as the main output, whose behaviour is covered by `item303_a_short_hold_still_renders_the_block`.
- **Verified:** 2026-12-16: code review: `ExtraPlayer::block` waits with `lock_within(shared, block_wait(..))` like the main output and fades to silence for a block it can't have; its rest, #591, is in FIXED.md

### 487. With a track on a hardware output pair, every pre-roll block allocates on the audio thread (Medium)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `preroll_step` swaps in the cache's own kept `pre_direct` buffers for the real direct ones (direct routing and in-place rebuilds stay on), so a pre-roll block reuses them instead of sizing new ones.. Test: `issue487_preroll_with_direct_outputs_allocates_nothing`
- **Verified:** 2026-12-16: mutation: the pre-roll without its own direct buffers → `issue487_preroll_with_direct_outputs_allocates_nothing` fails; its rest, #640, is in FIXED.md

### 661. Drawing a long multi-part overview walks every part twice per pixel column (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-17, 0.36.9: the parts' coverage is worked out once when they are put together (`Peaks::extent`, kept in `covers`), and `range` starts at the first part that reaches the range (`partition_point`) and stops at its end. Test: the overview tests (`issue369_long_peaks_are_built_in_order`, `issue651_more_than_256_channels_get_an_overview`) pass on the new walk
- **Verified:** 2026-12-17: code review: `fits` is a comparison, the walk starts with `partition_point` and breaks at the range's end; correctness by the overview tests

### 662. At extreme zoom-out a transient also draws in the neighbouring pixel column (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-17, 0.36.9: `Peaks::range` uses a level only when its buckets are at most a sixteenth of the range or 16,384 frames (the old overview's largest). Test: `issue662_a_transient_stays_in_its_own_column`
- **Verified:** 2026-12-17: mutation: the cap removed → the test fails

### 651. A file with more than 256 channels gets no overview, and every repaint reads every sample (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-15, 0.36.2: `Peaks` holds parts by time and by channel group of up to 256 channels (`PeakPart { start, ch0, levels }`); `range` reads a channel from its group. Test: `issue651_more_than_256_channels_get_an_overview` (300 channels, both `build` and `build_whole`)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: one overview part of every channel (no channel groups) → the test fails

### 352. Live automation of effects that hold lists still copies them on the audio thread (Medium)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-20, 0.36.26: its rest is done: #592 (in FIXED.md) and #593 (above). Tests: `issue352_waiting_rebuild_requests_copy_nothing`, `issue593_a_lost_rebuild_answer_is_asked_again`
- **Fixed:** 2026-12-09, commit `44676c6f`: `request_rebuild` sends nothing while a list effect's build is out and its spare is away (asked again next block); `take_built` keeps an outdated answer's effect as the slot's spare.. Test: `issue352_waiting_rebuild_requests_copy_nothing`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #592 (FIXED.md) and #593 (proven today)

### 483. On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end (Low)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-20, 0.36.21: `render_mix`'s fader loop reads the track's volume and pan (`t.gains`), its volume automation and its Mute lane at the loop-wrapped time, as the audio and the effect lanes are. Test: `issue483_loop_read_ahead_takes_mute_and_fader_from_the_loop_start` (a latent effect on the Master, a Mute lane and a volume drop from the loop's end, three passes of the loop through `render_mix`)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the fader, pan and Mute read-ahead's loop wrap removed → the test fails

### 593. A lost rebuild answer can freeze a list effect's automation (to confirm) (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-20, 0.36.26: a list effect's rebuild that has waited 64 blocks for its answer (lost from the queue) is asked again, with one copy of the effect; before that it waits copying nothing, as #352 has it. Test: `issue593_a_lost_rebuild_answer_is_asked_again` (through `Chain::request_rebuild`, which the mix calls every block)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the re-ask removed (the request waits forever) → the test fails

### 663. An infinite sample vanishes from the zoomed-out waveform (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-20, 0.36.22: an overview notes each channel's non-finite samples (frame and value, at most 4,096 a channel) when it is built and when it is read from the media cache, and `Peaks::range` adds those in its span: an infinity at its sign's full scale, a NaN both ways. Test: `peakcache::issue663_a_non_finite_sample_shows_zoomed_out` (whole-file range of a built and of a cached overview)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `range` ignoring the non-finite list, and separately the cache's `mark_non_finite` removed → the test fails

### 653. The peak cache can pair an old waveform with a file rewritten while it was opening (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-21, 0.36.43: the import and relink workers take the file's stamp (size, last change) before decoding, and `peakcache::peaks_for_since` saves the overview only if the stamp is unchanged after the decode and build. Test: `peakcache::issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` (a same-length rewrite between the stamp and the save: nothing saved; an untouched file: saved)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the overview saved whatever the file's stamp → the test fails

### 660. After an edit, files up to about three minutes rebuild their overview on one thread on the window thread (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-21, 0.36.46: `Peaks::build` decides by samples (frames x channels), not frames, and gives a wider file proportionally shorter parts (at least `PEAK_MIN_PART`), so an 8-channel 2:50 file is built in about 16 parts on the cores instead of one pass on one thread. The rebuild after an edit still starts on the window's thread (it waits for the parts): built in the background, the waveform would meanwhile be drawn from the raw samples, which is slower than the build for a long file. Test: `issue660_a_wide_files_overview_is_built_in_parts` (an 8-channel file under the old frame limit: built in parts, and every range read matches the samples)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the frames-only threshold back → the test fails

### 749. #593's re-ask counts calls, not time, copies the effect on the audio thread, and can freeze a moving list effect's automation (Medium)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 1); brought in by #593's fix (0.36.26)
- **Fixed:** 2026-12-20, 0.36.29: a list effect's rebuild waits for its answer by time (`LOST_AFTER`, 500 ms), not by calls; a request made again after that carries a reserve copy made on the interface thread (`fill_spares`), so nothing is copied on the audio thread; and the answer to the request a newer one replaced is still taken (unless the newer one's came first), so a moving lane no longer freezes the effect. Tests: `issue749_a_late_rebuild_answer_is_taken_and_nothing_is_copied`, `issue593_a_lost_rebuild_answer_is_asked_again` (rewritten for time, keeping its checks: first request out, asked again after a while and not never, answers freed; now also no allocation per call)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the time limit set to 0, and separately the reserve copy thrown away (a copy on the audio thread) → the test fails
### 796. With several input devices at small buffers, a block is lost when their callbacks wait on each other for the engine lock (Medium)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.37.1: each input device's callback has a ring of its own (`InputState`, made with the stream: half a second, at most 16 MB): a block that finds the engine's lock held (another device's callback, the render, the interface) is kept there in order and goes into the take, before the next block, by the next callback that has the lock; only what finds no room in the ring is owed as silence, as before (src/engine.rs `lock_for_input`). Tests: `an_input_block_never_waits_long_and_the_take_keeps_its_timing` (a block that missed the lock is kept, not owed) and `blocks_missed_before_record_never_start_the_take_with_silence` (with the ring small and large), src/engine.rs; `stress::tests::part_a_short` (a hold within the ring loses nothing). Stress re-run (2026-12-22): A3 three devices at 64-frame buffers: device 0 all 1,920,000 frames exact, no overrun (in 0.37.0 a block was lost about once in four takes); A2 the interface holding the lock 205 ms (within the ring): 122,880,000 samples bit-exact; past the ring (783 ms) the loss is silent in place and reported, as before.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `6be3a6ef`: mutation at the call site: the ring path off in `lock_for_input` (src/engine.rs:1069) fails `an_input_block_never_waits_long_and_the_take_keeps_its_timing` ("kept, not owed") and `stress::tests::part_a_short` ("a short hold costs nothing")

### 797. Extra input devices drift against the main one: their clocks are not followed, only cut or padded at the end (Low)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.37.1: each input device's frame count is fitted against the time its blocks arrive (`ClockFit` in `RecBuf`, noted in `lock_for_input` when the lock is had: Welford sums, nothing stored or allocated; of each 0.1 s of blocks only the least late one counts, since a block can arrive late but never early). At Stop `follow_clocks` takes each extra device's rate against the main device's (the ratio of the fits) and, when its drift over the take is clear of the fit's scatter and more than 2 frames, resamples its channels to the main clock (4-point Catmull-Rom, src/engine.rs). The stress test's simulated devices now pace each block from the exact rate (a period rounded to whole nanoseconds ran them 1-2 ppm off their stated clock). Tests: `a_device_clock_fit_ignores_late_blocks` (src/engine.rs: 10 s at +100 ppm with a burst of late blocks: within 0.05 ppm) and `stress::tests::part_a_short` (a device 5000 ppm fast: every sample within a sample of its own time, the end too). Stress re-run: A3 at +100 / -100 ppm for 10 s: all 30,715,760 and 30,715,728 samples of the extra devices within a sample of their own time, 0 frames off at the end (it was 192 frames, 360 ms an hour).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `6be3a6ef`: both parts by mutation: the `follow_clocks` call removed (engine.rs:2827) fails `part_a_short` ("followed", the end 240 frames off); every block fitted without the window (`ClockFit::block`) fails `a_device_clock_fit_ignores_late_blocks`

### 798. Near the memory limit a take turns into silence with no warning until Stop, and the join at Stop asks for memory unchecked (Low)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.37.1: while recording, the status bar shows how long the free memory still lets the take go on ("12 minutes left (memory)", asked once a second: free memory less 256 MB and the join's one channel, at the take's channels and rate); at 5 minutes left the person is told once; below 15 seconds, or when the take's chunks can't be had at all, the take stops and is kept, with a message (src/app.rs `watch_recording_memory`, src/layout.rs). At Stop `RecBuf::take` asks for each channel's memory with `try_reserve_exact` and gives the take back unjoined when it fails (`Unjoined`); the app then writes it from its chunks to the recordings folder as a 32-bit float WAV (RF64 past 4 GB) and says where (src/engine.rs, src/app.rs `keep_unjoined_take`). Tests: `issue798_a_take_near_the_memory_limit_is_warned_then_stopped_and_kept` and `issue798_a_take_too_large_to_join_is_saved_to_a_file` (src/tests_review.rs; free memory and a refused join set per thread). Stress re-run: A4 64 channels at 192 kHz, 2.76 GB a minute, about 13 minutes with 38.4 GB free; the row is now information (the warning, the stop and the checked join are in place).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `6be3a6ef`: both parts by mutation: the memory watch call removed (app.rs:4894) fails at "the minutes left are known"; `finish_recording` back on the unchecked `stop_recording()` fails at "the person is told where the take went"; the real `try_reserve_exact` refusal in `RecBuf::take` by a read (the test reaches it through its hook)

### 783. #766's stamp hashes only the file's first and last 64 KB, so a same-length rewrite of the middle within one time tick still saves the old overview (Low)

- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #766
- **Fixed:** 0.38.1: `peakcache::stamp` fingerprints a file up to 64 MB whole, and a larger one by 256 blocks of 64 KB spread evenly from its first byte to its last (16 MB read, any same-length rewrite longer than the blocks' spacing changes it: 4 MB in a 1 GB file), instead of its first and last 64 KB (src/peakcache.rs, `stamp_with`). Tests: `issue653_a_file_rewritten_while_it_opened_keeps_no_old_overview` gained a case where only the middle of a 60 s take is rewritten at the same length and change time (nothing is saved), and `issue783_spread_blocks_see_a_rewrite_of_the_middle` (a 40 MB file stamped by spread blocks: 1 MB in its middle changed, the stamp changes; read twice, the same).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: both parts by mutation: the whole-file branch reading only the first and last 64 KB (peakcache.rs:349) fails `issue653_a_file_rewritten…` ("nothing is saved for the file whose middle was rewritten"); the spread loop cut to k in [0,255] (:352) fails `issue783_spread_blocks…`

### 766. #653's stamp (size, modification time) misses a same-size rewrite within one time tick (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1)
- **Fixed:** 0.38.1: the rest is #783 (fixed in the same version): the stamp now reads the whole file (or blocks spread through a large one), not only its ends.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: its rest, #783, proven (see #783)

### 806. The allocation count misses #799's pool workers, and each worker grows its scratch buffers during playback (Medium)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Fixed:** 0.38.2: the live pool's workers mark themselves as doing the audio thread's work (`alloc_count::mark_audio_worker`; their allocations add up in `alloc_count::audio_workers`), and each worker makes its scratch buffers (2 channels x 8,192 frames, `Scratch::with_room`) before it counts and before `LivePool::new` returns (it waits for every worker to be ready, on the interface thread), so nothing grows in the middle of playback (src/alloc_count.rs, src/session.rs). The stress test's B2 adds the workers' allocations to the audio thread's ("on the audio thread and its track workers"). Test: `issue806_the_pools_workers_allocate_nothing_while_playing` (src/tests_review.rs: 16 tracks whose clips render on their own (a pan envelope) through part-wet racks; the first block without the pool makes the tracks' buffers; then neither the audio thread nor any worker allocates).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: worker scratch back to `Scratch::default()` (session.rs:3219) fails `issue806_…` ((0, 90) vs (0, 0)); the worker marking (:3220) shown with it; the ready-wait by a read (and see #822)

### 809. #800's one-request-out rule and Phase Correction's retune have no test that fails without them (Low)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #800
- **Fixed:** 0.38.2: tests for #800's two parts (no code change): `issue809_a_moving_lane_has_one_rebuild_request_out` (the builder held, a lane moving for 20 blocks: one request sent, not one per block) and `issue809_phase_correction_keeps_what_it_learned_through_a_rebuild` (Automatic Phase Correction learns a 20-sample lag between the channels; a rebuild answer for a range within the same samples is taken: the channels stay lined up; replaced, it starts over with them 0.17 apart) (src/tests_review.rs; builder counters `dsp::builder_counts`, tests only).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: both parts by mutation: the one-request-out rule off (dsp.rs:5296) fails (20 requests, 1 expected); Phase Correction's `retune` returning false (fx3.rs:938) fails at "the channels stay lined up after the rebuild"

### 800. Two effects allocate on the audio thread: the FFT Filter while its lane moves, and Automatic Phase Correction always (Medium)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.38.2: the rest is #809 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: its rest, #809, proven (see #809)

### 820. A panic while a pool worker renders a track freezes the whole app: the audio callback waits on it forever with the engine lock held (High)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #799
- **Fixed:** 0.38.3: a pool worker leaves a block's count through a guard (`BusyGuard`, its `Drop` lowers `busy`), so a worker that fails anywhere in its claims still lets the block go; each track's render on a worker or the audio thread runs inside `catch_unwind` (`render_guarded`): a failing track plays silent (its signal slot stays empty) and the console says so once per pool ("A track failed to render ..."). The audio thread's other waits were read: the callbacks take the engine with `lock_within`, `take_built` uses `try_lock`, `drop_later` `try_send`, and the pool's wait now has a deadline (#821); the blocking engine locks are on the recording helper and interface threads (src/session.rs). Test: `issue820_a_failing_track_on_the_pool_never_freezes_playback` (src/tests_review.rs): a test switch makes a track's render panic on five blocks: each block returns with the other tracks sounding and one console line; a worker made to panic outside a track's render leaves the pool free and later blocks play.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: `catch_unwind` in `render_guarded` (session.rs:3400) taken out fails `issue820_…` ("said once: 0 vs 1"); `BusyGuard` taken out (busy lowered after the claims, as before) hangs it (killed at 120 s). The repeated panic message per block: #833

### 822. Adding a track during playback can drop blocks: #806's pool waits for its workers while the engine lock is held (Medium)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #806
- **Fixed:** 0.38.3: making the pool no longer waits for its workers: each worker makes its scratch (`Scratch::with_room`) before its claim loop, and one not ready yet claims nothing, so the audio thread renders those tracks (`LivePool::new`, src/session.rs). Test: `issue822_making_the_pool_waits_for_no_worker` (src/tests_review.rs): with a test delay of 300 ms on each worker's start, `sync` returns in under 150 ms and the first block renders every track.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: the ready-wait put back in `LivePool::new` makes `sync` take 302 ms and fails `issue822_…` (150 ms bound)

### 824. Exiting pool workers still count as audio workers, so their frees after a pool is dropped make the allocation checks flaky (Low)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #806
- **Fixed:** 0.38.3: a pool worker unmarks itself as an audio worker (`alloc_count::unmark_audio_worker`) as soon as it sees `quit`, before its buffers and chains are freed (`LivePool::work`, src/session.rs, src/alloc_count.rs). Test: `issue824_a_dropped_pools_workers_count_no_more` (src/tests_review.rs): the audio-worker count is the same 150 ms after a pool is dropped.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: `unmark_audio_worker()` removed (session.rs:3357) fails `issue824_…` (160 counted against 24)

### 814. #781's top-up of the multitrack chains (tracks, master, clips) has no test that fails without it (Low)

- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #781
- **Fixed:** 0.38.3: the rest is #825 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: this run edited its test: the track loop (session.rs:2485), the Master (2487) and the engine call (engine.rs:1917) each removed fail `issue814_…`; the clip chains through #825

### 781. A lost rebuild answer and its reserve copy are lost together, and the list effect's automation freezes again (Medium)

- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 1); the rest of #765
- **Fixed:** 0.38.3: the rest is #825 (with #814) (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: its last part, the clip chains, proven through #825; the parts proven earlier still pass

### 765. From the second lost rebuild answer on, a list effect's automation freezes again (the reserve copy is never refilled) (Medium)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 1); brought in by #749's fix (0.36.29), the #593 freeze back
- **Fixed:** 0.38.3: the rest is #825 (with #781 and #814) (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: proven through #781, #814 and #825; its test passes

### 830. A late pool block during the pre-roll leaves the playing `Mix` unheld: an edit then frees it while a worker still reads it (Medium)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.4: every part of the plan. A pre-roll block the workers make late holds the playing mix (`held_mix`) as the main loop does, and its late and failed counts are taken (src/engine.rs); `preroll_step` returns at once, reading nothing (the chains' latencies included), while late workers are busy, and counts a chunk as fed only when it was rendered (a late chunk is fed again; src/session.rs); every replacement of what plays goes through `Shared::set_source`, which waits for late workers first and, past the wait's limit (#832), keeps the old mix alive for them (app.rs: the new mix and both file swaps; dialogs.rs: the four previews; engine.rs: the reset). Tests: `issue830_a_late_preroll_block_holds_the_mix_and_feeds_nothing` (with `hold_workers(60)` on a 16-track session with Automatic Pitch Correction: the late pre-roll block holds the mix and leaves `pre_done`; the next block feeds and reads nothing; with `source` replaced directly a `Weak` to the old mix stays alive until the workers finish, then it goes) and `issue830_replacing_the_source_waits_for_late_workers` (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: the pre-roll hold removed (engine.rs:632) crashes the test with an access violation (the use-after-free itself); the late chunk counted as fed fails at "not counted as fed"; `preroll_step`'s top guard removed (session.rs:2466) fails at "nothing of theirs is read"; `set_source` without its settle fails at "set_source waited". Every non-test replacement of `source` goes through `set_source` (grep). A stale `held_mix` after a given-up settle: #841

### 832. The interface's every-frame reserve top-up waits for late workers with the engine lock held, with no time limit (Low)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.4: the frame's reserve top-up does nothing while late workers are busy (no wait under the engine's lock) and fills the reserves on the first frame after; `LivePool::settle` waits at most `SETTLE_LIMIT` (1 s) and says whether the workers finished; `ChainCache::settle`, `sync` and `flush` give up past it (the block stays pending, the mix held), `Shared::sync_mix_chains` then owes the sync and `Shared::top_up` (each playing frame) makes it once the workers are done; `live_chain` hands out no chain and `flush_outside` skips the flush; a cache dropped with workers still running leaves (never frees) its chains, block buffers, lists and held mix (`ChainCache`'s `Drop`; src/session.rs, src/engine.rs). Tests: `issue832_the_frames_top_up_never_waits_for_late_workers`, `issue832_a_worker_that_does_not_return_freezes_nothing` (a worker held 2.5 s: `sync` and `settle` give up after about a second, the sync is owed and made after) and `issue832_a_cache_dropped_under_a_late_worker_leaves_its_lists` (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: the top-up waiting again, no `SETTLE_LIMIT` (sync took 2.5 s), no retry in `top_up`, and `Drop` freeing its lists (segfault) each fail. The forget-leak is bounded (only a rate change or shutdown during a stall over 1 s). The owed-sync retry still waits 1 s a frame: #838

### 833. A track that fails on every block runs the panic message and the console lock on the audio thread each block (Low)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.4: a track whose render fails is flagged (`PoolInner::failed`, per track) and not tried again until the next `sync` (silence meanwhile); the failure is counted (`take_failed`, `Shared::failed_tracks`) and the interface says it in the console once a playback (`App::watch_failed_tracks`; the count starts again at Play), never the audio thread; one panic hook, set by the first pool, prints nothing on threads marked as audio workers and passes the rest on (`quiet_worker_panics`); the mark is a guard (`alloc_count::AudioWorkerMark`) whose `Drop` unmarks, also when a worker fails (src/session.rs, src/alloc_count.rs, src/engine.rs, src/app.rs). Tests: `issue833_a_track_failing_every_block_is_tried_once` (50 blocks: tried once, 0 allocations on the audio thread or a worker after the first, one failure counted, silent, tried again after a sync), `issue833_the_engine_counts_a_failed_track_once`, `issue833_a_worker_that_fails_prints_nothing_and_is_unmarked` and `issue833_a_failed_track_is_told_once_a_playback` (src/tests_review.rs); #820's test now checks the count instead of the console.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: the failed flag, the engine count, the hook, the mark's `Drop`, `clear_failed`, `watch_failed_tracks` and the reset at Play each fail their test when undone; the hook is installed once and passes non-worker panics on (by read)

### 834. #823's first part: the late-block deadline is measured from after the engine lock, not from the callback's start (Low)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.4: the output callback takes the clock as its first line and passes it in (`Shared::render_from`; `render` keeps taking the clock for the other callers), so the pool's deadline counts from the callback's start, before the wait for the engine's lock (src/engine.rs). Test: `issue834_the_deadline_counts_from_the_callbacks_start` (a 4096-frame block begun 60% of its time ago, workers held 300 ms: cut off within 80% of a block, src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: `render_from`'s start (engine.rs:443) undone fails the test; the closure call site (engine.rs:2297/2322) by read

### 823. Late blocks are measured from the wrong start, never reset, logged every frame under overload, and the engine link has no test (Low)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #807
- **Fixed:** 0.38.4: the rest is #834 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: its last part, #834, proven

### 821. #807: the audio callback still waits without bound on a late pool worker, so one late worker drops the whole output (Medium)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #807
- **Fixed:** 0.38.4: the rest is #831 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: its tests (#831 part 2) proven: each guard (the `render_mix` pending guard, `top_up_reserves`, `flush`, `ChainCache::drop`, `live_chain`, `flush_outside`, the main-loop `held_mix`) removed fails its test; the deadline's worst case measured at 1.06-1.21 of a block. Linux priority: #831, #837; small buffers: #839

### 838. During a worker stall over 1 s the interface still freezes: the owed-sync retry waits a second every frame, and Play or a seek is lost (Medium)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: one test decides whether late workers are busy (`ChainCache::workers_busy`), and nothing on the interface waits for them any more: `ChainCache::free` (busy: false; else the late block is over) opens `sync`, `flush`, the frame's reserve top-up, `live_chain` and `flush_outside`; a sync or flush kept off is owed and made by `Shared::catch_up_owed` on the first frame after the workers finish, each frame whether playing or not (src/session.rs, src/engine.rs, src/app.rs). `flush_outside` always runs its `after` (the new position, Play), skipping only the flush while the workers are busy. Only a cache going away still waits (`settle`, 1 s; at exit without a limit, #843). Tests: `issue832_a_worker_that_does_not_return_freezes_nothing` (a sync owed at once and the top-up back at once with a worker held 2.5 s; the sync made after) and `issue831_the_engine_waits_for_late_workers_before_handing_out_chains` (no chain and no flush while busy, waiting for none; `after` sets the position at once; the owed flush made once they finish) (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `f8b3142e`: four undos each fail their test: `after()` dropped from `flush_outside`'s busy path, `sync` waiting again (a worker held 1.3 s), the owed flush off, `live_chain` waiting again; `workers_busy()` is the one place that decides. A seek during a stall: #847

### 839. Small device buffers: #821's deadline turns worker jitter into sure silent blocks that the device's queue would have absorbed (Medium)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: the pool's deadline is the time the device has: the output callback reads cpal's timestamp (playback minus callback, `device_lead`) and passes it through `Shared::render_from`, and `pool_budget` gives 90% of it, never less than the block; without it two blocks, at least `NO_LEAD_FLOOR` (src/session.rs, src/engine.rs). The output callback is now built by `output_callback` so a test can run it. Two differences from the plan: the floor without a lead is 20 ms, not 2 ms (drivers give the timestamp; renders outside a callback, the tests' among them, don't, and a 2 ms cut silenced a block on CI); and the extra 25% wait in `render_mix`'s pending guard is not done, as the person asked for no new waits on the audio thread. The special deadline d0637bef gave `delay_lines_are_sample_exact` is removed and the test passes. Tests: `issue839_the_deadline_is_the_time_the_device_has` (with a three-block lead, workers held 1.5 blocks make no block silent; held 4 blocks the block is silent and counted) and `issue839_the_callback_counts_from_its_start_with_the_device_lead` (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `f8b3142e`: `render_from` ignoring the lead and `device_lead` returning None each fail; the special deadline from d0637bef is gone and `delay_lines_are_sample_exact` passes; the no-lead floor is never shorter than the block. The lead is not clamped: #846

### 840. At small buffers a latent chain's live pre-roll can stay silent forever: Play never starts (Medium)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: a pre-roll chunk's workers have the chunk's own time (`block_time` raised to the chunk's length for its render: its sound is not played); a chunk that goes late is counted as fed (its workers finish it; the tracks on the audio thread skip it), so no chain is fed twice and the pre-roll always moves on; two late chunks in a row end it and playback starts (`preroll_late`, src/session.rs). Differs from the plan in one point: the non-pooled tracks are not fed the late chunk afterwards (that needs a second, partial render of an abandoned block while its lists are still the workers'); they miss that one chunk of read-ahead, only after an overload. Tests: `issue840_tiny_callbacks_still_preroll` (64-frame callbacks, workers held 2 ms: playing within 50 callbacks, each chunk fed once, `PREROLL_CHUNKS`) and `issue840_two_late_chunks_end_the_preroll`; #830's test now expects a late chunk fed once (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `f8b3142e`: the chunk's own time, the two-late rule and counting a late chunk each fail their test when undone; a late chunk skipped by the plain tracks gives no lasting offset (reads go by position), a one-time lag of up to 256 frames after an overload only

### 845. #841 brought back the use-after-free: a source change during a worker stall frees the mix the late workers still read (High)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Fixed:** 0.38.6: `ChainCache::hold_mix` only ever adds a hold (`if held_mix.is_none()`): the mix held is the one the late workers read, and it goes only through `free`, once they are found finished, before any new block. `Shared::set_source` is gone: it only assigned the field, since the late block already holds the mix (callers set `source`) (src/session.rs, src/engine.rs). Test: `issue845_a_source_change_during_a_stall_keeps_the_mix_the_workers_read` (a late block on A, a source change and a silent block, then a second change in the same stall: A lives on while the workers are busy, and goes once they finish).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: the 0.38.5 replace path put back in `hold_mix` (session.rs:2609-2613) crashes `issue845` with STATUS_ACCESS_VIOLATION; by read, `held_mix` is set only while `pending` is, and `free()` clears both, so the first hold in a stall is always the mix the workers read; no allocation or lock added on the audio thread

### 841. A stale `held_mix` can leave a newer mix unheld, so #830's use-after-free can still happen after two stalls (Low)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: `ChainCache::hold_mix` holds the mix the late workers read, replacing a different one held before (an earlier late block's, whose workers had finished), which goes to the dropper (`dsp::drop_mix_later`, a new `Dropped::Mix`); `free` lets the held mix go (to the dropper) as soon as the workers are found finished, on the audio thread or the interface; `set_source` holds the old mix while they are busy (src/session.rs, src/engine.rs, src/dsp.rs). Test: `issue841_the_held_mix_is_the_one_the_late_workers_read` (A held; replaced by B; B's late block holds B; A is let go; the hold ends with the block after the workers finish) (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: its rest, #845, proven; removing `self.retired.extend(self.held_mix.take())` in `free` (session.rs:2594) fails `issue841` ("B's late block holds B")

### 846. The device lead from cpal's timestamps is not clamped: a stalled worker can hold the callback, and the engine lock, for seconds (Medium)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Fixed:** 0.38.6: `pool_budget` trusts the device's lead up to `MAX_LEAD_BUDGET` (50 ms) or four blocks if those are longer, never less than the block (the floor applied last, so the bounds can't cross). A negative lead is already none (`checked_duration_since`), and a `Duration` has no non-finite value (src/session.rs). `workers_busy()` stays the one place that decides; no wait was added on the audio thread. Test: `issue846_the_device_lead_is_bounded` (64, 1024 and 8192 frames, leads of 0, a block, 2 s, 10 s and `Duration::MAX`).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: removing the `.min(MAX_LEAD_BUDGET.max(4.0 * block))` clamp (session.rs:2323) fails `issue846` (a 2 s lead gave 1.8 s); `pool_budget` is the only path from the lead to the deadline, and the clamp also removes an overflow at `start + Duration` with a huge lead

### 847. A seek or Play-from during a worker stall plays the new position through the old effect tails, then the owed flush cuts in and pre-rolls again (Medium)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Fixed:** 0.38.6: while a flush is owed (`flush_owed`: a seek or Play-from while the workers were late), `Shared::render_from` outputs silence and leaves the position where the seek put it (meters fall back, input monitoring goes on: `idle_block`, shared with the stopped path; held time is counted while recording). `catch_up_owed` makes the flush once the workers are free, and playback then starts with a normal pre-roll. No wait on the audio thread; `workers_busy()` still decides (src/engine.rs). Test: `issue847_a_seek_during_a_stall_waits_for_its_flush` (40 blocks of tails, a late block, a seek to 1 s: the blocks before the flush are silent and the position stays; after `catch_up_owed` the output matches a fresh render from 1 s within 1e-6).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: removing the `flush_owed` silence block (engine.rs:508) fails `issue847` on the position; the test misses the window after the workers finish and before `catch_up_owed` (#854)

### 850. Linux: #844's SIGXCPU demotion is always refused (EPERM) and its 30 s pause never ends, so an overrun still gets the app killed (High)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Fixed:** 0.38.7: (1) a demotion asks for `SCHED_OTHER | SCHED_RESET_ON_FORK` (`DEMOTED_POLICY`, checked against libc's values at compile time on Linux), in the SIGXCPU handler and after a grant that doesn't stand (`demote`); its return value is checked, and a refused demotion (not a thread that had ended) stops rtkit requests for the session, since real-time without a working demotion ends in SIGKILL. (2) `START` is at module scope and started by `may_ask` with `get_or_init`, the first step of `make_realtime`, before rtkit is reached and the handler installed; the handler only reads it. Where the plan said `connect()`: `may_ask` runs before `connect` on every path and is what the tests can call, so the start is proven by a test. (3) `make_realtime` reads `DEMOTED_AT` before asking and, after the grant, demotes this thread and returns None when a SIGXCPU came meanwhile or the soft limit is above half the hard one (`grant_stands`). (4) the rest test also counts the time slept (`RESTED_US`, at least 100 µs a rest). (5) the 50 µs park rule is `Rest::parked`, with a test. The rules (`clock`, `recent`, `may_ask_at`, `grant_stands`, `DEMOTED_POLICY`, `rttime_limits`, moved from session.rs) are built in the tests on every system; the D-Bus and signal code stays Linux only (src/rtkit.rs, src/main.rs, src/session.rs). Tests: `issue850_the_clock_runs_once_asked`, `issue850_the_pause_after_a_refusal_ends`, `issue850_the_demotion_keeps_reset_on_fork`, `issue850_a_grant_during_a_sigxcpu_does_not_stand`, `issue850_only_a_park_that_slept_counts_as_a_rest`, the stronger `issue844_a_worker_rests_inside_a_long_block`, and #844's limit test moved to rtkit.rs.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: plain SCHED_OTHER as the demotion policy (rtkit.rs:73) fails its unit test, and by the kernel's `_sched_setscheduler` the kept reset-on-fork bit is no longer refused; `get_or_init` removed (rtkit.rs:57), the pause never ending (:45), the refused-demotion rule dropped (:51) and both halves of `grant_stands` (:65) each fail their test; the rest test fails with the sleep removed (session.rs:3639). The 50 µs rule is proven in `Rest::parked`; its call site (session.rs:3607) by read only (#857). Linux wiring by read

### 844. Linux: after one SIGXCPU the real-time time limit is gone, so the next overrun gets the app killed again (#837's rest) (High)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Fixed:** 0.38.6: rtkit's `RTTimeUSecMax` is kept with its proxy and `RLIMIT_RTTIME` is set again before every `MakeThreadRealtime` (`session::rttime_limits`: the hard limit at most rtkit's, the soft one at half of it, so a soft limit a SIGXCPU raised past the hard one comes back). The SIGXCPU handler demotes the thread it hit and every registered worker, notes the time, and keeps `errno`; after a refusal or a demotion no worker asks rtkit for 30 s, then they ask again (the permanent `REFUSED` is gone). At most 4 workers of a pool ask rtkit (`RTKIT_PER_POOL`). The D-Bus connection gives up a call after 500 ms. A park counts as a rest only when it slept at least 50 µs (`Rest::PARK_RESTS`). The module comment says SIGXCPU goes to the thread (src/rtkit.rs, src/session.rs). Tests: `issue844_the_rttime_limit_comes_back_to_half_the_hard_one` (the pure limit function: hard + 1 s soft gives half the hard one; a lower hard one is kept) and `issue844_a_worker_rests_inside_a_long_block` (a test switch `FORCE_LIMITED` makes the workers count as limited; one worker claiming 16 tracks of 8 ms rests at least twice, counted by `RESTS` at the claim-loop sleep).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: its rest, #850, proven: the demotion now works and the pause ends

### 837. Linux: the rtkit priority from #831 can get the app killed (RLIMIT_RTTIME), and makes libdbus a hard start-up dependency (High)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: `audio_thread_priority` is gone (with its four vendored crates, `libdbus-1-dev` in CI, `scripts/build-linux.sh`'s D-Bus package and check, and the cross build's D-Bus stand-in: those files are back as they were in 0.38.3). A small rtkit helper on zbus (already in the Linux build through accesskit; its blocking API switched on, no new crate) asks rtkit once per process for its limits, sets `RLIMIT_RTTIME` within them and calls `MakeThreadRealtime` per worker; a refusal is remembered and later workers don't ask; every error is ignored (`src/rtkit.rs`). Two choices differ from the plan: the soft limit is half the hard one, not equal to it (with both equal the kernel checks the hard limit first and sends SIGKILL, so a SIGXCPU handler never runs); and the SIGXCPU handler demotes every registered worker to the normal class (the signal goes to the process, not to the late thread), with plain system calls only. A worker under rtkit's limit rests after each track once 40 ms have passed since it last slept (`Rest`, a real 100 µs sleep, inside the claim loop) (src/session.rs). The README credits zbus instead. Test: `issue837_a_busy_worker_rests_within_a_long_block` (a fake clock: 5 ms tracks for 120 ms rest at least twice, never more than 40 ms plus a track apart).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: its rest, #850, proven; with soft = hard/2 SIGXCPU comes before the hard limit and a demoted thread stops counting real-time ticks (posix-cpu-timers.c, sched/rt.c), and the handler demotes the current thread and every registered worker. A run on a real Linux desktop is still #332

### 831. #821's rest: Linux pool workers get no real-time priority, and most of the late-worker guards have no test (Medium)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.5: the rest is #837 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: its rest, #837/#844/#850, proven

### 807. The audio callback spins without limit waiting for #799's pool workers: on Linux and macOS a pre-empted worker stalls playback (Medium)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Fixed:** 0.38.5: the rest is #831 (with #837) (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: its rest, the Linux priority (#831, #837, #844, #850), proven

### 799. Live playback renders every track on one thread: 64 tracks with ten effects each at 192 kHz play at a quarter of real time (Medium)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.38.5: the rest is #807 (with #831 and #837) (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: its rest, #807, proven

### 851. After playback ends during a stall and the session is closed, the held mix is never freed until the next Play or edit (Low)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Fixed:** 0.38.7: `Shared::catch_up_owed` starts with `if !self.cache.free() { return; }` (validator A's fix), so once the workers finish the held mix is let go on the interface's next look, also after playback ended and the session closed (src/engine.rs). Test: `issue851_a_mix_held_after_playback_ends_goes_once_the_workers_finish` (a late block, playback ended, the source gone, the workers finish, one `catch_up_owed`: the mix goes).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: the old `workers_busy()` line put back in `catch_up_owed` (engine.rs:340) fails `issue851` ("the held mix goes")

### 852. A seek during a stall stays silent until the window draws again (minimized window, MCP seek) (Low)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Fixed:** 0.38.7: the 15 ms waker thread does `waker_step`: with a weak link to the engine's shared state and `try_lock` (it never waits), it makes the owed flush once the workers finish (`Shared::catch_up_flush`, the same flush the interface's catch-up makes, under the lock as that one is), then asks for a redraw as before. The chain sync stays on the interface (it builds chains). Not taken from the plan's alternatives: playing on after 250 ms would bring back #847's old tails; taking the chains out of the lock on the waker could put plug-in instances back after the exit released them (src/engine.rs). Test: `issue852_the_waker_makes_the_owed_flush_without_a_frame` (a seek during a stall, the workers finish, only `waker_step` runs: the flush is made and playback goes on from the new place).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: removing `s.catch_up_flush()` from `waker_step` (engine.rs:1259) fails `issue852`; the waker only `try_lock`s the engine and holds no other lock (no deadlock); at exit `release_plugins` has emptied the rack and cache first. The `&& free()` guard in `catch_up_flush` is untested (#857)

### 853. `retired` can still grow (allocate) on the audio thread while the drop queue stays full (Low)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Fixed:** 0.38.7: `free` never grows `retired`: a mix the dropper's queue can't take goes to `retired` only while it has room, else it stays in `held_mix`, marked spent (`held_spent`), until a later `free`; the interface keeps room for 8 more in `retired` each playing frame (`top_up_reserves`). Different from the plan: a spent mix left in `held_mix` would have stopped the next late block's mix from being held (`hold_mix` adds only when none is held), bringing back #845's use-after-free if the source changed during that stall; so `hold_mix` lets a spent hold give way (into `retired`, the one place left that can grow, only when the queue stayed full and the interface made no room over many late blocks) (src/session.rs). Test: `issue853_a_full_drop_queue_grows_nothing_on_the_audio_thread` (a full queue, 12 late blocks one after another: no allocation on the audio thread; then a new mix's late block is held while its workers are busy; both mixes go once there is room).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: removing the room check in `free` (session.rs:2609) fails `issue853` (one allocation, expected 0); disabling the spent hold giving way (:2625) segfaults the test (#845's use-after-free); by read a held mix is freed only when the workers are idle. The last-resort push in `hold_mix` (:2628) can still grow `retired`: memory-safe, judged acceptable (#857)

### 855. Linux: a refused demotion after a grant still returns the thread as real-time, and a SIGXCPU just before asking skips the 30 s pause (Low)

- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Fixed:** 1.0.1: one request for real-time priority is `rtkit::request` over a `Steps` trait (rtkit and the scheduler on Linux, `Desktop`; a stand-in in the tests), built in the tests on every system. (2) `DEMOTED_AT` is read before `may_ask` and the limit, so a SIGXCPU from then on voids the grant. (1) When a grant doesn't stand and putting the thread back is refused, `DEMOTION_REFUSED` is set and the limit is set again (`limit_rttime`). Different from the plan: `make_realtime` still returns the grant in that case (`Outcome::StillRealtime`): the thread is real-time whatever is returned, and returning None would drop it from the handler's list and stop its rests, making the SIGKILL more likely (src/rtkit.rs). Tests: `issue855_a_refused_put_back_stops_the_asking_and_sets_the_limit_again` (a plain grant stands, a refusal starts the pause, a voided grant is put back, a refused put-back sets the flag and the limit again) and `issue855_a_sigxcpu_before_asking_voids_the_grant` (a SIGXCPU during the checks).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `27140790`: five mutations in rtkit.rs `request` each fail a test: no `note_demotion_refused` (l.123), no second `limit()` (l.124), `StillRealtime` turned into `NotGranted` (l.125), and the `DEMOTED_AT` read moved after the checks or between `may_ask` and `limit` (l.103). The builder's change (a refused put-back stays tracked and keeps resting) checked against the kernel: the rests keep the stuck thread's counter far below the soft limit, and setting the limit back protects the other workers. Linux wiring by read

### 856. The waker's owed flush skips the mix sync, so a minimized window can play a seek through the chains from before a session change (Low)

- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Fixed:** 1.0.1: `waker_step` makes the owed flush only when no sync of the chains is owed too (`!mix_sync_owed`); the interface's frame makes both, the sync first (src/engine.rs). Test: `issue856_the_waker_leaves_a_flush_with_an_owed_sync_to_the_frame` (a sync owed during a stall, then a seek; the workers finish; the waker's step leaves the flush owed and playback silent at the new place; `catch_up_owed` then makes both).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `27140790`: commenting out `&& !s.mix_sync_owed` in `waker_step` (engine.rs:1261) fails `issue856` (the seek played through the old chains); the fix only reads a bool under the waker's `try_lock`. A window hidden for long stays frozen: #860

### 860. A seek during a stall after a session change stays silent and frozen for as long as the window is minimized or covered (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Fixed:** 1.0.2: `App::logic` (eframe calls it alone while the window is minimized or covered, and before each shown frame) runs the engine's catch-up when the window is hidden (`viewport().visible() == Some(false)`): the frame's own choice, shared as `App::engine_catch_up` (`top_up_reserves` while playing, `catch_up_owed` otherwise) (src/layout.rs, src/app.rs). The take's chunks while hidden were already kept filled by the recording's pool helper. Test: `issue860_a_hidden_window_still_catches_up_the_owed_flush` (a sync and a flush owed during a stall, the workers finish, one hidden `logic` call: both made, the next block plays from the new place).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `b2499dea`: making `logic` do nothing (layout.rs:229) fails the test at tests_review.rs:12404 ("both caught up while hidden"); by read the visible check is the same one the pinned eframe uses to skip `ui`, and the engine lock is not nested

### 861. Linux: an rtkit D-Bus timeout counts as a refusal, but the thread may have been made real-time anyway and then never rests (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Fixed:** 1.0.2: a request rtkit refused (a call given up after its 500 ms timeout too) checks `Steps::is_realtime` (`sched_getscheduler(0)` in a real-time class, the reset-on-fork bit ignored); a thread that is real-time all the same takes the put-back path, with `StillRealtime` (tracked, resting) when that is refused. `make_realtime`'s doc says it returns the grant when the put-back is refused (src/rtkit.rs). Test: `issue861_a_timed_out_request_that_was_granted_is_put_back`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `b2499dea`: without the `is_realtime` check (rtkit.rs:116) the test fails at :442 (NotGranted vs StillRealtime); without the `granted &&` guard (rtkit.rs:123) it fails at :439. Linux syscall wiring by read. A grant landing after the check is still missed: #871

### 871. Linux: an rtkit grant that lands after the `is_realtime` check is still never put back (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: rtkit's answer tells a timeout from a refusal (`Answer::TimedOut`: zbus's I/O error that timed out); a timed-out request whose thread is not real-time (yet) ends `Outcome::Pending`: the thread stays registered (the handler puts it back if it turns real-time and overruns) and rests (src/rtkit.rs). Test: `issue871_a_timed_out_request_keeps_the_thread_registered`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: rtkit.rs:130 set to `return Outcome::NotGranted` fails "kept registered"; Linux wiring by read (zbus 5.19 reports a method timeout as `InputOutput` with kind `TimedOut`, mapped to Pending, kept registered and resting, session.rs:4042)

### 873. The MIDI Out thread wakes every 20 ms for its whole life, and its Drop can freeze the interface (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: the MIDI Out thread blocks on its channel (no wake-up every 20 ms); its drop sets the closing flag, wakes the thread with one message and waits for its "done" for half a second at most, then lets it end on its own (src/midi.rs). Test: `issue873_a_hung_midi_output_lets_go_in_time` (a stand-in whose send hangs 3 s: the drop returns within a second); #345's tests pass.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: `ended.recv()` without a limit (midi.rs:249) makes the drop take 99 s and the test fail; removing the wake `try_send` (:247) fails issue345's and issue872's tests; the thread blocks on `rx.recv()` (read)

### 874. #860 is still open on native Wayland: a hidden window there never reports itself hidden (Low)

- **Found:** 2026-12-24, medium review of 1.0.2 (the review session, review-c9) at `b2499dea`
- **Fixed:** 1.0.3: `App::logic` catches up unless the window is known to be shown (`visible() != Some(true)`), so native Wayland, where a hidden window never says so, is covered (src/layout.rs). Test: `issue860_a_hidden_window_still_catches_up_the_owed_flush` (now also with minimized and occluded unknown).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: layout.rs:232 back to `== Some(false)` fails "case 1: ... sync owed true, flush owed true" with minimized and occluded unknown

### 913. A pre-rendered track in a muted group stays silent after the group is unmuted (High)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `prerender_copy` takes the track out of its group. Test: `issue913_914_group_mutes_reach_no_kept_render_and_no_bounce`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `tests_app::issue913_914_...`: the kept render is silence.

### 914. Bounce Track can write a silent file when the session has track groups (High)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: Bounce Track flattens the groups before it sets each track's mute and solo. Test: `issue913_914_group_mutes_reach_no_kept_render_and_no_bounce`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the same test: the bounce is silence.

## Security and network (69: 2 High, 24 Medium, 43 Low)

### 26. A planted `ffmpeg` is taken for the bundled one (High)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 191, 271 and 272. Test: see #272
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Release builds look only beside the program, but the dev build keeps the old search (#192), macOS adds `Resources` above programs outside a bundle (#196), and the new `trusted()` check is wrong (#191). Round 2, part 2.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 63. Guessed Unix folders let a planted decoder run on Windows (High)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The guessed Unix folders are left out on Windows and come after the bundled and downloaded copies, filtered by `trusted`. Its test covers a test-only helper, not `detect_decoder` (#199). Round 2, part 2.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 27. Tokens in files other accounts can read (Linux, macOS) (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the preferences, their .bad copy and the hand-over file are written with `audio::write_private`: 0600 files in a 0700 folder on Unix, an older readable copy tightened first. Test: `tests_review::item27_token_files_are_private` (Unix; type-checked here)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 35. Opening a session contacts any server it names (Windows) (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: on Windows a media path on a network share the session did not come from is never touched while opening (`library::foreign_share`): it shows as missing, for Relink Media. Test: `tests_review::item35_a_session_never_contacts_another_server`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 64. A finished download keeps overriding the decoder choice (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a finished download is taken as the choice once (`download_fresh`), so another choice sticks and the folders are not rescanned every frame. Test: none (preferences page)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 65. Relative PATH entries search the working folder (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 193) is fixed. Test: see #193
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `system_dirs` keeps only absolute PATH entries, but the download runs `curl` and `tar` by bare name (#193) and a relative selected decoder path is still accepted (#197). Round 2, part 2.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 69. The decoder download has no time limit and no cancel (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: curl gets a connect timeout, a stall limit and https-only redirects, and the Video page has a Cancel that stops it. Test: none (needs a network)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 135. Speech runs a `powershell.exe` from AudioCraft's folder (Windows) (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: PowerShell runs from the system folder (`ffmpeg::system_program`, `GetSystemDirectoryW`). Test: `tests_review::item135_system_tools_run_by_full_path`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 162. The installer runs a planted `powershell`, `reg` or `cmd` from its own folder (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the installer runs PowerShell, reg and cmd from the system folder. Test: none (installer)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 165. CI runs unpinned code while holding write tokens (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Was:** Fixed in part, see #305 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: actions pinned by commit SHA, the toolchain pinned (1.99.1), checkouts keep no credentials, workflows read-only by default; the FFmpeg mirror and the issue report run in small jobs of their own that build nothing (no actionlint check yet). Test: none (workflow)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 191. The FFmpeg `trusted()` check refuses good decoders and passes some bad ones (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 271. Test: see #271
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `trusted` uses the effective user id (libc), refuses links and checks every folder above; the program's own folder only refuses links. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix; not built here on Windows)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 192. The dev build keeps the unsafe FFmpeg search (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a development build searches its own folder and the source folder it was built from, never the working folder or the folders above. Test: `tests_review::item192_dev_build_never_searches_the_working_folder`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 193. The decoder download runs `curl` and `tar` by bare name (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: curl and tar run by full path: the system folder on Windows, an absolute PATH entry elsewhere. Test: `tests_review::item135_system_tools_run_by_full_path`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 229. Backups are named from the session's inner name (path traversal) (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: backups are named from the session file's own name, cleaned by `library::safe_file_stem`. Test: `tests_review::item229_backup_names_stay_in_their_folder`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 271. Homebrew's FFmpeg is refused as a symlink (item 191's fix) (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Was:** Fixed in part, see #287 (that one is fixed too)
- **Fixed:** 2026-12-04, commit `c11a0041`: `trusted_by` follows a link: the link's owner and folders, then the real file and every folder on its real path pass the owner and permission rules. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix; type-checked for Linux here)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 376. Export can run an ffmpeg found through a relative decoder folder (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-11, commit `614d5152`: `ffmpeg::absolute_only` keeps only full paths of the chosen decoder folders (`ffmpeg::find` and `video::chosen_folders`), and a program found there must pass `trusted()` (Unix) in `find` and `detect_decoder_in`. Test: `issue376_relative_decoder_folders_are_ignored`
- **Verified:** 2026-12-12: mutation: `absolute_only` keeps relative folders → `issue376_relative_decoder_folders_are_ignored` fails; the test passes on Linux CI (run of `614d5152`). Older decoder tests fail on Linux since this fix: see #642

### 377. Video import still takes PATH's ffmpeg without checking it runs or can be trusted (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-11, commit `614d5152`: `ffmpeg::installed()` offers the PATH build only when `trusted()` and `usable()` (it runs and prints a version), so `video::detect_decoder` no longer takes a stub. Test: `issue377_a_stub_ffmpeg_on_path_is_not_offered`
- **Verified:** 2026-12-12: mutation: the PATH build offered without `usable()` → `issue377_a_stub_ffmpeg_on_path_is_not_offered` fails (the stub was offered)

### 378. A version probe can still hang the interface after its 5 s limit (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-11, commit `614d5152`: `probe_version` reads the output on a helper that sends it in pieces over a channel; the wait for it ends at the limit (`recv_timeout`) instead of joining the reader, so a program the probed one left holding the pipe no longer holds the interface. Test: `issue378_a_held_pipe_never_stretches_the_version_probe` (a script that prints a version and leaves `ping`/`sleep` holding its output)
- **Verified:** 2026-12-12: code review + Linux CI (run of `614d5152`): `probe_version` (`src/ffmpeg.rs:285`-`:313`) reads through a channel with `recv_timeout` until its deadline and never joins the reader; `issue378_a_held_pipe_never_stretches_the_version_probe` passes on Linux, where the fake program leaves `sleep` holding the pipe. On Windows the test's `ping` does not hold the pipe, so a mutation there is not caught

### 504. Opening several files at once from Explorer opens several AudioCraft windows (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `claim` looks at and writes `instance.json` under a lock file made with `create_new` (`instance.lock`, taken over when older than 10 s), and returns `Claimed::Other` when another running AudioCraft holds the record; the start then hands its files over (`main`). The record's owner is compared by the pid being written. Test: `two_starts_at_once_never_both_listen` (two processes' claims at once: one Ours, one Other; without the lock both were Ours)
- **Verified:** 2026-12-12: mutation: `claim` without the lock file → `two_starts_at_once_never_both_listen` fails

### 505. A new start sends its token and file paths before it knows the listener is AudioCraft (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: A new start first sends only a challenge (`{"hello": nonce}`); the listener answers `proof <sha256(proof|nonce)>`, and only after that answer matches is the request (token and paths) sent. Old clients that send the request directly still work. Test: `a_listener_that_cannot_prove_itself_learns_nothing`; the existing hand-over tests pass through the new exchange
- **Verified:** 2026-12-12: mutation: the request sent before the challenge in `ask` → `a_listener_that_cannot_prove_itself_learns_nothing` fails

### 507. On Linux with umask 002 a downloaded decoder is refused right after the download (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `private_root` creates the decoders folder and makes it and AudioCraft's data folder above it 0700 before a download. Test: `issue351_507_a_build_unpacked_under_umask_002_is_trusted` (Unix; runs on Linux CI)
- **Verified:** 2026-12-12: code review + Linux CI (run of `614d5152`): `private_root` (`src/ffmpeg.rs:609`) makes the decoders folder and the data folder above it 0700 before a download (`:645`); `issue351_507_a_build_unpacked_under_umask_002_is_trusted` (Unix) passes on Linux

### 512. A session can still make AudioCraft contact a network server through a device path (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `library::network_host` also names the server of `DeviceNS`/`Verbatim` prefixes: `UNC` (the next component) and `GLOBALROOT` (the name after Mup or a redirector, else any such path counts), so `foreign_share` keeps them untouched. Test: `issue512_device_paths_to_a_server_are_network_paths` (Windows)
- **Verified:** 2026-12-12: mutation: `network_host` names no server for `DeviceNS`/`Verbatim` prefixes → `issue512_device_paths_to_a_server_are_network_paths` fails

### 513. Importing Application Settings can set this computer's MCP token to one the file chose (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: Import Application Settings always puts this computer's token back after `prefs::load()`, and `import_settings` blanks every token in what it writes (`without_secrets`). Test: `issue513_514_imported_settings_bring_no_token_and_no_instance_file` (the import function; the App's token restore by reading)
- **Verified:** 2026-12-12: mutation: `without_secrets` not applied on import → `issue513_514_imported_settings_bring_no_token_and_no_instance_file` fails

### 514. A settings file can still write instance.json by changing its letter case (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `not_settings` compares with `NOT_SETTINGS` ignoring letter case, in `import_settings` and `export_settings`. Test: `issue513_514_imported_settings_bring_no_token_and_no_instance_file`
- **Verified:** 2026-12-12: mutation: `not_settings` compares with letter case → `issue513_514_imported_settings_bring_no_token_and_no_instance_file` fails (2 files written instead of 1)

### 9. Access tokens do not come from the system's random source (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `new_token` takes 32 bytes from the system's random source (`getrandom::fill`, already vendored), the old hashes only if that fails. Test: `tests_review::item9_tokens_come_from_the_random_source`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 28. One slow connection holds the hand-over listener (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: each hand-over connection runs on a short-lived thread (at most 4, more are told "no") with a 2 s deadline for its whole request (`read_line_by`), and the line is capped at 128 KB. Test: `instance::tests::slow_or_gone_clients_never_hold_or_open`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 29. Download a free decoder runs what it downloaded unchecked (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-07, commit `6557d8fc`: a decoder download also fetches its publisher's checksum list (BtbN's `checksums.sha256`, gyan.dev's `.sha256`) and installs only when the archive's SHA-256 (`src/sha256.rs`) matches; it is unpacked into an empty staging folder and moved into place whole, so a wrong or partial download installs nothing, the old build stays, and the archive is removed on every path. Test: `tests_review::item29_a_download_must_match_its_checksum`, `sha256::tests::known_digests`
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 66. The hand-over trusts whoever answers on the port (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `instance.json` holds a second secret (`proof`) the listener answers with (`ok <proof>`); a start accepts only that answer. Test: `instance::tests::a_fake_listener_is_not_trusted`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 67. Unbounded read of the hand-over answer (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the answer is read through a 256-byte window. Test: `instance::tests::a_fake_listener_is_not_trusted` (1 MB without a newline)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 73. The 257th handed-over file vanishes (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a hand-over of more than `MAX_PATHS` files is refused (the new start opens them itself), and a start with more never hands them over. Test: `instance::tests::only_absolute_paths_and_never_too_many`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 74. A timed-out hand-over is opened anyway (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the paths go to the window only once "ok" was written; with a thread per connection no request waits behind another. Test: `instance::tests::slow_or_gone_clients_never_hold_or_open`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 75. The hand-over accept loop spins on errors (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: an accept error waits 100 ms (and the loop ends after a minute of them). Test: none (needs a failing accept)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 76. Decoders folder outside the user's own space (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the rest (item 194) is fixed. Test: see #194
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The base must be absolute and there is no fallback to the temporary folder, but nothing checks that the folder is private (#194). Round 2, part 2.
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 194. The decoders folder is not checked to be private (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: downloaded and installed decoders are listed only when `trusted()` (on Unix: the person's own, writable by no one else, folders above too; `ffmpeg::builds_in`), and a download makes its folders mode 0700. Test: `tests_review::item194_a_world_writable_decoders_folder_lists_nothing` (Unix)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 196. macOS searches `../Resources` outside a bundle (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-06, in 0.23.14 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 197. A relative selected decoder path is checked in one place and run from another (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `set_selected`, `selected` and `video::ensure_decoder` take only absolute paths. Test: `tests_review::item197_a_relative_decoder_path_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 198. The hand-over accepts relative paths (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `parse_request` keeps only absolute paths and refuses a request with none left. Test: `instance::tests::only_absolute_paths_and_never_too_many`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 287. FFmpeg trust check skips the middle links of a chain (Low)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `trusted_by` walks a link chain one hop at a time and checks each link's owner and folders. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix; type-checked for Linux here)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 72. The newest instance takes and then clears the hand-over record (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-07, in 0.25.10 (see CHANGELOG): the start listens and writes `instance.json` right after its own hand-over check, before the window is made (`instance::listen_early` in `main`); files handed over before the window exists wait in its channel, and `listen` (once the window is there) takes that listener and wakes the window for them. Test: `instance::tests::listening_before_the_window_takes_files_and_wakes_it_later` (files taken with no window, delivered after it arrives; a second start leaves the record to it)
- **Verified:** 2026-12-08: code review: `main` calls `instance::listen_early` right after the hand-over check and before the window is built, and `listen` takes its listener once the window exists; the start itself can't run under `cfg(test)`, and `instance::tests::listening_before_the_window_takes_files_and_wakes_it_later` passes (files taken with no window, delivered later)


### 668. Convert runs the saved FFmpeg without the checks it makes when one is chosen (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also part 4)
- **Fixed:** 2026-12-15, 0.36.3: `current_ffmpeg` uses a saved or downloaded FFmpeg only when AudioCraft would run it (`runnable`: a full path, `trusted`, `looks_runnable`), and the window's look-up (`look_up`) checks it as a chosen one is and says why it was refused. Test: `issue668_a_saved_ffmpeg_is_checked_before_it_runs`
- **Verified:** 2026-12-15: mutation: `current_ffmpeg` without the check → the test fails

### 384. A decoder download has no size or total-time limit (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-13, 0.32.13: curl gets `--max-filesize 1073741824` and `--max-time 3600` (`ffmpeg::fetch_args`). Test: `issue384_downloads_have_size_and_time_limits`
- **Verified:** 2026-12-16: mutation: `fetch_args` without `--max-filesize` → `issue384_downloads_have_size_and_time_limits` fails

### 385. A hash-only line in a checksum list is taken for any file (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-13, 0.32.12: A hash-only line counts only when the list has a single non-empty line. Test: `issue385_a_bare_hash_only_counts_alone`
- **Verified:** 2026-12-16: mutation: a bare hash taken for any file again → `issue385_a_bare_hash_only_counts_alone` fails

### 673. The FFmpeg download loop never ends if curl's status can't be read (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-16, 0.36.6: `download` ends with an error (and stops curl) when `try_wait` fails, instead of trying for ever. Test: by reading (a `try_wait` error can't be made in a test)
- **Verified:** 2026-12-16: code review: the `Err(e)` arm of the loop's `try_wait` returns "The download could not be followed (curl)"

### 681. `read_capped` takes an interrupted read for the end of the output (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-16, 0.36.6: `read_capped` reads again after `ErrorKind::Interrupted`. Test: `issue681_an_interrupted_read_is_retried`
- **Verified:** 2026-12-16: mutation: the Interrupted arm removed → the test fails

### 383. Two AudioCraft windows downloading the same build at once overwrite each other's files (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-17, 0.36.8: the download's file (`.<id>.<pid>.download`) and the staging folder (`.staging/<id>-<pid>`) carry the process id. Test: by reading
- **Verified:** 2026-12-17: code review: `converter::download` and `ffmpeg::install_checked`

### 704. On Linux and macOS, Generate Speech starts espeak and flite by bare name (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))
- **Fixed:** 2026-12-17, 0.36.9: `offline_speech_command` starts espeak and flite by their full path through `programs::system_program`. Test: `speech::tests::speech_engine_arguments_are_expanded_in_order`
- **Verified:** 2026-12-17: mutation: the bare name again → the test fails

### 672. The one-hour download cap makes the Windows FFmpeg impossible to download on a slow line (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-15, 0.36.3: `fetch_args(size)` gives curl a total time of the size at 4 KB/s plus ten minutes, at least an hour. Test: `issue672_the_download_time_limit_fits_a_slow_line`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: a fixed hour again → the test fails

### 674. On Unix, curl, tar and xdg-open come from the first PATH folder that has them, with no trust check (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP (pre-existing))
- **Fixed:** 2026-12-17, 0.36.10: `programs::system_program_in` (what `system_program` uses on Unix) passes over a program `ffmpeg::trusted` refuses, for the next PATH folder's. Test: `programs::tests::issue674_an_open_path_folder_is_passed_over` (Unix only: to be run on Linux; the Linux build of the tests type-checks)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) on Linux (WSL Fedora, a clone of main at `ff96e275`, built and run under umask 002): mutation: `system_program_in` without the `trusted` check → the test fails

### 379. A hand-over can drop some of its files without a word (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-20, 0.36.28: a hand-over request with any entry that is not an absolute path (blank, relative, not text) is refused whole, so the new start opens all its files itself, and the sender gives up when it can't make a path absolute. Test: `instance::tests::only_absolute_paths_and_never_too_many` (now also a real listener answering "no" to a request with a blank entry and to one with a relative path)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: entries that aren't absolute paths skipped instead of refusing the request → the test fails

### 381. `instance.json` can name a listener that never answers (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-20, 0.36.28: when the serving thread can't be started the record is removed again and the start reports it failed (`start_at_with`, which `start_at` runs with the real thread start). Test: `instance::tests::a_listener_that_cannot_start_leaves_no_record`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the failed thread start ignored → the test fails

### 382. A connection thread that panics never gives back its slot (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Fixed:** 2026-12-20, 0.36.28: each hand-over connection gives its place back from a drop guard made at the start of its thread, so a panic in it (the wake-up on a window being torn down) no longer keeps the place. Test: `instance::tests::a_panicking_connection_gives_back_its_place` (a real listener whose wake-up panics, six hand-overs in a row)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the connection's slot never given back (a forgotten guard) → the test fails

### 508. instance.json (token and proof) can be written outside the private folder (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 2026-12-20, 0.36.28: the settings folder (and so `instance.json` with its token and proof) comes only from an absolute APPDATA or HOME (`prefs::config_dir_from`, which `config_dir` runs outside the tests); a relative one is ignored. Test: `instance::tests::the_record_never_goes_to_a_relative_folder`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the settings folder taking a relative APPDATA or HOME again → the test fails

### 511. Cancel doesn't stop a decoder download while it unpacks (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): `converter::download` now runs `download_with` with curl's fetch split out (`fetch_with_curl`); the test runs `download_with` with a local copy and presses Cancel at the 0.92 step, before unpacking. Test: `converter::tests::issue511_a_cancelled_download_is_not_unpacked`
- **Fixed:** 2026-12-17, 0.36.8: `install_checked` takes the download's cancel flag: checked before the unpack, and while tar runs (spawned, `try_wait` every 50 ms, killed and its staging folder removed on Cancel); tar's errors come through `error_tail`. Test: `issue511_a_cancelled_download_is_not_unpacked`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `install_verified` given a fresh cancel flag in the real download path → the test fails

### 346. If the window can't open, files handed over during startup are lost and the record stays (Low)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-21, 0.36.34: `main` keeps `eframe::run_native`'s result; when the window could not open it calls `instance::forget()` (the window's exit never ran) and names on the error output the files handed over meanwhile (`instance::undelivered`, which drains the early listener's waiting paths). Test: none (the window failing to open can't be reached in a test; checked by reading, as the issue says)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: `main` calls `instance::forget()` and names `instance::undelivered()` when `run_native` fails (timing or test-upkeep change, no mutation can isolate it)

### 506. A file double-clicked while AudioCraft closes can be lost (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 2026-12-21, 0.36.35: the listener has a closing flag (`serve_with`), which `instance::forget` sets as AudioCraft closes; from then on every hand-over and ping is answered "no", so the new start opens its files itself. Test: `instance::tests::a_closing_listener_takes_no_files`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the closing flag ignored → the test fails

### 515. Locate... in Relink Media touches a network path from the session (Low)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-21, 0.36.34: Relink Media's Locate... starts its dialog in the expected folder only when that folder is not on another computer than the session's (`library::foreign_share` checked before `is_dir`), so no foreign share is touched. Test: none (a file dialog; checked by reading, as the issue says)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: Locate checks `library::foreign_share` before `is_dir` and `set_directory` (timing or test-upkeep change, no mutation can isolate it)

### 675. A program that answers one byte at a time can hold a new start for minutes (the rest of #354) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-21, 0.36.35: a new start reads the running AudioCraft's answers against a deadline (`short_line`, as the listener's `read_line_by` does), not with a timeout per read. Test: `instance::tests::a_trickling_answer_is_given_up_in_time` (a listener answering one byte every 400 ms: `alive()` gives up in about half a second)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: a timeout per read instead of a deadline → the test fails

### 677. The download's size cap doesn't stop a stream without a length on curl before 8.4 (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 0.36.51: the converter's download is followed by `follow_fetch` (src/converter.rs), which stops curl and fails with "The download was larger than the published size ... nothing was installed" once the file passes the build's pinned size, so a stream without a length (which curl before 8.4 doesn't cap) can't write on until the time limit; the part downloaded is removed by its `TempFile`. `ffmpeg::fetch_args` passes the pinned size as `--max-filesize` (1 GB when it isn't known). Test: `issue677_a_download_past_its_pinned_size_is_stopped` (src/converter.rs) runs `download_with` with a stand-in fetch process that writes 64 KB on every poll (no program started): stopped after at most 3 chunks, the fetch killed, the part removed, nothing installed; one within its size is followed to its end. `issue384_downloads_have_size_and_time_limits` checks the cap is the pinned size and 1 GB for an unknown size; every earlier check kept.
- **Fixed:** 0.36.51: the converter's download loop is now `follow_fetch` (src/converter.rs), which stops the fetch (kill, then wait) once the file passes the build's pinned size and returns "The download was larger than the published size ... nothing was installed"; the half-download is removed by its temporary file. curl's `--max-filesize` is the pinned size (1 GB when unknown; `ffmpeg::fetch_args`). `follow_fetch` takes a `FetchProcess` (curl's `Child` for real), so the test starts no program. Test: `issue677_a_download_past_its_pinned_size_is_stopped` (src/converter.rs): through `download_with`, a stand-in that writes 64 KB per poll against a pinned 100 000 bytes is stopped within 3 chunks, killed, its file removed and nothing installed; one within its size is followed to its end. `issue384_downloads_have_size_and_time_limits` checks the cap is the pinned size; its checks kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `f304581c`: mutation at the call site: the size stop in `follow_fetch` switched off → the test fails

### 509. A new start lets an unchecked process take the foreground (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** 0.36.62: `hand_over_to` (src/instance.rs) gives the foreground right only to the process `foreground_pid` returns: the recorded id, once the AudioCraft there answered a ping with its proof (`alive`); a record left by a crash (nothing listening, the id perhaps another program's now) names nobody. Test: `instance::tests::the_foreground_right_waits_for_the_proof`: a running listener answering as itself gives its id; a stale record (port closed) and a wrong proof give none.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: `foreground_pid` returning the record's id without asking → `the_foreground_right_waits_for_the_proof` fails; that `hand_over_to` gives the right only to what `foreground_pid` returns is checked by reading (a Windows call no test runs)

### 773. Relink Media's Browse and Search can still start in a folder on a server the session names (the rest of #515) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); the rest of #515 (pre-existing)
- **Fixed:** 0.36.61: `library::relink_start` never picks a folder on another server than the session's own (`foreign_share`), so Relink Media's window never starts in it and Browse and Search never connect there; a share of the session's own server is still used. docs/PATHS-AND-RECENT.md says so. Test: `relink_never_starts_on_a_server_the_session_names` (src/tests_rules.rs, Windows): a session at E:\ with an offline file on \\host.invalid\share opened in Relink Media (`open_relink`): its folder is not on that server; `relink_start` gives E:\ (root only); a session on \\nas\music keeps \\nas\music\drums.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation at the call site: the foreign-share filter removed from `relink_start` → the test fails (reached through `App::open_relink`)

### 510. A decoder probed for its version can fill memory (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Fixed:** the rest (#795), 0.36.67: the test's Unix decoder script ignores SIGPIPE, so the test passes on Linux and macOS too (see #795).
- **Fixed:** the rest (#737), 0.36.56: the test also runs the version probe itself (`ffmpeg::probe_version`) on a decoder script (`.cmd` on Windows, `sh` on Unix, as #378's test does; never a fake program) that prints about 121 KB for `-version` and exits: the answer is at most `VERSION_OUTPUT_CAP`. Test: `issue510_version_output_is_read_up_to_a_cap`, its earlier checks kept.
- **Fixed:** 2026-12-13, 0.32.13: The version probe's reader stops at 64 KB (`ffmpeg::read_capped`, `VERSION_OUTPUT_CAP`), dropping the pipe. Test: `issue510_version_output_is_read_up_to_a_cap` (an endless in-memory reader; with the cap undone it never ends)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `31b5363a`: mutation at the call site earlier (`usize::MAX` in `probe_version` → the test fails, at `1c9eeaaa`); with #795 the same test now passes on Linux in CI (run for `31b5363a`), so the cap holds on every platform
### 787. Files told "ok" at close are lost without a word when the new start can't be spawned (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Fixed:** 0.38.1: `open_in_new_start` (src/instance.rs) goes through `open_in_new_starts_with`: the files are given to as many new starts as their names need (at most 24,000 characters each, under Windows' 32,767-character command line: a longer list failed to start at all; the first start becomes the running AudioCraft and the others hand their files to it), and the files of a start that can't be spawned (or when the program's own path can't be read) are named in `start-error.txt` in the settings folder, as a window that can't open is (`write_start_note`). Tests: `files_a_new_start_could_not_open_are_named_in_a_note` (a spawn that fails: the note names both files and why; one that spawns: no note, the files as its arguments) and `a_long_list_of_files_is_split_over_several_starts` (2,000 long names: several starts, each within the room, every file once and in order), src/instance.rs.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: by mutation: the spawn error ignored (instance.rs:623) fails `files_a_new_start_could_not_open…` ("a note is written"); the splitting off in `new_start_groups` (:585) fails `a_long_list_of_files…`; that the real caller uses the groups by a read (test gap: #819)

### 788. The new start at close inherits the old program's stdio, so an early message can panic it (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Fixed:** 0.38.1: each new start at close is started with no standard input, output or error of the closing program (`new_start_command`, src/instance.rs: `Stdio::null()` for all three), so an early message in it no longer writes into the in-app console's pipe that is gone.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: by a read: `new_start_command` sets `Stdio::null()` on all three streams and `open_in_new_starts_with` uses it (a `Command`'s stdio can't be read back in a test on Windows)

### 767. A file handed over in the last moments before AudioCraft closes can still get "ok" and be lost (the rest of #506) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #506
- **Fixed:** 0.38.1: the rests are #785, #787 and #788 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: its rests: #785 and #787 proven by mutation, #788 and the spawn in `on_exit` by a read

### 786. On Linux, #769's volume key groups folders under one root, so a hung NFS mount still blanks a local folder (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #769
- **Fixed:** 0.38.1: on Linux a folder's volume is the mount point it is under, the deepest one in the kernel's mount table (`/proc/self/mountinfo`, read without touching the mounted disks; its `\040`-style escapes read back), so a hung NFS mount at /home/me/nas and a local /home/me/work count apart (`volume_in`, `mount_points`, `parse_mountinfo` in src/sysinfo.rs); the root mount `/` names no volume (it holds everything), so elsewhere, and for a path under no other mount, the key is as before. Tests get a mount table of their own per thread (`MOUNTS_TEST`): #769's test, run on GitHub's Linux machines (which mount /mnt), had its made-up /mnt/nas folders read as one volume. Test: `folders_on_different_mounts_under_one_parent_are_different_volumes` (src/sysinfo.rs: a mount table with /, /home, an NFS mount under /home and a USB stick whose name has a space).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: four mutations each fail `folders_on_different_mounts…`: the mount table ignored (sysinfo.rs:65), the root mount counted, the shallowest mount taken, the octal unescape off; the Linux `/proc/self/mountinfo` read by a read and CI Linux

### 769. 16 hung free-space questions on one network share's folders blank the readout everywhere again (the rest of #757) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #757
- **Fixed:** 0.38.1: the rest is #786 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: its rest, #786, proven (see #786)

### 815. An error at the first frame is reported as "stopped because of an error": #789's window flag is set before anything is shown (Low)

- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #789
- **Fixed:** 0.38.2: the window counts as open when a frame after the first begins (`note_window_shown`, called from `App::ui` once egui has completed a frame: eframe draws again only after the first was presented), not when the app is made nor during its first frame, which the plan's "first completed update" still was: a driver that fails at the first present is still told as the window failing to open, with the renderer advice and every file named (src/main.rs, src/layout.rs). Test: `window_failed_tests::the_window_counts_as_open_after_its_first_frame` (an app made: not open; its first frame drawn: not open, and the message gives the renderer advice and names the start's file; the second frame: open). `Harness::from_app` added for it.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: `cumulative_frame_nr() >= 0` (layout.rs:323) and `note_window_shown()` removed (:324) each fail `the_window_counts_as_open_after_its_first_frame`; eframe's present-before-next-ui by a read

### 789. Any event-loop error is reported as "could not open its window", listing the start's own files as not opened (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #768
- **Fixed:** 0.38.2: the rest is #815 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: `window_failed_message` forced to opened = false (main.rs:660) fails `an_error_after_the_window_opened_is_told_as_such`; its rest #815 proven

### 768. When the window can't open, the list of lost hand-over files goes into the in-app capture pipe and never reaches the person (the rest of #346) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, parts 2-3); the rest of #346
- **Fixed:** 0.38.2: the rest is #815 (with #789) (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: `own.iter().chain(handed)` → `own.iter()` (main.rs:666) fails `the_person_is_told_which_files_were_not_opened`; its rests #789 and #815 proven; the failure path in `main` by a read

## MCP (106: 3 High, 65 Medium, 38 Low)

### 202. `remove_track` retargets open plug-in editors to the next track (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: editors on a track rack remember the track id and follow it; its track gone, the editor closes without writing. Test: `tests_review::item240_editors_follow_their_instance_and_track`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 30. A confirmed batch runs more than the person saw (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Allow window lists every change of a batch. Test: `tests_app::mcp_a_batch_shows_every_change`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 31. "Navigate & play" may start recording, unasked (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: recording and workspace saving are level 2 (asked when confirmation is on); Preferences and the plug-in manager are never available. Test: `tests_app::mcp_command_levels_follow_what_commands_do`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 78. MCP does not restart after a settings change (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a server start that fails is tried again on the next frames. Test: none (needs a busy port)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 79. Edits held while dragging are held again and again (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: edits held past their time run at once; only new ones are held. Test: none (timing)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 80. Requests run after their client gave up (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: requests carry their arrival time and are never run once the client was told 504 (`REPLY_WAIT`). Test: none (timing)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 81. No-op assistant edits take over the person's undo step (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: an assistant edit that changes nothing records no step and renames none. Test: `tests_app::mcp_a_no_op_edit_keeps_the_persons_step`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 82. `set_routing` changes things and then refuses (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `set_routing` checks every argument before changing anything. Test: `tests_app::mcp_tools_leave_no_half_changes_and_answer_what_they_stored`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 83. `add_clip` skips the sample-rate question (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Was:** Fixed in part, see #308 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `add_clip` refuses a file at another sample rate and says why. Test: none
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 84. `remove_track` leaves the selection on the wrong track (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `remove_track` keeps the person's selected track. Test: `tests_app::mcp_tools_leave_no_half_changes_and_answer_what_they_stored`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 85. Assistant edits without Undo (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: an assistant's session marker is an undo step; the Allow window says when a change can't be undone (saving, the open file's effects or markers). Test: none (window text)
- **Note:** 2026-12-07 01:46 UTC: the marker part is proven (`tests_review::item85_an_assistant_marker_is_an_undo_step` fails without `session_push`); the Allow window's "cannot be undone" text (`mcp_undoable`, private to `mcp.rs`) is only read, not tested.
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 201. `set_effect` and `get_effects` disagree with the new safe limits (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `set_effect` answers the value stored after the safe limits; automation ranges are narrowed by `safe_value` (item 158's fix). Test: `tests_app::mcp_tools_leave_no_half_changes_and_answer_what_they_stored`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 203. Automation curve handles overshoot the range unlimited (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: every played curve is kept in its lane's range (`session::bake_within`). Test: `tests_app::played_automation_stays_in_its_range`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 204. Level 1 lets `clip.trim_selection` and `multitrack.bounce_selection` through (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: navigation outside the view, transport, tool and window groups is a fixed list, not a word in the id. Test: `tests_app::mcp_command_levels_follow_what_commands_do`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 205. `clip.edit_original` launches another program at the Edit level (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `clip.edit_original` is never available. Test: `tests_app::mcp_command_levels_follow_what_commands_do`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 206. Assistant commands replace an open dialog (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `run_command` is refused while a window waits for the person. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 207. `remove_effect`/`move_effect` leave the rack window and picks on the wrong slots (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `remove_effect` and `move_effect` let go of the rack window, picks and selection in that rack. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 208. "Allow all" survives later permission changes (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: changing the level or the confirmation setting ends Allow all and answers what waits. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 209. Held edits run after MCP is disabled (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: edits held during a drag are answered when the MCP settings change. Test: none (timing)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 211. `add_clip` and `move_clip` change the person's selection (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `add_clip` keeps the person's selection; `move_clip` moves the selected track with the person's selected clip. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 212. The Allow window's description can be padded or go stale (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: unknown argument names are refused; the Allow window names tracks; a change is refused at Allow if its description changed meanwhile. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 308. `add_clip` rate check reads the placeholder's rate (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 394. get_changes reports opening another session as an Undo (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-09, commit `44676c6f`: get_changes's snapshot holds the session's identity (`Session::uid`): another session opened or made is reported as such ("list_tracks again"), never as an Undo. Test: `tests_review::issue394_get_changes_tells_a_new_session_apart`
- **Verified:** 2026-12-09: `tests_review::issue394_get_changes_tells_a_new_session_apart` fails with the fix undone in a copy of main at `84fa68f5`

### 390. set_automation can panic on a plug-in parameter with a NaN range (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-09, commit `44676c6f`: set_automation refuses a lane whose range is not a number, `automatable` leaves out settings without a usable range, and `build_env` fits values with `audio::fit` (no clamp with NaN bounds). Test: `tests_review::issue390_automation_with_a_nan_range_is_refused`
- **Verified:** 2026-12-09: `tests_verify::v390_set_automation_on_a_nan_range_is_refused_for_its_range` (written 2026-12-09: the old test ran at a level that refused the call first, #622) fails with the fix undone in a copy of main at `e197d021`

### 493. A `clip` argument that isn't a whole number edits the track instead of the clip (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `mcp_call` refuses a `clip` or `to_track` that is not a whole number of 0 or more before any tool runs. Test: `tests_review::issue493_a_clip_index_that_is_no_whole_number_is_refused`
- **Verified:** 2026-12-09: `tests_verify::v493_a_clip_that_is_no_whole_number_is_refused_for_that` (written 2026-12-09 at a level that lets set_effect run, #622) fails with the fix undone in a copy of main at `e197d021`

### 386. After Allow, a change can land on another clip, effect or keyframe than the one shown (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-11, commit `614d5152`: `mcp_describe` adds the clip's name and id, the effect's name and id (by slot, in the rack the call names) and, for set_curve, the keyframe's time; `mcp_run_allowed` compares the text again, so an index that came to mean another target is refused. Test: `allow_runs_only_what_was_shown` (a clip put before the one to remove: refused, nothing removed)
- **Verified:** 2026-12-12: mutation: the clip's name and id left out of `mcp_describe` → `allow_runs_only_what_was_shown` fails

### 387. The assistant can change the selection while its command waits for Allow (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-11, commit `614d5152`: A run_command's description holds the selection and playhead it will act on (Multitrack or Waveform); a change of either while it waits makes Allow refuse it. Test: `allow_runs_only_what_was_shown` (edit.delete waits, the selection changes: refused)
- **Verified:** 2026-12-12: mutation: run_command's description without the selection and playhead → `allow_runs_only_what_was_shown` fails ("the selection it acts on is shown")

### 388. The Allow window can hide part of a change (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-11, commit `614d5152`: `describe_call` lists every argument as `key = value`, each in full (only a single value over 300 characters is shortened, with its length); set_track lists its arguments too. Test: `allow_runs_only_what_was_shown` (a 64-character name and stretch_percent = 1000 both shown)
- **Verified:** 2026-12-12: mutation: the description cut at 80 characters (the old behaviour) → `allow_runs_only_what_was_shown` fails

### 389. A change can run after the assistant was told 504 and retried (Medium)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-11, commit `614d5152`: `McpPending.arrived` comes from the request; a waiting change expires at the earlier of 60 s after it was queued and REPLY_WAIT after it arrived, and `mcp_run_allowed` refuses one past REPLY_WAIT. Test: `allow_runs_only_what_was_shown` (arrived 80 s ago: refused, no track added)
- **Verified:** 2026-12-12: mutation: `mcp_run_allowed` runs a change past `REPLY_WAIT` → `allow_runs_only_what_was_shown` fails

### 492. In a batch, the Allow window hides the navigation calls that decide what the edit acts on (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `mcp_waits_for_person_unchecked` lists a batch's level-1 calls (selection, playhead, view) with its changes, in the order they run, when the batch holds a change. Test: `a_batchs_navigation_is_shown_with_its_change`
- **Verified:** 2026-12-12: mutation: level-1 calls left out of a batch's description → `a_batchs_navigation_is_shown_with_its_change` fails

### 497. The Allow window can be clicked by accident the moment it appears (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `McpPending.shown` is set when the window is first drawn; the Allow and Allow all buttons (and Enter) work only `ALLOW_ARMS` (0.7 s) later. Test: `the_allow_buttons_wait_a_moment`
- **Verified:** 2026-12-12: mutation: Allow armed at once → `the_allow_buttons_wait_a_moment` fails (a click the moment it appears allowed it)

### 498. Edit tools still run while a dialog waits for the person (Medium)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `mcp_call` refuses every call of level 1 and up (edits, set_selection, set_playhead) while `self.dialog` is open; looking still works. Test: `assistants_only_look_while_a_dialog_waits`
- **Verified:** 2026-12-12: mutation: edits allowed while a dialog waits → `assistants_only_look_while_a_dialog_waits` fails

### 6. MCP: request line and headers read without a size bound (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-07, commit `daa8dfc6`: each line of the request head is read through what is left of `MAX_HEAD` (`mcp::head_line`); a longer one is answered 431 without growing. Test: `tests_review::item6_an_endless_request_line_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 7. MCP: connection limit checked, then counted (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-07, commit `daa8dfc6`: a connection place is taken by one compare-and-swap that never passes the limit (`mcp::ConnSlot`) and given back in `Drop`, a panicking connection thread or a thread that can't start included. Test: `tests_review::item7_connection_places_never_drift`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 33. Times from assistants have no upper limit (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `seconds()` and `key_spec` accept 0..`panels::TIME_MAX` (the time fields' limit, one constant); `set_playhead` and `set_selection` use `seconds()`. Test: `tests_review::item33_assistant_times_have_a_limit`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 86. More level-1 commands that open windows or write preferences (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `window.command_palette` is never available; `view.theme_toggle` and `view.spectral_log` (they rewrite the preferences) are level 2. Test: `tests_review::item86_more_command_levels`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 87. Slow connections fill every MCP slot (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a request has 10 s to arrive, head and body, checked between reads (`time_left`, `read_body`), and a connection over the limit is answered 503 at once. Test: `tests_review::item87_90_217_mcp_http_answers`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 88. `clip` with a named track edits the wrong target (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `mcp_rack` and `env_target` refuse `clip` with a named track. Test: `tests_review::item88_a_clip_with_a_named_track_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 89. The stdio bridge drops failed batches (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the bridge answers a failed batch with one error for each element with an id (`bridge_error`), MCP off too. Test: `tests_review::item89_the_bridge_answers_a_failed_batch`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 90. 401 and 413 sent before reading the body (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: every refusal after the head (403, 404, 405, 401, 413) reads the declared body first, up to `MAX_BODY`, within the deadline. Test: `tests_review::item87_90_217_mcp_http_answers` (a 3 KB POST with a bad token reads back 401)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 91. Notifications reach the Allow window (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a message without an id is no edit, never put before the person, and `refuse` gives it no answer. Test: `tests_review::item91_notifications_never_wait_for_the_person`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 210. `set_automation` reuses a lane naming another effect (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: an effect lane whose slot holds another effect is made afresh by `set_automation` (label, effect, range; old keyframes dropped) and refused by `set_curve`; a lane whose effect is gone is refused. Test: `tests_review::item210_a_stale_effect_lane_is_refreshed`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 213. A full held queue runs the next edit immediately (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: with 64 edits held during a drag, the next is answered "busy, try again" (`while_dragging`), never run ahead of them. Test: `tests_review::item213_a_full_held_queue_refuses`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 214. `set_effect` `clamp` panics on NaN plug-in ranges (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-05, commit `8617e7b0`: set_param refuses a plug-in range that is not finite and limits with `audio::fit`. Test: `tests_review::item128_214_crossed_bounds_do_not_panic`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 215. `add_marker`/`set_selection` report times they didn't use (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `add_marker` and `set_selection` answer with the stored times; a Waveform selection starting at or past the end is refused. Test: `tests_review::item215_answers_name_the_stored_times`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 216. `add_effect` uses 16 instead of `rack::MAX_SLOTS` (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `add_effect` uses `rack::MAX_SLOTS` for the check and the message. Test: `tests_review::item216_add_effect_up_to_the_rack_limit`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 217. The Bearer scheme is matched case-sensitively (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the Authorization scheme is compared without case. Test: `tests_review::item87_90_217_mcp_http_answers`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)


### 392. At "Navigate & play" the assistant can change the saved session through the metronome (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `command_level` gives `view.toggle_metronome` level 2 (asked like any edit).. Test: `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone`
- **Verified:** 2026-12-16: mutation: `view.toggle_metronome` out of `command_level`'s change list → `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone` fails

### 393. The Allow window promises Ctrl+Z for commands that have no undo (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `mcp_undoable` is false for transport.record, transport.record_ready, window.workspace_save, window.workspace_reset, view.theme_toggle and view.spectral_log.. Test: `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone`
- **Verified:** 2026-12-16: mutation: `mcp_undoable` without the no-undo list → `item85_the_allow_window_knows_what_cannot_be_undone` fails (a build of its own)

### 395. get_changes can drop changes without saying so (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): get_changes gives at most 100 changes after `since` from the oldest, with `more` and `latest` naming the last one given; `missed` counts changes after `since` no longer kept; a `since` past the latest is answered as after a restart (`restarted`). The tool's description says so.. Test: `issue395_get_changes_says_what_it_could_not_list`
- **Verified:** 2026-12-16: mutation: `missed` never reported → `issue395_get_changes_says_what_it_could_not_list` fails

### 396. add_clip can make a 257th track, and moving or removing a clip ignores its group (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): add_clip refuses a new track past 256; move_clip moves a grouped clip's whole group by the same time (on their own tracks; another track is refused with a note); remove_clip refuses one clip of a group.. Test: `issue396_assistant_clip_edits_keep_the_limits_and_groups`
- **Verified:** 2026-12-16: mutation: add_clip without the 256-track limit → `issue396_assistant_clip_edits_keep_the_limits_and_groups` fails

### 398. A failed MCP server start is retried every frame (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `retry_at` keeps the time and the settings of a failed start; the start is tried again only after 250 ms for the same settings (at once for new ones).. Test: `issue398_a_failed_mcp_start_waits_before_trying_again`
- **Verified:** 2026-12-16: mutation: no wait after a failed start → `issue398_a_failed_mcp_start_waits_before_trying_again` fails

### 495. At "Navigate & play", an assistant can make undo steps and drop the person's Redo through view.volume_automation (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `command_level` gives `view.volume_automation` level 2.. Test: `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone`
- **Verified:** 2026-12-16: mutation: `view.volume_automation` out of `command_level`'s change list → `item85_the_allow_window_knows_what_cannot_be_undone` fails (a build of its own)

### 496. The Allow window promises Ctrl+Z for Waveform marker and rack commands that have no undo (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): In the Waveform editor `mcp_undoable` is false for `marker.*`, `rack.*` and `process.mark_audio` run through run_command.. Test: `issue496_waveform_marker_commands_are_not_promised_undo`
- **Verified:** 2026-12-16: mutation: Waveform marker and rack commands promised undo again → `issue496_waveform_marker_commands_are_not_promised_undo` fails

### 499. A request found stale near the time limit gets an empty 202 and the assistant waits for ever (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): A request found past `REPLY_WAIT` is answered with `refuse(.., "timed out")` instead of an empty reply.. Test: `issue499_a_stale_request_gets_an_error_answer`
- **Verified:** 2026-12-16: mutation: no answer for a stale request → `issue499_a_stale_request_gets_an_error_answer` fails

### 500. The Origin check accepts a local origin with no port (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `local_name` accepts a bare local name for an Origin only when the server is on port 80; a Host header may still leave its port out.. Test: `mcp::tests::only_this_computer_names_pass`
- **Verified:** 2026-12-16: mutation: a bare local origin accepted on any port → `only_this_computer_names_pass` fails (a build of its own)

### 502. Requests queued when MCP settings change are told "did not answer in time" (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Before the old server goes (settings changed), the requests left in its queue are answered with "MCP settings changed".. Test: By reading (no test can put a request in the server's queue without a real connection)
- **Verified:** 2026-12-16: code review: before the old server goes, `mcp_service` answers the requests left in its queue, the held ones and the one waiting for the person with "MCP settings changed" (`mcp.rs`, the settings-change branch)

### 597. A lane on a setting with a non-finite range gets "the effect is no longer there" (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `env_target` answers "no usable range to automate" for an effect lane whose stored range is not finite, before "no longer there".. Test: `issue597_a_lane_without_a_usable_range_says_so`
- **Verified:** 2026-12-16: mutation: `env_target` without the range check before "no longer there" → `issue597_a_lane_without_a_usable_range_says_so` fails

### 494. Automation on a plug-in setting is limited to 0 up to its current value (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-17, 0.36.10: `Effect::auto_params` gives a plug-in setting its own range from `plugins::info` where known. Test: `issue494_plugin_automation_uses_the_plugins_range`
- **Verified:** 2026-12-17: mutation: 0 up to the value again → the test fails

### 734. With Preferences open, the MCP access token is made anew and the server restarted every frame (Low)

- **Found:** 2026-12-17, while strengthening #465's test: the Allow button never appeared over Preferences
- **Fixed:** 2026-12-17, 0.36.11: `apply_prefs_live` keeps the running token when the window's copy has none, and `prefs_window` gives its copy the token the server made. Test: `issue734_preferences_keep_the_mcp_token`; also `tests_app::the_assistant_request_window_draws_no_egui_warning`, whose request-over-Preferences part now presses the Allow button instead of skipping it (#465)
- **Verified:** 2026-12-17: mutation: both token keeps removed → `issue734_preferences_keep_the_mcp_token` and the #465 test fail

### 391. get_changes misses edits once a file's history is full (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-20, 0.36.27: the rest: the change snapshot's session side holds the session's revision at its last step, and `session_push` records it with each new step, so a step at a full history named as the one before is listed. Test: `issue391_an_edit_at_a_full_history_is_listed` (now also the session side, through `note_changes`)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The change snapshot holds the open file's audio version, so an edit at a full history (step and count unchanged) is listed; the session side still compares the step, the count and the label (two same-named steps at a full session history can still be missed).. Test: `issue391_an_edit_at_a_full_history_is_listed`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `session_push` not recording the revision → the test fails

### 397. The MCP server accepts `Origin: null` (Low)

- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): a test sends a real HTTP request with `Origin: null` to a running MCP server (403), and with a local origin (past the check). Test: `issue397_the_server_refuses_origin_null`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Origin check no longer lets `null` through: it must name this computer and AudioCraft's port like any other origin.. Test: `mcp::tests::only_this_computer_names_pass`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `Origin: null` let through again at the server's check → the test fails

### 501. set_automation and set_curve mark the session changed when nothing changed (Low)

- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): the test runs `set_curve` twice through `mcp_call`: the second leaves the session saved. Test: `issue501_the_same_automation_again_leaves_the_session_saved`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): set_automation and set_curve leave the touch to `session_push`, which marks the session changed only when it records a step.. Test: `issue501_the_same_automation_again_leaves_the_session_saved`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: a touch put back before set_curve's `session_push` → the test fails

### 596. `clip: null` and `to_track: null` are now refused (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-20, 0.36.19: the rest (#735, then #740) is done. Tests: `issue596_a_null_clip_is_left_out`, `issue735_master_tools_take_a_null_clip_as_left_out`
- **Fixed:** 2026-12-17, 0.36.10: `clip` and `to_track` sent as null count as left out; another value that is no whole number is still refused. Test: `issue596_a_null_clip_is_left_out`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #735, whose rest #740 was proven today

### 735. Three MCP tools still refuse or ignore `clip: null` (the rest of #596) (Low)

- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)
- **Fixed:** 2026-12-20, 0.36.19: the rest (#740) is tested. Test: `issue735_master_tools_take_a_null_clip_as_left_out`
- **Fixed:** 2026-12-18, 0.36.12: `mcp_rack`, `env_target` (Master) and `show_lane` take `clip: null` as left out. Test: `issue735_master_tools_take_a_null_clip_as_left_out` (get_effects and set_automation on the Master; `show_lane` by reading)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #740 (proven today)

### 740. No test covers #735's `show_lane` change or a null clip on the File rack (the rest of #735) (Low)

- **Found:** 2026-12-20, commit `9e2fbe88` (medium `/code-review` of 01e44090..d139ad76, part 3)
- **Fixed:** 2026-12-20, 0.36.19: the #735 test also runs set_automation with a null clip on a track (its hidden volume lane is shown) and on the Master, and get_effects on the open file's rack with a null clip. Test: `issue735_master_tools_take_a_null_clip_as_left_out`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `show_lane`'s null check undone, and separately `mcp_rack`'s → the test fails

### 750. get_changes reports a Multitrack edit that never happened when the session is touched without a new step (Medium)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, parts 2-3); brought in by #391's fix (0.36.27)
- **Fixed:** 2026-12-20, 0.36.30: the change snapshot watches `session_steps`, which only `session_push` bumps when it really adds a step or renames the current one, not `session_hist_seen` (which the safety net moves on any touch). Test: `issue391_an_edit_at_a_full_history_is_listed` (also: a touch and two frames list nothing; its #391 checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the snapshot watching `session_hist_seen` again → the test fails

### 885. An assistant's run_script without an id runs with no Allow window (High)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `mcp_answer` checks the message's head (`request_head`, shared with `mcp_one`) before a script starts: a notification, a null or odd id and a missing jsonrpc run nothing. Test: `issue885_a_script_without_an_id_never_runs` (through the server's queue).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue885_a_script_without_an_id_never_runs: the tracks were deleted with no question.

### 888. A script's group colour with an __index function crashes or freezes AudioCraft (High)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: colours and points are read with raw gets, a colour before the run is held for the change, and every API function takes the run with `try_borrow` (`reading`, `editing`): an error, never a panic. Test: `issue888_metamethods_never_run_inside_the_api`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue888_metamethods_never_run_inside_the_api (3 parts): old code panics "RefCell already mutably borrowed"; non-raw colour read; non-raw point read.

### 886. Allow for run_script without code does not show or re-check the window's text (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.2: a batch that holds run_script, script.run or script.trial is refused before anything is asked, so the code shown is always the code that runs (with #936). Test: `tests_script::issue936_no_batch_runs_a_script`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue886_allow_is_for_the_text_that_was_shown; issue936_no_batch_runs_a_script. Repeat Last Command can't repeat a script (not repeatable), so no way round.

### 887. A trial run_script overwrites the Script window's text at the look-only level (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: a trial's code goes into the window only when the assistant may write there without asking (`mcp_writes_freely`); otherwise it runs and leaves the window alone. Test: `issue887_a_trial_leaves_the_window_alone`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue887_a_trial_leaves_the_window_alone.

### 889. A read-only script run during playback moves the playhead back and renames the last undo step (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: a finished run is compared with the session as it was at its start; the playhead, the selection and folding are applied only where the script set them, and make no undo step (`ScriptReport::undo_step`). Test: `issue889_a_reading_script_changes_nothing_while_playing`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue889_a_reading_script_changes_nothing_while_playing.

### 890. A very long mistyped name in a script freezes the window (did_you_mean) (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: no suggestion for a name over 64 characters, and errors shorten names (`no_such`, one helper for the five copies). Test: `issue890_891_898_long_texts_never_hold_the_window`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): the old test hangs (killed at 120 s); issue890_891_one_call_is_short_at_smaller_sizes: 9.4 s undone.

### 891. A plain string.find in a script can freeze the window for hours (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: a plain `string.find` and `string.split` run in AudioCraft with a linear-time search (`memchr`, already vendored) and the same results; `find`, `match`, `gmatch` and `gsub` refuse a pattern with a `[set]` whose length times the text's passes 2^28 (Luau's set loop has no pause either). Test: `issue890_891_898_...`, `issue891_searches_give_luaus_results`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): the same two tests (3 parts: find 3.0 s, split 5.7 s, [set] 15.6 s undone). the old test's [set] case never showed the freeze (its set does not hold the text's letter); the new one does.

### 892. clip:copy and split go past the script's memory limit (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the clips a run copies or splits off may need 64 MB (`Clip::mem_bytes`, `count_clip`); past it the run stops and nothing is applied. Test: `issue892_copied_clips_have_a_memory_limit`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue892_a_few_big_copies_reach_the_limit (150 copies, so it is safe to undo). the old test was never undone by the fixer.

### 894. After a script adds, moves or removes tracks, another track is selected (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the selected track is found again by its id; one that is gone hands over to the one the script's copy selects. Test: `issue894_the_same_track_stays_selected`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue894_the_same_track_stays_selected.

### 895. An assistant's script can be applied after its request timed out (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the job keeps when its request arrived (`ScriptReply`); past `REPLY_WAIT` a running script is stopped and a finished one is not applied. Test: `issue895_a_late_script_is_never_applied`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue895_a_late_script_is_never_applied; new issue895_the_wait_counts_from_the_request (2 parts). the old test set the arrival time by hand, so passing it on from the request was untested.

### 896. run_script skips the rate limit, the argument check and the Save Changes check (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the checks of `mcp_call` are one function (`mcp_admit`), which `mcp_answer` calls for run_script too. Test: `issue896_run_script_passes_the_same_gate`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue896_run_script_passes_the_same_gate. undone as one gate; fails at its first check.

### 897. The Allow window shows a script's code before invisible characters are made visible (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.2: every text in the Allow window goes through one cleaner (`one_line`; with #937, #938). Test: `tests_script::issue937_938_no_text_hides_in_the_allow_window`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue897_the_allow_window_shows_what_runs (3 parts: code, name, other text).

### 898. A script's error text has no size limit (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `error_text` keeps 4000 characters and says how long it was. Test: `issue890_891_898_long_texts_never_hold_the_window`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue890_891_898_...: 8,000,000 characters undone.

### 899. track.group and track:send go by name: two groups or busses with one name are mixed up (Low)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: a group goes by its id (`Session::set_track_group`), a bus by its place. Test: `issue899_groups_and_busses_go_by_themselves`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue899_groups_and_busses_go_by_themselves (2 parts: group, send).

### 904. add_volume_point and add_pan_point straighten the whole curve (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: one keyframe goes in with `curves::insert_key` (`op_add_keyframe`); the others keep their handles, and the 2,000 limit is gone. Test: `issue904_a_new_point_keeps_the_curves`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue904_a_new_point_keeps_the_curves fails at the 2,000 limit first; new issue904_one_point_straightens_nothing shows the lost curves.

### 907. set_track with a group moves the track but answers with the old index (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: set_track's answer names the track's new index, and the description says that indices can change. Test: `issue906_907_908_picks_and_answers_follow_the_tracks`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue906_907_908_.... the tool's description was read: it says that indices change.

### 908. Grouping a track from the assistant leaves rack picks on another track (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `forget_track_picks` when set_track changed the order; also after Group Tracks, a dragged track or group, and an undo that moves tracks (the same gap). Test: `issue906_907_908_picks_and_answers_follow_the_tracks`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue906_907_908_... (3 parts: set_track, Group Tracks, undo); new issue908_a_dragged_track_or_group_lets_the_rack_picks_go. the drag had no test; undone it fails at the dragged track, the group half runs only with the fix.

### 909. run_script is announced as harmless and safe to repeat (Low)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the `runs` annotations. Test: `issue909_run_script_is_announced_truthfully`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue909_run_script_is_announced_truthfully.

### 936. A batch that writes the script and runs it shows the wrong code in the Allow window (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: a batch that holds run_script, script.run or script.trial is refused before anything is asked, so the code shown is always the code that runs. Test: `tests_script::issue936_no_batch_runs_a_script`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue936_no_batch_runs_a_script.

### 937. The Allow window shows track and clip names with invisible characters as they are (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: track, clip, effect and file names go through the cleaner the code uses (`one_line`). Test: `tests_script::issue937_938_no_text_hides_in_the_allow_window`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue937_938_... (4 parts: track, clip, effect, script names). the envelope's label and the previewed file's name: read only.

### 938. The Allow window shows list and object arguments with invisible characters as they are (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: lists and objects, their argument names and ids that name nothing go through the same cleaner (`one_line`). Test: `tests_script::issue937_938_no_text_hides_in_the_allow_window`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue937_938_... (2 parts: values, argument names).

### 970. An assistant's edit can hit the wrong track when a late file lands (Medium)

- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Fixed:** 2026-12-31, 1.7.6: no track is removed for a file that failed (#980), and a held edit is compared only with what it names itself (#985, #986). Test: `tests_script::issue970_a_held_edit_finds_the_track_it_was_meant_for`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue970_...: the held edit changes the track that moved there.

### 980. An assistant's edit can hit the wrong track when a file fails and its track is removed (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: with #978: no track is removed, so no number changes. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_groups::issue978_... and files_go_where_...: the track is gone, later numbers drop by one.

### 986. Held edits that name no track are refused when the person reorders tracks (Low)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.7: an edit that names nothing by a number still runs after the person reorders tracks, but not in another session, file or editor (#990). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`, `issue970_a_held_edit_finds_the_track_it_was_meant_for`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue970_...: refused though what it names did not move.

### 988. An assistant that redraws an automation lane can have its values cut to a smaller range (Medium)

- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Fixed:** 2026-12-31, 1.7.8: no value of a redraw, or of a keyframe added, is cut to a guessed range: while nobody knows how far a setting goes, the values given widen it (`EnvRef::make_room`), and AudioCraft's own effects have the range of their knobs (#995). Test: `tests_fxcraft::issue988_a_lane_drawn_anew_keeps_its_values`, `issue995_a_lane_reaches_where_its_knob_does`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_fxcraft::issue988_...: 5 and 3 cut to 1 (both parts undone); a keyframe of 7 cut to 5 (one part).

### 990. An assistant's held edit can run in another session when the person switches meanwhile (Medium)

- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Fixed:** 2026-12-31, 1.7.8: what a waiting command works on comes from one table of every command (`commands::works_on`), not from the editor on screen (#996, #997). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (22 cases, each held by a drag and waiting for Allow, sent as real messages).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue990_... (session, file, editor; and the check when held and at Allow: 5 parts). see P3.

### 996. An allowed or held Apply Effects Rack can process a different file (Medium)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2026-12-31, 1.7.9: Play Selected File and Repeat Last Command are entered with what they work on (#1007, #1008). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue990_...: rack.apply runs on the other file.

### 997. Session commands sent from the Waveform editor are refused needlessly or run in another session (Medium)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2026-12-31, 1.7.8: see #996: Mute All and the other session commands go by the session, whichever editor is on screen, and the Allow question names the selection and the playhead of what the command works on. Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (it reads the question too), `issue996_every_command_says_what_it_works_on`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue990_...: mute_all refused for another file. the other half (another session) was not reached: the table stops at its first failure.

### 1007. An allowed or held Play Selected File can play a different file, or be refused needlessly (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2026-12-31, 1.7.9: Play Selected File is checked by the file it would play, or that it would stop one, from the function the command and the button use too (`App::preview_next`), and the Allow question names that file. Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (another file picked, another file current, a file started meanwhile; held and waiting for Allow).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue990_... (2 parts: the file, its name in the question).

### 1008. An allowed or held Repeat Last Command can edit a different file from the Multitrack editor (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2027-01-01, 1.8.1: in a batch Repeat Last Command comes first or not at all (#1018), and it is not refused for a change the person allowed before it (#1019). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`, `issue1018_a_batch_does_what_the_window_says`, `issue1019_an_allowed_change_refuses_none_behind_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue990_... (3 parts: what it works on, which command, its name in the question).

### 1018. In a batch, the Allow window can name another command for Repeat Last Command than the one that runs (Medium)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.1: Repeat Last Command and Play Selected File are refused in a batch after a call that is more than looking, with a message that says to send them alone or first, before the person is asked (`mcp::batch_refused`). Test: `tests_script::issue1018_a_batch_does_what_the_window_says`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1018_.

### 1019. An assistant's Repeat Last Command is refused after the person allowed its own earlier edit (Medium)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.2: #1022 and #1023 did the rest.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1019_... (3 parts: text after an allowed change, text when the window appears, places).

### 1022. With Allow all, a waiting edit can change another clip, track or effect than it was sent for (Medium)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.3: #1031 and #1034 to #1038 did the rest: one rule for what a waiting edit means (`mcp::Meant`, `App::own_call`). Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `issue1022_a_waiting_number_never_means_another` (4 parts: numbers taken anew; the check at Allow, held/round, batch). new gaps beside it: N1, N2.

### 1023. The person's own change can turn a waiting set_curve into an edit of another keyframe (Medium)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.3: #1031 and #1034 did the rest: a keyframe of an envelope the assistant drew anew is taken from that, and a lane's slot is remembered whether anything is in it or not. Tests: `tests_script::issue1023_a_waiting_curve_stays_with_its_keyframe`, `issue1022_a_waiting_number_never_means_another`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1023_... (2 parts: keyframe, lane).

### 1032. A batch or a round with many set_curve calls can freeze the window (Medium)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: a call ahead looks only at what it can have changed (what is open, and numbers that counted nothing yet), no longer at everything all waiting edits act on, and a keyframe is looked up without copying the session. Test: `tests_script::issue1032_a_long_batch_looks_once_for_each_edit` (counts the looks: 200 edits take less than five times what 50 take).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1032_...: 4,775 looks for 50, 64,100 for 200. that a look copies no session: READ (the test counts looks, not copies).

### 1034. A waiting edit for an effect that is not in the rack yet can write on the person's own effect (Medium)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: a lane's slot is remembered whether anything is in it or not (`Place::Lane`), by its key `fx.N.`; an effect of the person's that comes into it is not what the edit was sent for. Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `issue1022_a_waiting_number_never_means_another` (2 parts), one of them the issue's own case: the person's effect gets the keyframes.

### 1035. A waiting set_automation that names a setting by its label can land on another effect of the same name (Medium)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: a setting named by its label becomes its key when the edit arrives, in the request itself, so it runs on the effect that had the name then; the Allow window says both. Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `issue1022_a_waiting_number_never_means_another`. names of busses and files: N3.

### 985. An assistant's held clip edit is refused although its clip did not move (Low)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2027-01-02, 1.8.4: a waiting script counts every slot of every track's rack too, and the pan and volume keyframes, groups and markers (`waiting::places_of_script`); the rule stands once, at the top of `src/waiting.rs`: all that an edit can depend on is settled when it comes in (`arrive`) and compared before it runs (`still_there`). Test: `tests_script::issue985_a_waiting_script_counts_effects`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes: `issue985_a_waiting_script_counts_effects` for the slots; for the keyframes, groups and markers the new test `issue985_a_script_counts_points_groups_and_markers`. Names in a script: see #1048.

### 1031. An assistant that rewrites an envelope and then curves one of its keyframes is refused (Medium)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-02, 1.8.4: a number that counted nothing is for what an edit ahead made, never for what was there before and only moved to that number (`was_there`); the rule stands once, at the top of `src/waiting.rs`: all that an edit can depend on is settled when it comes in (`arrive`) and compared before it runs (`still_there`). Test: `tests_script::issue1031_a_number_that_something_moved_to_is_not_new`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes: `issue1031_a_number_that_something_moved_to_is_not_new`, and the new tests `issue1031_a_clip_or_an_effect_that_moved_is_not_new` and `issue1031_a_keyframe_that_moved_is_not_new`.

## Files: open, import, export (173: 9 High, 81 Medium, 83 Low)

### 92. A partly unreadable session opens empty and saved (High)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest is item 222. Test: see #222
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Unknown enum variants are refused (`check_session_parts`), but unknown struct fields are dropped and wrongly typed fields fall back to defaults (#222). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 94. Save As .sesx drops the Master rack and Track EQ (High)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 218 and 273. Test: see #273
- **Fixed:** 2026-12-04, commit `e1bd92e8`. .sesx keeps the Master rack and mute, Track EQ and the metronome, but the compatibility window now opens on every save (#218) and slot Mix is still lost (#226). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 106. Export overwrites the open source file (High)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 221: disk identity) is fixed; Export checks every open file's identity. Test: see #221
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Export refuses an open file's path, but only by text: another spelling of the same path gets past (#221). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 107. Save Selection As over the open file (High)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 221) is fixed; Save Selection As checks every open file's identity. Test: see #221
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Save Selection As refuses an open file's path, but only by text (#221); Save As has no guard at all (#234). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 218. The compatibility window blocks every .sesx save (item 94's fix) (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 273. Test: see #273
- **Fixed:** 2026-12-04, commit `ff4c6c64`: Track EQ and the metronome no longer open the window; conversion leaves clip groups out, so nothing is left to ask. Test: `tests_review::item218_no_compatibility_window_for_what_needs_no_conversion`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 234. Save As over another open file (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 277. Test: see #277
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `save_file` refuses a path that is another open file (`open_file_at_write_except`). Test: `tests_review::item234_save_as_never_writes_over_another_open_file`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 284. Saving as .sesx drops clip groups without a word (High)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Fixed:** 2026-12-05, commit `8617e7b0`: clip groups are written in AudioCraft's own element (`<audiocraftClipGroup group=…/>` in each grouped clip) and read back. Test: `tests_review::item284_sesx_keeps_clip_groups`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 399. A damaged workspaces.json crashes AudioCraft on start (High)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-09, commit `44676c6f`: `Workspaces::parse_lenient` returns the default workspaces for JSON that is no object (`[1]`, `5`, `true`) before indexing it. Test: `tests_review::issue399_a_workspaces_file_that_is_no_object_reads_as_default`
- **Verified:** 2026-12-09: `tests_review::issue399_a_workspaces_file_that_is_no_object_reads_as_default` fails with the fix undone in a copy of main at `84fa68f5`

### 14. Opening a WAV reads the whole file again on the UI thread (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the WAV metadata reader walks the chunk headers with seeks and reads only the LIST body; it runs on the import worker with the BWF check. Test: `tests_review::item14_wav_metadata_reads_only_the_headers`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 15. Every MP3/AAC export uses the same temporary WAV (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Note:** 2026-12-07 01:46 UTC: read: each export's temporary WAV is named with the process id and a counter (`src/audio.rs`); not tested, it needs FFmpeg to encode.
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Each MP3/AAC export gets its own temporary WAV; confirmed complete by round 2, part 1.
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 32. Mixdown and export grow with no memory check (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: every mix render checks the memory it needs first (`session::mix_room`) and says so instead of growing until the program ends; the result is reserved once. Test: `tests_app::a_mix_that_cannot_fit_is_refused`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 34. Effect settings from session files are not range-checked (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 184) is fixed. Test: see #184
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Size fields are limited on native and `.sesx` loads (`Effect::sanitized`, `dsp::safe_value`), but the new limits clamp Phaser and Analog Delay feedback wrongly: #184 (round 2, part 1).
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 36. Video export writes over the target in place (Medium)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the video export writes to a `.partial` file beside the target and moves it over only on success; the source check uses disk identity. Test: `tests_review::item36_a_failed_video_export_keeps_the_old_file`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 55. A huge length in a header reserves memory unchecked (macOS) (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a header's length reserves no more than the file can hold (uncompressed), fallibly; an overstated capacity is trimmed. Test: `tests_review::item55_a_huge_claimed_length_reserves_only_what_the_file_holds`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 93. Huge ids in a session overflow `next_id` (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 227) is fixed. Test: see #227
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Huge ids no longer overflow, but group ids are left out of `next_id` (#227). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 95. Native sessions save bare relative names (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: native sessions write media beside the session as `./name` (`library::dot_slash`, shared with the .sesx writer). Test: `tests_rules::p3_native_sessions_write_media_beside_the_session_as_dot_slash`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 96. Video duration from the header sizes allocations (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a video duration that is infinite, negative or past two days is refused; timeline audio is padded at most 5 s past what was decoded; the silent track is allocated fallibly. Test: `tests_review::item96_absurd_video_headers_are_not_trusted`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 98. Export bit rate ignored (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Note:** 2026-12-07 01:46 UTC: read: the chosen kbps reaches FFmpeg's `-b:a` (`save_with_meta_kbps`); not tested, it needs FFmpeg to encode.
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The chosen bit rate is used; confirmed complete by round 2, part 1.
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 99. Export drops text after a dot (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. "take.2" keeps its name; confirmed complete. Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 100. Bounce renders through the Master and mutes the bus (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a bounce leaves out the Master's rack, fader and automation, and the bounced track goes straight out (output Master, send off), so a bus-routed track is heard. Test: `tests_app::bounce_takes_the_track_alone_not_the_master`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 101. Metronome baked into exports (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Export, mixdown and bounce clear the metronome and the pre-render turns it off; confirmed complete by round 2, part 1.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 103. Parallel imports each pass `ensure_room` (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: at most two files decode at once (`imports::DecodeSlot`), so each one's memory check means something. Test: `imports::tests::only_a_few_files_decode_at_once`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 104. Native sessions: rate, bits and heights unchecked (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 225) is fixed. Test: see #225
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Rate, bits, heights and clip times are made safe on load, but gains are not (#225). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 105. Session open decodes on the UI thread (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Was:** Fixed in part, see #291 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a session's media open at once as placeholders and decode in the background; their clips sound when each arrives, and a file that can't be read becomes an offline placeholder with the reason in Relink Media. Test: `tests_rules::a_source_there_but_unreadable_says_why`, `tests_app::a_session_opens_after_its_library_folder_moves`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 108. Settings import is overwritten; settings export carries secrets (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the settings export leaves out the hand-over file and blanks every token; the import never writes a hand-over file and loads preferences, workspaces and recent files into the running app (the token stays this computer's). Test: `tests_review::item108_settings_bundles_carry_no_secrets`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 111. A bad workspace entry wipes every workspace (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 220) is fixed. Test: see #220
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Workspaces are read entry by entry, but a failed read still loses everything (#220) and one unknown tab resets the whole live layout (#223). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 117. A replaced session's files stay open (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (reported by the user; cause found by reading the code)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 219) is fixed; files a session brought in close with it (item 259). Test: see #219
- **Fixed:** 2026-12-04, commit `e1bd92e8`. A replaced session's media close, except on New Session's failed-folder branch (#219). Round 2, part 4.
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 150. One unreadable value in preferences.json resets every preference (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 220) is fixed. Test: see #220
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Preferences are read entry by entry, but a failed read (non-UTF-8 byte, a scanner's lock) still loses everything (#220). Round 2, part 4.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 195. Export and video import search for FFmpeg differently (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Was:** Fixed in part, see #300 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: export finds FFmpeg in video import's order: the chosen one, the chosen folders, bundled and downloaded builds, then PATH. Test: `tests_review::item195_export_finds_the_decoder_video_import_finds`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 220. Unreadable preferences or workspaces files are overwritten with defaults (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest: one bad entry in a list or map setting (a shortcut override) keeps every other entry. Test: `tests_review::item220_one_bad_shortcut_keeps_the_others`
- **Fixed:** 2026-12-05, commit `8617e7b0`: a settings file with non-UTF-8 bytes is read lossily and kept as `.json.bad`; one that can't be read is never written over this run; a nested setting with one bad entry is still reset whole. Test: `tests_review::item220_unreadable_settings_are_never_thrown_away`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 221. The open-file guards compare path text (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: write guards use `library::may_be_same_file` (disk identity when the target exists). Test: `tests_review::item234_save_as_never_writes_over_another_open_file`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 222. Unknown fields and wrong types in native sessions are dropped silently (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a wrongly typed rate, bits, mix, master gain or name refuses the session; settings this build doesn't know are listed in a message when it opens (an older removed field reads the same way, so they are not refused). Test: `tests_review::item222_wrong_types_refuse_and_unknown_settings_are_listed`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 224. Offline placeholders are made for every listed file, unlimited (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: missing media no clip uses gets no placeholder; placeholders hold 16 samples. Test: existing session tests
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 225. Native session gains are unlimited (item 104's fix) (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `sanitize_loaded` limits master, track, send, Track EQ, clip and metronome gains and pans. Test: `tests_review::item225_loaded_gains_are_limited`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 226. .sesx loses effect slot Mix (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: each slot's Mix is written as `audiocraftMix` and read back within 0..1. Test: `tests_review::item226_sesx_keeps_slot_mix_and_group_ids_stay_unique`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 227. Group ids are left out of `next_id` on load (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: both loaders count clip-group ids in `next_id`. Test: `tests_review::item226_sesx_keeps_slot_mix_and_group_ids_stay_unique`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 228. Insert Files places clips before their import finishes (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Insert Files queues a still-decoding file in `pending_placements`. Test: none (needs a decoding import)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 230. Video audio rate from the stream line is unlimited (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a video's sound rate is kept within 1000..768000 Hz. Test: `tests_review::item96_absurd_video_headers_are_not_trusted`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 236. Bounce freezes the window (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Bounce renders as a background job with progress and Cancel; the new track and its clip are placed when it is done, in the session it came from. Test: `tests_app::bounce_runs_in_the_background_and_places_its_clip`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 259. Opening a session closes files you are editing, with their undo history (Medium)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Was:** Fixed in part, see #307 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: only files a session brought in when it opened close with it; never the file on screen in the Waveform editor or one with undo steps. Test: `tests_app::a_new_or_opened_session_closes_the_last_sessions_media`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 262. The Batch Processor overwrites inputs and its own outputs (Medium)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Batch Processor never writes over an existing file (an input, an open file, an earlier or same-run output): a free name instead. Test: `tests_review::item262_batch_outputs_never_overwrite`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 273. Clip groups: the save window still returns; Preview Conversion deletes them (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Was:** Fixed in part, see #284 (that one is fixed too)
- **Fixed:** 2026-12-04, commit `c11a0041`: clip groups never open the compatibility window and the conversion keeps them (they are simply not written). Test: `tests_review::item218_no_compatibility_window_for_what_needs_no_conversion`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 277. Ctrl+S refused when a file is open under two spellings (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Was:** Fixed in part, see #285 (that one is fixed too)
- **Fixed:** 2026-12-04, commit `c11a0041`: Save to the file's own path skips the open-file guard (`save_file_at`). Test: `tests_review::item277_save_to_its_own_path_is_never_refused`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 283. Opening a file on a slow share freezes the window (Medium)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Was:** Fixed in part, see #299 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: opening a file asks the disk nothing: an import's worker looks the identity up (`ImportEvent::disk_id`), other files when a write guard first needs it. Test: `tests_rules::p2_write_guards_never_ask_other_volumes_or_the_interface_at_open`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 291. Renders right after opening a session can be silent (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 306. A replaced session's failed media opens Relink over the new one (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 307. Opening a session still closes the on-screen Waveform file (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 97. Video audio import doubles memory unchecked (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-07, in 0.25.9 (see CHANGELOG): the rest of it was #317, fixed in the same change: long videos decode their parts straight into the joined channels. Test: `tests_review::issue317_video_parts_decode_into_the_joined_channels`
- **Verified:** 2026-12-08: through #317's test (the rest of this issue was #317)

### 370. Saving a 32-bit integer file as AIFF or FLAC writes it at 16 bits (Medium)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-09, commit `44676c6f`: AIFF and FLAC write 32-bit files at 24 bits (any depth of 24 or more), not 16. Test: `tests_review::issue370_32_bit_files_go_to_aiff_and_flac_at_24_bits` (by size: the reader reports every AIFF and FLAC as 32-bit, #590)
- **Verified:** 2026-12-09: `tests_review::issue370_32_bit_files_go_to_aiff_and_flac_at_24_bits` fails with the fix undone in a copy of main at `84fa68f5`

### 407. The suggested export name can put the file outside the chosen folder (Medium)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-09, commit `44676c6f`: `ExportOpts::path` makes the name one plain file name (`library::safe_file_stem`), so separators and `..` never lead outside the chosen folder. Test: `tests_review::issue407_the_export_name_stays_in_its_folder`
- **Verified:** 2026-12-09: `tests_review::issue407_the_export_name_stays_in_its_folder` fails with the fix undone in a copy of main at `84fa68f5`

### 517. Convert for Audition and Preview Conversion throw away bent fade shapes (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: Convert for Audition (and Preview Conversion) keeps each clip's fade shapes (`fin_shape`, `fout_shape`) when it resets the curves. Test: `tests_review::issue517_convert_keeps_bent_fades`
- **Verified:** 2026-12-09: `tests_review::issue517_convert_keeps_bent_fades` fails with the fix undone in a copy of main at `84fa68f5`

### 518. A session file can hold racks longer than the window shows and any number of EQ bands (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `sanitize_loaded` cuts track, clip and Master racks to `rack::MAX_SLOTS` and the Track EQ to `MAX_EQ_BANDS` (32). Test: `tests_review::issue518_522_a_loaded_session_is_cut_to_the_limits`
- **Verified:** 2026-12-09: `tests_review::issue518_522_a_loaded_session_is_cut_to_the_limits` fails with the fix undone in a copy of main at `84fa68f5` (the rack limit; the keyframe limit is #522, #599, #600)

### 519. Ripple-deleting overlapping clips moves the later clips by the wrong amount (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `ripple_delete_clips` merges the deleted clips' ranges per track into one union and closes each merged range once (clips and automation). Test: `tests_review::issue519_ripple_delete_of_overlapping_clips_closes_their_union`
- **Verified:** 2026-12-09: `tests_review::issue519_ripple_delete_of_overlapping_clips_closes_their_union` fails with the fix undone in a copy of main at `84fa68f5`

### 520. Splitting a grouped clip leaves its right half out of the group (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `split_clip` puts the right half in the left half's group. Test: `tests_review::issue520_a_split_keeps_both_halves_in_the_group`
- **Verified:** 2026-12-09: `tests_review::issue520_a_split_keeps_both_halves_in_the_group` fails with the fix undone in a copy of main at `84fa68f5`

### 401. A pan of ±1 % reopens from .sesx as hard right or left (Medium)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-09, commit `44676c6f`: a .sesx written by AudioCraft (`appBuild="AudioCraft ..."`) has its pans read as whole percent at every size. Test: `tests_review::issue401_402_sesx_keeps_small_pans_and_loud_volumes`
- **Verified:** 2026-12-09: `tests_review::issue401_402_sesx_keeps_small_pans_and_loud_volumes` fails with the fix undone in a copy of main at `e197d021` (track pans and volumes; clip pans are not in the test)

### 402. Volumes above +12 dB come back at the wrong level from .sesx (Medium)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-09, commit `44676c6f`: a .sesx written by AudioCraft has its volumes read as linear gain at every level. Test: `tests_review::issue401_402_sesx_keeps_small_pans_and_loud_volumes`
- **Verified:** 2026-12-09: `tests_review::issue401_402_sesx_keeps_small_pans_and_loud_volumes` fails with the fix undone in a copy of main at `e197d021`

### 358. A decoder download that can't be put in place deletes the build already there (Medium)

- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Fixed:** 2026-12-11, commit `614d5152`: `swap_in` moves the old build aside (`.<id>.old` beside it), moves the new one in, and deletes the old one only then; when the move fails it puts the old one back and removes the staging folder. Test: `issue358_359_a_new_decoder_replaces_the_old_only_when_it_works`
- **Verified:** 2026-12-12: mutation: the old build deleted instead of moved aside in `swap_in` → `issue358_359_a_new_decoder_replaces_the_old_only_when_it_works` fails

### 359. A downloaded decoder that doesn't run still replaces a working one (Medium)

- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Fixed:** 2026-12-11, commit `614d5152`: `install_checked` checks that the staged build runs (`usable`) before `swap_in` touches the old one; `download_with` no longer checks afterwards. Test: `issue358_359_a_new_decoder_replaces_the_old_only_when_it_works`
- **Verified:** 2026-12-12: mutation: `swap_in` skips the `runs` check → `issue358_359_a_new_decoder_replaces_the_old_only_when_it_works` fails

### 351. On Linux a downloaded FFmpeg build can be ignored afterwards (Medium)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-11, commit `614d5152`: After unpacking, `no_shared_write` takes group and world write off everything below the staging folder (links left as they are), so `trusted()` accepts the build. Test: `issue351_507_a_build_unpacked_under_umask_002_is_trusted` (Unix; runs on Linux CI)
- **Verified:** 2026-12-12: code review + Linux CI (run of `614d5152`): `install_checked` runs `no_shared_write(&stage)` after tar and before `swap_in` (`src/ffmpeg.rs:738`); `issue351_507_a_build_unpacked_under_umask_002_is_trusted` (Unix) passes on Linux

### 371. A file that fails partway through decoding opens as if complete (Medium)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-11, commit `614d5152`: `audio::take_blocks` (the decode loop, split out of `load`) returns why only part was read (an error after some audio, or skipped reads) and `LoadedFile`/`PreparedImport` carry it as `partial`; the import shows a message and sets `AudioFile::partial_read`; `save_file_at` refuses a plain Save over the file's own path while it is set (Save As can, asking before replacing); `mark_saved` clears it. Test: `issue371_a_read_that_stops_halfway_is_flagged_and_save_keeps_the_original`
- **Verified:** 2026-12-12: mutation: Save writes over a partly read file (`partial_read` check removed from `save_file_at`) → `issue371_a_read_that_stops_halfway_is_flagged_and_save_keeps_the_original` fails; `take_blocks` is tested directly. The line that sets the flag on import (`src/app.rs:2417`; `src/relink.rs:361` for Relink) was read: no test opens a file that fails partway

### 400. Imported settings choose which program AudioCraft runs as the video decoder (Medium)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-11, commit `614d5152`: `import_settings` puts this computer's `LOCAL_PREFS` (decoder exe, folder, repos; MCP enabled, level, confirm, port, rate) back into an imported preferences.json (or leaves them out), and Import Application Settings restores them in the running prefs after loading. Test: `issue400_imported_settings_keep_this_computers_decoder_and_mcp`
- **Verified:** 2026-12-12: mutation: `keep_local_prefs` not called on import → `issue400_imported_settings_keep_this_computers_decoder_and_mcp` fails (`mcp_enabled` came from the file)

### 404. Relinking a file can throw away edits made while its audio is read (Medium)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-11, commit `614d5152`: `extra.relinks` keeps the file's audio version at the request; `finish_relink` refuses (noted in the row) when the version changed meanwhile. Test: `issue404_an_edit_during_a_relink_survives`
- **Verified:** 2026-12-12: mutation: the relink ignores the version (`edited` always false) → `issue404_an_edit_during_a_relink_survives` fails

### 600. A hostile session can still run AudioCraft out of memory through many clips with keyframes (#522 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: `sanitize_loaded` then counts every envelope's keyframes (`Session::each_envelope`) and thins each in proportion when the total passes `MAX_SESSION_KEYFRAMES` (200,000), keeping at least its ends. Test: `issue600_a_sessions_keyframes_stay_within_the_total`
- **Verified:** 2026-12-12: mutation: the session-wide keyframe limit removed → `issue600_a_sessions_keyframes_stay_within_the_total` fails

### 601. File > Close still breaks Undo for a file an undo step uses (#521 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-09, commit `f51ebda9`: `close_file` refuses (with a message) while a session history step's clips use the file; closing the session first clears the history, so Close Session and Media still closes it. Test: `issue601_close_keeps_a_file_undo_needs`
- **Verified:** 2026-12-12: mutation: `close_file` ignores the session history → `issue601_close_keeps_a_file_undo_needs` fails

### 8. Recent files and workspaces are not written atomically (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. workspaces.json and recent.json are written atomically; confirmed complete. Round 2, part 4.
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 11. Paths with non-UTF-8 names change when saved (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the system opener and Explorer get the path as it is (`OsString`, never `display()` text), and Open Recent leaves out a name that is no valid Unicode instead of saving it changed. Test: `tests_review::item11_68_odd_names_are_never_changed`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 16. AIFF files over 4 GB are written with wrong sizes (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `aiff_bytes` returns an error when the file would pass AIFF's 32-bit sizes (`audio::aiff_fits`). Test: `tests_review::item16_aiff_past_4_gb_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 17. iXML metadata breaks a float WAV over 4 GB (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `add_ixml` adds to a plain RIFF file only, as `add_bext` and `add_info` do: an RF64 file keeps its size marker. Test: see #54 (same helpers)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 21. `load` trusts the decoder's sample rate; 0 Hz would crash `resample` (hardening) (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `audio::load` refuses a file that states 0 Hz with a message. Test: `tests_review::item21_a_zero_sample_rate_file_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 37. A very tall video makes thumbnail frames gigabytes (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `scaled_size` keeps a thumbnail at most four times as tall as wide and 4096 pixels. Test: `tests_review::item37_tall_video_thumbnails_are_capped`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 54. Metadata pushes a WAV over 4 GB unchecked (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the metadata helpers use `audio::riff_size`, and a WAV whose metadata takes it past 4 GB is refused with a message before anything is written. Test: `tests_review::item54_a_wav_past_4_gb_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 56. A damaged peak-cache file reserves memory before reading (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: each level's length must follow from the level before it and its bytes must be there before anything is reserved (`peakcache::decode`). Test: `tests_review::item56_a_damaged_peak_cache_is_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 62. `has_bext` reports a chunk that isn't there (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `has_bext` walks the RIFF chunk headers (`audio::wav_has_chunk`). Test: `tests_review::item62_bext_is_a_chunk_not_bytes`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 68. Hand-over changes non-UTF-8 names (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a start whose file names are not valid Unicode opens them itself instead of handing them over as changed text. Test: `instance::tests::an_odd_name_is_opened_here`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 71. `forget()` is not atomic (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `forget` checks the pid just before and removes the record (`forget_at`); another AudioCraft's record is left as it is. Test: `instance::tests::forget_leaves_another_record`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 102. Import worker panics are never reported (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the import worker catches a decoder's panic and sends an error, so the file never waits for ever. Test: `tests_review::item102_a_panicking_import_is_reported`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 109. Fades and hidden ranges are quadratic (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `effective_fades` and `hidden_ranges` compare each clip only with those starting inside it, found in start order (`by_start`), keeping the old results (the latest pair in list order wins). Test: `tests_review::item109_fades_and_hidden_ranges_in_start_order` (against the old pairwise code, and 20 000 clips)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 110. Session files have no size limit (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: session files are read through `library::read_session_bytes`, which refuses one over 256 MB by its size, unread (the Open Recent entry stays). Test: `tests_review::item110_huge_session_files_are_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 112. Relink to an already-open file (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: relinking to a path already open as another file (rule P2) points the clips at that file and closes the offline entry. Test: `tests_review::item112_relink_to_an_open_file_uses_it`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 113. `append` and zero-channel audio (hardening) (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `append` with audio that has no channels keeps the first part. Test: `tests_review::item113_appending_no_channels_keeps_the_audio`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 114. Export never writes markers (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: with "Include markers and other metadata", a WAV export writes the file's markers (a mixdown: the session's within its range) as `cue ` points with `labl` names and `ltxt` lengths for regions. Test: `tests_review::item114_exported_wavs_carry_their_markers` (read back with craft-audio's marker reader)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 115. Close prompts skip sessions without clips (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: every close asks by one rule, `Session::worth_asking`: unsaved and holding clips, effects, a bus, or saved before. Test: `tests_review::item115_a_mixing_template_is_asked_about`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 116. Cancel shown where it cannot work (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: Cancel shows only while the job renders or converts (`ExportJob::can_cancel`); a job with nothing to render starts in its writing stage. Test: `tests_review::item116_cancel_only_where_it_works`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 219. New Session's failed-folder branch keeps the old media (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: New Session's failed-folder branch releases the old session's media too. Test: none (needs a folder that can't be made)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 223. An unknown panel tab resets the whole layout (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a tab this build doesn't know is dropped from its group (empty groups go too), the rest of the layout and that workspace stay; the `.json.bad` copy is written once and never overwritten. Test: `tests_review::item223_an_unknown_tab_leaves_the_rest_of_the_layout` (and item 111's test, updated)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 232. Video import events carry no job id (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: every video import event carries its job number; `drain` drops events of a replaced import, so its Done never removes the new one's cancel flag and its late frames are never taken. Test: `tests_review::item232_a_replaced_video_import_is_ignored`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 233. Open Recent is lost on a bad read (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: recent.json is read entry by entry (`recent_from_text`, strings kept), and a list that could not be read is never written over (`RECENT_UNREAD`). Test: `tests_review::item233_recent_keeps_good_entries`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 235. Workspace ids overflow on `max + 1` (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: floating panels and windows take `workspace::free_id` (the first free id when the highest is the largest number). Test: `tests_review::item235_workspace_ids_do_not_overflow`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 237. Import threads are spawned with `thread::spawn` (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-05, commit `8617e7b0`: imports, video imports and the relink search start their threads with `thread::Builder`; a refused thread is an error for that file (or ends the search), not a panic. Test: `tests_review::item102_a_panicking_import_is_reported` (same send path)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 265. An imported marker CSV can give a marker an infinite length (Low)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a marker length that is not a finite number is 0, and lengths stop at the time fields' limit. Test: `tests_review::item265_267_marker_csv_round_trip`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 267. Marker CSV export and import lose some marker names (Low)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the CSV is split into records with quoted line breaks kept (`csv_records`), and only an exact header on the first line is skipped. Test: `tests_review::item265_267_marker_csv_round_trip`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 280. Write guards query the disk for every open file (Low)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Was:** Fixed in part, see #283 (that one is fixed too)
- **Fixed:** 2026-12-04, commit `c11a0041`: each open file keeps its disk identity from open, save and relink (`AudioFile::disk_id`); a write looks up only the target, once (`open_file_at_write_with`); `may_be_same_file` is gone. Test: `tests_rules::p2_write_guards_find_another_spelling_by_the_kept_identity`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 282. The write guards' same-file rule is not documented or tested (Low)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: docs/PATHS-AND-RECENT.md P2 has the write-guard rule. Test: `tests_rules::p2_write_guards_find_another_spelling_by_the_kept_identity`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 285. Save to its own path skips the guard for a second entry of the same file (Low)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a save to a file's own path marks a second entry for the same disk file changed and says so. Test: `tests_review::item285_the_other_entry_of_a_saved_file_is_marked_changed`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 289. An open file's kept disk identity goes stale (Low)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the write guard asks the open files on the target's own volume again (that volume just answered), so a replaced file is still found; other volumes are never asked; the rule is in P2. Test: `tests_rules::p2_write_guards_find_a_file_another_program_replaced`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 299. A failed identity lookup is never retried by the write guard (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: rule P2's write guard (docs/PATHS-AND-RECENT.md): a lookup that fails on the import's worker is not kept, so the file counts as never looked up and is asked once at the next write. Test: `tests_rules::p2_write_guards_ask_again_after_a_failed_lookup_at_import`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 300. FFmpeg on PATH is used without a probe (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `find()` takes the bundled and downloaded builds (`own_builds`), and the system's on PATH only when it runs. Test: `tests_review::item300_a_stub_ffmpeg_on_path_is_not_used`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 231. Open Append freezes and can run out of memory (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Fixed:** 2026-12-07, in 0.25.9 (see CHANGELOG): Open Append reads its files on a worker (`App::start_open_append`, `filecmds::append_work`, one decode slot per file): the command returns at once and `tick_append` finishes it on a later frame, onto the file it was asked for as one undoable edit (its memory checked again there) or into a new file joined on the worker; files that can't be read are skipped and named. Test: `tests_review::issue231_open_append_reads_on_a_worker`
- **Verified:** 2026-12-08: `tests_review::issue231_open_append_reads_on_a_worker` fails when the append is finished on the interface thread ("the files are read in the background")

### 317. Long videos still hold their sound twice while the parts are joined (Low)

- **Found:** 2026-12-07, commit `1f49d571` (code review while verifying item 97)
- **Fixed:** 2026-12-07, in 0.25.9 (see CHANGELOG): `video::decode_in_parts` makes the channels once; every part but the last decodes straight into its own range of them (`stream_sound` hands each frame over as it comes; a short part leaves silence, a long one is cut, so the joins stay sample-accurate), and the open-ended last part is decoded on its own and appended into room kept for it: only that part is ever held beside the joined sound. Test: `tests_review::issue317_video_parts_decode_into_the_joined_channels` (stand-in parts: each writes in place, by pointer; the last part's append moves nothing; a failed part fails the whole; wild lengths don't panic)
- **Verified:** 2026-12-08: `tests_review::issue317_video_parts_decode_into_the_joined_channels` fails without the room kept for the last part ("part 0, channel 0 wrote in place")

### 403. A group id near u64::MAX in a session gives every new track and clip the same id (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-12, commit `614d5152`: `sanitize_loaded` (both loaders) ends with `renumber_wild_groups`: group ids past `session::MAX_ID` get fresh ids above the largest in-range id (shared ones stay shared), and `next_id` is brought below the limit; app.rs's MAX_ID names the session's. Test: `issue403_a_huge_group_id_is_renumbered`
- **Verified:** 2026-12-12: mutation: `renumber_wild_groups` not called in `sanitize_loaded` → `issue403_a_huge_group_id_is_renumbered` fails

### 405. After a split, each part keeps a fade that can be longer than itself (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-12, commit `614d5152`: `split_clip` calls `keep_fades_apart` on both halves after their lengths are set (Ripple Delete splits through it too). Test: `issue405_split_parts_keep_fades_that_fit`
- **Verified:** 2026-12-12: mutation: `keep_fades_apart` not called on the right half, then on the left half (two runs) → `issue405_split_parts_keep_fades_that_fit` fails both times (an 8 s fade on a 1 s part)

### 413. Video playback and export threads still panic when the system refuses a thread (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-12, commit `614d5152`: `PlayStream::launch`, `FrameSeeker::new` and the stderr reader in `mux_audio_with` start their threads with `par::spawn` (a named `Builder::spawn` that returns an error); a refusal means no stream, no seeking previews or an unread error report, never a panic. No `std::thread::spawn` is left outside tests. Test: By reading (thread limits); `par::spawn`'s refusal is tested by `issue594_map_works_when_no_thread_starts`
- **Verified:** 2026-12-12: code review: `PlayStream::launch`, `FrameSeeker::new` and `mux_audio_with`'s stderr reader start through `par::spawn` (`src/video.rs:1461`, `:1297`, `:1208`) and go on without the thread on a refusal; no `std::thread::spawn` is left outside tests. `par::spawn` refusing is tested by `par::tests::issue594_map_works_when_no_thread_starts`

### 525. More thread starts in video import and the version probe panic when the system refuses a thread (Low)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-12, commit `614d5152`: `import_stream` runs its sound part on the calling thread when `par::spawn_scoped` is refused; `decode_in_parts` treats a refused part as a failed read (None); `probe_version` stops the program and answers None when its reader thread can't start. Test: By reading (thread limits)
- **Verified:** 2026-12-12: code review: `import_stream` runs the sound part itself when `spawn_scoped` is refused (`src/video.rs:1017`), `decode_in_parts` counts a refused part as a failed read (`:806`), and `probe_version` stops the program and answers None without its reader (`src/ffmpeg.rs:265`-`:283`)

### 603. The export name typed is shortened or replaced without a word (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, commit `7a59a1c6`: `ExportOpts::name_note` says in the dialog when the saved name differs from the one typed (shortened to 120 characters, or characters a file name can't hold); a name of only dots or spaces is saved as "Untitled". Test: `issue603_a_changed_export_name_is_said`
- **Verified:** 2026-12-12: mutation: `name_note` says nothing → `issue603_a_changed_export_name_is_said` fails

### 644. Cancel in Convert Unsupported Files waits for FFmpeg's next progress line (Low)

- **Found:** 2026-12-13, 0.35.1 (looking into the slowest tests: the converter's cancel test took 5 s for a cancel at 0.7 s)
- **Fixed:** 2026-12-13, 0.36.0: `run_ffmpeg` read FFmpeg's progress lines on its own thread and looked at Cancel only when a line came, so an FFmpeg that stalls (a slow source, a long probe) could not be stopped until it printed again or ended. The lines are now read on a side thread and Cancel is looked at every 50 ms; a cancelled run no longer waits for the error reader (a program FFmpeg started can hold the pipe). Test: `converting_writes_a_copy_and_never_touches_the_original` (the cancel ends in under 4 s while the stand-in waits 5 s)
- **Verified:** 2026-12-13: mutation: the old `run_ffmpeg` with the new check → "cancel took 5.10 s", the test fails


### 646. Saving a file with more than two channels as MP3 or M4A keeps only channels 1-2 and marks it saved (High)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-15, 0.36.2: `lossy_buffer` gives the encoder every channel: AAC takes 1-6 or 8 (its standard layouts), MP3 1-2; another count is refused with a message before anything is written, so the file isn't marked saved. Test: `issue646_lossy_saves_keep_every_channel_or_refuse`
- **Verified:** 2026-12-15: mutation: `lossy_buffer` back to channels 1-2 and no channel check → the test fails

### 690. Cancelling a video import doesn't stop its sound decode for MP4, MOV, MKV, WebM and Ogg (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-15, 0.36.3: `load_limited` returns "cancelled" as soon as the import's cancel flag is set, and `decode_sound` runs inside a `DecodeSlot` (REVIEW 103). Test: `issue690_cancel_stops_the_sound_decode`
- **Verified:** 2026-12-15: mutation: `load_limited` without the cancel check → the test fails

### 683. Export Video with Mix shows the wrong part of the picture, or none, when the cut starts after the first key-frame interval (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-16, 0.36.4: the copied picture track's edit starts at `start` less the first copied picture's time (`vt.samples[first].dts`), the time the muxer numbers from 0. Test: `issue683_a_later_cut_points_into_the_copied_pictures` (1.2 to 1.7 s of a clip with a key frame each second)
- **Verified:** 2026-12-16: mutation: the source's time again → the test fails

### 686. A CraftLibs decoder panic on a damaged video can end AudioCraft or leave its import stuck (unconfirmed) (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-16, 0.36.4: `import_stream` runs inside `catch_unwind` and sends exactly one Done (an error after a panic); `shared_movie`'s open, the seeker's `decode_one`, the play stream and `needs_converting`'s open catch a panic too. Test: `issue686_damaged_videos_end_their_import_once` (every video fixture cut to 10, 50 and 90 % and with flipped bytes: one Done each)
- **Verified:** 2026-12-16: code review: no decoder panicked on any of the 120 damaged variants (the sweep counts them), so the guards are verified by reading; the sweep stays as the hostile-input check

### 688. Playing a large MPEG-TS, MKV/WebM or Ogg video shows no picture and keeps starting whole-file reads (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-16, 0.36.4: `video::shared_movie` opens a video once (behind a `OnceLock`, keyed by path, size and time; the last two kept) for playback and the stopped-playhead seeker; a restart waits for an open in progress instead of starting another whole-file read. Test: `issue688_a_video_is_opened_once_for_everyone`
- **Verified:** 2026-12-16: mutation: an open for every caller → the test fails

### 353. Relinking to a file that is already open makes no undo step (Medium)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-09, commit `44676c6f`: relinking a missing file to one already open points the undo history's clips at the open file as well, so no undo step names the closed placeholder (no step of its own: every step already names the open file); the rate check is still not made. Test: `tests_review::issue353_relink_to_an_open_file_keeps_undo_whole`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue353_relink_to_an_open_file_keeps_undo_whole` fails with it undone); its rest, #602, verified 2026-12-16 and in FIXED.md

### 521. Close Unused Media closes files that undo steps still need (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: Close Unused Media counts the files the session's undo steps still use as used, so they stay open. Test: `tests_review::issue521_close_unused_keeps_files_undo_needs`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue521_close_unused_keeps_files_undo_needs` fails with it undone); its rest, #601 and #604, is in FIXED.md (#604 verified 2026-12-16)

### 602. A copied clip can paste back silent after a relink or Close Unused Media (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Paste refuses a copied clip whose file is no longer open (and says so); relinking to an open file repoints the copied clip; Close Unused Media keeps the copied clip's file.. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Verified:** 2026-12-16: mutation, one part at a time: Close Unused Media without the copied clip's file → `issue602_604_a_copied_clips_file_is_kept_and_named` fails (file closed); Paste without the refusal → it fails (silent clip pasted); the relink part by code review (`relink.rs`: the copied clip is repointed to the open file)

### 408. A .sesx save lowers envelope volumes above +6 dB without a word (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `compat::issues` names clip envelopes (envelope plus clip gain), track and master volume automation louder than a .sesx keyframe holds (`sesx::env_max_db`, about +6 dB), so the compatibility window lists them before the save.. Test: `issue408_loud_envelopes_are_named_before_a_sesx_save`
- **Verified:** 2026-12-16: mutation: `compat::issues` naming no loud clip envelope → `issue408_loud_envelopes_are_named_before_a_sesx_save` fails

### 410. An import can stay "loading" for ever when reading its metadata panics (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The import worker reads the file identity and the WAV metadata inside a `catch_unwind` of their own; a panic there sends the event with no identity and no metadata.. Test: `issue410_a_panicking_metadata_read_still_ends_the_import`
- **Verified:** 2026-12-16: mutation: the metadata read's panic passed on → `issue410_a_panicking_metadata_read_still_ends_the_import` fails

### 411. On Unix, opening a session that is a FIFO or device never finishes (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `read_session_bytes` refuses anything that is not a regular file (InvalidInput, so Open Recent keeps the entry) and reads with `take(MAX_SESSION_BYTES + 1)`.. Test: `issue411_a_session_that_is_no_regular_file_is_refused` (/dev/zero on Unix, a folder everywhere)
- **Verified:** 2026-12-16: mutation: `read_session_bytes` without the regular-file check → `issue411_a_session_that_is_no_regular_file_is_refused` fails (the folder case, on Windows)

### 523. Insert Files and Open Append open their dialog showing only session files (Low)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Insert Files and Open Append use `audio_dialog_filters` (audio first, no session filter); Insert Files leaves picked session files out and says so.. Test: `issue523_the_audio_pickers_start_with_audio`
- **Verified:** 2026-12-16: mutation: `audio_dialog_filters` starting with a session filter → `issue523_the_audio_pickers_start_with_audio` fails

### 524. With Native preview, a video claiming a huge width makes a gigabyte frame per request (Low)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `scaled_size` caps the width at 8192, as playback does.. Test: `issue524_a_huge_video_width_is_capped`
- **Verified:** 2026-12-16: mutation: `scaled_size` without the 8192 cap → `issue524_a_huge_video_width_is_capped` fails

### 590. Every AIFF and FLAC file opens as 32-bit, whatever its depth (Low)

- **Found:** 2026-12-09, branch `review/verify-older` (while fixing #370)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `audio::load` maps the decoder's integer sample formats to their depth for AIFF and FLAC as for WAV (the lossy formats stay 32-bit float); the codec test now expects every lossless file at its own depth.. Test: `issue590_aiff_and_flac_keep_their_depth`, `audio::codec_tests::integer_files_keep_every_quantized_sample`
- **Verified:** 2026-12-16: mutation: AIFF and FLAC 16-bit opened as 32-bit float again → `issue590_aiff_and_flac_keep_their_depth` fails

### 605. The .sesx own-file marker resets to false instead of the earlier value (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `OwnFile` keeps the marker it replaced and puts it back when dropped.. Test: `sesx::issue605_a_nested_read_restores_the_outer_marker`
- **Verified:** 2026-12-16: mutation: `OwnFile`'s drop not giving back the earlier marker → `sesx::issue605_a_nested_read_restores_the_outer_marker` fails

### 606. Automation lanes for effects past slot 64 stay after the rack is cut (to confirm) (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `sanitize_loaded` drops a track's lanes keyed `fx.N.*` with N at or past `rack::MAX_SLOTS`.. Test: `issue606_lanes_past_the_rack_limit_go`
- **Verified:** 2026-12-16: mutation: `sanitize_loaded` keeping lanes past `MAX_SLOTS` → `issue606_lanes_past_the_rack_limit_go` fails

### 654. Saving 32-bit float WAV panics if a channel is shorter than the first (hardening) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.6: `wav_bytes`' float branch and `flac_bytes` read `c.get(i)` (a missing sample is silence). Test: `audio::codec_tests::issue654_ragged_channels_save_without_a_panic`
- **Verified:** 2026-12-16: mutation: `c[i]` again → the test fails

### 657. MP3 exports write the full date into ID3v2.3 TYER, which takes only a year (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.6: `id3_tag` writes a date's year to TYER and its day and month to TDAT (DDMM); a bare year goes to TYER alone. Test: `audio::codec_tests::issue657_the_mp3_year_tag_holds_a_year`
- **Verified:** 2026-12-16: mutation: the full date into TYER again → the test fails

### 658. An M4A tag value over 65,535 bytes gets a wrapped length (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.6: M4A tag values are cut at 65,535 bytes (on a character boundary) before craft-media writes their 16-bit length. Test: `audio::codec_tests::issue658_a_long_m4a_tag_keeps_the_file_whole` (the comment atom's length agrees with its size)
- **Verified:** 2026-12-16: mutation: the value uncut → the test fails

### 664. `mp3_info_frame` panics on a free-format first frame (hardening) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.6: `mp3_info_frame` answers None for a first frame too small for the Info frame (a free-format frame has size 0). Test: `audio::codec_tests::issue664_a_free_format_frame_gets_no_info_frame`
- **Verified:** 2026-12-16: mutation: the size check removed → the test panics

### 698. F4V videos, which AudioCraft can read, are sent to the converter (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-16, 0.36.6: `f4v` left `UNREADABLE_EXTS` for `VIDEO_EXTS`: an F4V opens through craft-media's ISO-BMFF reader. Test: `issue698_f4v_is_read_not_converted`
- **Verified:** 2026-12-16: mutation: F4V out of the video extensions → the test fails

### 724. An old preferences file loaded the lenient way loses its FFmpeg path (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup; also part 6)
- **Fixed:** 2026-12-16, 0.36.6: `parse_lenient` renames `video_decoder_exe` to `converter_ffmpeg` before its per-field check. Test: `issue724_the_old_ffmpeg_path_survives_a_lenient_read`
- **Verified:** 2026-12-16: mutation: the rename removed → the test fails

### 656. AAC exports are rounded to whole milliseconds (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.7: `m4a_bytes` sets the movie timescale to the sample rate and the edit's length to the frames. Test: `issue656_an_m4a_export_keeps_its_exact_length` (48,023 frames read back exactly)
- **Verified:** 2026-12-16: mutation: the movie timescale left at 1000 → the test fails

### 711. The AVI/MPEG sound loop grows its channels without reserving, against FIXED #317's rule (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: the packet sound loop reserves each channel at its cap with `try_reserve_exact` after `ensure_room`, refusing with a message. Test: by reading (an allocation's growth can't be watched in a test)
- **Verified:** 2026-12-16: code review: `decode_sound` in movie.rs reserves before the loop; the loop stops at the cap

### 697. Export Video with Mix from a source or to a name its new muxer refuses fails only after the mix renders (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files; also part 6)
- **Fixed:** 2026-12-17, 0.36.8: `open_video_export` refuses a video that isn't MP4/MOV before asking anything, and `with_video_ext` keeps only the types it writes (`EXPORT_EXTS`). Test: `issue697_unexportable_videos_are_refused_first`
- **Verified:** 2026-12-17: mutation: each half undone → the test fails

### 693. Zero-length Theora packets count as key frames, so a seek can start on one (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-17, 0.36.10: an empty Theora packet is no key frame (`movie::theora_key`). Test: `issue693_an_empty_theora_packet_is_no_key_frame`
- **Verified:** 2026-12-17: mutation: the size check removed → the test fails

### 736. A converted file's new name loses the bytes of a non-UTF-8 source name (the rest of #700) (Low)

- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)
- **Fixed:** 2026-12-18, 0.36.12: `output_path` and `partial_path` build the names from `OsString`. Test: `issue736_a_converted_name_keeps_its_bytes`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: a lossy stem again → the test fails

### 648. Saving a large AIFF needs two to four times its size in memory and can abort AudioCraft (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.4: `aiff_bytes` writes craft's header and the quantized samples big-endian into one buffer reserved once with `try_reserve_exact` (no memory: a message, not an abort). Test: `issue648_an_aiff_is_built_in_one_buffer` (capacity equals length; the bytes equal craft's `pcm_aiff_file` of the WAV PCM)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: the two-step build through `pcm_le` and `pcm_aiff_file` → the test fails; the AIFF save (`audio.rs`, `SaveFormat::Aiff`) calls `aiff_bytes` (read)

### 650. MP3 and AAC exports at rates the Export dialog offers fail, and only after the whole render (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-15, 0.36.2: `lossy_buffer` resamples to the nearest rate the encoder takes (`nearest_rate` over craft's MP3 and AAC rate tables) instead of refusing after the render. Test: `issue650_lossy_saves_at_any_rate` (8 kHz and 96 kHz MP3, 192 kHz and 11.025 kHz M4A)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: no resampling to the encoder's nearest rate → the test fails (it saves through `save_with_meta`)

### 652. Saving to a .aac path writes an MP4 container under the .aac name (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-15, 0.36.2: a `.aac` path is written as ADTS (`adts_bytes`: each AAC packet behind its 7-byte header); `.m4a` and `.mp4` stay MP4. Test: `issue652_a_dot_aac_file_is_adts`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: the `.aac` (ADTS) arm off → the test fails (through `save_with_meta`)

### 669. Each unreadable file opened starts FFmpeg on the window thread, even with the converter already open (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also parts 4 and 6)
- **Fixed:** 2026-12-15, 0.36.3: FFmpeg is looked up and probed on a worker (`converter_look`/`look_up`) once when the window opens and after a download, a removal or a choice; `offer_conversion` adds its file without a probe. Test: `issue669_the_converter_looks_things_up_off_the_window_thread`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: `offer_conversion` starting a look-up again → the test fails

### 670. The `-encoders` call that starts a conversion has no time limit, output cap or Cancel (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also part 4)
- **Fixed:** 2026-12-15, 0.36.3: the `-encoders` call runs through `ffmpeg::run_bounded` (the version probe's runner, generalized): 30 s at most, 1 MB of output, stopped by Cancel. Test: `issue670_cancel_stops_the_encoders_question`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: the `-encoders` question through a plain `Command::output()` → the test fails (`convert_all`, the real call)

### 671. The converter window looks up FFmpeg on the window thread every second, back to back when the lookup is slow (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-15, 0.36.3: the converter no longer looks on disk on a timer: the look-up runs on a worker when the window opens and after an action. Test: `issue669_the_converter_looks_things_up_off_the_window_thread` (no look-up starts over later frames)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: a look-up started from the converter window on each frame → the test fails

### 684. A portrait phone video exported with the mix comes out sideways or upside down (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-16, 0.36.4: craft-media writes no track matrix, so `video::set_video_matrix` writes the source's into the exported video track's `tkhd` (36 bytes, version 0 and 1 headers) when it is not the identity. Test: `issue684_an_export_keeps_the_rotation` (a 90-degree source)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: the matrix not written at the export's call site in `mux_audio` → the test fails

### 685. A crafted MP4 edit list overflows the time arithmetic and panics the everyday (dev) build (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-15, 0.36.2: `movie::edit_shift` ignores a media edit past the media, and the edit-list arithmetic in `movie.rs` and `video.rs` saturates (`saturating_sub`/`saturating_add`). Test: `issue685_a_media_edit_past_the_media_moves_nothing`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: a media edit past the media used again → the test fails

### 687. Add Files or Add Folder in Convert Unsupported Files freezes AudioCraft, possibly for minutes (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-15, 0.36.3: Add Files and Add Folder look through the files on a worker (`scan_with`), with a count of files looked at and a Stop button; `offer_conversion` adds its known file unopened. Test: `issue669_the_converter_looks_things_up_off_the_window_thread` (the scan runs on a worker and its files join the list)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: `converter_add` looking through the files on the window thread → the test fails

### 709. A video's sound rate is no longer bounded, and its padding can abort AudioCraft (FIXED #230 is back) (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-15, 0.36.3: a video's sound rate must lie in `movie::SOUND_RATES` (1 kHz to 768 kHz) on both decode paths, and `prepare_timeline_audio` sizes its padding with the bounded rate and asks for the memory first (`ensure_room`, `try_reserve_exact`). Test: `issue709_a_huge_sound_rate_never_sizes_the_padding`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer), code review at `ff96e275` (a mutation would ask for 16 GB and abort the run): both decode paths refuse a rate outside `SOUND_RATES` (`decode_sound` through `sound_rate_checked`, and the packet path), and `prepare_timeline_audio` sizes its padding with the bounded rate after `ensure_room`, with `try_reserve_exact`

### 727. Mixing 5.1 or 7.1 down to stereo keeps only channels 1 and 2 (Medium)

- **Found:** 2026-12-15, 0.36.1 (while fixing #646, whose message points at Convert Sample Type)
- **Fixed:** 2026-12-15, 0.36.2: `remap_channels` mixes 5.1 and 7.1 (WAV order) down to stereo with the centre and each surround at -3 dB into their side, the LFE left out, scaled so the mix can't pass full scale; it took channels 1 and 2 and dropped the dialogue and the surrounds. Test: `issue727_surround_to_stereo_mixes_every_speaker_down`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: 5.1 and 7.1 taking channels 1 and 2 again → the test fails

### 369. Building waveform peaks for a long file can start hundreds of threads and crash (Medium)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-20, 0.36.16 (bookkeeping, no code change): its rest #594 and its test's rewrite #714 are both in FIXED.md, so nothing of it is left open. Test: `issue369_long_peaks_are_built_in_order`
- **Fixed:** 2026-12-09, commit `44676c6f`: `Peaks::build` splits a long channel's first level over `par::map` (at most `par::threads()` threads, a worker's panic passed on rather than an empty part). Test: `tests_review::issue369_long_peaks_are_built_in_order` (a 3-minute channel's blocks against a plain pass)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #594 and #714 (both FIXED.md)

### 373. Cached peaks ignore the "clip float files on open" setting (Low)

- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): the test goes through `peakcache::store` and `load`, which read the setting themselves (a thread-local test override inside `prefs::clip_float_on_open`, so parallel tests are untouched). Test: `peakcache::issue373_the_clip_setting_is_part_of_the_cache_key`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The peak cache key (`cache_file_with`) holds the "clip float files on open" setting with the path, size and modification time.. Test: `peakcache::issue373_the_clip_setting_is_part_of_the_cache_key`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the cache key built without the clip setting at its call site → the test fails

### 409. A video export can write over the source video it is reading (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): a test runs `video::mux_audio_with` with the output named as the source and as its half-written name: refused, the source unchanged. Test: `video::tests::issue409_an_export_over_its_source_is_refused`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The half-written file carries the process id (`<stem>.partial-<pid>.<ext>`), and `mux_audio_with` refuses when the source video is the target or the half-written file (`export_reads_its_target`).. Test: `issue409_an_export_never_writes_over_its_source`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `mux_audio_with`'s refusal switched off → the test fails

### 491. Converting to a much lower sample rate aliases (Low)

- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Fixed:** 2026-12-20, 0.36.19: `audio::resample`'s window spans 16 zero crossings of the sinc on each side (16 / cutoff input samples when going down), its table read at |x| x cutoff so its size never grows. Test: `issue491_a_big_step_down_does_not_alias` (through the `process.convert_rate` step: 6 kHz from 48 to 8 kHz is -80 dB, a 1 kHz tone passes)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the resampler's window back to 16 input samples → the test fails

### 516. Relinking two missing files with the same name links both to one disk file (Low)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): a test runs the Relink Media window's Relink (`relink_apply`) on two missing files of the same name whose rows both pick one disk file: the second row waits and says why, and the disk file is one open file. Test: `tests_rules::issue516_two_rows_picking_one_file_link_only_one`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Relink skips a row whose picked path another row (or a relink still reading) takes, with a note; `finish_relink` moves the clips to the open file (through `relink_file`) when the path became another open file meanwhile.. Test: `tests_rules::issue516_a_relink_to_a_path_opened_meanwhile_uses_that_file`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the Relink rows' taken-path check switched off → the test fails

### 522. A session with millions of keyframes runs AudioCraft out of memory when opened (Medium)

- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Fixed:** 2026-12-20, 0.36.18: its rest is done: #599 (above) and #600 (in FIXED.md). Test: `issue518_522_a_loaded_session_is_cut_to_the_limits`, `issue599_convert_for_audition_keeps_the_keyframe_limit`
- **Fixed:** 2026-12-09, commit `44676c6f`: `sanitize_loaded` keeps at most `MAX_KEYFRAMES` (20,000) keyframes per envelope and their handles (clip volume, pan and fade shapes, track volume, pan and automation lanes, the Master's volume). Test: `tests_review::issue518_522_a_loaded_session_is_cut_to_the_limits`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #599 (proven today) and #600 (FIXED.md)

### 599. Opening a session cuts automation past 20,000 keyframes (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-20, 0.36.18: the rest: keyframes made from curves (`curves::bake`, which Convert for Audition and splitting or trimming a curved envelope use) are thinned to `MAX_KEYFRAMES` over the whole length when baking makes more (AudioCraft records no automation while playing; the assistant's set_automation already takes at most 2,000). Test: `issue599_convert_for_audition_keeps_the_keyframe_limit` (through the `session.convert_for_audition` command)
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `sanitize_loaded` thins an envelope past `MAX_KEYFRAMES` over its whole length (`curves::thin`, largest triangle three buckets; first and last keyframes kept, handles dropped) instead of cutting its end, returns how many were thinned, and opening a session says so in the status bar. Still open: the limit is not applied when keyframes are recorded.. Test: `issue599_long_automation_is_thinned_not_cut`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the keyframe cap in `bake` removed → the test fails

### 678. FFmpeg's error output is read without a cap or deadline, and lost on one non-UTF-8 byte (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): a stand-in FFmpeg script writes an error line with a byte that is no UTF-8; `convert_all` shows it on the failed file. The second call site (`ffmpeg.rs:411`, tar's errors while unpacking) uses the same helper and is checked by reading: tar can't be made to print such a byte in a test. Test: `converter::tests::issue678_an_error_with_a_latin1_byte_is_shown`
- **Fixed:** 2026-12-16, 0.36.7: FFmpeg's stderr goes through `converter::error_tail` (`read_capped` up to 64 MB, the last 8 KB kept, decoded with `from_utf8_lossy`), handed over on a channel waited on for 2 s at most. Test: `issue678_ffmpeg_errors_keep_their_last_line`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: FFmpeg's stderr read with a plain `read_to_string` → the test fails

### 689. A video whose sound runs far past its claimed length fills memory again (#406 is back) (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-20, 0.36.16: the rest (#745) is fixed: the cap is tested at its call site. Test: `movie::tests::issue745_decode_sound_stops_at_the_claimed_length`
- **Fixed:** 2026-12-15, 0.36.3: `decode_sound` reads MP4, MOV, MKV, WebM and Ogg sound through `audio::load_limited`, which stops decoding at the claimed length plus the margin (`video::audio_cap`); the packet path uses the same cap. Test: `issue689_a_sound_decode_stops_at_its_cap`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #745 (proven today)

### 696. Two conversions to the same output in one AudioCraft share one temporary name (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `convert_all` is run and `RUNS` is read while it tells Running. Test: `converter::tests::issue696_699_a_run_copies_a_readable_picture_and_counts_itself`
- **Fixed:** 2026-12-17, 0.36.8: `converter::RUNS` counts the runs still working (a closed window's), and Convert waits for them, so two runs never share a half-written file. Test: `issue696_a_new_run_waits_for_the_old_one`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the run's `RunCount` removed from `convert_all` → the test fails

### 699. The converter re-encodes a picture AudioCraft already reads when only the sound needs converting (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the per-file decision moved from `convert_all` into `args_for` (which it calls); the test gives it an H.264 MP4 (copied) and a WMV (encoded). Test: `converter::tests::issue696_699_a_run_copies_a_readable_picture_and_counts_itself`
- **Fixed:** 2026-12-17, 0.36.9: when the picture is H.264 or HEVC (`picture_copies_into_mp4`), the converter copies it (`-c:v copy`) and converts only the sound. Test: `converter::tests::ffmpeg_arguments_make_mp4_or_the_sound_alone`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `copy_picture` forced off in `convert_all` → the test fails

### 700. On Linux a file whose path isn't valid UTF-8 can't be converted (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-20, 0.36.27 (bookkeeping, no code change): its rest #736 is in FIXED.md. Test: `issue736_a_converted_name_keeps_its_bytes`
- **Fixed:** 2026-12-17, 0.36.9: `ffmpeg_args` and `run_ffmpeg` pass the input, output and half-written paths as `OsString`, so a file name that isn't UTF-8 reaches FFmpeg unchanged. Test: by reading (the arguments test checks them as text)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #736 (FIXED.md)

### 412. Revert to Saved keeps the old sample type and markers, and decodes on the interface thread (Low)

- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)
- **Fixed:** 2026-12-21, 0.36.44: the rest: Revert to Saved reads the saved file on a worker ("Reverting to the saved file...") and `poll_revert` (run each frame beside the import tick) puts it in place with the disk's sample type and the saved markers; an edit made meanwhile (the audio version moved) drops the result. Test: `issue412_revert_brings_back_the_sample_type` (its checks kept; also: nothing read in the command, and an edit made during the read stays)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Revert to Saved takes the bits and float of the reloaded file (the steps before keep theirs) and the markers of the saved state, and keeps the partial-read flag; the decode still runs on the interface thread.. Test: `issue412_revert_brings_back_the_sample_type`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: Revert to Saved reads on a worker (`revert_job`), and `poll_revert` keeps the result only if the file's version is unchanged (timing or test-upkeep change, no mutation can isolate it)

### 770. A Revert to Saved that lands after a Save marks the old audio as saved, and the next Save overwrites the edits on disk (Medium)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); brought in by #412's fix (0.36.44)
- **Fixed:** 0.36.47: Revert to Saved now keeps a snapshot of the file's state when it starts (edit version, saved point, path, markers, save format) in `RevertJob` (src/extras.rs); `poll_revert` (src/filecmds.rs) drops the read result with the status "Revert to Saved was dropped: the file was edited meanwhile" when any of them changed, so a Save or Save As made during the read is never marked as the old audio. Test: `issue412_revert_brings_back_the_sample_type` (src/tests_review.rs) gained a case that saves while the revert reads and checks the saved edit stays, the file is not dirty and the status says dropped; every earlier check kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `f304581c`: mutation at the call site: the saved-place compare removed from `poll_revert` → the #412 test fails (the path compare, for Save As, is not reached by a test; the Save case the issue names is)

### 692. A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 0.36.54: `Pictures::next_frame` (src/movie.rs) counts packets in a row that decode without giving a picture (`dry`, reset by a picture and by `seek_index`) and stops after `MAX_DRY` (256), so the probe and the thumbnails no longer read a whole track of frames never shown. A failed decode still counts as an error (64 in a row stop, as before). Cancel is not checked inside `next_frame`: the 256-packet stop bounds the loop instead. Test: `issue692_packets_without_pictures_are_given_up` (src/movie.rs): a stand-in decoder that takes every packet and gives no picture (test-only `Dec::Never`), with the limit at 8 for the test's thread: `next_frame` gives up after at most 10 of the fixture's 50 packets; a real H.264 track still gives every picture.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `f304581c`: mutation at the call site: the no-picture limit removed from `Pictures::next_frame` → the test fails

### 649. M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 0.36.57, written in AudioCraft (src/audio.rs), not waiting for craft-media: `m4a_bytes` muxes without craft-media's QuickTime text atoms, then `with_ilst` adds `moov/udta/meta` (an `mdir` handler) holding `ilst` items, each a box named by its key with a UTF-8 `data` box, and the Track number as iTunes' binary `trkn` (track and total, 16 bits each; a Track that is no number is left out). The media behind the grown `moov` moves, so every `stco`/`co64` chunk offset moves by the same bytes (`shift_chunk_offsets`); if one would pass what its table holds, the file falls back to the old text atoms. With the 16-bit text atom gone, a long value is no longer cut. docs/CRAFT-LIBS.md says so. Test: `issue649_m4a_tags_are_itunes_items_with_the_track` (src/audio.rs): Title, Artist and Track 3/12 exported: an `mdir` handler, `ilst/©nam`, `©ART` and `trkn` = 3 of 12, no QuickTime `©nam` text atom, the structure opens, and the audio reads back at 1 s and 440 Hz. `issue658_a_long_m4a_tag_keeps_the_file_whole` rewritten for the item layout, each check kept (the structure opens; the comment's sizes agree with its text; it plays); `mp3_and_aac_exports_are_written_through_craftlibs` passes unchanged.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutations in `m4a_bytes`/`ilst_items`/`with_ilst` (text atoms back; `trkn` left out; chunk offsets not moved) → each fails the test, which goes through `save_with_meta`

### 659. The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 0.36.64: `mp3_info_frame` (src/audio.rs) writes LAME's own Info layout whenever the frame holds it (every bit rate but the lowest): flags 0x0F with the frame count, the byte count, a 100-entry seek table (a straight line, the stream being constant bit rate) and a quality, so the LAME tag sits at 0x9C for MPEG-1 stereo; the tag carries revision 0 / constant bit rate, the bit rate, the delay and padding, the music length, the music CRC (CRC-16/ARC of the audio frames) and the tag CRC (CRC-16/ARC of the frame's first 190 bytes, `crc16_arc`). A frame too small for it keeps the frame-count-only layout. Written from the public description of LAME's Info tag. Test: `audio::codec_tests::issue659_the_mp3_info_frame_has_lames_layout_and_crcs`: an exported MP3 (with an ID3 tag) has "LAME" at 0x9C of its Info frame, both CRCs check, and it reads back at exactly its length; `crc16_arc` gives CRC-16/ARC's check value 0xBB3D.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutations in `mp3_info_frame` (compact layout; tag CRC 0; music CRC 0) → each fails the test

### 604. Close Unused Media keeps files that undo steps use without saying so (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 test part was never committed, so it is written again: the test also adds a clip of another file, records an undo step (`session_push`), deletes the clip, records again and runs Close Unused Media with no copied clip: the file is kept and the status names it. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`, its earlier checks kept.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test also deletes a clip whose file only an undo step then uses and runs Close Unused Media: the file is kept and named. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Close Unused Media's status names the files kept open because an undo step or the copied clip uses them (`kept_for_undo`).. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutations: `kept_for_undo` without the session history, and `finish_close_after` naming no kept files → each fails the test (through `close_with_prompt`'s path)

### 771. Markers or the save format changed while a revert reads are thrown away without a word (Medium)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); brought in by #412's fix (0.36.44)
- **Fixed:** the rest, 0.36.56: the save-format half now has its test: `issue412_revert_brings_back_the_sample_type` gained a case that chooses a save format (`AudioFile::choose_format(24, false)`, as Properties' Save Format does) while the revert reads: the format stays 24-bit, the audio is not reverted and the status says dropped; every earlier check kept.
- **Fixed:** 0.36.47: the revert snapshot also holds the markers and the save format (bits, float); when either changed during the read, the result is dropped and the status line says so ("Revert to Saved was dropped: the file was edited meanwhile") instead of throwing the change away quietly. Test: `issue412_revert_brings_back_the_sample_type` gained a case that adds a marker while the revert reads and checks the marker stays, the edit stays and the status says dropped.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutations in `poll_revert`: the marker compare removed, and separately the save-format compare removed → the #412 test fails each time

### 691. A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** the rest, 0.36.68: the room checks have a test. `sysinfo::available_memory` takes a test-only value for its thread (`FREE_MEMORY_TEST`), and `finish` counts its rate estimates in tests (`RATE_ESTIMATES`); `finish` now sets the picture size whether or not there is room for the estimate (it was skipped with it). Test: `movie::tests::issue691_a_file_is_refused_or_kept_small_without_room`: with no free memory reported, an MP4 and a Matroska file are refused with a memory message (their tables not copied), and an AVI (no table check) opens without sorting its picture times, its size known; with room all three open.
- **Fixed:** 0.36.66 (src/movie.rs): the sound packets are no longer one boxed reader each: `sound_packets` returns `SoundPackets` (an AVI stream's frames found across its chunks, or a track and its sample count) and `read_sound` reads packet i; MP4 and Matroska files ask for the room of their sample tables (`room_for_samples`, through `audio::ensure_room`) before copying them, and refuse a file that states more than memory holds; `finish` asks for the room of the picture times before sorting them (without it the rate stays 25). The store's tables are still copied once (reading them in place would mean another `Movie` design). Test: `movie::tests::issue691_sound_packets_cost_nothing_a_packet`: for an MP4 (95 packets) listing the packets allocates at most 2 times, and the last packet reads; an AVI's framed MP3 too. The room checks by reading.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `31b5363a`: mutations: `room_for_samples` removed from `open_mp4`, then from `open_mkv`, then `finish`'s room check forced true → the new test fails each time; the one-reader-a-packet half was proven at `1c9eeaaa`

### 804. A 1080p DNxHR video plays at about 16 frames a second: the picture falls 1-2 seconds behind the sound and never catches up (Medium)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.37.1: the playback stream follows the playhead (`PlayStream::clock`); a picture that would show more than a frame late is skipped when a key frame lies ahead, and the decoder jumps to the key frame due once it is decoded and converted (the playhead plus running averages of both costs; `Pictures::key_before`, src/video.rs, src/movie.rs). With no key frame ahead (long-GOP H.264) the late picture is shown as before. Test: `issue804_a_slow_decoder_keeps_up_with_the_playhead` (src/video.rs: a DNxHR clip decoded 60 ms a picture at 25 fps: the picture within 100 ms of the playhead at the median after the first second; 145 ms with jumps aimed at the playhead itself). Stress re-run: C2 1080p DNxHR at normal speed 76 ms behind at the median, 135 ms at the 99th percentile (it was 1.1 s and 2.1 s), 46 pictures skipped; 2x speed 164 / 244 ms (1.5 / 3.9 s); scrubbing 272 / 675 ms (1.5 / 3.4 s); half speed 12 ms. The low-resolution H.264 clip is unchanged (12 ms). Decoding at the panel's size was not done.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `6be3a6ef`: mutation at the call site: the jump turned off (video.rs:1078) fails at "0.767 s behind the playhead at the median"; the test is timing-based (see #812)

### 782. Convert Preview after Save As (or closing) the video's sound imports the sound a second time (Low)

- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #695
- **Fixed:** 0.38.1: the import notes that its sound arrived (`extra.video_sound`, set when the sound message comes, as a new file or one already open; cleared when a new import starts, src/app.rs), and Convert Preview decodes only the pictures once it did, wherever the sound's file went since (src/extras.rs); before it, the whole import as #695 made it. Test: `issue782_converting_after_save_as_adds_no_second_sound` (src/tests_review.rs): import, the sound saved under another name, Convert: no second file and the converted pictures; the sound closed, Convert again: none either. #695's test still passes.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: `video_sound = Some(..)` removed (app.rs:2686) fails `issue782_converting_after_save_as…` ("no second copy of the sound": 2); the clearing at app.rs:2631 by a read (test gap: #819)

### 695. Convert Preview to Rec.709 before a video's sound has arrived loses the sound (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files (pre-existing))
- **Fixed:** 0.38.1: the rest is #782 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: its rest, #782, proven (see #782)

### 790. A video's sound can come from another track than the one #701's order picks, or be cut short (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #701
- **Fixed:** 0.38.1: a video's sound is decoded from the track the video's own reading picked (enabled tracks first, #701), not craft-audio's own first track: `Movie::sound_ordinal` gives that track's place among the file's sound tracks (MP4/MOV, Matroska/WebM, Ogg), and `audio::load_limited_track` passes it to craft-audio (`DecodeOptions::with_track`), so the length cap by that track's rate matches the sound decoded (src/movie.rs, src/audio.rs). Test: `issue790_the_sound_is_the_track_the_video_picks` (src/video.rs): an MP4 with a picture track, a short disabled sound track and a whole enabled one: the whole track's sound (96,000 frames).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: `None` instead of `sound_ordinal()` (movie.rs:517) fails `issue790_the_sound_is_the_track_the_video_picks` (10240 frames of 96000); the MKV and Ogg branches by a read (craft-audio counts audio tracks the same way)

### 701. Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 0.38.1: the rest is #790 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: its rest, #790, proven (see #790)

### 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 0.38.2: the rest is #816 (with #784) (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: the `shared_movie` key (video.rs:883) as (path, 0, None) fails `issue694_the_seeker_reads_a_video_rerendered_in_place`; its rests #784 and #816 proven

### 784. A video re-rendered in place and imported again still shows the old render's stopped-playhead frame: nothing resets the seeker (Low)

- **Found:** 2026-12-21, commit `f304581c` (medium `/code-review` of 680bc0a0..f304581c, cycle 3, part 2); the rest of #694
- **Fixed:** 0.38.2: the rest is #816 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: `s.forget(&path)` in `start_video_import` (app.rs:2638) removed fails the #784 test; its rest #816 proven

### 816. A decode already running when #784's `forget` is called puts the old render's picture back (Low)

- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #784
- **Fixed:** 0.38.2: the frame seeker has a generation (`era`): every request carries the one it was asked in, `forget` moves it on (under the lock the picture is kept under) and clears what was asked, and the worker keeps a picture only if its generation is still current, checked under that lock: a decode running when the video is imported again drops the old render's picture (src/video.rs). Test: `issue816_a_decode_running_at_forget_drops_its_picture` (the worker held after a decode by a test hook, `forget`, released: no picture; a new request is answered).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: the generation check (video.rs:959) always true fails `issue816_a_decode_running_at_forget_drops_its_picture`; `forget` clearing every path's `asked` by a read (harmless)

### 818. #783's stamp re-reads files up to 64 MB even when no overview is saved (Low)

- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #783
- **Fixed:** 0.38.3: the rest is #826 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: after the move to `imports::prepare` the same mutation in `start_gated` (imports.rs:~132) fails `issue818_…` (2 stamps against 0) while the relink test passes: each site has its own test

### 875. macOS: a start from Finder also opens the last session first (Low)

- **Found:** 2026-12-24, medium review of 1.0.2 (the review session, review-c9) at `b2499dea`
- **Fixed:** 1.0.4: the rest is #877 (`start_files`, tested directly).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `479dcba2`: in `start_files` (app.rs:6160-6168) taking `none` before the system queue is added fails issue875's test at tests_review.rs:12521; app.rs:1519/1530 use that value (read)

## Effects and plug-ins (159: 10 High, 81 Medium, 68 Low)

### 118. A plug-in editor saves its state into another slot (High)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 240 and 274. Test: see #274
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Editors follow their plug-in by id (`follow_plugin`), but two copies of the same plug-in still swap state (#240), editors are still keyed by track index (#202), and the fix adds rack clones every frame (#254). Round 2, part 5.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 238. Apply with the rack off wipes the rack (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `apply_rack` returns whether it applied; the panel clears the rack only then, and Apply is disabled with the rack off. Test: `tests_review::item238_apply_with_the_rack_off_keeps_the_rack`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 240. Plug-in editors confuse two copies of the same plug-in (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 274. Test: see #274
- **Fixed:** 2026-12-04, commit `ff4c6c64`: every `EffectSlot` has an instance id (`uid`, never saved, new on paste); editors follow it. Test: `tests_review::item240_editors_follow_their_instance_and_track`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 244. Open plug-in editors' state is not read before saving (High)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 276, 278 and 279. Test: see #276
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `plug_flush_states` reads open editors' state into their slots (windows stay open) before session saves, Copy and Cut. Test: none (needs a real plug-in)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 274. Swapped plug-in copies with equal settings: editor drives the other copy (High)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: rebuild decisions compare instance ids too (`dsp::same_instances`); `Chain::update` moves each running processor with its own instance. Test: `tests_review::item274_swapped_equal_instances_are_a_change`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 3. Speech on Windows: curly quotes break out of the PowerShell string (Medium)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `ps_quote` doubles every single-quote character PowerShell accepts (`'`, U+2018 to U+201B), and the voice name and output path use it too; confirmed complete. Round 2, part 5.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 119. Rack edits in the panel leave automation on the wrong slot (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `rack_set` moves every effect's automation with its instance (and drops a removed effect's lanes), for the panel, presets and assistants alike. Test: `tests_review::item119_automation_follows_its_effect`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 120. `set_auto_param` does not clamp (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 185) is fixed. Test: see #185
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `set_auto_param` limits the names `safe_value` knows (`_ms`, feedback, room, decay, frequencies); every other automated setting is still unlimited: #185 (round 2, part 1).
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 122. DeHummer harmonics have no limit (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Limited on every load path (`Effect::sanitized`); DeHummer's own `make` still has no limit. Round 2, part 1.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 123. Delay and Flanger feedback can reach 1.0 (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Feedback is limited for automation, MCP (to the knob range) and loads; `DelayFx` and `ModDelay` themselves still don't clamp, which matters only if a new way in appears. Round 2, part 1.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 124. List settings get a 0..1 range (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Was:** Fixed in part, see #292 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a list item's range comes from its list: Graphic EQ bands -20..20 dB, notch and curve-point frequencies 20..20000 Hz, curve values -180..180. Test: `tests_review::item124_list_settings_get_their_lists_range`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 125. Apply bakes in a powered-off rack (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 238) is fixed. Test: see #238
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `apply_rack` returns early with the rack off, but the panel then clears the rack with no undo (#238), and Apply now drops bypassed slots it never applied (#239). Round 2, part 5.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 126. Spectral edits hold the whole spectrum in memory (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a spectral edit checks the memory it needs first (`spectral::memory_needed`) and says to select a shorter stretch instead of ending the program. Test: none (needs a long file)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 184. `safe_value` changes Phaser and Analog Delay feedback on load and in automation (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `safe_value` keeps any stable feedback (-0.97..0.97), so a Phaser's negative feedback and an Analog Delay at 0.97 survive. Test: `tests_review::item184_safe_values_keep_real_settings_and_stop_wild_ones`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 185. Automation lanes are still unlimited outside `safe_value`'s names (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Fixed:** 2026-12-05, commit `8617e7b0`: every automation lane is kept in its own range where it plays (on/off lanes in 0..1), and a ratio never goes below 1:1. Test: `tests_review::item184_safe_values_keep_real_settings_and_stop_wild_ones`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 239. Apply drops bypassed slots it never applied (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Apply removes only the slots it applied; bypassed ones stay. Test: `tests_review::item239_apply_keeps_bypassed_effects`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 241. FFT Filter latency leaves out the linear-phase delay (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the FFT Filter reports its taps' centre delay as well as the convolver block. Test: `tests_review::item241_latent_effects_report_their_whole_delay`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 242. Auto Pitch has 1024 samples of unreported latency (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Automatic Pitch Correction reports half its delay line. Test: `tests_review::item241_latent_effects_report_their_whole_delay`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 243. Reverb damping and effect mix/width are unlimited on load (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `safe_value` keeps damping and mix in 0..1 and width in 0..3. Test: `tests_review::item184_safe_values_keep_real_settings_and_stop_wild_ones`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 247. Phase Correction jumps its delay without a crossfade (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Phase Correction reads a fixed ring and crossfades over 256 samples to a new delay. Test: `fx3::tests::phase_correction_fades_between_delays`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 252. Opening an old Phase Shifter converts it lossily (Medium)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: an older Phase Shifter setting is shown as a curve but kept until the curve is edited. Test: none (window)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 275. Rack presets reuse instance ids: an open editor overwrites them (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: rack presets are stored and applied as fresh instances (`fresh_copy`). Test: none (interface only)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 276. Saving skips plug-in editors whose slot moved (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Was:** Fixed in part, see #286 (that one is fixed too)
- **Fixed:** 2026-12-04, commit `c11a0041`: `plug_flush_states` follows each editor's track and slot before storing its state. Test: `tests_review::item276_flush_follows_a_moved_slot_before_storing`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 279. Export and Apply miss an open plug-in editor's state (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: `plug_flush_states` runs before Apply, export renders (`mix_job_source`), Bounce and the video export's mix. Test: `tests_review::item279_a_mixdown_takes_the_open_editors_state`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 292. FFT Filter points accept +180 dB (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 414. Guitar Suite's Mix knob does nothing (Medium)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-09, commit `44676c6f`: Guitar Suite's chain is wrapped in `fx2::DryWet`, which blends the dry input by Mix (its dry copy kept between blocks). Test: `tests_review::issue414_guitar_suite_mix_blends_the_dry_sound`
- **Verified:** 2026-12-09: `tests_review::issue414_guitar_suite_mix_blends_the_dry_sound` fails with the fix undone in a copy of main at `84fa68f5` (the fix's own allocation is #608)

### 415. Generated tones get noisier the longer they are (Medium)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-09, commit `44676c6f`: `gen_tone` works the phase out in f64. Test: `tests_review::issue415_long_tones_stay_clean` (a 591 s 1 kHz sine's last second against an exact one: under -90 dB)
- **Verified:** 2026-12-09: `tests_review::issue415_long_tones_stay_clean` fails with the fix undone in a copy of main at `84fa68f5`

### 419. Replacing a track's rack effect keeps the old effect's automation lanes (Medium)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-09, commit `44676c6f`: `rack_set` moves a lane to another place only by its effect's instance; by place only when the same effect is there, so a replaced effect's lanes go. Test: `tests_review::issue419_a_replaced_effect_leaves_its_lanes_behind`
- **Verified:** 2026-12-09: `tests_review::issue419_a_replaced_effect_leaves_its_lanes_behind` fails with the fix undone in a copy of main at `84fa68f5`

### 474. With the low-pass on, the Parametric EQ's H handle can't be grabbed (and L with the high-pass on) (Medium)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-09, commit `44676c6f`: `equi::pick_band`: on a spot shared by handles (HP and L, H and LP at their defaults) the first press takes the high-pass or low-pass and the next press the other band, in turn. Test: `tests_review::issue474_shared_eq_handles_take_turns`
- **Verified:** 2026-12-09: `tests_review::issue474_shared_eq_handles_take_turns` fails with the fix undone in a copy of main at `84fa68f5` (the remembered last pick in the editor is not tested)

### 526. Apply on a file rack whose effects are all switched off deletes them, without undo (Medium)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: after Apply the Effects Rack panel takes the rack Apply left (its switched-off effects) instead of clearing its copy, so the closing store no longer empties the rack. Test: none (drawing code; read: the copy now equals the stored rack, so no store follows)
- **Verified:** 2026-12-09: code review: after a successful Apply the panel takes the rack Apply left (`slots = self.rack_get(t)`, `src/rack.rs:1540`), so the closing check sees it equal to the stored rack and writes nothing; the panel's drawing code isn't reached by a test

### 342. An open plug-in editor can stay on the old instance after the playing one is replaced (Medium)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-10, commit `f51ebda9`: `Chain::take_built` raises `PLUGIN_ERA` when a built plug-in instance replaces the playing one (as well as `make`), so an editor that looked between the build and the swap looks again. Test: `issue342_the_swap_raises_the_plugin_era`
- **Verified:** 2026-12-12: mutation: `PLUGIN_ERA` not raised at the swap in `Chain::take_built` → `issue342_the_swap_raises_the_plugin_era` fails (era 2 -> 2)

### 360. A remembered VST3 is loaded from folders no longer in use (Medium)

- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Fixed:** 2026-12-11, commit `614d5152`: `locate_vst3` loads a listed bundle only when `may_load_listed` finds it inside a folder in use now (`AUDIOCRAFT_PLUGIN_PATH`, else the host's standard folders, plus the person's folders; no `..`, absolute paths, case ignored on Windows); otherwise the scan finds it or not.. Test: `issue360_a_listed_vst3_loads_only_from_a_folder_in_use` (folder rule; the load itself needs a real plug-in)
- **Verified:** 2026-12-12: mutation: `may_load_listed` accepts any folder → `issue360_a_listed_vst3_loads_only_from_a_folder_in_use` fails ("a folder no longer in use")

### 417. Effects added while playing build their big buffers on the audio thread (Medium)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-10, commit `f51ebda9`: `Processor::prepare(channels)` makes the per-channel buffers at build time; `Effect::make` calls it for two channels. Done for the Convolver (and its late tail and the FFT Filter's), Spectral (noise reductions, DeReverb), Automatic Pitch Correction (line, history, pitch search buffers), Delay, Chorus/Flanger, Studio/Full/Surround Reverb, the Graphic Phase Shifter and the EQ filter chains, with `Series`/`DryWet` passing it on; `process` still sizes for another channel count. The other effects that still allocate on their first block are #641. Test: `issue417_first_blocks_allocate_nothing`
- **Verified:** 2026-12-12: mutation: `Effect::make` without `prepare(2)` → `issue417_first_blocks_allocate_nothing` and `issue641_no_effect_allocates_on_its_first_block` fail (Parametric Equalizer, Simple Filter, DeHummer: 3 allocations each)

### 595. New delays reserve seconds of memory on the audio thread on their first block (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: Since #417/#641 every processor's lines are made by `Processor::prepare` when it is built (`Effect::make`, for the file's channels by `Shared::prepare_chains`): Delay, Analog Delay and Chorus/Flanger make their lines with their room there, not in `process`. Test: `issue641_no_effect_allocates_on_its_first_block` (every built-in effect's first block, 1, 2 and 6 channels)
- **Verified:** 2026-12-12: mutation: Analog Delay's `prepare` makes no lines (so `process` makes them on the first block) → `issue641_no_effect_allocates_on_its_first_block` fails (Analog Delay, Echo)

### 607. Analog Delay can still allocate on the audio thread when time plus spread passes 5.5 s (#416 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: The Analog Delay's room is 6 s, and `retune` never grows a line past the capacity it was made with (a time and spread longer than it are held at its length). Test: `issue607_a_long_time_and_spread_allocate_nothing` (100 ms + 10 ms to 5000 ms + 2000 ms: no allocation)
- **Verified:** 2026-12-12: mutation: `retune` grows a line past its room → `issue607_a_long_time_and_spread_allocate_nothing` fails (1 allocation)

### 608. Guitar Suite allocates on the audio thread when its Mix drops below 1 (#414's fix) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: `DryWet::prepare` (from #641) makes the dry buffers when the effect is built, so the first block below Mix 1 only copies into them. Test: `issue608_guitar_suite_mix_below_one_allocates_nothing`
- **Verified:** 2026-12-12: mutation: `DryWet::prepare` makes no dry buffers → `issue608_guitar_suite_mix_below_one_allocates_nothing` fails (3 allocations)

### 641. More effects still make buffers on their first block while playing (#417 in part) (Medium)

- **Found:** 2026-12-10, while fixing #417 (every built-in effect's first stereo block under the counting allocator)
- **Fixed:** 2026-12-10, commit `f51ebda9`: `prepare` for Phaser, Analog Delay/Echo, DeEsser, Multiband, the filter banks (Graphic EQ, Notch, Scientific), Exciter, Click Remover, the loudness meters, Phase Correction and the convolver's transform buffers (FFT Filter); the Studio Reverb no longer shrinks its working list; `Chain::prepare` and `Shared::prepare_chains` make the file rack and the dialog preview ready for the playing file's channel count where a file becomes the source or the rack changes. Test: `issue641_no_effect_allocates_on_its_first_block` (every built-in effect, 1, 2 and 6 channels), `issue641_a_file_rack_is_ready_for_the_files_channels`
- **Verified:** 2026-12-12: mutation: `Effect::make` without `prepare(2)` → `issue641_no_effect_allocates_on_its_first_block` fails (with #417); Analog Delay's own `prepare` emptied → the same test fails (with #595)

### 5. Effects rack dry/wet copies the block on the audio thread (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-07, commit `daa8dfc6`: already so: the file rack's dry copy is a kept buffer (`Shared::dry_buf`, resized and filled in place, no new block each time; done with item 47's fix), checked again. Test: see `tests_review::item304_294_the_rack_dry_line_is_ready_and_never_stale`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 10. Speech on Linux and macOS: text starting with `-` is read as an option (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: espeak gets `--` before the text, so text starting with `-` is never an option. Test: `speech::tests::speech_engine_arguments_are_expanded_in_order`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 121. An FFT Filter with an empty curve panics its editor (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `curve_editor` turns a curve with fewer than two points into the flat default. Test: `tests_review::item121_curve_editor_survives_an_empty_curve`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 127. Huge pitch shifts and stretches ask for enormous memory (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the batch runner refuses pitch shifts outside +-48 semitones and stretches outside 10..1000 %, and `pitch_range`/`stretch_range` keep their ratios within those limits whoever asks. Test: `tests_review::item127_huge_pitch_and_stretch_are_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 128. Parametric EQ drag panics at a very low sample rate (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the EQ handle's frequency uses `audio::fit`, whose bounds may cross. Test: `tests_review::item128_214_crossed_bounds_do_not_panic`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 129. The first plug-in touch scans every VST3 (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-07, commit `6557d8fc`: `plugins::configure` registers the user's VST3 folders with the host (`register_folders` → `set_user_dirs`) without scanning, and takes them from the app's preferences (`prefs::set_live` → `set_wanted_folders`) instead of re-reading the file; the saved plug-in list keeps each VST3's bundle path, and before the first use of a VST3 with nothing scanned, AudioCraft reads only that bundle and gives the host its descriptor (`soundcraft_vst3_host::remember`; the host's `find_descriptor` uses it before any scan and falls back to the full scan when the plug-in moved); a full scan runs only on Scan/Rescan or a folder added in the Plug-in Manager. Test: `tests_review::item129_first_vst3_use_scans_nothing` (host scan counter: registering folders and finding a remembered plug-in scan nothing; an unknown one scans once; the saved list keeps and reads back VST3 paths, older lists without paths fall back)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 130. Meter windows show whichever instance ran last (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-07, commit `6557d8fc`: each Loudness Meter and Automatic Pitch Correction keeps its own readings (`fx3::Readings`); the rack window shows the playing instance of its slot and the effect dialog its preview's (`show_readings`), and an offline render's copy is never shown; `reset_loudness` makes every meter start afresh. Test: `tests_review::item130_each_meter_reads_its_own_sound`
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 131. Space can't be typed into plug-in text fields (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-07, commit `6557d8fc`: the keyboard hook lets Space through when the focused window is a text field (`plugdock::is_text_field`: Edit, RichEdit and Windows Forms edit classes, or a control answering `WM_GETDLGCODE` with `DLGC_HASSETSEL`); everywhere else in an editor Space still plays and stops; a manual check with a real plug-in's text field is still to do. Test: `tests_review::item131_space_goes_to_plugin_text_fields`
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 132. Reattaching a background editor brings it to the front (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-07, commit `6557d8fc`: `plug_reattach` remembers the front editor by its rack and slot before closing and reopening the replaced ones, and puts it in front again (`PlugDock::keep_front`). Test: none (needs open plug-in editors)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 134. Failed speech leaves its temporary WAV (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the temporary WAV is held by a guard (`speech::TempFile`) that removes it on every return path. Test: `speech::tests::the_temporary_wav_is_always_removed`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 245. flite gets the text without `-t` (to confirm) (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: flite gets `-t` before the text (never read as a file to speak or an option); not checked against a real flite here. Test: `speech::tests::speech_engine_arguments_are_expanded_in_order`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 246. Generic Controls `clamp` panics on bad CLAP ranges (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `ParamInfo::clamp` uses max/min on ordered ends (no `clamp`), and the CLAP registry swaps reversed ranges and makes a non-finite one 0..1. Test: `tests_review::item246_crossed_parameter_ranges_do_not_panic`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 248. Click Remover has no look-ahead at block edges (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the Click Remover reports 256 samples of latency and holds that much back: a click is found and repaired before it is played, the same at any block size (the input is kept unrepaired for the next block's look). Test: `tests_review::item248_click_remover_sees_ahead_at_block_edges`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 249. Graphic EQ automation through 0 dB rebuilds the bank (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `graphic_bank` keeps every band (a flat one passes the sound), so a lane crossing 0 dB retunes the bank instead of rebuilding it. Test: `tests_review::item249_graphic_eq_through_0_db_is_retuned`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 250. Reverb early-reflection taps overrun the line at high rates (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the Studio/Surround Reverb line is sized from its farthest early reflection. Test: `tests_review::item250_reverb_reflections_fit_at_high_rates`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 251. Convolution cache keyed by unmapped `kind` (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `preset_parts` maps every kind past the last room to the cathedral before keying its cache. Test: `tests_review::item251_convolution_rooms_share_one_entry`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 253. `apply_rack` slices `c[a..b]` without `span` (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `apply_rack` limits the range with `span` first. Test: `tests_review::item253_rack_apply_past_the_end_does_not_panic`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 254. `follow_plugin` clones the rack every frame (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the slot strip, window labels and slot following read the rack borrowed (`rack_slots`, `rack_label`), and closing an editor copies the rack only when it has a state to store. Test: `tests_review::item133_254_rack_slots_are_borrowed`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 255. Loudness Meter readings don't follow BS.1770 (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the integrated loudness is measured over 400 ms blocks every 100 ms (75 % overlap), gated at -70 LUFS and 10 LU below (a histogram, nothing allocated while playing); the peak is labelled Sample Peak (not oversampled) and falls by time, not by buffer. Test: `tests_review::item255_integrated_loudness_has_the_relative_gate`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 256. Noise reduction delay note is wrong (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the DeNoise note says the delay the processor reports at the rate (`dsp::denoise_delay_ms`: 75 ms at 48 kHz). Test: `tests_review::item256_denoise_delay_note`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 257. Rack Apply and effect clipboard actions are not commands (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `rack.apply`, `rack.copy_effects`, `rack.cut_effects`, `rack.paste_effects` and `rack.remove_effects` are registered commands (Effects > Apply Effects Rack, the rack's own buttons and Ctrl+C/X/V), and docs/COMMANDS.md is regenerated. Test: `tests_review::item257_rack_actions_are_commands`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 263. Automatic Phase Correction shifts a short selection by -5 ms (Low)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `phase_correct` moves nothing when the selection is too short to measure every lag. Test: `tests_review::item263_short_phase_correction_moves_nothing`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 278. Rack Copy marks the session changed (Low)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: Copy and Cut read open editors' state into the copy only (`editor_state`); the rack is left as it is. Test: `tests_review::item278_copy_takes_the_editor_state_without_touching_the_rack`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 286. Export and Apply mark the session changed (editor states flushed into the racks) (Low)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Fixed:** 2026-12-05, commit `8617e7b0`: renders read the editors' states into a copy (`session_for_render`, `with_states`); Apply into the applied slots only; no rack or changed mark is touched. Test: `tests_review::item279_a_mixdown_takes_the_open_editors_state`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 38. Some effects allocate on the audio thread every block (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-07, in 0.25.9 (see CHANGELOG): craft-libs effects on more than two channels hand the channels over in a list on the stack (up to 64 channels; more still take a short list). Test: `tests_review::issue38_effects_on_six_channels_allocate_nothing_while_playing` (every built-in effect and built-in plug-in on 6 channels: 0 allocations; 188 per effect without the fix)
- **Verified:** 2026-12-08: `tests_review::issue38_effects_on_six_channels_allocate_nothing_while_playing` fails without the list on the stack (188 allocations per effect)

### 133. Open editors clone racks and lock the engine every frame (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-07, in 0.25.9 (see CHANGELOG): an open editor looks for its playing instance (`live_addr`, which takes the engine's lock) only when something that decides it changed (`LiveKey`: the plug-in instances built so far, `dsp::plugin_era`, bumped by `Effect::make` for every plug-in; the mode, the open file, a preview, its slot); otherwise a frame takes no lock for it. Test: `tests_review::issue133_editors_look_for_their_instance_only_after_a_change` (with the lock held elsewhere a frame with nothing changed does not wait; after a new plug-in instance it looks again)
- **Verified:** 2026-12-08: `tests_review::issue133_editors_look_for_their_instance_only_after_a_change` fails when every frame looks ("waited 1.5s for the lock")

### 422. `change_speed` has no ratio limit (hardening) (Low)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-12, commit `614d5152`: `change_speed` limits the ratio to `1/STRETCH_MAX..=1/STRETCH_MIN` and takes 1 for a value that is not finite.. Test: `issue422_change_speed_is_bounded`
- **Verified:** 2026-12-12: mutation: the ratio limited to 0.01-100 instead of 0.1-10 → `issue422_change_speed_is_bounded` fails (4,800,000 frames)


### 416. Automating a delay time resizes delay lines on the audio thread (Medium)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-09, commit `44676c6f`: Delay, Analog Delay and Chorus/Flanger lines are made with room for their longest time (`line_with_room`: 5 s, 5.5 s and 0.25 s), so a new time resizes within it, never allocating on the audio thread. Test: `tests_review::issue416_a_new_delay_time_allocates_nothing` (retune and the next block under the counting allocator: 0)
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue416_a_new_delay_time_allocates_nothing` fails with it undone); its rest, #607 and #595, is in FIXED.md

### 527. Opening the Parametric EQ cuts band gains beyond ±15 dB and frequencies above 22 kHz (Medium)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the Parametric EQ table's fields take every value a band may hold (gain -96..96 dB, frequency up to rate x 0.49), apart from the graph's range. Test: `tests_review::issue527_opening_the_eq_keeps_its_band_values`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue527_opening_the_eq_keeps_its_band_values` fails with it undone); its rest, #609, no longer happens (2026-12-16, in FIXED.md)

### 609. Opening the Parametric EQ now cuts 21.6-22 kHz at 44.1 kHz, and still cuts gains beyond ±96 dB (#527 in part) (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-16: no longer happens: the Parametric EQ's fields are craft-ui number fields since 0.30, which never write back a value they only show, so a 22 kHz band at 44.1 kHz, a gain past 96 dB and a frequency under 10 Hz stay as they are. Test: `issue609_opening_the_eq_cuts_nothing` (added as a guard)
- **Verified:** 2026-12-16: the test passes with the fields as they are; checked while debugging that the fields are drawn in the test (`find_named`) and the values unchanged after six frames

### 418. Chorus/Flanger, Analog Delay and Phaser tails sink into denormals (Low)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-13, 0.32.12: The Flanger/Chorus delay line, the Analog Delay's feedback and its low-pass state (`BqState::flush`) and the Phaser's all-pass states and feedback go through `flush_denormal`. Test: `issue418_feedback_tails_never_sink_into_denormals` (each of the three fails with its flush undone)
- **Verified:** 2026-12-16: mutation (again, on today's code): the Phaser's feedback without `flush_denormal` → `issue418_feedback_tails_never_sink_into_denormals` fails (the other two flushes were each checked so when fixed)

### 420. At low sample rates the Phaser goes unstable and silences the chain after it (Low)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-13, 0.32.12: `Phaser::new` keeps the sweep's top at 0.45 x rate and its bottom at most half of it. Test: `issue420_the_phaser_works_at_low_sample_rates`
- **Verified:** 2026-12-16: mutation: the sweep's top not kept under 0.45 x rate → `issue420_the_phaser_works_at_low_sample_rates` fails

### 421. An extreme EQ gain makes a band go silent for good (Low)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-13, 0.32.12: `Biquad::new` keeps the gain within ±150 dB (a non-finite gain is 0 dB). Test: `issue421_extreme_eq_gains_stay_finite`
- **Verified:** 2026-12-16: mutation: `Biquad::new` without the ±150 dB limit → `issue421_extreme_eq_gains_stay_finite` fails

### 423. The Multiband Compressor leaves channels past the 8th unprocessed (Low)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-13, 0.32.13: Each channel's band values live in a per-channel scratch (`bands`, sized with `st`), not a fixed 8. Test: `issue423_multiband_processes_every_channel`
- **Verified:** 2026-12-16: mutation: the band scratch kept at 8 channels → `issue423_multiband_processes_every_channel` fails

### 530. With "Smooth curves through fade points" off, fades with points still curve (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-13, 0.32.13: `fade_gain` and `fade_table` pass the preference as `smooth`; the test at tests_app checks the straight 0.1. Test: `tests_app::clip_preferences_shape_fades_and_overlaps`
- **Verified:** 2026-12-16: mutation: `fade_gain` and `fade_table` always smooth → `tests_app::clip_preferences_shape_fades_and_overlaps` fails

### 534. Bypassing a plug-in from the Plug-ins panel can't be undone (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The Plug-ins panel's Bypass records "Effect On/Off", as the rack's power switch does. Test: by reading (panel button)
- **Verified:** 2026-12-16: code review: the Plug-ins panel's Bypass button goes through `rack_set(.., Some("Effect On/Off"))` (`plugdock.rs`), the undo step the rack's power switch makes

### 535. Vocal Tract says "igh" words as "ei" (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): "igh" becomes "ai" after the "ai" to "ei" rule. Test: `issue535_igh_keeps_its_ai_sound`
- **Verified:** 2026-12-16: mutation: the "igh" rule taken out → `issue535_igh_keeps_its_ai_sound` fails

### 610. rack_set's by-place fallback can put a removed effect's lanes on another effect (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-13, 0.32.13: The by-place fallback (`rack::lane_target`) also needs the effect now in the slot to be new, and compares plug-ins by id (`lane_kind`). In the example A was removed, so its lanes go with it (the rule for a removed effect) rather than to C; B keeps its own. Test: `issue610_lanes_by_place_go_only_to_a_new_effect_of_the_same_kind` (both parts fail when undone)
- **Verified:** 2026-12-16: mutation (again, on today's code): the by-place fallback without the new-effect check → `issue610_lanes_by_place_go_only_to_a_new_effect_of_the_same_kind` fails

### 365. The Effect dialog never clears the readings it shows (Low)

- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Fixed:** 2026-12-17, 0.36.8: the Effect dialog sets the readings back to none after its form, as the Rack Effect window does. Test: by reading (a test written for it could not fail: without a playing preview the dialog sets none itself, so it was dropped)
- **Verified:** 2026-12-17: code review: `dialogs.rs`, `show_readings(None)` after the form

### 476. The EQ graph no longer labels 60, 80 and 90 Hz, even where they fit (Low)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-17, 0.36.8: the EQ graph's label filter takes the frequency too and offers every label under 100 Hz; `fit_labels` keeps those that fit. Test: by screenshot (`--fxshot "Parametric Equalizer"`: 40, 60, 100)
- **Verified:** 2026-12-17: screenshot: the Parametric EQ's axis shows 60 Hz between 40 and 100, which the old filter dropped

### 477. A guide name moved left of its line can run past the graph's left edge (Low)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-17, 0.36.8: a guide name is kept between the plot's edges (`min` then `max`, so the left edge wins on a plot narrower than the name). Test: by reading (drawing code)
- **Verified:** 2026-12-17: code review: `fx_ui.rs`, the guide-name placement

### 705. An absurd Multiband Compressor makeup or Amplify gain silences every effect after it until playback stops (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))
- **Fixed:** 2026-12-17, 0.36.9: `safe_value` keeps `makeup` and every `*_db` setting within ±150 dB, and Amplify and the multiband compressors limit their gain when they are made. Test: `issue705_706_absurd_gains_and_qs_stay_safe`
- **Verified:** 2026-12-17: mutation: the limits removed → the test fails

### 706. A filter band with an absurd Q from a session rings for ever (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))
- **Fixed:** 2026-12-17, 0.36.9: `Biquad::new` keeps Q within 0.05-1000 and `safe_value` has a `q` rule. Test: `issue705_706_absurd_gains_and_qs_stay_safe` (an impulse through a Q of ten million decays)
- **Verified:** 2026-12-17: mutation (a build of its own): Q unbounded above → the test fails

### 531. Opening a plug-in's Generic Controls nudges its values and marks the session changed (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-17, 0.36.10: Generic Controls write a setting back only when its control reports a change (`r.changed()`; the slider reports one only when its value moved). Test: by reading (a plug-in's log-taper setting can't be drawn in a test without a hosted plug-in)
- **Verified:** 2026-12-17: code review: `plugins::params_ui` and `cw::slider`'s change report

### 707. After an effect is dragged to another slot, its open Rack Effect window edits whatever moved into the old slot (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))
- **Fixed:** 2026-12-15, 0.36.2: the drag release moves `rack_window` and `rack_generic` with the effect (`rack::window_after_move`, the renumbering `picks_after_move` uses). Test: `issue707_the_effect_window_follows_its_effect`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: `rack_slot_moved` leaving `rack_window` where it was → `issue730_the_drag_moves_the_open_window` fails (the drag's own call of `rack_slot_moved` is #737's)

### 424. Vocal Tract's glottal phase runs away at very high pitch (Low)

- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): the test renders through `tract::render` with an intonation rising past a cycle per sample and checks the voice still sounds at the top (tail against head energy: 0.98 with the fix, 0.04 without). Test: `issue424_the_glottal_phase_always_wraps`
- **Fixed:** 2026-12-13, 0.32.12: The glottal phase moves through `tract::advance_phase`, which wraps with `rem_euclid` (a non-finite step restarts the cycle). Test: `issue424_the_glottal_phase_always_wraps`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the renderer's phase step back to a plain add-and-wrap-once → the test fails

### 528. Automating a reverb's Decay or Pre-delay rebuilds it at every step, cutting its tail (Medium)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-20, 0.36.17: the rest: Notch Filter and DeHummer keep one filter per notch or harmonic (one out of range is a neutral 0 dB filter, not left out), and Guitar Suite keeps its compressor at Compression 0 (threshold out of reach, the sound passes as it is), so automating a value never changes the chain and the effect retunes; `glides_when_automated` now tests every automatable setting at its lowest and highest, at 48 and 8 kHz, not the same settings twice (no other effect's answer changed). Test: `issue528_filter_counts_never_restart_an_automated_effect`
- **Fixed:** 2026-12-09, commit `44676c6f`: Studio, Full and Surround Reverb size their pre-delay line for the longest pre-delay and decay at that rate, so a changed Decay or Pre-delay retunes and keeps the tail; still open: Notch Filter and DeHummer rebuild when their filter count changes, and `glides_when_automated` still tests only equal settings. Test: `tests_review::issue528_reverb_decay_and_predelay_glide`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: DeHummer's out-of-range harmonics dropped again (the filter count changes) → the test fails

### 529. In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test drives `dsp::curve_editor` (the FFT Filter's curve) with pointer events: the middle point grabbed and dragged past its neighbour. Test: `issue529_a_dragged_curve_point_never_passes_its_neighbour`
- **Fixed:** 2026-12-13, 0.32.13: A dragged point moves through `dsp::move_curve_point`, which keeps its frequency between its neighbours'. Test: `issue529_a_dragged_curve_point_never_passes_its_neighbour`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the curve drag writing the point directly → the test fails

### 532. After reordering or removing a rack slot, the multi-pick points at other effects (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): in the Effects Rack panel two effects are picked by click and Ctrl+click, the first is dragged below the last with the mouse, then the arrow menu's Remove Effect takes out a slot; the picks name the same effects after each (the panel records where it drew each row, `extra.rack_rows`). Test: `issue730_the_drag_moves_the_open_window`
- **Fixed:** 2026-12-13, 0.32.13: A drag reorder and the slot menu's Remove Effect renumber the picks (`rack::picks_after_move`, `picks_after_remove`) and the selected slot. Test: `issue532_rack_picks_follow_their_effects`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `picks_after_move` and, separately, `picks_after_remove` removed at their call sites (`issue730_the_drag_moves_the_open_window` fails each time) → the test fails

### 533. A new preset can get the name of an existing one (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test clicks the Effects Rack's "Save the rack as a preset" and the Rack Effect window's "Save these settings as a preset" with a saved "... 2" left. Test: `issue533_a_new_preset_name_is_never_taken`
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): Rack and effect presets are named by `rack::free_preset_name` (the lowest free number). Test: `issue533_a_new_preset_name_is_never_taken`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: both preset-naming call sites back to count + 1 → the test fails

### 703. A CraftLibs effect's Rack Effect window offers the native effect of the same name as its (Default), and its presets (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))
- **Fixed:** 2026-12-20, 0.36.16: the rest (#746) is fixed: the window's own preset list is tested. Test: `issue729_the_preset_list_holds_only_the_effects_own`
- **Fixed:** 2026-12-16, 0.36.4: the Rack Effect window takes the effect's default from `rack::default_of` (a plug-in's own parameters at their defaults; a hosted plug-in none) and its saved presets by `lane_kind` of each preset's effect, not by name. Test: `issue703_a_craft_effect_has_its_own_default_and_presets`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #746 (proven today)

### 364. Rack effect windows copy the slot and take the engine lock every frame for every effect (Low)

- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Fixed:** 2026-12-21, 0.36.41: a Rack Effect window looks up its playing instance (`with_live_proc`, which copies the slot and takes the engine's lock) only for effects with readings (`fx3::has_readings`: the Loudness Meters, Automatic Pitch Correction). Test: `issue364_only_meter_windows_look_up_the_playing_instance` (a test-only count of look-ups: a Convolution Reverb window makes none over five frames, a Loudness Meter window one each frame)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: every effect window looking up its playing instance → the test fails

### 754. A DeHummer with a huge Harmonics value from a preset or session file can abort AudioCraft on one allocation (High)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 5); brought in by #528's fix (0.36.17)
- **Fixed:** 2026-12-20, 0.36.29: `Effect::make` builds at most `DEHUM_MAX_HARMONICS` (10, the panel's range) DeHummer filters whatever Harmonics a preset, the clipboard or a .sesx holds, so it never asks for gigabytes at once. Test: `dsp::dehum_tests::issue754_a_huge_harmonics_value_is_capped`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the harmonics cap removed (the test program aborts on an 85 GB allocation) → the test fails

### 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 panel test was never committed (the commit holds no #536 change), so it is written again: the test draws the effect's settings panel (`Effect::ui`) headless with the range at 180° and a point at +300°: it reports a change and fits the point, and drawn again reports none. Test: `issue536_phase_range_switch_counts_as_a_change`, its earlier checks kept.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): the test draws the effect's settings panel (`Effect::ui`) with the range switched to 180° and a point at +300°: it reports a change and fits the point. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `dsp::fit_phase_points` clamps the points and reports a moved one as a change. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation at the call site: `Effect::ui` ignoring `fit_phase_points`'s change → the test fails

### 802. An automation lane that can't be applied is skipped without a word (Low)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.37.1: `lanes::lane_problem` tells why a lane can't be applied ("setting not found", "its slot holds another effect", "its effect was removed"); the lane picker marks such lanes with the reason, and when Multitrack playback starts the status line names them ("Automation not applied: Track 1: Gone (setting not found) and 2 more ..."). A rebuild refused by the effect builder (its queue full) is noted on the builder; after a second of refusals the status line says the effect is held at its last setting, once a playback (src/lanes.rs, src/app.rs, src/dsp.rs `builds_refused_for`). Tests: `issue802_a_lane_that_cant_be_applied_is_marked_and_named_at_play` and `issue802_a_refused_rebuild_is_said_after_a_second` (src/tests_review.rs). Stress re-run: B4 is ok: "the lane list marks it: setting not found; playback names it: Track 1: Gone (setting not found)".
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `6be3a6ef`: all three parts by mutation: `say_lane_problems` removed (app.rs:3923), `watch_build_refusals` removed (app.rs:4902) and the refusal not noted in `send_build` (dsp.rs:4780) each fail their test

### 810. #801's test can't tell a Chorus or Flanger depth jump, or a Center Channel level jump, from a glide (Low)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #801
- **Fixed:** 0.38.2: tests (no code change): `stress::tests::issue810_a_jumping_depth_level_or_predelay_glides` jumps a Chorus's and a Flanger's depth and the Center Channel's level every 100 ms and compares the output's largest second difference (how sharply it bends from one sample to the next, which the running sweep barely changes and a jump in a delay's read position or a gain shows at once) with the effect held at either end: within three times; `issue801_moved_delays_glide` gained Full Reverb's pre-delay. A stopped sweep, as the plan said, sits at its zero, where the depth changes nothing; the second difference works with the sweep running.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: glides made instant: Chorus/Flanger depth (dsp.rs:6141) fails `issue810_…` (76.6% vs held 3.7%, 74.7%), Center Channel level (fx2.rs:700) fails (41.6%); the reverb taps (fx2.rs:1134) fail `issue801_moved_delays_glide` incl. Full Reverb predelay

### 801. Automating a delay time clicks: Delay, Echo, Analog Delay times, Chorus and Flanger depth and reverb pre-delay jump each block instead of gliding (Medium)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.38.2: the rest is #810 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: its rest, #810, proven (see #810)

### 817. Several Convolution Reverbs still do their block-fill FFTs in the same block: #805's staggering of instances isn't done (Low)

- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #805
- **Fixed:** 0.38.3: the rest is #827 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: its last part, #827's test, proven; the earlier parts proven at `6be3a6ef`. The Convolution Reverb output is bit-identical to `36fff627` after the cleanup (4 presets with the long cathedral tail, 48/96/192 kHz, 1-3 channels, uneven buffers: hash `15c3ab5acb74876c` both)

### 805. Convolution Reverb does a long impulse response's work in one block of 32: a 64-track 192 kHz session with ~14 of them runs over the block's deadline every 85 ms (Low)

- **Found:** 2026-12-22, `audiocraft --stress` re-run after #799 (0.37.1), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.38.3: the rest is #827 (with #817) (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: proven through #817 and #827

### 859. A slider drag in a Rack Effect window becomes two Undo steps when the button is released in the same frame as the last move (stress C1: Loudness Meter) (Medium)

- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Fixed:** 1.0.3: the rest is #863 (the session's racks) and #864 (the Track EQ test on Linux).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: file rack: the shared `pointer` back to `any_down()` (layout.rs:482) fails "one step for the drag" (3 vs 2); Track EQ: `session_hist_catch_up(false)` (layout.rs:488) fails 3 vs 1

### 863. #859 is still open for Track, Master and Clip racks: a quick slider drag there is still two Undo steps (Medium)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: the session's catch-up counts the release frame as the pointer still down too (`any_down() || any_released()`, src/layout.rs; one `pointer` now serves the rack's and the session's catch-up). Test: `issue863_a_session_rack_slider_flick_is_one_undo_step` (a track's, the Master's and a clip's Rack Effect window: the Mix flicked and let go in the move's frame is one step, one Undo back, Redo forward).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: layout.rs:483 back to `any_down() || typing` fails "track: one step for the drag" (3 vs 2); the master-only and clip-only cases each fail the same way

### 870. #363: the caret check is untested and asks about the foreground thread (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: the caret check asks about this thread (`GetGUIThreadInfo(GetCurrentThreadId())`), and `focus_takes_text` is reached by a test with a real window and caret (src/plugdock.rs). Test: `issue870_a_window_with_a_text_caret_takes_space` (a popup that never becomes the foreground: without a caret no, with a blinking caret yes, the caret gone no).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: `GetGUIThreadInfo(0)` put back (plugdock.rs:1164) or `caret ||` taken out (:1632) each fails the caret test at tests_review.rs:12602

### 911. Convolution Reverb builds its impulse in the audio callback for any room but the default (High)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.2: what an effect needs built (`dsp::Ready`: a reverb's room, an FFT curve) is worked out before the engine lock is taken and only put in place under it, for the rack, the effect dialog, the plug-in dock, the mix and Play. (with #930) Test: `tests_fxcraft::issue911_a_room_is_ready_before_it_plays`, `tests_fxcraft::issue930_nothing_is_built_under_the_engines_lock`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test `issue911_no_block_played_works_a_room_out`): silent first frame undone: a block after Play costs 36M cycles instead of 0.5M; room no longer built elsewhere: 17M after a change. The old test fails too, but calls the processor directly; the new one goes through Play, Stop and a rack change in the app. Measured as the audio thread's own work: craft's reverb works its impulse out in memory it already has, so an allocation count does not see it (tried).

### 912. An automated level cut can play tens of dB louder than asked in several craft effects (High)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.2: a lowered limit holds the old gain until the limiter's own delay has passed, with glides in dB (`fxcraft::Rest`; with #931). Test: `tests_fxcraft::issue931_a_lowered_limit_bursts_nowhere`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `issue912_...`: 4 places undone one by one: -35 dB gives -24; Hard Limiter -10 gives 0; Mastering -10 gives 0; Dynamics -35 gives -30.

### 930. Changing the Convolution Reverb's room or an FFT curve in a rack or dialog can still drop out: built under the engine lock (High)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.3 (#956): with a track worker late nothing is built under the lock either: the sync waits for the next frame. Test: `tests_review::issue956_a_sync_that_could_not_ask_waits`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test `issue930_the_plugins_panel_builds_outside_the_lock`): `issue930_nothing_is_built_...`: Play, file rack, session mix and dialog undone one by one, each "built under the lock"; the Plugins panel only by the new test; the owed mix by `tests_review::issue956_...`. Left, reading only: `Shared::catch_up_flush` still builds under the lock when a flush was owed after a late worker; it is silent until then anyway.

### 951. A lane on a rack Convolution Reverb's room or an FFT Filter plug-in's curve allocates on the audio thread and is not heard while it moves (High)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-30, 1.7.3: `same_shape` and `copy_numbers_from` have a `Plugin` arm (same id, parameter names in order and saved state; the values are copied). The rebuild state of a slot is one record now (`dsp::Rebuild`): one build out at a time for every effect, its settings in a copy made on the interface thread, and no `clone` of settings with lists left in `request_rebuild`. The lane is heard while it moves. Test: `tests_fxcraft::issue951_a_moving_lane_on_a_plugins_slow_setting` (through `render_mix`, allocations counted); `issue800_live_effects_with_moving_lanes_allocate_nothing` plays craft's rack plug-ins too.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `issue951_...`, live path: 20 allocations in one block on the audio thread.

### 884. Feature: AudioCraft's own effects back as "<Name> Classic" (1.6.0: "Extra") beside craft's, with notes (Low)

- **Found:** 2026-12-29, version 1.5.0 (asked for by the person; a new feature, not a bug)
- **Fixed:** 2026-12-29, 1.6.0: 25 Extras (`src/fxextra.rs`, `Effect::Extra`): 1.4.0's code for each, its settings (the Reverb's Width, the Tube-modeled Compressor's Drive, the Guitar Suite's Tone, the Hiss Reduction's Above) kept with craft's effect again when a session is saved; under each counterpart in the Effects menu and the rack's list, with commands, scripts, MCP; a note on both in the dialog, rack window and menu tooltip (one table, `fxextra::EXTRAS`, docs/CRAFT-LIBS.md tested against it); Use the Extra Version (dialog, rack window, slot menu, `rack.use_extra_version`, one undo step, lanes kept). Tests: `extra_effects_sound_as_1_4_0_did` (87 cases rendered by b4899030, bit-exact on Windows x86_64), `fxextra::tests::*` (pairs, notes, commands, docs, wild values, the 1.0.6 fixture, sessions, the switch and its undo), the 1.4.0 tests of that code (`fxextra::old_tests`), `sessions_with_old_effect_settings_save_and_open` (nothing dropped now).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: a Classic playing craft's effect: `tests_dsp_golden::extra_effects_sound_as_1_4_0_did` and `fxextra::tests::every_pair_is_there` fail. Commands, notes, docs, sessions, switch with undo and lanes: their tests exist and pass, read, not undone one by one.

### 915. The DeEsser cuts treble almost all the time at its default settings (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the threshold goes over 18 dB higher (a level of the sibilance as heard at the usual -18 dBFS, against craft's own scale): the default -30 is craft's default -12. Ordinary sound loses 0.5 dB of treble in the test where it lost 6.3. The knob covers what craft plays (-58..-18 dB); stored values stay as they are. Test: `tests_fxcraft::issue915_the_deesser_takes_sibilance_only`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: ordinary sound loses 6.3 dB of treble.

### 916. Automating an FFT Filter point can overrun small audio buffers (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: a moved point never sets craft's curve on the audio thread: the effect builder makes the new curve and it fades in (`heavy`, `CraftFx::retune_mut`), nothing allocated or freed there; an offline render still sets it in place, exactly (`Processor::update_here`). Test: `tests_fxcraft::issue916_a_moving_curve_is_built_elsewhere`, `issue800_live_effects_with_moving_lanes_allocate_nothing`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test `issue916_a_lanes_curves_come_from_the_builder`): old: "not in place"; new, live path: 0 curves asked of the builder in 94 blocks.

### 917. A setting can stay at its old value after a list in an effect changes length (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `take` drops what it holds past the settings sent. Test: `tests_fxcraft::issue917_no_setting_stays_behind_when_a_list_changes`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the removed notch's setting stays (2 instead of 0).

### 918. Adding a Classic effect in front of another Classic cuts the other one's tail (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: every slot takes its own instance (by uid) first, then the others look for one; two Classic effects are the same only when their effects are (`Effect::same_kind`). Test: `tests_fxcraft::issue918_a_classic_in_front_keeps_the_next_ones_tail`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test `issue918_another_of_the_same_kind_in_front_takes_no_tail`): `issue918_a_classic_...` fails only with both parts undone (own slot first; kinds of Classics compared): either one alone keeps the tail. New test, own-slot-first undone: the tail goes from -21 to -180 dB. the kinds comparison has no effect of its own in any test (a second guard).

### 919. A Dynamics limit can be passed for some milliseconds when the make-up becomes a cut (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: craft's limiter threshold follows the gain after it while that glides, in steps of 32 frames (`CraftFx::follow_limit`). Test: `tests_fxcraft::issue919_the_limit_holds_while_settings_jump`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: -12 dB heard, the limit is -20.

### 920. Parametric EQ bands that do not fit craft's slots are silently dropped (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: bands craft has no slot for (a notch or band-pass, a second pass filter or shelf, a sixth peak) make the whole equalizer play on AudioCraft's original one (`kept_original`), its curve drawn, and the dialog says so. Test: `tests_fxcraft::issue920_923_924_nothing_is_left_out_without_a_word`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: "a notch band" is not told/played; the dialog's text by the new #921 test.

### 922. Effects on files with more than two channels may be made anew in the audio callback (unconfirmed) (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: confirmed: nothing prepared the chain again after a flush. The chain keeps its channel count and makes every processor ready for it (`Chain::make`): after a Stop, an edit and a rate change. Test: `tests_fxcraft::issue922_a_stop_keeps_the_channels_ready`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test `issue922_play_from_another_place_makes_nothing_anew`): both: 24 allocations in the first block instead of 0 (1 channel); 6 channels not reached, the 1-channel case fails first.

### 923. A DeHummer set to another frequency than 50 or 60 Hz notches the wrong one (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: any frequency but 50 and 60 Hz plays on 1.4.0's own notches, side by side with craft's (`HumFilter`): it changes between them with a fade, so lanes on the frequency stay and never restart it (instead of leaving it out of the lanes, which would have stopped saved ones). Test: `tests_fxcraft::issue923_the_hum_frequency_sweeps`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: both tests: 100 Hz is not taken out.

### 924. An FFT Filter curve with more than eight points loses its detail (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: a curve of more than eight points plays on AudioCraft's original FFT Filter, and the dialog says so. Test: `tests_fxcraft::issue920_923_924_nothing_is_left_out_without_a_word`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the 9-point curve is not told.

### 925. A Rate Divide set on an older session's Bit Crusher is lost when the effect is built again (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.2: a Rate Divide is written in Hz into the entry the older session already has, so the places of its lanes stay (`craftfx::save_value`; with #929). Test: `tests_fxcraft::issue929_a_rate_divide_leaves_the_lanes_alone`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test `issue925_the_dialog_of_an_old_bit_crusher`): both fail; the new one drags the knob in the dialog (the old one never used the dialog's own code).

### 926. Changing an old Bit Crusher's sample rate while it plays does nothing (Low)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the old rate in Hz is heard at once and worked out again at another device rate. Test: `tests_fxcraft::issue925_926_an_old_bit_crushers_rate`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: 6 instead of 3: not heard at once.

### 927. The rack plug-in Convolution Reverb still builds its impulse in the audio callback when its room changes while playing (unconfirmed) (Medium)

- **Found:** 2026-12-30, commit `b591905c` (reported by the 1.7.1 fix run, not checked by the review session)
- **Fixed:** 2026-12-30, 1.7.3 (#951): a lane on the plug-in's room or curve allocates nothing in the callback and is heard while it moves; exports take each value at its block (#952). Test: `tests_fxcraft::issue951_a_moving_lane_on_a_plugins_slow_setting`, `tests_fxcraft::issue952_an_export_follows_a_plugins_lane`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test the new #911 test): `issue927_...`: "not in place"; new test, through the app's rack: 15-17M cycles in a block instead of about 1M.

### 928. The DeEsser window's curve is always drawn 24 dB deep, whatever Max Reduction says (unconfirmed) (Low)

- **Found:** 2026-12-30, commit `b591905c` (reported by the 1.7.1 fix run, not checked by the review session)
- **Fixed:** 2026-12-30, 1.7.2: confirmed in the code; the graph is drawn from `dsp::deesser_curve`, which takes Max Reduction. Test: `tests_fxcraft::issue928_the_deessers_graph_follows_max_reduction`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the graph is the same for every Max Reduction.

### 929. Rate Divide on an old Bit Crusher redirects the slot's automation lanes to other settings (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.3 (#955): the divide itself is kept, so it is the same one on every device. Test: `tests_fxcraft::issue929_955_a_rate_divide_is_kept_and_leaves_the_lanes_alone`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the setting moves to the end of the list, lanes shift.

### 931. A Hard Limiter ceiling that jumps below -24 dB bursts louder for about 20 ms (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: a lowered limit holds the old gain until the limiter's own delay has passed, with glides in dB (`fxcraft::Rest`). Test: `tests_fxcraft::issue931_a_lowered_limit_bursts_nowhere`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: both parts: 19.2 dB and 9.3 dB louder on the way.

### 932. An FFT Filter lane that returns to its value during a rebuild can stay on the wrong curve (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.3 (#953): the build a lane has left is waited for and its answer not played. Test: `tests_fxcraft::issue953_fast_swings_while_a_build_is_out`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the lane's 0 dB is heard as -29.9.

### 933. A new room or FFT curve not faded in yet is lost when the effect is made for more channels (Low)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: an effect made again for more channels is made from the newest settings, the ones not faded in yet included. Test: `tests_fxcraft::issue933_more_channels_keep_the_newest_room`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the old room comes back.

### 934. A room or FFT curve changed while stopped is not what the next Play starts with (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: while stopped, the new effect is taken whole instead of waiting for a fade nothing plays. Test: `tests_fxcraft::issue934_play_starts_with_what_was_set`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: file rack and session mix, each undone. the preview's part is not testable: Stop drops the preview, so nobody reaches it (read).

### 935. A DeHummer lane returning to 50 or 60 Hz rings out old hum (Low)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: the filter craft's hum remover rested on is cleared when it comes back. Test: `tests_fxcraft::issue935_no_old_hum_rings_out`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: old hum at -5.1 dB.

### 952. Exports lag behind a lane on a rack Convolution Reverb's room or an FFT Filter plug-in's curve (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-30, 1.7.3: `PluginProc::update_here` forwards to `CraftFx::update_here` (`update` and it are one function, `set`). Test: `tests_fxcraft::issue952_an_export_follows_a_plugins_lane` (through `mixdown`, both plug-ins and the built-in filter).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: 25 builds in an export instead of 1.

### 953. An FFT Filter lane that swings quickly copies the effect on the audio thread (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-31, 1.7.4: the rest, #966: a refused value is taken back out of the played copy, so a second lane or a rack edit has none to send. Test: `tests_fxcraft::issue966_a_refused_value_is_not_sent_later` (through `render_mix`: a second lane, and an edit of the rack).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: 1 allocation on the audio thread at block 30.

### 954. Editing a session while a lane moves an FFT curve or a rack reverb's room can stutter the window (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-30, 1.7.3: `wants` and `sync_with` ask one function (`ChainCache::due`) what a chain should hold: the rack with what the lanes last set on the chain's own copy, None when it holds that already. The kept `auto_last` and the `exact` answer it needed are gone. Test: `tests_fxcraft::issue954_a_fader_builds_nothing_while_a_lane_moves` (through `refresh_mix`, also with the value still on its way).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: a fader move builds an FFT Filter.

### 955. Rate Divide set on an old Bit Crusher plays as another divide when the device's rate differs (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-31, 1.7.4: the rest, #967: a lane's unit goes by its name, not by its value, so one in Hz stays in Hz down to 0. Test: `tests_fxcraft::issue967_an_old_rates_lane_stays_in_hz` (8000 to 0 Hz, two device rates, Undo).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: 1.088 instead of 1 at 48 kHz.

### 956. A reverb room or FFT curve can still be built under the engine lock when a track worker is late (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-31, 1.7.4: the rest, #965: a flush owed together with the sync waits for it. Test: `tests_review::issue965_a_flush_waits_for_the_sync_owed_with_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `tests_review::issue956_...`: not owed but made there; `ready_owed` undone: built under the lock. `ready_owed`'s "busy is not nothing" answer alone (9562) undone fails no test: read, looks right.

### 965. A seek while a track worker is late can play the new place through the effects from before an edit (Medium)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.4: the flush asks one rule, `Shared::can_flush`: no worker busy and no sync owed. The frame's catch-up, the waker and a seek (`flush_outside`, which then owes the flush too) all go by it; the waker's own check is gone. Test: `tests_review::issue965_a_flush_waits_for_the_sync_owed_with_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_review::issue965_a_flush_waits_for_the_sync_owed_with_it. both call sites (catch-up flush, flush from outside).

### 966. A value a lane has already left can still be played when the slot has a second lane or its rack is edited (Medium)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.5: nothing is put back any more: a refused lane is still owed and set anew on the next block, wherever it is by then, so a value it has left is never sent, and every lane of the effect goes into one request (#973). Test: `tests_fxcraft::issue966_a_refused_value_is_not_sent_later`, `issue973_two_slow_lanes_of_one_effect_both_follow`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue966_a_refused_value_is_not_sent_later.

### 967. An old Bit Crusher lane in Hz that goes down to 50 Hz or lower loses the effect once a Rate Divide is set (Medium)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.5: a lane drawn in Hz stays in Hz only while it has those keyframes (#974). Test: `tests_fxcraft::issue967_an_old_rates_lane_stays_in_hz`, `issue974_an_old_rates_lane_drawn_anew_is_one_of_divides`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue967_an_old_rates_lane_stays_in_hz.

### 973. Two slow lanes on one effect: the second stands still while the first moves (Medium)

- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Fixed:** 2026-12-31, 1.7.5: `render_mix` sets every due lane of an effect first and makes one request for them all; a refused one is still owed and nothing is put back, so #966 stays solved without a rule of its own. Nothing is allocated. Test: `tests_fxcraft::issue973_two_slow_lanes_of_one_effect_both_follow` (Effects menu and rack FFT Filter, both lanes moving), `issue966_a_refused_value_is_not_sent_later`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue973_two_slow_lanes_of_one_effect_both_follow.

### 974. New keyframes on an old Bit Crusher's rate lane are played as Hz when they were written as Rate Divide values (Medium)

- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Fixed:** 2026-12-31, 1.7.6: lanes without keyframes follow their setting again, whatever it is (#987). Test: `tests_fxcraft::issue987_an_empty_lane_reaches_its_settings_value`, `issue974_an_old_rates_lane_drawn_anew_is_one_of_divides`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue974_an_old_rates_lane_drawn_anew_is_one_of_divides, issue974_the_menu_names_a_lane_for_what_it_holds. 4 parts.

### 987. An automation lane without keyframes keeps an outdated range after its setting is raised past it (Low)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.7: lanes without keyframes still follow their setting, at each undo step (#989), and where a setting's own range is not known the lane's is only ever widened (#988). Test: `tests_fxcraft::issue987_an_empty_lane_reaches_its_settings_value`, `issue988_a_lane_drawn_anew_keeps_its_values`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue987_an_empty_lane_reaches_its_settings_value.

### 989. Dragging a clip can stutter when a session has automation lanes without keyframes (Medium)

- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Fixed:** 2026-12-31, 1.7.8: nothing is refitted any more, in a drag or at its end: a lane without keyframes has no name or range of its own; they come from its setting where they are needed (`Track::lane_look`) and become the lane's at its first keyframe (`settle_lane`). Test: `tests_fxcraft::issue989_a_clip_drag_looks_at_no_settings`, `issue1000_undo_brings_no_old_range_back`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue989_a_clip_drag_looks_at_no_settings.

### 995. Redrawing a lane of AudioCraft's own effects can cut its keyframes to a smaller range (Medium)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2026-12-31, 1.7.9: one more keyframe on a lane that has some is not cut to its old guessed range either (#1001). Test: `tests_fxcraft::issue1001_a_drawn_lane_grows_to_its_settings_range`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue995_a_lane_reaches_where_its_knob_does. 2 parts.

### 998. An empty lane gets a wrong, wider range when its plug-in is missing or not scanned yet (Medium)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2026-12-31, 1.7.9: a lane that was first shown before its plug-in was scanned is saved with the plug-in's range too (#1002). Test: `tests_fxcraft::issue1002_a_saved_lane_has_its_plugins_range`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue998_a_lane_keeps_its_range_while_its_plugin_is_not_found.

### 999. An empty lane on a setting of unknown range only ever grows (Low)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2026-12-31, 1.7.9: a value far too large that an assistant or a script gave is forgotten with its keyframes (#1006). Test: `tests_fxcraft::issue1006_a_lane_forgets_the_range_its_keyframes_gave_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue999_an_empty_lane_shrinks_again.

### 1000. After Undo or Redo an empty lane can keep an outdated name and range (Medium)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2026-12-31, 1.7.8: see #998: nothing is stored that Undo or Redo could bring back. Test: `tests_fxcraft::issue1000_undo_brings_no_old_range_back` (the range, the keyframes drawn, and the names on screen).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1000_undo_brings_no_old_range_back. fails at "undone" with the old refit put back at open and at each step.

### 1001. A script's keyframe on a lane with keyframes is still cut to an old guessed range without a word (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2027-01-01, 1.8.1: a drawn lane grows to the knob's own range, not to a value typed past it (#1017); the rule is in one place, the docs of `AutoParam`. Test: `tests_fxcraft::issue1001_a_drawn_lane_grows_to_its_settings_range`, `issue1017_a_typed_value_does_not_stretch_a_drawn_lane`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1001_a_drawn_lane_grows_to_its_settings_range. 3 parts; the script part is not reachable today, see remarks.

### 1002. An empty lane first shown before its plug-in was scanned gets a wrong, narrow range in later sessions (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2027-01-01, 1.8.1: how far a plug-in's setting goes is saved with lanes that have keyframes too (#1016). Test: `tests_fxcraft::issue1016_a_lane_remembers_how_far_its_plugin_goes`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1002_a_saved_lane_has_its_plugins_range.

### 1003. Redrawing a lane can let values through that playback used to cut, which can be suddenly loud (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2027-01-01, 1.8.1: what was cut when it played is stored as it played, and every other curve stays as it is (#1013; `curves::keep_played`, which replaces `keep_within`). Test: `tests_fxcraft::issue1003_a_grown_lane_lets_nothing_through_it_cut_before`, `issue1013_a_keyframe_changes_nothing_beside_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1003_a_grown_lane_lets_nothing_through_it_cut_before. 3 parts.

### 1004. Some settings of AudioCraft's own effects reach less far than in 1.7.7 (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2026-12-31, 1.7.9: a setting goes as far as its name says and as its knob goes, inside what is safe (`Effect::full_range`). Test: `tests_fxcraft::issue1004_no_setting_reaches_less_far_than_its_name_says` (every setting of every effect, and the DeHummer's Q at 2 as an assistant sets and draws it).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1004_no_setting_reaches_less_far_than_its_name_says.

### 1006. A lane on a setting of unknown range drawn by an assistant or a script still only ever grows (Low)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2027-01-01, 1.8.1: the second range of a lane means one thing, how far its setting goes as last known, and is kept up to date (#1016). Test: `tests_fxcraft::issue1006_a_lane_forgets_the_range_its_keyframes_gave_it`, `issue1016_a_lane_remembers_how_far_its_plugin_goes`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1006_a_lane_forgets_the_range_its_keyframes_gave_it.

### 1014. An old Bit Crusher lane in Hz with a damaged range plays at 50 Hz or less (Low)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.1: the unit is checked in one place for all callers (`Track::lane_setting`): a lane in Hz never takes the range of divides, and gets one that holds its keyframes. Test: `tests_fxcraft::issue1014_a_damaged_lane_in_hz_stays_in_hz`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1014_a_damaged_lane_in_hz_stays_in_hz.

### 1015. A damaged session with a `before` range that is no number opens, but can't be opened again once saved (Medium)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.2: #1028 did the rest, and #1026 and #1027 the two repairs that did harm.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1015_a_damaged_session_opens_again_once_saved; also new issue1015_a_damaged_file_opens_saves_and_opens. 4 parts; the new test goes through real files.

### 1016. A lane with keyframes forgets how far its plug-in's setting goes, and is wrong once cleared in a later session (Medium)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.1: the range kept beside a lane (`AutoParam::reach`, in the file `before` as ever) is how far the setting goes, as last known. It is written for every lane on a plug-in's setting, and used only while nobody knows it and the lane is empty. Test: `tests_fxcraft::issue1016_a_lane_remembers_how_far_its_plugin_goes`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue1016_a_lane_remembers_how_far_its_plugin_goes (saving), new issue1016_a_plugin_that_goes_leaves_its_range (settle_lane). no test covered the second part.

### 1017. A lane with keyframes can get a far too wide range that stays after its setting goes back (Low)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.1: `Reach::Knob` is the knob's own range; the value now counts only for a lane without keyframes and its first one (`Setting::shown_range`). Test: `tests_fxcraft::issue1017_a_typed_value_does_not_stretch_a_drawn_lane`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1017_a_typed_value_does_not_stretch_a_drawn_lane.

### 1026. Opening a damaged session can make a plug-in's automation lanes drive the wrong settings (Medium)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.3: #1039 and #1042 did the rest: the mark for a setting that is not set is gone as soon as the plug-in is there. Tests: `tests_fxcraft::issue1026_a_damaged_setting_keeps_its_place`, `issue1042_a_damaged_setting_is_what_its_plugin_plays`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1026_a_damaged_setting_keeps_its_place. 2 parts.

### 1027. A damaged keyframe that played as silence now plays at full level (Medium)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.3: #1041 did the rest. Test: `tests_fxcraft::issue1041_every_band_is_repaired`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1027_a_damaged_number_gets_no_louder. 3 parts.

### 1028. A damaged effect kept from an imported session still makes the saved session impossible to open (Low)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.2: the settings of an effect kept from an imported session are repaired with the rest: one that is no number is 0, and its place is kept. Tests: `tests_fxcraft::issue1026_a_damaged_setting_keeps_its_place` and `issue1015_a_damaged_session_opens_again_once_saved`, which now has such an effect.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1026_a_damaged_setting_keeps_its_place, issue1015_a_damaged_session_opens_again_once_saved.

### 1029. A script's keyframe on a curve that leaves the old range becomes a narrow spike (Medium)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.3: #1040 did the rest: the handles beside the new keyframe are shortened together, and only as far as the curve needs. Tests: `tests_fxcraft::issue1029_a_keyframe_on_a_cut_curve_is_no_spike`, `issue1040_a_keyframe_leaves_the_curves_beside_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue1029_a_keyframe_on_a_cut_curve_is_no_spike, issue1013_a_keyframe_changes_nothing_beside_it, new issue1030_a_dragged_keyframe_stays_the_selected_one (drag). no test covered the drag.

### 1039. A playing plug-in keeps the last value when its setting goes back to not set (Low)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: a playing plug-in whose setting is not set again gets its saved state loaded again, or the setting's default without one (`PluginProc::set`), which is what a fresh one plays. Test: `tests_fxcraft::issue1039_a_setting_not_set_again_plays_as_in_a_fresh_one`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1039_a_setting_not_set_again_plays_as_in_a_fresh_one. the fix has a side effect: new finding N1.

### 1040. Adding a keyframe still flattens the curves beside it that never left the range (Medium)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: the handles beside a new keyframe are left as they are where the curve itself stays in the lane's old range (and the new value), however far they point; else both are shortened by one factor, as far as the curve needs (`curves::pull_in`). Test: `tests_fxcraft::issue1040_a_keyframe_leaves_the_curves_beside_it`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1040_a_keyframe_leaves_the_curves_beside_it.

### 1041. An EQ band past the default effect's bands still goes from minus infinity to 0 dB (Low)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: every band is repaired: one past those a new effect has is as the first one of its list. Test: `tests_fxcraft::issue1041_every_band_is_repaired`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1041_every_band_is_repaired.

### 1042. A plug-in's setting that is not set is shown at its default, and a keyframe stores that (Low)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: when a session opens, and after a scan for plug-ins, the plug-in says with its saved state loaded what such a setting is, and that value takes the mark's place, in the undo steps too, without an undo step or the unsaved mark (`plugins::settle`, `App::scan_plugins`). While the plug-in is missing the value is unknown: no line in the lane, Add is greyed out, and the assistant and scripts get none. Test: `tests_fxcraft::issue1042_a_damaged_setting_is_what_its_plugin_plays`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1042_a_damaged_setting_is_what_its_plugin_plays. 6 parts; new issue1042_a_scan_settles_every_rack_and_session covers the Master's and clips' racks, a parked session and undo steps.

### 921. Several effect knobs go past what craft plays (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Fixed:** 2027-01-02, 1.8.4: the Parametric Equalizer plays its gain up to +40 dB; Chorus/Flanger Speed and the Analog Delay's time end where craft's effects do (`fxcraft::least`), and a lower stored value is said in the dialog. Tests: `tests_fxcraft::issue921_no_knobs_end_is_left_out_without_a_word`, `issue921_the_dialogs_knobs_stop_where_craft_does`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes, for each of its four parts (EQ gain, the notes, the Speed and the Delay knob): `issue921_no_knobs_end_is_left_out_without_a_word`, `issue921_the_dialogs_knobs_stop_where_craft_does`.

### 1013. Adding a keyframe can flatten curves already on the lane that were never cut (Medium)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-02, 1.8.4: each stretch of a lane is stored as finely as its own curve asks for (`curves::lane_tolerance`: 0.002 of what the curve spans, no more than that of the range), so the range no longer matters. Tests: `tests_fxcraft::issue1013_a_wider_range_keeps_a_small_curve`, `issue1013_a_keyframe_changes_nothing_beside_it` (measured against the range from before the keyframe now).
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes (237.5 Hz became 200): `issue1013_a_wider_range_keeps_a_small_curve` and the new test `issue1013_many_keyframes_far_out_keep_small_curves`. The finer tolerance in `settle_lane` is read only: no test notices it.

### 1051. An effect starts at its knob's value and glides to its lane's, so a quiet start is loud for a moment (Low)

- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Fixed:** 2027-01-02, 1.8.4: an export's effects are made with their lanes' values at its start (`ChainCache::sync_from`), and playback sets them before its first block (`ChainCache::start_lanes`, from Play, Play with pre-roll, scrubbing and a flush that was owed). Tests: `tests_fxcraft::issue1051_an_export_starts_at_its_lanes_value`, `issue1051_playback_starts_at_its_lanes_value`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: each of the five callers (export, Play, pre-roll, scrub, owed flush) undone by itself fails a test, with the fix they pass; new tests `issue1051_every_start_is_at_its_lanes_value`, `tests_review::issue1051_an_owed_flush_starts_at_the_lanes_value`.

## Interface (203: 1 High, 96 Medium, 106 Low)

### 537. OK in New Audio File closes the other open files without asking, losing unsaved edits (High)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: OK in New Audio File no longer closes the other open files: they stay open with their edits. Test: `tests_review::issue537_new_audio_file_keeps_the_other_files`
- **Verified:** 2026-12-09: `tests_review::issue537_new_audio_file_keeps_the_other_files` fails with the fix undone in a copy of main at `84fa68f5`

### 70. Decoder probes can hang the window (Medium)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `-version` probes stop the program after 5 s (`ffmpeg::probe_version`). Test: `tests_review::item70_a_hanging_decoder_probe_is_stopped`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 136. Diagnostics repairs or deletes in the wrong file (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Diagnostics' results are kept with the file and audio they were found in and let go when either changes; Mark All sorts the markers. Test: none (panel)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 137. Markers panel edits in Multitrack are never saved (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: a marker renamed, moved or removed in the Markers panel marks the session changed (and the undo safety net records it). Test: none (panel)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 138. Marker and metronome edits are outside Undo (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Was:** Fixed in part, see #290 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest: a file's markers are kept with each step of its history; a marker change is a step of its own (or part of an edit made with it), and Undo/Redo bring the markers back. Test: `tests_review::item138_file_markers_are_in_undo`
- **Fixed:** 2026-12-05, commit `8617e7b0`: session markers and the metronome are in undo steps; a single file's markers are not yet in its history. Test: `tests_review::item138_the_metronome_is_in_undo`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 139. Showing the Properties panel changes the selected track and clip (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Height and Clip Gain are written back only when changed, in the ranges the other controls allow. Test: none (panel)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 141. The Rack Effect window follows a track index, not a track (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Rack Effect window follows its track by id each frame and closes when it goes (`App::follow_rack_window`); a session switch closes it. Test: `tests_review::item141_the_rack_window_follows_its_track`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 142. Undo keeps a keyframe selection by index: Delete removes other keyframes (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: undo, redo and history restores clear the keyframe selection. Test: `tests_review::item142_keyframe_selections_are_dropped_on_undo_and_session_switch`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 143. A clip with a negative length panics when its envelope is clicked (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. All four `ui_multi.rs` sites use `c.len.max(0.0)`, and `sanitize_loaded` repairs clips on load. Confirmed complete by round 2, part 6.
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 144. Delete Silence copies the whole file once per pause (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Delete Silence and Diagnostics' Delete All cut every range in one pass (`AudioData::without_ranges`). Test: `tests_review::item144_cutting_many_ranges_at_once_matches_one_by_one`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 145. Fade and Gain Envelope sort the curve for every sample (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the envelope's points are sorted once, not per sample. Test: existing envelope tests
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 260. Auto Heal that heals nothing undoes the wrong edit (Medium)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Auto Heal runs only in the Waveform editor and checks it can heal before recording a step (`procs::can_auto_heal`). Test: `tests_review::item260_auto_heal_that_heals_nothing_changes_nothing`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 261. A keyframe selection survives opening another session (Medium)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `forget_session_work` clears the keyframe selection, rack drag, picked effects and track rack window. Test: `tests_review::item142_keyframe_selections_are_dropped_on_undo_and_session_switch`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 264. Reveal in Explorer fails for paths with spaces or commas (unconfirmed) (Medium)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: Explorer gets `/select,"path"` as its exact command line; explorer, open and xdg-open run by full path. Test: `tests_review::item264_reveal_keeps_the_whole_path`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 290. Multitrack M marker is lost by the next Undo (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, in 0.23.13 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 343. Reset All Shortcuts empties the named shortcut set in use (Medium)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-09, commit `44676c6f`: Reset All Shortcuts goes back to AudioCraft Default first, so the named set in use keeps its keys. Test: `tests_review::issue343_reset_all_keeps_the_named_set`
- **Verified:** 2026-12-09: `tests_review::issue343_reset_all_keeps_the_named_set` fails with the fix undone in a copy of main at `84fa68f5`

### 425. Deleting tracks picked by their headers skips the routing clean-up (Medium)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-09, commit `44676c6f`: `delete_picked_tracks` deletes through `Session::delete_track` (highest place first, clearing sends and outputs to a deleted bus) and calls `forget_track_windows`. Test: `tests_review::issue425_deleting_a_picked_bus_clears_routing`
- **Verified:** 2026-12-09: `tests_review::issue425_deleting_a_picked_bus_clears_routing` fails with the fix undone in a copy of main at `84fa68f5`

### 452. Saving a workspace while a group is maximised saves the one-panel layout (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-09, commit `44676c6f`: `Workspaces::save_current` saves the layout kept while a group is maximised, not the one-panel layout. Test: `tests_review::issue452_saving_while_maximised_saves_the_whole_layout`
- **Verified:** 2026-12-09: `tests_review::issue452_saving_while_maximised_saves_the_whole_layout` fails with the fix undone in a copy of main at `84fa68f5`

### 539. Ctrl+V does nothing unless the system clipboard holds text (0.29.2) (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: an image paste (`PasteImage`) is Ctrl+V too, and every Copy or Cut in AudioCraft (audio, a clip, effects) puts a short note on the system clipboard (`extra.copied_note`, `ctx.copy_text`), so the next Ctrl+V always arrives as a Paste event; a clipboard holding files copied elsewhere after that still sends nothing. Test: `tests_review::issue538_539_clipboard_events_keep_their_keys`
- **Verified:** 2026-12-09: `tests_review::issue538_539_clipboard_events_keep_their_keys` fails with the fix undone in a copy of main at `84fa68f5` (the image paste; the clipboard note is #617)

### 540. The rack slot menu's Copy, Cut and Paste Effects act on the audio or clips (0.29.2) (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the rack slot menu's Copy, Cut and Paste Effects run on the rack (`run_at(.., true)`), not wherever the mouse is. Test: `tests_review::issue540_the_rack_menu_acts_on_the_rack`
- **Verified:** 2026-12-09: `tests_review::issue540_the_rack_menu_acts_on_the_rack` fails with the fix undone in a copy of main at `84fa68f5`

### 541. A floating Effects Rack no longer takes Ctrl+C/X/V or Delete (0.29.2) (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the rack's own layer is recorded with its place (`rack_layer`), so the mouse over a floating rack counts as on the rack. Test: `tests_review::issue541_a_floating_rack_takes_the_edit_keys`
- **Verified:** 2026-12-09: `tests_review::issue541_a_floating_rack_takes_the_edit_keys` fails with the fix undone in a copy of main at `84fa68f5`

### 543. Split Clips at Markers splits each clip at only the first marker in it (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: Split Clips at Markers takes the clips afresh for each marker, so a right part made by one marker is split by the next. Test: `tests_review::issue543_every_marker_splits_its_clip`
- **Verified:** 2026-12-09: `tests_review::issue543_every_marker_splits_its_clip` fails with the fix undone in a copy of main at `84fa68f5`

### 545. Assistant and palette Copy, Cut, Paste and Delete follow the mouse onto the Effects Rack (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: only key presses follow the mouse (`run_key`); actions from menus, the palette and assistants (`run`) act on the editor. Test: `tests_review::issue545_commands_act_on_the_editor_wherever_the_mouse_is`; `tests_app::delete_and_backspace_remove_the_picked_effect_not_a_clip` and `effects_are_copied_and_pasted_between_racks` now press keys
- **Verified:** 2026-12-09: `tests_review::issue545_commands_act_on_the_editor_wherever_the_mouse_is` fails with the fix undone in a copy of main at `84fa68f5`

### 551. Copy To New and Save Selection As from the right-click menu give the new file the old file's view and selection (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: `waveform_view` writes its view, selection and cursor back only to the file it showed: a menu command that made another file current (Copy To New, Save Selection As) leaves the new one as it opens. Test: `tests_review::issue551_copy_to_new_from_the_menu_keeps_its_own_view` (right-click, Copy To New clicked)
- **Verified:** 2026-12-09: `tests_review::issue551_copy_to_new_from_the_menu_keeps_its_own_view` fails with the fix undone in a copy of main at `84fa68f5` (Copy To New; Save Selection As goes through the same write-back)

### 554. The Slip tool gets a stretched clip's source range wrong (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the Slip tool's offset comes from `ui_multi::slip_offset`: the drag moves the source by `delta x speed`, and the clip's `len x speed` source seconds stay inside its file. Test: `tests_review::issue554_slip_keeps_a_stretched_clip_inside_its_file`
- **Verified:** 2026-12-09: `tests_review::issue554_slip_keeps_a_stretched_clip_inside_its_file` fails with the fix undone in a copy of main at `84fa68f5`

### 429. Waveform marker moves, deletes and renames make no undo step (Medium)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-09, commit `44676c6f`: already handled: the per-frame `marker_catch_up` (REVIEW item 138) makes a Waveform marker change its own undo step and marks the file changed, whatever made it (a drag, a right-click, Rename, marker.delete); the test proves it. Test: `tests_review::issue429_waveform_marker_changes_undo`
- **Verified:** 2026-12-09: no code change was needed (Gone, not Fixed): `marker_catch_up` (REVIEW item 138) already makes a Waveform marker change an undo step; `tests_review::issue429_waveform_marker_changes_undo` passes

### 447. Preferences changes you Cancel are already saved and come back at the next start (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-09, commit `44676c6f`: a device or MIDI change while Preferences is open saves only those choices into the preferences as they were when the window opened (`save_device_choices`), never the window's unconfirmed changes. Test: `tests_review::issue447_device_saves_leave_unconfirmed_changes_out`
- **Verified:** 2026-12-09: code review: `save_device_choices` (`src/prefs_ui.rs:1506`) saves the preferences as they were when the window opened (`prefs_before`) with only the device and MIDI choices copied in, so an unconfirmed theme is never written; saving is off under `cfg(test)`, so no test can see the file

### 448. The Match Loudness panel measures every open file on every frame (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-09, commit `44676c6f`: Match Loudness keeps each file's measurement by the address of its audio (`extra.loudness_cache`) and measures again only when the audio changes. Test: `tests_review::issue448_match_loudness_measures_each_version_once`
- **Verified:** 2026-12-09: `tests_verify::v448_match_loudness_uses_its_kept_measurement` (written 2026-12-09: a value planted in the cache stays, so nothing is measured again; the old test could not tell, #622) fails with the fix undone in a copy of main at `70b01131`

### 550. Select Inverse in the Waveform right-click menu does nothing (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the Waveform right-click menu's Select Inverse is queued through `pending_cmd` (`cmd:spectral.invert`), run after the frame's write-back. Test: `tests_review::issue550_select_inverse_from_the_menu_inverts`
- **Verified:** 2026-12-09: `tests_verify::v550_select_inverse_clicked_in_the_menu_inverts` (written 2026-12-09: clicks the item in the right-click menu; the old test queued the command itself, #622) fails with the fix undone in a copy of main at `70b01131`

### 450. With Brightness or Saturation moved, every colour lookup rebuilds the whole palette (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-11, commit `614d5152`: `theme::palette` goes through `palette_for(kind, b, s)`, which keeps the adjusted palette made last on its thread with its key (theme, Brightness bits, Saturation bits) and builds it again only when one changes. Test: `issue450_the_adjusted_palette_is_built_once_per_setting`
- **Verified:** 2026-12-12: mutation: the cached palette never used → `issue450_the_adjusted_palette_is_built_once_per_setting` fails (built twice)

### 611. Undo and Redo can change a file's save format chosen outside Convert Sample Type (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: `AudioFile::choose_format` sets the format for every undo step since the last Convert Sample Type (steps before a conversion keep theirs); the Properties panel's Save Format and the insert-into-Multitrack conversion use it. Test: `issue611_a_chosen_save_format_survives_undo`
- **Verified:** 2026-12-12: mutation: `choose_format` leaves the per-step formats → `issue611_a_chosen_save_format_survives_undo` fails (Undo put back 24-bit)

### 612. Closing the Track EQ can still rename another edit's undo step (#559 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: `close_track_eq` (and switching the window to another track) pushes "Track EQ" only when the session differs from the undo step shown (`session_unrecorded`); the flag is cleared wherever the window is reset (track gone, session closed or put aside). Test: `issue612_closing_the_track_eq_never_renames_another_step`
- **Verified:** 2026-12-12: mutation: `session_unrecorded` always true → `issue612_closing_the_track_eq_never_renames_another_step` fails (the move renamed "Track EQ")

### 613. On Windows, Shift+Delete can still run Cut (#538 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: `clipboard_events_as_keys` follows the modifiers through the frame's events in order (ModifiersChanged, keys, buttons) and decides each Cut by the modifiers held at it. Test: `issue613_shift_delete_sent_as_cut_is_ripple_delete` (`[ModifiersChanged(SHIFT), Cut]`)
- **Verified:** 2026-12-12: mutation: `ModifiersChanged` not followed → `issue613_shift_delete_sent_as_cut_is_ripple_delete` fails (Cut instead of Ripple Delete)

### 614. A zero-length selection now makes Crop empty the file and Cut empty the clipboard (#542 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: `AudioFile::selects_nothing` (a selection with no frame in it); Crop, Copy, Cut, `process` and `transform` do nothing then. Test: `issue614_a_zero_length_selection_changes_nothing`
- **Verified:** 2026-12-12: mutation: `selects_nothing` always false → `issue614_a_zero_length_selection_changes_nothing` fails (the file was cropped empty)

### 615. Relink leaves the old per-step formats, so Undo can set the wrong bit depth (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: Relink resets `fmt_hist` to the relinked file's format together with `history` and `marker_hist`, as opening does. Test: By reading: one reset beside the history reset (`src/relink.rs`)
- **Verified:** 2026-12-12: code review: Relink sets `fmt_hist` to the relinked file's format beside `history` and `marker_hist` (`src/relink.rs:357`)

### 616. Esc in a Preferences text field other than the search still cancels the window (#451 in part) (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-11, commit `614d5152`: Preferences remembers where the window and its search field were drawn; Esc is held when the focused widget is a field inside the window other than the search, and the search is cleared only when no other field has the keys and no list is open. Test: `issue616_esc_in_another_field_keeps_preferences_open`; `issue451_esc_in_the_search_clears_it_first` still passes
- **Verified:** 2026-12-12: mutation: Esc in another field cancels the window again (`other_field` false) → `issue616_esc_in_another_field_keeps_preferences_open` fails

### 625. Dragging a fade handle can drop a later edit and bring back an undone fade (Medium)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-11, commit `614d5152`: `AudioFile::fades` keeps a weak pointer to the step the handles made; `live_fades` holds only while that very step is the current one (no label or position check), so a later "Fade" step is never taken for it and an undo-limit trim cannot shift it. Test: `issue625_a_later_fade_step_is_not_taken_for_the_handle_fades`
- **Verified:** 2026-12-12: mutation: a later step labelled Fade taken for the handles' step → `issue625_a_later_fade_step_is_not_taken_for_the_handle_fades` fails

### 626. Every shortcut can stop working after the Keyboard Shortcuts dialog is closed from outside (Medium)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-11, commit `614d5152`: `cancel_dialog` clears `key_recording` and `key_conflict`. Test: `issue626_a_cancelled_dialog_ends_key_recording`
- **Verified:** 2026-12-12: mutation: `cancel_dialog` leaves `key_recording` and `key_conflict` set → `issue626_a_cancelled_dialog_ends_key_recording` fails

### 628. The Stretch and Pitch preview can play audio from an old selection, edit or file (Medium)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-11, commit `614d5152`: `stretch_schedule` keeps `extra.stretch_source` (file id, audio version, selection); when it changes the rendered pieces are let go and `stretch_gen` is raised, as for new settings. Test: `issue628_the_stretch_preview_follows_a_new_selection_and_an_edit`
- **Verified:** 2026-12-12: mutation: the preview's source never compared → `issue628_the_stretch_preview_follows_a_new_selection_and_an_edit` fails (no new pieces in 60 s)

### 630. A Waveform recording can be inserted into another file (Medium)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-11, commit `614d5152`: Recording keeps `recording_file` (the current file when a Waveform recording begins); `place_take` (split from `finish_recording`) inserts into that file, or makes a new file when it was closed; the live take is drawn only on that file. Test: `issue630_a_take_goes_into_the_file_it_was_recorded_into`
- **Verified:** 2026-12-12: mutation: the take goes into the current file → `issue630_a_take_goes_into_the_file_it_was_recorded_into` fails

### 633. Edits made while a file is still importing are lost (Medium)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-11, commit `614d5152`: `AudioFile::importing` is set on every import placeholder and cleared when its import event arrives; `push`, `set_fades` and `marker_catch_up` refuse edits meanwhile, and `tick_imports` says "<name> is still loading: the edit was not made". Test: `issue633_an_edit_while_a_file_imports_is_refused_and_said`
- **Verified:** 2026-12-12: mutation: `push` allowed during an import → `issue633_an_edit_while_a_file_imports_is_refused_and_said` fails

### 39. The Leveler graph panics for a negative maximum gain (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Leveler graph's curve (`dsp::leveler_curve`) limits by the bound's size with `audio::fit`. Test: `tests_review::item39_leveler_graph_with_a_negative_maximum`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 40. A very low sample rate panics the spectral and pitch displays (Low)

- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the pitch display's range and the frequency zoom use `audio::fit`. Test: `tests_review::item40_a_very_low_rate_frequency_axis_zooms`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 140. Dragging a clip below the last track adds several tracks (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: a Move drag makes at most one track below the last (`multi_drag.new_track`), reuses it while the pointer stays below, and removes it again when the clip leaves it empty. Test: `tests_review::item140_one_new_track_per_drag`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 146. The Properties panel scans the whole file every frame (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the Properties panel's peak is worked out once per audio (`panels::peak_of`). Test: `tests_review::item146_peak_once_per_audio`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 147. `sync_engine` clones and compares the file rack every frame under the engine lock (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `sync_engine` keeps the rack it last handed over with the engine's rack generation (`Shared::rack_gen`); an unchanged rack only updates gains and mix (`set_rack_opts`), and is compared outside the engine's lock. Test: `tests_review::item147_an_unchanged_rack_is_not_copied_each_frame`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 148. Statistics and Frequency Analysis rescan while a selection is dragged (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: Amplitude Statistics and Frequency Analysis keep their numbers while a selection is dragged and work them out when the mouse is let go (`dialogs::recompute_now`). Test: `tests_review::item148_no_rescans_while_dragging`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 149. The Diagnostics click scan can freeze on loud noisy audio (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the click scan's local level is a running sum over its sliding window (O(n) in all), not a sum per loud sample. Test: `tests_review::item149_click_scan_on_noise_is_quick` (1 M samples of noise)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 151. Free disk space is queried on the UI thread every second (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: free disk space is asked on a helper thread and shown when it comes; never asked again while one question is out (`Monitor::tick_with`). Test: `tests_review::item151_free_space_is_asked_on_the_side`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 152. "Add Stereo Track Below" clones the clicked track (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: "Add Stereo Track Below" adds a fresh stereo track (`Session::add_track`) and moves it below. Test: `tests_review::item152_153_track_add_and_delete_are_clean`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 153. The header menu's Delete Track differs from Edit > Delete Track (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the header menu, Edit > Delete Track and the assistant's `remove_track` share `Session::delete_track` (bus outputs and sends back to the Master, picks and clip selections let go, the selection stays near) and `App::forget_track_windows`. Test: `tests_review::item152_153_track_add_and_delete_are_clean`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 154. Middle ellipsis measures one string per character (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `middle_ellipsis_by` finds how much to keep by halving (about log2(n) measures). Test: `tests_review::item154_middle_ellipsis_measures_little`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 155. The Media Browser lists the current drive twice (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the drive list and the current drive are both `C:\` (`panels::drive_values`), and a pick goes to the drive as listed. Test: `tests_review::item155_the_current_drive_is_listed_once`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 156. Session commands create a session when none is open (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: session commands that need a session say "Open a multitrack session first." (`App::need_session`); only the add-track commands make one. Test: `tests_review::item156_session_commands_make_no_session`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 157. Track header and Diagnostics actions are not commands (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `track.add_below`, `track.minimize`, `track.height_small`/`_medium`/`_large`, `diagnostics.scan` and `diagnostics.repair_all` are registered; the track header's menu and the Diagnostics panel's buttons run them (its state moved from egui's memory into the app), and docs/COMMANDS.md is regenerated. Test: `tests_review::item157_header_and_diagnostics_actions_are_commands`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 266. A stepped number field can store a value above its maximum (Low)

- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `number` snaps to its step first and limits after (`fx_ui::snap_number`). Test: `tests_review::item266_a_stepped_number_stays_below_its_maximum`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 318. Coloured fixed colours don't follow the theme's accent (Low)

- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.26.0 (see CHANGELOG): every theme has its own status colours (`Palette::danger`, `success`, `warn`, `info`; the craft themes' value blue comes from their accent, AudioCraft's own two keep theirs): mute and solo light in them (`ui_multi::mute_on`, `solo_on`), the record icon is the theme's red, effect windows' values, curves and knob arcs and the pan lane use its value blue (`fx_ui::value_col` and the like), and craft-ui is given the same status colours; selections already came from the accent. Test: `tests_review::issue318_status_colours_follow_the_theme`
- **Verified:** 2026-12-08: `tests_review::issue318_status_colours_follow_the_theme` fails with the old fixed blue; mute, solo and the value colours read in the drawing code

### 319. Meters stay dark in light themes (Low)

- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.26.0 (see CHANGELOG): the meters' wells and unlit clip lights take the theme's colours (`theme::meter_well`, `clip_off`): a light theme gets a light meter, AudioCraft's own theme keeps its near-black. Test: `tests_review::issue319_meters_are_light_in_light_themes`
- **Verified:** 2026-12-08: `tests_review::issue319_meters_are_light_in_light_themes` fails with the old near-black well; `hmeter` and `vmeter` draw with `meter_well`

### 320. Grouped clips show no group mark, and trimming one doesn't trim the others (Low)

- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.26.0 (see CHANGELOG): a grouped clip shows its group's number (G1, G2...) before its name, and trimming its start or end trims every other clip of its group by the same amount, each within its own audio (`Session::trim_group_start`, `trim_group_end`, `Clip::trim_start_to`, `trim_end_to`); the drag is one undo step. Test: `tests_review::issue320_trimming_a_grouped_clip_trims_its_group`
- **Verified:** 2026-12-08: `tests_review::issue320_trimming_a_grouped_clip_trims_its_group` fails when the group's other clips are not trimmed; the group mark and the trim drags read in `ui_multi.rs`

### 336. Preferences > Video: choosing "Other:" snaps back and does nothing (Low)

- **Found:** 2026-12-07, commit `54a3b8fa` (re-checking the fixes of the 2026-11-22 review)
- **Fixed:** 2026-12-07, in 0.25.10 (see CHANGELOG): Preferences > Video keeps "Other:" chosen (`extra.video_other`, set by the radio, cleared by Automatic, a found decoder or Browse) and puts the cursor in the path box; the choice is worked out by `prefs_ui::decoder_choice` and applied by `decoder_pick`. Test: `tests_review::issue336_choosing_other_decoder_stays_chosen`
- **Verified:** 2026-12-08: `tests_review::issue336_choosing_other_decoder_stays_chosen` fails when "Other" is not kept ("other && focus")

### 337. The Help window's command list stands centred in its column (Low)

- **Found:** 2026-12-07, branch `review/verify-older` (the `--shot-dialog help` screenshot while fixing #326)
- **Fixed:** 2026-12-07, in 0.25.10 (see CHANGELOG): the Help window's commands are full-width rows with the text at the left (`cw::list_row`). Test: screenshot `--shot-dialog help` checked by eye
- **Verified:** 2026-12-08: screenshot `--shot-dialog help`: full-width rows, names at the left

### 552. The time ruler labels some minute marks "0:60" or "2:60" (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: `fmt_ruler` rounds to whole seconds before splitting minutes and seconds, and `draw_ruler` makes each tick from a whole step count (`k * minor`). Test: `issue552_minute_marks_never_read_60_seconds`
- **Verified:** 2026-12-12: mutation: the old split (minutes first, then rounded seconds) → `issue552_minute_marks_never_read_60_seconds` fails ("2:60")

### 563. The spectrogram and pitch jobs crash the app when no thread can be started (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: The spectrogram job starts through `par::spawn`; a refusal leaves no job, so it is tried again at a later frame (the pitch job already used `Builder`). Test: By reading (thread limits)
- **Verified:** 2026-12-12: code review: the spectrogram job starts through `par::spawn` and is kept only when it started (`src/ui_wave.rs:333`-`:342`), so a refusal is tried again on a later frame

### 564. `count_slider` clamps with bounds from its parameters (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: Already so: `count_slider` snaps and limits with `crate::audio::fit` (checked 2026-12-12). Test: By reading: `src/fx_ui.rs` `count_slider`
- **Verified:** 2026-12-12: code review: `count_slider` (`src/fx_ui.rs:340`) snaps and limits with `crate::audio::fit`, never `clamp`

### 627. Essential Sound's Apply hangs on a file with a sample rate of 6 Hz or less (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-12, commit `614d5152`: The quietest-window search steps by `(win / 2).max(1)`; `apply_essential` is `pub(crate)` for the test. Test: `issue627_essential_sound_finishes_on_a_very_low_rate`
- **Verified:** 2026-12-12: mutation: the search steps by `win / 2` again → `issue627_essential_sound_finishes_on_a_very_low_rate` hangs (the reported bug) until the run is stopped

### 634. The Export dialog checks the output path on disk every frame (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-12, commit `7a59a1c6`: The Export dialog asks the disk whether its file exists through `export_path_exists`: once when the path changes, then at most every two seconds, not twice a frame. Test: By reading (a network timeout)
- **Verified:** 2026-12-12: code review: the Export dialog asks the disk through `export_path_exists` (`src/dialogs.rs:590`, used at `:973`): once per path, then at most every 2 s

### 637. Editing a View field in Selection/View moves the playhead to the selection start (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-12, commit `7a59a1c6`: The Selection/View write-back moves the playhead to the selection start only when the selection changed (both editors). Test: `issue637_a_view_change_keeps_the_playhead`
- **Verified:** 2026-12-12: mutation: the playhead moved on any change → `issue637_a_view_change_keeps_the_playhead` fails

### 638. Typing a marker name makes one undo step per character (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-12, commit `614d5152`: While a text field has the keyboard, the per-frame catch-ups (`session_hist_catch_up`, `marker_catch_up`) wait as for a held mouse button, so a name typed in the Markers panel or Properties is one step once the field is left. Test: `issue638_typing_a_marker_name_is_one_undo_step` (fails with the fix undone)
- **Verified:** 2026-12-12: mutation: typing no longer holds the catch-ups → `issue638_typing_a_marker_name_is_one_undo_step` fails (4 steps instead of 1)


### 426. Undo after Convert Sample Type keeps the new bit depth (Medium)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-09, commit `44676c6f`: each history step keeps the file's bit depth and float flag (`AudioFile::fmt_hist`), Convert Sample Type records the earlier steps' format first, and Undo/Redo put it back. Test: `tests_review::issue426_undo_brings_back_the_bit_depth`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue426_undo_brings_back_the_bit_depth` fails with it undone); its rest, #611 and #615, is in FIXED.md

### 449. Dragging a splitter can crash on a damaged workspace weight (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-09, commit `44676c6f`: `resize_pair` leaves a pair alone when a size, a weight or their sum is not finite (no clamp with NaN bounds). Test: `tests_review::issue449_a_damaged_weight_never_panics_a_splitter`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue449_a_damaged_weight_never_panics_a_splitter` fails with it undone); its rest, #619, verified 2026-12-16 and in FIXED.md

### 451. Esc anywhere in Preferences cancels the whole window (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-09, commit `44676c6f`: Esc in Preferences cancels only when no list is open and the search is empty; with text in the search it clears it and keeps the window. Test: `tests_review::issue451_esc_in_the_search_clears_it_first`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue451_esc_in_the_search_clears_it_first` fails with it undone); its rest, #616, is in FIXED.md

### 542. A zero-length Waveform selection counts as the whole file (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: a Shift+click on the cursor selects nothing, `range()` of a zero-length selection is the empty range at its place (never the whole file), and Delete on it deletes nothing. Test: `tests_review::issue542_a_zero_length_selection_is_no_whole_file`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue542_a_zero_length_selection_is_no_whole_file` fails with it undone); its rest, #614, is in FIXED.md

### 556. With the pitch display open, every edit starts another whole-file pitch analysis that is never stopped (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: each pitch analysis stops as soon as its result slot is let go (a newer edit's analysis replaced it): `analyse_pitch_while` checks every 256 frames, and the thread gives up its copy of the audio. Test: `tests_review::issue556_an_unwanted_pitch_analysis_stops`
- **Verified:** 2026-12-16: mutation: `analyse_pitch_while` ignoring `wanted` → `issue556_an_unwanted_pitch_analysis_stops` fails; its rest, #621, verified 2026-12-16 and in FIXED.md

### 559. Closing the Track EQ without a change renames the last undo step, and Undo then undoes it (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-09, commit `44676c6f`: the Track EQ makes an undo step only when something changed in it (`extra.track_eq_changed`, `close_track_eq`), also when another track's EQ takes its place. Test: `tests_review::issue559_closing_an_unchanged_track_eq_makes_no_step`
- **Verified:** 2026-12-16: the fixed part verified 2026-12-09 (`issue559_closing_an_unchanged_track_eq_makes_no_step` fails with it undone); its rest, #612, is in FIXED.md

### 621. A pitch analysis runs on after the pitch display is closed (#556 in part) (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The pitch analysis is let go when the pitch display is not drawn and when the Waveform editor is not shown; its key is the file and its audio version; a refused thread leaves no job, so it is tried again (the spectrogram already starts through `par::spawn`).. Test: `issue621_closing_the_pitch_display_stops_its_analysis`
- **Verified:** 2026-12-16: mutation: neither the closed display nor another editor lets the analysis go → `issue621_closing_the_pitch_display_stops_its_analysis` fails

### 349. Importing a shortcut set can take a command's shortcut away (Low)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `import_set` skips an override whose listed keys could none of them be read (counted as left out); a row the file left empty still means no shortcut.. Test: `issue349_unreadable_imported_keys_leave_the_default`
- **Verified:** 2026-12-16: mutation: `import_set` keeping a row whose keys could not be read → `issue349_unreadable_imported_keys_leave_the_default` fails

### 355. Diagnostics' Mark Audio adds markers Undo can't take away (Low)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Diagnostics' Mark Audio settles earlier marker changes, then records its markers as a "Mark Audio" step (`AudioFile::push_marker_step`), which Undo takes away.. Test: `issue355_mark_audio_can_be_undone`
- **Verified:** 2026-12-16: mutation: Mark Audio without its marker step → `issue355_mark_audio_can_be_undone` fails

### 427. The Media Browser hides most session files (Low)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Media Browser lists every session kind with `library::is_session_file` (any letter case), and opening a session from it no longer switches to the Waveform editor first.. Test: `issue427_the_media_browser_lists_every_session_kind`
- **Verified:** 2026-12-16: mutation: the Media Browser listing only `.acsession` → `issue427_the_media_browser_lists_every_session_kind` fails

### 428. Rename Track and Rename Marker apply to whatever is at the old index (Low)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Rename Track keeps the track's id and Rename Marker its file and time; OK looks them up again and renames nothing (with a note) when they are gone.. Test: `issue428_rename_finds_its_track_and_marker_again`
- **Verified:** 2026-12-16: mutation: Rename Marker by index again → `issue428_rename_finds_its_track_and_marker_again` fails

### 454. Space and Enter releases are dropped even when their press wasn't taken (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `claim_button_keys` remembers the Space and Enter presses it took (`extra.claimed_keys`) and removes only their releases (also in a later frame); a release whose press passed through stays.. Test: `issue454_only_taken_presses_lose_their_release`
- **Verified:** 2026-12-16: mutation: every Space/Enter release dropped again → `issue454_only_taken_presses_lose_their_release` fails

### 455. Save All in the Save Changes question closes nothing outside quitting or Close (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Save All in the Save Changes question closes (`discard_item`) each item it saved when not quitting, as Save and Don't Save do.. Test: By reading (the question's buttons are not reached by a test)
- **Verified:** 2026-12-16: code review: Save All in the Save Changes question closes (`discard_item`) each item it saved when not quitting (`dock.rs`)

### 456. A time display picked from the Selection/View panel menu doesn't stick (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Selection/View panel menu's time displays go through `set_time_format` (saved in the preferences).. Test: `issue456_the_panel_menus_time_display_sticks`
- **Verified:** 2026-12-16: mutation: the panel menu setting the time format without `set_time_format` → `issue456_the_panel_menus_time_display_sticks` fails

### 457. Zoom Out (Amplitude) stops at different limits depending on where it's clicked (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The transport's Zoom Out (Amplitude) floors at 0.25, as the Zoom panel and the command do.. Test: By reading: the three places now share 0.25 and 64
- **Verified:** 2026-12-16: code review: the transport's Zoom Out (Amplitude), the Zoom panel and the command all floor at 0.25 (`layout.rs`, `dock.rs`, `filecmds.rs`)

### 459. Audio Hardware's "Auto-scroll during playback" ignores Cancel and is never saved (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Audio Hardware page no longer has its own auto-scroll box (bound to the live toggle, ignoring Cancel, never saved): auto-scroll is View > Auto-scroll During Playback, and how it scrolls is on the General page.. Test: By reading: `prefs_audio_hardware`
- **Verified:** 2026-12-16: code review: the Audio Hardware page has no auto-scroll box of its own; the General page's auto-scroll mode is a preference edited through Preferences' OK and Cancel (`prefs_ui.rs`)

### 460. Some panel layout changes aren't kept across a restart (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The panel menu's close, undock, undock group and close others, and a panel window docked back (Dock Back or its close box), save the workspaces (`ws.persist`); Maximize stays unsaved on purpose (its layout is the temporary one).. Test: By reading (saving is off in tests)
- **Verified:** 2026-12-16: code review: closing, undocking and docking back a panel call `ws.persist()` (`dock.rs`); Maximize stays unsaved on purpose

### 475. A Rack Effect window taller than the screen can no longer be shrunk (Low)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-13, 0.34.0 (CraftLibs task 2): Rack effect windows are craft-ui's `Dialog` through `cw::tool_window`, resizable by their edges down to 280 x 160 pt (`.resizable(true)`), so a window taller than the screen can be made smaller. Test: none (a read of `cw::tool_window_with`; resizing is craft-ui's)
- **Verified:** 2026-12-16: code review: Rack effect windows go through `cw::tool_window`, a craft `Dialog` with `.resizable(true)` and a 280 x 160 pt minimum (checked again by screenshot in 0.34.0)

### 478. A clip name with leading spaces can be shortened to a bare "…" (Low)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-13, 0.32.12: `fit_end` returns None when the start that fits is only spaces. Test: `issue478_fit_end_never_shows_a_bare_ellipsis`
- **Verified:** 2026-12-16: mutation: `fit_end` showing a start of only spaces → `issue478_fit_end_never_shows_a_bare_ellipsis` fails (the test's weak spot is #723)

### 546. Import Markers in the Waveform editor makes no undo step (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `App::add_imported_markers` makes an "Import Markers" marker step in the Waveform editor too (the file counts as changed). Test: `issue546_imported_markers_are_one_undo_step`
- **Verified:** 2026-12-16: mutation: Import Markers in the Waveform editor without its marker step → `issue546_imported_markers_are_one_undo_step` fails (its "changed" assert is #722)

### 547. Moving, duplicating or adding tracks leaves the rack's multi-pick on the old track index (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Move Track Up/Down, Duplicate Track and Add Track Below let a track rack's multi-pick and selected slot go (`forget_track_picks`).. Test: `issue547_track_moves_let_the_rack_pick_go`
- **Verified:** 2026-12-16: mutation: `forget_track_picks` doing nothing → `issue547_track_moves_let_the_rack_pick_go` fails

### 548. Keys test the Effects Rack's place from two frames back (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The rack's last-drawn place (`rack_rect_shown`, and its layer) is taken before `handle_keys` runs, so the keys read last frame's place, not the one from two frames back; the click check reads the same.. Test: By reading (one frame)
- **Verified:** 2026-12-16: code review: `App::ui` takes the rack's last-drawn place and layer (`rack_rect_shown`, `rack_layer_shown`) before `handle_keys` runs (`layout.rs`)

### 549. Ctrl+V over the rack with no rack shown does nothing and says nothing (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `paste_effects` says "Show a rack to paste the effects into..." when no rack is shown.. Test: `issue549_a_paste_with_no_rack_says_so`
- **Verified:** 2026-12-16: mutation: `paste_effects` silent with no rack → `issue549_a_paste_with_no_rack_says_so` fails

### 553. Edit Original in the clip's right-click menu does nothing (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The clip menu sends `cmd:clip.edit_original`, and `run_at` runs any registered command id it has no arm for instead of dropping it. Test: `issue553_a_bare_command_id_still_runs`
- **Verified:** 2026-12-16: mutation: `run_at` dropping a bare command id → `issue553_a_bare_command_id_still_runs` fails

### 555. Snapping choices in the Multitrack Tools dropdown are lost at the next start (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The Multitrack snapping dropdown saves the preferences when a box changes. Test: by reading (popup)
- **Verified:** 2026-12-16: code review: the snapping dropdown saves the preferences when a box changed (`ui_multi.rs`)

### 558. Each visible grouped clip rebuilds the group numbers every frame (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `group_numbers()` is built once per frame before the clip loop. Test: by reading (performance)
- **Verified:** 2026-12-16: code review: `group_numbers()` is built once before the clip loop (`ui_multi.rs`)

### 560. The Mixer's R button arms a track with no input (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The Mixer's R is greyed out and the arm cleared for a track that can't record, as in the track header. Test: by reading (drawing code)
- **Verified:** 2026-12-16: code review: the Mixer's R is greyed out and the arm cleared for a track that can't record (`ui_multi.rs`, two places)

### 620. Match Loudness can show a stale measurement (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Match Loudness keys its cache by the file's audio version (`f.version`), which every edit raises.. Test: `issue620_match_loudness_follows_the_version`
- **Verified:** 2026-12-16: mutation: Match Loudness's cache key not following the version → `issue620_match_loudness_follows_the_version` fails

### 636. Export Video with Mix can replace an existing video without asking (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-16, 0.36.7: when the extension added after the save dialog makes the name of a file that exists, Export Video with Mix refuses with a message (the dialog asked about the typed name only). Test: `tests_app::a_video_export_never_replaces_a_file_the_dialog_did_not_ask_about`
- **Verified:** 2026-12-16: mutation: the check removed → the test fails (the video there was replaced)

### 639. The Effects menu shows fixed shortcut text (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-17, 0.36.8: the Effects menu's Show Effects Rack and Auto Heal Selection show `shortcuts::for_command` of their commands. Test: by reading (menu drawing)
- **Verified:** 2026-12-17: code review: `menus.rs`, no fixed shortcut text left there

### 453. A docked Mixer panel's menu can't close, undock or move it (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-17, 0.36.9: `panel_menu` knows whether it is the centre's tab row (one with the editor), so a docked Mixer's menu has its own Close, Undock and Move and no editor items. Test: `issue453_a_docked_mixer_menu_can_close_it`
- **Verified:** 2026-12-17: mutation: the centre check removed → the test fails

### 565. A lasso drawn along 0 Hz on the linear scale adds no points (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-17, 0.36.9: the lasso measures how far a new point is on screen (`axis.frac`), which 0 Hz on the linear scale has. Test: by reading (pointer drag on the spectral display)
- **Verified:** 2026-12-17: code review: `ui_wave.rs`, the lasso's distance no longer takes `log2` of a frequency

### 632. With Spline Curves on, a long envelope slows every frame quadratically (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-17, 0.36.10: whether every keyframe has handles is worked out once per envelope, before the keyframe loop. Test: none (performance)
- **Verified:** 2026-12-17: code review: `keys.rs`, `spline` computed before the loop

### 344. A grouped clip's trim drag that goes out and back leaves the group out of step (Low)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 2026-12-20, 0.36.13: the drag itself is now tested (#737's point): a grouped clip's left trim out and back through the Multitrack view. Test: `issue738_trim_drags_keep_edits_made_during_them`
- **Fixed:** 2026-12-17, 0.36.10: a trim drag keeps its group as it was when it began (`MultiDrag::trim_origin`, `Session::group_snapshot`) and each frame works from there (`restore_clips`, then the group trim). Test: `issue344_a_trim_out_and_back_keeps_the_group`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `restore_clips` not called in the drag (`issue738_trim_drags_keep_edits_made_during_them` fails) → the test fails

### 356. Six new commands are on no menu and have no shortcut (Low)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): the test also opens the Diagnostics panel's menu from its tab and counts Scan and Repair All there (the panel has buttons of the same names). Test: `issue356_rack_and_diagnostics_commands_are_on_a_menu`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Effects Rack panel menu has Copy, Cut, Paste and Remove Effects, and the Diagnostics panel menu Scan and Repair All, run as commands.. Test: `issue356_rack_and_diagnostics_commands_are_on_a_menu`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the Diagnostics menu's Repair All entry removed → the test fails

### 430. Deleting a track from its header menu draws and hit-tests the rest of that frame against the wrong rows (Low)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-20, 0.36.25: when a track header's Delete Track removes the track halfway through drawing the rows, the deleted row's lane, clip and lane rectangles are taken out of that frame's lists (so no click or drop maps to the track that took its index) and the next frame is asked for at once. Test: `issue430_a_deleted_row_leaves_the_frames_layout` (right-click a header, Delete Track, the layout of that same frame)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the deleted row's rectangles kept → the test fails

### 432. Dragging keyframes past one another scrambles their curve handles (Low)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): a real keyframe drag in the Multitrack view on an envelope that came in out of order; each keyframe keeps its handles. (In a drag of a sorted envelope the clamps already keep the order, so only out-of-order input reaches the sort.) Test: `issue432_544_a_keyframe_drag_sorts_with_handles_and_fits_the_value`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): After a keyframe drag the keyframes are sorted with their handles (`keys::sort_keys_with_handles`).. Test: `issue432_reordered_keyframes_keep_their_handles`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the keyframe drag sorting without the handles (`issue432_544_…` fails) → the test fails

### 458. The Windows title bar keeps its old colours after a Brightness or Saturation change (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): `theme::sync_title_bar` (called every frame) returns whether it re-coloured; the test changes Brightness and Saturation (a thread-local test override inside `adjust_now`) and checks each re-colours. Test: `issue458_the_title_bar_follows_brightness_and_saturation`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The title bar's stored key is `theme::title_key` (theme, Brightness and Saturation bits), so a Brightness or Saturation change repaints it.. Test: `issue458_the_title_bar_follows_brightness_and_saturation`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the title-bar key built without Brightness and Saturation → the test fails

### 538. On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) (Medium)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-20, 0.36.26: its rest is done: #613 (in FIXED.md) and #618 (above). Tests: `issue538_539_clipboard_events_keep_their_keys`, `issue618_clipboard_chords_keep_all_their_keys`
- **Fixed:** 2026-12-09, commit `44676c6f`: `clipboard_events_as_keys` rebuilds the key from the modifiers held: a Cut with only Shift is Shift+Delete (Ripple Delete), Shift+Insert and Ctrl+Insert stay paste and copy. Test: `tests_review::issue538_539_clipboard_events_keep_their_keys`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #613 (FIXED.md) and #618 (proven today)

### 544. Dragging a keyframe on a plug-in setting's lane can crash on a NaN range (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-20, 0.36.14: the rest (#737): a real drag of two picked keyframes up past the top (each moves by the change, so only `fit_key_value` limits the higher one). Test: `issue432_544_a_keyframe_drag_sorts_with_handles_and_fits_the_value`
- **Fixed:** 2026-12-13, 0.32.12: A dragged keyframe's value is limited by `keys::fit_key_value` through `audio::fit`; `theme::knob_angle` refuses a NaN range too. Test: `issue544_a_nan_lane_range_never_panics`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the drag writing the keyframe value unfitted (`issue432_544_…` fails) → the test fails

### 561. A free-space query that hangs stops the disk readout for the rest of the session (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-20, 0.36.23: the status bar's free-space question remembers when and for which folder it went out: one older than 10 s, or for another folder, is given up and asked again (at most 4 given-up questions may still be running, so a hung share can't pile up threads), and the free space shown is blanked when the folder changes until the new answer comes. Test: `sysinfo::tests::issue561_a_hung_free_space_question_is_asked_again` (through `Monitor::tick_with`, which `tick` runs with the real question)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the other-folder drop removed → the test fails

### 618. On Windows, rebuilt clipboard chords drop or replace modifiers (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-20, 0.36.26: the window's clipboard events are turned back into the keys that made them with every modifier held: a Cut with Shift held is Delete with all held keys (Shift alone stays Ripple Delete), a Copy with Shift or Alt held and a Paste with Shift and another key held are Insert with all held keys. Test: `issue618_clipboard_chords_keep_all_their_keys` (through the input hook: Alt+Shift+Delete and Ctrl+Shift+Delete leave the selected clip, a shortcut on Ctrl+Shift+Delete runs, Shift+Delete still deletes)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: a shifted Cut rebuilt as Shift+Delete only → the test fails

### 629. Generate Speech can add the wrong text as a file, or drop an Add (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-20, 0.36.24: a Generate Speech request made while one is spoken waits in a queue (at most 8) with its own action instead of replacing the running job's; when the job ends the waiting ones start in turn (the same text with another action comes from the finished result at once). Test: `issue629_speech_requests_keep_their_own_action` (through `speech_start` and `speech_poll`, which the dialog's buttons and the frame loop call)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: a request made while one is spoken overwriting the running job's action → the test fails

### 635. Properties' clip Start, Offset and Duration ignore groups and the source length (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-20, 0.36.20: in Properties, a typed Start moves the clip's whole group by the same amount (never past 0 s), and Source Offset and Duration are limited to what the clip's file holds at its speed. Test: `issue635_properties_clip_fields_keep_the_group_and_the_source` (typed into the Properties panel's fields)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: Properties' Start moving only the clip, not its group → the test fails

### 731. An Escape pressed in another window while Preferences is open cancels Preferences and reverts its changes (Medium)

- **Found:** 2026-12-17, commit `01e44090` (high `/code-review` of 78cddadd..01e44090, part 6, interface)
- **Fixed:** 2026-12-20, 0.36.13: the rest (#742) is fixed. Tests: `issue731_an_escape_for_another_window_keeps_preferences`, `issue742_an_escape_with_focus_left_in_preferences_keeps_it`
- **Fixed:** 2026-12-18, 0.36.12: Preferences counts a raw Escape only when a field of it has the focus, craft closed it, or it is craft's top layer (`cw::tool_window_on_top`, from the id each tool window records). Test: `issue731_an_escape_for_another_window_keeps_preferences`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #742 (proven today)

### 732. While Preferences is open, settings other windows change are undone next frame, and their saves write Preferences' unconfirmed edits to disk (Medium)

- **Found:** 2026-12-17, commit `01e44090` (high `/code-review` of 78cddadd..01e44090, part 6, interface)
- **Fixed:** 2026-12-20, 0.36.13: the rest (#744, and #743) is fixed; the test now goes through a real track-header drag instead of a hand-made save. Test: `issue744_a_header_drag_with_preferences_open_saves_the_confirmed_settings`
- **Fixed:** 2026-12-18, 0.36.12: each frame Preferences compares the live settings with what it left last frame (`extra.prefs_shown`); fields changed elsewhere (`prefs::changed_fields`) go into its copy and into `prefs_before` (`prefs::take_fields`), and the confirmed settings with them are saved. Test: `issue732_changes_made_elsewhere_survive_preferences` (also: idle frames save nothing)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #743 and #744 (proven today)

### 733. A trim drag puts back its mouse-down copy of the clip and its group every frame, undoing other changes made during the drag (Medium)

- **Found:** 2026-12-17, commit `01e44090` (high `/code-review` of 78cddadd..01e44090, part 6, interface)
- **Fixed:** 2026-12-20, 0.36.13: the rest (#738) is fixed; the drag is now tested through the Multitrack view. Test: `issue738_trim_drags_keep_edits_made_during_them`
- **Fixed:** 2026-12-18, 0.36.12: `Session::restore_clips` puts back only what a trim changes (start, offset, length, fades and the shifted envelopes); `MultiDrag::trim_from` takes the snapshot again when the history moves or the group changes, and the snapshot is cleared when the drag ends. Test: `issue733_a_trim_drag_keeps_other_changes`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #738 (proven today) and #739

### 738. A trim drag still restores its old snapshot over other edits once the history is full (the rest of #733) (Medium)

- **Found:** 2026-12-20, commit `d139ad76` (medium `/code-review` of 01e44090..d139ad76, part 1)
- **Fixed:** 2026-12-20, 0.36.13: a trim drag no longer compares history positions: it remembers what it left after its own last frame (`MultiDrag::trim_left`) and takes its snapshot again when the clips' trim fields differ from that (`Session::trim_fields_match`), whatever the history did. Test: `issue738_trim_drags_keep_edits_made_during_them` (left and right trim drags through the Multitrack view, history full, an assistant move and gain mid-drag, an Undo mid-drag)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the trim-fields check removed → the test fails

### 739. A right-edge trim drag puts back the whole volume and pan envelopes every frame (unconfirmed) (Low)

- **Found:** 2026-12-20, commit `d139ad76` (medium `/code-review` of 01e44090..d139ad76, part 1)
- **Fixed:** 2026-12-20, 0.36.13: `restore_clips` puts the envelopes back only for a left trim (`trim_from(.., left)`), and an envelope changed by anyone else is seen by #738's check, so the snapshot is taken again. Test: `issue738_trim_drags_keep_edits_made_during_them` (a keyframe added during a right-edge trim)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: code review: the envelopes are put back only for a left trim; with #738's check a changed envelope makes a fresh snapshot, so always restoring would be harmless and no test can separate it (proven through #738)

### 742. An Escape in a window over Preferences still cancels Preferences when the focus lies inside Preferences' rectangle (the rest of #731) (Medium)

- **Found:** 2026-12-20, commit `68e1cd5d` (medium `/code-review` of 01e44090..d139ad76, part 6)
- **Fixed:** 2026-12-20, 0.36.13: Preferences counts a raw Escape only when craft closed it or it is the layer on top (`cw::tool_window_on_top`); the focused widget's rectangle no longer counts. Test: `issue742_an_escape_with_focus_left_in_preferences_keeps_it` (the search field keeps the focus while the converter is on top)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: any raw Escape counted again → the test fails

### 743. With Preferences open, a track-header drag writes the settings file on every frame (Low)

- **Found:** 2026-12-20, commit `68e1cd5d` (medium `/code-review` of 01e44090..d139ad76, part 6)
- **Fixed:** 2026-12-20, 0.36.13: Preferences' per-frame merge only folds outside changes into its copy and `prefs_before`; the file is written by the window that made the change. Test: `issue744_a_header_drag_with_preferences_open_saves_the_confirmed_settings` (a real track-header drag: nothing written while it runs)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the save put back into Preferences' per-frame merge (`issue744_…` fails) → the test fails

### 744. Other windows still save Preferences' unconfirmed edits; the file is corrected only on the next frame (the rest of #732) (Low)

- **Found:** 2026-12-20, commit `68e1cd5d` (medium `/code-review` of 01e44090..d139ad76, part 6)
- **Fixed:** 2026-12-20, 0.36.13: every save of the settings outside Preferences (23 call sites: converter, snap popover, header drag, time format, console, export, MCP...) goes through `App::save_prefs`, which while Preferences is open writes the confirmed settings with that change (and puts the change into Preferences' copy). Test: `issue744_a_header_drag_with_preferences_open_saves_the_confirmed_settings` (the file is right in the release frame itself)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `save_prefs` writing the live settings → the test fails

### 431. The Media Browser reads folders on the interface thread and never retries a failed one (Low)

- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)
- **Fixed:** 2026-12-21, 0.36.39: the Media Browser lists its folder on a worker ("Loading..." meanwhile), and a folder that can't be read shows the error with a Retry button instead of being kept as an empty folder; Retry reads it again. Test: `issue431_a_folder_that_failed_is_read_again` (also `issue427_the_media_browser_lists_every_session_kind` now waits for the listing)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: a failed folder read kept as an empty folder again → the test fails

### 446. A panel dragged from a one-panel float onto a later float lands in its default spot (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 2026-12-21, 0.36.43: `place_tab_drop` looks the target group's region up again by its anchor panel after removing the dragged panel (dropping a float's last panel drops that float and renumbers the later ones). Test: `issue446_a_panel_dropped_into_a_later_float_joins_it` (through `place_tab_drop`, which the tab drag and Move Panel To run)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the dragged panel's old region used → the test fails

### 557. The pitch display and spectrogram can show another file's result (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-21, 0.36.42: the rest: a test. Two files sharing one audio buffer (one address) but different ids each get their own spectrogram job (`SpecCache::wanted_key`, test-only) and pitch analysis. Test: `issue557_a_file_at_a_reused_address_gets_its_own_analysis`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The spectrogram's key holds the file id and audio version beside the data address (the pitch display's key was made the file and version with #621); the --screenshot check is not written.. Test: By reading
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the spectrogram key without the file id and version → the test fails

### 617. Internal and assistant copies overwrite the system clipboard with a note (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-21, 0.36.39: `copy()` (the person's Copy and Cut) leaves the system-clipboard note; `copy_quietly()` (Copy to New, Save Selection As) doesn't, and an assistant's run_command drops a note its command left. Test: `issue617_only_the_persons_copy_replaces_the_system_clipboard` (through `exec("edit.copy_to_new")`, `mcp_call("run_command", edit.copy)` and `exec("edit.copy")`)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: Copy to New calling `copy()` again → the test fails

### 631. Export Video with Mix freezes the window while it mixes the session (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Fixed:** 2026-12-21, 0.36.45: Export Video with Mix takes only a snapshot of the session on the window's thread (`export_sound`: the clips' audio shared, not copied; the range and loading media checked) and its worker mixes it (`ExportSound::render`) before writing the video (a Cancel during the mix stops it). Test: `a_video_export_from_its_window_writes_the_file_and_says_where` (its checks kept; also: a test-only count of mixdowns on the window's thread doesn't move while Export is clicked)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: the export mixes on its `video-export` thread under the progress window (timing or test-upkeep change, no mutation can isolate it)

### 755. Stop or closing Generate Speech doesn't stop the waiting requests: queued previews still play and queued Adds still insert (Medium)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); brought in by #629's fix (0.36.24)
- **Fixed:** 2026-12-20, 0.36.30: `speech_preview_stop` (the dialog's Stop Preview, and closing it) drops the previews still waiting; waiting Adds still add. Test: `issue755_stop_drops_the_waiting_previews`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the waiting previews not dropped on Stop → the test fails

### 756. Pressing Add twice on the same text while another speech job runs inserts it twice (Medium)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); brought in by #629's fix (0.36.24)
- **Fixed:** 2026-12-20, 0.36.30: a speech request identical to one already waiting (text, voice, rate, pitch, action) is not queued again. Test: `issue756_a_repeated_add_inserts_once`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the duplicate check skipped → the test fails

### 757. After four hung free-space questions the readout stays blank for every folder (#561 in part) (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); the rest of #561 (0.36.23)
- **Fixed:** 2026-12-21, 0.36.33: the free-space questions still running are counted per folder (at most 4 for one folder, 16 in all), so after a dead share's questions hang another folder is still asked and shown. (While a folder's own question is out the readout is blank, as before; it shows no "unknown".) Test: `sysinfo::tests::issue757_another_folder_is_asked_after_hung_questions`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: one shared count of hung questions again → the test fails

### 758. Typing Source Offset or Duration in Properties cuts a clip to 10 ms while its media is importing or offline (Medium)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 6); brought in by #635's fix (0.36.20)
- **Fixed:** 2026-12-20, 0.36.30: Properties' Offset and Duration limits use only files whose audio is there (frames, not offline): a placeholder still importing or offline gives no limit. Test: `issue635_properties_clip_fields_keep_the_group_and_the_source` (extended, its checks kept: a placeholder clip's typed Duration of 30 s stays)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the limit taken from placeholder files again → the test fails

### 562. preferences.json.bad is overwritten with the lossy text (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 test part was never committed (only `load_from` was), so it is written again: the test loads a preferences file that is no UTF-8 and has a field this build can't read through `prefs::load_from` (what `prefs::load` runs on the real file): the `.json.bad` copy holds the file's exact bytes. Test: `issue562_the_bad_copy_keeps_the_original_bytes`, its earlier checks kept.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `prefs::load`'s body is `load_from(path)` (load returns defaults in tests); the test loads a non-UTF-8 file with a field this build can't read. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The preferences load keeps the file's own bytes in `.json.bad` (`prefs::keep_original`), not the text read from them.. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation in `prefs::load_from`: the bad copy written from the lossy text again → the test fails (EF BF BD written)

### 619. A damaged workspace weight no longer crashes but is never repaired (#449 in part) (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** the rest (#737), 0.36.56: the 0.36.15 test part was never committed (only `load_from` was), so it is written again: the test writes a workspaces file with a weight of 1e30 and loads it through `Workspaces::load_from` (what `Workspaces::load` runs on the real file): the weight is repaired to 1 and a fixed-size weight kept. Test: `issue619_damaged_workspace_weights_are_repaired`, its earlier checks kept.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `Workspaces::load`'s body is `load_from(path)`; the test loads a file with huge weights. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): When workspaces load, every kept layout's group weights that are not finite or past 100,000 become 1, and such column sizes 260 (`Workspaces::repair_weights`); fixed-size (negative) weights stay.. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: `repair_weights` removed from `Workspaces::load_from` → the test fails

### 772. Stop or closing Generate Speech still lets the preview being made play (the rest of #755) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 4); the rest of #755
- **Fixed:** 0.36.60: `speech_preview_stop` (src/extras.rs) also turns the preview being spoken now (`speech_then == 1` with a job running) into keep-only (0): when it is ready its speech is kept as the result but not played; a running Add still adds. Test: `issue755_stop_drops_the_waiting_previews` gained two cases: a Preview being spoken, Stop, the job finishes: nothing plays and the speech is kept; an Add being spoken, Stop: it still adds. Its earlier checks kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: `speech_then = 0` removed from `speech_preview_stop` (what Stop and closing run) → the test fails

### 775. #479's name cache clones the whole map on every lookup, costing more than the layouts it saves (the rest of #479) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 6); the rest of #479
- **Fixed:** 0.36.60: `fit_end` (src/ui_multi.rs) looks its answer up in place (`data_mut` + `get_temp_mut_or_default`), never through `get_temp`, which copied the whole map on every call. `FitCache`'s Clone (egui's store needs one) counts copies in tests (`FIT_CACHE_COPIES`). Test: `issue479_a_shortened_name_is_remembered` gained a case: the cache filled with 500 widths, 50 lookups make no copy. Its earlier checks kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: `fit_end`'s lookup through a cloned map again → the test fails (50 copies)

### 774. Going back to a folder before its new listing arrives (or after one failed) shows it as empty in the Media Browser (the rest of #431) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 6); the rest of #431
- **Fixed:** the rest, 0.36.68: the case of going back before the new listing arrives has its test, and the `media_loaded = None` in the failed-listing branch is gone: the one where a listing starts (src/panels.rs) already forgets the folder for every listing, failed ones included. Test: `issue431_a_folder_that_failed_is_read_again` gained a case: a readable subfolder opened for one frame, then back up before its listing could be taken: the folder is listed again; its earlier checks kept.
- **Fixed:** 0.36.60: the Media Browser (src/panels.rs) forgets which folder its list holds (`media_loaded = None`) whenever it empties the list for a new listing and when a listing fails, so a folder opened again is listed again instead of showing "No folders or audio files here.". Test: `issue431_a_folder_that_failed_is_read_again` gained a case: the folder listed, a subfolder that can't be read opened, back up: the folder's file is listed again. Its earlier checks kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `31b5363a`: mutation: the remaining `media_loaded = None` (where a listing starts, `panels.rs:709`) removed → `issue431_a_folder_that_failed_is_read_again` fails, including the new back-before-the-listing case

### 791. Clicking tab B in a group A\|B makes A the current panel, so Close and Float Panel act on A (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Fixed:** 0.38.1: the current panel is set after the tab row has handled the click, to the tab then active (`dock_group`, src/dock.rs), and also when the row switched tabs (a tab switches when the click ends, a frame after the press). Test: `issue791_clicking_a_tab_makes_that_panel_current` (src/tests_review.rs): a click on the inactive tab of a two-tab group makes it current, and Close Panel closes it and not the other.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: `Some(active)` put back (dock.rs:1031) and `|| a != active` dropped (:1030) each fail `issue791_clicking_a_tab…` (Some(Files))

### 792. After Close Panel (or a workspace switch or Reset) the panel commands bring the closed panel back (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Fixed:** 0.38.1: `panel_command_request` (src/layout.rs) takes a current panel the layout no longer holds (closed, or gone with a workspace switch or Reset) as none, so the panel commands act on the editor and bring nothing back. Test: `issue792_a_closed_panel_is_not_brought_back`: a panel clicked and closed, then Float, Undock, Dock and Undock Group: it stays closed.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: the `.filter(contains)` removed (layout.rs:919) fails "panel.float does not bring Favorites back"

### 793. Maximize (`) can never reach the editor again once a panel was clicked (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Fixed:** 0.38.1: a press in the editor makes the editor the current "panel" again (src/layout.rs, beside `editor_rect`; a floating panel over the editor does not count), so Maximize (`) reaches the editor. Test: `issue793_a_click_in_the_editor_makes_it_current_again`: a panel clicked, then the editor: none current, and ` maximizes the editor (no panel left in the live layout).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: `current_panel = None` removed (layout.rs:2689) fails "the editor is current again"; a floating panel over the editor by a read

### 794. panel.move_next with no current panel or no other group says "Unknown command" (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #461
- **Fixed:** 0.38.1: `panel_command_request` returns a message when it can't act: Move Panel to the Next Group with no current panel says there is no panel to move, and with no other group that there is none to move it into; `App::exec` passes the message on (it said "Unknown command 'panel.move_next'"), and routes only the eight panel commands (src/layout.rs, src/commands.rs). Test: `issue794_move_next_says_why_it_cannot` (both cases).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: `exec` back to "Unknown command" (commands.rs:1323) fails `issue794_move_next_says_why_it_cannot`

### 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Fixed:** 0.38.1: the rests are #791-#794 (fixed in the same version).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: its rests, #791-#794, proven (see each)

### 813. The lane picker walks the effect's parameter list as JSON every frame for each shown lane (Low)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #802
- **Fixed:** 0.38.2: the lane picker keeps what it worked out about each lane (`lanes::lane_problem_kept`, keyed by the session's revision and a hash of the lane, its effect's name and the rack's instances; `select_combo` takes the revision): a frame with nothing changed walks no effect's settings (src/lanes.rs, src/ui_multi.rs). Test: `issue813_the_lane_picker_keeps_its_lane_checks` (a count of `auto_params` calls, tests only: the picker drawn again walks none; after a change it looks again).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: `select_combo` calling `lane_problem` directly (lanes.rs:364, :386) fails "a frame with nothing changed walks no effect's settings"; the revision out of the cache key (:103) fails "after a change it looks again"

### 828. Since #811 every key typed into a Rack Effect window's number field is its own Undo step (Medium)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #811
- **Fixed:** 0.38.3: while a text field has the focus a rack change waits for the field to be left: the first frame a key changes it notes the field (`extra.rack_typed`), and the step is made when the focus moves or ends (Enter, Tab, a click); pointer edits keep the release rule, and `push`'s and Undo's catch-ups still cover an edit made in between (src/layout.rs, src/extras.rs). Test: `issue828_a_number_typed_into_a_rack_window_is_one_step` (src/tests_review.rs): "1", "2" and Enter typed into Amplify's gain field in a real Rack Effect window make one step, and one Undo gives 0 dB.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: three parts each fail `issue828_…` alone: `rack_catch_up` without `by_keys` (layout.rs:491), `left_field` forced false (:481), `rack_typed` not kept between frames (:496); the test types 1, 2, Enter into a real Rack Effect window: one step. Edge cases left: #836

### 829. Apply Effects Rack makes two Undo steps: one Undo brings the rack back on processed audio, so the effect plays twice (Medium)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #803
- **Fixed:** 0.38.3: after Apply Effects Rack empties the rack's enabled effects, the step it pushed records the rack as it is left (`apply_rack`, src/rack.rs), so the next frame makes no second step. Test: `issue829_apply_effects_rack_is_one_undo_step` (src/tests_review.rs): Apply and three frames make one step; one Undo gives the original audio with the effect back in the rack.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: `*r = f.rack.clone()` (rack.rs:906) taken out fails `issue829_…` (4 vs 3 steps); one Undo after Apply gives the original audio bit for bit with the effect back in the rack. A refused Apply: #835

### 803. Undo doesn't restore an effect setting changed in a file's Rack Effect window (Medium)

- **Found:** 2026-12-21, `audiocraft --stress` (the stress mode, 0.37.0), on this computer (Windows, 32 logical processors, 62 GB)
- **Fixed:** 0.38.3: the rest is #828 (with #811) (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: proven through #811, #828 and #829

### 811. While the Rack Effect window has keyboard focus, its edits make no Undo step until Undo is pressed: an audio edit in between takes the rack change into its own step (Medium)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #803
- **Fixed:** 0.38.3: the rest is #828 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: proven through #828 and #829

### 835. #829: Apply Effects Rack while a file is still importing deletes the rack's effects, with no Undo (Medium)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.4: Apply Effects Rack refuses while the file is loading ("Wait until the file has loaded") before changing anything, and changes the rack and its history only when the step was made (`AudioFile::push` now says whether it made one; src/rack.rs, src/app.rs); the Apply button is greyed out while the file loads, with a tooltip saying why. Test: `issue835_apply_effects_rack_waits_for_the_file_to_load` (src/tests_review.rs): Apply on a loading file leaves the audio, the rack and the rack's history and says why; once loaded it is one step.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `d0637bef`: the `importing` early return removed (rack.rs:869-872) fails at the status ("Ready"); with the `push` check (rack.rs:907-909) removed too it fails at "the rack keeps its effect"; the greyed Apply button by read

### 842. #836: after a key goes into a Rack Effect field, graph drags make no Undo step until the field loses focus (Medium)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: the plan's rule: a press outside the waiting field (`press_origin` outside its rect, or the field gone) ends the wait, so the typed number is its step and a graph drag (which takes no focus) its own (src/layout.rs). Tests: `issue842_graph_drags_after_typing_are_steps_of_their_own` (Parametric Equalizer: Mix "0", two drags of band 4's handle: three steps, Undo takes the drags back one at a time) and `issue842_tab_with_a_key_in_the_band_table_makes_a_step_a_field` (#836's case 2: "100" in band 1's frequency, Tab and "2" in one frame, "00", Enter: two steps, Undo brings band 2 back, then band 1) (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `f8b3142e`: the press-outside rule removed (layout.rs:485) fails the graph-drags test (2 steps instead of 5); `|| typed` removed (layout.rs:503) fails the Tab test (5 instead of 4); every press ending the wait fails #836's click test

### 836. #828's edge cases: a click in the field, a Tab with a key in the same frame, or a drag right after typing split or merge Undo steps (Low)

- **Found:** 2026-12-23, validation and review of cycle 3 (fix run 0.38.3) (the review session) at `37b959c8`
- **Fixed:** 0.38.5: the rest is #842 (fixed in the same version).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `f8b3142e`: its rest, #842, proven (all three cases and the Tab case now have failing mutations)

### 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Fixed:** 1.0.2: a dropped `MidiOut` closes its port before it returns: its thread sees a closing flag (also while a note's end holds a sender), sends the closing All Notes Off and lets go of the port, and the drop joins it; `open_midi` opens the output again only when its choice changed (a new MIDI In choice or a rescan keeps it) (src/midi.rs, src/extras.rs). The port's connection is now a sink handed to the thread (`MidiOut::with_sink`), which the tests give a stand-in. Tests: `issue345_a_dropped_midi_output_closes_its_port_first` (a note's end pending: the port let go and the closing message sent when the drop returns), `issue345_only_a_changed_midi_out_choice_reopens_the_output`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `b2499dea`: dropping the port without the join (midi.rs:236) fails both tests; never setting the closing flag (midi.rs:234) hangs the test (killed at 120 s); `keep_out` forced false (extras.rs:1482) fails "kept open". Side effects filed as #872 and #873

### 872. Rescan MIDI Devices no longer reopens an output that is already open (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: Rescan MIDI Devices drops the output before `open_midi` (its drop closes the port first, so #345 stays), so the output is opened again (src/extras.rs). Test: `issue872_rescan_reopens_the_midi_output`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: commenting out extras.rs:523 fails "the open output was closed to be opened again"; the reopen follows from `open_midi` with `keep_out == false` (read). A port still held after a hung send: #879

### 879. MIDI Out: after a hung send Rescan finds the port still held; two test weaknesses (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.3 (the review session) at `653a1d1a`
- **Fixed:** 1.0.5: the rest is #880 (the second Rescan, the reopen's test, the repaint while closing).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `c4e65a13`: removing `open_midi()` from the poll (extras.rs:1522) fails "the devices were opened again" (tests_review.rs:12482); removing the status update (:1523) fails at :12484; removing `poll_midi_closing(&ctx)` (layout.rs:581) makes issue879 wait 60 s and fail

### 880. MIDI Out: a second Rescan while the output is closing loses the wait; the reopen is untested and may wait for input (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.4 (the review session) at `479dcba2`
- **Fixed:** 1.0.5: (1) Rescan closes an output only when there is one (`if let Some(out) = midi_out.take()`), so a second Rescan while the first output is still closing keeps that wait (extras.rs, `midi.rescan`). (2) #879's test now checks that the devices were opened again (MIDI In, which the reopen closes first: tests open no device, so the output's own status reads the same either way, and the plan's status check alone would not catch a missing `open_midi()`) and that the status no longer says "still closing" but "MIDI Out: Hung". (3) `poll_midi_closing(ctx)` asks for the next frame in 100 ms while the output closes (src/extras.rs, src/layout.rs). Test: `issue880_a_second_rescan_keeps_waiting_and_the_frame_comes_back` (a stand-in that hangs until the test lets it go, so no timing; the repaint is read through a context of its own, as a test window asks for its next frame at once anyway).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `c4e65a13`: the old `midi_out.take().and_then(MidiOut::close)` back at extras.rs:529 fails issue880 at tests_review.rs:12502; removing `request_repaint_after` (extras.rs:1518) fails at :12511 "(in None)", a 5 s delay fails "(in Some(5s))"

### 883. Feature: a Script window where the person and the AI write and run the same scripts (Low)

- **Found:** 2026-12-28, version 1.1.0 (asked for by the person; a new feature, not a bug)
- **Fixed:** 1.4.0, round two: the Script window (`src/script_panel.rs`; Window > Script, a dockable panel): egui's multi-line field in code mode with line numbers, Luau colours, indent on Enter, find, its own undo (the app's shortcuts stand back while it has the focus; Escape leaves); Run (Ctrl+Enter, one undo step named after the script), Trial Run (Ctrl+Shift+Enter, "nothing was changed"), Stop, New / Open / Save, Saved (open, run, rename, delete, Open Scripts Folder; also Multitrack > Scripts), Examples (the docs' tested text), Help (searchable); an error's line is marked and its message goes there. Saved scripts are `.luau` files in the Scripts folder (safe names, only inside it, written whole, damaged / huge / non-text refused); unsaved text is kept in a draft. MCP: `get_script`, `write_script` (based on a version; never over the person's typing or unsaved text: "Assistant's version" with Take It / Keep Mine; one Ctrl+Z in the editor takes it back; lines marked until edited or run; the panel opens without taking the focus, a preference), `run_script` without code runs the window's text; untrusted text shows hidden characters as escapes. Also: a library call that can't pause stops 250 ms past its slice (260 ms measured), `table.sort` takes at most 1,000,000 items (about 0.1 s). Tests: `src/tests_script_window.rs` (`the_editor_and_the_session_keep_their_own_undo`, `shortcuts_wait_while_typing`, `run_trial_and_stop_from_the_window`, `errors_go_to_their_line_and_find_finds`, `the_assistant_writes_beside_never_over`, `code_the_assistant_runs_shows_in_the_window`, `unsaved_text_survives_a_restart`, `saved_scripts_are_kept_safe`, `script_tools_follow_the_permission_levels`, `untrusted_text_shows_what_it_is`, `a_big_script_stays_smooth`, `examples_help_and_the_empty_window`, `the_run_button_runs_one_undo_step`, `the_editor_is_in_the_screen_reader_tree`) and `library_calls_never_hold_the_window_long`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the 13 tests of round one and the 15 of round two pass; undone: never over the person's typing, a trial applies nothing, an edit made meanwhile is kept (3 parts). window, saved scripts, examples, help, MCP tools, permission levels, sandbox, limits all there and tested; its other promises were read and run, not undone. Linux/macOS builds not checked here.

### 900. A script draft over 256 KB is lost at the next start (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the draft loads at any length, a file up to 16 MB opens and saves, the window says when a text is too long to run, and an assistant's text is measured after `sanitize` too. Test: `issue900_a_long_text_is_never_lost`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue900_a_long_text_is_never_lost (3 parts: draft, file, length after sanitize).

### 901. Renaming or deleting a script leaves the old path in the draft (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: rename and delete write the draft (`files_changed`). Test: `issue901_the_draft_follows_a_rename_and_a_delete`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue901_the_draft_follows_a_rename_and_a_delete (2 parts).

### 902. The last words typed in the Script window can be missing at the next start (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `on_exit` writes the draft, and a failed write is no longer taken for written (`draft_version` is None). Test: `issue902_905_closing_keeps_the_last_words_a_screenshot_nothing`, `issue902_a_failed_write_is_tried_again`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue902_905_... (on_exit); issue902_a_failed_write_is_tried_again.

### 903. The Script panel reads the Scripts folder from disk on every frame (Low)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the list is read only while a menu that shows it is open, and kept for a second (`kept_scripts`). Test: `issue903_the_scripts_folder_is_not_read_every_frame`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue903_the_menus_read_the_scripts_folder_when_they_open (2 parts: the panel, Multitrack > Scripts). the old test only called the helper: with the panel reading the folder on every frame again it could not fail.

### 905. A Script window screenshot overwrites the person's script draft (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `script_draft_tick` writes nothing in a screenshot run. Test: `issue902_905_closing_keeps_the_last_words_a_screenshot_nothing`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue902_905_.

### 906. After a script runs, Delete can remove keyframes the person never picked (Medium)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: `forget_picked_keys` after a script is applied (the same call undo and closing a session use). Test: `issue906_907_908_picks_and_answers_follow_the_tracks`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue906_907_908_.

### 910. sanitize lets some invisible characters through (Low)

- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Fixed:** 2026-12-30, 1.7.1: the list (`hidden`) has the tags, the variation selectors and the fillers too. Test: `issue910_every_invisible_character_shows`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue910_every_invisible_character_shows (sanitize); untrusted_text_shows_what_it_is covers write_script's way there.

### 947. Ctrl+Enter runs the Script window's script even when the window is closed (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.3 (#958): the keyboard's repeats of a held key don't count as the next press. Test: `tests_script_window::issue958_a_held_key_is_one_press`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue947_the_shortcuts_run_only_the_script_in_sight.

### 958. Holding Ctrl+Enter still runs a script that was not in sight (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-31, 1.7.4: the rest, #963: repeats are told apart event by event, also with the release in the same frame. Test: `tests_script_window::issue963_a_repeat_and_the_release_in_one_frame`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue958_a_held_key_is_one_press (3 parts: run_key, the repeat mark, the editor).

### 963. A held Ctrl+Enter can still run a script only just shown when the repeat and the release come in one frame (Low)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.4: `claim_button_keys` goes through a frame's key events in their order: the repeats and the release of a press it took never reach the editor, also while the person types. The editor's look at `claimed_keys` is gone. Test: `tests_script_window::issue963_a_repeat_and_the_release_in_one_frame`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue963_a_repeat_and_the_release_in_one_frame, with 1.7.3's code put back.

### 1010. AltGr with a letter runs the letter's own command (Medium)

- **Found:** 2026-12-31, by the builder while reading craft-libs' changes for 1.8.0 (craft fixed the same in its own runtime); in 1.7.9 and before too
- **Fixed:** 2027-01-01, 1.8.2: #1025 and, for Linux, #1021 did the rest.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_review::issue1010_... (3 parts: the reading, before the window, in the frame): V's own command runs.

### 1011. Some Hebrew letters could stop the window for good (Low)

- **Found:** 2026-12-31, by the builder with the update of craft-libs; in 1.7.9 and before too
- **Fixed:** 2026-12-31, 1.8.0: AudioCraft's `[patch.crates-io]` names craft-libs' patched `skrifa` (and its other patched copies in the build), and `scripts/check-build-files.py` fails when one is missing. Test: craft-libs' own `a_face_without_hinting_instructions_lays_out_a_tall_hebrew_letter`; none in AudioCraft.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): tests_app::issue1011_a_tall_hebrew_letter_is_laid_out: with the patch in skrifa off, egui never returns (20 s limit). it had no test in AudioCraft.

### 1021. On Linux, a symbol or letter typed with AltGr runs the command of the key it is on (Low)

- **Found:** 2027-01-01, by the fixer with #1010's test (its Linux half); in 1.8.0 and before too
- **Fixed:** 2027-01-01, 1.8.3: #1033 did the rest. Test: `tests_review::issue1010_altgr_with_a_letter_is_not_the_letter`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_review::issue1010_... (2 parts) and new issue1021_altgr_on_each_system. a real Linux keyboard: not tried.

### 1025. On Windows, AltGr+Space or AltGr+Enter can press the button that was clicked last (Low)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.2: with AltGr held, Space and Enter never reach the button clicked last, also where they run no command. Test: `tests_app::issue1025_altgr_with_space_presses_no_button`, with a focused button.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_app::issue1025_...: AltGr+Enter presses Loop.

### 1033. On Linux, a symbol typed with AltGr does not run its shortcut when it is on its US key (Low)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: a symbol is a symbol whichever key it is on. Test: `tests_review::issue1010_altgr_with_a_letter_is_not_the_letter` (`[` on the 8 and on its US key).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_review::issue1010_... (fails first in its Windows half); the Linux half by new issue1021_altgr_on_each_system. a real keyboard: not tried.

### 994. A damaged session's empty automation lane can keep an infinite range and cannot be used (Low)

- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Fixed:** 2027-01-01, 1.8.1: the range of every lane, drawn or empty, and the one kept beside it are numbers once a session is open; a lane in Hz gets one that holds its keyframes (#1014, #1015). Test: `tests_fxcraft::issue994_a_lane_without_a_usable_range_is_usable`, `issue1014_a_damaged_lane_in_hz_stays_in_hz`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue994_a_lane_without_a_usable_range_is_usable.

### 1005. The lane picker and the lane's tools walk an effect's settings several times per frame again (Medium)

- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Fixed:** 2026-12-31, 1.7.9: which envelope a lane edits is told without a look at its effect (`lanes::edited_target`), the picker keeps a lane's name with what it kept already (`lane_said`, before `lane_problem_kept`), and the scale a lane was drawn with goes on to the mouse. One look per shown lane without keyframes and frame is left, to draw it. Test: `tests_fxcraft::issue1005_a_frame_looks_once_per_lane`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1005_a_frame_looks_once_per_lane. 3 parts.

### 1009. One drag on an automation lane fills the undo list with a step for every frame (Medium)

- **Found:** 2026-12-31, by the fixer with #1001's test, in 1.7.8 (and before)
- **Fixed:** 2026-12-31, 1.7.9: a drag that draws a keyframe on a track's or the Master's lane is one undo step, made when the button is let go. Test: `tests_fxcraft::issue1009_a_drag_on_the_masters_lane_is_one_step`, `issue1001_a_drawn_lane_grows_to_its_settings_range` (a track's lane).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue1009_a_drag_on_the_masters_lane_is_one_step (Master), issue1001_... (track).

### 1030. After the lane's Add tool, Delete can remove keyframes that are not selected (Medium)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.2: the Add tool selects the keyframe it added, and nothing else; a script's set_automation clears the selected keyframes of the lanes, as their numbers can mean others after it. Test: `tests_fxcraft::issue1030_the_add_tool_selects_its_keyframe`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue1030_the_add_tool_selects_its_keyframe; new issue1030_others_edits_leave_no_keyframe_selected (script, assistant), issue1030_a_dragged_keyframe_stays_the_selected_one (drag). 3 of 4 parts had no test.

### 940. Clear All Solos and Mute / Unmute All Tracks ignore track groups (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: Clear All Solos and Unmute All Tracks clear the groups' own solo and mute too, and which of Mute / Unmute it is follows what the mix plays. Test: `tests_groups::issue940_all_solos_and_mutes_count_the_groups`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue940_... (3 parts: solos, which of Mute/Unmute, the groups' mute).

### 941. Dropping a file on a group's header makes a new track at the bottom (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: every drop (from outside, from the Files panel, a dragged clip) asks `tgroups::drop_place`: over an open group's header the group's first track on screen, over a folded one nothing (and it says so), a new track only below the last row. Test: `tests_groups::issue941_a_file_dropped_on_a_group_header_stays_with_the_group`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue941_a_file_dropped_... (2 parts: from outside, from the Files panel); new issue941_a_clip_dragged_onto_a_group_header. the dragged clip had no test.

### 942. Dragging picked clips up or down can put some on folded tracks (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). The drag counts those tracks only; a clip of the unit on a track off screen keeps its track. Test: `tests_groups::issue942_a_dragged_unit_skips_the_tracks_off_screen`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue942_.

### 943. Paste and other commands act on a folded group's hidden first track (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). Paste, Duplicate, Add Below, Group, Move and Delete Track, Match Clip Loudness and the volume automation commands are refused with the reason (`refuse_off_screen`); the Insert commands take the next track on screen. Hidden tracks are treated the same, and a take recorded on a folded track is not selected. Test: `tests_groups::issue943_nothing_lands_on_a_track_off_screen`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue943_nothing_lands_... (12 call sites), existing_track_features_... (a take); new issue943_match_loudness_leaves_a_track_off_screen. the old test passed with Match Clip Loudness unguarded (its clip had no sound); N1 below is a new gap beside it.

### 944. Clicking an open group's header also picks its hidden tracks, so Delete removes them (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). The header picks those tracks only, and tracks hidden after they were picked are let go (`let_go_off_screen`). Test: `tests_groups::issue944_a_group_header_never_picks_hidden_tracks`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue944_a_group_header_... (2 parts: the click, the hide commands); new issue944_the_eye_lets_go_of_the_track. the eye in the Tracks panel had no test.

### 945. Fit all tracks can blow up the heights of folded tracks (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). Only the open tracks on screen are scaled. Test: `tests_groups::issue945_fit_leaves_the_tracks_off_screen_alone`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue945_.

### 946. Delete can remove automation keyframes that were folded out of sight (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: picked keyframes on a track off screen are let go before any edit and on every frame (`forget_unseen_keys`), whatever folded or hid the track. Test: `tests_groups::issue946_delete_leaves_keyframes_off_screen_alone`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue946_... with both call sites off. either one alone is enough (each frame, and in Delete), so one off passes.

### 948. Dropping several files can put the later ones on folded tracks (Medium)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). Dropped files and Insert Files share one helper (`insert_path`) that goes on to the next of them, or a new track. Test: `tests_groups::issue948_several_files_skip_the_tracks_off_screen`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue948_.

### 949. The Track EQ graph in the track header is blank for some equalizer settings (Low)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: one `fxcraft::response` draws every equalizer curve (track header, Track EQ window, effect dialog). Test: `tests_fxcraft::issue949_the_small_equalizer_draws_every_curve`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_fxcraft::issue949_...: no curve. tried with two low shelves; a notch, a second high-pass or a sixth peak go through the same kept_original (read).

### 957. Several files put on new tracks land in the order they finish loading (Medium)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-30, 1.7.3: every file waits in one list (`place_waiting`), and one for a new track also waits for those given before it and for their Sample Rate Mismatch question. The new tracks are made in the order of the files, and a file that can't be read leaves no empty track (its own place for each, the plan's example, would have left one). Audio opened together with a session follows the same rule. Test: `tests_groups::issue957_new_tracks_are_in_the_order_of_the_files` (Insert Files and a drop: one read late, one already open, one that asks), `tests_groups::issue957_an_unreadable_file_holds_nothing_back`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue957_new_tracks_... and ALL: the slow file's track is missing or last.

### 960. A file AudioCraft holds as an Offline placeholder is not inserted, and nothing says so (Medium)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.4: a file held as Offline is read again when it is dropped, inserted or opened with others (`file_to_place`). Still not there: it is left out and the status bar says so, from the Files panel too; the assistant's add_clip gets an error. A waiting file follows a relink to a file already open. Test: `tests_groups::issue960_an_offline_file_put_into_the_session`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes (with a new test): issue960_an_offline_file_put_... (4 parts: read again, Insert into, relink, the assistant); new issue960_an_offline_file_makes_no_track. the check in place_files had no test that failed without it.

### 961. Files already read are lost when the session is switched or unused media closed while they wait behind a slow one (Medium)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.6: a file left out leaves its track, so Redo brings back no track that was removed for it, and nothing else changes (#978). Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue961_waiting_files_... (2 parts: Close Unused, kept with the session), issue961_a_late_file_..., ALL. N2 below beside it.

### 962. Waiting files are put into the session while the Save Changes question about it is up (Medium)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.4: `place_waiting` does nothing while the Save Changes question is up; the files land after the answer when the session stays, and go with it when it closes. Test: `tests_groups::issue962_no_file_lands_behind_the_save_question` (Cancel and Close).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue962_..., ALL.

### 969. A held track knob or fader can jump to another track when a late file lands (Medium)

- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Fixed:** 2026-12-31, 1.7.6: the width of a new track no longer goes by whether something was changed on it (#975). Test: `tests_groups::issue975_a_new_track_is_as_wide_as_its_file`, `issue969_a_held_control_stays_with_its_track`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue969_... (3 parts: header, Mixer, border). undone by using the track's place for the ids; the name field shares the header's id, the test stops at the volume first.

### 971. A file waiting for a session put aside is lost when it is relinked from another session (Medium)

- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Fixed:** 2026-12-31, 1.7.5: a relink to an open file goes through one step for every open session: its clips, its undo steps and the files on their way into it. `parked_uses` counts those files, so none is closed under a session put aside, and the length check counts every session's clips. Test: `tests_groups::issue971_a_relink_reaches_the_sessions_put_aside`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue971_... (4 parts: waiting files, clips and undo steps, parked_uses, the length).

### 972. Insert into a new session asks about a mismatch with the session just made for that file (Low)

- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Fixed:** 2026-12-31, 1.7.5: a session made for a file still being read takes the file's sample rate and bit depth when it lands, as long as nothing else is in it; also with Insert Files and from the Files panel when no session is open. With something else in it by then, the question comes. Test: `tests_groups::issue972_a_session_made_for_a_file_is_in_its_format`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue972_... (4 parts: the format taken, and each of the three ways).

### 975. A stereo file plays in mono when its new track was changed while the file was being read (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: a track made for a file is stereo until the file goes on it, and becomes mono only then, for a mono file on a track with nothing on it yet. So whatever was changed on the track meanwhile, a stereo file is heard in stereo, and a track the person made mono stays mono. Simpler than the plan's mark for the track: `Waiting` keeps one yes or no (`new_track`) in place of a copy of the whole track. Test: `tests_groups::issue975_a_new_track_is_as_wide_as_its_file`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue975_...: stereo file mono after a volume change.

### 976. Answering the Sample Rate Mismatch question after its track is gone changes another clip's speed (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: the answers do their work only while the file can go in (`App::asked_about`: it is read and its track is in the session), and Keep as it is changes the very clip that was put in (`land` gives its id), not the selected one. The question closes when its track goes, and comes again when an Undo or Redo brings the track back. Test: `tests_groups::issue976_an_answer_for_a_track_that_is_gone_changes_nothing` (all three answers, in the frame the track goes and after it).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue976_... (2 parts: an answer, the question closing); ALL.

### 977. A second file put on a track still waiting for its first can play in mono or leave the track empty (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: with #975 and #978: the track stays and is stereo until a file is on it, so the second file is heard in stereo. (If that one is mono the track stays stereo, which sounds the same.) Test: `tests_groups::issue975_a_new_track_is_as_wide_as_its_file` (its last case).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue975_... (its last case, with only this undone).

### 978. Redo brings back an empty track for a file that can no longer arrive (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: AudioCraft never removes a track by itself: a file that cannot be read, is offline, was closed, or whose question was closed leaves its new track, empty, and the status names the file and says that its track stays. `leave_out`, `is_as_made`, the copy of the track as made and the wait for a drag are gone. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue978_..., WALK.

### 979. A file that fails to read throws away the person's Redo steps (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: with #978: no track is removed, so there is no step that cuts Redo. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue978_...: a step cuts Redo. for a file that fails; one that goes in still cuts Redo: N3.

### 981. A file that fails to read closes the Rack Effect window open on another track (Medium)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: with #978: no track is removed, so no window is closed. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue978_...: the rack window closes.

### 982. One Undo after inserting several files already read leaves an empty track (Low)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: `place_files` records one Insert Files step for the new tracks and everything that goes in at once (`place_next` puts a file in without a step; one that goes in later gets its own Insert Clip). Test: `tests_groups::issue982_files_inserted_at_once_are_one_step`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue982_...: a step for each file.

### 983. A track removed while its border or colour strip is dragged can leave the drag switched on (Low)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.6: one place, at the end of each frame: with no mouse button down and none let go in this frame, every drag of the tracks is over (`MultiDrag::end`, also used when a drag ends and by Undo). What a drag keeps for itself (the clips it takes along, the track it made, the snap line) goes with it. Test: `tests_groups::issue983_a_drag_ends_with_the_button_though_its_track_is_gone` (border and colour strip).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue983_.

### 984. Two tracks with the same id in a session file share their controls (Low)

- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Fixed:** 2026-12-31, 1.7.7: the ids of a session that is opened are repaired as before, but a bus keeps its id (#992) and no id left over from a deleted clip is given out (#991). Test: `tests_groups::issue984_repeated_ids_in_a_file_are_repaired`, and those of #991 and #992.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue984_... (3 parts: tracks, clips, the clip's group).

### 991. After a session is reopened, the first new clip can belong to an old clip group (Medium)

- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Fixed:** 2026-12-31, 1.7.7: when a session opens, what is left of deleted clips in its clip groups goes before new ids are counted (`Session::repair_ids`); while it is open the entries stay, as Undo needs them. Test: `tests_groups::issue991_a_new_clip_is_in_no_old_group` (a deleted group member, and with it a repeated clip id).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue991_.

### 992. Opening a damaged session with a repeated track id can lose a bus's sound (Low)

- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Fixed:** 2026-12-31, 1.7.7: of tracks with the same id a bus keeps it, the first one where there are two (`Session::repair_ids`), so outputs and sends still reach it. Test: `tests_groups::issue992_a_bus_with_a_repeated_id_keeps_its_sound` (the mixdown is the same as with ids of their own).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue992_...: "(missing bus)".

### 993. A cancelled Sample Rate Mismatch question can come back to close another file's question (Low)

- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Fixed:** 2026-12-31, 1.7.7: the question holds the waiting file it is about, and the separate `asked` mark is gone: a file whose question closes without an answer is left out right there (`App::closed_unanswered`). Test: `tests_groups::issue993_a_cancelled_question_is_over` (Escape, and closed by AudioCraft).
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue993_... (2 parts: cancel_dialog, the dialog's own close).

### 1045. Four more invisible characters are not shown as escapes (Low)

- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Fixed:** 2027-01-02, 1.8.4: U+1BCA0 to U+1BCA3 are hidden characters too; the list was compared with all of Unicode's `Default_Ignorable_Code_Point`, and no other one is missing. Test: `tests_script_window::issue910_every_invisible_character_shows`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes: `issue910_every_invisible_character_shows`. The list was compared with Unicode's from memory, not with the Unicode file.

### 1052. Delete can remove a late file's clip on a folded or hidden track, unseen (Medium)

- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Fixed:** 2027-01-02, 1.8.4: a file that comes in selects nothing; one that goes in at once, or that the person just answered for, is selected only if its track is on screen (`App::select_placed`). Test: `tests_groups::issue943_a_late_file_off_screen_is_not_selected`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes, at once and after the question: new test `issue1052_only_a_clip_on_screen_is_selected`.

### 1053. A file that comes in while a clip is dragged splits the drag's Undo (Medium)

- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Fixed:** 2027-01-02, 1.8.4: a file still being read has its place in the insert's own step (`Track::coming`) and takes it in the session and in every undo step that has it (`App::take_place`); coming in makes no step. Tests: `tests_groups::issue961_a_late_file_leaves_a_drag_one_step`, `issue1053_a_late_file_leaves_a_held_fader_one_step`.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes, for a dragged clip and a held fader: `issue961_a_late_file_leaves_a_drag_one_step`.

### 1054. A file that comes in cuts off Redo (Medium)

- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Fixed:** 2027-01-02, 1.8.4: with #1053. Test: `tests_groups::issue979_a_late_file_keeps_redo`. The tests of #982 and #962 asked for a separate step for a late file; they ask for the insert's one step now.
- **Verified:** 2027-01-02, separate check (the review session, not the fixer) in a copy of main at `031fbc04f`: undone at its call site its test fails, with it it passes: new tests `issue1054_a_late_file_through_save_sessions_undo_and_redo` and `issue1054_an_answer_and_failed_files_keep_redo`.

## Tests and startup (109: 1 High, 12 Medium, 96 Low)

### 472. EnvGuard restores a key listed twice to the test's value (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-13, 0.32.13: no change needed: `EnvGuard::set` reads every key's original value before it sets any, so a key listed twice is saved twice as its original and restored to it, in any order. Test: `tests_review::issue472_an_env_guard_with_a_key_twice_restores_the_original`
- **Verified:** 2026-12-13: Gone, not Fixed: the test sets one key twice and finds it unset again after the guard

### 4. CI never ran the tests, and 4 fail on Linux (Medium)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the four tests follow each system's path rules (the Windows-only one is `cfg(windows)`, case only where the file system folds it, `x/..` folders created); the CI skips are gone. Test: the four tests themselves, in CI
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 158. `tests_auto.rs` is never compiled (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `tests_auto` is built; its three tests found real bugs, fixed: Mute and rack power lanes honour Hold keyframes, an envelope reads the new value at a step's own time, automation ranges stay inside each setting's safe limits; `scripts/check-case.py` reports `.rs` files no `mod` names. Test: `tests_auto::*`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 163. Command-line options print nothing in a Windows console (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: with an option that prints (help, version, list, inspect, batch), the program writes to the console it was started from (`AttachConsole`); `--help` tells about `start /wait` for exit codes. Test: none (needs a console)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 272. The item 26 test fails on Linux after item 191's fix (Medium)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Fixed:** 2026-12-04, commit `c11a0041`: `bundled_in` takes the program's own folders (`ffmpeg::own_folders`, `Resources` on macOS only) instead of the running exe's. Test: `tests_review::item26_release_finds_no_planted_ffmpeg`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 462. The tests for items 92 and 93 pass for the wrong reason (Medium)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-11, commit `614d5152`: Item 92's test saves a real one-track session with a real effect and changes only the effect, asserting the refusal names `FutureFx`; item 93's check takes the saved track with only its id changed (the track itself reads), asserting "ids out of range", and the largest allowed id reads. Test: `item92_a_partly_unreadable_session_is_refused`, `item104_wild_session_numbers_open_safely_or_are_refused`
- **Verified:** 2026-12-12: code review: `item92_a_partly_unreadable_session_is_refused` changes only the effect of a real saved session and asserts the refusal names `FutureFx`; `item104_wild_session_numbers_open_safely_or_are_refused` changes only the track id (the track still reads) and asserts "ids out of range", with the largest allowed id accepted

### 77. No test reaches the real listener (Low)

- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Fixed:** 2026-12-07, commit `daa8dfc6`: the serving loop is `instance::serve`, called by `listen` and by the tests, which run the real listener (wrong token: "no" and nothing sent; right token: the proof and the paths; slow, gone and fake clients). Test: `instance::tests::a_wrong_token_gets_no_from_the_real_listener` and the other `instance::tests`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 170. Tests that time things or wait fixed budgets fail at random (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-07, commit `6557d8fc`: `wait_for` waits up to 60 s (`WAIT_DEADLINE`) and fails with a message at it instead of returning silently; Clear Missing, relink and video export waits use the same deadline by time; the two "no network" timing checks allow 5 and 10 s. Test: the full suite under the new deadlines (706 passed)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 171. A test empties PATH while workers run, and restores it without a guard (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: tests set environment variables through `tests_app::EnvGuard`, which puts them back when the test ends, a panic included. Test: `tests_app::an_env_guard_restores_after_a_panic`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 172. Tests share fixed temporary folders and never clean up (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-07, commit `daa8dfc6`: the tests that used fixed folders use `tests::TestDir` (process id, name and a counter, removed when the test ends), and each run removes the per-run folders earlier runs left once they are a day old (`prefs::sweep_old_test_folders`, only names these tests make). Test: `tests_review::item172_test_folders_are_private_and_removed`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 174. A test reaches out to the network on Windows (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: Clear Missing asks the disk through `library::Disk` (`confirmed_missing_with`); the offline-share case in the R2 test uses a stand-in that never answers, so the test never reaches the network. Test: `tests_rules::r2_clear_missing_lists_only_files_gone_from_their_folders`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 176. `--probe-plugin` skips the shutdown and picks any plug-in without a name (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `--probe-plugin` without a name (or an empty one) is a usage error, and the VST3 module exits run (`shutdown_hosting`) before `finish_without_teardown`. Test: `arg_tests::command_line_mistakes_are_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 177. Command-line mistakes are never reported (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `check_args` runs before anything else: an unknown `--` option, an option without its value and `--do`/`--out` without `--batch` print a usage error and exit with code 2 (the console is attached for it on Windows). Test: `arg_tests::command_line_mistakes_are_refused`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 178. Most High items have no test (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-07, commit `6557d8fc`: every item the section names has its test now: 1 (`engine::tests::a_take_fills_chunk_after_chunk_without_allocating`, now also counting allocations: 0), 22 (`tests_auto.rs` is compiled), 26, 41, 63, 92, 106, 107 (`tests_review::item26_…`, `item41_…`, `item63_…`, `item92_…`, `item106_…`, `item107_…`), 118 (`item240_editors_follow_their_instance_and_track`), 94 (`item94_sesx_keeps_master_rack_track_eq_and_metronome`, Master mute too) and the clip groups (`item284_sesx_keeps_clip_groups`). Test: the tests listed; `a_take_fills_chunk_after_chunk_without_allocating` gained the counting-allocator check
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 181. `AUDIOCRAFT_WRITE_GOLDEN` rewrites every golden file (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `AUDIOCRAFT_WRITE_GOLDEN` names the files it rewrites (`dsp`, `sesx`, or both), and each rewrite is said on stderr. Test: `tests_review::item181_golden_switch_names_its_file`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 199. Item 63's test misses the fixed code (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-06, in 0.24.1 (commit `daa8dfc6`; see CHANGELOG)
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 281. Tests of the second fix batch that cannot fail (Low)

- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)
- **Was:** Fixed in part, see #288 (that one is fixed too)
- **Fixed:** 2026-12-04, commit `c11a0041`: the 221 test uses a hard link, the 191 test runs in a safe folder and checks that the user's own file passes; 244 has fake-editor tests (276, 278, 279); 258 by 268's test. Test: the tests named in 221, 191, 268, 276, 278, 279 (183 and 189 are timing and page-fault matters with no test)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 288. The item 191/271 test can skip itself and pass (Low)

- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the test picks a folder safe from other accounts (beside the test program, home or source folder) and fails when there is none, never skipping itself. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 311. The item 55 test cannot fail (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the item 55 test claims 200 MB (a size the memory check allows) and requires the load to succeed with a small reservation. Test: the test itself
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 312. The item 36 test never runs in CI (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the item 36 test uses a stand-in decoder that writes part of the file and fails, so it runs everywhere, CI too. Test: the test itself (it checks the stand-in ran)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 173. Some tests cannot fail on the systems CI runs (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-07, in 0.25.10 (see CHANGELOG): `recent_json_keeps_one_entry_per_session` checks every system: one entry on Windows and macOS (rule P1 folds case there, as docs/PATHS-AND-RECENT.md already says), both spellings kept on Linux; the rule's own test `p1_case_and_slashes_are_one_entry` checks the folding on each system too. Test: `tests_app::recent_json_keeps_one_entry_per_session`, `tests_rules::p1_case_and_slashes_are_one_entry`
- **Verified:** 2026-12-08: code review: `recent_json_keeps_one_entry_per_session` asserts one entry on Windows and macOS and both spellings on Linux (only the Windows branch runs here); the test passes

### 335. Relink Media's Browse and Locate open the system dialog directly (Low)

- **Found:** 2026-12-07, commit `54a3b8fa` (re-checking the fixes of the 2026-11-22 review)
- **Fixed:** 2026-12-07, in 0.25.10 (see CHANGELOG): Relink Media's Browse and Locate ask through `sysui::Ask` (`ask_folder`, `ask_file`), answered "cancel" in tests. Test: `tests_review::issue335_only_sysui_opens_file_dialogs` (no source file but sysui.rs calls `pick_*` or `save_file`)
- **Verified:** 2026-12-08: `tests_review::issue335_only_sysui_opens_file_dialogs` fails with `pick_folder` back in `relink.rs` ("relink.rs:612")

### 640. #487's test fails when run on its own (Low)

- **Found:** 2026-12-09, commit `84fa68f5` (verifying the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-10, commit `f51ebda9`: In 0.29.9 the test was changed to compare each pre-roll block with the same pre-roll without a direct output (the pitch effect's own warm-up allocations are the same in both), so it no longer depends on what earlier tests warmed up. Test: `issue487_preroll_with_direct_outputs_allocates_nothing` run on its own passes
- **Verified:** 2026-12-12: the test passes run on its own (`cargo test -- --exact tests_review::issue487_preroll_with_direct_outputs_allocates_nothing`)


### 702. Whether the tests start a real FFmpeg depends on the developer's machine (unconfirmed) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Fixed:** 2026-12-15, 0.36.3: under `cfg(test)`, `ffmpeg::install_root` is a folder of this run in the temporary folder, so no test looks in, or starts a program from, the person's data folder. Test: `issue702_tests_never_look_in_the_real_data_folder`
- **Verified:** 2026-12-15: read: the `cfg!(test)` branch; the test checks the folder is this run's

### 434. On Windows `audiocraft --bench` prints nothing (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `--bench` is in `CONSOLE_OPTIONS`. Test: `arg_tests::issue434_bench_prints_to_the_console`
- **Verified:** 2026-12-16: mutation: `--bench` out of `CONSOLE_OPTIONS` → `arg_tests::issue434_bench_prints_to_the_console` fails

### 441. `item34_effect_settings_from_outside_are_safe` can't fail if its JSON stops parsing (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-13, 0.32.12: Both parses `.expect` and the checks are unconditional. Test: the test passes with its checks running (by reading)
- **Verified:** 2026-12-16: code review: `item34_effect_settings_from_outside_are_safe` parses with `.expect` and checks unconditionally

### 463. The reverb settings check can't fail if its JSON stops parsing (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-13, 0.32.12: The parse `.expect`s and the check is unconditional. Test: the test passes with its check running (by reading)
- **Verified:** 2026-12-16: code review: the reverb settings check parses with `.expect` and checks unconditionally

### 473. item104's test claims to check negative-length clips but doesn't (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-13, 0.32.13: The test adds a negative-length clip and a sound one and asserts the load keeps only the sound one; the dead lines are gone. Test: the test itself
- **Verified:** 2026-12-16: code review: item104's test adds a negative-length clip and a sound one and asserts the load keeps only the sound one

### 576. `--batch ... --out song.flac` writes a WAV file under that name (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `check_args` refuses an `--out` that isn't .wav, and --help says the batch run writes WAV. Test: `arg_tests::issue576_batch_out_must_be_a_wav_name`
- **Verified:** 2026-12-16: mutation: `check_args` without the `--out` .wav check → `arg_tests::issue576_batch_out_must_be_a_wav_name` fails

### 655. Running the tests empties the developer's real media cache (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-16, 0.36.6: under `cfg(test)` `peakcache::cache_dir` is a folder of this run in the temporary folder, so the tests never prune the person's media cache (the prefs restore of `peak_files_are_cached_and_pruned` on a panic is left: it only matters to a failing run). Test: `issue655_the_tests_have_their_own_media_cache`
- **Verified:** 2026-12-16: mutation: the real cache folder under test again → the test fails

### 712. item36's rewrite can't fail: its source fails before the partial file is made (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: item36 also exports a real video onto a folder holding a file: the rename fails after the partial file is written, and the test checks it is cleaned up and the folder kept. Test: `item36_a_failed_video_export_keeps_the_old_file`
- **Verified:** 2026-12-16: mutation: the failed rename's `remove_file(&partial)` removed → the test fails

### 714. issue369's rewrite can't fail for the errors it names (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: issue369's test now uses a stereo file with a spike per part and channel, asserts the overview covers the audio (so `range` reads it, not the samples), and checks every range both holds the samples' extremes and stays within half its length of them. Test: `issue369_long_peaks_are_built_in_order`
- **Verified:** 2026-12-16: mutation, two builds: the channel stride broken → the test fails; the overview read 100,000 frames early → the test fails. (The thread bound #369 fixed is still checked by reading only.)

### 721. item56's huge-level-count case passes on the header checksum, not on the count (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: item56 makes the header checksum again after patching the level count, so the count check itself is what refuses it. Test: `item56_a_damaged_peak_cache_is_refused`
- **Verified:** 2026-12-16: mutation: craft-audio's level-count comparison removed (in a scratch edit of the vendored copy, restored) → the test fails

### 722. issue546's "the file counts as changed" assert can never fail (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: issue546 marks the file saved before the import, so "changed" can only come from the import. Test: `issue546_imported_markers_are_one_undo_step`
- **Verified:** 2026-12-16: mutation: Import Markers leaving the file marked saved → the test fails

### 723. issue478's check sits inside `if let Some(..)`, so a `fit_end` that always returns None passes (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: issue478 expects a shortened name where letters fit. Test: `issue478_fit_end_never_shows_a_bare_ellipsis`
- **Verified:** 2026-12-16: mutation: `fit_end` always None → the test fails

### 665. #530's playback half has no test (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)
- **Fixed:** 2026-12-17, 0.36.8: a test of the played fade (`fade_table`/`fade_at`) under both smoothing settings. Test: `issue665_a_played_fade_follows_the_smoothing_setting`
- **Verified:** 2026-12-17: mutation: `fade_table` always smooth → the test fails

### 682. Moving the program-search tests dropped two checks (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-17, 0.36.8: the Homebrew test checks both folders with a PATH given, and `every_build_is_pinned_over_https` checks Windows is offered a .zip and Linux an amd64 .tar.xz. Test: `programs::tests::macos_also_looks_in_the_homebrew_folders`, `converter::tests::every_build_is_pinned_over_https`
- **Verified:** 2026-12-17: mutation: `/usr/local/bin` taken out of `system_dirs` → the Homebrew test fails

### 480. The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line (Low)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-17, 0.36.9: `clip_header_texts_never_overlap` asserts the clip's name (whole or cut) is drawn in every view where the clip spans a tenth of the timeline or more; the `println!` in `effect_windows_have_no_overlapping_text` is gone. Test: the two tests
- **Verified:** 2026-12-17: code review: the assert runs at the 12 s and 60 s views (the clip spans more than a tenth of both)

### 465. The "request while Preferences is open" check passes when the Allow button never appears (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-17, 0.36.11: the request-over-Preferences part expects the Allow all button and asserts it was pressed; its setup lets a frame pass after changing the confirm setting. Test: `tests_app::the_assistant_request_window_draws_no_egui_warning`
- **Verified:** 2026-12-17: the stronger check failed at once and found #731; with #731's fix undone it fails

### 469. item303's lock test has about 20 ms of margin (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-17, 0.36.11: item303's holder keeps the lock a quarter of the wait. Test: none (test timing)
- **Verified:** 2026-12-17: code review: `item303_a_short_hold_still_renders_the_block`

### 470. p2_write_guards_find_a_file_another_program_replaced can pass without a kept identity (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-17, 0.36.11: the test expects a kept identity before the rename. Test: `tests_rules::p2_write_guards_find_a_file_another_program_replaced`
- **Verified:** 2026-12-17: mutation: `refresh_disk_identity` keeping nothing → the test fails

### 471. item107's test never runs Save Selection As (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-17, 0.36.11: Save Selection As takes the tests' save-path hook, and item107 runs it onto the open file's path (spelled another way): refused, the file unchanged. Test: `item107_save_selection_never_writes_over_an_open_file`
- **Verified:** 2026-12-17: mutation: the open-file check removed from Save Selection As → the test fails

### 728. No test proves that a video's sound decode stops at its cap (the rest of #689) (Low)

- **Found:** 2026-12-17, mutation check of nine 0.36.2-0.36.4 fixes in a copy of main at `4e66f1e2`
- **Fixed:** 2026-12-17, 0.36.11: `load_limited` counts the frames it decodes (`audio::DECODED`, tests only), and `issue689_a_sound_decode_stops_at_its_cap` asserts the decode stopped within a block of the cap. Test: `movie::tests::issue689_a_sound_decode_stops_at_its_cap`
- **Verified:** 2026-12-17: mutation: the early stop removed → the test fails

### 729. No test covers the Rack Effect window's preset list (the rest of #703) (Low)

- **Found:** 2026-12-17, mutation check of nine 0.36.2-0.36.4 fixes in a copy of main at `4e66f1e2`
- **Fixed:** 2026-12-17, 0.36.11: the window takes its presets from `rack::presets_for`. Test: `issue729_the_preset_list_holds_only_the_effects_own`
- **Verified:** 2026-12-17: mutation: saved presets matched by name → the test fails

### 710. `looks_runnable`, the guard against Windows' 16-bit box, lost its only test (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-15, 0.36.2: `looks_runnable` has its test back: a text file, a cut-off header and a missing PE signature named .exe are refused on Windows; `stand_in_program()`, the running program and a .cmd are accepted. Nothing is run. Test: `issue710_only_real_windows_programs_look_runnable`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: `looks_runnable` always true → the test fails (Windows)

### 716. A non-UTF-8 command-line argument crashes startup (Medium)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))
- **Fixed:** 2026-12-15, 0.36.2: `main` takes its arguments with `args_os` (`arg_pairs`: each with its text for the options), and file arguments keep their bytes; `app.rs` reads its own option names the same way. Test: `issue716_a_non_unicode_argument_is_kept`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `ff96e275`: mutation: `arg_pairs` keeping only the lossy text as the path → the test fails; `main` reads `args_os` through `arg_pairs` and no `std::env::args()` is left (read)

### 679. #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-16, 0.36.5: `private_test_dir` makes its folder in the first place whose every folder up to the root passes `trusted`'s rules (beside the test program, then `XDG_RUNTIME_DIR`, then `~/.cache`) and changes the permissions only of the two folders it makes and names, never of the place they are in; `issue642_test_decoder_folders_are_trusted` sets its stand-in to 0700. Test: the two tests under `umask 002` on Linux (not run here: Windows; the Linux build of the tests type-checks)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) on Linux (WSL Fedora, a clone of main at `ff96e275`, built and run under umask 002): mutation: the first place taken without the chain check → `issue642_test_decoder_folders_are_trusted` fails

### 713. item194's rewrite tests its own closure, not `converter::downloaded` (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.7: `converter::downloaded` searches through `converter::found_in(folder)` (the trust filter on the found program), which item194 now calls. Test: `item194_a_world_writable_decoders_folder_lists_nothing` (Unix only: to be run on Linux; the Linux build of the tests type-checks)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) on Linux (WSL Fedora, a clone of main at `ff96e275`, built and run under umask 002): mutation: `found_in` without the `trusted` filter → `item194_a_world_writable_decoders_folder_lists_nothing` fails; `downloaded` is `found_in(&build_folder(b)?)` (read)

### 622. Several tests for fixed items pass without their fix (Medium)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-20, 0.36.19 (bookkeeping): every item it still named (#401, #402, #447, #448, #481, #489, #526, #550, #551, #556) has since been proven and moved to FIXED.md, #369's part is #714 (in FIXED.md), and #528's test part is in #528 (0.36.17). Test: those items' own
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): #390's and #493's tests allow edits (`mcp_level` 3) and assert the exact reason ("usable range", "whole number"); #372's starts 24 frames before a zero-length loop's end, where the tone is not at zero, and asserts silence after it rather than a held sample. The other tests named here are not changed yet.. Test: the three tests named
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; every item it named (FIXED.md) and #528 (proven today)

### 642. Four decoder tests fail on Linux: their folders sit under the world-writable `/tmp`, which `trusted()` refuses (#376, #503) (Medium)

- **Found:** 2026-12-12, commit `614d5152` (GitHub Build and Review runs on main, Linux tests job; checked while verifying fixes)
- **Fixed:** 2026-12-20, 0.36.16 (bookkeeping, no code change): its rest #679 is in FIXED.md, so nothing of it is left open. Test: `issue642_test_decoder_folders_are_trusted` (and the four tests on Linux CI)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The four tests make their decoder folders with `ffmpeg::private_test_dir`: beside the test program, owner-only, on Unix (not under `/tmp`). Test: `issue642_test_decoder_folders_are_trusted`; the four tests run on Linux (WSL Fedora)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: the fixed part was verified before; its rest #679 (FIXED.md)

### 730. No test covers the drag that moves an open Rack Effect window with its effect (the rest of #707) (Low)

- **Found:** 2026-12-17, mutation check of nine 0.36.2-0.36.4 fixes in a copy of main at `4e66f1e2`
- **Fixed:** 2026-12-20, 0.36.15: the drag's release is now run by the test through the panel (mouse down on the row, moves, release), with a steady clock. Test: `issue730_the_drag_moves_the_open_window`
- **Fixed:** 2026-12-17, 0.36.11: the drag's release runs `App::rack_slot_moved` (selected slot, picks, windows). Test: `issue730_the_drag_moves_the_open_window`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the drag release no longer calling `rack_slot_moved` → the test fails

### 745. No test runs a video's sound decode through `decode_sound`'s cap (the rest of #689) (Low)

- **Found:** 2026-12-20, commit `1f0828b8` (medium `/code-review` of 01e44090..d139ad76, part 7)
- **Fixed:** 2026-12-20, 0.36.16: a test runs `Movie::decode_sound` on an MP4 whose header claims 2 s while its sound (AudioCraft's own M4A export) runs 40 s, and counts the frames decoded (`audio::DECODED`). Test: `movie::tests::issue745_decode_sound_stops_at_the_claimed_length`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: `decode_sound` calling `load_limited` without the cap → the test fails

### 746. No test runs the Rack Effect window's own preset list (the rest of #703) (Low)

- **Found:** 2026-12-20, commit `1f0828b8` (medium `/code-review` of 01e44090..d139ad76, part 7)
- **Fixed:** 2026-12-20, 0.36.16: the test opens a CraftLibs Phaser's Rack Effect window with a preset saved for it and one for the built-in Phaser, opens its Presets list with the mouse: only its own is offered. Test: `issue729_the_preset_list_holds_only_the_effects_own`
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: mutation at the call site: the window listing every saved preset (no kind filter; `issue729_…` fails) → the test fails

### 440. Two relink race tests can pass without the race happening (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-21, 0.36.42: `an_older_import_never_overwrites_a_newer_relink` and `relink_belongs_to_its_session` wait (up to `WAIT_DEADLINE`) until every import and relink job has come back (`imports.is_empty()`) before checking, instead of a fixed 50 frames. Tests: those two (their checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: the two relink race tests wait for `imports.is_empty()` (timing or test-upkeep change, no mutation can isolate it)

### 464. Many tests still wait a fixed number of frames instead of WAIT_DEADLINE (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-21, 0.36.37: the 19 loops in `tests_app.rs` that awaited a worker for a fixed count of frames or sleeps (imports, the batch, exports, relink searches, MCP holds, file previews) wait until `WAIT_DEADLINE` instead, their checks unchanged. Test: none (test hygiene, as the issue says); every one of those tests passes
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: the tests_app waits use `WAIT_DEADLINE` (timing or test-upkeep change, no mutation can isolate it)

### 466. Test folders named only by process id are still left behind on a failure (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-21, 0.36.36: every folder name the tests use in the temporary folder is in one list (`prefs::TEST_FOLDER_PREFIXES`), which the start-of-run sweep (`sweep_test_folders_in`) uses, so a folder a failed test left is removed by a later run. Test: `issue466_left_test_folders_are_swept` (stand-in folders in a folder of its own: the issue's prefixes swept; this run's, other names and files left)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: one `TEST_FOLDER_PREFIXES` list feeds the sweep (timing or test-upkeep change, no mutation can isolate it)

### 467. EnvGuard is unsafe in the parallel runs the project itself makes (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-21, 0.36.37: `EnvGuard` holds a lock for its whole life (two guards never change variables at once), its users set only AudioCraft's own variables, and its self-test no longer empties PATH (it used a test variable with a value and one without, both checked back after a panic). Test: `an_env_guard_restores_after_a_panic` (rewritten keeping its checks: an existing value comes back, a set one goes)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: `EnvGuard` holds a lock for its life and no test sets PATH (timing or test-upkeep change, no mutation can isolate it)

### 468. item129 leaves VST3 host state changed and depends on test order (Low)

- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Fixed:** 2026-12-21, 0.36.37: `item129_first_vst3_use_scans_nothing` puts the VST3 host's search folders (the tests' empty folder) and user folders back in a drop guard however it ends, and checks "not scanned yet" only when no earlier test scanned; its scan counts compare only its own work. (The stand-in it remembers stays findable: the host has no way to forget a descriptor; its bundle path doesn't exist.) Test: none (test hygiene, as the issue says); the test passes
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: the VST3 test restores the host's folders in a drop guard (timing or test-upkeep change, no mutation can isolate it)

### 585. The installer test claiming list lines can't reach outside the folder never checks it (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-21, 0.36.39: the installer test puts the install folder inside a parent of its own (named for the run and the moment) beside a real `outside.txt`, which the damaged list names as `../outside.txt`, and checks it is still there after uninstalling. Test: `installer` crate, `tests::uninstalling_removes_only_what_was_installed` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation in the installer: `inside()` letting `..` through → `a_damaged_list_never_leaves_the_folder` fails (installer crate tests)

### 623. New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-21, 0.36.36: the tests that take finished effect builds take only their own instance's (`dsp::take_built_for`, test-only; other answers wait for their taker instead of being dropped), the #352 test waits `WAIT_DEADLINE`, the #343 test puts the shortcuts back in a drop guard, and the #353 test's comment says what it checks (no undo step). Test: none (test hygiene, as the issue says); the seven tests changed all pass
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: read: seven `take_built_for(uid, ..)` calls take only their own builds (timing or test-upkeep change, no mutation can isolate it)

### 751. #696's test never checks the run count goes back down, and reads a process-wide counter (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)
- **Fixed:** 2026-12-20, 0.36.31: `RunCount` also keeps a test-only count of the runs on its own thread (`RUNS_HERE`), which other tests' runs can't touch; the test reads it during the run (above where it was) and after (back where it was). Test: `converter::tests::issue696_699_a_run_copies_a_readable_picture_and_counts_itself` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the run's count guard forgotten (`std::mem::forget`) → the test fails

### 752. #745's cap check passes trivially if `decode_sound` takes its packet fallback (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)
- **Fixed:** 2026-12-20, 0.36.31: the #745 test asserts that `decode_sound` read the sound through `load_limited` (`DECODED` above 0) before its cap checks. Test: `movie::tests::issue745_decode_sound_stops_at_the_claimed_length`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: `decode_sound` sent to its packet fallback → the test fails

### 759. #430's test checks only the lanes, not the clip and automation places the fix also trims (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)
- **Fixed:** 2026-12-21, 0.36.32: the Multitrack keeps each frame's clip areas and open automation lanes (`multi_drag.clip_places`, `lane_places`, for tests and hit checks), and the #430 test, with the deleted track's lane open, checks in the deleting frame that neither the deleted row's clip area nor its lane is the next track's. Test: `issue430_a_deleted_row_leaves_the_frames_layout` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the clip-area removal, and separately the automation-lane removal, undone (`issue430_…` fails) → the test fails

### 760. #730's rewritten test no longer checks that the generic window and the selection follow the dragged effect (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)
- **Fixed:** 2026-12-21, 0.36.32: the #730 test puts the generic window on the third effect and checks after the mouse drag that it moved with its effect and that the dragged effect is the selected slot. Test: `issue730_the_drag_moves_the_open_window` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the generic window's move removed (`issue730_…` fails) → the test fails

### 761. The new trim-drag test lost #733's check that envelopes don't drift during an out-and-back trim (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)
- **Fixed:** 2026-12-21, 0.36.32: the trim-drag test gives both grouped clips a volume envelope and checks after the out-and-back drag that both starts are back at 2 s and both envelopes are as they were. Test: `issue738_trim_drags_keep_edits_made_during_them` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the left trim's envelope restore off (`issue738_…` fails) → the test fails

### 762. #732's replaced test no longer checks that idle frames with Preferences open save nothing (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 7)
- **Fixed:** 2026-12-21, 0.36.32: the #744 test also checks that idle frames with an unconfirmed Preferences edit save nothing, and ticks the snap popover's Clip ends with the mouse: the box stays, the file has it without Preferences' edit, and Cancel keeps it. Test: `issue744_a_header_drag_with_preferences_open_saves_the_confirmed_settings` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: a save on every Preferences frame (`issue744_…` fails) → the test fails

### 764. No test reaches `export_reads_its_target`'s disk-identity check (the rest of #753) (Low)

- **Found:** 2026-12-21, validation of the builder's cycle-2 fixes in a copy of main at `dd9f8b5c`
- **Fixed:** 0.36.50: the new test showed a real gap: `same_file` answers "different" for two different spellings before it looks at the disk (rule P2), so the export's own check never caught a hard link. `video::export_reads_its_target` now follows the write-guard rule of docs/PATHS-AND-RECENT.md: P2, then the disk identity (`library::file_id`) of the target and of its half-written file against the source video's (src/video.rs; the rule's text names this check now). Test: `issue409_an_export_over_its_source_is_refused` (src/video.rs) gained two cases, an output that is a hard link of the source and an output whose half-written name is a hard link of the source: both refused with the source untouched; every earlier check kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `f304581c`: mutation at the call site: the disk-identity checks removed from `export_reads_its_target` → `issue409_an_export_over_its_source_is_refused` fails

### 778. #749's and #593's tests can lose their builder answers to another thread's ChainCache, and #749's first phase depends on 200 calls within 500 ms (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the tests of #749 (0.36.29)
- **Fixed:** 0.36.49: the rebuild tests (#593, #749, #765) send their requests to an effect builder of their own thread (`dsp::use_own_builder`, test-only; `effect_builder()` returns it on that thread), so another thread's `ChainCache::take_built` can't take their answers; #749's first part is measured against a test-only limit of 60 s (`dsp::LOST_AFTER_TEST`, read through `lost_after()`), so a pause of the test's thread can't pass it. The tests now run beside an `AnswerThief` thread that takes and drops their instance's answers from the shared queue, and #749's 200-call loop holds a 600 ms pause; every earlier check kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `f304581c`: mutation: `use_own_builder` made a no-op → #749's and #765's rebuild tests fail (the answer-taking thread takes their answers); the shipped code is unchanged (test-only paths, read)

### 753. #409's test never checks the same file under another spelling (disk identity) (Low)

- **Found:** 2026-12-20, commit `cfddf46f` (medium `/code-review` of cbd949a1..54b7dbb7, cycle 1, part 4)
- **Fixed:** 2026-12-20, 0.36.31: the #409 test also exports onto the source under other spellings (a "." step; other letter case on Windows) and reads another output's half-written file under such a spelling, and checks the file being read (not only the source) is untouched. The `same_file` calls in `export_reads_its_target` can't be shown by a test: by rule P2 (docs/PATHS-AND-RECENT.md) `same_file` only says yes where `same_path` already does (a different normalized text, hard links included, is another file). Test: `video::tests::issue409_an_export_over_its_source_is_refused` (its checks kept)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `3f47dda1`: mutation at the call site: `export_reads_its_target` cut back to a plain text compare (`video == out || video == partial`) → `issue409_an_export_over_its_source_is_refused` fails; the hard-link half through #764 (proven the same day)

### 645. The full test run is near the 120 s limit and sometimes past it (Low)

- **Found:** 2026-12-13, 0.36.0 (timing the suite with `--report-time`)
- **Fixed:** 2026-12-13, 0.36.1: a profile of the test frames (timers around `App::ui`'s parts) found the cost in open tool windows, not in the editors: craft's window ran a window's whole contents up to three times a frame (two measuring runs), the Help list laid out all of its ~400 rows, and the converter looked for FFmpeg on disk twice a frame. Now a measuring run answers with the last real run's size (`cw::tool_window_with`), the Help list draws only the rows in view (`show_rows`), and the converter looks on disk once a second or after a change. An idle frame with Help, the Console and the converter open went from 17 to 6 ms; back to back on one machine, `every_command_on_odd_audio` went from 34-37 s to 24-29 s and `every_command_with_a_file_open` from 7-10 s to 5-6 s. The suite took 107 s afterwards: still near the limit when the machine is busy. Test: none (timings, measured)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `3f47dda1`, tests built beforehand: the full suite `cargo test -- --test-threads=1` ran 1,010 tests in 92.7 s, 94 s with cargo, under the 120 s limit

### 435. `--bench` takes the next option as its output name (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** the rest (#719), 0.36.58: `main` takes `--bench`'s output name from `parse_args`, which the test runs: see #719.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `check_args` and `main` both take `--bench`'s file only through `optional_value` (not an option). Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: `parse_args`'s --bench arm back to `args.next()` → the test fails

### 719. `--bench -V` takes the flag as the output name, and #435's test can't catch a revert (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** the rest, 0.36.58: main's option loop is now a pure `parse_args` (src/main.rs), which returns `Parsed` (the first `Action`: probe a plug-in, the MCP bridge, the craft theme, list commands, `Bench(output name)`, version, help, inspect a session; and the options of a normal start: screenshot, demo, multitrack, files, batch, steps, out). `main` only does what it returns. `--bench` takes the next word only through `optional_value`. Checked by hand: `--version`, `--inspect-session` with no file (error, exit 2), `--list-commands` and a `--screenshot --demo` start behave as before. Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file` also parses through `parse_args`: `--bench --demo` and `--bench -V` give no output name, `--bench b` gives b, options before an action are read, a normal start and a batch keep all their options, and the first action is the one run; its earlier checks kept.
- **Fixed:** 2026-12-16, 0.36.6: `optional_value` refuses any word starting with `-`, so `--bench -V` prints the version. Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file` (now with `-V`; it fails with the old check). Still open: main's option loop is not a pure `parse_args` yet, so a revert of the loop itself (to `args.next()`) is not caught
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutations: `parse_args` back to `args.next()`, and separately `optional_value` refusing only `--` → each fails the test

### 776. #440's relink race test can still check before the older import lands (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #440
- **Fixed:** 0.36.59: the older import is held (test-only `ImportQueue::start_after`, the real `start` with a gate before its decode) until the relink has landed, so it always comes last; the test then waits until two events for the file have been drained (test-only `ImportQueue::drained`, counted in `drain`) and the queue is empty. Test: `an_older_import_never_overwrites_a_newer_relink` (src/tests_rules.rs), its checks kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: `tick_imports`' path guard off → the new test fails 3 of 3; the old test with the guard off passed 5 of 5, so the old flaw was real

### 777. `take_built_for` allocates and makes the zero-allocation tests fail at random (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #623
- **Fixed:** 0.36.59: the answers stored for other tests (`KEPT`, #623) are gone, with their drain in the real `dsp::take_built`; `take_built_for` frees another instance's answer off the thread (`drop_later`/`drop_effect_later`), allocating nothing. Every test that takes builder answers uses a builder of its own thread (`use_own_builder`: item295, item310, #352, #592, #342, `live_automation_builds_nothing_on_the_audio_thread`, besides #593, #749, #765), so no other test's answer is in its queue. Test: `item295_rebuilt_list_effects_allocate_nothing` gained a case: another instance's answer waiting, taking this one's allocates nothing; its checks kept.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: 0.36.59's `dsp.rs` change reversed (answers kept in a shared store) → `item295_rebuilt_list_effects_allocate_nothing` fails (3 allocations)

### 780. The test-folder sweep keeps another run's folder whose name contains this run's process id (the rest of #466) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #466
- **Fixed:** 0.36.59: `prefs::sweep_test_folders_in` takes a folder as this run's only when one of its name's digit groups equals the process id (the id at the end or in the middle, as `ac-lib-<pid>-<name>`), not when the name contains it. Test: `issue466_left_test_folders_are_swept` gained a case: run 40000 sweeps `ac-rules-x-4000000001` and keeps `ac-rules-x-40000` and `ac-lib-40000-take`; its checks kept (its ids, 4000000001, can't be a Windows or Linux process id).
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutation: the sweep's own-run check back to `!name.contains(me)` → the test fails

### 737. 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it (Medium)

- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)
- **Fixed:** 0.36.56: the items left here get tests through their real call sites: #510 (the version probe on a decoder script), #536 (the effect's panel drawn), #562 and #619 (loading through `load_from`), #566 (the bench run with its measuring given), #604 (an undo step's file). The 0.36.15 round's tests for #536, #562, #566, #604 and #619 were never committed (that commit holds only the code side), which is why they still passed with their call sites undone; they are written again. Each now fails with the undo this item lists. Not done: #680, whose undo (`ARCH` -> "x86_64") can't be told apart on an x86_64 machine; it stays in its own item.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: the six items' tests through their call sites: each fails with its call site undone (#510, #536, #562, #566, #604, #619; #510's test still fails on Linux and macOS, see #795)

### 779. item181 sets AUDIOCRAFT_WRITE_GOLDEN, which the golden tests on other threads read (the rest of #467) (Low)

- **Found:** 2026-12-21, commit `71e10881` (medium `/code-review` of d888bf81..dd9f8b5c, cycle 2, part 7); the rest of #467
- **Fixed:** 0.36.59: `tests_dsp_golden::writes_golden` reads the variable and asks `writes_golden_with(value, name)`; `item181_golden_switch_names_its_file` gives the value there and sets no environment (no EnvGuard), so the golden tests on other threads always compare. No test sets AUDIOCRAFT_WRITE_GOLDEN now. Test: item181, with a list in any letter case and the unset case added.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: read check: `AUDIOCRAFT_WRITE_GOLDEN` is now only read (`writes_golden`); no test sets it, no EnvGuard or `set_var` touches it (the race itself can't be forced)

### 795. #510's test fails on Linux and macOS: its script dies of SIGPIPE at the cap (CI red) (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #510
- **Fixed:** 0.36.67: the Unix decoder script in `issue510_version_output_is_read_up_to_a_cap` (src/tests_review.rs) ignores SIGPIPE (`trap '' PIPE`, its failed writes' messages discarded) and so still exits 0 after the probe stops reading at the cap and closes the pipe, as cmd's script does on Windows; killed by SIGPIPE it was a failed run, and `probe_version` rightly answered None. `read_capped` keeps stopping at the cap (draining past it would undo the cap for a decoder that writes without end). The test's checks are unchanged: the answer is at most the cap and at least half of it.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer): GitHub's Linux tests job failed on `issue510_version_output_is_read_up_to_a_cap` at `1c9eeaaa` (run 50831819009) and passes with the fix at `31b5363a`

### 785. #767's test `a_close_during_a_hand_over_answers_no` races (Low)

- **Found:** 2026-12-21, commit `1c9eeaaa` (medium `/code-review` of 3f47dda1..1c9eeaaa by parts, the other review session); the rest of #767
- **Fixed:** 0.38.1: the test takes the closing flag's lock before it reads what was handed over, as `forget` does before `taken_after_close` in the app: the answering thread holds that lock from its "ok" until the files are sent, so they are there (read at once, the test could look before the send). The app's order was already right (src/instance.rs, test only).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `45aea0d7`: with a delay injected between the "ok" and `tx.send` in `serve_with` (instance.rs:~322): the test passes with its `drop(c.lock())`, and fails at :829 with that line removed or with the lock released before the send (#767's order undone)

### 808. Test switches kept per thread (OWN_BUILDER, BUILD_REFUSED_TEST, LOST_AFTER_TEST) don't reach #799's pool workers (Low)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #799
- **Fixed:** 0.38.2: the test switches (a test's own effect builder, a refused queue, the time an answer is waited for) go into each block's work for the pool (`dsp::TestSwitches`, `test_switches`, `set_test_switches`; `BlockCtx::tests`, set on the worker before it renders), so a test with several live tracks measures its own builder on every track (src/dsp.rs, src/session.rs; tests only). Test: `issue808_the_pools_workers_take_the_tests_switches` (16 tracks with a lane moving, the queue refused: every track's request on every block reaches the test's builder and is refused, 96 of 96).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: `set_test_switches(ctx.tests)` removed (session.rs:3249) fails `issue808_…` (1 refusal of 96)

### 819. Three cycle-1 fixes have parts no test checks: #787's caller, #782's clearing and Convert Preview's forget (Low)

- **Found:** 2026-12-22, validation and review of cycle 1 (fix run 0.38.1) (the review session) at `45aea0d7`; the rest of #787, #782, #784
- **Fixed:** 0.38.2: tests (no code change): `instance::tests::a_long_list_is_spawned_as_several_starts` (2,000 names through `open_in_new_starts_with` with a fake spawner: several starts, every file once), `issue819_converting_a_reimported_video_early_keeps_its_sound` (a video imported, its sound closed, imported again and converted before the new sound came: the sound arrives, once) and `issue819_converting_the_preview_asks_the_paused_frame_again` (src/tests_review.rs).
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: three mutations, each failing its test: groups skipped (instance.rs:622), `video_sound = None` removed (app.rs:2635), Convert Preview's `forget` removed (extras.rs:1212)

### 812. #804's test depends on timing, and its comment says 300 ms where the assert is 100 ms (Low)

- **Found:** 2026-12-22, validation of #796-#804 (the review session) at `6be3a6ef`; the rest of #804
- **Fixed:** 0.38.2: #804's test says what it checks: within 100 ms at the median after the first second, and within 200 ms where `CI` is set (GitHub sets it: a shared machine's load adds to every wait), still far from the 1.1 s it fell behind without the jumps (src/video.rs). A clock not tied to time was not done: the decoder's cost is real sleeps on its own thread and the stream blocks on its channel, so the test and the decoder would have to run in lockstep.
- **Verified:** 2026-12-22, separate check (the review session, not the fixer) in a copy of main at `83633c40`: by a read (a test-only change): the comment matches the assert (100 ms, 200 ms on CI)

### 825. #814's top-up of clip chains has no test (Low)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #814
- **Fixed:** 0.38.3: test (no code change): `issue814_the_interface_refills_the_sessions_chains_reserves` (src/tests_review.rs) now also gives clip 0 a Graphic EQ of its own, takes its live chain's reserve away and checks the next frame refills it.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: the clip-chain top-up removed from `ChainCache::top_up_reserves` (session.rs:2489) fails `issue814_the_interface_refills_the_sessions_chains_reserves` at tests_review.rs:10851 ((true,true,false) against (true,true,true))

### 826. #818's relink site has no test (Low)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #818
- **Fixed:** 0.38.3: test (no code change): `a_relink_reads_no_stamp_when_overviews_are_not_saved` (src/tests_rules.rs): a relink through `start_relink` with overview saving off takes no stamp. (The import and relink workers now share `imports::prepare`, cleanup item B4; the test covers the shared code.)
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: `true` instead of `saving` in `start_relink` (imports.rs:141) fails `a_relink_reads_no_stamp_when_overviews_are_not_saved` (2 stamps, 0 expected)

### 827. #817's test doesn't see the forward transforms land together (Low)

- **Found:** 2026-12-22, validation and review of cycle 2 (fix run 0.38.2) (the review session) at `83633c40`; the rest of #817
- **Fixed:** 0.38.3: test (no code change): `several_long_rooms_spread_their_work_over_the_calls` (src/tests.rs) also counts the forward transforms of each call on their own and asserts at most 4 in any call (one instance's share).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `37b959c8`: the forward transform put back at block fill (`slice_forward()` at the end of `slice_start`, fx2.rs:1572) fails the test at tests.rs:3417 ("at most 4 transforms in one call")

### 848. #843's holes and three flaky timing tests from 0.38.5 (Low)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Fixed:** 0.38.6: (3a) under `cfg(test)` the previous panic hook is wrapped, so `PASSED_ON` counts inside it (a hook not called fails the test). (5) an Engine test reaches the real exit: a block made late past the settle limit, then `Engine::shutdown()` waits for the workers (`settle_at_exit`) and no cache is left over. The pre-roll's failed-track count has a test. Flaky tests: #843's exit test and #832's give-up test hold past three settle limits (derived from it, #849); #832's dropped-cache test leaks its mix (`Box::leak`) instead of a 700 ms sleep and drop, so a starved worker never reads freed memory; #840's tiny-callback test holds 1 ms. Drop queue full: `dsp::drop_mix_later` gives the mix back, and `free` keeps it in `retired` (room reserved with the live cache) and sends it again on the next `free`; it is never freed in the callback (src/session.rs, src/dsp.rs). Tests: `issue848_a_full_drop_queue_keeps_the_mix_for_later` (a test switch makes the queue count as full), `issue848_the_engines_exit_waits_for_late_workers`, `issue848_a_track_failing_in_the_preroll_is_counted`, and the reworked #843 hook test.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: the outer hook's `before(info)` (session.rs:3826), `settle_at_exit` in `release_plugins` (engine.rs:262), the pre-roll failed count (engine.rs:656) and the full-drop-queue keep (session.rs:2596) each fail their test when undone; the three flaky tests and the two new timing tests passed 50 runs on a busy machine

### 843. Test holes and timing-fragile tests from 0.38.4 (Low)

- **Found:** 2026-12-23, validation and review of cycle 4 (fix run 0.38.4) (the review session) at `d0637bef`
- **Fixed:** 0.38.5: (1) `note_touch` counts on a worker rendering a track this moment (a test-only count around each render), whatever `pending` says; (2) the cycle-4 and cycle-5 pool tests check times as shares of the time workers are held (`HOLD_MS`, `hold_share`), never fixed milliseconds; (3) tests for the holes: a panic on another thread reaches the hook before (`PASSED_ON`), `set_source` keeps the old mix for late workers, a late pre-roll chunk is counted (in #830's test), and the output callback starts its clock before the lock (#839's callback test); (4) Apply Effects Rack refused by `push` for any reason says so ("nothing was applied"); (5) at exit `release_plugins` waits for late workers without a limit and says so in the console past a second (`settle_at_exit`), so plug-in chains end before their modules' exits (src/session.rs, src/engine.rs, src/rack.rs, src/app.rs). Tests: `issue843_other_threads_panics_reach_the_hook_before`, `issue843_a_refused_apply_says_why` (a test switch makes `push` refuse), `issue843_the_exit_waits_for_late_workers`, and the rewritten `issue830_replacing_the_source_keeps_the_old_mix_for_late_workers` (src/tests_review.rs).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: its rest, #848, proven; (3b) went with `set_source`'s removal

### 849. The full test suite takes 120-150 s, over the project's 120 s limit (Medium)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.5 (the review session) at `f8b3142e`
- **Fixed:** 0.38.6: `SETTLE_LIMIT`, `dsp::LOST_AFTER` and `app::REFUSALS_SAID_AFTER` are 150 ms under `cfg(test)` (1 s, 500 ms and 1 s in the app), and the tests that waited them out derive their waits from them. The every_command and odd-audio loops close what a command opened instead of building a new harness each time (`run_and_close`), and the clicking test settles only when something opened. item168 checks that the scripts run the licence generator and that it refuses an unlisted crate (it now checks every Cargo.lock crate is listed), instead of running it. The stress `_short` runs are shorter where the check keeps its meaning; #378, #133 and #391 wait less; cleanup-c5 E23 (b)-(d) replace fixed sleeps with the checks they stood for. Kept, so no test is weaker: `--test-threads=1`, #804's 3 s video run, the stress drift recording. Time of the full suite (`cargo test`, 1108 tests before, 1116 after): 121.5 s before, 88.8-89.8 s on a quiet machine (97 s with other programs using the processor) after.
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `98fc8ba1`: the full suite at 98fc8ba1 on a quiet machine: 1116 passed in 95.2 s (128.7 s while three validators compiled); `LOST_AFTER`, `SETTLE_LIMIT`, every_command's `run_and_close`, E23 (d) and #133's cut each still fail when their behaviour is undone. item168 now checks only the generator's source (#854)

### 854. Test holes from 0.38.6: #847's window, #840 on many cores, #848's exit test, item168 (Low)

- **Found:** 2026-12-23, validation and review of the fix run 0.38.6 (the review session) at `98fc8ba1`
- **Fixed:** 0.38.7: (1) #847's test renders a block after the workers finish and before `catch_up_owed`: silent, at the new place. (2) #840's tiny-callback test runs eight workers that render every track (`audio_claims(false)`), held 1 ms each: about 2 ms a chunk on any machine, past a 64-frame callback's 1.3 ms and within a chunk's own 5.3 ms; its doc says so. (3) #848's exit test checks the held time passed (90% of it) and that the mix the workers read is let go after `shutdown`. (4) the licence generator has a `--check-only LOCKFILE LICENCES` mode (the same check its full run makes after writing); item168 runs it on a small lock file with an unlisted crate and expects a failure naming it, after a list naming every crate passes (src/tests_review.rs, scripts/third-party-licenses.py).
- **Verified:** 2026-12-23, separate check (the review session, not the fixer) in a copy of main at `b85ec92e`: (1) the gate narrowed to `flush_owed && workers_busy()` (engine.rs:516) fails `issue847`; (2) the pre-roll chunk back on the callback's time (session.rs:2531) fails `issue840` (pool fixed at 8 workers); (3) an exit that gives up at the limit and leaks fails `issue848` ("170 ms of 450 ms"); (4) `sys.exit` turned into `print` in the generator fails item168

### 857. Untested guards from 0.38.7, and item168 needs Python (Low)

- **Found:** 2026-12-23, final validation and review of the fix run 0.38.7 (the review session) at `b85ec92e`
- **Fixed:** 1.0.2: the rest is #858's four parts (see #858).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `b2499dea`: the rest of #857 is proven with #858 (see there)

### 858. #857's test holes: item168 mistakes a broken generator for no Python, and three guards pass when undone (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.1 (the review session) at `27140790`
- **Fixed:** 1.0.2: (1) item168 decides that Python runs by `--version` (`python_runs`, shared with #857's test) and asserts the list naming every crate passes before the unlisted-crate check: a broken generator fails the test, not "skipped". (2) the room test fills `retired` to 10 short of capacity (`fill_retired(m, left)`), so a reserve of 8 no longer passes. (3) the growth test runs `top_up_reserves` and checks the console says "made room 1 time(s)" and the count starts again. (4) `Rest::park` counts its calls (`PARKS`, tests only); `issue858_an_idle_worker_parks_through_rest_park`: an idle one-worker pool parks through it within about 50 ms (src/tests_review.rs, src/session.rs).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `b2499dea`: all five parts fail on their mutation: (1) a generator that lists nothing or crashes fails tests_review.rs:1214; (2) `reserve(8)` (session.rs:2698) fails :12226; (3a) no console line (session.rs:2701) fails :12249; (3b) no `mem::take` (session.rs:2699) fails :12250; (4) a worker loop parking around `Rest::park` (session.rs:3641) fails :12208. Small holes left: #869

### 338. A save test failed once in a parallel run (Low)

- **Found:** 2026-12-08, branch `review/verify-older` (a `rebuild_check` run, which runs `cargo test` with several threads)
- **Fixed:** 1.0.2: likely cause found by reading: `edited_take` used `test_dir`, which keeps what is in the folder, and the folder's name ends in the process id, which Windows reuses: a folder left by an earlier run (killed, or failed before cleaning up) with the same id could hold `s.acsession` already, and "the session was not written" then fails though the save wrote nothing. `edited_take` and the four sesx tests that check a file is absent now start from an emptied folder (`fresh_test_dir`) (src/tests_app.rs). Test: `issue338_a_save_tests_folder_starts_empty`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `b2499dea`: with `edited_take` back on `test_dir` (tests_app.rs:28) the test fails at :9348; with `s.acsession` planted under the reused pid the old test fails at :9372 with the issue's exact message and passes with the fix. Two more save tests have the same weakness: #867

### 862. macOS: every start aborts since 1.0.2 (the Finder open-files handler replaces winit's app delegate) (High)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: winit's delegate stays the application's delegate. `finder::install` adds `application:openURLs:` to the class of the delegate winit set (`class_addMethod`, objc2's runtime; a class that already answers it keeps its own), after the event loop is made and before it runs, and sets that same delegate again so AppKit reads what it answers; the method hands the paths to the existing queue (`instance::system_opened`) and never panics (src/finder.rs). The event loop of AudioCraft's own on macOS stays: the method must be there before the launch hands its files over. `application:openFiles:` is not added: AppKit calls `openURLs` when the delegate answers it (macOS 10.13 and later).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: CI Build run 51534342546 passed in full: the start steps on macOS arm64 (screenshot 116,506 B) and macOS Intel (176,779 B) start the real app through the startup path. By read of winit 60d49bec: winit's delegate is set in `EventLoop::new` and kept; `install` only adds `application:openURLs:` with `class_addMethod`, so `ApplicationDelegate::get`'s kind check passes and nothing can panic at start. Whether AppKit calls the added method is left to #878

### 864. `issue859_a_track_eq_flick_is_one_undo_step` fails on Linux CI: the drag does not move the gain (Medium)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: the Track EQ's gain bar says what it is to accessibility (a slider named "EQ Gain", src/equi.rs), and the test finds it by that name (`find_slider`), not by a guess at a tall narrow shape (which found something else on Linux). Test: `issue859_a_track_eq_flick_is_one_undo_step`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: removing `widget_info` (equi.rs:484) panics "(the Track EQ gain bar)"; the Linux CI tests job of run 51534342546 ran the test ok (1143 passed, 0 failed)

### 866. The #748 test does not notice if the sweep stops calling `forget_earlier_runs_config` (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: the sweep's two steps are `prefs::sweep_old_test_folders_in(base, me)`, which the once-per-run sweep calls; #748's test runs it, not the helper alone. Test: `issue748_an_earlier_runs_settings_folder_with_this_id_is_emptied`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: commenting out `forget_earlier_runs_config` in `sweep_old_test_folders_in` (prefs.rs:649) fails the #748 test at tests_review.rs:2264

### 867. Two more save tests fail with a leftover folder from a reused process id (like #338) (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: `test_dir` empties its folder the first time a run asks for it (later calls in the run keep what the run put there), so every test folder named by a reused process id starts empty, the two save tests among them (src/tests_app.rs). Test: `issue867_a_test_folder_starts_empty_in_each_run`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: leftovers planted under the suspended test exe's pid: both save tests pass on the fixed binary; with the emptying in `test_dir` taken out (tests_app.rs:68) both fail (:8855, :8926) and so does issue867 (:9191)

### 876. Test holes after 1.0.3: the park test misses a worker that bypasses `Rest::park`; #748's second assertion has no diagnostics (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.3 (the review session) at `653a1d1a`
- **Fixed:** 1.0.4: (1) parks are counted inside `Rest::park` again, but per pool: in tests the worker's `Rest` carries the pool's counter (`Rest::parks`, an `Arc` cloned from the pool when the worker starts); the closure the loop hands to `park` counts nothing (src/session.rs). (2) the #748 test's second pick assertion carries the same state as the first (one `state` closure for both). Test: `issue858_an_idle_worker_parks_through_rest_park`.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `479dcba2`: issue858 fails at tests_review.rs:12170 with any of: the `fetch_add` in `Rest::park` removed, the worker parking itself instead of through `Rest::park`, or `rest.parks = Some(...)` removed; the diagnostic at :5107 by read

### 869. Test holes: process-wide counters can make three tests pass on their own; item168 fails on Python 2 (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.4: the rest is #876 (the park counted inside `Rest::park`, per pool).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `479dcba2`: the rest (per-pool park counter) is proven with #876; issue339 (lights) and issue869 (Python 3.6+) pass

### 877. The #875 and #624 tests pass for the wrong reason (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.3 (the review session) at `653a1d1a`
- **Fixed:** 1.0.4: (1) the start's files are `app::start_files(given)`: the given ones, then those the system queued before the window existed, each once, and whether there are none, worked out after the queue (src/app.rs); `issue875_files_handed_over_before_the_window_count_as_given` tests it directly (empty argv and a queued path: files, so the last session stays closed). Not done from the plan: the Harness check without a screenshot: under `cfg(test)` an `App::new` without one would register file associations on the machine running the tests (`assoc::register_current`). (2) issue624's test builds the window, runs a frame, then hands the file over, so only the frame's drain can open it.
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `479dcba2`: (1) as #875 (the test calls `start_files` directly, no screenshot loophole); (2) deleting the drain at layout.rs:580 fails issue624's test at tests_app.rs:8476

### 878. macOS: Finder's open-files method may never be called; a terminal start may open a file twice (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.3 (the review session) at `653a1d1a`
- **Fixed:** 1.0.4: `finder::install` sets the delegate to none, then winit's again, after adding `application:openURLs:` (AppKit reads what a delegate answers when it is set); `start_files` opens each path once (a path given on the command line that AppKit hands over too); the method writes the paths to the file `AUDIOCRAFT_OPENED_TO` names (`instance::write_opened`). CI's macOS jobs get a step that builds a minimal bundle, sends `open -a` with a WAV and reports whether the paths arrived; it runs with `continue-on-error`, so it can never fail the build until the event is proven (src/finder.rs, src/instance.rs, src/app.rs, .github/workflows/build.yml). Tests: `issue878_the_opened_paths_are_written_where_ci_asks`, `issue875_files_handed_over_before_the_window_count_as_given` (the same path once).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `479dcba2`: removing `if !files.contains(&f)` (app.rs:6163) fails issue875's test at :12526 (song.wav twice); CI Build run for 479dcba2: the open-files step on macOS arm64 and Intel reported "received: .../tests/fixtures/s16.wav", so AppKit calls the added method; `setDelegate(None)` then `Some` by read

### 1038. The test for waiting edits that change another effect uses no effect (Low)

- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Fixed:** 2027-01-01, 1.8.3: the table test of #1031 has rows for effect slots, lanes, `to_track`, `output`, `send_to` and keyframes. Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: `issue1022_a_waiting_number_never_means_another` fails with any one of slot, to_track, output, send_to, clip, track left out (6 parts).

### 939. The #911 test times blocks and can fail on a busy machine (Low)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: the test counts the processor time of its own thread (the middle of several blocks), not the clock on the wall. Test: `tests_fxcraft::issue911_a_room_is_ready_before_it_plays`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_fxcraft::issue911_...: fails with a new room set into the playing one (8.9 M cycles, limit 5.3 M) and with a new processor not settled (5 of 5). pinned to one core with 8 busy loops on that core: 6 of 6 passed.

### 950. Some track group checks cannot fail (Low)

- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Fixed:** 2026-12-30, 1.7.2: the test clicks along the header's lower edge, reads the file back through a copy of 1.1.0's track fields and compares every one, and records a take onto the folded track. Test: `tests_groups::folded_rows_take_no_clicks_hits_or_picks`, `tests_groups::session_files_keep_groups_and_older_ones_open`, `tests_groups::existing_track_features_keep_working_with_groups`
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: folded_rows_... (clips of a folded track hit), session_files_... (a track field saved under another name), existing_track_features_... (no take on a folded track).

### 959. The #948 test does not cover Insert Files (Low)

- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Fixed:** 2026-12-30, 1.7.3: Insert Files is run through its command, with the files picked in the dialog (`sysui::PICKED` answers it in tests). Test: `tests_groups::issue959_insert_files_skips_the_tracks_off_screen`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: issue959_.

### 964. Parts of the #957 and #958 fixes have no test that fails without them (Low)

- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Fixed:** 2026-12-31, 1.7.4: the missing tests: Run Script on F5 held down, the key let go over another window, an offline file dropped, and a session opened with a slow and a fast file. Test: `tests_script_window::issue964_another_key_held_is_one_press`, `issue964_a_key_let_go_elsewhere_is_let_go`, `tests_groups::issue964_a_sessions_files_are_in_their_order`, `issue960_an_offline_file_put_into_the_session`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_script_window::issue964_another_key_held_..., issue964_a_key_let_go_..., tests_groups::issue960_..., issue964_a_sessions_files_.... the script-window tests: the repeat flag, the clearing on focus loss.

### 968. `issue823_the_engine_counts_late_blocks` can fail on a busy computer (Low)

- **Found:** 2026-12-31, the fix run 1.7.4 (the fixer): failed once in a full run with two test programs beside each other, then not in 40 runs
- **Fixed:** 2026-12-31, 1.7.4: the test plays blocks until one is late (at most 400), instead of exactly four. Test: `tests_review::issue823_the_engine_counts_late_blocks`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: tests_review::issue823_the_engine_counts_...: fails with the count off. pinned to one core with 8 busy loops: 10 of 10 passed (slowest 44 s). It still needs a worker to wake within 400 blocks.

### 1012. The stress test drives an arbitrary 12 controls of each effect window and never counts Mix (Low)

- **Found:** 2027-01-01, by the builder while comparing `--stress` of 1.7.9 and 1.8.0; in 1.7.9 and before too
- **Fixed:** 2027-01-01, 1.8.1: the stress test uses every control of each effect window, from the top down, each on the effect as it comes, scrolls hidden ones into view, compares the whole slot with its mix and its switch, and names each control that changes nothing. Test: `stress::tests::issue1012_every_control_of_an_effect_window_is_used`.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: stress::tests::issue1012_... (3 parts: first 12 only, no scrolling, the effect without its mix); part_c_short fails with the last too. all 74 windows run here: 228 controls, 228 change, stick, undo and redo.

### 1020. The build check says OK when one of CraftLibs' patched copies or forks is missing from Cargo.toml (Low)

- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Fixed:** 2027-01-01, 1.8.2: #1024 did the rest.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: check-build-files.py in a copy: a copy's line, a fork's line, another winit revision, config.toml's revision, a copy's and a fork's line of craftui-compare, an unreadable list, the issue's own failure: each reported. the script before 1.8.1 says OK to most.

### 1024. The build check says OK when Cargo.lock does not use CraftLibs' forks and patched copies (Low)

- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Fixed:** 2027-01-01, 1.8.2: the check reads Cargo.lock too: every package CraftLibs has a copy or a fork of must come from that copy or that fork's revision, and a copy listed as not used is named; for tools/craftui-compare the same, whose lock file was out of date and is renewed. Proven with the old lock file: 16 wrong packages listed, and OK with the new one.
- **Verified:** 2027-01-01, separate check (the review session, not the fixer) in a copy of main at `d75881b24`: undone at its call site its test fails, with it it passes: the same: skrifa from crates.io in Cargo.lock (also with the copy listed unused, and with CRLF), egui at another revision, craftui-compare's old lock (16 problems). 1.8.1's script says OK to each.

## Build and release (32: 12 Medium, 20 Low)

### 160. Uninstall probably leaves the AudioCraft folder (cmd quoting; to confirm) (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Was:** Fixed in part, see #314 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the finishing shell gets its exact command line (`raw_arg`). Test: `installer` test `uninstalling_removes_only_what_was_installed`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 161. `--dir` installs uninstall the wrong folder; uninstall deletes user files (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Was:** Fixed in part, see #313 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the installer writes a list of what it installed; uninstall removes only that and the folder only when empty; the uninstall entry names the folder, and without --dir the uninstaller's own folder is used. Test: `installer` test `uninstalling_removes_only_what_was_installed`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 166. The Windows installer script can pack an old AudioCraft (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the script takes the release from CARGO_TARGET_DIR when set and checks the FFmpeg hash before packing. Test: none (script)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 168. Packages ship without third-party licence notices (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `scripts/third-party-licenses.py` writes THIRD-PARTY-LICENSES.txt (every crate in Cargo.lock with its licence and texts, the vendored notices, the standard MIT and Apache texts); every package script copies it. Test: `tests_review::item168_packages_carry_every_crates_licence`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 179. The AppImage tools have no recorded source, hash or full licence (Medium)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `tools/appimage/SOURCE.md` records where the tools come from, their SHA-256 and the runtime's parts and licences (libfuse LGPL 2.1 and others); `build-appimage.sh` checks `SHA256SUMS` first and puts the list in the AppImage; README corrected. Test: `tests_review::item179_the_appimage_tools_are_checked`
- **Verified:** 2026-12-07, commit `daa8dfc6` (fifth fix batch, 0.23.13-0.25.3)

### 569. Uninstalling leaves uninstall.exe and the folder behind if the closing message stays open over 2 s (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `uninstall` no longer starts the finishing shell; `main` calls `finish_uninstall` only after the closing message is answered (or at once with --quiet), so the shell's wait starts as the uninstaller closes. Test: By reading (a Windows process race): the spawn now follows the message box in `main`
- **Verified:** 2026-12-12: code review: `finish_uninstall` is called only after the closing message (`installer/src/main.rs:785`, `:793`), and `uninstall` no longer starts the shell

### 570. Every build reruns the build script, even with nothing changed (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `build.rs` emits `rerun-if-changed` only for the ffmpeg files that exist, plus the `vendor/ffmpeg/bin` folder (or `vendor/ffmpeg`) so an added binary still reruns it, and `build.rs` itself. Test: checked 2026-12-11: a second `cargo build -v` reports `Fresh audiocraft`
- **Verified:** 2026-12-12: two `cargo test --no-run -v` in a row both report `Fresh audiocraft`

### 571. Install fails when a path has a typographic apostrophe (O’Brien) (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `ps_quote` doubles U+2018-U+201B as well as `'`, as PowerShell reads each doubled quote back as one. Test: `issue571_typographic_quotes_stay_inside_the_literal` (installer)
- **Verified:** 2026-12-12: mutation: `ps_quote` doubles only `'` → `issue571_typographic_quotes_stay_inside_the_literal` fails (installer)

### 572. With OneDrive backing up the Desktop, the desktop shortcut is never seen (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `desktop_link` and `start_menu_link` ask Windows for the folders (`SHGetKnownFolderPath` with FOLDERID_Desktop and FOLDERID_Programs; the old environment paths only if that fails), so a OneDrive Desktop is used for the shortcut, the update check and uninstall. Test: `issue572_the_desktop_is_the_folder_windows_names` (installer; the folder Windows names, not a OneDrive setup)
- **Verified:** 2026-12-12: code review: `desktop_link` and `start_menu_link` ask `known_folder` (FOLDERID_Desktop, FOLDERID_Programs) first (`installer/src/main.rs:96`-`:112`); on a computer whose Desktop is not in OneDrive both ways give the same folder, so a mutation is not caught here

### 573. Choosing another folder installs AudioCraft's files loose into it, replacing and later deleting files there (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: After No, the picked folder goes through `install_folder_in`: an `AudioCraft` folder inside it unless it is empty, already named AudioCraft or holds an audiocraft.exe. Test: `issue573_a_picked_folder_keeps_its_own_files` (installer)
- **Verified:** 2026-12-12: mutation: the picked folder always used as it is → `issue573_a_picked_folder_keeps_its_own_files` fails (installer)

### 574. With non-ASCII letters in the install path, an update isn't recognised (to confirm) (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: On Windows `installed` reads InstallLocation and DisplayVersion with `RegGetValueW` (`reg_text`, UTF-16) instead of decoding `reg query` output. Test: By reading; not confirmed on a profile with non-ASCII letters
- **Verified:** 2026-12-12: code review: `installed` reads InstallLocation and DisplayVersion with `reg_text` (`RegGetValueW`, UTF-16; `installer/src/main.rs:202`-`:227`); not tried on a profile with non-ASCII letters

### 575. Uninstalling while AudioCraft runs says it was removed but leaves a broken copy (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-11, commit `614d5152`: `uninstall` first runs `closed_for_uninstall` (the `in_use` check) and removes nothing while AudioCraft runs; `main` asks to close it first; `remove_installed` returns the listed files that stayed, and `main` names them instead of saying it was removed. Test: `issue575_a_running_audiocraft_stops_the_uninstall` (installer)
- **Verified:** 2026-12-12: mutation: `closed_for_uninstall` always Ok → `issue575_a_running_audiocraft_stops_the_uninstall` fails (installer)

### 167. An unreadable payload file is packed empty (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the installer's build stops with the path when a payload file can't be read, and when the payload has no audiocraft.exe. Test: none (a build script; the installer's tests build it)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 169. The Linux cross build fails on a clean machine (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-07, commit `6557d8fc`: `alsa_functions` reads `vendor/crates/alsa-sys*/src/generated.rs` (never the cargo registry, nothing outside the folder), and the zigbuild call is `--offline`. Test: checked by hand: with `CARGO_HOME` at an empty folder it finds 1422 functions
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 180. `build.rs` can keep a stale FFmpeg (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: `build.rs` reruns for both FFmpeg names and copies when the bytes differ, not only the size (`src/buildcopy.rs`, shared with the tests). Test: `tests_review::item180_same_size_other_bytes_is_copied`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 200. The fix batch did not raise the version or add a CHANGELOG entry (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Fixed:** 2026-12-05, commit `8617e7b0`: every fix round since raises PATCH with a CHANGELOG entry (0.23.2 to 0.23.11). Test: none (process)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 313. Uninstall list can reach outside the install folder (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the uninstaller accepts only list lines made of plain names inside the folder (`inside`). Test: `installer: tests::a_damaged_list_never_leaves_the_folder`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 314. A `--dir` with a trailing backslash cannot be uninstalled (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the stored uninstall command quotes the folder as Windows reads it back (`arg_quote` doubles trailing backslashes). Test: `installer: tests::the_stored_folder_reads_back`
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 437. The installer opens AudioCraft on a relative file path that no longer points anywhere (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-12, commit `614d5152`: The file handed to AudioCraft is made absolute (`absolute_arg`) before AudioCraft starts in its own folder. Test: `issue437_a_relative_file_is_made_absolute` (installer)
- **Verified:** 2026-12-12: mutation: the argument left relative → `issue437_a_relative_file_is_made_absolute` fails (installer)

### 438. Uninstalling one copy removes another copy's Settings > Apps entry (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-12, commit `614d5152`: `uninstall` deletes the Settings entry only when its InstallLocation names the folder (`owns_entry`, read with `registered_dir`); a --dir install beside a registered copy writes no entry and no shortcuts (`install(.., own_entry)`) and says which copy keeps them.. Test: `issue438_uninstall_touches_only_its_own_copy` (installer)
- **Verified:** 2026-12-12: mutation: `owns_entry` always true → `issue438_uninstall_touches_only_its_own_copy` fails ("the first copy's entry stays"; installer)

### 439. Uninstall removes nothing when audiocraft.exe is already gone, and says it did (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-12, commit `614d5152`: `uninstall` decides from `is_installed_copy` (audiocraft.exe or the installed-files list), so the listed files, uninstall.exe and the folder still go when the program itself is gone; an uninstall without --dir finds its folder the same way. Test: `issue438_uninstall_touches_only_its_own_copy` (installer)
- **Verified:** 2026-12-12: mutation: `is_installed_copy` looks only for audiocraft.exe → `issue438_uninstall_touches_only_its_own_copy` fails ("the list says it is a copy"; installer)

### 580. Uninstalling a --dir copy deletes the default copy's shortcuts (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: A shortcut is removed only when its target (read with `shortcut_target`) is inside the folder, or its target can't be read and the folder is the registered copy (`removes_shortcut`). Test: `issue438_uninstall_touches_only_its_own_copy` (installer)
- **Verified:** 2026-12-12: mutation: `removes_shortcut` always true → `issue438_uninstall_touches_only_its_own_copy` fails ("the first copy's shortcut stays"; installer)

### 581. A failed Start menu shortcut leaves an installed copy with no Settings entry (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: A Start menu or desktop shortcut that can't be made is a warning shown after the install; the Settings entry is written regardless. Test: By reading (the registry is not touched by tests): `install` returns the warnings
- **Verified:** 2026-12-12: code review: a shortcut that can't be made is pushed to `warnings` and the Settings entry is still written (`installer/src/main.rs:433`-`:466`); `main` shows the warnings

### 586. A --dir folder name with %…% is expanded by cmd in the uninstall line (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: The finishing step runs in PowerShell (`finish_script`): it waits for the uninstaller's process (`Wait-Process -Id`), and the paths are `ps_quote` literals, so `%TEMP%` in a folder name stays as written; the folder goes only when empty. Test: `issue586_the_finishing_step_takes_the_folder_literally` (installer)
- **Verified:** 2026-12-12: mutation: the folder in plain double quotes in `finish_script` → `issue586_the_finishing_step_takes_the_folder_literally` fails (installer)


### 577. check-case.py can't find a case mismatch on Windows (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, 0.32.13: `exact` makes the path absolute as written (no `resolve()`), and the Linux CI test job runs the script. Test: `exact('SRC/MAIN.RS')` is false on Windows, `src/main.rs` true; the script prints OK
- **Verified:** 2026-12-16: run: `python scripts/check-case.py` prints OK; code review of `exact` (the path as written, no `resolve()`)

### 582. check-build-files.py checks only the first part of each path the code reads (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The check keeps each read path whole and honours the `!` exclusions (the bundled FFmpeg is named as fetched on its own). Test: an unlisted `tests/midi` read added by hand is reported, then removed
- **Verified:** 2026-12-16: code review: the check keeps each read path whole and honours the `!` exclusions; `python scripts/check-build-files.py` prints OK

### 588. compare-bench.py crashes on `--names` with fewer than two names (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `--names` needs two names that aren't options; otherwise the usage is printed. Test: run with one name: the usage, no traceback
- **Verified:** 2026-12-16: run: `python scripts/compare-bench.py --names onlyone` prints the usage, no traceback

### 718. check-build-files.py calls a folder unlisted when an entry's base is the folder itself (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-17, 0.36.8: `is_listed` counts a folder when an entry's base is the folder itself. Test: the script prints OK
- **Verified:** 2026-12-17: code review of `scripts/check-build-files.py` and a run (OK)

### 444. The packaging check doesn't look at the Python build scripts (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-21, 0.36.38: its rest (#717) is done: the check reads path-part chains in the Python scripts. Test: as #717
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The check scans `scripts/*.py` as well as `scripts/*.sh`. Test: `python scripts/check-build-files.py` prints OK
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: its rest #717 proven the same day

### 715. An update leaves the folders of removed files behind (empty vendor\ffmpeg) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-21, 0.36.38: after an update removes the files the new version no longer ships, it removes the folders they left empty (deepest first, inside the install folder only; a folder still holding anything stays). Test: `installer` crate, `tests::an_update_removes_the_folders_it_empties` (an update from a version with `vendor/ffmpeg/bin/ffmpeg.exe` leaves no vendor folder; a folder with the person's file stays)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation in the installer: the emptied folders never removed → `an_update_removes_the_folders_it_empties` fails (installer crate tests)

### 717. check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-21, 0.36.38: check-build-files.py also follows path-part chains in the scripts (`APP / "docs" / "x"`, `os.path.join(APP, "docs", "x")`), `.join("tools/...")` (and installer, packaging, docs, tests) paths in the Rust code, and tools/ and installer/ paths in the scripts; build output (`target`, paths outside the project) is skipped. (A stale untracked `installer/target` cargo cache, build output in the project folder, was removed.) Test: a scratch script reading `APP / "notlisted-717" / "f"` with that folder present makes the check exit 1 (then removed)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: run: an unlisted path a scratch script builds from parts (`APP / "x" / "f"`) is named by check-build-files.py; the real tree prints OK

### 726. The packaging scripts still write packages into the project's dist/ folder (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))
- **Fixed:** 0.36.62: every packaging script writes its package under `target/dist/` (the only folder that may hold build output): build-windows-installer.py (`target/dist/windows`), build-linux-cross.py (`target/dist/linux`), build-linux.sh, build-appimage.sh and build-macos.sh; the CI uploads, README's tables and build-files.txt follow.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: read check: every packaging script writes under `target/dist`; CI's upload paths and the README follow; no other `dist/` path is left (the scripts were not run)
## CI (11: 1 High, 3 Medium, 7 Low)

### 159. Published release downloads are replaced by builds of later code (High)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the build workflow runs the tests and the release needs them as well as every build. Test: none (workflow)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: the release job runs only when every build succeeded and never touches a version already released; tests do not run in CI yet (item 4). Test: none (workflow)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 305. The fix-list issue no longer updates (Medium)

- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the issue step sets `GH_REPO: ${{ github.repository }}`. Test: the next push's run log
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 433. A push while a release publishes can leave that release missing downloads for good (Medium)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-12, commit `614d5152`: The workflow-wide `concurrency` is gone: each build and test job (and matrix leg) has its own group per branch with `cancel-in-progress: true`, while the FFmpeg mirror and the release jobs have groups with `cancel-in-progress: false`; a release found missing downloads is filled in from the same commit's builds only (another commit's fail the job with the list). Test: By reading (CI): `.github/workflows/build.yml`; the release step passes `bash -n`
- **Verified:** 2026-12-12: code review of `.github/workflows/build.yml`: no workflow-wide `concurrency`; build and test jobs cancel per branch, the FFmpeg mirror and the release never (`cancel-in-progress: false`), and a release missing downloads is completed only from its own commit's builds

### 578. Running the Build workflow by hand on any branch publishes a release (Medium)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: The release job's `if` adds `github.ref == 'refs/heads/main'`. Test: By reading (CI): `.github/workflows/build.yml`
- **Verified:** 2026-12-12: code review: the release job's `if` is `success() && github.ref == 'refs/heads/main'` (`.github/workflows/build.yml:218`)

### 175. A clippy that cannot build reports an all-clear (Low)

- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: the clippy step keeps its exit status; `review-report.py` says "clippy did not run" when cargo ended without `build-finished` (or failed with no compiler message), the job fails after uploading the report, and the issue is still updated. Test: checked by hand: an empty clippy.json gives "clippy did not run", a clean one "0 lint findings"
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)


### 445. The fix-list issue can link to an ISSUES file that main doesn't have (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The report links ISSUES(N).md and FIXED.md at `$GITHUB_SHA`, the commit it was made from. Test: by reading (CI script)
- **Verified:** 2026-12-16: code review: `.github/review-report.py` links the issues list and FIXED.md at `GITHUB_SHA`

### 579. Every branch deletion shows a failed Review run (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `publish-report` is skipped on a `delete` event. Test: by reading (workflow)
- **Verified:** 2026-12-16: code review: `review.yml`'s jobs other than the closing one have `if: github.event_name != 'delete'`

### 584. A clippy run stopped by an error in vendor/ is reported as run with 0 errors (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, 0.32.13: A failed clippy build counts as run only when one of its errors is in the project's own code. Test: the report script fed a vendor-only error says it did not run, an own-code error that it ran
- **Verified:** 2026-12-16: code review: `.github/review-report.py` counts a failed clippy build as run only when an error is in the project's own code (`own_errors > 0`), vendor paths skipped

### 583. The cut fix list points to an artifact that holds the same cut list (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 0.36.55: `.github/review-report.py` takes a third argument, a file it writes the whole uncut list to; the Review workflow passes `review-report-full.md` and uploads it with `review-report.md` as the `review-report` artifact, and the cut note names that file. In the cut list a lint's heading is added only together with an item under it that fits, so no empty sections are left after the cut.
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `f304581c`: `.github/review-report.py` run on 2,000 made-up lints: the new script writes all 2,000 to the full list and leaves no empty heading in the cut list; the old one left 3 empty headings and had no full list

### 589. The test suite runs only on Linux in CI, while most users install the Windows build (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 0.36.62: a `tests-windows` job (windows-latest) runs `cargo test --offline --locked -- --test-threads=1`, and the release now needs it besides the Linux tests (.github/workflows/build.yml).
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: CI: `build.yml` has a `tests-windows` job that the release needs; in run 50831819009 at `1c9eeaaa` it passed (1020 passed, 0 failed)

### 865. The Linux CI start step needs libxkbcommon-x11-0 (Low)

- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Fixed:** 1.0.3: the Linux start step installs libxkbcommon-x11-0 and every other Debian package the app's own check names for an X11 window (libx11-6, libxcursor1, libxrandr2, libxi6, libxkbcommon0, libegl1). Test: `issue865_the_linux_start_step_installs_what_the_app_checks` (reads the check's table in src/main.rs and the step in build.yml).
- **Verified:** 2026-12-24, separate check (the review session, not the fixer) in a copy of main at `653a1d1a`: removing `libxkbcommon-x11-0` (or `libxkbcommon0`) from build.yml:102 fails the test at tests_review.rs:12566; the Linux xvfb start step passed on CI (screenshot 165,071 B)

## Code quality (21: 21 Low)

### 12. Clippy findings (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the clippy fix list is worked through: `cargo clippy --all-targets` reports no warnings on Windows or Linux. Test: clippy in CI
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 190. `even_out`'s doc comment moved onto `REC_CHUNK` (Low)

- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Was:** Fixed in part, see #316 (that one is fixed too)
- **Fixed:** 2026-12-05, commit `8617e7b0`: the doc comment is back above `even_out`. Test: none needed
- **Note:** 2026-12-07 13:03 UTC: the comment went missing again: item 302's fix put `cut_lead` between it and `even_out` (#316).
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 301. Doc comments moved onto the wrong items (Low)

- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)
- **Fixed:** 2026-12-06, commit `daa8dfc6`: each doc comment is back on its own item (`without`, `safe_out`, `relative`, `resolve`, `PluginProc`, `AutoPitch`, `spectral::apply`, `auto_heal`, `mcp_call`, `describe_call`); the stray lines above `note_changes` and `shutdown` are gone. Test: none (a read of the listed places)
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

### 316. `even_out`'s doc comment is on `cut_lead` again (item 302's fix) (Low)

- **Found:** 2026-12-07, branch `review/verify-low` (verifying item 190)
- **Fixed:** 2026-12-07, commit `6557d8fc`: the doc line is back above `pub fn even_out`; `cut_lead` keeps only its own. Test: none (comment only; read)
- **Verified:** 2026-12-07, commit `1f49d571` (verification round)

### 567. `icon::png(0)` panics (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-12, commit `614d5152`: `icon::png` makes a size of 0 one pixel. Test: `issue567_an_icon_of_size_0_does_not_panic`
- **Verified:** 2026-12-12: mutation: no minimum size → `issue567_an_icon_of_size_0_does_not_panic` fails (panic: chunk size must be non-zero)


### 333. The snap-target panel is an egui popup (kept on purpose) (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-13, 0.34.0 (CraftLibs task 2): The snap targets are a craft `Popover` hung from their arrow; a press outside closes it and still reaches the tool buttons. Test: `tests_app` snap-panel test (it opens, ticks and closes it with the tool buttons answering)
- **Verified:** 2026-12-16: code review: the snap targets are a craft `Popover` (`ui_multi.rs`), opened by their arrow; checked by screenshot in 0.34.0

### 334. egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-13, 0.34.0 (CraftLibs task 2): Preferences, Help, Relink Media, the Rack effect windows and the Track EQ are craft-ui's own window (`craft_ui_panels::dialog::Dialog` through `cw::tool_window`). Test: their app tests (Preferences' Escape rules #451 and #616, Relink, Help, the Rack windows) pass on it
- **Verified:** 2026-12-16: code review: Preferences, Help, Relink Media, the Rack effect windows and the Track EQ go through `cw::tool_window` (craft-ui's `Dialog`); checked by screenshot in 0.34.0 and 0.36.1

### 357. Doc comments sit on the wrong items in audio.rs and mcp.rs (Low)

- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)
- **Fixed:** 2026-12-13, 0.32.12: Each comment is above its own item: `set_rack`, `widest`, `ChainCache::flush`, `proc_for`, `clip_ref`, `is_edit`, `add_bext`; the repeated "(REVIEW item 46)" is gone. Test: by reading (comments)
- **Verified:** 2026-12-16: code review: the doc comments sit on their own items (spot-checked `add_bext`, `set_rack`, `is_edit`)

### 366. Test helpers' doc comments still say 5 s (Low)

- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Fixed:** 2026-12-13, 0.32.12: The helpers' comments say `WAIT_DEADLINE`; `wait_for`'s old line is gone. Test: by reading (comments)
- **Verified:** 2026-12-16: code review: the test helpers' comments say `WAIT_DEADLINE`

### 443. build-macos.sh names a workflow that doesn't exist (Low)

- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Fixed:** 2026-12-13, 0.32.12: The comment names the macOS jobs in build.yml. Test: by reading (a comment)
- **Verified:** 2026-12-16: code review: build-macos.sh names the macOS jobs in `.github/workflows/build.yml`

### 568. The Lucide SVG reader misreads exponents and compact arc flags (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** 2026-12-13, 0.32.13: The scanner reads exponents, and in an arc the two flags as single digits. Test: `issue568_icon_paths_read_exponents_and_compact_arc_flags` (both parts fail when undone)
- **Verified:** 2026-12-16: mutation: the scanner without exponents → `issue568_icon_paths_read_exponents_and_compact_arc_flags` fails

### 587. main.rs: a doc comment on the wrong item, a stray allow, and --help missing options (Low)

- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Fixed:** 2026-12-13, 0.32.12: The icon comment is on `app_icon`, the stray `allow(unused_mut)` is gone, and --help lists `--pitch`, `--selshot`, `--workspace` and `--probe-plugin`. Test: by reading (docs)
- **Verified:** 2026-12-16: code review: the icon comment is on `app_icon`, and --help lists `--pitch`, `--selshot`, `--workspace` and `--probe-plugin`

### 598. The `Snapshot` doc comment doesn't mention the session identity (Low)

- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Fixed:** 2026-12-13, 0.32.13: The doc comment names the session `uid` and why it is there. Test: by reading (a comment)
- **Verified:** 2026-12-16: code review: the `Snapshot` doc comment names the session `uid` and why

### 708. `__shut` in `rack_windows` is never set any more (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects)
- **Fixed:** 2026-12-16, 0.36.6: the dead `__shut` and its check are gone from `rack_windows`. Test: none (dead code)
- **Verified:** 2026-12-16: code review: no `__shut` is left in rack.rs; the window closes through `tool_window`'s `open`

### 720. `--help` says --probe-plugin is used by the plug-in scan (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.6: --help says `--probe-plugin` is a diagnostic to run by hand. Test: none (a read)
- **Verified:** 2026-12-16: code review: the help line in main.rs

### 725. `#[cfg(test)]` is written twice on `mod tests;` (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)
- **Fixed:** 2026-12-16, 0.36.6: one `#[cfg(test)]` on `mod tests;`. Test: none
- **Verified:** 2026-12-16: code review: main.rs

### 666. New functions took other functions' doc comments (curve_editor, migrate) (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine; also part 5)
- **Fixed:** 2026-12-16, 0.36.7: `move_curve_point` and `curve_editor`, and `OLD_IDS` and `migrate`, each carry their own doc comment. Test: none (comments)
- **Verified:** 2026-12-16: code review: dsp.rs and craftfx.rs

### 676. Doc comments in ffmpeg.rs describe the wrong function or removed code (Low)

- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)
- **Fixed:** 2026-12-16, 0.36.7: ffmpeg.rs: `private_dir` has its own comment (no longer on `private_root`), `fetch_args` says 20 s to connect, `swap_in` no longer names the removed `builds_in`, `trusted` no longer mentions an own-folder exemption. Test: none (comments)
- **Verified:** 2026-12-16: code review: ffmpeg.rs

### 741. `rack_windows` lost its doc comment to the new `rack_slot_moved` (Low)

- **Found:** 2026-12-20, commit `68e1cd5d` (own read behind the medium `/code-review` of 01e44090..d139ad76, part 5)
- **Fixed:** 2026-12-20, 0.36.19: the comment "Floating Rack Effect window for one slot" is back on `rack_windows`, and `rack_slot_moved` keeps only its own. Test: none (a comment; checked by reading)
- **Verified:** 2026-12-20, separate check (the review session, not the fixer) in a copy of main at `54b7dbb7`: read: `rack_windows` has its doc comment back and `rack_slot_moved` only its own

### 479. Every clip header with a long name lays its name out several times each frame (Low)

- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Fixed:** 2026-12-21, 0.36.40: `fit_end` remembers each shortened clip name by (name, font size, width to half a point, interface zoom) in a small per-window cache (cleared at 512 entries), so a long name is laid out once for its width, not about log2(length) + 2 times on every repaint. Test: `issue479_a_shortened_name_is_remembered` (a test-only count of layouts: the second call lays out nothing and gives the same text; another width is worked out anew)
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `dd9f8b5c`: mutation at the call site: the name cache never hit → the test fails

### 566. `--bench` output names lose a dotted part, and the docs promise a mixdown row (Low)

- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)
- **Fixed:** the rest (#737), 0.36.56: `bench::run` is `run_with(out, measure)` with the real measuring; the test runs `run_with` with made-up rows (measuring takes minutes) and the name `results-0.29.2`: both `results-0.29.2.md` and `.tsv` are written with the table and nothing under `results-0.29.*`. The writes are back inline in `run_with` (no `write_results`). Test: `issue566_bench_names_keep_their_dotted_parts`, its earlier checks kept.
- **Fixed:** 2026-12-20, 0.36.15: the rest (#737): `bench::run` writes through `write_results`, which the test runs with a dotted name (a real run measures for minutes). Test: `issue566_bench_names_keep_their_dotted_parts`
- **Fixed:** 2026-12-13, 0.32.13: `bench::with_suffix` adds `.md`/`.tsv` to the name as given; the docs no longer promise a mixdown row. Test: `issue566_bench_names_keep_their_dotted_parts`
- **Verified:** 2026-12-21, separate check (the review session, not the fixer) in a copy of main at `1c9eeaaa`: mutations in `bench::run_with`: `with_extension` for the md name, and separately the tsv name → each fails the test
## Dependencies (1: 1 Low)

### 13. Dependencies: one advisory to fix, some to watch (Low)

- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Fixed:** 2026-12-05, commit `8617e7b0`: `url` is 2.5.9 and `pin-project-lite` 0.2.19 (no longer yanked); the unmaintained ones stay on watch. Test: cargo audit in CI
- **Verified:** 2026-12-07, commit `6557d8fc` (sixth fix batch, 0.25.4-0.25.8)

## Missing features (6: 1 Medium, 5 Low)

### 321. Running a newer installer installs again instead of updating (Medium)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.28.0 (see CHANGELOG): the installer finds the copy Settings > Apps lists (`InstallLocation`, `DisplayVersion` read with `reg query`) and updates it where it is, asking "Update AudioCraft x to y?" or saying the same or a newer one is there (`update_question`, `compare_versions`); a first install offers to choose another folder (Windows' folder dialog); it waits for a running AudioCraft to be closed (`in_use`); an update keeps the desktop shortcut as the person left it; every file is written beside its place first and put in place only once all are written, with the replaced ones kept aside and put back if any fails (`write_files`), so a failed update leaves the old version working; files the new version no longer ships are removed (`stale_files`); settings in %APPDATA% were never touched; README's installer section says so; not run as a real install here. Test: installer `tests::an_update_reads_the_installed_copy_and_asks`, `tests::an_update_replaces_all_files_or_none` (CI's Windows job runs the installer's tests)
- **Verified:** 2026-12-08: the installer's `an_update_replaces_all_files_or_none` fails without the put-back of replaced files and `an_update_reads_the_installed_copy_and_asks` with the version compare reversed; code review of the update flow (the uninstaller removes only the files it listed, the folder only when empty; stale files only inside the folder); not run as a real install

### 322. No more than two columns a side or one row above the editor (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.28.0 (see CHANGELOG): the workspace holds more columns a side (up to 4: `Layout::more_left`, `more_right`) and more rows above the editor (up to 3: `more_top`), each nearer the editor, drawn as their own resizable panels; a tab dropped on an editor edge or beside a group opens one, a full side stacks in its innermost column; regions `LeftN`, `RightN`, `TopN`; layouts saved before read as they were; a column left empty goes on the next frame. Test: `tests_review::issue322_more_columns_and_rows_above_the_editor`
- **Verified:** 2026-12-08: `tests_review::issue322_more_columns_and_rows_above_the_editor` fails with `MAX_COLUMNS` 2 ("past the two fixed columns")

### 323. No named shortcut sets (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.27.0 (see CHANGELOG): named shortcut sets: Edit > Keyboard Shortcuts picks the set in use (AudioCraft Default first), keeps the shortcuts in use under a name (Save Set As), deletes a set; changes made while a set is in use are kept in it; Edit > Export Shortcut Set... and Import Shortcut Set... (new commands) write a set to a JSON file and read it back under a free name, leaving out commands and keys this AudioCraft doesn't know (`shortcuts::KeySet`, `store_set`, `export_set`, `import_set`; `Prefs::shortcut_sets`, `shortcut_set`); importing other editors' own shortcut files is not done. Test: `tests_review::issue323_named_shortcut_sets`; the dialog checked by screenshot (`--shot-dialog shortcuts`)
- **Verified:** 2026-12-08: `tests_review::issue323_named_shortcut_sets` fails when an exported set can't be read back

### 324. MIDI in/out activity lights are not wired to a device (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.29.0 (see CHANGELOG): MIDI devices: `midir` 0.11 (MIT) and its platform crates vendored (from AbleCraft's vendor, unchanged, 23 crates); `src/midi.rs` opens the MIDI input chosen in Preferences > Audio Hardware (one port, or every input) and the MIDI output, the way AbleCraft's `midi_in.rs`/`midi_out.rs` do (MIT, credited in README); nothing opens until chosen; the choices switch at once and are kept (`Prefs::midi_input`, `midi_output`); the status bar shows MIDI In / Out lights (the old note's lights were no longer in the code) that flash for `LIT_MS` on each message, its tooltip naming the ports and the messages so far; Edit > MIDI > Send Test Note to MIDI Out and Rescan MIDI Devices (new commands, also buttons on the page); tests and `AUDIOCRAFT_NO_MIDI=1` never touch a device; a real-device check is #339. Test: `tests_review::issue324_midi_devices_and_lights` (timing of the lights, port choice, message sizes and notes, both commands with nothing chosen, the page painting the MIDI choices)
- **Verified:** 2026-12-08: `tests_review::issue324_midi_devices_and_lights` fails without the lights' time limit; a real MIDI device is #339

### 325. No vertical craft slider: the Graphic EQ's bands stay egui sliders (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-08, in 0.27.0 (see CHANGELOG): `cw::vslider`, a vertical slider in AudioCraft's craft look (theme colours, drag or click, Up/Down keys, double-click back to its default, only its room in a measuring run), takes the Graphic EQ's bands; the egui-based `theme::RSlider` it replaced is gone. Test: `tests_review::issue325_the_vertical_slider_drags_and_resets` (value mapping, a drag and a double-click through egui input); the Graphic Equalizer checked by screenshot (`--fxshot "Graphic Equalizer"`)
- **Verified:** 2026-12-08: `tests_review::issue325_the_vertical_slider_drags_and_resets` fails without the double-click reset; screenshot `--fxshot "Graphic Equalizer"`

### 326. No screenshot hooks for the Command Palette and Help windows (Low)

- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Fixed:** 2026-12-07, in 0.25.10 (see CHANGELOG): `--shot-dialog palette` (the Command Palette) and `--shot-dialog manual` (the AudioCraft Help window) join `help` (Help's search) and are listed in `--help`; the palette's first picture showed its first result alone in the middle of the list (`cw::command_row` took all the height left), fixed: each row is one row high. Test: screenshots `--shot-dialog palette`, `manual` and `help` checked by eye
- **Verified:** 2026-12-08: screenshots `--shot-dialog palette` (one command per row) and `--shot-dialog manual`

## Closed because the code is gone (11)

Issues whose code left AudioCraft with the bundled FFmpeg (0.33.0, CraftLibs task 1): nothing is left to fix or to verify. Their numbers stay taken; the write-ups are in git history (`git log -p -S "### - [x] N." -- "ISSUES(191).md"`).

- **347.** Preferences > Video shows "Other:" after a Cancel while the decoder is automatic (Interface, Low; found 2026-12-08). Gone with the decoder page of Preferences > Video.
- **348.** `text_field`'s doc comment now sits on `decoder_choice` (Code quality, Low; found 2026-12-08). Gone with `decoder_choice` in prefs_ui.rs.
- **361.** Two FFmpeg tests fail on a fresh Windows clone (Tests and startup, Low; found 2026-12-08). Gone with the bundled FFmpeg tests (`vendor/ffmpeg`).
- **362.** A BtbN rebuild during a download looks like a tampered download (Files: open, import, export, Low; found 2026-12-08). Gone with the BtbN `latest` decoder download with a checksum list.
- **406.** A video whose sound runs far past its claimed length fills memory (Files: open, import, export, Low; found 2026-12-08). Gone with the FFmpeg sound pipe of video imports (`stream_audio_part`).
- **436.** A cross build puts the build machine's FFmpeg beside the program (Build and release, Low; found 2026-12-08). Gone with the FFmpeg build copy in `build.rs`.
- **442.** `item197_a_relative_decoder_path_is_refused` leaves the working folder changed on a panic (Tests and startup, Low; found 2026-12-08). Gone with the test `item197_a_relative_decoder_path_is_refused` (the decoder path setting).
- **503.** A half-unpacked decoder in the staging folder is listed as installed and can be run (Security and network, Medium; found 2026-12-09). Gone with the decoders list (`builds_in`).
- **643.** The Windows build stops at "Unpack the bundled FFmpeg": the runner has no `unzip` (CI, Medium; found 2026-12-12). Gone with the CI step that unpacked the bundled FFmpeg.
- **354.** A silent program on the recorded port can hold startup for 6 to 12 s (Security and network, Low; found 2026-12-08). Gone as written with #505's challenge (the answer is read within `wait`); the trickle form is #675.
- **374.** A failed MP3/AAC export leaves its temporary WAV, and long exports get the wrong advice (Files: open, import, export, Low; found 2026-12-08). Gone with the FFmpeg temporary-WAV export path (MP3 and AAC are encoded through CraftLibs).

## Before the numbered list (25)

Fixes from the reviews of 2026-11-22, 2026-11-26 and 2026-12-02, before findings were numbered. Each was checked again on 2026-12-07 (how is given with it).

- **Plug-in windows could stay tied to a plug-in copy the engine had replaced (playback starting at another sample rate, a rebuilt rack).** Turning a plug-in's knobs during playback changed nothing you could hear. Fixed: Each window checks every frame which copy is playing and reconnects to it, carrying its settings over (`plugdock::plug_reattach`) (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, test `tests_review::item240_editors_follow_their_instance_and_track` (and item 132's fix).
- **About 150 fixed grey colours in the effect editors, meters, mixer, rack, lanes and dialogs.** Those parts ignored the chosen theme. Fixed: They go through `theme::gray`, which maps each grey onto the theme's own surfaces and text; AudioCraft's own theme keeps the exact old greys (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, test `tests::fixed_greys_follow_the_theme`.
- **Title bar always the system colour.** The window frame ignored the theme. Fixed: Windows 11 caption, text and border take the theme's colours (`theme::apply_title_bar`) (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: `theme.rs` applies `apply_title_bar` to the window.
- **Dialog buttons in three different styles (small egui buttons, outlined, filled) and two sizes.** Some Cancel buttons were bigger and outlined. Fixed: One flat button for every dialog footer; the main action is the blue one at the far right (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: every dialog footer uses `theme::dialog_button`, the main action at the far right.
- **Save Changes: Yes / Yes To All / No / No To All / Cancel in one row.** Discarding sat next to saving. Fixed: Don't Save (and Don't Save Any) on the left; Cancel, Save All and Save on the right (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: the Save Changes footer in `dock.rs` (Don't Save on the left; Cancel, Save All, Save on the right).
- **Some theme text colours were too faint.** Hard to read in a few PhotoCraft/VectorCraft themes. Fixed: Text is lifted to at least 4.5:1 and dim text to 3:1; themes under 7:1 are marked "Lower contrast" on their card and in Appearance (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, test `tests::every_theme_has_readable_text`; the "Lower contrast" mark read in `theme.rs`.
- **Three file pickers called the system dialog directly.** A test touching them would hang on a real dialog. Fixed: They go through the test-safe wrapper (`sysui::Ask`) like the others (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: `sysui::Ask` answers "cancel" in tests; Relink Media's Browse and Locate were missed (#335).
- **Two menu-item helpers did the same thing.** Duplicate code; the new one lacked shortcuts and help text. Fixed: The new menus use the main menu helper (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: one menu row helper, `cmenu::item`.
- **An unused older copy of the Effects menu (`effects_menu_v1`, 171 lines).** Dead duplicate code. Fixed: Removed (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: no `effects_menu_v1` left.
- **Two unused theme functions.** Dead code. Fixed: Used: the status bar names the new theme; Appearance warns about lower-contrast themes (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, read: the status bar says "Theme: ..." (`prefs_ui.rs`), Appearance warns about lower-contrast themes.
- **Esc was taken by "clear selection" before any window was drawn.** Esc did not cancel dialogs (unless a text box had focus), nor a dragged rack effect. Fixed: Esc now closes the topmost popup first: a dialog (as Cancel), the effect settings window, a track EQ, an analysis window, Help; it clears the selection only when nothing is open (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, test `tests_app::escape_closes_popups_first`.
- **Saving a session wrote changed audio as "<name>.wav".** Two sources with the same name overwrote each other, and an unrelated file of that name in the folder was overwritten. Fixed: A free name is chosen ("take (2).wav"); tested (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, test `tests_app::session_save_never_overwrites_same_named_audio`.
- **A noise print taken at one sample rate was used bin-for-bin at another.** Noise Reduction removed the wrong frequencies (and an empty print could crash it). Fixed: The print is read by frequency; an empty print does nothing (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, new test `tests::a_noise_print_from_another_rate_is_read_by_frequency` (fails when the print is read bin for bin).
- **Brightness at full turned dark themes grey.** It moved surfaces 70% toward white. Fixed: Brightness is now a trim (a fifth toward white, a quarter toward black): dark themes stay dark, light themes stay light; tested for every theme (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, tests `tests::brightness_keeps_dark_themes_dark`, `tests::brightness_and_saturation_keep_text_readable`.
- **Unused code.** Compiler warnings, dead weight. Fixed: Removed: unused imports, the unused "fx" path icon, two slider methods, three icons, the "not available" menu item kind, the old left-tab state, unused panel flags, the close-prompt flag, a drag flag and drag kind, two import-queue helpers, the mixer's duplicate pan, a plug-in rate field and the editor's duplicate slot/id; test-only and Linux-only code is marked as such. Only the library's "renamed" notes remain. (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, build: `cargo clippy --all-targets` gives no warning.
- **Deprecated `egui::Id::new` calls.** Listed as still to look at; the sweep was done by the 0.19.2 review (the build gives no warning) (2026-11-22 review, `docs/REVIEW.md`) **Verified:** 2026-12-07, build: no `egui::Id::new` left, no warning.
- The red-and-white box that flashed when moving between menu-bar menus: egui's "Double use of ID" warning. View-menu toggles (`theme::check_toggle`) drew egui buttons inside craft menus, which run their rows twice a pass; they are craft check rows now. (2026-11-26 review, `docs/MISSING.md`) **Verified:** 2026-12-07, test `tests_app::sliding_across_the_menu_bar_draws_no_error_marks`.
- The sound generators' sliders (Generate Speech > Vocal Tract) did not drag: unnamed craft slider fields traded identities between a dialog's measuring and drawn runs, so the drag was cancelled. Every slider row has a stable id of its own now (`dsp::craft_track`, `cw::slider`). (2026-11-26 review, `docs/MISSING.md`) **Verified:** 2026-12-07, test `tests_app::vocal_tract_sliders_drag`.
- The two colour pickers in Preferences (and the track colour) open in a craft popover. (2026-11-26 review, `docs/MISSING.md`) **Verified:** 2026-12-07, read: `theme::colour_button` opens a craft `Popover`.
- Preferences, Help, Relink Media, the effect and Track EQ windows, the analysis windows, Save Changes and the AI assistant's request get AudioCraft's craft header and frame. (2026-11-26 review, `docs/MISSING.md`) **Verified:** 2026-12-07, read: `cw::window_header` in each of those windows.
- Track headers' automation pickers ignored the id they were given (two tracks showing "Read" shared one picker); each is scoped by its track now. (2026-11-26 review, `docs/MISSING.md`) **Verified:** 2026-12-07, read: `automation_combo` scopes its picker by `("automode", track)`.
- Duplicated code: the Keyboard Shortcuts dialog kept a hand-written copy of the shortcuts; it lists the keymap now. Unused code removed: four `RSlider` options and its label, five unused imports, a needless `mut`. (2026-11-26 review, `docs/MISSING.md`) **Verified:** 2026-12-07, read: the dialog lists `shortcuts::for_command`; test `shortcuts::tests::menu_labels_come_from_the_keymap`.
- Crashes where a value was kept in a range whose ends had crossed (`clamp` panics then): effects on a file at a low sample rate (De-Esser, Multiband Compressor, Guitar Suite, Center Channel Extractor, Scientific Filter), the spectral selection's gain knob in a short spectral lane, dragging a Graphic Phase Shifter point between two very close neighbours, and the rack's drop line in a tiny rack. They use `audio::fit`, a clamp that never panics. (0.19.2 review, 2026-12-02, `docs/MISSING.md`) **Verified:** 2026-12-07, tests `tests::every_effect_runs_at_low_sample_rates`, `tests::fit_keeps_a_value_in_range_even_when_the_bounds_cross`.
- The MCP access token's preview cut the text at byte 8 (a panic inside a character). (0.19.2 review, 2026-12-02, `docs/MISSING.md`) **Verified:** 2026-12-07, test `tests_app::mcp_token_preview_cuts_by_characters`.
- Removed: the unused older Effects Rack panel (`effects_rack_simple`), `cmenu`'s classic (non-craft) rows with `theme::menu_button` / `check_item` / `radio_item`, and the effect category list only that panel used. The `egui::Id::new` sweep and the unused `[patch]` entries noted earlier were already done (the build gives no warning for either). (0.19.2 review, 2026-12-02, `docs/MISSING.md`) **Verified:** 2026-12-07, read: no `effects_rack_simple`, `check_item` or `radio_item` left.

## Checked on real hardware (3)

- Multichannel outputs: the default output joined by "Voicemeeter In 1" gives 4 outputs; the extra device plays its channels (about 30 ms behind the main device) — the ignored test `real_extra_output`. (2026-11-27, on this machine; `docs/MISSING.md`)
- Multichannel inputs: the default input joined by "Voicemeeter Out A1" records a 4-channel take, every channel the same length — `real_extra_input`. (2026-11-27, on this machine; `docs/MISSING.md`)
- Real video: a 1280×720 30 fps H.264 MP4 made by the bundled FFmpeg opens and shows its pictures in the Video panel; Export Video with Mix writes MP4 (H.264) and MOV files whose picture is the original and whose sound is the mix (the test `a_video_exports_with_the_mix_as_its_sound` checks size, length and the new sound). A cut (from 1 s to 3 s of a 4 s video) comes out 2 s long with the mix as its sound (`a_video_exports_a_cut_with_the_mix`). (2026-11-27, on this machine; `docs/MISSING.md`)
