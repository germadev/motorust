#!/usr/bin/env python3
"""Lays out what Bahía Perla's lap does from its 1100 m on, and writes the lap
into its file (`assets/circuits/bahia.ron`).

The first 1100 m are the track as it always was, by its own control points
(`KEPT`) and heights (`KEPT_HILLS`). From there on it is written as a rider
would tell it (`LAP`, `HILLS`): along the cliffs over the bay, onto the walls
of an old city on the sea and round them, down round the fort of its harbour
and back in under them, through its high street, and over the bay to the
finish line. How bends and hills become a file: see `motocross_layout.py`.

Usage: python3 tools/bahia_layout.py [--write] [--plan plan.png]
"""

import math

import numpy as np

import motocross_layout as tool
from motocross_layout import ROAD, Design, L, R, S, engine

# The track as it was, from the finish line to where the old lap turned back
# to it; the new one goes on from the last of these, southwards.
KEPT = [
    (0.0, 0.0), (0.0, -220.0), (10.0, -380.0), (70.0, -450.0), (170.0, -460.0), (240.0, -410.0),
    (255.0, -320.0), (215.0, -240.0), (250.0, -160.0), (320.0, -110.0),
]
FROM = (345.0, -10.0, math.pi)
KEPT_HILLS = [
    (0.0, 0.0), (50.0, 0.6), (120.0, 5.4), (155.0, 7.2), (190.0, 4.2), (250.0, 2.0), (300.0, 2.0),
    (382.0, 2.5), (476.0, 4.0), (578.0, 6.0), (666.0, 8.0), (758.0, 13.0), (848.0, 16.0), (938.0, 18.0),
    (1024.0, 15.0),
]

LAP = [
    # 0. Along the cliffs, winding, through a headland and out over the city.
    S(30),
    L(150, 62),
    S(90, name="cliffs"),
    R(120, 98),
    S(60),
    L(130, 60),
    S(190, name="headland"),
    R(150, 24),
    # 8. Onto the walls, down their east side.
    S(None, name="east wall"),
    R(66, 90),
    S(150, name="sea wall"),
    L(260, 20),
    R(170, 40),
    L(260, 20),
    S(40),
    R(62, 90),
    S(110, name="west wall"),
    # 17. Down round the fort of the harbour, and in under the walls.
    L(66, 270),
    S(None, name="high street"),
    # 19. Out by the north gate, and over the bay.
    L(52, 90),
    S(190, name="north gate"),
    L(110, 62),
    S(330, name="bridge"),
    R(170, 62),
    S(170, name="grid"),
]
# (The way along the walls, pieces 8 to 16, lies some 5 m over the city's
# streets, half as high as the houses by it: with it at the height of their
# roofs all a rider saw of the city was a strip of tiles over the parapet.)
HILLS = [
    (0, 0.5, 11.0), (1, 0.6, 13.0), (3, 0.2, 22.0), (3, 0.9, 32.0), (5, 0.5, 36.5), (6, 0.15, 37.5),
    (6, 0.55, 35.0), (7, 0.05, 28.0), (8, 0.0, 20.5), (8, 0.95, 12.6), (9, 0.6, 9.8), (11, 0.5, 9.6), (14, 0.5, 9.2),
    (16, 0.04, 17.2), (16, 0.4, 17.9), (16, 0.72, 17.2), (17, 0.25, 12.0), (17, 0.8, 6.0), (18, 0.08, 5.0), (18, 0.9, 5.0), (20, 0.5, 5.0),
    (21, 0.5, 8.0), (22, 0.5, 14.0), (23, 0.3, 8.0), (24, 0.2, 2.5),
]

DESIGN = Design("bahia.ron", LAP, HILLS, wall=11.5, bikes=ROAD, spacing=60.0, near=14.0,
                banked=lambda piece, radius: None)


def ends(pieces):
    """As the tool's, from where the kept track ends."""
    at, last = tool_ends(pieces)
    x0, z0, turned = FROM
    cos, sin = math.cos(turned), math.sin(turned)

    def moved(x, z, heading):
        return x0 + x * cos + z * sin, z0 - x * sin + z * cos, heading + turned

    return [moved(*place) for place in at], moved(*last)


tool_ends = tool.ends


def closed(lap):
    """`lap` with its open straights as long as takes it to the finish."""
    pieces = [list(piece) for piece in lap]
    free = [i for i, piece in enumerate(pieces) if piece[0] == "S" and piece[1] is None]

    def end(lengths):
        for i, length in zip(free, lengths):
            pieces[i][1] = length
        return ends(pieces)[1]

    x0, z0, heading = end([0.0, 0.0])
    turns = heading / (2 * math.pi)
    assert abs(turns - round(turns)) < 1e-9, f"it ends turned {turns} times"
    columns = [np.subtract(end(one)[:2], (x0, z0)) for one in ([1.0, 0.0], [0.0, 1.0])]
    lengths = np.linalg.solve(np.array(columns).T, [-x0, -z0])
    print("open straights", lengths)
    assert min(lengths) > 0, f"no straight can be {lengths} m long"
    end(lengths)
    return pieces


def resolve(design):
    pieces = closed(design.lap)
    points = KEPT + tool.control_points(pieces, design.spacing, design.near)
    line = engine.closed_curve(np.array(points), engine.SAMPLE_SPACING)
    step = float(np.linalg.norm(line[1] - line[0]))
    lap = step * len(line)
    at, last = ends(pieces)
    first = 1130.0
    told = first + np.cumsum([0.0] + [tool.length(piece) for piece in pieces])
    starts = []
    for (x, z, _), s in zip(at, told):
        near = s * lap / told[-1]
        far = np.abs(np.arange(len(line)) * step - near)
        starts.append(float(np.argmin(np.hypot(line[:, 0] - x, line[:, 1] - z) + (far > 60.0) * 1e6)) * step)
    starts.append(lap)
    hills = [(starts[i] + share * (starts[i + 1] - starts[i]), height) for i, share, height in design.hills]
    return dict(design=design, pieces=pieces, points=points, line=line, step=step, lap=lap,
                elevation=KEPT_HILLS + hills, jumps=[], banking=[], starts=starts)


tool.ends, tool.resolve = ends, resolve

if __name__ == "__main__":
    tool.main(DESIGN, __doc__)
