# Code review findings: Effects and plug-ins

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 38. Some effects allocate on the audio thread every block (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): no built-in effect allocates once playing (two channels): `ensure` builds its default only when entries are missing (it built a `vec!` every block for the EQ banks, Phaser, reverbs and the suites), and the Convolver, Click Remover, the DeNoise family, Automatic Pitch Correction (`DiffScratch`), Automatic Phase Correction (`LagScratch`, plans kept) and the Graphic Phase Shifter keep their working buffers; still open: craft-libs effects on more than two channels build a list of channel slices per block. Test: `tests_review::item38_effects_allocate_nothing_while_playing` (every built-in effect, 2 s of warm-up, then 2 s under a counting allocator)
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

### - [x] 129. The first plug-in touch scans every VST3 (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): `plugins::configure` registers the user's VST3 folders with the host (`register_folders` → `set_user_dirs`) without scanning, and takes them from the app's preferences (`prefs::set_live` → `set_wanted_folders`) instead of re-reading the file; the saved plug-in list keeps each VST3's bundle path, and before the first use of a VST3 with nothing scanned, AudioCraft reads only that bundle and gives the host its descriptor (`soundcraft_vst3_host::remember`; the host's `find_descriptor` uses it before any scan and falls back to the full scan when the plug-in moved); a full scan runs only on Scan/Rescan or a folder added in the Plug-in Manager. Test: `tests_review::item129_first_vst3_use_scans_nothing` (host scan counter: registering folders and finding a remembered plug-in scan nothing; an unknown one scans once; the saved list keeps and reads back VST3 paths, older lists without paths fall back)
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

### - [x] 130. Meter windows show whichever instance ran last (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): each Loudness Meter and Automatic Pitch Correction keeps its own readings (`fx3::Readings`); the rack window shows the playing instance of its slot and the effect dialog its preview's (`show_readings`), and an offline render's copy is never shown; `reset_loudness` makes every meter start afresh. Test: `tests_review::item130_each_meter_reads_its_own_sound`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/fx3.rs:15`: the Loudness Meter and Auto Pitch readings are process-wide statics
(`LOUD_M/S/I/PK`, `PITCH_CENTS`) written by every running instance and by offline renders (Apply,
Export, Bounce, pre-render). Two meters, or a meter on the Master and on a track, flicker between each
other's values; the integrated loudness is meaningless.

**Fix:** keep readings per instance (an `Arc<Atomic…>` handed to the UI through `with_live_proc`) and
don't publish from offline renders. **Test:** two `LoudnessMeter` instances fed different levels each
report their own reading.

### - [x] 131. Space can't be typed into plug-in text fields (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): the keyboard hook lets Space through when the focused window is a text field (`plugdock::is_text_field`: Edit, RichEdit and Windows Forms edit classes, or a control answering `WM_GETDLGCODE` with `DLGC_HASSETSEL`); everywhere else in an editor Space still plays and stops; a manual check with a real plug-in's text field is still to do. Test: `tests_review::item131_space_goes_to_plugin_text_fields`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5)

`src/plugdock.rs:963`: the thread keyboard hook returns 1 for `VK_SPACE` whenever focus is inside a
plug-in window, so the key never reaches the editor: "My Preset" becomes "MyPreset", and playback
toggles instead.

**Fix:** pass Space through when the focused child is a text control (its class, or `WM_GETDLGCODE`).
**Test:** a unit test of a helper that decides "swallow" from the window class; a manual check with a
plug-in that has a text field.

### - [x] 132. Reattaching a background editor brings it to the front (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): `plug_reattach` remembers the front editor by its rack and slot before closing and reopening the replaced ones, and puts it in front again (`PlugDock::keep_front`). Test: none (needs open plug-in editors)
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
- **Note:** 2026-12-07 13:03 UTC: the fixed part (no rack copies per frame) is proven by its test (passes); the lock taken every 50 ms stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5), and worse: item 118's fix adds more rack clones per editor per frame (#254)

`src/plugdock.rs:478`: `plug_reattach` → `live_addr` → `live_place` → `rack_get` clones every slot
(plug-in state blobs included), `with_live_proc` takes the engine lock, and `slot_is_hosted` clones the
rack again, at least every 50 ms per open editor. Three editors with 500 KB of state each copy about
3 MB per frame and add three engine-lock takes competing with the output callback (item 2).

**Fix:** borrow the slots instead of cloning; check for a replaced instance only when the chain was
rebuilt (a generation counter in the engine). **Test:** count `rack_get` clones in one `plug_service`
with two open editors and nothing changed: none.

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
