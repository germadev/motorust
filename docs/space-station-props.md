# Space Station: models to make with Meshy

**None is needed.** All of it was built again in code on 2026-12-25 (`src/game/space.rs`), with the hall, the tanks and the lander of this list among it.

Space Station (called Base Lunar, "Moon Base", until 2026-12-10) starts at a space center in the mountains on the Earth, at night, crosses a portal onto a lunar colony and comes back through another. All that stands by its road is built in code today (`src/game/space.rs`: biodomes, rovers, radio dishes, observatories, rockets with their towers, the arches over the road, solar arrays and boulders), out of boxes, cylinders and spheres. These are the models to make with Meshy to replace them with better ones, and a few more to fill the space center and the colony.

Every model is a generic, original design of near-future space hardware. None carries a space agency's or a country's name, flag, emblem or mission patch, a maker's logo, or lettering of any kind: no "USA", no agency initials, no numbers on the rockets. The game paints its own texts (the start arch's and the checkpoints').

Sizes are in the game's metres, which are real metres: a road bike is about 2 m long and the road's walls stand 11.5 m from its middle. The size is what the importer scales each model to: the height, or the length or width where the row says so.

**What stays in code:** the portals (their rings turn and their curtain shows the other world through a shader, `motorust-engine/src/world/portals.rs`), the tunnel, the truss bridge, the sky, the Moon and the Earth in it, and the ground.

## Settings for every model

