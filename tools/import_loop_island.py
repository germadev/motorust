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
(`rounded`). The torch's flame and the lighthouse's lantern glass are split
off as pieces of their own (`GLOWING`), which the game lights. The
footbridge, its deck left without planks at one end but for a middle strip,
gets them back (`with_whole_deck`). The wide floating island's waterfall
is split off (`falls`), so that the game can make it flow.

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_loop_island.py NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py,
tools/import_trees.py, tools/import_gold_mine.py and tools/import_bay.py
(and what it needs) beside it.
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
import import_bay  # noqa: E402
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
    # The torch and the lighthouse as tall as the list asks; the balloon to
    # the bottom of its basket, and the floating island across.
    "li_tiki_torch": ("height", 2.5),
    "li_lighthouse": ("height", 14.0),
    "li_hot_air_balloon": ("height", 18.0),
    "li_floating_island": ("length", 12.0),
    "li_floating_island_wide": ("length", 24.0),
    "li_floating_island_twin": ("length", 14.0),
    # The footbridge as long as the lagoon it crosses is wide, bank to bank.
    "li_track_bridge": ("length", 28.0),
    # The sailboat as long as the list asks, its bow to -X.
    "li_sailboat": ("length", 8.0),
}

# The footbridge's deck, along Z (its own units): Meshy left it without
# its planks but for a middle strip from its -Z end to `DECK_FULL`; the
# whole deck's planks over the stretch as long after it (`DECK_COPIED`),
# and how far across it goes, are copied there, as far down as it slopes.
DECK_FULL = -0.325
DECK_COPIED = 0.155
DECK_ACROSS = (-0.135, 0.145)
DECK_TOP = (-0.02, 0.025)

# What glows, split off as a piece of its own that the game lights (as
# the bay's lanterns, `import_bay.glass`): the band of height it is in (in
# the prop's own units, -0.5 to 0.5 up), the colour it is painted (each
# channel's least, and red over blue by at least).
GLOWING = {
    "li_tiki_torch": ("li_tiki_flame", (0.31, 0.51), (0.6, 0.2, 0.0), 0.3),
    "li_lighthouse": ("li_lighthouse_glass", (0.12, 0.32), (0.75, 0.45, 0.0), 0.3),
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


# The wide floating island's waterfall, down its side at +X (its own
# units): from how far out it falls, and how blue it is painted (blue's
# least, and blue over red by at least). Only its upright sheet, not the
# stream on top, which stays still.
FALLS_FROM = 0.2
FALLS_BLUE = (0.5, 0.25)


def falls(positions, uvs, indices, color):
    """The wide floating island and its waterfall's sheet, apart, so that
    the game can make its water flow: the triangles out at +X painted
    blue, standing upright."""
    triangles = indices.reshape(-1, 3)
    corners = positions[triangles]
    seen = import_bay.texels(color, uvs, triangles).mean(axis=1)
    facing = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    facing /= np.linalg.norm(facing, axis=1, keepdims=True).clip(1e-12)
    blue = (seen[:, 2] > FALLS_BLUE[0]) & (seen[:, 2] - seen[:, 0] > FALLS_BLUE[1])
    sheet = blue & (np.abs(facing[:, 1]) < 0.6) & (corners.mean(axis=1)[:, 0] > FALLS_FROM)
    return [
        ("li_floating_island_wide", triangles[~sheet].ravel()),
        ("li_floating_island_falls", triangles[sheet].ravel()),
    ]


def with_whole_deck(prop):
    """The footbridge with its deck whole: its planks over the stretch
    after where Meshy left them out copied there, as far lower as the
    deck slopes down over that stretch, top and bottom."""
    positions, normals, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    corners = positions[triangles]
    middle = corners.mean(axis=1)
    facing = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    facing /= np.linalg.norm(facing, axis=1, keepdims=True).clip(1e-12)
    deck = (
        (middle[:, 2] > DECK_FULL)
        & (middle[:, 2] < DECK_FULL + DECK_COPIED)
        & (corners[:, :, 0].min(axis=1) > DECK_ACROSS[0])
        & (corners[:, :, 0].max(axis=1) < DECK_ACROSS[1])
        & (corners[:, :, 1].min(axis=1) > DECK_TOP[0])
        & (corners[:, :, 1].max(axis=1) < DECK_TOP[1])
        & (np.abs(facing[:, 1]) > 0.7)
    )
    copied = triangles[deck]
    used = np.unique(copied)
    # How much lower the deck is a stretch before: its height at the
    # copied stretch's two ends.
    ends = positions[used]
    near = ends[ends[:, 2] < DECK_FULL + 0.02][:, 1].mean()
    far = ends[ends[:, 2] > DECK_FULL + DECK_COPIED - 0.02][:, 1].mean()
    shift = np.array([0.0, -(far - near), -DECK_COPIED])
    renumbered = np.full(len(positions), -1)
    renumbered[used] = np.arange(len(used)) + len(positions)
    top = renumbered[copied]
    bottom = renumbered[copied][:, ::-1] + len(used)
    below = np.array([0.0, -0.002, 0.0])
    positions = np.concatenate([positions, positions[used] + shift, positions[used] + shift + below])
    normals = np.concatenate([normals, normals[used], -normals[used]])
    uvs = np.concatenate([uvs, uvs[used], uvs[used]])
    triangles = np.concatenate([triangles, top, bottom])
    return positions, normals, uvs, triangles.ravel().astype(indices.dtype), color


def mend(name, prop):
    """The prop as read, without what Meshy did not paint, and mended where
    it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    prop = positions, normals, uvs, without_unpainted(uvs, indices, color), color
    if name == "li_bush":
        prop = rounded(prop)
    if name == "li_track_bridge":
        prop = with_whole_deck(prop)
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
    import_bay.GLASS = GLOWING
    import_props.PARTS = {name: import_bay.glass(name) for name in GLOWING}
    import_props.PARTS["li_floating_island_wide"] = falls
    import_props.OUT = import_props.ROOT / "assets" / "models" / "loop_island"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
