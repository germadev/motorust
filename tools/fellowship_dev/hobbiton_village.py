"""Hobbiton's hamlets on Fellowship Road: where its hobbit holes, their
doorsteps, the lanes past their gates and what stands about its green go, by
the ground as it is; written into `assets/circuits/fellowship_road.ron`
(see `RECORD/2026-12-28.hobbiton-hamlets.WIP.md`).

    python3 tools/fellowship_dev/hobbiton_village.py GROUND.csv [MAP.png]

GROUND.csv holds the ground without the holes' doorsteps, on a grid of 3 m:
lines of `x,z,height,distance to the road`, by z and then by x (taken with a
temporary probe from the game's own `Terrain`). Needs numpy; Pillow for the
map.

A hole is given by the hill it is dug into, the way it looks out from the
hill's middle (degrees, 0 east and 90 south) and how high its doorstep is;
it stands where the hill is `DUG` m higher than that, so that the turf of the
hill comes down to its eaves. The lanes go by the gates of the holes named,
`GATE` m before their doors, and by the places given.
"""
import math, re, sys
from pathlib import Path
import numpy as np

DUG, GATE, SCALE = 2.9, 13.8, 1.65
RON = Path(__file__).parents[2] / "assets/circuits/fellowship_road.ron"
HILL, KNOLL, BYWATER = (184.7, -517.5), (440.0, -470.0), (320.6, -711.3)
# name: hill, way (degrees), doorstep (m), door, turned from the hill's way.
HOLES = {
    # Round the foot of the hill, most of them towards the riders coming down
    # to the bridge, who see them across the water.
    "green": (HILL, 48, 2.6, "Blue", 0),
    "pond": (HILL, 61, 2.4, "Green", 0),
    "west": (HILL, 74, 2.4, "Red", 4),
    "water": (HILL, 87, 2.4, "Yellow", 4),
    "shore": (HILL, 100, 2.6, "Blue", 4),
    "mill": (HILL, 113, 2.8, "Green", 0),
    # Over them, on the row up the hill.
    "row1": (HILL, 54.5, 17.5, "Green", 0),
    "row2": (HILL, 67.5, 17.5, "Yellow", 0),
    "row3": (HILL, 80.5, 17.5, "Red", 0),
    "row4": (HILL, 93.5, 17.5, "Blue", 0),
    # On the other side of the road.
    "knoll1": (KNOLL, 200, 9.0, "Blue", 0),
    "knoll2": (KNOLL, 178, 8.5, "Green", 0),
    "knoll3": (KNOLL, 156, 8.0, "Red", 0),
    "knoll4": (KNOLL, 134, 7.5, "Yellow", 0),
    # Past the Green Dragon, to the right of it for the riders to see them.
    "dragon1": (BYWATER, 86, 7.5, "Red", 8),
    "dragon2": (BYWATER, 73, 9.5, "Blue", 14),
    "east": (BYWATER, 82, 19.0, "Yellow", 10),
}
LANES = [
    # From the mill past the gates by the water, and on to the road by the
    # Dragon.
    [(100.7, -404.0), "mill", "shore", "water", "west", "pond", "green", (279.0, -478.0), (277.0, -498.0),
     (279.0, -519.0), (285.0, -536.0), (302.0, -550.0), "dragon1", "dragon2",
     (398.0, -594.0), (442.4, -597.0)],
    # Up the hill and along the row.
    [(279.0, -478.0), (268.0, -482.0), (257.0, -474.0), "row1", "row2", "row3", "row4"],
    # Along the knoll across the road.
    [(426.0, -406.0), "knoll4", "knoll3", "knoll2", "knoll1"],
    # Up Bag End's hill to the hole over the two by the Dragon.
    [(303.0, -552.0), (300.0, -572.0), (312.0, -590.0), "east"],
]
# Places a lane only passes by: at one grade between the gates before and after.
PASSED = {(277.0, -498.0), (279.0, -519.0), (285.0, -536.0), (302.0, -550.0), (300.0, -572.0), (312.0, -590.0)}
# What stands about: (kind, place, turn in radians).
THINGS = [
    ("Field", (356.0, -470.0), 1.4), ("Field", (352.0, -498.0), 1.2), ("Field", (304.0, -530.0), 0.3),
    ("Field", (438.0, -403.0), -0.3),
    ("Well", (298.0, -455.0), 0.6), ("Signpost", (322.0, -546.0), 0.4),
    ("Haystack", (301.0, -566.0), 0.0), ("Haystack", (306.5, -569.5), 0.0),
    ("Haystack", (307.0, -563.5), 0.0),
    ("Beehives", (296.0, -562.0), -1.2), ("Beehives", (106.0, -427.0), 0.3),
    ("AppleTree", (266.0, -536.0), 0.0), ("AppleTree", (374.0, -506.0), 1.0),
    ("AppleTree", (371.0, -490.0), 2.0), ("AppleTree", (366.0, -520.0), 3.0),
    ("AppleTree", (110.0, -424.0), 4.0), ("AppleTree", (103.0, -416.0), 5.0),
    ("AppleTree", (426.0, -410.0), 0.5), ("AppleTree", (445.0, -414.0), 1.5),
    ("AppleTree", (452.0, -407.0), 2.5),
]
# Up the hills, about their middles: rows of shrubs, washing and the chimneys
# of rooms deep in the hill: (kind, hill, degrees, metres from its middle).
UPHILL = [
    ("Shrubs", HILL, 14, 82), ("Shrubs", HILL, 32, 56), ("Shrubs", HILL, 66, 50),
    ("Shrubs", HILL, 92, 66), ("Shrubs", HILL, 87, 70), ("Shrubs", HILL, 105, 62),
    ("Washing", HILL, 18, 74), ("Washing", HILL, 90, 58), ("Washing", HILL, 104, 80),
    ("Chimney", HILL, 11, 78), ("Chimney", HILL, 24, 66), ("Chimney", HILL, 50, 54),
    ("Chimney", HILL, 82, 56), ("Chimney", HILL, 87, 60), ("Chimney", HILL, 105, 58),
    ("Shrubs", KNOLL, 195, 34), ("Shrubs", KNOLL, 146, 36), ("Washing", KNOLL, 170, 32),
    ("Chimney", KNOLL, 188, 30), ("Chimney", KNOLL, 160, 38), ("Chimney", KNOLL, 135, 32),
    ("Shrubs", BYWATER, 97, 124), ("Chimney", BYWATER, 100, 122), ("Washing", BYWATER, 96, 112),
]
LAMP_EVERY = 26.0


