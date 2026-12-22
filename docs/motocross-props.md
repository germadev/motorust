# Motocross: models to make with Meshy

These are the models to make with Meshy for the motocross circuits and their bikes:

- **The classic motocross circuit** (working name *Valle MX*): a dirt track cut into a valley of rolling hills, with tabletops, doubles, whoops, berms and a sand section, a paddock of tents and vans, hay bales and tape along the lap.
- **The Great Wall circuit** (working name *La Gran Muralla*): ridden along the top of an ancient fortified wall that climbs and drops over steep mountain ridges, through its watchtowers, down to dirt and back up, with a fortress pass at the start.
- **The Egypt circuit** (working name *Arenas de Giza*): a sand track over the dunes on the edge of the desert, the pyramids and the sphinx on the skyline, through a temple's gateway at the start, along an avenue of columns and statues half buried in sand, down to the palms and mud-brick village of an oasis by the Nile, and back up the dunes.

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
- **Egypt** (`eg_` models):
  > stylized low-poly game asset, ancient Egypt in the desert, weathered sandstone and limestone, warm golden sand, faded painted ochre, turquoise and gold accents, bright midday sun, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no readable hieroglyphs, no logos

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


### A second list for the classic circuit

All twenty of the first list are made. These add what the circuit still lacks once it is built: the edge between the spectators and the track, a podium, and the valley's farm round the track. Their prompts take the classic motocross ending too.

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `mx_spectator_fence` | Orange plastic mesh safety fence on metal posts | 1.2 m high, 10 m long | 300 | A | Between the spectators and the track, many copies |
| `mx_podium` | Three-step winners' podium, plain, blank faces | 2 m high, 5 m wide | 600 | A | By the finish tower |
| `mx_round_bales` | Three big round hay bales lying in a field, wrapped in twine | 1.6 m high | 500 | B | The fields of the valley, many copies |
| `mx_barn` | Old wooden farm barn with a gambrel roof and big doors | 10 m high | 2,000 | B | The farm on the valley's side |
| `mx_tractor_harrow` | Farm tractor pulling a wide track-grooming harrow | 7 m long | 2,500 | B | Parked outside the track, by the water truck |
| `mx_quad` | Marshal's quad bike with a rack at the back | 2 m long | 1,500 | B | By the flag stands, a few |
| `mx_bike_wash` | Bike wash bay: a concrete pad, a frame of pipes with hoses hanging, a drain | 3.5 m high, 6 m wide | 800 | B | The paddock |
| `mx_pickup_trailer` | Pickup truck towing an open bike trailer, no markings | 10 m long | 2,500 | B | The spectators' parking, several copies |
| `mx_generator` | Towable generator on two wheels, cables coiled on it | 2.5 m long | 500 | B | The paddock, by the light towers |
| `mx_camping_tent` | Dome tent with two folding camp chairs and a cool box | 4 m across | 600 | C | On the hillside where the spectators camp, several copies |
| `mx_farm_fence` | Wooden rail fence of the fields | 1.4 m high, 10 m long | 200 | C | Round the fields, many copies |
| `mx_medical_truck` | Medical 4x4 truck, white with plain red and yellow bands, no crosses, no text | 6 m long | 2,000 | C | By the start, parked |
| `mx_big_screen` | Big outdoor video screen on a trailer, its screen blank and black | 8 m high | 600 | C | Facing the bleachers |

