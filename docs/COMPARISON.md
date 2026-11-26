# Original, legacy and new AudioCraft compared (2026-11-26)

- **original**: the app before craft-libs (commit `e3bf630`), built from that commit.
- **legacy**: the app after steps 1 to 4 (craft-audio, craft-xml, craft-atomic, the biquad designs;
  commit `598d35e`).
- **new**: this version: FFT and built-in effects from craft-audio-dsp as well.

Pictures and the full output files are in `../compare/` beside the app folder.

## Batch processing (`--batch IN --do STEP --out OUT.wav`)

`tools/_compare_apps.py` ran 9 jobs on 9 inputs (the fixtures in `tests/fixtures`) through all
three and compared the written files sample by sample.

- WAV (24-bit, float, 8-bit), AIFF and FLAC: **identical** in all three, every job.
- MP3 and Ogg Vorbis: legacy and new identical. Against the original, they differ by at most
  about 1·10⁻⁶ (more than 80 dB below the peak, far below hearing), from the other decoders' rounding.
- AAC (.m4a): legacy and new identical. The original kept the AAC encoder's 1,502-frame start-up
  delay; the craft-libs decoder trims it, so the result lines up with the source.
- CAF: the original cannot open it; legacy and new open it and give identical results.

| input | job | original vs legacy | legacy vs new | original vs new |
|---|---|---|---|---|
| s24.wav | copy | identical | identical | identical |
| s24.wav | normalize | identical | identical | identical |
| s24.wav | gain -6 dB | identical | identical | identical |
| s24.wav | fade in + out | identical | identical | identical |
| s24.wav | stretch 125 % | identical | identical | identical |
| s24.wav | pitch +3 | identical | identical | identical |
| s24.wav | loudness -23 | identical | identical | identical |
| s24.wav | rate 22050 | identical | identical | identical |
| s24.wav | rumble filter | identical | identical | identical |
| f32.wav | copy | identical | identical | identical |
| f32.wav | normalize | identical | identical | identical |
| f32.wav | gain -6 dB | identical | identical | identical |
| f32.wav | fade in + out | identical | identical | identical |
| f32.wav | stretch 125 % | identical | identical | identical |
| f32.wav | pitch +3 | identical | identical | identical |
| f32.wav | loudness -23 | identical | identical | identical |
| f32.wav | rate 22050 | identical | identical | identical |
| f32.wav | rumble filter | identical | identical | identical |
| u8.wav | copy | identical | identical | identical |
| u8.wav | normalize | identical | identical | identical |
| u8.wav | gain -6 dB | identical | identical | identical |
| u8.wav | fade in + out | identical | identical | identical |
| u8.wav | stretch 125 % | identical | identical | identical |
| u8.wav | pitch +3 | identical | identical | identical |
| u8.wav | loudness -23 | identical | identical | identical |
| u8.wav | rate 22050 | identical | identical | identical |
| u8.wav | rumble filter | identical | identical | identical |
| s16.aiff | copy | identical | identical | identical |
| s16.aiff | normalize | identical | identical | identical |
| s16.aiff | gain -6 dB | identical | identical | identical |
| s16.aiff | fade in + out | identical | identical | identical |
| s16.aiff | stretch 125 % | identical | identical | identical |
| s16.aiff | pitch +3 | identical | identical | identical |
| s16.aiff | loudness -23 | identical | identical | identical |
| s16.aiff | rate 22050 | identical | identical | identical |
| s16.aiff | rumble filter | identical | identical | identical |
| s16.flac | copy | identical | identical | identical |
| s16.flac | normalize | identical | identical | identical |
| s16.flac | gain -6 dB | identical | identical | identical |
| s16.flac | fade in + out | identical | identical | identical |
| s16.flac | stretch 125 % | identical | identical | identical |
| s16.flac | pitch +3 | identical | identical | identical |
| s16.flac | loudness -23 | identical | identical | identical |
| s16.flac | rate 22050 | identical | identical | identical |
| s16.flac | rumble filter | identical | identical | identical |
| tone.mp3 | copy | max diff 7.82e-08 (-118 dB below peak) | identical | max diff 7.82e-08 (-118 dB below peak) |
| tone.mp3 | normalize | max diff 1.07e-06 (-119 dB below peak) | identical | max diff 1.07e-06 (-119 dB below peak) |
| tone.mp3 | gain -6 dB | max diff 3.91e-08 (-118 dB below peak) | identical | max diff 3.91e-08 (-118 dB below peak) |
| tone.mp3 | fade in + out | max diff 1.49e-08 (-120 dB below peak) | identical | max diff 1.49e-08 (-120 dB below peak) |
| tone.mp3 | stretch 125 % | max diff 2.98e-08 (-126 dB below peak) | identical | max diff 2.98e-08 (-126 dB below peak) |
| tone.mp3 | pitch +3 | max diff 7.45e-08 (-118 dB below peak) | identical | max diff 7.45e-08 (-118 dB below peak) |
| tone.mp3 | loudness -23 | max diff 1.19e-07 (-121 dB below peak) | identical | max diff 1.19e-07 (-121 dB below peak) |
| tone.mp3 | rate 22050 | max diff 6.71e-08 (-119 dB below peak) | identical | max diff 6.71e-08 (-119 dB below peak) |
| tone.mp3 | rumble filter | max diff 3.96e-06 (-84 dB below peak) | identical | max diff 3.96e-06 (-84 dB below peak) |
| tone.ogg | copy | max diff 2.61e-08 (-128 dB below peak) | identical | max diff 2.61e-08 (-128 dB below peak) |
| tone.ogg | normalize | max diff 5.36e-07 (-125 dB below peak) | identical | max diff 5.36e-07 (-125 dB below peak) |
| tone.ogg | gain -6 dB | max diff 1.30e-08 (-128 dB below peak) | identical | max diff 1.30e-08 (-128 dB below peak) |
| tone.ogg | fade in + out | max diff 5.59e-09 (-129 dB below peak) | identical | max diff 5.59e-09 (-129 dB below peak) |
| tone.ogg | stretch 125 % | max diff 1.49e-08 (-133 dB below peak) | identical | max diff 1.49e-08 (-133 dB below peak) |
| tone.ogg | pitch +3 | max diff 2.24e-08 (-129 dB below peak) | identical | max diff 2.24e-08 (-129 dB below peak) |
| tone.ogg | loudness -23 | max diff 5.96e-08 (-127 dB below peak) | identical | max diff 5.96e-08 (-127 dB below peak) |
| tone.ogg | rate 22050 | max diff 1.86e-08 (-131 dB below peak) | identical | max diff 1.86e-08 (-131 dB below peak) |
| tone.ogg | rumble filter | max diff 4.91e-06 (-83 dB below peak) | identical | max diff 4.91e-06 (-83 dB below peak) |
| tone.m4a | copy | max diff 8.25e-02 (2 dB below peak), length 23552 vs 22050 | identical | max diff 8.25e-02 (2 dB below peak), length 23552 vs 22050 |
| tone.m4a | normalize | max diff 1.18e+00 (2 dB below peak), length 23552 vs 22050 | identical | max diff 1.18e+00 (2 dB below peak), length 23552 vs 22050 |
| tone.m4a | gain -6 dB | max diff 4.13e-02 (2 dB below peak), length 23552 vs 22050 | identical | max diff 4.13e-02 (2 dB below peak), length 23552 vs 22050 |
| tone.m4a | fade in + out | max diff 1.96e-02 (2 dB below peak), length 23552 vs 22050 | identical | max diff 1.96e-02 (2 dB below peak), length 23552 vs 22050 |
| tone.m4a | stretch 125 % | max diff 6.90e-02 (34 dB below peak), length 294 vs 276 | identical | max diff 6.90e-02 (34 dB below peak), length 294 vs 276 |
| tone.m4a | pitch +3 | max diff 9.02e-02 (2 dB below peak), length 23552 vs 22050 | identical | max diff 9.02e-02 (2 dB below peak), length 23552 vs 22050 |
| tone.m4a | loudness -23 | max diff 1.84e-01 (1 dB below peak), length 23552 vs 22050 | identical | max diff 1.84e-01 (1 dB below peak), length 23552 vs 22050 |
| tone.m4a | rate 22050 | max diff 8.25e-02 (2 dB below peak), length 11776 vs 11025 | identical | max diff 8.25e-02 (2 dB below peak), length 11776 vs 11025 |
| tone.m4a | rumble filter | max diff 8.24e-02 (1 dB below peak), length 23552 vs 22050 | identical | max diff 8.24e-02 (1 dB below peak), length 23552 vs 22050 |
| tone.caf | copy | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | normalize | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | gain -6 dB | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | fade in + out | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | stretch 125 % | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | pitch +3 | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | loudness -23 | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | rate 22050 | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |
| tone.caf | rumble filter | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / legacy: ok | identical | original: error: Unsupported format: unsupported feature: core (probe): no suitable format reader found / new: ok |

