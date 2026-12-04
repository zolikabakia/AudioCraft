# Code review findings: Effects and plug-ins

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 3. Speech on Windows: curly quotes break out of the PowerShell string (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present

`src/speech.rs:17`: `ps_quote` doubles `'`, but PowerShell also treats `‘ ’ ‚ ‛` (U+2018 to
U+201B) as single quotes. Text such as `don’t` (the curly apostrophe phones and word processors
type) ends the string early: the speech fails with a script error, and text written for it can
run PowerShell commands. The same function quotes the voice name and the output path.

**Fix:** in `ps_quote`, double each of `'`, `\u{2018}`, `\u{2019}`, `\u{201A}`, `\u{201B}`.
Better still, keep user text out of the script: pass it in an environment variable
(`$env:AC_TEXT`) or a temporary UTF-8 file, and start PowerShell with `-EncodedCommand` (base64 of
the UTF-16LE script) so no command-line quoting is involved. Add `don’t` and `‘a’` to the test at
`:320`.

### - [ ] 5. Effects rack dry/wet copies the block on the audio thread (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 1)

`src/engine.rs:431`: with Mix below 100 %, `Some(self.tmp.clone())` allocates new `Vec`s every
audio block.

**Fix:** keep a `dry: Vec<Vec<f32>>` in `Shared`, `resize` it once per block (no allocation once
it is big enough) and `copy_from_slice` into it.

### - [ ] 10. Speech on Linux and macOS: text starting with `-` is read as an option (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present

`src/speech.rs:163`: `cmd.args(flags).arg(out).arg(text)`. Text such as `-w /some/file` or
`--help` is taken by the speech program as an option.

**Fix:** put `"--"` before the text (`.arg("--").arg(text)`), or pass the text on stdin
(`espeak-ng --stdin`, `say -f -`).

### - [ ] 38. Some effects allocate on the audio thread every block (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present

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

### - [ ] 118. A plug-in editor saves its state into another slot (High)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/plugdock.rs:356`: open plug-in editors are tracked only by slot number, and nothing updates them
when the rack changes: reorder, remove, cut, paste, a preset, a replaced effect (`src/rack.rs:1338`,
`:1345-1350`, `:374-386`, `:406-411`, `:1124-1128`, `:508-509`). When the editor closes, or
`plug_reattach` reopens it (`src/plugdock.rs:259-268`), `plug_close` writes plug-in A's state (and,
through `adopt_state`, the polled edits) into whatever `Effect::Plugin` now holds that number. Rack
[VST A, VST B] with A's editor open; remove A: slot 0 is now B, the editor is reattached, and A's state
blob is stored in B. After save and reopen B loads A's state: wrong settings, or a crash inside B.

**Fix:** give each slot a stable id (or plug-in id plus instance) and look editors up by it; close or
move editors when slots are removed, reordered or replaced; in `plug_close` write state only if the
slot's plug-in id matches the editor's. **Test:** two `Effect::Plugin` slots with different ids, a
`PlugWin` on slot 0 whose stand-in editor returns state "A"; `remove_picked_effects` on slot 0, then
`plug_service`: slot 0's `state` is not "A" and its params are unchanged.

### - [ ] 119. Rack edits in the panel leave automation on the wrong slot (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

Automation lanes are keyed `fx.<slot>.<path>`, and only MCP (`mcp_remap_automation`) calls
`Track::remap_fx_automation`. The panel's drag-to-move (`move_slot`, `src/rack.rs:1338`), Remove Effect
(`:1345`), Delete/Cut (`remove_picked_effects`, `:374`), Paste (`:406`, which shifts later slots) and
presets never remap. `track_signal` (`src/session.rs:2507`) skips a lane whose effect name no longer
matches, so a moved effect's automation goes silent; with two effects of the same kind they swap
automation.

**Fix:** call `remap_fx_automation` with the right index map in each of these paths, as the MCP tools
do. **Test:** two Delays, an envelope on `fx.0.time_ms`, the panel's move path (`move_slot` then
`rack_set`): the key is now `fx.1.time_ms` (as the MCP test at `src/tests_app.rs:4858`).

### - [ ] 120. `set_auto_param` does not clamp (Medium)

