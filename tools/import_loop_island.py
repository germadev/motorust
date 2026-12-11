#!/usr/bin/env python3
"""Prepares the props of Loop Island, made with Meshy, for the game: what
stands for the engine's palms, sunflowers and totem poles there, and what
fills the island (see `docs/loop-island-props.md`).

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/loop_island/`
what the game loads, as `tools/import_props.py` does for Ghost Island,
whose code it runs with its own sizes (`SIZES`): `props.bin`, every prop
as a piece named after it, centred on the origin with its lowest point on
the ground, facing +Z; and `color.jpg`, their colour textures together, in
a grid.

Meshy's flat triangles it did not paint (their texture plain mid grey)
are taken away from every prop, as for Gold Mine's (`without_unpainted`).

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_loop_island.py NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py,
tools/import_trees.py and tools/import_gold_mine.py beside it.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
from import_gold_mine import without_unpainted  # noqa: E402
from import_trees import read_glb  # noqa: E402

SIZES = {
    # The palms on the middle of their trunks' feet (they lean), as tall as
    # the list asks; the sunflower and the totem pole as the engine's (the
    # totem to its wings' tips).
    "li_palm_a": ("height", 9.0, "foot"),
    "li_palm_b": ("height", 6.0, "foot"),
    "li_sunflower": ("height", 3.0),
    "li_totem": ("height", 7.5),
}


def mend(name, prop):
    """The prop as read, without what Meshy did not paint."""
    positions, normals, uvs, indices, color = prop
    return positions, normals, uvs, without_unpainted(uvs, indices, color), color


def main():
    names = {}
    for argument in sys.argv[1:]:
        name, path = argument.split("=", 1)
        names[path] = name
    import_props.read_glb = lambda path: mend(names[path], read_glb(path))
    import_props.SIZES = SIZES
    import_props.SLIM = {}
    import_props.TONED = {}
    import_props.PARTS = {}
    import_props.OUT = import_props.ROOT / "assets" / "models" / "loop_island"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
