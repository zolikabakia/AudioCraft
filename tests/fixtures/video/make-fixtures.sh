#!/usr/bin/env bash
# Builds the video fixtures for the CraftLibs reader tests (run once, with any FFmpeg).
# A 160x96 picture, red above and blue below, with a white square moving right, and a 440 Hz
# tone, 2 s long, in each container and codec AudioCraft reads (and a few it can't).
set -u
F="$1"; OUT="$2"; mkdir -p "$OUT"
V="color=c=0xC03020:s=160x96:r=25:d=2[bg];color=c=0x2060C0:s=160x48:r=25:d=2[lo];color=c=white:s=16x16:r=25:d=2[box];[bg][lo]overlay=0:48[t];[t][box]overlay=x='t*40':y=40[v]"
A="sine=f=440:sample_rate=48000:d=2"
mk() { # name, video args..., -- audio args...
  local name="$1"; shift
  local va=() aa=(); while [ "$1" != "--" ]; do va+=("$1"); shift; done; shift; aa=("$@")
  if "$F" -hide_banner -loglevel error -y -filter_complex "$V" -f lavfi -i "$A" -map "[v]" -map 0:a "${va[@]}" "${aa[@]}" -t 2 "$OUT/$name" 2>"$OUT/$name.err"; then
    echo "ok   $name $(stat -c %s "$OUT/$name")"
  else echo "FAIL $name: $(head -c 300 "$OUT/$name.err")"; fi
}
G="-g 25 -pix_fmt yuv420p"
mk h264-aac.mp4        -c:v libopenh264 $G -b:v 400k -- -c:a aac -b:a 96k
mk hevc-aac.mp4        -c:v hevc_mf $G -- -c:a aac -b:a 96k
mk av1-opus.mp4        -c:v libaom-av1 $G -cpu-used 8 -b:v 200k -- -c:a libopus -b:a 64k
mk mpeg4-mp3.mp4       -c:v mpeg4 $G -q:v 4 -- -c:a libmp3lame -b:a 96k
mk h264-aac.m4v        -c:v libopenh264 $G -b:v 400k -- -c:a aac -b:a 96k
mk h264-aac.3gp        -c:v libopenh264 $G -b:v 400k -- -c:a aac -b:a 96k
mk prores-pcm.mov      -c:v prores_ks -profile:v 0 -pix_fmt yuv422p10le -- -c:a pcm_s16le
mk mjpeg-alac.mov      -c:v mjpeg -pix_fmt yuvj420p -q:v 4 -- -c:a alac
mk dnxhr-pcm.mov       -c:v dnxhd -profile:v dnxhr_lb -pix_fmt yuv422p -- -c:a pcm_s24le
mk h264-flac.mkv       -c:v libopenh264 $G -b:v 400k -- -c:a flac
mk vp9-vorbis.mkv      -c:v libvpx-vp9 $G -b:v 200k -deadline realtime -- -c:a libvorbis -q:a 3
mk mpeg2-ac3.mkv       -c:v mpeg2video $G -q:v 4 -- -c:a ac3 -b:a 128k
mk ffv1-pcm.mkv        -c:v ffv1 -level 3 -coder 1 -context 1 $G -- -c:a pcm_s16le
mk ffv1-golomb-pcm.mkv -c:v ffv1 -level 3 $G -- -c:a pcm_s16le
mk vp8-vorbis.webm     -c:v libvpx $G -b:v 200k -deadline realtime -- -c:a libvorbis -q:a 3
mk vp9-opus.webm       -c:v libvpx-vp9 $G -b:v 200k -deadline realtime -- -c:a libopus -b:a 64k
mk av1-opus.webm       -c:v libaom-av1 $G -cpu-used 8 -b:v 200k -- -c:a libopus -b:a 64k
mk mjpeg-pcm.avi       -c:v mjpeg -pix_fmt yuvj420p -q:v 4 -- -c:a pcm_s16le
mk h264-mp3.avi        -c:v libopenh264 $G -b:v 400k -- -c:a libmp3lame -b:a 96k
mk mpeg4-mp3.avi       -c:v mpeg4 $G -q:v 4 -vtag XVID -- -c:a libmp3lame -b:a 96k
mk mpeg2-mp2.mpg       -c:v mpeg2video $G -q:v 4 -f vob -- -c:a mp2 -b:a 128k
mk mpeg1-mp2.mpg       -c:v mpeg1video $G -q:v 4 -- -c:a mp2 -b:a 128k
mk h264-aac.ts         -c:v libopenh264 $G -b:v 400k -- -c:a aac -b:a 96k
mk mpeg2-ac3.ts        -c:v mpeg2video $G -q:v 4 -- -c:a ac3 -b:a 128k
mk hevc-eac3.mts       -c:v hevc_mf $G -f mpegts -mpegts_m2ts_mode 1 -- -c:a eac3 -b:a 128k
mk theora-vorbis.ogv   -c:v libtheora $G -q:v 6 -- -c:a libvorbis -q:a 3
# The intra-only ones (ProRes, DNxHR at 256x144, FFV1, Motion JPEG) were then made again at
# -t 0.4 to keep them small.
# formats CraftLibs can't read (the converter's tests)
mk wmv2-wmav2.wmv      -c:v wmv2 $G -q:v 4 -- -c:a wmav2 -b:a 96k
mk flv1-mp3.flv        -c:v flv $G -q:v 4 -- -c:a libmp3lame -b:a 96k -ar 44100
mk h264-dts.mkv        -c:v libopenh264 $G -b:v 400k -- -c:a dca -strict -2 -b:a 768k
mk h264-amr.3gp        -c:v libopenh264 $G -b:v 400k -- -c:a libopencore_amrnb -ar 8000 -ac 1 -b:a 12.2k