- **`mx_spectator_fence`:** A length of orange plastic mesh safety fencing stretched between thin metal posts driven into the ground, slightly sagging between the posts.
- **`mx_podium`:** A three-step winners' podium, the middle step highest, the left second and the right lowest, plain white and blue panels, the faces of the steps blank with no numbers.
- **`mx_round_bales`:** Three big round hay bales lying on their sides in a loose group, golden straw rolled tight, a little loose straw at their edges.
- **`mx_barn`:** An old wooden farm barn, red-brown weathered planks, a gambrel roof of grey corrugated metal, two big sliding doors at the front, a small hayloft door above them.
- **`mx_tractor_harrow`:** A green farm tractor with big rear wheels and a small cab, towing a wide steel harrow of chains and tines for levelling dirt, dusty, no markings.
- **`mx_quad`:** A sturdy four-wheeled quad bike, knobbly tyres, plain red bodywork, a steel rack at the back with a small toolbox strapped on, no markings.
- **`mx_bike_wash`:** An outdoor bike wash bay, a square concrete pad with a drain in the middle, a frame of steel pipes over it with three hoses and spray guns hanging, a small water tank beside it.
- **`mx_pickup_trailer`:** A plain white pickup truck towing an open flat trailer with rails for three bikes, the trailer empty, no markings.
- **`mx_generator`:** A small towable diesel generator, a yellow steel box on two wheels with a tow bar, a vent grille, coiled black cables on top.
- **`mx_camping_tent`:** A green dome camping tent with its door unzipped, two folding camp chairs and a blue cool box in front of it.
- **`mx_farm_fence`:** A length of rustic wooden farm fence, three horizontal rails nailed to rough posts, weathered grey wood.
- **`mx_medical_truck`:** A boxy white 4x4 medical response truck, plain red and yellow chequered bands along its sides, a light bar on the roof, rear doors, no crosses, no text.
- **`mx_big_screen`:** A big outdoor video screen on a road trailer, a tall black screen in a steel frame on a telescopic mast, outrigger legs down, the screen blank and dark.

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


### A second list for the Great Wall

All fourteen of the first list are made. These add the wall going on over the far ridges, beyond where the bikes ride, and fill the valley below it. Their prompts take the Great Wall ending too.

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `wall_far_stretch` | A stretch of the wall following a ridge, with a square tower at one end, simple, for far off | 60 m long, 15 m high to the tower's top | 1,500 | A | On the far ridges, end to end, many copies |
| `wall_lantern_post` | Red paper lantern hanging from a short wooden post with an arm | 3.5 m high | 300 | A | Along the deck, by the battlements, many copies |
| `wall_rock_spire` | Weathered granite crag, tall and jagged | 25 m high | 600 | B | On the ridge tops beside the wall |
| `wall_cannon` | Old bronze cannon on a wooden carriage with two wheels | 1.2 m high, 2.5 m long | 600 | B | On the deck by the towers, aimed outwards |
| `wall_army_tent` | Round army tent of felt with a pointed top and a small pennant | 4 m high | 800 | B | A camp in the valley below the fortress, several copies |
| `wall_pagoda` | Brick pagoda of seven tiers with eaves | 30 m high | 2,000 | B | On a hill in the valley |
| `wall_temple` | Small temple hall on a stone platform, a hipped roof, red columns | 12 m high | 2,500 | B | Below the pagoda |
| `wall_stone_bridge` | Arched stone footbridge over a stream | 20 m long | 1,000 | B | The village in the valley |
| `wall_stele_turtle` | Stone stele on the back of a stone turtle, its face blank | 5 m high | 1,200 | C | By the temple and the fortress gate |
| `wall_incense_burner` | Bronze incense burner on three legs, a lid with a knob | 2.5 m high | 800 | C | Before the temple |
| `wall_well` | Village well of stone with a wooden windlass and a bucket | 2.5 m high | 400 | C | The village |
| `wall_millet_stacks` | Stooks of harvested millet standing in a field | 2 m high, 6 m across | 400 | C | The terraced fields, many copies |

