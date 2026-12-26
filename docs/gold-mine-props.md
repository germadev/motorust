# Gold Mine: models to make with Meshy

Gold Mine is a lap through a gold mine in a desert at dusk: a mining town at the start, dunes with a gas station and oil pumpjacks, a red canyon, the galleries of the mine through the mountain, and a pueblo on the way back. Two themes build all that stands by its road in code today, out of boxes and cylinders coloured vertex by vertex:

- the desert's (`src/game/desert.rs`): gas stations, pumpjacks, highway viaducts, adobe pueblos, diamond warning signs, cacti and tumbleweeds;
- the mine's (`src/game/mine.rs`): ore carts on their rails, timber trestles over the road, headframes with their winding wheels, lanterns on posts, and piles of crates, barrels and ore.

These are the models to make with Meshy in their place, as Space Station's were (see [space-station-props.md](space-station-props.md)), and a few more for the mining town.

Every model is a generic, original design. None carries a brand, an oil company's or a fuel maker's name or colours, a logo or lettering of any kind: no "GAS", no "SALOON", no prices on the pumps. The game paints its own texts and the arrows of the warning signs.

Sizes are in the game's metres, which are real metres: a road bike is about 2 m long and the road's walls stand 11.5 m from its middle. The size is what the importer scales each model to: the height, or the length or width where the row says so.

