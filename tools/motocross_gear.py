#!/usr/bin/env python3
"""Takes a motocross bike's running gear apart, for its suspension to work.

Meshy makes a bike's wheels badly: knobs, spokes and shards of its discs
come loose, and end in the chassis or the steering, where they do not turn;
the chain and the calipers come in bits, if at all. And the swingarm comes
in the chassis and the fork's legs in the steering, so that neither can be
seen to work: a motocross bike's suspension has 30 cm of travel.

So, of a bike as `import_models.py` leaves it (`chassis`, `steering`,
`front_wheel`, `rear_wheel`, `exhaust`), this makes:

- `chassis` and `steering`, with nothing of the wheels left in them;
- `swingarm`: the arm alone, behind its pivot;
- `fork_legs`: the fork's lower legs, their guards on them, up to where its
  outer tubes begin (the golden ones);
- no wheels, chain, discs nor calipers: the game makes them
  (`motorust-engine/src/bike/model/running_gear.rs`), the same for all;

and measures what the game needs to move them and to make the rest
(`running_gear` in `model.ron`): the swingarm's pivot, the fork's rake and
where its tubes are.

`import_models.py --motocross` does it as it imports a bike. On one already
imported: python3 tools/motocross_gear.py FOLDER...
Needs numpy and Pillow.
"""

import re
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

MODELS = Path(__file__).resolve().parent.parent / "assets" / "models"

# Whatever reaches out no further than this from an axle, in wheel radii, is
# the wheel's (its knobs stand out of it a little).
WHEEL_REACH = 1.08
# And does reach this far out: knobs, spokes and shards of the rim, not what
# is bolted on by the axle.
WHEEL_RIM = 0.52
# The swingarm: how far ahead of the rear axle it turns (m), as long as a
# 450's; how far from its line it reaches, up or down, and past the axle.
ARM_LENGTH = 0.57
ARM_HALF_HEIGHT = 0.07
ARM_PAST_AXLE = 0.075
# By the axle it is out here, to either side (m): further in, the discs.
ARM_END = (0.17, 0.085)
# What is all under this, behind the pivot and this near the middle (m), is
# the chain's: over it hang the mudflap and the shock.
GEAR_TOP = 0.585
GEAR_HALF_WIDTH = 0.19
# The fork: how far from the middle its legs are (m), and from its line (the
# wheel's spokes are all nearer the middle than its guards reach).
LEG_X = (0.03, 0.19)
SPOKES_X = 0.055
LEG_OFF = 0.11
# The first guess at its rake (degrees).
RAKE = 26.0
# This near the middle (m) what is in the rear tyre is pushed out of it.
TYRE_X = 0.07


def read_mesh_pack(path):
    """The parts of a `.bin` with no skeleton, as `write_mesh_pack` takes them."""
    data = Path(path).read_bytes()
    assert data[:8] == b"MRMESH01", f"{path}: not a pack of meshes"
    at = 8
    (count,) = struct.unpack_from("<I", data, at)
    at += 4
    parts = []
    for _ in range(count):
        (length,) = struct.unpack_from("<I", data, at)
        name = data[at + 4 : at + 4 + length].decode()
        at += 4 + length
        vertices, indices, flags = struct.unpack_from("<III", data, at)
        assert flags == 0, f"{path}: {name} has bones"
        at += 12
        part = {"name": name}
        for key, size in (("pos", 3), ("nor", 3), ("uv", 2)):
            part[key] = np.frombuffer(data, "<f4", vertices * size, at).reshape(-1, size).astype(np.float64)
            at += vertices * size * 4
        part["idx"] = np.frombuffer(data, "<u4", indices, at).reshape(-1, 3).astype(np.int64)
        at += indices * 4
        parts.append(part)
    return parts


def pieces_of(pos, idx):
    """Which loose piece each triangle is of: those that share a point."""
    _, weld = np.unique(np.round(pos, 5), axis=0, return_inverse=True)
    corners = weld.ravel()[idx]
    label = np.arange(corners.max() + 1)
    while True:
        lowest = label[corners].min(1)
        new = label.copy()
        for k in range(3):
            np.minimum.at(new, corners[:, k], lowest)
        new = new[new]
        if (new == label).all():
            return label[corners[:, 0]]
        label = new


def soup(part):
    """Its triangles, each with its own corners: (n, 3, 8), position, normal
    and texture coordinates."""
    corners = np.concatenate([part["pos"], part["nor"], part["uv"]], axis=1)
    return corners[part["idx"]]