- **`wall_far_stretch`:** A straight stretch of the Great Wall of China running along a mountain ridge, a grey brick wall with crenellated battlements on both sides of its walkway, a square two-storey watchtower with arched windows at one end, simple shapes for viewing from far away.
- **`wall_lantern_post`:** A short dark wooden post with a curved arm at the top, a round red paper lantern with gold bands at top and bottom and a red tassel hanging from the arm, the lantern glowing softly.
- **`wall_rock_spire`:** A tall jagged granite rock spire, weathered grey stone with vertical cracks, a few small pine shrubs clinging to its ledges.
- **`wall_cannon`:** An old bronze cannon of the Ming dynasty, a long barrel with raised rings, on a low wooden carriage with two spoked wheels, green patina on the bronze.
- **`wall_army_tent`:** A round ancient Chinese army tent of off-white felt, straight sides and a pointed conical top, a door flap open, a small red pennant on a pole at the top.
- **`wall_pagoda`:** A tall slender brick pagoda of seven tiers, octagonal, each tier with short upturned eaves of grey tiles, a small spire on top, weathered grey and brown brick.
- **`wall_temple`:** A small Chinese Buddhist temple hall on a raised stone platform with steps, red lacquered columns along its front, lattice doors, a hipped roof of grey tiles with upturned corners and ornaments on the ridge.
- **`wall_stone_bridge`:** An old Chinese arched stone footbridge, a single high half-round arch, stone railings with small carved posts, steps up both sides, grey weathered stone.
- **`wall_stele_turtle`:** A tall stone stele with a rounded carved top, its face plain and blank, standing on the back of a large stone turtle, grey weathered stone, no characters.
- **`wall_incense_burner`:** An ancient Chinese bronze incense burner, a round bowl on three legs, two handles, a pierced domed lid with a knob, dark green patina.
- **`wall_well`:** A village well of round grey stone, a wooden windlass frame over it with a crank handle, a rope and a wooden bucket.
- **`wall_millet_stacks`:** Several stooks of harvested millet standing in a field, bundles of golden stalks leaning together in cones, a few heads of grain.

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

## The Egypt circuit (`eg_`)

The track is the game's, as the classic circuit's: sand rather than dirt, its jumps, whoops and berms over the dunes. The start gate, the finish tower, the flags, the tyre walls, the plastic barriers, the hay bales and the paddock are the classic circuit's (`mx_`); Meshy makes Egypt round them. "Wide" is across the track, as on the classic circuit: what the bikes ride through leaves 14 m clear, as the inflatable arch does; but the track was made wider than the classic circuit's (15 m between its tapes), so the temple's gate must leave 17 m clear between its inner faces.

Until they are made, the game builds some of them in code (`src/game/giza.rs`): the gate, the pyramids, the columns, the obelisks, the village's houses, the market's stalls, the water jars and the blocks, and tombs besides.

