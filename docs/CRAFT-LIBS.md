# craft-libs in AudioCraft

AudioCraft uses crates from **craft-libs** (storytold/craft-libs, © 2026 ArtCraft Team and the
craft-libs contributors, MIT OR Apache-2.0). craft-libs has no stable API or release tag for
these crates yet, so the exact source is recorded here.

| | |
|---|---|
| Source | `vendor/craft-libs`: the whole craft-libs repository at that commit (its workspace `Cargo.toml`, licences, `crates/`, `vendor/`, docs and design files), without its `.git` folder, fetched from github.com/storytold/craft-libs |
| Commit | `9a8bdc583807628fa0502dbe5f7becd07b5023c5` (main, 2026-12-31; before it `5e1c6624`, 2026-12-24, `2c4ea92c`, 2026-12-22, `d3625865`, 2026-12-13, and `1f5cb949`, 2026-11-25) |
| Forks it pins | `storytold/egui` at `1934b1694837761c72bc078cf4ea737ff24d76aa` and `storytold/winit` at `b760984a9ed185e0ad3458b5f958f03a05a4cc61`; AudioCraft's `[patch.crates-io]` uses the same (move them together) |
| How it is linked | Cargo `path` dependencies. The crates inherit `version`, `edition`, `license`, `rust-version`, `lints` and some dependency versions from the craft-libs workspace `Cargo.toml`. Cargo resolves those from the craft-libs folder, so the folder must stay whole. |
| Rust | craft-libs needs 1.95 or newer (this machine: 1.99.1) |

**Portability:** everything the build reads is inside this folder. craft-libs is in
`vendor/craft-libs`, and the other crates are in `vendor/crates`, where `.cargo/config.toml`
points Cargo for an offline build. A copy of `app/` (the Linux machine, another clone, the
packaged folder) builds on its own with `cargo build --offline`. To move to a newer craft-libs,
copy the new workspace over `vendor/craft-libs` (keep it whole: the crates inherit from its
`Cargo.toml`), record the commit above, set the egui and winit revisions in AudioCraft's
`[patch.crates-io]` and `.cargo/config.toml` to the ones its workspace `[patch.crates-io]` pins,
name there each of its patched copies (`vendor/craft-libs/vendor/...`) that AudioCraft's build
contains (`scripts/check-build-files.py` says which one is missing), and run `cargo vendor vendor/crates` once (it needs the internet) so that
`cargo build --offline --locked` works. `scripts/check-build-files.py` lists any path the
build reads outside the folder.

## Crates used

| Crate | Features | Replaces | Step |
|---|---|---|---|
| `craft-audio` (and `craft-media`, `craft-xml` through it) | `decode`, `lossless-encode` | hound (reading and writing WAV), symphonia (direct use), flacenc | 1 |
| `craft-audio-dsp` | none | the RBJ biquad designs inside `vendor/soundcraft-dsp` | 2 |
| `craft-xml` | none | roxmltree (reading `.sesx` sessions) | 3 |
| `craft-atomic` | none | AudioCraft's own temp-file-and-rename in `audio::write_atomic` | 3 |
| `craft-media` | `isobmff`, `matroska`, `avi`, `mpegts`, `ogg` | the bundled FFmpeg: reading videos (MP4/MOV/3GP, Matroska/WebM, AVI, MPEG-TS/PS, Ogg) and writing Export Video with Mix and M4A | task 1 |
| `craft-video` | `h264-decode`, `hevc-decode`, `vp8-decode`, `vp9-decode`, `av1-decode`, `mpeg2-decode`, `prores`, `dnx`, `mjpeg`, `ffv1`, `theora-decode`, `threads` | the bundled FFmpeg: video pictures | task 1 |
| `craft-audio` | `encode`, `flac-decode` (added) | the bundled FFmpeg: the sound of videos, MP3 and AAC export | task 1 |

`craft-audio`'s `decode` still brings in symphonia 0.6.1 (MPL-2.0) itself, for FLAC, Vorbis and
CAF. hound remains a dev-dependency: some tests write WAV files with it as an independent writer.

## Behaviour changes, step 1 (audio files)

- Every sample of WAV (8, 16, 24 and 32-bit integer, 32-bit float), AIFF and FLAC files is read
  and written as before. `src/tests_codec.rs` and `audio::codec_tests` pin that: exact
  round-trips with and without dither, and the fixtures in `tests/fixtures`.
- The FLAC writer used before (flacenc) padded the last 4096-frame block with silence, so a
  saved FLAC grew by up to 4095 frames of silence. craft-audio writes the exact length.
- WAV headers are now the plain `WAVE_FORMAT_PCM` header for every integer depth and channel
  count. hound wrote `WAVE_FORMAT_EXTENSIBLE` above 16 bits or 2 channels. The sample data is
  the same bytes.
- AAC in M4A/MP4 and Opus/Vorbis in Matroska decode to their presentation length: the encoder's
  start-up delay (priming) is trimmed, so they line up with the original. symphonia kept about
  1500 extra frames at the start of the AAC fixture.
- CAF files open. They were in the list of audio types but symphonia, as the app used it, had no
  CAF reader.
- A decoding error part-way through a file ends the file there (as before). A failed read skips
  its packet (up to 64 times).

## Not used, and why

- `craft-audio`'s `peaks`: AudioCraft's waveform overview (`audio::Peaks`) rounds a range out to
  whole blocks, which is what the waveform draws and what the media cache (`peakcache.rs`) stores.
  craft-audio's `peaks::Peaks` answers exact ranges with another block layout (32 × 4ⁿ). Switching
  would change the drawn waveform and every cache file, so the app keeps its own.
- `probe.rs` is the plug-in probe (`--probe-plugin`); it has no audio-file or media code for
  `craft-audio` or `craft-media` to replace.
- The AIFF writer stays AudioCraft's own (it handles 8-bit, which craft-audio's `BitDepth` has
  no value for, and it is a few lines with no dependency).

## Step 2: vendor/soundcraft-dsp and FFT

`tests/golden/builtin-effects.json` holds the output of every built-in effect and instrument
(30 of them, at default and moved parameters), recorded before this step from the code AudioCraft
shipped. `src/tests_dsp_golden.rs` compares against it (float tolerance 2·10⁻⁴). A deliberate
mistake (one filter shape swapped) makes it fail, so it would catch a change in sound.

| soundcraft-dsp module | Used by AudioCraft? | craft-audio-dsp | Done |
|---|---|---|---|
| `biquad` | yes (EQs, dynamics, drums, reverbs, saturator) | `biquad`: same RBJ formulas, but f64 state, other input clamps and no first-order sections | second-order coefficient design now calls `craft_audio_dsp::biquad::Coeffs::design`, with the inputs clamped as before. The f32 coefficients, the filter state and the first-order low/high-pass stay local. Golden outputs unchanged. |
| `pan` | no | `pan` (same API; NaN pan and a height-speaker fallback behave differently) | removed (unused) |
| `offline` | no (only an unused `FadeShape` re-export) | `offline` (smaller, other API) | removed (unused); it was one of the two rustfft users in the crate |
| `meter` | no | `loudness` | removed (unused) |
| `spectrum` | no | none | removed (unused); the other rustfft user |
| `pitch_detect` | no | none | removed (unused) |
| `osc` | yes (synth, signal generator) | `generator::Oscillator`: the triangle has PolyBLAMP-rounded corners and the noise comes from another generator, so the synth and generator would sound different | kept |
| `params`, `util` | yes (every plug-in) | the matching parts (`ParamValues`, `Smoothed`, flush helpers) are `pub(crate)` | kept |
| `plugins/*` (30 effects and instruments) | yes, by id, saved in sessions | other effect ids and parameters. The shared names differ: `maximizer` has no `threshold`, adds `true_peak`, other ceiling range and defaults; `dither` takes bits/noise shaping; `signal_generator` has the same parameters but the different oscillator. The others (`compressor`, `phaser`, `flanger`, `pitch_shifter`, `invert`) are other designs with other parameters. | kept |

`vendor/soundcraft-dsp` therefore stays, smaller (five modules fewer and no rustfft) and with
its filter designs from craft-audio-dsp. It cannot be deleted while the 30 effects are its own.

