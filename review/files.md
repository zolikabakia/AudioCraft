# Code review findings: Files: open, import, export

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 8. Recent files and workspaces are not written atomically (Low)

- **Status:** Fixed
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. workspaces.json and recent.json are written atomically; confirmed complete. Round 2, part 4.

`src/app.rs:5484` (Open Recent list) and `src/workspace.rs:675` (workspaces) use `fs::write`. A
crash or power cut during the write leaves a cut-off JSON file, and the list or the layouts are
lost at the next start. Preferences already use `audio::write_atomic` (`src/prefs.rs:653`).

**Fix:** use `crate::audio::write_atomic` in both places.

### - [x] 11. Paths with non-UTF-8 names change when saved (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the system opener and Explorer get the path as it is (`OsString`, never `display()` text), and Open Recent leaves out a name that is no valid Unicode instead of saving it changed. Test: `tests_review::item11_68_odd_names_are_never_changed`
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/app.rs:5482` saves the recent list with `to_string_lossy()`, and `src/sysui.rs:50` and
`:60` pass `display()` strings to the system opener. On Linux a file name that is not valid UTF-8
comes back with `�` and no longer opens.

**Fix:** pass `p.as_os_str()` to `Command::arg`. For the JSON list, store such paths as bytes
(`std::os::unix::ffi::OsStrExt::as_bytes`, base64) or skip them, and keep `to_string_lossy` only
for display.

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

### - [x] 16. AIFF files over 4 GB are written with wrong sizes (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `aiff_bytes` returns an error when the file would pass AIFF's 32-bit sizes (`audio::aiff_fits`). Test: `tests_review::item16_aiff_past_4_gb_is_refused`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

`src/audio.rs:746-758`: `data_len`, the FORM size, the SSND size and the frame count are cast to
`u32` unchecked. Past 4 GB they wrap and the file is broken, with no message. `wav_bytes` checks
the same limit (`:629`) and says to save as float or split.

**Fix:** the same check, returning an error (make `aiff_bytes` return `Result`). Test with a
`AudioData` whose computed size passes `u32::MAX` (check the size arithmetic, not a real 4 GB
write).

### - [x] 17. iXML metadata breaks a float WAV over 4 GB (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `add_ixml` adds to a plain RIFF file only, as `add_bext` and `add_info` do: an RF64 file keeps its size marker. Test: see #54 (same helpers)
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

`src/audio.rs:866`: `add_ixml` checks only `wav.len() < 12`, then writes `(len - 8) as u32` into
bytes 4..8. A float WAV over 4 GB is written as RF64 (craft-audio), where those bytes must stay
`0xFFFFFFFF` and the sizes live in the `ds64` chunk; the file is damaged. `add_bext` and `add_info`
check for `RIFF` first and skip RF64.

**Fix:** the same `RIFF` check (or update `ds64` for RF64). Test: `add_ixml` on bytes that start
with `RF64` leaves bytes 4..8 alone.

### - [x] 21. `load` trusts the decoder's sample rate (Low, hardening)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `audio::load` refuses a file that states 0 Hz with a message. Test: `tests_review::item21_a_zero_sample_rate_file_is_refused`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

`src/audio.rs:357`: the rate from `dec.info()` goes into `AudioData` unchecked. With 0, `resample`
computes `ratio = inf` and asks for `usize::MAX` samples, and other code divides by it. The native
decoders refuse 0 today (`craft-audio` `read/native.rs:537`), but `AudioData` also comes from other
paths (the FFmpeg pipe).

**Fix:** `if info.sample_rate == 0 { return Err(...) }` in `load`, and the same guard where audio
arrives from FFmpeg. Test with a hand-made WAV header of rate 0.

### - [x] 37. A very tall video makes thumbnail frames gigabytes (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `scaled_size` keeps a thumbnail at most four times as tall as wide and 4096 pixels. Test: `tests_review::item37_tall_video_thumbnails_are_capped`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:504-511`: `scaled_size` keeps the video's aspect with no limit, and `read_frames`
(`:542`, `:549`) allocates `w * h * 4` bytes per frame. A video FFmpeg accepts at 2 x 60000 pixels
gives a 256-wide thumbnail about 7.7 million pixels tall: about 7.8 GB per frame, and the program
ends when the allocation fails.

