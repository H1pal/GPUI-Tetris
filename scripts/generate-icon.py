#!/usr/bin/env python3
"""Generate assets/AppIcon.icns for the GPUI Tetris macOS bundle.

The master 1024x1024 PNG is rendered with only the Python standard library so
the icon can be reproduced without image dependencies. `sips` and `iconutil`
(from macOS) convert it into the .icns container.
"""

from __future__ import annotations

import math
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from pathlib import Path

SIZE = 1024
GRID_ORIGIN = 176.0
GRID_CELL = 84.0
GRID_COLUMNS = 8
GRID_ROWS = 8
BLOCK_PADDING = 6.0

Color = tuple[int, int, int]


def clamp(value: float) -> float:
    return 0.0 if value < 0.0 else 1.0 if value > 1.0 else value


def rounded_rect_coverage(
    px: float, py: float, x0: float, y0: float, x1: float, y1: float, radius: float
) -> float:
    """Coverage in [0, 1] for a rounded rectangle sampled at a pixel center."""
    cx = (x0 + x1) / 2.0
    cy = (y0 + y1) / 2.0
    hx = (x1 - x0) / 2.0 - radius
    hy = (y1 - y0) / 2.0 - radius
    qx = abs(px - cx) - hx
    qy = abs(py - cy) - hy
    outside = math.hypot(max(qx, 0.0), max(qy, 0.0))
    inside = min(max(qx, qy), 0.0)
    distance = outside + inside - radius
    return clamp(0.5 - distance)


def blend_pixel(
    pixels: bytearray,
    x: int,
    y: int,
    color: Color,
    alpha: float,
) -> None:
    if alpha <= 0.0:
        return
    index = (y * SIZE + x) * 4
    src_a = alpha
    dst_a = pixels[index + 3] / 255.0
    out_a = src_a + dst_a * (1.0 - src_a)
    if out_a <= 0.0:
        return
    for channel, value in enumerate(color):
        dst = pixels[index + channel] / 255.0
        out = (value / 255.0 * src_a + dst * dst_a * (1.0 - src_a)) / out_a
        pixels[index + channel] = int(clamp(out) * 255.0 + 0.5)
    pixels[index + 3] = int(clamp(out_a) * 255.0 + 0.5)


def draw_rounded_rect(
    pixels: bytearray,
    x0: float,
    y0: float,
    x1: float,
    y1: float,
    radius: float,
    color: Color,
    alpha: float = 1.0,
    top_color: Color | None = None,
) -> None:
    left = max(0, int(math.floor(x0)) - 1)
    right = min(SIZE - 1, int(math.ceil(x1)) + 1)
    top = max(0, int(math.floor(y0)) - 1)
    bottom = min(SIZE - 1, int(math.ceil(y1)) + 1)
    height = max(1.0, y1 - y0)
    for y in range(top, bottom + 1):
        for x in range(left, right + 1):
            coverage = rounded_rect_coverage(x + 0.5, y + 0.5, x0, y0, x1, y1, radius)
            if coverage <= 0.0:
                continue
            if top_color is not None:
                t = clamp((y + 0.5 - y0) / height)
                pixel_color = (
                    int(top_color[0] + (color[0] - top_color[0]) * t),
                    int(top_color[1] + (color[1] - top_color[1]) * t),
                    int(top_color[2] + (color[2] - top_color[2]) * t),
                )
            else:
                pixel_color = color
            blend_pixel(pixels, x, y, pixel_color, alpha * coverage)


def draw_rect(
    pixels: bytearray,
    x0: float,
    y0: float,
    x1: float,
    y1: float,
    color: Color,
    alpha: float,
) -> None:
    left = max(0, int(math.floor(x0)))
    right = min(SIZE, int(math.ceil(x1)))
    top = max(0, int(math.floor(y0)))
    bottom = min(SIZE, int(math.ceil(y1)))
    for y in range(top, bottom):
        for x in range(left, right):
            blend_pixel(pixels, x, y, color, alpha)


def shade(color: Color, factor: float) -> Color:
    if factor >= 1.0:
        return tuple(min(255, int(c + (255 - c) * (factor - 1.0))) for c in color)
    return tuple(int(c * factor) for c in color)


def draw_block(
    pixels: bytearray,
    column: int,
    row: int,
    color: Color,
) -> None:
    x0 = GRID_ORIGIN + column * GRID_CELL + BLOCK_PADDING
    y0 = GRID_ORIGIN + row * GRID_CELL + BLOCK_PADDING
    x1 = GRID_ORIGIN + (column + 1) * GRID_CELL - BLOCK_PADDING
    y1 = GRID_ORIGIN + (row + 1) * GRID_CELL - BLOCK_PADDING

    # Soft shadow underneath, then a beveled block with a lighter top edge.
    draw_rounded_rect(pixels, x0 + 5, y0 + 7, x1 + 5, y1 + 7, 18, (0, 0, 0), 0.35)
    draw_rounded_rect(
        pixels,
        x0,
        y0,
        x1,
        y1,
        18,
        shade(color, 0.78),
        top_color=color,
    )
    draw_rounded_rect(
        pixels,
        x0 + 7,
        y0 + 7,
        x1 - 7,
        y1 - 7,
        12,
        shade(color, 1.12),
        alpha=0.35,
    )
    draw_rect(pixels, x0 + 16, y0 + 14, x1 - 28, y0 + 22, (255, 255, 255), 0.28)


