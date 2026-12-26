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

The pumpjack came in three pieces, as asked, so that it nods: its frame
(`gm_pumpjack_base`), its walking beam (`gm_pumpjack_beam`, its horse's
head to -X) and its crank (`gm_pumpjack_crank`, its shaft along X). The
importer prints where the beam rests on the frame's samson post and where
the crank turns on its gearbox (`PUMPJACK_PIVOT`, `PUMPJACK_CRANK`, from the
frame's origin), and where the beam's saddle bearing and the crank's shaft
are on each (`BEAM_PIVOT`, `CRANK_AXLE`), for `src/game/desert.rs`. Meshy hung the
beam's two pitman arms one behind the other on one side of it: the one
nearer its middle is replaced by the other mirrored to its other side
(`paired_pitman_arms`), over the crank's arms. And it leant the crank's
two arms different ways: its -X side is replaced by its +X side mirrored
(`paired_crank_arms`).

The viaduct (`gm_viaduct`) stands on its columns' feet; the importer prints
how high the underside of its deck and its top are over them
(`VIADUCT_UNDERSIDE`, and the deck's depth `VIADUCT_DEPTH`).

The diamond sign (`gm_curve_sign`) came with its board plain yellow, as
asked: the game lays its own picture on it, its colour and its arrow, just
in front of the board's front; the importer prints where the board's
middle is (`SIGN_HEIGHT`, `SIGN_FRONT`). The young saguaro's spines came
unpainted, and go with the rest of what Meshy did not paint.

The lantern (`gm_lantern_post`) hangs from its post's arm, out to +Z: it
is split in two pieces, the post with the lantern's cage
(`gm_lantern_post`) and the lantern's glass (`gm_lantern_glass`), which the
game lights (`lantern_glass`); the importer prints where the post's foot is
(`POST_FOOT` in `src/game/mine.rs`). The piles of crates (`gm_crates`) and
barrels (`gm_barrels`) and the heap of ore (`gm_ore_heap`) need nothing.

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
    # The desert's: the gas station by its sign's top (Meshy made its pumps
    # and doors big for it: at 10 m the pumps stand 3 m high), the
    # pumpjack's frame, beam and crank, the viaduct over the road, the
    # pueblo.
    "gm_gas_station": ("height", 10.0),
    "gm_pumpjack_base": ("height", 6.0),
    "gm_pumpjack_beam": ("length", 9.0),
    "gm_pumpjack_crank": ("length", 2.4),
    "gm_viaduct": ("length", 59.0),
    "gm_pueblo": ("length", 25.0),
    # The saguaros, and the diamond sign by its board's width, corner to
    # corner.
    "gm_cactus_a": ("height", 7.0),
    "gm_cactus_b": ("height", 9.0),
    "gm_cactus_c": ("height", 3.0),
    "gm_curve_sign": ("length", 3.2),
    # The mine's lantern on its post, by the post's height, and its piles:
    # the stacked crates and the barrels, by their length, and the heap of
    # ore across.
    "gm_lantern_post": ("height", 3.6),
    "gm_crates": ("length", 3.2),
    "gm_barrels": ("length", 2.6),
    "gm_ore_heap": ("length", 5.2),
    # The town's and the mine's buildings, the windpump with its wheel,
    # and the adit (its rock reaching 20 m back, into the rock it is set
    # in). The locomotive by its length, its wheels then on the rails'
    # gauge, as the cart's.
    "gm_general_store": ("height", 9.0),
    "gm_assay_office": ("height", 6.0),
    "gm_water_tower": ("height", 14.0),
    "gm_stamp_mill": ("height", 18.0),
    "gm_windmill": ("height", 12.0),
    "gm_mine_entrance": ("height", 9.5),
    "gm_locomotive": ("length", 2.9),
    # Extras about the desert: the covered wagon, the powder house, the
    # skull on its post, and the sandstone arch far off.
    "gm_wagon": ("height", 3.6),
    "gm_dynamite_shed": ("height", 4.0),
    "gm_skull_sign": ("height", 2.5),
    "gm_rock_arch": ("height", 30.0),
}

# Where the pumpjack's crank turns on its frame, in the frame's own units:
# the middle of its gearbox, between the stubs of its shaft, read off its
# pieces.
GEARBOX_SHAFT = np.array([-0.01, -0.133, -0.195])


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


def piece_middle(corners):
    """The middle of a piece's box."""
    return (corners.min(axis=0) + corners.max(axis=0)) / 2.0


def pumpjack_bearing(positions, indices):
    """Where the pumpjack's beam rests on its frame: the middle of the
    bearing on top of its samson post, the piece of more than a hundred
    triangles wholly in the top sixth of it."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    top = high[1] - (high[1] - low[1]) / 6.0
    (bearing,) = pieces_in(positions, indices, lambda corners, count: count > 100 and corners[:, 1].min() > top)
    return piece_middle(bearing[1])


def beam_saddle(positions, indices):
    """Where the beam turns: the middle of the four bolts of its saddle
    bearing, the pieces of fewer than thirty triangles within a tenth of
    its length of its middle."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low[0] + high[0]) / 2.0
    reach = 0.1 * (high[0] - low[0])
    bolts = pieces_in(
        positions,
        indices,
        lambda corners, count: count < 30 and np.abs(corners[:, 0] - middle).max() < reach,
    )
    assert len(bolts) == 4, len(bolts)
    return np.mean([piece_middle(corners) for _, corners in bolts], axis=0)


def crank_axle(positions, indices):
    """Where the crank turns: the middle of its shaft, the part of its
    biggest piece within an eighth of its length of its middle."""
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    names, counts = np.unique(pieces, return_counts=True)
    shaft = positions[np.unique(triangles[pieces == names[counts.argmax()]])]
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low[0] + high[0]) / 2.0
    shaft = shaft[np.abs(shaft[:, 0] - middle) < (high[0] - low[0]) / 8.0]
    return np.array([middle, *piece_middle(shaft)[1:]])


