#!/usr/bin/env python3
"""Draws what is printed in Juguetería, in one picture
(`assets/textures/shop_prints.jpg`): the fronts of thirty-two toy boxes, in
four rows of eight, over sixteen signs, in four rows of four (see
`src/game/toys/kit.rs`, which says which is which).

Everything on them is drawn here, and what they say is what is in them (a
robot, a train): no name nor mark of any real toy. Needs Pillow and a bold
font, Inter's unless `--font` says another.

Usage: python3 tools/shop_pictures.py [--font font.ttf]
"""

import argparse
import functools
import math
import random
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

OUT = Path(__file__).resolve().parent.parent / "assets/textures/shop_prints.jpg"
INTER = "/usr/share/fonts/opentype/inter/InterDisplay-Black.otf"
# How big a box's front and a sign are in the picture (px), and how much
# bigger they are drawn first, for smooth edges.
FRONT, SIGN, FINER = (256, 384), (512, 128), 3

INK = (28, 26, 40)
WHITE = (250, 249, 244)


def shade(color, by):
    """`color` darker (below 1) or lighter (over it)."""
    if by <= 1:
        return tuple(int(c * by) for c in color)
    return tuple(int(c + (255 - c) * (by - 1)) for c in color)


class Sheet:
    """A drawing `wide` by `high` units, each `scale` pixels."""

    def __init__(self, wide, high, scale, color):
        self.wide, self.high, self.scale = wide, high, scale
        self.image = Image.new("RGB", (int(wide * scale), int(high * scale)), color)
        self.draw = ImageDraw.Draw(self.image)

    def px(self, points):
        return [(x * self.scale, y * self.scale) for x, y in points]

    def poly(self, points, fill, line=0.0, ink=INK):
        self.draw.polygon(self.px(points), fill=fill)
        if line:
            self.line(list(points) + [points[0]], ink, line)

    def line(self, points, fill, width):
        width = max(1, int(width * self.scale))
        self.draw.line(self.px(points), fill=fill, width=width, joint="curve")

    def disc(self, x, y, rx, fill, ry=None, line=0.0, ink=INK):
        ry = rx if ry is None else ry
        if line:
            self.draw.ellipse(self.px([(x - rx - line, y - ry - line), (x + rx + line, y + ry + line)]), fill=ink)
        self.draw.ellipse(self.px([(x - rx, y - ry), (x + rx, y + ry)]), fill=fill)

    def box(self, x0, y0, x1, y1, fill, round_=0.0, line=0.0, ink=INK):
        self.draw.rounded_rectangle(
            self.px([(x0, y0), (x1, y1)]),
            radius=round_ * self.scale,
            fill=fill,
            outline=ink if line else None,
            width=max(1, int(line * self.scale)) if line else 0,
        )

    def text(self, x, y, words, font, size, fill, edge=0.0, ink=INK, room=None):
        """`words` about (x, y), no wider than `room`."""
        px = size * self.scale
        face = ImageFont.truetype(font, int(px))
        if room and face.getlength(words) > room * self.scale:
            face = ImageFont.truetype(font, int(px * room * self.scale / face.getlength(words)))
        self.draw.text(
            (x * self.scale, y * self.scale), words, font=face, fill=fill, anchor="mm",
            stroke_width=int(edge * self.scale), stroke_fill=ink,
        )

    def fade(self, top, bottom, y0=0.0, y1=None):
        """A smooth change of colour down it."""
        y1 = self.high if y1 is None else y1
        a, b = int(y0 * self.scale), int(y1 * self.scale)
        for y in range(a, b):
            t = (y - a) / max(1, b - a)
            color = tuple(int(p + (q - p) * t) for p, q in zip(top, bottom))
            self.draw.line([(0, y), (self.image.width, y)], fill=color)


# --- What is in the boxes, each drawn about (50, 50), some 80 units across ---


def robot(s, c):
    s.box(30, 40, 70, 76, c, 5, 1.6)
    s.box(35, 14, 65, 37, shade(c, 1.35), 5, 1.6)
    s.line([(50, 14), (50, 6)], INK, 1.6)
    s.disc(50, 5, 3, (240, 60, 50), line=1.2)
    for x in (42, 58):
        s.disc(x, 24, 4.6, WHITE, line=1.2)
        s.disc(x, 24, 2.0, INK)
    s.box(42, 31, 58, 34, INK, 1)
    s.box(38, 47, 62, 61, (250, 210, 70), 2, 1.2)
    for k, x in enumerate((43, 50, 57)):
        s.disc(x, 54, 2.5, [(240, 70, 60), (60, 170, 90), (60, 120, 230)][k])
    for side in (-1, 1):
        s.box(50 + side * 29 - 6, 42, 50 + side * 29 + 6, 66, shade(c, 0.8), 5, 1.6)
        s.disc(50 + side * 29, 70, 6, (190, 195, 205), line=1.4)
        s.box(50 + side * 10 - 7, 76, 50 + side * 10 + 7, 92, shade(c, 0.75), 3, 1.6)


