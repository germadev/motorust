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

A prop whose colours are more vivid than what is round it is toned (`TONED`):
the great sphinx and the house came a bright orange.

The market's stall, given once, goes in three times (`DYED`): with its red
awning, and with it dyed blue and ochre (the red texels of the triangles over
the counter), so that a row of stalls is not all alike.

The temple's gate came with a passage for people, 6 m wide at its height in
the game, and the track runs through it: it is made somewhat wider as
a whole (`WIDER`), and its passage then widened to the track as the Great
Wall's towers' are (`widen_passage`), its lintel stretched.

The doum palm came as flat as a drawing, its three crowns fans in one plane,
and with a trunk as thick as a tower: its side branches are swung round its
trunk, each fan crossed with another, and its wood thinned (`rounded`). The
shaduf's bucket hung in the air below its rope: it is lifted to it (`hung`).

Usage: python3 tools/import_egypt.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_toys.py,
tools/import_props.py, tools/import_trees.py and tools/import_wall.py beside
it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_trees import read_glb  # noqa: E402
from import_wall import widen_passage  # noqa: E402

# How big each prop is in the game (m), by its height or its length.
SIZES = {
    "eg_sphinx": ("height", 20.0),
    "eg_temple_pylon": ("height", 24.0),
    # As high as it says here, and then as the circuit says of each.
    "eg_pyramid": ("height", 100.0),
    "eg_colonnade": ("height", 13.0),
    "eg_colossus": ("height", 18.0),
    "eg_obelisk": ("height", 21.0),
    "eg_sphinx_small": ("height", 3.2),
    "eg_stone_blocks": ("height", 3.0),
    # Lying down, 8 m long: its shaft as thick as the colonnades'.
    "eg_column_fallen": ("height", 4.3),
    "eg_statue_head": ("height", 8.0),
    "eg_felucca": ("height", 12.0),
    "eg_bedouin_tent": ("height", 4.0),
    "eg_mudbrick_house": ("height", 6.0),
    "eg_market_stall": ("height", 3.5),
    "eg_market_stall_blue": ("height", 3.5),
    "eg_market_stall_ochre": ("height", 3.5),
    "eg_camel": ("height", 2.2),
    "eg_water_jars": ("height", 1.5),
    "eg_well": ("height", 3.5),
    "eg_shaduf": ("height", 5.0),
    "eg_expedition_truck": ("length", 7.0),
    # Centred on the foot of its trunk.
    "date_palm": ("height", 15.0, "foot"),
    "doum_palm": ("height", 10.0, "foot"),
    "acacia_desert": ("height", 6.0, "foot"),
}
# The cells of the great ones (px); the others' are 512.
CELLS = {
    "eg_sphinx": 1024,
    "eg_temple_pylon": 1024,
    "eg_pyramid": 1024,
    "eg_colonnade": 1024,
    "eg_colossus": 1024,
    "eg_obelisk": 1024,
    "eg_statue_head": 1024,
    "eg_mudbrick_house": 1024,
}
# How saturated and how bright each texture is left (1 as it came).
TONED = {
    "eg_sphinx": (0.55, 1.3),
    "eg_temple_pylon": (0.85, 1.05),
    "eg_pyramid": (0.72, 1.2),
    "eg_colonnade": (0.85, 1.05),
    "eg_colossus": (0.72, 1.4),
    "eg_obelisk": (0.65, 1.1),
    "eg_sphinx_small": (0.72, 1.25),
    "eg_stone_blocks": (0.62, 1.0),
    "eg_column_fallen": (0.62, 1.15),
    "eg_statue_head": (0.62, 1.2),
    "eg_felucca": (0.85, 1.15),
    "eg_bedouin_tent": (0.85, 1.25),
    "eg_mudbrick_house": (0.58, 1.2),
    "eg_market_stall": (0.8, 1.05),
    "eg_market_stall_blue": (0.8, 1.05),
    "eg_market_stall_ochre": (0.8, 1.05),
    "eg_camel": (0.72, 1.1),
    "eg_water_jars": (0.7, 1.05),
    "eg_well": (0.65, 1.15),
    "eg_shaduf": (0.75, 1.1),
    "eg_expedition_truck": (0.75, 1.15),
    "date_palm": (0.7, 1.05),
    "doum_palm": (0.5, 0.85),
    "acacia_desert": (0.5, 0.95),
}
# The colours the stall's awning is dyed, and how high it starts (of the
# stall's height).
DYED = {
    "eg_market_stall_blue": (62, 90, 116),
    "eg_market_stall_ochre": (186, 122, 34),
}
AWNING = 0.62
# What was left grey in a texture, as nothing was there (what is past the
# edge of the boat's sail, on its triangles; a few of the acacia's twigs), and
# the colour it is given.
FILLED = {"eg_felucca": (238, 214, 180), "acacia_desert": (118, 80, 50)}
# How much wider each gate is made, all of it, and then how far from its
# middle its passage's sides stand (m).
WIDER = {"eg_temple_pylon": (1.3, 7.3)}


