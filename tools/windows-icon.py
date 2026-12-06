#!/usr/bin/env python3
"""Packs square PNG images into a Windows icon (.ico) that stores them as PNG,
as Windows Vista and later read it: a few tens of KB instead of the hundreds
that uncompressed bitmaps take. Made for crates/game-desktop/icon.ico:

    for size in 256 64 48 32 24 16; do
      magick crates/game-web/www/icons/icon-512.png -resize ${size}x${size} -strip "PNG32:/tmp/icon-$size.png"
    done
    python3 tools/windows-icon.py crates/game-desktop/icon.ico /tmp/icon-{256,64,48,32,24,16}.png
"""

import struct
import sys


def png_size(data: bytes) -> tuple[int, int]:
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise ValueError("not a PNG image")
    return struct.unpack(">II", data[16:24])


def main() -> None:
    if len(sys.argv) < 3:
        sys.exit("usage: windows-icon.py OUTPUT.ico IMAGE.png...")
    output, inputs = sys.argv[1], sys.argv[2:]
    images = []
    for path in inputs:
        with open(path, "rb") as file:
            data = file.read()
        width, height = png_size(data)
        if width != height or width > 256:
            sys.exit(f"{path}: {width} × {height}, but icons are square and at most 256 × 256")
        images.append((width, data))

    # ICONDIR, then one ICONDIRENTRY per image (a size of 256 is written as 0),
    # then the images themselves.
    offset = 6 + 16 * len(images)
    header = struct.pack("<HHH", 0, 1, len(images))
    entries = b""
    for size, data in images:
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    with open(output, "wb") as file:
        file.write(header + entries + b"".join(data for _, data in images))


if __name__ == "__main__":
    main()