def car(s, c):
    s.poly([(6, 66), (10, 50), (32, 46), (44, 32), (68, 32), (78, 47), (93, 52), (95, 66)], c, 1.8)
    s.poly([(37, 47), (47, 36), (56, 36), (56, 47)], (170, 220, 245), 1.2)
    s.poly([(60, 36), (66, 36), (73, 47), (60, 47)], (170, 220, 245), 1.2)
    s.poly([(8, 60), (94, 60), (95, 66), (6, 66)], shade(c, 0.7))
    s.poly([(2, 38), (16, 38), (14, 50), (10, 50), (9, 43), (2, 43)], shade(c, 0.6), 1.2)
    s.disc(90, 55, 2.6, (255, 240, 150))
    s.disc(51, 55, 6, WHITE, line=1)
    s.box(49.6, 51, 52.6, 59, INK)
    for x in (26, 76):
        s.disc(x, 67, 11.5, INK)
        s.disc(x, 67, 6.4, (205, 208, 215))
        s.disc(x, 67, 2.2, INK)


def dino(s, c):
    dark = shade(c, 0.7)
    s.poly([(4, 60), (20, 60), (36, 44), (50, 34), (52, 16), (62, 8), (84, 10), (92, 20), (90, 28), (70, 32),
            (72, 52), (68, 72), (64, 74), (66, 90), (52, 90), (50, 76), (44, 76), (42, 90), (28, 90), (30, 72), (18, 70)], c, 1.8)
    s.poly([(62, 34), (70, 34), (70, 54), (64, 70), (54, 72), (58, 52)], shade(c, 1.5))
    for x, y in ((22, 54), (32, 44), (42, 34), (48, 24), (54, 10)):
        s.poly([(x - 5, y + 4), (x - 1, y - 7), (x + 6, y - 1)], (250, 190, 60), 1.0)
    s.disc(70, 16, 3.8, WHITE, line=1)
    s.disc(71, 16, 1.7, INK)
    for k in range(5):
        s.poly([(72 + 3.6 * k, 27.4 - 0.8 * k), (74 + 3.6 * k, 32 - 0.8 * k), (75.6 + 3.6 * k, 27 - 0.8 * k)], WHITE)
    s.line([(72, 44), (82, 46), (84, 52)], dark, 4)


def rocket(s, c):
    s.poly([(38, 74), (50, 98), (62, 74)], (250, 190, 40))
    s.poly([(43, 74), (50, 90), (57, 74)], (240, 80, 40))
    s.poly([(34, 50), (18, 72), (20, 82), (36, 70)], c, 1.6)
    s.poly([(66, 50), (82, 72), (80, 82), (64, 70)], c, 1.6)
    s.poly([(50, 4), (62, 18), (67, 38), (66, 60), (62, 74), (38, 74), (34, 60), (33, 38), (38, 18)], WHITE, 1.8)
    s.poly([(50, 4), (62, 18), (64, 25), (36, 25), (38, 18)], c, 1.4)
    s.disc(50, 40, 9, (120, 200, 240), line=2.0)
    s.disc(47, 37, 3, WHITE)
    s.box(35, 60, 65, 65, c)


def train(s, c):
    s.box(8, 24, 42, 62, c, 2, 1.8)
    s.box(4, 18, 46, 25, shade(c, 0.6), 2, 1.4)
    s.box(15, 31, 34, 46, (170, 220, 245), 2, 1.4)
    s.box(40, 40, 84, 62, shade(c, 1.25), 9, 1.8)
    s.poly([(66, 40), (62, 20), (80, 20), (76, 40)], INK)
    s.box(60, 16, 82, 22, (250, 200, 60), 2, 1.2)
    s.disc(84, 51, 5, (255, 236, 150), line=1.4)
    s.box(4, 61, 92, 68, shade(c, 0.55), 1, 1.2)
    s.poly([(88, 66), (98, 78), (84, 78)], (250, 200, 60), 1.2)
    for x, r in ((16, 9.5), (36, 9.5), (56, 7.5), (74, 7.5)):
        s.disc(x, 84 - r, r, (230, 70, 60), line=1.6)
        s.disc(x, 84 - r, r * 0.35, WHITE)
    for x, y, r in ((76, 8, 6), (88, 2, 5)):
        s.disc(x, y, r, WHITE)


def castle(s, c):
    s.box(20, 44, 80, 90, c, 0, 1.6)
    for x in (12, 74):
        s.box(x, 30, x + 14, 90, shade(c, 0.85), 0, 1.6)
        s.poly([(x - 3, 30), (x + 7, 8), (x + 17, 30)], (225, 60, 55), 1.6)
        s.box(x + 5, 42, x + 9, 52, INK, 2)
    s.box(40, 24, 60, 60, shade(c, 1.2), 0, 1.6)
    s.poly([(36, 24), (50, 2), (64, 24)], (225, 60, 55), 1.6)
    s.box(47, 32, 53, 42, INK, 2)
    for k in range(6):
        s.box(27 + 8 * k, 39, 31.6 + 8 * k, 45, c)
    s.poly([(41, 90), (41, 72), (50, 63), (59, 72), (59, 90)], (110, 70, 40), 1.6)