def widened(name, prop):
    """The gate with its passage as wide as the track."""
    positions, normals, uvs, indices, color = prop
    wider, half = WIDER[name]
    positions, normals = positions * [wider, 1.0, 1.0], normals / [wider, 1.0, 1.0]
    normals /= np.linalg.norm(normals, axis=1, keepdims=True).clip(1e-9)
    positions = widen_passage(positions, indices, SIZES[name][1], half)
    return positions, normals, uvs, indices, color


def dyed(prop, dye):
    """The stall with the red of its awning dyed, as light and dark as it
    was."""
    positions, normals, uvs, indices, color = prop
    pixels = np.asarray(color.convert("RGB")).astype(np.float64)
    low, high = positions[:, 1].min(), positions[:, 1].max()
    triangles = indices.reshape(-1, 3)
    up = (positions[triangles][:, :, 1].mean(axis=1) - low) / (high - low)
    mask = Image.new("L", color.size)
    draw = ImageDraw.Draw(mask)
    for triangle in triangles[up > AWNING]:
        draw.polygon([tuple(uvs[k] * color.size) for k in triangle], fill=255)
    over = np.asarray(mask.filter(ImageFilter.MaxFilter(5))) > 0
    red, green, blue = pixels[..., 0], pixels[..., 1], pixels[..., 2]
    # (Its poles, brown, are darker.)
    cloth = over & (red > 150) & (red > 1.9 * green) & (red > 1.9 * blue)
    light = pixels[cloth].mean(axis=1, keepdims=True)
    pixels[cloth] = (light / light.mean() * np.array(dye)).clip(0, 255)
    print(f"{cloth.mean() * 100:.1f}% of its texture dyed")
    return positions, normals, uvs, indices, Image.fromarray(pixels.astype(np.uint8))


def filled(prop, given):
    """The prop with the grey of its texture in the colour `given`."""
    *mesh, color = prop
    pixels = np.asarray(color.convert("RGB")).astype(int)
    grey = (np.ptp(pixels, axis=2) < 14) & (abs(pixels.mean(axis=2) - 127) < 24)
    grey = np.asarray(Image.fromarray(grey).filter(ImageFilter.MaxFilter(5)))
    pixels[grey] = given
    return *mesh, Image.fromarray(pixels.astype(np.uint8))


def swung(points, middle, angle):
    """`points` turned `angle` (each its own, or all the same) about the
    vertical through `middle`."""
    x, z = points[:, 0] - middle[0], points[:, 2] - middle[2]
    cos, sin = np.cos(angle), np.sin(angle)
    return np.stack(
        [middle[0] + x * cos + z * sin, points[:, 1], middle[2] - x * sin + z * cos], axis=1
    )


