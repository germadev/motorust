#!/usr/bin/env python3
"""Lays out Lomo del Dragón, a motocross lap from a tournament of martial
arts to the back of a dragon that rears up in the sky, and writes it into its file
(`assets/circuits/lomo_dragon.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it (`HILLS`). What is worked out from
that, and how: see `motocross_layout.py`.

Usage: python3 tools/dragons_back_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import Design, L, R, S, brow, main, row, table

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The tournament: under the gate, off a table, under the dragon.
    S(169, table(60, 1.8, 14, 24, 32), name="tournament"),
    R(34, 105),
    # 2. The needles: from one peak to the next, the last into the bend.
    S(220, table(20, 2.0, 15, 24, 28), table(122, 2.2, 15, 34, 34), name="needles"),
    L(30, 100),
    S(119, table(16, 1.6, 14, 24, 32), name="last needle"),
    R(38, 130),
    # 6. Down to the beach, and along the sea.
    S(126, name="way down"),
    R(85, 35),
    S(150, row(30, 0.3, 5.0, 5.0, 8, 10), name="beach"),
    R(48, 65),
    # 10. The desert of craters: two tables, a berm, and the great jump.
    S(174, table(18, 1.6, 12, 22, 24), table(100, 1.6, 12, 26, 28), name="craters"),
    R(24, 150),
    S(198, table(56, 3.0, 18, 34, 42), name="great jump"),
    L(26, 135),
    # 14. The mountain, to its brink: the leap onto the dragon's back.
    S(None, brow(6, 12.0, 96, 22, 6.5), name="mountain"),
    R(46, 75),
    L(46, 90),
    S(59, row(6, 0.3, 4.5, 4.5, 5, 9), name="scales"),
    R(46, 100),
    L(46, 115),
    S(61, row(6, 0.3, 4.5, 4.5, 5, 9), name="more scales"),
    L(50, 115),
    # 22. Down its tail, to the tournament.
    S(None, name="tail"),
    L(30, 105),
    S(66, name="grid"),
]
# The heights under it (m), as (piece, share of it, height).
HILLS = [
    (0, 0.0, 9.0), (0, 0.9, 9.0), (2, 0.08, 15.0), (2, 0.55, 19.0), (3, 0.0, 20.5),
    (4, 0.2, 22.0), (4, 1.0, 19.0), (5, 0.7, 17.0), (6, 0.95, 4.5), (7, 0.7, 2.2),
    (9, 0.5, 2.2), (10, 0.05, 4.5), (10, 1.0, 7.0), (12, 0.2, 8.0), (12, 0.9, 8.0),
    (13, 0.0, 8.5), (14, 0.0, 14.5), (14, 0.55, 28.0), (15, 1.0, 29.0), (17, 0.5, 29.0), (20, 0.5, 28.0),
    (21, 0.4, 27.0), (22, 0.95, 9.0), (24, 0.0, 9.0), (24, 0.7, 9.0),
]


DESIGN = Design("lomo_dragon.ron", LAP, HILLS, wall=6.2, turns=0, spacing=30.0, ease=40.0)


if __name__ == "__main__":
    main(DESIGN, __doc__)