def ship(s, c):
    s.line([(50, 8), (50, 66)], (120, 78, 45), 3)
    s.poly([(24, 18), (76, 18), (82, 50), (18, 50)], WHITE, 1.6)
    for k in range(3):
        s.poly([(22.8 + -1.2 * 2 * k * 1.2, 24 + 10 * k), (77 + 2.6 * k, 24 + 10 * k), (78 + 2.6 * k, 29 + 10 * k), (21.6 - 2.6 * k, 29 + 10 * k)], c)
    s.disc(50, 33, 7.5, WHITE, line=1)
    s.disc(47.4, 32, 1.8, INK)
    s.disc(52.6, 32, 1.8, INK)
    s.box(47.4, 36, 52.6, 38, INK)
    s.poly([(4, 58), (20, 64), (80, 64), (97, 54), (86, 86), (16, 86)], (140, 86, 46), 1.8)
    s.poly([(9, 70), (91, 70), (89.6, 74.6), (11, 74.6)], (250, 200, 70))
    for x in (30, 50, 70):
        s.disc(x, 80, 3, INK)
    s.poly([(50, 8), (66, 3), (66, 13)], INK)


def plane(s, c):
    s.poly([(8, 34), (20, 32), (30, 46), (18, 50)], c, 1.6)
    s.poly([(14, 46), (56, 40), (84, 46), (90, 54), (82, 62), (40, 62)], c, 1.8)
    s.poly([(36, 34), (72, 30), (74, 36), (38, 40)], (250, 205, 70), 1.6)
    s.poly([(38, 62), (74, 58), (76, 65), (40, 69)], (250, 205, 70), 1.6)
    s.line([(46, 38), (48, 62)], INK, 1.4)
    s.line([(66, 35), (68, 60)], INK, 1.4)
    s.disc(56, 40, 5.4, (170, 220, 245), line=1.2)
    s.disc(91.5, 52, 1.8, (225, 225, 230), ry=21, line=1)
    s.disc(91, 52, 4, (230, 70, 60), line=1.2)
    for x in (52, 72):
        s.disc(x, 77, 5.4, INK)
        s.disc(x, 77, 2.2, WHITE)


def doll(s, c):
    skin, hair = (246, 205, 176), (150, 92, 48)
    s.disc(50, 26, 19, hair, ry=22, line=1.2)
    s.poly([(32, 26), (28, 58), (40, 52), (60, 52), (72, 58), (68, 26)], hair)
    s.poly([(42, 46), (58, 46), (82, 92), (18, 92)], c, 1.8)
    s.poly([(26, 78), (74, 78), (77, 84), (23, 84)], shade(c, 1.6))
    s.box(45, 40, 55, 50, skin)
    s.disc(50, 28, 13, skin, line=0.8)
    s.poly([(36, 26), (42, 13), (58, 13), (64, 26), (55, 18)], hair)
    for x in (45, 55):
        s.disc(x, 29, 1.7, INK)
    s.line([(46.5, 34.4), (50, 36), (53.5, 34.4)], (210, 70, 90), 1.3)
    s.line([(41, 50), (28, 66)], skin, 4.6)
    s.line([(59, 50), (72, 66)], skin, 4.6)
    s.poly([(50, 9), (41, 3), (41, 14)], c, 1)
    s.poly([(50, 9), (59, 3), (59, 14)], c, 1)


def puzzle(s, c):
    colors = [(235, 80, 65), (250, 200, 60), (70, 170, 95), (65, 130, 225)]
    for k, (x, y) in enumerate(((12, 12), (50, 12), (12, 50), (50, 50))):
        s.box(x, y, x + 37, y + 37, colors[k], 2, 1.8)
    for x, y, k in ((49, 30, 0), (30, 50, 2), (69, 49, 1), (50, 68, 3)):
        s.disc(x, y, 6.4, colors[k], line=1.6)
        dx, dy = (-6, 0) if x < 51 and y != 50 else (0, -6)
        if k == 3:
            dx, dy = 6, 0
        if k == 2:
            dx, dy = 0, 6
        s.box(x + dx - 5, y + dy - 5, x + dx + 5, y + dy + 5, colors[k])


