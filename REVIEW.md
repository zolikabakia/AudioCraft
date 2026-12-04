# AudioCraft code review

Review of AudioCraft's own code (`src/`, `build.rs`, `installer/`, `scripts/`), 3 December 2026,
at commit `76a2b79`. Items 14-181 come from a second, part-by-part reading of `src/` at `a09fb33`
(audio engine: `engine.rs`, `audio.rs`, `par.rs`, `peakcache.rs`, then the mix render in
`session.rs`, `Chain` in `dsp.rs` and `PluginProc` in `plugins.rs`; network: `instance.rs`, `ffmpeg.rs`; MCP: `mcp.rs`; files, effects, interface, and tests, build and startup: see the table below). The vendored libraries (`vendor/`, CraftLibs and the crates) are not reviewed.

Two lists are kept:

- **This file:** findings from reading the code, with a fix for each, a status and dates (see "How a finding is tracked").
- **The issues "Automated review: fix list (<branch>)":** one per branch, rewritten on every push
  to that branch by the Review workflow (`.github/workflows/review.yml`): clippy lints in the
  project's own code and known security holes in its dependencies (cargo audit). Branches never
  overwrite each other's list; a deleted branch's issue is closed and kept. The same report is on
  each run's summary page.

Overall the code is careful: the MCP server checks Host, Origin and a token, saving goes through
atomic writes, and the never-crash rule shows. The findings below are mostly about the real-time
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
- **Two lists:** this file (findings from reading the code) and the issue "Automated review:
  fix list (<branch>)" for each branch (clippy and cargo audit, rewritten on every push).
- **Existing findings:** a review skips what the fix list already holds, but says whether each
  one it meets is still present (that is its re-check, see below).

**How a finding is tracked.** Every finding gets the next number and a row in the fix list with
its status and dates, and a section below it (`### N. Title (Priority)`: location, what happens
and when, **Fix:**, and the test that proves it; AGENTS.md: every crash fix ships with a
regression test).

| Status | Meaning |
|---|---|
| Open | Found, not fixed |
| Fixed | A change fixing it is in (commit named in the section) |
| Verified | The fix's test fails without the fix and passes with it, and a re-read confirms it |
| Won't fix | Decided against (the reason in the section) |
| Gone | No longer present (code removed or changed for another reason) |

Dates (YYYY-MM-DD): **Found** when it was written down, **Fixed** when the fix went in, **Verified**
when it was checked as above, **Re-checked** the last review that met it still present (or not).
Priority: **High** a crash, data loss, or a dropout in normal use; **Medium** wrong results,
freezes or a security gap in a likely situation; **Low** rare cases, small costs, hardening
(something that cannot happen today because every caller is careful, marked "(hardening)").

### Layer 3: the parts, their order and their focus

Every part's prompt starts with the same opening, then its checklist:

> Full-file review, not a diff: read every line of these files as they are on `main`. Follow a
> call into another file when it decides whether something is a bug (which thread runs it, what
> a caller guarantees). Skip findings already in REVIEW.md, but say for each one you meet whether
> it is still present. Check the rules in AGENTS.md (never crash: no `unwrap` on outside data, no
> `clamp` whose bounds can cross; atomic writes; paths per docs/PATHS-AND-RECENT.md). For each
> finding give: file and line, what happens and when (the input or state that causes it), a
> fix, and a test that would prove the fix.

