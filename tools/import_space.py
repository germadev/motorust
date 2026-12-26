#!/usr/bin/env python3
"""Prepares Space Station's props, made with Meshy, for the game: the rocket
on its pad, the observatory, the biodome, the rover and the solar array
(see `docs/space-station-props.md`), to take the place of what
`src/game/space.rs` builds out of boxes, cylinders and spheres.

Reads one GLB per prop (a single textured mesh, remeshed to triangles, its
front to +Z, up along +Y) and writes to `assets/models/space_station/`
what the game loads, as `tools/import_props.py` does for Ghost Island,
whose code it runs with its own sizes (`SIZES`): `props.bin`, every prop
as a piece named after it, centred on the origin with its lowest point on
the ground, facing +Z; and `color.jpg`, their colour textures together, in
a grid.

The radio dish's reflector (`ss_dish_reflector`) turns on its mount
(`ss_dish_mount`): it is mended to turn (`mended_reflector`). Meshy made
it tilted, its axis 31 degrees off the horizontal, its receiver held off
to one side on two bent struts, and its white face blotched with grey. It
is turned so that its face looks along -Z (as the dishes the game built
did: the game tilts it up to the sky) and its elevation axle, across its
back, lies along X; its receiver cabin moved onto its axis, its two struts
replaced by four straight ones from its rim; its face painted plain
white. Where its axle is, in the game's metres from the piece's origin,
is printed, for `src/game/space.rs` (`DISH_PIVOT`). The mount's bearings,
where the yoke's arms hold that axle, are printed too (`DISH_BEARING`).

The station arch (`ss_station_arch`) is sized by the road under it: its
legs' inner faces as far from its middle as the code's arches' were.

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_space.py NAME=PROP.glb [NAME=PROP.glb ...] with
the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py and
tools/import_trees.py beside it.
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_props  # noqa: E402
from import_trees import read_glb  # noqa: E402

SIZES = {
    # The space center, on the Earth: by the launch tower's height.
    "ss_launchpad": ("height", 62.0),
    "ss_observatory": ("height", 24.0),
    # The lunar colony. The biodome by its longest side, its airlock
    # included, so that the dome is 14 m across.
    "ss_biodome": ("length", 17.5),
    "ss_rover": ("length", 6.0),
    "ss_solar_array": ("length", 14.0),
    # The radio telescopes on the Earth's hills: the mount by its height,
    # the reflector by its dish's width (its axle's length).
    "ss_dish_mount": ("height", 16.0),
    "ss_dish_reflector": ("length", 27.0),
    # Over the road: its legs' inner faces 14.3 m from its middle (the
    # road's walls 11.5 m), at Meshy's proportions (16 m clear under it).
    "ss_station_arch": ("opening", 14.3, None),
    # The lunar colony's habitats.
    "ss_habitat_tower": ("height", 22.0),
    "ss_habitat_modules": ("length", 30.0),
    "ss_lander": ("height", 9.0),
    "ss_landing_pad": ("length", 30.0),
    "ss_mining_rig": ("height", 15.0),
    "ss_cargo_pods": ("height", 5.0),
    # The space center's: the assembly building seen from all the Earth's
    # stretch, mission control by its length (40 m: 18 m high at Meshy's
    # proportions, rather than the list's 50 m and 14 m), the crawler, the
    # fuel tanks and the communications mast.
    "ss_assembly_building": ("height", 110.0),
    "ss_mission_control": ("length", 40.0),
    "ss_crawler": ("length", 40.0),
    "ss_fuel_tanks": ("height", 18.0),
    "ss_comm_mast": ("height", 30.0),
    # High in the sky over both realms.
    "ss_orbital_station": ("length", 300.0),
    # The lunar boulders.
    "ss_boulder_a": ("height", 4.0),
    "ss_boulder_b": ("length", 7.0),
    "ss_boulder_c": ("height", 4.0),
}
# The shell behind the reflector's face that closes its holes: its rings
# and its segments, and how far behind the face it lies (in times the
# dish's width; its back half as far again, apart from its front).
SHELL_RINGS = 10
SHELL_SEGMENTS = 32
SHELL_BEHIND = 0.004
# The reflector's struts: how many, and how thick (in times its width).
STRUTS = 4
STRUT_WIDTH = 0.012
# How light (0..1, the mean of its channels) and how grey (its channels
# apart, at most) a texel of the reflector's face is when it is face.
FACE_LIGHT = 0.45
FACE_GREY = 0.12


def components(positions, indices):
    """Each triangle's piece: the triangles that share corners (by their
    positions, Meshy's vertices split at its texture's seams)."""
    triangles = indices.reshape(-1, 3)
    _, welded = np.unique(np.round(positions, 4), axis=0, return_inverse=True)
    welded = welded.ravel()
    parent = np.arange(welded.max() + 1)

    def root(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for a, b, c in welded[triangles]:
        for x, y in ((a, b), (b, c)):
            rx, ry = root(x), root(y)
            if rx != ry:
                parent[rx] = ry
    return np.array([root(x) for x in welded[triangles[:, 0]]])


def plain_texel(color, target):
    """The uv of the middle of the evenest patch of `color` nearest the
    colour `target` (rgb, 0..1)."""
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    height, width = image.shape[:2]
    k = 8
    blocks = image[: height // k * k, : width // k * k].reshape(height // k, k, width // k, k, 3)
    mean = blocks.mean(axis=(1, 3))
    spread = blocks.std(axis=(1, 3)).max(axis=2)
    score = np.linalg.norm(mean - target, axis=2) + 4.0 * spread
    row, column = np.unravel_index(score.argmin(), score.shape)
    return np.array([(column * k + k / 2) / width, (row * k + k / 2) / height])


def texel_colors(uvs, color):
    """The colour of `color` at each of `uvs` (rgb, 0..1)."""
    image = np.asarray(color.convert("RGB"), dtype=np.float64) / 255.0
    height, width = image.shape[:2]
    x = (uvs[:, 0] * (width - 1)).round().astype(int).clip(0, width - 1)
    y = (uvs[:, 1] * (height - 1)).round().astype(int).clip(0, height - 1)
    return image[y, x]


def beam(start, end, width, uv):
    """A closed square beam from `start` to `end`, `width` thick, all of
    it the texel `uv`: positions, normals, uvs and indices."""
    along = end - start
    along = along / np.linalg.norm(along)
    side = np.cross(along, [0.0, 1.0, 0.0])
    if np.linalg.norm(side) < 1e-6:
        side = np.cross(along, [1.0, 0.0, 0.0])
    side = side / np.linalg.norm(side) * width / 2.0
    up = np.cross(side, along)
    up = up / np.linalg.norm(up) * width / 2.0
    corners = [side + up, -side + up, -side - up, side - up]
    positions, normals, indices = [], [], []
    for k in range(4):
        a, b = corners[k], corners[(k + 1) % 4]
        normal = (a + b) / np.linalg.norm(a + b)
        base = len(positions)
        positions += [start + a, start + b, end + b, end + a]
        normals += [normal] * 4
        # Facing out: the quad's corners counter-clockwise seen from outside.
        indices += [base, base + 2, base + 1, base, base + 3, base + 2]
    for cap, sign in ((start, -1.0), (end, 1.0)):
        base = len(positions)
        positions += [cap + c for c in corners]
        normals += [along * sign] * 4
        if sign > 0:
            indices += [base, base + 1, base + 2, base, base + 2, base + 3]
        else:
            indices += [base, base + 2, base + 1, base, base + 3, base + 2]
    count = len(positions)
    return (
        np.array(positions),
        np.array(normals),
        np.tile(uv, (count, 1)),
        np.array(indices, dtype=np.uint32),
    )


def shell(centre, axis, across, rim, bottom, curve, front_uv, back_uv):
    """A paraboloid, `bottom + curve * r * r` along `axis` from `centre` at
    each distance r from it, out to `rim`: its front (towards `axis`) on
    `front_uv`, its back on `back_uv` (either left out if None)."""
    up = np.cross(axis, across)
    positions, normals, uvs, indices = [], [], [], []
    for side, uv in ((1.0, front_uv), (-1.0, back_uv)):
        if uv is None:
            continue
        base = len(positions)
        for ring in range(SHELL_RINGS + 1):
            r = rim * ring / SHELL_RINGS
            for segment in range(SHELL_SEGMENTS):
                angle = 2.0 * np.pi * segment / SHELL_SEGMENTS
                way = np.cos(angle) * across + np.sin(angle) * up
                positions.append(centre + way * r + axis * (bottom + curve * r * r))
                normal = axis - way * 2.0 * curve * r
                normals.append(side * normal / np.linalg.norm(normal))
                uvs.append(uv)
        for ring in range(SHELL_RINGS):
            for segment in range(SHELL_SEGMENTS):
                a = base + ring * SHELL_SEGMENTS + segment
                b = base + ring * SHELL_SEGMENTS + (segment + 1) % SHELL_SEGMENTS
                c, d = a + SHELL_SEGMENTS, b + SHELL_SEGMENTS
                if side > 0:
                    indices += [a, b, d, a, d, c]
                else:
                    indices += [a, d, b, a, c, d]
    return (
        np.array(positions),
        np.array(normals),
        np.array(uvs),
        np.array(indices, dtype=np.uint32),
    )


def mended_reflector(positions, normals, uvs, indices, color):
    """The reflector turned to face -Z with its axle along X, its receiver
    on its axis on four straight struts, its face plain white (see the
    top); and where its axle's middle is, in its own units."""
    triangles = indices.reshape(-1, 3)
    pieces = components(positions, indices)
    names, counts = np.unique(pieces, return_counts=True)
    dish = pieces == names[counts.argmax()]
    corners = np.unique(positions[triangles[dish]].reshape(-1, 3), axis=0)
    # Its axis: the way its dish is thinnest; towards its face, the side
    # its rim is, the wider of its two ends.
    middle = corners.mean(axis=0)
    _, ways = np.linalg.eigh(np.cov((corners - middle).T))
    axis = ways[:, 0]
    height = (corners - middle) @ axis

    def spread(band):
        points = corners[band]
        return np.linalg.norm(points - points.mean(axis=0), axis=1).max()

    if spread(height < height.min() + 0.04) > spread(height > height.max() - 0.04):
        axis, height = -axis, -height
    rim_band = height > height.max() - 0.04
    centre = corners[rim_band].mean(axis=0)
    height = (corners - centre) @ axis
    radius = np.linalg.norm((corners - centre) - np.outer(height, axis), axis=1)
    rim = np.median(radius[rim_band])
    # Its face: the front of its dish, as high as it is at each distance
    # from its axis, fitted with a paraboloid.
    rings = np.linspace(0.05 * rim, 0.92 * rim, 12)
    middles, highs = [], []
    for low, high in zip(rings[:-1], rings[1:]):
        ring = (radius >= low) & (radius < high)
        if ring.sum() > 3:
            middles.append((low + high) / 2.0)
            highs.append(np.percentile(height[ring], 95))
    curve, bottom = np.polyfit(np.square(middles), highs, 1)

    def frame(points):
        h = (points - centre) @ axis
        return h, np.linalg.norm((points - centre) - np.outer(h, axis), axis=1)

    # Its axle: across it (its dish is symmetric about the plane through
    # its axis and its up), the way the axle's two hubs lie apart.
    across = ways[:, 1] if abs(ways[2, 1]) > abs(ways[2, 2]) else ways[:, 2]
    across = across - axis * (across @ axis)
    across /= np.linalg.norm(across)
    keep = np.ones(len(triangles), dtype=bool)
    cabin = []
    hubs = []
    for name in names:
        piece = pieces == name
        if name == names[counts.argmax()]:
            continue
        points = positions[triangles[piece]].reshape(-1, 3)
        h, r = frame(points)
        if h.max() > height.max() + 0.05 and np.ptp(points, axis=0).max() > 0.25:
            keep[piece] = False  # A strut.
        elif h.min() > height.max() + 0.05:
            cabin.append(piece)
        elif h.max() < height.max():
            hubs.append((piece.sum(), points.mean(axis=0)))
    # The receiver's cabin onto the axis, as far out as it was.
    moved = positions.copy()
    cabin_corners = np.unique(triangles[np.any(cabin, axis=0)]) if cabin else np.array([], int)
    if len(cabin_corners):
        points = positions[cabin_corners]
        h = (points - centre) @ axis
        off = (points - centre) - np.outer(h, axis)
        moved[cabin_corners] -= off.mean(axis=0)
        cabin_middle = moved[cabin_corners].mean(axis=0)
        cabin_reach = np.linalg.norm(
            (moved[cabin_corners] - cabin_middle) - np.outer((moved[cabin_corners] - cabin_middle) @ axis, axis),
            axis=1,
        ).max()
    # Its face plain white: the face's triangles on corners of their own
    # (their corners are shared with the dish's back and rim), all of them
    # on a white texel.
    face_uv = plain_texel(color, np.array([0.92, 0.92, 0.92]))
    texels = texel_colors(uvs, color)
    on_face = np.zeros(len(triangles), dtype=bool)
    for k, triangle in enumerate(triangles):
        if not dish[k]:
            continue
        h, r = frame(positions[triangle])
        looks = normals[triangle].mean(axis=0) @ axis
        colour = texels[triangle]
        light = colour.mean() > FACE_LIGHT and np.ptp(colour, axis=1).max() < FACE_GREY
        on_face[k] = looks > 0.3 and np.all(h > bottom + curve * r * r - 0.03) and light
    # The shell fitted to the face's lowest at each distance from the axis.
    face_corners = positions[np.unique(triangles[dish & on_face])]
    h, r = frame(face_corners)
    middles, lows = [], []
    for low, high in zip(rings[:-1], rings[1:]):
        ring = (r >= low) & (r < high)
        if ring.sum() > 3:
            middles.append((low + high) / 2.0)
            lows.append(np.percentile(h[ring], 5))
    if len(lows) > 2:
        curve, bottom = np.polyfit(np.square(middles), lows, 1)
    face = triangles[keep & on_face]
    rest = triangles[keep & ~on_face]
    face_positions = moved[face.ravel()]
    face_normals = normals[face.ravel()]
    face_uvs = np.tile(face_uv, (len(face_positions), 1))
    # Four straight struts from the rim to the cabin.
    up = np.cross(across, axis)
    strut_uv = plain_texel(color, np.array([0.8, 0.8, 0.8]))
    behind = SHELL_BEHIND * 2.0 * rim
    # Its back the gold of the dish's back, where it shows through it.
    back_uv = plain_texel(color, np.array([0.85, 0.6, 0.15]))
    parts = [
        shell(centre - axis * behind, axis, across, rim, bottom, curve, face_uv, None),
        shell(centre - axis * behind * 1.5, axis, across, rim, bottom, curve, None, back_uv),
        (moved, normals, uvs, rest.ravel()),
        (face_positions, face_normals, face_uvs, np.arange(len(face_positions), dtype=np.uint32)),
    ]
    width = STRUT_WIDTH * 2.0 * rim
    if len(cabin_corners):
        for k in range(STRUTS):
            angle = np.pi / 4.0 + k * 2.0 * np.pi / STRUTS
            way = np.cos(angle) * across + np.sin(angle) * up
            start = centre + way * rim * 0.95
            end = cabin_middle + way * cabin_reach * 0.5
            parts.append(beam(start, end, width, strut_uv))
    # Together, each part's indices after the corners before it.
    all_positions, all_normals, all_uvs, all_indices = [], [], [], []
    count = 0
    for p, n, u, i in parts:
        all_positions.append(p)
        all_normals.append(n)
        all_uvs.append(u)
        all_indices.append(i + count)
        count += len(p)
    positions = np.concatenate(all_positions)
    normals = np.concatenate(all_normals)
    uvs = np.concatenate(all_uvs)
    indices = np.concatenate(all_indices).astype(np.uint32)
    # The axle's middle: between its biggest pair of hubs.
    hubs.sort(key=lambda hub: -hub[0])
    pivot = (hubs[0][1] + hubs[1][1]) / 2.0 if len(hubs) > 1 else centre
    # Turned: the axis to -Z, the axle to X.
    turn = np.stack([across, np.cross(-axis, across), -axis])
    positions = positions @ turn.T
    normals = normals @ turn.T
    pivot = turn @ pivot
    return positions, normals, uvs, indices, pivot


