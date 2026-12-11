#!/usr/bin/env python3
"""Prepares Gold Mine's props, made with Meshy, for the game: the works of
the mine and of the desert that stand in for the ones its code built (see
`docs/gold-mine-props.md`).

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/gold_mine/` what
the game loads, as `tools/import_props.py` does for Ghost Island, whose code
it runs with its own sizes (`SIZES`): `props.bin`, every prop as a piece
named after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, in a grid.

The headframe (`gm_headframe`) came without its winding wheel, as asked,
with two round bearings on its top for one: the wheel (`gm_sheave_wheel`)
turns between them, its middle where theirs is, which the importer prints
(`SHEAVE_AXLE` in `src/game/mine.rs`). The wheel came with its axle along
its depth, its middle in the middle of its box.

The trestle (`gm_trestle`) carries its rail on a deck of planks along its
top; the game lays its own rails and sleepers on that deck, for the cart
that goes over and back, and puts the deck's top where the rails go. The
importer prints its height (`TRESTLE_DECK`).

The ore cart (`gm_ore_cart`) came with one of its four wheels turned a
quarter round, its axle along the cart and not across it, and out of line
with the others: it is turned back and put where the others say it goes
(`straightened_wheel`).

Meshy left some gaps filled where they should be open, between the
wheel's spokes and inside the timbers' crossed braces: flat triangles it
did not paint, their texture the plain mid grey of nothing. They are taken
away from every prop (`without_unpainted`).

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_gold_mine.py NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py,
tools/import_trees.py and tools/import_space.py beside it.
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
from import_space import components  # noqa: E402
from import_trees import read_glb  # noqa: E402

SIZES = {
    # The mine's: the headframe and its wheel, the trestle over the road,
    # and the cart on the rails, its wheels on their gauge (0.9 m).
    "gm_headframe": ("height", 20.0),
    "gm_sheave_wheel": ("length", 3.6),
    "gm_trestle": ("length", 49.0),
    "gm_ore_cart": ("height", 1.7),
}


def scale_of(name, positions):
    """How much `import_props.place` scales the piece (m per unit)."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    size = SIZES[name]
    if size[0] == "height":
        return size[1] / (high[1] - low[1])
    return size[1] / max(high[0] - low[0], high[2] - low[2])


def place_of(name, positions, point):
    """Where `point` (in the piece's own units) is in the game, from the
    piece's origin, as `import_props.place` puts it (m)."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    centre = np.array([(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0])
    return (point - centre) * scale_of(name, positions)


def pieces_in(positions, indices, keep):
    """The pieces of the mesh (see `components`) for which `keep(corners,
    count)` holds: each as its triangles' mask and its corners."""
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    found = []
    for piece in np.unique(pieces):
        mask = pieces == piece
        corners = positions[np.unique(triangles[mask])]
        if keep(corners, mask.sum()):
            found.append((mask, corners))
    return found


def sheave_axle(positions, indices):
    """The middle of the headframe's two bearings: the two pieces of more
    than a hundred triangles wholly in the top tenth of it."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    top = high[1] - 0.1 * (high[1] - low[1])
    bearings = pieces_in(positions, indices, lambda corners, count: count > 100 and corners[:, 1].min() > top)
    assert len(bearings) == 2, len(bearings)
    middles = [(corners.min(axis=0) + corners.max(axis=0)) / 2.0 for _, corners in bearings]
    return (middles[0] + middles[1]) / 2.0


def trestle_deck(positions):
    """The top of the trestle's deck: the highest point along its middle,
    between its trusses."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low[2] + high[2]) / 2.0
    along = np.abs(positions[:, 2] - middle) < 0.15 * (high[2] - low[2])
    return np.array([(low[0] + high[0]) / 2.0, positions[along, 1].max(), middle])


