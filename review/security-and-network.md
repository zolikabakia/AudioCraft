# Code review findings: Security and network

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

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