- **Status:** Fixed in part, see #185
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `set_auto_param` limits the names `safe_value` knows (`_ms`, feedback, room, decay, frequencies); every other automated setting is still unlimited: #185 (round 2, part 1).

`src/dsp.rs:772`: `Effect::set_auto_param` says it clamps the value to the parameter's range, but
`param_range(path, v)` widens the range to include `v`, so `v.clamp(lo, hi)` does nothing. The audio
thread calls it with envelope values straight from the session file (`src/session.rs:2508`,
`env_db(env, t0)`), which also gets around item 34's `sanitized()`. A keyframe `fx.0.time_ms = 1e12` on a
Delay: on play `DelayFx.len` becomes huge and the allocation on the audio thread ends the program; a
`feedback` keyframe of 5.0 makes the echo grow to infinity.

**Fix:** clamp against a fixed range (a `param_range` that does not widen) or the `AutoParam`'s
min/max; clamp envelope values when a session loads too. **Test:** `set_auto_param("time_ms", 1e12)` on
a Delay leaves `time_ms <= 2000`, and a render of a session with that keyframe finishes one block.

### - [ ] 121. An FFT Filter with an empty curve panics its editor (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/dsp.rs:5782`: `curve_editor` indexes `sorted[0]` and `sorted[sorted.len() - 1]` without a check.
The UI keeps at least two points, but `{"FftFilter":{"points":[]}}` from a session, a `.sesx`
`audiocraft` attribute or a preset arrives unchecked; the Graphic Phase Shifter refills empty curves
(`src/dsp.rs:3333`, `src/equi.rs:302`), the FFT Filter does not. Opening the effect's editor panics the
UI thread with unsaved work open.

**Fix:** with fewer than two points, reset to the flat default before drawing; sanitize on load (item
34). **Test:** `curve_editor` in an egui test harness with an empty list returns without panicking and
leaves two points.

### - [x] 122. DeHummer harmonics have no limit (Medium)

- **Status:** Fixed
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Limited on every load path (`Effect::sanitized`); DeHummer's own `make` still has no limit. Round 2, part 1.

`src/dsp.rs:3497`: `(1..=harmonics)` runs once per harmonic for the `u32` from the file (the UI caps it
at 10, `:1631`). The `f < rate * 0.45` filter skips filters but does not end the loop, so
`harmonics = 4294967295` spins about 4e9 times in `make`, on the UI thread and, under automation, on the
audio thread. A `freq` of 0 or below passes every filter and collects about 80 GB of `Biquad`s, ending
the program. NotchFilter `freqs` (`:3703`) has no length limit either.

**Fix:** `(1..=harmonics.min(10))` with `take_while(|f| *f < rate * 0.45)`, require `freq > 10` as the
UI preview does, cap NotchFilter at 6 frequencies. **Test:**
`Effect::DeHum{freq: 0.0, harmonics: u32::MAX, q: 30.0}.make(48000.0)` returns quickly and processes a
block unchanged.

### - [x] 123. Delay and Flanger feedback can reach 1.0 (Medium)

- **Status:** Fixed
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Feedback is limited for automation, MCP (to the knob range) and loads; `DelayFx` and `ModDelay` themselves still don't clamp, which matters only if a new way in appears. Round 2, part 1.

`param_range` gives `feedback` the default 0..1, MCP `set_effect` clamps only to that, and automation
uses it, while the UI stops at 0.95. `DelayFx` (`src/dsp.rs:4582`) and `ModDelay` (`:4771`) use `fb`
unclamped, unlike AnalogDelay (0.97) and Phaser (0.95). With `feedback = 1.0` echoes never decay; a
sustained input builds until it clips.

**Fix:** clamp `fb` to 0..0.95 in `DelayFx` and `ModDelay` (`make` and `retune`) and give `feedback` a
0..0.95 entry in `param_range`. **Test:** Delay with feedback 1.0, an impulse, then 30 s of silence: the
level after 10 s is below -40 dB.

### - [ ] 124. List settings get a 0..1 range (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); list entries end in a number, so `safe_value` never matches them either