| Name | What | Size in the game | Triangles | Priority | Where |
|---|---|---|---|---|---|
| `eg_temple_pylon` | Temple gateway: two massive sloping towers either side of a tall gate | 17 m between the gate's inner faces, 9 m clear under its lintel, 24 m high | 2,500 | A | Over the track at the start and finish |
| `eg_pyramid` | Great pyramid of limestone blocks, its tip a little broken | 140 m high | 800 | A | On the skyline, three of them in a row, far off |
| `eg_sphinx` | Great sphinx: a lying lion with a pharaoh's head in a striped headdress, weathered | 20 m high | 3,000 | A | Beside the track below the pyramids |
| `eg_colonnade` | Row of temple columns with papyrus capitals under a broken lintel, one column fallen | 12 m high, 25 m long | 2,000 | A | Along the avenue, either side of the track |
| `eg_colossus` | Seated colossus of a pharaoh on a throne, hands on its knees | 18 m high | 2,500 | A | A pair facing the track at the avenue's end |
| `eg_obelisk` | Obelisk of red granite on a low plinth, its tip gilded | 21 m high | 300 | A | By the temple gate, a pair |
| `eg_sphinx_small` | Small ram-headed sphinx on a plinth, for an avenue | 3 m high, 5 m long | 1,200 | A | Lining the avenue, many copies |
| `eg_stone_blocks` | Pile of big cut limestone blocks, as left in a quarry | 3 m high | 500 | A | On the outside of the bends, as the classic circuit's hay bales |
| `eg_mudbrick_house` | Flat-roofed mud-brick house with a roof terrace, palm-trunk beams and a blue door | 6 m high | 1,500 | A | The oasis village, several copies |
| `eg_felucca` | Nile sailing boat with a tall slanted white sail | 12 m long | 1,200 | B | On the Nile beside the oasis |
| `eg_market_stall` | Market stall under a striped awning, baskets of spices and dates, clay pots | 3.5 m high | 1,200 | B | The oasis village |
| `eg_camel` | Camel lying down, a saddle blanket on its hump | 2.2 m high | 1,200 | B | By the tents and the village, a few |
| `eg_bedouin_tent` | Bedouin tent of dark woven cloth on poles, rugs in front | 3 m high, 10 m long | 1,000 | B | On the dunes by the track |
| `eg_ruined_wall` | Broken temple wall of sandstone blocks with faded carved figures | 8 m high, 20 m long | 1,200 | B | Half buried in the dunes |
| `eg_column_fallen` | Single fallen column broken in three drums | 2 m high, 12 m long | 600 | B | In the sand beside the track |
| `eg_statue_head` | Huge fallen statue head in a pharaoh's headdress, half in the sand | 5 m high | 1,500 | B | On a dune by the track |
| `eg_shaduf` | Shaduf: a wooden water-lifting pole on a frame, a bucket at one end | 5 m high | 500 | C | On the Nile's bank |
| `eg_water_jars` | Group of big clay water jars, one lying on its side | 1.5 m high | 500 | C | The oasis village |
| `eg_well` | Oasis well of stone with a wooden frame and a pulley | 3.5 m high | 600 | C | The oasis village |
| `eg_expedition_truck` | Old canvas-covered expedition truck, dusty, without markings | 7 m long | 2,000 | C | In the paddock |

### Their prompts

Each followed by the Egypt ending.

- **`eg_temple_pylon`:** A massive ancient Egyptian temple pylon gateway, two tall sloping trapezoid stone towers with flat tops and a cornice, a tall rectangular gate between them with a heavy lintel, a wide open passage through the gate, faded carved reliefs of figures on the towers, a pair of tall flagpoles against each tower.
- **`eg_pyramid`:** A great Egyptian pyramid of weathered limestone blocks, smooth steep faces with visible courses of blocks, its very tip a little broken, sand drifted at its foot.
- **`eg_sphinx`:** The great sphinx of Egypt, a huge lying lion with its front paws stretched forward and the head of a pharaoh in a striped nemes headdress, weathered sandstone, its nose broken.
- **`eg_colonnade`:** A row of five massive ancient Egyptian temple columns with open papyrus capitals, a broken stone lintel across their tops, one column fallen in pieces at the end, faded painted bands, weathered sandstone.
- **`eg_colossus`:** A colossal seated statue of an ancient Egyptian pharaoh on a block throne, hands resting flat on its knees, a nemes headdress and a false beard, weathered sandstone, eroded features.
- **`eg_obelisk`:** A tall ancient Egyptian obelisk of red granite on a low square plinth, a slender four-sided shaft tapering to a gilded pyramid tip, worn carved symbols down its faces.
- **`eg_sphinx_small`:** A small ram-headed sphinx lying on a rectangular stone plinth, curled ram horns, front paws forward, weathered sandstone.
- **`eg_stone_blocks`:** A pile of big rough-cut limestone blocks, as left in an ancient quarry, stacked unevenly, chipped edges, pale sandy stone.
- **`eg_mudbrick_house`:** A traditional Egyptian village house of mud brick, flat roof with a low parapet and a roof terrace, palm-trunk beams sticking out, small windows, a bright blue wooden door, ochre plaster.
- **`eg_felucca`:** A traditional Nile felucca sailing boat, a long wooden hull painted white and blue, one tall slanted triangular white sail on a long yard, a rudder, no people.
- **`eg_market_stall`:** A small Egyptian market stall under a striped cloth awning on wooden poles, a wooden counter with baskets of colourful spices and dates, clay pots and woven rugs.
- **`eg_camel`:** A dromedary camel lying down with its legs folded under it, head up, a colourful woven saddle blanket over its hump.
- **`eg_bedouin_tent`:** A long low Bedouin tent of dark brown woven goat-hair cloth on wooden poles, its front open, patterned rugs and cushions in front.
- **`eg_ruined_wall`:** A broken section of an ancient Egyptian temple wall of sandstone blocks, its top ragged and crumbling, faded carved reliefs of figures in profile, half buried in sand.
- **`eg_column_fallen`:** A single fallen ancient Egyptian column lying on its side, broken into three thick drums, its papyrus capital at one end, weathered sandstone.
- **`eg_statue_head`:** A huge fallen stone head of a pharaoh statue in a striped nemes headdress, lying tilted and half sunk in the sand, weathered and cracked.
- **`eg_shaduf`:** A traditional Egyptian shaduf, a long wooden pole balanced on a frame of two posts, a clay counterweight at one end and a leather bucket on a rope at the other.
- **`eg_water_jars`:** A group of large clay water jars with rounded bodies and narrow necks, one lying on its side, terracotta.
- **`eg_well`:** An old oasis well, a round low wall of stones, a wooden frame over it with a pulley, a rope and a bucket.
- **`eg_expedition_truck`:** An old desert expedition truck, a boxy cab and a canvas-covered cargo bed, big off-road tyres, jerrycans on its side, dusty sand-coloured paint, no markings.