def packed(name, triangles):
    """The part `name` of a soup of `triangles`, its corners shared again."""
    corners, idx = np.unique(np.round(triangles.reshape(-1, 8), 6), axis=0, return_inverse=True)
    return {
        "name": name,
        "pos": corners[:, :3],
        "nor": corners[:, 3:6],
        "uv": corners[:, 6:],
        "idx": idx.reshape(-1, 3),
    }


def out_of_the_tyre(triangles, axle, radius):
    """A soup of `triangles`, its corners in the tyre round `axle` pushed out
    to its surface: Meshy had the Falcon's shock linkage 2 cm into it."""
    out = triangles.copy()
    off = out[:, :, 1:3] - axle[1:]
    reach = np.linalg.norm(off, axis=2)
    inside = (reach < radius) & (reach > WHEEL_RIM * radius) & (np.abs(out[:, :, 0]) < TYRE_X)
    out[:, :, 1:3][inside] = axle[1:] + off[inside] * (radius / reach[inside])[:, None]
    return out


def cut(triangles, height):
    """Cuts `triangles` where `height` (of positions) is 0: those below, those
    above."""
    below, above = [], []
    for triangle, h in zip(triangles, height(triangles[:, :, :3])):
        h = np.where(np.abs(h) < 1e-4, 0.0, h)
        if (h <= 0).all():
            below.append(triangle)
        elif (h >= 0).all():
            above.append(triangle)
        else:
            for side, keep in ((below, h <= 0), (above, h >= 0)):
                polygon = []
                for k in range(3):
                    n = (k + 1) % 3
                    if keep[k]:
                        polygon.append(triangle[k])
                    if h[k] * h[n] < 0:
                        t = h[k] / (h[k] - h[n])
                        polygon.append(triangle[k] + t * (triangle[n] - triangle[k]))
                for k in range(1, len(polygon) - 1):
                    side.append(np.stack([polygon[0], polygon[k], polygon[k + 1]]))
    empty = np.zeros((0, 3, 8))
    return np.array(below) if below else empty, np.array(above) if above else empty


def colours(triangles, texture):
    """What each triangle is painted, in its middle (0 to 255)."""
    high, wide, _ = texture.shape
    uv = triangles[:, :, 6:].mean(1)
    return texture[
        np.clip((uv[:, 1] * high).astype(int), 0, high - 1), np.clip((uv[:, 0] * wide).astype(int), 0, wide - 1)
    ].astype(float)