## Screens

`--screenshot --demo --multitrack` of the three: the same picture except the live RAM and CPU
readings in the status bar and a hover highlight where the mouse pointer happened to be.

## Built-in effects: SoundCraft (legacy) against craft-libs (new)

Each SoundCraft effect a saved session may hold, against the craft-libs effect that now opens
in its place, on the same test signal at default settings (`tests_dsp_golden.rs`,
`soundcraft_and_craft_effects_compared`). Similarity is the correlation of the two outputs
(1 = the same waveform).

| SoundCraft (legacy) | craft-libs (new) | legacy RMS dB | new RMS dB | change dB | legacy peak | new peak | similarity |
|---|---|---|---|---|---|---|---|
| `eq_1band` | `craft:parametric_eq` | -14.2 | -14.2 | +0.0 | 1.10 | 1.10 | 1.000 |
| `eq_7band` | `craft:parametric_eq_full` | -14.2 | -14.2 | +0.0 | 1.10 | 1.10 | 1.000 |
| `compressor` | `craft:compressor` | -22.4 | -22.4 | -0.0 | 0.91 | 0.91 | 1.000 |
| `expander_gate` | `craft:gate` | -14.2 | -14.2 | +0.0 | 1.10 | 1.10 | 1.000 |
| `de_esser` | `craft:deesser` | -14.6 | -14.5 | +0.1 | 0.98 | 1.09 | 0.993 |
| `maximizer` | `craft:maximizer` | -14.4 | -14.4 | +0.0 | 0.97 | 0.97 | 1.000 |
| `room_reverb` | `craft:reverb` | -16.7 | -16.7 | +0.0 | 0.84 | 0.88 | 0.935 |
| `plate_reverb` | `craft:reverb` | -16.7 | -16.7 | -0.0 | 0.87 | 0.88 | 0.909 |
| `mod_delay` | `craft:delay` | -15.8 | -15.8 | +0.0 | 1.03 | 1.04 | 0.999 |
| `chorus` | `craft:chorus_flanger` | -16.2 | -19.3 | -3.0 | 0.80 | 0.69 | 0.716 |
| `flanger` | `craft:flanger` | -20.4 | -18.8 | +1.6 | 0.70 | 0.74 | 0.435 |
| `phaser` | `craft:phaser` | -17.6 | -17.1 | +0.6 | 1.01 | 1.17 | 0.533 |
| `saturator` | `craft:distortion` | -9.2 | -5.9 | +3.4 | 1.01 | 1.08 | 0.990 |
| `pitch_shifter` | `craft:pitch_shifter` | -14.2 | -14.2 | -0.0 | 1.10 | 1.10 | 0.361 |
| `gain` | `craft:amplify` | -14.2 | -14.2 | +0.0 | 1.10 | 1.10 | 1.000 |
| `trim` | `craft:amplify` | -14.2 | -14.2 | +0.0 | 1.10 | 1.10 | 1.000 |
| `invert` | `craft:invert` | -14.2 | -14.2 | +0.0 | 1.10 | 1.10 | 1.000 |
| `signal_generator` | `craft:signal_generator` | -23.0 | -23.0 | +0.0 | 0.10 | 0.10 | 1.000 |
| `dither` | `craft:dither` | -14.2 | -14.2 | -0.0 | 1.00 | 1.00 | 1.000 |

