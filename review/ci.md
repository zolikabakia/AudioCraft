# Code review findings: CI

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 159. Published release downloads are replaced by builds of later code (High)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: the build workflow runs the tests and the release needs them as well as every build. Test: none (workflow)
- **Fixed:** 2026-12-04, commit `ff4c6c64`: the release job runs only when every build succeeded and never touches a version already released; tests do not run in CI yet (item 4). Test: none (workflow)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`.github/workflows/build.yml:153`: every push to main runs the release job, and when `v<version>`
already exists `gh release upload --clobber` overwrites its files, while the tag stays on the first
commit. After v0.23.1 is released, a later merge without a version bump (even one changing only
REVIEW.md) rebuilds and replaces the setup and the AppImage: the downloads no longer match the tagged
source (nor FFmpeg's LGPL corresponding-source note). With `if: !cancelled()` a release is also
published when a platform failed, and no tests run before publishing.

**Fix:** publish only when the tag does not exist yet (or only from a pushed `v*` tag), require every
build job and the tests job to succeed, never `--clobber` a published release. **Test:** dry-run the
workflow (act, or a fork) with an existing release `v$V`: the job skips the upload.

### - [x] 175. A clippy that cannot build reports an all-clear (Low)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the clippy step keeps its exit status; `review-report.py` says "clippy did not run" when cargo ended without `build-finished` (or failed with no compiler message), the job fails after uploading the report, and the issue is still updated. Test: checked by hand: an empty clippy.json gives "clippy did not run", a clean one "0 lint findings"
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 7, tests, build and startup)

`.github/workflows/review.yml:44`: `cargo clippy ... > clippy.json || true` drops the exit status; when
cargo fails before compiling (Cargo.lock out of date under `--locked`, a vendored crate missing)
`review-report.py` writes "0 lint findings (0 errors)", and the branch's fix-list issue hides the ~430
lints still there.

**Fix:** keep cargo's exit status; with a failure and no compiler messages write "clippy did not run" (as
the audit part does) and fail the step. **Test:** `review-report.py` on an empty `clippy.json` says "did
not run".

### - [x] 305. The fix-list issue no longer updates (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-06, branch `fix/review-items-5` (not committed yet): the issue step sets `GH_REPO: ${{ github.repository }}`. Test: the next push's run log
- **Found:** 2026-12-06, commit `8617e7b0` (second `/code-review` pass over the fourth fix batch, `ed255fa2..8617e7b0`)

`.github/workflows/review.yml:60`: the issue step moved to `publish-report`, which has no checkout and
no `GH_REPO`; `gh issue list/edit/create` then fails with "not a git repository" and `set -euo
pipefail` stops it (`close-deleted-branch` sets `GH_REPO` for this reason). Every push leaves
"Automated review: fix list (<branch>)" with its old content.

**Fix:** `GH_REPO: ${{ github.repository }}` in that step's env, or `-R "$GITHUB_REPOSITORY"`.
**Test:** a push updates its branch's issue (the run log shows the edit).
