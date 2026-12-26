#!/usr/bin/env python3
"""Prepares the Great Wall circuit's props, made with Meshy, for the game:
the watchtowers the road runs through, the fortress gate over the start,
the ruined towers and the beacon towers on the peaks (see
`docs/motocross-props.md`).

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/great_wall/` what
the game loads, as `tools/import_props.py` does for Ghost Island, whose code
it runs with its own sizes (`SIZES`): `props.bin`, every prop as a piece
named after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, in a grid.

The road runs along the top of the wall, and through the towers that stand
on it, by the arched passage each has from front to back. Meshy made those
passages for people: at a tower's height in the game, the watchtower's is
3.8 m wide and the fortress gate's 6.7 m. The road on the wall is narrow, as
the wall's deck is, and narrower still through a tower (a narrowing of the
circuit's walls, see the engine's `Narrowing`); the passages are widened to
match it (`widen_passage`): what lies either side of the passage is moved
out, and the band over it, the passage's vault and what stands above it,
stretched across, until its sides stand `PASSAGE` metres from its middle.
The towers stand on the road: their lowest point is the deck's surface.

The watchtower (`wall_watchtower`) came with a hole through it, beside its
passage on the right: a strip of its passage's vault and of its right side
missing, open from its front face to its back one, so that daylight shows
through a triangle beside its arch. It is a symmetric tower: its right half
is replaced by its left one mirrored (`mirrored_left`), the mesh clipped
at its middle.

The ruined tower (`wall_ruined_tower`) came with the insides of its
windows a pale pink, the colour of nothing round it: its pink texels are
painted the dark grey of a room in shadow (`shadowed_pink`).

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_wall.py NAME=PROP.glb [NAME=PROP.glb ...] with
the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py and
tools/import_trees.py beside it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
from import_trees import read_glb  # noqa: E402

SIZES = {
    # The towers the road runs through, by their height above the deck.
    "wall_watchtower": ("height", 18.0),
    "wall_gate_fortress": ("height", 30.0),
    # By the wall, on the ridges and the peaks.
    "wall_ruined_tower": ("height", 14.0),
    "wall_beacon_tower": ("height", 12.0),
    "wall_stair_ramp": ("length", 20.0),
    "wall_pavilion": ("height", 7.0),
    # Over the road where it comes down to dirt: through its middle bay.
    "wall_paifang": ("height", 16.0),
    "wall_banner_pole": ("height", 9.0),
    "wall_stone_lion": ("height", 3.0),
    "wall_war_drum": ("height", 3.0),
    "wall_supply_cart": ("height", 2.0),
    "wall_scaffold": ("height", 10.0),
    # In the valley and on the slopes below the wall.
    "wall_village_house": ("height", 6.0),
    "wall_terrace_steps": ("length", 24.0),
}
# How far from its middle each passage's sides stand (m): the road through
# it, a little wider than the walls the circuit closes in to there.
PASSAGE = {
    "wall_watchtower": 4.25,
    "wall_gate_fortress": 5.25,
    "wall_paifang": 5.25,
}


def passage_sides(positions):
    """The sides of a tower's passage (x, in its own units): the nearest
    surfaces either side of its middle, low down in it, between a twentieth
    and a fifth of its height (the passage's vault starts about a third of
    the way up). Its triangles' edges are sampled, not only their corners:
    the passage's walls are big flat triangles."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    height = high[1] - low[1]
    middle = (low[0] + high[0]) / 2.0
    band = positions[
        (positions[:, 1] > low[1] + 0.05 * height) & (positions[:, 1] < low[1] + 0.2 * height)
    ]
    return band[band[:, 0] < middle][:, 0].max(), band[band[:, 0] >= middle][:, 0].min()


def widen_passage(positions, indices, height, half):
    """A tower with its passage widened: scaled to `height` (m), the band
    between the passage's sides is stretched across and what lies past them
    moved out as far, until they stand `half` metres from its middle.
    Returns the positions, in the model's own units, centred on the
    passage."""
    triangles = indices.reshape(-1, 3)
    corners = positions[triangles]
    edges = np.concatenate(
        [corners[:, a] * (1.0 - t) + corners[:, b] * t for a, b in ((0, 1), (1, 2), (2, 0)) for t in np.linspace(0.0, 1.0, 9)]
    )
    left, right = passage_sides(edges)
    middle = (left + right) / 2.0
    side = (right - left) / 2.0
    scale = height / (positions[:, 1].max() - positions[:, 1].min())
    shift = half / scale - side
    x = positions[:, 0] - middle
    widened = np.where(np.abs(x) < side, x * (side + shift) / side, x + np.sign(x) * shift)
    out = positions.copy()
    out[:, 0] = widened
    print(f"passage {2 * side * scale:.1f} m wide, widened {(side + shift) / side:.2f} times to {2 * half:.1f} m")
    return out


