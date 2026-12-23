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
widened (`PASSAGES`). What hangs under a prop's foot is flattened into it (`FEET`), so that it
stands on the ground; and those that came facing another way are turned to +Z
(`TURNED`).

Usage: python3 tools/import_clouds.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_canyon.py
and what it needs beside it.
"""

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
    import_toys.read_glb = lambda name: mended(name, read_glb(files[name]))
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
