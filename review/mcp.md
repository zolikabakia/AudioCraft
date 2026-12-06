# Code review findings: MCP

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 6. MCP: request line and headers read without a size bound (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:262` and `:272`: `read_line` reads until a newline however long the line is;
`MAX_HEAD` is checked only after the line is in memory. A local program can send one endless line
and the app's memory grows until it runs out. (AbleCraft's copy of this code already bounds it.)

**Fix:** read through `reader.by_ref().take((MAX_HEAD - head) as u64 + 1)`, as
`ablecraft/src/mcp_live.rs:321` does, and answer 431 when the bound is reached.

### - [ ] 7. MCP: connection limit checked, then counted (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:178`: `active.load(...) >= MAX_CONNECTIONS` and the later `fetch_add` are two steps,
and a connection thread that panics never runs `fetch_sub`, so the count can drift.

**Fix:** a guard type that does `fetch_add` with a compare-and-swap loop (refusing above the
limit) and `fetch_sub` in `Drop`, like AbleCraft's connection slot (`mcp_live.rs:199`).

### - [x] 30. A confirmed batch runs more than the person saw (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the Allow window lists every change of a batch. Test: `tests_app::mcp_a_batch_shows_every_change`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:935-955` and `:1031-1041`: with "Ask me before each change" on,
`mcp_waits_for_person` stops at the **first** edit in a JSON-RPC batch and describes only that
one; Allow then hands the whole batch to `mcp_handle`, which runs every message in it. Batches
are accepted whenever the client says its protocol is 2025-03-26 or older, and the client picks
that. One harmless-looking change ("Add marker") can carry `remove_track` calls and, at Full,
`run_command file.save`, all approved by one click. (Each tool still checks the permission level;
what is bypassed is the person's per-change approval.)

**Fix:** ask about each edit of a batch on its own (queue one pending entry per message and answer
the batch when all are decided), or list every change of the batch in the window. Simplest: run
a batch's read-only messages at once and refuse a batch that holds an edit while confirmation is
on ("send edits one at a time"). Test: with confirmation on, a batch of one marker and one
`remove_track` shows two changes (or is refused), and Allow on the first does not remove the
track.

### - [x] 31. "Navigate & play" may start recording, unasked (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: recording and workspace saving are level 2 (asked when confirmation is on); Preferences and the plug-in manager are never available. Test: `tests_app::mcp_command_levels_follow_what_commands_do`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:624-630`: `command_level` gives every command in the `transport` group level 1
(Navigate & play), so `run_command transport.record` is allowed at the lowest level that does
anything, and `mcp_waits_for_person` (`:951`) only asks about level 2 and up: the microphone
starts with no question, even with "Ask me before each change" on. The level's own description
says "play or stop". In the same way `window.workspace_save` (group `window`) writes a file at level
1, and `edit.preferences` (title "Preferences", no "...") opens a window although commands that
open one are never offered.

**Fix:** a short list of exceptions checked before the group rules: `transport.record` (and any
other command that starts the input) at level 2 and always confirmed when confirmation is on;
`window.workspace_*` at level 2; `edit.preferences` never. Test: `command_level` for these ids, and
a `run_command transport.record` at level 1 is refused.

### - [ ] 33. Times from assistants have no upper limit (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:2048`: `seconds()` accepts any finite value of 0 or more, used for the playhead, the
selection, clip starts, markers and keyframes. The UI's time fields stop at `TIME_MAX` (1e7 s,
`src/panels.rs:170`). A clip at `1e300` s makes the session that long (item 32), and time-to-frame
conversions saturate.

**Fix:** reject (or clamp to) `TIME_MAX` in `seconds()` and in `key_spec`, and use the same constant
in both places. Test: `set_playhead` with 1e300 is refused.

### - [x] 78. MCP does not restart after a settings change (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a server start that fails is tried again on the next frames. Test: none (needs a busy port)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:847`: `mcp_service` drops the old server (only a stop flag) and calls
`McpServer::start` on the same port in the same call, while the old accept thread still holds the
listener for up to 25 ms: the bind fails with AddrInUse, the status says "Could not listen", and
`running_with` is set to the new settings anyway, so it never retries. On the default port 17345,
Preferences > MCP > New token leaves MCP dead until the port changes or AudioCraft restarts. The
tests use port 0 and never see it.

**Fix:** keep the listener thread's `JoinHandle` and join it in `Drop` (or reuse the listener), and
leave `running_with` unset when `start` fails so the next frame retries. **Test:** start MCP on a fixed
free port, change only the token, run `mcp_service` twice: "Listening", and a `post` with the new
token gets 200.

### - [x] 79. Edits held while dragging are held again and again (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: edits held past their time run at once; only new ones are held. Test: none (timing)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:875`: once the oldest held edit passes `HOLD_WHILE_DRAGGING`, `held` is drained into
`incoming`, but the loop below holds them again (`held` is empty, so the freshness check passes) with
a new `Instant::now()`. A 30 s drag holds the edit until the mouse comes up; past 75 s the HTTP side
answers 504, the edit still runs later, and an assistant that retries gets it applied twice.

**Fix:** send the edits released for timing out straight to `ready` (run the hold check over new
requests only). **Test:** with `primary_down` for more than 5 s, one `set_track` is answered (or
pending) after `HOLD_WHILE_DRAGGING` and `held` is empty.

### - [x] 80. Requests run after their client gave up (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: requests carry their arrival time and are never run once the client was told 504 (`REPLY_WAIT`). Test: none (timing)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:868`: `serve` answers 504 after 75 s, but the `McpRequest` stays in the channel (or
`held`) and `mcp_service` runs it without checking its age. With the app's frames stalled (a long
load; possibly while minimised, unconfirmed), an assistant that sends `remove_track 2` twice after
two 504s gets tracks 2 and 3 deleted when the window comes back.

