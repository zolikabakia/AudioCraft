# AudioCraft code review

Review of AudioCraft's own code (`src/`, `build.rs`, `installer/`, `scripts/`), 3 December 2026,
at commit `76a2b79`. The vendored libraries (`vendor/`, CraftLibs and the crates) are not reviewed.

Two lists are kept:

- **This file:** findings from reading the code, with a fix for each. Tick a box when the fix is in.
- **The issue "Automated review: fix list":** rewritten on every push to `main` by the Review
  workflow (`.github/workflows/review.yml`): clippy lints in the project's own code and known
  security holes in its dependencies (cargo audit). The same report is on each run's summary page.

Overall the code is careful: the MCP server checks Host, Origin and a token, saving goes through
atomic writes, and the never-crash rule shows. The findings below are mostly about the real-time
audio thread and a few edges.

## Fix list

| # | Priority | Area | Finding |
|---|---|---|---|
| 1 | High | Recording | Recording grows a `Vec` one sample at a time inside the audio input callback |
| 2 | Medium | Audio engine | The audio callbacks wait on the same lock the interface holds |
| 3 | Medium | Speech (Windows) | Curly quotes in the text break out of the PowerShell string |
| 4 | Medium | Tests | CI never runs the tests |
| 5 | Low | Effects rack | Dry/wet copies the whole block on the audio thread |
| 6 | Low | MCP | Request line and headers are read without a size bound |
| 7 | Low | MCP | The connection limit can be exceeded (check, then count) |
| 8 | Low | Files | Recent files and workspaces are not written atomically |
| 9 | Low | Security | Access tokens come from a hasher, not the system's random source |
| 10 | Low | Speech (Linux/macOS) | Text that starts with `-` is read as an option |
| 11 | Low | Files | Paths with non-UTF-8 names are changed when saved or opened |
| 12 | Low | Lints | 440 clippy findings, 19 of them worth a look |

### - [ ] 1. Recording grows a `Vec` inside the audio input callback (High)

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

### - [ ] 2. The audio callbacks wait on the interface's lock (Medium)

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

### - [ ] 3. Speech on Windows: curly quotes break out of the PowerShell string (Medium)

`src/speech.rs:17`: `ps_quote` doubles `'`, but PowerShell also treats `‘ ’ ‚ ‛` (U+2018 to
U+201B) as single quotes. Text such as `don’t` (the curly apostrophe phones and word processors
type) ends the string early: the speech fails with a script error, and text written for it can
run PowerShell commands. The same function quotes the voice name and the output path.

**Fix:** in `ps_quote`, double each of `'`, `\u{2018}`, `\u{2019}`, `\u{201A}`, `\u{201B}`.
Better still, keep user text out of the script: pass it in an environment variable
(`$env:AC_TEXT`) or a temporary UTF-8 file, and start PowerShell with `-EncodedCommand` (base64 of
the UTF-16LE script) so no command-line quoting is involved. Add `don’t` and `‘a’` to the test at
`:320`.

### - [ ] 4. CI never runs the tests (Medium)

The workflows build the packages but never run `cargo test`, so the more than 13 000 lines of tests
(`tests_app.rs`, the golden tests...) only run when someone remembers to.

**Fix:** done in this change: the Review workflow has a `tests` job running
`cargo test --offline --locked -- --test-threads=1` (as AGENTS.md asks). Tick this when it passes.

### - [ ] 5. Effects rack dry/wet copies the block on the audio thread (Low)

`src/engine.rs:431`: with Mix below 100 %, `Some(self.tmp.clone())` allocates new `Vec`s every
audio block.

**Fix:** keep a `dry: Vec<Vec<f32>>` in `Shared`, `resize` it once per block (no allocation once
it is big enough) and `copy_from_slice` into it.

### - [ ] 6. MCP: request line and headers read without a size bound (Low)

`src/mcp.rs:262` and `:272`: `read_line` reads until a newline however long the line is;
`MAX_HEAD` is checked only after the line is in memory. A local program can send one endless line
and the app's memory grows until it runs out. (AbleCraft's copy of this code already bounds it.)

**Fix:** read through `reader.by_ref().take((MAX_HEAD - head) as u64 + 1)`, as
`ablecraft/src/mcp_live.rs:321` does, and answer 431 when the bound is reached.

### - [ ] 7. MCP: connection limit checked, then counted (Low)

`src/mcp.rs:178`: `active.load(...) >= MAX_CONNECTIONS` and the later `fetch_add` are two steps,
and a connection thread that panics never runs `fetch_sub`, so the count can drift.

**Fix:** a guard type that does `fetch_add` with a compare-and-swap loop (refusing above the
limit) and `fetch_sub` in `Drop`, like AbleCraft's connection slot (`mcp_live.rs:199`).

### - [ ] 8. Recent files and workspaces are not written atomically (Low)

`src/app.rs:5484` (Open Recent list) and `src/workspace.rs:675` (workspaces) use `fs::write`. A
crash or power cut during the write leaves a cut-off JSON file, and the list or the layouts are
lost at the next start. Preferences already use `audio::write_atomic` (`src/prefs.rs:653`).

**Fix:** use `crate::audio::write_atomic` in both places.

### - [ ] 9. Access tokens do not come from the system's random source (Low)

`src/mcp.rs:422` (`new_token`, also used by `instance.rs` and for session ids) builds tokens from
`RandomState` hashes of the time and the process id. `RandomState`'s keys are random, so this is
hard to guess in practice, but it is not a cryptographic generator and it is not documented as
one.

**Fix:** `getrandom::fill(&mut [0u8; 32])` and hex-encode it (`getrandom` is already in
`vendor/crates`).

### - [ ] 10. Speech on Linux and macOS: text starting with `-` is read as an option (Low)

`src/speech.rs:163`: `cmd.args(flags).arg(out).arg(text)`. Text such as `-w /some/file` or
`--help` is taken by the speech program as an option.

**Fix:** put `"--"` before the text (`.arg("--").arg(text)`), or pass the text on stdin
(`espeak-ng --stdin`, `say -f -`).

### - [ ] 11. Paths with non-UTF-8 names change when saved (Low)

`src/app.rs:5482` saves the recent list with `to_string_lossy()`, and `src/sysui.rs:50` and
`:60` pass `display()` strings to the system opener. On Linux a file name that is not valid UTF-8
comes back with `�` and no longer opens.

**Fix:** pass `p.as_os_str()` to `Command::arg`. For the JSON list, store such paths as bytes
(`std::os::unix::ffi::OsStrExt::as_bytes`, base64) or skip them, and keep `to_string_lossy` only
for display.

### - [ ] 12. Clippy findings (Low)

A clippy run on Linux finds 440 lints in the project's own code. Most are style
(`collapsible_if` 201, `borrow_deref_ref` 86). Worth a look:

- `clippy::neg_cmp_op_on_partial_ord` (8, e.g. `src/engine.rs:586`): `!(a < b)` is true when a
  value is NaN. Check each one means that; write `a.partial_cmp(&b) != Some(Less)` or test
  `is_nan()` explicitly.
- `dead_code` (8, `src/assoc.rs`): Windows-only code compiled on Linux. Put it under
  `#[cfg(windows)]` so the other builds don't carry it.
- `clippy::manual_clamp` (2), `clippy::int_plus_one`, `clippy::excessive_precision`: small, check
  each.

The full list with locations is in the issue "Automated review: fix list".
`cargo clippy --fix --allow-dirty` applies the mechanical ones; run the tests after.
