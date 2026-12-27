# Motorust

Arcade motorcycle racing inspired by *Moto Racer* (1997), written in Rust with
[Bevy](https://bevy.org) 0.19.

![The Motorust main menu, with the camera flying over the seafront of Turbo Bay](docs/images/welcome.jpg)

**Play it in the browser:** <https://motorust.germade.dev>

- **Twenty-three tracks** with steep slopes, crests and banked curves (see
  [below](#tracks)).
- **Eight bikes and riders.** You race seven AI rivals that overtake, brake
  for corners and dodge you.
- **Game modes.** Arcade (every track in turn, five laps each, points per
  race), free ride, a race of 1 to 9 laps (5 by default), elimination (seven
  laps on the track you choose, the last one out every lap until two race
  the last) and checkpoint (each checkpoint gantry adds seconds to the
  clock). Two players: free ride, race and elimination. Races start at
  Grand Prix lights, three difficulty levels, and once you cross the line
  the bike rides itself while the camera shows the others coming in. Best
  laps and checkpoint records are kept per track.
- **Arcade handling.** Lean into corners at full throttle, pop wheelies, take
  short jumps and feel the suspension. Play with a keyboard, a D-pad or an
  analog stick.
- **Synthesized sound and music.** Engines, gearbox, wind, tyres and impacts
  are all generated in real time, with Doppler on passing rivals, and so
  are the sea, gulls, birds and cicadas around each track while choosing the
  bike. Each track has its own song, mixed well below the engine; the menus
  have theirs, and free ride can play every track's or a chill playlist.
- **Everything else.** Two-player split screen, a minimap, controls
  remapped on a drawing of the keyboard or the gamepad (keys or buttons
  pressed together too), and gamepad support (including the macOS
  GameController framework). It runs on Linux, Windows, macOS and the web.

## Tracks

**Bahía GP** is a Mediterranean coast road between stone walls, rock cuttings,
umbrella pines and cypresses.

![The pack leaning through a curve on Bahía, between a stone wall and a rocky hill, towards the checkpoint arch](docs/images/track-bahia.jpg)

**Turbo Bay**, inspired by Moto Racer's Speed Bay, is a figure of eight on a
hilly island: a seafront, a tunnel that the track later passes over, a
mountain road up to a lighthouse cape, a forest and a bridge.

![Bikes leaning through a rock cutting on Turbo Bay, past the MOTORUST and RACING billboards, towards the checkpoint arch](docs/images/track-turbo-bay.jpg)

**Loop Island**, inspired by Sonic the Hedgehog, rolls round an island of
checkerboard hills with sunflowers, totems and waterfalls, and a branch off the
lap goes round a loop you ride upside down.

![Two bikes leaning between Loop Island's checkerboard hills, with a waterfall ahead](docs/images/track-loop-island.jpg)

**Gold Mine** ("Mina Dorada"), after Wario's Gold Mine and Crash Team Racing's
Dragon Mines, with the roads of Moto Racer's West Way round it, is a twisting,
rolling figure of eight in a desert at dusk that crosses a mountain twice:
first through it, by lantern-lit halls of sandstone, gold-veined slate and
clay under roofs up to 34 m high, where the road splits three ways twice,
fanning out 130 m between pillars of rock, each way with its own climb or
drop; and then over it, up switchbacks and over a steel truss bridge, 70 m
above the galleries. On the way: a mining town of false fronts, dunes with a
gas station and nodding oil pumpjacks, cacti and tumbleweeds, a narrow red
canyon under a highway viaduct, an adobe pueblo, big diamond warning signs,
and a wooden bridge nearly half a kilometre long, narrower than the road, over
the red water of a flooded open pit, its benches stepping down to the water
all round.

**Ghost Island**, after Ghost of Tsushima, is a winding, steep figure of eight
on an island of feudal Japan that crosses the castle hill twice: first through
it, by a tunnel at the end of the castle street, and at the end of the lap
over it, through the castle. On the way: a coast road in esses, a boardwalk
across an inlet, the susuki hills at up to 12 %, a lake ringed with flowers,
a temple and the castle ridge where the road splits three ways, a red ridge
and a bamboo hill it winds down in tight esses, under a volcano across the
strait.

**Fellowship Road**, after The Fellowship of the Ring, follows the journey of
the film in its order: Hobbiton and the Shire, Bree, up and over Weathertop,
down through the Trollshaws to the Ford of Bruinen, Rivendell's valley under
its waterfalls, where the road splits, over the pass of Caradhras and then
back down round the mountain and through the mines of Moria, 38 m under the
pass, Lothlórien, where it splits three ways, and down the middle of the
Anduin between the two kings of the Argonath, past Amon Hen and home again.
Its own scenery, modelled with Meshy, is on the way.

**Juguetería** ("Toy Store") is a short, twisting lap on a narrow road round
the inside of a toy shop, the bikes as small as toys, under a ceiling of
lamps: up a ramp onto a chair and on onto a table, across to a diorama where
a way splits off through a castle of bricks, up a Hot Wheels helix to the top
of a tall shelving unit, down a helter-skelter's slide to the floor, where
another way splits off round a loop of orange track, and onto a train table
and off its edge, crossing over and under itself on slot-car, Hot Wheels and
slide tracks, the slot-car track's bends banked on plastic risers, past toys
modelled with Meshy and a village, towers, heaps and walls of building
bricks, shelves of every department round the walls, Hot Wheels boosters
by the loop, and the shop's glass front, the car park outside it in the
daylight.

**Costa Bits** is a sunset run round a bay of the Andalusian coast, the
water always on the right: a coast road past a whitewashed town, S-bends up
the cliffs, a tunnel through the mountain at the head of the bay, down the
far shore, up a mountain road on the cliffs over the open sea and down
round a cape with a lighthouse, west along a coast highway over two crests
in a row between rows of palms and a bridge across the bay's outlet, and
through a fork before the line, in homage to the 8- and 16-bit arcade racers.

**Puerto Neón** ("Neon Harbor") is an anti-gravity circuit through a harbour
city at the blue hour, in homage to the anti-gravity racers: its bikes hover, far
faster than those on wheels and whining as turbines (they drift in the bends,
charging a boost), over jumps some 200 m long and between buildings with their
windows lit: 1.8 km of it on the sea itself, throwing up spray between rows of
buoys, and the rest in the air, on a skyway of plates that change design
stretch after stretch, round a chain of three loops that crosses itself
twice, the way back through a tube of glass a kilometre long the bikes can
ride all the way round, upside down, among towers, cranes and airships
modelled with Meshy.

**Valle MX** ("Valley MX") is a motocross track cut into a green valley, on
motocross bikes: beaten earth between tapes on stakes, berms, and over twenty
jumps a lap: a table at the finish and a bigger one, a double, nine waves, a
step-up, three in a row along the ridge at the head of the valley and a triple,
past a paddock of tents and vans, bleachers, hay bales and diggers modelled
with Meshy.

**La Gran Muralla** ("The Great Wall") is the second motocross track, in homage
to *Moto Racer*'s: along the top of an ancient wall over the mountains at
sunset, between its battlements, through its watchtowers and its fortress,
over humps of stone between war banners, up to a summit 70 m over the valley
and in a dive off it, with a run on earth round the village below and other
stretches of the wall winding over the ridges round about.

**Arenas de Giza** ("Sands of Giza") is the third motocross track, the fastest:
over the dunes at the foot of the pyramids, with jumps into its bends, out of a temple's
gate and down an avenue of columns, over whoops between banks of sand, up a
great dune jumping from crest to crest and off its top, and along the river
through a village, a long flight landing in its market.

**Cañón Helado** ("Frozen Canyon") is the second track for the hover bikes, and
the first of theirs with jumps, under an aurora: out of a polar base, down a
gorge of ice, drifting over a frozen lake, through a glacier's blue cave and
off its frozen falls in a leap of over 300 m down to a sea of icebergs, and up
a spiral back to the base.

**La Caldera** ("The Caldera") is the third for the hover bikes, inside a
volcano by night: off a foundry on the crater's wall and down round its inside
past falls of lava, over a lava lake, through a gorge of basalt columns and up
a lava tube, off its mouth in a leap of over 300 m across the lake, and back
round the slopes of ash.

**Ciudad de las Nubes** ("Cloud City") is the fourth for the hover bikes, over
a sea of clouds at dawn: off three terraces of a white city, one landing in a
bend, round its outside on a balcony, flat out over the clouds, through a
thunderstorm and off its edge into the sun, and up a spiral between floating
islands.

**Siete Colinas** ("Seven Hills") is a road circuit through a sunny, hilly
city by a bay, in the spirit of the arcade taxi games of the nineties: off the
crossings of its steep streets in the air, along its piers, over its red
suspension bridge and an elevated motorway, round the square corners of its
centre, up between painted houses with bay windows and down a winding street of
flowers.

**Lomo del Dragón** ("Dragon's Back") is a motocross circuit drawn as an
adventure cartoon of the eighties: from a martial arts tournament between
needles of rock, along a beach, over a desert's great jump, up a mountain and
off its brink, under the eyes of a green dragon that rears up beside it, down
onto its coiled back.

**Atlántida** ("Atlantis") is the fifth for the hover bikes, down to a city
under the sea: from its harbour round the wall of a whirlpool, out through the
water into a tube of glass past a reef, between the city's towers and domes and
through bubbles of air, along a trench, and up round its palace to leap out of
the sea.

**Selva del Jaguar** ("Jaguar Jungle") is a motocross circuit through a
rainforest and the stone city it has swallowed: a ball court, a white causeway,
under the roots of a fig, up through the cleft of a great pyramid and off its
top over a sacred well, along a river, between twin temples and flat out
through a swamp.

**Supercross** is the fourth for motocross bikes, by night on the floor of a
stadium with its two stands full: a short lap folded over itself, off the
finish jump through the flames and under the bridge, two rhythm sections, a row
of whoops, the bridge over the start and a triple down into a tall berm.

More about each one in [docs/tracks.md](docs/tracks.md).

## Quick start

### Install the game (Linux and macOS)

The site publishes an installer that downloads the game, leaves it in
`~/motorust/motorust` and links it into a directory of your `$PATH`, so it
runs from any terminal with `motorust`:

```sh
curl -fsSL https://motorust.germade.dev/setup.sh | bash
# or
wget -qO- https://motorust.germade.dev/setup.sh | bash
```

Run it again and it offers to install, update or uninstall the game.

### Build it from the source

You need Rust 1.95 or newer ([rustup](https://rustup.rs)) and `make`.

```sh
make install   # system dependencies (Linux) and crates
make up        # run the game
```

CI builds Linux, Windows and macOS binaries on every run (as artifacts) and,
on a release, publishes them on the website's downloads, where the game updates
from. The browser version is deployed to Cloudflare Pages (<https://motorust.germade.dev>).

## Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Throttle | W / ↑ | Right trigger / A |
| Brake and reverse | S / ↓ | Left trigger / X |
| Steer | A, D / ←, → | Left stick / D-pad |
| Wheelie | Space / Left Shift | B |
| Look around | | Right stick |
| Restart | R | Select |
| Pause | Esc | Start |
| Mute | M | |
| Fullscreen | Cmd+Enter (macOS), Alt+Enter (Windows, Linux) | |

Keys and buttons can be changed in Options › Controls. The menus are in Spanish
or English: the system's language at first, changed in Options.

## Documentation

- [Playing](docs/gameplay.md): handling, bikes, menus, options and sound.
- [Tracks](docs/tracks.md): the twenty-three tracks, and how to edit one or add a new one.
- [Building and releasing](docs/building.md): native and web builds, CI and
  releases.
- [Architecture](docs/architecture.md): code map and design decisions. The
  engine is a crate of its own, open source:
  [jgermade/motorust-engine](https://github.com/jgermade/motorust-engine).
- [Bikes, riders, trees, props and textures](docs/models.md): the 3D models
  and the import pipelines.
- [Development record](RECORD/): what was asked and what was done, request by
  request.
- [Roadmap](ROADMAP.md): what comes next: measuring, the ground in pieces, and
  the engine apart from the game (circuits as data, a map editor, an
  open-source engine).

## Credits

Textures are CC0 from [Poly Haven](https://polyhaven.com). The font is
[Russo One](https://fonts.google.com/specimen/Russo+One) (SIL OFL 1.1). The
bikes and riders were made by the author with [Meshy](https://www.meshy.ai).
See [assets/CREDITS.md](assets/CREDITS.md) (the game's) and
[the engine's](https://github.com/jgermade/motorust-engine/blob/main/assets/CREDITS.md) (jgermade/motorust-engine).

Motorust is a fan project. It is not affiliated with the makers of Moto Racer
or Sonic the Hedgehog, and its bikes are fictional.
