# Lomo del Dragón: props to make with Meshy

These are the props to model with Meshy for Lomo del Dragón ("Dragon's Back", a name for now), a motocross circuit, with the prompts to make them from. All twenty-eight are made and in the game. The town's (`dr_dome_house`, `dr_dome_tower`, `dr_dome_hall`, `dr_landing_pad`) and `dr_sky_car` came last: until then they were built in code, and since 2026-12-25 those and the models stand side by side (`src/game/dragon/town.rs`).

It was asked for "in the world of Dragon Ball". It takes from it what makes it fun to ride through: a tournament of martial arts, needles of rock in the mist, an island beach, a desert of craters, white domes in the distance, and a road along a dragon's back in the sky. **It copies nothing of it:** no character, name, emblem, vehicle or building of the series, and the prompts name none. The dragon is an eastern one of our own; the seven orbs are lights of seven colours, with no star in them.

The lap, as planned (some 2.7 km, 75 to 80 s):

1. **The tournament:** the start between the stands and through the great gate, past the hall.
2. **The needles:** jumps from one peak of rock to the next, among pines and mist, one landing in a banked bend.
3. **The beach:** soft sand by a turquoise sea, past a house on stilts and between palms, the city of domes across the water.
4. **The desert of craters:** the roughest ground: doubles, tables, and the great jump from crater to crater, among split mountains and rocks that float.
5. **The dragon:** up its tail and along its back over golden clouds, bend after bend, its scales for whoops, and off its head, between the horns, down to the tournament.

The dragon is alive: its body is the road, so it lies still, but its whiskers, its mane, its eyes and the clouds round it move (in code).

By day: a high sun, a blue sky and white clouds, golden light round the dragon. Colours are soft and a little faded, never harsh.

A motocross bike is about 2 m long, and the track is some 12 m wide between its walls: what the bikes ride through must leave **14 m** clear, and some 8 m in height.

## Settings

- **Mode:** Text to 3D. Export as GLB **after the texture step** (`..._texture.glb`), each file with its model's name (`dr_temple.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright, centred, its front facing the viewer.
- **Made in code, not with Meshy:** the arena's flagstones and stands, the earth, the water, the clouds, the dragon's long body, the seven orbs, and all that glows.
- **Negative prompt**, for all:

```text
text, letters, numbers, symbols, logo, brand, emblem, star, flag, ground plane, base, multiple objects, people, character, clouds, smoke, water, glowing, transparent, reflections, photorealistic, noisy texture, vivid colours
```

Every model is a generic, original design. Check each result before sending it, and make it again if:

- **a passage is not open right through** (`dr_start_gate`, `dr_rock_arch`), or is not clearly wider than it is high;
- **the top of the dragon's head is not a smooth, open way** from the neck to the brow, with nothing between the horns: the bikes ride over it and jump off it;
- **a sign, a symbol or a star** came on it;
- **it looks like a character, a vehicle or a house of a known series**;
- **a crest plate came bent or in a row** (`dr_dragon_crest`);
- **what is round came oval** (the domes, `dr_landing_pad`);
- **a car or a bus came with wheels**.

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `dr_start_gate` | Start and finish gate of the tournament | 16 m between its legs' inner faces, 9 m clear under the beam | 3,000 | A | Over the finish line, the track through it |
| `dr_temple` | Great hall of the tournament | 40 m wide, 26 m high | 3,000 | A | Behind the start's grandstand, one |
| `dr_stone_lantern` | Stone lantern of the track's edge | 2.2 m high | 250 | A | Both edges of the track round the tournament and on the peaks, many copies |
| `dr_karst_a` | Tall needle of rock | 70 m high, 22 m wide | 900 | A | Round the lap in the mist, some thirty copies, each turned its own way |
| `dr_karst_b` | Group of three rounded peaks | 48 m high, 50 m wide | 1,100 | A | The same, mixed with the first |
| `dr_rock_arch` | Arch of rock across the track | 16 m between its feet inside, 9 m clear, 20 m high | 1,500 | A | Over the track among the peaks and in the desert, two or three |
| `dr_pine` | Crooked mountain pine | 7 m high | 500 | A | The peaks and the arena's gardens, many copies |
| `dr_dome_house` | Small round house | 9 m high, 13 m across | 700 | A | The city across the water, seen from the peaks and the beach, many copies |
| `dr_dome_tower` | Tower of stacked domes | 55 m high | 1,200 | A | The city across the water, seen from the peaks and the beach, a dozen copies |
| `dr_sky_car` | Flying car | 5 m long | 700 | A | Over the city and by the peaks, in lines, twenty copies in four colours (moved and dyed in code) |
| `dr_mesa_a` | Split table mountain of the desert | 34 m high, 45 m wide | 1,000 | A | The desert, some fifteen copies |
| `dr_mesa_b` | Rock standing on a narrow neck | 18 m high | 600 | A | The desert, some twenty copies |
| `dr_float_rock` | Floating rock | 8 m across | 400 | A | Over the craters, some thirty copies, bobbing slowly (moved in code) |
| `dr_dragon_head` | Head of the dragon, ridden over the top | 30 m long, 16 m wide, a flat way 12 m wide over the top | 4,000 | A | The end of the dragon's back: the track goes over its head and off its brow |
| `dr_dragon_tail` | Tip of the dragon's tail | 26 m long, 10 m high | 1,200 | A | Where the track gets onto the dragon's back |
| `dr_dragon_crest` | Plate of the dragon's crest | 3.5 m high, 4 m long | 350 | A | Both edges of the dragon's back, at intervals, many copies |
| `dr_orb_stand` | Stand that holds one of the seven orbs | 6 m high | 900 | A | By the track, seven, one in each part of the lap (its orb of light in code) |
| `dr_palm` | Leaning palm | 9 m high | 500 | A | The beach and the islets, many copies |
| `dr_beach_house` | House on stilts | 10 m high | 1,500 | A | The beach, one, close to the track |
| `dr_dome_hall` | Great dome with a ring round it | 70 m across, 40 m high | 1,800 | B | The middle of the city across the water, one |
| `dr_dragon_claw` | Leg and foot of the dragon | 20 m high | 900 | B | Hanging from the dragon's body among the clouds, four |
| `dr_pagoda` | Pagoda | 26 m high | 1,500 | B | On ledges and peaks, four copies |
| `dr_islet` | Sandy islet | 40 m across, 4 m high | 500 | B | The sea by the beach, six copies |
| `dr_junk` | Sailing boat | 16 m long, 15 m high | 1,200 | B | The sea by the beach, four copies (moved in code) |
| `dr_long_neck` | Long-necked dinosaur, grazing | 16 m high, 24 m long | 1,800 | B | The meadows under the peaks and the edge of the desert, four |
| `dr_sky_bus` | Flying bus | 13 m long | 900 | C | Over the city, two copies (moved in code) |
| `dr_landing_pad` | Round platform of the city | 26 m across, 14 m high | 800 | C | The city across the water, two copies |
| `dr_drum` | Great drum of the tournament | 5 m high | 600 | C | Either side of the start gate, four |

