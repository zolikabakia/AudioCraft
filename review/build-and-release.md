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

### - [x] 169. The Linux cross build fails on a clean machine (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-07, branch `review/verify-low` (not committed yet): `alsa_functions` reads `vendor/crates/alsa-sys*/src/generated.rs` (never the cargo registry, nothing outside the folder), and the zigbuild call is `--offline`. Test: checked by hand: with `CARGO_HOME` at an empty folder it finds 1422 functions
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`scripts/build-linux-cross.py:44` reads ALSA function names from
`~/.cargo/registry/src/*/alsa-sys-*`, but this repository replaces crates.io with `vendor/crates`, so the
registry never holds alsa-sys: a fresh clone stops with "run `cargo fetch` first", which doesn't help;
a machine with another project's alsa-sys uses that version's list. It also reads from outside the
folder, against build-files.txt.

**Fix:** glob `vendor/crates/alsa-sys*/src/generated.rs`; add `--offline` to the zigbuild call.
**Test:** `alsa_functions()` with `CARGO_HOME` at an empty temp folder returns a non-empty list.
