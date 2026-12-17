"""Convert P6 previews to portable PNG using only the Python standard library."""
from pathlib import Path
import struct
import sys
import zlib


def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))


for source in Path(sys.argv[1]).glob("*.ppm"):
    magic, dims, maxval, rgb = source.read_bytes().split(b"\n", 3)
    width, height = map(int, dims.split())
    assert magic == b"P6" and maxval == b"255" and len(rgb) == width * height * 3
    stride = width * 3
    scanlines = b"".join(b"\x00" + rgb[i:i + stride] for i in range(0, len(rgb), stride))
    source.with_suffix(".png").write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(scanlines)) + chunk(b"IEND", b"")
    )
