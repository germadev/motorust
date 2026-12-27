#!/usr/bin/env python3
"""Lays out Tokio de Noche ("Tokyo by Night"), the road circuit through a
great city at night, and writes it into its file
(`assets/circuits/tokio_noche.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, and the hills under it (`HILLS`), which are what
throws the bikes: over each canal of the old quarter, a little up and then
steeply down.
What is worked out from that, and how: see `motocross_layout.py`.

It is its streets: blocks to go round, their corners tight, one part of the
city after another, and a boulevard to be flat out on. Only once does it leave
the ground, on a short flyover, for the city to be seen from over its roofs.

Usage: python3 tools/tokyo_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import ROAD, Design, L, R, S, main

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The avenue, over the great crossing.
    S(264, name="the great crossing"),
    R(60, 90),
    # 2. The street of bars, that bends under its signs.
    S(154, name="street of bars"),
    L(80, 40),
    R(80, 40),
    S(60),
    L(32, 78),
    # 7. Down under the railway, and round behind the station.
    S(130, name="under the railway"),
    R(120, 78),
    S(70),
    R(62, 72),
    # 11. The avenue of electronics, over the hump of a bridge.
    S(310, name="electric avenue"),
    L(38, 84),
    S(130),
    R(46, 104),
    # 15. The boulevard: its canal, round a station, and flat out to the hill.
    S(330, name="boulevard and its canal"),
    L(80, 40),
    S(50),
    R(80, 40),
    S(None, name="boulevard"),
    R(75, 62),
    # 21. Up the shrine's hill, between cherry trees.
    S(70, name="shrine hill"),
    L(60, 58),
    R(48, 112),
    # 24. The flyover, over the roofs, and down.
    S(None, name="flyover"),
    L(170, 50),
    S(110, name="down to the streets"),
    R(44, 96),
    # 28. The old quarter: corner after corner, and a canal at either end.
    S(130, name="first canal"),
    L(30, 88),
    S(80),
    R(31, 112),
    S(75),
    R(30, 70),
    S(70),
    L(34, 84),
    S(130, name="second canal"),
    # 37. Back to the avenue.
    R(120, 6),
    S(150, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 5.0), (0, 0.9, 5.0), (2, 0.1, 5.2), (3, 0.5, 8.6), (5, 0.2, 9.2), (6, 0.5, 8.2), (7, 0.3, 4.2),
    (7, 0.7, 3.4), (8, 0.4, 5.6), (9, 0.5, 7.0), (10, 0.8, 7.0), (11, 0.12, 7.0), (11, 0.3, 8.9),
    (11, 0.36, 8.9), (11, 0.62, 4.8), (12, 0.5, 4.4), (14, 0.5, 4.6), (15, 0.3, 4.8), (15, 0.52, 7.3),
    (15, 0.57, 7.3), (15, 0.9, 3.6), (17, 0.5, 3.6), (19, 0.2, 4.0), (19, 0.8, 7.0), (20, 0.5, 9.0),
    (21, 0.5, 13.0), (22, 0.6, 15.5), (23, 0.5, 16.0), (24, 0.2, 16.6), (24, 0.6, 17.0), (24, 0.95, 15.0),
    (25, 0.6, 9.0), (26, 0.3, 5.4), (27, 0.5, 4.6), (28, 0.12, 4.6), (28, 0.42, 6.5), (28, 0.48, 6.5),
    (28, 0.9, 2.9), (29, 0.7, 2.8), (32, 0.5, 3.0), (35, 0.7, 3.2), (36, 0.1, 3.3), (36, 0.42, 5.3),
    (36, 0.48, 5.3), (36, 0.95, 3.0), (38, 0.5, 4.6),
]

DESIGN = Design("tokio_noche.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=-1,
                spacing=60.0, near=14.0,
                # (A street's corner lies almost flat.)
                banked=lambda piece, radius: "factor: 0.4" if radius < 60 else None)


if __name__ == "__main__":
    main(DESIGN, __doc__)
