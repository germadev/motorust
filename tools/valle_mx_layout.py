#!/usr/bin/env python3
"""Lays out Valle MX, the motocross circuit in the valley, and writes it into
its file (`assets/circuits/valle_mx.ron`).

The lap is written here as a rider would tell it (`LAP`): straights and
bends one after the other, with the jumps on the straights where they stand
(metres into each), and the hills under it. From that it works out:

- the control points, on the bends every 18 degrees or so, and the lap that
  closes (two of its straights are as long as it takes: `CLOSING`);
- the jumps, the banked spans (every bend is a berm) and the heights, in
  metres along the lap;
- how fast a good rider goes round it, roughly, and where each jump lands
  at that speed, to fit the landings to them.

Usage: python3 tools/valle_mx_layout.py [--write] [--plan plan.png]
Needs numpy (and matplotlib for the picture), and the engine's
`tools/circuit_layout.py` (beside the game, see `tools/engine_dir.sh`, or in
`ENGINE_DIR`).
"""

import argparse
import math
import os
import re
import subprocess
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
FILE = HERE.parent / "assets/circuits/valle_mx.ron"


def engine_tools():
    """The engine's tools, wherever the engine is."""
    said = os.environ.get("ENGINE_DIR")
    places = [Path(said)] if said else []
    places.append(HERE.parent.parent / "motorust-engine")
    for place in places:
        if (place / "tools/circuit_layout.py").exists():
            return place / "tools"
    found = subprocess.run([str(HERE / "engine_dir.sh")], capture_output=True, text=True)
    return Path(found.stdout.strip()) / "tools"


sys.path.insert(0, str(engine_tools()))
import circuit_layout as engine  # noqa: E402

# How steep a bend's berm is, and a sweeper's (rad).
BERM, SWEEPER = 0.32, 0.17
# How far the walls (its tape) stand from the middle of the track.
WALL = 6.2
# The motocross bikes, as the engine has them (its src/bike/mod.rs).
TOP, ACCEL, BRAKE = 50.0, 19.0, 26.0
GRIP = 27.0
RISE, FALL = 1.5 * 9.81, 2.2 * 9.81
RAMP_CURVE = 1.35


def S(length, *jumps, name=None):
    """A straight, with its jumps: each as `Jump`, `along` from its start."""
    return ("S", length, jumps, name)


def L(radius, degrees):
    return ("A", radius, math.radians(degrees))


def R(radius, degrees):
    return ("A", radius, -math.radians(degrees))


def table(into, height, up, top, down):
    """A jump with a flat top."""
    return dict(into=into, height=height, up=up, top=top, down=down, count=1, every=0.0)


def row(into, height, up, down, count, every):
    """Several alike, one after the other: a double, a triple, rollers."""
    return dict(into=into, height=height, up=up, top=0.0, down=down, count=count, every=every)


# The lap, from the finish line. `None`: as long as it takes to close it.
#
# Its jumps are shared out as on a real one (the MXGP of Darwin's: 21 and
# nine waves in 1.6 km): two or three things on every straight, a table at
# the finish, and rollers where the bikes come out of a bend.
LAP = [
    # The start straight, wide open over the finish table into the first bend.
    S(235, table(96, 1.8, 13, 22, 24)),
    # The first bend, a big berm all the way round.
    R(40, 180),
    # Out of it over two rollers and down the hill: the big table, over the
    # paddock road.
    S(215, row(14, 0.5, 7, 7, 2, 14), table(72, 2.4, 15, 32, 28)),
    L(46, 90),
    # The double, up onto the east bank, and a table before the brakes.
    S(230, row(18, 1.9, 13, 18, 2, 35), table(128, 1.1, 12, 12, 20)),
    # The horseshoe round the pond, tight one way and then the other.
    L(32, 170),
    R(40, 170),
    # The waves, skimmed from top to top flat out.
    S(165, row(14, 0.42, 6.5, 6.5, 9, 13)),
    L(52, 90),
    # Up to the ridge: a kicker, the step-up and a table.
    S(235, table(6, 0.9, 9, 0, 11), table(50, 2.2, 14, 28, 36),
      table(146, 1.1, 12, 14, 22)),
    L(44, 90),
    # Along the ridge flat out: three in a row, the middle one the longest
    # flight of the lap...
    S(None, table(14, 1.3, 11, 0, 14), table(66, 2.8, 17, 36, 32),
      table(164, 1.4, 12, 18, 32), name="ridge"),
    # ...and the esses down off it, taken without lifting: between one bend
    # and the next, a low table, straight on (nobody turns in the air).
    R(100, 30),
    S(62, table(4, 1.2, 12, 18, 24)),
    L(100, 60),
    S(62, table(4, 1.2, 12, 18, 24)),
    R(100, 30),
    S(20),
    L(42, 90),
    # The way back down the west side: the triple, and more esses, with
    # their tables too.
    S(165, row(20, 1.6, 12, 16, 3, 34)),
    R(105, 28),
    S(58, table(4, 1.0, 12, 16, 22)),
    L(105, 56),
    S(58, table(4, 1.0, 12, 16, 22)),
    R(105, 28),
    S(None, name="west"),
    # The last bend, tight, onto the start straight, over two rollers to the
    # grid.
    L(30, 180),
    S(120, row(8, 0.5, 7, 7, 2, 14), name="grid"),
]
# The hills under it: heights (m) at places, as (piece, share of it, height).
HILLS = [
    (0, 0.0, 0.0), (0, 0.55, 0.0), (1, 0.0, 1.6), (1, 0.5, 5.6), (1, 1.0, 9.5),
    (2, 0.5, 6.4), (3, 0.0, 1.8), (4, 0.0, 0.3), (4, 0.6, 1.0), (4, 1.0, 3.4),
    (5, 0.5, 7.0), (6, 0.2, 9.0), (6, 1.0, 8.0), (7, 0.5, 7.8), (8, 0.0, 8.8),
    (8, 1.0, 13.0), (9, 0.5, 19.5), (10, 0.0, 25.5), (10, 1.0, 28.5), (11, 0.4, 29.5),
    (12, 0.0, 28.5), (13, 0.0, 26.0), (14, 0.0, 22.6), (15, 0.0, 17.6), (16, 0.0, 14.4),
    (17, 0.0, 12.6), (19, 0.0, 10.4), (19, 0.5, 9.2), (20, 0.0, 8.2), (21, 0.0, 6.8),
    (22, 0.0, 5.0), (23, 0.0, 3.0), (24, 0.0, 1.7), (25, 0.0, 0.8), (26, 0.5, 0.2),
    (27, 0.0, 0.0),
]