`src/dsp.rs:276`: `param_range` looks only at the last path segment, which for list items is a number:
Graphic EQ `gains.N`, NotchFilter `freqs.N`, FFT Filter and Phase Shifter `points.N.0` / `points.N.1`
all fall to the default (0, 1), widened only to the current value. MCP `set_effect` clamps to it
(`src/mcp.rs:1480`) and automation uses it: an assistant cannot cut a Graphic EQ band (a flat band is
held to 0..1 dB), and a notch can only move down.

**Fix:** when the last segment is a number, decide the range from the parent field (gains -20..20 dB;
freqs and `points.N.0` 20..20000 Hz; `points.N.1` the curve's dB or degree range). **Test:** a default
Graphic EQ's `auto_params()` gives `gains.5` a min of -20 or less; `param_range("freqs.0", 1000.0)` is
(20, 20000).

### - [ ] 125. Apply bakes in a powered-off rack (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/rack.rs:688`: `apply_rack` never checks `f.rack_power`, and Apply is enabled whenever slots exist
(`:1439`). Playback treats a powered-off rack as neutral (`RackOpts::is_neutral`), so the person hears
no effects, presses Apply, and the file gets them anyway; the rack is then cleared.

**Fix:** with `!f.rack_power`, do nothing (or disable Apply with a tooltip); skip disabled slots as
`Chain::new` does. **Test:** `apply_rack` on a file with `rack_power = false` leaves `f.data` identical.

### - [ ] 126. Spectral edits hold the whole spectrum in memory (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/spectral.rs:431`: per channel `spec` keeps 2048 complex values every 512 samples (about 32 bytes
per audio sample, 8 times the audio), plus `weights` and `mask` of frames × 1025 cells. Silence or Heal
over an hour of 48 kHz stereo needs about 7 GB; a failed allocation ends the program with unsaved edits.
Same family as item 32.

