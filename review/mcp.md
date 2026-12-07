# Code review findings: MCP

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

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

### - [x] 85. Assistant edits without Undo (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: an assistant's session marker is an undo step; the Allow window says when a change can't be undone (saving, the open file's effects or markers). Test: none (window text)
- **Note:** 2026-12-07 01:46 UTC: the marker part is proven (`tests_review::item85_an_assistant_marker_is_an_undo_step` fails without `session_push`); the Allow window's "cannot be undone" text (`mcp_undoable`, private to `mcp.rs`) is only read, not tested.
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
