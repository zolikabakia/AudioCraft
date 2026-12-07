# Code review findings: Interface

Each finding in this category, in full. The method, the review's progress and the Work list
of every finding are in [`REVIEW.md`](../REVIEW.md).

### - [x] 136. Diagnostics repairs or deletes in the wrong file (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: Diagnostics' results are kept with the file and audio they were found in and let go when either changes; Mark All sorts the markers. Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/dock.rs:2096`: the Diagnostics panel keeps its scan results (`diag_found`, frame ranges) in egui
memory, and only changing the Effect picker clears them; switching files or editing the scanned file
does not. Scan file A for silence, switch to file B, click Delete All: A's frame ranges are cut out of B
(in one undo step). The same happens after scanning A and then trimming its start. Mark All also
appends markers without sorting, so next/previous marker jump in the wrong order.

**Fix:** store the file id and the `data` pointer with the results; clear them (or disable
Repair/Delete/Mark All) when either changes; sort markers after Mark All. **Test:** scan a file, make
another file current, run the repair path: B is unchanged and the results list is empty.

### - [x] 137. Markers panel edits in Multitrack are never saved (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: a marker renamed, moved or removed in the Markers panel marks the session changed (and the undo safety net records it). Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:852`: removing (`markers.remove(i)`), renaming or retiming a marker writes into
`s.markers` without `s.touch()`, and `Session::unsaved()` is false unless `dirty` is set. Delete a marker
in a saved session and close AudioCraft: no Save Changes question, and the file still has the marker.

**Fix:** call `s.touch()` (and record an undo step, item 138) whenever a marker row changes or is
removed. **Test:** open a session, remove a marker through `markers_panel`'s path: `unsaved()` is true.

### - [x] 139. Showing the Properties panel changes the selected track and clip (Medium)

- **Status:** Fixed
- **Fixed:** 2026-12-05, commit `8617e7b0`: Height and Clip Gain are written back only when changed, in the ranges the other controls allow. Test: none (panel)
- **Found:** 2026-12-04, commit `60a7cea5` (`/code-review` of part 6, interface)

`src/panels.rs:967`: Track Height is written back every frame as `h.clamp(50, 220)`, while drag-resize
allows 40..600 (`src/ui_multi.rs:3718`); Clip Gain goes through `prop_number(.., -60..=24)`, which
writes back a clamped value even when nothing was typed, while gain dragging allows -96 dB and Clip Gain
Up +48 dB. A 400 px track snaps to 220 px (not marked changed); a clip at -80 dB jumps to -60 dB, 20 dB
louder, which the undo safety net records as an "Edit".

**Fix:** write back only when the field really changed, with the same ranges as the other controls.
**Test:** with height 400 and gain -80 dB, one run of the properties panel leaves both unchanged.