**Fix:** process frames in a streaming overlap-add (only the frames Heal's neighbour search needs), or
call `audio::ensure_room` first and refuse with a message. **Test:** with a stand-in memory limit,
`apply` on a 1-hour selection returns an error instead of allocating.

### - [ ] 127. Huge pitch shifts and stretches ask for enormous memory (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/dsp.rs:5612`: in `pitch_range` a large negative shift makes f = 2^(semis/12) go to 0,
`pv_stretch` returns the input unchanged, `tmp.rate = (rate*f).round().max(1.0)` becomes 1 Hz, and
resampling 1 Hz to 48 kHz asks for frames × 48000 samples. `stretch_range` sizes `n_out + n + hs`
without a limit for a huge ratio (`:5436`). Reachable from
`audiocraft --batch in.wav --do process.pitch=-500` (`src/commands.rs:2317`, no range check): the
process aborts instead of printing an error.

**Fix:** limit semis to ±48 and the stretch ratio to about 0.1..10 in `pitch_range`, `stretch_range`
and `apply_step`, returning an error outside. **Test:** `apply_step(&mut d, "process.pitch=-500")`
returns Err and leaves `d` unchanged.

### - [ ] 128. Parametric EQ drag panics at a very low sample rate (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/equi.rs:547`: `ax.f(q.x).clamp(10.0, rate * 0.49)` has crossing bounds when `rate * 0.49 < 10`
(a file below about 20.4 Hz, which the WAV reader accepts; see item 40). Dragging a band panics.
AGENTS.md: avoid `clamp` with bounds that can cross.

**Fix:** `crate::audio::fit(ax.f(q.x), 10.0, rate * 0.49)`, as `Biquad::new` does. **Test:** the
band-drag frequency helper with rate 16.0 returns a value without panicking.

### - [ ] 129. The first plug-in touch scans every VST3 (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); also through MCP `get_effects` → `knobs()` → `plugins::info` at Read only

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

`src/plugdock.rs:963`: the thread keyboard hook returns 1 for `VK_SPACE` whenever focus is inside a
plug-in window, so the key never reaches the editor: "My Preset" becomes "MyPreset", and playback
toggles instead.

**Fix:** pass Space through when the focused child is a text control (its class, or `WM_GETDLGCODE`).
**Test:** a unit test of a helper that decides "swallow" from the window class; a manual check with a
plug-in that has a text field.

### - [ ] 132. Reattaching a background editor brings it to the front (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/plugdock.rs:269`: `plug_open` sets `active` to the new last index and
`self.plug_dock.active.min(len - 1)` keeps it there, against the comment ("keep the editor that was in
front there"). When a background editor's instance is replaced (rate change, rack rebuild), it jumps in
front.

**Fix:** remember the front editor by target and slot before the close and reopen, and restore `active`
to its new index. **Test:** with stand-in windows, `plug_reattach` on a non-front editor leaves
`front()` on the same (target, slot).

### - [ ] 133. Open editors clone racks and lock the engine every frame (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/plugdock.rs:478`: `plug_reattach` → `live_addr` → `live_place` → `rack_get` clones every slot
(plug-in state blobs included), `with_live_proc` takes the engine lock, and `slot_is_hosted` clones the
rack again, at least every 50 ms per open editor. Three editors with 500 KB of state each copy about
3 MB per frame and add three engine-lock takes competing with the output callback (item 2).

**Fix:** borrow the slots instead of cloning; check for a replaced instance only when the chain was
rebuilt (a generation counter in the engine). **Test:** count `rack_get` clones in one `plug_service`
with two open editors and nothing changed: none.

### - [ ] 134. Failed speech leaves its temporary WAV (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)

`src/speech.rs:199`: on Windows SAPI's `$fs.Open` creates the file before `Speak` can fail, and the
error return (`:206`) skips `remove_file`, against the doc comment ("removed even when loading fails");
the other platforms leave a partial espeak file when returning "No speech engine". Each failed try
leaves an `audiocraft-speech-<pid>-<n>.wav` in the temp folder.

**Fix:** remove the file in a guard (a `Drop` type around `out`) so every return path cleans up.
**Test:** with the engine command as a parameter, a stand-in that creates `out` and exits 1 leaves no
`out`.

### - [ ] 184. `safe_value` changes Phaser and Analog Delay feedback on load and in automation (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); MCP can never set a negative Phaser feedback (`param_range` 0..1, `safe_value` 0..0.95)

`src/dsp.rs:325` (item 34's fix): the new `safe_value` limits every `feedback` to 0..0.95. The Phaser's
knob runs -0.9..0.9 (`src/dsp.rs:1771-1778`) and its processor accepts -0.95..0.95
(`src/fx2.rs:47`); the Analog Delay's knob goes to 0.97 (`src/fx2.rs:126`). Every session load
(`sanitize_loaded` → `Effect::sanitized`) and every automation value (`set_auto_param`) now changes
them without a word: a Phaser saved at -0.6 reopens at 0, and Ctrl+S writes the 0 back, so the setting
is lost for good; a negative feedback lane plays flat at 0.

**Fix:** limit feedback per effect (a `ParamSafe` keyed by effect, or `fit(-0.95, 0.95)` for the Phaser
and `fit(0.0, 0.97)` for the Analog Delay), or cap only the upper end. **Test:** a Phaser at -0.6 and
an Analog Delay at 0.97 survive `Effect::sanitized()` and `set_auto_param` unchanged.

### - [ ] 185. Automation lanes are still unlimited outside `safe_value`'s names (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); for a lane already in the file, MCP `env_target` (`src/mcp.rs:2287`) limits values to the min and max stored in that file

`src/session.rs:1417`: `track_mix_auto` passes the lane's keyframes from the file unchanged, without
limiting them to the `AutoParam`'s min and max; `set_auto_param` (`src/dsp.rs:840`) limits only `_ms`,
`feedback`, `room`, `decay` and frequencies, although its doc comment says the value is clamped to its
range. A session with an `fx.0.ratio` lane at 0.1 on a Compressor: `Dynamics::process`
(`src/dsp.rs:4548`, `(env_db - threshold) / ratio`) gives a -10 dB signal at a -20 dB threshold a gain
of +90 dB. The result is finite, so the NaN filter lets it through, and with no output limiter (item 48)
it reaches the speakers at full scale.

**Fix:** clamp every lane's values to `[p.min, p.max]` in `track_mix_auto` (and in the MCP lanes); a
non-widening `param_range` for `set_auto_param`; `ratio.max(1.0)` in the Compressor's `make`, as the
Tube Compressor does (`src/fx2.rs:294`). **Test:** a session whose ratio lane holds 0.1 renders a block
with the ratio at 1 or more and the output at the input's level or below.