### Trees for the oasis (A)

Like the other trees of the game (see [models.md](models.md#trees)): one mesh of about **400 triangles**, base colour only, standing, no ground. Added to `tools/import_trees.py` with `--keep`.

| Name | What | Height in the game | Triangles | Priority |
|---|---|---|---|---|
| `date_palm` | Date palm, a tall rough trunk and a crown of long fronds with clusters of dates | 15 m | 400 | A |
| `doum_palm` | Doum palm, its trunk forking into two or three branches each with a fan crown | 10 m | 400 | B |
| `acacia_desert` | Desert acacia, flat-topped and thorny, sparse small leaves | 6 m | 400 | B |

- **`date_palm`:** A tall date palm tree, a slender rough trunk with the stubs of old fronds, a crown of long arching green fronds, clusters of orange dates under them, stylized low-poly game tree, single object, no ground.
- **`doum_palm`:** A doum palm tree, its trunk forking into two or three branches, each ending in a round crown of stiff fan-shaped leaves, stylized low-poly game tree, single object, no ground.
- **`acacia_desert`:** A desert acacia tree, a short twisted trunk, a wide flat-topped umbrella crown of sparse small green leaves, thorny branches, stylized low-poly game tree, single object, no ground.

## Summary

| Group | Models | Triangles in all (about) |
|---|---|---|
| Motocross bikes | 8 (3 first) | 120,000 |
| Their riders | 8 (3 first) | 80,000 |
| Classic motocross props | 20 | 29,000 |
| Classic motocross, second list | 13 | 15,000 |
| Great Wall props | 14 | 27,000 |
| Great Wall, second list | 12 | 12,000 |
| Trees | 3 | 1,200 |
| Egypt props | 20 | 26,000 |
| Egypt trees | 3 | 1,200 |

To start with, the **A** rows: the three bikes `shogun_mx`, `azura_mx` and `falcon_mx`, the eight `mx_` props and the four `wall_` props. For Egypt, the nine `eg_` props of priority A and the date palm.

Of the second lists, the **A** rows first: the spectator fence and the podium, the wall's far stretches and its lanterns.
