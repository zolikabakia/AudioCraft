# Code review findings: Code quality

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 12. Clippy findings (Low)

- **Status:** Open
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