**What stays in code:** the rails and their sleepers (they follow the ground), the halls and galleries of the excavation (the engine's), the arrows on the warning signs (painted by the game), the dunes, the rock and the sky.

**Made and imported:** `gm_headframe`, `gm_sheave_wheel`, `gm_trestle`, `gm_ore_cart`, `gm_gas_station`, `gm_pumpjack_base`, `gm_pumpjack_beam`, `gm_pumpjack_crank`, `gm_viaduct`, `gm_pueblo`, `gm_cactus_a`, `gm_cactus_b`, `gm_cactus_c`, `gm_curve_sign`, `gm_lantern_post`, `gm_crates`, `gm_barrels`, `gm_ore_heap`, `gm_locomotive`, `gm_general_store`, `gm_assay_office`, `gm_water_tower`, `gm_windmill`, `gm_stamp_mill`, `gm_mine_entrance`, `gm_wagon`, `gm_dynamite_shed`, `gm_skull_sign`, `gm_rock_arch`. **Left in code:** `gm_tumbleweed` (Meshy did not manage it; the code's is good) (see [models.md](models.md#props-of-gold-mine)).

## Settings for every model

- **Mode:** Text to 3D. Export as GLB.
- **Topology:** triangles; **target polycount** as in the table. **Export it remeshed** (Remesh, triangles, target polycount; about 50% above the table's count leaves fewer errors): Meshy's model before the remesh has millions of triangles.
- **Texture:** base colour (the game ignores the normal and metal-roughness maps of props).
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Add to the end of every prompt:**
  > stylized low-poly game asset, American Old West desert at golden dusk, sun-bleached weathered wood, rusty iron, red sandstone and adobe, warm orange light, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no numbers, no logos
- **Negative prompt** (where Meshy offers one):
  > text, letters, numbers, logo, brand, emblem, trademark, signage text, prices, ground plane, base, pedestal, multiple objects, people, horses, photorealistic, noisy texture

Check each result before sending it: Meshy likes to write "GAS", "SALOON", "MINE" or "GOLD" on signs and buildings, and numbers on pumps. Where it does, regenerate it.

**What turns.** The pumpjack nods and its crank turns (`Nod`, `Crank`), and the headframe's winding wheels turn (`SHEAVE_SPIN`): each is asked for as separate models, the frame apart from what moves, so that the game can turn them.

## The models

**Priority:** **A** replaces what the code builds now, the most seen first; **B** fills the mining town and adds variety; **C** later or optional.

**Replaces** says which of the code's pieces each takes the place of.

| Name | What | Size in the game | Triangles | Priority | Replaces | Where |
|---|---|---|---|---|---|---|
| `gm_headframe` | Timber headframe over a mine shaft, without its wheels | 17 m high to the wheels' axle, 20 m in all | 2,000 | A | `Headframe` (its tower) | Beside the road over the top and in the town |
| `gm_sheave_wheel` | Headframe's winding wheel, spoked iron | 3.6 m across | 400 | A | `Headframe` (its wheels) | On the headframe, two of them, turning |
| `gm_trestle` | Timber trestle bridge carrying a mine rail high over a road | 49 m long (24.5 m each side of its middle), the rail 7 m up, 23 m clear between its inner bents | 2,500 | A | `Trestle` | Over the road at the canyon's mouth |
| `gm_ore_cart` | Small iron mine cart heaped with ore with flecks of gold | 1.6 m long | 600 | A | `Cart` | On the rails, in trains |
| `gm_gas_station` | Roadside gas station: pumps under a flat canopy, a small shop behind, a tall blank sign pole | 30 m long | 3,000 | A | `GasStation` | On the blind crest of the dunes |
| `gm_pumpjack_base` | Oil pumpjack without its beam: its A-frame, its base, its motor and its crank's axle | 6 m high | 1,200 | A | `Pumpjack` (its frame) | On the tops of the dunes, several |
| `gm_pumpjack_beam` | Oil pumpjack's walking beam with its horse head and its pitman arms | 9 m long | 800 | A | `Pumpjack` (its beam) | On its frame, nodding |
| `gm_pumpjack_crank` | Oil pumpjack's crank: two arms with their counterweights on an axle | 3 m across | 400 | A | `Pumpjack` (its crank) | On its frame, turning |
| `gm_viaduct` | Concrete highway viaduct crossing high over a road, on columns, with railings | 59 m long (29.5 m each side of its middle), 13 m wide, its deck 14 m over the road, its columns beyond the walls | 2,000 | A | `Overpass` | Across the road in the dunes |
| `gm_pueblo` | Cluster of flat-roofed adobe houses, some of two floors, wooden beams sticking out, ladders, a dry tree | 25 m across | 3,000 | A | `Pueblo` | On the outside of a bend on the way back |
| `gm_curve_sign` | Big diamond road sign on a tall post, its face blank and plain | 3.2 m corner to corner, its middle 6.2 m up | 300 | A | `CurveSign` (its post and board) | Before the bends |
| `gm_lantern_post` | Wooden post with an old oil lantern hanging from an arm | 3.4 m high | 300 | A | The lanterns | Along the town and the rails |
| `gm_cactus_a`, `gm_cactus_b`, `gm_cactus_c` | Saguaro cacti, three shapes: one arm, two arms, a young one without arms | 7 m, 9 m and 3 m high | 400 each | A | `Cacti` | Scattered over the desert, many copies |
| `gm_tumbleweed` | Dry tumbleweed, a round tangle of twigs | 1.4 m across | 400 | A | `Tumbleweed` | Rolling across the road |
| `gm_crates` | Pile of wooden crates, some marked with blank stencil panels | 2.5 m high | 600 | A | `Pile` (crates) | By the rails and in the town |
| `gm_barrels` | Group of wooden barrels, some on their sides | 1.8 m high | 600 | A | `Pile` (barrels) | By the rails and in the town |
| `gm_ore_heap` | Heap of broken ore rock with glints of gold | 3 m high | 500 | A | `Pile` (ore) | At the foot of the headframes |
| `gm_locomotive` | Small mine locomotive, a boxy engine with a short chimney, on four small wheels | 3.5 m long | 1,200 | B | | Heading a train of carts |
| `gm_general_store` | Wooden false-front general store with a porch and a boardwalk | 9 m high | 2,000 | B | | The mining town by the start straight |
| `gm_assay_office` | Small wooden assay office with a barred window and a chimney | 6 m high | 1,500 | B | | The mining town |
| `gm_water_tower` | Wooden water tank on a timber trestle tower | 14 m high | 1,200 | B | | The mining town and by the rails |
| `gm_windmill` | Farm windpump: a steel lattice tower and its many-bladed wheel | 12 m high | 1,000 | B | | The dunes and the pueblo |
| `gm_stamp_mill` | Ore stamp mill: a tall timber building stepping down a slope, with a chute | 18 m high | 2,500 | B | | Beside the town, on the mountain's foot |
| `gm_mine_entrance` | Timbered mine adit in a rock face, its frame of heavy beams | 8 m high, 10 m wide | 800 | B | | Beside the road, where rails go into the rock |
| `gm_wagon` | Old covered wagon with big wooden wheels | 4 m high | 1,200 | C | | The town and the pueblo |
| `gm_dynamite_shed` | Small stone powder house with an iron door | 4 m high | 600 | C | | Out of town, on its own |
| `gm_skull_sign` | Cattle skull on a wooden post | 2.5 m high | 300 | C | | Here and there in the dunes |
| `gm_rock_arch` | Red sandstone natural arch | 30 m high | 1,500 | C | | Far off in the desert, seen from the dunes |

## The prompts

Each prompt below is followed by the shared ending (see [Settings for every model](#settings-for-every-model)).

- **`gm_headframe`:** A tall timber mine headframe over a shaft, a tapering tower of heavy weathered beams with cross bracing, a back leg slanting down to the side, a platform at the top with two empty axle bearings for winding wheels, a ladder up one side, no wheels.
- **`gm_sheave_wheel`:** A single large iron winding wheel of a mine headframe, a rim with a groove, many thin straight spokes, a hub on a short axle, rusty dark iron.
- **`gm_trestle`:** A long timber trestle bridge carrying a narrow mine railway high across a road, two tall bents of crossed timber posts either side of a wide open span in the middle, a timber truss over the span, the rails and sleepers along its top, a wide open passage underneath.
- **`gm_ore_cart`:** A small iron mine ore cart, a bin wider at the top with a dark rim and riveted straps, on a low frame with four small iron wheels, heaped with broken grey rock with flecks of gold.
- **`gm_gas_station`:** A small old roadside gas station in the desert, two fuel pumps under a flat canopy on posts, a little shop building with a big window behind, a tall sign pole with a blank round sign, sun-faded white paint and red trim.
- **`gm_pumpjack_base`:** The base of an oil pumpjack without its walking beam, a steel A-frame sampson post with an empty bearing on top, a long skid base, an electric motor and gearbox at the back with a crank axle sticking out each side, a wellhead in front, no beam, no crank arms.
- **`gm_pumpjack_beam`:** The walking beam of an oil pumpjack on its own, a long steel I-beam with a curved horse head at its front end, a bearing in its middle, two pitman arms hanging from its back end, rusty orange steel.
- **`gm_pumpjack_crank`:** The crank of an oil pumpjack on its own, two crank arms on a short axle, each with a heavy rectangular counterweight, rusty steel.
- **`gm_viaduct`:** A long concrete highway viaduct crossing high over a desert road, a flat deck with low railings, carried on two pairs of tall square concrete columns well apart, a wide open passage underneath, weathered pale concrete.
- **`gm_pueblo`:** A cluster of flat-roofed adobe houses of a desert pueblo, rounded earthen walls in warm ochre, some houses of two floors stepping back, wooden roof beams sticking out under the roofs, wooden ladders against the walls, small dark windows and doors, a dry dead tree beside them.
- **`gm_curve_sign`:** A big diamond-shaped road warning sign on a tall single steel post, the board plain and blank on both faces, a thin dark rim, a little rust on the post.
- **`gm_lantern_post`:** A weathered wooden post with an arm at the top, an old oil lantern with a glowing amber glass hanging from the arm.
- **`gm_cactus_a`:** A tall saguaro cactus with one arm curving up, ribbed green column.
- **`gm_cactus_b`:** A tall saguaro cactus with two arms curving up on opposite sides, ribbed green column.
- **`gm_cactus_c`:** A young saguaro cactus, a single short ribbed green column without arms.
- **`gm_tumbleweed`:** A dry tumbleweed, a round open tangle of thin pale brown twigs.
- **`gm_crates`:** A pile of old wooden crates, stacked unevenly, some lids nailed shut, blank stencil panels, weathered planks.
- **`gm_barrels`:** A group of old wooden barrels with iron hoops, some standing, one on its side.
- **`gm_ore_heap`:** A heap of broken grey and reddish ore rock, angular chunks, a few glints of gold.
- **`gm_locomotive`:** A small mine locomotive, a low boxy engine with a cab open at the back, a short chimney, a rounded front, four small iron wheels, dark green paint worn to the metal.
- **`gm_general_store`:** An Old West wooden general store with a tall flat false front, a covered porch on posts over a plank boardwalk, big windows, a door, barrels by the door, a blank signboard.
- **`gm_assay_office`:** A small Old West wooden assay office, a single room with a pitched roof, a barred window, a stone chimney, a door with steps.
- **`gm_water_tower`:** An old wooden water tank, a round barrel-like tank of vertical planks with iron hoops and a conical roof, on a tall timber trestle tower with cross bracing, a spout hanging from its side.
- **`gm_windmill`:** A farm windpump, a tall steel lattice tower, at its top a round wheel of many metal blades and a tail vane, a pump rod down to a wooden water tank at its foot.
- **`gm_stamp_mill`:** An old ore stamp mill, a tall timber building stepping down a slope in three levels, a row of iron stamps visible through an opening, a wooden chute down its side, a tin roof.
- **`gm_mine_entrance`:** The timbered entrance of a mine tunnel cut into a red rock face, a frame of heavy wooden beams, dark tunnel inside, rails running into it.
- **`gm_wagon`:** An old covered wagon, a wooden box on four big spoked wheels, a white canvas cover on hoops, a shaft at the front.
- **`gm_dynamite_shed`:** A small square stone powder house, thick walls, a low pitched roof, an iron door, no windows.
- **`gm_skull_sign`:** A bleached cattle skull with long horns nailed to a weathered wooden post.
- **`gm_rock_arch`:** A tall natural arch of red sandstone, weathered and layered, two thick legs and a span, a wide open hole through it.

## Summary

| Priority | Models | Triangles in all (about) |
|---|---|---|
| A | 19 (counting the three cacti) | 20,000 |
| B | 7 | 10,000 |
| C | 4 | 3,500 |

To start with, the **A** rows: they replace all that the code builds today, so that once they are in, the desert's and the mine's pieces can come out of `src/game/desert.rs` and `src/game/mine.rs` and be placed as Space Station's are (`src/game/space.rs`).
