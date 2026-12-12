# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-12: 278 open issues** (0 High, 85 Medium, 193 Low; 117 open, 23 fixed in part, 138 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 340 | Audio engine | Medium | Under heavy load the input callbacks give up and write silence into the take | Fixed | 2026-12-08 | 2026-12-11 |
| 341 | Audio engine | Medium | Flushing effects pauses playback while a take records, and can let old audio into the cleared effects | Fixed | 2026-12-08 | 2026-12-11 |
| 350 | Audio engine | Medium | Blocks missed while stopped are skipped from the start of the next Play | Fixed | 2026-12-08 | 2026-12-11 |
| 352 | Audio engine | Medium | Live automation of effects that hold lists still copies them on the audio thread | Fixed in part | 2026-12-08 | 2026-12-09 |
| 367 | Audio engine | Medium | Input blocks missed before Record are written into the new take as silence | Fixed | 2026-12-08 | 2026-12-11 |
| 368 | Audio engine | Medium | Extra output devices still wait on the engine lock without a limit | Fixed in part | 2026-12-08 | 2026-12-09 |
| 375 | Audio engine | Low | If the input probe thread can't start, the input count stays at 2 for the session | Fixed | 2026-12-08 | 2026-12-12 |
| 482 | Audio engine | Medium | Fader, pan and Mute automation act early by the track rack's latency | Fixed | 2026-12-09 | 2026-12-10 |
| 483 | Audio engine | Low | On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end | Open | 2026-12-09 |  |
| 484 | Audio engine | Medium | With a latent effect on the Master, the metronome is late by its latency | Fixed | 2026-12-09 | 2026-12-10 |
| 485 | Audio engine | Medium | Clip effects with latency are not compensated, and their last samples are lost | Fixed | 2026-12-09 | 2026-12-11 |
| 486 | Audio engine | Medium | Any edit during playback briefly puts automated effects back to their static settings | Fixed | 2026-12-09 | 2026-12-10 |
| 487 | Audio engine | Medium | With a track on a hardware output pair, every pre-roll block allocates on the audio thread | Fixed in part | 2026-12-09 | 2026-12-09 |
| 488 | Audio engine | Low | A panic in one worker of a parallel export is dropped, and the export reports success | Fixed | 2026-12-09 | 2026-12-12 |
| 490 | Audio engine | Medium | A plug-in on a file with more than two channels processes only channels 1-2 | Fixed | 2026-12-09 | 2026-12-11 |
| 591 | Audio engine | Medium | An extra output device now plays dropouts and falls behind the main one under load (#368's change) | Fixed | 2026-12-09 | 2026-12-09 |
| 592 | Audio engine | Medium | After a band count change while playing, automating an EQ copies it on the audio thread again (#352 back) | Fixed | 2026-12-09 | 2026-12-09 |
| 593 | Audio engine | Low | A lost rebuild answer can freeze a list effect's automation (to confirm) | Open | 2026-12-09 |  |
| 594 | Audio engine | Low | Building waveform peaks can still crash when no thread can start (#369 in part) | Fixed | 2026-12-09 | 2026-12-12 |
| 346 | Security and network | Low | If the window can't open, files handed over during startup are lost and the record stays | Open | 2026-12-08 |  |
| 354 | Security and network | Low | A silent program on the recorded port can hold startup for 6 to 12 s | Open | 2026-12-08 |  |
| 376 | Security and network | Medium | Export can run an ffmpeg found through a relative decoder folder | Fixed | 2026-12-08 | 2026-12-11 |
| 377 | Security and network | Medium | Video import still takes PATH's ffmpeg without checking it runs or can be trusted | Fixed | 2026-12-08 | 2026-12-11 |
| 378 | Security and network | Medium | A version probe can still hang the interface after its 5 s limit | Fixed | 2026-12-08 | 2026-12-11 |
| 379 | Security and network | Low | A hand-over can drop some of its files without a word | Open | 2026-12-08 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 381 | Security and network | Low | `instance.json` can name a listener that never answers | Open | 2026-12-08 |  |
| 382 | Security and network | Low | A connection thread that panics never gives back its slot | Open | 2026-12-08 |  |
| 383 | Security and network | Low | Two AudioCraft windows downloading the same build at once overwrite each other's files | Open | 2026-12-08 |  |
| 384 | Security and network | Low | A decoder download has no size or total-time limit | Open | 2026-12-08 |  |
| 385 | Security and network | Low | A hash-only line in a checksum list is taken for any file | Open | 2026-12-08 |  |
| 503 | Security and network | Medium | A half-unpacked decoder in the staging folder is listed as installed and can be run | Fixed | 2026-12-09 | 2026-12-11 |
| 504 | Security and network | Medium | Opening several files at once from Explorer opens several AudioCraft windows | Fixed | 2026-12-09 | 2026-12-11 |
| 505 | Security and network | Medium | A new start sends its token and file paths before it knows the listener is AudioCraft | Fixed | 2026-12-09 | 2026-12-11 |
| 506 | Security and network | Low | A file double-clicked while AudioCraft closes can be lost | Open | 2026-12-09 |  |
| 507 | Security and network | Medium | On Linux with umask 002 a downloaded decoder is refused right after the download | Fixed | 2026-12-09 | 2026-12-11 |
| 508 | Security and network | Low | instance.json (token and proof) can be written outside the private folder | Open | 2026-12-09 |  |
| 509 | Security and network | Low | A new start lets an unchecked process take the foreground | Open | 2026-12-09 |  |
| 510 | Security and network | Low | A decoder probed for its version can fill memory | Open | 2026-12-09 |  |
| 511 | Security and network | Low | Cancel doesn't stop a decoder download while it unpacks | Open | 2026-12-09 |  |
| 512 | Security and network | Medium | A session can still make AudioCraft contact a network server through a device path | Fixed | 2026-12-09 | 2026-12-11 |
| 513 | Security and network | Medium | Importing Application Settings can set this computer's MCP token to one the file chose | Fixed | 2026-12-09 | 2026-12-11 |
| 514 | Security and network | Medium | A settings file can still write instance.json by changing its letter case | Fixed | 2026-12-09 | 2026-12-11 |
| 515 | Security and network | Low | Locate... in Relink Media touches a network path from the session | Open | 2026-12-09 |  |
| 386 | MCP | Medium | After Allow, a change can land on another clip, effect or keyframe than the one shown | Fixed | 2026-12-08 | 2026-12-11 |
| 387 | MCP | Medium | The assistant can change the selection while its command waits for Allow | Fixed | 2026-12-08 | 2026-12-11 |
| 388 | MCP | Medium | The Allow window can hide part of a change | Fixed | 2026-12-08 | 2026-12-11 |
| 389 | MCP | Medium | A change can run after the assistant was told 504 and retried | Fixed | 2026-12-08 | 2026-12-11 |
| 391 | MCP | Low | get_changes misses edits once a file's history is full | Fixed in part | 2026-12-08 | 2026-12-12 |
| 392 | MCP | Low | At "Navigate & play" the assistant can change the saved session through the metronome | Fixed | 2026-12-08 | 2026-12-12 |
| 393 | MCP | Low | The Allow window promises Ctrl+Z for commands that have no undo | Fixed | 2026-12-08 | 2026-12-12 |
| 395 | MCP | Low | get_changes can drop changes without saying so | Fixed | 2026-12-08 | 2026-12-12 |
| 396 | MCP | Low | add_clip can make a 257th track, and moving or removing a clip ignores its group | Fixed | 2026-12-08 | 2026-12-12 |
| 397 | MCP | Low | The MCP server accepts `Origin: null` | Fixed | 2026-12-08 | 2026-12-12 |
| 398 | MCP | Low | A failed MCP server start is retried every frame | Fixed | 2026-12-08 | 2026-12-12 |
| 492 | MCP | Medium | In a batch, the Allow window hides the navigation calls that decide what the edit acts on | Fixed | 2026-12-09 | 2026-12-11 |
| 494 | MCP | Low | Automation on a plug-in setting is limited to 0 up to its current value | Open | 2026-12-09 |  |
| 495 | MCP | Low | At "Navigate & play", an assistant can make undo steps and drop the person's Redo through view.volume_automation | Fixed | 2026-12-09 | 2026-12-12 |
| 496 | MCP | Low | The Allow window promises Ctrl+Z for Waveform marker and rack commands that have no undo | Fixed | 2026-12-09 | 2026-12-12 |
| 497 | MCP | Medium | The Allow window can be clicked by accident the moment it appears | Fixed | 2026-12-09 | 2026-12-11 |
| 498 | MCP | Medium | Edit tools still run while a dialog waits for the person | Fixed | 2026-12-09 | 2026-12-11 |
| 499 | MCP | Low | A request found stale near the time limit gets an empty 202 and the assistant waits for ever | Fixed | 2026-12-09 | 2026-12-12 |
| 500 | MCP | Low | The Origin check accepts a local origin with no port | Fixed | 2026-12-09 | 2026-12-12 |
| 501 | MCP | Low | set_automation and set_curve mark the session changed when nothing changed | Fixed | 2026-12-09 | 2026-12-12 |
| 502 | MCP | Low | Requests queued when MCP settings change are told "did not answer in time" | Fixed | 2026-12-09 | 2026-12-12 |
| 596 | MCP | Low | `clip: null` and `to_track: null` are now refused | Open | 2026-12-09 |  |
| 597 | MCP | Low | A lane on a setting with a non-finite range gets "the effect is no longer there" | Fixed | 2026-12-09 | 2026-12-12 |
| 351 | Files: open, import, export | Medium | On Linux a downloaded FFmpeg build can be ignored afterwards | Fixed | 2026-12-08 | 2026-12-11 |
| 353 | Files: open, import, export | Medium | Relinking to a file that is already open makes no undo step | Fixed in part | 2026-12-08 | 2026-12-09 |
| 358 | Files: open, import, export | Medium | A decoder download that can't be put in place deletes the build already there | Fixed | 2026-12-08 | 2026-12-11 |
| 359 | Files: open, import, export | Medium | A downloaded decoder that doesn't run still replaces a working one | Fixed | 2026-12-08 | 2026-12-11 |
| 362 | Files: open, import, export | Low | A BtbN rebuild during a download looks like a tampered download | Open | 2026-12-08 |  |
| 369 | Files: open, import, export | Medium | Building waveform peaks for a long file can start hundreds of threads and crash | Fixed in part | 2026-12-08 | 2026-12-09 |
| 371 | Files: open, import, export | Medium | A file that fails partway through decoding opens as if complete | Fixed | 2026-12-08 | 2026-12-11 |
| 373 | Files: open, import, export | Low | Cached peaks ignore the "clip float files on open" setting | Fixed | 2026-12-08 | 2026-12-12 |
| 374 | Files: open, import, export | Low | A failed MP3/AAC export leaves its temporary WAV, and long exports get the wrong advice | Fixed | 2026-12-08 | 2026-12-12 |
| 400 | Files: open, import, export | Medium | Imported settings choose which program AudioCraft runs as the video decoder | Fixed | 2026-12-08 | 2026-12-11 |
| 403 | Files: open, import, export | Low | A group id near u64::MAX in a session gives every new track and clip the same id | Fixed | 2026-12-08 | 2026-12-12 |
| 404 | Files: open, import, export | Medium | Relinking a file can throw away edits made while its audio is read | Fixed | 2026-12-08 | 2026-12-11 |
| 405 | Files: open, import, export | Low | After a split, each part keeps a fade that can be longer than itself | Fixed | 2026-12-08 | 2026-12-12 |
| 406 | Files: open, import, export | Low | A video whose sound runs far past its claimed length fills memory | Fixed | 2026-12-08 | 2026-12-12 |
| 408 | Files: open, import, export | Low | A .sesx save lowers envelope volumes above +6 dB without a word | Fixed | 2026-12-08 | 2026-12-12 |
| 409 | Files: open, import, export | Low | A video export can write over the source video it is reading | Fixed | 2026-12-08 | 2026-12-12 |
| 410 | Files: open, import, export | Low | An import can stay "loading" for ever when reading its metadata panics | Fixed | 2026-12-08 | 2026-12-12 |
| 411 | Files: open, import, export | Low | On Unix, opening a session that is a FIFO or device never finishes | Fixed | 2026-12-08 | 2026-12-12 |
| 412 | Files: open, import, export | Low | Revert to Saved keeps the old sample type and markers, and decodes on the interface thread | Fixed in part | 2026-12-08 | 2026-12-12 |
| 413 | Files: open, import, export | Low | Video playback and export threads still panic when the system refuses a thread | Fixed | 2026-12-08 | 2026-12-12 |
| 491 | Files: open, import, export | Low | Converting to a much lower sample rate aliases | Open | 2026-12-09 |  |
| 516 | Files: open, import, export | Low | Relinking two missing files with the same name links both to one disk file | Fixed | 2026-12-09 | 2026-12-12 |
| 521 | Files: open, import, export | Medium | Close Unused Media closes files that undo steps still need | Fixed in part | 2026-12-09 | 2026-12-09 |
| 522 | Files: open, import, export | Medium | A session with millions of keyframes runs AudioCraft out of memory when opened | Fixed in part | 2026-12-09 | 2026-12-09 |
| 523 | Files: open, import, export | Low | Insert Files and Open Append open their dialog showing only session files | Fixed | 2026-12-09 | 2026-12-12 |
| 524 | Files: open, import, export | Low | With Native preview, a video claiming a huge width makes a gigabyte frame per request | Fixed | 2026-12-09 | 2026-12-12 |
| 525 | Files: open, import, export | Low | More thread starts in video import and the version probe panic when the system refuses a thread | Fixed | 2026-12-09 | 2026-12-12 |
| 590 | Files: open, import, export | Low | Every AIFF and FLAC file opens as 32-bit, whatever its depth | Fixed | 2026-12-09 | 2026-12-12 |
| 599 | Files: open, import, export | Medium | Opening a session cuts automation past 20,000 keyframes | Fixed in part | 2026-12-09 | 2026-12-10 |
| 600 | Files: open, import, export | Medium | A hostile session can still run AudioCraft out of memory through many clips with keyframes (#522 in part) | Fixed | 2026-12-09 | 2026-12-11 |
| 601 | Files: open, import, export | Medium | File > Close still breaks Undo for a file an undo step uses (#521 in part) | Fixed | 2026-12-09 | 2026-12-09 |
| 602 | Files: open, import, export | Low | A copied clip can paste back silent after a relink or Close Unused Media | Fixed | 2026-12-09 | 2026-12-12 |
| 603 | Files: open, import, export | Low | The export name typed is shortened or replaced without a word | Fixed | 2026-12-09 | 2026-12-12 |
| 604 | Files: open, import, export | Low | Close Unused Media keeps files that undo steps use without saying so | Fixed | 2026-12-09 | 2026-12-12 |
| 605 | Files: open, import, export | Low | The .sesx own-file marker resets to false instead of the earlier value | Fixed | 2026-12-09 | 2026-12-12 |
| 606 | Files: open, import, export | Low | Automation lanes for effects past slot 64 stay after the rack is cut (to confirm) | Fixed | 2026-12-09 | 2026-12-12 |
| 342 | Effects and plug-ins | Medium | An open plug-in editor can stay on the old instance after the playing one is replaced | Fixed | 2026-12-08 | 2026-12-10 |
| 360 | Effects and plug-ins | Medium | A remembered VST3 is loaded from folders no longer in use | Fixed | 2026-12-08 | 2026-12-11 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Open | 2026-12-08 |  |
| 364 | Effects and plug-ins | Low | Rack effect windows copy the slot and take the engine lock every frame for every effect | Open | 2026-12-08 |  |
| 365 | Effects and plug-ins | Low | The Effect dialog never clears the readings it shows | Open | 2026-12-08 |  |
| 416 | Effects and plug-ins | Medium | Automating a delay time resizes delay lines on the audio thread | Fixed in part | 2026-12-08 | 2026-12-09 |
| 417 | Effects and plug-ins | Medium | Effects added while playing build their big buffers on the audio thread | Fixed | 2026-12-08 | 2026-12-10 |
| 418 | Effects and plug-ins | Low | Chorus/Flanger, Analog Delay and Phaser tails sink into denormals | Open | 2026-12-08 |  |
| 420 | Effects and plug-ins | Low | At low sample rates the Phaser goes unstable and silences the chain after it | Open | 2026-12-08 |  |
| 421 | Effects and plug-ins | Low | An extreme EQ gain makes a band go silent for good | Open | 2026-12-08 |  |
| 422 | Effects and plug-ins | Low | `change_speed` has no ratio limit (hardening) | Fixed | 2026-12-08 | 2026-12-12 |
| 423 | Effects and plug-ins | Low | The Multiband Compressor leaves channels past the 8th unprocessed | Open | 2026-12-08 |  |
| 424 | Effects and plug-ins | Low | Vocal Tract's glottal phase runs away at very high pitch | Open | 2026-12-08 |  |
| 476 | Effects and plug-ins | Low | The EQ graph no longer labels 60, 80 and 90 Hz, even where they fit | Open | 2026-12-08 |  |
| 477 | Effects and plug-ins | Low | A guide name moved left of its line can run past the graph's left edge | Open | 2026-12-08 |  |
| 527 | Effects and plug-ins | Medium | Opening the Parametric EQ cuts band gains beyond ±15 dB and frequencies above 22 kHz | Fixed in part | 2026-12-09 | 2026-12-09 |
| 528 | Effects and plug-ins | Medium | Automating a reverb's Decay or Pre-delay rebuilds it at every step, cutting its tail | Fixed in part | 2026-12-09 | 2026-12-09 |
| 529 | Effects and plug-ins | Low | In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead | Open | 2026-12-09 |  |
| 530 | Effects and plug-ins | Low | With "Smooth curves through fade points" off, fades with points still curve | Open | 2026-12-09 |  |
| 531 | Effects and plug-ins | Low | Opening a plug-in's Generic Controls nudges its values and marks the session changed | Open | 2026-12-09 |  |
| 532 | Effects and plug-ins | Low | After reordering or removing a rack slot, the multi-pick points at other effects | Open | 2026-12-09 |  |
| 533 | Effects and plug-ins | Low | A new preset can get the name of an existing one | Open | 2026-12-09 |  |
| 534 | Effects and plug-ins | Low | Bypassing a plug-in from the Plug-ins panel can't be undone | Open | 2026-12-09 |  |
| 535 | Effects and plug-ins | Low | Vocal Tract says "igh" words as "ei" | Open | 2026-12-09 |  |
| 536 | Effects and plug-ins | Low | Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change | Open | 2026-12-09 |  |
| 595 | Effects and plug-ins | Medium | New delays reserve seconds of memory on the audio thread on their first block | Fixed | 2026-12-09 | 2026-12-11 |
| 607 | Effects and plug-ins | Medium | Analog Delay can still allocate on the audio thread when time plus spread passes 5.5 s (#416 in part) | Fixed | 2026-12-09 | 2026-12-11 |
| 608 | Effects and plug-ins | Medium | Guitar Suite allocates on the audio thread when its Mix drops below 1 (#414's fix) | Fixed | 2026-12-09 | 2026-12-11 |
| 609 | Effects and plug-ins | Low | Opening the Parametric EQ now cuts 21.6-22 kHz at 44.1 kHz, and still cuts gains beyond ±96 dB (#527 in part) | Open | 2026-12-09 |  |
| 610 | Effects and plug-ins | Low | rack_set's by-place fallback can put a removed effect's lanes on another effect | Open | 2026-12-09 |  |
| 344 | Interface | Low | A grouped clip's trim drag that goes out and back leaves the group out of step | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 347 | Interface | Low | Preferences > Video shows "Other:" after a Cancel while the decoder is automatic | Fixed | 2026-12-08 | 2026-12-12 |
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
| 450 | Interface | Medium | With Brightness or Saturation moved, every colour lookup rebuilds the whole palette | Fixed | 2026-12-08 | 2026-12-11 |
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
| 475 | Interface | Low | A Rack Effect window taller than the screen can no longer be shrunk | Open | 2026-12-08 |  |
| 478 | Interface | Low | A clip name with leading spaces can be shortened to a bare "…" | Open | 2026-12-08 |  |
| 538 | Interface | Medium | On Windows, Shift+Delete now runs Cut instead of Ripple Delete (0.29.2) | Fixed in part | 2026-12-09 | 2026-12-09 |
| 542 | Interface | Medium | A zero-length Waveform selection counts as the whole file | Fixed in part | 2026-12-09 | 2026-12-09 |
| 544 | Interface | Low | Dragging a keyframe on a plug-in setting's lane can crash on a NaN range | Open | 2026-12-09 |  |
| 546 | Interface | Low | Import Markers in the Waveform editor makes no undo step | Open | 2026-12-09 |  |
| 547 | Interface | Low | Moving, duplicating or adding tracks leaves the rack's multi-pick on the old track index | Fixed | 2026-12-09 | 2026-12-12 |
| 548 | Interface | Low | Keys test the Effects Rack's place from two frames back | Fixed | 2026-12-09 | 2026-12-12 |
| 549 | Interface | Low | Ctrl+V over the rack with no rack shown does nothing and says nothing | Fixed | 2026-12-09 | 2026-12-12 |
| 552 | Interface | Low | The time ruler labels some minute marks "0:60" or "2:60" | Fixed | 2026-12-09 | 2026-12-12 |
| 553 | Interface | Low | Edit Original in the clip's right-click menu does nothing | Open | 2026-12-09 |  |
| 555 | Interface | Low | Snapping choices in the Multitrack Tools dropdown are lost at the next start | Open | 2026-12-09 |  |
| 556 | Interface | Medium | With the pitch display open, every edit starts another whole-file pitch analysis that is never stopped | Fixed in part | 2026-12-09 | 2026-12-09 |
| 557 | Interface | Low | The pitch display and spectrogram can show another file's result | Fixed in part | 2026-12-09 | 2026-12-12 |
| 558 | Interface | Low | Each visible grouped clip rebuilds the group numbers every frame | Open | 2026-12-09 |  |
| 559 | Interface | Medium | Closing the Track EQ without a change renames the last undo step, and Undo then undoes it | Fixed in part | 2026-12-09 | 2026-12-09 |
| 560 | Interface | Low | The Mixer's R button arms a track with no input | Open | 2026-12-09 |  |
| 561 | Interface | Low | A free-space query that hangs stops the disk readout for the rest of the session | Open | 2026-12-09 |  |
| 562 | Interface | Low | preferences.json.bad is overwritten with the lossy text | Fixed | 2026-12-09 | 2026-12-12 |
| 563 | Interface | Low | The spectrogram and pitch jobs crash the app when no thread can be started | Fixed | 2026-12-09 | 2026-12-12 |
| 564 | Interface | Low | `count_slider` clamps with bounds from its parameters | Fixed | 2026-12-09 | 2026-12-12 |
| 565 | Interface | Low | A lasso drawn along 0 Hz on the linear scale adds no points | Open | 2026-12-09 |  |
| 611 | Interface | Medium | Undo and Redo can change a file's save format chosen outside Convert Sample Type | Fixed | 2026-12-09 | 2026-12-11 |
| 612 | Interface | Medium | Closing the Track EQ can still rename another edit's undo step (#559 in part) | Fixed | 2026-12-09 | 2026-12-11 |
| 613 | Interface | Medium | On Windows, Shift+Delete can still run Cut (#538 in part) | Fixed | 2026-12-09 | 2026-12-11 |
| 614 | Interface | Medium | A zero-length selection now makes Crop empty the file and Cut empty the clipboard (#542 in part) | Fixed | 2026-12-09 | 2026-12-11 |
| 615 | Interface | Medium | Relink leaves the old per-step formats, so Undo can set the wrong bit depth | Fixed | 2026-12-09 | 2026-12-11 |
| 616 | Interface | Medium | Esc in a Preferences text field other than the search still cancels the window (#451 in part) | Fixed | 2026-12-09 | 2026-12-11 |
| 617 | Interface | Low | Internal and assistant copies overwrite the system clipboard with a note | Open | 2026-12-09 |  |
| 618 | Interface | Low | On Windows, rebuilt clipboard chords drop or replace modifiers | Open | 2026-12-09 |  |
| 619 | Interface | Low | A damaged workspace weight no longer crashes but is never repaired (#449 in part) | Fixed | 2026-12-09 | 2026-12-12 |
| 620 | Interface | Low | Match Loudness can show a stale measurement | Fixed | 2026-12-09 | 2026-12-12 |
| 621 | Interface | Low | A pitch analysis runs on after the pitch display is closed (#556 in part) | Fixed | 2026-12-09 | 2026-12-12 |
| 625 | Interface | Medium | Dragging a fade handle can drop a later edit and bring back an undone fade | Fixed | 2026-12-09 | 2026-12-11 |
| 626 | Interface | Medium | Every shortcut can stop working after the Keyboard Shortcuts dialog is closed from outside | Fixed | 2026-12-09 | 2026-12-11 |
| 627 | Interface | Low | Essential Sound's Apply hangs on a file with a sample rate of 6 Hz or less | Fixed | 2026-12-09 | 2026-12-12 |
| 628 | Interface | Medium | The Stretch and Pitch preview can play audio from an old selection, edit or file | Fixed | 2026-12-09 | 2026-12-11 |
| 629 | Interface | Low | Generate Speech can add the wrong text as a file, or drop an Add | Open | 2026-12-09 |  |
| 630 | Interface | Medium | A Waveform recording can be inserted into another file | Fixed | 2026-12-09 | 2026-12-11 |
| 631 | Interface | Low | Export Video with Mix freezes the window while it mixes the session | Open | 2026-12-09 |  |
| 632 | Interface | Low | With Spline Curves on, a long envelope slows every frame quadratically | Open | 2026-12-09 |  |
| 633 | Interface | Medium | Edits made while a file is still importing are lost | Fixed | 2026-12-09 | 2026-12-11 |
| 634 | Interface | Low | The Export dialog checks the output path on disk every frame | Fixed | 2026-12-09 | 2026-12-12 |
| 635 | Interface | Low | Properties' clip Start, Offset and Duration ignore groups and the source length | Open | 2026-12-09 |  |
| 636 | Interface | Low | Export Video with Mix can replace an existing video without asking | Open | 2026-12-09 |  |
| 637 | Interface | Low | Editing a View field in Selection/View moves the playhead to the selection start | Fixed | 2026-12-09 | 2026-12-12 |
| 638 | Interface | Low | Typing a marker name makes one undo step per character | Fixed | 2026-12-09 | 2026-12-12 |
| 639 | Interface | Low | The Effects menu shows fixed shortcut text | Open | 2026-12-09 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 361 | Tests and startup | Low | Two FFmpeg tests fail on a fresh Windows clone | Open | 2026-12-08 |  |
| 434 | Tests and startup | Low | On Windows `audiocraft --bench` prints nothing | Open | 2026-12-08 |  |
| 435 | Tests and startup | Low | `--bench` takes the next option as its output name | Open | 2026-12-08 |  |
| 440 | Tests and startup | Low | Two relink race tests can pass without the race happening | Open | 2026-12-08 |  |
| 441 | Tests and startup | Low | `item34_effect_settings_from_outside_are_safe` can't fail if its JSON stops parsing | Open | 2026-12-08 |  |
| 442 | Tests and startup | Low | `item197_a_relative_decoder_path_is_refused` leaves the working folder changed on a panic | Open | 2026-12-08 |  |
| 462 | Tests and startup | Medium | The tests for items 92 and 93 pass for the wrong reason | Fixed | 2026-12-08 | 2026-12-11 |
| 463 | Tests and startup | Low | The reverb settings check can't fail if its JSON stops parsing | Open | 2026-12-08 |  |
| 464 | Tests and startup | Low | Many tests still wait a fixed number of frames instead of WAIT_DEADLINE | Open | 2026-12-08 |  |
| 465 | Tests and startup | Low | The "request while Preferences is open" check passes when the Allow button never appears | Open | 2026-12-08 |  |
| 466 | Tests and startup | Low | Test folders named only by process id are still left behind on a failure | Open | 2026-12-08 |  |
| 467 | Tests and startup | Low | EnvGuard is unsafe in the parallel runs the project itself makes | Open | 2026-12-08 |  |
| 468 | Tests and startup | Low | item129 leaves VST3 host state changed and depends on test order | Open | 2026-12-08 |  |
| 469 | Tests and startup | Low | item303's lock test has about 20 ms of margin | Open | 2026-12-08 |  |
| 470 | Tests and startup | Low | p2_write_guards_find_a_file_another_program_replaced can pass without a kept identity | Open | 2026-12-08 |  |
| 471 | Tests and startup | Low | item107's test never runs Save Selection As | Open | 2026-12-08 |  |
| 472 | Tests and startup | Low | EnvGuard restores a key listed twice to the test's value | Open | 2026-12-08 |  |
| 473 | Tests and startup | Low | item104's test claims to check negative-length clips but doesn't | Open | 2026-12-08 |  |
| 480 | Tests and startup | Low | The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line | Open | 2026-12-08 |  |
| 576 | Tests and startup | Low | `--batch ... --out song.flac` writes a WAV file under that name | Open | 2026-12-09 |  |
| 585 | Tests and startup | Low | The installer test claiming list lines can't reach outside the folder never checks it | Open | 2026-12-09 |  |
| 622 | Tests and startup | Medium | Several tests for fixed items pass without their fix | Fixed in part | 2026-12-09 | 2026-12-11 |
| 623 | Tests and startup | Low | New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind | Open | 2026-12-09 |  |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Open | 2026-12-09 |  |
| 640 | Tests and startup | Low | #487's test fails when run on its own | Fixed | 2026-12-09 | 2026-12-10 |
| 641 | Effects and plug-ins | Medium | More effects still make buffers on their first block while playing (#417 in part) | Fixed | 2026-12-10 | 2026-12-10 |
| 436 | Build and release | Low | A cross build puts the build machine's FFmpeg beside the program | Open | 2026-12-08 |  |
| 437 | Build and release | Low | The installer opens AudioCraft on a relative file path that no longer points anywhere | Fixed | 2026-12-08 | 2026-12-12 |
| 438 | Build and release | Low | Uninstalling one copy removes another copy's Settings > Apps entry | Fixed | 2026-12-08 | 2026-12-12 |
| 439 | Build and release | Low | Uninstall removes nothing when audiocraft.exe is already gone, and says it did | Fixed | 2026-12-08 | 2026-12-12 |
| 444 | Build and release | Low | The packaging check doesn't look at the Python build scripts | Open | 2026-12-08 |  |
| 569 | Build and release | Medium | Uninstalling leaves uninstall.exe and the folder behind if the closing message stays open over 2 s | Fixed | 2026-12-09 | 2026-12-11 |
| 570 | Build and release | Medium | Every build reruns the build script, even with nothing changed | Fixed | 2026-12-09 | 2026-12-11 |
| 571 | Build and release | Medium | Install fails when a path has a typographic apostrophe (O’Brien) | Fixed | 2026-12-09 | 2026-12-11 |
| 572 | Build and release | Medium | With OneDrive backing up the Desktop, the desktop shortcut is never seen | Fixed | 2026-12-09 | 2026-12-11 |
| 573 | Build and release | Medium | Choosing another folder installs AudioCraft's files loose into it, replacing and later deleting files there | Fixed | 2026-12-09 | 2026-12-11 |
| 574 | Build and release | Medium | With non-ASCII letters in the install path, an update isn't recognised (to confirm) | Fixed | 2026-12-09 | 2026-12-11 |
| 575 | Build and release | Medium | Uninstalling while AudioCraft runs says it was removed but leaves a broken copy | Fixed | 2026-12-09 | 2026-12-11 |
| 577 | Build and release | Low | check-case.py can't find a case mismatch on Windows | Open | 2026-12-09 |  |
| 580 | Build and release | Low | Uninstalling a --dir copy deletes the default copy's shortcuts | Fixed | 2026-12-09 | 2026-12-12 |
| 581 | Build and release | Low | A failed Start menu shortcut leaves an installed copy with no Settings entry | Fixed | 2026-12-09 | 2026-12-12 |
| 582 | Build and release | Low | check-build-files.py checks only the first part of each path the code reads | Open | 2026-12-09 |  |
| 586 | Build and release | Low | A --dir folder name with %…% is expanded by cmd in the uninstall line | Fixed | 2026-12-09 | 2026-12-12 |
| 588 | Build and release | Low | compare-bench.py crashes on `--names` with fewer than two names | Open | 2026-12-09 |  |
| 433 | CI | Medium | A push while a release publishes can leave that release missing downloads for good | Fixed | 2026-12-08 | 2026-12-12 |
| 445 | CI | Low | The fix-list issue can link to an ISSUES file that main doesn't have | Open | 2026-12-08 |  |
| 578 | CI | Medium | Running the Build workflow by hand on any branch publishes a release | Fixed | 2026-12-09 | 2026-12-12 |
| 579 | CI | Low | Every branch deletion shows a failed Review run | Open | 2026-12-09 |  |
| 583 | CI | Low | The cut fix list points to an artifact that holds the same cut list | Open | 2026-12-09 |  |
| 584 | CI | Low | A clippy run stopped by an error in vendor/ is reported as run with 0 errors | Open | 2026-12-09 |  |
| 589 | CI | Low | The test suite runs only on Linux in CI, while most users install the Windows build | Open | 2026-12-09 |  |
| 333 | Code quality | Low | The snap-target panel is an egui popup (kept on purpose) | Open | 2026-11-26 |  |
| 334 | Code quality | Low | egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) | Open | 2026-11-26 |  |
| 348 | Code quality | Low | `text_field`'s doc comment now sits on `decoder_choice` | Open | 2026-12-08 |  |
| 357 | Code quality | Low | Doc comments sit on the wrong items in audio.rs and mcp.rs | Open | 2026-12-08 |  |
| 366 | Code quality | Low | Test helpers' doc comments still say 5 s | Open | 2026-12-08 |  |
| 443 | Code quality | Low | build-macos.sh names a workflow that doesn't exist | Open | 2026-12-08 |  |
| 479 | Code quality | Low | Every clip header with a long name lays its name out several times each frame | Open | 2026-12-08 |  |
| 566 | Code quality | Low | `--bench` output names lose a dotted part, and the docs promise a mixdown row | Open | 2026-12-09 |  |
| 567 | Code quality | Low | `icon::png(0)` panics | Fixed | 2026-12-09 | 2026-12-12 |
| 568 | Code quality | Low | The Lucide SVG reader misreads exponents and compact arc flags | Open | 2026-12-09 |  |
| 587 | Code quality | Low | main.rs: a doc comment on the wrong item, a stray allow, and --help missing options | Open | 2026-12-09 |  |
| 598 | Code quality | Low | The `Snapshot` doc comment doesn't mention the session identity | Open | 2026-12-09 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (19: 14 Medium, 5 Low)

### - [x] 340. Under heavy load the input callbacks give up and write silence into the take (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): The main output callback stores its block length (`Engine::out_block_us`); `lock_for_input` waits `input_wait`: the input block's own `block_wait`, and at least 1.1 output blocks (capped at 200 ms), so the render's own hold no longer turns real input into silence.. Test: `issue340_an_input_block_waits_out_one_output_block`
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/engine.rs:2026` and `:2081` (`lock_for_input`, #2's fix): an input block now waits at most three quarters of its own length for the engine's lock, then is owed to the take as silence. The output callback holds that same lock for its whole `s.render(frames)`, plug-ins included (`:1638`-`:1660`), so with a busy mix the lock is held by the audio thread itself, not only by the interface. Example: overdubbing in Multitrack at about 80% DSP load, the output block holds the lock about 8 ms of 10.7 ms; a 256-frame input block at 48 kHz waits 4 ms, gives up, and 256 frames of real input become silence. Before #2's fix the input waited and nothing was lost.

**Fix:** let the input callbacks wait at least one output block's length (or as long as before for the audio thread's own render), and count as owed only the interface's long holds; or keep the input's hand-over out of the lock the render holds. **Test:** an input block arriving while another thread holds the lock for one output block's length is written, not owed.

### - [x] 341. Flushing effects pauses playback while a take records, and can let old audio into the cleared effects (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `flush_outside` takes an `after` closure run under the lock that puts the chains back (`Engine::flush_effects_then`; play, play with pre-roll and the Stretch preview set `pos`/`end` there), and when it paused playback it makes up the paused time with `skip_frames`, as for a missed output block.. Test: `issue341_a_flush_keeps_playback_in_step_and_sets_the_start_with_the_chains`
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/engine.rs:1371` (`flush_outside`, #2's fix) sets `playing = false` for the whole flush (plug-ins are fed up to 4 s of silence with the lock free) while the input callbacks keep recording, and the playhead does not move: with Play with pre-roll while recording (`src/app.rs:3720`, after `play()` has started the take) the take ends up offset from playback by the flush time; before, the lock was held and the output callback skipped the missed frames, keeping time. And the callers set `pos` under a later, separate lock (`src/app.rs:3579`, `:3639`, `:3681`, `:3720`; `src/dialogs.rs:761`): between the chains going back (`playing` true again) and `pos = start`, the audio thread can render a block at the old position into the just-cleared effects, whose tail then plays at the new start.

**Fix:** let `flush_outside` take a closure that sets `pos`/`end` under the lock that puts the chains back; while playing or recording, count the paused frames the way `missed`/`skip_frames` does so playback keeps time with the input. **Test:** a flush during recording leaves the take and playback in step; no block at the old position reaches the flushed chain.

### - [x] 350. Blocks missed while stopped are skipped from the start of the next Play (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): The output callback remembers its play run after each block (`Shared::run_mark`: the position while playing, None when stopped); missed blocks are made up for (`catch_up`) only when the same run still plays from that position, so a hold while stopped, or while the interface set a new start, skips nothing.. Test: `blocks_missed_while_stopped_never_skip_the_next_play`
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/engine.rs:1627`-`:1653`: when the output callback can't get the engine's lock in time it adds the block to `missed`, whether or not anything plays, and the next block that gets the lock moves `pos` on by that much (`skip_frames`, `:652`). A hold while Play sets things up (the rack built, the source set) is counted, and once `pos = start` and `playing` are set the first block skips it from the new start: the first part of the audio is never heard. In Multitrack while recording the same count goes into `rec_wait`, and `cut_lead` then cuts that much real audio from the start of the take.

**Fix:** count missed blocks only while the same play run is going (clear `missed` when the interface sets a new position or starts playback, e.g. a play epoch `skip_frames` checks). **Test:** a long hold while stopped, then Play: the first block plays from the start.

### - [x] 352. Live automation of effects that hold lists still copies them on the audio thread (Medium)

- **Status:** Fixed in part, see #592, #593
- **Fixed:** 2026-12-09, commit `44676c6f`: `request_rebuild` sends nothing while a list effect's build is out and its spare is away (asked again next block); `take_built` keeps an outdated answer's effect as the slot's spare.. Test: `issue352_waiting_rebuild_requests_copy_nothing`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue352_waiting_rebuild_requests_copy_nothing` fails with it undone in a copy of main at `e197d021`; the rest is #592, #593.
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/dsp.rs:4824`-`:4850` (`request_rebuild`, item 295's fix): the slot's spare goes to the builder with the first request; while that build is out, every block where the lane moved finds no spare and runs `e.clone()` (the EQ's bands, curve points) on the audio thread, each with a new sequence number. The answer to the first request then fails `asked == seq` in `take_built` (`:4687`) and is dropped, so the spare never comes back and every later rebuild allocates.

**Fix:** send at most one request per slot at a time (then the latest values), and put an effect that comes back stale into `spares[i]` instead of dropping it. **Test:** a ramping band-gain lane over many blocks: no allocation on the audio thread after the first.

### - [x] 367. Input blocks missed before Record are written into the new take as silence (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Each take has an id (`RecBuf::id`); the input callbacks keep `Owed { frames, take }` with the take recording at their last lock, and write missed frames only into that same take; with no take, or another one, they are dropped.. Test: `blocks_missed_before_record_never_start_the_take_with_silence`; `an_input_block_never_waits_long_and_the_take_keeps_its_timing` still passes
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/engine.rs:947`-`:966` (`lock_for_input`): every input block that misses the lock is added to `owed`, recording or not; the next block that gets the lock writes all of it into whatever take is recording by then. Example: monitoring on, nothing recording, the interface holds the lock while setting up a rack, `owed` grows to 512; the person presses Record and the new take starts with 512 frames of silence, late against the timeline, and says it lost samples.

**Fix:** count `owed` only while recording and for the take it belongs to; drop it when another take, or none, is recording when the lock comes back. **Test:** blocks missed while not recording, then Record: the take starts with real input.

### - [x] 368. Extra output devices still wait on the engine lock without a limit (Medium)

- **Status:** Fixed in part, see #591
- **Fixed:** 2026-12-09, commit `44676c6f`: The extra output's callback waits `block_wait(frames, rate)` with `lock_within` and writes silence for a block it can't have (with flush-to-zero on), like the main output.. Test: By reading: the callback uses the same bounded wait as the main output, whose behaviour is covered by `item303_a_short_hold_still_renders_the_block`.
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/engine.rs:1571` (`build_extra_out`'s callback) calls `shared.lock()` and blocks until it is free, while the main output and the inputs wait a bounded time (#2's fix). A long hold (a VST3 made under the lock in `set_rack` or `sync_mix_chains`) makes a second device miss its deadlines: dropouts, and on WASAPI or CoreAudio the stream can be invalidated and reported lost.

**Fix:** use `lock_within(&shared, block_wait(frames, rate))` there and write silence or a fade when it is not had in time. **Test:** with the lock held, the extra output's block returns within its time.

### - [x] 482. Fader, pan and Mute automation act early by the track rack's latency (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `track_signal` returns the time the rack's output belongs to (`t0 + after`, without the rack's own latency); the fader, pan, volume lane and Mute after the rack are read there.. Test: `issue482_fader_automation_lands_where_it_was_drawn` (fails without the fix: the step was heard 1,024 samples early)
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2538`-`:2546` (`render_mix`): `tt = t0 + i*dt` uses `TrackSignal.t0`, which `track_signal` shifts by `lead = after + own` (`:2820`-`:2821`). The audio has already come through the rack, which delayed it by `own`, so it belongs to `t0 + after`; the fader, pan, volume lane and Mute lane are read `own` too late in the timeline, i.e. heard early. Example: a 4,096-sample look-ahead limiter (85 ms at 48 kHz) and a volume duck drawn at 10.000 s: the duck is heard 85 ms before the word it was drawn on.

**Fix:** read the post-rack gains and Mute at the time the audio belongs to (`sig.t0 - own`); pass it in `TrackSignal`. **Test:** with a stand-in rack of known latency, a volume step lands on the sample it was drawn on.

### - [x] 484. With a latent effect on the Master, the metronome is late by its latency (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): The click is made at `t0 + master latency` (as every track is read ahead), wrapped on a loop like the tracks, so it comes out of the Master rack on the beat.. Test: `issue484_the_click_comes_on_the_beat_through_a_latent_master` (fails without the fix: the click starts 2,049 frames late)
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2599`-`:2606`: every track is read ahead by `lead_after`, which includes the Master chain's latency (`:2116`), but the click is added at `t0 + i*dt` with no read-ahead and then goes through the same Master chain (`:2609`). Example: a Master limiter with 2,048 samples of look-ahead at 44.1 kHz: the click comes 46 ms after the beat, and takes recorded against it drag.

**Fix:** make the click at `t0 + master_latency / rate + i*dt`, or add it after the Master rack. **Test:** with a stand-in Master latency, the click's first sample comes out on the beat.

### - [x] 485. Clip effects with latency are not compensated, and their last samples are lost (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `track_signal` reads a clip with a non-neutral clip chain ahead by that chain's latency and keeps running the chain until the clip's end in timeline time, so it lines up with the other clips and its last samples come out.. Test: `issue485_a_latent_clip_effect_is_compensated_to_the_end`
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2113` (`leads_into`) adds up only the track racks (`self.chains`), never the clip chains in `cache.clips`; such a clip plays late against the others, and since the clip chain runs only while the clip overlaps the block (`:2843`-`:2845`) the last `latency` frames of its output never come out. Example: a dialogue clip with Click Remover (256 samples) next to an unprocessed music clip: the dialogue is 256 samples late and its last 256 samples are cut.

**Fix:** add the largest clip-chain latency of a track to its `own` lead (or read each clip ahead by its chain's latency), and keep the clip chain running for `latency` frames after the clip ends. **Test:** a clip with a stand-in latent clip effect lines up with an unprocessed copy, ending included.

### - [x] 486. Any edit during playback briefly puts automated effects back to their static settings (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `ChainCache::sync` compares the chain's copy with the given rack after putting the lanes' last values on it (`with_lanes`): an edit elsewhere no longer counts as a rack change; a real change updates the chain with the lane values on and keeps `auto_last`.. Test: `issue486_an_edit_keeps_automated_settings`
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2273`-`:2276` (`ChainCache::sync`): automation changes the cache's own copy of the rack (`entry.0`, `:2959`), so afterwards `same_instances(&self.chains[i].0, &t.rack)` is false and every `sync` calls `chain.update(&t.rack)` with the static values, which also clears `auto_last` (`src/dsp.rs:4884`). The effect plays at its static setting until the lane is applied again (a block later, or several for effects the builder must rebuild). Example: an EQ band automated to +12 dB, static 0 dB: moving any fader during playback makes the EQ jump to 0 dB and back; for plug-ins it is a burst of static `set_param` calls.

**Fix:** compare the rack in `sync` without the automated settings, or re-apply the last lane values right after `update`. **Test:** an edit during playback leaves an automated setting's processor at the lane's value.

### - [x] 487. With a track on a hardware output pair, every pre-roll block allocates on the audio thread (Medium)

- **Status:** Fixed in part, see #640
- **Fixed:** 2026-12-09, commit `44676c6f`: `preroll_step` swaps in the cache's own kept `pre_direct` buffers for the real direct ones (direct routing and in-place rebuilds stay on), so a pre-roll block reuses them instead of sizing new ones.. Test: `issue487_preroll_with_direct_outputs_allocates_nothing`
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2215`-`:2218` (`preroll_step`): `self.direct` is taken (leaving an empty Vec) while `route_direct` stays true, so `render_mix` resizes `cache.direct` to `need` buffers of `n` frames (`:2353`-`:2357`) and putting `self.direct` back frees them. `rd` is saved and restored unchanged, which suggests the intent was to switch direct routing off. Example: a track on Out 3/4 and 1 s of plug-in latency: about 190 pre-roll callbacks per Play, each allocating and freeing on the real-time thread. Item 24's allocation test has no direct-output track during pre-roll.

**Fix:** set `route_direct = false` for the pre-roll render and restore it after (or keep a separate pre-roll buffer). **Test:** item 24's allocation test with a direct-output track and a latent rack counts no allocation during pre-roll.

### - [x] 490. A plug-in on a file with more than two channels processes only channels 1-2 (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `PluginProc` hands the plug-in only its two prepared channels and holds channels 3 and up back by its latency (lines made in `prepare`, rotated on the audio thread), so a multichannel file stays in step.. Test: `issue490_a_latent_plugin_keeps_a_six_channel_file_in_step`
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/plugins.rs:493`: `PluginProc::new` prepares every plug-in for 2 channels, while `Chain::process` passes the File source's buffer with all its channels (`src/engine.rs:483`); channels 3 and up skip the effect and its latency, so they are out of step with 1-2. Example: a 5.1 WAV with a 1,024-sample VST3 limiter in the rack: only L/R are limited and come out 21 ms late against C, LFE, Ls and Rs.

**Fix:** run the plug-in per channel pair or prepare it for the file's channel count; at least delay the other channels by `latency()`, or refuse plug-ins on such files with a message. **Test:** a stand-in plug-in with latency on a six-channel file keeps every channel in step.

### - [x] 591. An extra output device now plays dropouts and falls behind the main one under load (#368's change) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-09, branch `review/verify-older` (not committed yet): The extra output's callback is `ExtraPlayer::block`: a block it can't have in time fades out from its last frame (64 frames) and counts the frames missed; the next block drops them from the ring (`ExtraOut::skip`), so the device stays in step with the main one.. Test: `issue591_an_extra_output_keeps_in_step_after_a_missed_block`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/engine.rs:1612`-`:1620` (`build_extra_out`): the callback gives up after 3/4 of its block while the main render holds the lock, writes plain silence with no fade, and doesn't pop its ring, so each missed block adds a block of delay, up to `extra_cap` (250 ms). Example: Multitrack at about 80% DSP load with a second device: clicks on it, and it drifts tens of ms behind. #368 has no test.

**Fix:** count the missed frames and drop that many from the ring at the next lock, fade out from the last frame, and wait longer when the holder is the main render; add the test #368 asked for. **Test:** an extra output that misses a block stays in step with the main one afterwards.

### - [x] 592. After a band count change while playing, automating an EQ copies it on the audio thread again (#352 back) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-09, branch `review/verify-older` (not committed yet): `Chain::take_built` keeps an outdated answer's effect as the spare only when it has the slot's shape (`same_shape`); another shape is handed back to be freed off the audio thread.. Test: `issue592_an_outdated_answer_of_another_shape_is_not_kept`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/dsp.rs:4715`-`:4721` (`Chain::take_built`): an outdated answer's effect becomes the spare without checking it has the slot's shape; the next `request_rebuild` fails `copy_numbers_from`, puts it back and clones the effect, on every block the lane moves, until the next interface edit.

**Fix:** keep an outdated effect as the spare only if `same_shape` with the slot's effect. **Test:** after a band is added during playback, automating the EQ allocates nothing.

### - [x] 375. If the input probe thread can't start, the input count stays at 2 for the session (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `probe_input_channels` waits on a probe only when its thread started; `take_probe_answer` drops a probe that ended without an answer, so it is asked again, up to three times (`note_probe_failed`), then two inputs are assumed; choosing another input resets the count.. Test: `engine::multichannel_tests::issue375_a_probe_without_an_answer_is_asked_again`
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/engine.rs:1768`-`:1771` (`probe_input_channels`) stores `in_probe = Some(rx)` before spawning and ignores a failed spawn; every later call returns early because `in_probe` is set, and `try_recv` keeps saying Disconnected. An 8-input interface shows 2 inputs until another device is chosen.

**Fix:** set `in_probe` only when the spawn worked, or clear it on Disconnected. **Test:** a Disconnected probe is asked again.

### - [ ] 483. On a loop, fader, pan and Mute automation in the read-ahead come from past the loop's end (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2538`-`:2546`: item 309's fix wraps the effect lanes and the clip audio (`at()` in `track_signal`), but `t.gains(tt)`, `automation_gain(&t.vol_env, tt, ..)` and `env_db(&t.extra.mute, tt)` use the unwrapped `tt`. Example: loop 0-4 s, a 0.5 s latency plug-in on the Master and a Mute lane from 4.0 s: for 0.5 s after each wrap the audio from the loop's start is muted.

**Fix:** wrap `tt` the same way (`Scratch::wrap` / `loop_range`) in render_mix's per-frame loop. **Test:** a looped session with a latent Master and a Mute lane past the loop's end plays the loop's start unmuted.

### - [x] 488. A panic in one worker of a parallel export is dropped, and the export reports success (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The parallel render hands each part through a slot: a worker's panic is resumed in the caller after all are joined (the export thread ends and the export says it failed), and a part whose thread is refused is rendered on the calling thread.. Test: `issue488_a_worker_panic_in_a_parallel_render_reaches_the_caller`
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

`src/session.rs:2464`: `h.join().unwrap_or_default()` throws away that worker's results, including the clip chains it took out of `cache.clips` (`:2436`-`:2437`); `MixRender` never syncs again, so those clips render through `Chain::default()` for the rest of the export. This breaks par.rs's rule that a worker's panic reaches the caller (REVIEW item 58). Example: an effect panics on one block of a multi-core export: the file has that track silent for 4,096 frames, then its clips without effects, and the export says it succeeded.

**Fix:** resume the panic as `par::map_min` does (or put the chains back) and report the export as failed. **Test:** a stand-in effect that panics on one block makes the export fail with a message.

### - [ ] 593. A lost rebuild answer can freeze a list effect's automation (to confirm) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/dsp.rs:4860` (`request_rebuild`) now returns false while `asked` is set and there is no spare, with no time-out; only a matching `take_built` or `fill_spares` clears it. A scrub during `flush_outside` runs `render_mix` on the temporary `ChainCache::live()`, which can drain the global answer queue; the real cache's `asked` then stays set and the lane no longer moves the sound until an edit.

**Fix:** after a few blocks with no answer, clear `asked` and allow one more request; or tie the answer queue to one cache. **Test:** a request whose answer is dropped is asked again.

### - [x] 594. Building waveform peaks can still crash when no thread can start (#369 in part) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `par::map_min` starts its parts with `par::spawn_scoped` and works on any refused part on the calling thread; tests can refuse a thread's starts (`par::refuse_threads`).. Test: `par::tests::issue594_map_works_when_no_thread_starts` (the #369 test still does not count threads)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/par.rs:60`: `Peaks::build` now goes through `par::map`, which still uses `scope.spawn` (panics on a refused thread, despite the comment at `src/audio.rs:458`), and a worker's panic now reaches the caller (`src/app.rs:559`, imports, video). #369's test (`src/tests_review.rs:4333`) passes with the old one-thread-per-part code.

**Fix:** use `Builder::spawn_scoped` and do the work on the calling thread when it fails; make the test count threads. **Test:** the #369 test fails with one thread per part.

## Security and network (25: 10 Medium, 15 Low)

### - [x] 376. Export can run an ffmpeg found through a relative decoder folder (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `ffmpeg::absolute_only` keeps only full paths of the chosen decoder folders (`ffmpeg::find` and `video::chosen_folders`), and a program found there must pass `trusted()` (Unix) in `find` and `detect_decoder_in`.. Test: `issue376_relative_decoder_folders_are_ignored`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:322` (`find`) searches `chosen_folders()` (the folder text from Preferences > Video, set as given by `set_chosen_folders`, `:332`) with `exe_below` and never checks that a folder is absolute or, on Unix, that what it finds is `trusted()`; item 197 fixed this only for the selected exe. With a relative folder such as `bin` kept in the preferences, AudioCraft started from a downloaded folder holding `bin/ffmpeg.exe` runs that program on an MP3 export.

**Fix:** keep only absolute chosen folders (here and in `video::detect_decoder_in`), and on Unix apply `trusted()` to what they find. **Test:** a relative chosen folder holding an ffmpeg is not used.

### - [x] 377. Video import still takes PATH's ffmpeg without checking it runs or can be trusted (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `ffmpeg::installed()` offers the PATH build only when `trusted()` and `usable()` (it runs and prints a version), so `video::detect_decoder` no longer takes a stub.. Test: `issue377_a_stub_ffmpeg_on_path_is_not_offered`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:449`-`:456` (`installed`) appends `on_path()` with no `usable()` or `trusted()` check, and `video::detect_decoder` takes `installed().first()`. With no bundled or downloaded build, a stub or broken `ffmpeg` on PATH (or one in a group-writable folder on Linux), which export refuses since item 300, is used by import: a confusing decoder error, or a program `trusted()` would refuse.

**Fix:** filter the PATH entry with `usable` (and `trusted` on Unix) in `installed()`, or make `detect_decoder` use `find()`'s order. **Test:** a stub ffmpeg on PATH is not offered to import.

### - [x] 378. A version probe can still hang the interface after its 5 s limit (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `probe_version` reads the output on a helper that sends it in pieces over a channel; the wait for it ends at the limit (`recv_timeout`) instead of joining the reader, so a program the probed one left holding the pipe no longer holds the interface.. Test: `issue378_a_held_pipe_never_stretches_the_version_probe` (a script that prints a version and leaves `ping`/`sleep` holding its output)
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:242` (`probe_version`): on the success path `reader.join()` waits for the stdout reader, which ends only when every holder of the pipe has closed it. A wrapper `ffmpeg` that prints its version, exits 0 and leaves a helper holding stdout blocks it as long as the helper lives; Test Selected and Detect in Preferences > Video run it on the interface thread.

**Fix:** get the output over a channel with `recv_timeout(limit - elapsed)` and give up (or keep the partial text) when it runs out. **Test:** a child that exits but leaves the pipe open: the probe returns within the limit.

### - [x] 503. A half-unpacked decoder in the staging folder is listed as installed and can be run (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `builds_in` skips folders whose names start with '.' (`.staging`).. Test: `issue503_the_staging_folder_holds_no_installed_build`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/ffmpeg.rs:495`-`:503` (`builds_in`) lists every sub-folder of the decoders folder that is not a catalogue id, `.staging` included, and `exe_below(.., 3)` reaches `.staging/<id>/<build>/bin/ffmpeg`. During an unpack, after AudioCraft is killed mid-unpack, or after a failed rename (item 358), Preferences shows ".staging — installed" and `find()` can return it without `usable()`; an MP3 export then runs a truncated program.

**Fix:** skip names starting with '.' in `builds_in`. **Test:** an ffmpeg under `.staging/<id>/x/bin` is not listed.

### - [x] 504. Opening several files at once from Explorer opens several AudioCraft windows (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `claim` looks at and writes `instance.json` under a lock file made with `create_new` (`instance.lock`, taken over when older than 10 s), and returns `Claimed::Other` when another running AudioCraft holds the record; the start then hands its files over (`main`). The record's owner is compared by the pid being written.. Test: `two_starts_at_once_never_both_listen` (two processes' claims at once: one Ours, one Other; without the lock both were Ours)
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/instance.rs:251` (`claim`): each start finds no live instance, reads the record, sees nothing alive and writes its own; the check and the write are not atomic, so all of them listen and the last write wins, leaving the others' listeners orphaned. Example: three .wav files opened with Enter start three processes within milliseconds and three windows open instead of one with three files.

**Fix:** take the record with an exclusive create (a lock file with `create_new`), or let a start that loses hand over to the winner. **Test:** two `start_at` calls at once on one path: one listens, the other hands over.

### - [x] 505. A new start sends its token and file paths before it knows the listener is AudioCraft (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): A new start first sends only a challenge (`{"hello": nonce}`); the listener answers `proof <sha256(proof|nonce)>`, and only after that answer matches is the request (token and paths) sent. Old clients that send the request directly still work.. Test: `a_listener_that_cannot_prove_itself_learns_nothing`; the existing hand-over tests pass through the new exchange
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/instance.rs:117` (`ask`) writes the request line (token and full paths) first and checks the proof (item 66) only on the answer; `alive()` in `claim` sends the token the same way. Example: AudioCraft crashed leaving `instance.json` with port 50123; another account's program binds 127.0.0.1:50123; the next double-click sends it the token and "/home/me/private/interview.wav", then opens the file itself and nothing is shown.

**Fix:** have the listener speak first (a nonce or the proof's hash) and send nothing until it has proved itself, or ping and check the proof before sending paths. **Test:** a stand-in listener that doesn't prove itself receives no token or path.

### - [x] 507. On Linux with umask 002 a downloaded decoder is refused right after the download (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `private_root` creates the decoders folder and makes it and AudioCraft's data folder above it 0700 before a download.. Test: `issue351_507_a_build_unpacked_under_umask_002_is_trusted` (Unix; runs on Linux CI)
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/ffmpeg.rs:510`-`:521` (`private_dir`): `create_dir_all` makes `~/.local/share/AudioCraft` under the umask and only the decoders folder and the build's folder are tightened; `trusted_by` checks every folder above the decoder, so a 0775 `AudioCraft` folder fails `mode & 0o022` and `builds_in`/`find()` refuse the build. Example: Ubuntu (umask 002), no `~/.local/share/AudioCraft` yet: the download succeeds, then "no decoder". Adds to item 351.

**Fix:** create or tighten every folder from the data folder down to the build with mode 0700. **Test:** with umask 002 and a fresh XDG_DATA_HOME, a stand-in install is listed by `builds_in`.

### - [x] 512. A session can still make AudioCraft contact a network server through a device path (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `library::network_host` also names the server of `DeviceNS`/`Verbatim` prefixes: `UNC` (the next component) and `GLOBALROOT` (the name after Mup or a redirector, else any such path counts), so `foreign_share` keeps them untouched.. Test: `issue512_device_paths_to_a_server_are_network_paths` (Windows)
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/library.rs:102` (`network_host`) knows only the `UNC`/`VerbatimUNC` prefixes; `\\.\UNC\host\s\x.wav` (`DeviceNS`) or `\\?\GLOBALROOT\Device\Mup\host\s\x.wav` (`Verbatim`) give None, so `foreign_share` is false and `resolve` (`:156`) calls `is_file()` on them: Windows opens SMB to that host and sends the person's credentials. Item 35's protection is bypassed.

**Fix:** treat device and verbatim prefixes that reach a server (`UNC`, `GLOBALROOT`, `Mup`) as network paths, or refuse device and verbatim prefixes in media paths from a session. **Test:** `network_host` names the host for both forms.

### - [x] 513. Importing Application Settings can set this computer's MCP token to one the file chose (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Import Application Settings always puts this computer's token back after `prefs::load()`, and `import_settings` blanks every token in what it writes (`without_secrets`).. Test: `issue513_514_imported_settings_bring_no_token_and_no_instance_file` (the import function; the App's token restore by reading)
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/export.rs:791`-`:795`: the comment says the token stays this computer's own, but the old one is put back only when the imported `mcp_token` is empty. With `mcp_enabled`/`mcp_level` from the same file (item 400), the file's author knows the token of a server they turned on.

**Fix:** always put this computer's token back after `prefs::load()`. **Test:** importing a bundle with an mcp_token keeps the old token.

### - [x] 514. A settings file can still write instance.json by changing its letter case (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `not_settings` compares with `NOT_SETTINGS` ignoring letter case, in `import_settings` and `export_settings`.. Test: `issue513_514_imported_settings_bring_no_token_and_no_instance_file`
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/export.rs:295` (and `:253`): `NOT_SETTINGS.contains(&name)` matches exactly `instance.json`; on Windows and macOS `Instance.json` is written over the real hand-over record (item 108's fix bypassed), which can then name another program's port that the next start hands its files to.

**Fix:** compare names with `eq_ignore_ascii_case` in `import_settings` and `export_settings`. **Test:** a bundle with `Instance.json` writes nothing.

### - [ ] 346. If the window can't open, files handed over during startup are lost and the record stays (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/main.rs:439` (`instance::listen_early`, #72's fix) writes `instance.json` and takes handed-over files before `eframe::run_native` (`:500`); the record is removed only on exit from the window (`src/layout.rs:174`), which never runs when `run_native` returns an error (no GL context, the window can't be made). A second double-click in that time hands its file over and exits; the first then fails and quits: the file is never opened, and a stale record is left (the next start's ping finds nobody, so it recovers).

**Fix:** call `instance::forget()` in `main` once `run_native` returns (always, or on an error), and say which files were not opened. **Test:** hard to reach in a test; a code review of `main`'s ending.

### - [ ] 354. A silent program on the recorded port can hold startup for 6 to 12 s (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/instance.rs:106`-`:118` (`ask`) always waits `ANSWER` (6 s) for an answer, whatever `wait` it was given, so `alive()` (`:168`, meant as a 500 ms ping) can wait 6 s; `claim()` calls it during startup after `hand_over` already waited on the same port. If AudioCraft crashed and another local program now listens on its port without answering, the window appears 12 s late.

**Fix:** use `wait` (or a short limit) as the read timeout for pings, and skip `alive()` in `claim` when `hand_over` just failed against the same record. **Test:** a listener that accepts and never answers: `alive` returns within about a second.

### - [ ] 379. A hand-over can drop some of its files without a word (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/instance.rs:86`-`:95` (`parse`) leaves out entries that are not absolute but answers ok when any path is left, and the new start then exits; the sender (`:155`) passes a path it could not make absolute (`unwrap_or_else(|_| p.clone())`) as it is. A start with `["C:\a.wav", ""]` opens a.wav only, and nothing says the other was dropped.

**Fix:** refuse the whole request when any entry is dropped, and have `hand_over_to` return false when `absolute()` fails. **Test:** a request with one bad path is answered "no".

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

### - [ ] 381. `instance.json` can name a listener that never answers (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/instance.rs:296`-`:305` (`start_at`) writes the record (`claim`) before spawning the serve thread and ignores a failed spawn; the bound listener then takes connections into its backlog and never replies, so every later start waits the full 6 s in `hand_over` and again in `claim`.

**Fix:** spawn the thread first and claim only when it started, or forget the record when the spawn fails. **Test:** a failed spawn leaves no record.

### - [ ] 382. A connection thread that panics never gives back its slot (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/instance.rs:214`: `mine.fetch_sub` runs only when the closure ends normally. A panic in `parse`, `same_secret` or `wake()` (egui's `request_repaint` on a context being torn down) leaves `active` up; after four, every hand-over is answered "no" for the rest of the session.

**Fix:** decrement in a drop guard made at the start of the closure. **Test:** a panicking connection handler leaves the count where it was.

### - [ ] 383. Two AudioCraft windows downloading the same build at once overwrite each other's files (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:536`-`:537` (`download_with`) uses fixed names (`.<id>.zip`, `.<id>.sha256`, `.staging/<id>`) and `install_checked` starts with `remove_dir_all(&stage)`. Two windows (possible: the hand-over covers only files opened from outside) clicking Download together share them: a checksum fails, or one deletes the other's staging folder while tar unpacks into it.

**Fix:** add the process id or a random suffix to the temporary names. **Test:** two downloads with stand-in fetches use different names.

### - [ ] 384. A decoder download has no size or total-time limit (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:559` (`fetch`) passes neither `--max-filesize` nor `--max-time`; `--speed-limit 1024 --speed-time 60` stops only a transfer slower than 1 KB/s. A redirect target or a misbehaving proxy can stream without end into the decoders folder until the disk is full.

**Fix:** add `--max-filesize` (e.g. 1 GB) and a generous `--max-time`. **Test:** the curl arguments hold both limits.

### - [ ] 385. A hash-only line in a checksum list is taken for any file (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)

`src/ffmpeg.rs:591`-`:602` (`listed_sha256`) accepts a hash with no file name after it for whatever `name` was asked, meant for gyan.dev's single-hash file but applied inside multi-line lists too. A bare hash line ahead of BtbN's entries would be returned for every archive: a good download refused, or another file's hash accepted.

**Fix:** accept a hash-only line only when the list holds exactly one non-empty line. **Test:** a list with a bare hash and a named entry returns the named one.

### - [ ] 506. A file double-clicked while AudioCraft closes can be lost (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/instance.rs:203`, with `on_exit` (`src/layout.rs:204`): `forget()` runs first, then plug-in teardown takes time while the serve thread still accepts; a start that read the record just before connects, gets 'ok', and exits, and the paths go into a channel nobody reads. Example: closing with several VST3 plug-ins and double-clicking a .sesx at the same moment: the session never opens.

**Fix:** stop the listener (a 'closing' flag the serve thread checks to answer 'no') before or with `forget()`. **Test:** with the flag set, a hand-over returns false.

### - [ ] 508. instance.json (token and proof) can be written outside the private folder (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/instance.rs:40` (`info_path`) uses `prefs::config_dir` (`src/prefs.rs:668`), which takes `APPDATA` or `HOME` as given, without the absolute check item 76 added for the install root. With `HOME=.` or a relative `APPDATA`, the record lands in the working folder, e.g. a shared project folder whose permissions let other accounts read it and hand over paths as the owner.

**Fix:** ignore relative `APPDATA`/`HOME` in `config_dir` (or at least in `info_path`), and don't listen without a private folder. **Test:** with a relative HOME, `info_path` is None.

### - [ ] 509. A new start lets an unchecked process take the foreground (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/instance.rs:160`-`:163`: `AllowSetForegroundWindow(pid)` runs with the record's pid before `ask` checks the proof; after a crash Windows may have reused the pid for another program, which then gets the right to take the focus at each double-click.

**Fix:** call it only after `ask` returned true. **Test:** none (a Windows call; code review).

### - [ ] 510. A decoder probed for its version can fill memory (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/ffmpeg.rs:223`-`:227` (`probe_version`) reads the program's whole output into a `Vec` with no limit for up to 5 s; a broken or hostile `ffmpeg` on PATH, in a chosen folder or picked as a file that writes without end grows it to gigabytes (Detect, Test Selected, MP3 export).

**Fix:** read through `take(64 * 1024)` and kill the child at the limit. **Test:** a stand-in that writes without end is probed with bounded memory.

### - [ ] 511. Cancel doesn't stop a decoder download while it unpacks (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 2, second complete pass)

`src/ffmpeg.rs:608`-`:623` (`install_checked`) runs `tar` with `.output()`, which waits for the end, keeps its output in memory and never looks at `cancel` (only `fetch` does). On a slow disk, Cancel during the unpack does nothing and the build is installed anyway, replacing the old one.

**Fix:** pass `cancel` in, spawn tar and poll `try_wait` as `fetch` does, kill it and remove the staging folder on cancel; send its output to null. **Test:** a cancel during a stand-in unpack leaves no build installed.

### - [ ] 515. Locate... in Relink Media touches a network path from the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

`src/relink.rs:632`: `row.expected.parent().filter(|d| d.is_dir())` runs on a foreign `\\host\share` path from the session, which item 35 never touches; Windows connects to the host (sending credentials) just to choose the dialog's starting folder.

**Fix:** skip `is_dir()` and `set_directory` when `library::foreign_share` is true. **Test:** none (a file dialog; code review).

## MCP (23: 7 Medium, 16 Low)

### - [x] 386. After Allow, a change can land on another clip, effect or keyframe than the one shown (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `mcp_describe` adds the clip's name and id, the effect's name and id (by slot, in the rack the call names) and, for set_curve, the keyframe's time; `mcp_run_allowed` compares the text again, so an index that came to mean another target is refused.. Test: `allow_runs_only_what_was_shown` (a clip put before the one to remove: refused, nothing removed)
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:1202`-`:1208` (`mcp_run_allowed`) checks only that the description text is unchanged, and that text holds indices (clip, slot, keyframe) and the track name only. The assistant asks remove_clip {track:0, clip:2}; while it waits the person deletes clip 1; the text is the same, so Allow deletes what was clip 3, which nobody approved. The same for set_clip, remove/move/set_effect after slots shift, and set_curve after keyframes change.

**Fix:** put the clip id or name, the effect name and the keyframe time into `mcp_describe`, or record the target ids when the change is queued and refuse if they changed. **Test:** queue remove_clip, delete an earlier clip, Allow: refused.

### - [x] 387. The assistant can change the selection while its command waits for Allow (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): A run_command's description holds the selection and playhead it will act on (Multitrack or Waveform); a change of either while it waits makes Allow refuse it.. Test: `allow_runs_only_what_was_shown` (edit.delete waits, the selection changes: refused)
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:1426`: a waiting run_command acts on whatever is selected when it finally runs, and set_selection and set_playhead are level 1, run at once while a level-2 command waits. The person selects 0.2 s; the assistant asks edit.delete (shown as 'run "Delete"'), then sends set_selection 0-600 s; Allow deletes 10 minutes.

**Fix:** put the selection or playhead the command will use into the Allow text and refuse if it changed, or hold the assistant's level-1 calls while one of its changes waits. **Test:** queue edit.delete, change the selection through MCP, Allow: refused.

### - [x] 388. The Allow window can hide part of a change (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `describe_call` lists every argument as `key = value`, each in full (only a single value over 300 characters is shortened, with its length); set_track lists its arguments too.. Test: `allow_runs_only_what_was_shown` (a 64-character name and stretch_percent = 1000 both shown)
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:2807`-`:2810` (`describe_call`) cuts the arguments to 80 characters, and serde_json sorts keys alphabetically, so a long early argument pushes later ones out of view: set_clip {name: 64 harmless characters, stretch_percent: 1000} shows as a rename while the clip is also stretched 10x. set_routing and set_automation can hide arguments the same way.

**Fix:** describe each known argument in full, or list every argument on its own line in the Allow window. **Test:** a set_clip with a long name: every argument is in the text.

### - [x] 389. A change can run after the assistant was told 504 and retried (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `McpPending.arrived` comes from the request; a waiting change expires at the earlier of 60 s after it was queued and REPLY_WAIT after it arrived, and `mcp_run_allowed` refuses one past REPLY_WAIT.. Test: `allow_runs_only_what_was_shown` (arrived 80 s ago: refused, no track added)
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

`src/mcp.rs:1063`: the 60 s Allow timeout counts from when the change was queued (`McpPending.at`), not from when it arrived, and `mcp_run_allowed` never checks `REPLY_WAIT` (item 80 only filters `ready`). A request held by a blocking dialog and a drag, then queued, gets 504 at 75 s; the client retries; Allow at 80 s runs the first copy, then the retry runs too: the track or clip is added twice.

**Fix:** carry `arrived` into `McpPending`, expire at min(at + CONFIRM_TIMEOUT, arrived + REPLY_WAIT), and refuse in `mcp_run_allowed` once REPLY_WAIT has passed. **Test:** a pending change past REPLY_WAIT is refused on Allow.

### - [x] 492. In a batch, the Allow window hides the navigation calls that decide what the edit acts on (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `mcp_waits_for_person_unchecked` lists a batch's level-1 calls (selection, playhead, view) with its changes, in the order they run, when the batch holds a change.. Test: `a_batchs_navigation_is_shown_with_its_change`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:1110` (`mcp_waits_for_person_unchecked`) lists only calls at level 2 and up; level-1 calls in the same batch (`set_selection`, `set_playhead`, view commands) run together at Allow but are not shown. Batches are accepted from clients with no version header (taken as 2025-03-26). Example: [set_selection 0-600 s, run_command edit.delete]: the window shows only 'run "Delete"', the person (who had 0.2 s selected) allows it, and 10 minutes are deleted. Item 387's planned fix doesn't catch this: the change happens inside the allowed batch.

**Fix:** list every state-changing call of a batch (level 1 and up) in the Allow text, or refuse batches that mix navigation with edits. **Test:** a batch with set_selection and a delete shows both in the Allow text.

### - [x] 497. The Allow window can be clicked by accident the moment it appears (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `McpPending.shown` is set when the window is first drawn; the Allow and Allow all buttons (and Enter) work only `ALLOW_ARMS` (0.7 s) later.. Test: `the_allow_buttons_wait_a_moment`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:1139`-`:1165`: the window appears in the middle of the screen without warning and its Allow and "Allow all until AudioCraft closes" buttons work from the first frame; a click meant for the timeline under it lands on them. Example: the person is clicking clips; a remove_track request arrives under the pointer and the next click hits "Allow all": the track goes and every later change runs without asking.

**Fix:** ignore the Allow buttons for about 0.5-1 s after the window appears (from `p.at`), or need a press that starts inside the window. **Test:** a click on Allow in the window's first frame does nothing.

### - [x] 498. Edit tools still run while a dialog waits for the person (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `mcp_call` refuses every call of level 1 and up (edits, set_selection, set_playhead) while `self.dialog` is open; looking still works.. Test: `assistants_only_look_while_a_dialog_waits`
- **Found:** 2026-12-09, commit `0effb029` (medium `/code-review` of part 3, second complete pass)

`src/mcp.rs:1413`: only `run_command` is refused while `self.dialog` is open (item 206); every other edit tool, `set_selection` and `set_playhead` run under it, and a dialog holding a track, clip or marker index, or applying to the selection on OK, then acts on something else. Item 428 lists only Rename Track and Rename Marker. Example: an effect dialog over a 0.2 s selection; the assistant calls set_selection 0-600; OK processes 10 minutes.

**Fix:** refuse every call at level 1 and up while a dialog is open, as for run_command. **Test:** set_selection and remove_track are refused while a dialog is open.

### - [ ] 391. get_changes misses edits once a file's history is full (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The change snapshot holds the open file's audio version, so an edit at a full history (step and count unchanged) is listed; the session side still compares the step, the count and the label (two same-named steps at a full session history can still be missed).. Test: `issue391_an_edit_at_a_full_history_is_listed`
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 3, MCP)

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

## Files: open, import, export (36: 13 Medium, 23 Low)

### - [x] 351. On Linux a downloaded FFmpeg build can be ignored afterwards (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): After unpacking, `no_shared_write` takes group and world write off everything below the staging folder (links left as they are), so `trusted()` accepts the build.. Test: `issue351_507_a_build_unpacked_under_umask_002_is_trusted` (Unix; runs on Linux CI)
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/ffmpeg.rs:141`-`:158` (`trusted`) refuses any decoder with a group- or world-writable folder above it, and `builds_in` keeps only trusted paths; `private_dir` (`:510`) makes only the decoders folder and the build's folder 0700, while what `tar` unpacks gets the user's umask, 002 on Ubuntu and other systems with per-user groups (folders and `ffmpeg` 0775). The download succeeds, then `find()` finds no decoder, and downloading again changes nothing.

**Fix:** after unpacking, take group and world write off everything under the build's folder (or trust only up to the private root AudioCraft made). **Test:** unpack with umask 002 (a stand-in archive): the build is found.

### - [x] 353. Relinking to a file that is already open makes no undo step (Medium)

- **Status:** Fixed in part, see #602
- **Fixed:** 2026-12-09, commit `44676c6f`: relinking a missing file to one already open points the undo history's clips at the open file as well, so no undo step names the closed placeholder (no step of its own: every step already names the open file); the rate check is still not made. Test: `tests_review::issue353_relink_to_an_open_file_keeps_undo_whole`
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue353_relink_to_an_open_file_keeps_undo_whole` fails with it undone in a copy of main at `e197d021`; the rest is #602.
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/relink.rs:291`-`:308`: when the new path is open already as another file, the session's clips are pointed from `id` to `other`, the placeholder `id` is closed, and no undo step is made; the session history still holds snapshots whose clips name `id`, a file no longer open. Undo of an earlier edit brings back clips that play silence and can't be relinked. The rate check that adding a clip makes is skipped too.

**Fix:** record an undo step (`session_push("Relink Media")`) after pointing the clips at `other`, or keep the file id and swap its audio as the normal relink does; check `other`'s rate against the session. **Test:** relink to an open file, then undo an earlier edit: every clip names an open file.

### - [x] 358. A decoder download that can't be put in place deletes the build already there (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `swap_in` moves the old build aside (`.<id>.old` beside it), moves the new one in, and deletes the old one only then; when the move fails it puts the old one back and removes the staging folder.. Test: `issue358_359_a_new_decoder_replaces_the_old_only_when_it_works`
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/ffmpeg.rs:637`-`:639` (`install_checked`) ignores the result of `remove_dir_all(dest)` and only then renames the staging folder. If the rename fails (an `ffmpeg.exe` of that build still running, the folder locked), the old build is partly or wholly gone and `.staging/<id>` stays behind, against the function's own promise that the build already there stays.

**Fix:** move the old folder aside first, move the new one in, delete the old one only once that worked; on a failure put the old one back and remove the staging folder. **Test:** a locked file in the old build: the install fails and the old build is whole.

### - [x] 359. A downloaded decoder that doesn't run still replaces a working one (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `install_checked` checks that the staged build runs (`usable`) before `swap_in` touches the old one; `download_with` no longer checks afterwards.. Test: `issue358_359_a_new_decoder_replaces_the_old_only_when_it_works`
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/ffmpeg.rs:543`-`:548` (`download_with`) checks `usable(&exe)` only after `install_checked` has deleted the old build and moved the new one in. A build whose checksum matches but needs a newer CPU, a missing library or a newer glibc leaves the person with no decoder and the message that it "was installed but does not run on this computer".

**Fix:** check `usable` on the staged build in `install_checked`, before the swap, and keep the old build when it fails. **Test:** a staged build that doesn't run: the old build stays.

### - [x] 369. Building waveform peaks for a long file can start hundreds of threads and crash (Medium)

- **Status:** Fixed in part, see #594
- **Fixed:** 2026-12-09, commit `44676c6f`: `Peaks::build` splits a long channel's first level over `par::map` (at most `par::threads()` threads, a worker's panic passed on rather than an empty part). Test: `tests_review::issue369_long_peaks_are_built_in_order` (a 3-minute channel's blocks against a plain pass)
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/audio.rs:457`-`:461` (`Peaks::build`) starts one scoped thread per 1M samples of each channel with no cap, ignoring `par::threads()` and the Preferences thread limit; a 3-hour 48 kHz stereo file starts about 494 per channel. `scope`'s `spawn` panics when the system refuses a thread (AGENTS.md: never crash), and a worker that panics becomes an empty part (`unwrap_or_default`), shifting all later peaks.

**Fix:** run it through `crate::par::map_min` over the chunk indices, or cap the parts at `par::threads()`. **Test:** a long input builds with at most `par::threads()` threads.

### - [x] 371. A file that fails partway through decoding opens as if complete (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `audio::take_blocks` (the decode loop, split out of `load`) returns why only part was read (an error after some audio, or skipped reads) and `LoadedFile`/`PreparedImport` carry it as `partial`; the import shows a message and sets `AudioFile::partial_read`; `save_file_at` refuses a plain Save over the file's own path while it is set (Save As can, asking before replacing); `mark_saved` clears it.. Test: `issue371_a_read_that_stops_halfway_is_flagged_and_save_keeps_the_original`
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/audio.rs:370`-`:379` (`load`): once some audio is decoded, a decode error (`Err(_) => break`) or the 65th read error ends the loop and `load` returns Ok with no flag. A FLAC on a network share that drops 10 minutes into 60 opens as 10 minutes; Save writes that back over the original and the last 50 minutes are gone.

**Fix:** return a partial-read flag or warning with `LoadedFile`, shown by the interface, and keep Save from writing over the original without asking. **Test:** a stream that fails halfway loads with the flag set.

### - [x] 400. Imported settings choose which program AudioCraft runs as the video decoder (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `import_settings` puts this computer's `LOCAL_PREFS` (decoder exe, folder, repos; MCP enabled, level, confirm, port, rate) back into an imported preferences.json (or leaves them out), and Import Application Settings restores them in the running prefs after loading.. Test: `issue400_imported_settings_keep_this_computers_decoder_and_mcp`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/export.rs:300` (Import Application Settings) writes the other preferences.json as it is, `video_decoder_exe`, `video_decoder_folder` and `video_decoder_repos` with it; `video::ensure_decoder` (`src/video.rs:376`-`:379`) runs `video_decoder_exe` with no trust check whenever it is an absolute path to an existing file. A settings file someone sends can name `C:\Users\Public\x.exe` (or a share path), run at the next video import. It also turns the MCP server on at any level with confirmation off (`mcp_enabled`, `mcp_level`, `mcp_confirm`).

**Fix:** keep this computer's decoder paths and MCP fields on import (as for `mcp_token`), or ask before taking them. **Test:** an imported bundle naming a decoder and MCP on leaves both as they were.

### - [x] 404. Relinking a file can throw away edits made while its audio is read (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `extra.relinks` keeps the file's audio version at the request; `finish_relink` refuses (noted in the row) when the version changed meanwhile.. Test: `issue404_an_edit_during_a_relink_survives`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/relink.rs:329` (`finish_relink`) replaces `data` and `history` and sets `saved_pos = Some(0)` without checking `dirty()` again; `relink_file` refused a file with changes only when the relink was asked for. Amplify applied while a long WAV is decoded is overwritten by the disk audio and the history reset to the single step "Relink", without a prompt.

**Fix:** in `finish_relink`, refuse (noted in the row) when the file is no longer offline and is dirty, or when its `hist_pos` or `version` changed since the request. **Test:** an edit between the request and the answer survives.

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

### - [x] 600. A hostile session can still run AudioCraft out of memory through many clips with keyframes (#522 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `sanitize_loaded` then counts every envelope's keyframes (`Session::each_envelope`) and thins each in proportion when the total passes `MAX_SESSION_KEYFRAMES` (200,000), keeping at least its ends.. Test: `issue600_a_sessions_keyframes_stay_within_the_total`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/session.rs:989`: the limit is per envelope; the number of tracks, clips and lanes has none. 150 clips with 20,000 curved keyframes each is the 3,000,000 of #522, baked at 64 points per segment on every mix refresh.

**Fix:** limit the total keyframes per session (or clips and lanes) in `sanitize_loaded`, or limit the baked output in `snapshot_with`. **Test:** such a session loads within the total limit.

### - [x] 601. File > Close still breaks Undo for a file an undo step uses (#521 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-09, branch `review/verify-older` (not committed yet): `close_file` refuses (with a message) while a session history step's clips use the file; closing the session first clears the history, so Close Session and Media still closes it.. Test: `issue601_close_keeps_a_file_undo_needs`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/app.rs:2945` (`close_file`, File > Close and the Files panel) checks only the clips the session has now; #521's fix changed only Close Unused Media. Delete a file's only clip, close the file, Ctrl+Z: the clip comes back silent and Relink can't find it.

**Fix:** refuse in `close_file` too (or make the file an offline placeholder) when a `session_hist` step uses it. **Test:** after Close and Undo, the clip's file is open or offline.

### - [ ] 362. A BtbN rebuild during a download looks like a tampered download (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/ffmpeg.rs:538`-`:539` fetches the archive (about 100 MB) before the checksum list. BtbN's `latest` release is rebuilt often; if it changes between the two fetches the hashes differ and the person reads "does not match its published checksum".

**Fix:** fetch the checksum list first, and on a mismatch for a `latest` URL retry once or say the release changed. **Test:** none (network).

### - [x] 373. Cached peaks ignore the "clip float files on open" setting (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The peak cache key (`cache_file_with`) holds the "clip float files on open" setting with the path, size and modification time.. Test: `peakcache::issue373_the_clip_setting_is_part_of_the_cache_key`
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/peakcache.rs:20`-`:32`: the cache key is the path, size and modification time, but the decoded data also depends on Preferences > Data "clip float files on open" (`src/audio.rs:399`); `decode` checks only frame and channel counts. A float WAV peaking at +6 dBFS cached with clipping off still shows ±2.0 after the setting is turned on.

**Fix:** put the clip setting (or a decode-options hash) into the key. **Test:** the same file under both settings gives two cache entries.

### - [x] 374. A failed MP3/AAC export leaves its temporary WAV, and long exports get the wrong advice (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The MP3/AAC export's temporary WAV is removed by a drop guard on every path (a failed write included), and audio past a 24-bit WAV's 4 GB goes through a float (RF64) intermediate instead of failing with WAV advice.. Test: By reading (a full disk)
- **Found:** 2026-12-08, commit `30e22cfb` (medium `/code-review` of part 1, audio engine)

`src/audio.rs:1222`: `std::fs::write(&tmp, ...)?` returns on an error without removing `tmp` (up to several GB in the temp folder, e.g. a nearly full disk). The 24-bit intermediate also refuses anything over 4 GB (about 6.5 hours of 48 kHz stereo) with "save it as 32-bit float or split it", which makes no sense for an MP3.

**Fix:** remove `tmp` on every path (a guard that deletes it when dropped); use a float or RF64 intermediate, or an MP3-specific message. **Test:** a write that fails leaves no temporary file.

### - [x] 403. A group id near u64::MAX in a session gives every new track and clip the same id (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `sanitize_loaded` (both loaders) ends with `renumber_wild_groups`: group ids past `session::MAX_ID` get fresh ids above the largest in-range id (shared ones stay shared), and `next_id` is brought below the limit; app.rs's MAX_ID names the session's.. Test: `issue403_a_huge_group_id_is_renumbered`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/sesx.rs:912`: `next_id` is `max(group ids).saturating_add(1)`, u64::MAX for such an id, and `Session::id()` keeps returning it; the .acsession loader (`src/app.rs:5446`) is the same, `check_session_parts` (item 93) bounding track and clip ids but not `groups`. After two splits both new clips share u64::MAX; `find_clip` finds the first, and deleting either removes both.

**Fix:** refuse or renumber group ids above `MAX_ID` (2^53) in both loaders. **Test:** a session with a huge group id opens with ids below MAX_ID.

### - [x] 405. After a split, each part keeps a fade that can be longer than itself (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `split_clip` calls `keep_fades_apart` on both halves after their lengths are set (Ripple Delete splits through it too).. Test: `issue405_split_parts_keep_fades_that_fit`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/session.rs:1373`: the left part keeps `fade_in`, the right `fade_out`, with no `keep_fades_apart`; Ripple Delete splits through `split_clip` too. A 10 s clip with an 8 s fade-in split at 1 s leaves a 1 s clip with an 8 s fade-in, never above 1/8 gain, and a .sesx save writes a fade longer than the clip.

**Fix:** call `keep_fades_apart()` on both halves after setting their lengths. **Test:** split inside a long fade: both parts' fades fit them.

### - [x] 406. A video whose sound runs far past its claimed length fills memory (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The open-ended sound parts of a video import (the single part and the last one) are read with `-t` up to `audio_cap` (the claimed length and a margin of 10 s or a tenth more, within the longest video kept), and frames past it are not kept.. Test: `issue406_video_sound_is_read_to_its_claimed_length` (the cap; the stream itself needs a real decoder)
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/video.rs:842` (`stream_audio_part`, single part and the open-ended last part): `ensure_room` is checked against the claimed duration only, no `-t` is passed and `push` grows without limit; an .mp4 claiming 10 s but holding 12 h of audio streams about 16 GB until the allocation fails and AudioCraft aborts.

**Fix:** stop at the claimed frames plus a margin, or pass `-t` for the claimed duration. **Test:** a stand-in stream longer than claimed is cut at the margin.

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

### - [x] 413. Video playback and export threads still panic when the system refuses a thread (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `PlayStream::launch`, `FrameSeeker::new` and the stderr reader in `mux_audio_with` start their threads with `par::spawn` (a named `Builder::spawn` that returns an error); a refusal means no stream, no seeking previews or an unread error report, never a panic. No `std::thread::spawn` is left outside tests.. Test: By reading (thread limits); `par::spawn`'s refusal is tested by `issue594_map_works_when_no_thread_starts`
- **Found:** 2026-12-08, commit `af9ee8d6` (medium `/code-review` of part 4, files)

`src/video.rs:1451` (`PlayStream::launch`), `:1288` (`FrameSeeker::new`) and `:1201` (the stderr reader in `mux_audio_with`) use `std::thread::spawn`, which panics on the interface thread when no thread can be made (item 237 changed the others to `Builder::spawn`).

**Fix:** use `std::thread::Builder::new().spawn()` and treat a refusal as an error or no stream. **Test:** none (grep: no `thread::spawn` left outside tests).

### - [ ] 491. Converting to a much lower sample rate aliases (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `f18e88a3` (medium `/code-review` of part 1, second complete pass)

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

### - [x] 525. More thread starts in video import and the version probe panic when the system refuses a thread (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `import_stream` runs its sound part on the calling thread when `par::spawn_scoped` is refused; `decode_in_parts` treats a refused part as a failed read (None); `probe_version` stops the program and answers None when its reader thread can't start.. Test: By reading (thread limits)
- **Found:** 2026-12-09, commit `bef7cb8a` (medium `/code-review` of part 4, second complete pass)

Beyond item 413's lines: `std::thread::scope` spawns in `import_stream` (`src/video.rs:993`) and `decode_in_parts` (`:803`, `:805`) panic in the worker, which has no catch_unwind, so no `Done` is sent and the panel stays Loading; `ffmpeg::probe_version` (`src/ffmpeg.rs:223`) uses `std::thread::spawn` on the interface thread. Against AGENTS.md's "Never crash".

**Fix:** use `Builder::spawn_scoped`/`Builder::spawn` and treat a refusal as an error; wrap the import worker in catch_unwind that sends `Done(Err)`. **Test:** none (thread limits); code review.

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

### - [x] 603. The export name typed is shortened or replaced without a word (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `ExportOpts::name_note` says in the dialog when the saved name differs from the one typed (shortened to 120 characters, or characters a file name can't hold); a name of only dots or spaces is saved as "Untitled".. Test: `issue603_a_changed_export_name_is_said`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/export.rs:69`: `library::safe_file_stem` keeps 120 characters, trims dots and spaces and turns a dots-only name into 'Session' (the line's own fallback is 'Untitled'); two 130-character names differing after 120 go to one file.

**Fix:** show or refuse the changed name instead of changing it quietly; use 'Untitled' for dots-only. **Test:** an over-long export name is reported.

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

## Effects and plug-ins (31: 10 Medium, 21 Low)

### - [x] 342. An open plug-in editor can stay on the old instance after the playing one is replaced (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `Chain::take_built` raises `PLUGIN_ERA` when a built plug-in instance replaces the playing one (as well as `make`), so an editor that looked between the build and the swap looks again.. Test: `issue342_the_swap_raises_the_plugin_era`
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/dsp.rs:3766` (#133's fix): `PLUGIN_ERA` goes up in `Effect::make`, which runs on the effect builder's thread before the audio thread puts the new instance in place (`ChainCache::take_built`, `Chain::take_built`). If `plug_reattach` (`src/plugdock.rs:381`-`:394`) runs in between, it still finds the old instance, stores `looked = Some(key)` with the new era, and never looks again: after a setting change that `update` can't apply while playing, the editor drives an instance that no longer plays and its knobs do nothing audible.

**Fix:** raise the era where the new processor goes into a live chain (`take_built` / `update_slots` replacing `procs[i]`), not in `make`. **Test:** with the era raised only at the swap, a reattach between build and swap looks again after the swap.

### - [x] 360. A remembered VST3 is loaded from folders no longer in use (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `locate_vst3` loads a listed bundle only when `may_load_listed` finds it inside a folder in use now (`AUDIOCRAFT_PLUGIN_PATH`, else the host's standard folders, plus the person's folders; no `..`, absolute paths, case ignored on Windows); otherwise the scan finds it or not.. Test: `issue360_a_listed_vst3_loads_only_from_a_folder_in_use` (folder rule; the load itself needs a real plug-in)
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/plugins.rs:355`-`:367` (`locate_vst3`) loads a bundle from any path in plugin-list.json; the only check is `in_removed_folder`, which covers folders removed during this run. `AUDIOCRAFT_PLUGIN_PATH` (which AGENTS.md says replaces the standard folders) and folders removed in an earlier run are ignored: a plug-in kept out that way is still loaded when a session uses it.

**Fix:** load a remembered bundle only when its path is inside a folder in use now (the override or the standard folders, plus the person's folders); otherwise scan. **Test:** with the override set, a listed bundle outside it is not loaded.

### - [x] 416. Automating a delay time resizes delay lines on the audio thread (Medium)

- **Status:** Fixed in part, see #607, #595
- **Fixed:** 2026-12-09, commit `44676c6f`: Delay, Analog Delay and Chorus/Flanger lines are made with room for their longest time (`line_with_room`: 5 s, 5.5 s and 0.25 s), so a new time resizes within it, never allocating on the audio thread. Test: `tests_review::issue416_a_new_delay_time_allocates_nothing` (retune and the next block under the counting allocator: 0)
- **Note:** 2026-12-09: the fixed part verified: `tests_review::issue416_a_new_delay_time_allocates_nothing` fails with it undone in a copy of main at `e197d021`; the rest is #607, #595.
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:5315` (`DelayFx::retune`, `l.resize(self.len, 0.0)`), `:5498` (`ModDelay::retune`) and `src/fx2.rs:152` (`AnalogDelay::retune`) grow the lines with `Vec::resize`, run in `Chain::take_built` on the audio thread: a lane sweeping time_ms from 100 to 2000 ms reallocates up to 5 s x rate x 4 B per channel (3.8 MB at 192 kHz) inside the callback, and playback drops out.

**Fix:** make each line its largest size (the 5 s `safe_value` limit) when the processor is built, and change only the read length in `retune`. **Test:** a time sweep under the counting allocator: no allocation while playing.

### - [x] 417. Effects added while playing build their big buffers on the audio thread (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `Processor::prepare(channels)` makes the per-channel buffers at build time; `Effect::make` calls it for two channels. Done for the Convolver (and its late tail and the FFT Filter's), Spectral (noise reductions, DeReverb), Automatic Pitch Correction (line, history, pitch search buffers), Delay, Chorus/Flanger, Studio/Full/Surround Reverb, the Graphic Phase Shifter and the EQ filter chains, with `Series`/`DryWet` passing it on; `process` still sizes for another channel count. The other effects that still allocate on their first block are #641.. Test: `issue417_first_blocks_allocate_nothing`
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

The first `process` sizes large buffers: the Convolver's frequency delay line (`src/fx2.rs:1394`, `if self.ch.len() != nc`, several MB for the 6 s cathedral), Spectral's channels (`src/fx2.rs:1637`), Automatic Pitch Correction's line (`src/fx3.rs:485`), the Delay / Chorus / Flanger lines (`src/dsp.rs:5323`, `:5506`); again whenever the channel count changes. Adding a cathedral Convolution Reverb while playing drops out as it comes in.

**Fix:** size these when the processor is built (`make` runs on the builder thread) for the expected channels; keep the lazy path as a fallback. **Test:** each of these processors' first block under the counting allocator: no allocation.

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

`src/fx2.rs:1015` (`StudioReverb::retune`) refuses when `pre_len` changes, and `pre_len` depends on predelay and decay (`farthest`, `:963`-`:979`), so a fresh, empty reverb is swapped in (Studio, Full and Surround Reverb). `glides_when_automated` (`src/dsp.rs:773`) tests two processors with the same settings and caches by name, so the menu gives no warning. Notch Filter and DeHummer do the same when the filter count changes. Example: Decay automated 0.6 to 0.9: the tail drops out at every new value.

**Fix:** size the pre-delay line for the largest decay and predelay so retune keeps it; let `glides_when_automated` test a changed setting. **Test:** retune of a reverb with a changed decay succeeds.

### - [x] 595. New delays reserve seconds of memory on the audio thread on their first block (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Since #417/#641 every processor's lines are made by `Processor::prepare` when it is built (`Effect::make`, for the file's channels by `Shared::prepare_chains`): Delay, Analog Delay and Chorus/Flanger make their lines with their room there, not in `process`.. Test: `issue641_no_effect_allocates_on_its_first_block` (every built-in effect's first block, 1, 2 and 6 channels)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/dsp.rs:5346` (`line_with_room`) and the 0.29.8 fix for #416: Delay, Analog Delay and Chorus/Flanger lines are made empty and their first `process` reserves 5 s, 5.5 s or 0.25 s per channel (StudioReverb's pre line about 0.56 s, `src/fx2.rs:1034`), on the audio thread; #417 lists the allocation, this makes it much bigger. Example: a 100 ms Delay added while playing at 192 kHz reserves about 3.8 MB per channel in the callback, not 77 KB, and every instance keeps it.

**Fix:** make the lines with their room when the processor is built (builder or interface thread), not lazily in `process`. **Test:** adding a delay while playing allocates nothing on the audio thread.

### - [x] 607. Analog Delay can still allocate on the audio thread when time plus spread passes 5.5 s (#416 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): The Analog Delay's room is 6 s, and `retune` never grows a line past the capacity it was made with (a time and spread longer than it are held at its length).. Test: `issue607_a_long_time_and_spread_allocate_nothing` (100 ms + 10 ms to 5000 ms + 2000 ms: no allocation)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/fx2.rs:131`: the right line is time + spread long but its room is 5.5 s, while time goes to 4000 ms (5000 by MCP) and an automated spread to 2000 ms; past 5500 ms `AnalogDelay::retune` resizes past the capacity on the audio thread (about 1.1 MB per channel at 48 kHz).

**Fix:** size the room for the longest time plus the longest spread (e.g. 10 s), and test such a case. **Test:** a spread lane taking time + spread past 5.5 s allocates nothing.

### - [x] 608. Guitar Suite allocates on the audio thread when its Mix drops below 1 (#414's fix) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `DryWet::prepare` (from #641) makes the dry buffers when the effect is built, so the first block below Mix 1 only copies into them.. Test: `issue608_guitar_suite_mix_below_one_allocates_nothing`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/fx2.rs:1849`-`:1856` (`DryWet::process`): at mix 1 the dry copy is skipped and `dry` stays empty; the first block after a retune to mix < 1 runs `ensure` and `extend_from_slice`, which allocate, and again whenever the block grows. Example: a Mix lane from 1.0 to 0.5 while playing.

**Fix:** keep the dry buffers filled (or reserve them in `retune`/`new` for the largest block); add an alloc_count test from 1.0 to 0.5. **Test:** retuning Mix from 1 to 0.5 allocates nothing.

### - [ ] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [ ] 364. Rack effect windows copy the slot and take the engine lock every frame for every effect (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/rack.rs:913` calls `with_live_proc` for every effect shown, to find a meter's readings (item 130); it clones the slot (a Convolution Reverb's impulse response with it) and takes the engine's lock each frame, though only the Loudness Meter and Automatic Pitch Correction have readings.

**Fix:** call it only for effects that have readings. **Test:** a Convolution Reverb window: no lock taken per frame.

### - [ ] 365. The Effect dialog never clears the readings it shows (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/dialogs.rs:1372` sets `show_readings(...)` but, unlike `src/rack.rs:920`, never sets it back to None after drawing, so the thread-local keeps the last preview meter's readings after the dialog closes; a later effect drawn without setting them shows stale values.

**Fix:** call `crate::fx3::show_readings(None)` after the form. **Test:** after the dialog is drawn, no readings are left set.

### - [ ] 418. Chorus/Flanger, Analog Delay and Phaser tails sink into denormals (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:5520` (`ModDelay` writes `x + delayed * self.fb` unflushed), `src/fx2.rs:175` (AnalogDelay's feedback and low-pass state) and `src/fx2.rs:87` (the Phaser's `*last * self.fb` and all-pass state); item 50's `flush_denormal` went only into `DelayFx`, `Comb` and `Allpass`, and the audio thread sets no FTZ/DAZ. After a Flanger at 0.9 feedback goes quiet, every sample can run 10-100x slower.

**Fix:** run these feedback writes and filter states through `flush_denormal`. **Test:** after a long silence, the states hold no subnormal values.

### - [ ] 420. At low sample rates the Phaser goes unstable and silences the chain after it (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/fx2.rs:70`-`:84`: the sweep runs between fixed 200 and 4000 Hz; past Nyquist `tan(PI*f/rate)` turns negative, the all-pass coefficient passes ±1 and the state blows up to inf/NaN. `Chain::process` turns NaN into silence, but the Phaser's state stays NaN: the default Phaser on a 6 kHz file silences the rest of the selection. `every_effect_runs_at_low_sample_rates` passes only because NaN becomes 0.

**Fix:** limit `hi` and `lo` to below about 0.45 x rate in `Phaser::new`, as `Biquad::new` does with `fit`. **Test:** the Phaser at 6 kHz gives finite, non-silent output.

### - [ ] 421. An extreme EQ gain makes a band go silent for good (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:63` (`safe_value`) leaves every `*_db` field unlimited, and `Biquad::new` computes `a = 10^(gain_db/40)`, which underflows to 0 or overflows: a Parametric EQ band at `gain_db: -2000` from a session or preset gets NaN coefficients and the track plays silence.

**Fix:** limit `gain_db` (and similar dB settings) to a sane range in `safe_value` or `Biquad::new`. **Test:** a band at -2000 dB gives finite output.

### - [x] 422. `change_speed` has no ratio limit (hardening) (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `change_speed` limits the ratio to `1/STRETCH_MAX..=1/STRETCH_MIN` and takes 1 for a value that is not finite.. Test: `issue422_change_speed_is_bounded`
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/dsp.rs:5704`: unlike `stretch_range` and `pitch_range` (item 127), a ratio near 0 or NaN makes the virtual rate 1 Hz, and `resample` asks for frames x rate samples (about 23 billion for 10 s at 48 kHz): an allocation failure and abort. Today only the dialog's 10-1000 % slider reaches it.

**Fix:** limit `ratio` to `1/STRETCH_MAX..=1/STRETCH_MIN`, 1.0 when not finite. **Test:** `stretch_and_pitch` with ratio 1e-6 and NaN returns at a bounded length.

### - [ ] 423. The Multiband Compressor leaves channels past the 8th unprocessed (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `d2fba2ca` (medium `/code-review` of part 5, effects)

`src/fx2.rs:373`: `bands` is a fixed `[[f32; 3]; 8]` and both loops take `nc.min(8)`, so channels 9 and up pass through while 1-8 are compressed and get makeup gain: a 10-channel file with +6 dB makeup comes out unbalanced.

**Fix:** keep band values for every channel (a scratch Vec sized once), or apply the gains to all. **Test:** a 10-channel file: channels 9 and 10 change like the others.

### - [ ] 424. Vocal Tract's glottal phase runs away at very high pitch (Low)

- **Status:** Open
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

### - [ ] 529. In the FFT Filter curve, dragging a point past its neighbour moves the neighbour instead (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/dsp.rs:6545`-`:6566` (`curve_editor`): the points are sorted every frame while the drag keeps its index, so after crossing, index `i` is the neighbour, which jumps to the pointer and loses its value. Example: points at 100 Hz, 1 kHz, 5 kHz; drag 1 kHz past 5 kHz: the 5 kHz point follows the cursor and a 0 dB point is left at about 5 kHz. The fade-curve dialog uses the same editor.

**Fix:** keep the dragged x between its neighbours, as `equi::phase_curve_editor` does. **Test:** a drag past a neighbour leaves the neighbour's value unchanged.

### - [ ] 530. With "Smooth curves through fade points" off, fades with points still curve (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/curves.rs:464` (`fade_gain`) and `session::fade_table` always call `eval`/`bake` with `smooth = true`, so segments without handles follow the monotone spline whatever the preference; it only changes which handles the points get (`:513`). Example: one point at (0.5, 0.2), preference off: at 0.25 the gain is about 0.06, not the straight 0.1, on screen and in playback.

**Fix:** pass `prefs::smooth_fade_points()` as `smooth`, and make the test at `src/tests_app.rs:5821` check the straight value. **Test:** with the preference off, a fade point's segments are straight.

### - [ ] 531. Opening a plug-in's Generic Controls nudges its values and marks the session changed (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/plugins.rs:618`-`:626` (`params_ui`): every value goes through `to_normalized`/`from_normalized` (clamped, ln/exp for log tapers) and any difference above `f32::EPSILON` counts as an edit, which `rack_windows` turns into `rack_set` (touch and mix refresh). Example: a log-taper frequency at 1000 Hz becomes about 999.9999 and the session shows unsaved changes.

**Fix:** write back only when the widget changed (`r.changed()`), or compare normalized values. **Test:** drawing Generic Controls without input changes no value.

### - [ ] 532. After reordering or removing a rack slot, the multi-pick points at other effects (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/rack.rs:1416` (drag reorder) and `:1423` (Remove Effect from the slot's menu) leave `extra.rack_picked` with the old slot numbers; `remove_picked_effects` clears it, these paths don't. Example: pick slots 1 and 2, drag slot 1 below slot 4, Delete: the effects now in slots 1 and 2 go.

**Fix:** remap or clear `rack_picked` (and `rack_selected`) when `move_slot` or the menu's remove changes the slots. **Test:** after a reorder, Delete removes the effects that were picked.

### - [ ] 533. A new preset can get the name of an existing one (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/rack.rs:1194` names a rack preset `My Rack {len+1}`, and the Rack Effect window (`:884`) `{effect} {count+1}`; after a delete the next save repeats a name, picking it loads the first, and Delete removes both.

**Fix:** use the lowest number not already taken. **Test:** save, delete the first, save again: the names differ.

### - [ ] 534. Bypassing a plug-in from the Plug-ins panel can't be undone (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/plugdock.rs:824` calls `rack_set(t, s, None)`; the rack's own power switch records "Effect On/Off". Ctrl+Z leaves the effect bypassed (or undoes an older step).

**Fix:** pass `Some("Effect On/Off")`. **Test:** Bypass in the panel, then Undo, turns it back on.

### - [ ] 535. Vocal Tract says "igh" words as "ei" (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/tract.rs:148` and `:158` (`spell`): "igh" becomes "ai", then the later rule "ai" to "ei" rewrites it; "night" is said "neyt", "high" "hei", "light" "leit".

**Fix:** map "igh" to a sound no later rule rewrites, or replace in one pass. **Test:** `spell("night")` keeps the "ai" sound.

### - [ ] 536. Switching the Graphic Phase Shifter from 360° to 180° doesn't count as a change (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `28d4cad2` (medium `/code-review` of part 5, second complete pass)

`src/dsp.rs:3688`-`:3692`: the points are clamped to ±180 but `ch` is not set, so the effect dialog's preview and Apply keep the old curve until something else changes.

**Fix:** set `ch = true` when a point was clamped. **Test:** switching the range with a point at +300 reports a change.

### - [ ] 609. Opening the Parametric EQ now cuts 21.6-22 kHz at 44.1 kHz, and still cuts gains beyond ±96 dB (#527 in part) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/equi.rs:649`: the frequency field's top is now rate × 0.49 and `fx_ui::number` writes back every frame, so a 22,000 Hz low-pass (the old maximum) becomes 21,609 Hz on open at 44.1 kHz and the effect is marked changed; gains beyond ±96 dB and frequencies below 10 Hz (from MCP or a file) are still cut.

**Fix:** write the fields back only on a user edit, or use the setting's full safe range. **Test:** opening the EQ on a 44.1 kHz file leaves a 22 kHz band unchanged.

### - [ ] 610. rack_set's by-place fallback can put a removed effect's lanes on another effect (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/rack.rs:534`: the fallback checks only that the names match, not that the effect now at that slot is new; plug-ins match by display name, so a VST3 and a CLAP build of one plug-in inherit each other's lanes. Example: [Delay A, Delay B] set to [Delay B, Delay C]: both lanes go to B and C gets none.

**Fix:** also require that the effect at `k` is new (`!old.contains(&new[k])`), and compare plug-in ids, not names. **Test:** the example leaves C with A's lane and B with its own.

### - [x] 641. More effects still make buffers on their first block while playing (#417 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): `prepare` for Phaser, Analog Delay/Echo, DeEsser, Multiband, the filter banks (Graphic EQ, Notch, Scientific), Exciter, Click Remover, the loudness meters, Phase Correction and the convolver's transform buffers (FFT Filter); the Studio Reverb no longer shrinks its working list; `Chain::prepare` and `Shared::prepare_chains` make the file rack and the dialog preview ready for the playing file's channel count where a file becomes the source or the rack changes.. Test: `issue641_no_effect_allocates_on_its_first_block` (every built-in effect, 1, 2 and 6 channels), `issue641_a_file_rack_is_ready_for_the_files_channels`
- **Found:** 2026-12-10, while fixing #417 (every built-in effect's first stereo block under the counting allocator)

#417's fix makes the biggest buffers when an effect is built (`Processor::prepare`, called by `Effect::make` for two channels): the Convolution, Studio, Full and Surround Reverbs, Delay, Chorus/Flanger, the noise reductions, DeReverb, Automatic Pitch Correction, Graphic Phase Shifter and the EQ filters. Their first block allocates nothing. These still allocate on their first block (allocations counted): Analog Delay 5 and Echo 5 (delay lines of seconds), FFT Filter 6, Automatic Click Remover 8, Mastering 4, Vocal Enhancer 4, Phaser 3, Graphic Equalizer 3, Notch Filter 3, Scientific Filter 3, Guitar Suite 3, Loudness Meter 2, Loudness Radar Meter 2, Automatic Phase Correction 2, DeEsser 1, Multiband Compressor 1. A file with other than two channels still sizes every effect's buffers on its first block.

**Fix:** a `prepare` for each of these (what `process` sizes lazily, made at build time), and `Chain::prepare(channels)` called where a file's rack is built for the file's channel count. **Test:** `issue417_first_blocks_allocate_nothing` over every built-in effect, and over a 1- and a 6-channel block after `prepare` with that count.

## Interface (73: 19 Medium, 54 Low)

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

### - [x] 450. With Brightness or Saturation moved, every colour lookup rebuilds the whole palette (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `theme::palette` goes through `palette_for(kind, b, s)`, which keeps the adjusted palette made last on its thread with its key (theme, Brightness bits, Saturation bits) and builds it again only when one changes.. Test: `issue450_the_adjusted_palette_is_built_once_per_setting`
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 6's theme.rs, dock.rs, layout.rs and prefs_ui.rs, read in full)

`src/theme.rs:1088`-`:1098` (`palette`) calls `adjusted` on every call when the adjustment isn't neutral (about 55 blends and five contrast searches with `powf`), and every colour getter calls it, thousands of times a frame; `craft_theme_json()` also rebuilds its string from about 30 of them each pass. The interface stutters during playback.

**Fix:** cache the adjusted palette keyed on (theme, brightness bits, saturation bits) and rebuild it only when one changes. **Test:** two lookups with the same settings build the palette once.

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

### - [x] 611. Undo and Redo can change a file's save format chosen outside Convert Sample Type (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `AudioFile::choose_format` sets the format for every undo step since the last Convert Sample Type (steps before a conversion keep theirs); the Properties panel's Save Format and the insert-into-Multitrack conversion use it.. Test: `issue611_a_chosen_save_format_survives_undo`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/app.rs:688` (`goto_history`) restores `fmt_hist[pos]` (#426's fix), but the Properties panel's Save Format (`src/panels.rs:1003`) and the insert-into-Multitrack conversion (`src/dialogs.rs:2372`) set `bits`/`float` without `keep_fmt`. Example: 16-bit WAV, Amplify, Save Format 24-bit, Undo the Amplify: Save writes 16-bit with no notice.

**Fix:** record those changes (call `keep_fmt` and rewrite the current step's entry), or restore formats only for Convert Sample Type steps. **Test:** Undo after a Save Format change keeps the chosen format.

### - [x] 612. Closing the Track EQ can still rename another edit's undo step (#559 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `close_track_eq` (and switching the window to another track) pushes "Track EQ" only when the session differs from the undo step shown (`session_unrecorded`); the flag is cleared wherever the window is reset (track gone, session closed or put aside).. Test: `issue612_closing_the_track_eq_never_renames_another_step`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/ui_multi.rs:1241`: an EQ change is recorded as 'Edit' by `session_hist_catch_up` on mouse release while the window is open, but `track_eq_changed` stays set, so closing calls `session_push("Track EQ")` with nothing new and renames the step in front (e.g. a later 'Move Clip'), or after Ctrl+Z truncates Redo; the flag also stays set when the window is shut because its track went (`:1254`, `:1259`).

**Fix:** push only when the session differs from the current step, clear the flag wherever the window is reset, or compare `hist_state` from when it opened. **Test:** change the EQ, move a clip, close the EQ: Undo undoes the EQ, not the move.

### - [x] 613. On Windows, Shift+Delete can still run Cut (#538 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `clipboard_events_as_keys` follows the modifiers through the frame's events in order (ModifiersChanged, keys, buttons) and decides each Cut by the modifiers held at it.. Test: `issue613_shift_delete_sent_as_cut_is_ripple_delete` (`[ModifiersChanged(SHIFT), Cut]`)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/layout.rs:171`-`:180`: `held` reads modifiers only from Key and PointerButton events, else from last frame, but modifier changes arrive as `Event::ModifiersChanged` (`vendor/crates/egui-winit/src/lib.rs:2394`), which it ignores, and it takes the frame's last event, not the one before the Cut. With `[ModifiersChanged(SHIFT), Cut]` in one frame the Cut becomes Ctrl+X. The #538 test feeds a Delete key event egui-winit never sends.

**Fix:** walk the events in order tracking `ModifiersChanged` up to each Cut (or turn off egui-winit's clipboard shortcuts); test with `[ModifiersChanged(SHIFT), Cut]` and no key event. **Test:** that event sequence runs Ripple Delete.

### - [x] 614. A zero-length selection now makes Crop empty the file and Cut empty the clipboard (#542 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `AudioFile::selects_nothing` (a selection with no frame in it); Crop, Copy, Cut, `process` and `transform` do nothing then.. Test: `issue614_a_zero_length_selection_changes_nothing`
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/app.rs:3331`: since #542 a zero-length selection is an empty range, but only `delete_selection` refuses it; Crop slices (0, 0) and pushes 'Crop', `process`/`transform` record no-op steps, and Cut replaces the clipboard with empty audio and says 'Copied'. Zero-length selections still come from Select to Start at 0, Select to End at the end, and pasting empty audio.

**Fix:** treat `b <= a` as no selection in crop, copy, cut and process. **Test:** Crop and Cut with a zero-length selection change nothing.

### - [x] 615. Relink leaves the old per-step formats, so Undo can set the wrong bit depth (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Relink resets `fmt_hist` to the relinked file's format together with `history` and `marker_hist`, as opening does.. Test: By reading: one reset beside the history reset (`src/relink.rs`)
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/relink.rs:351` resets the history to one 'Relink' step and `marker_hist`, not `fmt_hist` (#426). A 16-bit file relinked to a 24-bit one keeps [16, 16]; after an edit and Undo, `goto_history(0)` sets 16 bits and Save writes 16-bit.

**Fix:** reset `fmt_hist` wherever `history` is replaced, as the open path does (`src/app.rs:2373`). **Test:** after a relink and an Undo, the file keeps the relinked format.

### - [x] 616. Esc in a Preferences text field other than the search still cancels the window (#451 in part) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Preferences remembers where the window and its search field were drawn; Esc is held when the focused widget is a field inside the window other than the search, and the search is cleared only when no other field has the keys and no list is open.. Test: `issue616_esc_in_another_field_keeps_preferences_open`; `issue451_esc_in_the_search_clears_it_first` still passes
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/prefs_ui.rs:329`: with the search empty, `esc_held` is only `list_open`, so Esc to leave a folder or port field reverts every change; and Esc that closes a dropdown also clears a non-empty search.

**Fix:** hold Esc whenever a text field had focus at the frame's start, and clear the query only when the search had focus. **Test:** Esc in the port field leaves Preferences open with its changes.

### - [x] 625. Dragging a fade handle can drop a later edit and bring back an undone fade (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `AudioFile::fades` keeps a weak pointer to the step the handles made; `live_fades` holds only while that very step is the current one (no label or position check), so a later "Fade" step is never taken for it and an undo-limit trim cannot shift it.. Test: `issue625_a_later_fade_step_is_not_taken_for_the_handle_fades`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/app.rs:567` (`live_fades`) treats the handle fades as live whenever `hist_pos == base + 1` and the step's label starts with "Fade"; `push` never clears `fades`, and the undo-limit trim in `push` (`:633`) moves history indices without moving `base`. Example: drag Fade In, Ctrl+Z, apply Favorites > Fade Out (another "Fade" step at the same place): the handles show the old fade-in, and dragging the fade-out re-applies both from the earlier step, cutting the Favorites step from the history.

**Fix:** clear `fades` in `push` and `goto_history` (`set_fades` sets it again after its own push), or identify the faded step by its data, not by label and position. **Test:** the example leaves the Favorites Fade Out step in the history.

### - [x] 626. Every shortcut can stop working after the Keyboard Shortcuts dialog is closed from outside (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `cancel_dialog` clears `key_recording` and `key_conflict`.. Test: `issue626_a_cancelled_dialog_ends_key_recording`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/app.rs:2677` (`cancel_dialog`) closes the dialog without clearing `extra.key_recording` (only the dialog's own close does, `src/dialogs.rs:2121`); while it is set, `src/layout.rs:568` skips all shortcut handling. Example: click Change on a command, then close the window or open a session from Explorer with unsaved changes (the Save Changes question cancels the dialog), Cancel: Space, Ctrl+Z, Ctrl+S do nothing for the rest of the run.

**Fix:** clear `key_recording` and `key_conflict` in `cancel_dialog` (or each frame the dialog isn't open). **Test:** after cancel_dialog with a key being recorded, shortcuts run.

### - [x] 628. The Stretch and Pitch preview can play audio from an old selection, edit or file (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `stretch_schedule` keeps `extra.stretch_source` (file id, audio version, selection); when it changes the rendered pieces are let go and `stretch_gen` is raised, as for new settings.. Test: `issue628_the_stretch_preview_follows_a_new_selection_and_an_edit`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/dialogs.rs:655`: rendered pieces are keyed only by piece number and the settings counter; piece -1 means the selection whatever it is now, and a new selection, an edit or another file doesn't bump `stretch_gen`. Example: preview, then drag a new selection: the new one plays unstretched for as long as the dialog is open; after Undo or a file switch the old file's stretched audio plays.

**Fix:** keep the file id, its data pointer and the selection with the settings, and clear `stretch_parts` when any changes. **Test:** after a new selection, the preview renders the new range.

### - [x] 630. A Waveform recording can be inserted into another file (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Recording keeps `recording_file` (the current file when a Waveform recording begins); `place_take` (split from `finish_recording`) inserts into that file, or makes a new file when it was closed; the live take is drawn only on that file.. Test: `issue630_a_take_goes_into_the_file_it_was_recorded_into`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/app.rs:3925`-`:3945` (`finish_recording`) writes the take into whatever file is current when recording stops (`cur_mut`), at the time saved for the old one; a double-click in the Files panel (`src/panels.rs:542`) switches files during a recording without stopping it.

**Fix:** keep the target file id in `recording_at` and insert into it, or refuse to switch files while recording. **Test:** a file switch during recording leaves the take in the file it was recorded into.

### - [x] 633. Edits made while a file is still importing are lost (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `AudioFile::importing` is set on every import placeholder and cleared when its import event arrives; `push`, `set_fades` and `marker_catch_up` refuse edits meanwhile, and `tick_imports` says "<name> is still loading: the edit was not made".. Test: `issue633_an_edit_while_a_file_imports_is_refused_and_said`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/app.rs:2371` (`tick_imports`) replaces the placeholder's history with one "Open" step when the import arrives, but the placeholder is current and can be edited meanwhile (Generate Tones inserts into it). The edit and its undo step vanish.

**Fix:** refuse edits on files still importing, or keep the history and push the decoded audio as a step. **Test:** an edit during an import is refused or kept.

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

### - [x] 347. Preferences > Video shows "Other:" after a Cancel while the decoder is automatic (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Opening Preferences clears `extra.video_other`, so the Video page shows the decoder setting in effect.. Test: `issue347_a_cancelled_other_decoder_choice_is_forgotten`
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/prefs_ui.rs:1230`-`:1262` (#336's fix): `extra.video_other` is set when Other is picked and cleared only by another pick or Browse, never when Preferences is cancelled or closed; `decoder_choice` returns "other" whenever it is set, even with an empty path. Example: pick Other:, Cancel, open Preferences > Video again: the path is empty (automatic is in effect) but Other: is shown.

**Fix:** clear `video_other` when Preferences opens or closes, or keep it with the draft preferences. **Test:** after Other and Cancel, the page shows Automatic.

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

### - [ ] 475. A Rack Effect window taller than the screen can no longer be shrunk (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/rack.rs:841` (0.29.1) makes the window `.resizable(false)`, but its effect area is a ScrollArea capped at 520 pt (`:918`) with the presets row, readings, Mix slider and footer below it. On a short screen (1366x768 at 125%, about 560 pt free) a tall effect such as the Parametric EQ or Multiband Compressor pushes the Mix slider and footer off-screen, and the user can no longer resize the window to reach them.

**Fix:** cap the ScrollArea at the screen's free height minus the window's other rows. **Test:** a rack window opened on a 560 pt high screen fits on it.

### - [ ] 478. A clip name with leading spaces can be shortened to a bare "…" (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/ui_multi.rs:859` (`fit_end`, 0.29.1): the longest start that fits is trimmed with `trim_end()` after the `lo > 0` check, so a name " X long name" with room for one character shows only "…".

**Fix:** check for an empty start after trimming (return None), or trim the name before the search. **Test:** `fit_end` never returns "…" alone.

### - [ ] 544. Dragging a keyframe on a plug-in setting's lane can crash on a NaN range (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/keys.rs:937`: `val.clamp(min, max.max(min))` panics when `min` is NaN; `lanes::kind_of` copies `AutoParam.min`, which `TrackAuto::param_mut` keeps from a plug-in's range. The interface twin of item 390; against AGENTS.md (clamp with bounds that can cross).

**Fix:** use `crate::audio::fit`, or keep min/max finite in `param_mut`/`kind_of`. **Test:** moving a key on a lane with a NaN minimum doesn't panic.

### - [ ] 546. Import Markers in the Waveform editor makes no undo step (Low)

- **Status:** Open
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

### - [x] 552. The time ruler labels some minute marks "0:60" or "2:60" (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `fmt_ruler` rounds to whole seconds before splitting minutes and seconds, and `draw_ruler` makes each tick from a whole step count (`k * minor`).. Test: `issue552_minute_marks_never_read_60_seconds`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:378` (`fmt_ruler`) floors the minutes before rounding the seconds, and `draw_ruler` builds tick times by repeated addition, so a mark arrives as 179.9999999998 and reads "2:60".

**Fix:** compute ticks as `k * minor` from an integer `k`, and round to whole seconds before splitting. **Test:** `fmt_ruler(179.9999999998, 1.0)` is "3:00".

### - [ ] 553. Edit Original in the clip's right-click menu does nothing (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:5044` sets `pending_cmd = Some("clip.edit_original")`, which goes to `self.run(other)` (`:5581`); `run` runs command ids only with the `cmd:` prefix and has no arm for it. The Clip menu's item works.

**Fix:** use `Some("cmd:clip.edit_original")` or `exec`. **Test:** Edit Original from the context menu opens the clip's file.

### - [ ] 555. Snapping choices in the Multitrack Tools dropdown are lost at the next start (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:1532`-`:1537`: the checkboxes change `prefs.snap_*` and `marker_snap` but nothing saves the preferences (the header-edge drag at `:3697` does).

**Fix:** save the preferences when a checkbox changes. **Test:** unticking Clip ends survives a restart.

### - [ ] 557. The pitch display and spectrogram can show another file's result (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The spectrogram's key holds the file id and audio version beside the data address (the pitch display's key was made the file and version with #621); the --screenshot check is not written.. Test: By reading
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:1430` (and part of the spectrogram key, `:1144`) keys the job by `Arc::as_ptr(&data)`; after a file is closed, another file's data can land at the same address and its old result is shown, with no new analysis until an edit.

**Fix:** key by file id and an edit counter, or by the `Arc` itself. **Test:** a new file at a reused address gets its own analysis.

### - [ ] 558. Each visible grouped clip rebuilds the group numbers every frame (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_multi.rs:3154` calls `s.group_numbers()` per grouped clip, which collects, sorts and builds a map of every group entry: quadratic in the number of grouped clips, every frame (400 grouped clips: about 160,000 inserts per frame).

**Fix:** compute `group_numbers()` once before the clip loop. **Test:** none (performance).

### - [ ] 560. The Mixer's R button arms a track with no input (Low)

- **Status:** Open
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

### - [x] 563. The spectrogram and pitch jobs crash the app when no thread can be started (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The spectrogram job starts through `par::spawn`; a refusal leaves no job, so it is tried again at a later frame (the pitch job already used `Builder`).. Test: By reading (thread limits)
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/ui_wave.rs:332` and `:1441` use `std::thread::spawn`, which panics on the interface thread when the system refuses a thread (`sysinfo.rs` already uses `Builder::spawn`). Against AGENTS.md's "Never crash".

**Fix:** use `std::thread::Builder::new().spawn(..)` and try again later on an error. **Test:** none (thread limits); code review.

### - [x] 564. `count_slider` clamps with bounds from its parameters (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): Already so: `count_slider` snaps and limits with `crate::audio::fit` (checked 2026-12-12).. Test: By reading: `src/fx_ui.rs` `count_slider`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/fx_ui.rs:352`: `snapped.clamp(lo, hi)` would panic for `lo > hi`; every caller passes constants today. AGENTS.md: avoid `clamp` with bounds that can cross.

**Fix:** use `crate::audio::fit` as `snap_number` does. **Test:** none (hardening).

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

### - [x] 627. Essential Sound's Apply hangs on a file with a sample rate of 6 Hz or less (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The quietest-window search steps by `(win / 2).max(1)`; `apply_essential` is `pub(crate)` for the test.. Test: `issue627_essential_sound_finishes_on_a_very_low_rate`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/panels.rs:1215`-`:1231`: the quietest-window search uses `win = (rate * 3 / 10).max(1)` and steps `pos += win / 2`, which is 0 when `win` is 1; opening refuses only a rate of 0.

**Fix:** step by `(win / 2).max(1)`, or skip noise reduction below a sensible rate. **Test:** Apply with Reduce Noise on a 5 Hz file finishes.

### - [ ] 629. Generate Speech can add the wrong text as a file, or drop an Add (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/extras.rs:942`: while a job runs, a new request only overwrites `speech_then`, so the finishing job (the old text) is used for the newest button press; Preview stays enabled while busy. Example: Add text A, change to B and Preview while A runs: A is only previewed and nothing is added.

**Fix:** queue the new text and give each job its own action. **Test:** Add then Preview of another text adds the first and previews the second.

### - [ ] 631. Export Video with Mix freezes the window while it mixes the session (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/extras.rs:1140` (`export_mix_audio_range`) runs `session::mixdown` over the whole range on the interface thread from `dialog_commit`; other mixdowns use a worker with progress (`src/app.rs:5535`). A 40-minute session with plug-ins freezes for minutes before the save dialog.

**Fix:** render through the mix job worker, or on the video export worker. **Test:** none (timing); the mix runs on a worker.

### - [ ] 632. With Spline Curves on, a long envelope slows every frame quadratically (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/keys.rs:646`: `spline` walks all keyframes with `curves::h_at` once per visible editable keyframe; with handles on every key it never stops early (5,000 keyframes: about 25 million calls per frame).

**Fix:** compute `spline` once per envelope before the loop. **Test:** none (performance).

### - [x] 634. The Export dialog checks the output path on disk every frame (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Export dialog asks the disk whether its file exists through `export_path_exists`: once when the path changes, then at most every two seconds, not twice a frame.. Test: By reading (a network timeout)
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/dialogs.rs:924`: `path.exists()` runs twice per pass inside the form body; with the folder on an unreachable share, each repaint waits on the network and the window freezes.

**Fix:** check only when the name, folder or format changes, or on a worker. **Test:** none (a network timeout).

### - [ ] 635. Properties' clip Start, Offset and Duration ignore groups and the source length (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/panels.rs:908`: Start moves only the selected clip, leaving its group behind; Duration and Offset take any time up to `TIME_MAX`, past the end of the source (a 600 s clip silent after 5 s).

**Fix:** apply Start as a group move and limit Offset and Duration to what the source holds at the clip's speed. **Test:** a typed Start moves the whole group.

### - [ ] 636. Export Video with Mix can replace an existing video without asking (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/extras.rs:1211`: when the typed name has no video extension, `with_video_ext` adds the source's after the save dialog, whose replace question was about another name; nothing checks the new name.

**Fix:** ask before writing when the adjusted path exists. **Test:** an existing final.mp4 is not replaced without a question.

### - [x] 637. Editing a View field in Selection/View moves the playhead to the selection start (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The Selection/View write-back moves the playhead to the selection start only when the selection changed (both editors).. Test: `issue637_a_view_change_keeps_the_playhead`
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/panels.rs:1496` (and `:1503` in Multitrack) writes `cursor = sel.0` on any change in the panel, even when only the view changed.

**Fix:** set the cursor only when the selection changed. **Test:** a new View Start leaves the playhead where it was.

### - [x] 638. Typing a marker name makes one undo step per character (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): While a text field has the keyboard, the per-frame catch-ups (`session_hist_catch_up`, `marker_catch_up`) wait as for a held mouse button, so a name typed in the Markers panel or Properties is one step once the field is left.. Test: `issue638_typing_a_marker_name_is_one_undo_step` (fails with the fix undone)
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/panels.rs:820`: in Waveform, `marker_catch_up` records any marker change once no mouse button is down, so each keystroke is a step (in Multitrack the session safety net does the same); the Properties Name fields too. Each keystroke also clears Redo.

**Fix:** commit name fields on Enter or focus loss, or merge consecutive name edits. **Test:** renaming a marker is one undo step.

### - [ ] 639. The Effects menu shows fixed shortcut text (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `84fa68f5` (medium `/code-review` of part 6: app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs in full)

`src/menus.rs:315` ("Show Effects Rack", "Alt+0") and `:401` ("Auto Heal Selection", "Ctrl+U") show fixed text; elsewhere menus use `shortcuts::for_command`, so a rebound or other set shows the wrong keys.

**Fix:** use `crate::shortcuts::for_command(..)` for both. **Test:** after rebinding Auto Heal, the menu shows the new keys.

## Tests and startup (27: 3 Medium, 24 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #624
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read: `scripts/build-macos.sh`, which CI's macOS job runs, writes no `CFBundleDocumentTypes`. The open-files event handler stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### - [x] 462. The tests for items 92 and 93 pass for the wrong reason (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): Item 92's test saves a real one-track session with a real effect and changes only the effect, asserting the refusal names `FutureFx`; item 93's check takes the saved track with only its id changed (the track itself reads), asserting "ids out of range", and the largest allowed id reads.. Test: `item92_a_partly_unreadable_session_is_refused`, `item104_wild_session_numbers_open_safely_or_are_refused`
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:304`: the track JSON `{ "id": u64::MAX, "name": "T" }` lacks required Track fields, so `check_session_parts` fails on a parse error before the item 93 check (huge ids refused) runs; item 92's test (`:103`) has the same mistake, its future-effect track missing `id` and `volume_db`, and `e.contains("tracks")` matches either way. Removing the MAX_ID check (`src/app.rs:249`-`:258`) or letting unknown effects parse leaves both green.

**Fix:** build the track from a real saved session (`v["tracks"][0]`) changing only the id or the effect, and assert the exact reason. **Test:** each test fails with its check removed.

### - [ ] 622. Several tests for fixed items pass without their fix (Medium)

- **Status:** Fixed in part
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): #390's and #493's tests allow edits (`mcp_level` 3) and assert the exact reason ("usable range", "whole number"); #372's starts 24 frames before a zero-length loop's end, where the tone is not at zero, and asserts silence after it rather than a held sample. The other tests named here are not changed yet.. Test: the three tests named
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

In `src/tests_review.rs`: #372 (`:4373`, never reaches the loop end), #369 (`:4333`, the old code gives the same peaks), #390 (`:4352`) and #493 (`:4569`, refused for permission at the default `mcp_level` 1), #550 (`:4884`, sets `pending_cmd` itself instead of clicking the menu), #447 (`:4707`, never checks what is saved), #448 (`:5052`, can't tell a cached value from a new measurement), #489 (`:5134`, tests the helper, not the callbacks), #556 (`:5156`, not the app's wiring), #481 (`:5248`, the stand-in has no instance), #528 (`:5145`, no audio run). #551's test covers only Copy To New, not Save Selection As; #401/#402's leaves out clip pans and a loud clip; #526 has no test. These items can't be verified as REVIEW.md defines it.

**Fix:** make each test reach the code it fixes (see each item's Test line), so it fails with the fix undone. **Test:** each test fails with its fix undone.

### - [ ] 338. A save test failed once in a parallel run (Low)

- **Status:** Open
- **Found:** 2026-12-08, branch `review/verify-older` (a `rebuild_check` run, which runs `cargo test` with several threads)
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

### - [ ] 361. Two FFmpeg tests fail on a fresh Windows clone (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/tests.rs:1993` and `src/tests_app.rs:2031` now `expect` the bundled FFmpeg on Windows (chosen in #173's fix so the tests can't pass without running), but `vendor/ffmpeg/bin` is in .gitignore and only the Windows CI build downloads it, so `cargo test` fails on a developer's fresh clone with nothing wrong in the code.

**Fix:** skip with a message when FFmpeg is missing outside CI (e.g. expect it only when `CI` is set), or fetch it in the test setup. **Test:** a run without vendor/ffmpeg/bin passes locally and still fails in CI.

### - [ ] 434. On Windows `audiocraft --bench` prints nothing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/main.rs:120`: `--bench` is missing from `CONSOLE_OPTIONS`, so `attach_console_for_output` never attaches the console, and the results (`:294`) and any error (`:296`) go nowhere; a failure exits with code 2 and no message.

**Fix:** add "--bench" to `CONSOLE_OPTIONS`. **Test:** `CONSOLE_OPTIONS` holds every option that prints.

### - [ ] 435. `--bench` takes the next option as its output name (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/main.rs:292`: `check_args` (`:195`) treats a following word starting with `--` as another option, but `main` always takes the next word: `audiocraft --bench --demo` writes `--demo.md` and `--demo.tsv` into the current folder.

**Fix:** in `main`, take the next word only when it exists and doesn't start with "--", as `check_args` does. **Test:** the parse of `--bench --demo` gives no output name.

### - [ ] 440. Two relink race tests can pass without the race happening (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/tests_rules.rs:828` (`an_older_import_never_overwrites_a_newer_relink`) and `:867` (`relink_belongs_to_its_session`) wait a fixed 50 frames of 5 ms and then check; on a loaded machine the stale import finishes later, so a regression where it overwrites the relink would not be caught.

**Fix:** wait until the stale import has finished before asserting. **Test:** the tests fail with the guard removed, also under load.

### - [ ] 441. `item34_effect_settings_from_outside_are_safe` can't fail if its JSON stops parsing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/tests_review.rs:242`: both checks sit inside `if let Ok(e) = serde_json::from_value::<Effect>(...)`, so a renamed field or variant skips them silently and items 34 and 122 are no longer tested.

**Fix:** `.expect` the parse and keep the assertions unconditional. **Test:** renaming the field makes the test fail.

### - [ ] 442. `item197_a_relative_decoder_path_is_refused` leaves the working folder changed on a panic (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`src/tests_review.rs:2382`: the test changes the process's current folder and restores it only at the end; a panic in between leaves later tests in the same run resolving relative paths against the temporary folder.

**Fix:** restore the folder in a drop guard, as `EnvGuard` does for variables. **Test:** none (test hygiene).

### - [ ] 463. The reverb settings check can't fail if its JSON stops parsing (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:926` (items 184, 185, 243): the assertions sit inside `if let Ok(e) = serde_json::from_value::<Effect>(wild)`, the mistake of #441 at a place it doesn't name; renaming the Reverb variant or `damping` skips them.

**Fix:** `.expect` the parse and keep the assertions unconditional. **Test:** renaming the field fails the test.

### - [ ] 464. Many tests still wait a fixed number of frames instead of WAIT_DEADLINE (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

Item 170 (fixed) left these: imports waited 200 frames with no sleep (`src/tests_app.rs:284`, `:336`, `:442`, `:473`, `:590`), relink searches 200 x 5 ms (`:3423`, `:3433`), background save 3000 x 2 ms (`:3150`), export 2000 x 2 ms (`:3188`, `:3210`), MCP holds 400 x 5 ms (`:5089`, `:5100`, `:5162`, `:5181`, `:5304`, `:9081`). On a loaded machine an import takes longer than 200 fast frames and the test fails at random.

**Fix:** use `wait_for` or a loop timed by `WAIT_DEADLINE` wherever a worker is awaited. **Test:** none (test hygiene); a slowed import still passes.

### - [ ] 465. The "request while Preferences is open" check passes when the Allow button never appears (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_app.rs:4650`: `if let Some(r) = find_named(..)` skips the press, and only `seen.is_empty()` is asserted, so the confirm window not drawing over Preferences goes unnoticed; the hover loop at `:4599` is the same.

**Fix:** `.expect` the button and assert `allow_all` or the pending state afterwards. **Test:** hiding the confirm window fails the test.

### - [ ] 466. Test folders named only by process id are still left behind on a failure (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

Item 172 (fixed) is only partly done: `tests_rules::temp` (`src/tests_rules.rs:11`), `tests_review::temp` (`:9`) and dozens of folders in tests.rs and tests_app.rs (e.g. `src/tests.rs:537`, `:2200`; `src/tests_app.rs:260`, `:3128`, `:5665`) are removed only by a line at the end, and `sweep_old_test_folders` (`src/prefs.rs:644`) doesn't know prefixes such as `ac-rules-`, `ac_save_bg_`, `audiocraft-item98-`, `ac-sesx-`: every failing run leaves its folder in %TEMP%.

**Fix:** use `tests::TestDir` there, or add the prefixes to the sweep. **Test:** a panicking test leaves no folder.

### - [ ] 467. EnvGuard is unsafe in the parallel runs the project itself makes (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_app.rs:626`: `EnvGuard` relies on one thread ("SAFETY: the tests run on one thread"), but rebuild_check runs `cargo test` with several (see #338); `PATH=""` from `dropping_a_video_without_decoder_is_refused_cleanly` is then seen by tests starting processes, and `set_var` beside `var_os` in other threads is undefined behaviour.

**Fix:** hold a global Mutex for the guard's lifetime and take it in tests that read PATH or start processes, or run such tests serially. **Test:** none (test hygiene).

### - [ ] 468. item129 leaves VST3 host state changed and depends on test order (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:3455` (`item129_first_vst3_use_scans_nothing`): `set_search_paths` stays pointing at a deleted TestDir, the remembered stand-in stays findable, a panic before `register_folders(&[])` leaves user folders set, and its `!is_scanned()` and `scan_count() == before + 1` depend on no earlier test having scanned.

**Fix:** save and restore search paths, user folders and remembered descriptors in a drop guard; compare scan counts only from this test's work. **Test:** none (test hygiene).

### - [ ] 469. item303's lock test has about 20 ms of margin (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:1815` (`item303_a_short_hold_still_renders_the_block`): the other thread holds the lock 50 ms plus scheduling delay while `lock_within` gives up at `block_wait` (asserted only >= 70 ms); a holder woken late on a busy runner fails it without a bug.

**Fix:** hold a small fraction of the limit (e.g. a quarter), or check the lock is had once the holder releases. **Test:** none (test timing).

### - [ ] 470. p2_write_guards_find_a_file_another_program_replaced can pass without a kept identity (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_rules.rs:270`: when `refresh_disk_identity` keeps nothing, `kept` is None and `assert_ne!(file_id(&p), kept)` passes trivially, so item 289's replaced-file case goes untested.

**Fix:** `.expect` the kept identity before the rename. **Test:** a `refresh_disk_identity` that stores nothing fails the test.

### - [ ] 471. item107's test never runs Save Selection As (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:175` (`item107_save_selection_never_writes_over_an_open_file`) only calls `file_at`, already covered by `p2_finds_the_open_file_by_identity`; removing the check from Save Selection As leaves it green.

**Fix:** drive `save_selection_as` through the save-path hook with the open file's path and assert the refusal and the file unchanged. **Test:** removing the check fails the test.

### - [ ] 472. EnvGuard restores a key listed twice to the test's value (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_app.rs:630`-`:636`: `drop` restores in the order the keys were set; with one key twice, the first override is written back last and stays for every later test.

**Fix:** restore in reverse order, or ignore repeated keys in `set`. **Test:** a guard setting PATH twice restores the original.

### - [ ] 473. item104's test claims to check negative-length clips but doesn't (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `079d406a` (medium `/code-review` of part 7's tests.rs, tests_app.rs, tests_rules.rs and tests_review.rs)

`src/tests_review.rs:290`-`:296`: `let mut c = Session::new(..); let _ = &mut c;` is never used, and under "a clip of negative length is left out by the load" the test checks a track height; `sanitize_loaded` could stop dropping such clips (item 143) unnoticed.

**Fix:** add a negative-length clip and assert the load drops it, or remove the claim and the dead lines. **Test:** a `sanitize_loaded` that keeps the clip fails the test.

### - [ ] 480. The clip header test can pass with nothing drawn when zoomed out, and the effect window test prints a debug line (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/tests_review.rs:4225` (`clip_header_texts_never_overlap`, 0.29.1): at views (0, 60) and (0, 400) it only checks that the texts it found don't overlap, so a header that draws nothing passes; the positive checks run only for the narrowest view and depend on the demo's first clip. `effect_windows_have_no_overlapping_text` (`:4194`) leaves a `println!("OVERLAPS ...")` in.

**Fix:** assert the name (whole or cut) is drawn in every view, working out what fits from the clip's width on screen; remove the println. **Test:** a header that draws no name when zoomed out fails the test.

### - [ ] 576. `--batch ... --out song.flac` writes a WAV file under that name (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`src/main.rs:408` with `commands::run_batch` (`src/commands.rs:2543`): the output is always `audio::save_wav`, whatever --out's extension, and the run reports success; FLAC or MP3 players refuse the file.

**Fix:** refuse an --out that isn't .wav (or export in the named format), and say so in --help. **Test:** `--batch in.wav --do .. --out x.flac` fails with a message.

### - [ ] 585. The installer test claiming list lines can't reach outside the folder never checks it (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:700` (`uninstalling_removes_only_what_was_installed`) lists `../outside.txt` but never creates it or checks it afterwards; it also uses a temp folder named only by process id (item 466).

**Fix:** create the sibling `outside.txt` first and assert it still exists. **Test:** an `inside()` that lets `..` through fails the test.

### - [ ] 623. New tests wait a fixed 10 s, drain a global queue and leave changed shortcuts behind (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/tests_review.rs:5229` (#352) waits `Duration::from_secs(10)` with 2 ms sleeps instead of `WAIT_DEADLINE`, and drains the process-wide `dsp::take_built` queue, dropping other chains' answers (unsafe in parallel runs, #467). `:4386` (#343) sets a live key and saves set 'Mine' to the test preferences with no drop guard, so a failed assertion leaves them for later tests. The #353 test's comment (`:4921`) says the relink is an undo step though it checks that none is added.

**Fix:** use `WAIT_DEADLINE` and take only this chain's answers; restore keys and preferences in a Drop guard; fix the comment. **Test:** none (test hygiene).

### - [ ] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 640. #487's test fails when run on its own (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-10, branch `review/verify-older` (not committed yet): In 0.29.9 the test was changed to compare each pre-roll block with the same pre-roll without a direct output (the pitch effect's own warm-up allocations are the same in both), so it no longer depends on what earlier tests warmed up.. Test: `issue487_preroll_with_direct_outputs_allocates_nothing` run on its own passes
- **Found:** 2026-12-09, commit `84fa68f5` (verifying the 0.29.3-0.29.8 fixes)

`tests_review::issue487_preroll_with_direct_outputs_allocates_nothing` fails every time run alone at `84fa68f5` ("the second pre-roll block allocated 1 times", `src/tests_review.rs:5187`) and passes in the full suite, where earlier tests have already made that allocation. Either the #487 fix leaves one first-use allocation on the audio thread, or the test measures something earlier tests warm up.

**Fix:** find the allocation (count with a backtrace in the test) and remove it from pre-roll, or warm it up in the test before measuring and say why. **Test:** the test passes run alone.

## Build and release (18: 7 Medium, 11 Low)

### - [x] 569. Uninstalling leaves uninstall.exe and the folder behind if the closing message stays open over 2 s (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `uninstall` no longer starts the finishing shell; `main` calls `finish_uninstall` only after the closing message is answered (or at once with --quiet), so the shell's wait starts as the uninstaller closes.. Test: By reading (a Windows process race): the spawn now follows the message box in `main`
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:458` (`finish_line`): the finishing shell waits a fixed `ping -n 3` (about 2 s) before `del uninstall.exe` and `rmdir`, but `main` (`:584`-`:588`) shows "AudioCraft was removed." after `uninstall` started that shell and blocks until OK. Reading it for 5 s leaves uninstall.exe and the folder for good.

**Fix:** let the shell wait until the uninstaller's process has ended (pass its PID), or show the message before starting the shell. **Test:** none (a Windows process race); code review.

### - [x] 570. Every build reruns the build script, even with nothing changed (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `build.rs` emits `rerun-if-changed` only for the ffmpeg files that exist, plus the `vendor/ffmpeg/bin` folder (or `vendor/ffmpeg`) so an added binary still reruns it, and `build.rs` itself.. Test: checked 2026-12-11: a second `cargo build -v` reports `Fresh audiocraft`
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`build.rs:68`-`:77` emits `rerun-if-changed` for both `vendor/ffmpeg/bin/ffmpeg.exe` and `vendor/ffmpeg/bin/ffmpeg`; one never exists, and Cargo treats a missing file as changed. Checked 2026-12-09: a second `cargo build -v` with no edits prints "Dirty audiocraft: the file `vendor/ffmpeg/bin/ffmpeg` is missing" and runs the build script again (which reads the 138 MB ffmpeg.exe in `same_file_content`).

**Fix:** emit `rerun-if-changed` only for files that exist, or watch the `vendor/ffmpeg/bin` folder. **Test:** a second `cargo build -v` reports audiocraft Fresh.

### - [x] 571. Install fails when a path has a typographic apostrophe (O’Brien) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `ps_quote` doubles U+2018-U+201B as well as `'`, as PowerShell reads each doubled quote back as one.. Test: `issue571_typographic_quotes_stay_inside_the_literal` (installer)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:80` (`ps_quote`) doubles only ASCII `'`, but PowerShell also takes U+2018-U+201B as single quotes, so the literal ends early; the Start menu shortcut script fails and `install` returns the error (`:343`) with the files already written. `pick_folder` (`:215`) quotes the same way.

**Fix:** also double U+2018-U+201B, or pass paths to PowerShell as environment variables. **Test:** `ps_quote("O’Brien")` gives a literal PowerShell reads back unchanged.

### - [x] 572. With OneDrive backing up the Desktop, the desktop shortcut is never seen (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `desktop_link` and `start_menu_link` ask Windows for the folders (`SHGetKnownFolderPath` with FOLDERID_Desktop and FOLDERID_Programs; the old environment paths only if that fails), so a OneDrive Desktop is used for the shortcut, the update check and uninstall.. Test: `issue572_the_desktop_is_the_folder_windows_names` (installer; the folder Windows names, not a OneDrive setup)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:76`-`:78` (`desktop_link`) uses `%USERPROFILE%\Desktop`, but with OneDrive folder backup (usual on Windows 11) the desktop is `%USERPROFILE%\OneDrive\Desktop`; the shortcut goes to a hidden local folder, updates check that folder (`:625`) and uninstall deletes it there. The Start menu folder has the same problem in principle.

**Fix:** ask Windows for the folder (`SHGetKnownFolderPath(FOLDERID_Desktop)`, or `[Environment]::GetFolderPath('Desktop')` in the script), and likewise for the Start menu. **Test:** none (a Windows setup); code review.

### - [x] 573. Choosing another folder installs AudioCraft's files loose into it, replacing and later deleting files there (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): After No, the picked folder goes through `install_folder_in`: an `AudioCraft` folder inside it unless it is empty, already named AudioCraft or holds an audiocraft.exe.. Test: `issue573_a_picked_folder_keeps_its_own_files` (installer)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:609`-`:612`: after No, the picked folder itself becomes the install folder, so its own README.md, LICENSE, CHANGELOG.md, docs and licenses are overwritten, and uninstall deletes them (they are on the installed list); `size_of(dir)` (`:350`) walks the whole folder, the whole drive if D:\ was picked.

**Fix:** add an `AudioCraft` subfolder unless the picked folder is empty or already named so. **Test:** installing into a folder with another README.md leaves it untouched.

### - [x] 574. With non-ASCII letters in the install path, an update isn't recognised (to confirm) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): On Windows `installed` reads InstallLocation and DisplayVersion with `RegGetValueW` (`reg_text`, UTF-16) instead of decoding `reg query` output.. Test: By reading; not confirmed on a profile with non-ASCII letters
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:158` (`installed`) reads `reg query` output with `from_utf8_lossy`, while reg.exe writes to a pipe in the console code page; `InstallLocation` comes back garbled and `is_file()` fails, so the installer asks the first-install question, brings back a deleted desktop shortcut, and installs a --dir copy into the default folder as a second copy. To confirm on a profile such as C:\Users\José.

**Fix:** read the value with the registry API (`RegGetValueW`), or decode with the OEM code page. **Test:** on a profile with non-ASCII letters, an update is offered as an update.

### - [x] 575. Uninstalling while AudioCraft runs says it was removed but leaves a broken copy (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-11, branch `fix/deps-serde` (not committed yet): `uninstall` first runs `closed_for_uninstall` (the `in_use` check) and removes nothing while AudioCraft runs; `main` asks to close it first; `remove_installed` returns the listed files that stayed, and `main` names them instead of saying it was removed.. Test: `issue575_a_running_audiocraft_stops_the_uninstall` (installer)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:371`-`:380` (`uninstall`) never checks `in_use`, and `remove_installed` ignores failed `remove_file`s: audiocraft.exe (locked) stays while ffmpeg.exe, the licences, the shortcuts and the Settings entry go, and the message says "AudioCraft was removed." with nothing left to retry from.

**Fix:** run the same `in_use` check and close-it prompt as install before removing anything, and report files that couldn't be removed. **Test:** uninstall with a locked audiocraft.exe stops before removing anything.

### - [ ] 436. A cross build puts the build machine's FFmpeg beside the program (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`build.rs:91` chooses `ffmpeg.exe` or `ffmpeg` with `cfg!(windows)`, which in a build script describes the machine doing the build: `scripts/build-linux-cross.py` on Windows copies `ffmpeg.exe` into the Linux release folder.

**Fix:** choose the name from `CARGO_CFG_TARGET_OS`, as `icons()` does (`:41`). **Test:** none (build script); a cross build's folder holds `ffmpeg`.

### - [x] 437. The installer opens AudioCraft on a relative file path that no longer points anywhere (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The file handed to AudioCraft is made absolute (`absolute_arg`) before AudioCraft starts in its own folder.. Test: `issue437_a_relative_file_is_made_absolute` (installer)
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:566`-`:570` (and `:629` after a fresh install): `is_file()` checks the path against the caller's folder, then AudioCraft starts with `.current_dir(&dir)` (the install folder), so `setup.exe song.wav` in C:\Music opens a missing file.

**Fix:** make the path absolute before passing it on. **Test:** the argument passed is absolute.

### - [x] 438. Uninstalling one copy removes another copy's Settings > Apps entry (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `uninstall` deletes the Settings entry only when its InstallLocation names the folder (`owns_entry`, read with `registered_dir`); a --dir install beside a registered copy writes no entry and no shortcuts (`install(.., own_entry)`) and says which copy keeps them.. Test: `issue438_uninstall_touches_only_its_own_copy` (installer)
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:375` (`uninstall`) deletes the single `UNINSTALL_KEY` without checking that its InstallLocation is the folder being removed; a copy installed with `--dir` also overwrote the first copy's entry (`:351`-`:362`). Uninstalling D:\Portable removes the only entry, and the default copy can no longer be uninstalled from Settings.

**Fix:** delete the key only when its InstallLocation is `dir`; warn (or keep both) when installing to another folder while one is installed. **Test:** uninstall of a folder that isn't the registered one leaves the key.

### - [x] 439. Uninstall removes nothing when audiocraft.exe is already gone, and says it did (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `uninstall` decides from `is_installed_copy` (audiocraft.exe or the installed-files list), so the listed files, uninstall.exe and the folder still go when the program itself is gone; an uninstall without --dir finds its folder the same way.. Test: `issue438_uninstall_touches_only_its_own_copy` (installer)
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:376`: the early `return Ok(())` skips `remove_installed` and the cleanup of uninstall.exe and the folder, and the caller shows "AudioCraft was removed." With audiocraft.exe quarantined by an antivirus, the shortcuts and entry go but ffmpeg.exe, the licences, uninstall.exe and the folder stay.

**Fix:** decide from the installed-files list or uninstall.exe, and still remove the listed files. **Test:** uninstall of a folder without audiocraft.exe removes the listed files.

### - [ ] 444. The packaging check doesn't look at the Python build scripts (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`scripts/check-build-files.py:193` scans only `scripts/*.sh`; `build-windows-installer.py` and `build-linux-cross.py` read `docs/COMMANDS.md`, `packaging/linux/*.sh` and `vendor/ffmpeg`, so a folder only they need is never flagged (AGENTS.md: such folders go into build-files.txt).

**Fix:** include `scripts/*.py` in the scan. **Test:** a folder read only by a .py script and missing from build-files.txt makes the check fail.

### - [ ] 577. check-case.py can't find a case mismatch on Windows (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`scripts/check-case.py:22` (`exact`) calls `p.resolve()` first, which on Windows returns the on-disk case (`SRC/MAIN.RS` resolves to `src\main.rs`), so every existing path matches; the `mod` and `#[path]` checks go through it too, and CI doesn't run the script. A wrong-case include passes here and breaks the Linux build.

**Fix:** compare against `os.listdir` from the unresolved absolute path, and run the script in the Linux CI job. **Test:** a path written in the wrong case is reported on Windows.

### - [x] 580. Uninstalling a --dir copy deletes the default copy's shortcuts (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): A shortcut is removed only when its target (read with `shortcut_target`) is inside the folder, or its target can't be read and the folder is the registered copy (`removes_shortcut`).. Test: `issue438_uninstall_touches_only_its_own_copy` (installer)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:372`-`:374`: `uninstall` removes the Start menu and desktop shortcuts without checking their target; the shortcut side of item 438.

**Fix:** delete a shortcut only when its target is inside `dir`. **Test:** uninstalling a second copy leaves the default copy's shortcuts.

### - [x] 581. A failed Start menu shortcut leaves an installed copy with no Settings entry (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): A Start menu or desktop shortcut that can't be made is a warning shown after the install; the Settings entry is written regardless.. Test: By reading (the registry is not touched by tests): `install` returns the warnings
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:342`-`:344`: `make_shortcut(..)?` stops the install after every file is written and reports "could not be installed"; the copy has no Settings > Apps entry and no uninstall route, and running setup again asks the first-install question.

**Fix:** treat a failed shortcut as a warning (as for the desktop one) and register the uninstall entry regardless. **Test:** with the shortcut failing, the uninstall entry is still written.

### - [ ] 582. check-build-files.py checks only the first part of each path the code reads (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`scripts/check-build-files.py:92`-`:94` keep `split("/")[0]`, and `is_listed` accepts any entry under that name, so `tests/midi` read by a test passes because `tests/fixtures/` is listed; the `!` exclusions are ignored too.

**Fix:** keep the full relative path and check it against entries and exclusions. **Test:** a read of an unlisted `tests/midi` folder is reported.

### - [x] 586. A --dir folder name with %…% is expanded by cmd in the uninstall line (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The finishing step runs in PowerShell (`finish_script`): it waits for the uninstaller's process (`Wait-Process -Id`), and the paths are `ps_quote` literals, so `%TEMP%` in a folder name stays as written; the folder goes only when empty.. Test: `issue586_the_finishing_step_takes_the_folder_literally` (installer)
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`installer/src/main.rs:458` (`finish_line`) quotes the folder in double quotes, but cmd expands `%NAME%` inside quotes, so a folder like `D:\%TEMP%Apps\AudioCraft` is never removed.

**Fix:** double each `%` (or refuse names with `%`). **Test:** `finish_line` of a folder with %TEMP% keeps the name literally.

### - [ ] 588. compare-bench.py crashes on `--names` with fewer than two names (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`scripts/compare-bench.py:32` unpacks `args[i + 1:i + 3]` into two names without a length check: `--names Windows` ends in a ValueError traceback.

**Fix:** check for two names and print the usage otherwise. **Test:** none (a developer script).

## CI (7: 2 Medium, 5 Low)

### - [x] 433. A push while a release publishes can leave that release missing downloads for good (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The workflow-wide `concurrency` is gone: each build and test job (and matrix leg) has its own group per branch with `cancel-in-progress: true`, while the FFmpeg mirror and the release jobs have groups with `cancel-in-progress: false`; a release found missing downloads is filled in from the same commit's builds only (another commit's fail the job with the list).. Test: By reading (CI): `.github/workflows/build.yml`; the release step passes `bash -n`
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`.github/workflows/build.yml:8`: the workflow-wide `concurrency: build` with `cancel-in-progress: true` also cancels the `release` job partway through `gh release create v$V out/*`; the next run finds v$V and exits as "already released" (`:222`). Two pushes close together can leave a release with the macOS images but without the Windows installer and the AppImage.

**Fix:** give the release job its own concurrency group with `cancel-in-progress: false`, or check every expected file is attached before treating the version as released. **Test:** none (CI); a read of the workflow.

### - [x] 578. Running the Build workflow by hand on any branch publishes a release (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): The release job's `if` adds `github.ref == 'refs/heads/main'`.. Test: By reading (CI): `.github/workflows/build.yml`
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/workflows/build.yml:6` allows `workflow_dispatch` from any branch and the `release` job (`:194`-`:200`) doesn't check the ref: it creates v<version> at that branch's commit, and since a released version is never published again, main's build of that version is skipped for good.

**Fix:** add `github.ref == 'refs/heads/main'` to the release job's `if`. **Test:** none (CI); a manual run on a branch makes no release.

### - [ ] 445. The fix-list issue can link to an ISSUES file that main doesn't have (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`.github/review-report.py:106` takes the name from the branch's checkout (`ISSUES(N).md`) but links to `blob/main/`; a branch whose count differs gives a 404 until it is merged.

**Fix:** link to `blob/$GITHUB_SHA/` instead of main. **Test:** the link uses the commit.

### - [ ] 579. Every branch deletion shows a failed Review run (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/workflows/review.yml:71`: on a `delete` event `review` is skipped, but `publish-report` runs (`!cancelled()`) and fails downloading the missing `review-report` artifact.

**Fix:** use `if: ${{ !cancelled() && github.event_name != 'delete' }}`. **Test:** none (CI).

### - [ ] 583. The cut fix list points to an artifact that holds the same cut list (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/review-report.py:141`: "full list in the run's review-report artifact", but the artifact is the same cut `review-report.md`; later lint kinds still add their `### code` headings after the cut (`:129`), leaving empty sections.

**Fix:** write the full list to a second file uploaded as the artifact, and add a heading only when an item under it fits. **Test:** none (CI).

### - [ ] 584. A clippy run stopped by an error in vendor/ is reported as run with 0 errors (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/review-report.py:54`-`:70`: the vendor error is filtered out but still counts in `messages`, so `ran` is true and the job passes.

**Fix:** report "clippy did not finish" when the build failed and none of the errors are in the project's own code. **Test:** none (CI).

### - [ ] 589. The test suite runs only on Linux in CI, while most users install the Windows build (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`.github/workflows/build.yml:174`: a release is published once the Linux tests pass; Windows-only code (`cfg(windows)` paths, the installer's quoting) is never tested in CI.

**Fix:** add a windows-latest `cargo test --offline --locked -- --test-threads=1` that the release needs. **Test:** none (CI).

## Code quality (12: 12 Low)

### - [ ] 333. The snap-target panel is an egui popup (kept on purpose) (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Kept on purpose, could go later: the tool buttons beside it must answer while it is open, and a craft menu takes the click that closes it.

### - [ ] 334. egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) (Low)

- **Status:** Open
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Kept on purpose, could go later: their chrome is AudioCraft's craft header and frame (`cw::window_header`, `cw::window_frame`); the window itself is still egui's.

### - [ ] 348. `text_field`'s doc comment now sits on `decoder_choice` (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/prefs_ui.rs:231`-`:235` (#336's fix): `decoder_choice` and `decoder_pick` were put between `text_field`'s doc comment and `text_field`, so `decoder_choice` starts "A craft text field over a preference..." and `text_field` has no doc.

**Fix:** move the two new functions above `text_field`'s doc comment. **Test:** none (a comment).

### - [ ] 357. Doc comments sit on the wrong items in audio.rs and mcp.rs (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `daa8dfc6` (medium `/code-review` of the fifth fix batch, 0.23.13-0.25.3)

`src/engine.rs:172`: "Set the file effects rack..." heads `live_chain`, not `set_rack`; `:1049`-`:1051`: `widest`'s doc runs into `out_total`'s, leaving `widest` without one; `:399`-`:401` repeat "(REVIEW item 46)" (added by part 1's review, 2026-12-08). `src/session.rs:2100`: "Clear every track, clip and master effect's held sound" heads `ChainCache::leads`, not `flush` (`:2241`), and `src/dsp.rs:5004`: "The processor running the `nth` enabled slot" heads `adopt_slot`, not `proc_for` (`:5024`) (added by part 1's second pass, 2026-12-09). `src/mcp.rs:2334`: "The (track, clip) indices of a clip tool's arguments." heads `route_out`, not `clip_ref` (`:2722`) (part 3's second pass, 2026-12-09). `src/audio.rs:754`: "Insert a Broadcast Wave `bext` chunk into WAV bytes" now documents `MARKERS_KEY`, and `add_bext` has none. `src/mcp.rs:2288`: "Whether a message ... holds an edit" now heads `enum Held`, not `is_edit` (`:2307`).

**Fix:** move each comment back above its function. **Test:** none (comments).

### - [ ] 366. Test helpers' doc comments still say 5 s (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)

`src/tests_app.rs:3471` (`wait_relinks`) and `src/tests_rules.rs:352` (`wait_clear_missing`) say "at most 5 s" but wait `WAIT_DEADLINE` (60 s); `wait_for` (`src/tests_app.rs:8898`) has its old doc line left above the new one. One failing wait now takes half of AGENTS.md's 120 s limit.

**Fix:** fix the comments; consider a shorter deadline. **Test:** none (comments).

### - [ ] 443. build-macos.sh names a workflow that doesn't exist (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `982dad71` (medium `/code-review` of part 7, tests, build and startup)

`scripts/build-macos.sh:4` says `.github/workflows/build-macos.yml` runs it; the macOS jobs are in `.github/workflows/build.yml`.

**Fix:** name build.yml in the comment. **Test:** none (a comment).

### - [ ] 479. Every clip header with a long name lays its name out several times each frame (Low)

- **Status:** Open
- **Found:** 2026-12-08, uncommitted 0.29.1 changes on `review/verify-older` (medium `/code-review` of the working tree)

`src/ui_multi.rs:842` (`fit_end`, 0.29.1) searches by halving and builds a String and a galley at each step, for every visible clip whose name doesn't fit, on every repaint (about log2(length)+2 layouts per clip). egui caches galleys, so the cost is hashing and allocation, but a zoomed-out session with hundreds of clips pays it each frame (REVIEW.md part 6: slow work every frame).

**Fix:** remember the shortened name per clip keyed by (name, width rounded) in `ui.data`. **Test:** none (performance).

### - [ ] 566. `--bench` output names lose a dotted part, and the docs promise a mixdown row (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/bench.rs:372`: `out.with_extension("md")` replaces what looks like an extension, so `results-0.29.2` writes `results-0.29.md`/`.tsv` and the next version overwrites them; the module docs promise a mixdown row that is never measured.

**Fix:** append `.md` and `.tsv` to the name as given; add the row or drop it from the docs. **Test:** none (a developer tool).

### - [x] 567. `icon::png(0)` panics (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-12, branch `fix/deps-serde` (not committed yet): `icon::png` makes a size of 0 one pixel.. Test: `issue567_an_icon_of_size_0_does_not_panic`
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/icon.rs:103`: `px.chunks(0)` panics for size 0 (only constant sizes reach it today).

**Fix:** return early or treat 0 as 1. **Test:** none (hardening).

### - [ ] 568. The Lucide SVG reader misreads exponents and compact arc flags (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `a2309805` (medium `/code-review` of part 6, second pass)

`src/lucide.rs:419`: "1e-3" is split into 1 and -3, and "a2 2 0 01-2 2" reads the flags "01" as one number; the current icons avoid both, and the test only checks that a path parses.

**Fix:** read exponents in the number scanner and arc flags as single digits. **Test:** "M3 3a2 2 0 01-2 2" parses to the expected arc.

### - [ ] 587. main.rs: a doc comment on the wrong item, a stray allow, and --help missing options (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `38fae3df` (medium `/code-review` of part 7's non-test code, second pass)

`src/main.rs:507`: "The window and taskbar icon…" sits above `mod linux_libs`, not `fn app_icon`; `#[allow(unused_mut)]` at `:464` is on a `let` without `mut`; `--help` (`:97`) leaves out `--probe-plugin`, `--workspace`, `--pitch` and `--selshot`, which `check_args` accepts.

**Fix:** move the comment, drop the allow, list the options. **Test:** none (docs).

### - [ ] 598. The `Snapshot` doc comment doesn't mention the session identity (Low)

- **Status:** Open
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)

`src/mcp.rs:684`: the comment lists position, length, step name and markers, not the `uid` added by #394, which now decides the 'another session was opened' report.

**Fix:** name the uid and why it is there. **Test:** none (a comment).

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