| # | Part | Files | Checklist | Status |
|---|---|---|---|---|
| 1 | Audio engine | `engine.rs`, `audio.rs`, `par.rs`, `peakcache.rs`; in `session.rs` the mix render (`ChainCache`, `render_mix`, `track_signal`, `Delay`, `MixRender`); `Chain` in `dsp.rs`; `PluginProc` in `plugins.rs` | Plain bugs; audio-thread hazards (allocation, locks, waiting, plug-in calls from the wrong thread, panics); thread safety between the UI, workers and callbacks; NaN, overflow, division by zero and denormals; sample-rate and device changes; `unsafe` that isn't safe | Read by hand 2026-12-03 (items 14-25); `/code-review` 2026-12-03 at `60a7cea5`: items 41-62 added, items 1, 2, 5, 14-25, 32, 34 re-checked (still present) |
| 2 | Network | `instance.rs`; the decoder search and download in `ffmpeg.rs` | Untrusted input from other programs and the network; local sockets other accounts can reach; files with secrets and their permissions; programs started and where they are found | Read by hand 2026-12-03 (items 26-29); `/code-review` 2026-12-03 at `60a7cea5`: items 63-77 added, items 8, 9, 11, 26-29 re-checked (still present) |
| 3 | MCP | `mcp.rs` | The server's sign-in, Host/Origin checks, size limits and time limits; permission levels and what each command really does; the Allow/Deny step; every tool's input (indices, times, names); edits that skip Undo | Read by hand 2026-12-03 (items 30-33); `/code-review` 2026-12-03 at `60a7cea5`: items 78-91 added, items 6, 7, 9, 27, 30-33 re-checked (still present; 32 through `clip.mixdown_new`) |
| 4 | Files: open, import, export | the rest of `session.rs`, `sesx.rs`, `export.rs`, `filecmds.rs`, `relink.rs`, `imports.rs`, `library.rs`, `workspace.rs`, `video.rs`, `compat.rs`, `probe.rs`, `assoc.rs`, the rest of `ffmpeg.rs` | Damaged or hostile files (a file from anywhere must never crash AudioCraft); huge sizes and memory; overflow and indexing; paths, links, network shares; half-finished writes losing a session or a file; temporary files that collide; export that writes the right thing; sessions replacing each other cleanly | Partly read by hand 2026-12-03 (items 32, 34-37); `/code-review` 2026-12-03 at `60a7cea5`: items 92-116 added (117 from the user's report), items 4, 8, 11, 12, 15, 26, 29, 32, 34-37, 41, 63, 65, 76 re-checked (still present) |
| 5 | Effects | the rest of `dsp.rs`, `fx2.rs`, `fx3.rs`, `fft.rs`, `spectral.rs`, `curves.rs`, `equi.rs`, `craftfx.rs`, `tract.rs`, `rack.rs`, `lanes.rs`, `speech.rs`, the rest of `plugins.rs`, `plugdock.rs` | Allocation and locks while processing; crashes from bad lengths, rates or settings (from files and MCP); NaN, denormals and unstable feedback; tails and latency; sample-rate changes; out-of-range settings; speech text reaching a shell | Scanned 2026-12-03 (items 34, 38); `/code-review` 2026-12-04 at `60a7cea5`: items 118-135 added, items 34 and 38 extended, items 3, 10, 39, 47, 48, 50 re-checked (still present); items 22, 23, 52 (in `Chain`, part 1) not re-checked |
| 6 | Interface | `app.rs`, `commands.rs`, `keys.rs`, `shortcuts.rs`, `menus.rs`, `menus_more.rs`, `dialogs.rs`, `panels.rs`, `layout.rs`, `dock.rs`, `ui_wave.rs`, `ui_multi.rs`, `prefs.rs`, `prefs_ui.rs`, `theme.rs`, `fx_ui.rs`, `tract_ui.rs`, `cmenu.rs`, `cw.rs`, `sysui.rs`, `icon.rs`, `lucide.rs`, `workflows.rs`, `extras.rs`, `procs.rs`, `sysinfo.rs`, `bench.rs` | Crashes from stale selections and ids after deletes, non-ASCII text, `clamp` in layout; NaN in drawing; loops sized by user data; slow work every frame (disk, decoding on the UI thread); edits that skip Undo or don't restore exactly; commands missing from `commands.rs` or the docs | Scanned 2026-12-03 (items 39-40); `/code-review` 2026-12-04 at `60a7cea5`: items 136-157 added, items 8, 11, 14, 36, 39, 40 re-checked (still present); items 32, 70 not re-checked. Read lightly (worth a second pass): most of `theme.rs` and `dialogs.rs`, `lucide.rs`, `icon.rs`, the clip drawing in `ui_multi.rs` |
| 7 | Tests, build and startup | `tests*.rs`, `main.rs`, `build.rs`, `installer/`, `scripts/`, `tools/` (committed), `.github/` | Tests that can't fail or fail at random; missing tests for the worst findings; startup and command-line bugs; the build, packaging and CI scripts (what they download, sign or publish) | `/code-review` 2026-12-04 at `60a7cea5`: items 158-181 added, items 4, 12, 26 re-checked (still present); items 63, 77, 89 not re-checked. Read lightly: `tests.rs`, `tests_app.rs`, `tests_rules.rs` (harness and risky parts read, the rest searched). To confirm by running: items 160 (uninstall quoting) and 164 (macOS opens) |

When a part's `/code-review` has run and its findings are in the fix list, write its date and
item numbers in the Status column.

### After every review: into the fix list

A review is not done until what it found is written in this file, so it can be worked on later.
The reviewer only reports; whoever ran it (Claude, or a person) writes it down, before the next
part starts:

1. **Each finding the review reports**, confirmed or not (a review's "plausible" ones too, marked
   "(unconfirmed)" in the title), goes into the fix list:
   - **Already listed:** don't add it again. Set its **Re-checked** date; if the review says it is
     gone, set its status to Gone.
   - **New:** the next number; a table row with its priority, area, one line, status **Open** and
     today's **Found** date; and a section `### N. Title (Priority)` with the location, what
     happens and when, **Fix:** and the test.
   - **Priority** from what it does, not from the reviewer's label: `important` and
     `pre_existing` are High or Medium by the rules above; `nit` is Low.
2. **The part's Status** in the parts table: the date it ran and the item numbers it added.
3. **One commit for the part** on a branch (never on `main`), message "REVIEW.md: <part>
   findings N-M", pushed, with a pull request to `main`. A review that found nothing new is
   written down too (the part's Status, the re-checked dates).

**Working the list later:** take Open items by priority (High first). Each fix is its own change,
made when it is asked for, following AGENTS.md (tests, CHANGELOG, version). The fix sets the item
to **Fixed** with the date and its commit in the item's section; when its test is shown to fail
without the fix and pass with it, the item becomes **Verified**. Items are never deleted: a fixed
one stays as the record.

## Fix list

| # | Priority | Area | Finding | Status | Found | Fixed | Verified | Re-checked |
|---|---|---|---|---|---|---|---|---|
| 1 | High | Recording | Recording grows a `Vec` one sample at a time inside the audio input callback | Open | 2026-12-03 | | | 2026-12-03 |
| 2 | Medium | Audio engine | The audio callbacks wait on the same lock the interface holds | Open | 2026-12-03 | | | 2026-12-03 |
| 3 | Medium | Speech (Windows) | Curly quotes in the text break out of the PowerShell string | Open | 2026-12-03 | | | 2026-12-04 |
| 4 | Medium | Tests | CI never ran the tests; 4 fail on Linux | Open | 2026-12-03 | | | 2026-12-04 |
| 5 | Low | Effects rack | Dry/wet copies the whole block on the audio thread | Open | 2026-12-03 | | | 2026-12-03 |
| 6 | Low | MCP | Request line and headers are read without a size bound | Open | 2026-12-03 | | | 2026-12-03 |
| 7 | Low | MCP | The connection limit can be exceeded (check, then count) | Open | 2026-12-03 | | | 2026-12-03 |
| 8 | Low | Files | Recent files and workspaces are not written atomically | Open | 2026-12-03 | | | 2026-12-04 |
| 9 | Low | Security | Access tokens come from a hasher, not the system's random source | Open | 2026-12-03 | | | 2026-12-03 |
| 10 | Low | Speech (Linux/macOS) | Text that starts with `-` is read as an option | Open | 2026-12-03 | | | 2026-12-04 |
| 11 | Low | Files | Paths with non-UTF-8 names are changed when saved or opened | Open | 2026-12-03 | | | 2026-12-04 |
| 12 | Low | Lints | About 430 clippy findings, 22 of them worth a look | Open | 2026-12-03 | | | 2026-12-04 |
| 13 | Low | Dependencies | `url` 2.5.8 has a known hole; one crate is yanked | Open | 2026-12-03 | | | |
| 14 | Medium | Files | Opening a WAV reads the whole file again on the UI thread, for its metadata | Open | 2026-12-03 | | | 2026-12-04 |
| 15 | Medium | Export | Every MP3/AAC export uses the same temporary WAV | Open | 2026-12-03 | | | 2026-12-03 |
| 16 | Low | Files | AIFF files over 4 GB are written with wrong sizes, without a warning | Open | 2026-12-03 | | | 2026-12-03 |
| 17 | Low | Files | iXML metadata overwrites the RF64 size marker of a float WAV over 4 GB | Open | 2026-12-03 | | | 2026-12-03 |
| 18 | Low | Audio engine | Monitored input piles up when no output stream drains it | Open | 2026-12-03 | | | 2026-12-03 |
| 19 | Low | Audio engine | The input callback allocates on every buffer | Open | 2026-12-03 | | | 2026-12-03 |
| 20 | Low | Audio engine | A loop shorter than one sample would hang the audio thread (hardening) | Open | 2026-12-03 | | | 2026-12-03 |
| 21 | Low | Files | `load` trusts the decoder's sample rate; 0 Hz would crash `resample` (hardening) | Open | 2026-12-03 | | | 2026-12-03 |
| 22 | High | Audio engine | Effect automation rebuilds effects and copies the rack inside the audio callback | Open | 2026-12-03 | | | 2026-12-03 |
| 23 | Medium | Audio engine | Every chain update resets the dry delay of part-wet effects (crackle under automation) | Open | 2026-12-03 | | | 2026-12-03 |
| 24 | Low | Audio engine | The multitrack render allocates on every block | Open | 2026-12-03 | | | 2026-12-03 |
| 25 | Low | Audio engine | The read-ahead for delay compensation renders in one callback | Open | 2026-12-03 | | | 2026-12-03 |
| 26 | High | Security | The "bundled" FFmpeg is looked for in the working folder and in folders above the program, so a planted `ffmpeg` runs | Open | 2026-12-03 | | | 2026-12-04 |
| 27 | Medium | Security | On Linux and macOS the hand-over and MCP tokens are in files other accounts can read | Open | 2026-12-03 | | | 2026-12-03 |
| 28 | Low | Network | One slow local connection holds the file hand-over listener | Open | 2026-12-03 | | | 2026-12-03 |
| 29 | Low | Network | Download a free decoder runs what it downloaded without checking it | Open | 2026-12-03 | | | 2026-12-03 |
| 30 | Medium | MCP | "Ask me before each change" shows only a batch's first change; Allow runs the whole batch | Open | 2026-12-03 | | | 2026-12-03 |
| 31 | Medium | MCP | Navigate & play may start recording from the microphone, unasked | Open | 2026-12-03 | | | 2026-12-03 |
| 32 | Medium | Files | Mixdown and export grow their result with no memory check: a long session ends the program | Open | 2026-12-03 | | | 2026-12-03 |
| 33 | Low | MCP | Times from assistants have no upper limit (the UI's time fields stop at 1e7 s) | Open | 2026-12-03 | | | 2026-12-03 |
| 34 | Medium | Files | Effect settings read from session files are not range-checked; a delay time sizes an allocation on the audio thread | Open | 2026-12-03 | | | 2026-12-04 |
| 35 | Medium | Security | Opening a session (Windows) connects to any server its media paths name, sending the user's credentials | Open | 2026-12-03 | | | 2026-12-03 |
| 36 | Medium | Files | Video export writes over the target in place and deletes it on failure; the same-file check compares text | Open | 2026-12-03 | | | 2026-12-04 |
| 37 | Low | Files | A very tall video makes each thumbnail frame gigabytes | Open | 2026-12-03 | | | 2026-12-03 |
| 38 | Low | Effects | Some effects allocate on every block or FFT frame on the audio thread | Open | 2026-12-03 | | | 2026-12-04 |
| 39 | Low | Interface | The Leveler graph's `clamp` panics for a negative maximum gain from a file | Open | 2026-12-03 | | | 2026-12-04 |
| 40 | Low | Interface | Files at a very low sample rate (under about 80 Hz) panic the spectral and pitch displays | Open | 2026-12-03 | | | 2026-12-04 |
| 41 | High | Audio engine | A clip offset or speed from a session file panics `sample_at` (playback, mixdown) | Open | 2026-12-03 | | | 2026-12-03 |
| 42 | Medium | Audio engine | A lost output device is never noticed: playback goes silent, a recording is cut short without a word | Open | 2026-12-03 | | | |
| 43 | Medium | Audio engine | Choosing another output device leaves every effect at the old sample rate | Open | 2026-12-03 | | | |
| 44 | Low | Audio engine | A rate change keeps clip effect chains at the old rate | Open | 2026-12-03 | | | |
| 45 | Medium | Audio engine | Input monitoring is pitch-shifted and broken up when input and output run at different rates | Open | 2026-12-03 | | | |
| 46 | Medium | Audio engine | Looping in Multitrack plays audio from past the loop end when a track has latency | Open | 2026-12-03 | | | |
| 47 | Medium | Audio engine | A rack Mix below 100 % with a latent effect comb-filters the sound | Open | 2026-12-03 | | | 2026-12-04 |
| 48 | Medium | Audio engine | NaN and infinite samples reach the sound card when no effect runs | Open | 2026-12-03 | | | 2026-12-04 |
| 49 | Medium | Audio engine | The audio callbacks take egui's context lock to ask for a repaint | Open | 2026-12-03 | | | |
| 50 | Medium | Audio engine | Reverb and delay tails decay into denormals: CPU spikes when it goes quiet | Open | 2026-12-03 | | | 2026-12-04 |
| 51 | Low | Audio engine | Automation is found by a linear scan per sample: dense lanes cost more and more | Open | 2026-12-03 | | | |
| 52 | Low | Audio engine | A plug-in's latency change leaves a part-wet slot's dry part at the old delay | Open | 2026-12-03 | | | |
| 53 | Low | Audio engine | An input device whose widest layout is 64-bit float cannot be opened | Open | 2026-12-03 | | | |
| 54 | Low | Files | A WAV just under 4 GB with metadata gets a wrapped RIFF size | Open | 2026-12-03 | | | |
| 55 | Medium | Files | On macOS a WAV or AIFF claiming a huge length ends the program instead of being refused | Open | 2026-12-03 | | | |
| 56 | Low | Files | A damaged peak-cache file can make AudioCraft reserve gigabytes | Open | 2026-12-03 | | | |
| 57 | Low | Audio engine | The Multitrack output callback allocates its render buffer every block | Open | 2026-12-03 | | | |
| 58 | Low | Audio engine | A panicking `par::map` worker silently drops its results: uneven channels panic later | Open | 2026-12-03 | | | |
| 59 | Low | Audio engine | Extra-device warnings in Preferences repeat or vanish | Open | 2026-12-03 | | | |
| 60 | Low | Audio engine | `build_out` does not guard a 0-channel config (hardening) | Open | 2026-12-03 | | | |
| 61 | Low | Audio engine | `remap_channels` divides by zero for audio with no channels (hardening) | Open | 2026-12-03 | | | |
| 62 | Low | Files | `has_bext` finds "bext" in sample data or text, not only as a chunk | Open | 2026-12-03 | | | |
| 63 | High | Security | On Windows a video import can run an `ffmpeg.exe` planted under `C:\opt`, `C:\usr` (guessed Unix folders) | Open | 2026-12-03 | | | 2026-12-03 |
| 64 | Medium | Network | After Download a free decoder, Preferences > Video snaps back to it and rescans the disk every frame | Open | 2026-12-03 | | | |
| 65 | Medium | Security | A relative or empty PATH entry makes the FFmpeg search look in the working folder | Open | 2026-12-03 | | | 2026-12-03 |
| 66 | Low | Security | A new start trusts any program that answers "ok" on the port in `instance.json` | Open | 2026-12-03 | | | |
| 67 | Low | Network | The new start reads the running instance's answer with no size limit | Open | 2026-12-03 | | | |
| 68 | Low | Files | On Linux a non-UTF-8 file name double-clicked while AudioCraft runs never opens | Open | 2026-12-03 | | | |
| 69 | Medium | Network | A stalled decoder download stays "Downloading..." forever; curl may follow redirects to http | Open | 2026-12-03 | | | |
| 70 | Medium | Interface | Testing or detecting a decoder can freeze the window: `-version` runs with no time limit on the UI thread | Open | 2026-12-03 | | | |
| 71 | Low | Files | `instance::forget` rewrites `instance.json` non-atomically, after a separate pid check | Open | 2026-12-03 | | | |
| 72 | Low | Network | Opening and closing a second AudioCraft leaves the first one deaf to double-clicked files | Open | 2026-12-03 | | | |
| 73 | Low | Network | Handing over more than 256 files drops the rest without a word | Open | 2026-12-03 | | | |
| 74 | Low | Network | A file can open twice: the listener opens a request whose sender already gave up | Open | 2026-12-03 | | | |
| 75 | Low | Network | The open-files thread spins at full CPU when `accept` keeps failing | Open | 2026-12-03 | | | |
| 76 | Low | Security | The decoders folder can fall back to a relative path or the shared `/tmp` | Open | 2026-12-03 | | | 2026-12-03 |
| 77 | Low | Tests | The hand-over listener has no test of its real code | Open | 2026-12-03 | | | |
| 78 | Medium | MCP | After "New token" (or any MCP setting change) on a fixed port, the server does not start again and never retries | Open | 2026-12-03 | | | |
| 79 | Medium | MCP | While the mouse stays down, an assistant's edit is held for ever, then may run twice | Open | 2026-12-03 | | | |
| 80 | Medium | MCP | A request whose HTTP connection gave up (504) still runs later | Open | 2026-12-03 | | | |
| 81 | Medium | MCP | An assistant edit that changes nothing renames the person's last History step | Open | 2026-12-03 | | | |
| 82 | Medium | MCP | `set_routing` answers "refused" after it has already changed the routing | Open | 2026-12-03 | | | |
| 83 | Medium | MCP | `add_clip` places a file of another sample rate without asking: it plays at the wrong speed and pitch | Open | 2026-12-03 | | | |
| 84 | Medium | MCP | Deleting a track above the selected one moves the person's selection to another track | Open | 2026-12-03 | | | |
| 85 | Medium | MCP | Some assistant edits cannot be undone although the Allow window promises Ctrl+Z | Open | 2026-12-03 | | | |
| 86 | Low | MCP | More commands at "Navigate & play" open windows or rewrite preferences than item 31 lists | Open | 2026-12-03 | | | |
| 87 | Low | MCP | Eight slow local connections block MCP for everyone, no token needed | Open | 2026-12-03 | | | |
| 88 | Low | MCP | A `clip` argument is ignored with track "master" or "file": another rack or envelope is edited | Open | 2026-12-03 | | | |
| 89 | Low | MCP | The `--mcp-stdio` bridge never answers a batch whose HTTP request fails | Open | 2026-12-03 | | | |
| 90 | Low | MCP | A wrong token is answered before the body is read: on Windows the client may lose the answer | Open | 2026-12-03 | | | |
| 91 | Low | MCP | A `tools/call` notification (no id) is put before the person but can never run | Open | 2026-12-03 | | | |
| 92 | High | Files | A session with one field this build can't read opens empty, counts as saved, and Ctrl+S writes over it | Open | 2026-12-03 | | | |
| 93 | Medium | Files | A track or clip id of `u64::MAX` in a session file crashes AudioCraft on open | Open | 2026-12-03 | | | |
| 94 | High | Files | Saving as .sesx silently loses the Master's effects, every Track EQ, Master mute, the metronome and clip groups | Open | 2026-12-03 | | | |
| 95 | Medium | Files | A copied .acsession project opens the original drive's media (rule P3) | Open | 2026-12-03 | | | |
| 96 | Medium | Files | A video whose header states an absurd duration ends the program | Open | 2026-12-03 | | | |
| 97 | Medium | Files | A video's sound is imported with no memory check, holding two full copies | Open | 2026-12-03 | | | |
| 98 | Medium | Export | The MP3/AAC bit rate chosen in Export is ignored: every file is 256 kbit/s | Open | 2026-12-03 | | | |
| 99 | Medium | Export | Export cuts the last dotted part of a name: "take.2" is written as "take.wav", over another file | Open | 2026-12-03 | | | |
| 100 | Medium | Files | Bounce to New Track bakes the Master into the track; a track routed to a bus bounces as silence | Open | 2026-12-03 | | | |
| 101 | Medium | Export | Exports and mixdowns include the metronome clicks when the metronome is on | Open | 2026-12-03 | | | |
| 102 | Low | Files | A decoder panic on a damaged file leaves its import "pending" for ever, with no error | Open | 2026-12-03 | | | |
| 103 | Medium | Files | Opening many files at once decodes them all in parallel and defeats the memory check | Open | 2026-12-03 | | | |
| 104 | Medium | Files | The native session loader trusts the file's sample rate, bit depth and track heights | Open | 2026-12-03 | | | |
| 105 | Medium | Files | Opening a session decodes all its media on the interface thread: frozen window, no cancel | Open | 2026-12-03 | | | |
| 106 | High | Export | Export can write over an open file, its own source by default, and the editor still says it is saved | Open | 2026-12-03 | | | |
| 107 | High | Files | Save Selection As can write over the open file and leave it marked saved: closing it loses the rest | Open | 2026-12-03 | | | |
| 108 | Medium | Files | Import Application Settings is undone by the running app; the export bundles the MCP token | Open | 2026-12-03 | | | |
| 109 | Low | Files | Many clips on a track make every edit and save slow (all clips compared with all others) | Open | 2026-12-03 | | | |
| 110 | Low | Files | Session files are read whole, with no size limit, before anything checks they are sessions | Open | 2026-12-03 | | | |
| 111 | Medium | Files | One unreadable entry in workspaces.json throws away all saved workspaces, for good at the next save | Open | 2026-12-03 | | | |
| 112 | Low | Files | Relink can point a file at a path already open as another file: two entries, one disk file | Open | 2026-12-03 | | | |
| 113 | Low | Files | Open Append panics for a part with no channels (hardening) | Open | 2026-12-03 | | | |
| 114 | Low | Export | "Include markers and other metadata" never writes markers | Open | 2026-12-03 | | | |
| 115 | Low | Files | Close All asks about the session differently from other closes; a session with no clips is never asked about | Open | 2026-12-03 | | | |
| 116 | Low | Export | Cancel during a background Save or "opening it in the editor" does nothing | Open | 2026-12-03 | | | |
| 117 | Medium | Files | Opening a new or recent session keeps the previous session's files open in Files (reported by the user) | Open | 2026-12-03 | | | |
| 118 | High | Effects | A plug-in editor can save its state into another plug-in's slot after the rack changes | Open | 2026-12-04 | | | |
| 119 | Medium | Effects | Moving, removing or pasting effects in the panel leaves their automation on the wrong slot | Open | 2026-12-04 | | | |
| 120 | Medium | Effects | `set_auto_param` never clamps: an automation value from a file sizes an allocation on the audio thread | Open | 2026-12-04 | | | |
| 121 | Low | Effects | An FFT Filter with an empty curve from a file panics when its editor opens | Open | 2026-12-04 | | | |
| 122 | Medium | Effects | DeHummer harmonics from a file have no limit: freeze, or the program ends | Open | 2026-12-04 | | | |
| 123 | Medium | Effects | Delay and Flanger feedback can reach 1.0 through MCP or automation: echoes never die | Open | 2026-12-04 | | | |
| 124 | Medium | Effects | List settings (Graphic EQ bands, notch frequencies, curve points) get a 0..1 range in MCP and automation | Open | 2026-12-04 | | | |
| 125 | Medium | Effects | Apply writes the rack's effects into the file when the rack's power is off | Open | 2026-12-04 | | | |
| 126 | Medium | Effects | A spectral edit holds the whole selection's spectrum in memory, with no memory check | Open | 2026-12-04 | | | |
| 127 | Low | Effects | A large pitch shift or stretch (e.g. `--batch --do process.pitch=-500`) asks for enormous memory | Open | 2026-12-04 | | | |
| 128 | Low | Effects | Dragging a Parametric EQ band panics on a file below about 20 Hz (`clamp` bounds cross) | Open | 2026-12-04 | | | |
| 129 | Low | Plug-ins | The first touch of a hosted plug-in scans and loads every VST3 when a user folder is set | Open | 2026-12-04 | | | |
| 130 | Low | Effects | Loudness Meter and Auto Pitch windows show whichever instance ran last | Open | 2026-12-04 | | | |
| 131 | Low | Plug-ins | Space cannot be typed into a plug-in editor's text fields (Windows) | Open | 2026-12-04 | | | |
| 132 | Low | Plug-ins | Reattaching a background plug-in editor brings it to the front | Open | 2026-12-04 | | | |
| 133 | Low | Plug-ins | With editors open, every frame clones each rack and takes the engine lock | Open | 2026-12-04 | | | |
| 134 | Low | Speech | A failed speech generation leaves its temporary WAV behind | Open | 2026-12-04 | | | |
| 135 | Medium | Security | Speech runs the first `powershell.exe` found, starting in AudioCraft's own folder (Windows) | Open | 2026-12-04 | | | |
| 136 | Medium | Interface | Diagnostics keeps scan results across files and edits: Delete All cuts another file's ranges | Open | 2026-12-04 | | | |
| 137 | Medium | Interface | Markers panel edits in Multitrack never mark the session changed: closing loses them | Open | 2026-12-04 | | | |
| 138 | Medium | Interface | Marker and metronome edits are outside Undo: Ctrl+Z undoes an earlier, unrelated edit | Open | 2026-12-04 | | | |
| 139 | Medium | Interface | Showing the Properties panel changes the selected track's height and clip's gain | Open | 2026-12-04 | | | |
| 140 | Low | Interface | Dragging a clip below the last track adds several tracks | Open | 2026-12-04 | | | |
| 141 | Medium | Interface | The Rack Effect window follows a track index: after a delete it edits another track | Open | 2026-12-04 | | | |
| 142 | Medium | Interface | Undo keeps the keyframe selection by index: Delete then removes other keyframes | Open | 2026-12-04 | | | |
| 143 | Medium | Interface | A clip with a negative length from a file panics when its envelope is clicked | Open | 2026-12-04 | | | |
| 144 | Medium | Interface | Delete Silence copies the whole file once per pause on the UI thread | Open | 2026-12-04 | | | |
| 145 | Medium | Interface | Fade and Gain Envelope sort the curve for every sample on the UI thread | Open | 2026-12-04 | | | |
| 146 | Low | Interface | The Properties panel scans every sample of the file every frame | Open | 2026-12-04 | | | |
| 147 | Low | Interface | `sync_engine` clones and compares the file rack every frame under the engine lock | Open | 2026-12-04 | | | |
| 148 | Low | Interface | Statistics and Frequency Analysis rescan the selection every frame while it is dragged | Open | 2026-12-04 | | | |
| 149 | Low | Interface | The Diagnostics click scan can freeze the window on loud noisy audio | Open | 2026-12-04 | | | |
| 150 | Medium | Files | One unreadable value in preferences.json resets every preference, for good at the next save | Open | 2026-12-04 | | | |
| 151 | Low | Interface | Free disk space is queried on the UI thread every second (freezes on a dropped share) | Open | 2026-12-04 | | | |
| 152 | Low | Interface | "Add Stereo Track Below" clones the clicked track (mono, armed, bus...) | Open | 2026-12-04 | | | |
| 153 | Low | Interface | The header menu's Delete Track leaves selections naming the removed track | Open | 2026-12-04 | | | |
| 154 | Low | Interface | Middle ellipsis lays out one string per character, every row, every frame | Open | 2026-12-04 | | | |
| 155 | Low | Interface | The Media Browser lists the current drive twice (Windows) | Open | 2026-12-04 | | | |
| 156 | Low | Interface | Session commands create an empty session when none is open, even when they fail | Open | 2026-12-04 | | | |
| 157 | Low | Interface | Track header and Diagnostics actions are not registered commands (AGENTS.md) | Open | 2026-12-04 | | | |
| 158 | Medium | Tests | `tests_auto.rs` is never compiled: the automation tests can never fail | Open | 2026-12-04 | | | |
| 159 | High | CI | Every push to main replaces a published release's downloads with builds of later code | Open | 2026-12-04 | | | |
| 160 | Medium | Installer | Uninstall probably leaves the AudioCraft folder (cmd quoting; to confirm) | Open | 2026-12-04 | | | |
| 161 | Medium | Installer | A `--dir` install uninstalls the wrong folder; uninstall deletes user files in the folder | Open | 2026-12-04 | | | |
| 162 | Medium | Security | The installer runs a planted `powershell`, `reg` or `cmd` from its own folder (Windows) | Open | 2026-12-04 | | | |
| 163 | Medium | Startup | Command-line options print nothing in a Windows console; `--batch` errors are lost | Open | 2026-12-04 | | | |
| 164 | Medium | Startup | macOS Finder opens probably start AudioCraft with no file (to confirm) | Open | 2026-12-04 | | | |
| 165 | Medium | Security | CI runs unpinned actions and toolchain while holding write tokens | Open | 2026-12-04 | | | |
| 166 | Medium | Build | The Windows installer script can pack an old AudioCraft (ignores `CARGO_TARGET_DIR`) | Open | 2026-12-04 | | | |
| 167 | Low | Installer | An unreadable payload file is packed as an empty file | Open | 2026-12-04 | | | |
| 168 | Medium | Licensing | Packages ship without third-party licence notices (Apache NOTICE, ISC, crate licences) | Open | 2026-12-04 | | | |
| 169 | Low | Build | The Linux cross build fails on a clean machine (reads alsa-sys from the cargo registry) | Open | 2026-12-04 | | | |
| 170 | Low | Tests | Tests that time things or wait fixed budgets fail at random on a busy machine | Open | 2026-12-04 | | | |
| 171 | Low | Tests | A test empties PATH while workers run and restores it without a guard | Open | 2026-12-04 | | | |
| 172 | Low | Tests | Tests share fixed temporary folders between runs and never clean up | Open | 2026-12-04 | | | |
| 173 | Low | Tests | Some tests cannot fail on the systems CI runs (return early, or check nothing) | Open | 2026-12-04 | | | |
| 174 | Low | Tests | A test reaches out to the network on Windows (UNC name lookup, SMB) | Open | 2026-12-04 | | | |
| 175 | Low | CI | A clippy run that cannot build reports "0 lint findings" | Open | 2026-12-04 | | | |
| 176 | Low | Startup | `--probe-plugin` skips the plug-in shutdown and, with no name, runs any plug-in | Open | 2026-12-04 | | | |
| 177 | Low | Startup | Command-line mistakes are never reported (unknown options become files, exit 0) | Open | 2026-12-04 | | | |
| 178 | Low | Tests | Most High items have no test; the FFmpeg search test depends on the unsafe search | Open | 2026-12-04 | | | |
| 179 | Medium | Licensing | The AppImage tools have no recorded source or hash, and the runtime's LGPL parts are not noted | Open | 2026-12-04 | | | |
| 180 | Low | Build | `build.rs` can keep a stale FFmpeg (wrong rerun name, size-only compare) | Open | 2026-12-04 | | | |
| 181 | Low | Tests | `AUDIOCRAFT_WRITE_GOLDEN` rewrites every golden file, so a regression becomes the reference | Open | 2026-12-04 | | | |

### 1. Recording grows a `Vec` inside the audio input callback (High)

`src/engine.rs:1305` and `:1355`: every input sample is `ch.push(f)` onto `s.rec`, which starts
empty (`:1184`, `:1539`). Each time a channel's `Vec` fills up it doubles: the whole recording is
copied to a new block of memory, inside the real-time input callback, while holding the shared
engine lock that the output callback also needs. After 10 minutes of stereo at 48 kHz a channel
holds about 115 MB, so a single doubling copies that much in the middle of an audio callback.
The input overruns (samples are lost from the take) and playback drops out.

**Fix:** never allocate in the callback. Either reserve ahead (`reserve` for, say, 10 minutes at
`start_recording`, and grow from the UI thread when 80 % full), or better, store the take in
fixed-size chunks (`Vec<Box<[f32; 65536]>>`) handed in from a pool, or send the samples through
a lock-free ring buffer to a writer thread that appends them (and can stream them to disk, which
also protects long takes from a crash). Test: record 30 minutes in a test with a simulated
callback and assert no callback took longer than its buffer.

### 2. The audio callbacks wait on the interface's lock (Medium)

`src/engine.rs:1002` (`build_out`), `:967` (`build_extra_out`) and the input callbacks take
`shared.lock()`, the same `Mutex<Shared>` the interface locks in about 135 places. While the UI
thread holds it (the comment at `:1006` names one case: flushing effect tails after Stop), the
audio thread waits, and the sound card gets nothing. `stop_recording` (`:1401`) runs `even_out`
(padding every channel) under the lock too.

**Fix:** in the output callback use `try_lock()` and, when it fails, play the previous block's
tail faded to silence (and count an under-run for the status bar). Move slow work out of the lock:
build new state on the UI thread and swap it in with a short lock or a message (`rtrb` /
`crossbeam` channel the callback drains). For `stop_recording`, `mem::take` the take under the
lock and run `even_out` after dropping it.

### 3. Speech on Windows: curly quotes break out of the PowerShell string (Medium)

`src/speech.rs:17`: `ps_quote` doubles `'`, but PowerShell also treats `‘ ’ ‚ ‛` (U+2018 to
U+201B) as single quotes. Text such as `don’t` (the curly apostrophe phones and word processors
type) ends the string early: the speech fails with a script error, and text written for it can
run PowerShell commands. The same function quotes the voice name and the output path.

**Fix:** in `ps_quote`, double each of `'`, `\u{2018}`, `\u{2019}`, `\u{201A}`, `\u{201B}`.
Better still, keep user text out of the script: pass it in an environment variable
(`$env:AC_TEXT`) or a temporary UTF-8 file, and start PowerShell with `-EncodedCommand` (base64 of
the UTF-16LE script) so no command-line quoting is involved. Add `don’t` and `‘a’` to the test at
`:320`.

### 4. CI never ran the tests, and 4 fail on Linux (Medium)

The workflows built the packages but never ran `cargo test`. The Review workflow now has a `tests`
job (`cargo test --offline --locked -- --test-threads=1`, as AGENTS.md asks). Its first run:
487 passed, 4 failed, all because they assume Windows path rules:

- `assoc::tests::the_open_commands_name_the_running_program` (`src/assoc.rs:261`): expects
  `audiocraft.exe`; on Linux the program is `audiocraft`. The module is Windows-only.
  **Fix:** `#[cfg(windows)]` on the test (and on the module's code, see item 12).
- `tests_rules::p2_canonicalize_failing_falls_back_to_the_files_identity` (`src/tests_rules.rs:107`):
  expects `Song.WAV` and `Song.wav` to be one file. On Linux they are two, and `same_path` stops
  at the text (step 2 of `same_file_with`, `src/library.rs:443`). This is right for Linux (`normal_parts`
  folds case only on Windows and macOS). **Fix:** limit the case part of the test to Windows and
  macOS (`if cfg!(any(windows, target_os = "macos"))`).
- `tests_rules::p2_copies_with_the_same_size_and_times_are_two_files` (`:139`) and
  `p2_finds_the_open_file_by_identity` (`:154`): look up `a/x/../take.wav` where `x` does not
  exist. Windows removes `x/..` from the text; Linux and macOS walk the real folders and fail.
  **Fix:** create the `x` folder in the test, or limit that line to Windows.

The tests job skips these four (`--skip` in `.github/workflows/review.yml`) so the check stays
green; remove the skips with the fixes. Tick this when they are fixed.

### 5. Effects rack dry/wet copies the block on the audio thread (Low)

`src/engine.rs:431`: with Mix below 100 %, `Some(self.tmp.clone())` allocates new `Vec`s every
audio block.

**Fix:** keep a `dry: Vec<Vec<f32>>` in `Shared`, `resize` it once per block (no allocation once
it is big enough) and `copy_from_slice` into it.

### 6. MCP: request line and headers read without a size bound (Low)

`src/mcp.rs:262` and `:272`: `read_line` reads until a newline however long the line is;
`MAX_HEAD` is checked only after the line is in memory. A local program can send one endless line
and the app's memory grows until it runs out. (AbleCraft's copy of this code already bounds it.)

**Fix:** read through `reader.by_ref().take((MAX_HEAD - head) as u64 + 1)`, as
`ablecraft/src/mcp_live.rs:321` does, and answer 431 when the bound is reached.

### 7. MCP: connection limit checked, then counted (Low)

`src/mcp.rs:178`: `active.load(...) >= MAX_CONNECTIONS` and the later `fetch_add` are two steps,
and a connection thread that panics never runs `fetch_sub`, so the count can drift.

**Fix:** a guard type that does `fetch_add` with a compare-and-swap loop (refusing above the
limit) and `fetch_sub` in `Drop`, like AbleCraft's connection slot (`mcp_live.rs:199`).

### 8. Recent files and workspaces are not written atomically (Low)

`src/app.rs:5484` (Open Recent list) and `src/workspace.rs:675` (workspaces) use `fs::write`. A
crash or power cut during the write leaves a cut-off JSON file, and the list or the layouts are
lost at the next start. Preferences already use `audio::write_atomic` (`src/prefs.rs:653`).

**Fix:** use `crate::audio::write_atomic` in both places.

### 9. Access tokens do not come from the system's random source (Low)

`src/mcp.rs:422` (`new_token`, also used by `instance.rs` and for session ids) builds tokens from
`RandomState` hashes of the time and the process id. `RandomState`'s keys are random, so this is
hard to guess in practice, but it is not a cryptographic generator and it is not documented as
one.

**Fix:** `getrandom::fill(&mut [0u8; 32])` and hex-encode it (`getrandom` is already in
`vendor/crates`).

### 10. Speech on Linux and macOS: text starting with `-` is read as an option (Low)

`src/speech.rs:163`: `cmd.args(flags).arg(out).arg(text)`. Text such as `-w /some/file` or
`--help` is taken by the speech program as an option.

**Fix:** put `"--"` before the text (`.arg("--").arg(text)`), or pass the text on stdin
(`espeak-ng --stdin`, `say -f -`).

### 11. Paths with non-UTF-8 names change when saved (Low)

`src/app.rs:5482` saves the recent list with `to_string_lossy()`, and `src/sysui.rs:50` and
`:60` pass `display()` strings to the system opener. On Linux a file name that is not valid UTF-8
comes back with `�` and no longer opens.

**Fix:** pass `p.as_os_str()` to `Command::arg`. For the JSON list, store such paths as bytes
(`std::os::unix::ffi::OsStrExt::as_bytes`, base64) or skip them, and keep `to_string_lossy` only
for display.

### 12. Clippy findings (Low)

The Review workflow's clippy run finds about 430 lints in the project's own code. Most are style
(`collapsible_if` 201, `borrow_deref_ref` 86). Worth a look:

- `clippy::neg_cmp_op_on_partial_ord` (8, e.g. `src/engine.rs:586`): `!(a < b)` is true when a
  value is NaN. Check each one means that; write `a.partial_cmp(&b) != Some(Less)` or test
  `is_nan()` explicitly.
- `dead_code` (8, `src/assoc.rs`): Windows-only code compiled on Linux. Put it under
  `#[cfg(windows)]` so the other builds don't carry it.
- `clippy::approx_constant` at `src/tests.rs:950`: clippy treats it as an error. Use
  `std::f32::consts::FRAC_1_SQRT_2` instead of the typed-out value.
- `clippy::drop_non_drop` at `src/plugdock.rs:369`: a false alarm. `drop(embed)` matters on
  Windows, where `embed` is the editor's container; on Linux it has nothing to drop. Add
  `#[allow(clippy::drop_non_drop)]` with that comment.
- `clippy::manual_clamp` (2), `clippy::int_plus_one`, `clippy::excessive_precision`: small, check
  each.

The full list with locations is in the issue "Automated review: fix list (main)".
`cargo clippy --fix --allow-dirty` applies the mechanical ones; run the tests after.

### 13. Dependencies: one advisory to fix, some to watch (Low)

From cargo audit (the issue "Automated review: fix list (main)" keeps this current):

- **`url` 2.5.8, RUSTSEC-2026-0592:** a stack overflow in `Url::origin()` on nested `blob:` URLs.
  It comes in through `eframe` -> `egui-winit` -> `webbrowser` (opening links), so AudioCraft
  only meets it with URLs it opens itself. **Fix:** `cargo update -p url --precise 2.5.9`, then
  re-vendor (`cargo vendor` into `vendor/crates`, as the vendoring notes describe) and build with
  `--offline --locked`.
- **`pin-project-lite` 0.2.17 is yanked:** `cargo update -p pin-project-lite` with the same re-vendor.
- **Unmaintained** (`chrono`, `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`): all come
  in through other libraries. Nothing to do now; replace them if their parent crates do.

### 14. Opening a WAV reads the whole file again on the UI thread (Medium)

`src/app.rs:2057`: when a decoded WAV arrives, `tick_imports` (UI thread) calls
`audio::read_wav_meta` (`src/audio.rs:884`), which does `std::fs::read(path)`: the whole file,
just to find the LIST/INFO chunk. A 2 GB WAV freezes the window for seconds and needs 2 GB more
memory at once; that read bypasses `ensure_room`, so on a machine low on memory the program can
be killed instead of reporting it (the never-crash rule).

**Fix:** walk the chunk headers with `File` + `seek` (read 8 bytes, skip `len + pad`), reading only
the LIST body, and do it on the import worker next to the decode, sending the map with the audio.
`has_bext` (first 4 KB) can move there too. Test: a WAV with a large `data` chunk and INFO after
it gives the fields, and the reader never reads more than the header bytes (count the reads).

### 15. Every MP3/AAC export uses the same temporary WAV (Medium)

`src/audio.rs:968`: the FFmpeg input is `temp_dir()/audiocraft-export-<pid>.wav`, the same name
for every export of the process. A background export to MP3 (`src/export.rs:521`/`:535`) and a
foreground Save As MP3 (`src/app.rs:2514`, used while `export_job` is busy) overlap: the second
overwrites the file the first FFmpeg is reading, then deletes it. The first export fails or
encodes the wrong audio.

**Fix:** a unique name per call (pid plus an `AtomicU64` counter, or a file created with
`create_new`), removed on every path. The `.partial.<ext>` output next to the target should also
not take over an existing file of that name. Test: two saves on two threads at once, each output
decodes to its own audio.

### 16. AIFF files over 4 GB are written with wrong sizes (Low)

`src/audio.rs:746-758`: `data_len`, the FORM size, the SSND size and the frame count are cast to
`u32` unchecked. Past 4 GB they wrap and the file is broken, with no message. `wav_bytes` checks
the same limit (`:629`) and says to save as float or split.

**Fix:** the same check, returning an error (make `aiff_bytes` return `Result`). Test with a
`AudioData` whose computed size passes `u32::MAX` (check the size arithmetic, not a real 4 GB
write).

### 17. iXML metadata breaks a float WAV over 4 GB (Low)

`src/audio.rs:866`: `add_ixml` checks only `wav.len() < 12`, then writes `(len - 8) as u32` into
bytes 4..8. A float WAV over 4 GB is written as RF64 (craft-audio), where those bytes must stay
`0xFFFFFFFF` and the sizes live in the `ds64` chunk; the file is damaged. `add_bext` and `add_info`
check for `RIFF` first and skip RF64.

**Fix:** the same `RIFF` check (or update `ds64` for RF64). Test: `add_ixml` on bytes that start
with `RF64` leaves bytes 4..8 alone.

### 18. Monitored input piles up with no output stream (Low)

`src/engine.rs:1364`: the input callback pushes every monitored frame onto `mon_ring`; only the
output callback trims it (`mix_monitors`, `:632`). With the output device failed or closed while
a track's input is monitored, the ring grows for as long as the input runs.

**Fix:** trim in the input callback too (drop the oldest frames past the same cap). Test: push
frames through the input path with no `render` call; the ring stays under its cap.

### 19. The input callback allocates on every buffer (Low)

`src/engine.rs:1346`: `let mut per = vec![0.0f32; chans];` on each input callback. Same kind as
item 1 (smaller): use a fixed `[f32; MAX_CHANNELS]` as `build_extra_in` does (`:1298`). Fix it with
item 1.

### 20. A loop shorter than one sample would hang the audio thread (Low, hardening)

`src/engine.rs:476-485`: when looping, `to_end == 0` sets `pos = loop_start` and `continue`s. If
`end - loop_start` were under one sample (or `loop_start >= end`), the `while` would never end, in
the output callback. Today every caller keeps the range at least about 24 samples long
(`app.rs:3265`, `:3316`, `commands.rs:1698`), so it cannot happen yet.

**Fix:** after the reset, if `(end - loop_start) / dt < 1`, stop looping (or play silence) instead
of `continue`. Test: `render` with `looping`, `loop_start == end` returns.

### 21. `load` trusts the decoder's sample rate (Low, hardening)

`src/audio.rs:357`: the rate from `dec.info()` goes into `AudioData` unchecked. With 0, `resample`
computes `ratio = inf` and asks for `usize::MAX` samples, and other code divides by it. The native
decoders refuse 0 today (`craft-audio` `read/native.rs:537`), but `AudioData` also comes from other
paths (the FFmpeg pipe).

**Fix:** `if info.sample_rate == 0 { return Err(...) }` in `load`, and the same guard where audio
arrives from FFmpeg. Test with a hand-made WAV header of rate 0.

### 22. Effect automation rebuilds effects inside the audio callback (High)

`src/session.rs:2503-2517` (`track_signal`, run by the output callback through `render_mix`):
a track with an automated effect or Track EQ setting (`fx.<slot>.<param>`, `eq.<param>` lanes)
does, on every block:

- `let mut rack = t.rack.clone();`: the whole rack, including each plug-in's saved state blob
  (often hundreds of KB), copied about 375 times a second;
- `entry.1.update(&rack, rate)` whenever the automated value moved since the last block, which is
  every block of a ramp. `Chain::update` (`src/dsp.rs:4205-4218`) asks the processor to
  `update()`; the built-in effects don't have one (only `retune`), so it calls
  `s.effect.make(rate)` and builds a **complete new processor** (delay lines, reverb combs, FFT
  plans) in the callback, copies its settings over with `retune`, and drops it (freeing in the
  callback too);
- for a plug-in, `PluginProc::update` (`src/plugins.rs:469`) runs `set_param` (and `load_state`
  when the state differs) on the audio thread. Its own comment says "Live changes (UI thread)",
  and `Chain::new` says hosted plug-ins must be created there. VST3 in particular wants parameter
  changes from the audio thread to come through `process()`'s parameter queue, not the
  controller.

Under automation the callback allocates and frees large blocks continuously: dropouts that
grow with the rack, and threading rules broken for hosted plug-ins.

**Fix:** a non-allocating path for automation. Give `Processor` an `automate(path, value)` (default
false) that sets a value in place; implement it for the built-ins whose settings are
automatable (most are a few coefficients: recompute them, never reallocate buffers); for
`PluginProc`, queue the change and hand it to the plug-in inside `process()` (the host's
parameter queue). `track_signal` then calls `automate` per automated lane, no `rack.clone()`, no
`Chain::update`. Keep `Chain::update` for UI edits only (it runs under the engine lock from the
UI thread already). Test: a render with an automated delay time and reverb size makes no call
to `Effect::make` after the first block (a test counter in `make`), and its output matches the
current one within a tolerance.

### 23. Every chain update resets the dry delay of part-wet effects (Medium)

`src/dsp.rs:4164`: `Chain::update` starts with `self.dry_delay.clear()`. For a slot mixed below
100 % whose effect has latency, `process_inner` (`:4316-4328`) then rebuilds the dry line with
`lat` frames of silence. With item 22, that is every block of an automation ramp: the dry part
gets a gap of `lat` frames per block, heard as crackle, and the `VecDeque`s are reallocated in
the callback. A UI edit while playing causes one gap.

**Fix:** keep the held dry frames when a slot's processor and latency are unchanged (clear only
the slots that were rebuilt, or whose latency changed). Test: process a sine through a part-wet
latent effect, call `update` with an equal-latency change between blocks; the dry part has no
gap.

### 24. The multitrack render allocates on every block (Low)

`src/session.rs:1980-2035` and `:2082`: each `render_mix` call (every output callback in
Multitrack) builds `leads()` and `path_offsets()` vectors, `order`, `plain`, `slot_of`, `sigs`,
`chains`, `slots` and `work`, a `HashMap` of clip chains per track (removing them from
`cache.clips` and inserting them back), and clones each bus's input. Small, but allocator calls
in the callback can wait on a lock under memory pressure.

**Fix:** compute leads, offsets and the render order in `ChainCache::sync` (UI thread) and keep
them in the cache; keep the per-block vectors in the cache and `clear()` them; keep clip chains
per track (a `Vec` indexed like the tracks) instead of moving them through a `HashMap`; read the
bus input by reference. Same family as items 1, 5 and 19.

### 25. The delay-compensation read-ahead renders in one callback (Low)

`src/session.rs:1858-1872`: after a flush (every play start and seek), `preroll` renders the
whole read-ahead (`max_lead`, the sum of the latencies on the slowest path) in the first output
callback. With a linear-phase EQ or a look-ahead plug-in that can be tens of thousands of frames,
rendered in a callback that has a few milliseconds: playback starts with a dropout.

**Fix:** run the pre-roll on the UI thread when playback starts (the flush happens there
already), or spread it over the first blocks. Test: with a chain reporting 48 000 frames of
latency, the first `render` call renders no more than one block.

### 26. A planted `ffmpeg` is taken for the bundled one (High)

`src/ffmpeg.rs:65-84`: `bundled()` looks for `vendor/ffmpeg/bin/ffmpeg[.exe]` under the program's
folder **and the five folders above it**, under the **current working folder**, and under the
build machine's source folder (`CARGO_MANIFEST_DIR`, compiled in). `find()` prefers it to the
system copy, and the first use runs it: a video import, an MP3/AAC export, or opening
Preferences > Video (`usable`/`version` run `-version`). `video.rs` reaches it through `installed()` in
`detect_decoder` (`src/video.rs:293`). Items 63 and 65 are two more ways in.

- **Linux AppImage:** it runs from `/tmp/.mount_XXXX/usr/bin/`, so `/tmp/vendor/ffmpeg/bin/ffmpeg`
  is searched; any account on the machine can create it, and the Linux build has no real copy
  that would be found first. Another user's program runs as the person using AudioCraft.
- **Windows:** above `C:\Program Files\AudioCraft` the search reaches `C:\`, where standard accounts
  may create folders. An install without its own FFmpeg (every CI build before 0.23.1) runs
  `C:\vendor\ffmpeg\bin\ffmpeg.exe`.
- **Any system:** the working folder: AudioCraft started from a terminal, or a shortcut, in a
  folder unpacked from a download that carries `vendor/ffmpeg/bin/`.

**Fix:** release builds look only beside the program in the layout the packages use (the
program's folder; on macOS the bundle's `Resources`); the folders above it, the working folder
and `CARGO_MANIFEST_DIR` only under `cfg(debug_assertions)` for development. On Unix, also refuse a
file that is writable by others or not owned by the user or root. Test: with a planted copy in
the working folder and in a parent folder, `bundled()` returns neither in a release-style
search (make the search roots a parameter so the test can pass them).

### 27. Tokens in files other accounts can read (Linux, macOS) (Medium)

`src/instance.rs:116` writes `instance.json` (the hand-over port and token) and
`src/prefs.rs` saves `preferences.json` (which holds `mcp_token`) with `write_atomic`. On Unix
`craft-atomic` creates new files `0666` minus the umask, usually `0644`, in
`~/.config/AudioCraft` made with `create_dir_all` (`0755`). Wherever the home folder can be read
by others (macOS's default `0755`, several Linux distributions), another account reads the
tokens; `127.0.0.1` is shared by every account, so it can hand AudioCraft files to open or drive
it through MCP.

**Fix:** create the folder `0700` and these files `0600` (`craft-atomic`'s `WriteOptions` has a
private new-file policy), and tighten an existing file's mode on start. Test (Unix): after
`listen` and a prefs save, both files are `0600`. Item 9 (where the tokens come from) applies to
the hand-over token too: it is `mcp::new_token()`.

### 28. One slow connection holds the hand-over listener (Low)

`src/instance.rs:119-139`: the listener answers one connection at a time, and the 2-second
`set_read_timeout` limits each read, not the request: a local program that sends a byte every
1.9 s holds the loop for as long as the 256 KB cap allows (days). Meanwhile every file opened from
outside starts a second AudioCraft (the new start gives up after 6 s). A stale `instance.json`
naming a port another program now uses also makes every start wait up to 6 s.

**Fix:** a deadline for the whole request (check `Instant` between reads, or read on a
short-lived thread per connection), and a smaller cap (a path list fits in far less than
256 KB). Test: a client that trickles bytes is dropped after the deadline and the next
hand-over is answered.

### 29. Download a free decoder runs what it downloaded unchecked (Low)

`src/ffmpeg.rs:271-319`: the archive comes from a moving `latest` link over HTTPS, is unpacked,
and its `ffmpeg` is run at once (`usable`). Nothing checks it; BtbN publishes a
`checksums.sha256` beside its builds. A download into a folder that already holds an older build
also mixes the two (nothing is cleared first), and a failed download leaves its partial
archive. Reinstall while that `ffmpeg.exe` is running fails partway on Windows and leaves old and new
files mixed; and `exe_below` sorts folder names, so `ffmpeg-10...` loses to an older `ffmpeg-7...`.

**Fix:** fetch the release's checksum file and compare (BtbN), or pin dated builds with their
hashes as the Windows workflow now does; unpack into an empty staging folder and move it into
place only when it checks out; remove the archive on every path. Test with a local file URL:
a wrong hash installs nothing and leaves the previous build in place.

### 30. A confirmed batch runs more than the person saw (Medium)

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

### 31. "Navigate & play" may start recording, unasked (Medium)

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

### 32. Mixdown and export grow with no memory check (Medium)

`src/session.rs:2620-2662`: `MixRender` renders `(b - a) * rate` frames and appends each block to
its result with `extend_from_slice`; nothing checks the memory first (`audio::ensure_room` is
only used when opening files). A session whose last clip or keyframe sits far out (the UI's time
fields go to 1e7 s, about 115 days; MCP has no limit at all, item 33) makes Mixdown Session to New
File (`clip.mixdown_new`, also reachable over MCP), Export Multitrack Mixdown (`src/export.rs:468`)
or Bounce (`src/extras.rs:1072`, `src/filecmds.rs:1267`) grow until an allocation fails, and Rust
then ends the program: unsaved work is lost (AGENTS.md "Never crash").

**Fix:** `ensure_room(total * 2 * 4)` in `MixRender::new` (return `Result`), and `reserve_exact` the
result once it fits, so the check covers what is really used; the callers show the message.
Test: a mix with a clip at 1e7 s gives an error, not an allocation. (Area 4 checks the other
render paths.)

### 33. Times from assistants have no upper limit (Low)

`src/mcp.rs:2048`: `seconds()` accepts any finite value of 0 or more, used for the playhead, the
selection, clip starts, markers and keyframes. The UI's time fields stop at `TIME_MAX` (1e7 s,
`src/panels.rs:170`). A clip at `1e300` s makes the session that long (item 32), and time-to-frame
conversions saturate.

**Fix:** reject (or clamp to) `TIME_MAX` in `seconds()` and in `key_spec`, and use the same constant
in both places. Test: `set_playhead` with 1e300 is refused.

### 34. Effect settings from session files are not range-checked (Medium)

A session's effects are deserialized straight into `Effect` values: the native session's tracks
(`src/app.rs:4894`, `serde_json::from_value`) and a `.sesx` slot's `audiocraft` attribute
(`src/sesx.rs:252-254`). Nothing clamps their numbers to the ranges the UI allows. The values then
size buffers: `Effect::Delay`'s `time_ms` becomes `DelayFx.len` (`src/dsp.rs:3553`), and
`DelayFx::process` (`:4573-4574`), on the audio thread, does `vec![0.0; self.len]`. A damaged or
crafted session with a delay time of `1e15` ms aborts the program on the first block played. Other
effects with sizes (reverb, FFT-based effects, look-ahead) are worth checking the same way. A second way in: `.sesx`
`map_effect` leaves `predelay_ms` (`v * 200`), Delay `time_ms` (`v * 2000`) and Chorus `depth_ms`
unclamped (`src/sesx.rs:376-378`, `:418-419`, `:433-435`).

The part 5 review (2026-12-04) found more of the same: AnalogDelay and Echo size their lines from
`time_ms` and `spread_ms` (`src/fx2.rs:122-123`), allocated in `process` on the audio thread (`:160`);
ModDelay (Chorus, Flanger) computes `(base + depth + 4.0) as usize + 1` (`src/dsp.rs:4747`, `:4755`),
which overflows and panics in the dev build for a huge `depth_ms`; StudioReverb's `*d + self.taps[0].0`
(`src/fx2.rs:1029`) overflows for a huge `decay` (the tap reaches `usize::MAX` at `:968`); a Freeverb
`room` above about 1.07 makes `fb = 0.7 + room*0.28` (`src/dsp.rs:4654`) reach 1, so the reverb grows
until it is non-finite and the track goes silent. Caps: time and spread at most 2000 ms, depth at most
20 ms, room and decay 0..1. Automation is a third way in (item 120), DeHummer a fourth (item 122).

**Fix:** an `Effect::sanitized()` that clamps every numeric field to its range (`param_range` in
`src/dsp.rs` already knows them, `set_auto_param` uses it) and maps non-finite values to defaults;
call it wherever effects come from outside: the session loader, `.sesx`, presets, the clipboard.
Make `DelayFx` (and any processor that sizes a buffer from a setting) cap the size too. Test: a
session with `time_ms: 1e15` opens, plays a block, and the delay is at its maximum; for each effect
above with extreme values, `make(48000.0)` then `process` of a 512-frame block gives finite output and
allocates at most a few MB.

### 35. Opening a session contacts any server it names (Windows) (Medium)

`src/library.rs` `resolve` (called for every media file of a session, `src/sesx.rs:586` and the
native loader) runs `is_file()` on the session's paths: the absolute path, and the relative one
joined to the session's folder (`join("//host/share/x.wav")` gives that UNC path). On Windows,
touching `\\host\share` connects to that server and authenticates with the user's credentials
(NTLM). Opening a session someone sent, or downloaded, sends them to a server of the sender's
choosing, before anything is shown.

**Fix:** when a session's media path is on a network share (UNC, `\\?\UNC\`, or a `file:`-style
host) and the session did not come from that share, don't touch it while opening: mark those
files offline and offer "Look for this session's media on \\host?" (remembered per host). Test:
with a filesystem stand-in (make the existence check a parameter), resolving a session with a UNC
path makes no call for it.

### 36. Video export writes over the target in place (Medium)

`src/video.rs:949-1041` (`mux_audio_with`): FFmpeg writes straight to `out` (`-y`), and on a failure
or a cancel the code removes `out` (`:1041`). If the person chose to replace an existing file, a
failed or cancelled export leaves them with nothing. (A failed export leaves a partial `out`.) The guard against writing over the source
video (`src/extras.rs:1144`, `if out == src`) compares the path text, so the same file named with
other letter case (Windows), through a link or an 8.3 name passes, and FFmpeg overwrites the
video it is reading, then deletes it if that fails. `docs/PATHS-AND-RECENT.md` asks for disk
identity for anything that writes.

**Fix:** write to a `.partial.<ext>` beside `out` and rename over `out` only on success (as the
MP3/AAC export does, `src/audio.rs:971`); compare `out` and `src` by disk identity (the helper the
P-rules use). Test: a cancelled export over an existing file leaves the old file; an export to
the source under another letter case is refused.

### 37. A very tall video makes thumbnail frames gigabytes (Low)

`src/video.rs:504-511`: `scaled_size` keeps the video's aspect with no limit, and `read_frames`
(`:542`, `:549`) allocates `w * h * 4` bytes per frame. A video FFmpeg accepts at 2 x 60000 pixels
gives a 256-wide thumbnail about 7.7 million pixels tall: about 7.8 GB per frame, and the program
ends when the allocation fails.

**Fix:** cap the scaled height (for example at four times the width, and 4096), and refuse a size
whose frame would pass a few hundred MB. Test: `scaled_size` of a 2 x 60000 video stays within the
cap.

### 38. Some effects allocate on the audio thread every block (Low)

`src/fx2.rs:1709-1715` (`ClickRemover::process`): per channel and block, `self.hist[ci].clone()`
plus `extend_from_slice`, then `tmp[keep..].to_vec()`. `src/fx3.rs:600` (the FFT filter): a new
`Vec<Complex>` for every FFT frame. `src/craftfx.rs:209-215`: a `Vec` of channel slices per block
for more than two channels. Same family as items 1, 19 and 24: keep the buffers in the processor
and reuse them.

The part 5 review (2026-12-04) found more, and the earlier note that the other allocations happen only
once is wrong: Convolver (Convolution Reverb, and the FFT Filter through `Fir`) clones the whole
transform (`let spec = work.clone()`, `src/fx2.rs:1300`) and allocates two `bins` Vecs per channel in
`accumulate` (`:1267`) every block; Spectral (DeNoise, Adaptive NR, Hiss, DeReverb) allocates `y0`/`y1`
(`:1534-1535`) and `c.acc.drain().collect()` (`:1561`) every 512-sample hop; AutoPitch's `detect` →
`difference_fn` allocates `d`, `z`, `cross_spectrum` and `total` every hop (`src/fx3.rs:184-207`);
PhaseCorrection's `best_lag` builds two FFT plans and buffers every 4096 samples (`:673-683`); the
paired PhaseCurve path does the same as `:603` (`:521`). **Test:** run each processor for 10 s of
blocks under a counting `#[global_allocator]` and assert no allocations after the first block.

### 39. The Leveler graph panics for a negative maximum gain (Low)

`src/dsp.rs:2343`: the Leveler's response graph (UI thread) does
`(target - x).clamp(-*max_gain_db, *max_gain_db)`. The UI keeps `max_gain_db` positive, but a value
from a session file is not checked (item 34): a negative one makes `clamp`'s bounds cross and the
program panics when the effect's window draws. AGENTS.md: no `clamp` with bounds that can cross.
**Fix:** `audio::fit` (or `.abs()` the bound), plus item 34. Test: the graph function with
`max_gain_db = -6` returns.

### 40. A very low sample rate panics the spectral and pitch displays (Low)

`src/ui_wave.rs:1462-1463`: `pitch_min_hz.clamp(16.0, nyq * 0.5)` and `pitch_max_hz.clamp(40.0, nyq)`
cross for a file below 64 Hz / 80 Hz; `src/ui_wave.rs:180-182` (`zoomed`): `clamp(1.06f32.ln(), full)`
crosses when the Nyquist frequency is below the display's floor. The WAV reader refuses only a
rate of 0, and low-rate WAVs exist (sensor and scientific data). **Fix:** `audio::fit` at these
places (its doc already names this case). Test: open a 50 Hz WAV, show the pitch display and
zoom the frequency axis.

### 41. A clip offset or speed from a session file panics `sample_at` (High)

`src/session.rs:1731-1743`: `x as usize` saturates to `usize::MAX` once `t * rate` passes 2^64 (or
is infinite); `i + 1` then overflows (a panic in the dev profile, out-of-bounds `c[i]` in release).
The read time is `st = c.offset + rel * c.speed` (`track_signal`, `:2442`), and neither is checked
when it comes from a file: `.sesx` gives `offset: sin / r` (`src/sesx.rs:793`), native sessions
deserialize `speed` (`snapshot_with` only requires it finite and above 0). A zero-channel
`AudioData` also underflows `d.channels() - 1` (`:1732`). A `.sesx` with `sourceInPoint="1e300"`, or
a session with `"speed": 1e300`, then Play: the output callback panics and poisons the engine
lock; Mixdown or Export panics on the UI thread and unsaved work is lost.

**Fix:** in `sample_at`, return 0.0 when `!(x < c.len() as f64)` before the cast, and when `d.ch` is
empty; clamp clip offset and speed on load (item 34). **Test:** `sample_at(&d, 0, 1e300)`, `INFINITY`
and `4e14` return 0.0; a mix with a clip at offset 1e300 renders a block.

### 42. A lost audio device is never noticed or reopened (Medium)

`src/engine.rs:1062` (output), `:980` (extra output), `:1382` (input): the stream error callbacks only
`eprintln!`. `out_stream` stays `Some`, so `ensure_output` (`:851`) never reopens, and nothing reaches
`s.error`. Unplugging a USB interface while playing: the transport shows playing, nothing is
heard, no message. A recording through it stops getting samples and `stop_recording` returns a
short take with no warning. A changed system default device is never followed.

**Fix:** the error callbacks set a flag in `Shared` (`device_lost`); the UI thread drops and reopens
the stream (`restart_output` / the input) and shows the error; while recording, say the take was
cut. **Test:** with a stand-in, set the flag; `ensure_output` rebuilds the stream and sets `error`.

### 43. A device switch leaves effects at the old sample rate (Medium)

`src/prefs_ui.rs:1382` and `:1446` (device change) call `restart_output`; `start_output`
(`src/engine.rs:888`) overwrites `out_rate`, but only the startup path (`src/layout.rs:250-254`)
compares the rate and calls `reset_chains` and resets `mix_key`. The same for a later
`ensure_output` that succeeds after a failed start at the 48 kHz default. File rack, preview,
track, master and clip chains keep coefficients and delay lengths for the old rate: a 500 ms
delay heard at about 544 ms after switching from 48 to 44.1 kHz, filters about 9 % off,
pre-renders and delay compensation out of step until every rack is edited or the app restarts.

**Fix:** do the rate check in `Engine::start_output`: on a different rate, `reset_chains()` under the
lock and have the app re-sync the mix (`mix_key`). **Test:** a rack built at 48000, restart at
44100: the chain's rate (or a delay's length in frames) matches 44100.

### 44. Clip effect chains keep the old rate after a rate change (Low)

`src/session.rs:1889`: `ChainCache::sync` clears `chains` and `master` when the rate moves, not
`clips`; an existing clip entry whose rack is unchanged is kept (`Some(e) if e.0 == c.rack => {}`),
so `Chain::update`'s own rate check never runs. With item 43's path, clip delays, reverbs and EQs
play at the wrong rate.

**Fix:** `self.clips.clear()` in the rate-change branch (and size `path_delays` again). **Test:** sync a
mix with a clip Delay at 48000, then at 44100: the clip chain's rate is 44100.

### 45. Input monitoring at different input and output rates (Medium)

`src/engine.rs:1359` pushes input frames at the input rate into `mon_ring`; `mix_monitors`
(`:626-662`) takes one per output frame, with no resampling or drift correction. A USB mic at
44.1 kHz with the output at 48 kHz (a common Windows default): the singer hears themself about
1.5 semitones high with a gap every buffer (or chunks skipped the other way).

**Fix:** compare `rec_rate` and `out_rate`; resample the monitored frames (linear is enough) or adjust
the read step to hold the ring at a target fill; at least refuse monitoring and say why.
**Test:** feed the ring at 44100 frames/s, render at 48000: the sine's frequency is unchanged and no
block has a gap.

### 46. A Multitrack loop with latency plays past its end (Medium)

`src/engine.rs:481`: tracks are read `lead` frames ahead (`src/session.rs:2393`). Before the wrap the
latent chains have taken input up to `end + lead`; the wrap only sets `pos = loop_start`, so the next
`lead` frames out are the audio after the end and `loop_start..loop_start + lead` is never fed. The
scrub jump (`:359`) moves `pos` the same way without re-priming. Loop 0:00-0:04 with a linear-phase
EQ: every wrap plays a slice of what follows 0:04 and loses the downbeat.

**Fix:** wrap the read-ahead time (`t + lead` past `end` reads `loop_start + (t + lead - end)`); for a
scrub jump set `cache.primed = false`. **Test:** a 1000-frame-latency test processor and a click at
`loop_start`, looping 0.5 s: after the first wrap the click is at the loop start and nothing past
`end` is heard.

### 47. A part-wet rack with latency comb-filters (Medium)

`src/dsp.rs:5686` (`run_rack`) blends the undelayed dry copy with the chain's output, which comes
`chain.latency()` frames late; `process_inner` delays the dry part per slot (`:4314-4328`), the rack
Mix does not. The file rack (`src/engine.rs:429-447`, `rack_mix`) has the same mistake. A 512-frame
plug-in at rack Mix 50 %: dry and wet 10 ms apart, a comb at multiples of about 94 Hz.

**Fix:** hold the rack's dry copy back by `chain.latency()` frames (a ring kept with the rack, sized off
the audio thread). **Test:** an impulse through a latent rack at Mix 50 % gives one peak at the
latency, not two.