def dice(s, c):
    s.poly([(8, 40), (34, 28), (58, 42), (58, 76), (32, 90), (8, 72)], c, 1.8)
    s.poly([(8, 40), (34, 28), (58, 42), (32, 55)], shade(c, 1.5), 1.6)
    s.poly([(32, 55), (58, 42), (58, 76), (32, 90)], shade(c, 0.75), 1.6)
    s.disc(33, 41.5, 4, WHITE, ry=2.6)
    for x, y in ((14, 50), (26, 74), (20, 62)):
        s.disc(x, y, 2.6, WHITE, ry=3.4)
    for x, y in ((39, 58), (51, 54), (39, 74), (51, 69)):
        s.disc(x, y, 2.4, WHITE, ry=3.4)
    for x, y, color in ((70, 58, (70, 170, 95)), (86, 70, (240, 190, 50))):
        s.poly([(x - 9, y + 24), (x, y - 6), (x + 9, y + 24)], color, 1.6)
        s.disc(x, y - 8, 7, color, line=1.6)
    s.poly([(56, 8), (66, 30), (90, 24), (82, 4)], WHITE, 1.4)
    s.disc(74, 17, 5, (230, 60, 60))


def blocks(s, c):
    for x, y, color, letter in ((8, 54, (235, 80, 65), "A"), (50, 54, (70, 150, 230), "B"), (29, 14, (250, 200, 60), "C")):
        s.box(x, y, x + 38, y + 38, color, 3, 1.8)
        s.box(x + 5, y + 5, x + 33, y + 33, shade(color, 1.5), 2)
        s.text(x + 19, y + 19, letter, s.font, 27, color)


def teddy(s, c):
    pale = shade(c, 1.6)
    for x in (30, 70):
        s.disc(x, 14, 9.5, c, line=1.6)
        s.disc(x, 14, 5, pale)
        s.disc(x, 86, 11, c, line=1.6)
        s.disc(x, 87, 6, pale)
    s.disc(50, 66, 25, c, line=1.6)
    s.disc(50, 69, 15, pale)
    s.disc(50, 28, 24, c, ry=21, line=1.6)
    s.disc(50, 35, 11, pale, ry=8.5)
    s.disc(50, 31, 4, INK, ry=3)
    for x in (40, 60):
        s.disc(x, 24, 2.8, INK)
    s.poly([(50, 50), (37, 43), (37, 57)], (225, 60, 60), 1.4)
    s.poly([(50, 50), (63, 43), (63, 57)], (225, 60, 60), 1.4)


def unicorn(s, c):
    s.poly([(20, 92), (22, 58), (36, 34), (54, 26), (76, 40), (88, 58), (82, 68), (62, 62), (58, 92)], WHITE, 1.8)
    s.poly([(52, 27), (60, 2), (64, 31)], (250, 200, 70), 1.4)
    s.poly([(40, 30), (44, 14), (52, 28)], WHITE, 1.4)
    for k, color in enumerate(((235, 110, 170), (150, 120, 230), (110, 190, 235), (250, 205, 90))):
        s.disc(37 - 5.5 * k, 34 + 13 * k, 11.5, color, ry=12.5, line=1.0)
    s.disc(64, 44, 3.2, INK)
    s.disc(82, 58, 1.6, INK)
    s.disc(72, 54, 4, (250, 180, 195))


def drum(s, c):
    s.box(16, 42, 84, 80, c)
    s.disc(50, 80, 34, c, ry=11, line=1.8)
    s.box(16, 42, 84, 79, c)
    for k in range(5):
        x = 16 + 13.6 * k
        s.line([(x, 46), (x + 6.8, 86 if 1 <= k <= 3 else 82), (x + 13.6, 46)], WHITE, 1.8)
    s.disc(50, 42, 34, (245, 235, 215), ry=12, line=2.6, ink=(250, 200, 70))
    s.line([(16, 42), (16, 80)], INK, 1.8)
    s.line([(84, 42), (84, 80)], INK, 1.8)
    for a, b in (((12, 6), (46, 38)), ((90, 4), (56, 40))):
        s.line([a, b], (175, 115, 60), 4)
        s.disc(*b, 4.6, (235, 80, 65), line=1.2)


def paint(s, c):
    s.disc(48, 54, 42, (222, 178, 120), ry=34, line=1.8)
    s.disc(66, 70, 8, CREAM, ry=6.4, line=1.2)
    for k, color in enumerate(((235, 70, 60), (250, 200, 50), (70, 175, 95), (60, 130, 230), (165, 90, 215))):
        a = math.radians(120 + 46 * k)
        s.disc(46 + 26 * math.cos(a), 52 + 20 * math.sin(a), 7.4, color, line=1.0)
    s.line([(92, 4), (60, 44)], (235, 90, 60), 5)
    s.line([(66, 36.5), (60, 44)], (190, 195, 205), 6)
    s.poly([(57, 41), (64, 47), (52, 56)], (60, 130, 230), 1)


def magic(s, c):
    s.disc(50, 78, 42, INK, ry=11)
    s.poly([(26, 26), (74, 26), (70, 78), (30, 78)], INK)
    s.poly([(29.4, 60), (70.6, 60), (70, 72), (30, 72)], c)
    s.disc(50, 26, 24, (70, 66, 90), ry=8, line=1.4)
    s.line([(4, 48), (30, 8)], INK, 5)
    s.line([(4, 48), (9, 40)], WHITE, 5)
    for x, y, r in ((40, 8, 7), (62, 12, 9), (84, 30, 7), (88, 6, 5), (14, 70, 5)):
        star(s, x, y, r, (250, 210, 80))


