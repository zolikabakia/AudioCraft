# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2027-01-01: 119 open issues** (0 High, 65 Medium, 54 Low; 11 open, 13 fixed in part, 95 fixed and not verified yet).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 667 | Audio engine | Low | Waveform overviews take 1.5 times the memory: the mean square is kept but never read | Open | 2026-12-14 |  |
| 380 | Security and network | Low | A local program can block every hand-over by holding the four connections | Open | 2026-12-08 |  |
| 893 | MCP | Medium | A script over the edit or print limit can still be applied when pcall catches the error | Open | 2026-12-30 |  |
| 970 | MCP | Medium | An assistant's edit can hit the wrong track when a late file lands | Fixed | 2026-12-31 | 2026-12-31 |
| 980 | MCP | Medium | An assistant's edit can hit the wrong track when a file fails and its track is removed | Fixed | 2026-12-31 | 2026-12-31 |
| 985 | MCP | Low | An assistant's held clip edit is refused although its clip did not move | Fixed | 2026-12-31 | 2026-12-31 |
| 986 | MCP | Low | Held edits that name no track are refused when the person reorders tracks | Fixed | 2026-12-31 | 2026-12-31 |
| 988 | MCP | Medium | An assistant that redraws an automation lane can have its values cut to a smaller range | Fixed | 2026-12-31 | 2026-12-31 |
| 990 | MCP | Medium | An assistant's held edit can run in another session when the person switches meanwhile | Fixed | 2026-12-31 | 2026-12-31 |
| 996 | MCP | Medium | An allowed or held Apply Effects Rack can process a different file | Fixed | 2026-12-31 | 2026-12-31 |
| 997 | MCP | Medium | Session commands sent from the Waveform editor are refused needlessly or run in another session | Fixed | 2026-12-31 | 2026-12-31 |
| 1007 | MCP | Medium | An allowed or held Play Selected File can play a different file, or be refused needlessly | Fixed | 2026-12-31 | 2026-12-31 |
| 1008 | MCP | Medium | An allowed or held Repeat Last Command can edit a different file from the Multitrack editor | Fixed | 2026-12-31 | 2027-01-01 |
| 1018 | MCP | Medium | In a batch, the Allow window can name another command for Repeat Last Command than the one that runs | Fixed | 2027-01-01 | 2027-01-01 |
| 1019 | MCP | Medium | An assistant's Repeat Last Command is refused after the person allowed its own earlier edit | Fixed | 2027-01-01 | 2027-01-01 |
| 1022 | MCP | Medium | With Allow all, a waiting edit can change another clip, track or effect than it was sent for | Fixed | 2027-01-01 | 2027-01-01 |
| 1023 | MCP | Medium | The person's own change can turn a waiting set_curve into an edit of another keyframe | Fixed | 2027-01-01 | 2027-01-01 |
| 1031 | MCP | Medium | An assistant that rewrites an envelope and then curves one of its keyframes is refused | Fixed | 2027-01-01 | 2027-01-01 |
| 1032 | MCP | Medium | A batch or a round with many set_curve calls can freeze the window | Fixed | 2027-01-01 | 2027-01-01 |
| 1034 | MCP | Medium | A waiting edit for an effect that is not in the rack yet can write on the person's own effect | Fixed | 2027-01-01 | 2027-01-01 |
| 1035 | MCP | Medium | A waiting set_automation that names a setting by its label can land on another effect of the same name | Fixed | 2027-01-01 | 2027-01-01 |
| 1036 | MCP | Medium | After the person denies an assistant's add_track, a waiting edit meant for it can change another track | Fixed | 2027-01-01 | 2027-01-01 |
| 1037 | MCP | Low | An edit sent after one that opens a new file is refused, though the person allowed both | Fixed | 2027-01-01 | 2027-01-01 |
| 1043 | MCP | Low | A script that sets the playhead or the selection to where it was at the start does not move it back | Open | 2027-01-01 |  |
| 1044 | MCP | Low | The Allow window does not show the name write_script gives the script | Open | 2027-01-01 |  |
| 680 | Files: open, import, export | Low | ARM64 Linux is offered the amd64 FFmpeg build | Fixed in part | 2026-12-14 | 2026-12-16 |
| 881 | Files: open, import, export | Low | Finder opens: the dedupe compares path text; the CI open-files step can never fail | Fixed in part | 2026-12-24 | 2026-12-24 |
| 363 | Effects and plug-ins | Low | Space in a JUCE plug-in's own text box still starts playback | Fixed in part | 2026-12-08 | 2026-12-24 |
| 921 | Effects and plug-ins | Medium | Several effect knobs go past what craft plays | Fixed in part | 2026-12-30 | 2026-12-30 |
| 965 | Effects and plug-ins | Medium | A seek while a track worker is late can play the new place through the effects from before an edit | Fixed | 2026-12-31 | 2026-12-31 |
| 966 | Effects and plug-ins | Medium | A value a lane has already left can still be played when the slot has a second lane or its rack is edited | Fixed | 2026-12-31 | 2026-12-31 |
| 967 | Effects and plug-ins | Medium | An old Bit Crusher lane in Hz that goes down to 50 Hz or lower loses the effect once a Rate Divide is set | Fixed | 2026-12-31 | 2026-12-31 |
| 973 | Effects and plug-ins | Medium | Two slow lanes on one effect: the second stands still while the first moves | Fixed | 2026-12-31 | 2026-12-31 |
| 974 | Effects and plug-ins | Medium | New keyframes on an old Bit Crusher's rate lane are played as Hz when they were written as Rate Divide values | Fixed | 2026-12-31 | 2026-12-31 |
| 987 | Effects and plug-ins | Low | An automation lane without keyframes keeps an outdated range after its setting is raised past it | Fixed | 2026-12-31 | 2026-12-31 |
| 989 | Effects and plug-ins | Medium | Dragging a clip can stutter when a session has automation lanes without keyframes | Fixed | 2026-12-31 | 2026-12-31 |
| 995 | Effects and plug-ins | Medium | Redrawing a lane of AudioCraft's own effects can cut its keyframes to a smaller range | Fixed | 2026-12-31 | 2026-12-31 |
| 998 | Effects and plug-ins | Medium | An empty lane gets a wrong, wider range when its plug-in is missing or not scanned yet | Fixed | 2026-12-31 | 2026-12-31 |
| 999 | Effects and plug-ins | Low | An empty lane on a setting of unknown range only ever grows | Fixed | 2026-12-31 | 2026-12-31 |
| 1000 | Effects and plug-ins | Medium | After Undo or Redo an empty lane can keep an outdated name and range | Fixed | 2026-12-31 | 2026-12-31 |
| 1001 | Effects and plug-ins | Medium | A script's keyframe on a lane with keyframes is still cut to an old guessed range without a word | Fixed | 2026-12-31 | 2027-01-01 |
| 1002 | Effects and plug-ins | Medium | An empty lane first shown before its plug-in was scanned gets a wrong, narrow range in later sessions | Fixed | 2026-12-31 | 2027-01-01 |
| 1003 | Effects and plug-ins | Medium | Redrawing a lane can let values through that playback used to cut, which can be suddenly loud | Fixed | 2026-12-31 | 2027-01-01 |
| 1004 | Effects and plug-ins | Medium | Some settings of AudioCraft's own effects reach less far than in 1.7.7 | Fixed | 2026-12-31 | 2026-12-31 |
| 1006 | Effects and plug-ins | Low | A lane on a setting of unknown range drawn by an assistant or a script still only ever grows | Fixed | 2026-12-31 | 2027-01-01 |
| 1013 | Effects and plug-ins | Medium | Adding a keyframe can flatten curves already on the lane that were never cut | Fixed | 2027-01-01 | 2027-01-01 |
| 1014 | Effects and plug-ins | Low | An old Bit Crusher lane in Hz with a damaged range plays at 50 Hz or less | Fixed | 2027-01-01 | 2027-01-01 |
| 1015 | Effects and plug-ins | Medium | A damaged session with a `before` range that is no number opens, but can't be opened again once saved | Fixed | 2027-01-01 | 2027-01-01 |
| 1016 | Effects and plug-ins | Medium | A lane with keyframes forgets how far its plug-in's setting goes, and is wrong once cleared in a later session | Fixed | 2027-01-01 | 2027-01-01 |
| 1017 | Effects and plug-ins | Low | A lane with keyframes can get a far too wide range that stays after its setting goes back | Fixed | 2027-01-01 | 2027-01-01 |
| 1026 | Effects and plug-ins | Medium | Opening a damaged session can make a plug-in's automation lanes drive the wrong settings | Fixed | 2027-01-01 | 2027-01-01 |
| 1027 | Effects and plug-ins | Medium | A damaged keyframe that played as silence now plays at full level | Fixed | 2027-01-01 | 2027-01-01 |
| 1028 | Effects and plug-ins | Low | A damaged effect kept from an imported session still makes the saved session impossible to open | Fixed | 2027-01-01 | 2027-01-01 |
| 1029 | Effects and plug-ins | Medium | A script's keyframe on a curve that leaves the old range becomes a narrow spike | Fixed | 2027-01-01 | 2027-01-01 |
| 1039 | Effects and plug-ins | Low | A playing plug-in keeps the last value when its setting goes back to not set | Fixed | 2027-01-01 | 2027-01-01 |
| 1040 | Effects and plug-ins | Medium | Adding a keyframe still flattens the curves beside it that never left the range | Fixed | 2027-01-01 | 2027-01-01 |
| 1041 | Effects and plug-ins | Low | An EQ band past the default effect's bands still goes from minus infinity to 0 dB | Fixed | 2027-01-01 | 2027-01-01 |
| 1042 | Effects and plug-ins | Low | A plug-in's setting that is not set is shown at its default, and a keyframe stores that | Fixed | 2027-01-01 | 2027-01-01 |
| 940 | Interface | Medium | Clear All Solos and Mute / Unmute All Tracks ignore track groups | Fixed | 2026-12-30 | 2026-12-30 |
| 941 | Interface | Medium | Dropping a file on a group's header makes a new track at the bottom | Fixed | 2026-12-30 | 2026-12-30 |
| 942 | Interface | Medium | Dragging picked clips up or down can put some on folded tracks | Fixed | 2026-12-30 | 2026-12-30 |
| 943 | Interface | Medium | Paste and other commands act on a folded group's hidden first track | Fixed | 2026-12-30 | 2026-12-30 |
| 944 | Interface | Medium | Clicking an open group's header also picks its hidden tracks, so Delete removes them | Fixed | 2026-12-30 | 2026-12-30 |
| 945 | Interface | Medium | Fit all tracks can blow up the heights of folded tracks | Fixed | 2026-12-30 | 2026-12-30 |
| 946 | Interface | Medium | Delete can remove automation keyframes that were folded out of sight | Fixed | 2026-12-30 | 2026-12-30 |
| 948 | Interface | Medium | Dropping several files can put the later ones on folded tracks | Fixed | 2026-12-30 | 2026-12-30 |
| 949 | Interface | Low | The Track EQ graph in the track header is blank for some equalizer settings | Fixed | 2026-12-30 | 2026-12-30 |
| 957 | Interface | Medium | Several files put on new tracks land in the order they finish loading | Fixed | 2026-12-30 | 2026-12-30 |
| 960 | Interface | Medium | A file AudioCraft holds as an Offline placeholder is not inserted, and nothing says so | Fixed | 2026-12-31 | 2026-12-31 |
| 961 | Interface | Medium | Files already read are lost when the session is switched or unused media closed while they wait behind a slow one | Fixed | 2026-12-31 | 2026-12-31 |
| 962 | Interface | Medium | Waiting files are put into the session while the Save Changes question about it is up | Fixed | 2026-12-31 | 2026-12-31 |
| 969 | Interface | Medium | A held track knob or fader can jump to another track when a late file lands | Fixed | 2026-12-31 | 2026-12-31 |
| 971 | Interface | Medium | A file waiting for a session put aside is lost when it is relinked from another session | Fixed | 2026-12-31 | 2026-12-31 |
| 972 | Interface | Low | Insert into a new session asks about a mismatch with the session just made for that file | Fixed | 2026-12-31 | 2026-12-31 |
| 975 | Interface | Medium | A stereo file plays in mono when its new track was changed while the file was being read | Fixed | 2026-12-31 | 2026-12-31 |
| 976 | Interface | Medium | Answering the Sample Rate Mismatch question after its track is gone changes another clip's speed | Fixed | 2026-12-31 | 2026-12-31 |
| 977 | Interface | Medium | A second file put on a track still waiting for its first can play in mono or leave the track empty | Fixed | 2026-12-31 | 2026-12-31 |
| 978 | Interface | Medium | Redo brings back an empty track for a file that can no longer arrive | Fixed | 2026-12-31 | 2026-12-31 |
| 979 | Interface | Medium | A file that fails to read throws away the person's Redo steps | Fixed | 2026-12-31 | 2026-12-31 |
| 981 | Interface | Medium | A file that fails to read closes the Rack Effect window open on another track | Fixed | 2026-12-31 | 2026-12-31 |
| 982 | Interface | Low | One Undo after inserting several files already read leaves an empty track | Fixed | 2026-12-31 | 2026-12-31 |
| 983 | Interface | Low | A track removed while its border or colour strip is dragged can leave the drag switched on | Fixed | 2026-12-31 | 2026-12-31 |
| 984 | Interface | Low | Two tracks with the same id in a session file share their controls | Fixed | 2026-12-31 | 2026-12-31 |
| 991 | Interface | Medium | After a session is reopened, the first new clip can belong to an old clip group | Fixed | 2026-12-31 | 2026-12-31 |
| 992 | Interface | Low | Opening a damaged session with a repeated track id can lose a bus's sound | Fixed | 2026-12-31 | 2026-12-31 |
| 993 | Interface | Low | A cancelled Sample Rate Mismatch question can come back to close another file's question | Fixed | 2026-12-31 | 2026-12-31 |
| 994 | Interface | Low | A damaged session's empty automation lane can keep an infinite range and cannot be used | Fixed | 2026-12-31 | 2027-01-01 |
| 1005 | Interface | Medium | The lane picker and the lane's tools walk an effect's settings several times per frame again | Fixed | 2026-12-31 | 2026-12-31 |
| 1009 | Interface | Medium | One drag on an automation lane fills the undo list with a step for every frame | Fixed | 2026-12-31 | 2026-12-31 |
| 1010 | Interface | Medium | AltGr with a letter runs the letter's own command | Fixed | 2026-12-31 | 2027-01-01 |
| 1011 | Interface | Low | Some Hebrew letters could stop the window for good | Fixed | 2026-12-31 | 2026-12-31 |
| 1021 | Interface | Low | On Linux, a symbol or letter typed with AltGr runs the command of the key it is on | Fixed | 2027-01-01 | 2027-01-01 |
| 1025 | Interface | Low | On Windows, AltGr+Space or AltGr+Enter can press the button that was clicked last | Fixed | 2027-01-01 | 2027-01-01 |
| 1030 | Interface | Medium | After the lane's Add tool, Delete can remove keyframes that are not selected | Fixed | 2027-01-01 | 2027-01-01 |
| 1033 | Interface | Low | On Linux, a symbol typed with AltGr does not run its shortcut when it is on its US key | Fixed | 2027-01-01 | 2027-01-01 |
| 1045 | Interface | Low | Four more invisible characters are not shown as escapes | Open | 2027-01-01 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 624 | Tests and startup | Low | macOS: no handler for Finder's open-files event (the rest of #164) | Fixed in part | 2026-12-09 | 2026-12-24 |
| 747 | Tests and startup | Low | `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 748 | Tests and startup | Low | `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (unconfirmed) | Fixed in part | 2026-12-20 | 2026-12-24 |
| 763 | Tests and startup | Low | `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (unconfirmed) | Fixed in part | 2026-12-21 | 2026-12-24 |
| 868 | Tests and startup | Low | The rare failures #747, #748 and #763 are still unexplained after 1.0.2 | Fixed in part | 2026-12-24 | 2026-12-24 |
| 939 | Tests and startup | Low | The #911 test times blocks and can fail on a busy machine | Fixed | 2026-12-30 | 2026-12-30 |
| 950 | Tests and startup | Low | Some track group checks cannot fail | Fixed | 2026-12-30 | 2026-12-30 |
| 959 | Tests and startup | Low | The #948 test does not cover Insert Files | Fixed | 2026-12-30 | 2026-12-30 |
| 964 | Tests and startup | Low | Parts of the #957 and #958 fixes have no test that fails without them | Fixed | 2026-12-31 | 2026-12-31 |
| 968 | Tests and startup | Low | `issue823_the_engine_counts_late_blocks` can fail on a busy computer | Fixed | 2026-12-31 | 2026-12-31 |
| 1012 | Tests and startup | Low | The stress test drives an arbitrary 12 controls of each effect window and never counts Mix | Fixed | 2027-01-01 | 2027-01-01 |
| 1020 | Tests and startup | Low | The build check says OK when one of CraftLibs' patched copies or forks is missing from Cargo.toml | Fixed | 2027-01-01 | 2027-01-01 |
| 1024 | Tests and startup | Low | The build check says OK when Cargo.lock does not use CraftLibs' forks and patched copies | Fixed | 2027-01-01 | 2027-01-01 |
| 1038 | Tests and startup | Low | The test for waiting edits that change another effect uses no effect | Fixed | 2027-01-01 | 2027-01-01 |
| 882 | CI | Low | The macOS open-files CI step checks only that a path arrived, not which one; the Finder-launch timing needs a real Mac | Fixed in part | 2026-12-24 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Fixed in part | 2026-11-26 | 2026-12-24 |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Fixed in part | 2026-12-08 | 2026-12-24 |

## Audio engine (1: 1 Low)

### - [ ] 667. Waveform overviews take 1.5 times the memory: the mean square is kept but never read (Low)

- **Status:** Open
- **Note:** 2026-12-26 (1.5.0, the fixer, for the person's choice): the option is built: View > Show RMS in Waveform (command `view.show_rms`, a saved preference, off by default) draws the RMS level from the mean square inside the waveform, in the Waveform editor and the Multitrack clips (`Peaks::levels`, `ui_wave::draw_wave`; tests `issue667_*`). Screenshots of the same demo: `../AudioCraft-build/rms-off.png` and `rms-on.png` (`--screenshot out.png --demo --rms`). The person chooses: keep the option (the mean square is then used, so it stays), or remove the mean square instead (which still needs the craft-libs option above, and this option goes).
- **Note:** 2026-12-22: not done on AudioCraft's side: it is not a small change. craft-audio at 2c4ea92c (`peak_file.rs` unchanged since d3625865) keeps min, max and mean square in every bucket, its `PeakLevels` has no public constructor, and its file format stores all three. AudioCraft would have to keep its own min/max copy of every overview beside craft's type, convert after each build and each cache read, and rebuild craft's levels to save the cache (undoing task 3 of docs/CRAFT-LIBS.md in part), while craft's builder still holds the mean squares during a build. It needs craft-libs: a min/max-only option in `PeakOptions`, carried through `PeakBuilder`, `PeakLevels` and `PeakFile`.
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 1, audio engine)

`src/audio.rs:470`: craft's buckets carry a mean square (12 bytes per channel instead of 8). A 2-hour stereo file's overview is about 138 MB instead of 92 MB, and the two states the history's `peaks_cache` keeps double that. craft's builder uses `try_reserve`, so a shortage means no overview, not a crash.

**Fix:** Ask craft-libs for min/max-only overviews, or drop the mean square from overviews kept in `peaks_cache`. **Test:** The overview of a known length has the expected byte size.

## Security and network (1: 1 Low)

### - [ ] 380. A local program can block every hand-over by holding the four connections (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `f91e7457` (medium `/code-review` of part 2, network)
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`src/instance.rs:191` refuses a connection when `MAX_CONNECTIONS` (4) are active; connecting needs no token, so any local program (another account's too) can hold four connections that trickle a byte and reconnect after the 2 s deadline. Every double-click then gets "no" and opens a full second AudioCraft.

**Fix:** when the limit is reached, close the oldest connection that has not sent its token yet (or limit per peer). **Test:** four idle connections, then a real hand-over: it is taken.

## MCP (23: 18 Medium, 5 Low)

### - [ ] 893. A script over the edit or print limit can still be applied when pcall catches the error (Medium)

- **Status:** Open
- **Note:** 2026-12-30: the fixer: the failure does not happen, left for the reviewer. Luau also calls the interrupt at a function's `return`, so when the main chunk ends right after a `pcall` that caught the limit's error, the stop is seen there: the script yields and the next `step` reports the limit. With the finished branch as it was in 1.7.0 the example is reported as "printed more than 64 KB" and changes nothing (test `issue893_a_caught_limit_still_stops_the_script` passes with and without the change). `step` now looks at the stop after every resume, whichever way the script came out, so the rule no longer hangs on that.
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, scripts and MCP; cycle 1 of 3)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs:252`: A script that hits the edit or print limit can still have its changes applied. The limit sets `run.stop` and raises an error, but `pcall` catches the error. If the script then ends without another loop turn or call, `step` takes the finished branch, which never looks at `stop`.

**Failure:** `session.track(1).volume = -20; pcall(print, string.rep("x", 70000))` goes over the 64 KB output limit. The run is reported as ok and the volume change is applied, although the docs say a limit changes nothing.

**Fix:** In the finished branch, report the stop reason and return no session when `run.stop` is set. **Test:** the failure above, failing without the fix.

