#!/usr/bin/env python3
"""The circuits as the website's landing draws them: writes the list between
the `tracks:begin` and `tracks:end` marks of `web/index.html`.

For each circuit, in the order of the track select screen
(`assets/circuits/circuits.ron`): its file's name, its name, its length (m),
how far its highest point is over its lowest (m), whether it is said to be in
development, and its lap from above as an SVG path in a box of 100 × 100,
north up as on the race map. The words about each are the page's own.

Run it when a circuit's layout, its name or their order changes:
    python3 tools/landing_tracks.py

Needs numpy, and the engine's `tools/circuit_layout.py` (found with
`tools/engine_dir.sh`, or given as `ENGINE=path`).
"""

import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
POINTS = 110


def main():
    engine = os.environ.get("ENGINE") or subprocess.check_output(
        [os.path.join(ROOT, "tools/engine_dir.sh")], text=True
    ).strip()
    sys.path.insert(0, os.path.join(engine, "tools"))
    from circuit_layout import Lap

    folder = os.path.join(ROOT, "assets/circuits")
    order = re.findall(r'^\s*"(\w+)\.ron"', open(f"{folder}/circuits.ron").read(), re.M)
    tracks = []
    for name in order:
        path = f"{folder}/{name}.ron"
        text = open(path).read()
        lap = Lap(path)
        line, heights = lap.line, lap.height
        low, high = line.min(axis=0), line.max(axis=0)
        # In the box with room for the line's own width.
        scale = 92.0 / (high - low).max()
        middle = (low + high) / 2.0
        step = len(line) / POINTS
        drawn = [(line[int(i * step)] - middle) * scale + 50.0 for i in range(POINTS)]
        tracks.append(
            {
                "id": name,
                "name": re.search(r'^    name: "(.*)"', text, re.M).group(1),
                "length": round(float(lap.length)),
                "climb": round(float(heights.max() - heights.min())),
                "wip": "En desarrollo" in text,
                "path": "M" + "L".join(f"{x:.1f} {z:.1f}" for x, z in drawn) + "Z",
            }
        )
    page = os.path.join(ROOT, "web/index.html")
    text = open(page).read()
    rows = ",\n".join("      " + json.dumps(track, ensure_ascii=False) for track in tracks)
    text, done = re.subn(
        r"(// tracks:begin\n).*?( *// tracks:end)",
        lambda m: m.group(1) + rows + "\n" + m.group(2),
        text,
        flags=re.S,
    )
    if done != 1:
        sys.exit("web/index.html has no tracks:begin and tracks:end marks")
    open(page, "w").write(text)
    for track in tracks:
        print(f"{track['name']:22} {track['length']:6} m  {track['climb']:4} m")


if __name__ == "__main__":
    main()
