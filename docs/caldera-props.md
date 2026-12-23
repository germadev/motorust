# The Caldera: props to make with Meshy

These are the props of the Caldera, the third circuit planned for the hover bikes, inside a living volcano at night, with the prompts they were modelled from with Meshy. All twenty-eight are made and prepared for the game by `tools/import_caldera.py`; the engine has its lava, its sky, its rock and its ash; its lap is still to be made. Its lap, some 7 km as planned:

1. **The foundry:** the start straight between furnaces and smokestacks, on a shelf hung on the crater's wall, and a jump off its end.
2. **The way down:** a long banked spiral round the inside of the crater, falls of lava beside it.
3. **The lava lake:** low over it on a causeway, among drifting slabs of crust and under an arch of rock.
4. **The basalt gorge:** fast bends between walls of six-sided columns.
5. **The lava tube:** a cave with rivers of lava along its sides, between two stone guardians.
6. **The great leap:** out of the tube and across the crater, a great stone face pouring lava ahead.
7. **The ash slopes:** outside, over the rim, wide bends among small cones, steam and burnt trees, back to the foundry.

It is the opposite of Cañón Helado and stands on the same engine: its jumps, its cave and its bridges. Its light comes from below, from the lava, under a dark sky of smoke; its rock is black and grey, and only the lava, the lamps and the hot metal have colour, a deep orange and not a red neon.

A hover bike is about 2 m long, and the track's walls stand 15 m from its middle, as Cañón Helado's: what the bikes ride through must leave **35 m** clear.

## As they came

- **They came nearly black**, for the prompts ask for dark rock and steel: the importer brings each up to the brightness of its kind, and leaves what glows as it came;
- **the rock came in several colours**, blue, ochre and brown, and the slab of crust in spots like camouflage: all of it is dulled to one grey;
- **the start gate** had two beams low across its passage: they are left out, and 35 m are clear between its legs;
- **the arch** was 27 m wide inside: it is widened to 35;
- **the ladle, the ore carrier and the ore ship** faced other ways, and are turned to the front;
- **the edge's lamp** hung a little over its post: it is brought down onto it;
- **the lava mouth** is narrower than asked for (20 m by 24 high), and **the pipes** higher for their length: they are 14 m long and 8 high.

## Settings