- **Mode:** Text to 3D. Export as GLB.
- **Topology:** triangles; **target polycount** as in the table (Meshy's remesh).
- **Texture:** base colour (the game ignores the normal and metal-roughness maps of props).
- **Pose:** one object, upright on flat ground, centred, its front facing the viewer.
- **Add to the end of every prompt:**
  > stylized low-poly game asset, clean near-future space agency hardware, white and light grey panels, gold foil insulation, dark grey metal, orange and cyan accents, small lit windows and beacon lights, simple readable silhouette, single object, centered, no ground plane, no base, no text, no letters, no numbers, no logos, no flags
- **Negative prompt** (where Meshy offers one):
  > text, letters, numbers, logo, brand, emblem, flag, mission patch, agency insignia, trademark, ground plane, base, pedestal, multiple objects, people, astronauts, photorealistic, noisy texture

Check each result before sending it: Meshy often puts agency initials, flags and numbers on rockets, rovers and landers. Where it does, regenerate it.

**What turns.** The radio dishes sweep the sky (`turn_dishes`): their mount and their reflector are asked for as two models, so that the reflector can turn on its mount. The same for the observatory's telescope if it is to turn (optional; it is still today).

## The models

**Not used by the game:** the author preferred the works built in code (`src/game/space.rs`), which the circuit keeps. **Made and imported** (`tools/import_space.py`, see [models.md](models.md#props-of-space-station)): all of them, remeshed to triangles about 50% above the table's counts (fewer errors in the shapes), at the sizes of the table. Export each one remeshed (Remesh, triangles, target polycount): Meshy's model before the remesh has millions of triangles.

**Priority:** **A** replaces what the code builds now, the most seen first; **B** fills the space center and the colony; **C** later or optional.

**Replaces** says which of the code's pieces each takes the place of (`src/game/space.rs`).

| Name | What | Size in the game | Triangles | Priority | Replaces | Where |
|---|---|---|---|---|---|---|
| `ss_launchpad` | Heavy rocket standing on its launch pad, its umbilical tower beside it | 62 m high (the tower), the rocket 57 m | 5,000 | A | `Rocket` | The space center, beside the start straight and on the hills |
| `ss_observatory` | Observatory dome with its shutter open and a big telescope inside | 24 m high | 3,500 | A | `Observatory` | Terraces by the start straight, the outside of bends |
| `ss_dish_mount` | Radio telescope's mount: its pedestal and yoke | 16 m high | 2,000 | A | `RadioDish` (its base) | On the hills of the Earth |
| `ss_dish_reflector` | Radio telescope's reflector: the dish, its struts and receiver | 27 m across | 2,500 | A | `RadioDish` (its head) | On its mount |
| `ss_station_arch` | Station module bridging over the road on two legs | 28.6 m between its legs' inner faces, 9.2 m clear under it | 3,500 | A | `StationArch` | Over the road on both the Earth and the Moon |
| `ss_biodome` | Geodesic habitat dome on a ring base with an airlock | 14 m across | 3,000 | A | `Biodome` | The lunar colony, by the road |
| `ss_rover` | Six-wheeled pressurized lunar rover | 6 m long | 2,000 | A | `Rover` | The lunar colony, by the road |
| `ss_solar_array` | Row of tilted solar panel wings on a frame | 14 m wide | 1,200 | A | `solar_arrays` | The lunar colony |
| `ss_boulder_a`, `ss_boulder_b`, `ss_boulder_c` | Angular lunar boulders, three shapes | 4 m high | 400 each | A | `LunarBoulders` | Scattered over the regolith, many copies |
| `ss_habitat_tower` | Command tower of stacked habitat drums with a glazed top | 22 m high | 2,500 | B | The towers among the biodomes | The lunar colony |
| `ss_habitat_modules` | Cluster of horizontal cylinder modules joined by nodes | 30 m long | 3,000 | B | | The lunar colony |
| `ss_lander` | Lunar lander on four legs, its ascent stage on top | 9 m high | 2,000 | B | | A landing pad in the colony |
| `ss_landing_pad` | Round landing pad with lights round its rim | 30 m across, 1 m high | 800 | B | | Under the lander |
| `ss_assembly_building` | Huge boxy vehicle assembly building with tall doors | 110 m high | 2,500 | B | | Behind the space center, seen from all the Earth stretch |
| `ss_mission_control` | Low mission control building with a glazed front and antennas | 14 m high, 50 m long | 2,500 | B | | By the start straight |
| `ss_crawler` | Tracked rocket transporter, a flat platform on four track units | 40 m long | 2,500 | B | | On its gravel way between the assembly building and a pad |
| `ss_mining_rig` | Lunar mining drill rig with a conveyor | 15 m high | 2,500 | C | | The colony, on the crater floor |
| `ss_fuel_tanks` | Two big spheres on legs, pipes between them | 18 m high | 1,500 | C | | Beside the launch pads |
| `ss_comm_mast` | Lattice communications mast with small dishes | 30 m high | 1,200 | C | | On the hills of the Earth and the crater rim |
| `ss_cargo_pods` | Stack of cylindrical cargo containers | 5 m high | 800 | C | | The colony, by the landing pad |
| `ss_orbital_station` | Ring space station with a central hub and solar wings | 300 m across | 4,000 | C | | Hung high in the sky over both realms (the circuit's name) |

## The prompts

Each prompt below is followed by the shared ending (see [Settings for every model](#settings-for-every-model)).

- **`ss_launchpad`:** A tall heavy-lift space rocket of three stages standing upright on a concrete launch pad with a flame trench, a tall red steel lattice launch tower beside it with swing arms reaching to the rocket, the rocket white with black roll bands and a pointed escape tower on its nose, gold foil around its engines.
- **`ss_observatory`:** An astronomical observatory building, a round white drum with a big silver hemispherical dome on top, the dome's shutter slit open showing a large reflecting telescope tube inside pointing up at an angle, a small door and stairs at the base, a catwalk round the drum.
- **`ss_dish_mount`:** The mount of a giant radio telescope without its dish: a round concrete pedestal, a turning platform on it carrying a heavy steel yoke with two arms and a counterweight, cable trays and a ladder.
- **`ss_dish_reflector`:** The reflector of a giant radio telescope on its own: a large white parabolic dish made of panels, a back frame of steel trusses, four struts holding a receiver cabin at its focus, a pivot axle across the back.
- **`ss_station_arch`:** A space station module bridging high over a wide road: a long white pressurized cylinder lying across, a glazed corridor along it, carried at each end by an angular leg of white trusses, cyan light strips along its underside, small round windows, antennas on top, a wide open passage underneath.
- **`ss_biodome`:** A pressurized geodesic habitat dome on the Moon, a hemisphere of triangular glass panels in a white frame, green plants visible inside, a metallic ring base, a short tunnel airlock with a round hatch at the front, small lights round the base.
- **`ss_rover`:** A six-wheeled pressurized lunar rover, a long white cabin with a wide curved windscreen, gold foil panels on its sides, six big mesh wheels on independent arms, a small dish antenna and lights on the roof, a docking hatch at the back.
- **`ss_solar_array`:** A row of large rectangular solar panel wings tilted towards the sky on a long low white frame, dark blue photovoltaic cells in a fine grid, cables running down to a small grey box.
- **`ss_boulder_a`:** A large angular lunar boulder of dark grey basalt, sharp faceted faces, small craters and pits, a little pale dust on its top.
- **`ss_boulder_b`:** A flat wide slab-like lunar rock of grey basalt, broken edges, lying low, pitted surface.
- **`ss_boulder_c`:** A tall jagged lunar rock of light grey breccia, two points, cracked and pitted.
- **`ss_habitat_tower`:** A lunar colony command tower, three white cylindrical habitat drums stacked and stepping in, a glazed control room on top with slanted windows lit from inside, a lattice antenna and a red beacon on the roof, gold foil bands.
- **`ss_habitat_modules`:** A cluster of lunar habitat modules, four white horizontal cylinders lying on short legs, joined by spherical nodes and short tunnels, small round windows lit warm, gold foil patches, radiator fins on top.
- **`ss_lander`:** A lunar lander standing on four splayed legs with round footpads, a gold-foil wrapped descent stage below, an angular white and grey crew cabin on top with two triangular windows, a ladder down one leg, small thruster clusters at the corners, antennas.
- **`ss_landing_pad`:** A round flat lunar landing pad of grey interlocking hexagonal tiles, a ring of blue and orange lights round its rim, a painted landing circle with no text.
- **`ss_assembly_building`:** A huge boxy rocket assembly building, a tall rectangular block of white and grey vertical panels, four enormous tall vertical doors on its front, a lower wing at one side, small windows, warning lights on the roof.
- **`ss_mission_control`:** A low modern mission control building, a long glazed front lit from inside, white concrete walls, a flat roof with several small satellite dishes and antennas.
- **`ss_crawler`:** A giant tracked rocket transporter, a wide flat square steel platform on four double track units at its corners, a control cabin at two corners, grey and yellow, railings round the platform.
- **`ss_mining_rig`:** A lunar mining rig, a tall lattice drilling tower over a borehole, a white processing module beside it, a slanted conveyor belt running to a hopper, gold foil and warning lights.
- **`ss_fuel_tanks`:** Two large spherical propellant tanks standing on steel legs, white, joined by insulated pipes, a ladder and a catwalk round each, valves at their feet.
- **`ss_comm_mast`:** A tall steel lattice communications mast, three small dish antennas mounted at different heights, a red beacon on top, guy wires.
- **`ss_cargo_pods`:** A stack of cylindrical cargo containers for a lunar base, white and orange, lying on a low cradle, handles and latches, gold foil bands.
- **`ss_orbital_station`:** A large ring-shaped space station, a wide wheel of white modules round a central hub with docking ports, four spokes joining the ring to the hub, long dark blue solar wings on a truss through the hub, small lit windows all round the ring.

## Summary

| Priority | Models | Triangles in all (about) |
|---|---|---|
| A | 11 (counting the three boulders) | 26,000 |
| B | 7 | 18,000 |
| C | 5 | 10,000 |

To start with, the **A** rows: they replace all the code builds today, so that once they are in, the circuit's scenery can come out of `src/game/space.rs` and be placed as Puerto Neón's props are (`src/game/neon.rs`).
