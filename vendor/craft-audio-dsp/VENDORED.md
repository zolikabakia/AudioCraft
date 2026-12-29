# craft-audio-dsp (vendored, modified)

A copy of `crates/audio-dsp` from **craft-libs** (storytold/craft-libs) at commit
`5e1c66240d9cc3be49eada8ebda1db44fda304be` (2026-12-24; refreshed from `1f5cb949` on 2026-12-25), © 2026 The Craft contributors, with code from FilmCraft and SoundCraft
(see `NOTICE`), licensed MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

Changes made for AudioCraft (2026-11-26, kept at the refresh):

- `Cargo.toml`: the workspace-inherited fields are written out (this copy is outside the craft-libs workspace), the
  workspace lints and the `craft-testkit` dev-dependency are left out, so the crate's own tests do not build here.
- `src/lib.rs`: `mod fft` is public (`pub mod fft`) so AudioCraft's spectral display, noise reduction, FFT filter,
  convolution and vocal tract use this FFT instead of rustfft.

Nothing else is changed (`src/fft.rs` is upstream's: AudioCraft's `src/fft.rs` keeps the size itself
instead of calling the test-only `Fft::size`). Proposing a public `fft` upstream would let AudioCraft drop this copy for the plain crate.