def left_of(middle, positions, normals, uvs, indices):
    """The part of the mesh left of `middle` (x): each triangle clipped
    there, the vertices where its edges cross it interpolated. Returns the
    clipped mesh's vertices and triangles."""
    out_positions, out_normals, out_uvs, out_triangles = [], [], [], []

    def vertex(position, normal, uv):
        out_positions.append(position)
        out_normals.append(normal)
        out_uvs.append(uv)
        return len(out_positions) - 1

    for triangle in indices.reshape(-1, 3):
        corners = [(positions[k], normals[k], uvs[k]) for k in triangle]
        kept = []
        for k in range(3):
            here, there = corners[k], corners[(k + 1) % 3]
            inside_here = here[0][0] <= middle
            inside_there = there[0][0] <= middle
            if inside_here:
                kept.append(here)
            if inside_here != inside_there:
                t = (middle - here[0][0]) / (there[0][0] - here[0][0])
                kept.append(tuple(a + (b - a) * t for a, b in zip(here, there)))
        if len(kept) < 3:
            continue
        numbers = [vertex(*corner) for corner in kept]
        for k in range(1, len(numbers) - 1):
            out_triangles.append((numbers[0], numbers[k], numbers[k + 1]))
    return (
        np.array(out_positions),
        np.array(out_normals),
        np.array(out_uvs),
        np.array(out_triangles, dtype=indices.dtype).reshape(-1),
    )


def mirrored_left(positions, normals, uvs, indices):
    """The prop made of its left half (-X) and that half mirrored across its
    middle: the mesh clipped at its middle, and what lies left of it kept
    and copied mirrored (turned the other way round), its vertices welded
    where the clipping made them twice over."""
    # Across the middle of its finial, the top of its roof (a few
    # centimetres from the middle of its box: across that, the finial's ball
    # would come out doubled).
    top = positions[positions[:, 1] > positions[:, 1].max() - 0.02 * np.ptp(positions[:, 1])]
    middle = (top[:, 0].min() + top[:, 0].max()) / 2.0
    positions, normals, uvs, indices = left_of(middle, positions, normals, uvs, indices)
    # One vertex for each position, normal and texture coordinate.
    rows = np.concatenate([positions, normals, uvs], axis=1)
    _, first, numbers = np.unique(np.round(rows, 6), axis=0, return_index=True, return_inverse=True)
    positions, normals, uvs = positions[first], normals[first], uvs[first]
    indices = numbers.ravel()[indices].astype(indices.dtype)
    mirror = positions.copy()
    mirror[:, 0] = 2.0 * middle - mirror[:, 0]
    turned = normals.copy()
    turned[:, 0] = -turned[:, 0]
    copies = (indices.reshape(-1, 3) + len(positions))[:, ::-1]
    print(f"right half replaced with the left mirrored: {len(indices) // 3} triangles a side")
    return (
        np.concatenate([positions, mirror]),
        np.concatenate([normals, turned]),
        np.concatenate([uvs, uvs]),
        np.concatenate([indices, copies.reshape(-1)]),
    )


def shadowed_pink(color):
    """The texture with its pink texels (red and blue both well over green)
    painted a dark grey, a third as bright as they were."""
    pixels = np.asarray(color.convert("RGB")).astype(np.float64)
    red, green, blue = pixels[..., 0], pixels[..., 1], pixels[..., 2]
    pink = (blue > green + 20.0) & (red > green + 20.0)
    pixels[pink] = pixels[pink].mean(axis=1, keepdims=True) / 3.0
    print(f"{pink.mean() * 100:.1f}% of its texture pink, shadowed")
    return Image.fromarray(pixels.astype(np.uint8))


def mend(name, prop):
    """The prop as read, mended where it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    if name == "wall_watchtower":
        positions, normals, uvs, indices = mirrored_left(positions, normals, uvs, indices)
    if name == "wall_ruined_tower":
        color = shadowed_pink(color)
    if name in PASSAGE:
        positions = widen_passage(positions, indices, SIZES[name][1], PASSAGE[name])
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
    import_props.OUT = import_props.ROOT / "assets" / "models" / "great_wall"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
