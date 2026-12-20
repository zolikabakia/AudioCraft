# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-20: 140 open issues** (0 High, 34 Medium, 106 Low; 70 open, 50 fixed in part, 20 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 352 | Audio engine | Medium | Live automation of effects that hold lists still copies them on the audio thread | Fixed in part | 2026-12-08 | 2026-12-09 |
| 483 | Audio engine | Low | On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end | Open | 2026-12-09 |  |
| 593 | Audio engine | Low | A lost rebuild answer can freeze a list effect's automation (to confirm) | Open | 2026-12-09 |  |
| 653 | Audio engine | Low | The peak cache can pair an old waveform with a file rewritten while it was opening | Open | 2026-12-14 |  |
| 660 | Audio engine | Low | After an edit, files up to about three minutes rebuild their overview on one thread on the window thread | Open | 2026-12-14 |  |
| 663 | Audio engine | Low | An infinite sample vanishes from the zoomed-out waveform (unconfirmed) | Open | 2026-12-14 |  |
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 651 | Audio engine | Medium | A file with more than 256 channels gets no overview, and every repaint reads every sample | Fixed | 2026-12-14 | 2026-12-15 |
| 346 | Security and network | Low | If the window can't open, files handed over during startup are lost and the record stays | Open | 2026-12-08 |  |
| 379 | Security and network | Low | A hand-over can drop some of its files without a word | Open | 2026-12-08 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 381 | Security and network | Low | `instance.json` can name a listener that never answers | Open | 2026-12-08 |  |
| 382 | Security and network | Low | A connection thread that panics never gives back its slot | Open | 2026-12-08 |  |
| 506 | Security and network | Low | A file double-clicked while AudioCraft closes can be lost | Open | 2026-12-09 |  |
| 508 | Security and network | Low | instance.json (token and proof) can be written outside the private folder | Open | 2026-12-09 |  |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Open | 2026-12-09 |  |
| 515 | Security and network | Low | Locate... in Relink Media touches a network path from the session | Open | 2026-12-09 |  |
| 674 | Security and network | Low | On Unix, curl, tar and xdg-open come from the first PATH folder that has them, with no trust check | Fixed | 2026-12-14 | 2026-12-17 |
| 675 | Security and network | Low | A program that answers one byte at a time can hold a new start for minutes (the rest of #354) | Open | 2026-12-14 |  |
| 677 | Security and network | Low | The download's size cap doesn't stop a stream without a length on curl before 8.4 | Open | 2026-12-14 |  |
| 672 | Security and network | Medium | The one-hour download cap makes the Windows FFmpeg impossible to download on a slow line | Fixed | 2026-12-14 | 2026-12-15 |
| 510 | Security and network | Low | A decoder probed for its version can fill memory | Fixed in part | 2026-12-09 | 2026-12-13 |
| 511 | Security and network | Low | Cancel doesn't stop a decoder download while it unpacks | Fixed in part | 2026-12-09 | 2026-12-17 |
| 391 | MCP | Low | get_changes misses edits once a file's history is full | Fixed in part | 2026-12-08 | 2026-12-12 |
| 596 | MCP | Low | `clip: null` and `to_track: null` are now refused | Fixed in part | 2026-12-09 | 2026-12-17 |
| 735 | MCP | Low | Three MCP tools still refuse or ignore `clip: null` (the rest of #596) | Fixed in part | 2026-12-18 | 2026-12-18 |
| 397 | MCP | Low | The MCP server accepts `Origin: null` | Fixed in part | 2026-12-08 | 2026-12-12 |
| 501 | MCP | Low | set_automation and set_curve mark the session changed when nothing changed | Fixed in part | 2026-12-09 | 2026-12-12 |
| 740 | MCP | Low | No test covers #735's `show_lane` change or a null clip on the File rack (the rest of #735) | Open | 2026-12-20 |  |
| 369 | Files: open, import, export | Medium | Building waveform peaks for a long file can start hundreds of threads and crash | Fixed in part | 2026-12-08 | 2026-12-09 |
| 412 | Files: open, import, export | Low | Revert to Saved keeps the old sample type and markers, and decodes on the interface thread | Fixed in part | 2026-12-08 | 2026-12-12 |
| 491 | Files: open, import, export | Low | Converting to a much lower sample rate aliases | Open | 2026-12-09 |  |
| 522 | Files: open, import, export | Medium | A session with millions of keyframes runs AudioCraft out of memory when opened | Fixed in part | 2026-12-09 | 2026-12-09 |
| 599 | Files: open, import, export | Medium | Opening a session cuts automation past 20,000 keyframes | Fixed in part | 2026-12-09 | 2026-12-10 |
| 649 | Files: open, import, export | Medium | M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look | Open | 2026-12-14 |  |
| 659 | Files: open, import, export | Low | The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) | Open | 2026-12-14 |  |
| 691 | Files: open, import, export | Low | A file declaring tens of millions of samples can make AudioCraft abort on allocation (unconfirmed) | Open | 2026-12-14 |  |
| 692 | Files: open, import, export | Low | A video whose packets decode without ever giving a picture keeps its import busy a very long time (unconfirmed) | Open | 2026-12-14 |  |
| 694 | Files: open, import, export | Low | After a video is re-rendered in place and imported again, the stopped-playhead frame uses the old index (unconfirmed) | Open | 2026-12-14 |  |
| 695 | Files: open, import, export | Low | Convert Preview to Rec.709 before a video's sound has arrived loses the sound | Open | 2026-12-14 |  |
| 701 | Files: open, import, export | Low | Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) | Open | 2026-12-14 |  |
| 700 | Files: open, import, export | Low | On Linux a file whose path isn't valid UTF-8 can't be converted | Fixed in part | 2026-12-14 | 2026-12-17 |
| 736 | Files: open, import, export | Low | A converted file's new name loses the bytes of a non-UTF-8 source name (the rest of #700) | Fixed | 2026-12-18 | 2026-12-18 |
| 648 | Files: open, import, export | Medium | Saving a large AIFF needs two to four times its size in memory and can abort AudioCraft | Fixed | 2026-12-14 | 2026-12-16 |
| 650 | Files: open, import, export | Medium | MP3 and AAC exports at rates the Export dialog offers fail, and only after the whole render | Fixed | 2026-12-14 | 2026-12-15 |
| 652 | Files: open, import, export | Medium | Saving to a .aac path writes an MP4 container under the .aac name | Fixed | 2026-12-14 | 2026-12-15 |
| 669 | Files: open, import, export | Medium | Each unreadable file opened starts FFmpeg on the window thread, even with the converter already open | Fixed | 2026-12-14 | 2026-12-15 |
| 670 | Files: open, import, export | Medium | The `-encoders` call that starts a conversion has no time limit, output cap or Cancel | Fixed | 2026-12-14 | 2026-12-15 |
| 671 | Files: open, import, export | Medium | The converter window looks up FFmpeg on the window thread every second, back to back when the lookup is slow | Fixed | 2026-12-14 | 2026-12-15 |
| 684 | Files: open, import, export | Medium | A portrait phone video exported with the mix comes out sideways or upside down | Fixed | 2026-12-14 | 2026-12-16 |
| 685 | Files: open, import, export | Medium | A crafted MP4 edit list overflows the time arithmetic and panics the everyday (dev) build | Fixed | 2026-12-14 | 2026-12-15 |
| 687 | Files: open, import, export | Medium | Add Files or Add Folder in Convert Unsupported Files freezes AudioCraft, possibly for minutes | Fixed | 2026-12-14 | 2026-12-15 |
| 689 | Files: open, import, export | Medium | A video whose sound runs far past its claimed length fills memory again (#406 is back) | Fixed in part | 2026-12-14 | 2026-12-15 |
| 709 | Files: open, import, export | Medium | A video's sound rate is no longer bounded, and its padding can abort AudioCraft (FIXED #230 is back) | Fixed | 2026-12-14 | 2026-12-15 |
| 727 | Files: open, import, export | Medium | Mixing 5.1 or 7.1 down to stereo keeps only channels 1 and 2 | Fixed | 2026-12-15 | 2026-12-15 |
| 373 | Files: open, import, export | Low | Cached peaks ignore the "clip float files on open" setting | Fixed in part | 2026-12-08 | 2026-12-12 |
| 409 | Files: open, import, export | Low | A video export can write over the source video it is reading | Fixed in part | 2026-12-08 | 2026-12-12 |
| 516 | Files: open, import, export | Low | Relinking two missing files with the same name links both to one disk file | Fixed in part | 2026-12-09 | 2026-12-12 |
| 604 | Files: open, import, export | Low | Close Unused Media keeps files that undo steps use without saying so | Fixed in part | 2026-12-09 | 2026-12-12 |
| 678 | Files: open, import, export | Low | FFmpeg's error output is read without a cap or deadline, and lost on one non-UTF-8 byte | Fixed in part | 2026-12-14 | 2026-12-16 |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 696 | Files: open, import, export | Low | Two conversions to the same output in one AudioCraft share one temporary name (unconfirmed) | Fixed in part | 2026-12-14 | 2026-12-17 |
| 699 | Files: open, import, export | Low | The converter re-encodes a picture AudioCraft already reads when only the sound needs converting | Fixed in part | 2026-12-14 | 2026-12-17 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 364 | Effects and plug-ins | Low | Rack effect windows copy the slot and take the engine lock every frame for every effect | Open | 2026-12-08 |  |
| 528 | Effects and plug-ins | Medium | Automating a reverb's Decay or Pre-delay rebuilds it at every step, cutting its tail | Fixed in part | 2026-12-09 | 2026-12-09 |
| 703 | Effects and plug-ins | Medium | A CraftLibs effect's Rack Effect window offers the native effect of the same name as its (Default), and its presets | Fixed in part | 2026-12-14 | 2026-12-16 |
| 707 | Effects and plug-ins | Medium | After an effect is dragged to another slot, its open Rack Effect window edits whatever moved into the old slot | Fixed | 2026-12-14 | 2026-12-15 |
| 424 | Effects and plug-ins | Low | Vocal Tract's glottal phase runs away at very high pitch | Fixed in part | 2026-12-08 | 2026-12-13 |
| 529 | Effects and plug-ins | Low | In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead | Fixed in part | 2026-12-09 | 2026-12-13 |
| 532 | Effects and plug-ins | Low | After reordering or removing a rack slot, the multi-pick points at other effects | Fixed in part | 2026-12-09 | 2026-12-13 |
| 533 | Effects and plug-ins | Low | A new preset can get the name of an existing one | Fixed in part | 2026-12-09 | 2026-12-13 |
| 536 | Effects and plug-ins | Low | Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change | Fixed in part | 2026-12-09 | 2026-12-13 |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 430 | Interface | Low | Deleting a track from its header menu draws and hit-tests the rest of that frame against the wrong rows | Open | 2026-12-08 |  |
| 431 | Interface | Low | The Media Browser reads folders on the interface thread and never retries a failed one | Open | 2026-12-08 |  |
| 446 | Interface | Low | A panel dragged from a one-panel float onto a later float lands in its default spot | Open | 2026-12-08 |  |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Open | 2026-12-08 |  |
| 538 | Interface | Medium | On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) | Fixed in part | 2026-12-09 | 2026-12-09 |
| 557 | Interface | Low | The pitch display and spectrogram can show another file's result | Fixed in part | 2026-12-09 | 2026-12-12 |
| 561 | Interface | Low | A free-space query that hangs stops the disk readout for the rest of the session | Open | 2026-12-09 |  |
| 617 | Interface | Low | Internal and assistant copies overwrite the system clipboard with a note | Open | 2026-12-09 |  |
| 618 | Interface | Low | On Windows, rebuilt clipboard chords drop or replace modifiers | Open | 2026-12-09 |  |
| 629 | Interface | Low | Generate Speech can add the wrong text as a file, or drop an Add | Open | 2026-12-09 |  |
| 631 | Interface | Low | Export Video with Mix freezes the window while it mixes the session | Open | 2026-12-09 |  |
| 635 | Interface | Low | Properties' clip Start, Offset and Duration ignore groups and the source length | Open | 2026-12-09 |  |
| 731 | Interface | Medium | An Escape pressed in another window while Preferences is open cancels Preferences and reverts its changes | Fixed in part | 2026-12-17 | 2026-12-18 |
| 732 | Interface | Medium | While Preferences is open, settings other windows change are undone next frame, and their saves write Preferences' unconfirmed edits to disk | Fixed in part | 2026-12-17 | 2026-12-18 |
| 733 | Interface | Medium | A trim drag puts back its mouse-down copy of the clip and its group every frame, undoing other changes made during the drag | Fixed in part | 2026-12-17 | 2026-12-18 |
| 344 | Interface | Low | A grouped clip's trim drag that goes out and back leaves the group out of step | Fixed in part | 2026-12-08 | 2026-12-17 |
| 356 | Interface | Low | Six new commands are on no menu and have no shortcut | Fixed in part | 2026-12-08 | 2026-12-12 |
| 432 | Interface | Low | Dragging keyframes past one another scrambles their curve handles | Fixed in part | 2026-12-08 | 2026-12-12 |
| 458 | Interface | Low | The Windows title bar keeps its old colours after a Brightness or Saturation change | Fixed in part | 2026-12-08 | 2026-12-12 |
| 544 | Interface | Low | Dragging a keyframe on a plug-in setting's lane can crash on a NaN range | Fixed in part | 2026-12-09 | 2026-12-13 |
| 562 | Interface | Low | preferences.json.bad is overwritten with the lossy text | Fixed in part | 2026-12-09 | 2026-12-12 |
| 619 | Interface | Low | A damaged workspace weight no longer crashes but is never repaired (#449 in part) | Fixed in part | 2026-12-09 | 2026-12-12 |
| 738 | Interface | Medium | A trim drag still restores its old snapshot over other edits once the history is full (the rest of #733) | Open | 2026-12-20 |  |
| 739 | Interface | Low | A right-edge trim drag puts back the whole volume and pan envelopes every frame (unconfirmed) | Open | 2026-12-20 |  |
| 742 | Interface | Medium | An Escape in a window over Preferences still cancels Preferences when the focus lies inside Preferences' rectangle (the rest of #731) | Open | 2026-12-20 |  |
| 743 | Interface | Low | With Preferences open, a track-header drag writes the settings file on every frame | Open | 2026-12-20 |  |
| 744 | Interface | Low | Other windows still save Preferences' unconfirmed edits; the file is corrected only on the next frame (the rest of #732) | Open | 2026-12-20 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Fixed in part | 2026-12-08 | 2026-12-13 |
| 440 | Tests and startup | Low | Two relink race tests can pass without the race happening | Open | 2026-12-08 |  |
| 464 | Tests and startup | Low | Many tests still wait a fixed number of frames instead of WAIT_DEADLINE | Open | 2026-12-08 |  |
| 466 | Tests and startup | Low | Test folders named only by process id are still left behind on a failure | Open | 2026-12-08 |  |
| 467 | Tests and startup | Low | EnvGuard is unsafe in the parallel runs the project itself makes | Open | 2026-12-08 |  |
| 468 | Tests and startup | Low | item129 leaves VST3 host state changed and depends on test order | Open | 2026-12-08 |  |
| 585 | Tests and startup | Low | The installer test claiming list lines can't reach outside the folder never checks it | Open | 2026-12-09 |  |
| 622 | Tests and startup | Medium | Several tests for fixed items pass without their fix | Fixed in part | 2026-12-09 | 2026-12-11 |
| 642 | Tests and startup | Medium | Four decoder tests fail on Linux: their folders sit under the world-writable `/tmp`, which `trusted()` refuses (#376, #503) | Fixed in part | 2026-12-12 | 2026-12-13 |
| 623 | Tests and startup | Low | New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind | Open | 2026-12-09 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 645 | Tests and startup | Low | The full test run is near the 120 s limit and sometimes past it | Fixed in part | 2026-12-13 | 2026-12-13 |
| 679 | Tests and startup | Low | #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` | Fixed | 2026-12-14 | 2026-12-16 |
| 713 | Tests and startup | Low | item194's rewrite tests its own closure, not `converter::downloaded` | Fixed | 2026-12-14 | 2026-12-16 |
| 719 | Tests and startup | Low | `--bench -V` takes the flag as the output name, and #435's test can't catch a revert | Fixed in part | 2026-12-14 | 2026-12-16 |
| 737 | Tests and startup | Medium | 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it | Open | 2026-12-18 |  |
| 710 | Tests and startup | Medium | `looks_runnable`, the guard against Windows' 16-bit box, lost its only test | Fixed | 2026-12-14 | 2026-12-15 |
| 716 | Tests and startup | Medium | A non-UTF-8 command-line argument crashes startup | Fixed | 2026-12-14 | 2026-12-15 |
| 730 | Tests and startup | Low | No test covers the drag that moves an open Rack Effect window with its effect (the rest of #707) | Fixed in part | 2026-12-17 | 2026-12-17 |
| 745 | Tests and startup | Low | No test runs a video's sound decode through `decode_sound`'s cap (the rest of #689) | Open | 2026-12-20 |  |
| 746 | Tests and startup | Low | No test runs the Rack Effect window's own preset list (the rest of #703) | Open | 2026-12-20 |  |
| 444 | Build and release | Low | The packaging check doesn't look at the Python build scripts | Fixed in part | 2026-12-08 | 2026-12-13 |
| 715 | Build and release | Low | An update leaves the folders of removed files behind (empty vendor\ffmpeg) | Open | 2026-12-14 |  |
| 717 | Build and release | Low | check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) | Open | 2026-12-14 |  |
| 726 | Build and release | Low | The packaging scripts still write packages into the project's dist/ folder | Open | 2026-12-14 |  |
| 583 | CI | Low | The cut fix list points to an artifact that holds the same cut list | Open | 2026-12-09 |  |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Open | 2026-12-09 |  |
| 479 | Code quality | Low | Every clip header with a long name lays its name out several times each frame | Open | 2026-12-08 |  |
| 566 | Code quality | Low | `--bench` output names lose a dotted part, and the docs promise a mixdown row | Fixed in part | 2026-12-09 | 2026-12-13 |
| 741 | Code quality | Low | `rack_windows` lost its doc comment to the new `rack_slot_moved` | Open | 2026-12-20 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (8: 2 Medium, 6 Low)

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

### - [x] 651. A file with more than 256 channels gets no overview, and every repaint reads every sample (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: `Peaks` holds parts by time and by channel group of up to 256 channels (`PeakPart { start, ch0, levels }`); `range` reads a channel from its group. Test: `issue651_more_than_256_channels_get_an_overview` (300 channels, both `build` and `build_whole`)
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: no overview past 256 channels → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:488`: craft's `PeakBuilder::new` refuses more than 256 channels, so `build_part` returns None, `fits()` is false and `range` falls back to `raw(a, b)` for every pixel column of the navigator and every lane. Example: a 10-minute 300-channel 48 kHz WAV (Ambisonics, mic array): about 17 G sample reads per repaint; the window stops responding. The old pyramid had no channel limit.

**Fix:** Build overviews per group of up to 256 channels (or per channel). **Test:** A 300-channel file of a few seconds gets `fits()` true and `range` never takes the raw path.
## Security and network (15: 1 Medium, 14 Low)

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

### - [ ] 515. Locate... in Relink Media touches a network path from the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)
- **Re-checked:** 2026-12-14, still present (relink.rs:660) (max review of 78cddadd..de21ae5e)

`src/relink.rs:632`: `row.expected.parent().filter(|d| d.is_dir())` runs on a foreign `\\host\share` path from the session, which item 35 never touches; Windows connects to the host (sending credentials) just to choose the dialog's starting folder.

**Fix:** skip `is_dir()` and `set_directory` when `library::foreign_share` is true. **Test:** none (a file dialog; code review).

### - [x] 674. On Unix, curl, tar and xdg-open come from the first PATH folder that has them, with no trust check (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-17, 0.36.10: `programs::system_program_in` (what `system_program` uses on Unix) passes over a program `ffmpeg::trusted` refuses, for the next PATH folder's. Test: `programs::tests::issue674_an_open_path_folder_is_passed_over` (Unix only: to be run on Linux; the Linux build of the tests type-checks)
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

### - [x] 672. The one-hour download cap makes the Windows FFmpeg impossible to download on a slow line (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.3: `fetch_args(size)` gives curl a total time of the size at 4 KB/s plus ten minutes, at least an hour. Test: `issue672_the_download_time_limit_fits_a_slow_line`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: a fixed hour again → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:301` (`fetch_args`, #384's fix) passes `--max-time 3600`. The pinned Windows archive is 119,467,219 bytes, so any line under about 33 KB/s (11 KB/s for the 41 MB Linux build) is cut off every time, after an hour and up to 110 MB of data, though `--speed-limit 1024 --speed-time 60` already ends a stalled transfer.

**Fix:** Derive the limit from the pinned size (size / 4 KB/s plus a margin), or drop `--max-time` and cap the size at the pinned size. **Test:** For each pinned build, the `--max-time` passed is at least `size / 4096` seconds.

### - [x] 510. A decoder probed for its version can fill memory (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.13: The version probe's reader stops at 64 KB (`ffmpeg::read_capped`, `VERSION_OUTPUT_CAP`), dropping the pipe. Test: `issue510_version_output_is_read_up_to_a_cap` (an endless in-memory reader; with the cap undone it never ends)
- **Note:** earlier check, 2026-12-16: mutation: `read_capped` without its cap → `issue510_version_output_is_read_up_to_a_cap` never ends (killed after 30 s)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `VERSION_OUTPUT_CAP` -> `usize::MAX`: the test calls `read_capped` only
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

### - [x] 511. Cancel doesn't stop a decoder download while it unpacks (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-17, 0.36.8: `install_checked` takes the download's cancel flag: checked before the unpack, and while tar runs (spawned, `try_wait` every 50 ms, killed and its staging folder removed on Cancel); tar's errors come through `error_tail`. Test: `issue511_a_cancelled_download_is_not_unpacked`
- **Note:** earlier check, 2026-12-17: mutation: the cancel check before the unpack removed → the test fails (the cancel during tar by code review: tests start no programs)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: pass `&AtomicBool::new(false)` instead of `cancel` to `install_verified`: the real download path isn't tested
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

## MCP (6: 6 Low)

### - [ ] 391. get_changes misses edits once a file's history is full (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The change snapshot holds the open file's audio version, so an edit at a full history (step and count unchanged) is listed; the session side still compares the step, the count and the label (two same-named steps at a full session history can still be missed).. Test: `issue391_an_edit_at_a_full_history_is_listed`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-14, still present (the session side has no revision counter) (max review of 78cddadd..de21ae5e)

`src/mcp.rs:2061`-`:2084` (`note_changes`) compares only `hist_pos` and the history length for a file; when `push()` drops the oldest step (undo limit or the memory budget, which long files reach quickly) both stay the same and the edit is never listed. In Multitrack the label check saves it, unless two steps in a row have the same name.

**Fix:** compare the step's label or a step counter in the file branch too, and a counter that only grows (`session.revision`) for the session. **Test:** an edit at a full history is listed.


### - [x] 596. `clip: null` and `to_track: null` are now refused (Low)

- **Status:** Fixed in part, see #735
- **Fixed:** 2026-12-17, 0.36.10: `clip` and `to_track` sent as null count as left out; another value that is no whole number is still refused. Test: `issue596_a_null_clip_is_left_out`
- **Note:** earlier check, 2026-12-17: mutation: null refused again → the test fails
- **Note:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents): the shared check (`mcp.rs:1502`) treats `clip: null` as left out, but three tools still treat it as given; the rest is #735.
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

### - [x] 735. Three MCP tools still refuse or ignore `clip: null` (the rest of #596) (Low)

- **Status:** Fixed in part, see #740
- **Fixed:** 2026-12-18, 0.36.12: `mcp_rack`, `env_target` (Master) and `show_lane` take `clip: null` as left out. Test: `issue735_master_tools_take_a_null_clip_as_left_out` (get_effects and set_automation on the Master; `show_lane` by reading)
- **Note:** 2026-12-18: the fixer's own check, not a validation: mutation: `mcp_rack` refusing null again → the test fails
- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)
- **Note:** 2026-12-20: medium `/code-review` of 01e44090..d139ad76 (part 3): the code is in, but `issue735_master_tools_take_a_null_clip_as_left_out` would still pass with the `show_lane` line or the File rack's case undone (#740)

`src/mcp.rs:2215` (`mcp_rack`): `{"track":"master"|"file","clip":null}` is still refused ("clips belong to tracks"); `:2727` (`env_target`, Master) the same; `:2877` (`show_lane`): a null clip means the new lane is not opened. Only the shared check at `:1502` treats null as left out.

**Fix:** Test each value with `.filter(|v| !v.is_null())`, as the shared check does. **Test:** Each of the three tools with `clip: null` behaves as with `clip` left out.

### - [x] 397. The MCP server accepts `Origin: null` (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Origin check no longer lets `null` through: it must name this computer and AudioCraft's port like any other origin.. Test: `mcp::tests::only_this_computer_names_pass`
- **Note:** earlier check, 2026-12-16: mutation: an `Origin: null` accepted again → `mcp::tests::only_this_computer_names_pass` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `!local_name(o, port, true)` -> `o != "null" && !local_name(o, port, true)`: the test calls `local_name` only
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

### - [x] 501. set_automation and set_curve mark the session changed when nothing changed (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): set_automation and set_curve leave the touch to `session_push`, which marks the session changed only when it records a step.. Test: `issue501_the_same_automation_again_leaves_the_session_saved`
- **Note:** earlier check, 2026-12-16: mutation: set_automation marking the session changed again → `issue501_the_same_automation_again_leaves_the_session_saved` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: insert `s.touch();` before `self.session_push("Assistant: Keyframe Curve")`: `set_curve` is untested
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

### - [ ] 740. No test covers #735's `show_lane` change or a null clip on the File rack (the rest of #735) (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `9e2fbe88` (medium `/code-review` of 01e44090..d139ad76, part 3)

`src/mcp.rs:2878` (`show_lane`) and `src/mcp.rs:2215` (`mcp_rack`): `issue735_master_tools_take_a_null_clip_as_left_out` (`src/tests_review.rs`) only calls get_effects and set_automation on the Master and never checks that a lane is shown, nor calls a tool with `"track": "file"`. Undoing `show_lane`'s null check (back to `args.get("clip").is_some()`) or refusing a null clip again for the File rack leaves the suite green: an assistant's set_automation with `"clip": null` writes keyframes but never opens the lane.

**Fix:** Extend the test. **Test:** set_automation `{"track": 0, "clip": null, "param": "volume", ...}` on a one-track session asserts `tracks[0].auto.show_vol` (and `master.show_vol_env` for the Master); get_effects `{"track": "file", "clip": null}` with a file open succeeds. Each must fail with its line undone.

## Files: open, import, export (34: 16 Medium, 18 Low)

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

### - [ ] 659. The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1357`: only the frame-count flag is set, so the LAME block starts at byte 48 instead of LAME's 0x9C, and the tag CRC and music CRC are 0. Decoders that read the delay at LAME's fixed offset or check the CRC keep the priming and padding (about 24 ms at the start), breaking loops. FFmpeg, mpg123 and AudioCraft's reader trim correctly; depends on the player.

**Fix:** Write LAME's full layout (frames, bytes, TOC, tag at 0x9C) with the CRC-16 over bytes 0-189. **Test:** The exported Info frame has the LAME tag at 0x9C and a CRC that checks.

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

### - [ ] 701. Export Video with Mix can copy a different picture track from the one the preview shows (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:605`: the export takes the first `TrackKind::Video` track, the preview the first one CraftLibs decodes (`Movie::video`); neither checks whether the track is enabled. Example: a disabled chapter-image track before the main H.264 track.

**Fix:** Copy the track the preview uses, skipping disabled tracks. **Test:** A two-video-track fixture exports the preview's track.

### - [x] 700. On Linux a file whose path isn't valid UTF-8 can't be converted (Low)

- **Status:** Fixed in part, see #736
- **Fixed:** 2026-12-17, 0.36.9: `ffmpeg_args` and `run_ffmpeg` pass the input, output and half-written paths as `OsString`, so a file name that isn't UTF-8 reaches FFmpeg unchanged. Test: by reading (the arguments test checks them as text)
- **Note:** earlier check, 2026-12-17: code review: no `to_string_lossy` of a path left in `ffmpeg_args` or `run_ffmpeg`
- **Note:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents): the input and output reach FFmpeg as `OsString`, but the new file's name is still built with `to_string_lossy`; the rest is #736.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

### - [x] 736. A converted file's new name loses the bytes of a non-UTF-8 source name (the rest of #700) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-18, 0.36.12: `output_path` and `partial_path` build the names from `OsString`. Test: `issue736_a_converted_name_keeps_its_bytes`
- **Note:** 2026-12-18: the fixer's own check, not a validation: mutation: a lossy stem again → the test fails
- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)

`src/converter.rs:193` (`output_path`) and `:264` (`partial_path`) build the new file's name with `to_string_lossy`, so on Linux a source named with a Latin-1 byte converts now but the output gets U+FFFD in its place.

**Fix:** Build the names from `OsString` (`file_stem` plus the new extension) without a lossy step. **Test:** (Unix) `output_path` of a non-UTF-8 name keeps its bytes.

### - [x] 648. Saving a large AIFF needs two to four times its size in memory and can abort AudioCraft (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-16, 0.36.4: `aiff_bytes` writes craft's header and the quantized samples big-endian into one buffer reserved once with `try_reserve_exact` (no memory: a message, not an abort). Test: `issue648_an_aiff_is_built_in_one_buffer` (capacity equals length; the bytes equal craft's `pcm_aiff_file` of the WAV PCM)
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: the two-step build through `pcm_le` and `pcm_aiff_file` → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:982` (`aiff_bytes`): the whole PCM is built in `pcm_le`, then craft's `pcm_aiff_file` copies it into a Vec that grows by doubling from 54 bytes while the first copy lives; Vec growth aborts when memory runs out. Example: 3.5 hours of 24-bit stereo 48 kHz (3.63 GB, passes `aiff_fits`) needs about 14.5 GB at the last reallocation, beside the source and the save's clone; the old writer needed about 3.6 GB.

**Fix:** Write `craft_audio::pcm_aiff_header` and quantize straight to big-endian into one buffer reserved with `try_reserve_exact`, returning an error when memory is short. **Test:** By reading, plus a unit test that `aiff_bytes` reserves once (output capacity equals its length).

### - [x] 650. MP3 and AAC exports at rates the Export dialog offers fail, and only after the whole render (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: `lossy_buffer` resamples to the nearest rate the encoder takes (`nearest_rate` over craft's MP3 and AAC rate tables) instead of refusing after the render. Test: `issue650_lossy_saves_at_any_rate` (8 kHz and 96 kHz MP3, 192 kHz and 11.025 kHz M4A)
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: no resampling → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1296`-`:1297`, `:1306`, `:1371`; `export.rs:28`-`:30` (RATES): the MP3 check admits 8-48 kHz but craft's encoder takes only 16-48 kHz, so 8 and 11.025 kHz fail with the encoder's error and 88.2-192 kHz fail AudioCraft's check; AAC refuses 176.4/192 kHz and non-standard rates. FFmpeg resampled. The check runs on the worker after a mixdown has rendered, and its advice (Edit > Convert Sample Type) doesn't apply to a session. Example: a 96 kHz session, Export Mixdown as MP3 at the default rate: the render completes, then an error.

**Fix:** Resample to the nearest supported rate (`mp3::nearest_sample_rate`, the nearest AAC rate) in `lossy_buffer`, or limit and check the dialog's rates before rendering; make the message match the real rates. **Test:** Export 8 kHz and 96 kHz tones to .mp3 and .m4a: `Ok`, and the file reads back at a supported rate.

### - [x] 652. Saving to a .aac path writes an MP4 container under the .aac name (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: a `.aac` path is written as ADTS (`adts_bytes`: each AAC packet behind its 7-byte header); `.m4a` and `.mp4` stay MP4. Test: `issue652_a_dot_aac_file_is_adts`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: `.aac` written as MP4 again → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:687`: `SaveFormat::from_path` maps `aac` to `SaveFormat::Aac` and `m4a_bytes` always writes MP4; FFmpeg chose ADTS from the name. Example: open an ADTS song.aac, edit, Ctrl+S: Save As suggests song.aac and Replace overwrites it with an MP4 still named .aac, which extension-based players (car stereos) refuse.

**Fix:** Write ADTS for .aac (a 7-byte header per packet), or make Save As turn .aac into .m4a and stop accepting `aac` for writing. **Test:** Saving to x.aac writes a file starting with the ADTS sync word 0xFFF.

### - [x] 669. Each unreadable file opened starts FFmpeg on the window thread, even with the converter already open (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.3: FFmpeg is looked up and probed on a worker (`converter_look`/`look_up`) once when the window opens and after a download, a removal or a choice; `offer_conversion` adds its file without a probe. Test: `issue669_the_converter_looks_things_up_off_the_window_thread`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: `offer_conversion` starting a look-up again → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also parts 4 and 6)

`src/converter.rs:530` (`open_converter`) runs `check_ffmpeg` (a `-version` probe, up to 5 s) on every call, before checking whether the window is open, and throws the answer away if it is. `offer_conversion` (from `open_path_impl`, `app.rs:2310`) calls it once per WMA/WMV/FLV file; `converter_poll` (`:649`) and Remove Downloaded (`:969`) also probe on this thread. FIXED #70 (probes hang the window) is back. Example: with FFmpeg set up, drop a folder of 200 .wmv files: 200 probes in a row, the window frozen for 20-60 s.

**Fix:** Probe only when the converter is created, on a worker (a `Job` like the download), and reuse `c.version`. **Test:** With the converter open, `offer_conversion` for three files makes no probe (count calls through a test hook; start nothing).

### - [x] 670. The `-encoders` call that starts a conversion has no time limit, output cap or Cancel (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.3: the `-encoders` call runs through `ffmpeg::run_bounded` (the version probe's runner, generalized): 30 s at most, 1 MB of output, stopped by Cancel. Test: `issue670_cancel_stops_the_encoders_question`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: the old `.output()` call → the test fails (5 s)
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also part 4)

