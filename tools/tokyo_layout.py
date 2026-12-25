#!/usr/bin/env python3
"""Lays out Tokio de Noche ("Tokyo by Night"), the road circuit through a
great city at night, and writes it into its file
(`assets/circuits/tokio_noche.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, and the hills under it (`HILLS`), which are what
throws the bikes: over each canal of the old quarter, a little up and then
steeply down.
What is worked out from that, and how: see `motocross_layout.py`.

It crosses over itself once, on the loop that climbs to the bridge, so it
turns round no times in all.

Usage: python3 tools/tokyo_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import ROAD, Design, L, R, S, main

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The avenue, over the great crossing.
    S(250, name="avenue"),
    R(62, 90),
    # 2. Up onto the elevated motorway, between the towers' windows.
    S(230, name="ramp"),
    L(230, 42),
    R(190, 78),
    L(230, 36),
    S(330, name="motorway"),
    # 7. Round a whole loop, climbing over itself, and across the bay.
    L(84, 270),
    S(900, name="bridge"),
    # 9. Down off it to the docks.
    R(150, 64),
    S(90),
    L(120, 58),
    S(290, name="docks"),
    R(95, 84),
    # 14. The tunnel, a long bend of lights.
    S(None, name="tunnel"),
    R(420, 26),
    S(120, name="out of the tunnel"),
    R(58, 64),
    # 18. The old quarter: narrow streets, and canals to jump.
    S(200, name="first canal"),
    L(52, 62),
    S(70),
    R(48, 74),
    S(190, name="second canal"),
    L(60, 50),
    S(60),
    R(70, 38),
    S(None, name="temple"),
    # 27. Back to the avenue.
    L(80, 40),
    S(60),
    R(80, 40),
    S(120, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 5.0), (1, 0.6, 5.0), (2, 0.12, 5.4), (2, 0.95, 19.0), (4, 0.5, 20.0), (6, 0.5, 20.0),
    (7, 0.1, 21.0), (7, 0.9, 41.0), (8, 0.15, 45.5), (8, 0.5, 47.5), (8, 0.85, 45.5),
    (9, 0.4, 36.5), (11, 0.35, 17.5), (12, 0.12, 6.6), (12, 0.9, 6.0), (14, 0.15, 5.6), (15, 0.5, 5.0),
    # The old quarter, down its hill, over a canal and then another.
    (18, 0.03, 11.0), (18, 0.13, 11.1), (18, 0.33, 12.9), (18, 0.37, 12.9), (18, 0.62, 7.9), (18, 0.90, 7.0),
    (20, 0.5, 6.8), (22, 0.03, 6.8), (22, 0.12, 6.9), (22, 0.33, 8.7), (22, 0.37, 8.7), (22, 0.62, 4.1),
    (22, 0.92, 3.4), (26, 0.5, 3.6),
]

DESIGN = Design("tokio_noche.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=0,
                spacing=60.0, near=14.0, banked=lambda piece, radius: None)


if __name__ == "__main__":
    main(DESIGN, __doc__)
