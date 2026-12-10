# Motocross: models to make with Meshy

These are the models to make with Meshy for the two motocross circuits and their bikes:

- **The classic motocross circuit** (working name *Valle MX*): a dirt track cut into a valley of rolling hills, with tabletops, doubles, whoops, berms and a sand section, a paddock of tents and vans, hay bales and tape along the lap.
- **The Great Wall circuit** (working name *La Gran Muralla*): ridden along the top of an ancient fortified wall that climbs and drops over steep mountain ridges, through its watchtowers, down to dirt and back up, with a fortress pass at the start.

Every model is a generic, original design. None carries a brand, a logo, a sponsor, a team's emblem, a race number or lettering of any kind, real or invented: the game paints its own texts. The bikes in particular must look like no maker's bike: no orange-and-black, yellow-and-blue or red-and-white livery copied from a factory team, no maker's tank shape or graphics.

Sizes are in the game's metres, which are real metres: a road bike is about 2 m long and the road's walls stand 11.5 m from its middle. The size is what the importer scales each model to: the height, or the length or width where the row says so.

**What is not asked of Meshy**, because the game builds it in code to follow the lap: the track's dirt surface, its ruts, berms and jumps (the circuit's height profile and banking), the tape and stakes along the edges, and the Great Wall's own deck and battlements along the road (a crenellated parapet each side, as the road's walls). Meshy makes what stands on or by them.

## Settings for every model

