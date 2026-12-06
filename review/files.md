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

### - [ ] 11. Paths with non-UTF-8 names change when saved (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/app.rs:5482` saves the recent list with `to_string_lossy()`, and `src/sysui.rs:50` and
`:60` pass `display()` strings to the system opener. On Linux a file name that is not valid UTF-8
comes back with `�` and no longer opens.

**Fix:** pass `p.as_os_str()` to `Command::arg`. For the JSON list, store such paths as bytes
(`std::os::unix::ffi::OsStrExt::as_bytes`, base64) or skip them, and keep `to_string_lossy` only
for display.

### - [x] 14. Opening a WAV reads the whole file again on the UI thread (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the WAV metadata reader walks the chunk headers with seeks and reads only the LIST body; it runs on the import worker with the BWF check. Test: `tests_review::item14_wav_metadata_reads_only_the_headers`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/app.rs:2057`: when a decoded WAV arrives, `tick_imports` (UI thread) calls
`audio::read_wav_meta` (`src/audio.rs:884`), which does `std::fs::read(path)`: the whole file,
just to find the LIST/INFO chunk. A 2 GB WAV freezes the window for seconds and needs 2 GB more
memory at once; that read bypasses `ensure_room`, so on a machine low on memory the program can
be killed instead of reporting it (the never-crash rule).

**Fix:** walk the chunk headers with `File` + `seek` (read 8 bytes, skip `len + pad`), reading only
the LIST body, and do it on the import worker next to the decode, sending the map with the audio.
`has_bext` (first 4 KB) can move there too. Test: a WAV with a large `data` chunk and INFO after
it gives the fields, and the reader never reads more than the header bytes (count the reads).

### - [x] 15. Every MP3/AAC export uses the same temporary WAV (Medium)

- **Status:** Fixed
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

### - [ ] 16. AIFF files over 4 GB are written with wrong sizes (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

`src/audio.rs:746-758`: `data_len`, the FORM size, the SSND size and the frame count are cast to
`u32` unchecked. Past 4 GB they wrap and the file is broken, with no message. `wav_bytes` checks
the same limit (`:629`) and says to save as float or split.

**Fix:** the same check, returning an error (make `aiff_bytes` return `Result`). Test with a
`AudioData` whose computed size passes `u32::MAX` (check the size arithmetic, not a real 4 GB
write).

### - [ ] 17. iXML metadata breaks a float WAV over 4 GB (Low)

- **Status:** Open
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

### - [x] 32. Mixdown and export grow with no memory check (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: every mix render checks the memory it needs first (`session::mix_room`) and says so instead of growing until the program ends; the result is reserved once. Test: `tests_app::a_mix_that_cannot_fit_is_refused`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 4), in the export and bounce paths

`src/session.rs:2620-2662`: `MixRender` renders `(b - a) * rate` frames and appends each block to
its result with `extend_from_slice`; nothing checks the memory first (`audio::ensure_room` is
only used when opening files). A session whose last clip or keyframe sits far out (the UI's time
fields go to 1e7 s, about 115 days; MCP has no limit at all, item 33) makes Mixdown Session to New
File (`clip.mixdown_new`, also reachable over MCP), Export Multitrack Mixdown (`src/export.rs:468`)
or Bounce (`src/extras.rs:1072`, `src/filecmds.rs:1267`) grow until an allocation fails, and Rust
then ends the program: unsaved work is lost (AGENTS.md "Never crash").

**Fix:** `ensure_room(total * 2 * 4)` in `MixRender::new` (return `Result`), and `reserve_exact` the
result once it fits, so the check covers what is really used; the callers show the message.
Test: a mix with a clip at 1e7 s gives an error, not an allocation. (Area 4 checks the other
render paths.)

### - [x] 34. Effect settings from session files are not range-checked (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 184) is fixed. Test: see #184
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Size fields are limited on native and `.sesx` loads (`Effect::sanitized`, `dsp::safe_value`), but the new limits clamp Phaser and Analog Delay feedback wrongly: #184 (round 2, part 1).

A session's effects are deserialized straight into `Effect` values: the native session's tracks
(`src/app.rs:4894`, `serde_json::from_value`) and a `.sesx` slot's `audiocraft` attribute
(`src/sesx.rs:252-254`). Nothing clamps their numbers to the ranges the UI allows. The values then
size buffers: `Effect::Delay`'s `time_ms` becomes `DelayFx.len` (`src/dsp.rs:3553`), and
`DelayFx::process` (`:4573-4574`), on the audio thread, does `vec![0.0; self.len]`. A damaged or
crafted session with a delay time of `1e15` ms aborts the program on the first block played. Other
effects with sizes (reverb, FFT-based effects, look-ahead) are worth checking the same way. A second way in: `.sesx`
`map_effect` leaves `predelay_ms` (`v * 200`), Delay `time_ms` (`v * 2000`) and Chorus `depth_ms`
unclamped (`src/sesx.rs:376-378`, `:418-419`, `:433-435`).

The part 5 review (2026-12-04) found more of the same: AnalogDelay and Echo size their lines from
`time_ms` and `spread_ms` (`src/fx2.rs:122-123`), allocated in `process` on the audio thread (`:160`);
ModDelay (Chorus, Flanger) computes `(base + depth + 4.0) as usize + 1` (`src/dsp.rs:4747`, `:4755`),
which overflows and panics in the dev build for a huge `depth_ms`; StudioReverb's `*d + self.taps[0].0`
(`src/fx2.rs:1029`) overflows for a huge `decay` (the tap reaches `usize::MAX` at `:968`); a Freeverb
`room` above about 1.07 makes `fb = 0.7 + room*0.28` (`src/dsp.rs:4654`) reach 1, so the reverb grows
until it is non-finite and the track goes silent. Caps: time and spread at most 2000 ms, depth at most
20 ms, room and decay 0..1. Automation is a third way in (item 120), DeHummer a fourth (item 122).

**Fix:** an `Effect::sanitized()` that clamps every numeric field to its range (`param_range` in
`src/dsp.rs` already knows them, `set_auto_param` uses it) and maps non-finite values to defaults;
call it wherever effects come from outside: the session loader, `.sesx`, presets, the clipboard.
Make `DelayFx` (and any processor that sizes a buffer from a setting) cap the size too. Test: a
session with `time_ms: 1e15` opens, plays a block, and the delay is at its maximum; for each effect
above with extreme values, `make(48000.0)` then `process` of a 512-frame block gives finite output and
allocates at most a few MB.

