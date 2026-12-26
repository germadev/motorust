#!/usr/bin/env python3
"""Prepares the stadium supercross's props, made with Meshy, for the game:
those of `docs/supercross-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box, its
front to +Z, up along +Y) and writes to `assets/models/supercross/` what the
game is to load, as `tools/import_caldera.py` does for the Caldera and with
the same code: `props.bin`, every prop as a piece named after it, centred on
the origin with its lowest point on the ground, facing +Z; and `color.jpg`,
their colour textures together, 1024 pixels square for those seen closest
(`CELLS`) and 512 for the others.

The models come in batches: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

The stage's came nearly black: each is brought up to the brightness of its
kind (`TONED`). The loader and the medics'
buggy came side on and are turned to +Z (`TURNED`). The
finish arch and the bridge came with their legs too far apart, or too close,
for their height: they are moved (`PASSAGES`).

Usage: python3 tools/import_supercross.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_caldera.py
and what it needs beside it.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_caldera import brightened, dulled  # noqa: E402
from import_trees import read_glb  # noqa: E402
from import_wall import widen_passage  # noqa: E402

# How big each prop is in the game (m), by its height or its length. The
# fans, by a person's height: five of them side by side in 3.6 m.
SIZES = {
    "sx_tuff_block": ("length", 2.4),
    "sx_crowd_cheer": ("length", 3.7),
    "sx_crowd_seated": ("length", 3.6),
    "sx_finish_arch": ("height", 12.0),
    "sx_big_screen": ("length", 16.0),
    "sx_roof_truss": ("length", 45.0),
    "sx_tunnel": ("height", 8.0),
    "sx_bridge": ("height", 9.5),
    "sx_scoreboard": ("length", 12.0),
    "sx_light_mast": ("height", 28.0),
    "sx_sky_boxes": ("length", 30.0),
    "sx_flame_cannon": ("height", 1.4),
    "sx_speakers": ("height", 7.0),
    "sx_camera_crane": ("length", 9.0),
    "sx_podium": ("length", 8.0),
    "sx_loader": ("length", 5.5),
    "sx_medic_cart": ("length", 3.6),
    "sx_photographers": ("height", 1.85),
    "sx_trophy": ("height", 1.2),
}
# The cells of those seen closest (px); the others' are 512.
CELLS = {
    "sx_crowd_cheer": 1024,
    "sx_crowd_seated": 1024,
    "sx_finish_arch": 1024,
    "sx_bridge": 1024,
    "sx_tunnel": 1024,
    "sx_sky_boxes": 1024,
    "sx_loader": 1024,
}
# How saturated each texture is left (1 as it came), and how bright it is on
# the average (0 to 255; none, as it came).
STAGE, PAINT, FANS = (0.8, 74.0), (0.8, None), (0.72, None)
TONED = {
    "sx_tuff_block": PAINT,
    "sx_crowd_cheer": FANS,
    "sx_crowd_seated": FANS,
    "sx_finish_arch": STAGE,
    "sx_big_screen": (0.8, 58.0),
    "sx_roof_truss": (0.7, 92.0),
    "sx_tunnel": PAINT,
    "sx_bridge": STAGE,
    "sx_scoreboard": (0.8, 64.0),
    "sx_light_mast": (0.6, 92.0),
    "sx_sky_boxes": PAINT,
    "sx_flame_cannon": STAGE,
    "sx_speakers": (0.8, 56.0),
    "sx_camera_crane": STAGE,
    "sx_podium": STAGE,
    "sx_loader": PAINT,
    "sx_medic_cart": PAINT,
    "sx_photographers": FANS,
    # (Of silver, and it came dark.)
    "sx_trophy": (0.8, 130.0),
}
# How many quarter turns (-X to +Z) each needs to face +Z.
TURNED = {"sx_loader": 1, "sx_medic_cart": 1}
# How far from its middle each passage's sides stand (m).
PASSAGES = {"sx_finish_arch": 8.0, "sx_bridge": 8.0}


def mended(name, prop):
    """The prop as read, with what was amiss put right and its texture
    toned."""
    positions, normals, uvs, indices, color = prop
    for _ in range(TURNED.get(name, 0)):
        positions, normals = import_toys.quarter_turn(positions), import_toys.quarter_turn(normals)
    if name in PASSAGES:
        positions = widen_passage(positions, indices, SIZES[name][1], PASSAGES[name])
    saturation, average = TONED.get(name, PAINT)
    color = dulled(color.convert("RGB"), saturation)
    if average:
        color = brightened(prop, color, average)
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
    import_toys.pack_of = lambda name: import_toys.MODELS / "supercross"
    import_toys.__doc__ = __doc__
    import_toys.main()


if __name__ == "__main__":
    main()