def star(s, x, y, r, color, line=0.0):
    points = [(x + (r if k % 2 == 0 else r * 0.45) * math.sin(k * math.pi / 5),
               y - (r if k % 2 == 0 else r * 0.45) * math.cos(k * math.pi / 5)) for k in range(10)]
    s.poly(points, color, line)


def truck(s, c):
    s.poly([(4, 24), (60, 24), (52, 56), (12, 56)], c, 1.8)
    for x in (18, 30, 42):
        s.line([(x, 26), (x + 1.4, 54)], shade(c, 0.75), 2.4)
    s.poly([(62, 30), (82, 30), (94, 48), (94, 66), (62, 66)], shade(c, 1.2), 1.8)
    s.poly([(68, 35), (80, 35), (87, 47), (68, 47)], (170, 220, 245), 1.4)
    s.box(6, 58, 94, 68, INK, 2)
    for x in (22, 44, 80):
        s.disc(x, 72, 12, INK)
        s.disc(x, 72, 6, (250, 200, 70))


def kitchen(s, c):
    s.box(14, 20, 86, 92, c, 4, 1.8)
    s.box(20, 50, 80, 86, shade(c, 0.6), 3, 1.4)
    s.box(26, 57, 74, 80, (90, 70, 60), 2)
    s.disc(50, 72, 13, (240, 180, 80), ry=5)
    for x in (24, 38, 62, 76):
        s.disc(x, 42, 3.6, WHITE, line=1.2)
    s.box(26, 4, 62, 19, (225, 70, 60), 3, 1.6)
    s.box(62, 7, 80, 11, INK, 1)
    s.box(22, 1.6, 66, 5, (190, 195, 205), 1, 1.2)


def duck(s, c):
    s.poly([(10, 52), (2, 34), (24, 46)], c, 1.6)
    s.disc(44, 66, 38, c, ry=24, line=1.8)
    s.disc(66, 32, 21, c, line=1.8)
    s.disc(60, 54, 14, c)
    s.disc(38, 64, 18, shade(c, 0.85), ry=11, line=1.2)
    s.poly([(83, 28), (99, 34), (83, 42)], (240, 120, 40), 1.6)
    s.disc(72, 27, 3.6, INK)
    s.disc(73, 26, 1.2, WHITE)


def guitar(s, c):
    s.line([(52, 50), (90, 8)], (130, 80, 45), 7)
    s.box(84, 0, 98, 12, (90, 55, 30), 2, 1.4)
    s.disc(28, 72, 23, c, line=1.8)
    s.disc(48, 54, 17, c, line=1.8)
    s.disc(30, 70, 21, c)
    s.disc(41, 60, 8, INK)
    s.line([(24, 78), (86, 9)], WHITE, 0.8)
    s.line([(21, 75), (83, 6)], WHITE, 0.8)
    s.line([(15, 74), (27, 86)], (90, 55, 30), 4)


def football(s, c):
    s.disc(50, 50, 43, WHITE, line=2)
    def penta(x, y, r, turn):
        return [(x + r * math.sin(turn + k * math.tau / 5), y - r * math.cos(turn + k * math.tau / 5)) for k in range(5)]
    s.poly(penta(50, 50, 13, 0), c, 1.4)
    for k in range(5):
        a = k * math.tau / 5
        x, y = 50 + 35 * math.sin(a), 50 - 35 * math.cos(a)
        s.line([(50 + 13 * math.sin(a), 50 - 13 * math.cos(a)), (50 + 26 * math.sin(a), 50 - 26 * math.cos(a))], INK, 1.6)
        s.poly(penta(x, y, 9.5, a + math.pi), c, 1.2)
        b = a + math.tau / 10
        s.line([(50 + 29 * math.sin(a + 0.27), 50 - 29 * math.cos(a + 0.27)), (50 + 31 * math.sin(b + 0.05), 50 - 31 * math.cos(b + 0.05)),
                (50 + 29 * math.sin(a + 0.98), 50 - 29 * math.cos(a + 0.98))], INK, 1.4)


def farm(s, c):
    s.poly([(12, 90), (12, 44), (24, 22), (50, 10), (76, 22), (88, 44), (88, 90)], c, 1.8)
    s.line([(8, 46), (22, 20), (50, 7), (78, 20), (92, 46)], WHITE, 4)
    s.box(34, 54, 66, 90, shade(c, 0.6), 0, 1.4)
    s.line([(34, 54), (66, 90)], WHITE, 2.6)
    s.line([(66, 54), (34, 90)], WHITE, 2.6)
    s.box(42, 26, 58, 42, (250, 215, 110), 1, 1.8)


