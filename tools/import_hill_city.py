#!/usr/bin/env python3
"""Prepares Siete Colinas' props, made with Meshy, for the game: those of
`docs/seven-hills-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box, its
front to +Z, up along +Y) and writes to `assets/models/hill_city/` what the
game is to load, as `tools/import_caldera.py` does for the Caldera and with
the same code: `props.bin`, every prop as a piece named after it, its lowest
point on the ground, facing +Z; and `color.jpg`, their colour textures
together, 1024 pixels square for those seen closest (`CELLS`) and 512 for the
others.

A building (`BUILDINGS`) stands with the wall of its front at z = 0 and its
sides as far to either side of x = 0, for the game to lay a row of them wall
to wall; its steps, its bay windows and its awnings come out of it.

Meshy smooths the light round every edge, so a square tower looks round: the
edges sharper than `CREASE` are made sharp again (`creased`).

Of each house, and of the shop, a piece for each of its coats of paint
(`COATS`), named after it with a number: the paint of its walls in the
texture is changed for another, its trim and its windows left as they are.
The shop has two good sides, to go at a corner: its own `_mirrored`, for the
other side of a street, shares its texture; and so has the garden house, whose
stairs go up one side.

The cable car came as short as it is tall: it is lengthened between its
wheels and beyond them, and they stay round (`lengthened`). The bridge's
tower came with its legs too close for the road, and brighter than the
bridge: they are moved apart (`PASSAGES`), and it is dyed. The ferries'
terminal came as deep as it is wide, with a small clock tower: it is made
less deep, and its tower bigger (`terminal`). The turntable's edge came
purple in places: it is painted as its paving (`PAVING`). The street lamp's
head and its top globe came loose: they are fastened (`LOOSE`).

The models come in batches: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

Usage: python3 tools/import_hill_city.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_caldera.py
and what it needs beside it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_caldera import dulled  # noqa: E402
from import_props import place  # noqa: E402
from import_trees import read_glb  # noqa: E402
from import_wall import widen_passage  # noqa: E402

OUT = import_toys.MODELS / "hill_city"

# How big each prop is in the game (m), by its height or its length. The
# buildings': how high they are and how wide, wall to wall; and some, as they
# are to be in all three: the pyramid came too slender for its height, the
# glass tower too squat, and the piers' shed too high.
SIZES = {
    "hc_victorian_a": ("building", 15.5, 6.4),
    "hc_victorian_b": ("building", 15.5, 6.0),
    "hc_victorian_c": ("building", 13.2, 5.8),
    "hc_corner_shop": ("building", 14.5, 7.6),
    "hc_garden_house": ("building", 11.0, 8.6),
    "hc_cable_car": ("length", 7.0),
    "hc_start_arch": ("height", 11.2),
    "hc_church": ("height", 42.0),
    "hc_ferry_tower": ("length", 62.0),
    "hc_bridge_tower": ("height", 92.0),
    "hc_pier_shed": ("box", 26.0, 21.0, 66.0),
    "hc_tower_a": ("box", 30.0, 110.0, 27.0),
    "hc_tower_b": ("box", 30.0, 64.0, 30.0),
    "hc_tower_pyramid": ("box", 32.0, 170.0, 32.0),
    "hc_market_stall": ("box", 5.4, 4.1, 2.9),
    "hc_market_sign": ("height", 7.0),
    "hc_fishing_boat": ("length", 11.0),
    "hc_sea_lions": ("length", 9.0),
    "hc_ferry": ("length", 45.0),
    "hc_island_prison": ("length", 150.0),
    "hc_flower_bed": ("box", 6.0, 1.5, 1.3),
    "hc_park_pavilion": ("box", 30.0, 36.0, 30.0),
    "hc_cypress": ("height", 9.0),
    "hc_parked_car_a": ("length", 4.9),
    "hc_parked_car_b": ("length", 4.6),
    "hc_tram_shelter": ("length", 9.08),
    "hc_street_lamp": ("height", 6.0),
}
# Where the walls of each building are in its model, turned to face +Z: its
# two sides (x) and its front (z).
BUILDINGS = {
    "hc_victorian_a": (-0.172, 0.163, 0.165),
    "hc_victorian_b": (-0.157, 0.155, 0.135),
    "hc_victorian_c": (-0.168, 0.168, 0.172),
    "hc_corner_shop": (-0.262, 0.2, 0.33),
    "hc_garden_house": (-0.288, 0.313, 0.3),
}
# How many quarter turns (-X to +Z) each needs to face +Z.
TURNED = {"hc_corner_shop": 1, "hc_cable_car": 1, "hc_pier_shed": 1, "hc_fishing_boat": 1, "hc_ferry": 1, "hc_parked_car_a": 1, "hc_parked_car_b": 1}
# How saturated each texture is left (1 as it came).
SATURATION = {
    "hc_cable_car": 0.8,
    "hc_start_arch": 0.7,
    "hc_church": 0.75,
    "hc_ferry_tower": 0.65,
    "hc_pier_shed": 0.6,
    "hc_tower_a": 0.7,
    "hc_tower_b": 0.75,
    "hc_tower_pyramid": 0.6,
    "hc_market_sign": 0.8,
    "hc_sea_lions": 0.75,
    "hc_fishing_boat": 0.85,
    "hc_ferry": 0.75,
    "hc_island_prison": 0.8,
    "hc_garden_house": 0.95,
    "hc_flower_bed": 0.8,
    "hc_park_pavilion": 0.62,
    "hc_cypress": 0.75,
    "hc_tram_shelter": 0.75,
    "hc_street_lamp": 0.7,
}
# How far from its middle each passage's sides stand (m).
PASSAGES = {"hc_start_arch": 11.0, "hc_bridge_tower": 10.8}
# The bridge's paint, as it came and in the game (`BRIDGE_RED`, a little
# lighter: the model's is shaded).
RED = ((205, 55, 25), (158, 52, 30))
# The paint of each one's walls as it came, how far from it a texel is still
# paint (0 to 255, in RGB), and its coats in the game.
COATS = {
    "hc_victorian_a": ((157, 183, 204), 34.0, [(118, 150, 172), (188, 136, 118), (146, 166, 122)]),
    "hc_victorian_b": ((207, 191, 166), 26.0, [(208, 188, 148), (138, 162, 172), (192, 148, 104)]),
    "hc_victorian_c": ((224, 175, 98), 50.0, [(206, 164, 98), (164, 154, 170), (200, 146, 124)]),
    "hc_corner_shop": ((192, 113, 80), 40.0, [(172, 116, 94), (196, 180, 150)]),
    "hc_garden_house": ((240, 205, 165), 42.0, [(232, 212, 180), (222, 180, 128), (214, 162, 140)]),
    "hc_parked_car_a": (
        (176, 163, 95),
        34.0,
        [(176, 163, 95), (190, 186, 174), (142, 62, 50), (84, 104, 128), (110, 126, 100)],
    ),
    "hc_parked_car_b": ((74, 126, 126), 30.0, [(74, 126, 126), (160, 88, 62), (96, 112, 78)]),
    "hc_tower_b": ((190, 168, 145), 40.0, [(196, 180, 160), (188, 190, 188)]),
    "hc_market_stall": ((68, 104, 158), 24.0, [(68, 104, 158), (158, 74, 60), (72, 122, 104)]),
}
CREASE = np.radians(35.0)
# Those with a small cell of the texture (512 px).
SMALL = {
    "hc_tower_pyramid",
    "hc_market_sign",
    "hc_market_stall",
    "hc_sea_lions",
    "hc_fishing_boat",
    "hc_flower_bed",
    "hc_cypress",
    "hc_parked_car_a",
    "hc_parked_car_b",
    "hc_tram_shelter",
    "hc_street_lamp",
}
# What the turntable's paving is where its texture came purple.
PAVING = (112, 92, 76)
# The street lamp's head and its top globe came loose, each touching what is
# under it by a point: from how high up in its model each is, and how far
# down into that it goes.
LOOSE = ((0.125, 0.028), (0.3295, 0.03))
# Those with a mirrored piece too, and what it is called.
SIDED = {"hc_corner_shop", "hc_garden_house"}
MIRRORED = "_mirrored"
# The cable car's wheels, along it, in its model: the rest of it is
# lengthened until it is as many times as long as it is high.
WHEELS = ((-0.27, -0.135), (0.09, 0.235))
CAR_LENGTH = 1.95


def painted(color, paint, reach, coat):
    """The texture with the walls' `paint` changed for another `coat`."""
    texels = np.asarray(color, dtype=np.float32)
    paint = np.array(paint, np.float32)
    off = np.linalg.norm(texels - paint, axis=2, keepdims=True)
    share = np.clip((reach + 22.0 - off) / 22.0, 0.0, 1.0)
    changed = texels + share * (np.array(coat, np.float32) - paint)
    return Image.fromarray(changed.clip(0.0, 255.0).astype(np.uint8))