**Fix:** an `arrived: Instant` (or deadline) in `McpRequest`; refuse, without running, a request older
than the server's wait, held ones included. **Test:** an `McpRequest` stamped 80 s ago is not run and
the session is unchanged.

### - [x] 81. No-op assistant edits take over the person's undo step (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: an assistant edit that changes nothing records no step and renames none. Test: `tests_app::mcp_a_no_op_edit_keeps_the_persons_step`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1253`: `session_push` (`src/app.rs:2733-2744`) names the current step when the session is
unchanged instead of adding one, and every MCP tool calls it even for a no-op: `set_track` (here),
`set_clip` (`:1383`), `set_routing` (`:1641`), `set_automation` (`:1712`), `set_curve` (`:1743`), and
`set_effect`/`remove_effect`/`move_effect` via `rack_set` (`:1500`, `:1516`, `:1546`). The person
moves a clip; the assistant mutes an already-muted track; History now says "Assistant: Track",
`get_changes` credits the assistant, and Ctrl+Z on it undoes the person's move.

**Fix:** compare `hist_state()` before and after in the tools; on no change add no step and answer
"nothing changed". **Test:** after a person's step, `set_track` with the current values leaves the
History label and length unchanged.

### - [x] 82. `set_routing` changes things and then refuses (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `set_routing` checks every argument before changing anything. Test: `tests_app::mcp_tools_leave_no_half_changes_and_answer_what_they_stored`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1609`: `io.output` (`:1609`) and `send.target`/`send.on` (`:1616-1617`) are written
before checks that can fail (`route_named` for `send_to`, `:1613`; `send_on` without a target, `:1623`);
those errors return without `touch()` or an undo step and the change stays.
`set_routing {track:1, output:"Bus A", send_to:"NoSuchBus"}` routes track 1 to Bus A and answers an
error; the change is later recorded as "Edit" by "you".

**Fix:** check every argument first, then apply them all (or restore a copy of the track on error).
**Test:** that call returns Err and track 1's output is still "Master".

