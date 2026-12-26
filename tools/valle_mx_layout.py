#!/usr/bin/env python3
"""Lays out Valle MX, the motocross circuit in the valley, and writes it into
its file (`assets/circuits/valle_mx.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it (`HILLS`). What is worked out from
that, and how: see `motocross_layout.py`.

Usage: python3 tools/valle_mx_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import Design, L, R, S, main, row, table

# The lap, from the finish line. `None`: as long as it takes to close it.
#
# Its jumps are shared out as on a real one (the MXGP of Darwin's: 21 and
# nine waves in 1.6 km): two or three things on every straight, a table at
# the finish, and rollers where the bikes come out of a bend.
LAP = [
    # The start straight, wide open over the finish table into the first bend.
    # It is a great one: time for a turn over in the air.
    S(235, table(62, 4.8, 26, 50, 46)),
    # The first bend, a big berm all the way round.
    R(40, 180),
    # Out of it over two rollers and down the hill: the big table, over the
    # paddock road.
    S(215, row(14, 0.5, 7, 7, 2, 14), table(72, 2.4, 15, 32, 28)),
    L(46, 90),
    # The double, up onto the east bank, and a table before the brakes.
    S(230, row(18, 1.9, 13, 18, 2, 35), table(128, 1.1, 12, 12, 20)),
    # The horseshoe round the pond, tight one way and then the other.
    L(32, 170),
    R(40, 170),
    # The waves, skimmed from top to top flat out.
    S(165, row(14, 0.42, 6.5, 6.5, 9, 13)),
    L(52, 90),
    # Up to the ridge: a kicker, the step-up and a table.
    S(235, table(6, 0.9, 9, 0, 11), table(50, 2.2, 14, 28, 36),
      table(146, 1.1, 12, 14, 22)),
    L(44, 90),
    # Along the ridge flat out: a kicker, and the longest flight of the
    # lap...
    S(None, table(14, 1.3, 11, 0, 14), table(62, 5.6, 28, 54, 50), name="ridge"),
    # ...and the esses down off it, taken without lifting: between one bend
    # and the next, a low table, straight on (nobody turns in the air).
    R(100, 30),
    S(62, table(4, 1.2, 12, 18, 24)),
    L(100, 60),
    S(62, table(4, 1.2, 12, 18, 24)),
    R(100, 30),
    S(20),
    L(42, 90),
    # The way back down the west side: the triple, and more esses, with
    # their tables too.
    S(165, row(20, 1.6, 12, 16, 3, 34)),
    R(105, 28),
    S(58, table(4, 1.0, 12, 16, 22)),
    L(105, 56),
    S(58, table(4, 1.0, 12, 16, 22)),
    R(105, 28),
    S(None, name="west"),
    # The last bend, tight, onto the start straight, over two rollers to the
    # grid.
    L(30, 180),
    S(120, row(8, 0.5, 7, 7, 2, 14), name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 0.0), (0, 0.55, 0.0), (1, 0.0, 1.6), (1, 0.5, 5.6), (1, 1.0, 9.5),
    (2, 0.5, 6.4), (3, 0.0, 1.8), (4, 0.0, 0.3), (4, 0.6, 1.0), (4, 1.0, 3.4),
    (5, 0.5, 7.0), (6, 0.2, 9.0), (6, 1.0, 8.0), (7, 0.5, 7.8), (8, 0.0, 8.8),
    (8, 1.0, 13.0), (9, 0.5, 19.5), (10, 0.0, 25.5), (10, 1.0, 28.5), (11, 0.4, 29.5),
    (12, 0.0, 28.5), (13, 0.0, 26.0), (14, 0.0, 22.6), (15, 0.0, 17.6), (16, 0.0, 14.4),
    (17, 0.0, 12.6), (19, 0.0, 10.4), (19, 0.5, 9.2), (20, 0.0, 8.2), (21, 0.0, 6.8),
    (22, 0.0, 5.0), (23, 0.0, 3.0), (24, 0.0, 1.7), (25, 0.0, 0.8), (26, 0.5, 0.2),
    (27, 0.0, 0.0),
]

DESIGN = Design("valle_mx.ron", LAP, HILLS)


if __name__ == "__main__":
    main(DESIGN, __doc__)
