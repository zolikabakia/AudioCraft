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