`src/converter.rs:1053` (`convert_all`) runs `ffmpeg -hide_banner -encoders` with `.output()`: no limit (FIXED #70), no cap (#510), it waits for every holder of the pipes (#378), and Cancel is not looked at until it returns (against #644). Example: Defender scanning a fresh 120 MB ffmpeg.exe, or a wrapper that waits: Cancel Converting does nothing and Convert answers "A conversion is already running."; closing the window leaves the thread and FFmpeg behind.

**Fix:** Run it like `probe_version` (`read_capped`, `try_wait` with a limit and the cancel flag), or find the encoder once in `check_ffmpeg`. **Test:** A fake runner (no real program) that blocks on `-encoders`; Cancel at 0.5 s returns within about a second.

### - [x] 671. The converter window looks up FFmpeg on the window thread every second, back to back when the lookup is slow (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.3: the converter no longer looks on disk on a timer: the look-up runs on a worker when the window opens and after an action. Test: `issue669_the_converter_looks_things_up_off_the_window_thread` (no look-up starts over later frames)
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: code review: the per-second refresh in `converter_window` is gone; the test checks no look-up runs over frames
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:712` (`converter_window`): `found` is refreshed with `current_ffmpeg` (`is_file()` on the saved path) and `downloaded()`, but `Instant::now()` is taken before them, so a lookup slower than a second runs again next frame. Example: FFmpeg chosen on a sleeping NAS: each `is_file()` waits for the SMB timeout (about 20 s) and the window stays frozen while the converter is open.

**Fix:** Look up on a worker (or only on open and after an action), and take the time after the lookup. **Test:** A lookup stub that takes 1.5 s runs once over two frames.

### - [x] 684. A portrait phone video exported with the mix comes out sideways or upside down (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-16, 0.36.4: craft-media writes no track matrix, so `video::set_video_matrix` writes the source's into the exported video track's `tkhd` (36 bytes, version 0 and 1 headers) when it is not the identity. Test: `issue684_an_export_keeps_the_rotation` (a 90-degree source)
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: the matrix not written → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:649`: the copied track is built with `TrackConfig::new(entry, vt.timescale)`, which has no matrix, and craft-media always writes the identity matrix into `tkhd` (`mux/boxes.rs:5`, `:101`-`:103`); `vt.matrix` is dropped where `ffmpeg -c:v copy` kept it.

**Fix:** Add a matrix to craft-media's `TrackConfig` and pass `vt.matrix`; until then warn or refuse when it is not the identity. **Test:** A fixture with a 90-degree matrix exports with the same matrix (`isobmff::open(..).tracks[v].matrix`).

### - [x] 685. A crafted MP4 edit list overflows the time arithmetic and panics the everyday (dev) build (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: `movie::edit_shift` ignores a media edit past the media, and the edit-list arithmetic in `movie.rs` and `video.rs` saturates (`saturating_sub`/`saturating_add`). Test: `issue685_a_media_edit_past_the_media_moves_nothing`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: an edit past the media used again → the test fails
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:255` (`secs(s.pts - shift, scale)`), `src/video.rs:611` (`s.pts - shift`), `:648` (`... as i64 + shift`): the elst media_time is used raw as `shift` (any i64); with signed composition offsets pts can be negative. Example: media_time = i64::MAX and a ctts of 0xFFFFFFFE: -2 - i64::MAX panics with overflow checks (on in `[profile.dev]`). Add Folder in the converter runs `Movie::open` on the UI thread, so AudioCraft ends; on the export worker the `.partial-<pid>` file stays. Release builds wrap: wrong times.

**Fix:** `saturating_sub` / `checked_add`, or ignore an edit whose media_time lies past the media. **Test:** A hand-built MP4 with that elst and ctts opens and exports without panicking.

### - [x] 687. Add Files or Add Folder in Convert Unsupported Files freezes AudioCraft, possibly for minutes (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.3: Add Files and Add Folder look through the files on a worker (`scan_with`), with a count of files looked at and a Stop button; `offer_conversion` adds its known file unopened. Test: `issue669_the_converter_looks_things_up_off_the_window_thread` (the scan runs on a worker and its files join the list)
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: code review: `converter_add` only starts the worker; the test checks the scan is still running when it returns
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:86` (`scan`, from `converter_add`, `:1010`) runs on the UI thread and opens every video and every .ogg/.oga/.opus/.m4a/.mka with `Movie::open`, up to 20,000 files; that open reads the whole file for MPEG-TS/PS, Matroska and Ogg. Example: a camera card with 60 AVCHD .mts clips of 2-4 GB: each read in full, no progress, no Cancel.

**Fix:** List by extension or magic bytes at once, then open each on a worker with progress and Cancel. **Test:** `converter_add` with a folder returns at once (the scan runs on a worker).

### - [x] 689. A video whose sound runs far past its claimed length fills memory again (#406 is back) (Medium)

- **Status:** Fixed in part, see #745
- **Fixed:** 2026-12-15, 0.36.3: `decode_sound` reads MP4, MOV, MKV, WebM and Ogg sound through `audio::load_limited`, which stops decoding at the claimed length plus the margin (`video::audio_cap`); the packet path uses the same cap. Test: `issue689_a_sound_decode_stops_at_its_cap`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: 2026-12-14 the fix's code reviewed; its test made to prove it in #728 (decoded frames counted), 2026-12-17
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)
- **Note:** 2026-12-20: medium `/code-review` of 01e44090..d139ad76 (part 7): the cap is in `decode_sound`, but `issue689_a_sound_decode_stops_at_its_cap` calls `load_limited` with its own cap, so undoing the call site's cap leaves it green (#745)