def marbles(s, c):
    for x, y, r, color in ((28, 66, 22, (70, 150, 230)), (72, 70, 19, (235, 80, 65)), (52, 30, 23, (80, 185, 110)),
                           (86, 36, 10, (250, 200, 60)), (12, 30, 10, (170, 100, 220))):
        s.disc(x, y, r, color, line=1.4)
        s.disc(x + 0.1 * r, y + 0.1 * r, 0.62 * r, shade(color, 1.45), ry=0.34 * r)
        s.disc(x - 0.36 * r, y - 0.42 * r, 0.2 * r, WHITE)


def whale(s, c):
    s.poly([(74, 52), (82, 30), (70, 20), (86, 22), (94, 8), (97, 26), (90, 58)], c, 1.6)
    s.disc(44, 58, 41, c, ry=28, line=1.8)
    s.poly([(74, 44), (86, 40), (88, 60), (76, 74)], c)
    s.disc(40, 72, 32, WHITE, ry=12)
    for k in range(5):
        s.line([(18 + 9 * k, 66), (20 + 9 * k, 82)], shade(c, 1.3), 1.4)
    s.disc(20, 52, 3.4, INK)
    for a, b in (((40, 28), (30, 8)), ((42, 28), (44, 4)), ((44, 28), (56, 9))):
        s.line([a, b], (170, 220, 245), 3.6)


def kite(s, c):
    s.poly([(56, 4), (84, 34), (50, 72), (26, 32)], c, 1.8)
    s.poly([(56, 4), (84, 34), (52.6, 34)], (250, 200, 60), 1.2)
    s.poly([(50, 72), (26, 32), (52.6, 34)], (70, 150, 230), 1.2)
    s.line([(50, 72), (38, 82), (46, 90), (30, 97)], INK, 1.4)
    for x, y in ((40, 81), (42, 90), (31, 96)):
        s.poly([(x - 6, y - 4), (x + 6, y + 4), (x + 6, y - 4), (x - 6, y + 4)], (235, 80, 65))


def flask(s, c):
    s.poly([(42, 8), (58, 8), (58, 38), (86, 84), (80, 92), (20, 92), (14, 84), (42, 38)], (226, 240, 246), 1.8)
    s.poly([(33, 56), (67, 56), (84, 84), (79, 90), (21, 90), (16, 84)], c)
    s.box(38, 4, 62, 11, (190, 195, 205), 2, 1.4)
    for x, y, r in ((40, 76, 5), (56, 68, 4), (62, 80, 6), (48, 62, 3), (52, 46, 3), (48, 30, 2.4)):
        s.disc(x, y, r, shade(c, 1.6), line=0.8)


def ride_on(s, c):
    """A carton's printing: what is in it in one ink, and which way is up."""
    ink = (70, 50, 34)
    s.line([(14, 60), (14, 46), (34, 42), (44, 28), (66, 28), (72, 44), (88, 48), (88, 60), (14, 60)], ink, 2.4)
    for x in (30, 72):
        s.disc(x, 62, 9, (196, 152, 102), line=2.4, ink=ink)
    for x in (40, 60):
        s.poly([(x, 76), (x + 6, 84), (x + 2.4, 84), (x + 2.4, 95), (x - 2.4, 95), (x - 2.4, 84), (x - 6, 84)], ink)


RED, BLUE, YELLOW, GREEN = (222, 52, 44), (36, 98, 208), (250, 192, 36), (44, 158, 82)
ORANGE, PURPLE, PINK, TEAL = (242, 122, 30), (126, 74, 200), (236, 92, 156), (24, 160, 172)
NIGHT, LILAC, CREAM = (26, 30, 74), (178, 146, 232), (246, 236, 212)

# What each front says, its colour, what is on it and in what colour, and how
# its picture is set: a window, rays, bands, stars, dots or a scene.
FRONTS = [
    ("ROBOT", BLUE, robot, (96, 160, 232), "window"),
    ("RACER", RED, car, YELLOW, "bands"),
    ("DINO", GREEN, dino, (128, 200, 84), "scene"),
    ("ROCKET", NIGHT, rocket, RED, "stars"),
    ("TRAIN", YELLOW, train, BLUE, "scene"),
    ("CASTLE", PURPLE, castle, (190, 192, 204), "window"),
    ("PIRATES", ORANGE, ship, RED, "scene"),
    ("PILOT", TEAL, plane, RED, "scene"),
    ("DOLL", PINK, doll, (222, 60, 130), "window"),
    ("DOLL", LILAC, doll, (120, 80, 200), "window"),
    ("PUZZLE", (28, 74, 168), puzzle, RED, "rays"),
    ("GAME", (30, 52, 120), dice, RED, "rays"),
    (None, (196, 152, 102), ride_on, None, "carton"),
    ("TOY", (236, 236, 236), robot, (150, 150, 150), "window"),
    ("SPACE", (18, 22, 58), rocket, ORANGE, "stars"),
    ("PLAY", (28, 146, 214), football, RED, "dots"),
    ("BLOCKS", RED, blocks, None, "rays"),
    ("TEDDY", (246, 176, 96), teddy, (170, 112, 62), "window"),
    ("PONY", (240, 142, 196), unicorn, None, "stars"),
    ("DRUM", ORANGE, drum, RED, "rays"),
    ("PAINT", CREAM, paint, None, "dots"),
    ("MAGIC", (74, 38, 130), magic, PURPLE, "stars"),
    ("TRUCK", YELLOW, truck, ORANGE, "bands"),
    ("KITCHEN", (244, 132, 128), kitchen, (246, 228, 220), "window"),
    ("BATH DUCK", (106, 200, 232), duck, (252, 208, 52), "dots"),
    ("GUITAR", (40, 38, 48), guitar, RED, "rays"),
    ("GOAL!", GREEN, football, INK, "bands"),
    ("FARM", (126, 188, 78), farm, RED, "scene"),
    ("MARBLES", TEAL, marbles, None, "rays"),
    ("OCEAN", (22, 104, 176), whale, (92, 150, 214), "scene"),
    ("KITE", (120, 196, 240), kite, RED, "scene"),
    ("SCIENCE", (112, 66, 184), flask, (110, 214, 110), "dots"),
]

