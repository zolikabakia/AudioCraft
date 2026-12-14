# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-14: 262 open issues** (1 High, 45 Medium, 216 Low; 145 open, 27 fixed in part, 90 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 352 | Audio engine | Medium | Live automation of effects that hold lists still copies them on the audio thread | Fixed in part | 2026-12-08 | 2026-12-09 |
| 368 | Audio engine | Medium | Extra output devices still wait on the engine lock without a limit | Fixed in part | 2026-12-08 | 2026-12-09 |
| 483 | Audio engine | Low | On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end | Open | 2026-12-09 |  |
| 487 | Audio engine | Medium | With a track on a hardware output pair, every pre-roll block allocates on the audio thread | Fixed in part | 2026-12-09 | 2026-12-09 |
| 593 | Audio engine | Low | A lost rebuild answer can freeze a list effect's automation (to confirm) | Open | 2026-12-09 |  |
| 647 | Audio engine | Medium | Long or multichannel files never read their peak cache back, so every open rebuilds and rewrites it | Open | 2026-12-14 |  |
| 651 | Audio engine | Medium | A file with more than 256 channels gets no overview, and every repaint reads every sample | Open | 2026-12-14 |  |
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
| 384 | Security and network | Low | A decoder download has no size or total-time limit | Fixed | 2026-12-08 | 2026-12-13 |
| 385 | Security and network | Low | A hash-only line in a checksum list is taken for any file | Fixed | 2026-12-08 | 2026-12-13 |
| 506 | Security and network | Low | A file double-clicked while AudioCraft closes can be lost | Open | 2026-12-09 |  |
| 508 | Security and network | Low | instance.json (token and proof) can be written outside the private folder | Open | 2026-12-09 |  |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Open | 2026-12-09 |  |
| 510 | Security and network | Low | A decoder probed for its version can fill memory | Fixed | 2026-12-09 | 2026-12-13 |
| 511 | Security and network | Low | Cancel doesn't stop a decoder download while it unpacks | Open | 2026-12-09 |  |
| 515 | Security and network | Low | Locate... in Relink Media touches a network path from the session | Open | 2026-12-09 |  |
| 668 | Security and network | Medium | Convert runs the saved FFmpeg without the checks it makes when one is chosen | Open | 2026-12-14 |  |
| 672 | Security and network | Medium | The one-hour download cap makes the Windows FFmpeg impossible to download on a slow line | Open | 2026-12-14 |  |
| 673 | Security and network | Low | The FFmpeg download loop never ends if curl's status can't be read | Open | 2026-12-14 |  |
| 674 | Security and network | Low | On Unix, curl, tar and xdg-open come from the first PATH folder that has them, with no trust check | Open | 2026-12-14 |  |
| 675 | Security and network | Low | A program that answers one byte at a time can hold a new start for minutes (the rest of #354) | Open | 2026-12-14 |  |
| 677 | Security and network | Low | The download's size cap doesn't stop a stream without a length on curl before 8.4 | Open | 2026-12-14 |  |
| 681 | Security and network | Low | `read_capped` takes an interrupted read for the end of the output | Open | 2026-12-14 |  |
| 704 | Security and network | Low | On Linux and macOS, Generate Speech starts espeak and flite by bare name | Open | 2026-12-14 |  |
| 391 | MCP | Low | get_changes misses edits once a file's history is full | Fixed in part | 2026-12-08 | 2026-12-12 |
| 392 | MCP | Low | At "Navigate & play" the assistant can change the saved session through the metronome | Fixed | 2026-12-08 | 2026-12-12 |
| 393 | MCP | Low | The Allow window promises Ctrl+Z for commands that have no undo | Fixed | 2026-12-08 | 2026-12-12 |
| 395 | MCP | Low | get_changes can drop changes without saying so | Fixed | 2026-12-08 | 2026-12-12 |
| 396 | MCP | Low | add_clip can make a 257th track, and moving or removing a clip ignores its group | Fixed | 2026-12-08 | 2026-12-12 |
| 397 | MCP | Low | The MCP server accepts `Origin: null` | Fixed | 2026-12-08 | 2026-12-12 |
| 398 | MCP | Low | A failed MCP server start is retried every frame | Fixed | 2026-12-08 | 2026-12-12 |
| 494 | MCP | Low | Automation on a plug-in setting is limited to 0 up to its current value | Open | 2026-12-09 |  |
| 495 | MCP | Low | At "Navigate & play", an assistant can make undo steps and drop the person's Redo through view.volume_automation | Fixed | 2026-12-09 | 2026-12-12 |
| 496 | MCP | Low | The Allow window promises Ctrl+Z for Waveform marker and rack commands that have no undo | Fixed | 2026-12-09 | 2026-12-12 |
| 499 | MCP | Low | A request found stale near the time limit gets an empty 202 and the assistant waits for ever | Fixed | 2026-12-09 | 2026-12-12 |
| 500 | MCP | Low | The Origin check accepts a local origin with no port | Fixed | 2026-12-09 | 2026-12-12 |
| 501 | MCP | Low | set_automation and set_curve mark the session changed when nothing changed | Fixed | 2026-12-09 | 2026-12-12 |
| 502 | MCP | Low | Requests queued when MCP settings change are told "did not answer in time" | Fixed | 2026-12-09 | 2026-12-12 |
| 596 | MCP | Low | `clip: null` and `to_track: null` are now refused | Open | 2026-12-09 |  |
| 597 | MCP | Low | A lane on a setting with a non-finite range gets "the effect is no longer there" | Fixed | 2026-12-09 | 2026-12-12 |
| 353 | Files: open, import, export | Medium | Relinking to a file that is already open makes no undo step | Fixed in part | 2026-12-08 | 2026-12-09 |
| 369 | Files: open, import, export | Medium | Building waveform peaks for a long file can start hundreds of threads and crash | Fixed in part | 2026-12-08 | 2026-12-09 |
| 373 | Files: open, import, export | Low | Cached peaks ignore the "clip float files on open" setting | Fixed | 2026-12-08 | 2026-12-12 |
| 408 | Files: open, import, export | Low | A .sesx save lowers envelope volumes above +6 dB without a word | Fixed | 2026-12-08 | 2026-12-12 |
| 409 | Files: open, import, export | Low | A video export can write over the source video it is reading | Fixed | 2026-12-08 | 2026-12-12 |
| 410 | Files: open, import, export | Low | An import can stay "loading" for ever when reading its metadata panics | Fixed | 2026-12-08 | 2026-12-12 |
| 411 | Files: open, import, export | Low | On Unix, opening a session that is a FIFO or device never finishes | Fixed | 2026-12-08 | 2026-12-12 |
| 412 | Files: open, import, export | Low | Revert to Saved keeps the old sample type and markers, and decodes on the interface thread | Fixed in part | 2026-12-08 | 2026-12-12 |
| 491 | Files: open, import, export | Low | Converting to a much lower sample rate aliases | Open | 2026-12-09 |  |
| 516 | Files: open, import, export | Low | Relinking two missing files with the same name links both to one disk file | Fixed | 2026-12-09 | 2026-12-12 |
| 521 | Files: open, import, export | Medium | Close Unused Media closes files that undo steps still need | Fixed in part | 2026-12-09 | 2026-12-09 |
| 522 | Files: open, import, export | Medium | A session with millions of keyframes runs AudioCraft out of memory when opened | Fixed in part | 2026-12-09 | 2026-12-09 |
| 523 | Files: open, import, export | Low | Insert Files and Open Append open their dialog showing only session files | Fixed | 2026-12-09 | 2026-12-12 |
| 524 | Files: open, import, export | Low | With Native preview, a video claiming a huge width makes a gigabyte frame per request | Fixed | 2026-12-09 | 2026-12-12 |
| 590 | Files: open, import, export | Low | Every AIFF and FLAC file opens as 32-bit, whatever its depth | Fixed | 2026-12-09 | 2026-12-12 |
| 599 | Files: open, import, export | Medium | Opening a session cuts automation past 20,000 keyframes | Fixed in part | 2026-12-09 | 2026-12-10 |
| 602 | Files: open, import, export | Low | A copied clip can paste back silent after a relink or Close Unused Media | Fixed | 2026-12-09 | 2026-12-12 |
| 604 | Files: open, import, export | Low | Close Unused Media keeps files that undo steps use without saying so | Fixed | 2026-12-09 | 2026-12-12 |
| 605 | Files: open, import, export | Low | The .sesx own-file marker resets to false instead of the earlier value | Fixed | 2026-12-09 | 2026-12-12 |
| 606 | Files: open, import, export | Low | Automation lanes for effects past slot 64 stay after the rack is cut (to confirm) | Fixed | 2026-12-09 | 2026-12-12 |
| 646 | Files: open, import, export | High | Saving a file with more than two channels as MP3 or M4A keeps only channels 1-2 and marks it saved | Open | 2026-12-14 |  |
| 648 | Files: open, import, export | Medium | Saving a large AIFF needs two to four times its size in memory and can abort AudioCraft | Open | 2026-12-14 |  |
| 649 | Files: open, import, export | Medium | M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look | Open | 2026-12-14 |  |
| 650 | Files: open, import, export | Medium | MP3 and AAC exports at rates the Export dialog offers fail, and only after the whole render | Open | 2026-12-14 |  |
| 652 | Files: open, import, export | Medium | Saving to a .aac path writes an MP4 container under the .aac name | Open | 2026-12-14 |  |
| 654 | Files: open, import, export | Low | Saving 32-bit float WAV panics if a channel is shorter than the first (hardening) | Open | 2026-12-14 |  |
| 656 | Files: open, import, export | Low | AAC exports are rounded to whole milliseconds | Open | 2026-12-14 |  |
| 657 | Files: open, import, export | Low | MP3 exports write the full date into ID3v2.3 TYER, which takes only a year | Open | 2026-12-14 |  |
| 658 | Files: open, import, export | Low | An M4A tag value over 65,535 bytes gets a wrapped length | Open | 2026-12-14 |  |
| 659 | Files: open, import, export | Low | The MP3 Info/LAME frame uses a compact layout and leaves its CRCs at 0 (unconfirmed) | Open | 2026-12-14 |  |
| 664 | Files: open, import, export | Low | `mp3_info_frame` panics on a free-format first frame (hardening) | Open | 2026-12-14 |  |
| 669 | Files: open, import, export | Medium | Each unreadable file opened starts FFmpeg on the window thread, even with the converter already open | Open | 2026-12-14 |  |
| 670 | Files: open, import, export | Medium | The `-encoders` call that starts a conversion has no time limit, output cap or Cancel | Open | 2026-12-14 |  |
| 671 | Files: open, import, export | Medium | The converter window looks up FFmpeg on the window thread every second, back to back when the lookup is slow | Open | 2026-12-14 |  |
| 678 | Files: open, import, export | Low | FFmpeg's error output is read without a cap or deadline, and lost on one non-UTF-8 byte | Open | 2026-12-14 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Open | 2026-12-14 |  |
| 683 | Files: open, import, export | Medium | Export Video with Mix shows the wrong part of the picture, or none, when the cut starts after the first key-frame interval | Open | 2026-12-14 |  |
| 684 | Files: open, import, export | Medium | A portrait phone video exported with the mix comes out sideways or upside down | Open | 2026-12-14 |  |
| 685 | Files: open, import, export | Medium | A crafted MP4 edit list overflows the time arithmetic and panics the everyday (dev) build | Open | 2026-12-14 |  |
| 686 | Files: open, import, export | Medium | A CraftLibs decoder panic on a damaged video can end AudioCraft or leave its import stuck (unconfirmed) | Open | 2026-12-14 |  |
| 687 | Files: open, import, export | Medium | Add Files or Add Folder in Convert Unsupported Files freezes AudioCraft, possibly for minutes | Open | 2026-12-14 |  |
| 688 | Files: open, import, export | Medium | Playing a large MPEG-TS, MKV/WebM or Ogg video shows no picture and keeps starting whole-file reads | Open | 2026-12-14 |  |
| 689 | Files: open, import, export | Medium | A video whose sound runs far past its claimed length fills memory again (#406 is back) | Open | 2026-12-14 |  |
| 690 | Files: open, import, export | Medium | Cancelling a video import doesn't stop its sound decode for MP4, MOV, MKV, WebM and Ogg | Open | 2026-12-14 |  |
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
| 709 | Files: open, import, export | Medium | A video's sound rate is no longer bounded, and its padding can abort AudioCraft (FIXED #230 is back) | Open | 2026-12-14 |  |
| 711 | Files: open, import, export | Low | The AVI/MPEG sound loop grows its channels without reserving, against FIXED #317's rule | Open | 2026-12-14 |  |
| 724 | Files: open, import, export | Low | An old preferences file loaded the lenient way loses its FFmpeg path | Open | 2026-12-14 |  |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 364 | Effects and plug-ins | Low | Rack effect windows copy the slot and take the engine lock every frame for every effect | Open | 2026-12-08 |  |
| 365 | Effects and plug-ins | Low | The Effect dialog never clears the readings it shows | Open | 2026-12-08 |  |
| 416 | Effects and plug-ins | Medium | Automating a delay time resizes delay lines on the audio thread | Fixed in part | 2026-12-08 | 2026-12-09 |
| 418 | Effects and plug-ins | Low | Chorus/Flanger, Analog Delay and Phaser tails sink into denormals | Fixed | 2026-12-08 | 2026-12-13 |
| 420 | Effects and plug-ins | Low | At low sample rates the Phaser goes unstable and silences the chain after it | Fixed | 2026-12-08 | 2026-12-13 |
| 421 | Effects and plug-ins | Low | An extreme EQ gain makes a band go silent for good | Fixed | 2026-12-08 | 2026-12-13 |
| 423 | Effects and plug-ins | Low | The Multiband Compressor leaves channels past the 8th unprocessed | Fixed | 2026-12-08 | 2026-12-13 |
| 424 | Effects and plug-ins | Low | Vocal Tract's glottal phase runs away at very high pitch | Fixed | 2026-12-08 | 2026-12-13 |
| 476 | Effects and plug-ins | Low | The EQ graph no longer labels 60, 80 and 90 Hz, even where they fit | Open | 2026-12-08 |  |
| 477 | Effects and plug-ins | Low | A guide name moved left of its line can run past the graph's left edge | Open | 2026-12-08 |  |
| 527 | Effects and plug-ins | Medium | Opening the Parametric EQ cuts band gains beyond ±15 dB and frequencies above 22 kHz | Fixed in part | 2026-12-09 | 2026-12-09 |
| 528 | Effects and plug-ins | Medium | Automating a reverb's Decay or Pre-delay rebuilds it at every step, cutting its tail | Fixed in part | 2026-12-09 | 2026-12-09 |
| 529 | Effects and plug-ins | Low | In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead | Fixed | 2026-12-09 | 2026-12-13 |
| 530 | Effects and plug-ins | Low | With "Smooth curves through fade points" off, fades with points still curve | Fixed | 2026-12-09 | 2026-12-13 |
| 531 | Effects and plug-ins | Low | Opening a plug-in's Generic Controls nudges its values and marks the session changed | Open | 2026-12-09 |  |
| 532 | Effects and plug-ins | Low | After reordering or removing a rack slot, the multi-pick points at other effects | Fixed | 2026-12-09 | 2026-12-13 |
| 533 | Effects and plug-ins | Low | A new preset can get the name of an existing one | Fixed | 2026-12-09 | 2026-12-13 |
| 534 | Effects and plug-ins | Low | Bypassing a plug-in from the Plug-ins panel can't be undone | Fixed | 2026-12-09 | 2026-12-13 |
| 535 | Effects and plug-ins | Low | Vocal Tract says "igh" words as "ei" | Fixed | 2026-12-09 | 2026-12-13 |
| 536 | Effects and plug-ins | Low | Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change | Fixed | 2026-12-09 | 2026-12-13 |
| 609 | Effects and plug-ins | Low | Opening the Parametric EQ now cuts 21.6-22 kHz at 44.1 kHz, and still cuts gains beyond ±96 dB (#527 in part) | Open | 2026-12-09 |  |
| 610 | Effects and plug-ins | Low | rack_set's by-place fallback can put a removed effect's lanes on another effect | Fixed | 2026-12-09 | 2026-12-13 |
| 703 | Effects and plug-ins | Medium | A CraftLibs effect's Rack Effect window offers the native effect of the same name as its (Default), and its presets | Open | 2026-12-14 |  |
| 705 | Effects and plug-ins | Low | An absurd Multiband Compressor makeup or Amplify gain silences every effect after it until playback stops | Open | 2026-12-14 |  |
| 706 | Effects and plug-ins | Low | A filter band with an absurd Q from a session rings for ever (unconfirmed) | Open | 2026-12-14 |  |
| 707 | Effects and plug-ins | Medium | After an effect is dragged to another slot, its open Rack Effect window edits whatever moved into the old slot | Open | 2026-12-14 |  |
| 344 | Interface | Low | A grouped clip's trim drag that goes out and back leaves the group out of step | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 349 | Interface | Low | Importing a shortcut set can take a command's shortcut away | Fixed | 2026-12-08 | 2026-12-12 |
| 355 | Interface | Low | Diagnostics' Mark Audio adds markers Undo can't take away | Fixed | 2026-12-08 | 2026-12-12 |
| 356 | Interface | Low | Six new commands are on no menu and have no shortcut | Fixed | 2026-12-08 | 2026-12-12 |
| 426 | Interface | Medium | Undo after Convert Sample Type keeps the new bit depth | Fixed in part | 2026-12-08 | 2026-12-09 |
| 427 | Interface | Low | The Media Browser hides most session files | Fixed | 2026-12-08 | 2026-12-12 |
| 428 | Interface | Low | Rename Track and Rename Marker apply to whatever is at the old index | Fixed | 2026-12-08 | 2026-12-12 |
| 430 | Interface | Low | Deleting a track from its header menu draws and hit-tests the rest of that frame against the wrong rows | Open | 2026-12-08 |  |
| 431 | Interface | Low | The Media Browser reads folders on the interface thread and never retries a failed one | Open | 2026-12-08 |  |
| 432 | Interface | Low | Dragging keyframes past one another scrambles their curve handles | Fixed | 2026-12-08 | 2026-12-12 |
| 446 | Interface | Low | A panel dragged from a one-panel float onto a later float lands in its default spot | Open | 2026-12-08 |  |
| 449 | Interface | Medium | Dragging a splitter can crash on a damaged workspace weight | Fixed in part | 2026-12-08 | 2026-12-09 |
| 451 | Interface | Medium | Esc anywhere in Preferences cancels the whole window | Fixed in part | 2026-12-08 | 2026-12-09 |
| 453 | Interface | Low | A docked Mixer panel's menu can't close, undock or move it | Open | 2026-12-08 |  |
| 454 | Interface | Low | Space and Enter releases are dropped even when their press wasn't taken | Fixed | 2026-12-08 | 2026-12-12 |
| 455 | Interface | Low | Save All in the Save Changes question closes nothing outside quitting or Close | Fixed | 2026-12-08 | 2026-12-12 |
| 456 | Interface | Low | A time display picked from the Selection/View panel menu doesn't stick | Fixed | 2026-12-08 | 2026-12-12 |
| 457 | Interface | Low | Zoom Out (Amplitude) stops at different limits depending on where it's clicked | Fixed | 2026-12-08 | 2026-12-12 |
| 458 | Interface | Low | The Windows title bar keeps its old colours after a Brightness or Saturation change | Fixed | 2026-12-08 | 2026-12-12 |
| 459 | Interface | Low | Audio Hardware's "Auto-scroll during playback" ignores Cancel and is never saved | Fixed | 2026-12-08 | 2026-12-12 |
| 460 | Interface | Low | Some panel layout changes aren't kept across a restart | Fixed | 2026-12-08 | 2026-12-12 |
| 461 | Interface | Low | The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing | Open | 2026-12-08 |  |
| 475 | Interface | Low | A Rack Effect window taller than the screen can no longer be shrunk | Fixed | 2026-12-08 | 2026-12-13 |
| 478 | Interface | Low | A clip name with leading spaces can be shortened to a bare "…" | Fixed | 2026-12-08 | 2026-12-13 |
| 538 | Interface | Medium | On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) | Fixed in part | 2026-12-09 | 2026-12-09 |
| 542 | Interface | Medium | A zero-length Waveform selection counts as the whole file | Fixed in part | 2026-12-09 | 2026-12-09 |
| 544 | Interface | Low | Dragging a keyframe on a plug-in setting's lane can crash on a NaN range | Fixed | 2026-12-09 | 2026-12-13 |
| 546 | Interface | Low | Import Markers in the Waveform editor makes no undo step | Fixed | 2026-12-09 | 2026-12-13 |
| 547 | Interface | Low | Moving, duplicating or adding tracks leaves the rack's multi-pick on the old track index | Fixed | 2026-12-09 | 2026-12-12 |
| 548 | Interface | Low | Keys test the Effects Rack's place from two frames back | Fixed | 2026-12-09 | 2026-12-12 |
| 549 | Interface | Low | Ctrl+V over the rack with no rack shown does nothing and says nothing | Fixed | 2026-12-09 | 2026-12-12 |
| 553 | Interface | Low | Edit Original in the clip's right-click menu does nothing | Fixed | 2026-12-09 | 2026-12-13 |
| 555 | Interface | Low | Snapping choices in the Multitrack Tools dropdown are lost at the next start | Fixed | 2026-12-09 | 2026-12-13 |
| 556 | Interface | Medium | With the pitch display open, every edit starts another whole-file pitch analysis that is never stopped | Fixed in part | 2026-12-09 | 2026-12-09 |
| 557 | Interface | Low | The pitch display and spectrogram can show another file's result | Fixed in part | 2026-12-09 | 2026-12-12 |
| 558 | Interface | Low | Each visible grouped clip rebuilds the group numbers every frame | Fixed | 2026-12-09 | 2026-12-13 |
| 559 | Interface | Medium | Closing the Track EQ without a change renames the last undo step, and Undo then undoes it | Fixed in part | 2026-12-09 | 2026-12-09 |
| 560 | Interface | Low | The Mixer's R button arms a track with no input | Fixed | 2026-12-09 | 2026-12-13 |
| 561 | Interface | Low | A free-space query that hangs stops the disk readout for the rest of the session | Open | 2026-12-09 |  |
| 562 | Interface | Low | preferences.json.bad is overwritten with the lossy text | Fixed | 2026-12-09 | 2026-12-12 |
| 565 | Interface | Low | A lasso drawn along 0 Hz on the linear scale adds no points | Open | 2026-12-09 |  |
| 617 | Interface | Low | Internal and assistant copies overwrite the system clipboard with a note | Open | 2026-12-09 |  |
| 618 | Interface | Low | On Windows, rebuilt clipboard chords drop or replace modifiers | Open | 2026-12-09 |  |
| 619 | Interface | Low | A damaged workspace weight no longer crashes but is never repaired (#449 in part) | Fixed | 2026-12-09 | 2026-12-12 |
| 620 | Interface | Low | Match Loudness can show a stale measurement | Fixed | 2026-12-09 | 2026-12-12 |
| 621 | Interface | Low | A pitch analysis runs on after the pitch display is closed (#556 in part) | Fixed | 2026-12-09 | 2026-12-12 |
| 629 | Interface | Low | Generate Speech can add the wrong text as a file, or drop an Add | Open | 2026-12-09 |  |
| 631 | Interface | Low | Export Video with Mix freezes the window while it mixes the session | Open | 2026-12-09 |  |
| 632 | Interface | Low | With Spline Curves on, a long envelope slows every frame quadratically | Open | 2026-12-09 |  |
| 635 | Interface | Low | Properties' clip Start, Offset and Duration ignore groups and the source length | Open | 2026-12-09 |  |
| 636 | Interface | Low | Export Video with Mix can replace an existing video without asking | Open | 2026-12-09 |  |
| 639 | Interface | Low | The Effects menu shows fixed shortcut text | Open | 2026-12-09 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 434 | Tests and startup | Low | On Windows `audiocraft --bench` prints nothing | Fixed | 2026-12-08 | 2026-12-13 |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Fixed in part | 2026-12-08 | 2026-12-13 |
| 440 | Tests and startup | Low | Two relink race tests can pass without the race happening | Open | 2026-12-08 |  |
| 441 | Tests and startup | Low | `item34_effect_settings_from_outside_are_safe` can't fail if its JSON stops parsing | Fixed | 2026-12-08 | 2026-12-13 |
| 463 | Tests and startup | Low | The reverb settings check can't fail if its JSON stops parsing | Fixed | 2026-12-08 | 2026-12-13 |
| 464 | Tests and startup | Low | Many tests still wait a fixed number of frames instead of WAIT_DEADLINE | Open | 2026-12-08 |  |
| 465 | Tests and startup | Low | The "request while Preferences is open" check passes when the Allow button never appears | Open | 2026-12-08 |  |
| 466 | Tests and startup | Low | Test folders named only by process id are still left behind on a failure | Open | 2026-12-08 |  |
| 467 | Tests and startup | Low | EnvGuard is unsafe in the parallel runs the project itself makes | Open | 2026-12-08 |  |
| 468 | Tests and startup | Low | item129 leaves VST3 host state changed and depends on test order | Open | 2026-12-08 |  |
| 469 | Tests and startup | Low | item303's lock test has about 20 ms of margin | Open | 2026-12-08 |  |
| 470 | Tests and startup | Low | p2_write_guards_find_a_file_another_program_replaced can pass without a kept identity | Open | 2026-12-08 |  |
| 471 | Tests and startup | Low | item107's test never runs Save Selection As | Open | 2026-12-08 |  |
| 473 | Tests and startup | Low | item104's test claims to check negative-length clips but doesn't | Fixed | 2026-12-08 | 2026-12-13 |
| 480 | Tests and startup | Low | The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line | Open | 2026-12-08 |  |
| 576 | Tests and startup | Low | `--batch ... --out song.flac` writes a WAV file under that name | Fixed | 2026-12-09 | 2026-12-13 |
| 585 | Tests and startup | Low | The installer test claiming list lines can't reach outside the folder never checks it | Open | 2026-12-09 |  |
| 622 | Tests and startup | Medium | Several tests for fixed items pass without their fix | Fixed in part | 2026-12-09 | 2026-12-11 |
| 642 | Tests and startup | Medium | Four decoder tests fail on Linux: their folders sit under the world-writable `/tmp`, which `trusted()` refuses (#376, #503) | Fixed in part | 2026-12-12 | 2026-12-13 |
| 623 | Tests and startup | Low | New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind | Open | 2026-12-09 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 645 | Tests and startup | Low | The full test run is near the 120 s limit and sometimes past it | Fixed in part | 2026-12-13 | 2026-12-13 |
| 655 | Tests and startup | Low | Running the tests empties the developer's real media cache | Open | 2026-12-14 |  |
| 665 | Tests and startup | Low | #530's playback half has no test | Open | 2026-12-14 |  |
| 679 | Tests and startup | Low | #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` | Open | 2026-12-14 |  |
| 682 | Tests and startup | Low | Moving the program-search tests dropped two checks | Open | 2026-12-14 |  |
| 702 | Tests and startup | Low | Whether the tests start a real FFmpeg depends on the developer's machine (unconfirmed) | Open | 2026-12-14 |  |
| 710 | Tests and startup | Medium | `looks_runnable`, the guard against Windows' 16-bit box, lost its only test | Open | 2026-12-14 |  |
| 712 | Tests and startup | Low | item36's rewrite can't fail: its source fails before the partial file is made | Open | 2026-12-14 |  |
| 713 | Tests and startup | Low | item194's rewrite tests its own closure, not `converter::downloaded` | Open | 2026-12-14 |  |
| 714 | Tests and startup | Low | issue369's rewrite can't fail for the errors it names | Open | 2026-12-14 |  |
| 716 | Tests and startup | Medium | A non-UTF-8 command-line argument crashes startup | Open | 2026-12-14 |  |
| 719 | Tests and startup | Low | `--bench -V` takes the flag as the output name, and #435's test can't catch a revert | Open | 2026-12-14 |  |
| 721 | Tests and startup | Low | item56's huge-level-count case passes on the header checksum, not on the count | Open | 2026-12-14 |  |
| 722 | Tests and startup | Low | issue546's "the file counts as changed" assert can never fail | Open | 2026-12-14 |  |
| 723 | Tests and startup | Low | issue478's check sits inside `if let Some(..)`, so a `fit_end` that always returns None passes | Open | 2026-12-14 |  |
| 444 | Build and release | Low | The packaging check doesn't look at the Python build scripts | Fixed in part | 2026-12-08 | 2026-12-13 |
| 577 | Build and release | Low | check-case.py can't find a case mismatch on Windows | Fixed | 2026-12-09 | 2026-12-13 |
| 582 | Build and release | Low | check-build-files.py checks only the first part of each path the code reads | Fixed | 2026-12-09 | 2026-12-13 |
| 588 | Build and release | Low | compare-bench.py crashes on `--names` with fewer than two names | Fixed | 2026-12-09 | 2026-12-13 |
| 715 | Build and release | Low | An update leaves the folders of removed files behind (empty vendor\ffmpeg) | Open | 2026-12-14 |  |
| 717 | Build and release | Low | check-build-files.py misses reads built from path parts, and tools/ and installer/ (the rest of #444) | Open | 2026-12-14 |  |
| 718 | Build and release | Low | check-build-files.py calls a folder unlisted when an entry's base is the folder itself | Open | 2026-12-14 |  |
| 726 | Build and release | Low | The packaging scripts still write packages into the project's dist/ folder | Open | 2026-12-14 |  |
| 445 | CI | Low | The fix-list issue can link to an ISSUES file that main doesn't have | Fixed | 2026-12-08 | 2026-12-13 |
| 579 | CI | Low | Every branch deletion shows a failed Review run | Fixed | 2026-12-09 | 2026-12-13 |
| 583 | CI | Low | The cut fix list points to an artifact that holds the same cut list | Open | 2026-12-09 |  |
| 584 | CI | Low | A clippy run stopped by an error in vendor/ is reported as run with 0 errors | Fixed | 2026-12-09 | 2026-12-13 |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Open | 2026-12-09 |  |
| 333 | Code quality | Low | The snap-target panel is an egui popup (kept on purpose) | Fixed | 2026-11-26 | 2026-12-13 |
| 334 | Code quality | Low | egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) | Fixed | 2026-11-26 | 2026-12-13 |
| 357 | Code quality | Low | Doc comments sit on the wrong items in audio.rs and mcp.rs | Fixed | 2026-12-08 | 2026-12-13 |
| 366 | Code quality | Low | Test helpers' doc comments still say 5 s | Fixed | 2026-12-08 | 2026-12-13 |
| 443 | Code quality | Low | build-macos.sh names a workflow that doesn't exist | Fixed | 2026-12-08 | 2026-12-13 |
| 479 | Code quality | Low | Every clip header with a long name lays its name out several times each frame | Open | 2026-12-08 |  |
| 566 | Code quality | Low | `--bench` output names lose a dotted part, and the docs promise a mixdown row | Fixed | 2026-12-09 | 2026-12-13 |
| 568 | Code quality | Low | The Lucide SVG reader misreads exponents and compact arc flags | Fixed | 2026-12-09 | 2026-12-13 |
| 587 | Code quality | Low | main.rs: a doc comment on the wrong item, a stray allow, and --help missing options | Fixed | 2026-12-09 | 2026-12-13 |
| 598 | Code quality | Low | The `Snapshot` doc comment doesn't mention the session identity | Fixed | 2026-12-09 | 2026-12-13 |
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

## Audio engine (13: 5 Medium, 8 Low)

### - [x] 352. Live automation of effects that hold lists still copies them on the audio thread (Medium)

- **Status:** Fixed in part, see #592, #593
- **Fixed:** 2026-12-09, commit `44676c6f`: `request_rebuild` sends nothing while a list effect's build is out and its spare is away (asked again next block); `take_built` keeps an outdated answer's effect as the slot's spare.. Test: `issue352_waiting_rebuild_requests_copy_nothing`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue352_waiting_rebuild_requests_copy_nothing` fails with it undone in a copy of main at `e197d021`; the rest is #592, #593.
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/dsp.rs:4824`-`:4850` (`request_rebuild`, item 295's fix): the slot's spare goes to the builder with the first request; while that build is out, every block where the lane moved finds no spare and runs `e.clone()` (the EQ's bands, curve points) on the audio thread, each with a new sequence number. The answer to the first request then fails `asked == seq` in `take_built` (`:4687`) and is dropped, so the spare never comes back and every later rebuild allocates.

**Fix:** send at most one request per slot at a time (then the latest values), and put an effect that comes back stale into `spares[i]` instead of dropping it. **Test:** a ramping band-gain lane over many blocks: no allocation on the audio thread after the first.

### - [x] 368. Extra output devices still wait on the engine lock without a limit (Medium)

- **Status:** Fixed in part, see #591
- **Fixed:** 2026-12-09, commit `44676c6f`: The extra output's callback waits `block_wait(frames, rate)` with `lock_within` and writes silence for a block it can't have (with flush-to-zero on), like the main output.. Test: By reading: the callback uses the same bounded wait as the main output, whose behaviour is covered by `item303_a_short_hold_still_renders_the_block`.
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/engine.rs:1571` (`build_extra_out`'s callback) calls `shared.lock()` and blocks until it is free, while the main output and the inputs wait a bounded time (#2's fix). A long hold (a VST3 made under the lock in `set_rack` or `sync_mix_chains`) makes a second device miss its deadlines: dropouts, and on WASAPI or CoreAudio the stream can be invalidated and reported lost.

**Fix:** use `lock_within(&shared, block_wait(frames, rate))` there and write silence or a fade when it is not had in time. **Test:** with the lock held, the extra output's block returns within its time.

### - [x] 487. With a track on a hardware output pair, every pre-roll block allocates on the audio thread (Medium)

- **Status:** Fixed in part, see #640
- **Fixed:** 2026-12-09, commit `44676c6f`: `preroll_step` swaps in the cache's own kept `pre_direct` buffers for the real direct ones (direct routing and in-place rebuilds stay on), so a pre-roll block reuses them instead of sizing new ones.. Test: `issue487_preroll_with_direct_outputs_allocates_nothing`
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2215`-`:2218` (`preroll_step`): `self.direct` is taken (leaving an empty Vec) while `route_direct` stays true, so `render_mix` resizes `cache.direct` to `need` buffers of `n` frames (`:2353`-`:2357`) and putting `self.direct` back frees them. `rd` is saved and restored unchanged, which suggests the intent was to switch direct routing off. Example: a track on Out 3/4 and 1 s of plug-in latency: about 190 pre-roll callbacks per Play, each allocating and freeing on the real-time thread. Item 24's allocation test has no direct-output track during pre-roll.

**Fix:** set `route_direct = false` for the pre-roll render and restore it after (or keep a separate pre-roll buffer). **Test:** item 24's allocation test with a direct-output track and a latent rack counts no allocation during pre-roll.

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

### - [ ] 647. Long or multichannel files never read their peak cache back, so every open rebuilds and rewrites it (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/peakcache.rs:73` (`decode`), `:114` (`store`): craft's `PeakFile::read_all` refuses any level over `MAX_READ_BYTES` (64 MiB), i.e. level 0 of more than about 358 M samples: stereo 48 kHz past about 62 min, 5.1 past 21 min, 8 channels past 15.5 min. `load` reads the whole cache file (`fs::read`), fails, `peaks_for` rebuilds on one thread (`build_whole`) and `store` rewrites the file (about 138 MB for 2 h stereo), on every open. The cache is on by default.

**Fix:** Skip `store` (and build with the parallel `Peaks::build`) when level 0 would pass `MAX_READ_BYTES`, or add a chunked `read_all` to craft-libs; open with `PeakFile::open(File)` instead of `fs::read`. **Test:** `PeakBuilder` over about 360 M zero frames, `Peaks::from_whole`, `encode_for_test` then `decode_for_test` gives `Some` (today `None`).

### - [ ] 651. A file with more than 256 channels gets no overview, and every repaint reads every sample (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:488`: craft's `PeakBuilder::new` refuses more than 256 channels, so `build_part` returns None, `fits()` is false and `range` falls back to `raw(a, b)` for every pixel column of the navigator and every lane. Example: a 10-minute 300-channel 48 kHz WAV (Ambisonics, mic array): about 17 G sample reads per repaint; the window stops responding. The old pyramid had no channel limit.

**Fix:** Build overviews per group of up to 256 channels (or per channel). **Test:** A 300-channel file of a few seconds gets `fits()` true and `range` never takes the raw path.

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

## Security and network (22: 2 Medium, 20 Low)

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

### - [x] 384. A decoder download has no size or total-time limit (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: curl gets `--max-filesize 1073741824` and `--max-time 3600` (`ffmpeg::fetch_args`). Test: `issue384_downloads_have_size_and_time_limits`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:559` (`fetch`) passes neither `--max-filesize` nor `--max-time`; `--speed-limit 1024 --speed-time 60` stops only a transfer slower than 1 KB/s. A redirect target or a misbehaving proxy can stream without end into the decoders folder until the disk is full.

**Fix:** add `--max-filesize` (e.g. 1 GB) and a generous `--max-time`. **Test:** the curl arguments hold both limits.

### - [x] 385. A hash-only line in a checksum list is taken for any file (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: A hash-only line counts only when the list has a single non-empty line. Test: `issue385_a_bare_hash_only_counts_alone`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:591`-`:602` (`listed_sha256`) accepts a hash with no file name after it for whatever `name` was asked, meant for gyan.dev's single-hash file but applied inside multi-line lists too. A bare hash line ahead of BtbN's entries would be returned for every archive: a good download refused, or another file's hash accepted.

**Fix:** accept a hash-only line only when the list holds exactly one non-empty line. **Test:** a list with a bare hash and a named entry returns the named one.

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

### - [x] 510. A decoder probed for its version can fill memory (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: The version probe's reader stops at 64 KB (`ffmpeg::read_capped`, `VERSION_OUTPUT_CAP`), dropping the pipe. Test: `issue510_version_output_is_read_up_to_a_cap` (an endless in-memory reader; with the cap undone it never ends)
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/ffmpeg.rs:223`-`:227` (`probe_version`) reads the program's whole output into a `Vec` with no limit for up to 5 s; a broken or hostile `ffmpeg` on PATH, in a chosen folder or picked as a file that writes without end grows it to gigabytes (Detect, Test Selected, MP3 export).

**Fix:** read through `take(64 * 1024)` and kill the child at the limit. **Test:** a stand-in that writes without end is probed with bounded memory.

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

### - [ ] 668. Convert runs the saved FFmpeg without the checks it makes when one is chosen (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also part 4)

`src/converter.rs:487` (`current_ffmpeg`, `:485`-`:491`) accepts `prefs.converter_ffmpeg` when it is absolute and a file, skipping `trusted()` (REVIEW 191) and `looks_runnable()`, which `check_ffmpeg` applies; `converter_start` (`:560`) runs it. The path can be 0.32's `video_decoder_exe` (serde alias, `prefs.rs:201`), a hand-edited prefs file, or a download `converter_poll` saved (`:688`) though its check failed; the window then says "(not checked yet)" because `.ok()` drops the refusal (`:530`, `:649`, `:757`). Example: on Windows a cut-off 0.32 download starts and raises the 16-bit-application box (the hang of the hang a fake ffmpeg.exe once caused in rebuild_check); on Linux a decoder in a group-writable folder runs.

**Fix:** Let `current_ffmpeg` return only a path that passes `trusted && looks_runnable`; `converter_start` refuses with that error, and the window shows it. **Test:** `converter_ffmpeg` naming a text file called ffmpeg.exe (or a stand-in in a 0777 folder): `current_ffmpeg` is None and `converter_start` errs (test the selection; start nothing).

### - [ ] 672. The one-hour download cap makes the Windows FFmpeg impossible to download on a slow line (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:301` (`fetch_args`, #384's fix) passes `--max-time 3600`. The pinned Windows archive is 119,467,219 bytes, so any line under about 33 KB/s (11 KB/s for the 41 MB Linux build) is cut off every time, after an hour and up to 110 MB of data, though `--speed-limit 1024 --speed-time 60` already ends a stalled transfer.

**Fix:** Derive the limit from the pinned size (size / 4 KB/s plus a margin), or drop `--max-time` and cap the size at the pinned size. **Test:** For each pinned build, the `--max-time` passed is at least `size / 4096` seconds.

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

## MCP (16: 16 Low)

### - [ ] 391. get_changes misses edits once a file's history is full (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The change snapshot holds the open file's audio version, so an edit at a full history (step and count unchanged) is listed; the session side still compares the step, the count and the label (two same-named steps at a full session history can still be missed).. Test: `issue391_an_edit_at_a_full_history_is_listed`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-14, still present (the session side has no revision counter) (max review of 78cddadd..de21ae5e)

`src/mcp.rs:2061`-`:2084` (`note_changes`) compares only `hist_pos` and the history length for a file; when `push()` drops the oldest step (undo limit or the memory budget, which long files reach quickly) both stay the same and the edit is never listed. In Multitrack the label check saves it, unless two steps in a row have the same name.

**Fix:** compare the step's label or a step counter in the file branch too, and a counter that only grows (`session.revision`) for the session. **Test:** an edit at a full history is listed.

### - [x] 392. At "Navigate & play" the assistant can change the saved session through the metronome (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `command_level` gives `view.toggle_metronome` level 2 (asked like any edit).. Test: `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:727` (`command_level`) gives every `view.*` command level 1, but `view.toggle_metronome` flips `session.metronome.on`, which is saved in the session and its history, and calls `touch()`: the session becomes dirty and is saved with the metronome on, without the Allow window.

**Fix:** list `view.toggle_metronome` with `view.theme_toggle` and `view.spectral_log` as level 2. **Test:** `command_level("view.toggle_metronome") == Some(2)`.

### - [x] 393. The Allow window promises Ctrl+Z for commands that have no undo (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `mcp_undoable` is false for transport.record, transport.record_ready, window.workspace_save, window.workspace_reset, view.theme_toggle and view.spectral_log.. Test: `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:1330`-`:1343` (`mcp_undoable`) treats only `file.*`, the file rack and Waveform markers as not undoable; `transport.record`, `transport.record_ready`, `window.workspace_save`, `window.workspace_reset`, `view.theme_toggle` and `view.spectral_log` (level 2 for that very reason, items 31 and 86) are shown "It can be undone with Ctrl+Z".

**Fix:** return false for those commands too. **Test:** `mcp_undoable` is false for each of them.

### - [x] 395. get_changes can drop changes without saying so (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): get_changes gives at most 100 changes after `since` from the oldest, with `more` and `latest` naming the last one given; `missed` counts changes after `since` no longer kept; a `since` past the latest is answered as after a restart (`restarted`). The tool's description says so.. Test: `issue395_get_changes_says_what_it_could_not_list`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:1503`: with more than 100 changes after `since`, only the newest 100 are returned while `latest` moves past the rest; once the 500-entry list wraps, or after a restart resets the count to 1, a `since` from before returns nothing until that many new changes have happened.

**Fix:** return the oldest change number still kept, or a `missed` flag, and treat a `since` above `latest` as a restart. **Test:** 150 changes after `since`: the answer says some were missed.

### - [x] 396. add_clip can make a 257th track, and moving or removing a clip ignores its group (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): add_clip refuses a new track past 256; move_clip moves a grouped clip's whole group by the same time (on their own tracks; another track is refused with a note); remove_clip refuses one clip of a group.. Test: `issue396_assistant_clip_edits_keep_the_limits_and_groups`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs` (`add_clip`) does not check the 256-track limit that `add_track` checks (`:1514`, `:1829`); `move_clip` and `remove_clip` move or delete one clip of a group. Reported by part 3's review as minor and not written up in full.

**Fix:** check the limit in `add_clip`; move or remove the clip's group as the interface does, or say it is grouped. **Test:** add_clip at 256 tracks fails; move_clip on a grouped clip moves the group.

### - [x] 397. The MCP server accepts `Origin: null` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Origin check no longer lets `null` through: it must name this computer and AudioCraft's port like any other origin.. Test: `mcp::tests::only_this_computer_names_pass`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:374` lets a request with `Origin: null` through (sandboxed frames and `file:` pages send it). The bearer token still guards every call, so this is defence in depth only.

**Fix:** refuse `Origin: null` like any other foreign origin. **Test:** a request with Origin null gets 403.

### - [x] 398. A failed MCP server start is retried every frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `retry_at` keeps the time and the settings of a failed start; the start is tried again only after 250 ms for the same settings (at once for new ones).. Test: `issue398_a_failed_mcp_start_waits_before_trying_again`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:958`-`:991`: when the server can't start (the port taken), the start is tried again on every frame, not every 250 ms as the comment says.

**Fix:** remember the time of the last attempt and wait 250 ms (or longer, growing) before the next. **Test:** with the port taken, attempts are at least 250 ms apart.

### - [ ] 494. Automation on a plug-in setting is limited to 0 up to its current value (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)
- **Re-checked:** 2026-12-14, still present (mcp.rs:2927) (max review of 78cddadd..de21ae5e)

`src/mcp.rs:2715` (`automatable`) takes ranges from `Effect::auto_params()`, which gives plug-in settings `v.min(0.0)..v.max(1.0)` (`src/dsp.rs:786`), not the plug-in's own range that set_effect uses (`knobs()` / `plugins::info`). Example: a plug-in cutoff of 20-20000 Hz at 1000: get_automation reports 0-1000, set_automation keyframes [[0,200],[4,8000]] are stored as [[0,200],[4,1000]], and 5 Hz is accepted.

**Fix:** take plug-in ranges from `knobs(&s.effect)` as set_effect does. **Test:** set_automation on a stand-in plug-in keeps a keyframe above the current value within the plug-in's range.

### - [x] 495. At "Navigate & play", an assistant can make undo steps and drop the person's Redo through view.volume_automation (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `command_level` gives `view.volume_automation` level 2.. Test: `mcp::tests::item85_the_allow_window_knows_what_cannot_be_undone`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:727` (`command_level`) makes every `view.*` command level 1, but `view.volume_automation` (`src/commands.rs:2103`-`:2119`) changes the session, calls `s.touch()` and `session_push`, which also clears Redo. The same kind of problem as item 392 (the metronome), another command. Example: the person undoes three steps; an assistant at level 1 runs it with no Allow window: the three redo steps are gone and the session asks to be saved.

**Fix:** give `view.volume_automation` level 2, as `view.theme_toggle` has. **Test:** `command_level("view.volume_automation")` is 2.

### - [x] 496. The Allow window promises Ctrl+Z for Waveform marker and rack commands that have no undo (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): In the Waveform editor `mcp_undoable` is false for `marker.*`, `rack.*` and `process.mark_audio` run through run_command.. Test: `issue496_waveform_marker_commands_are_not_promised_undo`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:1340` (`mcp_undoable`) treats only the `add_marker` tool as not undoable in Waveform; `run_command marker.add`, `marker.delete`, `process.mark_audio` there make no undo step (items 355, 429), nor do `rack.*` commands acting on the open file's rack. Beyond item 393's list. Example: an assistant asks marker.delete in Waveform; the window says it can be undone; after Allow, Ctrl+Z doesn't bring the marker back.

**Fix:** in Waveform, return false for `marker.*`, `process.mark_audio` and `rack.*` commands. **Test:** `mcp_undoable` is false for run_command marker.delete in Waveform.

### - [x] 499. A request found stale near the time limit gets an empty 202 and the assistant waits for ever (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): A request found past `REPLY_WAIT` is answered with `refuse(.., "timed out")` instead of an empty reply.. Test: `issue499_a_stale_request_gets_an_error_answer`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:1034`: a stale request is answered `None`, which the HTTP thread turns into "202 Accepted" with no body; that is safe only once the HTTP thread has given up, but `arrived` is set before its `recv_timeout(REPLY_WAIT)` starts, so near 75 s the app can drop a request the thread still waits on. The stdio bridge prints nothing for a 202, and the client never gets an answer for that id.

**Fix:** answer with `refuse(&r.msg, "timed out")` instead of `None`. **Test:** a request older than REPLY_WAIT gets an error reply.

### - [x] 500. The Origin check accepts a local origin with no port (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `local_name` accepts a bare local name for an Origin only when the server is on port 80; a Host header may still leave its port out.. Test: `mcp::tests::only_this_computer_names_pass`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:308` (`local_name`) accepts "http://127.0.0.1", "http://localhost" and "http://[::1]" bare, which is a page on port 80, not AudioCraft's port. The token still guards each call, so it only weakens a second line of defence, like item 397.

**Fix:** for an Origin, require the `:{port}` suffix (a bare name only when the port is 80). **Test:** Origin: http://localhost is refused when the server is on another port.

### - [x] 501. set_automation and set_curve mark the session changed when nothing changed (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): set_automation and set_curve leave the touch to `session_push`, which marks the session changed only when it records a step.. Test: `issue501_the_same_automation_again_leaves_the_session_saved`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:1972` and `:2004` call `s.touch()` before `session_push`; when the keyframes are the same, no History step is made (item 81) but the session is already marked modified and closing asks to save.

**Fix:** leave the touch to `session_push`, which touches when it records a step. **Test:** set_curve with the current curve leaves the session unmodified.

### - [x] 502. Requests queued when MCP settings change are told "did not answer in time" (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Before the old server goes (settings changed), the requests left in its queue are answered with "MCP settings changed".. Test: By reading (no test can put a request in the server's queue without a real connection)
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:959`: `self.mcp.server = None` drops the channel with requests still in it; their reply senders go, `recv_timeout` returns at once and the client gets 504 "AudioCraft did not answer in time" instead of the refusal `pending` and `held` get.

**Fix:** drain `server.rx` before dropping it and answer each with `refuse(.., "MCP settings changed")`. **Test:** a request in the channel when the port changes gets "MCP settings changed".

### - [ ] 596. `clip: null` and `to_track: null` are now refused (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/mcp.rs:1370`-`:1375` (#493's fix) refuses any present value `as_u64()` can't read, Null included; many clients fill optional parameters with null, which used to mean absent (get_automation {track:0, clip:null} worked on the track).

**Fix:** treat `Value::Null` as absent (also in `show_lane` and `mcp_rack`), or document that null is refused. **Test:** get_automation with clip null works on the track.

### - [x] 597. A lane on a setting with a non-finite range gets "the effect is no longer there" (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `env_target` answers "no usable range to automate" for an effect lane whose stored range is not finite, before "no longer there".. Test: `issue597_a_lane_without_a_usable_range_says_so`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/mcp.rs:2736` (`env_target`): since #390's fix `automatable` leaves such settings out, so the lookup returns None and the assistant is told the effect is gone, though it is still in its slot; the new 'no usable range' message is never reached for fx lanes.

**Fix:** test the lane's range before the effect lookup, or word the None case to cover an unusable range. **Test:** set_curve on such a lane says its range isn't usable.

## Files: open, import, export (58: 1 High, 21 Medium, 36 Low)

### - [x] 353. Relinking to a file that is already open makes no undo step (Medium)

- **Status:** Fixed in part, see #602
- **Fixed:** 2026-12-09, commit `44676c6f`: relinking a missing file to one already open points the undo history's clips at the open file as well, so no undo step names the closed placeholder (no step of its own: every step already names the open file); the rate check is still not made. Test: `tests_review::issue353_relink_to_an_open_file_keeps_undo_whole`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue353_relink_to_an_open_file_keeps_undo_whole` fails with it undone in a copy of main at `e197d021`; the rest is #602.
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/relink.rs:291`-`:308`: when the new path is open already as another file, the session's clips are pointed from `id` to `other`, the placeholder `id` is closed, and no undo step is made; the session history still holds snapshots whose clips name `id`, a file no longer open. Undo of an earlier edit brings back clips that play silence and can't be relinked. The rate check that adding a clip makes is skipped too.

**Fix:** record an undo step (`session_push("Relink Media")`) after pointing the clips at `other`, or keep the file id and swap its audio as the normal relink does; check `other`'s rate against the session. **Test:** relink to an open file, then undo an earlier edit: every clip names an open file.

### - [x] 369. Building waveform peaks for a long file can start hundreds of threads and crash (Medium)

- **Status:** Fixed in part, see #594
- **Fixed:** 2026-12-09, commit `44676c6f`: `Peaks::build` splits a long channel's first level over `par::map` (at most `par::threads()` threads, a worker's panic passed on rather than an empty part). Test: `tests_review::issue369_long_peaks_are_built_in_order` (a 3-minute channel's blocks against a plain pass)
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/audio.rs:457`-`:461` (`Peaks::build`) starts one scoped thread per 1M samples of each channel with no cap, ignoring `par::threads()` and the Preferences thread limit; a 3-hour 48 kHz stereo file starts about 494 per channel. `scope`'s `spawn` panics when the system refuses a thread (AGENTS.md: never crash), and a worker that panics becomes an empty part (`unwrap_or_default`), shifting all later peaks.

**Fix:** run it through `crate::par::map_min` over the chunk indices, or cap the parts at `par::threads()`. **Test:** a long input builds with at most `par::threads()` threads.

### - [x] 521. Close Unused Media closes files that undo steps still need (Medium)

- **Status:** Fixed in part, see #601, #604
- **Fixed:** 2026-12-09, commit `44676c6f`: Close Unused Media counts the files the session's undo steps still use as used, so they stay open. Test: `tests_review::issue521_close_unused_keeps_files_undo_needs`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue521_close_unused_keeps_files_undo_needs` fails with it undone in a copy of main at `e197d021`; the rest is #601, #604.
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/filecmds.rs:943` (`close_targets(CloseAfter::Unused)`) and `App::close_file` look only at the clips the session has now; Undo then brings back clips whose file is neither open nor offline, so they play silence and Relink can't find them. Example: delete drums.wav's only clip, Close Unused Media, Ctrl+Z: the clip is back but silent.

**Fix:** count file ids used in `session_hist` as used, or turn closed-but-referenced files into offline placeholders. **Test:** after Close Unused and Undo, the clip's file is open or offline.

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

### - [x] 373. Cached peaks ignore the "clip float files on open" setting (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The peak cache key (`cache_file_with`) holds the "clip float files on open" setting with the path, size and modification time.. Test: `peakcache::issue373_the_clip_setting_is_part_of_the_cache_key`
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/peakcache.rs:20`-`:32`: the cache key is the path, size and modification time, but the decoded data also depends on Preferences > Data "clip float files on open" (`src/audio.rs:399`); `decode` checks only frame and channel counts. A float WAV peaking at +6 dBFS cached with clipping off still shows ±2.0 after the setting is turned on.

**Fix:** put the clip setting (or a decode-options hash) into the key. **Test:** the same file under both settings gives two cache entries.

### - [x] 408. A .sesx save lowers envelope volumes above +6 dB without a word (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `compat::issues` names clip envelopes (envelope plus clip gain), track and master volume automation louder than a .sesx keyframe holds (`sesx::env_max_db`, about +6 dB), so the compatibility window lists them before the save.. Test: `issue408_loud_envelopes_are_named_before_a_sesx_save`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/sesx.rs:82` (`env_key_value`) clamps at 1.0 (+6.02 dB), but clip envelopes are written as env + gain_db (`:1134`, gain up to +48 dB) and volume automation allows +15 dB; `compat::issues` doesn't list it. A clip at +10 dB with an envelope at 0 dB reopens 4 dB quieter.

**Fix:** list it in `compat::issues`, or move the excess into the clip or track gain on export. **Test:** a +10 dB clip with an envelope survives, or the compatibility window names it.

### - [x] 409. A video export can write over the source video it is reading (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The half-written file carries the process id (`<stem>.partial-<pid>.<ext>`), and `mux_audio_with` refuses when the source video is the target or the half-written file (`export_reads_its_target`).. Test: `issue409_an_export_never_writes_over_its_source`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/video.rs:1111`: the partial file is `<stem>.partial.<ext>` beside the output, and the decoder runs with `-y`. With the source named `Take.partial.mp4` and the export going to `Take.mp4`, ffmpeg truncates its own input and the cleanup deletes it.

**Fix:** use a unique temporary name (process id and a serial) and refuse when it is the same file as the source. **Test:** an export whose partial name equals the source refuses.

### - [x] 410. An import can stay "loading" for ever when reading its metadata panics (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The import worker reads the file identity and the WAV metadata inside a `catch_unwind` of their own; a panic there sends the event with no identity and no metadata.. Test: `issue410_a_panicking_metadata_read_still_ends_the_import`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/imports.rs:147`: `has_bext`, `read_wav_meta` and `library::file_id` run outside the `catch_unwind` item 102 added, so a panic there ends the worker before it sends its event; `pending` keeps the id and its placements wait for ever.

**Fix:** move the metadata reads inside the caught closure, or catch them separately and send `wav_meta: None`. **Test:** a panicking metadata read still ends the import.

### - [x] 411. On Unix, opening a session that is a FIFO or device never finishes (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `read_session_bytes` refuses anything that is not a regular file (InvalidInput, so Open Recent keeps the entry) and reads with `take(MAX_SESSION_BYTES + 1)`.. Test: `issue411_a_session_that_is_no_regular_file_is_refused` (/dev/zero on Unix, a folder everywhere)
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/library.rs:546` (`read_session_bytes`) checks `metadata().len()`, 0 for a FIFO or `/dev/zero`, then `std::fs::read`s with no cap on the interface thread: `x.sesx` linked to /dev/zero grows memory without end.

**Fix:** refuse anything that isn't a regular file, and read with `take(MAX_SESSION_BYTES + 1)`. **Test:** opening a FIFO path returns an error.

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

### - [x] 516. Relinking two missing files with the same name links both to one disk file (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Relink skips a row whose picked path another row (or a relink still reading) takes, with a note; `finish_relink` moves the clips to the open file (through `relink_file`) when the path became another open file meanwhile.. Test: `tests_rules::issue516_a_relink_to_a_path_opened_meanwhile_uses_that_file`
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/relink.rs:397`-`:415` (`relink_apply`): every row with a candidate goes to `relink_file`, whose `file_at(path)` check finds nothing while neither relink has finished, and `finish_relink` (`:319`) doesn't check again. Example: offline drums/kick.wav and old/kick.wav, Search finds X/kick.wav for both, Relink: two open files with path X; saving one leaves the other stale and marked saved (rule P2, item 112).

**Fix:** skip or refuse a second row picking the same path; in `finish_relink`, when the path is already another open file, move the clips to it. **Test:** two rows picking one path leave one open file.

### - [x] 523. Insert Files and Open Append open their dialog showing only session files (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Insert Files and Open Append use `audio_dialog_filters` (audio first, no session filter); Insert Files leaves picked session files out and says so.. Test: `issue523_the_audio_pickers_start_with_audio`
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/filecmds.rs:878` (`pick_audio_files`) uses `media_dialog_filters`, whose first (default) entry is the session filter; Insert Files sends what is picked to `open_path`, so a .sesx picked there replaces the open session (after the save prompt) instead of inserting audio.

**Fix:** give these commands an audio-first filter list and skip session files in Insert Files. **Test:** none (a file dialog); `pick_audio_files`' filters start with audio.

### - [x] 524. With Native preview, a video claiming a huge width makes a gigabyte frame per request (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `scaled_size` caps the width at 8192, as playback does.. Test: `issue524_a_huge_video_width_is_capped`
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/video.rs:1583` (`decode_one`): `res_width` gives the source width for Native (`:577`-`:585`) and `scaled_size` (`:589`) caps only the height (4096); 65534 wide gives about 1 GB per frame in `read_frames` on the frame-seeker thread, and a failed allocation aborts. `PlayStream::launch` caps at 8192 (`:1448`).

**Fix:** cap the width in `scaled_size` (e.g. 8192). **Test:** `scaled_size` of a 65534-wide video is at most 8192 wide.

### - [x] 590. Every AIFF and FLAC file opens as 32-bit, whatever its depth (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `audio::load` maps the decoder's integer sample formats to their depth for AIFF and FLAC as for WAV (the lossy formats stay 32-bit float); the codec test now expects every lossless file at its own depth.. Test: `issue590_aiff_and_flac_keep_their_depth`, `audio::codec_tests::integer_files_keep_every_quantized_sample`
- **Found:** 2026-12-09, branch `review/verify-older` (while fixing #370)

`audio::load` reports `bits` 32 for every AIFF and FLAC file: a 16-bit and a 24-bit file both open
as 32-bit (seen saving at 16 and 24 and reading back). The file's tab and the status bar then
show the wrong depth, and a plain Save writes the file back at 24 bits (#370) or as 32-bit WAV
instead of the depth it came with. Wider than written (part 7 review, 2026-12-09): `src/audio.rs:338` maps every non-WAV container to `(32, true)`, so AIFF, FLAC, MP3 and OGG open as 32-bit float; the decoder already reports AIFF's sample format, so AIFF needs no new decoder support.

**Fix:** take the depth from the decoder's stream info (AIFF `COMM` sample size, FLAC
`STREAMINFO` bits per sample). **Test:** 16- and 24-bit AIFF and FLAC files open at 16 and 24.

### - [x] 602. A copied clip can paste back silent after a relink or Close Unused Media (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Paste refuses a copied clip whose file is no longer open (and says so); relinking to an open file repoints the copied clip; Close Unused Media keeps the copied clip's file.. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/app.rs:3260` (`paste`): #353's and #521's fixes repoint or protect file ids in the undo history but not `clip_clipboard`, and paste doesn't check the clip's file is open.

**Fix:** repoint `clip_clipboard.file_id` in `relink_file`, count it as used in `close_targets`, or refuse a clip whose file is gone. **Test:** a copied clip pastes with sound after its file is relinked.

### - [x] 604. Close Unused Media keeps files that undo steps use without saying so (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Close Unused Media's status names the files kept open because an undo step or the copied clip uses them (`kept_for_undo`).. Test: `issue602_604_a_copied_clips_file_is_kept_and_named`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/filecmds.rs:954` (#521's fix): every file any undo or redo step used stays open, so nothing closes and memory stays in use, with no message.

**Fix:** say which files were kept because Undo needs them, or make them offline placeholders. **Test:** the status names the files kept.

### - [x] 605. The .sesx own-file marker resets to false instead of the earlier value (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `OwnFile` keeps the marker it replaced and puts it back when dropped.. Test: `sesx::issue605_a_nested_read_restores_the_outer_marker`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/sesx.rs:74` (#401/#402's fix): the guard's `Drop` sets the thread's marker to false; a nested read on the same thread would read the rest of the outer AudioCraft file with Audition's rules (pans of ±1% hard left or right).

**Fix:** keep the previous value in the guard and restore it. **Test:** a nested read leaves the outer marker as it was.

### - [x] 606. Automation lanes for effects past slot 64 stay after the rack is cut (to confirm) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `sanitize_loaded` drops a track's lanes keyed `fx.N.*` with N at or past `rack::MAX_SLOTS`.. Test: `issue606_lanes_past_the_rack_limit_go`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/session.rs:943` (#518's fix) cuts racks to `rack::MAX_SLOTS` but appears to keep `t.auto.params` lanes keyed `fx.64.*` and above, which may be listed, counted by `compat::issues` and saved again with no effect behind them.

**Fix:** drop lanes whose slot index is `MAX_SLOTS` or more in `sanitize_loaded`. **Test:** a session with 70 effects and a lane on effect 67 loads without that lane.

### - [ ] 646. Saving a file with more than two channels as MP3 or M4A keeps only channels 1-2 and marks it saved (High)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1299` (`lossy_buffer`: `d.ch.iter().take(2)`): Save and Save As reach `mp3_bytes`/`m4a_bytes` with every channel (`app.rs:2947`, background Save `export.rs:697`), which never remix. `mark_saved` then clears the changed mark, so closing does not prompt. craft's AAC encoder takes up to 8 channels; the FFmpeg path kept every channel for AAC and refused MP3. Example: open a 5.1 .m4a, edit, Ctrl+S, Replace: C, LFE, Ls and Rs are gone for good. `remap_channels` (`audio.rs:204`) also keeps channels 1-2 instead of downmixing.

**Fix:** Give the AAC encoder every channel (1-6, 8); for MP3 (or other counts) refuse with a message or downmix properly. **Test:** `save_with_meta` of a 6-channel tone to x.m4a loads back with 6 channels; to x.mp3 it returns Err.

### - [ ] 648. Saving a large AIFF needs two to four times its size in memory and can abort AudioCraft (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:982` (`aiff_bytes`): the whole PCM is built in `pcm_le`, then craft's `pcm_aiff_file` copies it into a Vec that grows by doubling from 54 bytes while the first copy lives; Vec growth aborts when memory runs out. Example: 3.5 hours of 24-bit stereo 48 kHz (3.63 GB, passes `aiff_fits`) needs about 14.5 GB at the last reallocation, beside the source and the save's clone; the old writer needed about 3.6 GB.

**Fix:** Write `craft_audio::pcm_aiff_header` and quantize straight to big-endian into one buffer reserved with `try_reserve_exact`, returning an error when memory is short. **Test:** By reading, plus a unit test that `aiff_bytes` reserves once (output capacity equals its length).

### - [ ] 649. M4A exports drop the Track tag and write the other tags where iTunes and TagLib don't look (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1381`, `:1254`, relying on craft-media `mux/boxes.rs:370-381` (`write_udta`): only keys starting with `©` are kept, so `trkn` vanishes, and the rest go into QuickTime `moov/udta/©nam` text atoms, not the iTunes `meta/ilst` items FFmpeg wrote. The Metadata panel promises the ID3 tab is "Written into MP3 and AAC (M4A) exports" (`dock.rs:1912`). `mp3_and_aac_exports_are_written_through_craftlibs` only greps the bytes for the title.

**Fix:** Write `udta/meta(hdlr mdir)/ilst` with `data` atoms and a binary `trkn` (in craft-media or here). **Test:** Export with Title and Track 3, parse the boxes: `moov/udta/meta/ilst/©nam` and `ilst/trkn` exist.

### - [ ] 650. MP3 and AAC exports at rates the Export dialog offers fail, and only after the whole render (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:1296`-`:1297`, `:1306`, `:1371`; `export.rs:28`-`:30` (RATES): the MP3 check admits 8-48 kHz but craft's encoder takes only 16-48 kHz, so 8 and 11.025 kHz fail with the encoder's error and 88.2-192 kHz fail AudioCraft's check; AAC refuses 176.4/192 kHz and non-standard rates. FFmpeg resampled. The check runs on the worker after a mixdown has rendered, and its advice (Edit > Convert Sample Type) doesn't apply to a session. Example: a 96 kHz session, Export Mixdown as MP3 at the default rate: the render completes, then an error.

**Fix:** Resample to the nearest supported rate (`mp3::nearest_sample_rate`, the nearest AAC rate) in `lossy_buffer`, or limit and check the dialog's rates before rendering; make the message match the real rates. **Test:** Export 8 kHz and 96 kHz tones to .mp3 and .m4a: `Ok`, and the file reads back at a supported rate.

### - [ ] 652. Saving to a .aac path writes an MP4 container under the .aac name (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:687`: `SaveFormat::from_path` maps `aac` to `SaveFormat::Aac` and `m4a_bytes` always writes MP4; FFmpeg chose ADTS from the name. Example: open an ADTS song.aac, edit, Ctrl+S: Save As suggests song.aac and Replace overwrites it with an MP4 still named .aac, which extension-based players (car stereos) refuse.

**Fix:** Write ADTS for .aac (a 7-byte header per packet), or make Save As turn .aac into .m4a and stop accepting `aac` for writing. **Test:** Saving to x.aac writes a file starting with the ADTS sync word 0xFFF.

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

### - [ ] 669. Each unreadable file opened starts FFmpeg on the window thread, even with the converter already open (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also parts 4 and 6)

`src/converter.rs:530` (`open_converter`) runs `check_ffmpeg` (a `-version` probe, up to 5 s) on every call, before checking whether the window is open, and throws the answer away if it is. `offer_conversion` (from `open_path_impl`, `app.rs:2310`) calls it once per WMA/WMV/FLV file; `converter_poll` (`:649`) and Remove Downloaded (`:969`) also probe on this thread. FIXED #70 (probes hang the window) is back. Example: with FFmpeg set up, drop a folder of 200 .wmv files: 200 probes in a row, the window frozen for 20-60 s.

**Fix:** Probe only when the converter is created, on a worker (a `Job` like the download), and reuse `c.version`. **Test:** With the converter open, `offer_conversion` for three files makes no probe (count calls through a test hook; start nothing).

### - [ ] 670. The `-encoders` call that starts a conversion has no time limit, output cap or Cancel (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP; also part 4)

`src/converter.rs:1053` (`convert_all`) runs `ffmpeg -hide_banner -encoders` with `.output()`: no limit (FIXED #70), no cap (#510), it waits for every holder of the pipes (#378), and Cancel is not looked at until it returns (against #644). Example: Defender scanning a fresh 120 MB ffmpeg.exe, or a wrapper that waits: Cancel Converting does nothing and Convert answers "A conversion is already running."; closing the window leaves the thread and FFmpeg behind.

**Fix:** Run it like `probe_version` (`read_capped`, `try_wait` with a limit and the cancel flag), or find the encoder once in `check_ffmpeg`. **Test:** A fake runner (no real program) that blocks on `-encoders`; Cancel at 0.5 s returns within about a second.

### - [ ] 671. The converter window looks up FFmpeg on the window thread every second, back to back when the lookup is slow (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/converter.rs:712` (`converter_window`): `found` is refreshed with `current_ffmpeg` (`is_file()` on the saved path) and `downloaded()`, but `Instant::now()` is taken before them, so a lookup slower than a second runs again next frame. Example: FFmpeg chosen on a sleeping NAS: each `is_file()` waits for the SMB timeout (about 20 s) and the window stays frozen while the converter is open.

**Fix:** Look up on a worker (or only on open and after an action), and take the time after the lookup. **Test:** A lookup stub that takes 1.5 s runs once over two frames.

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

### - [ ] 683. Export Video with Mix shows the wrong part of the picture, or none, when the cut starts after the first key-frame interval (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:648`: `media_start = (start * ts).round() as i64 + shift` is in the source's media time, but `Mp4Writer` numbers the copied samples from 0 at sample `first` (craft-media `mux/progressive.rs:137`-`:150`), so the edit list points `vt.samples[first].dts` too far. Example: tests/fixtures/video/h264-aac.mp4 (key frame each second), From 1.2 s To 1.7 s: the edit points past the copied media and players show no picture; a cut from 61 s of a phone video shows the picture about 60 s late. `a_video_exports_a_cut_with_the_mix` cuts inside the first interval.

**Fix:** Use `(start * ts).round() as i64 + shift - vt.samples[first].dts` (not below 0). **Test:** Cut from 1.2 s and check the first picture shown and the elst media_time.

### - [ ] 684. A portrait phone video exported with the mix comes out sideways or upside down (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:649`: the copied track is built with `TrackConfig::new(entry, vt.timescale)`, which has no matrix, and craft-media always writes the identity matrix into `tkhd` (`mux/boxes.rs:5`, `:101`-`:103`); `vt.matrix` is dropped where `ffmpeg -c:v copy` kept it.

**Fix:** Add a matrix to craft-media's `TrackConfig` and pass `vt.matrix`; until then warn or refuse when it is not the identity. **Test:** A fixture with a 90-degree matrix exports with the same matrix (`isobmff::open(..).tracks[v].matrix`).

### - [ ] 685. A crafted MP4 edit list overflows the time arithmetic and panics the everyday (dev) build (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:255` (`secs(s.pts - shift, scale)`), `src/video.rs:611` (`s.pts - shift`), `:648` (`... as i64 + shift`): the elst media_time is used raw as `shift` (any i64); with signed composition offsets pts can be negative. Example: media_time = i64::MAX and a ctts of 0xFFFFFFFE: -2 - i64::MAX panics with overflow checks (on in `[profile.dev]`). Add Folder in the converter runs `Movie::open` on the UI thread, so AudioCraft ends; on the export worker the `.partial-<pid>` file stays. Release builds wrap: wrong times.

**Fix:** `saturating_sub` / `checked_add`, or ignore an edit whose media_time lies past the media. **Test:** A hand-built MP4 with that elst and ctts opens and exports without panicking.

### - [ ] 686. A CraftLibs decoder panic on a damaged video can end AudioCraft or leave its import stuck (unconfirmed) (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:73` (`needs_converting`, on the UI thread), the import thread (`video.rs:490`-`:497`), the frame seeker (`:784`) and the play stream (`:895`) build decoders from the file's data with no `catch_unwind`; decoding moved in-process (FFmpeg had its own process), unlike the audio import (`imports.rs:145`, REVIEW 102). A panic on the UI thread ends AudioCraft; on the import thread no Done is sent and the panel stays loading; the seeker thread dies for the session. Needs a decoder panic on hostile data, which craft's tests don't rule out.

**Fix:** Wrap `Movie::open` and decoding in `catch_unwind` there (the import sends Done(Err), the seeker skips the job). **Test:** A test hook that panics in the decoder: the import ends with an error and the seeker keeps answering. Also a damaged-fixture sweep: every video fixture cut to 10/50/90 % and with flipped bytes gives Ok or Err, no panic, and exactly one Done.

### - [ ] 687. Add Files or Add Folder in Convert Unsupported Files freezes AudioCraft, possibly for minutes (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:86` (`scan`, from `converter_add`, `:1010`) runs on the UI thread and opens every video and every .ogg/.oga/.opus/.m4a/.mka with `Movie::open`, up to 20,000 files; that open reads the whole file for MPEG-TS/PS, Matroska and Ogg. Example: a camera card with 60 AVCHD .mts clips of 2-4 GB: each read in full, no progress, no Cancel.

**Fix:** List by extension or magic bytes at once, then open each on a worker with progress and Cancel. **Test:** `converter_add` with a folder returns at once (the scan runs on a worker).

### - [ ] 688. Playing a large MPEG-TS, MKV/WebM or Ogg video shows no picture and keeps starting whole-file reads (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/video.rs:896` (`PlayStream::launch`) opens and indexes the movie each time (`Movie::open` reads the whole file for those containers); `serves()` (`:964`) gives up on a stream with no picture after 4 s, so `dock.rs:1270`-`:1296` relaunches while the old thread is still inside `Movie::open`, which can't be cancelled. Example: a 4 GB DVB .ts that takes 40 s to index: a new full read every 4-6 s, never a picture while playing. The seeker caches its movie; playback doesn't.

**Fix:** Keep one opened `Arc<Movie>` per video (from the import) for the stream and the seeker; don't replace a stream still waiting for its first picture. **Test:** With a slow-opening stand-in movie, Play starts one open, not one every 4 s.

### - [ ] 689. A video whose sound runs far past its claimed length fills memory again (#406 is back) (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:463` (`decode_sound`): for MP4, MOV, MKV, WebM and Ogg the whole soundtrack goes through `audio::load`, which has no length cap; `prepare_timeline_audio` (`video.rs:444`) trims only afterwards, and the packet path's cap (`:477`) is never reached. Example: an MP4 claiming 10 s whose AAC track holds 12 hours: about 8 GB decoded over minutes, then 20 s kept. FIXED.md closed #406 as Gone with the FFmpeg pipe.

**Fix:** Decode every container through a loop capped at `audio_cap(duration)`. **Test:** A fixture whose sound track outlasts its claimed length decodes no more than the cap.

### - [ ] 690. Cancelling a video import doesn't stop its sound decode for MP4, MOV, MKV, WebM and Ogg (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/movie.rs:462`: the `audio::load` branch of `decode_sound` ignores `cancel` (the old stream checked it each read and killed the decoder), and takes no `DecodeSlot` (`imports.rs:143`, REVIEW 103). Example: import a 2-hour HDR .mov and click Convert Preview to Rec.709 at once: the first job decodes 1.4 GB of AAC to the end for a result `drain` drops, while the import thread waits for it.

**Fix:** A cancellable decode loop (the packet path, or craft-audio's decoder read block by block with `cancel` checked), inside a `DecodeSlot`. **Test:** With `cancel` set before the start, `decode_sound` of an MP4 returns at once.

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

### - [ ] 709. A video's sound rate is no longer bounded, and its padding can abort AudioCraft (FIXED #230 is back) (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/video.rs:436`-`:438` (`prepare_timeline_audio`): the old parser clamped the rate to 1000..768000 and that bound and its item96 asserts were deleted; `decode_sound` and `audio::load` refuse only 0, and `c.resize(min(duration*rate, decoded + 5*rate))` is infallible. Example: an MKV whose PCM track claims 2e9 Hz for 2 s asks for 4e9 frames per channel (16 GB) and the process aborts.

**Fix:** Refuse or clamp the rate to 1000..=768000 in `decode_sound`, and use `try_reserve` for the padding. **Test:** `prepare_timeline_audio` with rate 2,000,000,000 and 100 frames keeps at most 100 + 5 x 768,000 frames.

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

## Effects and plug-ins (27: 5 Medium, 22 Low)

### - [x] 416. Automating a delay time resizes delay lines on the audio thread (Medium)

- **Status:** Fixed in part, see #607, #595
- **Fixed:** 2026-12-09, commit `44676c6f`: Delay, Analog Delay and Chorus/Flanger lines are made with room for their longest time (`line_with_room`: 5 s, 5.5 s and 0.25 s), so a new time resizes within it, never allocating on the audio thread. Test: `tests_review::issue416_a_new_delay_time_allocates_nothing` (retune and the next block under the counting allocator: 0)
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue416_a_new_delay_time_allocates_nothing` fails with it undone in a copy of main at `e197d021`; the rest is #607, #595.
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:5315` (`DelayFx::retune`, `l.resize(self.len, 0.0)`), `:5498` (`ModDelay::retune`) and `src/fx2.rs:152` (`AnalogDelay::retune`) grow the lines with `Vec::resize`, run in `Chain::take_built` on the audio thread: a lane sweeping time_ms from 100 to 2000 ms reallocates up to 5 s x rate x 4 B per channel (3.8 MB at 192 kHz) inside the callback, and playback drops out.

**Fix:** make each line its largest size (the 5 s `safe_value` limit) when the processor is built, and change only the read length in `retune`. **Test:** a time sweep under the counting allocator: no allocation while playing.

### - [x] 527. Opening the Parametric EQ cuts band gains beyond ±15 dB and frequencies above 22 kHz (Medium)

- **Status:** Fixed in part, see #609
- **Fixed:** 2026-12-09, commit `44676c6f`: the Parametric EQ table's fields take every value a band may hold (gain -96..96 dB, frequency up to rate x 0.49), apart from the graph's range. Test: `tests_review::issue527_opening_the_eq_keeps_its_band_values`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue527_opening_the_eq_keeps_its_band_values` fails with it undone in a copy of main at `e197d021`; the rest is #609.
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/equi.rs:631` and `:638`: the band table's `fx_ui::number` fields write `snap_number(x, lo, hi)` back every frame (`src/fx_ui.rs:318`); the gain range is the graph's, which starts at ±15 each time the editor opens, and the frequency stops at 22,000 although dragging allows up to rate × 0.49. Example: a band at +20 dB (Range 96, MCP, a preset or a session), close and reopen: +15 dB and the effect marked changed; at 96 kHz a 30 kHz low-pass becomes 22 kHz.

**Fix:** give the fields the setting's full safe range (or write back only on an edit), separate from the graph range. **Test:** opening the EQ with a +20 dB band leaves it at +20 dB.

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

### - [x] 418. Chorus/Flanger, Analog Delay and Phaser tails sink into denormals (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: The Flanger/Chorus delay line, the Analog Delay's feedback and its low-pass state (`BqState::flush`) and the Phaser's all-pass states and feedback go through `flush_denormal`. Test: `issue418_feedback_tails_never_sink_into_denormals` (each of the three fails with its flush undone)
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:5520` (`ModDelay` writes `x + delayed * self.fb` unflushed), `src/fx2.rs:175` (AnalogDelay's feedback and low-pass state) and `src/fx2.rs:87` (the Phaser's `*last * self.fb` and all-pass state); item 50's `flush_denormal` went only into `DelayFx`, `Comb` and `Allpass`, and the audio thread sets no FTZ/DAZ. After a Flanger at 0.9 feedback goes quiet, every sample can run 10-100x slower.

**Fix:** run these feedback writes and filter states through `flush_denormal`. **Test:** after a long silence, the states hold no subnormal values.

### - [x] 420. At low sample rates the Phaser goes unstable and silences the chain after it (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: `Phaser::new` keeps the sweep's top at 0.45 x rate and its bottom at most half of it. Test: `issue420_the_phaser_works_at_low_sample_rates`
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/fx2.rs:70`-`:84`: the sweep runs between fixed 200 and 4000 Hz; past Nyquist `tan(PI*f/rate)` turns negative, the all-pass coefficient passes ±1 and the state blows up to inf/NaN. `Chain::process` turns NaN into silence, but the Phaser's state stays NaN: the default Phaser on a 6 kHz file silences the rest of the selection. `every_effect_runs_at_low_sample_rates` passes only because NaN becomes 0.

**Fix:** limit `hi` and `lo` to below about 0.45 x rate in `Phaser::new`, as `Biquad::new` does with `fit`. **Test:** the Phaser at 6 kHz gives finite, non-silent output.

### - [x] 421. An extreme EQ gain makes a band go silent for good (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: `Biquad::new` keeps the gain within ±150 dB (a non-finite gain is 0 dB). Test: `issue421_extreme_eq_gains_stay_finite`
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:63` (`safe_value`) leaves every `*_db` field unlimited, and `Biquad::new` computes `a = 10^(gain_db/40)`, which underflows to 0 or overflows: a Parametric EQ band at `gain_db: -2000` from a session or preset gets NaN coefficients and the track plays silence.

**Fix:** limit `gain_db` (and similar dB settings) to a sane range in `safe_value` or `Biquad::new`. **Test:** a band at -2000 dB gives finite output.

### - [x] 423. The Multiband Compressor leaves channels past the 8th unprocessed (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: Each channel's band values live in a per-channel scratch (`bands`, sized with `st`), not a fixed 8. Test: `issue423_multiband_processes_every_channel`
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/fx2.rs:373`: `bands` is a fixed `[[f32; 3]; 8]` and both loops take `nc.min(8)`, so channels 9 and up pass through while 1-8 are compressed and get makeup gain: a 10-channel file with +6 dB makeup comes out unbalanced.

**Fix:** keep band values for every channel (a scratch Vec sized once), or apply the gains to all. **Test:** a 10-channel file: channels 9 and 10 change like the others.

### - [x] 424. Vocal Tract's glottal phase runs away at very high pitch (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: The glottal phase moves through `tract::advance_phase`, which wraps with `rem_euclid` (a non-finite step restarts the cycle). Test: `issue424_the_glottal_phase_always_wraps`
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/tract.rs:810`: the phase wraps once per sample (`if phase >= 1.0 { phase -= 1.0 }`), so when strong vibrato or intonation makes `f0 * dt` reach 1 or more it stays above 1, `lf.at` stays on its decay branch, and the voice becomes a DC-like hum.

**Fix:** `phase = phase.fract()` (or `rem_euclid(1.0)`), and limit vibrato and intonation. **Test:** f0 above the internal rate keeps phase in 0..1.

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

### - [x] 529. In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: A dragged point moves through `dsp::move_curve_point`, which keeps its frequency between its neighbours'. Test: `issue529_a_dragged_curve_point_never_passes_its_neighbour`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/dsp.rs:6545`-`:6566` (`curve_editor`): the points are sorted every frame while the drag keeps its index, so after crossing, index `i` is the neighbour, which jumps to the pointer and loses its value. Example: points at 100 Hz, 1 kHz, 5 kHz; drag 1 kHz past 5 kHz: the 5 kHz point follows the cursor and a 0 dB point is left at about 5 kHz. The fade-curve dialog uses the same editor.

**Fix:** keep the dragged x between its neighbours, as `equi::phase_curve_editor` does. **Test:** a drag past a neighbour leaves the neighbour's value unchanged.

### - [x] 530. With "Smooth curves through fade points" off, fades with points still curve (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: `fade_gain` and `fade_table` pass the preference as `smooth`; the test at tests_app checks the straight 0.1. Test: `tests_app::clip_preferences_shape_fades_and_overlaps`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/curves.rs:464` (`fade_gain`) and `session::fade_table` always call `eval`/`bake` with `smooth = true`, so segments without handles follow the monotone spline whatever the preference; it only changes which handles the points get (`:513`). Example: one point at (0.5, 0.2), preference off: at 0.25 the gain is about 0.06, not the straight 0.1, on screen and in playback.

**Fix:** pass `prefs::smooth_fade_points()` as `smooth`, and make the test at `src/tests_app.rs:5821` check the straight value. **Test:** with the preference off, a fade point's segments are straight.

### - [ ] 531. Opening a plug-in's Generic Controls nudges its values and marks the session changed (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)
- **Re-checked:** 2026-12-14, still present (plugins.rs:721) (max review of 78cddadd..de21ae5e)

`src/plugins.rs:618`-`:626` (`params_ui`): every value goes through `to_normalized`/`from_normalized` (clamped, ln/exp for log tapers) and any difference above `f32::EPSILON` counts as an edit, which `rack_windows` turns into `rack_set` (touch and mix refresh). Example: a log-taper frequency at 1000 Hz becomes about 999.9999 and the session shows unsaved changes.

**Fix:** write back only when the widget changed (`r.changed()`), or compare normalized values. **Test:** drawing Generic Controls without input changes no value.

### - [x] 532. After reordering or removing a rack slot, the multi-pick points at other effects (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: A drag reorder and the slot menu's Remove Effect renumber the picks (`rack::picks_after_move`, `picks_after_remove`) and the selected slot. Test: `issue532_rack_picks_follow_their_effects`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/rack.rs:1416` (drag reorder) and `:1423` (Remove Effect from the slot's menu) leave `extra.rack_picked` with the old slot numbers; `remove_picked_effects` clears it, these paths don't. Example: pick slots 1 and 2, drag slot 1 below slot 4, Delete: the effects now in slots 1 and 2 go.

**Fix:** remap or clear `rack_picked` (and `rack_selected`) when `move_slot` or the menu's remove changes the slots. **Test:** after a reorder, Delete removes the effects that were picked.

### - [x] 533. A new preset can get the name of an existing one (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): Rack and effect presets are named by `rack::free_preset_name` (the lowest free number). Test: `issue533_a_new_preset_name_is_never_taken`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/rack.rs:1194` names a rack preset `My Rack {len+1}`, and the Rack Effect window (`:884`) `{effect} {count+1}`; after a delete the next save repeats a name, picking it loads the first, and Delete removes both.

**Fix:** use the lowest number not already taken. **Test:** save, delete the first, save again: the names differ.

### - [x] 534. Bypassing a plug-in from the Plug-ins panel can't be undone (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The Plug-ins panel's Bypass records "Effect On/Off", as the rack's power switch does. Test: by reading (panel button)
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/plugdock.rs:824` calls `rack_set(t, s, None)`; the rack's own power switch records "Effect On/Off". Ctrl+Z leaves the effect bypassed (or undoes an older step).

**Fix:** pass `Some("Effect On/Off")`. **Test:** Bypass in the panel, then Undo, turns it back on.

### - [x] 535. Vocal Tract says "igh" words as "ei" (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): "igh" becomes "ai" after the "ai" to "ei" rule. Test: `issue535_igh_keeps_its_ai_sound`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/tract.rs:148` and `:158` (`spell`): "igh" becomes "ai", then the later rule "ai" to "ei" rewrites it; "night" is said "neyt", "high" "hei", "light" "leit".

**Fix:** map "igh" to a sound no later rule rewrites, or replace in one pass. **Test:** `spell("night")` keeps the "ai" sound.

### - [x] 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `dsp::fit_phase_points` clamps the points and reports a moved one as a change. Test: `issue536_phase_range_switch_counts_as_a_change`
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/dsp.rs:3688`-`:3692`: the points are clamped to ±180 but `ch` is not set, so the effect dialog's preview and Apply keep the old curve until something else changes.

**Fix:** set `ch = true` when a point was clamped. **Test:** switching the range with a point at +300 reports a change.

### - [ ] 609. Opening the Parametric EQ now cuts 21.6-22 kHz at 44.1 kHz, and still cuts gains beyond ±96 dB (#527 in part) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/equi.rs:649`: the frequency field's top is now rate × 0.49 and `fx_ui::number` writes back every frame, so a 22,000 Hz low-pass (the old maximum) becomes 21,609 Hz on open at 44.1 kHz and the effect is marked changed; gains beyond ±96 dB and frequencies below 10 Hz (from MCP or a file) are still cut.

**Fix:** write the fields back only on a user edit, or use the setting's full safe range. **Test:** opening the EQ on a 44.1 kHz file leaves a 22 kHz band unchanged.

### - [x] 610. rack_set's by-place fallback can put a removed effect's lanes on another effect (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: The by-place fallback (`rack::lane_target`) also needs the effect now in the slot to be new, and compares plug-ins by id (`lane_kind`). In the example A was removed, so its lanes go with it (the rule for a removed effect) rather than to C; B keeps its own. Test: `issue610_lanes_by_place_go_only_to_a_new_effect_of_the_same_kind` (both parts fail when undone)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/rack.rs:534`: the fallback checks only that the names match, not that the effect now at that slot is new; plug-ins match by display name, so a VST3 and a CLAP build of one plug-in inherit each other's lanes. Example: [Delay A, Delay B] set to [Delay B, Delay C]: both lanes go to B and C gets none.

**Fix:** also require that the effect at `k` is new (`!old.contains(&new[k])`), and compare plug-in ids, not names. **Test:** the example leaves C with A's lane and B with its own.

### - [ ] 703. A CraftLibs effect's Rack Effect window offers the native effect of the same name as its (Default), and its presets (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))

`src/rack.rs:907` (`rack_windows`, `:906`-`:915`) finds `default` and `saved` by `Effect::name()`; picking one replaces the whole effect. Many craft effects share a name with a native one (Phaser, Delay, Reverb, Amplify, Hard Limiter, Distortion, Parametric Equalizer). Example: add SoundCraft's Phaser, Presets > (Default): the slot becomes the native `Effect::Phaser`, and its `fx.N.p.*` lanes point at parameters it doesn't have.

**Fix:** Key defaults and presets by `rack::lane_kind` (plug-in id, else the name), and take a plug-in's defaults from `plugins::effect_for`. **Test:** For `Plugin { id: craft:phaser, name: Phaser }` the preset list holds no native Phaser default or preset.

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

### - [ ] 707. After an effect is dragged to another slot, its open Rack Effect window edits whatever moved into the old slot (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 5, effects (pre-existing))

`src/rack.rs:1483`: the drag release renumbers the picks and `rack_selected` (#532) but not `rack_window` or `rack_generic`, and `rack_windows` reads `slots[i]` by index every frame (`:886`-`:901`). Example: rack [Delay, Reverb, EQ], Delay's window open, drag Delay below EQ: the window now reads Rack Effect - Reverb and its sliders edit the Reverb.

**Fix:** Move `rack_window` and `rack_generic` with the effect (as `picks_after_move`), or close the window as Remove does. **Test:** With slot 0's window open, moving slot 0 below slot 2 leaves `rack_window == Some((t, 2))` (or None).

## Interface (53: 7 Medium, 46 Low)

### - [x] 426. Undo after Convert Sample Type keeps the new bit depth (Medium)

- **Status:** Fixed in part, see #611, #615
- **Fixed:** 2026-12-09, commit `44676c6f`: each history step keeps the file's bit depth and float flag (`AudioFile::fmt_hist`), Convert Sample Type records the earlier steps' format first, and Undo/Redo put it back. Test: `tests_review::issue426_undo_brings_back_the_bit_depth`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue426_undo_brings_back_the_bit_depth` fails with it undone in a copy of main at `e197d021`; the rest is #611, #615.
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/dialogs.rs:2711`: `f.bits` and `f.float` change outside the history (it holds only the label and the audio), so `goto_history` never puts them back. A 24-bit WAV converted to 16-bit and undone has its samples back but `bits` stays 16, and Save writes 16 bits without a word.

**Fix:** keep bits and float with each history step (or in a list like `marker_hist`) and restore them in `goto_history`. **Test:** convert 24 to 16 bit, Undo: bits is 24 again.

### - [x] 449. Dragging a splitter can crash on a damaged workspace weight (Medium)

- **Status:** Fixed in part, see #619
- **Fixed:** 2026-12-09, commit `44676c6f`: `resize_pair` leaves a pair alone when a size, a weight or their sum is not finite (no clamp with NaN bounds). Test: `tests_review::issue449_a_damaged_weight_never_panics_a_splitter`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue449_a_damaged_weight_never_panics_a_splitter` fails with it undone in a copy of main at `e197d021`; the rest is #619.
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/dock.rs:494`-`:497` (`resize_pair`): `(sa + d).clamp(MIN, total - MIN)` panics when a bound is NaN, and the `total < 2.0 * MIN` guard is false for NaN. The sizes come from `split`, NaN when a weight is infinite: a weight of 1e39 in workspaces.json reads as inf, and `wa + wb` (`:502`) can overflow too (AGENTS.md: never crash, no clamp whose bounds can cross).

**Fix:** return early unless `sa`, `sb` and `total` are finite, and keep weights finite on load and here. **Test:** `resize_pair` with an infinite weight doesn't panic.

### - [x] 451. Esc anywhere in Preferences cancels the whole window (Medium)

- **Status:** Fixed in part, see #616
- **Fixed:** 2026-12-09, commit `44676c6f`: Esc in Preferences cancels only when no list is open and the search is empty; with text in the search it clears it and keeps the window. Test: `tests_review::issue451_esc_in_the_search_clears_it_first`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue451_esc_in_the_search_clears_it_first` fails with it undone in a copy of main at `e197d021`; the rest is #616.
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/prefs_ui.rs:430`: any Escape press of the frame (or `escape_mods`) is taken as Cancel, even when a control used it (clearing the search field, closing a list): after several changes, Esc to clear "dither" from the search closes Preferences and reverts everything.

**Fix:** cancel on Esc only when no popup, list or text field in the window took the key. **Test:** Esc in the search field clears it and keeps the window and its changes.

### - [x] 538. On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) (Medium)

- **Status:** Fixed in part, see #613, #618
- **Fixed:** 2026-12-09, commit `44676c6f`: `clipboard_events_as_keys` rebuilds the key from the modifiers held: a Cut with only Shift is Shift+Delete (Ripple Delete), Shift+Insert and Ctrl+Insert stay paste and copy. Test: `tests_review::issue538_539_clipboard_events_keep_their_keys`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue538_539_clipboard_events_keep_their_keys` fails with it undone in a copy of main at `e197d021`; the rest is #613, #618.
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

egui-winit sends Shift+Delete as `Event::Cut` and swallows the key press (`vendor/crates/egui-winit/src/lib.rs:3131`-`:3145`, `:3765`); `clipboard_events_as_keys` (`src/layout.rs:162`) turns every Cut into Ctrl+X, so the keymap's Shift+Delete (ripple delete, `src/shortcuts.rs:56`) never fires. Ctrl+Insert and Shift+Insert also become Ctrl+C and Ctrl+V. Example: select clips in Multitrack and press Shift+Delete: they are cut and the gap stays.

**Fix:** turn off egui-winit's clipboard shortcuts (`set_clipboard_shortcuts(false)`) so the keys reach the keymap as plain presses, or rebuild the chord from the real key and modifiers. **Test:** Shift+Delete runs ripple delete.

### - [x] 542. A zero-length Waveform selection counts as the whole file (Medium)

- **Status:** Fixed in part, see #614
- **Fixed:** 2026-12-09, commit `44676c6f`: a Shift+click on the cursor selects nothing, `range()` of a zero-length selection is the empty range at its place (never the whole file), and Delete on it deletes nothing. Test: `tests_review::issue542_a_zero_length_selection_is_no_whole_file`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue542_a_zero_length_selection_is_no_whole_file` fails with it undone in a copy of main at `e197d021`; the rest is #614.
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/app.rs:669`-`:677` (`FileView::range`) returns `(0, frames)` whenever `b <= a`; a Shift+click exactly at the cursor stores `Some((t, t))` (`src/ui_wave.rs:2141`). Delete, Cut, Copy, Crop and effects then act on the whole file, and Paste replaces it. Example: click at 2 s, Shift+click on the same pixel, Delete: the whole file goes.

**Fix:** treat `b <= a` as no selection (an empty range), and refuse destructive edits on it. **Test:** Delete with a zero-length selection deletes nothing.

### - [x] 556. With the pitch display open, every edit starts another whole-file pitch analysis that is never stopped (Medium)

- **Status:** Fixed in part, see #621
- **Fixed:** 2026-12-09, commit `44676c6f`: each pitch analysis stops as soon as its result slot is let go (a newer edit's analysis replaced it): `analyse_pitch_while` checks every 256 frames, and the thread gives up its copy of the audio. Test: `tests_review::issue556_an_unwanted_pitch_analysis_stops`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:1430`-`:1442`: each new `Arc<AudioData>` (edit, undo, redo, switching files) spawns `analyse_pitch` over the whole file; earlier ones run on, each holding a copy of the audio. Example: ten quick edits on a 1-hour file: ten analyses at once, the CPU busy for minutes and every version in memory.

**Fix:** give each job a cancel flag set when `pitch_job` is replaced, or keep one job per file. **Test:** replacing the job stops the previous analysis.

### - [x] 559. Closing the Track EQ without a change renames the last undo step, and Undo then undoes it (Medium)

- **Status:** Fixed in part, see #612
- **Fixed:** 2026-12-09, commit `44676c6f`: the Track EQ makes an undo step only when something changed in it (`extra.track_eq_changed`, `close_track_eq`), also when another track's EQ takes its place. Test: `tests_review::issue559_closing_an_unchanged_track_eq_makes_no_step`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue559_closing_an_unchanged_track_eq_makes_no_step` fails with it undone in a copy of main at `e197d021`; the rest is #612.
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:1266`-`:1269` always calls `session_push("Track EQ")` on close; with nothing changed, `session_push` renames the current step. Edits made in a window replaced by another track's EQ (`:3053`) or closed by a track delete get no step of their own. Example: move a clip, open and close a track's EQ: Edit > Undo reads "Undo Track EQ" and undoes the move.

**Fix:** push only when the window changed something, and also when its target changes. **Test:** opening and closing the Track EQ leaves the undo list unchanged.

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

### - [x] 349. Importing a shortcut set can take a command's shortcut away (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `import_set` skips an override whose listed keys could none of them be read (counted as left out); a row the file left empty still means no shortcut.. Test: `issue349_unreadable_imported_keys_leave_the_default`
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/shortcuts.rs:184`-`:193` (`import_set`, #323's fix) keeps an override row even when none of its keys could be read, which makes it an empty override (no shortcut) instead of leaving the default alone; the unread keys are only counted. Example: a set from a newer AudioCraft gives `edit.copy` a chord this one can't read: after the import Copy has no shortcut at all, not even Ctrl+C.

**Fix:** skip an override whose key list became empty because its keys could not be read (keep it only when the file's own list was empty). **Test:** importing a row with only unreadable keys leaves the command's default shortcut.

### - [x] 355. Diagnostics' Mark Audio adds markers Undo can't take away (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Diagnostics' Mark Audio settles earlier marker changes, then records its markers as a "Mark Audio" step (`AudioFile::push_marker_step`), which Undo takes away.. Test: `issue355_mark_audio_can_be_undone`
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/dock.rs:2160`-`:2172` (`diag_repair_all`, kind 3) pushes the markers into `f.markers` with no undo step, while the other kinds use `f.push`; the `diagnostics.repair_all` command lets the palette and assistants run it too. Ctrl+Z undoes the edit before and leaves all the markers.

**Fix:** record a marker undo step, as Add Marker does. **Test:** Mark Audio, then Undo: the markers are gone.

### - [x] 356. Six new commands are on no menu and have no shortcut (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Effects Rack panel menu has Copy, Cut, Paste and Remove Effects, and the Diagnostics panel menu Scan and Repair All, run as commands.. Test: `issue356_rack_and_diagnostics_commands_are_on_a_menu`
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/commands.rs:635`, `:641`, `:737`-`:755`: `rack.copy_effects`, `rack.cut_effects`, `rack.paste_effects`, `rack.remove_effects`, `diagnostics.scan` and `diagnostics.repair_all` have empty shortcuts and no menu runs them; the rack and Diagnostics buttons call the helpers directly. AGENTS.md: every command is wired to a menu or shortcut.

**Fix:** add them to the Effects Rack and Diagnostics menus, and let the panel buttons run them through `exec`. **Test:** a test that each command is reachable from a menu or a shortcut.

### - [x] 427. The Media Browser hides most session files (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Media Browser lists every session kind with `library::is_session_file` (any letter case), and opening a session from it no longer switches to the Waveform editor first.. Test: `issue427_the_media_browser_lists_every_session_kind`
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/panels.rs:663` keeps only the extension `acsession` exactly (case-sensitive), so `.sesx`, `.audiocraft` and `.ACSESSION` never appear, though `library::is_session_file` accepts them; opening a session from the browser also switches to Waveform first.

**Fix:** filter with `crate::library::is_session_file`, and don't force Waveform for a session. **Test:** a folder with Mix.sesx lists it.

### - [x] 428. Rename Track and Rename Marker apply to whatever is at the old index (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Rename Track keeps the track's id and Rename Marker its file and time; OK looks them up again and renames nothing (with a note) when they are gone.. Test: `issue428_rename_finds_its_track_and_marker_again`
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/dialogs.rs:2326`: the new name goes to the index saved when the dialog opened; tracks removed or reordered, a file switched, an Undo or an MCP edit meanwhile make it rename another track (as one undo step) or file B's marker. Track Color beside it uses the track id.

**Fix:** keep the track id (and the file id with the marker's time or name) and look the item up again on OK. **Test:** open Rename Track, remove an earlier track, OK: the right track is renamed.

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

### - [x] 432. Dragging keyframes past one another scrambles their curve handles (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): After a keyframe drag the keyframes are sorted with their handles (`keys::sort_keys_with_handles`).. Test: `issue432_reordered_keyframes_keep_their_handles`
- **Found:** 2026-12-08, commit `f7d3c114` (medium `/code-review` of part 6, interface)

`src/keys.rs:944`: after the drag `env.sort_by(..)` reorders the points, but the handles from `env_mut` aren't reordered with them, so each handle ends up on another keyframe: a mild curve turns into a steep overshoot that is heard.

**Fix:** sort the (point, handle) pairs together, or drop the sort (the bounds already keep the order). **Test:** two keyframes swapped by a drag keep their own handles.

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

### - [x] 454. Space and Enter releases are dropped even when their press wasn't taken (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `claim_button_keys` remembers the Space and Enter presses it took (`extra.claimed_keys`) and removes only their releases (also in a later frame); a release whose press passed through stays.. Test: `issue454_only_taken_presses_lose_their_release`
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/layout.rs:477` (`claim_button_keys`) removes every Space or Enter release from the input, including those whose press passed through unbound, so a focused craft button that fires on release never sees it (Ctrl+Enter with no binding).

**Fix:** remember which presses were taken (key and modifiers) and drop only their releases. **Test:** an unbound Ctrl+Enter keeps its release.

### - [x] 455. Save All in the Save Changes question closes nothing outside quitting or Close (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Save All in the Save Changes question closes (`discard_item`) each item it saved when not quitting, as Save and Don't Save do.. Test: By reading (the question's buttons are not reached by a test)
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/dock.rs:2950`: Save and Don't Save Any call `discard_item` when not quitting; the Save All branch doesn't, and `close_also` is filled only while `close_after` is set, so files queued that way are saved but left open.

**Fix:** after Save All, call `discard_item` for each item now saved when not quitting. **Test:** the --screenshot close scenario with Save All closes both files.

### - [x] 456. A time display picked from the Selection/View panel menu doesn't stick (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Selection/View panel menu's time displays go through `set_time_format` (saved in the preferences).. Test: `issue456_the_panel_menus_time_display_sticks`
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/layout.rs:834`-`:836`: the `panel.time_*` requests set `self.time_format` directly, while View > Time Display goes through `set_time_format`, which saves `prefs.time_format`; `apply_prefs_live` then resets it, and a restart forgets it.

**Fix:** call `self.set_time_format(index)` for these requests. **Test:** pick Samples from the panel menu, apply prefs: still Samples.

### - [x] 457. Zoom Out (Amplitude) stops at different limits depending on where it's clicked (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The transport's Zoom Out (Amplitude) floors at 0.25, as the Zoom panel and the command do.. Test: By reading: the three places now share 0.25 and 64
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/layout.rs:2617`: the transport button floors `amp_zoom` at 1.0, the Zoom panel (`src/dock.rs:2372`) and `view.zoom_out_amp` (`src/filecmds.rs:1516`) at 0.25: zoomed out to 0.25 from the panel, the transport's Zoom Out jumps up to 1.0.

**Fix:** use one floor, ideally by having the buttons run the commands. **Test:** the button and the command give the same result.

### - [x] 458. The Windows title bar keeps its old colours after a Brightness or Saturation change (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The title bar's stored key is `theme::title_key` (theme, Brightness and Saturation bits), so a Brightness or Saturation change repaints it.. Test: `issue458_the_title_bar_follows_brightness_and_saturation`
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/theme.rs:3248` (`sync_title_bar`) repaints only when `theme_kind()` changes, but brightness and saturation change the header, text and edge colours and even `is_dark()`: at Brightness +1 on a dark theme the panels turn light while the title bar stays dark.

**Fix:** include the brightness and saturation bits in the stored key. **Test:** a brightness change asks for a title bar repaint.

### - [x] 459. Audio Hardware's "Auto-scroll during playback" ignores Cancel and is never saved (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Audio Hardware page no longer has its own auto-scroll box (bound to the live toggle, ignoring Cancel, never saved): auto-scroll is View > Auto-scroll During Playback, and how it scrolls is on the General page.. Test: By reading: `prefs_audio_hardware`
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/prefs_ui.rs:1559` binds the box to the app's `self.auto_scroll`, not the edited preferences, so Cancel doesn't undo it and a restart forgets it; General has a different setting of the same name (`p.auto_scroll_mode`).

**Fix:** drop the duplicate or bind it to General's preference. **Test:** untick it and Cancel: it is on again.

### - [x] 460. Some panel layout changes aren't kept across a restart (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The panel menu's close, undock, undock group and close others, and a panel window docked back (Dock Back or its close box), save the workspaces (`ws.persist`); Maximize stays unsaved on purpose (its layout is the temporary one).. Test: By reading (saving is off in tests)
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/dock.rs:890`: a panel window docked back (Dock Back or its close box) is docked without `self.ws.persist()` (floats persist, `:760`), and the panel-menu close, undock, undock group, close others and maximise (`src/layout.rs:757`-`:826`) change the layout without persisting, while float and dock do: quit after closing a panel from its menu and it is back at the next start.

**Fix:** call `self.ws.persist()` after each of these changes. **Test:** close a panel from its menu: the workspace file no longer lists it.

### - [ ] 461. The panel menu's docking features aren't commands, and Maximize's ` shortcut does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/theme.rs:2784`: Undock Panel, Undock Panel Group, Move Panel To, Float Panel, Dock Panel, Close Panel, Close Other Panels in Group and Maximize Panel Group exist only as `panel.*` strings in `handle_panel_request`, missing from `commands.rs`, docs/COMMANDS.md and the palette (AGENTS.md: every feature is a command), and the ` shown for Maximize is bound to nothing.

**Fix:** register them as commands run through `App::exec`, and bind ` or drop it from the menu. **Test:** each panel action is found by `commands::find`.

### - [x] 475. A Rack Effect window taller than the screen can no longer be shrunk (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.34.0 (CraftLibs task 2): Rack effect windows are craft-ui's `Dialog` through `cw::tool_window`, resizable by their edges down to 280 x 160 pt (`.resizable(true)`), so a window taller than the screen can be made smaller. Test: none (a read of `cw::tool_window_with`; resizing is craft-ui's)
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/rack.rs:841` (0.29.1) makes the window `.resizable(false)`, but its effect area is a ScrollArea capped at 520 pt (`:918`) with the presets row, readings, Mix slider and footer below it. On a short screen (1366x768 at 125%, about 560 pt free) a tall effect such as the Parametric EQ or Multiband Compressor pushes the Mix slider and footer off-screen, and the user can no longer resize the window to reach them.

**Fix:** cap the ScrollArea at the screen's free height minus the window's other rows. **Test:** a rack window opened on a 560 pt high screen fits on it.

### - [x] 478. A clip name with leading spaces can be shortened to a bare "…" (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: `fit_end` returns None when the start that fits is only spaces. Test: `issue478_fit_end_never_shows_a_bare_ellipsis`
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/ui_multi.rs:859` (`fit_end`, 0.29.1): the longest start that fits is trimmed with `trim_end()` after the `lo > 0` check, so a name " X long name" with room for one character shows only "…".

**Fix:** check for an empty start after trimming (return None), or trim the name before the search. **Test:** `fit_end` never returns "…" alone.

### - [x] 544. Dragging a keyframe on a plug-in setting's lane can crash on a NaN range (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: A dragged keyframe's value is limited by `keys::fit_key_value` through `audio::fit`; `theme::knob_angle` refuses a NaN range too. Test: `issue544_a_nan_lane_range_never_panics`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/keys.rs:937`: `val.clamp(min, max.max(min))` panics when `min` is NaN; `lanes::kind_of` copies `AutoParam.min`, which `TrackAuto::param_mut` keeps from a plug-in's range. The interface twin of item 390; against AGENTS.md (clamp with bounds that can cross).

**Fix:** use `crate::audio::fit`, or keep min/max finite in `param_mut`/`kind_of`. **Test:** moving a key on a lane with a NaN minimum doesn't panic.

### - [x] 546. Import Markers in the Waveform editor makes no undo step (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `App::add_imported_markers` makes an "Import Markers" marker step in the Waveform editor too (the file counts as changed). Test: `issue546_imported_markers_are_one_undo_step`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/commands.rs:1786`-`:1789` adds markers to the file with no marker history step and without marking it changed (the Multitrack branch pushes one). The next Undo of an audio edit restores the old markers from `marker_hist` without notice. Same kind of gap as item 429, on a path it doesn't list.

**Fix:** record a marker history step and mark the file changed. **Test:** Import Markers then Undo removes only the imported markers.

### - [x] 547. Moving, duplicating or adding tracks leaves the rack's multi-pick on the old track index (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Move Track Up/Down, Duplicate Track and Add Track Below let a track rack's multi-pick and selected slot go (`forget_track_picks`).. Test: `issue547_track_moves_let_the_rack_pick_go`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/commands.rs:1966` and nearby (Move Track Up/Down, Duplicate Track, Add Track Below) shift track indices but leave `extra.rack_picked` keyed by `RackTarget::Track(old)`; only a moved Rack Effect window follows. Delete over the rack can then remove effects on a track the person never picked.

**Fix:** clear or remap `rack_picked`/`rack_selected` in these commands, as `forget_track_windows` does after a delete. **Test:** after Move Track Up, the pick is cleared or follows the track.

### - [x] 548. Keys test the Effects Rack's place from two frames back (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The rack's last-drawn place (`rack_rect_shown`, and its layer) is taken before `handle_keys` runs, so the keys read last frame's place, not the one from two frames back; the click check reads the same.. Test: By reading (one frame)
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/layout.rs:366`-`:368`: `rack_rect_shown` is set after `handle_keys` runs, so `pointer_on_rack` reads the rack's area from two frames back; for a frame after the rack is hidden, moved or resized, keys act on the old area.

**Fix:** read last frame's `rack_rect`, or move the swap above `handle_keys`. **Test:** none (one frame).

### - [x] 549. Ctrl+V over the rack with no rack shown does nothing and says nothing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `paste_effects` says "Show a rack to paste the effects into..." when no rack is shown.. Test: `issue549_a_paste_with_no_rack_says_so`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/layout.rs:629`: `paste_effects()` returns false without a status when no rack is shown (no file in Waveform, no clip selected on the Clip tab).

**Fix:** say "Show a rack to paste into" when `paste_effects` returns false. **Test:** the status explains a paste that had nowhere to go.

### - [x] 553. Edit Original in the clip's right-click menu does nothing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The clip menu sends `cmd:clip.edit_original`, and `run_at` runs any registered command id it has no arm for instead of dropping it. Test: `issue553_a_bare_command_id_still_runs`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:5044` sets `pending_cmd = Some("clip.edit_original")`, which goes to `self.run(other)` (`:5581`); `run` runs command ids only with the `cmd:` prefix and has no arm for it. The Clip menu's item works.

**Fix:** use `Some("cmd:clip.edit_original")` or `exec`. **Test:** Edit Original from the context menu opens the clip's file.

### - [x] 555. Snapping choices in the Multitrack Tools dropdown are lost at the next start (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The Multitrack snapping dropdown saves the preferences when a box changes. Test: by reading (popup)
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:1532`-`:1537`: the checkboxes change `prefs.snap_*` and `marker_snap` but nothing saves the preferences (the header-edge drag at `:3697` does).

**Fix:** save the preferences when a checkbox changes. **Test:** unticking Clip ends survives a restart.

### - [ ] 557. The pitch display and spectrogram can show another file's result (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The spectrogram's key holds the file id and audio version beside the data address (the pitch display's key was made the file and version with #621); the --screenshot check is not written.. Test: By reading
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:1430` (and part of the spectrogram key, `:1144`) keys the job by `Arc::as_ptr(&data)`; after a file is closed, another file's data can land at the same address and its old result is shown, with no new analysis until an edit.

**Fix:** key by file id and an edit counter, or by the `Arc` itself. **Test:** a new file at a reused address gets its own analysis.

### - [x] 558. Each visible grouped clip rebuilds the group numbers every frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `group_numbers()` is built once per frame before the clip loop. Test: by reading (performance)
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:3154` calls `s.group_numbers()` per grouped clip, which collects, sorts and builds a map of every group entry: quadratic in the number of grouped clips, every frame (400 grouped clips: about 160,000 inserts per frame).

**Fix:** compute `group_numbers()` once before the clip loop. **Test:** none (performance).

### - [x] 560. The Mixer's R button arms a track with no input (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The Mixer's R is greyed out and the arm cleared for a track that can't record, as in the track header. Test: by reading (drawing code)
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:5773` (`strip`) toggles `arm` without the `can_record()` check the track header makes (`:2331`-`:2334`); recording skips such tracks (`:5485`), and the arm vanishes once the Multitrack view is drawn.

**Fix:** pass `can_record` to `strip` and disable R as the header does. **Test:** R on a track with input None stays off.

### - [ ] 561. A free-space query that hangs stops the disk readout for the rest of the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/sysinfo.rs:258`: while a query is out, `self.disk` stays `Some`; if it never returns (a hung share), free space is never asked again and the status bar keeps an old value from another drive.

**Fix:** remember when and for which folder the query went out; after a timeout or a folder change, drop it and ask again. **Test:** a stand-in query that never answers is replaced after the timeout.

### - [x] 562. preferences.json.bad is overwritten with the lossy text (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The preferences load keeps the file's own bytes in `.json.bad` (`prefs::keep_original`), not the text read from them.. Test: `issue562_the_bad_copy_keeps_the_original_bytes`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/prefs.rs:712`: `load` writes the text over `.json.bad`, where `read_settings_file` had just kept the file's original bytes (item 220); a non-UTF-8 file with an unreadable field loses its only exact copy.

**Fix:** write `.json.bad` once (or the lossy copy under another name). **Test:** a non-UTF-8 preferences file with a bad field keeps its original bytes in .bad.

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

### - [x] 619. A damaged workspace weight no longer crashes but is never repaired (#449 in part) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): When workspaces load, every kept layout's group weights that are not finite or past 100,000 become 1, and such column sizes 260 (`Workspaces::repair_weights`); fixed-size (negative) weights stay.. Test: `issue619_damaged_workspace_weights_are_repaired`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/dock.rs:502`: `resize_pair` returns early on non-finite sizes, but nothing cleans weights on load (#449's Fix asked for it); `split` gives that group a NaN size, the column draws NaN rects and its splitter never moves.

**Fix:** replace non-finite or absurd weights with 1.0 when workspaces.json loads. **Test:** a workspace with weight 1e39 loads with a working splitter.

### - [x] 620. Match Loudness can show a stale measurement (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Match Loudness keys its cache by the file's audio version (`f.version`), which every edit raises.. Test: `issue620_match_loudness_follows_the_version`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/dock.rs:2102` (#448's fix) keys the cache by the audio's `Arc` address, which a new version can reuse after history trimming; `f.version` changes on every edit.

**Fix:** key on `f.version`. **Test:** an edit at a reused address is measured again.

### - [x] 621. A pitch analysis runs on after the pitch display is closed (#556 in part) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The pitch analysis is let go when the pitch display is not drawn and when the Waveform editor is not shown; its key is the file and its audio version; a refused thread leaves no job, so it is tried again (the spectrogram already starts through `par::spawn`).. Test: `issue621_closing_the_pitch_display_stops_its_analysis`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/ui_wave.rs:1444`: the analysis is stopped only when another job replaces it; closing the display or the file, or changing mode, keeps `pitch_job` and the analysis runs to the end holding the audio. A failed `Builder::spawn` leaves a job that never finishes and repaints every 200 ms without retrying. The spectrogram (`:332`) still uses `std::thread::spawn` (#563 half done).

**Fix:** drop `pitch_job` when the pitch area isn't drawn or the file changes, retry on spawn errors, and use `Builder::spawn` for the spectrogram too. **Test:** closing the pitch display stops the analysis.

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

## Tests and startup (38: 5 Medium, 33 Low)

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

### - [x] 434. On Windows `audiocraft --bench` prints nothing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `--bench` is in `CONSOLE_OPTIONS`. Test: `arg_tests::issue434_bench_prints_to_the_console`
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/main.rs:120`: `--bench` is missing from `CONSOLE_OPTIONS`, so `attach_console_for_output` never attaches the console, and the results (`:294`) and any error (`:296`) go nowhere; a failure exits with code 2 and no message.

**Fix:** add "--bench" to `CONSOLE_OPTIONS`. **Test:** `CONSOLE_OPTIONS` holds every option that prints.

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

### - [x] 441. `item34_effect_settings_from_outside_are_safe` can't fail if its JSON stops parsing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: Both parses `.expect` and the checks are unconditional. Test: the test passes with its checks running (by reading)
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/tests_review.rs:242`: both checks sit inside `if let Ok(e) = serde_json::from_value::<Effect>(...)`, so a renamed field or variant skips them silently and items 34 and 122 are no longer tested.

**Fix:** `.expect` the parse and keep the assertions unconditional. **Test:** renaming the field makes the test fail.

### - [x] 463. The reverb settings check can't fail if its JSON stops parsing (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: The parse `.expect`s and the check is unconditional. Test: the test passes with its check running (by reading)
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:926` (items 184, 185, 243): the assertions sit inside `if let Ok(e) = serde_json::from_value::<Effect>(wild)`, the mistake of #441 at a place it doesn't name; renaming the Reverb variant or `damping` skips them.

**Fix:** `.expect` the parse and keep the assertions unconditional. **Test:** renaming the field fails the test.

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

### - [x] 473. item104's test claims to check negative-length clips but doesn't (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: The test adds a negative-length clip and a sound one and asserts the load keeps only the sound one; the dead lines are gone. Test: the test itself
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:290`-`:296`: `let mut c = Session::new(..); let _ = &mut c;` is never used, and under "a clip of negative length is left out by the load" the test checks a track height; `sanitize_loaded` could stop dropping such clips (item 143) unnoticed.

**Fix:** add a negative-length clip and assert the load drops it, or remove the claim and the dead lines. **Test:** a `sanitize_loaded` that keeps the clip fails the test.

### - [ ] 480. The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/tests_review.rs:4225` (`clip_header_texts_never_overlap`, 0.29.1): at views (0, 60) and (0, 400) it only checks that the texts it found don't overlap, so a header that draws nothing passes; the positive checks run only for the narrowest view and depend on the demo's first clip. `effect_windows_have_no_overlapping_text` (`:4194`) leaves a `println!("OVERLAPS ...")` in.

**Fix:** assert the name (whole or cut) is drawn in every view, working out what fits from the clip's width on screen; remove the println. **Test:** a header that draws no name when zoomed out fails the test.

### - [x] 576. `--batch ... --out song.flac` writes a WAV file under that name (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `check_args` refuses an `--out` that isn't .wav, and --help says the batch run writes WAV. Test: `arg_tests::issue576_batch_out_must_be_a_wav_name`
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`src/main.rs:408` with `commands::run_batch` (`src/commands.rs:2543`): the output is always `audio::save_wav`, whatever --out's extension, and the run reports success; FLAC or MP3 players refuse the file.

**Fix:** refuse an --out that isn't .wav (or export in the named format), and say so in --help. **Test:** `--batch in.wav --do .. --out x.flac` fails with a message.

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

### - [ ] 679. #642's fix is partial: the decoder test folders still fail `trusted()` under umask 002, and the fallback can chmod `/tmp` (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/ffmpeg.rs:132` (`private_test_dir`) makes only its own two folders 0700, but `trusted()` also refuses a group-writable folder above them or a group-writable file. Under umask 002 (stock Fedora and Ubuntu desktops) cargo's folders are 0775 and the stand-in 0664, so `issue642_test_decoder_folders_are_trusted` and `item194_a_world_writable_decoders_folder_lists_nothing` fail. `:123`: when `current_exe()` fails, the fallback chmods the temp folder itself to 0700 (run as root without /proc, `/tmp` loses its sticky bit).

**Fix:** Pick a folder whose every ancestor passes (check with `trusted_by`, else skip with a note), chmod the stand-in, and never chmod a folder the helper didn't create. **Test:** Run both tests under `umask 002` on Linux.

### - [ ] 682. Moving the program-search tests dropped two checks (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

`src/programs.rs:95`: the Homebrew test no longer checks `/opt/homebrew/bin` and `/usr/local/bin` when a PATH is given; the removed per-OS URL check (`each_system_is_offered_only_builds_that_run_on_it`) has no counterpart in `every_build_is_pinned_over_https` (`converter.rs:1252`). Dropping `/usr/local/bin` or swapping `builds_for`'s entries passes every test.

**Fix:** Restore both checks, the second against `builds_for`. **Test:** The restored assertions.

### - [ ] 702. Whether the tests start a real FFmpeg depends on the developer's machine (unconfirmed) (Low)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 4, files)

`src/converter.rs:490`: `every_command_*` runs `file.convert_unsupported` (`tests_app.rs:211`-`:221`); `open_converter` calls `current_ffmpeg`, which looks in the real per-user data folder (`ffmpeg::install_root` has no `cfg(test)` redirect). After one Download FFmpeg, every run starts `ffmpeg.exe -version` (up to 5 s) and reads that folder each second (see the hang a fake ffmpeg.exe once caused in rebuild_check).

**Fix:** Under `cfg(test)`, point `install_root` at an empty temporary folder and ignore saved paths. **Test:** Under `cfg(test)`, `install_root()` is inside the test temp folder.

### - [ ] 710. `looks_runnable`, the guard against Windows' 16-bit box, lost its only test (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup)

`src/ffmpeg.rs:26`: issue377 was deleted; `looks_runnable` still guards `probe_version` and `check_ffmpeg`, but no test calls it (on Linux `a_chosen_file_that_is_not_ffmpeg_is_refused` stops at `trusted` first). Making it always true keeps the suite green. The deleted item197 and item300 guarded the old selection checks (#668).

**Fix:** Restore the asserts. **Test:** A text ffmpeg.exe is refused; `stand_in_program()` and `current_exe()` are accepted.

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

### - [ ] 716. A non-UTF-8 command-line argument crashes startup (Medium)

- **Status:** Open
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 7, tests, build and startup (pre-existing))

`src/main.rs:149` (`attach_console_for_output`), `:265`, `:271`: `std::env::args()` panics on an argument that isn't valid Unicode, which also makes FIXED #68 unreachable from the command line. Example: on Linux, double-clicking `caf\xe9.wav` (Exec=audiocraft %F) exits with a panic before any window.

**Fix:** Use `args_os()` and keep file arguments as `OsString`/`PathBuf`. **Test:** A pure `parse_args` over `OsString` returns that path.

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

## Build and release (8: 8 Low)

### - [ ] 444. The packaging check doesn't look at the Python build scripts (Low)

- **Status:** Fixed in part, see #717
- **Note:** 2026-12-14: max review of 78cddadd..de21ae5e found the fix partial; the rest is #717.
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The check scans `scripts/*.py` as well as `scripts/*.sh`. Test: `python scripts/check-build-files.py` prints OK
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`scripts/check-build-files.py:193` scans only `scripts/*.sh`; `build-windows-installer.py` and `build-linux-cross.py` read `docs/COMMANDS.md`, `packaging/linux/*.sh` and `vendor/ffmpeg`, so a folder only they need is never flagged (AGENTS.md: such folders go into build-files.txt).

**Fix:** include `scripts/*.py` in the scan. **Test:** a folder read only by a .py script and missing from build-files.txt makes the check fail.

### - [x] 577. check-case.py can't find a case mismatch on Windows (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: `exact` makes the path absolute as written (no `resolve()`), and the Linux CI test job runs the script. Test: `exact('SRC/MAIN.RS')` is false on Windows, `src/main.rs` true; the script prints OK
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`scripts/check-case.py:22` (`exact`) calls `p.resolve()` first, which on Windows returns the on-disk case (`SRC/MAIN.RS` resolves to `src\main.rs`), so every existing path matches; the `mod` and `#[path]` checks go through it too, and CI doesn't run the script. A wrong-case include passes here and breaks the Linux build.

**Fix:** compare against `os.listdir` from the unresolved absolute path, and run the script in the Linux CI job. **Test:** a path written in the wrong case is reported on Windows.

### - [x] 582. check-build-files.py checks only the first part of each path the code reads (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The check keeps each read path whole and honours the `!` exclusions (the bundled FFmpeg is named as fetched on its own). Test: an unlisted `tests/midi` read added by hand is reported, then removed
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`scripts/check-build-files.py:92`-`:94` keep `split("/")[0]`, and `is_listed` accepts any entry under that name, so `tests/midi` read by a test passes because `tests/fixtures/` is listed; the `!` exclusions are ignored too.

**Fix:** keep the full relative path and check it against entries and exclusions. **Test:** a read of an unlisted `tests/midi` folder is reported.

### - [x] 588. compare-bench.py crashes on `--names` with fewer than two names (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `--names` needs two names that aren't options; otherwise the usage is printed. Test: run with one name: the usage, no traceback
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`scripts/compare-bench.py:32` unpacks `args[i + 1:i + 3]` into two names without a length check: `--names Windows` ends in a ValueError traceback.

**Fix:** check for two names and print the usage otherwise. **Test:** none (a developer script).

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

## CI (5: 5 Low)

### - [x] 445. The fix-list issue can link to an ISSUES file that main doesn't have (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): The report links ISSUES(N).md and FIXED.md at `$GITHUB_SHA`, the commit it was made from. Test: by reading (CI script)
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`.github/review-report.py:106` takes the name from the branch's checkout (`ISSUES(N).md`) but links to `blob/main/`; a branch whose count differs gives a 404 until it is merged.

**Fix:** link to `blob/$GITHUB_SHA/` instead of main. **Test:** the link uses the commit.

### - [x] 579. Every branch deletion shows a failed Review run (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, working tree on `main` (not committed yet, 0.32.10): `publish-report` is skipped on a `delete` event. Test: by reading (workflow)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/workflows/review.yml:71`: on a `delete` event `review` is skipped, but `publish-report` runs (`!cancelled()`) and fails downloading the missing `review-report` artifact.

**Fix:** use `if: ${{ !cancelled() && github.event_name != 'delete' }}`. **Test:** none (CI).

### - [ ] 583. The cut fix list points to an artifact that holds the same cut list (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/review-report.py:141`: "full list in the run's review-report artifact", but the artifact is the same cut `review-report.md`; later lint kinds still add their `### code` headings after the cut (`:129`), leaving empty sections.

**Fix:** write the full list to a second file uploaded as the artifact, and add a heading only when an item under it fits. **Test:** none (CI).

### - [x] 584. A clippy run stopped by an error in vendor/ is reported as run with 0 errors (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: A failed clippy build counts as run only when one of its errors is in the project's own code. Test: the report script fed a vendor-only error says it did not run, an own-code error that it ran
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/review-report.py:54`-`:70`: the vendor error is filtered out but still counts in `messages`, so `ran` is true and the job passes.

**Fix:** report "clippy did not finish" when the build failed and none of the errors are in the project's own code. **Test:** none (CI).

### - [ ] 589. The test suite runs only on Linux in CI, while most users install the Windows build (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`.github/workflows/build.yml:174`: a release is published once the Linux tests pass; Windows-only code (`cfg(windows)` paths, the installer's quoting) is never tested in CI.

**Fix:** add a windows-latest `cargo test --offline --locked -- --test-threads=1` that the release needs. **Test:** none (CI).

## Code quality (15: 15 Low)

### - [x] 333. The snap-target panel is an egui popup (kept on purpose) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.34.0 (CraftLibs task 2): The snap targets are a craft `Popover` hung from their arrow; a press outside closes it and still reaches the tool buttons. Test: `tests_app` snap-panel test (it opens, ticks and closes it with the tool buttons answering)
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Kept on purpose, could go later: the tool buttons beside it must answer while it is open, and a craft menu takes the click that closes it.

### - [x] 334. egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.34.0 (CraftLibs task 2): Preferences, Help, Relink Media, the Rack effect windows and the Track EQ are craft-ui's own window (`craft_ui_panels::dialog::Dialog` through `cw::tool_window`). Test: their app tests (Preferences' Escape rules #451 and #616, Relink, Help, the Rack windows) pass on it
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Kept on purpose, could go later: their chrome is AudioCraft's craft header and frame (`cw::window_header`, `cw::window_frame`); the window itself is still egui's.

### - [x] 357. Doc comments sit on the wrong items in audio.rs and mcp.rs (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: Each comment is above its own item: `set_rack`, `widest`, `ChainCache::flush`, `proc_for`, `clip_ref`, `is_edit`, `add_bext`; the repeated "(REVIEW item 46)" is gone. Test: by reading (comments)
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/engine.rs:172`: "Set the file effects rack..." heads `live_chain`, not `set_rack`; `:1049`-`:1051`: `widest`'s doc runs into `out_total`'s, leaving `widest` without one; `:399`-`:401` repeat "(REVIEW item 46)" (added by part 1's review, 2026-12-08). `src/session.rs:2100`: "Clear every track, clip and master effect's held sound" heads `ChainCache::leads`, not `flush` (`:2241`), and `src/dsp.rs:5004`: "The processor running the `nth` enabled slot" heads `adopt_slot`, not `proc_for` (`:5024`) (added by part 1's second pass, 2026-12-09). `src/mcp.rs:2334`: "The (track, clip) indices of a clip tool's arguments." heads `route_out`, not `clip_ref` (`:2722`) (part 3's second pass, 2026-12-09). `src/audio.rs:754`: "Insert a Broadcast Wave `bext` chunk into WAV bytes" now documents `MARKERS_KEY`, and `add_bext` has none. `src/mcp.rs:2288`: "Whether a message ... holds an edit" now heads `enum Held`, not `is_edit` (`:2307`).

**Fix:** move each comment back above its function. **Test:** none (comments).

### - [x] 366. Test helpers' doc comments still say 5 s (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: The helpers' comments say `WAIT_DEADLINE`; `wait_for`'s old line is gone. Test: by reading (comments)
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/tests_app.rs:3471` (`wait_relinks`) and `src/tests_rules.rs:352` (`wait_clear_missing`) say "at most 5 s" but wait `WAIT_DEADLINE` (60 s); `wait_for` (`src/tests_app.rs:8898`) has its old doc line left above the new one. One failing wait now takes half of AGENTS.md's 120 s limit.

**Fix:** fix the comments; consider a shorter deadline. **Test:** none (comments).

### - [x] 443. build-macos.sh names a workflow that doesn't exist (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: The comment names the macOS jobs in build.yml. Test: by reading (a comment)
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`scripts/build-macos.sh:4` says `.github/workflows/build-macos.yml` runs it; the macOS jobs are in `.github/workflows/build.yml`.

**Fix:** name build.yml in the comment. **Test:** none (a comment).

### - [ ] 479. Every clip header with a long name lays its name out several times each frame (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/ui_multi.rs:842` (`fit_end`, 0.29.1) searches by halving and builds a String and a galley at each step, for every visible clip whose name doesn't fit, on every repaint (about log2(length)+2 layouts per clip). egui caches galleys, so the cost is hashing and allocation, but a zoomed-out session with hundreds of clips pays it each frame (REVIEW.md part 6: slow work every frame).

**Fix:** remember the shortened name per clip keyed by (name, width rounded) in `ui.data`. **Test:** none (performance).

### - [x] 566. `--bench` output names lose a dotted part, and the docs promise a mixdown row (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: `bench::with_suffix` adds `.md`/`.tsv` to the name as given; the docs no longer promise a mixdown row. Test: `issue566_bench_names_keep_their_dotted_parts`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/bench.rs:372`: `out.with_extension("md")` replaces what looks like an extension, so `results-0.29.2` writes `results-0.29.md`/`.tsv` and the next version overwrites them; the module docs promise a mixdown row that is never measured.

**Fix:** append `.md` and `.tsv` to the name as given; add the row or drop it from the docs. **Test:** none (a developer tool).

### - [x] 568. The Lucide SVG reader misreads exponents and compact arc flags (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: The scanner reads exponents, and in an arc the two flags as single digits. Test: `issue568_icon_paths_read_exponents_and_compact_arc_flags` (both parts fail when undone)
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/lucide.rs:419`: "1e-3" is split into 1 and -3, and "a2 2 0 01-2 2" reads the flags "01" as one number; the current icons avoid both, and the test only checks that a path parses.

**Fix:** read exponents in the number scanner and arc flags as single digits. **Test:** "M3 3a2 2 0 01-2 2" parses to the expected arc.

### - [x] 587. main.rs: a doc comment on the wrong item, a stray allow, and --help missing options (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.12: The icon comment is on `app_icon`, the stray `allow(unused_mut)` is gone, and --help lists `--pitch`, `--selshot`, `--workspace` and `--probe-plugin`. Test: by reading (docs)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`src/main.rs:507`: "The window and taskbar icon…" sits above `mod linux_libs`, not `fn app_icon`; `#[allow(unused_mut)]` at `:464` is on a `let` without `mut`; `--help` (`:97`) leaves out `--probe-plugin`, `--workspace`, `--pitch` and `--selshot`, which `check_args` accepts.

**Fix:** move the comment, drop the allow, list the options. **Test:** none (docs).

### - [x] 598. The `Snapshot` doc comment doesn't mention the session identity (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-13, 0.32.13: The doc comment names the session `uid` and why it is there. Test: by reading (a comment)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/mcp.rs:684`: the comment lists position, length, step name and markers, not the `uid` added by #394, which now decides the 'another session was opened' report.

**Fix:** name the uid and why it is there. **Test:** none (a comment).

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
