#!/usr/bin/env python3
"""Prepares the props of the city in the clouds, made with Meshy, for the
game: those of `docs/cloud-city-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box, its
front to +Z, up along +Y) and writes to `assets/models/clouds/` what the game
is to load, as `tools/import_canyon.py` does for the frozen canyon and with
the same code (`tools/import_toys.py`): `props.bin`, every prop as a piece
named after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, 1024 pixels square
for the great ones (`CELLS`) and 512 for the others.

The models come in batches: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

Their colours are dulled a little, the islands' grass the most (`TONED`).
The arcade's tattered back wall is left out (`opened`) and the arch of rock
widened (`PASSAGES`). The birds came with neither texture nor normals, and are
painted here (`birds`). What hangs under a prop's foot is flattened into it
(`FEET`), so that it stands on the ground; and those that came facing another
way are turned to +Z (`TURNED`).

Usage: python3 tools/import_clouds.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_canyon.py
and what it needs beside it.
"""

import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageEnhance

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_canyon import pieces  # noqa: E402
from import_trees import read_glb  # noqa: E402
from import_wall import widen_passage  # noqa: E402

# How big each prop is in the game (m), by its height or its length.
SIZES = {
    # (35 m between its legs, 25 clear under its beam.)
    "cl_start_gate": ("height", 39.0),
    "cl_citadel": ("height", 110.0),
    "cl_house_block": ("height", 26.0),
    "cl_windmill": ("height", 30.0),
    "cl_sails": ("length", 24.0),
    "cl_island_big": ("height", 100.0),
    "cl_balloon": ("height", 24.0),
    "cl_house_tower": ("height", 34.0),
    "cl_arcade": ("length", 30.0),
    "cl_pillar": ("height", 60.0),
    "cl_island_small": ("height", 40.0),
    "cl_rock_arch": ("height", 36.0),
    # (38 m clear inside.)
    "cl_ring_gate": ("height", 62.0),
    "cl_airship": ("length", 70.0),
    # (35 m between its legs, 26 clear under its beam.)
    "cl_storm_gate": ("height", 34.5),
    "cl_storm_rod": ("height", 45.0),
    "cl_sky_ship": ("length", 38.0),
    "cl_glider": ("length", 9.0),
    "cl_cable_car": ("height", 6.0),
    "cl_cable_tower": ("height", 32.0),
    "cl_quay": ("length", 40.0),
    "cl_fountain": ("height", 8.0),
    "cl_statue": ("height", 28.0),
    "cl_beacon": ("height", 48.0),
    "cl_light_marker": ("height", 3.0),
    "cl_cypress": ("height", 9.0),
    "cl_planter": ("length", 8.0),
    "cl_birds": ("length", 10.0),
}
# The cells of the great ones and of those the riders pass closest (px); the
# others' are 512.
CELLS = {
    "cl_start_gate": 1024,
    "cl_citadel": 1024,
    "cl_house_block": 1024,
    "cl_windmill": 1024,
    "cl_island_big": 1024,
    "cl_house_tower": 1024,
    "cl_arcade": 1024,
    "cl_rock_arch": 1024,
    "cl_airship": 1024,
    "cl_storm_gate": 1024,
    "cl_sky_ship": 1024,
}
# How saturated and how bright each texture is left (1 as it came).
STONE = (0.85, 1.0)
GRASS = (0.55, 0.95)
TONED = {"cl_island_big": GRASS, "cl_island_small": GRASS, "cl_rock_arch": (0.75, 1.0), "cl_planter": (0.7, 1.0)}
# Where the foot of those with something under it is (y, in the model's
# units): a loose spike under the houses, and the points of those that came as
# if to hang from a wall.
FEET = {"cl_house_block": -0.38, "cl_windmill": -0.394, "cl_statue": -0.39, "cl_beacon": -0.43, "cl_fountain": -0.45}
# How many quarter turns (-X to +Z) each needs to face +Z.
# (The cabin, for its wheels to run along Z.)
TURNED = {"cl_windmill": 1, "cl_airship": 1, "cl_sky_ship": 1, "cl_glider": 1, "cl_cable_car": 1}
# How far from its middle each passage's sides stand (m).
PASSAGES = {}


def opened(prop):
    """The arcade without what is left of a wall behind it, in tatters: loose
    pieces with no thickness, across most of it."""
    positions, normals, uvs, indices, color = prop
    piece = pieces(positions, indices)
    walls = []
    for number in np.unique(piece):
        size = np.ptp(positions[piece == number], axis=0)
        if size[0] > 0.8 and size[1] > 0.3 and size[2] < 0.01:
            walls.append(number)
    print(f"arcade: {len(walls)} walls across it left out")
    triangles = indices.reshape(-1, 3)
    kept = triangles[~np.isin(piece[triangles[:, 0]], walls)]
    used, renumbered = np.unique(kept, return_inverse=True)
    indices = renumbered.reshape(-1).astype(indices.dtype)
    return positions[used], normals[used], uvs[used], indices, color


# The birds' colours: their feathers, the tips of their wings, their beaks and
# their legs, a quarter of their texture each.
PLUMAGE = [(226, 223, 214), (74, 80, 92), (190, 140, 66), (58, 54, 52)]
# Where each bird's back is (x), in the model's units.
BACKS = np.array([-0.396, -0.092, 0.22])