def render_icon() -> bytearray:
    pixels = bytearray(SIZE * SIZE * 4)

    # Rounded app tile with a subtle vertical gradient and rim.
    draw_rounded_rect(
        pixels,
        52,
        52,
        SIZE - 52,
        SIZE - 52,
        220,
        (7, 11, 22),
        top_color=(24, 37, 66),
    )
    draw_rounded_rect(
        pixels,
        76,
        76,
        SIZE - 76,
        SIZE - 76,
        198,
        (17, 25, 44),
        alpha=0.35,
    )

    # Playfield panel and grid lines.
    panel_x0 = GRID_ORIGIN - 24
    panel_y0 = GRID_ORIGIN - 24
    panel_x1 = GRID_ORIGIN + GRID_COLUMNS * GRID_CELL + 24
    panel_y1 = GRID_ORIGIN + GRID_ROWS * GRID_CELL + 24
    draw_rounded_rect(
        pixels, panel_x0, panel_y0, panel_x1, panel_y1, 56, (5, 9, 18), 0.78
    )
    for column in range(1, GRID_COLUMNS):
        x = GRID_ORIGIN + column * GRID_CELL
        draw_rect(pixels, x - 1, GRID_ORIGIN, x + 1, panel_y1 - 24, (51, 65, 85), 0.38)
    for row in range(1, GRID_ROWS):
        y = GRID_ORIGIN + row * GRID_CELL
        draw_rect(pixels, GRID_ORIGIN, y - 1, panel_x1 - 24, y + 1, (51, 65, 85), 0.38)

    cyan: Color = (56, 189, 248)
    purple: Color = (168, 85, 247)
    yellow: Color = (250, 204, 21)
    green: Color = (74, 222, 128)
    blue: Color = (96, 165, 250)

    # T piece (top), S piece (middle-left), O piece (middle-right), and a
    # partially filled bottom row to suggest an active game.
    t_cells = [(3, 1), (4, 1), (5, 1), (4, 2)]
    s_cells = [(2, 4), (3, 4), (1, 5), (2, 5)]
    o_cells = [(5, 4), (6, 4), (5, 5), (6, 5)]
    bottom_cells = [(1, 7), (2, 7), (4, 7), (6, 7), (7, 7)]

    for column, row in t_cells:
        draw_block(pixels, column, row, purple)
    for column, row in s_cells:
        draw_block(pixels, column, row, green)
    for column, row in o_cells:
        draw_block(pixels, column, row, yellow)
    for index, (column, row) in enumerate(bottom_cells):
        draw_block(pixels, column, row, blue if index % 2 == 0 else cyan)

    return pixels


def write_png(path: Path, width: int, height: int, pixels: bytearray) -> None:
    def chunk(kind: bytes, data: bytes) -> bytes:
        checksum = zlib.crc32(kind + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", checksum)

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(pixels[y * stride : (y + 1) * stride])

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    png += chunk(b"IEND", b"")
    path.write_bytes(png)


def build_icns(master_png: Path, output: Path) -> None:
    if shutil.which("sips") is None or shutil.which("iconutil") is None:
        raise SystemExit("sips and iconutil are required to build AppIcon.icns")
    sizes = [16, 32, 128, 256, 512]
    with tempfile.TemporaryDirectory() as temp_dir:
        iconset = Path(temp_dir) / "AppIcon.iconset"
        iconset.mkdir()
        for size in sizes:
            for scale in (1, 2):
                pixel_size = size * scale
                suffix = f"{size}x{size}" + ("@2x" if scale == 2 else "")
                target = iconset / f"icon_{suffix}.png"
                subprocess.run(
                    [
                        "sips",
                        "-z",
                        str(pixel_size),
                        str(pixel_size),
                        str(master_png),
                        "--out",
                        str(target),
                    ],
                    check=True,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
        output.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            ["iconutil", "-c", "icns", str(iconset), "-o", str(output)],
            check=True,
        )


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    output = (
        Path(sys.argv[1]) if len(sys.argv) > 1 else root / "assets" / "AppIcon.icns"
    )
    pixels = render_icon()
    with tempfile.TemporaryDirectory() as temp_dir:
        master = Path(temp_dir) / "icon_1024.png"
        write_png(master, SIZE, SIZE, pixels)
        build_icns(master, output)
    print(f"Wrote {output}")


if __name__ == "__main__":
    main()
