# Loop Island: models to make with Meshy

Loop Island (`assets/circuits/loop_island.ron`) is a roller coaster of a road round an island of green hills under a blue sky, in the spirit of the bright platform games of the early 90s. It has:

- palm trees and sunflowers along the start straight;
- a loop the bikes ride upside down;
- a tunnel through a checkerboard ridge, and waterfalls;
- totem poles on the rolling S-bends;
- a beach road over a lagoon on a wooden bridge.

The engine builds what stands by its road in code, out of boxes and cylinders, for this circuit alone:

- the totem poles and the sunflowers (`src/world/landmarks.rs`);
- the palms, shared with Turbo Bay (`spawn_palms`);
- the sailboat.

These are the models to make with Meshy in their place, as Space Station's and Gold Mine's were (see [gold-mine-props.md](gold-mine-props.md)), with a few more to fill the island. The prefix is `li_`.

**How they get into the game.** The engine is public and keeps its own pieces. The game gets a theme of its own for the island, as Gold Mine's desert is (`src/game/desert.rs`), which places the Meshy models where the circuit's file says. The pieces they replace come out of the engine's part of the file (`totems:`, `sunflowers:`, `palms:`, `boats:`).

**An original island, not a copy.** The circuit takes the mood of those games (blue sky, green hills, checkerboard earth, loops, totems, palms, sunflowers) but none of their own things. So no hedgehog or any of its characters, and no item boxes or monitors. No springs, no star-topped checkpoint posts and no spinning goal signpost. No crabs, badniks or robot enemies of that look, and nothing coloured or shaped after a game's mascot. The golden rings stay the engine's, drawn in code. Every model is a generic, original design, without lettering, numbers or logos.

Sizes are in the game's metres, which are real metres: a road bike is about 2 m long and the road's walls stand 11.5 m from its middle. The size is what the importer scales each model to: the height, or the length or width where the row says so.