### 48. NaN and infinite samples reach the sound card (Medium)

`src/engine.rs:1050`: only `Chain::process` and `PluginProc::process` replace non-finite samples. A
file with no rack (`render`, `:392-464`), Multitrack tracks without effects, and `run_rack`'s output
gain after the clean (`src/dsp.rs:5684`; `out_db` from a file is unclamped) pass them on, and
`build_out` converts them unchanged. A damaged float WAV (load does not clean it) played on an F32
device: a full-scale blast, or the system output muted until the stream restarts.

**Fix:** in the output callback, replace non-finite values with 0 and add a hard safety clip (about
±4.0) before `from_sample`. **Test:** render a File source holding `INFINITY` and `NaN`: every output
sample is finite.

### 49. The audio callbacks wait on egui's lock (Medium)

`src/engine.rs:1058` (output, every buffer while playing) and `:1378-1380` (input, every buffer) call
`request_repaint`, which takes the context's write lock (`vendor/crates/egui/src/context.rs:2247`);
`Context::tessellate` holds it for the whole frame's tessellation (`:3510`). A busy Multitrack view
(several ms of tessellation) while recording or monitoring: the input callback waits each frame,
input overruns. Adds to item 2.

**Fix:** set an `AtomicBool` in the callback and wake the UI from a small helper thread or the UI's own
`request_repaint_after` while playing. **Test:** hold egui's write lock on one thread and time the
callback path on another: it does not wait.

