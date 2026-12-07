# Code review findings: MCP

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 6. MCP: request line and headers read without a size bound (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `fix/review-items-5` (not committed yet): each line of the request head is read through what is left of `MAX_HEAD` (`mcp::head_line`); a longer one is answered 431 without growing. Test: `tests_review::item6_an_endless_request_line_is_refused`
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:262` and `:272`: `read_line` reads until a newline however long the line is;
`MAX_HEAD` is checked only after the line is in memory. A local program can send one endless line
and the app's memory grows until it runs out. (AbleCraft's copy of this code already bounds it.)

**Fix:** read through `reader.by_ref().take((MAX_HEAD - head) as u64 + 1)`, as
`ablecraft/src/mcp_live.rs:321` does, and answer 431 when the bound is reached.

### - [x] 7. MCP: connection limit checked, then counted (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `fix/review-items-5` (not committed yet): a connection place is taken by one compare-and-swap that never passes the limit (`mcp::ConnSlot`) and given back in `Drop`, a panicking connection thread or a thread that can't start included. Test: `tests_review::item7_connection_places_never_drift`
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:178`: `active.load(...) >= MAX_CONNECTIONS` and the later `fetch_add` are two steps,
and a connection thread that panics never runs `fetch_sub`, so the count can drift.

**Fix:** a guard type that does `fetch_add` with a compare-and-swap loop (refusing above the
limit) and `fetch_sub` in `Drop`, like AbleCraft's connection slot (`mcp_live.rs:199`).

### - [x] 33. Times from assistants have no upper limit (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `seconds()` and `key_spec` accept 0..`panels::TIME_MAX` (the time fields' limit, one constant); `set_playhead` and `set_selection` use `seconds()`. Test: `tests_review::item33_assistant_times_have_a_limit`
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

### - [x] 86. More level-1 commands that open windows or write preferences (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `window.command_palette` is never available; `view.theme_toggle` and `view.spectral_log` (they rewrite the preferences) are level 2. Test: `tests_review::item86_more_command_levels`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:624`: all of `window.*` and `view.*` get level 1, so `window.plugin_manager` opens the
Plug-In Manager (`src/commands.rs:1566`, its Scan button scans plug-ins), `window.command_palette`
opens the palette, and `view.theme_toggle` / `view.spectral_log` rewrite `preferences.json`
(`src/commands.rs:1343`, `:1406`), with no question asked.

**Fix:** add them to item 31's exception list (plug-in manager and palette never; the preference
writers at level 2 or never). **Test:** `command_level` of the first two is `None`, of
`view.theme_toggle` not `Some(1)`.

### - [x] 87. Slow connections fill every MCP slot (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a request has 10 s to arrive, head and body, checked between reads (`time_left`, `read_body`), and a connection over the limit is answered 503 at once. Test: `tests_review::item87_90_217_mcp_http_answers`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:254`: each connection has a 5 s timeout per read but no deadline for the request, and
at most 8 are served; more are dropped without an answer. Eight connections sending a byte every 4 s
keep every real request out. Separate from items 6 (size) and 7 (counting).

**Fix:** a deadline for the head and body (about 10 s) checked between reads, and a 503 for a
connection over the limit instead of a silent drop. **Test:** with 8 trickling connections, a 9th
`post` is answered within the deadline after they are cut off.

### - [x] 88. `clip` with a named track edits the wrong target (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `mcp_rack` and `env_target` refuse `clip` with a named track. Test: `tests_review::item88_a_clip_with_a_named_track_is_refused`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:1756`: `mcp_rack` returns the Master or file rack without looking at `clip`, and
`env_target` (`:2247`) does the same for `set_automation`/`set_curve`:
`set_effect {track:"master", clip:0, ...}` changes the Master's first effect.

**Fix:** refuse `clip` with a string `track` ("clips belong to tracks: give a track index"). **Test:**
both calls return Err and leave the Master unchanged.

### - [x] 89. The stdio bridge drops failed batches (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the bridge answers a failed batch with one error for each element with an id (`bridge_error`), MCP off too. Test: `tests_review::item89_the_bridge_answers_a_failed_batch`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); also when MCP is off: `stdio_bridge` reads `id` as `None` for an array, so nothing is written back

`src/mcp.rs:510`: `id` is read from a single object only (`None` for an array), so for a non-RPC
reply (401, 403, 413, 415, 503) or a connection error nothing is written and the client waits for
ever (for example a batch from a 2025-03-26 client after the token changed).

**Fix:** for an array, write one error per element with an id (as `refuse` does). **Test:** the bridge's
answer logic for a batch against a 401 gives an array with an error per id.

