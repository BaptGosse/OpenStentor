#!/usr/bin/env python3
"""Renders the icon files of Windows (openstentor.ico) and macOS (openstentor.icns).

Run it again when the SVG changes, and commit the results: the Windows resource compiler and the
application bundle need them at build time. Needs ImageMagick or rsvg-convert.
"""

import pathlib
import shutil
import struct
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
SOURCE = HERE / "io.github.baptgosse.OpenStentor.svg"
ICO_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
ICNS_TYPES = {
    b"ic11": 32,
    b"ic12": 64,
    b"ic07": 128,
    b"ic13": 256,
    b"ic08": 256,
    b"ic14": 512,
    b"ic09": 512,
    b"ic10": 1024,
}


def png(size):
    if shutil.which("rsvg-convert"):
        command = ["rsvg-convert", "-w", str(size), "-h", str(size), str(SOURCE)]
    else:
        density = str(96 * max(1, size * 2 // 512))
        command = ["magick", "-background", "none", "-density", density, str(SOURCE)]
        command += ["-resize", f"{size}x{size}", "-strip", "-depth", "8", "PNG32:-"]
    return subprocess.run(command, check=True, capture_output=True).stdout


def ico(images):
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = len(header) + 16 * len(images)
    entries, data = b"", b""
    for size, image in images:
        side = size % 256
        entries += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(image), offset + len(data))
        data += image
    return header + entries + data


def icns(images):
    body = b"".join(kind + struct.pack(">I", len(image) + 8) + image for kind, image in images)
    return b"icns" + struct.pack(">I", len(body) + 8) + body


def main():
    images = {size: png(size) for size in {*ICO_SIZES, *ICNS_TYPES.values()}}
    (HERE / "openstentor.ico").write_bytes(ico([(size, images[size]) for size in ICO_SIZES]))
    (HERE / "openstentor.icns").write_bytes(icns([(k, images[size]) for k, size in ICNS_TYPES.items()]))


main()
