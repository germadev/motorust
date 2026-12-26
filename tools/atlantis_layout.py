#!/usr/bin/env python3
"""Lays out Atlantis, the hover bikes' lap down through a whirlpool to a city
under the sea and back up out of the water, and writes it into its file
(`assets/circuits/atlantida.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the heights under it (`HILLS`). What is worked out
from that, and how: see `motocross_layout.py`.

Usage: python3 tools/atlantis_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import HOVER, Design, L, R, S, main, table

# How high the sea's surface is over its floor, the harbour over that, and
# how far down the whirlpool lets the bikes out.
SURFACE = 72.0
QUAY = SURFACE + 4.0
THROAT = 24.0

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The harbour, along its mole, at dusk.
    S(360, name="harbour"),
    # The whirlpool: once round its wall, ever nearer its throat.
    L(290, 60), L(265, 60), L(242, 60), L(220, 60), L(200, 60), L(185, 60),
    # 7. Out through its wall, into the reef: a tube of glass.
    S(550, name="reef"),
    R(280, 120),
    # 9. The avenue of the drowned city.
    S(450, table(110, 1.7, 34, 60, 130), name="avenue"),
    L(250, 65),
    # 11. Round the canals, in and out of the great bubbles.
    R(220, 150),
    S(None, table(60, 1.6, 34, 40, 150), name="last canal"),
    # 13. The trench, in the dark: flat out from side to side.
    L(280, 45), R(240, 75), L(280, 35), S(230, name="trench"), R(250, 35),
    # 18. Up to the palace, and out of the sea.
    S(None, name="palace"),
    R(260, 125),
    S(640, table(200, 5.0, 80, 2, 70), name="leap"),
]
# The heights under it (m), straight from each to the next, and eased, as
# (piece, share of it, height).
HILLS = [
    (0, 0.0, QUAY), (0, 0.9, QUAY), (6, 0.8, THROAT), (7, 0.5, 18.0), (8, 0.5, 14.0),
    (9, 0.6, 14.0), (10, 0.5, 20.0), (11, 0.5, 24.0), (12, 0.6, 18.0), (14, 0.2, 5.0),
    (17, 0.9, 5.0), (18, 0.5, 9.0), (19, 0.3, 13.0), (20, 0.38, SURFACE + 1.5),
    (20, 0.75, SURFACE + 1.5), (20, 0.95, QUAY),
]

# The bends to brake for: round the canals.
SLOWER = (11,)


def banked(piece, _):
    grip = 1.1 if piece in SLOWER else 1.3
    return f"factor: 2.5, grip: {grip}, steep: 2.0"


DESIGN = Design("atlantida.ron", LAP, HILLS, wall=15.0, bikes=HOVER, turns=0,
                spacing=90.0, ease=260.0, banked=banked)


if __name__ == "__main__":
    main(DESIGN, __doc__)