**Fix:** cap the scaled height (for example at four times the width, and 4096), and refuse a size
whose frame would pass a few hundred MB. Test: `scaled_size` of a 2 x 60000 video stays within the
cap.

### - [x] 54. Metadata pushes a WAV over 4 GB unchecked (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the metadata helpers use `audio::riff_size`, and a WAV whose metadata takes it past 4 GB is refused with a message before anything is written. Test: `tests_review::item54_a_wav_past_4_gb_is_refused`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/audio.rs:629`: the 4 GB check leaves 64 bytes of slack, but `add_bext` (about 610 bytes,
`:705`), `add_info` (`:839`) and `add_ixml` (`:876`) are added after it and each writes
`(wav.len() - 8) as u32` unchecked: other programs read the file as empty or damaged, no error.
(Item 17 is the RF64 case of the same helpers.)

**Fix:** work out the metadata chunks first and check the total, or `u32::try_from` with an error in
the helpers. **Test:** the size arithmetic for `data_len = u32::MAX - 100` plus bext gives an error.

### - [x] 56. A damaged peak-cache file reserves memory before reading (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): each level's length must follow from the level before it and its bytes must be there before anything is reserved (`peakcache::decode`). Test: `tests_review::item56_a_damaged_peak_cache_is_refused`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/peakcache.rs:57`: for levels 1 and 2, `n` only has to be `<= frames + 1`, and
`Vec::with_capacity(n)` (8 bytes each) runs before any byte is read: a garbled cache of a 6-hour file
asks for about 8 GB.

**Fix:** check `n * 8 <= r.b.len() - r.at` and that each level's `n` is the previous one's
`div_ceil(16)` before allocating. **Test:** a cache claiming `n = frames` for level 1 with no data is
refused without a large allocation.

### - [x] 62. `has_bext` reports a chunk that isn't there (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `has_bext` walks the RIFF chunk headers (`audio::wav_has_chunk`). Test: `tests_review::item62_bext_is_a_chunk_not_bytes`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/audio.rs:717`: it looks for the bytes `bext` anywhere in the first 4 KB (samples, INFO text)
instead of walking the chunk headers; a plain WAV is then saved back as BWF.

**Fix:** walk the RIFF chunk IDs inside the 4 KB. **Test:** a WAV whose INFO comment contains "bext"
and has no bext chunk gives false.

### - [x] 68. Hand-over changes non-UTF-8 names (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a start whose file names are not valid Unicode opens them itself instead of handing them over as changed text. Test: `instance::tests::an_odd_name_is_opened_here`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:36`: `request_line` sends `to_string_lossy()`, so `take\xff.wav` arrives as
`take\u{FFFD}.wav`, which does not exist; the new start has already closed on "ok". Item 11 in a new
place.

**Fix:** in `hand_over`, start normally when any path's `to_str()` is `None`, or send raw bytes (base64
of `OsStrExt::as_bytes`). **Test (unix):** a request for `a\xff.wav` round-trips the same bytes, or
`hand_over` refuses it.

### - [x] 71. `forget()` is not atomic (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `forget` checks the pid just before and removes the record (`forget_at`); another AudioCraft's record is left as it is. Test: `instance::tests::forget_leaves_another_record`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:153`: `fs::write` (not atomic), and the pid check and the write are separate
steps: a second AudioCraft writing its own record in between has it wiped to `{}`. Same rule as
item 8.

**Fix:** `write_atomic`, or `remove_file`, with the pid re-checked just before. **Test:** `forget()` on a
file whose pid is not ours leaves it unchanged.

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