def lengthened(positions):
    """The cable car (along x), longer between its wheels and beyond them."""
    along = positions[:, 0]
    low, high = along.min(), along.max()
    rigid = sum(b - a for a, b in WHEELS)
    tall = np.ptp(positions[:, 1])
    more = (CAR_LENGTH * tall - rigid) / (high - low - rigid)
    knots, moved = [low], [0.0]
    for a, b in WHEELS:
        moved += [moved[-1] + (a - knots[-1]) * more]
        moved += [moved[-1] + b - a]
        knots += [a, b]
    moved += [moved[-1] + (high - knots[-1]) * more]
    knots += [high]
    out = positions.copy()
    out[:, 0] = np.interp(along, knots, moved)
    return out


def creased(positions, uvs, indices):
    """The mesh with its light smooth only between faces that turn less than
    `CREASE` from one to the next, each corner on its own."""
    triangles = indices.reshape(-1, 3)
    a, b, c = (positions[triangles[:, k]].astype(np.float64) for k in range(3))
    area = np.cross(b - a, c - a)
    facing = area / np.linalg.norm(area, axis=1, keepdims=True).clip(1e-12)
    _, point = np.unique(positions.round(4), axis=0, return_inverse=True)
    point = point.reshape(-1)[triangles]
    round_it = {}
    for face, corners in enumerate(point):
        for corner in corners:
            round_it.setdefault(corner, []).append(face)
    normals = np.empty((len(triangles), 3, 3))
    for face, corners in enumerate(point):
        for k, corner in enumerate(corners):
            faces = np.array(round_it[corner])
            near = faces[facing[faces] @ facing[face] > np.cos(CREASE)]
            total = area[near].sum(axis=0) if len(near) else facing[face]
            normals[face, k] = total / max(np.linalg.norm(total), 1e-12)
    whole = np.hstack([positions[indices], normals.reshape(-1, 3), uvs[indices]])
    _, first, renumbered = np.unique(whole.round(5), axis=0, return_index=True, return_inverse=True)
    kept = whole[first]
    return kept[:, :3], kept[:, 3:6], kept[:, 6:8], renumbered.reshape(-1).astype(np.uint32)