**rustfft in the app** (`dsp.rs`, `spectral.rs`, `fx2.rs`, `fx3.rs`, `tract.rs`): craft-audio-dsp
has an FFT, but it is `pub(crate) mod fft`, not part of its API. Its FFT-based effects (FFT
filter, denoise, de-reverb and others) are other designs than AudioCraft's spectral display,
noise reduction, FFT filter and vocal tract. Replacing them would change the sound and the
display, so rustfft stays a direct dependency. If craft-audio-dsp makes `fft` public, the five
files could switch to it.

## Step 3: sessions, safe saving, and the other crates

**`.sesx` reading** (`sesx.rs`) uses craft-xml instead of roxmltree, as a strict read with local
names, matched without regard to letter case as before. Regression tests written first, against
roxmltree:

- `tests/fixtures/rich.sesx`: a session AudioCraft exported (effect rack, track settings, fades,
  envelopes, markers, odd characters), edited by hand to add a byte-order mark, comments, a
  character reference, CDATA, a track in other letter case and spaces around a number.
  `tests/golden/rich-sesx.json` is what roxmltree's reader made of it. craft-xml's reader gives
  the same.
- Damaged files (truncated, a mismatched end tag, two roots, an unknown entity, not XML, empty)
  are refused with a message, as before.

Differences that remain: roxmltree expanded entities that a DOCTYPE declared, while craft-xml
never processes a DTD, so such a file is now refused. Audition's sessions declare none. A UTF-16
file still fails, as before, because the file is read as UTF-8 text first.

**Safe saving** (`audio::write_atomic`, used by every save) calls `craft_atomic::atomic_write`. It
stages, flushes and renames as before, and adds retries when Windows reports the new file
locked, plus writing through symlinks. The staging file is now named `.<name>.<pid>-<n>.craft_tmp`
instead of `.<name>.<pid>.tmp`. A regression test (`saving_replaces_a_file_whole_or_not_at_all`)
written first checks:

- a replaced file holds the new bytes;
- no staging file is left beside it;
- a missing folder or a folder in the way is an error naming the file.

**Evaluated, not adopted:**

| Crate | Why not |
|---|---|
| `craft-settings` | Needs crates that are not on this computer (`fixed_decimal`, through craft-i18n), and downloading is not done. It would also move the preferences from `preferences.json` to its `config.toml` layout, a different file in another format. |
| `craft-keymap` | Needs the same missing crates. AudioCraft's shortcuts are command ids in `commands.rs` with handling in `layout.rs`; a move is a UI change, not a swap. |
| `craft-menu` | Needs the same missing crates, and craft-ui and craft-window: a different menu system (with native macOS menus). |
| `craft-dialogs` | Needs the same missing crates, and pins rfd 0.17.2 where AudioCraft uses 0.18 (two copies). Its dialogs are queued and answered a frame later, while AudioCraft's file dialogs answer at once. |
| `craft-theme` | Builds, but it is a different theme model (seeds, tokens, contrast rules). AudioCraft's look comes from `theme.rs` and its own themes; switching would change every colour. |
| `craft-mcp-server` | Builds, but speaks MCP up to 2025-06-18 over stdio only. AudioCraft's MCP is 2025-11-25 over HTTP with sessions, the stdio bridge, permission levels and Allow/Deny. Using it would take features away. |

## Step 6 (2026-11-26): FFT and built-in effects

The person asked for the app to be on craft-libs throughout, accepting changes in sound.

- **FFT**: `vendor/craft-audio-dsp` is a copy of craft-audio-dsp with its `fft` module public
  (`VENDORED.md`). `src/fft.rs` wraps it for the spectral display, noise reduction, FFT filter,
  convolution and vocal tract. rustfft is a dev-dependency only, for a test that compares the
  two (same transforms within float rounding at every size the app uses).
- **Built-in effects**: `src/craftfx.rs` offers all 52 craft-audio-dsp effects as `craft:<id>`
  rack plug-ins. The effect menus list them first. Sessions saved with SoundCraft built-ins open
  on the matching craft effect (`craftfx::migrate`), with same-id parameters carried over.
  SoundCraft keeps the effects craft-libs has no counterpart for (channel strip, auto pan, ring
  mod, lo-fi, rectifier, subharmonic, time shift, DC removal) and the three instruments.
- How much each migrated effect's sound changed, and the comparison of original, legacy and new
  outputs: `docs/COMPARISON.md`.

Still to move (waiting for the UI decision, because they run on the craft-ui runtime and its
`Host`): settings, shortcuts (keymap), menus, dialogs and the panels themselves.

## Step 7 (2026-11-26): the craft-ui runtime, the fork, and the first dialog

The person asked for the interface to follow the ArtCraft guidelines, and the audit's blockers
were gone: the missing crates (`fixed_decimal`, the `icu` family) and the storytold egui and
winit forks are in the machine's Cargo cache, so everything builds `--offline`.

