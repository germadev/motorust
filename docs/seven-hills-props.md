# Siete Colinas: props to make with Meshy

These are the props of Siete Colinas ("Seven Hills", a name for now), a circuit for the road bikes through a sunny, hilly city by a bay, with the prompts to model them from with Meshy. The circuit is in the game ([tracks.md](tracks.md#siete-colinas)), its city built in code (`src/game/hill_city.rs`) until these models come: they take the place of what is there, piece by piece.

**Made and in the game** (`tools/import_hill_city.py`, see [models.md](models.md#props-of-the-frozen-canyon)): `hc_cable_car`, `hc_victorian_a`, `hc_victorian_b`, `hc_victorian_c`, `hc_corner_shop`, `hc_church`, `hc_bridge_tower`, `hc_pier_shed`, `hc_ferry_tower`, `hc_tower_pyramid`, `hc_tower_a`, `hc_tower_b`, `hc_start_arch`, `hc_market_stall`, `hc_market_sign`, `hc_fishing_boat`, `hc_sea_lions`, `hc_ferry`, `hc_island_prison`, `hc_flower_bed`, `hc_garden_house`, `hc_park_pavilion`, `hc_cypress`, `hc_parked_car_a`, `hc_parked_car_b`, `hc_tram_shelter` and `hc_street_lamp`. All of priority A is in; left are `hc_ballpark` and `hc_fire_escape_block`.

It takes from the first city of the arcade taxi games of the end of the nineties what makes it fun: a city that is really one big ring, and steep streets in steps, level where another street crosses them, that throw whoever goes down them flat out into the air. The city is an invented one, in the manner of San Francisco: it copies no map, name, sign or brand of the game nor of the real city.

The lap (`tools/seven_hills_layout.py`, 4.83 km, some 70 s):

1. **The square:** the start, before the white church, at the top of the hill.
2. **The great street:** three blocks straight down to the bay, flown off at two crossings, some 90 and 80 m.
3. **The waterfront:** flat out along the piers, to the ferry terminal's clock tower.
4. **The market:** a quick left and right among the stalls.
5. **The red bridge:** up over the bay, the fortress on its island beside it.
6. **The elevated motorway:** long bends over the roofs, past the ballpark.
7. **The centre:** three square corners among skyscrapers.
8. **The painted houses:** three blocks up, light over each crossing.
9. **The street of flowers:** five bends between hydrangeas.
10. **The park:** up past the rotunda, and the square again.

A road bike is about 2 m long, and the walls stand 9 m from the middle of the road (11.5 m on Costa Bits): what the bikes ride through must leave **20 m** clear.

## Settings

- **Mode:** Text to 3D. Export as GLB **after the texture step** (`..._texture.glb`), each file with its model's name (`hc_cable_car.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, flag, ground plane, base, pedestal, multiple objects, people, motorcycle, taxi, transparent, reflections, photorealistic, noisy texture, vivid colours
```

(For `hc_sea_lions`, without `multiple objects`.)

Every model is a generic, original design, with no brand, logo, flag or lettering. Check each result before sending it, and make it again if:

- **a passage is not open right through** (`hc_start_arch`, `hc_bridge_tower`), or is not clearly wide;
- **a house's sides are not flat** (`hc_victorian_*`, `hc_fire_escape_block`): they stand wall to wall, each a little lower than the last;
- **a sign or a front came with lettering** on it;
- **a car came with a maker's badge or grille** that can be recognised, or yellow with a sign on its roof;
- **what is straight came bent** (`hc_bridge_tower`, the skyscrapers, `hc_pier_shed`).

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `hc_cable_car` | Cable car, open at both ends | 8.5 m long, 3.2 m high | 2,500 | A | Going up and down the great street and the climb, six (moved in code) |
| `hc_victorian_a` | Narrow painted house with a round corner tower | 8 m wide, 15 m high | 1,500 | A | Both sides of the climb, many copies, dyed in code |
| `hc_victorian_b` | The same, with a gable and two bay windows | 8 m wide, 14 m high | 1,500 | A | The same, mixed with the first |
| `hc_victorian_c` | The same, with a flat roof and a garage | 8 m wide, 12 m high | 1,200 | A | The same |
| `hc_corner_shop` | Corner building with a shop below | 14 m wide, 13 m high | 1,500 | A | The corners of the crossings, some ten |
| `hc_church` | White church with two spires | 24 m wide, 45 m high | 2,500 | A | The square at the start, one |
| `hc_bridge_tower` | Tower of the red suspension bridge | 22 m between its legs, 70 m high | 1,500 | A | The bridge, two (its deck, cables and hangers in code) |
| `hc_pier_shed` | Long pier warehouse with an arched front | 24 m wide, 45 m long, 14 m high | 1,500 | A | The bay side of the waterfront, six in a row |
| `hc_ferry_tower` | Ferry terminal with a clock tower | 60 m wide, 55 m high | 2,500 | A | The end of the waterfront, one |
| `hc_tower_pyramid` | Skyscraper, a very slender pyramid | 38 m wide, 160 m high | 900 | A | The centre, one, seen from the whole lap |
| `hc_tower_a` | Stepped skyscraper of the thirties | 32 m wide, 100 m high | 900 | A | The centre, four or five |
| `hc_tower_b` | Glass and concrete office tower | 30 m wide, 85 m high | 600 | A | The centre, six or eight |
| `hc_start_arch` | Start and finish arch | 22 m between its legs, 8 m clear, 11 m high | 1,500 | A | Over the finish line, the road through it |
| `hc_flower_bed` | Curved bed of hydrangeas and box hedge | 6 m long, 1.4 m high | 400 | A | Inside the bends of the winding street, some sixty copies |
| `hc_garden_house` | House of the winding street | 12 m wide, 11 m high | 1,500 | B | Round the winding street, eight |
| `hc_market_stall` | Fishermen's market stall | 6 m wide, 3.8 m high | 900 | B | Either side of the market, ten |
| `hc_market_sign` | Round sign of the market, like a ship's wheel | 7 m high | 500 | B | The market's entrance, one |
| `hc_fishing_boat` | Small fishing boat | 11 m long, 7 m high | 1,200 | B | Moored by the market, eight |
| `hc_ferry` | Bay ferry | 45 m long, 14 m high | 1,500 | B | On the bay, two (moved in code) |
| `hc_sea_lions` | Sea lions on a floating raft | 7 m wide, 1.6 m high | 900 | B | The water by the market, four |
| `hc_island_prison` | Old fortress on a rock island | 120 m wide, 45 m high | 2,500 | B | Out in the bay, one, seen from the bridge |
| `hc_cypress` | Wind-bent cypress | 9 m high | 500 | B | The park and the bridge's ends, thirty |
| `hc_park_pavilion` | Domed rotunda with columns | 30 m wide, 38 m high | 2,000 | B | The park, beside its lake, one |
| `hc_ballpark` | Baseball stadium | 130 m wide, 30 m high | 2,500 | B | Beside the elevated motorway, one |
| `hc_parked_car_a` | Old saloon car, parked | 4.8 m long | 900 | B | Across the slope in the streets, outside the walls, forty, dyed in code |
| `hc_parked_car_b` | Small van with round corners, parked | 4.5 m long | 900 | B | The same, mixed with the first |
| `hc_tram_shelter` | Turntable of the cable cars, with its shelter | 12 m wide, 5 m high | 900 | C | The foot of the great street, one |
| `hc_street_lamp` | Street lamp with three globes | 6 m high | 200 | C | Along the streets, a hundred copies |
| `hc_fire_escape_block` | Brick block of flats with fire escapes | 18 m wide, 22 m high | 1,500 | C | Between the climb and the centre, eight |

## What there is already

The stone pines, the cypresses and the other trees of `models/trees/`; Loop Island's two palms; Costa Bits' and the bays' street furniture; the bikes and their riders. No pixel-art people: they belong to Costa Bits alone.

## What needs no model

To be built in code: the road, its tram rails and its crossings, the pavements, the bridge's deck, cables and hangers, the motorway's deck and pillars, the overhead signs with made-up names, the bay with its light fog, and the far houses on the hills.

## The prompts

Whole, to be copied as they are.

**`hc_cable_car`** (2,500 triangles)

```text
A small old-fashioned street cable car, wooden body in dark red and cream, open benches and brass poles at both ends, a glazed cabin in the middle, a raised clerestory roof, small iron wheels, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_victorian_a`** (1,500 triangles)

```text
A narrow three-storey Victorian row house, a round corner turret with a pointed roof, bay windows, carved white trim, front steps up to the door, pale blue walls, flat blank side walls, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_victorian_b`** (1,500 triangles)

```text
A narrow three-storey Victorian row house, a steep decorated front gable, two stacked bay windows, a small porch with columns, front steps, cream walls with muted green trim, flat blank side walls, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_victorian_c`** (1,200 triangles)

```text
A narrow three-storey row house with a flat roof and a deep white cornice, wide square bay windows, a closed garage door at street level, pale ochre stucco walls, flat blank side walls, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_corner_shop`** (1,500 triangles)

```text
A three-storey street corner building with a rounded corner bay, a shop at street level with plain striped awnings and blank signs, flats above with bay windows, muted terracotta walls, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_church`** (2,500 triangles)

```text
A white church with two tall slender twin spires, a round window over three arched doors, wide front steps, pale stone, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_bridge_tower`** (1,500 triangles)

```text
A tall suspension bridge tower, two straight vertical stepped steel legs far apart joined by four horizontal cross beams high above, a wide open passage below the lowest beam, painted dull orange red, perfectly straight and symmetrical, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_pier_shed`** (1,500 triangles)

```text
A long pier warehouse, a monumental plain front with one big arched doorway and a flagless pole, low pitched roof with skylights, cream walls with grey blue trim, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_ferry_tower`** (2,500 triangles)

```text
A long low ferry terminal building with a row of arches and a tall square clock tower in the middle, blank clock face, pale grey stone, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_tower_pyramid`** (900 triangles)

```text
A very tall and slender four-sided pyramid skyscraper, two narrow vertical fins near the top, plain rows of windows, white concrete, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_tower_a`** (900 triangles)

```text
An art deco skyscraper with stepped setbacks, vertical ribs and small windows, pale beige stone, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_tower_b`** (600 triangles)

```text
A plain rectangular office tower with rounded corners, horizontal bands of blue grey windows and pale concrete, a recessed top floor, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_start_arch`** (1,500 triangles)

```text
A very wide race start arch, two sturdy brick pillars far apart and a long straight steel beam high between them, a long blank panel on the beam, small round lamps along the top, a wide open passage, much wider than it is high, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_flower_bed`** (400 triangles)

```text
A long garden bed bordered by a low brick wall, clipped green hedge behind, dense round clusters of pink, blue and white hydrangea flowers, stylized low-poly game asset, sunny Californian coastal city, natural sun-faded colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_garden_house`** (1,500 triangles)

```text
A two-storey Mediterranean revival house, red clay tiled roof, cream stucco walls, an arched door, a balcony with climbing flowers, outside stairs, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_market_stall`** (900 triangles)

```text
An open harbour market stall, a plain blue and white striped awning, crates of fish and crabs on ice, a steaming metal pot, wooden counter, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_market_sign`** (500 triangles)

```text
A large blank round harbour sign shaped like a ship steering wheel on a tall steel post, a red crab figure on top, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_fishing_boat`** (1,200 triangles)

```text
A small wooden fishing boat with a white and blue hull, a little wheelhouse, a mast and coiled nets, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_ferry`** (1,500 triangles)

```text
A white double-decked passenger ferry with a dark blue hull stripe, rows of windows, a small bridge on top, one short funnel, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_sea_lions`** (900 triangles)

```text
A square floating wooden raft with six brown sea lions lying and sitting on it, stylized low-poly game asset, sunny Californian coastal city, natural sun-faded colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_island_prison`** (2,500 triangles)

```text
A small steep rocky island with an abandoned long concrete fortress building on top, a white lighthouse and a water tower, sparse bushes, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_cypress`** (500 triangles)

```text
A coastal cypress tree bent by the wind, twisted bare trunk, flat dense dark green crown leaning to one side, stylized low-poly game asset, sunny Californian coastal city, natural sun-faded colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_park_pavilion`** (2,000 triangles)

```text
A classical open rotunda with a wide ribbed dome on eight pairs of columns, pale terracotta stone, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_ballpark`** (2,500 triangles)

```text
A brick baseball stadium, open horseshoe of dark green stands, a green field inside, six tall floodlight masts, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_parked_car_a`** (900 triangles)

```text
A generic boxy four-door sedan car of the nineteen seventies, plain wheels, chrome bumpers, pale yellow paint, blank number plates, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_parked_car_b`** (900 triangles)

```text
A generic rounded small passenger van of the nineteen sixties, two-tone cream and muted turquoise paint, a plain front with no emblem, blank number plates, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_tram_shelter`** (900 triangles)

```text
A round wooden cable car turntable set in a low ring of paving, a small iron and glass shelter beside it, stylized low-poly game asset, sunny Californian coastal city, painted wood and stucco in muted pastel colours, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_street_lamp`** (200 triangles)

```text
An ornate cast iron street lamp with three round milky glass globes, dark green, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`hc_fire_escape_block`** (1,500 triangles)

```text
A six-storey red brick apartment block with black iron fire escapes on the front, a wooden water tank on its flat roof, flat blank side walls, stylized low-poly game asset, sunny Californian coastal city, weathered concrete, brick and painted steel, slightly sun-faded, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```
