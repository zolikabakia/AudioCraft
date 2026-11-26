# craft-audio-dsp (vendored, modified)

A copy of `crates/audio-dsp` from **craft-libs** (storytold/craft-libs) at commit
`1f5cb949424dbf482ab38015f4a4bcabe888db9f`, © 2026 The Craft contributors, with code from FilmCraft and SoundCraft
(see `NOTICE`), licensed MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

Changes made for AudioCraft (2026-11-26):

- `Cargo.toml`: the workspace-inherited fields are written out (this copy is outside the craft-libs workspace), the
  workspace lints and the `craft-testkit` dev-dependency are left out, so the crate's own tests do not build here.
- `src/lib.rs`: `mod fft` is public (`pub mod fft`) so AudioCraft's spectral display, noise reduction, FFT filter,
  convolution and vocal tract use this FFT instead of rustfft.
- `src/fft.rs`: `Fft::size` is available outside tests.

Nothing else is changed. Proposing a public `fft` upstream would let AudioCraft drop this copy for the plain crate.
