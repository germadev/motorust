# Atlantis: props to make with Meshy

**None is needed.** Since 2026-12-25 all of it is built in code (`src/game/atlantis.rs` and what is in `src/game/atlantis/`): the harbour's houses and boats, the reef, the temples, the living city's houses and towers, its palaces and guardians, wrecks and submarines, the trench's chimneys and plants, and all that swims. If there are credits to spare, one of these would add what code does worst, a face or a body: `at_colossus`, the seated giants of the avenue, of which there is nothing in the game. The rest of this list is kept for its prompts.

What is to be modelled with Meshy for Atlantis, the hover bikes' lap under the sea: 28 props. Its lap:

1. **The harbour:** the start straight along the mole of an old port, at the end of the day.
2. **The whirlpool:** off the mole and once round the wall of a great whirlpool, down 50 m, ever nearer its throat.
3. **The reef:** out through the water into a tube of glass, past coral, whales and a sunken submarine.
4. **The avenue:** the drowned city, between temples and seated giants, off a jump.
5. **The canals:** the city that is alive, bright and round, in and out of great bubbles of air.
6. **The trench:** flat out from side to side in the dark, by the lights of the deep.
7. **The palace:** up round it, and the great leap: out of the sea, over its surface, down onto the mole.

It is the blue one of the hover circuits. The ruins on the way in are classical, grey and grown over; the city that is alive is **pale blue stone in curves like fins, ribs and shells**, with thin lines of turquoise light and dull gold. Its spirit is that of Zora's Domain and of Otoh Gunga, as its author asked; no building, emblem or creature of theirs is to be copied, and the prompts name none.

A hover bike is about 2 m long, and the track's walls stand 15 m from its middle: what the bikes ride through must leave **36 m** clear.

## Settings

