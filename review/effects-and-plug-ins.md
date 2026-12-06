# Code review findings: Effects and plug-ins

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 3. Speech on Windows: curly quotes break out of the PowerShell string (Medium)

- **Status:** Fixed
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `ps_quote` doubles every single-quote character PowerShell accepts (`'`, U+2018 to U+201B), and the voice name and output path use it too; confirmed complete. Round 2, part 5.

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

### - [x] 118. A plug-in editor saves its state into another slot (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 240 and 274. Test: see #274
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Editors follow their plug-in by id (`follow_plugin`), but two copies of the same plug-in still swap state (#240), editors are still keyed by track index (#202), and the fix adds rack clones every frame (#254). Round 2, part 5.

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

### - [x] 119. Rack edits in the panel leave automation on the wrong slot (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `rack_set` moves every effect's automation with its instance (and drops a removed effect's lanes), for the panel, presets and assistants alike. Test: `tests_review::item119_automation_follows_its_effect`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

Automation lanes are keyed `fx.<slot>.<path>`, and only MCP (`mcp_remap_automation`) calls
`Track::remap_fx_automation`. The panel's drag-to-move (`move_slot`, `src/rack.rs:1338`), Remove Effect
(`:1345`), Delete/Cut (`remove_picked_effects`, `:374`), Paste (`:406`, which shifts later slots) and
presets never remap. `track_signal` (`src/session.rs:2507`) skips a lane whose effect name no longer
matches, so a moved effect's automation goes silent; with two effects of the same kind they swap
automation.

**Fix:** call `remap_fx_automation` with the right index map in each of these paths, as the MCP tools
do. **Test:** two Delays, an envelope on `fx.0.time_ms`, the panel's move path (`move_slot` then
`rack_set`): the key is now `fx.1.time_ms` (as the MCP test at `src/tests_app.rs:4858`).

### - [x] 120. `set_auto_param` does not clamp (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the rest (item 185) is fixed. Test: see #185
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

### - [x] 121. An FFT Filter with an empty curve panics its editor (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `curve_editor` turns a curve with fewer than two points into the flat default. Test: `tests_review::item121_curve_editor_survives_an_empty_curve`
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

### - [x] 124. List settings get a 0..1 range (Medium)

- **Status:** Fixed in part, see #292
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): a list item's range comes from its list: Graphic EQ bands -20..20 dB, notch and curve-point frequencies 20..20000 Hz, curve values -180..180. Test: `tests_review::item124_list_settings_get_their_lists_range`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:276`: `param_range` looks only at the last path segment, which for list items is a number:
Graphic EQ `gains.N`, NotchFilter `freqs.N`, FFT Filter and Phase Shifter `points.N.0` / `points.N.1`
all fall to the default (0, 1), widened only to the current value. MCP `set_effect` clamps to it
(`src/mcp.rs:1480`) and automation uses it: an assistant cannot cut a Graphic EQ band (a flat band is
held to 0..1 dB), and a notch can only move down.