### 50. Denormals in reverb and delay tails (Medium)

`src/dsp.rs:4597`: Freeverb's `Comb` (`store`, `buf`), the `Allpass` buffers and `DelayFx` feedback
lines (`:4580`) are never flushed of subnormals, and the output callback (`src/engine.rs:1000`)
does not set FTZ/DAZ (the vendored DSP crates flush their own state). On x86 subnormal maths is
10-100x slower: after a long reverb the DSP load jumps while nothing plays.

**Fix:** set FTZ/DAZ (MXCSR bits 15 and 6) at the start of each audio callback and restore it after,
or flush the feedback state in these processors. **Test:** Freeverb on an impulse then 30 s of
silence: no state value `is_subnormal`.

### 51. Automation looked up by linear scan per sample (Low)

`src/session.rs:2219`: `env_db` (`:216-236`) walks the envelope from its first key on every call;
`render_mix` calls it per frame for volume (`:2138`, `:2496`), pan (`gains`, `:1679`), Mute (`:2143`)
and the master envelope (`:2219`, inside the per-channel loop: twice per frame). Written automation
with tens of thousands of points on several tracks: late in the session the load passes 100 %.

**Fix:** binary search (`partition_point`) or a cursor kept across the block; the master gain once per
frame. **Test:** `env_db` on 100 000 points matches the linear version; a 1-second render with
50 000-point lanes stays in a time budget.

### 52. Dry delay keeps the old latency (Low)

`src/dsp.rs:4321`: a slot's dry delay queues are made once with `lat` zeros and reset only by
`update`/`flush`; a latency change made in the plug-in's own window goes through `adopt_slot`, so the
queues keep the old length: dry and wet drift apart until Stop.

**Fix:** store the latency each queue was made for; on a change pad or trim it (off the audio thread
if it needs memory). **Test:** a test processor going from 256 to 64 frames at mix 0.5: the dry
impulse lines up with the wet one after the change.

### 53. F64 inputs are chosen but cannot be opened (Low)

`src/engine.rs:1222`: `widest` and `at_rate` accept `SampleFormat::F64` (`:760`, `:778`) but
`open_input` (`:1217-1223`) and `open_extra_inputs` (`:1252-1258`) have no F64 arm: "unsupported input
format f64", although the default format would have worked.

**Fix:** add `build_in::<f64>` / `build_extra_in::<f64>`, or leave F64 out of `ours` for inputs.
**Test:** `widest` with an F64-only wider range, then the input format match handles it.

### 54. Metadata pushes a WAV over 4 GB unchecked (Low)

`src/audio.rs:629`: the 4 GB check leaves 64 bytes of slack, but `add_bext` (about 610 bytes,
`:705`), `add_info` (`:839`) and `add_ixml` (`:876`) are added after it and each writes
`(wav.len() - 8) as u32` unchecked: other programs read the file as empty or damaged, no error.
(Item 17 is the RF64 case of the same helpers.)

**Fix:** work out the metadata chunks first and check the total, or `u32::try_from` with an error in
the helpers. **Test:** the size arithmetic for `data_len = u32::MAX - 100` plus bext gives an error.

### 55. A huge length in a header reserves memory unchecked (macOS) (Medium)

`src/audio.rs:309`: `sysinfo::available_memory` returns `None` on macOS (`src/sysinfo.rs:245`), so
`ensure_room` always passes and `reserve_exact(frames)` reserves whatever the header claims. A
damaged AIFF with `numSampleFrames = 0xFFFFFFFF` and 64 channels asks for about 1 TB: capacity
overflow or an allocation abort. Elsewhere, a header that overstates the length keeps the oversized
capacity after `truncate`.

**Fix:** cap the reservation by what the file can hold (file size / frame bytes), or skip it when
memory is unknown; `shrink_to_fit` when the length is under half the capacity. Check whether
craft-audio caps `info.frames` already. **Test:** that AIFF loads or errors without reserving more
than the file can hold.

