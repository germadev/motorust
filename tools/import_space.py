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

Every prop has to be given each time (there is no `--keep`).

Usage: python3 tools/import_space.py NAME=PROP.glb [NAME=PROP.glb ...] with
the names of `SIZES`. Needs numpy and Pillow, and tools/import_props.py and
tools/import_trees.py beside it.
"""

import sys
from pathlib import Path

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
}


def main():
    import_props.read_glb = read_glb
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
