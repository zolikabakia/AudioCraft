# AudioCraft code review

Review of AudioCraft's own code (`src/`, `build.rs`, `installer/`, `scripts/`), 3 December 2026,
at commit `76a2b79`. Items 14-181 come from a second, part-by-part reading of `src/` at `a09fb33`
(audio engine: `engine.rs`, `audio.rs`, `par.rs`, `peakcache.rs`, then the mix render in
`session.rs`, `Chain` in `dsp.rs` and `PluginProc` in `plugins.rs`; network: `instance.rs`, `ffmpeg.rs`; MCP: `mcp.rs`; files, effects, interface, and tests, build and startup: see the table below). The vendored libraries (`vendor/`, CraftLibs and the crates) are not reviewed.

Issues are kept in two lists, each with its own counts:

- **[ISSUES(32).md](ISSUES(32).md):** every open issue (code review findings, unfinished fixes, missing
  features, checks still to make on real hardware), grouped by category and priority, each in full. The number in its name is
  how many issues are open: the file is renamed (`git mv`) whenever that number changes.
- **[FIXED.md](FIXED.md):** every issue that was fixed and checked, with its fix's date, commit and
  test.

This file holds only the method and the review's progress. Beside the two lists, CI writes a report
of its own:

- **The issues "Automated review: fix list (<branch>)":** one per branch, rewritten on every push
  to that branch by the Review workflow (`.github/workflows/review.yml`): clippy lints in the
  project's own code and known security holes in its dependencies (cargo audit). Branches never
  overwrite each other's list; a deleted branch's issue is closed and kept. The same report is on
  each run's summary page.

Overall the code is careful: the MCP server checks Host, Origin and a token, saving goes through
atomic writes, and the never-crash rule shows. The findings were mostly about the real-time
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
- **Two lists:** ISSUES(N).md (open) and FIXED.md (fixed); beside them, the issue "Automated
  review: fix list (<branch>)" for each branch (clippy and cargo audit, rewritten on every push).
- **Existing findings:** a review skips what ISSUES(N).md or FIXED.md already holds (search both for
  the file and line), but says whether each open one it meets is still present (that is its
  re-check, see below). A fixed one that is back is a new finding.
- **Keep this file short.** Reviews read only the first 150 KB of a file, so write-ups go in
  ISSUES(N).md, never here, and FIXED.md keeps only a short entry per issue.

**How a finding is tracked.** Every finding gets the next number after the highest in ISSUES(N).md
and FIXED.md (numbers are never reused), a row in ISSUES(N).md's overview, and a section under its
category in ISSUES(N).md (AGENTS.md: every crash fix ships with a regression test), in this form:

```
### - [ ] N. What goes wrong, in a few words (Priority)

- **Status:** Open
- **Found:** YYYY-MM-DD, commit `abc1234` (which review)
- **Re-checked:** YYYY-MM-DD, still present

`src/file.rs:123`: what happens and when, with a concrete case.

**Fix:** what to change. **Test:** the test that proves it.
```

When a fix goes in, tick the box (`- [x]`) and add a **Fixed:** line (date, commit and test); the
overview row gets the Fixed date. Once verified, the issue moves to FIXED.md (see "Working the
list later").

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
> a caller guarantees). Skip findings already in ISSUES(N).md or FIXED.md, but say for
> each open one you meet whether it is still present. Check the rules in AGENTS.md (never crash: no `unwrap` on outside data, no
> `clamp` whose bounds can cross; atomic writes; paths per docs/PATHS-AND-RECENT.md). For each
> finding give: file and line, what happens and when (the input or state that causes it), a
> fix, and a test that would prove the fix.

