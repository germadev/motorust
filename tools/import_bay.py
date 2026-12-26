#!/usr/bin/env python3
"""Prepares the props of the two Mediterranean bays, La Bahía and Turbo
Bay, made with Meshy, for the game: what stands for the engine's lamps,
houses, lighthouses and boats there (see `docs/bay-props.md`).

Reads one GLB per prop (a single textured mesh, normalised to a unit box,
its front to +Z, up along +Y) and writes to `assets/models/bay/` what the
game loads, as `tools/import_props.py` does for Ghost Island, whose code it
runs with its own sizes (`SIZES`): `props.bin`, every prop as a piece named
after it, centred on the origin with its lowest point on the ground,
facing +Z; and `color.jpg`, their colour textures together, in a grid.

The street lamp (`bay_street_lamp`) holds its lantern out on its arm to
+X, and the lighthouse (`bay_lighthouse`) has its lantern room under its
cap: each is split in two pieces, the rest and its glass (`bay_lamp_glass`,
`bay_lighthouse_glass`), which the game lights (`glass`).

The house (`bay_house_a`) came with its door's frame round a doorway
open through its wall, with nothing in it: it gets a door, a board in the
doorway painted with its shutters' blue planks, two of them one over the
other (`with_door`).

The sailboat (`bay_sailboat`) came with its mast leaning from its bow to
the top of its rigging, its boom hanging in the air with no mast at its
end, and its mainsail furled under a blue cover on the boom, as asked. All
of its rigging above the boom is taken away, and it gets a mast standing
straight up from the boom's end, and a white mainsail and jib set on it
(`rigged`), as the engine's sailboats have.

The grand hotel (`tb_grand_hotel`) came with its round corner towers open
in places, the walls of their middle floors missing on their outer sides
and their balconies there hanging in the air: each tower gets a plain
round wall of its stone's colour just inside its own, which only shows
through those holes (`with_tower_walls`). The middle of its back came
with its windows only faintly carved, not painted: its texture there is painted over with three windows of its
wing, as seen from the back (`with_back_windows`).

The church (`bay_church`) came with its front open under its round
window, from side to side, its door painted on its back wall some 14 m
in, and the stone arch of its doorway standing on its own: it gets its
front wall back, in the white of its plaster, and a board just behind
the arch painted with what is seen through it, its door
(`with_church_front`).

The Ferris wheel (`tb_ferris_wheel`) came as a flat grey disc with its
spokes and most of its rim painted on it, which goes with what Meshy did
not paint (below): it gets a white rim and twenty spokes on each of its
faces, as thin tubes, from its hub out to its gondolas (`with_spokes`).
Its seventeen gondolas are split off as pieces of their own
(`tb_ferris_gondola_00` to `_16`, round from +X, `gondolas`), in the wheel's place, so
that the game can keep them hanging upright as the wheel turns.

Meshy's flat triangles it did not paint (their texture plain mid grey)
are taken away from every prop, as for Gold Mine's (`without_unpainted`),
but the stone hut, whose limestone is that grey (`PAINTED_GREY`).

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_bay.py NAME=PROP.glb [NAME=PROP.glb ...]
with the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py,
tools/import_trees.py, tools/import_space.py and tools/import_gold_mine.py
beside it.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
from import_gold_mine import SAMPLES, without_unpainted  # noqa: E402
from import_space import components  # noqa: E402
from import_trees import read_glb  # noqa: E402

SIZES = {
    # The lamp as tall as the engine's (7.6 m), the houses by their
    # height (the one of one floor's doorway then 2.3 m high; two floors,
    # and the town house's three), the lighthouse as Turbo
    # Bay's (La Bahía's is put smaller), the boats by their length.
    "bay_street_lamp": ("height", 7.6),
    "bay_house_a": ("height", 5.5),
    "bay_house_b": ("height", 8.5),
    "bay_house_c": ("height", 8.5),
    "bay_house_d": ("height", 11.0),
    "bay_lighthouse": ("height", 28.0),
    "bay_sailboat": ("length", 11.0),
    "bay_motor_yacht": ("length", 15.0),
    # Turbo Bay's seafront hotels by their height, and its date palm, on
    # the middle of its trunk's foot (it leans).
    "tb_hotel_a": ("height", 30.0),
    "tb_hotel_b": ("height", 24.0),
    "tb_hotel_c": ("height", 36.0),
    "bay_palm": ("height", 9.0, "foot"),
    # Its Belle Époque grand hotel as long as the engine's (74 m) and a
    # little more, with its terrace.
    "tb_grand_hotel": ("length", 80.0),
    # A mooring buoy a little taller than the list's 1.5 m, as the engine's
    # are seen from the road (2.4 m), the fishing boat by its length, and
    # the stone jetty by its length (its lamp at its far end, to -Z).
    "bay_buoy": ("height", 2.0),
    "bay_fishing_boat": ("length", 7.0),
    "bay_harbour_pier": ("length", 25.0),
    # The village church and windmill by their height, the café terrace by
    # its length, Turbo Bay's marina pontoon by its length, and its Ferris
    # wheel 30 m across, on a stand whose axle is then 19.4 m up (its
    # boarding platform 2.5 m up, under the wheel's lowest gondola as it goes round).
    "bay_church": ("height", 20.0),
    "bay_windmill": ("height", 10.0),
    "bay_cafe_terrace": ("length", 8.0),
    "tb_marina_pontoon": ("length", 30.0),
    "tb_ferris_wheel": ("height", 30.0),
    "tb_ferris_wheel_stand": ("height", 21.0),
    # The kiosk, the fountain and the stone hut by their height, the ferry
    # by its length, the intake tower by its height (put taller or shorter
    # to rise over its lake).
    "bay_kiosk": ("height", 3.5),
    "bay_fountain": ("height", 3.0),
    "bay_stone_hut": ("height", 4.0),
    "tb_ferry": ("length", 80.0),
    "tb_intake_tower": ("height", 20.0),
}

# Where the glass of each lantern is, in the prop's own units (its box
# from -0.5 to 0.5 along its longest side): the band of height it is in,
# and the colour it is painted (each channel's least, and red over blue by
# at least).
GLASS = {
    "bay_street_lamp": ("bay_lamp_glass", (0.24, 0.36), (0.6, 0.45, 0.0), 0.15),
    "bay_lighthouse": ("bay_lighthouse_glass", (0.19, 0.37), (0.75, 0.65, 0.0), 0.1),
}

# The house's doorway, inside its frame, and the shutter of its right
# window, as they stand in its front (x, y in its own units); how far
# forward the door stands in it (z), just behind the frame.
DOORWAY = ((-0.205, -0.435), (0.0, -0.03))
DOOR_DEPTH = 0.295
SHUTTER = ((0.172, -0.222), (0.307, -0.066))

# The sailboat's rig (its own units: its bow to -X, up +Y): where the mast
# stands on its deck, under the boom's forward end, and how high it goes;
# the mainsail's foot along the boom to its clew; the jib's tack at the
# bow, its head on the mast and its clew by the mast's foot.
MAST_FOOT = np.array([-0.008, -0.30, 0.0])
MAST_TOP = 0.47
MAST_RADIUS = 0.005
MAINSAIL = (np.array([-0.004, -0.205, 0.0]), np.array([-0.004, 0.445, 0.0]), np.array([0.315, -0.205, 0.0]))
JIB = (np.array([-0.372, -0.285, 0.0]), np.array([-0.012, 0.39, 0.0]), np.array([-0.07, -0.255, 0.0]))
# How far the sails belly out to one side, as the wind fills them.
BELLY = 0.018


def texels(color, uvs, triangles):
    """The colour of the texture at each of `SAMPLES`' points of each
    triangle."""
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    height, width = image.shape[:2]
    points = np.einsum("sk,tkc->tsc", SAMPLES, uvs[triangles])
    rows = (np.clip(points[..., 1], 0.0, 1.0) * (height - 1)).astype(int)
    columns = (np.clip(points[..., 0], 0.0, 1.0) * (width - 1)).astype(int)
    return image[rows, columns]


def glass(name):
    """The piece and its lantern's glass, apart, so that the game can
    light the glass: the triangles in the band of height `GLASS` says,
    painted its colour at a fifth of the points looked at or more."""

    def split(positions, uvs, indices, color):
        piece, (low, high), least, warm = GLASS[name]
        triangles = indices.reshape(-1, 3)
        seen = texels(color, uvs, triangles)
        painted = (seen >= np.array(least)).all(axis=-1) & (seen[..., 0] - seen[..., 2] >= warm)
        middle = positions[triangles].mean(axis=1)[:, 1]
        lit = (painted.mean(axis=1) >= 0.2) & (middle > low) & (middle < high)
        return [(name, triangles[~lit].ravel()), (piece, triangles[lit].ravel())]

    return split


def front_raster(positions, uvs, triangles, image, rect, scale):
    """The front of the mesh (seen from +Z) within `rect`, `scale` pixels a
    unit: each pixel's colour from the texture (`image`), the nearest
    triangle's."""
    (left, bottom), (right, top) = rect
    width, height = int((right - left) * scale) + 1, int((top - bottom) * scale) + 1
    out = np.zeros((height, width, 3))
    depth = np.full((height, width), -np.inf)
    rows_t, columns_t = image.shape[:2]
    for corners in triangles:
        p, uv = positions[corners], uvs[corners]
        xs, ys = (p[:, 0] - left) * scale, (top - p[:, 1]) * scale
        x0, x1 = max(int(xs.min()), 0), min(int(xs.max()) + 1, width)
        y0, y1 = max(int(ys.min()), 0), min(int(ys.max()) + 1, height)
        if x0 >= x1 or y0 >= y1:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
        area = (ys[1] - ys[2]) * (xs[0] - xs[2]) + (xs[2] - xs[1]) * (ys[0] - ys[2])
        if abs(area) < 1e-12:
            continue
        w0 = ((ys[1] - ys[2]) * (gx - xs[2]) + (xs[2] - xs[1]) * (gy - ys[2])) / area
        w1 = ((ys[2] - ys[0]) * (gx - xs[2]) + (xs[0] - xs[2]) * (gy - ys[2])) / area
        w2 = 1.0 - w0 - w1
        inside = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        z = w0 * p[0, 2] + w1 * p[1, 2] + w2 * p[2, 2]
        nearer = inside & (z > depth[y0:y1, x0:x1])
        if not nearer.any():
            continue
        u = w0 * uv[0, 0] + w1 * uv[1, 0] + w2 * uv[2, 0]
        v = w0 * uv[0, 1] + w1 * uv[1, 1] + w2 * uv[2, 1]
        seen = image[
            (np.clip(v, 0, 1) * (rows_t - 1)).astype(int),
            (np.clip(u, 0, 1) * (columns_t - 1)).astype(int),
        ]
        depth[y0:y1, x0:x1][nearer] = z[nearer]
        out[y0:y1, x0:x1][nearer] = seen[nearer]
    return out