### - [x] 83. `add_clip` skips the sample-rate question (Medium)

- **Status:** Fixed in part, see #308
- **Fixed:** 2026-12-05, commit `8617e7b0`: `add_clip` refuses a file at another sample rate and says why. Test: none
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1297`: the tool calls `add_clip_at` directly; the UI goes through `place_file`
(`src/app.rs:5119-5145`), which shows the Sample Rate Mismatch dialog. A 44.1 kHz file in a 48 kHz
session plays about 8.8 % fast and sharp, the "keep it as it is" choice nobody made.

**Fix:** convert to the session's rate as the dialog's default does (as an undoable "Convert Sample
Rate" step), or refuse; say in the answer what was done. **Test:** adding a 44.1 kHz file to a 48 kHz
session through `mcp_call` gives a 48 kHz clip file (or a refusal).

### - [x] 84. `remove_track` leaves the selection on the wrong track (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `remove_track` keeps the person's selected track. Test: `tests_app::mcp_tools_leave_no_half_changes_and_answer_what_they_stored`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1570`: `remove_track` only clamps `selected_track` to the new length. The person selects
track 3, the assistant removes track 0, and `selected_track` 3 is now the old track 4: Delete Track or
a rack change then acts on the wrong track.

**Fix:** `if i < s.selected_track { s.selected_track -= 1 }` before the clamp; check other index-keyed
views (an open Track EQ or rack on `RackTarget::Track(i)`). **Test:** select track 3, remove track 0
over MCP: `selected_track == 2` and the same track id.

### - [x] 85. Assistant edits without Undo (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: an assistant's session marker is an undo step; the Allow window says when a change can't be undone (saving, the open file's effects or markers). Test: none (window text)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1780`: effect changes on the open file's rack (`mcp_rack_set` passes no history for
`RackTarget::File`), `add_marker` in both editors (`:1410-1419`), and `run_command file.save` at Full,
whose Allow window (`:980`) also says "It can be undone with Ctrl+Z". Allowing
`remove_effect {track:"file", slot:0}`: Ctrl+Z does not bring it back; `file.save` overwrites the file
on disk.

**Fix:** record an undo step for these (or keep them out of the Edit level), and word the Allow window
per call ("This saves over the file on disk and cannot be undone"). **Test:** these edits each leave a
History step Ctrl+Z restores exactly; the window text for `file.save` promises no Undo.

### - [ ] 86. More level-1 commands that open windows or write preferences (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:624`: all of `window.*` and `view.*` get level 1, so `window.plugin_manager` opens the
Plug-In Manager (`src/commands.rs:1566`, its Scan button scans plug-ins), `window.command_palette`
opens the palette, and `view.theme_toggle` / `view.spectral_log` rewrite `preferences.json`
(`src/commands.rs:1343`, `:1406`), with no question asked.

**Fix:** add them to item 31's exception list (plug-in manager and palette never; the preference
writers at level 2 or never). **Test:** `command_level` of the first two is `None`, of
`view.theme_toggle` not `Some(1)`.

### - [ ] 87. Slow connections fill every MCP slot (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:254`: each connection has a 5 s timeout per read but no deadline for the request, and
at most 8 are served; more are dropped without an answer. Eight connections sending a byte every 4 s
keep every real request out. Separate from items 6 (size) and 7 (counting).

**Fix:** a deadline for the head and body (about 10 s) checked between reads, and a 503 for a
connection over the limit instead of a silent drop. **Test:** with 8 trickling connections, a 9th
`post` is answered within the deadline after they are cut off.

### - [ ] 88. `clip` with a named track edits the wrong target (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1756`: `mcp_rack` returns the Master or file rack without looking at `clip`, and
`env_target` (`:2247`) does the same for `set_automation`/`set_curve`:
`set_effect {track:"master", clip:0, ...}` changes the Master's first effect.