**Fix:** when the last segment is a number, decide the range from the parent field (gains -20..20 dB;
freqs and `points.N.0` 20..20000 Hz; `points.N.1` the curve's dB or degree range). **Test:** a default
Graphic EQ's `auto_params()` gives `gains.5` a min of -20 or less; `param_range("freqs.0", 1000.0)` is
(20, 20000).

### - [x] 125. Apply bakes in a powered-off rack (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the rest (item 238) is fixed. Test: see #238
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `apply_rack` returns early with the rack off, but the panel then clears the rack with no undo (#238), and Apply now drops bypassed slots it never applied (#239). Round 2, part 5.

`src/rack.rs:688`: `apply_rack` never checks `f.rack_power`, and Apply is enabled whenever slots exist
(`:1439`). Playback treats a powered-off rack as neutral (`RackOpts::is_neutral`), so the person hears
no effects, presses Apply, and the file gets them anyway; the rack is then cleared.

**Fix:** with `!f.rack_power`, do nothing (or disable Apply with a tooltip); skip disabled slots as
`Chain::new` does. **Test:** `apply_rack` on a file with `rack_power = false` leaves `f.data` identical.

### - [x] 126. Spectral edits hold the whole spectrum in memory (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): a spectral edit checks the memory it needs first (`spectral::memory_needed`) and says to select a shorter stretch instead of ending the program. Test: none (needs a long file)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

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
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the EQ handle's frequency uses `audio::fit`, whose bounds may cross. Test: `tests_review::item128_214_crossed_bounds_do_not_panic`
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

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5), and worse: item 118's fix adds more rack clones per editor per frame (#254)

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
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/speech.rs:199`: on Windows SAPI's `$fs.Open` creates the file before `Speak` can fail, and the
error return (`:206`) skips `remove_file`, against the doc comment ("removed even when loading fails");
the other platforms leave a partial espeak file when returning "No speech engine". Each failed try
leaves an `audiocraft-speech-<pid>-<n>.wav` in the temp folder.

**Fix:** remove the file in a guard (a `Drop` type around `out`) so every return path cleans up.
**Test:** with the engine command as a parameter, a stand-in that creates `out` and exits 1 leaves no
`out`.

### - [x] 184. `safe_value` changes Phaser and Analog Delay feedback on load and in automation (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `safe_value` keeps any stable feedback (-0.97..0.97), so a Phaser's negative feedback and an Analog Delay at 0.97 survive. Test: `tests_review::item184_safe_values_keep_real_settings_and_stop_wild_ones`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/dsp.rs:325` (item 34's fix): the new `safe_value` limits every `feedback` to 0..0.95. The Phaser's
knob runs -0.9..0.9 (`src/dsp.rs:1771-1778`) and its processor accepts -0.95..0.95
(`src/fx2.rs:47`); the Analog Delay's knob goes to 0.97 (`src/fx2.rs:126`). Every session load
(`sanitize_loaded` → `Effect::sanitized`) and every automation value (`set_auto_param`) now changes
them without a word: a Phaser saved at -0.6 reopens at 0, and Ctrl+S writes the 0 back, so the setting
is lost for good; a negative feedback lane plays flat at 0.

**Fix:** limit feedback per effect (a `ParamSafe` keyed by effect, or `fit(-0.95, 0.95)` for the Phaser
and `fit(0.0, 0.97)` for the Analog Delay), or cap only the upper end. **Test:** a Phaser at -0.6 and
an Analog Delay at 0.97 survive `Effect::sanitized()` and `set_auto_param` unchanged.

### - [x] 185. Automation lanes are still unlimited outside `safe_value`'s names (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): every automation lane is kept in its own range where it plays (on/off lanes in 0..1), and a ratio never goes below 1:1. Test: `tests_review::item184_safe_values_keep_real_settings_and_stop_wild_ones`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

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

### - [x] 238. Apply with the rack off wipes the rack (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `apply_rack` returns whether it applied; the panel clears the rack only then, and Apply is disabled with the rack off. Test: `tests_review::item238_apply_with_the_rack_off_keeps_the_rack`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/rack.rs:1453`: item 125's fix makes `apply_rack` return early when the power is off, but the panel
still runs `slots.clear()` right after the call (`:1454`); the check at `:1470-1479` then finds the
stored rack changed and calls `rack_set(t, [], Some("Remove Effect"))`, and a File rack records no
history. With [Reverb, Compressor] and the power off, Apply says "nothing to apply" and the rack is
empty for good. The item 125 test calls `apply_rack` directly and checks only `f.data`.

**Fix:** `apply_rack` returns whether it applied anything; clear `slots` only then; disable Apply (with a
tooltip) when the power is off. **Test:** drive `effects_rack` in the egui harness with `rack_power =
false`, click Apply: `f.rack` keeps its 2 slots.

### - [x] 239. Apply drops bypassed slots it never applied (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Apply removes only the slots it applied; bypassed ones stay. Test: `tests_review::item239_apply_keeps_bypassed_effects`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/rack.rs:727`: item 125's fix applies only enabled slots (`:697`), but `f.rack.clear()` removes every
slot, bypassed ones included, and `f.push` keeps only the audio in history. [EQ (on), Reverb (bypassed,
carefully tuned)]: Apply bakes the EQ and the Reverb disappears without having been applied; Undo
restores the audio but not the rack.

**Fix:** `f.rack.retain(|s| !s.enabled)` instead of `clear()`, or keep the rack in the undo step.
**Test:** `apply_rack` on one enabled and one disabled slot leaves the disabled one in `f.rack`.

### - [x] 240. Plug-in editors confuse two copies of the same plug-in (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 274. Test: see #274
- **Fixed:** 2026-12-04, commit `ff4c6c64`: every `EffectSlot` has an instance id (`uid`, never saved, new on paste); editors follow it. Test: `tests_review::item240_editors_follow_their_instance_and_track`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #274

`src/plugdock.rs:267`: `follow_plugin` matches by plug-in id only; if the editor's old slot now holds
another instance with the same id (after a reorder, remove or paste), or a slot is replaced and exactly
one other slot has that id, the editor stays on the wrong instance: its polled edits (`:550-571`) and
its state on close (`:408-420`) go there. Rack [FabFilter Q (A), FabFilter Q (B)] with A's editor open,
drag A below B: A's knob turns overwrite B, and on close A's state is written into B; after save and
reopen B has A's settings and A has lost its edits.

**Fix:** track the instance, not the id: a stable unique id per `EffectSlot` (serde default), stored in
`PlugWin` and matched on. **Test:** rack [P(X, "A"), P(X, "B")], a `PlugWin` on slot 0, swap the slots,
`plug_service` and `plug_close`: slot 0 (B) keeps "B".

### - [x] 241. FFT Filter latency leaves out the linear-phase delay (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the FFT Filter reports its taps' centre delay as well as the convolver block. Test: `tests_review::item241_latent_effects_report_their_whole_delay`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:913`: `Fir::latency` returns only the convolver block (512), while the linear-phase taps are
centred at `n/2 = 511` (`:884-890`), adding 511 samples of group delay (the test at
`src/tests.rs:3434` shows output = Σ taps[k]·x[t−k] after `lat`). Applying a flat FFT Filter shifts the
selection 10.6 ms (48 kHz) later, losing its last 511 samples; on a track it plays 10.6 ms late, and a
Mix below 100 % comb-filters.

**Fix:** `self.conv.latency() + self.taps.len() / 2`, included in `tail`. **Test:** a flat FFT Filter
applied to an impulse at frame 1000 leaves it at frame 1000.

### - [x] 242. Auto Pitch has 1024 samples of unreported latency (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Automatic Pitch Correction reports half its delay line. Test: `tests_review::item241_latent_effects_report_their_whole_delay`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx3.rs:338`: at rest `phase` stays 0 when `ratio` is 1, head 1 has gain sin²(0) = 0, and head 2
reads at `d = 0.5·2046 + 1 = 1024` (`:382-396`); `AutoPitch` does not override `latency()`. A vocal with
Auto Pitch plays 21 ms late against the band, Apply moves audio 1024 samples later, and a Mix below
100 % comb-filters.

**Fix:** return `size / 2` from `latency()`, or centre the read heads on that delay. **Test:** an impulse
at 2000 through `AutoPitch::new(48000, 2, …)` peaks at 2000 + `latency()`.

### - [x] 243. Reverb damping and effect mix/width are unlimited on load (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `safe_value` keeps damping and mix in 0..1 and width in 0..3. Test: `tests_review::item184_safe_values_keep_real_settings_and_stop_wild_ones`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/dsp.rs:4722`: item 34's `safe_value` (`:320-331`) doesn't cover `damping`. Freeverb uses
`damp = damping*0.4` in `store = y*(1-damp) + store*damp` (`:4666`); with damp above 1, or damping below
0 (comb loop gain `(1-damp)*fb` above 1), the comb is unstable. `{"Reverb":{"room":0.5,"damping":5.0,…}}`
turns the track into full-scale noise within a few hundred ms. The `mix` and `width` of Reverb, Delay and
Distortion are unlimited gains too. Automation's path is item 185; file loads are not covered by it.

**Fix:** add `damping` (0..1) and the mix/width ranges to `safe_value`, or clamp in `Freeverb::new` as
`StudioReverb::new` does (`src/fx2.rs:981-983`). **Test:**
`Effect::Reverb{damping: 5.0,..}.sanitized().make(48000)` on an impulse then 2 s of silence stays finite
and below 1.0.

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

### - [ ] 245. flite gets the text without `-t` (to confirm) (Low)

- **Status:** Open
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
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `ParamInfo::clamp` uses max/min on ordered ends (no `clamp`), and the CLAP registry swaps reversed ranges and makes a non-finite one 0..1. Test: `tests_review::item246_crossed_parameter_ranges_do_not_panic`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/plugins.rs:578`: `param_widget` calls `pi.to_normalized(*v)` and `params_ui` calls `pi.format(v)`
(`:539`), both through `ParamInfo::clamp` → `v.clamp(self.min, self.max)`; the CLAP registry copies the
plug-in's min/max unchecked (`vendor/soundcraft-clap-host/src/registry.rs:148-149`), unlike the VST3 one.
A buggy CLAP plug-in with min 1.0, max 0.0 (or NaN) panics AudioCraft when Generic Controls open. Same
root cause as item 214. AGENTS.md: no `clamp` whose bounds can cross.

**Fix:** sanitise ranges where `plugins::info` hands them out (swap reversed; non-finite → 0..1), or use
`audio::fit`. **Test:** a `ParamInfo{min: 1.0, max: 0.0}` through `param_widget` (egui test context)
returns without panicking.

### - [x] 247. Phase Correction jumps its delay without a crossfade (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): Phase Correction reads a fixed ring and crossfades over 256 samples to a new delay. Test: `fx3::tests::phase_correction_fades_between_delays`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx3.rs:722`: the delay line is trimmed to `delay + 1` and outputs 0 until it refills (`:726-731`);
when the lag grows the leading channel goes silent that many samples, when it shrinks samples are
skipped. The lag is re-measured every 4096 samples (`:712-715`) and wanders by a sample or two: stereo
room mics at about 37 samples tick every ~85 ms.

**Fix:** a fixed ring of `max + 1` read at the new delay with a short crossfade. **Test:** a 1 kHz sine
with the right channel 37 samples late, `lag` forced 0→37→36: no sample-to-sample jump above the input's
largest step.

### - [ ] 248. Click Remover has no look-ahead at block edges (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:1709`: with no latency, a click in the last 2 samples of a block (`while i < n - 2`,
`:1676`) is found only in the next block, whose repair rewrites history already output; the local
average (`:1678`) sees less future near the block end. A click at the end of a 512-frame playback block
is heard unrepaired while Apply (4096-frame blocks) repairs it.

**Fix:** report a latency (e.g. 128), hold that much back and repair before output. **Test:** the same
signal in 512 and 4096 blocks gives identical output after the reported latency.

### - [ ] 249. Graphic EQ automation through 0 dB rebuilds the bank (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:793`: `graphic_bank` drops bands with |gain| ≤ 0.01, and `Bank::retune` refuses a different
filter count (`:744-746`), so the processor is rebuilt on the audio thread and every filter's memory
resets; `glides_when_automated` caches "glides" by effect name and doesn't see this. Notch and DeHummer
filter counts do the same. A lane sweeping `gains.3` from −6 to +6 dB clicks at the crossing.

**Fix:** keep every band in the bank (a 0 dB peak passes through), so the count never changes. **Test:**
`retune` between banks from gains [0,…] and [0.5,…] returns true.

### - [ ] 250. Reverb early-reflection taps overrun the line at high rates (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:1026`: taps reach `41 ms × 1.5` = 11 808 samples at 192 kHz but the line holds
`predelay + 6401` (`:975`, `:1014`), and `d.min(len - 1)` piles the late taps on one point: four of six
early reflections collapse into one echo at ~33 ms.

**Fix:** size the line from the largest tap (`taps.max + pre_len + 1`). **Test:** at 192 kHz every tap
index is below `len - 1`.

### - [ ] 251. Convolution cache keyed by unmapped `kind` (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx2.rs:1166`: `synthetic_ir` maps every `kind >= 4` to the cathedral (`:1057`), but `preset_parts`
caches `(rate, kind)` and never evicts: a session or MCP setting kinds 5, 6, 7, … builds and keeps
several MB of spectra each, per rate.

**Fix:** map `kind` to 0..=4 before building the key; add `kind` to `safe_value`. **Test:**
`Arc::ptr_eq(&preset_parts(48000.0, 4), &preset_parts(48000.0, 200))`.

### - [x] 252. Opening an old Phase Shifter converts it lossily (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): an older Phase Shifter setting is shown as a curve but kept until the curve is edited. Test: none (window)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/dsp.rs:3402`: a setting with no curve (left/right degrees) becomes a curve shifting both channels by
`right_deg - left_deg` (channel stays "Both"), losing the L/R difference, and `ch = true` stores it. An
older session with L +90°, R −90° (180° apart) becomes −180° on both channels just by opening its
window.

**Fix:** keep the empty-curve setting until the curve is edited, or convert to the same per-channel
result. **Test:** `ui()` on such an effect with no interaction leaves it unchanged.

### - [x] 253. `apply_rack` slices `c[a..b]` without `span` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `apply_rack` limits the range with `span` first. Test: `tests_review::item253_rack_apply_past_the_end_does_not_panic`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/rack.rs:711`: `f.range()` (`src/app.rs:505`) limits only `b` to the frame count, and the gain and
mix loops (`:711-723`) slice `c[a..b]` directly while `apply_chain` uses `d.span`. A selection starting
past the end (e.g. a marker range from the Markers panel, `src/panels.rs:865`) gives a > b and Apply
panics.

**Fix:** `let (a, b) = d.span(a, b)` first. **Test:** `apply_rack` with `selection = Some((dur + 1.0, dur
+ 2.0))` returns without panicking.

### - [ ] 254. `follow_plugin` clones the rack every frame (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/plugdock.rs:524`: each frame `follow_plugin` calls `plugin_id_at` (one `rack_get`, cloning every
slot with plug-in state blobs) and often a second `rack_get`, on top of item 133's clones: three editors
on 500 KB states copy about 3 MB more per frame while idle.

