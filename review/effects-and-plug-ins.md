# Code review findings: Effects and plug-ins

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 5. Effects rack dry/wet copies the block on the audio thread (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `fix/review-items-5` (not committed yet): already so: the file rack's dry copy is a kept buffer (`Shared::dry_buf`, resized and filled in place, no new block each time; done with item 47's fix), checked again. Test: see `tests_review::item304_294_the_rack_dry_line_is_ready_and_never_stale`
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:431`: with Mix below 100 %, `Some(self.tmp.clone())` allocates new `Vec`s every
audio block.

**Fix:** keep a `dry: Vec<Vec<f32>>` in `Shared`, `resize` it once per block (no allocation once
it is big enough) and `copy_from_slice` into it.

### - [x] 10. Speech on Linux and macOS: text starting with `-` is read as an option (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): espeak gets `--` before the text, so text starting with `-` is never an option. Test: `speech::tests::speech_engine_arguments_are_expanded_in_order`
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/speech.rs:163`: `cmd.args(flags).arg(out).arg(text)`. Text such as `-w /some/file` or
`--help` is taken by the speech program as an option.

**Fix:** put `"--"` before the text (`.arg("--").arg(text)`), or pass the text on stdin
(`espeak-ng --stdin`, `say -f -`).

### - [ ] 38. Some effects allocate on the audio thread every block (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/fx2.rs:1709-1715` (`ClickRemover::process`): per channel and block, `self.hist[ci].clone()`
plus `extend_from_slice`, then `tmp[keep..].to_vec()`. `src/fx3.rs:600` (the FFT filter): a new
`Vec<Complex>` for every FFT frame. `src/craftfx.rs:209-215`: a `Vec` of channel slices per block
for more than two channels. Same family as items 1, 19 and 24: keep the buffers in the processor
and reuse them.

The part 5 review (2026-12-04) found more, and the earlier note that the other allocations happen only
once is wrong: Convolver (Convolution Reverb, and the FFT Filter through `Fir`) clones the whole
transform (`let spec = work.clone()`, `src/fx2.rs:1300`) and allocates two `bins` Vecs per channel in
`accumulate` (`:1267`) every block; Spectral (DeNoise, Adaptive NR, Hiss, DeReverb) allocates `y0`/`y1`
(`:1534-1535`) and `c.acc.drain().collect()` (`:1561`) every 512-sample hop; AutoPitch's `detect` →
`difference_fn` allocates `d`, `z`, `cross_spectrum` and `total` every hop (`src/fx3.rs:184-207`);
PhaseCorrection's `best_lag` builds two FFT plans and buffers every 4096 samples (`:673-683`); the
paired PhaseCurve path does the same as `:603` (`:521`). **Test:** run each processor for 10 s of
blocks under a counting `#[global_allocator]` and assert no allocations after the first block.

### - [x] 121. An FFT Filter with an empty curve panics its editor (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `curve_editor` turns a curve with fewer than two points into the flat default. Test: `tests_review::item121_curve_editor_survives_an_empty_curve`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:5782`: `curve_editor` indexes `sorted[0]` and `sorted[sorted.len() - 1]` without a check.
The UI keeps at least two points, but `{"FftFilter":{"points":[]}}` from a session, a `.sesx`
`audiocraft` attribute or a preset arrives unchecked; the Graphic Phase Shifter refills empty curves
(`src/dsp.rs:3333`, `src/equi.rs:302`), the FFT Filter does not. Opening the effect's editor panics the
UI thread with unsaved work open.

**Fix:** with fewer than two points, reset to the flat default before drawing; sanitize on load (item
34). **Test:** `curve_editor` in an egui test harness with an empty list returns without panicking and
leaves two points.

### - [x] 126. Spectral edits hold the whole spectrum in memory (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a spectral edit checks the memory it needs first (`spectral::memory_needed`) and says to select a shorter stretch instead of ending the program. Test: none (needs a long file)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/spectral.rs:431`: per channel `spec` keeps 2048 complex values every 512 samples (about 32 bytes
per audio sample, 8 times the audio), plus `weights` and `mask` of frames × 1025 cells. Silence or Heal
over an hour of 48 kHz stereo needs about 7 GB; a failed allocation ends the program with unsaved edits.
Same family as item 32.