def birds(path):
    """The birds, which came with neither texture nor normals: each triangle
    flat and of one colour, by what part of a bird it is."""
    data = Path(path).read_bytes()
    length = struct.unpack("<I", data[12:16])[0]
    tree, binary = json.loads(data[20 : 20 + length]), data[28 + length :]

    def accessor(index, kind, width):
        entry = tree["accessors"][index]
        view = tree["bufferViews"][entry["bufferView"]]
        start = view.get("byteOffset", 0) + entry.get("byteOffset", 0)
        return np.frombuffer(binary, kind, entry["count"] * width, start)

    primitive = tree["meshes"][0]["primitives"][0]
    indices = accessor(primitive["indices"], "<u4", 1)
    positions = accessor(primitive["attributes"]["POSITION"], "<f4", 3).reshape(-1, 3).astype(np.float64)
    piece = pieces(positions, indices)
    triangles = indices.reshape(-1, 3)
    # A lump that hangs from the legs of one is left out.
    lumps = [p for p in np.unique(piece) if (piece == p).sum() > 5 and positions[piece == p, 2].max() < -0.2]
    triangles = triangles[~np.isin(piece[triangles[:, 0]], lumps)]
    corners = positions[triangles]
    middle = corners.mean(axis=1)
    bird = np.where(middle[:, 0] < -0.17, 0, np.where(middle[:, 0] < 0.135, 1, 2))
    aside = np.hypot(middle[:, 0] - BACKS[bird], middle[:, 1] + 0.085)
    part = np.zeros(len(triangles), dtype=int)
    part[aside > 0.17] = 1
    beaks = np.array([corners[bird == k][:, :, 2].max() for k in range(3)]) - 0.05
    part[middle[:, 2] > beaks[bird]] = 2
    # (Their legs are loose pieces of one triangle.)
    thin = [p for p in np.unique(piece) if (piece == p).sum() == 3 and positions[piece == p, 2].min() < -0.17]
    part[np.isin(piece[triangles[:, 0]], thin)] = 3
    normals = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    normals /= np.linalg.norm(normals, axis=1)[:, None] + 1e-12
    quarters = np.array([[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]])
    color = np.zeros((512, 512, 3), np.uint8)
    for k, dye in enumerate(PLUMAGE):
        color[k // 2 * 256 :][:256, k % 2 * 256 :][:, :256] = dye
    print(f"birds: {[int((part == k).sum()) for k in range(4)]} triangles of each colour")
    uvs = np.repeat(quarters[part], 3, axis=0)
    return corners.reshape(-1, 3), np.repeat(normals, 3, axis=0), uvs, np.arange(3 * len(corners)), Image.fromarray(color)


def leaves(color):
    """The cypress's texture with its leaves, which came a pure dark green, in
    the green of a tree; its pot as it came."""
    texels = np.asarray(color.convert("RGB"), dtype=np.float32)
    grey = np.asarray(color.convert("L"), dtype=np.float32)[:, :, None]
    green = (texels[:, :, 1] > 1.4 * texels[:, :, 0])[:, :, None]
    dyed = grey * np.array([1.3, 1.9, 1.0], np.float32)
    return Image.fromarray(np.where(green, dyed, texels).clip(0.0, 255.0).astype(np.uint8))


def mended(name, prop):
    """The prop as read, with what was amiss put right and its texture
    toned."""
    if name == "cl_arcade":
        prop = opened(prop)
    positions, normals, uvs, indices, color = prop
    if name == "cl_fountain":
        # One corner of its stem stood out as far as its second bowl's rim.
        stray = np.linalg.norm(positions - np.array([0.0, -0.06, 0.2]), axis=1) < 0.012
        print(f"fountain: {stray.sum()} vertices brought back to its stem")
        positions = np.where(stray[:, None], positions * np.array([1.0, 1.0, 0.3], positions.dtype), positions)
    if name == "cl_cypress":
        color = leaves(color)
    if name in FEET:
        positions = positions.copy()
        positions[:, 1] = positions[:, 1].clip(min=FEET[name])
    for _ in range(TURNED.get(name, 0)):
        positions, normals = import_toys.quarter_turn(positions), import_toys.quarter_turn(normals)
    if name in PASSAGES:
        positions = widen_passage(positions, indices, SIZES[name][1], PASSAGES[name])
    saturation, brightness = TONED.get(name, STONE)
    color = ImageEnhance.Color(color.convert("RGB")).enhance(saturation)
    color = ImageEnhance.Brightness(color).enhance(brightness)
    return positions, normals, uvs, indices, color


def main():
    files, arguments = {}, []
    for argument in sys.argv[1:]:
        if argument == "--keep":
            arguments.append(argument)
            continue
        name, path = argument.split("=", 1)
        files[name] = path
        arguments.append(f"{name}={name}")
    sys.argv[1:] = arguments
    import_toys.read_glb = lambda name: mended(name, (birds if name == "cl_birds" else read_glb)(files[name]))
    import_toys.SIZES = SIZES
    import_toys.CELLS = CELLS
    import_toys.TURNED = set()
    import_toys.TUNNELS = set()
    import_toys.WIDTH = 4096
    import_toys.pack_of = lambda name: import_toys.MODELS / "clouds"
    import_toys.__doc__ = __doc__
    import_toys.main()


if __name__ == "__main__":
    main()
