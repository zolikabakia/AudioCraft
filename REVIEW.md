# AudioCraft code review

Review of AudioCraft's own code (`src/`, `build.rs`, `installer/`, `scripts/`), 3 December 2026,
at commit `76a2b79`. Items 14-181 come from a second, part-by-part reading of `src/` at `a09fb33`
(audio engine: `engine.rs`, `audio.rs`, `par.rs`, `peakcache.rs`, then the mix render in
`session.rs`, `Chain` in `dsp.rs` and `PluginProc` in `plugins.rs`; network: `instance.rs`, `ffmpeg.rs`; MCP: `mcp.rs`; files, effects, interface, and tests, build and startup: see the table below). The vendored libraries (`vendor/`, CraftLibs and the crates) are not reviewed.

Two lists are kept:

- **This file and `review/`:** findings from reading the code, with a fix for each. This file has
  the method, the progress and the Work list, one row per finding; each finding's full write-up
  (where, what happens, the fix, the test, its status and dates) is in its category's file under
  `review/`.
- **The issues "Automated review: fix list (<branch>)":** one per branch, rewritten on every push
  to that branch by the Review workflow (`.github/workflows/review.yml`): clippy lints in the
  project's own code and known security holes in its dependencies (cargo audit). Branches never
  overwrite each other's list; a deleted branch's issue is closed and kept. The same report is on
  each run's summary page.

Overall the code is careful: the MCP server checks Host, Origin and a token, saving goes through
atomic writes, and the never-crash rule shows. The findings in the Work list are mostly about the real-time
audio thread and a few edges.

## How the review goes

The review has three layers. Each one is written down here, because the reviewer reads this
file **from `main`**: a change to this section takes effect for `/code-review` only once it is
merged into `main`.

### Layer 1: `/code-review`, one part at a time

Each part below runs as its own background review:

```
/code-review high --max-findings all <the part's files> — <the part's prompt>
```

- `--max-findings all`: the default cap of 10 findings per run cuts real findings; never use it.
- Each finding comes back with a file and line, a summary, a concrete failure case and a
  severity: `important` (a bug), `pre_existing` (already there), `nit` (minor).
- `/code-review` also checks the rules of a `CLAUDE.md`; this repository keeps its rules in
  `AGENTS.md`, so name `AGENTS.md` in each prompt (below) until a `CLAUDE.md` points to it.
