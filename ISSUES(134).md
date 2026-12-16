# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-16: 134 open issues** (0 High, 10 Medium, 124 Low; 118 open, 15 fixed in part, 1 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 352 | Audio engine | Medium | Live automation of effects that hold lists still copies them on the audio thread | Fixed in part | 2026-12-08 | 2026-12-09 |
| 483 | Audio engine | Low | On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end | Open | 2026-12-09 |  |
| 593 | Audio engine | Low | A lost rebuild answer can freeze a list effect's automation (to confirm) | Open | 2026-12-09 |  |
| 653 | Audio engine | Low | The peak cache can pair an old waveform with a file rewritten while it was opening | Open | 2026-12-14 |  |
| 660 | Audio engine | Low | After an edit, files up to about three minutes rebuild their overview on one thread on the window thread | Open | 2026-12-14 |  |
| 661 | Audio engine | Low | Drawing a long multi-part overview walks every part twice per pixel column | Open | 2026-12-14 |  |
| 662 | Audio engine | Low | At extreme zoom-out a transient also draws in the neighbouring pixel column | Open | 2026-12-14 |  |
| 663 | Audio engine | Low | An infinite sample vanishes from the zoomed-out waveform (unconfirmed) | Open | 2026-12-14 |  |
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 346 | Security and network | Low | If the window can't open, files handed over during startup are lost and the record stays | Open | 2026-12-08 |  |
| 379 | Security and network | Low | A hand-over can drop some of its files without a word | Open | 2026-12-08 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 381 | Security and network | Low | `instance.json` can name a listener that never answers | Open | 2026-12-08 |  |
| 382 | Security and network | Low | A connection thread that panics never gives back its slot | Open | 2026-12-08 |  |
| 383 | Security and network | Low | Two AudioCraft windows downloading the same build at once overwrite each other's files | Open | 2026-12-08 |  |
| 506 | Security and network | Low | A file double-clicked while AudioCraft closes can be lost | Open | 2026-12-09 |  |
| 508 | Security and network | Low | instance.json (token and proof) can be written outside the private folder | Open | 2026-12-09 |  |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Open | 2026-12-09 |  |
| 511 | Security and network | Low | Cancel doesn't stop a decoder download while it unpacks | Open | 2026-12-09 |  |
| 515 | Security and network | Low | Locate... in Relink Media touches a network path from the session | Open | 2026-12-09 |  |
| 673 | Security and network | Low | The FFmpeg download loop never ends if curl's status can't be read | Open | 2026-12-14 |  |
| 674 | Security and network | Low | On Unix, curl, tar and xdg-open come from the first PATH folder that has them, with no trust check | Open | 2026-12-14 |  |
| 675 | Security and network | Low | A program that answers one byte at a time can hold a new start for minutes (the rest of #354) | Open | 2026-12-14 |  |
| 677 | Security and network | Low | The download's size cap doesn't stop a stream without a length on curl before 8.4 | Open | 2026-12-14 |  |
| 681 | Security and network | Low | `read_capped` takes an interrupted read for the end of the output | Open | 2026-12-14 |  |
| 704 | Security and network | Low | On Linux and macOS, Generate Speech starts espeak and flite by bare name | Open | 2026-12-14 |  |
| 391 | MCP | Low | get_changes misses edits once a file's history is full | Fixed in part | 2026-12-08 | 2026-12-12 |
| 494 | MCP | Low | Automation on a plug-in setting is limited to 0 up to its current value | Open | 2026-12-09 |  |
| 596 | MCP | Low | `clip: null` and `to_track: null` are now refused | Open | 2026-12-09 |  |
| 369 | Files: open, import, export | Medium | Building waveform peaks for a long file can start hundreds of threads and crash | Fixed in part | 2026-12-08 | 2026-12-09 |
| 412 | Files: open, import, export | Low | Revert to Saved keeps the old sample type and markers, and decodes on the interface thread | Fixed in part | 2026-12-08 | 2026-12-12 |
| 491 | Files: open, import, export | Low | Converting to a much lower sample rate aliases | Open | 2026-12-09 |  |
| 522 | Files: open, import, export | Medium | A session with millions of keyframes runs AudioCraft out of memory when opened | Fixed in part | 2026-12-09 | 2026-12-09 |
| 599 | Files: open, import, export | Medium | Opening a session cuts automation past 20,000 keyframes | Fixed in part | 2026-12-09 | 2026-12-10 |
| 649 | Files: open, import, export | Medium | M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look | Open | 2026-12-14 |  |
| 654 | Files: open, import, export | Low | Saving 32-bit float WAV panics if a channel is shorter than the first (hardening) | Open | 2026-12-14 |  |
| 656 | Files: open, import, export | Low | AAC exports are rounded to whole milliseconds | Open | 2026-12-14 |  |
| 657 | Files: open, import, export | Low | MP3 exports write the full date into ID3v2.3 TYER, which takes only a year | Open | 2026-12-14 |  |
| 658 | Files: open, import, export | Low | An M4A tag value over 65,535 bytes gets a wrapped length | Open | 2026-12-14 |  |
| 659 | Files: open, import, export | Low | The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) | Open | 2026-12-14 |  |
| 664 | Files: open, import, export | Low | `mp3_info_frame` panics on a free-format first frame (hardening) | Open | 2026-12-14 |  |
| 678 | Files: open, import, export | Low | FFmpeg's error output is read without a cap or deadline, and lost on one non-UTF-8 byte | Open | 2026-12-14 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Open | 2026-12-14 |  |
| 691 | Files: open, import, export | Low | A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) | Open | 2026-12-14 |  |
| 692 | Files: open, import, export | Low | A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) | Open | 2026-12-14 |  |
| 693 | Files: open, import, export | Low | Zero-length Theora packets count as key frames, so a seek can start on one (unconfirmed) | Open | 2026-12-14 |  |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Open | 2026-12-14 |  |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Open | 2026-12-14 |  |
| 696 | Files: open, import, export | Low | Two conversions to the same output in one AudioCraft share one temporary name (unconfirmed) | Open | 2026-12-14 |  |
| 697 | Files: open, import, export | Low | Export Video with Mix from a source or to a name its new muxer refuses fails only after the mix renders | Open | 2026-12-14 |  |
| 698 | Files: open, import, export | Low | F4V videos, which AudioCraft can read, are sent to the converter | Open | 2026-12-14 |  |
| 699 | Files: open, import, export | Low | The converter re-encodes a picture AudioCraft already reads when only the sound needs converting | Open | 2026-12-14 |  |
| 700 | Files: open, import, export | Low | On Linux a file whose path isn't valid UTF-8 can't be converted | Open | 2026-12-14 |  |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Open | 2026-12-14 |  |
| 711 | Files: open, import, export | Low | The AVI/MPEG sound loop grows its channels without reserving, against FIXED #317's rule | Open | 2026-12-14 |  |
| 724 | Files: open, import, export | Low | An old preferences file loaded the lenient way loses its FFmpeg path | Open | 2026-12-14 |  |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 364 | Effects and plug-ins | Low | Rack effect windows copy the slot and take the engine lock every frame for every effect | Open | 2026-12-08 |  |
| 365 | Effects and plug-ins | Low | The Effect dialog never clears the readings it shows | Open | 2026-12-08 |  |
| 476 | Effects and plug-ins | Low | The EQ graph no longer labels 60, 80 and 90 Hz, even where they fit | Open | 2026-12-08 |  |
| 477 | Effects and plug-ins | Low | A guide name moved left of its line can run past the graph's left edge | Open | 2026-12-08 |  |
| 528 | Effects and plug-ins | Medium | Automating a reverb's Decay or Pre-delay rebuilds it at every step, cutting its tail | Fixed in part | 2026-12-09 | 2026-12-09 |
| 531 | Effects and plug-ins | Low | Opening a plug-in's Generic Controls nudges its values and marks the session changed | Open | 2026-12-09 |  |
| 705 | Effects and plug-ins | Low | An absurd Multiband Compressor makeup or Amplify gain silences every effect after it until playback stops | Open | 2026-12-14 |  |
| 706 | Effects and plug-ins | Low | A filter band with an absurd Q from a session rings for ever (unconfirmed) | Open | 2026-12-14 |  |
| 344 | Interface | Low | A grouped clip's trim drag that goes out and back leaves the group out of step | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 430 | Interface | Low | Deleting a track from its header menu draws and hit-tests the rest of that frame against the wrong rows | Open | 2026-12-08 |  |
| 431 | Interface | Low | The Media Browser reads folders on the interface thread and never retries a failed one | Open | 2026-12-08 |  |
| 446 | Interface | Low | A panel dragged from a one-panel float onto a later float lands in its default spot | Open | 2026-12-08 |  |
| 453 | Interface | Low | A docked Mixer panel's menu can't close, undock or move it | Open | 2026-12-08 |  |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Open | 2026-12-08 |  |
| 538 | Interface | Medium | On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) | Fixed in part | 2026-12-09 | 2026-12-09 |
| 557 | Interface | Low | The pitch display and spectrogram can show another file's result | Fixed in part | 2026-12-09 | 2026-12-12 |
| 561 | Interface | Low | A free-space query that hangs stops the disk readout for the rest of the session | Open | 2026-12-09 |  |
| 565 | Interface | Low | A lasso drawn along 0 Hz on the linear scale adds no points | Open | 2026-12-09 |  |
| 617 | Interface | Low | Internal and assistant copies overwrite the system clipboard with a note | Open | 2026-12-09 |  |
| 618 | Interface | Low | On Windows, rebuilt clipboard chords drop or replace modifiers | Open | 2026-12-09 |  |
| 629 | Interface | Low | Generate Speech can add the wrong text as a file, or drop an Add | Open | 2026-12-09 |  |
| 631 | Interface | Low | Export Video with Mix freezes the window while it mixes the session | Open | 2026-12-09 |  |
| 632 | Interface | Low | With Spline Curves on, a long envelope slows every frame quadratically | Open | 2026-12-09 |  |
| 635 | Interface | Low | Properties' clip Start, Offset and Duration ignore groups and the source length | Open | 2026-12-09 |  |
| 636 | Interface | Low | Export Video with Mix can replace an existing video without asking | Open | 2026-12-09 |  |
| 639 | Interface | Low | The Effects menu shows fixed shortcut text | Open | 2026-12-09 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Fixed in part | 2026-12-08 | 2026-12-13 |
| 440 | Tests and startup | Low | Two relink race tests can pass without the race happening | Open | 2026-12-08 |  |
| 464 | Tests and startup | Low | Many tests still wait a fixed number of frames instead of WAIT_DEADLINE | Open | 2026-12-08 |  |
| 465 | Tests and startup | Low | The "request while Preferences is open" check passes when the Allow button never appears | Open | 2026-12-08 |  |
| 466 | Tests and startup | Low | Test folders named only by process id are still left behind on a failure | Open | 2026-12-08 |  |
| 467 | Tests and startup | Low | EnvGuard is unsafe in the parallel runs the project itself makes | Open | 2026-12-08 |  |
| 468 | Tests and startup | Low | item129 leaves VST3 host state changed and depends on test order | Open | 2026-12-08 |  |
| 469 | Tests and startup | Low | item303's lock test has about 20 ms of margin | Open | 2026-12-08 |  |
| 470 | Tests and startup | Low | p2_write_guards_find_a_file_another_program_replaced can pass without a kept identity | Open | 2026-12-08 |  |
| 471 | Tests and startup | Low | item107's test never runs Save Selection As | Open | 2026-12-08 |  |
| 480 | Tests and startup | Low | The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line | Open | 2026-12-08 |  |
| 585 | Tests and startup | Low | The installer test claiming list lines can't reach outside the folder never checks it | Open | 2026-12-09 |  |
| 622 | Tests and startup | Medium | Several tests for fixed items pass without their fix | Fixed in part | 2026-12-09 | 2026-12-11 |
| 642 | Tests and startup | Medium | Four decoder tests fail on Linux: their folders sit under the world-writable `/tmp`, which `trusted()` refuses (#376, #503) | Fixed in part | 2026-12-12 | 2026-12-13 |
| 623 | Tests and startup | Low | New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind | Open | 2026-12-09 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 645 | Tests and startup | Low | The full test run is near the 120 s limit and sometimes past it | Fixed in part | 2026-12-13 | 2026-12-13 |
| 655 | Tests and startup | Low | Running the tests empties the developer's real media cache | Open | 2026-12-14 |  |
| 665 | Tests and startup | Low | #530's playback half has no test | Open | 2026-12-14 |  |
| 679 | Tests and startup | Low | #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` | Fixed | 2026-12-14 | 2026-12-16 |
| 682 | Tests and startup | Low | Moving the program-search tests dropped two checks | Open | 2026-12-14 |  |
| 712 | Tests and startup | Low | item36's rewrite can't fail: its source fails before the partial file is made | Open | 2026-12-14 |  |
| 713 | Tests and startup | Low | item194's rewrite tests its own closure, not `converter::downloaded` | Open | 2026-12-14 |  |
| 714 | Tests and startup | Low | issue369's rewrite can't fail for the errors it names | Open | 2026-12-14 |  |
| 719 | Tests and startup | Low | `--bench -V` takes the flag as the output name, and #435's test can't catch a revert | Open | 2026-12-14 |  |
| 721 | Tests and startup | Low | item56's huge-level-count case passes on the header checksum, not on the count | Open | 2026-12-14 |  |
| 722 | Tests and startup | Low | issue546's "the file counts as changed" assert can never fail | Open | 2026-12-14 |  |
| 723 | Tests and startup | Low | issue478's check sits inside `if let Some(..)`, so a `fit_end` that always returns None passes | Open | 2026-12-14 |  |
| 444 | Build and release | Low | The packaging check doesn't look at the Python build scripts | Fixed in part | 2026-12-08 | 2026-12-13 |
| 715 | Build and release | Low | An update leaves the folders of removed files behind (empty vendor\ffmpeg) | Open | 2026-12-14 |  |
| 717 | Build and release | Low | check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) | Open | 2026-12-14 |  |
| 718 | Build and release | Low | check-build-files.py calls a folder unlisted when an entry's base is the folder itself | Open | 2026-12-14 |  |
| 726 | Build and release | Low | The packaging scripts still write packages into the project's dist/ folder | Open | 2026-12-14 |  |
| 583 | CI | Low | The cut fix list points to an artifact that holds the same cut list | Open | 2026-12-09 |  |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Open | 2026-12-09 |  |
| 479 | Code quality | Low | Every clip header with a long name lays its name out several times each frame | Open | 2026-12-08 |  |
| 666 | Code quality | Low | New functions took other functions' doc comments (curve_editor, migrate) | Open | 2026-12-14 |  |
| 676 | Code quality | Low | Doc comments in ffmpeg.rs describe the wrong function or removed code | Open | 2026-12-14 |  |
| 708 | Code quality | Low | `__shut` in `rack_windows` is never set any more | Open | 2026-12-14 |  |
| 720 | Code quality | Low | `--help` says --probe-plugin is used by the plug-in scan | Open | 2026-12-14 |  |
| 725 | Code quality | Low | `#[cfg(test)]` is written twice on `mod tests;` | Open | 2026-12-14 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (9: 1 Medium, 8 Low)