### 56. A damaged peak-cache file reserves memory before reading (Low)

`src/peakcache.rs:57`: for levels 1 and 2, `n` only has to be `<= frames + 1`, and
`Vec::with_capacity(n)` (8 bytes each) runs before any byte is read: a garbled cache of a 6-hour file
asks for about 8 GB.

**Fix:** check `n * 8 <= r.b.len() - r.at` and that each level's `n` is the previous one's
`div_ceil(16)` before allocating. **Test:** a cache claiming `n = frames` for level 1 with no data is
refused without a large allocation.

### 57. The Multitrack callback allocates `part` every block (Low)

`src/engine.rs:475`: `let mut part = vec![]` on every callback, grown by `render_mix` to 2 x `len`
(`src/session.rs:1957-1961`) and freed. Same family as item 24 (which lists `render_mix` only).

**Fix:** keep `part` in `Shared`, as `scratch` and `tmp` are. **Test:** a counting allocator shows no
allocation in `render` after the first block.

### 58. `par::map` drops a failed worker's results (Low)

`src/par.rs:68`: a worker that panics leaves its part empty and callers such as `resample`
(`src/audio.rs:236`) don't check the count: a channel up to 65 536 frames short, and code that
assumes equal channel lengths (`remap_channels` `copy_from_slice`, `wav_bytes`) panics later, far
from the cause. With one thread the panic goes straight to the caller instead.

**Fix:** return `Option`/`Result` from `map_min` when a join fails, and report it. **Test:** a `map`
whose `f` panics for one index returns an error, not a shorter `Vec`.

### 59. Extra-device notes repeat and vanish (Low)

`src/engine.rs:1240`: `open_extra_inputs` adds to `extra_note` without clearing it (each input reopen
adds the same warnings again), and `open_extra_outputs` (`:912`) clears the whole list, input notes
included, on every output restart.

**Fix:** separate output and input note lists, each cleared when its side reopens. **Test:** open the
input twice with a missing extra device: the note appears once.

### 60. `build_out` and a 0-channel config (hardening) (Low)

`src/engine.rs:1030`: `chans = config.channels` without `.max(1)` (unlike `build_extra_out`, `:962`,
and `build_in`, `:1331`): `data.chunks_mut(0)` panics on the audio thread for a driver reporting 0
channels.

**Fix:** `let chans = (config.channels as usize).max(1);`. **Test:** the frame-mapping loop, factored
out, with 0 channels.

### 61. `remap_channels` and empty audio (hardening) (Low)

`src/audio.rs:167`: with `d.channels() == 0` and `channels >= 2`, `ci % d.channels()` panics
(`AudioData::default()` has no channels; conforming an empty clipboard would reach it).

**Fix:** return `AudioData::new(d.rate, channels, 0)` when `d.ch` is empty. **Test:**
`remap_channels(&AudioData::default(), 2)` gives 2 empty channels.

### 62. `has_bext` reports a chunk that isn't there (Low)

`src/audio.rs:717`: it looks for the bytes `bext` anywhere in the first 4 KB (samples, INFO text)
instead of walking the chunk headers; a plain WAV is then saved back as BWF.

**Fix:** walk the RIFF chunk IDs inside the 4 KB. **Test:** a WAV whose INFO comment contains "bext"
and has no bext chunk gives false.

### 63. Guessed Unix folders let a planted decoder run on Windows (High)

`src/video.rs:275`: `decoder_folders` adds `/usr/bin`, `/usr/local/bin`, `/opt/ffmpeg/bin` and
`/opt/homebrew/bin` on every system; on Windows they become `C:\usr\bin` and so on, on the working
folder's drive, where standard accounts may create folders. `detect_decoder` (`:288`) searches them
two levels deep with `exe_below`, before the bundled and downloaded copies. With Preferences > Video
on Automatic, a video import runs `C:\opt\ffmpeg\bin\x\ffmpeg.exe` planted by another account,
and Detect saves it as the decoder for good.

**Fix:** add the Unix folders only under `cfg(unix)`; search `bundled()` and the downloaded builds
before guessed folders (as the Preferences label and `ffmpeg::find()` already do). **Test:** with the
OS as a parameter, `decoder_folders` for "windows" has no path starting with `/`; with a bundled
copy present, `detect_decoder` returns it first.

### 64. A finished download keeps overriding the decoder choice (Medium)

`src/prefs_ui.rs:1292`: `download_status` keeps "Installed ..." for good (nothing clears it,
`src/extras.rs:957`), so on every frame this branch sets `decoder_list = None` (a rescan of the
decoders folder three levels deep and every PATH folder, on the UI thread) and writes the downloaded
exe back into `p.video_decoder_exe`. Picking Automatic or another decoder snaps back, and OK saves
the downloaded one; a PATH with a network folder stalls each repaint.

**Fix:** apply the status once (a one-time flag, or clear `download_status` after applying it).
**Test:** with "Installed X" set and the Video page open, click Automatic and run two frames:
`video_decoder_exe` stays empty and the list is scanned at most once.

### 65. Relative PATH entries search the working folder (Medium)

`src/ffmpeg.rs:111`: `on_path` joins `exe_name()` to every PATH entry without checking it is
absolute; an empty entry (a trailing `;`, very common on Windows) gives the bare `ffmpeg.exe`, and
`find()` runs it through `usable()` (`:137`). With no bundled copy and no decoder chosen, AudioCraft
started from a folder holding a planted `ffmpeg.exe` runs it on an MP3 export or a video import:
item 26's working-folder case through another door.

**Fix:** skip entries where `!d.is_absolute()` in `system_dirs`. **Test:**
`system_dirs("windows", Some("C:\\a;;.;rel"))` returns only `C:\a`.

### 66. The hand-over trusts whoever answers on the port (Low)

`src/instance.rs:97`: after a crash `forget()` never runs and `instance.json` keeps a dead port. A
program of another local account listening there receives the token and the paths, answers "ok",
and the double-clicked files never open: the server never proves it is AudioCraft.

**Fix:** `listen()` writes a second, server-side secret and answers `ok <secret>`; `hand_over` accepts
only that, and checks the pid in the file is alive first. **Test:** a fake listener answering a plain
"ok" makes `hand_over` return false (info path as a parameter).

### 67. Unbounded read of the hand-over answer (Low)

`src/instance.rs:97`: `read_line` reads until a newline; the 6 s timeout limits each read, not the
total. A program on a stale port that streams bytes without a newline grows the new start's memory
until it aborts. The client-side twin of item 6.

**Fix:** read through `.take(16)` (the answer is "ok" or "no"). **Test:** a fake listener writing 1 MB
without a newline: `hand_over` returns false having read at most 16 bytes.

### 68. Hand-over changes non-UTF-8 names (Low)

`src/instance.rs:36`: `request_line` sends `to_string_lossy()`, so `take\xff.wav` arrives as
`take\u{FFFD}.wav`, which does not exist; the new start has already closed on "ok". Item 11 in a new
place.

**Fix:** in `hand_over`, start normally when any path's `to_str()` is `None`, or send raw bytes (base64
of `OsStrExt::as_bytes`). **Test (unix):** a request for `a\xff.wav` round-trips the same bytes, or
`hand_over` refuses it.

### 69. The decoder download has no time limit and no cancel (Medium)

`src/ffmpeg.rs:285`: curl runs without `--connect-timeout`, `--max-time` or `--speed-limit`/
`--speed-time`, and there is no Cancel; `decoder_download_start` returns early while a download is
running, so after Wi-Fi drops or a captive portal holds the connection, no download can start until
AudioCraft restarts. curl also follows redirects to any protocol, plain http included.

**Fix:** `--connect-timeout 20 --speed-limit 1024 --speed-time 60 --proto =https --proto-redir =https`,
and a Cancel that kills the child. **Test:** a local listener that accepts and never answers (URL as a
parameter): `download` returns an error within the limit.

### 70. Decoder probes can hang the window (Medium)

`src/ffmpeg.rs:99`: `version()` and `usable()` run the program with `-version` and wait with no limit,
on the UI thread for Test Selected (`src/prefs_ui.rs:1245`), Detect (`src/video.rs:311`) and
`src/app.rs:2279`. Browsing to the wrong `.exe` (a GUI tool, a wrapper waiting for input) and
clicking Test Selected hangs AudioCraft.

**Fix:** spawn, wait with a deadline (`try_wait` loop for about 5 s, then kill), and run the probes on
a worker. **Test:** `version()` of a helper that sleeps 60 s returns "does not run" in under 10 s.

### 71. `forget()` is not atomic (Low)

`src/instance.rs:153`: `fs::write` (not atomic), and the pid check and the write are separate
steps: a second AudioCraft writing its own record in between has it wiped to `{}`. Same rule as
item 8.

**Fix:** `write_atomic`, or `remove_file`, with the pid re-checked just before. **Test:** `forget()` on a
file whose pid is not ours leaves it unchanged.

### 72. The newest instance takes and then clears the hand-over record (Low)

`src/instance.rs:116`: every AudioCraft started without files overwrites `instance.json`; when the
newest quits, `forget()` writes `{}` and the older one still open stops receiving files. The window
opens before `listen()` runs (`src/app.rs:1124`), so a second double-click meanwhile starts a second
AudioCraft.

**Fix:** in `listen()`, don't write when `instance.json` names a live pid that answers on its port;
write it earlier in startup, or hold a lock file or named mutex while starting. **Test:** with a fake
live instance recorded, `listen()` leaves the file unchanged.

### 73. The 257th handed-over file vanishes (Low)

`src/instance.rs:53`: `parse_request` keeps the first `MAX_PATHS` and still answers "ok", so the new
start exits and the rest never open.

**Fix:** `hand_over` starts normally for more than `MAX_PATHS` files, or the listener answers "no".
**Test:** a request with 300 paths is refused.

### 74. A timed-out hand-over is opened anyway (Low)

`src/instance.rs:129`: the paths are sent to the window even when writing "ok" fails because the
client gave up. With a slow connection ahead (item 28), a start times out after 6 s, opens its own
window, and the listener later reads its queued request and opens the file in the first window
too.

**Fix:** `tx.send` only when `write_all(b"ok\n")` succeeded, and drop requests accepted more than
`ANSWER` ago. **Test:** a client that sends a valid line and closes at once: the listener sends
nothing.

### 75. The hand-over accept loop spins on errors (Low)

`src/instance.rs:120`: `let Ok(mut s) = conn else { continue };` retries at once; a lasting error such
as EMFILE (file-descriptor limit) runs one core at 100 %, competing with the audio thread.

**Fix:** sleep about 100 ms on an error (and stop after a long run of them). **Test:** the loop as a
function over an iterator of `Result`s: 1000 errors take at least the backoff time.

### 76. Decoders folder outside the user's own space (Low)

`src/ffmpeg.rs:142`: `install_root` accepts a relative `XDG_DATA_HOME`/`LOCALAPPDATA` (resolved
against the working folder; XDG says to ignore relative values) and, without `HOME`, falls back to
`temp_dir()`: `/tmp/AudioCraft/decoders`, shared by every account. Downloads are written and run
there, `installed()`/`detect_decoder` take any `ffmpeg` under it, and a planted `download.tar.xz`
symlink makes `curl -o` write over the victim's file.

**Fix:** ignore non-absolute values; without a private base, refuse to download and list nothing.
**Test:** with the environment as a parameter, a relative `XDG_DATA_HOME`, or no `HOME`/XDG, gives no
folder (or a private one), never under `temp_dir`.

### 77. No test reaches the real listener (Low)

`src/instance.rs:175`: the test writes its own accept loop, and `hand_over`/`listen` return early under
`cfg(test)`; the cap, timeout, "no" answer and channel send can break with the suite green, and the
fixes for items 28 and 66-75 have nothing to test against.

**Fix:** move the serving loop into a function taking a `TcpListener`, token, `Sender` and a repaint
callback; call it from `listen()` and the test. **Test:** a wrong token gets "no" and nothing sent; the
right one gets "ok" and the paths.

### 78. MCP does not restart after a settings change (Medium)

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

### 79. Edits held while dragging are held again and again (Medium)

`src/mcp.rs:875`: once the oldest held edit passes `HOLD_WHILE_DRAGGING`, `held` is drained into
`incoming`, but the loop below holds them again (`held` is empty, so the freshness check passes) with
a new `Instant::now()`. A 30 s drag holds the edit until the mouse comes up; past 75 s the HTTP side
answers 504, the edit still runs later, and an assistant that retries gets it applied twice.

**Fix:** send the edits released for timing out straight to `ready` (run the hold check over new
requests only). **Test:** with `primary_down` for more than 5 s, one `set_track` is answered (or
pending) after `HOLD_WHILE_DRAGGING` and `held` is empty.

### 80. Requests run after their client gave up (Medium)

`src/mcp.rs:868`: `serve` answers 504 after 75 s, but the `McpRequest` stays in the channel (or
`held`) and `mcp_service` runs it without checking its age. With the app's frames stalled (a long
load; possibly while minimised, unconfirmed), an assistant that sends `remove_track 2` twice after
two 504s gets tracks 2 and 3 deleted when the window comes back.

**Fix:** an `arrived: Instant` (or deadline) in `McpRequest`; refuse, without running, a request older
than the server's wait, held ones included. **Test:** an `McpRequest` stamped 80 s ago is not run and
the session is unchanged.

### 81. No-op assistant edits take over the person's undo step (Medium)

`src/mcp.rs:1253`: `session_push` (`src/app.rs:2733-2744`) names the current step when the session is
unchanged instead of adding one, and every MCP tool calls it even for a no-op: `set_track` (here),
`set_clip` (`:1383`), `set_routing` (`:1641`), `set_automation` (`:1712`), `set_curve` (`:1743`), and
`set_effect`/`remove_effect`/`move_effect` via `rack_set` (`:1500`, `:1516`, `:1546`). The person
moves a clip; the assistant mutes an already-muted track; History now says "Assistant: Track",
`get_changes` credits the assistant, and Ctrl+Z on it undoes the person's move.

**Fix:** compare `hist_state()` before and after in the tools; on no change add no step and answer
"nothing changed". **Test:** after a person's step, `set_track` with the current values leaves the
History label and length unchanged.

### 82. `set_routing` changes things and then refuses (Medium)

`src/mcp.rs:1609`: `io.output` (`:1609`) and `send.target`/`send.on` (`:1616-1617`) are written
before checks that can fail (`route_named` for `send_to`, `:1613`; `send_on` without a target, `:1623`);
those errors return without `touch()` or an undo step and the change stays.
`set_routing {track:1, output:"Bus A", send_to:"NoSuchBus"}` routes track 1 to Bus A and answers an
error; the change is later recorded as "Edit" by "you".

**Fix:** check every argument first, then apply them all (or restore a copy of the track on error).
**Test:** that call returns Err and track 1's output is still "Master".

### 83. `add_clip` skips the sample-rate question (Medium)

`src/mcp.rs:1297`: the tool calls `add_clip_at` directly; the UI goes through `place_file`
(`src/app.rs:5119-5145`), which shows the Sample Rate Mismatch dialog. A 44.1 kHz file in a 48 kHz
session plays about 8.8 % fast and sharp, the "keep it as it is" choice nobody made.

**Fix:** convert to the session's rate as the dialog's default does (as an undoable "Convert Sample
Rate" step), or refuse; say in the answer what was done. **Test:** adding a 44.1 kHz file to a 48 kHz
session through `mcp_call` gives a 48 kHz clip file (or a refusal).

### 84. `remove_track` leaves the selection on the wrong track (Medium)

`src/mcp.rs:1570`: `remove_track` only clamps `selected_track` to the new length. The person selects
track 3, the assistant removes track 0, and `selected_track` 3 is now the old track 4: Delete Track or
a rack change then acts on the wrong track.

**Fix:** `if i < s.selected_track { s.selected_track -= 1 }` before the clamp; check other index-keyed
views (an open Track EQ or rack on `RackTarget::Track(i)`). **Test:** select track 3, remove track 0
over MCP: `selected_track == 2` and the same track id.

### 85. Assistant edits without Undo (Medium)

`src/mcp.rs:1780`: effect changes on the open file's rack (`mcp_rack_set` passes no history for
`RackTarget::File`), `add_marker` in both editors (`:1410-1419`), and `run_command file.save` at Full,
whose Allow window (`:980`) also says "It can be undone with Ctrl+Z". Allowing
`remove_effect {track:"file", slot:0}`: Ctrl+Z does not bring it back; `file.save` overwrites the file
on disk.

**Fix:** record an undo step for these (or keep them out of the Edit level), and word the Allow window
per call ("This saves over the file on disk and cannot be undone"). **Test:** these edits each leave a
History step Ctrl+Z restores exactly; the window text for `file.save` promises no Undo.

### 86. More level-1 commands that open windows or write preferences (Low)

`src/mcp.rs:624`: all of `window.*` and `view.*` get level 1, so `window.plugin_manager` opens the
Plug-In Manager (`src/commands.rs:1566`, its Scan button scans plug-ins), `window.command_palette`
opens the palette, and `view.theme_toggle` / `view.spectral_log` rewrite `preferences.json`
(`src/commands.rs:1343`, `:1406`), with no question asked.

**Fix:** add them to item 31's exception list (plug-in manager and palette never; the preference
writers at level 2 or never). **Test:** `command_level` of the first two is `None`, of
`view.theme_toggle` not `Some(1)`.

### 87. Slow connections fill every MCP slot (Low)

`src/mcp.rs:254`: each connection has a 5 s timeout per read but no deadline for the request, and
at most 8 are served; more are dropped without an answer. Eight connections sending a byte every 4 s
keep every real request out. Separate from items 6 (size) and 7 (counting).

**Fix:** a deadline for the head and body (about 10 s) checked between reads, and a 503 for a
connection over the limit instead of a silent drop. **Test:** with 8 trickling connections, a 9th
`post` is answered within the deadline after they are cut off.

### 88. `clip` with a named track edits the wrong target (Low)

`src/mcp.rs:1756`: `mcp_rack` returns the Master or file rack without looking at `clip`, and
`env_target` (`:2247`) does the same for `set_automation`/`set_curve`:
`set_effect {track:"master", clip:0, ...}` changes the Master's first effect.

**Fix:** refuse `clip` with a string `track` ("clips belong to tracks: give a track index"). **Test:**
both calls return Err and leave the Master unchanged.

### 89. The stdio bridge drops failed batches (Low)

`src/mcp.rs:510`: `id` is read from a single object only (`None` for an array), so for a non-RPC
reply (401, 403, 413, 415, 503) or a connection error nothing is written and the client waits for
ever (for example a batch from a 2025-03-26 client after the token changed).

**Fix:** for an array, write one error per element with an id (as `refuse` does). **Test:** the bridge's
answer logic for a batch against a 401 gives an array with an error per id.

### 90. 401 and 413 sent before reading the body (Low)

`src/mcp.rs:311`: the comment at `:341` says answering before the body can reset the connection on
Windows. After "New token", a client with the old token sending a 3 KB POST sees "connection reset"
and the bridge reports "is AudioCraft running with MCP on?" instead of the token message.

**Fix:** read and discard up to `MAX_BODY` of a declared body before 401 or 413 (or shut down the write
side and drain briefly). **Test (Windows):** a large POST with a bad token reads back the 401 status
line.

### 91. Notifications reach the Allow window (Low)

`src/mcp.rs:943`: `mcp_one` returns `None` for messages without an id before calling the tool, yet
`mcp_waits_for_person` queues such an edit for Allow; Allow does nothing, and Deny or a timeout
answers it through `refuse` with `id: null`, which a notification must never get.

