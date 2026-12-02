# AudioCraft speed: Windows and Linux

- Windows: AudioCraft 0.10.0 on windows x86_64 with 32 cores (32 used for offline work)
- Linux: AudioCraft 0.10.0 on linux x86_64 with 32 cores (32 used for offline work)

Each effect plays 10 s of stereo at 48 kHz in 512-frame buffers; the offline jobs work on 15 s of stereo. Best of three runs, release builds. Lower is faster. The ratio is Linux's time divided by Windows's: below 1 means Linux is faster.

| Job | Code | Windows (ms) | Linux (ms) | Linux / Windows |
|---|---|---:|---:|---:|
| Pitch Shifter | craft-libs (craft:pitch_shifter) | 89.3 | 88.9 | 1.00 |
| Convolution Reverb | craft-libs (craft:convolution_reverb) | 50.3 | 53.2 | 1.06 |
| Multiband Compressor | craft-libs (craft:multiband_compressor) | 43.7 | 45.9 | 1.05 |
| Automatic Pitch Correction | AudioCraft | 41.8 | 38.4 | 0.92 |
| Convolution Reverb: Cathedral | AudioCraft | 40.2 | 42.3 | 1.05 |
| DeNoise | craft-libs (craft:denoise) | 39.2 | 41.0 | 1.05 |
| Automatic Phase Correction | AudioCraft | 37.8 | 38.0 | 1.01 |
| GuitarSuite | craft-libs (craft:guitar_suite) | 37.7 | 31.8 | 0.84 |
| DeNoise | AudioCraft | 37.1 | 36.4 | 0.98 |
| Adaptive Noise Reduction | AudioCraft | 37.0 | 36.5 | 0.99 |
| Hiss Reduction | AudioCraft | 36.5 | 36.2 | 0.99 |
| DeReverb | AudioCraft | 33.6 | 33.4 | 0.99 |
| Surround Reverb | craft-libs (craft:surround_reverb) | 30.6 | 42.1 | 1.38 |
| Convolution Reverb: Large Hall | AudioCraft | 29.3 | 28.5 | 0.97 |
| Graphic Phase Shifter | AudioCraft | 28.8 | 28.7 | 1.00 |
| DeReverb | craft-libs (craft:dereverb) | 27.5 | 28.0 | 1.02 |
| Phaser | AudioCraft | 27.2 | 23.9 | 0.88 |
| Chorus/Flanger | craft-libs (craft:chorus_flanger) | 23.4 | 32.7 | 1.40 |
| Convolution Reverb: Plate | AudioCraft | 23.3 | 22.3 | 0.96 |
| Multiband Compressor | AudioCraft | 23.3 | 17.6 | 0.76 |
| FFT Filter | craft-libs (craft:fft_filter) | 21.8 | 22.4 | 1.03 |
| Convolution Reverb: Medium Hall | AudioCraft | 20.7 | 20.1 | 0.97 |
| Automatic Click Remover | craft-libs (craft:click_remover) | 20.6 | 21.4 | 1.04 |
| Convolution Reverb | AudioCraft | 20.4 | 20.3 | 1.00 |
| Tube-modeled Compressor | AudioCraft | 19.8 | 18.0 | 0.91 |
| Hard Limiter | craft-libs (craft:limiter) | 17.5 | 16.7 | 0.95 |
| Loudness Meter | craft-libs (craft:loudness_meter) | 17.5 | 16.1 | 0.92 |
| Surround Reverb | AudioCraft | 16.4 | 15.7 | 0.96 |
| Studio Reverb | AudioCraft | 16.3 | 15.6 | 0.96 |
| Subharmonic | SoundCraft (subharmonic) | 16.3 | 17.8 | 1.09 |
| Full Reverb | AudioCraft | 16.1 | 15.7 | 0.98 |
| Convolution Reverb: Small Room | AudioCraft | 15.7 | 15.3 | 0.97 |
| Enhance Speech | craft-libs (craft:speech_enhance) | 15.7 | 16.5 | 1.05 |
| Guitar Suite | AudioCraft | 15.6 | 11.8 | 0.76 |
| Vocal Enhancer | craft-libs (craft:vocal_enhancer) | 13.6 | 12.1 | 0.89 |
| Tube-modeled Compressor | craft-libs (craft:tube_compressor) | 13.2 | 16.4 | 1.24 |
| FFT Filter | AudioCraft | 12.2 | 12.0 | 0.98 |
| Chorus/Flanger | AudioCraft | 12.0 | 9.4 | 0.78 |
| Flanger | AudioCraft | 12.0 | 9.6 | 0.80 |
| Channel Strip | SoundCraft (channel_strip) | 11.8 | 13.0 | 1.10 |
| Chorus | AudioCraft | 11.8 | 9.5 | 0.81 |
| Multitap Delay | craft-libs (craft:multitap_delay) | 10.9 | 14.0 | 1.28 |
| Ring Modulator | SoundCraft (ring_mod) | 10.5 | 9.2 | 0.88 |
| DeHum | craft-libs (craft:dehum) | 10.4 | 10.5 | 1.01 |
| Analog Delay | craft-libs (craft:analog_delay) | 10.1 | 12.1 | 1.20 |
| Reverb | craft-libs (craft:reverb) | 9.9 | 10.1 | 1.02 |
| Dynamics Processing | AudioCraft | 9.8 | 8.1 | 0.83 |
| Dynamics | AudioCraft | 9.7 | 8.0 | 0.82 |
| Distortion | craft-libs (craft:distortion) | 9.3 | 6.2 | 0.67 |
| Flanger | craft-libs (craft:flanger) | 9.0 | 12.4 | 1.38 |
| Dynamics | craft-libs (craft:dynamics_rack) | 8.7 | 6.7 | 0.77 |
| Auto Pan | SoundCraft (auto_pan) | 8.6 | 6.8 | 0.79 |
| Compressor | craft-libs (craft:compressor) | 8.3 | 6.4 | 0.77 |
| Mastering | AudioCraft | 8.2 | 8.5 | 1.04 |
| DeEsser | craft-libs (craft:deesser) | 8.1 | 9.1 | 1.12 |
| Single-band Compressor | AudioCraft | 7.7 | 5.6 | 0.73 |
| Reverb | AudioCraft | 7.4 | 6.8 | 0.92 |
| Phaser | craft-libs (craft:phaser) | 7.2 | 7.7 | 1.07 |
| Mastering | craft-libs (craft:mastering) | 7.2 | 7.3 | 1.01 |
| Vocal Enhancer | AudioCraft | 6.5 | 6.5 | 1.00 |
| Parametric Equalizer | AudioCraft | 6.1 | 6.0 | 0.98 |
| Analog Delay | AudioCraft | 6.0 | 4.6 | 0.77 |
| Distortion | AudioCraft | 4.5 | 2.9 | 0.64 |
| DeHummer | AudioCraft | 4.1 | 4.0 | 0.98 |
| Binauralizer - Ambisonics | craft-libs (craft:binauralizer) | 3.9 | 5.2 | 1.33 |
| Automatic Click Remover | AudioCraft | 3.8 | 3.6 | 0.95 |
| Scientific Filter | craft-libs (craft:scientific_filter) | 3.8 | 3.8 | 1.00 |
| DC Offset Removal | SoundCraft (dc_offset_removal) | 3.7 | 3.8 | 1.03 |
| Scientific Filter | AudioCraft | 3.6 | 3.5 | 0.97 |
| Maximizer | craft-libs (craft:maximizer) | 3.6 | 3.7 | 1.03 |
| Echo | AudioCraft | 3.6 | 3.5 | 0.97 |
| Notch Filter | AudioCraft | 3.5 | 3.4 | 0.97 |
| Simple Filter | AudioCraft | 3.5 | 3.4 | 0.97 |
| Expander / Gate | craft-libs (craft:gate) | 3.1 | 3.5 | 1.13 |
| DeEsser | AudioCraft | 3.0 | 3.1 | 1.03 |
| Delay | craft-libs (craft:delay) | 3.0 | 3.7 | 1.23 |
| Dither | craft-libs (craft:dither) | 2.9 | 3.6 | 1.24 |
| Noise Gate | AudioCraft | 2.5 | 2.8 | 1.12 |
| Rectifier | SoundCraft (rectifier) | 2.1 | 2.1 | 1.00 |
| Loudness Meter | AudioCraft | 1.8 | 2.0 | 1.11 |
| Loudness Radar Meter | AudioCraft | 1.8 | 2.0 | 1.11 |
| Speech Volume Leveler | AudioCraft | 1.6 | 1.5 | 0.94 |
| Hard Limiter | AudioCraft | 1.4 | 1.3 | 0.93 |
| Time Shift | SoundCraft (time_shift) | 1.3 | 1.4 | 1.08 |
| Bit Crusher | SoundCraft (lofi) | 1.3 | 2.0 | 1.54 |
| Delay | AudioCraft | 1.2 | 1.1 | 0.92 |
| Center Channel Extractor | AudioCraft | 1.0 | 1.0 | 1.00 |
| Channel Volume | craft-libs (craft:channel_volume) | 0.8 | 0.8 | 1.00 |
| Graphic Equalizer (30 Bands) | craft-libs (craft:graphic_eq_30) | 0.8 | 0.8 | 1.00 |
| Graphic Equalizer (20 Bands) | craft-libs (craft:graphic_eq_20) | 0.8 | 0.8 | 1.00 |
| Parametric Equalizer (full) | craft-libs (craft:parametric_eq_full) | 0.8 | 0.7 | 0.87 |
| Parametric Equalizer | craft-libs (craft:parametric_eq) | 0.8 | 0.8 | 1.00 |
| Graphic Equalizer (10 Bands) | craft-libs (craft:graphic_eq_10) | 0.8 | 0.8 | 1.00 |
| Simple 3-Band EQ | craft-libs (craft:simple_eq) | 0.8 | 0.7 | 0.87 |
| Balance / Pan | craft-libs (craft:balance) | 0.7 | 0.6 | 0.86 |
| Notch Filter | craft-libs (craft:notch_filter) | 0.7 | 0.6 | 0.86 |
| Stereo Expander | craft-libs (craft:stereo_expander) | 0.6 | 0.7 | 1.17 |
| Panner - Ambisonics | craft-libs (craft:ambisonics_panner) | 0.6 | 0.6 | 1.00 |
| Channel Mixer | craft-libs (craft:channel_mixer) | 0.6 | 0.6 | 1.00 |
| Stereo Width | craft-libs (craft:stereo_width) | 0.5 | 0.5 | 1.00 |
| Amplify | craft-libs (craft:amplify) | 0.5 | 0.5 | 1.00 |
| Mute | craft-libs (craft:mute) | 0.5 | 0.6 | 1.20 |
| Graphic Equalizer | AudioCraft | 0.4 | 0.4 | 1.00 |
| Channel Mixer | AudioCraft | 0.3 | 0.3 | 1.00 |
| Invert | craft-libs (craft:invert) | 0.3 | 0.2 | 0.67 |
| Swap Channels | craft-libs (craft:swap_channels) | 0.2 | 0.2 | 1.00 |
| Fill Left with Right | craft-libs (craft:fill_left) | 0.2 | 0.2 | 1.00 |
| Fill Right with Left | craft-libs (craft:fill_right) | 0.2 | 0.2 | 1.00 |
| Stereo Expander | AudioCraft | 0.2 | 0.1 | 0.50 |
| Amplify | AudioCraft | 0.2 | 0.1 | 0.50 |
| Stretch 15 s to 200 % | AudioCraft | 65.8 | 72.9 | 1.11 |
| Stretch 15 s to 50 % | AudioCraft | 17.1 | 16.4 | 0.96 |
| Pitch shift 15 s by +7 semitones | AudioCraft | 66.8 | 81.6 | 1.22 |
| Resample 15 s from 48 to 44.1 kHz | AudioCraft | 14.0 | 17.2 | 1.23 |

