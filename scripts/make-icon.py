#!/usr/bin/env python3
"""Draws the game's icon: the Vanguard's helmet on a riveted stone slab.

Usage: python3 scripts/make-icon.py  (writes crates/prodigon/assets/icon.png)
"""
import pathlib
import struct
import zlib

GRID = 64
SCALE = 16

STONE_DARK, STONE, STONE_LIGHT = (30, 23, 17), (58, 44, 32), (96, 76, 54)
BRONZE, GOLD = (156, 112, 60), (222, 180, 98)
IRON_DARK, IRON, IRON_LIGHT, IRON_SHINE = (26, 27, 30), (66, 70, 76), (112, 118, 124), (176, 180, 184)
BLACK, FLAME, SULFUR, WHITE_HOT = (10, 9, 9), (214, 104, 34), (232, 190, 62), (255, 238, 170)
RUST, RUST_DARK = (128, 76, 48), (74, 46, 32)

canvas = [[None] * GRID for _ in range(GRID)]


def noise(x, y):
    return ((x * 73856093) ^ (y * 19349663)) % 97


def put(x, y, colour):
    if 0 <= x < GRID and 0 <= y < GRID:
        canvas[y][x] = colour


def mix(a, b, t):
    return tuple(round(p + (q - p) * t) for p, q in zip(a, b))


def inside(x, y, points):
    hit = False
    for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
        if (ay > y) != (by > y) and x < ax + (y - ay) / (by - ay) * (bx - ax):
            hit = not hit
    return hit


def shape(points, colour):
    for y in range(GRID):
        for x in range(GRID):
            if inside(x + 0.5, y + 0.5, points):
                put(x, y, colour(x, y) if callable(colour) else colour)


def mirrored(half):
    """A shape that is the same on both sides, from its left half."""
    return half + [(GRID - x, y) for x, y in reversed(half)]


def slab():
    # Rounded square, inset the way desktop icons are.
    edge, corner = 4, 10
    for y in range(edge, GRID - edge):
        for x in range(edge, GRID - edge):
            dx = max(edge + corner - x - 0.5, x + 0.5 - (GRID - edge - corner), 0)
            dy = max(edge + corner - y - 0.5, y + 0.5 - (GRID - edge - corner), 0)
            reach = (dx * dx + dy * dy) ** 0.5
            if reach > corner:
                continue
            depth = min(corner - reach, x - edge, y - edge, GRID - edge - 1 - x, GRID - edge - 1 - y)
            if depth < 1:
                colour = BLACK
            elif depth < 4:
                colour = GOLD if x + y < GRID - 6 else BRONZE if x + y < GRID + 6 else RUST_DARK
            elif depth < 5:
                colour = STONE_DARK
            else:
                colour = STONE
                n = noise(x // 2, y // 2)
                if n < 16:
                    colour = STONE_DARK
                elif n < 23:
                    colour = STONE_LIGHT
                # Heat rising from below.
                glow = max(0.0, (y - 30) / 28)
                colour = mix(colour, (150, 62, 22), min(glow, 1.0) * 0.8)
            put(x, y, colour)
    for x, y in ((10, 10), (51, 10), (10, 51), (51, 51)):
        for i in range(3):
            for j in range(3):
                put(x + i, y + j, GOLD if i + j < 2 else RUST_DARK if i + j > 2 else BRONZE)


def helmet():
    outline = mirrored([(32, 9), (23, 10), (17, 15), (14, 23), (14, 38), (18, 47), (25, 54), (32, 56)])
    shape(outline, BLACK)

    def steel(x, y):
        if x < 22:
            tone = IRON_LIGHT
        elif x > 42:
            tone = IRON_DARK
        else:
            tone = IRON
        if noise(x, y) < 9:
            tone = mix(tone, RUST, 0.7)
        return tone

    shape(mirrored([(32, 11), (24, 12), (19, 16), (16, 24), (16, 37), (20, 46), (26, 52), (32, 54)]), steel)
    # Crown ridge and its shine.
    shape(mirrored([(32, 8), (29, 9), (29, 25), (32, 25)]), lambda x, y: IRON_SHINE if x < 31 else IRON_LIGHT)
    shape([(19, 18), (24, 13), (27, 13), (21, 20)], IRON_SHINE)
    # Brow plate.
    shape(mirrored([(32, 24), (15, 23), (16, 28), (32, 29)]), BLACK)
    shape(mirrored([(32, 25), (16, 24), (17, 27), (32, 28)]), BRONZE)
    shape(mirrored([(32, 25), (16, 24), (16, 25), (32, 26)]), GOLD)
    # The visor, burning.
    shape(mirrored([(32, 30), (17, 30), (19, 37), (28, 38), (32, 36)]), BLACK)
    shape(mirrored([(32, 31), (19, 31), (21, 35), (28, 36), (32, 34)]), FLAME)
    shape(mirrored([(32, 32), (21, 32), (23, 34), (32, 33)]), SULFUR)
    for x in (24, 25, 26, 37, 38, 39):
        put(x, 32, WHITE_HOT)
    # Breather with its slots.
    shape(mirrored([(32, 39), (27, 41), (23, 49), (28, 53), (32, 54)]), BLACK)
    shape(mirrored([(32, 40), (28, 42), (25, 48), (29, 52), (32, 53)]), IRON_LIGHT)
    for x in (28, 31, 34):
        for y in range(44, 50):
            put(x, y, BLACK)
            put(x + 1, y, IRON_DARK)
    for x, y in ((18, 40), (44, 40), (21, 20), (41, 20)):
        put(x, y, IRON_SHINE)
        put(x + 1, y + 1, BLACK)


def png(path):
    size = GRID * SCALE
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        for x in range(size):
            colour = canvas[y // SCALE][x // SCALE]
            rows += bytes((*colour, 255)) if colour else bytes(4)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b"")
    )


if __name__ == "__main__":
    slab()
    helmet()
    out = pathlib.Path(__file__).resolve().parent.parent / "crates/prodigon/assets/icon.png"
    png(out)
    print(out)
