#!/usr/bin/env python3
"""Lays out Selva del Jaguar ("Jaguar Jungle"), a motocross lap through a
rainforest and the stone city it has grown over, and writes it into its file
(`assets/circuits/selva_jaguar.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it (`HILLS`). What is worked out from
that, and how: see `motocross_layout.py`.

Usage: python3 tools/jaguar_jungle_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import Design, L, R, S, brow, main, row, table

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The ball court, between its sloping walls, over the finish table.
    S(218, table(80, 1.7, 14, 24, 34), name="ball court"),
    R(42, 120),
    # 2. The white causeway, over its stone humps, into the trees.
    S(224, row(16, 0.4, 5.5, 5.5, 6, 11), table(116, 2.2, 15, 30, 34), name="causeway"),
    L(34, 125),
    # 4. The roots.
    S(150, table(14, 1.6, 13, 20, 26), row(88, 0.35, 5.0, 5.0, 4, 10), name="roots"),
    R(30, 120),
    # 6. The great pyramid: up its terraces, and off its top over the well.
    S(None, table(16, 1.4, 14, 16, 24), brow(82, 10.0, 80, 26, 6.0), name="great pyramid"),
    R(48, 85),
    # 8. Along the river.
    S(142, row(16, 0.42, 6.0, 6.0, 8, 12), name="river"),
    L(32, 75),
    # 10. The twin temples: from the one to the other.
    S(198, row(20, 1.8, 14, 24, 2, 56, 12.0), table(140, 1.0, 12, 16, 24), name="twin temples"),
    R(40, 135),
    S(126, table(34, 1.4, 13, 20, 26), name="market"),
    L(60, 40),
    # 14. Down the farmers' terraces.
    S(240, table(20, 1.8, 14, 26, 32), table(128, 1.8, 14, 26, 32), name="terraces"),
    R(32, 115),
    # 16. The swamp, flat out from hump to hump.
    S(None, table(22, 1.6, 13, 22, 28), row(116, 0.4, 6.0, 6.0, 7, 12), name="swamp"),
    L(70, 70),
    S(124, table(20, 1.5, 13, 22, 28), name="palace"),
    R(30, 95),
    S(120, row(30, 0.4, 6.0, 6.0, 2, 13), name="grid"),
]
# The heights under it (m), as (piece, share of it, height).
HILLS = [
    (0, 0.0, 8.0), (0, 0.9, 8.0), (2, 0.1, 9.0), (2, 0.9, 11.0), (4, 0.5, 13.0), (5, 0.5, 14.0),
    (6, 0.05, 15.0), (6, 0.32, 19.5), (7, 0.5, 11.5), (8, 0.25, 4.5), (8, 0.9, 3.4), (9, 0.5, 6.0),
    (10, 0.1, 9.0), (10, 0.9, 13.0), (12, 0.5, 18.0), (13, 1.0, 20.0), (14, 0.5, 14.0), (15, 0.0, 8.5),
    (16, 0.12, 3.2), (16, 0.92, 3.2), (18, 0.5, 7.0), (20, 0.0, 8.0),
]

DESIGN = Design("selva_jaguar.ron", LAP, HILLS, wall=6.2, turns=-1, spacing=30.0, ease=40.0)


if __name__ == "__main__":
    main(DESIGN, __doc__)