### - [x] 36. Video export writes over the target in place (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the video export writes to a `.partial` file beside the target and moves it over only on success; the source check uses disk identity. Test: `tests_review::item36_a_failed_video_export_keeps_the_old_file`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:949-1041` (`mux_audio_with`): FFmpeg writes straight to `out` (`-y`), and on a failure
or a cancel the code removes `out` (`:1041`). If the person chose to replace an existing file, a
failed or cancelled export leaves them with nothing. (A failed export leaves a partial `out`.) The guard against writing over the source
video (`src/extras.rs:1144`, `if out == src`) compares the path text, so the same file named with
other letter case (Windows), through a link or an 8.3 name passes, and FFmpeg overwrites the
video it is reading, then deletes it if that fails. `docs/PATHS-AND-RECENT.md` asks for disk
identity for anything that writes.

**Fix:** write to a `.partial.<ext>` beside `out` and rename over `out` only on success (as the
MP3/AAC export does, `src/audio.rs:971`); compare `out` and `src` by disk identity (the helper the
P-rules use). Test: a cancelled export over an existing file leaves the old file; an export to
the source under another letter case is refused.

### - [ ] 37. A very tall video makes thumbnail frames gigabytes (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:504-511`: `scaled_size` keeps the video's aspect with no limit, and `read_frames`
(`:542`, `:549`) allocates `w * h * 4` bytes per frame. A video FFmpeg accepts at 2 x 60000 pixels
gives a 256-wide thumbnail about 7.7 million pixels tall: about 7.8 GB per frame, and the program
ends when the allocation fails.

**Fix:** cap the scaled height (for example at four times the width, and 4096), and refuse a size
whose frame would pass a few hundred MB. Test: `scaled_size` of a 2 x 60000 video stays within the
cap.

### - [ ] 54. Metadata pushes a WAV over 4 GB unchecked (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/audio.rs:629`: the 4 GB check leaves 64 bytes of slack, but `add_bext` (about 610 bytes,
`:705`), `add_info` (`:839`) and `add_ixml` (`:876`) are added after it and each writes
`(wav.len() - 8) as u32` unchecked: other programs read the file as empty or damaged, no error.
(Item 17 is the RF64 case of the same helpers.)

**Fix:** work out the metadata chunks first and check the total, or `u32::try_from` with an error in
the helpers. **Test:** the size arithmetic for `data_len = u32::MAX - 100` plus bext gives an error.

### - [x] 55. A huge length in a header reserves memory unchecked (macOS) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a header's length reserves no more than the file can hold (uncompressed), fallibly; an overstated capacity is trimmed. Test: `tests_review::item55_a_huge_claimed_length_reserves_only_what_the_file_holds`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/audio.rs:309`: `sysinfo::available_memory` returns `None` on macOS (`src/sysinfo.rs:245`), so
`ensure_room` always passes and `reserve_exact(frames)` reserves whatever the header claims. A
damaged AIFF with `numSampleFrames = 0xFFFFFFFF` and 64 channels asks for about 1 TB: capacity
overflow or an allocation abort. Elsewhere, a header that overstates the length keeps the oversized
capacity after `truncate`.

**Fix:** cap the reservation by what the file can hold (file size / frame bytes), or skip it when
memory is unknown; `shrink_to_fit` when the length is under half the capacity. Check whether
craft-audio caps `info.frames` already. **Test:** that AIFF loads or errors without reserving more
than the file can hold.

### - [ ] 56. A damaged peak-cache file reserves memory before reading (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/peakcache.rs:57`: for levels 1 and 2, `n` only has to be `<= frames + 1`, and
`Vec::with_capacity(n)` (8 bytes each) runs before any byte is read: a garbled cache of a 6-hour file
asks for about 8 GB.

**Fix:** check `n * 8 <= r.b.len() - r.at` and that each level's `n` is the previous one's
`div_ceil(16)` before allocating. **Test:** a cache claiming `n = frames` for level 1 with no data is
refused without a large allocation.

### - [ ] 62. `has_bext` reports a chunk that isn't there (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 1, audio engine)

`src/audio.rs:717`: it looks for the bytes `bext` anywhere in the first 4 KB (samples, INFO text)
instead of walking the chunk headers; a plain WAV is then saved back as BWF.

**Fix:** walk the RIFF chunk IDs inside the 4 KB. **Test:** a WAV whose INFO comment contains "bext"
and has no bext chunk gives false.

### - [ ] 68. Hand-over changes non-UTF-8 names (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:36`: `request_line` sends `to_string_lossy()`, so `take\xff.wav` arrives as
`take\u{FFFD}.wav`, which does not exist; the new start has already closed on "ok". Item 11 in a new
place.

**Fix:** in `hand_over`, start normally when any path's `to_str()` is `None`, or send raw bytes (base64
of `OsStrExt::as_bytes`). **Test (unix):** a request for `a\xff.wav` round-trips the same bytes, or
`hand_over` refuses it.

### - [ ] 71. `forget()` is not atomic (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:153`: `fs::write` (not atomic), and the pid check and the write are separate
steps: a second AudioCraft writing its own record in between has it wiped to `{}`. Same rule as
item 8.

**Fix:** `write_atomic`, or `remove_file`, with the pid re-checked just before. **Test:** `forget()` on a
file whose pid is not ours leaves it unchanged.

### - [x] 92. A partly unreadable session opens empty and saved (High)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest is item 222. Test: see #222
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Unknown enum variants are refused (`check_session_parts`), but unknown struct fields are dropped and wrongly typed fields fall back to defaults (#222). Round 2, part 4.

`src/app.rs:4893`: `serde_json::from_value(v["tracks"]).unwrap_or_default()` drops every track if any
part of the list fails to parse (`Effect` has no fallback for an unknown variant, so a session from a
newer AudioCraft is enough); `markers`, `files`, `master`, `metronome` and `groups` are dropped the same
way, and `s.mark_saved()` (`:4910`) marks the empty session saved. Add a clip, Ctrl+S: the original
tracks are gone from disk.

**Fix:** if `tracks` or `files` fail to parse, return Err with serde's message (NotOpened, so Open Recent
keeps it); better, parse each track on its own and list the ones left out; never `mark_saved` a partial
load. **Test:** a session whose one track has an effect `{"FutureFx":{}}` gives Err and the file is
unchanged.

