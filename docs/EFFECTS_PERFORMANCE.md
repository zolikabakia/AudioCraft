# Effect performance

How long each built-in effect takes to play 10 s of stereo audio at 48 kHz, in 512-frame
buffers as the audio thread hands them over (best of three runs, one core, the app's
optimised debug build). "Real time" is the share of one core the effect needs while it
plays: 1 % means it could run a hundred times over. "Built" is how long the effect takes
to set up (a new preview, a changed room). Regenerate with
`cargo test --target-dir ../AudioCraft-build/alt bench_effects -- --ignored --nocapture`.

| Effect | Code | Before (ms / 10 s) | Now (ms / 10 s) | Real time | Built (ms) |
|---|---|---:|---:|---:|---:|
| Pitch Shifter | craft-libs (craft:pitch_shifter) | 98.4 | 96.4 | 0.96 % | 0.1 |
| Convolution Reverb | craft-libs (craft:convolution_reverb) | 53.0 | 52.5 | 0.52 % | 4.8 |
| Multiband Compressor | craft-libs (craft:multiband_compressor) | 44.8 | 45.0 | 0.45 % | 0.1 |
| Automatic Pitch Correction | AudioCraft | 160.8 | 44.1 | 0.44 % | 0.1 |
| DeNoise | craft-libs (craft:denoise) | 43.4 | 42.9 | 0.43 % | 0.1 |
| Convolution Reverb: Cathedral | AudioCraft | 56.6 | 41.4 | 0.41 % | 0.8 |
| Adaptive Noise Reduction | AudioCraft | 87.6 | 39.4 | 0.39 % | 0.0 |
| DeNoise | AudioCraft | 87.9 | 39.3 | 0.39 % | 0.0 |
| Hiss Reduction | AudioCraft | 86.2 | 39.3 | 0.39 % | 0.0 |
| GuitarSuite | craft-libs (craft:guitar_suite) | 38.3 | 38.6 | 0.39 % | 0.0 |
| Automatic Phase Correction | AudioCraft | 78.9 | 37.0 | 0.37 % | 0.0 |
| DeReverb | AudioCraft | 83.2 | 36.0 | 0.36 % | 0.0 |
| Surround Reverb | craft-libs (craft:surround_reverb) | 31.7 | 31.6 | 0.32 % | 0.0 |
| Graphic Phase Shifter | AudioCraft | 55.0 | 31.2 | 0.31 % | 0.1 |
| DeReverb | craft-libs (craft:dereverb) | 30.5 | 30.2 | 0.30 % | 0.1 |
| Convolution Reverb: Large Hall | AudioCraft | 43.1 | 30.0 | 0.30 % | 0.1 |
| Phaser | AudioCraft | 26.4 | 27.0 | 0.27 % | 0.0 |
| FFT Filter | craft-libs (craft:fft_filter) | 26.0 | 24.4 | 0.24 % | 0.5 |
| Convolution Reverb: Plate | AudioCraft | 37.6 | 24.2 | 0.24 % | 0.1 |
| Chorus/Flanger | craft-libs (craft:chorus_flanger) | 24.2 | 24.0 | 0.24 % | 0.0 |
| Multiband Compressor | AudioCraft | 23.5 | 23.8 | 0.24 % | 0.0 |
| Automatic Click Remover | craft-libs (craft:click_remover) | 23.3 | 23.6 | 0.24 % | 0.0 |
| Convolution Reverb: Medium Hall | AudioCraft | 34.6 | 21.5 | 0.21 % | 0.1 |
| Convolution Reverb | AudioCraft | 34.4 | 21.4 | 0.21 % | 0.1 |
| Tube-modeled Compressor | AudioCraft | 19.8 | 19.8 | 0.20 % | 0.0 |
| Hard Limiter | craft-libs (craft:limiter) | 19.1 | 18.4 | 0.18 % | 0.0 |
| Loudness Meter | craft-libs (craft:loudness_meter) | 18.0 | 18.0 | 0.18 % | 0.0 |
| Subharmonic | SoundCraft (subharmonic) | 16.6 | 16.6 | 0.17 % | 0.0 |
| Convolution Reverb: Small Room | AudioCraft | 29.7 | 16.6 | 0.17 % | 0.1 |
| Full Reverb | AudioCraft | 16.7 | 16.4 | 0.16 % | 0.0 |
| Surround Reverb | AudioCraft | 16.8 | 16.4 | 0.16 % | 0.0 |
| Studio Reverb | AudioCraft | 16.6 | 16.4 | 0.16 % | 0.0 |
| Enhance Speech | craft-libs (craft:speech_enhance) | 16.0 | 16.0 | 0.16 % | 0.0 |
| Guitar Suite | AudioCraft | 15.9 | 15.9 | 0.16 % | 0.0 |
| Ring Modulator | SoundCraft (ring_mod) | 10.6 | 14.6 | 0.15 % | 0.0 |
| Vocal Enhancer | craft-libs (craft:vocal_enhancer) | 15.1 | 13.9 | 0.14 % | 0.0 |
| Tube-modeled Compressor | craft-libs (craft:tube_compressor) | 13.9 | 13.7 | 0.14 % | 0.0 |
| FFT Filter | AudioCraft | 177.5 | 13.6 | 0.14 % | 0.1 |
| Chorus/Flanger | AudioCraft | 12.8 | 13.5 | 0.13 % | 0.0 |
| Flanger | AudioCraft | 13.0 | 13.4 | 0.13 % | 0.0 |
| Chorus | AudioCraft | 13.1 | 13.1 | 0.13 % | 0.0 |
| Multitap Delay | craft-libs (craft:multitap_delay) | 12.5 | 12.4 | 0.12 % | 1.6 |
| Channel Strip | SoundCraft (channel_strip) | 12.2 | 12.3 | 0.12 % | 0.0 |
| DeHum | craft-libs (craft:dehum) | 10.8 | 10.6 | 0.11 % | 0.0 |
| Analog Delay | craft-libs (craft:analog_delay) | 10.4 | 10.4 | 0.10 % | 1.0 |
| Dynamics | AudioCraft | 9.8 | 9.9 | 0.10 % | 0.0 |
| Dynamics Processing | AudioCraft | 9.8 | 9.9 | 0.10 % | 0.0 |
| Reverb | craft-libs (craft:reverb) | 10.1 | 9.8 | 0.10 % | 0.0 |
| Flanger | craft-libs (craft:flanger) | 9.9 | 9.8 | 0.10 % | 0.0 |
| Distortion | craft-libs (craft:distortion) | 9.4 | 9.6 | 0.10 % | 0.0 |
| Dynamics | craft-libs (craft:dynamics_rack) | 9.3 | 9.3 | 0.09 % | 0.0 |
| Auto Pan | SoundCraft (auto_pan) | 8.8 | 8.9 | 0.09 % | 0.0 |
| Compressor | craft-libs (craft:compressor) | 8.7 | 8.5 | 0.09 % | 0.0 |
| DeEsser | craft-libs (craft:deesser) | 8.5 | 8.4 | 0.08 % | 0.0 |
| Mastering | AudioCraft | 8.3 | 8.3 | 0.08 % | 0.0 |
| Single-band Compressor | AudioCraft | 7.7 | 7.6 | 0.08 % | 0.0 |
| Mastering | craft-libs (craft:mastering) | 7.4 | 7.5 | 0.07 % | 0.0 |
| Phaser | craft-libs (craft:phaser) | 7.4 | 7.3 | 0.07 % | 0.0 |
| Reverb | AudioCraft | 7.5 | 7.0 | 0.07 % | 0.0 |
| Vocal Enhancer | AudioCraft | 6.5 | 6.5 | 0.07 % | 0.0 |
| Analog Delay | AudioCraft | 6.1 | 6.2 | 0.06 % | 0.0 |
| Parametric Equalizer | AudioCraft | 6.1 | 6.2 | 0.06 % | 0.0 |
| Binauralizer - Ambisonics | craft-libs (craft:binauralizer) | 4.6 | 4.6 | 0.05 % | 0.0 |
| Distortion | AudioCraft | 4.5 | 4.6 | 0.05 % | 0.0 |
| DeHummer | AudioCraft | 4.1 | 4.1 | 0.04 % | 0.0 |
| Scientific Filter | craft-libs (craft:scientific_filter) | 3.9 | 3.9 | 0.04 % | 0.0 |
| Automatic Click Remover | AudioCraft | 66.6 | 3.9 | 0.04 % | 0.0 |
| Maximizer | craft-libs (craft:maximizer) | 3.9 | 3.9 | 0.04 % | 0.0 |
| DC Offset Removal | SoundCraft (dc_offset_removal) | 3.7 | 3.8 | 0.04 % | 0.0 |
| Echo | AudioCraft | 3.5 | 3.7 | 0.04 % | 0.0 |
| Scientific Filter | AudioCraft | 3.6 | 3.6 | 0.04 % | 0.0 |
| Simple Filter | AudioCraft | 3.5 | 3.6 | 0.04 % | 0.0 |
| Notch Filter | AudioCraft | 3.5 | 3.6 | 0.04 % | 0.0 |
| Expander / Gate | craft-libs (craft:gate) | 3.4 | 3.2 | 0.03 % | 0.0 |
| Dither | craft-libs (craft:dither) | 3.0 | 3.0 | 0.03 % | 0.0 |
| Delay | craft-libs (craft:delay) | 3.1 | 3.0 | 0.03 % | 0.2 |
| DeEsser | AudioCraft | 2.9 | 3.0 | 0.03 % | 0.0 |
| Bit Crusher | SoundCraft (lofi) | 1.3 | 2.6 | 0.03 % | 0.0 |
| Noise Gate | AudioCraft | 2.5 | 2.5 | 0.03 % | 0.0 |
| Rectifier | SoundCraft (rectifier) | 2.1 | 2.2 | 0.02 % | 0.0 |
| Loudness Meter | AudioCraft | 1.9 | 1.9 | 0.02 % | 0.0 |
| Loudness Radar Meter | AudioCraft | 1.8 | 1.9 | 0.02 % | 0.0 |
| Speech Volume Leveler | AudioCraft | 1.6 | 1.7 | 0.02 % | 0.0 |
| Time Shift | SoundCraft (time_shift) | 1.4 | 1.5 | 0.01 % | 0.0 |
| Hard Limiter | AudioCraft | 1.4 | 1.4 | 0.01 % | 0.0 |
| Delay | AudioCraft | 1.2 | 1.2 | 0.01 % | 0.0 |
| Center Channel Extractor | AudioCraft | 1.1 | 1.1 | 0.01 % | 0.0 |
| Graphic Equalizer (30 Bands) | craft-libs (craft:graphic_eq_30) | 0.8 | 0.8 | 0.01 % | 0.1 |
| Parametric Equalizer | craft-libs (craft:parametric_eq) | 0.8 | 0.8 | 0.01 % | 0.2 |
| Graphic Equalizer (20 Bands) | craft-libs (craft:graphic_eq_20) | 0.7 | 0.8 | 0.01 % | 0.0 |
| Graphic Equalizer (10 Bands) | craft-libs (craft:graphic_eq_10) | 0.7 | 0.8 | 0.01 % | 0.0 |
| Stereo Expander | craft-libs (craft:stereo_expander) | 0.7 | 0.8 | 0.01 % | 0.0 |
| Stereo Width | craft-libs (craft:stereo_width) | 0.7 | 0.8 | 0.01 % | 0.0 |
| Parametric Equalizer (full) | craft-libs (craft:parametric_eq_full) | 0.7 | 0.8 | 0.01 % | 0.1 |
| Simple 3-Band EQ | craft-libs (craft:simple_eq) | 0.7 | 0.7 | 0.01 % | 0.0 |
| Balance / Pan | craft-libs (craft:balance) | 0.7 | 0.7 | 0.01 % | 0.0 |
| Channel Volume | craft-libs (craft:channel_volume) | 0.7 | 0.7 | 0.01 % | 0.0 |
| Notch Filter | craft-libs (craft:notch_filter) | 0.7 | 0.7 | 0.01 % | 0.0 |
| Channel Mixer | craft-libs (craft:channel_mixer) | 0.6 | 0.7 | 0.01 % | 0.0 |
| Panner - Ambisonics | craft-libs (craft:ambisonics_panner) | 0.6 | 0.7 | 0.01 % | 0.0 |
| Mute | craft-libs (craft:mute) | 0.5 | 0.6 | 0.01 % | 0.0 |
| Amplify | craft-libs (craft:amplify) | 0.6 | 0.6 | 0.01 % | 0.0 |
| Graphic Equalizer | AudioCraft | 0.4 | 0.4 | 0.00 % | 0.0 |
| Invert | craft-libs (craft:invert) | 0.3 | 0.3 | 0.00 % | 0.0 |
| Channel Mixer | AudioCraft | 0.3 | 0.3 | 0.00 % | 0.0 |
| Swap Channels | craft-libs (craft:swap_channels) | 0.3 | 0.3 | 0.00 % | 0.0 |
| Fill Left with Right | craft-libs (craft:fill_left) | 0.3 | 0.3 | 0.00 % | 0.0 |
| Fill Right with Left | craft-libs (craft:fill_right) | 0.3 | 0.3 | 0.00 % | 0.0 |
| Amplify | AudioCraft | 0.1 | 0.2 | 0.00 % | 0.0 |
| Stereo Expander | AudioCraft | 0.2 | 0.2 | 0.00 % | 0.0 |