- The same sound: EQs, compressor, gate, maximizer, delay, gain/trim, invert, dither, signal
  generator; the de-esser and reverbs are close (0.91 to 0.99).
- Audibly different: chorus (3 dB quieter), flanger and phaser (other modulation), saturator (the
  craft distortion is 3.4 dB louder), pitch shifter at 0 semitones (craft's adds a processing
  delay, so the waveforms do not line up).

## Panels: AudioCraft against craft-ui

`../compare/panels-before-after.png` sets the Files panel, the Effects Rack and the New Audio File
dialog as AudioCraft draws them beside the same panels built from craft-ui components
(`tools/craftui-compare`, rendered offscreen with craft's dark theme). The comparison also shows
an AudioCraft bug: the New Audio File dialog cuts its labels short ("File Na", "Sample R").

### Why the craft-ui panels look different, and how close they can get

The pictures show craft-ui as it comes: its own colours, sizes, rounded buttons and no icons.
That is a starting point, not a limit. craft-ui keeps the app's own layout and lets an app set,
in this order (craft-libs `docs/craft-framework.md` 4.5 and 4.6):

1. density (Compact, as AudioCraft is);
2. size overrides (`sizes.json`: control heights, paddings, corner radii);
3. builder options of each component;
4. per-app colour overrides in a theme file (AudioCraft's near-black panels, blue accent,
   dim labels);
5. app components built from craft's pieces (the knobs, meters and power buttons the rack shows).

With 1 to 5, the panels can come close to AudioCraft's look. Some things stay craft's own:
- the shape of its controls (rounded buttons, its select boxes and slider thumb);
- its focus rings;
- its table header style.

The first rendering here only tried built-in themes. Selecting Pro or Graphite in the offscreen
fixture did not change the colours (all three columns came out the same), so a close match
needs the colour override file, not a theme switch.