- **Mode:** Text to 3D. Export as GLB, each file with its model's name (`at_temple.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright, centred, its front facing the viewer; animals as they swim, level.
- **What shines or moves is made in code:** lamps, windows, the lines on the stone, and all that swims.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, flag, crown, ground plane, base, pedestal, multiple objects, people, bubbles, water, waves, glowing, transparent, glass dome, reflections, photorealistic, noisy texture
```

(For `at_fish_school`, without `multiple objects`.)

Every model is a generic, original design, with no brand, logo, flag or lettering. Check each result before sending it, and make it again if:

- **a passage is not open right through** (`at_start_gate`, `at_rib_arch`), or it is not clearly wider than it is high;
- **an animal came bent**, or with its mouth or fins stuck to its body: it swims straight and level;
- **the coral or the plants came as thin threads:** they must be thick and solid;
- **there are bubbles or water** stuck to it;
- **what is straight came bent** (`at_column`, `at_canal_bridge`).

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `at_start_gate` | Start and finish arch of the harbour | 36 m between its legs' inner faces, 13 m clear under the beam | 3,000 | A | Over the finish line, the track through it |
| `at_palace` | Palace of the sea, the top of the city | 120 m high | 4,500 | A | Where the lap climbs to the surface, one, seen from most of the city |
| `at_dome_house` | House of the living city | 16 m high | 900 | A | The city and its canals, many copies |
| `at_shell_tower` | Tall house like a spiral shell | 34 m high | 1,200 | A | Among the houses, many copies |
| `at_rib_arch` | Arch of ribs across the track | 36 m between its feet inside, 17 m clear, 26 m high | 1,800 | A | Over the track, in rows, a dozen copies |
| `at_temple` | Drowned temple | 30 m wide, 24 m high, 46 m long | 3,000 | A | Both sides of the avenue, four copies |
| `at_colossus` | Seated giant of the sea | 42 m high | 3,500 | A | Either side of the avenue, four copies |
| `at_column` | Standing column | 22 m high | 400 | A | The avenue and the ruins, many copies |
| `at_whale` | Great whale | 34 m long | 1,800 | A | Round the reef and over the city, three, swimming (moved in code) |
| `at_submarine` | Sunken submarine | 62 m long | 2,500 | A | On the floor beside the glass tube, one |
| `at_coral_fan` | Great fan of coral | 9 m high | 500 | A | The reef and the city, many copies, dyed in several colours |
| `at_coral_tubes` | Cluster of coral tubes | 7 m high | 500 | A | The reef and the city, many copies, dyed in several colours |
| `at_reef_rock` | Rock of the reef | 24 m across, 16 m high | 900 | A | The reef and the trench's edge, many copies |
| `at_sea_lamp` | Lamp post of the track's edge | 5 m high | 250 | A | Both edges of the track under the sea, many copies (its light in code) |
| `at_wreck` | Wreck of a sailing ship | 44 m long | 3,000 | B | The reef, on its side, one, and one in the trench |
| `at_turtle` | Sea turtle | 6 m long | 700 | B | Over the reef, six copies, swimming (moved in code) |
| `at_manta` | Manta ray | 12 m across | 500 | B | Over the city, in threes, swimming (moved in code) |
| `at_fish_school` | Shoal of fish | 12 m long | 700 | B | Everywhere, many copies, swimming (moved in code) |
| `at_angler` | Giant anglerfish of the trench | 16 m long | 1,500 | B | In the dark of the trench, two (its light in code) |
| `at_vent` | Chimney of the deep | 18 m high | 600 | B | The trench, a dozen copies (its smoke in code) |
| `at_glow_plant` | Shining plant of the deep | 8 m high | 400 | B | The trench and the canals, many copies, lit in code |
| `at_kelp` | Giant kelp | 20 m high | 400 | B | The edge of the reef, many copies |
| `at_canal_bridge` | Bridge of the canals | 26 m long, 12 m high | 900 | B | Over the canals beside the track, six copies |
| `at_statue_guard` | Guardian of the living city | 20 m high | 1,500 | B | At the ways into the city and to the palace, six copies |
| `at_lighthouse` | Lighthouse of the harbour | 52 m high | 1,500 | B | The end of the mole, one |
| `at_harbour_house` | House of the harbour | 14 m high | 800 | B | Along the mole and on the island, many copies |
| `at_sail_boat` | Fishing boat with its sail furled | 13 m long | 800 | C | Moored in the harbour, six copies |
| `at_jellyfish` | Giant jellyfish | 10 m high | 500 | C | The city and the trench, many copies, drifting (moved and lit in code) |

Start with these seven, which give the circuit its look: `at_dome_house`, `at_shell_tower`, `at_rib_arch`, `at_temple`, `at_colossus`, `at_whale` and `at_palace`.

## What needs no model

To be built in code: the sea, seen from over it and from under it, and the whirlpool; the light under the water, its haze and its bubbles; the great bubbles of air and their golden frames; the tube of glass; the track, its bridges, barriers and ramps; the sand and the rock of the floor; and all that moves or shines.

## The prompts

Whole, to be copied as they are.

**`at_start_gate`** (3,000 triangles)

```text
A very wide ceremonial harbour gate, two thick round stone towers very far apart, one long straight horizontal beam high between them, a big bronze trident standing on the middle of the beam, two stone dolphins at its ends, a wide open passage below, much wider than it is high, stylized low-poly game asset, old mediterranean harbour, warm cream stone, weathered wood, faded blue paint, dull bronze fittings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_palace`** (4,500 triangles)

```text
A monumental palace under the sea, one tall central spire like a closed seashell standing on end, four lower spires round it, great curved ribs like the fins of a fish joining them, tall pointed open archways at its foot, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_dome_house`** (900 triangles)

```text
A round house like a smooth sea urchin shell, a low dome with curved ribs, one tall oval doorway, small round windows, a fin shaped crest on its top, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_shell_tower`** (1,200 triangles)

```text
A tall slender tower like a spiral seashell standing on end, winding upwards to a point, a ribbon of small oval windows following the spiral, an open oval doorway at its foot, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_rib_arch`** (1,800 triangles)

```text
A very wide open archway made of two giant curved ribs like the fins of a fish that meet at a pointed top, thin and elegant, joined by a small carved shell at the top, a wide open passage below, wider than it is high, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_temple`** (3,000 triangles)

```text
A ruined ancient temple with a low triangular roof over rows of thick fluted columns, one corner of the roof broken off, two columns snapped, wide steps all round, stylized low-poly game asset, ancient temple ruins long under the sea, weathered grey white marble, a few patches of dull pink coral and dark green seaweed, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_colossus`** (3,500 triangles)

```text
A colossal ancient stone statue of a bearded king of the sea in a long robe, sitting upright on a massive square throne, both hands resting on his knees, calm face, looking forward, cracked and worn, stylized low-poly game asset, ancient temple ruins long under the sea, weathered grey white marble, a few patches of dull pink coral and dark green seaweed, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_column`** (400 triangles)

```text
One tall thick fluted ancient column with a simple capital and a square foot, chipped edges, perfectly straight and upright, stylized low-poly game asset, ancient temple ruins long under the sea, weathered grey white marble, a few patches of dull pink coral and dark green seaweed, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_whale`** (1,800 triangles)

```text
A giant blue whale swimming straight and level, long smooth body, pale grooved throat, small dorsal fin, wide horizontal tail, long side fins spread out, dull slate blue, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_submarine`** (2,500 triangles)

```text
An old rusty sunken submarine lying level, a long rounded hull with one large torn hole in its side, a tall conning tower with a bent periscope, a bent propeller, dull grey and rust brown metal, no numbers, a few patches of seaweed, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_coral_fan`** (500 triangles)

```text
A giant fan coral, one flat fan of thick rounded branches on a short stem, solid chunky branches, dull rose pink, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_coral_tubes`** (500 triangles)

```text
A cluster of seven thick upright coral tubes of different heights with open rounded tops, joined at their foot, dull ochre orange, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_reef_rock`** (900 triangles)

```text
A big rounded underwater reef rock with ledges and hollows, covered in low cushions of coral and seaweed, dull grey brown stone with patches of dull pink, ochre and green, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_sea_lamp`** (250 triangles)

```text
A slender street lamp shaped like a curled sea plant, a thin curved stem of pale blue stone ending in a hanging pale glass ball held by a small dull gold shell, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_wreck`** (3,000 triangles)

```text
An old wooden sailing ship wreck without sails, broken in two halves lying close together, ribs of the hull showing, two snapped masts, dark brown and grey waterlogged wood, patches of seaweed, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_turtle`** (700 triangles)

```text
A sea turtle swimming level, four flippers spread out, smooth oval shell with a simple pattern of plates, dull olive green and brown, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_manta`** (500 triangles)

```text
A manta ray gliding level seen from above, wide pointed wings slightly raised, short head horns, long thin tail, dark slate back and pale belly, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_fish_school`** (700 triangles)

```text
A small shoal of nine simple silver fish swimming close together all facing the same way, touching each other so that they form one object, dull silver with blue backs, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_angler`** (1,500 triangles)

```text
A giant deep sea anglerfish, round heavy body, huge closed mouth with long uneven teeth, small eyes, a thin rod on its forehead ending in a small ball, dark brown grey skin, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_vent`** (600 triangles)

```text
A tall crooked deep sea chimney of rock, several narrow pipes of different heights grown together, open tops, black and dark brown crusted stone with pale yellow edges, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_glow_plant`** (400 triangles)

```text
A strange deep sea plant, five thick curved stalks rising from one root, each ending in a smooth round bulb, dark teal stalks and pale turquoise bulbs, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_kelp`** (400 triangles)

```text
A tall giant kelp plant, three long upright wavy stems close together with broad solid leaves along them, dull olive green and brown, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_canal_bridge`** (900 triangles)

```text
A slender arched footbridge, its deck one smooth curve, its railings like the fins of a fish, open below, cut straight at both ends, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_statue_guard`** (1,500 triangles)

```text
A tall slender stone guardian with the head of a seahorse and a long fish tail coiled below, holding a long spear upright against its chest, standing on its coiled tail, stylized low-poly game asset, graceful fantasy city under the sea, smooth pale blue stone carved in flowing curves like fins and shells, thin inlaid lines of light turquoise, dull gold trim, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_lighthouse`** (1,500 triangles)

```text
A tall ancient lighthouse in three stepped tiers, a square one, an eight sided one and a round one on top, an open lantern room with columns, a small domed roof with a bronze shell on its tip, stylized low-poly game asset, old mediterranean harbour, warm cream stone, weathered wood, faded blue paint, dull bronze fittings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_harbour_house`** (800 triangles)

```text
A block of three narrow harbour houses joined side by side, different heights, flat tiled roofs, wooden shutters, one arched doorway, one small balcony, stylized low-poly game asset, old mediterranean harbour, warm cream stone, weathered wood, faded blue paint, dull bronze fittings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_sail_boat`** (800 triangles)

```text
A small wooden fishing boat with one short mast and a furled triangular sail, high pointed bow, a pair of oars laid inside, stylized low-poly game asset, old mediterranean harbour, warm cream stone, weathered wood, faded blue paint, dull bronze fittings, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`at_jellyfish`** (500 triangles)

```text
A giant jellyfish, a smooth round bell with a scalloped edge, six thick wavy tentacles close together hanging straight down, pale lilac and pale blue, solid not transparent, stylized low-poly game asset, natural muted colours, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```
