#!/usr/bin/env python3
"""Prepares the Egypt circuit's props, made with Meshy, for the game: those
of `docs/egypt-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/egypt/` what the
game loads (`src/game/giza.rs`), as `tools/import_toys.py` does for the toy
store, whose code it runs with its own sizes (`SIZES`): `props.bin`, every
prop as a piece named after it, centred on the origin with its lowest point
on the ground, facing +Z; and `color.jpg`, their colour textures together,
1024 pixels square for the great ones (`CELLS`) and 512 for the others.

The models come one by one: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

A prop whose colours are not those of the stone round it is toned (`TONED`):
the great sphinx came a bright orange.

Usage: python3 tools/import_egypt.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_toys.py,
tools/import_props.py and tools/import_trees.py beside it.
"""

import sys
from pathlib import Path

from PIL import ImageEnhance

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_trees import read_glb  # noqa: E402

# How big each prop is in the game (m), by its height or its length.
SIZES = {
    "eg_sphinx": ("height", 20.0),
}
# The cells of the great ones (px); the others' are 512.
CELLS = {
    "eg_sphinx": 1024,
}
# How saturated and how bright each texture is left (1 as it came).
TONED = {
    "eg_sphinx": (0.55, 1.3),
}


def toned(name, prop):
    """The prop as read, its texture toned if it needs it."""
    *mesh, color = prop
    if name in TONED:
        saturation, brightness = TONED[name]
        color = ImageEnhance.Color(color.convert("RGB")).enhance(saturation)
        color = ImageEnhance.Brightness(color).enhance(brightness)
    return *mesh, color


def main():
    names = {}
    for argument in sys.argv[1:]:
        if argument != "--keep":
            name, path = argument.split("=", 1)
            names[path] = name
    import_toys.read_glb = lambda path: toned(names[path], read_glb(path))
    import_toys.SIZES = SIZES
    import_toys.CELLS = CELLS
    import_toys.TURNED = set()
    import_toys.TUNNELS = set()
    import_toys.WIDTH = 2048
    import_toys.pack_of = lambda name: import_toys.MODELS / "egypt"
    import_toys.__doc__ = __doc__
    import_toys.main()


if __name__ == "__main__":
    main()
