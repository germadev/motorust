"""Draws a stretch of Fellowship Road's centre line near places given (see
`RECORD/2026-12-28.hobbiton-hamlets.WIP.md`): its curvature, linear between
knots, is found (Levenberg-Marquardt) for the line to begin and end where and
as the lap does there, to be exactly as long as it was, so that nothing
placed along the lap moves, no tighter than a radius, and to pass by the
places. And its two eased bends (`eased`): the last of the lap, onto the start
straight, and the one down from it onto Hobbiton's bridge. They are below as they
are in `assets/circuits/fellowship_road.ron`: Hobbiton's from where the eased
bend meets it (471 m, on the bridge), and Rivendell's as far as 2640 m, its bridge from there.

    python3 tools/fellowship_dev/bends.py

prints each one's points (every 13 m, to the centimetre) and how far it passes
from the places. Needs numpy; takes about a minute.
"""
import numpy as np


def bend(start, first, end, last, long, places, radius, knots, guess=None):
    """`first` and `last`: the headings (radians, 0 north, right positive)."""
    n = int(round(long))
    step = long / n
    at, knot = (np.arange(n) + 0.5) * step, np.linspace(0, long, knots)

    def line(k):
        c = np.interp(at, knot, np.r_[0, k, 0])
        way = first + np.cumsum(c) * step - c * step / 2
        steps = np.c_[np.cumsum(np.sin(way)), np.cumsum(-np.cos(way))] * step
        return np.array(start) + steps, first + c.sum() * step

    def off(points):
        return np.array([np.hypot(*(points - p).T).min() for p in np.array(places, float)])

    def wrong(k):
        points, way = line(k)
        ends = np.r_[0, k, 0]
        return np.r_[(points[-1] - end) * 50, (way - last) * 5000, off(points) * 0.08,
                     np.diff(ends, 2) * 60, np.maximum(np.abs(ends) - 1 / radius, 0) * 8000]

    best = None
    for seed in range(3):
        k = np.random.default_rng(seed).normal(0, 0.0007, knots - 2)
        if guess:
            k += np.interp(knot[1:-1], *zip(*guess))
        damp, r = 1.0, wrong(k)
        for _ in range(150):
            j = np.array([(wrong(k + e) - r) / 1e-6 for e in np.eye(knots - 2) * 1e-6]).T
            a = j.T @ j
            move = np.linalg.solve(a + damp * np.diag(np.diag(a) + 1e-9), -j.T @ r)
            new = wrong(k + move)
            if new @ new < r @ r:
                done = r @ r - new @ new < 1e-9 * (r @ r)
                k, r, damp = k + move, new, max(damp / 3, 1e-9)
                if done:
                    break
            else:
                damp *= 4
                if damp > 1e12:
                    break
        if best is None or r @ r < best[0]:
            best = (r @ r, k)
    points = line(best[1])[0]
    pick = np.linspace(0, n - 1, int(round(long / 13)) + 1).round().astype(int)[1:]
    return points[pick], off(points)


def eased(start, first, turn, long, ramp):
    """A bend whose curvature eases in and out over `ramp` of its length."""
    n = int(long / 0.05)
    u = (np.arange(n) + 0.5) / n
    c = np.sin(np.clip(np.minimum(u, 1 - u) / ramp, 0, 1) * np.pi / 2) ** 2
    c *= turn / (c.sum() * 0.05)
    way = first + np.cumsum(c) * 0.05
    line = np.array(start) + np.c_[np.cumsum(np.sin(way)), np.cumsum(-np.cos(way))] * 0.05
    line = np.vstack([start, line])
    return line[np.linspace(0, n, int(round(long / 13)) + 1).round().astype(int)[1:]]


def main():
    k, pi = 1 / 95, np.pi
    for name, (points, off) in {
        "Hobbiton": bend(
            (0, -110), 0, (512.17, -571), pi / 2, 757.0,
            [(80, -212), (128, -245), (158, -281), (188, -318), (236, -352), (286, -385),
             (312, -420), (322, -462), (334, -504), (362, -540), (413, -566), (461, -572)],
            95, 32,
            [(0, 0), (20, k), (130, k), (160, -k), (235, -k), (260, 0), (290, 0.7 * k),
             (340, 0.7 * k), (370, 0), (400, -0.8 * k), (460, -0.8 * k), (500, 0), (560, 0),
             (600, k), (700, k), (740, 0), (757, 0)]),
        "Rivendell": bend(
            (1576.4, -386.9), pi, (1576.4, 30), pi, 435.5173128797951,
            [(1597, -330), (1622, -250), (1640, -170), (1640, -112), (1622, -62), (1596, -24)],
            95, 20),
        "Rivendell's bridge": bend(
            (1627.515, -118.974), 3.27707, (1534.848, 120.914), 4.04161, 265.54,
            [(1624.5, -85), (1617, -45), (1606, -5), (1592, 38), (1574, 76)],
            110, 14),
        "Down onto Hobbiton's bridge": (eased((108.237, -148.819), 0, 1.13444, 263.15, 0.25), None),
        "The last bend": (eased((272.043, 343.768), 4.71752, 2 * pi - 4.71752, 273.45, 0.3), None),
    }.items():
        print(name, *() if off is None else ("passes", off.round(1), "m from the places"))
        print("".join(f"            ({x:.2f}, {z:.2f}),\n" for x, z in points))


if __name__ == "__main__":
    main()
