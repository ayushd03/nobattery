#!/usr/bin/env python3
"""Raster launcher icons from the same 32px battery glyph as apps/desktop/src/icon.rs."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GLYPH = 32
# Same rects as icon.rs: (x, y, w, h, alpha) on a transparent field.
RECTS = [
    (4, 10, 22, 12, 255),
    (6, 12, 18, 8, 0),
    (26, 13, 3, 6, 255),
    (7, 13, 10, 6, 220),
]


def fill_rect(px: list[int], size: int, x: int, y: int, w: int, h: int, r: int, g: int, b: int, a: int) -> None:
    for row in range(y, min(y + h, size)):
        for col in range(x, min(x + w, size)):
            i = (row * size + col) * 4
            px[i] = r
            px[i + 1] = g
            px[i + 2] = b
            px[i + 3] = a


def glyph_rgba(out: int) -> list[int]:
    scale = out // GLYPH
    px = [0] * (out * out * 4)
    for x, y, w, h, a in RECTS:
        fill_rect(px, out, x * scale, y * scale, w * scale, h * scale, 0, 0, 0, a)
    return px


def composite(src: list[int], size: int, bg: tuple[int, int, int]) -> list[int]:
    out = []
    br, bgc, bb = bg
    for i in range(0, len(src), 4):
        a = src[i + 3] / 255.0
        out.extend(
            [
                int(src[i] * a + br * (1 - a)),
                int(src[i + 1] * a + bgc * (1 - a)),
                int(src[i + 2] * a + bb * (1 - a)),
                255,
            ]
        )
    return out


def padded(src: list[int], src_size: int, canvas: int) -> list[int]:
    origin = (canvas - src_size) // 2
    px = [0] * (canvas * canvas * 4)
    for row in range(src_size):
        for col in range(src_size):
            si = (row * src_size + col) * 4
            di = ((row + origin) * canvas + (col + origin)) * 4
            px[di : di + 4] = src[si : si + 4]
    return px


def write_png(path: Path, px: list[int], size: int, alpha: bool) -> None:
    channels = 4 if alpha else 3
    raw = bytearray()
    for row in range(size):
        raw.append(0)
        for col in range(size):
            i = (row * size + col) * 4
            raw.extend(px[i : i + channels] if alpha else px[i : i + 3])

    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    color = 6 if alpha else 2
    ihdr = struct.pack(">IIBBBBB", size, size, 8, color, 0, 0, 0)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    )
    print(f"wrote {path}")


def main() -> None:
    bg = (237, 237, 237)
    glyph_1024 = glyph_rgba(1024)
    ios = composite(glyph_1024, 1024, bg)
    write_png(
        ROOT / "apps/ios/Assets.xcassets/AppIcon.appiconset/AppIcon.png",
        ios,
        1024,
        alpha=False,
    )

    for density, size in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)]:
        g = glyph_rgba(size)
        # Leave a little margin so the battery is not clipped by the mask.
        inner = (size * 5) // 6
        inner -= inner % GLYPH
        if inner < GLYPH:
            inner = GLYPH
        g = glyph_rgba(inner)
        canvas = padded(g, inner, size)
        write_png(
            ROOT / f"apps/android/app/src/main/res/mipmap-{density}/ic_launcher.png",
            composite(canvas, size, bg),
            size,
            alpha=False,
        )
        write_png(
            ROOT / f"apps/android/app/src/main/res/mipmap-{density}/ic_launcher_round.png",
            composite(canvas, size, bg),
            size,
            alpha=False,
        )


if __name__ == "__main__":
    main()
