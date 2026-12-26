# Egypt: models to make with Meshy

The models for Arenas de Giza, the motocross circuit over the dunes by the pyramids (see [tracks.md](tracks.md#arenas-de-giza)): 20 props and 3 trees. Made so far: the great sphinx (`eg_sphinx`), the village's house (`eg_mudbrick_house`), its market's stall (`eg_market_stall`), the camel (`eg_camel`) the temple's gate (`eg_temple_pylon`), the pyramid (`eg_pyramid`), the colonnade (`eg_colonnade`), the colossus (`eg_colossus`), the obelisk (`eg_obelisk`), the small sphinx (`eg_sphinx_small`), the blocks (`eg_stone_blocks`), the fallen column (`eg_column_fallen`), the statue's head (`eg_statue_head`), the felucca (`eg_felucca`), the Bedouin's tent (`eg_bedouin_tent`), the shaduf (`eg_shaduf`), the water jars (`eg_water_jars`), the well (`eg_well`), the expedition's truck (`eg_expedition_truck`), the date palm (`date_palm`), the doum palm (`doum_palm`) and the acacia (`acacia_desert`): all but the ruined wall. The last column of the tables says what stands there now.

The bikes, their riders and what a motocross track has beside it (bleachers, flags, barriers, the paddock) are in [motocross-props.md](motocross-props.md).

## Settings

- **Mode:** Text to 3D. Export as GLB, each file with its model's name (`eg_sphinx.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, trademark, sponsor decals, race number, ground plane, base, pedestal, multiple objects, people, photorealistic, noisy texture
```

Every model is a generic, original design, with no brand, logo or lettering, real or invented. Check each result before sending it: where Meshy invents letters or readable hieroglyphs, regenerate it.

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter. The track is 15 m wide between its tapes, and what the bikes ride through must leave 17 m clear.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where | There now |
|---|---|---|---|---|---|---|
| `eg_temple_pylon` | Temple gateway: two massive sloping towers either side of a tall gate | 17 m between the gate's inner faces, 9 m clear under its lintel, 24 m high | 2,500 | A | Over the finish line, the track through it | **Made**: the model, on a plinth and with flagpoles built in code |
| `eg_pyramid` | Great pyramid of limestone blocks, its tip a little broken | 127 m high (its base some 200 m wide) | 800 | A | Five of the one model: 127, 119 and 62 m high north of the start straight, 33 and 27 m by the horseshoe | **Made**: the model for the two by the horseshoe; the three great ones stay built in code, as with its blocks, 9 m high at their size, they look small |
| `eg_sphinx` | Great sphinx: a lying lion with a pharaoh's head in a striped headdress, weathered | 20 m high | 3,000 | A | Outside the first bend (320 to 450 m), below the great pyramid, looking down the avenue | **Made**: the model |
| `eg_colonnade` | Row of temple columns with papyrus capitals under a broken lintel, one column fallen | 12 m high, 25 m long | 2,000 | A | Along the avenue (44 to 286 m), both sides, as ruins at 664 m, and as a ruined hall the track goes through the middle of (1567 to 1662 m), two rows either side | **Made**: the model, 13 m high and 18 m long |
| `eg_colossus` | Seated colossus of a pharaoh on a throne, hands on its knees | 18 m high | 2,500 | A | A pair facing the riders at the avenue's end (about 300 m) | **Made**: the model |
| `eg_obelisk` | Obelisk of red granite on a low plinth, its tip gilded | 21 m high | 300 | A | A pair past the gate (20 m) and another before the dive off the great dune (1262 m) | **Made**: the model |
| `eg_sphinx_small` | Small ram-headed sphinx on a plinth, for an avenue | 3.2 m high, 4.5 m long | 1,200 | A | Lining the avenue, between the columns and the tape, many copies | **Made**: the model, fifty-six of them |
| `eg_stone_blocks` | Pile of big cut limestone blocks, as left in a quarry | 3 m high | 500 | A | Round the outside of the bends, many copies | **Made**: the model |
| `eg_mudbrick_house` | Flat-roofed mud-brick house with a roof terrace, palm-trunk beams and a blue door | 6 m high | 1,500 | A | The village, both sides of the track (2116 to 2440 m), some forty copies | **Made**: the model, in four tints and each of its own size |
| `eg_market_stall` | Market stall under a striped awning, baskets of spices and dates, clay pots | 3.5 m high | 1,200 | A | The market, both sides of the track (2309 to 2388 m), many copies | **Made**: the model, its awning red, blue or ochre |
| `eg_camel` | Camel lying down, a saddle blanket on its hump | 2.2 m high | 1,200 | A | At the village's ends and by the river, nine | **Made**: the model |
| `eg_felucca` | Nile sailing boat with a tall slanted white sail | 12 m long | 1,200 | B | On the river beside the village | **Made**: the model, four of them |
| `eg_bedouin_tent` | Bedouin tent of dark woven cloth on poles, rugs in front | 4 m high, 10 m long | 1,000 | B | In a camp in the middle of the horseshoe | **Made**: the model, four of them |
| `eg_ruined_wall` | Broken temple wall of sandstone blocks with faded carved figures | 8 m high, 20 m long | 1,200 | B | Half buried, by the ruins at 664 and 1530 m | Nothing |
| `eg_column_fallen` | Single fallen column broken in three drums | 4.3 m high at its capital, 8 m long | 600 | B | In the sand by the same ruins, many copies | **Made**: the model |
| `eg_statue_head` | Huge fallen statue head in a pharaoh's headdress, half in the sand | 13 m high | 1,500 | B | On a dune past the end of the straight by the ruins at 1530 m, facing the riders | **Made**: the model |
| `eg_shaduf` | Shaduf: a wooden water-lifting pole on a frame, a bucket at one end | 5 m high | 500 | C | On the river's bank | **Made**: the model, two of them, the bucket lifted to its rope |
| `eg_water_jars` | Group of big clay water jars, one lying on its side | 1.5 m high | 500 | C | At the corners of the village's houses | **Made**: the model, many copies |
| `eg_well` | Oasis well of stone with a wooden frame and a pulley | 3.5 m high | 600 | C | In the village's square (2344 m) | **Made**: the model |
| `eg_expedition_truck` | Old canvas-covered expedition truck, dusty, without markings | 7 m long | 2,000 | C | In the paddock, and by the statue's head | **Made**: the model, two of them |

All are made but one, `eg_ruined_wall`, for the ruins at 664 and 1530 m.

They come one by one: `python3 tools/import_egypt.py --keep NAME=PROP.glb` puts each in the pack `assets/models/egypt/`, beside those already in it, once its size is in the tool's `SIZES`.

## The trees

One mesh of about 400 triangles each, base colour only, standing, no ground (see [models.md](models.md#trees)). They are in the props' pack (`tools/import_egypt.py`), as the circuit plants them in rows (`palms`, `acacias`) and not as a wood.

| Name | What | Height in the game | Triangles | Priority | Where | There now |
|---|---|---|---|---|---|---|
| `date_palm` | Date palm, a tall rough trunk and a crown of long fronds with clusters of dates | 15 m | 400 | A | Along the river and round the village, many copies | **Made**: the model, 398 triangles, 9 to 15 m high |
| `doum_palm` | Doum palm, its trunk forking into two or three branches each with a fan crown | 10 m | 400 | B | Among them, one for each two | **Made**: the model, 8 to 11 m high, given depth (it came flat) and a thinner trunk |
| `acacia_desert` | Desert acacia, flat-topped and thorny, sparse small leaves | 6 m | 400 | B | Alone on the dunes | **Made**: the model, 5 to 8 m high |

## The prompts

Whole, to be copied as they are.

### Props

**`eg_temple_pylon`** (2,500 triangles)

```text
A massive ancient Egyptian temple pylon gateway, two tall sloping trapezoid stone towers with flat tops and a cornice, a tall rectangular gate between them with a heavy lintel, a wide open passage through the gate, faded carved reliefs of figures on the towers, a pair of tall flagpoles against each tower, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_pyramid`** (800 triangles)

```text
A great Egyptian pyramid of weathered limestone blocks, smooth steep faces with visible courses of blocks, its very tip a little broken, sand drifted at its foot, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_sphinx`** (3,000 triangles)

```text
The great sphinx of Egypt, a huge lying lion with its front paws stretched forward and the head of a pharaoh in a striped nemes headdress, weathered sandstone, its nose broken, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_colonnade`** (2,000 triangles)

```text
A row of five massive ancient Egyptian temple columns with open papyrus capitals, a broken stone lintel across their tops, one column fallen in pieces at the end, faded painted bands, weathered sandstone, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_colossus`** (2,500 triangles)

```text
A colossal seated statue of an ancient Egyptian pharaoh on a block throne, hands resting flat on its knees, a nemes headdress and a false beard, weathered sandstone, eroded features, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_obelisk`** (300 triangles)

```text
A tall ancient Egyptian obelisk of red granite on a low square plinth, a slender four-sided shaft tapering to a gilded pyramid tip, worn carved symbols down its faces, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_sphinx_small`** (1,200 triangles)

```text
A small ram-headed sphinx lying on a rectangular stone plinth, curled ram horns, front paws forward, weathered sandstone, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_stone_blocks`** (500 triangles)

```text
A pile of big rough-cut limestone blocks, as left in an ancient quarry, stacked unevenly, chipped edges, pale sandy stone, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_mudbrick_house`** (1,500 triangles)

```text
A traditional Egyptian village house of mud brick, flat roof with a low parapet and a roof terrace, palm-trunk beams sticking out, small windows, a bright blue wooden door, ochre plaster, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_market_stall`** (1,200 triangles)

```text
A small Egyptian market stall under a striped cloth awning on wooden poles, a wooden counter with baskets of colourful spices and dates, clay pots and woven rugs, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_camel`** (1,200 triangles)

```text
A dromedary camel lying down with its legs folded under it, head up, a colourful woven saddle blanket over its hump, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_felucca`** (1,200 triangles)

```text
A traditional Nile felucca sailing boat, a long wooden hull painted white and blue, one tall slanted triangular white sail on a long yard, a rudder, no people, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_bedouin_tent`** (1,000 triangles)

```text
A long low Bedouin tent of dark brown woven goat-hair cloth on wooden poles, its front open, patterned rugs and cushions in front, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_ruined_wall`** (1,200 triangles)

```text
A broken section of an ancient Egyptian temple wall of sandstone blocks, its top ragged and crumbling, faded carved reliefs of figures in profile, half buried in sand, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_column_fallen`** (600 triangles)

```text
A single fallen ancient Egyptian column lying on its side, broken into three thick drums, its papyrus capital at one end, weathered sandstone, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_statue_head`** (1,500 triangles)

```text
A huge fallen stone head of a pharaoh statue in a striped nemes headdress, lying tilted and half sunk in the sand, weathered and cracked, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_shaduf`** (500 triangles)

```text
A traditional Egyptian shaduf, a long wooden pole balanced on a frame of two posts, a clay counterweight at one end and a leather bucket on a rope at the other, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_water_jars`** (500 triangles)

```text
A group of large clay water jars with rounded bodies and narrow necks, one lying on its side, terracotta, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_well`** (600 triangles)

```text
An old oasis well, a round low wall of stones, a wooden frame over it with a pulley, a rope and a bucket, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

**`eg_expedition_truck`** (2,000 triangles)

```text
An old desert expedition truck, a boxy cab and a canvas-covered cargo bed, big off-road tyres, jerrycans on its side, dusty sand-coloured paint, no markings, stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos
```

### Trees

**`date_palm`** (400 triangles)

```text
A tall date palm tree, a slender rough trunk with the stubs of old fronds, a crown of long arching green fronds, clusters of orange dates under them, stylized low-poly game tree, single object, no ground
```

**`doum_palm`** (400 triangles)

```text
A doum palm tree, its trunk forking into two or three branches, each ending in a round crown of stiff fan-shaped leaves, stylized low-poly game tree, single object, no ground
```

**`acacia_desert`** (400 triangles)

```text
A desert acacia tree, a short twisted trunk, a wide flat-topped umbrella crown of sparse small green leaves, thorny branches, stylized low-poly game tree, single object, no ground
```

## Summary

| Group | Models | Triangles in all (about) |
|---|---|---|
| Props, priority A | 11 | 16,700 |
| Props, priorities B and C | 9 | 9,100 |
| Trees | 3 | 1,200 |
