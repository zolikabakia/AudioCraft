# Code review findings: Files: open, import, export

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 8. Recent files and workspaces are not written atomically (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present

`src/app.rs:5484` (Open Recent list) and `src/workspace.rs:675` (workspaces) use `fs::write`. A
crash or power cut during the write leaves a cut-off JSON file, and the list or the layouts are
lost at the next start. Preferences already use `audio::write_atomic` (`src/prefs.rs:653`).

**Fix:** use `crate::audio::write_atomic` in both places.

### - [ ] 11. Paths with non-UTF-8 names change when saved (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present

`src/app.rs:5482` saves the recent list with `to_string_lossy()`, and `src/sysui.rs:50` and
`:60` pass `display()` strings to the system opener. On Linux a file name that is not valid UTF-8
comes back with `�` and no longer opens.

**Fix:** pass `p.as_os_str()` to `Command::arg`. For the JSON list, store such paths as bytes
(`std::os::unix::ffi::OsStrExt::as_bytes`, base64) or skip them, and keep `to_string_lossy` only
for display.

### - [ ] 14. Opening a WAV reads the whole file again on the UI thread (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present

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

### - [ ] 21. `load` trusts the decoder's sample rate (Low, hardening)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

`src/audio.rs:357`: the rate from `dec.info()` goes into `AudioData` unchecked. With 0, `resample`
computes `ratio = inf` and asks for `usize::MAX` samples, and other code divides by it. The native
decoders refuse 0 today (`craft-audio` `read/native.rs:537`), but `AudioData` also comes from other
paths (the FFmpeg pipe).

**Fix:** `if info.sample_rate == 0 { return Err(...) }` in `load`, and the same guard where audio
arrives from FFmpeg. Test with a hand-made WAV header of rate 0.

### - [ ] 32. Mixdown and export grow with no memory check (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); now reachable at the "Navigate & play" level (#204)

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

### - [ ] 34. Effect settings from session files are not range-checked (Medium)

- **Status:** Fixed in part, see #184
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

### - [ ] 36. Video export writes over the target in place (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present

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
- **Re-checked:** 2026-12-03, still present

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

### - [ ] 55. A huge length in a header reserves memory unchecked (macOS) (Medium)

- **Status:** Open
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

### - [ ] 92. A partly unreadable session opens empty and saved (High)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/app.rs:4893`: `serde_json::from_value(v["tracks"]).unwrap_or_default()` drops every track if any
part of the list fails to parse (`Effect` has no fallback for an unknown variant, so a session from a
newer AudioCraft is enough); `markers`, `files`, `master`, `metronome` and `groups` are dropped the same
way, and `s.mark_saved()` (`:4910`) marks the empty session saved. Add a clip, Ctrl+S: the original
tracks are gone from disk.

**Fix:** if `tracks` or `files` fail to parse, return Err with serde's message (NotOpened, so Open Recent
keeps it); better, parse each track on its own and list the ones left out; never `mark_saved` a partial
load. **Test:** a session whose one track has an effect `{"FutureFx":{}}` gives Err and the file is
unchanged.

### - [ ] 93. Huge ids in a session overflow `next_id` (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/app.rs:4907`: `s.next_id = maxid + 1` with the largest id from the file; the dev profile (the
everyday build) keeps overflow checks, so `u64::MAX` panics on the UI thread (and `u64::MAX - 1` at the
first `Session::id()`, `src/session.rs:860`).

**Fix:** reject ids above about 2^53 or give every track and clip a fresh id on load; `checked_add` /
`saturating_add` in `Session::id`. **Test:** a session with that id opens (or errors) without a panic,
and adding a track works.

### - [ ] 94. Save As .sesx drops the Master rack and Track EQ (High)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/sesx.rs:1128`: `<masterTrack>` gets only its fader; `write_rack` is never called for
`s.master.rack`, and `eq_on`/`eq`/`eq_master` are never written. `compat::issues` (`src/compat.rs:32`)
lists none of these, so no warning is shown. Reopened, the mix sounds different.

**Fix:** write the master rack (an `<effectsRack>` under `<masterTrack>`, read back by `read_rack`) and
the Track EQ (a slot carrying the `audiocraft` JSON); failing that, name them in `compat::issues`.
**Test:** a round trip with a master reverb and a Track EQ keeps both, or `issues()` names both.

### - [ ] 95. Native sessions save bare relative names (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/app.rs:5721`: `session_json` writes media beside the session as the bare name `rain.wav` (only
the .sesx writer adds `./`, `src/sesx.rs:1159`). On load, `bare_name_is_stand_in` treats a bare name as
an old stand-in whenever the saved absolute path is on another drive, so the copy on D: plays
`C:\proj\rain.wav`, and its edits save beside the copy.

**Fix:** the same `./` prefix in `session_json` (and `write_backup`), with the rule's test in
`src/tests_rules.rs` as docs/PATHS-AND-RECENT.md asks. **Test:** a project saved in C:/p, copied with its
media to D:/q, resolves D:/q/rain.wav.