def free_block(uvs, indices, size, shape):
    """A block of the texture (`size`, in texels) that no triangle uses,
    `shape` (columns, rows) texels big: its top left texel. Looked for on
    a grid of eight texels."""
    step = 8
    columns, rows = size[0] // step, size[1] // step
    used = np.zeros((rows, columns), dtype=bool)
    for corners in uvs[indices.reshape(-1, 3)]:
        us, vs = corners[:, 0] * (columns - 1), corners[:, 1] * (rows - 1)
        # Its box, a cell wider: enough for the few big triangles there are.
        used[
            max(int(vs.min()) - 1, 0) : min(int(vs.max()) + 2, rows),
            max(int(us.min()) - 1, 0) : min(int(us.max()) + 2, columns),
        ] = True
    width, height = -(-shape[0] // step) + 1, -(-shape[1] // step) + 1
    for row in range(rows - height):
        for column in range(columns - width):
            if not used[row : row + height, column : column + width].any():
                return (column + 1) * step, (row + 1) * step
    raise SystemExit("no room in the texture for the door")


def with_door(prop):
    """The house with a door in its doorway, which Meshy left open through
    its wall: a board just behind the doorway's frame (`DOORWAY`, `DOOR_DEPTH`)
    painted with the right window's shutter (`SHUTTER`) twice, one over
    the other, in a corner of the texture nothing else uses."""
    positions, normals, uvs, indices, color = prop
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    triangles = indices.reshape(-1, 3)
    front = triangles[positions[triangles].mean(axis=1)[:, 2] > 0.0]
    shutter = front_raster(positions, uvs, front, image, SHUTTER, 400.0)
    door = np.vstack([shutter, shutter])
    shape = (96, 192)
    left, top = free_block(uvs, indices, color.size, shape)
    painted = color.convert("RGB")
    board = Image.fromarray((door * 255.0).round().astype(np.uint8)).resize(shape, Image.LANCZOS)
    painted.paste(board, (left, top))
    width, height = color.size
    (x0, y0), (x1, y1) = DOORWAY
    corners = np.array([[x0, y1, DOOR_DEPTH], [x1, y1, DOOR_DEPTH], [x1, y0, DOOR_DEPTH], [x0, y0, DOOR_DEPTH]])
    inset = 1.0
    texel = np.array(
        [
            [left + inset, top + inset],
            [left + shape[0] - inset, top + inset],
            [left + shape[0] - inset, top + shape[1] - inset],
            [left + inset, top + shape[1] - inset],
        ]
    ) / np.array([width - 1, height - 1])
    start = len(positions)
    faces = np.array([0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6]) + start
    return (
        np.vstack([positions, corners, corners]),
        np.vstack([normals, np.tile([0.0, 0.0, 1.0], (4, 1)), np.tile([0.0, 0.0, -1.0], (4, 1))]),
        np.vstack([uvs, texel, texel]),
        np.concatenate([indices, faces.astype(np.uint32)]),
        painted,
    )


def with_mesh(prop, positions, normals, triangles, uv):
    """The prop with more triangles, all of them on the texel `uv`."""
    old_positions, old_normals, old_uvs, old_indices, color = prop
    start = len(old_positions)
    return (
        np.vstack([old_positions, positions]),
        np.vstack([old_normals, normals]),
        np.vstack([old_uvs, np.tile(uv, (len(positions), 1))]),
        np.concatenate([old_indices, (np.asarray(triangles) + start).ravel().astype(np.uint32)]),
        color,
    )


def mast():
    """A six-sided pole from `MAST_FOOT` up to `MAST_TOP`, a little
    thinner at its top."""
    angles = np.arange(6) * np.pi / 3.0
    ring = np.stack([np.cos(angles), np.zeros(6), np.sin(angles)], axis=1)
    bottom = MAST_FOOT + ring * MAST_RADIUS
    top = np.array([MAST_FOOT[0], MAST_TOP, MAST_FOOT[2]]) + ring * MAST_RADIUS * 0.6
    positions = np.vstack([bottom, top])
    normals = np.vstack([ring, ring])
    triangles = []
    for k in range(6):
        a, b = k, (k + 1) % 6
        triangles += [(a, 6 + b, b), (a, 6 + a, 6 + b)]
    return positions, normals, triangles


def sail(tack, head, clew, steps=6):
    """A sail between its three corners, bellied out to +Z most in the
    middle of its foot and not at all at its edges: both its faces."""
    positions = []
    grid = {}
    for row in range(steps + 1):
        s = row / steps
        luff = tack + (head - tack) * s
        leech = clew + (head - clew) * s
        for column in range(steps + 1 - row):
            r = column / max(steps - row, 1) if row < steps else 0.0
            point = luff + (leech - luff) * r
            point = point + np.array([0.0, 0.0, BELLY * (1.0 - s) * np.sin(np.pi * r)])
            grid[row, column] = len(positions)
            positions.append(point)
    triangles = []
    for row in range(steps):
        for column in range(steps - row):
            a, b, c = grid[row, column], grid[row, column + 1], grid[row + 1, column]
            triangles.append((a, b, c))
            if column + 1 < steps - row:
                triangles.append((b, grid[row + 1, column + 1], c))
    positions = np.array(positions)
    normal = np.cross(head - tack, clew - tack)
    normal /= np.linalg.norm(normal)
    count = len(positions)
    both = np.vstack([positions, positions])
    normals = np.vstack([np.tile(normal, (count, 1)), np.tile(-normal, (count, 1))])
    back = [(a + count, c + count, b + count) for a, b, c in triangles]
    return both, normals, triangles + back


def rigged(prop):
    """The sailboat without all it had above its boom, with a mast and
    two sails of the white of its hull (see the top)."""
    positions, normals, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    rigging = np.zeros(len(triangles), dtype=bool)
    for piece in np.unique(pieces):
        mask = pieces == piece
        if positions[np.unique(triangles[mask])][:, 1].max() > -0.2:
            rigging |= mask
    kept = triangles[~rigging]
    seen = texels(color, uvs, kept).mean(axis=1)
    white = uvs[kept[np.argmax(seen.min(axis=1))]].mean(axis=0)
    boom = kept[positions[kept].mean(axis=1)[:, 1] > -0.24]
    grey = uvs[boom[0]].mean(axis=0)
    prop = (positions, normals, uvs, kept.ravel(), color)
    prop = with_mesh(prop, *mast(), grey)
    prop = with_mesh(prop, *sail(*MAINSAIL), white)
    return with_mesh(prop, *sail(*JIB), white)


# The grand hotel's corner towers, in its own units: the middle of each
# (x, z), the radius of the wall put inside theirs (a little less than
# their 0.058), and the height it goes from and to (their dome starts
# at 0.07).
TOWERS = ((-0.401, 0.021), (0.401, 0.021))
TOWER_RADIUS = 0.055
TOWER_HEIGHT = (-0.19, 0.075)


def tower_wall(middle, segments=24):
    """A round wall of `TOWER_RADIUS` round `middle`, through
    `TOWER_HEIGHT`: both its faces."""
    angles = np.arange(segments) * 2.0 * np.pi / segments
    ring = np.stack([np.cos(angles), np.zeros(segments), np.sin(angles)], axis=1)
    centre = np.array([middle[0], 0.0, middle[1]])
    low, high = TOWER_HEIGHT
    bottom = centre + ring * TOWER_RADIUS + [0.0, low, 0.0]
    top = centre + ring * TOWER_RADIUS + [0.0, high, 0.0]
    positions = np.vstack([bottom, top, bottom, top])
    normals = np.vstack([ring, ring, -ring, -ring])
    triangles = []
    inner = 2 * segments
    for k in range(segments):
        a, b = k, (k + 1) % segments
        triangles += [(a, segments + b, b), (a, segments + a, segments + b)]
        triangles += [(inner + a, inner + b, inner + segments + b)]
        triangles += [(inner + a, inner + segments + b, inner + segments + a)]
    return positions, normals, triangles


def with_tower_walls(prop):
    """The grand hotel with its towers' holes walled (see the top): the
    wall on the texel of the towers' own wall the most like their stone,
    a pale warm sand."""
    positions, normals, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    middles = positions[triangles].mean(axis=1)
    near = np.zeros(len(triangles), dtype=bool)
    for x, z in TOWERS:
        radius = np.hypot(middles[:, 0] - x, middles[:, 2] - z)
        near |= (abs(radius - 0.058) < 0.004) & (middles[:, 1] > -0.14) & (middles[:, 1] < -0.1)
    seen = texels(color, uvs, triangles[near]).min(axis=1)
    sand = seen[:, 0] + seen[:, 1] * 0.5 - seen[:, 2] * 0.5
    stone = uvs[triangles[near][np.argmax(sand)]].mean(axis=0)
    for middle in TOWERS:
        prop = with_mesh(prop, *tower_wall(middle), stone)
    return prop


# The grand hotel's back, seen from -Z (x to the left turned round): the
# piece of its wing copied (three windows, on its three floors), where it
# is painted (the middle, whose windows are blank), and how far behind
# its wall is.
BACK_WING = ((0.10, -0.165), (0.296, 0.06))
BACK_MIDDLE = ((-0.104, -0.165), (0.104, 0.06))
BACK_DEPTH = 0.133


def with_back_windows(prop):
    """The grand hotel with windows on the middle of its back (see the
    top): the texture of the triangles there (none other shares it)
    painted over with its wing's `BACK_WING`, stretched to `BACK_MIDDLE`."""
    positions, normals, uvs, indices, color = prop
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    turned = positions * np.array([-1.0, 1.0, -1.0])
    triangles = indices.reshape(-1, 3)
    middles = turned[triangles].mean(axis=1)
    back = triangles[middles[:, 2] > 0.0]
    scale = 1000.0
    wing = front_raster(turned, uvs, back, image, BACK_WING, scale)
    (wing_left, wing_bottom), (wing_right, wing_top) = BACK_WING
    (left, bottom), (right, top) = BACK_MIDDLE
    blank = (
        (middles[:, 2] > BACK_DEPTH - 0.01)
        & (middles[:, 0] > left)
        & (middles[:, 0] < right)
        & (middles[:, 1] > bottom)
        & (middles[:, 1] < top)
    )
    height, width = image.shape[:2]
    painted = image.copy()
    for corners in triangles[blank]:
        p = turned[corners]
        q = uvs[corners] * np.array([width - 1, height - 1])
        x0, x1 = max(int(q[:, 0].min()), 0), min(int(q[:, 0].max()) + 2, width)
        y0, y1 = max(int(q[:, 1].min()), 0), min(int(q[:, 1].max()) + 2, height)
        gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
        area = (q[1, 1] - q[2, 1]) * (q[0, 0] - q[2, 0]) + (q[2, 0] - q[1, 0]) * (q[0, 1] - q[2, 1])
        if abs(area) < 1e-9:
            continue
        w0 = ((q[1, 1] - q[2, 1]) * (gx - q[2, 0]) + (q[2, 0] - q[1, 0]) * (gy - q[2, 1])) / area
        w1 = ((q[2, 1] - q[0, 1]) * (gx - q[2, 0]) + (q[0, 0] - q[2, 0]) * (gy - q[2, 1])) / area
        w2 = 1.0 - w0 - w1
        # A little over its edges: so that its seams take the new colour too.
        inside = (w0 >= -0.06) & (w1 >= -0.06) & (w2 >= -0.06)
        x = w0 * p[0, 0] + w1 * p[1, 0] + w2 * p[2, 0]
        y = w0 * p[0, 1] + w1 * p[1, 1] + w2 * p[2, 1]
        across = wing_left + (x - left) / (right - left) * (wing_right - wing_left)
        up = wing_bottom + (y - bottom) / (top - bottom) * (wing_top - wing_bottom)
        column = np.clip(((across - wing_left) * scale).astype(int), 0, wing.shape[1] - 1)
        row = np.clip(((wing_top - up) * scale).astype(int), 0, wing.shape[0] - 1)
        painted[y0:y1, x0:x1][inside] = wing[row, column][inside]
    color = Image.fromarray((painted * 255.0).round().astype(np.uint8))
    return positions, normals, uvs, indices, color


# The Ferris wheel, in its own units (its axle along Z through the
# origin): the radius of its rim, how far each of its two faces is from
# its middle, how thick its tubes are, and how many spokes.
WHEEL_RIM = 0.47
WHEEL_FACE = 0.03
WHEEL_TUBE = 0.005
WHEEL_SPOKES = 20
# How near the pieces of one gondola are to one another, at most.
GONDOLA_GAP = 0.06


def tube(start, end, radius, sides=6):
    """A six-sided tube from `start` to `end`, open at its ends."""
    start, end = np.asarray(start, float), np.asarray(end, float)
    axis = (end - start) / np.linalg.norm(end - start)
    side = np.cross(axis, [0.0, 0.0, 1.0])
    if np.linalg.norm(side) < 1e-6:
        side = np.cross(axis, [1.0, 0.0, 0.0])
    side /= np.linalg.norm(side)
    other = np.cross(axis, side)
    angles = np.arange(sides) * 2.0 * np.pi / sides
    ring = np.outer(np.cos(angles), side) + np.outer(np.sin(angles), other)
    positions = np.vstack([start + ring * radius, end + ring * radius])
    normals = np.vstack([ring, ring])
    triangles = []
    for k in range(sides):
        a, b = k, (k + 1) % sides
        triangles += [(a, b, sides + b), (a, sides + b, sides + a)]
    return positions, normals, triangles


def with_spokes(prop):
    """The Ferris wheel with its rim and spokes (see the top), on the
    whitest texel it has."""
    positions, normals, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    seen = texels(color, uvs, triangles).min(axis=1)
    white = uvs[triangles[np.argmax(seen.min(axis=1))]].mean(axis=0)
    rim = 60
    for face in (-WHEEL_FACE, WHEEL_FACE):
        for k in range(rim):
            a, b = (2.0 * np.pi * k / rim, 2.0 * np.pi * (k + 1) / rim)
            start = [WHEEL_RIM * np.cos(a), WHEEL_RIM * np.sin(a), face]
            end = [WHEEL_RIM * np.cos(b), WHEEL_RIM * np.sin(b), face]
            prop = with_mesh(prop, *tube(start, end, WHEEL_TUBE), white)
        for k in range(WHEEL_SPOKES):
            a = 2.0 * np.pi * (k + 0.5) / WHEEL_SPOKES
            end = [WHEEL_RIM * np.cos(a), WHEEL_RIM * np.sin(a), face]
            prop = with_mesh(prop, *tube([0.0, 0.0, face], end, WHEEL_TUBE), white)
    return prop


def gondolas(positions, uvs, indices, color):
    """The Ferris wheel and its gondolas apart (see the top): the small
    pieces out by its rim, gathered into gondolas where they are within
    `GONDOLA_GAP` of one another (a piece alone goes with the nearest
    gondola). Not the rim and spokes put on it (`with_spokes`), all of
    whose triangles are on one texel. Prints how many gondolas there are."""
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    corners_uv = uvs[triangles]
    added = (np.abs(corners_uv - corners_uv[:, :1]).max(axis=(1, 2)) == 0.0)
    small = []
    for piece in np.unique(pieces):
        mask = (pieces == piece) & ~added
        if not mask.any():
            continue
        corners = positions[np.unique(triangles[mask])]
        low, high = corners.min(axis=0), corners.max(axis=0)
        middle = (low + high) / 2.0
        if (high - low).max() < 0.15 and np.hypot(middle[0], middle[1]) > 0.33:
            small.append((mask, middle[:2]))
    middles = np.array([middle for _, middle in small])
    parent = list(range(len(small)))

    def root(x):
        while parent[x] != x:
            x = parent[x]
        return x

    for a in range(len(small)):
        for b in range(a + 1, len(small)):
            if np.linalg.norm(middles[a] - middles[b]) < GONDOLA_GAP:
                parent[root(a)] = root(b)
    groups = {}
    for a in range(len(small)):
        groups.setdefault(root(a), []).append(a)
    alone = [members for members in groups.values() if len(members) == 1]
    gathered = [members for members in groups.values() if len(members) > 1]
    for (a,) in alone:
        nearest = min(gathered, key=lambda members: np.linalg.norm(middles[members] - middles[a], axis=1).min())
        nearest.append(a)
    hung = np.zeros(len(triangles), dtype=bool)
    parts = []
    for k, members in enumerate(sorted(gathered, key=lambda members: np.arctan2(*middles[members].mean(axis=0)[::-1]))):
        mask = np.zeros(len(triangles), dtype=bool)
        for a in members:
            mask |= small[a][0]
        hung |= mask
        parts.append((f"tb_ferris_gondola_{k:02}", triangles[mask].ravel()))
    print(f"tb_ferris_wheel: {len(parts)} gondolas")
    return [("tb_ferris_wheel", triangles[~hung].ravel())] + parts


# The church's front, in its own units: where its wall is missing (as
# seen from +Z), how far forward its wall stands, where the arch of its
# doorway is, and a stretch of its wall that is still there, over the gap.
CHURCH_GAP = ((-0.225, -0.375), (0.225, -0.085))
CHURCH_FRONT = 0.462
CHURCH_ARCH = ((-0.105, -0.375), (0.075, -0.12))
CHURCH_PLASTER = ((-0.2, -0.09), (0.2, 0.0))


def board(prop, rect, depth, image_rect, shape):
    """The prop with a board over `rect` (seen from +Z), `depth` forward,
    painted with what was seen of the prop over `image_rect`, in a corner of
    its texture nothing else uses: both its faces."""
    positions, normals, uvs, indices, color = prop
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    triangles = indices.reshape(-1, 3)
    seen = front_raster(positions, uvs, triangles, image, image_rect, 400.0)
    left, top = free_block(uvs, indices, color.size, shape)
    painted = color.convert("RGB")
    painted.paste(Image.fromarray((seen * 255.0).round().astype(np.uint8)).resize(shape, Image.LANCZOS), (left, top))
    width, height = color.size
    (x0, y0), (x1, y1) = rect
    corners = np.array([[x0, y1, depth], [x1, y1, depth], [x1, y0, depth], [x0, y0, depth]])
    inset = 1.0
    texel = np.array(
        [
            [left + inset, top + inset],
            [left + shape[0] - inset, top + inset],
            [left + shape[0] - inset, top + shape[1] - inset],
            [left + inset, top + shape[1] - inset],
        ]
    ) / np.array([width - 1, height - 1])
    start = len(positions)
    faces = np.array([0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6]) + start
    return (
        np.vstack([positions, corners, corners]),
        np.vstack([normals, np.tile([0.0, 0.0, 1.0], (4, 1)), np.tile([0.0, 0.0, -1.0], (4, 1))]),
        np.vstack([uvs, texel, texel]),
        np.concatenate([indices, faces.astype(np.uint32)]),
        painted,
    )


def with_church_front(prop):
    """The church with its front wall back (see the top): a wall over
    `CHURCH_GAP`, `CHURCH_FRONT` forward, on the texel of its plaster at
    `CHURCH_PLASTER`; and a board over its doorway's arch, just behind the
    arch, painted with what is seen through the arch."""
    positions, normals, uvs, indices, color = prop
    triangles = indices.reshape(-1, 3)
    # The plaster's texel: the whitest of the front's triangles over the gap.
    (px0, py0), (px1, py1) = CHURCH_PLASTER
    middles = positions[triangles].mean(axis=1)
    wall = triangles[
        (middles[:, 2] > CHURCH_FRONT - 0.02)
        & (middles[:, 0] > px0)
        & (middles[:, 0] < px1)
        & (middles[:, 1] > py0)
        & (middles[:, 1] < py1)
    ]
    seen = texels(color, uvs, wall).min(axis=1).min(axis=1)
    plaster = uvs[wall[np.argmax(seen)]].mean(axis=0)
    # The arch's board first (what it shows is seen before the wall is put
    # back), then the wall.
    (ax0, ay0), (ax1, ay1) = CHURCH_ARCH
    prop = board(prop, CHURCH_ARCH, CHURCH_FRONT + 0.001, CHURCH_ARCH, (96, 128))
    (x0, y0), (x1, y1) = CHURCH_GAP
    wall = [((x0, y0), (ax0, y1)), ((ax1, y0), (x1, y1)), ((ax0, ay1), (ax1, y1))]
    for (left, bottom), (right, top) in wall:
        quad = np.array([[left, top, CHURCH_FRONT], [right, top, CHURCH_FRONT], [right, bottom, CHURCH_FRONT], [left, bottom, CHURCH_FRONT]])
        prop = with_mesh(
            prop,
            np.vstack([quad, quad]),
            np.vstack([np.tile([0.0, 0.0, 1.0], (4, 1)), np.tile([0.0, 0.0, -1.0], (4, 1))]),
            [(0, 1, 2), (0, 2, 3), (4, 6, 5), (4, 7, 6)],
            plaster,
        )
    return prop


# Props whose own colour is Meshy's mid grey (the stone hut's limestone),
# from which no triangle is taken away as unpainted.
PAINTED_GREY = {"bay_stone_hut"}


def mend(name, prop):
    """The prop as read, mended where it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    if name not in PAINTED_GREY:
        indices = without_unpainted(uvs, indices, color)
    prop = (positions, normals, uvs, indices, color)
    if name == "bay_house_a":
        prop = with_door(prop)
    if name == "bay_sailboat":
        prop = rigged(prop)
    if name == "tb_ferris_wheel":
        prop = with_spokes(prop)
    if name == "bay_church":
        prop = with_church_front(prop)
    if name == "tb_grand_hotel":
        prop = with_back_windows(with_tower_walls(prop))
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
    import_props.PARTS = {name: glass(name) for name in GLASS}
    import_props.PARTS["tb_ferris_wheel"] = gondolas
    import_props.OUT = import_props.ROOT / "assets" / "models" / "bay"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
