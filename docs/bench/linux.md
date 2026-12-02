# AudioCraft speed

AudioCraft 0.10.0 on linux x86_64 with 32 cores (32 used for offline work).

## Effects

Each effect plays 10 s of stereo at 48 kHz in 512-frame buffers (best of three runs). "Real time" is the share of one core it needs while playing.

| Effect | Code | ms / 10 s | Real time | Set-up (ms) |
|---|---|---:|---:|---:|
| Pitch Shifter | craft-libs (craft:pitch_shifter) | 88.9 | 0.89 % | 0.1 |
| Convolution Reverb | craft-libs (craft:convolution_reverb) | 53.2 | 0.53 % | 4.9 |
| Multiband Compressor | craft-libs (craft:multiband_compressor) | 45.9 | 0.46 % | 0.0 |
| Convolution Reverb: Cathedral | AudioCraft | 42.3 | 0.42 % | 0.9 |
| Surround Reverb | craft-libs (craft:surround_reverb) | 42.1 | 0.42 % | 0.0 |
| DeNoise | craft-libs (craft:denoise) | 41.0 | 0.41 % | 0.1 |
| Automatic Pitch Correction | AudioCraft | 38.4 | 0.38 % | 0.1 |
| Automatic Phase Correction | AudioCraft | 38.0 | 0.38 % | 0.0 |
| Adaptive Noise Reduction | AudioCraft | 36.5 | 0.37 % | 0.1 |
| DeNoise | AudioCraft | 36.4 | 0.36 % | 0.1 |
| Hiss Reduction | AudioCraft | 36.2 | 0.36 % | 0.1 |
| DeReverb | AudioCraft | 33.4 | 0.33 % | 0.1 |
| Chorus/Flanger | craft-libs (craft:chorus_flanger) | 32.7 | 0.33 % | 0.0 |
| GuitarSuite | craft-libs (craft:guitar_suite) | 31.8 | 0.32 % | 0.0 |
| Graphic Phase Shifter | AudioCraft | 28.7 | 0.29 % | 0.1 |
| Convolution Reverb: Large Hall | AudioCraft | 28.5 | 0.28 % | 0.1 |
| DeReverb | craft-libs (craft:dereverb) | 28.0 | 0.28 % | 0.1 |
| Phaser | AudioCraft | 23.9 | 0.24 % | 0.0 |
| FFT Filter | craft-libs (craft:fft_filter) | 22.4 | 0.22 % | 0.4 |
| Convolution Reverb: Plate | AudioCraft | 22.3 | 0.22 % | 0.1 |
| Automatic Click Remover | craft-libs (craft:click_remover) | 21.4 | 0.21 % | 0.0 |
| Convolution Reverb | AudioCraft | 20.3 | 0.20 % | 0.1 |
| Convolution Reverb: Medium Hall | AudioCraft | 20.1 | 0.20 % | 0.1 |
| Tube-modeled Compressor | AudioCraft | 18.0 | 0.18 % | 0.0 |
| Subharmonic | SoundCraft (subharmonic) | 17.8 | 0.18 % | 0.0 |
| Multiband Compressor | AudioCraft | 17.6 | 0.18 % | 0.0 |
| Hard Limiter | craft-libs (craft:limiter) | 16.7 | 0.17 % | 0.0 |
| Enhance Speech | craft-libs (craft:speech_enhance) | 16.5 | 0.17 % | 0.0 |
| Tube-modeled Compressor | craft-libs (craft:tube_compressor) | 16.4 | 0.16 % | 0.0 |
| Loudness Meter | craft-libs (craft:loudness_meter) | 16.1 | 0.16 % | 0.0 |
| Surround Reverb | AudioCraft | 15.7 | 0.16 % | 0.0 |
| Full Reverb | AudioCraft | 15.7 | 0.16 % | 0.0 |
| Studio Reverb | AudioCraft | 15.6 | 0.16 % | 0.0 |
| Convolution Reverb: Small Room | AudioCraft | 15.3 | 0.15 % | 0.1 |
| Multitap Delay | craft-libs (craft:multitap_delay) | 14.0 | 0.14 % | 2.8 |
| Channel Strip | SoundCraft (channel_strip) | 13.0 | 0.13 % | 0.0 |
| Flanger | craft-libs (craft:flanger) | 12.4 | 0.12 % | 0.0 |
| Analog Delay | craft-libs (craft:analog_delay) | 12.1 | 0.12 % | 2.4 |
| Vocal Enhancer | craft-libs (craft:vocal_enhancer) | 12.1 | 0.12 % | 0.0 |
| FFT Filter | AudioCraft | 12.0 | 0.12 % | 0.1 |
| Guitar Suite | AudioCraft | 11.8 | 0.12 % | 0.0 |
| DeHum | craft-libs (craft:dehum) | 10.5 | 0.11 % | 0.0 |
| Reverb | craft-libs (craft:reverb) | 10.1 | 0.10 % | 0.0 |
| Flanger | AudioCraft | 9.6 | 0.10 % | 0.0 |
| Chorus | AudioCraft | 9.5 | 0.10 % | 0.0 |
| Chorus/Flanger | AudioCraft | 9.4 | 0.09 % | 0.0 |
| Ring Modulator | SoundCraft (ring_mod) | 9.2 | 0.09 % | 0.0 |
| DeEsser | craft-libs (craft:deesser) | 9.1 | 0.09 % | 0.0 |
| Mastering | AudioCraft | 8.5 | 0.08 % | 0.0 |
| Dynamics Processing | AudioCraft | 8.1 | 0.08 % | 0.0 |
| Dynamics | AudioCraft | 8.0 | 0.08 % | 0.0 |
| Phaser | craft-libs (craft:phaser) | 7.7 | 0.08 % | 0.0 |
| Mastering | craft-libs (craft:mastering) | 7.3 | 0.07 % | 0.0 |
| Auto Pan | SoundCraft (auto_pan) | 6.8 | 0.07 % | 0.0 |
| Reverb | AudioCraft | 6.8 | 0.07 % | 0.0 |
| Dynamics | craft-libs (craft:dynamics_rack) | 6.7 | 0.07 % | 0.0 |
| Vocal Enhancer | AudioCraft | 6.5 | 0.06 % | 0.0 |
| Compressor | craft-libs (craft:compressor) | 6.4 | 0.06 % | 0.0 |
| Distortion | craft-libs (craft:distortion) | 6.2 | 0.06 % | 0.0 |
| Parametric Equalizer | AudioCraft | 6.0 | 0.06 % | 0.0 |
| Single-band Compressor | AudioCraft | 5.6 | 0.06 % | 0.0 |
| Binauralizer - Ambisonics | craft-libs (craft:binauralizer) | 5.2 | 0.05 % | 0.0 |
| Analog Delay | AudioCraft | 4.6 | 0.05 % | 0.0 |
| DeHummer | AudioCraft | 4.0 | 0.04 % | 0.0 |
| Scientific Filter | craft-libs (craft:scientific_filter) | 3.8 | 0.04 % | 0.0 |
| DC Offset Removal | SoundCraft (dc_offset_removal) | 3.8 | 0.04 % | 0.0 |
| Maximizer | craft-libs (craft:maximizer) | 3.7 | 0.04 % | 0.0 |
| Delay | craft-libs (craft:delay) | 3.7 | 0.04 % | 0.1 |
| Automatic Click Remover | AudioCraft | 3.6 | 0.04 % | 0.0 |
| Dither | craft-libs (craft:dither) | 3.6 | 0.04 % | 0.0 |
| Expander / Gate | craft-libs (craft:gate) | 3.5 | 0.04 % | 0.0 |
| Scientific Filter | AudioCraft | 3.5 | 0.03 % | 0.0 |
| Echo | AudioCraft | 3.5 | 0.03 % | 0.0 |
| Simple Filter | AudioCraft | 3.4 | 0.03 % | 0.0 |
| Notch Filter | AudioCraft | 3.4 | 0.03 % | 0.0 |
| DeEsser | AudioCraft | 3.1 | 0.03 % | 0.0 |
| Distortion | AudioCraft | 2.9 | 0.03 % | 0.0 |
| Noise Gate | AudioCraft | 2.8 | 0.03 % | 0.0 |
| Rectifier | SoundCraft (rectifier) | 2.1 | 0.02 % | 0.0 |
| Loudness Radar Meter | AudioCraft | 2.0 | 0.02 % | 0.0 |
| Loudness Meter | AudioCraft | 2.0 | 0.02 % | 0.0 |
| Bit Crusher | SoundCraft (lofi) | 2.0 | 0.02 % | 0.0 |
| Speech Volume Leveler | AudioCraft | 1.5 | 0.02 % | 0.0 |
| Time Shift | SoundCraft (time_shift) | 1.4 | 0.01 % | 0.0 |
| Hard Limiter | AudioCraft | 1.3 | 0.01 % | 0.0 |
| Delay | AudioCraft | 1.1 | 0.01 % | 0.0 |
| Center Channel Extractor | AudioCraft | 1.0 | 0.01 % | 0.0 |
| Parametric Equalizer | craft-libs (craft:parametric_eq) | 0.8 | 0.01 % | 0.1 |
| Graphic Equalizer (30 Bands) | craft-libs (craft:graphic_eq_30) | 0.8 | 0.01 % | 0.1 |
| Channel Volume | craft-libs (craft:channel_volume) | 0.8 | 0.01 % | 0.0 |
| Graphic Equalizer (10 Bands) | craft-libs (craft:graphic_eq_10) | 0.8 | 0.01 % | 0.0 |
| Graphic Equalizer (20 Bands) | craft-libs (craft:graphic_eq_20) | 0.8 | 0.01 % | 0.0 |
| Simple 3-Band EQ | craft-libs (craft:simple_eq) | 0.7 | 0.01 % | 0.0 |
| Parametric Equalizer (full) | craft-libs (craft:parametric_eq_full) | 0.7 | 0.01 % | 0.0 |
| Stereo Expander | craft-libs (craft:stereo_expander) | 0.7 | 0.01 % | 0.0 |
| Notch Filter | craft-libs (craft:notch_filter) | 0.6 | 0.01 % | 0.0 |
| Channel Mixer | craft-libs (craft:channel_mixer) | 0.6 | 0.01 % | 0.0 |
| Mute | craft-libs (craft:mute) | 0.6 | 0.01 % | 0.0 |
| Panner - Ambisonics | craft-libs (craft:ambisonics_panner) | 0.6 | 0.01 % | 0.0 |
| Balance / Pan | craft-libs (craft:balance) | 0.6 | 0.01 % | 0.0 |
| Stereo Width | craft-libs (craft:stereo_width) | 0.5 | 0.01 % | 0.0 |
| Amplify | craft-libs (craft:amplify) | 0.5 | 0.00 % | 0.0 |
| Graphic Equalizer | AudioCraft | 0.4 | 0.00 % | 0.0 |
| Channel Mixer | AudioCraft | 0.3 | 0.00 % | 0.0 |
| Invert | craft-libs (craft:invert) | 0.2 | 0.00 % | 0.0 |
| Swap Channels | craft-libs (craft:swap_channels) | 0.2 | 0.00 % | 0.0 |
| Fill Right with Left | craft-libs (craft:fill_right) | 0.2 | 0.00 % | 0.0 |
| Fill Left with Right | craft-libs (craft:fill_left) | 0.2 | 0.00 % | 0.0 |
| Amplify | AudioCraft | 0.1 | 0.00 % | 0.0 |
| Stereo Expander | AudioCraft | 0.1 | 0.00 % | 0.0 |

## Offline work

On 15 s of stereo at 48 kHz (best of three runs).

| Job | ms |
|---|---:|
| Stretch 15 s to 200 % | 72.9 |
| Stretch 15 s to 50 % | 16.4 |
| Pitch shift 15 s by +7 semitones | 81.6 |
| Resample 15 s from 48 to 44.1 kHz | 17.2 |