### - [ ] 96. Video duration from the header sizes allocations (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/video.rs:769`: the probed `Duration:` is used unchecked: `prepare_timeline_audio` resizes to
`duration * rate`, `stream_audio` reserves it (`:662`), `silent_track` makes `duration * 1000` samples
(`:1065`). A damaged or crafted container claiming 27777 hours aborts on allocation; `inf` panics.

**Fix:** pad only to `min(probe duration, decoded length + a few s)`, refuse non-finite or huge values,
`ensure_room` before padding. **Test:** `prepare_timeline_audio` with 1e9 s and a probe of
`99999999:00:00.00` return without allocating past the cap.

### - [ ] 97. Video audio import doubles memory unchecked (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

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

### - [ ] 99. Export drops text after a dot (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/export.rs:60`: `ExportOpts::path()` runs `file_stem()` on the typed name, after `open_export`
already stripped the extension (`:365`): "Mix 1.5" becomes "Mix 1.wav", "take.2.wav" is exported as
"take.wav", a mixdown of "Song v1.2" as "Song v1.wav", replacing an unrelated file (the warning line is
easy to miss).

**Fix:** strip only a known audio extension (`AUDIO_EXTS`). **Test:** `path()` for "take.2", "Mix 1.5" and
"song.wav" gives "take.2.wav", "Mix 1.5.wav", "song.wav".

### - [ ] 100. Bounce renders through the Master and mutes the bus (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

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

### - [ ] 102. Import worker panics are never reported (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/imports.rs:99`: the thread runs `work()` then sends; if `audio::load` or `peaks_for` panics, nothing
is sent, the file stays empty in Files and placements wait for ever. Relink handles it
(`Disconnected`), imports don't.

**Fix:** `catch_unwind` around `work()` and send an error. **Test:** `start_with` a panicking closure gives
an Err event and the queue empties.

### - [ ] 103. Parallel imports each pass `ensure_room` (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/imports.rs:99`: every import starts its own thread (a dropped folder expands to up to 2000
files, `src/app.rs:1868`), and each checks `ensure_room` against the same free memory, then all
allocate: 300 one-hour WAVs abort AudioCraft.

**Fix:** a bounded worker pool, or a shared reserved-bytes counter that `ensure_room` subtracts.
**Test:** 50 imports with a loader that records concurrency: at most N at once.

### - [ ] 104. Native sessions: rate, bits and heights unchecked (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/app.rs:4828`: `rate` accepts 0 or 4e9 (truncated by `as u32`), `bits` is `as u16` unchecked
(`:4849`), heights unclamped (sesx limits all three). Rate 0 writes a broken mixdown at 0 Hz; 4e9 sizes
render and effect buffers 83 000x too big and aborts.

**Fix:** the `.sesx` limits (`1000..=768_000`, bits 8/16/24/32, heights clamped), or refuse. **Test:** rate
0 and rate 4000000000 open at 48 kHz or give an error.

### - [ ] 105. Session open decodes on the UI thread (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/app.rs:4873` (`try_load_session`) and `:4683` (`load_sesx`) call `audio::load` one file after
another on the UI thread; single files go through the `ImportQueue`, and Relink must never decode on
the main thread (rule P5). 20 one-hour takes, or media on a slow share: minutes of "Not responding".

**Fix:** placeholders for every path and `imports.start` for each, placing clips as they arrive (the
`file_id`s are already stable). **Test:** loading a session whose loader blocks returns at once with the
file pending.

### - [ ] 106. Export overwrites the open source file (High)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/export.rs:425`: no disk-identity check, only `path.exists()` shows a line. The default name is the
file's stem in its own folder, so exporting master.wav (24-bit 96 kHz) at 16-bit 44.1 kHz replaces
master.wav on disk while the editor shows it saved. docs/PATHS-AND-RECENT.md P2 says identity decides
what may be written over.

**Fix:** in `export_commit`, check `self.files` with `library::same_file` against `o.path()`; refuse or ask
(ConfirmReplace), and mark that file changed on disk. **Test:** exporting file 1 to its own path is
refused; another existing path still asks.

### - [ ] 107. Save Selection As over the open file (High)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/filecmds.rs:1025`: the chosen path goes to `audio::save_wav` with no `same_file` check. Confirming
the open file's own name writes only the selection to disk; the file keeps `saved_pos`, closes without
a prompt, and the hour-long recording is gone.

**Fix:** check `self.files` with `library::same_file` first; refuse, or mark that file changed on disk and
dirty. **Test:** Save Selection As to the current file's path is refused, or leaves it dirty.

### - [ ] 108. Settings import is overwritten; settings export carries secrets (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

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