def ends(pieces):
    """Where each piece begins and which way it heads there (0 to -Z,
    positive to the left), and where the last one ends."""
    x, z, heading, at = 0.0, 0.0, 0.0, []
    for piece in pieces:
        at.append((x, z, heading))
        if piece[0] == "S":
            x -= math.sin(heading) * piece[1]
            z -= math.cos(heading) * piece[1]
        else:
            _, radius, angle = piece
            side = math.copysign(1.0, angle)
            # Its centre, to the side it turns to.
            cx = x - side * radius * math.cos(heading)
            cz = z + side * radius * math.sin(heading)
            heading += angle
            x = cx + side * radius * math.cos(heading)
            z = cz - side * radius * math.sin(heading)
    return at, (x, z, heading)


def closed():
    """`LAP` with its open straights as long as it takes to close it."""
    pieces = [list(piece) for piece in LAP]
    free = [i for i, piece in enumerate(pieces) if piece[0] == "S" and piece[1] is None]
    assert len(free) == 2, "two straights close the lap"

    def end(lengths):
        for i, length in zip(free, lengths):
            pieces[i][1] = length
        return ends(pieces)[1]

    x0, z0, heading = end([0.0, 0.0])
    turned = heading / (2 * math.pi)
    assert abs(turned - round(turned)) < 1e-9 and round(turned) == 1, f"it turns {turned} times"
    columns = []
    for lengths in ([1.0, 0.0], [0.0, 1.0]):
        x, z, _ = end(lengths)
        columns.append((x - x0, z - z0))
    lengths = np.linalg.solve(np.array(columns).T, [-x0, -z0])
    assert min(lengths) > 0, f"no straight can be {lengths} m long"
    end(lengths)
    return pieces


def length(piece):
    return piece[1] if piece[0] == "S" else piece[1] * abs(piece[2])


def control_points(pieces):
    points = []
    at, _ = ends(pieces)
    for piece, (x, z, heading) in zip(pieces, at):
        if piece[0] == "S":
            n = max(1, round(piece[1] / 45.0))
            for k in range(n):
                along = piece[1] * k / n
                points.append((x - math.sin(heading) * along, z - math.cos(heading) * along))
        else:
            _, radius, angle = piece
            side = math.copysign(1.0, angle)
            cx = x - side * radius * math.cos(heading)
            cz = z + side * radius * math.sin(heading)
            n = max(2, round(abs(math.degrees(angle)) / 18.0))
            for k in range(n):
                h = heading + angle * k / n
                points.append((cx + side * radius * math.cos(h), cz - side * radius * math.sin(h)))
    return points