### - [x] 102. Import worker panics are never reported (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the import worker catches a decoder's panic and sends an error, so the file never waits for ever. Test: `tests_review::item102_a_panicking_import_is_reported`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/imports.rs:99`: the thread runs `work()` then sends; if `audio::load` or `peaks_for` panics, nothing
is sent, the file stays empty in Files and placements wait for ever. Relink handles it
(`Disconnected`), imports don't.

**Fix:** `catch_unwind` around `work()` and send an error. **Test:** `start_with` a panicking closure gives
an Err event and the queue empties.

### - [x] 109. Fades and hidden ranges are quadratic (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `effective_fades` and `hidden_ranges` compare each clip only with those starting inside it, found in start order (`by_start`), keeping the old results (the latest pair in list order wins). Test: `tests_review::item109_fades_and_hidden_ranges_in_start_order` (against the old pairwise code, and 20 000 clips)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/session.rs:1405` (`effective_fades`) and `:1550` (`hidden_ranges`) compare every clip pair on a
track, on every `snapshot_with` (each edit) and in `.sesx` export and `compat::convert`. 50 000 short
clips (or a crafted .sesx): seconds per nudge.

**Fix:** sort by start and compare each clip only with those starting before its end. **Test:** 20 000
clips snapshot in under 100 ms and match the current fades on a small case.

### - [x] 110. Session files have no size limit (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): session files are read through `library::read_session_bytes`, which refuses one over 256 MB by its size, unread (the Open Recent entry stays). Test: `tests_review::item110_huge_session_files_are_refused`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/sesx.rs:544`, `src/app.rs:4659` and `:4820` read the whole file; `session_text` copies it and the
XML tree is a third copy, on the UI thread. An `.xml` mentioning `<sesx` in its first 256 KB counts as
a session, so a 6 GB XML is read in full.

**Fix:** refuse session files above a limit (about 256 MB) by `metadata().len()` first. **Test:** a 300 MB
`.sesx` is refused unread.

### - [x] 112. Relink to an already-open file (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): relinking to a path already open as another file (rule P2) points the clips at that file and closes the offline entry. Test: `tests_review::item112_relink_to_an_open_file_uses_it`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/relink.rs:268`: `relink_file` checks only that the file is offline or clean, not
`file_at(path)`/`same_file` against other open files. Two Files entries then claim one disk file, and
saving one writes over what the other believes is on disk.

**Fix:** if another open file is the same file (P2), point the clips at its id (or refuse). **Test:**
relinking an offline file to a path open as file B leaves one entry, and the clips use B.

### - [x] 113. `append` and zero-channel audio (hardening) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `append` with audio that has no channels keeps the first part. Test: `tests_review::item113_appending_no_channels_keeps_the_audio`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/filecmds.rs:420`: `conform` returns 0-channel audio unchanged (`:390`), then `append` indexes
`b.ch[ci.min(b.channels() - 1)]`: `0 - 1` overflows. Same kind as item 61.

**Fix:** return `a.clone()` when `b.channels() == 0`. **Test:** `append(&stereo, &AudioData::new(48000, 0,
0))` returns `stereo`.

### - [x] 114. Export never writes markers (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): with "Include markers and other metadata", a WAV export writes the file's markers (a mixdown: the session's within its range) as `cue ` points with `labl` names and `ltxt` lengths for regions. Test: `tests_review::item114_exported_wavs_carry_their_markers` (read back with craft-audio's marker reader)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/export.rs:453`: only `f.meta` (INFO/iXML) is passed and `save_with_meta` has no cue writer; a
mixdown passes no metadata at all. An audiobook's chapter markers are lost.

**Fix:** write markers as `cue `/`LIST adtl` for WAV (session markers for a mixdown), or rename the box
"Include metadata". **Test:** a file with two markers exported with the box ticked reads back two cue
points.