SIGNS = [
    ("DOLLS", PINK), ("GAMES", (240, 164, 20)), ("BUILD", GREEN), ("SOFT TOYS", PURPLE),
    ("BALLS", ORANGE), ("TOYS", BLUE), ("CRAFT", TEAL), ("CARS", RED),
    ("TRAINS", (20, 120, 90)), ("SPACE", NIGHT), ("PUZZLES", (200, 60, 120)), ("NEW!", RED),
    ("SALE", (214, 30, 40)), ("PLAY HERE", (30, 150, 210)), ("3 FOR 2", (230, 90, 20)), ("GIFTS", (150, 30, 90)),
]


def front(index, font):
    word, color, toy, own, set_ = FRONTS[index]
    # 100 units across, 150 up.
    s = Sheet(100, 150, FRONT[0] / 100 * FINER, color)
    s.font = font
    rng = random.Random(index)
    s.fade(shade(color, 1.18), shade(color, 0.78))
    if set_ == "carton":
        for _ in range(500):
            x, y = rng.uniform(0, 100), rng.uniform(0, 150)
            s.line([(x, y), (x + rng.uniform(2, 14), y)], shade(color, rng.uniform(0.92, 1.1)), 0.3)
        s.box(0, 0, 100, 13, shade(color, 1.22))
        s.box(43, 0, 57, 150, shade(color, 1.16))
        picture(s, toy, own, 50, 78, 0.86)
        s.line([(0, 0), (100, 0), (100, 150), (0, 150), (0, 0)], shade(color, 0.6), 2.4)
        return s.image.resize(FRONT, Image.LANCZOS)
    x0, y0, x1, y1 = 7, 40, 93, 128
    light = shade(color, 1.75)
    if set_ == "rays":
        for k in range(12):
            a, b = math.tau * k / 12, math.tau * (k + 0.5) / 12
            s.poly([(50, 86), (50 + 140 * math.cos(a), 86 + 140 * math.sin(a)), (50 + 140 * math.cos(b), 86 + 140 * math.sin(b))], shade(color, 1.35))
        s.disc(50, 85, 41, light)
    elif set_ == "stars":
        for _ in range(60):
            s.disc(rng.uniform(0, 100), rng.uniform(34, 150), rng.uniform(0.3, 1.0), WHITE)
        for _ in range(7):
            star(s, rng.uniform(4, 96), rng.uniform(40, 142), rng.uniform(2, 4.6), (252, 220, 110))
        s.disc(50, 85, 42, shade(color, 1.4))
    elif set_ == "dots":
        for i in range(8):
            for j in range(11):
                s.disc(7 + 14 * i + 7 * (j % 2), 6 + 14 * j, 3.4, shade(color, 1.3))
        s.disc(50, 85, 43, WHITE)
    elif set_ == "bands":
        for k in range(-2, 9):
            s.poly([(16 * k, 150), (16 * k + 8, 150), (16 * k + 58, 30), (16 * k + 50, 30)], shade(color, 1.28))
        s.poly([(0, 112), (100, 92), (100, 132), (0, 140)], shade(color, 0.55))
    elif set_ == "scene":
        s.box(0, 34, 100, 134, (150, 212, 246))
        s.disc(80, 50, 9, (255, 240, 170))
        for x, y in ((18, 52), (52, 44)):
            for dx, r in ((-7, 5), (0, 7), (8, 5)):
                s.disc(x + dx, y, r, WHITE)
        s.disc(24, 150, 60, shade(color, 1.1), ry=42)
        s.disc(84, 152, 56, shade(color, 0.85), ry=36)
    elif set_ == "window":
        # What is in it, seen behind its clear plastic: a card at the back,
        # and the shade of the box's edges on it.
        s.box(x0 - 2, y0 - 2, x1 + 2, y1 + 2, shade(color, 0.6), 7)
        s.box(x0, y0, x1, y1, shade(color, 1.72), 6)
        for k in range(9):
            s.box(x0 + 0.5 * k, y0 + 0.5 * k, x1 - 0.5 * k, y1 - 0.2 * k, shade(color, 1.28 + 0.05 * k), 6)
        for k in range(6):
            s.disc(16 + 14 * k, 52 + 10 * (k % 2), 2.6, shade(color, 1.9))
        s.box(x0 + 3, y1 - 9, x1 - 3, y1 - 1, shade(color, 1.05), 3)
    picture(s, toy, own, 50, 85, 0.82)
    if set_ == "window":
        # The light on the plastic.
        gloss = Image.new("L", s.image.size, 0)
        d = ImageDraw.Draw(gloss)
        d.polygon(s.px([(x0 + 4, y1 - 2), (x0 + 40, y0 + 2), (x0 + 52, y0 + 2), (x0 + 16, y1 - 2)]), fill=64)
        d.polygon(s.px([(x0 + 22, y1 - 2), (x0 + 58, y0 + 2), (x0 + 61, y0 + 2), (x0 + 25, y1 - 2)]), fill=70)
        s.image.paste(Image.new("RGB", s.image.size, WHITE), (0, 0), gloss)
        s.draw = ImageDraw.Draw(s.image)
    # Its name, on a band across it, aslant; what it says at its foot.
    band = WHITE if sum(color) < 520 else INK
    s.poly([(0, 10), (100, 4), (100, 32), (0, 37)], shade(color, 0.5))
    s.poly([(0, 8), (100, 2), (100, 29), (0, 34)], band)
    text = shade(color, 0.85) if band == WHITE else WHITE
    s.text(50, 18.6, word, font, 24, text, 0.0, room=88)
    s.box(0, 134, 100, 150, shade(color, 0.62))
    s.disc(13, 141, 6.4, YELLOW)
    s.text(13, 141.2, rng.choice(["3+", "4+", "5+", "6+"]), font, 6.6, INK)
    s.box(24, 137.6, 24 + rng.uniform(26, 44), 139.8, WHITE)
    s.box(24, 142.4, 24 + rng.uniform(16, 34), 144.2, shade(color, 1.5))
    if index % 5 == 1:
        star(s, 85, 44, 13, YELLOW)
        s.text(85, 44.6, "NEW", font, 6.4, RED)
    for k in range(9):
        s.box(80 + 1.9 * k, 137, 80.8 + 1.9 * k + 0.5 * (k % 3 == 0), 146, WHITE)
    s.line([(0, 0), (100, 0), (100, 150), (0, 150), (0, 0)], shade(color, 0.42), 2.2)
    return s.image.resize(FRONT, Image.LANCZOS)


