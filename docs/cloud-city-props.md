# The city in the clouds: props to make with Meshy

These are the props to model with Meshy for the city in the clouds, a circuit planned for the hover bikes, over a sea of clouds at dawn: its models are made and prepared by `tools/import_clouds.py`, and the engine has its sea of clouds, its dawn and its storms; its lap is still to be made. Its lap, some 7 km as planned:

1. **The grand terrace:** the start straight along the top of a white city, between domes, windmills and winged statues.
2. **The steps of the city:** three jumps down, from each terrace to the one below, the second landing in a banked bend.
3. **The balcony road:** a long fast bend on a bridge round the outside of the city, among balloons and cable cars.
4. **The sea of clouds:** a wide flat-out stretch low over the clouds, raising wisps of them, airships alongside.
5. **The storm:** through a gate and into a black thundercloud: rain, little to be seen but the lamps of the track's edge, and lightning on the masts.
6. **The great drop:** out of the storm into the sun, and the longest fall of the lap, through a ring, down to an island.
7. **The islands:** from one floating island to the next, under arches of rock, and up a wide banked spiral round a giant column, back to the terrace.

It is the bright one of the hover circuits: Puerto Neón and the Caldera are of the night and Cañón Helado of the twilight. Its light is a low sun, pink and gold on the white stone and on the tops of the clouds, blue in the shade.

The look is its own. Its spirit, a white city in the sky with windmills and cable cars, is that of places such as *Kingdom Hearts III*'s Scala ad Caelum and Olympus; no shape, emblem or character of theirs is to be copied, and the prompts name none. What sets it apart: cream stone, roofs of **sea-green copper** and trim of **brass**.

A hover bike is about 2 m long, and the track's walls stand 15 m from its middle, as Cañón Helado's: what the bikes ride through must leave **35 m** clear.

## As they came

All twenty-eight are made. Where they are not as the table has them:

- **the houses** are higher for their width than asked for: the block is 26 m high and 17 wide, the tower 34 m high; the block had a loose spike under it, which is flattened;
- **the windmill** ended in a point, as if to hang from a wall, and faced sideways: it has a flat foot now, and is turned to the front;
- **the arcade** had what was left of a wall behind it, in tatters: it is left out, and the arches are open;
- **the start gate** is 39 m high, for 35 m between its legs, and **the ring** 62 m, for 38 clear inside;
- **the statue, the lighthouse and the fountain** ended in points too, and stand on flat feet; the fountain also had a corner of its stem pulled out to a bowl's rim;
- **the storm's gate** is 34.5 m high, for 35 between its legs;
- **the airship, the sailing ship, the glider and the cabin of the cable car** came sideways, and are turned to the front;
- **the planter** is a stone box that stands on the ground instead of hanging from a balcony, 8 m long: for the edges of the terraces;
- **the birds** came without a texture, and are painted by the importer: white, with slate wing tips and ochre beaks;
- **the islands' grass** came lime green, and is dulled; **the cypress**, a pure dark green, is dyed in that of a tree.

## Settings

