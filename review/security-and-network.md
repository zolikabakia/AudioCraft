# Code review findings: Security and network

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [ ] 9. Access tokens do not come from the system's random source (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `76a2b79` (first reading of the code)
- **Re-checked:** 2026-12-04, still present (round 2, part 3)

`src/mcp.rs:422` (`new_token`, also used by `instance.rs` and for session ids) builds tokens from
`RandomState` hashes of the time and the process id. `RandomState`'s keys are random, so this is
hard to guess in practice, but it is not a cryptographic generator and it is not documented as
one.

**Fix:** `getrandom::fill(&mut [0u8; 32])` and hex-encode it (`getrandom` is already in
`vendor/crates`).

### - [x] 26. A planted `ffmpeg` is taken for the bundled one (High)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is items 191, 271 and 272. Test: see #272
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. Release builds look only beside the program, but the dev build keeps the old search (#192), macOS adds `Resources` above programs outside a bundle (#196), and the new `trusted()` check is wrong (#191). Round 2, part 2.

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

### - [x] 27. Tokens in files other accounts can read (Linux, macOS) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the preferences, their .bad copy and the hand-over file are written with `audio::write_private`: 0600 files in a 0700 folder on Unix, an older readable copy tightened first. Test: `tests_review::item27_token_files_are_private` (Unix; type-checked here)
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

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

### - [ ] 28. One slow connection holds the hand-over listener (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:119-139`: the listener answers one connection at a time, and the 2-second
`set_read_timeout` limits each read, not the request: a local program that sends a byte every
1.9 s holds the loop for as long as the 256 KB cap allows (days). Meanwhile every file opened from
outside starts a second AudioCraft (the new start gives up after 6 s). A stale `instance.json`
naming a port another program now uses also makes every start wait up to 6 s.

**Fix:** a deadline for the whole request (check `Instant` between reads, or read on a
short-lived thread per connection), and a smaller cap (a path list fits in far less than
256 KB). Test: a client that trickles bytes is dropped after the deadline and the next
hand-over is answered.

### - [ ] 29. Download a free decoder runs what it downloaded unchecked (Low)

- **Status:** Open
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

### - [x] 35. Opening a session contacts any server it names (Windows) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): on Windows a media path on a network share the session did not come from is never touched while opening (`library::foreign_share`): it shows as missing, for Relink Media. Test: `tests_review::item35_a_session_never_contacts_another_server`
- **Found:** 2026-12-03, commit `a09fb33` (part-by-part reading by hand)
- **Re-checked:** 2026-12-04, still present (round 2, part 4)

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

### - [x] 63. Guessed Unix folders let a planted decoder run on Windows (High)

- **Status:** Fixed
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-03, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The guessed Unix folders are left out on Windows and come after the bundled and downloaded copies, filtered by `trusted`. Its test covers a test-only helper, not `detect_decoder` (#199). Round 2, part 2.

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

### - [x] 64. A finished download keeps overriding the decoder choice (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): a finished download is taken as the choice once (`download_fresh`), so another choice sticks and the folders are not rescanned every frame. Test: none (preferences page)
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

### - [x] 65. Relative PATH entries search the working folder (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the rest (item 193) is fixed. Test: see #193
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-03, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. `system_dirs` keeps only absolute PATH entries, but the download runs `curl` and `tar` by bare name (#193) and a relative selected decoder path is still accepted (#197). Round 2, part 2.

`src/ffmpeg.rs:111`: `on_path` joins `exe_name()` to every PATH entry without checking it is
absolute; an empty entry (a trailing `;`, very common on Windows) gives the bare `ffmpeg.exe`, and
`find()` runs it through `usable()` (`:137`). With no bundled copy and no decoder chosen, AudioCraft
started from a folder holding a planted `ffmpeg.exe` runs it on an MP3 export or a video import:
item 26's working-folder case through another door.

**Fix:** skip entries where `!d.is_absolute()` in `system_dirs`. **Test:**
`system_dirs("windows", Some("C:\\a;;.;rel"))` returns only `C:\a`.

### - [ ] 66. The hand-over trusts whoever answers on the port (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:97`: after a crash `forget()` never runs and `instance.json` keeps a dead port. A
program of another local account listening there receives the token and the paths, answers "ok",
and the double-clicked files never open: the server never proves it is AudioCraft.

**Fix:** `listen()` writes a second, server-side secret and answers `ok <secret>`; `hand_over` accepts
only that, and checks the pid in the file is alive first. **Test:** a fake listener answering a plain
"ok" makes `hand_over` return false (info path as a parameter).

### - [ ] 67. Unbounded read of the hand-over answer (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:97`: `read_line` reads until a newline; the 6 s timeout limits each read, not the
total. A program on a stale port that streams bytes without a newline grows the new start's memory
until it aborts. The client-side twin of item 6.

**Fix:** read through `.take(16)` (the answer is "ok" or "no"). **Test:** a fake listener writing 1 MB
without a newline: `hand_over` returns false having read at most 16 bytes.

### - [x] 69. The decoder download has no time limit and no cancel (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): curl gets a connect timeout, a stall limit and https-only redirects, and the Video page has a Cancel that stops it. Test: none (needs a network)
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

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:116`: every AudioCraft started without files overwrites `instance.json`; when the
newest quits, `forget()` writes `{}` and the older one still open stops receiving files. The window
opens before `listen()` runs (`src/app.rs:1124`), so a second double-click meanwhile starts a second
AudioCraft.

**Fix:** in `listen()`, don't write when `instance.json` names a live pid that answers on its port;
write it earlier in startup, or hold a lock file or named mutex while starting. **Test:** with a fake
live instance recorded, `listen()` leaves the file unchanged.

### - [ ] 73. The 257th handed-over file vanishes (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:53`: `parse_request` keeps the first `MAX_PATHS` and still answers "ok", so the new
start exits and the rest never open.

**Fix:** `hand_over` starts normally for more than `MAX_PATHS` files, or the listener answers "no".
**Test:** a request with 300 paths is refused.

### - [ ] 74. A timed-out hand-over is opened anyway (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:129`: the paths are sent to the window even when writing "ok" fails because the
client gave up. With a slow connection ahead (item 28), a start times out after 6 s, opens its own
window, and the listener later reads its queued request and opens the file in the first window
too.

**Fix:** `tx.send` only when `write_all(b"ok\n")` succeeded, and drop requests accepted more than
`ANSWER` ago. **Test:** a client that sends a valid line and closes at once: the listener sends
nothing.

### - [ ] 75. The hand-over accept loop spins on errors (Low)

- **Status:** Open
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present (round 2, part 2)

`src/instance.rs:120`: `let Ok(mut s) = conn else { continue };` retries at once; a lasting error such
as EMFILE (file-descriptor limit) runs one core at 100 %, competing with the audio thread.

**Fix:** sleep about 100 ms on an error (and stop after a long run of them). **Test:** the loop as a
function over an iterator of `Result`s: 1000 errors take at least the backoff time.

### - [ ] 76. Decoders folder outside the user's own space (Low)

- **Status:** Fixed in part, see #194
- **Found:** 2026-12-03, commit `60a7cea5` (`/code-review` of part 2, network)
- **Re-checked:** 2026-12-03, still present
- **Fixed:** 2026-12-04, commit `e1bd92e8`. The base must be absolute and there is no fallback to the temporary folder, but nothing checks that the folder is private (#194). Round 2, part 2.

`src/ffmpeg.rs:142`: `install_root` accepts a relative `XDG_DATA_HOME`/`LOCALAPPDATA` (resolved
against the working folder; XDG says to ignore relative values) and, without `HOME`, falls back to
`temp_dir()`: `/tmp/AudioCraft/decoders`, shared by every account. Downloads are written and run
there, `installed()`/`detect_decoder` take any `ffmpeg` under it, and a planted `download.tar.xz`
symlink makes `curl -o` write over the victim's file.

**Fix:** ignore non-absolute values; without a private base, refuse to download and list nothing.
**Test:** with the environment as a parameter, a relative `XDG_DATA_HOME`, or no `HOME`/XDG, gives no
folder (or a private one), never under `temp_dir`.

### - [x] 135. Speech runs a `powershell.exe` from AudioCraft's folder (Windows) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): PowerShell runs from the system folder (`ffmpeg::system_program`, `GetSystemDirectoryW`). Test: `tests_review::item135_system_tools_run_by_full_path`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 5, effects)
- **Re-checked:** 2026-12-04, still present (round 2, part 5), `src/speech.rs:81`, `:202`; `ffmpeg::command` also runs a bare `powershell.exe`

`src/speech.rs:191` (and `installed_voices`, `:70`) start `powershell.exe` by bare name. The search
starts with AudioCraft's own folder; the real copy, in `System32\WindowsPowerShell\v1.0`, is reached
only through PATH. A portable AudioCraft unpacked into Downloads next to a planted `powershell.exe` runs
it, with the user's text on its command line, as soon as Generate Speech lists voices. Same family as
items 26 and 63.

**Fix:** build the absolute path from the system folder (`GetSystemDirectoryW` +
`WindowsPowerShell\v1.0\powershell.exe`). **Test:** a `powershell_path()` helper returns an absolute
path under the system root.

### - [x] 162. The installer runs a planted `powershell`, `reg` or `cmd` from its own folder (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): the installer runs PowerShell, reg and cmd from the system folder. Test: none (installer)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:89` (and `:107`, `:182`, `:192`) start `powershell`, `reg` and `cmd` by bare name;
the Windows search looks in the running program's folder first. The setup usually runs from Downloads,
where a drive-by download can leave a `powershell.exe` that then runs as the user. Same as item 135, for
the installer.

**Fix:** run them from the system folder (`GetSystemDirectoryW`), or make the shortcut through
`IShellLinkW` and write the registry through windows-sys. **Test:** the helper-path function returns
absolute paths under the system folder.

### - [x] 165. CI runs unpinned code while holding write tokens (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): actions pinned by commit SHA, the toolchain pinned (1.99.1), checkouts keep no credentials, workflows read-only by default; the FFmpeg mirror and the issue report run in small jobs of their own that build nothing (no actionlint check yet). Test: none (workflow)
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

### - [x] 191. The FFmpeg `trusted()` check refuses good decoders and passes some bad ones (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-04, commit `c11a0041`: the rest is item 271. Test: see #271
- **Fixed:** 2026-12-04, commit `ff4c6c64`: `trusted` uses the effective user id (libc), refuses links and checks every folder above; the program's own folder only refuses links. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix; not built here on Windows)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, review of the second fix batch (`ff4c6c64`): see #271

`src/ffmpeg.rs:114` (item 26's fix): `trusted()` takes the user's uid from the owner of `$HOME`, not
from the process; follows symlinks (`metadata`); checks only the file, not the folders above it; and now
runs on the bundled copy in the program's own folder. (a) An admin drags AudioCraft.app into
/Applications; a standard account runs it and `bundled_in` refuses
`Contents/Resources/vendor/ffmpeg/bin/ffmpeg` (owner neither root nor that account): MP3/AAC export
and video import fail with "No video decoder was found", a regression. (b) With HOME unset or owned by
someone else (`sudo -E`, sandboxes), only that owner's files pass. (c) In a debug build run from
`/tmp/x`, another account's symlink to a root-owned binary passes, and can be swapped between the check
and the run.

**Fix:** `libc::geteuid()`; refuse symlinks (`symlink_metadata`) or check every parent folder is owned
by the user or root and not writable by others; skip the owner check for the program's own folder.
**Test:** `trusted()` with a stand-in uid: a root- or admin-owned file in the program's folder passes, a
symlink fails, and HOME is not consulted.

### - [x] 192. The dev build keeps the unsafe FFmpeg search (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): a development build searches its own folder and the source folder it was built from, never the working folder or the folders above. Test: `tests_review::item192_dev_build_never_searches_the_working_folder`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/ffmpeg.rs:79`: item 26 is fixed only for release builds. With `debug_assertions` on (the dev
profile, which Cargo.toml calls the everyday build and README's `cargo build` makes), the search still
covers the working folder, five folders above the program and `CARGO_MANIFEST_DIR`, with no trust check
on Windows. A source build run from Downloads (holding an unpacked `vendor\ffmpeg\bin\ffmpeg.exe`),
or with another account's `F:\vendor\ffmpeg\bin\ffmpeg.exe`, runs that file on the first MP3
export. `ffmpeg::tests::bundled_decoder_is_found_and_runs` still passes only because of these roots
(item 178).

**Fix:** an explicit opt-in (`AUDIOCRAFT_DEV_FFMPEG_SEARCH` or a cargo feature) instead of
`cfg!(debug_assertions)`, or only `CARGO_MANIFEST_DIR` as a dev root. **Test:** without the opt-in, the
dev build's roots are exactly the program's own folder.

### - [x] 193. The decoder download runs `curl` and `tar` by bare name (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): curl and tar run by full path: the system folder on Windows, an absolute PATH entry elsewhere. Test: `tests_review::item135_system_tools_run_by_full_path`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/ffmpeg.rs:346` (and `tar` at `:359`): on Windows Rust's `Command` looks in the program's own folder
before System32; on Unix `posix_spawnp` treats an empty or relative PATH entry as the working folder,
and `system_dirs`' absolute-only filter (item 65's fix) does not apply here. A portable AudioCraft in
Downloads next to a drive-by `curl.exe` runs it on Download, then unpacks and runs its output as ffmpeg;
on Linux with `PATH=/usr/bin:` and a `tar` script in the start folder, that script runs. Same family as
items 135 and 162.

**Fix:** on Windows run `System32\curl.exe` and `tar.exe` (`GetSystemDirectoryW`); on Unix resolve
through `system_dirs` and run by absolute path. **Test:** the helper resolving the tools returns
absolute paths under the system folder (Windows) or an absolute PATH entry (Unix).

### - [ ] 194. The decoders folder is not checked to be private (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/ffmpeg.rs:202`: item 76's fix makes `install_root_from` require an absolute base, but not a private
one, and everything under it runs unchecked: `installed()` takes any `ffmpeg` up to three levels below
any subfolder (`:312`) and `detect_decoder` picks the first. With `XDG_DATA_HOME=/tmp/xdg` (sandboxes,
containers) or a mode-0777 `~/.local/share`, another account creates
`.../AudioCraft/decoders/x/bin/ffmpeg`; Preferences lists "x — installed" and Detect or Automatic video
import runs it.

**Fix:** create `AudioCraft/decoders` with mode 0700; refuse a base or `decoders` folder not owned by the
user or writable by others; apply `trusted()` to what `exe_below` returns. **Test:** with a
world-writable stand-in folder, `installed()` returns nothing.

### - [ ] 196. macOS searches `../Resources` outside a bundle (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/ffmpeg.rs:91`: `bundled_roots` adds `<parent of the program's folder>/Resources` for any program,
not only `X.app/Contents/MacOS`. A release `audiocraft` in `~/.cargo/bin` or `~/Downloads/ac/bin/`
searches `~/.cargo/Resources/vendor/ffmpeg/bin/ffmpeg` or `~/Downloads/ac/Resources/...`; a downloaded
folder with that layout is the user's, passes `trusted()`, and runs on the first export. A gap in item
26's fix.

**Fix:** add `Resources` only when the program's folder is `MacOS` inside `Contents`. **Test:**
`bundled_roots` for `/x/bin/audiocraft` has no `Resources` entry; for `/A.app/Contents/MacOS/audiocraft`
it has one.

### - [ ] 197. A relative selected decoder path is checked in one place and run from another (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/ffmpeg.rs:19`: a path typed in the "Other" box or from an imported settings file is checked with
`is_file()` against the working folder (`set_selected`, `ensure_decoder`), but `Command::new` with a bare
name searches PATH (Unix) or the program's and system folders (Windows), and a relative path with a
separator runs a file from the working folder: item 65's door again. With `video_decoder_exe =
"ffmpeg"`, Test Selected reports the PATH ffmpeg's version, not the file it checked.

**Fix:** accept only absolute paths in `set_selected`, `selected` and `video::ensure_decoder`. **Test:**
`set_selected("ffmpeg")` and `set_selected("bin/ffmpeg")` are refused.

### - [ ] 198. The hand-over accepts relative paths (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)

`src/instance.rs:47`: `parse_request` accepts any non-empty string, though a real sender always sends
absolute paths (`hand_over` makes them absolute, `:76`). A local program with the token (readable on
Unix, item 27) sends `"open":["x.sesx"]` and the running instance opens `x.sesx` from the folder it was
started in.

**Fix:** keep only `Path::is_absolute()` entries and answer "no" if none are left. **Test:**
`parse_request` with `["x.sesx", "/abs/y.sesx"]` keeps only the second.

### - [x] 229. Backups are named from the session's inner name (path traversal) (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): backups are named from the session file's own name, cleaned by `library::safe_file_stem`. Test: `tests_review::item229_backup_names_stay_in_their_folder`
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 4, files)

`src/app.rs:5932`: `stem = bare_name(&s.name)` keeps separators, `..` and a drive letter, and
`dir.join(format!("{prefix}{stamp}.acsession"))` follows them. A `.sesx` `<name>` of
`..\..\Desktop\pwn` gets `Desktop\pwn_backup_<stamp>.acsession` written after the first edit
(auto-save is on by default); a name with `:` makes an NTFS alternate stream the clean-up never sees.

**Fix:** name backups from the session file's own stem, or replace separators, `:` and forbidden
characters and refuse `.`/`..`. **Test:** `write_backup` with `s.name = "../../x"` writes only inside
`<session dir>/Backups`.

### - [x] 271. Homebrew's FFmpeg is refused as a symlink (item 191's fix) (Medium)

- **Status:** Fixed in part, see #287
- **Fixed:** 2026-12-04, commit `c11a0041`: `trusted_by` follows a link: the link's owner and folders, then the real file and every folder on its real path pass the owner and permission rules. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix; type-checked for Linux here)
- **Found:** 2026-12-04, commit `ff4c6c64` (`/code-review` of the second fix batch, `2f1e7276..ff4c6c64`)

`src/ffmpeg.rs:138`: the new `trusted_by` refuses any symlink; `detect_decoder` checks
`/opt/homebrew/bin` and `/usr/local/bin` with `trusted()`, and Homebrew's `bin/ffmpeg` is a link into
`Cellar`. A Mac with `brew install ffmpeg` and no bundled or downloaded copy now gets "No video
decoder was found" for video import.

**Fix:** resolve the link (`canonicalize`) and apply the owner and permission rules to the target
and every folder above it, instead of refusing links. **Test:** a link, owned by the user, to a
user-owned binary in a safe folder is trusted; a link into a world-writable folder is not.

### - [x] 287. FFmpeg trust check skips the middle links of a chain (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, branch `fix/review-items-4` (not committed yet): `trusted_by` walks a link chain one hop at a time and checks each link's owner and folders. Test: `tests_review::item191_trust_follows_the_process_not_home` (Unix; type-checked for Linux here)
- **Found:** 2026-12-05, commit `cb6a61cd` (`/code-review` of the third fix batch, `d4db9de9..cb6a61cd`)

`src/ffmpeg.rs:152`: item 271's fix checks the first link (owner and folders) and the fully resolved
target. `~/bin/ffmpeg` (the user's) points to `/tmp/x/ffmpeg`, a link owned by another account in a
world-writable folder, which points to a trusted file: both checks pass, and the other account can
repoint the middle link at any root-owned program, which AudioCraft then runs as its decoder.

**Fix:** walk the chain one `read_link` at a time and check each hop's owner and folders, or allow one
hop only. **Test:** a two-hop chain whose middle link is owned by another account is refused (Unix).
