# Changelog

AudioCraft's version is `0.MINOR.PATCH`. The only place it is set is `version` in
`Cargo.toml`, and it shows in Help > About and through `audiocraft --version`.

- A round that adds or changes features raises MINOR (0.9.0 → 0.10.0) and sets PATCH back to 0.
- A round of fixes only raises PATCH (0.9.0 → 0.9.1).
- 1.0.0 comes when AudioCraft is declared ready; until then every version starts with 0.

Each version gets an entry here, newest first.

## 0.9.0 (2026-11-29)

The first numbered version. It holds everything up to now. These are the latest changes.

### Added
- Version numbering: `audiocraft --version`; the About box shows the real version (it said 1.0).
- Save from the File menu writes a long recording (over a minute) in the background, with a
  progress window, so the window never freezes on it.
- Export, Mixdown to File and Mixdown to New File:
  - They run in the background, with a progress window and Cancel.
  - Each track renders on its own processor core.
- Preferences > Effects:
  - "Use several processor cores" and "Most cores to use".
  - Drawing through the graphics card's own interface (wgpu).
- Stretch and Pitch:
  - The playhead moves with the preview, and a click or scrub seeks.
  - The preview renders ahead and behind in 20 s pieces, so going back plays at once.
  - New Duration can be typed.
  - Interpret Sample Rate's new duration and pitch can be typed.
- `docs/EFFECTS_PERFORMANCE.md`: every built-in effect's speed.

### Changed
- Effects that are many times faster:
  - Convolution Reverb (the Cathedral room) and the FFT Filter.
  - The noise and reverb cleaners.
  - Pitch Correction, Phase Correction, the Graphic Phase Shifter and the Click Remover.
- Stretch and Pitch: a smoother stretch (a phase vocoder) that is 3–6× faster. The effect is
  heard during any playback, with no Preview buttons.
- The playback time and the Selection/View times keep a steady width.

### Fixed
- `audiocraft --help | head` (or `--inspect-session`, `--batch` into a closed pipe) crashed on
  Linux. It now stops quietly.
- Sliders that let go mid-drag, and the red "request_discard" warning while dragging.
- Space started the focused button instead of playback.

### Build
- Built and run natively on Fedora 44 with Fedora's own Rust (1.100). The cross-build from
  Windows works too.
- The folder holds everything its build reads: craft-libs is vendored in `vendor/craft-libs`, and
  the build runs offline.
- `scripts/check-build-files.py` checks that nothing is read from outside the folder, and
  `scripts/check-case.py` checks letter case in file names for Linux.
- `scripts/build-linux.sh`:
  - Checks the Rust version and the folder before building.
  - Installs only what the build needs.
  - Builds offline.
  - Works on a minimal Fedora.
- The packer's list (`build-files.txt`) now includes `packaging/`, which the Linux build uses, and
  this changelog. It also leaves out every build-output folder.
- No compiler warnings left.
