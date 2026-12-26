#!/usr/bin/env python3
"""Prepares the motocross circuit's props, made with Meshy, for the game:
the start gate, the finish tower and arch, the paddock's tents, the
bleachers, what lines the track (hay bales, tyre stacks and plastic
barriers), the paddock's motorhome and van, the announcer's tower, the
marshals' flag stands, the windsock, the food truck, the water truck, the
excavator, the bulldozer and its heap of earth, the light towers and the
toilets (see `docs/motocross-props.md`).

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/motocross/` what
the game loads, as `tools/import_props.py` does for Ghost Island, whose code
it runs with its own sizes (`SIZES`): `props.bin`, every prop as a piece
named after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, in a grid.

Some models need mending as they are read (`mend`):

- The hay bales (`mx_hay_bales`) came with loose straw: flat flaps sticking
  out of their edges, whose texture is the grey of the texture's unpainted
  ground. The triangles with a corner on that grey are cut away.
- The paddock tent (`mx_paddock_tent`) came with one quarter of its roof
  grey: the texture under the grey triangles of its roof is painted the
  roof's blue, its shading kept.
- The arch (`mx_arch`) came tall and narrow: at the height asked its legs
  stand only about 2.7 m from its middle. They are moved apart, the beam
  between them stretched across, until the finish line's 14 m fits between
  them (`widen_arch`, as Costa Bits' arch).
- The heap of earth (`mx_dirt_pile`) came a bright orange: its texture is
  toned down (`TONED`).
- The start gate (`mx_start_gate`) came as tall as a fence: its bars about
  two metres high at the width of a gate for fourteen riders. It is
  squashed to `GATE_HEIGHT`, which brings its bars down to about half a
  metre.

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_motocross.py NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py
and tools/import_trees.py beside it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
from import_costa import widen_arch  # noqa: E402
from import_props import keep_triangles, texels  # noqa: E402
from import_trees import read_glb  # noqa: E402

SIZES = {
    # The start gate, 14 m across: fourteen bars, a metre for each rider.
    "mx_start_gate": ("length", 14.0),
    "mx_finish_tower": ("height", 8.0),
    # The arch over the finish line, 8 m high, about 6.5 m clear under its
    # beam: its legs 7 m either side of the middle inside (`ARCH_INNER`).
    "mx_arch": ("height", 8.0),
    "mx_paddock_tent": ("height", 3.2),
    # Five rows, each about 0.6 m above the last; a longer stand is several
    # side by side.
    "mx_bleachers": ("height", 3.5),
    # Two bales high, each about 0.6 m.
    "mx_hay_bales": ("height", 1.2),
    # Three old tyres, one on another, about 0.8 m across; a wall is a row
    # of them.
    "mx_tyre_wall": ("height", 1.0),
    "mx_plastic_barrier": ("length", 2.0),
    # The paddock's vehicles, by their length (along X, as Meshy made them;
    # the water truck's with its spray bar, the van's with its ramp down).
    # The motorhome came tall for its length: at 10 m it stands 3.8 m high.
    "mx_motorhome": ("length", 10.0),
    "mx_water_truck": ("length", 9.0),
    "mx_team_van": ("length", 6.5),
    # The food truck came tall for its length too: at 6 m it stands 3.8 m
    # high, to the top of its hatch's awning, open above its roof.
    "mx_food_truck": ("length", 6.0),
    # By its height, to the top of its cab; 6.7 m long with its blade and
    # its rippers.
    "mx_bulldozer": ("height", 3.5),
    # The excavator to the top of its raised arm, about 8 m long with it.
    "mx_excavator": ("height", 6.0),
    "mx_announcer_tower": ("height", 9.0),
    # The marshal's stand at the top of the jumps, to the top of its flag:
    # its floor about 1.5 m up, its rail at a marshal's waist.
    "mx_flag_stand": ("height", 3.5),
    "mx_windsock": ("height", 6.0),
    "mx_light_tower": ("height", 9.0),
    "mx_toilets": ("height", 2.4),
    "mx_dirt_pile": ("height", 3.0),
}
# How saturated and how bright each texture is left (1 as it came): the
# heap of earth came a bright orange, toned down towards earth.
TONED = {"mx_dirt_pile": (0.65, 0.85)}
# How far from its middle the arch's legs stand inside (m): the finish
# line, 14 m wide, between them.
ARCH_INNER = 7.0
# How high the start gate stands (m), squashed from Meshy's proportions.
GATE_HEIGHT = 0.9
# How grey a texel is when it counts as the texture's unpainted ground, or
# the grey of the tent's roof: the most its channels differ.
GREY = 0.12


def saturation(rgb):
    """How far apart the channels of each colour (0..1) are."""
    return rgb.max(axis=1) - rgb.min(axis=1)


def without_flaps(uvs, indices, color):
    """The hay bales without their flaps of straw: the triangles with a
    corner on the texture's grey cut away."""
    triangles = indices.reshape(-1, 3)
    grey = np.zeros(len(triangles), dtype=bool)
    for corner in range(3):
        grey |= saturation(texels(uvs[triangles[:, corner]], color)) < GREY
    return keep_triangles(indices, ~grey)


