# Code review findings: Code quality

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 12. Clippy findings (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the clippy fix list is worked through: `cargo clippy --all-targets` reports no warnings on Windows or Linux. Test: clippy in CI
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present

The Review workflow's clippy run finds about 430 lints in the project's own code. Most are style
(`collapsible_if` 201, `borrow_deref_ref` 86). Worth a look:

- `clippy::neg_cmp_op_on_partial_ord` (8, e.g. `src/engine.rs:586`): `!(a < b)` is true when a
  value is NaN. Check each one means that; write `a.partial_cmp(&b) != Some(Less)` or test
  `is_nan()` explicitly.
- `dead_code` (8, `src/assoc.rs`): Windows-only code compiled on Linux. Put it under
  `#[cfg(windows)]` so the other builds don't carry it.
- `clippy::approx_constant` at `src/tests.rs:950`: clippy treats it as an error. Use
  `std::f32::consts::FRAC_1_SQRT_2` instead of the typed-out value.
- `clippy::drop_non_drop` at `src/plugdock.rs:369`: a false alarm. `drop(embed)` matters on
  Windows, where `embed` is the editor's container; on Linux it has nothing to drop. Add
  `#[allow(clippy::drop_non_drop)]` with that comment.
- `clippy::manual_clamp` (2), `clippy::int_plus_one`, `clippy::excessive_precision`: small, check
  each.

The full list with locations is in the issue "Automated review: fix list (main)".
`cargo clippy --fix --allow-dirty` applies the mechanical ones; run the tests after.

### - [x] 190. `even_out`'s doc comment moved onto `REC_CHUNK` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the doc comment is back above `even_out`. Test: none needed
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/engine.rs:791`: item 1's fix inserted `REC_CHUNK` and `RecBuf` between `even_out` and its doc
comment, so "Gives every channel of a take the first channel's length: cut, or padded with silence."
documents the constant and `even_out` (`:921`) has none.

**Fix:** move the line back above `pub fn even_out`. **Test:** none needed (`cargo doc` shows it).

### - [x] 301. Doc comments moved onto the wrong items (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): each doc comment is back on its own item (`without`, `safe_out`, `relative`, `resolve`, `PluginProc`, `AutoPitch`, `spectral::apply`, `auto_heal`, `mcp_call`, `describe_call`); the stray lines above `note_changes` and `shutdown` are gone. Test: none (a read of the listed places)
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/audio.rs:81` (`without_ranges` gets `without`'s doc), `engine.rs:845` (`device_channels` gets
`safe_out`'s), `library.rs:52` and ~103 (`dot_slash`, `network_host`), `plugins.rs:389`
(`MAX_PLUGIN_LATENCY` takes `PluginProc`'s), `fx3.rs:219` (`AUTO_PITCH_LINE`), `spectral.rs:391`
(`memory_needed`), `procs.rs:237` (`can_auto_heal`), `mcp.rs:1232`, 2666, ~1969 (`mcp_forget_rack_picks`,
`tool_args`, a stray line on `note_changes`). Hover help and rustdoc mislead; no runtime effect.

**Fix:** move each doc back onto its own item. **Test:** none (clippy's `doc_lazy_continuation`
and a read of the listed places).