**Fix:** refuse `clip` with a string `track` ("clips belong to tracks: give a track index"). **Test:**
both calls return Err and leave the Master unchanged.

### - [ ] 89. The stdio bridge drops failed batches (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); also when MCP is off: `stdio_bridge` reads `id` as `None` for an array, so nothing is written back

`src/mcp.rs:510`: `id` is read from a single object only (`None` for an array), so for a non-RPC
reply (401, 403, 413, 415, 503) or a connection error nothing is written and the client waits for
ever (for example a batch from a 2025-03-26 client after the token changed).

**Fix:** for an array, write one error per element with an id (as `refuse` does). **Test:** the bridge's
answer logic for a batch against a 401 gives an array with an error per id.

### - [ ] 90. 401 and 413 sent before reading the body (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); the 403, 404, 405 and 411 answers are also sent before the body is read

`src/mcp.rs:311`: the comment at `:341` says answering before the body can reset the connection on
Windows. After "New token", a client with the old token sending a 3 KB POST sees "connection reset"
and the bridge reports "is AudioCraft running with MCP on?" instead of the token message.

**Fix:** read and discard up to `MAX_BODY` of a declared body before 401 or 413 (or shut down the write
side and drain briefly). **Test (Windows):** a large POST with a bad token reads back the 401 status
line.

### - [ ] 91. Notifications reach the Allow window (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:943`: `mcp_one` returns `None` for messages without an id before calling the tool, yet
`mcp_waits_for_person` queues such an edit for Allow; Allow does nothing, and Deny or a timeout
answers it through `refuse` with `id: null`, which a notification must never get.

**Fix:** skip messages without an `id` in `mcp_waits_for_person` and `is_edit`; `refuse` returns `None`
for a single message without an id. **Test:** that message with confirmation on adds no pending entry
and is answered 202.

### - [x] 201. `set_effect` and `get_effects` disagree with the new safe limits (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `set_effect` answers the value stored after the safe limits; automation ranges are narrowed by `safe_value` (item 158's fix). Test: `tests_app::mcp_tools_leave_no_half_changes_and_answer_what_they_stored`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1480` (after `e1bd92e8`): the tool limits the value to the knob range from `param_range`
(feedback 0..1, every `_ms` 0..2000), then `set_auto_param` silently applies `safe_value` (feedback
0.95, `depth_ms` 20); the answer (`:1484`) repeats the pre-limit value. `set_effect` Chorus `depth_ms`
50 answers 50 while 20 is stored, and `get_effects` reports max 2000; an Echo `delay_ms` of 3000 (the UI
allows 5000) is cut to 2000.

**Fix:** read the stored value back with `auto_params()` and report it; one shared table for knob
min/max narrowed by `safe_value`, used by `get_effects` and `automatable()` too. **Test:** `depth_ms` 50
answers 20, `get_effects` reports max 20, Echo `delay_ms` 3000 is stored as 3000.

### - [x] 202. `remove_track` retargets open plug-in editors to the next track (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `ff4c6c64`: editors on a track rack remember the track id and follow it; its track gone, the editor closes without writing. Test: `tests_review::item240_editors_follow_their_instance_and_track`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1555`: item 118's fix (`follow_plugin`, `src/plugdock.rs:265`, `:524`) follows a plug-in
across slots, but `PlugWin.target` stays `RackTarget::Track(i)` by index. When a track above is removed
the editor points at the next track, and if that track has the same plug-in in the same slot the check
passes: tracks 1 and 2 hold the same VST3 compressor, track 1's editor is open, the assistant runs
`remove_track {track:0}`, and the editor's knob edits and its state on close (`src/plugdock.rs:408-420`)
overwrite the other track's plug-in. The UI's Delete Track has the same gap (item 141).

