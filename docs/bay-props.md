# La Bahía and Turbo Bay: models to make with Meshy

La Bahía (`assets/circuits/bahia.ron`) and Turbo Bay (`assets/circuits/turbo_bay.ron`) are both Mediterranean coast roads in summer. La Bahía has whitewashed houses, stone walls, rock cuttings, pines, cypresses and olives, with the sea to the west and south. Turbo Bay is a figure of eight on a hilly island: a seafront of palms and tall hotels, a grand hotel on a headland, a lighthouse on the northern cape, a red-arched bridge, a dam and a town.

All that stands by their roads is built by the engine in code, out of boxes and cylinders, for every circuit that asks for it:

- the street lamps, with their arm over the road (`spawn_lamps`);
- the houses (`spawn_house`);
- the lighthouse (`spawn_lighthouse`);
- the sailboats and yachts (`spawn_boat`);
- the buoys and the beach parasols;
- Turbo Bay's hotels and its grand hotel;
- the palms.

These are the models to make with Meshy in their place, as Space Station's and Gold Mine's were (see [gold-mine-props.md](gold-mine-props.md)), with a few more for variety. Most are shared by the two circuits, as most of what the engine builds is; the prefix is `bay_` for those, and `tb_` for Turbo Bay's own.

**How they get into the game.** The engine is public and keeps its own pieces for the circuits that use them. The game gets a theme of its own for the two bays, as Gold Mine's desert is (`src/game/desert.rs`). It places the Meshy models where the circuit's file says. Each piece that a model replaces comes out of the engine's part of the file: `lamps:`, `houses:`, `lighthouses:`, `boats:`, `hotels:`, `grand_hotel:` and so on.

Every model is a generic, original design. None carries a brand, a hotel's or a shipping line's name, a logo, or lettering of any kind. That means no "HOTEL" on the hotels, no names on the boats' sterns, and no "BAR" on the kiosks. The game paints its own texts: the gantries and billboards stay the engine's.

Sizes are in the game's metres, which are real metres: a road bike is about 2 m long and the road's walls stand 11.5 m from its middle. The size is what the importer scales each model to: the height, or the length or width where the row says so.

**What stays in code:** the road, its walls, railings and kerbs; the tunnels; the bridges (the red arches, the wooden one and the dam), which the road runs over; the gantries and billboards, with their texts; the grandstand, whose crowd the engine draws; the trees (Meshy-made trees are another list); the dam's monument; the sea, the coast, the rock and the mountains.

**Already made, to try first:** Costa Bits' Andalusian props (see [costa-bits-props.md](costa-bits-props.md)) can stand in La Bahía too, with no new credits. These are the whitewashed house, the beach bar, the lifeguard tower, the watchtower, the hermitage, the boulders, the viewpoint and the kilometre post. Costa Bits' are chunky, in flat colours, and made half as big again, as an arcade racer draws its roadside. Try them in La Bahía before making their rows here: if they look out of place beside its realistic textures, make the `bay_` ones.

