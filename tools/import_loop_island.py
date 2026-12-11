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
The bush, which Meshy made as a relief with a flat back, is made round
(`rounded`).

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_loop_island.py NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py,
tools/import_trees.py and tools/import_gold_mine.py beside it.
"""

import sys
from pathlib import Path

import numpy as np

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
    # The rock pillar, the bush and the flower patch as tall as the list
    # asks; the arch as long (its height then 21 m, not 18: Meshy made it
    # taller for its length).
    "li_rock_pillar": ("height", 14.0),
    "li_bush": ("height", 2.5),
    "li_flower_patch": ("height", 1.2),
    "li_rock_arch": ("length", 26.0),
}

# How near the back of the bush its flat back is (of the unit box).
FLAT_BACK = 0.01


def rounded(prop):
    """The bush made round: Meshy made it as a relief, a quarter as deep as
    it is wide, its back flat. Its flat back is taken away, the rest
    mirrored through it (so it is as deep as it is wide at the back, half
    as at the front) and the whole crossed with itself turned a quarter
    round, so that it looks full from every side."""
    positions, normals, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    back = positions[:, 2].min()
    flat = (positions[triangles][:, :, 2] < back + FLAT_BACK).all(axis=1)
    triangles = triangles[~flat]
    count = len(positions)

    mirrored = positions.copy()
    mirrored[:, 2] = 2.0 * back - mirrored[:, 2]
    flipped = normals * np.array([1.0, 1.0, -1.0])
    positions = np.concatenate([positions, mirrored])
    normals = np.concatenate([normals, flipped])
    uvs = np.concatenate([uvs, uvs])
    triangles = np.concatenate([triangles, triangles[:, ::-1] + count])

    # A quarter turn about the upright through its middle (the flat back's
    # plane): (x, z) to (z, -x) about it.
    def turned(points, about):
        out = points.copy()
        out[:, 0] = points[:, 2] - about
        out[:, 2] = about - points[:, 0]
        return out

    count = len(positions)
    positions = np.concatenate([positions, turned(positions, back)])
    normals = np.concatenate([normals, turned(normals, 0.0)])
    uvs = np.concatenate([uvs, uvs])
    triangles = np.concatenate([triangles, triangles + count])
    return positions, normals, uvs, triangles.ravel().astype(indices.dtype), color


def mend(name, prop):
    """The prop as read, without what Meshy did not paint, and mended where
    it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    prop = positions, normals, uvs, without_unpainted(uvs, indices, color), color
    if name == "li_bush":
        prop = rounded(prop)
    return prop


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
