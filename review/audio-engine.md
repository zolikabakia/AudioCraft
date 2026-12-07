# Code review findings: Audio engine

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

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