**Fix:** process frames in a streaming overlap-add (only the frames Heal's neighbour search needs), or
call `audio::ensure_room` first and refuse with a message. **Test:** with a stand-in memory limit,
`apply` on a 1-hour selection returns an error instead of allocating.

### - [x] 127. Huge pitch shifts and stretches ask for enormous memory (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the batch runner refuses pitch shifts outside +-48 semitones and stretches outside 10..1000 %, and `pitch_range`/`stretch_range` keep their ratios within those limits whoever asks. Test: `tests_review::item127_huge_pitch_and_stretch_are_refused`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:5612`: in `pitch_range` a large negative shift makes f = 2^(semis/12) go to 0,
`pv_stretch` returns the input unchanged, `tmp.rate = (rate*f).round().max(1.0)` becomes 1 Hz, and
resampling 1 Hz to 48 kHz asks for frames × 48000 samples. `stretch_range` sizes `n_out + n + hs`
without a limit for a huge ratio (`:5436`). Reachable from
`audiocraft --batch in.wav --do process.pitch=-500` (`src/commands.rs:2317`, no range check): the
process aborts instead of printing an error.

**Fix:** limit semis to ±48 and the stretch ratio to about 0.1..10 in `pitch_range`, `stretch_range`
and `apply_step`, returning an error outside. **Test:** `apply_step(&mut d, "process.pitch=-500")`
returns Err and leaves `d` unchanged.

### - [x] 128. Parametric EQ drag panics at a very low sample rate (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the EQ handle's frequency uses `audio::fit`, whose bounds may cross. Test: `tests_review::item128_214_crossed_bounds_do_not_panic`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/equi.rs:547`: `ax.f(q.x).clamp(10.0, rate * 0.49)` has crossing bounds when `rate * 0.49 < 10`
(a file below about 20.4 Hz, which the WAV reader accepts; see item 40). Dragging a band panics.
AGENTS.md: avoid `clamp` with bounds that can cross.

**Fix:** `crate::audio::fit(ax.f(q.x), 10.0, rate * 0.49)`, as `Biquad::new` does. **Test:** the
band-drag frequency helper with rate 16.0 returns a value without panicking.

### - [ ] 129. The first plug-in touch scans every VST3 (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/plugins.rs:53`: the first `allow_hosting()` runs `configure()`, which calls
`set_scan_folds(&prefs::load().vst_scan_folders)`; with any user-added folder that runs
`soundcraft_vst3_host::scan()` on the UI thread. It happens when a session with one VST3 opens or a
plug-in's Generic Controls draw (`params_ui` → `info`), freezing the window while every VST3 binary
loads; it undoes the saved-list start-up shortcut, and every loaded module then runs its exit at
shutdown. It also re-reads preferences from disk instead of the app's in-memory copy.

**Fix:** register user folders as search paths without scanning in `configure`; scan only on an
explicit Scan or Rescan. **Test:** with a stand-in host counting scans, `create("vst3:...")` after
`configure()` with one user folder triggers no full scan.

### - [ ] 130. Meter windows show whichever instance ran last (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/fx3.rs:15`: the Loudness Meter and Auto Pitch readings are process-wide statics
(`LOUD_M/S/I/PK`, `PITCH_CENTS`) written by every running instance and by offline renders (Apply,
Export, Bounce, pre-render). Two meters, or a meter on the Master and on a track, flicker between each
other's values; the integrated loudness is meaningless.

**Fix:** keep readings per instance (an `Arc<Atomic…>` handed to the UI through `with_live_proc`) and
don't publish from offline renders. **Test:** two `LoudnessMeter` instances fed different levels each
report their own reading.

### - [ ] 131. Space can't be typed into plug-in text fields (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/plugdock.rs:963`: the thread keyboard hook returns 1 for `VK_SPACE` whenever focus is inside a
plug-in window, so the key never reaches the editor: "My Preset" becomes "MyPreset", and playback
toggles instead.

**Fix:** pass Space through when the focused child is a text control (its class, or `WM_GETDLGCODE`).
**Test:** a unit test of a helper that decides "swallow" from the window class; a manual check with a
plug-in that has a text field.

### - [ ] 132. Reattaching a background editor brings it to the front (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/plugdock.rs:269`: `plug_open` sets `active` to the new last index and
`self.plug_dock.active.min(len - 1)` keeps it there, against the comment ("keep the editor that was in
front there"). When a background editor's instance is replaced (rate change, rack rebuild), it jumps in
front.

**Fix:** remember the front editor by target and slot before the close and reopen, and restore `active`
to its new index. **Test:** with stand-in windows, `plug_reattach` on a non-front editor leaves
`front()` on the same (target, slot).

### - [ ] 133. Open editors clone racks and lock the engine every frame (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the open editors read racks borrowed (`App::rack_slots`, `rack_label`): no rack or plug-in state is copied per frame, only the one slot a live lookup needs; still open: each editor still takes the engine's lock every 50 ms to find its playing instance. Test: `tests_review::item133_254_rack_slots_are_borrowed`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5), and worse: item 118's fix adds more rack clones per editor per frame (#254)

`src/plugdock.rs:478`: `plug_reattach` → `live_addr` → `live_place` → `rack_get` clones every slot
(plug-in state blobs included), `with_live_proc` takes the engine lock, and `slot_is_hosted` clones the
rack again, at least every 50 ms per open editor. Three editors with 500 KB of state each copy about
3 MB per frame and add three engine-lock takes competing with the output callback (item 2).

**Fix:** borrow the slots instead of cloning; check for a replaced instance only when the chain was
rebuilt (a generation counter in the engine). **Test:** count `rack_get` clones in one `plug_service`
with two open editors and nothing changed: none.

### - [x] 134. Failed speech leaves its temporary WAV (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the temporary WAV is held by a guard (`speech::TempFile`) that removes it on every return path. Test: `speech::tests::the_temporary_wav_is_always_removed`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/speech.rs:199`: on Windows SAPI's `$fs.Open` creates the file before `Speak` can fail, and the
error return (`:206`) skips `remove_file`, against the doc comment ("removed even when loading fails");
the other platforms leave a partial espeak file when returning "No speech engine". Each failed try
leaves an `audiocraft-speech-<pid>-<n>.wav` in the temp folder.

**Fix:** remove the file in a guard (a `Drop` type around `out`) so every return path cleans up.
**Test:** with the engine command as a parameter, a stand-in that creates `out` and exits 1 leaves no
`out`.

### - [x] 244. Open plug-in editors' state is not read before saving (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 276, 278 and 279. Test: see #276
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `plug_flush_states` reads open editors' state into their slots (windows stay open) before session saves, Copy and Cut. Test: none (needs a real plug-in)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #276

`src/plugdock.rs:404`: a hosted plug-in's full state is read only when its editor closes (`plug_close`,
`:404-421`); while open, only polled parameters reach the slot. `save_session`/`save_file` and
`copy_effects`/`cut_effects` (`src/rack.rs:347-366`) don't read open editors first, and since item 118's
fix a cut plug-in's editor is closed without writing anything (`:529-533`). Open a VST3 sampler, load a
sample (internal state), Ctrl+S, quit: the reopened session has no sample; Ctrl+X/Ctrl+V pastes the old
state.

**Fix:** a `plug_flush_states()` that reads each open editor's state into its slot without closing it,
called before saves, Copy/Cut and preset saves. **Test:** a stand-in `OpenEditor` whose state reader
returns "new": `save_session` writes "new" in the slot.

### - [x] 245. flite gets the text without `-t` (to confirm) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): flite gets `-t` before the text (never read as a file to speak or an option); not checked against a real flite here. Test: `speech::tests::speech_engine_arguments_are_expanded_in_order`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/speech.rs:235`: `offline_speech_command` runs `flite -o <out> <text>`. As far as the reviewer
recalls flite's rules (to check against its documentation), a bare argument without a space is a file
to read unless `-t` precedes it: on Linux without espeak, "Hello" fails with "did not write an audio
file", and "/etc/hostname" speaks that file into the new audio.

**Fix:** `["-o", out, "-t", text]`, which also stops text starting with `-` being read as an option (item
10, for flite). **Test:** `offline_speech_command("flite", FLITE, out, "hello")` has `-t` right before
the text.

### - [x] 246. Generic Controls `clamp` panics on bad CLAP ranges (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `ParamInfo::clamp` uses max/min on ordered ends (no `clamp`), and the CLAP registry swaps reversed ranges and makes a non-finite one 0..1. Test: `tests_review::item246_crossed_parameter_ranges_do_not_panic`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/plugins.rs:578`: `param_widget` calls `pi.to_normalized(*v)` and `params_ui` calls `pi.format(v)`
(`:539`), both through `ParamInfo::clamp` → `v.clamp(self.min, self.max)`; the CLAP registry copies the
plug-in's min/max unchecked (`vendor/soundcraft-clap-host/src/registry.rs:148-149`), unlike the VST3 one.
A buggy CLAP plug-in with min 1.0, max 0.0 (or NaN) panics AudioCraft when Generic Controls open. Same
root cause as item 214. AGENTS.md: no `clamp` whose bounds can cross.

**Fix:** sanitise ranges where `plugins::info` hands them out (swap reversed; non-finite → 0..1), or use
`audio::fit`. **Test:** a `ParamInfo{min: 1.0, max: 0.0}` through `param_widget` (egui test context)
returns without panicking.

### - [x] 248. Click Remover has no look-ahead at block edges (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the Click Remover reports 256 samples of latency and holds that much back: a click is found and repaired before it is played, the same at any block size (the input is kept unrepaired for the next block's look). Test: `tests_review::item248_click_remover_sees_ahead_at_block_edges`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:1709`: with no latency, a click in the last 2 samples of a block (`while i < n - 2`,
`:1676`) is found only in the next block, whose repair rewrites history already output; the local
average (`:1678`) sees less future near the block end. A click at the end of a 512-frame playback block
is heard unrepaired while Apply (4096-frame blocks) repairs it.