**Fix:** in `remove_track` and the UI's Delete Track, remap or close `plug_dock.wins`, `rack_window` and
`rack_generic` with `RackTarget::Track(j)`, j >= i, or key editors by track id. **Test:** two tracks with
the same plug-in id, an editor on Track(1), MCP removes track 0: the editor is closed or retargeted and
track 2's plug-in state is unchanged.

### - [x] 203. Automation curve handles overshoot the range unlimited (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: every played curve is kept in its lane's range (`session::bake_within`). Test: `tests_app::played_automation_stays_in_its_range`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:2315`: `handles_for` lets each Bezier handle reach 4× the envelope's range (`reach`), and
nothing limits the curve: `curves::bake` and `automation_gain` → `undb(env_db)` (`src/session.rs:244`)
play the overshoot. The tool description promises "Values are kept in the parameter's range".
`set_automation {param:"volume", keyframes:[{seconds:0, value:15, curve:"broken", out:[10, 444]}, [10,
15]]}` peaks near 207 dB: full-scale clipping at the speakers. On an effect lane (ratio 1..30) the curve
dips below 1: item 185's case.

**Fix:** clamp the baked or evaluated envelope to [lo, hi] where it is played (`curves::bake` callers,
`src/session.rs:1333`, `:1335`, `:1368`, `:1390`; clip `baked_env`), or keep handles inside the range.
**Test:** after that call every value of the baked volume lane is at most `TRACK_DB_MAX`.

### - [x] 204. Level 1 lets `clip.trim_selection` and `multitrack.bounce_selection` through (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: navigation outside the view, transport, tool and window groups is a fixed list, not a word in the id. Test: `tests_app::mcp_command_levels_follow_what_commands_do`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:625`: `command_level` gives level 1 to any id containing "select", so `clip.trim_selection`
(cuts the selected clips) and `multitrack.bounce_selection` (a full mixdown on the UI thread, a new file
and track) count as navigation: never confirmed (`mcp_waits_for_person` asks at level 2+), not held
during a drag (`is_edit`), and credited to "you" by `get_changes`. `set_selection {start:0, end:1e9}`
(item 33) then `bounce_selection` ends the program (item 32).

**Fix:** match whole id parts (`edit.select_*`, `*.deselect`, `marker.next/previous`) or an explicit
level-1 allow-list; give these two level 2. **Test:** `command_level` is Some(2) for both, and level 1
refuses them.

### - [x] 205. `clip.edit_original` launches another program at the Edit level (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `clip.edit_original` is never available. Test: `tests_app::mcp_command_levels_follow_what_commands_do`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:630`: `clip.edit_original` runs `sysui::open_external` (`src/filecmds.rs:1347`), handing the
source path to explorer, open or xdg-open (the default application), but its title has no "..." and its
group isn't excluded, so `command_level` returns Some(2). The module's guardrail says commands that
"launch other programs ... are never available". With confirmation off, `run_command clip.edit_original`
opens the file in whatever program the system associates, unasked.

**Fix:** an exclusion list in `command_level` for every command that calls `open_external`, `reveal` or
starts a process. **Test:** `command_level("clip.edit_original")` is None, and so for every such id.

### - [x] 206. Assistant commands replace an open dialog (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `run_command` is refused while a window waits for the person. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1185`: `run_command` refuses only during the Save Changes question; commands that set
`self.dialog` unconditionally (every `effect.*`, `edit.convert`, `generate.*`, `edit.insert_silence`,
`edit.interpret_sample_rate`) overwrite it, and the answer just says "ran X". With the Sample Rate
Mismatch dialog up after a drop, `run_command effect.echo` replaces it and the placement is lost; a
half-filled New File or Generate dialog goes the same way.

**Fix:** refuse level ≥ 1 calls (at least those opening a dialog) while `self.screen_busy()` or
`self.dialog.is_some()`, saying why. **Test:** with `Dialog::RateMismatch` open, `run_command
effect.echo` returns Err and the dialog is unchanged.

