# Stadium supercross: props to make with Meshy

These are the props of the stadium supercross, the fourth circuit for the motocross bikes, by night in a full stadium, with the prompts they were modelled from with Meshy. All nineteen are made and prepared for the game by `tools/import_supercross.py`, and all are in its stadium (see [tracks.md](tracks.md#supercross)). It is the shortest and the most technical of all: as planned, a lap of some 1.2 km (1.52 km as made) folded back on itself on the floor of a stadium larger than any real one, so that it is ridden fast.

1. **The start:** all abreast down a straight that narrows into the first bend.
2. **The first rhythm section:** a row of jumps to be taken two by two or three by three.
3. **The whoops:** a dozen short bumps, to be skimmed over flat out.
4. **The bridge:** a banked bend up, and over the lap itself.
5. **The triple:** the great jump of the lap, across the middle of the floor, landing in a tall banked bend.
6. **The second rhythm section and the finish jump,** through the arch, among flames.

## Settings

- **Mode:** Text to 3D. Export as GLB **after the texture step** (`..._texture.glb`), each file with its model's name (`sx_tuff_block.glb`).
- **Topology:** triangles; **target polycount** as in the tables.
- **Texture:** base colour only: the game ignores the normal and metal-roughness maps.
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Negative prompt**, for all:

```text
text, letters, numbers, logo, brand, emblem, flag, ground plane, base, pedestal, multiple objects, people, motorcycle, flames, smoke, light beams, glowing, transparent, reflections, photorealistic, noisy texture
```

(For the three groups of people, without `multiple objects` nor `people`; for `sx_podium`, without `pedestal`.)

Every model is a generic, original design, with no brand, logo, flag or lettering: the boards round the floor are the game's own made-up ones. Check each result before sending it, and make it again if:

- **a passage is not open right through** (`sx_finish_arch`, `sx_tunnel`, `sx_bridge`), or is not clearly wider than it is high;
- **what is straight came bent**, or its ends are not flat (`sx_tuff_block`, `sx_roof_truss`, `sx_sky_boxes`): they stand end to end;
- **a screen came with a picture** on it (`sx_big_screen`, `sx_scoreboard`, the arch's panel);
- **the fans came stuck together** in one lump, with seats, or facing different ways.

Sizes are in real metres: the importer scales each model to its size, so in Meshy only its proportions matter.

**The people are 3D**, as the riders are: the pixel-art ones belong to Costa Bits alone. Two groups are enough for a full stadium: the game dyes their clothes, mirrors them and makes them jump; those in the upper stand, far off, are drawn in code.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The props

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `sx_tuff_block` | Foam block that lines the track | 2.4 m long, 0.6 m high | 60 | A | Both edges of the whole lap, some 400 copies, end to end |
| `sx_crowd_cheer` | Ten fans on their feet, arms up | 6 m wide, two rows | 900 | A | The lower stand, many copies, dyed and moved in code |
| `sx_crowd_seated` | Ten fans sitting | 6 m wide, two rows | 900 | A | The same, mixed with those on their feet |
| `sx_finish_arch` | Finish line arch, over the finish jump | 16 m between its legs, 9 m clear, 12 m high | 1,500 | A | Over the finish jump, the track through it |
| `sx_big_screen` | Giant screen | 16 m wide, 13 m high | 300 | A | Above each end of the stadium, two (its picture in code) |
| `sx_roof_truss` | Roof beam with floodlights | 45 m long, 6 m high | 900 | A | Over the stands and the track, side by side, some twenty copies |
| `sx_tunnel` | Mouth of the tunnel the riders come out of | 14 m wide, 7 m high | 700 | A | Under the stand by the start, one, and one across from it |
| `sx_bridge` | Bridge where the lap crosses over itself | 16 m between its pillars, 6 m clear under it, 14 m wide | 900 | A | Where the lap passes over itself, one (its deck and its ramps in code) |
| `sx_scoreboard` | Four-sided screen hung from the roof | 12 m across, 9 m high | 600 | B | Hung over the middle of the track, one (its pictures in code) |
| `sx_light_mast` | Mast with a cluster of floodlights | 28 m high | 600 | B | The four corners, over the stands |
| `sx_sky_boxes` | Row of glazed boxes | 30 m long, 5 m high | 700 | B | Between the two stands, all along, a dozen copies |
| `sx_flame_cannon` | Flame machine | 1.4 m high | 250 | B | Either side of the finish jump and the start, eight (its flames in code) |
| `sx_speakers` | Stack of loudspeakers | 5 m high | 300 | B | The corners of the floor, six |
| `sx_camera_crane` | Television camera on a long arm | 9 m long | 700 | B | Beside the whoops and the triple, two, turning (moved in code) |
| `sx_podium` | Podium | 8 m wide, 4 m high | 500 | B | In the middle of the floor, one |
| `sx_loader` | Small wheel loader | 5.5 m long | 1,500 | B | Parked by the tunnel, one or two |
| `sx_medic_cart` | Medical buggy | 3.6 m long | 1,000 | C | Beside the tunnel, one |
| `sx_photographers` | Three photographers crouching | 4 m wide | 700 | C | Inside the bends, three or four groups |
| `sx_trophy` | Trophy | 1.2 m high | 400 | C | On the podium, one |

## As they came

- **The fans** would have been nearly 3 m tall at the size asked: they are 3.7 m (`sx_crowd_cheer`) and 3.6 m wide (`sx_crowd_seated`). Those sitting came with the two steps they sit on; the back row of those on their feet stands in the air, for a step of the stand;
- **the finish arch and the bridge** came with 27 and 12 m between their legs: both are 16 m;
- **the bridge** is 5.5 m deep, not 14: two or three go side by side;
- **the roof beam** bends a little in the middle;
- **the photographers** would have been 4 m tall at the width asked: they are 1.85 m tall, 1.8 m wide;
- **the black steel** came nearly black, and is brought up, as is the trophy's silver; the loader and the buggy came side on, and are turned.

## What there is already

From Valle MX (`models/motocross/`, see [motocross-props.md](motocross-props.md)): the start gate, the marshals' flag stands, the hay bales, the plastic barriers, the bulldozer, the water truck, the heap of earth, the paddock's tents and vans. The bikes and their riders too.

## What needs no model

To be built in code: the bowl of the stadium, its two stands, their steps and their rows of seats, for pieces of Meshy's do not fit edge to edge; the earth, the jumps, the whoops and the banked bends; the boards round the floor; the pictures on the screens; the beams of light, the flames and the fireworks; and the fans in the upper stand.

## The prompts

Whole, to be copied as they are.

**`sx_tuff_block`** (60 triangles)

```text
A long rectangular foam safety block with softly rounded edges, wrapped in a plain white vinyl cover with one wide orange band, slightly dented, straight flat ends, stylized low-poly game asset, motocross event equipment, scuffed plastic and painted steel, white and dark grey with orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_crowd_cheer`** (900 triangles)

```text
A group of ten excited sports fans standing side by side in two rows, the back row higher, arms raised, some with foam hands, all facing forward, stylized low-poly 3D characters in the same style as a low-poly racing game, ordinary casual clothes in muted red, blue, grey and mustard, simple faces, chunky simple shapes, soft matte colours, centered, no ground plane, no base, no seats, no text, no letters, no logos
```

**`sx_crowd_seated`** (900 triangles)

```text
A group of ten sports fans in sitting pose side by side in two rows, the back row higher, clapping or holding drinks, all facing forward, stylized low-poly 3D characters in the same style as a low-poly racing game, ordinary casual clothes in muted red, blue, grey and mustard, simple faces, chunky simple shapes, soft matte colours, centered, no ground plane, no base, no seats, no text, no letters, no logos
```

**`sx_finish_arch`** (1,500 triangles)

```text
A very wide race finish arch of square aluminium truss, two sturdy truss towers far apart and a long straight truss beam high between them, a long blank dark panel on the front of the beam, a row of small spotlights along the top, a wide open passage below, much wider than it is high, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_big_screen`** (300 triangles)

```text
A giant flat rectangular video screen, completely blank dark grey surface, thin black frame, held by two short thick steel truss legs, seen straight from the front, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_roof_truss`** (900 triangles)

```text
A long straight steel lattice roof beam, deeper in the middle than at its ends, a row of eight round floodlights hanging under it, perfectly straight, stylized low-poly game asset, modern sports stadium architecture, pale grey concrete, dark blue painted steel, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_tunnel`** (700 triangles)

```text
The entrance of a stadium tunnel, a wide thick concrete frame with rounded upper corners, a dark empty opening, a steel handrail along its top, a wide open passage, stylized low-poly game asset, modern sports stadium architecture, pale grey concrete, dark blue painted steel, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_bridge`** (900 triangles)

```text
A short sturdy straight steel bridge, a flat empty deck with low solid side panels, resting on two thick box-shaped scaffold pillars far apart, a wide open passage under it, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_scoreboard`** (600 triangles)

```text
A big hanging arena scoreboard cube, four large blank dark screens facing the four sides, a thick round ring of lights under it, four short steel cables at its top, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_light_mast`** (600 triangles)

```text
A tall slim steel mast with a wide tilted rectangular rack of twelve round floodlights at its top, stylized low-poly game asset, modern sports stadium architecture, pale grey concrete, dark blue painted steel, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_sky_boxes`** (700 triangles)

```text
A long straight row of six glass-fronted stadium hospitality boxes side by side, warm light behind dark glass, thin steel mullions, a low balcony along the front, straight cut ends, stylized low-poly game asset, modern sports stadium architecture, pale grey concrete, dark blue painted steel, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_flame_cannon`** (250 triangles)

```text
A small stage flame machine, a squat black steel box with one short thick nozzle pointing up and a folded orange safety cage round it, no flames, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_speakers`** (300 triangles)

```text
A tall curved hanging line array of eight identical black loudspeakers on a steel frame, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_camera_crane`** (700 triangles)

```text
A television camera crane, a long thin balanced arm on a heavy tripod with wheels, a boxy camera at one end and round counterweights at the other, nobody on it, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_podium`** (500 triangles)

```text
A winners podium with three steps of different heights, the middle one the highest, a plain blank curved panel behind it, orange edges, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_loader`** (1,500 triangles)

```text
A compact yellow wheel loader, chunky tyres, a cabin with big windows, its empty bucket lowered in front, stylized low-poly game asset, motocross event equipment, scuffed plastic and painted steel, white and dark grey with orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_medic_cart`** (1,000 triangles)

```text
A small open electric utility buggy, white with an orange stripe, two seats, a stretcher on its flat back, a small amber lamp on its roof, nobody in it, stylized low-poly game asset, motocross event equipment, scuffed plastic and painted steel, white and dark grey with orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```

**`sx_photographers`** (700 triangles)

```text
A group of three press photographers, one kneeling, one crouching and one standing, plain orange vests, big cameras held to their eyes, all facing forward, stylized low-poly 3D characters in the same style as a low-poly racing game, ordinary casual clothes in muted red, blue, grey and mustard, simple faces, chunky simple shapes, soft matte colours, centered, no ground plane, no base, no seats, no text, no letters, no logos
```

**`sx_trophy`** (400 triangles)

```text
A tall slim metal trophy cup with two handles made of a twisted ribbon of steel, a round dark foot, plain and polished but matte, stylized low-poly game asset, indoor stadium event equipment, dark grey aluminium truss, black panels, a few orange details, soft matte colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
```
