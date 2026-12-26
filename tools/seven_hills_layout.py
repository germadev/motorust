#!/usr/bin/env python3
"""Lays out Siete Colinas ("Seven Hills"), the road circuit through a hilly
city by a bay, and writes it into its file
(`assets/circuits/siete_colinas.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, and the streets' hills under it (`HILLS`). What is
worked out from that, and how: see `motocross_layout.py`.

Its jumps are no ramps, but the streets themselves: where one crosses
another it runs level, and past the crossing it drops away again, so that a
bike flat out flies off it and lands on the way down.

Usage: python3 tools/seven_hills_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import ROAD, Design, L, R, S, main

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The square at the top of the hill, and down the great street to the
    # bay: three blocks, flown off at the two crossings between them.
    S(760, name="descent"),
    # 1. Round the foot of it, onto the waterfront.
    R(62, 90),
    # 2. Along the piers, flat out.
    S(560, name="waterfront"),
    # 3. Through the fishermen's market.
    L(80, 38),
    S(34),
    R(80, 38),
    S(90),
    # 7. Up onto the red bridge.
    R(110, 62),
    S(None, name="bridge"),
    # 9. The elevated motorway, in long bends over the roofs.
    R(190, 58),
    L(210, 40),
    S(120, name="motorway"),
    R(150, 45),
    # 13. Off it and among the towers of the centre: its square corners.
    S(110),
    R(50, 80),
    S(150),
    L(48, 85),
    S(110),
    R(50, 85),
    # 19. Up the street of the painted houses, a crossing at each step.
    S(None, name="climb"),
    # 20. Down the winding street of flowers.
    L(50, 58),
    S(26),
    R(44, 108),
    S(26),
    L(44, 98),
    S(26),
    R(44, 104),
    S(26),
    L(50, 66),
    # 29. And up past the park to the square.
    S(120),
    R(66, 75),
    S(170, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    # Level over the line, then three blocks down, a crossing between each two.
    (0, 0.0, 66.0), (0, 0.13, 66.0), (0, 0.355, 47.0), (0, 0.39, 47.0),
    (0, 0.615, 27.5), (0, 0.65, 27.5), (0, 0.92, 7.5),
    # The waterfront, and the bridge's humped deck.
    (1, 0.1, 4.8), (3, 0.0, 4.5), (6, 0.5, 4.5), (8, 0.12, 19.0), (8, 0.5, 26.0), (8, 0.9, 22.0),
    # The motorway over the roofs, down to the centre.
    (10, 0.5, 19.0), (11, 0.5, 19.5), (12, 0.5, 17.5), (13, 0.5, 14.5), (15, 0.5, 14.0), (17, 0.5, 14.0),
    # Three blocks up, and a last rise to the top of the winding street.
    (19, 0.04, 14.5), (19, 0.29, 23.0), (19, 0.33, 23.0), (19, 0.58, 31.5), (19, 0.62, 31.5),
    (19, 0.86, 39.5), (20, 0.1, 42.0), (20, 0.6, 42.5),
    # Down it, and up to the square.
    (23, 0.5, 40.0), (28, 0.5, 37.0), (29, 0.1, 39.0), (30, 0.5, 55.0), (31, 0.3, 64.5), (31, 0.55, 66.0),
]

# Its bends bank as any road's.
DESIGN = Design("siete_colinas.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=-1,
                spacing=60.0, near=14.0, banked=lambda piece, radius: None)


if __name__ == "__main__":
    main(DESIGN, __doc__)
