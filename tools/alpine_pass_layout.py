#!/usr/bin/env python3
"""Lays out Puerto Alpino ("Alpine Pass"), the road circuit over a mountain
pass, and writes it into its file (`assets/circuits/puerto_alpino.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, and the hills under it (`HILLS`). What is worked
out from that, and how: see `motocross_layout.py`.

Its jumps are no ramps, but brows of the road: where it lies level for a
moment on the way down, and then drops away again.

Usage: python3 tools/alpine_pass_layout.py [--write] [--plan plan.png]
"""

from motocross_layout import ROAD, Design, L, R, S, main

# The lap, from the finish line. `None`: as long as it takes to close it.
LAP = [
    # 0. The village street, and left and right round its church.
    S(330, name="village"),
    L(110, 34),
    S(30),
    R(110, 34),
    # 4. Over the stream and across the meadows, to the foot of the pass.
    S(110, name="stream"),
    R(70, 95),
    # 6. Up it: three hairpins, wide and banked.
    S(200, name="first leg"),
    L(42, 170),
    S(210, name="second leg"),
    R(42, 170),
    S(210, name="third leg"),
    L(46, 150),
    S(140, name="fourth leg"),
    R(90, 130),
    # 14. The viaduct, in a long bend over the gorge.
    S(40),
    L(210, 58),
    # 16. The top: by the lake, and through the gallery in the rock.
    S(50),
    R(120, 88),
    S(170, name="lake"),
    R(95, 84),
    S(210, name="gallery"),
    # 21. And down, flat out, from meadow to meadow: off the first brow,
    # and off the second to land already turning.
    L(260, 42),
    S(160, name="first brow"),
    R(190, 70),
    S(None, name="second brow"),
    L(1300, 8),
    L(210, 54),
    R(190, 74),
    S(230, name="third brow"),
    # 29. Through the wood and back into the village.
    R(160, 45),
    S(None, name="wood"),
    R(95, 86),
    S(140, name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    # The village and the stream, and up by the hairpins, level round each.
    (0, 0.0, 6.0), (1, 0.5, 7.0), (4, 0.3, 6.0), (5, 0.6, 11.0),
    (6, 0.15, 15.0), (7, 0.2, 33.0), (7, 0.8, 36.0), (9, 0.2, 57.0), (9, 0.8, 60.0),
    (11, 0.2, 81.0), (11, 0.8, 84.0), (13, 0.3, 102.0),
    # The viaduct, the lake and the gallery.
    (15, 0.0, 115.0), (15, 1.0, 124.0), (17, 0.6, 128.0), (18, 0.8, 128.5), (20, 0.1, 124.0),
    (20, 0.9, 114.0),
    # Down: a little up to each brow, and steep past it.
    (21, 0.75, 103.4), (22, 0.04, 100.2), (22, 0.12, 100.4), (22, 0.35, 102.4), (22, 0.41, 102.4),
    (22, 0.95, 92.2), (23, 0.38, 83.6), (23, 0.75, 79.2),
    (24, 0.02, 77.8), (24, 0.10, 78.0), (24, 0.52, 79.4), (24, 0.64, 79.4), (25, 0.39, 68.9),
    (25, 0.70, 62.6), (25, 0.95, 59.2), (26, 0.90, 46.5), (27, 0.50, 36.5), (27, 0.93, 31.6),
    (28, 0.08, 31.2), (28, 0.16, 31.5), (28, 0.36, 33.9), (28, 0.40, 33.9), (28, 0.90, 20.3),
    (29, 0.40, 14.2), (30, 0.10, 10.5), (30, 0.80, 6.5), (32, 0.3, 6.0),
]

DESIGN = Design("puerto_alpino.ron", LAP, HILLS, wall=9.0, bikes=ROAD, turns=-1,
                spacing=60.0, near=14.0, banked=lambda piece, radius: None)


if __name__ == "__main__":
    main(DESIGN, __doc__)
