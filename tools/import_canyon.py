#!/usr/bin/env python3
"""Prepares the frozen canyon's props, made with Meshy, for the game: those
of `docs/frozen-canyon-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/canyon/` what the
game is to load, as `tools/import_toys.py` does for the toy store, whose code
it runs with its own sizes (`SIZES`): `props.bin`, every prop as a piece
named after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, 1024 pixels
square for the great ones (`CELLS`) and 512 for the others.

The models come in batches: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

All the ice is brought to one colour, colder and duller than it came
(`TONED`), and the base's orange dulled.

The gate, the arch of ice and the iceberg's came with passages narrower than
the track that goes through them: they are widened (`PASSAGES`) as the Great
Wall's towers' are (`widen_passage`).

The wind turbine came in pieces with air between them, on a tower shorter
than its blades and cut askew at its top: its tower is levelled there and
stretched up to its head (`joined`). Its rotor goes in on its own
(`ic_wind_rotor`), its hub in the middle, for the game to turn.

Usage: python3 tools/import_canyon.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_toys.py,
tools/import_props.py, tools/import_trees.py and tools/import_wall.py beside
it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import ImageEnhance

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_trees import read_glb  # noqa: E402
from import_wall import widen_passage  # noqa: E402

# How big each prop is in the game (m), by its height or its length.
SIZES = {
    "ic_start_gate": ("height", 23.0),
    "ic_base_module": ("height", 12.0),
    "ic_radar_dome": ("height", 18.0),
    "ic_hangar": ("height", 14.0),
    "ic_ice_spire": ("height", 45.0),
    "ic_ice_shards": ("height", 6.0),
    "ic_ice_arch": ("height", 36.0),
    "ic_iceberg": ("height", 35.0),
    "ic_iceberg_arch": ("height", 45.0),
    "ic_ice_pillar": ("height", 20.0),
    "ic_icicles": ("height", 7.0),
    "ic_frozen_falls": ("height", 40.0),
    "ic_shipwreck": ("height", 40.0),
    "ic_plane_wreck": ("height", 13.0),
    "ic_drill_rig": ("height", 22.0),
    "ic_wind_turbine": ("height", 26.0),
    # The rotor's box is a square round its hub (see `turbine`): its blades
    # are half of it long.
    "ic_wind_rotor": ("height", 22.0),
    "ic_snowcat": ("height", 4.7),
    "ic_rescue_ship": ("height", 9.5),
    "ic_mammoth": ("height", 9.0),
    "ic_fuel_tanks": ("length", 14.0),
    "ic_light_marker": ("height", 3.2),
    "ic_whale_tail": ("height", 7.0),
    "ic_penguins": ("height", 1.3),
    "ic_tents": ("length", 11.0),
    "ic_crates": ("height", 2.6),
    "ic_seal": ("length", 2.4),
}
# The cells of the great ones (px); the others' are 512.
CELLS = {
    "ic_start_gate": 1024,
    "ic_base_module": 1024,
    "ic_radar_dome": 1024,
    "ic_hangar": 1024,
    "ic_ice_arch": 1024,
    "ic_iceberg": 1024,
    "ic_iceberg_arch": 1024,
    "ic_frozen_falls": 1024,
    "ic_shipwreck": 1024,
    "ic_plane_wreck": 1024,
    "ic_mammoth": 1024,
}
# How saturated and how bright each texture is left (1 as it came).
ICE, BASE, WRECK = (0.62, 1.1), (0.72, 1.0), (0.75, 1.0)
TONED = {
    "ic_start_gate": BASE,
    "ic_base_module": BASE,
    "ic_radar_dome": BASE,
    "ic_hangar": BASE,
    "ic_drill_rig": BASE,
    "ic_wind_turbine": BASE,
    "ic_wind_rotor": BASE,
    "ic_snowcat": BASE,
    "ic_rescue_ship": BASE,
    "ic_fuel_tanks": BASE,
    "ic_light_marker": BASE,
    "ic_tents": BASE,
    "ic_crates": BASE,
    "ic_mammoth": ICE,
    "ic_shipwreck": WRECK,
    "ic_plane_wreck": WRECK,
    "ic_ice_spire": ICE,
    "ic_ice_arch": ICE,
    "ic_iceberg_arch": ICE,
    "ic_frozen_falls": ICE,
    "ic_icicles": ICE,
    # These came the darkest and the most vivid.
    "ic_ice_shards": (0.55, 1.25),
    "ic_ice_pillar": (0.55, 1.3),
    # And this one the lightest.
    "ic_iceberg": (0.75, 0.95),
}
# How far from its middle each passage's sides stand (m).
PASSAGES = {"ic_start_gate": 17.0, "ic_ice_arch": 17.5, "ic_iceberg_arch": 17.5}
# How many times as long the turbine's tower is made, and where its rotor
# starts (z, in the model's units): what is before it turns.
TOWER, ROTOR = 2.6, 0.046


def pieces(positions, indices):
    """The number of the loose piece each vertex is in: those that touch,
    one."""
    _, spot = np.unique(positions.round(4), axis=0, return_inverse=True)
    spot = spot.reshape(-1)
    label = np.arange(spot.max() + 1)
    corners = spot[indices.reshape(-1, 3)]
    while True:
        lowest = label[corners].min(axis=1)
        after = label.copy()
        for k in range(3):
            np.minimum.at(after, corners[:, k], lowest)
        if (after == label).all():
            return label[spot]
        label = after


def joined(prop):
    """The turbine on a tower that reaches its head: levelled at its top and
    made `TOWER` times as long, the collar set on it and the head on the
    collar. And which vertices are the head's, but
    for the mount it stands on."""
    positions, normals, uvs, indices, color = prop
    piece = pieces(positions, indices)
    foot = positions[:, 1].min()
    spans = {p: (positions[piece == p, 1].min(), positions[piece == p, 1].max()) for p in np.unique(piece)}
    # What stands on the ground: the tower, the highest of it, and its feet.
    low = np.isin(piece, [p for p, span in spans.items() if span[0] < foot + 0.01])
    top = positions[low, 1].max()
    out = positions.copy()
    askew = low & (positions[:, 1] > top - 0.06)
    out[askew, 1] = top
    out[low, 1] = foot + (out[low, 1] - foot) * TOWER
    # The collar is the lowest of the loose pieces above it.
    loose = [p for p, span in spans.items() if span[0] >= top]
    collar = piece == min(loose, key=lambda p: spans[p][1])
    mounts = [p for p in loose if spans[p][1] < 0.15 and not collar[piece == p].any()]
    head = ~low & ~collar
    out[collar, 1] += out[low, 1].max() - positions[collar, 1].min() - 0.01
    out[head, 1] += out[collar, 1].max() - min(spans[p][0] for p in mounts) - 0.005
    return (out, normals, uvs, indices, color), head & ~np.isin(piece, mounts)


def turbine(prop, rotor):
    """The turbine's rotor, or what is left of it without."""
    (positions, normals, uvs, indices, color), head = joined(prop)
    triangles = indices.reshape(-1, 3)
    turns = head[triangles].all(axis=1) & (positions[triangles][:, :, 2].mean(axis=1) > ROTOR)
    kept = triangles[turns if rotor else ~turns]
    used, renumbered = np.unique(kept, return_inverse=True)
    positions, normals, uvs = positions[used], normals[used], uvs[used]
    indices = renumbered.reshape(-1).astype(indices.dtype)
    if rotor:
        # Its hub, the foremost of it; and a triangle of no size at each
        # corner of a square round it, so that it is centred on it.
        nose = positions[positions[:, 2] > positions[:, 2].max() - 0.02]
        hub = (nose.max(axis=0) + nose.min(axis=0)) / 2.0
        reach = np.linalg.norm((positions - hub)[:, :2], axis=1).max()
        corners = [[hub[0] + side * reach, hub[1] + side * reach, hub[2]] for side in (-1.0, 1.0)]
        first = len(positions)
        positions = np.vstack([positions, np.array(corners, positions.dtype)])
        normals = np.vstack([normals, np.array([[0, 0, 1]] * 2, normals.dtype)])
        uvs = np.vstack([uvs, uvs[:2]])
        indices = np.concatenate([indices, np.array([first] * 3 + [first + 1] * 3, indices.dtype)])
        print(f"rotor: hub at {hub.round(3)}, blades {reach:.3f} long")
    else:
        low, high = positions.min(axis=0), positions.max(axis=0)
        print(f"turbine without its rotor: {low.round(3)} to {high.round(3)}")
    return positions, normals, uvs, indices, color


def mended(name, prop):
    """The prop as read, with what was amiss put right and its texture
    toned."""
    if name in ("ic_wind_turbine", "ic_wind_rotor"):
        prop = turbine(prop, name == "ic_wind_rotor")
    positions, normals, uvs, indices, color = prop
    if name in PASSAGES:
        positions = widen_passage(positions, indices, SIZES[name][1], PASSAGES[name])
    if name in TONED:
        saturation, brightness = TONED[name]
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
        for piece in [name, *(["ic_wind_rotor"] if name == "ic_wind_turbine" else [])]:
            files[piece] = path
            arguments.append(f"{piece}={piece}")
    sys.argv[1:] = arguments
    import_toys.read_glb = lambda name: mended(name, read_glb(files[name]))
    import_toys.SIZES = SIZES
    import_toys.CELLS = CELLS
    import_toys.TURNED = set()
    import_toys.TUNNELS = set()
    import_toys.WIDTH = 4096
    import_toys.pack_of = lambda name: import_toys.MODELS / "canyon"
    import_toys.__doc__ = __doc__
    import_toys.main()


if __name__ == "__main__":
    main()
