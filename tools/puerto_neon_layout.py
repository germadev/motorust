#!/usr/bin/env python3
"""Lays out Puerto Neón, the hover bikes' city by the sea, and writes it into
its file (`assets/circuits/puerto_neon.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the heights under it (`HILLS`). What is worked out
from that, and how: see `motocross_layout.py`. The way off the lap over the
sea (`FORK`) is worked out here from the lap beside it, and written too.

Usage: python3 tools/puerto_neon_layout.py [--write] [--plan plan.png]
"""

import re
import sys

import numpy as np

from motocross_layout import HOVER, Design, L, R, S, engine, main, resolve, table

# How high the lap is over the sea, a hand over it.
SEA = -2.65

# The lap, from the finish line: three loops one after the other, out along
# them over the sea and back over itself in the tube. `None`: as long as it
# takes to close it.
LAP = [
    # 0. The start straight, and off its end in a jump that lands in the
    # bend down to the sea.
    S(620, table(360, 2.0, 38, 70, 150), name="start"),
    R(240, 140),
    # 2. Off the quay onto the sea, and out over it.
    S(900, table(40, 1.6, 34, 60, 120), name="quay"),
    L(280, 90),
    # 4. Off the sea, in a jump into the bend up round the stadium.
    S(None, table(700, 1.6, 34, 60, 130), name="sea"),
    R(250, 120),
    S(360, table(60, 1.6, 34, 60, 140), name="stadium"),
    R(175, 140),
    # 8. The tube, over the lap twice.
    S(None, name="tube"),
    L(300, 80),
    # 10. Out of it, and down through the city.
    S(560, name="out of the tube"),
    R(220, 50),
    S(70),
    L(220, 50),
    S(330, table(50, 2.0, 38, 70, 150), name="city"),
    R(180, 130),
    S(120, name="grid"),
]
# The heights under it (m), straight from each to the next, and eased, as
# (piece, share of it, height).
HILLS = [
    (0, 0.0, 14.0), (0, 0.8, 14.0), (1, 0.85, SEA), (5, 0.05, SEA),
    (7, 0.9, 38.0), (10, 1.0, 38.0), (15, 0.6, 14.0),
]
# The bend on the sea, level as the water.
AFLOAT = 3
# The two tightest, which grip less than the others: to drift round.
TIGHT = (7, 15)


def banked(piece, _):
    if piece == AFLOAT:
        return "factor: 0.0, grip: 1.3"
    return f"factor: 2.5, grip: {1.1 if piece in TIGHT else 1.3}, steep: 2.0"


DESIGN = Design("puerto_neon.ron", LAP, HILLS, wall=15.0, bikes=HOVER, turns=-1,
                spacing=90.0, ease=320.0, banked=banked)

# The way off the lap, braided with it: from and to (m along the lap), how
# far it swings out to either side (m) and how high it crosses over (m). Out
# to the right first, round the outside; over the lap in the middle of its
# bend; and back from its left.
FORK = dict(start=1550.0, end=3120.0, aside=62.0, over=17.0)
# Between which shares of it it climbs and comes down again.
CLIMBS = (0.17, 0.83)


def fork(t):
    """Its control points and its heights over the lap beside it."""
    line, step = t["line"], t["step"]
    n, span = len(line), FORK["end"] - FORK["start"]
    ahead = np.roll(line, -3, 0) - np.roll(line, 3, 0)
    ahead /= np.linalg.norm(ahead, axis=1)[:, None]
    left = np.stack([ahead[:, 1], -ahead[:, 0]], 1)

    def at(share):
        place = (FORK["start"] + share * span) / step
        index, into = int(place) % n, place % 1.0
        beside = lambda way: way[index] * (1 - into) + way[(index + 1) % n] * into
        # Nought and level at its ends and in the middle, over the lap.
        aside = -FORK["aside"] / 0.77 * np.sin(2 * np.pi * share) * np.sin(np.pi * share)
        return beside(line) + beside(left) * aside

    points = [at(share) for share in np.linspace(0, 1, 21)[1:-1]]
    path = np.array([at(share) for share in np.linspace(0, 1, 401)])
    along = np.concatenate([[0.0], np.cumsum(np.hypot(*np.diff(path, axis=0).T))])
    shares = np.linspace(0, 1, 401)
    climb = np.clip((shares - CLIMBS[0]) / (CLIMBS[1] - CLIMBS[0]), 0, 1)
    height = FORK["over"] * (1 - np.cos(2 * np.pi * climb)) / 2
    rise = [(along[i], height[i]) for i in range(0, 401, 10)]
    print(f"fork from {FORK['start']:.0f} to {FORK['end']:.0f} m: {along[-1]:.0f} m long, "
          f"the lap {span:.0f}; steepest {100 * np.abs(np.gradient(height, along)).max():.1f} %")
    return points, rise


def write_fork(t):
    points, rise = fork(t)
    if "--write" not in sys.argv:
        return
    pad = " " * 16
    file = DESIGN.file
    text = file.read_text(encoding="utf-8")
    said = {
        "approach": "".join(f"{pad}    ({x:.1f}, {z:.1f}),\n" for x, z in points),
        "rise": "".join(f"{pad}    ({s:.1f}, {h:.2f}),\n" for s, h in rise),
    }
    for name, items in said.items():
        text, found = re.subn(rf"(\n{pad}{name}: \[\n).*?(\n?{pad}\],)",
                              lambda m: m.group(1) + items + pad + "],", text, count=1, flags=re.S)
        assert found == 1, f"{name} is not in {file}"
    ends = f"{pad}from: {FORK['start']:.1f},\n{pad}to: {FORK['end']:.1f},\n{pad}approach"
    text, found = re.subn(rf"{pad}from: [\d.]+,\n{pad}to: [\d.]+,\n{pad}approach", ends, text)
    assert found == 1
    file.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main(DESIGN, __doc__)
    write_fork(resolve(DESIGN))