- **Mode:** Text to 3D. Export as GLB, each file with its model's name (`cl_windmill.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright, centred, its front facing the viewer.
- **What moves is apart.** The windmill comes without sails, and its sails alone (`cl_sails`), so that they turn.
- **Clouds, water, cables and lightning are not Meshy's:** they are made in code.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, flag, crown, heart, key, ground plane, base, pedestal, multiple objects, people, clouds, smoke, water, lightning, glowing, transparent, reflections, photorealistic, noisy texture
```

(For `cl_statue`, without `pedestal`; for `cl_birds`, without `multiple objects`.)

Every model is a generic, original design, with no brand, logo, flag or lettering. Check each result before sending it, and make it again if:

- **a passage is not open right through** (`cl_start_gate`, `cl_rock_arch`, `cl_ring_gate`, `cl_storm_gate`), or the gates and the arch are not clearly wider than they are high;
- **what is round came oval or bent** (`cl_ring_gate`, `cl_sails`): the sails turn, and it shows;
- **the windmill came with sails**, or the sails with a tower;
- **it has clouds** stuck to it as white lumps;
- **what is straight came bent** (`cl_arcade`, `cl_quay`, `cl_pillar`): the arcades stand end to end.

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `cl_start_gate` | Start and finish arch of the city | 35 m between its legs' inner faces, 12 m clear under the beam | 3,000 | A | Over the finish line, the track through it |
| `cl_citadel` | The great tower at the top of the city | 110 m high | 4,000 | A | The top of the city, one, seen from most of the lap |
| `cl_house_block` | Block of terraced houses | 18 m high, 24 m wide | 1,200 | A | The terraces, both sides of the track, many copies |
| `cl_house_tower` | Narrow house with a round turret | 26 m high | 900 | A | Among the blocks, many copies |
| `cl_windmill` | Windmill without its sails | 30 m high | 900 | A | The terraces and the islands, a dozen copies |
| `cl_sails` | Sails of the windmill, alone | 24 m across | 500 | A | On each windmill, turning (moved in code) |
| `cl_arcade` | Straight run of arches that holds up a terrace | 20 m high, 30 m long | 900 | A | Under the terraces and beside the track, end to end, many copies |
| `cl_pillar` | Giant column that comes up out of the clouds | 60 m high | 700 | A | Under the bridges and round the track, many copies |
| `cl_island_big` | Floating island with a flat top | 90 m across, 70 m high | 1,500 | A | Round the lap, over the clouds, six or seven, each turned its own way |
| `cl_island_small` | Small floating rock | 22 m across | 500 | A | Everywhere round the lap, some thirty copies, bobbing slowly (moved in code) |
| `cl_rock_arch` | Arch of floating rock across the track | 35 m between its feet inside, 16 m clear, 34 m high | 1,500 | A | Over the track, two or three |
| `cl_ring_gate` | Ring the bikes fly through | 38 m clear inside, 46 m across | 1,200 | A | Over the track at the jumps, three or four |
| `cl_balloon` | Hot air balloon | 24 m high | 700 | A | Round the whole lap, some twenty copies, in three or four colours (dyed in code) |
| `cl_airship` | Airship | 70 m long | 2,500 | A | Alongside the low stretch and over the city, three, moving (moved in code) |
| `cl_storm_rod` | Lightning mast | 45 m high | 900 | A | Both sides of the track inside the storm, a dozen copies (its lightning in code) |
| `cl_storm_gate` | Gate at the way into the storm | 35 m between its legs inside, 14 m clear | 2,000 | B | Over the track, where it goes into the storm and where it comes out |
| `cl_sky_ship` | Sailing ship that flies | 38 m long | 2,800 | B | Moored at the quay and flying by the city, two |
| `cl_glider` | Small glider | 9 m across | 500 | B | In flocks over the clouds, eight copies, moving (moved in code) |
| `cl_cable_car` | Cabin of the cable car | 6 m high | 600 | B | On cables between the terraces, six copies, moving (cables and movement in code) |
| `cl_cable_tower` | Pylon of the cable car | 32 m high | 600 | B | The terraces and the islands, six copies |
| `cl_quay` | Quay for airships | 16 m high, 40 m long | 1,500 | B | The edge of the city and the big islands, three copies |
| `cl_fountain` | Fountain without water | 8 m high | 700 | B | The squares of the terraces, two copies (its water in code) |
| `cl_statue` | Winged statue on its column | 28 m high | 1,200 | B | Either side of the grand terrace, four copies |
| `cl_beacon` | Lighthouse of the clouds | 48 m high | 1,000 | B | On an island by the low stretch, one, and one by the storm |
| `cl_light_marker` | Lamp post of the track's edge | 3 m high | 200 | B | Both edges of the track, many copies |
| `cl_cypress` | Tall slim tree in a stone pot | 9 m high | 300 | C | The terraces, many copies |
| `cl_planter` | Hanging garden on a balcony | 4 m high, 10 m long | 400 | C | The walls of the terraces, many copies |
| `cl_birds` | Three large white birds in flight | 10 m across together | 400 | C | Over the clouds, a few flocks, moving (moved in code) |

Start with these seven, which give the circuit its look: `cl_house_block`, `cl_windmill`, `cl_sails`, `cl_citadel`, `cl_island_big`, `cl_balloon` and `cl_start_gate`.

## What needs no model

To be built in code: the sea of clouds and the wisps the bikes raise off it; the storm, its rain and its lightning; the track, its bridges, barriers and ramps; the terraces' ground; the cables of the cable cars, and all that moves.

## The prompts

Whole, to be copied as they are.

**`cl_start_gate`** (3,000 triangles)

```text
A very wide ceremonial race start arch, two slender round towers with copper domes very far apart, one long straight horizontal stone beam high between them, two crossed brass wings in the middle of the beam, a wide open passage below, much wider than it is high, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_citadel`** (4,000 triangles)

```text
A monumental tall citadel tower in five round stepped tiers, each narrower than the one below, arcades of tall arches round each tier, a big copper dome at the top with a long brass spire, four slender turrets round its foot, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_house_block`** (1,200 triangles)

```text
A block of four narrow terraced houses of different heights joined side by side, rounded corners, low copper roofs, small arched windows, one balcony, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_house_tower`** (900 triangles)

```text
A tall narrow house with a round turret on one corner, a conical copper roof on the turret, arched windows, an outside stair up one side, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_windmill`** (900 triangles)

```text
A tall slender round windmill tower, slightly tapering, a copper dome cap with a short thick brass axle sticking out of its front, no sails, a round balcony halfway up, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_sails`** (500 triangles)

```text
A windmill rotor seen from the front, eight long cream canvas sails like petals on thin brass frames round a small brass hub, flat, perfectly round and symmetrical, no tower, stylized low-poly game asset, graceful fantasy flying machine, cream canvas, polished brass fittings, warm varnished wood, sea-green details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_arcade`** (900 triangles)

```text
A straight wall of five tall round stone arches side by side, a flat top with a low parapet, straight cut ends, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_pillar`** (700 triangles)

```text
A giant tall round stone column, fluted, a wide flat capital with brass bands at its top, wider and rougher at its foot, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_island_big`** (1,500 triangles)

```text
A big floating island, a wide flat grassy top and a long rough cone of rock hanging below it, a few bushes, stylized low-poly game asset, floating island in the sky, pale grey layered rock, soft green grass on top, big flat facets, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_island_small`** (500 triangles)

```text
A small floating rock, a little grass and one twisted small tree on its flat top, a pointed ragged underside, stylized low-poly game asset, floating island in the sky, pale grey layered rock, soft green grass on top, big flat facets, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_rock_arch`** (1,500 triangles)

```text
A huge natural stone arch floating in the sky, two thick rough feet very far apart joined by a heavy curved span, both feet ending in ragged hanging points, grass on its top, a wide open passage under it, much wider than it is high, stylized low-poly game asset, floating island in the sky, pale grey layered rock, soft green grass on top, big flat facets, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_ring_gate`** (1,200 triangles)

```text
A huge thin upright ring standing on its edge, seen from the front, a round band of cream stone with a brass inner rim and eight small brass fins round it, completely open and empty in the middle, perfectly round, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_balloon`** (700 triangles)

```text
A hot air balloon, a big round envelope of wide vertical cream and pale stripes, a small wicker basket hanging close below on short thick ropes, stylized low-poly game asset, graceful fantasy flying machine, cream canvas, polished brass fittings, warm varnished wood, sea-green details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_airship`** (2,500 triangles)

```text
A long elegant airship, a slim cream canvas hull with brass ribs, a varnished wooden gondola with round windows under it, four small tail fins, two propeller pods without blades on short arms, stylized low-poly game asset, graceful fantasy flying machine, cream canvas, polished brass fittings, warm varnished wood, sea-green details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_storm_rod`** (900 triangles)

```text
A tall lightning mast, a thick tapering steel lattice pole with three big copper coil rings at its top and a round brass ball at the tip, four thick braces at its foot, stylized low-poly game asset, built to stand in a storm, dark blue-grey steel, worn brass, copper coils, heavy and sturdy, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_storm_gate`** (2,000 triangles)

```text
A very wide heavy storm gate, two thick steel towers with copper coils very far apart, one straight thick horizontal beam high between them, a row of small amber lamps along the beam, a wide open passage below, much wider than it is high, stylized low-poly game asset, built to stand in a storm, dark blue-grey steel, worn brass, copper coils, heavy and sturdy, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_sky_ship`** (2,800 triangles)

```text
A flying wooden sailing ship, a rounded varnished hull with a brass keel, two short masts with fan-shaped cream sails, two small side wings like fins, stylized low-poly game asset, graceful fantasy flying machine, cream canvas, polished brass fittings, warm varnished wood, sea-green details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_glider`** (500 triangles)

```text
A small one-person glider with wide curved canvas wings like a seagull, an open wooden seat, a short tail, no propeller, no pilot, stylized low-poly game asset, graceful fantasy flying machine, cream canvas, polished brass fittings, warm varnished wood, sea-green details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_cable_car`** (600 triangles)

```text
A small rounded cable car cabin, big windows, a copper roof, a thick brass hanger arm going up from its roof with two wheels at the end, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_cable_tower`** (600 triangles)

```text
A tall slender cable car support tower, two stone legs leaning together, a short straight brass crossbar at the top with two pulley wheels at each end, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_quay`** (1,500 triangles)

```text
A long straight stone pier on two arches, brass bollards along its edge, a small wooden crane, a round copper-roofed kiosk at its end, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_fountain`** (700 triangles)

```text
A round three-tiered stone fountain, wide shallow empty bowls, a brass bird with open wings at its top, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_statue`** (1,200 triangles)

```text
A statue of a tall robed figure with two big folded wings and a smooth featureless face, holding up a brass ring in both hands, on a tall round column, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_beacon`** (1,000 triangles)

```text
A tall slender lighthouse, a round lantern room with a copper dome at the top, a brass lens inside, a spiral of small windows round the tower, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_light_marker`** (200 triangles)

```text
A short thick marker post, a cream stone post with a round pale lamp held in a brass claw at its top, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_cypress`** (300 triangles)

```text
A tall slim cypress tree, smooth dense dark green shape like a flame, growing in a round cream stone pot, stylized low-poly game asset, cream white stone, soft dark green, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_planter`** (400 triangles)

```text
A long stone balcony planter overflowing with thick green ivy and pale pink flowers that hang down over its front, stylized low-poly game asset, elegant fantasy city high in the sky, cream white stone, sea-green weathered copper roofs, thin brass trim, dark blue window openings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`cl_birds`** (400 triangles)

```text
Three large white crane birds flying close together in a line, long wings spread wide, long necks stretched forward, stylized low-poly game asset, white feathers, dark wing tips, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```
