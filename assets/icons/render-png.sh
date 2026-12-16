#!/bin/sh
# Renders the icon to PNG sizes for tools that need them. Output is not committed.
# Usage: render-png.sh OUTPUT_DIR   (needs ImageMagick or rsvg-convert)
set -eu
here=$(dirname "$0")
out=${1:?usage: render-png.sh OUTPUT_DIR}
src="$here/io.github.baptgosse.OpenStentor.svg"
mkdir -p "$out"
for size in 16 24 32 48 64 128 256 512; do
    if command -v rsvg-convert >/dev/null 2>&1; then
        rsvg-convert -w "$size" -h "$size" -o "$out/openstentor-$size.png" "$src"
    else
        magick -background none -density 1024 "$src" -resize "${size}x${size}" "$out/openstentor-$size.png"
    fi
done
