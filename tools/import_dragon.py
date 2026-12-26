#!/usr/bin/env python3
"""Prepares Lomo del Dragón's props, made with Meshy, for the game: those of
`docs/dragons-back-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box, its
front to +Z, up along +Y) and writes to `assets/models/dragon/` what the game
is to load, as `tools/import_hill_city.py` does for Siete Colinas and with the
same code: `props.bin`, every prop as a piece named after it, its lowest point
on the ground, facing +Z, its edges sharp; and `color.jpg`, their colour
textures together, 1024 pixels square for those seen closest and 512 for the
others (`SMALL`).

The tall needle of rock came flat, half as deep as it is wide: it is made
deeper (`SIZES`, a `box`). The great mesa came in four quarters, a slit of
air between them: they are pushed together (`slit`). The beach house had a
point of its roof hanging under its floor: it is taken out (`floored`).

The models come in batches: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

Usage: python3 tools/import_dragon.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and
tools/import_hill_city.py and what it needs beside it.
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_hill_city  # noqa: E402
import import_toys  # noqa: E402
from import_caldera import dulled  # noqa: E402
from import_hill_city import CREASE, creased, placed  # noqa: E402
from import_trees import read_glb  # noqa: E402

OUT = import_toys.MODELS / "dragon"

# How big each prop is in the game (m), by its height or its length, or in
# all three.
SIZES = {
    "dr_start_gate": ("length", 32.0),
    "dr_temple": ("length", 40.0),
    "dr_drum": ("height", 5.0),
    "dr_stone_lantern": ("height", 2.2),
    "dr_pine": ("height", 7.0),
    "dr_karst_a": ("box", 24.0, 70.0, 20.0),
    "dr_karst_b": ("height", 48.0),
    "dr_rock_arch": ("length", 36.0),
    # The dragon's own: its head by its width between its horns' tips.
    "dr_dragon_head": ("length", 34.0),
    "dr_dragon_tail": ("height", 22.0),
    "dr_dragon_claw": ("height", 15.0),
    "dr_dragon_crest": ("height", 3.0),
    "dr_orb_stand": ("height", 3.4),
    "dr_mesa_a": ("height", 34.0),
    "dr_mesa_b": ("height", 30.0),
    "dr_float_rock": ("length", 24.0),
    # The beach's.
    "dr_beach_house": ("height", 15.0),
    "dr_palm": ("height", 9.0),
    "dr_islet": ("length", 46.0),
    "dr_junk": ("length", 26.0),
    "dr_long_neck": ("length", 24.0),
    "dr_pagoda": ("height", 26.0),
    "dr_sky_bus": ("length", 13.0),
    # The round white town's, beside what `src/game/dragon/town.rs` builds of
    # it, and as big.
    "dr_dome_house": ("height", 10.2),
    "dr_dome_tower": ("height", 55.0),
    "dr_dome_hall": ("length", 72.0),
    "dr_landing_pad": ("length", 26.0),
    "dr_sky_car": ("length", 5.4),
}
# How saturated each texture is left (1 as it came; `REST` the others').
SATURATION = {
    "dr_start_gate": 0.78,
    "dr_drum": 0.85,
    # The dragon came nearly grey.
    "dr_dragon_head": 1.6,
    "dr_dragon_tail": 1.3,
    "dr_dragon_claw": 1.45,
    "dr_dragon_crest": 1.2,
    # (As white as the houses built in code.)
    "dr_dome_house": 0.7,
    "dr_dome_tower": 0.6,
}
REST = 0.9
# Those with a small cell of the texture (512 px).
SMALL = {"dr_drum", "dr_stone_lantern", "dr_pine", "dr_dragon_crest", "dr_orb_stand", "dr_palm", "dr_long_neck", "dr_sky_bus"}
SMALL |= {"dr_dome_tower", "dr_landing_pad", "dr_sky_car"}
# Domes and shafts of few faces: their light is smooth between any that turn
# less than this from one to the next (rad; the others' `CREASE` is less).
ROUND = {"dr_dome_house", "dr_dome_tower", "dr_dome_hall", "dr_landing_pad", "dr_sky_car"}
ROUND_CREASE = 0.95


# How far each quarter of the great mesa is pushed in (of the unit box).
SLIT = 0.01


def slit(positions):
    """The mesa's quarters, pushed in until they meet."""
    positions = positions.copy()
    for axis in (0, 2):
        positions[:, axis] -= SLIT * np.sign(positions[:, axis])
    return positions


# How high the beach house's floor is, and how far out its piles begin (of the
# unit box).
FLOOR = -0.235
PILES = 0.24


def floored(positions, indices):
    """The beach house's faces without those under the middle of its floor."""
    corners = positions[np.asarray(indices).reshape(-1, 3)]
    under = (corners[:, :, 1] < FLOOR + 0.03).all(1) | (corners[:, :, 1].min(1) < FLOOR - 0.05)
    inside = np.hypot(corners[:, :, 0], corners[:, :, 2]).min(1) < PILES
    return np.asarray(indices).reshape(-1, 3)[~(under & inside)].reshape(-1)


def mended(name, prop):
    """The prop as read, its edges sharp and its texture toned."""
    positions, _, uvs, indices, color = prop
    if name == "dr_mesa_a":
        positions = slit(positions)
    if name == "dr_beach_house":
        indices = floored(positions, indices)
    import_hill_city.CREASE = ROUND_CREASE if name in ROUND else CREASE
    positions, normals, uvs, indices = creased(positions, uvs, indices)
    color = dulled(color.convert("RGB"), SATURATION.get(name, REST))
    return positions, normals, uvs, indices, color


def main():
    for argument in sys.argv[1:]:
        name = argument.split("=", 1)[0]
        if argument != "--keep" and name not in SIZES:
            sys.exit(f"{name}: not one of {', '.join(SIZES)}")
    files = dict(a.split("=", 1) for a in sys.argv[1:] if "=" in a)
    sys.argv[1:] = [a if a == "--keep" else "{0}={0}".format(a.split("=", 1)[0]) for a in sys.argv[1:]]
    import_toys.read_glb = lambda name: mended(name, read_glb(files[name]))
    import_toys.place = placed
    import_toys.SIZES = SIZES
    import_toys.CELLS = {name: 1024 for name in SIZES if name not in SMALL}
    import_toys.TURNED = set()
    import_toys.TUNNELS = set()
    import_toys.WIDTH = 4096
    import_toys.pack_of = lambda name: OUT
    import_toys.__doc__ = __doc__
    import_toys.main()


if __name__ == "__main__":
    main()