def terminal(positions):
    """The ferries' terminal, half as deep, and its clock tower half as big
    again."""
    x, y, z = positions.T
    tower = (abs(x) < 0.075) & (abs(z) < 0.08) & (y > -0.12)
    roof = np.array([0.0, -0.065, 0.0])
    return np.where(tower[:, None], roof + (positions - roof) * 1.5, positions * [1.0, 1.0, 0.5])


def fastened(positions, uvs, indices):
    """The street lamp with its head on its post and its top globe on its
    head (`LOOSE`), each triangle's corners its own."""
    corners = positions[indices].reshape(-1, 3, 3).copy()
    middle = corners[:, :, 1].mean(axis=1)
    globe = abs(corners[:, :, 0]).max(axis=1) < 0.07
    for (over, down), only in zip(LOOSE, (True, globe)):
        corners[:, :, 1] -= down * ((middle > over) & only)[:, None]
    return corners.reshape(-1, 3), uvs[indices], np.arange(len(indices), dtype=np.uint32)


def base_of(name):
    """The prop a piece is a coat of, and which."""
    base, _, number = name.rpartition("_")
    return (base, int(number)) if base in COATS and number.isdigit() else (name, None)


def mended(name, prop):
    """The prop as read, with what was amiss put right and its texture
    toned."""
    base, coat = base_of(name)
    positions, normals, uvs, indices, color = prop
    color = color.convert("RGB")
    if base == "hc_cable_car":
        positions = lengthened(positions)
    if base == "hc_ferry_tower":
        positions = terminal(positions)
    if base in PASSAGES:
        positions = widen_passage(positions, indices, SIZES[base][1], PASSAGES[base])
    if base == "hc_bridge_tower":
        # (All of its red: how red a texel is, not how near.)
        texels = np.asarray(color, np.float32)
        red = np.clip((texels[:, :, :1] - texels[:, :, 2:] - 40.0) / 50.0, 0.0, 1.0)
        dyed = texels * (np.array(RED[1], np.float32) / np.array(RED[0], np.float32))
        color = Image.fromarray((texels + red * (dyed - texels)).clip(0.0, 255.0).astype(np.uint8))
    if base == "hc_tram_shelter":
        texels = np.asarray(color, np.float32)
        purple = np.clip((texels[:, :, 2:] - texels[:, :, 1:2] - 28.0) / 24.0, 0.0, 1.0)
        mended = texels + purple * (np.array(PAVING, np.float32) - texels)
        color = Image.fromarray(mended.clip(0.0, 255.0).astype(np.uint8))
    if base == "hc_street_lamp":
        normals = normals[indices]
        positions, uvs, indices = fastened(positions, uvs, indices)
    for _ in range(TURNED.get(base, 0)):
        positions, normals = import_toys.quarter_turn(positions), import_toys.quarter_turn(normals)
    if coat is not None:
        paint, reach, coats = COATS[base]
        color = painted(color, paint, reach, coats[coat])
    positions, normals, uvs, indices = creased(positions, uvs, indices)
    return positions, normals, uvs, indices, dulled(color, SATURATION.get(base, 0.92))