**Fix:** borrow the slots (`rack_slots(&self, t) -> Option<&[EffectSlot]>`) instead of `rack_get`.
**Test:** count `rack_get` calls in one `plug_service` with two editors and no rack change: none.

### - [ ] 255. Loudness Meter readings don't follow BS.1770 (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/fx3.rs:130`: "True Peak" is the sample peak (no oversampling); "Integrated" has only the −70 LUFS
absolute gate, not the −10 LU relative one, over non-overlapping 100 ms blocks instead of 400 ms blocks
with 75 % overlap; the peak hold decays ×0.97 per buffer, so it depends on block size. Speech with quiet
passages reads several LU low, and inter-sample peaks above 0 dBTP read below 0.

**Fix:** rename to "Sample Peak" or oversample 4×; add the relative gate over 400 ms blocks; decay by
time. **Test:** a −23 LUFS reference with quiet passages reads −23 ± 0.5 Integrated.

### - [ ] 256. Noise reduction delay note is wrong (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/dsp.rs:3518`: the note says about 40 ms, but the processor reports 2·2048 − 512 = 3584 samples (75 ms
at 48 kHz, `src/fx2.rs:1594`).

**Fix:** compute the note from `latency()` and the rate. **Test:** the note for 48 kHz says 75 ms.

### - [ ] 257. Rack Apply and effect clipboard actions are not commands (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 5, effects)