- **Mode:** Text to 3D. Export as GLB.
- **Topology:** triangles; **target polycount** as in the tables (Meshy's remesh).
- **Texture:** base colour for the props (the game ignores their normal and metal-roughness maps); base colour and metal-roughness for the bikes.
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Negative prompt** (where Meshy offers one), for all:
  > text, letters, numbers, logo, brand, emblem, trademark, sponsor decals, race number, ground plane, base, pedestal, multiple objects, people, photorealistic, noisy texture

Each circuit has its own ending, added to the end of every prompt of its table:

- **Classic motocross** (`mx_` models):
  > stylized low-poly game asset, sunny outdoor motocross race look, bright saturated colours, dusty and a little worn, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no logos
- **Great Wall** (`wall_` models):
  > stylized low-poly game asset, ancient Chinese architecture, weathered grey brick and stone, dark grey roof tiles, red lacquered wood and gold accents, warm afternoon light, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no calligraphy, no logos

Check each result before sending it: Meshy sometimes invents letters on banners, signs, vans and fuel tanks, and Chinese characters on plaques and flags. Where it does, regenerate it.

**Priority:** **A** what the riders pass closest or see most, **B** what adds variety, **C** later or optional.

## The motocross bikes

One for each bike of the roster (`assets/bikes/roster.ron`), in that bike's colours, as its `motocross` model, as the hover bikes are its `hover` one. Until a bike has its own, it rides the nearest in colour of those made, so the first three (A) cover the roster.

Ask for each as the road bikes were asked for, so that `tools/import_models.py` can take it apart: **side-on, standing on both wheels, nose to -X, the fork as separate tubes** (so the steering turns), the wheels as separate pieces, no rider, no stand. Its tyres are replaced by the game's own (knobbly ones in code), so their shape does not matter much, but the rims should be clear of the bodywork.

A modern 450 cc motocross bike: about **2.18 m long**, wheelbase **1.48 m**, seat **0.96 m** high, a 21-inch front wheel and an 18 or 19-inch rear one, long-travel suspension, a high front mudguard, a number plate at the front and on the side panels (blank, plain colour), a high flat seat, wide handlebars with a crossbar pad, footpegs, a single exhaust silencer on the right.

| Name | For | Colours | Length | Triangles | Priority |
|---|---|---|---|---|---|
| `shogun_mx` | Shogun TZ | Blue and white | 2.18 m | 15,000 | A |
| `azura_mx` | Azura RZ | Yellow, white and black | 2.18 m | 15,000 | A |
| `falcon_mx` | Falcon KRZ | Red, blue and white | 2.18 m | 15,000 | A |
| `kraken_mx` | Kraken RS | Lime green and black | 2.18 m | 15,000 | B |
| `cobra_mx` | Cobra XT | Orange and black | 2.18 m | 15,000 | B |
| `legend_mx` | Legend 88 | White and red | 2.18 m | 15,000 | B |
| `stiletto_mx` | Stiletto V4 | Red | 2.18 m | 15,000 | C |
| `ronin_mx` | Ronin YS | Blue and black | 2.18 m | 15,000 | C |

**The prompt**, with each bike's colours where it says `<COLOURS>`, and the classic motocross ending:

> A modern motocross dirt bike seen from the side, standing on both wheels, long-travel upside-down front fork with two separate fork tubes, tall front mudguard, front number plate and side number panels left blank in plain colour, high flat seat, slim tank, wide handlebars with a crossbar pad, single silencer on the right side, spoked wheels with knobbly off-road tyres, aluminium frame, plastics in <COLOURS>, black and grey mechanical parts, no rider, no kickstand

### Their riders (B)

Motocross riders do not ride tucked in leathers: they stand on the pegs, in a jersey and loose trousers, with a peaked helmet and goggles. Each bike carries its own rider, auto-rigged by Meshy (the one with a skin, as for the road bikes), about **1.75 m** standing, in **T-pose**, about **10,000 triangles**, in the same colours as its bike. Until they are made, the motocross bikes carry the riders of the road bikes.

| Name | For | Colours | Height | Triangles | Priority |
|---|---|---|---|---|---|
| `shogun_mx_rider` | Shogun TZ | Blue and white | 1.75 m | 10,000 | B |
| `azura_mx_rider` | Azura RZ | Yellow, white and black | 1.75 m | 10,000 | B |
| `falcon_mx_rider` | Falcon KRZ | Red, blue and white | 1.75 m | 10,000 | B |
| `kraken_mx_rider`, `cobra_mx_rider`, `legend_mx_rider`, `stiletto_mx_rider`, `ronin_mx_rider` | The rest | Theirs | 1.75 m | 10,000 each | C |

> A motocross rider in T-pose, full-body, standing straight, arms out horizontally, wearing a motocross helmet with a long peak and a chin bar, goggles over the eyes, a loose long-sleeved jersey and loose riding trousers in <COLOURS>, chest protector under the jersey, knee braces, tall motocross boots with buckles, gloves, no number, no text, no logos

## The classic motocross circuit (`mx_`)

**Made and imported** (`tools/import_motocross.py`, see [models.md](models.md#props-of-the-motocross-circuit)): all twenty. Some are sized otherwise than asked, to what Meshy made: the start gate came with fourteen bars and is 14 m across, a gate for fourteen riders (several side by side for more); the tyre wall came as one stack of three tyres, 1 m high, laid in rows; the bleachers came with five rows, 6.9 m long at 3.5 m high, set side by side; the hay bales are 1.2 m high and the barrier 0.7 m; the motorhome is 10 m long (3.8 m high), the van 6.5 m with its ramp down, the excavator 6 m high to its raised arm, the flag stand 3.5 m to its flag, the food truck 6 m long (3.8 m high with its hatch's awning up), the bulldozer 3.5 m high.

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `mx_start_gate` | Metal start gate: a row of drop-down bars on a low frame | 40 m wide, 0.6 m high | 2,500 | A | Across the start, behind the grid |
| `mx_finish_tower` | Finish line tower with a flag marshal's platform | 8 m high | 1,500 | A | Beside the finish line |
| `mx_arch` | Inflatable arch over the track, blank panels | 14 m between its feet, 7 m clear under it | 1,200 | A | Over the finish line |
| `mx_hay_bales` | Stack of square hay bales | 1.5 m high, 3 m long | 400 | A | Lining the outside of the berms, many copies |
| `mx_plastic_barrier` | Interlocking plastic barrier block | 1 m high, 2 m long | 300 | A | Along the edges, many copies |
| `mx_tyre_wall` | Row of stacked old tyres, painted white | 1.2 m high, 4 m long | 800 | A | Outside of the jumps' landings |
| `mx_bleachers` | Open metal bleachers, a few rows | 5 m high, 20 m long | 2,500 | A | By the start straight and the big jump |
| `mx_paddock_tent` | Pop-up team tent with a bike stand and tool chest under it | 3 m high, 6 m wide | 1,500 | A | The paddock, several copies |
| `mx_team_van` | Plain box van with its side door open | 6 m long | 2,000 | B | The paddock |
| `mx_motorhome` | Big race motorhome with an awning out | 12 m long | 2,500 | B | The paddock |
| `mx_announcer_tower` | Wooden announcer booth on stilts | 9 m high | 1,500 | B | Over the paddock, facing the track |
| `mx_flag_stand` | Small raised flag marshal's stand with a flag | 3 m high | 500 | B | At the top of the jumps, several copies |
| `mx_water_truck` | Water truck for wetting the dirt | 9 m long | 2,000 | B | Parked outside the track |
| `mx_excavator` | Tracked excavator, its arm raised | 4 m high | 2,500 | B | Behind the sand section, by a dirt pile |
| `mx_bulldozer` | Bulldozer with its blade down | 3.5 m high | 2,000 | C | By the excavator |
| `mx_light_tower` | Mobile light tower on a trailer, mast up | 9 m high | 800 | C | Round the paddock |
| `mx_food_truck` | Food truck with its serving hatch open | 7 m long | 2,000 | C | Behind the bleachers |
| `mx_toilets` | Row of three portable toilets | 2.4 m high | 600 | C | Behind the paddock |
| `mx_windsock` | Windsock on a pole | 6 m high | 300 | C | On the hill by the big jump |
| `mx_dirt_pile` | Heap of loose earth | 3 m high | 600 | C | By the machines |

### Their prompts

Each followed by the classic motocross ending.

- **`mx_start_gate`:** A long motocross starting gate, a low steel frame running across the track with a row of many identical hinged metal drop-bars standing upright side by side, each bar a flat plate, painted blue with yellow tips, concrete footing blocks at each end.
- **`mx_finish_tower`:** A small steel scaffold tower beside a race finish line, a ladder up one side, a railed platform on top with a small sun roof, a checkered flag hanging from a pole on the railing.
- **`mx_arch`:** A large inflatable arch spanning a race track, two thick round legs joined by a rounded top, plain white and blue panels with no text, guy ropes pegged to the ground.
- **`mx_hay_bales`:** A neat stack of square straw hay bales, two rows high, golden yellow, tied with twine, a little loose straw.
- **`mx_plastic_barrier`:** A single interlocking plastic safety barrier block for a race track, hollow moulded plastic, sloped sides, alternating red and white, joints at each end.
- **`mx_tyre_wall`:** A row of old car tyres stacked three high, bolted together, painted white with red bands, a little dusty.
- **`mx_bleachers`:** Open aluminium bleachers, five rows of empty bench seats rising on a steel frame, a railing at the back and sides, steps at one end.
- **`mx_paddock_tent`:** A square pop-up canopy tent for a motocross team, plain coloured roof with no text, a workbench, a red tool chest and an empty bike work stand under it.
- **`mx_team_van`:** A plain white box van with its side sliding door open, a ramp at the back, tyre racks inside, no markings.
- **`mx_motorhome`:** A large white race motorhome with plain grey and blue stripes, a long striped awning rolled out at its side, folding chairs under it, no markings.
- **`mx_announcer_tower`:** A wooden announcer's booth on four tall wooden stilts with cross braces, a ladder up to it, big open windows facing forward, a slanted tin roof, two loudspeakers on the roof.
- **`mx_flag_stand`:** A small wooden flag marshal's platform raised on legs, a short ladder, a yellow flag on a pole.
- **`mx_water_truck`:** A heavy water tanker truck with spray bars at the back, yellow cab, rounded steel tank, dusty wheels, no markings.
- **`mx_excavator`:** A tracked hydraulic excavator with its arm and bucket raised, yellow body, black tracks, dusty, no markings.
- **`mx_bulldozer`:** A tracked bulldozer with its blade lowered, yellow body, black tracks, a ripper at the back, dusty, no markings.
- **`mx_light_tower`:** A mobile floodlight tower on a two-wheeled trailer, a tall telescopic mast with four lamps on top, outrigger legs down.
- **`mx_food_truck`:** A small retro food truck with its serving hatch open and its awning up, painted cream and teal, a menu board left blank, no text.
- **`mx_toilets`:** Three portable toilet cabins standing in a row, moulded plastic, blue and grey, vent pipes on the roofs.
- **`mx_windsock`:** An orange and white striped windsock on a tall thin metal pole, blowing out horizontally.
- **`mx_dirt_pile`:** A heap of loose brown earth and clods, roughly conical, with a few stones.

## The Great Wall circuit (`wall_`)

**Made and imported** (`tools/import_wall.py`, see [models.md](models.md#props-of-the-great-wall)): the four of priority A. The towers the road runs through are sized otherwise than asked: the road on the wall is narrow, as the deck is, and narrower through a tower (the circuit's walls close in there), not the 23 m of the other circuits; their passages are widened to it, 8.5 m through the watchtower (18 m high) and 10.5 m through the fortress gate (30 m high), rather than 26 m. Of priority B, all five: the stairway 20 m long (13 m high, as Meshy made it, rather than 8), the pavilion 7 m, the paifang 16 m high with its middle bay widened to 10.5 m (9 m clear) for the same narrow road, the banner pole 9 m, the stone lion 3 m. Of priority C, all five: the war drum 3 m high, the supply cart 2 m, the scaffold 10 m (9 m long), the village house 6 m (15 m square), the terraced fields 24 m across (9 m high, at Meshy's proportions).

The deck of the wall the bikes ride and its battlements are built in code (see above). Meshy makes what stands on the wall, spans it, and stands round it in the mountains. "Wide" is across the road: the deck is the road, so whatever the bikes ride through must leave the road clear (the walls stand 11.5 m from the middle on most circuits; this one may be narrower).

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `wall_watchtower` | Two-storey square watchtower the road passes through, arched openings front and back | 26 m wide between its inner faces, 9 m clear under its arch, 16 m high | 3,500 | A | Over the road every few hundred metres, several copies |
| `wall_gate_fortress` | Fortress gate tower with a pavilion of three roofs on top, an arched gateway | 26 m wide between its inner faces, 10 m clear, 30 m high | 5,000 | A | Over the start straight |
| `wall_ruined_tower` | Ruined watchtower, its top fallen, brick crumbling | 14 m high | 2,500 | A | Beside the wall on the ridges, several copies |
| `wall_beacon_tower` | Solid beacon tower with a fire pit and smoke on top | 12 m high | 1,500 | A | On the peaks away from the wall, several copies |
| `wall_stair_ramp` | Steep stone stairway of the wall, as a ramp beside it | 8 m high, 20 m long | 1,500 | B | Beside the road where it climbs (scenery, not ridden) |
| `wall_pavilion` | Small open pavilion with an upturned roof on red columns | 7 m high | 2,000 | B | On terraces below the wall |
| `wall_paifang` | Ornamental gateway of wood and stone, three bays | 26 m wide between its inner faces, 9 m clear | 2,500 | B | Over the road where it comes down to dirt |
| `wall_banner_pole` | Tall pole with a long hanging triangular war banner, plain red with a gold border | 9 m high | 300 | B | Along the battlements, many copies |
| `wall_stone_lion` | Guardian stone lion on its plinth | 3 m high | 1,500 | B | Each side of the fortress gate |
| `wall_war_drum` | Big war drum on a wooden stand | 3 m high | 800 | C | On the fortress, by the start |
| `wall_supply_cart` | Wooden two-wheeled supply cart with sacks | 2 m high | 1,000 | C | In the fortress yard and on the dirt stretches |
| `wall_scaffold` | Wooden scaffolding of poles lashed together, by a repaired stretch | 10 m high, 12 m long | 1,500 | C | Beside the road on one stretch |
| `wall_village_house` | Courtyard house with a grey tiled roof | 6 m high | 2,500 | C | The village in the valley below, several copies |
| `wall_terrace_steps` | Stepped terraced field of earth with stone retaining walls | 6 m high, 30 m wide | 1,000 | C | The slopes below the wall |

### Their prompts

Each followed by the Great Wall ending.

- **`wall_watchtower`:** A square two-storey watchtower of the Great Wall of China style, built of grey brick on a stone base, a wide arched passage running straight through it from front to back at ground level, small arched windows on the upper storey, crenellated battlements on its flat roof, a small hip-roofed guard hut on top.
- **`wall_gate_fortress`:** A massive fortress gate tower of an ancient Chinese mountain pass, a thick grey brick base with one wide arched gateway through it, on top a three-storey wooden pavilion with sweeping upturned grey tiled roofs, red columns and lattice windows, crenellated battlements round the base's top.
- **`wall_ruined_tower`:** A ruined square watchtower of an ancient Chinese wall, grey brick crumbling at the top, a collapsed corner, arched window openings, grass and small shrubs growing out of the cracks.
- **`wall_beacon_tower`:** A solid square beacon tower of rammed earth and brick, slightly tapering, a low parapet on its top round a fire pit with flames and a column of grey smoke rising.
- **`wall_stair_ramp`:** A steep stone stairway of an ancient fortified wall climbing a slope, worn grey stone steps between two crenellated parapets of grey brick.
- **`wall_pavilion`:** A small open Chinese pavilion, a square stone platform, four red lacquered columns, a single upturned roof of grey tiles with curled corners and a gold finial.
- **`wall_paifang`:** A Chinese ornamental gateway (paifang) of three bays, red lacquered wooden columns on stone bases, carved and painted beams in blue, green and gold, small upturned tiled roofs over each bay, the middle bay wide and tall, a blank plaque with no characters.
- **`wall_banner_pole`:** A tall wooden pole with a long narrow triangular war banner hanging from a crossbar, plain red cloth with a gold border, no characters, no symbols.
- **`wall_stone_lion`:** A Chinese guardian stone lion sitting on a carved rectangular stone plinth, curly mane, one paw on a ball, grey weathered stone.
- **`wall_war_drum`:** A large ancient Chinese war drum, a red barrel drum with brass studs, tilted on a carved wooden stand, two drumsticks resting on it.
- **`wall_supply_cart`:** An old wooden two-wheeled hand cart with big spoked wheels, loaded with grain sacks and a clay jar.
- **`wall_scaffold`:** Traditional wooden scaffolding of bamboo poles lashed together with rope, with planks at two levels, leaning against a stretch of grey brick wall.
- **`wall_village_house`:** A traditional northern Chinese courtyard house, grey brick walls, a grey tiled roof with gently upturned eaves, red wooden doors and lattice windows, a low courtyard wall.
- **`wall_terrace_steps`:** Three stepped terraced farm fields on a hillside, each level held by a dry stone retaining wall, brown earth with rows of young green crops.

### Trees for the mountains (B)

Like the other trees of the game (see [models.md](models.md#trees)): one mesh of about **400 triangles**, base colour only, standing, no ground. Added to `tools/import_trees.py` with `--keep`.

| Name | What | Height in the game | Triangles | Priority |
|---|---|---|---|---|
| `chinese_pine` | Chinese red pine, flat-topped and windswept | 10 m | 400 | B |
| `wild_apricot` | Wild apricot tree in pale pink blossom | 5 m | 400 | B |
| `oak_autumn` | Mongolian oak in autumn, orange and red leaves | 9 m | 400 | C |

- **`chinese_pine`:** A Chinese red pine tree, a crooked reddish trunk, branches spreading in flat horizontal layers, a broad flat-topped windswept crown of dark green needles, stylized low-poly game tree, single object, no ground.
- **`wild_apricot`:** A small wild apricot tree in full blossom, a twisted dark trunk, a round open crown covered in pale pink and white flowers, stylized low-poly game tree, single object, no ground.
- **`oak_autumn`:** A Mongolian oak tree in autumn, a sturdy trunk, a dense rounded crown of orange, red and yellow leaves, stylized low-poly game tree, single object, no ground.

The trees of the classic motocross circuit are the ones the game already has (poplars, broadleaves, maritime pines).

## Summary

| Group | Models | Triangles in all (about) |
|---|---|---|
| Motocross bikes | 8 (3 first) | 120,000 |
| Their riders | 8 (3 first) | 80,000 |
| Classic motocross props | 20 | 29,000 |
| Great Wall props | 14 | 27,000 |
| Trees | 3 | 1,200 |

To start with, the **A** rows: the three bikes `shogun_mx`, `azura_mx` and `falcon_mx`, the eight `mx_` props and the four `wall_` props.
