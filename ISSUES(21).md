# AudioCraft: open issues

Every issue AudioCraft still has: bugs from the code review, unfinished fixes, missing features and checks still to make on real hardware. The number in this file's name is the number of open issues: the file is renamed (`git mv`) whenever the count changes. Fixed issues move to [FIXED.md](FIXED.md); how issues are found, numbered and fixed is in [REVIEW.md](REVIEW.md).

**On 2026-12-08: 21 open issues** (0 High, 5 Medium, 16 Low; 20 open, 1 fixed in part).

When an issue is fixed, its section here gets the **Fixed:** line (date, commit, test) and its row the Fixed date. Once the fix is shown in the code and proven (a test that fails without it, or a read for a comment, or a code review where no test can reach it), the issue moves to FIXED.md: its row and section leave this file, a short entry is added there, and both files' counts are updated. Numbers are never reused; a new issue takes the next number after the highest in either file.

## Overview

| # | Category | Priority | Issue | Status | Found | Fixed |
|---|---|---|---|---|---|---|
| 340 | Audio engine | Medium | Under heavy load the input callbacks give up and write silence into the take | Open | 2026-12-08 |  |
| 341 | Audio engine | Medium | Flushing effects pauses playback while a take records, and can let old audio into the cleared effects | Open | 2026-12-08 |  |
| 346 | Security and network | Low | If the window can't open, files handed over during startup are lost and the record stays | Open | 2026-12-08 |  |
| 342 | Effects and plug-ins | Medium | An open plug-in editor can stay on the old instance after the playing one is replaced | Open | 2026-12-08 |  |
| 343 | Interface | Medium | Reset All Shortcuts empties the named shortcut set in use | Open | 2026-12-08 |  |
| 344 | Interface | Low | A grouped clip's trim drag that goes out and back leaves the group out of step | Open | 2026-12-08 |  |
| 345 | Interface | Low | Rescan MIDI Devices or a new MIDI In choice can leave MIDI Out "could not be opened" | Open | 2026-12-08 |  |
| 347 | Interface | Low | Preferences > Video shows "Other:" after a Cancel while the decoder is automatic | Open | 2026-12-08 |  |
| 349 | Interface | Low | Importing a shortcut set can take a command's shortcut away | Open | 2026-12-08 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |
| 338 | Tests and startup | Low | `a_source_that_cannot_be_put_in_place_fails_the_save` failed once in a parallel run | Open | 2026-12-08 |  |
| 333 | Code quality | Low | The snap-target panel is an egui popup (kept on purpose) | Open | 2026-11-26 |  |
| 334 | Code quality | Low | egui windows still carry Preferences, Help, Relink Media and the effect windows (kept on purpose) | Open | 2026-11-26 |  |
| 348 | Code quality | Low | `text_field`'s doc comment now sits on `decoder_choice` | Open | 2026-12-08 |  |
| 327 | Checks on real hardware and software | Low | A plug-in window reconnecting during playback, with real VST3s | Open | 2026-11-22 |  |
| 328 | Checks on real hardware and software | Low | A hosted plug-in heard through the real sound device | Open | 2026-11-26 |  |
| 329 | Checks on real hardware and software | Low | Docked VST3 / CLAP editors drawing and taking the mouse | Open | 2026-11-26 |  |
| 330 | Checks on real hardware and software | Low | A multichannel interface (8 or more channels) on Windows | Open | 2026-11-26 |  |
| 331 | Checks on real hardware and software | Low | A real AI assistant connecting over MCP | Open | 2026-11-26 |  |
| 332 | Checks on real hardware and software | Low | The Linux build on a real Linux desktop | Open | 2026-11-26 |  |
| 339 | Checks on real hardware and software | Low | A MIDI keyboard and a MIDI synth with the MIDI In / Out lights | Open | 2026-12-08 |  |

## Audio engine (2: 2 Medium)

### - [ ] 340. Under heavy load the input callbacks give up and write silence into the take (Medium)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/engine.rs:2026` and `:2081` (`lock_for_input`, #2's fix): an input block now waits at most three quarters of its own length for the engine's lock, then is owed to the take as silence. The output callback holds that same lock for its whole `s.render(frames)`, plug-ins included (`:1638`-`:1660`), so with a busy mix the lock is held by the audio thread itself, not only by the interface. Example: overdubbing in Multitrack at about 80% DSP load, the output block holds the lock about 8 ms of 10.7 ms; a 256-frame input block at 48 kHz waits 4 ms, gives up, and 256 frames of real input become silence. Before #2's fix the input waited and nothing was lost.

**Fix:** let the input callbacks wait at least one output block's length (or as long as before for the audio thread's own render), and count as owed only the interface's long holds; or keep the input's hand-over out of the lock the render holds. **Test:** an input block arriving while another thread holds the lock for one output block's length is written, not owed.