**Fix:** report a latency (e.g. 128), hold that much back and repair before output. **Test:** the same
signal in 512 and 4096 blocks gives identical output after the reported latency.

### - [x] 249. Graphic EQ automation through 0 dB rebuilds the bank (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `graphic_bank` keeps every band (a flat one passes the sound), so a lane crossing 0 dB retunes the bank instead of rebuilding it. Test: `tests_review::item249_graphic_eq_through_0_db_is_retuned`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:793`: `graphic_bank` drops bands with |gain| ≤ 0.01, and `Bank::retune` refuses a different
filter count (`:744-746`), so the processor is rebuilt on the audio thread and every filter's memory
resets; `glides_when_automated` caches "glides" by effect name and doesn't see this. Notch and DeHummer
filter counts do the same. A lane sweeping `gains.3` from −6 to +6 dB clicks at the crossing.

**Fix:** keep every band in the bank (a 0 dB peak passes through), so the count never changes. **Test:**
`retune` between banks from gains [0,…] and [0.5,…] returns true.

### - [x] 250. Reverb early-reflection taps overrun the line at high rates (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the Studio/Surround Reverb line is sized from its farthest early reflection. Test: `tests_review::item250_reverb_reflections_fit_at_high_rates`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:1026`: taps reach `41 ms × 1.5` = 11 808 samples at 192 kHz but the line holds
`predelay + 6401` (`:975`, `:1014`), and `d.min(len - 1)` piles the late taps on one point: four of six
early reflections collapse into one echo at ~33 ms.