| # | Part | Files | Checklist | Status |
|---|---|---|---|---|
| 1 | Audio engine | `engine.rs`, `audio.rs`, `par.rs`, `peakcache.rs`; in `session.rs` the mix render (`ChainCache`, `render_mix`, `track_signal`, `Delay`, `MixRender`); `Chain` in `dsp.rs`; `PluginProc` in `plugins.rs` | Plain bugs; audio-thread hazards (allocation, locks, waiting, plug-in calls from the wrong thread, panics); thread safety between the UI, workers and callbacks; NaN, overflow, division by zero and denormals; sample-rate and device changes; `unsafe` that isn't safe | Fixed; medium `/code-review` 2026-12-08 at `30e22cfb` (whole files, at the user's request): items 367-375 added, 357 extended; 340, 341, 350 seen still present; second complete medium pass 2026-12-09 at `f18e88a3`: items 481-491 added, 357 extended; 340, 341, 350, 352, 357, 367, 368, 372, 375 seen still present |
| 2 | Network | `instance.rs`; the decoder search and download in `ffmpeg.rs` | Untrusted input from other programs and the network; local sockets other accounts can reach; files with secrets and their permissions; programs started and where they are found | Read by hand 2026-12-03 (items 26-29); `/code-review` 2026-12-03 at `60a7cea5`: items 63-77 added, items 8, 9, 11, 26-29 re-checked (still present); round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 191-200 added; fixes in `e1bd92e8`: 63 complete, 26, 65, 76 in part; items 9, 27-29, 64, 66-75, 77, 135, 178 re-checked (still present); medium `/code-review` 2026-12-08 at `f91e7457` (whole files, at the user's request): items 376-385 added; 351, 354, 358, 359, 362 seen still present; second complete medium pass 2026-12-09 at `0effb029`: items 503-511 added; 346, 351, 354, 358, 359, 362, 376-385 seen still present |
| 3 | MCP | `mcp.rs` | The server's sign-in, Host/Origin checks, size limits and time limits; permission levels and what each command really does; the Allow/Deny step; every tool's input (indices, times, names); edits that skip Undo | Read by hand 2026-12-03 (items 30-33); `/code-review` 2026-12-03 at `60a7cea5`: items 78-91 added, items 6, 7, 9, 27, 30-33 re-checked (still present; 32 through `clip.mixdown_new`); round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 201-217 added; MCP side of `e1bd92e8` checked (123 holds; 120, 184, 185 still open there); items 6, 7, 9, 30-33, 78-91, 124, 129, 141, 153, 184, 185 re-checked (still present); medium `/code-review` 2026-12-08 at `f91e7457` (whole file, at the user's request): items 386-398 added (396-398 reported as minor, not written up by the reviewer); 357 seen still present; second complete medium pass 2026-12-09 at `0effb029`: items 492-502 added, 357 extended; 357, 386-398 seen still present |
| 4 | Files: open, import, export | the rest of `session.rs`, `sesx.rs`, `export.rs`, `filecmds.rs`, `relink.rs`, `imports.rs`, `library.rs`, `workspace.rs`, `video.rs`, `compat.rs`, `probe.rs`, `assoc.rs`, the rest of `ffmpeg.rs` | Damaged or hostile files (a file from anywhere must never crash AudioCraft); huge sizes and memory; overflow and indexing; paths, links, network shares; half-finished writes losing a session or a file; temporary files that collide; export that writes the right thing; sessions replacing each other cleanly | Partly read by hand 2026-12-03 (items 32, 34-37); `/code-review` 2026-12-03 at `60a7cea5`: items 92-116 added (117 from the user's report), items 4, 8, 11, 12, 15, 26, 29, 32, 34-37, 41, 63, 65, 76 re-checked (still present); round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 218-237 added; fixes in `e1bd92e8`: 8, 99 complete, 92-94, 104, 106, 107, 111, 117, 150 in part; items 11, 14, 32, 35-37, 95-97, 100, 102, 103, 105, 108-110, 112-116, 195 re-checked (still present); 16, 17, 21, 54, 55, 62 (in `audio.rs`) not re-checked; medium `/code-review` 2026-12-08 at `af9ee8d6` (whole files, at the user's request): items 399-413 added; second complete medium pass 2026-12-09 at `bef7cb8a`: items 512-525 added; 353, 399-413 seen still present |
| 5 | Effects | the rest of `dsp.rs`, `fx2.rs`, `fx3.rs`, `fft.rs`, `spectral.rs`, `curves.rs`, `equi.rs`, `craftfx.rs`, `tract.rs`, `rack.rs`, `lanes.rs`, `speech.rs`, the rest of `plugins.rs`, `plugdock.rs` | Allocation and locks while processing; crashes from bad lengths, rates or settings (from files and MCP); NaN, denormals and unstable feedback; tails and latency; sample-rate changes; out-of-range settings; speech text reaching a shell | Scanned 2026-12-03 (items 34, 38); `/code-review` 2026-12-04 at `60a7cea5`: items 118-135 added, items 34 and 38 extended, items 3, 10, 39, 47, 48, 50 re-checked (still present); items 22, 23, 52 (in `Chain`, part 1) not re-checked; round 2 `/code-review` 2026-12-04 at `35c0fe88`: items 238-257 added; fixes in `e1bd92e8`: 3 complete, 118, 125 in part; items 10, 38, 39, 47, 50, 119, 121, 124, 126-135, 184, 185, 214 re-checked (still present); 22, 23, 52 (`Chain`, part 1) not re-checked; medium `/code-review` 2026-12-08 at `d2fba2ca` (whole files, at the user's request): items 414-424 added; second complete medium pass 2026-12-09 at `28d4cad2`: items 526-536 added; 360, 363, 364, 414-424, 474, 476 seen still present |
| 6 | Interface | `app.rs`, `commands.rs`, `keys.rs`, `shortcuts.rs`, `menus.rs`, `menus_more.rs`, `dialogs.rs`, `panels.rs`, `layout.rs`, `dock.rs`, `ui_wave.rs`, `ui_multi.rs`, `prefs.rs`, `prefs_ui.rs`, `theme.rs`, `fx_ui.rs`, `tract_ui.rs`, `cmenu.rs`, `cw.rs`, `sysui.rs`, `icon.rs`, `lucide.rs`, `workflows.rs`, `extras.rs`, `procs.rs`, `sysinfo.rs`, `bench.rs` | Crashes from stale selections and ids after deletes, non-ASCII text, `clamp` in layout; NaN in drawing; loops sized by user data; slow work every frame (disk, decoding on the UI thread); edits that skip Undo or don't restore exactly; commands missing from `commands.rs` or the docs | Scanned 2026-12-03 (items 39-40); `/code-review` 2026-12-04 at `60a7cea5`: items 136-157 added, items 8, 11, 14, 36, 39, 40 re-checked (still present); items 32, 70 not re-checked. Read lightly (worth a second pass): most of `theme.rs` and `dialogs.rs`, `lucide.rs`, `icon.rs`, the clip drawing in `ui_multi.rs`; round 2 `/code-review` 2026-12-04 at `2477a1ac`: items 258-267 added (second pass given to `icon.rs`, `lucide.rs`, the knobs and meters in `theme.rs`, the risky parts of `dialogs.rs`, the clip drawing in `ui_multi.rs`; the rest searched, not read line by line); interface side of `e1bd92e8` checked: 143 complete, 117's fix closes files the user is editing (259); items 40, 138, 142, 144, 145, 151 re-checked (still present); 70, 136, 141, 146, 147, 153-157 not re-checked; medium `/code-review` 2026-12-08 at `f7d3c114` (whole files searched, at the user's request; most of `theme.rs`, `dock.rs`, `layout.rs` and `prefs_ui.rs` not read line by line): items 425-432 added; second medium `/code-review` 2026-12-08 at `079d406a` of `theme.rs`, `dock.rs`, `layout.rs` and `prefs_ui.rs` read in full: items 446-461 added; 346, 347, 348, 355 seen still present. All findings of parts 4-7 (399-445) checked in the code; second medium pass 2026-12-09 at `a2309805` (all files except the four read 2026-12-08; half A read risky spots in app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs, keys.rs, the rest line by line; the 0.29.2 key change read in full): items 537-568 added; 344, 425, 428-430, 477-479, 532 seen still present |
| 7 | Tests, build and startup | `tests*.rs`, `main.rs`, `build.rs`, `installer/`, `scripts/`, `tools/` (committed), `.github/` | Tests that can't fail or fail at random; missing tests for the worst findings; startup and command-line bugs; the build, packaging and CI scripts (what they download, sign or publish) | `/code-review` 2026-12-04 at `60a7cea5`: items 158-181 added, items 4, 12, 26 re-checked (still present); items 63, 77, 89 not re-checked. Read lightly: `tests.rs`, `tests_app.rs`, `tests_rules.rs` (harness and risky parts read, the rest searched). To confirm by running: items 160 (uninstall quoting) and 164 (macOS opens); medium `/code-review` 2026-12-08 at `982dad71` (whole files; the large test files read in their harness and risky parts, the rest searched; at the user's request): items 433-445 added; 361 seen still present; second medium `/code-review` 2026-12-08 at `079d406a` of the four test files (harnesses and risky parts read, the rest searched; about 18,800 lines): items 462-473 added; 338, 361, 366, 440-442 seen still present; second medium pass of the non-test code 2026-12-09 at `38fae3df`: items 569-589 added; 164, 346, 433-439, 443-445 seen still present |

**Reviews of the fix rounds** (the change only, medium `/code-review`, 2026-12-08): fifth
round `daa8dfc6` (0.23.13-0.25.3): items 350-357; sixth round `6557d8fc` (0.25.4-0.25.8): items
358-366; 0.25.9-0.29.0 `c0c11aec`: items 340-349. Every finding was checked in the code first; one
of the fifth round's (a Click Remover copy per block) was already gone. The uncommitted 0.29.1 layout fixes (working tree,
2026-12-08): items 474-480; their tests catch 7 of 8 fixes undone (the two EQ name fixes only
together), and Amplify's slider, which no test covers, was checked by screenshot. The 0.29.3-0.29.8 fixes (`44676c6f`, by parts 1 and
3-7, 2026-12-09; part 2 had no change): items 591-624, #590 widened; several fixes found partial and
several of their tests pass without the fix (#622). Verified 2026-12-09 in a copy of main at `84fa68f5` (each test fails with its fix
undone): 343, 370, 394, 399, 407, 414, 415, 419, 425, 452, 474, 517-520, 537, 539-541, 543, 545, 551, 554, moved
to FIXED.md. Part 6's app.rs, dialogs.rs, panels.rs, menus.rs, extras.rs and keys.rs read in full the
same day: items 625-639; #487's test fails run alone (640). Second verify round the same day (copy of main at `e197d021`): 372, 390, 493 with new
tests in `src/tests_verify.rs`, 401, 402 by their test, 489 and 526 by code review, 429 as Gone, moved to
FIXED.md; the fixed part of 352, 353, 416, 426, 449, 451, 521, 522, 527, 528, 538, 542, 559 verified
(Fixed in part, see the item named); 447, 448, 481, 550 then verified too (448 and 550 with new tests, 447 and 481 by code review).

The CraftLibs move (`78cddadd..de21ae5e`, 0.32.10-0.36.1: FFmpeg replaced by craft-media/craft-audio, the converter, movie.rs, craft-ui windows), max `/code-review` by parts as a diff, 2026-12-14: part 1 items 646-667, parts 2-3 668-682, part 4 683-702, part 5 703-708, part 7 709-726 (duplicates across parts merged); #354 and #374 closed as Gone; #435, #444, #642 found partial. Part 6 (interface) was stopped unfinished to save tokens: its findings are not in the list.

Mutation check 2026-12-17 of nine 0.36.2-0.36.4 fixes (646, 647, 668, 683, 688, 689, 690, 703, 707) in a copy of main at `4e66f1e2`: seven tests fail with their fix undone; #689, #703 and #707 (the drag's call) do not, so they went back to ISSUES as Fixed in part, with #728-730 for the missing tests. #686 checked by reading.

Part 6 (interface) of the same range, finished 2026-12-17 as a high `/code-review` of 78cddadd..01e44090 (after the max run was stopped): items 731-733; 461, 479, 631 seen still present.

Reading check 2026-12-18 of the builder's other proofs since 2026-12-14 (147 Low items, three read-only agents at `8b54cac2`): every fix proven by reading is in the code, except #596 and #700, which are only partial (#735, #736); 27 tests look like they pass with the fix undone (#737, to confirm by mutation).

Mutation check 2026-12-18 (copies of main at `8b54cac2` and `2d8b674e`): 17 of 18 Medium and latest-round fixes fail their test when undone; of #737's 27 suspects, 26 (with #730's drag call) pass with the fix undone and went back as Fixed in part, see #737; #530 proven by #665's test; #523 not testable.

Review of `01e44090..d139ad76` (0.36.11-0.36.12), medium `/code-review` by parts as a diff, 2026-12-20: part 1 items 738-739 (#733 found partial); part 2 had no change; part 3 item 740 (#735 found partial: tests); parts 4 and 5 nothing new; part 6 items 742-744 (#731, #732 found partial); part 7 items 745-746 (#689, #703 found partial: tests; #738 widened); an own read of parts 1 and 3-6 behind the reviewer added 741.

Validation 2026-12-20 (this review session; none of these were its own fixes) in a copy of main at `ff96e275`: the 20 items still Fixed and not verified were proven and moved to FIXED.md: 648, 650-652, 669-672, 684, 685, 687, 707, 710, 716, 727, 736 by mutation on Windows (undone at the call site where the fix has one), 674, 679, 713 by mutation on Linux (WSL Fedora, under umask 002), 709 by code review (a mutation would ask for 16 GB).

Cycle 1 of the builder loop, 2026-12-20: three builder sessions (0.36.13-0.36.28) marked 63 items Fixed; validated in a copy of main at `54b7dbb7` by the review session: 42 by a mutation at the real call site, 14 through their rests (proven or in FIXED.md), #739 and #741 by reading: 58 moved to FIXED.md. #536, #562, #566, #604 and #619 still pass the whole suite with the call site undone: back as Fixed in part, see #737, and left out of the next fix run.

Review of the builder's cycle-1 changes (`cbd949a1..54b7dbb7`, 0.36.13-0.36.28), medium `/code-review` by parts as a diff, 2026-12-20: part 1 item 749 (from #593's fix), parts 2-3 item 750 (from #391's fix), part 4 items 751-753 (tests), part 5 item 754 (High, from #528's fix), part 6 items 755-758 (from #629, #561, #635), part 7 items 759-762 (tests whose rewrites lost checks).

Cycle 2, 2026-12-21: four builder sessions (0.36.29-0.36.46) marked 38 items Fixed; validated in a copy of main at `dd9f8b5c` by the review session: 26 by a mutation at the real call site (two in the installer crate), #717 by running the check against an unlisted path, #444 through #717, 10 timing and test-upkeep changes by reading: 37 moved to FIXED.md. #753 falls short (no test reaches the disk-identity check): Fixed in part, see #764.

Review of the builder's cycle-2 changes (`d888bf81..dd9f8b5c`, 0.36.29-0.36.46), medium `/code-review` by parts as a diff, 2026-12-21: part 1 items 765-766, parts 2-3 767-769, part 4 770-773, part 5 nothing new, part 6 774-775, part 7 776-780. Items that came back after a fix (767-769, 772-777, 779 and 780) are marked and left out of the next fix run.

Cycle 3, 2026-12-21 (the last): one builder session (0.36.47-0.36.55) marked 11 items Fixed; validated in a copy of main at `f304581c` by the review session: #770, #764, #677, #692 by a mutation at the real call site, #778 by turning its own builder off (two rebuild tests fail), #583 by running the report script on 2,000 made-up lints: 6 moved to FIXED.md. #771 falls short (its save-format compare has no test): Fixed in part. Later the same day, the part-fixed items rechecked: #753 (its rest #764 proven; a plain text compare fails its test) and #645 (the full suite in 94 s) moved to FIXED.md.

Review of the builder's cycle-3 changes (`680bc0a0..f304581c`), medium `/code-review` by parts as a diff, 2026-12-21: part 1 (audio engine and effects, `dsp.rs`) item 781; part 2 (files: `filecmds`, `extras`, `peakcache`, `video`, `movie`, `converter`, `ffmpeg`) items 782-784; part 3 (tests and CI) nothing important; network and MCP had no changes. All four came back after a fix (the rests of #765, #695, #766 and #694, which are now Fixed in part): marked and left out of the next fix run.

Fix run 4, 2026-12-21: one builder session (started by another review session, 0.36.56-0.36.66) marked 29 items Fixed; validated in two copies of main at `1c9eeaaa` by this review session (two helpers, one undo at a time): 18 by a mutation at the real call site, #509 with its Windows call by reading, #779 and #726 by reading, #589 by its new CI job (tests-windows passed, 1020 tests): 21 moved to FIXED.md. #691 and #774 fall short (a case with no test): Fixed in part.

Review of the fix run (`3f47dda1..1c9eeaaa`), medium `/code-review` by parts, by the other review session, 2026-12-21: network and startup 785-789, files 790, interface 791-794, tests, CI and scripts 795. All came back after a fix (the rests of #767, #769, #768, #701, #461 and #510, now Fixed in part): marked and left out of the next fix run. #795 leaves GitHub's Linux tests job red (one test), which skips the release.

Fix run 5, 2026-12-21: the builder (0.36.67-0.36.68) fixed #795 and tested the rests of #691 and #774; validated at `31b5363a` by this review session: #691 (the room check undone in turn in the MP4, MKV and AVI paths) and #774 (the remaining `media_loaded = None` undone) fail their tests; #795 by CI (Linux tests job red before, green after), which completes #510: 4 moved to FIXED.md.

Stress test, 2026-12-21: the builder added `audiocraft --stress [OUT]` (0.37.0, `src/stress.rs`, at `664a225e`) and ran it on this computer (32 threads, 39 GB free, Ableton Live running too). Passed: 64 channels at 192 kHz float through the real recording path bit-exact (worst 32-frame callback 63 µs of 167 µs), losses from a stalled interface or a missing pool helper reported as aligned silence, a 3-minute take, RF64 past 4 GB read back bit-exact, 202 effect settings automated each block and in jumps with no NaN, denormal slowdown or lost tail (#528 holds for every effect), 131 panel controls used during playback, a long small video in sync. Found and filed without fixes: #796-#804 (two lost blocks with several devices, device drift, no warning near the memory limit, one-thread live playback, allocations on the audio thread, delay-time automation clicks, silent skipped lanes, Rack Effect Undo, slow 1080p DNxHR playback). Its timings use simulated devices. Checked by this review session: the 5 stress tests pass, and CI's Build and Review are green on all four platforms.

Stress fixes validated, 2026-12-22: the builder fixed #796-#804 (0.37.1, `3bb06b48` and `6be3a6ef`; CI green on all four platforms after one macOS Intel re-run for a download error) and filed #805. Validated at `6be3a6ef` by a separate check (a helper of this review session, mutations at the call sites in a detached copy): #796, #797, #798, #802 and #804 proven, moved to FIXED.md. Fixed in part: #799 (the pool works; its workers are not counted for allocations and grow their scratch while playing, #806, and the audio thread spins without limit on them, a stall on Linux and macOS, #807), #800 (the one-request-out rule and Phase Correction's retune have no failing test, #809), #801 (Chorus/Flanger depth and Center level glides not measurable by the test, #810) and #803 (no Undo step while the Rack Effect window has focus; the test checks `dirty()` too early, #811). Also found: #808 (test switches don't reach the pool's workers), #812 (#804's test is timing-based), #813 (the lane picker's JSON walk every frame). #806-#813 are left out of the next fix run.

Cycle 1 of 24, 2026-12-22 (the person asked for 24 cycles: fix run, separate validation, medium review by part, then a duplicate-code and filler scan whose list the next fix run removes; held-back items now get a concrete fix plan instead of sitting out). CraftLibs first moved to `2c4ea92c` (0.38.0). Fix run 0.38.1 (`d020790f`, `45aea0d7`; CI green on all four) marked 24 items Fixed; #338, #747, #748, #763 not reproduced (notes), #667 needs craft-libs. Validated at `45aea0d7` by two helpers of this session (mutations in detached copies): 17 moved to FIXED.md (#461, #695, #701, #766, #767, #769, #782, #783, #785-#788, #790-#794; #767 and #788 partly by a read). Fixed in part: #781 (multitrack top-up untested, #814; #765 with it), #789 (window flag set before the first frame, #815, from the review; #768 with it), #784 (a running decode puts the old picture back, #816, from the review; #694 with it), #805 (instances not staggered, #817). Also filed: #818 (stamp re-reads), #819 (three untested lines). Medium review of b44939bf..45aea0d7 by part: no High or Medium. Duplicate/filler scan: 22 items (21 generated dropdown blocks, ~27 inline poison-tolerant locks, copied date/clock code, five misplaced doc comments, copied convolver transform and video export code, test harness frame code), list kept for cycle 2's fix run.

Cycle 2 of 24, 2026-12-22: fix run 0.38.2 (`83633c40`; CI green on all four; one stop at the usage limit, resumed) fixed #806-#819 with the open parts they belonged to (25 marked Fixed) and worked through the cycle-1 cleanup list (18 of 22 items; output hashes bit-identical). Validated at `83633c40` by three helpers of this session (mutations in detached copies, run beside a medium review by part and a duplicate/filler scan, four at once as the person allows): 15 moved to FIXED.md (#694, #768, #784, #789, #800, #801, #806, #808-#810, #812, #813, #815, #816, #819). Fixed in part: #807 (the wait is still unbounded, #821), #814 (clip chains untested, #825; #781, #765 with it), #818 (relink site untested, #826), #817 (forward transform untested, #827; #805 with it), #811 (each typed key an Undo step, #828; #803 with it), #799 (with #807). New: #820 (High: a panic in a pool worker freezes the app), #822 (pool waits under the engine lock), #823 (late-block measure and reset), #824 (exiting workers counted), #829 (Apply Effects Rack makes two Undo steps, from 0.37.1). The duplicate/filler scan's list for cycle 3: 5 leftovers of cycle 1's list and 25 new items (hand-expanded dropdowns, test frame and painted-text helpers, Clip literals, import preparation, shift-snap, rack presets copied as favourites, DSP copies in fx3 and spectral, ruler glyphs, fade drawing).

Cycle 3 of 24, 2026-12-23: fix run 0.38.3 (`37b959c8`; CI green on all four) fixed #820-#829 with the open parts they belonged to (20 marked Fixed) and worked through the cycle-2 cleanup list (skipped items and reasons at its end). The pool's wait got a deadline of the block's full time, not the planned 80% (with 80% the paced stress run had twice the dropouts). Validated at `37b959c8` by three helpers of this session (mutations in detached copies), beside a medium review by part and a duplicate/filler scan, four at once: 16 moved to FIXED.md (#765, #781, #803, #805, #811, #814, #817, #818, #820, #822, #824-#829); the Convolution Reverb output is bit-identical to `36fff627`. Fixed in part: #821 (most late-worker guards untested, Linux rtkit not done: #831), #823 (the deadline's start: #834), #807 and #799 with them. New, each with a fix plan: #830 (Medium: a late block in the pre-roll leaves the playing mix unheld, a use-after-free on the next edit; found by review and validation both), #831, #832 (the every-frame top-up waits for late workers under the engine lock), #833 (a track failing every block prints a panic message on the audio thread each block), #834, #835 (Medium: Apply while a file imports deletes the rack's effects with no Undo), #836 (#828's edge cases). 29 open.

Cycle 4 of 24, 2026-12-23: fix run 0.38.4 (`8e712e8d`, `d0637bef`; one stop at the usage limit, resumed; CI failed once on Linux, a 97-frame test block went silent at the pool deadline, fixed by a generous deadline for that test; then green on all four) fixed #830-#836 and did cleanup-c3 C1-C24 (C25 skipped, C26 optional). It added `audio_thread_priority` (Linux, rtkit over libdbus). Validated at `d0637bef` by three helpers beside a medium review by part and a duplicate/filler scan: 7 moved to FIXED.md (#821, #823, #830, #832-#835); #830's mutation crashes with the use-after-free itself. The production cleanup was compared site by site with `4cacb358`: no behaviour change. Fixed in part: #831 (its tests proven; the rtkit crate can get the app killed by RLIMIT_RTTIME and makes libdbus a hard start-up dependency: #837, High, found by review and validation both), #836 (graph drags after typing make no Undo step; the Tab case untested: #842), #807 and #799 with #831. New, each with a fix plan: #837 (rtkit through zbus, SIGXCPU demotes instead of killing, rest inside the claim loop), #838 (a stall over 1 s still freezes the interface through the owed-sync retry; Play or a seek is lost), #839 (small buffers: the deadline turns jitter into silent blocks; use the device's real lead), #840 (a latent chain's pre-roll can stay silent forever at small buffers), #841 (a stale held mix), #842, #843 (test holes and timing-fragile tests). 29 open.

After cycle 4 the person said only 4 cycles were needed; then asked to finish the open issues and do 2 more cycles, with duplicate/redundant code removal a required part of every fix run. Fix run 0.38.5 (`f8b3142e`; CI green on all four) fixed #837-#843 (rtkit through zbus, libdbus gone) and did cleanup-c4 D1-D24. Cycle 1 of 2, 2026-12-23: validated at `f8b3142e` by three helpers beside a medium review by part and a duplicate/filler scan: 5 moved to FIXED.md (#836, #838-#840, #842). A long pooled render is bit-identical to `10ad1288` after the cleanup. Fixed in part: #837 (after one SIGXCPU the kernel lifts the soft limit, so the next pool's overrun is SIGKILL again: #844, High, found by review and validation), #841 (its replace path frees the held mix under late workers: a crash in two validators' probes, #845, High), #843 (#848), #831, #807, #799 with them. New: #844, #845, #846 (unclamped device lead), #847 (seek during a stall), #848 (test holes, flaky timings), #849 (the suite at 120-150 s, over the limit). 30 open.

Fix run 0.38.6 (`98fc8ba1`; CI green on all four) fixed #844-#849 and did cleanup-c5 E1-E23 (E8, E13, E19, E20, E23 (a) in part, reasons in the list); the suite went from 121.5 s to about 90-95 s. Cycle 2 of 2, 2026-12-23: validated at `98fc8ba1` by three helpers beside a medium review by part and a duplicate/filler scan: 7 moved to FIXED.md (#841, #843, #845-#849; #845's old replace path crashes its test with STATUS_ACCESS_VIOLATION; the suite timed at 95.2 s on a quiet machine). Not proven: #844 (fixed in part, #850, High): on Linux the SIGXCPU demotion clears SCHED_RESET_ON_FORK, which the kernel refuses (EPERM) to an unprivileged thread, so the worker still gets SIGKILL; and `clock()` never starts, so the 30 s pause never ends (found by the review, a validator and the duplicate scan separately). #837, #831, #807, #799 stay fixed in part with it. New: #850, #851 (the held mix kept after the session closes during a stall, a regression from removing `set_source`), #852 (a seek during a stall waits for an interface frame), #853 (`retired` can grow on the audio thread), #854 (test holes in #847, #840, #848 and item168). The cleanup kept behaviour (spot-checked by a validator and the review). Duplicate scan: cleanup-c6, 20 items (~140 lines), for cycle 2's fix run. 28 open.

Then the person asked for one more cycle, or to finish up and finalize 1.0 at 23:00, with the validations first. Fix run 0.38.7 (`b85ec92e`; CI green on all four) fixed #850-#854 and did cleanup-c6 F1-F20 (sound bit-exact, screenshots unchanged). Final validation at `b85ec92e` by three helpers beside a medium review by part: 10 moved to FIXED.md (#850 with #844, #837, #831, #807, #799 behind it; #851-#854). #850's demotion policy, clock, pause and grant check each fail their test when undone, and its Linux wiring was checked against the kernel by read (a real Linux desktop run is still #332). #853's spent-hold rule, when undone, segfaults its test (#845's use-after-free). The review found nothing release-blocking. New, all Low: #855 (rtkit fallback after a refused demotion), #856 (the waker's flush skips the mix sync), #857 (untested guards, item168 needs Python). No time was left for a third fix run, so no duplicate scan was made. 21 open (no High); 1.0 is finalized next.

1.0.0 (`008dbdea`) was released on 2026-12-23 (CI green on all four, v1.0.0 published). The person then asked for four more cycles, and that no cycle starts until the list is as empty as it can be and fully validated: inside a cycle, fix runs and validations repeat until every in-scope issue is proven; only then the review and duplicate scan. Fix runs no longer wait for CI (checked afterwards). Cycle 1 of 4 after 1.0, 2026-12-24: duplicate scan cleanup-c7 (G1-G23); fix run 1.0.1 (`27140790`; CI green) fixed #855-#857 and did G1-G23. Validated at `27140790` by three helpers: #855 and #856 moved to FIXED.md; #857 fixed in part (four test holes, #858). A helper traced the stress run's Loudness Meter Undo PROBLEM (in 1.0.0 too) to a real bug: a rack slider released in the same frame as its last move gives two Undo steps (#859, Medium). Also new: #860 (a hidden window keeps a seek frozen), #861 (Linux: an rtkit D-Bus timeout may leave a real-time thread untracked). 23 open; the next fix run of this cycle takes #858-#861.

The person then set the rule: each cycle is one or more fix runs over the WHOLE issues list, then a validation of the fixes only; new issues and partial fixes go on the next cycle's list; cycles run until 13:00 on 2026-12-24 or until a cycle finds no new issues. Cycle 2 after 1.0, 2026-12-24: fix run 1.0.2 (`b2499dea`) went through the whole list. Validated at `b2499dea` by three helpers: #338, #345, #857, #858, #860 and #861 moved to FIXED.md. CI failed and 1.0.2 was not released: the new macOS Finder handler replaces winit's app delegate and every macOS start aborts (#862, High); the Linux start step lacks libxkbcommon-x11-0 (#865); a Track EQ test fails on Linux (#864). #859 holds only for a file's rack; Track, Master and Clip racks still split a drag (#863). The 1.0.2 change for #748/#763 was not their cause (back to Open, #868). Also new: #866, #867, #869-#873. 29 open (1 High, 4 Medium); the next cycle's fix run takes the whole list, #862 first. The medium review of 1.0.2 (review-c9) added #874 (#860 on native Wayland) and #875 (a Finder start also opens the last session): 31 open. Duplicate scan cleanup-c8 (H1-H16).

Cycle 3 after 1.0, 2026-12-24: fix run 1.0.3 (`653a1d1a`) went through the whole list and did H1-H16. CI green on all four (the new start steps passed on macOS arm64, macOS Intel and Linux), v1.0.3 released: macOS starts again. Validated at `653a1d1a` by three helpers: #859, #862-#867, #870-#874 moved to FIXED.md (12). #869, #875 and #624 fixed in part; new #876-#879 (all Low: test holes, Finder's open-files method unproven on a real Mac, MIDI Out after a hung send). 23 open, none High or Medium. Medium review of 1.0.3 (review-c10): no new findings. Duplicate scan cleanup-c9 (I1-I7). The next fix run (1.0.4) takes the whole list.

Finishing run, 2026-12-24 (the person: finish up the issues left): fix run 1.0.4 (`479dcba2`) worked through the rest and did I2-I7 (I1 skipped). CI green on all jobs, v1.0.4 released with all four builds; the new macOS step showed AppKit handing a file to AudioCraft on both Macs. Validated at `479dcba2` by two helpers: #869, #875-#878 moved to FIXED.md; #879 fixed in part (#880); new #881. 20 open, none High.

Last small run, 2026-12-24: fix run 1.0.5 (`c4e65a13`) fixed #879's rest, #880 and #881. CI green on all jobs (the macOS open-files step now fails on a miss and passed on both Macs); v1.0.5 released with all four builds. Validated at `c4e65a13`: #879 and #880 moved to FIXED.md; #881 fixed in part (the Finder-launch timing needs a real Mac, #882). What stays open needs a real Mac or hardware, is #380/#667, or is the unreproduced rare failures.

One cycle, 2026-12-30 (three were asked for first; the person then stopped it after one). Medium reviews of the diff `c4e65a13..4f34854b` (1.0.6 to 1.7.0), scripts and MCP (#885-#910) and effects and audio (#911-#926): 42 new, 6 High. Fix run 1.7.1 (`b591905c`): 41 set to Fixed (all six High), not validated yet; #893 did not reproduce and stays open for a check; two leftovers filed as #927 and #928. Windows 1252 passed (the loopback tests the firewall blocks were skipped), Linux 1273 passed. 65 on the list then, 43 of them fixed and waiting for validation.

Cycle 2, 2026-12-30 (asked for by the person afterwards): medium reviews of 1.7.1's fixes (`2b8fc228..b591905c`, #929-#939) and of track groups and the interface in 1.0.6 to 1.7.0 (`c4e65a13..4f34854b`, #940-#950): 22 new, 1 High. #886, #897, #911, #912 and #925 go back to fixed in part. 87 on the list. Fix run 1.7.2 (`f2a8aaf5`, `678cf949`): #929-#950, #927, #928 and the five that came back set to Fixed (29, the High one included), not validated yet. As the builder reported: Windows 1274 passed (the loopback tests the firewall blocks were skipped), Linux 1295 passed, clippy clean, 528 effect settings bit-identical, stress no worse than 1.7.1. Still 87 on the list: 8 open, 12 fixed in part, 67 fixed and waiting for validation.

Cycle 3, 2026-12-30 (the person: a cycle may start every 2.5 hours): two medium reviews of 1.7.2's fixes (`e7b7d00a..678cf949`), effects and assistant (#951-#956) and track groups and interface (#957-#959): 9 new, 1 High. #927, #929, #930, #932 and #947 go back to fixed in part. 96 on the list. Fix run 1.7.3 (`66c0790e`; stopped once from outside when the PC ran out of memory, then resumed): #951-#959 and the five that came back set to Fixed, not validated yet. As the builder reported: Windows 1282 passed (the loopback tests the firewall blocks were skipped), Linux 1303 passed, clippy clean, 528 effect sounds bit-identical, stress no worse than 1.7.2. Still 96 on the list: 8 open, 12 fixed in part, 76 fixed and waiting for validation.

Cycle 4, 2026-12-31: two medium reviews of 1.7.3's fixes (`ee6e947b..66c0790e`), interface and scripts (#960-#964) and effects and engine (#965-#967): 8 new, none High. #953, #955, #956 and #958 go back to fixed in part. 104 on the list. Fix run 1.7.4 (`6abeb74b`): #960-#967 and the four that came back set to Fixed, and #968 (a timing test) found and fixed; not validated yet. As the builder reported: Windows 1293 passed (the loopback tests the firewall blocks were skipped), Linux 1314 passed, clippy clean, effect sounds bit-identical, stress the same verdicts as 1.7.3. 105 on the list: 8 open, 12 fixed in part, 85 fixed and waiting for validation.

Cycle 5, 2026-12-31: two medium reviews of 1.7.4's fixes (`f737873b..6abeb74b`; 1.7.4 is released, CI green on all four), files and interface (#969-#972) and effects and engine (#973, #974): 6 new, none High. #961, #966 and #967 go back to fixed in part. 111 on the list. Fix run 1.7.5 (`1046077c`, `30732606`): #969-#974 and the three that came back set to Fixed, not validated yet; zbus renewed for two security notices; four pool tests (#799, #806-#808) no longer depend on how busy the computer is. As the builder reported: Windows 1301 passed (the loopback tests the firewall blocks were skipped), Linux 1322 passed, clippy clean, 1596 sound comparisons identical to 1.7.4, stress no worse. 111 on the list: 8 open, 12 fixed in part, 91 fixed and waiting for validation.

Cycle 6, 2026-12-31: two medium reviews of 1.7.5's fixes (`98c728aa..30732606`), files and interface (#975-#984) and automation and assistant (#985-#987): 13 new, none High, most of them side effects of new tracks being removed when their file fails. #961, #969, #970 and #974 go back to fixed in part. 124 on the list. Fix run 1.7.6 (`e4f77a5c`): all 13 and the four that came back set to Fixed, not validated yet; a new track whose file fails now stays, so removing tracks by itself is gone from the code. As the builder reported: Windows 1308 passed (the loopback tests the firewall blocks were skipped), Linux 1329 passed, clippy clean, stress no worse than 1.7.5; the before/after sound comparison was skipped, as no code that makes sound changed. 124 on the list: 8 open, 12 fixed in part, 104 fixed and waiting for validation.

Cycle 7, 2026-12-31: two medium reviews of 1.7.6's fixes (`8d47f960..e4f77a5c`), assistant and automation (#988-#990) and files and sessions (#991-#993): 6 new, none High. #984, #986 and #987 go back to fixed in part. 130 on the list. Fix run 1.7.7 (`171ea241`): all six and the three that came back set to Fixed, not validated yet (#988 and #989 solved otherwise than planned, the reasons in their sections). As the builder reported: Windows 1314 passed (the loopback tests the firewall blocks were skipped), Linux 1335 passed, clippy clean, 225 renders with buses, sends and groups bit-identical to 1.7.6, stress no worse. 130 on the list: 8 open, 12 fixed in part, 110 fixed and waiting for validation.

Cycle 8, 2026-12-31: two medium reviews of 1.7.7's fixes (`fa3a9ff7..171ea241`), files and sessions (#994) and automation and assistant (#995-#1000): 7 new, none High; five of them are the stored range of lanes without keyframes. #988, #989 and #990 go back to fixed in part. 137 on the list. Fix run 1.7.8 (`f3feffe0`): all seven and the three that came back set to Fixed, not validated yet; lanes without keyframes store no range any more, and each command says what it acts on. As the builder reported: Windows 1320 passed (the loopback tests the firewall blocks were skipped), Linux 1341 passed, clippy clean, comparison renders bit-identical to 1.7.7, stress no worse. 137 on the list: 8 open, 12 fixed in part, 117 fixed and waiting for validation.

Cycle 9, 2026-12-31: two medium reviews of 1.7.8's fixes (`a8855a80..f3feffe0`), automation and effects (#1001-#1006) and assistant and commands (#1007, #1008): 8 new, none High. #995, #996, #998 and #999 go back to fixed in part. 145 on the list. Fix run 1.7.9 (`6f973c7f`): all eight, the four that came back and #1009 (found by the builder) set to Fixed, not validated yet. As the builder reported: Windows 1327 passed (the loopback tests the firewall blocks were skipped), Linux 1348 passed, clippy clean, comparison renders bit-identical to 1.7.8, stress no worse. 146 on the list: 8 open, 12 fixed in part, 126 fixed and waiting for validation.

1.8.0 (`a2e26757e`, 2026-12-31) moved CraftLibs to `9a8bdc58`; no file in src/ changed, and its run added #1010 to #1012.

Cycle 10, 2027-01-01: two medium reviews of 1.7.9's fixes and 1.8.0's build files (`09cc19d6..a45fe16db`), automation (#1013-#1017) and assistant and build files (#1018-#1020): 8 new, none High. #994, #1001, #1002, #1003, #1006 and #1008 go back to fixed in part. 157 on the list. Fix run 1.8.1 (`a1bc872ec`, `0f85c46e7`, `0c241d045`): all eight, the six that came back, #1010 and #1012 set to Fixed, not validated yet; one rule for how a lane keeps its range, with a broad random test. New and open: #1021 (AltGr on Linux). As the builder reported: Windows 1337 passed (the loopback tests the firewall blocks were skipped), Linux 1358 passed, clippy clean, comparison renders identical to 1.8.0 except curves that leave their lane's range (cut exactly at the edge now), stress no worse. 158 on the list: 9 open, 12 fixed in part, 137 fixed and waiting for validation.

Cycle 11, 2027-01-01: two medium reviews of 1.8.1's fixes (`81ee96588..0c241d045`), assistant, keys and checks (#1022-#1025) and lanes and damaged sessions (#1026-#1030): 9 new, none High. #1010, #1013, #1015, #1019 and #1020 go back to fixed in part. 167 on the list. Fix run 1.8.2 (`cc5f52b53`, `b7d5a193a`): all nine, the five that came back and #1021 set to Fixed, not validated yet (#1021 not tried on a real Linux keyboard); zbus 5.19.3. As the builder reported: Windows 1345 passed (the loopback tests the firewall blocks were skipped), Linux 1366 passed, clippy clean, comparison renders identical to 1.8.1, stress no worse. 167 on the list: 8 open, 12 fixed in part, 147 fixed and waiting for validation.

Cycle 12, 2027-01-01: two medium reviews of 1.8.2's fixes (`782b6b5f3..b7d5a193a`), assistant, keys and checks (#1031-#1038) and damaged sessions and keyframes (#1039-#1042): 12 new, none High; five of them are what an assistant's waiting edit means. #1013, #1021, #1022, #1023, #1026, #1027 and #1029 go back to fixed in part. 179 on the list. Fix run 1.8.3 (`1ce0fcdd7`): all twelve and the seven that came back set to Fixed, not validated yet (#1021 and #1033 not tried on a real Linux keyboard). Windows 1352 passed as the builder reported (the loopback tests the firewall blocks were skipped), Linux 1373 passed, clippy clean, comparison renders identical to 1.8.2; the stress test was run three times for each version and its differences are noise (64 tracks with 10 effects: 0.99x, 1.34x and 1.31x headroom against 1.02x, 1.41x and 0.97x). 179 on the list: 8 open, 12 fixed in part, 159 fixed and waiting for validation. No more code reviews after this one (the person's decision): next the fixes are validated, then the builder fixes what is left.

Validation, 2027-01-01, of 1.8.3 (`d75881b24`), by checkers that made none of the fixes, each fix undone at its call site in a separate copy: parts A (scripts and the Allow window, 32) and B (audio engine and effects, 32): 63 proven and moved to FIXED.md, 13 of them with a new test; #921 in part. New, found on the way: #1043-#1045. Parts C (waiting edits and keys, 26), D (automation lanes and curves, 33) and E (tracks, files and tests, 36): 90 proven, 9 of them with a new test; #985, #1013, #1031, #1036 and #1037 in part; new: #1046-#1054. In all 153 of 159 proven, and 17 tests in the code, ignored until their issue is fixed, show what is missing. 38 on the list: 20 open, 18 fixed in part.

Validation, 2027-01-02, of 1.8.4 (`031fbc04f`, its 18 fixes), the same way, by two checkers: all 18 hold for the failure they were made for. 9 proven and moved to FIXED.md (#921, #985, #1013, #1031, #1045, #1051-#1054), 9 in part (#1036, #1037, #1043, #1044, #1046-#1050: gaps beside what was fixed; #1049's is new in 1.8.4). New, found on the way: #1055-#1057, the same in 1.8.3. 12 new tests, and 11 more, ignored until their issue is fixed, show what is missing. 37 exports without moving effect lanes are bit for bit the same with all fixes on and undone. 32 on the list: 11 open, 21 fixed in part.

When a part's `/code-review` has run and its findings are in ISSUES(N).md, write its date and
item numbers in the Status column.

### After every review: into ISSUES(N).md

A review is not done until what it found is written in ISSUES(N).md, so it can be worked on later.
The reviewer only reports; whoever ran it (Claude, or a person) writes it down, before the next
part starts:

1. **Each finding the review reports**, confirmed or not (a review's "plausible" ones too, marked
   "(unconfirmed)" in the title), goes into ISSUES(N).md:
   - **Already listed:** don't add it again. Update the **Re-checked** line in its section; if
     the review says it is gone, move it to FIXED.md with status Gone.
   - **New:** the next number; an overview row (by category, then priority) with its priority,
     one line, status **Open** and today's **Found** date; and a section under its category, in
     the form above. A category that does not exist yet gets a heading of its own. The counts at
     the top of ISSUES(N).md and in the category heading are updated.
   - **Priority** from what it does, not from the reviewer's label: `important` and
     `pre_existing` are High or Medium by the rules above; `nit` is Low.
2. **The part's Status** in the parts table: the date it ran and the item numbers it added.
3. **One commit for the part** (REVIEW.md and ISSUES(N).md) on a branch (never on `main`), message
   "REVIEW.md: <part> findings N-M", pushed, with a pull request to `main`. A review that found nothing new is
   written down too (the part's Status, the re-checked dates).

**Working the list later:** take Open items by priority (High first). Each fix is its own change,
made when it is asked for, following AGENTS.md (tests, CHANGELOG, version). The fix sets the item
to **Fixed** with the date, its commit and its test in the item's section (box ticked) and its
overview row. Once the fix is shown to be in the code and proven (a test that fails without the
fix; for a comment, a read; where no test can reach it, such as timing, hardware, panels or CI, a
code review of the fix), the issue moves to FIXED.md: its row and section leave ISSUES(N).md, a short
entry (found, fixed, verified and how) goes under its category in FIXED.md, and both files' counts
are updated. A fix found to be partial stays in ISSUES(N).md as "Fixed in part, see #N" with a new
issue N for the rest.

**Who validates (the person's rule, 2026-12-18):** the session that fixes an issue only sets it to
**Fixed**; it never moves its own fixes to FIXED.md, and an issue it finds and fixes itself is
added to ISSUES(N).md as Fixed, not to FIXED.md. Its own check of the fix (a mutation run, a read)
may be written as a **Note:** for the validator. Only a separate check (another session, a review)
validates a fix and moves it to FIXED.md. The 18 entries a builder had moved itself went back to
ISSUES(N).md as Fixed on 2026-12-18 (#648, #650-652, #669-672, #684, #685, #687, #689, #703, #707,
#709, #710, #716, #727).