def resolve():
    pieces = closed()
    points = control_points(pieces)
    line = engine.closed_curve(np.array(points), engine.SAMPLE_SPACING)
    step = float(np.linalg.norm(line[1] - line[0]))
    lap = step * len(line)
    # Along the lap as told to along the lap as drawn (the curve is a
    # little shorter): by where each piece begins.
    at, _ = ends(pieces)
    starts = []
    told = np.cumsum([0.0] + [length(piece) for piece in pieces])
    for (x, z, _), s in zip(at, told):
        near = s * lap / told[-1]
        far = np.abs((np.arange(len(line)) * step - near + lap / 2) % lap - lap / 2)
        distance = np.hypot(line[:, 0] - x, line[:, 1] - z) + (far > 60.0) * 1e6
        starts.append(float(np.argmin(distance)) * step)
    starts.append(lap)
    where = lambda i, share: starts[i] + share * (starts[i + 1] - starts[i])
    elevation = [(where(i, share), height) for i, share, height in HILLS]
    jumps, banking = [], []
    for i, piece in enumerate(pieces):
        if piece[0] == "S":
            for jump in piece[2]:
                jumps.append({**jump, "along": starts[i] + jump["into"]})
        else:
            banking.append((where(i, 0.0) - 10.0, where(i, 1.0) + 10.0, piece[1]))
    # Two bends that meet share where they meet.
    for k in range(len(banking) - 1):
        a, b = banking[k], banking[k + 1]
        if a[1] > b[0]:
            meet = (a[1] + b[0]) / 2
            banking[k], banking[k + 1] = (a[0], meet, a[2]), (meet, b[1], b[2])
    return dict(pieces=pieces, points=points, line=line, step=step, lap=lap,
                elevation=elevation, jumps=jumps, banking=banking, starts=starts)


def jump_height(jump, s):
    out = np.zeros_like(s)
    for k in range(jump["count"]):
        into = s - jump["along"] - k * jump["every"]
        up = np.clip(into / jump["up"], 0, 1)
        down = np.clip((jump["up"] + jump["top"] + jump["down"] - into) / jump["down"], 0, 1)
        out = np.maximum(out, jump["height"] * np.minimum(up, down) ** RAMP_CURVE)
    return out


def ride(t):
    """How fast a good rider goes at each point, roughly: as the bends
    allow, on the brakes in time for them, the engine pulling out of them."""
    line, step = t["line"], t["step"]
    n = len(line)
    ahead, behind = np.roll(line, -4, 0) - line, line - np.roll(line, 4, 0)
    turn = np.arctan2(ahead[:, 0] * behind[:, 1] - ahead[:, 1] * behind[:, 0],
                      (ahead * behind).sum(1))
    curvature = np.abs(turn) / (4 * step)
    speed = np.minimum(TOP * 0.95, np.sqrt(GRIP * 0.95 * 1.12 / np.maximum(curvature, 1e-5)))
    for _ in range(2):
        for i in range(2 * n, 0, -1):
            j, k = (i - 1) % n, i % n
            speed[j] = min(speed[j], math.sqrt(speed[k] ** 2 + 2 * 0.6 * BRAKE * step))
        for i in range(2 * n):
            j, k = i % n, (i + 1) % n
            pull = ACCEL * (1 - (speed[j] / TOP) ** 2)
            speed[k] = min(speed[k], math.sqrt(speed[j] ** 2 + 2 * pull * step))
    return speed, curvature


def flights(t, speed):
    """Where each jump sends a rider: from its lip on, at that speed."""
    lap, step = t["lap"], t["step"]
    ground = lambda s: engine.profile_height(t["elevation"], lap, s % lap)
    for jump in t["jumps"]:
        for k in range(jump["count"]):
            begin = jump["along"] + k * jump["every"]
            lip = begin + jump["up"]
            v = float(speed[int(lip / step) % len(speed)])
            rise = RAMP_CURVE * jump["height"] / jump["up"] + (ground(lip) - ground(lip - 4)) / 4
            y, climb, s = ground(lip) + jump["height"], v * rise, lip
            high = y
            while True:
                s += v / 240
                climb -= (RISE if climb > 0 else FALL) / 240
                y += climb / 240
                high = max(high, y)
                road = ground(s) + max(float(jump_height(j, np.array([s]))[0]) for j in t["jumps"])
                if y <= road:
                    break
            yield jump, k, lip, v, s, high - ground(lip) - jump["height"]