**Overall:** the median ratio is 0.99; all jobs together take 1500 ms on Windows and 1516 ms on Linux (1.01).

## How it was measured

- The same computer runs both systems: Windows 11, and Fedora 44 in WSL2, a Linux virtual
  machine on that computer. The same 0.10.0 sources were built in release mode, with Rust 1.99
  on Windows and Fedora's Rust 1.100 on Linux.
- The command was `audiocraft --bench docs/bench/<system>`, then
  `python scripts/compare-bench.py docs/bench/windows.tsv docs/bench/linux.tsv --names Windows Linux`.

## What it showed, and what changed

- The first run had Linux about 11 % slower on most effects. The multi-core jobs were 1.5–2×
  slower there: stretch 184 ms against 93 ms on Windows, and pitch shift 143 against 95.
- The stretch started up to 32 threads for each block of 64 frames, so each thread did about 2
  frames. Starting a thread costs more on Linux (more so in a virtual machine).
- Blocks are now 256 frames, with at least 8 per thread (`par::map_min`). The stretch to 200 %
  went to 66 ms on Windows and 73 ms on Linux, and pitch shift to 67 and 82: faster on both, and
  close together.
- Overall the two systems are now even.
- The effects still slower on Linux (Chorus/Flanger, Surround Reverb, Bit Crusher) come from the
  shared libraries and lean on sine and power functions. Those come from each system's maths
  library: glibc on Linux, the Microsoft runtime on Windows.