**Fix:** skip messages without an `id` in `mcp_waits_for_person` and `is_edit`; `refuse` returns `None`
for a single message without an id. **Test:** that message with confirmation on adds no pending entry
and is answered 202.

### 92. A partly unreadable session opens empty and saved (High)

`src/app.rs:4893`: `serde_json::from_value(v["tracks"]).unwrap_or_default()` drops every track if any
part of the list fails to parse (`Effect` has no fallback for an unknown variant, so a session from a
newer AudioCraft is enough); `markers`, `files`, `master`, `metronome` and `groups` are dropped the same
way, and `s.mark_saved()` (`:4910`) marks the empty session saved. Add a clip, Ctrl+S: the original
tracks are gone from disk.

**Fix:** if `tracks` or `files` fail to parse, return Err with serde's message (NotOpened, so Open Recent
keeps it); better, parse each track on its own and list the ones left out; never `mark_saved` a partial
load. **Test:** a session whose one track has an effect `{"FutureFx":{}}` gives Err and the file is
unchanged.

### 93. Huge ids in a session overflow `next_id` (Medium)

`src/app.rs:4907`: `s.next_id = maxid + 1` with the largest id from the file; the dev profile (the
everyday build) keeps overflow checks, so `u64::MAX` panics on the UI thread (and `u64::MAX - 1` at the
first `Session::id()`, `src/session.rs:860`).

**Fix:** reject ids above about 2^53 or give every track and clip a fresh id on load; `checked_add` /
`saturating_add` in `Session::id`. **Test:** a session with that id opens (or errors) without a panic,
and adding a track works.

### 94. Save As .sesx drops the Master rack and Track EQ (High)

`src/sesx.rs:1128`: `<masterTrack>` gets only its fader; `write_rack` is never called for
`s.master.rack`, and `eq_on`/`eq`/`eq_master` are never written. `compat::issues` (`src/compat.rs:32`)
lists none of these, so no warning is shown. Reopened, the mix sounds different.

**Fix:** write the master rack (an `<effectsRack>` under `<masterTrack>`, read back by `read_rack`) and
the Track EQ (a slot carrying the `audiocraft` JSON); failing that, name them in `compat::issues`.
**Test:** a round trip with a master reverb and a Track EQ keeps both, or `issues()` names both.

### 95. Native sessions save bare relative names (Medium)

`src/app.rs:5721`: `session_json` writes media beside the session as the bare name `rain.wav` (only
the .sesx writer adds `./`, `src/sesx.rs:1159`). On load, `bare_name_is_stand_in` treats a bare name as
an old stand-in whenever the saved absolute path is on another drive, so the copy on D: plays
`C:\proj\rain.wav`, and its edits save beside the copy.

**Fix:** the same `./` prefix in `session_json` (and `write_backup`), with the rule's test in
`src/tests_rules.rs` as docs/PATHS-AND-RECENT.md asks. **Test:** a project saved in C:/p, copied with its
media to D:/q, resolves D:/q/rain.wav.

### 96. Video duration from the header sizes allocations (Medium)

`src/video.rs:769`: the probed `Duration:` is used unchecked: `prepare_timeline_audio` resizes to
`duration * rate`, `stream_audio` reserves it (`:662`), `silent_track` makes `duration * 1000` samples
(`:1065`). A damaged or crafted container claiming 27777 hours aborts on allocation; `inf` panics.

**Fix:** pad only to `min(probe duration, decoded length + a few s)`, refuse non-finite or huge values,
`ensure_room` before padding. **Test:** `prepare_timeline_audio` with 1e9 s and a probe of
`99999999:00:00.00` return without allocating past the cap.

### 97. Video audio import doubles memory unchecked (Medium)

`src/video.rs:732`: `stream_audio_part` reads all of FFmpeg's f32 output into `bytes`, then builds the
channel `Vec`s beside it (2x at the peak), without `ensure_room`. A 3-hour 7.1 film on a 16 GB machine
aborts instead of reporting it.

**Fix:** deinterleave each read straight into the channels, `ensure_room(duration * rate * channels * 4)`
first, and stop with an error past it. **Test:** an over-budget fake reader returns an error; peak
memory stays near 1x.

### 98. Export bit rate ignored (Medium)

`src/export.rs:458`: `ExportOpts.kbps` (96-320, `src/dialogs.rs:901`) is only used for the size
estimate; `JobTarget::File` has no bit rate and `save_with_meta` hard-codes `-b:a 256k`
(`src/audio.rs:975-979`). A 96 kbps podcast export comes out 2.7x larger than shown.

**Fix:** carry `kbps` in `JobTarget::File` to `save_with_meta`. **Test:** a 128 kbps export reads back at
128 kb/s.

### 99. Export drops text after a dot (Medium)

`src/export.rs:60`: `ExportOpts::path()` runs `file_stem()` on the typed name, after `open_export`
already stripped the extension (`:365`): "Mix 1.5" becomes "Mix 1.wav", "take.2.wav" is exported as
"take.wav", a mixdown of "Song v1.2" as "Song v1.wav", replacing an unrelated file (the warning line is
easy to miss).

**Fix:** strip only a known audio extension (`AUDIO_EXTS`). **Test:** `path()` for "take.2", "Mix 1.5" and
"song.wav" gives "take.2.wav", "Mix 1.5.wav", "song.wav".

### 100. Bounce renders through the Master and mutes the bus (Medium)

`src/filecmds.rs:1244`: the bounce renders a copy with only the selected track unmuted, keeping the
Master rack, fader, automation and metronome (applied again when the new track plays), and muting the
bus the track feeds (`render_mix` skips a muted bus, `src/session.rs:2111`): a guitar routed to Bus 1
bounces as zeros.

**Fix:** build the copy as `prerender_copy` does: clear the master rack and envelope, `master_db = 0`,
metronome off, the track's output "Master" with sends off. **Test:** a bus-routed track bounces non-silent;
with a +6 dB Master, the bounce peak equals the track's own.

### 101. Metronome baked into exports (Medium)

`src/export.rs:467`: `mix_job_source` uses `snapshot()`, which adds `Click` when the metronome is on
(`src/session.rs:1313`), and `render_mix` mixes it in (`:2195`); the pre-render path turns it off
(`src/app.rs:3734`). A delivered mixdown has a click on every beat.

**Fix:** `metronome = None` for exports, mixdowns and bounces (or say it in the dialog). **Test:** with the
metronome on, an export of a silent session is all zeros.

### 102. Import worker panics are never reported (Low)

`src/imports.rs:99`: the thread runs `work()` then sends; if `audio::load` or `peaks_for` panics, nothing
is sent, the file stays empty in Files and placements wait for ever. Relink handles it
(`Disconnected`), imports don't.

**Fix:** `catch_unwind` around `work()` and send an error. **Test:** `start_with` a panicking closure gives
an Err event and the queue empties.

### 103. Parallel imports each pass `ensure_room` (Medium)

`src/imports.rs:99`: every import starts its own thread (a dropped folder expands to up to 2000
files, `src/app.rs:1868`), and each checks `ensure_room` against the same free memory, then all
allocate: 300 one-hour WAVs abort AudioCraft.

**Fix:** a bounded worker pool, or a shared reserved-bytes counter that `ensure_room` subtracts.
**Test:** 50 imports with a loader that records concurrency: at most N at once.

### 104. Native sessions: rate, bits and heights unchecked (Medium)

`src/app.rs:4828`: `rate` accepts 0 or 4e9 (truncated by `as u32`), `bits` is `as u16` unchecked
(`:4849`), heights unclamped (sesx limits all three). Rate 0 writes a broken mixdown at 0 Hz; 4e9 sizes
render and effect buffers 83 000x too big and aborts.

**Fix:** the `.sesx` limits (`1000..=768_000`, bits 8/16/24/32, heights clamped), or refuse. **Test:** rate
0 and rate 4000000000 open at 48 kHz or give an error.

### 105. Session open decodes on the UI thread (Medium)

`src/app.rs:4873` (`try_load_session`) and `:4683` (`load_sesx`) call `audio::load` one file after
another on the UI thread; single files go through the `ImportQueue`, and Relink must never decode on
the main thread (rule P5). 20 one-hour takes, or media on a slow share: minutes of "Not responding".

**Fix:** placeholders for every path and `imports.start` for each, placing clips as they arrive (the
`file_id`s are already stable). **Test:** loading a session whose loader blocks returns at once with the
file pending.

### 106. Export overwrites the open source file (High)

`src/export.rs:425`: no disk-identity check, only `path.exists()` shows a line. The default name is the
file's stem in its own folder, so exporting master.wav (24-bit 96 kHz) at 16-bit 44.1 kHz replaces
master.wav on disk while the editor shows it saved. docs/PATHS-AND-RECENT.md P2 says identity decides
what may be written over.

**Fix:** in `export_commit`, check `self.files` with `library::same_file` against `o.path()`; refuse or ask
(ConfirmReplace), and mark that file changed on disk. **Test:** exporting file 1 to its own path is
refused; another existing path still asks.

### 107. Save Selection As over the open file (High)

`src/filecmds.rs:1025`: the chosen path goes to `audio::save_wav` with no `same_file` check. Confirming
the open file's own name writes only the selection to disk; the file keeps `saved_pos`, closes without
a prompt, and the hour-long recording is gone.

**Fix:** check `self.files` with `library::same_file` first; refuse, or mark that file changed on disk and
dirty. **Test:** Save Selection As to the current file's path is refused, or leaves it dirty.

### 108. Settings import is overwritten; settings export carries secrets (Medium)

`src/export.rs:248`: `import_settings` writes the files while AudioCraft runs, but any panel move calls
`ws.persist()` (`src/dock.rs:852`, `:944`) and every open calls `save_recent`, so the old state is written
back first; it also overwrites `instance.json`. `export_settings` copies every `.json`, including
`preferences.json` (`mcp_token`) and `instance.json`, into a file meant for another computer.

**Fix:** load the imported state into the running app (or restart); skip `instance.json` both ways; blank
the tokens on export. **Test:** after `import_settings`, `persist()` keeps the imported layout; the bundle
has no `mcp_token` and no `instance.json`.

### 109. Fades and hidden ranges are quadratic (Low)

`src/session.rs:1405` (`effective_fades`) and `:1550` (`hidden_ranges`) compare every clip pair on a
track, on every `snapshot_with` (each edit) and in `.sesx` export and `compat::convert`. 50 000 short
clips (or a crafted .sesx): seconds per nudge.

**Fix:** sort by start and compare each clip only with those starting before its end. **Test:** 20 000
clips snapshot in under 100 ms and match the current fades on a small case.

### 110. Session files have no size limit (Low)

`src/sesx.rs:544`, `src/app.rs:4659` and `:4820` read the whole file; `session_text` copies it and the
XML tree is a third copy, on the UI thread. An `.xml` mentioning `<sesx` in its first 256 KB counts as
a session, so a 6 GB XML is read in full.

**Fix:** refuse session files above a limit (about 256 MB) by `metadata().len()` first. **Test:** a 300 MB
`.sesx` is refused unread.

### 111. A bad workspace entry wipes every workspace (Medium)

`src/workspace.rs:662`: `from_str::<Workspaces>(...).ok().unwrap_or_default()` falls back to the
defaults when any `PanelId` is unknown (a newer AudioCraft, an imported settings file), and the next
`persist()` writes the defaults over the person's workspaces.

**Fix:** on a parse failure keep a copy (`workspaces.json.bad`) and don't persist over it; or parse
leniently (`#[serde(other)]` on `PanelId`) and drop unknown tabs. **Test:** a workspace with an unknown
panel survives load and persist, minus that panel.

### 112. Relink to an already-open file (Low)

`src/relink.rs:268`: `relink_file` checks only that the file is offline or clean, not
`file_at(path)`/`same_file` against other open files. Two Files entries then claim one disk file, and
saving one writes over what the other believes is on disk.

**Fix:** if another open file is the same file (P2), point the clips at its id (or refuse). **Test:**
relinking an offline file to a path open as file B leaves one entry, and the clips use B.

### 113. `append` and zero-channel audio (hardening) (Low)

`src/filecmds.rs:420`: `conform` returns 0-channel audio unchanged (`:390`), then `append` indexes
`b.ch[ci.min(b.channels() - 1)]`: `0 - 1` overflows. Same kind as item 61.

**Fix:** return `a.clone()` when `b.channels() == 0`. **Test:** `append(&stereo, &AudioData::new(48000, 0,
0))` returns `stereo`.

### 114. Export never writes markers (Low)

`src/export.rs:453`: only `f.meta` (INFO/iXML) is passed and `save_with_meta` has no cue writer; a
mixdown passes no metadata at all. An audiobook's chapter markers are lost.

**Fix:** write markers as `cue `/`LIST adtl` for WAV (session markers for a mixdown), or rename the box
"Include metadata". **Test:** a file with two markers exported with the box ticked reads back two cue
points.

### 115. Close prompts skip sessions without clips (Low)

`src/filecmds.rs:815`: Close All / Close Session tests `s.dirty`, other close paths `s.unsaved()`
(`src/dock.rs:2593`), and no path asks about a session without clips: a mixing template (tracks,
effects, a bus) closes without a prompt.

**Fix:** `self.item_unsaved(CloseItem::Session)` here, and count track or effect changes as worth asking
even with no clips. **Test:** a new session with a bus and an effect asks before Close All.

### 116. Cancel shown where it cannot work (Low)

`src/export.rs:518`: the `Save` and `Editor` job branches never read the cancel flag; clicking Cancel
during a long save leaves the window up until the write ends.

**Fix:** hide or disable Cancel for those stages, or check the flag before writing. **Test:** a Save job's
view offers no cancel.

### 117. A replaced session's files stay open (Medium)

Reported by the user on 2026-12-03; the cause was found by reading the code (the part 4 review did not
report it). When a session replaces another, `try_load_session` (`src/app.rs:4914`), `load_sesx`
(`:4718`), New Session (`src/dialogs.rs:2476`, `:2487`) and Insert into New Multitrack Session
(`src/app.rs:5078`) set `self.session` and never close the old session's media; only Close Session and
Its Media (`CloseAfter::SessionAndMedia`, `src/filecmds.rs:850`) does. The Files panel collects the
files of every session opened in a run.

**Fix:** after the new session is in place, close the old session's media as Close Session and Its
Media does, keeping files the new session uses (the loader reuses open files), files with unsaved edits,
and a file being inserted into the new session. A change doing this (with its test, a 0.23.2 version and
changelog entry) is kept in `git stash` ("session media fix"), not applied: it was written before it was
asked for. **Test:** open session A (a.wav, shared.wav, an edited file), then B (b.wav, shared.wav):
Files holds b.wav, shared.wav once, and the edited file; a new session from c.wav then holds c.wav and
the edited file.

### 118. A plug-in editor saves its state into another slot (High)

`src/plugdock.rs:356`: open plug-in editors are tracked only by slot number, and nothing updates them
when the rack changes: reorder, remove, cut, paste, a preset, a replaced effect (`src/rack.rs:1338`,
`:1345-1350`, `:374-386`, `:406-411`, `:1124-1128`, `:508-509`). When the editor closes, or
`plug_reattach` reopens it (`src/plugdock.rs:259-268`), `plug_close` writes plug-in A's state (and,
through `adopt_state`, the polled edits) into whatever `Effect::Plugin` now holds that number. Rack
[VST A, VST B] with A's editor open; remove A: slot 0 is now B, the editor is reattached, and A's state
blob is stored in B. After save and reopen B loads A's state: wrong settings, or a crash inside B.

**Fix:** give each slot a stable id (or plug-in id plus instance) and look editors up by it; close or
move editors when slots are removed, reordered or replaced; in `plug_close` write state only if the
slot's plug-in id matches the editor's. **Test:** two `Effect::Plugin` slots with different ids, a
`PlugWin` on slot 0 whose stand-in editor returns state "A"; `remove_picked_effects` on slot 0, then
`plug_service`: slot 0's `state` is not "A" and its params are unchanged.

### 119. Rack edits in the panel leave automation on the wrong slot (Medium)

Automation lanes are keyed `fx.<slot>.<path>`, and only MCP (`mcp_remap_automation`) calls
`Track::remap_fx_automation`. The panel's drag-to-move (`move_slot`, `src/rack.rs:1338`), Remove Effect
(`:1345`), Delete/Cut (`remove_picked_effects`, `:374`), Paste (`:406`, which shifts later slots) and
presets never remap. `track_signal` (`src/session.rs:2507`) skips a lane whose effect name no longer
matches, so a moved effect's automation goes silent; with two effects of the same kind they swap
automation.

**Fix:** call `remap_fx_automation` with the right index map in each of these paths, as the MCP tools
do. **Test:** two Delays, an envelope on `fx.0.time_ms`, the panel's move path (`move_slot` then
`rack_set`): the key is now `fx.1.time_ms` (as the MCP test at `src/tests_app.rs:4858`).

### 120. `set_auto_param` does not clamp (Medium)

`src/dsp.rs:772`: `Effect::set_auto_param` says it clamps the value to the parameter's range, but
`param_range(path, v)` widens the range to include `v`, so `v.clamp(lo, hi)` does nothing. The audio
thread calls it with envelope values straight from the session file (`src/session.rs:2508`,
`env_db(env, t0)`), which also gets around item 34's `sanitized()`. A keyframe `fx.0.time_ms = 1e12` on a
Delay: on play `DelayFx.len` becomes huge and the allocation on the audio thread ends the program; a
`feedback` keyframe of 5.0 makes the echo grow to infinity.

**Fix:** clamp against a fixed range (a `param_range` that does not widen) or the `AutoParam`'s
min/max; clamp envelope values when a session loads too. **Test:** `set_auto_param("time_ms", 1e12)` on
a Delay leaves `time_ms <= 2000`, and a render of a session with that keyframe finishes one block.

### 121. An FFT Filter with an empty curve panics its editor (Low)

`src/dsp.rs:5782`: `curve_editor` indexes `sorted[0]` and `sorted[sorted.len() - 1]` without a check.
The UI keeps at least two points, but `{"FftFilter":{"points":[]}}` from a session, a `.sesx`
`audiocraft` attribute or a preset arrives unchecked; the Graphic Phase Shifter refills empty curves
(`src/dsp.rs:3333`, `src/equi.rs:302`), the FFT Filter does not. Opening the effect's editor panics the
UI thread with unsaved work open.

**Fix:** with fewer than two points, reset to the flat default before drawing; sanitize on load (item
34). **Test:** `curve_editor` in an egui test harness with an empty list returns without panicking and
leaves two points.

### 122. DeHummer harmonics have no limit (Medium)

`src/dsp.rs:3497`: `(1..=harmonics)` runs once per harmonic for the `u32` from the file (the UI caps it
at 10, `:1631`). The `f < rate * 0.45` filter skips filters but does not end the loop, so
`harmonics = 4294967295` spins about 4e9 times in `make`, on the UI thread and, under automation, on the
audio thread. A `freq` of 0 or below passes every filter and collects about 80 GB of `Biquad`s, ending
the program. NotchFilter `freqs` (`:3703`) has no length limit either.

**Fix:** `(1..=harmonics.min(10))` with `take_while(|f| *f < rate * 0.45)`, require `freq > 10` as the
UI preview does, cap NotchFilter at 6 frequencies. **Test:**
`Effect::DeHum{freq: 0.0, harmonics: u32::MAX, q: 30.0}.make(48000.0)` returns quickly and processes a
block unchanged.

### 123. Delay and Flanger feedback can reach 1.0 (Medium)