def report(t):
    speed, curvature = ride(t)
    lap, step = t["lap"], t["step"]
    seconds = float((step / speed).sum())
    print(f"lap {lap:.1f} m, some {seconds:.1f} s, mean {lap / seconds:.1f} m/s "
          f"({100 * lap / seconds / TOP:.0f} % of top), slowest {speed.min():.1f}, "
          f"over 3/4 of top {100 * float((step / speed)[speed > 0.75 * TOP].sum()) / seconds:.0f} %")
    print(f"tightest bend {1 / curvature.max():.1f} m (limit {2.5 * WALL:.1f})")
    heights = np.array([engine.profile_height(t["elevation"], lap, i * step) for i in range(len(speed))])
    print(f"steepest grade {100 * np.abs(np.diff(heights, append=heights[0])).max() / step:.1f} % (limit 13)")
    crest = -(np.roll(heights, -2) - 2 * heights + np.roll(heights, 2)) / (2 * step) ** 2
    print(f"sharpest crest {1 / max(crest.max(), 1e-6):.0f} m (flown under {TOP ** 2 / RISE:.0f} m flat out)")
    for i, piece in enumerate(t["pieces"]):
        kind = f"straight {piece[1]:.0f} m" if piece[0] == "S" else f"bend {piece[1]:.0f} m round, {math.degrees(piece[2]):+.0f}"
        print(f"  {t['starts'][i]:6.0f}  {kind}")
    for jump, k, lip, v, landed, high in flights(t, speed):
        begin = lip - jump["up"]
        top_end = lip + jump["top"]
        end = top_end + jump["down"]
        on = ("the table" if landed < top_end else "the way down" if landed < end
              else f"{landed - end:.0f} m past it")
        print(f"  jump at {begin:6.0f}: off its lip at {v:.0f} m/s, {landed - lip:.0f} m, "
              f"{high:.1f} m up, lands on {on} (way down {top_end - lip:.0f} to {end - lip:.0f})")
    clearance = 2 * WALL + 10
    line, n = t["line"], len(t["line"])
    near = int(8 * WALL / 2)
    worst = min(((float(np.hypot(*(line[i] - line[j]))), i * step, j * step)
                 for i in range(0, n, 3) for j in range(i + near, min(n, i + n - near), 3)))
    print(f"closest stretches {worst[0]:.1f} m (limit {clearance:.1f}) at {worst[1]:.0f} and {worst[2]:.0f} m")
    low, high = line.min(0), line.max(0)
    print(f"from ({low[0]:.0f}, {low[1]:.0f}) to ({high[0]:.0f}, {high[1]:.0f})")


def lists(t):
    pad = " " * 12
    points = "".join(f"{pad}({x:.1f}, {z:.1f}),\n" for x, z in t["points"])
    elevation = "".join(f"{pad}({s:.1f}, {h:.2f}),\n" for s, h in t["elevation"])
    jumps = ""
    for j in t["jumps"]:
        many = f", count: {j['count']}, every: {j['every']:.1f}" if j["count"] > 1 else ""
        flat = f", top: {j['top']:.1f}" if j["top"] else ""
        jumps += (f"{pad}(along: {j['along']:.1f}, height: {j['height']:.2f}, up: {j['up']:.1f}"
                  f"{flat}, down: {j['down']:.1f}{many}),\n")
    banking = ""
    for a, b, radius in t["banking"]:
        # A berm for each bend, as steep as its share of the road's curve
        # makes it (the engine banks 7 rad per 1/m of it), never held at the
        # most it may be: held, it would come to it with a bump.
        bank, grip = (BERM, 1.2) if radius < 60 else (SWEEPER, 1.12)
        banking += (f"{pad}(from: {a % t['lap']:.1f}, to: {b % t['lap']:.1f}, "
                    f"factor: {bank * radius / 7.0:.2f}, grip: {grip}, steep: 2.4),\n")
    return dict(control_points=points, elevation=elevation, jumps=jumps, banking=banking)


def write(t):
    text = FILE.read_text(encoding="utf-8")
    for name, items in lists(t).items():
        text, found = re.subn(rf"(\n        {name}: \[\n).*?(\n?        \],)",
                              lambda m: m.group(1) + items + "        ],", text, count=1, flags=re.S)
        assert found == 1, f"{name} is not in {FILE}"
    FILE.write_text(text, encoding="utf-8")


def plot(t, out):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    speed, _ = ride(t)
    line = t["line"]
    figure, axes = plt.subplots(figsize=(13, 11))
    shown = axes.scatter(line[:, 0], line[:, 1], c=speed * 3.6, cmap="turbo", s=42)
    for s in range(0, int(t["lap"]), 100):
        x, z = line[int(s / t["step"])]
        axes.annotate(str(s), (x, z), textcoords="offset points", xytext=(9, 6), fontsize=8)
    for jump in t["jumps"]:
        for k in range(jump["count"]):
            begin = jump["along"] + k * jump["every"]
            i, j = (int(s / t["step"]) for s in (begin, begin + jump["up"] + jump["top"] + jump["down"]))
            axes.plot(line[i:j, 0], line[i:j, 1], "k", lw=2)
    axes.set_aspect("equal")
    axes.invert_yaxis()
    figure.colorbar(shown, label="km/h")
    figure.savefig(out, dpi=80, bbox_inches="tight")


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("--write", action="store_true")
    asked.add_argument("--plan")
    asked = asked.parse_args()
    t = resolve()
    report(t)
    if asked.plan:
        plot(t, asked.plan)
    if asked.write:
        write(t)


if __name__ == "__main__":
    main()
