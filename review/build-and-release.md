# Code review findings: Build and release

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 160. Uninstall probably leaves the AudioCraft folder (Medium, to confirm)

- **Status:** Fixed in part, see #314
- **Fixed:** 2026-12-05, commit `8617e7b0`: the finishing shell gets its exact command line (`raw_arg`). Test: `installer` test `uninstalling_removes_only_what_was_installed`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:192`: `Command::new("cmd").args(["/C", ... rmdir /S /Q \"{target}\"])` goes
through Rust's argument quoting, which escapes the inner quotes as `\"`; cmd does not understand that,
so `rmdir` gets a bad path and fails, unnoticed because the result is not checked. Uninstall reports
"AudioCraft was removed." while `%LOCALAPPDATA%\Programs\AudioCraft` stays with the program and FFmpeg.
Not confirmed by running an uninstall.

**Fix:** build the line with `CommandExt::raw_arg` (or delete the files from Rust and leave only the
final `rmdir` of the empty folder to the shell) and check the result. **Test:** assert the exact line
handed to cmd from a factored-out function; or, on Windows, uninstall a `--files-only` install in a temp
folder and check the folder is gone.

### - [x] 161. `--dir` installs uninstall the wrong folder; uninstall deletes user files (Medium)

- **Status:** Fixed in part, see #313
- **Fixed:** 2026-12-05, commit `8617e7b0`: the installer writes a list of what it installed; uninstall removes only that and the folder only when empty; the uninstall entry names the folder, and without --dir the uninstaller's own folder is used. Test: `installer` test `uninstalling_removes_only_what_was_installed`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`installer/src/main.rs:165`: UninstallString is `"uninstall.exe" --uninstall` without `--dir`, so an
install made with `--dir D:\AudioCraft` is uninstalled from `%LOCALAPPDATA%\Programs\AudioCraft` (or
removes a default install instead) and leaves the custom folder. `rmdir /S /Q` removes the whole folder,
user files included, whenever its path contains "audiocraft", although the prompt promises audio files
and sessions stay: `uninstall.exe --uninstall --dir D:\AudioCraft` deletes the sessions saved there.

**Fix:** register `--dir "<dir>"` in UninstallString or use `current_exe()`'s folder; delete only the
installed files (a manifest) and remove the folder only if empty. **Test:** a manifest-based remover in
a temp folder leaves an extra `my.sesx`; the registered UninstallString contains the `--dir` path.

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

### - [ ] 167. An unreadable payload file is packed empty (Low)

- **Status:** Open
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`installer/build.rs:72`: `fs::read(&p).unwrap_or_default()` turns any read error (antivirus lock,
permissions) into an empty file with a recorded size of 0, so the installer installs a 0-byte
`audiocraft.exe` that Windows refuses to start.

**Fix:** fail the build with the path; refuse a payload without `audiocraft.exe`. **Test:** packing,
moved into a function returning Result, gives Err for a folder with an unreadable entry.

### - [x] 168. Packages ship without third-party licence notices (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `scripts/third-party-licenses.py` writes THIRD-PARTY-LICENSES.txt (every crate in Cargo.lock with its licence and texts, the vendored notices, the standard MIT and Apache texts); every package script copies it. Test: `tests_review::item168_packages_carry_every_crates_licence`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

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

### - [x] 179. The AppImage tools have no recorded source, hash or full licence (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: `tools/appimage/SOURCE.md` records where the tools come from, their SHA-256 and the runtime's parts and licences (libfuse LGPL 2.1 and others); `build-appimage.sh` checks `SHA256SUMS` first and puts the list in the AppImage; README corrected. Test: `tests_review::item179_the_appimage_tools_are_checked`
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`tools/appimage/runtime-x86_64` and `appimagetool-x86_64.AppImage` are committed without a version,
download URL or SHA-256, so nobody can check they are the official release, and `build-appimage.sh` uses
them unchecked. README.md:429 calls both MIT, but the type-2 runtime, which starts every shipped
AppImage, embeds libfuse (LGPL-2.1) and squashfuse/zstd/zlib, which need their notices. AGENTS.md: any
added asset needs a clear licence and an attribution in README.md.

**Fix:** `tools/appimage/SOURCE.md` with release tag, URLs and hashes; `build-appimage.sh` checks the
hashes; list the runtime's components and licences in README and in the AppImage. **Test:**
`build-appimage.sh` fails when `sha256sum -c tools/appimage/SHA256SUMS` fails.

### - [ ] 180. `build.rs` can keep a stale FFmpeg (Low)

- **Status:** Open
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

### - [ ] 313. Uninstall list can reach outside the install folder (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`installer/src/main.rs:241`: `remove_installed` rejects `..` and absolute paths, but on Windows
`/Users/me/Documents/song.sesx` and `D:x` are not absolute; `dir.join` gives `C:\Users\...` or `D:x`,
and that file is removed.

**Fix:** accept only lines whose components are all `Component::Normal`, and check
`p.starts_with(dir)` before `remove_file`. **Test:** a list with a root-relative line removes nothing outside.

### - [ ] 314. A `--dir` with a trailing backslash cannot be uninstalled (Low)

- **Status:** Open
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`installer/src/main.rs:197`: the registry stores `--dir "{dir}"`; with a trailing backslash `\"` reads
as an escaped quote, so the argument becomes `C:\Apps\AudioCraft"`. That folder has no `audiocraft.exe`:
uninstall removes the key and shortcuts, returns Ok and leaves all files.

**Fix:** strip trailing separators from `dir` before writing it, or double the trailing backslash.
**Test:** the stored command for `C:\Apps\AudioCraft\` parses back to that folder.