def placed(positions, normals, size):
    """As [`place`], and a building by its walls (`size`: its height, its
    width and where its walls are)."""
    if size[0] == "box":
        low, high = positions.min(axis=0), positions.max(axis=0)
        scale = np.array(size[1:]) / (high - low)
        centre = np.array([(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0])
        turned = normals / scale
        turned /= np.linalg.norm(turned, axis=1, keepdims=True).clip(1e-9)
        return (positions - centre) * scale, turned, centre, scale
    if size[0] != "building":
        return place(positions, normals, size)
    _, height, width, (left, right, front) = size
    low = positions[:, 1].min()
    up = height / np.ptp(positions[:, 1])
    scale = np.array([width / (right - left), up, up])
    centre = np.array([(left + right) / 2.0, low, front])
    turned = normals / scale
    turned /= np.linalg.norm(turned, axis=1, keepdims=True).clip(1e-9)
    return (positions - centre) * scale, turned, centre, scale


def with_mirrored(out):
    """Adds the mirrored pieces (`SIDED`) to the pack written."""
    pieces = []
    for name, positions, normals, uvs, indices in import_toys.read_pack(out / "props.bin"):
        pieces.append((name, positions, normals, uvs, indices))
        if base_of(name)[0] in SIDED:
            flip = np.array([-1.0, 1.0, 1.0])
            turned = indices.reshape(-1, 3)[:, ::-1].reshape(-1)
            pieces.append((name + MIRRORED, positions * flip, normals * flip, uvs, turned))
    with open(out / "props.bin", "wb") as written:
        written.write(b"MRMESH01" + len(pieces).to_bytes(4, "little"))
        for name, positions, normals, uvs, indices in pieces:
            encoded = name.encode()
            written.write(len(encoded).to_bytes(4, "little") + encoded)
            for count in (len(positions), len(indices), 0):
                written.write(int(count).to_bytes(4, "little"))
            for values, kind in ((positions, "<f4"), (normals, "<f4"), (uvs, "<f4"), (indices, "<u4")):
                written.write(values.astype(kind).tobytes())


def main():
    files, arguments, sizes = {}, [], {}
    for base, size in SIZES.items():
        if base in BUILDINGS:
            size = (*size, BUILDINGS[base])
        for name in [f"{base}_{k}" for k in range(len(COATS[base][2]))] if base in COATS else [base]:
            sizes[name] = size
    for argument in sys.argv[1:]:
        if argument == "--keep":
            arguments.append(argument)
            continue
        base, path = argument.split("=", 1)
        if base not in SIZES:
            sys.exit(f"{base}: not one of {', '.join(SIZES)}")
        for name in sizes:
            if base_of(name)[0] == base:
                files[name] = path
                arguments.append(f"{name}={name}")
    sys.argv[1:] = arguments
    read_pack = import_toys.read_pack
    import_toys.read_pack = lambda path: [p for p in read_pack(path) if not p[0].endswith(MIRRORED)]
    import_toys.read_glb = lambda name: mended(name, read_glb(files[name]))
    import_toys.place = placed
    import_toys.SIZES = sizes
    import_toys.CELLS = {name: 1024 for name in sizes if base_of(name)[0] not in SMALL}
    import_toys.TURNED = set()
    import_toys.TUNNELS = set()
    import_toys.WIDTH = 4096
    import_toys.pack_of = lambda name: OUT
    import_toys.__doc__ = __doc__
    import_toys.main()
    with_mirrored(OUT)


if __name__ == "__main__":
    main()