### - [x] 207. `remove_effect`/`move_effect` leave the rack window and picks on the wrong slots (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `remove_effect` and `move_effect` let go of the rack window, picks and selection in that rack. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1510`: `remove_effect` and `move_effect` change slot indices but leave `rack_window`,
`rack_selected` and `extra.rack_picked` as they were; the UI's remove path (`src/rack.rs:382-384`)
clears them. With slots 1 and 2 picked (or the Rack Effect window on slot 1), the assistant removes
slot 0: the window edits what was slot 2, and the person's Delete removes the wrong effects.

**Fix:** clear or remap them when the target matches, as `mcp_remap_automation` does for automation.
**Test:** with `rack_window = (Track(0), 1)`, `remove_effect` slot 0 leaves it None or `(Track(0), 0)`.

### - [x] 208. "Allow all" survives later permission changes (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: changing the level or the confirmation setting ends Allow all and answers what waits. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:846`: `allow_all` is reset only when the (port, token) pair changes (`running_with`), though
its doc says "or MCP settings change". After Allow all at Edit level, raising the level to Full and
re-ticking "Ask me before each change", `run_command file.save` overwrites the file on disk unasked.

**Fix:** reset `allow_all` (and answer `pending`) when `mcp_level` or `mcp_confirm` change. **Test:** set
`allow_all`, change the level 2→3, run `mcp_service`: `allow_all` is false and `file.save` goes to
`pending`.

### - [x] 209. Held edits run after MCP is disabled (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: edits held during a drag are answered when the MCP settings change. Test: none (timing)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:875`: when the settings change, `mcp_service` answers `pending` but not `held`; held requests
are drained into `incoming` whatever `self.mcp.server` is and run through `mcp_handle`, and `mcp_call`
never checks `prefs.mcp_enabled`. A `remove_track` held while the person presses Preferences' MCP Enable
checkbox runs after the release unticks MCP.

**Fix:** answer every `held` request with `refuse(.., "MCP settings changed")` in that branch, and have
`mcp_call` refuse when MCP is off. **Test:** a held request, `mcp_enabled = false`, `mcp_service`: it is
answered with an error and the session is unchanged.

### - [ ] 210. `set_automation` reuses a lane naming another effect (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:2274`: an existing `AutoParam` is reused by key without checking its `fx_name` still names
the effect in that slot; the panel's reorder, remove and replace don't remap automation (item 119), and
playback skips a lane whose name doesn't match (`src/session.rs:2547`); the stored min/max are the old
effect's. After replacing slot 0's Echo with a Delay, `set_automation fx.0.feedback` answers "2
keyframes" and nothing changes when playing.

**Fix:** if `a.fx_name` differs from the slot's effect, replace the param from `automatable` or refuse
clearly. **Test:** with a stale `AutoParam`, `set_automation` refreshes it or returns Err.

### - [x] 211. `add_clip` and `move_clip` change the person's selection (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `add_clip` keeps the person's selection; `move_clip` moves the selected track with the person's selected clip. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1297`: `add_clip` goes through `add_clip_at`, which selects the new clip and its track
(`src/app.rs:5286-5287`); `move_clip` moves the selected clip to another track without updating
`selected_track` (the UI drag does, `src/ui_multi.rs:4426`). With track 3 selected, an assistant's
`add_clip` on track 0 switches the rack panel to track 0, and the person's next Delete Clip deletes the
assistant's clip.

**Fix:** save and restore `selected_track`/`selected_clip` around `add_clip_at` in the tool; set
`selected_track = to` when the moved clip is the selected one. **Test:** select track 3 / clip X,
`add_clip` on track 0 over MCP: the selection is unchanged.