`src/rack.rs:1446`: Apply (`apply_rack`, `:1446-1455`) and Copy/Cut/Paste/Remove Effects (`:1249-1269`,
dispatched from `src/layout.rs:551-597`) are called directly, so they are missing from
docs/COMMANDS.md, the batch runner and MCP `run_command`, and can't be bound to a shortcut. AGENTS.md:
every feature is a command runnable through `App::exec`.

**Fix:** register `rack.apply`, `rack.copy_effects`, `rack.cut_effects`, `rack.paste_effects`,
`rack.remove_effects` and call them through `App::exec`. **Test:** `commands::find("rack.apply")` is Some
and `exec` runs it.

### - [ ] 263. Automatic Phase Correction shifts a short selection by -5 ms (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/procs.rs:136`: when `2 * maxlag >= len` the correlation loop never runs, so every lag scores 0.0;
the first lag (`-maxlag`) beats `f32::MIN`, is kept and applied. Select 8 ms of a stereo file at 48 kHz
(384 frames, maxlag 240) and run Effects > Automatic Phase Correction: "right channel moved -240
samples", and R is delayed by 5 ms.

**Fix:** return 0 when `len <= 2 * maxlag` (or score only lags with enough overlap) and update `best`
only for a measured lag. **Test:** `phase_correct` on a 300-frame stereo selection with identical
channels returns 0 and leaves the data unchanged.