### - [x] 115. Close prompts skip sessions without clips (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): every close asks by one rule, `Session::worth_asking`: unsaved and holding clips, effects, a bus, or saved before. Test: `tests_review::item115_a_mixing_template_is_asked_about`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/filecmds.rs:815`: Close All / Close Session tests `s.dirty`, other close paths `s.unsaved()`
(`src/dock.rs:2593`), and no path asks about a session without clips: a mixing template (tracks,
effects, a bus) closes without a prompt.

**Fix:** `self.item_unsaved(CloseItem::Session)` here, and count track or effect changes as worth asking
even with no clips. **Test:** a new session with a bus and an effect asks before Close All.

### - [x] 116. Cancel shown where it cannot work (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): Cancel shows only while the job renders or converts (`ExportJob::can_cancel`); a job with nothing to render starts in its writing stage. Test: `tests_review::item116_cancel_only_where_it_works`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/export.rs:518`: the `Save` and `Editor` job branches never read the cancel flag; clicking Cancel
during a long save leaves the window up until the write ends.

**Fix:** hide or disable Cancel for those stages, or check the flag before writing. **Test:** a Save job's
view offers no cancel.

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

### - [x] 223. An unknown panel tab resets the whole layout (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a tab this build doesn't know is dropped from its group (empty groups go too), the rest of the layout and that workspace stay; the `.json.bad` copy is written once and never overwritten. Test: `tests_review::item223_an_unknown_tab_leaves_the_rest_of_the_layout` (and item 111's test, updated)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/workspace.rs:685`: with one unknown panel in the live `layout` (from a newer AudioCraft),
`parse_lenient` replaces all of it with the Default preset and drops each saved workspace containing that
panel, instead of removing just that tab; the `.json.bad` copy is overwritten at every lenient load, so
switching versions back and forth loses the original.

**Fix:** drop unknown entries from each group's `tabs` (`#[serde(other)]` on `PanelId`, then filter) and
keep the rest; don't overwrite an existing `.bad`. **Test:** a layout with one unknown tab loads with
every other panel where it was.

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
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/filecmds.rs:932`: every file is decoded on the interface thread, all are kept in memory, then
joined with a fold where each `append` clones the growing result: peak memory is the files plus two
copies of the result, with no `ensure_room` for the total. Ten one-hour stereo 96 kHz WAVs (about 27 GB
as f32) on a 32 GB machine each pass their own check, then the joining aborts.

**Fix:** decode on the import worker, `ensure_room` for the summed length, build the result once with
`reserve_exact` and `extend_from_slice`. **Test:** an append whose total exceeds the memory budget
returns an error.

### - [x] 232. Video import events carry no job id (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): every video import event carries its job number; `drain` drops events of a replaced import, so its Done never removes the new one's cancel flag and its late frames are never taken. Test: `tests_review::item232_a_replaced_video_import_is_ignored`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/video.rs:250`: `drain` removes `jobs[path]` on any Done for that path, including the stale Done of
a cancelled job, and its late Frames are accepted because events carry only the path. After Convert to
Rec.709 (`convert_video_color`), unconverted frames land in the list just emptied, ahead of the
converted ones, so `frames` is out of order and `frame_at` picks wrong frames; the second import can no
longer be cancelled.

**Fix:** a serial number per job on every event; ignore events of other jobs. **Test:** after
`start(A)` twice, the first job's Done leaves the second job's flag, and its Frames are dropped.

### - [x] 233. Open Recent is lost on a bad read (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): recent.json is read entry by entry (`recent_from_text`, strings kept), and a list that could not be read is never written over (`RECENT_UNREAD`). Test: `tests_review::item233_recent_keeps_good_entries`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/app.rs:5430`: `load_recent` gives an empty list on a read error (a moment of locking) or when any
entry is not a string (`["a.sesx", null]`), and the next `add_recent` writes a one-entry list over the
file. The pattern of items 111 and 150, not covered by item 8's fix.

