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