class Ground:
    def __init__(self, path):
        d = np.loadtxt(path, delimiter=",")
        self.x, self.z = np.unique(d[:, 0]), np.unique(d[:, 1])
        self.h = d[:, 2].reshape(len(self.z), len(self.x))
        self.r = d[:, 3].reshape(self.h.shape)

    def at(self, p, of=None):
        of = self.h if of is None else of
        i, j = (p[0] - self.x[0]) / 3, (p[1] - self.z[0]) / 3
        a, b = int(i), int(j)
        u, v = i - a, j - b
        return ((of[b, a] * (1 - u) + of[b, a + 1] * u) * (1 - v)
                + (of[b + 1, a] * (1 - u) + of[b + 1, a + 1] * u) * v)


def place(ground, hole):
    (cx, cz), way, up, door, turn = hole
    a = math.radians(way)
    # (From the foot of its own hill: the knoll's is near the other's.)
    r = next(r for r in np.arange(70 if (cx, cz) == KNOLL else 170, 20, -0.25)
             if ground.at((cx + r * math.cos(a), cz + r * math.sin(a))) >= up + DUG)
    b = a + math.radians(turn)
    return (cx + r * math.cos(a), cz + r * math.sin(a)), (math.cos(b), math.sin(b)), up, door


def smooth(points, step=4.0):
    """A centripetal-ish Catmull-Rom line through `points`, resampled."""
    p = [np.array(q) for q in points]
    p = [2 * p[0] - p[1]] + p + [2 * p[-1] - p[-2]]
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        long = np.linalg.norm(c - b)
        m0 = (c - a) * long / max(np.linalg.norm(b - a) + long, 1e-6)
        m1 = (d - b) * long / max(np.linalg.norm(d - c) + long, 1e-6)
        n = max(int(long / step), 1)
        for t in np.arange(n) / n:
            out.append((2*t**3 - 3*t*t + 1) * b + (t**3 - 2*t*t + t) * m0
                       + (3*t*t - 2*t**3) * c + (t**3 - t*t) * m1)
    return [tuple(q) for q in out] + [tuple(p[-2])]