## What was optimised

AudioCraft's own effects were worked through from the slowest down. Each change gives the
same sound, which the tests check against the plain method:

- **Convolution Reverb** (all rooms): partitioned convolution. The response is cut into
  2048-sample pieces, and each block of input is transformed once and kept. Before this, a
  512k-point transform ran for every 4096 samples of the 6 s Cathedral, which could not keep
  up in real time. Each room is prepared once per sample rate and shared, and a mix change no
  longer rebuilds the reverb.
  Test: `the_partitioned_convolver_matches_direct_convolution`.
- **FFT Filter**: the 1023-tap filter runs through the same partitioned convolution in
  512-sample blocks. It was 1023 multiply-adds per sample, and it adds 11 ms of latency, which
  the engine compensates. The filter is designed with one inverse transform, where it took
  half a million cosines. A redrawn curve swaps the filter in place, so playback through it
  carries on.
  Test: `the_fir_filter_matches_the_plain_sum`.
- **DeNoise, Adaptive Noise Reduction, Hiss Reduction, DeReverb**:
  - The analysis window moves on by a hop per frame. It used to shift all 2048 samples for
    every incoming sample.
  - Stereo pairs share one transform: left in the real part, right in the imaginary part,
    split apart by symmetry.
  - Test: `stereo_spectral_effects_keep_each_channel_as_it_is_alone`.