`param_range` gives `feedback` the default 0..1, MCP `set_effect` clamps only to that, and automation
uses it, while the UI stops at 0.95. `DelayFx` (`src/dsp.rs:4582`) and `ModDelay` (`:4771`) use `fb`
unclamped, unlike AnalogDelay (0.97) and Phaser (0.95). With `feedback = 1.0` echoes never decay; a
sustained input builds until it clips.

**Fix:** clamp `fb` to 0..0.95 in `DelayFx` and `ModDelay` (`make` and `retune`) and give `feedback` a
0..0.95 entry in `param_range`. **Test:** Delay with feedback 1.0, an impulse, then 30 s of silence: the
level after 10 s is below -40 dB.

### 124. List settings get a 0..1 range (Medium)

`src/dsp.rs:276`: `param_range` looks only at the last path segment, which for list items is a number:
Graphic EQ `gains.N`, NotchFilter `freqs.N`, FFT Filter and Phase Shifter `points.N.0` / `points.N.1`
all fall to the default (0, 1), widened only to the current value. MCP `set_effect` clamps to it
(`src/mcp.rs:1480`) and automation uses it: an assistant cannot cut a Graphic EQ band (a flat band is
held to 0..1 dB), and a notch can only move down.

**Fix:** when the last segment is a number, decide the range from the parent field (gains -20..20 dB;
freqs and `points.N.0` 20..20000 Hz; `points.N.1` the curve's dB or degree range). **Test:** a default
Graphic EQ's `auto_params()` gives `gains.5` a min of -20 or less; `param_range("freqs.0", 1000.0)` is
(20, 20000).

### 125. Apply bakes in a powered-off rack (Medium)

`src/rack.rs:688`: `apply_rack` never checks `f.rack_power`, and Apply is enabled whenever slots exist
(`:1439`). Playback treats a powered-off rack as neutral (`RackOpts::is_neutral`), so the person hears
no effects, presses Apply, and the file gets them anyway; the rack is then cleared.

**Fix:** with `!f.rack_power`, do nothing (or disable Apply with a tooltip); skip disabled slots as
`Chain::new` does. **Test:** `apply_rack` on a file with `rack_power = false` leaves `f.data` identical.

### 126. Spectral edits hold the whole spectrum in memory (Medium)

`src/spectral.rs:431`: per channel `spec` keeps 2048 complex values every 512 samples (about 32 bytes
per audio sample, 8 times the audio), plus `weights` and `mask` of frames × 1025 cells. Silence or Heal
over an hour of 48 kHz stereo needs about 7 GB; a failed allocation ends the program with unsaved edits.
Same family as item 32.

**Fix:** process frames in a streaming overlap-add (only the frames Heal's neighbour search needs), or
call `audio::ensure_room` first and refuse with a message. **Test:** with a stand-in memory limit,
`apply` on a 1-hour selection returns an error instead of allocating.

### 127. Huge pitch shifts and stretches ask for enormous memory (Low)

`src/dsp.rs:5612`: in `pitch_range` a large negative shift makes f = 2^(semis/12) go to 0,
`pv_stretch` returns the input unchanged, `tmp.rate = (rate*f).round().max(1.0)` becomes 1 Hz, and
resampling 1 Hz to 48 kHz asks for frames × 48000 samples. `stretch_range` sizes `n_out + n + hs`
without a limit for a huge ratio (`:5436`). Reachable from
`audiocraft --batch in.wav --do process.pitch=-500` (`src/commands.rs:2317`, no range check): the
process aborts instead of printing an error.

**Fix:** limit semis to ±48 and the stretch ratio to about 0.1..10 in `pitch_range`, `stretch_range`
and `apply_step`, returning an error outside. **Test:** `apply_step(&mut d, "process.pitch=-500")`
returns Err and leaves `d` unchanged.

### 128. Parametric EQ drag panics at a very low sample rate (Low)

`src/equi.rs:547`: `ax.f(q.x).clamp(10.0, rate * 0.49)` has crossing bounds when `rate * 0.49 < 10`
(a file below about 20.4 Hz, which the WAV reader accepts; see item 40). Dragging a band panics.
AGENTS.md: avoid `clamp` with bounds that can cross.

**Fix:** `crate::audio::fit(ax.f(q.x), 10.0, rate * 0.49)`, as `Biquad::new` does. **Test:** the
band-drag frequency helper with rate 16.0 returns a value without panicking.

### 129. The first plug-in touch scans every VST3 (Low)

`src/plugins.rs:53`: the first `allow_hosting()` runs `configure()`, which calls
`set_scan_folds(&prefs::load().vst_scan_folders)`; with any user-added folder that runs
`soundcraft_vst3_host::scan()` on the UI thread. It happens when a session with one VST3 opens or a
plug-in's Generic Controls draw (`params_ui` → `info`), freezing the window while every VST3 binary
loads; it undoes the saved-list start-up shortcut, and every loaded module then runs its exit at
shutdown. It also re-reads preferences from disk instead of the app's in-memory copy.

**Fix:** register user folders as search paths without scanning in `configure`; scan only on an
explicit Scan or Rescan. **Test:** with a stand-in host counting scans, `create("vst3:...")` after
`configure()` with one user folder triggers no full scan.

### 130. Meter windows show whichever instance ran last (Low)

`src/fx3.rs:15`: the Loudness Meter and Auto Pitch readings are process-wide statics
(`LOUD_M/S/I/PK`, `PITCH_CENTS`) written by every running instance and by offline renders (Apply,
Export, Bounce, pre-render). Two meters, or a meter on the Master and on a track, flicker between each
other's values; the integrated loudness is meaningless.

**Fix:** keep readings per instance (an `Arc<Atomic…>` handed to the UI through `with_live_proc`) and
don't publish from offline renders. **Test:** two `LoudnessMeter` instances fed different levels each
report their own reading.

### 131. Space can't be typed into plug-in text fields (Low)

`src/plugdock.rs:963`: the thread keyboard hook returns 1 for `VK_SPACE` whenever focus is inside a
plug-in window, so the key never reaches the editor: "My Preset" becomes "MyPreset", and playback
toggles instead.

**Fix:** pass Space through when the focused child is a text control (its class, or `WM_GETDLGCODE`).
**Test:** a unit test of a helper that decides "swallow" from the window class; a manual check with a
plug-in that has a text field.

### 132. Reattaching a background editor brings it to the front (Low)

`src/plugdock.rs:269`: `plug_open` sets `active` to the new last index and
`self.plug_dock.active.min(len - 1)` keeps it there, against the comment ("keep the editor that was in
front there"). When a background editor's instance is replaced (rate change, rack rebuild), it jumps in
front.

**Fix:** remember the front editor by target and slot before the close and reopen, and restore `active`
to its new index. **Test:** with stand-in windows, `plug_reattach` on a non-front editor leaves
`front()` on the same (target, slot).

### 133. Open editors clone racks and lock the engine every frame (Low)

`src/plugdock.rs:478`: `plug_reattach` → `live_addr` → `live_place` → `rack_get` clones every slot
(plug-in state blobs included), `with_live_proc` takes the engine lock, and `slot_is_hosted` clones the
rack again, at least every 50 ms per open editor. Three editors with 500 KB of state each copy about
3 MB per frame and add three engine-lock takes competing with the output callback (item 2).

**Fix:** borrow the slots instead of cloning; check for a replaced instance only when the chain was
rebuilt (a generation counter in the engine). **Test:** count `rack_get` clones in one `plug_service`
with two open editors and nothing changed: none.

### 134. Failed speech leaves its temporary WAV (Low)

`src/speech.rs:199`: on Windows SAPI's `$fs.Open` creates the file before `Speak` can fail, and the
error return (`:206`) skips `remove_file`, against the doc comment ("removed even when loading fails");
the other platforms leave a partial espeak file when returning "No speech engine". Each failed try
leaves an `audiocraft-speech-<pid>-<n>.wav` in the temp folder.

**Fix:** remove the file in a guard (a `Drop` type around `out`) so every return path cleans up.
**Test:** with the engine command as a parameter, a stand-in that creates `out` and exits 1 leaves no
`out`.

### 135. Speech runs a `powershell.exe` from AudioCraft's folder (Windows) (Medium)

`src/speech.rs:191` (and `installed_voices`, `:70`) start `powershell.exe` by bare name. The search
starts with AudioCraft's own folder; the real copy, in `System32\WindowsPowerShell\v1.0`, is reached
only through PATH. A portable AudioCraft unpacked into Downloads next to a planted `powershell.exe` runs
it, with the user's text on its command line, as soon as Generate Speech lists voices. Same family as
items 26 and 63.

**Fix:** build the absolute path from the system folder (`GetSystemDirectoryW` +
`WindowsPowerShell\v1.0\powershell.exe`). **Test:** a `powershell_path()` helper returns an absolute
path under the system root.

### 136. Diagnostics repairs or deletes in the wrong file (Medium)

`src/dock.rs:2096`: the Diagnostics panel keeps its scan results (`diag_found`, frame ranges) in egui
memory, and only changing the Effect picker clears them; switching files or editing the scanned file
does not. Scan file A for silence, switch to file B, click Delete All: A's frame ranges are cut out of B
(in one undo step). The same happens after scanning A and then trimming its start. Mark All also
appends markers without sorting, so next/previous marker jump in the wrong order.

**Fix:** store the file id and the `data` pointer with the results; clear them (or disable
Repair/Delete/Mark All) when either changes; sort markers after Mark All. **Test:** scan a file, make
another file current, run the repair path: B is unchanged and the results list is empty.

### 137. Markers panel edits in Multitrack are never saved (Medium)

`src/panels.rs:852`: removing (`markers.remove(i)`), renaming or retiming a marker writes into
`s.markers` without `s.touch()`, and `Session::unsaved()` is false unless `dirty` is set. Delete a marker
in a saved session and close AudioCraft: no Save Changes question, and the file still has the marker.

**Fix:** call `s.touch()` (and record an undo step, item 138) whenever a marker row changes or is
removed. **Test:** open a session, remove a marker through `markers_panel`'s path: `unsaved()` is true.

### 138. Marker and metronome edits are outside Undo (Medium)

`src/session.rs:784`: `HistState` holds only tracks, master, master_db and groups. Session markers (Add
Marker, the Markers panel) and the metronome (`metronome.*` commands, its volume/pan knobs) change
without a step, and Waveform markers (ruler drag, right-click delete at `src/ui_wave.rs:962`, Mark Audio,
Diagnostics Mark All) are outside the file history too. Move a clip, then Tempo Up, then Ctrl+Z: the
clip jumps back and the tempo stays.

**Fix:** add `markers` and `metronome` to `HistState`; give marker edits in both editors an undo step
(for files, keep markers with each history entry). **Test:** push a clip move, run
`metronome.tempo_up`, `undo()`: the bpm is back and the clip has not moved.

### 139. Showing the Properties panel changes the selected track and clip (Medium)

`src/panels.rs:967`: Track Height is written back every frame as `h.clamp(50, 220)`, while drag-resize
allows 40..600 (`src/ui_multi.rs:3718`); Clip Gain goes through `prop_number(.., -60..=24)`, which
writes back a clamped value even when nothing was typed, while gain dragging allows -96 dB and Clip Gain
Up +48 dB. A 400 px track snaps to 220 px (not marked changed); a clip at -80 dB jumps to -60 dB, 20 dB
louder, which the undo safety net records as an "Edit".

**Fix:** write back only when the field really changed, with the same ranges as the other controls.
**Test:** with height 400 and gain -80 dB, one run of the properties panel leaves both unchanged.

### 140. Dragging a clip below the last track adds several tracks (Low)

`src/ui_multi.rs:4400`: every drag frame with the pointer below the last row runs
`s.add_track(stereo)` again; each new track is one default height, so a pointer further down stays below
the last row and the next frame adds another. Dragging 300 px below and wiggling leaves three tracks,
two empty, even after dragging back up.

**Fix:** create at most one track per drag (remember it in `multi_drag`, reuse it, remove it if the clip
leaves it before release). **Test:** two drag frames 300 px below the last lane raise the track count by
exactly one.

### 141. The Rack Effect window follows a track index, not a track (Medium)

`src/ui_multi.rs:2999`: the Rack Effect window, the rack's picked effects and `rack_generic` are keyed
by `RackTarget::Track(ti)`, and deleting, moving or undoing tracks never updates them (track.delete,
`src/commands.rs:1918`; the header menu, `src/ui_multi.rs:2899`; `delete_picked_tracks`, `:388`; a track
move, `:2966`; Undo). Open slot 0 of track 2, delete track 1: the window now edits slot 0 of the old
track 3.

**Fix:** key them by track id (as `track_eq_window` already is), or clear them in every path that
removes or reorders tracks and in `restore_session_hist`. **Test:** open `rack_window` on Track(2),
remove track 1, run `rack_windows`: the window is closed or still edits the original track.

### 142. Undo keeps a keyframe selection by index: Delete removes other keyframes (Medium)

`src/app.rs:2623`: `multi_drag.key_sel` holds (target, index list); `end_session_drags` and
`restore_session_hist` neither clear nor remap it, and `delete_selected_keys` (`src/keys.rs:1139`)
removes whatever sits at those indices. Select keyframes C and D, undo the step that added B, press
Delete: the wrong points go.

**Fix:** clear `key_sel` (or rebuild it by keyframe time) in undo, redo and `restore_session_hist`.
**Test:** select indices 2 and 3, undo, `delete_selected_keys`: the keyframes equal the state before
the undo.

### 143. A clip with a negative length panics when its envelope is clicked (Medium)

`src/ui_multi.rs:4161` (and `:4182`, `:4779`, `:4797`): `(t - c.start).clamp(0.0, c.len)` panics when
`c.len < 0`. The native loader (`src/app.rs:4893`) takes clips unchecked, and the hit rect gives such a
clip a 2 px target (`x1.max(x0 + 2.0)`, `:3068`). A session with `"len": -1.0`: show envelopes, click
the clip's line, the UI thread panics. AGENTS.md: no `clamp` whose bounds can cross.

**Fix:** `audio::fit` or `.clamp(0.0, c.len.max(0.0))` here; refuse or repair a non-finite or
non-positive `len` on load (with item 41). **Test:** a session with `len = -1` opens, and adding an
envelope point to that clip does not panic (or the clip is refused at load).

### 144. Delete Silence copies the whole file once per pause (Medium)

`src/procs.rs:101`: `delete_silence` runs `out = out.without(cs, ce)` once per quiet span, each copying
the whole file, on the UI thread (`src/dialogs.rs:2601`); Diagnostics' Delete All (`src/dock.rs:2156`)
loops the same way. A 1-hour stereo podcast with 2000 pauses copies terabytes; the window hangs.

**Fix:** build the result in one pass, copying the kept ranges into one new buffer per channel.
**Test:** `delete_silence` with N spans makes one copy per channel, with the same output as today.

### 145. Fade and Gain Envelope sort the curve for every sample (Medium)

`src/procs.rs:7`: `curve_at` does `points.to_vec()` and `sort_by` on every call, and `envelope` calls
it for every sample of every channel (`src/dialogs.rs:2588`, via `App::process`), on the UI thread. A
10-minute stereo file costs about 57 million allocations and sorts; the window freezes for many seconds.

**Fix:** sort once in `envelope` and walk the points with a moving index (or binary search). **Test:**
`envelope` over 1 M frames with 5 points makes no allocation per sample and gives the same output.

### 146. The Properties panel scans the whole file every frame (Low)

`src/panels.rs:1007`: in the Waveform editor `prop_text(.., audio::db(f.data.peak()))` folds over every
sample once per frame; with a 1-hour file and playback (60 fps) the playhead and meters stutter.

**Fix:** cache the peak per `data` pointer, or take it from the peak pyramid's top level. **Test:** two
frames with unchanged data make at most one `peak()` call.

### 147. `sync_engine` clones and compares the file rack every frame under the engine lock (Low)

`src/app.rs:4110`: in the Waveform editor `sync_engine` copies the file's rack every frame (plug-in
state blobs included) and compares it with the engine's copy while holding the lock the audio callback
needs (item 2). Two VST3s with 500 KB of state: about 1 MB cloned and compared per frame under
`shared.lock()`. Same family as item 133.

**Fix:** a rack revision counter on `AudioFile`; call `set_rack` only when it changes, never clone or
compare under the lock. **Test:** two `sync_engine` calls with an unchanged rack do no `rack.clone()`.

### 148. Statistics and Frequency Analysis rescan while a selection is dragged (Low)

`src/dialogs.rs:2786`: `dsp::stats(&data, a, b)` and `average_spectrum` run over the whole selection on
the UI thread whenever (data, a, b) changes, so every frame of a drag. Dragging over 30 minutes of
stereo freezes the window.

**Fix:** compute on a worker keyed by the latest selection (drop stale results), or wait for the drag to
end. **Test:** two frames with different selection ends start at most one background job and never
block the UI thread.

### 149. The Diagnostics click scan can freeze on loud noisy audio (Low)

`src/dock.rs:3005`: for every sample whose prediction error is above 0.2, `diagnose` (kind 0) computes an
RMS over 512 samples: O(n × 512) on the UI thread when most samples pass, as in distorted guitar or
noise.

**Fix:** a running sum of squares over the window, and the scan on a worker with progress. **Test:**
`diagnose` on 1 M samples of full-scale white noise finishes within a fixed time.

### 150. One unreadable value in preferences.json resets every preference (Medium)

`src/prefs.rs:648`: `serde_json::from_str(&s).ok().unwrap_or_default()` drops the whole file on any type
error (a field whose type changed between versions, a hand edit), and the next save writes defaults over
it: shortcuts, devices and the MCP token are lost. Same pattern as items 92 and 111.

**Fix:** read into a `serde_json::Value` and deserialize field by field (defaults only for bad fields),
or keep a `.bak` and warn before saving over it. **Test:** text with one wrongly typed field
(`"undo_steps": "80"`) loads with every other field kept.

### 151. Free disk space is queried on the UI thread every second (Low)

`src/sysinfo.rs:46`: the status bar asks for free space on the current file's folder once a second
(`src/layout.rs:2318`, `GetDiskFreeSpaceExW`/`statvfs`). For a file on a network share that dropped
(VPN, sleeping NAS) each call can block for seconds: the window freezes again and again.

**Fix:** query on a background thread and show the last value, or skip network paths. **Test:** with a
disk-free stand-in that sleeps 2 s, `tick` returns at once with the previous value.

### 152. "Add Stereo Track Below" clones the clicked track (Low)

`src/ui_multi.rs:2887`: it keeps the source's mono/stereo and bus flags, arm and solo, input, sends,
automation and EQ, clearing only clips and rack. Below an armed mono vocal it adds an armed mono track
on the same input; below a bus, a second bus.

**Fix:** `Session::add_track(true)` for fresh defaults, then move it to `ti + 1`. **Test:** the added
track is stereo, not a bus, not armed, with no automation.

### 153. The header menu's Delete Track differs from Edit > Delete Track (Low)

`src/ui_multi.rs:2899`: it sets `selected_track = 0` instead of the neighbouring track and leaves
`picked_tracks`, `selected_clip` and `selected_clips` naming the removed track's ids, so a following
rack action or Delete acts on track 1.

**Fix:** share track.delete's logic (keep the index nearby, clear picks, clip selection and the rack
window of item 141). **Test:** delete through the menu path: `selected_track` is the old index clamped
and `picked_tracks` no longer holds the removed id.

### 154. Middle ellipsis measures one string per character (Low)

`src/panels.rs:1527`: `middle_ellipsis_by` shortens a name a character at a time, laying out a fresh
string each step, for every row, every frame, and fills egui's galley cache with one-off strings. Fifty
clips with 200-character names: about 10 000 layouts per frame.

**Fix:** binary-search `keep`, or cache per (text, width). **Test:** a 200-character name takes at most
about 10 measure calls.

### 155. The Media Browser lists the current drive twice (Low)

`src/panels.rs:704`: entries hold `"C:\\"` but `drive` is the prefix `"C:"`, so the current drive is
never found and is added again; picking a drive then goes to `"D:\\" + "\\"`.

**Fix:** compare with the backslash added (or store values without it) and build the path from the
value as it is. **Test:** with drives [C:\, D:\] and dir C:\x, the list holds one C:.

### 156. Session commands create a session when none is open (Low)

`src/commands.rs:1913`: many session commands (track.delete, clip.duplicate, clip.fade_in,
clip.crossfade, track.rename, metronome.*) call `ensure_session()` before any check. Run from the
palette, a shortcut or MCP with no session, they create an "Untitled Session 1" at 48 kHz, even when the
command then fails, and later Mixer or Multitrack actions use it.

**Fix:** return "Open a multitrack session first." and create sessions only in commands meant to.
**Test:** `exec("track.delete")` with no session returns Err and `session` stays None.

### 157. Track header and Diagnostics actions are not commands (Low)

`src/ui_multi.rs:2886`: Add Stereo Track Below, Minimize/Restore Track and Height Small/Medium/Large in
the track header's menu, and Diagnostics' Scan and Repair All, are not registered in
`src/commands.rs`, so the palette, MCP, `--list-commands` and docs/COMMANDS.md don't have them.
AGENTS.md: every feature is a command runnable through `App::exec`.

**Fix:** register them (e.g. `track.add_below`, `track.minimize`, `track.height_small`/`_medium`/
`_large`), route the menu through `exec`, regenerate docs/COMMANDS.md. **Test:**
`commands::find("track.add_below")` is Some and `exec` runs it.

### 158. `tests_auto.rs` is never compiled (Medium)

`src/main.rs:67` declares `tests`, `tests_app`, `tests_codec`, `tests_dsp_golden`, `tests_rules` and
`tests_sesx_golden`, but not `tests_auto`, and nothing includes it. Its tests are the only ones for
effect-parameter automation (`fx.0.gain_db`, rack.out, mute lanes), the area of item 22, and can never
fail: a regression such as `set_auto_param` no longer setting a value passes `cargo test`.

**Fix:** add `#[cfg(test)] mod tests_auto;` and repair what no longer compiles; make
`scripts/check-case.py` report `.rs` files no `mod` names. **Test:** after the change
`every_effect_lists_settable_parameters`, `mute_rack_and_effect_automation_are_heard` and
`hold_and_interpolation_choices` appear in `cargo test -- --list`; the check script fails today.

### 159. Published release downloads are replaced by builds of later code (High)

`.github/workflows/build.yml:153`: every push to main runs the release job, and when `v<version>`
already exists `gh release upload --clobber` overwrites its files, while the tag stays on the first
commit. After v0.23.1 is released, a later merge without a version bump (even one changing only
REVIEW.md) rebuilds and replaces the setup and the AppImage: the downloads no longer match the tagged
source (nor FFmpeg's LGPL corresponding-source note). With `if: !cancelled()` a release is also
published when a platform failed, and no tests run before publishing.

**Fix:** publish only when the tag does not exist yet (or only from a pushed `v*` tag), require every
build job and the tests job to succeed, never `--clobber` a published release. **Test:** dry-run the
workflow (act, or a fork) with an existing release `v$V`: the job skips the upload.

### 160. Uninstall probably leaves the AudioCraft folder (Medium, to confirm)

`installer/src/main.rs:192`: `Command::new("cmd").args(["/C", ... rmdir /S /Q \"{target}\"])` goes
through Rust's argument quoting, which escapes the inner quotes as `\"`; cmd does not understand that,
so `rmdir` gets a bad path and fails, unnoticed because the result is not checked. Uninstall reports
"AudioCraft was removed." while `%LOCALAPPDATA%\Programs\AudioCraft` stays with the program and FFmpeg.
Not confirmed by running an uninstall.

**Fix:** build the line with `CommandExt::raw_arg` (or delete the files from Rust and leave only the
final `rmdir` of the empty folder to the shell) and check the result. **Test:** assert the exact line
handed to cmd from a factored-out function; or, on Windows, uninstall a `--files-only` install in a temp
folder and check the folder is gone.

### 161. `--dir` installs uninstall the wrong folder; uninstall deletes user files (Medium)

`installer/src/main.rs:165`: UninstallString is `"uninstall.exe" --uninstall` without `--dir`, so an
install made with `--dir D:\AudioCraft` is uninstalled from `%LOCALAPPDATA%\Programs\AudioCraft` (or
removes a default install instead) and leaves the custom folder. `rmdir /S /Q` removes the whole folder,
user files included, whenever its path contains "audiocraft", although the prompt promises audio files
and sessions stay: `uninstall.exe --uninstall --dir D:\AudioCraft` deletes the sessions saved there.

**Fix:** register `--dir "<dir>"` in UninstallString or use `current_exe()`'s folder; delete only the
installed files (a manifest) and remove the folder only if empty. **Test:** a manifest-based remover in
a temp folder leaves an extra `my.sesx`; the registered UninstallString contains the `--dir` path.

### 162. The installer runs a planted `powershell`, `reg` or `cmd` from its own folder (Medium)

`installer/src/main.rs:89` (and `:107`, `:182`, `:192`) start `powershell`, `reg` and `cmd` by bare name;
the Windows search looks in the running program's folder first. The setup usually runs from Downloads,
where a drive-by download can leave a `powershell.exe` that then runs as the user. Same as item 135, for
the installer.

**Fix:** run them from the system folder (`GetSystemDirectoryW`), or make the shortcut through
`IShellLinkW` and write the registry through windows-sys. **Test:** the helper-path function returns
absolute paths under the system folder.

### 163. Command-line options print nothing in a Windows console (Medium)

`src/main.rs:1`: release builds use `windows_subsystem = "windows"` and never call `AttachConsole`, so
`--help`, `--version`, `--list-commands`, `--inspect-session` and `--batch`'s success or error are lost,
and cmd doesn't wait for a GUI program: `audiocraft --batch in.wav --do nosuch.step` prints nothing and
returns at once. Output works only when redirected to a file or pipe.

**Fix:** with any CLI option, `AttachConsole(ATTACH_PARENT_PROCESS)` before printing (or ship a
console-subsystem `audiocraft-cli.exe`); document `start /wait` for exit codes. **Test:** Windows CI runs
the built exe with `--version` through a console host and expects "AudioCraft 0." on stdout.

### 164. macOS Finder opens probably start AudioCraft with no file (Medium, to confirm)

`scripts/build-macos.sh:66`: Info.plist declares `CFBundleDocumentTypes`, so Finder offers AudioCraft for
audio files and `.sesx`, but Finder hands files over as Apple Events (`application:openFiles:`), not in
argv, and `main.rs` reads only argv. No handler was found in `src/` (the vendored winit/eframe code was
not checked). Open With > AudioCraft opens an empty editor, and nothing happens when it is running.

**Fix:** handle the open-files event and pass the paths to the same opener as argv and
`instance::hand_over`; until then drop the document types. **Test:** a function turning the event's URLs
into the open queue, plus a manual check on macOS.

### 165. CI runs unpinned code while holding write tokens (Medium)

`.github/workflows/build.yml:74`: actions are referenced by moving tags (`actions/checkout@v4`,
`dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `taiki-e/install-action@v2`) and the toolchain
is whatever `stable` is that day (no `rust-toolchain.toml`), so release builds can't be reproduced. The
Windows job has `contents: write` and checkout leaves the token in `.git/config` while every vendored
crate's build script runs; `review.yml`'s jobs hold `issues: write`. A retagged action or any `build.rs`
can read the token and replace release assets or the FFmpeg mirror.

**Fix:** pin actions by commit SHA, pin the toolchain, `persist-credentials: false`, and move the mirror
upload into a small job that alone has `contents: write`. **Test:** actionlint/zizmor in the Review
workflow fails on unpinned `uses:` and persisted credentials in a job with write permissions.

### 166. The Windows installer script can pack an old AudioCraft (Medium)

`scripts/build-windows-installer.py:20`: `REL` is fixed at `target/release`, but `cargo build --release`
writes to `$CARGO_TARGET_DIR` when set (the Linux and macOS scripts honour it); the script then packs
whatever older `audiocraft.exe` is in `target/release` and prints "Windows installer ready". The local
`vendor/ffmpeg/bin/ffmpeg.exe` is packed without checking its hash against NOTICE.md.

**Fix:** take the target folder from `CARGO_TARGET_DIR` (or `cargo metadata`'s `target_directory`);
check the FFmpeg hash before packing. **Test:** `main()` with `CARGO_TARGET_DIR` at a temp folder holding
a fake exe copies the payload from there.

### 167. An unreadable payload file is packed empty (Low)

`installer/build.rs:72`: `fs::read(&p).unwrap_or_default()` turns any read error (antivirus lock,
permissions) into an empty file with a recorded size of 0, so the installer installs a 0-byte
`audiocraft.exe` that Windows refuses to start.

**Fix:** fail the build with the path; refuse a payload without `audiocraft.exe`. **Test:** packing,
moved into a function returning Result, gives Err for a folder with an unreadable entry.

### 168. Packages ship without third-party licence notices (Medium)

`scripts/build-linux.sh:203`, `scripts/build-appimage.sh:52`, `scripts/build-macos.sh:48` and
`scripts/build-linux-cross.py:117` copy only README, LICENSE and CHANGELOG: SOUNDCRAFT-NOTICE
(Apache-2.0 §4(d) requires it), SOUNDCRAFT-LICENSE-*, LICENSE-lucide.txt (ISC) and the MIT/Apache
licences of the statically linked crates in `vendor/crates` and craft-libs are missing. The Windows
installer (`scripts/build-windows-installer.py:66`) copies only the top-level `vendor/` files, so the
crate licences are missing there too.

**Fix:** generate one THIRD-PARTY-LICENSES file (cargo-about, or a script over
`vendor/crates/*/LICENSE*`) plus the vendor notices, and copy it into every package. **Test:** a test
reading each build script asserts it copies that file, and that the file names every crate in
Cargo.lock.

### 169. The Linux cross build fails on a clean machine (Low)

`scripts/build-linux-cross.py:44` reads ALSA function names from
`~/.cargo/registry/src/*/alsa-sys-*`, but this repository replaces crates.io with `vendor/crates`, so the
registry never holds alsa-sys: a fresh clone stops with "run `cargo fetch` first", which doesn't help;
a machine with another project's alsa-sys uses that version's list. It also reads from outside the
folder, against build-files.txt.

**Fix:** glob `vendor/crates/alsa-sys*/src/generated.rs`; add `--offline` to the zigbuild call.
**Test:** `alsa_functions()` with `CARGO_HOME` at an empty temp folder returns a non-empty list.

### 170. Tests that time things or wait fixed budgets fail at random (Low)

`src/tests_rules.rs:48` (`p1_never_touches_the_disk`) asserts `same_path` took under 50 ms, its only
evidence of "no disk"; `r3_the_open_session_check_compares_text` (`:464`) allows 2 s. Waits for workers
have fixed budgets: `wait_clear_missing` (`:254`, 5 s), `wait_relinks` (`:669` and
`src/tests_app.rs:3444`, 5 s), the video export (`src/tests_app.rs:803`, 12 s); `wait_for`
(`src/tests_app.rs:8856`) returns silently when its budget runs out. A loaded runner or Defender makes
them fail with no code change.

**Fix:** replace timing checks with injected path checks that panic when called (as the p2 tests do);
give waits a generous deadline (60 s) and make `wait_for` panic at it. **Test:** the suite stays green
under `stress-ng --cpu N`, or with a 100 ms sleep injected into the worker.

### 171. A test empties PATH while workers run, and restores it without a guard (Low)

`src/tests_app.rs:629` (`dropping_a_video_without_decoder_is_refused_cleanly`) sets PATH to "" while the
App's worker threads are alive (`set_var` beside a concurrent `getenv` is undefined behaviour on glibc),
and puts it back in straight-line code: a panic in `open_path` leaves PATH empty (and the FFmpeg switch
set) for every later test, giving dozens of unrelated failures. The theme tests in `src/tests.rs`
(`set_theme` then `set_theme(0)`) restore after asserting the same way.

**Fix:** a guard that restores in Drop; better, give `ffmpeg::find` a search-path parameter. **Test:** a
guard unit test that panics inside the scope and checks PATH is restored.

### 172. Tests share fixed temporary folders and never clean up (Low)

`src/tests.rs:17` (`audiocraft_test`), `:439` (`audiocraft_meta_test`), `:826`, `:842`, `:1008`, `:2231`
(the `audiocraft_sesx*` folders), `src/tests_app.rs:4895` (`audiocraft_mcp_mix`) and commands.rs's
`audiocraft_batch` are the same for every run on the machine; `src/tests_app.rs:7618` points `out_dir` at
the temp root itself. Two runs at once (target and target-alt, two worktrees) overwrite each other's
files mid-test. The per-run `audiocraft-test-config-<pid>`, `audiocraft-no-plugins-<pid>` and screenshot
folders pile up in temp.

**Fix:** one helper that makes a per-process, per-test folder (pid, test name, counter) and removes it in
Drop. **Test:** two test processes at once, filtered to these tests, 50 times: no failures.

### 173. Some tests cannot fail on the systems CI runs (Low)

`src/tests_app.rs:9806` (`recent_json_keeps_one_entry_per_session`) asserts only under `cfg!(windows)`,
though macOS is case-insensitive too. `bundled_ffmpeg_writes_mp3_and_aac_exports` (`src/tests.rs:456`)
and `a_video_export_from_its_window_writes_the_file_and_says_where` (`src/tests_app.rs:774`) return early
(reported as passed) off Windows or without the 138 MB FFmpeg, as in the only CI test job (Linux). The
installer's `installing_writes_the_files_into_the_folder` writes files itself and never calls
`install()`, and CI does not run the installer crate's tests.

**Fix:** `cfg!(any(windows, target_os = "macos"))` in the recent test; mark FFmpeg tests `#[ignore]` with
a reason or fail when the expected FFmpeg is missing; make the installer's file loop a function that
`install()` calls and the test tests. **Test:** `cargo test -- --list --ignored` shows the FFmpeg tests;
the recent test fails on macOS without the de-duplication.

### 174. A test reaches out to the network on Windows (Low)

`src/tests_rules.rs:276` (`r2_clear_missing_lists_only_files_gone_from_their_folders`) calls
`confirmed_missing` on `\\offline-server-x9\share\Mix.sesx`, which resolves the name and tries SMB:
tens of seconds on a slow resolver (near AGENTS.md's 120 s limit), and on a hostile LAN NTLM
credentials go to whoever answers (item 35).

**Fix:** an injectable "read folder" function and a stand-in for the offline share, as in the p2 tests.
**Test:** with the stand-in, zero real file-system calls for UNC paths.

### 175. A clippy that cannot build reports an all-clear (Low)

`.github/workflows/review.yml:44`: `cargo clippy ... > clippy.json || true` drops the exit status; when
cargo fails before compiling (Cargo.lock out of date under `--locked`, a vendored crate missing)
`review-report.py` writes "0 lint findings (0 errors)", and the branch's fix-list issue hides the ~430
lints still there.

**Fix:** keep cargo's exit status; with a failure and no compiler messages write "clippy did not run" (as
the audit part does) and fail the step. **Test:** `review-report.py` on an empty `clippy.json` says "did
not run".

### 176. `--probe-plugin` skips the shutdown and picks any plug-in without a name (Low)

`src/main.rs:186`: after `probe()` loads a VST3, main calls `plugins::finish_without_teardown()` without
`plugins::shutdown_hosting()` first, whose doc says it must come first; AGENTS.md: on exit the app runs
the VST3 module exits on the main thread. With no name, `unwrap_or_default()` gives "", which `contains`
matches, so the first installed plug-in is loaded and run.

**Fix:** `shutdown_hosting()` before `finish_without_teardown()`; exit 2 with a message when the name is
missing or empty. **Test:** factored-out argument handling given `["--probe-plugin"]` returns a usage
error without scanning.

### 177. Command-line mistakes are never reported (Low)

`src/main.rs:319`: any unknown option becomes a file to open (`other => files.push`), so `--scrennshot
out.png` hands both words to the running AudioCraft; `--batch`, `--out` or `--screenshot` with no value
is dropped and the window opens (a script with an empty input variable hangs until a person closes it);
`--do` and `--out` without `--batch` are ignored. Exit code 0 in every case.

**Fix:** parse in a function returning Result; refuse unknown `--` options, missing values, and
`--do`/`--out` without `--batch`, with a usage error and exit code 2. **Test:** the parser gives Err for
`["--batch"]`, `["--bogus"]` and `["--out", "x.wav"]`.

### 178. Most High items have no test (Low)

`src/tests.rs:1008`: items 1, 41, 92, 106, 107 and 118 have no test at all; item 94 is half covered
(`sesx_export_round_trips_effect_racks` checks track racks only, not the Master rack, Track EQ, Master
mute, metronome or groups); item 22 relies on `tests_auto.rs`, which is never compiled (item 158). Items
26 and 63 the other way round: `ffmpeg::tests::bundled_decoder_is_found_and_runs` passes only because of
the parent-folder and working-folder search their fix removes, so that test must change with the fix.

**Fix:** add the test each section names when the item is fixed; extend the .sesx round trip to a
session with a Master rack, Track EQ and clip groups now. **Test:** that round trip fails today, proving
it would catch item 94.

### 179. The AppImage tools have no recorded source, hash or full licence (Medium)

`tools/appimage/runtime-x86_64` and `appimagetool-x86_64.AppImage` are committed without a version,
download URL or SHA-256, so nobody can check they are the official release, and `build-appimage.sh` uses
them unchecked. README.md:429 calls both MIT, but the type-2 runtime, which starts every shipped
AppImage, embeds libfuse (LGPL-2.1) and squashfuse/zstd/zlib, which need their notices. AGENTS.md: any
added asset needs a clear licence and an attribution in README.md.

**Fix:** `tools/appimage/SOURCE.md` with release tag, URLs and hashes; `build-appimage.sh` checks the
hashes; list the runtime's components and licences in README and in the AppImage. **Test:**
`build-appimage.sh` fails when `sha256sum -c tools/appimage/SHA256SUMS` fails.

### 180. `build.rs` can keep a stale FFmpeg (Low)

`build.rs:69` asks to rerun only for `vendor/ffmpeg/bin/ffmpeg.exe`, but on Linux and macOS copies
`vendor/ffmpeg/bin/ffmpeg`; `copy_if_changed` compares sizes only, so a new build of the same size never
replaces the old one in the build folder, and dev runs and tests keep the old FFmpeg.

**Fix:** rerun-if-changed for the name actually used; compare modification time or a hash as well.
**Test:** `copy_if_changed` with two equal-size files of different content updates the target.

### 181. `AUDIOCRAFT_WRITE_GOLDEN` rewrites every golden file (Low)

`src/tests_sesx_golden.rs:32`: with the variable set, both golden tests rewrite their reference files and
pass without comparing. Refreshing the DSP golden on a full run also rewrites `rich-sesx.json`, so a
`.sesx` reader regression becomes the new reference; a variable left in the shell makes the golden checks
meaningless.

**Fix:** one value per golden file (`AUDIOCRAFT_WRITE_GOLDEN=sesx` / `=dsp`), and say on stderr when a
file was written. **Test:** with the variable naming only dsp, the sesx test still compares.
