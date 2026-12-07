# Code review findings: Build and release

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 166. The Windows installer script can pack an old AudioCraft (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the script takes the release from CARGO_TARGET_DIR when set and checks the FFmpeg hash before packing. Test: none (script)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`scripts/build-windows-installer.py:20`: `REL` is fixed at `target/release`, but `cargo build --release`
writes to `$CARGO_TARGET_DIR` when set (the Linux and macOS scripts honour it); the script then packs
whatever older `audiocraft.exe` is in `target/release` and prints "Windows installer ready". The local
`vendor/ffmpeg/bin/ffmpeg.exe` is packed without checking its hash against NOTICE.md.

**Fix:** take the target folder from `CARGO_TARGET_DIR` (or `cargo metadata`'s `target_directory`);
check the FFmpeg hash before packing. **Test:** `main()` with `CARGO_TARGET_DIR` at a temp folder holding
a fake exe copies the payload from there.

### - [x] 167. An unreadable payload file is packed empty (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the installer's build stops with the path when a payload file can't be read, and when the payload has no audiocraft.exe. Test: none (a build script; the installer's tests build it)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`installer/build.rs:72`: `fs::read(&p).unwrap_or_default()` turns any read error (antivirus lock,
permissions) into an empty file with a recorded size of 0, so the installer installs a 0-byte
`audiocraft.exe` that Windows refuses to start.

**Fix:** fail the build with the path; refuse a payload without `audiocraft.exe`. **Test:** packing,
moved into a function returning Result, gives Err for a folder with an unreadable entry.

### - [ ] 169. The Linux cross build fails on a clean machine (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`scripts/build-linux-cross.py:44` reads ALSA function names from
`~/.cargo/registry/src/*/alsa-sys-*`, but this repository replaces crates.io with `vendor/crates`, so the
registry never holds alsa-sys: a fresh clone stops with "run `cargo fetch` first", which doesn't help;
a machine with another project's alsa-sys uses that version's list. It also reads from outside the
folder, against build-files.txt.

**Fix:** glob `vendor/crates/alsa-sys*/src/generated.rs`; add `--offline` to the zigbuild call.
**Test:** `alsa_functions()` with `CARGO_HOME` at an empty temp folder returns a non-empty list.

### - [x] 180. `build.rs` can keep a stale FFmpeg (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): `build.rs` reruns for both FFmpeg names and copies when the bytes differ, not only the size (`src/buildcopy.rs`, shared with the tests). Test: `tests_review::item180_same_size_other_bytes_is_copied`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`build.rs:69` asks to rerun only for `vendor/ffmpeg/bin/ffmpeg.exe`, but on Linux and macOS copies
`vendor/ffmpeg/bin/ffmpeg`; `copy_if_changed` compares sizes only, so a new build of the same size never
replaces the old one in the build folder, and dev runs and tests keep the old FFmpeg.

**Fix:** rerun-if-changed for the name actually used; compare modification time or a hash as well.
**Test:** `copy_if_changed` with two equal-size files of different content updates the target.

### - [x] 200. The fix batch did not raise the version or add a CHANGELOG entry (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: every fix round since raises PATCH with a CHANGELOG entry (0.23.2 to 0.23.11). Test: none (process)
- **Found:** 2026-12-04, commit `35c0fe88` (round 2, `/code-review` of part 2, network)
- **Re-checked:** 2026-12-04, still present: the second fix batch (`ff4c6c64`) also left 0.23.1 and no CHANGELOG entry

`Cargo.toml:3`: `e1bd92e8` changed some 24 files but `version` is still 0.23.1 and CHANGELOG.md's newest
entry is 0.23.1. AGENTS.md: "a round of fixes raises PATCH. Add an entry to `CHANGELOG.md` in the same
change." Builds before and after the security fixes report the same version, so bug reports can't tell
them apart (and CI does not publish the fixes, item 159).

**Fix:** raise to 0.23.2 with an entry listing the fixed items. **Test:** none (a check that the version
differs from the last release tag when `src/` changed would catch it).

### - [x] 313. Uninstall list can reach outside the install folder (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the uninstaller accepts only list lines made of plain names inside the folder (`inside`). Test: `installer: tests::a_damaged_list_never_leaves_the_folder`
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`installer/src/main.rs:241`: `remove_installed` rejects `..` and absolute paths, but on Windows
`/Users/me/Documents/song.sesx` and `D:x` are not absolute; `dir.join` gives `C:\Users\...` or `D:x`,
and that file is removed.

**Fix:** accept only lines whose components are all `Component::Normal`, and check
`p.starts_with(dir)` before `remove_file`. **Test:** a list with a root-relative line removes nothing outside.

### - [x] 314. A `--dir` with a trailing backslash cannot be uninstalled (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the stored uninstall command quotes the folder as Windows reads it back (`arg_quote` doubles trailing backslashes). Test: `installer: tests::the_stored_folder_reads_back`
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`installer/src/main.rs:197`: the registry stores `--dir "{dir}"`; with a trailing backslash `\"` reads
as an escaped quote, so the argument becomes `C:\Apps\AudioCraft"`. That folder has no `audiocraft.exe`:
uninstall removes the key and shortcuts, returns Ok and leaves all files.

**Fix:** strip trailing separators from `dir` before writing it, or double the trailing backslash.
**Test:** the stored command for `C:\Apps\AudioCraft\` parses back to that folder.
