#!/usr/bin/env python3
"""Lays out the city in the clouds, the hover bikes' lap over a sea of clouds
at dawn, and writes it into its file (`assets/circuits/ciudad_nubes.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the heights under it (`HILLS`). What is worked out
from that, and how: see `motocross_layout.py`.

Usage: python3 tools/cloud_city_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import HOVER, Design, L, R, S, main, table

# How high the lap is over the clouds, a hand over them.
CLOUDS = -2.65

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The grand terrace, and off its edge: the city's first step down.
    S(600, table(370, 1.7, 36, 40, 160), name="terrace"),
    R(230, 50),
    # 2. The second, flown into the bend.
    S(330, table(50, 1.6, 34, 40, 150), name="second step"),
    L(165, 80),
    # 4. The third, down to the balcony.
    S(380, table(60, 1.6, 34, 40, 150), name="third step"),
    # Round the outside of the city, down to the clouds.
    L(340, 150),
    # 6. Flat out over them, and into the storm.
    S(None, name="clouds"),
    R(300, 30),
    L(230, 120),
    # 9. Out of it over its edge: the great drop, under the viaduct.
    S(None, table(110, 5.0, 80, 2, 70), name="drop"),
    # Round the islands.
    R(175, 180),
    S(560, table(90, 1.7, 34, 60, 130), name="islands"),
    # 12. Up round the great column, over the way in, back to the city.
    L(178, 270),
    S(620, name="viaduct"),
]
# The heights under it (m), straight from each to the next, and eased, as
# (piece, share of it, height).
HILLS = [
    (0, 0.0, 92.0), (0, 0.6, 92.0), (1, 0.2, 74.0), (2, 0.1, 74.0), (3, 0.1, 54.0),
    (4, 0.15, 54.0), (5, 0.05, 34.0), (5, 0.25, 32.0), (5, 0.78, CLOUDS), (6, 0.74, CLOUDS),
    (8, 0.95, 55.0), (9, 0.2, 58.0), (9, 0.86, 9.0), (12, 0.0, 9.0), (12, 0.97, 88.0),
    (13, 0.5, 92.0),
]


# The bends to brake for: the city's corner, and round the islands.
SLOWER = (3, 10)


def banked(piece, _):
    grip = 1.1 if piece in SLOWER else 1.3
    return f"factor: 2.5, grip: {grip}, steep: 2.0"


DESIGN = Design("ciudad_nubes.ron", LAP, HILLS, wall=15.0, bikes=HOVER, turns=1,
                spacing=90.0, ease=320.0, banked=banked)


if __name__ == "__main__":
    main(DESIGN, __doc__)