- **Graphic Phase Shifter**: stereo shares one transform, as above.
- **Automatic Pitch Correction**:
  - The pitch search's difference function is two energies less twice a correlation, and the
    correlation for every lag comes from one transform pair. It took 1024 steps for each of
    800 lags.
  - The pitch ratio is worked out again only when the correction moves.
  - The second read head's fade is 1 minus the first one's.
  - Test: `the_fast_pitch_and_phase_searches_match_the_plain_ones`.
- **Automatic Phase Correction**: every shift is scored at once by FFT cross-correlation.
- **Automatic Click Remover**: the local average comes from running totals. It added 256
  values for every sample.

- **Convolution Reverb, every room**:
  - Each block's result and the dry sound are read straight from block buffers. Before this,
    every sample went through queues, which cost more than the convolution itself.
  - Stereo shares one transform each way.
- **Convolution Reverb, rooms over 4 s** (Cathedral): the first 16384 samples of the room in
  2048-sample pieces, the rest in 16384-sample pieces. The tail is heard late enough for the
  bigger pieces' wait, and it needs far fewer multiply-adds. The latency and the sound stay
  the same.
  Test: `a_long_room_with_its_tail_in_big_pieces_matches_direct_convolution`.

## Several cores and the graphics card

- **Export and mixdown**: these run on a worker with a progress window and Cancel, so the
  window never freezes. Each track's own sound (its clips, clip effects and rack) renders on
  its own core. Busses and the Master then mix in the usual order, so the result is the same
  sound bit for bit.
  Test: `a_mixdown_on_several_cores_matches_one_on_one_core`.
- **Stretch, pitch shift and resampling**: these share their blocks out over the cores.
- **Live playback**: stays on the audio thread alone, so it never waits on other cores.
- **Preferences > Effects**:
  - "Use several processor cores" (on by default).
  - "Most cores to use" (0 means all).
  - "Draw through the graphics card's own interface", which switches the window drawing from
    OpenGL to wgpu (Direct3D 12, Vulkan or Metal) the next time AudioCraft starts.
- **The effects themselves** run on the processor as vector instructions. A graphics card
  would add a frame of delay to live sound, so it does not help them.

Effects marked craft-libs or SoundCraft come from the shared libraries AudioCraft builds on.
They are listed for comparison and are changed in those libraries, not here.
