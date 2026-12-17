#!/usr/bin/env bash
# Captions + encode. Usage: compose.sh FRAMES_DIR OUT_DIR
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
frames="$1"; out="$2"; mkdir -p "$out"
python3 "$here/captions.py" "$out/caps"
for lang in en ru; do
  ffmpeg -loglevel error -y -framerate 24 -i "$frames/%04d.png" \
    -loop 1 -framerate 24 -i "$out/caps/labels-$lang.png" \
    -loop 1 -framerate 24 -i "$out/caps/end-$lang.png" \
    -filter_complex "[0:v]tpad=stop_mode=clone:stop_duration=2[bg];\
[2:v]format=rgba,fade=in:st=4.4:d=0.6:alpha=1[end];\
[bg][1:v]overlay=shortest=1[a];[a][end]overlay=shortest=1,format=yuv420p" \
    -t 8.5 -c:v libx264 -crf 20 -preset slow -movflags +faststart "$out/two-towers.$lang.mp4"
  tmp="$(mktemp -d)"
  ffmpeg -loglevel error -y -i "$out/two-towers.$lang.mp4" -vf "fps=15,scale=960:-1:flags=lanczos" "$tmp/%04d.png"
  img2webp -loop 0 -lossy -q 72 -m 6 -d 67 "$tmp"/*.png -o "$out/two-towers.$lang.webp" >/dev/null
  rm -rf "$tmp"
  ffmpeg -loglevel error -y -sseof -0.1 -i "$out/two-towers.$lang.mp4" -frames:v 1 -update 1 -q:v 3 "$out/two-towers.$lang.end.jpg"
  ffmpeg -loglevel error -y -i "$out/two-towers.$lang.mp4" -frames:v 1 -q:v 3 "$out/two-towers.$lang.poster.jpg"
done
rm -rf "$out/caps"
ls -la "$out"