- The review only reads. Fixes are separate changes, made when asked for (see "How a finding is
  tracked").

### Layer 2: what is reviewed and how findings are kept

- **Reviewed:** AudioCraft's own code: `src/`, `build.rs`, `installer/`, `scripts/`, `tools/`
  (committed files only), `.github/`. **Not reviewed:** `vendor/` (CraftLibs, SoundCraft, the
  crates), except to check what AudioCraft's code relies on.
- **Two lists:** this file with `review/` (findings from reading the code) and the issue
  "Automated review: fix list (<branch>)" for each branch (clippy and cargo audit, rewritten on
  every push).
- **Existing findings:** a review skips what the Work list already holds (search `review/` for
  the file and line), but says whether each one it meets is still present (that is its re-check,
  see below).
- **Keep this file short.** Reviews read only the first 150 KB of REVIEW.md, so full write-ups go
  in `review/`, never here; this file holds the method, the progress and one Work list row per
  finding.

**How a finding is tracked.** Every finding gets the next number (numbers are never reused), a
row in the Work list under its category, and a section in its category's file under `review/`
(AGENTS.md: every crash fix ships with a regression test), in this form:

```
### - [ ] N. What goes wrong, in a few words (Priority)

- **Status:** Open
- **Found:** YYYY-MM-DD, commit `abc1234` (which review)
- **Re-checked:** YYYY-MM-DD, still present

`src/file.rs:123`: what happens and when, with a concrete case.

**Fix:** what to change. **Test:** the test that proves it.
```

When a fix goes in, tick the box (`- [x]`) and add a **Fixed:** line (date and commit), then a
**Verified:** line; the Work list row gets the same dates.

| Status | Meaning |
|---|---|
| Open | Found, not fixed |
| Fixed | A change fixing it is in (commit named in the section) |
| Verified | The fix's test fails without the fix and passes with it, and a re-read confirms it |
| Won't fix | Decided against (the reason in the section) |
| Gone | No longer present (code removed or changed for another reason) |
| Fixed in part, see #N | A fix went in but left part of the problem, or brought in a new one; finding N holds what is left |

Dates (YYYY-MM-DD): **Found** when it was written down, **Fixed** when the fix went in, **Verified**
when it was checked as above, **Re-checked** the last review that met it still present (or not).
Priority: **High** a crash, data loss, or a dropout in normal use; **Medium** wrong results,
freezes or a security gap in a likely situation; **Low** rare cases, small costs, hardening
(something that cannot happen today because every caller is careful, marked "(hardening)").

### Layer 3: the parts, their order and their focus

Every part's prompt starts with the same opening, then its checklist:

> Full-file review, not a diff: read every line of these files as they are on `main`. Follow a
> call into another file when it decides whether something is a bug (which thread runs it, what
> a caller guarantees). Skip findings already in REVIEW.md's Work list or in `review/`, but say for
> each one you meet whether it is still present. Check the rules in AGENTS.md (never crash: no `unwrap` on outside data, no
> `clamp` whose bounds can cross; atomic writes; paths per docs/PATHS-AND-RECENT.md). For each
> finding give: file and line, what happens and when (the input or state that causes it), a
> fix, and a test that would prove the fix.

| # | Part | Files | Checklist | Status |
|---|---|---|---|---|
| 1 | Audio engine | `engine.rs`, `audio.rs`, `par.rs`, `peakcache.rs`; in `session.rs` the mix render (`ChainCache`, `render_mix`, `track_signal`, `Delay`, `MixRender`); `Chain` in `dsp.rs`; `PluginProc` in `plugins.rs` | Plain bugs; audio-thread hazards (allocation, locks, waiting, plug-in calls from the wrong thread, panics); thread safety between the UI, workers and callbacks; NaN, overflow, division by zero and denormals; sample-rate and device changes; `unsafe` that isn't safe | Fixed |
| 2 | Network | `instance.rs`; the decoder search and download in `ffmpeg.rs` | Untrusted input from other programs and the network; local sockets other accounts can reach; files with secrets and their permissions; programs started and where they are found | Read by hand 2026-12-03 (items 26-29); `/code-review` 2026-12-03 at `60a7cea5`: items 63-77 added, items 8, 9, 11, 26-29 re-checked (still present); round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 191-200 added; fixes in `e1bd92e8`: 63 complete, 26, 65, 76 in part; items 9, 27-29, 64, 66-75, 77, 135, 178 re-checked (still present) |
| 3 | MCP | `mcp.rs` | The server's sign-in, Host/Origin checks, size limits and time limits; permission levels and what each command really does; the Allow/Deny step; every tool's input (indices, times, names); edits that skip Undo | Read by hand 2026-12-03 (items 30-33); `/code-review` 2026-12-03 at `60a7cea5`: items 78-91 added, items 6, 7, 9, 27, 30-33 re-checked (still present; 32 through `clip.mixdown_new`); round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 201-217 added; MCP side of `e1bd92e8` checked (123 holds; 120, 184, 185 still open there); items 6, 7, 9, 30-33, 78-91, 124, 129, 141, 153, 184, 185 re-checked (still present) |
| 4 | Files: open, import, export | the rest of `session.rs`, `sesx.rs`, `export.rs`, `filecmds.rs`, `relink.rs`, `imports.rs`, `library.rs`, `workspace.rs`, `video.rs`, `compat.rs`, `probe.rs`, `assoc.rs`, the rest of `ffmpeg.rs` | Damaged or hostile files (a file from anywhere must never crash AudioCraft); huge sizes and memory; overflow and indexing; paths, links, network shares; half-finished writes losing a session or a file; temporary files that collide; export that writes the right thing; sessions replacing each other cleanly | Partly read by hand 2026-12-03 (items 32, 34-37); `/code-review` 2026-12-03 at `60a7cea5`: items 92-116 added (117 from the user's report), items 4, 8, 11, 12, 15, 26, 29, 32, 34-37, 41, 63, 65, 76 re-checked (still present); round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 218-237 added; fixes in `e1bd92e8`: 8, 99 complete, 92-94, 104, 106, 107, 111, 117, 150 in part; items 11, 14, 32, 35-37, 95-97, 100, 102, 103, 105, 108-110, 112-116, 195 re-checked (still present); 16, 17, 21, 54, 55, 62 (in `audio.rs`) not re-checked |
| 5 | Effects | the rest of `dsp.rs`, `fx2.rs`, `fx3.rs`, `fft.rs`, `spectral.rs`, `curves.rs`, `equi.rs`, `craftfx.rs`, `tract.rs`, `rack.rs`, `lanes.rs`, `speech.rs`, the rest of `plugins.rs`, `plugdock.rs` | Allocation and locks while processing; crashes from bad lengths, rates or settings (from files and MCP); NaN, denormals and unstable feedback; tails and latency; sample-rate changes; out-of-range settings; speech text reaching a shell | Scanned 2026-12-03 (items 34, 38); `/code-review` 2026-12-04 at `60a7cea5`: items 118-135 added, items 34 and 38 extended, items 3, 10, 39, 47, 48, 50 re-checked (still present); items 22, 23, 52 (in `Chain`, part 1) not re-checked; round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 238-257 added; fixes in `e1bd92e8`: 3 complete, 118, 125 in part; items 10, 38, 39, 47, 50, 119, 121, 124, 126-135, 184, 185, 214 re-checked (still present); 22, 23, 52 (`Chain`, part 1) not re-checked |
| 6 | Interface | `app.rs`, `commands.rs`, `keys.rs`, `shortcuts.rs`, `menus.rs`, `menus_more.rs`, `dialogs.rs`, `panels.rs`, `layout.rs`, `dock.rs`, `ui_wave.rs`, `ui_multi.rs`, `prefs.rs`, `prefs_ui.rs`, `theme.rs`, `fx_ui.rs`, `tract_ui.rs`, `cmenu.rs`, `cw.rs`, `sysui.rs`, `icon.rs`, `lucide.rs`, `workflows.rs`, `extras.rs`, `procs.rs`, `sysinfo.rs`, `bench.rs` | Crashes from stale selections and ids after deletes, non-ASCII text, `clamp` in layout; NaN in drawing; loops sized by user data; slow work every frame (disk, decoding on the UI thread); edits that skip Undo or don't restore exactly; commands missing from `commands.rs` or the docs | Scanned 2026-12-03 (items 39-40); `/code-review` 2026-12-04 at `60a7cea5`: items 136-157 added, items 8, 11, 14, 36, 39, 40 re-checked (still present); items 32, 70 not re-checked. Read lightly (worth a second pass): most of `theme.rs` and `dialogs.rs`, `lucide.rs`, `icon.rs`, the clip drawing in `ui_multi.rs`; round 2 `/code-review` 2026-12-04 at `2477a1ac`: items 258-267 added (second pass given to `icon.rs`, `lucide.rs`, the knobs and meters in `theme.rs`, the risky parts of `dialogs.rs`, the clip drawing in `ui_multi.rs`; the rest searched, not read line by line); interface side of `e1bd92e8` checked: 143 complete, 117's fix closes files the user is editing (259); items 40, 138, 142, 144, 145, 151 re-checked (still present); 70, 136, 141, 146, 147, 153-157 not re-checked |
| 7 | Tests, build and startup | `tests*.rs`, `main.rs`, `build.rs`, `installer/`, `scripts/`, `tools/` (committed), `.github/` | Tests that can't fail or fail at random; missing tests for the worst findings; startup and command-line bugs; the build, packaging and CI scripts (what they download, sign or publish) | `/code-review` 2026-12-04 at `60a7cea5`: items 158-181 added, items 4, 12, 26 re-checked (still present); items 63, 77, 89 not re-checked. Read lightly: `tests.rs`, `tests_app.rs`, `tests_rules.rs` (harness and risky parts read, the rest searched). To confirm by running: items 160 (uninstall quoting) and 164 (macOS opens) |

When a part's `/code-review` has run and its findings are in the Work list, write its date and
item numbers in the Status column.

### After every review: into the Work list

A review is not done until what it found is written in this file and `review/`, so it can be
worked on later.
The reviewer only reports; whoever ran it (Claude, or a person) writes it down, before the next
part starts:

1. **Each finding the review reports**, confirmed or not (a review's "plausible" ones too, marked
   "(unconfirmed)" in the title), goes into the Work list:
   - **Already listed:** don't add it again. Update the **Re-checked** line in its section; if
     the review says it is gone, set its status to Gone (in the section and the Work list).
   - **New:** the next number; a Work list row under its category (higher priorities first) with
     its priority, one line, status **Open** and today's **Found** date; and a section in its
     category's file under `review/`, in the form above. A category that does not exist yet gets
     a new file in `review/` and a line in the list at the end of this file.
   - **Priority** from what it does, not from the reviewer's label: `important` and
     `pre_existing` are High or Medium by the rules above; `nit` is Low.
2. **The part's Status** in the parts table: the date it ran and the item numbers it added.
3. **One commit for the part** (REVIEW.md and `review/`) on a branch (never on `main`), message
   "REVIEW.md: <part> findings N-M", pushed, with a pull request to `main`. A review that found nothing new is
   written down too (the part's Status, the re-checked dates).

**Working the list later:** take Open items by priority (High first). Each fix is its own change,
made when it is asked for, following AGENTS.md (tests, CHANGELOG, version). The fix sets the item
to **Fixed** with the date and its commit in the item's section (box ticked) and its Work list row; once the fix is shown to be in the code and
proven by a test (or, for a comment-only fix, read), the item is taken off the Work list and its
section out of `review/`; git history keeps the record. Items that need a running app, CI or
hardware to prove stay listed as Fixed.

## Work list

Every finding, by category and then priority. Work from the top of a category, or take all the
**High** ones first; open the finding's section in its category's file (listed at the end) for
where it is, what happens, the fix and the test. When a fix goes in, fill in **Fixed** here and in
its section and tick its box; once it is verified, its row and section are taken out (see "Working the list later"). On 2026-12-07 the list holds 2 High, 32 Medium and 153 Low findings: 170 fixed, 5 fixed in part, 12 open.

| # | Category | Priority | Finding | Status | Found | Fixed | Verified |
|---|---|---|---|---|---|---|---|
| 2 | Audio engine | Medium | The audio callbacks wait on the same lock the interface holds | Fixed in part, see #303 | 2026-12-03 | 2026-12-05 |  |
| 49 | Audio engine | Medium | The audio callbacks take egui's context lock to ask for a repaint | Fixed | 2026-12-03 | 2026-12-05 |  |
| 183 | Audio engine | Medium | Stopping a long recording copies the whole take while holding the engine lock: a dropout at every Stop | Fixed | 2026-12-04 | 2026-12-04 |  |
| 186 | Audio engine | Medium | After a device rate change, automated tracks build and drop hosted plug-ins on the audio thread | Fixed | 2026-12-04 | 2026-12-06 |  |
| 187 | Audio engine | Medium | A plug-in's reported latency has no upper limit and sizes buffers on the audio thread | Fixed | 2026-12-04 | 2026-12-05 |  |
| 18 | Audio engine | Low | Monitored input piles up when no output stream drains it | Fixed | 2026-12-03 | 2026-12-06 |  |
| 19 | Audio engine | Low | The input callback allocates on every buffer | Fixed | 2026-12-03 | 2026-12-06 |  |
| 20 | Audio engine | Low | A loop shorter than one sample would hang the audio thread (hardening) | Fixed | 2026-12-03 | 2026-12-05 |  |
| 24 | Audio engine | Low | The multitrack render allocates on every block | Open | 2026-12-03 |  |  |
| 25 | Audio engine | Low | The read-ahead for delay compensation renders in one callback | Fixed | 2026-12-03 | 2026-12-06 |  |
| 44 | Audio engine | Low | A rate change keeps clip effect chains at the old rate | Fixed | 2026-12-03 | 2026-12-06 |  |
| 51 | Audio engine | Low | Automation is found by a linear scan per sample: dense lanes cost more and more | Fixed | 2026-12-03 | 2026-12-06 |  |
| 52 | Audio engine | Low | A plug-in's latency change leaves a part-wet slot's dry part at the old delay | Fixed | 2026-12-03 | 2026-12-06 |  |
| 53 | Audio engine | Low | An input device whose widest layout is 64-bit float cannot be opened | Fixed | 2026-12-03 | 2026-12-06 |  |
| 57 | Audio engine | Low | The Multitrack output callback allocates its render buffer every block | Fixed | 2026-12-03 | 2026-12-06 |  |
| 58 | Audio engine | Low | A panicking `par::map` worker silently drops its results: uneven channels panic later | Fixed | 2026-12-03 | 2026-12-05 |  |
| 59 | Audio engine | Low | Extra-device warnings in Preferences repeat or vanish | Fixed | 2026-12-03 | 2026-12-06 |  |
| 60 | Audio engine | Low | `build_out` does not guard a 0-channel config (hardening) | Fixed | 2026-12-03 | 2026-12-05 |  |
| 61 | Audio engine | Low | `remap_channels` divides by zero for audio with no channels (hardening) | Fixed | 2026-12-03 | 2026-12-05 |  |
| 188 | Audio engine | Low | Three queues start too small and grow inside the audio callbacks (extra outputs, monitoring, scope) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 189 | Audio engine | Low | New recording chunks are first touched in the input callback: 64 page faults per chunk | Fixed | 2026-12-04 | 2026-12-04 |  |
| 270 | Audio engine | Low | The recording helper thread is spawned unchecked, and old helpers survive a quick Stop/Record | Fixed | 2026-12-04 | 2026-12-04 |  |
| 293 | Audio engine | Low | The monitor queue is sized before the input opens, so it still grows inside the input callback (item 188's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 294 | Audio engine | Low | The part-wet dry delay builds and grows its buffers inside the audio callback (item 52's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 296 | Audio engine | Low | Scrubbing with a latency plug-in is silent and a jump during the pre-roll feeds old audio (item 25's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 298 | Audio engine | Low | A replaced automation lane keeps the old lane's last value, so its first value can be skipped (item 51's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 309 | Audio engine | Low | On a loop, the read-ahead wraps clip audio but not effect automation or rack options (item 46's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 310 | Audio engine | Low | A built effect is applied without checking it is still current (old rate or older settings) (item 186's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 315 | Audio engine | Low | The output callback's comment still says the lock is waited for a quarter of the buffer (item 303's fix waits most of it) | Open | 2026-12-07 |  |  |
| 27 | Security and network | Medium | On Linux and macOS the hand-over and MCP tokens are in files other accounts can read | Fixed | 2026-12-03 | 2026-12-05 |  |
| 64 | Security and network | Medium | After Download a free decoder, Preferences > Video snaps back to it and rescans the disk every frame | Fixed | 2026-12-03 | 2026-12-05 |  |
| 69 | Security and network | Medium | A stalled decoder download stays "Downloading..." forever; curl may follow redirects to http | Fixed | 2026-12-03 | 2026-12-05 |  |
| 162 | Security and network | Medium | The installer runs a planted `powershell`, `reg` or `cmd` from its own folder (Windows) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 165 | Security and network | Medium | CI runs unpinned actions and toolchain while holding write tokens | Fixed | 2026-12-04 | 2026-12-06 |  |
| 191 | Security and network | Medium | The new FFmpeg `trusted()` check takes the uid from `$HOME`, follows links and refuses the bundled copy for a second account (macOS) | Fixed | 2026-12-04 | 2026-12-04 |  |
| 271 | Security and network | Medium | Item 191's fix refuses every symlink, so Homebrew's FFmpeg (a link into Cellar) is no longer found on macOS | Fixed | 2026-12-04 | 2026-12-05 |  |
| 9 | Security and network | Low | Access tokens come from a hasher, not the system's random source | Fixed | 2026-12-03 | 2026-12-06 |  |
| 28 | Security and network | Low | One slow local connection holds the file hand-over listener | Fixed | 2026-12-03 | 2026-12-06 |  |
| 29 | Security and network | Low | Download a free decoder runs what it downloaded without checking it | Open | 2026-12-03 |  |  |
| 66 | Security and network | Low | A new start trusts any program that answers "ok" on the port in `instance.json` | Fixed | 2026-12-03 | 2026-12-06 |  |
| 67 | Security and network | Low | The new start reads the running instance's answer with no size limit | Fixed | 2026-12-03 | 2026-12-06 |  |
| 72 | Security and network | Low | Opening and closing a second AudioCraft leaves the first one deaf to double-clicked files | Fixed in part | 2026-12-03 | 2026-12-06 |  |
| 73 | Security and network | Low | Handing over more than 256 files drops the rest without a word | Fixed | 2026-12-03 | 2026-12-06 |  |
| 74 | Security and network | Low | A file can open twice: the listener opens a request whose sender already gave up | Fixed | 2026-12-03 | 2026-12-06 |  |
| 75 | Security and network | Low | The open-files thread spins at full CPU when `accept` keeps failing | Fixed | 2026-12-03 | 2026-12-06 |  |
| 76 | Security and network | Low | The decoders folder can fall back to a relative path or the shared `/tmp` | Fixed | 2026-12-03 | 2026-12-06 |  |
| 194 | Security and network | Low | The decoders folder is not checked to be private: another account can plant a decoder that Detect runs | Fixed | 2026-12-04 | 2026-12-06 |  |
| 197 | Security and network | Low | A relative decoder path in the preferences is checked against the working folder but run through the search order | Fixed | 2026-12-04 | 2026-12-06 |  |
| 198 | Security and network | Low | The hand-over listener opens relative paths against the running instance's working folder | Fixed | 2026-12-04 | 2026-12-06 |  |
| 287 | Security and network | Low | The FFmpeg trust check follows links but checks only the first link and the final file, not the links between | Fixed | 2026-12-05 | 2026-12-05 |  |
| 78 | MCP | Medium | After "New token" (or any MCP setting change) on a fixed port, the server does not start again and never retries | Fixed | 2026-12-03 | 2026-12-05 |  |
| 79 | MCP | Medium | While the mouse stays down, an assistant's edit is held for ever, then may run twice | Fixed | 2026-12-03 | 2026-12-05 |  |
| 80 | MCP | Medium | A request whose HTTP connection gave up (504) still runs later | Fixed | 2026-12-03 | 2026-12-05 |  |
| 85 | MCP | Medium | Some assistant edits cannot be undone although the Allow window promises Ctrl+Z | Fixed | 2026-12-03 | 2026-12-05 |  |
| 209 | MCP | Medium | Edits held during a drag still run after MCP is turned off | Fixed | 2026-12-04 | 2026-12-05 |  |
| 6 | MCP | Low | Request line and headers are read without a size bound | Fixed | 2026-12-03 | 2026-12-07 |  |
| 7 | MCP | Low | The connection limit can be exceeded (check, then count) | Fixed | 2026-12-03 | 2026-12-07 |  |
| 33 | MCP | Low | Times from assistants have no upper limit (the UI's time fields stop at 1e7 s) | Fixed | 2026-12-03 | 2026-12-06 |  |
| 86 | MCP | Low | More commands at "Navigate & play" open windows or rewrite preferences than item 31 lists | Fixed | 2026-12-03 | 2026-12-06 |  |
| 87 | MCP | Low | Eight slow local connections block MCP for everyone, no token needed | Fixed | 2026-12-03 | 2026-12-06 |  |
| 88 | MCP | Low | A `clip` argument is ignored with track "master" or "file": another rack or envelope is edited | Fixed | 2026-12-03 | 2026-12-06 |  |
| 89 | MCP | Low | The `--mcp-stdio` bridge never answers a batch whose HTTP request fails | Fixed | 2026-12-03 | 2026-12-06 |  |
| 90 | MCP | Low | A wrong token is answered before the body is read: on Windows the client may lose the answer | Fixed | 2026-12-03 | 2026-12-06 |  |
| 91 | MCP | Low | A `tools/call` notification (no id) is put before the person but can never run | Fixed | 2026-12-03 | 2026-12-06 |  |
| 210 | MCP | Low | `set_automation` reports success for a stale lane whose effect was replaced, which never plays | Fixed | 2026-12-04 | 2026-12-06 |  |
| 213 | MCP | Low | The 65th edit held during a drag runs at once, before the 64 sent earlier | Fixed | 2026-12-04 | 2026-12-06 |  |
| 214 | MCP | Low | `set_effect` panics for a plug-in parameter whose range is NaN (`clamp` with NaN bounds) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 215 | MCP | Low | `add_marker` and `set_selection` (Waveform) answer the time asked for, not the time used | Fixed | 2026-12-04 | 2026-12-06 |  |
| 216 | MCP | Low | `add_effect` refuses a 17th effect though racks hold 64 | Fixed | 2026-12-04 | 2026-12-06 |  |
| 217 | MCP | Low | A lower-case "bearer" auth scheme is refused with 401 | Fixed | 2026-12-04 | 2026-12-06 |  |
| 15 | Files: open, import, export | Medium | Every MP3/AAC export uses the same temporary WAV | Fixed | 2026-12-03 | 2026-12-04 |  |
| 97 | Files: open, import, export | Medium | A video's sound is imported with no memory check, holding two full copies | Fixed | 2026-12-03 | 2026-12-05 |  |
| 98 | Files: open, import, export | Medium | The MP3/AAC bit rate chosen in Export is ignored: every file is 256 kbit/s | Fixed | 2026-12-03 | 2026-12-04 |  |
| 117 | Files: open, import, export | Medium | Opening a new or recent session keeps the previous session's files open in Files (reported by the user) | Fixed | 2026-12-03 | 2026-12-05 |  |
| 228 | Files: open, import, export | Medium | Multitrack > Insert Files places zero-length clips for files that aren't open yet | Fixed | 2026-12-04 | 2026-12-05 |  |
| 8 | Files: open, import, export | Low | Recent files and workspaces are not written atomically | Fixed | 2026-12-03 | 2026-12-04 |  |
| 11 | Files: open, import, export | Low | Paths with non-UTF-8 names are changed when saved or opened | Fixed | 2026-12-03 | 2026-12-06 |  |
| 16 | Files: open, import, export | Low | AIFF files over 4 GB are written with wrong sizes, without a warning | Fixed | 2026-12-03 | 2026-12-06 |  |
| 17 | Files: open, import, export | Low | iXML metadata overwrites the RF64 size marker of a float WAV over 4 GB | Fixed | 2026-12-03 | 2026-12-06 |  |
| 21 | Files: open, import, export | Low | `load` trusts the decoder's sample rate; 0 Hz would crash `resample` (hardening) | Fixed | 2026-12-03 | 2026-12-05 |  |
| 37 | Files: open, import, export | Low | A very tall video makes each thumbnail frame gigabytes | Fixed | 2026-12-03 | 2026-12-06 |  |
| 54 | Files: open, import, export | Low | A WAV just under 4 GB with metadata gets a wrapped RIFF size | Fixed | 2026-12-03 | 2026-12-06 |  |
| 56 | Files: open, import, export | Low | A damaged peak-cache file can make AudioCraft reserve gigabytes | Fixed | 2026-12-03 | 2026-12-06 |  |
| 62 | Files: open, import, export | Low | `has_bext` finds "bext" in sample data or text, not only as a chunk | Fixed | 2026-12-03 | 2026-12-06 |  |
| 68 | Files: open, import, export | Low | On Linux a non-UTF-8 file name double-clicked while AudioCraft runs never opens | Fixed | 2026-12-03 | 2026-12-06 |  |
| 71 | Files: open, import, export | Low | `instance::forget` rewrites `instance.json` non-atomically, after a separate pid check | Fixed | 2026-12-03 | 2026-12-06 |  |
| 102 | Files: open, import, export | Low | A decoder panic on a damaged file leaves its import "pending" for ever, with no error | Fixed | 2026-12-03 | 2026-12-05 |  |
| 109 | Files: open, import, export | Low | Many clips on a track make every edit and save slow (all clips compared with all others) | Fixed | 2026-12-03 | 2026-12-06 |  |
| 110 | Files: open, import, export | Low | Session files are read whole, with no size limit, before anything checks they are sessions | Fixed | 2026-12-03 | 2026-12-06 |  |
| 112 | Files: open, import, export | Low | Relink can point a file at a path already open as another file: two entries, one disk file | Fixed | 2026-12-03 | 2026-12-06 |  |
| 113 | Files: open, import, export | Low | Open Append panics for a part with no channels (hardening) | Fixed | 2026-12-03 | 2026-12-05 |  |
| 114 | Files: open, import, export | Low | "Include markers and other metadata" never writes markers | Fixed | 2026-12-03 | 2026-12-06 |  |
| 115 | Files: open, import, export | Low | Close All asks about the session differently from other closes; a session with no clips is never asked about | Fixed | 2026-12-03 | 2026-12-06 |  |
| 116 | Files: open, import, export | Low | Cancel during a background Save or "opening it in the editor" does nothing | Fixed | 2026-12-03 | 2026-12-06 |  |
| 219 | Files: open, import, export | Low | New Session whose folder cannot be created still leaves the old session's media open (item 117's fix) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 223 | Files: open, import, export | Low | One panel this build doesn't know resets the whole live layout to Default | Fixed | 2026-12-04 | 2026-12-06 |  |
| 231 | Files: open, import, export | Low | Open Append decodes on the UI thread and copies the growing result for each file, with no memory check for the total | Fixed in part | 2026-12-04 | 2026-12-06 |  |
| 232 | Files: open, import, export | Low | A cancelled video import can drop the cancel flag of the import that replaced it, and its late frames mix in | Fixed | 2026-12-04 | 2026-12-06 |  |
| 233 | Files: open, import, export | Low | Open Recent is emptied for good when recent.json can't be read or holds one non-string entry | Fixed | 2026-12-04 | 2026-12-06 |  |
| 235 | Files: open, import, export | Low | A float or window id of `u64::MAX` in workspaces.json panics when a panel is undocked | Fixed | 2026-12-04 | 2026-12-05 |  |
| 237 | Files: open, import, export | Low | Starting many imports at once panics when the system refuses a new thread | Fixed | 2026-12-04 | 2026-12-05 |  |
| 265 | Files: open, import, export | Low | An imported marker CSV can give a marker an infinite length | Fixed | 2026-12-04 | 2026-12-06 |  |
| 267 | Files: open, import, export | Low | Marker CSV round trip loses markers named "Name" or with a line break | Fixed | 2026-12-04 | 2026-12-06 |  |
| 280 | Files: open, import, export | Low | Every Save, Save As and Export now asks the disk about each open file on the UI thread (freezes on a dropped share) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 282 | Files: open, import, export | Low | The write guards' new same-file rule is not in docs/PATHS-AND-RECENT.md P2 or `tests_rules.rs` (AGENTS.md) | Fixed | 2026-12-04 | 2026-12-04 |  |
| 285 | Files: open, import, export | Low | Save to a file's own path skips the open-file guard, so a second entry for the same disk file stays marked saved | Fixed | 2026-12-05 | 2026-12-05 |  |
| 289 | Files: open, import, export | Low | The disk identity kept for an open file goes stale when another program replaces the file | Fixed | 2026-12-05 | 2026-12-05 |  |
| 299 | Files: open, import, export | Low | The write guard never asks again about a file whose identity lookup once failed (item 283's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 300 | Files: open, import, export | Low | FFmpeg on PATH is used for export without the `usable()` probe (item 195's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 244 | Effects and plug-ins | High | Saving, Copy or Cut while a plug-in editor is open keeps the plug-in's old state (a loaded sample is lost) | Fixed | 2026-12-04 | 2026-12-04 |  |
| 126 | Effects and plug-ins | Medium | A spectral edit holds the whole selection's spectrum in memory, with no memory check | Fixed | 2026-12-04 | 2026-12-05 |  |
| 252 | Effects and plug-ins | Medium | Opening an older Graphic Phase Shifter setting's editor changes its sound and marks the session changed | Fixed | 2026-12-04 | 2026-12-05 |  |
| 275 | Effects and plug-ins | Medium | A saved rack preset brings back the old slots' instance ids: an open editor survives and overwrites the preset | Fixed | 2026-12-04 | 2026-12-04 |  |
| 5 | Effects and plug-ins | Low | Dry/wet copies the whole block on the audio thread | Fixed | 2026-12-03 | 2026-12-07 |  |
| 10 | Effects and plug-ins | Low | Speech Linux/macOS: text that starts with `-` is read as an option | Fixed | 2026-12-03 | 2026-12-06 |  |
| 38 | Effects and plug-ins | Low | Some effects allocate on every block or FFT frame on the audio thread | Open | 2026-12-03 |  |  |
| 121 | Effects and plug-ins | Low | An FFT Filter with an empty curve from a file panics when its editor opens | Fixed | 2026-12-04 | 2026-12-05 |  |
| 127 | Effects and plug-ins | Low | A large pitch shift or stretch (e.g. `--batch --do process.pitch=-500`) asks for enormous memory | Fixed | 2026-12-04 | 2026-12-06 |  |
| 128 | Effects and plug-ins | Low | Dragging a Parametric EQ band panics on a file below about 20 Hz (`clamp` bounds cross) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 129 | Effects and plug-ins | Low | The first touch of a hosted plug-in scans and loads every VST3 when a user folder is set | Open | 2026-12-04 |  |  |
| 130 | Effects and plug-ins | Low | Loudness Meter and Auto Pitch windows show whichever instance ran last | Open | 2026-12-04 |  |  |
| 131 | Effects and plug-ins | Low | Space cannot be typed into a plug-in editor's text fields (Windows) | Open | 2026-12-04 |  |  |
| 132 | Effects and plug-ins | Low | Reattaching a background plug-in editor brings it to the front | Open | 2026-12-04 |  |  |
| 133 | Effects and plug-ins | Low | With editors open, every frame clones each rack and takes the engine lock | Fixed in part | 2026-12-04 | 2026-12-06 |  |
| 134 | Effects and plug-ins | Low | A failed speech generation leaves its temporary WAV behind | Fixed | 2026-12-04 | 2026-12-06 |  |
| 245 | Effects and plug-ins | Low | With flite, one-word speech probably fails and a path speaks that file (no `-t`; to confirm) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 246 | Effects and plug-ins | Low | Generic Controls panic for a CLAP plug-in whose parameter range is NaN or reversed | Fixed | 2026-12-04 | 2026-12-05 |  |
| 248 | Effects and plug-ins | Low | The rack's Click Remover misses or half-repairs clicks at block edges: playback and Apply differ | Fixed | 2026-12-04 | 2026-12-06 |  |
| 249 | Effects and plug-ins | Low | Automating a Graphic EQ band through 0 dB rebuilds the EQ on the audio thread and clicks | Fixed | 2026-12-04 | 2026-12-06 |  |
| 250 | Effects and plug-ins | Low | Studio and Surround Reverb lose most early reflections at 176.4/192 kHz | Fixed | 2026-12-04 | 2026-12-06 |  |
| 251 | Effects and plug-ins | Low | The convolution room cache keeps one 6 s response per raw `kind` value (4..255 are the same room) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 253 | Effects and plug-ins | Low | `apply_rack` slices with an unchecked selection start: a selection past the end panics (hardening) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 254 | Effects and plug-ins | Low | Item 118's fix adds full rack clones per open editor every frame (worsens item 133) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 255 | Effects and plug-ins | Low | The Loudness Meter's "True Peak" and "Integrated" are not what their labels say | Fixed | 2026-12-04 | 2026-12-06 |  |
| 256 | Effects and plug-ins | Low | The DeNoise family's note says "about 40 ms of delay"; the processor reports 75 ms | Fixed | 2026-12-04 | 2026-12-06 |  |
| 257 | Effects and plug-ins | Low | The rack's Apply and Copy/Cut/Paste/Remove Effects are not registered commands (AGENTS.md) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 263 | Effects and plug-ins | Low | Automatic Phase Correction on a short selection shifts the right channel by the full -5 ms | Fixed | 2026-12-04 | 2026-12-06 |  |
| 278 | Effects and plug-ins | Low | Copy in the Effects Rack marks the session changed whenever any plug-in editor is open | Fixed | 2026-12-04 | 2026-12-04 |  |
| 286 | Effects and plug-ins | Low | Export, mixdown, Bounce and Apply flush editor states into the live racks and mark the session changed | Fixed | 2026-12-05 | 2026-12-05 |  |
| 136 | Interface | Medium | Diagnostics keeps scan results across files and edits: Delete All cuts another file's ranges | Fixed | 2026-12-04 | 2026-12-05 |  |
| 137 | Interface | Medium | Markers panel edits in Multitrack never mark the session changed: closing loses them | Fixed | 2026-12-04 | 2026-12-05 |  |
| 139 | Interface | Medium | Showing the Properties panel changes the selected track's height and clip's gain | Fixed | 2026-12-04 | 2026-12-05 |  |
| 39 | Interface | Low | The Leveler graph's `clamp` panics for a negative maximum gain from a file | Fixed | 2026-12-03 | 2026-12-05 |  |
| 40 | Interface | Low | Files at a very low sample rate (under about 80 Hz) panic the spectral and pitch displays | Fixed | 2026-12-03 | 2026-12-05 |  |
| 140 | Interface | Low | Dragging a clip below the last track adds several tracks | Fixed | 2026-12-04 | 2026-12-06 |  |
| 146 | Interface | Low | The Properties panel scans every sample of the file every frame | Fixed | 2026-12-04 | 2026-12-06 |  |
| 147 | Interface | Low | `sync_engine` clones and compares the file rack every frame under the engine lock | Fixed | 2026-12-04 | 2026-12-06 |  |
| 148 | Interface | Low | Statistics and Frequency Analysis rescan the selection every frame while it is dragged | Fixed | 2026-12-04 | 2026-12-06 |  |
| 149 | Interface | Low | The Diagnostics click scan can freeze the window on loud noisy audio | Fixed | 2026-12-04 | 2026-12-06 |  |
| 151 | Interface | Low | Free disk space is queried on the UI thread every second (freezes on a dropped share) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 152 | Interface | Low | "Add Stereo Track Below" clones the clicked track (mono, armed, bus...) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 153 | Interface | Low | The header menu's Delete Track leaves selections naming the removed track | Fixed | 2026-12-04 | 2026-12-06 |  |
| 154 | Interface | Low | Middle ellipsis lays out one string per character, every row, every frame | Fixed | 2026-12-04 | 2026-12-06 |  |
| 155 | Interface | Low | The Media Browser lists the current drive twice (Windows) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 156 | Interface | Low | Session commands create an empty session when none is open, even when they fail | Fixed | 2026-12-04 | 2026-12-06 |  |
| 157 | Interface | Low | Track header and Diagnostics actions are not registered commands (AGENTS.md) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 266 | Interface | Low | An effect's stepped number field can store a value above its maximum | Fixed | 2026-12-04 | 2026-12-05 |  |
| 163 | Tests and startup | Medium | Command-line options print nothing in a Windows console; `--batch` errors are lost | Fixed | 2026-12-04 | 2026-12-05 |  |
| 164 | Tests and startup | Medium | macOS Finder opens probably start AudioCraft with no file (to confirm) | Fixed in part | 2026-12-04 | 2026-12-05 |  |
| 77 | Tests and startup | Low | The hand-over listener has no test of its real code | Fixed | 2026-12-03 | 2026-12-07 |  |
| 170 | Tests and startup | Low | Tests that time things or wait fixed budgets fail at random on a busy machine | Open | 2026-12-04 |  |  |
| 171 | Tests and startup | Low | A test empties PATH while workers run and restores it without a guard | Fixed | 2026-12-04 | 2026-12-06 |  |
| 172 | Tests and startup | Low | Tests share fixed temporary folders between runs and never clean up | Fixed | 2026-12-04 | 2026-12-07 |  |
| 173 | Tests and startup | Low | Some tests cannot fail on the systems CI runs (return early, or check nothing) | Open | 2026-12-04 |  |  |
| 174 | Tests and startup | Low | A test reaches out to the network on Windows (UNC name lookup, SMB) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 176 | Tests and startup | Low | `--probe-plugin` skips the plug-in shutdown and, with no name, runs any plug-in | Fixed | 2026-12-04 | 2026-12-06 |  |
| 177 | Tests and startup | Low | Command-line mistakes are never reported (unknown options become files, exit 0) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 178 | Tests and startup | Low | Most High items have no test; the FFmpeg search test depends on the unsafe search | Open | 2026-12-04 |  |  |
| 181 | Tests and startup | Low | `AUDIOCRAFT_WRITE_GOLDEN` rewrites every golden file, so a regression becomes the reference | Fixed | 2026-12-04 | 2026-12-06 |  |
| 281 | Tests and startup | Low | The item 221 and 191 tests pass without their fixes; 244, 258, 183 and 189 have no test | Fixed | 2026-12-04 | 2026-12-05 |  |
| 288 | Tests and startup | Low | The item 191 and 271 test passes without checking anything when a folder above the test binary is writable by others | Fixed | 2026-12-05 | 2026-12-05 |  |
| 311 | Tests and startup | Low | The item 55 test passes with its fix reverted (the huge reservation fails anyway and the error branch accepts it) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 312 | Tests and startup | Low | The item 36 test returns early in CI (no bundled FFmpeg there), so it never runs | Fixed | 2026-12-05 | 2026-12-06 |  |
| 166 | Build and release | Medium | The Windows installer script can pack an old AudioCraft (ignores `CARGO_TARGET_DIR`) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 167 | Build and release | Low | An unreadable payload file is packed as an empty file | Fixed | 2026-12-04 | 2026-12-06 |  |
| 169 | Build and release | Low | The Linux cross build fails on a clean machine (reads alsa-sys from the cargo registry) | Open | 2026-12-04 |  |  |
| 180 | Build and release | Low | `build.rs` can keep a stale FFmpeg (wrong rerun name, size-only compare) | Fixed | 2026-12-04 | 2026-12-06 |  |
| 200 | Build and release | Low | The first fix batch raised no version and added no CHANGELOG entry (AGENTS.md) | Fixed | 2026-12-04 | 2026-12-05 |  |
| 313 | Build and release | Low | A damaged uninstall list can still delete files outside the install folder (root- or drive-relative lines on Windows) (item 161's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 314 | Build and release | Low | A `--dir` ending in a backslash breaks the stored uninstall command, so uninstall leaves every file (item 160's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 159 | CI | High | Every push to main replaces a published release's downloads with builds of later code | Fixed | 2026-12-04 | 2026-12-05 |  |
| 305 | CI | Medium | The fix-list issue is never updated: the new `publish-report` job runs `gh issue` with no repository (item 165's fix) | Fixed | 2026-12-05 | 2026-12-06 |  |
| 175 | CI | Low | A clippy run that cannot build reports "0 lint findings" | Fixed | 2026-12-04 | 2026-12-06 |  |
| 12 | Code quality | Low | About 430 clippy findings, 22 of them worth a look | Fixed | 2026-12-03 | 2026-12-05 |  |
| 190 | Code quality | Low | `even_out`'s doc comment now sits on `REC_CHUNK` | Fixed | 2026-12-04 | 2026-12-05 |  |
| 301 | Code quality | Low | New items were put between doc comments and their items, so about a dozen docs describe the wrong item | Fixed | 2026-12-05 | 2026-12-06 |  |
| 13 | Dependencies | Low | `url` 2.5.8 has a known hole; one crate is yanked | Fixed | 2026-12-03 | 2026-12-05 |  |

## Findings in full, by category

- [Audio engine](review/audio-engine.md) (29)
- [Security and network](review/security-and-network.md) (21)
- [MCP](review/mcp.md) (20)
- [Files: open, import, export](review/files.md) (39)
- [Effects and plug-ins](review/effects-and-plug-ins.md) (30)
- [Interface](review/interface.md) (18)
- [Tests and startup](review/tests-and-startup.md) (16)
- [Build and release](review/build-and-release.md) (7)
- [CI](review/ci.md) (3)
- [Code quality](review/code-quality.md) (3)
- [Dependencies](review/dependencies.md) (1)
