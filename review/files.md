# Code review findings: Files: open, import, export

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 97. Video audio import doubles memory unchecked (Medium)

- **Status:** Fixed in part, see #317
- **Fixed:** 2026-12-05, commit `8617e7b0`: the memory is checked before a video's sound is read, and samples are deinterleaved as they arrive (no second full copy). Test: none (needs a long video)
- **Note:** 2026-12-07 19:52 UTC: code review: one part (up to two minutes) is read straight into the channels, but longer videos are decoded in parts that are all kept while the joined channels are reserved at full length: two copies again at the join (#317).
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:732`: `stream_audio_part` reads all of FFmpeg's f32 output into `bytes`, then builds the
channel `Vec`s beside it (2x at the peak), without `ensure_room`. A 3-hour 7.1 film on a 16 GB machine
aborts instead of reporting it.

**Fix:** deinterleave each read straight into the channels, `ensure_room(duration * rate * channels * 4)`
first, and stop with an error past it. **Test:** an over-budget fake reader returns an error; peak
memory stays near 1x.

### - [ ] 231. Open Append freezes and can run out of memory (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): Open Append checks the memory for the whole result first (`append_bytes`, `ensure_room`) and builds it once (`append_all`, no growing copies); still open: the files are decoded on the interface thread. Test: `tests_review::item231_append_all_checks_and_builds_once`
- **Note:** 2026-12-07 13:03 UTC: the fixed part (memory check, one build) is proven by its test (passes); decoding on the interface thread stays open.
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/filecmds.rs:932`: every file is decoded on the interface thread, all are kept in memory, then
joined with a fold where each `append` clones the growing result: peak memory is the files plus two
copies of the result, with no `ensure_room` for the total. Ten one-hour stereo 96 kHz WAVs (about 27 GB
as f32) on a 32 GB machine each pass their own check, then the joining aborts.

**Fix:** decode on the import worker, `ensure_room` for the summed length, build the result once with
`reserve_exact` and `extend_from_slice`. **Test:** an append whose total exceeds the memory budget
returns an error.

### - [ ] 317. Long videos still hold their sound twice while the parts are joined (Low)

- **Status:** Open
- **Found:** 2026-12-07, branch `review/verify-chunks` (code review while verifying item 97)

`src/video.rs:741-771`: a video longer than 120 s is decoded in up to six parts at once; every
part's channels are kept in `pieces` until all have finished, then `ch` is reserved at the whole
length (`Vec::with_capacity`) and each part is copied in. At the first copy the parts and the
joined channels are both in memory: about twice the sound, while `stream_audio` checked room for
1.1 times it (`ensure_room`). A two-hour 48 kHz 6-channel film (about 8 GB as f32) needs about
16 GB at the join.

**Fix:** have each part write into its own range of the final channels (allocate `ch` once, split
it with `split_at_mut` per part, and have `stream_audio_part` fill a slice), or join part by part,
dropping each as it is copied, without reserving the whole length first. **Test:** the join of
parts never holds more than one copy (count the bytes allocated while joining stand-in parts).
