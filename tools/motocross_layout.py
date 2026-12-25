"""Lays out circuits with jumps: what `valle_mx_layout.py`,
`gran_muralla_layout.py`, `arenas_giza_layout.py` and
`frozen_canyon_layout.py` share.

A lap is written as a rider would tell it (a `Design`'s `lap`): straights
and bends one after the other, with the jumps on the straights where they
stand (metres into each), and the hills under it. From that it works out:

- the control points, on the bends every 18 degrees or so, and the lap that
  closes (two of its straights are as long as it takes: `S(None)`);
- the jumps, the banked spans and the heights, in metres along the lap;
- how fast a good rider goes round it, roughly, and where each jump lands
  at that speed, to fit the landings to them.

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
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent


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

# In the air over jumps, as the engine has it (its src/bike/mod.rs).
RISE, FALL = 1.5 * 9.81, 2.2 * 9.81
RAMP_CURVE = 1.35


@dataclass
class Bikes:
    """What a circuit is ridden on, as the engine has them."""

    top: float
    accel: float
    brake: float
    grip: float


MOTOCROSS = Bikes(top=50.0, accel=19.0, brake=26.0, grip=27.0)
ROAD = Bikes(top=80.0, accel=14.5, brake=28.0, grip=65.0)
HOVER = Bikes(top=150.0, accel=40.0, brake=54.0, grip=150.0**2 / 170.0)


@dataclass
class Design:
    """A circuit's lap, and the file it is written into."""

    # Its file, in `assets/circuits/`.
    name: str
    # Its pieces (`S`, `L`, `R`), from the finish line.
    lap: list
    # The hills under it: heights (m) at places, as (piece, share of it,
    # height).
    hills: list
    # How far the walls stand from the middle of the track (m).
    wall: float = 6.2
    # A bend's bank (rad) and grip, and a sweeper's (60 m round or more).
    berm: tuple = (0.32, 1.2)
    sweeper: tuple = (0.17, 1.12)
    bikes: Bikes = field(default_factory=lambda: MOTOCROSS)
    # How many times it turns round, to the left: nought if it crosses
    # itself once.
    turns: int = 1
    # How far apart its control points are on the straights (m).
    spacing: float = 45.0
    # How far from a bend's ends the straights at them have a point more
    # (m), so that the curve through them does not swing wide into the bend
    # and turn tighter than it for a moment; nought for none.
    near: float = 0.0
    # Over how many metres one grade eases into the next, written close
    # together (m); nought to write the hills as they are.
    ease: float = 0.0
    # Pieces, the first and the last of them, whose grades ease over other
    # metres than those: ((first, last), metres), or nothing.
    eased: tuple = ()
    # What it writes for each bend's banked span, given its piece and its
    # number, instead of a berm; nothing for one to leave as any bend is.
    banked: object = None

    @property
    def file(self):
        return HERE.parent / "assets/circuits" / self.name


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


def brow(into, height, up, down, ledge):
    """A long way up to a lip and a way down ever steeper, that ends in the
    air, `ledge` metres over the ground."""
    return dict(table(into, height, up, 0.0, down), ledge=ledge)


def row(into, height, up, down, count, every, top=0.0):
    """Several alike, one after the other: a double, a triple, rollers; or
    tables, with a flat `top`."""
    return dict(into=into, height=height, up=up, top=top, down=down, count=count, every=every)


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


def closed(lap, turns=1):
    """`lap` with its open straights as long as it takes to close it."""
    pieces = [list(piece) for piece in lap]
    free = [i for i, piece in enumerate(pieces) if piece[0] == "S" and piece[1] is None]
    assert len(free) == 2, "two straights close the lap"

    def end(lengths):
        for i, length in zip(free, lengths):
            pieces[i][1] = length
        return ends(pieces)[1]

    x0, z0, heading = end([0.0, 0.0])
    turned = heading / (2 * math.pi)
    assert abs(turned - round(turned)) < 1e-9 and round(turned) == turns, f"it turns {turned} times"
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


def control_points(pieces, spacing, near=0.0):
    points = []
    at, _ = ends(pieces)
    for piece, (x, z, heading) in zip(pieces, at):
        if piece[0] == "S":
            n = max(1, round(piece[1] / spacing))
            alongs = [piece[1] * k / n for k in range(n)]
            if near and piece[1] > 4 * near:
                inner = [along for along in alongs[1:] if 2 * near < along < piece[1] - 2 * near]
                alongs = [0.0, near, *inner, piece[1] - near]
            for along in alongs:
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