### - [x] 90. 401 and 413 sent before reading the body (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): every refusal after the head (403, 404, 405, 401, 413) reads the declared body first, up to `MAX_BODY`, within the deadline. Test: `tests_review::item87_90_217_mcp_http_answers` (a 3 KB POST with a bad token reads back 401)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3); the 403, 404, 405 and 411 answers are also sent before the body is read

`src/mcp.rs:311`: the comment at `:341` says answering before the body can reset the connection on
Windows. After "New token", a client with the old token sending a 3 KB POST sees "connection reset"
and the bridge reports "is AudioCraft running with MCP on?" instead of the token message.

**Fix:** read and discard up to `MAX_BODY` of a declared body before 401 or 413 (or shut down the write
side and drain briefly). **Test (Windows):** a large POST with a bad token reads back the 401 status
line.

### - [x] 91. Notifications reach the Allow window (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): a message without an id is no edit, never put before the person, and `refuse` gives it no answer. Test: `tests_review::item91_notifications_never_wait_for_the_person`
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 3, MCP)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:943`: `mcp_one` returns `None` for messages without an id before calling the tool, yet
`mcp_waits_for_person` queues such an edit for Allow; Allow does nothing, and Deny or a timeout
answers it through `refuse` with `id: null`, which a notification must never get.

**Fix:** skip messages without an `id` in `mcp_waits_for_person` and `is_edit`; `refuse` returns `None`
for a single message without an id. **Test:** that message with confirmation on adds no pending entry
and is answered 202.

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

### - [x] 210. `set_automation` reuses a lane naming another effect (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): an effect lane whose slot holds another effect is made afresh by `set_automation` (label, effect, range; old keyframes dropped) and refused by `set_curve`; a lane whose effect is gone is refused. Test: `tests_review::item210_a_stale_effect_lane_is_refreshed`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:2274`: an existing `AutoParam` is reused by key without checking its `fx_name` still names
the effect in that slot; the panel's reorder, remove and replace don't remap automation (item 119), and
playback skips a lane whose name doesn't match (`src/session.rs:2547`); the stored min/max are the old
effect's. After replacing slot 0's Echo with a Delay, `set_automation fx.0.feedback` answers "2
keyframes" and nothing changes when playing.

**Fix:** if `a.fx_name` differs from the slot's effect, replace the param from `automatable` or refuse
clearly. **Test:** with a stale `AutoParam`, `set_automation` refreshes it or returns Err.

### - [x] 213. A full held queue runs the next edit immediately (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): with 64 edits held during a drag, the next is answered "busy, try again" (`while_dragging`), never run ahead of them. Test: `tests_review::item213_a_full_held_queue_refuses`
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

### - [x] 215. `add_marker`/`set_selection` report times they didn't use (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `add_marker` and `set_selection` answer with the stored times; a Waveform selection starting at or past the end is refused. Test: `tests_review::item215_answers_name_the_stored_times`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1422`: `add_marker` limits `t` to the file's length in an inner scope (`:1417`) but answers
with the outer `t`; `set_selection` stores `(a.min(d), b.min(d))` but answers "selected a-b" and accepts
a start past the end. On a 10 s file `add_marker {seconds:500}` answers 500 s (stored at 10 s);
`set_selection {start:20, end:30}` answers 20-30 and stores (10, 10).

**Fix:** answer with the stored values; refuse a start at or past the end. **Test:** both answers name
the stored times and the second call returns Err.

### - [x] 216. `add_effect` uses 16 instead of `rack::MAX_SLOTS` (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `add_effect` uses `rack::MAX_SLOTS` for the check and the message. Test: `tests_review::item216_add_effect_up_to_the_rack_limit`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:1436`: "that rack is full (16 effects)", while a rack holds `rack::MAX_SLOTS` = 64 in the UI.

**Fix:** use `crate::rack::MAX_SLOTS`. **Test:** `add_effect` succeeds up to `MAX_SLOTS`.

### - [x] 217. The Bearer scheme is matched case-sensitively (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the Authorization scheme is compared without case. Test: `tests_review::item87_90_217_mcp_http_answers`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 3, MCP)

`src/mcp.rs:309`: `strip_prefix("Bearer ")` matches only that case, though RFC 7235 makes the scheme
case-insensitive: `Authorization: bearer <correct token>` gets "missing or wrong access token".

**Fix:** split off the scheme and compare with `eq_ignore_ascii_case("bearer")`. **Test:** a post with
a lower-case scheme gets 200.
