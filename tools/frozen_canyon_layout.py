#!/usr/bin/env python3
"""Lays out Cañón Helado, the frozen canyon the hover bikes race through,
and writes it into its file (`assets/circuits/canon_helado.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the heights under it (`HILLS`). What is worked out
from that, and how: see `motocross_layout.py`.

Usage: python3 tools/frozen_canyon_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import HOVER, Design, L, R, S, main, table

# How high the lap is over the sea, a hand over the water.
SEA = -2.65
LAKE = 12.6

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The polar base, on its shelf over the gorge.
    S(660, table(330, 2.4, 40, 90, 160), name="base"),
    # Down into the gorge, between its walls of ice.
    R(200, 60),
    S(130),
    L(185, 75),
    S(330, table(20, 1.5, 34, 60, 110), name="crevasse"),
    R(165, 80),
    S(130),
    L(185, 45),
    # 8. Out of it and onto the frozen lake, flying into its long bend.
    S(360, table(100, 1.7, 34, 60, 130), name="shore"),
    R(240, 130),
    S(110),
    L(190, 30),
    S(110),
    R(185, 70),
    # 14. Up to the glacier and into it.
    S(None, table(150, 1.6, 34, 60, 130), name="climb"),
    R(320, 20),
    # 16. Out of the blue cave, off the lip of the frozen falls: the leap.
    S(730, table(210, 5.2, 80, 2, 70), name="leap"),
    # Among the icebergs, on the sea.
    R(420, 55),
    S(120),
    L(220, 40),
    S(330, name="arch"),
    R(200, 45),
    S(None, name="sea"),
    # 23. The spiral up from it, over the way in, back to the base.
    L(178, 270),
    S(280, name="grid"),
]
# The heights under it (m), straight from each to the next, and eased, as
# (piece, share of it, height).
HILLS = [
    (0, 0.0, 52.0), (0, 0.95, 52.0), (7, 0.0, 17.0), (8, 0.1, LAKE), (13, 1.0, LAKE),
    (14, 0.92, 44.0), (16, 0.41, 44.0), (16, 0.98, SEA), (22, 0.93, SEA), (23, 0.97, 50.0),
    (24, 0.6, 52.0),
]
# Where the lap is on bare ice, which grips less: to drift over.
ON_THE_LAKE = {9, 11, 13}
ON_THE_SEA = {17, 19, 21}


def banked(piece, _):
    if piece in ON_THE_LAKE:
        return "factor: 0.6, grip: 0.78"
    if piece in ON_THE_SEA:
        return "factor: 0.0, grip: 1.3"
    return "factor: 2.5, grip: 1.3, steep: 2.0"


DESIGN = Design("canon_helado.ron", LAP, HILLS, wall=15.0, bikes=HOVER, turns=0,
                spacing=90.0, ease=320.0, banked=banked)


if __name__ == "__main__":
    main(DESIGN, __doc__)