**Fix:** size the line from the largest tap (`taps.max + pre_len + 1`). **Test:** at 192 kHz every tap
index is below `len - 1`.

### - [x] 251. Convolution cache keyed by unmapped `kind` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `preset_parts` maps every kind past the last room to the cathedral before keying its cache. Test: `tests_review::item251_convolution_rooms_share_one_entry`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:1166`: `synthetic_ir` maps every `kind >= 4` to the cathedral (`:1057`), but `preset_parts`
caches `(rate, kind)` and never evicts: a session or MCP setting kinds 5, 6, 7, … builds and keeps
several MB of spectra each, per rate.

**Fix:** map `kind` to 0..=4 before building the key; add `kind` to `safe_value`. **Test:**
`Arc::ptr_eq(&preset_parts(48000.0, 4), &preset_parts(48000.0, 200))`.

### - [x] 252. Opening an old Phase Shifter converts it lossily (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: an older Phase Shifter setting is shown as a curve but kept until the curve is edited. Test: none (window)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/dsp.rs:3402`: a setting with no curve (left/right degrees) becomes a curve shifting both channels by
`right_deg - left_deg` (channel stays "Both"), losing the L/R difference, and `ch = true` stores it. An
older session with L +90°, R −90° (180° apart) becomes −180° on both channels just by opening its
window.