### - [x] 93. Huge ids in a session overflow `next_id` (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 227) is fixed. Test: see #227
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Huge ids no longer overflow, but group ids are left out of `next_id` (#227). Round 2, part 4.

`src/app.rs:4907`: `s.next_id = maxid + 1` with the largest id from the file; the dev profile (the
everyday build) keeps overflow checks, so `u64::MAX` panics on the UI thread (and `u64::MAX - 1` at the
first `Session::id()`, `src/session.rs:860`).

**Fix:** reject ids above about 2^53 or give every track and clip a fresh id on load; `checked_add` /
`saturating_add` in `Session::id`. **Test:** a session with that id opens (or errors) without a panic,
and adding a track works.

### - [x] 94. Save As .sesx drops the Master rack and Track EQ (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 218 and 273. Test: see #273
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. .sesx keeps the Master rack and mute, Track EQ and the metronome, but the compatibility window now opens on every save (#218) and slot Mix is still lost (#226). Round 2, part 4.

`src/sesx.rs:1128`: `<masterTrack>` gets only its fader; `write_rack` is never called for
`s.master.rack`, and `eq_on`/`eq`/`eq_master` are never written. `compat::issues` (`src/compat.rs:32`)
lists none of these, so no warning is shown. Reopened, the mix sounds different.

**Fix:** write the master rack (an `<effectsRack>` under `<masterTrack>`, read back by `read_rack`) and
the Track EQ (a slot carrying the `audiocraft` JSON); failing that, name them in `compat::issues`.
**Test:** a round trip with a master reverb and a Track EQ keeps both, or `issues()` names both.

### - [x] 95. Native sessions save bare relative names (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: native sessions write media beside the session as `./name` (`library::dot_slash`, shared with the .sesx writer). Test: `tests_rules::p3_native_sessions_write_media_beside_the_session_as_dot_slash`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/app.rs:5721`: `session_json` writes media beside the session as the bare name `rain.wav` (only
the .sesx writer adds `./`, `src/sesx.rs:1159`). On load, `bare_name_is_stand_in` treats a bare name as
an old stand-in whenever the saved absolute path is on another drive, so the copy on D: plays
`C:\proj\rain.wav`, and its edits save beside the copy.

**Fix:** the same `./` prefix in `session_json` (and `write_backup`), with the rule's test in
`src/tests_rules.rs` as docs/PATHS-AND-RECENT.md asks. **Test:** a project saved in C:/p, copied with its
media to D:/q, resolves D:/q/rain.wav.

### - [x] 96. Video duration from the header sizes allocations (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a video duration that is infinite, negative or past two days is refused; timeline audio is padded at most 5 s past what was decoded; the silent track is allocated fallibly. Test: `tests_review::item96_absurd_video_headers_are_not_trusted`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/video.rs:769`: the probed `Duration:` is used unchecked: `prepare_timeline_audio` resizes to
`duration * rate`, `stream_audio` reserves it (`:662`), `silent_track` makes `duration * 1000` samples
(`:1065`). A damaged or crafted container claiming 27777 hours aborts on allocation; `inf` panics.

**Fix:** pad only to `min(probe duration, decoded length + a few s)`, refuse non-finite or huge values,
`ensure_room` before padding. **Test:** `prepare_timeline_audio` with 1e9 s and a probe of
`99999999:00:00.00` return without allocating past the cap.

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
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The chosen bit rate is used; confirmed complete by round 2, part 1.

`src/export.rs:458`: `ExportOpts.kbps` (96-320, `src/dialogs.rs:901`) is only used for the size
estimate; `JobTarget::File` has no bit rate and `save_with_meta` hard-codes `-b:a 256k`
(`src/audio.rs:975-979`). A 96 kbps podcast export comes out 2.7x larger than shown.

**Fix:** carry `kbps` in `JobTarget::File` to `save_with_meta`. **Test:** a 128 kbps export reads back at
128 kb/s.

### - [x] 99. Export drops text after a dot (Medium)

- **Status:** Fixed
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. "take.2" keeps its name; confirmed complete. Round 2, part 4.

`src/export.rs:60`: `ExportOpts::path()` runs `file_stem()` on the typed name, after `open_export`
already stripped the extension (`:365`): "Mix 1.5" becomes "Mix 1.wav", "take.2.wav" is exported as
"take.wav", a mixdown of "Song v1.2" as "Song v1.wav", replacing an unrelated file (the warning line is
easy to miss).

**Fix:** strip only a known audio extension (`AUDIO_EXTS`). **Test:** `path()` for "take.2", "Mix 1.5" and
"song.wav" gives "take.2.wav", "Mix 1.5.wav", "song.wav".

### - [x] 100. Bounce renders through the Master and mutes the bus (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a bounce leaves out the Master's rack, fader and automation, and the bounced track goes straight out (output Master, send off), so a bus-routed track is heard. Test: `tests_app::bounce_takes_the_track_alone_not_the_master`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/filecmds.rs:1244`: the bounce renders a copy with only the selected track unmuted, keeping the
Master rack, fader, automation and metronome (applied again when the new track plays), and muting the
bus the track feeds (`render_mix` skips a muted bus, `src/session.rs:2111`): a guitar routed to Bus 1
bounces as zeros.

**Fix:** build the copy as `prerender_copy` does: clear the master rack and envelope, `master_db = 0`,
metronome off, the track's output "Master" with sends off. **Test:** a bus-routed track bounces non-silent;
with a +6 dB Master, the bounce peak equals the track's own.

### - [x] 101. Metronome baked into exports (Medium)

- **Status:** Fixed
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Export, mixdown and bounce clear the metronome and the pre-render turns it off; confirmed complete by round 2, part 1.

`src/export.rs:467`: `mix_job_source` uses `snapshot()`, which adds `Click` when the metronome is on
(`src/session.rs:1313`), and `render_mix` mixes it in (`:2195`); the pre-render path turns it off
(`src/app.rs:3734`). A delivered mixdown has a click on every beat.

**Fix:** `metronome = None` for exports, mixdowns and bounces (or say it in the dialog). **Test:** with the
metronome on, an export of a silent session is all zeros.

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

### - [x] 103. Parallel imports each pass `ensure_room` (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: at most two files decode at once (`imports::DecodeSlot`), so each one's memory check means something. Test: `imports::tests::only_a_few_files_decode_at_once`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/imports.rs:99`: every import starts its own thread (a dropped folder expands to up to 2000
files, `src/app.rs:1868`), and each checks `ensure_room` against the same free memory, then all
allocate: 300 one-hour WAVs abort AudioCraft.