def blue_roof(positions, uvs, indices, color):
    """The tent's texture with the grey quarter of its roof painted the
    roof's blue: under the grey triangles in its top two fifths, each texel
    the roof's mean blue times its own brightness over the grey's mean
    (what shading the texture has, kept)."""
    triangles = indices.reshape(-1, 3)
    rgb = texels(uvs[triangles].mean(axis=1), color)
    bottom, top = positions[:, 1].min(), positions[:, 1].max()
    high = positions[triangles][:, :, 1].mean(axis=1) > bottom + 0.6 * (top - bottom)
    grey = high & (saturation(rgb) < GREY)
    blue = high & (rgb[:, 2] > rgb[:, 0] + 0.15)
    width, height = color.size
    mask = Image.new("L", color.size, 0)
    draw = ImageDraw.Draw(mask)
    for triangle in triangles[grey]:
        corners = [(u * width, v * height) for u, v in uvs[triangle]]
        draw.polygon(corners, fill=255)
    pixels = np.asarray(color.convert("RGB")).astype(np.float64)
    painted = np.asarray(mask) > 0
    shade = pixels[painted].mean(axis=1, keepdims=True)
    roof = rgb[blue].mean(axis=0) * 255.0
    pixels[painted] = (roof * shade / shade.mean()).clip(0.0, 255.0)
    return Image.fromarray(pixels.astype(np.uint8))


def lowered(positions, normals, height_over_width):
    """The start gate squashed until its height is `height_over_width`
    times its width; its normals turned to match."""
    extent = positions.max(axis=0) - positions.min(axis=0)
    squash = height_over_width * extent[0] / extent[1]
    placed = positions.copy()
    placed[:, 1] *= squash
    turned = normals.copy()
    turned[:, 1] /= squash
    turned /= np.linalg.norm(turned, axis=1, keepdims=True).clip(1e-9)
    return placed, turned


def mend(name, prop):
    """The prop as read, mended where it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    if name == "mx_hay_bales":
        indices = without_flaps(uvs, indices, color)
    elif name == "mx_paddock_tent":
        color = blue_roof(positions, uvs, indices, color)
    elif name == "mx_arch":
        positions = widen_arch(positions, SIZES[name][1], ARCH_INNER)
    elif name == "mx_start_gate":
        positions, normals = lowered(positions, normals, GATE_HEIGHT / SIZES[name][1])
    return positions, normals, uvs, indices, color


def main():
    names = {}
    for argument in sys.argv[1:]:
        name, path = argument.split("=", 1)
        names[path] = name
    import_props.read_glb = lambda path: mend(names[path], read_glb(path))
    import_props.SIZES = SIZES
    import_props.SLIM = {}
    import_props.TONED = TONED
    import_props.OUT = import_props.ROOT / "assets" / "models" / "motocross"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