### - [x] 212. The Allow window's description can be padded or go stale (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: unknown argument names are refused; the Allow window names tracks; a change is refused at Allow if its description changed meanwhile. Test: `tests_app::mcp_leaves_the_persons_windows_and_choices_alone`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:2500`: `describe_call` shows `args.to_string()` cut at 80 characters, and unknown argument
keys are accepted though the schemas say `additionalProperties: false`; a key such as "aaa" sorts first
and fills the 80 characters: `remove_track {"aaa":"tidying, nothing important ....","track":0}` hides
which track goes. Tracks are named by index, and the call runs on whatever holds that index when Allow
is pressed: delete track 1 while `remove_track {track:2}` waits, and Allow deletes what was track 3.

**Fix:** refuse unknown argument keys in `mcp_call`; describe calls from their known arguments with
track and clip names resolved at queue time, and refuse at Allow time if the name changed. **Test:** an
unknown key gives Err; the description of `set_routing` names the track.

### - [ ] 213. A full held queue runs the next edit immediately (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:882`: `self.mcp.held.len() < 64` sends the 65th edit straight to `ready`: it runs during the
drag and before the 64 earlier ones (an `add_track` followed by calls that assume it exists runs out of
order).

**Fix:** answer it "busy, try again" instead of running it. **Test:** with `primary_down`, 65 edits:
none runs and the 65th is refused.

### - [x] 214. `set_effect` `clamp` panics on NaN plug-in ranges (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: set_param refuses a plug-in range that is not finite and limits with `audio::fit`. Test: `tests_review::item128_214_crossed_bounds_do_not_panic`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 5); the same panic is in Generic Controls (`params_ui`, #246)

`src/mcp.rs:1480`: `.clamp(k.min.min(k.max), k.max.max(k.min))` gets NaN for both bounds when a hosted
plug-in reports min = max = NaN, and `f32::clamp` panics on the UI thread. AGENTS.md: avoid `clamp`
whose bounds can cross (NaN bounds panic too).

**Fix:** in `knobs()`, fall back to the `auto_params` range when the plug-in's ends aren't finite, or use
`crate::audio::fit`. **Test:** a `Knob {min: NaN, max: NaN}` through the `set_effect` path returns Err
instead of panicking.

### - [ ] 215. `add_marker`/`set_selection` report times they didn't use (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1422`: `add_marker` limits `t` to the file's length in an inner scope (`:1417`) but answers
with the outer `t`; `set_selection` stores `(a.min(d), b.min(d))` but answers "selected a-b" and accepts
a start past the end. On a 10 s file `add_marker {seconds:500}` answers 500 s (stored at 10 s);
`set_selection {start:20, end:30}` answers 20-30 and stores (10, 10).

**Fix:** answer with the stored values; refuse a start at or past the end. **Test:** both answers name
the stored times and the second call returns Err.

### - [ ] 216. `add_effect` uses 16 instead of `rack::MAX_SLOTS` (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1436`: "that rack is full (16 effects)", while a rack holds `rack::MAX_SLOTS` = 64 in the UI.

**Fix:** use `crate::rack::MAX_SLOTS`. **Test:** `add_effect` succeeds up to `MAX_SLOTS`.

### - [ ] 217. The Bearer scheme is matched case-sensitively (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:309`: `strip_prefix("Bearer ")` matches only that case, though RFC 7235 makes the scheme
case-insensitive: `Authorization: bearer <correct token>` gets "missing or wrong access token".

**Fix:** split off the scheme and compare with `eq_ignore_ascii_case("bearer")`. **Test:** a post with
a lower-case scheme gets 200.

### - [ ] 308. `add_clip` rate check reads the placeholder's rate (Medium)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`src/mcp.rs:1453`: the new check reads `f.data.rate` from the placeholder (48000 for imports, the
session rate for session media). Session at 48 kHz, a 44.1 kHz WAV just opened: `add_clip` passes,
places a 0 s clip, and when the decode arrives the file is 44.1 kHz in a 48 kHz session.

**Fix:** refuse `add_clip` while `self.imports.is_pending(id)`, or queue it and check the rate when the
import ends. **Test:** `add_clip` of a pending import is refused (or waits) and never makes a 0 s clip.