**Made and imported** (`tools/import_loop_island.py`, see [models.md](models.md#props-of-loop-island)): `li_totem`, `li_sunflower`, `li_palm_a`, `li_palm_b`, `li_rock_pillar`, `li_bush`, `li_rock_arch`, `li_flower_patch`, `li_tiki_torch`, `li_lighthouse`, `li_hot_air_balloon`, `li_floating_island`, and two more floating islands not in the list, `li_floating_island_wide` (a long one with two palms and a waterfall) and `li_floating_island_twin` (two joined, one higher), `li_sailboat`, and `li_track_bridge`, a wooden bridge, used as a footbridge across the lagoon rather than for the road (its deck is arched, and the road's bridge is the engine's, which the bikes ride). The theme `loop_island` (`src/game/loop_island.rs`) places them: the first four in place of the engine's totems, sunflowers and palms, the rest where the circuit's file says. Meshy made the bush as a relief with a flat back, made round by the importer; the arch came taller for its length (21 m at its 26 m); the clump of tulips came taller than wide (0.9 m across at its 1.2 m). The torch's flame came as a flat card: the game puts it twice, crossed. The bridge's deck came without its planks at one end but for a middle strip; the importer copies them there. The wide floating island's waterfall is split off so that the game makes its water flow.

**What stays in code:** the road and its checkered walls; the loop, which the bikes ride; the tunnel and the wooden bridge, which the road runs through and over; the waterfalls, which run from the cuttings; the golden rings, which spin; the checkerboard soil; the gantries, the billboards and the grandstand; the broadleaf trees; the sea, the hills and the mountains.

## Settings for every model

- **Mode:** Text to 3D. Export as GLB.
- **Topology:** triangles; **target polycount** as in the table. **Export it remeshed** (Remesh, triangles, target polycount; about 50 % above the table's count leaves fewer errors).
- **Texture:** base colour (the game ignores the normal and metal-roughness maps of props).
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Add to the end of every prompt:**
  > stylized low-poly game asset, bright cartoon tropical island, saturated cheerful colours, vivid green grass, warm brown and orange earth, clean flat shading, rounded friendly shapes, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no numbers, no logos
- **Negative prompt** (where Meshy offers one):
  > text, letters, numbers, logo, brand, emblem, trademark, video game character, mascot, hedgehog, ring, spring, monitor, signpost, ground plane, base, pedestal, multiple objects, people, animals, photorealistic, noisy texture

Check each result before sending it: Meshy sometimes carves letters or faces of known characters into totems, and paints numbers on signs. Where it does, or where a model reminds one of a particular game's piece, regenerate it.

## The models

**Priority:** **A** replaces what the engine builds now, the most seen first; **B** fills the island; **C** later or optional.

**Replaces** says which of the engine's pieces each takes the place of.

| Name | What | Size in the game | Triangles | Priority | Replaces | Where |
|---|---|---|---|---|---|---|
| `li_totem` | Carved totem pole of four stacked blocks, each of its own bright colour, big eyes and a beak, wings spread at the top | 7.5 m high to its wings' tips | 1,200 | A | `totems` | Beside the road on the S-bends and the start straight, five of them |
| `li_sunflower` | Tall cartoon sunflower, a big round face of yellow petals, two leaves on its stem | 3 m high | 400 | A | `sunflowers` | In rows along the start straight and the beach road, many copies |
| `li_palm_a` | Cartoon palm tree, a curved ringed trunk, a crown of big drooping fronds | 9 m high | 600 | A | `palms` | In rows along the road, many copies |
| `li_palm_b` | Cartoon palm tree, a shorter, more curved trunk, a smaller crown, a cluster of coconuts | 6 m high | 600 | A | `palms` | Mixed with `li_palm_a` |
| `li_sailboat` | Small cartoon sailboat, round hull, a big white sail with a blue stripe | 8 m long | 800 | A | `boats` | In the round bay, by the islet |
| `li_flower_patch` | Clump of big cartoon tulips in purple, red and white among round leaves | 1.2 m high, 3 m across | 400 | B | | Scattered on the grassy slopes, many copies |
| `li_bush` | Round cartoon bush, a cluster of green spheres, a few berries | 2.5 m high | 300 | B | | On the hills and by the road, many copies |
| `li_rock_pillar` | Tall rock pillar of striped orange and brown earth with a cap of grass on top | 14 m high | 600 | B | | On the hills inside the lap, and in the sea as stacks |
| `li_rock_arch` | Natural arch of checkerboard brown earth with grass on top, a wide hole through it | 18 m high, 26 m wide | 1,000 | B | | On the south shore, in the shallow sea, seen from the beach road |
| `li_beach_hut` | Tiki beach hut on short stilts, a thatched palm-leaf roof, bamboo walls | 5 m high | 800 | B | | On the beach by the lagoon |
| `li_tiki_torch` | Bamboo tiki torch with a flame on top | 2.5 m high | 200 | C | | By the beach huts and the start straight |
| `li_hot_air_balloon` | Round hot air balloon in bright stripes, a wicker basket under it | 18 m high | 800 | C | | Floating in the sky over the island, two or three, drifting |
| `li_lighthouse` | Small cartoon lighthouse, stubby and round, white with a red top | 14 m high | 800 | C | | On the islet in the round bay |
| `li_floating_island` | Small floating island: a chunk of checkerboard earth with grass on top and a palm, roots hanging under it | 12 m across | 800 | C | | High in the sky beyond the waterfalls, bobbing slowly |

## The prompts

Each prompt below is followed by the shared ending (see [Settings for every model](#settings-for-every-model)).

- **`li_totem`:** A cartoon carved wooden totem pole of four stacked square blocks, each painted its own bright colour (purple, orange, blue, red), each block with big round white eyes and a yellow pointed beak on its front, a dark band between the blocks, a pair of wide spread wings on top.
- **`li_sunflower`:** A tall cartoon sunflower, a thick green stem, two big leaves, a large round flower head of bright yellow petals around a brown disc, the face turned to the front.
- **`li_palm_a`:** A tall cartoon palm tree, a gently curved trunk of stacked brown rings, a crown of big glossy drooping green fronds.
- **`li_palm_b`:** A short cartoon palm tree, a strongly curved trunk of stacked brown rings, a small crown of drooping green fronds, a cluster of three coconuts under the crown.
- **`li_sailboat`:** A small cartoon sailboat, a round chubby white hull with a red stripe, a single mast with a big white triangular sail with a blue stripe, a little flag on top.
- **`li_flower_patch`:** A clump of big cartoon tulips, purple, red and white flowers on tall stems among round green leaves.
- **`li_bush`:** A round cartoon bush made of several overlapping green spheres of different sizes, a few small red berries.
- **`li_rock_pillar`:** A tall cartoon rock pillar of layered earth in orange and brown horizontal stripes, slightly wider at the top, a thick cap of bright green grass with an overhanging edge.
- **`li_rock_arch`:** A natural rock arch of brown earth with a checkerboard pattern of light and dark brown squares, two thick legs and a span, a wide hole through it, a thick cap of bright green grass on top.
- **`li_beach_hut`:** A small tiki beach hut on short bamboo stilts, walls of bamboo canes, a big shaggy roof of dried palm leaves, a few steps up to an open front.
- **`li_tiki_torch`:** A bamboo tiki torch, a tall bamboo pole with a woven top holding a bright orange flame.
- **`li_hot_air_balloon`:** A round hot air balloon with bright vertical stripes in red, yellow and blue, ropes down to a small wicker basket hanging under it.
- **`li_lighthouse`:** A small stubby cartoon lighthouse, a round white tower slightly wider at the bottom, a red band, a red gallery and a red domed top over a glowing yellow lantern.
- **`li_floating_island`:** A small floating island, an upside-down cone of brown earth with a checkerboard pattern of light and dark squares, a flat top of bright green grass with one small palm tree, a few roots hanging from its point.

## Summary

| Priority | Models | Triangles in all (about) |
|---|---|---|
| A | 5 | 3,600 |
| B | 5 | 3,100 |
| C | 4 | 2,600 |

To start with, the **A** rows: they replace all that the engine builds for the island. Then the game's theme can place them, and the engine's totems, sunflowers and palms can come out of the circuit's file.
