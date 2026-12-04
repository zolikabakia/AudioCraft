# Code review findings: MCP

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 6. MCP: request line and headers read without a size bound (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-03, still present

`src/mcp.rs:262` and `:272`: `read_line` reads until a newline however long the line is;
`MAX_HEAD` is checked only after the line is in memory. A local program can send one endless line
and the app's memory grows until it runs out. (AbleCraft's copy of this code already bounds it.)

**Fix:** read through `reader.by_ref().take((MAX_HEAD - head) as u64 + 1)`, as
`ablecraft/src/mcp_live.rs:321` does, and answer 431 when the bound is reached.

### - [ ] 7. MCP: connection limit checked, then counted (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-03, still present

`src/mcp.rs:178`: `active.load(...) >= MAX_CONNECTIONS` and the later `fetch_add` are two steps,
and a connection thread that panics never runs `fetch_sub`, so the count can drift.

**Fix:** a guard type that does `fetch_add` with a compare-and-swap loop (refusing above the
limit) and `fetch_sub` in `Drop`, like AbleCraft's connection slot (`mcp_live.rs:199`).

### - [ ] 30. A confirmed batch runs more than the person saw (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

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

### - [ ] 31. "Navigate & play" may start recording, unasked (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-03, still present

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
- **Re-checked:** 2026-12-03, still present

`src/mcp.rs:2048`: `seconds()` accepts any finite value of 0 or more, used for the playhead, the
selection, clip starts, markers and keyframes. The UI's time fields stop at `TIME_MAX` (1e7 s,
`src/panels.rs:170`). A clip at `1e300` s makes the session that long (item 32), and time-to-frame
conversions saturate.

**Fix:** reject (or clamp to) `TIME_MAX` in `seconds()` and in `key_spec`, and use the same constant
in both places. Test: `set_playhead` with 1e300 is refused.

### - [ ] 78. MCP does not restart after a settings change (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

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

### - [ ] 79. Edits held while dragging are held again and again (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:875`: once the oldest held edit passes `HOLD_WHILE_DRAGGING`, `held` is drained into
`incoming`, but the loop below holds them again (`held` is empty, so the freshness check passes) with
a new `Instant::now()`. A 30 s drag holds the edit until the mouse comes up; past 75 s the HTTP side
answers 504, the edit still runs later, and an assistant that retries gets it applied twice.

**Fix:** send the edits released for timing out straight to `ready` (run the hold check over new
requests only). **Test:** with `primary_down` for more than 5 s, one `set_track` is answered (or
pending) after `HOLD_WHILE_DRAGGING` and `held` is empty.

### - [ ] 80. Requests run after their client gave up (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:868`: `serve` answers 504 after 75 s, but the `McpRequest` stays in the channel (or
`held`) and `mcp_service` runs it without checking its age. With the app's frames stalled (a long
load; possibly while minimised, unconfirmed), an assistant that sends `remove_track 2` twice after
two 504s gets tracks 2 and 3 deleted when the window comes back.

**Fix:** an `arrived: Instant` (or deadline) in `McpRequest`; refuse, without running, a request older
than the server's wait, held ones included. **Test:** an `McpRequest` stamped 80 s ago is not run and
the session is unchanged.

### - [ ] 81. No-op assistant edits take over the person's undo step (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:1253`: `session_push` (`src/app.rs:2733-2744`) names the current step when the session is
unchanged instead of adding one, and every MCP tool calls it even for a no-op: `set_track` (here),
`set_clip` (`:1383`), `set_routing` (`:1641`), `set_automation` (`:1712`), `set_curve` (`:1743`), and
`set_effect`/`remove_effect`/`move_effect` via `rack_set` (`:1500`, `:1516`, `:1546`). The person
moves a clip; the assistant mutes an already-muted track; History now says "Assistant: Track",
`get_changes` credits the assistant, and Ctrl+Z on it undoes the person's move.

**Fix:** compare `hist_state()` before and after in the tools; on no change add no step and answer
"nothing changed". **Test:** after a person's step, `set_track` with the current values leaves the
History label and length unchanged.