### - [x] 970. An assistant's edit can hit the wrong track when a late file lands (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: no track is removed for a file that failed (#980), and a held edit is compared only with what it names itself (#985, #986). Test: `tests_script::issue970_a_held_edit_finds_the_track_it_was_meant_for`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.5: with #969 a file's landing changes no index. An edit held during a drag keeps the tracks' ids (and their clips') as they were when it arrived, and is refused with "call list_tracks and ask again" when they changed since; what comes in after the last one is no change. Test: `tests_script::issue970_a_held_edit_finds_the_track_it_was_meant_for` (messages through the assistant's queue: a file lands, a track or clip moved, gone, added).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `30732606`: a track removed because its file failed still shifts the numbers an assistant uses; and held edits are refused too often (#985, #986).
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #980
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6152`: `land` puts a new track between others, but the assistant's tools name tracks by index. Edits held while the person drags run later with their old index, and a file waiting for the same drag lands when it ends.

**Failure:** The assistant reads list_tracks and sends set_track {track: 5, mute: true} while the person drags a clip, so it goes into `mcp.held`. A slow file for a new track before track 5 waits for the same drag. The mouse is let go, the file's track goes in at place 5 and the held edit then mutes the new track. The same happens without a drag when the file lands between list_tracks and the edit.

**Fix:** Remove the cause for #969 and #970 together: make the new tracks at once, in the order of the files, when they are inserted or dropped (one undo step), and let each file land on its own track by the track's id (`Place::On`) when it is read. No track is then ever put between others later, so `Place::New { before }`, the order kept in `land` and the wait for the drag can go. Mind: a track made for a file that cannot be read, is left out at the Sample Rate Mismatch question or is closed goes again if it is still empty and untouched; mono or stereo is set when the file lands, if nothing else is on the track; Undo of the insert while files wait; a session switched or closed meanwhile. Also: an edit held during a drag is refused with a clear message when the session's `track_ids()` changed since it arrived (the drag itself may move tracks). **Test:** the failure above, and a held edit after the person moved a track; failing without the fix.

### - [x] 980. An assistant's edit can hit the wrong track when a file fails and its track is removed (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: with #978: no track is removed, so no number changes. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6208` (rest of #970): `leave_out` deletes a track that may sit between others, so every later index drops by one. The held-edit check covers only edits held during a drag.

**Failure:** Three files go on new tracks 5, 6 and 7, and the first is damaged. The assistant calls list_tracks and sees all three. File 5 then fails and its track is removed. The assistant sends set_track {track: 6, mute: true}, meant for the second file, and mutes the third file's track.

**Fix:** See #978: with no track removed no number changes. **Test:** the failure above, failing without the fix.

### - [x] 985. An assistant's held clip edit is refused although its clip did not move (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: a held edit keeps only what it names by a number itself, and the id of what that was (`places_named`, `id_at`): `track`, `to_track`, `output`, `send_to`, `clip`, and also `slot`, as an effect can be dragged to another slot meanwhile. It runs when each of them is still the same one; a script runs when every track and clip there was is still at its number. Test: `tests_script::issue970_a_held_edit_finds_the_track_it_was_meant_for` (17 cases through the assistant's queue).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs:1129` (#970's fix goes too far): `names_clip` makes the check compare the clip lists of every track, not only the one the edit names.

**Failure:** The assistant sends set_clip {track: 0, clip: 0, gain_db: -7} while the person drags a clip from track 5 to track 6. On release the edit on track 0 is refused with "the tracks or clips changed", though its numbers still mean the same clip.

**Fix:** One rule for #985 and #986: compare only what the call names by a number, resolved to ids when it is held: the tracks in `track`, `to_track`, `output`, `send_to` and the clip in `clip`; a call that names nothing by number runs; a script runs only if nothing it could number has changed. **Test:** the failure above, failing without the fix.

### - [x] 986. Held edits that name no track are refused when the person reorders tracks (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.7: an edit that names nothing by a number still runs after the person reorders tracks, but not in another session, file or editor (#990). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`, `issue970_a_held_edit_finds_the_track_it_was_meant_for`.
- **Fixed before, in part:** 2026-12-31, 1.7.6: with #985: an edit that names nothing by a number runs. Test: `tests_script::issue970_a_held_edit_finds_the_track_it_was_meant_for` (Add a marker while a track moves).
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `e4f77a5c`: an edit that names nothing by a number now runs in another session too, when the person switches meanwhile.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #990
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1130` (#970's fix goes too far): the track order is checked for every held message, whatever its arguments.

**Failure:** The person drags track 1 below track 3. Meanwhile the assistant sends add_marker {seconds: 12} or set_effect {track: "file", slot: 0, ...}. On release the call is refused with "its numbers may mean others now", although it holds no track or clip number.

**Fix:** See #985. **Test:** the failure above, failing without the fix.

### - [x] 988. An assistant that redraws an automation lane can have its values cut to a smaller range (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.8: no value of a redraw, or of a keyframe added, is cut to a guessed range: while nobody knows how far a setting goes, the values given widen it (`EnvRef::make_room`), and AudioCraft's own effects have the range of their knobs (#995). Test: `tests_fxcraft::issue988_a_lane_drawn_anew_keeps_its_values`, `issue995_a_lane_reaches_where_its_knob_does`.
- **Fixed before, in part:** 2026-12-31, 1.7.7: a range that goes only by a setting's value now (a plug-in that is missing or not scanned yet) widens a lane's range and never narrows it (`Track::refit_lanes`). Test: `tests_fxcraft::issue988_a_lane_drawn_anew_keeps_its_values` (redrawn by an assistant, by a script, and cleared by the person).
- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `171ea241`: a lane of AudioCraft's own effects can still be cut to a smaller range when it is redrawn.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #995
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: other than the plan: the plan told a lane cleared to be redrawn from one that is empty. This is one rule for both, by what is known about the setting: a lane the person clears and draws again would have lost its range the same way. A setting whose own range is known gives the lane that range, as before.

`src/mcp.rs:3134` (#987's fix): `op_set_automation` clears the keyframes, and `refit_empty_lanes` then replaces the lane's range for any effect, where 1.7.5 did so only for old Bit Crusher rates. A setting of unknown range (an imported or missing plug-in, or one not scanned yet) gets only 0 to max(1, its value now).

**Failure:** A lane on a missing plug-in's setting has the range 0..5 and keyframes up to 5, and the setting itself is at 0.5. The assistant calls set_automation with the same lane and one keyframe moved. The cleared lane is refitted to 0..1, `build_env` clamps every value above 1 to 1, and the call reports success.

**Fix:** When a lane is cleared only to be redrawn, it gets a new name and range only if it is an old rate lane; otherwise it keeps its range, widened to hold the setting's value now. **Test:** the failure above, failing without the fix. Also the opposite case of #987 (setting at 5, lane 0..1).

### - [x] 990. An assistant's held edit can run in another session when the person switches meanwhile (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.8: what a waiting command works on comes from one table of every command (`commands::works_on`), not from the editor on screen (#996, #997). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (22 cases, each held by a drag and waiting for Allow, sent as real messages).
- **Fixed before, in part:** 2026-12-31, 1.7.7: a waiting edit remembers what it acts on: the session (its `uid`), the file, the editor on screen, and what it names by a number; when one of them is another by then it is refused (`App::acts_on`, `still_there`). The Script window's text, the workspace windows and the looks belong to none and run. The same check stands at Allow, where a change waited just as long. Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (14 cases, each held by a drag and waiting for Allow, sent as real messages).
- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `171ea241`: `rack.apply` always works on the current file, but in the Multitrack editor only the session is remembered (and session commands sent from the Waveform editor, #997).
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #996
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1130` (#986's fix goes too far): the check compares only track, clip and effect ids, and never the session's own `uid`. Edits with track numbers can slip through too, as ids are counted afresh in each session, so track 0 can have the same id in both.

**Failure:** Two sessions are open. The person double-clicks the waiting one in the Files panel, and while the button is down the assistant's add_marker {seconds: 12} (or add_bus, or set_track {track: 0}) arrives and is held. On release the panel switches the session, and the change goes into the wrong one.

**Fix:** Store `Session::uid` in `HeldEdit` and refuse the edit when it differs, unless the call is about no session at all (the file, the settings, the script window). The same for the file being edited, for calls that act on "file". **Test:** the failure above, failing without the fix.

### - [x] 996. An allowed or held Apply Effects Rack can process a different file (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: Play Selected File and Repeat Last Command are entered with what they work on (#1007, #1008). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`.
- **Fixed before, in part:** 2026-12-31, 1.7.8: `commands::works_on` says for every command what it works on: the session, the file, what the editor on screen shows, both or nothing; Apply Effects Rack works on the file in either editor. Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`, `issue996_every_command_says_what_it_works_on` (runs the commands in both editors and compares what changed with the table).
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `f3feffe0`: `files.play` and `edit.repeat_last` (#1008) are entered with the wrong place.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #1007
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: the test that runs every command found one more: Crop works on the current file in the Multitrack editor too. The table says so; what Crop does is not changed.

`src/mcp.rs:2089` (rest of #990): `acts_on` picks File or Session for every `run_command` by the editor on screen, so in the Multitrack editor only the session is remembered. `rack.apply` always works on the current file (`self.cur()`).

**Failure:** The Multitrack editor is shown and A.wav is the current file. The assistant sends run_command {id: "rack.apply"} and it waits for Allow. Meanwhile the current file becomes B.wav. The person presses Allow, and B.wav's effects are baked into its audio.

**Fix:** Simplest that is right: every edit remembers both the session and the current file when it arrives, and is refused when what it can act on is another now. Say per command what it acts on in one table beside the commands (file, session, both, by the editor, neither), with a test that every command has an entry; an unknown one counts as both. **Test:** the failure above, failing without the fix.

### - [x] 997. Session commands sent from the Waveform editor are refused needlessly or run in another session (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.8: see #996: Mute All and the other session commands go by the session, whichever editor is on screen, and the Allow question names the selection and the playhead of what the command works on. Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (it reads the question too), `issue996_every_command_says_what_it_works_on`.
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:2089` (rest of #990): `track.mute_all`, `track.add_bus`, `clip.mixdown_new` and others work on the session in either editor, but `acts_on` then stores only `Place::File` and `Place::Editor`.

**Failure:** In the Waveform editor the assistant sends run_command {id: "track.mute_all"} and it waits for Allow. (1) The person clicks another file: Allow answers "the session or the script changed" although the session is the same. (2) The person instead switches to session B and goes back to the same file: the check passes and session B's tracks are muted.

**Fix:** See #996. **Test:** the failure above, failing without the fix. Both ways.

### - [x] 1007. An allowed or held Play Selected File can play a different file, or be refused needlessly (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: Play Selected File is checked by the file it would play, or that it would stop one, from the function the command and the button use too (`App::preview_next`), and the Allow question names that file. Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session` (another file picked, another file current, a file started meanwhile; held and waiting for Allow).
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/commands.rs:53` (rest of #996): `works_on` says `File` (the current file), but the command plays `self.selected_file.or(self.current)`, and a click in the Files panel changes only the selected file.

**Failure:** A.wav is current and selected. The assistant sends run_command {id: "files.play"} and it waits for Allow. The person clicks B.wav once in the Files panel and presses Allow: B.wav plays. The other way round, B stays selected while the current file changes: refused, though it would still play B.

**Fix:** Remember the file the command would play (`selected_file.or(current)`), from one function that the command uses too. **Test:** the failure above, failing without the fix. Both ways.

### - [x] 1008. An allowed or held Repeat Last Command can edit a different file from the Multitrack editor (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: in a batch Repeat Last Command comes first or not at all (#1018), and it is not refused for a change the person allowed before it (#1019). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`, `issue1018_a_batch_does_what_the_window_says`, `issue1019_an_allowed_change_refuses_none_behind_it`.
- **Note:** first fixed in part: 2026-12-31, 1.7.9: Repeat Last Command works on what the command it repeats works on, is refused when that is another command by then, and the Allow question names it (`App::command_run`). Test: `tests_script::issue990_a_waiting_edit_stays_in_its_session`, `tests_review::issue496_waveform_marker_commands_are_not_promised_undo`.
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `a45fe16db`: in a batch, the command that is repeated can be another one than the window named (and a repeat can be refused needlessly, #1019).
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1018
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/commands.rs:71` (rest of #996): `works_on` says `Editor` for `edit.repeat_last`, so in the Multitrack editor only the session is remembered. The last command may be one that changes the current file in either editor (`spectral.silence`, `spectral.heal`, `spectral.attenuate`).

**Failure:** The person runs Silence Spectral Selection on A.wav and goes to the Multitrack editor. The assistant sends edit.repeat_last and it waits for Allow. The current file becomes B.wav, which has a spectral selection of its own. Allow silences part of B.wav.

**Fix:** Repeat Last Command works on what the command it repeats works on; remember that command too, so that Allow never repeats another one than was asked for. **Test:** the failure above, failing without the fix.

### - [x] 1018. In a batch, the Allow window can name another command for Repeat Last Command than the one that runs (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: Repeat Last Command and Play Selected File are refused in a batch after a call that is more than looking, with a message that says to send them alone or first, before the person is asked (`mcp::batch_refused`). Test: `tests_script::issue1018_a_batch_does_what_the_window_says`.
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1594` (rest of #1008): `mcp_describe`, `mcp_undoable` and `acts_on` read the last command and the file that plays next as they are before the batch, but an earlier call in the same batch changes them, and `still_there` is asked only once, before the first call.

**Failure:** "Ask me before each change" is on and the last command was Silence Spectral Selection. The assistant sends one batch: run_command process.invert, then run_command edit.repeat_last. The window says the second "repeats Silence Spectral Selection"; after Allow it inverts the file again. Two files.play calls in one batch both say they play A, but the second stops it.

**Fix:** Simplest that is right: refuse `edit.repeat_last` and `files.play` in a batch after another call that is not only looking, with a message that says to send it alone (as batches with a script are, #936). No second model of what a batch will do. **Test:** the failure above, failing without the fix.

### - [x] 1019. An assistant's Repeat Last Command is refused after the person allowed its own earlier edit (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: #1022 and #1023 did the rest.
- **Note:** first fixed in part: 2027-01-01, 1.8.1: a change the person allowed is no reason to refuse those that wait behind it: their text and places are taken anew after it, also after an assistant's script; what the person changes themselves still refuses them. The text is taken anew too when the window appears, and its Allow sleeps again when it changed (`App::allowed_change`). Test: `tests_script::issue1019_an_allowed_change_refuses_none_behind_it` (Allow for each and Allow all).
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `0c241d045`: a waiting request is now taken anew with the clip, track or slot its number means by then, so Allow all can change another one (and a keyframe, #1023).
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1022
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1385` (from #1008's fix): `mcp_run_allowed` compares the text and `Place::LastCommand` taken when the request arrived, and the edit that waited before it has changed the last command since. "Allow all" runs the queue through the same check, and two waiting files.play calls fail alike.

**Failure:** The assistant sends process.invert and edit.repeat_last as two requests, and both wait. The person presses Allow twice, or "Allow all". Invert runs; the repeat is refused with "the session or the script changed while the person was asked", though the person changed nothing.

**Fix:** Take a waiting request's text and places when it comes to the front and is shown, so the person always allows what will run; under Allow all, take them again after each request that ran, so only a change the person did not allow refuses the rest. Mind #990, #996, #997 and the half second before Allow is awake when the text changes. **Test:** the failure above, failing without the fix.

### - [x] 1022. With Allow all, a waiting edit can change another clip, track or effect than it was sent for (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1031 and #1034 to #1038 did the rest: one rule for what a waiting edit means (`mcp::Meant`, `App::own_call`). Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Note:** first fixed in part: 2027-01-01, 1.8.2: a number in a waiting request (clip, track, effect slot, keyframe) has to mean what it meant when the request came, also after a change the person allowed: else it is refused with the reason. Only what means "the one now" (the selection, the last command) is taken anew. It is asked right before each change runs: with Allow, with Allow all, for held edits, for several edits in one round and in a batch; and a request that would be refused is not asked about any more. Test: `tests_script::issue1022_a_waiting_number_never_means_another` (each of those ways, with the messages as they arrive).
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: a number that counted nothing takes on what a later edit puts there, also when the edit it was meant for was denied.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1036
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1415`, `allowed_change` (#1019's fix) takes `acts_on` and the text of each waiting request anew after every allowed change, so a number that now means something else passes the check that refused it before (#970, #985, #986).

**Failure:** Track 0 has the clips Drums, Bass and Vocals. The assistant sends remove_clip for clip 0 and for clip 1 as two requests, meaning Drums and Bass; both wait. The person presses "Allow all": Drums goes, Vocals is clip 1 now, and Vocals is deleted without ever being shown. 1.8.0 refused the second. With Allow for each, the window names Vocals, which the assistant did not mean.

**Fix:** What a request means is settled when it arrives: the ids of its tracks, clips, slots and keyframe (#1023) stay those, and it is refused when its numbers mean others at the time it would run. Only what Repeat Last Command and Play Selected File depend on, and the selection and playhead in the text, are taken anew. One list in the code says which places are of which kind. **Test:** the failure above, failing without the fix. With Allow, Allow all and held edits.

### - [x] 1023. The person's own change can turn a waiting set_curve into an edit of another keyframe (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1031 and #1034 did the rest: a keyframe of an envelope the assistant drew anew is taken from that, and a lane's slot is remembered whether anything is in it or not. Tests: `tests_script::issue1023_a_waiting_curve_stays_with_its_keyframe`, `issue1022_a_waiting_number_never_means_another`.
- **Note:** first fixed in part: 2027-01-01, 1.8.2: a waiting set_curve remembers the keyframe its time names, and set_automation and set_curve the effect whose setting the lane drives (`Place::Keyframe`, `Place::Slot`): if it is another one by then, the request is refused. Test: `tests_script::issue1023_a_waiting_curve_stays_with_its_keyframe`.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: set_curve is refused after the assistant's own set_automation, and an effect that is not there yet (#1034) or is named by its label (#1035) has no guard.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1031
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1296` (#1019's fix): `mcp_confirm_window` takes the text anew when the window first appears, but the keyframe was guarded only by that text ("keyframe at ... s", #386): `ActsOn` has no place for it.

**Failure:** A lane has keyframes at 1, 2 and 3 s. Two requests wait; the second is set_curve for keyframe 1 (at 2 s). Before its window appears the person deletes the keyframe at 1 s. The window says "keyframe at 3.000 s", and Allow curves that one. 1.8.0 refused it.

**Fix:** A place for the keyframe (its envelope and its time), see #1022. Look for anything else that only the text guarded. **Test:** the failure above, failing without the fix.

### - [x] 1031. An assistant that rewrites an envelope and then curves one of its keyframes is refused (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: what a waiting edit means is settled when it arrives, and after that only the assistant's own edits ahead of it change it: the keyframes of an envelope such an edit drew anew are taken anew for the edits behind it. The rule stands once, at `mcp::Meant`, and is kept in one place, `App::own_call`. Test: `tests_script::issue1022_a_waiting_number_never_means_another` (a table: each kind of number, each kind of change ahead, each way to wait).
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:752` (from #1023's fix): a `Place::Keyframe`'s id is the time of the old keyframe at that index, and the assistant's own set_automation ahead of it replaces that one.

**Failure:** Track 0's volume has keyframes at 0, 2 and 4 s. The assistant sends set_automation (0, 5 and 10 s) and set_curve keyframe 1 "hold" in one batch or as parallel calls. set_curve is refused with "its numbers came to mean other tracks, clips, effects or keyframes", though nobody else changed anything. 1.8.1 ran both, and on a lane without keyframes the pair still works.

**Fix:** One rule for #1031 and #1034 to #1037, written down once beside `Place`: **a waiting edit means what its arguments counted when it arrived, as changed only by the assistant's own edits ahead of it that ran.** So each place has an id, or is "nothing yet". After an edit of the assistant that ran, a place is taken anew only if it is one that edit made or replaced (the track, clip or slot it added, the keyframes of the envelope it wrote, the file or session it opened); after anything else (the person's change, an edit denied, refused, failed or too late) never, and a place that is "nothing yet" then refuses the edit. Where the code can't tell, refuse: a refusal costs the assistant one more call, a wrong edit costs the person their work. The same rule for Allow, Allow all, held edits, batches and rounds, in one function. Three cycles in a row found gaps here, so prefer less state to one more exception, and write one table test first: every kind of place (track, to_track, output, send_to, clip, slot, keyframe, lane by key and by label, file, session, editor) against every kind of change ahead of it.  **Test:** the failure above, failing without the fix.

### - [x] 1032. A batch or a round with many set_curve calls can freeze the window (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: a call ahead looks only at what it can have changed (what is open, and numbers that counted nothing yet), no longer at everything all waiting edits act on, and a keyframe is looked up without copying the session. Test: `tests_script::issue1032_a_long_batch_looks_once_for_each_edit` (counts the looks: 200 edits take less than five times what 50 take).
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: what is left grows with the number of edits that still count nothing yet, each looked at after a call; that is a look-up each, not a copy of the session.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:2195`: `keyframe_named` copies the whole session to look up one keyframe, and `change_before` does that for every edit still waiting before each call runs, so the copies grow with the square of the calls.

**Failure:** A batch of 200 set_curve calls on a session with many tracks, clips and effects makes about 20,000 copies of it on the interface thread: at 1 ms each about 20 s with a frozen window. (From reading, not measured.)

**Fix:** Look a keyframe up without a copy, and look only at the places that can change. **Test:** count the looks or the copies of a batch of 200; they grow with the number of calls, not its square.

### - [x] 1034. A waiting edit for an effect that is not in the rack yet can write on the person's own effect (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: a lane's slot is remembered whether anything is in it or not (`Place::Lane`), by its key `fx.N.`; an effect of the person's that comes into it is not what the edit was sent for. Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:2250` (rest of #1023): the slot is remembered only if `lane_key` finds the setting when the request arrives; otherwise nothing is, not even that nothing is there.

**Failure:** The assistant sends add_effect (to become slot 1) and set_automation with param fx.1.gain_db, and both wait. Before Allow the person adds their own Amplify, which is slot 1; the assistant's effect becomes slot 2. The waiting set_automation passes the check and writes its keyframes on the person's effect.

**Fix:** See #1031: a param that reads `fx.N.` names slot N, there or not. **Test:** the failure above, failing without the fix.

### - [x] 1035. A waiting set_automation that names a setting by its label can land on another effect of the same name (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: a setting named by its label becomes its key when the edit arrives, in the request itself, so it runs on the effect that had the name then; the Allow window says both. Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:2880`, `lane_key` turns the label into a slot when the request arrives and again when it runs, and then prefers a lane that has keyframes by then. The guard sees only the first slot, unchanged.

**Failure:** Track 0 has two Amplify effects without automation. The assistant sends set_automation for fx.1.gain_db and one for Amplify's gain by its label (slot 0 then). After the first, the label means slot 1's lane: the second call overwrites the keyframes just written there.

**Fix:** Settle the label to its key when the request arrives, and run with that key. See #1031. **Test:** the failure above, failing without the fix.

### - [x] 1036. After the person denies an assistant's add_track, a waiting edit meant for it can change another track (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: an edit that is denied, not answered, refused, late or failed makes nothing: a number behind it that counts nothing yet never will, and that edit is refused (`never_comes`). Test: `tests_script::issue1036_a_denied_track_is_not_the_next_one`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:1468`, `change_before` (rest of #1022): a number that counted nothing takes on whatever the next allowed change puts there, and nobody tells it that the edit it waited for was denied, refused, failed or too late.

**Failure:** The session has 5 tracks. The assistant sends add_track "Vox", add_track "FX" and set_track 5 (volume -20 dB, meant for Vox), and all wait. The person denies Vox and presses "Allow all": FX becomes track 5 and is set to -20 dB.

**Fix:** See #1031: when an edit ahead does not run, those behind it whose numbers count nothing yet are refused. **Test:** the failure above, failing without the fix.

### - [x] 1037. An edit sent after one that opens a new file is refused, though the person allowed both (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: the file, the session or the editor the assistant's own allowed edit opened is the one its next edit is for; one the person opens meanwhile is not. Test: `tests_script::issue1037_the_next_edit_is_for_the_file_the_last_one_opened`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:753`: `Session`, `File` and `Editor` are no longer taken anew after an allowed change, as 1.8.1 did; in a batch, or when nothing is asked, the same two calls run.

**Failure:** "Ask me before each change" is on. In the Waveform editor the assistant sends edit.copy_to_new and process.invert as two requests. The person allows the first, the new file becomes the current one, and the second is refused with "another session or file was opened", though the person opened nothing.

**Fix:** See #1031: the file the assistant's own allowed edit opened is what the next one means; the window names the file, so the person sees it. **Test:** the failure above, failing without the fix.

### - [ ] 1043. A script that sets the playhead or the selection to where it was at the start does not move it back (Low)

- **Status:** Open
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/script.rs`, `script_finish`/`apply` compare the value at the end with the value at the start.

**Failure:** The playhead is at 0. A script that runs for some seconds during playback ends with `session.set_playhead(0)`: the playhead stays where playback moved it (12.5 s), and the answer says that nothing was changed. The same for a selection. Seen with a temporary test.

**Fix:** Remember in `Run` that the script set it, and apply it then, whatever its value. **Test:** the failure above, for the playhead and for the selection, failing without the fix; #889's test (a script that only reads) still passes.

### - [ ] 1044. The Allow window does not show the name write_script gives the script (Low)

- **Status:** Open
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/mcp.rs`, `describe_call`: `write_script`'s `name` is left out, although it renames the script in the Script window and lets go of its saved file. (From reading, not tried.)

**Failure:** The person has "Chorus" open in the Script window. The assistant sends write_script with the name "Verse": the Allow window shows only the text, and after Allow the window's script is called "Verse" and is no longer the saved file.

**Fix:** Show the name, made visible as script names are elsewhere (`script_name`). **Test:** the window's text holds the name, also one with an invisible character, failing without the fix.

## Files: open, import, export (2: 2 Low)

### - [x] 680. ARM64 Linux is offered the amd64 FFmpeg build (Low)

- **Status:** Fixed in part, see #737
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be checked here (as before): an ARM64 Linux machine is needed.
- **Note:** 2026-12-24: nothing more can be checked here: the offer by processor is tested through `builds_on`; that `builds()` passes the real processor can only fail on a machine that is not x86_64. Left: an ARM64 Linux machine (or an ARM Linux CI runner) where Get FFmpeg offers no download.
- **Fixed:** 2026-12-16, 0.36.6: `builds` goes through `builds_on(OS, ARCH)`, which offers the Linux build only on x86_64. Test: `issue680_arm_linux_is_offered_no_amd64_build`
- **Note:** earlier check, 2026-12-16: mutation: the architecture ignored → the test fails
- **Note:** 2026-12-18, mutation check in a copy of main at `2d8b674e`: `std::env::consts::ARCH` -> `"x86_64"`: the test calls `builds_on` only
- **Found:** 2026-12-14, commit `de21ae5e` (max `/code-review` of 78cddadd..de21ae5e, part 2-3, network and MCP)

### - [x] 881. Finder opens: the dedupe compares path text; the CI open-files step can never fail (Low)

- **Status:** Fixed in part, see #882
- **Fixed:** 1.0.5: (1) `app::start_files` compares the `std::path::absolute` forms with `library::same_path` (rule P1, no disk read), so a relative path typed in a terminal and AppKit's absolute one open once, as typed. (2) the macOS CI open-files step no longer has `continue-on-error` or `|| true` on `open`: it fails the job with an error when the file is not received within 60 s (.github/workflows/build.yml). Test: `issue875_files_handed_over_before_the_window_count_as_given` (a relative given path with its absolute form queued).
- **Note:** 2026-12-24: the fixer's own check, not a validation: (1) the test fails with the text compare (`files.contains`) back. (2) the step's YAML parses; its run on both macOS runners is checked by CI after the push. (3) of the issue (the Finder launch order and the running-app path) still needs a real Mac.
- **Found:** 2026-12-24, validation of the fix run 1.0.4 (the review session) at `479dcba2`
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `c4e65a13`: (1) `files.contains` back at app.rs:6163 fails issue875 at :12564, and `same_path` without `std::path::absolute` fails too; (2) the CI step now fails the job on a miss and passed on both macOS runners (run 51609379185, "received: .../tests/fixtures/s16.wav"); (3) a Finder launch before `App::new` and the running-app path still need a real Mac (#882)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #882
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

(1) app.rs:6163 compares the exact text and argv stays as typed (main.rs:338), so a relative argv path plus AppKit's absolute one would still open twice (whether AppKit sends that for a terminal start is unverified). (2) The CI step is `continue-on-error` with `|| true`; now that both Macs show the event arriving, a later regression would go unnoticed. (3) Still unproven: that the event arrives before `App::new` on a Finder launch, and the running-app path (need a real Mac). Found by validator B.

**Fix:** (1) Compare `std::path::absolute()` forms with `library::same_path`; test a relative given path with the absolute queued one. (2) Make the step fail when `opened.txt` stays empty (drop continue-on-error). **Check:** (1) fails without the change; (2) the step passes on both macOS runners.

## Effects and plug-ins (31: 21 Medium, 10 Low)

### - [x] 363. Space in a JUCE plug-in's own text box still starts playback (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Fixed:** 1.0.3: the caret check's own test is #870 (a real window and caret).
- **Note:** 2026-12-24: left for a real machine: a JUCE plug-in's text box on Windows, to see that it shows the system caret while typing.
- **Fixed:** 1.0.2: Space also goes to a plug-in window with a blinking text caret in it (`GetGUIThreadInfo`: this thread's caret in the focus window or a child): a framework that draws its text boxes inside one window of its own shows where typing goes with the system caret. Different from the plan: `DLGC_WANTCHARS` alone is no text box (such frameworks answer it for their whole editor, so Space would never play or stop from one; item131's test says so); the caret is what tells typing apart (src/plugdock.rs). Test: `item131_space_goes_to_plugin_text_fields` (a JUCE class with a caret is a text field, without one it is not).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the caret ignored the test fails. Left for a real machine: a JUCE plug-in's text box on Windows, to see that it shows the system caret while typing (if it doesn't, Space there still plays).
- **Found:** 2026-12-08, commit `6557d8fc` (medium `/code-review` of the sixth fix batch, 0.25.4-0.25.8)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: undoing `caret ||` in `is_text_field` (plugdock.rs:1629) fails item131's test; the caret check itself (`caret_blinks_in`, plugdock.rs:1152) is untested and asks about the foreground thread (#870)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #870
- **Re-checked:** 2026-12-14, still present (plugdock.rs:1609) (max review of 78cddadd..de21ae5e)

`src/plugdock.rs:1608` (`is_text_field`, item 131's fix) knows only Win32 Edit/RichEdit/WinForms fields or `DLGC_HASSETSEL`; JUCE plug-ins (many VST3s) draw their text boxes inside one window of their own, so typing a preset name with a space starts or stops playback and the space never arrives.

**Fix:** also hand Space to an editor whose window answers WM_GETDLGCODE with DLGC_WANTCHARS, or note the limit. **Test:** `is_text_field` with a JUCE class and DLGC_WANTCHARS; a real JUCE plug-in check.

### - [x] 921. Several effect knobs go past what craft plays (Medium)

- **Status:** Fixed in part
- **Fixed:** 2026-12-30, 1.7.1: the dialogs of craft's versions end where craft's effects do (`fxcraft::top`: Multiband splits, DeEsser frequency, threshold and reduction, flanger Width, Scientific order, noise Reduce By, Guitar Suite cabinet), and the dialog tells about a stored value past them (delay times and attacks too). The Classic versions keep 1.4.0's ranges. Test: `tests_fxcraft::issue921_knobs_end_where_crafts_effects_do`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `4f34854b` (medium `/code-review` of c4e65a13..4f34854b, effects and audio; cycle 1 of 3)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `d75881b24`: the knobs and notes that were fixed hold (new test `issue921_the_dialogs_knobs_stop_where_craft_does`), but three knob ends still play as another setting and nothing says so. (1) Parametric Equalizer, the gain bar and a stored value: goes to +40 dB (`src/equi.rs:482`), plays +30 (`src/fxcraft.rs:133`), so a 1.4.0 session at +40 is 10 dB quieter; fix: let `output` take a top of 40 here, the rest goes to the gain after the effect already. (2) Chorus/Flanger Rate: goes down to 0.02 Hz, plays 0.05. (3) Analog Delay time: goes down to 1 ms, plays 5. Fix for both: end craft's knob there and add a note for lower stored values (`notes`, `src/fxcraft.rs:487`, knows upper ends only). Failing test, ignored until then: `issue921_no_knobs_end_is_left_out_without_a_word`.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan above
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/fxcraft.rs:208`: Several knobs still go past what craft plays, so part of their travel does nothing and older settings change. Multiband Low/Mid goes to 2000 Hz (craft stops at 1000), Mid/High to 16000 (8000), Output Gain to 24 dB (18); also DeEsser frequency 16000 (12000) and Max Reduction 40 (24), flanger Width 20 ms (4.7), Scientific Filter order 16 (12), noise Reduce By 60 dB (40), and delay times stored over 2000 ms.

**Failure:** A 1.4.0 session with Multiband splits at 1500 Hz and 12 kHz plays with splits at 1000 Hz and 8 kHz while the dialog shows 1500 and 12000.

**Fix:** Give craft's versions craft's ranges in the dialogs and tell the user when a stored value is cut. **Test:** the failure above, failing without the fix.

### - [x] 965. A seek while a track worker is late can play the new place through the effects from before an edit (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.4: the flush asks one rule, `Shared::can_flush`: no worker busy and no sync owed. The frame's catch-up, the waker and a seek (`flush_outside`, which then owes the flush too) all go by it; the waker's own check is gone. Test: `tests_review::issue965_a_flush_waits_for_the_sync_owed_with_it`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/engine.rs:356` (#956's fix, brings #856 back): `catch_up_owed` calls `sync_mix_chains_with`, which now returns early and leaves the sync owed when `ready.unknown` is set. `catch_up_flush` on the next line still runs and clears `flush_owed`, the only thing keeping the transport silent.

**Failure:** A worker is late while a multitrack session plays. The person changes a rack and seeks, so both a sync and a flush are owed. On the next frame `ready_owed` finds the workers busy, and they finish before `top_up` takes the lock. The sync is put off again but the flush is made, so audio callbacks play the new position through the old chains until a later frame makes the sync.

**Fix:** In `catch_up_owed`, return without flushing while `mix_sync_owed` is still set, as `waker_step` does; best is the check inside `catch_up_flush`, one rule for both callers. **Test:** the #956 test with a flush owed too: nothing plays before the sync is made; failing without the fix.

### - [x] 966. A value a lane has already left can still be played when the slot has a second lane or its rack is edited (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.5: nothing is put back any more: a refused lane is still owed and set anew on the next block, wherever it is by then, so a value it has left is never sent, and every lane of the effect goes into one request (#973). Test: `tests_fxcraft::issue966_a_refused_value_is_not_sent_later`, `issue973_two_slow_lanes_of_one_effect_both_follow`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.4: a value whose rebuild is refused is taken back out of the played copy, which so holds only what was asked for or plays. Test: `tests_fxcraft::issue966_a_refused_value_is_not_sent_later` (through `render_mix`: a second lane, and an edit of the rack).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `6abeb74b`: taking the refused value back out makes a second slow lane of the same effect stand still.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #973
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/session.rs:4390`: `render_mix` writes the lane's value into `entry.0` before asking for a rebuild. If the rebuild is refused and the lane then returns to `auto_last`, the `continue` skips it, so the refused value stays in `entry.0`. The next `automate` of another lane on that slot, or `ChainCache::due` (which copies lane values from `entry.0`), sends that value to the processor.

**Failure:** A rack Convolution Reverb has lanes on Room Size and Mix. Room Size goes 100, 20 (build requested), 100 (taken in place, build dropped), 20 (refused, the dropped build is still out), then 100 and holds. `auto_last` is already 100, so the lane is skipped and `entry.0` keeps 20. When the Mix lane next moves, a room of 20 is built and faded in, and stays until the Room Size lane moves again.

**Fix:** Put the old value back in `entry.0` when `request_rebuild` refuses (no allocation), so `entry.0` always holds what was asked for or played. **Test:** through `render_mix`, two lanes on one slot with the steps above, and the same with a rack edit in place of the second lane; failing without the fix.

### - [x] 967. An old Bit Crusher lane in Hz that goes down to 50 Hz or lower loses the effect once a Rate Divide is set (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.5: a lane drawn in Hz stays in Hz only while it has those keyframes (#974). Test: `tests_fxcraft::issue967_an_old_rates_lane_stays_in_hz`, `issue974_an_old_rates_lane_drawn_anew_is_one_of_divides`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.4: the value no longer says the unit. A lane drawn on the old rate keeps its name (`sample_rate`), and while it plays the entry is driven in Hz (`played_rack`), down to 0 Hz; the keyframes are not converted, so Undo has nothing else to put back. An old lane without keyframes takes the Rate Divide's name and range. The rule "over 50 is Hz" is gone. Test: `tests_fxcraft::issue967_an_old_rates_lane_stays_in_hz` (8000 to 0 Hz, two device rates, Undo).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `6abeb74b`: the lane's old label stays when its keyframes are replaced, so new Rate Divide values are played as Hz.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #974
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/craftfx.rs:207` (#955's fix): `crush_hz` treats a value in the `rate_divide` entry as Hz only above 50, but a lane made on the old `sample_rate` entry has the range 0 to its value (`auto_params_with` finds no range for that name). Its lowest keyframes are then read as divides.

**Failure:** An older session has `sample_rate` 8000 with a lane that sweeps from 8000 down to 0. The person moves Rate Divide in the dialog, which renames the entry to `rate_divide`. The sweep crushes harder down to divide 50, stays there until 50 Hz, then runs the divide back from 50 to 1: at the bottom keyframe the sound is not rate-reduced at all. Before, 0 Hz played as divide 50.

**Fix:** Tell the lane's unit apart by something other than the value: convert the lane's keyframes to divides when the entry is renamed (one undo step puts both back), at the session's rate, or keep a mark that the entry is still driven in Hz. Simplest that is right wins; remove what it makes needless. **Test:** a lane 8000 to 0 before and after Rate Divide is set, and Undo; failing without the fix.

### - [x] 973. Two slow lanes on one effect: the second stands still while the first moves (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.5: `render_mix` sets every due lane of an effect first and makes one request for them all; a refused one is still owed and nothing is put back, so #966 stays solved without a rule of its own. Nothing is allocated. Test: `tests_fxcraft::issue973_two_slow_lanes_of_one_effect_both_follow` (Effects menu and rack FFT Filter, both lanes moving), `issue966_a_refused_value_is_not_sent_later`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/session.rs:4453` (#966's fix): a refused value is now always taken back out of `entry.0`, so the first lane's next request no longer carries the second lane's newest value. The first lane always asks first when the builder is free, so the second is refused on every block.

**Failure:** A track has an FFT Filter with lanes on `points.1.1` and `points.2.1`, both sweeping 0 to -30 dB over 5 s. Point 2 stays at 0 dB for the whole sweep, then jumps when lane 1 stops. An export uses `update_offline` and follows both lanes, so it sounds different from playback.

**Fix:** Gather all of a slot's due lane values into the copy, then make one request for the slot, and put the values back only if that request is refused (nothing allocated). #966 must stay solved. **Test:** through `render_mix`, two slow lanes moving together: both are heard while they move; failing without the fix (the #966 test's second lane is `mix`, which is taken in place).

### - [x] 974. New keyframes on an old Bit Crusher's rate lane are played as Hz when they were written as Rate Divide values (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: lanes without keyframes follow their setting again, whatever it is (#987). Test: `tests_fxcraft::issue987_an_empty_lane_reaches_its_settings_value`, `issue974_an_old_rates_lane_drawn_anew_is_one_of_divides`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.5: one rule in one place (`Session::name_empty_lanes`, after every edit): a lane without keyframes takes the setting's name and range of now; `set_automation`, which replaces all keyframes, asks for it between clearing and drawing. A 1.7.3 session whose lane has the old name but only values a Rate Divide can have is read as divides (a lane in Hz that never left 1 to 50 Hz is taken for one too: the file cannot tell them apart). The Show Envelopes menu and `get_automation` name a drawn one in Hz as that. Test: `tests_fxcraft::issue974_an_old_rates_lane_drawn_anew_is_one_of_divides`, `issue974_the_menu_names_a_lane_for_what_it_holds`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `30732606`: other empty lanes no longer follow their setting's range.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #987
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/session.rs:1887` (#967's fix): the unit goes by the lane's stored label, but that label is only refreshed in `rack_set`, and only for lanes that are empty at that moment. Lanes emptied later, or refilled through `set_automation`, keep `sample_rate` and its 0-8000 range.

**Failure:** An old session has a drawn `sample_rate` lane and the person sets Rate Divide to 2. The assistant reads `automatable`, which lists `fx.0.p.1` as `rate_divide`, 1 to 50, and calls `set_automation` with [[0, 20], [1, 7]]. `env_target` keeps the old label, so 20 Hz and 7 Hz are played: divide 50 throughout, the strongest crush. The same happens if the person deletes every keyframe and adds one at the shown value of 2, and with a 1.7.3 session whose empty lane was filled with divides after Rate Divide was set.

**Fix:** One rule in one place: a lane without keyframes takes the setting's present name and range whenever it is about to get one (the lane editor, `set_automation` that replaces all, recording), and when a session opens. A lane that still has its old keyframes stays in Hz, and what the lane shows (name, range, values) must say so. **Test:** each way of the failure above, failing without the fix.

### - [x] 987. An automation lane without keyframes keeps an outdated range after its setting is raised past it (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.7: lanes without keyframes still follow their setting, at each undo step (#989), and where a setting's own range is not known the lane's is only ever widened (#988). Test: `tests_fxcraft::issue987_an_empty_lane_reaches_its_settings_value`, `issue988_a_lane_drawn_anew_keeps_its_values`.
- **Fixed before, in part:** 2026-12-31, 1.7.6: every effect lane without keyframes takes the name and range of its setting after each edit (`Track::refit_lanes`, called for every change of a rack by `Session::touch`); the rule for an old rate in Hz stays for lanes with keyframes. Test: `tests_fxcraft::issue987_an_empty_lane_reaches_its_settings_value`.
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `e4f77a5c`: a lane redrawn by an assistant can lose its larger range, and the refit now runs on every edit (#989).
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #988
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:721` (#974's fix): the removed `refit_empty_lanes` refreshed the name and range of every empty lane on each rack change; `rename_rate_lanes` does so only for lanes whose label ends in `sample_rate`.

**Failure:** Settings without a known range (imported or missing plug-ins) get 0 to max(1, value). The person shows such a lane while the setting is 0.5 (range 0..1), then raises the setting to 5. The lane stays 0..1, so drawn keyframes cannot reach the setting's own value; `set_automation` clamps 5 to 1, while `automatable` tells the assistant 0..5.

**Fix:** `name_empty_lanes` refreshes every empty effect lane, called from `rack_set` too as before 1.7.5; the rule for old rates stays for lanes with keyframes only. **Test:** the failure above, failing without the fix.

### - [x] 989. Dragging a clip can stutter when a session has automation lanes without keyframes (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.8: nothing is refitted any more, in a drag or at its end: a lane without keyframes has no name or range of its own; they come from its setting where they are needed (`Track::lane_look`) and become the lane's at its first keyframe (`settle_lane`). Test: `tests_fxcraft::issue989_a_clip_drag_looks_at_no_settings`, `issue1000_undo_brings_no_old_range_back`.
- **Fixed before, in part:** 2026-12-31, 1.7.7: lanes without keyframes are refitted once per undo step (`App::session_push`) and when a session opens, no more by `Session::touch` in each frame of a drag; each looks up only its own setting (`Effect::auto_range`). Test: `tests_fxcraft::issue989_a_clip_drag_looks_at_no_settings` (a real clip drag with ten empty lanes on a plug-in with 2,000 settings).
- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `171ea241`: an undo or redo no longer refits lanes without keyframes.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #1000
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: other than the plan: the plan named the places that refit one by one (a rack set, a lane made or shown, its last keyframe gone). Each of them ends in an undo step, so the refit stands there once, and a new place cannot be forgotten. A redraw by an assistant or a script still refits by itself, as it makes several edits in one step.

`src/session.rs:1251` (#987's fix): `touch` calls `refit_empty_lanes`, which calls `auto_params()` once per empty effect lane. `touch` runs on every frame of a drag, and `auto_params` turns a built-in effect into JSON or searches a plug-in's whole parameter list for each parameter.

**Failure:** The person ticks ten envelopes of a plug-in with 2,000 parameters and draws nothing in them. Each frame of a clip drag runs ten `auto_params()` calls of about 2,000 x 1,000 string compares, on the interface thread. For a VST3 plug-in not found while the scan is unfinished, `locate_vst3` also reads the plug-in list file from disk on each call.

**Fix:** Refit only where it can matter: in `rack_set`, when a lane is made or shown, when its last keyframe goes, and when a session opens; `touch` does it no more. Look up only the one setting, not all of them. **Test:** a clip drag's edits make no `auto_params` call (a counter under `cfg(test)`), and each of the places named refits; failing without the fix.

### - [x] 995. Redrawing a lane of AudioCraft's own effects can cut its keyframes to a smaller range (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: one more keyframe on a lane that has some is not cut to its old guessed range either (#1001). Test: `tests_fxcraft::issue1001_a_drawn_lane_grows_to_its_settings_range`.
- **Fixed before, in part:** 2026-12-31, 1.7.8: every setting of AudioCraft's own effects whose name says nothing or too little about its range has its knob's (`Effect::knob_range`), and a redraw may go back to where the lane went before. Test: `tests_fxcraft::issue995_a_lane_reaches_where_its_knob_does` (it also looks through every effect for a setting whose range is a guess).
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `f3feffe0`: a script's single keyframe on a lane that already has keyframes is still cut to the old guessed range.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #1001
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: `set_effect` takes the same ranges, so an assistant can now set these settings as far as their knobs go. The gains of the Parametric Equalizer's number boxes (typed values up to 96 dB) keep the usual range of a gain, widened to the value now.

`src/dsp.rs:1043` (rest of #988): `auto_range` reports every built-in setting's range as its own (`true`), but `param_range` widens a guessed range by the value now. Settings whose name it does not know, such as the Multiband Compressor's `thr_low`, `thr_mid` and `thr_high`, get only min(0, value) to max(1, value).

**Failure:** A Multiband Compressor's low threshold is at -40 when its lane is shown, so the lane is -40..1 with keyframes down to -40. The threshold is later set to -18. The assistant calls set_automation on fx.0.thr_low with [[0,-40],[1,-20]]: `build_env` stores -18 and -18, and the call reports success. The same happens when the person clears the lane and draws it again.

**Fix:** Give these settings their real ranges (the ones their knobs have; look for every built-in setting that falls to the guess, with a test that lists them), and see #998 for the rest. **Test:** the failure above, failing without the fix.

### - [x] 998. An empty lane gets a wrong, wider range when its plug-in is missing or not scanned yet (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: a lane that was first shown before its plug-in was scanned is saved with the plug-in's range too (#1002). Test: `tests_fxcraft::issue1002_a_saved_lane_has_its_plugins_range`.
- **Fixed before, in part:** 2026-12-31, 1.7.8: a lane without keyframes has no name or range of its own; they come from its setting where they are needed (`Track::lane_look`) and become the lane's at its first keyframe (`settle_lane`). Only while nobody knows how far the setting goes is it the range kept with the lane, widened to the value now. Test: `tests_fxcraft::issue998_a_lane_keeps_its_range_while_its_plugin_is_not_found`.
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `f3feffe0`: an empty lane first shown before its plug-in was scanned keeps 0..1 in the saved session.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #1002
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: other than the plan: what a file holds for an empty lane is not ignored while its plug-in is not found: it is the only place that remembers the setting's own range. A file of 1.7.7 that holds a range grown too wide keeps it only as long as the plug-in is missing. That values are kept inside the plug-in's own range when they are sent was so already (the CLAP and VST3 hosts clamp them, craft's plug-ins sanitize them).

`src/session.rs:733` (#988's fix): `refit_lanes` joins the lane's range with `range_by_value`, which always includes 0 to 1.

**Failure:** A hosted plug-in's setting has the range -60..-10 and an empty lane saved with it. The session is opened where the plug-in is not scanned yet, with the setting at -20: the lane becomes -60..1. A keyframe drawn at the top is 1 instead of -10. As the lane now has keyframes, it is not refitted when the plug-in is found, and out-of-range values are sent to it.

**Fix:** One rule for #994, #995 and #998 to #1000, which removes the refitting: a lane without keyframes has no name or range of its own. They are worked out from its setting where they are needed (drawing the lane on screen once per frame and lane, the first keyframe, `automatable`, `set_automation`), and are stored with the lane only from its first keyframe on. The range is the setting's own where it is known, else the usual one by name, widened to hold the setting's value now; with an unknown range, values an assistant or a script gives for a redraw widen it too and are never cut to a guess. What a file holds for an empty lane is ignored. `refit_lanes` then stays for old Bit Crusher rate lanes at loading only, or goes. Mind older versions opening the saved file, the undo comparison (`content_fp`) and #967, #974, #987 to #989, which must stay solved. Here: while the plug-in is not found, a lane that was saved with the setting's own range may be drawn in that one; and values are kept inside the plug-in's own range when they are sent. **Test:** the failure above, failing without the fix.

### - [x] 999. An empty lane on a setting of unknown range only ever grows (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: a value far too large that an assistant or a script gave is forgotten with its keyframes (#1006). Test: `tests_fxcraft::issue1006_a_lane_forgets_the_range_its_keyframes_gave_it`.
- **Fixed before, in part:** 2026-12-31, 1.7.8: see #998: the range is worked out from the value now each time, and a value that came and went is not kept with the lane. Test: `tests_fxcraft::issue999_an_empty_lane_shrinks_again`.
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `f3feffe0`: a lane that got one far too large value from an assistant or a script keeps the wide range.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #1006
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:733` (#988's fix): each undo step keeps the largest range the setting ever had, even after the setting goes back down.

**Failure:** The person shows an empty lane on a missing plug-in's setting at 0.5 (range 0..1), types 5000 by mistake, then 0.5 again. The lane stays 0..5000, so values between 0 and 1 cannot be drawn. The wide range is also saved with the session.

**Fix:** See #998. **Test:** the failure above, failing without the fix.

### - [x] 1000. After Undo or Redo an empty lane can keep an outdated name and range (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.8: see #998: nothing is stored that Undo or Redo could bring back. Test: `tests_fxcraft::issue1000_undo_brings_no_old_range_back` (the range, the keyframes drawn, and the names on screen).
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:978` (#989's fix): `set_hist_state` calls `touch`, which no longer refits, and `restore_session_hist` does not refit either.

**Failure:** A session opens before its plug-in is found, so an empty lane is recorded as 0..1 in the "Open Session" step. The plug-in is found, and the next edit refits the lane to 20..20000. Ctrl+Z: the lane is 0..1 again. A keyframe clicked into it gets a value of at most 1, and the setting plays at 1 Hz or less.

**Fix:** See #998: with nothing stored there is nothing to go out of date. **Test:** the failure above, failing without the fix.

### - [x] 1001. A script's keyframe on a lane with keyframes is still cut to an old guessed range without a word (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: a drawn lane grows to the knob's own range, not to a value typed past it (#1017); the rule is in one place, the docs of `AutoParam`. Test: `tests_fxcraft::issue1001_a_drawn_lane_grows_to_its_settings_range`, `issue1017_a_typed_value_does_not_stretch_a_drawn_lane`.
- **Note:** first fixed in part: 2026-12-31, 1.7.9: with every keyframe a lane gets, from a script, an assistant or the mouse, its range grows to as far as its setting goes, where that is known; never for an old Bit Crusher's lane in Hz (`Track::settle_lane`, one rule for all of them). In a drag it grows when the button is let go, as the scale would change under the pointer. Test: `tests_fxcraft::issue1001_a_drawn_lane_grows_to_its_settings_range` (a script, a plug-in found since, a lane in Hz, a click, a drag and its Undo, the Add tool).
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `a45fe16db`: the knob's range widened by the setting's value now is stored with the lane.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1017
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:3236`, `op_add_keyframe` (rest of #988 and #995): `make_room` widens only when the setting's range is unknown. For a lane with keyframes `lane_look` gives the stored range, also when the setting's real range is known to be wider.

**Failure:** A session saved by 1.7.7 has a Multiband Compressor `thr_low` lane of -18..1 with one keyframe at -18. A script adds the keyframe [2.0, -40]: it is stored as -18 and reported as added, though the knob goes to -60. The same on a lane drawn at 0..1 while its plug-in was not scanned, once the plug-in (20..20000) is found.

**Fix:** When a lane with keyframes gets another one, from a script, an assistant or the mouse, and the setting's range is known (`Own` or `Knob`), widen the lane's range to it first; never for an old Bit Crusher lane in Hz. **Test:** the failure above, failing without the fix.

### - [x] 1002. An empty lane first shown before its plug-in was scanned gets a wrong, narrow range in later sessions (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: how far a plug-in's setting goes is saved with lanes that have keyframes too (#1016). Test: `tests_fxcraft::issue1016_a_lane_remembers_how_far_its_plugin_goes`.
- **Note:** first fixed in part: 2026-12-31, 1.7.9: a session file, and a backup, say how far its plug-in lets the setting of a lane without keyframes go (`Track::for_file`, on the copy that is written). Test: `tests_fxcraft::issue1002_a_saved_lane_has_its_plugins_range`.
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `a45fe16db`: a lane that has keyframes when it is saved does not get the plug-in's range for later.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1016
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:802`, `lane_for` (rest of #998): the range kept with an empty lane is written only when the lane is made. Made while the plug-in is unknown, it stays 0..1 in the file for good.

**Failure:** The person ticks an envelope of a VST3 plug-in before the scan ends (0..1 is kept). The plug-in is found (20..20000) and the session saved. Next time it opens before the scan with the setting at 200: the lane is drawn as 0..200, and a keyframe clicked at the top is 200 instead of 20000. That keyframe makes 0..200 the lane's own range.

**Fix:** When a session is written, put the setting's own range (`Reach::Own`) with its empty lanes on the copy that is written, so that neither Undo nor the unsaved mark changes. The lane widening of #1001 then mends a lane drawn meanwhile. **Test:** the failure above, failing without the fix.

### - [x] 1003. Redrawing a lane can let values through that playback used to cut, which can be suddenly loud (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: what was cut when it played is stored as it played, and every other curve stays as it is (#1013; `curves::keep_played`, which replaces `keep_within`). Test: `tests_fxcraft::issue1003_a_grown_lane_lets_nothing_through_it_cut_before`, `issue1013_a_keyframe_changes_nothing_beside_it`.
- **Note:** first fixed in part: 2026-12-31, 1.7.9: the values from before a redraw count as they were played, cut to the lane's old range. The same where a lane grows by one more keyframe (#1001): what was cut stays cut, a curve bent past the range too (`curves::keep_within`). Test: `tests_fxcraft::issue1003_a_grown_lane_lets_nothing_through_it_cut_before`.
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `a45fe16db`: growing a lane's range can flatten a curve that was never cut.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1013
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: one more way in was found: since 1.7.8 a lane whose range in the file is no number got one as far as any keyframe there (#994). It has its setting's range now, where that is known.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:3210`, `op_set_automation`: the lane is widened by the old keyframes' raw values, but playback cuts those to the lane's own range (`bake_within`), and a session file may hold anything.

**Failure:** A damaged or hand-edited session has an Amplify `gain_db` lane of -40..24 with a keyframe at 140, which plays at +24 dB. The assistant reads the lane (it shows 140), moves another keyframe and sends the list back. The lane becomes -60..140 and plays at +140 dB: `safe_value` lets up to 150 dB through.

**Fix:** Cut each old value to the old lane's own range before widening, so only what the lane really played counts. **Test:** the failure above, failing without the fix.

### - [x] 1004. Some settings of AudioCraft's own effects reach less far than in 1.7.7 (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: a setting goes as far as its name says and as its knob goes, inside what is safe (`Effect::full_range`). Test: `tests_fxcraft::issue1004_no_setting_reaches_less_far_than_its_name_says` (every setting of every effect, and the DeHummer's Q at 2 as an assistant sets and draws it).
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/dsp.rs:1093`, `knob_range` (#995's fix) replaces the usual range (`usual_range`) instead of joining it. Cut now: DeHummer Q below 5 and Notch Q below 1 (0.1 before), Noise Gate Threshold and Floor above 0 dB, Compressor makeup below -20 dB, Speech Leveler Max Gain below 0 and Gate above -20 dB, and others where the knob is the narrower one. The changelog speaks only of going further.

**Failure:** A script sets the DeHummer's `q` to 2 with set_effect, or draws a `q` lane down to 2. 1.7.7 kept 2; now it becomes 5, and the same script gives another sound.

**Fix:** Join the two ranges (inside `safe_value`), as `knob_range`'s own comment says. **Test:** for every built-in setting the range holds 1.7.7's usual range and the knob's, but where `safe_value` says otherwise.

### - [x] 1006. A lane on a setting of unknown range drawn by an assistant or a script still only ever grows (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: the second range of a lane means one thing, how far its setting goes as last known, and is kept up to date (#1016). Test: `tests_fxcraft::issue1006_a_lane_forgets_the_range_its_keyframes_gave_it`, `issue1016_a_lane_remembers_how_far_its_plugin_goes`.
- **Note:** first fixed in part: 2026-12-31, 1.7.9: a lane on a setting of unknown range that is widened to the values given keeps the range from before beside it (`AutoParam::before`), and has it back when its keyframes go. Test: `tests_fxcraft::issue1006_a_lane_forgets_the_range_its_keyframes_gave_it` (drawn anew and cleared, also in a session saved in between).
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `a45fe16db`: once the plug-in is known, a lane widened by a wrong value forgets its real range.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1016
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: other than the plan: not a mark but the range from before is kept, as a plug-in's own range saved with the lane (#998) would be lost with a mark. It is written only for a lane that was widened, and an older AudioCraft opens such a file and ignores it. A lane that 1.7.8 widened already keeps its range until the plug-in is found.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:3206` (rest of #999): `make_room` widens the lane to the values given and `settle` stores that. The next redraw, or the lane after a clear, starts from the stored range.

**Failure:** A plug-in is missing and its setting is at 0.5. The assistant sends 5000 by mistake, then the right values between 0 and 1. The lane stays 0..5000, also when the person clears it: the curve lies flat on the bottom and no keyframe between 0 and 1 can be placed with the mouse. It is saved with the session.

**Fix:** A redraw starts from the range the lane had without the values given before. Simplest that is right: what is kept with a lane says whether it is the setting's own range or was only widened by values, and the second kind is forgotten when all keyframes go (with older versions still opening the file). If that takes more than a few lines, say so and leave this one open: it is rare. **Test:** the failure above, failing without the fix.

### - [x] 1013. Adding a keyframe can flatten curves already on the lane that were never cut (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1040 did the rest. Test: `tests_fxcraft::issue1013_a_keyframe_changes_nothing_beside_it` (random lanes, which now also compares the curves to the new keyframe with how they are drawn).
- **Note:** first fixed in part: 2027-01-01, 1.8.2: #1029 did the rest.
- **Note:** first fixed in part: 2027-01-01, 1.8.1: the rule for a lane's range is written once, in the docs of `AutoParam`, and a keyframe more changes nothing of what plays beside it: a curve that stays inside the old range is left alone, one that leaves it is stored as it played (`curves::keep_played`). Test: `tests_fxcraft::issue1013_a_keyframe_changes_nothing_beside_it` (1,500 random lanes, every way in, saved, opened and cleared), `issue1013_a_curve_that_was_never_cut_stays`.
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: the curves beside a new keyframe are cut although they never left the range.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1040
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `0c241d045`: a script's keyframe on a stretch stored as played is a spike in it (and the Add tool leaves the wrong keyframes selected, #1030).
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1029
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the random test found one more cause. A curve was thinned to straight lines first and cut to the lane's range after, so a keyframe anywhere could move the cut part by a few percent of the range. It is cut first now (`curves::bake_within`). So a curve that leaves its lane's range plays exactly as it is drawn and cut, up to a few percent other than in 1.8.0; every other lane plays bit for bit the same.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/curves.rs:179`, `keep_within` (#1001's and #1003's fix) cuts each Bezier handle's end to the old range. A handle may point past the range while the curve itself stays inside. It happens whenever `settle_lane` widens a drawn lane: by a click, the end of a drag, the Add tool or a script.

**Failure:** An Amplify `gain_db` lane of an older session has the range -40..20 and two keyframes at 0 dB whose handles between them rise by 25 dB: the curve peaks at 18.75 dB and plays uncut. The person adds a keyframe elsewhere, the range becomes -60..24, the handles are cut to 20, and the untouched curve now peaks at 15 dB. #1003's test checks only that nothing gets louder.

**Fix:** One rule for #1013 to #1017: **adding a keyframe never changes how the rest of the lane plays.** When the range grows, leave every stretch alone whose curve stays inside the old range; where a curve really leaves it, store that stretch as it was played (baked and cut). **Test, for all five:** many random lanes (curves, holds, handles past the range, old ranges, damaged ranges, known and unknown settings), each given a keyframe by every way in (mouse, Add tool, script, assistant), saved, opened and cleared: what plays outside the changed stretch is the same as before, within the baking tolerance, and the range holds all keyframes and is finite.

### - [x] 1014. An old Bit Crusher lane in Hz with a damaged range plays at 50 Hz or less (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: the unit is checked in one place for all callers (`Track::lane_setting`): a lane in Hz never takes the range of divides, and gets one that holds its keyframes. Test: `tests_fxcraft::issue1014_a_damaged_lane_in_hz_stays_in_hz`.
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:799`, `lane_look` takes the setting's known range for a drawn lane whose own range is no number, without looking at the unit; `settle_lane` checks the unit only for `reach`, after `was` has become 1..50 already.

**Failure:** A damaged session has the lane "Bit Crusher: sample_rate" with keyframes at 8000 and 4000 and "max": 1e39, on an effect that has a Rate Divide now. Opening it stores 1..50 and keeps the Hz label: both keyframes are cut to 50 and play as 50 Hz. 1.7.8 made the range 1..8000 and played the lane as drawn.

**Fix:** For a drawn lane in another unit than its setting (`is_old_rate` of the two labels differs), the range comes from its keyframes. Put the unit check in one place (`lane_setting`) for all callers. **Test:** the failure above, failing without the fix.

### - [x] 1015. A damaged session with a `before` range that is no number opens, but can't be opened again once saved (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: #1028 did the rest, and #1026 and #1027 the two repairs that did harm.
- **Note:** first fixed in part: 2027-01-01, 1.8.1: every number of an opened session is one: both ranges of each lane, keyframes, curve handles, rack levels, tempo, lane height, fade shapes, and each effect's settings (one that is none is that setting's default). Test: `tests_fxcraft::issue1015_a_damaged_session_opens_again_once_saved` (each number of a full session in turn too large, opened, saved and opened).
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `0c241d045`: the settings of an effect kept from an imported session are not repaired (and two repairs do harm, #1026 and #1027).
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1028
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the test found about 60 kinds of numbers with the same fault, most of them from before 1.7.9, all repaired where the session is opened. So nothing is left to check when it is written.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:181`: `before` is read from the file and never checked; `repair_lanes` looks only at `min` and `max`, and `settle_lane` keeps the old `before`. JSON writes infinity as null, and `check_session_parts` then refuses the whole `tracks` part.

**Failure:** A damaged or hand-edited .acsession has a drawn lane on a missing plug-in's setting with "before": [0, 1e39]. It opens without a word. The person saves, and the file holds "before": [0.0, null]. The next open fails with "This session holds parts this version of AudioCraft cannot read, so it was not opened". An empty lane with an infinite `min` or `max` on a missing plug-in has the same problem, from before 1.7.9.

**Fix:** When a session is read, every lane's ranges are made finite, drawn or empty, in `repair_lanes`. What is written is checked as well: no number in a session file may be infinite or NaN (find the other fields that can be, with a test that saves a session full of odd values and opens it again). **Test:** the failure above, failing without the fix.

### - [x] 1016. A lane with keyframes forgets how far its plug-in's setting goes, and is wrong once cleared in a later session (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: the range kept beside a lane (`AutoParam::reach`, in the file `before` as ever) is how far the setting goes, as last known. It is written for every lane on a plug-in's setting, and used only while nobody knows it and the lane is empty. Test: `tests_fxcraft::issue1016_a_lane_remembers_how_far_its_plugin_goes`.
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:838` (rest of #1002 and #1006): `for_file` writes the plug-in's range only for empty lanes, and `settle_lane` sets `before` to None when the range is known, although min..max still holds the old wrong values.

**Failure:** While a plug-in is missing, an assistant sends 5000 by mistake to a setting of 1..50: the lane is 0..5000, `before` 0..1. The plug-in is found, the person adds a keyframe (`before` is dropped) and saves. Next time the session opens before the scan ends and they clear the lane: it is 0..5000, and values between 1 and 50 can hardly be placed with the mouse. In the same way a lane drawn at 0..1 before the scan goes back to 0..1, not 1..50.

**Fix:** Let the second range kept with a lane mean one thing: how far the setting goes, as last known. It is brought up to date whenever that is known (on the copy that is written, drawn lanes too), and is used only while nobody knows it. See #1013. **Test:** the failure above, failing without the fix.

### - [x] 1017. A lane with keyframes can get a far too wide range that stays after its setting goes back (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: `Reach::Knob` is the knob's own range; the value now counts only for a lane without keyframes and its first one (`Setting::shown_range`). Test: `tests_fxcraft::issue1017_a_typed_value_does_not_stretch_a_drawn_lane`.
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:838` (from #1001's fix): `Reach::Knob` is the knob's range widened to the setting's value now, and `settle_lane` stores that with every keyframe added.

**Failure:** A Parametric Equalizer band's gain has a lane of -60..24 with keyframes. The person types 96 into the gain box, clicks one more keyframe into the lane and sets the gain back to 0. The lane is -60..96 for good and saved so: its keyframes are squeezed, and the mouse can place +96 dB. 1.7.8 left a drawn lane's range alone.

**Fix:** A drawn lane grows to the knob's own range, without the value now; the value counts only for an empty lane and its first keyframe. See #1013. **Test:** the failure above, failing without the fix.

### - [x] 1026. Opening a damaged session can make a plug-in's automation lanes drive the wrong settings (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1039 and #1042 did the rest: the mark for a setting that is not set is gone as soon as the plug-in is there. Tests: `tests_fxcraft::issue1026_a_damaged_setting_keeps_its_place`, `issue1042_a_damaged_setting_is_what_its_plugin_plays`.
- **Note:** first fixed in part: 2027-01-01, 1.8.2: a plug-in's setting that is no number keeps its place, so each lane stays on its own setting. Where the plug-in is known and the session holds no state of it, it gets the plug-in's default; else the place is marked as not set (`plugins::NOT_SET`) and never sent to the plug-in, which plays what its state says. Test: `tests_fxcraft::issue1026_a_damaged_setting_keeps_its_place`.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: a running plug-in keeps the last value when its setting goes back to not set (and the stand-in is shown and stored as the value, #1042).
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1039
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: other than the plan: with a saved state not the default, because the state holds the value the person had set.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/dsp.rs:476`, `sanitized` (#1015's fix) removes a plug-in's setting that is no number from the list, but lanes name a setting by its place in that list (`fx.0.p.N`). `craftfx::save_value` states the rule this breaks: none may leave the list (#929).

**Failure:** A plug-in has the settings cutoff 1e39, resonance 0.3 and level 0.5, and a lane on `fx.0.p.1` (resonance). On opening, cutoff is removed: the lane drives level with resonance's keyframes, a lane on p.2 drives nothing, and saving makes it permanent.

**Fix:** Keep the entry: the plug-in's default when its info is known, else a finite value that is marked or chosen so that it is not sent as the person's own (say which and why). **Test:** the failure above, failing without the fix.

### - [x] 1027. A damaged keyframe that played as silence now plays at full level (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1041 did the rest. Test: `tests_fxcraft::issue1041_every_band_is_repaired`.
- **Note:** first fixed in part: 2027-01-01, 1.8.2: a keyframe or curve handle that is no number is stored as it played (`session::sanitize_loaded` through `curves::keep_played`), so what played as silence stays silent and what played at the top stays there. A level of minus infinity is the lowest one, a level that is no number at all 0 dB; an effect's setting of minus infinity is its knob's lowest, and plus infinity the highest only where more is not louder (thresholds, frequencies), else the default. Test: `tests_fxcraft::issue1027_a_damaged_number_gets_no_louder`.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: an EQ band past the default effect's bands still goes from minus infinity to 0 dB.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1041
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the test found one more: between an infinite keyframe and a curved one the lane plays "no number", which is the lowest value, up to the next keyframe; that is kept too.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:1248`, `sanitize_loaded` (#1015's fix) makes every keyframe value that is no number 0.0, and 0 is 0 dB on the track volume, the Master volume, rack levels and gain lanes. Before, playback cut minus infinity to the lowest value.

**Failure:** A session file has a track volume keyframe [5.0, -1e39]. 1.8.0 played it as -96 dB; 1.8.1 opens it as 0 dB, so a silent passage is suddenly loud, and saving keeps it. In the same way a Mute lane's 1e39 played as muted and is unmuted now.

**Fix:** An infinite value becomes the end of its envelope's range on its side (-96 dB for volumes, the lane's min or max), as it played; NaN becomes what playback made of it before. Look at the other fields made finite for the same mistake (handles, rack levels, gains): none may get louder than it played. **Test:** each envelope and level with both infinities, never louder than before.

### - [x] 1028. A damaged effect kept from an imported session still makes the saved session impossible to open (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: the settings of an effect kept from an imported session are repaired with the rest: one that is no number is 0, and its place is kept. Tests: `tests_fxcraft::issue1026_a_damaged_setting_keeps_its_place` and `issue1015_a_damaged_session_opens_again_once_saved`, which now has such an effect.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/dsp.rs:474` (rest of #1015): `sanitized` returns early for `Effect::Plugin` and `Effect::Imported` but repairs only the first.

**Failure:** A .sesx or a hand-edited .acsession holds an unknown effect with a setting of 1e39. It opens as `Imported`, the person saves, and the file holds ["x", null]. The next open is refused with "This session holds parts this version of AudioCraft cannot read".

**Fix:** Repair its settings too, keeping their places (#1026), and put one into #1015's test. **Test:** the failure above, failing without the fix.

### - [x] 1029. A script's keyframe on a curve that leaves the old range becomes a narrow spike (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1040 did the rest: the handles beside the new keyframe are shortened together, and only as far as the curve needs. Tests: `tests_fxcraft::issue1029_a_keyframe_on_a_cut_curve_is_no_spike`, `issue1040_a_keyframe_leaves_the_curves_beside_it`.
- **Note:** first fixed in part: 2027-01-01, 1.8.2: the stretches beside a new keyframe are played as they come out with it, and never stored as the old curve played without it (`curves::keep_played` and `Track::settle_lane` know the new keyframe). Their handles reach no farther than the old range and the new value. The same for a script, the Add tool, a click and a drag. Tests: `tests_fxcraft::issue1029_a_keyframe_on_a_cut_curve_is_no_spike`, and the random `issue1013_a_keyframe_changes_nothing_beside_it` covers that stretch too.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: the curves beside a new keyframe are cut although they never left the range.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1040
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/mcp.rs:3269`, `op_add_keyframe` (from #1013's fix): `settle_lane` runs first, and `keep_played` stores that stretch as many close keyframes; the new one then goes between two of them. The random test leaves that stretch out (`if !beside`).

**Failure:** An Amplify gain lane has the old range -40..20 and keyframes at 0 s and 4 s whose curve bends past 20 dB. A script adds [2.0, -30]: the lane plays about +20 dB with a dip of a few milliseconds instead of a move down to -30 dB and back. 1.8.0 kept the two keyframes as neighbours.

**Fix:** The stretch that gets the keyframe is not stored as played: its two own keyframes stay its neighbours, for every way in (script, assistant, mouse, Add tool), and the curve to the new one never goes louder than the old range let it unless the new value itself does. **Test:** the random test covers that stretch too.

### - [x] 1039. A playing plug-in keeps the last value when its setting goes back to not set (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: a playing plug-in whose setting is not set again gets its saved state loaded again, or the setting's default without one (`PluginProc::set`), which is what a fresh one plays. Test: `tests_fxcraft::issue1039_a_setting_not_set_again_plays_as_in_a_fresh_one`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/plugins.rs:617` (from #1026's fix): `PluginProc::set` skips settings marked `NOT_SET`, so the running instance keeps what it was sent last, while an export builds a fresh one.

**Failure:** A damaged session's plug-in has a saved state and cutoff 1e39, which opens as not set. During playback the person moves cutoff to 0.9 and presses Ctrl+Z: playback stays at 0.9, the dialog shows the default, and the export plays the saved state's value. The same when a lane on that setting is removed.

**Fix:** Together with #1042: get rid of the mark as early as possible. Once the plug-in is there, ask the instance with its saved state loaded what the setting is, and put that value into the list (without an undo step or the unsaved mark); the mark stays only while the plug-in is missing. If hosts here can't read a value back, load the saved state again when a setting goes back to not set. **Test:** on a live `PluginProc` against a fresh one, with the tests' stand-in plug-in.

### - [x] 1040. Adding a keyframe still flattens the curves beside it that never left the range (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: the handles beside a new keyframe are left as they are where the curve itself stays in the lane's old range (and the new value), however far they point; else both are shortened by one factor, as far as the curve needs (`curves::pull_in`). Test: `tests_fxcraft::issue1040_a_keyframe_leaves_the_curves_beside_it`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/curves.rs:239`, `keep_played` (rest of #1013 and #1029) cuts every handle beside the new keyframe whose end lies past the old range. It looks neither at whether the curve leaves the range nor at the shortening of a handle longer than its stretch (`controls`).

**Failure:** An Amplify gain lane of an older session has the range -40..20 and keyframes at 0 dB at 0 s and 10 s with handles of 25 dB: the curve peaks at 18.75 dB. The person clicks a keyframe on the line at 5 s: both handles are cut to 20 dB, and the curve beside the new keyframe is lower than before; in a drag it jumps on release. A handle of 3 s and +50 dB on a stretch that is now 1 s long plays as +16.7 dB, but is cut first and then plays as +6.7 dB.

**Fix:** Cut a handle only when the curve of that stretch, as it is played, leaves the range, and only as far as needed. **Test:** the random test also compares these stretches with 1.8.0's result (the same keyframes and handles in a wide range) wherever the curve stays inside.

### - [x] 1041. An EQ band past the default effect's bands still goes from minus infinity to 0 dB (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: every band is repaired: one past those a new effect has is as the first one of its list. Test: `tests_fxcraft::issue1041_every_band_is_repaired`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/dsp.rs:544`, `sanitized` (rest of #1027) walks the default effect's settings (10 graphic bands, the standard parametric bands). Later bands fall through to `fill`, which gives them the default's first value.

**Failure:** A damaged session holds a 30-band Graphic Equalizer whose band 25 is -1e39. It opens at 0 dB, so a band that was cut as far as it goes passes at full level, and saving keeps it.

**Fix:** Walk the effect's own list and take a band's range from the same field of the first one. **Test:** 20 and 30 bands and a long parametric list, the last one at both infinities, never louder than before.

### - [x] 1042. A plug-in's setting that is not set is shown at its default, and a keyframe stores that (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: when a session opens, and after a scan for plug-ins, the plug-in says with its saved state loaded what such a setting is, and that value takes the mark's place, in the undo steps too, without an undo step or the unsaved mark (`plugins::settle`, `App::scan_plugins`). While the plug-in is missing the value is unknown: no line in the lane, Add is greyed out, and the assistant and scripts get none. Test: `tests_fxcraft::issue1042_a_damaged_setting_is_what_its_plugin_plays`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/dsp.rs:1211`, `plugin_value` (from #1026's fix) shows the default (or 0) although the plug-in plays the value in its saved state. The lane's Add tool and the first click on its line take that value.

**Failure:** A damaged session's plug-in has cutoff 0.2 in its saved state, default 1.0, and 1e39 in the list. Cutoff plays at 0.2, the lane and the dialog show 1.0. The person presses Add Keyframe, which should keep the sound: a keyframe at 1.0 is stored and the filter jumps open.

**Fix:** See #1039. While the value is unknown, show it as unknown and make no keyframe from it. **Test:** the failure above, failing without the fix.

## Interface (38: 25 Medium, 13 Low)

### - [x] 940. Clear All Solos and Mute / Unmute All Tracks ignore track groups (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: Clear All Solos and Unmute All Tracks clear the groups' own solo and mute too, and which of Mute / Unmute it is follows what the mix plays. Test: `tests_groups::issue940_all_solos_and_mutes_count_the_groups`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/commands.rs:2346`: Clear All Solos and Mute / Unmute All Tracks ignore track groups. `track.solo_clear` clears only each track's own `solo`, and `track.mute_all` (line 2327) reads and writes only each track's own `mute`, while the mix plays the group's flags too (`track_mute_solo`).

**Failure:** A group is soloed. Multitrack > Track > Clear All Solos runs and logs an undo step, but every track outside the group stays silent. In the same way, with a group muted, Unmute All Tracks leaves the group's tracks silent.

**Fix:** Clear `solo` on every `track_groups` entry in `track.solo_clear`; clear group mutes when unmuting all, and base `any_on` on `track_mute_solo()`. **Test:** the failure above, failing without the fix.

### - [x] 941. Dropping a file on a group's header makes a new track at the bottom (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: every drop (from outside, from the Files panel, a dragged clip) asks `tgroups::drop_place`: over an open group's header the group's first track on screen, over a folded one nothing (and it says so), a new track only below the last row. Test: `tests_groups::issue941_a_file_dropped_on_a_group_header_stays_with_the_group`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/ui_multi.rs:5412`: Dropping a file on a group's header row makes a new track at the very bottom of the session. The drop looks the pointer up in `lane_rects`, which hold only track rows, and any miss falls back to `lane_rects.len()`, meaning 'new track'. `multitrack_drop_target` (line 316) does the same for files dropped from outside the app.

**Failure:** A session has a group at the top and ten tracks below. A file is dragged from the Files panel and released over the group's header row. No drop preview is shown there, yet a new track 11 appears off screen with the clip on it.

**Fix:** Treat a miss as 'new track' only when the pointer is below the last row; over a group header, use the group's first shown member, or refuse the drop. **Test:** the failure above, failing without the fix.

### - [x] 942. Dragging picked clips up or down can put some on folded tracks (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). The drag counts those tracks only; a clip of the unit on a track off screen keeps its track. Test: `tests_groups::issue942_a_dragged_unit_skips_the_tracks_off_screen`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/ui_multi.rs:4893`: Dragging several picked clips up or down can put some of them on tracks folded out of sight. The Move drag shifts every clip in the crew by the same number of track places (`otrk + dtrack`), and folded tracks still count as places.

**Failure:** Tracks 1 and 2 are in a folded group. Clips on tracks 0 and 3 are both picked, and the one on track 3 is dragged down to track 4. The clip from track 0 lands on track 1, inside the folded group: it vanishes from its row and plays through another track's fader and effects.

**Fix:** Work out the shift over visible rows only (tracks with height in `tgroups::rows`), or refuse a row for which `track_folded` is true. **Test:** the failure above, failing without the fix.

### - [x] 943. Paste and other commands act on a folded group's hidden first track (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). Paste, Duplicate, Add Below, Group, Move and Delete Track, Match Clip Loudness and the volume automation commands are refused with the reason (`refuse_off_screen`); the Insert commands take the next track on screen. Hidden tracks are treated the same, and a take recorded on a folded track is not selected. Test: `tests_groups::issue943_nothing_lands_on_a_track_off_screen`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:3517`: After a click on a folded group's header, Paste puts the clip on a track you cannot see. The click makes the group's first folded member the current track, and only four commands call `refuse_folded`. Paste, Insert into Multitrack (`add_clip_at`, line 6096; the insert loop, line 5970), Duplicate Track (`commands.rs:2091`) and Add Track Below (2151) still act on it. Group Tracks (`commands.rs:2237`) pulls that one member out of its group.

**Failure:** Fold a group, click its header, press Ctrl+V: the clip goes onto the hidden first member and only shows as a tiny block in the folded row. With Duplicate Track, a hidden copy starts playing on top of the original, doubling its level.

**Fix:** Call `refuse_folded` in these paths, or open the group first. **Test:** the failure above, failing without the fix.

### - [x] 944. Clicking an open group's header also picks its hidden tracks, so Delete removes them (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). The header picks those tracks only, and tracks hidden after they were picked are let go (`let_go_off_screen`). Test: `tests_groups::issue944_a_group_header_never_picks_hidden_tracks`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/ui_multi.rs:3375`: Clicking an open group's header also picks its hidden tracks, so Delete removes tracks that are not on screen. The click puts every member's id into `picked_tracks` without checking `hidden`. `pick_track` (line 411) skips hidden tracks for exactly this reason.

**Failure:** A group has three tracks, one of them hidden with the eye in the Tracks panel. Click the group's header and press Delete: all three tracks are deleted, including the hidden one with its clips.

**Fix:** Filter the members with `!t.hidden`, and use the same filter for the header's `picked` highlight at line 3245. **Test:** the failure above, failing without the fix.

### - [x] 945. Fit all tracks can blow up the heights of folded tracks (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). Only the open tracks on screen are scaled. Test: `tests_groups::issue945_fit_leaves_the_tracks_off_screen_alone`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/ui_multi.rs:1376`: Double-clicking the vertical navigator to fit all tracks can blow up the folded tracks' heights. The factor `k` is now worked out from the visible open tracks only, but it is applied to every track. When every group is folded, `open` falls back to 1 and `k` is in the hundreds.

**Failure:** All tracks are in folded groups and the navigator is double-clicked: every track's height becomes 600. When a group is opened, each track fills most of the window. `keep_heights_out_of_undo` writes the new heights into every undo step, so Ctrl+Z cannot bring the old ones back.

**Fix:** Scale only the tracks that were counted (row height above 0 and not minimized), and do nothing when none is. **Test:** the failure above, failing without the fix.

### - [x] 946. Delete can remove automation keyframes that were folded out of sight (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: picked keyframes on a track off screen are let go before any edit and on every frame (`forget_unseen_keys`), whatever folded or hid the track. Test: `tests_groups::issue946_delete_leaves_keyframes_off_screen_alone`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/tgroups.rs:274`: Delete can remove automation keyframes that were folded out of sight. `set_group_folded` lets go of clips, gaps and picked tracks so that 'Delete never removes what is out of sight', but the picked keyframes live in `multi_drag.key_sel` and are kept. `key_layer` drops them only when the envelope no longer exists, which folding does not cause.

**Failure:** Pick keyframes in a member track's volume lane, fold the group with its arrow, then press Delete. Picked keyframes come first in the Delete handling, so `delete_selected_keys` removes them from the folded track, and the volume automation changes unseen.

**Fix:** After any fold (arrow, Alt+click, both fold commands), clear `key_sel` when its target is a folded track or one of its clips. **Test:** the failure above, failing without the fix.

### - [x] 948. Dropping several files can put the later ones on folded tracks (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: `Session::on_screen` is now the one rule for the tracks on screen (not hidden, not folded). Dropped files and Insert Files share one helper (`insert_path`) that goes on to the next of them, or a new track. Test: `tests_groups::issue948_several_files_skip_the_tracks_off_screen`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/layout.rs:1224`: Dropping several files on a track can put the later ones on tracks folded out of sight. Each further file goes to `track += 1`, the next place in the list, and folded members count as places. Insert Files does the same (`filecmds.rs:1545`).

**Failure:** Track 0 stands above a folded group holding tracks 1 and 2. Three audio files are dropped from Explorer onto track 0. The first lands there; the second and third land inside the folded group, over whatever those tracks already hold.

**Fix:** Step to the next track that has a row on screen (not hidden, not `track_folded`), or make a new track when there is none. **Test:** the failure above, failing without the fix.

### - [x] 949. The Track EQ graph in the track header is blank for some equalizer settings (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: one `fxcraft::response` draws every equalizer curve (track header, Track EQ window, effect dialog). Test: `tests_fxcraft::issue949_the_small_equalizer_draws_every_curve`
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/ui_multi.rs:1113`: The small Track EQ graph in the track header is blank for some equalizer settings. `mini_eq` returns without drawing when `fxcraft::response` gives None, and since 1.7.1 that happens for every setting kept on AudioCraft's original equalizer (`kept_original`). The big editor falls back to `fxextra::response` (`equi.rs:508`), but this graph does not; before this change it drew every band itself.

**Failure:** A track's EQ has a Notch band, a second high-pass or a sixth peak. With the headers in the EQ view, the header shows no curve at all, as if the EQ did nothing, while the Track EQ window shows the curve and the sound is filtered.

**Fix:** Use the same fallback as `equi::parametric`, ideally through one shared function. **Test:** the failure above, failing without the fix.

### - [x] 957. Several files put on new tracks land in the order they finish loading (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.3: every file waits in one list (`place_waiting`), and one for a new track also waits for those given before it and for their Sample Rate Mismatch question. The new tracks are made in the order of the files, and a file that can't be read leaves no empty track (its own place for each, the plan's example, would have left one). Audio opened together with a session follows the same rule. Test: `tests_groups::issue957_new_tracks_are_in_the_order_of_the_files` (Insert Files and a drop: one read late, one already open, one that asks), `tests_groups::issue957_an_unreadable_file_holds_nothing_back`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6080`: Several files dropped below the last track, dropped on the last track, or added with Insert Files land on new tracks in the order they finish decoding, not in the order given. `insert_path` hands every file past the last track the same `NEW_TRACK` marker, and `add_clip_at` turns it into a track only when that file's import ends (two decode at once, `imports.rs` MAX_DECODES). Before the #948 fix each file had its own place (n, n+1, n+2), so the order held. `issue948_several_files_skip_the_tracks_off_screen` only counts clips per track, so it misses this.

**Failure:** Multitrack > Insert Files into a session with no tracks (or a drop below the last track) with 01-long.flac, 02-short.wav, 03-short.wav. 02 finishes first and becomes Track 1, 03 becomes Track 2, 01 becomes Track 3. In 1.7.1 they were Tracks 1, 2, 3 in the order chosen. A file that is already open, or one that waits for the Sample Rate Mismatch question, is also placed out of order.

**Fix:** Give each further file its own place (for example `tracks.len()` + k, or a reserved order used at landing), and check which file is on which track in the test. **Test:** the failure above, failing without the fix.

### - [x] 960. A file AudioCraft holds as an Offline placeholder is not inserted, and nothing says so (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.4: a file held as Offline is read again when it is dropped, inserted or opened with others (`file_to_place`). Still not there: it is left out and the status bar says so, from the Files panel too; the assistant's add_clip gets an error. A waiting file follows a relink to a file already open. Test: `tests_groups::issue960_an_offline_file_put_into_the_session`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6076`: `insert_path` finds the placeholder with `file_at`, so it never calls `open_path`, which would read the file into the placeholder. `place_waiting` then holds the file for as long as it is in `offline`. Before 1.7.3 a clip was made at once.

**Failure:** A session opens while `D:/kick.wav` is missing, so it gets an Offline placeholder. The person puts the file back and drops it on track 2: no clip appears, nothing is read and the status says nothing. If the media is relinked much later, a clip suddenly lands on track 2 with an undo step of its own. If Relink points the clips at another open file, `close_file` removes the placeholder and the waiting drop is lost.

**Fix:** In `insert_path`, start the import when the id is offline and not pending (as `open_path_with` does), and drop the waiting entry with a message when that import fails. **Test:** an offline placeholder whose file is back, dropped and inserted; and one whose file is still missing (message, nothing waiting); failing without the fix.

### - [x] 961. Files already read are lost when the session is switched or unused media closed while they wait behind a slow one (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: a file left out leaves its track, so Redo brings back no track that was removed for it, and nothing else changes (#978). Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.5: files go on the tracks made for them when they are inserted, by the track's id (#969), stay with their session, and a relink from another session reaches them (#971). A file whose track was deleted, or whose insert was undone, waits as long as an undo step has that track. Test: `tests_groups::issue961_a_late_file_goes_on_its_own_track`, `issue961_the_track_of_a_file_left_out`, `issue961_waiting_files_stay_with_their_session`, `issue971_a_relink_reaches_the_sessions_put_aside`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.4: no file waits for another: each lands as soon as it is read, and the earlier ones still being read remember the new track they go before, which keeps the order. The files on their way are kept with their session when it is switched away and land when it is back, and closing unused media leaves them open. The second list (`mismatch_queue`) is gone. Test: `tests_groups::issue961_waiting_files_stay_with_their_session`, `issue961_a_late_files_new_track_goes_where_it_can`, `issue957_new_tracks_are_in_the_order_of_the_files`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `30732606`: redo brings back an empty track for a file that can no longer arrive.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #978
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `6abeb74b`: a file waiting for a session put aside is still lost when it is relinked from another session.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #971
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6077` (#957's fix): ready files sit only in `pending_placements`, where they were placed at once before. Switching or parking the session clears that list, and Close Unused Media closes the waiting files because no clip uses them yet.

**Failure:** Insert Files puts a 2-hour FLAC and nine short WAVs on new tracks. The nine are read in a second but wait for the FLAC. The person switches to another open session and back: none of the ten is in the session, where 1.7.2 had already placed the nine. Close Unused Media during the wait closes the nine files, and `place_file` then returns silently for each.

**Fix:** Better than making files wait: give each file its place when it is inserted (its order kept), so a ready file lands at once and in the right order. If they must wait: count files in `pending_placements` and `mismatch_queue` as used in `close_targets`, and keep the list with its session in `park_session`. **Test:** both failures above, failing without the fix.

### - [x] 962. Waiting files are put into the session while the Save Changes question about it is up (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.4: `place_waiting` does nothing while the Save Changes question is up; the files land after the answer when the session stays, and go with it when it closes. Test: `tests_groups::issue962_no_file_lands_behind_the_save_question` (Cancel and Close).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:2655`: `tick_imports` calls `place_waiting` every frame, and neither it nor `place_file` checks `question_up()` when the rates match. Files still being read could already do this; #957's fix also holds back files that are ready, so many more can land then.

**Failure:** Five files go on new tracks and the first is slow to read. The person closes the session and the Save Changes question shows. The first file finishes, and all five clips are added with five undo steps behind the question: the rule at `question_up` says nothing is inserted into the session the answer is about.

**Fix:** Return early from `place_waiting` while `question_up()` is true; the files land after the answer when the session stays. **Test:** a file that finishes while the question is up, with Cancel and with Close; failing without the fix.

### - [x] 969. A held track knob or fader can jump to another track when a late file lands (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: the width of a new track no longer goes by whether something was changed on it (#975). Test: `tests_groups::issue975_a_new_track_is_as_wide_as_its_file`, `issue969_a_held_control_stays_with_its_track`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Fixed before, in part:** 2026-12-31, 1.7.5: the cause is gone: files put on new tracks have them at once, in their order, as one undo step, and each lands on its own by the track's id, so no track comes in between others later (`Place::New`, the order kept in `land` and the wait for the drag are removed). A track whose file is left out goes again if nothing was done with it. The track headers, group headers, borders and Mixer strips (their faders too, which went by their place on screen) are known by the track's id, so a track an assistant adds takes nothing over either. Test: `tests_groups::issue969_a_held_control_stays_with_its_track` (header volume, Mixer fader, border, name), `issue957_new_tracks_are_in_the_order_of_the_files`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `30732606`: a stereo file plays in mono when its new track was touched while the file was read.
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #975
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6110`: `place_waiting` only waits for `multi_drag.drag`. The knobs in the track headers and the Mixer's faders and pan knobs are not in it, and their egui ids come from a counter over the track rows (`new_child` with no salt, `ui_multi.rs:2456`, and `strip`), so a track put in above shifts them all by one. Typing in a track's name field has the same problem.

**Failure:** Insert Files puts slow.flac and three short WAVs on new tracks. The three land at once and slow.flac is still being read. The person drags the volume knob of the third file's track; slow.flac arrives and its track goes in before theirs, so the held knob's id now belongs to the second file's track. The rest of the drag changes that track's volume and records it as 'Track Volume'.

**Fix:** Remove the cause for #969 and #970 together: make the new tracks at once, in the order of the files, when they are inserted or dropped (one undo step), and let each file land on its own track by the track's id (`Place::On`) when it is read. No track is then ever put between others later, so `Place::New { before }`, the order kept in `land` and the wait for the drag can go. Mind: a track made for a file that cannot be read, is left out at the Sample Rate Mismatch question or is closed goes again if it is still empty and untouched; mono or stereo is set when the file lands, if nothing else is on the track; Undo of the insert while files wait; a session switched or closed meanwhile. Also give each track header and mixer strip an id from the track's id, as an assistant's edit can still add a track during a drag. **Test:** a knob held while the slow file lands, and a track name being typed; failing without the fix.

### - [x] 971. A file waiting for a session put aside is lost when it is relinked from another session (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.5: a relink to an open file goes through one step for every open session: its clips, its undo steps and the files on their way into it. `parked_uses` counts those files, so none is closed under a session put aside, and the length check counts every session's clips. Test: `tests_groups::issue971_a_relink_reaches_the_sessions_put_aside`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/relink.rs:315` (#960 and #961): `relink_file` only rewrites `self.pending_placements`, not the `parked[..].waiting` lists, and then closes the placeholder. `parked_uses` does not look at `waiting`, so `close_file` lets it go.

**Failure:** kick.wav is an Offline placeholder that session B also uses. The person drops kick.wav into session A, and it is read again. While it is read they switch to B and use Relink Media to point kick.wav at a file that is already open. The placeholder closes. Back in A, `place_waiting` finds no file for the waiting entry and removes it: no clip and no message.

**Fix:** Rewrite `waiting` of every parked session in the same loop, and have `parked_uses` count waiting files. Look at the parked sessions' own clips and undo steps in the same place too. **Test:** the failure above, failing without the fix.

### - [x] 972. Insert into a new session asks about a mismatch with the session just made for that file (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.5: a session made for a file still being read takes the file's sample rate and bit depth when it lands, as long as nothing else is in it; also with Insert Files and from the Files panel when no session is open. With something else in it by then, the question comes. Test: `tests_groups::issue972_a_session_made_for_a_file_is_in_its_format`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `6abeb74b` (medium `/code-review`, cycle 5: 1.7.4's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6018`: with a file still being read, `insert_into_session_now` makes the session at the placeholder's 48000 Hz and 32-bit, and `place_file` then compares the real format with it. A file that is already read goes in with no question.

**Failure:** Open a long 44.1 kHz 16-bit WAV and, while it says Importing, choose Insert into > New Multitrack Session. When the file is read, the question says it is 44100 Hz and the session is 48000 Hz. Choosing the first button (Convert) resamples the person's file for a session that has nothing else in it. Cancel leaves an empty session.

**Fix:** Let an empty, untouched session made for the file take the file's rate and bit depth when it lands, with no question. **Test:** the failure above, and one with another clip added meanwhile (then the question is right); failing without the fix.

### - [x] 975. A stereo file plays in mono when its new track was changed while the file was being read (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: a track made for a file is stereo until the file goes on it, and becomes mono only then, for a mono file on a track with nothing on it yet. So whatever was changed on the track meanwhile, a stereo file is heard in stereo, and a track the person made mono stays mono. Simpler than the plan's mark for the track: `Waiting` keeps one yes or no (`new_track`) in place of a copy of the whole track. Test: `tests_groups::issue975_a_new_track_is_as_wide_as_its_file`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6193`: the track is made from the one-channel placeholder, so it starts mono, and `land` only corrects `stereo` when `is_as_made` finds the whole track untouched apart from its height.

**Failure:** Insert Files puts a long stereo FLAC on a new track. While it is read, the person turns the track's volume knob or types a name. The track stays mono and the stereo file is summed to mono in playback and export with no message.

**Fix:** A small mark on the waiting entry ("the track's width follows the file") is enough: on landing, a track made by the insert that has no clips yet takes the file's width, whatever else changed, unless the person set mono or stereo themselves. **Test:** the failure above, failing without the fix.

### - [x] 976. Answering the Sample Rate Mismatch question after its track is gone changes another clip's speed (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: the answers do their work only while the file can go in (`App::asked_about`: it is read and its track is in the session), and Keep as it is changes the very clip that was put in (`land` gives its id), not the selected one. The question closes when its track goes, and comes again when an Undo or Redo brings the track back. Test: `tests_groups::issue976_an_answer_for_a_track_that_is_gone_changes_nothing` (all three answers, in the frame the track goes and after it).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6191`: `land` returns without placing anything when the track is missing, but the "Keep it as it is" answer (`dialogs.rs`, answer 3) goes on to edit `s.selected_clip`, taking it for the clip just landed.

**Failure:** A 44.1 kHz file on its own new track raises the question in a 48 kHz session where clip A is selected. Ctrl+Z removes the new track. "Keep it as it is" inserts nothing, but clip A gets a new speed and length and a "Keep Sample Rate" step. With the other answers the file is converted, or the session's rate is changed, for a file that is not inserted.

**Fix:** `land_asked` returns the id of the clip it placed, and nothing further is done when there is none; the question closes when its track goes, before any answer can convert the file or change the session. **Test:** the failure above, failing without the fix. All three answers.

### - [x] 977. A second file put on a track still waiting for its first can play in mono or leave the track empty (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: with #975 and #978: the track stays and is stereo until a file is on it, so the second file is heard in stereo. (If that one is mono the track stays stereo, which sounds the same.) Test: `tests_groups::issue975_a_new_track_is_as_wide_as_its_file` (its last case).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6204`: `leave_out` returns early because another file is on its way to the track, and the `made` record goes with the removed entry; the second entry has `made: None`.

**Failure:** slow.flac waits on new track T, and the person drops b.wav (stereo, still being read) onto T. slow.flac fails to decode and T stays, still mono, so b.wav is summed to mono when it lands.

**Fix:** With #975's mark kept for the track and not for the one file (whichever file lands first on it sets the width), and #978's change, this needs nothing of its own. **Test:** the failure above, failing without the fix.

### - [x] 978. Redo brings back an empty track for a file that can no longer arrive (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: AudioCraft never removes a track by itself: a file that cannot be read, is offline, was closed, or whose question was closed leaves its new track, empty, and the status names the file and says that its track stays. `leave_out`, `is_as_made`, the copy of the track as made and the wait for a drag are gone. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`, `tests_groups::files_go_where_they_belong_whatever_happens_meanwhile`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6201`: when the insert was undone and the file then fails or is closed, `place_waiting` calls `leave_out`, which drops the waiting entry but finds no track in the live session to remove. The later undo step still holds that track.

**Failure:** Insert Files with a slow file, then Ctrl+Z while it is read. The file turns out to be damaged. Redo restores the "Insert Files" step: an empty track appears and nothing says why.

**Fix:** One change for #978 to #981: AudioCraft never removes a track by itself. A file that cannot be read, is closed or is left out at its question leaves its new track where it is, empty, and the status (or the message shown already) names the file and says that its track stays. `leave_out`, `is_as_made`, the kept copy of the track (`made`) and the wait for a drag before removing then go. Redo then brings back what the step held, as any redo does; the failure was already told when it happened. **Test:** the failure above, failing without the fix.

### - [x] 979. A file that fails to read throws away the person's Redo steps (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: with #978: no track is removed, so there is no step that cuts Redo. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6210`: `leave_out` calls `session_push("Remove Empty Track")` from the frame loop, which cuts off the history after the current step.

**Failure:** The person inserts a slow file, moves a clip, and presses Ctrl+Z to compare. The slow file then fails to decode: Redo can no longer bring the clip move back, and the next Ctrl+Z only makes the failed file's empty track reappear.

**Fix:** See #978: with no track removed there is no step. **Test:** the failure above, failing without the fix.

### - [x] 981. A file that fails to read closes the Rack Effect window open on another track (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: with #978: no track is removed, so no window is closed. Test: `tests_groups::issue978_the_track_of_a_file_left_out_stays`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6209`: `leave_out` calls `forget_track_windows`, which closes any track's rack window, clears the picked effects and drops a rack drag in progress, now by itself from the frame loop.

**Failure:** The person is adjusting a compressor on track 1 while two files import onto new tracks. One file is damaged; its empty track is removed and the compressor window closes in the middle of the adjustment.

**Fix:** See #978: with no track removed no window needs closing. **Test:** the failure above, failing without the fix.

### - [x] 982. One Undo after inserting several files already read leaves an empty track (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: `place_files` records one Insert Files step for the new tracks and everything that goes in at once (`place_next` puts a file in without a step; one that goes in later gets its own Insert Clip). Test: `tests_groups::issue982_files_inserted_at_once_are_one_step`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/app.rs:6112`: `place_files` makes all the tracks first, then each file lands with its own "Insert Clip" step, so the first step holds every new track and the later ones only their clip.

**Failure:** Three WAVs already open in the Files panel are inserted on new tracks. Ctrl+Z removes the third clip but its new track stays, empty.

**Fix:** The tracks and every file that lands at once are one "Insert Files" step; a file that lands later has its own step. **Test:** the failure above, failing without the fix. One undo takes away tracks and clips, one redo brings them back.

### - [x] 983. A track removed while its border or colour strip is dragged can leave the drag switched on (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.6: one place, at the end of each frame: with no mouse button down and none let go in this frame, every drag of the tracks is over (`MultiDrag::end`, also used when a drag ends and by Undo). What a drag keeps for itself (the clips it takes along, the track it made, the snap line) goes with it. Test: `tests_groups::issue983_a_drag_ends_with_the_button_though_its_track_is_gone` (border and colour strip).
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/ui_multi.rs:4129` (from reading, not seen running): the drag now belongs to the track's id, and `MDrag::TrackH`, `LaneH` and `TrackMove` are cleared only by that same widget's `drag_stopped`.

**Failure:** The person holds the border of track 2 for over 5 seconds, so held assistant edits run (`HOLD_WHILE_DRAGGING`), and one of them deletes track 2. No widget with that id is drawn again, so the drag stays set after release.

**Fix:** In one place, each frame: no mouse button down and no drag ending in this frame means no drag (`MDrag::None`). **Test:** the failure above, failing without the fix.

### - [x] 984. Two tracks with the same id in a session file share their controls (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.7: the ids of a session that is opened are repaired as before, but a bus keeps its id (#992) and no id left over from a deleted clip is given out (#991). Test: `tests_groups::issue984_repeated_ids_in_a_file_are_repaired`, and those of #991 and #992.
- **Fixed before, in part:** 2026-12-31, 1.7.6: a session that is opened gets its ids repaired in one place (`Session::repair_ids`): the later ones of tracks or clips with the same id get a fresh one, a clip stays in its clip group, and new ids come after them all. Test: `tests_groups::issue984_repeated_ids_in_a_file_are_repaired`.
- **Found:** 2026-12-31, commit `30732606` (medium `/code-review`, cycle 6: 1.7.5's fixes)
- **Note:** 2026-12-31, validation (the review session, not the fixer) at `e4f77a5c`: a repeated id that belongs to a bus is changed without the outputs and sends that name it; and the id counter starts one too low (#991).
- **Note:** 2026-12-31: came back after a fix: in the next fix run with the plan in #992
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/ui_multi.rs:2412`: control ids are made from `track.id` alone, but loading an .acsession never checks that track ids are unique: `try_load_session` only takes the highest id, and `normalize_track_groups` repairs group ids only.

**Failure:** A hand-edited or damaged .acsession holds two tracks with id 5. Dragging one fader also drives the other track, typing in one name field types in both, and a file waiting for the second track lands on the first.

**Fix:** Give repeated track ids (and clip ids, if they have the same problem) a fresh id when a session is loaded, in the place that repairs the groups, as each repair of a damaged file. **Test:** the failure above, failing without the fix.

### - [x] 991. After a session is reopened, the first new clip can belong to an old clip group (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.7: when a session opens, what is left of deleted clips in its clip groups goes before new ids are counted (`Session::repair_ids`); while it is open the entries stay, as Undo needs them. Test: `tests_groups::issue991_a_new_clip_is_in_no_old_group` (a deleted group member, and with it a repeated clip id).
- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:1188` (#984's fix): `repair_ids` sets `next_id = top`, and `top` ignores the keys of `groups`, which deleting a clip never removes. Before, the id just above the highest was never handed out. The ids given to repeated clips have the same problem.

**Failure:** Clips 10 and 11 are grouped (group id 12). The person splits clip 11, so the right half gets id 13 and joins the group, then deletes that half. `groups` still holds 13 -> 12 and is saved that way. After reopening, the next clip put on an existing track gets id 13, so it is in the group with 10 and 11: selecting, moving or deleting it takes the other two along.

**Fix:** When a session opens, first drop the group entries whose clip is gone (nothing refers to them), then count every id left, keys included. If undo needs them while a session is open, leave them there. **Test:** the failure above, failing without the fix. With a deleted group member, and with a repeated clip id.

### - [x] 992. Opening a damaged session with a repeated track id can lose a bus's sound (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.7: of tracks with the same id a bus keeps it, the first one where there are two (`Session::repair_ids`), so outputs and sends still reach it. Test: `tests_groups::issue992_a_bus_with_a_repeated_id_keeps_its_sound` (the mixdown is the same as with ids of their own).
- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:1177` (#984's fix): when the later of the two tracks is a bus, it gets a fresh id, but the outputs and sends that name it as "bus:<id>" are not changed. Routing looks for a track with that id that is a bus, so it worked before the repair.

**Failure:** A damaged .acsession has an audio track with id 5, then a bus with id 5 that carries a reverb. Other tracks have output or send "bus:5". The bus becomes id N and the routes show "(missing bus)": the reverb is gone in playback and export, and saving makes it permanent.

**Fix:** The bus keeps the id when only one of the tracks with it is a bus; two buses with one id: the first keeps it, as routing found that one. **Test:** the failure above, failing without the fix. Compare the mixdown before and after opening.

### - [x] 993. A cancelled Sample Rate Mismatch question can come back to close another file's question (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.7: the question holds the waiting file it is about, and the separate `asked` mark is gone: a file whose question closes without an answer is left out right there (`App::closed_unanswered`). Test: `tests_groups::issue993_a_cancelled_question_is_over` (Escape, and closed by AudioCraft).
- **Found:** 2026-12-31, commit `e4f77a5c` (medium `/code-review`, cycle 7: 1.7.6's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/app.rs:6121`: `asking` is read again for each waiting file and does not check which file the question is about. If an earlier file in the list raises its own question in the same pass, the cancelled one looks as if its question were still up.

**Failure:** slow.wav and b.wav go on new tracks and both have another sample rate. b.wav's question comes up; slow.wav finishes meanwhile. The person cancels b.wav. In the next pass slow.wav raises its question, so b.wav stays waiting with no message. If b.wav's track is then removed, slow.wav's question is closed, and slow.wav is dropped as "not inserted" although the person never answered.

**Fix:** Let the question say which waiting entry it is about, and drop the separate `asked` mark: a file is being asked about when the question on screen names it, and one whose question closed without an answer is left out at that moment, where the dialog closes. **Test:** the failure above, failing without the fix.

### - [x] 994. A damaged session's empty automation lane can keep an infinite range and cannot be used (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: the range of every lane, drawn or empty, and the one kept beside it are numbers once a session is open; a lane in Hz gets one that holds its keyframes (#1014, #1015). Test: `tests_fxcraft::issue994_a_lane_without_a_usable_range_is_usable`, `issue1014_a_damaged_lane_in_hz_stays_in_hz`.
- **Note:** first fixed in part: 2026-12-31, 1.7.8: the kept range of a lane without keyframes is not used where its setting has one (#998), nor when it is no number; a lane with keyframes and such a range gets one that holds them when the session opens (`Track::repair_lanes`). Test: `tests_fxcraft::issue994_a_lane_without_a_usable_range_is_usable`.
- **Found:** 2026-12-31, commit `171ea241` (medium `/code-review`, cycle 8: 1.7.7's fixes)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `a45fe16db`: an old Bit Crusher lane in Hz with a damaged range is cut to 1..50.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1014
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/session.rs:733` (#988's fix): `refit_lanes` widens the range with `lo.min(p.min)` and `hi.max(p.max)` without checking the file's own `p.min` and `p.max`.

**Failure:** A damaged .acsession has a lane without keyframes on a missing plug-in's setting, with "max": 1e39, which reads as infinity. `lanes::kind_of` hands an infinite range to the drawing and to keyframes placed by mouse, and set_automation refuses the lane with "has no usable range to automate". (From reading, not run.)

**Fix:** See #998. **Test:** the failure above, failing without the fix.

### - [x] 1005. The lane picker and the lane's tools walk an effect's settings several times per frame again (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: which envelope a lane edits is told without a look at its effect (`lanes::edited_target`), the picker keeps a lane's name with what it kept already (`lane_said`, before `lane_problem_kept`), and the scale a lane was drawn with goes on to the mouse. One look per shown lane without keyframes and frame is left, to draw it. Test: `tests_fxcraft::issue1005_a_frame_looks_once_per_lane`.
- **Found:** 2026-12-31, commit `f3feffe0` (medium `/code-review`, cycle 9: 1.7.8's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Note:** 2026-12-31: the picker's names are kept in the store that was there for `lane_problem`, with the same key; no new one was added.

`src/lanes.rs:322` (`select_combo`) calls `lane_look` for the selected lane every frame, and for a lane without keyframes that runs `Effect::setting`, which turns the whole effect into JSON (#813 had stopped it). `edited` (`src/lanes.rs:121`) does the same only to tell which envelope is edited, so `edited_env`, `edited_env_mut` and `edited_now` each add another look.

**Failure:** A track's lane is open with an empty envelope selected: each frame, a clip drag included, makes about four looks where 1.7.7 made one. For a VST3 plug-in that is not found while the scan runs, a look can read the plug-in list from disk on the interface thread; with several tracks open this can stutter (as #989).

**Fix:** Tell the edited envelope without a look (the target apart from its scale), and make the look once per lane and frame, passed on to what needs it. No new cache. **Test:** count the looks of a drawn frame (`AUTO_PARAMS_CALLS`).

### - [x] 1009. One drag on an automation lane fills the undo list with a step for every frame (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.9: a drag that draws a keyframe on a track's or the Master's lane is one undo step, made when the button is let go. Test: `tests_fxcraft::issue1009_a_drag_on_the_masters_lane_is_one_step`, `issue1001_a_drawn_lane_grows_to_its_settings_range` (a track's lane).
- **Found:** 2026-12-31, by the fixer with #1001's test, in 1.7.8 (and before)
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/ui_multi.rs`, the automation lanes: each frame in which the pointer dragged a new keyframe asked for an undo step "Edit Automation", and each had another value.

**Failure:** The person presses on a lane's line and drags the new keyframe for a second. The History panel gets dozens of "Edit Automation" steps, one Ctrl+Z moves the keyframe back by a few pixels, and older steps fall off the list's end.

**Fix:** Ask for the step when the drag ends, as the other drags do. **Test:** one drag is one step, and one Undo takes the keyframe away.

### - [x] 1010. AltGr with a letter runs the letter's own command (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: #1025 and, for Linux, #1021 did the rest.
- **Note:** first fixed in part: 2027-01-01, 1.8.1: on Windows a key pressed with AltGr held is Ctrl+Alt with that key, for shortcuts and for Space and Enter (`shortcuts::AltGr`, one reader for both places). A symbol typed with AltGr is that symbol where Ctrl+Alt with the key is no shortcut, and never the key it is on. Text fields get the keys as before. Test: `tests_review::issue1010_altgr_with_a_letter_is_not_the_letter`.
- **Found:** 2026-12-31, by the builder while reading craft-libs' changes for 1.8.0 (craft fixed the same in its own runtime); in 1.7.9 and before too
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `0c241d045`: AltGr+Space and AltGr+Enter reach the button clicked last.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1025
- **Note:** 2027-01-01: craft-ui, as updated for 1.8.0, already reads a letter with AltGr as Ctrl+Alt in the window, so there and when a shortcut is recorded this was solved; recording needed no change, and the test holds it (on Windows only: craft-ui goes by the system it is built for). Left were a symbol typed with AltGr over a digit (`[` ran the command of 8) and AltGr+Space (Play).
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/shortcuts.rs:405` (`take_pressed`) and `src/shortcuts.rs:397` (`chord_of_press`, recording a shortcut) read a key press with the modifiers winit gives. On a Windows layout with AltGr (Hungarian, German, Polish...) winit reports a press with AltGr held as having no modifier at all, so AltGr+V is looked up as V.

**Failure:** With no text field active, the person presses AltGr and a letter (a symbol such as `@` or `#` typed without noticing that the field lost the keys, or a shortcut of Ctrl+Alt+letter): the command of the bare letter runs, such as another tool or a marker. A shortcut recorded with AltGr is stored as the bare letter. A shortcut on Ctrl+Alt+letter can't be pressed with AltGr. Read in the code, not tried on a keyboard.

**Fix:** On Windows, while the right Alt key is down (egui reports `Key::AltRight`), read the press as Ctrl+Alt with the same key; keep a symbol the layout types with AltGr as that symbol when nothing is bound to the Ctrl+Alt chord (craft's `Strip::alt_gr_chord` in `vendor/craft-libs/crates/ui-contract` is the model). Text fields keep the keys as now. **Test:** AltRight down and V: no command of V; with a command on Ctrl+Alt+V that one runs; recording gives Ctrl+Alt+V.

### - [x] 1011. Some Hebrew letters could stop the window for good (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.8.0: AudioCraft's `[patch.crates-io]` names craft-libs' patched `skrifa` (and its other patched copies in the build), and `scripts/check-build-files.py` fails when one is missing. Test: craft-libs' own `a_face_without_hinting_instructions_lays_out_a_tall_hebrew_letter`; none in AudioCraft.
- **Found:** 2026-12-31, by the builder with the update of craft-libs; in 1.7.9 and before too
- **Note:** 2026-12-31: known from craft-libs' notes (`vendor/craft-libs/vendor/skrifa/README.craft.md`), not seen in AudioCraft

`Cargo.toml` built egui's text with `skrifa` 0.44.0 from crates.io. Its automatic hinter can circle the outline of a tall Hebrew letter forever, with a TrueType font that has no hinting instructions.

**Failure:** A file, track or marker name with such a letter, drawn with such a font, and the window never answers again.

**Fix:** Build with craft-libs' patched copy. **Test:** craft-libs has one.

### - [x] 1021. On Linux, a symbol or letter typed with AltGr runs the command of the key it is on (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: #1033 did the rest. Test: `tests_review::issue1010_altgr_with_a_letter_is_not_the_letter`.
- **Note:** first fixed in part: 2027-01-01, 1.8.2: off Windows a symbol typed with AltGr is that symbol alone: its own shortcut if it has one, else nothing. A letter or digit with AltGr runs nothing. A right Alt key that is an Alt key is as before. Test: the Linux half of `tests_review::issue1010_altgr_with_a_letter_is_not_the_letter`.
- **Found:** 2027-01-01, by the fixer with #1010's test (its Linux half); in 1.8.0 and before too
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `b7d5a193a`: a symbol that is on the same key as on a US keyboard no longer runs its shortcut with AltGr.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1033
- **Note:** 2027-01-01: what Linux reports for AltGr is from the source of the window library (winit, egui-winit); not tried on a real Linux keyboard with such a layout.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/shortcuts.rs`, `AltGr::read`: only Windows is read anew, as #1010 asked. On Linux AltGr types a symbol without any modifier, and the keymap also tries the digit the key has (`candidates`, for layouts whose digits need Shift).

**Failure:** On a German layout, with no text field active, AltGr+8 types `[`, and the Waveform editor opens, the command of 8. Seen in a test that gives egui such a press; not tried on a keyboard, where a letter with AltGr may do the same.

**Fix:** First see on a Linux desktop what winit reports for AltGr with a digit and with a letter. Then, with AltGr held, a symbol is only that symbol (as on Windows), and a letter runs nothing: Linux has no Ctrl+Alt behind AltGr. **Test:** the Linux half of `issue1010_altgr_with_a_letter_is_not_the_letter` expects it.

### - [x] 1025. On Windows, AltGr+Space or AltGr+Enter can press the button that was clicked last (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: with AltGr held, Space and Enter never reach the button clicked last, also where they run no command. Test: `tests_app::issue1025_altgr_with_space_presses_no_button`, with a focused button.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: craft-ui holds AltGr+Space back from its own controls, but AltGr+Enter pressed the focused button.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/layout.rs:648`, `claim_button_keys` (from #1010's fix): the press is read as Ctrl+Alt+Space, no shortcut is found, and it stays in the input, where egui clicks the focused widget on Space or Enter whatever the modifiers.

**Failure:** On a German or Hungarian layout the person clicks a button that keeps the keyboard focus (one that removes an effect) and presses AltGr+Space: the button runs again. 1.8.0 ran Play. The new test only asserts that the press passes, with no button focused. (From reading: check first whether craft-ui holds such a press back.)

**Fix:** With AltGr held and no text field active, take the press out even when nothing is bound to it. **Test:** the failure above, failing without the fix. With a focused button.

### - [x] 1030. After the lane's Add tool, Delete can remove keyframes that are not selected (Medium)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: the Add tool selects the keyframe it added, and nothing else; a script's set_automation clears the selected keyframes of the lanes, as their numbers can mean others after it. Test: `tests_fxcraft::issue1030_the_add_tool_selects_its_keyframe`.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/lanes.rs:598`: `add_key` may now put many keyframes before the selected ones (`keep_played`). Keyframes are selected by number, and the Add tool's caller (`src/ui_multi.rs:3139`) neither updates nor clears the selection. Before 1.8.1 the slip was one place.

**Failure:** A lane of an older session has a first stretch that bends out of its narrow range. The person selects the keyframe at 10 s, puts the playhead at 12 s and clicks Add. The first stretch becomes 30 keyframes, so the selected number means one of those: Delete removes it, and the keyframe at 10 s stays.

**Fix:** Every way a keyframe comes to a lane ends with the new keyframe selected or nothing selected, in one function they all use. **Test:** the failure above, failing without the fix.

### - [x] 1033. On Linux, a symbol typed with AltGr does not run its shortcut when it is on its US key (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: a symbol is a symbol whichever key it is on. Test: `tests_review::issue1010_altgr_with_a_letter_is_not_the_letter` (`[` on the 8 and on its US key).
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: where AltGr types a character egui has no key for (as – on the minus key), egui reports the key's own symbol, which can't be told from it: its command runs, as in 1.8.1.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/shortcuts.rs:428` (rest of #1021): `symbol` needs the physical key to differ from the typed one. Italian, Spanish and Belgian layouts type `[` with AltGr on the physical `[` key.

**Failure:** On an Italian or Spanish layout on Linux the person has bound a command to `[` and presses AltGr with that key: nothing happens. 1.8.1 ran it. On Windows the same press is dropped when the Ctrl+Alt chord is unbound.

**Fix:** A press whose logical key is a symbol stays that symbol, whatever the physical key. **Test:** the failure above, failing without the fix. With `[` on its own key and on the 8.

### - [ ] 1045. Four more invisible characters are not shown as escapes (Low)

- **Status:** Open
- **Found:** 2027-01-01, commit `d75881b24` (found while the 1.6.0 to 1.8.3 fixes were validated)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`hidden` (#910) leaves out U+1BCA0 to U+1BCA3, the shorthand format controls. (From reading, not tried.)

**Failure:** A script or a name with U+1BCA0 in it looks the same in the Allow window as one without.

**Fix:** Add them. **Test:** in `issue910_every_invisible_character_shows`, failing without the fix; compare the list with Unicode's `Default_Ignorable_Code_Point` once, so no other one is missing.

## Tests and startup (15: 1 Medium, 14 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part, see #862
- **Note:** 2026-12-24: see #624 and #878.
- **Note:** 2026-12-24: see #624 and #862.
- **Note:** 2026-12-24: the event handler is in (#624): what is left is the check on a Mac and the document types in `scripts/build-macos.sh` (see #624).
- **Fixed:** 2026-12-05, commit `8617e7b0`: until AudioCraft receives Finder's open-files event, the macOS bundle no longer declares document types (Finder no longer offers an Open With that opens nothing); the event handler itself is not written yet. Test: none (macOS)
- **Note:** 2026-12-07 21:07 UTC: the fixed part is read: `scripts/build-macos.sh`, which CI's macOS job runs, writes no `CFBundleDocumentTypes`. The open-files event handler stays open.
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the queue part is proven (`handed.extend(take_system_opened())` undone at layout.rs:577 fails issue624's test), but the new Finder handler makes every macOS start abort (#862)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #862
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### - [x] 624. macOS: no handler for Finder's open-files event (the rest of #164) (Low)

- **Status:** Fixed in part, see #878
- **Note:** 2026-12-24: #878's CI step now asks AppKit for the event on both Macs and reports the result (it can't fail the build). Left for a Mac: Open With and the Dock icon open files, AudioCraft running and not; then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Note:** 2026-12-24: the start abort is fixed (#862, winit's delegate kept); files handed over before the window count as given (#875). Left for a Mac: Open With and the Dock icon open files (AudioCraft running and not); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Fixed:** 1.0.2: macOS: an application delegate of AudioCraft's own (`src/finder.rs`, objc2, the versions winit uses) takes `application:openURLs:` and hands the paths to `instance::system_opened`; the next frame opens them with the double-clicked ones. So the files a launch from Finder opens arrive too, AudioCraft makes its event loop itself on macOS (`eframe::create_native`) and sets the delegate before it runs; a window that never showed on that path is still reported as one that could not open (src/main.rs). CI's macOS jobs now start the built app once (`--screenshot --demo`) and keep the picture. Test: `issue624_files_the_system_hands_over_are_opened` (the queue, filled before the window exists, opened by the frame).
- **Note:** 2026-12-24: the fixer's own check, not a validation: with the queue never drained the test fails; the macOS build type-checks here (`cargo clippy --target aarch64-apple-darwin`, clean). Left for a Mac: a file opened with Open With > AudioCraft, and one dropped on the Dock icon, open (AudioCraft running and not running); then `scripts/build-macos.sh` declares `CFBundleDocumentTypes` again.
- **Found:** 2026-12-09, commit `44676c6f` (medium `/code-review` by parts of the 0.29.3-0.29.8 fixes)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `653a1d1a`: macOS starts again (#862); left: proof that AppKit calls the added method, `CFBundleDocumentTypes` (build-macos.sh:73), and a real Mac's Open With and Dock drop with AudioCraft running and not running
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #878
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the queue part is proven, but `finder::install()` replaces winit's app delegate and every macOS launch aborts (#862, High)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #862
- **Re-checked:** 2026-12-14, still present (max review of 78cddadd..de21ae5e)

#164 is Fixed in part: `scripts/build-macos.sh` no longer declares document types, but nothing in `src/` handles the Apple Event that hands over the files Finder opens (`application:openURLs:`), so document types can't be declared again until it exists. #164's text still cites `build-macos.sh:66`, which is gone (a comment at `:72` now).

**Fix:** handle the open-files event (e.g. through winit's macOS hooks) and pass the paths to `open_path`; then declare the document types again. **Test:** needs a Mac: a file opened from Finder opens in AudioCraft.

### - [x] 747. `the_egui_warning_finder_sees_an_id_clash` failed once in a full run (Low, unconfirmed)

- **Status:** Fixed in part, see #868
- **Note:** 2026-12-24: see #868: three more full-order runs, no failure.
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: the test sets what the warning depends on itself: egui's ID-clash warning switched on (`warn_on_id_clash`, on by default only where debug assertions are) and a screen to show it on (the default input had none) (src/tests_app.rs).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run, and a full run of the test program run directly (passed; the direct-run failures noted in earlier cycles were runs of a mutated binary left by the mutation checks). Not reproduced.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's full test runs for 0.36.15 (Windows, `--test-threads=1`)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: by read the test now sets egui's warning switch itself, but Cargo.toml:118 already turned egui's debug assertions on for `cargo test`, so the one failure seen is still unexplained (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_app.rs:4506`: in one of three full runs of the test program the test failed at "a deliberate clash is seen" (973 passed, 1 failed); the run before and after passed, and it passed alone five times out of five. egui's `check_for_id_clash` itself is deterministic, so something the process shares (fonts loaded on another thread, a test before it) may leave the warning's text out of the shapes. Not seen before 0.36.15; the tests added in that round don't touch egui's options or fonts.

**Fix:** Find what the warning text depends on (run the suite in a loop, log the shapes when it fails) and make the test wait for it or set it itself. **Test:** the test passes in 20 full runs.

### - [x] 748. `issue730_the_drag_moves_the_open_window` failed 3 times in about 20 runs, then not in 80 (Low, unconfirmed)

- **Status:** Fixed in part, see #868
- **Note:** 2026-12-24: see #868: three more full-order runs, no failure.
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: a likely cause found: the tests keep their settings (preferences, workspaces, recent files) in `audiocraft-test-config-<process id>` in the temporary folder, and the sweep of old test folders kept this run's own by name. A folder left by an earlier run whose process had the same id (Windows reuses them; "right after an interrupted session") was read as this run's settings, which can move the panels and change which rack a click goes to: in the failures the picks belonged to another rack target when the drag remapped them (the window, remapped in the same call, moved). The sweep now empties this run's own settings folder once, before the run writes there (`prefs::forget_earlier_runs_config`) (src/prefs.rs). Test: `issue748_an_earlier_runs_settings_folder_with_this_id_is_emptied`.
- **Note:** 2026-12-24: the fixer's own check, not a validation: the test fails with the folder kept. Tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; the cause fits the failure (only after an interrupted run).
- **Note:** 2026-12-22: tried to reproduce: 100 runs beside full test runs (all passed; the issue's own test bar), five full runs (passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-20, the builder's mutation checks for 0.36.15 (Windows, the test alone)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: NOT validated: the emptied folder is real, but under `cfg(test)` the tests never read preferences or workspaces from it (prefs.rs:755, workspace.rs:747), and planted leftovers make issue430/issue730 pass anyway; the cause is unknown and the test misses a removed sweep call (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_review.rs` (`issue730_the_drag_moves_the_open_window`): right after an interrupted session, while another test run may have been going on the same machine, the test failed three times in about 20 runs, each time with a rack pick naming another effect: after the drag ["Hard Limiter", "Single-band Compressor"] instead of ["Amplify", "Single-band Compressor"], once after Remove Effect ["Hard Limiter"] instead of ["Amplify"]. Afterwards it passed 80 times out of 80 (30 with a log of the pick after every step, 20 with every core busy). The harness gives egui made-up times, and nothing that changes `rack_picked` reads the clock, so the cause is not known; a pick on the wrong effect is what #532 was about, so it may be a real (rare) app bug.

**Fix:** Find what can shift the pick (run it in a loop beside a full test run, log the pick and the slots each frame when it fails). **Test:** the test passes in 100 runs beside a full suite.

### - [x] 763. `issue430_a_deleted_row_leaves_the_frames_layout` failed once in a full run, then not in four (Low, unconfirmed)

- **Status:** Fixed in part, see #868
- **Note:** 2026-12-24: see #868: three more full-order runs, no failure.
- **Note:** 2026-12-24: see #868: not reproduced in this run's tries; its failure message now carries the state a next failure needs.
- **Fixed:** 1.0.2: the same likely cause as #748: the test clicks by the Multitrack layout (header width, track heights), which a settings folder left by an earlier run with the same process id changed; this run's settings folder is now emptied first (see #748).
- **Note:** 2026-12-24: the fixer's own check, not a validation: tried to reproduce: 30 runs alone beside a full test run (all passed). Not reproduced; covered by #748's test.
- **Note:** 2026-12-22: tried to reproduce: 50 runs alone beside full test runs and five full runs (all passed), and the logs of all 12 failed test jobs on GitHub since 2026-12-03 (passed in each). Not reproduced, cause not found.
- **Found:** 2026-12-21, the builder's full test run for 0.36.31 (Windows, `--test-threads=1`)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: NOT validated: same as #748, planted leftovers do not make issue430 fail; the cause is unknown (#868)
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #868

`src/tests_review.rs` (`issue430_a_deleted_row_leaves_the_frames_layout`): one full run reported it FAILED (992 passed); its message was not kept. The next full run, two runs of every `tests_review` test and five runs of it alone all passed. Nothing in the 0.36.31 changes touches the Multitrack rows or the header menu, so something an earlier test leaves behind (a shared setting, the menu state) may change what it finds; like #747 and #748.

**Fix:** Run the suite in a loop keeping the output, read the failing assertion, and make the test set what it depends on itself. **Test:** the test passes in 20 full runs.

### - [x] 868. The rare failures #747, #748 and #763 are still unexplained after 1.0.2 (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: tried again for 1.0.4: `tests_review` (491 tests) and `tests_app` (216) three times each in full-suite order, with clippy building beside them: no failure. Still no cause found; the failure messages carry the state (#748's second assertion too now, #876).
- **Fixed:** 1.0.3: not reproduced, no cause found; the three tests now say what the next failure needs: #748's the pick, the rack it is for, the mode, the current file and the slots; #763's where the header was pressed, the lanes and rows, the menu item; #747's every text painted in its last frame.
- **Note:** 2026-12-24: tried: the three tests in full-suite order (`tests_review` 4 times, 489 tests each, and `tests_app` 4 times, 216 each, `--test-threads=1`), all passed; in 1.0.2, 30 runs of each alone under load. Shared state looked at: libtest runs each test on a thread of its own (thread-locals start fresh); every Harness has its own egui context, a fixed screen size and a test clock; the process-wide statics a test can change (theme, brightness and saturation, snap colour, shortcuts, live preferences) are set again by each `App::new`; the "unread" flags only stop saving; craft-ui reads the wall clock only for animations, not gestures.
- **Found:** 2026-12-24, validation of the fix run 1.0.2 (the review session) at `b2499dea`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

Validator B: the folders the 1.0.2 fix empties are never read under `cfg(test)` (prefs.rs:755 and workspace.rs:747 return defaults); planted leftovers (header width 400, track height 300, zoom 2, a bad workspaces file, recent.json) leave issue430 and issue730 passing. For #747, egui's debug assertions were already on for tests (Cargo.toml:118). So the 1.0.2 changes are harmless but not the cause.

**Fix:** Look for shared state between tests in one process instead: statics (egui ids, `midi::lights`, console, PARKS), window positions remembered in `egui::Memory`, and timing (frame dt). Run the three tests 200 times each in a full-suite order (`--test-threads=1`, after the tests that run before them) and log the first failing frame's state (window rect, pointer, layer order). Make each test start from a fresh `egui::Context` with fixed screen size and dt. **Check:** 200 full runs without a failure, and write down what was found.

### - [x] 939. The #911 test times blocks and can fail on a busy machine (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: the test counts the processor time of its own thread (the middle of several blocks), not the clock on the wall. Test: `tests_fxcraft::issue911_a_room_is_ready_before_it_plays`
- **Note:** 2026-12-30: the fixer's own check, not a validation: passes with six test processes at once, and fails with #911's fix undone
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/tests_fxcraft.rs:80`: The #911 test compares wall-clock times and can fail on a busy machine. It takes the slowest of 24 blocks after a room change and allows 12 times the fastest steady block plus 0.5 ms.

**Failure:** Another program takes the processor for a few milliseconds during each of the three tries. The slowest block then passes the limit and the test fails although no impulse was built.

**Fix:** Count impulse builds or allocations during `process` instead of timing it. **Test:** the failure above, failing without the fix.

### - [x] 950. Some track group checks cannot fail (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.2: the test clicks along the header's lower edge, reads the file back through a copy of 1.1.0's track fields and compares every one, and records a take onto the folded track. Test: `tests_groups::folded_rows_take_no_clicks_hits_or_picks`, `tests_groups::session_files_keep_groups_and_older_ones_open`, `tests_groups::existing_track_features_keep_working_with_groups`
- **Note:** 2026-12-30: the fixer's own check, not a validation: each of the three now fails when what it guards is taken out
- **Found:** 2026-12-30, commit `b591905c` (medium `/code-review`, cycle 2: 1.7.1's fixes, and track groups and the interface of 1.0.6-1.7.0)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/tests_groups.rs:370`: Some track group checks cannot fail, so they do not guard what they claim. The 'no hidden clip picked' click lands at the middle of the header row, but a folded clip's rectangle would sit at the row's lower edge with no height. The 'older version reads it' check (line 487) uses a two-field `OldTrack` made up in the test, and the 'armed member still records folded' check (line 742) only reads back flags the test set.

**Failure:** Remove the `s.track_folded(ti)` check from the clip loop at `ui_multi.rs:3573`: `folded_rows_take_no_clicks_hits_or_picks` still passes. REVIEW.md's checklist for tests names 'Tests that can't fail'.

**Fix:** Click within 2 points of the header's lower edge, run the saved file through a copy of 1.1.0's track fields, and check that a recording places a take on the folded track. **Test:** the failure above, failing without the fix.

### - [x] 959. The #948 test does not cover Insert Files (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-30, 1.7.3: Insert Files is run through its command, with the files picked in the dialog (`sysui::PICKED` answers it in tests). Test: `tests_groups::issue959_insert_files_skips_the_tracks_off_screen`.
- **Note:** 2026-12-30: the fixer's own check, not a validation: with `s.selected_track` back at `filecmds.rs`'s call the test fails
- **Found:** 2026-12-30, commit `678cf949` (medium `/code-review`, cycle 3: 1.7.2's fixes)
- **Note:** 2026-12-30: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/tests_groups.rs:1075`: The #948 test does not cover Insert Files, though its comment says 'or inserted at once' and the issue names it as proof for both. It only drops files from outside; nothing runs `multitrack.insert_files`, whose start track (`on_screen_from` at `filecmds.rs:1513`) is a separate call site.

**Failure:** Put `s.selected_track` back in place of `s.on_screen_from(s.selected_track)` at `filecmds.rs:1513`: Insert Files puts its first file on a folded track again, and `issue948_several_files_skip_the_tracks_off_screen` still passes.

**Fix:** Run `multitrack.insert_files` with a folded or hidden current track and check where each file lands, or correct the comment and the issue's entry. **Test:** the failure above, failing without the fix.

### - [x] 964. Parts of the #957 and #958 fixes have no test that fails without them (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.4: the missing tests: Run Script on F5 held down, the key let go over another window, an offline file dropped, and a session opened with a slow and a fast file. Test: `tests_script_window::issue964_another_key_held_is_one_press`, `issue964_a_key_let_go_elsewhere_is_let_go`, `tests_groups::issue964_a_sessions_files_are_in_their_order`, `issue960_an_offline_file_put_into_the_session`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the fix undone at its call site the test fails
- **Found:** 2026-12-31, commit `66c0790e` (medium `/code-review`, cycle 4: 1.7.3's fixes)
- **Note:** 2026-12-31: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`src/tests_script_window.rs:665`: Enter is always claimed first, so no test reaches the repeat flag that `take_pressed` now returns, and `tests_app.rs:7694` drops it. The clearing on `WindowFocused(false)`, the `offline` check in `place_waiting` and the new-track order in `add_into_session` are not tested either.

**Failure:** Put `out.push((a, false))` back at `shortcuts.rs:442`: a person who bound Run Script to F5 and holds it runs an unseen draft again, and every test still passes. The same holds for removing the `claimed.clear()` or `offline` lines.

**Fix:** Add a held-key test with `script.run` bound to another key such as F5, a focus-loss test, an offline drop, and a session opened with a slow and a fast file. **Test:** each fails when its line is undone.

### - [x] 968. `issue823_the_engine_counts_late_blocks` can fail on a busy computer (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-31, 1.7.4: the test plays blocks until one is late (at most 400), instead of exactly four. Test: `tests_review::issue823_the_engine_counts_late_blocks`.
- **Note:** 2026-12-31: the fixer's own check, not a validation: with the count undone in `note_pool_block` the test fails; 60 runs beside a build passed
- **Found:** 2026-12-31, the fix run 1.7.4 (the fixer): failed once in a full run with two test programs beside each other, then not in 40 runs

`src/tests_review.rs:10823`: the test holds each worker on the tracks it takes and plays four blocks. When the workers wake late, the test's own thread has done all 16 tracks of a block by then, so nothing is late and the count stays 0.

**Failure:** Another program takes the processor while the four blocks play: the test fails although late blocks are counted.

**Fix:** Play on until a worker has taken a track. **Test:** many runs beside a load, and failing when `Shared::render` does not count.

### - [x] 1012. The stress test drives an arbitrary 12 controls of each effect window and never counts Mix (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.1: the stress test uses every control of each effect window, from the top down, each on the effect as it comes, scrolls hidden ones into view, compares the whole slot with its mix and its switch, and names each control that changes nothing. Test: `stress::tests::issue1012_every_control_of_an_effect_window_is_used`.
- **Found:** 2027-01-01, by the builder while comparing `--stress` of 1.7.9 and 1.8.0; in 1.7.9 and before too
- **Note:** 2027-01-01: `--stress` of 1.8.1: 228 controls of the 74 effect windows used, all 228 change their slot, stick, and come back with Undo and Redo; the other 5 of the 233 are greyed out for the effect as it comes (Q of the Parametric Equalizer's shelves, Spline Curves of the Graphic Phase Shifter). The same check built on 1.8.0's code gives the same, with frame times alike. Every other row of the report has the same verdict in both.
- **Note:** 2027-01-01: the fixer's own check, not a validation: with the fix undone at its call site the test fails

`src/stress.rs:1459` (`part_c_panels`, row C1) takes the first 12 controls of `Window::controls`, whose order is egui's hash map order, and compares only `slot.effect`.

**Failure:** Another version of egui gives another sample: 54 changed settings with 1.7.9 and 51 with 1.8.0, though all 233 controls of the effect windows react the same in both (each driven on a fresh effect, in both builds). Controls past the twelfth are not driven. The Mix slider and its number box, in every window, and controls scrolled out of view are driven but count as "no change", so a control that stopped working would not be seen: 171 of the 233 show no change.

**Fix:** Sort the controls by place, drive all of them, scroll a hidden one into view, compare the whole slot (with its mix), and name each control in view that changes nothing. **Test:** the row's count is the same twice in one run, and a control made to do nothing is named.

### - [x] 1020. The build check says OK when one of CraftLibs' patched copies or forks is missing from Cargo.toml (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: #1024 did the rest.
- **Note:** first fixed in part: 2027-01-01, 1.8.1: the check goes by craft-libs' own list: every copy and fork Cargo could use for a version in Cargo.lock has to be in AudioCraft's list at the same source, for tools/craftui-compare too, with the revisions of `.cargo/config.toml`; a list that can't be read is an error. Proven by taking lines out: see the note.
- **Found:** 2027-01-01, commit `a45fe16db` (medium `/code-review`, cycle 10: 1.7.9's fixes and 1.8.0's build files)
- **Note:** 2027-01-01, validation (the review session, not the fixer) at `0c241d045`: the check reads no package's source in Cargo.lock.
- **Note:** 2027-01-01: came back after a fix: in the next fix run with the plan in #1024
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: other than the plan: not every name that is in Cargo.lock at all, as craft-libs also copies versions AudioCraft doesn't use (vello 0.0.8 beside 0.2.0 from crates.io); what counts is whether Cargo could use the copy. The fixer's own check, not a validation: the line of a fork and of a copy taken out, another revision of winit, one in `.cargo/config.toml`, a line and a revision of craftui-compare, an unreadable list, and the failure above: each is reported.

`scripts/check-build-files.py:79` (1.8.0): a missing copy is reported only if Cargo.lock holds exactly the copy's version, and a missing fork never, as the last test asks for `name in ours` first.

**Failure:** A later update moves CraftLibs' copy of skrifa to 0.44.1 and the `skrifa` line is dropped from Cargo.toml by mistake. Cargo.lock then holds 0.44.0 from crates.io and the script prints OK, although #1011's fix is gone. Deleting the `egui-winit` line reports nothing either.

**Fix:** Every name in craft-libs' own patch list that is in Cargo.lock at all has to be in AudioCraft's list at the same source, copy or fork; an empty list read from craft-libs is an error. Check `.cargo/config.toml`'s revisions and tools/craftui-compare the same way. Prove it by taking one line of each kind out.

### - [x] 1024. The build check says OK when Cargo.lock does not use CraftLibs' forks and patched copies (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.2: the check reads Cargo.lock too: every package CraftLibs has a copy or a fork of must come from that copy or that fork's revision, and a copy listed as not used is named; for tools/craftui-compare the same, whose lock file was out of date and is renewed. Proven with the old lock file: 16 wrong packages listed, and OK with the new one.
- **Found:** 2027-01-01, commit `0c241d045` (medium `/code-review`, cycle 11: 1.8.1's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)

`scripts/check-build-files.py:111` (rest of #1020): it reads names and versions from Cargo.lock, never a package's `source`, and counts `[[patch.unused]]` entries as built. tools/craftui-compare/Cargo.lock is such a case now: egui at `b9770908` and skrifa, kurbo, usvg, simplecss and linesweeper from crates.io, while its Cargo.toml names the fork at `1934b169` and the copies.

**Failure:** The script reports nothing for it, and a `--locked` build of the tool should fail. A main Cargo.lock that kept skrifa 0.44.0 from crates.io beside a copy of 0.44.1 would pass too, without #1011's fix.

**Fix:** For each patch that applies, the locked package has no `source` (a copy) or the fork's address and revision; leave `[[patch.unused]]` out. Renew craftui-compare's lock file (only if that works with what is vendored or a short look online; if the tool is used no more, say so in the issue and ask the person before removing it).

### - [x] 1038. The test for waiting edits that change another effect uses no effect (Low)

- **Status:** Fixed
- **Fixed:** 2027-01-01, 1.8.3: the table test of #1031 has rows for effect slots, lanes, `to_track`, `output`, `send_to` and keyframes. Test: `tests_script::issue1022_a_waiting_number_never_means_another`.
- **Found:** 2027-01-01, commit `b7d5a193a` (medium `/code-review`, cycle 12: 1.8.2's fixes)
- **Note:** 2027-01-01: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Note:** 2027-01-01: the fixer's own check, not a validation: with any of the fixes of #1022, #1031, #1034 to #1036 undone at its call site the table fails

`src/tests_script.rs:1568`: the test for #1022 says it covers another clip, track or effect, but no case has an effect slot, and none `to_track`, `output` or `send_to`.

**Failure:** Dropping `Place::Slot` from `Settled::Number` leaves the test passing, while Allow all would change the wrong effect again.

**Fix:** The table test of #1031.

## Build and release (0)

## CI (1: 1 Low)

### - [ ] 882. The macOS open-files CI step checks only that a path arrived, not which one; the Finder-launch timing needs a real Mac (Low)

- **Status:** Fixed in part (the CI path check is done; the Finder-launch timing needs a real Mac)
- **Found:** 2026-12-24, validation of the fix run 1.0.5 (the review session) at `c4e65a13`
- **Note:** 2026-12-24: comes with a working plan under **Fix** (the person's rule, 2026-12-22)
- **Fixed:** 2026-12-24, 1.0.6: build.yml's open-files step now also fails unless the path that arrived contains `tests/fixtures/s16.wav` (the file it opened); test `issue882_the_open_files_step_checks_the_path_that_arrived`.
- **Note:** 2026-12-24 (the review session, the fixer here): with the grep replaced by `true` the test fails at tests_review.rs:12659; restored it passes. Left: on a real Mac, Open With and a Dock drop with AudioCraft running and not running, and that a Finder launch delivers the event before `App::new`.
- **Note:** 2026-12-24, validation (a separate helper, not the fixer) at `5138636b`: changing the file name in the grep fails the test at tests_review.rs:12660, deleting the grep line fails it at :12659; CI Build for `56403909` green on all jobs, both macOS runners printed "received: .../tests/fixtures/s16.wav"; v1.0.6 released. The CI half is proven; it stays Fixed in part for the real-Mac half.

build.yml:79 checks that `opened.txt` is not empty, so a wrong or garbled path would pass. Still unproven without a real Mac: that a Finder launch delivers the event before `App::new`, and the running-app path. Found by the 1.0.5 validator.

**Fix:** Add `grep -qF "tests/fixtures/s16.wav" "$out" || { echo "::error title=Finder open-files event::wrong path: $(cat "$out")"; exit 1; }`. On a real Mac: Open With and a Dock drop with AudioCraft running and not running. **Check:** the step passes on both macOS runners.

## Code quality (0)

## Checks on real hardware and software (7: 7 Low)

### - [ ] 327. A plug-in window reconnecting during playback, with real VST3s (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: tests never load real plug-ins; `plug_reattach` is covered with stand-in windows (tests_review: the plug-in window tests). Left: your own VST3s, a window reconnecting while playing.
- **Found:** 2026-11-22, `docs/REVIEW.md` ("Still to look at"; moved here 2026-12-07)

Each plug-in window reconnects to the copy that plays (`plugdock::plug_reattach`). It can't be tried here (tests never load real plug-ins), so it needs a check with your own VST3s during playback.

### - [ ] 328. A hosted plug-in heard through the real sound device (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: the mix and the effect chain are tested to the sample (render hashes, the stress run); left: a hosted plug-in heard through the real sound card.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: a hosted plug-in (Replika) heard through the real sound device.

### - [ ] 329. Docked VST3 / CLAP editors drawing and taking the mouse (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: docking is tested with stand-in windows; left: real VST3/CLAP editors drawing and taking the mouse in the Plug-ins panel.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code: docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.

### - [ ] 330. A multichannel interface (8 or more channels) on Windows (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: picking the widest format and the extra devices' formats is tested (`widest`, `at_rate`, `usable_at`); left: an interface with 8 or more channels on Windows.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code. Windows' shared mode offers only the device's mix format (checked: every device here lists 2 channels), so such an interface shows its channels only if Windows' speaker setup gives the device that many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would need the ASIO SDK (Steinberg's licence) and is not built in.

### - [ ] 331. A real AI assistant connecting over MCP (Low)

- **Status:** Open
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: nothing more can be done here this run (see the earlier note); left for real hardware or software.
- **Note:** 2026-12-24: nothing more can be done here: the handshake an assistant makes (initialize, the protocol version, the tools list, calls, the HTTP origin checks) is tested; left: a real assistant connecting.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)

Checked only in code and tests: a real AI assistant connecting over MCP.

### - [x] 332. The Linux build on a real Linux desktop (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: the start step's missing package is in (#865); left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager, the rtkit grant and its demotion, MIDI through ALSA.
- **Fixed:** 1.0.2: CI's Linux job starts the built app once on a virtual display (`xvfb-run`, Mesa's software OpenGL, `--screenshot --demo`) and keeps the picture, so a Linux start that fails is seen on every push. rtkit's decisions are tested on every system (src/rtkit.rs tests).
- **Note:** 2026-12-24: left for a real Linux desktop: sound through ALSA/PipeWire, files dropped from a file manager (XWayland), the rtkit grant and its demotion, MIDI through ALSA.
- **Found:** 2026-11-26, `docs/MISSING.md` (moved here 2026-12-07)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the new Linux start step on CI exited 1: the runner lacks libxkbcommon-x11-0 (#865), so no Linux start has been shown yet
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #865

Checked only in code and CI: the Linux build run on a Linux desktop.

### - [x] 339. A MIDI keyboard and a MIDI synth with the MIDI In / Out lights (Low)

- **Status:** Fixed in part
- **Note:** 2026-12-24: nothing more can be done here this run; left for real hardware or software as noted above.
- **Note:** 2026-12-24: the test's lights are its own now (#869); left for real hardware as before.
- **Fixed:** 1.0.2: what a test can reach: Send Test Note to MIDI Out sends a middle C and its end to the chosen output, lights MIDI Out and says so (a stand-in output, `MidiOut::with_sink`). Test: `issue339_send_test_note_plays_middle_c_on_midi_out`.
- **Note:** 2026-12-24: left for real hardware: a keyboard lighting MIDI In and counting messages, a synth playing the test note, Rescan finding a device plugged in later, a port held by another program shown as "could not be opened" (Windows), on macOS and Linux too.
- **Found:** 2026-12-08, branch `review/verify-older` (#324's MIDI support; tests never open a MIDI device)
- **Note:** 2026-12-24, validation (the review session, not the fixer) at `b2499dea`: the Send Test Note test is proven (note-on, `send_later` and the status line each fail on their mutation); `midi::lights()` is shared by the whole test process (#869); a real MIDI device still has to be checked
- **Note:** 2026-12-24: came back after a fix: in the next fix run with the plan in #869

Choose a MIDI keyboard as MIDI In and a synth (or a loopback port) as MIDI Out in Edit >
Preferences > Audio Hardware: the status bar's MIDI In light flashes while keys are played and
the message count in its tooltip grows; Edit > MIDI > Send Test Note to MIDI Out plays a middle C
on the synth and flashes MIDI Out; Rescan MIDI Devices finds a device plugged in after the start;
on Windows, another program using the same port shows it as "could not be opened". On macOS
(CoreMIDI) and Linux (ALSA) too.