def straightened_wheel(positions, normals, indices):
    """The cart with its turned wheel turned back: of its wheels (the pieces
    of more than a hundred triangles low down), the one longer across than
    along is turned a quarter round about the upright through its middle,
    and moved across to the others' side and along to their end."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    floor = low[1] + 0.3 * (high[1] - low[1])
    wheels = pieces_in(positions, indices, lambda corners, count: count > 100 and corners[:, 1].max() < floor)
    assert len(wheels) == 4, len(wheels)
    middles = [(corners.min(axis=0) + corners.max(axis=0)) / 2.0 for _, corners in wheels]
    spans = [corners.max(axis=0) - corners.min(axis=0) for _, corners in wheels]
    (turned,) = [k for k, span in enumerate(spans) if span[0] > span[2]]
    middle = middles[turned]
    others = [middles[k] for k in range(4) if k != turned]
    beside = min(others, key=lambda other: abs(other[2] - middle[2]))
    behind = min(others, key=lambda other: abs(other[0] - middle[0]))
    goal = np.array([behind[0], np.mean([other[1] for other in others]), beside[2]])
    corners = np.unique(indices.reshape(-1, 3)[wheels[turned][0]])
    quarter = np.array([[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]])
    positions, normals = positions.copy(), normals.copy()
    positions[corners] = (positions[corners] - middle) @ quarter.T + goal
    normals[corners] = normals[corners] @ quarter.T
    return positions, normals


# Where in each triangle its texture is looked at: its middle and points
# round it, between it and its corners and its edges' middles (barycentric).
SAMPLES = np.array(
    [(1, 1, 1)]
    + [(4, 1, 1), (1, 4, 1), (1, 1, 4)]
    + [(2, 2, 1), (2, 1, 2), (1, 2, 2)]
    + [(6, 1, 1), (1, 6, 1), (1, 1, 6)]
    + [(3, 3, 1), (3, 1, 3), (1, 3, 3)],
    dtype=np.float64,
)
SAMPLES /= SAMPLES.sum(axis=1, keepdims=True)


def without_unpainted(uvs, indices, color):
    """The triangles of the mesh but those Meshy did not paint: those whose
    texture is the plain mid grey (each channel within 0.04 of 0.5) at two
    or more of the points looked at (`SAMPLES`). (A filled gap's
    triangles reach the timbers round it, and are painted there.)"""
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    height, width = image.shape[:2]
    triangles = indices.reshape(-1, 3)
    points = np.einsum("sk,tkc->tsc", SAMPLES, uvs[triangles])
    rows = (np.clip(points[..., 1], 0.0, 1.0) * (height - 1)).astype(int)
    columns = (np.clip(points[..., 0], 0.0, 1.0) * (width - 1)).astype(int)
    grey = (np.abs(image[rows, columns] - 0.5) < 0.04).all(axis=-1)
    unpainted = grey.mean(axis=1) >= 0.15
    return triangles[~unpainted].ravel()


def mend(name, prop):
    """The prop as read, mended where it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    indices = without_unpainted(uvs, indices, color)
    if name == "gm_headframe":
        x, y, z = place_of(name, positions, sheave_axle(positions, indices))
        print(f"{name}: its wheel's axle at ({x:.2f}, {y:.2f}, {z:.2f}) m (SHEAVE_AXLE)")
    if name == "gm_trestle":
        _, y, _ = place_of(name, positions, trestle_deck(positions))
        print(f"{name}: its deck's top {y:.2f} m over its feet (TRESTLE_DECK)")
    if name == "gm_ore_cart":
        positions, normals = straightened_wheel(positions, normals, indices)
    return positions, normals, uvs, indices, color


def main():
    names = {}
    for argument in sys.argv[1:]:
        name, path = argument.split("=", 1)
        names[path] = name
    import_props.read_glb = lambda path: mend(names[path], read_glb(path))
    import_props.SIZES = SIZES
    import_props.SLIM = {}
    import_props.TONED = {}
    import_props.OUT = import_props.ROOT / "assets" / "models" / "gold_mine"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
