#!/usr/bin/env python3
"""Draws the two pictures the stadium supercross needs beside its models:

- `assets/models/supercross/fans.png`: the fans of the stands seen from the
  front, see-through round them, for the thousands of them that no one gets
  near: Meshy's two groups of ten (`sx_crowd_seated`, the upper row of the
  picture, and `sx_crowd_cheer`, the lower), each in four sets of clothes;
- `assets/models/supercross/screens.jpg`: what the stadium's screens show,
  four pictures, one above the other.

Usage: python3 tools/make_supercross_pictures.py
Needs numpy and Pillow, the models (`tools/import_supercross.py`) and the
engine's font (beside the game, or in `ENGINE_DIR`).
"""

import colorsys
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from motocross_layout import engine_tools  # noqa: E402

FOLDER = import_toys.MODELS / "supercross"
# A cell of the fans' picture: how much it holds (m) and its size (px).
WIDE, HIGH = 3.7, 3.0
CELL = (512, 416)
# Drawn this many times as big, and brought down.
OVER = 2
# How far round the wheel of colours each set of clothes is turned, and how
# saturated it is.
CLOTHES = [(0.0, 0.9), (0.3, 0.7), (0.55, 0.8), (0.8, 0.6)]
LIGHT = np.array([0.25, 0.75, 0.6])


def drawn(piece, atlas):
    """A model from the front, as RGBA (floats)."""
    _, positions, normals, uvs, indices = piece
    width, height = CELL[0] * OVER, CELL[1] * OVER
    x = (positions[:, 0] / WIDE + 0.5) * width
    y = (1.0 - positions[:, 1] / HIGH) * height
    z = positions[:, 2]
    light = LIGHT / np.linalg.norm(LIGHT)
    picture, depth = np.zeros((height, width, 4)), np.full((height, width), -1e9)
    for t in indices.reshape(-1, 3):
        X, Y, Z = x[t], y[t], z[t]
        area = (X[1] - X[0]) * (Y[2] - Y[0]) - (X[2] - X[0]) * (Y[1] - Y[0])
        if abs(area) < 1e-6:
            continue
        x0, x1 = max(int(X.min()), 0), min(int(X.max()) + 1, width - 1)
        y0, y1 = max(int(Y.min()), 0), min(int(Y.max()) + 1, height - 1)
        if x1 < x0 or y1 < y0:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
        b = ((gx - X[0]) * (Y[2] - Y[0]) - (X[2] - X[0]) * (gy - Y[0])) / area
        c = ((X[1] - X[0]) * (gy - Y[0]) - (gx - X[0]) * (Y[1] - Y[0])) / area
        a = 1 - b - c
        deep = a * Z[0] + b * Z[1] + c * Z[2]
        seen = (a >= -1e-3) & (b >= -1e-3) & (c >= -1e-3) & (deep > depth[gy, gx])
        if not seen.any():
            continue
        uv = (a[..., None] * uvs[t[0]] + b[..., None] * uvs[t[1]] + c[..., None] * uvs[t[2]])[seen]
        rows = np.clip((uv[:, 1] * atlas.shape[0]).astype(int), 0, atlas.shape[0] - 1)
        columns = np.clip((uv[:, 0] * atlas.shape[1]).astype(int), 0, atlas.shape[1] - 1)
        shade = 0.62 + 0.48 * max(0.0, float(normals[t].mean(0) @ light))
        picture[gy[seen], gx[seen], :3] = np.clip(atlas[rows, columns] * shade, 0, 1)
        picture[gy[seen], gx[seen], 3] = 1.0
        depth[gy[seen], gx[seen]] = deep[seen]
    return picture