## The prompts

### `dr_start_gate`

Start and finish gate of the tournament. 3,000 triangles.

```text
A very wide ceremonial gate of an eastern martial arts arena: two thick round red wooden pillars on square pale stone feet, far apart, joined at the top by a double beam and a long gently curved roof of sea-green tiles with upturned ends. The opening is twice as wide as it is high and completely empty. Straight, symmetrical, front view. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_temple`

Great hall of the tournament. 3,000 triangles.

```text
A large eastern temple hall with two tiers of wide curved roofs in sea-green tiles, upturned corners, pale plaster walls, dark red wooden columns along the front and a broad stone stair up to closed wooden doors. Low and wide, symmetrical. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_stone_lantern`

Stone lantern of the track's edge. 250 triangles.

```text
A stone garden lantern: a square foot, a short thick round post, a square lamp box with one opening on each side and a small curved stone roof with a round knob on top. Pale grey weathered stone, warm cream paper inside the openings. Solid, simple. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_karst_a`

Tall needle of rock. 900 triangles.

```text
A tall slender karst rock pinnacle with steep vertical grey limestone sides streaked with ochre, a rounded top covered in dull green bushes and a few green ledges down its sides. Much higher than wide, one single rock, flat cut bottom. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_karst_b`

Group of three rounded peaks. 1,100 triangles.

```text
A cluster of three rounded karst limestone peaks of different heights grown together at the foot, steep grey sides streaked with ochre, tops covered in dull green bushes. One single solid rock, flat cut bottom. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_rock_arch`

Arch of rock across the track. 1,500 triangles.

```text
A wide natural limestone arch: two thick rock feet far apart joined by a thick curved bridge of grey rock streaked with ochre, dull green bushes on top. The opening is almost twice as wide as it is high and goes right through, completely empty. One single solid rock. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_pine`

Crooked mountain pine. 500 triangles.

```text
A crooked mountain pine tree with a leaning, twisted brown trunk and four flat, cloud-shaped pads of dull dark green foliage at different heights. Solid foliage masses, no single needles. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dome_house`

Small round house. 700 triangles.

```text
A small futuristic house shaped as a smooth half sphere of off-white plaster, with a round porthole window on each side, a rounded door with a small porch in front and a short round chimney on top. A band of faded orange round its foot. Simple, smooth. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dome_tower`

Tower of stacked domes. 1,200 triangles.

```text
A tall futuristic tower: a smooth tapering off-white round shaft carrying three flattened dome-shaped floors of different sizes, each with a continuous band of dark blue windows, and a thin mast at the top. Rounded, smooth, symmetrical. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dome_hall`

Great dome with a ring round it. 1,800 triangles.

```text
A very large low futuristic building: a smooth off-white dome with a wide flat ring balcony round its middle, dark blue windows in a continuous band under the ring, six thick rounded buttresses at its foot and a small dome on top. Symmetrical. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_sky_car`

Flying car. 700 triangles.

