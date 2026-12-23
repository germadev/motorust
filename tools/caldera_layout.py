#!/usr/bin/env python3
"""Lays out the Caldera, the hover bikes' lap inside a volcano, and writes it
into its file (`assets/circuits/caldera.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the heights under it (`HILLS`). What is worked out
from that, and how: see `motocross_layout.py`.

Usage: python3 tools/caldera_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import HOVER, Design, L, R, S, main, table

# How high the lap is over the lava, a hand over it.
LAVA = -2.65

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The foundry, on its shelf on the crater's wall, and off its end in
    # a jump that lands in the bend down.
    S(640, table(440, 2.2, 38, 70, 150), name="foundry"),
    # Down round the inside of the crater.
    L(360, 165),
    # 2. Off its shore onto the lake of lava.
    S(420, table(40, 1.6, 34, 60, 120), name="shore"),
    L(330, 40),
    S(160, name="arch"),
    R(240, 75),
    # 6. The gorge of basalt.
    S(110),
    R(175, 70),
    S(330, table(20, 1.5, 34, 60, 110), name="gorge"),
    L(170, 50),
    S(110),
    R(170, 110),
    # 12. Into the lava tube and up it.
    S(None, name="tube"),
    R(260, 90),
    # 14. Out of it and over the lake, and over the way down.
    S(None, table(590, 5.0, 80, 2, 70), name="leap"),
    # 15. Out of the crater, over the slopes of ash.
    R(180, 90),
    S(450, table(120, 1.7, 34, 60, 130), name="ash"),
    L(170, 180),
    S(400, name="grid"),
]
# The heights under it (m), straight from each to the next, and eased, as
# (piece, share of it, height).
HILLS = [
    (0, 0.0, 58.0), (0, 0.9, 58.0), (1, 0.98, 6.0), (2, 0.55, LAVA), (4, 1.0, LAVA),
    (6, 0.0, 6.0), (11, 1.0, 16.0), (13, 0.9, 46.0), (14, 0.66, 46.0), (14, 0.97, 6.0),
    (15, 0.5, 6.0), (18, 0.5, 58.0),
]


# The gorge's bends, which grip less than the others: to brake for.
GORGE = (7, 9, 11)


def banked(piece, _):
    grip = 1.15 if piece in GORGE else 1.3
    return f"factor: 2.5, grip: {grip}, steep: 2.0"


DESIGN = Design("caldera.ron", LAP, HILLS, wall=15.0, bikes=HOVER, turns=0,
                spacing=90.0, ease=320.0, banked=banked)


if __name__ == "__main__":
    main(DESIGN, __doc__)
