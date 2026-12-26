#!/usr/bin/env python3
"""Lays out Tokio de Noche ("Tokyo by Night"), the road circuit through a
great city at night, and writes it into its file
(`assets/circuits/tokio_noche.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, and the hills under it (`HILLS`), which are what
throws the bikes: over each canal of the old quarter, a little up and then
steeply down.
What is worked out from that, and how: see `motocross_layout.py`.

It is a city's elevated motorway, not its streets: no corner of it is a
street corner. It leaves the avenue round a whole loop that climbs over it,
sweeps between the towers without a straight, crosses the bay on a bridge
that bends all its length, and comes down a spiral inside itself; so it turns
round once, to the right, in all.

Usage: python3 tools/tokyo_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import ROAD, Design, L, R, S, main

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The avenue, over the great crossing.
    S(300, name="avenue"),
    # 1. Round and up, and over the avenue.
    L(118, 270),
    S(160, name="over the avenue"),
    # 3. The motorway between the towers' windows, bend after bend.
    L(200, 52),
    R(150, 112),
    L(165, 92),
    R(210, 64),
    S(120, name="motorway"),
    # 8. Across the bay, bending all the way.
    R(560, 82),
    S(50),
    # 10. Down the spiral, its second turn inside the first, and out under it.
    R(118, 200),
    R(72, 226),
    S(40),
    # 13. The docks, and the tunnel under the bay's arm.
    L(420, 24),
    S(None, name="docks and tunnel"),
    R(300, 24),
    S(60),
    # 17. The old quarter: hairpins, and a canal to jump on the way to each.
    R(74, 86),
    S(170, name="first canal"),
    L(38, 158),
    S(190),
    R(39, 180),
    S(70),
    # 23. Beside the river, winding with it.
    L(112, 34),
    R(112, 64),
    L(112, 48),
    S(None, name="second canal and the arcade"),
    # 27. Back to the avenue.
    R(62, 40),
    S(50),
    L(56, 70),
    S(40),
    R(70, 30),
    S(60, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 5.0), (1, 0.02, 5.0), (1, 0.14, 6.4), (1, 0.9, 21.0), (2, 0.6, 22.0),
    (4, 0.3, 21.0), (4, 0.9, 23.5), (6, 0.2, 24.5), (7, 0.5, 27.0), (8, 0.22, 40.0), (8, 0.5, 45.5), (8, 0.8, 45.0),
    (9, 0.8, 42.0), (10, 0.5, 32.0), (11, 0.5, 15.0), (12, 0.8, 7.4), (13, 0.7, 5.6), (14, 0.35, 5.0), (15, 0.5, 5.0),
    # The old quarter, down its hill, over a canal and then another.
    (18, 0.03, 11.0), (18, 0.15, 11.1), (18, 0.39, 12.9), (18, 0.43, 12.9), (18, 0.72, 7.9), (18, 0.98, 7.0),
    (20, 0.5, 6.4), (22, 0.5, 6.6), (24, 0.5, 6.9),
    (26, 0.02, 6.9), (26, 0.07, 7.0), (26, 0.23, 8.7), (26, 0.26, 8.7), (26, 0.46, 4.1),
    (26, 0.7, 3.4), (30, 0.5, 3.8),
]

DESIGN = Design("tokio_noche.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=-1,
                spacing=60.0, near=14.0, banked=lambda piece, radius: None)


if __name__ == "__main__":
    main(DESIGN, __doc__)