**Fix:** keep the empty-curve setting until the curve is edited, or convert to the same per-channel
result. **Test:** `ui()` on such an effect with no interaction leaves it unchanged.

### - [x] 253. `apply_rack` slices `c[a..b]` without `span` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `apply_rack` limits the range with `span` first. Test: `tests_review::item253_rack_apply_past_the_end_does_not_panic`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/rack.rs:711`: `f.range()` (`src/app.rs:505`) limits only `b` to the frame count, and the gain and
mix loops (`:711-723`) slice `c[a..b]` directly while `apply_chain` uses `d.span`. A selection starting
past the end (e.g. a marker range from the Markers panel, `src/panels.rs:865`) gives a > b and Apply
panics.

**Fix:** `let (a, b) = d.span(a, b)` first. **Test:** `apply_rack` with `selection = Some((dur + 1.0, dur
+ 2.0))` returns without panicking.

### - [x] 254. `follow_plugin` clones the rack every frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the slot strip, window labels and slot following read the rack borrowed (`rack_slots`, `rack_label`), and closing an editor copies the rack only when it has a state to store. Test: `tests_review::item133_254_rack_slots_are_borrowed`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/plugdock.rs:524`: each frame `follow_plugin` calls `plugin_id_at` (one `rack_get`, cloning every
slot with plug-in state blobs) and often a second `rack_get`, on top of item 133's clones: three editors
on 500 KB states copy about 3 MB more per frame while idle.

**Fix:** borrow the slots (`rack_slots(&self, t) -> Option<&[EffectSlot]>`) instead of `rack_get`.
**Test:** count `rack_get` calls in one `plug_service` with two editors and no rack change: none.

### - [x] 255. Loudness Meter readings don't follow BS.1770 (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the integrated loudness is measured over 400 ms blocks every 100 ms (75 % overlap), gated at -70 LUFS and 10 LU below (a histogram, nothing allocated while playing); the peak is labelled Sample Peak (not oversampled) and falls by time, not by buffer. Test: `tests_review::item255_integrated_loudness_has_the_relative_gate`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx3.rs:130`: "True Peak" is the sample peak (no oversampling); "Integrated" has only the −70 LUFS
absolute gate, not the −10 LU relative one, over non-overlapping 100 ms blocks instead of 400 ms blocks
with 75 % overlap; the peak hold decays ×0.97 per buffer, so it depends on block size. Speech with quiet
passages reads several LU low, and inter-sample peaks above 0 dBTP read below 0.

**Fix:** rename to "Sample Peak" or oversample 4×; add the relative gate over 400 ms blocks; decay by
time. **Test:** a −23 LUFS reference with quiet passages reads −23 ± 0.5 Integrated.

### - [x] 256. Noise reduction delay note is wrong (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the DeNoise note says the delay the processor reports at the rate (`dsp::denoise_delay_ms`: 75 ms at 48 kHz). Test: `tests_review::item256_denoise_delay_note`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/dsp.rs:3518`: the note says about 40 ms, but the processor reports 2·2048 − 512 = 3584 samples (75 ms
at 48 kHz, `src/fx2.rs:1594`).

**Fix:** compute the note from `latency()` and the rate. **Test:** the note for 48 kHz says 75 ms.