def picture(s, toy, color, x, y, size):
    """What is in the box, drawn apart and laid on it with its shadow."""
    own = Sheet(100, 100, s.scale * size, (255, 0, 255))
    own.font = s.font
    toy(own, color)
    # (What was not drawn on is still of the colour it began in.)
    bare = own.image
    apart = ImageChops.difference(bare, Image.new("RGB", bare.size, (255, 0, 255)))
    mask = functools.reduce(ImageChops.lighter, apart.split()).point(lambda v: 255 if v else 0)
    corner = (int((x - 50 * size) * s.scale), int((y - 50 * size) * s.scale))
    if color is not None:
        shadow = mask.filter(ImageFilter.GaussianBlur(2.0 * s.scale)).point(lambda v: int(v * 0.42))
        s.image.paste(Image.new("RGB", bare.size, (20, 20, 40)), (corner[0] + int(2 * s.scale), corner[1] + int(3 * s.scale)), shadow)
    s.image.paste(bare, corner, mask)
    s.draw = ImageDraw.Draw(s.image)


def sign(index, font):
    word, color = SIGNS[index]
    s = Sheet(100, 25, SIGN[0] / 100 * FINER / 1.5, color)
    s.fade(shade(color, 1.16), shade(color, 0.86))
    s.box(1.2, 1.2, 98.8, 23.8, None, 3, 0.7, shade(color, 1.7))
    s.text(50, 12.9, word, font, 17.5, WHITE, 0.0, room=86)
    return s.image.resize(SIGN, Image.LANCZOS)


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("--font", default=INTER)
    font = asked.parse_args().font
    sheet = Image.new("RGB", (8 * FRONT[0], 4 * FRONT[1] + 4 * SIGN[1]))
    for k in range(len(FRONTS)):
        sheet.paste(front(k, font), (k % 8 * FRONT[0], k // 8 * FRONT[1]))
    for k in range(len(SIGNS)):
        sheet.paste(sign(k, font), (k % 4 * SIGN[0], 4 * FRONT[1] + k // 4 * SIGN[1]))
    sheet.save(OUT, quality=88, optimize=True)
    print(f"{OUT}: {sheet.width} x {sheet.height}, {OUT.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
