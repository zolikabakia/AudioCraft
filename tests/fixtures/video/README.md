# Video fixtures

Small test files for AudioCraft's CraftLibs video reader (`src/movie.rs`) and the converter
for formats CraftLibs can't read. Each holds the same synthetic content: a 160×96 picture (256×144
for DNxHR), red (`#C03020`) above and blue (`#2060C0`) below, with a 16×16 white square moving
right at 40 pixels a second, 25 frames a second, and a 440 Hz sine tone at 48 kHz. The clips
are 2 s long, except the intra-only ones (ProRes, DNxHR, FFV1, Motion JPEG), which are 0.4 s.

They were made on 2026-12-13 with `make-fixtures.sh` and FFmpeg's built-in `color` and `sine`
sources, so they contain no third-party material. They are part of AudioCraft and covered by its
licence (see `LICENSE`).

| File | Container | Picture | Sound | AudioCraft reads it |
|---|---|---|---|---|
| `h264-aac.mp4`, `.m4v`, `.3gp` | MP4 | H.264 | AAC | yes |
| `av1-opus.mp4` | MP4 | AV1 | Opus | yes |
| `mpeg4-mp3.mp4` | MP4 | MPEG-4 Part 2 | MP3 | sound only |
| `prores-pcm.mov` | QuickTime | ProRes 422 Proxy | PCM 16-bit | yes |
| `mjpeg-alac.mov` | QuickTime | Motion JPEG | ALAC | yes |
| `dnxhr-pcm.mov` | QuickTime | DNxHR LB | PCM 24-bit | yes |
| `h264-flac.mkv` | Matroska | H.264 | FLAC | yes |
| `vp9-vorbis.mkv` | Matroska | VP9 | Vorbis | yes |
| `mpeg2-ac3.mkv` | Matroska | MPEG-2 | AC-3 | yes |
| `ffv1-pcm.mkv` | Matroska | FFV1 (range coder) | PCM 16-bit | yes |
| `ffv1-golomb-pcm.mkv` | Matroska | FFV1 (Golomb-Rice coder) | PCM 16-bit | sound only: converter for the picture |
| `vp8-vorbis.webm` | WebM | VP8 | Vorbis | yes |
| `vp9-opus.webm`, `av1-opus.webm` | WebM | VP9, AV1 | Opus | yes |
| `mjpeg-pcm.avi` | AVI | Motion JPEG | PCM 16-bit | yes |
| `h264-mp3.avi` | AVI | H.264 | MP3 | yes |
| `mpeg4-mp3.avi` | AVI | MPEG-4 Part 2 (Xvid) | MP3 | sound only |
| `mpeg2-mp2.mpg`, `mpeg1-mp2.mpg` | MPEG program stream | MPEG-2, MPEG-1 | MP2 | yes |
| `h264-aac.ts` | MPEG transport stream | H.264 | AAC | yes |
| `mpeg2-ac3.ts` | MPEG transport stream | MPEG-2 | AC-3 | yes |
| `theora-vorbis.ogv` | Ogg | Theora | Vorbis | yes |
| `wmv2-wmav2.wmv` | ASF | WMV 8 | WMA 2 | no: converter |
| `flv1-mp3.flv` | FLV | Sorenson H.263 | MP3 | no: converter |
| `h264-dts.mkv` | Matroska | H.264 | DTS | picture only: converter for the sound |
| `h264-amr.3gp` | MP4 (3GP) | H.264 | AMR-NB | picture only: converter for the sound |
| `tone.wma`, `tone.amr` | ASF, AMR | — | WMA 2, AMR-NB | no: converter |

There is no HEVC fixture: the FFmpeg build used had no HEVC encoder that ran on this computer.
HEVC goes through the same craft-video `TrackDecoder` as the codecs tested here, but has not been
tried on a real file yet.
