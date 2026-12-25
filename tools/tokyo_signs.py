#!/usr/bin/env python3
"""Draws the signs of Tokio de Noche's shops, in one picture
(`assets/textures/tokyo_signs.png`): sixteen upright ones over sixteen lying
ones, their letters and their frames white on black, to be lit in any colour
(see `src/game/tokyo/tokyo.wgsl`).

What they say is what such shops are (noodles, baths, books, a clockmaker's):
no name of any real one. Needs Pillow and a Japanese font, the IPA Gothic one
unless `--font` says another.

Usage: python3 tools/tokyo_signs.py [--font font.ttf]
"""

import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "assets/textures/tokyo_signs.png"
IPA = "/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf"
# How big each sign is in the picture (px); an upright one, as wide as a
# lying one is high.
LONG, SHORT = 512, 128

UPRIGHT = [
    "ラーメン", "居酒屋", "カラオケ", "喫茶店", "焼き鳥", "天ぷら", "寿司", "薬局",
    "銭湯", "ホテル", "麻雀", "本屋", "酒場", "電気店", "映画館", "歯科",
]
LYING = [
    "らーめん", "ゲーム", "純喫茶", "カメラ", "花屋", "文房具", "たこ焼き", "牛丼",
    "そば・うどん", "駐車場", "出口 港", "楽器", "時計", "レコード", "おみやげ", "中央 空港",
]


def sign(text, size, font_file):
    """A sign of `size`, `text` down it or along it, in a frame."""
    wide, high = size
    upright = high > wide
    image = Image.new("L", size, 0)
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((6, 6, wide - 7, high - 7), radius=16, outline=255, width=5)
    room = (max(size) - 44) / len(text)
    letters = int(min(room, 88))
    font = ImageFont.truetype(font_file, letters)
    for k, letter in enumerate(text):
        along = max(size) / 2 + (k - (len(text) - 1) / 2) * room * (0.94 if room < 100 else 0.86)
        at = (wide / 2, along) if upright else (along, high / 2)
        if letter == "ー" and upright:
            # (The mark of a long vowel stands up in an upright word.)
            x, y = at
            draw.line((x, y - 0.38 * letters, x, y + 0.38 * letters), fill=255, width=9)
            continue
        draw.text(at, letter, font=font, fill=255, anchor="mm", stroke_width=3, stroke_fill=255)
    return image


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("--font", default=IPA)
    font = asked.parse_args().font
    picture = Image.new("L", (16 * SHORT, LONG + 4 * SHORT), 0)
    for k, text in enumerate(UPRIGHT):
        picture.paste(sign(text, (SHORT, LONG), font), (k * SHORT, 0))
    for k, text in enumerate(LYING):
        picture.paste(sign(text, (LONG, SHORT), font), (k % 4 * LONG, LONG + k // 4 * SHORT))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    picture.save(OUT, optimize=True)
    print(f"{OUT}: {picture.size[0]} x {picture.size[1]}, {OUT.stat().st_size // 1024} kB")


if __name__ == "__main__":
    main()