def plastics_of(chassis, texture):
    """The colour its plastics are painted: the most of its bright ones."""
    high = chassis[chassis[:, :, 1].min(1) > 0.75]
    painted = colours(high, texture)
    area = np.linalg.norm(np.cross(high[:, 1, :3] - high[:, 0, :3], high[:, 2, :3] - high[:, 0, :3]), axis=1)
    bright = painted.max(1) - painted.min(1) > 120
    shades, which = np.unique(painted[bright] // 32, axis=0, return_inverse=True)
    most = np.argmax(np.bincount(which.ravel(), weights=area[bright], minlength=len(shades)))
    return np.median(painted[bright][which.ravel() == most], axis=0)


def golden(triangles, texture):
    """Which ones are painted gold, as the fork's outer tubes are."""
    red, green, blue = colours(triangles, texture).T
    return (red > 140) & (red > 1.6 * blue) & (green > 0.55 * red)


def fork_of(triangles, texture, axle):
    """The fork's outer tubes, the golden ones: their direction (y, z), how
    far up along it from the axle they begin, how far behind the axle and to
    each side their middle is."""
    x = np.abs(triangles[:, :, 0])
    tubes = triangles[
        golden(triangles, texture)
        & (x.min(1) > LEG_X[0])
        & (x.max(1) < LEG_X[1])
        & (triangles[:, :, 2].max(1) < -0.15)
        & (triangles[:, :, 1].min(1) > 0.45)
    ]
    direction = np.array([np.cos(np.radians(RAKE)), np.sin(np.radians(RAKE))])
    behind = 0.0
    for turn in range(6):
        from_axle = tubes[:, :, 1:3] - axle[1:]
        off = from_axle @ np.array([-direction[1], direction[0]]) - behind
        near = tubes[np.abs(off).max(1) < (0.075 if turn < 2 else 0.05)]
        area = np.linalg.norm(np.cross(near[:, 1, :3] - near[:, 0, :3], near[:, 2, :3] - near[:, 0, :3]), axis=1)
        weight = np.repeat(area, 3)[:, None]
        points = near[:, :, :3].reshape(-1, 3)
        middle = (points * weight).sum(0) / weight.sum()
        spread = points[:, 1:] - middle[1:]
        direction = np.linalg.eigh((spread * weight).T @ spread)[1][:, -1]
        direction = direction if direction[0] > 0 else -direction
        across = np.array([-direction[1], direction[0]])
        behind = (middle[1:] - axle[1:]) @ across
    along = (points[:, 1:] - axle[1:]) @ direction
    side = (np.abs(points[:, 0]) * weight[:, 0]).sum() / weight.sum()
    return direction, along.min(), behind, side


def take_apart(parts, measures, texture):
    """`parts` with its running gear apart, and its measures for the game."""
    named = {part["name"]: part for part in parts}
    front, rear = np.asarray(measures["front_axle"]), np.asarray(measures["rear_axle"])
    front_radius, rear_radius = measures["front_radius"], measures["rear_radius"]
    everything = np.concatenate([soup(named["steering"]), soup(named["chassis"])])
    direction, tubes_from, behind, side = fork_of(everything, texture, front)
    across = np.array([-direction[1], direction[0]])

    def from_axle(points, axle):
        return np.hypot(points[..., 1] - axle[1], points[..., 2] - axle[2])

    def along_fork(points):
        return (points[..., 1:3] - front[1:]) @ direction

    def off_fork(points):
        return (points[..., 1:3] - front[1:]) @ across - behind

    def of_a_wheel(points):
        """Loose bits of the wheels: within one, reaching out to its rim."""
        for axle, radius in ((front, front_radius), (rear, rear_radius)):
            reach = from_axle(points, axle)
            if reach.max() < WHEEL_REACH * radius and reach.max() > WHEEL_RIM * radius:
                return True
        return False

    def of_the_fork(points):
        """The legs, their guards, the tubes and the hoses down them: long,
        along the fork, to one side."""
        along = along_fork(points)
        return (
            along.max() - along.min() > 0.2
            and np.abs(off_fork(points)).max() < LEG_OFF
            and np.abs(points[:, 0]).max() > SPOKES_X
            and points[:, 2].max() < -0.1
        )

    pivot_z = rear[2] - ARM_LENGTH
    kept, tops, arm, dropped = [], [], [], []
    for name in ("steering", "chassis"):
        part = named[name]
        triangles, piece = soup(part), pieces_of(part["pos"], part["idx"])
        for p in np.unique(piece):
            t = triangles[piece == p]
            points = t[:, :, :3].reshape(-1, 3)
            low, high = points.min(0), points.max(0)
            if of_the_fork(points):
                tops.append(t)
            elif of_a_wheel(points):
                dropped.append(t)
            elif from_axle(points, front).max() < WHEEL_RIM * front_radius:
                # Calipers, discs and hubs: the game makes its own.
                dropped.append(t)
            elif name == "steering":
                tops.append(t)
            elif (
                from_axle(points, rear).min() < 0.06
                and high[2] - low[2] > 0.4
                and np.abs(points[:, 0]).max() > 0.09
                and low[2] < pivot_z + 0.1
            ):
                arm.append(t)
            elif (
                high[1] < (GEAR_TOP + 0.05 if high[2] > rear[2] - ARM_END[0] else GEAR_TOP)
                and np.abs(points[:, 0]).max() < GEAR_HALF_WIDTH
                and high[2] > pivot_z + 0.12
            ):
                # The chain, its guides and the caliper, but what is ahead of
                # the pivot, in the engine.
                ahead, gear = cut(t, lambda q: q[..., 2] - (pivot_z + 0.02))
                kept.append(ahead)
                dropped.append(gear)
            else:
                kept.append(t)

    # The fork, cut where its tubes begin.
    lower, upper = cut(np.concatenate(tops), lambda q: along_fork(q) - tubes_from)
    # What is low but not of the legs (the plate's or the fender's, hung
    # ahead of the wheel) stays with the steering.
    of_leg = (np.abs(off_fork(lower[:, :, :3])).max(1) < LEG_OFF) & (np.abs(lower[:, :, 0]).min(1) > 0.02)
    legs, upper = lower[of_leg], np.concatenate([upper, lower[~of_leg]])

    # The arm: its line, from the axle to where it turns.
    arm = np.concatenate(arm)
    points = arm[:, :, :3].reshape(-1, 3)
    near = points[(np.abs(points[:, 2] - pivot_z) < 0.06) & (points[:, 1] < GEAR_TOP) & (np.abs(points[:, 0]) > 0.05)]
    at_pivot = near if len(near) > 3 else points[np.argsort(np.abs(points[:, 2] - pivot_z))[:12]]
    pivot = np.array([0.0, (at_pivot[:, 1].min() + at_pivot[:, 1].max()) / 2, pivot_z])
    line = pivot[1:] - rear[1:]
    line /= np.linalg.norm(line)

    def in_arm(q):
        off = (q[..., 1:3] - rear[1:]) @ np.array([-line[1], line[0]])
        past = (q[..., 1:3] - rear[1:]) @ line
        return (np.abs(off) < ARM_HALF_HEIGHT) & (past > -ARM_PAST_AXLE)

    ahead, behind_pivot = cut(arm, lambda q: q[..., 2] - pivot_z)
    is_arm = in_arm(behind_pivot[:, :, :3]).all(1)
    at_axle = behind_pivot[:, :, 2].mean(1) > rear[2] - ARM_END[0]
    is_arm &= ~at_axle | (np.abs(behind_pivot[:, :, 0]).mean(1) > ARM_END[1])
    # Over the arm (a shock's linkage): the chassis's. The rest, shards.
    over = behind_pivot[:, :, 1].min(1) > pivot[1] + ARM_HALF_HEIGHT
    kept += [ahead, behind_pivot[~is_arm & over]]
    dropped.append(behind_pivot[~is_arm & ~over])

    chassis = out_of_the_tyre(np.concatenate(kept), rear, rear_radius)
    new = [
        packed("chassis", chassis),
        packed("steering", upper),
        packed("swingarm", behind_pivot[is_arm]),
        packed("fork_legs", legs),
    ] + [part for part in parts if part["name"] == "exhaust"]
    triangles = soup(named["front_wheel"])
    reach = from_axle(triangles[:, :, :3], front) / front_radius
    rim = triangles[(reach.min(1) > 0.64) & (reach.max(1) < 0.77)]
    gear = {
        "pivot": pivot,
        "rake": float(np.degrees(np.arctan2(direction[1], direction[0]))),
        "x": side,
        "behind": behind,
        "from": tubes_from,
        "rim": np.maximum(np.median(colours(rim, texture), axis=0) / 255, 0.03) if len(rim) else np.full(3, 0.05),
        "hub": 0.8 * plastics_of(chassis, texture) / 255,
    }
    return new, gear, np.concatenate(dropped)


def measures_of(folder):
    """The measures in `model.ron` this needs."""
    text = (folder / "model.ron").read_text()
    measures = {
        name: [float(v) for v in values.split(",")]
        for name, values in re.findall(r"(\w+_axle): \(([^)]*)\)", text)
    }
    measures.update({name: float(v) for name, v in re.findall(r"(\w+_radius): ([\d.]+)", text)})
    return measures


def described(gear):
    """What `model.ron` says of it."""

    def tuple_of(values, digits):
        return "(" + ", ".join(str(round(float(v), digits)) for v in values) + ")"

    return [
        "    running_gear: Some((",
        f"        pivot: {tuple_of(gear['pivot'], 4)},",
        f"        rake: {gear['rake']:.1f},",
        f"        tubes: (x: {gear['x']:.3f}, behind: {gear['behind']:.3f}, from: {gear['from']:.3f}),",
        f"        rim: {tuple_of(gear['rim'], 2)},",
        f"        hub: {tuple_of(gear['hub'], 2)},",
        "    )),",
    ]


if __name__ == "__main__":
    from import_models import write_mesh_pack

    for name in sys.argv[1:]:
        folder = MODELS / name
        parts = read_mesh_pack(folder / "bike.bin")
        if any(part["name"] == "swingarm" for part in parts):
            print(f"{name}: already apart")
            continue
        texture = np.asarray(Image.open(folder / "base_color.jpg").convert("RGB"))
        new, gear, dropped = take_apart(parts, measures_of(folder), texture)
        print(name, {part["name"]: len(part["idx"]) for part in new}, f"and {len(dropped)} triangles dropped")
        write_mesh_pack(folder / "bike.bin", new)
        lines = (folder / "model.ron").read_text().rstrip().split("\n")
        assert lines[-1] == ")", f"{name}: model.ron ends in {lines[-1]!r}"
        lines[-1:] = described(gear) + [")"]
        (folder / "model.ron").write_text("\n".join(lines) + "\n")
        print("\n".join(described(gear)))