**Fix:** read the array entry by entry keeping strings; on a read error, don't save over the file until
it has been read. **Test:** `["a.sesx", 5, "b.sesx"]` loads a.sesx and b.sesx.

### - [x] 235. Workspace ids overflow on `max + 1` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: floating panels and windows take `workspace::free_id` (the first free id when the highest is the largest number). Test: `tests_review::item235_workspace_ids_do_not_overflow`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/workspace.rs:202` (and `new_window()`, `:243`): `max(id) + 1` overflows, and the dev profile (the
everyday build) panics; workspaces.json also comes in through Import Application Settings. Item 93's
class.

**Fix:** `saturating_add(1)` or the first unused id; renumber on load. **Test:** undocking with that
layout returns an id without a panic.

### - [x] 237. Import threads are spawned with `thread::spawn` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: imports, video imports and the relink search start their threads with `thread::Builder`; a refused thread is an error for that file (or ends the search), not a panic. Test: `tests_review::item102_a_panicking_import_is_reported` (same send path)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/imports.rs:99`: each import calls `std::thread::spawn`, which panics on the interface thread when
the system refuses a thread; a dropped folder of up to 2000 files starts 2000 threads (with `ulimit -u
1000` the spawn fails and AudioCraft exits). `src/relink.rs:202` and the video queue do the same.

**Fix:** `thread::Builder::spawn` with an error event on failure, ideally with item 103's bounded pool.
**Test:** a failing spawner gives an Err event for that file and no panic.

### - [x] 265. An imported marker CSV can give a marker an infinite length (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a marker length that is not a finite number is 0, and lengths stop at the time fields' limit. Test: `tests_review::item265_267_marker_csv_round_trip`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/workflows.rs:78`: `markers_from_csv` checks that `time` is finite and not negative but takes the
duration as parsed: "inf" or "1e999" gives `f64::INFINITY`, and `max(0.0)` keeps it. A row
`Chorus,10,inf` makes a region to infinity: drawing, Select Marker Range and marker-region export
then work with an infinite end (infinite or NaN pixel positions).

**Fix:** keep a duration only when finite (otherwise 0) and cap it. **Test:**
`markers_from_csv("A,1,inf\nB,2,1e999")` gives two markers with finite durations.

### - [x] 267. Marker CSV export and import lose some marker names (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the CSV is split into records with quoted line breaks kept (`csv_records`), and only an exact header on the first line is skipped. Test: `tests_review::item265_267_marker_csv_round_trip`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/workflows.rs:63`: `csv_field` quotes names that contain newlines, but `markers_from_csv` splits
the text with `lines()` before parsing quotes, so a quoted multi-line name becomes broken rows; and
any line starting with "Name," is skipped as the header, so a marker called "Name" is dropped. Export
["Intro\nquiet" at 1 s, "Name" at 2 s] and import them again: both are lost.

**Fix:** parse quoted fields across lines and skip only an exact header on the first line. **Test:**
`markers_from_csv(&markers_to_csv(&ms))` equals `ms` for those two names.

### - [x] 280. Write guards query the disk for every open file (Low)