**Fix:** a bounded worker pool, or a shared reserved-bytes counter that `ensure_room` subtracts.
**Test:** 50 imports with a loader that records concurrency: at most N at once.

### - [x] 104. Native sessions: rate, bits and heights unchecked (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 225) is fixed. Test: see #225
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Rate, bits, heights and clip times are made safe on load, but gains are not (#225). Round 2, part 4.

`src/app.rs:4828`: `rate` accepts 0 or 4e9 (truncated by `as u32`), `bits` is `as u16` unchecked
(`:4849`), heights unclamped (sesx limits all three). Rate 0 writes a broken mixdown at 0 Hz; 4e9 sizes
render and effect buffers 83 000x too big and aborts.

**Fix:** the `.sesx` limits (`1000..=768_000`, bits 8/16/24/32, heights clamped), or refuse. **Test:** rate
0 and rate 4000000000 open at 48 kHz or give an error.

### - [x] 105. Session open decodes on the UI thread (Medium)

- **Status:** Fixed in part, see #291
- **Fixed:** 2026-12-05, commit `8617e7b0`: a session's media open at once as placeholders and decode in the background; their clips sound when each arrives, and a file that can't be read becomes an offline placeholder with the reason in Relink Media. Test: `tests_rules::a_source_there_but_unreadable_says_why`, `tests_app::a_session_opens_after_its_library_folder_moves`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/app.rs:4873` (`try_load_session`) and `:4683` (`load_sesx`) call `audio::load` one file after
another on the UI thread; single files go through the `ImportQueue`, and Relink must never decode on
the main thread (rule P5). 20 one-hour takes, or media on a slow share: minutes of "Not responding".

**Fix:** placeholders for every path and `imports.start` for each, placing clips as they arrive (the
`file_id`s are already stable). **Test:** loading a session whose loader blocks returns at once with the
file pending.

### - [x] 106. Export overwrites the open source file (High)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 221: disk identity) is fixed; Export checks every open file's identity. Test: see #221
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Export refuses an open file's path, but only by text: another spelling of the same path gets past (#221). Round 2, part 4.

`src/export.rs:425`: no disk-identity check, only `path.exists()` shows a line. The default name is the
file's stem in its own folder, so exporting master.wav (24-bit 96 kHz) at 16-bit 44.1 kHz replaces
master.wav on disk while the editor shows it saved. docs/PATHS-AND-RECENT.md P2 says identity decides
what may be written over.

**Fix:** in `export_commit`, check `self.files` with `library::same_file` against `o.path()`; refuse or ask
(ConfirmReplace), and mark that file changed on disk. **Test:** exporting file 1 to its own path is
refused; another existing path still asks.

### - [x] 107. Save Selection As over the open file (High)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 221) is fixed; Save Selection As checks every open file's identity. Test: see #221
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Save Selection As refuses an open file's path, but only by text (#221); Save As has no guard at all (#234). Round 2, part 4.

`src/filecmds.rs:1025`: the chosen path goes to `audio::save_wav` with no `same_file` check. Confirming
the open file's own name writes only the selection to disk; the file keeps `saved_pos`, closes without
a prompt, and the hour-long recording is gone.

**Fix:** check `self.files` with `library::same_file` first; refuse, or mark that file changed on disk and
dirty. **Test:** Save Selection As to the current file's path is refused, or leaves it dirty.

### - [x] 108. Settings import is overwritten; settings export carries secrets (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the settings export leaves out the hand-over file and blanks every token; the import never writes a hand-over file and loads preferences, workspaces and recent files into the running app (the token stays this computer's). Test: `tests_review::item108_settings_bundles_carry_no_secrets`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/export.rs:248`: `import_settings` writes the files while AudioCraft runs, but any panel move calls
`ws.persist()` (`src/dock.rs:852`, `:944`) and every open calls `save_recent`, so the old state is written
back first; it also overwrites `instance.json`. `export_settings` copies every `.json`, including
`preferences.json` (`mcp_token`) and `instance.json`, into a file meant for another computer.

**Fix:** load the imported state into the running app (or restart); skip `instance.json` both ways; blank
the tokens on export. **Test:** after `import_settings`, `persist()` keeps the imported layout; the bundle
has no `mcp_token` and no `instance.json`.

### - [ ] 109. Fades and hidden ranges are quadratic (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/session.rs:1405` (`effective_fades`) and `:1550` (`hidden_ranges`) compare every clip pair on a
track, on every `snapshot_with` (each edit) and in `.sesx` export and `compat::convert`. 50 000 short
clips (or a crafted .sesx): seconds per nudge.

**Fix:** sort by start and compare each clip only with those starting before its end. **Test:** 20 000
clips snapshot in under 100 ms and match the current fades on a small case.

### - [ ] 110. Session files have no size limit (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/sesx.rs:544`, `src/app.rs:4659` and `:4820` read the whole file; `session_text` copies it and the
XML tree is a third copy, on the UI thread. An `.xml` mentioning `<sesx` in its first 256 KB counts as
a session, so a 6 GB XML is read in full.

**Fix:** refuse session files above a limit (about 256 MB) by `metadata().len()` first. **Test:** a 300 MB
`.sesx` is refused unread.

### - [x] 111. A bad workspace entry wipes every workspace (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 220) is fixed. Test: see #220
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Workspaces are read entry by entry, but a failed read still loses everything (#220) and one unknown tab resets the whole live layout (#223). Round 2, part 4.

`src/workspace.rs:662`: `from_str::<Workspaces>(...).ok().unwrap_or_default()` falls back to the
defaults when any `PanelId` is unknown (a newer AudioCraft, an imported settings file), and the next
`persist()` writes the defaults over the person's workspaces.

**Fix:** on a parse failure keep a copy (`workspaces.json.bad`) and don't persist over it; or parse
leniently (`#[serde(other)]` on `PanelId`) and drop unknown tabs. **Test:** a workspace with an unknown
panel survives load and persist, minus that panel.

### - [ ] 112. Relink to an already-open file (Low)

- **Status:** Open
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

### - [ ] 114. Export never writes markers (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/export.rs:453`: only `f.meta` (INFO/iXML) is passed and `save_with_meta` has no cue writer; a
mixdown passes no metadata at all. An audiobook's chapter markers are lost.

**Fix:** write markers as `cue `/`LIST adtl` for WAV (session markers for a mixdown), or rename the box
"Include metadata". **Test:** a file with two markers exported with the box ticked reads back two cue
points.

### - [ ] 115. Close prompts skip sessions without clips (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/filecmds.rs:815`: Close All / Close Session tests `s.dirty`, other close paths `s.unsaved()`
(`src/dock.rs:2593`), and no path asks about a session without clips: a mixing template (tracks,
effects, a bus) closes without a prompt.

**Fix:** `self.item_unsaved(CloseItem::Session)` here, and count track or effect changes as worth asking
even with no clips. **Test:** a new session with a bus and an effect asks before Close All.

### - [ ] 116. Cancel shown where it cannot work (Low)

- **Status:** Open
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

### - [x] 150. One unreadable value in preferences.json resets every preference (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest (item 220) is fixed. Test: see #220
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Preferences are read entry by entry, but a failed read (non-UTF-8 byte, a scanner's lock) still loses everything (#220). Round 2, part 4.

`src/prefs.rs:648`: `serde_json::from_str(&s).ok().unwrap_or_default()` drops the whole file on any type
error (a field whose type changed between versions, a hand edit), and the next save writes defaults over
it: shortcuts, devices and the MCP token are lost. Same pattern as items 92 and 111.

**Fix:** read into a `serde_json::Value` and deserialize field by field (defaults only for bad fields),
or keep a `.bak` and warn before saving over it. **Test:** text with one wrongly typed field
(`"undo_steps": "80"`) loads with every other field kept.

### - [x] 195. Export and video import search for FFmpeg differently (Medium)

- **Status:** Fixed in part, see #300
- **Fixed:** 2026-12-05, commit `8617e7b0`: export finds FFmpeg in video import's order: the chosen one, the chosen folders, bundled and downloaded builds, then PATH. Test: `tests_review::item195_export_finds_the_decoder_video_import_finds`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

`src/ffmpeg.rs:187`: `find()` (used by `audio::ffmpeg()` for export) tries only the selected decoder,
the bundled copy and PATH; `video::ensure_decoder`/`detect_decoder` also try `chosen_folders` and the
downloaded builds, as the Automatic label promises ("bundled first, then downloaded, then the system's").
On Linux with no system ffmpeg, after downloading the BtbN build and picking Automatic, video import
works but MP3 export fails.

**Fix:** one shared search in the same order (chosen folders, bundled, downloaded, PATH, guessed) for
both. **Test:** with only a downloaded build in a stand-in decoders folder, `find()` returns it.

### - [x] 218. The compatibility window blocks every .sesx save (item 94's fix) (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 273. Test: see #273
- **Fixed:** 2026-12-04, commit `ff4c6c64`: Track EQ and the metronome no longer open the window; conversion leaves clip groups out, so nothing is left to ask. Test: `tests_review::item218_no_compatibility_window_for_what_needs_no_conversion`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #273

`src/compat.rs:35`: item 94's fix added Track EQ, the metronome and clip groups to `issues()`, and
`save_session` (`src/app.rs:4663`) treats any entry as a reason to ask; Convert does not remove them, so
Preview Conversion then Save brings the window back, every time, and Save All reports "the session waits
for the compatibility question". It also says the file "cannot store" Track EQ and the metronome, which
the same fix now writes.

**Fix:** keep notes that need no conversion out of the list that opens the window (show them as
information), and drop the "kept for AudioCraft" entries. **Test:** a session differing only by Track EQ
saves a .sesx without setting `sesx_pending`, and `issues()` is empty after `convert()`.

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

### - [x] 220. Unreadable preferences or workspaces files are overwritten with defaults (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the rest: one bad entry in a list or map setting (a shortcut override) keeps every other entry. Test: `tests_review::item220_one_bad_shortcut_keeps_the_others`
- **Fixed:** 2026-12-05, commit `8617e7b0`: a settings file with non-UTF-8 bytes is read lossily and kept as `.json.bad`; one that can't be read is never written over this run; a nested setting with one bad entry is still reset whole. Test: `tests_review::item220_unreadable_settings_are_never_thrown_away`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/prefs.rs:640` (and `src/workspace.rs:661`): when `read_to_string` fails (a non-UTF-8 byte from an
ANSI hand edit, a virus scanner's lock), `load` returns defaults without keeping a `.json.bad` copy, and
the next `prefs::save` or `ws.persist()` writes them over the file: shortcuts, devices and the MCP token
are gone. Items 111 and 150 were meant to stop this. A nested field (a shortcuts map) with one bad entry
is also reset whole.

**Fix:** on any read error other than NotFound keep a backup, or refuse to save over the file until it
has been read once; read non-UTF-8 lossily as `session_text` does. **Test:** a file with an invalid
UTF-8 byte keeps every other field, or leaves a `.bad` copy and the original unchanged after `save`.

### - [x] 221. The open-file guards compare path text (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `ff4c6c64`: write guards use `library::may_be_same_file` (disk identity when the target exists). Test: `tests_review::item234_save_as_never_writes_over_another_open_file`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/library.rs:443`: the guards for items 106 and 107 go through `file_at` → `same_file`, which answers
"different" as soon as the normalized text differs. A mapped drive and its UNC path, a symlink or
junction, a `subst` drive or an 8.3 name count as another file; for a write the safe answer when unsure
is "same" (docs/PATHS-AND-RECENT.md: never use text alone to decide what to overwrite). With master.wav
open as `Z:\proj\master.wav`, exporting "master" to `\\nas\share\proj` replaces it on disk while
AudioCraft still shows it saved. Call sites: `src/export.rs:438`, `src/filecmds.rs:1030`.

**Fix:** for write guards compare by disk identity (canonicalize, or `file_id` when the target exists)
without the text short-cut. **Test:** export through a symlink to the open file's folder is refused.

### - [x] 222. Unknown fields and wrong types in native sessions are dropped silently (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a wrongly typed rate, bits, mix, master gain or name refuses the session; settings this build doesn't know are listed in a message when it opens (an older removed field reads the same way, so they are not refused). Test: `tests_review::item222_wrong_types_refuse_and_unknown_settings_are_listed`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/app.rs:4170`: `check_session_parts` refuses unknown enum variants, but serde drops an unknown struct
field (a newer Track or MasterTrack setting) and a field of the wrong JSON type (`"rate": 44100.0`,
`"bits": "24"`) falls back to a default; the session is marked saved and Ctrl+S writes the loss: item
92's pattern. `"rate": 44100.0` opens at 48000 Hz, plays at the wrong speed, and Ctrl+S writes 48000.

**Fix:** compare the parsed parts with the original JSON (re-serialize and diff the keys) or warn about
unknown keys; refuse a `rate` or `bits` present but not an integer. **Test:** such a file gives Err (or a
warning) and is left unchanged.

### - [ ] 223. An unknown panel tab resets the whole layout (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/workspace.rs:685`: with one unknown panel in the live `layout` (from a newer AudioCraft),
`parse_lenient` replaces all of it with the Default preset and drops each saved workspace containing that
panel, instead of removing just that tab; the `.json.bad` copy is overwritten at every lenient load, so
switching versions back and forth loses the original.

**Fix:** drop unknown entries from each group's `tabs` (`#[serde(other)]` on `PanelId`, then filter) and
keep the rest; don't overwrite an existing `.bad`. **Test:** a layout with one unknown tab loads with
every other panel where it was.

### - [x] 224. Offline placeholders are made for every listed file, unlimited (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: missing media no clip uses gets no placeholder; placeholders hold 16 samples. Test: existing session tests
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/app.rs:4748`: every `<file>` (and native `files` entry) that cannot be found gets an offline
placeholder of one second of silence at the session rate (`add_offline`, `src/relink.rs:92`), even when
no clip uses it, with no limit or memory check. A 1 MB .sesx at 768000 Hz listing 4000 missing paths
asks for 12 GB on the interface thread and the program aborts.

**Fix:** make placeholders only for files a clip uses, with no (or few) samples; refuse absurd file
counts. **Test:** opening such a file keeps placeholder memory near zero and skips unused entries.

### - [x] 225. Native session gains are unlimited (item 104's fix) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `sanitize_loaded` limits master, track, send, Track EQ, clip and metronome gains and pans. Test: `tests_review::item225_loaded_gains_are_limited`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/session.rs:869`: `sanitize_loaded` limits rate, bits, heights and clip times, but not `master_db`,
track `volume_db`, `send.level_db`, `eq_master`, Track EQ band `gain_db`, clip `gain_db` or the
metronome's `volume_db`. JSON `1e39` becomes f32 infinity, `undb(inf)` makes the mix inf or NaN, which
reaches the sound card (item 48), and every export fails with "invalid samples (NaN)". The .sesx reader
clamps volumes; the native one does not.

**Fix:** in `sanitize_loaded`, faders (Master too) to `TRACK_DB_MIN..TRACK_DB_MAX`, sends to -96..24, EQ
gains to the UI ranges, non-finite values to 0. **Test:** loading `"master_db": 1e39` gives a finite
value in range.

### - [x] 226. .sesx loses effect slot Mix (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: each slot's Mix is written as `audiocraftMix` and read back within 0..1. Test: `tests_review::item226_sesx_keeps_slot_mix_and_group_ids_stay_unique`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/sesx.rs:283`: `write_rack` (`:924`) writes power, index and the effect JSON but not
`EffectSlot.mix`, and `read_rack` sets `mix: 1.0`; `compat::issues` does not mention it (item 94's
class).

**Fix:** write the slot's mix (an attribute or inside the `audiocraft` JSON) and read it back limited to
0..1. **Test:** an export/import round trip keeps `slots[0].mix == 0.3`.

### - [x] 227. Group ids are left out of `next_id` on load (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: both loaders count clip-group ids in `next_id`. Test: `tests_review::item226_sesx_keeps_slot_mix_and_group_ids_stay_unique`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/app.rs:4986`: `next_id` comes from track and clip ids only, but clip groups take ids from the same
counter (`s.id()`, `src/menus_more.rs:218`). Clips 8-11, groups (8,9) = 12 and (10,11) = 13; after
reopening, `next_id` = 12, so grouping 8 and 9 again gives 13: all four clips now move and delete
together.

**Fix:** include group ids in `maxid`, or renumber groups on load. **Test:** after loading, a new
group's id is not among the existing group ids.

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

### - [x] 230. Video audio rate from the stream line is unlimited (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a video's sound rate is kept within 1000..768000 Hz. Test: `tests_review::item96_absurd_video_headers_are_not_trusted`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/video.rs:482`: `parse_audio_line` limits the rate only from below (`rate.max(1000)`), and for clips
over 120 s `stream_audio` reserves `duration * rate` samples per channel (`Vec::with_capacity`, `:703`)
before anything decoded. A 200 s MKV reporting `2000000000 Hz` asks for about 4e11 floats per channel
and the program aborts. Item 96 covers the duration, not the rate.

**Fix:** refuse or limit rates outside 1000..=768000 in `parse_audio_line`; `ensure_room` before the
reservation. **Test:** `parse_audio_line` on such a line gives None or 768000.

### - [ ] 231. Open Append freezes and can run out of memory (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/filecmds.rs:932`: every file is decoded on the interface thread, all are kept in memory, then
joined with a fold where each `append` clones the growing result: peak memory is the files plus two
copies of the result, with no `ensure_room` for the total. Ten one-hour stereo 96 kHz WAVs (about 27 GB
as f32) on a 32 GB machine each pass their own check, then the joining aborts.

**Fix:** decode on the import worker, `ensure_room` for the summed length, build the result once with
`reserve_exact` and `extend_from_slice`. **Test:** an append whose total exceeds the memory budget
returns an error.

### - [ ] 232. Video import events carry no job id (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/video.rs:250`: `drain` removes `jobs[path]` on any Done for that path, including the stale Done of
a cancelled job, and its late Frames are accepted because events carry only the path. After Convert to
Rec.709 (`convert_video_color`), unconverted frames land in the list just emptied, ahead of the
converted ones, so `frames` is out of order and `frame_at` picks wrong frames; the second import can no
longer be cancelled.

**Fix:** a serial number per job on every event; ignore events of other jobs. **Test:** after
`start(A)` twice, the first job's Done leaves the second job's flag, and its Frames are dropped.

### - [ ] 233. Open Recent is lost on a bad read (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/app.rs:5430`: `load_recent` gives an empty list on a read error (a moment of locking) or when any
entry is not a string (`["a.sesx", null]`), and the next `add_recent` writes a one-entry list over the
file. The pattern of items 111 and 150, not covered by item 8's fix.

**Fix:** read the array entry by entry keeping strings; on a read error, don't save over the file until
it has been read. **Test:** `["a.sesx", 5, "b.sesx"]` loads a.sesx and b.sesx.

### - [x] 234. Save As over another open file (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 277. Test: see #277
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `save_file` refuses a path that is another open file (`open_file_at_write_except`). Test: `tests_review::item234_save_as_never_writes_over_another_open_file`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #277

`src/app.rs:2523`: `save_file` asks Replace only because the path exists; it does not check `file_at`,
so A's audio replaces open file B on disk while B keeps `saved_pos`, and two Files entries point at one
path. Save As take1 to take2.wav (open) and confirm Replace: take2's tab still shows it saved, closing it
asks nothing, and its audio is gone from disk. Same class as items 106 and 107.

**Fix:** before `ConfirmReplace`, refuse if `file_at(&path)` is another open file (by disk identity,
#221). **Test:** Save As to another open file's path is refused.

### - [x] 235. Workspace ids overflow on `max + 1` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: floating panels and windows take `workspace::free_id` (the first free id when the highest is the largest number). Test: `tests_review::item235_workspace_ids_do_not_overflow`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/workspace.rs:202` (and `new_window()`, `:243`): `max(id) + 1` overflows, and the dev profile (the
everyday build) panics; workspaces.json also comes in through Import Application Settings. Item 93's
class.

**Fix:** `saturating_add(1)` or the first unused id; renumber on load. **Test:** undocking with that
layout returns an id without a panic.

### - [x] 236. Bounce freezes the window (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: Bounce renders as a background job with progress and Cancel; the new track and its clip are placed when it is done, in the session it came from. Test: `tests_app::bounce_runs_in_the_background_and_places_its_clip`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/filecmds.rs:1278`: it calls `session::mixdown` on the interface thread, while Export and Mixdown
run the same render on a worker. A one-hour track with a convolution reverb freezes the window for
minutes.

**Fix:** run it through `start_render_job` with an editor target and place the clip when it arrives.
**Test:** the bounce command returns at once with a render job running.

### - [x] 237. Import threads are spawned with `thread::spawn` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: imports, video imports and the relink search start their threads with `thread::Builder`; a refused thread is an error for that file (or ends the search), not a panic. Test: `tests_review::item102_a_panicking_import_is_reported` (same send path)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/imports.rs:99`: each import calls `std::thread::spawn`, which panics on the interface thread when
the system refuses a thread; a dropped folder of up to 2000 files starts 2000 threads (with `ulimit -u
1000` the spawn fails and AudioCraft exits). `src/relink.rs:202` and the video queue do the same.

**Fix:** `thread::Builder::spawn` with an error event on failure, ideally with item 103's bounded pool.
**Test:** a failing spawner gives an Err event for that file and no panic.

### - [x] 259. Opening a session closes files you are editing, with their undo history (Medium)

- **Status:** Fixed in part, see #307
- **Fixed:** 2026-12-05, commit `8617e7b0`: only files a session brought in when it opened close with it; never the file on screen in the Waveform editor or one with undo steps. Test: `tests_app::a_new_or_opened_session_closes_the_last_sessions_media`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/app.rs:4823`: `release_session_media` (item 117's fix in `e1bd92e8`, called from `load_sesx`, the
native loader, New Session and insert-into-new-session) closes every file the old session's clips
used unless it is dirty or used by the new session. It cannot tell a file that came in with the
session from one you opened yourself and then added to it. Open take.wav, edit and save it (undo
history kept, not dirty), insert it into session A and keep editing it in the Waveform editor; open
session B from Open Recent: take.wav leaves Files, the editor switches to another file and the undo
history is gone.

**Fix:** close only files the old session brought in (a set recorded at load time); never close
`self.current` or a file with undo steps without asking. **Test:** open a file, push and save an edit,
use it in session A, load session B: the file is still open with `history.len() > 1`.

### - [x] 262. The Batch Processor overwrites inputs and its own outputs (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Batch Processor never writes over an existing file (an input, an open file, an earlier or same-run output): a free name instead. Test: `tests_review::item262_batch_outputs_never_overwrite`
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/commands.rs:2453`, `workflows::batch_output`: the output is `stem + suffix + ".wav"` in the output
folder, with no check. Two inputs with the same file name (a/take.wav, b/take.wav) write the same
output, and both rows say Done. With an empty suffix and the output folder set to the inputs'
folder ("Add Open Files" adds open files), the originals are replaced on disk while the open copies
still count as saved. Breaks docs/PATHS-AND-RECENT.md P2 (disk identity for anything that writes).

**Fix:** refuse or rename ("take (2).wav") when the output exists, is the same file as an input
(`library::same_file`), is open (`file_at`), or was written earlier in the run. **Test:** `run_files`
with two inputs of the same stem writes two files; with an empty suffix into the input folder it
returns an error for that file.

### - [ ] 265. An imported marker CSV can give a marker an infinite length (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/workflows.rs:78`: `markers_from_csv` checks that `time` is finite and not negative but takes the
duration as parsed: "inf" or "1e999" gives `f64::INFINITY`, and `max(0.0)` keeps it. A row
`Chorus,10,inf` makes a region to infinity: drawing, Select Marker Range and marker-region export
then work with an infinite end (infinite or NaN pixel positions).

**Fix:** keep a duration only when finite (otherwise 0) and cap it. **Test:**
`markers_from_csv("A,1,inf\nB,2,1e999")` gives two markers with finite durations.

### - [ ] 267. Marker CSV export and import lose some marker names (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `2477a1ac` (round 2, `/code-review` of part 6, interface)

`src/workflows.rs:63`: `csv_field` quotes names that contain newlines, but `markers_from_csv` splits
the text with `lines()` before parsing quotes, so a quoted multi-line name becomes broken rows; and
any line starting with "Name," is skipped as the header, so a marker called "Name" is dropped. Export
["Intro\nquiet" at 1 s, "Name" at 2 s] and import them again: both are lost.

**Fix:** parse quoted fields across lines and skip only an exact header on the first line. **Test:**
`markers_from_csv(&markers_to_csv(&ms))` equals `ms` for those two names.

### - [x] 273. Clip groups: the save window still returns; Preview Conversion deletes them (Medium)

- **Status:** Fixed in part, see #284
- **Fixed:** 2026-12-04, commit `c11a0041`: clip groups never open the compatibility window and the conversion keeps them (they are simply not written). Test: `tests_review::item218_no_compatibility_window_for_what_needs_no_conversion`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/compat.rs:123`: Save with Convert runs `convert` only on `pend.copy`, so the open session keeps
its groups and `issues()` asks again at every save. Preview Conversion and the
`session.convert_for_audition` command run `convert` on the open session, and it now calls
`s.groups.clear()`: every clip in AudioCraft is ungrouped, with only Undo to bring them back.

**Fix:** list clip groups as a note that does not open the window, and leave them out only in the
copy written; never clear them in the open session. **Test:** a session with a clip group saves as
.sesx twice without the window, and Preview Conversion leaves `groups` unchanged.

### - [x] 277. Ctrl+S refused when a file is open under two spellings (Medium)

- **Status:** Fixed in part, see #285
- **Fixed:** 2026-12-04, commit `c11a0041`: Save to the file's own path skips the open-file guard (`save_file_at`). Test: `tests_review::item277_save_to_its_own_path_is_never_refused`
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/app.rs:2538`: `open_file_at_write_except(&path, Some(id))` runs for Save as well as Save As, and
`may_be_same_file` matches the other entry by disk identity. P2 allows two entries whose text differs
(a mapped drive and its UNC path). Open `Z:\take.wav` and `\\srv\share\take.wav`, edit the first,
Ctrl+S: "is open in AudioCraft" and nothing is saved; "Save changes?" on close fails the same way.
Same kind of over-reach as item 259.

**Fix:** refuse only when the target is not this file's own path, or offer to close or reload the
other entry. **Test:** two entries for one disk file: Save on the first succeeds.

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

### - [x] 283. Opening a file on a slow share freezes the window (Medium)

- **Status:** Fixed in part, see #299
- **Fixed:** 2026-12-05, commit `8617e7b0`: opening a file asks the disk nothing: an import's worker looks the identity up (`ImportEvent::disk_id`), other files when a write guard first needs it. Test: `tests_rules::p2_write_guards_never_ask_other_volumes_or_the_interface_at_open`
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/app.rs:1701`: `push_file` calls `refresh_disk_identity()` (`library::file_id`, which opens the file)
on the UI thread for every file added, the "Importing..." placeholder included, whose decoding is
meant to run in the background. Item 280 took the lookup out of Save and put it on every open. Open
`\\server\share\take.wav` while the share hangs: the window stops for the SMB timeout (tens of
seconds) before the import starts; a session on that share does it once per media file.

**Fix:** look the identity up on the import worker, or only when a write guard first needs it.
**Test:** `push_file` of a placeholder does not touch the disk (a path whose lookup would fail or
block is added at once).

### - [x] 284. Saving as .sesx drops clip groups without a word (High)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: clip groups are written in AudioCraft's own element (`<audiocraftClipGroup group=…/>` in each grouped clip) and read back. Test: `tests_review::item284_sesx_keeps_clip_groups`
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/compat.rs:34`: `issues()` no longer lists clip groups and `convert()` no longer clears them, so the
compatibility window never mentions them; the .sesx writer leaves them out and the session counts as
saved. Group three clips, save as `session.sesx`: no window, saved; reopen it and the clips are no
longer grouped. This is the silent loss item 94 listed.

**Fix:** a note that does not block the save (status line or a one-time notice), or write the groups
in AudioCraft's own elements, as Track EQ and the metronome are. **Test:** a session with a clip group
saved as .sesx either reports the loss or reopens with the group.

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

### - [ ] 291. Renders right after opening a session can be silent (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:2250`: session media now decode in the background and start as 0-frame placeholders,
and nothing waits for them. File > Export > Multitrack Mixdown (or Bounce, `mix_job_source`,
`mixdown_range`, an MCP mixdown) before the imports finish writes silence for those clips and reports
success.

**Fix:** refuse or hold mix renders while `extra.session_media` is not empty, or wait for those
imports first. **Test:** a mixdown asked for while session media are pending is refused or waits.

### - [ ] 299. A failed identity lookup is never retried by the write guard (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:1786`: `Some(None) => false`. Identities now come from the import worker, so one failed
lookup (a slow share, a locked file) means Save As or Export to another spelling of that path is never
matched: `\\nas\audio\take.wav` opened while the share is slow, then Save As to `Z:\audio\take.wav`
(the same file) writes over an open file that still shows as saved.

**Fix:** ask again for same-volume files whose identity is `Some(None)`, or store failures only for
offline placeholders. **Test:** a file whose first lookup failed is still matched by a later write.

### - [ ] 300. FFmpeg on PATH is used without a probe (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (`/code-review` of the fourth fix batch, `ed255fa2..8617e7b0`)

`src/ffmpeg.rs:311`: `find()` takes `installed().into_iter().next()`, and `installed()` ends with
`on_path()` with no `usable()` probe; the final `on_path().filter(usable)` branch can never run. With no
bundled or downloaded build and a stub `ffmpeg` on PATH, MP3 export picks the stub and fails with a
confusing decoder error instead of "no decoder".

**Fix:** probe the PATH entry inside `installed()`, or keep PATH out of that branch. **Test:** a stub
`ffmpeg` on PATH is not returned by `find()`.

### - [ ] 306. A replaced session's failed media opens Relink over the new one (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:2338`: `release_session_media` closes the placeholders but leaves their ids in
`extra.session_media`. Open session A (media on a slow share that fails), then session B: when A's
error arrives, "1 media file(s) offline" appears and Relink Media opens over B for a file B never used;
`offline` keeps a ghost id.

**Fix:** run that branch only when `self.file(event.id)` still exists, and drop the ids from
`session_media` in `release_session_media`/`forget_session_work`. **Test:** a failed import for a
closed placeholder opens nothing.

### - [ ] 307. Opening a session still closes the on-screen Waveform file (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/app.rs:5167`: `load_session_media` → `add_file` → `push_file` has already set `current` to the new
session's last placeholder when `release_session_media` checks `self.current != Some(*id)`. Session A
brought `take.wav`, open in Waveform, unedited; open session B with a media file not yet open:
`take.wav` passes the filter and is closed.

**Fix:** save `self.current` before loading the new media and compare with that (or keep new media
from taking `current`, as `open_paths` does with `activate_audio`). **Test:** the file on screen stays
open when another session is opened.