```text
A small rounded flying car with no wheels: a bubble-shaped body in plain light grey, an opaque dark blue canopy for two, two short fins at the back and two round thrusters under its sides. Retro-futuristic, closed, empty, no brand. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_mesa_a`

Split table mountain of the desert. 1,000 triangles.

```text
A flat-topped desert table mountain with steep layered walls in sandy ochre and dull brown, split by one deep crack from top to bottom, rubble at its foot. One single solid rock, flat cut bottom. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_mesa_b`

Rock standing on a narrow neck. 600 triangles.

```text
A tall desert rock pillar with a narrow worn neck and a wide heavy flat cap, layered in sandy ochre and dull brown. One single solid rock, flat cut bottom. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_float_rock`

Floating rock. 400 triangles.

```text
A chunk of broken desert ground floating in the air: a flat top of cracked sandy earth and a jagged underside of brown rock tapering to a blunt point. One single solid piece, nothing round it. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dragon_head`

Head of the dragon, ridden over the top. 4,000 triangles.

```text
The giant head and short thick neck of a majestic eastern dragon, resting level and looking forward, mouth closed. The top is broad, smooth and almost flat, a clear way from the back of the neck to the brow, with nothing on it. Two long swept-back horns stand far apart at the very sides of the head, and a swept-back mane grows only from the cheeks. Strong calm brows, golden eyes, dull jade-green scales, pale cream jaw and belly. Symmetrical, neck cut flat at the back, no whiskers. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dragon_tail`

Tip of the dragon's tail. 1,200 triangles.

```text
The end of a giant eastern dragon's tail, curving gently upwards to a tuft of three flame-shaped plumes in faded gold, with rows of large rounded dull jade-green scales and a pale cream underside. Cut flat at its thick end. One solid piece. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dragon_crest`

Plate of the dragon's crest. 350 triangles.

```text
A single flame-shaped crest plate from a dragon's back, thick at its foot and swept back to a blunt tip, dull jade green fading to faded gold at the edge. Flat cut bottom, symmetrical from side to side. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_orb_stand`

Stand that holds one of the seven orbs. 900 triangles.

```text
An empty stone pedestal shaped as a thick short column wrapped by a small carved dragon, ending at the top in four curved stone claws open upwards as if to hold a ball. No ball in it. Pale stone with faded gold on the claws. Solid. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_palm`

Leaning palm. 500 triangles.

```text
A tall palm tree with a slim, gently curved trunk leaning to one side, ringed bark in pale brown, and a crown of nine wide arched leaves in soft dull green, each leaf one solid shape. Three coconuts under the crown. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_dragon_claw`

Leg and foot of the dragon. 900 triangles.

```text
The leg and foot of a giant eastern dragon hanging in the air, relaxed: a short thick scaled leg bent at the elbow and a foot with four big curved claws slightly open. Dull jade-green scales, pale cream underside, faded gold claws. Cut flat at the shoulder. One solid piece. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_pagoda`

Pagoda. 1,500 triangles.

```text
A slender five-storey pagoda, each floor a little smaller than the one below, with curved sea-green tiled roofs, upturned corners, pale walls, dark red columns and a plain metal spire. Straight, symmetrical. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_beach_house`

House on stilts. 1,500 triangles.

```text
A cosy two-storey wooden beach house on short thick stilts, with pale peach plank walls, a hipped roof of faded blue tiles, a veranda round the ground floor, round windows and a small stair down in front. Closed door, no lettering. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_islet`

Sandy islet. 500 triangles.

```text
A small low round island of pale sand with a gentle grassy hump in the middle and a few smooth grey rocks at its edge. Flat cut bottom, one solid piece, no trees, no water. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_junk`

Sailing boat. 1,200 triangles.

```text
A small eastern fishing boat with a rounded dark wooden hull, a high stern with a little cabin and two fan-shaped sails with wooden battens in faded rust red. Sails are solid and slightly curved. No flags, no people. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_long_neck`

Long-necked dinosaur, grazing. 1,800 triangles.

```text
A friendly long-necked plant-eating dinosaur standing on four thick straight legs, its neck raised in a gentle curve, tail held off the ground, dull olive back and pale cream belly. Simple, smooth, rounded, calm pose. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_sky_bus`

Flying bus. 900 triangles.

```text
A rounded flying bus with no wheels: a long smooth capsule-shaped body in off-white and faded orange, a continuous band of opaque dark blue windows, four round thrusters under its corners and a small tail fin. Closed, empty, no brand. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_landing_pad`

Round platform of the city. 800 triangles.

```text
A round landing platform like a wide shallow dish on one thick tapering round column, off-white with a ring of faded orange round its edge, a small rounded control cabin at one side. Empty, smooth. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```

### `dr_drum`

Great drum of the tournament. 600 triangles.

```text
A huge barrel-shaped ceremonial drum lying on its side on a sturdy dark red wooden stand, its plain pale leather face to the front, with rows of round metal studs round its rim. No sticks, no symbols. Clean, rounded, hand-painted cartoon style with simple shapes and soft, slightly faded colours.
```
