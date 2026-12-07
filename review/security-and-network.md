# Code review findings: Security and network

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 29. Download a free decoder runs what it downloaded unchecked (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): a decoder download also fetches its publisher's checksum list (BtbN's `checksums.sha256`, gyan.dev's `.sha256`) and installs only when the archive's SHA-256 (`src/sha256.rs`) matches; it is unpacked into an empty staging folder and moved into place whole, so a wrong or partial download installs nothing, the old build stays, and the archive is removed on every path. Test: `tests_review::item29_a_download_must_match_its_checksum`, `sha256::tests::known_digests`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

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

### - [x] 64. A finished download keeps overriding the decoder choice (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a finished download is taken as the choice once (`download_fresh`), so another choice sticks and the folders are not rescanned every frame. Test: none (preferences page)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/prefs_ui.rs:1292`: `download_status` keeps "Installed ..." for good (nothing clears it,
`src/extras.rs:957`), so on every frame this branch sets `decoder_list = None` (a rescan of the
decoders folder three levels deep and every PATH folder, on the UI thread) and writes the downloaded
exe back into `p.video_decoder_exe`. Picking Automatic or another decoder snaps back, and OK saves
the downloaded one; a PATH with a network folder stalls each repaint.

**Fix:** apply the status once (a one-time flag, or clear `download_status` after applying it).
**Test:** with "Installed X" set and the Video page open, click Automatic and run two frames:
`video_decoder_exe` stays empty and the list is scanned at most once.

### - [x] 69. The decoder download has no time limit and no cancel (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: curl gets a connect timeout, a stall limit and https-only redirects, and the Video page has a Cancel that stops it. Test: none (needs a network)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/ffmpeg.rs:285`: curl runs without `--connect-timeout`, `--max-time` or `--speed-limit`/
`--speed-time`, and there is no Cancel; `decoder_download_start` returns early while a download is
running, so after Wi-Fi drops or a captive portal holds the connection, no download can start until
AudioCraft restarts. curl also follows redirects to any protocol, plain http included.

**Fix:** `--connect-timeout 20 --speed-limit 1024 --speed-time 60 --proto =https --proto-redir =https`,
and a Cancel that kills the child. **Test:** a local listener that accepts and never answers (URL as a
parameter): `download` returns an error within the limit.

### - [ ] 72. The newest instance takes and then clears the hand-over record (Low)

- **Status:** Fixed in part
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `listen` leaves `instance.json` to an AudioCraft recorded there that is running and answers as itself (`claim` asks it with a ping), so the newest start never takes the files from an older window or clears its record; still open: the window opens before `listen`, so a second double-click in that moment starts another AudioCraft. Test: `instance::tests::a_live_instance_keeps_its_record`
- **Note:** 2026-12-07 13:03 UTC: the fixed part is proven by its test (passes); the part still open stays.
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:116`: every AudioCraft started without files overwrites `instance.json`; when the
newest quits, `forget()` writes `{}` and the older one still open stops receiving files. The window
opens before `listen()` runs (`src/app.rs:1124`), so a second double-click meanwhile starts a second
AudioCraft.

**Fix:** in `listen()`, don't write when `instance.json` names a live pid that answers on its port;
write it earlier in startup, or hold a lock file or named mutex while starting. **Test:** with a fake
live instance recorded, `listen()` leaves the file unchanged.

### - [x] 75. The hand-over accept loop spins on errors (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): an accept error waits 100 ms (and the loop ends after a minute of them). Test: none (needs a failing accept)
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:120`: `let Ok(mut s) = conn else { continue };` retries at once; a lasting error such
as EMFILE (file-descriptor limit) runs one core at 100 %, competing with the audio thread.

**Fix:** sleep about 100 ms on an error (and stop after a long run of them). **Test:** the loop as a
function over an iterator of `Result`s: 1000 errors take at least the backoff time.

### - [x] 162. The installer runs a planted `powershell`, `reg` or `cmd` from its own folder (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the installer runs PowerShell, reg and cmd from the system folder. Test: none (installer)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:89` (and `:107`, `:182`, `:192`) start `powershell`, `reg` and `cmd` by bare name;
the Windows search looks in the running program's folder first. The setup usually runs from Downloads,
where a drive-by download can leave a `powershell.exe` that then runs as the user. Same as item 135, for
the installer.

**Fix:** run them from the system folder (`GetSystemDirectoryW`), or make the shortcut through
`IShellLinkW` and write the registry through windows-sys. **Test:** the helper-path function returns
absolute paths under the system folder.

### - [x] 165. CI runs unpinned code while holding write tokens (Medium)

- **Status:** Fixed in part, see #305
- **Fixed:** 2026-12-05, commit `8617e7b0`: actions pinned by commit SHA, the toolchain pinned (1.99.1), checkouts keep no credentials, workflows read-only by default; the FFmpeg mirror and the issue report run in small jobs of their own that build nothing (no actionlint check yet). Test: none (workflow)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`.github/workflows/build.yml:74`: actions are referenced by moving tags (`actions/checkout@v4`,
`dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `taiki-e/install-action@v2`) and the toolchain
is whatever `stable` is that day (no `rust-toolchain.toml`), so release builds can't be reproduced. The
Windows job has `contents: write` and checkout leaves the token in `.git/config` while every vendored
crate's build script runs; `review.yml`'s jobs hold `issues: write`. A retagged action or any `build.rs`
can read the token and replace release assets or the FFmpeg mirror.

**Fix:** pin actions by commit SHA, pin the toolchain, `persist-credentials: false`, and move the mirror
upload into a small job that alone has `contents: write`. **Test:** actionlint/zizmor in the Review
workflow fails on unpinned `uses:` and persisted credentials in a job with write permissions.