def with_mirrored(positions, normals, uvs, indices, kept, copied, axis, about):
    """The mesh with only the triangles `kept` (a mask), and those `copied`
    (a mask) once more, mirrored across `about` along `axis` (turned the
    other way round)."""
    triangles = indices.reshape(-1, 3)
    corners = np.unique(triangles[copied])
    number = np.full(len(positions), -1)
    number[corners] = len(positions) + np.arange(len(corners))
    mirror, turned = positions[corners].copy(), normals[corners].copy()
    mirror[:, axis] = 2.0 * about - mirror[:, axis]
    turned[:, axis] = -turned[:, axis]
    copies = number[triangles[copied]][:, ::-1]
    return (
        np.concatenate([positions, mirror]),
        np.concatenate([normals, turned]),
        np.concatenate([uvs, uvs[corners]]),
        np.concatenate([triangles[kept], copies]).astype(indices.dtype).reshape(-1),
    )


def paired_pitman_arms(positions, normals, uvs, indices):
    """The beam with its pitman arms side by side: Meshy hung both from one
    side of its back end, one behind the other. The one nearer the beam's
    middle (of the two pieces of more than a hundred triangles reaching a
    third of its length below its top) is taken away, and the other copied
    mirrored to the beam's other side."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    bottom = high[1] - (high[1] - low[1]) * 2.0 / 3.0
    arms = pieces_in(positions, indices, lambda corners, count: count > 100 and corners[:, 1].min() < bottom)
    assert len(arms) == 2, len(arms)
    middle = (low[0] + high[0]) / 2.0
    near, far = sorted(arms, key=lambda arm: abs(piece_middle(arm[1])[0] - middle))
    return with_mirrored(
        positions, normals, uvs, indices, ~near[0], far[0], 2, (low[2] + high[2]) / 2.0
    )


def paired_crank_arms(positions, normals, uvs, indices):
    """The crank with its two arms alike: Meshy leant them different ways.
    The pieces of its -X side (their middles more than a sixth of its
    length from its middle, that way) are taken away, and those of its +X
    side copied mirrored across its middle in their place; the shaft
    between them stays."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low[0] + high[0]) / 2.0
    reach = (high[0] - low[0]) / 6.0
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    side = np.zeros(len(triangles))
    for piece in np.unique(pieces):
        mask = pieces == piece
        x = piece_middle(positions[np.unique(triangles[mask])])[0] - middle
        side[mask] = 0 if abs(x) < reach else np.sign(x)
    return with_mirrored(positions, normals, uvs, indices, side >= 0, side > 0, 0, middle)


def sign_board(positions, indices):
    """The middle of the front of the sign's board: the piece of more than a
    hundred triangles (its post is in fewer), at its front (+Z)."""
    (board,) = pieces_in(positions, indices, lambda corners, count: count > 100)
    middle = piece_middle(board[1])
    return np.array([middle[0], middle[1], board[1][:, 2].max()])


def viaduct_deck_top(positions):
    """The top of the viaduct's deck, its railings left out: the highest
    point within a quarter of its length of its middle and a quarter of its
    width of its middle line."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low + high) / 2.0
    inside = (np.abs(positions[:, 0] - middle[0]) < 0.25 * (high[0] - low[0])) & (
        np.abs(positions[:, 2] - middle[2]) < 0.25 * (high[2] - low[2])
    )
    return np.array([middle[0], positions[inside, 1].max(), middle[2]])


def viaduct_underside(positions):
    """The underside of the viaduct's deck between its columns: the lowest
    point within a quarter of its length of its middle."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    middle = (low[0] + high[0]) / 2.0
    inside = np.abs(positions[:, 0] - middle) < 0.25 * (high[0] - low[0])
    return np.array([middle, positions[inside, 1].min(), (low[2] + high[2]) / 2.0])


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