`src/session.rs:1405` (`effective_fades`) and `:1550` (`hidden_ranges`) compare every clip pair on a
track, on every `snapshot_with` (each edit) and in `.sesx` export and `compat::convert`. 50 000 short
clips (or a crafted .sesx): seconds per nudge.

**Fix:** sort by start and compare each clip only with those starting before its end. **Test:** 20 000
clips snapshot in under 100 ms and match the current fades on a small case.

### - [ ] 110. Session files have no size limit (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/sesx.rs:544`, `src/app.rs:4659` and `:4820` read the whole file; `session_text` copies it and the
XML tree is a third copy, on the UI thread. An `.xml` mentioning `<sesx` in its first 256 KB counts as
a session, so a 6 GB XML is read in full.

**Fix:** refuse session files above a limit (about 256 MB) by `metadata().len()` first. **Test:** a 300 MB
`.sesx` is refused unread.

### - [ ] 111. A bad workspace entry wipes every workspace (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/workspace.rs:662`: `from_str::<Workspaces>(...).ok().unwrap_or_default()` falls back to the
defaults when any `PanelId` is unknown (a newer AudioCraft, an imported settings file), and the next
`persist()` writes the defaults over the person's workspaces.

**Fix:** on a parse failure keep a copy (`workspaces.json.bad`) and don't persist over it; or parse
leniently (`#[serde(other)]` on `PanelId`) and drop unknown tabs. **Test:** a workspace with an unknown
panel survives load and persist, minus that panel.

### - [ ] 112. Relink to an already-open file (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/relink.rs:268`: `relink_file` checks only that the file is offline or clean, not
`file_at(path)`/`same_file` against other open files. Two Files entries then claim one disk file, and
saving one writes over what the other believes is on disk.

**Fix:** if another open file is the same file (P2), point the clips at its id (or refuse). **Test:**
relinking an offline file to a path open as file B leaves one entry, and the clips use B.

### - [ ] 113. `append` and zero-channel audio (hardening) (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/filecmds.rs:420`: `conform` returns 0-channel audio unchanged (`:390`), then `append` indexes
`b.ch[ci.min(b.channels() - 1)]`: `0 - 1` overflows. Same kind as item 61.

**Fix:** return `a.clone()` when `b.channels() == 0`. **Test:** `append(&stereo, &AudioData::new(48000, 0,
0))` returns `stereo`.

### - [ ] 114. Export never writes markers (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/export.rs:453`: only `f.meta` (INFO/iXML) is passed and `save_with_meta` has no cue writer; a
mixdown passes no metadata at all. An audiobook's chapter markers are lost.

**Fix:** write markers as `cue `/`LIST adtl` for WAV (session markers for a mixdown), or rename the box
"Include metadata". **Test:** a file with two markers exported with the box ticked reads back two cue
points.

### - [ ] 115. Close prompts skip sessions without clips (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/filecmds.rs:815`: Close All / Close Session tests `s.dirty`, other close paths `s.unsaved()`
(`src/dock.rs:2593`), and no path asks about a session without clips: a mixing template (tracks,
effects, a bus) closes without a prompt.

**Fix:** `self.item_unsaved(CloseItem::Session)` here, and count track or effect changes as worth asking
even with no clips. **Test:** a new session with a bus and an effect asks before Close All.

### - [ ] 116. Cancel shown where it cannot work (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 4, files)

`src/export.rs:518`: the `Save` and `Editor` job branches never read the cancel flag; clicking Cancel
during a long save leaves the window up until the write ends.

**Fix:** hide or disable Cancel for those stages, or check the flag before writing. **Test:** a Save job's
view offers no cancel.

### - [ ] 117. A replaced session's files stay open (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (reported by the user; cause found by reading the code)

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

### - [ ] 150. One unreadable value in preferences.json resets every preference (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/prefs.rs:648`: `serde_json::from_str(&s).ok().unwrap_or_default()` drops the whole file on any type
error (a field whose type changed between versions, a hand edit), and the next save writes defaults over
it: shortcuts, devices and the MCP token are lost. Same pattern as items 92 and 111.

**Fix:** read into a `serde_json::Value` and deserialize field by field (defaults only for bad fields),
or keep a `.bak` and warn before saving over it. **Test:** text with one wrongly typed field
(`"undo_steps": "80"`) loads with every other field kept.

### - [ ] 195. Export and video import search for FFmpeg differently (Medium)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/ffmpeg.rs:187`: `find()` (used by `audio::ffmpeg()` for export) tries only the selected decoder,
the bundled copy and PATH; `video::ensure_decoder`/`detect_decoder` also try `chosen_folders` and the
downloaded builds, as the Automatic label promises ("bundled first, then downloaded, then the system's").
On Linux with no system ffmpeg, after downloading the BtbN build and picking Automatic, video import
works but MP3 export fails.

**Fix:** one shared search in the same order (chosen folders, bundled, downloaded, PATH, guessed) for
both. **Test:** with only a downloaded build in a stand-in decoders folder, `find()` returns it.