The full write-up is in git history (`git log -p -S "### - [ ] 689." -- "ISSUES(*).md"`); the fix is in the code, its test does not prove it.

### - [x] 709. A video's sound rate is no longer bounded, and its padding can abort AudioCraft (FIXED #230 is back) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.3: a video's sound rate must lie in `movie::SOUND_RATES` (1 kHz to 768 kHz) on both decode paths, and `prepare_timeline_audio` sizes its padding with the bounded rate and asks for the memory first (`ensure_room`, `try_reserve_exact`). Test: `issue709_a_huge_sound_rate_never_sizes_the_padding`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: code review: without the bound the test would ask for 16 GB and abort the run, so no mutation was run; the bound and the checked padding are in `prepare_timeline_audio` and `decode_sound`
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/video.rs:436`-`:438` (`prepare_timeline_audio`): the old parser clamped the rate to 1000..768000 and that bound and its item96 asserts were deleted; `decode_sound` and `audio::load` refuse only 0, and `c.resize(min(duration*rate, decoded + 5*rate))` is infallible. Example: an MKV whose PCM track claims 2e9 Hz for 2 s asks for 4e9 frames per channel (16 GB) and the process aborts.

**Fix:** Refuse or clamp the rate to 1000..=768000 in `decode_sound`, and use `try_reserve` for the padding. **Test:** `prepare_timeline_audio` with rate 2,000,000,000 and 100 frames keeps at most 100 + 5 x 768,000 frames.

### - [x] 727. Mixing 5.1 or 7.1 down to stereo keeps only channels 1 and 2 (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: `remap_channels` mixes 5.1 and 7.1 (WAV order) down to stereo with the centre and each surround at -3 dB into their side, the LFE left out, scaled so the mix can't pass full scale; it took channels 1 and 2 and dropped the dialogue and the surrounds. Test: `issue727_surround_to_stereo_mixes_every_speaker_down`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: read: the old copy of channels 1 and 2 gives silence for a centre-only input, which the test's first check refuses
- **Found:** 2026-12-15, 0.36.1 (while fixing #646, whose message points at Convert Sample Type)

Found and fixed in one step, so it had no write-up here; what the bug was is in the Fixed line above and in `CHANGELOG.md` 0.36.2.

### - [x] 373. Cached peaks ignore the "clip float files on open" setting (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The peak cache key (`cache_file_with`) holds the "clip float files on open" setting with the path, size and modification time.. Test: `peakcache::issue373_the_clip_setting_is_part_of_the_cache_key`
- **Note:** earlier check, 2026-12-16: mutation: the cache key without the clip setting → `peakcache::issue373_the_clip_setting_is_part_of_the_cache_key` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `cache_file_with(path, crate::prefs::clip_float_on_open())` -> `cache_file_with(path, false)`
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

### - [x] 409. A video export can write over the source video it is reading (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The half-written file carries the process id (`<stem>.partial-<pid>.<ext>`), and `mux_audio_with` refuses when the source video is the target or the half-written file (`export_reads_its_target`).. Test: `issue409_an_export_never_writes_over_its_source`
- **Note:** earlier check, 2026-12-16: mutation: `export_reads_its_target` always false → `issue409_an_export_never_writes_over_its_source` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `if export_reads_its_target(video, out) {` -> `if false {`: no test reaches the refusal in `mux_audio_with`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

### - [x] 516. Relinking two missing files with the same name links both to one disk file (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Relink skips a row whose picked path another row (or a relink still reading) takes, with a note; `finish_relink` moves the clips to the open file (through `relink_file`) when the path became another open file meanwhile.. Test: `tests_rules::issue516_a_relink_to_a_path_opened_meanwhile_uses_that_file`
- **Note:** earlier check, 2026-12-16: mutation: `finish_relink` without the opened-meanwhile branch → `tests_rules::issue516_a_relink_to_a_path_opened_meanwhile_uses_that_file` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `if taken.iter().any(..same_path(t, &p)) {` -> `if false {`: only `finish_relink` is tested
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

### - [x] 604. Close Unused Media keeps files that undo steps use without saying so (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Close Unused Media's status names the files kept open because an undo step or the copied clip uses them (`kept_for_undo`).. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Note:** earlier check, 2026-12-16: mutation: the status without `kept_for_undo`'s names → `issue602_604_a_copied_clips_file_is_kept_and_named` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: the `self.session_hist` source of `later` -> `std::iter::empty::<u64>()`: only the copied-clip half is tested
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

### - [x] 678. FFmpeg's error output is read without a cap or deadline, and lost on one non-UTF-8 byte (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.7: FFmpeg's stderr goes through `converter::error_tail` (`read_capped` up to 64 MB, the last 8 KB kept, decoded with `from_utf8_lossy`), handed over on a channel waited on for 2 s at most. Test: `issue678_ffmpeg_errors_keep_their_last_line`
- **Note:** earlier check, 2026-12-16: mutation: a strict UTF-8 decode again → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `error_tail(&mut e)` -> a plain `read_to_string`: the fake FFmpeg's error text is ASCII
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 696. Two conversions to the same output in one AudioCraft share one temporary name (unconfirmed) (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-17, 0.36.8: `converter::RUNS` counts the runs still working (a closed window's), and Convert waits for them, so two runs never share a half-written file. Test: `issue696_a_new_run_waits_for_the_old_one`
- **Note:** earlier check, 2026-12-17: mutation: the check removed → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete `let _running = RunCount::new();`: the test makes its own `RunCount`
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

### - [x] 699. The converter re-encodes a picture AudioCraft already reads when only the sound needs converting (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-17, 0.36.9: when the picture is H.264 or HEVC (`picture_copies_into_mp4`), the converter copies it (`-c:v copy`) and converts only the sound. Test: `converter::tests::ffmpeg_arguments_make_mp4_or_the_sound_alone`
- **Note:** earlier check, 2026-12-17: mutation: the copy branch skipped → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `let copy_picture = false;`: the test passes `copy_picture` into `ffmpeg_args` itself
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

## Effects and plug-ins (10: 3 Medium, 7 Low)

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

### - [x] 703. A CraftLibs effect's Rack Effect window offers the native effect of the same name as its (Default), and its presets (Medium)

- **Status:** Fixed in part, see #746
- **Fixed:** 2026-12-16, 0.36.4: the Rack Effect window takes the effect's default from `rack::default_of` (a plug-in's own parameters at their defaults; a hosted plug-in none) and its saved presets by `lane_kind` of each preset's effect, not by name. Test: `issue703_a_craft_effect_has_its_own_default_and_presets`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: its rest, #729 (the window's preset list as `presets_for`, tested), verified 2026-12-17
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))
- **Note:** 2026-12-20: medium `/code-review` of 01e44090..d139ad76 (part 7): the window's own call to `presets_for` is not under any test (#746)

The full write-up is in git history (`git log -p -S "### - [ ] 703." -- "ISSUES(*).md"`); the fix is in the code, its test does not prove it.

### - [x] 707. After an effect is dragged to another slot, its open Rack Effect window edits whatever moved into the old slot (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: the drag release moves `rack_window` and `rack_generic` with the effect (`rack::window_after_move`, the renumbering `picks_after_move` uses). Test: `issue707_the_effect_window_follows_its_effect`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: its rest, #730 (the drag's release as `rack_slot_moved`, tested), verified 2026-12-17
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))

The full write-up is in git history (`git log -p -S "### - [ ] 707." -- "ISSUES(*).md"`); the fix is in the code, its test does not prove it.

### - [x] 424. Vocal Tract's glottal phase runs away at very high pitch (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.12: The glottal phase moves through `tract::advance_phase`, which wraps with `rem_euclid` (a non-finite step restarts the cycle). Test: `issue424_the_glottal_phase_always_wraps`
- **Note:** earlier check, 2026-12-16: mutation: `advance_phase` without the wrap → `issue424_the_glottal_phase_always_wraps` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `phase = advance_phase(phase, f0 * dt);` -> `phase += f0 * dt; if phase >= 1.0 { phase -= 1.0; }`: rendering isn't run
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

### - [x] 529. In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.13: A dragged point moves through `dsp::move_curve_point`, which keeps its frequency between its neighbours'. Test: `issue529_a_dragged_curve_point_never_passes_its_neighbour`
- **Note:** earlier check, 2026-12-16: mutation: `move_curve_point` not kept between the neighbours → `issue529_a_dragged_curve_point_never_passes_its_neighbour` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `move_curve_point(points, i, from_px(q));` -> `points[i] = from_px(q);`: the drag handler is not exercised
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

### - [x] 532. After reordering or removing a rack slot, the multi-pick points at other effects (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.13: A drag reorder and the slot menu's Remove Effect renumber the picks (`rack::picks_after_move`, `picks_after_remove`) and the selected slot. Test: `issue532_rack_picks_follow_their_effects`
- **Note:** earlier check, 2026-12-16: mutation: `picks_after_remove` doing nothing → `issue532_rack_picks_follow_their_effects` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete `picks_after_move(..)` in `rack_slot_moved` or `picks_after_remove(..)` on Remove: the tests never set `rack_picked`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

### - [x] 533. A new preset can get the name of an existing one (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): Rack and effect presets are named by `rack::free_preset_name` (the lowest free number). Test: `issue533_a_new_preset_name_is_never_taken`
- **Note:** earlier check, 2026-12-16: mutation: a new preset named by the count again → `issue533_a_new_preset_name_is_never_taken` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `free_preset_name(..)` -> `format!("{ename} {}", n + 1)` at both call sites
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

### - [x] 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `dsp::fit_phase_points` clamps the points and reports a moved one as a change. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Note:** earlier check, 2026-12-16: mutation: `fit_phase_points` never reporting a moved point → `issue536_phase_range_switch_counts_as_a_change` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `ch |= fit_phase_points(points, *range360);` -> `let _ = fit_phase_points(..);`: the dialog's drawing isn't run
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

## Interface (28: 6 Medium, 22 Low)

### - [x] 538. On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) (Medium)

- **Status:** Fixed in part, see #613, #618
- **Fixed:** 2026-12-09, commit `44676c6f`: `clipboard_events_as_keys` rebuilds the key from the modifiers held: a Cut with only Shift is Shift+Delete (Ripple Delete), Shift+Insert and Ctrl+Insert stay paste and copy. Test: `tests_review::issue538_539_clipboard_events_keep_their_keys`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue538_539_clipboard_events_keep_their_keys` fails with it undone in a copy of main at `e197d021`; the rest is #613, #618.
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

egui-winit sends Shift+Delete as `Event::Cut` and swallows the key press (`vendor/crates/egui-winit/src/lib.rs:3131`-`:3145`, `:3765`); `clipboard_events_as_keys` (`src/layout.rs:162`) turns every Cut into Ctrl+X, so the keymap's Shift+Delete (ripple delete, `src/shortcuts.rs:56`) never fires. Ctrl+Insert and Shift+Insert also become Ctrl+C and Ctrl+V. Example: select clips in Multitrack and press Shift+Delete: they are cut and the gap stays.

**Fix:** turn off egui-winit's clipboard shortcuts (`set_clipboard_shortcuts(false)`) so the keys reach the keymap as plain presses, or rebuild the chord from the real key and modifiers. **Test:** Shift+Delete runs ripple delete.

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

### - [ ] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)
- **Re-checked:** 2026-12-17, still present (`panel_menu` items are not commands) (high review of part 6)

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
- **Re-checked:** 2026-12-17, still present (`export_mix_audio_range` on the UI thread) (high review of part 6)

`src/extras.rs:1140` (`export_mix_audio_range`) runs `session::mixdown` over the whole range on the interface thread from `dialog_commit`; other mixdowns use a worker with progress (`src/app.rs:5535`). A 40-minute session with plug-ins freezes for minutes before the save dialog.

**Fix:** render through the mix job worker, or on the video export worker. **Test:** none (timing); the mix runs on a worker.

### - [ ] 635. Properties' clip Start, Offset and Duration ignore groups and the source length (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/panels.rs:908`: Start moves only the selected clip, leaving its group behind; Duration and Offset take any time up to `TIME_MAX`, past the end of the source (a 600 s clip silent after 5 s).

**Fix:** apply Start as a group move and limit Offset and Duration to what the source holds at the clip's speed. **Test:** a typed Start moves the whole group.

### - [x] 731. An Escape pressed in another window while Preferences is open cancels Preferences and reverts its changes (Medium)

- **Status:** Fixed in part, see #742
- **Fixed:** 2026-12-18, 0.36.12: Preferences counts a raw Escape only when a field of it has the focus, craft closed it, or it is craft's top layer (`cw::tool_window_on_top`, from the id each tool window records). Test: `issue731_an_escape_for_another_window_keeps_preferences`
- **Note:** 2026-12-18: the fixer's own check, not a validation: mutation: the raw Escape counted again → the test fails
- **Found:** 2026-12-17, commit `01e44090` (high `/code-review` of 78cddadd..01e44090, part 6, interface)
- **Note:** 2026-12-20: medium `/code-review` of 01e44090..d139ad76 (part 6): `focus_here` is decided by the focused widget's rectangle, so a field of a window lying over Preferences, or a Preferences button that kept the focus after opening the converter, still lets that window's Escape cancel Preferences (#742)

`src/prefs_ui.rs:443`: `esc` comes from `extra.escape_pressed`, read from the raw input before craft-ui takes the key, and `esc_held` only looks inside Preferences. An Escape that closes another craft window (the converter, which Preferences > Video opens) or clears the Help search field also cancels Preferences: `apply_prefs_live(before)` undoes every change and Preferences closes in the same frame.

**Fix:** Count the raw Escape only when Preferences is the layer that takes keys (`craft_ui::runtime::overlay::top(ctx)` is its dialog), or the focus is inside `prefs_window_rect`; otherwise use only an Escape craft left unconsumed. **Test:** Open Preferences, change a value, open the converter, send one Escape: `prefs_edit.is_some()` and the change is kept.

### - [x] 732. While Preferences is open, settings other windows change are undone next frame, and their saves write Preferences' unconfirmed edits to disk (Medium)

- **Status:** Fixed in part, see #744
- **Fixed:** 2026-12-18, 0.36.12: each frame Preferences compares the live settings with what it left last frame (`extra.prefs_shown`); fields changed elsewhere (`prefs::changed_fields`) go into its copy and into `prefs_before` (`prefs::take_fields`), and the confirmed settings with them are saved. Test: `issue732_changes_made_elsewhere_survive_preferences` (also: idle frames save nothing)
- **Note:** 2026-12-18: the fixer's own check, not a validation: mutation: the merge skipped → the test fails
- **Found:** 2026-12-17, commit `01e44090` (high `/code-review` of 78cddadd..01e44090, part 6, interface)
- **Note:** 2026-12-20: medium `/code-review` of 01e44090..d139ad76 (part 6): other windows still save the live settings with Preferences' unconfirmed edits, corrected only on the next frame (#744); the merge also saves on every frame a setting changes, such as a track-header drag (#743)

`src/prefs_ui.rs:470`: every frame Preferences runs `if live != self.prefs { apply_prefs_live(live) }` from its own copy. The converter (its settings and `converter_ffmpeg`, `converter.rs:880`, `:1090`) and the snap popover (`ui_multi.rs:1597`) write `self.prefs` and call `prefs::save(&self.prefs)`. Example: from the snap popover open Snapping Preferences, then tick Clip ends in the popover: the box springs back, and the save has written the unconfirmed theme and scale to disk, so Cancel no longer undoes them after a restart. A download in the converter while Preferences is open is forgotten (OK saves the empty path).

**Fix:** While `prefs_edit` is open, write such values into `prefs_edit.0` and `prefs_before` too, and save only the fields that changed. **Test:** Open Preferences, set `prefs.snap_clip_ends` as the popover does, run a frame: it holds; Cancel: the saved file has the pre-Preferences theme.

### - [x] 733. A trim drag puts back its mouse-down copy of the clip and its group every frame, undoing other changes made during the drag (Medium)

- **Status:** Fixed in part, see #738
- **Fixed:** 2026-12-18, 0.36.12: `Session::restore_clips` puts back only what a trim changes (start, offset, length, fades and the shifted envelopes); `MultiDrag::trim_from` takes the snapshot again when the history moves or the group changes, and the snapshot is cleared when the drag ends. Test: `issue733_a_trim_drag_keeps_other_changes`
- **Note:** 2026-12-18: the fixer's own check, not a validation: mutation: the whole clip put back again → the test fails
- **Found:** 2026-12-17, commit `01e44090` (high `/code-review` of 78cddadd..01e44090, part 6, interface)
- **Note:** 2026-12-20: medium `/code-review` of 01e44090..d139ad76 (part 1): the stale-snapshot check compares `session_hist_pos`, which stays put once the history is full or after Undo then a new edit, so the old snapshot can still be restored over newer changes (#738); envelope restore on a right trim in #739

`src/ui_multi.rs:4625`: #344's fix (0.36.10) calls `restore_clips(&self.multi_drag.trim_origin)` each frame, writing a full `Clip` clone over each id. An MCP clip edit (gain, name), an Undo shortcut or a group change during the drag is overwritten, and on release Trim Clip is pushed over it. It also clones each clip every frame.

**Fix:** Restore only the fields a trim changes (start, offset, length, fades); refresh or drop the snapshot when `session_hist_pos` or the clip's group changes; clear `trim_origin` when the drag ends. **Test:** Start a TrimR drag, change `clip.gain` mid-drag, run one more drag frame: the gain is kept.

### - [x] 344. A grouped clip's trim drag that goes out and back leaves the group out of step (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-17, 0.36.10: a trim drag keeps its group as it was when it began (`MultiDrag::trim_origin`, `Session::group_snapshot`) and each frame works from there (`restore_clips`, then the group trim). Test: `issue344_a_trim_out_and_back_keeps_the_group`
- **Note:** earlier check, 2026-12-17: mutation: `restore_clips` doing nothing → the test fails (the drag's use of it by code review)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete `s.restore_clips(&self.multi_drag.trim_origin);` (and the snapshot at :4247, :4251): the drag is not exercised
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

### - [x] 356. Six new commands are on no menu and have no shortcut (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Effects Rack panel menu has Copy, Cut, Paste and Remove Effects, and the Diagnostics panel menu Scan and Repair All, run as commands.. Test: `issue356_rack_and_diagnostics_commands_are_on_a_menu`
- **Note:** earlier check, 2026-12-16: mutation: the Effects Rack panel menu without its four commands → `issue356_rack_and_diagnostics_commands_are_on_a_menu` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete the Diagnostics menu's Scan and Repair All entries: the test opens only the Effects Rack menu
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

### - [x] 432. Dragging keyframes past one another scrambles their curve handles (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): After a keyframe drag the keyframes are sorted with their handles (`keys::sort_keys_with_handles`).. Test: `issue432_reordered_keyframes_keep_their_handles`
- **Note:** earlier check, 2026-12-16: mutation: `sort_keys_with_handles` doing nothing → `issue432_reordered_keyframes_keep_their_handles` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `sort_keys_with_handles(env, hs);` -> `env.sort_by(|a, b| a.0.total_cmp(&b.0));`
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

### - [x] 458. The Windows title bar keeps its old colours after a Brightness or Saturation change (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The title bar's stored key is `theme::title_key` (theme, Brightness and Saturation bits), so a Brightness or Saturation change repaints it.. Test: `issue458_the_title_bar_follows_brightness_and_saturation`
- **Note:** earlier check, 2026-12-16: mutation: `title_key` of the theme alone → `issue458_the_title_bar_follows_brightness_and_saturation` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `title_key(theme_kind(), b, s)` -> `title_key(theme_kind(), 0.0, 1.0)` (Windows title bar)
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

### - [x] 544. Dragging a keyframe on a plug-in setting's lane can crash on a NaN range (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.12: A dragged keyframe's value is limited by `keys::fit_key_value` through `audio::fit`; `theme::knob_angle` refuses a NaN range too. Test: `issue544_a_nan_lane_range_never_panics`
- **Note:** earlier check, 2026-12-16: mutation: `fit_key_value` with `clamp` again → `issue544_a_nan_lane_range_never_panics` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `env[j] = (t, fit_key_value(v.kind, val));` -> `env[j] = (t, val);`: the keyframe drag is not exercised
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

### - [x] 562. preferences.json.bad is overwritten with the lossy text (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The preferences load keeps the file's own bytes in `.json.bad` (`prefs::keep_original`), not the text read from them.. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Note:** earlier check, 2026-12-16: mutation: `keep_original` writing the text read → `issue562_the_bad_copy_keeps_the_original_bytes` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `keep_original(&p, &text);` -> the old write of `text`: `prefs::load` returns defaults under `cfg!(test)`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

### - [x] 619. A damaged workspace weight no longer crashes but is never repaired (#449 in part) (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): When workspaces load, every kept layout's group weights that are not finite or past 100,000 become 1, and such column sizes 260 (`Workspaces::repair_weights`); fixed-size (negative) weights stay.. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Note:** earlier check, 2026-12-16: mutation: `Layout::repair_weights` keeping a damaged weight → `issue619_damaged_workspace_weights_are_repaired` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: delete `w.repair_weights();`: `Workspaces::load` returns the default under `cfg!(test)`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

### - [ ] 738. A trim drag still restores its old snapshot over other edits once the history is full (the rest of #733) (Medium)

- **Status:** Open
- **Found:** 2026-12-20, commit `d139ad76` (medium `/code-review` of 01e44090..d139ad76, part 1)
- **Note:** 2026-12-20: part 7 of the same review: `issue733_a_trim_drag_keeps_other_changes` calls `MultiDrag::trim_from` by hand with positions it picks (0, then 1); it never runs the drag in `ui_multi.rs` (the mouse-down snapshot, the per-frame calls passing `session_hist_pos`, the clear at the end) and never a right trim. This fix's test should drive left and right trim drags through the Multitrack harness with a real assistant edit and an Undo mid-drag

`src/ui_multi.rs:221`: `MultiDrag::trim_from` takes a new snapshot only when `hist_pos != trim_origin_at`. `session_hist_pos` is not a version number: once the history reaches `history_limit()`, `App::session_push` (`src/app.rs:3217`) drops the oldest entry and the position stays at limit-1; after an Undo followed by a new edit it also lands on the same position. Case: a long session with a full history; during a left trim of a grouped clip the assistant moves clip 2 of the group to 10 s (an "Assistant" step is pushed, the position does not change); on the next frame `restore_clips` puts clip 2's start back, and on release Trim Clip is pushed over it, so the move is lost.

**Fix:** Compare a counter that only goes up (bumped on every history push, Undo and Redo), or `s.hist_state()` / the session revision, instead of the position. **Test:** Fill the history to `history_limit()`, start a trim drag, push an assistant edit that moves a group peer, run one more drag frame: the move is kept.

### - [ ] 739. A right-edge trim drag puts back the whole volume and pan envelopes every frame (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `d139ad76` (medium `/code-review` of 01e44090..d139ad76, part 1)

`src/session.rs:1465`: `Session::restore_clips` copies `env`, `pan_env`, `curves.env_h` and `curves.pan_h` from the snapshot on every frame of every trim, though only a left trim (`shift_env`) changes them; a right trim (`trim_end_to`) never does. An envelope edit made during a right trim (an MCP keyframe add) is undone on the next frame whenever the snapshot is not taken again, which today happens when #738's check misses (full history). Unconfirmed as a separate path: every edit that reaches the session during a drag also moves the history.

**Fix:** Restore the envelopes only for a left trim, or re-apply the shift to the live envelopes instead of overwriting them. **Test:** With #738's setup, a right trim and a volume keyframe added mid-drag: the keyframe is kept.

### - [ ] 742. An Escape in a window over Preferences still cancels Preferences when the focus lies inside Preferences' rectangle (the rest of #731) (Medium)

- **Status:** Open
- **Found:** 2026-12-20, commit `68e1cd5d` (medium `/code-review` of 01e44090..d139ad76, part 6)

`src/prefs_ui.rs:463`: `focus_here` is true when last frame's focused widget's rect lies inside `prefs_window_rect`, whatever layer it belongs to. Case 1: Preferences open with the theme changed; the converter (opened from Preferences > Video, centred over it) or Help lies over Preferences; click into its folder or search field and press Escape: that window handles it, and Preferences takes the `escaped` path too, reverting the theme and closing. Case 2: the Video page's button that opens the converter keeps the focus; the Escape that closes the converter also cancels Preferences.

**Fix:** Decide by layer, not geometry: the focused widget's `LayerId` must be Preferences' own, and when craft's top layer is another window ignore `focus_here` (only `!open` or `tool_window_on_top` count). **Test:** Open Preferences, open the converter from it, focus a converter field (and, separately, leave focus on the opening button), send one Escape: Preferences stays open with its edits.

### - [ ] 743. With Preferences open, a track-header drag writes the settings file on every frame (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `68e1cd5d` (medium `/code-review` of 01e44090..d139ad76, part 6)

`src/prefs_ui.rs:321`: #732's merge calls `prefs::save(before)` on every frame in which a setting differs from the last frame. The Multitrack track-header drag (`src/ui_multi.rs:3779`) changes `prefs.track_header_w` every frame and itself saves only on release, so a 2 s drag with Preferences open makes about 120 atomic writes on the UI thread (stutter on a slow or redirected profile folder).

**Fix:** In the merge only fold the change into the copy and `prefs_before`; write `prefs_before` to disk where the other window saves (see #744). **Test:** With Preferences open, run several drag frames that change `track_header_w`: no save until release (count saves through a test hook).

### - [ ] 744. Other windows still save Preferences' unconfirmed edits; the file is corrected only on the next frame (the rest of #732) (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `68e1cd5d` (medium `/code-review` of 01e44090..d139ad76, part 6)

`src/prefs_ui.rs:316`: the converter, the snap popover (`src/ui_multi.rs:1615`), the shortcut sets, the console and others still call `prefs::save(&self.prefs)` while the live settings hold Preferences' uncommitted values; #732's merge rewrites the file with the confirmed settings only on a later Preferences frame. If AudioCraft quits or crashes before that frame, the file keeps the unconfirmed edit (e.g. a theme), and Cancel can no longer undo it after a restart.

**Fix:** A `save_confirmed` helper the writers call: with `prefs_edit` open it saves `prefs_before` with their field, otherwise `self.prefs`. **Test:** Open Preferences, change the theme, tick a snap option (one frame, no Preferences frame after): the file on disk has the old theme.

## Tests and startup (23: 6 Medium, 17 Low)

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

### - [x] 679. #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-16, 0.36.5: `private_test_dir` makes its folder in the first place whose every folder up to the root passes `trusted`'s rules (beside the test program, then `XDG_RUNTIME_DIR`, then `~/.cache`) and changes the permissions only of the two folders it makes and names, never of the place they are in; `issue642_test_decoder_folders_are_trusted` sets its stand-in to 0700. Test: the two tests under `umask 002` on Linux (not run here: Windows; the Linux build of the tests type-checks)
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:132` (`private_test_dir`) makes only its own two folders 0700, but `trusted()` also refuses a group-writable folder above them or a group-writable file. Under umask 002 (stock Fedora and Ubuntu desktops) cargo's folders are 0775 and the stand-in 0664, so `issue642_test_decoder_folders_are_trusted` and `item194_a_world_writable_decoders_folder_lists_nothing` fail. `:123`: when `current_exe()` fails, the fallback chmods the temp folder itself to 0700 (run as root without /proc, `/tmp` loses its sticky bit).

**Fix:** Pick a folder whose every ancestor passes (check with `trusted_by`, else skip with a note), chmod the stand-in, and never chmod a folder the helper didn't create. **Test:** Run both tests under `umask 002` on Linux.

### - [x] 713. item194's rewrite tests its own closure, not `converter::downloaded` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-16, 0.36.7: `converter::downloaded` searches through `converter::found_in(folder)` (the trust filter on the found program), which item194 now calls. Test: `item194_a_world_writable_decoders_folder_lists_nothing` (Unix only: to be run on Linux; the Linux build of the tests type-checks)
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/tests_review.rs:2723` tests `exe_below(&d, 3).filter(trusted)`; nothing non-ignored calls `downloaded()` (`converter.rs:390`) or `current_ffmpeg()`. Removing `.filter(trusted)` from `downloaded` stays green.

**Fix:** Give the search a root parameter (`downloaded_in(root, b)`) or use the `cfg(test)` install root of #702, and call the real function. **Test:** Item194 fails with the filter removed.

### - [x] 719. `--bench -V` takes the flag as the output name, and #435's test can't catch a revert (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-16, 0.36.6: `optional_value` refuses any word starting with `-`, so `--bench -V` prints the version. Test: `arg_tests::issue435_bench_never_takes_an_option_as_its_file` (now with `-V`; it fails with the old check). Still open: main's option loop is not a pure `parse_args` yet, so a revert of the loop itself (to `args.next()`) is not caught
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/main.rs:244` (`optional_value`) refuses only words starting with `--`, so `--bench -V` writes -V.md/-V.tsv instead of printing the version. `:672`: the test calls only `optional_value` and `check_args`, but the bug lived in main's loop (`:331`); reverting it to `args.next()` stays green.

**Fix:** Refuse any word starting with `-`; move main's option loop into a pure `parse_args` and test that. **Test:** `optional_value(Some("-V"))` is None; `parse_args(["--bench", "--demo"])` keeps `--demo` a flag.

### - [ ] 737. 26 fixes' tests pass with their fix undone: they test a helper, not the code that uses it (Medium)

- **Status:** Open
- **Found:** 2026-12-18, reading check of the builder's proofs at `8b54cac2` (three read-only agents)
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: 25 of the 27 undos listed on 2026-12-18 left their item's test green, as did #730's drag call (#511 needed a static flag to compile); each item is back in this list as Fixed in part, see #737. #530 is proven after all (`issue665_a_played_fade_follows_the_smoothing_setting` fails). #523 could not be undone in a test (the file dialog can't run in one) and stays in FIXED.md, its call sites untested.

Each fix below is in the code, but its named test still passes with the undo given (the test calls a helper, or its checks hold without the fix), so the fix is unproven where it matters:

- **#344** (`src/ui_multi.rs:4625, :4634`): delete `s.restore_clips(&self.multi_drag.trim_origin);` (and the snapshot at :4247, :4251): the drag is not exercised.
- **#356** (`src/theme.rs:2719-2720`): delete the Diagnostics menu's Scan and Repair All entries: the test opens only the Effects Rack menu.
- **#373** (`src/peakcache.rs:28`): `cache_file_with(path, crate::prefs::clip_float_on_open())` -> `cache_file_with(path, false)`.
- **#397** (`src/mcp.rs:377`): `!local_name(o, port, true)` -> `o != "null" && !local_name(o, port, true)`: the test calls `local_name` only.
- **#409** (`src/video.rs:623`): `if export_reads_its_target(video, out) {` -> `if false {`: no test reaches the refusal in `mux_audio_with`.
- **#424** (`src/tract.rs:817`): `phase = advance_phase(phase, f0 * dt);` -> `phase += f0 * dt; if phase >= 1.0 { phase -= 1.0; }`: rendering isn't run.
- **#432** (`src/keys.rs:968`): `sort_keys_with_handles(env, hs);` -> `env.sort_by(|a, b| a.0.total_cmp(&b.0));`.
- **#458** (`src/theme.rs:3336`): `title_key(theme_kind(), b, s)` -> `title_key(theme_kind(), 0.0, 1.0)` (Windows title bar).
- **#501** (`src/mcp.rs:2202`): insert `s.touch();` before `self.session_push("Assistant: Keyframe Curve")`: `set_curve` is untested.
- **#510** (`src/ffmpeg.rs:177`): `VERSION_OUTPUT_CAP` -> `usize::MAX`: the test calls `read_capped` only.
- **#511** (`src/converter.rs:533`): pass `&AtomicBool::new(false)` instead of `cancel` to `install_verified`: the real download path isn't tested.
- **#516** (`src/relink.rs:441`): `if taken.iter().any(..same_path(t, &p)) {` -> `if false {`: only `finish_relink` is tested.
- **#529** (`src/dsp.rs:6791`): `move_curve_point(points, i, from_px(q));` -> `points[i] = from_px(q);`: the drag handler is not exercised.
- **#532** (`src/rack.rs:914, :1534`): delete `picks_after_move(..)` in `rack_slot_moved` or `picks_after_remove(..)` on Remove: the tests never set `rack_picked`.
- **#533** (`src/rack.rs:984, :1300`): `free_preset_name(..)` -> `format!("{ename} {}", n + 1)` at both call sites.
- **#536** (`src/dsp.rs:3714`): `ch |= fit_phase_points(points, *range360);` -> `let _ = fit_phase_points(..);`: the dialog's drawing isn't run.
- **#544** (`src/keys.rs:964`): `env[j] = (t, fit_key_value(v.kind, val));` -> `env[j] = (t, val);`: the keyframe drag is not exercised.
- **#562** (`src/prefs.rs:714`): `keep_original(&p, &text);` -> the old write of `text`: `prefs::load` returns defaults under `cfg!(test)`.
- **#566** (`src/bench.rs:140-141`): `with_suffix(out, ..)` -> `out.with_extension(..)`: the bench run isn't exercised.
- **#604** (`src/filecmds.rs:1051-1054`): the `self.session_hist` source of `later` -> `std::iter::empty::<u64>()`: only the copied-clip half is tested.
- **#619** (`src/workspace.rs:753`): delete `w.repair_weights();`: `Workspaces::load` returns the default under `cfg!(test)`.
- **#678** (`src/converter.rs:315, ffmpeg.rs:411`): `error_tail(&mut e)` -> a plain `read_to_string`: the fake FFmpeg's error text is ASCII.
- **#680** (`src/converter.rs:408`): `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only.
- **#696** (`src/converter.rs:1288`): delete `let _running = RunCount::new();`: the test makes its own `RunCount`.
- **#699** (`src/converter.rs:1320 / :250`): `let copy_picture = false;`: the test passes `copy_picture` into `ffmpeg_args` itself.
- **#730** (`src/rack.rs:1524`): removing the drag release's call `self.rack_slot_moved(t, from, dest);` (`rack.rs:1524`): the test calls `rack_slot_moved` itself.

**Fix:** for each, a test that drives the code path the fix is in (the app method, the dialog or drag through the headless harness), or move that logic into a function the test calls. **Test:** each undo listed fails its item's test.

### - [x] 710. `looks_runnable`, the guard against Windows' 16-bit box, lost its only test (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: `looks_runnable` has its test back: a text file, a cut-off header and a missing PE signature named .exe are refused on Windows; `stand_in_program()`, the running program and a .cmd are accepted. Nothing is run. Test: `issue710_only_real_windows_programs_look_runnable`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: mutation: `looks_runnable` always true → the test fails (Windows)
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/ffmpeg.rs:26`: issue377 was deleted; `looks_runnable` still guards `probe_version` and `check_ffmpeg`, but no test calls it (on Linux `a_chosen_file_that_is_not_ffmpeg_is_refused` stops at `trusted` first). Making it always true keeps the suite green. The deleted item197 and item300 guarded the old selection checks (#668).

**Fix:** Restore the asserts. **Test:** A text ffmpeg.exe is refused; `stand_in_program()` and `current_exe()` are accepted.

### - [x] 716. A non-UTF-8 command-line argument crashes startup (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-15, 0.36.2: `main` takes its arguments with `args_os` (`arg_pairs`: each with its text for the options), and file arguments keep their bytes; `app.rs` reads its own option names the same way. Test: `issue716_a_non_unicode_argument_is_kept`
- **Note:** 2026-12-18: put back from FIXED.md: the fixer validated it in the same session it was fixed (the person's rule: the session that fixes an issue only marks it Fixed; a separate check moves it). The fixer's own check, not a validation: code review: no `std::env::args()` is left in src/; the test checks that a non-Unicode argument keeps its path (the parse loop itself is not under test)
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))

`src/main.rs:149` (`attach_console_for_output`), `:265`, `:271`: `std::env::args()` panics on an argument that isn't valid Unicode, which also makes FIXED #68 unreachable from the command line. Example: on Linux, double-clicking `caf\xe9.wav` (Exec=audiocraft %F) exits with a panic before any window.

**Fix:** Use `args_os()` and keep file arguments as `OsString`/`PathBuf`. **Test:** A pure `parse_args` over `OsString` returns that path.

### - [x] 730. No test covers the drag that moves an open Rack Effect window with its effect (the rest of #707) (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-17, 0.36.11: the drag's release runs `App::rack_slot_moved` (selected slot, picks, windows). Test: `issue730_the_drag_moves_the_open_window`
- **Note:** earlier check, 2026-12-17: mutation: the window moves removed from `rack_slot_moved` → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: removing the drag release's call `self.rack_slot_moved(t, from, dest);` (`rack.rs:1524`): the test calls `rack_slot_moved` itself
- **Found:** 2026-12-17, mutation check of nine 0.36.2-0.36.4 fixes in a copy of main at `4e66f1e2`

### - [ ] 745. No test runs a video's sound decode through `decode_sound`'s cap (the rest of #689) (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `1f0828b8` (medium `/code-review` of 01e44090..d139ad76, part 7)

`src/movie.rs:947`: #728's `DECODED` counter proves that `audio::load_limited` stops at a cap it is given, but the test passes the cap itself; #689's fix is the cap at the real call site, `Movie::decode_sound` (`src/movie.rs:469`, `Some((most_secs * rate) as usize)`). Changing that back to `None` decodes all of a 12-hour soundtrack under a 10 s video again, and the test stays green.

**Fix:** Test through `decode_sound`. **Test:** a small MP4 (or MKV/Ogg) fixture whose sound runs past its claimed length; `decode_sound` leaves `DECODED` within a block of the claimed length plus margin; fails with the call site's cap removed.

### - [ ] 746. No test runs the Rack Effect window's own preset list (the rest of #703) (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `1f0828b8` (medium `/code-review` of 01e44090..d139ad76, part 7)

`src/rack.rs:956`: `issue729_the_preset_list_holds_only_the_effects_own` calls `rack::presets_for` directly; the window (`rack_windows`) is never run, so its call could go back to filtering presets by name (#703) with the suite green.

**Fix:** Drive the window, or move what it lists into a function the window and a test both call with the slot's effect. **Test:** a CraftLibs effect and a native one of the same name, a preset saved for each; the window offers only the slot's own; fails with the name filter back.

## Build and release (4: 4 Low)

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

## Code quality (3: 3 Low)

### - [ ] 479. Every clip header with a long name lays its name out several times each frame (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Re-checked:** 2026-12-17, still present (`fit_end` lays out per search step) (high review of part 6)

`src/ui_multi.rs:842` (`fit_end`, 0.29.1) searches by halving and builds a String and a galley at each step, for every visible clip whose name doesn't fit, on every repaint (about log2(length)+2 layouts per clip). egui caches galleys, so the cost is hashing and allocation, but a zoomed-out session with hundreds of clips pays it each frame (REVIEW.md part 6: slow work every frame).

**Fix:** remember the shortened name per clip keyed by (name, width rounded) in `ui.data`. **Test:** none (performance).

### - [x] 566. `--bench` output names lose a dotted part, and the docs promise a mixdown row (Low)

- **Status:** Fixed in part, see #737
- **Fixed:** 2026-12-13, 0.32.13: `bench::with_suffix` adds `.md`/`.tsv` to the name as given; the docs no longer promise a mixdown row. Test: `issue566_bench_names_keep_their_dotted_parts`
- **Note:** earlier check, 2026-12-16: mutation: `with_suffix` through `with_extension` again → `issue566_bench_names_keep_their_dotted_parts` fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `with_suffix(out, ..)` -> `out.with_extension(..)`: the bench run isn't exercised
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

### - [ ] 741. `rack_windows` lost its doc comment to the new `rack_slot_moved` (Low)

- **Status:** Open
- **Found:** 2026-12-20, commit `68e1cd5d` (own read behind the medium `/code-review` of 01e44090..d139ad76, part 5)

`src/rack.rs:908`: 0.36.11 put `rack_slot_moved` between `/// Floating "Rack Effect" window for one slot.` and `rack_windows`, so the new function's doc starts with that line and `rack_windows` has none.

**Fix:** Move the line back above `rack_windows`. **Test:** none (a comment; checked by reading).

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