### - [x] 352. Live automation of effects that hold lists still copies them on the audio thread (Medium)

- **Status:** Fixed in part, see #592, #593
- **Fixed:** 2026-12-09, commit `44676c6f`: `request_rebuild` sends nothing while a list effect's build is out and its spare is away (asked again next block); `take_built` keeps an outdated answer's effect as the slot's spare.. Test: `issue352_waiting_rebuild_requests_copy_nothing`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue352_waiting_rebuild_requests_copy_nothing` fails with it undone in a copy of main at `e197d021`; the rest is #592, #593.
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/dsp.rs:4824`-`:4850` (`request_rebuild`, item 295's fix): the slot's spare goes to the builder with the first request; while that build is out, every block where the lane moved finds no spare and runs `e.clone()` (the EQ's bands, curve points) on the audio thread, each with a new sequence number. The answer to the first request then fails `asked == seq` in `take_built` (`:4687`) and is dropped, so the spare never comes back and every later rebuild allocates.

**Fix:** send at most one request per slot at a time (then the latest values), and put an effect that comes back stale into `spares[i]` instead of dropping it. **Test:** a ramping band-gain lane over many blocks: no allocation on the audio thread after the first.

### - [ ] 483. On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Re-checked:** 2026-12-14, still present (session.rs:2718-2726) (max review of 78cddadd..de21ae5e)

`src/session.rs:2538`-`:2546`: item 309's fix wraps the effect lanes and the clip audio (`at()` in `track_signal`), but `t.gains(tt)`, `automation_gain(&t.vol_env, tt, ..)` and `env_db(&t.extra.mute, tt)` use the unwrapped `tt`. Example: loop 0-4 s, a 0.5 s latency plug-in on the Master and a Mute lane from 4.0 s: for 0.5 s after each wrap the audio from the loop's start is muted.

**Fix:** wrap `tt` the same way (`Scratch::wrap` / `loop_range`) in render_mix's per-frame loop. **Test:** a looped session with a latent Master and a Mute lane past the loop's end plays the loop's start unmuted.

### - [ ] 593. A lost rebuild answer can freeze a list effect's automation (to confirm) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (dsp.rs:4985-4994) (max review of 78cddadd..de21ae5e)

`src/dsp.rs:4860` (`request_rebuild`) now returns false while `asked` is set and there is no spare, with no time-out; only a matching `take_built` or `fill_spares` clears it. A scrub during `flush_outside` runs `render_mix` on the temporary `ChainCache::live()`, which can drain the global answer queue; the real cache's `asked` then stays set and the lane no longer moves the sound until an edit.

**Fix:** after a few blocks with no answer, clear `asked` and allow one more request; or tie the answer queue to one cache. **Test:** a request whose answer is dropped is asked again.

### - [ ] 653. The peak cache can pair an old waveform with a file rewritten while it was opening (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/peakcache.rs:114`: `store` and `load` read the file's identity when they run, after the decode and the seconds-long `build_whole`, so a same-length rewrite in between is saved under the new identity with the old peaks. Every later open shows the old waveform while the new audio plays (the base had the same race with its path/size/mtime key).

**Fix:** Take the `SourceIdentity` in the import worker before decoding, and store only if it still matches after building. **Test:** A test hook that rewrites the file between decode and store: nothing is stored.

### - [ ] 660. After an edit, files up to about three minutes rebuild their overview on one thread on the window thread (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:503`, `:535`-`:544`: `Peaks::build` builds anything under 2 x `PEAK_PART` (8.4 M frames, about 175 s at 48 kHz, whatever the channel count) in one craft pass, on the UI thread after every edit (`refresh_peaks`); the base split over threads from about 44 s. Example: an effect on a 2:50 8-channel file runs about 65 M samples through the per-frame builder on the UI thread.

**Fix:** Lower the single-part threshold, count frames x channels, or rebuild off the UI thread. **Test:** A bench of `Peaks::build` on 170 s x 8 channels.

### - [ ] 661. Drawing a long multi-part overview walks every part twice per pixel column (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:558`, `:563`: each `range` call (per column, per channel, navigator, lanes, every Multitrack clip lane) walks all parts in `fits()` and in the loop with no early exit. Multi-part overviews come from any edit, recordings and opens with the cache off; a 10-hour stereo recording has 412 parts, about 6 M part visits per repaint.

**Fix:** Check `fits` once when the overview is attached; find the first part with `a / PEAK_PART` (or `partition_point`) and stop at `b`. **Test:** A bench of 4,000 `range` calls on a 3-hour multi-part `Peaks`.

### - [ ] 662. At extreme zoom-out a transient also draws in the neighbouring pixel column (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:571`: `range` picks the coarsest craft level with 2 x bucket <= span; craft's levels go past the old 16,384-frame cap, so edge buckets reach up to half a column beyond each edge. Example: mono 8 M frames with one spike at 2,641,440: `range(2,021,940, 2,621,940)` returns 1.0 though the spike is 19,500 frames past b. Shows in the navigator of any file of about 3 hours or more.

**Fix:** Cap the drawing level (bucket at most span/16 or 16,384 frames), or take the edge buckets from a finer level. **Test:** The example above returns hi = 0.

### - [ ] 663. An infinite sample vanishes from the zoomed-out waveform (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:578`: craft's buckets leave non-finite samples out of min/max, while `range`'s raw path (under 128 frames) draws them full scale; the base kept infinities at every level. Save then refuses the file with "invalid samples (NaN)" though nothing shows. Only recording from a float device seems to deliver one.

**Fix:** Track non-finite samples per bucket (or fall back to raw for such buckets) and draw them full scale. **Test:** A file with one +inf sample shows full scale at the whole-file zoom.

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

## Security and network (17: 17 Low)

