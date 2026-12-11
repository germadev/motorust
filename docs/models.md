# Bikes, riders, trees, props and textures

Where the bikes, riders, trees, props of feudal Japan and textures come from, how the Meshy models are prepared for the game and how to add a new bike. For how the model code fits into the rest of the game see [architecture.md](architecture.md); for racing them see [gameplay.md](gameplay.md).

## The race bikes

The race uses eight superbikes made with [Meshy](https://www.meshy.ai) from the author's design sheets, each with its own rider, also made with Meshy and rigged with Meshy's auto-rigging. You pick one and the other seven are your rivals. They are listed in `ROSTER` (`motorust-engine/src/bike/mod.rs`) in this order, which is also the order on the selection screen:

| Bike | Colours | Folder | Its `design` in the roster | Notes |
|---|---|---|---|---|
| Shogun TZ | Blue and white, like the Moto Racer cover bike | `assets/models/shogun` | `Model("shogun")` | The first one. Its rider measurements were taken by hand and serve as the reference for the importer. |
| Legend 88 | White and red | `assets/models/legend` | `Model("legend")` | The fork is welded to the fairing, so the steering does not turn (`steers: false` in its `model.ron`). |
| Azura RZ | Yellow, white and black | `assets/models/azura` | `Model("azura")` | |
| Kraken RS | Lime green and black | `assets/models/kraken` | `Model("kraken")` | |
| Falcon KRZ | Red, blue and white | `assets/models/falcon` | `Model("falcon")` | |
| Stiletto V4 | Red | `assets/models/stiletto` | `Model("stiletto")` | |
| Cobra XT | Orange and black | `assets/models/cobra` | `Model("cobra")` | The silencer sits under the tail. |
| Ronin YS | Blue and black | `assets/models/ronin` | `Model("ronin")` | |

The roster, `assets/bikes/roster.ron` (read as the game starts into the `Roster` resource, `motorust-engine/src/bike/mod.rs`), lists them in the order of the selection screen, each naming its model by its folder (`design: Model("shogun")`, `Design::Model`). The code names none of them: each folder's `model.ron` holds its measurements (axles, wheel radii, steering head, grips, pegs and seat), whether its steering turns (`steers`) and its slicks (`tyres`: `Soft`, `Medium` or `Hard`), read the first time the roster names it (`imported::model`). Each entry also has a description shown on that screen (in Spanish, for example "Azul y blanca, como la de la portada de Moto Racer") and a colour, used for the bike's name and its dot on the minimap.

Each imported bike has colour, metal/roughness and normal textures and is split into chassis, steering and wheels, so the wheels spin, the fork and handlebars turn, and the suspension works. The tyres that come with the Meshy wheels are lumpy, low-poly rings (their outline wanders by a couple of centimetres, and some carry smudges of the bodywork's colours), so the game cuts them off the wheel and fits round ones made in code (`motorust-engine/src/bike/model/tyre.rs`): a surface of revolution 96 segments round, as wide as the old one, sitting on the rim, with the round profile of a MotoGP tyre: an ellipse from one shoulder to the other, the tread running nearly round to the rim (the bike leans over 60 degrees on it) and short sidewalls. They are slicks, as MotoGP races on in the dry (Michelin's Power Slicks): no tread pattern, the rubber a little lighter where it is scrubbed in the middle, and the compound marked as in MotoGP by a band round the sidewall: white on the soft (Kraken RS, Stiletto V4, Azura RZ), none on the medium (Shogun TZ, Falcon KRZ, Ronin YS) and yellow on the hard (Legend 88, Cobra XT), as each model's `model.ron` says (`tyres`). The exhausts have open outlets: the lip of the inner pipe and a hole that darkens to black inside. The rider is posed every frame (`motorust-engine/src/bike/model/pilot.rs`): hips on the seat, back over the tank on the straights with the helmet behind the screen, hanging off in corners with the inner knee towards the ground, head turned towards where the bike is going and kept more upright than the bike, and sitting up under braking. Arms and legs use two-bone inverse kinematics, so the hands stay on the grips and the feet on the pegs.

The original GLB files are attached to [the repository's model releases](https://github.com/germadev/motorust/releases). The game does not read them directly: it embeds what `tools/import_models.py` leaves in `assets/models/<folder>/`.

## Code-built designs

The code also keeps four low-poly bikes built entirely in code, each with its code-built rider and liveries. They are not in the roster, so they no longer appear in races, but they are still built at startup (`Design::all`) and can be put back in it (`design: Afilada`, ...).

| `Design` | Shape |
|---|---|
| `Design::Afilada` | Sharp nose with slit headlights on the sides, mirrors on the screen and a short exhaust beside the wheel. |
| `Design::Escudo` | Vertical front, long belly pan and a long exhaust rising towards the tail. |
| `Design::Alerones` | Low nose with winglets, blade-like tail, exhaust under the engine and a single-sided swingarm. |
| `Design::Rombo` | Central diamond-shaped headlight, dark belly pan, mirrors and a large hexagonal exhaust. |

- **Bodywork** (`motorust-engine/src/bike/model/designs.rs`): each design is a list of faceted parts with measurements taken from the side view of a low-poly design sheet, scaled to the bike's wheelbase. They carry no logos, only the shape. Vents, grilles and pinstripes are painted onto the fairing as details. Parts shared by all designs (frame, engine, swingarm, pegs) live in `common`; wheels, fork and rider are the same for every code-built bike.
- **Rider** (`motorust-engine/src/bike/model/rider.rs`): a single skinned mesh deformed by a ten-bone skeleton, plus rigid parts attached to the bones (helmet, hump, boots, gloves and knee sliders).
- **Liveries** (`motorust-engine/src/bike/model/livery.rs`): colours, fairing graphics, suit and helmet, described as data and painted into textures at startup, with no image files. The fairing is painted on a side view of the bike and projected sideways onto every body part, as many games of the era did.

| Livery | Look |
|---|---|
| `COVER` | Blue and white like the Moto Racer cover bike, with the number 8 on a yellow plate. |
| `FLECHA` | Bright white with a fluorescent red top forming an arrow on the sides; yellow helmet with a red stripe over a black one. |
| `DIAGONAL` | Yellow front turning blue diagonally, with a light blue pinstripe; white helmet with blue and yellow stripes. |
| `VERDE` | Lime green with the fairing opening in black. |
| `TRICOLOR` | Red with a blue side and white pinstripes. |
| `ROSSO` | Red with a silver tank top. |

Every entry of the roster names a livery (`cover`, `flecha`, `diagonal`, `verde`, `tricolor`, `rosso`, named in `livery` in `motorust-engine/src/bike/mod.rs`), but it is only painted on code-built designs: the imported bikes bring their own textures.

## The importer

`tools/import_models.py` turns the Meshy GLB files of a bike and its rider into the files the game embeds. It needs Python 3 with numpy and Pillow.

```sh
python3 tools/import_models.py NAME BIKE.glb RIDER.glb [FOLDER]
```

It writes to `assets/models/NAME/` (or `FOLDER`), the bike's measurements and its `steers` flag in `model.ron` (its `tyres` kept if the file was there, `Medium` if not; the comment at its top is written anew), and prints them when it finishes.

### Outputs

| File | Contents |
|---|---|
| `bike.bin` | The bike in the game's axes and scale, as five parts: `chassis`, `steering`, `front_wheel`, `rear_wheel` and `exhaust` (the silencer outlets). |
| `base_color.jpg` | Colour texture, reduced to 2048 × 2048. |
| `metallic_roughness.jpg` | Metal and roughness texture, 1024 × 1024. |
| `normal.jpg` | Normal map, 1024 × 1024. |
| `pilot.bin` | The rider mesh with its bone weights, and its rest-pose skeleton. |
| `pilot_color.jpg` | The rider's colour texture, 1024 × 1024. |

Reducing the textures takes each bike and its rider from about 50 MB to about 3 MB. The `.bin` files use a small little-endian format (`MRMESH01` meshes, optionally followed by an `MRSKEL01` skeleton) documented at the top of the script and read by `imported::read`.

### The bike

1. **Pieces.** The Meshy bike is a single mesh made of 90 to 200 loose pieces. The script finds them (connected triangles, welding vertices that coincide) and classifies whole pieces, never cutting triangles.
2. **Wheels.** The tyres are the large pieces touching the ground; their bounding boxes give the axles and radii.
3. **Steering axis.** A line fitted through the two fork tubes. If there are no separate fork tubes because the fork is welded to the fairing (as on the Legend 88), the script warns, estimates the axis from the average rake (24°) and axle-to-head distance (0.66 m) of the other bikes, and sets `steers: false`. The wheels still spin, and at speed the handlebars barely turn anyway.
4. **Classification.** Tyres, and pieces centred on an axle that fit inside the wheel, turn with that wheel. Pieces around the steering axis (fork tubes, triple clamps, calipers, front mudguard and clip-ons) turn with the steering. Everything else is chassis.
5. **Axes and scale.** The bike is converted to the game's axes (forward -Z, right +X, ground at Y = 0) and scaled so the wheelbase is 1.38 m, with the front axle at Z = -0.70.
6. **Measurements.** Front and rear axles and wheel radii, steering head, grips (the outer end of the clip-ons, moved slightly inwards for the hands), seat (the lowest point of the top of the chassis between the tank and the tail) and, from the seat, the footpegs. The rider offsets from seat to hips and ankles were taken from the Shogun TZ.
7. **Silencers.** Meshy's silencers come closed, with a solid end cap. The script recognises them: chassis pieces that are elongated towards the back, roughly round, to one side and with an end cap away from the rear axle (so swingarms, subframes and linkages are not mistaken for them), or, like the Cobra XT's, centred under the tail. It then opens a mouth like a racing silencer: a hole shaped like the cap (round, oval, trapezoidal...) surrounded by the metal lip of the inner pipe, which stands slightly proud of the cap and darkens inside, with soot, to the black of the bottom. The outlets go into the separate `exhaust` part, which uses its own material (`imported::exhaust_material`). If it finds no recognisable silencer it says so and opens none.

### The rider

The rider GLB must be the auto-rigged, skinned one. The script keeps the mesh with its bone weights and the skeleton in its rest pose (23 bones with Mixamo names: hips, spine, neck, head, arms and legs), turned half a turn to face -Z like the bike and scaled from Meshy's 1.64 m to 1.75 m.

## Adding a new bike

1. **Make the models.** From Meshy, download the textured bike GLB and the auto-rigged rider GLB (the one with a skin).
2. **Import them.**

   ```sh
   python3 tools/import_models.py NAME bike.glb rider.glb
   ```

   Check the output: the triangle count of each part, the exhaust outlets found, and any "fork welded to the fairing" warning.
3. **`model.ron`:** check its measurements, and set its slicks (`tyres`).
4. **`assets/pack.txt`:** list its folder's seven files (`model.ron`, `bike.bin`, `base_color.jpg`, `metallic_roughness.jpg`, `normal.jpg`, `pilot.bin`, `pilot_color.jpg`), so that a release build has them (a development build refuses a file the list leaves out).
5. **`assets/bikes/roster.ron`:** add an entry with the name, the description (Spanish and English), the colour (sRGB), its model by its folder (`design: Model("NAME")`) and a livery (only used by code-built designs). The roster has one bike for each place on the starting grid (`GRID`, eight, `RIDERS`), checked as it is read and by a test; a ninth bike also needs a ninth `GRID` slot (a `Rival` with its skill and lane), and the championship's points (`POINTS`, `Championship::points`) one more.
6. **Test.** `cargo test` checks, for every model the roster names, that the bike has its parts, that the wheels touch the ground with the measured radii, that the exhausts open behind the seat, that the rider has a rigged 23-bone body, and that the hands reach the grips and the feet the pegs whether the rider is tucked in, sitting up or hanging off to either side.

Upload the original GLB files to a model release of the repository so they can be re-imported later, and credit them in `assets/CREDITS.md`.

## Hover bikes

On a circuit whose bikes hover (Puerto Neón), each bike of the roster is its `hover` model (`assets/bikes/roster.ron`: `hover: Some(Model("shogun_hover"))`): a bike with pads where its wheels would be, made with Meshy as one mesh with a colour and a metal-roughness texture, and no rider. Three are made (the Shogun TZ's, the Azura RZ's and the Falcon KRZ's); the other five ride the nearest of those in colour until theirs are.

```sh
python3 tools/import_hoverbike.py shogun_hover HOVERBIKE.glb shogun
```

`tools/import_hoverbike.py NAME GLB RIDER` writes `assets/models/NAME/`: `bike.bin` (one part, `chassis`, 2 m long, floating 0.22 m over the ground), `base_color.jpg`, `metallic_roughness.jpg`, a flat `normal.jpg`, `emissive.jpg` (its lights: the bright cyan and blue of its lower part, its pads and thrusters) and `model.ron`: the middles of its pads as its axles, its grips, pegs and seat, `hover: Some((glow: …))` (the colour of the light its pads cast on the road), `rider: Some("RIDER")` (it carries the rider of the bike it is the hover version of, by that bike's folder) and `emissive: true`. List its six files in `assets/pack.txt`. `cargo test` checks that each is its body alone, floating, and that its rider's hands reach its grips and feet its pegs.

## Motocross bikes

On a motocross circuit each bike of the roster is to be its motocross model (`assets/models/NAME_mx/`), made with Meshy from the prompts in [motocross-props.md](motocross-props.md), as the hover bikes are its `hover` one. All eight are imported (2026-12-10), each with its own rider in motocross gear (peaked helmet, goggles, jersey, knee braces, tall boots) in its colours. `--rider FOLDER` imports a bike with no rider of its own, carrying the one of the bike in that folder (`rider: Some("ronin")` in its `model.ron`). The roster does not name them yet: the engine's motocross circuits come next.

```sh
python3 tools/import_models.py --motocross shogun_mx BIKE.glb RIDER.glb
python3 tools/import_models.py --motocross ronin_mx BIKE.glb --rider ronin
```

What `--motocross` changes in the importer:

- **Scale.** Meshy gives them at any size (these at half the road bikes'): each is scaled to the road bikes' length in Meshy's units first, so that the importer's measures hold, then to a wheelbase of 1.48 m (`MX_WHEELBASE`, a 450's), against the road bikes' 1.38. Their wheels come out 0.33 to 0.36 m round, as a 21-inch front and 18 or 19-inch rear are.
- **Tyres.** The large pieces up to 5 cm over the lowest point (their knobs reach down unevenly); their fork tubes may be as short as 0.35 (Meshy welded the Ronin's stanchions to its clamps, its lower legs are on their own); and `tyres: Knobby` in `model.ron`, so that the game cuts the Meshy tyres off outside the big rims and fits knobbly ones made in code (`motorust-engine/src/bike/model/tyre.rs`).
- **The handlebar straightened.** Meshy turned the Cobra's, the Legend's and the Stiletto's some 20° and not their wheels, round the upright (the ends of the turned bar are level). Where the ends of the pieces over the steering head are turned more than 2°, those pieces are turned back round the upright through the head, by the turn of the bar itself (its widest piece, along its length), or the ends' where the two differ by more than 6°. Measured after: under 1.5° left, the ends within 4 cm of each other in height.
- **Grips** looked for on risers, higher over the head and further round it.
- **Silencers.** Only outlets high and behind are kept (`MX_OUTLET_ABOVE`, `MX_OUTLET_BEHIND`): of the eight, only the Stiletto's is found; the others open none.
- **Textures.** None of these came with a metal-roughness or normal texture: flat ones are written (and for any bike that lacks them).
- **Riders.** Meshy's newer rigs have a 24th bone, `HeadTop_End`, over the head, which nothing is weighted to: it is left out (`DROPPED_BONES`), as the game takes 23.

## Trees

The trees were made with [Meshy](https://www.meshy.ai) too, one for each species the tracks plant (stone pine, cypress, olive, tall forest tree, leafy broadleaf, maritime pine, poplar, almond, and Ghost Island's momiji, ginkgo, sakura, Japanese black pine, sugi and bamboo, and for the mountains round the Great Wall the Chinese pine, the wild apricot in blossom and the oak in autumn) and a Nordmann fir that grows among the tall trees of the forests. Each is one mesh of about four hundred triangles (six hundred, the three of China) with a colour texture (Meshy's normal and metal-roughness maps are left out: trees are seen from afar, and their shape is in their normals). Options > Graphics chooses them ("New", the default) or the classic trees built in code (`motorust-engine/src/world/props.rs`).

`tools/import_trees.py` turns the GLB files into what the game embeds (`assets/models/trees/`):

```sh
python3 tools/import_trees.py umbrella_pine=PINE.glb cypress=CYPRESS.glb olive=OLIVE.glb \
    tall=TALL.glb broadleaf=LEAFY.glb maritime_pine=MARITIME.glb poplar=POPLAR.glb \
    almond=ALMOND.glb fir=FIR.glb momiji=MOMIJI.glb ginkgo=GINKGO.glb sakura=SAKURA.glb \
    black_pine=BLACK_PINE.glb sugi=SUGI.glb bamboo=BAMBOO.glb
```

With `--keep`, the trees already in the pack stay as they are (their meshes, and their cells of the texture moved to the new grid) and only those given are added or replaced, so the GLBs of the others need not be at hand: `python3 tools/import_trees.py --keep sakura=SAKURA.glb`. Some models are mended as they are read (`MENDS`): Meshy's black pine came nearly flat, a quarter as deep as it is wide, so its foliage (its green texels, above its roots) is spread out three times as deep round its trunk, which keeps its shape.

- `trees.bin`: each tree standing with the foot of its trunk at the origin, as tall as the classic trees of its species (`HEIGHTS`: from 4.8 m for the almond to 16.1 m for the tall forest tree; 14 m for the fir, 16 m for the sugi), in the bikes' pack format.
- `color.jpg`: their colour textures together, 512 × 512 each with a 2-pixel margin, in a grid four wide (4 × 5 for the eighteen), so every tree shares one texture and one material.

All eighteen take about 1.3 MB. The Chinese pine came half as deep as it is wide: its foliage is spread out 1.6 times in depth (`MENDS`). `cargo test` checks that every tree is in the pack, standing on the ground, with a few hundred triangles and its texture coordinates in its own cell.

Far from the cameras the trees are drawn with lighter meshes made from these when the game starts (`motorust-engine/src/world/lod.rs`): the same shape with a third of the triangles, and farther still with a tenth, painted in their vertices with the colours of their texture as it is seen from afar, so they need no texture.

## The props of feudal Japan

Ghost Island's buildings, landmarks, statues, lanterns and gates were made with Meshy by the author too: the great torii in the sea, the castle keep, the temple hall and its pagoda, the shrine on stilts, an ancient maple and the great maple over its clearing, the two torii of the corridor (a wide one over the road and a narrow one over the corridor), a log torii, a wayside shrine (hokora), a Jizō, a komainu, bronze and stone lanterns, a memorial stone, a brazier, a pile of rice bales and barrels, a fishing boat, a thatched minka and a water wheel. Where each stands is in the track's data (see [tracks.md](tracks.md#scenery), `japan`), and `src/game/japan.rs` places them.

`tools/import_props.py` turns the GLB files into what the game embeds (`assets/models/props/`), each by its name in `SIZES`:

```sh
python3 tools/import_props.py o_torii=O_TORII.glb castle_keep=KEEP.glb temple_hall=TEMPLE.glb \
    pagoda=PAGODA.glb torii_wide=WIDE_FUSHIMI.glb torii_road=FUSHIMI_ROAD.glb ...
```

- `props.bin`: every prop as a piece named after it, centred on the origin with its lowest point on the ground, up along +Y, facing +Z, at the game's size (`SIZES`): by its height, its length (the boat) or, for the gates, the opening between the feet of their pillars, so that they stand round the road's walls (11.63 m for the wide torii) or the corridor's (6.6 m for the narrow one); the great maple stands with its trunk, not its spreading crown, at the origin.
- `color.jpg`: their colour textures together, 512 × 512 each, in a 5 × 5 grid: one texture and one material for every prop.

Some came out of Meshy wrong, and are mended as they are read: the great torii stood on a slab of blue water, which is cut away (the game has its own sea); the torii over the road came so stout that one after another they read as a wall, so their pillars are made slimmer and the gates shallower (`SLIM`); the water wheel came in one piece with its post, so it is split into the wheel and its axle, which turns, and the post (`water_wheel_frame`), both with their origin at the middle of the axle; and the great maple's reds came so saturated they glared, so its texture is toned down and a little lightened (`TONED`). All of them take about 3.7 MB. `cargo test` checks that every prop is in the pack, standing on the ground, and not too heavy to draw.

The flowers of Ghost Island are not models: they are cards cut out of an atlas painted at startup (`motorust-engine/src/world/foliage.rs`), see [tracks.md](tracks.md#scenery).

## Props of Middle-earth

Fellowship Road's props were made with Meshy by the author too: four hobbit holes (green, yellow, red and blue doors), Bag End, a chimney, the party tree, the oak over Bag End, the mill and its wheel, the Green Dragon and its sign, Gandalf's cart, a log pile, a scarecrow, the old tree the hobbits hid under, the Brandywine's ferry, Bree's gate, the Prancing Pony, two houses of Bree, the ruins of Amon Sûl, a broken arch, the stone trolls, the Last Homely House, an elven tower, Rivendell's pavilion and its lamps, the Doors of Durin, a mallorn with its flet, Galadriel's swan ship, an elven ship and boat, the two kings of the Argonath and the seat of seeing on Amon Hen. Where each stands is in the track's data (see [tracks.md](tracks.md#scenery), `middle_earth`), and `src/game/middle_earth.rs` places them.

`tools/import_fellowship.py` turns the GLB files into `assets/models/fellowship/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas 4096 pixels square: each prop's texture 512 × 512, or, for the big buildings the riders pass close by, at the full size Meshy made it (the Prancing Pony, 2048 × 2048, whose archway the riders see from close) or 1024 × 1024 (the Last Homely House, the Green Dragon, Bag End, a house of Bree), packed as quarters of quarters), each by its name in `SIZES` (`mill_wheel` too), sized by its height, its length (boats and the ring of ruins), its opening (Bree's gate, round the road's walls) or, for the great trees, standing on the foot of its trunk. It mends what came wrong:

- the stone trolls: the left one had a third leg out of its back; it is cut away and the hole closed with a fan of triangles in its stone's colour;
- the Prancing Pony: its archway, through which a way of Bree's road runs, is made wider (`PONY_ARCH`): the inn stretched along its width about it, the rest of it moved out either side, 3.3 m either side of its middle as the inn is sized (4.6 m in the game, where it stands 1.4 times as big);
- Bree's gate: two beams across its opening, where the bikes ride, are cut away; a house of Bree came hung with the Green Dragon's sign, cut away too, as are the elven boat's oars, so that it lies on the shore;
- the mill and its wheel came apart: the mill is turned so the hole for the axle in its side faces the road, and the wheel set on it, both about the axle, which turns;
- the Doors of Durin came closed, and narrower than drawn in the film: made 1.4 times wider and 35 m high, their two leaves (two of the model's five parts) swung open outwards a quarter turn about their hinges, so the road goes through them, and two pieces made with them: `durin_ithildin`, a drawing of shining silver of our own laid on the stone (the arch, a vine winding up each pillar with lozenges for leaves, a mountain of two chevrons on the keystone, a crescent moon between six lozenges on the rock above, and on each leaf's side turned to the road a tall lozenge round a rayed sun over a stem of chevrons; it is not, and is not meant to be, the drawing of the books or the films), which the game draws emissive, and `durin_glow`, the same drawn wider, added round it as a glow;
- the oak over Bag End came a vivid green and the Doors of Durin a pale grey: toned (`TONED`).

All of them take about 10.4 MB. `cargo test` checks that every prop is in the pack, standing on the ground and not too heavy to draw, the mill's wheel turning clear of its wall, Bree's gate leaving the road clear under its beam, the Doors of Durin open with their drawing on them, and that every prop of the track stands clear of the roads, on land or on the water as it should (but for the gates over the road and the Prancing Pony over its way, nothing of it as high as a rider within that way's walls).

## Toys of the toy store

Juguetería's toys are being made with Meshy by the author, one by one. In so far: the big castle of bricks on the diorama table (`castle_big`, 7,192 triangles) and the small one, a round tower under a red roof (`castle_small`), the pirate ship, the electric trains' locomotive, coach and freight wagon, the teddy bear, the tin robot, the rubber duck, the spinning top, the biplane and the helicopter, the plush giraffe, the doll's house, the fire engine, a mechanical pegasus (`mech_pegasus`), a crocodile monster truck (`croc_car`), the garage playset, the railway station, the tunnel mountain, the rocking horse and the nutcracker; and, in a second pack, the dump truck, the teepee, a tyrannosaurus (`trex`, 28 m long so that its head, reaching out over the road, is well over the bikes), the rocket, the toy chest, a jack-in-the-box, a xylophone, a giant robot (`giant_robot`, 26 m tall, 5,239 triangles), and for the shop's way in the checkout counter (30 m long), a shopping trolley (12 m tall, made facing -X) and a potted plant (20 m), 790 to 5,200 triangles each. The rest of the store's toys (beach balls, lettered blocks, stacks of tyres, and the plastic building bricks, `src/game/bricks.rs`, which are better built in code: their studs regular and as far apart as the diorama's) are built in code (`src/game/toys.rs`), to be replaced or joined by more as their models come. Where each stands is in the track's data (see [tracks.md](tracks.md#scenery), `toys`): a castle no road runs through is Meshy's, `castle_big` or `castle_small` by its `kind`, as big as fits in its `size`, its gate where its `heading` says; a toy of a kind Meshy made is its model (`toys::model_of`), `scale` times the size it was made at, its front where its `heading` says; the trains are Meshy's locomotive and coaches or freight wagons, each car as long as it was made (the coach longer), on rails as far apart as their wheels (1.4 m); the biplane and the helicopter hang on strings tied on at their tops (on the biplane's upper wing either side, on the helicopter's rotor mast). The toys are drawn whole, with Meshy's own triangles and colour texture, sharing one mesh per model and one material for all, so that every copy of a toy is drawn in one go.

`tools/import_toys.py` turns the GLB files into two packs as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas 4096 pixels wide that grows downwards): `assets/models/toys/`, 4096 × 4096 and full with the twenty-two of `FIRST_PACK`, and `assets/models/toys2/` for every other toy (4096 × 2048 and full with the eleven in it: seven big cells and four small; the next toy makes it 4096 × 3072). Each pack has its own atlas and material (`toys::ToyModels` finds a toy in either); a second material costs a few more draw calls, but a full atlas, with its mipmaps, takes about 85 MB of the graphics card's memory, loaded at startup for every circuit. Each toy goes by its name in `SIZES` (by its height, or its length for a ship, a train or a plane: the coach 10.5 m, the locomotive and the wagon 7 m), its texture in a cell 1024 pixels square for the big toys the riders pass close by (`CELLS`: the castles, the ship, the giraffe, the doll's house, the bear, the robot, the fire engine, the pegasus, the garage, the station, the nutcracker, the biplane and the helicopter) and 512 for the small ones (the duck, the top, the trains, the croc car, the tunnel mountain, the rocking horse); Meshy's textures are 2048 pixels, so close up the toys are a little softer than in Meshy's viewer, and the normal and metal-roughness maps are left out. The ship, the trains, the biplane, the helicopter, the fire engine and the croc car came facing -X (their bows, chimneys, noses and cabs), and are turned a quarter turn as they are read to face +Z as the others (`TURNED`); the tunnel mountain, 40 m long so that its tunnel is 4.4 m wide, is centred on its tunnel rather than on its box (`TUNNELS`, `tunnel_middle`: the middle of the widest stretch across it, a metre up, through which a line along it meets none of its triangles), so that a train's track along its middle runs through it:

```sh
python3 tools/import_toys.py castle_big=CASTLE.glb
python3 tools/import_toys.py --keep teddy_bear=BEAR.glb   # add one, keeping the others
```

With `--keep`, the toys already in the pack stay as they are (their meshes, and their cells of the texture moved to the new atlas), so the GLBs of the others need not be at hand; a toy whose cell changes size has to be given again. Each should have no more than 8,000 triangles (Meshy's remesh), fewer the further from the road it stands and the more copies of it there are. All twenty-seven take about 10 MB. `cargo test` checks that every toy the game places is in the pack, that every piece of it stands on the ground, centred and light enough to draw, that the hanging toys' strings are tied on at their tops, and that the trains' wheels are about as far apart as their rails.

## Props of Costa Bits

Costa Bits' props were made with Meshy by the author too: a whitewashed house, a beach bar, a fishing boat drawn up on the sand with its fire of skewered fish, a sports car, a watchtower, a lifeguard's tower, the marshal with his chequered flag, three boulders, a viewpoint over the sea, a kilometre post, a hermitage, a prickly pear, an agave, an ibex, a camper van a ruined castle, a billboard, an arch of lattice towers over the line, an inflatable checkpoint arch, a grandstand, a plane towing a banner and the old stone bridge over the gorge (see [costa-bits-props.md](costa-bits-props.md), which lists them with their sizes and prompts). The bend signs are not Meshy's: `tools/make_curve_sign.py` builds them, one bending right and one left. Where each stands is in the track's data (`costa`), and `src/game/costa.rs` places them, with a sign before every bend of the stretches the data names.

`tools/import_costa.py` turns the GLB files into `assets/models/costa/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its name in `SIZES`, sized by its height or, for the boat and the car, its length, as such a thing is, and made half as big again in the game (`ARCADE`), as the arcade racers drew what stood by their roads, so that it reads at speed: the houses a quarter bigger, among the engine's cottages, the bridge and the plane as they are sized. Two were mended before it, their textures painted again where they lie on the model (each texel traced to the point of the surface it paints): the car, repainted yellow with two black stripes along its bonnet and boot, so that it is no real car's red; and the marshal's flag, whose chequers came smeared. The importer mends the bridge: it came with its great arch narrow and closed at its foot by a wall with a small door, as the old bridges over the gorges of Andalusia stand; the wall is cut away, the triangles across the piers' faces cut along them, the faces it hid closed with the stone of the faces above them, and the bridge stretched across between its piers (1.5 times) until they stand 7.4 m either side of its middle, 60 m high. Its ends, which came as stubs hanging off its side arches, are drawn down to the ground as abutments, which stand in the gorge's rock. The billboard's picture came blurred: the importer lays a panel inside its frame (`arcade_billboard_panel`) and draws a picture of its own for it, a striped sun going down into the sea between palms, as pixel art (204 × 102 of its own pixels, shown large with them square) in four frames of 1024 × 512 px together in `billboard.jpg`, which the game shows six a second (the sun's stripes slide down, its light glints on the water, the palms sway) and lights a little from behind; and takes its 38 bulbs apart in three groups by turns round the frame (`arcade_billboard_bulbs_N`), which the game lights one after another, five steps a second, so the light runs round the frame. The arch's banner came blank: the importer takes its two faces out into a piece of their own (`start_arch_banner`), its texture coordinates across each face from its left end to its right as seen from that side and down it from its sagging top edge, and draws it a picture of its own (`arch_banner.jpg`): "COSTA BITS" in fat orange pixel letters outlined in dark, on white between red stripes, chequered squares at either end (160 × 24 of its own pixels, shown six times larger). The checkpoints' inflatable arch is widened between its legs (`widen_arch`: its band stretched, its legs moved out, 1.43 times) until they stand clear of the road's walls, and its band drawn "CHECKPOINT" the same way, short of its own chequers (`checkpoint_banner.jpg`). The grandstand is as Meshy made it: four plain steps some 2.5 m deep, on which the game stands spectators.

The spectators are not models: they are pixel art, sheets made with an image generator, ten people across, each row a pose of a loop of cheering played forwards and back, on a flat magenta ground. `tools/make_crowd.py` keys each figure out of the magenta, brings it down until a person standing is 52 px high, whatever size each sheet drew them (some three of the sheet's pixels to each of the art's) and cuts its edge sharp, each person's poses by one box so that they move in it as on the sheet, and writes them together in `crowd.png`, a cell per person and pose. There are two sheets of ten people, four poses each. The game draws each on a card that turns to face the camera, a person standing some 2.3 m high, going through their poses forwards and back.

## Props of the motocross circuit

The motocross circuit's props were made with Meshy, as listed in [motocross-props.md](motocross-props.md) with their sizes and prompts: the start gate, the finish tower and the inflatable arch over the finish line, the paddock's tent, motorhome and van, the announcer's tower, the bleachers, the marshals' flag stands, the windsock, the food truck, the water truck, the excavator, the bulldozer and its heap of earth, the light towers and the toilets, and what lines the track (hay bales, stacks of three old tyres, plastic barriers). The circuit's ground, its jumps and its tape are built in code.

`tools/import_motocross.py` turns the GLB files into `assets/models/motocross/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its name in `SIZES`, sized by its height or, for the gate, the barrier and the vehicles, its length (the motorhome 10 m, as at 12 m it would stand 4.6 m high; the excavator 6 m high to the top of its raised arm, 8.3 m long; the food truck 6 m, as at 7 m it would stand 4.4 m high). It mends four, and tones down the heap of earth's bright orange towards earth (`TONED`):
- The hay bales came with flaps of loose straw sticking out of their edges, textured with the texture's unpainted grey: the triangles with a corner on that grey are cut away.
- One quarter of the tent's roof came grey: the texture under it is painted the roof's blue, its shading kept.
- The arch came tall and narrow: its legs are moved apart and its beam stretched between them (`widen_arch`, as Costa Bits' checkpoint arch, 2.5 times) until the finish line's 14 m fits between them, 8 m high.
- The start gate came as tall as a fence: it is squashed to 0.9 m, its fourteen bars about half a metre high, a metre for each rider, 14 m across.

The stacks of tyres stand 1 m high and the bales 1.2 m: a wall of them is a row of copies, as a long stand is several bleachers (6.9 m each) side by side.

## Props of the Great Wall

The Great Wall circuit's props were made with Meshy, as listed in [motocross-props.md](motocross-props.md): all fourteen of the list: the watchtower and the fortress gate the road runs through, the ruined tower and the beacon tower on the ridges, the stairway, the pavilion, the paifang gateway, the banner pole, the stone lion, the war drum, the supply cart, the scaffold, and below the wall the village house and the terraced fields. The wall itself, its deck and its battlements are built in code.

`tools/import_wall.py` turns the GLB files into `assets/models/great_wall/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its height in `SIZES`. The road runs along the top of the wall and through the towers on it, by the arched passage each has from front to back; a tower's lowest point is the deck's surface. Meshy made those passages for people (the watchtower's 3.4 m wide at 18 m high, the fortress gate's 6.6 m at 30 m): the road on the wall is narrow, as the deck is, and narrower still through a tower, where the circuit's walls close in (a `Narrowing`), so each passage is widened to match it (`widen_passage`: what lies either side moved out, the band over it stretched across), to 8.5 m through a watchtower and 10.5 m through the fortress gate. The watchtower came with a hole through it beside its passage, daylight showing through a triangle beside its arch: as a symmetric tower, its right half is replaced by its left one mirrored, the mesh clipped at the middle of its roof's finial. The ruined tower's windows came pink inside, and are painted a dark grey. The paifang stands over the road where it comes down to dirt, 16 m high: its middle bay is widened as a tower's passage is, to 10.5 m, with 9 m clear under its beam.

## Props of Space Station

Space Station's props were made with Meshy, as listed in [space-station-props.md](space-station-props.md), in place of what `src/game/space.rs` built out of boxes, cylinders and spheres: the rocket with its launch tower, the observatory, the radio telescope's mount and reflector, the station arch over the road, the biodome, the rover, the solar array, the habitat tower, the habitat modules, the lander and its landing pad, the mining rig, the cargo pods, the assembly building, mission control, the crawler, the fuel tanks, the communications mast, the orbital station and three boulders: every one of the list. Meshy's remesh to triangles came about 50% above the list's triangles, which leaves fewer errors in the shapes.

`tools/import_space.py` turns the GLB files into `assets/models/space_station/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its size in `SIZES`: the launch tower 62 m high, the observatory 24 m, the dish's mount 16 m and its reflector 27 m across, the station arch with its legs' inner faces 14.3 m from its middle (16 m clear under it, at Meshy's proportions; 47 m wide, 31 m high), the biodome 17.5 m long with its airlock (the dome 14 m across), the rover 6 m long, the solar array 14 m, the habitat tower 22 m, the habitat modules 30 m, the lander 9 m, the landing pad 30 m across, the mining rig 15 m, the cargo pods 5 m, the assembly building 110 m, mission control 40 m long (18 m high at Meshy's proportions), the crawler 40 m long, the fuel tanks 18 m, the mast 30 m, the orbital station 300 m across, the boulders 4 m high (the flat one 7 m long).

The reflector came tilted 31 degrees, its receiver held on two bent struts on one side, its face with holes through it and blotched grey. The importer (`mended_reflector`) turns it to face -Z with its elevation axle along X, replaces the struts with four straight ones from its rim to the receiver, moved onto its axis, closes the face with a paraboloid fitted to it just behind it (white in front, gold behind), and paints the face plain white. It prints where the axle is and where the mount's bearings are, which `src/game/space.rs` keeps (`DISH_PIVOT`, `DISH_BEARING`): the mount turns about its pedestal, the reflector nods on the bearings.

In the circuit the observatories stand half as big again as made (31 m across, 36 m high), as big as the code's were, the biodomes scaled to each one's radius; the rockets, the observatories and the dishes on concrete plinths down into the slope. Those of priorities B and C (the habitats, the lander and its pad, the mining rig, the cargo pods, the assembly building, mission control, the crawler, the fuel tanks, the mast and the orbital station) are in the pack, not placed yet.

## Props of the bays

La Bahía's and Turbo Bay's props are being made with Meshy, as listed in [bay-props.md](bay-props.md), in place of what the engine builds for them. In so far: the street lamp, the four village houses, the lighthouse, the sailboat and the motor yacht, Turbo Bay's three seafront hotels, its grand hotel and its date palm, the mooring buoy, the fishing boat and the stone jetty, the church, the windmill, the café terrace, the kiosk, the fountain and the stone hut, and Turbo Bay's marina pontoon, Ferris wheel, ferry and the dam's intake tower. The theme `bay` (`src/game/bay.rs`) places them: the lamps, the lighthouses, the boats, the hotels, the grand hotel, the palms, the buoys, the fishing boats and the jetties where the circuits' files say (the buoys floating to their middle, the jetties from their foot on the shore out to sea, their walk 1 m over the water; the pontoon floating with its walk half a metre over it; the buildings by the road, their fronts to it, on the lowest ground under them; the Ferris wheel's stand with its axle towards the road, the wheel turning once in three minutes and each gondola turning back about where it hangs, 12.3 m out from the axle, so that it stays upright; the ferry far out at sea; the intake tower on the bottom of the dam's lake, as tall as to rise 5 m over its water, its footbridge towards the dam), in its part of them; and a house where the engine places one of its own (the circuit's `houses`), its front to the road, of the kinds the circuit names (La Bahía's whitewashed, of one and two floors; Turbo Bay's painted ochre and cream, of two and three).

`tools/import_bay.py` turns the GLB files into `assets/models/bay/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its size in `SIZES`: the lamp 7.6 m high, as the engine's; the houses 5.5, 8.5, 8.5 and 11 m; the lighthouse 28 m (La Bahía's put at 22 m); the sailboat 11 m long and the yacht 15 m; the hotels 30, 24 and 36 m high; the grand hotel 80 m long (35 m high to its domes' spires); the palm 9 m, on its trunk's foot; the buoy 2 m high, the fishing boat 7 m long, the jetty 25 m long (its walk 7 m over its foot); the church 20 m high, the windmill 10 m, the café terrace 8 m long, the kiosk 3.5 m high, the fountain 3 m, the stone hut 4 m; the pontoon 30 m long; the Ferris wheel 30 m across, its stand 21 m high (its axle 19.4 m up, its platform 2.5 m); the ferry 80 m long; the intake tower 20 m high. Mended as they are read:

- The cottage (`bay_house_a`) came with its doorway open right through its wall, its frame round nothing: a board is put in it, painted with its window's shutter twice, one over the other, in a corner of its texture nothing else used.
- The sailboat came with its mast leaning from its bow, its boom hanging with no mast at its end and its mainsail furled under a blue cover: all of it above the boom is taken away, and a mast stands up from the boom's end with a white mainsail and a jib on it, bellied a little.
- The grand hotel came with its round corner towers open on their outer sides, their middle floors' walls missing and the balconies there in the air: each tower gets a plain round wall of its stone just inside its own, which only shows through the holes. The middle of its back came with its windows only faintly carved: its texture there (no other triangle shares it) is painted over with three windows of its wing, as seen from the back.
- The church came with its front open under its round window, from side to side, its door painted on its back wall far inside and the stone arch of its doorway standing on its own: its front wall is put back in the white of its plaster, and a board behind the arch is painted with what was seen through it, its door. The stone hut's limestone is Meshy's plain grey: nothing is taken away from it as unpainted.
- The Ferris wheel came as a flat grey disc with its spokes and most of its rim painted on it, which goes with the rest of what Meshy did not paint: it gets a white rim and twenty spokes on each face, as thin tubes. Its gondolas are split off (`tb_ferris_gondola_00` to `_16`), gathered from the small pieces by its rim that lie within 0.06 of one another. Meshy hung them nearer the axle at the bottom than at the top, so the game hangs each from a point the same 12.3 m from the axle, towards its middle.
- The lamp's and the lighthouse's glass are split off as pieces of their own (`bay_lamp_glass`, `bay_lighthouse_glass`), which the game lights.

## Props of Loop Island

Loop Island's props are being made with Meshy, as listed in [loop-island-props.md](loop-island-props.md), in place of what the engine builds for it. So far: the totem pole, the sunflower, the two palms, the bush, the clump of tulips, the rock pillar and the rock arch, the tiki torch, the lighthouse, the hot air balloon and three floating islands. The theme `loop_island` (`src/game/loop_island.rs`) places them where the engine placed its own, from its part of the circuit's file (`palms`, `sunflowers`, `totems`): the palms in rows on land at least a metre over the water, the tall one and the short one in turn, each turned at random and 0.85 to 1.2 times its size; the sunflowers in rows on grass, facing the road give or take a sixth of a turn; the totems 14.7 m from the road's middle, just past its wall, facing it. And what the engine has none of, from the theme's own lists: the bushes in rows on land and the tulips in rows on grass, each turned at random (`bushes`, `flowers`); the rock pillars (`pillars`) on the hills inside the lap and standing in the sea off the south shore, and the arch (`arches`) in the open sea beside the beach road's bridge, its opening to the road, each on the lowest ground under it (the sea's bottom, in the sea) and half a metre into it; the tiki torches in rows along the start straight just past its hedges (`torches`), their flames lit, put twice crossed as they came flat; the lighthouse on the islet in the round bay (`lighthouses`), its lantern lit; the balloons (`balloons`) high over the island, drifting round circles 40 m wide in four minutes and rising and falling 3 m, and the floating islands (`floating_islands`, the three in turn) beyond the waterfalls, rising and falling 1.5 m (`Drifting`, moved by `LoopIslandPlugin`).

`tools/import_loop_island.py` turns the GLB files into `assets/models/loop_island/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its size in `SIZES`: the totem 7.5 m high to its wings' tips, the sunflower 3 m, the palms 9 m and 6 m, on their trunks' foot, the rock pillar 14 m, the bush 2.5 m, the tulips 1.2 m, the arch 26 m long (21 m high), the torch 2.5 m, the lighthouse 14 m, the balloon 18 m, the floating islands 12, 24 and 14 m across. The torch's flame and the lighthouse's lantern glass are split off as pieces of their own (`li_tiki_flame`, `li_lighthouse_glass`, as the bay's lanterns), which the game lights. Meshy's unpainted mid-grey triangles are taken away, as for Gold Mine's. The bush came as a relief, a quarter as deep as it is wide with a flat back: its back is taken away, the rest mirrored through it and the whole crossed with itself turned a quarter round, so that it is round from every side (`rounded`).

## Props of Gold Mine

Gold Mine's props are being made with Meshy, as listed in [gold-mine-props.md](gold-mine-props.md), in place of what `src/game/mine.rs` and `src/game/desert.rs` build in code. In so far: the headframe and its winding wheel, the trestle, the ore cart, the lantern on its post and the piles of crates, barrels and ore, which `src/game/mine.rs` places in place of its own; and the gas station, the pumpjack (its frame, beam and crank), the viaduct, the pueblo, the three saguaros and the diamond sign's post and board, which `src/game/desert.rs` places in place of its own.

`tools/import_gold_mine.py` turns the GLB files into `assets/models/gold_mine/` as `tools/import_props.py` does Ghost Island's (`props.bin`, and `color.jpg`, an atlas of each prop's texture at 512 × 512), each by its size in `SIZES`: the headframe 20 m high, its wheel 3.6 m across, the trestle 49 m long (28 m high at Meshy's proportions, its bents' inner faces 12 m from its middle), the cart 1.7 m high, its wheels then on the rails' gauge; the gas station 10 m high to its sign's top (Meshy made its pumps and doors big for it: they stand 3 m and 4 m high, 16.7 m along the road), the pumpjack's frame 6 m high (12 m long), its beam 9 m long, its crank 2.4 m across, the viaduct 59 m long (its deck's underside 26 m over its columns' feet, the deck 4.4 m deep), the pueblo 25 m across (17 m high), the saguaros 7 m, 9 m and 3 m high (scaled 0.8 to 1.25 in the circuit), the sign 3.2 m corner to corner, its middle 6.2 m up; the lantern's post 3.6 m high (its arm reaching 1.1 m), the crates 3.2 m long (2.7 m high), the barrels 2.6 m long (1.7 m high), the heap of ore 5.2 m across (2.7 m high); the locomotive 2.9 m long (2.4 m high: at that size its wheels stand on the rails' gauge, as the cart's), the general store 9 m high (9.4 m wide, 12.7 m deep), the assay office 6 m, the water tower 14 m, the stamp mill 18 m (12.3 m by 11.3 m), the windpump 12 m (its wheel 3.4 m across), the adit 9.5 m high (10 m wide, its rock reaching 20 m back); the covered wagon 3.6 m high (5.1 m long), the powder house 4 m, the skull on its post 2.5 m, the sandstone arch 30 m (29 m across).

Meshy filled some gaps that should be open, between the wheel's spokes and inside the timbers' crossed braces, with flat triangles it did not paint, their texture plain mid grey: the importer takes them away from every prop (`without_unpainted`). The cart came with one of its wheels turned a quarter round and out of line with the others: it is turned back into line (`straightened_wheel`). The importer prints where the wheel's axle is on the headframe, between its two bearings, and how high the trestle's deck is over its feet, which `src/game/mine.rs` keeps (`SHEAVE_AXLE`, `TRESTLE_DECK`). The pumpjack's beam came with both its pitman arms on one side of it, one behind the other: the nearer is replaced by the farther mirrored to the other side (`paired_pitman_arms`). Its crank came with its two arms leant different ways: its -X side is replaced by its +X side mirrored (`paired_crank_arms`). The importer prints where the beam rests on the samson post and the crank turns on the gearbox, and where the beam's saddle and the crank's shaft are on them (`PIVOT`, `CRANK`, `BEAM_PIVOT`, `CRANK_AXLE` in `src/game/desert.rs`), and the viaduct's deck's underside and depth (`VIADUCT_UNDERSIDE`, `VIADUCT_DEPTH`).

In the circuit the trestle's deck is put just under the rails the game lays on it, 7 m over the road, its feet down in the rock beyond the walls (6 m clear under it between them); the headframe's back leg leans away from the road, and its wheel turns between its bearings, face on to the road. The carts' gold nuggets of the code are gone: Meshy's ore has its gold flecks painted. The gas station and the pueblo face the road, on the lowest ground under their corners; the viaduct's deck stands 14 m over the road, its columns in the rock beyond the walls. The pumpjack's beam nods half as far as the code's did (0.14 rad), so that its pitman arms go up and down as far as the crank's pins, the crank a quarter turn ahead. The gas station's round sign is blank: the code's said "GAS". The tumbleweed stays the code's: Meshy did not manage it. The diamond sign's board came plain yellow, as asked: the game lays its picture (its colour, green, yellow or red, and its arrow) just before the board's front (`SIGN_HEIGHT`, `SIGN_FRONT`, printed by the importer). The young saguaro's spines came unpainted, and go with the rest of what Meshy did not paint. The lantern comes apart in two pieces (`lantern_glass`, through `PARTS` in `tools/import_props.py`): the post with the lantern's cage, and the lantern's amber glass, which the game draws glowing as the code's lamp did; the importer prints where the post's foot is (`POST_FOOT`). Its arm reaches out over the road. The piles stand 0.15 m into the ground, each piece turned as the pile's place along the road has it: a supplies pile is the crates with the barrels beside them (the code's box of dynamite is gone), an ore pile the heap, its gold painted (the code's gold nuggets are gone).

The buildings and the extras that the code never had, placed by the circuit's file: a locomotive heads each rail line's train (not the trestle's cart), its chimney to the fore, 2.7 m before the last cart, the whole train rolling as one (the carts used to bunch at the far end of their line). An adit (`entrances` of the mine's theme) stands in a rock wall of the canyon, its face 13.5 m from the road's middle, its rails reaching out to 1.6 m short of the walls, its rock back in the wall's. The desert's `buildings` face the road on the lowest ground under them: the general store and the stamp mill across from it on the way into town, the assay office on the start straight, the water tower behind the rails, and two windpumps, in the dunes and by the pueblo. The windpump comes apart in two pieces (`windmill_wheel`): the tower with its tail, and the wheel, which turns about its hub (`WINDPUMP_HUB`, printed by the importer: the middle of its blades). Meshy put the tail beside the wheel rather than behind it; it is left so. Also among the `buildings`: two covered wagons, side on to the road, in town and across from the pueblo; a powder house on its own in the dunes; three cattle skulls on posts by the road through them; and the sandstone arch 220 m off across the dunes, broadside on. None stands on another or on a pumpjack.

## Textures

The scenery textures are CC0 (public domain) photos from [Poly Haven](https://polyhaven.com), reduced in size and retouched to look closer to 90s games: more saturation, less contrast in the asphalt cracks and the grass recoloured to a brighter green. Mipmaps are computed at startup so distant surfaces do not flicker (`motorust-engine/src/world/textures.rs`).

| File | Used for |
|---|---|
| `motorust-engine/assets/textures/asphalt.jpg` | Road |
| `motorust-engine/assets/textures/grass.jpg` | Grassy terrain and hedges |
| `motorust-engine/assets/textures/rock.jpg` | Rocky terrain, crags and rock faces |
| `motorust-engine/assets/textures/sand.jpg` | Beaches |
| `motorust-engine/assets/textures/wall.jpg` | Stone walls |
| `motorust-engine/assets/textures/roof.jpg` | Tiled roofs |
| `motorust-engine/assets/textures/plaster.jpg` | Plastered and concrete surfaces: houses, hotels, walls and structures |
| *(procedural)* `crowd` | Pixelated grandstand spectators with vibrant retro clothing |
| *(procedural)* `checker` | Start/finish and tunnel checkerboard strip |
| *(procedural)* `panels` | Concrete tunnel lining panels |
| *(procedural)* sky | Sky dome: a gradient from deep blue overhead to the fog colour at the horizon, the sun, and cartoon clouds drawn with zeno (`motorust-engine/src/world/sky.rs`) |

The labels use the [Russo One](https://fonts.google.com/specimen/Russo+One) font by Jovanny Lemonad, under the SIL Open Font License 1.1 (`motorust-engine/assets/fonts/RussoOne-OFL.txt`).

The textures and the font are the engine's (its content pack, `motorust-engine/assets/pack.txt`), the bike models the game's (`assets/pack.txt`); both packs are built into the release executable, so you do not need to copy the `assets` folders to play. See [`motorust-engine/assets/CREDITS.md`](../motorust-engine/assets/CREDITS.md) for the original Poly Haven sources and licences, and [`assets/CREDITS.md`](../assets/CREDITS.md) for the game's models.