**Made and imported** (`tools/import_bay.py`, see [models.md](models.md#props-of-the-bays)): `bay_street_lamp`, `bay_house_a`, `bay_house_b`, `bay_house_c`, `bay_house_d`, `bay_lighthouse`, `bay_sailboat`, `bay_motor_yacht`, `tb_hotel_a`, `tb_hotel_b`, `tb_hotel_c`, `bay_palm`, `tb_grand_hotel`, `bay_buoy`, `bay_fishing_boat`, `bay_harbour_pier`, `bay_church`, `bay_windmill`, `bay_cafe_terrace`, `bay_kiosk`, `bay_fountain`, `bay_stone_hut`, `tb_marina_pontoon`, `tb_ferris_wheel_stand`, `tb_ferris_wheel`, `tb_ferry`, `tb_intake_tower`. The theme `bay` (`src/game/bay.rs`) places them in both circuits in place of the engine's. Meshy made the hotels `a` and `c` as slender towers, about 11 m across, not as wide as the table says. The grand hotel came 35 m high at its 80 m, with holes in its towers' walls and the middle of its back unpainted, mended by the importer; a second try came L-shaped, 0.84 wide by 1 deep, and was not used. The Ferris wheel came as a grey disc with its spokes painted on: it gets spokes and a rim, and its 17 gondolas (not 20) come apart so they hang upright as it turns.

## Settings for every model

- **Mode:** Text to 3D. Export as GLB.
- **Topology:** triangles; **target polycount** as in the table. **Export it remeshed** (Remesh, triangles, target polycount; about 50 % above the table's count leaves fewer errors).
- **Texture:** base colour (the game ignores the normal and metal-roughness maps of props).
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Add to the end of every prompt:**
  > stylized low-poly game asset, sunny Mediterranean coast in summer, whitewashed plaster, terracotta tiles, warm sandstone, deep blue sea and sky, bright clean colours, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no numbers, no logos
- **Negative prompt** (where Meshy offers one):
  > text, letters, numbers, logo, brand, emblem, trademark, signage text, boat name, flags of countries, ground plane, base, pedestal, multiple objects, people, photorealistic, noisy texture

Check each result before sending it. Meshy likes to write "HOTEL" over doors and on roofs, names on boats' sterns, and "BAR" or "CAFE" on kiosks. Where it does, regenerate it.

**What turns or glows.** Each lamp's glass and the lighthouse's lantern glow at dusk. The importer cuts them out of the model by their colour, as Gold Mine's lantern glass was cut out, so ask for them pale yellow and clearly glazed. The Ferris wheel turns, so it is asked for as two models: its stand, and its wheel apart.

## The models

**Priority:** **A** replaces what the engine builds now, the most seen first; **B** adds variety; **C** later or optional.

**Replaces** says which of the engine's pieces each takes the place of.

### For both circuits (`bay_`)

| Name | What | Size in the game | Triangles | Priority | Replaces | Where |
|---|---|---|---|---|---|---|
| `bay_street_lamp` | Seafront street lamp, a tall post with a curved arm and a lantern hanging over the road | 7.6 m high, the arm reaching 2.5 m out | 400 | A | `lamps` | Along the left of La Bahía all round and Turbo Bay's seafront, every 40 m, many copies |
| `bay_house_a` | Whitewashed village house of one floor, a tiled roof | 5.5 m high, about 10 m wide | 1,500 | A | `houses` | La Bahía, scattered on the flat ground by the road |
| `bay_house_b` | Whitewashed village house of two floors, a tiled roof, a balcony | 8.5 m high, about 11 m wide | 1,500 | A | `houses` | La Bahía, scattered |
| `bay_house_c` | Village house of two floors painted warm ochre, a tiled roof, an outside stair to a roof terrace | 8.5 m high, about 12 m wide | 1,500 | A | `houses` | Turbo Bay's town and its rock pass |
| `bay_house_d` | Narrow town house of three floors painted cream, green shutters, a tiled roof | 11 m high, about 8 m wide | 1,500 | A | `houses` | Turbo Bay's town |
| `bay_lighthouse` | Coastal lighthouse, a tapering round tower in red and white bands, a gallery and a glazed lantern on top | 28 m high (scaled to 22 m in La Bahía) | 1,500 | A | `lighthouses` | La Bahía's islet to the west, Turbo Bay's northern cape |
| `bay_sailboat` | Sailing yacht at anchor, white hull, one mast, sails furled on the boom | 11 m long | 1,000 | A | `boats` (`Sailboat`) | In the sea off both circuits |
| `bay_motor_yacht` | Modern motor yacht, white, a dark-tinted cabin, a flying bridge | 15 m long | 1,200 | A | `boats` (`Yacht`) | In the sea off both circuits |
| `bay_parasols` | Two beach parasols with two loungers under them | 4 m across, 2.4 m high | 600 | A | `beach_parasols` | On the beaches below the start straights, many copies |
| `bay_buoy` | Round mooring buoy, red and white | 1.5 m high | 200 | B | `buoys` | In the sea off the beaches |
| `bay_fishing_boat` | Small wooden Mediterranean fishing boat, pointed at both ends, painted white, blue and red | 7 m long | 800 | B | | Moored off the beaches and drawn up at the harbour |
| `bay_harbour_pier` | Small stone fishing jetty with bollards and a little light at its end | 25 m long | 800 | B | | La Bahía's south coast, Turbo Bay's bay shore |
| `bay_church` | Whitewashed village church with a square bell tower and a tiled dome | 20 m high | 2,000 | B | | La Bahía's houses, Turbo Bay's town |
| `bay_windmill` | Round whitewashed windmill with a conical roof and four sails | 10 m high | 800 | B | | On a hill above the road, La Bahía |
| `bay_cafe_terrace` | Café terrace: small round tables, chairs and parasols in a row behind a low planter | 8 m long | 1,200 | B | | Turbo Bay's seafront and town, La Bahía's start straight |
| `bay_kiosk` | Small beach kiosk with a striped awning and a counter | 3.5 m high | 600 | C | | On the promenades |
| `bay_fountain` | Village fountain, a stone basin with a column and spouts | 3 m high | 600 | C | | The town squares |
| `bay_stone_hut` | Dry-stone shepherd's hut with a corbelled round roof | 4 m high | 500 | C | | La Bahía's slopes, among the olives |

### Turbo Bay's own (`tb_`)

| Name | What | Size in the game | Triangles | Priority | Replaces | Where |
|---|---|---|---|---|---|---|
| `tb_hotel_a` | Tall seafront hotel block, white with balconies running along each floor, a rooftop terrace | 30 m high, about 22 m wide | 1,500 | A | `hotels` | Behind the palms of the seafront, in a row |
| `tb_hotel_b` | Seafront hotel block, painted coral pink, stepped back at the top floors, balconies | 24 m high, about 20 m wide | 1,500 | A | `hotels` | The seafront |
| `tb_hotel_c` | Modern hotel tower with a glass front and white floor bands | 36 m high, about 24 m wide | 1,500 | A | `hotels` | The seafront |
| `tb_grand_hotel` | Belle Époque grand hotel: a long palace of pale stone, four floors, a taller middle block, a tower at each end, slate roofs | 80 m wide, 22 m high | 3,500 | A | `grand_hotel` | On its headland above the south-east bay |
| `bay_palm` | Date palm, a slightly leaning ringed trunk, a full crown of fronds | 9 m high | 600 | A | `palms` | Along the seafront and up to the tunnel |
| `tb_ferris_wheel_stand` | Ferris wheel's stand: two white lattice legs either side, an axle's bearings on top, a boarding platform | 32 m high to its axle | 1,200 | B | | On the seafront, beyond the beach |
| `tb_ferris_wheel` | Ferris wheel's wheel, white spokes and rim, coloured gondolas hanging round it | 30 m across | 1,500 | B | | On its stand, turning |
| `tb_marina_pontoon` | Floating pontoon with small boats moored either side | 30 m long | 1,500 | B | | Turbo Bay's bay, by the red bridge |
| `tb_intake_tower` | Dam's water intake tower, round concrete, a small house on top, a footbridge to the shore | 20 m high | 800 | C | | In the lake behind the dam |
| `tb_ferry` | Large white passenger ferry, two funnels | 80 m long | 1,500 | C | | Far out at sea, east of the island |

## The prompts

Each prompt below is followed by the shared ending (see [Settings for every model](#settings-for-every-model)).

- **`bay_street_lamp`:** A tall dark green cast iron street lamp of a Mediterranean seafront promenade, a slender fluted post on a round foot, a long curved arm at the top reaching out to one side, a classic lantern with pale yellow glowing glass hanging from the arm's end.
- **`bay_house_a`:** A one-floor Mediterranean village house, a simple box shape, smooth whitewashed walls, a terracotta tiled gable roof, a wooden door painted blue, two small square windows with blue wooden shutters, a pot of red geraniums by the door.
- **`bay_house_b`:** A two-floor Mediterranean village house, whitewashed walls, a terracotta tiled gable roof, a small black iron balcony on the upper floor, green wooden shutters, a wooden door, a vine over the door.
- **`bay_house_c`:** A two-floor Mediterranean village house painted warm ochre yellow, a terracotta tiled roof over half of it and a flat roof terrace over the other half with a low white parapet, an outside stone staircase up the side to the terrace, blue shutters.
- **`bay_house_d`:** A narrow three-floor Italian Riviera town house painted cream, tall windows with green louvred shutters, small iron balconies, a terracotta tiled roof, a dark wooden door.
- **`bay_lighthouse`:** A tall coastal lighthouse, a round tapering tower painted in broad red and white horizontal bands, a dark iron gallery with a railing near the top, a glazed lantern room with pale yellow glowing glass, a red domed cap, a small door at the foot.
- **`bay_sailboat`:** A sailing yacht at anchor, a sleek white hull, a teak deck, a single tall aluminium mast, the mainsail furled on the boom under a blue cover, a small cockpit with a wheel at the back.
- **`bay_motor_yacht`:** A modern white motor yacht, a long pointed hull, a dark-tinted wraparound cabin windscreen, a flying bridge on top with a small radar arch, a swim platform at the back.
- **`bay_parasols`:** Two round beach parasols side by side, one with blue and white stripes and one plain yellow, each over a white plastic sun lounger, a small towel on one lounger.
- **`bay_buoy`:** A round floating mooring buoy, painted in red and white halves, a metal ring on top, the waterline at its middle.
- **`bay_fishing_boat`:** A small traditional wooden Mediterranean fishing boat, pointed at both ends, a high curved prow, painted white with a blue band and a red waterline, a small wooden cabin at the back, coiled ropes and nets on deck.
- **`bay_harbour_pier`:** A small old stone fishing jetty reaching into the sea, a straight walkway of big sandstone blocks, iron bollards along its edges, a few steps down to the water, a small white lamp on a post at its far end.
- **`bay_church`:** A whitewashed Mediterranean village church, a simple nave with a terracotta tiled roof, a square bell tower at the front with an arched belfry and a bell, a small blue tiled dome, a round window over a wooden door.
- **`bay_windmill`:** A round whitewashed stone windmill on a hill, a conical thatched or wooden roof, four wooden lattice sails, a small door at the foot.
- **`bay_cafe_terrace`:** A café terrace on a promenade, a row of small round metal tables with chairs, square cream parasols over them, a low planter box with flowers in front, plain, no signs.
- **`bay_kiosk`:** A small square beach kiosk of painted wood, a striped blue and white awning over a counter, a closed shutter on one side, plain, no signs.
- **`bay_fountain`:** An old stone village fountain, a round basin, a carved column in the middle with four spouts pouring water, a little moss.
- **`bay_stone_hut`:** A small round dry-stone shepherd's hut, rough grey limestone laid without mortar, a corbelled domed roof, a low dark doorway.
- **`tb_hotel_a`:** A tall white seafront hotel tower of the 1970s Mediterranean coast, a plain block with long continuous balconies running along every floor, light blue glass, a flat roof with a small rooftop terrace and a pergola.
- **`tb_hotel_b`:** A seafront hotel block painted coral pink, the top three floors stepped back in terraces, white balconies along every floor, sliding glass doors, a flat roof.
- **`tb_hotel_c`:** A modern hotel tower, a tall slender block with a full-height blue glass front and white horizontal floor bands, a flat roof with a thin overhang.
- **`tb_grand_hotel`:** A long Belle Époque grand hotel palace on the Mediterranean, pale cream stone, four floors of tall arched windows, a taller central block with a mansard roof, a round tower with a dome at each end, grey slate roofs, a terrace with a balustrade along the front.
- **`bay_palm`:** A date palm tree, a tall slightly leaning trunk with rough rings, a full round crown of long arching green fronds, a few clusters of orange dates under the crown.
- **`tb_ferris_wheel_stand`:** The stand of a seaside Ferris wheel without its wheel, two tall white steel lattice legs in an A shape either side, a horizontal axle bearing at their tops, a boarding platform with steps at the foot.
- **`tb_ferris_wheel`:** The wheel of a seaside Ferris wheel on its own, a white steel rim and thin straight spokes from a central hub, twenty small round gondolas in bright colours hanging from the rim.
- **`tb_marina_pontoon`:** A long floating wooden pontoon of a small marina, white posts along it, five small white motorboats and sailing dinghies moored either side.
- **`tb_intake_tower`:** A round concrete water intake tower standing in a reservoir by a dam, a small square house with a flat roof on top, railings round it, a slender concrete footbridge to the shore.
- **`tb_ferry`:** A large white passenger ferry, a long hull with a dark blue band at the waterline, rows of windows, several decks, two funnels, no names.

## Summary

| Priority | Models | Triangles in all (about) |
|---|---|---|
| A | 14 (9 for both, 5 Turbo Bay's) | 19,000 |
| B | 9 | 10,000 |
| C | 5 | 4,000 |

To start with, the **A** rows: they replace all that the engine builds today for the two bays. Then the game's theme can place them, and the engine's pieces can come out of the two circuits' files.