def lantern_glass(positions, uvs, indices, color):
    """The lantern's post and its glass, apart, so that the game can light
    the glass: the triangles inside the lantern's cage (out at the arm's
    end, +Z, below its cap and above its foot) painted the glass's bright
    amber (a channel over 0.6 and blue under 0.5) at a fifth of the points
    looked at (`SAMPLES`) or more."""
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    height, width = image.shape[:2]
    triangles = indices.reshape(-1, 3)
    points = np.einsum("sk,tkc->tsc", SAMPLES, uvs[triangles])
    rows = (np.clip(points[..., 1], 0.0, 1.0) * (height - 1)).astype(int)
    columns = (np.clip(points[..., 0], 0.0, 1.0) * (width - 1)).astype(int)
    texels = image[rows, columns]
    amber = ((texels.max(axis=-1) > 0.6) & (texels[..., 2] < 0.5)).mean(axis=1) >= 0.2
    middle = positions[triangles].mean(axis=1)
    low, high = positions.min(axis=0), positions.max(axis=0)
    across = (middle - low) / (high - low)
    cage = (
        (across[:, 2] > 0.76)
        & (across[:, 2] < 0.96)
        & (np.abs(middle[:, 0] - (low[0] + high[0]) / 2.0) < 0.36 * (high[0] - low[0]))
        & (across[:, 1] > 0.555)
        & (across[:, 1] < 0.656)
    )
    glass = amber & cage
    return [
        ("gm_lantern_post", triangles[~glass].ravel()),
        ("gm_lantern_glass", triangles[glass].ravel()),
    ]


def windmill_wheel(positions, uvs, indices, color):
    """The windpump and its wheel, apart, so that the wheel can turn: the
    pieces (see `components`) round its hub, in front of the tower's top
    (+Z), and the hub itself (`wheel_hub`)."""
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    hub = wheel_hub(positions, indices)
    wheel = np.zeros(len(triangles), dtype=bool)
    for piece in np.unique(pieces):
        mask = pieces == piece
        corners = positions[np.unique(triangles[mask])]
        middle = (corners.min(axis=0) + corners.max(axis=0)) / 2.0
        off = np.hypot(middle[0] - hub[0], middle[1] - hub[1])
        if (off < 0.135 and corners[:, 2].min() > 0.015) or off < 0.015:
            wheel |= mask
    return [
        ("gm_windmill", triangles[~wheel].ravel()),
        ("gm_windmill_wheel", triangles[wheel].ravel()),
    ]


def wheel_hub(positions, indices):
    """The middle of the windpump's wheel: of its blades, the pieces up by
    the tower's top and in front of it, left of its tail."""
    triangles = indices.reshape(-1, 3)
    blades = pieces_in(
        positions,
        indices,
        lambda corners, _: corners[:, 1].min() > 0.2
        and corners[:, 2].min() > 0.0
        and corners[:, 0].max() < 0.06,
    )
    middles = [(corners.min(axis=0) + corners.max(axis=0)) / 2.0 for _, corners in blades]
    return np.mean(middles, axis=0)


def post_foot(positions, indices):
    """The middle of the foot of the lantern's post: of its lowest tenth,
    the post being all that reaches down there."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    foot = positions[positions[:, 1] < low[1] + 0.1 * (high[1] - low[1])]
    middle = (foot.min(axis=0) + foot.max(axis=0)) / 2.0
    return np.array([middle[0], low[1], middle[2]])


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
    if name == "gm_pumpjack_beam":
        positions, normals, uvs, indices = paired_pitman_arms(positions, normals, uvs, indices)
    if name == "gm_pumpjack_crank":
        positions, normals, uvs, indices = paired_crank_arms(positions, normals, uvs, indices)
    for wanted, where, constant in [
        ("gm_pumpjack_base", lambda: pumpjack_bearing(positions, indices), "PUMPJACK_PIVOT"),
        ("gm_pumpjack_base", lambda: GEARBOX_SHAFT, "PUMPJACK_CRANK"),
        ("gm_pumpjack_beam", lambda: beam_saddle(positions, indices), "BEAM_PIVOT"),
        ("gm_pumpjack_crank", lambda: crank_axle(positions, indices), "CRANK_AXLE"),
        ("gm_viaduct", lambda: viaduct_underside(positions), "VIADUCT_UNDERSIDE"),
        ("gm_viaduct", lambda: viaduct_deck_top(positions), "the deck's top"),
        ("gm_curve_sign", lambda: sign_board(positions, indices), "SIGN_HEIGHT, SIGN_FRONT"),
        ("gm_lantern_post", lambda: post_foot(positions, indices), "POST_FOOT"),
        ("gm_windmill", lambda: wheel_hub(positions, indices), "WINDMILL_HUB"),
    ]:
        if name == wanted:
            x, y, z = place_of(name, positions, where())
            print(f"{name}: ({x:.2f}, {y:.2f}, {z:.2f}) m ({constant})")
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
    import_props.PARTS = {"gm_lantern_post": lantern_glass, "gm_windmill": windmill_wheel}
    import_props.OUT = import_props.ROOT / "assets" / "models" / "gold_mine"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