### - [x] 274. Swapped plug-in copies with equal settings: editor drives the other copy (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: rebuild decisions compare instance ids too (`dsp::same_instances`); `Chain::update` moves each running processor with its own instance. Test: `tests_review::item274_swapped_equal_instances_are_a_change`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/dsp.rs:4184`: the new `PartialEq` for `EffectSlot` leaves out `uid`, and `Engine::set_rack`
(`if self.rack_slots != slots`) and the multitrack chain cache rebuild only on a difference. Two
copies of one sampler with `state: None` and the same params: load a sample in A's window, drag A
below B. The editor moves to slot 1, but the live chain's slot 1 is still B's instance;
`plug_reattach` and `with_live_proc(t, 1)` then put A's state onto B's running instance.

**Fix:** include `uid` (or compare uid lists) when the engine decides whether to rebuild a chain;
settings-only comparisons keep `PartialEq`. **Test:** swapping two equal slots changes the engine's
chain order (`rack_slots` uids follow), and the editor's live processor is its own instance.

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

### - [x] 276. Saving skips plug-in editors whose slot moved (Medium)

- **Status:** Fixed in part, see #286
- **Fixed:** 2026-12-04, commit `c11a0041`: `plug_flush_states` follows each editor's track and slot before storing its state. Test: `tests_review::item276_flush_follows_a_moved_slot_before_storing`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/plugdock.rs:265`: `plug_flush_states` checks `slot_uid_at(w.target, w.slot) != Some(uid)` but
never calls `follow_target`/`follow_slot`, which only run in the frame loop (it returns early while
minimized). With AudioCraft minimized, an assistant runs `remove_track 0` or `move_effect` and saves:
the editor's state is not flushed, and the sample loaded in its window is missing from the session.