### - [x] 257. Rack Apply and effect clipboard actions are not commands (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `rack.apply`, `rack.copy_effects`, `rack.cut_effects`, `rack.paste_effects` and `rack.remove_effects` are registered commands (Effects > Apply Effects Rack, the rack's own buttons and Ctrl+C/X/V), and docs/COMMANDS.md is regenerated. Test: `tests_review::item257_rack_actions_are_commands`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/rack.rs:1446`: Apply (`apply_rack`, `:1446-1455`) and Copy/Cut/Paste/Remove Effects (`:1249-1269`,
dispatched from `src/layout.rs:551-597`) are called directly, so they are missing from
docs/COMMANDS.md, the batch runner and MCP `run_command`, and can't be bound to a shortcut. AGENTS.md:
every feature is a command runnable through `App::exec`.

**Fix:** register `rack.apply`, `rack.copy_effects`, `rack.cut_effects`, `rack.paste_effects`,
`rack.remove_effects` and call them through `App::exec`. **Test:** `commands::find("rack.apply")` is Some
and `exec` runs it.

### - [x] 263. Automatic Phase Correction shifts a short selection by -5 ms (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `phase_correct` moves nothing when the selection is too short to measure every lag. Test: `tests_review::item263_short_phase_correction_moves_nothing`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/procs.rs:136`: when `2 * maxlag >= len` the correlation loop never runs, so every lag scores 0.0;
the first lag (`-maxlag`) beats `f32::MIN`, is kept and applied. Select 8 ms of a stereo file at 48 kHz
(384 frames, maxlag 240) and run Effects > Automatic Phase Correction: "right channel moved -240
samples", and R is delayed by 5 ms.

**Fix:** return 0 when `len <= 2 * maxlag` (or score only lags with enough overlap) and update `best`
only for a measured lag. **Test:** `phase_correct` on a 300-frame stereo selection with identical
channels returns 0 and leaves the data unchanged.

### - [x] 275. Rack presets reuse instance ids: an open editor overwrites them (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: rack presets are stored and applied as fresh instances (`fresh_copy`). Test: none (interface only)
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/rack.rs:1121`: `user_presets` stores `slots.clone()` (uids kept), and applying uses
`sl.clone()`, so `follow_slot` finds the editor's uid in the new rack, against the comment "any open
effect window belonged to the old one". Save the rack as "My Rack 1" with X's editor open, change X,
pick "My Rack 1": the editor stays attached and later writes its state into the preset's slot.

**Fix:** apply presets with `fresh_copy()` for every slot (and store them without uids). **Test:**
applying a stored preset gives slots whose uids differ from every uid before.

### - [x] 278. Rack Copy marks the session changed (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: Copy and Cut read open editors' state into the copy only (`editor_state`); the rack is left as it is. Test: `tests_review::item278_copy_takes_the_editor_state_without_touching_the_rack`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/rack.rs:349`: `plug_flush_states` flushes every open editor (not only the copied slots) through
`rack_set`, which calls `s.touch()` and `refresh_mix(true)`; a plug-in's state bytes usually differ
from what is stored (always, the first time after opening with `state: None`). `cut_effects`
flushes twice. Open X's editor on track 3, copy an effect on track 1: the session shows as changed.

**Fix:** flush only the copied slots, without touching the session (or don't count the flush as an
edit). **Test:** Copy with an editor open leaves `dirty` false.

### - [x] 286. Export and Apply mark the session changed (editor states flushed into the racks) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: renders read the editors' states into a copy (`session_for_render`, `with_states`); Apply into the applied slots only; no rack or changed mark is touched. Test: `tests_review::item279_a_mixdown_takes_the_open_editors_state`
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/export.rs:480` (also `extras.rs:1017`, `filecmds.rs:1253`, `rack.rs:702`): these now run
`plug_flush_states()`, which writes every open editor's state back with `rack_set`; for track and
master racks that calls `s.touch()` and `refresh_mix`. A saved session with one VST3 editor open whose
state changes on every read: Export > Multitrack Mixdown gives it the changed mark and closing asks to
save (item 278's symptom). The flush walks every window, so a Waveform Apply changes the session's racks too.

**Fix:** for renders, put editor states into the snapshot or copy (as `copy_effects` does with
`editor_state`), not into the live rack. **Test:** a mixdown with a fake open editor leaves the session
unchanged and renders the editor's state.