### - [ ] 346. If the window can't open, files handed over during startup are lost and the record stays (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)
- **Re-checked:** 2026-12-14, still present (`run_native`'s result is returned without `instance::forget()`) (max review of 78cddadd..de21ae5e)

`src/main.rs:439` (`instance::listen_early`, #72's fix) writes `instance.json` and takes handed-over files before `eframe::run_native` (`:500`); the record is removed only on exit from the window (`src/layout.rs:174`), which never runs when `run_native` returns an error (no GL context, the window can't be made). A second double-click in that time hands its file over and exits; the first then fails and quits: the file is never opened, and a stale record is left (the next start's ping finds nobody, so it recovers).

**Fix:** call `instance::forget()` in `main` once `run_native` returns (always, or on an error), and say which files were not opened. **Test:** hard to reach in a test; a code review of `main`'s ending.

### - [ ] 379. A hand-over can drop some of its files without a word (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:86`-`:95` (`parse`) leaves out entries that are not absolute but answers ok when any path is left, and the new start then exits; the sender (`:155`) passes a path it could not make absolute (`unwrap_or_else(|_| p.clone())`) as it is. A start with `["C:\a.wav", ""]` opens a.wav only, and nothing says the other was dropped.

**Fix:** refuse the whole request when any entry is dropped, and have `hand_over_to` return false when `absolute()` fails. **Test:** a request with one bad path is answered "no".

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [ ] 381. `instance.json` can name a listener that never answers (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present; a failed spawn now drops the listener, so later starts get "connection refused" rather than the 6 s wait (max review of 78cddadd..de21ae5e)

`src/instance.rs:296`-`:305` (`start_at`) writes the record (`claim`) before spawning the serve thread and ignores a failed spawn; the bound listener then takes connections into its backlog and never replies, so every later start waits the full 6 s in `hand_over` and again in `claim`.

**Fix:** spawn the thread first and claim only when it started, or forget the record when the spawn fails. **Test:** a failed spawn leaves no record.

### - [ ] 382. A connection thread that panics never gives back its slot (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:214`: `mine.fetch_sub` runs only when the closure ends normally. A panic in `parse`, `same_secret` or `wake()` (egui's `request_repaint` on a context being torn down) leaves `active` up; after four, every hand-over is answered "no" for the rest of the session.

**Fix:** decrement in a drop guard made at the start of the closure. **Test:** a panicking connection handler leaves the count where it was.

### - [ ] 383. Two AudioCraft windows downloading the same build at once overwrite each other's files (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (converter.rs:422, ffmpeg.rs:338-339; also hit by closing and reopening the converter during a download) (max review of 78cddadd..de21ae5e)

`src/converter.rs` (`download`, since 0.33 the converter's FFmpeg download) uses the fixed name `.<id>.download`, and `src/ffmpeg.rs` (`install_checked`) the fixed `.staging/<id>` and starts with `remove_dir_all(&stage)`. Two windows (possible: the hand-over covers only files opened from outside) clicking Download together share them: a checksum fails, or one deletes the other's staging folder while tar unpacks into it.

**Fix:** add the process id or a random suffix to the temporary names. **Test:** two downloads with stand-in fetches use different names.

### - [ ] 506. A file double-clicked while AudioCraft closes can be lost (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:203`, with `on_exit` (`src/layout.rs:204`): `forget()` runs first, then plug-in teardown takes time while the serve thread still accepts; a start that read the record just before connects, gets 'ok', and exits, and the paths go into a channel nobody reads. Example: closing with several VST3 plug-ins and double-clicking a .sesx at the same moment: the session never opens.

**Fix:** stop the listener (a 'closing' flag the serve thread checks to answer 'no') before or with `forget()`. **Test:** with the flag set, a hand-over returns false.

### - [ ] 508. instance.json (token and proof) can be written outside the private folder (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:40` (`info_path`) uses `prefs::config_dir` (`src/prefs.rs:668`), which takes `APPDATA` or `HOME` as given, without the absolute check item 76 added for the install root. With `HOME=.` or a relative `APPDATA`, the record lands in the working folder, e.g. a shared project folder whose permissions let other accounts read it and hand over paths as the owner.

**Fix:** ignore relative `APPDATA`/`HOME` in `config_dir` (or at least in `info_path`), and don't listen without a private folder. **Test:** with a relative HOME, `info_path` is None.

### - [ ] 509. A new start lets an unchecked process take the foreground (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:160`-`:163`: `AllowSetForegroundWindow(pid)` runs with the record's pid before `ask` checks the proof; after a crash Windows may have reused the pid for another program, which then gets the right to take the focus at each double-click.

**Fix:** call it only after `ask` returned true. **Test:** none (a Windows call; code review).

### - [ ] 511. Cancel doesn't stop a decoder download while it unpacks (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)
- **Re-checked:** 2026-12-14, still present (tar via `.output()`; the archive is now hashed twice without checking Cancel) (max review of 78cddadd..de21ae5e)

`src/ffmpeg.rs:608`-`:623` (`install_checked`) runs `tar` with `.output()`, which waits for the end, keeps its output in memory and never looks at `cancel` (only `fetch` does). On a slow disk, Cancel during the unpack does nothing and the build is installed anyway, replacing the old one.

**Fix:** pass `cancel` in, spawn tar and poll `try_wait` as `fetch` does, kill it and remove the staging folder on cancel; send its output to null. **Test:** a cancel during a stand-in unpack leaves no build installed.

### - [ ] 515. Locate... in Relink Media touches a network path from the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Re-checked:** 2026-12-14, still present (relink.rs:660) (max review of 78cddadd..de21ae5e)

`src/relink.rs:632`: `row.expected.parent().filter(|d| d.is_dir())` runs on a foreign `\\host\share` path from the session, which item 35 never touches; Windows connects to the host (sending credentials) just to choose the dialog's starting folder.

**Fix:** skip `is_dir()` and `set_directory` when `library::foreign_share` is true. **Test:** none (a file dialog; code review).

### - [ ] 673. The FFmpeg download loop never ends if curl's status can't be read (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:440` (`download`) leaves its loop only on `Ok(Some(status))` from `try_wait`; an `Err` sleeps 150 ms and tries again for ever (the removed `ffmpeg::fetch` returned "curl: <error>"). On Unix with children reaped elsewhere (ECHILD) the bar stays at about 89 % and the thread spins until Cancel.

**Fix:** Return `Err(e)` as before. **Test:** Move the wait into a function taking a `try_wait` closure; an Err ends it with an error.

### - [ ] 674. On Unix, curl, tar and xdg-open come from the first PATH folder that has them, with no trust check (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP (pre-existing))

`src/programs.rs:56` (`system_program`): the first absolute PATH folder wins, with no `trusted()` check, though an FFmpeg found the same way had to pass it (FIXED #377); the module doc promises "the operating system's own". Example: a group-writable `/usr/local/bin` (root:staff 2775 on older Debian) with a planted `tar` runs on the verified archive as the person.

**Fix:** Skip PATH folders `trusted()` refuses (move it into programs.rs), or look in `/usr/bin` and `/bin` first. **Test:** (Unix) with PATH's first folder 0777 holding `tar`, `system_program("tar")` skips it.

### - [ ] 675. A program that answers one byte at a time can hold a new start for minutes (the rest of #354) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/instance.rs:154` (`short_line`) reads up to 256 bytes with a timeout per read, not a deadline (the listener got one in REVIEW item 28). A program on the recorded port that sends a byte every 1.4 s holds `hand_over` about 6 minutes and `alive()` in `claim` about 2. #354 as written is gone since #505's challenge.

**Fix:** Read the answer against a deadline of `wait`, as `read_line_by` does. **Test:** A listener that answers with one byte every 400 ms: `alive()` returns within about a second.

### - [ ] 677. The download's size cap doesn't stop a stream without a length on curl before 8.4 (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:443`: on curl older than 8.4 (Ubuntu 22.04 has 7.81, Debian 12 7.88) `--max-filesize` acts only when the server announces a length. The loop reads the file's size every 150 ms and knows the pinned size but never stops at it; a chunked redirect target can write until the hour is up.

**Fix:** Kill curl once the file passes `b.size`, and pass `--max-filesize` as the pinned size. **Test:** A fake fetch that writes past the pinned size is stopped and nothing is installed.

### - [ ] 681. `read_capped` takes an interrupted read for the end of the output (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:282`: `ErrorKind::Interrupted` ends the read; std's readers retry. A signal during the version probe (a handler without SA_RESTART) cuts the answer short, so a working FFmpeg is reported as "did not answer as FFmpeg".

**Fix:** `Err(e) if e.kind() == ErrorKind::Interrupted => continue`. **Test:** A reader that returns Interrupted once then data hands on all the data.

### - [ ] 704. On Linux and macOS, Generate Speech starts espeak and flite by bare name (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))

`src/speech.rs:174` (`offline_speech_command`) uses `Command::new(program)` (called at `:254`), while PowerShell, curl and tar go through `programs::system_program` (items 135, 193); this range moved only the Windows branch. With an empty or relative PATH entry a planted espeak in the working folder runs with the typed text.

**Fix:** Build the command from `programs::system_program(program)` (also finds a Homebrew espeak when started from Finder). **Test:** With PATH `bin::/usr/bin`, the espeak command's program path is absolute.

## MCP (3: 3 Low)

### - [ ] 391. get_changes misses edits once a file's history is full (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The change snapshot holds the open file's audio version, so an edit at a full history (step and count unchanged) is listed; the session side still compares the step, the count and the label (two same-named steps at a full session history can still be missed).. Test: `issue391_an_edit_at_a_full_history_is_listed`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-14, still present (the session side has no revision counter) (max review of 78cddadd..de21ae5e)

`src/mcp.rs:2061`-`:2084` (`note_changes`) compares only `hist_pos` and the history length for a file; when `push()` drops the oldest step (undo limit or the memory budget, which long files reach quickly) both stay the same and the edit is never listed. In Multitrack the label check saves it, unless two steps in a row have the same name.

**Fix:** compare the step's label or a step counter in the file branch too, and a counter that only grows (`session.revision`) for the session. **Test:** an edit at a full history is listed.

### - [ ] 494. Automation on a plug-in setting is limited to 0 up to its current value (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Re-checked:** 2026-12-14, still present (mcp.rs:2927) (max review of 78cddadd..de21ae5e)

`src/mcp.rs:2715` (`automatable`) takes ranges from `Effect::auto_params()`, which gives plug-in settings `v.min(0.0)..v.max(1.0)` (`src/dsp.rs:786`), not the plug-in's own range that set_effect uses (`knobs()` / `plugins::info`). Example: a plug-in cutoff of 20-20000 Hz at 1000: get_automation reports 0-1000, set_automation keyframes [[0,200],[4,8000]] are stored as [[0,200],[4,1000]], and 5 Hz is accepted.

**Fix:** take plug-in ranges from `knobs(&s.effect)` as set_effect does. **Test:** set_automation on a stand-in plug-in keeps a keyframe above the current value within the plug-in's range.

### - [ ] 596. `clip: null` and `to_track: null` are now refused (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/mcp.rs:1370`-`:1375` (#493's fix) refuses any present value `as_u64()` can't read, Null included; many clients fill optional parameters with null, which used to mean absent (get_automation {track:0, clip:null} worked on the track).

**Fix:** treat `Value::Null` as absent (also in `show_lane` and `mcp_rack`), or document that null is refused. **Test:** get_automation with clip null works on the track.

## Files: open, import, export (27: 4 Medium, 23 Low)

### - [x] 369. Building waveform peaks for a long file can start hundreds of threads and crash (Medium)

- **Status:** Fixed in part, see #594
- **Fixed:** 2026-12-09, commit `44676c6f`: `Peaks::build` splits a long channel's first level over `par::map` (at most `par::threads()` threads, a worker's panic passed on rather than an empty part). Test: `tests_review::issue369_long_peaks_are_built_in_order` (a 3-minute channel's blocks against a plain pass)
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/audio.rs:457`-`:461` (`Peaks::build`) starts one scoped thread per 1M samples of each channel with no cap, ignoring `par::threads()` and the Preferences thread limit; a 3-hour 48 kHz stereo file starts about 494 per channel. `scope`'s `spawn` panics when the system refuses a thread (AGENTS.md: never crash), and a worker that panics becomes an empty part (`unwrap_or_default`), shifting all later peaks.

**Fix:** run it through `crate::par::map_min` over the chunk indices, or cap the parts at `par::threads()`. **Test:** a long input builds with at most `par::threads()` threads.

### - [x] 522. A session with millions of keyframes runs AudioCraft out of memory when opened (Medium)

- **Status:** Fixed in part, see #599, #600
- **Fixed:** 2026-12-09, commit `44676c6f`: `sanitize_loaded` keeps at most `MAX_KEYFRAMES` (20,000) keyframes per envelope and their handles (clip volume, pan and fade shapes, track volume, pan and automation lanes, the Master's volume). Test: `tests_review::issue518_522_a_loaded_session_is_cut_to_the_limits`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue518_522_a_loaded_session_is_cut_to_the_limits` fails with it undone in a copy of main at `e197d021`; the rest is #599, #600.
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/session.rs:955`-`:975` (`sanitize_loaded`) keeps every keyframe of `env`, `pan_env`, `vol_env` and `auto.params`; each `snapshot_with` bakes curved envelopes at 64 points per segment (`curves::bake`). 3,000,000 curved keyframes in a session file need several GB on every mix refresh, and a failed allocation ends the program.

**Fix:** cap keyframe counts on load (and in the .sesx `keyframes()` reader), or limit the baked output. **Test:** a session with too many keyframes loads cut to the limit.

### - [ ] 599. Opening a session cuts automation past 20,000 keyframes (Medium)

- **Status:** Fixed in part
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `sanitize_loaded` thins an envelope past `MAX_KEYFRAMES` over its whole length (`curves::thin`, largest triangle three buckets; first and last keyframes kept, handles dropped) instead of cutting its end, returns how many were thinned, and opening a session says so in the status bar. Still open: the limit is not applied when keyframes are recorded.. Test: `issue599_long_automation_is_thinned_not_cut`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/session.rs:957`-`:989` (#522's fix): every envelope is cut to its first `MAX_KEYFRAMES` (20,000), but real sessions can hold more: the .sesx export and Convert for Audition bake curves to up to 64 points per segment, and Audition's Write-mode automation over a long session gets there. Everything after keyframe 20,000 is gone, the lane holds its last value, and a save makes the loss permanent.

**Fix:** thin the envelope (e.g. `curves::simplify`) instead of cutting its end, apply the limit when keyframes are made, and tell the user when a load cuts anything. **Test:** a session with 45,000 recorded keyframes keeps its shape to the end.

### - [ ] 412. Revert to Saved keeps the old sample type and markers, and decodes on the interface thread (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Revert to Saved takes the bits and float of the reloaded file (the steps before keep theirs) and the markers of the saved state, and keeps the partial-read flag; the decode still runs on the interface thread.. Test: `issue412_revert_brings_back_the_sample_type`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/filecmds.rs:1204`: only `data` is pushed while `saved_pos` is set; `bits`, `float` and the markers stay as they were. A 16-bit file converted to 32-bit float, then reverted, looks saved but the next Save writes float.

**Fix:** take `bits`, `float` and the markers from the reload too, and decode through the import queue. **Test:** convert, revert: the file's type is the disk's.

### - [ ] 491. Converting to a much lower sample rate aliases (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)
- **Re-checked:** 2026-12-14, still present (audio.rs:220, 16 taps) (max review of 78cddadd..de21ae5e)

`src/audio.rs:221`-`:233` (`resample`): the windowed-sinc kernel stays ±16 input samples wide (`taps = 16`) however low `cutoff = ratio` goes, so once 1/cutoff nears 16 the window cuts the sinc before its first zero and the low-pass is far too wide. Example: 192 kHz to 8 kHz (ratio 1/24, first zero at 24 samples): content from 4 to about 12 kHz folds back into 0-4 kHz.

**Fix:** widen the window with the ratio (taps = ceil(16 / cutoff)) and evaluate the window over that span. **Test:** a 6 kHz sine converted from 48 kHz to 8 kHz comes out below -60 dB.

### - [ ] 649. M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look (Medium)

- **Status:** Open
- **Note:** 2026-12-16 00:32 UTC: needs CraftLibs: its MP4 writer (`Mp4Writer`) writes only QuickTime `udta` text atoms; writing `meta/ilst` here would mean moving the media data and rewriting chunk offsets after the writer has finished. To be raised in storytold/craft-libs (an `ilst` option for `WriterOptions.metadata`).
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1381`, `:1254`, relying on craft-media `mux/boxes.rs:370-381` (`write_udta`): only keys starting with `©` are kept, so `trkn` vanishes, and the rest go into QuickTime `moov/udta/©nam` text atoms, not the iTunes `meta/ilst` items FFmpeg wrote. The Metadata panel promises the ID3 tab is "Written into MP3 and AAC (M4A) exports" (`dock.rs:1912`). `mp3_and_aac_exports_are_written_through_craftlibs` only greps the bytes for the title.

**Fix:** Write `udta/meta(hdlr mdir)/ilst` with `data` atoms and a binary `trkn` (in craft-media or here). **Test:** Export with Title and Track 3, parse the boxes: `moov/udta/meta/ilst/©nam` and `ilst/trkn` exist.

### - [ ] 654. Saving 32-bit float WAV panics if a channel is shorter than the first (hardening) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:766`: the float branch of `wav_bytes` indexes `c[i]` up to `d.frames()`; this range moved the integer branch to `pcm_le`, which uses `c.get(i)`. No producer makes ragged channels today (decoders truncate, recordings use `even_out`).

**Fix:** `c.get(i).copied().unwrap_or(0.0)` here and in `flac_bytes`, or refuse ragged data in `save_encoded`. **Test:** `wav_bytes(&AudioData { rate: 48000, ch: vec![vec![0.0; 10], vec![0.0; 5]] }, 32, true)` returns without panicking.

### - [ ] 656. AAC exports are rounded to whole milliseconds (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1386`-`:1387` (`m4a_bytes`): the movie timescale stays 1000 and the edit list uses `length_ms`, so a file reads back up to ±0.5 ms off (24 samples at 48 kHz); an export under 0.5 ms gets a zero-length edit and plays 1024 padded frames. craft's own M4A writer sets `movie_timescale = sample_rate` and trims the last packet.

**Fix:** `wopts.movie_timescale = d.rate` and `segment_duration = d.frames()`, or write through craft's FileEncoder. **Test:** Export 48,023 frames at 48 kHz: the elst duration and the length read back are exactly 48,023.

### - [ ] 657. MP3 exports write the full date into ID3v2.3 TYER, which takes only a year (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1253` (`id3_tag`): LOSSY_TAGS' (`Date`, `TYER`) is written as it is, so an ICRD of 2026-12-13 becomes TYER `2026-12-13`, which strict readers drop. FFmpeg wrote ID3v2.4 TDRC.

**Fix:** Write the year to TYER (and DDMM to TDAT), or write an ID3v2.4 tag with TDRC. **Test:** Export with Date 2026-12-13: TYER is `2026`.

### - [ ] 658. An M4A tag value over 65,535 bytes gets a wrapped length (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1380`: values (a LIST/INFO Comment up to 1 MiB) go unbounded to craft-media's `write_udta`, which writes `v.len() as u16`. Example: a 70,000-byte ICMT gives a `©cmt` length of 4,464 in a 70,000-byte atom.

**Fix:** Cap or refuse values over 65,535 bytes here, or write `ilst` data atoms (#649). **Test:** A 70,000-byte comment exports to a file craft-media reads back with every tag intact.

### - [ ] 659. The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1357`: only the frame-count flag is set, so the LAME block starts at byte 48 instead of LAME's 0x9C, and the tag CRC and music CRC are 0. Decoders that read the delay at LAME's fixed offset or check the CRC keep the priming and padding (about 24 ms at the start), breaking loops. FFmpeg, mpg123 and AudioCraft's reader trim correctly; depends on the player.

**Fix:** Write LAME's full layout (frames, bytes, TOC, tag at 0x9C) with the CRC-16 over bytes 0-189. **Test:** The exported Info frame has the LAME tag at 0x9C and a CRC that checks.

### - [ ] 664. `mp3_info_frame` panics on a free-format first frame (hardening) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1342`-`:1343`: craft's `parse_header` gives `frame_bytes == 0` for bitrate index 0, so `vec![0u8; 0]` then `f[..4]` panics. The only caller feeds craft's encoder output, which is never free format.

**Fix:** Return None when `h.frame_bytes < 4 + side + 36` (or use `get_mut`). **Test:** `mp3_info_frame(&[0xFF, 0xFB, 0x00, 0x00], 0)` returns None.

### - [ ] 678. FFmpeg's error output is read without a cap or deadline, and lost on one non-UTF-8 byte (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:261` (`run_ffmpeg`): stderr goes through `read_to_string` (no cap, #510), the reader is joined until the pipe closes (#378), and one non-UTF-8 byte (a Latin-1 file name on Linux) drops the whole message, so the person sees "FFmpeg could not convert it.".

**Fix:** `read_capped` into bytes, keep the last few KB, decode with `from_utf8_lossy`, stop waiting at a deadline. **Test:** A fake reader of 10 MB stays under the cap and keeps its last line; one with a Latin-1 byte keeps its message.

### - [ ] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:370` (`builds_for`) picks by operating system only. On a Raspberry Pi the person downloads 41 MB, then `swap_in` refuses it ("does not run on this computer").

**Fix:** Also check `std::env::consts::ARCH`; offer nothing (or an arm64 build) when it is not x86_64. **Test:** `builds_for` for Linux on aarch64 is empty.

### - [ ] 691. A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:546`, `:539`-`:542`: `Movie::open` copies every sample into `Track::samples`, `finish()` builds two more vectors of picture times, and `sound_packets` boxes one closure per packet, none checked against free memory, on top of craft-media's own tables (up to 2^26 samples). The boxes alone need 1-4 GB before `ensure_room` (`:478`) runs.

**Fix:** Read times and key flags from the store's tables instead of copying, iterate packets by index without boxing, call `audio::ensure_room` before large copies. **Test:** By reading, plus a count of allocations for a file of N samples.

### - [ ] 692. A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:665` (`next_frame`) sets `errors = 0` on every Ok, including an Ok with no picture, so the 64-error stop never comes. `probe` (`video.rs:291`-`:294`, no cancel) then reads the whole track, and the over-90 s thumbnail path (`:384`-`:395`) reads from every key frame to the end. Example: a WebM of 100,000 VP9 frames all with show_frame=0.

**Fix:** Also stop after N packets (say 256) without a picture, and check `cancel` inside the loop. **Test:** A stand-in decoder that never yields a frame: `next_frame` gives up after N packets.

### - [ ] 693. Zero-length Theora packets count as key frames, so a seek can start on one (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:390`: a 0-byte Theora packet (a repeated frame) has prefix [0, 0] (craft-media `ogg/mod.rs:828`), so `p.prefix[0] & 0x40 == 0` marks it key; seek, `frame_at`, the play stream and the thumbnails then start a decoder there and the inter frames after it have no reference. Common in screencasts (runs of 0-byte packets).

**Fix:** `key: !video || (p.size > 0 && p.prefix[0] & 0x40 == 0)`. **Test:** A 0-byte packet is not a key frame.

### - [ ] 694. After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:764` (`OpenMovie`) keeps its cached movie whenever the path is the same, so the seeker keeps the old sample table: a shorter file gives no sharp frame, a longer one wrong pictures.

**Fix:** Key the cache on (path, length, modified time), or clear it when an import of that path starts. **Test:** A seeker asked for a path whose length changed reopens it.

### - [ ] 695. Convert Preview to Rec.709 before a video's sound has arrived loses the sound (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files (pre-existing))

`src/video.rs:228`: the colour dialog opens on Info (`app.rs:2607`) and its Convert restarts the import as frames-only (`extras.rs:1078`-`:1082`); `VideoQueue::start` cancels the running job, `drain` drops its events by job id (`:262`), and the frames-only job never decodes sound (`:493`). The session gets the picture but no Video sound file.

**Fix:** Let a frames-only re-decode run beside the import, or decode the sound in the new job when it hasn't arrived yet. **Test:** Start an import, restart it frames-only before its Audio event: the sound still arrives.

### - [ ] 696. Two conversions to the same output in one AudioCraft share one temporary name (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:233` (`partial_path`) carries only the process id. Closing the window during a run drops `c.run` (`:901`-`:911`) while the worker lives on; Convert in a reopened window can start a second worker on the same name, and the first one's cancel path deletes it (`:309`).

**Fix:** A per-run serial in the name (as the removed `mux_serial`), and refuse a new run while the old worker lives. **Test:** Two `partial_path` calls for one output differ.

### - [ ] 697. Export Video with Mix from a source or to a name its new muxer refuses fails only after the mix renders (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files; also part 6)

`src/video.rs:602`: `mux_audio_with` now copies only from MP4/MOV and writes only `EXPORT_EXTS` (mp4, mov, m4v; `:598`), but `export_video_range` checks neither before mixing on the UI thread (`extras.rs:1179`-`:1180`, #631), and `with_video_ext` (`extras.rs:1286`) still keeps .mkv, .webm, .avi, .wmv, .mpg names. Example: an imported .webm: freeze, save dialog, then "...this video is in another container". The comment there still speaks of the decoder.

**Fix:** Use `EXPORT_EXTS` in `with_video_ext`, and refuse a non-MP4/MOV source in `open_video_export` before the range dialog. **Test:** `with_video_ext("out.mkv", "mp4")` ends in an `EXPORT_EXTS` extension; `open_video_export` with a .mkv source returns Err.

### - [ ] 698. F4V videos, which AudioCraft can read, are sent to the converter (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:23`: `.f4v` is in `UNREADABLE_EXTS`, and `unreadable_quick` checks the extension first (`app.rs:2310`); F4V is ISO-BMFF with H.264/AAC, which `Movie::open` reads.

**Fix:** Drop `f4v` from `UNREADABLE_EXTS` (add it to `VIDEO_EXTS`), or trust the content over the extension. **Test:** `unreadable_quick("clip.f4v")` is false for an MP4-structured file.

### - [ ] 699. The converter re-encodes a picture AudioCraft already reads when only the sound needs converting (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:201` (`ffmpeg_args`) always passes `-c:v libx264` and `-pix_fmt yuv420p`, even for an H.264 or HEVC + DTS MKV: hours for a long 4K file, and 10-bit becomes 8-bit.

**Fix:** Carry "picture readable" in `Item` (`needs_converting` knows `m.video.is_some()`) and use `-c:v copy` then. **Test:** `ffmpeg_args` for an item with a readable picture contains `-c:v copy`.

### - [ ] 700. On Linux a file whose path isn't valid UTF-8 can't be converted (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:198`, `:248`: input and output go to FFmpeg as `to_string_lossy()` strings, so a Latin-1 name becomes U+FFFD and FFmpeg can't open it.

**Fix:** Build the arguments as `OsString`/`&Path`. **Test:** (Unix) `ffmpeg_args` for a non-UTF-8 path keeps its bytes.

### - [ ] 701. Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:605`: the export takes the first `TrackKind::Video` track, the preview the first one CraftLibs decodes (`Movie::video`); neither checks whether the track is enabled. Example: a disabled chapter-image track before the main H.264 track.

**Fix:** Copy the track the preview uses, skipping disabled tracks. **Test:** A two-video-track fixture exports the preview's track.

### - [ ] 711. The AVI/MPEG sound loop grows its channels without reserving, against FIXED #317's rule (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/movie.rs:476`: `ensure_room` checks 1x the sound, then each channel grows with `extend_from_slice` and no reserve, so Vec doubling needs 2-3x the checked memory during a reallocation and a multi-hour .mts or AVI can abort. The issue317 test was deleted.

**Fix:** `try_reserve_exact(cap)` per channel before the loop, refusing with the `ensure_room` message. **Test:** Decoding stand-in blocks into reserved channels keeps each buffer's pointer stable.

### - [ ] 724. An old preferences file loaded the lenient way loses its FFmpeg path (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup; also part 6)

`src/prefs.rs:741` (`parse_lenient`, used when the strict parse fails): `fits("video_decoder_exe", ..)` inserts the alias into a base that already holds `converter_ffmpeg`, which serde rejects as a duplicate field, so the path is dropped and reported bad. `converter_defaults_and_the_old_decoder_path` covers only the strict parse.

**Fix:** Rename `video_decoder_exe` to `converter_ffmpeg` before `fits`. **Test:** `parse_lenient(r#"{"video_decoder_exe":"C:/t/ffmpeg.exe","undo_steps":"x"}"#).0.converter_ffmpeg == "C:/t/ffmpeg.exe"`.

## Effects and plug-ins (9: 1 Medium, 8 Low)

### - [ ] 528. Automating a reverb's Decay or Pre-delay rebuilds it at every step, cutting its tail (Medium)

- **Status:** Fixed in part
- **Fixed:** 2026-12-09, commit `44676c6f`: Studio, Full and Surround Reverb size their pre-delay line for the longest pre-delay and decay at that rate, so a changed Decay or Pre-delay retunes and keeps the tail; still open: Notch Filter and DeHummer rebuild when their filter count changes, and `glides_when_automated` still tests only equal settings. Test: `tests_review::issue528_reverb_decay_and_predelay_glide`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue528_reverb_decay_and_predelay_glide` fails with it undone in a copy of main at `e197d021`; the rest is the Notch Filter and DeHummer part and `glides_when_automated`, in this item.
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Re-checked:** 2026-12-14, the `glides_when_automated` part still present (dsp.rs:784-786) (max review of 78cddadd..de21ae5e)

`src/fx2.rs:1015` (`StudioReverb::retune`) refuses when `pre_len` changes, and `pre_len` depends on predelay and decay (`farthest`, `:963`-`:979`), so a fresh, empty reverb is swapped in (Studio, Full and Surround Reverb). `glides_when_automated` (`src/dsp.rs:773`) tests two processors with the same settings and caches by name, so the menu gives no warning. Notch Filter and DeHummer do the same when the filter count changes. Example: Decay automated 0.6 to 0.9: the tail drops out at every new value.

**Fix:** size the pre-delay line for the largest decay and predelay so retune keeps it; let `glides_when_automated` test a changed setting. **Test:** retune of a reverb with a changed decay succeeds.

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [ ] 364. Rack effect windows copy the slot and take the engine lock every frame for every effect (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (rack.rs:974) (max review of 78cddadd..de21ae5e)

`src/rack.rs:913` calls `with_live_proc` for every effect shown, to find a meter's readings (item 130); it clones the slot (a Convolution Reverb's impulse response with it) and takes the engine's lock each frame, though only the Loudness Meter and Automatic Pitch Correction have readings.

**Fix:** call it only for effects that have readings. **Test:** a Convolution Reverb window: no lock taken per frame.

### - [ ] 365. The Effect dialog never clears the readings it shows (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Re-checked:** 2026-12-14, still present (dialogs.rs:1420) (max review of 78cddadd..de21ae5e)

`src/dialogs.rs:1372` sets `show_readings(...)` but, unlike `src/rack.rs:920`, never sets it back to None after drawing, so the thread-local keeps the last preview meter's readings after the dialog closes; a later effect drawn without setting them shows stale values.

**Fix:** call `crate::fx3::show_readings(None)` after the form. **Test:** after the dialog is drawn, no readings are left set.

### - [ ] 476. The EQ graph no longer labels 60, 80 and 90 Hz, even where they fit (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/equi.rs:182` (0.29.1): the old rule showed every label below 100 Hz (`|| fr < 100.0`); the new `wanted` closure (`matches!(m, 2 | 3 | 4 | 5 | 7)`) drops 60, 80 and 90 before `fit_labels` decides what fits. A wide Parametric EQ shows 20, 30, 40, 50, 70 only.

**Fix:** let `wanted` keep every multiple below 100 Hz (or all of them) and leave the choice to `fit_labels`. **Test:** a wide EQ graph shows 60 and 80 Hz.

### - [ ] 477. A guide name moved left of its line can run past the graph's left edge (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/fx_ui.rs:440` (0.29.1): when a marker's name would pass the right edge, it moves to `x - 3 - w` with no check against `r.left()`; on a narrow graph a long name ("Threshold") near the right edge runs into the panel at the left.

**Fix:** keep `left` within `r.left() + 2` and `r.right() - 2 - w` (with min/max, the bounds can cross). **Test:** a narrow graph's guide names stay inside the plot.

### - [ ] 531. Opening a plug-in's Generic Controls nudges its values and marks the session changed (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Re-checked:** 2026-12-14, still present (plugins.rs:721) (max review of 78cddadd..de21ae5e)

`src/plugins.rs:618`-`:626` (`params_ui`): every value goes through `to_normalized`/`from_normalized` (clamped, ln/exp for log tapers) and any difference above `f32::EPSILON` counts as an edit, which `rack_windows` turns into `rack_set` (touch and mix refresh). Example: a log-taper frequency at 1000 Hz becomes about 999.9999 and the session shows unsaved changes.

**Fix:** write back only when the widget changed (`r.changed()`), or compare normalized values. **Test:** drawing Generic Controls without input changes no value.

### - [ ] 705. An absurd Multiband Compressor makeup or Amplify gain silences every effect after it until playback stops (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))

`src/fx2.rs:383` (`Multiband::new`: `makeup: undb(makeup_db)` unbounded) and `src/dsp.rs:3784` (Amplify `undb(gain_db)`): `safe_value` (`dsp.rs:353`) limits no dB setting and #421 clamped only `Biquad::new`. `Chain::process` cleans NaN/inf only at the chain's ends (`:5197`-`:5199`), so the next filter's state turns NaN and stays so even after makeup returns to 0, until a stop or seek flushes it. Needs a session or preset with makeup about 1000 dB.

**Fix:** Limit dB settings in `safe_value` (say ±150 dB) for `makeup`, `gain_db` and other `*_db` fields. **Test:** A Multiband at makeup 1000 then a Parametric EQ gives finite output, and passes sound again once makeup is 0.

### - [ ] 706. A filter band with an absurd Q from a session rings for ever (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))

`src/dsp.rs:62` (`Biquad::new`) bounds Q only from below (`q.max(0.05)`) and `safe_value` has no rule for `q`. At Q about 1e7, `alpha` is below f32's step next to 1, so `a0` and `a2` round to 1.0 and a low-pass, high-pass, band-pass or notch band sits on the unit circle: #421's failure through Q.

**Fix:** Bound Q from above too (`fit(q, 0.05, <editor maximum>)` or a `q` rule in `safe_value`). **Test:** An impulse through `Biquad::new(LowPass, 48000, 1000, 1e7, 0)` decays below 1e-6 within a few seconds.

## Interface (19: 1 Medium, 18 Low)

### - [x] 538. On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) (Medium)

- **Status:** Fixed in part, see #613, #618
- **Fixed:** 2026-12-09, commit `44676c6f`: `clipboard_events_as_keys` rebuilds the key from the modifiers held: a Cut with only Shift is Shift+Delete (Ripple Delete), Shift+Insert and Ctrl+Insert stay paste and copy. Test: `tests_review::issue538_539_clipboard_events_keep_their_keys`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue538_539_clipboard_events_keep_their_keys` fails with it undone in a copy of main at `e197d021`; the rest is #613, #618.
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

egui-winit sends Shift+Delete as `Event::Cut` and swallows the key press (`vendor/crates/egui-winit/src/lib.rs:3131`-`:3145`, `:3765`); `clipboard_events_as_keys` (`src/layout.rs:162`) turns every Cut into Ctrl+X, so the keymap's Shift+Delete (ripple delete, `src/shortcuts.rs:56`) never fires. Ctrl+Insert and Shift+Insert also become Ctrl+C and Ctrl+V. Example: select clips in Multitrack and press Shift+Delete: they are cut and the gap stays.

**Fix:** turn off egui-winit's clipboard shortcuts (`set_clipboard_shortcuts(false)`) so the keys reach the keymap as plain presses, or rebuild the chord from the real key and modifiers. **Test:** Shift+Delete runs ripple delete.

### - [ ] 344. A grouped clip's trim drag that goes out and back leaves the group out of step (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/session.rs:1328` (`trim_group_start`, `trim_group_end`, #320's fix) run on every frame of the drag (`src/ui_multi.rs:4489`-`:4503`) and move each other clip by that frame's change of the dragged clip. When another clip stops at the edge of its own audio, later changes still apply from where it stopped. Example: clip A has 2 s of audio before its start, grouped clip B 1 s; drag A's left edge 2 s left (B stops after 1 s), then 2 s back: A is where it was, B is 1 s further in than before.

**Fix:** record each grouped clip's start or end when the drag begins and set it on every frame to that edge plus the dragged clip's whole change, kept within its own audio. **Test:** a trim out past a peer's limit and back leaves every clip of the group where it started.

### - [ ] 345. Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1342` (`open_midi`, #324): drops `MidiOut` and opens the same port again at once (`src/midi.rs:166`). The old output thread keeps its connection until every sender is gone (a `send_later` clone lives up to 400 ms), then sends the closing All Notes Off messages; on Windows an output port opens for one program at a time, so the new `connect` can fail. Example: MIDI Out "USB MIDI" chosen, MIDI In changed from None to Every input: the status says "USB MIDI could not be opened (another program may have it)".

**Fix:** give `MidiOut` a `Drop` that ends its thread and joins it (after the closing messages) before returning, and reopen only the device whose choice changed. **Test:** dropping a `MidiOut` returns only once its thread has ended (a stand-in connection shows it closed).

### - [ ] 430. Deleting a track from its header menu draws and hit-tests the rest of that frame against the wrong rows (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/ui_multi.rs:2923`: the row loop stops halfway, and `lane_rects`, `clip_rects` and `auto_rects` are only truncated, so the deleted row's rect stays at its old index and later tracks have none for that frame; a click or drop landing then goes to the wrong track.

**Fix:** after a removal, keep drawing the remaining rows (re-reading the count), or skip the clip and drop handling for the frame and repaint. **Test:** delete a track from its menu, then a drop in the same frame goes to the right track.

### - [ ] 431. The Media Browser reads folders on the interface thread and never retries a failed one (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/panels.rs:653`: `read_dir` and an `is_dir()` per entry run inside the draw (an offline share freezes the window until its timeout), and a failed read caches an empty list under `media_loaded` until the folder changes.

**Fix:** list the folder on a worker and show Loading...; on an error keep it unloaded or show the error with Retry. **Test:** a folder that fails to read is read again next time.

### - [ ] 446. A panel dragged from a one-panel float onto a later float lands in its default spot (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/dock.rs:1100`-`:1128` (`place_tab_drop`): `lay.remove(d.panel)` drops the emptied float and renumbers the rest, then `groups_mut(lay, Region::Over(i))` uses the old index, makes an empty float or points at the wrong one, the anchor isn't found and `lay.show(d.panel)` runs. Markers alone in float A dragged onto float B goes to the left column. Move Panel To takes the same path.

**Fix:** look the target float up by its id (or the anchor via `find_panel`) after the remove. **Test:** drag the only panel of float 0 onto float 1: it joins float 1.

### - [ ] 453. A docked Mixer panel's menu can't close, undock or move it (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/theme.rs:2782` (`panel_menu`) keys on the active tab's title, and the check meant for the centre Editor/Mixer tabs (`matches!(key, "Editor" | "Mixer")`) also matches the docked Mixer panel: its ≡ menu greys out Close, Undock, Float, Dock and Move Panel To and lists the Editor's view items.

**Fix:** give the centre tabs their own key or an `is_center` flag. **Test:** a docked Mixer's menu has the panel items.

### - [ ] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

### - [ ] 557. The pitch display and spectrogram can show another file's result (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The spectrogram's key holds the file id and audio version beside the data address (the pitch display's key was made the file and version with #621); the --screenshot check is not written.. Test: By reading
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:1430` (and part of the spectrogram key, `:1144`) keys the job by `Arc::as_ptr(&data)`; after a file is closed, another file's data can land at the same address and its old result is shown, with no new analysis until an edit.

**Fix:** key by file id and an edit counter, or by the `Arc` itself. **Test:** a new file at a reused address gets its own analysis.

### - [ ] 561. A free-space query that hangs stops the disk readout for the rest of the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/sysinfo.rs:258`: while a query is out, `self.disk` stays `Some`; if it never returns (a hung share), free space is never asked again and the status bar keeps an old value from another drive.

**Fix:** remember when and for which folder the query went out; after a timeout or a folder change, drop it and ask again. **Test:** a stand-in query that never answers is replaced after the timeout.

### - [ ] 565. A lasso drawn along 0 Hz on the linear scale adds no points (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:2009`: `pf.log2() - f.log2()` is `-inf - -inf = NaN` at 0 Hz, so the `> 2.0` test fails and the lasso collapses to a shape with no width.

**Fix:** compare screen positions (`axis.frac` or `y`) instead of log2 of frequencies. **Test:** a lasso along 0 Hz keeps its points.

### - [ ] 617. Internal and assistant copies overwrite the system clipboard with a note (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/app.rs:3211` and `:3220` (#539's fix) set `copied_note` inside `copy()`, which Copy to New (`src/filecmds.rs:1251`, `src/ui_wave.rs:2531`) and an assistant's `edit.copy`/`edit.cut` also call: text the person copied elsewhere is replaced by 'AudioCraft: audio copied'.

**Fix:** set the note only for Copy/Cut from the keyboard or the Edit menu. **Test:** Copy to New leaves the system clipboard unchanged.

### - [ ] 618. On Windows, rebuilt clipboard chords drop or replace modifiers (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/layout.rs:181`-`:186`: egui-winit sends any Shift+Delete as Cut (with Alt or Ctrl too), any Ctrl+Insert as Copy and Shift+Insert as Paste; `shift_only` ignores Alt, so Alt+Shift+Delete runs Ripple Delete and Ctrl+Shift+Delete becomes Ctrl+X, and custom bindings on these chords never fire.

**Fix:** rebuild with the full held modifiers and the real key, or turn off egui-winit's clipboard shortcuts. **Test:** a binding on Alt+Shift+Delete runs its own command.

### - [ ] 629. Generate Speech can add the wrong text as a file, or drop an Add (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/extras.rs:942`: while a job runs, a new request only overwrites `speech_then`, so the finishing job (the old text) is used for the newest button press; Preview stays enabled while busy. Example: Add text A, change to B and Preview while A runs: A is only previewed and nothing is added.

**Fix:** queue the new text and give each job its own action. **Test:** Add then Preview of another text adds the first and previews the second.

### - [ ] 631. Export Video with Mix freezes the window while it mixes the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Re-checked:** 2026-12-14, still present (extras.rs:1179-1180) (max review of 78cddadd..de21ae5e)

`src/extras.rs:1140` (`export_mix_audio_range`) runs `session::mixdown` over the whole range on the interface thread from `dialog_commit`; other mixdowns use a worker with progress (`src/app.rs:5535`). A 40-minute session with plug-ins freezes for minutes before the save dialog.

**Fix:** render through the mix job worker, or on the video export worker. **Test:** none (timing); the mix runs on a worker.

### - [ ] 632. With Spline Curves on, a long envelope slows every frame quadratically (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/keys.rs:646`: `spline` walks all keyframes with `curves::h_at` once per visible editable keyframe; with handles on every key it never stops early (5,000 keyframes: about 25 million calls per frame).

**Fix:** compute `spline` once per envelope before the loop. **Test:** none (performance).

### - [ ] 635. Properties' clip Start, Offset and Duration ignore groups and the source length (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/panels.rs:908`: Start moves only the selected clip, leaving its group behind; Duration and Offset take any time up to `TIME_MAX`, past the end of the source (a 600 s clip silent after 5 s).

**Fix:** apply Start as a group move and limit Offset and Duration to what the source holds at the clip's speed. **Test:** a typed Start moves the whole group.

### - [ ] 636. Export Video with Mix can replace an existing video without asking (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)
- **Re-checked:** 2026-12-14, still present (extras.rs:1200) (max review of 78cddadd..de21ae5e)

`src/extras.rs:1211`: when the typed name has no video extension, `with_video_ext` adds the source's after the save dialog, whose replace question was about another name; nothing checks the new name.

**Fix:** ask before writing when the adjusted path exists. **Test:** an existing final.mp4 is not replaced without a question.

### - [ ] 639. The Effects menu shows fixed shortcut text (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/menus.rs:315` ("Show Effects Rack", "Alt+0") and `:401` ("Auto Heal Selection", "Ctrl+U") show fixed text; elsewhere menus use `shortcuts::for_command`, so a rebound or other set shows the wrong keys.

**Fix:** use `crate::shortcuts::for_command(..)` for both. **Test:** after rebinding Auto Heal, the menu shows the new keys.

## Tests and startup (30: 3 Medium, 27 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #624
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read: `scripts/build-macos.sh`, which CI's macOS job runs, writes no `CFBundleDocumentTypes`. The open-files event handler stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### - [ ] 622. Several tests for fixed items pass without their fix (Medium)

- **Status:** Fixed in part
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): #390's and #493's tests allow edits (`mcp_level` 3) and assert the exact reason ("usable range", "whole number"); #372's starts 24 frames before a zero-length loop's end, where the tone is not at zero, and asserts silence after it rather than a held sample. The other tests named here are not changed yet.. Test: the three tests named
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present: the #369 test was rewritten and still can't fail (#714) (max review of 78cddadd..de21ae5e)

In `src/tests_review.rs`: #372 (`:4373`, never reaches the loop end), #369 (`:4333`, the old code gives the same peaks), #390 (`:4352`) and #493 (`:4569`, refused for permission at the default `mcp_level` 1), #550 (`:4884`, sets `pending_cmd` itself instead of clicking the menu), #447 (`:4707`, never checks what is saved), #448 (`:5052`, can't tell a cached value from a new measurement), #489 (`:5134`, tests the helper, not the callbacks), #556 (`:5156`, not the app's wiring), #481 (`:5248`, the stand-in has no instance), #528 (`:5145`, no audio run). #551's test covers only Copy To New, not Save Selection As; #401/#402's leaves out clip pans and a loud clip; #526 has no test. These items can't be verified as REVIEW.md defines it.

**Fix:** make each test reach the code it fixes (see each item's Test line), so it fails with the fix undone. **Test:** each test fails with its fix undone.

### - [ ] 642. Four decoder tests fail on Linux: their folders sit under the world-writable `/tmp`, which `trusted()` refuses (#376, #503) (Medium)

- **Status:** Fixed in part, see #679
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #679.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The four tests make their decoder folders with `ffmpeg::private_test_dir`: beside the test program, owner-only, on Unix (not under `/tmp`). Test: `issue642_test_decoder_folders_are_trusted`; the four tests run on Linux (WSL Fedora)
- **Found:** 2026-12-12, commit `614d5152` (GitHub Build and Review runs on main, Linux tests job; checked while verifying fixes)

`video::tests::decoder_is_found_in_a_configured_folder`, `video::tests::extra_decoder_folders_are_searched`, `tests_review::item195_export_finds_the_decoder_video_import_finds` and `tests_review::issue503_the_staging_folder_holds_no_installed_build` make their decoder folders under `std::env::temp_dir()`. On Linux that is `/tmp` (mode 1777), and `trusted_by` (`src/ffmpeg.rs:183`) refuses a path with any group- or world-writable folder above it. Since #376, `find` and `detect_decoder_in` check `trusted()` as well, so no decoder is found ("No video decoder was found...") and #503's test lists no build at all ("the real build is listed"). All four pass on Windows. The Linux tests job fails on every run, so the release job never runs.

**Fix:** make these tests' folders where every folder above is the person's own and not shared-writable (for example inside the target folder, made 0700), not in `/tmp`. **Test:** the four tests pass on Linux CI.

### - [ ] 338. A save test failed once in a parallel run (Low)

- **Status:** Open
- **Found:** 2026-12-08, branch `review/verify-older` (a `rebuild_check` run, which runs `cargo test` with several threads)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)
- **Note:** 2026-12-08: the test now says, when it fails, which files the folder holds, the status line and any message shown, so the next failure shows the path the save took; four full parallel runs in a row passed, so it could not be made to fail here.

`src/tests_app.rs:9616` (`a_source_that_cannot_be_put_in_place_fails_the_save`, Windows): it holds
the source WAV open sharing nothing, saves the session, and expects no session file. Once, in a
parallel run, the session file was there ("the session was not written" failed at `:9636`); the
next full parallel run and every one-thread run passed. Reading `save_session` and
`commit_session_save` did not show how the save could get past the held file: it is
synchronous, and moving the held WAV aside (`rename_retrying`) should fail every retry. Either
the save does take a path that does not move the WAV (a free name chosen because
`same_file`/`exists` could not read the held file), or another test touches the same folder or
state.

**Fix:** find the path the save took when it passes (log which source path it chose); make the
test hold the file the way the save looks at it, or make the save fail the same way every time.
**Test:** the test passes 20 parallel runs in a row.

### - [ ] 435. `--bench` takes the next option as its output name (Low)

- **Status:** Fixed in part, see #719
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #719.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `check_args` and `main` both take `--bench`'s file only through `optional_value` (not an option). Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file`
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/main.rs:292`: `check_args` (`:195`) treats a following word starting with `--` as another option, but `main` always takes the next word: `audiocraft --bench --demo` writes `--demo.md` and `--demo.tsv` into the current folder.

**Fix:** in `main`, take the next word only when it exists and doesn't start with "--", as `check_args` does. **Test:** the parse of `--bench --demo` gives no output name.

### - [ ] 440. Two relink race tests can pass without the race happening (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_rules.rs:828` (`an_older_import_never_overwrites_a_newer_relink`) and `:867` (`relink_belongs_to_its_session`) wait a fixed 50 frames of 5 ms and then check; on a loaded machine the stale import finishes later, so a regression where it overwrites the relink would not be caught.

**Fix:** wait until the stale import has finished before asserting. **Test:** the tests fail with the guard removed, also under load.

### - [ ] 464. Many tests still wait a fixed number of frames instead of WAIT_DEADLINE (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

Item 170 (fixed) left these: imports waited 200 frames with no sleep (`src/tests_app.rs:284`, `:336`, `:442`, `:473`, `:590`), relink searches 200 x 5 ms (`:3423`, `:3433`), background save 3000 x 2 ms (`:3150`), export 2000 x 2 ms (`:3188`, `:3210`), MCP holds 400 x 5 ms (`:5089`, `:5100`, `:5162`, `:5181`, `:5304`, `:9081`). On a loaded machine an import takes longer than 200 fast frames and the test fails at random.

**Fix:** use `wait_for` or a loop timed by `WAIT_DEADLINE` wherever a worker is awaited. **Test:** none (test hygiene); a slowed import still passes.

### - [ ] 465. The "request while Preferences is open" check passes when the Allow button never appears (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_app.rs:4650`: `if let Some(r) = find_named(..)` skips the press, and only `seen.is_empty()` is asserted, so the confirm window not drawing over Preferences goes unnoticed; the hover loop at `:4599` is the same.

**Fix:** `.expect` the button and assert `allow_all` or the pending state afterwards. **Test:** hiding the confirm window fails the test.

### - [ ] 466. Test folders named only by process id are still left behind on a failure (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present, with new pid-only folders: `ac-unreadable-`, `audiocraft-lossy-export-`, `audiocraft-video-window-`, `ac-conv-`, `ac-video-`, `ac-private-tests` (max review of 78cddadd..de21ae5e)

Item 172 (fixed) is only partly done: `tests_rules::temp` (`src/tests_rules.rs:11`), `tests_review::temp` (`:9`) and dozens of folders in tests.rs and tests_app.rs (e.g. `src/tests.rs:537`, `:2200`; `src/tests_app.rs:260`, `:3128`, `:5665`) are removed only by a line at the end, and `sweep_old_test_folders` (`src/prefs.rs:644`) doesn't know prefixes such as `ac-rules-`, `ac_save_bg_`, `audiocraft-item98-`, `ac-sesx-`: every failing run leaves its folder in %TEMP%.

**Fix:** use `tests::TestDir` there, or add the prefixes to the sweep. **Test:** a panicking test leaves no folder.

### - [ ] 467. EnvGuard is unsafe in the parallel runs the project itself makes (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (a new EnvGuard use in the issue472 test) (max review of 78cddadd..de21ae5e)

`src/tests_app.rs:626`: `EnvGuard` relies on one thread ("SAFETY: the tests run on one thread"), but rebuild_check runs `cargo test` with several (see #338); `PATH=""` from `dropping_a_video_without_decoder_is_refused_cleanly` is then seen by tests starting processes, and `set_var` beside `var_os` in other threads is undefined behaviour.

**Fix:** hold a global Mutex for the guard's lifetime and take it in tests that read PATH or start processes, or run such tests serially. **Test:** none (test hygiene).

### - [ ] 468. item129 leaves VST3 host state changed and depends on test order (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:3455` (`item129_first_vst3_use_scans_nothing`): `set_search_paths` stays pointing at a deleted TestDir, the remembered stand-in stays findable, a panic before `register_folders(&[])` leaves user folders set, and its `!is_scanned()` and `scan_count() == before + 1` depend on no earlier test having scanned.

**Fix:** save and restore search paths, user folders and remembered descriptors in a drop guard; compare scan counts only from this test's work. **Test:** none (test hygiene).

### - [ ] 469. item303's lock test has about 20 ms of margin (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:1815` (`item303_a_short_hold_still_renders_the_block`): the other thread holds the lock 50 ms plus scheduling delay while `lock_within` gives up at `block_wait` (asserted only >= 70 ms); a holder woken late on a busy runner fails it without a bug.

**Fix:** hold a small fraction of the limit (e.g. a quarter), or check the lock is had once the holder releases. **Test:** none (test timing).

### - [ ] 470. p2_write_guards_find_a_file_another_program_replaced can pass without a kept identity (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_rules.rs:270`: when `refresh_disk_identity` keeps nothing, `kept` is None and `assert_ne!(file_id(&p), kept)` passes trivially, so item 289's replaced-file case goes untested.

**Fix:** `.expect` the kept identity before the rename. **Test:** a `refresh_disk_identity` that stores nothing fails the test.

### - [ ] 471. item107's test never runs Save Selection As (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:175` (`item107_save_selection_never_writes_over_an_open_file`) only calls `file_at`, already covered by `p2_finds_the_open_file_by_identity`; removing the check from Save Selection As leaves it green.

**Fix:** drive `save_selection_as` through the save-path hook with the open file's path and assert the refusal and the file unchanged. **Test:** removing the check fails the test.

### - [ ] 480. The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:4225` (`clip_header_texts_never_overlap`, 0.29.1): at views (0, 60) and (0, 400) it only checks that the texts it found don't overlap, so a header that draws nothing passes; the positive checks run only for the narrowest view and depend on the demo's first clip. `effect_windows_have_no_overlapping_text` (`:4194`) leaves a `println!("OVERLAPS ...")` in.

**Fix:** assert the name (whole or cut) is drawn in every view, working out what fits from the clip's width on screen; remove the println. **Test:** a header that draws no name when zoomed out fails the test.

### - [ ] 585. The installer test claiming list lines can't reach outside the folder never checks it (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`installer/src/main.rs:700` (`uninstalling_removes_only_what_was_installed`) lists `../outside.txt` but never creates it or checks it afterwards; it also uses a temp folder named only by process id (item 466).

**Fix:** create the sibling `outside.txt` first and assert it still exists. **Test:** an `inside()` that lets `..` through fails the test.

### - [ ] 623. New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:5229` (#352) waits `Duration::from_secs(10)` with 2 ms sleeps instead of `WAIT_DEADLINE`, and drains the process-wide `dsp::take_built` queue, dropping other chains' answers (unsafe in parallel runs, #467). `:4386` (#343) sets a live key and saves set 'Mine' to the test preferences with no drop guard, so a failed assertion leaves them for later tests. The #353 test's comment (`:4921`) says the relink is an undo step though it checks that none is added.

**Fix:** use `WAIT_DEADLINE` and take only this chain's answers; restore keys and preferences in a Drop guard; fix the comment. **Test:** none (test hygiene).

### - [ ] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 645. The full test run is near the 120 s limit and sometimes past it (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-13, 0.36.1: a profile of the test frames (timers around `App::ui`'s parts) found the cost in open tool windows, not in the editors: craft's window ran a window's whole contents up to three times a frame (two measuring runs), the Help list laid out all of its ~400 rows, and the converter looked for FFmpeg on disk twice a frame. Now a measuring run answers with the last real run's size (`cw::tool_window_with`), the Help list draws only the rows in view (`show_rows`), and the converter looks on disk once a second or after a change. An idle frame with Help, the Console and the converter open went from 17 to 6 ms; back to back on one machine, `every_command_on_odd_audio` went from 34-37 s to 24-29 s and `every_command_with_a_file_open` from 7-10 s to 5-6 s. The suite took 107 s afterwards: still near the limit when the machine is busy. Test: none (timings, measured)
- **Note:** 2026-12-16 00:41 UTC: the suite reached 127 s with 935 tests. The test harness's `settle()` ("close whatever the last command opened") now also closes Help, the Console, the analysis windows, the converter, Relink Media and the Track EQ, which later commands drew again: 96 s.
- **Found:** 2026-12-13, 0.36.0 (timing the suite with `--report-time`)

Five runs of the same suite on 2026-12-13 took 104 to 123 s with `--test-threads=1` (AGENTS.md: kill a run past 120 s). The "every command" tests take about 42 s of it: `every_command_on_odd_audio` 23 s (5 odd files x about 400 commands x 3 drawn frames of about 4 ms at 1600 x 1000), `every_command_with_a_file_open`, `..._in_a_multitrack_session` and `..._with_nothing_open` about 4.8 s each, `clicking_everywhere_never_panics` 5.4 s. Cutting their frames or files would weaken them.

**Fix:** find what a test frame spends 4 ms on (a profile of `Harness::frames`), and make that cheaper in the app; or run the odd files on separate harnesses at once if the app's globals allow it. **Test:** the suite's time, measured.

### - [ ] 655. Running the tests empties the developer's real media cache (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/peakcache.rs:18`, `src/tests_app.rs:5924`-`:5931`: under `cfg(test)` `prefs::temp_dir()` is the system temp folder, so `cache_dir()` is the real `%TEMP%\AudioCraft Media Cache`; `peak_files_are_cached_and_pruned` writes there and calls `prune(0)`, deleting every `.crftpeak`; a failed assert also skips its prefs restore.

**Fix:** A `cfg(test)` cache folder of its own; restore prefs with a guard that runs on panic. **Test:** Under `cfg(test)`, `cache_dir()` is not under the real temp cache folder.

### - [ ] 665. #530's playback half has no test (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/session.rs:1818` (`fade_table`): the test named for #530 (`clip_preferences_shape_fades_and_overlaps`) checks only `curves::fade_gain` (drawing); putting `true` back here passes every test.

**Fix:** Add the test below. **Test:** With `clip_fade_points_smooth` off, `fade_at(&fade_table(&[(0.5, 0.2)], &[]), 0.25, false)` is about 0.1 (prefs restored after).

### - [x] 679. #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-16, 0.36.5: `private_test_dir` makes its folder in the first place whose every folder up to the root passes `trusted`'s rules (beside the test program, then `XDG_RUNTIME_DIR`, then `~/.cache`) and changes the permissions only of the two folders it makes and names, never of the place they are in; `issue642_test_decoder_folders_are_trusted` sets its stand-in to 0700. Test: the two tests under `umask 002` on Linux (not run here: Windows; the Linux build of the tests type-checks)
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:132` (`private_test_dir`) makes only its own two folders 0700, but `trusted()` also refuses a group-writable folder above them or a group-writable file. Under umask 002 (stock Fedora and Ubuntu desktops) cargo's folders are 0775 and the stand-in 0664, so `issue642_test_decoder_folders_are_trusted` and `item194_a_world_writable_decoders_folder_lists_nothing` fail. `:123`: when `current_exe()` fails, the fallback chmods the temp folder itself to 0700 (run as root without /proc, `/tmp` loses its sticky bit).

**Fix:** Pick a folder whose every ancestor passes (check with `trusted_by`, else skip with a note), chmod the stand-in, and never chmod a folder the helper didn't create. **Test:** Run both tests under `umask 002` on Linux.

### - [ ] 682. Moving the program-search tests dropped two checks (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/programs.rs:95`: the Homebrew test no longer checks `/opt/homebrew/bin` and `/usr/local/bin` when a PATH is given; the removed per-OS URL check (`each_system_is_offered_only_builds_that_run_on_it`) has no counterpart in `every_build_is_pinned_over_https` (`converter.rs:1252`). Dropping `/usr/local/bin` or swapping `builds_for`'s entries passes every test.

**Fix:** Restore both checks, the second against `builds_for`. **Test:** The restored assertions.

### - [ ] 712. item36's rewrite can't fail: its source fails before the partial file is made (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:1085`: the "not a video" source fails at `isobmff::open` (`video.rs:601`-`:604`), before the partial file is opened (`:634`), so "old file unchanged, no partial" holds for any write path. The error (`:729`), empty-result (`:734`) and failed-rename (`:738`) clean-ups have no test (undoes #312). Removing `remove_file(&partial)` from the Err arm stays green.

**Fix:** Use the h264-aac.mp4 fixture as source, with `out` an existing non-empty folder so the rename fails, or a copy with its mdat cut. **Test:** As in the fix.

### - [ ] 713. item194's rewrite tests its own closure, not `converter::downloaded` (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:2723` tests `exe_below(&d, 3).filter(trusted)`; nothing non-ignored calls `downloaded()` (`converter.rs:390`) or `current_ffmpeg()`. Removing `.filter(trusted)` from `downloaded` stays green.

**Fix:** Give the search a root parameter (`downloaded_in(root, b)`) or use the `cfg(test)` install root of #702, and call the real function. **Test:** Item194 fails with the filter removed.

### - [ ] 714. issue369's rewrite can't fail for the errors it names (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:4126`: `Peaks::range` returns raw samples when `!fits(d)` (`audio.rs:558`), equal to the brute force, so a wrong parts build passes; the 977-frame sawtooth puts the extremes in every bucket; it is mono (stride unchecked); the thread bound #369 fixed is not checked. #622's #369 part remains.

**Fix:** A stereo ramp with spikes in every part; containment for unaligned ranges, exactness for aligned ones; assert the overview is used. **Test:** Misaligned part starts make it fail.

### - [ ] 719. `--bench -V` takes the flag as the output name, and #435's test can't catch a revert (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/main.rs:244` (`optional_value`) refuses only words starting with `--`, so `--bench -V` writes -V.md/-V.tsv instead of printing the version. `:672`: the test calls only `optional_value` and `check_args`, but the bug lived in main's loop (`:331`); reverting it to `args.next()` stays green.

**Fix:** Refuse any word starting with `-`; move main's option loop into a pure `parse_args` and test that. **Test:** `optional_value(Some("-V"))` is None; `parse_args(["--bench", "--demo"])` keeps `--demo` a flag.

### - [ ] 721. item56's huge-level-count case passes on the header checksum, not on the count (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:2487`: bytes 88-95 hold a checksum of bytes 0-87, so patching 68..72 is refused before the count is compared; removing craft's count check stays green.

**Fix:** Recompute the header checksum after patching. **Test:** The case fails with the count check removed.

### - [ ] 722. issue546's "the file counts as changed" assert can never fail (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:7696`: the file is added with path None, and `add_file` sets `saved_pos` to None for it (`app.rs:539`), so `saved_pos != Some(hist_pos)` always holds.

**Fix:** Give the file a path, or assert that `saved_pos` changes across the import. **Test:** An Import Markers that doesn't mark the file changed fails it.

### - [ ] 723. issue478's check sits inside `if let Some(..)`, so a `fit_end` that always returns None passes (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:7838`: the #441/#463 pattern.

**Fix:** Expect Some at the wide widths. **Test:** `fit_end` returning None fails it.

## Build and release (5: 5 Low)

### - [ ] 444. The packaging check doesn't look at the Python build scripts (Low)

- **Status:** Fixed in part, see #717
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #717.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The check scans `scripts/*.py` as well as `scripts/*.sh`. Test: `python scripts/check-build-files.py` prints OK
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`scripts/check-build-files.py:193` scans only `scripts/*.sh`; `build-windows-installer.py` and `build-linux-cross.py` read `docs/COMMANDS.md`, `packaging/linux/*.sh` and `vendor/ffmpeg`, so a folder only they need is never flagged (AGENTS.md: such folders go into build-files.txt).

**Fix:** include `scripts/*.py` in the scan. **Test:** a folder read only by a .py script and missing from build-files.txt makes the check fail.

### - [ ] 715. An update leaves the folders of removed files behind (empty vendor\ffmpeg) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`installer/src/main.rs:404`: stale files are removed but not the folders they leave empty. 0.33 dropped `vendor/ffmpeg/*` from the payload, so an update from 0.32 leaves empty `vendor\ffmpeg\bin`, `vendor\ffmpeg` and `vendor`, which uninstall doesn't remove either (only parents of files in the new manifest).

**Fix:** After removing stale files, remove the folders they left empty (the loop of `remove_installed`). **Test:** An update with an old manifest listing `vendor/ffmpeg/bin/ffmpeg.exe` leaves no vendor folder.

### - [ ] 717. check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`scripts/check-build-files.py:126`: the regex sees only whole `/` paths under packaging|docs|vendor|tests, so #444's own cases (`build-linux-cross.py:124`, `:132` `os.path.join(APP, "docs", ...)`, `build-windows-installer.py:64`-`:68` `APP / "docs" / ...`) can't match; the Rust scan (`:117`) misses `root.join("tools/appimage/...")`.

**Fix:** Collect quoted-part chains after APP/ROOT and widen the prefixes. **Test:** A scratch script with `APP / "notlisted" / "f"` makes the check exit 1.

### - [ ] 718. check-build-files.py calls a folder unlisted when an entry's base is the folder itself (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`scripts/check-build-files.py:101`: the new folder branch of `is_listed` counts a folder only when an entry's base lies strictly below it, so `is_listed("tests/golden")` is False and the comment's own example would be reported. No such read today (#582's fix).

**Fix:** Treat a folder as listed when a glob entry's base equals it. **Test:** `is_listed("tests/golden")` is True.

### - [ ] 726. The packaging scripts still write packages into the project's dist/ folder (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))

`scripts/build-linux-cross.py:32`, `scripts/build-windows-installer.py:27`: CLAUDE.md says only `target/` may hold build output in the project folder and other builds go to `../AudioCraft-build/`; build-files.txt calls dist/ build output. Whether a finished package counts is a reading of the rule.

**Fix:** Write packages under target/ or ../AudioCraft-build/, and update the CI upload paths. **Test:** None (a read of the scripts).

## CI (2: 2 Low)

### - [ ] 583. The cut fix list points to an artifact that holds the same cut list (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/review-report.py:141`: "full list in the run's review-report artifact", but the artifact is the same cut `review-report.md`; later lint kinds still add their `### code` headings after the cut (`:129`), leaving empty sections.

**Fix:** write the full list to a second file uploaded as the artifact, and add a heading only when an item under it fits. **Test:** none (CI).

### - [ ] 589. The test suite runs only on Linux in CI, while most users install the Windows build (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/workflows/build.yml:174`: a release is published once the Linux tests pass; Windows-only code (`cfg(windows)` paths, the installer's quoting) is never tested in CI.

**Fix:** add a windows-latest `cargo test --offline --locked -- --test-threads=1` that the release needs. **Test:** none (CI).

## Code quality (6: 6 Low)

### - [ ] 479. Every clip header with a long name lays its name out several times each frame (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/ui_multi.rs:842` (`fit_end`, 0.29.1) searches by halving and builds a String and a galley at each step, for every visible clip whose name doesn't fit, on every repaint (about log2(length)+2 layouts per clip). egui caches galleys, so the cost is hashing and allocation, but a zoomed-out session with hundreds of clips pays it each frame (REVIEW.md part 6: slow work every frame).

**Fix:** remember the shortened name per clip keyed by (name, width rounded) in `ui.data`. **Test:** none (performance).

### - [ ] 666. New functions took other functions' doc comments (curve_editor, migrate) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine; also part 5)

`src/dsp.rs:6693`-`:6706`: `move_curve_point` was inserted between `curve_editor`'s doc comment and its body (#529's commit `1812b8a8`), so the helper carries the editor's doc and `curve_editor` has none. `src/craftfx.rs:17`-`:22`: `migrate`'s comment sits on the test-only `OLD_IDS`. The slip #357 fixed elsewhere.

**Fix:** Move `move_curve_point` and `OLD_IDS`, with their own comments, above the old comments. **Test:** None (a read).

### - [ ] 676. Doc comments in ffmpeg.rs describe the wrong function or removed code (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:240`: `private_root` carries two doc comments (the first belongs to `private_dir`, `:256`, which has none). `:293`: `fetch_args` says "a minute to connect" but passes `--connect-timeout 20`. `:376`: `swap_in` points at `builds_in`, which is gone. `:53`: `trusted` mentions an "own folder" exemption (`trusted_own`) that is gone.

**Fix:** Move and reword the four comments. **Test:** None (a read).

### - [ ] 708. `__shut` in `rack_windows` is never set any more (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects)

`src/rack.rs:902`, `:998`: moving the window onto `cw::tool_window` dropped `window_header`, the only line that set it; `if __shut { open = false; }` is dead. Closing works through `tool_window`'s `open`.

**Fix:** Delete the variable and the check. **Test:** None.

### - [ ] 720. `--help` says --probe-plugin is used by the plug-in scan (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/main.rs:123`: nothing starts it; `probe.rs:1`-`:4` describes a manual diagnostic.

**Fix:** Reword the help line. **Test:** None (a read).

### - [ ] 725. `#[cfg(test)]` is written twice on `mod tests;` (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/main.rs:66`: left by removing `mod buildcopy;`; clippy's `duplicated_attributes` will list it.

**Fix:** Delete one line. **Test:** None.

## Checks on real hardware and software (7: 7 Low)

### - [ ] 327. A plug-in window reconnecting during playback, with real VST3s (Low)

- **Status:** Open
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Each plug-in window reconnects to the copy that plays (`plugdock::plug_reattach`). It can't be tried here (tests never load real plug-ins), so it needs a check with your own VST3s during playback.

### - [ ] 328. A hosted plug-in heard through the real sound device (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: a hosted plug-in (Replika) heard through the real sound device.

### - [ ] 329. Docked VST3 / CLAP editors drawing and taking the mouse (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.

### - [ ] 330. A multichannel interface (8 or more channels) on Windows (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code. Windows' shared mode offers only the device's mix format (checked: every device here lists 2 channels), so such an interface shows its channels only if Windows' speaker setup gives the device that many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would need the ASIO SDK (Steinberg's licence) and is not built in.

### - [ ] 331. A real AI assistant connecting over MCP (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and tests: a real AI assistant connecting over MCP.

### - [ ] 332. The Linux build on a real Linux desktop (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and CI: the Linux build run on a Linux desktop.

### - [ ] 339. A MIDI keyboard and a MIDI synth with the MIDI In / Out lights (Low)

- **Status:** Open
- **Found:** 2026-12-08, branch `review/verify-older` (#324's MIDI support; tests never open a MIDI device)

Choose a MIDI keyboard as MIDI In and a synth (or a loopback port) as MIDI Out in Edit >
Preferences > Audio Hardware: the status bar's MIDI In light flashes while keys are played and
the message count in its tooltip grows; Edit > MIDI > Send Test Note to MIDI Out plays a middle C
on the synth and flashes MIDI Out; Rescan MIDI Devices finds a device plugged in after the start;
on Windows, another program using the same port shows it as "could not be opened". On macOS
(CoreMIDI) and Linux (ALSA) too.