def dressed(picture, turn, vivid):
    """The same fans in other clothes: every colour but skin's turned."""
    out = picture.copy()
    seen = picture[..., 3] > 0
    colors = picture[seen][:, :3]
    known = {}
    for i, color in enumerate(np.round(colors * 40) / 40):
        key = tuple(color)
        if key not in known:
            hue, light, full = colorsys.rgb_to_hls(*key)
            skin = full < 0.1 or 0.01 < hue < 0.12 and full < 0.72 and light > 0.16
            known[key] = None if skin else (hue, light, full)
        if known[key]:
            hue, light, full = colorsys.rgb_to_hls(*colors[i])
            colors[i] = colorsys.hls_to_rgb((hue + turn) % 1.0, light, full * vivid * (0.6 if 0.1 < hue < 0.18 else 1.0))
    out[seen, :3] = colors
    return out


def fans():
    atlas = np.asarray(Image.open(FOLDER / "color.jpg").convert("RGB")).astype(float) / 255
    pieces = {piece[0]: piece for piece in import_toys.read_pack(FOLDER / "props.bin")}
    sheet = Image.new("RGBA", (CELL[0] * len(CLOTHES), CELL[1] * 2))
    for row, name in enumerate(["sx_crowd_seated", "sx_crowd_cheer"]):
        once = drawn(pieces[name], atlas)
        for column, (turn, vivid) in enumerate(CLOTHES):
            picture = dressed(once, turn, vivid)
            # Under the see-through, a dark shade: none pale round them far off.
            picture[picture[..., 3] == 0, :3] = (0.09, 0.09, 0.11)
            image = Image.fromarray((picture * 255).round().astype(np.uint8), "RGBA")
            sheet.paste(image.resize(CELL, Image.BOX), (column * CELL[0], row * CELL[1]))
    sheet.quantize(255, method=Image.FASTOCTREE).save(FOLDER / "fans.png", optimize=True)


def screens():
    size = (1024, 512)
    dark, orange, white = (9, 10, 16), (244, 110, 22), (238, 240, 244)
    file = engine_tools().parent / "assets/fonts/RussoOne-Regular.ttf"

    def text(image, words, high, middle, color):
        font = ImageFont.truetype(str(file), high)
        ImageDraw.Draw(image).text((size[0] / 2, middle), words, font=font, fill=color, anchor="mm")

    def stripes(image, color, step, slant):
        drawing = ImageDraw.Draw(image)
        for k in range(-size[1], size[0] + size[1], step):
            drawing.polygon([(k, size[1]), (k + step / 2, size[1]),
                             (k + step / 2 + slant, 0), (k + slant, 0)], fill=color)

    first = Image.new("RGB", size, dark)
    stripes(first, (24, 26, 40), 128, 200)
    text(first, "SUPERCROSS", 142, 205, white)
    ImageDraw.Draw(first).rectangle((150, 300, 874, 312), fill=orange)
    text(first, "MOTORUST", 84, 380, orange)

    second = Image.new("RGB", size, orange)
    stripes(second, (222, 88, 12), 160, 240)
    text(second, "¡A FONDO!", 168, 256, white)

    third = Image.new("RGB", size, white)
    drawing, side = ImageDraw.Draw(third), 128
    for i in range(size[0] // side):
        for j in range(size[1] // side):
            if (i + j) % 2:
                drawing.rectangle((i * side, j * side, (i + 1) * side - 1, (j + 1) * side - 1), fill=dark)

    fourth = Image.new("RGB", size, (14, 34, 82))
    stripes(fourth, (18, 46, 108), 200, -260)
    text(fourth, "GO! GO! GO!", 148, 256, (250, 206, 60))

    sheet = Image.new("RGB", (size[0], 4 * size[1]))
    for k, picture in enumerate([first, second, third, fourth]):
        # Its lamps, in a fine grid, and a little glow round what is bright.
        picture = Image.blend(picture, picture.filter(ImageFilter.GaussianBlur(10)), 0.25)
        lamps = np.asarray(picture).astype(float)
        lamps[::4] *= 0.8
        lamps[:, ::4] *= 0.8
        sheet.paste(Image.fromarray(lamps.astype(np.uint8)), (0, k * size[1]))
    sheet.save(FOLDER / "screens.jpg", quality=86)


if __name__ == "__main__":
    fans()
    screens()
    for name in ("fans.png", "screens.jpg"):
        print(name, Image.open(FOLDER / name).size, (FOLDER / name).stat().st_size)