- **The fork**: app/Cargo.toml carries the `[patch.crates-io]` block with the same revisions
  craft-libs pins (egui, eframe, egui_glow, winit and the rest). The app keeps eframe on glow;
  every AudioCraft panel compiles against the fork unchanged (the `ui` entry point is the
  fork's). The fork's `Memory::focus_candidates` is how the runtime sees the app's own widgets.
- **The runtime** (`craft_ui::install`, once, before the first pass): the pass hooks, the
  command registry and the root env. The root env is fed every pass from
  `App::raw_input_hook` (`runtime::frame::set_input`): the mode follows AudioCraft's own light
  or dark choice (not the OS's) and the density is Compact. `NoWindows` gives the window host
  nothing to read; AudioCraft's own shell owns the window.
- **Fonts**: craft-ui's interface faces for every script (`UiFonts` + `I18nScripts`) installed
  once at startup, so the craft widgets and the app's own text measure the same way.
- **The first dialog**: New Audio File shows as a craft `DialogFrame` (title row, the form's
  side labels, `TextField`, `Select`, `NumberField` for a custom channel count, `Checkbox`,
  footer Cancel/OK) inside a bare egui window. Enter accepts (the field's submit), Escape
  cancels (the field's escaped intent, or the app's own read once nothing is focused).
- **The document canvas**: the editor (waveform, multitrack timeline, mixer, and the empty
  state) is declared to the runtime each pass (`focus::host_canvas`, `KeyUse::CANVAS`) and
  takes the focus when nothing else holds it. This is what keeps Escape, Enter, the arrows and
  Space in egui's input for the app: with nothing focused the runtime would take Escape as the
  window's cancel and the app would never see it. The keyboard guard in `handle_keys` reads
  the canvas's focus, and the craft dialog's name field takes the focus from the canvas.

The other dialogs, the menus, the panels and the preferences stay as they are for now; they
move onto the runtime's own parts (craft dialogs, craft-menu, craft-keymap) a piece at a time.

## Step 8 (2026-11-26): checking step 7, the second dialog, and two fixes

Checking step 7 in the running app found two faults, both fixed and now guarded by tests:

- **Escape no longer closed the New Audio File dialog.** The runtime takes Escape out of egui's
  input and hands it to the focused craft field as a Cancel; a plain text field keeps a Cancel
  it does not use, so neither the field's `escaped` nor the app's own `key_pressed(Escape)` saw
  it. `App::dialogs` now also reads `runtime::keys::escape_mods(ctx)` (an Escape became a
  Cancel this pass), unless a list or menu was open when the pass began (that Escape closes the
  list). The test harness missed this because it never called `raw_input_hook`; it now does,
  as eframe does, so tests run the same key routing as the window.
- **Symbols drew as empty boxes.** The fork's egui ships only Hack, Ubuntu-Light and its icon
  face (no emoji faces), and the craft faces lack ≡ ▶ ■ and others: the panel menus' ≡ showed
  as a box. `theme::app_fonts()` builds the stack: craft faces, then Ubuntu-Light and Hack, Noto
  Emoji (monochrome) and egui's emoji-icon-font. Four symbols no face has were swapped (✕ → ×,
  ✎ → ✏, ⌕ → 🔍) or painted (the Track EQ's power toggle uses the racks' power icon). The test
  `every_symbol_in_the_ui_strings_has_a_glyph` scans the sources' string literals.

**Second dialog:** New Multitrack Session is a craft `DialogFrame` like New Audio File: Session
Name (takes the focus), Folder Location with a Browse button, Template (None only, as before),
Number of Tracks (1-64, with the "You can add more later" help line), Sample Rate, Bit Depth,
Mix, the default-path checkbox and the footer Cancel/OK. Both dialogs now put their fields in a
`FieldGroup`, so the labels share one right-aligned column as in the classic dialogs.

**Look differences that remain** (pictures: compare/dialogs-old-vs-new.png and
compare/main-old-vs-new.png, rebuilt by `python tools/make_compare.py`):
- The craft dialogs use the craft theme's dark greys, lighter than AudioCraft's panels, and the
  OK button is an outline button, not AudioCraft's filled blue. Theme unification (the AudioCraft
  Dark craft theme in tools/craftui-compare/audiocraft-theme.json, plus a light one) fixes both.
- The footer order follows the guidelines (Cancel, OK) where the classic dialogs had OK, Cancel.
- The folder field is narrower (the dialog's width is a theme token), so long paths scroll.

## Delay compensation (2026-11-26)

craft-audio-dsp's pitch shifter, FFT filter, denoise and de-reverb deliver their sound 2048
frames late (43 ms at 48 kHz), its click remover 640, convolution reverb 256 and maximizer 71.
Hosted plug-ins can do the same. Before this, nothing made up for it. Now:

- every processor reports its latency (`Processor::latency`). Plug-ins and the craft effects
  report through `Plugin::latency`, and AudioCraft's convolution reverb, spectral repair and FFT
  phase curve report their own (measured: spectral repair is `2·n − hop`);
- the multitrack mix reads each track ahead by the latency of its rack, its bus and the Master,
  and the effects are pre-rolled when playback or a render starts (`ChainCache::preroll`);
- applying effects to a selection runs past the range and takes the result that much later;
- a part-wet slot delays its dry signal by the effect's latency.

Not compensated yet:

- clip effect racks;
- the Waveform editor's live rack while playing (applying it is compensated);
- a send into a bus whose rack delays (the track's direct output and its send would need
  different read-aheads);
- dialog previews.

## Redundant code that remains

- `vendor/soundcraft-dsp` holds only what has no craft effect: the Channel Strip (with the EQ
  7-Band and Compressor/Expander code inside it), Auto Pan, Rectifier, Subharmonic, Time Shift,
  DC Offset Removal and the three instruments. The 19 effects that open as craft effects left it
  in 0.35.0 (task 4), the Ring Modulator and Bit Crusher in 1.5.0.
- The Effects menu's own effects play on craft-audio-dsp's since 1.5.0 (see "The Effects menu on
  craft-libs' effects"); six craft has nothing of the same kind for stay AudioCraft's.
- 38 egui calls use functions egui 0.37 marks as deprecated (`Id::new` and a few others).

## Step 9 (2026-11-26): craft-ui in AudioCraft's own colours

- `theme::craft_theme_json()` writes a craft-design-theme file from the AudioCraft theme shown
  now (with Brightness and Saturation): dialogs and panels on `menu_fill` (the classic windows'
  fill), fields on the classic text-box well, buttons on `control`, edges `menu_edge`, hover and
  press the classic greys, `primary` as the accent (OK), `accent` for focus and accent text.
  `theme::craft_theme()` parses it once per setting (the id carries the theme and Appearance so
  the runtime never keeps an old one) and `raw_input_hook` gives it to the root env
  (`RootEnv::library_theme`). Every theme is tested to parse.
- The craft dialogs' OK is a primary (filled) button, as the classic OK was.
- `audiocraft --craft-theme-json` prints the theme from the saved Appearance; the craftui-compare
  tool reads it from tools/craftui-compare/audiocraft-theme.json. The Effects Rack (Track
  Effects) rebuilt on craft-ui in these colours: compare/effects-rack-old-vs-craftui.png
  (`tools/craftui-compare/target/release/craftui-compare compare rack`, then
  `python tools/_rackcmp.py`). The rack in the app itself is still the classic one.

## Update to d3625865 (2026-12-13)

craft-libs moved from `1f5cb949` (2026-11-25) to `d3625865` (main, 2026-12-13), and with it the
egui fork (`b9770908` to `dab3e05b`) and the winit fork (`a517b384` to `60d49bec`).

- **What broke:** one call. A craft `ToggleButton`'s output now holds its response in `edit`
  (`.show(ui).edit.response`); the Waveform/Multitrack switch (`layout::seg_button`) uses it.
- **Dependencies:** `vendor/crates` was vendored again (606 to 625 crates). New ones the craft
  crates now use include `notify`, `sysinfo`, `sha2` and `brotli`. No longer needed: the
  VectorCraft geometry crates (their source entry is out of `.cargo/config.toml`), `block`,
  `core-graphics2` and `wayland-protocols-plasma`.
- **Look:** the six main screenshots (Waveform, Multitrack and Mixer, each empty and with
  `--demo`) were taken with the old and the new build and compared pixel by pixel. Nothing moved
  or changed size. Up to 0.4 % of pixels differ: icon edges (sub-pixel anti-aliasing) and the
  status bar's live RAM and disk-free numbers.
- **Sound:** every audio, codec and golden test passes unchanged.
- **One test corrected, not weakened:** `sliding_across_the_menu_bar_draws_no_error_marks`
  flagged any text containing "ID" (meant for egui's "Double use of ... ID" note). With the new
  menus the Edit menu's "MIDI" row is drawn while the pointer slides, and "MIDI" matched. It now
  matches "ID" only as a whole word; the red-text and red-box checks are unchanged.
- `tools/craftui-compare` (a separate tool, never part of the offline build) got the same fork
  revisions; its lockfile refreshes the next time it is built online.

## Update to 2c4ea92c (2026-12-22)

craft-libs moved from `d3625865` (2026-12-13) to `2c4ea92cb158b3d4b69b1b8a5289540c07e23821` (main,
2026-12-22, 26,410 commits later; it includes `0f806238`), and with it the egui fork (`dab3e05b` to
`3825167f`). The winit fork stays at `60d49bec`. The copy was made with `git archive` (exactly the
commit's files, no `.git`); the old copy was first checked to be `d3625865` unchanged.

- **What broke:** nothing at compile time: AudioCraft builds against the new crates with no
  error or warning. One thing broke at run time, found by a test: craft-theme renamed two colour
  roles, and a theme file naming an unknown role is refused whole, which would have put every
  craft window (Preferences, Help, the effect windows, the menus' craft parts) back in craft-ui's
  own greys. `accent.solid` (the accent as authored) is now `accent.indicator`, and
  `text.on_accent` (its ink) is now `text.on_accent_indicator`; `theme::craft_theme_json` writes
  the new names. Text on accent fills (`text.on_accent_fill`, formerly `text.on_strong`) was not
  set by AudioCraft and stays craft's white, as before.
- **Dependencies:** `vendor/crates` was vendored again (661 to 666 crates; 702 to 708 locked
  packages, none removed and no version changed). New: `craft-theme-store` (a craft crate the
  theme crate now uses), `base64`, `core_detect`, `encoding_rs` ((Apache-2.0 OR MIT) AND
  BSD-3-Clause), `fmv-macos-events` and `multiversion_no_op`. `THIRD-PARTY-LICENSES.txt` picks them
  up (`scripts/third-party-licenses.py`: 707 crates).
- **Look:** the six main screenshots (Waveform, Multitrack and Mixer, each empty and with
  `--demo`) were taken with the old and the new build and compared pixel by pixel: 0.10 to 0.32 %
  of pixels differ, and only in two strips. In the menu bar the titles from the sixth ink block on
  sit 1 pixel further right; in the status bar the right-aligned readouts move by a few pixels as
  the live RAM and disk-free numbers change. Everything between the two bars is identical in all
  six. The README images were not retaken (what they show did not change).
- **Sound:** every audio, codec, effect and golden test passes unchanged (1037 tests).
  `audiocraft --stress` gives the same 43 rows with the same verdicts and no problem; its figures
  are within run-to-run spread of the last report (B2's 64-track session 1.34 ms a block against
  1.29 ms, every sample of the recording cases bit-exact, the extra devices 0 frames off).
- **Tests:** none corrected; `every_audiocraft_theme_makes_a_craft_theme` is the one that found
  the renamed roles.
- `tools/craftui-compare` got the same egui revision; its lockfile refreshes the next time it is
  built online.

## Update to 5e1c6624 (2026-12-25, tasks 7 and 8)

craft-libs moved from `2c4ea92c` (2026-12-22) to `5e1c66240d9cc3be49eada8ebda1db44fda304be` (main,
2026-12-24). The egui fork (`3825167f`) and the winit fork (`60d49bec`) stay: the new commit pins the
same. The copy was made with `git archive` (exactly the commit's files); the old copy was first
checked to be `2c4ea92c` unchanged.

- **What broke:** nothing at compile time. Two tests found one change: craft's menu bar now gives
  its titles to screen readers, so a "Favorites" menu title sits beside the Favorites tab and the
  test that clicked "the element named Favorites" clicked the menu. The tests now ask for the tab
  by its role (`tests_app::find_role`, which also replaced two copies of the same lookup).
- **Labels with " & ":** an `&` before a space now shows as written (craft's `02bab689`). No
  command title has one; the two Preferences pages that do ("Markers & Metadata", "Media & Disk
  Cache") draw the same as before, pixel for pixel.
- **Dependencies:** `vendor/crates` was vendored again (666 to 675 crates; 708 to 720 locked
  packages). craft-i18n moved from `chrono` to `jiff`, so `chrono` is gone and `jiff`, `jiff-core`,
  `jiff-static`, `time`, `time-core`, `deranged`, `num-conv`, `num_threads`, `powerfmt` and `winx`
  (Apache-2.0 WITH LLVM-exception) came, with three new craft crates (`craft-skrifa`,
  `craft-font-cmap`, `craft-font-instructions`). `scripts/third-party-licenses.py` lists 719
  crates, every licence one already accepted (724 with the five of the script engine, 1.3.0).
- **Task 8:** `vendor/craft-audio-dsp` is upstream's `crates/audio-dsp` at the new commit with one
  change: `pub mod fft` (`VENDORED.md`). Its other old change (`Fft::size` outside tests) is gone:
  AudioCraft's `src/fft.rs` keeps the size itself.
- **Sound:** every audio, codec, effect and golden test passed unchanged on the new pin and the
  refreshed copy, before the effects swap below.
- **Look:** the six main screenshots were taken with 1.0.6 and with this version: the empty
  views differ only in the status bar's live readouts; the two `--demo` views differ in their
  waveforms, because the demo melody is played through the Reverb, which is craft's now (shorter
  tails). Those two README images were taken again.

## Update to 9a8bdc58 (2026-12-31, 1.8.0)

craft-libs moved from `5e1c6624` (2026-12-24) to `9a8bdc583807628fa0502dbe5f7becd07b5023c5` (main,
2026-12-31, 5,989 commits later), the egui fork from `3825167f` to `1934b169` and the winit fork from
`60d49bec` to `b760984a`. The copy was made with `git archive` (exactly the commit's files, each
compared by its hash); the old copy was first checked to be `5e1c6624` unchanged (seven test e-mails
of `crates/smime` had other line ends, nothing else).

- **What broke:** one thing, outside AudioCraft's own code. `craft-pathops` (behind craft-ui's icons)
  now calls functions that only craft-libs' patched copy of `linesweeper` has, and Cargo ignores the
  `[patch.crates-io]` of a dependency. As craft-libs' own notes say, AudioCraft's `Cargo.toml` names
  the copies now: `linesweeper`, and with it the four others its build contains, which it had used
  unpatched until now: `usvg`, `simplecss`, `kurbo` and `skrifa` (without its patch some Hebrew
  letters could stop the window for good, ISSUES #1011). They come from `vendor/craft-libs/vendor`.
  `scripts/check-build-files.py` compares AudioCraft's list and fork revisions with craft-libs' own.
- **Nothing in AudioCraft's code had to change**, and no test: all 1327 run on Windows passed as they
  were.
- **Dependencies:** `vendor/crates` was vendored again (680 to 676 crates; the five above come
  from craft-libs now). New: `exacl` (MIT, macOS access lists), and three craft crates
  (`craft-http-log`, `craft-owner-only`, `craft-png`). No version of
  another crate changed. `scripts/third-party-licenses.py` lists 728 crates, every licence of a kind
  already accepted.
- **The forks:** egui frees unused textures without waiting for a paint, forgets the focus of widgets
  and windows that are gone, and starts a new text run where the script changes. winit's changes are
  for macOS (Korean text, the Space key), Linux (dragging out of a window, X11 window level) and
  Windows input methods. AudioCraft's keys, focus, drops, popups and drawing are the same in its tests.
- **`vendor/craft-audio-dsp`** was refreshed; upstream changed one test in it and nothing else. Its
  FFT is still private, so the copy stays.
- **Sound:** bit for bit the same as 1.7.9: every effect at three settings, a session with buses,
  sends, track and clip groups and automation lanes, every fixture decoded as sound and as a video
  (its pictures too), and WAV, AIFF, FLAC, MP3 and M4A as written. In the crates used here craft
  changed only the AC-3 and H.264 encoders and the MXF reader, which AudioCraft doesn't use.
- **Look:** the six main screenshots differ in icon edges (by a shade) and the status bar's live
  numbers only, so the README's images were not taken again. Of 41 windows compared
  (35 dialogs, six effects), four open a few
  pixels higher or lower: Preferences (now in the middle), Help, Console and Convert Unsupported Files.
- **New for the person:** on Windows the files with access tokens (the preferences and the hand-over
  file) are readable by their account and the system alone, whatever their folder allows; on macOS
  they don't take a folder's access list either. craft-atomic's own tests cover it.
- **Not needed any more, for later:** `audio::write_private` tightens an old file by hand before it
  replaces it (Unix); `WriteOptions::with_private_replacement(true)` does that now.
- **Still needed:** the tool windows' own answer to craft's measuring runs (`cw::tool_window`), the
  Escape rules of Preferences, and Save Changes and the export progress of our own (`JobProgress`
  still always shows Cancel).
- `tools/craftui-compare` got the same revisions and copies; its lockfile was renewed in
  1.8.2, and `scripts/check-build-files.py` checks it.

## The Effects menu on craft-libs' effects (1.5.0, the person's decision, 2026-12-25)

The person chose craft's effects over AudioCraft's own ("freely implement those effects instead
of ours"). Every Effects menu effect craft-audio-dsp has one of the same kind for plays on it:
`src/fxcraft.rs` turns the effect's stored settings into craft's parameters (converting units and
ranges), and `Effect::make` builds a `CraftFx` around craft's effect. The settings stay
AudioCraft's: command IDs, menu entries, saved sessions and presets, automation lanes and undo are
unchanged, and an automated setting moves craft's effect in place (it glides; nothing is built or
allocated on the audio thread). The equalizer and filter graphs draw craft's own response. Our
replaced DSP (about 3,000 lines of `dsp.rs`, `fx2.rs` and `fx3.rs`) is deleted.

**Stay AudioCraft's** (craft has nothing of the same kind): Echo (independent left and right
delays up to 5 s; craft's spread is ±25 % around one time), Speech Volume Leveler, Center Channel
Extractor, Graphic Phase Shifter, Automatic Pitch Correction and Automatic Phase Correction. The
Loudness Meters pass the sound untouched as before and now measure with craft's BS.1770 meter.

**Dropped from their dialogs** (no counterpart in craft's effect; old values still load and are
ignored): the Reverb's Width, the Tube-modeled Compressor's Drive, the Guitar Suite's Tone, the
Hiss Reduction's Above frequency, the DeReverb's Reduce By and the Adaptive Noise Reduction's
amount, and the SoundCraft Bit Crusher's Noise. (1.6.0: they are kept with the effect again and
used by its Classic version; see "Both versions" below.) The Parametric Equalizer's high- and low-pass Q has
no effect (craft's are Butterworth slopes).

**What craft's effects can't play (1.7.1).** Settings stay exact where craft's effect has a smaller
range or no counterpart:

- **Levels past craft's range** (a make-up or output lane fading to silence, a ceiling below
  -24 dB, a cut on the Hard Limiter's input) are played by a gain of AudioCraft's own before or
  after craft's effect, which glides over 20 ms (`fxcraft::output`, `CraftFx`). A lowered limit
  keeps the old gain until craft's limiter, which looks ahead, plays the sound it was set for
  (1.7.2, `fxcraft::Rest`), so a jump never bursts.
- **AudioCraft's original effect plays instead** (`fxcraft::kept_original`), and the dialog says so:
  a Parametric Equalizer with a notch or band-pass, a second pass filter or shelf, or more than five
  peaks; a DeHummer at any frequency but 50 and 60 Hz; an FFT Filter curve of more than eight points.
- **Knobs end where craft's effect does** (`fxcraft::top`): Multiband crossovers 1000 and 8000 Hz,
  DeEsser 12 kHz, 24 dB and a threshold of -58 to -18 dB, flanger Width 4.7 ms, Scientific Filter
  order 12, Reduce By 40 dB, Cabinet 10 kHz. A stored value past the end is kept and played at the
  end, and the dialog says that too. The Classic versions keep the old ranges.
- **A new FFT Filter curve or Convolution Reverb room** is worked out off the audio thread and faded
  in; nothing drops out while it plays. Since 1.7.2 it is also worked out before the lock the audio
  shares is taken (`dsp::Ready`), in the rack's plug-ins too. A lane on one is followed as fast as
  they can be worked out, one at a time (`dsp::Rebuild`, 1.7.3); an export takes every value.

The level change is that of the golden test signal (two tones, clicks, a noise burst; 0.75 s and
0.5 s of tail) at the effect's default settings, 1.5.0 against 1.0.6; `tests/golden/menu-effects.json`
holds 1.5.0's sound. A delay is a latency craft's effect reports, which playback compensates.

| Effect | Old engine | Craft effect | Settings mapped | What sounds different (defaults) |
|---|---|---|---|---|
| Amplify | gain | `amplify` | gain in dB (craft: -96 to +24 dB) | the same; a change glides over a few ms |
| Parametric Equalizer | 9 biquads | `parametric_eq_full` | bands by kind onto its high-pass, low shelf, five peaks, high shelf, low-pass (other bands: the original); master | the same when flat; high- and low-pass are 12 dB/oct Butterworth |
| Simple Filter | one biquad | `parametric_eq` (band 1) | type, frequency, Q, gain | the same |
| Single-band Compressor | own (peak, hard knee) | `compressor` | threshold, ratio, attack, release, make-up; knee 0, peak detector | +0.1 dB |
| Hard Limiter | own | `limiter` (true peak) | ceiling, input boost, release (below craft's -24 dB ceiling: a gain around it) | -0.1 dB; looks ahead 248 samples |
| Noise Gate | own | `gate` | threshold, attack, release; floor as range; ratio 100, no hold | the same |
| Delay | own | `delay` | time, feedback, mix | -3.1 dB: Mix crossfades, so the dry sound falls as it rises (it stayed at full level) |
| Reverb | Freeverb-style tank | `reverb` | room as size and as the tank's reverb time (0.6 to 10.7 s), damping, mix | -1.3 dB; a different tank |
| Chorus | modulated delay | `chorus_flanger` (chorus) | rate, depth (15 + 20 x width ms), mix | -4.3 dB; three voices |
| Chorus/Flanger | modulated delay | `chorus_flanger` | flanger 0.3 + 4.7 x width ms, feedback as intensity | -3.9 dB |
| Flanger | modulated delay | `flanger` | 0.5 ms plus the depth, feedback, rate, mix | -0.4 dB; 90 degree stereo phasing |
| Distortion | normalised tanh | `distortion` (soft clip) | drive; output so a full-scale peak stays there | the same level; DC blocked |
| DeHummer | notch per harmonic | `dehum` | 50/60 Hz, harmonics (up to 10), Q (other frequencies: the original) | the same |
| Stereo Expander | mid/side width | `stereo_expander` | width | the same |
| Phaser | all-pass chain | `phaser` | stages, rate, depth, feedback, mix | -0.6 dB |
| Analog Delay | own | `analog_delay` | delay time in the middle, the sides spread apart around it; feedback, trash; tone as mode (6.5, 5, 3.2 kHz); dry 1 - mix/2, wet mix | -6.1 dB; the left side half the spread earlier; tone in three steps |
| DeEsser | own | `deesser` | frequency, threshold + 18 dB (craft's is relative to the whole sound; 1.7.1), max reduction | +0.3 dB |
| Multiband Compressor | 3 bands | `multiband_compressor` | crossovers (the third at the top), thresholds, ratio, output | +3.1 dB |
| Dynamics Processing | own | `dynamics_rack` | 1:3 expander, compressor (8/150 ms), limiter; make-up before the limit (1.7.0) | -0.2 dB |
| Dynamics | own | `dynamics_rack` | gate, compressor, limiter; make-up before the limit (1.7.0) | +0.3 dB |
| Tube-modeled Compressor | compressor and saturation | `tube_compressor` | threshold, ratio, attack, release, output | -5.2 dB (no Drive) |
| Channel Mixer | matrix | `channel_mixer` | the four amounts | the same |
| Graphic Equalizer | peak biquads | `graphic_eq_10/20/30` | each band, master | the same when flat; bands at the standard centres |
| Notch Filter | peak biquads | `notch_filter` | up to six notches, depth, Q as width (Q 8, 20, 50) | +0.1 dB |
| Scientific Filter | Butterworth biquads | `scientific_filter` (Butterworth) | kind, order (up to 12), cutoffs, gain | the same |
| FFT Filter | own FIR | `fft_filter` | the curve on eight points (linear); more points: the original | the same curve; delays 2048 samples |
| Studio Reverb, Full Reverb | early taps and the tank | `surround_reverb` | decay as reverb time, pre-delay, damping, early, width, dry, wet | +0.1 and -2.4 dB |
| Surround Reverb | early taps and the tank | `surround_reverb` | decay, pre-delay, damping, center, dry, wet | -0.1 dB |
| Convolution Reverb | own convolver, made-up rooms | `convolution_reverb` | room as impulse, mix | +0.4 dB; craft's rooms; delays 256 samples |
| Guitar Suite | own chain | `guitar_suite` | compressor, distortion, cabinet as low-pass, mix | -7.7 dB; craft's amp voicing |
| Mastering | EQ, exciter, widener, maximizer | `mastering` | EQ (peak at 1.5 kHz), exciter, widener, maximizer dB as amount | -2.1 dB |
| Vocal Enhancer | EQ and de-esser | `vocal_enhancer` | male, female, music | -4.6 dB |
| Adaptive Noise Reduction | own spectral | `noise_suppression` | Reduce By | gentler (+9.7 dB, never above the input); delays 256 samples |
| DeNoise | own spectral | `denoise` | amount as threshold (x 7.5), Reduce By | gentler (+6.2 dB); delays 2048 samples |
| Hiss Reduction | own spectral (above a frequency) | `denoise` | as DeNoise | -3.2 dB; the whole band |
| DeReverb | own spectral | `dereverb` | amount | +0.5 dB; delays 2048 samples |
| Automatic Click Remover | own | `click_remover` | sensitivity as threshold | the same level; delays 640 samples |
| Ring Modulator (SoundCraft) | SoundCraft | `ring_mod` | the same settings | craft's version of the same effect |
| Bit Crusher (SoundCraft) | SoundCraft | `bitcrusher` | bits, target rate as rate divide | no Noise; up to 16 bits |

The tests: each swapped effect renders finite sound whatever is stored (NaN, huge, empty lists),
plays on what it maps to, sends only settings craft's effect has, undoes and redoes when applied to
a file, and every setting 1.0.6 saved (`tests/fixtures/effects-1.0.6.json`) still loads and plays;
the conversions (gain, filter, distortion level, delay times and spread, reverb times, the FFT
curve) are checked one by one, and the goldens hold the new sound.

## Both versions: craft's effects and the Classic ones (1.6.0 and 1.7.0, the person's decision, 2026-12-29)

After 1.5.0 the person asked for AudioCraft's own effects back beside craft's ("can you add back
the other effects but with notes? like reverb extra?"). **Both versions are kept on purpose:
the Classic ones are not leftovers of the 1.5.0 move, and craft's are not duplicates. Do not
remove either.** Craft's effects keep their names and stay the default; each of AudioCraft's own
comes back as "<Name> Classic" (1.6.0 called them "<Name> Extra"; 1.6.0 was not released),
right under its counterpart in the Effects menu and the rack's list. Classic is the older,
original version, and every note says so.

- **Their own kind:** a Classic effect is `Effect::Extra` around its counterpart's stored
  settings (`src/fxextra.rs`), so craft's effects and 1.5.0 sessions are untouched, and it has
  the same automation paths, plus its own. It has its command (`effect.<name>_extra`), and is in
  scripts (`add_effect("Reverb Classic")`) and the assistant's `list_effects`.
- **What 1.6.0 stored stays readable:** the `Extra` variant in sessions, the `effect.<name>_extra`
  command ids (saved shortcuts) and `rack.use_extra_version` keep their names; lanes saved for
  "<Name> Extra" are renamed when the session opens, so they play; scripts and the assistant
  still take "Reverb Extra" (`fxextra::current_name`; test `what_1_6_0_saved_still_works`).
- **The sound is 1.4.0's:** its code is back in `src/fxextra.rs` as it was in b4899030, with its
  tests. `tests/golden/extra-effects.json` was rendered by b4899030 itself (102 cases; the three
  dynamics effects added in 1.7.0 at their defaults, at changed settings and with make-up cuts and
  boosts); each Classic effect gives the same fingerprint to the bit on Windows x86_64, and the
  same levels elsewhere.
- **The old settings stay with the effect:** the Reverb's Width, the Tube-modeled Compressor's
  Drive, the Guitar Suite's Tone and the Hiss Reduction's Above are stored with craft's effect
  again (unused by it, left out of its automation) and kept when a session is saved. Nothing is
  converted by itself: **Use the Classic Version** (the effect's dialog and rack window, the
  slot's menu, `rack.use_extra_version`; one undo step) turns craft's effect into its Classic
  version with every setting, the kept old ones too, and its automation lanes. Craft's effect's
  note says when the session holds such a value ("This session has a Drive of 5 for the Classic
  version").
- **An older AudioCraft** (1.5.0 and before) refuses a session that holds a Classic effect, as it
  refuses any effect it does not know (REVIEW item 92): it names the part it cannot read
  ("tracks (unknown variant `Extra` ...)"), opens nothing, writes nothing, and Open Recent keeps
  the entry.
- **The dynamics effects (1.7.0):** Dynamics, Dynamics Processing and Single-band Compressor sound
  about the same at their defaults, but not once their settings change, so they have Classic
  versions too. Looking at why showed a fault of ours: AudioCraft's Dynamics and Dynamics
  Processing apply their make-up before their limit, but 1.5.0 sent the Dynamics' make-up to
  craft's compressor make-up, which takes only 0 to 30 dB (a cut, from a lane or a script, played
  up to 30 dB louder: +21 dB in the golden test), and the Dynamics Processing's to craft's output
  gain after its limiter (a boost passed the limit by as much, a cut came twice: -8 dB). Both now
  go in before the limit (`fxcraft::makeup_before_limit`, test
  `dynamics_makeup_comes_before_the_limit`). What still differs is craft's design: its limiter
  limits where ours clipped (up to about 4 dB quieter with a low limit or a big boost), its
  expander is stronger (about 12 dB quieter with Expander Below at -10 dB), and its compressor's
  attack differs and stops at 300 ms (the -6.5 dB of the golden test came from an automation-only
  attack of 740 ms; at the knobs' values within 2 dB).
- **Left out:** the effects that sound about the same (Amplify, Simple Filter, Noise Gate,
  Distortion, DeHummer, Stereo Expander, DeEsser, Channel Mixer, Notch Filter, Scientific Filter;
  the Loudness Meters pass the sound untouched), and the SoundCraft Ring Modulator and Bit
  Crusher, whose code came from the SoundCraft project, not AudioCraft, and left
  `vendor/soundcraft-dsp` with CraftLibs task 4.

The notes, as `fxextra::EXTRAS` has them (`the_notes_are_in_the_docs` checks this table):

| Classic | Its note | The note on craft's effect |
|---|---|---|
| Dynamics Classic | AudioCraft's original Dynamics. It sounds about the same as Dynamics as it opens; with a low limit or a lot of make-up it is up to about 4 dB louder, as its limit clips the peaks instead of limiting them. | Dynamics Classic is AudioCraft's original version: about the same as it opens, up to about 4 dB louder with a low limit or a lot of make-up. |
| Dynamics Processing Classic | AudioCraft's original Dynamics Processing. It sounds about the same as Dynamics Processing as it opens; once the settings are changed it is louder: a few dB with a low limit or a lot of make-up (its limit clips instead of limiting), and much more with a high Expander Below (its expander is gentler). | Dynamics Processing Classic is AudioCraft's original version: about the same as it opens, louder once the limit, the make-up or the expander is turned up. |
| Hard Limiter Classic | AudioCraft's original limiter. It does not look ahead, so it adds no delay, but it holds loud peaks down at once and can sound harsher. | Hard Limiter Classic is AudioCraft's original version: no delay, but harsher on loud peaks. |
| Multiband Compressor Classic | AudioCraft's original three-band compressor. It sounds about 3 dB quieter than Multiband Compressor. | Multiband Compressor Classic is AudioCraft's original version, a little quieter. |
| Single-band Compressor Classic | AudioCraft's original compressor. It sounds about the same as Single-band Compressor as it opens; once the settings are changed it can differ by a few dB, mostly louder with a slow attack or a low threshold. | Single-band Compressor Classic is AudioCraft's original version: about the same as it opens, a few dB different (mostly louder) once the settings are changed. |
| Tube-modeled Compressor Classic | AudioCraft's original tube compressor. Has a Drive setting for tube warmth; sounds about 5 dB louder than Tube-modeled Compressor. | Tube-modeled Compressor Classic is AudioCraft's original version, with a Drive setting. |
| Analog Delay Classic | AudioCraft's original analog delay. Its Tone moves smoothly instead of in three steps, and it sounds about 6 dB louder than Analog Delay. | Analog Delay Classic is AudioCraft's original version, with a smooth Tone control and a louder sound. |
| Delay Classic | AudioCraft's original delay. The dry sound stays at full level as Mix goes up, so it sounds about 3 dB louder than Delay. | Delay Classic is AudioCraft's original version: the dry sound stays at full level as Mix goes up. |
| FFT Filter Classic | AudioCraft's original FFT filter. It follows the curve with a shorter filter, so it delays the sound less. | FFT Filter Classic is AudioCraft's original version, which delays the sound less. |
| Graphic Equalizer Classic | AudioCraft's original graphic equalizer. Its bands are shaped differently, so neighbouring sliders add up differently than in Graphic Equalizer. | Graphic Equalizer Classic is AudioCraft's original version, with differently shaped bands. |
| Parametric Equalizer Classic | AudioCraft's original parametric equalizer. Its high-pass and low-pass follow their Q setting. | Parametric Equalizer Classic is AudioCraft's original version, whose high-pass and low-pass follow their Q. |
| Chorus Classic | AudioCraft's original chorus: one voice instead of three, about 4 dB louder than Chorus. | Chorus Classic is AudioCraft's original version: one voice, a little louder. |
| Chorus/Flanger Classic | AudioCraft's original Chorus/Flanger. It sounds about 4 dB louder than Chorus/Flanger. | Chorus/Flanger Classic is AudioCraft's original version, a little louder. |
| Flanger Classic | AudioCraft's original flanger, with narrower stereo movement than Flanger. | Flanger Classic is AudioCraft's original version, with narrower stereo movement. |
| Phaser Classic | AudioCraft's original phaser. It sounds slightly louder than Phaser. | Phaser Classic is AudioCraft's original version, slightly louder. |
| Adaptive Noise Reduction Classic | AudioCraft's original noise reduction. It takes away more noise than Adaptive Noise Reduction and has a Noise Reduction amount. | Adaptive Noise Reduction Classic is AudioCraft's original version: it takes away more and has an amount setting. |
| Automatic Click Remover Classic | AudioCraft's original click remover, with its own way of finding and mending clicks. It delays the sound less. | Automatic Click Remover Classic is AudioCraft's original version, with a different method. |
| DeNoise Classic | AudioCraft's original DeNoise. It takes away more noise than DeNoise. | DeNoise Classic is AudioCraft's original version, which takes away more. |
| DeReverb Classic | AudioCraft's original DeReverb, with a Reduce By setting and its own method. | DeReverb Classic is AudioCraft's original version, with a Reduce By setting. |
| Hiss Reduction Classic | AudioCraft's original hiss reduction. It works only above its Above frequency, so the lower sound is left alone. | Hiss Reduction Classic is AudioCraft's original version, with an Above frequency. |
| Convolution Reverb Classic | AudioCraft's original convolution reverb, with its own five rooms (the cathedral rings for 6 seconds). It delays the sound more, which playback makes up for. | Convolution Reverb Classic is AudioCraft's original version, with its own five rooms. |
| Full Reverb Classic | AudioCraft's original full reverb. It sounds about 2 dB louder than Full Reverb. | Full Reverb Classic is AudioCraft's original version, a little louder. |
| Reverb Classic | AudioCraft's original reverb. Has a Width setting; sounds a little louder than Reverb. | Reverb Classic is AudioCraft's original version, with a Width setting. |
| Studio Reverb Classic | AudioCraft's original studio reverb, with a different room sound than Studio Reverb. | Studio Reverb Classic is AudioCraft's original version, with a different room sound. |
| Surround Reverb Classic | AudioCraft's original surround reverb, with a different room sound than Surround Reverb. | Surround Reverb Classic is AudioCraft's original version, with a different room sound. |
| Guitar Suite Classic | AudioCraft's original guitar suite. Has a Tone setting and its own amp sound, about 8 dB louder than Guitar Suite. | Guitar Suite Classic is AudioCraft's original version, with a Tone setting. |
| Mastering Classic | AudioCraft's original mastering chain. It sounds about 2 dB louder than Mastering. | Mastering Classic is AudioCraft's original version, a little louder. |
| Vocal Enhancer Classic | AudioCraft's original vocal enhancer. It sounds about 5 dB louder than Vocal Enhancer. | Vocal Enhancer Classic is AudioCraft's original version, louder. |

## Where the move onto craft-libs stands

- **On craft-libs:** audio files (`craft-audio`, `craft-media`), video pictures and sound and
  Export Video with Mix (`craft-media`, `craft-video`, `craft-audio`; task 1: no FFmpeg is
  bundled or run for reading or writing), MP3 and AAC export (`craft-audio`), sessions
  (`craft-xml`), saving (`craft-atomic`), filter designs and the FFT (`craft-audio-dsp`, as a
  modified copy in `vendor/craft-audio-dsp`), the Effects menu's effects and the Loudness Meter
  (`craft-audio-dsp`, 1.5.0), and the interface runtime, dialogs and panels
  (`craft-ui`, `craft-ui-panels`, `craft-theme`, `craft-behavior`, `craft-keymap`, `craft-host`,
  `craft-window`).
- **Left (2026-12-25):** tasks 9-14 below; `vendor/craft-audio-dsp` stays a copy while its FFT
  is not public upstream; what can't move is under "Taken off this list". Done: the peaks, the
  AIFF writer, the windows of task 2, the 19 old effects, the pin update (task 7), the
  craft-audio-dsp refresh (task 8) and the Effects menu's effects (1.5.0).

## Task list: completely onto craft-libs (the person's decision, 2026-12-13)

Goal: everything craft-libs can do comes from craft-libs. Work top down; tick each item and add
a dated note under it. The sound must not change (tests prove it, or a note says what changed
and why); the look may become craft-libs'.

- [x] **1. Replace the bundled FFmpeg.** Read a video's sound with `craft-media` (MP4, MOV,
  MKV/WebM, MPEG-TS, AVI, Ogg demuxers) and `craft-audio` (AAC, MP3, AC-3/E-AC-3, Opus, Vorbis,
  ALAC, FLAC, PCM decoders) instead of running `vendor/ffmpeg`. Test on files of each container
  and codec. Then remove `vendor/ffmpeg`, `src/ffmpeg.rs`, its download and trust check, its
  packaging and licence entries, and the README's FFmpeg notes. If a format craft-libs can't read
  turns up, list it here and ask before dropping it.
  - **2026-12-13, done (0.33.0).** `src/movie.rs` opens every container through craft-media and
    decodes pictures with craft-video (`TrackDecoder`, and the Theora decoder) and sound with
    craft-audio; `src/video.rs` streams imports, the frame under the playhead and playback from
    it, and writes Export Video with Mix with craft-media's MP4 muxer (the picture copied, an edit
    list for an exact cut, the mix as AAC). MP3 and AAC export use craft-audio's encoders (the
    MP3 gets an Info/LAME frame with the encoder delay and padding, so it plays exactly its
    length, as LAME's did; the tags are written as ID3v2 and, in M4A files, as iTunes items (`moov/udta/meta/ilst`, added by AudioCraft after craft-media's muxer, which writes QuickTime text atoms only; ISSUES #649)). `vendor/ffmpeg`, the
    bundled-decoder search, its Preferences page, the build copy (`build.rs`, `src/buildcopy.rs`),
    the CI download and the installer payload are gone. Tested on 31 fixtures in
    `tests/fixtures/video/` (colours, size, pitch and length checked for each container and codec).
  - **Can't be read by craft-libs (asked; the person chose to drop them and add a converter):**
    the containers ASF (WMV, WMA) and FLV; MPEG-4 Part 2 (DivX/Xvid), WMV/VC-1, H.263 and
    Golomb-Rice-coded FFV1 pictures; DTS, WMA, AMR and TrueHD sound; and the export types
    `.wmv`/`.mpg`/`.mkv` (Export Video with Mix writes MP4 and MOV, from MP4 and MOV videos).
    Also not wired: DV pictures (craft-video has a decoder, `TrackDecoder` doesn't use it).
    **Convert Unsupported Files** (`src/converter.rs`) converts such files once with an FFmpeg
    downloaded on request (pinned builds, SHA-256 checked before running) or the person's own;
    `src/ffmpeg.rs` keeps only what that window needs (trust check, version probe, checked
    install). HEVC is read by the same code as the other `TrackDecoder` codecs but has no fixture
    (no HEVC encoder ran here); it is not tested on a real file yet.
- [x] **2. Preferences, Help, Relink Media and the effect windows** onto craft-ui (#334), and the
  snap-target popup (#333).
  - **2026-12-13, done (0.34.0).** These windows are craft-ui's own window now,
    `craft_ui_panels::dialog::Dialog` (modeless, moved by its title band, resized by its edges,
    its place and size kept across runs), through `cw::tool_window`: Preferences (its buttons in
    craft's footer, `cw::tool_window_footed`), Help, Relink Media, the Rack effect windows, the
    Track EQ and Convert Unsupported Files. Export Video with Mix's progress is craft's
    `JobProgress` (`cw::job_progress`). The snap targets hang from their arrow in a craft
    `Popover`: a press outside closes it and still reaches the tool buttons (the reason it had
    stayed an egui popup: a craft menu takes that press). Two things craft's window changes,
    handled: its body runs up to three times a frame (measuring runs), so each measuring run
    gets ids of its own (egui's "Double use" marks); and it takes Escape (a modeless window
    with a footer closes on it, the search field swallows it), so Preferences reads Escape from
    the raw input and keeps its own rules (#451, #616). A tool window no longer counts as an
    open list for Space, Enter and Escape (`cw::popup_or_modal_open`).
  - **2026-12-13 (0.36.0):** the Console, Amplitude Statistics and Frequency Analysis moved onto
    `cw::tool_window` too. A craft window's body scrolls, so it offers a huge room below (32740
    pt): what fills the rest of its place sizes itself with `cw::fill_height` (the part still
    visible), or the Frequency Analysis graph was drawn below the window's edge. `--shot-dialog
    console|stats|freq` shows them.
  - **Still egui windows (beyond this task; next candidates):** the Command Palette, the
    session compatibility popup's carrier, the dialogs' bare carrier window (`dialogs.rs`), the
    separate panel windows (`dock.rs`), Save Changes, the export/mixdown progress (it shows
    Cancel only where cancelling works, which `JobProgress` doesn't allow) and the AI assistant's
    Allow window.
    craft-ui's `PreferencesWindow` pattern could replace Preferences' own layout later.
- [x] **3. The waveform peaks** onto `craft-audio`'s `peaks`: the media cache is rebuilt once
  (a cache-version bump), and the drawn waveform is checked by screenshot.
  - **2026-12-13, done (0.35.0).** `audio::Peaks` is craft-audio's overview
    (`peak_file::PeakLevels` from its `PeakBuilder`, feature `peaks`) at AudioCraft's old steps
    (64 frames per bucket, 16 buckets per level). The media cache saves it as a craft peak file
    (`.crftpeak`: the source's size, time, fingerprint, rate, channels and frames, and checksums
    checked before use); the old `.acpk` files are deleted at the next prune, so the cache is
    rebuilt once. craft's builder is one pass on one thread, so the overview built after an edit
    comes in parts of 2^22 frames on a few threads (`--bench`: 20 ms for 5 min of stereo, about
    80 ms for 20 min, against about 185 ms in one part); an opened file gets one whole overview,
    off the window's thread, which is the one the cache saves. craft's in-memory `peaks::Peaks`
    (exact min/max, f64 squares) is not used: it can't be saved, and holds 5 times the memory.
  - **2026-12-24, taken off this list (#667):** craft-audio's `peak_file.rs` has had no commit since `2c4ea92c` (checked at `5e1c6624`), so a min/max-only overview can't come from craft-libs; the overview stays as it is. Earlier note, **2026-12-22, not offered yet:** at `2c4ea92c` craft-audio's `peak_file` still keeps
    min, max and mean square in every bucket, with no min/max-only option (`peak_file.rs` is
    unchanged since `d3625865`), so the overview's unused third still can't be dropped through it.
    Checked by screenshot (Waveform and Multitrack with `--demo`); the tests check exact ranges,
    ranges across parts, a damaged or foreign cache file refused, and the old files pruned.
- [x] **4. The 19 old effects in `vendor/soundcraft-dsp`** onto craft-libs' effects and
  `craft-audio-dsp`; remove the overlap in the Effects menu.
  - **2026-12-13, first half done (0.35.0).** The 19 SoundCraft effects that open as craft
    effects (`craftfx::migrate`, list `craftfx::OLD_IDS`) are gone from `vendor/soundcraft-dsp`:
    EQ 1-Band, EQ 7-Band, Compressor, Expander/Gate, De-Esser, Maximizer, Room and Plate Reverb,
    Mod Delay, Chorus, Flanger, Phaser, Pitch Shifter, Gain, Trim, Invert, Dither, Saturator and
    Signal Generator (the Channel Strip keeps the EQ 7-Band and Compressor/Expander code it is
    built from). No sound changed: a session naming one already opened on the craft effect.
    `tests/golden/builtin-effects.json` keeps the 11 effects and instruments that stay; the test
    comparing the old effects with the craft ones (`soundcraft_and_craft_effects_compared`) went
    with them; its last table is in `docs/COMPARISON.md`.
  - **2026-12-25, second half done (1.5.0), the person's decision:** the Effects menu's own
    effects play on craft's, and the Ring Modulator and Bit Crusher left `vendor/soundcraft-dsp`
    for craft's `ring_mod` and `bitcrusher`; see "The Effects menu on craft-libs' effects".
- [x] **6. The AIFF writer:** use craft-audio's; 8-bit AIFF, which craft-audio lacks, keeps a
  minimal wrapper, listed here.
  - **2026-12-13, done (0.35.0).** `audio::aiff_bytes` quantizes and dithers as the WAV writer
    does (`pcm_le`, shared) and hands the PCM to craft-audio's `pcm_aiff_file`, which writes 8-bit
    too (signed, from WAV-style unsigned bytes), so no wrapper is needed. AudioCraft keeps only its
    4 GB check (craft's header caps the sizes instead of refusing). The sound is the same (the
    codec tests compare every stored sample at 8, 16 and 24 bits, with and without dither); new is
    the pad byte an odd-length file needs, which AudioCraft's writer left out.
- [x] **7. Update the craft-libs pin to the newest main** (`5e1c6624`, 2026-12-24; first, the
  moves below need its widgets). The egui and winit forks stay. Breaking changes named upstream
  (`HeldDown.viewport`, a new `Shape` field) are not used here; theme roles are only added.
  craft-i18n moves from chrono to jiff, so `vendor/crates` is vendored again once (online) and the
  licence list grows. Check: menu labels with " & " (an `&` before a space now shows as written),
  the six screenshots, every sound test and `--stress`.
  - **2026-12-25, done (1.5.0):** see "Update to 5e1c6624".
- [x] **8. Refresh `vendor/craft-audio-dsp`** from the new pin, keeping only its `pub mod fft`
  patch (the copy is still `1f5cb949` from 2026-11-25; that patch is its only change). The sound of
  the effects already used changes only by an overflow guard for non-finite results (tests show
  it). It also brings seven new craft effects (Noise Suppression, Voice Pitch, Voice Formant, Ring
  Mod, Tremolo, Vibrato, Bitcrusher) for the plug-in lists. Why a copy and not the crate: the FFT
  is still `pub(crate)` upstream (see "Taken off this list").
  - **2026-12-25, done (1.5.0):** only `pub mod fft` stays changed (`VENDORED.md`).
- [ ] **9. Native file dialogs onto `craft-dialogs`** (about 35 blocking `rfd` calls made inside
  the frame). A blocking dialog can abort the app on macOS when an event arrives, which is what
  that crate prevents. AudioCraft's own `rfd` dependency goes (craft-dialogs brings its own).
- [ ] **10. The rest of the egui windows onto craft-ui** (the end of task 2), smallest first:
  the AI assistant's Allow window (`Prompt`); the export/mixdown progress (`Prompt` with a progress
  bar, Cancel only where cancelling works, as `JobProgress` is built inside); the session
  compatibility popup's carrier and the History panel (`Dialog`, `HistoryPanel`); About
  (`AboutDialog`); Save Changes (`UnsavedChangesDialog`: Save All and Don't Save Any become one
  "Apply to All" box, Ctrl+D is Don't Save, and Alt+click Save As has no place: say so in the
  CHANGELOG); the Command Palette (`CommandPalette` with `HelpEntry`/`SearchIndex`, the picked
  command run through `App::exec`); the dialogs' carrier in `dialogs.rs` (`Dialog`; prove the
  Escape/Enter rules #451 and #616 again); the chrome of the floating panel windows in `dock.rs`
  (`FloatingGroup`; AudioCraft's workspace model and files stay).
- [ ] **11. Preferences storage onto `craft-settings`** (`config.toml` with a backup, owner-only;
  `import_legacy` reads the old `preferences.json` once, so settings carry over and no MAJOR bump
  is needed).
- [ ] **12. Time display onto `craft-time`** (SMPTE, with correct drop-frame).
- [ ] **13. Meters, then knobs, then the Mixer view onto craft-audio's `ui` widgets** (needs task
  7). The sound stays; the look and the fader feel become craft's, so retake the README's Mixer
  screenshots.
- [ ] **14. Optional, later:** the Preferences layout onto craft-ui's `PreferencesWindow`, and MIDI
  message parsing onto `craft-midi`'s decoder.

### Taken off this list (2026-12-24: no reasonable way onto craft-libs; checked at `5e1c6624`)

Checked again at `9a8bdc58` (2026-12-31): nothing here became possible. The FFT is still `pub(crate)`;
`peak_file.rs`, `craft-midi`, `craft-mcp`, `craft-mcp-server` and `craft-sf2` had no commit; craft-audio-dsp
got no new effect; craft-timeline is still changing (27 commits); the new `craft-plugin-ui` draws panels
of an app's own plug-ins and hosts no CLAP or VST3.

- **Using `crates/audio-dsp` itself (old task 5):** its `fft` is still `pub(crate)` and no other
  public FFT exists; the copy stays and is refreshed instead (task 8).
- **A min/max-only peak overview (#667):** craft-audio's `peak_file` offers none and has not
  changed since `2c4ea92c`. Since 1.5.0 the mean square it keeps can be used instead: View >
  Show RMS in Waveform (off by default) draws the RMS level inside the waveform; the person
  chooses between keeping that option and removing the mean square.
- **The rest of `vendor/soundcraft-dsp`:** Channel Strip, Auto Pan, Rectifier, Subharmonic, Time
  Shift, DC Offset Removal and the three instruments have no craft equivalent (craft-sf2 only reads
  `.sf2` files; there is no synth or sampler). They stay.
- **MIDI device input and output:** craft-midi has no ports or device list.
- **The MCP server:** craft-mcp goes only up to protocol 2025-06-18 and craft-mcp-server speaks
  only stdio; AudioCraft serves HTTP with 2025-11-25.
- **Automation lanes:** craft-automation is app remote control, not automation lanes.
- **The Multitrack timeline:** craft-timeline would mean rewriting the Multitrack editor, and the
  crate is still changing fast.
- **Full craft docking and its workspace dialogs:** they would replace the saved workspace files
  (only the floating windows' chrome moves, task 10).
- **CLAP and VST3 hosting** (`vendor/soundcraft-clap-host`, `vendor/soundcraft-vst3-host`):
  craft-libs has no plug-in host.
