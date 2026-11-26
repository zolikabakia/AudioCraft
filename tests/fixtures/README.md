# Audio test fixtures

AudioCraft's own test files: two sine tones (440 Hz left at 1/16 of full scale, 660 Hz right
at 1/32, 0.5 s, 44.1 kHz stereo), written on 2026-11-26 by the FFmpeg bundled in
`vendor/ffmpeg` from its `sine` test source, so they contain nothing from anyone else's work.
Licence: the same as AudioCraft (MIT).

```
SRC='-f lavfi -i sine=frequency=440:sample_rate=44100:duration=0.5
     -f lavfi -i sine=frequency=660:sample_rate=44100:duration=0.5
     -filter_complex [0:a]volume=0.5[l];[1:a]volume=0.25[r];[l][r]join=inputs=2:channel_layout=stereo[a]
     -map [a]'
ffmpeg $SRC -c:a pcm_s16le s16.wav        # also pcm_s24le s24.wav, pcm_f32le f32.wav, pcm_u8 u8.wav
ffmpeg $SRC -c:a pcm_s16be s16.aiff
ffmpeg $SRC -c:a flac s16.flac            # and -sample_fmt s32 -bits_per_raw_sample 24 s24.flac
ffmpeg $SRC -c:a libmp3lame -b:a 128k tone.mp3
ffmpeg $SRC -c:a libvorbis -q:a 4 tone.ogg
ffmpeg $SRC -c:a aac -b:a 128k tone.m4a
ffmpeg $SRC -c:a alac alac.m4a
ffmpeg $SRC -c:a pcm_s16le tone.caf
ffmpeg $SRC -c:a flac tone.mka
```

(each with `-fflags +bitexact -map_metadata -1`). `src/tests_codec.rs` checks what AudioCraft
decodes from them.
