#!/usr/bin/env python3
"""Lays out the stadium supercross and writes it into its file
(`assets/circuits/supercross.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it (`HILLS`). What is worked out from
that, and how: see `motocross_layout.py`.

It is folded into the floor of a stadium, an eight: up the middle and under
the bridge, round the north end, over the bridge from side to side, and back
round the south end.

Usage: python3 tools/supercross_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import Design, L, R, S, main, row, table


def double(into, height, up, gap, down):
    """Two mounds, the second's lip `gap` past the first's: off the one and
    down the far side of the other."""
    return (dict(into=into, height=height, up=up, top=0.0, down=min(8.0, gap - 7.0), count=1, every=0.0),
            dict(into=into + up + gap - 7.0, height=height, up=7.0, top=0.0, down=down, count=1, every=0.0))


# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # The start, up the middle of the floor: under the arch and off the
    # finish table, under the bridge and into the first bend.
    S(160, table(6, 1.0, 9, 20, 16)),
    R(24, 180),
    S(58, table(5, 1.0, 9, 14, 18)),
    L(19.6, 180),
    # The first rhythm section, up the east side.
    S(86, *double(2, 0.8, 8, 15, 12), *double(37, 0.6, 8, 18, 13)),
    L(20, 90),
    # The whoops, right across the north end.
    S(124, row(8, 0.32, 4.5, 4.5, 11, 9)),
    L(20, 90),
    # Down the west side, a table, and up to the bridge: over the start.
    S(106.5, table(8, 3.0, 15, 28, 30)),
    L(22, 90),
    S(None, name="bridge"),
    R(22, 90),
    # The triple, down the east side into the tallest berm.
    S(104.5, table(14, 1.9, 14, 0, 9), table(38, 0.9, 5, 0, 5), table(48, 1.6, 9, 0, 26)),
    R(20, 90),
    # The second rhythm section, across the south end: two by two.
    S(124, *double(8, 0.9, 8, 17, 14), *double(56, 0.7, 8, 20, 16)),
    R(20, 90),
    S(None, table(8, 1.4, 10, 22, 18)),
    R(19.6, 180),
    S(58, *double(4, 0.9, 9, 16, 14)),
    L(24, 180),
    S(40, name="grid"),
]
HILLS = [
    (0, 0.0, 0.0), (0, 1.0, 0.0), (5, 0.0, 0.0), (8, 0.45, 0.0), (9, 0.0, 4.6), (9, 1.0, 7.6),
    (10, 0.28, 9.0), (10, 0.6, 9.0), (11, 0.0, 4.6), (11, 1.0, 0.7), (12, 0.12, 0.0), (15, 0.0, 0.0), (20, 0.5, 0.0),
]


def banked(piece, radius):
    """Every bend a berm, heaped up on its outside (`raised`)."""
    return f"factor: {0.33 * radius / 7.0:.2f}, grip: 1.3, steep: 2.4, raised: true"


DESIGN = Design("supercross.ron", LAP, HILLS, wall=6.2, turns=0, spacing=22.5, banked=banked)


if __name__ == "__main__":
    main(DESIGN, __doc__)