def rounded(prop):
    """The doum palm (as it came: 0.9 high, its trunk up the middle, its side
    crowns to -X and +X) with depth: its crowns whole ones and not fans, its
    branches to all sides, and its wood thinner."""
    positions, _, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    points, uvs = positions[triangles].astype(np.float64), uvs[triangles]
    pixels = np.asarray(color.convert("RGB")).astype(int)
    middles = (uvs.mean(axis=1) % 1.0 * (np.array(color.size) - 1)).astype(int)
    texels = pixels[middles[:, 1], middles[:, 0]]
    leaves = texels[:, 1] > texels[:, 0]
    middle = points.mean(axis=1)
    top = leaves & (middle[:, 1] > 0.2)
    # Its leaves a duller, yellower green, as the date palms'.
    green = pixels[..., 1] > pixels[..., 0]
    pixels[green] = pixels[green] * [1.12, 0.86, 0.9]
    color = Image.fromarray(pixels.clip(0, 255).astype(np.uint8))

    # The wood, in towards its own middle at each height: half as thick.
    wood = points[~leaves]
    trunk = wood[(abs(wood[..., 0]) < 0.15)]
    for height in (-0.46, 0.26):
        assert abs(trunk[:, 1] - height).min() < 0.1, "not the palm this was made for"
    heights = np.linspace(-0.46, 0.26, 10)
    lean = np.array([
        np.ptp(near[:, 2]) / 2.0 + near[:, 2].min()
        for near in (trunk[abs(trunk[:, 1] - h) < 0.06] for h in heights)
    ])
    flat = wood.reshape(-1, 3)
    side = np.clip((abs(flat[:, 0]) - 0.07) / 0.05, 0.0, 1.0) * (flat[:, 1] > -0.25)
    axis = np.stack([np.zeros(len(flat)), flat[:, 1], np.interp(flat[:, 1], heights, lean)], axis=1)
    thin = axis + (flat - axis) * [0.55, 1.0, 0.55]
    points[~leaves] = (thin + (flat - thin) * side[:, None]).reshape(-1, 3, 3)

    # The side branches, with their crowns, forward round the trunk: the top
    # one leans back.
    pivot = np.array([0.0, 0.0, 0.1])
    lower = (~top & (middle[:, 1] > -0.25)).nonzero()[0]
    flat = points[lower].reshape(-1, 3)
    share = np.clip((abs(flat[:, 0]) - 0.05) / 0.12, 0.0, 1.0)
    turn = -np.sign(flat[:, 0]) * np.radians(38.0) * share
    points[lower] = swung(flat, pivot, turn).reshape(-1, 3, 3)

    # Each fan and another across it, through where its leaves meet.
    crowns = [points], [uvs]
    for crown in (top, leaves & ~top & (middle[:, 0] < 0), leaves & ~top & (middle[:, 0] > 0)):
        fan = points[crown]
        near = np.linalg.norm(fan.reshape(-1, 1, 3) - points[~leaves].reshape(1, -1, 3), axis=2)
        meet = fan.reshape(-1, 3)[near.min(axis=1).argmin()]
        crowns[0].append(swung(fan.reshape(-1, 3), meet, np.pi / 2.0).reshape(-1, 3, 3))
        crowns[1].append(uvs[crown])
    points, uvs = np.concatenate(crowns[0]), np.concatenate(crowns[1])
    normals = np.cross(points[:, 1] - points[:, 0], points[:, 2] - points[:, 0])
    normals /= np.linalg.norm(normals, axis=1, keepdims=True).clip(1e-12)
    count = 3 * len(points)
    return (
        points.reshape(-1, 3).astype(positions.dtype),
        np.repeat(normals, 3, axis=0).astype(positions.dtype),
        uvs.reshape(-1, 2),
        np.arange(count, dtype=indices.dtype),
        color,
    )


def hung(prop):
    """The shaduf (as it came) with its bucket up at the end of its rope."""
    positions, normals, uvs, indices, color = prop
    bucket = (positions[:, 0] > 0.3) & (positions[:, 1] < -0.08)
    lifted = positions.copy()
    lifted[bucket, 1] += 0.07
    return lifted, normals, uvs, indices, color


def toned(name, prop):
    """The prop as read, its texture toned if it needs it."""
    if name in DYED:
        prop = dyed(prop, DYED[name])
    if name in FILLED:
        prop = filled(prop, FILLED[name])
    if name in WIDER:
        prop = widened(name, prop)
    if name == "doum_palm":
        prop = rounded(prop)
    if name == "eg_shaduf":
        prop = hung(prop)
    *mesh, color = prop
    if name in TONED:
        saturation, brightness = TONED[name]
        color = ImageEnhance.Color(color.convert("RGB")).enhance(saturation)
        color = ImageEnhance.Brightness(color).enhance(brightness)
    return *mesh, color


def main():
    files, arguments = {}, []
    for argument in sys.argv[1:]:
        if argument == "--keep":
            arguments.append(argument)
            continue
        given, path = argument.split("=", 1)
        dyes = [name for name in DYED if name.startswith(f"{given}_")]
        for name in [given, *dyes]:
            files[name] = path
            arguments.append(f"{name}={name}")
    sys.argv[1:] = arguments
    import_toys.read_glb = lambda name: toned(name, read_glb(files[name]))
    import_toys.SIZES = SIZES
    import_toys.CELLS = CELLS
    import_toys.TURNED = set()
    import_toys.TUNNELS = set()
    import_toys.WIDTH = 4096
    import_toys.pack_of = lambda name: import_toys.MODELS / "egypt"
    import_toys.__doc__ = __doc__
    import_toys.main()


if __name__ == "__main__":
    main()