def resolve(design):
    pieces = closed(design.lap, design.turns)
    points = control_points(pieces, design.spacing, design.near)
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
    elevation = [(where(i, share), height) for i, share, height in design.hills]
    if design.ease:
        others = [(starts[first], starts[last + 1], ease) for (first, last), ease in design.eased]
        elevation = eased(elevation, lap, design.ease, others)
    jumps, banking = [], []
    for i, piece in enumerate(pieces):
        if piece[0] == "S":
            for jump in piece[2]:
                jumps.append({**jump, "along": starts[i] + jump["into"]})
        else:
            banking.append((where(i, 0.0) - 10.0, where(i, 1.0) + 10.0, i))
    # Two bends that meet share where they meet.
    for k in range(len(banking) - 1):
        a, b = banking[k], banking[k + 1]
        if a[1] > b[0]:
            meet = (a[1] + b[0]) / 2
            banking[k], banking[k + 1] = (a[0], meet, a[2]), (meet, b[1], b[2])
    return dict(design=design, pieces=pieces, points=points, line=line, step=step, lap=lap,
                elevation=elevation, jumps=jumps, banking=banking, starts=starts)


def eased(hills, lap, ease, others=()):
    """The heights straight from each to the next, their grades eased one
    into the next over `ease` metres: closely laid. From one place to
    another, over as many as each of the `others` says."""
    step = lap / round(lap / 2.0)
    s = np.arange(round(lap / step)) * step
    along, heights = zip(*sorted(hills))
    along = np.array([along[-1] - lap, *along, along[0] + lap])
    heights = np.array([heights[-1], *heights, heights[0]])
    straight = np.interp(s, along, heights)

    def smooth(line, metres):
        wide = int(metres / 2 / step) // 2 * 2 + 1
        # Twice over half of it: the grade itself changes smoothly.
        for _ in range(2):
            line = np.convolve(np.concatenate([line[-wide:], line, line[:wide]]),
                               np.ones(wide) / wide, "same")[wide:-wide]
        return line

    line = smooth(straight, ease)
    for begin, end, metres in others:
        share = np.clip(np.minimum(s - begin, end - s) / metres, 0.0, 1.0)
        share = share * share * (3.0 - 2.0 * share)
        line = line + (smooth(straight, metres) - line) * share
    every = max(1, round(25.0 / step))
    kept = range(0, len(s) - every // 2, every)
    return [(float(s[i]), float(line[i])) for i in kept]


def jump_height(jump, s):
    out = np.zeros_like(s)
    for k in range(jump["count"]):
        into = s - jump["along"] - k * jump["every"]
        up = np.clip(into / jump["up"], 0, 1)
        down = np.clip((jump["up"] + jump["top"] + jump["down"] - into) / jump["down"], 0, 1)
        over = jump["height"] * np.minimum(up, down) ** RAMP_CURVE
        if ledge := jump.get("ledge"):
            fallen = (jump["height"] - ledge) * (1 - down) ** RAMP_CURVE
            over = np.where(down < 1, (jump["height"] - fallen) * (down > 0), over)
        out = np.maximum(out, over)
    return out


def ride(t):
    """How fast a good rider goes at each point, roughly: as the bends
    allow, on the brakes in time for them, the engine pulling out of them."""
    line, step, bikes = t["line"], t["step"], t["design"].bikes
    n = len(line)
    ahead, behind = np.roll(line, -4, 0) - line, line - np.roll(line, 4, 0)
    turn = np.arctan2(ahead[:, 0] * behind[:, 1] - ahead[:, 1] * behind[:, 0],
                      (ahead * behind).sum(1))
    curvature = np.abs(turn) / (4 * step)
    speed = np.minimum(bikes.top * 0.95, np.sqrt(bikes.grip * 0.95 * 1.12 / np.maximum(curvature, 1e-5)))
    for _ in range(2):
        for i in range(2 * n, 0, -1):
            j, k = (i - 1) % n, i % n
            speed[j] = min(speed[j], math.sqrt(speed[k] ** 2 + 2 * 0.6 * bikes.brake * step))
        for i in range(2 * n):
            j, k = i % n, (i + 1) % n
            pull = bikes.accel * (1 - (speed[j] / bikes.top) ** 2)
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
    wall, TOP = t["design"].wall, t["design"].bikes.top
    speed, curvature = ride(t)
    lap, step = t["lap"], t["step"]
    seconds = float((step / speed).sum())
    print(f"lap {lap:.1f} m, some {seconds:.1f} s, mean {lap / seconds:.1f} m/s "
          f"({100 * lap / seconds / TOP:.0f} % of top), slowest {speed.min():.1f}, "
          f"over 3/4 of top {100 * float((step / speed)[speed > 0.75 * TOP].sum()) / seconds:.0f} %")
    ways = np.diff(np.vstack([t["line"], t["line"][:1]]), axis=0)
    turns = np.diff(np.unwrap(np.arctan2(ways[:, 0], ways[:, 1])))
    print(f"tightest bend {1 / curvature.max():.1f} m, {step / np.abs(turns).max():.1f} m for a moment "
          f"(limit {2.5 * wall:.1f})")
    heights = np.array([engine.profile_height(t["elevation"], lap, i * step) for i in range(len(speed))])
    print(f"steepest grade {100 * np.abs(np.diff(heights, append=heights[0])).max() / step:.1f} % (limit 20)")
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
    clearance = 2 * wall + 10
    line, n = t["line"], len(t["line"])
    near = int(8 * wall / 2)
    worst = min(((float(np.hypot(*(line[i] - line[j]))), i * step, j * step)
                 for i in range(0, n, 3) for j in range(i + near, min(n, i + n - near), 3)))
    print(f"closest stretches {worst[0]:.1f} m (limit {clearance:.1f}) at {worst[1]:.0f} and {worst[2]:.0f} m")
    low, high = line.min(0), line.max(0)
    print(f"from ({low[0]:.0f}, {low[1]:.0f}) to ({high[0]:.0f}, {high[1]:.0f})")


def lists(t):
    design = t["design"]
    pad = " " * 12
    points = "".join(f"{pad}({x:.1f}, {z:.1f}),\n" for x, z in t["points"])
    elevation = "".join(f"{pad}({s:.1f}, {h:.2f}),\n" for s, h in t["elevation"])
    jumps = ""
    for j in t["jumps"]:
        many = f", count: {j['count']}, every: {j['every']:.1f}" if j["count"] > 1 else ""
        flat = f", top: {j['top']:.1f}" if j["top"] else ""
        many += f", ledge: {j['ledge']:.1f}" if j.get("ledge") else ""
        jumps += (f"{pad}(along: {j['along']:.1f}, height: {j['height']:.2f}, up: {j['up']:.1f}"
                  f"{flat}, down: {j['down']:.1f}{many}),\n")
    banking = ""
    for a, b, piece in t["banking"]:
        radius = t["pieces"][piece][1]
        if design.banked:
            said = design.banked(piece, radius)
            if said is None:
                continue
            banking += f"{pad}(from: {a % t['lap']:.1f}, to: {b % t['lap']:.1f}, {said}),\n"
            continue
        # A berm for each bend, as steep as its share of the road's curve
        # makes it (the engine banks 7 rad per 1/m of it), never held at the
        # most it may be: held, it would come to it with a bump.
        bank, grip = design.berm if radius < 60 else design.sweeper
        banking += (f"{pad}(from: {a % t['lap']:.1f}, to: {b % t['lap']:.1f}, "
                    f"factor: {bank * radius / 7.0:.2f}, grip: {grip}, steep: 2.4),\n")
    return dict(control_points=points, elevation=elevation, jumps=jumps, banking=banking)


def write(t):
    file = t["design"].file
    text = file.read_text(encoding="utf-8")
    for name, items in lists(t).items():
        # (Most circuits have no jumps built.)
        if not items and f"\n        {name}: [" not in text:
            continue
        text, found = re.subn(rf"(\n        {name}: \[\n).*?(\n?        \],)",
                              lambda m: m.group(1) + items + "        ],", text, count=1, flags=re.S)
        assert found == 1, f"{name} is not in {file}"
    file.write_text(text, encoding="utf-8")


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


def main(design, said):
    asked = argparse.ArgumentParser(description=said, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("--write", action="store_true")
    asked.add_argument("--plan")
    asked = asked.parse_args()
    t = resolve(design)
    report(t)
    if asked.plan:
        plot(t, asked.plan)
    if asked.write:
        write(t)