- **Mode:** Text to 3D. Export as GLB, each file with its model's name (`vo_furnace.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **The lava is not Meshy's.** What flows, falls or glows strongly is made in code. The prompts ask only for a few dull orange cracks or openings: more than that comes out as orange paint all over the rock.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, flag, ground plane, base, pedestal, multiple objects, people, flames, fire, smoke, flowing lava, bright neon, transparent, reflections, photorealistic, noisy texture
```

Every model is a generic, original design, with no brand, logo, flag or lettering. Check each result before sending it, and make it again if:

- **a passage is not open right through** (`vo_start_gate`, `vo_basalt_arch`), or is not clearly wider than it is high: Cañón Helado's came too narrow, and had to be stretched;
- **it has flames or smoke** modelled as solid lumps;
- **the rock came orange or red** over more than a few cracks, or shiny;
- **what is straight came bent** (`vo_chimney`, `vo_pipes`, the arm of `vo_crane`);
- **it is flat**, all in one plane, seen from the side (`vo_obsidian_shards`, `vo_stalactites`).

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `vo_start_gate` | Start and finish gantry of the foundry | 35 m between its legs' inner faces, 11 m clear under the beam | 3,000 | A | Over the finish line, the track through it |
| `vo_furnace` | Blast furnace: a fat tapering tower wrapped in pipes | 42 m high | 2,500 | A | The foundry, both sides of the start straight, two or three |
| `vo_foundry_hall` | Long foundry shed, its side open | 22 m high, 46 m long | 2,000 | A | The start straight, where the pits are, two or three in a row |
| `vo_chimney` | Tall smokestack with a ladder and two rings | 55 m high | 500 | A | Over the foundry, five or six of different sizes |
| `vo_crucible` | Giant ladle of molten metal hung in a frame | 18 m high | 2,000 | A | By the start straight, one either side |
| `vo_basalt_columns` | Cluster of six-sided basalt columns of different heights | 14 m high | 700 | A | Both sides of the track in the gorge, many copies |
| `vo_basalt_wall` | Cliff of basalt columns | 26 m high, 32 m wide | 1,200 | A | Behind the clusters, along the gorge, a dozen copies |
| `vo_rock_spire` | Tall crooked needle of lava rock | 44 m high | 500 | A | Round the lava lake and on the crater's rim, many copies, each of its own size and turn |
| `vo_obsidian_shards` | Cluster of black glass blades | 6 m high | 400 | A | Outside the bends and in the lava tube, many copies |
| `vo_basalt_arch` | Natural arch of rock across the track | 35 m between its feet inside, 16 m clear, 32 m high | 1,500 | A | Over the track on the lava lake and in the gorge, two or three |
| `vo_lava_mouth` | Rock spout that a fall of lava pours from | 24 m high, 30 m wide | 1,000 | A | The crater's walls and either side of the leap, four or five (the lava is made in code) |
| `vo_cave_pillar` | Pillar of lava rock joining floor and roof | 20 m high | 500 | A | The lava tube, both sides, many copies |
| `vo_stalactites` | Row of lava stalactites under a ledge | 8 m high, 12 m long | 500 | A | The tube's roof and the arches |
| `vo_crust_slab` | Slab of cooled crust, afloat | 12 m across, 2 m thick | 250 | A | On the lava lake, some forty copies, drifting (moved in code) |
| `vo_lava_rig` | Pumping platform on legs over the lava | 28 m high, 24 m wide | 2,500 | B | On the lava lake, one or two |
| `vo_crane` | Gantry crane with a hook | 34 m high | 1,500 | B | The foundry and the ore yard, two |
| `vo_stone_face` | Great face carved in the rock, its mouth open | 24 m high | 1,800 | B | The crater's wall, facing the leap, one (a fall of lava from its mouth, in code) |
| `vo_guardian` | Seated stone guardian, one arm broken | 16 m high | 1,500 | B | Either side of the way into the lava tube, two copies |
| `vo_spatter_cone` | Small cone with a glowing mouth | 12 m high, 18 m wide | 500 | B | The ash slopes, six or seven copies, smoke over them (in code) |
| `vo_crawler` | Tracked ore carrier | 10 m long | 1,800 | B | The foundry and the ash slopes, three copies |
| `vo_ore_ship` | Hovering carrier with a load of ore | 16 m long | 2,200 | B | Hovering over the lake and the foundry |
| `vo_pipes` | Run of thick pipes on supports | 6 m high, 20 m long | 600 | B | The foundry and along the straights, eight copies end to end |
| `vo_monitor_hut` | Volcanologists' hut with its instruments | 7 m high | 1,200 | B | The crater's rim, two copies |
| `vo_light_marker` | Lamp post of the track's edge | 3 m high | 200 | B | Both edges of the track, many copies |
| `vo_fumarole` | Vent crusted with sulphur | 3 m high, 6 m wide | 300 | C | The ash slopes and the rim, many copies (its steam in code) |
| `vo_burnt_tree` | Charred tree without leaves | 10 m high | 400 | C | The ash slopes, many copies |
| `vo_ingots` | Stack of metal ingots on a pallet | 2 m high | 300 | C | The foundry, many copies |
| `vo_crates` | Steel containers and drums | 2.5 m high | 400 | C | The foundry and the rim, many copies |

Start with these six, which give the circuit its look: `vo_basalt_columns`, `vo_rock_spire`, `vo_basalt_arch`, `vo_furnace`, `vo_chimney` and `vo_start_gate`.

## What needs no model

To be built in code: the crater, the walls of rock and the lava tube, which follow the track; the lava, in its lake, rivers and falls, and its light; the smoke, the steam, the sparks and the falling ash; the barriers, the boost pads and the ramps.

## The prompts

Whole, to be copied as they are.

**`vo_start_gate`** (3,000 triangles)

```text
A very wide race start gantry built in a steel foundry, two sturdy riveted steel towers very far apart, one long straight horizontal truss beam high between them, a row of warm lamps along the beam, chains hanging at its ends, a wide open passage below, much wider than it is high, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_furnace`** (2,500 triangles)

```text
A blast furnace, a fat tapering riveted steel tower wrapped in thick pipes, two round platforms with railings, a wide funnel at its top, a dull orange glowing opening at its foot, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_foundry_hall`** (2,000 triangles)

```text
A long foundry shed with a saw-tooth roof, steel columns, one long side open showing a dark interior with a dull orange light, a big round vent on the roof, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_chimney`** (500 triangles)

```text
A tall thick industrial smokestack, slightly tapering, two steel rings with railings round it, a ladder up one side, blackened at the top, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_crucible`** (2,000 triangles)

```text
A giant foundry ladle, a huge thick steel bucket tilted a little, hanging between the two legs of a heavy steel frame, dull orange molten metal at its brim, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_basalt_columns`** (700 triangles)

```text
A tight cluster of about twelve thick upright hexagonal basalt columns of different heights, flat tops like steps, the tallest in the middle, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_basalt_wall`** (1,200 triangles)

```text
A wide cliff face made of tall upright hexagonal basalt columns side by side, an uneven stepped top, some broken columns lying at its foot, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_rock_spire`** (500 triangles)

```text
A tall jagged crooked spire of dark volcanic rock, wide at its foot, leaning a little, two uneven sharp points at the top, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_obsidian_shards`** (400 triangles)

```text
A cluster of five large sharp blades of black obsidian growing out in different directions from one root, thick chunky shapes, dark grey facets of different tones, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_basalt_arch`** (1,500 triangles)

```text
A huge natural arch of dark volcanic rock, two thick rough feet very far apart joined by a heavy curved span, a wide open passage under it, much wider than it is high, short stalactites under the span, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_lava_mouth`** (1,000 triangles)

```text
A cliff of dark volcanic rock with a wide deep U-shaped channel cut into its top edge, like the empty spout of a waterfall, a smooth worn groove down its front, no water, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_cave_pillar`** (500 triangles)

```text
A thick natural pillar of melted lava rock from a cave, wide at its foot and at its top and narrower in the middle, smooth rounded drips frozen down its sides, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_stalactites`** (500 triangles)

```text
A straight thick ledge of dark rock with a row of seven thick stalactites of different lengths hanging down from it, rounded dripping tips, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_crust_slab`** (250 triangles)

```text
A flat thick irregular slab of cracked cooled lava crust, a rough black top broken into a few big plates, steep dull orange edges, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_lava_rig`** (2,500 triangles)

```text
An industrial platform standing on four thick steel legs, a squat derrick tower on it, a wide pipe going straight down through its middle, heat shields round its edge, a small control cabin, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_crane`** (1,500 triangles)

```text
A heavy industrial tower crane, a thick lattice mast, a long horizontal arm with a counterweight, a big hook hanging on a thick cable, a cabin under the arm, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_stone_face`** (1,800 triangles)

```text
A giant ancient stone face carved from a block of rock, heavy brow, broad nose, deep empty eyes, its mouth wide open as a dark hollow, simple geometric bands round it, stylized low-poly game asset, inside a volcano at night, ancient weathered carved basalt, chipped edges, ash on its upper faces, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_guardian`** (1,500 triangles)

```text
An ancient seated stone guardian statue, square simplified body, hands on its knees, one forearm broken off, a plain blank mask for a face, stylized low-poly game asset, inside a volcano at night, ancient weathered carved basalt, chipped edges, ash on its upper faces, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_spatter_cone`** (500 triangles)

```text
A small steep volcanic cone built of lumpy spattered lava, an open round crater at its top with a dull orange inside, one dried lava tongue down its side, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_crawler`** (1,800 triangles)

```text
A heavy tracked mining vehicle, a small armoured cabin at the front with round lamps, a deep open bucket behind full of dark rocks, wide tracks, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_ore_ship`** (2,200 triangles)

```text
A futuristic hovering cargo craft without rotors, a stubby armoured body, four round thrusters on short arms, a steel container clamped under its belly, a small dark cockpit, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_pipes`** (600 triangles)

```text
A straight run of three thick parallel industrial pipes on two steel supports, flanged joints, one big round valve wheel, straight cut ends, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_monitor_hut`** (1,200 triangles)

```text
A small round scientific observation hut on short legs, a dome with one wide window, a dish antenna and a thin mast on its roof, two instrument cases beside it, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_light_marker`** (200 triangles)

```text
A short thick marker post for a race track, a dark steel post with a rounded pale lamp at the top in a wire cage and a faded yellow band, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_fumarole`** (300 triangles)

```text
A low mound of dark rock with an open vent hole at its top, crusts of pale yellow sulphur round the hole, stylized low-poly game asset, inside a volcano at night, opaque matte dark basalt rock, big flat facets, a few thin dull orange cracks near its foot, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_burnt_tree`** (400 triangles)

```text
A dead charred tree, a thick black trunk and five thick bare broken branches, grey ash on their upper sides, stylized low-poly game asset, inside a volcano at night, matte charcoal black wood, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_ingots`** (300 triangles)

```text
A neat stack of thick metal ingots on a steel pallet, the lower rows dark grey, the top row dull orange still hot, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`vo_crates`** (400 triangles)

```text
A small pile of two steel supply containers and three drums, strapped together, covered with ash, stylized low-poly game asset, inside a volcano at night, heavy industrial foundry design, dark riveted steel, worn faded yellow panels, soot, a few warm lamps, muted dark greys and browns, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```
