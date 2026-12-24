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

from motocross_layout import Bikes, Design, L, R, S, main

ROAD = Bikes(top=80.0, accel=14.5, brake=28.0, grip=65.0)

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The square at the top of the hill, and down the great street to the
    # bay: three crossings, each flown off.
    S(760, name="descent"),
    # 1. Round the foot of it, onto the waterfront.
    R(62, 90),
    # 2. Along the piers, flat out.
    S(560, name="waterfront"),
    # Through the fishermen's market.
    L(70, 42),
    S(30),
    R(70, 42),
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
    R(34, 80),
    S(150),
    L(30, 85),
    S(110),
    R(34, 85),
    # 19. Up the street of the painted houses, a crossing at each step.
    S(None, name="climb"),
    # 20. Down the winding street of flowers.
    L(30, 70),
    R(25, 135),
    L(25, 130),
    R(25, 130),
    L(30, 75),
    # 25. And up past the park to the square.
    S(120),
    R(60, 75),
    S(170, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    # Level over the line, then three blocks down, a crossing between each two.
    (0, 0.0, 70.0), (0, 0.13, 70.0), (0, 0.355, 51.0), (0, 0.39, 51.0),
    (0, 0.615, 31.5), (0, 0.65, 31.5), (0, 0.92, 9.0),
    # The waterfront, and the bridge's humped deck.
    (1, 0.1, 4.8), (3, 0.0, 4.5), (6, 0.5, 4.5), (8, 0.12, 19.0), (8, 0.5, 26.0), (8, 0.9, 22.0),
    # The motorway over the roofs, down to the centre.
    (10, 0.5, 19.0), (11, 0.5, 21.0), (12, 1.0, 14.0), (13, 0.4, 11.0), (18, 0.0, 11.0),
    # Three blocks up, and a last rise to the top of the winding street.
    (19, 0.05, 12.0), (19, 0.28, 27.0), (19, 0.32, 27.0), (19, 0.57, 43.0), (19, 0.61, 43.0),
    (19, 0.88, 60.0), (19, 1.0, 61.0),
    # Down it, and up to the square.
    (20, 0.5, 60.0), (24, 0.5, 43.0), (25, 0.1, 43.0), (27, 0.3, 69.0), (27, 0.5, 70.0),
]

DESIGN = Design("siete_colinas.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=-1, spacing=60.0)


if __name__ == "__main__":
    main(DESIGN, __doc__)
