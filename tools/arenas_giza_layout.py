#!/usr/bin/env python3
"""Lays out Arenas de Giza, the motocross circuit over the dunes by the
pyramids, and writes it into its file (`assets/circuits/arenas_giza.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it (`HILLS`). What is worked out from
that, and how: see `motocross_layout.py`.

Usage: python3 tools/arenas_giza_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import Design, L, R, S, main, row, table

# The lap, from the finish line. `None`: as long as it takes to close it.
#
# With long bends round the dunes: the fastest of the motocross ones, ridden
# from crest to crest. What is on its straights is of sand: long tables, and
# waves as the wind makes them. The last table before a long bend (75 m round
# or more) is flown into it: off its lip on the straight, down on its way down
# already turning. (Never into a tighter one: in the air a bike hardly turns.)
LAP = [
    # The avenue, out of the temple's gate, straight at the pyramids.
    S(320, table(94, 1.9, 14, 26, 40), table(194, 1.2, 12, 20, 36), table(282, 1.4, 12, 22, 40)),
    # Round the foot of the first of them, into which the last table lands.
    L(85, 90),
    # The whoops, skimmed from top to top.
    S(140, row(18, 0.42, 6.5, 6.5, 8, 13), name="whoops"),
    R(55, 55),
    S(120, table(8, 1.2, 12, 14, 34), table(76, 1.4, 12, 22, 40)),
    L(80, 150),
    # Up the great dune, crest after crest.
    S(200, row(24, 1.5, 12, 22, 2, 36), table(142, 1.5, 12, 24, 50), name="dune"),
    R(80, 70),
    # And off its top: the longest flight.
    S(170, table(40, 2.6, 16, 36, 50)),
    L(42, 90),
    # A double over the hollow, and a table out of it.
    S(170, row(14, 1.4, 12, 16, 2, 28), table(130, 1.1, 11, 18, 34)),
    R(80, 55),
    S(120, table(34, 1.2, 12, 16, 36)),
    # The horseshoe.
    L(52, 180),
    S(None, row(16, 0.5, 7, 7, 2, 14), table(100, 1.1, 11, 18, 36)),
    R(110, 40),
    # Along the river, by the palms.
    S(None, table(14, 2.2, 15, 30, 44), name="river"),
    R(70, 90),
    S(140, table(14, 1.0, 11, 14, 32), table(96, 1.4, 12, 22, 42)),
    L(78, 160),
    # Two rollers out of the last bend, towards the temple.
    S(230, row(14, 0.5, 7, 7, 2, 14), table(60, 1.3, 12, 18, 36), name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 9.0), (0, 0.3, 9.0), (0, 0.7, 12.0), (1, 0.0, 15.0), (1, 0.5, 18.0),
    (2, 0.0, 17.0), (2, 1.0, 15.0), (3, 0.5, 13.0), (4, 0.2, 11.5), (5, 0.0, 9.5),
    (5, 0.5, 11.5), (6, 0.0, 15.5), (6, 0.5, 22.0), (7, 0.0, 28.0), (7, 0.6, 31.5),
    (8, 0.15, 32.0), (8, 0.6, 27.0), (9, 0.0, 22.0), (9, 1.0, 17.0), (10, 0.45, 13.5),
    (11, 0.0, 15.0), (11, 1.0, 17.5), (12, 0.6, 15.5), (13, 0.0, 13.0), (13, 0.5, 9.5),
    (14, 0.0, 8.0), (14, 0.7, 9.5), (15, 0.5, 9.0), (16, 0.1, 7.5), (16, 0.7, 4.5),
    (17, 0.0, 3.5), (17, 1.0, 4.0), (18, 0.5, 6.0), (19, 0.0, 7.5), (19, 0.6, 9.5),
    (20, 0.1, 10.0), (20, 0.6, 9.0),
]

DESIGN = Design("arenas_giza.ron", LAP, HILLS, wall=6.0)


if __name__ == "__main__":
    main(DESIGN, __doc__)