**Fix:** in the flush, find each window's place with `follow_target` and `follow_slot` (and store it)
before reading the state. **Test:** move the editor's slot, then save without a frame: the saved slot
holds the editor's state.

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

### - [x] 279. Export and Apply miss an open plug-in editor's state (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: `plug_flush_states` runs before Apply, export renders (`mix_job_source`), Bounce and the video export's mix. Test: `tests_review::item279_a_mixdown_takes_the_open_editors_state`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/rack.rs:723`: item 244's flush covers Save, Copy and Cut only. `apply_rack` passes `slots` to
`apply_chain`, and the mix render builds `Chain::new(&t.rack, rate)` from stored state. Load a sample
in a sampler's window (editor open), then Export > Multitrack Mixdown: the file has the plug-in
without the sample, though playback had it.

**Fix:** call `plug_flush_states()` at the start of export, mixdown, bounce and `apply_rack`.
**Test:** with a fake editor holding new state, a mixdown render uses it.

### - [x] 286. Export and Apply mark the session changed (editor states flushed into the racks) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): renders read the editors' states into a copy (`session_for_render`, `with_states`); Apply into the applied slots only; no rack or changed mark is touched. Test: `tests_review::item279_a_mixdown_takes_the_open_editors_state`
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/export.rs:480` (also `extras.rs:1017`, `filecmds.rs:1253`, `rack.rs:702`): these now run
`plug_flush_states()`, which writes every open editor's state back with `rack_set`; for track and
master racks that calls `s.touch()` and `refresh_mix`. A saved session with one VST3 editor open whose
state changes on every read: Export > Multitrack Mixdown gives it the changed mark and closing asks to
save (item 278's symptom). The flush walks every window, so a Waveform Apply changes the session's racks too.

**Fix:** for renders, put editor states into the snapshot or copy (as `copy_effects` does with
`editor_state`), not into the live rack. **Test:** a mixdown with a fake open editor leaves the session
unchanged and renders the editor's state.

### - [ ] 292. FFT Filter points accept +180 dB (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/dsp.rs:294`: the range rule gives every `points.N.1` -180..180, meant for the Phase Shifter's
degrees; FFT Filter points are gains (editor range -60..+20 dB), and `safe_value` has no limit for a
leaf named "1". MCP `set_effect` `points.2.1` = 180 on an FFT Filter is stored, the FIR gets +180 dB at
that frequency and the output hits the ±4 safety clip: an exported file at full-scale distortion.

**Fix:** pick the range by effect (FFT Filter -60..20, Phase Shifter ±180 or ±360) and limit it in
`safe_value`/`set_auto_param`. **Test:** setting an FFT Filter point to 180 stores 20.