def main():
    ground = Ground(sys.argv[1])
    holes = {name: place(ground, hole) for name, hole in HOLES.items()}
    ahead = lambda h, far: (h[0][0] + h[1][0] * far, h[0][1] + h[1][1] * far)
    lanes = [smooth([ahead(holes[q], GATE) if isinstance(q, str) else q for q in lane])
             for lane in LANES]
    # Lanes keep off the road, closer by the gates where it is near.
    for lane, names in zip(lanes, LANES):
        gates = [holes[q] for q in names if isinstance(q, str)]
        for k, p in enumerate(lane):
            while ground.at(p, ground.r) < 14.2:
                near = min(gates, key=lambda h: math.dist(h[0], p))[0]
                far = math.dist(near, p)
                p = tuple(p[c] + (near[c] - p[c]) * 0.3 / far for c in (0, 1))
            lane[k] = p
    # Lanes start and end on the ones before them, where they meet.
    for k, lane in enumerate(lanes[1:], 1):
        for end in (0, -1):
            on = min((p for other in lanes[:k] for p in other), key=lambda p: math.dist(p, lane[end]))
            if math.dist(on, lane[end]) < 9:
                lane[end] = on
    # The ground under them made even: between one gate and the next as high as
    # the doorsteps, on to where the lane is as low as the ground.
    ledges = [[] for _ in lanes]
    for ledge, lane, names in zip(ledges, lanes, LANES):
        far = np.cumsum([0] + [math.dist(a, b) for a, b in zip(lane, lane[1:])])
        marks = []
        for q in names:
            # (Up the hill at one grade, whatever the ground between.)
            if "row1" in names and not isinstance(q, str) and q not in (names[0], names[-1]):
                continue
            if q in PASSED:
                continue
            at = ahead(holes[q], GATE) if isinstance(q, str) else q
            k = min(range(len(lane)), key=lambda k: math.dist(lane[k], at))
            marks.append((far[k], holes[q][2] if isinstance(q, str) else max(ground.at(at), 1.7)))
        marks.sort()
        at = 0
        while at < far[-1]:
            p = [np.interp(at, far, [q[c] for q in lane]) for c in (0, 1)]
            up = float(np.interp(at, *zip(*marks)))
            if abs(up - ground.at(p)) > 0.4 and ground.at(p, ground.r) > 14:
                ledge.append((*p, 3.6, up, 5.0))
            at += 5.0
    # The terraces in the order the game lays them, each over those before it:
    # the row's up the hill first, for it not to bury the fronts under it.
    # (Up there a shelf wide enough for the lane past the gates.)
    steps = {name: (*ahead(h, 5.5), 9.5, h[2], 5.0) if name.startswith("row")
             else (*ahead(h, 5.0), 7.5, h[2], 3.0) for name, h in holes.items()}
    up_hill = [k for k, names in enumerate(LANES) if "row1" in names]
    laid = [t for k in up_hill for t in ledges[k]]
    laid += [t for name, t in steps.items() if name.startswith("row")]
    laid += [t for k, ledge in enumerate(ledges) if k not in up_hill for t in ledge]
    laid += [t for name, t in steps.items() if not name.startswith("row")]

    def shaped(p):
        height = ground.at(p)
        for x, z, radius, up, skirt in laid:
            t = min(max((math.dist(p, (x, z)) - radius) / skirt, 0.0), 1.0)
            height += (up - height) * (1 - t * t * (3 - 2 * t))
        return height

    things = list(THINGS)
    for kind, (cx, cz), way, far in UPHILL:
        a = math.radians(way)
        things.append((kind, (cx + far * math.cos(a), cz + far * math.sin(a)), math.pi / 2 - a))
    for lane in lanes:
        gone = LAMP_EVERY / 2
        for a, b in zip(lane, lane[1:]):
            gone += math.dist(a, b)
            if gone > LAMP_EVERY:
                gone = 0
                way = math.atan2(b[1] - a[1], b[0] - a[0])
                at = (b[0] - math.sin(way) * 2.4, b[1] + math.cos(way) * 2.4)
                clear = all(math.dist(at, ahead(h, 4)) > 9.3 for h in holes.values())
                if clear and ground.at(at, ground.r) > 14:
                    things.append(("Lamp", at, -way + math.pi / 2))
    # Rushes along the water before the lanes, but by the jetties.
    jetties = []
    for name in ("pond", "water", "knoll4"):
        way = holes[name][1]
        shore = next(ahead(holes[name], far) for far in np.arange(GATE + 2, 60, 0.5)
                     if shaped(ahead(holes[name], far)) < 0.6)
        jetties.append(shore)
        things.append(("Jetty", shore, math.atan2(way[0], way[1])))
    gone = 0
    for lane in (lanes[0], lanes[2]):
        for a, b in zip(lane, lane[1:]):
            gone += math.dist(a, b)
            way = math.atan2(b[1] - a[1], b[0] - a[0])
            for out in (1, -1):
                line = [(b[0] - math.sin(way) * far * out, b[1] + math.cos(way) * far * out)
                        for far in np.arange(3, 30, 0.5)]
                shore = next((p for p in line if shaped(p) < 0.3), None)
                if gone > 7 and shore and all(math.dist(shore, j) > 5 for j in jetties) \
                        and ground.at(shore, ground.r) > 16:
                    gone = 0
                    things.append(("Reeds", shore, -way))
    # Checks: off the roads, out of the water, off one another.
    for lane in lanes:
        for p in lane:
            if ground.at(p, ground.r) < 13.2 or ground.at(p) < 0.5:
                print("lane on the road or in the water:", [round(float(c), 1) for c in p])
    for a, b in ((a, b) for lane in lanes for a, b in zip(lane, lane[1:])):
        steep = abs(shaped(a) - shaped(b)) / max(math.dist(a, b), 1.0)
        if steep > 0.6:
            print("steep lane:", [round(float(c), 1) for c in a], round(steep, 2))
    for name, h in holes.items():
        side = (-h[1][1], h[1][0])
        for far in (1, 5, 9):
            for out in (-4, 0, 4):
                up = shaped(tuple(ahead(h, far)[c] + side[c] * out for c in (0, 1))) - h[2]
                if abs(up) > 0.5:
                    print("uneven court:", name, far, out, round(up, 1))
    names = list(holes)
    for k, a in enumerate(names):
        for b in names[k + 1:]:
            d = math.dist(ahead(holes[a], 4), ahead(holes[b], 4))
            if d < 19:
                print("close:", a, b, round(d, 1))
    for kind, at, _ in things:
        if kind in ("Reeds", "Jetty"):
            continue
        near = min((math.dist(at, p) for lane in lanes for p in lane))
        house = min(math.dist(at, ahead(h, 3)) for h in holes.values())
        reach = {"Field": 7.4}.get(kind, 1.0)
        if near < reach + 0.7 or house < reach + (0 if kind == "Chimney" else 7.5) or ground.at(at, ground.r) < 12 + reach \
                or ground.at(at) < 1.2:
            print("in the way:", kind, [round(float(c), 1) for c in at], round(near, 1), round(house, 1),
                  "road", round(ground.at(at, ground.r), 1), "up", round(ground.at(at), 1))

    f = lambda v: f"{v:.1f}"
    terraces = "".join(
        "            // Hobbiton's ground: a doorstep, or a stretch of a lane.\n"
        f"            (center: ({f(x)}, {f(z)}), radius: {radius}, height: {up:.2f}, skirt: {skirt}),\n"
        for x, z, radius, up, skirt in laid)
    doors = "".join(
        "                    (\n"
        f"                        model: HobbitDoor{h[3]},\n"
        f"                        spot: At(position: ({f(h[0][0])}, {f(h[0][1])}), "
        f"heading: {math.atan2(-h[1][0], -h[1][1]):.4f}),\n"
        f"                        scale: {SCALE},\n"
        "                    ),\n" for h in holes.values())
    paths = "".join("                    [\n" + "".join(
        f"                        ({f(x)}, {f(z)}),\n" for x, z in lane)
        + "                    ],\n" for lane in lanes)
    stands = "".join(
        f"                    (kind: {kind}, at: ({f(at[0])}, {f(at[1])}), turn: {turn:.2f}),\n"
        for kind, at, turn in things)

    text = RON.read_text()
    text = re.sub(r"            // A hobbit hole's doorstep, cut into the hill\.\n.*\n", "", text)
    text = re.sub(r"            // A hobbit hole's garden\.\n            \(\n.*\n.*\n            \),\n", "",
                  text)
    text = re.sub(r"            // Hobbiton's ground: a doorstep, or a stretch of a lane\.\n.*\n", "", text)
    text = text.replace("        terraces: [\n", "        terraces: [\n" + terraces, 1)
    text = re.sub(r" {20}\(\n {24}model: HobbitDoor\w+,\n(?: {24}.*\n)+ {20}\),\n", "", text)
    mill = "                    (model: Mill, "
    assert text.count(mill) == 1
    text = text.replace(mill, doors + mill)
    start = text.index("                paths: [\n")
    end = text.index("\n                ],\n", start) + len("\n                ],\n")
    notes = re.match(r"                paths: \[\n((?: {20}//.*\n)*)", text[start:]).group(1)
    text = text[:start] + "                paths: [\n" + notes + paths + "                ],\n" + text[end:]
    text = re.sub(r" {16}// What stands about Hobbiton's.*\n {16}things: \[\n(?: {20}.*\n)* {16}\],\n",
                  "", text)
    end = text.index("\n                ],\n", start) + len("\n                ],\n")
    text = (text[:end] + "                // What stands about Hobbiton's green and along its lanes.\n"
            "                things: [\n" + stands + "                ],\n" + text[end:])
    RON.write_text(text)

    if len(sys.argv) > 2:
        from PIL import Image, ImageDraw
        k = 5
        shade = (60 + 170 * (ground.h - ground.h.min()) / np.ptp(ground.h)).astype("u1")
        rgb = np.dstack([shade // 2, shade, shade // 3])
        rgb[ground.h < 0.3] = (60, 110, 220)
        rgb[ground.r < 11.5] = 130
        im = Image.fromarray(rgb).resize((len(ground.x) * 3 * k, len(ground.z) * 3 * k))
        draw = ImageDraw.Draw(im)
        px = lambda p: ((p[0] - ground.x[0] + 1.5) * k, (p[1] - ground.z[0] + 1.5) * k)
        for lane in lanes:
            draw.line([px(p) for p in lane], fill=(230, 200, 140), width=2 * k)
        for name, h in holes.items():
            side = (-h[1][1], h[1][0])
            box = [(h[0][0] + h[1][0]*a + side[0]*b, h[0][1] + h[1][1]*a + side[1]*b)
                   for a, b in [(0, -5), (0, 5), (7, 7), (11, 5), (11, -5), (7, -7)]]
            draw.polygon([px(p) for p in box], outline="yellow")
            draw.text(px(h[0]), name, fill="white")
        for kind, at, _ in things:
            r = 5 if kind == "Field" else 1.2
            a, b = px((at[0] - r, at[1] - r)), px((at[0] + r, at[1] + r))
            draw.ellipse([*a, *b], outline="orange" if kind != "Lamp" else "red", width=2)
        im.save(sys.argv[2])


main()
