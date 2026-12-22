#!/usr/bin/env python3
"""Lays out La Gran Muralla, the motocross circuit along the top of an
ancient fortified wall, and writes it into its file
(`assets/circuits/gran_muralla.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it (`HILLS`). What is worked out from
that, and how: see `motocross_layout.py`.

Usage: python3 tools/gran_muralla_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import Design, L, R, S, main, row, table

# The lap, from the finish line. `None`: as long as it takes to close it.
#
# On the wall there are no mounds: its deck itself rises and falls over the
# ridge, in humps with their stone ramps up and down. The towers stand over
# the road where it runs straight and level, no jump just before them (their
# passages are not to be flown through).
LAP = [
    # The start straight, down into the saddle of the pass and up out of it,
    # over the first two humps.
    S(270, table(84, 1.9, 13, 24, 36), table(178, 1.2, 12, 18, 34)),
    R(80, 50),
    # Up to the first watchtower, on its peak, and over the hump past it.
    S(250, table(116, 2.0, 14, 30, 44)),
    L(48, 100),
    # The dragon's back: hump after hump, climbing, each landing on the way
    # down from the one flown over.
    S(290, row(18, 1.6, 14, 34, 3, 82, top=10), name="dragon"),
    R(110, 30),
    # Over the crest.
    S(92, table(6, 0.8, 11, 14, 34)),
    # Round the shoulder of the mountain.
    L(42, 125),
    # The tower on the summit, and the dive off it, flown twice.
    S(None, table(80, 2.4, 14, 34, 50), table(204, 2.0, 13, 28, 46), name="dive"),
    L(120, 35),
    # A double over the ravine, up onto the next ridge.
    S(175, row(8, 1.6, 13, 22, 2, 36)),
    R(60, 75),
    # Down off the wall, to the earth.
    S(130, table(14, 1.3, 12, 18, 30)),
    # In the valley, round the village: a triple, the longest table and
    # another, before the wall again.
    L(50, 140),
    S(None, row(22, 1.6, 12, 18, 2, 30), table(94, 1.6, 12, 24, 36), table(190, 2.4, 15, 30, 40),
      table(304, 1.2, 12, 16, 32), name="south"),
    R(70, 60),
    # And up on it.
    S(110, table(16, 1.2, 12, 14, 34)),
    L(36, 175),
    # A kicker out of the hairpin, towards the fortress, and through it.
    S(150, table(6, 0.9, 10, 6, 20), name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 24.0), (0, 0.5, 22.5), (1, 0.0, 27.5), (2, 0.0, 34.0), (2, 0.3, 40.0),
    (2, 0.5, 41.5), (3, 0.0, 34.0), (4, 0.0, 31.5), (4, 0.5, 42.0), (5, 0.0, 55.0),
    (6, 0.0, 60.5), (6, 0.5, 63.0), (7, 0.0, 61.5), (8, 0.0, 69.0), (8, 0.16, 72.0),
    (8, 0.6, 58.5), (9, 0.0, 43.5), (10, 0.0, 39.5), (10, 0.5, 42.0), (11, 0.0, 37.0),
    (12, 0.0, 28.5), (13, 0.0, 14.5), (13, 0.7, 5.5), (14, 0.0, 3.5), (14, 0.5, 4.5),
    (15, 0.0, 9.0), (16, 0.0, 16.5), (17, 0.0, 26.0), (18, 0.0, 28.5), (18, 0.6, 26.0),
]

DESIGN = Design("gran_muralla.ron", LAP, HILLS, wall=5.0)


if __name__ == "__main__":
    main(DESIGN, __doc__)