### - [ ] 82. `set_routing` changes things and then refuses (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:1609`: `io.output` (`:1609`) and `send.target`/`send.on` (`:1616-1617`) are written
before checks that can fail (`route_named` for `send_to`, `:1613`; `send_on` without a target, `:1623`);
those errors return without `touch()` or an undo step and the change stays.
`set_routing {track:1, output:"Bus A", send_to:"NoSuchBus"}` routes track 1 to Bus A and answers an
error; the change is later recorded as "Edit" by "you".

**Fix:** check every argument first, then apply them all (or restore a copy of the track on error).
**Test:** that call returns Err and track 1's output is still "Master".

### - [ ] 83. `add_clip` skips the sample-rate question (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:1297`: the tool calls `add_clip_at` directly; the UI goes through `place_file`
(`src/app.rs:5119-5145`), which shows the Sample Rate Mismatch dialog. A 44.1 kHz file in a 48 kHz
session plays about 8.8 % fast and sharp, the "keep it as it is" choice nobody made.

**Fix:** convert to the session's rate as the dialog's default does (as an undoable "Convert Sample
Rate" step), or refuse; say in the answer what was done. **Test:** adding a 44.1 kHz file to a 48 kHz
session through `mcp_call` gives a 48 kHz clip file (or a refusal).

### - [ ] 84. `remove_track` leaves the selection on the wrong track (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:1570`: `remove_track` only clamps `selected_track` to the new length. The person selects
track 3, the assistant removes track 0, and `selected_track` 3 is now the old track 4: Delete Track or
a rack change then acts on the wrong track.

**Fix:** `if i < s.selected_track { s.selected_track -= 1 }` before the clamp; check other index-keyed
views (an open Track EQ or rack on `RackTarget::Track(i)`). **Test:** select track 3, remove track 0
over MCP: `selected_track == 2` and the same track id.

### - [ ] 85. Assistant edits without Undo (Medium)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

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

`src/mcp.rs:254`: each connection has a 5 s timeout per read but no deadline for the request, and
at most 8 are served; more are dropped without an answer. Eight connections sending a byte every 4 s
keep every real request out. Separate from items 6 (size) and 7 (counting).

**Fix:** a deadline for the head and body (about 10 s) checked between reads, and a 503 for a
connection over the limit instead of a silent drop. **Test:** with 8 trickling connections, a 9th
`post` is answered within the deadline after they are cut off.

### - [ ] 88. `clip` with a named track edits the wrong target (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:1756`: `mcp_rack` returns the Master or file rack without looking at `clip`, and
`env_target` (`:2247`) does the same for `set_automation`/`set_curve`:
`set_effect {track:"master", clip:0, ...}` changes the Master's first effect.

**Fix:** refuse `clip` with a string `track` ("clips belong to tracks: give a track index"). **Test:**
both calls return Err and leave the Master unchanged.

### - [ ] 89. The stdio bridge drops failed batches (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:510`: `id` is read from a single object only (`None` for an array), so for a non-RPC
reply (401, 403, 413, 415, 503) or a connection error nothing is written and the client waits for
ever (for example a batch from a 2025-03-26 client after the token changed).

**Fix:** for an array, write one error per element with an id (as `refuse` does). **Test:** the bridge's
answer logic for a batch against a 401 gives an array with an error per id.

### - [ ] 90. 401 and 413 sent before reading the body (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:311`: the comment at `:341` says answering before the body can reset the connection on
Windows. After "New token", a client with the old token sending a 3 KB POST sees "connection reset"
and the bridge reports "is AudioCraft running with MCP on?" instead of the token message.

**Fix:** read and discard up to `MAX_BODY` of a declared body before 401 or 413 (or shut down the write
side and drain briefly). **Test (Windows):** a large POST with a bad token reads back the 401 status
line.

### - [ ] 91. Notifications reach the Allow window (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)

`src/mcp.rs:943`: `mcp_one` returns `None` for messages without an id before calling the tool, yet
`mcp_waits_for_person` queues such an edit for Allow; Allow does nothing, and Deny or a timeout
answers it through `refuse` with `id: null`, which a notification must never get.

**Fix:** skip messages without an `id` in `mcp_waits_for_person` and `is_edit`; `refuse` returns `None`
for a single message without an id. **Test:** that message with confirmation on adds no pending entry
and is answered 202.
