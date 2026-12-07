# Code review findings: Code quality

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 190. `even_out`'s doc comment moved onto `REC_CHUNK` (Low)

- **Status:** Fixed in part, see #316
- **Fixed:** 2026-12-05, commit `8617e7b0`: the doc comment is back above `even_out`. Test: none needed
- **Note:** 2026-12-07 13:03 UTC: the comment went missing again: item 302's fix put `cut_lead` between it and `even_out` (#316).
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 1, audio engine)

`src/engine.rs:791`: item 1's fix inserted `REC_CHUNK` and `RecBuf` between `even_out` and its doc
comment, so "Gives every channel of a take the first channel's length: cut, or padded with silence."
documents the constant and `even_out` (`:921`) has none.

**Fix:** move the line back above `pub fn even_out`. **Test:** none needed (`cargo doc` shows it).

### - [x] 316. `even_out`'s doc comment is on `cut_lead` again (item 302's fix) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): the doc line is back above `pub fn even_out`; `cut_lead` keeps only its own. Test: none (comment only; read)
- **Found:** 2026-12-07, branch `review/verify-low` (verifying item 190)

`src/engine.rs:1251`: item 302's fix added `cut_lead` between `even_out` and its doc comment, so
`cut_lead`'s doc starts with "Gives every channel of a take the first channel's length: cut, or
padded with silence." and `even_out` (`:1266`) has none: item 190 again.

**Fix:** move that line down above `pub fn even_out`. **Test:** none (comment only; read).
