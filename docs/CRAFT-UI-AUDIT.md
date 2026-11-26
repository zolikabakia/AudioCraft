# craft-libs UI crates: audit (no migration)

**(2026-11-26, out of date in one way:** the "Can AudioCraft build them?" answer below no
longer holds — the missing crates and the storytold forks are in the machine's Cargo cache,
and AudioCraft itself now builds against the fork and runs the craft-ui runtime; see
`docs/CRAFT-LIBS.md` step 7. The look/structure comparison of the panels is still accurate.**)**

An audit of `craft-ui-shell`, `craft-ui-panels`, `craft-ui-widgets` and `craft-ui-canvas`, from
the local copy of craft-libs at `1f5cb949424dbf482ab38015f4a4bcabe888db9f` (see
`docs/CRAFT-LIBS.md`). Nothing in AudioCraft was changed for it.

## The crates

| Crate | What it is | Size | Tests |
|---|---|---|---|
| `craft-ui-shell` | the app shell and title bar, an eframe entry point (wgpu renderer) | 7.6k lines | no unit tests in `src`; 32 files under `tests/` (screen tests, behind the `screen-testing` feature) |
| `craft-ui-panels` | sections, dialogs, docking, rails | 23.6k lines | none in `src`; 34 files under `tests/` |
| `craft-ui-widgets` | buttons, choices, fields, lists, menus, pickers, tabs, tables, bars, value drag | 50.2k lines | none in `src`; 164 files under `tests/` |
| `craft-ui-canvas` | an image-editor canvas: tools, rulers, navigator, scrollbars, crop and rotate, full-window dialogs | 23.9k lines | none in `src`; 30 files under `tests/` |

## Can AudioCraft build them?

Not today, for three reasons.

- **Missing crates.** All four depend on `craft-i18n`, `craft-keymap`, `craft-host`, `craft-theme`
  and `craft-behavior`. Through `craft-i18n` they need crates (`fixed_decimal` and others) that
  are not in this computer's Cargo cache. A test build of each, with `--offline`, stops on
  `fixed_decimal`. Getting them means downloading, which is not done here.
- **egui fork.** craft-libs builds against `storytold/egui` at `b9770908…` through a `[patch]` in
  its workspace. A `[patch]` applies only in the workspace that declares it, so AudioCraft would
  compile them against crates.io egui 0.37. `craft-keymap` (which all four use) says it relies on
  `RawInput` fields only the fork has. Expect compile errors, or AudioCraft adopting the fork,
  which changes its egui for every panel.
- **Renderer.** `craft-ui-shell`'s eframe uses `wgpu`, where AudioCraft runs eframe on `glow`
  (OpenGL), which its screenshots and the docked plug-in windows rely on.

The toolchain is not the obstacle. craft-libs needs Rust 1.95 or newer, and this machine has 1.99.1.

## Against AudioCraft's own UI

| AudioCraft | craft-libs counterpart | Fit |
|---|---|---|
| `dock.rs`, `layout.rs`, `workspace.rs`: Audition-style panel groups, workspaces, drag-to-dock, panels that stay usable at any width | `craft-ui-panels::docking`, `rails`, `sections` | A different docking model and look. AudioCraft's workspaces (Default, Edit Audio to Video, Radio Production) and the saved layouts would need rewriting. |
| `theme.rs`: the colours, many colour themes, `RSlider`, `icon_button`, `dialog_button`, Lucide icons drawn in code | `craft-ui-widgets` with `craft-theme` tokens | Every control would change look and size. AudioCraft matches the reference picture with its own widgets. |
| `ui_multi.rs`, `ui_wave.rs`, `spectral.rs`: timeline, clips, envelopes and keyframes, waveform and spectral views, snapping, the pre-render gauge | `craft-ui-canvas` | An image canvas (raster, crop, rotate, rulers), not a timeline. Only small parts touch: rulers, scrollbars, snapping, a navigator. The audio views are AudioCraft's own and stay. |
| `menus.rs`, `menus_more.rs`, `commands.rs` | `craft-menu`, `craft-keymap` | Discussed in step 3: needs the missing crates, and AudioCraft's commands and shortcuts are already one registry. |
| `prefs_ui.rs`, `dialogs.rs` | `craft-ui-panels::dialog`, widgets `form` | Possible later for single dialogs, once the crates build. |
| `panels.rs` (Files, Effects Rack, Markers, Properties, History, Levels, Selection/View) | `craft-ui-widgets` lists, tables, tabs | Same as `theme.rs`: a different look. |

## Risk

The UI crates have no unit tests. Their checks are screen tests, which AudioCraft could not
run here. AudioCraft's own UI checks are its harness tests (`tests_app.rs`, frame by frame,
pointer and keyboard) and the screenshot compared with the reference picture. A migration would
change what those screenshots show and need new harness tests panel by panel.

## Verdict

No migration now. To make one possible:

1. Get the missing crates into the cache, which needs a download the person approves.
2. Decide on the storytold egui fork.
3. Let craft-ui-shell run on glow.

After that, the lowest-risk start would be a single self-contained dialog (for example New
Audio File) built from `craft-ui-panels::dialog` and `craft-ui-widgets::form`, checked by
screenshot and harness tests, before anything structural (docking, theme, canvas).