- **Status:** Fixed in part, see #283
- **Fixed:** 2026-12-04, commit `c11a0041`: each open file keeps its disk identity from open, save and relink (`AudioFile::disk_id`); a write looks up only the target, once (`open_file_at_write_with`); `may_be_same_file` is gone. Test: `tests_rules::p2_write_guards_find_another_spelling_by_the_kept_identity`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/library.rs:435`: `open_file_at_write_except` calls `may_be_same_file` for every open file, and
it calls `exists()`, `canonicalize` and `file_id` on both paths. Fifty files open, one from a NAS
that went offline: every Save As or Export waits for the SMB timeout.

**Fix:** find the target's identity once and compare it with identities saved when each file was
opened, or look them up off the UI thread with a time limit. **Test:** with a stand-in identity
lookup that sleeps, the guard calls it once per write, not once per open file.

### - [x] 282. The write guards' same-file rule is not documented or tested (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: docs/PATHS-AND-RECENT.md P2 has the write-guard rule. Test: `tests_rules::p2_write_guards_find_another_spelling_by_the_kept_identity`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/library.rs:435`: `may_be_same_file` asks the disk when the text differs, against P2 ("Different
even as normalized text: no"; "when P2 can't tell, the answer is different"). Neither
`docs/PATHS-AND-RECENT.md` nor `src/tests_rules.rs` changed; AGENTS.md says a change there starts with
the rule and its test.

**Fix:** add the write-guard rule to P2 and its test in `tests_rules.rs`. **Test:** the new rule test.

### - [x] 285. Save to its own path skips the guard for a second entry of the same file (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a save to a file's own path marks a second entry for the same disk file changed and says so. Test: `tests_review::item285_the_other_entry_of_a_saved_file_is_marked_changed`
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/app.rs:2589`: item 277's fix filters the guard out with `!own`. `Z:\a.wav` and `\\srv\share\a.wav`
(the same file) open as A and B; edit A, Ctrl+S: B still shows as saved over audio that is no longer
on disk, and a later save of B silently overwrites A's work (the item 234 situation).

**Fix:** allow the save but warn about the other entry, or mark it changed or reload it.
**Test:** saving A marks B changed (or reports it).

### - [x] 289. An open file's kept disk identity goes stale (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the write guard asks the open files on the target's own volume again (that volume just answered), so a replaced file is still found; other volumes are never asked; the rule is in P2. Test: `tests_rules::p2_write_guards_find_a_file_another_program_replaced`
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/app.rs:309`: the identity is taken at open, save and relink only. Another program saves `a.wav`
atomically (new inode or file index): Save As of another file to `\\host\share\a.wav` is no longer
refused and the open `a.wav` stays marked saved over different audio. A reused inode can also refuse
an unrelated path.

**Fix:** refresh the identity when the file's modification time or size changes, or write the limit
into P2 of docs/PATHS-AND-RECENT.md. **Test:** replace an open file by rename; a write to it under
another spelling is still refused.

### - [x] 299. A failed identity lookup is never retried by the write guard (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): rule P2's write guard (docs/PATHS-AND-RECENT.md): a lookup that fails on the import's worker is not kept, so the file counts as never looked up and is asked once at the next write. Test: `tests_rules::p2_write_guards_ask_again_after_a_failed_lookup_at_import`
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:1786`: `Some(None) => false`. Identities now come from the import worker, so one failed
lookup (a slow share, a locked file) means Save As or Export to another spelling of that path is never
matched: `\\nas\audio\take.wav` opened while the share is slow, then Save As to `Z:\audio\take.wav`
(the same file) writes over an open file that still shows as saved.

**Fix:** ask again for same-volume files whose identity is `Some(None)`, or store failures only for
offline placeholders. **Test:** a file whose first lookup failed is still matched by a later write.

### - [x] 300. FFmpeg on PATH is used without a probe (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `find()` takes the bundled and downloaded builds (`own_builds`), and the system's on PATH only when it runs. Test: `tests_review::item300_a_stub_ffmpeg_on_path_is_not_used`
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/ffmpeg.rs:311`: `find()` takes `installed().into_iter().next()`, and `installed()` ends with
`on_path()` with no `usable()` probe; the final `on_path().filter(usable)` branch can never run. With no
bundled or downloaded build and a stub `ffmpeg` on PATH, MP3 export picks the stub and fails with a
confusing decoder error instead of "no decoder".

**Fix:** probe the PATH entry inside `installed()`, or keep PATH out of that branch. **Test:** a stub
`ffmpeg` on PATH is not returned by `find()`.