def place_of(name, positions, point):
    """Where `point` (in the piece's own units) is in the game, from the
    piece's origin, as `import_props.place` puts it (m)."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    size = SIZES[name]
    if size[0] == "height":
        scale = size[1] / (high[1] - low[1])
    else:
        scale = size[1] / max(high[0] - low[0], high[2] - low[2])
    centre = np.array([(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0])
    return (point - centre) * scale


def bearings(positions):
    """Where the mount's yoke holds the reflector's axle: the middle of its
    arms' tops, between a tenth and a twentieth from its top."""
    low, high = positions.min(axis=0), positions.max(axis=0)
    height = high[1] - low[1]
    top = positions[(positions[:, 1] > high[1] - 0.12 * height) & (positions[:, 1] < high[1] - 0.04 * height)]
    return np.array([(low[0] + high[0]) / 2.0, top[:, 1].mean(), top[:, 2].mean()])


def mend(name, prop):
    """The prop as read, mended where it needs it (see the top)."""
    positions, normals, uvs, indices, color = prop
    if name == "ss_dish_reflector":
        positions, normals, uvs, indices, pivot = mended_reflector(positions, normals, uvs, indices, color)
        x, y, z = place_of(name, positions, pivot)
        print(f"{name}: its axle's middle at ({x:.2f}, {y:.2f}, {z:.2f}) m (DISH_PIVOT)")
    if name == "ss_dish_mount":
        x, y, z = place_of(name, positions, bearings(positions))
        print(f"{name}: its bearings at ({x:.2f}, {y:.2f}, {z:.2f}) m (DISH_BEARING)")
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
    import_props.OUT = import_props.ROOT / "assets" / "models" / "space_station"
    import_props.CELL = 512
    import_props.COLUMNS = 5
    import_props.__doc__ = __doc__
    import_props.main()


if __name__ == "__main__":
    main()
