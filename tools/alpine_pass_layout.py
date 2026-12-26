#!/usr/bin/env python3
"""Lays out Puerto Alpino ("Alpine Pass"), the road circuit over a mountain
pass, and writes it into its file (`assets/circuits/puerto_alpino.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, and the hills under it (`HILLS`). What is worked
out from that, and how: see `motocross_layout.py`.

Its jumps are no ramps, but brows of the road: where it lies level for a
moment on the way down, and then drops away again.

Usage: python3 tools/alpine_pass_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import ROAD, Design, L, R, S, main

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The village street, and right, to the foot of the wall.
    S(250, name="village"),
    R(75, 84),
    # 2. The staircase: seven legs straight up the mountain's face, one over
    # the other, no two alike.
    S(230, name="first ramp"),
    L(38, 172),
    S(230, name="second leg"),
    R(36, 176),
    S(170, name="third leg"),
    L(36, 180),
    S(110, name="fourth leg"),
    R(36, 172),
    S(130, name="fifth leg"),
    L(40, 176),
    S(210, name="sixth leg"),
    R(44, 168),
    # 14. Up to the top, and through it.
    S(120, name="last leg"),
    L(80, 78),
    S(200, name="summit tunnel"),
    # 17. Out into the air, and down round the mountain's other side.
    S(90, name="balcony"),
    R(150, 106),
    S(130, name="first drop"),
    R(170, 84),
    L(210, 26),
    S(None, name="second drop"),
    R(200, 50),
    L(230, 46),
    S(150, name="third drop"),
    R(150, 102),
    # 27. Along the foot of the staircase, and back into the village.
    S(None, name="meadows"),
    R(80, 96),
    S(150, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    # The village, and the staircase: some 17 % up each leg, less round each
    # bend.
    (0, 0.0, 6.0), (0, 0.7, 7.0), (1, 0.6, 12.0),
    (2, 0.1, 17.0), (2, 1.0, 51.0), (3, 1.0, 57.5),
    (4, 0.86, 91.0), (4, 1.0, 95.0), (5, 1.0, 102.5), (6, 0.82, 126.0), (6, 1.0, 129.5), (7, 1.0, 136.5),
    (8, 0.74, 149.5), (8, 1.0, 153.0), (9, 1.0, 160.5), (10, 0.78, 177.0), (10, 1.0, 180.3), (11, 1.0, 188.0),
    (12, 0.86, 218.5), (12, 1.0, 222.5), (13, 1.0, 230.5), (14, 0.9, 247.0),
    # The top, level through the rock and out onto the balcony.
    (15, 0.8, 254.0), (16, 0.5, 255.0), (17, 0.8, 254.0),
    # And down: steep, level for a moment at each brow, and steep again.
    (18, 0.4, 248.0), (18, 0.93, 238.0), (19, 0.12, 238.5), (20, 0.0, 220.0), (20, 0.8, 182.0),
    (21, 0.8, 164.0), (22, 0.05, 157.0), (22, 0.15, 159.0), (22, 0.47, 126.0),
    (22, 0.565, 128.0), (22, 0.97, 86.0), (23, 0.8, 72.0), (24, 0.8, 50.0), (25, 0.05, 45.0),
    (25, 0.32, 46.5), (25, 1.0, 30.0), (26, 0.8, 13.0), (27, 0.12, 8.0), (27, 0.3, 6.0), (28, 0.5, 6.0),
]


def banked(_, radius):
    """The hairpins a little less than any bend is, for the bank to come and
    go smoothly between one and the next; the others as any is."""
    return "factor: 0.85" if radius < 60 else None


DESIGN = Design("puerto_alpino.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=-1,
                spacing=60.0, near=14.0, ease=28.0,
                # The staircase's ramps level out for its hairpins from well
                # before them: taken too fast, they threw the bike up into
                # the bend.
                eased=(((1, 16), 100.0),), banked=banked)


if __name__ == "__main__":
    main(DESIGN, __doc__)
