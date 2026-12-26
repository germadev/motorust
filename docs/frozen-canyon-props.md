# The Frozen Canyon: props to make with Meshy

These are the props of Cañón Helado, the second circuit for the hover bikes (see [tracks.md](tracks.md#cañón-helado)), with the prompts they were modelled from with Meshy. All twenty-six are made and in the game, prepared by `tools/import_canyon.py`. Its light is a blue twilight with an aurora; its colours cold and muted, with the base's orange and amber for the eye to hold on to.

A hover bike is about 2 m long, and the track's walls stand 15 m from its middle. The sizes below are those asked of Meshy, when the walls were planned at 11.5 m: the importer widens the passage of the gantry to 34 m and those of the arch and the iceberg to 35 m.

The wind turbine came with its blades bent; the importer makes them again, straight, as a piece that turns.

## Settings

- **Mode:** Text to 3D. Export as GLB, each file with its model's name (`ic_iceberg.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Ice is opaque.** The prompts ask for matte ice on purpose: Meshy cannot make it translucent, and paints reflections and a background into it when it tries. The game gives it its depth and its glow.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, flag, ground plane, base, pedestal, multiple objects, people, transparent, glass ice, reflections, photorealistic, noisy texture
```

Every model is a generic, original design, with no brand, logo, flag or lettering. Check each result before sending it, and make it again if:

- **an arch or a tunnel is not open right through** (`ic_start_gate`, `ic_ice_arch`, `ic_iceberg_arch`), or is much narrower than it is high;
- **the ice came glassy**, with highlights painted on it, or a bright turquoise;
- **it is flat**, all in one plane, seen from the side (`ic_ice_shards`, `ic_icicles`).

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `ic_start_gate` | Start and finish gantry of the polar base | 26 m between its legs' inner faces, 10 m clear under the beam | 3,000 | A | Over the finish line, the track through it |
| `ic_base_module` | Polar station module on legs: a rounded hab with round windows and a short stair | 9 m high, 24 m long | 1,800 | A | The base, both sides of the start straight, five or six copies in a row |
| `ic_radar_dome` | White geodesic radar dome on a round building | 18 m high | 900 | A | Above the base, two of two sizes |
| `ic_hangar` | Half-round hangar with its great doors open | 12 m high, 26 m wide | 1,800 | A | The start straight, where the pits are |
| `ic_ice_spire` | Tall split needle of ice | 45 m high | 500 | A | Along the gorge and the lake, many copies, each of its own size and turn |
| `ic_ice_shards` | Cluster of slanting ice crystals | 6 m high | 400 | A | Outside the bends and in the cave, many copies |
| `ic_ice_arch` | Natural arch of ice across the track | 26 m between its feet inside, 14 m clear, 28 m high | 1,500 | A | Over the track in the gorge, two or three |
| `ic_iceberg` | Iceberg with a sheer face and a sloping back | 35 m high, 60 m long | 700 | A | The iceberg sea, a dozen copies of different sizes |
| `ic_iceberg_arch` | Iceberg with a hole right through it | 26 m between the passage's inner faces, 14 m clear, 45 m high | 1,500 | A | The iceberg sea: the track goes through it |
| `ic_ice_pillar` | Pillar of ice joining floor and roof, thin in the middle | 20 m high | 500 | A | The blue cave, both sides, many copies |
| `ic_icicles` | Row of great icicles hanging from a ledge of ice | 8 m high, 12 m long | 500 | A | The cave's roof, the arches and the frozen waterfall |
| `ic_frozen_falls` | Frozen waterfall in columns of ice | 40 m high, 30 m wide | 1,500 | A | Either side of the cave's mouth, where the track leaps out |
| `ic_shipwreck` | Old icebreaker caught in the ice, listing | 70 m long | 3,000 | B | The iceberg sea or the lake's shore, one |
| `ic_plane_wreck` | Old cargo plane half buried in the snow | 25 m long | 2,000 | B | The lake's shore, one |
| `ic_drill_rig` | Ice core drilling tower | 22 m high | 1,500 | B | On the lake's ice, one or two |
| `ic_wind_turbine` | Small wind turbine of the base, three blades | 30 m high | 500 | B | On the ridge above the base, six in a row |
| `ic_snowcat` | Tracked snow vehicle with a cabin | 6 m long | 1,800 | B | The base and by the lake, three copies |
| `ic_rescue_ship` | Hovering rescue craft | 14 m long | 2,200 | B | Hovering over the lake and the sea |
| `ic_fuel_tanks` | Three insulated fuel tanks joined by pipes | 6 m high, 14 m long | 700 | B | The base, three copies |
| `ic_mammoth` | Mammoth's skeleton coming out of the ice | 9 m high | 1,800 | B | The blue cave, where it widens |
| `ic_light_marker` | Lamp post of the track's edge | 3 m high | 200 | B | Both edges of the track, many copies |
| `ic_tents` | Two expedition tents with a sledge | 3 m high, 9 m long | 900 | C | The lake's shore, three copies |
| `ic_crates` | Pile of supply crates under a net | 2.5 m high | 400 | C | Round the base, many copies |
| `ic_penguins` | Group of five penguins | 1.1 m high | 700 | C | On the icebergs and by the lake, many copies |
| `ic_seal` | Seal lying on the ice | 2.2 m long | 500 | C | On the icebergs and the lake's shore |
| `ic_whale_tail` | Whale's tail above the water | 6 m high | 300 | C | The iceberg sea (moved in code) |

Start with these six, which give the circuit its look: `ic_ice_spire`, `ic_ice_shards`, `ic_iceberg`, `ic_ice_arch`, `ic_base_module` and `ic_start_gate`.

## What needs no model

Built in code: the canyon's walls and the cave, which follow the track; the snow, the lake's ice and the sea; the aurora; the falling snow and the trail the bikes raise; the barriers, the boost pads and the ramps.

## The prompts

Whole, to be copied as they are.

**`ic_start_gate`** (3,000 triangles)

```text
A wide race start gantry built at a polar research station, two sturdy lattice steel legs with insulated panels, a long straight horizontal beam high between them, amber lamps along the beam, icicles hanging under it, a wide open passage below, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_base_module`** (1,800 triangles)

```text
A polar research station module, a long rounded insulated habitat raised on short hydraulic legs, a row of small round windows glowing warm, a metal stair up to a door at its front, pipes and vents on the roof, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_radar_dome`** (900 triangles)

```text
A white geodesic radar dome of large triangular panels sitting on a low round steel building with a door and a railing, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_hangar`** (1,800 triangles)

```text
A half-cylinder polar aircraft hangar of ribbed metal, its big front doors slid open, a warm lit empty interior with a few crates, snow piled on its curved roof, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_ice_spire`** (500 triangles)

```text
A tall jagged natural spire of glacier ice, wide at its foot and split into two uneven sharp points at the top, big flat facets, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_ice_shards`** (400 triangles)

```text
A cluster of five large sharp ice crystals growing out in different directions from one root, big flat facets, thick chunky shapes, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_ice_arch`** (1,500 triangles)

```text
A huge natural arch of glacier ice, two thick rough feet far apart joined by a heavy curved span, a wide open passage under it, long icicles hanging from the span, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_iceberg`** (700 triangles)

```text
A large iceberg with one sheer cliff face and a long sloping snowy back, a wave-worn dark blue band round its foot, big flat facets, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_iceberg_arch`** (1,500 triangles)

```text
A huge iceberg with a wide natural tunnel right through its middle, you can see straight through it, a jagged peak on one side, big flat facets, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_ice_pillar`** (500 triangles)

```text
A thick natural pillar of ice from a cave, wide at its foot and at its top and narrower in the middle, smooth frozen drips down its sides, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_icicles`** (500 triangles)

```text
A straight thick ledge of ice with a row of seven huge icicles of different lengths hanging down from it, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_frozen_falls`** (1,500 triangles)

```text
A frozen waterfall, a wide wall of vertical ice columns and thick hanging icicles in several tiers, a rounded mass of ice at its foot, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_shipwreck`** (3,000 triangles)

```text
An old abandoned icebreaker ship trapped and tilted to one side, dark red hull with rust, a white bridge with broken windows, a bent mast and a crane, blocks of ice pushed up against its hull, stylized low-poly game asset, arctic ice canyon at blue twilight, weathered painted steel and old wood, rust, snow drifted on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_plane_wreck`** (2,000 triangles)

```text
An old twin-propeller cargo plane crashed long ago, its fuselage half buried in snow, one wing broken off and lying beside it, bare metal and faded orange paint, stylized low-poly game asset, arctic ice canyon at blue twilight, weathered painted steel and old wood, rust, snow drifted on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_drill_rig`** (1,500 triangles)

```text
An ice core drilling rig, a slim lattice steel tower standing on a platform with sledge runners, a drill pipe down its middle, a small insulated cabin beside it, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_wind_turbine`** (500 triangles)

```text
A small polar wind turbine, a thick tapering white tower, a rounded nacelle and three broad blades with orange tips, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_snowcat`** (1,800 triangles)

```text
An orange tracked snowcat vehicle, a boxy cabin with big windows, four wide triangular rubber tracks, a roof rack with boxes and round headlamps, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_rescue_ship`** (2,200 triangles)

```text
A futuristic hovering polar rescue craft without rotors, a stubby rounded body, four round thrusters on short arms, a wide glass cockpit, an open side door with a winch, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_fuel_tanks`** (700 triangles)

```text
Three upright cylindrical insulated fuel tanks in a row on one steel frame, joined by thick pipes, a ladder on one of them, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_mammoth`** (1,800 triangles)

```text
A mammoth skeleton standing, thick simplified bones, long curved tusks, ribs, its feet and lower legs held in a block of ice, stylized low-poly game asset, arctic ice canyon at blue twilight, opaque matte glacier ice in pale blue with deeper blue cracks, snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_light_marker`** (200 triangles)

```text
A short thick marker post for a race track on snow, a dark steel post with a rounded amber lamp at the top and an orange band, a little snow on its cap, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_tents`** (900 triangles)

```text
Two orange pyramid-shaped polar expedition tents side by side, a loaded wooden sledge in front of them, thick guy ropes, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_crates`** (400 triangles)

```text
A pile of polar supply crates and two fuel drums, strapped together, half covered with snow, stylized low-poly game asset, arctic ice canyon at blue twilight, clean hard-surface polar research design, off-white and faded orange panels, dark grey steel, a few amber lights, a little snow on its upper faces, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_penguins`** (700 triangles)

```text
A small tight group of five penguins standing close together, looking in different directions, simple chunky shapes, stylized low-poly game asset, arctic ice canyon at blue twilight, natural colours, matte, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_seal`** (500 triangles)

```text
A plump grey spotted seal lying on its belly, its head raised, simple chunky shape, stylized low-poly game asset, arctic ice canyon at blue twilight, natural colours, matte, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`ic_whale_tail`** (300 triangles)

```text
The tail fluke of a humpback whale rising straight up, a thick stem and two broad curved flukes, dark blue grey with white patches, stylized low-poly game asset, arctic ice canyon at blue twilight, natural colours, matte, cold muted blues and whites, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```
