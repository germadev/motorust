#!/usr/bin/env python3
"""Prepares the Caldera's props, made with Meshy, for the game: those of
`docs/caldera-props.md`, as they come.

Reads one GLB per prop (a single textured mesh, normalised to a unit box, its
front to +Z, up along +Y) and writes to `assets/models/caldera/` what the game
is to load, as `tools/import_canyon.py` does for the frozen canyon and with
the same code (`tools/import_toys.py`): `props.bin`, every prop as a piece
named after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, 1024 pixels square
for the great ones (`CELLS`) and 512 for the others.

The models come in batches: with `--keep`, those already in the pack stay as
they are, and only those given are added or replaced.

They come nearly black, for the prompts ask for dark rock and steel: each is
brought up to the brightness of its kind (`TONED`), what is lit in it, its
cracks and lamps, hardly at all.

Those that came facing another way are turned to +Z (`TURNED`), and the edge's
lamp is brought down onto its post.

The start gate came with two beams low across its passage, loose pieces of
their own: they are left out (`without_low_beams`). The arch of rock is
widened (`PASSAGES`) as the canyon's are.

Usage: python3 tools/import_caldera.py [--keep] NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_canyon.py
and what it needs beside it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_toys  # noqa: E402
from import_canyon import pieces  # noqa: E402
from import_trees import read_glb  # noqa: E402
from import_wall import widen_passage  # noqa: E402

# How big each prop is in the game (m), by its height or its length.
SIZES = {
    # (35.5 m between its legs.)
    "vo_start_gate": ("height", 29.5),
    "vo_furnace": ("height", 42.0),
    "vo_chimney": ("height", 55.0),
    "vo_basalt_columns": ("height", 14.0),
    "vo_rock_spire": ("height", 44.0),
    "vo_basalt_arch": ("height", 34.0),
    "vo_foundry_hall": ("length", 46.0),
    "vo_crucible": ("height", 18.0),
    "vo_basalt_wall": ("height", 26.0),
    "vo_obsidian_shards": ("height", 6.0),
    "vo_lava_mouth": ("height", 24.0),
    "vo_cave_pillar": ("height", 20.0),
    "vo_stalactites": ("length", 12.0),
    "vo_crust_slab": ("length", 12.0),
    "vo_lava_rig": ("height", 28.0),
    "vo_crane": ("height", 34.0),
    "vo_stone_face": ("height", 24.0),
    "vo_guardian": ("height", 16.0),
    "vo_spatter_cone": ("height", 12.0),
    "vo_crawler": ("length", 10.0),
    "vo_ore_ship": ("length", 16.0),
    "vo_pipes": ("length", 14.0),
    "vo_monitor_hut": ("height", 7.0),
    "vo_light_marker": ("height", 3.0),
    "vo_fumarole": ("height", 3.0),
    "vo_burnt_tree": ("height", 10.0),
    "vo_ingots": ("height", 2.0),
    "vo_crates": ("height", 2.5),
}
# The cells of the great ones and of those the riders pass closest (px); the
# others' are 512.
CELLS = {
    "vo_start_gate": 1024,
    "vo_furnace": 1024,
    "vo_basalt_columns": 1024,
    "vo_basalt_arch": 1024,
    "vo_foundry_hall": 1024,
    "vo_crucible": 1024,
    "vo_basalt_wall": 1024,
    "vo_lava_mouth": 1024,
    "vo_lava_rig": 1024,
    "vo_stone_face": 1024,
    "vo_guardian": 1024,
}
# How saturated the unlit of each texture is left (1 as it came), and how bright it is on
# the average (0 to 255).
ROCK, IRON = (0.45, 72.0), (0.58, 80.0)
TONED = {
    "vo_start_gate": IRON,
    "vo_furnace": IRON,
    "vo_chimney": IRON,
    "vo_basalt_columns": ROCK,
    "vo_rock_spire": ROCK,
    # (These came with patches of ochre and rust.)
    "vo_basalt_arch": (0.3, 72.0),
    "vo_lava_mouth": (0.4, 72.0),
    "vo_basalt_wall": ROCK,
    "vo_obsidian_shards": ROCK,
    "vo_foundry_hall": IRON,
    "vo_crucible": IRON,
    "vo_cave_pillar": ROCK,
    "vo_stalactites": ROCK,
    # (And this one with spots all over, as if in camouflage.)
    "vo_crust_slab": (0.1, 60.0),
    "vo_lava_rig": IRON,
    "vo_crane": IRON,
    "vo_stone_face": ROCK,
    "vo_guardian": ROCK,
    "vo_spatter_cone": ROCK,
    "vo_crawler": IRON,
    "vo_ore_ship": IRON,
    "vo_pipes": IRON,
    "vo_monitor_hut": IRON,
    "vo_light_marker": IRON,
    # (Its sulphur is its own; its rock came brown.)
    "vo_fumarole": (0.5, 72.0),
    "vo_burnt_tree": (0.6, 58.0),
    "vo_ingots": (0.8, 74.0),
    "vo_crates": IRON,
}
# The least any of a texture is lit (0 to 1), for those all but black.
FLOORS = {"vo_lava_mouth": 0.09, "vo_basalt_arch": 0.03}
# Those whose spots are faded.
SPOTTED = {"vo_crust_slab"}
# How many quarter turns (-X to +Z) each needs to face +Z: the ladle came with
# its molten metal behind, and the carriers side on.
TURNED = {"vo_crucible": 2, "vo_crawler": 1, "vo_ore_ship": 3}
# How far from its middle each passage's sides stand (m).
PASSAGES = {"vo_basalt_arch": 17.5}


def without_low_beams(prop):
    """The gate without what crosses its passage in its lower half: loose
    pieces as long as it is wide."""
    positions, normals, uvs, indices, color = prop
    piece = pieces(positions, indices)
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low[1] + high[1]) / 2.0
    across = []
    for number in np.unique(piece):
        part = positions[piece == number]
        if np.ptp(part[:, 0]) > 0.6 * (high[0] - low[0]) and part[:, 1].max() < middle:
            across.append(number)
    print(f"start gate: {len(across)} beams low across it left out")
    triangles = indices.reshape(-1, 3)
    kept = triangles[~np.isin(piece[triangles[:, 0]], across)]
    used, renumbered = np.unique(kept, return_inverse=True)
    indices = renumbered.reshape(-1).astype(indices.dtype)
    return positions[used], normals[used], uvs[used], indices, color


def dulled(color, saturation, spotted=False):
    """The texture with its colours dulled, but for what glows in it: its
    cracks, its lamps and its molten metal; `spotted`, all of them, and its spots
    faded."""
    texels = np.asarray(color, dtype=np.float32) / 255.0
    grey = np.asarray(color.convert("L"), dtype=np.float32)[:, :, None] / 255.0
    red, _, blue = np.moveaxis(texels, 2, 0)
    # Fire is red well over its blue, and bright; paint is neither as much.
    glow = np.clip((red - blue - 0.45) / 0.2, 0.0, 1.0)[:, :, None]
    if spotted:
        glow = glow * 0.0
        texels, grey = (part.mean() + (part - part.mean()) * 0.4 for part in (texels, grey))
    kept = saturation + (1.0 - saturation) * glow
    return Image.fromarray(((grey + (texels - grey) * kept).clip(0.0, 1.0) * 255.0).astype(np.uint8))


def seen(prop, texels):
    """The texture's texels under points all over the prop's surface, as many
    to each part as its area: what of it is to be seen, and how much."""
    positions, _, uvs, indices, _ = prop
    corners = indices.reshape(-1, 3)
    a, b, c = (positions[corners[:, k]] for k in range(3))
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1)
    random = np.random.default_rng(1)
    chosen = random.choice(len(corners), 60000, p=area / area.sum())
    weights = random.dirichlet((1.0, 1.0, 1.0), len(chosen))
    at = (uvs[corners[chosen]] * weights[:, :, None]).sum(axis=1) % 1.0
    height, width = texels.shape[:2]
    return texels[(at[:, 1] * (height - 1)).astype(int), (at[:, 0] * (width - 1)).astype(int)]


def brightened(prop, color, average, floor=0.0):
    """The texture brought up so that the prop is `average` bright: its dark
    parts the most, those lit already hardly. And none of it darker than
    `floor` (0 to 1), for what came all but black."""
    texels = floor + (1.0 - floor) * np.asarray(color, dtype=np.float32) / 255.0
    sample = seen(prop, texels)
    power = 1.0
    for _ in range(12):
        power *= average / (255.0 * (1.0 - (1.0 - sample) ** power).mean())
    print(f"from {sample.mean() * 255.0:.0f} to {average:.0f} bright")
    return Image.fromarray(((1.0 - (1.0 - texels) ** power) * 255.0).astype(np.uint8))


def mended(name, prop):
    """The prop as read, with what was amiss put right and its texture
    toned."""
    if name == "vo_start_gate":
        prop = without_low_beams(prop)
    positions, normals, uvs, indices, color = prop
    if name == "vo_light_marker":
        # Its lamp came a little over its post, with air between them.
        positions = positions - np.array([0.0, 1.0, 0.0], positions.dtype) * np.where(positions[:, 1:2] > 0.12, 0.034, 0.0)
    for _ in range(TURNED.get(name, 0)):
        positions, normals = import_toys.quarter_turn(positions), import_toys.quarter_turn(normals)
    if name in PASSAGES:
        positions = widen_passage(positions, indices, SIZES[name][1], PASSAGES[name])
    saturation, average = TONED[name]
    color = dulled(color.convert("RGB"), saturation, name in SPOTTED)
    color = brightened(prop, color, average, FLOORS.get(name, 0.0))
    return positions, normals, uvs, indices, color


# What shines of each prop that does: the cracks of the rock and what of the
# iron is red hot, orange (`EMBER`); the melt in the ladle, yellow (`MELT`);
# and the lamps, white (`LAMP`). Yellow paint is none of them.
EMBER, MELT, LAMP = range(3)
SHINES = {
    "vo_basalt_columns": EMBER, "vo_basalt_wall": EMBER, "vo_basalt_arch": EMBER,
    "vo_obsidian_shards": EMBER, "vo_lava_mouth": EMBER, "vo_cave_pillar": EMBER,
    "vo_spatter_cone": EMBER, "vo_fumarole": EMBER, "vo_furnace": EMBER, "vo_ingots": EMBER,
    "vo_crucible": MELT, "vo_light_marker": LAMP,
}


def shining(texels, kind):
    """What shines of a texture (0 to 1), black where nothing does."""
    red, green, blue = np.moveaxis(texels, 2, 0)
    if kind == EMBER:
        much = np.clip((red - blue - 0.28) / 0.2, 0.0, 1.0) * np.clip((0.68 * red - green) / 0.06, 0.0, 1.0)
        dye = np.array([1.0, 0.36, 0.08])
    elif kind == MELT:
        much = np.clip((red - 0.8) / 0.12, 0.0, 1.0) * np.clip((green - 0.62) / 0.12, 0.0, 1.0)
        dye = np.array([1.0, 0.62, 0.16])
    else:
        much = np.clip((texels.min(axis=2) - 0.45) / 0.2, 0.0, 1.0)
        dye = np.array([1.0, 0.72, 0.4])
    return much[:, :, None] * dye * texels.max(axis=2)[:, :, None]


def write_glow(out):
    """What shines of the pack in `out`, `glow.jpg`, laid out as its colours
    are."""
    atlas = Image.open(out / "color.jpg").convert("RGB")
    texels = np.asarray(atlas, dtype=np.float32) / 255.0
    glow = np.zeros_like(texels)
    for name, _, _, uvs, _ in import_toys.read_pack(out / "props.bin"):
        if name not in SHINES:
            continue
        side = CELLS.get(name, import_toys.CELL)
        x, y = ((uvs.min(axis=0) * atlas.size / side).round() * side).astype(int)
        cell = (slice(y, y + side), slice(x, x + side))
        glow[cell] = shining(texels[cell], SHINES[name])
        print(f"{name}: {100.0 * (glow[cell].max(axis=2) > 0.2).mean():.1f} % of it shines")
    half = Image.fromarray((glow * 255.0).astype(np.uint8)).resize((atlas.width // 2, atlas.height // 2), Image.BOX)
    half.save(out / "glow.jpg", quality=85, optimize=True)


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
    import_toys.pack_of = lambda name: import_toys.MODELS / "caldera"
    import_toys.__doc__ = __doc__
    import_toys.main()
    write_glow(import_toys.MODELS / "caldera")


if __name__ == "__main__":
    main()