### - [ ] 341. Flushing effects pauses playback while a take records, and can let old audio into the cleared effects (Medium)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/engine.rs:1371` (`flush_outside`, #2's fix) sets `playing = false` for the whole flush (plug-ins are fed up to 4 s of silence with the lock free) while the input callbacks keep recording, and the playhead does not move: with Play with pre-roll while recording (`src/app.rs:3720`, after `play()` has started the take) the take ends up offset from playback by the flush time; before, the lock was held and the output callback skipped the missed frames, keeping time. And the callers set `pos` under a later, separate lock (`src/app.rs:3579`, `:3639`, `:3681`, `:3720`; `src/dialogs.rs:761`): between the chains going back (`playing` true again) and `pos = start`, the audio thread can render a block at the old position into the just-cleared effects, whose tail then plays at the new start.

**Fix:** let `flush_outside` take a closure that sets `pos`/`end` under the lock that puts the chains back; while playing or recording, count the paused frames the way `missed`/`skip_frames` does so playback keeps time with the input. **Test:** a flush during recording leaves the take and playback in step; no block at the old position reaches the flushed chain.

## Security and network (1: 1 Low)

### - [ ] 346. If the window can't open, files handed over during startup are lost and the record stays (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/main.rs:439` (`instance::listen_early`, #72's fix) writes `instance.json` and takes handed-over files before `eframe::run_native` (`:500`); the record is removed only on exit from the window (`src/layout.rs:174`), which never runs when `run_native` returns an error (no GL context, the window can't be made). A second double-click in that time hands its file over and exits; the first then fails and quits: the file is never opened, and a stale record is left (the next start's ping finds nobody, so it recovers).

**Fix:** call `instance::forget()` in `main` once `run_native` returns (always, or on an error), and say which files were not opened. **Test:** hard to reach in a test; a code review of `main`'s ending.

## Effects and plug-ins (1: 1 Medium)

### - [ ] 342. An open plug-in editor can stay on the old instance after the playing one is replaced (Medium)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/dsp.rs:3766` (#133's fix): `PLUGIN_ERA` goes up in `Effect::make`, which runs on the effect builder's thread before the audio thread puts the new instance in place (`ChainCache::take_built`, `Chain::take_built`). If `plug_reattach` (`src/plugdock.rs:381`-`:394`) runs in between, it still finds the old instance, stores `looked = Some(key)` with the new era, and never looks again: after a setting change that `update` can't apply while playing, the editor drives an instance that no longer plays and its knobs do nothing audible.

**Fix:** raise the era where the new processor goes into a live chain (`take_built` / `update_slots` replacing `procs[i]`), not in `make`. **Test:** with the era raised only at the swap, a reattach between build and swap looks again after the swap.

## Interface (5: 1 Medium, 4 Low)

### - [ ] 343. Reset All Shortcuts empties the named shortcut set in use (Medium)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/extras.rs:1327` (`apply_keys`, #323's fix) copies every configuration it applies into the set in use, and `reset_all_shortcuts` (`:1470`) calls `apply_keys(KeyConfig::default())` while `prefs.shortcut_set` still names that set. Example: save set "Mine" with 30 custom keys, click Reset All Shortcuts: "Mine" is saved with no changes, and choosing it again gives AudioCraft's own shortcuts; the 30 keys are gone.

**Fix:** Reset All switches to AudioCraft Default first (`use_shortcut_set(DEFAULT_SET)`), leaving the named set as it was; or never write a default configuration into a named set. **Test:** a named set survives Reset All Shortcuts and can be chosen again with its keys.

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

### - [ ] 347. Preferences > Video shows "Other:" after a Cancel while the decoder is automatic (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/prefs_ui.rs:1230`-`:1262` (#336's fix): `extra.video_other` is set when Other is picked and cleared only by another pick or Browse, never when Preferences is cancelled or closed; `decoder_choice` returns "other" whenever it is set, even with an empty path. Example: pick Other:, Cancel, open Preferences > Video again: the path is empty (automatic is in effect) but Other: is shown.

**Fix:** clear `video_other` when Preferences opens or closes, or keep it with the draft preferences. **Test:** after Other and Cancel, the page shows Automatic.

### - [ ] 349. Importing a shortcut set can take a command's shortcut away (Low)

- **Status:** Open
- **Found:** 2026-12-08, commit `c0c11aec` (medium `/code-review` of 0.25.9-0.29.0)

`src/shortcuts.rs:184`-`:193` (`import_set`, #323's fix) keeps an override row even when none of its keys could be read, which makes it an empty override (no shortcut) instead of leaving the default alone; the unread keys are only counted. Example: a set from a newer AudioCraft gives `edit.copy` a chord this one can't read: after the import Copy has no shortcut at all, not even Ctrl+C.

**Fix:** skip an override whose key list became empty because its keys could not be read (keep it only when the file's own list was empty). **Test:** importing a row with only unreadable keys leaves the command's default shortcut.

## Tests and startup (2: 1 Medium, 1 Low)

### - [ ] 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

- **Status:** Fixed in part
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

## Code quality (3: 3 Low)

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
