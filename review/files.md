# Code review findings: Files: open, import, export

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 15. Every MP3/AAC export uses the same temporary WAV (Medium)

- **Status:** Fixed
- **Note:** 2026-12-07 01:46 UTC: read: each export's temporary WAV is named with the process id and a counter (`src/audio.rs`); not tested, it needs FFmpeg to encode.
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Each MP3/AAC export gets its own temporary WAV; confirmed complete by round 2, part 1.

`src/audio.rs:968`: the FFmpeg input is `temp_dir()/audiocraft-export-<pid>.wav`, the same name
for every export of the process. A background export to MP3 (`src/export.rs:521`/`:535`) and a
foreground Save As MP3 (`src/app.rs:2514`, used while `export_job` is busy) overlap: the second
overwrites the file the first FFmpeg is reading, then deletes it. The first export fails or
encodes the wrong audio.

**Fix:** a unique name per call (pid plus an `AtomicU64` counter, or a file created with
`create_new`), removed on every path. The `.partial.<ext>` output next to the target should also
not take over an existing file of that name. Test: two saves on two threads at once, each output
decodes to its own audio.

### - [x] 97. Video audio import doubles memory unchecked (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the memory is checked before a video's sound is read, and samples are deinterleaved as they arrive (no second full copy). Test: none (needs a long video)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:732`: `stream_audio_part` reads all of FFmpeg's f32 output into `bytes`, then builds the
channel `Vec`s beside it (2x at the peak), without `ensure_room`. A 3-hour 7.1 film on a 16 GB machine
aborts instead of reporting it.

**Fix:** deinterleave each read straight into the channels, `ensure_room(duration * rate * channels * 4)`
first, and stop with an error past it. **Test:** an over-budget fake reader returns an error; peak
memory stays near 1x.

### - [x] 98. Export bit rate ignored (Medium)

- **Status:** Fixed
- **Note:** 2026-12-07 01:46 UTC: read: the chosen kbps reaches FFmpeg's `-b:a` (`save_with_meta_kbps`); not tested, it needs FFmpeg to encode.
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The chosen bit rate is used; confirmed complete by round 2, part 1.

`src/export.rs:458`: `ExportOpts.kbps` (96-320, `src/dialogs.rs:901`) is only used for the size
estimate; `JobTarget::File` has no bit rate and `save_with_meta` hard-codes `-b:a 256k`
(`src/audio.rs:975-979`). A 96 kbps podcast export comes out 2.7x larger than shown.

**Fix:** carry `kbps` in `JobTarget::File` to `save_with_meta`. **Test:** a 128 kbps export reads back at
128 kb/s.

### - [x] 117. A replaced session's files stay open (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 219) is fixed; files a session brought in close with it (item 259). Test: see #219
- **Found:** 2026-12-03, commit `60a7cea5` (reported by the user; cause found by reading the code)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. A replaced session's media close, except on New Session's failed-folder branch (#219). Round 2, part 4.
- **Re-checked:** 2026-12-04, round 2, part 6: the fix also closes files the user opened and is editing, see #259

Reported by the user on 2026-12-03; the cause was found by reading the code (the part 4 review did not
report it). When a session replaces another, `try_load_session` (`src/app.rs:4914`), `load_sesx`
(`:4718`), New Session (`src/dialogs.rs:2476`, `:2487`) and Insert into New Multitrack Session
(`src/app.rs:5078`) set `self.session` and never close the old session's media; only Close Session and
Its Media (`CloseAfter::SessionAndMedia`, `src/filecmds.rs:850`) does. The Files panel collects the
files of every session opened in a run.

**Fix:** after the new session is in place, close the old session's media as Close Session and Its
Media does, keeping files the new session uses (the loader reuses open files), files with unsaved edits,
and a file being inserted into the new session. A change doing this (with its test, a 0.23.2 version and
changelog entry) is kept in `git stash` ("session media fix"), not applied: it was written before it was
asked for. **Test:** open session A (a.wav, shared.wav, an edited file), then B (b.wav, shared.wav):
Files holds b.wav, shared.wav once, and the edited file; a new session from c.wav then holds c.wav and
the edited file.

### - [x] 219. New Session's failed-folder branch keeps the old media (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: New Session's failed-folder branch releases the old session's media too. Test: none (needs a folder that can't be made)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/dialogs.rs:2486`: when the folder cannot be created (read-only drive, forbidden characters), the
branch swaps in the new session without `release_session_media`, so the old session's files stay in
Files.

**Fix:** take `old_media` before the swap and call `release_session_media(old_media, &[])` after it, as
the Ok branch does (`:2473`, `:2478`). **Test:** with `create_dir_all` failing, Files holds none of the
old session's clean media.

### - [x] 228. Insert Files places clips before their import finishes (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: Insert Files queues a still-decoding file in `pending_placements`. Test: none (needs a decoding import)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/filecmds.rs:1235`: `open_path` adds an empty placeholder (48000 Hz, 32-bit, 0 frames) and starts
the import, and `place_file` runs at once: `add_clip_at` makes a clip of length 0 that never plays, or
asks a Rate Mismatch question about the placeholder; the clip is dropped silently the next time the
session opens (`sanitize_loaded`).

**Fix:** as `add_into_session` does, push to `pending_placements` while `imports.is_pending(fid)`.
**Test:** `insert_files` with a pending import leaves no clip until it ends, then one clip of the file's
length.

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
